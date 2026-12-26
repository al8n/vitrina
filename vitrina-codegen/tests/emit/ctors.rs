//! Constructors and `Default`: each test builds a model, checks its golden, and says what the text
//! must show. `tests/compiled.rs` compiles the same files and calls what they define.

use quote::{ToTokens, quote};
use syn::{ExprPath, Generics, parse_quote};
use vitrina_codegen::{
  CommonOptions, Conversion, CtorArg, CtorModel, CtorRole, DefaultConstSpec, DefaultFnSpec,
  DefaultMode, DefaultModel, DefaultSource, Families, FieldDefault, FieldIdent, FieldModel,
  FieldShape, FnConversion, GetterSpec, Init, IntoSpec, OptionShape, PinnedView, Rule, SetterSpec,
  Site, StructModel, StructShape, ViewImpl, ViewSpec, WithSpec,
};

use super::common::{attr, constant, golden, ident, model, named, pub_vis, ty};

fn path(text: &str) -> ExprPath {
  syn::parse_str(text).unwrap()
}

fn impl_methods(file: &syn::File) -> Vec<&syn::ImplItemFn> {
  fn collect<'a>(item: &'a syn::Item, methods: &mut Vec<&'a syn::ImplItemFn>) {
    match item {
      syn::Item::Impl(item) => methods.extend(item.items.iter().filter_map(|item| match item {
        syn::ImplItem::Fn(method) => Some(method),
        _ => None,
      })),
      syn::Item::Const(item) => {
        if let syn::Expr::Block(block) = item.expr.as_ref() {
          for stmt in &block.block.stmts {
            if let syn::Stmt::Item(item) = stmt {
              collect(item, methods);
            }
          }
        }
      }
      _ => {}
    }
  }
  let mut methods = Vec::new();
  for item in &file.items {
    collect(item, &mut methods);
  }
  methods
}

fn no_getters() -> Families {
  Families::new().with_skip_all(true)
}

#[test]
fn delegated_default_keeps_only_lint_relief_for_copied_constructor_bounds() {
  let common = CommonOptions::new()
    .with_bounds(vec![parse_quote!(T: Legacy)])
    .with_attrs(vec![
      attr(quote!(#[allow(deprecated)])),
      attr(quote!(#[r#cfg_attr(all(), r#warn(unused_variables))])),
      attr(quote!(#[expect(unused_mut)])),
      attr(quote!(#[deny(unused_imports)])),
      attr(quote!(#[must_use])),
    ]);
  let field = |name: &str| named(name, "T").with_default(FieldDefault::new(DefaultSource::Default));
  let build = |fields| {
    model(fields)
      .with_generics(parse_quote!(<T>))
      .with_item_attrs(vec![attr(quote!(#[allow(non_camel_case_types)]))])
      .with_defaults(no_getters())
      .with_ctor(CtorModel::new(ident("new")).with_common(common.clone()))
      .with_default(DefaultModel::new())
  };
  let direct = build(vec![field("value")]);
  let attrs = "#[automatically_derived]#[allow(non_camel_case_types)]#[allow(deprecated)]\
    #[cfg_attr(all(),allow(unused_variables))]#[allow(unused_mut)]";
  for tokens in [direct.emit_item().unwrap(), direct.emit_impls().unwrap()] {
    let text: String = super::common::pretty(tokens).split_whitespace().collect();
    assert!(text.contains(attrs), "{text}");
    assert!(
      text.contains("#[r#cfg_attr(all(),r#warn(unused_variables))]"),
      "{text}"
    );
    assert!(text.contains("#[deny(unused_imports)]"), "{text}");
    assert!(!text.contains(&format!("{attrs}#[must_use]")), "{text}");
  }

  let predicates = [
    quote!(#[cfg(all())]),
    quote!(#[cfg(any())]),
    quote!(#[cfg(not(all()))]),
    quote!(#[cfg(not(any()))]),
    quote!(#[cfg(all(all()))]),
  ];
  let fields = predicates
    .into_iter()
    .enumerate()
    .map(|(index, cfg)| field(&format!("value{index}")).with_cfgs(vec![attr(cfg)]))
    .collect();
  let chained = build(fields);
  for tokens in [chained.emit_item().unwrap(), chained.emit_impls().unwrap()] {
    let text: String = super::common::pretty(tokens).split_whitespace().collect();
    assert!(text.contains("macro_rules!__vitrina_emit"), "{text}");
    assert!(text.contains(attrs), "{text}");
  }

  let mut no_bounds = direct.clone();
  no_bounds.ctors_mut()[0].common_mut().set_bounds(Vec::new());
  let text: String = super::common::pretty(no_bounds.emit_impls().unwrap())
    .split_whitespace()
    .collect();
  assert!(
    text.contains("#[automatically_derived]#[allow(non_camel_case_types)]impl"),
    "{text}"
  );

  let fields_default = build(vec![named("value", "T").with_default(FieldDefault::new(
    DefaultSource::Value(parse_quote!(legacy())),
  ))])
  .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  let tokens = fields_default.emit_impls().unwrap();
  let text: String = super::common::pretty(tokens.clone())
    .split_whitespace()
    .collect();
  assert!(
    text.contains("#[automatically_derived]#[allow(non_camel_case_types)]impl"),
    "{text}"
  );
  let file: syn::File = syn::parse2(tokens).unwrap();
  let helper = file
    .items
    .iter()
    .find_map(|item| {
      match item {
    syn::Item::Impl(item)
      if item.items.iter().any(|entry| {
        matches!(entry, syn::ImplItem::Fn(method) if method.sig.ident == "__vitrina_default_0")
      }) => Some(item),
    _ => None,
  }
    })
    .expect("default expression helper");
  assert!(
    !helper
      .attrs
      .iter()
      .any(|attr| { attr.to_token_stream().to_string().contains("deprecated") })
  );
}

#[test]
fn distinct_default_bounds_do_not_inherit_constructor_allowances() {
  fn default_impl(tokens: proc_macro2::TokenStream) -> syn::ItemImpl {
    let file: syn::File = syn::parse2(tokens).unwrap();
    file
      .items
      .into_iter()
      .find_map(|item| match item {
        syn::Item::Impl(item)
          if item.trait_.as_ref().is_some_and(|(path, _)| {
            path
              .segments
              .last()
              .is_some_and(|part| part.ident == "Default")
          }) =>
        {
          Some(item)
        }
        _ => None,
      })
      .expect("Default impl")
  }

  let ctor = CtorModel::new(ident("new")).with_common(
    CommonOptions::new()
      .with_bounds(vec![parse_quote!(T: Source)])
      .with_attrs(vec![attr(quote!(#[allow(deprecated)]))]),
  );
  let model = model(vec![
    named("value", "Option<T>").with_default(FieldDefault::new(DefaultSource::Default)),
  ])
  .with_generics(parse_quote!(<T>))
  .with_defaults(no_getters())
  .with_ctor(ctor)
  .with_default(DefaultModel::new().with_bounds(vec![parse_quote!(T::Assoc: Legacy)]));

  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let item = default_impl(tokens);
    let bounds: String = item
      .generics
      .where_clause
      .to_token_stream()
      .to_string()
      .split_whitespace()
      .collect();
    assert!(bounds.contains("T:Source"), "{bounds}");
    assert!(bounds.contains("T::Assoc:Legacy"), "{bounds}");
    assert!(!item.attrs.iter().any(|attr| attr.path().is_ident("allow")));
  }

  let parent_allow = model
    .clone()
    .with_item_attrs(vec![attr(quote!(#[allow(deprecated)]))]);
  let duplicate =
    model.with_default(DefaultModel::new().with_bounds(vec![parse_quote!(T: Source)]));
  for model in [parent_allow, duplicate] {
    for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
      let item = default_impl(tokens);
      assert_eq!(
        item
          .attrs
          .iter()
          .filter(|attr| attr.path().is_ident("allow"))
          .count(),
        1
      );
    }
  }
}

#[test]
fn default_bound_identity_normalizes_only_visible_raw_identifiers() {
  fn check(
    source: syn::WherePredicate,
    target: syn::WherePredicate,
    expected: bool,
    from_fn: bool,
    gated: bool,
  ) {
    let common = CommonOptions::new()
      .with_bounds(vec![source.clone()])
      .with_attrs(if gated {
        vec![
          attr(quote!(#[allow(deprecated)])),
          attr(quote!(#[cfg(all())])),
        ]
      } else {
        vec![attr(quote!(#[allow(deprecated)]))]
      });
    let mut default = FieldDefault::new(DefaultSource::Value(parse_quote!(None)));
    if from_fn {
      default.set_func(DefaultFnSpec::new().with_common(common.clone()));
    }
    let mut item = model(vec![
      named("value", "Option<&'scope T>").with_default(default),
    ])
    .with_generics(parse_quote!(<'scope, T>))
    .with_defaults(no_getters());
    let default = DefaultModel::new().with_bounds(vec![target.clone()]);
    if from_fn {
      item.set_default(default.with_mode(DefaultMode::Fields));
    } else {
      item.push_ctor(CtorModel::new(ident("new")).with_common(common));
      item.set_default(default);
    }
    for tokens in [item.emit_item().unwrap(), item.emit_impls().unwrap()] {
      let file: syn::File = syn::parse2(tokens).unwrap();
      let mut found = 0;
      for item in file.items {
        let syn::Item::Impl(item) = item else {
          continue;
        };
        let Some((path, _)) = item.trait_.as_ref() else {
          continue;
        };
        if path
          .segments
          .last()
          .is_none_or(|part| part.ident != "Default")
        {
          continue;
        }
        let attrs: String = item
          .attrs
          .iter()
          .map(|attr| attr.to_token_stream().to_string())
          .collect::<String>()
          .split_whitespace()
          .collect();
        let has_allow = attrs.contains("allow(deprecated)");
        assert_eq!(
          has_allow, expected,
          "source: {source:?}; target: {target:?}"
        );
        if !gated {
          let where_clause = item.generics.where_clause.to_token_stream().to_string();
          assert!(
            where_clause.contains(&source.to_token_stream().to_string()),
            "{where_clause}"
          );
          assert!(
            where_clause.contains(&target.to_token_stream().to_string()),
            "{where_clause}"
          );
        }
        found += 1;
      }
      assert!(found > 0);
    }
  }

  let cases = [
    ("T: Legacy", "T: r#Legacy", true),
    ("r#T: r#Legacy", "T: Legacy", true),
    ("T: Legacy + 'r#scope", "r#T: r#Legacy + 'scope", true),
    (
      "<r#T as r#api::r#Project<'r#scope>>::r#Assoc: r#Legacy",
      "<T as api::Project<'scope>>::Assoc: Legacy",
      true,
    ),
    ("T: Legacy", "T: Other", false),
    ("T: Trait<{ m!(T) }>", "T: Trait<{ m!(r#T) }>", false),
    (
      "T: Trait<{ r#gen!(T) }>",
      "T: Trait<{ r#gen!(r#T) }>",
      false,
    ),
    (
      "T: Trait<{ m!(T::Assoc) }>",
      "T: Trait<{ m!(T : : Assoc) }>",
      false,
    ),
    ("T: Trait<{ m!(T) }>", "T: Trait<{ m!{T} }>", false),
    (
      r#"T: Trait<{ "T".len() }>"#,
      r#"T: Trait<{ "r#T".len() }>"#,
      false,
    ),
    (
      "T: Trait<{ true as usize }>",
      "T: Trait<{ r#true as usize }>",
      false,
    ),
    (
      "T: Trait<{ if !(r#T) { 1 } else { 0 } }>",
      "T: Trait<{ if !(T) { 1 } else { 0 } }>",
      true,
    ),
    (
      "T: Trait<{ 'label: loop { break 'label !(r#T); } }>",
      "T: Trait<{ 'label: loop { break 'label !(T); } }>",
      true,
    ),
  ];
  for (source, target, expected) in cases {
    let source: syn::WherePredicate = syn::parse_str(source).unwrap();
    let target: syn::WherePredicate = syn::parse_str(target).unwrap();
    check(source.clone(), target.clone(), expected, false, false);
    check(source, target, expected, true, false);
  }
  check(
    parse_quote!(T: Legacy),
    parse_quote!(r#T: r#Legacy),
    false,
    true,
    true,
  );

  let group = proc_macro2::Group::new(proc_macro2::Delimiter::None, quote!(T));
  let grouped: syn::WherePredicate = syn::parse2(quote!(#group: Legacy)).unwrap();
  check(grouped, parse_quote!(T: Legacy), false, false, false);
}

#[test]
fn field_default_bound_allowance_stays_with_its_selected_source() {
  fn method_attrs(item: &syn::ItemImpl, name: &str) -> Vec<String> {
    item
      .items
      .iter()
      .filter_map(|entry| match entry {
        syn::ImplItem::Fn(method) if method.sig.ident == name => Some(
          method
            .attrs
            .iter()
            .map(|attr| attr.to_token_stream().to_string())
            .collect::<String>()
            .split_whitespace()
            .collect(),
        ),
        _ => None,
      })
      .collect()
  }

  let value = named("value", "Option<T>").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(None))).with_func(
      DefaultFnSpec::new().with_common(
        CommonOptions::new()
          .with_bounds(vec![parse_quote!(T: Legacy)])
          .with_attrs(vec![
            attr(quote!(#[cfg(all())])),
            attr(quote!(#[r#cfg_attr(all(), allow(deprecated))])),
            attr(quote!(#[r#cfg_attr(any(), r#warn(unused_mut))])),
          ]),
      ),
    ),
  );
  let unrelated =
    named("other", "u8").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(old()))));
  let model = model(vec![value, unrelated])
    .with_generics(parse_quote!(<T>))
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  let relief = "#[cfg_attr(all(all(),all()),allow(deprecated))]";
  let warning_relief = "#[cfg_attr(all(all(),any()),allow(unused_mut))]";
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let file: syn::File = syn::parse2(tokens).unwrap();
    let mut own = [0, 0];
    let mut other = [0, 0];
    let mut defaults = 0;
    for item in file.items {
      let syn::Item::Impl(item) = item else {
        continue;
      };
      if item
        .trait_
        .as_ref()
        .is_some_and(|(path, _)| path.segments.last().is_some_and(|p| p.ident == "Default"))
      {
        let attrs: String = item
          .attrs
          .iter()
          .map(|attr| attr.to_token_stream().to_string())
          .collect::<String>()
          .split_whitespace()
          .collect();
        assert!(
          attrs.contains(relief) && attrs.contains(warning_relief),
          "{attrs}"
        );
        defaults += 1;
      }
      for (index, name) in ["__vitrina_default_0", "__vitrina_ctor_0_0"]
        .into_iter()
        .enumerate()
      {
        for attrs in method_attrs(&item, name) {
          assert!(
            attrs.contains(relief) && attrs.contains(warning_relief),
            "{name}: {attrs}"
          );
          own[index] += 1;
        }
      }
      for (index, name) in ["__vitrina_default_1", "__vitrina_ctor_0_1"]
        .into_iter()
        .enumerate()
      {
        for attrs in method_attrs(&item, name) {
          assert!(!attrs.contains("allow(deprecated)"), "{name}: {attrs}");
          other[index] += 1;
        }
      }
    }
    assert!(
      own.iter().all(|count| *count > 0) && other.iter().all(|count| *count > 0) && defaults > 0
    );
  }

  // A matching function bound under cfg does not cover an unconditional `default(bound = ...)`.
  for extra in [parse_quote!(T: Legacy), parse_quote!(T: Other)] {
    let mixed = model.clone().with_default(
      DefaultModel::new()
        .with_mode(DefaultMode::Fields)
        .with_bounds(vec![extra]),
    );
    for tokens in [mixed.emit_item().unwrap(), mixed.emit_impls().unwrap()] {
      let file: syn::File = syn::parse2(tokens).unwrap();
      let mut defaults = 0;
      let mut helpers = 0;
      for item in file.items {
        let syn::Item::Impl(item) = item else {
          continue;
        };
        if item
          .trait_
          .as_ref()
          .is_some_and(|(path, _)| path.segments.last().is_some_and(|p| p.ident == "Default"))
        {
          let attrs: String = item
            .attrs
            .iter()
            .map(|attr| attr.to_token_stream().to_string())
            .collect::<String>()
            .split_whitespace()
            .collect();
          assert!(!attrs.contains("allow(deprecated)"), "{attrs}");
          defaults += 1;
        }
        for attrs in method_attrs(&item, "__vitrina_default_0") {
          assert!(!attrs.contains("allow(deprecated)"), "{attrs}");
          helpers += 1;
        }
      }
      assert!(defaults > 0 && helpers > 0);
    }
  }
}

#[test]
fn field_default_bound_sources_survive_dedup_and_default_bound_checks() {
  fn field(name: &str, attrs: Vec<syn::Attribute>) -> FieldModel {
    named(name, "Option<T>").with_default(
      FieldDefault::new(DefaultSource::Value(parse_quote!(old()))).with_func(
        DefaultFnSpec::new().with_common(
          CommonOptions::new()
            .with_bounds(vec![parse_quote!(T: Legacy)])
            .with_attrs(attrs),
        ),
      ),
    )
  }

  let disabled = model(vec![field(
    "value",
    vec![
      attr(quote!(#[cfg(any())])),
      attr(quote!(#[allow(deprecated)])),
    ],
  )])
  .with_generics(parse_quote!(<T>))
  .with_defaults(no_getters())
  .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  for tokens in [
    disabled.emit_item().unwrap(),
    disabled.emit_impls().unwrap(),
  ] {
    let text: String = super::common::pretty(tokens).split_whitespace().collect();
    assert!(
      text.contains("#[cfg_attr(any(),allow(deprecated))]fn__vitrina_default_0"),
      "{text}"
    );
    assert!(text.contains("#[cfg(not(any()))]()=>old()"), "{text}");
  }

  let first = field(
    "first",
    vec![
      attr(quote!(#[cfg(all())])),
      attr(quote!(#[allow(deprecated)])),
    ],
  );
  let second = field(
    "second",
    vec![
      attr(quote!(#[cfg(all())])),
      attr(quote!(#[warn(unused_mut)])),
    ],
  )
  .with_cfgs(vec![attr(quote!(#[cfg(any())]))]);
  let unconditional = field("third", Vec::new());
  let duplicate = model(vec![first, second, unconditional])
    .with_generics(parse_quote!(<T>))
    .with_defaults(no_getters())
    .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  for tokens in [
    duplicate.emit_item().unwrap(),
    duplicate.emit_impls().unwrap(),
  ] {
    let text: String = super::common::pretty(tokens).split_whitespace().collect();
    assert!(text.contains("#[automatically_derived]#[cfg_attr(all(),allow(deprecated))]#[cfg_attr(all(any(),all()),allow(unused_mut))]impl"), "{text}");
  }

  let gated_duplicate = disabled.clone().with_default(
    DefaultModel::new()
      .with_mode(DefaultMode::Fields)
      .with_bounds(vec![parse_quote!(T: Legacy)]),
  );
  let text: String = super::common::pretty(gated_duplicate.emit_impls().unwrap())
    .split_whitespace()
    .collect();
  assert!(
    !text.contains("#[automatically_derived]#[cfg_attr(any(),allow(deprecated))]"),
    "{text}"
  );
  let gated_field = model(vec![
    field("value", vec![attr(quote!(#[allow(deprecated)]))])
      .with_cfgs(vec![attr(quote!(#[cfg(any())]))]),
    named("marker", "::core::marker::PhantomData<T>")
      .with_default(FieldDefault::new(DefaultSource::Default)),
  ])
  .with_generics(parse_quote!(<T>))
  .with_defaults(no_getters())
  .with_default(
    DefaultModel::new()
      .with_mode(DefaultMode::Fields)
      .with_bounds(vec![parse_quote!(T: Legacy)]),
  );
  let text: String = super::common::pretty(gated_field.emit_impls().unwrap())
    .split_whitespace()
    .collect();
  assert!(
    !text.contains("#[automatically_derived]#[cfg_attr(any(),allow(deprecated))]"),
    "{text}"
  );
  let shared = gated_duplicate.with_item_attrs(vec![attr(quote!(#[allow(deprecated)]))]);
  let text: String = super::common::pretty(shared.emit_impls().unwrap())
    .split_whitespace()
    .collect();
  assert!(
    text.contains("#[automatically_derived]#[allow(deprecated)]"),
    "{text}"
  );

  let unconditional = model(vec![field(
    "value",
    vec![attr(quote!(#[allow(deprecated)]))],
  )])
  .with_generics(parse_quote!(<T>))
  .with_defaults(no_getters())
  .with_default(
    DefaultModel::new()
      .with_mode(DefaultMode::Fields)
      .with_bounds(vec![parse_quote!(T: Legacy)]),
  );
  let text: String = super::common::pretty(unconditional.emit_impls().unwrap())
    .split_whitespace()
    .collect();
  assert!(
    text.contains("#[automatically_derived]#[allow(deprecated)]"),
    "{text}"
  );
}

#[test]
fn field_default_bound_allowances_follow_const_selection_and_macro_chains() {
  let constant_spec = DefaultConstSpec::new()
    .with_common(CommonOptions::new().with_attrs(vec![attr(quote!(#[cfg(any())]))]));
  let function = DefaultFnSpec::new().with_common(
    CommonOptions::new()
      .with_constness(true)
      .with_bounds(vec![parse_quote!(T: Legacy)])
      .with_attrs(vec![
        attr(quote!(#[cfg(all())])),
        attr(quote!(#[allow(deprecated)])),
      ]),
  );
  let value = named("value", "Option<T>").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(None)))
      .with_constant(constant_spec)
      .with_func(function),
  );
  let model = model(vec![value])
    .with_generics(parse_quote!(<T>))
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")).with_common(constant()))
    .with_default(DefaultModel::new());
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let text: String = super::common::pretty(tokens).split_whitespace().collect();
    assert!(
      text.contains("#[cfg_attr(all(not(any()),all()),allow(deprecated))]"),
      "{text}"
    );
  }

  let gates = [
    quote!(#[cfg(all())]),
    quote!(#[cfg(any())]),
    quote!(#[cfg(not(all()))]),
    quote!(#[cfg(not(any()))]),
    quote!(#[cfg(all(all()))]),
  ];
  let fields = gates
    .into_iter()
    .enumerate()
    .map(|(index, gate)| {
      named(&format!("value{index}"), "Option<T>").with_default(
        FieldDefault::new(DefaultSource::Value(parse_quote!(None))).with_func(
          DefaultFnSpec::new().with_common(
            CommonOptions::new()
              .with_bounds(vec![parse_quote!(T: Legacy)])
              .with_attrs(vec![attr(gate), attr(quote!(#[allow(deprecated)]))]),
          ),
        ),
      )
    })
    .collect();
  let model = model
    .with_fields(fields)
    .with_ctors(Vec::new())
    .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let text: String = super::common::pretty(tokens).split_whitespace().collect();
    assert!(text.contains("macro_rules!__vitrina_emit"), "{text}");
    for gate in ["all()", "any()", "not(all())", "not(any())", "all(all())"] {
      assert!(
        text.contains(&format!("#[cfg_attr({gate},allow(deprecated))]")),
        "{text}"
      );
    }
  }
}

#[test]
fn pool_example_from_spec() {
  // The `Pool` example emits three constructor signatures and `Default`.
  let name = named("name", "Name").with_ctor_role(
    CtorRole::new()
      .with_ctor(ident("try_new"))
      .with_conversion(Conversion::from(
        FnConversion::new(path("parse_name"))
          .with_ty(ty("&str"))
          .with_fallible(true),
      )),
  );
  let size =
    named("size", "usize").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(8))));
  let items = named("items", "Vec<Item>")
    .with_default(FieldDefault::new(DefaultSource::Path(path("Vec::new"))))
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("with_capacity"))
        .with_init(Init::Value(parse_quote!(Vec::with_capacity(cap)))),
    );
  let retries = named("retries", "u32")
    .with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(3))))
    .with_ctor_role(CtorRole::new().with_arg(true));

  let pool = StructModel::new(ident("Pool"), StructShape::Named)
    .with_vis(pub_vis())
    .with_view_impl(ViewImpl::None)
    .with_defaults(no_getters())
    .with_fields(vec![name, size, items, retries])
    .with_ctor(CtorModel::new(ident("new")).with_common(constant()))
    .with_ctor(
      CtorModel::new(ident("with_capacity")).with_arg(CtorArg::new(ident("cap"), ty("usize"))),
    )
    .with_ctor(CtorModel::new(ident("try_new")).with_error(ty("ConfigError")))
    .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));

  let text = golden("pool_example_from_spec", &pool);
  for part in [
    "pub const fn new(name: Name, retries: u32) -> Self",
    "pub fn with_capacity(",
    "cap: usize",
    "pub fn try_new(",
    "-> ::core::result::Result<Self, ConfigError>",
    "name: Self::__vitrina_ctor_2_0(name)?,",
    "parse_name(__vitrina_value)",
    "Self::__vitrina_ctor_1(name, retries, cap)",
    "items: Vec::with_capacity(cap),",
    "retries: __vitrina_retries,",
    "impl ::core::default::Default for Pool",
  ] {
    assert!(text.contains(part), "{part}");
  }
}

#[test]
fn ctor_selector_overrides_general_role() {
  // Specific `ctor = from_parts` replaces the general `init` role as a whole. An `option`-shaped
  // field parameter takes the whole `Option<T>`.
  let label = named("label", "String")
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(String::from("default")))))
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("from_parts"))
        .with_conversion(Conversion::Into),
    );
  let timeout = named("timeout", "Option<u64>").with_shape(FieldShape::Option(OptionShape::new()));

  let s = model(vec![label, timeout])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_ctor(CtorModel::new(ident("from_parts")));

  let text = golden("ctor_selector_overrides_general_role", &s);
  for part in [
    "pub fn new(timeout: Option<u64>) -> Self",
    "label: String::from(\"default\"),",
    "pub fn from_parts(",
    "label: impl ::core::convert::Into<String>,",
    "timeout: Option<u64>,",
    "label: ::core::convert::Into::into(label),",
    "Self::__vitrina_ctor_0(timeout)",
    "timeout: __vitrina_timeout,",
  ] {
    assert!(text.contains(part), "{part}");
  }
}

#[test]
fn try_new_uses_question_mark_and_from() {
  let port = named("port", "u16").with_ctor_role(
    CtorRole::new().with_conversion(Conversion::from(
      FnConversion::new(path("parse_port"))
        .with_ty(ty("&str"))
        .with_fallible(true),
    )),
  );
  let host = named("host", "String").with_ctor_role(
    CtorRole::new().with_conversion(Conversion::from(
      FnConversion::new(path("check_host"))
        .with_ty(ty("&str"))
        .with_fallible(true),
    )),
  );

  let s = model(vec![port, host])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("try_new")).with_error(ty("ConfigError")));

  let text = golden("try_new_uses_question_mark_and_from", &s);
  assert!(text.contains("port: Self::__vitrina_ctor_0_0(port)?,"));
  assert!(text.contains("host: Self::__vitrina_ctor_0_1(host)?,"));
  assert!(text.contains("parse_port(__vitrina_value)"));
  assert!(text.contains("check_host(__vitrina_value)"));
}

#[test]
fn const_try_new_uses_match() {
  let port = named("port", "u16").with_ctor_role(CtorRole::new().with_conversion(
    Conversion::from(FnConversion::new(path("validate_port")).with_fallible(true)),
  ));
  let limit =
    named("limit", "u32").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(16))));

  let s = model(vec![port, limit])
    .with_defaults(no_getters())
    .with_ctor(
      CtorModel::new(ident("try_new"))
        .with_common(constant())
        .with_error(ty("PortError")),
    );

  let text = golden("const_try_new_uses_match", &s);
  assert!(
    text.contains("pub const fn try_new(port: u16) -> ::core::result::Result<Self, PortError>")
  );
  assert!(text.contains("match Self::__vitrina_ctor_0_0(port) {"));
  assert!(text.contains("validate_port(__vitrina_value)"));
  assert!(!text.contains('?'), "const try_new never uses `?`: {text}");
}

#[test]
fn default_delegates_to_zero_param_new() {
  let count =
    named("count", "usize").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(4))));
  let s = model(vec![count])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")).with_common(constant()))
    .with_default(DefaultModel::new());

  let text = golden("default_delegates_to_zero_param_new", &s);
  assert!(text.contains("pub const fn new() -> Self"));
  assert!(text.contains("impl ::core::default::Default for S {\n    fn default() -> Self {\n        Self::new()\n    }\n}"));
}

#[test]
fn auto_default_refuses_a_target_feature_new() {
  // `Default` calls a `new` that takes no parameter, and the safe `default` cannot call one with
  // `target_feature` (E0133): the model is refused, plain or under a `cfg_attr`, with no
  // field-by-field fallback, whatever the fields declare.
  for feature in [
    quote!(#[target_feature(enable = "avx2")]),
    quote!(#[cfg_attr(unix, target_feature(enable = "avx2"))]),
  ] {
    for x in [
      named("x", "u8").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(4)))),
      named("x", "u8").with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(7)))),
    ] {
      let s = model(vec![x])
        .with_defaults(no_getters())
        .with_ctor(
          CtorModel::new(ident("new"))
            .with_common(CommonOptions::new().with_attrs(vec![attr(feature.clone())])),
        )
        .with_default(DefaultModel::new());
      assert_eq!(
        s.check().unwrap_err().rule(),
        &Rule::TargetFeatureOnCalledItem(ident("new"))
      );
    }
  }
}

#[test]
fn a_conversions_input_is_bound_sized() {
  // `type = T, fn = box_value` takes `T` by value on `S<T: ?Sized>`: the constructor, its helper
  // and the setter carry `T: Sized`, as an extra argument of type `T` does.
  let convert = || Conversion::from(FnConversion::new(path("box_value")).with_ty(ty("T")));
  let payload = named("payload", "Box<T>")
    .with_ctor_role(CtorRole::new().with_conversion(convert()))
    .with_families(
      Families::new().with_setters(vec![SetterSpec::new().with_conversion(convert())]),
    );
  let generics: Generics = parse_quote!(<T: ?Sized>);
  let s = model(vec![payload])
    .with_generics(generics.clone())
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")));
  let text = golden("a_conversions_input_is_bound_sized", &s);
  assert_eq!(text.matches("T: ::core::marker::Sized,").count(), 3);

  let boxed = named("payload", "Box<T>")
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(Box::new(input)))));
  let s = model(vec![boxed])
    .with_generics(generics)
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")).with_arg(CtorArg::new(ident("input"), ty("T"))));
  let text = super::common::pretty(s.emit_item().unwrap());
  assert!(
    text.contains("pub fn new(input: T) -> Self\n    where\n"),
    "{text}"
  );
  assert!(
    text.contains("        T: ::core::marker::Sized,\n"),
    "{text}"
  );
}

#[test]
fn opaque_projection_inputs_skip_only_their_inferred_sized_bounds() {
  fn signature<'a>(file: &'a syn::File, name: &str) -> &'a syn::Signature {
    impl_methods(file)
      .into_iter()
      .find(|method| method.sig.ident == name)
      .map(|method| &method.sig)
      .unwrap_or_else(|| panic!("missing {name}"))
  }
  fn has_bound(sig: &syn::Signature, expected: &syn::WherePredicate) -> bool {
    sig.generics.where_clause.as_ref().is_some_and(|clause| {
      clause
        .predicates
        .iter()
        .any(|predicate| predicate == expected)
    })
  }

  let explicit: syn::WherePredicate = parse_quote!(for<'a> T::Arg<&'a str>: ::core::marker::Sized);
  let common = || CommonOptions::new().with_bounds(vec![explicit.clone()]);
  let conversion = || {
    Conversion::from(
      FnConversion::new(path("convert"))
        .with_ty(ty("(T::Arg<input!()>, [<T as Family>::Tail; 2], T)")),
    )
  };
  let value = named("value", "usize")
    .with_ctor_role(CtorRole::new().with_conversion(conversion()))
    .with_families(
      Families::new()
        .with_setters(vec![
          SetterSpec::new()
            .with_common(common())
            .with_conversion(conversion()),
        ])
        .with_withs(vec![
          WithSpec::new()
            .with_common(common())
            .with_conversion(conversion()),
        ]),
    );
  let marker = named("marker", "::core::marker::PhantomData<T>").with_ctor_role(
    CtorRole::new().with_init(Init::Value(parse_quote!(::core::marker::PhantomData))),
  );
  let input_model = model(vec![value, marker])
    .with_generics(parse_quote!(<T: Family + ?Sized>))
    .with_defaults(no_getters())
    .with_ctor(
      CtorModel::new(ident("new"))
        .with_common(common())
        .with_arg(CtorArg::new(ident("extra"), ty("T::Extra<input!()>")))
        .with_arg(CtorArg::new(ident("control"), ty("T::Other"))),
    );
  let opaque: syn::WherePredicate = parse_quote!(T::Arg<input!()>: ::core::marker::Sized);
  let extra: syn::WherePredicate = parse_quote!(T::Extra<input!()>: ::core::marker::Sized);
  let tail: syn::WherePredicate = parse_quote!(<T as Family>::Tail: ::core::marker::Sized);
  let generic: syn::WherePredicate = parse_quote!(T: ::core::marker::Sized);
  let self_sized: syn::WherePredicate = parse_quote!(Self: ::core::marker::Sized);
  let control: syn::WherePredicate = parse_quote!(T::Other: ::core::marker::Sized);
  for tokens in [
    input_model.emit_item().unwrap(),
    input_model.emit_impls().unwrap(),
  ] {
    let file: syn::File = syn::parse2(tokens).unwrap();
    for name in ["new", "set_value", "with_value"] {
      let sig = signature(&file, name);
      let text: String = sig
        .to_token_stream()
        .to_string()
        .split_whitespace()
        .collect();
      assert!(text.contains("T::Arg<input!()>"), "{name}: {text}");
      assert!(!has_bound(sig, &opaque), "{name}");
      for expected in [&tail, &generic, &explicit] {
        assert!(has_bound(sig, expected), "{name}: {text}");
      }
      if name == "with_value" {
        assert!(has_bound(sig, &self_sized), "{text}");
      }
      if name == "new" {
        assert!(text.contains("T::Extra<input!()>"), "{text}");
        assert!(!has_bound(sig, &extra), "{text}");
        assert!(has_bound(sig, &control), "{text}");
      }
    }
  }

  let stored = named("value", "T::Arg<input!()>").with_families(
    Families::new()
      .with_setters(vec![SetterSpec::new()])
      .with_withs(vec![WithSpec::new()]),
  );
  let optional = named("optional", "Option<T::Arg<input!()>>")
    .with_shape(FieldShape::Option(
      OptionShape::new().with_inner(ty("T::Arg<input!()>")),
    ))
    .with_families(
      Families::new()
        .with_setters(vec![SetterSpec::new()])
        .with_withs(vec![WithSpec::new()]),
    );
  let storage_model = model(vec![stored, optional])
    .with_generics(parse_quote!(<T: Family + ?Sized>))
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")));
  for tokens in [
    storage_model.emit_item().unwrap(),
    storage_model.emit_impls().unwrap(),
  ] {
    let file: syn::File = syn::parse2(tokens).unwrap();
    for name in [
      "new",
      "set_value",
      "with_value",
      "set_optional",
      "with_optional",
    ] {
      let sig = signature(&file, name);
      assert!(has_bound(sig, &opaque), "{name}");
    }
  }
}

#[test]
fn a_borrowed_input_takes_no_sized_bound() {
  // `Option<&T>` is sized whatever `T` is, and copied into a predicate its elided lifetime would
  // be refused (E0637): only a bare parameter or a projection takes `Sized`.
  let x = named("x", "u8").with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(0))));
  let generics: Generics = parse_quote!(<T>);
  let s = model(vec![x, named("marker", "::core::marker::PhantomData<T>")])
    .with_generics(generics)
    .with_defaults(no_getters())
    .with_ctor(
      CtorModel::new(ident("new")).with_arg(CtorArg::new(ident("extra"), ty("Option<&T>"))),
    );
  let text = super::common::pretty(s.emit_item().unwrap());
  assert!(
    !text.contains("Option<&T>: ::core::marker::Sized"),
    "{text}"
  );
  assert!(
    !text.contains("PhantomData<T>: ::core::marker::Sized"),
    "{text}"
  );
}

#[test]
fn a_raw_gen_name_keeps_its_parameter() {
  let raw = FieldModel::new(
    FieldIdent::Named(syn::parse_str("r#gen").unwrap()),
    ty("u8"),
  );
  let s = model(vec![raw, named("gen_", "u8")])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")));
  let text = super::common::pretty(s.emit_item().unwrap());
  assert!(
    text.contains("pub fn new(r#gen: u8, gen_: u8) -> Self"),
    "{text}"
  );
}

#[test]
fn the_raw_field_name_is_the_parameter() {
  // `r#type` and `type_` are two names: the parameters keep them as written.
  let raw = FieldModel::new(
    FieldIdent::Named(syn::parse_str("r#type").unwrap()),
    ty("u8"),
  );
  let s = model(vec![raw, named("type_", "u16")])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")));
  let text = golden("the_raw_field_name_is_the_parameter", &s);
  assert!(text.contains("pub fn new(r#type: u8, type_: u16) -> Self"));
}

#[test]
fn a_constructor_bounds_a_generic_tail_sized() {
  // `value: T` with `T: ?Sized` moves by value through `new`: the constructor carries `T: Sized`
  // and exists for the sized instances.
  let generics: Generics = parse_quote!(<T: ?Sized>);
  let s = model(vec![named("value", "T")])
    .with_generics(generics)
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")));
  let text = golden("a_constructor_bounds_a_generic_tail_sized", &s);
  assert!(
    text.contains("pub fn new(value: T) -> Self\n    where\n        T: ::core::marker::Sized,")
  );
}

#[test]
fn default_fields_when_new_has_params() {
  // 1. For a generic struct with `new` taking a parameter, `default(fields)` builds field by
  //    field and adds `where T: ::core::default::Default` plus `default(bound = …)`.
  let item = named("item", "T");
  let count =
    named("count", "usize").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(1))));
  let generics: Generics = parse_quote!(<T>);
  let s = model(vec![item, count])
    .with_generics(generics)
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(
      DefaultModel::new()
        .with_mode(DefaultMode::Fields)
        .with_bound(parse_quote!(T: ::core::clone::Clone)),
    );

  let text = golden("default_fields_when_new_has_params", &s);
  assert!(text.contains("T: ::core::default::Default,"));
  assert!(text.contains("T: ::core::clone::Clone,"));
  assert!(text.contains("item: ::core::default::Default::default(),"));
  assert!(text.contains("count: Self::__vitrina_default_1(),"));
  assert!(text.contains("fn __vitrina_default_1() -> usize"));
}

#[test]
fn default_auto_delegates_whatever_new_initialises() {
  // `new` takes no parameter, so `Default` is `Self::new()`. Both initialise `size` to 16,
  // overriding the field's own default of 8.
  let size = named("size", "usize")
    .with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(8))))
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(16))));
  let s = model(vec![size])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new());

  let text = golden("default_auto_delegates_whatever_new_initialises", &s);
  assert!(text.contains("pub fn new() -> Self"));
  assert!(text.contains("fn default() -> Self {\n        Self::new()\n    }"));
}

#[test]
fn cfg_field_param_carries_cfg() {
  // `#[cfg]` goes on the parameter, the constructor field initialiser, and
  // the `Default` field initialiser.
  let on = named("on", "u8").with_cfgs(vec![attr(quote!(#[cfg(test)]))]);
  let off = named("off", "u8").with_cfgs(vec![attr(quote!(#[cfg(any())]))]);
  let s = model(vec![named("plain", "u8"), on, off])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));

  let text = golden("cfg_field_param_carries_cfg", &s);
  assert_eq!(
    text.matches("#[cfg(test)]").count(),
    4,
    "the field, the ctor param, the ctor init, and the Default init"
  );
  assert_eq!(text.matches("#[cfg(any())]").count(), 4);
}

#[test]
fn default_delegate_to_ctor_with_params_is_refused() {
  let s = model(vec![named("x", "u8")])
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new().with_mode(DefaultMode::Delegate(ident("new"))));
  assert_eq!(
    s.emit_impls().unwrap_err().rule(),
    &Rule::DelegateToCtorWithParams(ident("new"))
  );
}

#[test]
fn unknown_ctor_is_refused() {
  let role = CtorRole::new().with_ctor(ident("missing")).with_arg(true);
  let s =
    model(vec![named("x", "u8").with_ctor_role(role)]).with_ctor(CtorModel::new(ident("new")));
  assert_eq!(
    s.emit_impls().unwrap_err().rule(),
    &Rule::UnknownCtor(ident("missing"))
  );
}

#[test]
fn ctor_extra_arg_colliding_with_field_param_is_refused() {
  // `args` names are checked against field parameter names.
  let s = model(vec![named("cap", "usize")])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("with_cap")).with_arg(CtorArg::new(ident("cap"), ty("usize"))));
  let err = s.emit_impls().unwrap_err();
  assert!(matches!(err.rule(), Rule::NameCollision(c) if c.name() == "cap"));
}

#[test]
fn cfg_generic_field_default_and_ctor() {
  // A disabled `#[cfg(any())]` generic field must not impose `Missing<T>: Default` when inactive.
  let marker = named("marker", "::core::marker::PhantomData<T>");
  let base = named("base", "u8");
  let extra = named("extra", "Missing<T>")
    .with_cfgs(vec![attr(quote!(#[cfg(any())]))])
    .with_default(FieldDefault::new(DefaultSource::Default));
  let generics: Generics = parse_quote!(<T>);
  let s = model(vec![marker, base, extra])
    .with_generics(generics)
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));

  let text = golden("cfg_generic_field_default_and_ctor", &s);
  assert!(text.contains("#[cfg(not(any()))]"));
  assert!(text.contains("#[cfg(any())]"));
  assert!(text.contains("Missing<T>: ::core::default::Default,"));
}

#[test]
fn cfg_generic_field_many_gates() {
  // More than 4 distinct gated generic fields switch to the O(k) call-site hygienic macro chain,
  // preserving lifetime `'a` and type parameter `T` across both `new` and `Default`.
  let mut fields = vec![named("marker", "::core::marker::PhantomData<&'a T>")];
  let gates = [
    (quote!(#[cfg(all(all(), not(any())))]), "Active<'a, T>"),
    (
      quote!(#[cfg(all(any(), debug_assertions))]),
      "Missing1<'a, T>",
    ),
    (quote!(#[cfg(all(any(), unix))]), "Missing2<'a, T>"),
    (quote!(#[cfg(all(any(), windows))]), "Missing3<'a, T>"),
    (quote!(#[cfg(all(any(), doctest))]), "Missing4<'a, T>"),
  ];
  for (i, (gate, field_ty)) in gates.into_iter().enumerate() {
    let field_name = format!("g{i}");
    fields.push(
      named(&field_name, field_ty)
        .with_cfgs(vec![attr(gate)])
        .with_default(FieldDefault::new(DefaultSource::Default)),
    );
  }
  let generics: Generics = parse_quote!(<'a, T>);
  let s = model(fields)
    .with_generics(generics)
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));

  let text = golden("cfg_generic_field_many_gates", &s);
  assert!(text.contains("macro_rules! __vitrina_emit"));
  assert!(text.contains("macro_rules! __vitrina_b0"));
  assert!(text.contains("macro_rules! __vitrina_b4"));
}

#[test]
fn default_fn_bound_propagates() {
  // Explicit `bound = T: Factory` on a field's `default_x()` helper propagates to `new` and
  // `Default` whenever they call `Self::default_x()`.
  let x = named("x", "T").with_default(
    FieldDefault::new(DefaultSource::Path(path("T::make"))).with_func(
      DefaultFnSpec::new().with_common(CommonOptions::new().with_bound(parse_quote!(T: Factory))),
    ),
  );
  let generics: Generics = parse_quote!(<T>);
  let s = model(vec![x])
    .with_generics(generics)
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new());

  let text = golden("default_fn_bound_propagates", &s);
  assert_eq!(
    text.matches("T: Factory,").count(),
    3,
    "default_x, new, and impl Default all carry T: Factory"
  );
}

#[test]
fn deprecated_item_allows_deny_deprecated() {
  // The reserved alias isolates the generated impl target while the view impls retain their guards.
  let s = StructModel::new(ident("OldUnit"), StructShape::Unit)
    .with_vis(pub_vis())
    .with_item_attrs(vec![attr(quote!(#[deprecated = "use NewUnit"]))])
    .with_view_impl(ViewImpl::ByCopy)
    .with_derives(vec![parse_quote!(Clone), parse_quote!(Copy)])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")).with_common(constant()))
    .with_default(DefaultModel::new());

  let text = golden("deprecated_item_allows_deny_deprecated", &s);
  // Private alias `type __VitrinaItem = OldUnit;` + 6 view trait impls = 7 `#[allow(deprecated)]`.
  assert!(text.contains("type __VitrinaItem = OldUnit;"));
  assert!(!text.contains("type OldUnit = __VitrinaItem;"));
  assert!(text.contains("impl __VitrinaItem"));
  assert_eq!(text.matches("#[allow(deprecated)]").count(), 7);
}

#[test]
fn ctor_arg_does_not_shadow_fn() {
  // An extra constructor arg named `convert` must not shadow a field's `fn = convert` conversion.
  let x = named("x", "u8").with_ctor_role(
    CtorRole::new().with_conversion(Conversion::from(FnConversion::new(path("convert")))),
  );
  let y = named("y", "u8")
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(convert(1)))));
  let s = model(vec![x, y]).with_defaults(no_getters()).with_ctor(
    CtorModel::new(ident("new")).with_arg(CtorArg::new(ident("convert"), ty("fn(u8) -> u8"))),
  );

  let text = golden("ctor_arg_does_not_shadow_fn", &s);
  assert!(text.contains("fn __vitrina_ctor_0_0(__vitrina_value: u8) -> u8"));
  assert!(text.contains("x: Self::__vitrina_ctor_0_0(__vitrina_x),"));
  assert!(text.contains("convert: fn(u8) -> u8"));
  assert!(text.contains("y: convert(1),"));
  assert!(!text.contains("fn convert() {}"));
  assert!(!text.contains("let convert ="));
}

#[test]
fn auto_default_refuses_a_field_without_a_default() {
  // `new` takes `extra`, so no `new` takes zero parameters, and `Default` builds field by field
  // from the declared defaults: `x` declares none, and is refused.
  let x = named("x", "u8").with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(7))));
  let extra = named("extra", "u8");
  let s = model(vec![x, extra])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new());
  let err = s.check().unwrap_err();
  assert_eq!(err.rule(), &Rule::FieldWithoutDefault);
  assert_eq!(err.site(), &Site::field(0, Some(ident("x"))));
}

#[test]
fn auto_default_delegates_to_the_active_new() {
  // Two `new`s under `cfg`s the user makes exclusive may share the name. `Default` delegates
  // under each one's `cfg`s, so `Self::new()` names the active one.
  let x = named("x", "u8").with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(7))));
  let gated = |cfg: proc_macro2::TokenStream| {
    CtorModel::new(ident("new")).with_common(CommonOptions::new().with_attrs(vec![attr(cfg)]))
  };
  let s = model(vec![x])
    .with_defaults(no_getters())
    .with_ctor(gated(quote!(#[cfg(all())])))
    .with_ctor(gated(quote!(#[cfg(not(all()))])))
    .with_default(DefaultModel::new());

  let text = golden("auto_default_delegates_to_the_active_new", &s);
  assert_eq!(text.matches("Self::new()").count(), 2);
  assert!(text.contains("#[cfg(not(any(all(), not(all()))))]"));
  assert!(text.contains("automatic `default` requires a declared field default"));
}

#[test]
fn auto_default_guards_field_fallbacks_and_missing_fields() {
  let gated_new = CtorModel::new(ident("new"))
    .with_common(CommonOptions::new().with_attrs(vec![attr(quote!(#[cfg(not(test))]))]));
  let value =
    named("value", "u8").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(80))));
  let s = model(vec![value.clone()])
    .with_defaults(no_getters())
    .with_ctor(gated_new)
    .with_default(DefaultModel::new());
  for tokens in [s.emit_item().unwrap(), s.emit_impls().unwrap()] {
    let text: String = super::common::pretty(tokens).split_whitespace().collect();
    assert!(text.contains("#[cfg(not(not(test)))]"), "{text}");
    assert!(
      text.contains("#[cfg(not(not(test)))]implS{#[inline(always)]fn__vitrina_default_0()"),
      "{text}"
    );
    assert!(text.contains("value:Self::__vitrina_default_0()"), "{text}");
    assert!(!text.contains("compile_error!"), "{text}");
  }

  let missing = named("missing", "T").with_cfgs(vec![attr(quote!(#[cfg(not(test))]))]);
  let marker = named("marker", "::core::marker::PhantomData<T>").with_default(FieldDefault::new(
    DefaultSource::Value(parse_quote!(::core::marker::PhantomData)),
  ));
  let s = model(vec![missing.clone(), marker, value.clone()])
    .with_generics(parse_quote!(<T>))
    .with_defaults(no_getters())
    .with_default(DefaultModel::new());
  assert!(s.check().is_ok());
  for tokens in [s.emit_item().unwrap(), s.emit_impls().unwrap()] {
    let text: String = super::common::pretty(tokens).split_whitespace().collect();
    assert!(
      text.contains("#[cfg(not(test))]::core::compile_error!"),
      "{text}"
    );
    assert!(text.contains("#[cfg(not(not(test)))]"), "{text}");
    assert!(!text.contains("T:::core::default::Default"), "{text}");
  }

  let missing_with_init = missing
    .clone()
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(panic!()))));
  let gated_new = CtorModel::new(ident("new"))
    .with_common(CommonOptions::new().with_attrs(vec![attr(quote!(#[cfg(feature = "active")]))]));
  let s = model(vec![missing_with_init, value.clone()])
    .with_generics(parse_quote!(<T>))
    .with_defaults(no_getters())
    .with_ctor(gated_new)
    .with_default(DefaultModel::new());
  for tokens in [s.emit_item().unwrap(), s.emit_impls().unwrap()] {
    let text: String = super::common::pretty(tokens).split_whitespace().collect();
    assert!(
      text.contains("#[cfg(not(feature=\"active\"))]#[cfg(not(test))]::core::compile_error!"),
      "{text}"
    );
    assert!(!text.contains("T:::core::default::Default"), "{text}");
  }

  let s = model(vec![missing, named("always", "u8")])
    .with_generics(parse_quote!(<T>))
    .with_defaults(no_getters())
    .with_default(DefaultModel::new());
  let err = s.check().unwrap_err();
  assert_eq!(err.rule(), &Rule::FieldWithoutDefault);
  assert_eq!(err.site(), &Site::field(1, Some(ident("always"))));

  let nested_missing = named("missing", "u8").with_cfgs(vec![attr(quote!(
    #[cfg_attr(test, cfg_attr(feature = "inner", cfg(feature = "field")))]
  ))]);
  let nested = model(vec![nested_missing, value])
    .with_defaults(no_getters())
    .with_default(DefaultModel::new());
  assert!(nested.check().is_ok());
  for tokens in [nested.emit_item().unwrap(), nested.emit_impls().unwrap()] {
    let text = super::common::pretty(tokens)
      .split_whitespace()
      .collect::<String>()
      .replace(",)", ")");
    assert!(
      text.contains(
        "#[cfg(any(not(test),any(not(feature=\"inner\"),feature=\"field\")))]::core::compile_error!"
      ),
      "{text}"
    );
  }

  let item_gated = model(vec![named("missing", "u8")])
    .with_item_attrs(vec![attr(quote!(#[cfg(any())]))])
    .with_defaults(no_getters())
    .with_default(DefaultModel::new());
  assert!(item_gated.check().is_ok());
  for tokens in [
    item_gated.emit_item().unwrap(),
    item_gated.emit_impls().unwrap(),
  ] {
    let text: String = super::common::pretty(tokens).split_whitespace().collect();
    assert!(
      text.contains("#[cfg(any())]::core::compile_error!"),
      "{text}"
    );
    assert!(!text.contains("impl::core::default::Default"), "{text}");
  }

  let lint_only = model(vec![named("missing", "u8")])
    .with_item_attrs(vec![attr(quote!(#[cfg_attr(test, allow(dead_code))]))])
    .with_defaults(no_getters())
    .with_default(DefaultModel::new());
  assert_eq!(
    lint_only.check().unwrap_err().rule(),
    &Rule::FieldWithoutDefault
  );
}

#[test]
fn auto_default_complements_nested_constructor_gates() {
  let gated = |cfg: proc_macro2::TokenStream| {
    CtorModel::new(ident("new")).with_common(CommonOptions::new().with_attrs(vec![attr(cfg)]))
  };
  let value =
    named("value", "u8").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(80))));
  let s = model(vec![value])
    .with_defaults(no_getters())
    .with_ctor(gated(quote!(#[cfg(feature = "one")])))
    .with_ctor(gated(quote!(
      #[cfg_attr(test, cfg_attr(feature = "inner", cfg(feature = "active")))]
    )))
    .with_default(DefaultModel::new());
  for tokens in [s.emit_item().unwrap(), s.emit_impls().unwrap()] {
    let text = super::common::pretty(tokens)
      .split_whitespace()
      .collect::<String>()
      .replace(",)", ")");
    assert!(
      text.contains("#[cfg(not(any(feature=\"one\",any(not(test),any(not(feature=\"inner\"),feature=\"active\")))))]"),
      "{text}"
    );
    assert!(!text.contains("compile_error!"), "{text}");
  }
}

#[test]
fn ctor_arg_does_not_shadow_default_value() {
  // `default(value = seed())` must evaluate outside constructor parameter scope (whether `seed`
  // comes from `args(...)` or from a sibling field parameter), while `init(value = seed())` still
  // sees constructor arguments.
  let x = named("x", "u8").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(
    seed()
  ))));
  let y = named("y", "u8")
    .with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(0))))
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("from_seed"))
        .with_init(Init::Value(parse_quote!(seed()))),
    );
  let seed = named("seed", "fn() -> u8")
    .with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(seed))))
    .with_ctor_role(CtorRole::new().with_ctor(ident("new")).with_arg(true));
  let s = model(vec![x, y, seed])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_ctor(
      CtorModel::new(ident("from_seed")).with_arg(CtorArg::new(ident("seed"), ty("fn() -> u8"))),
    )
    .with_default(DefaultModel::new());

  let text = golden("ctor_arg_does_not_shadow_default_value", &s);
  assert!(text.contains("fn __vitrina_ctor_0_0() -> u8"));
  assert!(text.contains("fn __vitrina_ctor_1_0() -> u8"));
  assert!(text.contains("x: Self::__vitrina_ctor_0_0(),"));
  assert!(text.contains("x: Self::__vitrina_ctor_1_0(),"));
  assert!(text.contains("y: seed(),"));
}

#[test]
fn ctor_isolated_helper_carries_sibling_default_bounds() {
  // An isolated default helper carries the constructor's inferred `Default` bounds from sibling
  // fields so `make::<T>()` compiles alongside `a: T` (`Default`).
  let a = named("a", "T").with_default(FieldDefault::new(DefaultSource::Default));
  let b = named("b", "T").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(
    make()
  ))));
  let generics: Generics = parse_quote!(<T>);
  let s = model(vec![a, b])
    .with_generics(generics)
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")).with_arg(CtorArg::new(ident("make"), ty("fn() -> T"))));

  let text = golden("ctor_isolated_helper_carries_sibling_default_bounds", &s);
  assert!(
    text.contains("fn __vitrina_ctor_0_1(_: ::core::marker::PhantomData<*const fn() -> T>) -> T")
  );
  assert_eq!(
    text.matches("T: ::core::default::Default").count(),
    2,
    "both the helper and the constructor carry T: Default"
  );
}

#[test]
fn cfg_gated_default_fn_keeps_bounds() {
  // A `#[cfg(all())]`-gated `default_x()` helper is selected under its cfg predicate and
  // propagates its `T: Make` bound ONLY to the branches calling `Self::default_x()`, while a
  // `#[cfg(any())]`-gated helper whose trait is also gated never leaks its bound onto the raw
  // literal fallback.
  let x = named("x", "T").with_default(
    FieldDefault::new(DefaultSource::Path(path("T::make"))).with_func(
      DefaultFnSpec::new().with_common(
        CommonOptions::new()
          .with_attrs(vec![attr(quote!(#[cfg(all())]))])
          .with_bound(parse_quote!(T: Make)),
      ),
    ),
  );
  let y = named("y", "u8").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(0))).with_func(
      DefaultFnSpec::new().with_common(
        CommonOptions::new()
          .with_attrs(vec![attr(quote!(#[cfg(any())]))])
          .with_bound(parse_quote!(T: DisabledTrait)),
      ),
    ),
  );
  let generics: Generics = parse_quote!(<T>);
  let s = model(vec![x, y])
    .with_generics(generics)
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new());

  let text = golden("cfg_gated_default_fn_keeps_bounds", &s);
  assert!(text.contains("() => Self::default_x(),"));
  assert!(text.contains("() => T::make(),"));
  assert!(text.contains("() => Self::default_y(),"));
  assert!(text.contains("() => 0,"));
  // The dispatch evaluates the raw source in some configurations, so it runs in a helper.
  assert!(text.contains("x: Self::__vitrina_ctor_0_0(),"));
  assert!(text.contains("Self::new()"));
  assert!(text.contains("#[cfg(all(all(), not(any())))]"));
}

#[test]
fn ctor_macro_default_value_is_isolated() {
  // A macro-expanded `default(value = my_default!())` is always evaluated in a parameter-free
  // helper whenever the constructor has parameters, even when the macro tokens do not textually
  // mention the parameter identifier.
  let x = named("x", "u8").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(
    my_default!()
  ))));
  let s = model(vec![x]).with_defaults(no_getters()).with_ctor(
    CtorModel::new(ident("new")).with_arg(CtorArg::new(ident("seed"), ty("fn() -> u8"))),
  );
  let text = super::common::pretty(s.emit_item().unwrap());
  assert!(text.contains("fn __vitrina_ctor_0_0() -> u8"));
  assert!(text.contains("x: Self::__vitrina_ctor_0_0()"));
}

#[test]
fn result_field_default_consistent_across_ctors_and_default() {
  // A non-literal `default(value = return Err("bad"))` on a `Result` field is evaluated in a
  // field-typed helper in zero-param `try_new`, parameterized `try_new`, and field-wise `Default`.
  let field = named("res", "Result<u8, &'static str>").with_default(FieldDefault::new(
    DefaultSource::Value(parse_quote!(return ::core::result::Result::Err("bad"))),
  ));
  let s = model(vec![field])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("try_new")).with_error(ty("&'static str")))
    .with_ctor(
      CtorModel::new(ident("try_with_arg"))
        .with_error(ty("&'static str"))
        .with_arg(CtorArg::new(ident("extra"), ty("u8"))),
    )
    .with_default(DefaultModel::new());
  let text = super::common::pretty(s.emit_item().unwrap());
  assert!(text.contains("fn __vitrina_ctor_0_0() -> Result<u8, &'static str>"));
  assert!(text.contains("fn __vitrina_ctor_1_0() -> Result<u8, &'static str>"));
  assert!(text.contains("fn __vitrina_default_0() -> Result<u8, &'static str>"));
  assert!(text.contains("res: Self::__vitrina_ctor_0_0()"));
  assert!(text.contains("res: Self::__vitrina_ctor_1_0()"));
  assert!(text.contains("res: Self::__vitrina_default_0()"));
}

#[test]
fn cfg_gated_generic_param_syncs_impl_and_ty_args() {
  // A `#[cfg]`-gated generic parameter on a struct synchronizes `impl<...>` and `Target<...>`
  // across inherent impls, `Default`, and view impls.
  let extra = named("extra", "T").with_cfgs(vec![attr(quote!(#[cfg(all())]))]);
  let generics: Generics = parse_quote!(<#[cfg(all())] T>);
  let s = StructModel::new(ident("Model"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(generics)
    .with_fields(vec![named("id", "u8"), extra])
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  let text = super::common::pretty(s.emit_item().unwrap());
  assert!(text.contains("impl<T> Model<T>"));
  assert!(text.contains("impl Model {"));
  assert!(text.contains("impl<T> ::vitrina::Viewable for Model<T>"));
  assert!(text.contains("impl ::vitrina::Viewable for Model {"));
  assert!(text.contains("impl ::core::default::Default for Model {"));
}

#[test]
fn delegate_default_to_a_ctor_with_a_cfg_gated_param_is_refused() {
  // `check` reasons about no configuration (Escalation 2, option B): `make`'s only parameter is
  // gated on a `cfg` that excludes `make`'s own, and the delegation is still refused.
  let x = named("x", "u8").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(7))));
  let extra = named("extra", "u8").with_cfgs(vec![attr(quote!(#[cfg(any())]))]);
  let s = model(vec![x, extra])
    .with_defaults(no_getters())
    .with_ctor(
      CtorModel::new(ident("make"))
        .with_common(CommonOptions::new().with_attrs(vec![attr(quote!(#[cfg(all())]))])),
    )
    .with_default(DefaultModel::new().with_mode(DefaultMode::Delegate(ident("make"))));
  assert_eq!(
    s.emit_item().unwrap_err().rule(),
    &Rule::DelegateToCtorWithParams(ident("make"))
  );
}

#[test]
fn ctor_arg_binds_directly_with_standard_hygiene() {
  // Explicit `args(record: bool)` bind directly as `record: bool` (no block-local `fn` item, no
  // `let` wrapper, and no token rewriting) so implicit `format!("{record}")`, literal-token macro
  // arms, `#[cfg]`-gated local bindings, and module functions inside macros all use standard Rust
  // hygiene and lexical resolution.
  let a = named("a", "u8")
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(run_record!()))));
  let b = named("b", "String")
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(format!("{record}")))));
  let c = named("c", "u8")
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(mode!(record)))));
  let d =
    named("d", "bool").with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!({
      #[cfg(any())]
      let record = false;
      record
    }))));
  let s = model(vec![a, b, c, d])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")).with_arg(CtorArg::new(ident("record"), ty("bool"))));
  let text = super::common::pretty(s.emit_item().unwrap());
  assert!(text.contains("pub fn new(record: bool) -> Self"));
  assert!(!text.contains("fn record()"));
  assert!(!text.contains("__vitrina_arg_record"));
  assert!(text.contains("a: run_record!(),"));
  assert!(text.contains("b: format!(\"{record}\"),"));
  assert!(text.contains("c: mode!(record),"));
}

#[test]
fn ctor_cfg_disjoint_arg_and_field_param_allowed() {
  // A `#[cfg(all())]` constructor with `args(value: u8)` and a `#[cfg(not(all()))]` field named
  // `value` can never coexist; validation allows emission and emits a cfg-gated `compile_error!`.
  let value = named("value", "u8").with_cfgs(vec![attr(quote!(#[cfg(not(all()))]))]);
  let data =
    named("data", "u8").with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(value))));
  let s = model(vec![value, data])
    .with_defaults(no_getters())
    .with_ctor(
      CtorModel::new(ident("new"))
        .with_common(CommonOptions::new().with_attrs(vec![attr(quote!(#[cfg(all())]))]))
        .with_arg(CtorArg::new(ident("value"), ty("u8"))),
    );
  let text = super::common::pretty(s.emit_item().unwrap());
  assert!(text.contains("value: u8"));
  assert!(text.contains("data: value,"));
  assert!(text.contains("::core::compile_error!"));
}

#[test]
fn ctor_conversions_are_checked_whatever_the_cfgs() {
  // `check` reasons about no configuration: `into` on a field that a `const` constructor takes is
  // refused even when the field and the constructor are gated on `cfg`s that exclude each other,
  // and so is `try` on a field that an infallible constructor takes.
  let name = named("name", "String")
    .with_cfgs(vec![attr(quote!(#[cfg(all())]))])
    .with_ctor_role(CtorRole::new().with_conversion(Conversion::Into));
  let s = model(vec![name]).with_defaults(no_getters()).with_ctor(
    CtorModel::new(ident("empty")).with_common(
      CommonOptions::new()
        .with_constness(true)
        .with_attrs(vec![attr(quote!(#[cfg(not(all()))]))]),
    ),
  );
  assert_eq!(s.emit_item().unwrap_err().rule(), &Rule::ConstWithInto);

  let port = named("port", "u16")
    .with_cfgs(vec![attr(quote!(#[cfg(all())]))])
    .with_ctor_role(CtorRole::new().with_conversion(Conversion::from(
      FnConversion::new(path("parse_port")).with_fallible(true),
    )));
  let s = model(vec![port]).with_defaults(no_getters()).with_ctor(
    CtorModel::new(ident("empty"))
      .with_common(CommonOptions::new().with_attrs(vec![attr(quote!(#[cfg(not(all()))]))])),
  );
  assert_eq!(s.emit_item().unwrap_err().rule(), &Rule::TryOutsideTryNew);
}

#[test]
fn const_generic_impl_targets_brace_const_param() {
  // Both direct branches and >4 cfg-gated generic macro chains brace const-generic target args
  // (`{ N }`) so an in-scope `type N = u8;` cannot trigger E0747.
  let direct_generics: Generics = parse_quote!(<const N: usize>);
  let direct = StructModel::new(ident("Model"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(direct_generics)
    .with_fields(vec![named("buf", "[u8; N]")])
    .with_ctor(CtorModel::new(ident("new")));
  let direct_text = super::common::pretty(direct.emit_item().unwrap());
  assert!(direct_text.contains("impl<const N: usize> Model<{ N }>"));
  assert!(direct_text.contains("impl<const N: usize> ::vitrina::Viewable for Model<{ N }>"));

  let chain_generics: Generics = parse_quote!(<
    #[cfg(g1)] T1,
    #[cfg(g2)] T2,
    #[cfg(g3)] T3,
    #[cfg(g4)] T4,
    #[cfg(g5)] T5,
    const N: usize
  >);
  let chain = StructModel::new(ident("ChainModel"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(chain_generics)
    .with_fields(vec![named("buf", "[u8; N]")])
    .with_ctor(CtorModel::new(ident("new")));
  let chain_text = super::common::pretty(chain.emit_item().unwrap());
  assert!(chain_text.contains("{ N }"));
}

#[test]
fn cfg_trailing_comma_normalized_before_composition() {
  // Trailing commas in `#[cfg(first,)]` and nested `#[cfg_attr(cond, cfg(second,))]` must be
  // stripped so combined predicates never contain double commas (`,,`).
  let generics: Generics = parse_quote!(<#[cfg(first,)] A, #[cfg_attr(cond, cfg(second,))] B>);
  let s = StructModel::new(ident("Model"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(generics)
    .with_fields(vec![
      named("a", "A").with_cfgs(vec![attr(quote!(#[cfg(first,)]))]),
      named("b", "B").with_cfgs(vec![attr(quote!(#[cfg_attr(cond, cfg(second,))]))]),
    ])
    .with_ctor(CtorModel::new(ident("new")));
  let text = super::common::pretty(s.emit_item().unwrap());
  assert!(
    !text.contains(",,"),
    "double comma in emitted output:\n{text}"
  );
  assert!(text.contains("all(first, any(not(cond), second))"));
}

#[test]
fn ctor_into_infers_target_without_repeating_type() {
  // Using `::core::convert::Into::into(__vitrina_bytes)` instead of repeating `Into::<[u8; width()]>`
  // lets an explicit `args(width: u8)` coexist with a `const fn width() -> usize` in the field type.
  let bytes = named("bytes", "[u8; width()]")
    .with_ctor_role(CtorRole::new().with_conversion(Conversion::Into));
  let tag =
    named("tag", "u8").with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(width))));
  let s = model(vec![bytes, tag])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")).with_arg(CtorArg::new(ident("width"), ty("u8"))));
  let text = super::common::pretty(s.emit_item().unwrap());
  assert!(text.contains("impl ::core::convert::Into<[u8; width()]>"));
  assert!(text.contains("bytes: ::core::convert::Into::into(__vitrina_bytes),"));
  assert!(!text.contains("Into::<[u8; width()]>"));
}

#[test]
fn ctor_role_init_with_conversion_or_arg_rejected_in_both_emit_modes() {
  let validate = Conversion::from(FnConversion::new(path("validate")).with_fallible(true));
  let byte = named("byte", "u8").with_ctor_role(
    CtorRole::new()
      .with_init(Init::Value(parse_quote!(raw)))
      .with_conversion(validate),
  );
  let s = model(vec![byte]).with_defaults(no_getters()).with_ctor(
    CtorModel::new(ident("try_new"))
      .with_arg(CtorArg::new(ident("raw"), ty("u8")))
      .with_error(ty("E")),
  );
  assert_eq!(
    s.emit_item().unwrap_err().rule(),
    &Rule::InitWithParam("fn")
  );
  assert_eq!(
    s.emit_impls().unwrap_err().rule(),
    &Rule::InitWithParam("fn")
  );

  let arg_and_init = named("byte", "u8").with_ctor_role(
    CtorRole::new()
      .with_arg(true)
      .with_init(Init::Value(parse_quote!(1))),
  );
  let s = model(vec![arg_and_init])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")));
  assert_eq!(
    s.emit_item().unwrap_err().rule(),
    &Rule::InitWithParam("arg")
  );
  assert_eq!(
    s.emit_impls().unwrap_err().rule(),
    &Rule::InitWithParam("arg")
  );
}

#[test]
fn auto_default_delegates_for_both_non_literal_and_literal_matching_init() {
  let expr: syn::Expr = parse_quote!({
    if enabled() {
      return ::core::convert::From::from(7u8);
    }
    0
  });
  let byte = named("byte", "u8")
    .with_ctor_role(CtorRole::new().with_init(Init::Value(expr.clone())))
    .with_default(FieldDefault::new(DefaultSource::Value(expr)).with_func(DefaultFnSpec::new()));
  let s = model(vec![byte])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new().with_mode(DefaultMode::Auto));
  let text = super::common::pretty(s.emit_item().unwrap());
  assert!(text.contains("Self::new()"));

  let lit_byte = named("byte", "u8")
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(7u8))))
    .with_default(
      FieldDefault::new(DefaultSource::Value(parse_quote!(7u8))).with_func(DefaultFnSpec::new()),
    );
  let s_lit = model(vec![lit_byte])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new().with_mode(DefaultMode::Auto));
  let text_lit = super::common::pretty(s_lit.emit_item().unwrap());
  assert!(text_lit.contains("Self::new()"));
}

#[test]
fn auto_default_delegates_to_zero_param_new_even_with_early_return_and_sibling_default() {
  let shortcut: syn::Expr = parse_quote!({
    if shortcut() {
      return Self { early: 1, dial: 99 };
    }
    0
  });
  let early = named("early", "u8").with_ctor_role(CtorRole::new().with_init(Init::Value(shortcut)));
  let dial = named("dial", "u8").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(8))).with_func(DefaultFnSpec::new()),
  );

  let auto = model(vec![early.clone(), dial.clone()])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new().with_mode(DefaultMode::Auto));
  let auto_text = super::common::pretty(auto.emit_item().unwrap());
  assert!(auto_text.contains("Self::new()"));

  // Explicit `default(new = new)` delegates the same way.
  let explicit = model(vec![early.clone(), dial])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new().with_mode(DefaultMode::Delegate(ident("new"))));
  let explicit_text = super::common::pretty(explicit.emit_item().unwrap());
  assert!(explicit_text.contains("Self::new()"));

  // A cfg-gated sibling default also delegates unconditionally to `Self::new()`.
  let cfg_dial = named("dial", "u8")
    .with_cfgs(vec![attr(quote!(#[cfg(feature = "dial")]))])
    .with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(8))));
  let conditional = model(vec![early.clone(), cfg_dial])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new().with_mode(DefaultMode::Auto));
  let cond_text = super::common::pretty(conditional.emit_item().unwrap());
  assert!(cond_text.contains("Self::new()"));

  // Without any sibling default, a constructor-only initializer delegates to `Self::new()`.
  let solo = model(vec![early])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new().with_mode(DefaultMode::Auto));
  let solo_text = super::common::pretty(solo.emit_item().unwrap());
  assert!(solo_text.contains("Self::new()"));
}

#[test]
fn init_value_cannot_see_field_parameters() {
  // `seed` is a parameter named after its field. The sibling's `init(value = seed())` runs in the
  // constructor's builder, where that parameter is bound under a reserved name, so it calls the
  // module's `seed` and not the argument.
  let seed = named("seed", "fn() -> u8");
  let y =
    named("y", "u8").with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(seed()))));
  let s = model(vec![seed, y])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")));

  let text = golden("init_value_cannot_see_field_parameters", &s);
  assert!(text.contains("pub fn new(seed: fn() -> u8) -> Self"));
  assert!(text.contains("Self::__vitrina_ctor_0(seed)"));
  assert!(text.contains("fn __vitrina_ctor_0(__vitrina_seed: fn() -> u8) -> Self"));
  assert!(text.contains("seed: __vitrina_seed,"));
  assert!(text.contains("y: seed(),"));
}

#[test]
fn const_ctor_builder_keeps_drop_glue_out_of_const_eval() {
  // The builder returns `Self` as the constructor does, so a `const` constructor of a type with
  // drop glue moves the value out whole and never destructures it.
  let n = named("n", "u8");
  let items = named("items", "Vec<u8>")
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(::std::vec::Vec::new()))));
  let s = model(vec![n, items])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")).with_common(constant()));

  let text = golden("const_ctor_builder_keeps_drop_glue_out_of_const_eval", &s);
  assert!(text.contains("pub const fn new(n: u8) -> Self"));
  assert!(text.contains("const fn __vitrina_ctor_0(__vitrina_n: u8) -> Self"));
}

#[test]
fn auto_default_delegates_when_ctor_only_init_cannot_leave() {
  // `new` takes no parameter, so `Default` delegates to it and agrees with it.
  let a =
    named("a", "u8").with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(2 + 3))));
  let b = named("b", "u8").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(9))).with_func(DefaultFnSpec::new()),
  );
  let s = model(vec![a, b])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new());

  let text = golden(
    "auto_default_delegates_when_ctor_only_init_cannot_leave",
    &s,
  );
  assert!(text.contains("Self::new()"));
  assert!(text.contains("a: 2 + 3,"));
}

#[test]
fn auto_default_delegates_past_a_closures_return() {
  // `new` takes no parameter, so `Default` delegates and agrees with `new()`.
  let a =
    named("a", "u8").with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!((|| {
      return 7u8;
    })()))));
  let b = named("b", "u8").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(9))).with_func(DefaultFnSpec::new()),
  );
  let s = model(vec![a, b])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new());
  let text = golden("auto_default_delegates_past_a_closures_return", &s);
  assert!(text.contains("Self::new()"));

  let delegates = |init: syn::Expr| {
    let a = named("a", "u8").with_ctor_role(CtorRole::new().with_init(Init::Value(init)));
    let b = named("b", "u8").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(9))));
    let s = model(vec![a, b])
      .with_defaults(no_getters())
      .with_ctor(CtorModel::new(ident("new")))
      .with_default(DefaultModel::new());
    super::common::pretty(s.emit_item().unwrap())
      .contains("fn default() -> Self {\n        Self::new()\n    }")
  };
  // `Default` is `Self::new()` even when an initialiser may leave `new()` through `?`, `return`
  // or a macro.
  for init in [
    parse_quote!({
      fn seven() -> u8 {
        return 7;
      }
      seven()
    }),
    parse_quote!((|| Some(Some(7u8)?))().unwrap_or(0)),
    parse_quote!(match 7u8 {
      n if Some(n)? > 0 => n,
      _ => 0,
    }),
    parse_quote!({
      let Some(n) = Some(7u8) else {
        return Self::new();
      };
      n
    }),
    parse_quote!(seven!()),
  ] {
    assert!(delegates(init));
  }
}

#[test]
fn a_conversion_helper_spells_the_constructors_error_lifetime() {
  // The error borrows for `'a`, carried by the sibling's pointer witness in the helper.
  let label = named("label", "&'a str");
  let flag = named("flag", "bool").with_ctor_role(
    CtorRole::new().with_conversion(Conversion::from(
      FnConversion::new(path("parse_flag"))
        .with_ty(ty("u8"))
        .with_fallible(true),
    )),
  );
  let generics: Generics = parse_quote!(<'a>);
  let s = model(vec![label, flag])
    .with_generics(generics)
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("try_new")).with_error(ty("&str")));

  let text = golden(
    "a_conversion_helper_spells_the_constructors_error_lifetime",
    &s,
  );
  assert!(text.contains("-> ::core::result::Result<bool, &'a str>"));
  assert!(text.contains("_: ::core::marker::PhantomData<*const &'a str>"));
  assert!(
    text.contains("pub fn try_new(label: &'a str, flag: u8) -> ::core::result::Result<Self, &str>")
  );
}

#[test]
fn a_conversion_helper_carries_an_extra_arguments_elided_lifetime() {
  // The extra argument's borrowed witness supplies the error's elided lifetime to the helper.
  let flag = named("flag", "bool").with_ctor_role(
    CtorRole::new().with_conversion(Conversion::from(
      FnConversion::new(path("parse_flag"))
        .with_ty(ty("u8"))
        .with_fallible(true),
    )),
  );
  let n = named("n", "usize")
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(src.len()))));
  let s = model(vec![flag, n]).with_defaults(no_getters()).with_ctor(
    CtorModel::new(ident("try_new"))
      .with_error(ty("&str"))
      .with_arg(CtorArg::new(ident("src"), ty("&str"))),
  );

  let text = golden("a_conversion_helper_names_a_lifetime_of_its_own", &s);
  assert!(text.contains("fn __vitrina_ctor_0_0("));
  assert!(text.contains("_: ::core::marker::PhantomData<*const &str>"));
  assert!(text.contains(") -> ::core::result::Result<bool, &str> {"));
  assert!(text.contains("Self::__vitrina_ctor_0_0(__vitrina_flag, ::core::marker::PhantomData)?"));
}

#[test]
fn a_conversion_witness_helper_allows_many_arguments_only_above_the_limit() {
  for (extra, needs_allow) in [(5, false), (6, true)] {
    let flag = named("flag", "bool").with_ctor_role(
      CtorRole::new().with_conversion(Conversion::from(
        FnConversion::new(path("parse_flag"))
          .with_ty(ty("u8"))
          .with_fallible(true),
      )),
    );
    let mut ctor = CtorModel::new(ident("try_new"))
      .with_error(ty("&str"))
      .with_arg(CtorArg::new(ident("_ctx"), ty("&str")));
    for idx in 0..extra {
      ctor = ctor.with_arg(CtorArg::new(ident(&format!("_marker{idx}")), ty("u8")));
    }
    let s = model(vec![flag])
      .with_defaults(no_getters())
      .with_ctor(ctor);
    let text = super::common::pretty(s.emit_item().unwrap());
    let helper = text
      .split("fn __vitrina_ctor_0_0(")
      .nth(1)
      .unwrap()
      .split(") ->")
      .next()
      .unwrap();
    assert_eq!(helper.matches("PhantomData<").count(), extra + 1);
    assert_eq!(
      text.contains("#[allow(clippy::too_many_arguments)]"),
      needs_allow,
      "{text}"
    );
  }
}

#[test]
fn a_conversion_helper_follows_the_gated_parameters() {
  // A borrowed parameter that may be absent carries the same gate on its helper witness.
  let fallible_flag = || {
    named("flag", "bool").with_ctor_role(
      CtorRole::new().with_conversion(Conversion::from(
        FnConversion::new(path("parse_flag"))
          .with_ty(ty("u8"))
          .with_fallible(true),
      )),
    )
  };
  let try_new = || CtorModel::new(ident("try_new")).with_error(ty("&str"));
  let generics: Generics = parse_quote!(<'a, 'b>);
  let gated_note = named("note", "&'b str").with_cfgs(vec![attr(quote!(#[cfg(feature = "note")]))]);
  let s = model(vec![named("label", "&'a str"), gated_note, fallible_flag()])
    .with_generics(generics.clone())
    .with_defaults(no_getters())
    .with_ctor(try_new());
  let text: String = super::common::pretty(s.emit_item().unwrap())
    .split_whitespace()
    .collect();
  assert!(text.contains("::core::result::Result<bool,&str>"));
  assert!(text.contains("PhantomData<*const&'astr>"));
  assert!(text.contains("#[cfg(feature=\"note\")]_:::core::marker::PhantomData<*const&'bstr>"));
  assert!(!text.contains("#[cfg(all("));

  // Two borrowed parameters that exclude each other keep their separate gated witnesses.
  let only = |name: &str, ty_text: &str, cfg: proc_macro2::TokenStream| {
    named(name, ty_text).with_cfgs(vec![attr(cfg)])
  };
  let s = model(vec![
    only("a", "&'a str", quote!(#[cfg(feature = "a")])),
    only("b", "&'b str", quote!(#[cfg(not(feature = "a"))])),
    fallible_flag(),
  ])
  .with_generics(generics)
  .with_defaults(no_getters())
  .with_ctor(try_new());
  let text: String = super::common::pretty(s.emit_item().unwrap())
    .split_whitespace()
    .collect();
  for part in [
    "#[cfg(feature=\"a\")]_:::core::marker::PhantomData<*const&'astr>",
    "#[cfg(not(feature=\"a\"))]_:::core::marker::PhantomData<*const&'bstr>",
    "->::core::result::Result<bool,&str>{",
  ] {
    assert!(text.contains(part), "{part}\n{text}");
  }
}

#[test]
fn ctor_helpers_carry_the_constructors_evaluation_attributes() {
  // An initialiser runs as it would in the constructor: `Location::caller()` sees the caller of
  // `new`, and a deprecated function is allowed where the constructor allows it.
  let at = named("at", "&'static ::core::panic::Location<'static>").with_ctor_role(
    CtorRole::new().with_init(Init::Value(parse_quote!(::core::panic::Location::caller()))),
  );
  let n = named("n", "u8")
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(old_seven()))));
  let attrs = vec![
    attr(quote!(#[track_caller])),
    attr(quote!(#[cfg_attr(all(), allow(deprecated))])),
  ];
  let s = model(vec![at, n])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")).with_common(CommonOptions::new().with_attrs(attrs)));
  let text = golden(
    "ctor_helpers_carry_the_constructors_evaluation_attributes",
    &s,
  );
  assert_eq!(text.matches("#[track_caller]").count(), 2);
  assert_eq!(
    text
      .matches("#[cfg_attr(all(), allow(deprecated))]")
      .count(),
    2
  );

  // A conversion's helper and a default's helper carry them too, an `expect` as an `allow`, and
  // nothing that is not about how an expression runs.
  let parsed = named("parsed", "u8").with_ctor_role(CtorRole::new().with_conversion(
    Conversion::from(FnConversion::new(path("parse")).with_ty(ty("&str"))),
  ));
  let seeded = named("seeded", "u8").with_default(FieldDefault::new(DefaultSource::Value(
    parse_quote!(seed()),
  )));
  let attrs = vec![
    attr(quote!(#[expect(clippy::cast_possible_truncation, reason = "the seed is small")])),
    attr(quote!(#[cfg_attr(feature = "trace", cfg_attr(debug_assertions, track_caller))])),
    attr(quote!(#[must_use])),
    attr(quote!(#[doc(alias = "make")])),
  ];
  let s = model(vec![parsed, seeded])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")).with_common(CommonOptions::new().with_attrs(attrs)));
  let text = super::common::pretty(s.emit_item().unwrap());
  let allow = "#[allow(clippy::cast_possible_truncation, reason = \"the seed is small\")]";
  let track = "#[cfg_attr(all(feature = \"trace\", debug_assertions), track_caller)]";
  assert_eq!(text.matches(allow).count(), 2, "{text}");
  assert_eq!(text.matches(track).count(), 2, "{text}");
  assert_eq!(text.matches("#[must_use]").count(), 1, "{text}");
  assert_eq!(text.matches("alias = \"make\"").count(), 1, "{text}");
}

#[test]
fn a_fallible_conversion_keeps_the_fields_coercion() {
  // A conversion that returns `&[u8; 4]` fills a field of `&[u8]`, at run time and in a
  // `const` constructor.
  let tag = named("tag", "&'static [u8]").with_ctor_role(
    CtorRole::new().with_conversion(Conversion::from(
      FnConversion::new(path("magic"))
        .with_ty(ty("u8"))
        .with_fallible(true),
    )),
  );
  let s = model(vec![tag])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("try_new")).with_error(ty("()")))
    .with_ctor(
      CtorModel::new(ident("try_make"))
        .with_common(constant())
        .with_error(ty("()")),
    );
  let text = golden("a_fallible_conversion_keeps_the_fields_coercion", &s);
  let conversion = "let __vitrina_value: &'static [u8] = magic(__vitrina_value)?;";
  assert!(text.contains(conversion));
  let impls = super::common::pretty(s.emit_impls().unwrap());
  assert!(impls.contains(conversion), "{impls}");
  assert_eq!(
    text
      .matches("::core::result::Result::Ok(__vitrina_value)\n")
      .count(),
    2
  );
}

#[test]
fn a_conversion_helper_reads_a_free_lifetime_inside_a_for_bound() {
  // `Box<dyn for<'b> Pair<'a, 'b>>` gives the error `'a`: `'b` is the binder's, and `'a` is free.
  let rule = named("rule", "Box<dyn for<'b> Pair<'a, 'b>>");
  let n = named("n", "u8").with_ctor_role(
    CtorRole::new().with_conversion(Conversion::from(
      FnConversion::new(path("check"))
        .with_ty(ty("u8"))
        .with_fallible(true),
    )),
  );
  let generics: Generics = parse_quote!(<'a>);
  let s = model(vec![rule, n])
    .with_generics(generics)
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("try_new")).with_error(ty("&str")));
  let text: String = super::common::pretty(s.emit_item().unwrap())
    .split_whitespace()
    .collect();
  assert!(
    text.contains("->::core::result::Result<u8,&'astr>{"),
    "{text}"
  );
  assert!(
    text.contains("PhantomData<*constBox<dynfor<'b>Pair<'a,'b>>>"),
    "{text}"
  );
}

#[test]
fn a_raw_lifetime_is_the_lifetime_it_names() {
  // `'r#a` is `'a`: `(&'a str, &'r#a str)` holds one lifetime, which the error takes, and a binder
  // `for<'r#b>` binds `'b`, leaving `'a` free.
  for rule_ty in ["(&'a str, &'r#a str)", "Box<dyn for<'r#b> Pair<'a, 'b>>"] {
    let rule = named("rule", rule_ty);
    let n = named("n", "u8").with_ctor_role(
      CtorRole::new().with_conversion(Conversion::from(
        FnConversion::new(path("check"))
          .with_ty(ty("u8"))
          .with_fallible(true),
      )),
    );
    let generics: Generics = parse_quote!(<'a>);
    let s = model(vec![rule, n])
      .with_generics(generics)
      .with_defaults(no_getters())
      .with_ctor(CtorModel::new(ident("try_new")).with_error(ty("&str")));
    let text: String = super::common::pretty(s.emit_item().unwrap())
      .split_whitespace()
      .collect();
    assert!(
      text.contains("->::core::result::Result<u8,&'astr>{"),
      "{rule_ty}: {text}"
    );
    assert!(text.contains("PhantomData<*const"), "{rule_ty}: {text}");
  }
}

#[test]
fn ctor_helpers_carry_target_features() {
  // An initialiser that needs the constructor's target feature runs where the feature is enabled,
  // and a helper with one takes `inline`, since rustc refuses it beside `inline(always)`.
  let n = named("n", "u8")
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(aes_seed()))));
  let attrs = vec![attr(quote!(#[target_feature(enable = "aes")]))];
  let s = model(vec![n])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")).with_common(CommonOptions::new().with_attrs(attrs)));
  let text = golden("ctor_helpers_carry_target_features", &s);
  assert_eq!(
    text.matches("#[target_feature(enable = \"aes\")]").count(),
    2
  );
  assert!(!text.contains("inline(always)"));

  // Under a `cfg_attr`, `inline(always)` stays where the feature is off.
  let n = named("n", "u8")
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(aes_seed()))));
  let attrs = vec![attr(
    quote!(#[cfg_attr(feature = "fast", target_feature(enable = "aes"))]),
  )];
  let s = model(vec![n])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")).with_common(CommonOptions::new().with_attrs(attrs)));
  let text = super::common::pretty(s.emit_item().unwrap());
  for part in [
    "#[cfg_attr(not(feature = \"fast\"), inline(always))]",
    "#[cfg_attr(feature = \"fast\", inline)]",
  ] {
    assert!(text.contains(part), "{part}\n{text}");
  }
  assert_eq!(
    text
      .matches("#[cfg_attr(feature = \"fast\", target_feature(enable = \"aes\"))]")
      .count(),
    2
  );
}

#[test]
fn a_conversion_helper_preserves_a_hidden_input_lifetime() {
  // When another parameter hides its lifetime in a path (`Input` for `Input<'a>`), the isolated
  // conversion helper carries a `PhantomData<*const Input>` witness so Rust resolves the same
  // elided error lifetime on the helper as on the constructor, including `&'_ str`.
  let n = named("n", "u8").with_ctor_role(
    CtorRole::new().with_conversion(Conversion::from(
      FnConversion::new(path("parse_n"))
        .with_ty(ty("u8"))
        .with_fallible(true),
    )),
  );
  let len = named("len", "usize").with_ctor_role(CtorRole::new().with_conversion(
    Conversion::from(FnConversion::new(path("input_len")).with_ty(ty("Input"))),
  ));
  let s = model(vec![n, len])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("try_new")).with_error(ty("&str")));
  let text = golden("a_conversion_helper_preserves_a_hidden_input_lifetime", &s);
  assert!(text.contains("_: ::core::marker::PhantomData<*const Input>,"));
  assert!(text.contains("n: Self::__vitrina_ctor_0_0(n, ::core::marker::PhantomData)?,"));

  // An explicit `&'_ str` error takes the lifetime of the named sibling witness.
  let label = named("label", "&'a str");
  let flag = named("flag", "bool").with_ctor_role(
    CtorRole::new().with_conversion(Conversion::from(
      FnConversion::new(path("parse_flag"))
        .with_ty(ty("u8"))
        .with_fallible(true),
    )),
  );
  let explicit_wildcard = model(vec![label, flag])
    .with_generics(parse_quote!(<'a>))
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("try_new")).with_error(ty("&'_ str")));
  let wc_text = super::common::pretty(explicit_wildcard.emit_item().unwrap());
  assert!(wc_text.contains("-> ::core::result::Result<bool, &'a str>"));
  assert!(wc_text.contains("_: ::core::marker::PhantomData<*const &'a str>"));
}

#[test]
fn a_conversion_helper_preserves_a_borrowed_impl_trait_witness() {
  // An opaque path stays in the constructor while `&impl Debug` and `(&str, impl Copy)` keep
  // their outer borrows through the existing witness path.
  let n = named("n", "u8").with_ctor_role(
    CtorRole::new().with_conversion(Conversion::from(
      FnConversion::new(path("parse_str"))
        .with_ty(ty("String"))
        .with_fallible(true),
    )),
  );
  let s = model(vec![n])
    .with_defaults(no_getters())
    .with_ctor(
      CtorModel::new(ident("try_new"))
        .with_error(ty("&str"))
        .with_arg(CtorArg::new(
          ident("_ctx"),
          ty("Ctx<impl ::core::marker::Copy>"),
        )),
    )
    .with_ctor(
      CtorModel::new(ident("try_ref"))
        .with_error(ty("&str"))
        .with_arg(CtorArg::new(ident("_ctx"), ty("&impl ::core::fmt::Debug"))),
    )
    .with_ctor(
      CtorModel::new(ident("try_tup"))
        .with_error(ty("&str"))
        .with_arg(CtorArg::new(
          ident("_ctx"),
          ty("(&str, impl ::core::marker::Copy)"),
        )),
    );
  let text = golden(
    "a_conversion_helper_preserves_a_borrowed_impl_trait_witness",
    &s,
  );
  assert!(text.contains("_ctx: Ctx<impl ::core::marker::Copy>,"));
  assert!(!text.contains("_: ::core::marker::PhantomData<*const Ctx<impl ::core::marker::Copy>>,"));
  assert!(text.contains("let __vitrina_witness_1 = ::vitrina::__private::witness(&_ctx);"));
  assert!(!text.contains("fn __vitrina_ctor_0_0("));
  assert!(text.contains("fn __vitrina_ctor_1_0("));
  assert!(text.contains("_: ::core::marker::PhantomData<*const &impl ::core::fmt::Debug>"));
  assert!(text.contains("fn __vitrina_ctor_2_0("));
  assert!(
    text.contains("_: ::core::marker::PhantomData<*const (&str, impl ::core::marker::Copy)>")
  );

  // When a third parameter activates the witness path alongside `&impl Debug` or `(&str, impl Copy)`,
  // the `impl Trait`-bearing parameter is kept in the witness list rather than dropped.
  for impl_ty in ["&impl ::core::fmt::Debug", "(&str, impl Copy)"] {
    let n = named("n", "u8").with_ctor_role(
      CtorRole::new().with_conversion(Conversion::from(
        FnConversion::new(path("parse_str"))
          .with_ty(ty("String"))
          .with_fallible(true),
      )),
    );
    let flag = named("flag", "u8");
    let multi = model(vec![n, flag]).with_defaults(no_getters()).with_ctor(
      CtorModel::new(ident("try_new"))
        .with_error(ty("&str"))
        .with_arg(CtorArg::new(ident("_ctx"), ty(impl_ty))),
    );
    let multi_text = super::common::pretty(multi.emit_item().unwrap());
    assert!(
      multi_text.contains(&format!(
        "_: ::core::marker::PhantomData<*const {impl_ty}>,"
      )),
      "{impl_ty}\n{multi_text}"
    );
    assert!(
      multi_text.contains("let __vitrina_witness_2 = ::vitrina::__private::witness(&_ctx);"),
      "{impl_ty}\n{multi_text}"
    );
  }
}

#[test]
fn a_conversion_helper_preserves_a_shadowed_primitive_witness() {
  // An unqualified primitive name (`bool`) may be shadowed by `type bool<'a> = &'a str`, so a
  // sibling parameter typed `bool` still supplies a `PhantomData<*const bool>` witness.
  let value = named("value", "u8").with_ctor_role(CtorRole::new().with_conversion(
    Conversion::from(FnConversion::new(path("parse_u8")).with_fallible(true)),
  ));
  let s = model(vec![value]).with_defaults(no_getters()).with_ctor(
    CtorModel::new(ident("try_new"))
      .with_error(ty("&str"))
      .with_arg(CtorArg::new(ident("_ctx"), ty("bool"))),
  );
  let text = golden(
    "a_conversion_helper_preserves_a_shadowed_primitive_witness",
    &s,
  );
  assert!(text.contains("_: ::core::marker::PhantomData<*const bool>,"));
  assert!(text.contains("value: Self::__vitrina_ctor_0_0(value, ::core::marker::PhantomData)?,"));
}

#[test]
fn const_try_new_allows_forbid_unused_mut() {
  // Neither the isolated conversion helper nor the outer const constructor emits `#[allow(unused_mut)]`
  // or `mut` bindings, so `attrs(forbid(unused_mut))` on a const fallible constructor compiles.
  let value = named("value", "u8").with_ctor_role(CtorRole::new().with_conversion(
    Conversion::from(FnConversion::new(path("check_u8")).with_fallible(true)),
  ));
  let s = model(vec![value]).with_defaults(no_getters()).with_ctor(
    CtorModel::new(ident("try_new"))
      .with_common(constant().with_attrs(vec![attr(quote!(#[forbid(unused_mut)]))]))
      .with_error(ty("CtorErr")),
  );
  let text = golden("const_try_new_allows_forbid_unused_mut", &s);
  assert_eq!(text.matches("#[forbid(unused_mut)]").count(), 2);
  assert!(!text.contains("unused_mut)\n"));
  assert!(!text.contains("mut __vitrina_"));
}

#[test]
fn ctor_witness_avoids_builder_collision_and_handles_macro_and_projection() {
  // 1. A field named `witness_1` beside `init(value = …)` binds `__vitrina_witness_1` in the
  //    builder, so the witness local for parameter 1 disambiguates to `__vitrina_witness_1_`.
  // 2. A parameter typed with a macro (`input!()`) stays in the public signature so an expansion
  //    to `&impl Debug` keeps its inferred type and lifetime.
  // 3. A projection parameter `T::Arg<Input<'_>>` with an explicit elided lifetime omits
  //    `where T::Arg<Input<'_>>: Sized`.
  let witness_1 = named("witness_1", "usize").with_ctor_role(
    CtorRole::new()
      .with_ctor(ident("try_new"))
      .with_conversion(Conversion::from(
        FnConversion::new(path("size_of_copy"))
          .with_ty(ty("impl ::core::marker::Copy"))
          .with_fallible(true),
      )),
  );
  let witness_1 = witness_1.with_ctor_role(
    CtorRole::new()
      .with_ctor(ident("try_macro"))
      .with_conversion(Conversion::from(
        FnConversion::new(path("check_usize")).with_fallible(true),
      )),
  );
  let witness_1 = witness_1.with_ctor_role(
    CtorRole::new()
      .with_ctor(ident("from_proj"))
      .with_conversion(Conversion::from(
        FnConversion::new(path("T::arg_len")).with_ty(ty("T::Arg<Input<'_>>")),
      )),
  );
  let fixed = named("fixed", "::core::marker::PhantomData<T>").with_ctor_role(
    CtorRole::new().with_init(Init::Value(parse_quote!(::core::marker::PhantomData))),
  );
  let s = model(vec![witness_1, fixed])
    .with_generics(parse_quote!(<T: Codec>))
    .with_defaults(no_getters())
    .with_ctor(
      CtorModel::new(ident("try_new"))
        .with_common(constant())
        .with_error(ty("&str"))
        .with_arg(CtorArg::new(
          ident("_src"),
          ty("&impl ::core::marker::Copy"),
        ))
        .with_arg(CtorArg::new(ident("_marker"), ty("u8"))),
    )
    .with_ctor(
      CtorModel::new(ident("try_macro"))
        .with_error(ty("&str"))
        .with_arg(CtorArg::new(ident("_src"), ty("input!()"))),
    )
    .with_ctor(CtorModel::new(ident("from_proj")));
  let text = golden(
    "ctor_witness_avoids_builder_collision_and_handles_macro_and_projection",
    &s,
  );
  assert!(text.contains("__vitrina_witness_1: impl ::core::marker::Copy,"));
  assert!(text.contains("let __vitrina_witness_1_ = ::vitrina::__private::witness(&_src);"));
  assert!(text.contains("_src: input!(),"));
  assert!(!text.contains("_: ::core::marker::PhantomData<*const input!()>,"));
  assert!(!text.contains("T::Arg<Input<'_>>:"));
  assert!(!text.contains("PointeeOf"));
  assert!(!text.contains("allow(dead_code)"));
}

#[test]
fn qualified_projection_inputs_keep_sized_bounds() {
  // 1. `<T as Source>::Arg`, supertrait projections (`<T as Super>::SuperArg`), raw/unqualified
  //    primitives (`T::Prim<::core::primitive::r#u8>`, `T::Prim<u8>`), const parameters
  //    (`T::Chunk<N>`), and nominal argument types not mentioned elsewhere on the item
  //    (`T::Prim<Input>`) all preserve plain `#form: ::core::marker::Sized`.
  // 2. Nested `impl Trait` inputs (`T::SizedArg<impl Copy>`) omit illegal `where` bounds (E0562).
  let conv =
    || Conversion::from(FnConversion::new(path("T::into_len")).with_ty(ty("<T as Source>::Arg")));
  let try_super_conv = || {
    Conversion::from(
      FnConversion::new(path("T::try_super_len"))
        .with_ty(ty("<T as Super>::SuperArg"))
        .with_fallible(true),
    )
  };
  let len = named("len", "usize")
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("from_extra"))
        .with_init(Init::Value(parse_quote!(T::len(&extra)))),
    )
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("from_conv"))
        .with_conversion(conv()),
    )
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("from_super"))
        .with_init(Init::Value(parse_quote!(T::super_len(&extra)))),
    )
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("from_prim"))
        .with_init(Init::Value(parse_quote!(T::prim_len(&extra)))),
    )
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("from_chunk"))
        .with_init(Init::Value(parse_quote!(T::chunk_len(&extra)))),
    )
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("try_from_super"))
        .with_conversion(try_super_conv()),
    )
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("from_opaque"))
        .with_init(Init::Value(parse_quote!(T::sized_len(&extra)))),
    )
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("from_u8"))
        .with_init(Init::Value(parse_quote!(T::prim_len(&extra)))),
    )
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("from_nominal"))
        .with_init(Init::Value(parse_quote!(T::nominal_len(&extra)))),
    )
    .with_families(Families::new().with_setters(vec![SetterSpec::new().with_conversion(conv())]));
  let marker = named("marker", "::core::marker::PhantomData<T>")
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("try_from_super"))
        .with_init(Init::Value(parse_quote!({
          let _ = source;
          ::core::marker::PhantomData
        }))),
    )
    .with_ctor_role(
      CtorRole::new().with_init(Init::Value(parse_quote!(::core::marker::PhantomData))),
    );
  let s = model(vec![len, marker])
    .with_generics(parse_quote!(<T: Source, const N: usize = 2>))
    .with_defaults(no_getters())
    .with_ctor(
      CtorModel::new(ident("from_extra"))
        .with_arg(CtorArg::new(ident("extra"), ty("<T as Source>::Arg"))),
    )
    .with_ctor(CtorModel::new(ident("from_conv")))
    .with_ctor(
      CtorModel::new(ident("from_super"))
        .with_arg(CtorArg::new(ident("extra"), ty("<T as Super>::SuperArg"))),
    )
    .with_ctor(CtorModel::new(ident("from_prim")).with_arg(CtorArg::new(
      ident("extra"),
      ty("T::Prim<::core::primitive::r#u8>"),
    )))
    .with_ctor(
      CtorModel::new(ident("from_chunk")).with_arg(CtorArg::new(ident("extra"), ty("T::Chunk<N>"))),
    )
    .with_ctor(
      CtorModel::new(ident("try_from_super"))
        .with_error(ty("&'_ ()"))
        .with_arg(CtorArg::new(ident("source"), ty("&()"))),
    )
    .with_ctor(
      CtorModel::new(ident("from_opaque"))
        .with_arg(CtorArg::new(ident("extra"), ty("T::SizedArg<impl Copy>"))),
    )
    .with_ctor(
      CtorModel::new(ident("from_u8")).with_arg(CtorArg::new(ident("extra"), ty("T::Prim<u8>"))),
    )
    .with_ctor(
      CtorModel::new(ident("from_nominal"))
        .with_arg(CtorArg::new(ident("extra"), ty("T::Prim<Input>"))),
    );
  let text = golden("qualified_projection_inputs_keep_sized_bounds", &s);
  assert!(!text.contains("PointeeOf"));
  assert_eq!(
    text
      .matches("<T as Source>::Arg: ::core::marker::Sized,")
      .count(),
    6
  );
  assert_eq!(
    text
      .matches("<T as Super>::SuperArg: ::core::marker::Sized,")
      .count(),
    5
  );
  assert_eq!(
    text
      .matches("T::Prim<::core::primitive::r#u8>: ::core::marker::Sized,")
      .count(),
    2
  );
  assert_eq!(
    text.matches("T::Chunk<N>: ::core::marker::Sized,").count(),
    2
  );
  assert_eq!(
    text.matches("T::Prim<u8>: ::core::marker::Sized,").count(),
    2
  );
  assert_eq!(
    text
      .matches("T::Prim<Input>: ::core::marker::Sized,")
      .count(),
    2
  );
  assert!(!text.contains("T::SizedArg<impl Copy>:"));
}

#[test]
fn constructor_projection_inputs_keep_equalities_and_evaluation_scope() {
  let basic_len = named("len", "usize").with_ctor_role(CtorRole::new().with_conversion(
    Conversion::from(FnConversion::new(path("len")).with_ty(ty("T::Arg<input!()>"))),
  ));
  let basic = model(vec![named("family", "T"), basic_len])
    .with_generics(parse_quote!(<T: Family<Arg<u8> = u8>>))
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")));
  let text = golden(
    "constructor_projection_inputs_keep_equalities_and_evaluation_scope",
    &basic,
  );
  assert!(text.contains("T::Arg<input!()>"));
  assert!(!text.contains("T::Arg<input!()>: ::core::marker::Sized"));

  let len = named("len", "usize")
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("new"))
        .with_conversion(Conversion::from(
          FnConversion::new(path("len")).with_ty(ty("T::Arg<input!()>")),
        )),
    )
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("try_new"))
        .with_conversion(Conversion::from(
          FnConversion::new(path("try_len"))
            .with_ty(ty("T::Arg<impl Copy>"))
            .with_fallible(true),
        )),
    );
  let side = named("side", "u8").with_default(
    FieldDefault::new(DefaultSource::Path(path("side_default"))).with_func(
      DefaultFnSpec::new().with_common(
        CommonOptions::new()
          .with_bounds(vec![parse_quote!(T: Family<Arg<u8> = u8>)])
          .with_attrs(vec![attr(quote!(#[cfg(test)]))]),
      ),
    ),
  );
  let marker = named("marker", "usize")
    .with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(0))))
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("try_new"))
        .with_init(Init::Value(parse_quote!({
          marker_event();
          ::core::mem::size_of_val(&extra)
        }))),
    );
  let model = model(vec![named("family", "T"), len, side, marker])
    .with_generics(parse_quote!(<T: Family<Arg<u8> = u8>>))
    .with_defaults(no_getters())
    .with_ctor(
      CtorModel::new(ident("new")).with_arg(CtorArg::new(ident("_extra"), ty("T::Arg<input!()>"))),
    )
    .with_ctor(
      CtorModel::new(ident("try_new"))
        .with_error(ty("&'static str"))
        .with_arg(CtorArg::new(ident("extra"), ty("T::Arg<input!()>"))),
    );
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let text: String = tokens.to_string().split_whitespace().collect();
    assert!(text.contains("T::Arg<input!()>"));
    assert!(text.contains("T::Arg<implCopy>"));
    assert!(text.contains("#[cfg(test)]"));
    assert!(text.contains("#[cfg(not(test))]"));
    assert!(!text.contains("T::Arg<input!()>:::core::marker::Sized"));
  }

  let gated = model.clone().with_generics(parse_quote!(<T: Family>));
  let equality: syn::WherePredicate = parse_quote!(T: Family<Arg<u8> = u8>);
  for tokens in [gated.emit_item().unwrap(), gated.emit_impls().unwrap()] {
    let file: syn::File = syn::parse2(tokens).unwrap();
    let mut enabled = false;
    let mut disabled = false;
    for method in impl_methods(&file) {
      if method.sig.ident != "new" {
        continue;
      }
      let attrs: String = method
        .attrs
        .iter()
        .map(|attr| attr.to_token_stream().to_string())
        .collect::<String>()
        .split_whitespace()
        .collect();
      let has_equality = method
        .sig
        .generics
        .where_clause
        .as_ref()
        .is_some_and(|clause| {
          clause
            .predicates
            .iter()
            .any(|predicate| predicate == &equality)
        });
      if attrs.contains("#[cfg(test)]") {
        assert!(has_equality);
        enabled = true;
      } else if attrs.contains("#[cfg(not(test))]") {
        assert!(!has_equality);
        disabled = true;
      }
    }
    assert!(enabled && disabled);
  }
}

#[test]
fn inline_constructors_capture_each_callee_with_its_field_type() {
  let data = named("data", "[u8; width()]")
    .with_cfgs(vec![attr(quote!(#[cfg(test)]))])
    .with_ctor_role(CtorRole::new().with_conversion(Conversion::from(
      FnConversion::new(path("bytes")).with_ty(ty("input!()")),
    )))
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("try_new"))
        .with_conversion(Conversion::from(
          FnConversion::new(path("checked"))
            .with_ty(ty("input!()"))
            .with_fallible(true),
        )),
    )
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("try_const"))
        .with_conversion(Conversion::from(
          FnConversion::new(path("checked"))
            .with_ty(ty("input!()"))
            .with_fallible(true),
        )),
    );
  let via_path = named("via_path", "[u16; other_width()]")
    .with_ctor_role(CtorRole::new().with_init(Init::Path(path("init_bytes"))));
  let via_default = named("via_default", "[u32; third_width()]").with_default(FieldDefault::new(
    DefaultSource::Path(path("default_bytes")),
  ));
  let tag =
    named("tag", "u8").with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(width))));
  let inline_model = model(vec![data, via_path, via_default, tag])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")).with_arg(CtorArg::new(ident("width"), ty("u8"))))
    .with_ctor(
      CtorModel::new(ident("try_new"))
        .with_error(ty("&'static str"))
        .with_arg(CtorArg::new(ident("width"), ty("u8"))),
    )
    .with_ctor(
      CtorModel::new(ident("try_const"))
        .with_common(constant())
        .with_error(ty("&'static str"))
        .with_arg(CtorArg::new(ident("width"), ty("u8"))),
    );
  for tokens in [
    inline_model.emit_item().unwrap(),
    inline_model.emit_impls().unwrap(),
  ] {
    let text: String = tokens.to_string().split_whitespace().collect();
    for index in 0..3 {
      assert!(
        text.contains(&format!(
          "$__vitrina_expr_{index}:expr,$__vitrina_ty_{index}:ty,"
        )),
        "{text}"
      );
      assert!(
        text.contains(&format!("let__vitrina_value:__vitrina_call_{index}!(ty)=")),
        "{text}"
      );
    }
    assert!(
      text.contains("#[cfg(test)]macro_rules!__vitrina_call_0"),
      "{text}"
    );
    assert!(
      text.contains(
        "bytes,[u8;width()],init_bytes,[u16;other_width()],default_bytes(),[u32;third_width()],"
      ),
      "{text}"
    );
    assert!(
      text.contains("let__vitrina_value:__vitrina_call_0!(ty)=match__vitrina_call_0!()"),
      "{text}"
    );
    assert!(
      text.contains("let__vitrina_value:__vitrina_call_1!(ty)=__vitrina_call_1!()()"),
      "{text}"
    );
    assert!(
      text.contains("let__vitrina_value:__vitrina_call_2!(ty)=__vitrina_call_2!()"),
      "{text}"
    );
  }

  let ordinary = named("data", "[u8; width()]").with_ctor_role(CtorRole::new().with_conversion(
    Conversion::from(FnConversion::new(path("bytes")).with_ty(ty("u8"))),
  ));
  let ordinary = model(vec![ordinary])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")));
  for tokens in [
    ordinary.emit_item().unwrap(),
    ordinary.emit_impls().unwrap(),
  ] {
    let text: String = tokens.to_string().split_whitespace().collect();
    assert!(text.contains("fn__vitrina_ctor_0_0("), "{text}");
    assert!(!text.contains("__vitrina_call_0"), "{text}");
  }
}

#[test]
fn opaque_projection_helpers_preserve_named_error_constraints() {
  for (error, carries_error) in [("&'a T", true), ("&T", false), ("err!('a, T)", false)] {
    let error = ty(error);
    let len =
      named("len", "usize").with_ctor_role(CtorRole::new().with_conversion(Conversion::from(
        FnConversion::new(path("width")).with_ty(ty("T::Arg<borrowed_input!('a, T)>")),
      )));
    let side = named("side", "u8").with_default(FieldDefault::new(DefaultSource::Value(
      parse_quote!(side()),
    )));
    let marker = named("marker", "::core::marker::PhantomData<(&'a (), T)>")
      .with_default(FieldDefault::new(DefaultSource::Default));
    let model = model(vec![len, side, marker])
      .with_generics(parse_quote!(<'a, T: Family>))
      .with_defaults(no_getters())
      .with_ctor(CtorModel::new(ident("try_new")).with_error(error.clone()));
    for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
      let text: String = tokens.to_string().split_whitespace().collect();
      let file: syn::File = syn::parse2(tokens).unwrap();
      let methods = impl_methods(&file);
      let ctor = methods
        .iter()
        .find(|method| method.sig.ident == "try_new")
        .unwrap();
      let output: syn::ReturnType = parse_quote!(-> ::core::result::Result<Self, #error>);
      assert_eq!(ctor.sig.output, output);
      let helper = methods
        .iter()
        .find(|method| method.sig.ident == "__vitrina_ctor_0_1")
        .unwrap();
      let expected: syn::ReturnType = if carries_error {
        parse_quote!(-> ::vitrina::__private::ValueWithError<u8, &'a T>)
      } else {
        parse_quote!(-> u8)
      };
      assert_eq!(helper.sig.output, expected);
      let error_witness: syn::Type = parse_quote!(::core::marker::PhantomData<*const #error>);
      let has_witness = helper
        .sig
        .inputs
        .iter()
        .any(|arg| matches!(arg, syn::FnArg::Typed(arg) if arg.ty.as_ref() == &error_witness));
      assert_eq!(has_witness, !carries_error);
      if !carries_error {
        assert!(
          matches!(helper.sig.inputs.last(), Some(syn::FnArg::Typed(arg)) if arg.ty.as_ref() == &error_witness)
        );
        assert!(
          text.contains("Self::__vitrina_ctor_0_1(::core::marker::PhantomData)"),
          "{text}"
        );
      }
    }
  }
}

#[test]
fn opaque_inputs_keep_the_original_signature_and_mixed_error_witness() {
  for input in [
    "Input<T, impl Copy>",
    "Input<T, input!()>",
    "input!()",
    "input!(T)",
  ] {
    let input = ty(input);
    let input_text: String = input
      .to_token_stream()
      .to_string()
      .split_whitespace()
      .collect();
    let len = named("len", "usize").with_ctor_role(CtorRole::new().with_conversion(
      Conversion::from(FnConversion::new(path("width")).with_ty(input.clone())),
    ));
    let pair = named("pair", "(Option<T>, &'a ())").with_default(FieldDefault::new(
      DefaultSource::Value(parse_quote!(make())),
    ));
    let seen = named("seen", "usize").with_ctor_role(
      CtorRole::new().with_init(Init::Value(parse_quote!(::core::mem::size_of_val(&extra)))),
    );
    let error: syn::Type = parse_quote!((&'a T, &str));
    let model = model(vec![len, pair, seen])
      .with_generics(parse_quote!(<'a, T: Family<Arg<u8> = u8>>))
      .with_defaults(no_getters())
      .with_ctor(
        CtorModel::new(ident("try_new"))
          .with_error(error.clone())
          .with_arg(CtorArg::new(ident("extra"), input.clone()))
          .with_arg(CtorArg::new(ident("text"), ty("&str"))),
      );
    for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
      let text: String = tokens.to_string().split_whitespace().collect();
      let file: syn::File = syn::parse2(tokens).unwrap();
      let methods = impl_methods(&file);
      let ctor = methods
        .iter()
        .find(|method| method.sig.ident == "try_new")
        .unwrap();
      let matching_inputs = ctor
        .sig
        .inputs
        .iter()
        .filter(|arg| matches!(arg, syn::FnArg::Typed(arg) if arg.ty.as_ref() == &input))
        .count();
      assert_eq!(matching_inputs, 2);
      let output: syn::ReturnType = parse_quote!(-> ::core::result::Result<Self, #error>);
      assert_eq!(ctor.sig.output, output);
      for method in &methods {
        if method.sig.ident != "try_new" {
          let sig: String = method
            .sig
            .to_token_stream()
            .to_string()
            .split_whitespace()
            .collect();
          assert!(!sig.contains(&input_text), "{sig}");
        }
      }
      let helper = methods
        .iter()
        .find(|method| method.sig.ident == "__vitrina_ctor_0_1")
        .unwrap();
      let helper_output: syn::ReturnType = parse_quote!(
        -> ::vitrina::__private::ValueWithError<(Option<T>, &'a ()), #error>
      );
      assert_eq!(helper.sig.output, helper_output);
      let args: String = helper
        .sig
        .inputs
        .to_token_stream()
        .to_string()
        .split_whitespace()
        .collect();
      assert!(args.contains("PhantomData<*const&str>"), "{args}");
      let error_witness: syn::Type = parse_quote!(::core::marker::PhantomData<*const #error>);
      assert!(
        !helper.sig.inputs.iter().any(|arg| {
          matches!(arg, syn::FnArg::Typed(arg) if arg.ty.as_ref() == &error_witness)
        })
      );
      assert!(
        text.contains("Self::__vitrina_ctor_0_1(::core::marker::PhantomData)"),
        "{text}"
      );
    }
  }
}

#[test]
fn non_generic_constructor_keeps_opaque_inputs_in_its_public_signature() {
  for input in [
    "Input<impl Copy>",
    "Input<input!()>",
    "input!()",
    "input!(Self)",
  ] {
    let input = ty(input);
    let input_text: String = input
      .to_token_stream()
      .to_string()
      .split_whitespace()
      .collect();
    let len = named("len", "usize").with_ctor_role(CtorRole::new().with_conversion(
      Conversion::from(FnConversion::new(path("width")).with_ty(input.clone())),
    ));
    let seen = named("seen", "usize").with_ctor_role(
      CtorRole::new().with_init(Init::Value(parse_quote!(::core::mem::size_of_val(&extra)))),
    );
    let bound: syn::WherePredicate = parse_quote!(Self: Family<Arg<u8> = u8>);
    let model = model(vec![len, seen])
      .with_defaults(no_getters())
      .with_ctor(
        CtorModel::new(ident("new"))
          .with_common(CommonOptions::new().with_bounds(vec![bound.clone()]))
          .with_arg(CtorArg::new(ident("extra"), input.clone())),
      );
    for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
      let file: syn::File = syn::parse2(tokens).unwrap();
      let methods = impl_methods(&file);
      let ctor = methods
        .iter()
        .find(|method| method.sig.ident == "new")
        .unwrap();
      assert_eq!(
        ctor
          .sig
          .inputs
          .iter()
          .filter(|arg| { matches!(arg, syn::FnArg::Typed(arg) if arg.ty.as_ref() == &input) })
          .count(),
        2
      );
      assert!(
        ctor
          .sig
          .generics
          .where_clause
          .as_ref()
          .unwrap()
          .predicates
          .iter()
          .any(|p| p == &bound)
      );
      for method in &methods {
        if method.sig.ident != "new" {
          let sig: String = method
            .sig
            .to_token_stream()
            .to_string()
            .split_whitespace()
            .collect();
          assert!(!sig.contains(&input_text), "{sig}");
        }
      }
    }
  }
}

#[test]
fn opaque_inputs_keep_one_visible_named_error_lifetime() {
  for (input, lifetime) in [
    ("&'a Option<impl Copy>", "'a"),
    ("&'a mut Option<impl Copy>", "'a"),
    ("Tag<'a, impl Copy>", "'a"),
    ("&'r#a Option<input!()>", "'r#a"),
    ("&'static Option<impl Copy>", "'static"),
  ] {
    let input = ty(input);
    let lifetime: syn::Lifetime = syn::parse_str(lifetime).unwrap();
    for error in [ty("&T"), ty("failure!(T)")] {
      let pair = named("pair", "(Option<T>, &'a ())").with_default(FieldDefault::new(
        DefaultSource::Value(parse_quote!(make())),
      ));
      let model = model(vec![pair])
        .with_generics(parse_quote!(<'a, T>))
        .with_defaults(no_getters())
        .with_ctor(
          CtorModel::new(ident("try_new"))
            .with_error(error.clone())
            .with_arg(CtorArg::new(ident("_source"), input.clone())),
        );
      for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
        let text: String = tokens.to_string().split_whitespace().collect();
        let file: syn::File = syn::parse2(tokens).unwrap();
        let methods = impl_methods(&file);
        let ctor = methods
          .iter()
          .find(|method| method.sig.ident == "try_new")
          .unwrap();
        assert!(
          ctor
            .sig
            .inputs
            .iter()
            .any(|arg| matches!(arg, syn::FnArg::Typed(arg) if arg.ty.as_ref() == &input))
        );
        let helper = methods
          .iter()
          .find(|method| method.sig.ident == "__vitrina_ctor_0_0")
          .unwrap();
        let resolved: syn::Type = if matches!(error, syn::Type::Reference(_)) {
          parse_quote!(&#lifetime T)
        } else {
          error.clone()
        };
        let expected: syn::ReturnType = parse_quote!(
          -> ::vitrina::__private::ValueWithError<(Option<T>, &'a ()), #resolved>
        );
        assert_eq!(helper.sig.output, expected);
        let witness: syn::Type = parse_quote!(::core::marker::PhantomData<*const &#lifetime ()>);
        assert_eq!(helper.sig.inputs.len(), 1);
        assert!(
          matches!(helper.sig.inputs.first(), Some(syn::FnArg::Typed(arg)) if arg.ty.as_ref() == &witness)
        );
        assert!(
          text.contains("Self::__vitrina_ctor_0_0(::core::marker::PhantomData)"),
          "{text}"
        );
      }
    }
  }
}

#[test]
fn opaque_inputs_with_ambiguous_lifetimes_keep_the_existing_fallback() {
  for input in ["&'a Tag<'b, impl Copy>", "&'_ Option<impl Copy>"] {
    let pair = named("pair", "(Option<T>, &'a ())").with_default(FieldDefault::new(
      DefaultSource::Value(parse_quote!(make())),
    ));
    let marker = named("marker", "::core::marker::PhantomData<&'b ()>")
      .with_default(FieldDefault::new(DefaultSource::Default));
    let model = model(vec![pair, marker])
      .with_generics(parse_quote!(<'a, 'b, T>))
      .with_defaults(no_getters())
      .with_ctor(
        CtorModel::new(ident("try_new"))
          .with_error(ty("failure!(T)"))
          .with_arg(CtorArg::new(ident("_source"), ty(input))),
      );
    for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
      let file: syn::File = syn::parse2(tokens).unwrap();
      let methods = impl_methods(&file);
      let helper = methods
        .iter()
        .find(|method| method.sig.ident == "__vitrina_ctor_0_0")
        .unwrap();
      let output: syn::ReturnType = parse_quote!(-> (Option<T>, &'a ()));
      assert_eq!(helper.sig.output, output);
      let error: syn::Type = parse_quote!(::core::marker::PhantomData<*const failure!(T)>);
      assert_eq!(helper.sig.inputs.len(), 1);
      assert!(
        matches!(helper.sig.inputs.first(), Some(syn::FnArg::Typed(arg)) if arg.ty.as_ref() == &error)
      );
    }
  }
}

#[test]
fn complementary_opaque_and_plain_borrows_share_one_error_helper() {
  let opaque = named("opaque", "usize")
    .with_cfgs(vec![attr(quote!(#[cfg(test)]))])
    .with_ctor_role(CtorRole::new().with_conversion(Conversion::from(
      FnConversion::new(path("width")).with_ty(ty("&'a Option<impl Copy>")),
    )));
  let plain = named("plain", "usize")
    .with_cfgs(vec![attr(quote!(#[cfg(not(test))]))])
    .with_ctor_role(CtorRole::new().with_conversion(Conversion::from(
      FnConversion::new(path("width")).with_ty(ty("&'a str")),
    )));
  let pair = named("pair", "(Option<T>, &'a ())").with_default(FieldDefault::new(
    DefaultSource::Value(parse_quote!(make())),
  ));
  let model = model(vec![opaque, plain, pair])
    .with_generics(parse_quote!(<'a, T>))
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("try_new")).with_error(ty("&T")));
  let lifetime: syn::Type = parse_quote!(::core::marker::PhantomData<*const &'a ()>);
  let ordinary: syn::Type = parse_quote!(::core::marker::PhantomData<*const &'a str>);
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let text: String = tokens.to_string().split_whitespace().collect();
    let file: syn::File = syn::parse2(tokens).unwrap();
    let helpers: Vec<_> = impl_methods(&file)
      .into_iter()
      .filter(|method| method.sig.ident == "__vitrina_ctor_0_2")
      .collect();
    assert_eq!(helpers.len(), 1);
    let helper = helpers[0];
    let output: syn::ReturnType = parse_quote!(
      -> ::vitrina::__private::ValueWithError<(Option<T>, &'a ()), &T>
    );
    assert_eq!(helper.sig.output, output);
    for (cfg, expected) in [
      (attr(quote!(#[cfg(test)])), &lifetime),
      (attr(quote!(#[cfg(not(test))])), &ordinary),
    ] {
      assert!(helper.sig.inputs.iter().any(|arg| {
        matches!(arg, syn::FnArg::Typed(arg) if arg.ty.as_ref() == expected && arg.attrs.contains(&cfg))
      }));
    }
    assert!(text.contains("Self::__vitrina_ctor_0_2(#[cfg(test)]::core::marker::PhantomData,#[cfg(not(test))]::core::marker::PhantomData)"), "{text}");
  }
}

#[test]
fn tuple_groups_retained_lifetimes_with_their_original_input() {
  let pair = named("pair", "(Option<T>, &'a ())").with_default(FieldDefault::new(
    DefaultSource::Value(parse_quote!(make())),
  ));
  let model = model(vec![pair])
    .with_generics(parse_quote!(<'a, T>))
    .with_defaults(no_getters())
    .with_ctor(
      CtorModel::new(ident("try_new"))
        .with_error(ty("failure!(T)"))
        .with_arg(CtorArg::new(
          ident("_source"),
          ty("(&'a T, &'a Option<impl Copy>)"),
        )),
    );
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let file: syn::File = syn::parse2(tokens).unwrap();
    let methods = impl_methods(&file);
    let helper = methods
      .iter()
      .find(|method| method.sig.ident == "__vitrina_ctor_0_0")
      .unwrap();
    let output: syn::ReturnType = parse_quote!(
      -> ::vitrina::__private::ValueWithError<(Option<T>, &'a ()), failure!(T)>
    );
    assert_eq!(helper.sig.output, output);
    let expected: syn::Type = parse_quote!((
      ::core::marker::PhantomData<*const &'a T>,
      ::core::marker::PhantomData<*const &'a ()>,
    ));
    assert_eq!(helper.sig.inputs.len(), 1);
    assert!(
      matches!(helper.sig.inputs.first(), Some(syn::FnArg::Typed(arg)) if arg.ty.as_ref() == &expected)
    );
  }
}

#[test]
fn cfg_borrow_selects_the_default_helper_error_witness() {
  let ctx = named("ctx", "&'a str").with_cfgs(vec![attr(quote!(#[cfg(test)]))]);
  let pair = named("pair", "(Option<T>, &'a ())").with_default(FieldDefault::new(
    DefaultSource::Value(parse_quote!(make())),
  ));
  let model = model(vec![ctx, pair])
    .with_generics(parse_quote!(<'a, T: Family>))
    .with_defaults(no_getters())
    .with_ctor(
      CtorModel::new(ident("try_new"))
        .with_error(ty("&T"))
        .with_arg(CtorArg::new(
          ident("_tag"),
          ty("T::Arg<borrowed_input!('a, T)>"),
        )),
    );
  let ordinary: syn::Type = parse_quote!(::core::marker::PhantomData<*const &'a str>);
  let error: syn::Type = parse_quote!(::core::marker::PhantomData<*const &T>);
  let active_cfg = attr(quote!(#[cfg(not(not(test)))]));
  let fallback_cfg = attr(quote!(#[cfg(not(test))]));
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let text: String = tokens.to_string().split_whitespace().collect();
    let file: syn::File = syn::parse2(tokens).unwrap();
    let methods = impl_methods(&file);
    let ctor = methods
      .iter()
      .find(|method| method.sig.ident == "try_new")
      .unwrap();
    let output: syn::ReturnType = parse_quote!(-> ::core::result::Result<Self, &T>);
    assert_eq!(ctor.sig.output, output);
    for (cfg, active) in [(&active_cfg, true), (&fallback_cfg, false)] {
      let matching: Vec<_> = methods
        .iter()
        .filter(|method| method.sig.ident == "__vitrina_ctor_0_1" && method.attrs.contains(cfg))
        .collect();
      assert_eq!(matching.len(), 1);
      let helper = matching[0];
      let has_arg = |ty: &syn::Type| {
        helper
          .sig
          .inputs
          .iter()
          .any(|arg| matches!(arg, syn::FnArg::Typed(arg) if arg.ty.as_ref() == ty))
      };
      if active {
        let expected: syn::ReturnType = parse_quote!(
          -> ::vitrina::__private::ValueWithError<(Option<T>, &'a ()), &T>
        );
        assert_eq!(helper.sig.output, expected);
        assert!(has_arg(&ordinary));
        assert!(!has_arg(&error));
      } else {
        let expected: syn::ReturnType = parse_quote!(-> (Option<T>, &'a ()));
        assert_eq!(helper.sig.output, expected);
        assert!(has_arg(&error));
      }
    }
    assert!(text.contains("Self::__vitrina_ctor_0_1(#[cfg(test)]::core::marker::PhantomData,#[cfg(not(test))]::core::marker::PhantomData)"), "{text}");
  }
}

#[test]
fn mixed_tuple_inputs_preserve_visible_borrows_without_repeating_opaque_types() {
  let witness: syn::Type = parse_quote!(::core::marker::PhantomData<*const &'a T>);
  for input in [
    "(&'a T, Option<impl Copy>)",
    "(&'a T, Option<copied!()>)",
    "((u8, (&'a T, Option<impl Copy>)), u16)",
    "(&'a T, T::Arg<copied!()>)",
  ] {
    let input = ty(input);
    let pair = named("pair", "(Option<T>, &'a ())").with_default(FieldDefault::new(
      DefaultSource::Value(parse_quote!(make())),
    ));
    let model = model(vec![pair])
      .with_generics(parse_quote!(<'a, T: Family>))
      .with_defaults(no_getters())
      .with_ctor(
        CtorModel::new(ident("new")).with_arg(CtorArg::new(ident("_source"), input.clone())),
      );
    for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
      let file: syn::File = syn::parse2(tokens).unwrap();
      let methods = impl_methods(&file);
      let ctor = methods
        .iter()
        .find(|method| method.sig.ident == "new")
        .unwrap();
      assert!(
        ctor
          .sig
          .inputs
          .iter()
          .any(|arg| matches!(arg, syn::FnArg::Typed(arg) if arg.ty.as_ref() == &input))
      );
      let helper = methods
        .iter()
        .find(|method| method.sig.ident == "__vitrina_ctor_0_0")
        .unwrap();
      assert!(
        helper
          .sig
          .inputs
          .iter()
          .any(|arg| matches!(arg, syn::FnArg::Typed(arg) if arg.ty.as_ref() == &witness))
      );
      let sig: String = helper
        .sig
        .to_token_stream()
        .to_string()
        .split_whitespace()
        .collect();
      assert!(!sig.contains("implCopy"), "{sig}");
      assert!(!sig.contains("copied!"), "{sig}");
    }
  }

  let pair = named("pair", "(Option<T>, &'a ())").with_default(FieldDefault::new(
    DefaultSource::Value(parse_quote!(make())),
  ));
  let grouped_model = model(vec![named("witness_1_1", "::core::primitive::u8"), pair])
    .with_generics(parse_quote!(<'a, T>))
    .with_defaults(no_getters())
    .with_ctor(
      CtorModel::new(ident("try_new"))
        .with_error(ty("failure!(T)"))
        .with_arg(CtorArg::new(
          ident("_source"),
          ty("((&'a T, &'a impl Copy), (&'a impl Copy, Option<impl Copy>))"),
        )),
    );
  for tokens in [
    grouped_model.emit_item().unwrap(),
    grouped_model.emit_impls().unwrap(),
  ] {
    let text: String = tokens.to_string().split_whitespace().collect();
    let first = text
      .find("let__vitrina_witness_1_1_=::vitrina::__private::witness(&_source.0.1);")
      .unwrap();
    let second = text
      .find("let__vitrina_witness_1_2=::vitrina::__private::witness(&_source.1.0);")
      .unwrap();
    assert!(first < second);
    let file: syn::File = syn::parse2(tokens).unwrap();
    let methods = impl_methods(&file);
    let helper = methods
      .iter()
      .find(|method| method.sig.ident == "__vitrina_ctor_0_1")
      .unwrap();
    let expected: syn::ReturnType = parse_quote!(
      -> ::vitrina::__private::ValueWithError<(Option<T>, &'a ()), failure!(T)>
    );
    assert_eq!(helper.sig.output, expected);
    assert_eq!(helper.sig.inputs.len(), 1);
    let Some(syn::FnArg::Typed(input)) = helper.sig.inputs.first() else {
      panic!("expected grouped witnesses");
    };
    let syn::Type::Tuple(grouped) = input.ty.as_ref() else {
      panic!("expected grouped witnesses");
    };
    let borrowed: syn::Type = parse_quote!(::core::marker::PhantomData<*const &'a impl Copy>);
    assert_eq!(grouped.elems.len(), 3);
    assert_eq!(grouped.elems.iter().next(), Some(&witness));
    assert!(grouped.elems.iter().skip(1).all(|ty| ty == &borrowed));
    let sig: String = helper
      .sig
      .to_token_stream()
      .to_string()
      .split_whitespace()
      .collect();
    assert!(sig.contains("PhantomData<*const&'aT>"), "{sig}");
    assert!(!sig.contains("Option<implCopy>"), "{sig}");
  }

  let input = ty("(&'a T, Option<impl Copy>)");
  let source = named("source", "usize")
    .with_cfgs(vec![attr(quote!(#[cfg(test)]))])
    .with_ctor_role(CtorRole::new().with_conversion(Conversion::from(
      FnConversion::new(path("width")).with_ty(input),
    )));
  let pair = named("pair", "(Option<T>, &'a ())").with_default(FieldDefault::new(
    DefaultSource::Value(parse_quote!(make())),
  ));
  let model = model(vec![source, pair])
    .with_generics(parse_quote!(<'a, T>))
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")));
  let cfg = attr(quote!(#[cfg(test)]));
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let text: String = tokens.to_string().split_whitespace().collect();
    let file: syn::File = syn::parse2(tokens).unwrap();
    let methods = impl_methods(&file);
    let helper = methods
      .iter()
      .find(|method| method.sig.ident == "__vitrina_ctor_0_1")
      .unwrap();
    assert!(helper.sig.inputs.iter().any(|arg| {
      matches!(arg, syn::FnArg::Typed(arg) if arg.ty.as_ref() == &witness && arg.attrs.contains(&cfg))
    }));
    assert!(
      text.contains("Self::__vitrina_ctor_0_1(#[cfg(test)]::core::marker::PhantomData)"),
      "{text}"
    );
  }
}

#[test]
fn borrowed_opaque_inputs_keep_visible_type_skeletons() {
  fn each(model: &StructModel, check: impl Fn(&syn::File, &str)) {
    for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
      let text: String = tokens.to_string().split_whitespace().collect();
      let file: syn::File = syn::parse2(tokens).unwrap();
      check(&file, &text);
    }
  }
  fn helper(file: &syn::File, index: usize) -> &syn::ImplItemFn {
    let name = format!("__vitrina_ctor_0_{index}");
    impl_methods(file)
      .into_iter()
      .find(|method| method.sig.ident == name)
      .unwrap()
  }
  fn has_input(sig: &syn::Signature, ty: &syn::Type) -> bool {
    sig
      .inputs
      .iter()
      .any(|arg| matches!(arg, syn::FnArg::Typed(arg) if arg.ty.as_ref() == ty))
  }
  fn check(input: syn::Type, visible: syn::Type) {
    let pair = named("pair", "(Option<T>, &'a ())").with_default(FieldDefault::new(
      DefaultSource::Value(parse_quote!(make())),
    ));
    let model = model(vec![pair])
      .with_generics(parse_quote!(<'a, T>))
      .with_defaults(no_getters())
      .with_ctor(
        CtorModel::new(ident("new")).with_arg(CtorArg::new(ident("_source"), input.clone())),
      );
    let witness: syn::Type = parse_quote!(::core::marker::PhantomData<*const #visible>);
    let expected: String = witness
      .to_token_stream()
      .to_string()
      .split_whitespace()
      .collect();
    each(&model, |file, _| {
      let ctor = impl_methods(file)
        .into_iter()
        .find(|method| method.sig.ident == "new")
        .unwrap();
      assert!(has_input(&ctor.sig, &input));
      let helper = helper(file, 0);
      let args: String = helper
        .sig
        .inputs
        .to_token_stream()
        .to_string()
        .split_whitespace()
        .collect();
      assert!(args.contains(&expected), "{args}");
      for opaque in ["implCopy", "copied!", "opaque!", "Unknown<"] {
        assert!(!args.contains(opaque), "{args}");
      }
    });
  }

  for (input, visible) in [
    ("&'a (&'a T, Option<impl Copy>)", "&'a (&'a T, ())"),
    ("&'a (T, Option<impl Copy>)", "&'a (T, ())"),
    ("&(&'a T, Option<copied!()>)", "&(&'a T, ())"),
    ("&'a [(&'a T, Option<impl Copy>)]", "&'a [(&'a T, ())]"),
    ("&'a [(T, Option<copied!()>); 2]", "&'a [(T, ()); 2]"),
    ("*const (&'a T, Option<impl Copy>)", "*const (&'a T, ())"),
    ("&'a (Unknown<impl Copy>, T)", "&'a ((), T)"),
    ("&'a (opaque!(), T)", "&'a ((), T)"),
  ] {
    check(ty(input), ty(visible));
  }
  let grouped = proc_macro2::Group::new(
    proc_macro2::Delimiter::None,
    ty("&'a (T, Option<impl Copy>)").to_token_stream(),
  );
  check(
    syn::parse2(proc_macro2::TokenTree::Group(grouped).into()).unwrap(),
    ty("&'a (T, ())"),
  );

  let pair = named("pair", "(Option<T>, &'long ())").with_default(FieldDefault::new(
    DefaultSource::Value(parse_quote!(make())),
  ));
  let marker = named("marker", "::core::marker::PhantomData<&'short ()>")
    .with_default(FieldDefault::new(DefaultSource::Default));
  let input = ty("&'short mut (&'long T, Option<copied!()>)");
  let distinct_model = model(vec![pair, marker])
    .with_generics(parse_quote!(<'short, 'long, T>))
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")).with_arg(CtorArg::new(ident("_source"), input)));
  let witness: syn::Type =
    parse_quote!(::core::marker::PhantomData<*const &'short mut (&'long T, ())>);
  each(&distinct_model, |file, _| {
    assert!(has_input(&helper(file, 0).sig, &witness))
  });

  let marker = named(
    "marker",
    "::core::marker::PhantomData<(&'short (), &'long ())>",
  )
  .with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(
    chain::<'short, 'long>()
  ))));
  let nested_model = model(vec![marker])
    .with_generics(parse_quote!(<'short, 'long>))
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")).with_arg(CtorArg::new(
      ident("_source"),
      ty("&'short &'long Option<impl Copy>"),
    )));
  let witness: syn::Type = parse_quote!(::core::marker::PhantomData<*const &'short &'long ()>);
  each(&nested_model, |file, _| {
    assert!(has_input(&helper(file, 0).sig, &witness))
  });

  let pair = named("pair", "(Option<T>, &'a ())").with_default(FieldDefault::new(
    DefaultSource::Value(parse_quote!(make())),
  ));
  let marker = named("marker", "::core::marker::PhantomData<U>")
    .with_default(FieldDefault::new(DefaultSource::Default));
  let input = ty("(&'a (T, Option<impl Copy>), &'a (T, Option<copied!()>), U)");
  let siblings_model = model(vec![pair, marker])
    .with_generics(parse_quote!(<'a, T, U>))
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")).with_arg(CtorArg::new(ident("_source"), input)));
  let witness: syn::Type = parse_quote!(::core::marker::PhantomData<*const &'a (T, ())>);
  each(&siblings_model, |file, _| {
    let helper = helper(file, 0);
    assert_eq!(helper.sig.inputs.len(), 1);
    let Some(syn::FnArg::Typed(input)) = helper.sig.inputs.first() else {
      panic!("expected grouped witnesses")
    };
    let syn::Type::Tuple(grouped) = input.ty.as_ref() else {
      panic!("expected grouped witnesses")
    };
    assert_eq!(grouped.elems.len(), 2);
    assert!(grouped.elems.iter().all(|ty| ty == &witness));
    let sig: String = helper
      .sig
      .to_token_stream()
      .to_string()
      .split_whitespace()
      .collect();
    assert!(!sig.contains("U:'a"), "{sig}");
    assert!(!sig.contains("copied!"), "{sig}");
  });

  let input = ty("&'a (T, Option<impl Copy>)");
  let source = named("source", "usize")
    .with_cfgs(vec![attr(quote!(#[cfg(test)]))])
    .with_ctor_role(CtorRole::new().with_conversion(Conversion::from(
      FnConversion::new(path("width")).with_ty(input),
    )));
  let pair = named("pair", "(Option<T>, &'a ())").with_default(FieldDefault::new(
    DefaultSource::Value(parse_quote!(make())),
  ));
  let cfg_model = model(vec![source, pair])
    .with_generics(parse_quote!(<'a, T>))
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")));
  let cfg = attr(quote!(#[cfg(test)]));
  each(&cfg_model, |file, text| {
    let helper = helper(file, 1);
    assert!(helper.sig.inputs.iter().any(|arg| {
      matches!(arg, syn::FnArg::Typed(arg) if arg.ty.as_ref() == &witness && arg.attrs.contains(&cfg))
    }));
    assert!(
      text.contains("Self::__vitrina_ctor_0_1(#[cfg(test)]::core::marker::PhantomData)"),
      "{text}"
    );
  });

  for (input, named_lifetime) in [
    ("*const (T, Tag<'a, impl Copy>)", true),
    ("*const (T, hidden!())", false),
  ] {
    let pair = named("pair", "(Option<T>, &'a ())").with_default(FieldDefault::new(
      DefaultSource::Value(parse_quote!(make())),
    ));
    let model = model(vec![pair])
      .with_generics(parse_quote!(<'a, T>))
      .with_defaults(no_getters())
      .with_ctor(
        CtorModel::new(ident("try_new"))
          .with_error(ty("failure!(T)"))
          .with_arg(CtorArg::new(ident("_source"), ty(input))),
      );
    each(&model, |file, _| {
      let helper = helper(file, 0);
      let shape: syn::Type = parse_quote!(::core::marker::PhantomData<*const *const (T, ())>);
      if named_lifetime {
        let expected: syn::ReturnType = parse_quote!(
          -> ::vitrina::__private::ValueWithError<(Option<T>, &'a ()), failure!(T)>
        );
        assert_eq!(helper.sig.output, expected);
        assert_eq!(helper.sig.inputs.len(), 1);
        let Some(syn::FnArg::Typed(arg)) = helper.sig.inputs.first() else {
          panic!("missing grouped witnesses")
        };
        let syn::Type::Tuple(grouped) = arg.ty.as_ref() else {
          panic!("missing grouped witnesses")
        };
        let lifetime: syn::Type = parse_quote!(::core::marker::PhantomData<*const &'a ()>);
        assert_eq!(grouped.elems.len(), 2);
        assert_eq!(grouped.elems.iter().next(), Some(&shape));
        assert_eq!(grouped.elems.iter().nth(1), Some(&lifetime));
      } else {
        let expected: syn::ReturnType = parse_quote!(-> (Option<T>, &'a ()));
        let error: syn::Type = parse_quote!(::core::marker::PhantomData<*const failure!(T)>);
        assert_eq!(helper.sig.output, expected);
        assert!(has_input(&helper.sig, &shape));
        assert!(has_input(&helper.sig, &error));
      }
      let sig: String = helper
        .sig
        .to_token_stream()
        .to_string()
        .split_whitespace()
        .collect();
      assert!(!sig.contains("Tag<"), "{sig}");
      assert!(!sig.contains("hidden!"), "{sig}");
    });
  }
}

#[test]
fn ctor_init_value_preserves_macro_hygiene() {
  // `init(value = x)` on field `x` keeps the caller's expression token (`x: { x }`) rather than
  // reducing to field shorthand (`x`), so macro-defined fields do not capture a module item `x`.
  let x = named("x", "fn() -> u8")
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(x))));
  let s = model(vec![x])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")).with_arg(CtorArg::new(ident("x"), ty("fn() -> u8"))));
  let text = golden("ctor_init_value_preserves_macro_hygiene", &s);
  assert!(text.contains("Self { x: { x } }"));
}

#[test]
fn ctor_helper_preserves_macro_error_and_hrtb_hidden_lifetime() {
  // 1. A macro-produced error (`err!('_)`) cannot be inspected before expansion, so the isolated
  //    conversion helper retains lifetime-bearing inputs (`&str`) via phantom witnesses.
  // 2. A higher-ranked trait bound (`*const dyn for<'a> Op<'a, Input>`) inspects nested type
  //    arguments for hidden lifetimes (`Input`) while excluding `'a` bound by `for<'a>`.
  // 3. A function pointer containing a type macro (`fn(hook_arg!()) -> u8`) stays in the
  //    constructor signature instead of being repeated in a helper.
  let n = named("n", "u8").with_ctor_role(CtorRole::new().with_conversion(Conversion::from(
    FnConversion::new(path("parse_u8")).with_fallible(true),
  )));
  let s = model(vec![n.clone()])
    .with_defaults(no_getters())
    .with_ctor(
      CtorModel::new(ident("try_err"))
        .with_error(ty("err!('_)"))
        .with_arg(CtorArg::new(ident("_src"), ty("&str"))),
    )
    .with_ctor(
      CtorModel::new(ident("try_hrtb"))
        .with_error(ty("&str"))
        .with_arg(CtorArg::new(
          ident("_cb"),
          ty("*const dyn for<'a> Op<'a, Input>"),
        )),
    );
  let text = golden(
    "ctor_helper_preserves_macro_error_and_hrtb_hidden_lifetime",
    &s,
  );
  assert!(text.contains("_: ::core::marker::PhantomData<*const &str>,"));
  assert!(text.contains(") -> ::core::result::Result<u8, err!('_)> {"));
  assert!(
    text.contains("_: ::core::marker::PhantomData<*const *const dyn for<'a> Op<'a, Input>>,")
  );

  let fn_ptr_macro = model(vec![n]).with_defaults(no_getters()).with_ctor(
    CtorModel::new(ident("try_hook"))
      .with_error(ty("&str"))
      .with_arg(CtorArg::new(
        ident("_hook"),
        ty("(fn(hook_arg!()) -> u8, Input)"),
      )),
  );
  let hook_type = ty("(fn(hook_arg!()) -> u8, Input)");
  for tokens in [
    fn_ptr_macro.emit_item().unwrap(),
    fn_ptr_macro.emit_impls().unwrap(),
  ] {
    let file: syn::File = syn::parse2(tokens).unwrap();
    let methods = impl_methods(&file);
    let ctor = methods
      .iter()
      .find(|method| method.sig.ident == "try_hook")
      .unwrap();
    assert!(
      ctor
        .sig
        .inputs
        .iter()
        .any(|arg| matches!(arg, syn::FnArg::Typed(arg) if arg.ty.as_ref() == &hook_type))
    );
    for method in &methods {
      if method.sig.ident != "try_hook" {
        assert!(
          !method
            .sig
            .to_token_stream()
            .to_string()
            .contains("hook_arg")
        );
      }
    }
  }
}

#[test]
fn const_param_shadowed_by_borrowing_alias_in_projection() {
  // A borrowing alias `type N<'a> = &'a str` shadowing `const N: usize` is written
  // `T::Arg<N<'_>>` (omitting `: Sized` with zero `elided_named_lifetimes`), while the braced
  // const projection `T::Chunk<{ N }>` emits plain `T::Chunk<{ N }>: ::core::marker::Sized`.
  let len = named("len", "usize")
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("from_alias"))
        .with_init(Init::Value(parse_quote!(T::arg_len(&extra)))),
    )
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("from_const"))
        .with_init(Init::Value(parse_quote!(T::chunk_len(&extra)))),
    );
  let marker = named("marker", "::core::marker::PhantomData<T>").with_ctor_role(
    CtorRole::new().with_init(Init::Value(parse_quote!(::core::marker::PhantomData))),
  );
  let s = model(vec![len, marker])
    .with_generics(parse_quote!(<T: Family, const N: usize = 2>))
    .with_defaults(no_getters())
    .with_ctor(
      CtorModel::new(ident("from_alias"))
        .with_common(CommonOptions::new().with_bounds(vec![parse_quote!(
          for<'a> T::Arg<N<'a>>: ::core::marker::Sized
        )]))
        .with_arg(CtorArg::new(ident("extra"), ty("T::Arg<N<'_>>"))),
    )
    .with_ctor(
      CtorModel::new(ident("from_const"))
        .with_arg(CtorArg::new(ident("extra"), ty("T::Chunk<{ N }>"))),
    );
  let text = golden("const_param_shadowed_by_borrowing_alias_in_projection", &s);
  assert!(!text.contains("PointeeOf"));
  assert!(!text.contains("T::Arg<N<'_>>: ::core::marker::Sized"));
  assert_eq!(
    text
      .matches("for<'a> T::Arg<N<'a>>: ::core::marker::Sized,")
      .count(),
    2
  );
  assert_eq!(
    text
      .matches("T::Chunk<{ N }>: ::core::marker::Sized,")
      .count(),
    2
  );
}

#[test]
fn field_deprecation_scopes_allows_away_from_user_exprs() {
  // 1. An inactive `#[cfg_attr(any(), deprecated)]` on one field emits only
  //    `#[cfg_attr(any(), allow(deprecated))]` on generated references to that field, leaving zero
  //    unconditional `#[allow(deprecated)]` anywhere in constructors, helpers, getters, or Default.
  // 2. Even an active `#[deprecated]` on a field with `init(value = …)` isolates struct assembly
  //    into `__vitrina_ctor_<c>_build` so user expressions evaluate outside `#[allow(deprecated)]`.
  let gated = named("gated", "u32")
    .with_attrs(vec![attr(
      quote!(#[cfg_attr(any(), deprecated = "not active")]),
    )])
    .with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(1))));
  let plain = named("plain", "u32")
    .with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(2))))
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("with_extra"))
        .with_init(Init::Value(parse_quote!(extra + 2))),
    );
  let inactive = StructModel::new(ident("InactiveDep"), StructShape::Named)
    .with_vis(pub_vis())
    .with_view_impl(ViewImpl::None)
    .with_fields(vec![gated, plain])
    .with_ctor(CtorModel::new(ident("new")))
    .with_ctor(
      CtorModel::new(ident("with_extra")).with_arg(CtorArg::new(ident("extra"), ty("u32"))),
    )
    .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  let text = golden(
    "field_deprecation_scopes_allows_away_from_user_exprs",
    &inactive,
  );
  assert!(!text.contains("#[allow(deprecated)]"));
  assert_eq!(
    text
      .matches("#[cfg_attr(any(), allow(deprecated))]")
      .count(),
    4
  );

  let active_dep = named("old", "u32")
    .with_attrs(vec![attr(quote!(#[deprecated = "old field"]))])
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(seed + 1))));
  let sibling =
    named("fresh", "u32").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(10))));
  let active_model = model(vec![active_dep, sibling])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")).with_arg(CtorArg::new(ident("seed"), ty("u32"))));
  let active_text = super::common::pretty(active_model.emit_item().unwrap());
  assert!(
    active_text.contains("fn __vitrina_ctor_0_build("),
    "{active_text}"
  );
  assert_eq!(
    active_text.matches("#[allow(deprecated)]").count(),
    1,
    "{active_text}"
  );
  assert!(
    active_text.contains("Self::__vitrina_ctor_0_build(seed + 1, Self::__vitrina_ctor_0_1())"),
    "{active_text}"
  );
}

#[test]
fn multi_lifetime_projection_alias_and_cfg_gated_dep_initializers() {
  // 1. A multi-lifetime borrowing alias (`type Pair<'a, 'b> = (&'a str, &'b str)`) written with
  //    explicit elided lifetimes (`T::Arg<Pair<'_, '_>>`) imposes no common output lifetime
  //    on constructors or setters.
  // 2. Cfg-gated compound initializers (`1 + 2`, `3 + 4`) routed through `__vitrina_ctor_<c>_build`
  //    are parenthesised (`#[cfg(...)] (1 + 2)`) so `#[cfg]` attaches to the whole call argument
  //    without introducing a block temporary scope.
  let pair_conv =
    || Conversion::from(FnConversion::new(path("to_count")).with_ty(ty("T::Arg<Pair<'_, '_>>")));
  let count = named("count", "u8")
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("new"))
        .with_init(Init::Value(parse_quote!(0))),
    )
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("from_pair"))
        .with_conversion(pair_conv()),
    )
    .with_families(
      Families::new().with_setters(vec![SetterSpec::new().with_conversion(pair_conv())]),
    );
  let on = named("on", "u8")
    .with_attrs(vec![
      attr(quote!(#[cfg(all())])),
      attr(quote!(#[deprecated = "old"])),
    ])
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(1 + 2))));
  let off = named("off", "u8")
    .with_attrs(vec![
      attr(quote!(#[cfg(any())])),
      attr(quote!(#[deprecated = "gone"])),
    ])
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(3 + 4))));
  let marker = named("marker", "::core::marker::PhantomData<T>").with_ctor_role(
    CtorRole::new().with_init(Init::Value(parse_quote!(::core::marker::PhantomData))),
  );
  let s = model(vec![count, on, off, marker])
    .with_generics(parse_quote!(<T: Map>))
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")))
    .with_ctor(CtorModel::new(ident("from_pair")));
  let text = golden(
    "multi_lifetime_projection_alias_and_cfg_gated_dep_initializers",
    &s,
  );
  assert!(!text.contains("PointeeOf"));
  assert!(text.contains("#[cfg(all())]\n            (1 + 2),"));
  assert!(text.contains("#[cfg(any())]\n            (3 + 4),"));
  assert!(!text.contains("#[allow(deprecated)]"));
}

#[test]
fn deprecated_item_localizes_allow_and_supports_ctor_deny_deprecated() {
  // Item-level deprecation is localized to `type __VitrinaItem = OldStruct;`, so user expressions
  // in `__vitrina_ctor_0` keep the enclosing lint level, while `new(attrs(deny(deprecated)))`,
  // `get(attrs(deny(deprecated)))`, and `set(attrs(deny(deprecated)))` compile cleanly via
  // field-scoped allowances.
  let deny = || CommonOptions::new().with_attrs(vec![attr(quote!(#[deny(deprecated)]))]);
  let count = named("count", "u8")
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(1 + 2))))
    .with_families(
      Families::new()
        .with_getters(vec![GetterSpec::new().with_common(deny())])
        .with_setters(vec![SetterSpec::new().with_common(deny())]),
    );
  let old = StructModel::new(ident("OldStruct"), StructShape::Named)
    .with_vis(pub_vis())
    .with_item_attrs(vec![attr(quote!(#[deprecated = "old struct"]))])
    .with_view_impl(ViewImpl::None)
    .with_fields(vec![count])
    .with_ctor(CtorModel::new(ident("new")).with_common(deny()));
  let text = golden(
    "deprecated_item_localizes_allow_and_supports_ctor_deny_deprecated",
    &old,
  );
  assert!(text.contains("type __VitrinaItem = OldStruct;"));
  assert!(!text.contains("#[allow(deprecated)]\n    impl"));
  assert!(text.contains("#[deny(deprecated)]"));
  assert!(text.contains("fn __vitrina_ctor_0() -> Self"));
  assert!(text.contains("Self::__vitrina_ctor_0_build(1 + 2)"));
}

#[test]
fn cfg_gated_dep_initializer_preserves_temporary_drop_order() {
  // Parenthesising `#[cfg]`-gated initializers in `__vitrina_ctor_<c>_build(...)` keeps temporary
  // borrows alive across the full call expression, matching a direct struct literal.
  let first = named("first", "bool")
    .with_cfgs(vec![attr(quote!(#[cfg(all())]))])
    .with_attrs(vec![attr(quote!(#[cfg_attr(any(), deprecated)]))])
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(*c.borrow()))));
  let free = named("free", "bool").with_ctor_role(
    CtorRole::new().with_init(Init::Value(parse_quote!(c.try_borrow_mut().is_ok()))),
  );
  let order = StructModel::new(ident("BorrowOrder"), StructShape::Named)
    .with_vis(pub_vis())
    .with_view_impl(ViewImpl::None)
    .with_fields(vec![first, free])
    .with_ctor(
      CtorModel::new(ident("new"))
        .with_arg(CtorArg::new(ident("c"), ty("&::core::cell::RefCell<bool>"))),
    );
  let text = golden(
    "cfg_gated_dep_initializer_preserves_temporary_drop_order",
    &order,
  );
  assert!(text.contains("(*c.borrow())"));
  assert!(!text.contains("{ *c.borrow() }"));
}

#[test]
fn deprecated_option_setter_preserves_coercion() {
  // Conversion runs outside `allow(deprecated)` and retains the option field's coercion context.
  let conv_ok = || Conversion::from(FnConversion::new(path("to_arr")).with_ty(ty("()")));
  let conv_try = || {
    Conversion::from(
      FnConversion::new(path("try_to_arr"))
        .with_ty(ty("bool"))
        .with_fallible(true)
        .with_error(ty("&'static str")),
    )
  };
  let buf = named("buf", "Option<&'static [u8]>")
    .with_attrs(vec![attr(quote!(#[cfg_attr(any(), deprecated)]))])
    .with_shape(FieldShape::Option(OptionShape::new()))
    .with_families(
      Families::new()
        .with_setters(vec![
          SetterSpec::new().with_conversion(conv_ok()),
          SetterSpec::new()
            .with_common(CommonOptions::new().with_name(ident("try_set_buf")))
            .with_conversion(conv_try()),
        ])
        .with_withs(vec![
          WithSpec::new().with_conversion(conv_ok()),
          WithSpec::new()
            .with_common(CommonOptions::new().with_name(ident("try_with_buf")))
            .with_conversion(conv_try()),
        ]),
    );
  let model = StructModel::new(ident("OptCoerce"), StructShape::Named)
    .with_vis(pub_vis())
    .with_view_impl(ViewImpl::None)
    .with_fields(vec![buf])
    .with_ctor(CtorModel::new(ident("new")));
  let text = golden("deprecated_option_setter_preserves_coercion", &model);
  assert!(text.contains("let __vitrina_some = ::core::option::Option::<"));
  assert!(text.contains("#[cfg(not(any()))]"));
  assert!(text.contains("self.buf = ::core::option::Option::Some(to_arr(__vitrina_value));"));
  assert!(text.contains("self.buf = __vitrina_rhs;"));
  assert!(text.contains("::core::option::Option::Some(try_to_arr(__vitrina_value)?)"));
}

#[test]
fn deprecated_recursive_struct_preserves_authored_type_names() {
  // Recursive instantiations keep their original spelling while impls target the reserved alias.
  let by_ref = || GetterSpec::new().with_view(ViewSpec::ByRef);
  let allow = || CommonOptions::new().with_attrs(vec![attr(quote!(#[allow(deprecated)]))]);
  let recursive_ref = || {
    GetterSpec::new()
      .with_view(ViewSpec::ByRef)
      .with_common(allow())
  };
  let recursive_set = || SetterSpec::new().with_common(allow());
  let val = named("val", "T").with_families(
    Families::new()
      .with_getters(vec![by_ref()])
      .with_setters(vec![SetterSpec::new()]),
  );
  let next = named("next", "Option<Box<Node<T>>>").with_families(
    Families::new()
      .with_getters(vec![recursive_ref()])
      .with_setters(vec![recursive_set()]),
  );
  let fixed = named("fixed", "Option<Box<Node<u8>>>").with_families(
    Families::new()
      .with_getters(vec![recursive_ref()])
      .with_setters(vec![recursive_set()]),
  );
  let defaulted = named("defaulted", "Option<Box<Node>>").with_families(
    Families::new()
      .with_getters(vec![recursive_ref()])
      .with_setters(vec![recursive_set()]),
  );
  let node = StructModel::new(ident("Node"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(parse_quote!(<T = u32>))
    .with_item_attrs(vec![attr(quote!(#[deprecated = "old tree"]))])
    .with_view_impl(ViewImpl::None)
    .with_fields(vec![val, next, fixed, defaulted])
    .with_ctor(CtorModel::new(ident("new")).with_common(allow()));
  let text = golden("deprecated_recursive_struct_rewrites_self_and_alias", &node);
  assert!(text.contains("type __VitrinaItem<T> = Node<T>;"));
  assert!(!text.contains("type Node<T = u32> = __VitrinaItem<T>;"));
  assert!(text.contains("-> &Option<Box<Node<T>>>"));
  assert!(text.contains("-> &Option<Box<Node<u8>>>"));
  assert!(text.contains("-> &Option<Box<Node>>"));
}

#[test]
fn deprecated_item_preserves_generic_param_lint_attrs() {
  // Generic parameter lint attributes (`allow`, `warn`, `deny`, `forbid`, and `expect` converted
  // to `allow`) are preserved on `type __VitrinaItem<...>` and normalized on generated `impl`s.
  let by_ref = || GetterSpec::new().with_view(ViewSpec::ByRef);
  let data = named("data", "t").with_families(Families::new().with_getters(vec![by_ref()]));
  let extra = named("extra", "u").with_families(Families::new().with_getters(vec![by_ref()]));
  let wrapped = StructModel::new(ident("Wrap"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(parse_quote!(
      <#[allow(non_camel_case_types)] t, #[expect(non_camel_case_types)] u>
    ))
    .with_item_attrs(vec![attr(quote!(#[cfg_attr(any(), deprecated)]))])
    .with_view_impl(ViewImpl::None)
    .with_fields(vec![data, extra])
    .with_ctor(CtorModel::new(ident("new")));
  let text = golden(
    "deprecated_item_preserves_generic_param_lint_attrs",
    &wrapped,
  );
  assert!(text.contains(
    "type __VitrinaItem<\n        #[allow(non_camel_case_types)]\n        t,\n        #[allow(non_camel_case_types)]\n        u,\n    > = Wrap<t, u>;"
  ));
}

#[test]
fn view_impl_converts_generic_param_expect_to_allow() {
  // Even when no generic parameter is `#[cfg]`-gated, `active_generics_branches` normalizes
  // `expect(...)` (including inside `#[cfg_attr(...)]`) to `allow(...)` across view impls as well
  // as inherent impls so removing `= (u8)` never leaves an unfulfilled lint expectation.
  let value = named("value", "T").with_families(
    Families::new().with_getters(vec![GetterSpec::new().with_view(ViewSpec::ByRef)]),
  );
  let c = StructModel::new(ident("C"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(parse_quote!(<#[cfg_attr(all(), expect(unused_parens))] T = (u8)>))
    .with_fields(vec![value])
    .with_ctor(CtorModel::new(ident("new")));
  let text = golden("view_impl_converts_generic_param_expect_to_allow", &c);
  assert!(text.contains("pub struct C<#[cfg_attr(all(), expect(unused_parens))] T = (u8)>"));
  assert_eq!(text.matches("expect(unused_parens)").count(), 1);
  assert_eq!(text.matches("allow(unused_parens)").count(), 7);
}

#[test]
fn deprecated_alias_mode_respects_object_lifetime_defaults_and_cfg_generics() {
  let static_node = StructModel::new(ident("Node"), StructShape::Named)
    .with_generics(parse_quote!(<T: 'static>))
    .with_item_attrs(vec![attr(quote!(#[deprecated]))])
    .with_view_impl(ViewImpl::None)
    .with_fields(vec![named("value", "T")]);
  let static_text = super::common::pretty(static_node.emit_impls().unwrap());
  assert!(static_text.contains("type __VitrinaItem<T> = Node<T>;"));
  assert!(!static_text.contains("type Node<T> = __VitrinaItem<T>;"));

  let sized_node = StructModel::new(ident("Node"), StructShape::Named)
    .with_generics(parse_quote!(<'a, T: 'a>))
    .with_item_attrs(vec![attr(quote!(#[deprecated]))])
    .with_view_impl(ViewImpl::None)
    .with_fields(vec![named("value", "&'a T")]);
  let sized_text = super::common::pretty(sized_node.emit_impls().unwrap());
  assert!(sized_text.contains("type __VitrinaItem<'a, T> = Node<'a, T>;"));
  assert!(!sized_text.contains("type Node<'a, T> = __VitrinaItem<'a, T>;"));

  let mut split_generics: syn::Generics = parse_quote!(<'a, T: 'a>);
  split_generics.where_clause = Some(parse_quote!(where T: ?Sized));
  let split_node = StructModel::new(ident("Node"), StructShape::Named)
    .with_generics(split_generics)
    .with_item_attrs(vec![attr(quote!(#[deprecated]))])
    .with_view_impl(ViewImpl::None)
    .with_fields(vec![named("value", "&'a T")]);
  let split_text = super::common::pretty(split_node.emit_impls().unwrap());
  assert!(split_text.contains("type __VitrinaItem<'a, T> = Node<'a, T>;"));
  assert!(!split_text.contains("type Node<'a, T> = __VitrinaItem<'a, T>;"));

  let cfg_node = StructModel::new(ident("Node"), StructShape::Named)
    .with_generics(parse_quote!(<'a, T: ?Sized + 'a, #[cfg(any())] const N: usize>))
    .with_item_attrs(vec![attr(quote!(#[deprecated]))])
    .with_view_impl(ViewImpl::None)
    .with_fields(vec![named("value", "&'a T")]);
  let cfg_text = super::common::pretty(cfg_node.emit_impls().unwrap());
  assert!(cfg_text.contains("type __VitrinaItem"));
  assert!(!cfg_text.contains("type Node<"));
  assert!(cfg_text.contains("__VitrinaItem<'a, T>"));
}

#[test]
fn deprecated_unqualified_dyn_and_macro_chain_ctor_cfgs() {
  let by_ref = || GetterSpec::new().with_view(ViewSpec::ByRef);
  let dep = || vec![attr(quote!(#[deprecated]))];

  // Authored object-lifetime defaults and qualified names remain unchanged.
  let dyn_node = StructModel::new(ident("Node"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(parse_quote!(<'a, T: ?Sized + 'a>))
    .with_item_attrs(dep())
    .with_view_impl(ViewImpl::None)
    .with_fields(vec![
      named("value", "&'a T").with_families(Families::new().with_getters(vec![by_ref()])),
      named("arg", "Option<&'a Node<'a, dyn Tr>>")
        .with_families(Families::new().with_getters(vec![by_ref()])),
      named("parent", "super::Node<u8>")
        .with_families(Families::new().with_getters(vec![by_ref()])),
    ])
    .with_ctor(
      CtorModel::new(ident("new")).with_arg(CtorArg::new(ident("extra"), ty("Node<id!(T)>"))),
    );
  let dyn_text = super::common::pretty(dyn_node.emit_impls().unwrap());
  assert!(!dyn_text.contains("__VitrinaPath"));
  assert!(!dyn_text.contains("type_alias_bounds"));
  assert!(dyn_text.contains("type __VitrinaItem<'a, T> = Node<'a, T>;"));
  assert!(!dyn_text.contains("type Node<'a, T> = __VitrinaItem<'a, T>;"));
  assert!(dyn_text.contains("Option<&'a Node<'a, dyn Tr>>"));
  assert!(dyn_text.contains("pub fn parent(&self) -> &super::Node<u8>"));
  assert!(dyn_text.contains("id!(T)"));
  assert!(!dyn_text.contains("::vitrina::__private::Pointee<"));

  // 1b. Anonymous `'_` trait-object lifetimes on deprecated items (`fn(Node<'_, dyn Debug>)`,
  //     `fn(Node<'_, dyn Debug>) -> &str`, `fn(&u8) -> Node<'_, dyn Debug>`,
  //     `Box<dyn Fn(Node<'_, dyn Debug>)>`, and method parameters) preserve their outlives tie.
  let anon_dyn = StructModel::new(ident("Node"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(parse_quote!(<'a, T: ?Sized + 'a>))
    .with_item_attrs(dep())
    .with_view_impl(ViewImpl::None)
    .with_defaults(no_getters())
    .with_fields(vec![
      named("val", "&'a T"),
      named("cb_in", "fn(Node<'_, dyn Debug>)").with_families(Families::new().with_ref_muts(vec![
        vitrina_codegen::RefMutSpec::new().with_view(ViewSpec::ByRef),
      ])),
      named("cb_in_out", "fn(Node<'_, dyn Debug>) -> &str").with_families(
        Families::new().with_ref_muts(vec![
          vitrina_codegen::RefMutSpec::new().with_view(ViewSpec::ByRef),
        ]),
      ),
      named("cb_out", "fn(&u8) -> Node<'_, dyn Debug>").with_families(
        Families::new().with_ref_muts(vec![
          vitrina_codegen::RefMutSpec::new().with_view(ViewSpec::ByRef),
        ]),
      ),
      named("cb_box", "Box<dyn Fn(Node<'_, dyn Debug>)>").with_families(
        Families::new().with_ref_muts(vec![
          vitrina_codegen::RefMutSpec::new().with_view(ViewSpec::ByRef),
        ]),
      ),
    ])
    .with_ctor(
      CtorModel::new(ident("with_extra"))
        .with_arg(CtorArg::new(ident("extra"), ty("Node<'_, dyn Debug>"))),
    );
  let anon_tokens = anon_dyn.emit_impls().unwrap();
  let anon_text = super::common::pretty(anon_tokens.clone());
  let anon_compact: String = anon_tokens.to_string().split_whitespace().collect();
  assert!(
    anon_compact.contains("fn(Node<'_,dynDebug>)"),
    "{anon_text}"
  );
  assert!(
    anon_compact.contains("fn(Node<'_,dynDebug>)->&str"),
    "{anon_text}"
  );
  assert!(
    anon_compact.contains("fn(&u8)->Node<'_,dynDebug>"),
    "{anon_text}"
  );
  assert!(
    anon_compact.contains("dynFn(Node<'_,dynDebug>)"),
    "{anon_text}"
  );
  assert!(
    !anon_text.contains("::vitrina::__private::Pointee<"),
    "{anon_text}"
  );

  // Multiple placeholder lifetimes and nested function types remain caller-authored syntax.
  let multi_lt = StructModel::new(ident("Node"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(parse_quote!(<'a, 'b, T: ?Sized + 'a>))
    .with_item_attrs(dep())
    .with_view_impl(ViewImpl::None)
    .with_defaults(no_getters())
    .with_fields(vec![
      named("v", "&'a mut T"),
      named("other", "&'b ()"),
      named(
        "nested_fn",
        "fn(Node<'_, '_, dyn Debug>, fn(Node<'_, '_, dyn Debug>))",
      )
      .with_families(Families::new().with_getters(vec![by_ref()])),
      named(
        "nested_dyn",
        "Box<dyn Fn(Node<'_, '_, dyn Debug>, Box<dyn Fn(Node<'_, '_, dyn Debug>)>)>",
      )
      .with_families(Families::new().with_getters(vec![by_ref()])),
      named("code", "usize")
        .with_families(
          Families::new()
            .with_setters(vec![SetterSpec::new().with_conversion(Conversion::from(
              FnConversion::new(path("extract")).with_ty(ty("Node<'_, '_, dyn Debug>")),
            ))])
            .with_withs(vec![
              WithSpec::new().with_conversion(Conversion::from(
                FnConversion::new(path("try_extract"))
                  .with_ty(ty("Node<'_, '_, dyn Debug>"))
                  .with_fallible(true)
                  .with_error(ty("&'static str")),
              )),
            ]),
        )
        .with_ctor_role(
          CtorRole::new()
            .with_ctor(ident("try_new"))
            .with_conversion(Conversion::from(
              FnConversion::new(path("parse_u8"))
                .with_ty(ty("u8"))
                .with_fallible(true),
            )),
        ),
    ])
    .with_ctor(
      CtorModel::new(ident("try_new"))
        .with_error(ty("&'static str"))
        .with_arg(CtorArg::new(ident("ctx"), ty("Node<'_, '_, dyn Debug>"))),
    );
  let multi_tokens = multi_lt.emit_impls().unwrap();
  let multi_text = super::common::pretty(multi_tokens.clone());
  let multi_compact: String = multi_tokens.to_string().split_whitespace().collect();
  assert!(
    multi_compact.contains("Node<'_,'_,dynDebug>"),
    "{multi_text}"
  );
  assert!(
    multi_compact.contains("fn(Node<'_,'_,dynDebug>,fn(Node<'_,'_,dynDebug>))"),
    "{multi_text}"
  );
  assert!(
    multi_compact.contains("dynFn(Node<'_,'_,dynDebug>"),
    "{multi_text}"
  );
  assert!(
    !multi_text.contains("::vitrina::__private::Pointee<"),
    "{multi_text}"
  );

  let single_try = StructModel::new(ident("Node"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(parse_quote!(<'a, T: ?Sized + 'a>))
    .with_item_attrs(dep())
    .with_view_impl(ViewImpl::None)
    .with_defaults(no_getters())
    .with_fields(vec![
      named("v", "::core::marker::PhantomData<&'a T>")
        .with_default(FieldDefault::new(DefaultSource::Default)),
      named("code", "usize").with_ctor_role(
        CtorRole::new()
          .with_ctor(ident("try_new"))
          .with_conversion(Conversion::from(
            FnConversion::new(path("parse_u8"))
              .with_ty(ty("u8"))
              .with_fallible(true),
          )),
      ),
    ])
    .with_ctor(
      CtorModel::new(ident("try_new"))
        .with_error(ty("&str"))
        .with_arg(CtorArg::new(ident("ctx"), ty("Node<'_, dyn Debug>"))),
    );
  let single_tokens = single_try.emit_impls().unwrap();
  let single_try_text = super::common::pretty(single_tokens.clone());
  let single_compact: String = single_tokens.to_string().split_whitespace().collect();
  assert!(
    single_compact.contains("Node<'_,dynDebug>"),
    "{single_try_text}"
  );

  // Associated-type projection inputs retain the user's elided lifetime spelling.

  let proj_dep = StructModel::new(ident("Node"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(parse_quote!(<'a, A: Proj, T: ?Sized + 'a>))
    .with_item_attrs(dep())
    .with_view_impl(ViewImpl::None)
    .with_defaults(no_getters())
    .with_fields(vec![
      named("v", "::core::marker::PhantomData<(&'a T, A)>")
        .with_default(FieldDefault::new(DefaultSource::Default)),
      named("code", "usize").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(7)))),
    ])
    .with_ctor(CtorModel::new(ident("with_proj")).with_arg(CtorArg::new(
      ident("ctx"),
      ty("A::Out<Node<'_, A, dyn Debug>>"),
    )));
  let proj_tokens = proj_dep.emit_impls().unwrap();
  let proj_dep_text = super::common::pretty(proj_tokens.clone());
  let proj_compact: String = proj_tokens.to_string().split_whitespace().collect();
  assert!(
    proj_compact.contains("A::Out<Node<'_,A,dynDebug>>"),
    "{proj_dep_text}"
  );

  // 2. Feature-gated constructor taking the `>4` gated-field `macro_chain_method` path wraps the
  //    macro-chain `const _: () = { ... };` in the constructor's existence `#[cfg]`.
  let gated_ctor = CtorModel::new(ident("new")).with_common(
    CommonOptions::new()
      .with_attrs(vec![attr(quote!(#[cfg(any())]))])
      .with_bounds(vec![parse_quote!(T: Into<MissingType>)]),
  );
  let chain_node = StructModel::new(ident("Node"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(parse_quote!(<T>))
    .with_view_impl(ViewImpl::None)
    .with_defaults(no_getters())
    .with_fields(vec![
      named("marker", "::core::marker::PhantomData<T>"),
      named("a1", "T").with_cfgs(vec![attr(quote!(#[cfg(all())]))]),
      named("a2", "T").with_cfgs(vec![attr(quote!(#[cfg(not(any()))]))]),
      named("a3", "T").with_cfgs(vec![attr(quote!(#[cfg(all(all()))]))]),
      named("a4", "T").with_cfgs(vec![attr(quote!(#[cfg(any(all()))]))]),
      named("a5", "T").with_cfgs(vec![attr(quote!(#[cfg(any())]))]),
    ])
    .with_ctor(gated_ctor);
  let chain_text = super::common::pretty(chain_node.emit_item().unwrap());
  assert!(
    chain_text.contains("#[cfg(any())]\nconst _: () = {"),
    "{chain_text}"
  );
}

#[test]
fn empty_generic_arg_list_keeps_sized_bounds() {
  // Single-segment bare parameter paths with empty generic argument lists (`T<>`) still receive
  // `T<>: ::core::marker::Sized` across constructors, `into_*` getters, and conversion inputs, and
  // are recognized as bare generic fields for `Rule::ConstOnBareGeneric`.
  let x = named("x", "T<>").with_families(
    Families::new()
      .with_intos(vec![IntoSpec::new()])
      .with_setters(vec![SetterSpec::new().with_conversion(Conversion::from(
        FnConversion::new(path("id_param")).with_ty(ty("T<>")),
      ))]),
  );
  let foo = StructModel::new(ident("Foo"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(parse_quote!(<T: ?Sized>))
    .with_view_impl(ViewImpl::None)
    .with_defaults(no_getters())
    .with_fields(vec![x])
    .with_ctor(CtorModel::new(ident("new")));
  let raw = foo.emit_item().unwrap().to_string();
  assert_eq!(
    raw.matches(": :: core :: marker :: Sized").count(),
    4,
    "{raw}"
  );
  let _ = golden("empty_generic_arg_list_keeps_sized_bounds", &foo);

  let bad_const = StructModel::new(ident("Foo"), StructShape::Named)
    .with_generics(parse_quote!(<T>))
    .with_fields(vec![named("x", "T<>").with_families(
      Families::new().with_getters(vec![
        GetterSpec::new().with_common(CommonOptions::new().with_constness(true)),
      ]),
    )]);
  assert_eq!(
    bad_const.check().unwrap_err().rule(),
    &Rule::ConstOnBareGeneric
  );
}

#[test]
fn inline_tuple_and_array_elements_keep_sized_bounds() {
  // Inline tuples (`(T,)`, `(T, U)`) and arrays (`[T; 1]`) over `?Sized` parameters emit leaf
  // `Ty: ::core::marker::Sized` predicates on by-value methods while leaving borrowed access
  // unconstrained.
  let wrapper = StructModel::new(ident("Wrapper"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(parse_quote!(<T: ?Sized, U: ?Sized>))
    .with_view_impl(ViewImpl::None)
    .with_defaults(no_getters())
    .with_fields(vec![
      named("marker", "::core::marker::PhantomData<*const U>"),
      named("x", "(T,)").with_families(
        Families::new()
          .with_getters(vec![GetterSpec::new().with_view(ViewSpec::ByRef)])
          .with_setters(vec![
            SetterSpec::new(),
            SetterSpec::new()
              .with_common(CommonOptions::new().with_name(ident("set_from_pair")))
              .with_conversion(Conversion::from(
                FnConversion::new(path("from_pair")).with_ty(ty("(T, U)")),
              )),
            SetterSpec::new()
              .with_common(CommonOptions::new().with_name(ident("set_from_arr")))
              .with_conversion(Conversion::from(
                FnConversion::new(path("from_arr")).with_ty(ty("[T; 1]")),
              )),
          ])
          .with_intos(vec![IntoSpec::new()]),
      ),
    ])
    .with_ctor(CtorModel::new(ident("new")));
  let text = super::common::pretty(wrapper.emit_item().unwrap());
  assert!(text.contains("pub fn x(&self) -> &(T,) {"), "{text}");
  assert!(
    text.contains("pub fn set_x(&mut self, __vitrina_value: (T,)) -> &mut Self\n    where\n        T: ::core::marker::Sized,"),
    "{text}"
  );
  assert!(
    text.contains("pub fn into_x(self) -> (T,)\n    where\n        T: ::core::marker::Sized,\n        Self: ::core::marker::Sized,"),
    "{text}"
  );
  assert!(
    text.contains("T: ::core::marker::Sized,\n        U: ::core::marker::Sized,"),
    "{text}"
  );
  assert!(
    text.contains("pub fn new(marker: ::core::marker::PhantomData<*const U>, x: (T,)) -> Self\n    where\n        T: ::core::marker::Sized,"),
    "{text}"
  );
}

#[test]
fn deprecated_hrtb_predicate_and_array_len_keep_authored_syntax() {
  // An existing higher-ranked binder stays on the predicate the caller wrote.
  let hrtb_node = StructModel::new(ident("Node"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(parse_quote!(<'a, T: ?Sized + 'a>))
    .with_item_attrs(vec![
      attr(quote!(#[deprecated])),
      attr(quote!(#[allow(explicit_outlives_requirements)])),
    ])
    .with_view_impl(ViewImpl::None)
    .with_defaults(no_getters())
    .with_fields(vec![named("v", "&'a T").with_families(
      Families::new().with_getters(vec![
        GetterSpec::new()
          .with_view(ViewSpec::ByRef)
          .with_common(CommonOptions::new().with_bounds(vec![
            parse_quote!(
              for<'b> T: ::core::ops::Fn(&'b str, Node<'_, dyn ::core::fmt::Debug>)
                + ::core::ops::FnMut(Node<'_, dyn ::core::fmt::Debug>)
            ),
            parse_quote!(
              for<'b> fn(Node<'_, dyn ::core::fmt::Debug>): ::core::ops::Fn(&'b str, Node<'_, dyn ::core::fmt::Debug>)
            ),
          ])),
      ]),
    )]);
  let hrtb_tokens = hrtb_node.emit_impls().unwrap();
  let hrtb_text = super::common::pretty(hrtb_tokens.clone());
  let hrtb_compact: String = hrtb_tokens.to_string().split_whitespace().collect();
  assert!(
    hrtb_compact.contains("for<'b>T:::core::ops::Fn(&'bstr,Node<'_,dyn::core::fmt::Debug>)"),
    "{hrtb_text}"
  );
  assert!(
    hrtb_compact.contains("for<'b>fn(Node<'_,dyn::core::fmt::Debug>):"),
    "{hrtb_text}"
  );

  // 2. Array lengths and const-generic expressions retain their lexical type names.
  let array_node = StructModel::new(ident("Node"), StructShape::Named)
    .with_vis(pub_vis())
    .with_item_attrs(vec![attr(quote!(#[deprecated]))])
    .with_view_impl(ViewImpl::None)
    .with_defaults(
      Families::new()
        .with_getters(vec![GetterSpec::new().with_view(ViewSpec::ByRef)])
        .with_setters(vec![SetterSpec::new()])
        .with_withs(vec![WithSpec::new()]),
    )
    .with_fields(vec![
      named(
        "bytes",
        "[u8; ::core::mem::size_of::<*const Node>() + Node::PAD]",
      ),
      named(
        "holder",
        "Holder<{ ::core::mem::size_of::<*const Node>() }>",
      ),
      named(
        "shadowed",
        "[u8; { type Node = u16; ::core::mem::size_of::<Node>() }]",
      ),
    ])
    .with_ctor(CtorModel::new(ident("new")));
  let array_text = super::common::pretty(array_node.emit_item().unwrap());
  let array_compact: String = array_text
    .chars()
    .filter(|ch| !ch.is_whitespace())
    .collect();
  assert!(array_compact.contains("->&[u8;::core::mem::size_of::<*constNode>()+Node::PAD]"));
  assert!(array_compact.contains("->&Holder<{::core::mem::size_of::<*constNode>()}>"));
  assert!(array_compact.contains("typeNode=u16;::core::mem::size_of::<Node>()"));

  // 3. Grouped imports and helper paths keep their original spelling for Rust to resolve.
  let init_node = StructModel::new(ident("Node"), StructShape::Named)
    .with_vis(pub_vis())
    .with_item_attrs(vec![attr(quote!(#[deprecated]))])
    .with_view_impl(ViewImpl::None)
    .with_defaults(no_getters())
    .with_fields(vec![
      named("grouped_self", "usize").with_ctor_roles(vec![CtorRole::new().with_conversion(
        Conversion::from(FnConversion::new(parse_quote!(len)).with_ty(parse_quote!(
          [u8; {
            use other::Node::{self};
            Node::N
          }]
        ))),
      )]),
      named("non_self_group", "usize").with_default(
        FieldDefault::new(DefaultSource::Value(parse_quote!({
          use other::Node::{EXTRA, EXTRA2};
          Node::LIMIT + EXTRA + EXTRA2
        })))
        .with_func(DefaultFnSpec::new().with_common(CommonOptions::new().with_vis(pub_vis())))
        .with_constant(DefaultConstSpec::new()),
      ),
      named("from_path", "usize").with_default(FieldDefault::new(DefaultSource::Path(
        parse_quote!(Node::make_limit),
      ))),
      named("pinned_and_set", "usize")
        .with_ctor_roles(vec![
          CtorRole::new()
            .with_ctor(ident("with_init"))
            .with_init(Init::Value(parse_quote!(Node::LIMIT))),
          CtorRole::new()
            .with_ctor(ident("with_init_path"))
            .with_init(Init::Path(parse_quote!(Node::make_limit))),
          CtorRole::new()
            .with_ctor(ident("converted"))
            .with_conversion(Conversion::from(FnConversion::new(parse_quote!(
              Node::convert
            )))),
        ])
        .with_families(
          Families::new()
            .with_getters(vec![GetterSpec::new().with_view(ViewSpec::Pinned(
              PinnedView::new(parse_quote!(usize), parse_quote!(Node::pin_view)),
            ))])
            .with_setters(vec![SetterSpec::new().with_conversion(Conversion::from(
              FnConversion::new(parse_quote!(Node::convert)),
            ))]),
        ),
    ])
    .with_ctors(vec![
      CtorModel::new(ident("new")),
      CtorModel::new(ident("with_init")),
      CtorModel::new(ident("with_init_path")),
      CtorModel::new(ident("converted")),
    ]);
  let init_text = super::common::pretty(init_node.emit_item().unwrap());
  assert!(
    init_text.contains("use other::Node::{self};"),
    "{init_text}"
  );
  assert!(init_text.contains("Node::N"), "{init_text}");
  assert!(
    init_text.contains("use other::Node::{EXTRA, EXTRA2};"),
    "{init_text}"
  );
  assert!(
    init_text.contains("Node::LIMIT + EXTRA + EXTRA2"),
    "{init_text}"
  );
  assert!(init_text.contains("Node::make_limit()"), "{init_text}");
  assert!(
    init_text.contains("Node::convert(__vitrina_value)"),
    "{init_text}"
  );
  assert!(init_text.contains("Node::pin_view("), "{init_text}");
}

#[test]
fn deprecated_tuple_paths_in_comparisons_keep_rustc_diagnostics() {
  for op in ["==", "!=", "<", "<=", ">", ">="] {
    let expr: syn::Expr = syn::parse_str(&format!(
      "(Flag(false) {op} Flag(true)) || (Flag(true) {op} Flag(false))"
    ))
    .unwrap();
    let field = FieldModel::new(FieldIdent::Index(0), ty("bool"))
      .with_default(FieldDefault::new(DefaultSource::Value(expr.clone())))
      .with_ctor_role(CtorRole::new().with_init(Init::Value(expr)));
    let model = StructModel::new(ident("Flag"), StructShape::Tuple)
      .with_item_attrs(vec![attr(quote!(#[deprecated]))])
      .with_view_impl(ViewImpl::None)
      .with_defaults(no_getters())
      .with_fields(vec![field])
      .with_ctor(CtorModel::new(ident("new")))
      .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
    for tokens in [model.emit_impls().unwrap(), model.emit_item().unwrap()] {
      let text = super::common::pretty(tokens);
      assert_eq!(text.matches("Flag(false)").count(), 4, "{op}: {text}");
      assert_eq!(text.matches("Flag(true)").count(), 4, "{op}: {text}");
      assert!(!text.contains("let __vitrina_ctor = Flag"), "{op}: {text}");
    }
  }
}

#[test]
fn deprecated_tuple_constructor_expressions_remain_unchanged() {
  for source in [
    "build(#[cfg(all())] #[allow(unused)] Bits)",
    "build(#[deny(deprecated)] Bits)",
    "(if ready { split(Bits(7)) } else { (0, 0) }).0",
    "&Bits(1)",
    "Bits(1) == Bits(2)",
    "{ use other::Bits; Bits(1) }",
    "opaque!(Bits(1))",
  ] {
    let expr: syn::Expr = syn::parse_str(source).unwrap();
    let original: String = expr
      .to_token_stream()
      .to_string()
      .split_whitespace()
      .collect();
    let field = FieldModel::new(FieldIdent::Index(0), ty("u8"))
      .with_default(FieldDefault::new(DefaultSource::Value(expr.clone())))
      .with_ctor_role(CtorRole::new().with_init(Init::Value(expr)));
    let model = StructModel::new(ident("Bits"), StructShape::Tuple)
      .with_item_attrs(vec![attr(quote!(#[deprecated]))])
      .with_view_impl(ViewImpl::None)
      .with_defaults(no_getters())
      .with_fields(vec![field])
      .with_ctor(CtorModel::new(ident("new")))
      .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
    for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
      let text: String = tokens.to_string().split_whitespace().collect();
      assert!(text.contains(&original), "{source}: {text}");
      assert!(!text.contains("let__vitrina_ctor=Bits"), "{source}: {text}");
    }
  }
}

#[test]
fn deprecated_object_defaults_preserve_grouped_bounds_and_opaque_type_macros() {
  for grouped in [false, true] {
    let mut generics: syn::Generics = parse_quote!(<'a, T: ?Sized>);
    let mut where_clause: syn::WhereClause = parse_quote!(where (T): 'a);
    if grouped {
      let syn::WherePredicate::Type(predicate) = &mut where_clause.predicates[0] else {
        unreachable!();
      };
      predicate.bounded_ty = syn::Type::Group(syn::TypeGroup {
        attrs: Vec::new(),
        group_token: Default::default(),
        elem: Box::new(predicate.bounded_ty.clone()),
      });
    }
    generics.where_clause = Some(where_clause);
    let model = StructModel::new(ident("Node"), StructShape::Named)
      .with_generics(generics)
      .with_item_attrs(vec![attr(quote!(#[deprecated]))])
      .with_view_impl(ViewImpl::None)
      .with_defaults(
        Families::new().with_getters(vec![GetterSpec::new().with_view(ViewSpec::ByRef)]),
      )
      .with_fields(vec![
        named("value", "&'a T"),
        named("object", "Option<Box<Node<'a, object!()>>>"),
        named("ordinary", "Option<Box<Node<'a, (id!(T))>>>"),
        named("callback", "fn(Node<'_, object!()>)"),
      ]);
    for tokens in [model.emit_impls().unwrap(), model.emit_item().unwrap()] {
      let text = super::common::pretty(tokens);
      let compact: String = text.chars().filter(|ch| !ch.is_whitespace()).collect();
      assert!(
        compact.contains("type__VitrinaItem<'a,T>=Node<'a,T>;"),
        "{text}"
      );
      assert!(
        !compact.contains("typeNode<'a,T>=__VitrinaItem<'a,T>;"),
        "{text}"
      );
      assert!(compact.contains("Node<'a,object!()>"), "{text}");
      assert!(compact.contains("Node<'a,(id!(T))>"), "{text}");
      assert!(compact.contains("fn(Node<'_,object!()>)"), "{text}");
      assert!(
        !compact.contains("::vitrina::__private::Pointee<"),
        "{text}"
      );
    }
  }
}

#[test]
fn isolated_helpers_keep_the_constructor_error_well_formed() {
  let pair = named("pair", "(T, &'a ())").with_ctor_role(CtorRole::new().with_conversion(
    Conversion::from(FnConversion::new(path("pair")).with_ty(ty("T"))),
  ));
  let from_path = named("from_path", "(Option<T>, &'a ())")
    .with_cfgs(vec![attr(quote!(#[cfg(all())]))])
    .with_ctor_role(CtorRole::new().with_init(Init::Path(path("from_path"))));
  let from_default = named("from_default", "(Option<T>, &'a ())").with_default(FieldDefault::new(
    DefaultSource::Value(parse_quote!(from_default())),
  ));
  let checked = named("checked", "u8").with_ctor_role(
    CtorRole::new().with_conversion(Conversion::from(
      FnConversion::new(path("try_check"))
        .with_ty(ty("u8"))
        .with_fallible(true),
    )),
  );
  let s = model(vec![pair, from_path, from_default, checked])
    .with_generics(parse_quote!(<'a, T>))
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("try_new")).with_error(ty("&'a T")));
  for tokens in [s.emit_item().unwrap(), s.emit_impls().unwrap()] {
    let text = super::common::pretty(tokens)
      .split_whitespace()
      .collect::<String>()
      .replace(",>", ">")
      .replace(",)", ")");
    assert_eq!(
      text
        .matches("::vitrina::__private::ValueWithError<")
        .count(),
      3,
      "{text}"
    );
    assert!(text.contains("ValueWithError<(T,&'a()),&'aT>"), "{text}");
    assert!(
      text.contains("ValueWithError<(Option<T>,&'a()),&'aT>"),
      "{text}"
    );
    assert!(text.contains("#[cfg(all())]"), "{text}");
    assert!(!text.contains("T:'a"), "{text}");
  }

  let n = named("n", "u8").with_ctor_role(CtorRole::new().with_conversion(Conversion::from(
    FnConversion::new(path("convert")).with_ty(ty("u8")),
  )));
  let plain = model(vec![n])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("try_new")).with_error(ty("&'static str")));
  let text = super::common::pretty(plain.emit_impls().unwrap());
  assert!(!text.contains("ValueWithError"), "{text}");
}

#[test]
fn indexed_default_triggers_only_when_predicates_can_collide() {
  fn compact(tokens: proc_macro2::TokenStream) -> String {
    super::common::pretty(tokens)
      .split_whitespace()
      .collect::<String>()
      .replace(",)", ")")
  }

  // Single lifetime-bearing inferred default stays plain Default.
  let single = model(vec![named("x", "Option<&'a T>")])
    .with_generics(parse_quote!(<'a, T>))
    .with_defaults(no_getters())
    .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  let text = compact(single.emit_impls().unwrap());
  assert!(
    text.contains("Option<&'aT>:::core::default::Default"),
    "{text}"
  );
  assert!(!text.contains("PhantomData<[();"), "{text}");

  // Bitwise `&` inside a const array length does not count as naming a lifetime.
  let bitwise = model(vec![
    named("arr", "[T; { assert!(MASK & 1 == 1); 1 }]"),
    named("tagged", "(&'a str, T)"),
  ])
  .with_generics(parse_quote!(<'a, T>))
  .with_defaults(no_getters())
  .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  let text = compact(bitwise.emit_impls().unwrap());
  assert!(!text.contains("PhantomData<[();"), "{text}");
  assert!(
    text.contains("(&'astr,T):::core::default::Default"),
    "{text}"
  );

  // Two lifetime-bearing fields across `cfg`s both get indexed.
  let gated = model(vec![
    named("a", "(&'a str, T)").with_cfgs(vec![attr(quote!(#[cfg(a)]))]),
    named("b", "(&'b str, T)").with_cfgs(vec![attr(quote!(#[cfg(b)]))]),
  ])
  .with_generics(parse_quote!(<'a, 'b, T>))
  .with_defaults(no_getters())
  .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  let text = compact(gated.emit_impls().unwrap());
  assert!(
    text.contains("(::core::marker::PhantomData<[();0]>,(&'astr,T)):::core::default::Default"),
    "{text}"
  );
  assert!(
    text.contains("(::core::marker::PhantomData<[();1]>,(&'bstr,T)):::core::default::Default"),
    "{text}"
  );

  // Macro lifetime arguments followed by `:` are recognized as lifetimes, not loop labels.
  let macro_colon = model(vec![
    named("a", "Pair<slot!('a: str), T>"),
    named("b", "Pair<slot!('b: str), T>"),
  ])
  .with_generics(parse_quote!(<'a, 'b, T>))
  .with_defaults(no_getters())
  .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  let text = compact(macro_colon.emit_impls().unwrap());
  assert!(
    text.contains(
      "(::core::marker::PhantomData<[();0]>,Pair<slot!('a:str),T>):::core::default::Default"
    ),
    "{text}"
  );
  assert!(
    text.contains(
      "(::core::marker::PhantomData<[();1]>,Pair<slot!('b:str),T>):::core::default::Default"
    ),
    "{text}"
  );

  // Single higher-ranked field gets indexed without repeating the field type in the value.
  let hrtb = model(vec![
    named("width", "usize"),
    named("cb", "[Option<fn(&T)>; width()]")
      .with_default(FieldDefault::new(DefaultSource::Default)),
  ])
  .with_generics(parse_quote!(<T>))
  .with_defaults(no_getters())
  .with_ctor(CtorModel::new(ident("new")));
  let text = compact(hrtb.emit_impls().unwrap());
  assert!(
    text.contains(
      "(::core::marker::PhantomData<[();1]>,[Option<fn(&T)>;width()]):::core::default::Default"
    ),
    "{text}"
  );
  assert!(
    text.contains(
      "cb:<(::core::marker::PhantomData<[();1]>,_)as::core::default::Default>::default().1"
    ),
    "{text}"
  );

  // Elided return lifetime borrowing an explicit input lifetime is not higher-ranked.
  let elided_ret = model(vec![named("cb", "(T, Option<fn(&'a T) -> &T>)")])
    .with_generics(parse_quote!(<'a, T>))
    .with_defaults(no_getters())
    .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  let text = compact(elided_ret.emit_impls().unwrap());
  assert!(
    text.contains("(T,Option<fn(&'aT)->&T>):::core::default::Default"),
    "{text}"
  );
  assert!(!text.contains("PhantomData<[();"), "{text}");

  // A nested higher-ranked signature inside a return type is still detected.
  let nested_ret = model(vec![named("cb", "Option<fn(&'a T) -> fn(&T)>")])
    .with_generics(parse_quote!(<'a, T>))
    .with_defaults(no_getters())
    .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  let text = compact(nested_ret.emit_impls().unwrap());
  assert!(
    text.contains(
      "(::core::marker::PhantomData<[();0]>,Option<fn(&'aT)->fn(&T)>):::core::default::Default"
    ),
    "{text}"
  );

  // Deeply nested function types inside a type macro scan in linear time.
  let mut deep = String::from("u8");
  for _ in 0..40 {
    deep = format!("fn({deep})");
  }
  let deep_ty = format!("Option<(T, identity!({deep}))>");
  let deep_macro = model(vec![named("deep", &deep_ty)])
    .with_generics(parse_quote!(<T>))
    .with_defaults(no_getters())
    .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  let text = compact(deep_macro.emit_impls().unwrap());
  assert!(!text.contains("PhantomData<[();"), "{text}");
}
