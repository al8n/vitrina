//! What the emitters refuse: the model's rules, which `emit_impls` and `emit_item` check first, and
//! the two methods with one name that the emitters themselves see.

use quote::quote;
use syn::{Generics, parse_quote};
use vitrina_codegen::{
  CommonOptions, Conversion, CtorModel, CtorRole, DefaultMode, DefaultModel, DefaultSource,
  EnumModel, FieldDefault, FieldIdent, FieldShape, Init, MutSpec, OptionShape, PinnedView, RefSpec,
  Rule, SetterSpec, Site, StructShape, Target, TryIntoConversion, VariantModel, VariantShape,
  ViewSpec,
};

use super::common::{attr, constant, getter, ident, model, named, ty, with_families};

fn rule_of(model: &vitrina_codegen::StructModel) -> (Site, Rule) {
  let item = model.emit_item().unwrap_err();
  assert_eq!(
    model.emit_impls().unwrap_err(),
    item,
    "both modes refuse the same way"
  );
  item.into_parts()
}

fn field_name(site: &Site) -> String {
  match site.target() {
    Target::Field(field) => field.name().map(ToString::to_string).unwrap_or_default(),
    other => panic!("not a field: {other:?}"),
  }
}

#[test]
fn a_generated_parameter_the_item_declares_is_refused() {
  // The `try_into` conversion of a setter declares `__VitrinaV`. The prefix is reserved, so the
  // item may not declare it, with a setter that would or without one.
  let setter = SetterSpec::new().with_conversion(Conversion::from(TryIntoConversion::new()));
  let field = with_families(named("port", "u16"), |f| f.with_setters(vec![setter]));
  let generics: Generics = parse_quote!(<__VitrinaV>);
  let (site, rule) = rule_of(&model(vec![field]).with_generics(generics.clone()));
  assert_eq!(rule, Rule::ReservedName(ident("__VitrinaV")));
  assert_eq!(site, Site::item());
  assert_eq!(
    rule_of(&model(vec![named("port", "u16")]).with_generics(generics)).1,
    Rule::ReservedName(ident("__VitrinaV"))
  );
}

#[test]
fn a_const_view_through_the_traits_on_a_bare_generic_is_refused() {
  let value = with_families(named("value", "T"), |f| {
    f.with_getters(vec![getter(constant())])
  });
  let generics: Generics = parse_quote!(<T>);
  let (site, rule) = rule_of(&model(vec![value]).with_generics(generics));
  assert_eq!(rule, Rule::ConstOnBareGeneric);
  assert_eq!(field_name(&site), "value");
}

#[test]
fn a_bare_generic_takes_the_runtime_path_with_a_clause() {
  let generics: Generics = parse_quote!(<T>);
  let text = super::common::pretty(
    model(vec![named("value", "T")])
      .with_generics(generics)
      .emit_impls()
      .unwrap(),
  );
  assert!(text.contains(
    "pub fn value(&self) -> ::vitrina::View<'_, T>\n    where\n        T: ::vitrina::Viewable,"
  ));
}

#[test]
fn a_pinned_view_inside_the_option_needs_the_option_word() {
  let pinned =
    PinnedView::new(ty("&str"), syn::parse_quote!(String::as_str)).with_inside_option(true);
  let field = with_families(named("label", "Option<String>"), |f| {
    f.with_getters(vec![
      getter(CommonOptions::new()).with_view(ViewSpec::Pinned(pinned)),
    ])
  });
  let (_, rule) = rule_of(&model(vec![field]));
  assert_eq!(rule, Rule::InsideOptionWithoutOption);
}

#[test]
fn two_methods_with_one_name_are_refused_naming_both_fields() {
  // Fields `x` and `x_ref` with `ref` on `x` would both produce `x_ref()`.
  let x = with_families(named("x", "u32"), |f| f.with_refs(vec![RefSpec::new()]));
  let (site, rule) = rule_of(&model(vec![x, named("x_ref", "u32")]));
  let Rule::NameCollision(collision) = rule else {
    panic!("a name collision");
  };
  assert_eq!(collision.name().to_string(), "x_ref");
  assert_eq!(field_name(&site), "x_ref");
  assert_eq!(field_name(collision.other()), "x");
}

#[test]
fn two_methods_with_one_name_under_one_field_are_refused() {
  // A `get(name = …)` that repeats the default getter's name.
  let field = with_families(named("x", "u32"), |f| {
    f.with_getters(vec![getter(CommonOptions::new().with_name(ident("x")))])
  });
  let (_, rule) = rule_of(&model(vec![field]));
  assert!(matches!(rule, Rule::NameCollision(_)));
}

#[test]
fn a_collision_between_fields_under_different_cfgs_is_left_to_the_compiler() {
  // `x_ref` under one cfg and `x`'s `ref` under another can exist together only if both hold.
  let x = with_families(named("x", "u32"), |f| f.with_refs(vec![RefSpec::new()]))
    .with_cfgs(vec![attr(quote!(#[cfg(unix)]))]);
  let other = named("x_ref", "u32").with_cfgs(vec![attr(quote!(#[cfg(windows)]))]);
  model(vec![x, other]).emit_impls().unwrap();
}

#[test]
fn a_tuple_field_without_a_rename_is_refused() {
  let first = vitrina_codegen::FieldModel::new(FieldIdent::Index(0), ty("u32"));
  let second = vitrina_codegen::FieldModel::new(FieldIdent::Index(1), ty("u32"));
  let (_, rule) = rule_of(&model(vec![first, second]).with_shape(StructShape::Tuple));
  assert_eq!(rule, Rule::TupleFieldNeedsRename);
}

#[test]
fn a_family_the_field_skips_has_no_method() {
  let field = with_families(named("x", "u32"), |f| {
    f.with_skips(vec![vitrina_codegen::Family::Get])
  });
  let text = super::common::pretty(model(vec![field]).emit_impls().unwrap());
  assert!(text.trim().is_empty());
}

#[test]
fn const_with_into_is_refused() {
  let field = with_families(named("name", "String"), |f| {
    f.with_setters(vec![
      SetterSpec::new()
        .with_common(constant())
        .with_conversion(Conversion::Into),
    ])
  });
  let (_, rule) = rule_of(&model(vec![field]));
  assert_eq!(rule, Rule::ConstWithInto);
}

#[test]
fn vec_append_builder_colliding_with_sibling_with_is_refused() {
  let tag = with_families(named("tag", "String"), |f| {
    f.with_withs(vec![vitrina_codegen::WithSpec::new()])
  });
  let tags = named("tags", "Vec<String>").with_shape(FieldShape::Vec(
    vitrina_codegen::VecShape::new().with_singular(ident("tag")),
  ));
  let (site, rule) = rule_of(&model(vec![tag, tags]));
  let Rule::NameCollision(collision) = rule else {
    panic!("expected name collision, got {rule:?}");
  };
  assert_eq!(collision.name().to_string(), "with_tag");
  assert_eq!(field_name(&site), "tags");
  assert_eq!(field_name(collision.other()), "tag");
}

#[test]
fn a_mut_entry_on_an_option_field_is_the_trait_path() {
  // Without the word's storage default, an explicit `mut` is just the mutable view.
  let field = with_families(
    named("nick", "Option<String>").with_shape(FieldShape::Option(OptionShape::new())),
    |f| {
      f.with_muts(vec![MutSpec::new()]).with_skips(vec![
        vitrina_codegen::Family::Ref,
        vitrina_codegen::Family::RefMut,
      ])
    },
  );
  let text = super::common::pretty(model(vec![field]).emit_impls().unwrap());
  assert!(text.contains("pub fn nick_mut(&mut self) -> ::vitrina::ViewMut<'_, Option<String>>"));
  assert!(!text.contains("nick_ref"));
}

#[test]
fn negation_after_a_label_is_not_mistaken_for_a_macro() {
  // `break 'done !(__vitrina_read())` negates a parenthesised call after a loop label rather than
  // invoking a macro `done!(...)`: both the reserved-prefix scanner and the string-suffix scanner
  // must inspect the negated group (§22.2).
  let read = with_families(named("read", "fn() -> bool"), |f| {
    f.with_getters(vec![
      getter(CommonOptions::new()).with_view(ViewSpec::ByCopy),
    ])
  });
  let computed = named("computed", "bool").with_ctor_role(CtorRole::new().with_init(Init::Value(
    parse_quote!({
      'done: loop {
        break 'done !(__vitrina_read());
      }
    }),
  )));
  let s = model(vec![read, computed]).with_ctor(CtorModel::new(ident("new")));
  assert_eq!(rule_of(&s).1, Rule::ReservedName(ident("__vitrina_read")));

  let suffixed =
    named("text", "bool").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!({
      'done: loop {
        break 'done !("abc"oops.is_empty());
      }
    }))));
  assert_eq!(
    rule_of(&model(vec![suffixed])).1,
    Rule::LiteralSuffix(ident("oops"))
  );

  // An actual macro call's arguments stay outside vitrina's scanner (§22.3).
  let mac = named("ok", "bool").with_default(FieldDefault::new(DefaultSource::Value(
    parse_quote!(user_macro!(__vitrina_read, "abc"oops)),
  )));
  assert!(model(vec![mac]).check().is_ok());
}

#[test]
fn reserved_prefix_on_named_variant_fields_and_cfg_attrs_is_refused() {
  // §22.2: named enum variant fields, `cfgs` attribute paths, and constructor selector/delegate
  // names are all checked for the reserved `__vitrina` prefix.
  for bad_field in [
    ident("__vitrina_payload"),
    syn::parse_str("r#__vitrina_payload").unwrap(),
  ] {
    let variant = VariantModel::new(ident("Record"))
      .with_shape(VariantShape::Named(vec![(bad_field.clone(), ty("u8"))]));
    let e = EnumModel::new(ident("E")).with_variants(vec![variant]);
    assert_eq!(
      e.emit_item().unwrap_err(),
      vitrina_codegen::ModelError::new(
        Site::variant(0, ident("Record")),
        Rule::ReservedName(bad_field.clone()),
      )
    );
    assert_eq!(
      e.emit_impls().unwrap_err().rule(),
      &Rule::ReservedName(bad_field)
    );
  }

  let bad_field_cfg = named("x", "u8").with_cfgs(vec![attr(quote!(#[__vitrina_gate]))]);
  assert_eq!(
    rule_of(&model(vec![bad_field_cfg])).1,
    Rule::ReservedName(ident("__vitrina_gate"))
  );

  let bad_variant_cfg =
    VariantModel::new(ident("A")).with_cfgs(vec![attr(quote!(#[__vitrina_gate]))]);
  assert_eq!(
    EnumModel::new(ident("E"))
      .with_variants(vec![bad_variant_cfg])
      .check()
      .unwrap_err()
      .rule(),
    &Rule::ReservedName(ident("__vitrina_gate"))
  );

  let bad_role = named("x", "u8").with_ctor_role(CtorRole::new().with_ctor(ident("__vitrina_c")));
  assert_eq!(
    rule_of(&model(vec![bad_role]).with_ctor(CtorModel::new(ident("new")))).1,
    Rule::ReservedName(ident("__vitrina_c"))
  );

  let bad_delegate = model(vec![named("x", "u8")])
    .with_default(DefaultModel::new().with_mode(DefaultMode::Delegate(ident("__vitrina_c"))));
  assert_eq!(
    rule_of(&bad_delegate).1,
    Rule::ReservedName(ident("__vitrina_c"))
  );
}
