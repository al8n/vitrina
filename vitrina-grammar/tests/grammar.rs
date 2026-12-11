//! Integration tests for `vitrina_grammar::parse` (Task 9: attribute grammar, value forms,
//! merging, conflicts, doc normalization, and exact span-preserving refusals).

use std::path::Path;

use syn::{DeriveInput, parse_quote};
use vitrina_codegen::{
  Conversion, DebugOut, DefaultMode, DefaultSource, EnumModel, Family, FieldIdent, FieldShape,
  FromStrMode, Init, ItemModel, RenameRule, StructModel, StructShape, VariantFamily, VecKey,
  ViewImpl, ViewSpec,
};
use vitrina_grammar::parse;

fn parse_struct(src: &str) -> StructModel {
  let input: DeriveInput = syn::parse_str(src).expect("valid Rust syntax");
  match parse(&input).expect("valid vitrina struct") {
    ItemModel::Struct(model) => model,
    ItemModel::Enum(_) => panic!("expected StructModel"),
  }
}

fn parse_enum(src: &str) -> EnumModel {
  let input: DeriveInput = syn::parse_str(src).expect("valid Rust syntax");
  match parse(&input).expect("valid vitrina enum") {
    ItemModel::Enum(model) => model,
    ItemModel::Struct(_) => panic!("expected EnumModel"),
  }
}

fn parse_err(src: &str) -> syn::Error {
  let input: DeriveInput = syn::parse_str(src).expect("valid Rust syntax");
  parse(&input).expect_err("expected vitrina refusal")
}

/// Returns the slice of `src` covered by `err.span()` (requires `proc-macro2/span-locations`).
fn span_text(src: &str, err: &syn::Error) -> String {
  let start = err.span().start();
  let end = err.span().end();
  let lines: Vec<&str> = src.lines().collect();
  assert!(start.line >= 1 && end.line >= start.line);
  if start.line == end.line {
    let line = lines[start.line - 1];
    line
      .chars()
      .skip(start.column)
      .take(end.column - start.column)
      .collect()
  } else {
    let mut out = String::new();
    for line_no in start.line..=end.line {
      let line = lines[line_no - 1];
      if line_no == start.line {
        out.extend(line.chars().skip(start.column));
        out.push('\n');
      } else if line_no == end.line {
        out.extend(line.chars().take(end.column));
      } else {
        out.push_str(line);
        out.push('\n');
      }
    }
    out
  }
}

// ---- Plan Task 9 required tests ----

#[test]
fn value_forms_bare_and_quoted_agree() {
  let bare = parse_struct(
    r#"
    #[vitrina(
      crate = my::vitrina,
      view = copy,
      get(by = ref, vis = pub(crate), bound = T: Clone, bound = U: Debug),
      set(vis = pub(self)),
    )]
    pub struct S<T, U> {
      #[vitrina(
        rename = label,
        get(name = label_bytes, type = &[u8], fn = <[u8]>::len),
        set(name = set_label_str, type = &str, fn = parse_label, try, error = LabelError),
      )]
      name: String,
      _t: core::marker::PhantomData<(T, U)>,
    }
    "#,
  );

  let quoted = parse_struct(
    r#"
    #[vitrina(
      crate = "my::vitrina",
      view = "copy",
      get(by = "ref", vis = "pub(crate)", bound = "T: Clone, U: Debug"),
      set(vis = "pub(self)"),
    )]
    pub struct S<T, U> {
      #[vitrina(
        rename = "label",
        get(name = "label_bytes", type = "&[u8]", fn = "<[u8]>::len"),
        set(name = "set_label_str", type = "&str", fn = "parse_label", try, error = "LabelError"),
      )]
      name: String,
      _t: core::marker::PhantomData<(T, U)>,
    }
    "#,
  );

  assert_eq!(bare, quoted);
}

#[test]
fn value_expr_only_in_value() {
  let model = parse_struct(
    r#"
    #[vitrina(new(name = with_cap, args(cap: usize)))]
    pub struct S {
      #[vitrina(default(value = "abc"))]
      s: &'static str,
      #[vitrina(default = "Vec::new")]
      quoted_path: Vec<u8>,
      #[vitrina(default = Vec::new)]
      bare_path: Vec<u8>,
      #[vitrina(default(path = "Vec::new"))]
      explicit_path: Vec<u8>,
      #[vitrina(default(value = { let n = 3; n * 2 }))]
      computed: usize,
      #[vitrina(new(ctor = with_cap, init(value = Vec::with_capacity(cap))))]
      items: Vec<u8>,
      #[vitrina(new(ctor = with_cap, init = "Vec::new"))]
      extra: Vec<u8>,
    }
    "#,
  );

  let f = model.fields();
  assert_eq!(
    f[0].default().unwrap().source(),
    &DefaultSource::Value(parse_quote!("abc"))
  );
  let expected_path = DefaultSource::Path(parse_quote!(Vec::new));
  assert_eq!(f[1].default().unwrap().source(), &expected_path);
  assert_eq!(f[2].default().unwrap().source(), &expected_path);
  assert_eq!(f[3].default().unwrap().source(), &expected_path);
  assert_eq!(
    f[4].default().unwrap().source(),
    &DefaultSource::Value(parse_quote!({
      let n = 3;
      n * 2
    }))
  );
  assert_eq!(
    f[5].ctor_roles()[0].init(),
    Some(&Init::Value(parse_quote!(Vec::with_capacity(cap))))
  );
  assert_eq!(
    f[6].ctor_roles()[0].init(),
    Some(&Init::Path(parse_quote!(Vec::new)))
  );
}

#[test]
fn keyword_words_parse() {
  let model = parse_struct(
    r#"
    #[vitrina(crate = ::my_vitrina, view = ref, get(const), ref, mut, ref_mut, into)]
    pub struct S {
      #[vitrina(
        get(by = ref, const),
        ref(const),
        mut(const),
        ref_mut(const),
        set(type = &str, fn = parse_x, try, error = MyErr),
      )]
      x: String,
    }
    "#,
  );

  assert_eq!(model.crate_path(), &parse_quote!(::my_vitrina));
  assert_eq!(model.view_impl(), ViewImpl::ByRef);
  let merged = model.merge_field(0).unwrap();
  assert_eq!(merged.families().getters().len(), 1);
  assert_eq!(
    merged.families().getters()[0].view(),
    Some(&ViewSpec::ByRef)
  );
  assert_eq!(merged.families().refs().len(), 1);
  assert_eq!(merged.families().muts().len(), 1);
  assert_eq!(merged.families().ref_muts().len(), 1);
  assert_eq!(merged.families().intos().len(), 1);
  assert_eq!(merged.families().setters().len(), 1);
}

#[test]
fn merge_through_grammar() {
  let model = parse_struct(
    r#"
    #[vitrina(get(const, vis = pub(crate), attrs(inline), bound = T: Clone))]
    #[vitrina(set(into, vis = pub(crate), attrs(inline)))]
    pub struct S<T> {
      #[vitrina(
        get(const = false, attrs(cold), bound = T: Copy),
        set(into = false),
        set(name = set_x_str, type = &str, fn = parse_t, try, error = ErrT),
      )]
      x: T,
    }
    "#,
  );

  let merged = model.merge_field(0).unwrap();
  let get = &merged.families().getters()[0];
  assert_eq!(get.common().constness(), Some(false));
  assert_eq!(get.common().vis(), Some(&parse_quote!(pub(crate))));
  assert_eq!(
    get.common().attrs(),
    &[parse_quote!(#[inline]), parse_quote!(#[cold])]
  );
  assert_eq!(
    get.common().bounds(),
    &[parse_quote!(T: Clone), parse_quote!(T: Copy)]
  );

  let setters = merged.families().setters();
  assert_eq!(setters.len(), 2);
  assert_eq!(setters[0].conversion(), Some(&Conversion::None));
  assert_eq!(setters[0].common().vis(), Some(&parse_quote!(pub(crate))));
  assert_eq!(setters[1].common().name(), Some(&parse_quote!(set_x_str)));
  // Extra named entry inherits ONLY visibility.
  assert_eq!(setters[1].common().vis(), Some(&parse_quote!(pub(crate))));
  assert!(setters[1].common().attrs().is_empty());
}

#[test]
fn ctor_selector_parses() {
  let model = parse_struct(
    r#"
    #[vitrina(
      new(const),
      new(name = with_capacity, args(cap: usize)),
      try_new(error = ConfigError),
      default,
    )]
    pub struct Pool {
      #[vitrina(new(ctor = try_new, type = &str, fn = parse_name, try))]
      name: Name,
      #[vitrina(default(value = 8))]
      size: usize,
      #[vitrina(default = Vec::new, new(ctor = with_capacity, init(value = Vec::with_capacity(cap))))]
      items: Vec<Item>,
      #[vitrina(default(value = 3), new(arg))]
      retries: u32,
    }
    "#,
  );

  assert_eq!(model.ctors().len(), 3);
  assert_eq!(model.ctors()[0].name(), "new");
  assert_eq!(model.ctors()[0].common().constness(), Some(true));
  assert_eq!(model.ctors()[1].name(), "with_capacity");
  assert_eq!(model.ctors()[1].args().len(), 1);
  assert_eq!(model.ctors()[1].args()[0].name(), "cap");
  assert_eq!(model.ctors()[2].name(), "try_new");
  assert_eq!(model.ctors()[2].error(), Some(&parse_quote!(ConfigError)));
  assert_eq!(model.default().unwrap().mode(), &DefaultMode::Auto);

  assert_eq!(
    model.fields()[0].ctor_roles()[0].ctor(),
    Some(&parse_quote!(try_new))
  );
  assert!(model.fields()[3].ctor_roles()[0].arg());
}

#[test]
fn collision_x_and_x_ref_refused() {
  let src = r#"
    pub struct S {
      #[vitrina(ref)]
      x: u8,
      x_ref: u8,
    }
  "#;
  let err = parse_err(src);
  let msg = err.to_string();
  assert!(
    msg.contains("x_ref"),
    "missing colliding field/method: {msg}"
  );
  assert!(msg.contains("field `x`"), "missing first field: {msg}");
  assert_eq!(span_text(src, &err), "x_ref");
}

#[test]
fn tuple_struct_needs_rename() {
  let src = r#"
    pub struct Pair(u8, u16);
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("rename"), "got: {err}");
  assert_eq!(span_text(src, &err), "u8");

  // Renaming each active field passes.
  let ok = parse_struct(
    r#"
    pub struct Pair(
      #[vitrina(rename = first)] u8,
      #[vitrina(rename = second)] u16,
    );
    "#,
  );
  assert_eq!(ok.shape(), StructShape::Tuple);
  assert_eq!(ok.fields()[0].ident(), &FieldIdent::Index(0));
  assert_eq!(ok.fields()[0].rename(), Some(&parse_quote!(first)));
  assert_eq!(ok.fields()[1].ident(), &FieldIdent::Index(1));
  assert_eq!(ok.fields()[1].rename(), Some(&parse_quote!(second)));

  // Newtype needs no rename (uses `inner`).
  let newtype = parse_struct("pub struct Port(u16);");
  assert_eq!(newtype.shape(), StructShape::Tuple);
  assert_eq!(newtype.fields().len(), 1);
  assert_eq!(newtype.fields()[0].rename(), None);

  // Multi-field tuple struct generating nothing needs no rename.
  let skipped = parse_struct("#[vitrina(skip(get))] pub struct Pair(u8, u16);");
  assert_eq!(skipped.fields().len(), 2);

  // Multi-field tuple struct with a constructor parameter still needs rename.
  let ctor_err = parse_err("#[vitrina(skip(get), new)] pub struct Pair(u8, u16);");
  assert!(ctor_err.to_string().contains("rename"), "got: {ctor_err}");
}

#[test]
fn unknown_word_spans_the_word() {
  let src = r#"
    #[vitrina(bogus_word)]
    pub struct S {
      x: u8,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("bogus_word"), "got: {err}");
  assert_eq!(span_text(src, &err), "bogus_word");
}

// ---- Direction rulings (2026-12-11 & §21 rev 5) ----

#[test]
fn chain_option_is_rejected() {
  let type_src = "#[vitrina(set(chain))] pub struct S { x: u8 }";
  let err = parse_err(type_src);
  assert!(err.to_string().contains("chain"), "got: {err}");
  assert_eq!(span_text(type_src, &err), "chain");

  let field_src = "pub struct S { #[vitrina(set(chain))] x: u8 }";
  let err = parse_err(field_src);
  assert!(err.to_string().contains("chain"), "got: {err}");
  assert_eq!(span_text(field_src, &err), "chain");

  let vec_src = "pub struct S { #[vitrina(vec(chain))] x: Vec<u8> }";
  let err = parse_err(vec_src);
  assert!(err.to_string().contains("chain"), "got: {err}");
  assert_eq!(span_text(vec_src, &err), "chain");
}

// ---- Shape words: `option` and `vec` (§20.1, §20.2) ----

#[test]
fn option_and_vec_words_and_row_switches() {
  let model = parse_struct(
    r#"
    #[vitrina(set, with, clear, without, vec(len, remove = false, take = false))]
    pub struct S<T> {
      #[vitrina(option, maybe_set, maybe_with, clear(const))]
      timeout: Option<u64>,
      #[vitrina(vec(
        item = tag,
        is_empty,
        at,
        at_mut,
        contains,
        iter,
        iter_mut,
        push(rename = add_tag, vis = pub(crate), attrs(inline), doc = "Appends a tag.", bound = T: Clone),
        with = false,
        pop = false,
        extend,
        insert,
        retain,
        truncate,
        take(rename = drain_tags),
      ))]
      tags: Vec<T>,
    }
    "#,
  );

  assert!(matches!(model.fields()[0].shape(), FieldShape::Option(_)));
  let opt_merged = model.merge_field(0).unwrap();
  // `option` switches on `ref` and `ref_mut`.
  assert_eq!(opt_merged.families().refs().len(), 1);
  assert_eq!(opt_merged.families().ref_muts().len(), 1);
  assert_eq!(opt_merged.families().setters()[0].wrap_some(), Some(true));
  assert_eq!(opt_merged.families().withs()[0].wrap_some(), Some(true));
  assert_eq!(opt_merged.families().maybe_sets().len(), 1);
  assert_eq!(opt_merged.families().maybe_withs().len(), 1);

  match model.fields()[1].shape() {
    FieldShape::Vec(vs) => assert_eq!(vs.singular(), Some(&parse_quote!(tag))),
    other => panic!("expected Vec shape, got {other:?}"),
  }
  let vec_merged = model.merge_field(1).unwrap();
  let table = vec_merged.families().vec();
  assert_eq!(table.row(VecKey::Len).enabled(), Some(true));
  assert_eq!(table.row(VecKey::IsEmpty).enabled(), Some(true));
  assert_eq!(table.row(VecKey::Remove).enabled(), Some(false));
  assert_eq!(table.row(VecKey::With).enabled(), Some(false));
  assert_eq!(table.row(VecKey::Pop).enabled(), Some(false));
  assert_eq!(
    table.row(VecKey::Push).common().rename(),
    Some(&parse_quote!(add_tag))
  );
  assert_eq!(
    table.row(VecKey::Push).common().vis(),
    Some(&parse_quote!(pub(crate)))
  );
  assert_eq!(
    table.row(VecKey::Push).common().doc(),
    Some("Appends a tag.")
  );
  // Field-level `vec(take(rename = drain_tags))` overrides type-level `vec(take = false)`.
  assert_eq!(vec_merged.families().takes().len(), 1);
  assert_eq!(
    vec_merged.families().takes()[0].common().rename(),
    Some(&parse_quote!(drain_tags))
  );
}

#[test]
fn vec_type_level_take_false_only_skips_take() {
  let model = parse_struct(
    r#"
    #[vitrina(vec(take = false))]
    pub struct S {
      plain: u8,
      #[vitrina(vec)]
      items: Vec<u8>,
    }
    "#,
  );
  assert!(model.merge_field(0).unwrap().families().takes().is_empty());
  assert!(model.merge_field(1).unwrap().families().takes().is_empty());
}

#[test]
fn vec_type_level_take_true_does_not_enable_take_on_plain_field() {
  let model = parse_struct(
    r#"
    #[vitrina(vec(take = true))]
    pub struct S {
      plain: u8,
      #[vitrina(vec)]
      items: Vec<u8>,
    }
    "#,
  );
  assert!(model.merge_field(0).unwrap().families().takes().is_empty());
  assert_eq!(model.merge_field(1).unwrap().families().takes().len(), 1);
}

#[test]
fn vec_and_option_refusals_with_spans() {
  let src = "pub struct S { #[vitrina(option, vec)] x: Option<Vec<u8>> }";
  let err = parse_err(src);
  assert!(err.to_string().contains("`option` and `vec`"), "got: {err}");
  assert_eq!(span_text(src, &err), "vec");

  let src = "pub struct S { #[vitrina(vec(unknown_key))] x: Vec<u8> }";
  let err = parse_err(src);
  assert!(err.to_string().contains("unknown_key"), "got: {err}");
  assert_eq!(span_text(src, &err), "unknown_key");

  let src = "#[vitrina(vec(item = tag))] pub struct S { x: Vec<u8> }";
  let err = parse_err(src);
  assert!(err.to_string().contains("item"), "got: {err}");
  assert_eq!(span_text(src, &err), "item");

  let src = "#[vitrina(vec(push(vis = pub)))] pub struct S { x: Vec<u8> }";
  let err = parse_err(src);
  assert!(err.to_string().contains("vis"), "got: {err}");
  assert_eq!(span_text(src, &err), "vis");

  let src = "pub struct S { #[vitrina(vec(push(const)))] x: Vec<u8> }";
  let err = parse_err(src);
  assert!(err.to_string().contains("never const"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");

  let src = "pub struct S { #[vitrina(vec(with))] x: Vec<u8> }";
  let err = parse_err(src);
  assert!(err.to_string().contains("item"), "got: {err}");
  assert_eq!(span_text(src, &err), "with");

  let src = "pub struct S { #[vitrina(maybe_set)] x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("option"), "got: {err}");
  assert_eq!(span_text(src, &err), "maybe_set");

  let src = "pub struct S { #[vitrina(vec(take = false), take)] x: Vec<u8> }";
  let err = parse_err(src);
  assert!(err.to_string().contains("skip"), "got: {err}");
  assert_eq!(span_text(src, &err), "take");
}

// ---- Enum grammar & string forms (§11, §20.7) ----

#[test]
fn enum_variant_helpers_and_string_forms() {
  let model = parse_enum(
    r#"
    #[vitrina(
      crate = my::vitrina,
      view = copy,
      as_str(rename = as_code, vis = pub(crate), const = false, doc = "Returns code."),
      display,
      from_str(ignore_case, trim, error = RoleParseErr, try_from = false),
      rename_all = "SCREAMING_SNAKE_CASE",
    )]
    pub enum Role {
      #[vitrina(str = "ADMIN", alias = "root", alias = "super_user", is(rename = is_administrator))]
      Admin,
      #[vitrina(rename = regular_member)]
      UserPost,
    }
    "#,
  );

  assert_eq!(model.crate_path(), &parse_quote!(my::vitrina));
  assert_eq!(model.view_impl(), ViewImpl::ByCopy);
  assert!(model.display());
  assert_eq!(model.rename_all(), Some(RenameRule::ScreamingSnake));

  let as_str = model.as_str().unwrap();
  assert_eq!(as_str.common().rename(), Some(&parse_quote!(as_code)));
  assert_eq!(as_str.common().constness(), Some(false));
  assert_eq!(as_str.common().doc(), Some("Returns code."));

  let from_str = model.parse().unwrap();
  assert_eq!(from_str.mode(), FromStrMode::IgnoreCase);
  assert!(from_str.trim());
  assert_eq!(from_str.error(), Some(&parse_quote!(RoleParseErr)));
  assert!(!from_str.try_from());

  assert_eq!(model.variants()[0].str(), Some("ADMIN"));
  assert_eq!(model.variants()[0].aliases(), &["root", "super_user"]);
  assert_eq!(
    model.variants()[1].rename(),
    Some(&parse_quote!(regular_member))
  );
  assert_eq!(model.variant_string(1), "USER_POST");
}

#[test]
fn enum_newtype_unwrap_and_skips() {
  let model = parse_enum(
    r#"
    #[vitrina(unwrap, try_unwrap, skip(is))]
    pub enum Value {
      Null,
      #[vitrina(is, unwrap(const), try_unwrap(rename = into_int))]
      Int(i64),
    }
    "#,
  );
  assert!(model.defaults().skips_family(VariantFamily::Is));
  let v0 = model.merge_variant(0).unwrap();
  assert!(v0.families().predicates().is_empty());
  assert!(v0.families().unwraps().is_empty());

  let v1 = model.merge_variant(1).unwrap();
  assert_eq!(v1.families().predicates().len(), 1);
  assert_eq!(v1.families().unwraps()[0].common().constness(), Some(true));
  assert_eq!(
    v1.families().try_unwraps()[0].common().rename(),
    Some(&parse_quote!(into_int))
  );
}

#[test]
fn enum_refusals_with_spans() {
  // Struct variant refused.
  let src = "pub enum E { A { x: u8 } }";
  let err = parse_err(src);
  assert!(err.to_string().contains("named fields"), "got: {err}");

  // Multi-field tuple variant refused.
  let src = "pub enum E { A(u8, u16) }";
  let err = parse_err(src);
  assert!(err.to_string().contains("several fields"), "got: {err}");

  // Zero-field tuple variant refused.
  let src = "pub enum E { A() }";
  let err = parse_err(src);
  assert!(err.to_string().contains("payload"), "got: {err}");

  // `display` without `as_str`.
  let src = "#[vitrina(display)] pub enum E { A }";
  let err = parse_err(src);
  assert!(err.to_string().contains("as_str"), "got: {err}");
  assert_eq!(span_text(src, &err), "display");

  // `alias` without `from_str`.
  let src = r#"#[vitrina(as_str)] pub enum E { #[vitrina(alias = "a")] A }"#;
  let err = parse_err(src);
  assert!(err.to_string().contains("from_str"), "got: {err}");
  assert_eq!(span_text(src, &err), "alias");

  // `rename_all` without `as_str` / `from_str`.
  let src = r#"#[vitrina(rename_all = "snake_case")] pub enum E { A }"#;
  let err = parse_err(src);
  assert!(err.to_string().contains("as_str"), "got: {err}");
  assert_eq!(span_text(src, &err), "rename_all");

  // `from_str` string collision spans the colliding `str` literal.
  let src = r#"
    #[vitrina(from_str(ignore_case))]
    pub enum E {
      UserPost,
      #[vitrina(str = "user-post")]
      Other,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("UserPost"), "got: {err}");
  assert_eq!(span_text(src, &err), r#""user-post""#);

  // `unwrap` on unit variant.
  let src = "pub enum E { #[vitrina(unwrap)] A }";
  let err = parse_err(src);
  assert!(err.to_string().contains("unit variant"), "got: {err}");
  assert_eq!(span_text(src, &err), "unwrap");

  // Struct family on enum.
  let src = "#[vitrina(set)] pub enum E { A }";
  let err = parse_err(src);
  assert!(err.to_string().contains("does not apply"), "got: {err}");
  assert_eq!(span_text(src, &err), "set");

  // `#[vitrina]` on payload field inside newtype variant.
  let src = "pub enum E { A(#[vitrina(get)] u8) }";
  let err = parse_err(src);
  assert!(err.to_string().contains("variant"), "got: {err}");
}

// ---- Refusals & span precision (F12, F13, F18, Task 9) ----

#[test]
fn grammar_and_model_refusals_preserve_spans() {
  // Union refused.
  let src = "pub union U { a: u8, b: u16 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("union"), "got: {err}");
  assert_eq!(span_text(src, &err), "union");

  // `ctor` outside `new` (field top-level, type-level, inside `set`).
  let src = "pub struct S { #[vitrina(ctor = new)] x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("ctor"), "got: {err}");
  assert_eq!(span_text(src, &err), "ctor");

  let src = "pub struct S { #[vitrina(set(ctor = new))] x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("ctor"), "got: {err}");
  assert_eq!(span_text(src, &err), "ctor");

  // `try_new` without `error`.
  let src = "#[vitrina(try_new)] pub struct S { x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("error = E"), "got: {err}");
  assert_eq!(span_text(src, &err), "try_new");

  // Duplicate single-value option in one entry.
  let src = "pub struct S { #[vitrina(get(vis = pub, vis = pub(crate)))] x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("twice"), "got: {err}");
  assert_eq!(span_text(src, &err), "vis");

  // Duplicate single-value option across two unnamed field entries (F12 rule 6).
  let src = "pub struct S { #[vitrina(set(const), set(const = false))] x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("twice"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");

  // Disjoint unnamed entries on one field DO merge cleanly (F12 rule 6).
  let ok = parse_struct(
    "pub struct S { #[vitrina(set(const, attrs(inline)), set(vis = pub(crate), attrs(cold)))] x: u8 }",
  );
  let merged = ok.merge_field(0).unwrap();
  assert_eq!(merged.families().setters().len(), 1);
  assert_eq!(
    merged.families().setters()[0].common().constness(),
    Some(true)
  );
  assert_eq!(
    merged.families().setters()[0].common().vis(),
    Some(&parse_quote!(pub(crate)))
  );
  assert_eq!(merged.families().setters()[0].common().attrs().len(), 2);

  // `fn` without `type` on getter; `type` without `fn` on setter (F12 rule 4).
  let src = "pub struct S { #[vitrina(get(fn = String::as_str))] x: String }";
  let err = parse_err(src);
  assert!(err.to_string().contains("type"), "got: {err}");
  assert_eq!(span_text(src, &err), "fn");

  let src = "pub struct S { #[vitrina(set(type = &str))] x: String }";
  let err = parse_err(src);
  assert!(err.to_string().contains("fn"), "got: {err}");
  assert_eq!(span_text(src, &err), "type");

  // `type` without `fn` on getter IS `ViewSpec::TraitAs`.
  let ok = parse_struct("pub struct S { #[vitrina(get(type = &str))] x: String }");
  assert_eq!(
    ok.fields()[0].families().getters()[0].view(),
    Some(&ViewSpec::TraitAs(parse_quote!(&str)))
  );

  // `fn` without `type` on setter IS valid (parameter is field type).
  let ok = parse_struct("pub struct S { #[vitrina(set(fn = normalize))] x: String }");
  assert!(matches!(
    ok.fields()[0].families().setters()[0].conversion(),
    Some(Conversion::Fn(_))
  ));

  // `try` on setter without `error`.
  let src = "pub struct S { #[vitrina(set(fn = parse, try))] x: u16 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("error = E"), "got: {err}");
  assert_eq!(span_text(src, &err), "try");

  // `error` on setter without `try`/`try_into`.
  let src = "pub struct S { #[vitrina(set(fn = parse, error = MyErr))] x: u16 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("try"), "got: {err}");
  assert_eq!(span_text(src, &err), "error");

  // Bare generic under type-level `const` maps back to the originating type-level `const`.
  let src = "#[vitrina(get(const))] pub struct S<T> { any: T }";
  let err = parse_err(src);
  assert!(err.to_string().contains("const = false"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");

  // `const` with `into`.
  let src = "pub struct S { #[vitrina(set(const, into))] x: String }";
  let err = parse_err(src);
  assert!(err.to_string().contains("const = false"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");

  // Type-level option refusals.
  let src = "#[vitrina(get(rename = foo))] pub struct S { x: u8 }";
  let err = parse_err(src);
  assert!(
    err.to_string().contains("not allowed at type level"),
    "got: {err}"
  );
  assert_eq!(span_text(src, &err), "rename");

  let src = "#[vitrina(set(error = E))] pub struct S { x: u8 }";
  let err = parse_err(src);
  assert!(
    err.to_string().contains("not allowed at type level"),
    "got: {err}"
  );
  assert_eq!(span_text(src, &err), "error");

  // Unit struct refuses family words and `skip`, accepts `new` / `default` / `crate` / `view` / `debug`.
  let ok =
    parse_struct(r#"#[vitrina(new(const), default, view = copy, debug = stdout)] pub struct U;"#);
  assert_eq!(ok.shape(), StructShape::Unit);
  assert_eq!(ok.debug(), Some(&DebugOut::Stdout));

  let src = "#[vitrina(set)] pub struct U;";
  let err = parse_err(src);
  assert!(err.to_string().contains("unit struct"), "got: {err}");
  assert_eq!(span_text(src, &err), "set");

  let src = "#[vitrina(skip)] pub struct U;";
  let err = parse_err(src);
  assert!(err.to_string().contains("unit struct"), "got: {err}");
  assert_eq!(span_text(src, &err), "skip");

  // `default(new = ...)` naming unknown, parameterized, or fallible constructor.
  let src = "#[vitrina(default(new = missing))] pub struct S { x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("missing"), "got: {err}");
  assert_eq!(span_text(src, &err), "new");

  let src = "#[vitrina(new, default(new = new))] pub struct S { x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("parameters"), "got: {err}");
  assert_eq!(span_text(src, &err), "new");

  // `default(fn(rename = ...))` and `default(const(const))` refused.
  let src = "pub struct S { #[vitrina(default(value = 1, fn(rename = x)))] a: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("rename"), "got: {err}");
  assert_eq!(span_text(src, &err), "rename");

  let src = "pub struct S { #[vitrina(default(value = 1, const(const)))] a: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("const"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");

  // Empty quoted vis rejected; invalid pub(...) restriction rejected.
  let src = r#"pub struct S { #[vitrina(get(vis = ""))] a: u8 }"#;
  let err = parse_err(src);
  assert!(err.to_string().contains("visibility"), "got: {err}");

  let src = "pub struct S { #[vitrina(get(vis = pub(bogus)))] a: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("visibility"), "got: {err}");

  // Generated generic parameter collision (`__VitrinaV`, `__VitrinaI`, `'__vitrina`).
  let src = "pub struct S<__VitrinaV> { #[vitrina(set(try_into))] x: __VitrinaV }";
  let err = parse_err(src);
  assert!(err.to_string().contains("__VitrinaV"), "got: {err}");
  assert_eq!(span_text(src, &err), "__VitrinaV");

  let src = "pub struct S<const __VitrinaI: usize> { #[vitrina(vec(contains))] items: Vec<u8> }";
  let err = parse_err(src);
  assert!(err.to_string().contains("__VitrinaI"), "got: {err}");
  assert_eq!(span_text(src, &err), "__VitrinaI");

  let src = "#[vitrina(from_str)] pub enum E<'__vitrina> { A }";
  let err = parse_err(src);
  assert!(err.to_string().contains("__vitrina"), "got: {err}");
  assert_eq!(span_text(src, &err), "__vitrina");
}

// ---- Extended conflict checks ----

#[test]
fn extended_method_and_ctor_param_collisions() {
  // `vec(item = tag)` `with_tag` colliding with sibling `tag` field's `with` (`with_tag`).
  let src = r#"
    pub struct S {
      #[vitrina(vec(item = tag))]
      tags: Vec<String>,
      #[vitrina(with)]
      tag: String,
    }
  "#;
  let err = parse_err(src);
  let msg = err.to_string();
  assert!(msg.contains("with_tag"), "got: {msg}");
  assert!(msg.contains("tags"), "got: {msg}");
  assert!(msg.contains("tag"), "got: {msg}");

  // Bare `vec` + `with` does NOT collide (append builder only under `item = ...`).
  let ok = parse_struct("pub struct S { #[vitrina(vec, with)] tags: Vec<String> }");
  assert_eq!(ok.fields().len(), 1);

  // Constructor colliding with getter.
  let src = r#"
    #[vitrina(new(name = port))]
    pub struct S {
      port: u16,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("port"), "got: {err}");

  // `default_x` colliding with field `default_x`.
  let src = r#"
    pub struct S {
      #[vitrina(default(value = 1, fn))]
      x: u8,
      default_x: u8,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("default_x"), "got: {err}");

  // Constructor `args(cap: usize)` colliding with field parameter `cap` (F18).
  let src = r#"
    #[vitrina(new(args(cap: usize)))]
    pub struct S {
      cap: usize,
    }
  "#;
  let err = parse_err(src);
  let msg = err.to_string();
  assert!(msg.contains("cap"), "got: {msg}");
  assert!(msg.contains("field `cap`"), "got: {msg}");
  assert_eq!(span_text(src, &err), "cap");

  // Raw keyword field `r#type` collides with `type_` (`type_()` getter).
  let src = r#"
    pub struct S {
      r#type: u8,
      type_: u8,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("type_"), "got: {err}");

  // Enum snake_case collision (`FooBar` vs `Foo_Bar` both yield `is_foo_bar`).
  let src = r#"
    pub enum E {
      FooBar,
      Foo_Bar,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("is_foo_bar"), "got: {err}");

  // Enum `is(rename = as_str)` colliding with `as_str`.
  let src = r#"
    #[vitrina(as_str)]
    pub enum E {
      #[vitrina(is(rename = as_str))]
      A,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("as_str"), "got: {err}");

  // Unresolved `#[cfg]` methods (whether distinct or identical when not known active) do NOT
  // falsely reject; when the surviving derive input proves the guard active, they DO collide.
  let ok = parse_struct(
    r#"
    pub struct S {
      #[vitrina(
        get(name = alt, attrs(cfg(feature = "a"))),
        get(name = alt, attrs(cfg(feature = "b"))),
      )]
      x: u8,
    }
    "#,
  );
  assert_eq!(ok.fields()[0].families().getters().len(), 2);

  let ok_unresolved_equal = parse_struct(
    r#"
    #[vitrina(get(attrs(cfg(unix))))]
    pub struct S {
      read: u8,
      #[vitrina(get(rename = read))]
      other: u8,
    }
    "#,
  );
  assert_eq!(ok_unresolved_equal.fields().len(), 2);

  let err = parse_err(
    r#"
    pub struct S {
      #[cfg(feature = "a")]
      #[vitrina(
        get(name = alt, attrs(cfg(feature = "a"))),
        get(name = alt, attrs(cfg(feature = "a"))),
      )]
      x: u8,
    }
    "#,
  );
  assert!(err.to_string().contains("alt"), "got: {err}");
}

// ---- Doc-string normalization & foreign attributes (Task 4 convention) ----

#[test]
fn doc_normalization_and_foreign_attrs_preserved() {
  let model = parse_struct(
    r#"
    /// Item summary.
    ///
    ///   Indented line.
    #[derive(Debug, Clone)]
    #[repr(C)]
    #[doc(hidden)]
    #[vitrina(debug = "out/s.rs")]
    pub struct S {
      /// Field doc.
      ///
      /// Second line.
      #[cfg(feature = "extra")]
      #[deprecated = "use y"]
      #[serde(rename = "field_x")]
      x: u8,
    }
    "#,
  );

  assert_eq!(model.docs(), &["Item summary.", "", "  Indented line."]);
  assert_eq!(model.derives(), &[parse_quote!(Debug), parse_quote!(Clone)]);
  assert_eq!(model.item_attrs().len(), 2);
  assert_eq!(
    model.debug(),
    Some(&DebugOut::Path(Path::new("out/s.rs").to_path_buf()))
  );

  let field = &model.fields()[0];
  assert_eq!(field.docs(), &["Field doc.", "", "Second line."]);
  assert!(field.cfgs().is_empty());
  assert_eq!(field.attrs().len(), 2);
}

#[test]
fn default_modes_and_type_level_skip() {
  let model = parse_struct(
    r#"
    #[vitrina(skip(get), default(fields, bound = T: Default))]
    pub struct S<T> {
      #[vitrina(default(value = 8, fn(name = custom_size, vis = pub(crate), const), const(name = CUSTOM_SIZE)))]
      size: usize,
      #[vitrina(get)]
      val: T,
    }
    "#,
  );

  assert!(model.defaults().skips_family(Family::Get));
  assert_eq!(model.default().unwrap().mode(), &DefaultMode::Fields);
  assert_eq!(
    model.default().unwrap().bounds(),
    &[parse_quote!(T: Default)]
  );

  let f0 = model.merge_field(0).unwrap();
  assert!(f0.families().getters().is_empty());
  let fd = f0.default().unwrap();
  assert_eq!(
    fd.func().unwrap().common().name(),
    Some(&parse_quote!(custom_size))
  );
  assert_eq!(fd.func().unwrap().common().constness(), Some(true));
  assert_eq!(
    fd.constant().unwrap().common().name(),
    Some(&parse_quote!(CUSTOM_SIZE))
  );

  // Field entry switches `get` back on despite type-level `skip(get)`.
  let f1 = model.merge_field(1).unwrap();
  assert_eq!(f1.families().getters().len(), 1);
}

// ---- Entry merging, collisions, and exact span mapping ----

#[test]
fn disjoint_unnamed_entries_merge_before_validation() {
  // Getter `type` and `fn` split across unnamed entries and across attributes (F12 rule 6).
  let model = parse_struct(
    r#"
    pub struct S {
      #[vitrina(get(type = &str))]
      #[vitrina(get(fn = String::as_str, vis = pub(crate)))]
      a: String,
      #[vitrina(
        set(type = &str),
        set(fn = parse_b),
        set(try),
        set(error = ParseErr),
      )]
      b: u32,
      #[vitrina(with(try_into), with(error = ConvErr))]
      c: u64,
    }
    "#,
  );

  let fa = model.merge_field(0).unwrap();
  assert_eq!(fa.families().getters().len(), 1);
  assert!(matches!(
    fa.families().getters()[0].view(),
    Some(ViewSpec::Pinned(_))
  ));
  assert_eq!(
    fa.families().getters()[0].common().vis(),
    Some(&parse_quote!(pub(crate)))
  );

  let fb = model.merge_field(1).unwrap();
  assert_eq!(fb.families().setters().len(), 1);
  match fb.families().setters()[0].conversion() {
    Some(Conversion::Fn(fc)) => {
      assert_eq!(fc.ty(), Some(&parse_quote!(&str)));
      assert!(fc.fallible());
      assert_eq!(fc.error(), Some(&parse_quote!(ParseErr)));
    }
    other => panic!("expected Fn conversion, got {other:?}"),
  }

  let fc = model.merge_field(2).unwrap();
  assert_eq!(fc.families().withs().len(), 1);
  match fc.families().withs()[0].conversion() {
    Some(Conversion::TryInto(ti)) => {
      assert_eq!(ti.error(), Some(&parse_quote!(ConvErr)));
    }
    other => panic!("expected TryInto conversion, got {other:?}"),
  }

  // Named entries stay independent of unnamed entries.
  let src = r#"
    pub struct S {
      #[vitrina(get(type = &str), get(name = raw_str, fn = String::as_str))]
      a: String,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("type"), "got: {err}");
  assert_eq!(span_text(src, &err), "fn");

  let src = r#"
    pub struct S {
      #[vitrina(set(name = from_str, fn = parse_b), set(type = &str))]
      b: u32,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("fn"), "got: {err}");
  assert_eq!(span_text(src, &err), "type");

  // Duplicate single-value option across unnamed entries spans the second token.
  let src = "pub struct S { #[vitrina(get(type = &str), get(type = &[u8]))] a: String }";
  let err = parse_err(src);
  assert!(err.to_string().contains("twice"), "got: {err}");
  assert_eq!(span_text(src, &err), "type");

  // Conflicting conversion across unnamed entries spans the second option.
  let src = "pub struct S { #[vitrina(set(fn = parse), set(into))] a: u32 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("into"), "got: {err}");
  assert_eq!(span_text(src, &err), "into");
}

#[test]
fn conditional_ctor_param_overlap_under_cfg_attr_defers_to_codegen() {
  // Two named fields whose `cfg_attr` existence predicates do not both always hold do not trigger
  // an unconditional constructor parameter collision at parse time.
  let model = parse_struct(
    r#"
    #[vitrina(new, skip(get))]
    pub struct S {
      #[cfg_attr(feature = "a", cfg(any()))]
      r#type: u8,
      #[cfg_attr(feature = "a", cfg(any()))]
      type_: u8,
    }
    "#,
  );
  assert!(
    model.emit_impls().is_ok(),
    "codegen should emit cfg-guarded constructor without error"
  );
}

#[test]
fn reserved_vitrina_prefix_is_refused_with_exact_spans() {
  // User identifiers starting with `__vitrina` (case-insensitive, after unrawing) are refused
  // centrally by `ModelError` (`Rule::ReservedName`) with the offending identifier's span.
  let cases: &[(&str, &str)] = &[
    (
      r#"
      pub enum E {
        #[vitrina(unwrap(rename = __vitrina_variant_name))]
        A(u8),
        B,
      }
      "#,
      "__vitrina_variant_name",
    ),
    (
      r#"
      pub enum E {
        __vitrina_variant_name(u8),
        B,
      }
      "#,
      "__vitrina_variant_name",
    ),
    (
      r#"
      #[vitrina(as_str, display, from_str(rename = __vitrina_as_str))]
      pub enum E {
        A,
      }
      "#,
      "__vitrina_as_str",
    ),
    (
      r#"
      #[vitrina(new)]
      pub struct S {
        #[vitrina(default(value = 1 + 1), get(rename = __vitrina_ctor_0_0))]
        x: u8,
      }
      "#,
      "__vitrina_ctor_0_0",
    ),
    (
      r#"
      #[vitrina(new(args(__vitrina_x: u8)))]
      pub struct S {
        x: u8,
      }
      "#,
      "__vitrina_x",
    ),
    (
      r#"
      #[vitrina(new)]
      pub struct Pool<const __vitrina_value: usize> {
        #[vitrina(new(fn = core::convert::identity))]
        x: u8,
      }
      "#,
      "__vitrina_value",
    ),
    (
      r#"
      pub struct S {
        r#__VITRINA_field: u8,
      }
      "#,
      "r#__VITRINA_field",
    ),
  ];

  for &(src, expected_span) in cases {
    let err = parse_err(src);
    assert!(
      err.to_string().contains("__vitrina"),
      "for {expected_span}: {err}"
    );
    assert_eq!(span_text(src, &err), expected_span);
  }
}

#[test]
fn inherited_type_const_and_variant_alias_spans() {
  // Type-level `update(const)` underlines `const`, not field `x`.
  let src = "#[vitrina(update(const))] pub struct S { x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("update"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");

  // Type-level `take(const)` underlines `const`.
  let src = "#[vitrina(take(const))] pub struct S { x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("take"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");

  // Type-level `clear(const)` on non-option field underlines `const`.
  let src = "#[vitrina(clear(const))] pub struct S { x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("clear"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");

  // Type-level `set(const)` combined with field `set(into)` underlines `const`.
  let src = "#[vitrina(set(const))] pub struct S { #[vitrina(set(into))] x: String }";
  let err = parse_err(src);
  assert!(err.to_string().contains("const = false"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");

  // `from_str(trim)` + `alias = " bad"` underlines the alias string literal.
  let src = r#"
    #[vitrina(from_str(trim))]
    pub enum E {
      #[vitrina(alias = " bad")]
      A,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("whitespace"), "got: {err}");
  assert_eq!(span_text(src, &err), r#"" bad""#);

  // `from_str(trim)` + `str = " bad"` underlines the `str` literal.
  let src = r#"
    #[vitrina(from_str(trim))]
    pub enum E {
      #[vitrina(str = " bad")]
      A,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("whitespace"), "got: {err}");
  assert_eq!(span_text(src, &err), r#"" bad""#);

  // `from_str(ignore_case)` unparsable string/alias underlines the exact literal.
  let src = r#"
    #[vitrina(from_str(ignore_case))]
    pub enum E {
      #[vitrina(str = "text/plain")]
      Plain,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("text/plain"), "got: {err}");
  assert_eq!(span_text(src, &err), r#""text/plain""#);

  let src = r#"
    #[vitrina(from_str(ignore_case))]
    pub enum E {
      #[vitrina(alias = "a/b")]
      Plain,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("a/b"), "got: {err}");
  assert_eq!(span_text(src, &err), r#""a/b""#);

  // `from_str(ignore_case)` alias collision underlines the colliding alias literal.
  let src = r#"
    #[vitrina(from_str(ignore_case))]
    pub enum E {
      Alpha,
      #[vitrina(alias = "alpha")]
      Beta,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("Alpha"), "got: {err}");
  assert_eq!(span_text(src, &err), r#""alpha""#);
}

#[test]
fn derive_input_drops_surviving_field_and_variant_cfgs() {
  // In derive mode, rustc removes disabled fields/variants and leaves enabled `#[cfg(...)]` on
  // surviving ones. `parse` drops those top-level `#[cfg]` / `#[r#cfg]` attributes so surviving
  // tuple fields do not trigger whole-item `Rule::CfgOnTupleField`.
  let pair = parse_struct(
    r#"
    pub struct Pair(
      #[cfg(all())]
      #[vitrina(rename = first)]
      u8,
      #[r#cfg(feature = "a")]
      #[vitrina(rename = second)]
      u16,
    );
    "#,
  );
  assert!(pair.fields()[0].cfgs().is_empty());
  assert!(pair.fields()[1].cfgs().is_empty());
  assert!(pair.emit_impls().is_ok());

  let named = parse_struct(
    r#"
    pub struct Named {
      #[cfg(all())]
      x: u8,
    }
    "#,
  );
  assert!(named.fields()[0].cfgs().is_empty());
  assert!(named.emit_impls().is_ok());

  let en = parse_enum(
    r#"
    #[vitrina(as_str, from_str)]
    pub enum Mode {
      #[cfg(all())]
      Fast,
      #[r#cfg(feature = "slow")]
      Slow,
    }
    "#,
  );
  assert!(en.variants()[0].cfgs().is_empty());
  assert!(en.variants()[1].cfgs().is_empty());
  assert!(en.emit_impls().is_ok());

  // Unexpanded `#[cfg_attr(..., cfg(...))]` on a tuple field still triggers `CfgOnTupleField`
  // with the exact `cfg_attr` span.
  let src_nested = r#"
    pub struct Single(
      #[cfg_attr(feature = "a", cfg(feature = "b"))]
      u8,
    );
  "#;
  let err = parse_err(src_nested);
  assert!(err.to_string().contains("#[cfg]"), "got: {err}");
  assert_eq!(
    span_text(src_nested, &err),
    r#"#[cfg_attr(feature = "a", cfg(feature = "b"))]"#
  );
}

#[test]
fn derive_mode_enum_with_discriminants_emits_impls() {
  let model = parse_enum(
    r#"
    #[repr(u8)]
    #[vitrina(as_str, from_str)]
    pub enum Code {
      Ok = 7,
      Bad = 9,
    }
    "#,
  );
  assert!(model.emit_impls().is_ok());
}

// ---- Error types and unnamed-entry spans ----

#[test]
fn from_str_error_reusing_enum_name_refused() {
  let src = r#"
    #[vitrina(from_str(error = Role))]
    pub enum Role {
      A,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("Role"), "got: {err}");
  assert_eq!(span_text(src, &err), "Role");
  // Must point at the `error = Role` token on line 2, not `pub enum Role` on line 3.
  assert_eq!(err.span().start().line, 2);

  let src_raw = r#"
    #[vitrina(from_str(error = r#Role))]
    pub enum Role {
      A,
    }
  "#;
  let err = parse_err(src_raw);
  assert!(err.to_string().contains("Role"), "got: {err}");
  assert_eq!(span_text(src_raw, &err), "r#Role");

  // Disabled parser emits no error struct, so no collision occurs.
  let disabled = parse_enum(
    r#"
    #[vitrina(from_str(error = Role, attrs(cfg(any()))))]
    pub enum Role {
      A,
    }
    "#,
  );
  assert!(disabled.emit_impls().is_ok());
}

#[test]
fn inherited_const_on_bare_generic_skips_valid_by_ref_role() {
  let src = "#[vitrina(get(by = ref, const), mut(const))] pub struct S<T> { x: T }";
  let err = parse_err(src);
  assert!(err.to_string().contains("const = false"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");
  let mut_col = src.find("mut(").expect("mut( present");
  assert!(
    err.span().start().column > mut_col,
    "expected span inside `mut(const)`, got col {} (mut at {mut_col})",
    err.span().start().column
  );
}

#[test]
fn default_method_collision_ignores_independent_named_entry() {
  // Unnamed `get(by = ref)` is at index 1 while independent `get(name = alternate)` is at index 0.
  let src = r#"
    #[vitrina(new(name = x))]
    pub struct S {
      #[vitrina(get(name = alternate), get(by = ref))]
      x: u8,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("`x`"), "got: {err}");
  assert_eq!(span_text(src, &err), "get");
  let line = src.lines().nth(err.span().start().line - 1).unwrap();
  let alt_col = line.find("alternate").expect("alternate present");
  assert!(
    err.span().start().column > alt_col,
    "expected span on second `get`, got col {} (alternate at {alt_col})",
    err.span().start().column
  );

  // Implicit default getter `x()` (with only an independent named getter) spans field `x`.
  let src_implicit = r#"
    #[vitrina(new(name = x))]
    pub struct S {
      #[vitrina(get(name = alternate))]
      x: u8,
    }
  "#;
  let err = parse_err(src_implicit);
  assert!(err.to_string().contains("`x`"), "got: {err}");
  assert_eq!(span_text(src_implicit, &err), "x");
  assert_eq!(err.span().start().line, 5);
}

// ---- Raw built-in attributes, const-generic collisions, and vec(with) spans ----

#[test]
fn raw_builtin_attributes_are_recognized_for_grammar_and_codegen() {
  // Raw `#[r#cfg_attr(..., r#cfg(...))]` on a tuple field still triggers `CfgOnTupleField`.
  let src = r#"
    pub struct Pair(
      #[r#cfg_attr(feature = "a", r#cfg(feature = "b"))]
      #[vitrina(rename = first)]
      u8,
      #[vitrina(rename = second)]
      u16,
    );
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("#[cfg]"), "got: {err}");
  assert_eq!(
    span_text(src, &err),
    r#"#[r#cfg_attr(feature = "a", r#cfg(feature = "b"))]"#
  );

  // Raw `r#deprecated`, `r#doc`, `r#cfg` on generic params, and `r#cfg` inside `attrs(...)`
  // are recognized by grammar and codegen without losing deprecation allowances.
  let model = parse_struct(
    r#"
    pub struct S<#[r#cfg(feature = "cap")] const CAP: usize> {
      #[r#doc = " old field"]
      #[r#deprecated = "old"]
      #[vitrina(default(value = 8, fn(attrs(r#cfg(feature = "c")))))]
      x: usize,
    }
    "#,
  );
  assert_eq!(model.fields()[0].docs(), &["old field"]);
  let tokens = model.emit_impls().expect("emit_impls should succeed");
  let emitted = tokens.to_string();
  assert!(
    emitted.contains("allow (deprecated)"),
    "expected deprecated allow in emitted code: {emitted}"
  );
  assert!(
    emitted.contains("r#deprecated"),
    "expected forwarded deprecated attr in emitted code: {emitted}"
  );
}

#[test]
fn ctor_params_and_args_cannot_collide_with_enclosing_const_generics() {
  // Explicit `args(CAP: usize)` colliding with `const CAP: usize`.
  let src_arg = r#"
    #[vitrina(new(args(CAP: usize)))]
    pub struct Pool<const CAP: usize> {
      size: usize,
    }
  "#;
  let err = parse_err(src_arg);
  assert!(err.to_string().contains("CAP"), "got: {err}");
  assert_eq!(span_text(src_arg, &err), "CAP");
  assert_eq!(err.span().start().line, 2);

  // Field parameter named after const generic `CAP` (even with `#[cfg(all())]`).
  let src_field = r#"
    #[vitrina(new)]
    pub struct Pool<const CAP: usize> {
      #[cfg(all())]
      CAP: usize,
    }
  "#;
  let err = parse_err(src_field);
  assert!(err.to_string().contains("CAP"), "got: {err}");
  assert_eq!(span_text(src_field, &err), "CAP");
  assert_eq!(err.span().start().line, 5);

  // Const generic guarded by `#[cfg(all())]` is always active and still collides.
  let src_all_cp = r#"
    #[vitrina(new)]
    pub struct Pool<#[cfg(all())] const CAP: usize> {
      CAP: usize,
    }
  "#;
  let err = parse_err(src_all_cp);
  assert!(err.to_string().contains("CAP"), "got: {err}");
  assert_eq!(span_text(src_all_cp, &err), "CAP");

  // Unreachable constructor (`cfg(any())` or canonical contradiction) is skipped cleanly.
  let dead = parse_struct(
    r##"
    #[vitrina(new(attrs(cfg(any())), args(CAP: usize)))]
    #[vitrina(new(name = dead_raw, attrs(cfg(all(feature = "a", not(r#feature = r#"a"#)))), args(CAP: usize)))]
    pub struct Pool<const CAP: usize> {
      size: usize,
    }
    "##,
  );
  assert_eq!(dead.ctors().len(), 2);

  // A surviving `#[cfg(wire)] const CAP` is known true in derive input and collides with an active
  // constructor parameter or `args(CAP)` (and with a matching-cfg constructor), while a
  // cross-target constructor (`target_os = "linux"` on a `target_os = "macos"` const param) is
  // not known active and is deferred.
  let src_surviving_cp = r#"
    #[vitrina(new(args(CAP: usize)))]
    pub struct Pool<#[cfg(wire)] const CAP: usize> {
      size: usize,
    }
  "#;
  let err = parse_err(src_surviving_cp);
  assert!(err.to_string().contains("CAP"), "got: {err}");
  assert_eq!(span_text(src_surviving_cp, &err), "CAP");
  assert_eq!(err.span().start().line, 2);

  let src_implied = r##"
    #[vitrina(new(attrs(cfg(feature = "a")), args(CAP: usize)))]
    pub struct Pool<#[cfg(r#feature = r#"a"#)] const CAP: usize> {
      size: usize,
    }
  "##;
  let err = parse_err(src_implied);
  assert!(err.to_string().contains("CAP"), "got: {err}");
  assert_eq!(span_text(src_implied, &err), "CAP");

  let cross_target_cp = parse_struct(
    r#"
    #[vitrina(new(attrs(cfg(target_os = "linux")), args(CAP: usize)))]
    pub struct Pool<#[cfg(target_os = "macos")] const CAP: usize> {
      size: usize,
    }
    "#,
  );
  assert_eq!(cross_target_cp.ctors().len(), 1);
}

#[test]
fn vec_with_row_keeps_distinct_span_from_ordinary_with_family() {
  // `vec(item = tag, with)` generates `with_tag`, colliding with sibling `with_tag`; diagnostic
  // must highlight the `with` inside `vec(...)`, not the outer `with` entry.
  let src = r#"
    pub struct S {
      with_tag: u8,
      #[vitrina(vec(item = tag, with), with)]
      tags: Vec<u8>,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("with_tag"), "got: {err}");
  assert_eq!(span_text(src, &err), "with");
  let line = src.lines().nth(err.span().start().line - 1).unwrap();
  let outer_with_col = line.rfind("with").expect("outer with present");
  assert!(
    err.span().start().column < outer_with_col,
    "expected span on `vec(..., with)`, got col {} (outer `with` at {outer_with_col})",
    err.span().start().column
  );

  // `vec(with(const))` alongside ordinary `with` still highlights `const` inside `vec(with(...))`.
  let src_const = r#"
    pub struct S {
      #[vitrina(vec(item = tag, with(const)), with)]
      tags: Vec<u8>,
    }
  "#;
  let err = parse_err(src_const);
  assert!(err.to_string().contains("never const"), "got: {err}");
  assert_eq!(span_text(src_const, &err), "const");
}

#[test]
fn surviving_derive_field_cfgs_exclude_disjoint_ctors_and_methods() {
  // On Unix, `#[cfg(unix)] fd: u32` survives and its `#[cfg(unix)]` is dropped from the model,
  // while `new(attrs(cfg(not(unix))), args(fd: u32))` never exists on Unix -> no collision.
  let model = parse_struct(
    r#"
    #[vitrina(new(attrs(cfg(not(unix))), args(fd: u32)))]
    pub struct Handle {
      #[cfg(unix)]
      fd: u32,
    }
    "#,
  );
  assert!(model.fields()[0].cfgs().is_empty());
  assert_eq!(model.ctors().len(), 1);

  // An unconditional constructor (or one gated by `unix`) still collides with surviving `fd`.
  let src_uncond = r#"
    #[vitrina(new(args(fd: u32)))]
    pub struct Handle {
      #[cfg(unix)]
      fd: u32,
    }
  "#;
  let err = parse_err(src_uncond);
  assert!(err.to_string().contains("fd"), "got: {err}");
  assert_eq!(span_text(src_uncond, &err), "fd");

  // Sibling method case: surviving `#[cfg(unix)] fd` does not collide with a `not(unix)` getter.
  let sibling = parse_struct(
    r#"
    pub struct Handle {
      #[cfg(unix)]
      fd: u32,
      #[vitrina(get(name = fd, attrs(cfg(not(unix)))))]
      fallback: u32,
    }
    "#,
  );
  assert!(sibling.fields()[0].cfgs().is_empty());

  // Cross-target: surviving `#[cfg(target_os = "macos")] fd` does not reject a Linux-only ctor.
  let cross_ctor = parse_struct(
    r#"
    #[vitrina(new(attrs(cfg(target_os = "linux")), args(fd: u32)))]
    pub struct Handle {
      #[cfg(target_os = "macos")]
      fd: u32,
    }
    "#,
  );
  assert_eq!(cross_ctor.ctors().len(), 1);

  // Expanded `cfg_attr` getter (empty guard) alongside a `not(unix)` getter is not refused when
  // the second getter is not known active.
  let expanded_cfg_attr = parse_struct(
    r#"
    pub struct S {
      #[vitrina(get(name = read))]
      a: u8,
      #[vitrina(get(name = read, attrs(cfg(not(unix)))))]
      b: u8,
    }
    "#,
  );
  assert_eq!(expanded_cfg_attr.fields().len(), 2);

  // Cross-target enum `from_str(error = Role)` gated by Linux on a macOS-only enum is not refused.
  let cross_enum = parse_enum(
    r#"
    #[cfg(target_os = "macos")]
    #[vitrina(from_str(error = Role, attrs(cfg(target_os = "linux"))))]
    pub enum Role {
      A,
    }
    "#,
  );
  assert_eq!(cross_enum.variants().len(), 1);

  // Enum variant sibling: surviving `#[cfg(unix)]` variant does not collide with `not(unix)` method.
  let en = parse_enum(
    r#"
    #[vitrina(as_str(rename = is_posix, attrs(cfg(not(unix)))))]
    pub enum Os {
      #[cfg(unix)]
      Posix,
    }
    "#,
  );
  assert!(en.variants()[0].cfgs().is_empty());
}

#[test]
fn unreachable_getters_do_not_reserve_or_collide_with_active_names() {
  // `cfg(any())` getter after or before an active getter with the same name is allowed.
  let after = parse_struct(
    r#"
    pub struct S {
      read: u8,
      #[vitrina(get(name = read, attrs(cfg(any()))))]
      other: u8,
    }
    "#,
  );
  assert_eq!(after.fields().len(), 2);

  let before = parse_struct(
    r#"
    pub struct S {
      #[vitrina(get(name = read, attrs(cfg(any()))))]
      other: u8,
      read: u8,
    }
    "#,
  );
  assert_eq!(before.fields().len(), 2);

  // Two unreachable getters with equal `cfg(any())` guards do not collide either.
  let both_dead = parse_struct(
    r#"
    pub struct S {
      #[vitrina(get(name = read, attrs(cfg(any()))))]
      a: u8,
      #[vitrina(get(name = read, attrs(cfg(any()))))]
      b: u8,
    }
    "#,
  );
  assert_eq!(both_dead.fields().len(), 2);

  // Active `cfg(all())` getter still collides with an unconditional getter.
  let src_all = r#"
    pub struct S {
      read: u8,
      #[vitrina(get(name = read, attrs(cfg(all()))))]
      other: u8,
    }
  "#;
  let err = parse_err(src_all);
  assert!(err.to_string().contains("read"), "got: {err}");
  assert_eq!(span_text(src_all, &err), "read");

  // Default helpers and constructors still enforce item-wide uniqueness even under `cfg(any())`.
  let src_helper = r#"
    pub struct S {
      #[vitrina(default(value = 1, fn(name = shared, attrs(cfg(any())))))]
      a: u8,
      #[vitrina(default(value = 2, fn(name = shared)))]
      b: u8,
    }
  "#;
  let err = parse_err(src_helper);
  assert!(err.to_string().contains("shared"), "got: {err}");
  assert_eq!(span_text(src_helper, &err), "shared");
}

#[test]
fn surviving_sibling_cfgs_and_ctor_args_quoted_or_unreachable() {
  // Surviving variant `#[cfg(wire)] A` proves `wire` is active, catching `from_str(error = Role)`.
  let src_enum_err = r#"
    #[vitrina(from_str(error = Role, attrs(cfg(wire))))]
    pub enum Role {
      #[cfg(wire)]
      A,
      B,
    }
  "#;
  let err = parse_err(src_enum_err);
  assert!(err.to_string().contains("Role"), "got: {err}");
  assert_eq!(span_text(src_enum_err, &err), "Role");
  assert_eq!(err.span().start().line, 2);

  // Surviving sibling field `#[cfg(unix)] marker` proves `unix` is active for type-level getters.
  let src_active_getters = r#"
    #[vitrina(get(attrs(cfg(unix))))]
    pub struct S {
      #[cfg(unix)]
      marker: u8,
      read: u8,
      #[vitrina(get(rename = read))]
      other: u8,
    }
  "#;
  let err = parse_err(src_active_getters);
  assert!(err.to_string().contains("read"), "got: {err}");

  // Duplicate `args(x: u8, x: u8)` under `cfg(any())` is allowed; on an active ctor it points to
  // the second `x`.
  let dead_dup = parse_struct(
    r#"
    #[vitrina(new(attrs(cfg(any())), args(x: u8, x: u8)))]
    pub struct S;
    "#,
  );
  assert_eq!(dead_dup.ctors()[0].args().len(), 2);

  let src_active_dup = r#"
    #[vitrina(new(args(x: u8, x: u8)))]
    pub struct S;
  "#;
  let err = parse_err(src_active_dup);
  assert!(err.to_string().contains("`x`"), "got: {err}");
  assert_eq!(span_text(src_active_dup, &err), "x");
  let line = src_active_dup
    .lines()
    .nth(err.span().start().line - 1)
    .unwrap();
  assert_eq!(
    err.span().start().column,
    line.rfind("x:").expect("second x present")
  );

  // Bare and quoted `args(...)` names and types produce equivalent constructor models (§6).
  let bare = parse_struct(
    r#"
    #[vitrina(new(args(extra: u16, count: usize)))]
    pub struct S;
    "#,
  );
  let quoted = parse_struct(
    r#"
    #[vitrina(new(args("extra": "u16", count: "usize")))]
    pub struct S;
    "#,
  );
  assert_eq!(bare.ctors()[0].args().len(), 2);
  assert_eq!(quoted.ctors()[0].args().len(), 2);
  assert_eq!(quoted.ctors()[0].args()[0].name(), "extra");
  assert_eq!(
    quoted.ctors()[0].args()[0].ty(),
    bare.ctors()[0].args()[0].ty()
  );
  assert_eq!(
    quoted.ctors()[0].args()[1].ty(),
    bare.ctors()[0].args()[1].ty()
  );
}
