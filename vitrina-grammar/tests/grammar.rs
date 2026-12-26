//! Integration tests for `vitrina_grammar::parse`, covering attribute grammar, value forms,
//! merging, conflicts, doc normalization, and exact span-preserving refusals.

use std::path::Path;

use syn::{DeriveInput, parse_quote};
use vitrina_codegen::{
  Conversion, DebugOut, DefaultMode, DefaultSource, EnumModel, Family, FieldIdent, FieldShape,
  FromStrMode, Init, ItemModel, MapRow, OptionCollection, OptionMapRow, OptionSetRow, OptionVecRow,
  RenameRule, SetRow, StructModel, StructShape, VariantFamily, VariantShape, VecKey, ViewImpl,
  ViewSpec,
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

fn compile_error_spans(tokens: proc_macro2::TokenStream) -> Vec<proc_macro2::Span> {
  fn collect(tokens: proc_macro2::TokenStream, spans: &mut Vec<proc_macro2::Span>) {
    for token in tokens {
      match token {
        proc_macro2::TokenTree::Group(group) => collect(group.stream(), spans),
        proc_macro2::TokenTree::Ident(ident) if ident == "compile_error" => {
          spans.push(ident.span());
        }
        _ => {}
      }
    }
  }
  let mut spans = Vec::new();
  collect(tokens, &mut spans);
  spans
}

// ---- Attribute grammar ----

#[test]
fn direct_field_bounds_append_in_source_order_and_survive_merge() {
  let model = parse_struct(
    r#"
    pub struct S<T, U> {
      #[view(skip, bound = T: Clone, r#bound = "T: Copy, U: core::fmt::Debug")]
      #[view(bound = U: Send, bound = T: Clone)]
      value: T,
      other: core::marker::PhantomData<U>,
    }
    "#,
  );
  let expected: [syn::WherePredicate; 5] = [
    parse_quote!(T: Clone),
    parse_quote!(T: Copy),
    parse_quote!(U: core::fmt::Debug),
    parse_quote!(U: Send),
    parse_quote!(T: Clone),
  ];
  assert_eq!(model.fields()[0].bounds(), expected);
  let merged = model.merge_field(0).unwrap();
  assert_eq!(merged.bounds(), expected);
  assert!(merged.families().getters().is_empty());
  assert!(model.fields()[1].bounds().is_empty());

  let opaque = parse_struct(
    "pub struct S<T> { #[view(bound = T: Trait<{ opaque!(__vitrina_hidden) }>)] value: T }",
  );
  assert_eq!(opaque.fields()[0].bounds().len(), 1);
}

#[test]
fn direct_field_bound_refusals_keep_their_source_spans() {
  for (src, expected) in [
    (
      "pub struct S<T> { #[view(skip, bound = T: __vitrina_bad)] value: T }",
      "__vitrina_bad",
    ),
    (
      "pub struct S<T> { #[view(bound = T: Clone, r#bound = __vitrina_bad: Copy)] value: T }",
      "__vitrina_bad",
    ),
    (
      r#"pub struct S<T> { #[view(bound = "T: Clone, T: __vitrina_bad")] value: T }"#,
      r#""T: Clone, T: __vitrina_bad""#,
    ),
  ] {
    let err = parse_err(src);
    assert!(err.to_string().contains("__vitrina_bad"), "{err}");
    assert_eq!(span_text(src, &err), expected, "{src}");
  }

  let empty = r#"pub struct S<T> { #[view(bound = "")] value: T }"#;
  let err = parse_err(empty);
  assert!(
    err
      .to_string()
      .contains("expected at least one where-predicate")
  );
  assert_eq!(span_text(empty, &err), "\"\"");

  for src in [
    "#[view(bound = T: Copy)] pub struct S<T> { value: T }",
    "pub enum E<T> { V(#[view(bound = T: Copy)] T) }",
    "pub struct S<T> { #[view(default(value = 1, const(bound = T: Copy)))] value: T }",
    "pub struct S<T> { #[view(bound)] value: T }",
  ] {
    let _ = parse_err(src);
  }
}

#[test]
fn name_and_rename_refusals_point_to_the_second_option() {
  for (src, second) in [
    (
      "pub struct S { #[view(get(name = extra, rename = read))] x: u8 }",
      "rename",
    ),
    (
      "pub struct S { #[view(get(rename = read, name = extra))] x: u8 }",
      "name",
    ),
    (
      "pub enum E { #[view(unwrap(name = extra, rename = read))] A(u8) }",
      "rename",
    ),
    (
      "pub enum E { #[view(unwrap(rename = read, name = extra))] A(u8) }",
      "name",
    ),
  ] {
    let err = parse_err(src);
    assert_eq!(
      err.to_string(),
      "`name` and `rename` cannot both be set in one entry",
      "{src}"
    );
    assert_eq!(span_text(src, &err), second, "{src}");
  }
}

#[test]
fn bare_and_raw_view_helpers_match_their_list_forms() {
  let plain = parse_struct("pub struct S { value: u8 }");
  assert_eq!(
    plain,
    parse_struct("#[view] pub struct S { #[view] value: u8 }")
  );
  assert_eq!(
    plain,
    parse_struct("#[r#view] pub struct S { #[r#view] value: u8 }")
  );
  assert_eq!(
    plain,
    parse_struct("#[view()] pub struct S { #[view()] value: u8 }")
  );

  let configured = parse_struct("#[view(new)] pub struct S { #[view(set)] value: u8 }");
  assert_eq!(
    configured,
    parse_struct("#[r#view(new)] pub struct S { #[r#view(set)] value: u8 }")
  );

  let plain_enum = parse_enum("pub enum E { A, B(u8) }");
  assert_eq!(
    plain_enum,
    parse_enum("#[view] pub enum E { #[view] A, #[r#view] B(u8) }")
  );
  assert_eq!(
    plain_enum,
    parse_enum("#[view()] pub enum E { #[view()] A, B(u8) }")
  );
}

#[test]
fn raw_grammar_words_match_their_bare_forms() {
  for (bare, raw) in [
    (
      "#[view(view = none, get(by = view), set)] pub struct S { #[view(get(by = copy), set(into))] x: u8 }",
      "#[r#view(r#view = r#none, r#get(r#by = r#view), r#set)] pub struct S { #[r#view(r#get(r#by = r#copy), r#set(r#into))] x: u8 }",
    ),
    (
      "#[view(new(name = make, args(seed: u8)), default(fields))] pub struct S { #[view(new(init(value = 1)), default(value = 1, fn(name = make_default), const(name = DEFAULT_X)))] x: u8 }",
      "#[r#view(r#new(r#name = make, r#args(seed: u8)), r#default(r#fields))] pub struct S { #[r#view(r#new(r#init(r#value = 1)), r#default(r#value = 1, r#fn(r#name = make_default), r#const(r#name = DEFAULT_X)))] x: u8 }",
    ),
    (
      "#[view(skip(get), vec(remove = false, take = false))] pub struct S { #[view(get(by = view), skip(with), vec(item = tag, push(rename = add_tag), pop = false))] tags: Vec<u8> }",
      "#[r#view(r#skip(r#get), r#vec(r#remove = false, r#take = false))] pub struct S { #[r#view(r#get(r#by = r#view), r#skip(r#with), r#vec(r#item = tag, r#push(r#rename = add_tag), r#pop = false))] tags: Vec<u8> }",
    ),
    (
      "#[view(debug = stdout)] pub struct S { x: u8 }",
      "#[r#view(r#debug = r#stdout)] pub struct S { x: u8 }",
    ),
    (
      "#[view(debug = stderr)] pub struct S { x: u8 }",
      "#[r#view(r#debug = r#stderr)] pub struct S { x: u8 }",
    ),
  ] {
    assert_eq!(parse_struct(bare), parse_struct(raw), "{raw}");
  }

  let bare = r#"
    #[view(view = none, skip(is), as_str(rename = show), from_str(trim, ignore_case, try_from = false, error = ParseError))]
    pub enum E {
      #[view(is(rename = is_open), skip(unwrap), str = "open", alias = "opened")]
      Open,
      Closed,
    }
  "#;
  let raw = r##"
    #[r#view(r#view = r#none, r#skip(r#is), r#as_str(r#rename = show), r#from_str(r#trim, r#ignore_case, r#try_from = false, r#error = ParseError))]
    pub enum E {
      #[r#view(r#is(r#rename = is_open), r#skip(r#unwrap), r#str = "open", r#alias = "opened")]
      Open,
      Closed,
    }
  "##;
  assert_eq!(parse_enum(bare), parse_enum(raw));
}

#[test]
fn mixed_raw_grammar_words_keep_duplicate_and_option_spans() {
  for (src, second) in [
    (
      "#[view(view = none, r#view = none)] pub struct S { x: u8 }",
      "r#view",
    ),
    (
      "#[view(r#view = none, view = none)] pub struct S { x: u8 }",
      "view",
    ),
    (
      "#[view(vec(len, r#len))] pub struct S { #[view(vec)] x: Vec<u8> }",
      "r#len",
    ),
    (
      "#[view(vec(r#len, len))] pub struct S { #[view(vec)] x: Vec<u8> }",
      "len",
    ),
    (
      "#[view(new(args(x: u8), r#args(y: u8)))] pub struct S;",
      "r#args",
    ),
    (
      "pub struct S { #[view(get(by = view, r#by = copy))] x: u8 }",
      "r#by",
    ),
    ("#[view(as_str, r#as_str)] pub enum E { A }", "r#as_str"),
  ] {
    let err = parse_err(src);
    let message = err.to_string();
    assert!(
      message.contains("twice") || message.contains("two"),
      "{src}: {err}"
    );
    assert_eq!(span_text(src, &err), second, "{src}");
  }

  let src = "#[view(vec(take(r#rename = read)))] pub struct S { x: Vec<u8> }";
  let err = parse_err(src);
  assert!(err.to_string().contains("`rename`"), "{err}");
  assert_eq!(span_text(src, &err), "r#rename");
}

#[test]
fn raw_names_and_quoted_strings_remain_user_values() {
  let src = r##"
    #[view(r#view = r#none, r#new(r#name = r#match))]
    pub struct S {
      #[view(r#get(r#name = r#type, r#doc = "r#view"))]
      x: u8,
    }
  "##;
  let model = parse_struct(src);
  assert_eq!(
    model.fields()[0].families().getters()[0].common().doc(),
    Some("r#view")
  );
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let tokens = tokens.to_string();
    assert!(tokens.contains("fn r#type"), "{tokens}");
    assert!(tokens.contains("fn r#match"), "{tokens}");
  }

  let path = parse_struct("#[view(r#debug = \"r#stdout\")] pub struct S { x: u8 }");
  assert_eq!(
    path.debug(),
    Some(&DebugOut::Path(Path::new("r#stdout").to_path_buf()))
  );
  let aliases = parse_enum("#[view(r#from_str)] pub enum E { #[view(r#alias = \"r#view\")] A }");
  assert_eq!(aliases.variants()[0].aliases(), &["r#view"]);

  for (src, literal) in [
    (
      "#[view(view = \"r#none\")] pub struct S { x: u8 }",
      "\"r#none\"",
    ),
    (
      "pub struct S { #[view(get(by = \"r#view\"))] x: u8 }",
      "\"r#view\"",
    ),
  ] {
    let err = parse_err(src);
    assert_eq!(span_text(src, &err), literal, "{src}");
  }
}

#[test]
fn only_the_exact_view_helper_is_consumed() {
  let model = parse_struct(
    r#"
    #[vitrina(unknown)]
    #[viewable(unknown)]
    #[other::view(unknown)]
    pub struct S {
      #[vitrina(unknown)]
      #[viewable(unknown)]
      #[other::view(unknown)]
      value: u8,
    }
    "#,
  );
  let expected: Vec<syn::Path> = vec![
    parse_quote!(vitrina),
    parse_quote!(viewable),
    parse_quote!(other::view),
  ];
  let item_paths: Vec<_> = model
    .item_attrs()
    .iter()
    .map(|attr| attr.path().clone())
    .collect();
  let field_paths: Vec<_> = model.fields()[0]
    .attrs()
    .iter()
    .map(|attr| attr.path().clone())
    .collect();
  assert_eq!(item_paths, expected);
  assert_eq!(field_paths, expected);
}

#[test]
fn malformed_view_values_and_misplaced_payloads_pin_their_spans() {
  for src in [
    "#[view = \"invalid\"] pub struct S { value: u8 }",
    "pub struct S { #[r#view = \"invalid\"] value: u8 }",
    "pub enum E { #[view = \"invalid\"] A }",
  ] {
    let err = parse_err(src);
    assert!(
      err.to_string().contains("expected parentheses"),
      "{src}: {err}"
    );
    assert_eq!(span_text(src, &err), "=", "{src}");
  }

  for (src, expected) in [
    ("pub enum E { A(#[view] u8) }", "#[view]"),
    (
      "pub enum E { A { #[r#view(get)] value: u8 } }",
      "#[r#view(get)]",
    ),
    (
      "pub enum E { A(#[cfg_attr(unix, cfg_attr(windows, r#view(get)))] u8) }",
      "r#view(get)",
    ),
  ] {
    let err = parse_err(src);
    assert!(
      err.to_string().contains("not on one of its fields"),
      "{src}: {err}"
    );
    assert_eq!(span_text(src, &err), expected, "{src}");
  }
}

#[test]
fn deferred_default_errors_keep_named_and_tuple_field_spans() {
  for (src, expected) in [
    (
      "#[view(skip(get), new(attrs(cfg(any()))), default)] \
       pub struct S(#[view(default)] u8, #[view(new(init(value = 7)))] u16);",
      "u16",
    ),
    (
      "#[view(skip(get), new(attrs(cfg(any()))), default)] \
       pub struct S { #[view(new(init(value = 7)))] missing: u16 }",
      "missing",
    ),
  ] {
    let model = parse_struct(src);
    for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
      let spans = compile_error_spans(tokens);
      assert_eq!(spans.len(), 1, "{src}");
      assert_eq!(spans[0].source_text().as_deref(), Some(expected), "{src}");
    }
  }
}

#[test]
fn deferred_enum_errors_keep_the_offending_spelling_span() {
  for (src, expected) in [
    (
      r##"#[view(from_str(trim, attrs(cfg(all()))))] enum E { #[view(alias = " bad")] A }"##,
      r#"" bad""#,
    ),
    (
      r##"#[view(from_str(trim, attrs(cfg(all()))))] enum E { #[view(str = " bad")] A }"##,
      r#"" bad""#,
    ),
    (
      r##"#[view(from_str(ignore_case, attrs(cfg(all()))))] enum E { #[view(alias = "text/plain")] A }"##,
      r#""text/plain""#,
    ),
    (
      r##"#[view(from_str(ignore_case, attrs(cfg(all()))))] enum E { #[view(alias = "user_post")] A, #[view(alias = "USER-POST")] B }"##,
      r#""USER-POST""#,
    ),
    (
      r##"#[view(from_str(attrs(cfg(all()))))] enum E { A, #[view(str = "A")] B }"##,
      r#""A""#,
    ),
    (
      r##"#[view(from_str(attrs(cfg(all()))))] enum E { #[view(str = "B")] A, B }"##,
      "B",
    ),
    (
      "#[view(as_str(attrs(cfg(all()))))] enum E { Data(u8) }",
      "Data",
    ),
    (
      "#[view(from_str(attrs(cfg(all()))))] enum E { Data(u8) }",
      "Data",
    ),
    (
      r##"#[view(from_str(rename = "Clash", attrs(cfg(all()))))] enum E { Clash }"##,
      r#""Clash""#,
    ),
    (
      "#[view(from_str(attrs(cfg(all()))))] enum E { try_from_str }",
      "try_from_str",
    ),
  ] {
    let input: DeriveInput = syn::parse_str(src).unwrap();
    let (model, lookup) = vitrina_grammar::parse_with_spans(&input).unwrap();
    let ItemModel::Enum(model) = model else {
      panic!("expected an enum");
    };
    let spans = compile_error_spans(model.emit_impls_with_spans(&lookup).unwrap());
    assert_eq!(spans.len(), 1, "{src}");
    assert_eq!(spans[0].source_text().as_deref(), Some(expected), "{src}");
  }
}

#[test]
fn direct_enum_models_use_the_variant_span_after_mutation() {
  let src = r##"#[view(from_str(trim, attrs(cfg(all()))))] enum E { #[view(alias = " bad")] A }"##;
  let mut model = parse_enum(src);
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let spans = compile_error_spans(tokens);
    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0].source_text().as_deref(), Some("A"));
  }

  let direct = vitrina_codegen::VariantModel::new(model.variants()[0].ident().clone())
    .with_aliases(vec![String::from(" bad")]);
  assert_eq!(model.variants()[0], direct);

  model.variants_mut()[0].aliases_mut()[0] = String::from(" changed");
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let spans = compile_error_spans(tokens);
    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0].source_text().as_deref(), Some("A"));
  }

  model.variants_mut()[0] = direct;
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let spans = compile_error_spans(tokens);
    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0].source_text().as_deref(), Some("A"));
  }
}

#[test]
fn value_forms_bare_and_quoted_agree() {
  let bare = parse_struct(
    r#"
    #[view(
      crate = my::vitrina,
      view = copy,
      get(by = ref, vis = pub(crate), bound = T: Clone, bound = U: Debug),
      set(vis = pub(self)),
    )]
    pub struct S<T, U> {
      #[view(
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
    #[view(
      crate = "my::vitrina",
      view = "copy",
      get(by = "ref", vis = "pub(crate)", bound = "T: Clone, U: Debug"),
      set(vis = "pub(self)"),
    )]
    pub struct S<T, U> {
      #[view(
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
    #[view(new(name = with_cap, args(cap: usize)))]
    pub struct S {
      #[view(default(value = "abc"))]
      s: &'static str,
      #[view(default = "Vec::new")]
      quoted_path: Vec<u8>,
      #[view(default = Vec::new)]
      bare_path: Vec<u8>,
      #[view(default(path = "Vec::new"))]
      explicit_path: Vec<u8>,
      #[view(default(value = { let n = 3; n * 2 }))]
      computed: usize,
      #[view(new(ctor = with_cap, init(value = Vec::with_capacity(cap))))]
      items: Vec<u8>,
      #[view(new(ctor = with_cap, init = "Vec::new"))]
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
    #[view(crate = ::my_vitrina, view = ref, get(const), ref, mut, ref_mut, into)]
    pub struct S {
      #[view(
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
    #[view(get(const, vis = pub(crate), attrs(inline), bound = T: Clone))]
    #[view(set(into, vis = pub(crate), attrs(inline)))]
    pub struct S<T> {
      #[view(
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
    #[view(
      new(const),
      new(name = with_capacity, args(cap: usize)),
      try_new(error = ConfigError),
      default(fields),
    )]
    pub struct Pool {
      #[view(new(ctor = try_new, type = &str, fn = parse_name, try))]
      name: Name,
      #[view(default(value = 8))]
      size: usize,
      #[view(default = Vec::new, new(ctor = with_capacity, init(value = Vec::with_capacity(cap))))]
      items: Vec<Item>,
      #[view(default(value = 3), new(arg))]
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
  assert_eq!(model.default().unwrap().mode(), &DefaultMode::Fields);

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
      #[view(ref)]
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
      #[view(rename = first)] u8,
      #[view(rename = second)] u16,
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
  let skipped = parse_struct("#[view(skip(get))] pub struct Pair(u8, u16);");
  assert_eq!(skipped.fields().len(), 2);

  // Multi-field tuple struct with a constructor parameter still needs rename.
  let ctor_err = parse_err("#[view(skip(get), new)] pub struct Pair(u8, u16);");
  assert!(ctor_err.to_string().contains("rename"), "got: {ctor_err}");
}

#[test]
fn unknown_word_spans_the_word() {
  let src = r#"
    #[view(bogus_word)]
    pub struct S {
      x: u8,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("bogus_word"), "got: {err}");
  assert_eq!(span_text(src, &err), "bogus_word");
}

// ---- Chain option rejection ----

#[test]
fn chain_option_is_rejected() {
  let type_src = "#[view(set(chain))] pub struct S { x: u8 }";
  let err = parse_err(type_src);
  assert!(err.to_string().contains("chain"), "got: {err}");
  assert_eq!(span_text(type_src, &err), "chain");

  let field_src = "pub struct S { #[view(set(chain))] x: u8 }";
  let err = parse_err(field_src);
  assert!(err.to_string().contains("chain"), "got: {err}");
  assert_eq!(span_text(field_src, &err), "chain");

  let vec_src = "pub struct S { #[view(vec(chain))] x: Vec<u8> }";
  let err = parse_err(vec_src);
  assert!(err.to_string().contains("chain"), "got: {err}");
  assert_eq!(span_text(vec_src, &err), "chain");
}

// ---- `option` and `vec` shape words ----

#[test]
fn option_and_vec_words_and_row_switches() {
  let model = parse_struct(
    r#"
    #[view(set, with, clear, without, vec(len, remove = false, take = false))]
    pub struct S<T> {
      #[view(option, maybe_set, maybe_with, clear(const))]
      timeout: Option<u64>,
      #[view(vec(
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
    #[view(vec(take = false))]
    pub struct S {
      plain: u8,
      #[view(vec)]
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
    #[view(vec(take = true))]
    pub struct S {
      plain: u8,
      #[view(vec)]
      items: Vec<u8>,
    }
    "#,
  );
  assert!(model.merge_field(0).unwrap().families().takes().is_empty());
  assert_eq!(model.merge_field(1).unwrap().families().takes().len(), 1);
}

#[test]
fn vec_and_option_refusals_with_spans() {
  let src = "pub struct S { #[view(option, vec)] x: Option<Vec<u8>> }";
  let err = parse_err(src);
  assert!(err.to_string().contains("`option` and `vec`"), "got: {err}");
  assert_eq!(span_text(src, &err), "vec");

  let src = "pub struct S { #[view(vec(unknown_key))] x: Vec<u8> }";
  let err = parse_err(src);
  assert!(err.to_string().contains("unknown_key"), "got: {err}");
  assert_eq!(span_text(src, &err), "unknown_key");

  let src = "#[view(vec(item = tag))] pub struct S { x: Vec<u8> }";
  let err = parse_err(src);
  assert!(err.to_string().contains("item"), "got: {err}");
  assert_eq!(span_text(src, &err), "item");

  let src = "#[view(vec(push(vis = pub)))] pub struct S { x: Vec<u8> }";
  let err = parse_err(src);
  assert!(err.to_string().contains("vis"), "got: {err}");
  assert_eq!(span_text(src, &err), "vis");

  let src = "pub struct S { #[view(vec(push(const)))] x: Vec<u8> }";
  let err = parse_err(src);
  assert!(err.to_string().contains("never const"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");

  let src = "pub struct S { #[view(vec(with))] x: Vec<u8> }";
  let err = parse_err(src);
  assert!(err.to_string().contains("item"), "got: {err}");
  assert_eq!(span_text(src, &err), "with");

  let src = "pub struct S { #[view(maybe_set)] x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("option"), "got: {err}");
  assert_eq!(span_text(src, &err), "maybe_set");

  let src = "pub struct S { #[view(vec(take = false), take)] x: Vec<u8> }";
  let err = parse_err(src);
  assert!(err.to_string().contains("skip"), "got: {err}");
  assert_eq!(span_text(src, &err), "take");
}

// ---- Enum grammar and string forms ----

#[test]
fn enum_variant_helpers_and_string_forms() {
  let model = parse_enum(
    r#"
    #[view(
      crate = my::vitrina,
      view = copy,
      as_str(rename = as_code, vis = pub(crate), const = false, doc = "Returns code."),
      display,
      from_str(ignore_case, trim, error = RoleParseErr, try_from = false),
      rename_all = "SCREAMING_SNAKE_CASE",
    )]
    pub enum Role {
      #[view(str = "ADMIN", alias = "root", alias = "super_user", is(rename = is_administrator))]
      Admin,
      #[view(rename = regular_member)]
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
    #[view(unwrap, try_unwrap, skip(is))]
    pub enum Value {
      Null,
      #[view(is, unwrap(const), try_unwrap(rename = into_int))]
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
fn every_variant_shape_parses() {
  // Predicates match named, several-field and empty tuple variants. `unwrap` and `try_unwrap`
  // need a newtype and are refused at the entry for other shapes.
  let model = parse_enum("pub enum E { A { x: u8, y: u16 }, B(u8, u16), C(), D(u32), F }");
  let shapes: Vec<_> = model.variants().iter().map(|v| v.shape().clone()).collect();
  assert_eq!(
    shapes,
    vec![
      VariantShape::Named(vec![
        (parse_quote!(x), parse_quote!(u8)),
        (parse_quote!(y), parse_quote!(u16)),
      ]),
      VariantShape::Tuple(vec![parse_quote!(u8), parse_quote!(u16)]),
      VariantShape::Tuple(vec![]),
      VariantShape::Tuple(vec![parse_quote!(u32)]),
      VariantShape::Unit,
    ]
  );
  for index in 0..5 {
    let merged = model.merge_variant(index).unwrap();
    assert_eq!(merged.families().predicates().len(), 1, "variant {index}");
  }

  for src in [
    "pub enum E { #[view(unwrap)] A { x: u8 } }",
    "pub enum E { #[view(unwrap)] A(u8, u16) }",
    "pub enum E { #[view(try_unwrap)] A() }",
  ] {
    let err = parse_err(src);
    assert!(
      err.to_string().contains("one unnamed field"),
      "{src}: {err}"
    );
    assert!(span_text(src, &err).ends_with("unwrap"), "{src}");
  }

  // `#[view]` belongs on the variant, not on a field inside it, of any shape.
  let src = "pub enum E { A { #[view(get)] x: u8 } }";
  let err = parse_err(src);
  assert!(
    err.to_string().contains("not on one of its fields"),
    "got: {err}"
  );
}

#[test]
fn enum_refusals_with_spans() {
  // `display` without `as_str`.
  let src = "#[view(display)] pub enum E { A }";
  let err = parse_err(src);
  assert!(err.to_string().contains("as_str"), "got: {err}");
  assert_eq!(span_text(src, &err), "display");

  // `alias` without `from_str`.
  let src = r#"#[view(as_str)] pub enum E { #[view(alias = "a")] A }"#;
  let err = parse_err(src);
  assert!(err.to_string().contains("from_str"), "got: {err}");
  assert_eq!(span_text(src, &err), "alias");

  // `rename_all` without `as_str` / `from_str`.
  let src = r#"#[view(rename_all = "snake_case")] pub enum E { A }"#;
  let err = parse_err(src);
  assert!(err.to_string().contains("as_str"), "got: {err}");
  assert_eq!(span_text(src, &err), "rename_all");

  // `from_str` string collision spans the colliding `str` literal.
  let src = r#"
    #[view(from_str(ignore_case))]
    pub enum E {
      UserPost,
      #[view(str = "user-post")]
      Other,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("UserPost"), "got: {err}");
  assert_eq!(span_text(src, &err), r#""user-post""#);

  // `unwrap` on unit variant.
  let src = "pub enum E { #[view(unwrap)] A }";
  let err = parse_err(src);
  assert!(err.to_string().contains("one unnamed field"), "got: {err}");
  assert_eq!(span_text(src, &err), "unwrap");

  // Struct family on enum.
  let src = "#[view(set)] pub enum E { A }";
  let err = parse_err(src);
  assert!(err.to_string().contains("does not apply"), "got: {err}");
  assert_eq!(span_text(src, &err), "set");

  // `#[view]` on payload field inside newtype variant.
  let src = "pub enum E { A(#[view(get)] u8) }";
  let err = parse_err(src);
  assert!(err.to_string().contains("variant"), "got: {err}");
}

// ---- Refusals and span precision ----

#[test]
fn grammar_and_model_refusals_preserve_spans() {
  // Union refused.
  let src = "pub union U { a: u8, b: u16 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("union"), "got: {err}");
  assert_eq!(span_text(src, &err), "union");

  // `ctor` outside `new` (field top-level, type-level, inside `set`).
  let src = "pub struct S { #[view(ctor = new)] x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("ctor"), "got: {err}");
  assert_eq!(span_text(src, &err), "ctor");

  let src = "pub struct S { #[view(set(ctor = new))] x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("ctor"), "got: {err}");
  assert_eq!(span_text(src, &err), "ctor");

  // `try_new` without `error`.
  let src = "#[view(try_new)] pub struct S { x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("error = E"), "got: {err}");
  assert_eq!(span_text(src, &err), "try_new");

  // Duplicate single-value option in one entry.
  let src = "pub struct S { #[view(get(vis = pub, vis = pub(crate)))] x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("twice"), "got: {err}");
  assert_eq!(span_text(src, &err), "vis");

  // Duplicate single-value option across two unnamed field entries.
  let src = "pub struct S { #[view(set(const), set(const = false))] x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("twice"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");

  // Disjoint unnamed entries on one field merge cleanly.
  let ok = parse_struct(
    "pub struct S { #[view(set(const, attrs(inline)), set(vis = pub(crate), attrs(cold)))] x: u8 }",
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

  // A getter with `fn` but no `type`, and a setter with `type` but no `fn`.
  let src = "pub struct S { #[view(get(fn = String::as_str))] x: String }";
  let err = parse_err(src);
  assert!(err.to_string().contains("type"), "got: {err}");
  assert_eq!(span_text(src, &err), "fn");

  let src = "pub struct S { #[view(set(type = &str))] x: String }";
  let err = parse_err(src);
  assert!(err.to_string().contains("fn"), "got: {err}");
  assert_eq!(span_text(src, &err), "type");

  // `type` without `fn` on getter IS `ViewSpec::TraitAs`.
  let ok = parse_struct("pub struct S { #[view(get(type = &str))] x: String }");
  assert_eq!(
    ok.fields()[0].families().getters()[0].view(),
    Some(&ViewSpec::TraitAs(parse_quote!(&str)))
  );

  // `fn` without `type` on setter IS valid (parameter is field type).
  let ok = parse_struct("pub struct S { #[view(set(fn = normalize))] x: String }");
  assert!(matches!(
    ok.fields()[0].families().setters()[0].conversion(),
    Some(Conversion::Fn(_))
  ));

  // `try` on setter without `error`.
  let src = "pub struct S { #[view(set(fn = parse, try))] x: u16 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("error = E"), "got: {err}");
  assert_eq!(span_text(src, &err), "try");

  // `error` on setter without `try`/`try_into`.
  let src = "pub struct S { #[view(set(fn = parse, error = MyErr))] x: u16 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("try"), "got: {err}");
  assert_eq!(span_text(src, &err), "error");

  // Bare generic under type-level `const` maps back to the originating type-level `const`.
  let src = "#[view(get(const))] pub struct S<T> { any: T }";
  let err = parse_err(src);
  assert!(err.to_string().contains("const = false"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");

  // `const` with `into`.
  let src = "pub struct S { #[view(set(const, into))] x: String }";
  let err = parse_err(src);
  assert!(err.to_string().contains("const = false"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");

  // Type-level option refusals.
  let src = "#[view(get(rename = foo))] pub struct S { x: u8 }";
  let err = parse_err(src);
  assert!(
    err.to_string().contains("not allowed at type level"),
    "got: {err}"
  );
  assert_eq!(span_text(src, &err), "rename");

  let src = "#[view(set(error = E))] pub struct S { x: u8 }";
  let err = parse_err(src);
  assert!(
    err.to_string().contains("not allowed at type level"),
    "got: {err}"
  );
  assert_eq!(span_text(src, &err), "error");

  // Unit struct refuses family words and `skip`, accepts `new` / `default` / `crate` / `view` / `debug`.
  let ok =
    parse_struct(r#"#[view(new(const), default, view = copy, debug = stdout)] pub struct U;"#);
  assert_eq!(ok.shape(), StructShape::Unit);
  assert_eq!(ok.debug(), Some(&DebugOut::Stdout));

  let src = "#[view(set)] pub struct U;";
  let err = parse_err(src);
  assert!(err.to_string().contains("unit struct"), "got: {err}");
  assert_eq!(span_text(src, &err), "set");

  let src = "#[view(skip)] pub struct U;";
  let err = parse_err(src);
  assert!(err.to_string().contains("unit struct"), "got: {err}");
  assert_eq!(span_text(src, &err), "skip");

  // `default(new = ...)` naming unknown, parameterized, or fallible constructor.
  let src = "#[view(default(new = missing))] pub struct S { x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("missing"), "got: {err}");
  assert_eq!(span_text(src, &err), "new");

  let src = "#[view(new, default(new = new))] pub struct S { x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("parameters"), "got: {err}");
  assert_eq!(span_text(src, &err), "new");

  // `default(fn(rename = ...))` and `default(const(const))` refused.
  let src = "pub struct S { #[view(default(value = 1, fn(rename = x)))] a: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("rename"), "got: {err}");
  assert_eq!(span_text(src, &err), "rename");

  let src = "pub struct S { #[view(default(value = 1, const(const)))] a: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("const"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");

  // Empty quoted vis rejected; invalid pub(...) restriction rejected.
  let src = r#"pub struct S { #[view(get(vis = ""))] a: u8 }"#;
  let err = parse_err(src);
  assert!(err.to_string().contains("visibility"), "got: {err}");

  let src = "pub struct S { #[view(get(vis = pub(bogus)))] a: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("visibility"), "got: {err}");

  // Generated generic parameter collision (`__VitrinaV`, `__VitrinaI`, `'__vitrina`).
  let src = "pub struct S<__VitrinaV> { #[view(set(try_into))] x: __VitrinaV }";
  let err = parse_err(src);
  assert!(err.to_string().contains("__VitrinaV"), "got: {err}");
  assert_eq!(span_text(src, &err), "__VitrinaV");

  let src = "pub struct S<const __VitrinaI: usize> { #[view(vec(contains))] items: Vec<u8> }";
  let err = parse_err(src);
  assert!(err.to_string().contains("__VitrinaI"), "got: {err}");
  assert_eq!(span_text(src, &err), "__VitrinaI");

  let src = "#[view(from_str)] pub enum E<'__vitrina> { A }";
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
      #[view(vec(item = tag))]
      tags: Vec<String>,
      #[view(with)]
      tag: String,
    }
  "#;
  let err = parse_err(src);
  let msg = err.to_string();
  assert!(msg.contains("with_tag"), "got: {msg}");
  assert!(msg.contains("tags"), "got: {msg}");
  assert!(msg.contains("tag"), "got: {msg}");

  // Bare `vec` + `with` does NOT collide (append builder only under `item = ...`).
  let ok = parse_struct("pub struct S { #[view(vec, with)] tags: Vec<String> }");
  assert_eq!(ok.fields().len(), 1);

  // Constructor colliding with getter.
  let src = r#"
    #[view(new(name = port))]
    pub struct S {
      port: u16,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("port"), "got: {err}");

  // `default_x` colliding with field `default_x`.
  let src = r#"
    pub struct S {
      #[view(default(value = 1, fn))]
      x: u8,
      default_x: u8,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("default_x"), "got: {err}");

  // Constructor `args(cap: usize)` colliding with field parameter `cap`.
  let src = r#"
    #[view(new(args(cap: usize)))]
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
    #[view(as_str)]
    pub enum E {
      #[view(is(rename = as_str))]
      A,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("as_str"), "got: {err}");

  // Methods under `cfg`s that differ do not collide: the user makes them exclusive, and rustc
  // reports a real overlap. Under the same `cfg` text they collide wherever both exist.
  let ok = parse_struct(
    r#"
    pub struct S {
      #[view(
        get(name = alt, attrs(cfg(feature = "a"))),
        get(name = alt, attrs(cfg(feature = "b"))),
      )]
      x: u8,
    }
    "#,
  );
  assert_eq!(ok.fields()[0].families().getters().len(), 2);

  let err = parse_err(
    r#"
    #[view(get(attrs(cfg(unix))))]
    pub struct S {
      read: u8,
      #[view(get(rename = read))]
      other: u8,
    }
    "#,
  );
  assert!(err.to_string().contains("read"), "got: {err}");

  let err = parse_err(
    r#"
    pub struct S {
      #[cfg(feature = "a")]
      #[view(
        get(name = alt, attrs(cfg(feature = "a"))),
        get(name = alt, attrs(cfg(feature = "a"))),
      )]
      x: u8,
    }
    "#,
  );
  assert!(err.to_string().contains("alt"), "got: {err}");
}

// ---- Doc-string normalization and foreign attributes ----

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
    #[view(debug = "out/s.rs")]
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
    #[view(skip(get), default(fields, bound = T: Default))]
    pub struct S<T> {
      #[view(default(value = 8, fn(name = custom_size, vis = pub(crate), const), const(name = CUSTOM_SIZE)))]
      size: usize,
      #[view(get)]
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
  // Getter `type` and `fn` split across unnamed entries and across attributes.
  let model = parse_struct(
    r#"
    pub struct S {
      #[view(get(type = &str))]
      #[view(get(fn = String::as_str, vis = pub(crate)))]
      a: String,
      #[view(
        set(type = &str),
        set(fn = parse_b),
        set(try),
        set(error = ParseErr),
      )]
      b: u32,
      #[view(with(try_into), with(error = ConvErr))]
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
      #[view(get(type = &str), get(name = raw_str, fn = String::as_str))]
      a: String,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("type"), "got: {err}");
  assert_eq!(span_text(src, &err), "fn");

  let src = r#"
    pub struct S {
      #[view(set(name = from_str, fn = parse_b), set(type = &str))]
      b: u32,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("fn"), "got: {err}");
  assert_eq!(span_text(src, &err), "type");

  // Duplicate single-value option across unnamed entries spans the second token.
  let src = "pub struct S { #[view(get(type = &str), get(type = &[u8]))] a: String }";
  let err = parse_err(src);
  assert!(err.to_string().contains("twice"), "got: {err}");
  assert_eq!(span_text(src, &err), "type");

  // Conflicting conversion across unnamed entries spans the second option.
  let src = "pub struct S { #[view(set(fn = parse), set(into))] a: u32 }";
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
    #[view(new, skip(get))]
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
        #[view(unwrap(rename = __vitrina_variant_name))]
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
      #[view(as_str, display, from_str(rename = __vitrina_as_str))]
      pub enum E {
        A,
      }
      "#,
      "__vitrina_as_str",
    ),
    (
      r#"
      #[view(new)]
      pub struct S {
        #[view(default(value = 1 + 1), get(rename = __vitrina_ctor_0_0))]
        x: u8,
      }
      "#,
      "__vitrina_ctor_0_0",
    ),
    (
      r#"
      #[view(new(args(__vitrina_x: u8)))]
      pub struct S {
        x: u8,
      }
      "#,
      "__vitrina_x",
    ),
    (
      r#"
      #[view(new)]
      pub struct Pool<const __vitrina_value: usize> {
        #[view(new(fn = core::convert::identity))]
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
  let src = "#[view(update(const))] pub struct S { x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("update"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");

  // Type-level `take(const)` underlines `const`.
  let src = "#[view(take(const))] pub struct S { x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("take"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");

  // Type-level `clear(const)` on non-option field underlines `const`.
  let src = "#[view(clear(const))] pub struct S { x: u8 }";
  let err = parse_err(src);
  assert!(err.to_string().contains("clear"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");

  // Type-level `set(const)` combined with field `set(into)` underlines `const`.
  let src = "#[view(set(const))] pub struct S { #[view(set(into))] x: String }";
  let err = parse_err(src);
  assert!(err.to_string().contains("const = false"), "got: {err}");
  assert_eq!(span_text(src, &err), "const");

  // `from_str(trim)` + `alias = " bad"` underlines the alias string literal.
  let src = r#"
    #[view(from_str(trim))]
    pub enum E {
      #[view(alias = " bad")]
      A,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("whitespace"), "got: {err}");
  assert_eq!(span_text(src, &err), r#"" bad""#);

  // `from_str(trim)` + `str = " bad"` underlines the `str` literal.
  let src = r#"
    #[view(from_str(trim))]
    pub enum E {
      #[view(str = " bad")]
      A,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("whitespace"), "got: {err}");
  assert_eq!(span_text(src, &err), r#"" bad""#);

  // `from_str(ignore_case)` unparsable string/alias underlines the exact literal.
  let src = r#"
    #[view(from_str(ignore_case))]
    pub enum E {
      #[view(str = "text/plain")]
      Plain,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("text/plain"), "got: {err}");
  assert_eq!(span_text(src, &err), r#""text/plain""#);

  let src = r#"
    #[view(from_str(ignore_case))]
    pub enum E {
      #[view(alias = "a/b")]
      Plain,
    }
  "#;
  let err = parse_err(src);
  assert!(err.to_string().contains("a/b"), "got: {err}");
  assert_eq!(span_text(src, &err), r#""a/b""#);

  // `from_str(ignore_case)` alias collision underlines the colliding alias literal.
  let src = r#"
    #[view(from_str(ignore_case))]
    pub enum E {
      Alpha,
      #[view(alias = "alpha")]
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
      #[view(rename = first)]
      u8,
      #[r#cfg(feature = "a")]
      #[view(rename = second)]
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
    #[view(as_str, from_str)]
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
    #[view(as_str, from_str)]
    pub enum Code {
      Ok = 7,
      Bad = 9,
    }
    "#,
  );
  assert!(model.emit_impls().is_ok());
}

#[test]
fn cfg_attr_generic_commas_keep_visible_values_and_spans() {
  for (src, expected) in [
    (
      r#"#[view(view = none, new(attrs(cfg_attr(any(), doc = __vitrina_doc::<u8, u16>()))))] pub struct S;"#,
      "__vitrina_doc",
    ),
    (
      r#"#[view(new(attrs(cfg_attr(any(), doc = pair::<u8, u16>("x"oops)))))] pub struct S;"#,
      r#""x"oops"#,
    ),
    (
      r#"#[view(new(attrs(doc = __vitrina_doc::<u8, u16>())))] pub struct S;"#,
      "__vitrina_doc",
    ),
    (
      r##"#[view(new(attrs(r#cfg_attr(user_macro!(__vitrina_hidden), r#cfg_attr(any(), doc = pair::<u8, u16>("x"oops)), allow(dead_code)))))] pub struct S;"##,
      r#""x"oops"#,
    ),
    (
      r#"#[cfg_attr(any(), doc = __vitrina_doc::<u8, u16>())] pub struct S;"#,
      "__vitrina_doc",
    ),
    (
      r#"#[view(new(attrs(cfg_attr(any(), ???, doc = __vitrina_doc::<u8, u16>()))))] pub struct S;"#,
      "__vitrina_doc",
    ),
  ] {
    let err = parse_err(src);
    assert_eq!(span_text(src, &err), expected, "{src}: {err}");
  }

  let src = r#"#[view(new(attrs(cfg_attr(any(), units(__vitrina_tag, "x"oops), doc = user_macro!(__vitrina_hidden, "x"oops), allow(dead_code)))))] pub struct S;"#;
  let model = parse_struct(src);
  assert!(model.check().is_ok());
  assert!(model.emit_item().is_ok());
  assert!(model.emit_impls().is_ok());
}

#[test]
fn cfg_attr_generic_commas_preserve_later_attribute_checks() {
  let src = r#"#[view(new(attrs(cfg_attr(any(), doc = pair::<u8, u16>(), target_feature(enable = "sse2")))), default)] pub struct S;"#;
  let err = parse_err(src);
  assert_eq!(span_text(src, &err), "target_feature");

  let src = r#"pub enum E { A(#[cfg_attr(any(), doc = pair::<u8, u16>(), view(get))] u8) }"#;
  let err = parse_err(src);
  assert_eq!(span_text(src, &err), "view(get)");

  let src = r#"pub struct S(#[cfg_attr(any(), doc = pair::<u8, u16>(), cfg(any()))] u8);"#;
  let err = parse_err(src);
  assert_eq!(
    span_text(src, &err),
    r#"#[cfg_attr(any(), doc = pair::<u8, u16>(), cfg(any()))]"#
  );
}

#[test]
fn nested_foreign_attributes_in_expressions_are_opaque() {
  let src = r#"
    #[view(default(fields), new)]
    pub struct S {
      #[view(
        default(value = { #[cfg_attr(any(), units("7"ms, __vitrina_tag))] let n = 7; n }),
        new(init(value = { #[cfg_attr(any(), units("7"ms, __vitrina_tag))] let n = 7; n })),
      )]
      x: u8,
    }
  "#;
  let model = parse_struct(src);
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let tokens = tokens.to_string();
    assert!(tokens.contains("\"7\"ms"), "{tokens}");
    assert!(tokens.contains("__vitrina_tag"), "{tokens}");
  }

  let raw = r##"#[view(default(fields))] pub struct S {
    #[view(default(value = { #![r#cfg_attr(any(), r#cfg_attr(all(), units("7"ms, __vitrina_tag)))] 7 }))]
    x: u8,
  }"##;
  assert!(parse_struct(raw).emit_impls().is_ok());
  let ty = r##"pub struct S { x: [u8; { #[r#cfg_attr(any(), units("7"ms, __vitrina_tag))] let n = 7; n }] }"##;
  assert!(parse_struct(ty).emit_impls().is_ok());

  let discarded = r#"{ #[cfg_attr(any(), units("7"ms, __vitrina_tag))] let n = 7; n }"#;
  assert!(
    parse_enum(&format!("pub enum E {{ A = {discarded} }}"))
      .emit_impls()
      .is_ok()
  );
  assert!(
    parse_struct(&format!("pub struct S {{ x: usize = {discarded} }}"))
      .emit_impls()
      .is_ok()
  );
}

#[test]
fn nested_attribute_visible_syntax_keeps_its_span() {
  for (src, expected) in [
    (
      r#"pub struct S { #[view(default(value = { #[__vitrina_attr] let n = 7; n }))] x: u8 }"#,
      "__vitrina_attr",
    ),
    (
      r#"pub struct S { #[view(default(value = { #[cfg_attr(any(), derive(__vitrina_Derive))] let n = 7; n }))] x: u8 }"#,
      "__vitrina_Derive",
    ),
    (
      r#"pub struct S { #[view(default(value = { #[cfg_attr(__vitrina_flag, units("7"ms))] let n = 7; n }))] x: u8 }"#,
      "__vitrina_flag",
    ),
    (
      r#"pub struct S { #[view(default(value = { #[cfg_attr(any(), doc = __vitrina_doc!())] let n = 7; n }))] x: u8 }"#,
      "__vitrina_doc",
    ),
    (
      r#"pub struct S { #[view(default(value = { #[cfg_attr(feature = "x"oops, allow(dead_code))] let n = 7; n }))] x: u8 }"#,
      r#""x"oops"#,
    ),
    (
      r#"pub struct S { #[view(default(value = { #[cfg_attr(any(), doc = "bad"oops)] let n = 7; n }))] x: u8 }"#,
      r#""bad"oops"#,
    ),
    (
      r#"pub struct S { #[view(default(value = { #[cfg_attr(any(), units("7"ms))] let _ = "bad"oops; 7 }))] x: u8 }"#,
      r#""bad"oops"#,
    ),
  ] {
    let err = parse_err(src);
    assert_eq!(span_text(src, &err), expected, "{src}: {err}");
  }
}

#[test]
fn discarded_discriminants_and_field_defaults_refuse_reserved_names() {
  for (src, expected) in [
    ("pub enum E { A = crate::__VITRINA_TAG }", "__VITRINA_TAG"),
    ("pub enum E { A = { r#__vitrina_tag } }", "r#__vitrina_tag"),
    ("pub enum E { A = __vitrina_tag!() }", "__vitrina_tag"),
    (
      "pub struct S { x: usize = crate::__VITRINA_TAG }",
      "__VITRINA_TAG",
    ),
    (
      "pub struct S { x: usize = __vitrina_tag!() }",
      "__vitrina_tag",
    ),
    (
      "pub enum E { A { x: usize = { r#__vitrina_tag } } }",
      "r#__vitrina_tag",
    ),
    (
      "pub enum E { A { x: usize = __vitrina_tag!() } }",
      "__vitrina_tag",
    ),
  ] {
    let err = parse_err(src);
    assert!(err.to_string().contains("__vitrina"), "{src}: {err}");
    assert_eq!(span_text(src, &err), expected, "{src}");
  }

  let en = parse_enum(
    r#"pub enum E { A = ORDINARY, B = good!(__vitrina_tag), C = { let _ = "__vitrina_tag"suffix; 3 } }"#,
  );
  assert!(en.emit_impls().is_ok());

  let structure = parse_struct(
    r#"pub struct S { x: usize = ORDINARY, y: usize = good!(__vitrina_tag), z: usize = { let _ = "__vitrina_tag"suffix; 3 } }"#,
  );
  assert!(
    structure
      .fields()
      .iter()
      .all(|field| field.default().is_none())
  );
  assert!(structure.emit_impls().is_ok());

  let en = parse_enum(
    r#"pub enum E { A { x: usize = ORDINARY, y: usize = good!(__vitrina_tag), z: usize = { let _ = "__vitrina_tag"suffix; 3 } } }"#,
  );
  assert!(en.emit_impls().is_ok());
}

// ---- Error types and unnamed-entry spans ----

#[test]
fn from_str_error_reusing_enum_name_refused() {
  let src = r#"
    #[view(from_str(error = Role))]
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
    #[view(from_str(error = r#Role))]
    pub enum Role {
      A,
    }
  "#;
  let err = parse_err(src_raw);
  assert!(err.to_string().contains("Role"), "got: {err}");
  assert_eq!(span_text(src_raw, &err), "r#Role");

  // The enum exists wherever the parser does, so a `cfg` on the parser changes nothing.
  let src_gated = r#"
    #[view(from_str(error = Role, attrs(cfg(any()))))]
    pub enum Role {
      A,
    }
  "#;
  let err = parse_err(src_gated);
  assert_eq!(span_text(src_gated, &err), "Role");
}

#[test]
fn inherited_const_on_bare_generic_skips_valid_by_ref_role() {
  let src = "#[view(get(by = ref, const), mut(const))] pub struct S<T> { x: T }";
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
    #[view(new(name = x))]
    pub struct S {
      #[view(get(name = alternate), get(by = ref))]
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
    #[view(new(name = x))]
    pub struct S {
      #[view(get(name = alternate))]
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
      #[view(rename = first)]
      u8,
      #[view(rename = second)]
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
      #[view(default(value = 8, fn(attrs(r#cfg(feature = "c")))))]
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
  // `fn new(CAP: usize)` under `impl<const CAP: usize>` reads the pattern `CAP` as the constant
  // (E0158). The model refuses it whatever the `cfg`s, at the argument or the field.
  for src in [
    r#"
    #[view(new(args(CAP: usize)))]
    pub struct Pool<const CAP: usize> {
      size: usize,
    }
    "#,
    r#"
    #[view(new(attrs(cfg(any())), args(CAP: usize)))]
    pub struct Pool<const CAP: usize> {
      size: usize,
    }
    "#,
    r#"
    #[view(new(attrs(cfg(target_os = "linux")), args(CAP: usize)))]
    pub struct Pool<#[cfg(target_os = "macos")] const CAP: usize> {
      size: usize,
    }
    "#,
  ] {
    let err = parse_err(src);
    assert!(err.to_string().contains("E0158"), "got: {err}");
    assert_eq!(span_text(src, &err), "CAP");
    assert_eq!(err.span().start().line, 2);
  }

  let src_field = r#"
    #[view(new)]
    pub struct Pool<const CAP: usize> {
      #[cfg(all())]
      CAP: usize,
    }
  "#;
  let err = parse_err(src_field);
  assert!(err.to_string().contains("E0158"), "got: {err}");
  assert_eq!(span_text(src_field, &err), "CAP");
  assert_eq!(err.span().start().line, 5);

  // A `rename` names the parameter otherwise.
  let renamed = parse_struct(
    r#"
    #[view(new)]
    pub struct Pool<const CAP: usize> {
      #[view(rename = capacity)]
      CAP: usize,
    }
    "#,
  );
  assert_eq!(renamed.ctors().len(), 1);
}

#[test]
fn vec_with_row_keeps_distinct_span_from_ordinary_with_family() {
  // `vec(item = tag, with)` generates `with_tag`, colliding with sibling `with_tag`; diagnostic
  // must highlight the `with` inside `vec(...)`, not the outer `with` entry.
  let src = r#"
    pub struct S {
      with_tag: u8,
      #[view(vec(item = tag, with), with)]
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
      #[view(vec(item = tag, with(const)), with)]
      tags: Vec<u8>,
    }
  "#;
  let err = parse_err(src_const);
  assert!(err.to_string().contains("never const"), "got: {err}");
  assert_eq!(span_text(src_const, &err), "const");
}

#[test]
fn generated_names_may_repeat_under_cfgs_the_user_makes_exclusive() {
  // The grammar reasons about no configuration. Names under different `cfg`s pass, default
  // helpers included: a real overlap is rustc's duplicate definition.
  let model = parse_struct(
    r#"
    pub struct S {
      #[view(default(value = 1, fn(name = shared, attrs(cfg(unix)))))]
      a: u8,
      #[view(default(value = 2, fn(name = shared, attrs(cfg(not(unix))))))]
      b: u8,
      #[view(get(name = read, attrs(cfg(feature = "x"))))]
      c: u8,
      #[view(get(name = read, attrs(cfg(not(feature = "x")))))]
      d: u8,
    }
    "#,
  );
  assert!(model.emit_impls().is_ok());

  // A pair under the same `cfg` text, or with one of the two under none, collides wherever both
  // exist, whatever the `cfg` says.
  for src in [
    r#"
    pub struct S {
      read: u8,
      #[view(get(name = read, attrs(cfg(any()))))]
      other: u8,
    }
    "#,
    r#"
    pub struct S {
      #[view(get(name = read, attrs(cfg(any()))))]
      a: u8,
      #[view(get(name = read, attrs(cfg(any()))))]
      b: u8,
    }
    "#,
    r#"
    pub struct S {
      #[view(default(value = 1, fn(name = shared, attrs(cfg(any())))))]
      a: u8,
      #[view(default(value = 2, fn(name = shared)))]
      b: u8,
    }
    "#,
  ] {
    let err = parse_err(src);
    let message = err.to_string();
    assert!(
      message.contains("read") || message.contains("shared"),
      "got: {message}"
    );
  }

  // In derive input a surviving field's `cfg` is dropped: the field is always there.
  let src_ctor = r#"
    #[view(new(attrs(cfg(not(unix))), args(fd: u32)))]
    pub struct Handle {
      #[cfg(unix)]
      fd: u32,
    }
  "#;
  let err = parse_err(src_ctor);
  assert!(err.to_string().contains("fd"), "got: {err}");
  assert_eq!(span_text(src_ctor, &err), "fd");

  let src_variant = r#"
    #[view(as_str(rename = is_posix, attrs(cfg(not(unix)))))]
    pub enum Os {
      #[cfg(unix)]
      Posix,
    }
  "#;
  let err = parse_err(src_variant);
  assert!(err.to_string().contains("is_posix"), "got: {err}");
}

#[test]
fn duplicate_ctor_args_are_refused_and_quoted_args_parse() {
  // Two extra arguments with one name are refused at the second, whatever the constructor's
  // `cfg`s.
  for src in [
    r#"
    #[view(new(args(x: u8, x: u8)))]
    pub struct S;
    "#,
    r#"
    #[view(new(attrs(cfg(any())), args(x: u8, x: u8)))]
    pub struct S;
    "#,
  ] {
    let err = parse_err(src);
    assert!(err.to_string().contains("`x`"), "got: {err}");
    assert_eq!(span_text(src, &err), "x");
    let line = src.lines().nth(err.span().start().line - 1).unwrap();
    assert_eq!(
      err.span().start().column,
      line.rfind("x:").expect("second x present")
    );
  }
  // The model refuses the second of three, `r#x`, and the span is the one it refused.
  let src = "#[view(new(args(x: u8, r#x: u8, x: u8)))] pub struct S;";
  let err = parse_err(src);
  assert_eq!(span_text(src, &err), "r#x");

  // Bare and quoted `args(...)` names and types produce equivalent constructor models.
  let bare = parse_struct(
    r#"
    #[view(new(args(extra: u16, count: usize)))]
    pub struct S;
    "#,
  );
  let quoted = parse_struct(
    r#"
    #[view(new(args("extra": "u16", count: "usize")))]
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

#[test]
fn a_type_level_vec_take_switch_reaches_vec_fields_only() {
  // `vec(take = false)` is the `vec` fields' default: a plain field keeps a `take` the type level
  // asks for, and a `vec` field that decides `take` itself keeps its own.
  let model = parse_struct(
    r#"
    #[view(take, vec(take = false))]
    pub struct S {
      value: u8,
    }
    "#,
  );
  assert_eq!(model.merge_field(0).unwrap().families().takes().len(), 1);

  let model = parse_struct(
    r#"
    #[view(vec(take = false))]
    pub struct S {
      #[view(vec)]
      items: Vec<u8>,
      #[view(vec(take))]
      kept: Vec<u8>,
    }
    "#,
  );
  assert!(model.merge_field(0).unwrap().families().takes().is_empty());
  assert_eq!(model.merge_field(1).unwrap().families().takes().len(), 1);

  // A named `take` adds only itself: the default `take_items` stays off, so a sibling field
  // `take_items` keeps its getter.
  let model = parse_struct(
    r#"
    #[view(vec(take = false))]
    pub struct S {
      #[view(vec, take(name = drain))]
      items: Vec<u8>,
      take_items: u8,
    }
    "#,
  );
  let merged = model.merge_field(0).unwrap();
  let takes = merged.families().takes();
  assert_eq!(takes.len(), 1);
  assert_eq!(takes[0].common().name().unwrap().to_string(), "drain");

  // A type-level `take` beside the switch contradicts it on a `vec` field.
  let src = r#"
    #[view(take, vec(take = false))]
    pub struct S {
      #[view(vec)]
      items: Vec<u8>,
    }
  "#;
  let err = parse_err(src);
  assert_eq!(span_text(src, &err), "take");
  assert_eq!(err.span().start().line, 2);
  let line = src.lines().nth(1).unwrap();
  assert_eq!(err.span().start().column, line.rfind("take").unwrap());
}

#[test]
fn a_suffixed_string_literal_is_refused() {
  // Rust reads `"copy"const` as one literal with the suffix `const`, which a missing comma
  // leaves. Every string a vitrina value reads refuses a suffix at the literal.
  for (src, literal) in [
    (
      r#"pub struct S { #[view(get(by = "copy"const))] x: u8 }"#,
      r#""copy"const"#,
    ),
    (
      r#"#[view(as_str)] pub enum E { #[view(str = "a"b)] A }"#,
      r#""a"b"#,
    ),
    (
      r#"#[view(from_str)] pub enum E { #[view(alias = "a"b)] A }"#,
      r#""a"b"#,
    ),
    (
      r#"pub struct S { #[view(get(doc = "x"y))] x: u8 }"#,
      r#""x"y"#,
    ),
    (
      r#"#[view(debug = "out.rs"x)] pub struct S { x: u8 }"#,
      r#""out.rs"x"#,
    ),
    (
      r#"#[view(as_str, rename_all = "snake_case"x)] pub enum E { A }"#,
      r#""snake_case"x"#,
    ),
    (
      r#"pub struct S { #[view(rename = "kind"x)] x: u8 }"#,
      r#""kind"x"#,
    ),
    // In a value expression, the model refuses it, and the grammar maps the literal.
    (
      r#"pub struct S { #[view(default(value = "abc"oops))] a: &'static str }"#,
      r#""abc"oops"#,
    ),
    (
      r#"#[view(new)] pub struct S { #[view(new(init(value = { "x"y })))] a: &'static str }"#,
      r#""x"y"#,
    ),
    // Explicit `attrs(...)` name-value expressions and built-in lists, including under `cfg_attr`
    // or hidden behind `cfg(any())`.
    (
      r#"pub struct S { #[view(get(attrs(doc = "abc"oops)))] a: u8 }"#,
      r#""abc"oops"#,
    ),
    (
      r#"pub struct S { #[view(get(attrs(cfg(any()), doc = "abc"oops)))] a: u8 }"#,
      r#""abc"oops"#,
    ),
    (
      r#"pub struct S { #[view(get(attrs(cfg_attr(any(), doc = "abc"oops))))] a: u8 }"#,
      r#""abc"oops"#,
    ),
    (
      r#"#[view(as_str(attrs(must_use = "ret"oops)))] pub enum E { A }"#,
      r#""ret"oops"#,
    ),
  ] {
    let err = parse_err(src);
    assert!(err.to_string().contains("suffix"), "{src}: {err}");
    assert_eq!(span_text(src, &err), literal, "{src}");
  }

  // Opaque foreign list attributes and outer foreign attributes are preserved untouched.
  let _ = parse_struct(
    r#"
    #[foreign_item = "abc"dsl]
    pub struct S {
      #[foreign_field = "abc"dsl]
      #[view(get(attrs(foreign_dsl("abc"dsl), cfg_attr(any(), foreign_dsl("abc"dsl)), doc = user_macro!("abc"dsl))))]
      a: u8,
    }
    "#,
  );
}

#[test]
fn local_macro_rules_definitions_keep_their_bodies_opaque() {
  for body in [
    r#"{ macro_rules! local { ("7"ms, __vitrina_hidden) => { __vitrina_expansion!("8"ms) } } local!("7"ms, __vitrina_hidden) }"#,
    r#"{ macro_rules! local (("7"ms, __vitrina_hidden) => { 7 }); local!("7"ms, __vitrina_hidden) }"#,
    r#"{ macro_rules! local [("7"ms, __vitrina_hidden) => { 7 }]; local!("7"ms, __vitrina_hidden) }"#,
    r##"{ macro_rules! r#type { ("7"ms, __vitrina_hidden) => { 7 } } r#type!("7"ms, __vitrina_hidden) }"##,
  ] {
    let src =
      format!("#[view(default(fields))] pub struct S {{ #[view(default(value = {body}))] x: u8 }}");
    let model = parse_struct(&src);
    assert!(model.emit_item().is_ok(), "{src}");
    assert!(model.emit_impls().is_ok(), "{src}");
  }

  for (src, expected) in [
    (
      r##"pub struct S { #[view(default(value = { macro_rules! r#__vitrina_bad { () => { 7 } } 7 }))] x: u8 }"##,
      "r#__vitrina_bad",
    ),
    (
      r#"pub struct S { #[view(default(value = { macro_rules! local { ("7"ms) => { 7 } } __vitrina_visible }))] x: u8 }"#,
      "__vitrina_visible",
    ),
    (
      r#"pub struct S { #[view(default(value = { macro_rules! local { ("7"ms) => { 7 } } let _ = "bad"oops; 7 }))] x: u8 }"#,
      r#""bad"oops"#,
    ),
  ] {
    let err = parse_err(src);
    assert_eq!(span_text(src, &err), expected, "{src}: {err}");
  }
}

#[test]
fn edition_keyword_macro_arguments_remain_opaque() {
  for src in [
    r#"pub struct S { #[view(default(value = gen!("7"ms)))] x: u8 }"#,
    "pub struct S { #[view(default(value = gen!(__vitrina_x)))] x: u8 }",
    r##"pub struct S { #[view(default(value = r#gen!("7"ms)))] x: u8 }"##,
    "pub struct S { #[view(default(value = r#gen!(__vitrina_x)))] x: u8 }",
    r#"pub struct S { #[view(get(attrs(doc = gen!("7"ms))))] x: u8 }"#,
  ] {
    let model = parse_struct(src);
    assert!(model.emit_impls().is_ok(), "{src}");
    assert!(model.emit_item().is_ok(), "{src}");
  }

  for (src, expected) in [
    (
      "pub struct S { #[view(default(value = __vitrina_gen!(ok)))] x: u8 }",
      "__vitrina_gen",
    ),
    (
      "pub struct S { #[view(default(value = if !(__vitrina_x) { 1 } else { 0 }))] x: u8 }",
      "__vitrina_x",
    ),
    (
      r#"pub struct S { #[view(default(value = if !("7"ms.is_empty()) { 1 } else { 0 }))] x: u8 }"#,
      r#""7"ms"#,
    ),
  ] {
    let err = parse_err(src);
    assert_eq!(span_text(src, &err), expected, "{src}: {err}");
  }
}

#[test]
fn a_reserved_attribute_path_is_refused_at_the_path() {
  // An `attrs(...)` path or explicit name-value expression is the user's syntax, including inside
  // `cfg_attr`. Macro argument tokens and `allow(...)` lint lists remain opaque.
  for (src, expected) in [
    (
      "#[view(new(attrs(__vitrina_hook)))] pub struct S;",
      "__vitrina_hook",
    ),
    (
      "#[view(new(attrs(cfg_attr(unix, __vitrina_hook))))] pub struct S;",
      "__vitrina_hook",
    ),
    (
      "pub struct S { #[view(get(attrs(__vitrina_hook)))] a: u8 }",
      "__vitrina_hook",
    ),
    (
      "#[view(as_str(attrs(__vitrina_hook)))] pub enum E { A }",
      "__vitrina_hook",
    ),
    (
      "pub struct S { #[view(get(attrs(doc = __vitrina_doc!())))] a: u8 }",
      "__vitrina_doc",
    ),
    (
      "pub struct S { #[view(get(attrs(cfg_attr(any(), doc = __vitrina_doc!()))))] a: u8 }",
      "__vitrina_doc",
    ),
    (
      "#[view(as_str(attrs(must_use = __vitrina_msg!())))] pub enum E { A }",
      "__vitrina_msg",
    ),
  ] {
    let err = parse_err(src);
    assert!(err.to_string().contains("__vitrina"), "{src}: {err}");
    assert_eq!(span_text(src, &err), expected, "{src}");
  }

  let _ = parse_struct(
    "pub struct S { #[view(get(attrs(doc = user_macro!(__vitrina_ok), allow(__vitrina_lint))))] a: u8 }",
  );
}

#[test]
fn retained_builtin_attribute_values_refuse_reserved_names_at_the_identifier() {
  for (src, expected) in [
    ("#[doc = __vitrina_item!()] pub struct S;", "__vitrina_item"),
    (
      "#[r#doc = r#__vitrina_item!()] pub enum E { A }",
      "r#__vitrina_item",
    ),
    (
      "#[deprecated = crate::__vitrina_item!()] pub struct S;",
      "__vitrina_item",
    ),
    (
      "pub struct S { #[must_use = __vitrina_field!()] x: u8 }",
      "__vitrina_field",
    ),
    (
      "pub enum E { #[doc = __vitrina_variant!()] A }",
      "__vitrina_variant",
    ),
    (
      "#[cfg_attr(unix, cfg_attr(windows, doc = __vitrina_item!()))] pub enum E { A }",
      "__vitrina_item",
    ),
    (
      "pub enum E { A(#[doc = __vitrina_payload!()] u8) }",
      "__vitrina_payload",
    ),
    (
      "pub enum E { A { #[cfg_attr(unix, deprecated = __vitrina_payload!())] x: u8 } }",
      "__vitrina_payload",
    ),
  ] {
    let err = parse_err(src);
    assert!(err.to_string().contains("__vitrina"), "{src}: {err}");
    assert_eq!(span_text(src, &err), expected, "{src}");
  }

  let model = parse_struct(
    r#"
    #[doc = "item"]
    pub struct S {
      #[doc = "field"]
      #[doc = user_macro!(__vitrina_hidden, "value"suffix)]
      #[doc = "value"suffix]
      #[foreign = __vitrina_hidden!()]
      #[cfg_attr(unix, foreign = __vitrina_hidden!(), allow(__vitrina_lint))]
      x: u8,
    }
    "#,
  );
  assert_eq!(model.docs(), &["item"]);
  assert_eq!(model.fields()[0].docs(), &["field"]);
  assert!(model.emit_impls().is_ok());
  assert!(model.emit_item().is_ok());

  let model = parse_enum(
    r#"
    pub enum E {
      A(#[doc = user_macro!(__vitrina_hidden)]
        #[foreign = __vitrina_hidden!()]
        #[cfg_attr(unix, allow(__vitrina_lint))] u8),
    }
    "#,
  );
  assert!(model.emit_impls().is_ok());
  assert!(model.emit_item().is_ok());
}

#[test]
fn explicit_cfg_predicates_refuse_reserved_names_at_the_identifier() {
  for (src, expected) in [
    (
      "#[view(new(attrs(cfg(__vitrina_hidden))))] pub struct S;",
      "__vitrina_hidden",
    ),
    (
      "#[view(new(attrs(r#cfg(any(unix, r#__vitrina_hidden)))))] pub struct S;",
      "r#__vitrina_hidden",
    ),
    (
      "#[view(new(attrs(cfg_attr(__vitrina_hidden, track_caller))))] pub struct S;",
      "__vitrina_hidden",
    ),
    (
      "#[view(new(attrs(cfg_attr(unix, cfg_attr(all(__vitrina_hidden), track_caller)))))] pub struct S;",
      "__vitrina_hidden",
    ),
    (
      "#[view(as_str(attrs(cfg_attr(unix, cfg(any(__vitrina_hidden))))))] pub enum E { A }",
      "__vitrina_hidden",
    ),
  ] {
    let err = parse_err(src);
    assert!(err.to_string().contains("__vitrina"), "{src}: {err}");
    assert_eq!(span_text(src, &err), expected, "{src}");
  }

  let _ = parse_struct(
    r#"
    #[view(new(attrs(
      cfg(any(user_macro!(__vitrina_hidden))),
      cfg_attr(
        user_macro!(__vitrina_hidden),
        allow(__vitrina_lint), warn(__vitrina_lint), deny(__vitrina_lint),
        forbid(__vitrina_lint), expect(__vitrina_lint)
      )
    )))]
    pub struct S;
    "#,
  );
}

#[test]
fn retained_and_dropped_cfg_predicates_refuse_reserved_names_at_the_identifier() {
  for (src, expected) in [
    ("#[cfg(__vitrina_item)] pub struct S;", "__vitrina_item"),
    (
      "#[cfg_attr(unix, cfg(__vitrina_item))] pub enum E { A }",
      "__vitrina_item",
    ),
    (
      "pub struct S { #[r#cfg(r#__vitrina_field)] x: u8 }",
      "r#__vitrina_field",
    ),
    (
      "pub struct S { #[cfg_attr(unix, cfg(__vitrina_field))] x: u8 }",
      "__vitrina_field",
    ),
    (
      "pub enum E { #[r#cfg(__vitrina_variant)] A }",
      "__vitrina_variant",
    ),
    (
      "pub enum E { #[cfg_attr(__vitrina_variant, allow(dead_code))] A }",
      "__vitrina_variant",
    ),
    (
      "pub enum E { A(#[cfg(__vitrina_payload)] u8) }",
      "__vitrina_payload",
    ),
    (
      "pub enum E { A { #[cfg_attr(unix, cfg(__vitrina_payload))] x: u8 } }",
      "__vitrina_payload",
    ),
  ] {
    let err = parse_err(src);
    assert!(err.to_string().contains("__vitrina"), "{src}: {err}");
    assert_eq!(span_text(src, &err), expected, "{src}");
  }

  let _ = parse_struct(
    r#"
    pub struct S {
      #[cfg(any(user_macro!(__vitrina_hidden)))]
      #[cfg_attr(user_macro!(__vitrina_hidden), allow(__vitrina_lint), foreign(__vitrina_tokens), foreign_value = __vitrina_value)]
      x: u8,
    }
    "#,
  );
  let _ = parse_enum(
    r#"
    pub enum E {
      A(#[cfg_attr(user_macro!(__vitrina_hidden), allow(__vitrina_lint), foreign(__vitrina_tokens))] u8),
    }
    "#,
  );
}

#[test]
fn singular_vec_collision_highlights_item_singular_rather_than_field_rename() {
  // `push_tag` and `tag_at` take their names from `vec(item = tag)`, not `rename = labels`.
  let src_push = r#"
    pub struct S {
      push_tag: u8,
      #[view(rename = labels, vec(item = tag))]
      tags: Vec<u8>,
    }
  "#;
  let err = parse_err(src_push);
  assert!(err.to_string().contains("push_tag"), "got: {err}");
  assert_eq!(span_text(src_push, &err), "tag");

  let src_at = r#"
    #[view(vec(at))]
    pub struct S {
      tag_at: u8,
      #[view(rename = labels, vec(item = tag))]
      tags: Vec<u8>,
    }
  "#;
  let err = parse_err(src_at);
  assert!(err.to_string().contains("tag_at"), "got: {err}");
  assert_eq!(span_text(src_at, &err), "tag");

  // Rows named by the field stem (`labels_extend`) still highlight `rename = labels`, and an
  // explicit row rename (`push(rename = bad_push)`) takes precedence over `item = tag`.
  let src_extend = r#"
    pub struct S {
      labels_extend: u8,
      #[view(rename = labels, vec(item = tag))]
      tags: Vec<u8>,
    }
  "#;
  let err = parse_err(src_extend);
  assert!(err.to_string().contains("labels_extend"), "got: {err}");
  assert_eq!(span_text(src_extend, &err), "labels");

  let src_row_rename = r#"
    pub struct S {
      bad_push: u8,
      #[view(rename = labels, vec(item = tag, push(rename = bad_push)))]
      tags: Vec<u8>,
    }
  "#;
  let err = parse_err(src_row_rename);
  assert!(err.to_string().contains("bad_push"), "got: {err}");
  assert_eq!(span_text(src_row_rename, &err), "bad_push");
}

#[test]
fn target_feature_refusal_points_at_the_attribute() {
  // The model refuses `target_feature` on what generated code calls; the span is the
  // `target_feature` of the called item, under a `cfg_attr` too.
  for src in [
    r#"#[view(new(attrs(target_feature(enable = "sse2"))), default)] pub struct S;"#,
    r#"#[view(new(attrs(cfg_attr(unix, target_feature(enable = "sse2")))), default)] pub struct S;"#,
    r#"pub struct S { #[view(default(value = 1, fn(attrs(target_feature(enable = "sse2")))))] a: u8 }"#,
    r#"pub struct S { #[view(default(value = 1, const(attrs(cfg_attr(unix, target_feature(enable = "sse2"))))))] a: u8 }"#,
    r#"#[view(from_str(attrs(target_feature(enable = "sse2"))))] pub enum E { A }"#,
  ] {
    let err = parse_err(src);
    assert!(err.to_string().contains("E0133"), "{src}: {err}");
    assert_eq!(span_text(src, &err), "target_feature", "{src}");
  }

  // With two cfg-exclusive `new` constructors both carrying `target_feature`, where the first takes
  // arguments and the second takes none, automatic `Default` refuses the second constructor and
  // highlights its `target_feature` rather than the first constructor's legal attribute.
  let multi_new = "\
#[view(
  new(attrs(cfg(unix), target_feature(enable = \"sse2\")), args(_n: u8)),
  new(attrs(cfg(not(unix)), target_feature(enable = \"avx2\"))),
  default,
)]
pub struct S;";
  let err = parse_err(multi_new);
  assert!(err.to_string().contains("E0133"), "{err}");
  assert_eq!(span_text(multi_new, &err), "target_feature");
  assert_eq!(err.span().start().line, 3, "expected second `new` line");
}

#[test]
fn cfg_attr_existence_text_and_dropped_syntax_reserved_paths_are_checked() {
  // `#[cfg_attr(unix, cfg(windows))]` normalizes identically to `#[cfg(any(not(unix), windows))]`.
  let src_cfg = r#"
    pub struct S {
      #[view(get(name = shared, attrs(cfg_attr(unix, cfg(windows)))))]
      a: u8,
      #[view(get(name = shared, attrs(cfg(any(not(unix), windows)))))]
      b: u8,
    }
  "#;
  let err = parse_err(src_cfg);
  assert!(err.to_string().contains("shared"), "got: {err}");

  // Reserved `__vitrina` identifiers in field visibility paths, variant field attributes, and
  // `cfg_attr(..., derive(...))` paths are refused at the offending identifier.
  for (src, expected) in [
    (
      "pub struct S { pub(in crate::__vitrina_mod) a: u8 }",
      "__vitrina_mod",
    ),
    ("pub enum E { A(#[__vitrina_hook] u8) }", "__vitrina_hook"),
    (
      "pub enum E { A(#[cfg_attr(unix, __vitrina_hook)] u8) }",
      "__vitrina_hook",
    ),
    (
      "#[cfg_attr(unix, derive(__vitrina_Derive))] pub struct S { a: u8 }",
      "__vitrina_Derive",
    ),
  ] {
    let err = parse_err(src);
    assert!(err.to_string().contains("__vitrina"), "{src}: {err}");
    assert_eq!(span_text(src, &err), expected, "{src}");
  }

  let err = parse_err("pub enum E { A { #[cfg_attr(unix, view(get))] x: u8 } }");
  assert!(
    err.to_string().contains("not on one of its fields"),
    "got: {err}"
  );
}

// ---- `map` and `members` shape words ----

#[test]
fn map_and_members_words_and_row_switches() {
  let model = parse_struct(
    r#"
    #[view(map(len, remove = false, take = false), members(contains))]
    pub struct S<T> {
      #[view(map(
        item = score,
        get,
        get_mut(rename = score_mut),
        contains_key,
        insert(vis = pub(crate), doc = "Inserts a score.", bound = T: Clone),
        with,
        take(rename = drain_scores),
      ))]
      scores: HashMap<String, T>,
      #[view(members(item = tag, len, is_empty, retain = false))]
      tags: BTreeSet<String>,
      #[view(members)]
      labels: BTreeSet<String>,
    }
    "#,
  );

  match model.fields()[0].shape() {
    FieldShape::Map(shape) => {
      assert_eq!(shape.singular(), Some(&parse_quote!(score)));
      assert_eq!((shape.key(), shape.value()), (None, None));
    }
    other => panic!("expected the map shape, got {other:?}"),
  }
  match model.fields()[1].shape() {
    FieldShape::Members(shape) => {
      assert_eq!(shape.singular(), Some(&parse_quote!(tag)));
      assert_eq!(shape.member(), None);
    }
    other => panic!("expected the members shape, got {other:?}"),
  }

  let scores = model.merge_field(0).unwrap();
  let table = scores.families().map();
  for (row, enabled) in [
    (MapRow::Len, true),
    (MapRow::IsEmpty, false),
    (MapRow::Get, true),
    (MapRow::GetMut, true),
    (MapRow::ContainsKey, true),
    (MapRow::Insert, true),
    (MapRow::With, true),
    (MapRow::Extend, true),
    (MapRow::Remove, false),
    (MapRow::Retain, true),
  ] {
    assert_eq!(table.row(row).enabled(), Some(enabled), "{row:?}");
  }
  assert_eq!(
    table.row(MapRow::GetMut).common().rename(),
    Some(&parse_quote!(score_mut))
  );
  let insert = table.row(MapRow::Insert).common();
  assert_eq!(insert.vis(), Some(&parse_quote!(pub(crate))));
  assert_eq!(insert.doc(), Some("Inserts a score."));
  assert_eq!(insert.bounds().len(), 1);
  // The field's own `take` overrides the type-level `map(take = false)`.
  assert_eq!(scores.families().takes().len(), 1);
  assert_eq!(
    scores.families().takes()[0].common().rename(),
    Some(&parse_quote!(drain_scores))
  );
  // A field has one table: the old vec rows are off and the members rows remain unset.
  assert_eq!(
    scores.families().vec().row(VecKey::Insert).enabled(),
    Some(false)
  );
  assert_eq!(
    scores.families().members().row(SetRow::Insert).enabled(),
    None
  );

  let tags = model.merge_field(1).unwrap();
  let table = tags.families().members();
  for (row, enabled) in [
    (SetRow::Len, true),
    (SetRow::IsEmpty, true),
    (SetRow::Contains, true),
    (SetRow::Insert, true),
    (SetRow::With, true),
    (SetRow::Extend, true),
    (SetRow::Remove, true),
    (SetRow::Retain, false),
  ] {
    assert_eq!(table.row(row).enabled(), Some(enabled), "{row:?}");
  }
  assert_eq!(tags.families().takes().len(), 1);

  // Without `item` the append builder is off, and the type-level `contains` reaches the field.
  let labels = model.merge_field(2).unwrap();
  let table = labels.families().members();
  assert_eq!(table.row(SetRow::With).enabled(), Some(false));
  assert_eq!(table.row(SetRow::Contains).enabled(), Some(true));
  assert_eq!(table.row(SetRow::Insert).enabled(), Some(true));
}

#[test]
fn a_type_level_table_reaches_its_words_fields_only() {
  let model = parse_struct(
    r#"
    #[view(map(len, take = false), members(take = false))]
    pub struct S {
      plain: u8,
      #[view(vec)]
      items: Vec<u8>,
      #[view(map)]
      scores: HashMap<String, u32>,
      #[view(members)]
      tags: BTreeSet<String>,
    }
    "#,
  );
  let merged = model.merge_fields().unwrap();
  assert_eq!(merged[0].families().map().row(MapRow::Len).enabled(), None);
  assert_eq!(merged[1].families().map().row(MapRow::Len).enabled(), None);
  assert_eq!(merged[1].families().takes().len(), 1, "the `vec` field");
  assert_eq!(
    merged[2].families().map().row(MapRow::Len).enabled(),
    Some(true)
  );
  assert!(merged[2].families().takes().is_empty());
  assert!(merged[3].families().takes().is_empty());
}

#[test]
fn higher_ranked_equalities_are_preserved_for_enabled_rows() {
  let bound = "BTreeSet<u8>: for<'a> ::vitrina::Set<Member = Id<'a, T>>";
  for options in [
    format!("members, bound = \"{bound}\""),
    format!("members(insert(bound = \"{bound}\"))"),
    format!(
      "members(len, is_empty = false, contains = false, insert = false, extend = false, remove = false, retain = false), bound = \"{bound}\""
    ),
  ] {
    let src = format!("pub struct S<T: ?Sized> {{ #[view({options})] s: BTreeSet<u8> }}");
    let model = parse_struct(&src);
    assert!(model.check().is_ok());
    assert!(model.emit_impls().is_ok());
  }
}

#[test]
fn higher_ranked_equalities_are_kept_at_each_scope() {
  let equality: syn::WherePredicate =
    parse_quote!(BTreeSet<u8>: for<'a> ::vitrina::Set<Member = Id<'a, T>>);
  let item = parse_struct(
    "pub struct S<T: ?Sized> where BTreeSet<u8>: for<'a> ::vitrina::Set<Member = Id<'a, T>> { #[view(members)] s: BTreeSet<u8> }",
  );
  assert_eq!(
    item.generics().where_clause.as_ref().unwrap().predicates[0],
    equality
  );
  let field = parse_struct(
    "pub struct S<T: ?Sized> { #[view(members, bound = \"BTreeSet<u8>: for<'a> ::vitrina::Set<Member = Id<'a, T>>\")] s: BTreeSet<u8> }",
  );
  assert_eq!(field.fields()[0].bounds()[0], equality);
  let row = parse_struct(
    "pub struct S<T: ?Sized> { #[view(members(insert(bound = \"BTreeSet<u8>: for<'a> ::vitrina::Set<Member = Id<'a, T>>\")))] s: BTreeSet<u8> }",
  );
  assert_eq!(
    row.fields()[0]
      .families()
      .members()
      .row(SetRow::Insert)
      .common()
      .bounds()[0],
    equality
  );
  for model in [item, field, row] {
    assert!(model.emit_impls().is_ok());
  }
}

#[test]
fn repeated_bound_options_keep_every_predicate() {
  let equality = "BTreeSet<u8>: for<'a> ::vitrina::Set<Member = Id<'a, T>>";
  for options in [
    format!("bound = \"{equality}\", r#bound = \"T: Clone\""),
    format!("bound = \"T: Clone, {equality}\", r#bound = \"T: Copy\""),
    format!("bound = \"T: Clone\", r#bound = \"T: Copy, {equality}\""),
  ] {
    let row =
      format!("pub struct S<T: ?Sized> {{ #[view(members(insert({options})))] s: BTreeSet<u8> }}");
    let model = parse_struct(&row);
    let bounds = model.fields()[0]
      .families()
      .members()
      .row(SetRow::Insert)
      .common()
      .bounds();
    assert_eq!(
      bounds
        .iter()
        .filter(|p| **p == syn::parse_str::<syn::WherePredicate>(equality).unwrap())
        .count(),
      1
    );
    let field =
      format!("pub struct S<T: ?Sized> {{ #[view(members, {options})] s: BTreeSet<u8> }}");
    let model = parse_struct(&field);
    assert_eq!(
      model.fields()[0]
        .bounds()
        .iter()
        .filter(|p| **p == syn::parse_str::<syn::WherePredicate>(equality).unwrap())
        .count(),
      1
    );
  }
}

#[test]
fn a_skip_of_a_shared_key_names_the_row_of_each_table() {
  let model = parse_struct(
    r#"
    #[view(skip(insert, contains, len, get, with, take))]
    pub struct S {
      #[view(skip(contains_key, get_mut), map)]
      scores: HashMap<String, u32>,
    }
    "#,
  );
  let skips = model.defaults().skips();
  for family in [
    Family::Vec(VecKey::Insert),
    Family::Map(MapRow::Insert),
    Family::Members(SetRow::Insert),
    Family::Vec(VecKey::Contains),
    Family::Members(SetRow::Contains),
    Family::Vec(VecKey::Len),
    Family::Map(MapRow::Len),
    Family::Members(SetRow::Len),
    Family::Get,
    Family::With,
    Family::Take,
  ] {
    assert!(skips.contains(&family), "{family:?}");
  }
  // A family wins where a key shares its spelling: `get` and `with` are the families.
  for family in [
    Family::Map(MapRow::Get),
    Family::Map(MapRow::With),
    Family::Members(SetRow::With),
    Family::Vec(VecKey::With),
  ] {
    assert!(!skips.contains(&family), "{family:?}");
  }
  assert_eq!(
    model.fields()[0].families().skips(),
    [
      Family::Map(MapRow::ContainsKey),
      Family::Map(MapRow::GetMut)
    ]
  );

  let merged = model.merge_field(0).unwrap();
  let table = merged.families().map();
  assert_eq!(table.row(MapRow::Insert).enabled(), Some(false));
  assert_eq!(table.row(MapRow::Remove).enabled(), Some(true));
}

#[test]
fn map_and_members_refusals_with_spans() {
  for (src, message, token) in [
    (
      "pub struct S { #[view(option, map)] x: Option<HashMap<u8, u8>> }",
      "`option` and `map` on one field: a field has one shape",
      "map",
    ),
    (
      "pub struct S { #[view(map, members)] x: HashMap<u8, u8> }",
      "`map` and `members` on one field",
      "members",
    ),
    (
      "pub struct S { #[view(vec, map)] x: Vec<u8> }",
      "`vec` and `map` on one field",
      "map",
    ),
    (
      "pub struct S { #[view(members, option)] x: BTreeSet<u8> }",
      "`members` and `option` on one field",
      "option",
    ),
    (
      "pub struct S { #[view(map(len), vec)] x: HashMap<u8, u8> }",
      "`map` and `vec` on one field",
      "vec",
    ),
    (
      "pub struct S { #[view(map(push))] x: HashMap<u8, u8> }",
      "`push` is not a key of `map(...)`",
      "push",
    ),
    (
      "pub struct S { #[view(members(get))] x: BTreeSet<u8> }",
      "`get` is not a key of `members(...)`",
      "get",
    ),
    (
      "#[view(members(at))] pub struct S { x: u8 }",
      "`at` is not a key of `members(...)`",
      "at",
    ),
    (
      "#[view(map(item = score))] pub struct S { x: u8 }",
      "at type level `map(...)` takes switches only, such as `len` or `remove = false`: `item` \
       belongs on a field",
      "item",
    ),
    (
      "#[view(members(insert(vis = pub)))] pub struct S { #[view(members)] x: BTreeSet<u8> }",
      "at type level `members(...)` takes switches only",
      "vis",
    ),
    (
      "#[view(get(vis = pub), map(get(vis = pub)))] pub struct S { x: u8 }",
      "at type level `map(...)` takes switches only",
      "vis",
    ),
    (
      "pub struct S { #[view(map(insert(const)))] x: HashMap<u8, u8> }",
      "the `map` methods are never const, and `insert` asks for `const`",
      "const",
    ),
    (
      "pub struct S { #[view(map(get(const)))] x: HashMap<u8, u8> }",
      "the `map` methods are never const, and `get` asks for `const`",
      "const",
    ),
    (
      "pub struct S { #[view(map(with))] x: HashMap<u8, u8> }",
      "write `item = ...` in the field's table, as `vec(item = ...)`, `map(item = ...)` or \
       `members(item = ...)`",
      "with",
    ),
    (
      "pub struct S { #[view(with, members(with))] x: BTreeSet<u8> }",
      "needs a singular name",
      "with",
    ),
    (
      "pub struct S { #[view(map(len, len))] x: HashMap<u8, u8> }",
      "`len` is given twice",
      "len",
    ),
    (
      "pub struct S { #[view(map(item = a), map(item = b))] x: HashMap<u8, u8> }",
      "`item` is given twice",
      "item",
    ),
    (
      "pub struct S { #[view(skip(insert), map(insert))] x: HashMap<u8, u8> }",
      "`skip` switches `insert` off",
      "insert",
    ),
    (
      "pub struct S { #[view(map(insert(name = put)))] x: HashMap<u8, u8> }",
      "`name` is not allowed",
      "name",
    ),
    (
      "#[view(map(len))] pub struct U;",
      "a unit struct has no fields for `map` to act on",
      "map",
    ),
    (
      "#[view(members)] pub enum E { A }",
      "`members` does not apply to this kind of item",
      "members",
    ),
  ] {
    let err = parse_err(src);
    assert!(err.to_string().contains(message), "{src}: {err}");
    assert_eq!(span_text(src, &err), token, "{src}");
  }

  // The second `with` is the row's, inside `members(...)`, not the family's before it.
  let src = "pub struct S { #[view(with, members(with))] x: BTreeSet<u8> }";
  let err = parse_err(src);
  let start = err.span().start();
  assert_eq!(
    start.column,
    src.find("members(with").unwrap() + "members(".len()
  );
}

#[test]
fn a_table_rows_name_joins_the_collision_check() {
  // `map(item = score)` gives `with_score`, which the sibling field's `with` gives too.
  let src = r#"
    pub struct S {
      #[view(map(item = score))]
      scores: HashMap<String, u32>,
      #[view(with)]
      score: u32,
    }
  "#;
  let err = parse_err(src);
  assert!(
    err
      .to_string()
      .contains("two generated methods are named `with_score`"),
    "got: {err}"
  );

  // A row's `rename` takes the place of its name, and collides as any name does.
  let src = r#"
    pub struct S {
      #[view(members(insert(rename = add)))]
      tags: BTreeSet<String>,
      #[view(get(name = add, type = u8, fn = core::convert::identity))]
      other: u8,
    }
  "#;
  let err = parse_err(src);
  assert!(
    err
      .to_string()
      .contains("two generated methods are named `add`"),
    "got: {err}"
  );
}

#[test]
fn option_collection_tables_parse_inherit_and_skip() {
  let model = parse_struct(
    r#"
    #[view(
      skip(is_none_or),
      option_vec(map_mut, map = false),
      option_map(set_none),
      option_members(or_insert_default),
    )]
    pub struct S {
      #[view(vec(item = tag), option_vec(map_each, or_empty(rename = tags_slice)))]
      #[view(option_vec(set_none))]
      tags: Option<Vec<String>>,
      #[view(map(item = score), option_map(map_each))]
      scores: Option<BTreeMap<String, u32>>,
      #[view(members(item = flag), option_members)]
      flags: Option<BTreeSet<String>>,
      #[view(option, option_vec(map_mut = false))]
      notes: Option<Vec<String>>,
      #[view(option_map)]
      standalone: Option<HashMap<String, u32>>,
    }
    "#,
  );

  assert_eq!(
    model.fields()[0].option_collection(),
    Some(OptionCollection::Vec)
  );
  assert_eq!(
    model.fields()[1].option_collection(),
    Some(OptionCollection::Map)
  );
  assert_eq!(
    model.fields()[2].option_collection(),
    Some(OptionCollection::Members)
  );
  assert_eq!(
    model.fields()[3].option_collection(),
    Some(OptionCollection::Vec)
  );
  assert_eq!(
    model.fields()[4].option_collection(),
    Some(OptionCollection::Map)
  );

  let merged0 = model.merge_field(0).unwrap();
  let ov = merged0.families().option_vec();
  assert_eq!(ov.row(OptionVecRow::Map).enabled(), Some(false));
  assert_eq!(ov.row(OptionVecRow::IsNoneOr).enabled(), Some(false));
  assert_eq!(ov.row(OptionVecRow::MapMut).enabled(), Some(true));
  assert_eq!(ov.row(OptionVecRow::MapEach).enabled(), Some(true));
  assert_eq!(ov.row(OptionVecRow::SetNone).enabled(), Some(true));
  assert_eq!(ov.row(OptionVecRow::OrEmpty).enabled(), Some(true));
  assert_eq!(
    ov.row(OptionVecRow::OrEmpty)
      .common()
      .rename()
      .map(ToString::to_string)
      .as_deref(),
    Some("tags_slice")
  );
  assert_eq!(ov.row(OptionVecRow::Replace).enabled(), Some(false));

  let merged1 = model.merge_field(1).unwrap();
  let om = merged1.families().option_map();
  assert_eq!(om.row(OptionMapRow::SetNone).enabled(), Some(true));
  assert_eq!(om.row(OptionMapRow::MapEach).enabled(), Some(true));
  assert_eq!(om.row(OptionMapRow::IsNoneOr).enabled(), Some(false));
  assert_eq!(om.row(OptionMapRow::Map).enabled(), Some(true));
  assert_eq!(om.row(OptionMapRow::Replace).enabled(), Some(false));

  let merged2 = model.merge_field(2).unwrap();
  let os = merged2.families().option_members();
  assert_eq!(os.row(OptionSetRow::OrInsertDefault).enabled(), Some(true));
  assert_eq!(os.row(OptionSetRow::Map).enabled(), Some(true));
  assert_eq!(os.row(OptionSetRow::Replace).enabled(), Some(false));

  let merged3 = model.merge_field(3).unwrap();
  assert_eq!(
    merged3
      .families()
      .option_vec()
      .row(OptionVecRow::MapMut)
      .enabled(),
    Some(false)
  );
  assert_eq!(
    merged3
      .families()
      .option_vec()
      .row(OptionVecRow::Map)
      .enabled(),
    Some(false)
  );

  let merged4 = model.merge_field(4).unwrap();
  assert_eq!(
    merged4
      .families()
      .option_map()
      .row(OptionMapRow::SetNone)
      .enabled(),
    Some(true)
  );
}

#[test]
fn option_collection_refusals_with_spans() {
  for (src, message, token) in [
    (
      "pub struct S { #[view(map, option_vec)] x: Option<Vec<u8>> }",
      "`map` and `option_vec` on one field",
      "option_vec",
    ),
    (
      "pub struct S { #[view(option_vec, map)] x: Option<Vec<u8>> }",
      "`option_vec` and `map` on one field",
      "map",
    ),
    (
      "pub struct S { #[view(vec, option_map)] x: Option<Vec<u8>> }",
      "`vec` and `option_map` on one field",
      "option_map",
    ),
    (
      "pub struct S { #[view(option_map, vec)] x: Option<Vec<u8>> }",
      "`option_map` and `vec` on one field",
      "vec",
    ),
    (
      "pub struct S { #[view(members, option_vec)] x: Option<Vec<u8>> }",
      "`members` and `option_vec` on one field",
      "option_vec",
    ),
    (
      "pub struct S { #[view(option_vec, option_map)] x: Option<Vec<u8>> }",
      "`option_vec` and `option_map` on one field",
      "option_map",
    ),
    (
      "pub struct S { #[view(option_map(or_empty))] x: Option<BTreeMap<u8, u8>> }",
      "`or_empty` is not a key of `option_map(...)`",
      "or_empty",
    ),
    (
      "pub struct S { #[view(option_members(map_each))] x: Option<BTreeSet<u8>> }",
      "`map_each` is not a key of `option_members(...)`",
      "map_each",
    ),
    (
      "pub struct S { #[view(option_vec(item = tag))] x: Option<Vec<u8>> }",
      "`item` is not a key of `option_vec(...)`",
      "item",
    ),
    (
      "pub struct S { #[view(option_vec(take = false))] x: Option<Vec<u8>> }",
      "`take` is not a key of `option_vec(...)`",
      "take",
    ),
    (
      "#[view(option_vec(map(vis = pub)))] pub struct S { #[view(option_vec)] x: Option<Vec<u8>> }",
      "at type level `option_vec(...)` takes switches only",
      "vis",
    ),
    (
      "pub struct S { #[view(option_vec(map(const)))] x: Option<Vec<u8>> }",
      "the `option_vec` methods are never const, and `map` asks for `const`",
      "const",
    ),
    (
      "pub struct S { #[view(option_vec(map, map))] x: Option<Vec<u8>> }",
      "`map` is given twice",
      "map",
    ),
    (
      "pub struct S { #[view(skip(map), option_vec(map))] x: Option<Vec<u8>> }",
      "`skip` switches `map` off",
      "map",
    ),
    (
      "pub struct S { #[view(option_vec(map(name = f)))] x: Option<Vec<u8>> }",
      "`name` is not allowed",
      "name",
    ),
    (
      "#[view(option_vec(map = false))] pub struct U;",
      "a unit struct has no fields for `option_vec` to act on",
      "option_vec",
    ),
    (
      "#[view(option_map)] pub enum E { A }",
      "`option_map` does not apply to this kind of item",
      "option_map",
    ),
  ] {
    let err = parse_err(src);
    assert!(err.to_string().contains(message), "{src}: {err}");
    assert_eq!(span_text(src, &err), token, "{src}");
  }

  // Type-level `skip(map)` alongside `option_vec(map)` points at the `map` inside `option_vec`.
  let src =
    "#[view(skip(map), option_vec(map))] pub struct S { #[view(option_vec)] x: Option<Vec<u8>> }";
  let err = parse_err(src);
  assert!(
    err.to_string().contains("`skip` switches `map` off"),
    "{err}"
  );
  assert_eq!(span_text(src, &err), "map");
}

#[test]
fn option_collection_row_name_joins_the_collision_check() {
  let src = r#"
    pub struct S {
      #[view(option_vec(or_empty(rename = items)))]
      tags: Option<Vec<String>>,
      items: u8,
    }
  "#;
  let err = parse_err(src);
  assert!(
    err
      .to_string()
      .contains("two generated methods are named `items`"),
    "got: {err}"
  );
}

#[test]
fn replace_family_and_table_switches_parse_merge_and_refuse_conflicts() {
  let model = parse_struct(
    r#"
    #[view(vec(take = false, replace), map(take = false, replace), members(take = false, replace))]
    pub struct S {
      #[view(replace(const))]
      plain: u8,
      #[view(vec)]
      items: Vec<u8>,
      #[view(map)]
      scores: BTreeMap<u8, u8>,
      #[view(members)]
      flags: BTreeSet<u8>,
      #[view(vec(replace = false))]
      no_replace: Vec<u8>,
      #[view(replace, option_vec(replace))]
      tags: Option<Vec<u8>>,
    }
    "#,
  );

  let m0 = model.merge_field(0).unwrap();
  assert_eq!(m0.families().replaces().len(), 1);
  assert_eq!(m0.families().replaces()[0].common().constness(), Some(true));

  let m1 = model.merge_field(1).unwrap();
  assert!(m1.families().takes().is_empty());
  assert_eq!(m1.families().replaces().len(), 1);

  let m2 = model.merge_field(2).unwrap();
  assert!(m2.families().takes().is_empty());
  assert_eq!(m2.families().replaces().len(), 1);

  let m3 = model.merge_field(3).unwrap();
  assert!(m3.families().takes().is_empty());
  assert_eq!(m3.families().replaces().len(), 1);

  let m4 = model.merge_field(4).unwrap();
  assert!(m4.families().replaces().is_empty());

  let m5 = model.merge_field(5).unwrap();
  assert_eq!(m5.families().replaces().len(), 1);
  assert_eq!(
    m5.families()
      .option_vec()
      .row(OptionVecRow::Replace)
      .enabled(),
    Some(true)
  );

  // Field-level table `replace(rename = ...)` and `replace = false` parse and conflict properly.
  let model = parse_struct(
    r#"
    pub struct T {
      #[view(vec(take = false, replace(rename = swap_items, const)))]
      items: Vec<u8>,
      #[view(map(take = false, replace(rename = swap_scores)))]
      scores: BTreeMap<u8, u8>,
      #[view(members(take = false, replace(rename = swap_flags)))]
      flags: BTreeSet<u8>,
    }
    "#,
  );
  assert_eq!(
    model.merge_field(0).unwrap().families().replaces()[0]
      .common()
      .rename()
      .map(ToString::to_string)
      .as_deref(),
    Some("swap_items")
  );
  assert_eq!(
    model.merge_field(1).unwrap().families().replaces()[0]
      .common()
      .rename()
      .map(ToString::to_string)
      .as_deref(),
    Some("swap_scores")
  );
  assert_eq!(
    model.merge_field(2).unwrap().families().replaces()[0]
      .common()
      .rename()
      .map(ToString::to_string)
      .as_deref(),
    Some("swap_flags")
  );

  for (src, message, token) in [
    (
      "#[view(skip(replace), vec(replace))] pub struct S { #[view(vec)] x: Vec<u8> }",
      "`skip` switches `replace` off",
      "replace",
    ),
    (
      "#[view(skip(replace), map(replace))] pub struct S { #[view(map)] x: BTreeMap<u8, u8> }",
      "`skip` switches `replace` off",
      "replace",
    ),
    (
      "#[view(skip(replace), members(replace))] pub struct S { #[view(members)] x: BTreeSet<u8> }",
      "`skip` switches `replace` off",
      "replace",
    ),
    (
      "pub struct S { #[view(skip(replace), replace)] x: u8 }",
      "`skip` switches `replace` off",
      "replace",
    ),
    (
      "#[view(vec(replace(vis = pub)))] pub struct S { #[view(vec)] x: Vec<u8> }",
      "at type level `vec(...)` takes switches only",
      "vis",
    ),
    (
      "#[view(map(replace(vis = pub)))] pub struct S { #[view(map)] x: BTreeMap<u8, u8> }",
      "at type level `map(...)` takes switches only",
      "vis",
    ),
    (
      "#[view(members(replace(vis = pub)))] pub struct S { #[view(members)] x: BTreeSet<u8> }",
      "at type level `members(...)` takes switches only",
      "vis",
    ),
  ] {
    let err = parse_err(src);
    assert!(err.to_string().contains(message), "{src}: {err}");
    assert_eq!(span_text(src, &err), token, "{src}");
  }
}

#[test]
fn skip_replace_suppresses_optional_collection_replace_rows_and_keeps_table_switches_independent() {
  // Type-level `option_vec(replace)`, `option_map(replace)`, `option_members(replace)` and
  // `replace` are all suppressed on fields with `skip(replace)`.
  let model = parse_struct(
    r#"
    #[view(replace, option_vec(replace), option_map(replace), option_members(replace))]
    pub struct Filter {
      #[view(option_vec, skip(replace))]
      tags: Option<Vec<u8>>,
      #[view(option_map, skip(replace))]
      scores: Option<std::collections::BTreeMap<u8, u8>>,
      #[view(option_members, skip(replace))]
      flags: Option<std::collections::BTreeSet<u8>>,
      #[view(option_vec(replace = false))]
      only_family_replace: Option<Vec<u8>>,
      #[view(vec(replace = false), option_vec)]
      only_option_replace: Option<Vec<u8>>,
    }
    "#,
  );

  let emitted = model.emit_impls().unwrap().to_string();
  for absent in [
    "fn tags_replace",
    "fn replace_tags",
    "fn scores_replace",
    "fn replace_scores",
    "fn flags_replace",
    "fn replace_flags",
    "fn only_family_replace_replace",
    "fn replace_only_option_replace",
  ] {
    assert!(
      !emitted.contains(absent),
      "unexpected `{absent}`:\n{emitted}"
    );
  }
  for present in [
    "fn replace_only_family_replace",
    "fn only_option_replace_replace",
  ] {
    assert!(emitted.contains(present), "missing `{present}`:\n{emitted}");
  }

  for (src, token) in [
    (
      "#[view(option_vec(replace), skip(replace))] pub struct S { #[view(option_vec)] tags: Option<Vec<u8>> }",
      "replace",
    ),
    (
      "#[view(option_map(replace), skip(replace))] pub struct S { #[view(option_map)] scores: Option<std::collections::BTreeMap<u8, u8>> }",
      "replace",
    ),
    (
      "#[view(option_members(replace), skip(replace))] pub struct S { #[view(option_members)] flags: Option<std::collections::BTreeSet<u8>> }",
      "replace",
    ),
    (
      "pub struct S { #[view(option_vec(replace), skip(replace))] tags: Option<Vec<u8>> }",
      "replace",
    ),
    (
      "pub struct S { #[view(option_map(replace), skip(replace))] scores: Option<std::collections::BTreeMap<u8, u8>> }",
      "replace",
    ),
    (
      "pub struct S { #[view(option_members(replace), skip(replace))] flags: Option<std::collections::BTreeSet<u8>> }",
      "replace",
    ),
  ] {
    let err = parse_err(src);
    assert!(
      err.to_string().contains("`skip` switches `replace` off"),
      "{src}: {err}"
    );
    assert_eq!(span_text(src, &err), token, "{src}");
  }
}
