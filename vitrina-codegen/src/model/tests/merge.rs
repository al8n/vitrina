use syn::{Attribute, Visibility, WherePredicate, parse_quote};

use super::{field, ident, model, refusal, rule_of};
use crate::{
  Callable, CommonOptions, Conversion, EntrySite, EnumModel, Families, Family, FieldShape,
  FnConversion, GetterSpec, IsSpec, MapMethodSpec, MapRow, MapShape, MaybeSetSpec, OptionalShape,
  RefSpec, Rule, SeqKey, SeqMethodSpec, SeqShape, SetMethodSpec, SetRow, SetShape, SetterSpec,
  ShapeWord, Site, TakeSpec, UnwrapSpec, VariantFamilies, VariantModel, ViewSpec, WithSpec,
};

fn constness(value: bool) -> CommonOptions {
  CommonOptions::new().with_constness(value)
}

fn assert_name_and_rename_refusals(results: [Result<(), crate::ModelError>; 5], expected: Site) {
  for result in results {
    let (site, rule) = refusal(result);
    assert_eq!(site, expected);
    assert_eq!(rule, Rule::NameAndRename);
  }
}

#[test]
fn field_families_refuse_name_and_rename_on_the_same_entry() {
  let first = CommonOptions::new().with_name(ident("first"));
  let conflict = CommonOptions::new()
    .with_name(ident("extra"))
    .with_rename(ident("read"));
  let getters = Families::new()
    .with_getter(GetterSpec::new().with_common(first.clone()))
    .with_getter(GetterSpec::new().with_common(conflict.clone()));
  let setters = Families::new()
    .with_setter(SetterSpec::new().with_common(first))
    .with_setter(SetterSpec::new().with_common(conflict));

  for (families, word) in [(getters, "get"), (setters, "setter")] {
    let value = field("value", parse_quote!(u8)).with_families(families);
    let model = model(vec![value]);
    let expected = Site::field(0, Some(ident("value")))
      .with_entry(EntrySite::new(word, 1).with_option("rename"));
    assert_name_and_rename_refusals(
      [
        model.merge_field(0).map(|_| ()),
        model.merge_fields().map(|_| ()),
        model.check(),
        model.emit_item().map(|_| ()),
        model.emit_impls().map(|_| ()),
      ],
      expected,
    );
  }
}

#[test]
fn variant_families_refuse_name_and_rename_on_the_same_entry() {
  let first = CommonOptions::new().with_name(ident("first"));
  let conflict = CommonOptions::new()
    .with_name(ident("extra"))
    .with_rename(ident("read"));
  let predicates = VariantFamilies::new()
    .with_predicate(IsSpec::new().with_common(first.clone()))
    .with_predicate(IsSpec::new().with_common(conflict.clone()));
  let unwraps = VariantFamilies::new()
    .with_unwrap(UnwrapSpec::new().with_common(first))
    .with_unwrap(UnwrapSpec::new().with_common(conflict));

  for (families, word) in [(predicates, "is"), (unwraps, "unwrap")] {
    let variant = VariantModel::new(ident("Value"))
      .with_payload(parse_quote!(u8))
      .with_families(families);
    let mut model = EnumModel::new(ident("E"));
    model.push_variant(variant);
    let expected =
      Site::variant(0, ident("Value")).with_entry(EntrySite::new(word, 1).with_option("rename"));
    assert_name_and_rename_refusals(
      [
        model.merge_variant(0).map(|_| ()),
        model.merge_variants().map(|_| ()),
        model.check(),
        model.emit_item().map(|_| ()),
        model.emit_impls().map(|_| ()),
      ],
      expected,
    );
  }
}

#[test]
fn named_and_renamed_entries_are_valid_when_separate() {
  let families = Families::new()
    .with_getter(
      GetterSpec::new().with_common(CommonOptions::new().with_name(ident("extra_value"))),
    )
    .with_getter(
      GetterSpec::new().with_common(CommonOptions::new().with_rename(ident("read_value"))),
    )
    .with_setter(
      SetterSpec::new().with_common(CommonOptions::new().with_name(ident("write_value"))),
    );
  let model = model(vec![
    field("value", parse_quote!(u8)).with_families(families),
  ]);
  assert!(model.merge_fields().is_ok());
  assert!(model.check().is_ok());
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let tokens = tokens.to_string();
    for name in ["extra_value", "read_value", "write_value"] {
      assert!(tokens.contains(&format!("fn {name}")));
    }
    assert!(!tokens.contains("fn set_value"));
  }

  let families = VariantFamilies::new()
    .with_predicate(
      IsSpec::new().with_common(CommonOptions::new().with_name(ident("extra_variant"))),
    )
    .with_predicate(
      IsSpec::new().with_common(CommonOptions::new().with_rename(ident("read_variant"))),
    );
  let variant = VariantModel::new(ident("Value")).with_families(families);
  let mut model = EnumModel::new(ident("E"));
  model.push_variant(variant);
  assert!(model.merge_variants().is_ok());
  assert!(model.check().is_ok());
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let tokens = tokens.to_string();
    assert!(tokens.contains("fn extra_variant"));
    assert!(tokens.contains("fn read_variant"));
  }
}

#[test]
fn merge_type_level_vis_and_field_const_give_both() {
  let crate_vis: Visibility = parse_quote!(pub(crate));
  let mut model = model(vec![field("port", parse_quote!(u16))]);
  model
    .defaults_mut()
    .push_setter(SetterSpec::new().with_common(CommonOptions::new().with_vis(crate_vis.clone())));
  model.fields_mut()[0]
    .families_mut()
    .push_setter(SetterSpec::new().with_common(constness(true)));

  let merged = model.merge_field(0).unwrap();
  let set = &merged.families().setters()[0];
  assert_eq!(set.common().vis(), Some(&crate_vis));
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
fn direct_field_bounds_stay_separate_from_family_merging_and_skip() {
  let own: WherePredicate = parse_quote!(T: Copy);
  let inherited: WherePredicate = parse_quote!(T: Clone);
  let mut value = field("value", parse_quote!(T)).with_bound(own.clone());
  value.families_mut().set_skip_all(true);
  let mut model =
    model(vec![value, field("other", parse_quote!(T))]).with_generics(parse_quote!(<T>));
  model
    .defaults_mut()
    .push_getter(GetterSpec::new().with_common(CommonOptions::new().with_bound(inherited.clone())));
  let fields = model.merge_fields().unwrap();
  assert_eq!(fields[0].bounds(), [own]);
  assert!(fields[0].families().getters().is_empty());
  assert!(fields[1].bounds().is_empty());
  assert_eq!(
    fields[1].families().getters()[0].common().bounds(),
    [inherited]
  );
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
    FnConversion::new(Callable::Path(parse_quote!(parse_port)))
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
    SetterSpec::new().with_common(
      CommonOptions::new()
        .with_constness(true)
        .with_vis(crate_vis.clone())
        .with_attr(parse_quote!(#[inline])),
    ),
  );
  let extra = SetterSpec::new()
    .with_common(CommonOptions::new().with_name(ident("set_port_str")))
    .with_conversion(Conversion::from(
      FnConversion::new(Callable::Path(parse_quote!(parse_port))).with_ty(parse_quote!(&str)),
    ));
  model.fields_mut()[0].families_mut().push_setter(extra);

  let merged = model.merge_field(0).unwrap();
  let setters = merged.families().setters();
  assert_eq!(setters.len(), 2, "the default `set_port` and the extra");

  let default = &setters[0];
  assert_eq!(default.common().name(), None);
  assert_eq!(default.common().constness(), Some(true));

  let extra = &setters[1];
  assert_eq!(extra.common().name(), Some(&ident("set_port_str")));
  assert_eq!(extra.common().vis(), Some(&crate_vis));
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
  model.fields_mut()[0]
    .families_mut()
    .push_skip(Family::Setter);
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
  option.set_shape(FieldShape::Optional(OptionalShape::new()));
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
  option.set_shape(FieldShape::Optional(OptionalShape::new()));
  let mut with_ref_mut = field("limit", parse_quote!(Option<u32>));
  with_ref_mut.set_shape(FieldShape::Optional(OptionalShape::new()));
  with_ref_mut
    .families_mut()
    .push_ref_mut(crate::RefMutSpec::new());
  let model = model(vec![option, with_ref_mut, field("port", parse_quote!(u16))]);

  let merged = model.merge_fields().unwrap();
  assert_eq!(merged[0].families().refs().len(), 1);
  assert!(merged[0].families().ref_muts().is_empty());
  assert_eq!(merged[1].families().refs().len(), 1);
  assert_eq!(merged[1].families().ref_muts().len(), 1);
  assert!(merged[2].families().refs().is_empty());
  assert!(merged[2].families().ref_muts().is_empty());
}

#[test]
fn merge_a_type_level_entry_of_a_family_that_needs_option_reaches_option_fields_only() {
  let mut option = field("timeout", parse_quote!(Option<u64>));
  option.set_shape(FieldShape::Optional(OptionalShape::new()));
  let mut model = model(vec![option, field("port", parse_quote!(u16))]);
  model.defaults_mut().push_maybe_set(MaybeSetSpec::new());

  let merged = model.merge_fields().unwrap();
  assert_eq!(merged[0].families().maybe_sets().len(), 1);
  assert!(merged[1].families().maybe_sets().is_empty());
}

#[test]
fn merge_vec_switches_its_default_rows_on() {
  let mut items = field("items", parse_quote!(Vec<u32>));
  items.set_shape(FieldShape::Seq(SeqShape::new()));
  let mut tags = field("tags", parse_quote!(Vec<String>));
  tags.set_shape(FieldShape::Seq(SeqShape::new().with_singular(ident("tag"))));
  let model = model(vec![items, tags]);

  let merged = model.merge_fields().unwrap();
  for key in SeqKey::ALL {
    let without_item = merged[0].families().seq().row(key).enabled();
    let with_item = merged[1].families().seq().row(key).enabled();
    let expected = key.on_by_default();
    assert_eq!(with_item, Some(expected), "{key:?} with `item`");
    assert_eq!(
      without_item,
      Some(expected && key != SeqKey::With),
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
fn vec_take_conflict_is_refused_by_every_struct_entry_point() {
  for named_take in [false, true] {
    let mut option = field("optional", parse_quote!(Option<u8>));
    option.set_shape(FieldShape::Optional(OptionalShape::new()));
    let mut items = field("items", parse_quote!(Vec<u8>));
    items.set_shape(FieldShape::Seq(SeqShape::new()));
    if named_take {
      items.families_mut().push_take(
        TakeSpec::new().with_common(CommonOptions::new().with_name(ident("drain_items"))),
      );
    }
    let mut model = model(vec![field("value", parse_quote!(u8)), option, items]);
    model.defaults_mut().push_take(TakeSpec::new());
    model.defaults_mut().seq_mut().set_take(false);

    assert_eq!(model.merge_field(0).unwrap().families().takes().len(), 1);
    assert_eq!(model.merge_field(1).unwrap().families().takes().len(), 1);
    let expected_site = Site::item().with_entry(EntrySite::new("seq", 0).with_option("take"));
    for result in [
      model.merge_field(2).map(|_| ()),
      model.merge_fields().map(|_| ()),
      model.check(),
      model.emit_item().map(|_| ()),
      model.emit_impls().map(|_| ()),
    ] {
      let (site, rule) = refusal(result);
      assert_eq!(site, expected_site, "named take: {named_take}");
      assert_eq!(
        rule,
        Rule::SkipWithEntry("take"),
        "named take: {named_take}"
      );
    }
  }
}

#[test]
fn vec_field_take_or_skip_resolves_a_type_level_take_conflict() {
  for choice in ["take", "renamed", "skip", "skip_all"] {
    let mut items = field("items", parse_quote!(Vec<u8>));
    items.set_shape(FieldShape::Seq(SeqShape::new()));
    match choice {
      "take" => {
        items.families_mut().push_take(TakeSpec::new());
      }
      "renamed" => {
        items.families_mut().push_take(
          TakeSpec::new().with_common(CommonOptions::new().with_rename(ident("drain_items"))),
        );
      }
      "skip" => {
        items.families_mut().push_skip(Family::Take);
      }
      "skip_all" => {
        items.families_mut().set_skip_all(true);
      }
      _ => unreachable!(),
    }
    let mut model = model(vec![items]);
    model.defaults_mut().push_take(TakeSpec::new());
    model.defaults_mut().seq_mut().set_take(false);

    let merged = model.merge_field(0).unwrap();
    let takes = merged.families().takes();
    match choice {
      "take" => assert_eq!(takes.len(), 1),
      "renamed" => {
        assert_eq!(takes.len(), 1);
        assert_eq!(takes[0].common().rename(), Some(&ident("drain_items")));
      }
      "skip" | "skip_all" => assert!(takes.is_empty()),
      _ => unreachable!(),
    }
    assert!(model.merge_fields().is_ok(), "{choice}");
    assert!(model.check().is_ok(), "{choice}");
    assert!(model.emit_item().is_ok(), "{choice}");
    assert!(model.emit_impls().is_ok(), "{choice}");
  }
}

#[test]
fn vec_take_false_without_a_type_level_take_only_disables_the_default() {
  let mut items = field("items", parse_quote!(Vec<u8>));
  items.set_shape(FieldShape::Seq(SeqShape::new()));
  let mut extra = field("extra", parse_quote!(Vec<u8>));
  extra.set_shape(FieldShape::Seq(SeqShape::new()));
  extra
    .families_mut()
    .push_take(TakeSpec::new().with_common(CommonOptions::new().with_name(ident("drain_extra"))));
  let mut model = model(vec![items, extra]);
  model.defaults_mut().seq_mut().set_take(false);

  let merged = model.merge_fields().unwrap();
  assert!(merged[0].families().takes().is_empty());
  let takes = merged[1].families().takes();
  assert_eq!(takes.len(), 1);
  assert_eq!(takes[0].common().name(), Some(&ident("drain_extra")));
  assert!(model.check().is_ok());
  assert!(model.emit_item().is_ok());
  assert!(model.emit_impls().is_ok());
}

#[test]
fn merge_a_plain_field_has_every_vec_row_off() {
  let model = model(vec![field("port", parse_quote!(u16))]);
  let merged = model.merge_field(0).unwrap();
  for key in SeqKey::ALL {
    assert_eq!(merged.families().seq().row(key).enabled(), Some(false));
  }
  assert!(merged.families().takes().is_empty());
}

#[test]
fn merge_type_level_vec_gives_switch_defaults_only() {
  let mut items = field("items", parse_quote!(Vec<u32>));
  items.set_shape(FieldShape::Seq(SeqShape::new()));
  let mut model = model(vec![items, field("port", parse_quote!(u16))]);
  model
    .defaults_mut()
    .seq_mut()
    .row_mut(SeqKey::Len)
    .set_enabled(true);
  model
    .defaults_mut()
    .seq_mut()
    .row_mut(SeqKey::Remove)
    .set_enabled(false);

  let merged = model.merge_fields().unwrap();
  assert_eq!(
    merged[0].families().seq().row(SeqKey::Len).enabled(),
    Some(true)
  );
  assert_eq!(
    merged[0].families().seq().row(SeqKey::Remove).enabled(),
    Some(false)
  );
  assert_eq!(
    merged[0].families().seq().row(SeqKey::Push).enabled(),
    Some(true)
  );
  assert_eq!(
    merged[1].families().seq().row(SeqKey::Len).enabled(),
    Some(false),
    "the defaults reach `vec` fields only"
  );

  // An option of a row is not a switch.
  model
    .defaults_mut()
    .seq_mut()
    .row_mut(SeqKey::Push)
    .set_common(CommonOptions::new().with_vis(parse_quote!(pub(crate))));
  let (site, rule) = refusal(model.merge_fields());
  assert_eq!(rule, Rule::SeqOptionAtTypeLevel("vis"));
  assert_eq!(
    site,
    Site::item().with_entry(EntrySite::new("push", 0).with_option("vis"))
  );
}

#[test]
fn merge_a_field_row_overrides_the_type_level_switch() {
  let mut items = field("items", parse_quote!(Vec<u32>));
  items.set_shape(FieldShape::Seq(SeqShape::new()));
  items
    .families_mut()
    .seq_mut()
    .set_row(SeqKey::Remove, SeqMethodSpec::new().with_enabled(true));
  let mut model = model(vec![items]);
  model
    .defaults_mut()
    .seq_mut()
    .row_mut(SeqKey::Remove)
    .set_enabled(false);

  let merged = model.merge_field(0).unwrap();
  assert_eq!(
    merged.families().seq().row(SeqKey::Remove).enabled(),
    Some(true)
  );
}

#[test]
fn merge_a_type_level_skip_reaches_a_family_the_word_switched_on() {
  let mut items = field("items", parse_quote!(Vec<u32>));
  items.set_shape(FieldShape::Seq(SeqShape::new()));
  let mut timeout = field("timeout", parse_quote!(Option<u64>));
  timeout.set_shape(FieldShape::Optional(OptionalShape::new()));
  let mut model = model(vec![items, timeout]);
  model.defaults_mut().push_skip(Family::Take);
  model.defaults_mut().push_skip(Family::Ref);
  model.defaults_mut().push_skip(Family::Seq(SeqKey::Pop));

  let merged = model.merge_fields().unwrap();
  assert!(merged[0].families().takes().is_empty());
  assert_eq!(
    merged[0].families().seq().row(SeqKey::Pop).enabled(),
    Some(false)
  );
  assert_eq!(
    merged[0].families().seq().row(SeqKey::Push).enabled(),
    Some(true)
  );
  assert!(merged[1].families().refs().is_empty());
  assert!(merged[1].families().ref_muts().is_empty());
}

#[test]
fn merge_a_family_the_word_switched_on_inherits_like_any_other() {
  let mut items = field("items", parse_quote!(Vec<u32>));
  items.set_shape(FieldShape::Seq(SeqShape::new()));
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

fn map_field(name: &str, singular: Option<&str>) -> crate::FieldModel {
  let mut shape = MapShape::new();
  if let Some(singular) = singular {
    shape.set_singular(ident(singular));
  }
  field(name, parse_quote!(HashMap<String, u32>)).with_shape(FieldShape::Map(shape))
}

fn members_field(name: &str, singular: Option<&str>) -> crate::FieldModel {
  let mut shape = SetShape::new();
  if let Some(singular) = singular {
    shape.set_singular(ident(singular));
  }
  field(name, parse_quote!(BTreeSet<String>)).with_shape(FieldShape::Set(shape))
}

#[test]
fn inapplicable_new_tables_remain_unset_on_merge() {
  let original = model(vec![
    field("plain", parse_quote!(u8)),
    field("maybe", parse_quote!(Option<u8>)).with_shape(FieldShape::Optional(OptionalShape::new())),
    field("items", parse_quote!(Vec<u8>)).with_shape(FieldShape::Seq(SeqShape::new())),
  ]);
  let merged = original.merge_fields().unwrap();
  for field in &merged {
    for &row in MapRow::ALL {
      assert_eq!(field.families().map().row(row).enabled(), None);
    }
    for &row in SetRow::ALL {
      assert_eq!(field.families().set().row(row).enabled(), None);
    }
  }

  let vec_only = model(vec![
    field("items", parse_quote!(Vec<u8>)).with_shape(FieldShape::Seq(SeqShape::new())),
  ]);
  let first = vec_only.emit_item().unwrap().to_string();
  let fields = vec_only.merge_fields().unwrap();
  let second = vec_only
    .with_fields(fields)
    .emit_item()
    .unwrap()
    .to_string();
  assert_eq!(first, second);
}

#[test]
fn authored_false_and_options_of_an_inapplicable_table_are_refused() {
  let mut plain = field("plain", parse_quote!(u8));
  plain
    .families_mut()
    .map_mut()
    .row_mut(MapRow::Len)
    .set_enabled(false);
  assert_eq!(
    rule_of(model(vec![plain]).merge_fields()),
    Rule::NeedsShape(ShapeWord::Map, "len")
  );

  let mut plain = field("plain", parse_quote!(u8));
  plain
    .families_mut()
    .set_mut()
    .row_mut(SetRow::Len)
    .common_mut()
    .set_doc("authored".into());
  assert_eq!(
    rule_of(model(vec![plain]).merge_fields()),
    Rule::NeedsShape(ShapeWord::Set, "len")
  );
}

#[test]
fn merge_map_and_members_switch_their_default_rows_on() {
  let model = model(vec![
    map_field("scores", None),
    map_field("ranks", Some("rank")),
    members_field("tags", None),
    members_field("labels", Some("label")),
  ]);

  let merged = model.merge_fields().unwrap();
  for &row in MapRow::ALL {
    let expected = row.on_by_default();
    assert_eq!(
      merged[1].families().map().row(row).enabled(),
      Some(expected),
      "{row:?} with `item`"
    );
    assert_eq!(
      merged[0].families().map().row(row).enabled(),
      Some(expected && row != MapRow::With),
      "{row:?} without `item`"
    );
  }
  for &row in SetRow::ALL {
    let expected = row.on_by_default();
    assert_eq!(
      merged[3].families().set().row(row).enabled(),
      Some(expected),
      "{row:?} with `item`"
    );
    assert_eq!(
      merged[2].families().set().row(row).enabled(),
      Some(expected && row != SetRow::With),
      "{row:?} without `item`"
    );
  }
  for field in &merged {
    assert_eq!(
      field.families().takes().len(),
      1,
      "the word switches `take` on"
    );
    for key in SeqKey::ALL {
      assert_eq!(field.families().seq().row(key).enabled(), Some(false));
    }
  }
  // A field has one table: the other new table's rows stay unset.
  assert_eq!(
    merged[0].families().set().row(SetRow::Insert).enabled(),
    None
  );
  assert_eq!(
    merged[2].families().map().row(MapRow::Insert).enabled(),
    None
  );
}

#[test]
fn merge_a_plain_field_has_every_map_and_members_row_off() {
  let model = model(vec![field("port", parse_quote!(u16))]);
  let merged = model.merge_field(0).unwrap();
  for &row in MapRow::ALL {
    assert_eq!(merged.families().map().row(row).enabled(), None);
  }
  for &row in SetRow::ALL {
    assert_eq!(merged.families().set().row(row).enabled(), None);
  }
  assert!(merged.families().takes().is_empty());
}

#[test]
fn merge_type_level_map_and_members_give_switch_defaults_only() {
  let mut model = model(vec![
    map_field("scores", None),
    members_field("tags", None),
    field("port", parse_quote!(u16)),
  ]);
  model
    .defaults_mut()
    .map_mut()
    .row_mut(MapRow::Len)
    .set_enabled(true);
  model
    .defaults_mut()
    .map_mut()
    .row_mut(MapRow::Remove)
    .set_enabled(false);
  model
    .defaults_mut()
    .set_mut()
    .row_mut(SetRow::Contains)
    .set_enabled(true);

  let merged = model.merge_fields().unwrap();
  assert_eq!(
    merged[0].families().map().row(MapRow::Len).enabled(),
    Some(true)
  );
  assert_eq!(
    merged[0].families().map().row(MapRow::Remove).enabled(),
    Some(false)
  );
  assert_eq!(
    merged[0].families().map().row(MapRow::Insert).enabled(),
    Some(true)
  );
  assert_eq!(
    merged[1].families().set().row(SetRow::Contains).enabled(),
    Some(true)
  );
  assert_eq!(
    merged[2].families().map().row(MapRow::Len).enabled(),
    None,
    "the defaults reach `map` fields only"
  );

  // An option of a row is not a switch.
  model
    .defaults_mut()
    .set_mut()
    .row_mut(SetRow::Insert)
    .set_common(CommonOptions::new().with_vis(parse_quote!(pub(crate))));
  let (site, rule) = refusal(model.merge_fields());
  assert_eq!(
    rule,
    Rule::TableOptionAtTypeLevel(crate::ShapeWord::Set, "vis")
  );
  assert_eq!(
    site,
    Site::item().with_entry(EntrySite::new("insert", 0).with_option("vis"))
  );
}

#[test]
fn merge_a_field_row_overrides_the_type_level_map_switch() {
  let mut scores = map_field("scores", None);
  scores
    .families_mut()
    .map_mut()
    .set_row(MapRow::Remove, MapMethodSpec::new().with_enabled(true));
  let mut tags = members_field("tags", None);
  tags
    .families_mut()
    .set_mut()
    .set_row(SetRow::Len, SetMethodSpec::new().with_enabled(true));
  let mut model = model(vec![scores, tags]);
  model
    .defaults_mut()
    .map_mut()
    .row_mut(MapRow::Remove)
    .set_enabled(false);

  let merged = model.merge_fields().unwrap();
  assert_eq!(
    merged[0].families().map().row(MapRow::Remove).enabled(),
    Some(true)
  );
  assert_eq!(
    merged[1].families().set().row(SetRow::Len).enabled(),
    Some(true)
  );
}

#[test]
fn a_skip_of_a_shared_key_reaches_the_row_of_each_table() {
  // `skip(insert)` in the grammar lists the row of each table with the key.
  let mut model = model(vec![
    map_field("scores", None),
    members_field("tags", None),
    field("items", parse_quote!(Vec<u32>)).with_shape(FieldShape::Seq(SeqShape::new())),
  ]);
  model.defaults_mut().skips_extend([
    Family::Seq(SeqKey::Insert),
    Family::Map(MapRow::Insert),
    Family::Set(SetRow::Insert),
  ]);

  let merged = model.merge_fields().unwrap();
  assert_eq!(
    merged[0].families().map().row(MapRow::Insert).enabled(),
    Some(false)
  );
  assert_eq!(
    merged[1].families().set().row(SetRow::Insert).enabled(),
    Some(false)
  );
  assert_eq!(
    merged[2].families().seq().row(SeqKey::Insert).enabled(),
    Some(false)
  );
  assert_eq!(
    merged[0].families().map().row(MapRow::Remove).enabled(),
    Some(true)
  );

  // A field's own entry of a row it skips is refused.
  let mut scores = map_field("scores", None);
  scores.families_mut().push_skip(Family::Map(MapRow::Insert));
  scores
    .families_mut()
    .map_mut()
    .set_row(MapRow::Insert, MapMethodSpec::new().with_enabled(true));
  let model = super::model(vec![scores]);
  let (site, rule) = refusal(model.merge_fields());
  assert_eq!(rule, Rule::SkipWithEntry("insert"));
  assert_eq!(
    site,
    Site::field(0, Some(ident("scores"))).with_entry(EntrySite::new("insert", 0))
  );
}

#[test]
fn a_type_level_take_false_switches_off_each_tables_take() {
  let mut model = model(vec![map_field("scores", None), members_field("tags", None)]);
  model.defaults_mut().map_mut().set_take(false);

  let merged = model.merge_fields().unwrap();
  assert!(merged[0].families().takes().is_empty());
  assert_eq!(
    merged[1].families().takes().len(),
    1,
    "only the `map` fields"
  );

  // Beside a type-level `take` entry the switch is a conflict, which the field settles.
  model.defaults_mut().push_take(TakeSpec::new());
  model.defaults_mut().set_mut().set_take(false);
  let (site, rule) = refusal(model.merge_fields());
  assert_eq!(rule, Rule::SkipWithEntry("take"));
  assert_eq!(
    site,
    Site::item().with_entry(EntrySite::new("map", 0).with_option("take"))
  );
  model.fields_mut()[0].families_mut().push_skip(Family::Take);
  let (site, _) = refusal(model.merge_fields());
  assert_eq!(
    site,
    Site::item().with_entry(EntrySite::new("set", 0).with_option("take"))
  );
  model.fields_mut()[1]
    .families_mut()
    .push_take(TakeSpec::new());
  let merged = model.merge_fields().unwrap();
  assert!(merged[0].families().takes().is_empty());
  assert_eq!(merged[1].families().takes().len(), 1);
}

#[test]
fn method_vis_precedence_for_fields_and_variants() {
  let pub_crate: Visibility = parse_quote!(pub(crate));
  let pub_super: Visibility = parse_quote!(pub(super));
  let pub_all: Visibility = parse_quote!(pub);
  let priv_vis: Visibility = Visibility::Inherited;

  // Struct: entry.vis > field.method_vis > type_family_entry.vis > model.method_vis > model.vis
  let f0 = field("a", parse_quote!(u8));
  let f1 = field("b", parse_quote!(u8)).with_method_vis(pub_super.clone());
  let mut f2 = field("c", parse_quote!(u8)).with_method_vis(pub_super.clone());
  f2.families_mut()
    .push_getter(GetterSpec::new().with_common(CommonOptions::new().with_vis(pub_all.clone())));
  let mut s = model(vec![f0, f1, f2]).with_method_vis(pub_crate.clone());
  s.defaults_mut()
    .push_setter(SetterSpec::new().with_common(CommonOptions::new().with_vis(priv_vis.clone())));

  let merged = s.merge_fields().unwrap();
  // `a`: getter has no field/type vis -> inherits `model.method_vis` (`pub(crate)`).
  assert_eq!(
    merged[0].families().getters()[0].common().vis(),
    Some(&pub_crate)
  );
  // `a`: setter gets type-level vis (`priv_vis`).
  assert_eq!(
    merged[0].families().setters()[0].common().vis(),
    Some(&priv_vis)
  );
  // `b`: field.method_vis (`pub(super)`) beats both model.method_vis (getter) and type_family_entry.vis (setter).
  assert_eq!(
    merged[1].families().getters()[0].common().vis(),
    Some(&pub_super)
  );
  assert_eq!(
    merged[1].families().setters()[0].common().vis(),
    Some(&pub_super)
  );
  // `c`: entry.vis (`pub`) beats field.method_vis (`pub(super)`).
  assert_eq!(
    merged[2].families().getters()[0].common().vis(),
    Some(&pub_all)
  );
  assert_eq!(
    merged[2].families().setters()[0].common().vis(),
    Some(&pub_super)
  );

  // Enum: entry.vis > variant.method_vis > type_family_entry.vis > model.method_vis > model.vis
  let v0 = VariantModel::new(ident("A")).with_payload(parse_quote!(u8));
  let v1 = VariantModel::new(ident("B"))
    .with_payload(parse_quote!(u8))
    .with_method_vis(pub_super.clone());
  let mut v2 = VariantModel::new(ident("C"))
    .with_payload(parse_quote!(u8))
    .with_method_vis(pub_super.clone());
  v2.families_mut()
    .push_predicate(IsSpec::new().with_common(CommonOptions::new().with_vis(pub_all.clone())));
  let mut e = EnumModel::new(ident("E"))
    .with_method_vis(pub_crate.clone())
    .with_variants(vec![v0, v1, v2]);
  e.defaults_mut()
    .push_unwrap(UnwrapSpec::new().with_common(CommonOptions::new().with_vis(priv_vis.clone())));

  let merged = e.merge_variants().unwrap();
  assert_eq!(
    merged[0].families().predicates()[0].common().vis(),
    Some(&pub_crate)
  );
  assert_eq!(
    merged[0].families().unwraps()[0].common().vis(),
    Some(&priv_vis)
  );
  assert_eq!(
    merged[1].families().predicates()[0].common().vis(),
    Some(&pub_super)
  );
  assert_eq!(
    merged[1].families().unwraps()[0].common().vis(),
    Some(&pub_super)
  );
  assert_eq!(
    merged[2].families().predicates()[0].common().vis(),
    Some(&pub_all)
  );
  assert_eq!(
    merged[2].families().unwraps()[0].common().vis(),
    Some(&pub_super)
  );
}

#[test]
fn shape_scoped_take_and_replace_skips_stay_on_their_shape() {
  let seq_field =
    field("values", parse_quote!(Vec<u8>)).with_shape(FieldShape::Seq(SeqShape::new()));
  let map_field = map_field("counts", None);
  let set_field = members_field("tags", None);
  let plain_field = field("plain", parse_quote!(u8));

  // `skip(seq(take))` suppresses `take` on `seq` fields only.
  let mut m = model(vec![
    seq_field.clone(),
    map_field.clone(),
    set_field.clone(),
  ]);
  m.defaults_mut().push_skip(Family::SeqTake);
  let merged = m.merge_fields().unwrap();
  assert!(merged[0].families().takes().is_empty());
  assert_eq!(merged[1].families().takes().len(), 1);
  assert_eq!(merged[2].families().takes().len(), 1);

  // `skip(map(take))` and `skip(set(take))` stay on their own shapes.
  let mut m = model(vec![
    seq_field.clone(),
    map_field.clone(),
    set_field.clone(),
  ]);
  m.defaults_mut().push_skip(Family::MapTake);
  let merged = m.merge_fields().unwrap();
  assert_eq!(merged[0].families().takes().len(), 1);
  assert!(merged[1].families().takes().is_empty());
  assert_eq!(merged[2].families().takes().len(), 1);

  let mut m = model(vec![
    seq_field.clone(),
    map_field.clone(),
    set_field.clone(),
  ]);
  m.defaults_mut().push_skip(Family::SetTake);
  let merged = m.merge_fields().unwrap();
  assert_eq!(merged[0].families().takes().len(), 1);
  assert_eq!(merged[1].families().takes().len(), 1);
  assert!(merged[2].families().takes().is_empty());

  // Bare `skip(take)` still suppresses `take` on every shape.
  let mut m = model(vec![
    seq_field.clone(),
    map_field.clone(),
    set_field.clone(),
  ]);
  m.defaults_mut().push_skip(Family::Take);
  let merged = m.merge_fields().unwrap();
  assert!(merged[0].families().takes().is_empty());
  assert!(merged[1].families().takes().is_empty());
  assert!(merged[2].families().takes().is_empty());

  // Shape-scoped `replace` skips suppress inherited `replace` on their own shape only.
  let mut m = model(vec![seq_field, map_field, set_field, plain_field]);
  m.defaults_mut().push_replace(crate::ReplaceSpec::new());
  m.defaults_mut().push_skip(Family::SeqReplace);
  let merged = m.merge_fields().unwrap();
  assert!(merged[0].families().replaces().is_empty());
  assert_eq!(merged[1].families().replaces().len(), 1);
  assert_eq!(merged[2].families().replaces().len(), 1);
  assert_eq!(merged[3].families().replaces().len(), 1);
}
