//! What the emitters refuse: the model's rules, which `emit_impls` and `emit_item` check first, and
//! the two methods with one name that the emitters themselves see.

use quote::quote;
use syn::{Generics, parse_quote};
use vitrina_codegen::{
  CommonOptions, Conversion, CtorModel, CtorRole, DefaultMode, DefaultModel, DefaultSource,
  EntrySite, EnumModel, FieldDefault, FieldIdent, FieldShape, FromStrSpec, Init, MutSpec,
  OptionalShape, PinnedView, RefSpec, Rule, SetterSpec, Site, StructShape, Target,
  TryIntoConversion, VariantModel, VariantShape, ViewSpec,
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
  let pinned = PinnedView::new(
    ty("&str"),
    vitrina_codegen::Callable::Path(syn::parse_quote!(String::as_str)),
  )
  .with_inside_option(true);
  let field = with_families(named("label", "Option<String>"), |f| {
    f.with_getters(vec![
      getter(CommonOptions::new()).with_view(ViewSpec::Pinned(pinned)),
    ])
  });
  let (_, rule) = rule_of(&model(vec![field]));
  assert_eq!(rule, Rule::InsideOptionalWithoutOptional);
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
  let tags = named("tags", "Vec<String>").with_shape(FieldShape::Seq(
    vitrina_codegen::SeqShape::new().with_singular(ident("tag")),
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
    named("nick", "Option<String>").with_shape(FieldShape::Optional(OptionalShape::new())),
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
  // must inspect the negated group.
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

  // An actual macro call's arguments stay outside vitrina's scanner.
  let mac = named("ok", "bool").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(user_macro!(
      __vitrina_read,
      "abc"oops
    ))))
    .with_func(vitrina_codegen::DefaultFnSpec::new()),
  );
  assert!(model(vec![mac]).check().is_ok());
}

#[test]
fn edition_keyword_macro_arguments_remain_opaque() {
  for source in [
    r#"gen!("7"ms)"#,
    "gen!(__vitrina_x)",
    r##"r#gen!("7"ms)"##,
    "r#gen!(__vitrina_x)",
  ] {
    let expr = syn::parse_str(source).unwrap();
    let field = named("value", "u8").with_default(
      FieldDefault::new(DefaultSource::Value(expr))
        .with_func(vitrina_codegen::DefaultFnSpec::new()),
    );
    let model = model(vec![field]);
    assert!(model.check().is_ok(), "{source}");
    assert!(model.emit_impls().is_ok(), "{source}");
    assert!(model.emit_item().is_ok(), "{source}");
  }

  for source in ["__vitrina_gen!(ok)", "if !(__vitrina_x) { 1 } else { 0 }"] {
    let expr = syn::parse_str(source).unwrap();
    let field = named("value", "u8").with_default(FieldDefault::new(DefaultSource::Value(expr)));
    let (site, rule) = rule_of(&model(vec![field]));
    assert_eq!(
      site,
      Site::field(0, Some(ident("value")))
        .with_entry(EntrySite::new("default", 0).with_option("value"))
    );
    let expected = if source.starts_with("if") {
      "__vitrina_x"
    } else {
      "__vitrina_gen"
    };
    assert_eq!(rule, Rule::ReservedName(ident(expected)));
  }
}

#[test]
fn reserved_prefix_on_named_variant_fields_and_cfg_attrs_is_refused() {
  // Named enum variant fields, `cfgs` attribute paths, and constructor selector/delegate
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

#[test]
fn explicit_cfg_predicates_refuse_reserved_identifiers() {
  for attribute in [
    quote!(#[cfg(__vitrina_hidden)]),
    quote!(#[r#cfg(any(unix, r#__vitrina_hidden))]),
    quote!(#[cfg_attr(__vitrina_hidden, track_caller)]),
    quote!(#[cfg_attr(unix, cfg_attr(all(__vitrina_hidden), track_caller))]),
    quote!(#[cfg_attr(unix, cfg(any(__vitrina_hidden)))]),
  ] {
    let ctor = CtorModel::new(ident("new"))
      .with_common(CommonOptions::new().with_attrs(vec![attr(attribute)]));
    let model = model(vec![]).with_ctor(ctor);
    let err = model.check().unwrap_err();
    assert!(
      matches!(err.rule(), Rule::ReservedName(name) if name.to_string().contains("__vitrina_hidden"))
    );
    assert_eq!(model.emit_item().unwrap_err(), err);
    assert_eq!(model.emit_impls().unwrap_err(), err);
  }

  // Lint names and macro arguments remain outside reserved-name inspection.
  let attributes = [
    quote!(#[cfg(any(user_macro!(__vitrina_hidden)))]),
    quote!(#[cfg_attr(user_macro!(__vitrina_hidden), allow(__vitrina_lint))]),
    quote!(#[cfg_attr(unix, warn(__vitrina_lint), deny(__vitrina_lint), forbid(__vitrina_lint), expect(__vitrina_lint))]),
  ];
  let ctor = CtorModel::new(ident("new"))
    .with_common(CommonOptions::new().with_attrs(attributes.into_iter().map(attr).collect()));
  assert!(model(vec![]).with_ctor(ctor).check().is_ok());
}

#[test]
fn retained_cfg_predicates_refuse_reserved_identifiers_at_their_site() {
  for (attribute, bad) in [
    (quote!(#[cfg(__vitrina_hidden)]), "__vitrina_hidden"),
    (
      quote!(#[r#cfg(any(unix, r#__vitrina_hidden))]),
      "r#__vitrina_hidden",
    ),
    (
      quote!(#[cfg_attr(__vitrina_hidden, track_caller)]),
      "__vitrina_hidden",
    ),
    (
      quote!(#[r#cfg_attr(unix, cfg_attr(all(__vitrina_hidden), track_caller))]),
      "__vitrina_hidden",
    ),
    (
      quote!(#[cfg_attr(unix, cfg(any(__vitrina_hidden)))]),
      "__vitrina_hidden",
    ),
  ] {
    let attribute = attr(attribute);
    let bad: proc_macro2::Ident = syn::parse_str(bad).unwrap();
    let rule = Rule::ReservedName(bad);
    let structs = [
      (
        model(vec![]).with_item_attr(attribute.clone()),
        Site::item(),
      ),
      (
        model(vec![named("x", "u8").with_cfg(attribute.clone())]),
        Site::field(0, Some(ident("x"))),
      ),
      (
        model(vec![named("x", "u8").with_attr(attribute.clone())]),
        Site::field(0, Some(ident("x"))),
      ),
    ];
    for (model, site) in structs {
      let err = model.check().unwrap_err();
      assert_eq!(err.site(), &site);
      assert_eq!(err.rule(), &rule);
      assert_eq!(model.emit_impls().unwrap_err(), err);
      assert_eq!(model.emit_item().unwrap_err(), err);
    }

    let variants = [
      VariantModel::new(ident("Fast")).with_cfg(attribute.clone()),
      VariantModel::new(ident("Fast")).with_attr(attribute.clone()),
    ];
    let enums = [
      (
        EnumModel::new(ident("Mode")).with_item_attr(attribute),
        Site::item(),
      ),
      (
        EnumModel::new(ident("Mode")).with_variant(variants[0].clone()),
        Site::variant(0, ident("Fast")),
      ),
      (
        EnumModel::new(ident("Mode")).with_variant(variants[1].clone()),
        Site::variant(0, ident("Fast")),
      ),
    ];
    for (model, site) in enums {
      let err = model.check().unwrap_err();
      assert_eq!(err.site(), &site);
      assert_eq!(err.rule(), &rule);
      assert_eq!(model.emit_impls().unwrap_err(), err);
      assert_eq!(model.emit_item().unwrap_err(), err);
    }
  }

  let attrs = [
    quote!(#[cfg(any(user_macro!(__vitrina_hidden)))]),
    quote!(#[cfg(feature = "value"suffix)]),
    quote!(#[cfg_attr(user_macro!(__vitrina_hidden), allow(__vitrina_lint), foreign(__vitrina_tokens), foreign_value = __vitrina_value)]),
  ];
  let attrs: Vec<_> = attrs.into_iter().map(attr).collect();
  assert!(
    model(vec![named("x", "u8").with_attrs(attrs.clone())])
      .check()
      .is_ok()
  );
  assert!(
    EnumModel::new(ident("Mode"))
      .with_variant(VariantModel::new(ident("Fast")).with_attrs(attrs))
      .check()
      .is_ok()
  );
}

#[test]
fn retained_builtin_attribute_values_refuse_reserved_identifiers_at_their_site() {
  for (attribute, bad) in [
    (quote!(#[doc = __vitrina_hidden!()]), "__vitrina_hidden"),
    (
      quote!(#[r#doc = r#__vitrina_hidden!()]),
      "r#__vitrina_hidden",
    ),
    (
      quote!(#[deprecated = crate::__vitrina_hidden!()]),
      "__vitrina_hidden",
    ),
    (
      quote!(#[must_use = __vitrina_hidden!()]),
      "__vitrina_hidden",
    ),
    (
      quote!(#[cfg_attr(unix, cfg_attr(windows, doc = __vitrina_hidden!()))]),
      "__vitrina_hidden",
    ),
  ] {
    let attribute = attr(attribute);
    let bad: proc_macro2::Ident = syn::parse_str(bad).unwrap();
    let rule = Rule::ReservedName(bad);
    let structs = [
      (
        model(vec![]).with_item_attr(attribute.clone()),
        Site::item(),
      ),
      (
        model(vec![named("x", "u8").with_attr(attribute.clone())]),
        Site::field(0, Some(ident("x"))),
      ),
    ];
    for (model, site) in structs {
      let err = model.check().unwrap_err();
      assert_eq!(err.site(), &site);
      assert_eq!(err.rule(), &rule);
      assert_eq!(model.emit_impls().unwrap_err(), err);
      assert_eq!(model.emit_item().unwrap_err(), err);
    }

    let enums = [
      (
        EnumModel::new(ident("Mode")).with_item_attr(attribute.clone()),
        Site::item(),
      ),
      (
        EnumModel::new(ident("Mode"))
          .with_variant(VariantModel::new(ident("Fast")).with_attr(attribute)),
        Site::variant(0, ident("Fast")),
      ),
    ];
    for (model, site) in enums {
      let err = model.check().unwrap_err();
      assert_eq!(err.site(), &site);
      assert_eq!(err.rule(), &rule);
      assert_eq!(model.emit_impls().unwrap_err(), err);
      assert_eq!(model.emit_item().unwrap_err(), err);
    }
  }

  let attrs = [
    quote!(#[doc = user_macro!(__vitrina_hidden, "value"suffix)]),
    quote!(#[doc = "value"suffix]),
    quote!(#[foreign = __vitrina_hidden!()]),
    quote!(#[foreign(__vitrina_hidden)]),
    quote!(#[cfg_attr(unix, foreign = __vitrina_hidden!(), allow(__vitrina_lint))]),
  ];
  let attrs: Vec<_> = attrs.into_iter().map(attr).collect();
  let model = model(vec![named("x", "u8").with_attrs(attrs.clone())]);
  assert!(model.check().is_ok());
  assert!(model.emit_impls().is_ok());
  assert!(model.emit_item().is_ok());
  let model =
    EnumModel::new(ident("Mode")).with_variant(VariantModel::new(ident("Fast")).with_attrs(attrs));
  assert!(model.check().is_ok());
  assert!(model.emit_impls().is_ok());
  assert!(model.emit_item().is_ok());
}

#[test]
fn payload_deprecation_guard_checks_its_cfg_predicate() {
  let mut variant = VariantModel::new(ident("Code")).with_payload(ty("u16"));
  variant.set_payload_deprecation_from_attrs(&[attr(quote!(
    #[cfg_attr(__vitrina_hidden, deprecated)]
  ))]);
  let model = EnumModel::new(ident("Status")).with_variant(variant);
  let err = model.check().unwrap_err();
  assert_eq!(err.site(), &Site::variant(0, ident("Code")));
  assert_eq!(err.rule(), &Rule::ReservedName(ident("__vitrina_hidden")));
  assert_eq!(model.emit_impls().unwrap_err(), err);
  assert_eq!(model.emit_item().unwrap_err(), err);

  for attribute in [
    quote!(#[deprecated]),
    quote!(#[cfg_attr(unix, deprecated)]),
    quote!(#[cfg_attr(unix, cfg_attr(feature = "old", deprecated))]),
  ] {
    let mut variant = VariantModel::new(ident("Code")).with_payload(ty("u16"));
    variant.set_payload_deprecation_from_attrs(&[attr(attribute)]);
    let model = EnumModel::new(ident("Status")).with_variant(variant);
    assert!(model.check().is_ok());
    assert!(model.emit_impls().is_ok());
    assert!(model.emit_item().is_ok());
  }
}

#[test]
fn from_str_error_type_cannot_reuse_enum_name() {
  for (enum_name, error_name) in [("Role", "Role"), ("Role", "r#Role"), ("r#Role", "Role")] {
    let enum_name = syn::parse_str(enum_name).unwrap();
    let error_name: proc_macro2::Ident = syn::parse_str(error_name).unwrap();
    let parse = FromStrSpec::new()
      .with_error(error_name.clone())
      .with_common(CommonOptions::new().with_attrs(vec![attr(quote!(#[cfg(any())]))]));
    let model = EnumModel::new(enum_name)
      .with_variant(VariantModel::new(ident("A")))
      .with_parse(parse);
    let err = model.check().unwrap_err();
    assert_eq!(err.rule(), &Rule::ParseErrorNamedLikeEnum(error_name));
    assert_eq!(
      err.site(),
      &Site::item().with_entry(EntrySite::new("from_str", 0).with_option("error"))
    );
    assert_eq!(model.emit_item().unwrap_err(), err);
    assert_eq!(model.emit_impls().unwrap_err(), err);
  }

  let valid = EnumModel::new(ident("Role"))
    .with_variant(VariantModel::new(ident("A")))
    .with_parse(FromStrSpec::new().with_error(ident("RoleError")));
  assert!(valid.check().is_ok());
}

#[test]
fn method_vis_applies_across_struct_and_enum_methods_while_entry_vis_wins() {
  use vitrina_codegen::{
    AsStrSpec, DefaultConstSpec, DefaultFnSpec, DefaultSource, FieldDefault, GetterSpec,
  };

  let mut a = named("a", "u8").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(1)))
      .with_constant(DefaultConstSpec::new())
      .with_func(DefaultFnSpec::new()),
  );
  a.families_mut().push_setter(SetterSpec::new());

  let mut b = named("b", "u8").with_method_vis(parse_quote!(pub(super)));
  b.families_mut().push_setter(SetterSpec::new());
  b.families_mut()
    .push_getter(GetterSpec::new().with_common(CommonOptions::new().with_vis(parse_quote!(pub))));

  let s = model(vec![a, b])
    .with_vis(parse_quote!(pub))
    .with_method_vis(parse_quote!(pub(crate)))
    .with_ctor(CtorModel::new(ident("new")));
  let text = super::common::pretty(s.emit_impls().unwrap());
  assert!(text.contains("pub(crate) fn new("), "{text}");
  assert!(text.contains("pub(crate) const DEFAULT_A: u8"), "{text}");
  assert!(text.contains("pub(crate) fn default_a() -> u8"), "{text}");
  assert!(text.contains("pub(crate) fn a(&self)"), "{text}");
  assert!(text.contains("pub(crate) fn set_a(&mut self"), "{text}");
  assert!(text.contains("pub fn b(&self)"), "{text}");
  assert!(text.contains("pub(super) fn set_b(&mut self"), "{text}");

  let e = EnumModel::new(ident("Role"))
    .with_vis(parse_quote!(pub))
    .with_method_vis(parse_quote!(pub(crate)))
    .with_variant(VariantModel::new(ident("Admin")))
    .with_variant(VariantModel::new(ident("Guest")).with_method_vis(parse_quote!(pub(super))))
    .with_as_str(AsStrSpec::new())
    .with_parse(FromStrSpec::new());
  let text = super::common::pretty(e.emit_impls().unwrap());
  assert!(
    text.contains("pub(crate) const fn is_admin(&self)"),
    "{text}"
  );
  assert!(
    text.contains("pub(super) const fn is_guest(&self)"),
    "{text}"
  );
  assert!(text.contains("pub(crate) const fn as_str(&self)"), "{text}");
  assert!(text.contains("pub(crate) const fn try_from_str<"), "{text}");
  // The error type of `FromStr` keeps the enum's own visibility, not `method_vis`.
  assert!(text.contains("pub struct ParseRoleError"), "{text}");
}
