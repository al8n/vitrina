use syn::{Attribute, Visibility, WherePredicate, parse_quote};

use super::{field, ident, model, refusal, rule_of};
use crate::{
  CommonOptions, Conversion, EntrySite, EnumModel, Family, FieldShape, FnConversion, GetterSpec,
  IsSpec, MaybeSetSpec, OptionShape, RefSpec, Rule, SetterSpec, Site, TakeSpec, UnwrapSpec,
  VariantModel, VecKey, VecMethodSpec, VecShape, ViewSpec, WithSpec,
};

fn constness(value: bool) -> CommonOptions {
  CommonOptions::new().with_constness(value)
}

#[test]
fn merge_type_level_chain_and_field_const_give_both() {
  let mut model = model(vec![field("port", parse_quote!(u16))]);
  model
    .defaults_mut()
    .push_setter(SetterSpec::new().with_chain(true));
  model.fields_mut()[0]
    .families_mut()
    .push_setter(SetterSpec::new().with_common(constness(true)));

  let merged = model.merge_field(0).unwrap();
  let set = &merged.families().setters()[0];
  assert_eq!(set.chain(), Some(true));
  assert_eq!(set.common().constness(), Some(true));
}

#[test]
fn merge_field_const_false_overrides_type_level_const() {
  let mut model = model(vec![field("name", parse_quote!(String))]);
  model
    .defaults_mut()
    .push_getter(GetterSpec::new().with_common(constness(true)));
  model.fields_mut()[0]
    .families_mut()
    .push_getter(GetterSpec::new().with_common(constness(false)));

  let merged = model.merge_field(0).unwrap();
  assert_eq!(
    merged.families().getters()[0].common().constness(),
    Some(false)
  );
}

#[test]
fn merge_flags_left_unset_inherit() {
  let mut model = model(vec![field("name", parse_quote!(String))]);
  model
    .defaults_mut()
    .push_getter(GetterSpec::new().with_common(constness(true)));
  model.fields_mut()[0]
    .families_mut()
    .push_getter(GetterSpec::new());

  let merged = model.merge_field(0).unwrap();
  assert_eq!(
    merged.families().getters()[0].common().constness(),
    Some(true)
  );
}

#[test]
fn merge_type_level_attrs_then_field_attrs() {
  let mut model = model(vec![field("name", parse_quote!(String))]);
  model.defaults_mut().push_getter(
    GetterSpec::new().with_common(CommonOptions::new().with_attr(parse_quote!(#[inline]))),
  );
  model.fields_mut()[0].families_mut().push_getter(
    GetterSpec::new().with_common(CommonOptions::new().with_attr(parse_quote!(#[cold]))),
  );

  let merged = model.merge_field(0).unwrap();
  let attrs = merged.families().getters()[0].common().attrs();
  let expected: [Attribute; 2] = [parse_quote!(#[inline]), parse_quote!(#[cold])];
  assert_eq!(attrs, expected);
}

#[test]
fn merge_type_level_bounds_then_field_bounds() {
  let mut model = model(vec![field("name", parse_quote!(String))]);
  model.defaults_mut().push_getter(
    GetterSpec::new().with_common(CommonOptions::new().with_bound(parse_quote!(T: Clone))),
  );
  model.fields_mut()[0].families_mut().push_getter(
    GetterSpec::new().with_common(CommonOptions::new().with_bound(parse_quote!(U: Copy))),
  );

  let merged = model.merge_field(0).unwrap();
  let bounds = merged.families().getters()[0].common().bounds();
  let expected: [WherePredicate; 2] = [parse_quote!(T: Clone), parse_quote!(U: Copy)];
  assert_eq!(bounds, expected);
}

#[test]
fn merge_single_values_replace() {
  let crate_vis: Visibility = parse_quote!(pub(crate));
  let mut model = model(vec![field("name", parse_quote!(String))]);
  model.defaults_mut().push_getter(
    GetterSpec::new()
      .with_view(ViewSpec::ByCopy)
      .with_common(CommonOptions::new().with_vis(parse_quote!(pub))),
  );
  model.fields_mut()[0].families_mut().push_getter(
    GetterSpec::new()
      .with_view(ViewSpec::ByRef)
      .with_common(CommonOptions::new().with_vis(crate_vis.clone())),
  );

  let merged = model.merge_field(0).unwrap();
  let get = &merged.families().getters()[0];
  assert_eq!(get.view(), Some(&ViewSpec::ByRef));
  assert_eq!(get.common().vis(), Some(&crate_vis));
}

#[test]
fn merge_conversion_replaces_as_a_whole() {
  let parse = Conversion::from(
    FnConversion::new(parse_quote!(parse_port))
      .with_ty(parse_quote!(&str))
      .with_fallible(true)
      .with_error(parse_quote!(PortError)),
  );
  let mut model = model(vec![field("port", parse_quote!(u16))]);
  model
    .defaults_mut()
    .push_setter(SetterSpec::new().with_conversion(Conversion::Into));
  model.fields_mut()[0]
    .families_mut()
    .push_setter(SetterSpec::new().with_conversion(parse.clone()));

  let merged = model.merge_field(0).unwrap();
  assert_eq!(merged.families().setters()[0].conversion(), Some(&parse));
}

#[test]
fn merge_extra_method_inherits_only_vis() {
  let crate_vis: Visibility = parse_quote!(pub(crate));
  let mut model = model(vec![field("port", parse_quote!(u16))]);
  model.defaults_mut().push_setter(
    SetterSpec::new().with_chain(true).with_common(
      CommonOptions::new()
        .with_constness(true)
        .with_vis(crate_vis.clone())
        .with_attr(parse_quote!(#[inline])),
    ),
  );
  let extra = SetterSpec::new()
    .with_common(CommonOptions::new().with_name(ident("set_port_str")))
    .with_conversion(Conversion::from(
      FnConversion::new(parse_quote!(parse_port)).with_ty(parse_quote!(&str)),
    ));
  model.fields_mut()[0].families_mut().push_setter(extra);

  let merged = model.merge_field(0).unwrap();
  let setters = merged.families().setters();
  assert_eq!(setters.len(), 2, "the default `set_port` and the extra");

  let default = &setters[0];
  assert_eq!(default.common().name(), None);
  assert_eq!(default.chain(), Some(true));
  assert_eq!(default.common().constness(), Some(true));

  let extra = &setters[1];
  assert_eq!(extra.common().name(), Some(&ident("set_port_str")));
  assert_eq!(extra.common().vis(), Some(&crate_vis));
  assert_eq!(extra.chain(), None);
  assert_eq!(extra.common().constness(), None);
  assert!(extra.common().attrs().is_empty());
}

#[test]
fn merge_bare_generic_under_type_level_const_is_refused_until_const_false() {
  let mut model = model(vec![field("any", parse_quote!(T))]);
  model.set_generics(parse_quote!(<T>));
  model
    .defaults_mut()
    .push_getter(GetterSpec::new().with_common(constness(true)));

  let (site, rule) = refusal(model.merge_field(0));
  assert_eq!(rule, Rule::ConstOnBareGeneric);
  assert_eq!(site, Site::field(0, Some(ident("any"))));

  model.fields_mut()[0]
    .families_mut()
    .push_getter(GetterSpec::new().with_common(constness(false)));
  let merged = model.merge_field(0).unwrap();
  assert_eq!(
    merged.families().getters()[0].common().constness(),
    Some(false)
  );
}

#[test]
fn merge_bare_generic_takes_const_through_a_bypass() {
  let mut model = model(vec![field("any", parse_quote!(T))]);
  model.set_generics(parse_quote!(<T: Copy>));
  model.defaults_mut().push_getter(
    GetterSpec::new()
      .with_view(ViewSpec::ByCopy)
      .with_common(constness(true)),
  );
  assert!(model.merge_field(0).is_ok());
}

#[test]
fn merge_a_field_whose_type_contains_a_parameter_may_be_const() {
  let mut model = model(vec![field("tags", parse_quote!(Vec<T>))]);
  model.set_generics(parse_quote!(<T>));
  model
    .defaults_mut()
    .push_getter(GetterSpec::new().with_common(constness(true)));
  assert!(model.merge_field(0).is_ok());
}

#[test]
fn merge_get_is_on_by_default_and_a_type_level_skip_switches_it_off() {
  let mut model = model(vec![field("name", parse_quote!(String))]);
  let merged = model.merge_field(0).unwrap();
  assert_eq!(merged.families().getters(), [GetterSpec::new()]);
  assert!(
    merged.families().setters().is_empty(),
    "every other family is opt-in"
  );

  model.defaults_mut().push_skip(Family::Get);
  let merged = model.merge_field(0).unwrap();
  assert!(merged.families().getters().is_empty());
}

#[test]
fn merge_a_field_entry_switches_on_a_family_the_type_skips() {
  let mut model = model(vec![field("name", parse_quote!(String))]);
  model.defaults_mut().push_skip(Family::Get);
  model.fields_mut()[0]
    .families_mut()
    .push_getter(GetterSpec::new());
  let merged = model.merge_field(0).unwrap();
  assert_eq!(merged.families().getters().len(), 1);
}

#[test]
fn merge_spends_skip() {
  let mut model = model(vec![field("name", parse_quote!(String))]);
  model.defaults_mut().push_setter(SetterSpec::new());
  model.fields_mut()[0].families_mut().push_skip(Family::Set);
  let merged = model.merge_field(0).unwrap();
  assert!(merged.families().setters().is_empty());
  assert!(merged.families().skips().is_empty());
  assert!(!merged.families().skip_all());
}

#[test]
fn merge_skip_alone_switches_every_family_off() {
  let mut model = model(vec![field("name", parse_quote!(String))]);
  model.defaults_mut().push_setter(SetterSpec::new());
  model.fields_mut()[0].families_mut().set_skip_all(true);
  let merged = model.merge_field(0).unwrap();
  assert!(merged.families().getters().is_empty());
  assert!(merged.families().setters().is_empty());
}

#[test]
fn merge_set_and_with_state_the_wrapping_from_the_shape() {
  let mut option = field("timeout", parse_quote!(Option<u64>));
  option.set_shape(FieldShape::Option(OptionShape::new()));
  let mut model = model(vec![option, field("port", parse_quote!(u16))]);
  model.defaults_mut().push_setter(SetterSpec::new());
  model.defaults_mut().push_with(WithSpec::new());

  let merged = model.merge_fields().unwrap();
  assert_eq!(merged[0].families().setters()[0].wrap_some(), Some(true));
  assert_eq!(merged[0].families().withs()[0].wrap_some(), Some(true));
  assert_eq!(merged[1].families().setters()[0].wrap_some(), Some(false));
  assert_eq!(merged[1].families().withs()[0].wrap_some(), Some(false));
}

#[test]
fn merge_the_word_switches_on_the_option_storage_roles() {
  let mut option = field("timeout", parse_quote!(Option<u64>));
  option.set_shape(FieldShape::Option(OptionShape::new()));
  let model = model(vec![option, field("port", parse_quote!(u16))]);

  let merged = model.merge_fields().unwrap();
  assert_eq!(merged[0].families().refs().len(), 1);
  assert_eq!(merged[0].families().ref_muts().len(), 1);
  assert!(merged[1].families().refs().is_empty());
}

#[test]
fn merge_a_type_level_entry_of_a_family_that_needs_option_reaches_option_fields_only() {
  let mut option = field("timeout", parse_quote!(Option<u64>));
  option.set_shape(FieldShape::Option(OptionShape::new()));
  let mut model = model(vec![option, field("port", parse_quote!(u16))]);
  model.defaults_mut().push_maybe_set(MaybeSetSpec::new());

  let merged = model.merge_fields().unwrap();
  assert_eq!(merged[0].families().maybe_sets().len(), 1);
  assert!(merged[1].families().maybe_sets().is_empty());
}

#[test]
fn merge_vec_switches_its_default_rows_on() {
  let mut items = field("items", parse_quote!(Vec<u32>));
  items.set_shape(FieldShape::Vec(VecShape::new()));
  let mut tags = field("tags", parse_quote!(Vec<String>));
  tags.set_shape(FieldShape::Vec(VecShape::new().with_singular(ident("tag"))));
  let model = model(vec![items, tags]);

  let merged = model.merge_fields().unwrap();
  for key in VecKey::ALL {
    let without_item = merged[0].families().vec().row(key).enabled();
    let with_item = merged[1].families().vec().row(key).enabled();
    let expected = key.on_by_default();
    assert_eq!(with_item, Some(expected), "{key:?} with `item`");
    assert_eq!(
      without_item,
      Some(expected && key != VecKey::With),
      "{key:?} without `item`"
    );
  }
  assert_eq!(
    merged[0].families().takes().len(),
    1,
    "`vec` switches `take` on"
  );
}

#[test]
fn merge_a_plain_field_has_every_vec_row_off() {
  let model = model(vec![field("port", parse_quote!(u16))]);
  let merged = model.merge_field(0).unwrap();
  for key in VecKey::ALL {
    assert_eq!(merged.families().vec().row(key).enabled(), Some(false));
  }
  assert!(merged.families().takes().is_empty());
}

#[test]
fn merge_type_level_vec_gives_switch_defaults_only() {
  let mut items = field("items", parse_quote!(Vec<u32>));
  items.set_shape(FieldShape::Vec(VecShape::new()));
  let mut model = model(vec![items, field("port", parse_quote!(u16))]);
  model
    .defaults_mut()
    .vec_mut()
    .row_mut(VecKey::Len)
    .set_enabled(true);
  model
    .defaults_mut()
    .vec_mut()
    .row_mut(VecKey::Remove)
    .set_enabled(false);

  let merged = model.merge_fields().unwrap();
  assert_eq!(
    merged[0].families().vec().row(VecKey::Len).enabled(),
    Some(true)
  );
  assert_eq!(
    merged[0].families().vec().row(VecKey::Remove).enabled(),
    Some(false)
  );
  assert_eq!(
    merged[0].families().vec().row(VecKey::Push).enabled(),
    Some(true)
  );
  assert_eq!(
    merged[1].families().vec().row(VecKey::Len).enabled(),
    Some(false),
    "the defaults reach `vec` fields only"
  );

  // An option of a row is not a switch.
  model
    .defaults_mut()
    .vec_mut()
    .row_mut(VecKey::Push)
    .set_common(CommonOptions::new().with_vis(parse_quote!(pub(crate))));
  let (site, rule) = refusal(model.merge_fields());
  assert_eq!(rule, Rule::VecOptionAtTypeLevel("vis"));
  assert_eq!(
    site,
    Site::item().with_entry(EntrySite::new("push", 0).with_option("vis"))
  );
}

#[test]
fn merge_a_field_row_overrides_the_type_level_switch() {
  let mut items = field("items", parse_quote!(Vec<u32>));
  items.set_shape(FieldShape::Vec(VecShape::new()));
  items
    .families_mut()
    .vec_mut()
    .set_row(VecKey::Remove, VecMethodSpec::new().with_enabled(true));
  let mut model = model(vec![items]);
  model
    .defaults_mut()
    .vec_mut()
    .row_mut(VecKey::Remove)
    .set_enabled(false);

  let merged = model.merge_field(0).unwrap();
  assert_eq!(
    merged.families().vec().row(VecKey::Remove).enabled(),
    Some(true)
  );
}

#[test]
fn merge_a_type_level_skip_reaches_a_family_the_word_switched_on() {
  let mut items = field("items", parse_quote!(Vec<u32>));
  items.set_shape(FieldShape::Vec(VecShape::new()));
  let mut timeout = field("timeout", parse_quote!(Option<u64>));
  timeout.set_shape(FieldShape::Option(OptionShape::new()));
  let mut model = model(vec![items, timeout]);
  model.defaults_mut().push_skip(Family::Take);
  model.defaults_mut().push_skip(Family::Ref);
  model.defaults_mut().push_skip(Family::Vec(VecKey::Pop));

  let merged = model.merge_fields().unwrap();
  assert!(merged[0].families().takes().is_empty());
  assert_eq!(
    merged[0].families().vec().row(VecKey::Pop).enabled(),
    Some(false)
  );
  assert_eq!(
    merged[0].families().vec().row(VecKey::Push).enabled(),
    Some(true)
  );
  assert!(merged[1].families().refs().is_empty());
  assert_eq!(merged[1].families().ref_muts().len(), 1);
}

#[test]
fn merge_a_family_the_word_switched_on_inherits_like_any_other() {
  let mut items = field("items", parse_quote!(Vec<u32>));
  items.set_shape(FieldShape::Vec(VecShape::new()));
  items
    .families_mut()
    .push_take(TakeSpec::new().with_common(CommonOptions::new().with_rename(ident("drain"))));
  let mut model = model(vec![items]);
  let inline: Attribute = parse_quote!(#[inline]);
  model
    .defaults_mut()
    .push_take(TakeSpec::new().with_common(CommonOptions::new().with_attr(inline.clone())));

  let merged = model.merge_field(0).unwrap();
  let take = &merged.families().takes()[0];
  assert_eq!(take.common().rename(), Some(&ident("drain")));
  assert_eq!(take.common().attrs(), [inline]);
}

#[test]
fn merge_vec_mutators_follow_chain() {
  let mut items = field("items", parse_quote!(Vec<u32>));
  items.set_shape(FieldShape::Vec(VecShape::new()));
  let mut model = model(vec![items]);
  assert_eq!(
    model.merge_field(0).unwrap().families().vec().chain(),
    Some(false)
  );

  model
    .defaults_mut()
    .push_setter(SetterSpec::new().with_chain(true));
  assert_eq!(
    model.merge_field(0).unwrap().families().vec().chain(),
    Some(true)
  );

  model.fields_mut()[0]
    .families_mut()
    .push_setter(SetterSpec::new().with_chain(false));
  assert_eq!(
    model.merge_field(0).unwrap().families().vec().chain(),
    Some(false)
  );

  model.fields_mut()[0]
    .families_mut()
    .vec_mut()
    .set_chain(true);
  assert_eq!(
    model.merge_field(0).unwrap().families().vec().chain(),
    Some(true)
  );
}

#[test]
fn merge_the_type_level_entry_of_a_storage_role_reaches_every_field() {
  let mut model = model(vec![field("port", parse_quote!(u16))]);
  model
    .defaults_mut()
    .push_ref(RefSpec::new().with_view(ViewSpec::ByRef));
  let merged = model.merge_field(0).unwrap();
  assert_eq!(merged.families().refs()[0].view(), Some(&ViewSpec::ByRef));
}

#[test]
fn merge_variant_is_is_on_and_type_level_unwrap_reaches_newtypes_only() {
  let mut model = EnumModel::new(ident("E"));
  model
    .push_variant(VariantModel::new(ident("Unit")))
    .push_variant(VariantModel::new(ident("Newtype")).with_payload(parse_quote!(u32)));
  model.defaults_mut().push_unwrap(UnwrapSpec::new());

  let merged = model.merge_variants().unwrap();
  assert_eq!(merged[0].families().predicates(), [IsSpec::new()]);
  assert!(merged[0].families().unwraps().is_empty());
  assert_eq!(merged[1].families().unwraps().len(), 1);
  assert!(merged[1].families().try_unwraps().is_empty());
}

#[test]
fn merge_a_variant_inherits_as_a_field_does() {
  let mut model = EnumModel::new(ident("E"));
  model.push_variant(
    VariantModel::new(ident("Newtype"))
      .with_payload(parse_quote!(u32))
      .with_families(Default::default()),
  );
  model
    .defaults_mut()
    .push_unwrap(UnwrapSpec::new().with_common(constness(true)));
  model.variants_mut()[0].families_mut().push_unwrap(
    UnwrapSpec::new().with_common(CommonOptions::new().with_attr(parse_quote!(#[inline]))),
  );

  let merged = model.merge_variant(0).unwrap();
  let unwrap = &merged.families().unwraps()[0];
  assert_eq!(unwrap.common().constness(), Some(true));
  let inline: Attribute = parse_quote!(#[inline]);
  assert_eq!(unwrap.common().attrs(), [inline]);
}

#[test]
fn merge_reports_the_field_and_its_entry() {
  let mut model = model(vec![
    field("a", parse_quote!(u8)),
    field("b", parse_quote!(u8)),
  ]);
  model.fields_mut()[1]
    .families_mut()
    .push_update(crate::UpdateSpec::new().with_common(constness(true)));
  let (site, rule) = refusal(model.merge_fields());
  assert_eq!(rule, Rule::ConstUpdate);
  assert_eq!(
    site,
    Site::field(1, Some(ident("b"))).with_entry(EntrySite::new("update", 0).with_option("const"))
  );
  assert_eq!(rule_of(model.merge_field(1)), Rule::ConstUpdate);
}
