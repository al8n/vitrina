//! One test per rule the model refuses, and the messages of the rules a grammar refuses.

use proc_macro2::Ident;
use syn::parse_quote;

use super::{field, ident, model, refusal, rule_of};
use crate::{
  AsStrSpec, ClearSpec, CommonOptions, Conversion, CtorArg, CtorModel, CtorRole, DefaultConstSpec,
  DefaultFnSpec, DefaultMode, DefaultModel, DefaultSource, EntrySite, EnumModel, Family,
  FieldDefault, FieldIdent, FieldModel, FieldShape, FnConversion, FromStrMode, FromStrSpec,
  GetterSpec, Init, MapMethodSpec, MapRow, MapShape, MaybeSetSpec, MaybeWithSpec, MutSpec,
  NameCollision, OptionShape, PinnedView, RefSpec, RenameRule, Rule, SetMethodSpec, SetRow,
  SetShape, SetterSpec, ShapeWord, Site, StringCollision, StructModel, StructShape, TakeSpec,
  TryIntoConversion, TryUnwrapSpec, UnwrapSpec, UpdateSpec, VariantModel, VariantShape, VecKey,
  VecMethodSpec, VecShape, ViewSpec, WithSpec, WithoutSpec,
};

fn constness() -> CommonOptions {
  CommonOptions::new().with_constness(true)
}

fn vec_field(name: &str) -> FieldModel {
  field(name, parse_quote!(Vec<u32>)).with_shape(FieldShape::Vec(VecShape::new()))
}

fn option_field(name: &str) -> FieldModel {
  field(name, parse_quote!(Option<u32>)).with_shape(FieldShape::Option(OptionShape::new()))
}

fn map_field(name: &str) -> FieldModel {
  field(name, parse_quote!(HashMap<String, u32>)).with_shape(FieldShape::Map(MapShape::new()))
}

fn members_field(name: &str) -> FieldModel {
  field(name, parse_quote!(BTreeSet<String>)).with_shape(FieldShape::Members(SetShape::new()))
}

fn fallible(error: bool) -> Conversion {
  let conversion = FnConversion::new(parse_quote!(parse)).with_fallible(true);
  Conversion::from(if error {
    conversion.with_error(parse_quote!(ParseError))
  } else {
    conversion
  })
}

fn unit_enum(names: &[&str]) -> EnumModel {
  let mut model = EnumModel::new(ident("Role"));
  for name in names {
    model.push_variant(VariantModel::new(ident(name)));
  }
  model
}

// ---- levels and entries ----

#[test]
fn not_at_type_level() {
  let cases: [(GetterSpec, &str); 4] = [
    (
      GetterSpec::new().with_common(CommonOptions::new().with_name(ident("n"))),
      "name",
    ),
    (
      GetterSpec::new().with_common(CommonOptions::new().with_rename(ident("n"))),
      "rename",
    ),
    (
      GetterSpec::new().with_common(CommonOptions::new().with_doc("d".into())),
      "doc",
    ),
    (
      GetterSpec::new().with_view(ViewSpec::TraitAs(parse_quote!(&str))),
      "type",
    ),
  ];
  for (entry, option) in cases {
    let mut model = model(vec![field("a", parse_quote!(u8))]);
    model.defaults_mut().push_getter(entry);
    let (site, rule) = refusal(model.check());
    assert_eq!(rule, Rule::NotAtTypeLevel(option));
    assert_eq!(
      site,
      Site::item().with_entry(EntrySite::new("get", 0).with_option(option))
    );
  }

  let mut model = model(vec![field("a", parse_quote!(u8))]);
  model
    .defaults_mut()
    .push_setter(SetterSpec::new().with_conversion(fallible(true)));
  assert_eq!(rule_of(model.check()), Rule::NotAtTypeLevel("fn"));

  let mut model = super::model(vec![field("a", parse_quote!(u8))]);
  model
    .defaults_mut()
    .push_with(WithSpec::new().with_conversion(Conversion::from(
      TryIntoConversion::new().with_error(parse_quote!(E)),
    )));
  assert_eq!(rule_of(model.check()), Rule::NotAtTypeLevel("error"));

  let mut model = EnumModel::new(ident("E"));
  model
    .defaults_mut()
    .push_unwrap(UnwrapSpec::new().with_common(CommonOptions::new().with_rename(ident("x"))));
  assert_eq!(rule_of(model.check()), Rule::NotAtTypeLevel("rename"));
}

#[test]
fn skip_with_entry() {
  let mut model = model(vec![field("a", parse_quote!(u8))]);
  model.fields_mut()[0]
    .families_mut()
    .push_skip(Family::Set)
    .push_setter(SetterSpec::new());
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::SkipWithEntry("set"));
  assert_eq!(
    site,
    Site::field(0, Some(ident("a"))).with_entry(EntrySite::new("set", 0))
  );

  let mut model = super::model(vec![field("a", parse_quote!(u8))]);
  model.fields_mut()[0]
    .families_mut()
    .set_skip_all(true)
    .push_mut(MutSpec::new());
  assert_eq!(rule_of(model.check()), Rule::SkipWithEntry("mut"));

  let mut model = super::model(vec![field("a", parse_quote!(u8))]);
  model
    .defaults_mut()
    .push_skip(Family::With)
    .push_with(WithSpec::new());
  assert_eq!(rule_of(model.check()), Rule::SkipWithEntry("with"));

  let mut model = super::model(vec![vec_field("items")]);
  model.fields_mut()[0]
    .families_mut()
    .push_skip(Family::Vec(VecKey::Len))
    .vec_mut()
    .set_row(VecKey::Len, VecMethodSpec::new().with_enabled(true));
  assert_eq!(rule_of(model.check()), Rule::SkipWithEntry("len"));
}

#[test]
fn duplicate_entry() {
  // Disjoint unnamed entries of one family on a field merge in declaration order,
  // appending list options (`attrs`, `bounds`), while repeating a single-value option is refused.
  let mut merged_model = model(vec![field("a", parse_quote!(u8))]);
  merged_model.fields_mut()[0]
    .families_mut()
    .push_getter(
      GetterSpec::new().with_common(
        CommonOptions::new()
          .with_constness(true)
          .with_attr(parse_quote!(#[inline])),
      ),
    )
    .push_getter(
      GetterSpec::new().with_common(
        CommonOptions::new()
          .with_vis(parse_quote!(pub))
          .with_attr(parse_quote!(#[must_use])),
      ),
    )
    .push_setter(SetterSpec::new())
    .push_setter(SetterSpec::new().with_common(constness()));
  let merged = merged_model.merge_field(0).unwrap();
  assert_eq!(merged.families().getters().len(), 1);
  let g = &merged.families().getters()[0];
  assert_eq!(g.common().constness(), Some(true));
  assert_eq!(g.common().vis(), Some(&parse_quote!(pub)));
  assert_eq!(g.common().attrs().len(), 2);
  assert_eq!(merged.families().setters().len(), 1);
  assert_eq!(
    merged.families().setters()[0].common().constness(),
    Some(true)
  );

  let mut dup_opt = model(vec![field("a", parse_quote!(u8))]);
  dup_opt.fields_mut()[0]
    .families_mut()
    .push_setter(SetterSpec::new().with_common(constness()))
    .push_setter(SetterSpec::new().with_common(constness()));
  let (site, rule) = refusal(dup_opt.check());
  assert_eq!(rule, Rule::DuplicateOption("const"));
  assert_eq!(
    site.entry(),
    Some(&EntrySite::new("set", 1).with_option("const"))
  );

  let mut dup_view = model(vec![field("a", parse_quote!(u8))]);
  dup_view.fields_mut()[0]
    .families_mut()
    .push_getter(GetterSpec::new().with_view(ViewSpec::ByCopy))
    .push_getter(GetterSpec::new().with_view(ViewSpec::ByRef));
  let (site, rule) = refusal(dup_view.check());
  assert_eq!(rule, Rule::DuplicateOption("by"));
  assert_eq!(
    site.entry(),
    Some(&EntrySite::new("get", 1).with_option("by"))
  );

  let mut dup_conv = model(vec![field("a", parse_quote!(u8))]);
  dup_conv.fields_mut()[0]
    .families_mut()
    .push_setter(SetterSpec::new().with_conversion(Conversion::Into))
    .push_setter(SetterSpec::new().with_conversion(Conversion::Into));
  let (site, rule) = refusal(dup_conv.check());
  assert_eq!(rule, Rule::DuplicateOption("into"));
  assert_eq!(
    site.entry(),
    Some(&EntrySite::new("set", 1).with_option("into"))
  );

  // Two entries of the same family at type level remain `DuplicateEntry`.
  let mut model = super::model(vec![field("a", parse_quote!(u8))]);
  model
    .defaults_mut()
    .push_take(TakeSpec::new())
    .push_take(TakeSpec::new());
  assert_eq!(rule_of(model.check()), Rule::DuplicateEntry("take"));
}

#[test]
fn option_not_allowed() {
  let mut model = model(vec![vec_field("items")]);
  model.fields_mut()[0].families_mut().vec_mut().set_row(
    VecKey::Push,
    VecMethodSpec::new().with_common(CommonOptions::new().with_name(ident("add"))),
  );
  assert_eq!(rule_of(model.check()), Rule::OptionNotAllowed("name"));

  let mut model = super::model(vec![]);
  model.push_ctor(
    CtorModel::new(ident("new")).with_common(CommonOptions::new().with_rename(ident("make"))),
  );
  assert_eq!(rule_of(model.check()), Rule::OptionNotAllowed("rename"));

  let mut model = super::model(vec![
    field("a", parse_quote!(u8)).with_ctor_role(CtorRole::new().with_conversion(fallible(true))),
  ]);
  model.push_ctor(CtorModel::new(ident("try_new")).with_error(parse_quote!(E)));
  assert_eq!(rule_of(model.check()), Rule::OptionNotAllowed("error"));

  let default = FieldDefault::new(DefaultSource::Default)
    .with_func(DefaultFnSpec::new().with_common(CommonOptions::new().with_rename(ident("x"))));
  let model = super::model(vec![field("a", parse_quote!(u8)).with_default(default)]);
  assert_eq!(rule_of(model.check()), Rule::OptionNotAllowed("rename"));

  let default = FieldDefault::new(DefaultSource::Default)
    .with_constant(DefaultConstSpec::new().with_common(constness()));
  let model = super::model(vec![field("a", parse_quote!(u8)).with_default(default)]);
  assert_eq!(rule_of(model.check()), Rule::OptionNotAllowed("const"));

  let default = FieldDefault::new(DefaultSource::Value(parse_quote!(0))).with_constant(
    DefaultConstSpec::new().with_common(CommonOptions::new().with_bound(parse_quote!(T: Copy))),
  );
  let model = super::model(vec![field("a", parse_quote!(u8)).with_default(default)]);
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::OptionNotAllowed("bound"));
  assert_eq!(
    site,
    Site::field(0, Some(ident("a"))).with_entry(EntrySite::new("default", 0).with_option("bound"))
  );

  let model = unit_enum(&["A"])
    .with_as_str(AsStrSpec::new().with_common(CommonOptions::new().with_name(ident("x"))));
  assert_eq!(rule_of(model.check()), Rule::OptionNotAllowed("name"));
}

#[test]
fn family_on_unit_struct() {
  let mut model = StructModel::new(ident("Unit"), StructShape::Unit);
  assert!(model.check().is_ok());
  model.defaults_mut().push_setter(SetterSpec::new());
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::FamilyOnUnitStruct("set"));
  assert_eq!(site, Site::item().with_entry(EntrySite::new("set", 0)));
}

#[test]
fn tuple_field_needs_rename() {
  let tuple = |fields: Vec<FieldModel>| {
    StructModel::new(ident("Pair"), StructShape::Tuple).with_fields(fields)
  };
  let first = FieldModel::new(FieldIdent::Index(0), parse_quote!(u8));
  let second = FieldModel::new(FieldIdent::Index(1), parse_quote!(u8));

  // A newtype names its only field `inner`.
  assert!(tuple(vec![first.clone()]).check().is_ok());

  let (site, rule) = refusal(tuple(vec![first.clone(), second.clone()]).check());
  assert_eq!(rule, Rule::TupleFieldNeedsRename);
  assert_eq!(site, Site::field(0, None));

  let renamed = |field: FieldModel, stem: &str| field.with_rename(ident(stem));
  assert!(
    tuple(vec![
      renamed(first.clone(), "x"),
      renamed(second.clone(), "y")
    ])
    .check()
    .is_ok()
  );

  // A field that generates nothing needs no name, until it is a constructor parameter.
  let mut silent = second.clone();
  silent.families_mut().set_skip_all(true);
  let model = tuple(vec![renamed(first, "x"), silent]);
  assert!(model.check().is_ok());
  let model = model.with_ctor(CtorModel::new(ident("new")));
  assert_eq!(rule_of(model.check()), Rule::TupleFieldNeedsRename);
}

#[test]
fn reserved_names_are_refused() {
  // Every identifier of the user's that the emitters receive is refused when it begins with
  // `__vitrina`, without its `r#` and without regard to ASCII case. The generated parameters are
  // among them, so an item that declares one is refused before any family asks for it.
  let reserved = |name: &str| Rule::ReservedName(syn::parse_str::<Ident>(name).unwrap());

  let mut generic = model(vec![field("a", parse_quote!(u8))]);
  generic.set_generics(parse_quote!(<__VitrinaV>));
  let (site, rule) = refusal(generic.check());
  assert_eq!((site, rule), (Site::item(), reserved("__VitrinaV")));
  generic.set_generics(parse_quote!(<const __VitrinaI: usize>));
  assert_eq!(rule_of(generic.check()), reserved("__VitrinaI"));
  generic.set_generics(parse_quote!(<'__vitrina_a, T>));
  assert_eq!(rule_of(generic.check()), reserved("__vitrina_a"));

  let named = model(vec![field("__vitrina_x", parse_quote!(u8))]);
  assert_eq!(
    refusal(named.check()),
    (
      Site::field(0, Some(ident("__vitrina_x"))),
      reserved("__vitrina_x")
    )
  );
  let raw_and_cased = model(vec![FieldModel::new(
    FieldIdent::Named(syn::parse_str("r#__VITRINA_X").unwrap()),
    parse_quote!(u8),
  )]);
  assert_eq!(rule_of(raw_and_cased.check()), reserved("r#__VITRINA_X"));
  let renamed = model(vec![
    field("a", parse_quote!(u8)).with_rename(ident("__vitrina_a")),
  ]);
  assert_eq!(rule_of(renamed.check()), reserved("__vitrina_a"));

  let mut entry = field("a", parse_quote!(u8));
  entry.families_mut().push_getter(
    GetterSpec::new().with_common(CommonOptions::new().with_name(ident("__vitrina_get"))),
  );
  let (site, rule) = refusal(model(vec![entry]).check());
  assert_eq!(rule, reserved("__vitrina_get"));
  assert_eq!(
    site,
    Site::field(0, Some(ident("a"))).with_entry(EntrySite::new("get", 0).with_option("name"))
  );

  let helper =
    field("a", parse_quote!(u8)).with_default(FieldDefault::new(DefaultSource::Default).with_func(
      DefaultFnSpec::new().with_common(CommonOptions::new().with_name(ident("__vitrina_d"))),
    ));
  assert_eq!(
    rule_of(model(vec![helper]).check()),
    reserved("__vitrina_d")
  );

  let singular = vec_field("items").with_shape(FieldShape::Vec(
    VecShape::new().with_singular(ident("__vitrina_item")),
  ));
  assert_eq!(
    rule_of(model(vec![singular]).check()),
    reserved("__vitrina_item")
  );

  let ctor =
    model(vec![field("a", parse_quote!(u8))]).with_ctor(CtorModel::new(ident("__vitrina_new")));
  assert_eq!(rule_of(ctor.check()), reserved("__vitrina_new"));
  let arg = model(vec![field("a", parse_quote!(u8))]).with_ctor(
    CtorModel::new(ident("new"))
      .with_arg(CtorArg::new(ident("__vitrina_cap"), parse_quote!(usize))),
  );
  assert_eq!(
    refusal(arg.check()),
    (
      Site::item().with_entry(EntrySite::new("new", 0).with_option("args")),
      reserved("__vitrina_cap")
    )
  );

  let mut lifetime = unit_enum(&["A"]).with_parse(FromStrSpec::new());
  lifetime.set_generics(parse_quote!(<'__vitrina>));
  assert_eq!(rule_of(lifetime.check()), reserved("__vitrina"));
  let variant = unit_enum(&["__VitrinaA"]);
  assert_eq!(rule_of(variant.check()), reserved("__VitrinaA"));
  let error_name =
    unit_enum(&["A"]).with_parse(FromStrSpec::new().with_error(ident("__VitrinaError")));
  assert_eq!(rule_of(error_name.check()), reserved("__VitrinaError"));

  // A name that only contains the prefix, or is shorter than it, is the user's.
  let fine = model(vec![
    field("my__vitrina", parse_quote!(u8)),
    field("__vit", parse_quote!(u8)),
  ]);
  assert!(fine.check().is_ok());
}

#[test]
fn generated_helper_names_may_repeat_under_exclusive_cfgs() {
  // Same-named generated items under `cfg`s the user makes exclusive pass, and a real overlap is
  // rustc's duplicate definition. The emitters refuse only a pair that collides wherever both
  // exist: the same `cfg` text, or one of the two without any.
  let gated = |name: &str, cfg: syn::Attribute| {
    field(name, parse_quote!(u8))
      .with_cfgs(vec![cfg])
      .with_default(FieldDefault::new(DefaultSource::Default).with_func(
        DefaultFnSpec::new().with_common(CommonOptions::new().with_name(ident("shared"))),
      ))
  };
  let exclusive = model(vec![
    gated("a", parse_quote!(#[cfg(unix)])),
    gated("b", parse_quote!(#[cfg(not(unix))])),
  ]);
  assert!(exclusive.check().is_ok());
  assert!(exclusive.emit_item().is_ok());

  let same = model(vec![
    gated("a", parse_quote!(#[cfg(unix)])),
    gated("b", parse_quote!(#[cfg(unix)])),
  ]);
  assert!(same.check().is_ok());
  assert!(matches!(
    rule_of(same.emit_item()),
    Rule::NameCollision(collision) if collision.name() == "shared"
  ));

  // A default constant against a default function, and a default function against a constructor,
  // the second of each pair `cfg`-gated and the first not.
  let constant = field("a", parse_quote!(u8)).with_default(
    FieldDefault::new(DefaultSource::Default).with_constant(
      DefaultConstSpec::new().with_common(CommonOptions::new().with_name(ident("default_b"))),
    ),
  );
  let func = field("b", parse_quote!(u8))
    .with_cfgs(vec![parse_quote!(#[cfg(any())])])
    .with_default(FieldDefault::new(DefaultSource::Default).with_func(DefaultFnSpec::new()));
  let pair = model(vec![constant, func]);
  assert!(pair.check().is_ok());
  assert!(matches!(
    rule_of(pair.emit_item()),
    Rule::NameCollision(collision) if collision.name() == "default_b"
  ));
  let make =
    field("a", parse_quote!(u8))
      .with_default(FieldDefault::new(DefaultSource::Default).with_func(
        DefaultFnSpec::new().with_common(CommonOptions::new().with_name(ident("make"))),
      ));
  let ctor = CtorModel::new(ident("make"))
    .with_common(CommonOptions::new().with_attrs(vec![parse_quote!(#[cfg(any())])]));
  assert!(matches!(
    rule_of(model(vec![make]).with_ctor(ctor).emit_item()),
    Rule::NameCollision(collision) if collision.name() == "make"
  ));
}

#[test]
fn reserved_identifiers_in_the_users_syntax_are_refused() {
  // The model checks every expression, path, type and bound for reserved identifiers. An
  // initialiser that reads `__vitrina_count`, the builder's binding of the parameter `count`,
  // would read the argument.
  let reserved = |name: &str| Rule::ReservedName(syn::parse_str::<Ident>(name).unwrap());
  let new = || CtorModel::new(ident("new"));
  let reads_the_binding = model(vec![
    field("count", parse_quote!(u8)),
    field("other", parse_quote!(u8))
      .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(__vitrina_count)))),
  ])
  .with_ctor(new());
  assert_eq!(
    refusal(reads_the_binding.check()),
    (
      Site::field(1, Some(ident("other"))).with_entry(EntrySite::new("new", 0).with_option("init")),
      reserved("__vitrina_count")
    )
  );

  let typed = model(vec![field("v", parse_quote!(Vec<__VitrinaV>))]);
  assert_eq!(
    refusal(typed.check()),
    (Site::field(0, Some(ident("v"))), reserved("__VitrinaV"))
  );
  let borrowed = model(vec![field("v", parse_quote!(&'__vitrina str))]);
  assert_eq!(rule_of(borrowed.check()), reserved("__vitrina"));

  let mut bounded = field("a", parse_quote!(u8));
  bounded.families_mut().push_setter(
    SetterSpec::new().with_common(CommonOptions::new().with_bound(parse_quote!(__VitrinaV: Clone))),
  );
  assert_eq!(
    refusal(model(vec![bounded]).check()),
    (
      Site::field(0, Some(ident("a"))).with_entry(EntrySite::new("set", 0).with_option("bound")),
      reserved("__VitrinaV")
    )
  );

  let mut pinned = field("a", parse_quote!(String));
  pinned
    .families_mut()
    .push_getter(
      GetterSpec::new().with_view(ViewSpec::Pinned(PinnedView::new(
        parse_quote!(&str),
        parse_quote!(__vitrina_inner),
      ))),
    );
  assert_eq!(
    refusal(model(vec![pinned]).check()),
    (
      Site::field(0, Some(ident("a"))).with_entry(EntrySite::new("get", 0).with_option("fn")),
      reserved("__vitrina_inner")
    )
  );

  let defaulted = field("a", parse_quote!(u8)).with_default(FieldDefault::new(
    DefaultSource::Value(parse_quote!(__vitrina_seed + 1)),
  ));
  assert_eq!(
    refusal(model(vec![defaulted]).check()),
    (
      Site::field(0, Some(ident("a")))
        .with_entry(EntrySite::new("default", 0).with_option("value")),
      reserved("__vitrina_seed")
    )
  );
  let initialised = field("a", parse_quote!(u8))
    .with_ctor_role(CtorRole::new().with_init(Init::Path(parse_quote!(__vitrina_make))));
  assert_eq!(
    rule_of(model(vec![initialised]).with_ctor(new()).check()),
    reserved("__vitrina_make")
  );
  let converted = field("a", parse_quote!(u8)).with_ctor_role(CtorRole::new().with_conversion(
    Conversion::from(FnConversion::new(parse_quote!(__vitrina_parse))),
  ));
  assert_eq!(
    refusal(model(vec![converted]).with_ctor(new()).check()),
    (
      Site::field(0, Some(ident("a"))).with_entry(EntrySite::new("new", 0).with_option("fn")),
      reserved("__vitrina_parse")
    )
  );

  let fallible =
    model(vec![field("a", parse_quote!(u8))]).with_ctor(new().with_error(parse_quote!(__VitrinaE)));
  assert_eq!(
    refusal(fallible.check()),
    (
      Site::item().with_entry(EntrySite::new("new", 0).with_option("error")),
      reserved("__VitrinaE")
    )
  );
  let argued = model(vec![field("a", parse_quote!(u8))])
    .with_ctor(new().with_arg(CtorArg::new(ident("cap"), parse_quote!(__vitrina::Cap))));
  assert_eq!(rule_of(argued.check()), reserved("__vitrina"));
  let ctor_bound = model(vec![field("a", parse_quote!(u8))]).with_ctor(
    new().with_common(CommonOptions::new().with_bound(parse_quote!(u8: __VitrinaTrait))),
  );
  assert_eq!(rule_of(ctor_bound.check()), reserved("__VitrinaTrait"));
  let default_bound = model(vec![field("a", parse_quote!(u8))])
    .with_default(DefaultModel::new().with_bound(parse_quote!(u8: __VitrinaTrait)));
  assert_eq!(rule_of(default_bound.check()), reserved("__VitrinaTrait"));

  let mut clause = model(vec![field("a", parse_quote!(T))]);
  let mut generics: syn::Generics = parse_quote!(<T>);
  generics.where_clause = Some(parse_quote!(where T: __VitrinaTrait));
  clause.set_generics(generics);
  assert_eq!(
    refusal(clause.check()),
    (Site::item(), reserved("__VitrinaTrait"))
  );
  let runtime =
    model(vec![field("a", parse_quote!(u8))]).with_crate_path(parse_quote!(::__vitrina_rt));
  assert_eq!(rule_of(runtime.check()), reserved("__vitrina_rt"));

  let mut payload = unit_enum(&["A"]);
  payload.push_variant(VariantModel::new(ident("B")).with_payload(parse_quote!(__VitrinaX)));
  assert_eq!(
    refusal(payload.check()),
    (Site::variant(1, ident("B")), reserved("__VitrinaX"))
  );

  // An identifier that only contains the prefix, and a string that holds it, are the user's.
  let fine = model(vec![
    field("a", parse_quote!(my__vitrina::T)),
    field("b", parse_quote!(&'static str)).with_default(FieldDefault::new(DefaultSource::Value(
      parse_quote!("__vitrina"),
    ))),
  ]);
  assert!(fine.check().is_ok());
}

#[test]
fn direct_field_bounds_are_checked_even_when_the_field_is_skipped() {
  let mut value = field("value", parse_quote!(u8))
    .with_bound(parse_quote!(T: Clone))
    .with_bound(parse_quote!(__vitrina_bad: Copy));
  value.families_mut().set_skip_all(true);
  let bounded_model = model(vec![value]).with_generics(parse_quote!(<T>));
  assert_eq!(
    refusal(bounded_model.check()),
    (
      Site::field(0, Some(ident("value"))).with_entry(EntrySite::new("bound", 1)),
      Rule::ReservedName(ident("__vitrina_bad")),
    )
  );

  let opaque = field("value", parse_quote!(u8))
    .with_bound(parse_quote!(T: Trait<{ opaque!(__vitrina_hidden) }>));
  assert!(
    model(vec![opaque])
      .with_generics(parse_quote!(<T>))
      .check()
      .is_ok()
  );
}

#[test]
fn the_tokens_of_a_macro_call_are_the_users() {
  // vitrina cannot read what a macro expands to: the names among a macro's tokens and a format
  // string's captures are the user's to keep off the reserved prefix, and literal data is never
  // read. The macro's path is the user's syntax, and after a keyword `!` is a negation, whose
  // operand is read.
  let reserved = |name: &str| Rule::ReservedName(syn::parse_str::<Ident>(name).unwrap());
  let with_init = |init: syn::Expr| {
    model(vec![
      field("count", parse_quote!(u8)),
      field("label", parse_quote!(String))
        .with_ctor_role(CtorRole::new().with_init(Init::Value(init))),
    ])
    .with_ctor(CtorModel::new(ident("new")))
  };
  for fine in [
    parse_quote!(format!("{}", "{__vitrina_count}")),
    parse_quote!(format!("{__vitrina_count}")),
    parse_quote!(::std::string::String::from(stringify!(__vitrina_count))),
    parse_quote!(::std::string::String::from(r#mut!(__vitrina_count))),
  ] {
    assert!(with_init(fine).check().is_ok());
  }
  for (init, name) in [
    (parse_quote!(__vitrina_label!()), "__vitrina_label"),
    (
      parse_quote!(if !(__vitrina_count > 0) { 1 } else { 2 }),
      "__vitrina_count",
    ),
    (
      parse_quote!(match !(__vitrina_flag) {
        _ => 0,
      }),
      "__vitrina_flag",
    ),
  ] {
    assert_eq!(rule_of(with_init(init).check()), reserved(name));
  }
}

#[test]
fn a_generic_parameter_named_like_the_item_is_refused() {
  // `impl<State> State<State>` names the parameter where it means the item (E0109), and a const
  // parameter in its place does the same (E0747).
  let mut model = StructModel::new(ident("State"), StructShape::Named)
    .with_fields(vec![field("state", parse_quote!(State))]);
  model.set_generics(parse_quote!(<State>));
  assert_eq!(
    refusal(model.check()),
    (Site::item(), Rule::ParamNamedLikeItem(ident("State")))
  );
  model.set_generics(parse_quote!(<const r#State: usize>));
  assert_eq!(
    rule_of(model.check()),
    Rule::ParamNamedLikeItem(syn::parse_str("r#State").unwrap())
  );
  let mut enumeration = EnumModel::new(ident("Kind"));
  enumeration.push_variant(VariantModel::new(ident("A")).with_payload(parse_quote!(Kind)));
  enumeration.set_generics(parse_quote!(<Kind>));
  assert_eq!(
    rule_of(enumeration.check()),
    Rule::ParamNamedLikeItem(ident("Kind"))
  );

  // Another name, or the item's name in another case, is fine.
  model.set_generics(parse_quote!(<S>));
  assert!(model.check().is_ok());
  model.set_generics(parse_quote!(<STATE>));
  assert!(model.check().is_ok());
  assert!(
    Rule::ParamNamedLikeItem(ident("State"))
      .to_string()
      .contains("it would hide the item")
  );
}

#[test]
fn duplicate_ctor_args_are_refused() {
  // Two extra arguments with one name, whatever the constructor's `cfg`s.
  let duplicated = |attrs: Vec<syn::Attribute>| {
    model(vec![field("a", parse_quote!(u8))]).with_ctor(
      CtorModel::new(ident("new"))
        .with_common(CommonOptions::new().with_attrs(attrs))
        .with_arg(CtorArg::new(ident("x"), parse_quote!(u8)))
        .with_arg(CtorArg::new(
          syn::parse_str("r#x").unwrap(),
          parse_quote!(u16),
        )),
    )
  };
  for attrs in [vec![], vec![parse_quote!(#[cfg(any())])]] {
    assert_eq!(
      refusal(duplicated(attrs).check()),
      (
        Site::item().with_entry(EntrySite::new("new", 0).with_option("args")),
        Rule::DuplicateArg(syn::parse_str("r#x").unwrap())
      )
    );
  }
  assert!(
    Rule::DuplicateArg(ident("x"))
      .to_string()
      .contains("two extra arguments")
  );
}

#[test]
fn a_constructor_parameter_named_like_a_generic_parameter_is_refused() {
  // `fn new(n: usize)` under `impl<const n: usize>` reads the pattern `n` as the constant (E0158),
  // and a type parameter with the same unrawed name is also refused.
  let mut buffer =
    model(vec![field("n", parse_quote!(usize))]).with_ctor(CtorModel::new(ident("new")));
  buffer.set_generics(parse_quote!(<const n: usize>));
  assert_eq!(
    refusal(buffer.check()),
    (
      Site::field(0, Some(ident("n"))),
      Rule::ParamNamedLikeGeneric(ident("n"))
    )
  );
  assert!(
    Rule::ParamNamedLikeGeneric(ident("n"))
      .to_string()
      .contains("E0158")
  );
  let mut typed = model(vec![field("T", parse_quote!(T))]).with_ctor(CtorModel::new(ident("new")));
  typed.set_generics(parse_quote!(<T>));
  assert_eq!(
    refusal(typed.check()),
    (
      Site::field(0, Some(ident("T"))),
      Rule::ParamNamedLikeGeneric(ident("T"))
    )
  );

  // A `rename` names the parameter otherwise, and a field that is no parameter takes none.
  let mut renamed = model(vec![
    field("n", parse_quote!(usize)).with_rename(ident("len")),
  ])
  .with_ctor(CtorModel::new(ident("new")));
  renamed.set_generics(parse_quote!(<const n: usize>));
  assert!(renamed.check().is_ok());
  let mut initialised =
    model(vec![field("n", parse_quote!(usize)).with_ctor_role(
      CtorRole::new().with_init(Init::Value(parse_quote!(0))),
    )])
    .with_ctor(CtorModel::new(ident("new")));
  initialised.set_generics(parse_quote!(<const n: usize>));
  assert!(initialised.check().is_ok());

  // The field `r#type` is the parameter `r#type`, compared as `type`: `type_` is another name.
  let keyword = || {
    model(vec![FieldModel::new(
      FieldIdent::Named(syn::parse_str("r#type").unwrap()),
      parse_quote!(usize),
    )])
    .with_ctor(CtorModel::new(ident("new")))
  };
  let mut taken = keyword();
  taken.set_generics(parse_quote!(<const r#type: usize>));
  assert_eq!(
    rule_of(taken.check()),
    Rule::ParamNamedLikeGeneric(syn::parse_str("r#type").unwrap())
  );
  let mut apart = keyword();
  apart.set_generics(parse_quote!(<const type_: usize>));
  assert!(apart.check().is_ok());

  // An extra argument takes its own name, against type parameters too.
  for generics in [parse_quote!(<const n: usize>), parse_quote!(<n>)] {
    let mut argued =
      model(vec![field("len", parse_quote!(usize)).with_ctor_role(
        CtorRole::new().with_init(Init::Value(parse_quote!(0))),
      )])
      .with_ctor(
        CtorModel::new(ident("new")).with_arg(CtorArg::new(ident("n"), parse_quote!(usize))),
      );
    argued.set_generics(generics);
    assert_eq!(
      refusal(argued.check()),
      (
        Site::item().with_entry(EntrySite::new("new", 0).with_option("args")),
        Rule::ParamNamedLikeGeneric(ident("n"))
      )
    );
  }
}

// ---- getters ----

#[test]
fn const_on_bare_generic() {
  for role in [Family::Get, Family::Mut, Family::Ref, Family::RefMut] {
    let mut model = model(vec![field("any", parse_quote!(T))]);
    model.set_generics(parse_quote!(<T>));
    let families = model.fields_mut()[0].families_mut();
    match role {
      Family::Get => {
        families.push_getter(GetterSpec::new().with_common(constness()));
      }
      Family::Mut => {
        families.push_mut(MutSpec::new().with_common(constness()));
      }
      Family::Ref => {
        families.push_ref(RefSpec::new().with_common(constness()));
      }
      _ => {
        families.push_ref_mut(crate::RefMutSpec::new().with_common(constness()));
      }
    }
    let (site, rule) = refusal(model.check());
    assert_eq!(rule, Rule::ConstOnBareGeneric, "{role:?}");
    assert_eq!(
      site.entry(),
      Some(&EntrySite::new(role.word(), 0).with_option("const"))
    );
  }
}

#[test]
fn inside_option_without_option() {
  let pinned = PinnedView::new(parse_quote!(&str), parse_quote!(String::as_str));
  let mut model = model(vec![field("a", parse_quote!(Option<String>))]);
  model.fields_mut()[0].families_mut().push_getter(
    GetterSpec::new().with_view(ViewSpec::Pinned(pinned.clone().with_inside_option(true))),
  );
  assert_eq!(rule_of(model.check()), Rule::InsideOptionWithoutOption);

  model.fields_mut()[0].set_shape(FieldShape::Option(OptionShape::new()));
  assert!(model.check().is_ok());
}

// ---- setters and the other mutators ----

#[test]
fn const_with_into() {
  for conversion in [Conversion::Into, Conversion::from(TryIntoConversion::new())] {
    let mut model = model(vec![field("a", parse_quote!(String))]);
    model
      .defaults_mut()
      .push_setter(SetterSpec::new().with_common(constness()));
    model.fields_mut()[0]
      .families_mut()
      .push_setter(SetterSpec::new().with_conversion(conversion));
    let (site, rule) = refusal(model.check());
    assert_eq!(rule, Rule::ConstWithInto);
    assert_eq!(
      site.entry(),
      Some(&EntrySite::new("set", 0).with_option("const"))
    );
  }

  // In a `const` constructor.
  let model = super::model(vec![
    field("a", parse_quote!(String))
      .with_ctor_role(CtorRole::new().with_conversion(Conversion::Into)),
  ])
  .with_ctor(CtorModel::new(ident("new")).with_common(constness()));
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::ConstWithInto);
  assert_eq!(
    site.entry(),
    Some(&EntrySite::new("new", 0).with_option("into"))
  );
}

#[test]
fn try_without_error() {
  let mut model = model(vec![field("a", parse_quote!(u16))]);
  model.fields_mut()[0]
    .families_mut()
    .push_with(WithSpec::new().with_conversion(fallible(false)));
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::TryWithoutError);
  assert_eq!(
    site.entry(),
    Some(&EntrySite::new("with", 0).with_option("try"))
  );

  model.fields_mut()[0]
    .families_mut()
    .set_withs(vec![WithSpec::new().with_conversion(fallible(true))]);
  assert!(model.check().is_ok());
}

#[test]
fn error_without_try() {
  let conversion =
    Conversion::from(FnConversion::new(parse_quote!(parse)).with_error(parse_quote!(ParseError)));
  let mut model = model(vec![field("a", parse_quote!(u16))]);
  model.fields_mut()[0]
    .families_mut()
    .push_setter(SetterSpec::new().with_conversion(conversion));
  assert_eq!(rule_of(model.check()), Rule::ErrorWithoutTry);
}

#[test]
fn const_update() {
  let mut model = model(vec![field("a", parse_quote!(u16))]);
  model
    .defaults_mut()
    .push_update(UpdateSpec::new().with_common(constness()));
  assert_eq!(rule_of(model.check()), Rule::ConstUpdate);
}

#[test]
fn const_clear() {
  let mut model = model(vec![field("a", parse_quote!(u16)), vec_field("items")]);
  model.fields_mut()[0]
    .families_mut()
    .push_clear(ClearSpec::new().with_common(constness()));
  assert_eq!(rule_of(model.check()), Rule::ConstClear("clear"));

  let mut model = super::model(vec![vec_field("items")]);
  model.fields_mut()[0]
    .families_mut()
    .push_without(WithoutSpec::new().with_common(constness()));
  assert_eq!(rule_of(model.check()), Rule::ConstClear("without"));

  // Under `option` it assigns `None`, which may be const.
  let mut model = super::model(vec![option_field("timeout")]);
  model
    .defaults_mut()
    .push_clear(ClearSpec::new().with_common(constness()));
  model
    .defaults_mut()
    .push_without(WithoutSpec::new().with_common(constness()));
  assert!(model.check().is_ok());
}

#[test]
fn const_take() {
  let mut model = model(vec![option_field("timeout")]);
  model.fields_mut()[0]
    .families_mut()
    .push_take(TakeSpec::new().with_common(constness()));
  assert_eq!(rule_of(model.check()), Rule::ConstTake);
}

// ---- the shape words ----

#[test]
fn needs_option() {
  let mut model = model(vec![field("a", parse_quote!(Option<u8>))]);
  model.fields_mut()[0]
    .families_mut()
    .push_maybe_set(MaybeSetSpec::new());
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::NeedsOption("maybe_set"));
  assert_eq!(site.entry(), Some(&EntrySite::new("maybe_set", 0)));

  let mut model = super::model(vec![field("a", parse_quote!(Option<u8>))]);
  model.fields_mut()[0]
    .families_mut()
    .push_maybe_with(MaybeWithSpec::new());
  assert_eq!(rule_of(model.check()), Rule::NeedsOption("maybe_with"));
}

#[test]
fn wrap_without_option() {
  let mut model = model(vec![field("a", parse_quote!(Option<u8>))]);
  model.fields_mut()[0]
    .families_mut()
    .push_setter(SetterSpec::new().with_wrap_some(true));
  assert_eq!(rule_of(model.check()), Rule::WrapWithoutOption);
}

#[test]
fn needs_vec() {
  let mut model = model(vec![field("a", parse_quote!(Vec<u8>))]);
  model.fields_mut()[0]
    .families_mut()
    .vec_mut()
    .set_row(VecKey::Remove, VecMethodSpec::new().with_enabled(false));
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::NeedsVec("remove"));
  assert_eq!(site.entry(), Some(&EntrySite::new("remove", 0)));
}

#[test]
fn vec_option_at_type_level() {
  let mut model = model(vec![vec_field("items")]);
  model.defaults_mut().vec_mut().set_row(
    VecKey::Pop,
    VecMethodSpec::new().with_common(CommonOptions::new().with_doc("d".into())),
  );
  assert_eq!(rule_of(model.check()), Rule::VecOptionAtTypeLevel("doc"));

  // `item` at type level has no place in the model; a grammar refuses it with this rule.
  assert!(
    Rule::VecOptionAtTypeLevel("item")
      .to_string()
      .contains("`item` belongs on a field")
  );
}

#[test]
fn const_vec_method() {
  let mut model = model(vec![vec_field("items")]);
  model.fields_mut()[0]
    .families_mut()
    .vec_mut()
    .set_row(VecKey::Push, VecMethodSpec::new().with_common(constness()));
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::ConstVecMethod("push"));
  assert_eq!(
    site.entry(),
    Some(&EntrySite::new("push", 0).with_option("const"))
  );
}

#[test]
fn append_without_item() {
  let mut model = model(vec![vec_field("items")]);
  model.fields_mut()[0]
    .families_mut()
    .vec_mut()
    .set_row(VecKey::With, VecMethodSpec::new().with_enabled(true));
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::AppendWithoutItem);
  assert_eq!(
    site,
    Site::field(0, Some(ident("items"))).with_entry(EntrySite::new("with", 0))
  );
  // The message names every table, since the rule cannot name the field's.
  assert_eq!(
    rule.to_string(),
    "the append builder `with_<item>` needs a singular name: write `item = ...` in the field's \
     table, as `vec(item = ...)`, `map(item = ...)` or `members(item = ...)`"
  );

  // With a singular it is on.
  model.fields_mut()[0].set_shape(FieldShape::Vec(
    VecShape::new().with_singular(ident("item")),
  ));
  assert!(model.check().is_ok());
}

#[test]
fn append_without_item_in_a_map_or_members_table_names_the_word_at_its_site() {
  let mut model = model(vec![map_field("scores"), members_field("tags")]);
  model.fields_mut()[0]
    .families_mut()
    .map_mut()
    .set_row(MapRow::With, MapMethodSpec::new().with_enabled(true));
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::AppendWithoutItem);
  assert_eq!(
    site,
    Site::field(0, Some(ident("scores"))).with_entry(EntrySite::new("map", 0).with_option("with"))
  );

  model.fields_mut()[0].set_shape(FieldShape::Map(
    MapShape::new().with_singular(ident("score")),
  ));
  model.fields_mut()[1]
    .families_mut()
    .members_mut()
    .set_row(SetRow::With, SetMethodSpec::new().with_enabled(true));
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::AppendWithoutItem);
  assert_eq!(
    site,
    Site::field(1, Some(ident("tags")))
      .with_entry(EntrySite::new("members", 0).with_option("with"))
  );

  model.fields_mut()[1].set_shape(FieldShape::Members(
    SetShape::new().with_singular(ident("tag")),
  ));
  assert!(model.check().is_ok());
}

#[test]
fn needs_shape() {
  let mut model = model(vec![field("a", parse_quote!(HashMap<String, u32>))]);
  model.fields_mut()[0]
    .families_mut()
    .map_mut()
    .set_row(MapRow::Remove, MapMethodSpec::new().with_enabled(false));
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::NeedsShape(ShapeWord::Map, "remove"));
  assert_eq!(site.entry(), Some(&EntrySite::new("remove", 0)));
  assert_eq!(
    rule.to_string(),
    "`remove` is a row of the `map` table: write `map` on the field"
  );

  // A `map` field is no `members` field.
  let mut model = super::model(vec![map_field("scores")]);
  model.fields_mut()[0]
    .families_mut()
    .members_mut()
    .set_row(SetRow::Contains, SetMethodSpec::new().with_enabled(true));
  assert_eq!(
    rule_of(model.check()),
    Rule::NeedsShape(ShapeWord::Members, "contains")
  );
}

#[test]
fn table_option_at_type_level() {
  let mut model = model(vec![map_field("scores")]);
  model.defaults_mut().map_mut().set_row(
    MapRow::Get,
    MapMethodSpec::new().with_common(CommonOptions::new().with_doc("d".into())),
  );
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::TableOptionAtTypeLevel(ShapeWord::Map, "doc"));
  assert_eq!(
    site,
    Site::item().with_entry(EntrySite::new("get", 0).with_option("doc"))
  );
  assert_eq!(
    rule.to_string(),
    "at type level `map(...)` takes switches only, such as `len` or `remove = false`: `doc` \
     belongs on a field"
  );

  // `item` at type level has no place in the model; a grammar refuses it with this rule.
  assert!(
    Rule::TableOptionAtTypeLevel(ShapeWord::Members, "item")
      .to_string()
      .contains("at type level `members(...)` takes switches only")
  );
}

#[test]
fn const_table_method() {
  let mut model = model(vec![members_field("tags")]);
  model.fields_mut()[0].families_mut().members_mut().set_row(
    SetRow::Insert,
    SetMethodSpec::new().with_common(constness()),
  );
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::ConstTableMethod(ShapeWord::Members, "insert"));
  assert_eq!(
    site.entry(),
    Some(&EntrySite::new("insert", 0).with_option("const"))
  );
  assert_eq!(
    rule.to_string(),
    "the `members` methods are never const, and `insert` asks for `const`: the const reads are \
     `x()` and `x_mut()`"
  );
}

#[test]
fn a_table_row_takes_no_name() {
  let mut model = model(vec![map_field("scores")]);
  model.fields_mut()[0].families_mut().map_mut().set_row(
    MapRow::Insert,
    MapMethodSpec::new().with_common(CommonOptions::new().with_name(ident("put"))),
  );
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::OptionNotAllowed("name"));
  assert_eq!(
    site.entry(),
    Some(&EntrySite::new("insert", 0).with_option("name"))
  );
}

#[test]
fn elided_lifetime_in_stated_type() {
  // A stated key, value or member is bound in the clause of each row that names it, and a
  // where-clause cannot elide a lifetime (E0637).
  let map = |shape: MapShape| {
    model(vec![
      field("words", parse_quote!(HashMap<&'static str, &'static str>))
        .with_shape(FieldShape::Map(shape)),
    ])
  };
  let (site, rule) = refusal(map(MapShape::new().with_key(parse_quote!(&str))).check());
  assert_eq!(
    rule,
    Rule::ElidedLifetimeInStatedType(ShapeWord::Map, "key")
  );
  assert_eq!(
    site.entry(),
    Some(&EntrySite::new("map", 0).with_option("key"))
  );
  assert_eq!(
    rule.to_string(),
    "the stated `key` type of a `map` field elides a lifetime, and the rows that name it bind it \
     in a where-clause, which cannot elide one: name it, as in `&'a str` with a lifetime of the \
     item or `&'static str`"
  );
  // `'_` elides one as a bare `&` does.
  assert_eq!(
    rule_of(map(MapShape::new().with_value(parse_quote!(Cow<'_, str>))).check()),
    Rule::ElidedLifetimeInStatedType(ShapeWord::Map, "value")
  );
  let members = model(vec![
    field("tags", parse_quote!(BTreeSet<&'static str>)).with_shape(FieldShape::Members(
      SetShape::new().with_member(parse_quote!(&str)),
    )),
  ]);
  let (site, rule) = refusal(members.check());
  assert_eq!(
    rule,
    Rule::ElidedLifetimeInStatedType(ShapeWord::Members, "member")
  );
  assert_eq!(
    site.entry(),
    Some(&EntrySite::new("members", 0).with_option("member"))
  );

  // A named lifetime, and one elided inside a function pointer, which a clause takes as written.
  let named = map(
    MapShape::new()
      .with_key(parse_quote!(&'static str))
      .with_value(parse_quote!(fn(&str) -> &str)),
  );
  assert!(named.check().is_ok());
  // No row that is on names the key: `insert`, `extend` and `retain` are off, `with` has no
  // singular, and `remove` names the value only.
  let mut off = map(MapShape::new().with_key(parse_quote!(&str)));
  for row in [MapRow::Insert, MapRow::Extend, MapRow::Retain] {
    off.fields_mut()[0]
      .families_mut()
      .map_mut()
      .set_row(row, MapMethodSpec::new().with_enabled(false));
  }
  assert!(off.check().is_ok());
}

#[test]
fn explicit_binders_in_stated_shapes_are_refused_even_when_rows_are_off() {
  let cases = [
    (
      FieldShape::Map(MapShape::new().with_key(parse_quote!(Box<dyn for<'a> Fn(&'a u8)>))),
      ShapeWord::Map,
      "key",
    ),
    (
      FieldShape::Map(MapShape::new().with_value(parse_quote!(Option<fn(for<'a> fn(&'a u8))>))),
      ShapeWord::Map,
      "value",
    ),
    (
      FieldShape::Members(SetShape::new().with_member(parse_quote!((u8, for<'a> fn(&'a u8))))),
      ShapeWord::Members,
      "member",
    ),
  ];
  for (shape, word, option) in cases {
    let mut f = field("storage", parse_quote!(u8)).with_shape(shape);
    for &row in MapRow::ALL {
      f.families_mut().map_mut().row_mut(row).set_enabled(false);
    }
    for &row in SetRow::ALL {
      f.families_mut()
        .members_mut()
        .row_mut(row)
        .set_enabled(false);
    }
    // The other table must remain unauthored on the field.
    match word {
      ShapeWord::Map => f.families_mut().set_members(crate::SetTable::new()),
      ShapeWord::Members => f.families_mut().set_map(crate::MapTable::new()),
      _ => unreachable!(),
    };
    let m = model(vec![f]);
    let expected = Rule::ExplicitBinderInShape(word, option);
    let (site, rule) = refusal(m.merge_fields());
    assert_eq!(rule, expected);
    assert_eq!(
      site,
      Site::field(0, Some(ident("storage")))
        .with_entry(EntrySite::new(word.word(), 0).with_option(option))
    );
    assert_eq!(rule_of(m.check()), expected);
    assert_eq!(m.emit_item().unwrap_err().rule(), &expected);
  }

  for ty in [
    "fn(&str) -> &str",
    "Box<dyn Fn(&str) -> &str>",
    "for<> fn(&str) -> &str",
    "opaque!(for<'a> fn(&'a u8))",
  ] {
    let ty: syn::Type = syn::parse_str(ty).unwrap();
    let m =
      model(vec![field("s", parse_quote!(BTreeSet<u8>)).with_shape(
        FieldShape::Members(SetShape::new().with_member(ty)),
      )]);
    assert!(m.check().is_ok());
  }
}

#[test]
fn explicit_binders_in_read_equalities_are_refused() {
  let predicate: syn::WherePredicate =
    parse_quote!(BTreeSet<u8>: for<'a> ::vitrina::Set<Member = Id<'a, T>>);
  for scope in ["item", "field", "row"] {
    let mut f = members_field("s");
    *f.ty_mut() = parse_quote!(BTreeSet<u8>);
    for &row in SetRow::ALL {
      f.families_mut()
        .members_mut()
        .row_mut(row)
        .set_enabled(row == SetRow::Insert);
    }
    let mut generics: syn::Generics = parse_quote!(<T: ?Sized>);
    match scope {
      "item" => {
        generics
          .make_where_clause()
          .predicates
          .push(parse_quote!(T: ::core::fmt::Debug));
        generics
          .make_where_clause()
          .predicates
          .push(predicate.clone());
      }
      "field" => {
        f.set_bounds(vec![parse_quote!(T: ::core::fmt::Debug), predicate.clone()]);
      }
      "row" => {
        f.families_mut()
          .members_mut()
          .row_mut(SetRow::Insert)
          .common_mut()
          .set_bounds(vec![parse_quote!(T: ::core::fmt::Debug), predicate.clone()]);
      }
      _ => unreachable!(),
    };
    let m = model(vec![f]).with_generics(generics);
    let expected = Rule::ExplicitBinderInShape(ShapeWord::Members, "member");
    let (site, rule) = refusal(m.merge_fields());
    assert_eq!(rule, expected, "{scope}");
    let expected_site = match scope {
      "item" => Site::item().with_entry(EntrySite::new("where", 1)),
      "field" => Site::field(0, Some(ident("s"))).with_entry(EntrySite::new("bound", 1)),
      "row" => Site::field(0, Some(ident("s")))
        .with_entry(EntrySite::new("insert", 1).with_option("bound")),
      _ => unreachable!(),
    };
    assert_eq!(site, expected_site, "{scope}");
    assert_eq!(
      rule.to_string(),
      "the `member` of a `members` field contains an explicit `for<...>` binder or is read from \
       an equality under one: omit the stated type or write the equality without the binder"
    );
    assert_eq!(rule_of(m.check()), expected, "{scope}");
    assert_eq!(m.emit_impls().unwrap_err().rule(), &expected, "{scope}");
  }

  // A predicate's own binder is checked too, including on a lookup equality.
  let mut f = map_field("m");
  *f.ty_mut() = parse_quote!(BTreeMap<u8, u8>);
  for &row in MapRow::ALL {
    f.families_mut()
      .map_mut()
      .row_mut(row)
      .set_enabled(row == MapRow::Get);
  }
  f.families_mut()
    .map_mut()
    .row_mut(MapRow::Get)
    .common_mut()
    .set_bounds(vec![
      parse_quote!(for<'a> BTreeMap<u8, u8>: ::vitrina::MapLookup<str, Value = T>),
    ]);
  let m = model(vec![f]).with_generics(parse_quote!(<T: ?Sized>));
  let (site, rule) = refusal(m.check());
  assert_eq!(rule, Rule::ExplicitBinderInShape(ShapeWord::Map, "value"));
  assert_eq!(
    site,
    Site::field(0, Some(ident("m"))).with_entry(EntrySite::new("get", 0).with_option("bound"))
  );
}

#[test]
fn binders_outside_a_read_equality_do_not_trigger_the_rule() {
  let bound: syn::WherePredicate = parse_quote!(BTreeSet<u8>: for<'a> ::vitrina::Set<Member = T>);
  let mut f = members_field("s");
  *f.ty_mut() = parse_quote!(BTreeSet<u8>);
  for &row in SetRow::ALL {
    f.families_mut()
      .members_mut()
      .row_mut(row)
      .set_enabled(row == SetRow::Len);
  }
  f.set_bounds(vec![bound.clone()]);
  let m = model(vec![f.clone()]).with_generics(parse_quote!(<T: ?Sized>));
  assert!(m.check().is_ok(), "len reads no associated type");

  f.families_mut()
    .members_mut()
    .row_mut(SetRow::Insert)
    .set_enabled(true);
  f.set_shape(FieldShape::Members(
    SetShape::new().with_member(parse_quote!(T)),
  ));
  let m = model(vec![f.clone()]).with_generics(parse_quote!(<T: ?Sized>));
  assert!(
    m.check().is_ok(),
    "a stated generic type does not read equalities"
  );

  f.set_shape(FieldShape::Members(SetShape::new()));
  f.set_bounds(vec![
    parse_quote!(BTreeSet<u16>: for<'a> ::vitrina::Set<Member = T>),
  ]);
  let m = model(vec![f.clone()]).with_generics(parse_quote!(<T: ?Sized>));
  assert!(m.check().is_ok(), "a different subject is not read");
  f.set_bounds(vec![
    parse_quote!(BTreeSet<u8>: for<'a> vitrina::Set<Member = T>),
  ]);
  let m = model(vec![f.clone()]).with_generics(parse_quote!(<T: ?Sized>));
  assert!(m.check().is_ok(), "a different trait path is not read");
  f.set_bounds(vec![
    parse_quote!(BTreeSet<u8>: ::vitrina::Set<Member = for<'a> fn(&'a T)>),
  ]);
  let m = model(vec![f.clone()]).with_generics(parse_quote!(<T: ?Sized>));
  assert!(m.check().is_ok(), "a binder closed in the RHS stays there");
  f.set_bounds(vec![
    parse_quote!(BTreeSet<u8>: for<> ::vitrina::Set<Member = T>),
  ]);
  let m = model(vec![f]).with_generics(parse_quote!(<T: ?Sized>));
  assert!(m.check().is_ok(), "an empty binder binds nothing");
}

#[test]
fn crossed_projection() {
  // A key stated as the field's own `Value`, or a value as its own `Key`, read through the
  // runtime's path as the emitter reads a projection: both together overflow rustc (E0275), and
  // either alone states a map whose key is its value's type, which the type itself says as well.
  let map = |shape: MapShape| {
    model(vec![
      field("m", parse_quote!(M)).with_shape(FieldShape::Map(shape)),
    ])
    .with_generics(parse_quote!(<M>))
  };
  let (site, rule) =
    refusal(map(MapShape::new().with_key(parse_quote!(<M as ::vitrina::Mapping>::Value))).check());
  assert_eq!(rule, Rule::CrossedProjection("key"));
  assert_eq!(
    site.entry(),
    Some(&EntrySite::new("map", 0).with_option("key"))
  );
  assert_eq!(
    rule.to_string(),
    "the stated `key` type of a `map` field is the field's own `Value`, and a key stated as the \
     value's projection, or a value as the key's, is refused: state the type itself"
  );
  assert_eq!(
    rule_of(map(MapShape::new().with_value(parse_quote!(::vitrina::Key<M>))).check()),
    Rule::CrossedProjection("value")
  );
  // Both crossed: the key is refused first.
  assert_eq!(
    rule_of(
      map(
        MapShape::new()
          .with_key(parse_quote!(::vitrina::Value<M>))
          .with_value(parse_quote!(::vitrina::Key<M>))
      )
      .check()
    ),
    Rule::CrossedProjection("key")
  );
  // Equivalent syntax is read as the type it spells: parentheses, `<>`, `::<…>`, trailing commas.
  // From a string, which rustfmt does not rewrite as it does a macro's arguments.
  let spelled: syn::Type = syn::parse_str("<(M) as ::vitrina::Mapping<>>::Key").unwrap();
  assert_eq!(
    rule_of(map(MapShape::new().with_value(spelled)).check()),
    Rule::CrossedProjection("value")
  );
  let tree = model(vec![field("m", parse_quote!(BTreeMap<K, V,>)).with_shape(
    FieldShape::Map(MapShape::new().with_key(parse_quote!(::vitrina::Value::<BTreeMap<K, V>>))),
  )])
  .with_generics(parse_quote!(<K, V>));
  assert_eq!(rule_of(tree.check()), Rule::CrossedProjection("key"));
  // Another spelling is an ordinary type, which the model does not read: rustc decides it.
  assert!(
    map(MapShape::new().with_key(parse_quote!(M::Value)))
      .check()
      .is_ok()
  );
  // The field's own projection of the same item is left out of the clause, not refused.
  assert!(
    map(MapShape::new().with_key(parse_quote!(<M as ::vitrina::Mapping>::Key)))
      .check()
      .is_ok()
  );
}

// ---- constructors and `Default` ----

#[test]
fn duplicate_ctor() {
  let model = model(vec![])
    .with_ctor(CtorModel::new(ident("new")))
    .with_ctor(CtorModel::new(ident("new")));
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::DuplicateCtor(ident("new")));
  assert_eq!(site, Site::item().with_entry(EntrySite::new("new", 1)));
}

#[test]
fn unknown_ctor() {
  let role = CtorRole::new()
    .with_ctor(ident("with_capacity"))
    .with_arg(true);
  let model = model(vec![field("a", parse_quote!(u8)).with_ctor_role(role)])
    .with_ctor(CtorModel::new(ident("new")));
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::UnknownCtor(ident("with_capacity")));
  assert_eq!(
    site.entry(),
    Some(&EntrySite::new("new", 0).with_option("ctor"))
  );

  let model = super::model(vec![])
    .with_default(DefaultModel::new().with_mode(DefaultMode::Delegate(ident("make"))));
  assert_eq!(rule_of(model.check()), Rule::UnknownCtor(ident("make")));
}

#[test]
fn duplicate_ctor_role() {
  let model = model(vec![
    field("a", parse_quote!(u8))
      .with_ctor_role(CtorRole::new().with_ctor(ident("new")))
      .with_ctor_role(CtorRole::new().with_ctor(ident("new")).with_arg(true)),
  ])
  .with_ctor(CtorModel::new(ident("new")));
  assert_eq!(
    rule_of(model.check()),
    Rule::DuplicateCtorRole(Some(ident("new")))
  );

  let model = super::model(vec![
    field("a", parse_quote!(u8))
      .with_ctor_role(CtorRole::new())
      .with_ctor_role(CtorRole::new().with_arg(true)),
  ]);
  assert_eq!(rule_of(model.check()), Rule::DuplicateCtorRole(None));
}

#[test]
fn try_outside_try_new() {
  let field =
    field("a", parse_quote!(u16)).with_ctor_role(CtorRole::new().with_conversion(fallible(false)));
  let model = model(vec![field.clone()])
    .with_ctor(CtorModel::new(ident("new")))
    .with_ctor(CtorModel::new(ident("try_new")).with_error(parse_quote!(E)));
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::TryOutsideTryNew);
  assert_eq!(
    site.entry(),
    Some(&EntrySite::new("new", 0).with_option("try"))
  );

  // Scoped to the fallible constructor, it is accepted, and `new` takes the field as it is.
  let scoped = field.with_ctor_roles(vec![
    CtorRole::new()
      .with_ctor(ident("try_new"))
      .with_conversion(fallible(false)),
  ]);
  let model = super::model(vec![scoped])
    .with_ctor(CtorModel::new(ident("new")))
    .with_ctor(CtorModel::new(ident("try_new")).with_error(parse_quote!(E)));
  assert!(model.check().is_ok());
}

#[test]
fn try_into_in_ctor_role() {
  let role = CtorRole::new().with_conversion(TryIntoConversion::new().into());
  let model = model(vec![field("a", parse_quote!(u16)).with_ctor_role(role)])
    .with_ctor(CtorModel::new(ident("try_new")).with_error(parse_quote!(E)));
  assert_eq!(rule_of(model.check()), Rule::TryIntoInCtorRole);
}

#[test]
fn init_with_param_in_ctor_role() {
  let validate = Conversion::from(FnConversion::new(parse_quote!(validate)).with_fallible(true));
  let role = CtorRole::new()
    .with_init(Init::Value(parse_quote!(raw)))
    .with_conversion(validate);
  let m = model(vec![field("byte", parse_quote!(u8)).with_ctor_role(role)]).with_ctor(
    CtorModel::new(ident("try_new"))
      .with_arg(crate::CtorArg::new(ident("raw"), parse_quote!(u8)))
      .with_error(parse_quote!(E)),
  );
  let (site, rule) = refusal(m.check());
  assert_eq!(rule, Rule::InitWithParam("fn"));
  assert_eq!(
    site,
    Site::field(0, Some(ident("byte"))).with_entry(EntrySite::new("new", 0).with_option("fn"))
  );

  let role = CtorRole::new()
    .with_init(Init::Value(parse_quote!(1)))
    .with_conversion(Conversion::Into);
  let m = model(vec![field("byte", parse_quote!(u8)).with_ctor_role(role)])
    .with_ctor(CtorModel::new(ident("new")));
  let (site, rule) = refusal(m.check());
  assert_eq!(rule, Rule::InitWithParam("into"));
  assert_eq!(
    site,
    Site::field(0, Some(ident("byte"))).with_entry(EntrySite::new("new", 0).with_option("into"))
  );

  let role = CtorRole::new()
    .with_init(Init::Path(parse_quote!(make_byte)))
    .with_arg(true);
  let m = model(vec![field("byte", parse_quote!(u8)).with_ctor_role(role)])
    .with_ctor(CtorModel::new(ident("new")));
  let (site, rule) = refusal(m.check());
  assert_eq!(rule, Rule::InitWithParam("arg"));
  assert_eq!(
    site,
    Site::field(0, Some(ident("byte"))).with_entry(EntrySite::new("new", 0).with_option("arg"))
  );

  let role = CtorRole::new()
    .with_init(Init::Value(parse_quote!(1)))
    .with_conversion(Conversion::from(TryIntoConversion::new()));
  let m = model(vec![field("byte", parse_quote!(u8)).with_ctor_role(role)])
    .with_ctor(CtorModel::new(ident("new")));
  assert_eq!(rule_of(m.check()), Rule::TryIntoInCtorRole);
}

#[test]
fn delegate_to_ctor_with_params() {
  let delegate = DefaultModel::new().with_mode(DefaultMode::Delegate(ident("new")));
  let model = model(vec![field("a", parse_quote!(u8))])
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(delegate.clone());
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::DelegateToCtorWithParams(ident("new")));
  assert_eq!(
    site,
    Site::item().with_entry(EntrySite::new("default", 0).with_option("new"))
  );

  // A field with a default, or with an initialiser, is no parameter.
  let defaulted =
    field("a", parse_quote!(u8)).with_default(FieldDefault::new(DefaultSource::Default));
  let initialised = field("b", parse_quote!(u8))
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(3))));
  let model = super::model(vec![defaulted.clone(), initialised])
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(delegate.clone());
  assert!(model.check().is_ok());

  // A conversion makes a defaulted field a parameter, and an extra argument is one.
  let converted = defaulted.with_ctor_role(CtorRole::new().with_conversion(Conversion::Into));
  let model = super::model(vec![converted])
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(delegate.clone());
  assert_eq!(
    rule_of(model.check()),
    Rule::DelegateToCtorWithParams(ident("new"))
  );
  let model = super::model(vec![])
    .with_ctor(
      CtorModel::new(ident("new")).with_arg(crate::CtorArg::new(ident("cap"), parse_quote!(usize))),
    )
    .with_default(delegate);
  assert_eq!(
    rule_of(model.check()),
    Rule::DelegateToCtorWithParams(ident("new"))
  );
}

#[test]
fn delegate_to_fallible_ctor() {
  let model = model(vec![])
    .with_ctor(CtorModel::new(ident("try_new")).with_error(parse_quote!(E)))
    .with_default(DefaultModel::new().with_mode(DefaultMode::Delegate(ident("try_new"))));
  assert_eq!(
    rule_of(model.check()),
    Rule::DelegateToFallibleCtor(ident("try_new"))
  );
}

#[test]
fn generated_callers_refuse_a_target_feature_callee() {
  // A field's default function or constant, which constructors and `Default` call, and an enum's
  // parser, which `FromStr` and `TryFrom` call, may not have `target_feature`, plain or under a
  // `cfg_attr` (E0133).
  let features: [syn::Attribute; 2] = [
    parse_quote!(#[target_feature(enable = "neon")]),
    parse_quote!(#[cfg_attr(unix, target_feature(enable = "neon"))]),
  ];
  let featured = |attr: &syn::Attribute| CommonOptions::new().with_attrs(vec![attr.clone()]);
  for attr in &features {
    let default = FieldDefault::new(DefaultSource::Value(parse_quote!(1)))
      .with_func(DefaultFnSpec::new().with_common(featured(attr)));
    let model = super::model(vec![field("level", parse_quote!(u8)).with_default(default)]);
    assert_eq!(
      refusal(model.check()),
      (
        Site::field(0, Some(ident("level")))
          .with_entry(EntrySite::new("default", 0).with_option("fn")),
        Rule::TargetFeatureOnCalledItem(ident("default_level"))
      )
    );

    let default = FieldDefault::new(DefaultSource::Value(parse_quote!(1)))
      .with_constant(DefaultConstSpec::new().with_common(featured(attr)));
    let model = super::model(vec![field("level", parse_quote!(u8)).with_default(default)]);
    assert_eq!(
      rule_of(model.check()),
      Rule::TargetFeatureOnCalledItem(ident("DEFAULT_LEVEL"))
    );

    let model = unit_enum(&["A"]).with_parse(FromStrSpec::new().with_common(featured(attr)));
    assert_eq!(
      refusal(model.check()),
      (
        Site::item().with_entry(EntrySite::new("from_str", 0)),
        Rule::TargetFeatureOnCalledItem(ident("try_from_str"))
      )
    );
  }

  // A constructor that only the user calls may have it.
  let made = super::model(vec![field("level", parse_quote!(u8))]).with_ctor(
    CtorModel::new(ident("new"))
      .with_common(CommonOptions::new().with_attrs(vec![features[0].clone()])),
  );
  assert!(made.check().is_ok());
}

#[test]
fn an_opaque_ctor_error_is_refused() {
  // Each hidden helper that returns `impl Trait` mints an opaque type of its own. An `impl` in a
  // const argument's block is an item, not a type, and the error type is concrete.
  let concrete = super::model(vec![field("a", parse_quote!(u8))]).with_ctor(
    CtorModel::new(ident("try_new")).with_error(parse_quote!(
      DecodeError<
        {
          struct Tag;
          impl Tag {
            const N: usize = 1;
          }
          Tag::N
        },
      >
    )),
  );
  assert!(concrete.check().is_ok());
  for error in [
    parse_quote!(impl ::core::fmt::Debug + Copy),
    parse_quote!(Box<impl ::core::error::Error>),
    parse_quote!(Box<dyn Family<Item<impl Send> = u8>>),
  ] {
    let model = super::model(vec![field("a", parse_quote!(u8))])
      .with_ctor(CtorModel::new(ident("try_new")).with_error(error));
    assert_eq!(
      refusal(model.check()),
      (
        Site::item().with_entry(EntrySite::new("new", 0).with_option("error")),
        Rule::OpaqueCtorError(ident("try_new"))
      )
    );
  }
}

#[test]
fn same_named_ctors_collide_only_under_the_same_cfgs() {
  // Two `new`s under `cfg`s the user makes exclusive may share the name. Under the same `cfg`
  // text, or with one of them under none, they collide.
  let gated = |cfg: syn::Attribute| {
    CtorModel::new(ident("new")).with_common(CommonOptions::new().with_attrs(vec![cfg]))
  };
  let apart = super::model(vec![field("a", parse_quote!(u8))])
    .with_ctor(gated(parse_quote!(#[cfg(unix)])))
    .with_ctor(gated(parse_quote!(#[cfg(not(unix))])));
  assert!(apart.check().is_ok());
  for second in [
    gated(parse_quote!(#[cfg(unix)])),
    CtorModel::new(ident("new")),
  ] {
    let together = super::model(vec![field("a", parse_quote!(u8))])
      .with_ctor(gated(parse_quote!(#[cfg(unix)])))
      .with_ctor(second);
    assert_eq!(rule_of(together.check()), Rule::DuplicateCtor(ident("new")));
  }
}

#[test]
fn auto_default_refuses_a_new_with_a_gated_parameter() {
  // `new` takes `x` only where `extra` is on, so an automatic `Default` would change its source
  // with the configuration. The user writes `default(...)` to select the source explicitly.
  let x = field("x", parse_quote!(u8))
    .with_cfgs(vec![parse_quote!(#[cfg(feature = "extra")])])
    .with_default(FieldDefault::new(DefaultSource::Default))
    .with_ctor_role(CtorRole::new().with_arg(true));
  let y = field("y", parse_quote!(u8))
    .with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(0))))
    .with_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(1))));
  let model = super::model(vec![x, y])
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new());
  assert_eq!(
    refusal(model.check()),
    (
      Site::field(0, Some(ident("x"))),
      Rule::AutoDefaultBesideGatedParam(ident("new"))
    )
  );
}

#[test]
fn local_macro_rules_bodies_are_opaque() {
  for source in [
    r#"{ macro_rules! local { ("7"ms, __vitrina_hidden) => { __vitrina_expansion!("8"ms) } } local!("7"ms, __vitrina_hidden) }"#,
    r#"{ macro_rules! local (("7"ms, __vitrina_hidden) => { 7 }); local!("7"ms, __vitrina_hidden) }"#,
    r#"{ macro_rules! local [("7"ms, __vitrina_hidden) => { 7 }]; local!("7"ms, __vitrina_hidden) }"#,
    r##"{ macro_rules! r#type { ("7"ms, __vitrina_hidden) => { 7 } } r#type!("7"ms, __vitrina_hidden) }"##,
  ] {
    let expr = syn::parse_str(source).unwrap();
    let field =
      field("a", parse_quote!(u8)).with_default(FieldDefault::new(DefaultSource::Value(expr)));
    let model =
      super::model(vec![field]).with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
    assert!(model.check().is_ok(), "{source}");
    assert!(model.emit_item().is_ok(), "{source}");
    assert!(model.emit_impls().is_ok(), "{source}");
  }
}

#[test]
fn local_macro_rules_names_and_following_syntax_remain_visible() {
  for (source, rule) in [
    (
      r#"{ macro_rules! __vitrina_bad { () => { 7 } } 7 }"#,
      Rule::ReservedName(ident("__vitrina_bad")),
    ),
    (
      r##"{ macro_rules! r#__vitrina_bad { () => { 7 } } 7 }"##,
      Rule::ReservedName(parse_quote!(r#__vitrina_bad)),
    ),
    (
      r#"{ macro_rules! local { ("7"ms) => { 7 } } __vitrina_visible }"#,
      Rule::ReservedName(ident("__vitrina_visible")),
    ),
    (
      r#"{ macro_rules! local { ("7"ms) => { 7 } } let _ = "bad"oops; 7 }"#,
      Rule::LiteralSuffix(ident("oops")),
    ),
  ] {
    let expr = syn::parse_str(source).unwrap();
    let field =
      field("a", parse_quote!(u8)).with_default(FieldDefault::new(DefaultSource::Value(expr)));
    let model = super::model(vec![field]);
    for result in [
      model.check(),
      model.emit_item().map(|_| ()),
      model.emit_impls().map(|_| ()),
    ] {
      assert_eq!(rule_of(result), rule, "{source}");
    }
  }

  for source in [
    "'macro_rules! { __vitrina_visible }",
    "macro_rules! name __vitrina_visible",
    "r#macro_rules! name { __vitrina_visible }",
  ] {
    let tokens = source.parse().unwrap();
    assert_eq!(
      crate::__private::first_reserved(tokens),
      Some(ident("__vitrina_visible")),
      "{source}"
    );
  }
}

#[test]
fn nested_attributes_keep_foreign_payloads_opaque() {
  for source in [
    r#"{ #[cfg_attr(any(), units("7"ms, __vitrina_tag))] let n = 7; n }"#,
    r##"{ #![r#cfg_attr(any(), r#cfg_attr(all(), units("7"ms, __vitrina_tag)))] 7 }"##,
  ] {
    let expr: syn::Expr = syn::parse_str(source).unwrap();
    let defaulted = field("a", parse_quote!(u8))
      .with_default(FieldDefault::new(DefaultSource::Value(expr.clone())));
    let model = super::model(vec![defaulted])
      .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
    assert!(model.check().is_ok());
    for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
      let tokens = tokens.to_string();
      assert!(tokens.contains("\"7\"ms"), "{tokens}");
      assert!(tokens.contains("__vitrina_tag"), "{tokens}");
    }

    let initialised =
      field("a", parse_quote!(u8)).with_ctor_role(CtorRole::new().with_init(Init::Value(expr)));
    let model = super::model(vec![initialised]).with_ctor(CtorModel::new(ident("new")));
    assert!(model.check().is_ok());
    for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
      let tokens = tokens.to_string();
      assert!(tokens.contains("\"7\"ms"), "{tokens}");
      assert!(tokens.contains("__vitrina_tag"), "{tokens}");
    }
  }

  let ty: syn::Type =
    syn::parse_str(r##"[u8; { #[r#cfg_attr(any(), units("7"ms, __vitrina_tag))] let n = 7; n }]"##)
      .unwrap();
  let model = super::model(vec![field("a", ty)]);
  assert!(model.check().is_ok());
  assert!(model.emit_item().is_ok());
  assert!(model.emit_impls().is_ok());

  let expr: syn::Expr = syn::parse_str(
    r#"{ #[allow(__vitrina_lint)] #[cfg_attr(any(), foreign = __vitrina_value)] let _ = stringify!(__vitrina_arg, "x"tag); 7 }"#,
  )
  .unwrap();
  let field =
    field("a", parse_quote!(u8)).with_default(FieldDefault::new(DefaultSource::Value(expr)));
  assert!(super::model(vec![field]).check().is_ok());
}

#[test]
fn nested_attributes_keep_visible_syntax_checked() {
  for (source, expected) in [
    (
      r#"{ #[__vitrina_attr] let n = 7; n }"#,
      Rule::ReservedName(ident("__vitrina_attr")),
    ),
    (
      r#"{ #[cfg_attr(any(), derive(__vitrina_Derive))] let n = 7; n }"#,
      Rule::ReservedName(ident("__vitrina_Derive")),
    ),
    (
      r#"{ #[cfg_attr(__vitrina_flag, units("7"ms))] let n = 7; n }"#,
      Rule::ReservedName(ident("__vitrina_flag")),
    ),
    (
      r#"{ #[cfg_attr(any(), doc = __vitrina_doc!())] let n = 7; n }"#,
      Rule::ReservedName(ident("__vitrina_doc")),
    ),
    (
      r#"{ #[cfg_attr(feature = "x"oops, allow(dead_code))] let n = 7; n }"#,
      Rule::LiteralSuffix(ident("oops")),
    ),
    (
      r#"{ #[cfg_attr(any(), doc = "bad"oops)] let n = 7; n }"#,
      Rule::LiteralSuffix(ident("oops")),
    ),
    (
      r#"{ #[cfg_attr(any(), units("7"ms))] let _ = "bad"oops; 7 }"#,
      Rule::LiteralSuffix(ident("oops")),
    ),
  ] {
    let expr = syn::parse_str(source).unwrap();
    let field =
      field("a", parse_quote!(u8)).with_default(FieldDefault::new(DefaultSource::Value(expr)));
    let model = super::model(vec![field]);
    let site = Site::field(0, Some(ident("a")))
      .with_entry(EntrySite::new("default", 0).with_option("value"));
    for result in [
      model.check(),
      model.emit_item().map(|_| ()),
      model.emit_impls().map(|_| ()),
    ] {
      assert_eq!(
        refusal(result),
        (site.clone(), expected.clone()),
        "{source}"
      );
    }
  }
}

#[test]
fn cfg_attr_values_with_generic_commas_keep_their_validation() {
  let parse_attr = |src: &str| {
    syn::parse::Parser::parse_str(syn::Attribute::parse_outer, src)
      .unwrap()
      .pop()
      .unwrap()
  };
  for (src, rule) in [
    (
      r#"#[cfg_attr(any(), doc = __vitrina_doc::<u8, u16>())]"#,
      Rule::ReservedName(ident("__vitrina_doc")),
    ),
    (
      r#"#[cfg_attr(any(), doc = pair::<u8, u16>("x"oops))]"#,
      Rule::LiteralSuffix(ident("oops")),
    ),
    (
      r##"#[r#cfg_attr(user_macro!(__vitrina_hidden), r#cfg_attr(any(), doc = pair::<u8, u16>("x"oops)), allow(dead_code))]"##,
      Rule::LiteralSuffix(ident("oops")),
    ),
    (
      r#"#[cfg_attr(any(), ???, doc = __vitrina_doc::<u8, u16>())]"#,
      Rule::ReservedName(ident("__vitrina_doc")),
    ),
  ] {
    let ctor =
      CtorModel::new(ident("new")).with_common(CommonOptions::new().with_attr(parse_attr(src)));
    let model = super::model(vec![]).with_ctor(ctor);
    let site = Site::item().with_entry(EntrySite::new("new", 0).with_option("attrs"));
    for result in [
      model.check(),
      model.emit_item().map(|_| ()),
      model.emit_impls().map(|_| ()),
    ] {
      assert_eq!(refusal(result), (site.clone(), rule.clone()), "{src}");
    }
  }

  let kept = super::model(vec![]).with_item_attr(parse_attr(
    r#"#[cfg_attr(any(), doc = __vitrina_doc::<u8, u16>())]"#,
  ));
  assert_eq!(
    rule_of(kept.check()),
    Rule::ReservedName(ident("__vitrina_doc"))
  );

  let opaque = super::model(vec![]).with_item_attrs(vec![parse_attr(
    r#"#[cfg_attr(any(), foreign = __vitrina_hidden::<u8, u16>(), units("x"oops, __vitrina_tag))]"#,
  )]);
  assert!(opaque.check().is_ok());
  assert!(opaque.emit_item().is_ok());
  assert!(opaque.emit_impls().is_ok());

  let ctor = CtorModel::new(ident("new")).with_common(CommonOptions::new().with_attr(parse_attr(
    r#"#[cfg_attr(any(), doc = user_macro!(__vitrina_hidden, "x"oops), allow(dead_code))]"#,
  )));
  assert!(super::model(vec![]).with_ctor(ctor).check().is_ok());
}

#[test]
fn cfg_attr_rewrite_preserves_generic_commas_and_siblings() {
  let model = super::model(vec![field("value", parse_quote!(T))]).with_generics(parse_quote!(
    <#[r#cfg_attr(any(), doc = pair::<u8, u16>(), r#expect(dead_code),)] T>
  ));
  let tokens: String = model
    .emit_impls()
    .unwrap()
    .to_string()
    .split_whitespace()
    .collect();
  assert!(tokens.contains("r#cfg_attr"), "{tokens}");
  assert!(tokens.contains("pair::<u8,u16>"), "{tokens}");
  assert!(tokens.contains("allow(dead_code)"), "{tokens}");
}

#[test]
fn malformed_attribute_tokens_are_scanned_normally() {
  let tokens =
    r#"#[foreign = __vitrina_name, "bad"oops]"#.parse::<proc_macro2::TokenStream>().unwrap();
  assert_eq!(
    crate::__private::first_reserved(tokens.clone()),
    Some(ident("__vitrina_name"))
  );
  assert_eq!(
    crate::__private::first_string_suffix(tokens),
    Some(ident("oops"))
  );
}

#[test]
fn a_suffixed_string_literal_in_a_value_is_refused() {
  // A direct model caller cannot use `"example"tag` because its suffix would be lost.
  let defaulted = field("a", parse_quote!(&'static str)).with_default(FieldDefault::new(
    DefaultSource::Value(syn::parse_str(r#""example"tag"#).unwrap()),
  ));
  assert_eq!(
    refusal(super::model(vec![defaulted]).check()),
    (
      Site::field(0, Some(ident("a")))
        .with_entry(EntrySite::new("default", 0).with_option("value")),
      Rule::LiteralSuffix(ident("tag"))
    )
  );
  let initialised = field("a", parse_quote!(&'static str))
    .with_ctor_role(CtorRole::new().with_init(Init::Value(syn::parse_str(r#""x"y"#).unwrap())));
  assert_eq!(
    rule_of(
      super::model(vec![initialised])
        .with_ctor(CtorModel::new(ident("new")))
        .check()
    ),
    Rule::LiteralSuffix(ident("y"))
  );
  // A suffix inside a macro's tokens is the macro's, and a number's suffix is Rust's own.
  let fine = field("a", parse_quote!(u8)).with_default(FieldDefault::new(DefaultSource::Value(
    syn::parse_str(r#"{ let _ = stringify!("x"y); 1u8 }"#).unwrap(),
  )));
  assert!(super::model(vec![fine]).check().is_ok());

  // Name-value expressions and built-in attribute lists supplied through explicit `attrs(...)`
  // (including nested `cfg_attr` branches and beside `cfg(any())`) refuse suffixed string literals,
  // while foreign list attributes and outer item/field attributes remain opaque.
  let parse_attr = |src: &str| {
    syn::parse::Parser::parse_str(syn::Attribute::parse_outer, src)
      .unwrap()
      .pop()
      .unwrap()
  };
  for bad_attr in [
    parse_attr(r#"#[doc = "abc"oops]"#),
    parse_attr(r#"#[cfg_attr(any(), doc = "abc"oops)]"#),
    parse_attr(r#"#[cfg(feature = "abc"oops)]"#),
    parse_attr(r#"#[deprecated(note = "abc"oops)]"#),
  ] {
    let mut f = field("a", parse_quote!(u8));
    f.families_mut().push_getter(
      GetterSpec::new()
        .with_common(CommonOptions::new().with_attrs(vec![parse_quote!(#[cfg(any())]), bad_attr])),
    );
    assert_eq!(
      refusal(super::model(vec![f]).check()),
      (
        Site::field(0, Some(ident("a"))).with_entry(EntrySite::new("get", 0).with_option("attrs")),
        Rule::LiteralSuffix(ident("oops"))
      )
    );
  }

  let mut foreign_ok = field("a", parse_quote!(u8)).with_attrs(vec![
    parse_attr(r#"#[foreign_nv = "abc"dsl]"#),
    parse_attr(r#"#[foreign_list("abc"dsl)]"#),
  ]);
  foreign_ok
    .families_mut()
    .push_getter(
      GetterSpec::new().with_common(CommonOptions::new().with_attrs(vec![
        parse_attr(r#"#[foreign_list("abc"dsl)]"#),
        parse_attr(r#"#[cfg_attr(any(), foreign_list("abc"dsl))]"#),
        parse_attr(r#"#[doc = user_macro!("abc"dsl)]"#),
      ])),
    );
  assert!(
    super::model(vec![foreign_ok])
      .with_item_attrs(vec![parse_attr(r#"#[foreign_item = "abc"dsl]"#)])
      .check()
      .is_ok()
  );
}

#[test]
fn an_attribute_path_with_the_reserved_prefix_is_refused() {
  // An entry's `attrs(...)` paths are the user's syntax in both modes.
  let mut getter = field("a", parse_quote!(u8));
  getter.families_mut().push_getter(
    GetterSpec::new()
      .with_common(CommonOptions::new().with_attrs(vec![parse_quote!(#[__vitrina_mark])])),
  );
  assert_eq!(
    refusal(super::model(vec![getter]).check()),
    (
      Site::field(0, Some(ident("a"))).with_entry(EntrySite::new("get", 0).with_option("attrs")),
      Rule::ReservedName(ident("__vitrina_mark"))
    )
  );

  // A path nested in a `cfg_attr`, on a constructor; the arguments are not read.
  let ctor = |attr: syn::Attribute| {
    super::model(vec![field("a", parse_quote!(u8))]).with_ctor(
      CtorModel::new(ident("new")).with_common(CommonOptions::new().with_attrs(vec![attr])),
    )
  };
  assert_eq!(
    refusal(ctor(parse_quote!(#[cfg_attr(unix, inline, __vitrina_hook)])).check()),
    (
      Site::item().with_entry(EntrySite::new("new", 0).with_option("attrs")),
      Rule::ReservedName(ident("__vitrina_hook"))
    )
  );
  assert!(
    ctor(parse_quote!(#[cfg_attr(unix, allow(__vitrina_lint))]))
      .check()
      .is_ok()
  );

  // Explicit `attrs(...)` name-value expressions refuse reserved identifiers outside macro
  // arguments (such as a macro path `__vitrina_doc!()`), while keeping opaque macro argument
  // streams untouched.
  let parse_attr = |src: &str| {
    syn::parse::Parser::parse_str(syn::Attribute::parse_outer, src)
      .unwrap()
      .pop()
      .unwrap()
  };
  for (bad_attr, expected_ident) in [
    (parse_attr("#[doc = __vitrina_doc!()]"), "__vitrina_doc"),
    (
      parse_attr("#[cfg_attr(unix, doc = __vitrina_doc!())]"),
      "__vitrina_doc",
    ),
    (parse_attr("#[must_use = __VITRINA_MSG]"), "__VITRINA_MSG"),
  ] {
    assert_eq!(
      refusal(ctor(bad_attr).check()),
      (
        Site::item().with_entry(EntrySite::new("new", 0).with_option("attrs")),
        Rule::ReservedName(ident(expected_ident))
      )
    );
  }
  assert!(
    ctor(parse_attr("#[doc = user_macro!(__vitrina_arg)]"))
      .check()
      .is_ok()
  );

  // An attribute the whole item keeps on a field or a variant.
  let kept = field("a", parse_quote!(u8)).with_attrs(vec![parse_quote!(#[__vitrina_kept])]);
  assert_eq!(
    refusal(super::model(vec![kept]).check()),
    (
      Site::field(0, Some(ident("a"))),
      Rule::ReservedName(ident("__vitrina_kept"))
    )
  );
  let mut kept = unit_enum(&["A"]);
  kept.variants_mut()[0].push_attr(parse_quote!(#[__vitrina_kept]));
  assert_eq!(
    rule_of(kept.check()),
    Rule::ReservedName(ident("__vitrina_kept"))
  );

  // And on the item itself, an attribute or a derive.
  let kept = super::model(vec![]).with_item_attrs(vec![parse_quote!(#[__vitrina_kept])]);
  assert_eq!(
    refusal(kept.check()),
    (Site::item(), Rule::ReservedName(ident("__vitrina_kept")))
  );
  let kept = unit_enum(&["A"]).with_derives(vec![parse_quote!(__vitrina_Derive)]);
  assert_eq!(
    rule_of(kept.check()),
    Rule::ReservedName(ident("__vitrina_Derive"))
  );
}

#[test]
fn auto_default_refuses_a_fallible_new() {
  // `Default` calls a `new` that takes no parameter. A fallible `new` is refused because
  // `default` cannot call it, and there is no fallback.
  let model = super::model(vec![
    field("a", parse_quote!(u8)).with_default(FieldDefault::new(DefaultSource::Default)),
  ])
  .with_ctor(CtorModel::new(ident("new")).with_error(parse_quote!(E)))
  .with_default(DefaultModel::new());
  assert_eq!(
    refusal(model.check()),
    (
      Site::item().with_entry(EntrySite::new("default", 0)),
      Rule::DelegateToFallibleCtor(ident("new"))
    )
  );
}

#[test]
fn delegate_to_target_feature_ctor() {
  // The safe `Default::default` cannot call a constructor with `target_feature` (E0133), whether
  // the attribute is plain or under a `cfg_attr`.
  let attrs: [syn::Attribute; 2] = [
    parse_quote!(#[target_feature(enable = "avx2")]),
    parse_quote!(#[cfg_attr(unix, r#target_feature(enable = "avx2"))]),
  ];
  for attr in attrs {
    let model = model(vec![])
      .with_ctor(
        CtorModel::new(ident("make")).with_common(CommonOptions::new().with_attrs(vec![attr])),
      )
      .with_default(DefaultModel::new().with_mode(DefaultMode::Delegate(ident("make"))));
    assert_eq!(
      refusal(model.check()),
      (
        Site::item().with_entry(EntrySite::new("default", 0).with_option("new")),
        Rule::TargetFeatureOnCalledItem(ident("make"))
      )
    );
  }
}

// ---- enums ----

#[test]
fn unwrap_without_a_payload() {
  // `unwrap` and `try_unwrap` return the value of one unnamed field: on a unit variant, a tuple
  // of two fields or named fields, each is refused, naming the helper at the variant.
  let shapes = [
    VariantShape::Unit,
    VariantShape::Tuple(vec![parse_quote!(u8), parse_quote!(u16)]),
    VariantShape::Named(vec![(ident("a"), parse_quote!(u8))]),
  ];
  for shape in shapes {
    let mut model = unit_enum(&["A"]);
    model.variants_mut()[0].set_shape(shape.clone());
    model.variants_mut()[0]
      .families_mut()
      .push_unwrap(UnwrapSpec::new());
    let (site, rule) = refusal(model.check());
    assert_eq!(rule, Rule::UnwrapWithoutPayload("unwrap"));
    assert_eq!(
      site,
      Site::variant(0, ident("A")).with_entry(EntrySite::new("unwrap", 0))
    );

    let mut model = unit_enum(&["A"]);
    model.variants_mut()[0].set_shape(shape);
    model.variants_mut()[0]
      .families_mut()
      .push_try_unwrap(TryUnwrapSpec::new());
    assert_eq!(
      rule_of(model.check()),
      Rule::UnwrapWithoutPayload("try_unwrap")
    );
  }

  // Every shape takes the predicates, and a newtype `unwrap`.
  let mut model = unit_enum(&["A", "B", "C"]);
  model.variants_mut()[1].set_shape(VariantShape::Tuple(vec![
    parse_quote!(u8),
    parse_quote!(u16),
  ]));
  model.variants_mut()[2].set_shape(VariantShape::Named(vec![(ident("a"), parse_quote!(u8))]));
  assert!(model.check().is_ok());
}

#[test]
fn string_form_on_non_unit_variant() {
  let newtype = VariantModel::new(ident("Other")).with_payload(parse_quote!(String));
  let forms: [fn(EnumModel) -> EnumModel; 3] = [
    |model| model.with_as_str(AsStrSpec::new()),
    |model| model.with_as_str(AsStrSpec::new()).with_display(true),
    |model| model.with_parse(FromStrSpec::new()),
  ];
  for form in forms {
    let model = form(unit_enum(&["A"]).with_variant(newtype.clone()));
    let (site, rule) = refusal(model.check());
    assert_eq!(rule, Rule::StringFormOnNonUnitVariant);
    assert_eq!(site, Site::variant(1, ident("Other")));
  }

  // A newtype variant with a string of its own.
  let model = unit_enum(&["A"])
    .with_as_str(AsStrSpec::new())
    .with_variant(newtype.clone().with_str("other".into()));
  assert_eq!(rule_of(model.check()), Rule::StringFormOnNonUnitVariant);

  // Without a string form, a newtype variant is fine.
  assert!(unit_enum(&["A"]).with_variant(newtype).check().is_ok());
}

#[test]
fn display_without_as_str() {
  let model = unit_enum(&["A"]).with_display(true);
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::DisplayWithoutAsStr);
  assert_eq!(site, Site::item().with_entry(EntrySite::new("display", 0)));
}

#[test]
fn alias_without_from_str() {
  let mut model = unit_enum(&["Member"]).with_as_str(AsStrSpec::new());
  model.variants_mut()[0].push_alias("user".into());
  assert_eq!(rule_of(model.check()), Rule::AliasWithoutFromStr);

  let model = model.with_parse(FromStrSpec::new());
  assert!(model.check().is_ok());
}

#[test]
fn str_without_string_form() {
  let mut model = unit_enum(&["Member"]);
  model.variants_mut()[0].set_str("MEMBER".into());
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::StrWithoutStringForm);
  assert_eq!(
    site,
    Site::variant(0, ident("Member")).with_entry(EntrySite::new("str", 0))
  );

  let model = unit_enum(&["Member"]).with_rename_all(RenameRule::ScreamingSnake);
  assert_eq!(rule_of(model.check()), Rule::StrWithoutStringForm);

  let model = model.with_as_str(AsStrSpec::new());
  assert!(model.check().is_ok());
}

#[test]
fn string_collision_strict() {
  let mut model = unit_enum(&["Member", "User"]).with_parse(FromStrSpec::new());
  assert!(model.check().is_ok());

  model.variants_mut()[1].set_str("Member".into());
  let (site, rule) = refusal(model.check());
  assert_eq!(
    rule,
    Rule::StringCollision(StringCollision::new("Member".into(), ident("Member")))
  );
  assert_eq!(site, Site::variant(1, ident("User")));
}

#[test]
fn string_collision_through_an_alias() {
  let mut model = unit_enum(&["Member", "User"]).with_parse(FromStrSpec::new());
  model.variants_mut()[1].push_alias("Member".into());
  assert_eq!(
    rule_of(model.check()),
    Rule::StringCollision(StringCollision::new("Member".into(), ident("Member")))
  );

  // A variant's own alias may repeat its string.
  let mut model = unit_enum(&["Member", "User"]).with_parse(FromStrSpec::new());
  model.variants_mut()[1].push_alias("User".into());
  assert!(model.check().is_ok());
}

#[test]
fn string_collision_under_rename_all() {
  let mut model = unit_enum(&["UserPost", "Other"])
    .with_parse(FromStrSpec::new())
    .with_rename_all(RenameRule::ScreamingSnake);
  model.variants_mut()[1].set_str("USER_POST".into());
  assert_eq!(
    rule_of(model.check()),
    Rule::StringCollision(StringCollision::new("USER_POST".into(), ident("UserPost")))
  );
}

#[test]
fn string_collision_ignore_case() {
  let ignore_case = FromStrSpec::new().with_mode(FromStrMode::IgnoreCase);

  // Equal under strict comparison they are not, but `user-post` matches both.
  let mut model = unit_enum(&["UserPost", "Other"]).with_parse(FromStrSpec::new());
  model.variants_mut()[1].set_str("user_post".into());
  assert!(model.check().is_ok());
  let model = model.with_parse(ignore_case.clone());
  assert_eq!(
    rule_of(model.check()),
    Rule::StringCollision(StringCollision::new("userpost".into(), ident("UserPost")))
  );

  // One word against two: `Userpost` and `UserPost` both accept `userpost`.
  let mut model = unit_enum(&["UserPost", "Userpost"]).with_parse(ignore_case.clone());
  assert_eq!(
    rule_of(model.check()),
    Rule::StringCollision(StringCollision::new("userpost".into(), ident("UserPost")))
  );
  model.variants_mut()[1].set_str("user_posts".into());
  assert!(model.check().is_ok());

  // Non-ASCII bytes compare verbatim under `ignore_case`, while ASCII letters still fold.
  let mut model = unit_enum(&["Upper", "Lower"]).with_parse(ignore_case.clone());
  model.variants_mut()[0].set_str("É".into());
  model.variants_mut()[1].set_str("é".into());
  assert!(model.check().is_ok());

  let mut model = unit_enum(&["First", "Second"]).with_parse(ignore_case.clone());
  model.variants_mut()[0].set_str("cafÉ".into());
  model.variants_mut()[1].set_str("CAFÉ".into());
  assert_eq!(
    rule_of(model.check()),
    Rule::StringCollision(StringCollision::new("cafÉ".into(), ident("First")))
  );

  let mut model = unit_enum(&["First", "Second"]).with_parse(ignore_case);
  model.variants_mut()[0].set_str("cafÉ".into());
  model.variants_mut()[1].set_str("café".into());
  assert!(model.check().is_ok());
}

#[test]
fn field_shape_mismatch() {
  // Unit struct with a field.
  let unit =
    StructModel::new(ident("U"), StructShape::Unit).with_fields(vec![field("a", parse_quote!(u8))]);
  let (site, rule) = refusal(unit.check());
  assert_eq!(rule, Rule::FieldShapeMismatch);
  assert_eq!(site, Site::field(0, Some(ident("a"))));

  // Named struct with a tuple index.
  let named = StructModel::new(ident("N"), StructShape::Named).with_fields(vec![FieldModel::new(
    FieldIdent::Index(0),
    parse_quote!(u8),
  )]);
  assert_eq!(rule_of(named.check()), Rule::FieldShapeMismatch);

  // Tuple struct with a named field.
  let tuple_named = StructModel::new(ident("T"), StructShape::Tuple)
    .with_fields(vec![field("a", parse_quote!(u8))]);
  assert_eq!(rule_of(tuple_named.check()), Rule::FieldShapeMismatch);

  // Tuple struct with out-of-order or gapped indices.
  let gapped = StructModel::new(ident("G"), StructShape::Tuple).with_fields(vec![
    FieldModel::new(FieldIdent::Index(0), parse_quote!(u8)).with_rename(ident("a")),
    FieldModel::new(FieldIdent::Index(2), parse_quote!(u16)).with_rename(ident("b")),
  ]);
  let (site, rule) = refusal(gapped.check());
  assert_eq!(rule, Rule::FieldShapeMismatch);
  assert_eq!(site, Site::field(1, None));

  let swapped = StructModel::new(ident("W"), StructShape::Tuple).with_fields(vec![
    FieldModel::new(FieldIdent::Index(1), parse_quote!(u8)).with_rename(ident("a")),
    FieldModel::new(FieldIdent::Index(0), parse_quote!(u16)).with_rename(ident("b")),
  ]);
  assert_eq!(rule_of(swapped.check()), Rule::FieldShapeMismatch);
}

// ---- the rules a grammar refuses, by name and message ----

#[test]
fn grammar_rules_name_their_cause() {
  let cases = [
    (
      Rule::UnknownWord("sett".into()),
      "`sett` is not a vitrina word",
    ),
    (Rule::DuplicateOption("vis"), "`vis` is given twice"),
    (Rule::WrongItemKind("unwrap"), "`unwrap` does not apply"),
    (Rule::Union, "not for unions"),
    (Rule::FnWithoutType, "needs `type`"),
    (Rule::TypeWithoutFn, "needs `fn`"),
    (Rule::OptionWithVec, "a nullable list is `option`-shaped"),
    (
      Rule::TwoShapeWords(ShapeWord::Option, ShapeWord::Map),
      "`option` and `map` on one field: a field has one shape, and a nullable map or set takes \
       `option` alone",
    ),
    (
      Rule::UnknownTableKey(ShapeWord::Map, "push".into()),
      "`push` is not a key of `map(...)`",
    ),
    (
      Rule::UnknownTableKey(ShapeWord::Members, "get".into()),
      "`get` is not a key of `members(...)`",
    ),
    (
      Rule::TableOptionAtTypeLevel(ShapeWord::Map, "item"),
      "`item` belongs on a field",
    ),
    (
      Rule::UnknownVecKey("push_all".into()),
      "`push_all` is not a `vec` key",
    ),
    (
      Rule::VecOptionAtTypeLevel("item"),
      "`item` belongs on a field",
    ),
    (Rule::TryNewWithoutError, "`try_new` needs `error = E`"),
    (
      Rule::InitWithParam("arg"),
      "`init` cannot be combined with `arg`",
    ),
    (
      Rule::TrimmedStringWhitespace(" open ".into()),
      "leading or trailing ASCII whitespace",
    ),
    (
      Rule::UnparsableString("text/plain".into()),
      "cannot parse \"text/plain\" back",
    ),
    (Rule::CfgOnTupleField, "use a struct with named fields"),
    (
      Rule::NameCollision(NameCollision::new(
        ident("x_ref"),
        Site::field(1, Some(ident("x_ref"))),
      )),
      "two generated methods are named `x_ref`; the other one comes from field `x_ref`",
    ),
  ];
  for (rule, part) in cases {
    let message = rule.to_string();
    assert!(message.contains(part), "{message:?} lacks {part:?}");
  }
}

#[test]
fn an_error_names_its_site_and_rule() {
  let error = crate::ModelError::new(
    Site::field(2, Some(ident("port"))).with_entry(EntrySite::new("set", 0).with_option("const")),
    Rule::ConstWithInto,
  );
  assert_eq!(
    error.to_string(),
    "field `port`, `set` entry 0, option `const`: `into` and `try_into` call a trait method, \
     which a `const fn` cannot: write `const = false`"
  );
  let error = crate::ModelError::new(Site::field(1, None), Rule::TupleFieldNeedsRename);
  assert!(error.to_string().starts_with("field 1: "));
  let error = crate::ModelError::new(
    Site::variant(0, ident("A")),
    Rule::UnwrapWithoutPayload("unwrap"),
  );
  assert!(error.to_string().starts_with("variant `A`: "));
  let error = crate::ModelError::new(Site::item(), Rule::Union);
  assert!(error.to_string().starts_with("the item: "));
}

#[test]
fn trimmed_string_whitespace_is_refused() {
  let m = EnumModel::new(ident("Mode"))
    .with_variants(vec![
      VariantModel::new(ident("Open")).with_str(String::from("open")),
      VariantModel::new(ident("Spaced")).with_str(String::from(" open ")),
    ])
    .with_parse(
      FromStrSpec::new()
        .with_mode(FromStrMode::Strict)
        .with_trim(true),
    );
  let (site, rule) = refusal(m.check());
  assert_eq!(rule, Rule::TrimmedStringWhitespace(" open ".into()));
  assert_eq!(site, Site::variant(1, ident("Spaced")));

  let m_alias = EnumModel::new(ident("Mode"))
    .with_variants(vec![
      VariantModel::new(ident("Open"))
        .with_str(String::from("open"))
        .with_alias(String::from("\topen")),
    ])
    .with_parse(
      FromStrSpec::new()
        .with_mode(FromStrMode::Strict)
        .with_trim(true),
    );
  assert_eq!(
    rule_of(m_alias.check()),
    Rule::TrimmedStringWhitespace("\topen".into())
  );
}

#[test]
fn unparsable_string_is_refused() {
  // `ignore_case` accepts the words of a string joined by nothing, `_`, `-` or a space, so a
  // string with any other separator would not parse back from its own `as_str`.
  let m = EnumModel::new(ident("Mime"))
    .with_variants(vec![
      VariantModel::new(ident("Text")).with_str(String::from("text/plain")),
    ])
    .with_parse(FromStrSpec::new().with_mode(FromStrMode::IgnoreCase));
  let (site, rule) = refusal(m.check());
  assert_eq!(rule, Rule::UnparsableString("text/plain".into()));
  assert_eq!(site, Site::variant(0, ident("Text")));

  let alias = EnumModel::new(ident("Mime"))
    .with_variants(vec![
      VariantModel::new(ident("Text")).with_alias(String::from("A—B")),
    ])
    .with_parse(FromStrSpec::new().with_mode(FromStrMode::IgnoreCase));
  assert_eq!(rule_of(alias.check()), Rule::UnparsableString("A—B".into()));

  // Nonempty separator-only, whitespace-only, or punctuation-only spellings yield zero words and
  // cannot round-trip under `ignore_case`, even with `trim = true`, while `strict` keeps literal
  // matching.
  for (sep_only, trim) in [
    ("_-", false),
    ("_-", true),
    ("!", false),
    (" ! ", true),
    (" ", false),
    (" ", true),
    ("\t", true),
  ] {
    let bad = EnumModel::new(ident("Sym"))
      .with_variants(vec![
        VariantModel::new(ident("Word"))
          .with_str(String::from("word"))
          .with_alias(String::from(sep_only)),
      ])
      .with_parse(
        FromStrSpec::new()
          .with_mode(FromStrMode::IgnoreCase)
          .with_trim(trim),
      );
    assert_eq!(
      rule_of(bad.check()),
      Rule::UnparsableString(sep_only.into()),
      "{sep_only} (trim={trim})"
    );
  }
  let strict_sep = EnumModel::new(ident("Sym"))
    .with_variants(vec![
      VariantModel::new(ident("Word"))
        .with_str(String::from("word"))
        .with_alias(String::from("_-")),
    ])
    .with_parse(FromStrSpec::new().with_mode(FromStrMode::Strict));
  assert!(strict_sep.check().is_ok());

  // `strict` reads every string as itself, and `trim` lets `ignore_case` read `" open "`.
  let strict = EnumModel::new(ident("Mime"))
    .with_variants(vec![
      VariantModel::new(ident("Text")).with_str(String::from("text/plain")),
    ])
    .with_parse(FromStrSpec::new());
  assert!(strict.check().is_ok());
  let trimmed = EnumModel::new(ident("Door"))
    .with_variants(vec![
      VariantModel::new(ident("Open")).with_str(String::from(" open ")),
    ])
    .with_parse(
      FromStrSpec::new()
        .with_mode(FromStrMode::IgnoreCase)
        .with_trim(true),
    );
  assert!(trimmed.check().is_ok());
}

#[test]
fn a_gated_parser_defers_its_string_rules_to_compile_time() {
  // A parser with a `cfg` of its own may never be built, so the rules it breaks with a variant
  // are left to a `compile_error!` under its gate, and the enum is accepted here.
  let gated = || {
    FromStrSpec::new()
      .with_common(CommonOptions::new().with_attrs(vec![parse_quote!(#[cfg(feature = "parse")])]))
  };
  let untrimmed = EnumModel::new(ident("Door"))
    .with_variants(vec![
      VariantModel::new(ident("Open")).with_str(String::from(" open ")),
    ])
    .with_parse(gated().with_trim(true));
  assert!(untrimmed.check().is_ok());
  let unparsable = EnumModel::new(ident("Mime"))
    .with_variants(vec![
      VariantModel::new(ident("Text")).with_str(String::from("text/plain")),
    ])
    .with_parse(gated().with_mode(FromStrMode::IgnoreCase));
  assert!(unparsable.check().is_ok());
  let colliding = EnumModel::new(ident("Role"))
    .with_variants(vec![
      VariantModel::new(ident("A")).with_str(String::from("x")),
      VariantModel::new(ident("B")).with_str(String::from("x")),
    ])
    .with_parse(gated());
  assert!(colliding.check().is_ok());

  // The same parser without its gate refuses each of them here.
  let ungated = untrimmed.with_parse(FromStrSpec::new().with_trim(true));
  assert_eq!(
    rule_of(ungated.check()),
    Rule::TrimmedStringWhitespace(" open ".into())
  );
}
