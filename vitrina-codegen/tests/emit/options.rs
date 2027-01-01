//! Options-pattern emission (`default_<field>()`, `DEFAULT_<FIELD>` and the accessor that names
//! them) and `debug` output.

use quote::ToTokens;
use syn::{ExprPath, parse_quote};
use vitrina_codegen::{
  CommonOptions, CtorModel, CtorRole, DebugOut, DefaultConstSpec, DefaultFnSpec, DefaultMode,
  DefaultModel, DefaultSource, Families, FieldDefault, FieldIdent, FieldModel, GetterSpec, Init,
  Rule, StructModel, StructShape, ViewSpec,
};

use super::common::{attr, constant, golden, ident, model, named, pub_vis, with_families};

fn path(text: &str) -> ExprPath {
  syn::parse_str(text).unwrap()
}

#[test]
fn attributed_default_and_initializer_keep_statement_context() {
  let value: syn::Expr = parse_quote!(
    #[allow(deprecated)]
    {
      legacy()
    }
  );
  let grouped = syn::parse2(proc_macro2::TokenStream::from(
    proc_macro2::TokenTree::Group(proc_macro2::Group::new(
      proc_macro2::Delimiter::None,
      value.to_token_stream(),
    )),
  ))
  .unwrap();
  let fallback = |expr| {
    FieldDefault::new(DefaultSource::Value(expr)).with_func(
      DefaultFnSpec::new()
        .with_common(CommonOptions::new().with_attrs(vec![attr(quote::quote!(#[cfg(any())]))])),
    )
  };
  let source_model = model(vec![
    named("value", "u8").with_default(fallback(value.clone())),
    named("sibling", "u8").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(11)))),
    named("grouped", "u8").with_default(fallback(grouped)),
    named("constant", "u8").with_default(
      FieldDefault::new(DefaultSource::Value(value.clone())).with_constant(DefaultConstSpec::new()),
    ),
    named("init", "u8").with_ctor_role(CtorRole::new().with_init(Init::Value(value.clone()))),
  ])
  .with_defaults(Families::new().with_skip_all(true))
  .with_ctor(CtorModel::new(ident("new")))
  .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  for tokens in [
    source_model.emit_item().unwrap(),
    source_model.emit_impls().unwrap(),
  ] {
    let text: String = tokens.to_string().split_whitespace().collect();
    let arm = "()=>{#[allow(deprecated)]{legacy()}}";
    assert!(text.matches(arm).count() >= 4, "{text}");
    assert!(!text.contains("()=>#[allow(deprecated)]"), "{text}");
    assert!(
      text.contains("constDEFAULT_CONSTANT:u8=const{#[allow(deprecated)]{legacy()}}"),
      "{text}"
    );
    let file: syn::File = syn::parse2(tokens).unwrap();
    let ctor = file
      .items
      .iter()
      .find_map(|item| match item {
        syn::Item::Impl(item) => item.items.iter().find_map(|entry| match entry {
          syn::ImplItem::Fn(method) if method.sig.ident == "__vitrina_ctor_0" => Some(method),
          _ => None,
        }),
        _ => None,
      })
      .expect("constructor helper");
    let ctor_body: String = ctor
      .block
      .to_token_stream()
      .to_string()
      .split_whitespace()
      .collect();
    assert!(
      ctor_body.contains("Self::__vitrina_ctor_0_build("),
      "{ctor_body}"
    );
    assert!(
      ctor_body.contains("#[allow(deprecated)]{legacy()}"),
      "{ctor_body}"
    );
    let sibling = file
      .items
      .iter()
      .find_map(|item| match item {
        syn::Item::Impl(item) => item.items.iter().find_map(|entry| match entry {
          syn::ImplItem::Fn(method) if method.sig.ident == "__vitrina_default_1" => Some(method),
          _ => None,
        }),
        _ => None,
      })
      .expect("sibling default helper");
    assert!(
      !sibling
        .block
        .to_token_stream()
        .to_string()
        .contains("deprecated")
    );
  }

  let field = named("field", "u8")
    .with_cfgs(vec![attr(quote::quote!(#[cfg(test)]))])
    .with_attrs(vec![attr(quote::quote!(#[deprecated]))])
    .with_ctor_role(CtorRole::new().with_init(Init::Value(value)));
  let model = model(vec![field])
    .with_defaults(Families::new().with_skip_all(true))
    .with_ctor(CtorModel::new(ident("new")));
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let text: String = tokens.to_string().split_whitespace().collect();
    assert!(text.contains("__vitrina_ctor_0_build("), "{text}");
    assert!(
      text.contains("#[cfg(test)]#[allow(deprecated)]{legacy()}"),
      "{text}"
    );
    assert!(
      !text.contains("#[cfg(test)](#[allow(deprecated)]"),
      "{text}"
    );
  }
}

#[test]
fn sibling_default_helper_keeps_shared_bounds_and_its_own_lint_scope() {
  let value = named("value", "Option<T>").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(None))).with_func(
      DefaultFnSpec::new().with_common(
        CommonOptions::new()
          .with_bounds(vec![parse_quote!(T: Legacy)])
          .with_attrs(vec![
            attr(quote::quote!(#[allow(deprecated)])),
            attr(quote::quote!(#[allow(overflowing_literals)])),
          ]),
      ),
    ),
  );
  let other =
    named("other", "u8").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(7))));
  let model = model(vec![value, other])
    .with_generics(parse_quote!(<T>))
    .with_item_attrs(vec![attr(quote::quote!(#[allow(deprecated)]))])
    .with_defaults(Families::new().with_skip_all(true))
    .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));

  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let file: syn::File = syn::parse2(tokens).unwrap();
    let (item, helper) = file
      .items
      .iter()
      .find_map(|item| match item {
        syn::Item::Impl(item) => item.items.iter().find_map(|entry| match entry {
          syn::ImplItem::Fn(method) if method.sig.ident == "__vitrina_default_1" => {
            Some((item, method))
          }
          _ => None,
        }),
        _ => None,
      })
      .expect("sibling default helper");
    let impl_attrs = item
      .attrs
      .iter()
      .map(|attr| attr.to_token_stream().to_string())
      .collect::<String>();
    let helper_attrs = helper
      .attrs
      .iter()
      .map(|attr| attr.to_token_stream().to_string())
      .collect::<String>();
    let bounds = helper
      .sig
      .generics
      .where_clause
      .to_token_stream()
      .to_string();
    assert!(impl_attrs.contains("deprecated"), "{impl_attrs}");
    assert!(!impl_attrs.contains("overflowing_literals"), "{impl_attrs}");
    assert!(
      !helper_attrs.contains("overflowing_literals"),
      "{helper_attrs}"
    );
    assert!(bounds.contains("T : Legacy"), "{bounds}");
    assert!(helper.block.to_token_stream().to_string().contains('7'));
  }
}

#[test]
fn default_fn_and_const_generated() {
  // `DEFAULT_<FIELD>` takes the type's visibility, `default_<field>()` is private by default
  // (overridable via `vis`), and `new`/`Default` reference the generated constant or function as
  // one source of truth.
  let size = named("size", "usize").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(8)))
      .with_constant(DefaultConstSpec::new())
      .with_func(DefaultFnSpec::new()),
  );
  let retries = named("retries", "u32").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(3))).with_func(
      DefaultFnSpec::new().with_common(
        constant()
          .with_name(ident("initial_retries"))
          .with_vis(pub_vis()),
      ),
    ),
  );
  let items = named("items", "Vec<u8>").with_default(
    FieldDefault::new(DefaultSource::Path(path("Vec::new"))).with_func(DefaultFnSpec::new()),
  );
  let flag = named("flag", "bool").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(true))).with_constant(
      DefaultConstSpec::new().with_common(CommonOptions::new().with_name(ident("DEFAULT_ENABLED"))),
    ),
  );

  let s = model(vec![size, retries, items, flag])
    .with_defaults(Families::new().with_skip_all(true))
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new());

  let text = golden("default_fn_and_const_generated", &s);
  for part in [
    "pub const DEFAULT_SIZE: usize = 8;",
    "fn default_size() -> usize {\n        Self::DEFAULT_SIZE\n    }",
    "pub const fn initial_retries() -> u32 {\n        3\n    }",
    "fn default_items() -> Vec<u8> {\n        Vec::new()\n    }",
    "pub const DEFAULT_ENABLED: bool = true;",
    "size: Self::default_size(),",
    "retries: Self::initial_retries(),",
    "items: Self::default_items(),",
    "flag: Self::DEFAULT_ENABLED,",
    "Self::new()",
  ] {
    assert!(text.contains(part), "{part}");
  }
}

#[test]
fn the_default_sources_are_named() {
  // A generator points `#[serde(default = "…")]` or `#[arg(default_value_t = …)]` at the sources
  // vitrina generates, as vitrina names them: a custom `name`, a `rename`, a newtype's `inner`.
  let both = named("size", "usize").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(8)))
      .with_constant(DefaultConstSpec::new())
      .with_func(DefaultFnSpec::new()),
  );
  let custom = named("retries", "u32").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(3))).with_func(
      DefaultFnSpec::new().with_common(CommonOptions::new().with_name(ident("initial_retries"))),
    ),
  );
  let renamed = named("ty", "u8")
    .with_rename(ident("kind"))
    .with_default(FieldDefault::new(DefaultSource::Default).with_constant(DefaultConstSpec::new()));
  let plain =
    named("flag", "bool").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(true))));
  let s = model(vec![both, custom, renamed, plain, named("other", "u8")]);

  let text = |tokens: Option<&proc_macro2::TokenStream>| tokens.map(ToString::to_string);
  let size = s.default_sources(0).unwrap();
  assert_eq!(
    text(size.function()).as_deref(),
    Some("Self :: default_size")
  );
  assert_eq!(
    text(size.constant()).as_deref(),
    Some("Self :: DEFAULT_SIZE")
  );
  let retries = s.default_sources(1).unwrap();
  assert_eq!(
    text(retries.function()).as_deref(),
    Some("Self :: initial_retries")
  );
  assert!(retries.constant().is_none());
  let kind = s.default_sources(2).unwrap();
  assert_eq!(
    text(kind.constant()).as_deref(),
    Some("Self :: DEFAULT_KIND")
  );
  assert!(s.default_sources(3).is_none());
  assert!(s.default_sources(4).is_none());
  assert!(s.default_sources(5).is_none());

  let inner = FieldModel::new(FieldIdent::Index(0), syn::parse_str("u8").unwrap())
    .with_default(FieldDefault::new(DefaultSource::Default).with_func(DefaultFnSpec::new()));
  let newtype = StructModel::new(ident("N"), StructShape::Tuple).with_fields(vec![inner]);
  assert_eq!(
    text(newtype.default_sources(0).unwrap().function()).as_deref(),
    Some("Self :: default_inner")
  );
}

#[test]
fn default_sources_accept_an_explicit_host() {
  let both = named("size", "usize").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(8)))
      .with_func(DefaultFnSpec::new())
      .with_constant(DefaultConstSpec::new()),
  );
  let custom = named("retries", "u32").with_default(
    FieldDefault::new(DefaultSource::Default)
      .with_func(DefaultFnSpec::new().with_common(CommonOptions::new().with_name(ident("initial"))))
      .with_constant(
        DefaultConstSpec::new().with_common(CommonOptions::new().with_name(ident("RETRY_LIMIT"))),
      ),
  );
  let renamed = named("ty", "u8")
    .with_rename(ident("kind"))
    .with_default(FieldDefault::new(DefaultSource::Default).with_func(DefaultFnSpec::new()));
  let plain = named("flag", "bool").with_default(FieldDefault::new(DefaultSource::Default));
  let model = model(vec![both, custom, renamed, plain, named("other", "u8")]);
  for (host, expected_prefix) in [
    (path("crate::Options"), "crate :: Options"),
    (path("Options::<u8>"), "Options :: < u8 >"),
  ] {
    for (index, function, constant) in [
      (0, Some("default_size"), Some("DEFAULT_SIZE")),
      (1, Some("initial"), Some("RETRY_LIMIT")),
      (2, Some("default_kind"), None),
    ] {
      let sources = model.default_sources_for(index, &host).unwrap();
      for (tokens, name) in [
        (sources.function(), function),
        (sources.constant(), constant),
      ] {
        match (tokens, name) {
          (Some(tokens), Some(name)) => {
            assert_eq!(tokens.to_string(), format!("{expected_prefix} :: {name}"));
            syn::parse2::<ExprPath>(tokens.clone()).unwrap();
          }
          (None, None) => {}
          other => panic!("unexpected default source: {other:?}"),
        }
      }
    }
    assert!(model.default_sources_for(3, &host).is_none());
    assert!(model.default_sources_for(4, &host).is_none());
    assert!(model.default_sources_for(5, &host).is_none());
  }

  let tuple_field = FieldModel::new(FieldIdent::Index(0), parse_quote!(u8))
    .with_default(FieldDefault::new(DefaultSource::Default).with_func(DefaultFnSpec::new()));
  let tuple = StructModel::new(ident("Tuple"), StructShape::Tuple).with_fields(vec![
    tuple_field,
    FieldModel::new(FieldIdent::Index(1), parse_quote!(u8)),
  ]);
  assert!(tuple.default_sources_for(0, &path("Tuple")).is_none());
}

#[test]
fn default_helper_name_collision_is_refused() {
  let a = named("a", "u8").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(1)))
      .with_func(DefaultFnSpec::new().with_common(CommonOptions::new().with_name(ident("a")))),
  );
  let err = model(vec![a]).emit_impls().unwrap_err();
  assert!(matches!(err.rule(), Rule::NameCollision(c) if c.name() == "a"));
}

#[test]
fn debug_output_writes_formatted_expansion_to_path() {
  let out_path = std::env::temp_dir().join(format!(
    "vitrina-debug-test-{}-{}.rs",
    std::process::id(),
    cfg!(feature = "debug")
  ));
  let s = model(vec![named("port", "u16")]).with_debug(DebugOut::Path(out_path.clone()));
  let tokens = s.emit_item().unwrap();
  let written = std::fs::read_to_string(&out_path).expect("debug output file written");
  let _ = std::fs::remove_file(&out_path);

  #[cfg(feature = "debug")]
  assert_eq!(written, super::common::pretty(tokens));

  #[cfg(not(feature = "debug"))]
  assert_eq!(written, tokens.to_string());
}

#[test]
fn default_const_with_bound_is_refused() {
  let value = named("value", "u8").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(0))).with_constant(
      DefaultConstSpec::new().with_common(CommonOptions::new().with_bound(parse_quote!(T: Copy))),
    ),
  );
  let s = model(vec![value]).with_generics(parse_quote!(<T>));
  assert_eq!(
    s.emit_item().unwrap_err().rule(),
    &Rule::OptionNotAllowed("bound")
  );
  assert_eq!(
    s.emit_impls().unwrap_err().rule(),
    &Rule::OptionNotAllowed("bound")
  );
}

#[test]
fn default_const_on_possibly_unsized_generic() {
  // On `S<T: Seed + ?Sized>`, `const DEFAULT_TAIL: T` cannot sit in the unrestricted inherent
  // impl (E0277 on Rust 1.87): it is emitted in an inherent impl carrying `where T: Sized`, while
  // borrowing methods remain available on unsized instances such as `S<[u8]>`.
  let head = with_families(named("head", "u8"), |f| {
    f.with_getters(vec![GetterSpec::new().with_view(ViewSpec::ByCopy)])
  });
  let tail = with_families(named("tail", "T"), |f| f.with_skip_all(true)).with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(T::SEED)))
      .with_constant(DefaultConstSpec::new()),
  );
  let s = model(vec![head, tail]).with_generics(parse_quote!(<T: Seed + ?Sized>));
  let text = golden("default_const_on_possibly_unsized_generic", &s);
  assert!(text.contains(
    "#[allow(clippy::needless_maybe_sized)]\n#[allow(rustdoc::all)]\nimpl<T: Seed + ?Sized> S<T>\nwhere\n    T: ::core::marker::Sized,\n{\n    /// The default value of `tail`.\n    pub const DEFAULT_TAIL: T = T::SEED;\n}"
  ));
}

#[test]
fn default_expr_grouping_is_preserved_in_helpers_and_match_arms() {
  // Leading braced subexpressions followed by operators (`{} - Unit`, `if flag() { 1 } else { 2 } + 3`,
  // `m! {} - 1`) keep binary-expression grouping in function bodies (`default_x()`, isolated ctor
  // and `Default` helpers) and in `#[cfg]`-dispatched `match ()` fallback arms.
  let sub = named("sub", "i32").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!({} - Unit)))
      .with_func(DefaultFnSpec::new()),
  );
  let cond = named("cond", "i32").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(
      if flag() { 1 } else { 2 } + 3
    )))
    .with_func(DefaultFnSpec::new().with_common(
      CommonOptions::new().with_attrs(vec![super::common::attr(quote::quote!(#[cfg(docsrs)]))]),
    )),
  );
  let mac = named("mac", "i32").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(m! {} - 1))).with_func(
      DefaultFnSpec::new().with_common(
        CommonOptions::new().with_attrs(vec![super::common::attr(quote::quote!(#[cfg(docsrs)]))]),
      ),
    ),
  );
  let raw = named("raw", "i32").with_default(FieldDefault::new(DefaultSource::Value(
    parse_quote!({} - Unit),
  )));

  let s = model(vec![sub, cond, mac, raw])
    .with_ctor(vitrina_codegen::CtorModel::new(ident("new")))
    .with_default(
      vitrina_codegen::DefaultModel::new().with_mode(vitrina_codegen::DefaultMode::Fields),
    );
  let text = super::common::pretty(s.emit_item().unwrap());
  assert!(
    text.contains("fn default_sub() -> i32 {\n        ({}) - Unit\n    }"),
    "{text}"
  );
  assert!(
    text.contains("fn default_cond() -> i32 {\n        (if flag() {"),
    "{text}"
  );
  assert!(text.contains("() => (if flag() {"), "{text}");
  assert!(text.contains("}) + 3"), "{text}");
  assert!(
    text.contains("fn default_mac() -> i32 {\n        (m! {}) - 1\n    }"),
    "{text}"
  );
  assert!(text.contains("() => m! {} - 1,"), "{text}");
  assert!(
    text.contains("fn __vitrina_ctor_0_3() -> i32 {\n        ({}) - Unit\n    }"),
    "{text}"
  );
}
