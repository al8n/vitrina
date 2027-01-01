//! One test per rule the model refuses, and the messages of the rules a grammar refuses.

use proc_macro2::Ident;
use syn::parse_quote;

use super::{field, ident, model, refusal, rule_of};
use crate::{
  AsStrSpec, Callable, ClearSpec, CommonOptions, Conversion, CtorArg, CtorModel, CtorRole,
  DefaultConstSpec, DefaultFnSpec, DefaultMode, DefaultModel, DefaultSource, EntrySite, EnumModel,
  Family, FieldDefault, FieldIdent, FieldModel, FieldShape, FnConversion, FromStrMode, FromStrSpec,
  GetterSpec, Init, MapMethodSpec, MapRow, MapShape, MaybeSetSpec, MaybeWithSpec, MutSpec,
  NameCollision, OptionalShape, PinnedView, RefSpec, RenameRule, Rule, SeqKey, SeqMethodSpec,
  SeqShape, SetMethodSpec, SetRow, SetShape, SetterSpec, ShapeWord, Site, StringCollision,
  StructModel, StructShape, TakeSpec, TryIntoConversion, TryUnwrapSpec, UnwrapSpec, UpdateSpec,
  VariantModel, VariantShape, ViewSpec, WithSpec, WithoutSpec,
};

fn constness() -> CommonOptions {
  CommonOptions::new().with_constness(true)
}

fn vec_field(name: &str) -> FieldModel {
  field(name, parse_quote!(Vec<u32>)).with_shape(FieldShape::Seq(SeqShape::new()))
}

fn option_field(name: &str) -> FieldModel {
  field(name, parse_quote!(Option<u32>)).with_shape(FieldShape::Optional(OptionalShape::new()))
}

fn map_field(name: &str) -> FieldModel {
  field(name, parse_quote!(HashMap<String, u32>)).with_shape(FieldShape::Map(MapShape::new()))
}

fn members_field(name: &str) -> FieldModel {
  field(name, parse_quote!(BTreeSet<String>)).with_shape(FieldShape::Set(SetShape::new()))
}

fn fallible(error: bool) -> Conversion {
  let conversion = FnConversion::new(Callable::Path(parse_quote!(parse))).with_fallible(true);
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
    .push_skip(Family::Setter)
    .push_setter(SetterSpec::new());
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::SkipWithEntry("setter"));
  assert_eq!(
    site,
    Site::field(0, Some(ident("a"))).with_entry(EntrySite::new("setter", 0))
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
    .push_skip(Family::Seq(SeqKey::Len))
    .seq_mut()
    .set_row(SeqKey::Len, SeqMethodSpec::new().with_enabled(true));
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
    Some(&EntrySite::new("setter", 1).with_option("const"))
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
    Some(&EntrySite::new("setter", 1).with_option("into"))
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
  model.fields_mut()[0].families_mut().seq_mut().set_row(
    SeqKey::Push,
    SeqMethodSpec::new().with_common(CommonOptions::new().with_name(ident("add"))),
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
  assert_eq!(rule, Rule::FamilyOnUnitStruct("setter"));
  assert_eq!(site, Site::item().with_entry(EntrySite::new("setter", 0)));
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

  let singular = vec_field("items").with_shape(FieldShape::Seq(
    SeqShape::new().with_singular(ident("__vitrina_item")),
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
      Site::field(0, Some(ident("a"))).with_entry(EntrySite::new("setter", 0).with_option("bound")),
      reserved("__VitrinaV")
    )
  );

  let mut pinned = field("a", parse_quote!(String));
  pinned
    .families_mut()
    .push_getter(
      GetterSpec::new().with_view(ViewSpec::Pinned(PinnedView::new(
        parse_quote!(&str),
        Callable::Path(parse_quote!(__vitrina_inner)),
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
  let converted =
    field("a", parse_quote!(u8)).with_ctor_role(CtorRole::new().with_conversion(Conversion::from(
      FnConversion::new(Callable::Path(parse_quote!(__vitrina_parse))),
    )));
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
    field("b", parse_quote!(&'static str)).with_default(
      FieldDefault::new(DefaultSource::Value(parse_quote!("__vitrina")))
        .with_func(DefaultFnSpec::new()),
    ),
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
  let pinned = PinnedView::new(
    parse_quote!(&str),
    Callable::Path(parse_quote!(String::as_str)),
  );
  let mut model = model(vec![field("a", parse_quote!(Option<String>))]);
  model.fields_mut()[0].families_mut().push_getter(
    GetterSpec::new().with_view(ViewSpec::Pinned(pinned.clone().with_inside_option(true))),
  );
  assert_eq!(rule_of(model.check()), Rule::InsideOptionalWithoutOptional);

  model.fields_mut()[0].set_shape(FieldShape::Optional(OptionalShape::new()));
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
      Some(&EntrySite::new("setter", 0).with_option("const"))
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
  let conversion = Conversion::from(
    FnConversion::new(Callable::Path(parse_quote!(parse))).with_error(parse_quote!(ParseError)),
  );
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
  assert_eq!(rule, Rule::NeedsOptional("maybe_set"));
  assert_eq!(site.entry(), Some(&EntrySite::new("maybe_set", 0)));

  let mut model = super::model(vec![field("a", parse_quote!(Option<u8>))]);
  model.fields_mut()[0]
    .families_mut()
    .push_maybe_with(MaybeWithSpec::new());
  assert_eq!(rule_of(model.check()), Rule::NeedsOptional("maybe_with"));
}

#[test]
fn wrap_without_option() {
  let mut model = model(vec![field("a", parse_quote!(Option<u8>))]);
  model.fields_mut()[0]
    .families_mut()
    .push_setter(SetterSpec::new().with_wrap_some(true));
  assert_eq!(rule_of(model.check()), Rule::WrapWithoutOptional);
}

#[test]
fn needs_vec() {
  let mut model = model(vec![field("a", parse_quote!(Vec<u8>))]);
  model.fields_mut()[0]
    .families_mut()
    .seq_mut()
    .set_row(SeqKey::Remove, SeqMethodSpec::new().with_enabled(false));
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::NeedsSeq("remove"));
  assert_eq!(site.entry(), Some(&EntrySite::new("remove", 0)));
}

#[test]
fn vec_option_at_type_level() {
  let mut model = model(vec![vec_field("items")]);
  model.defaults_mut().seq_mut().set_row(
    SeqKey::Pop,
    SeqMethodSpec::new().with_common(CommonOptions::new().with_doc("d".into())),
  );
  assert_eq!(rule_of(model.check()), Rule::SeqOptionAtTypeLevel("doc"));

  // `item` at type level has no place in the model; a grammar refuses it with this rule.
  assert!(
    Rule::SeqOptionAtTypeLevel("item")
      .to_string()
      .contains("`item` belongs on a field")
  );
}

#[test]
fn const_vec_method() {
  let mut model = model(vec![vec_field("items")]);
  model.fields_mut()[0]
    .families_mut()
    .seq_mut()
    .set_row(SeqKey::Push, SeqMethodSpec::new().with_common(constness()));
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::ConstSeqMethod("push"));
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
    .seq_mut()
    .set_row(SeqKey::With, SeqMethodSpec::new().with_enabled(true));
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
     table, as `seq(item = ...)`, `map(item = ...)` or `set(item = ...)`"
  );

  // With a singular it is on.
  model.fields_mut()[0].set_shape(FieldShape::Seq(
    SeqShape::new().with_singular(ident("item")),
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
    .set_mut()
    .set_row(SetRow::With, SetMethodSpec::new().with_enabled(true));
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::AppendWithoutItem);
  assert_eq!(
    site,
    Site::field(1, Some(ident("tags"))).with_entry(EntrySite::new("set", 0).with_option("with"))
  );

  model.fields_mut()[1].set_shape(FieldShape::Set(SetShape::new().with_singular(ident("tag"))));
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
    .set_mut()
    .set_row(SetRow::Contains, SetMethodSpec::new().with_enabled(true));
  assert_eq!(
    rule_of(model.check()),
    Rule::NeedsShape(ShapeWord::Set, "contains")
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
    Rule::TableOptionAtTypeLevel(ShapeWord::Set, "item")
      .to_string()
      .contains("at type level `set(...)` takes switches only")
  );
}

#[test]
fn const_table_method() {
  let mut model = model(vec![members_field("tags")]);
  model.fields_mut()[0].families_mut().set_mut().set_row(
    SetRow::Insert,
    SetMethodSpec::new().with_common(constness()),
  );
  let (site, rule) = refusal(model.check());
  assert_eq!(rule, Rule::ConstTableMethod(ShapeWord::Set, "insert"));
  assert_eq!(
    site.entry(),
    Some(&EntrySite::new("insert", 0).with_option("const"))
  );
  assert_eq!(
    rule.to_string(),
    "the `set` methods are never const, and `insert` asks for `const`: the const reads are `x()` \
     and `x_mut()`"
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
  // A stated key, value or member is checked in the clause of each row that names it, and a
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
    field("tags", parse_quote!(BTreeSet<&'static str>)).with_shape(FieldShape::Set(
      SetShape::new().with_member(parse_quote!(&str)),
    )),
  ]);
  let (site, rule) = refusal(members.check());
  assert_eq!(
    rule,
    Rule::ElidedLifetimeInStatedType(ShapeWord::Set, "member")
  );
  assert_eq!(
    site.entry(),
    Some(&EntrySite::new("set", 0).with_option("member"))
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
      FieldShape::Set(SetShape::new().with_member(parse_quote!((u8, for<'a> fn(&'a u8))))),
      ShapeWord::Set,
      "member",
    ),
  ];
  for (shape, word, option) in cases {
    let mut f = field("storage", parse_quote!(u8)).with_shape(shape);
    for &row in MapRow::ALL {
      f.families_mut().map_mut().row_mut(row).set_enabled(false);
    }
    for &row in SetRow::ALL {
      f.families_mut().set_mut().row_mut(row).set_enabled(false);
    }
    // The other table must remain unauthored on the field.
    match word {
      ShapeWord::Map => f.families_mut().set_set(crate::SetTable::new()),
      ShapeWord::Set => f.families_mut().set_map(crate::MapTable::new()),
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
    let m = model(vec![
      field("s", parse_quote!(BTreeSet<u8>))
        .with_shape(FieldShape::Set(SetShape::new().with_member(ty))),
    ]);
    assert!(m.check().is_ok());
  }
}

#[test]
fn explicit_binders_in_user_equalities_are_left_to_rustc() {
  let predicate: syn::WherePredicate =
    parse_quote!(BTreeSet<u8>: for<'a> ::vitrina::Set<Member = Id<'a, T>>);
  for scope in ["item", "field", "row"] {
    let mut f = members_field("s");
    *f.ty_mut() = parse_quote!(BTreeSet<u8>);
    for &row in SetRow::ALL {
      f.families_mut()
        .set_mut()
        .row_mut(row)
        .set_enabled(row == SetRow::Insert);
    }
    let mut generics: syn::Generics = parse_quote!(<T: ?Sized>);
    match scope {
      "item" => generics
        .make_where_clause()
        .predicates
        .push(predicate.clone()),
      "field" => {
        f.set_bounds(vec![predicate.clone()]);
      }
      "row" => {
        f.families_mut()
          .set_mut()
          .row_mut(SetRow::Insert)
          .common_mut()
          .set_bounds(vec![predicate.clone()]);
      }
      _ => unreachable!(),
    };
    let m = model(vec![f]).with_generics(generics);
    assert!(m.check().is_ok(), "{scope}");
    assert!(m.emit_item().is_ok(), "{scope}");
    assert!(m.emit_impls().is_ok(), "{scope}");
  }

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
  assert!(m.check().is_ok());
  assert!(m.emit_impls().is_ok());
}

#[test]
fn binders_outside_a_read_equality_do_not_trigger_the_rule() {
  let bound: syn::WherePredicate = parse_quote!(BTreeSet<u8>: for<'a> ::vitrina::Set<Member = T>);
  let mut f = members_field("s");
  *f.ty_mut() = parse_quote!(BTreeSet<u8>);
  for &row in SetRow::ALL {
    f.families_mut()
      .set_mut()
      .row_mut(row)
      .set_enabled(row == SetRow::Len);
  }
  f.set_bounds(vec![bound.clone()]);
  let m = model(vec![f.clone()]).with_generics(parse_quote!(<T: ?Sized>));
  assert!(m.check().is_ok(), "len reads no associated type");

  f.families_mut()
    .set_mut()
    .row_mut(SetRow::Insert)
    .set_enabled(true);
  f.set_shape(FieldShape::Set(
    SetShape::new().with_member(parse_quote!(T)),
  ));
  let m = model(vec![f.clone()]).with_generics(parse_quote!(<T: ?Sized>));
  assert!(
    m.check().is_ok(),
    "a stated generic type does not read equalities"
  );

  f.set_shape(FieldShape::Set(SetShape::new()));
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
fn crossed_and_own_projections_are_left_to_rustc() {
  let map = |shape: MapShape| {
    model(vec![
      field("m", parse_quote!(M)).with_shape(FieldShape::Map(shape)),
    ])
    .with_generics(parse_quote!(<M>))
  };
  let cases = [
    MapShape::new().with_key(parse_quote!(<M as ::vitrina::Mapping>::Value)),
    MapShape::new().with_value(parse_quote!(::vitrina::Key<M>)),
    MapShape::new()
      .with_key(parse_quote!(::vitrina::Value<M>))
      .with_value(parse_quote!(::vitrina::Key<M>)),
    MapShape::new().with_value(syn::parse_str("<(M) as ::vitrina::Mapping<>>::Key").unwrap()),
    MapShape::new().with_key(parse_quote!(M::Value)),
    MapShape::new().with_key(parse_quote!(<M as ::vitrina::Mapping>::Key)),
  ];
  for shape in cases {
    let m = map(shape);
    assert!(m.check().is_ok());
    assert!(m.emit_item().is_ok());
    assert!(m.emit_impls().is_ok());
  }
  let tree = model(vec![field("m", parse_quote!(BTreeMap<K, V,>)).with_shape(
    FieldShape::Map(MapShape::new().with_key(parse_quote!(::vitrina::Value::<BTreeMap<K, V>>))),
  )])
  .with_generics(parse_quote!(<K, V>));
  assert!(tree.check().is_ok());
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
  let validate =
    Conversion::from(FnConversion::new(Callable::Path(parse_quote!(validate))).with_fallible(true));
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
  let field = field("a", parse_quote!(u8))
    .with_default(FieldDefault::new(DefaultSource::Value(expr)).with_func(DefaultFnSpec::new()));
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
  let fine = field("a", parse_quote!(u8)).with_default(
    FieldDefault::new(DefaultSource::Value(
      syn::parse_str(r#"{ let _ = stringify!("x"y); 1u8 }"#).unwrap(),
    ))
    .with_func(DefaultFnSpec::new()),
  );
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
      "`sett` is not a known word",
    ),
    (
      Rule::RenamedWord("vec", "seq"),
      "`vec` was renamed to `seq`",
    ),
    (Rule::DuplicateOption("vis"), "`vis` is given twice"),
    (Rule::WrongItemKind("unwrap"), "`unwrap` does not apply"),
    (
      Rule::Union,
      "only structs and enums are supported, not unions",
    ),
    (Rule::FnWithoutType, "needs `type`"),
    (Rule::TypeWithoutFn, "needs `fn`"),
    (
      Rule::OptionalWithSeq,
      "for an `Option` of a list, write `seq` alone (or with `optional(seq)`)",
    ),
    (
      Rule::TwoShapeWords(ShapeWord::Optional, ShapeWord::Map),
      "`optional` and `map` on one field: a field has one shape; for an `Option` of a map, write \
       `map` alone (or with `optional(map)`)",
    ),
    (
      Rule::TwoShapeWords(ShapeWord::Set, ShapeWord::Optional),
      "`set` and `optional` on one field: a field has one shape; for an `Option` of a set, write \
       `set` alone (or with `optional(set)`)",
    ),
    (
      Rule::TwoShapeWords(ShapeWord::Map, ShapeWord::Set),
      "`map` and `set` on one field: a field has one shape",
    ),
    (
      Rule::UnknownTableKey(ShapeWord::Map, "push".into()),
      "`push` is not a key of `map(...)`",
    ),
    (
      Rule::UnknownTableKey(ShapeWord::Set, "get".into()),
      "`get` is not a key of `set(...)`",
    ),
    (
      Rule::UnknownTableKey(ShapeWord::Set, "into".into()),
      "to generate `set_x`, write `setter(...)`",
    ),
    (
      Rule::TableOptionAtTypeLevel(ShapeWord::Map, "item"),
      "`item` belongs on a field",
    ),
    (
      Rule::TableOptionAtTypeLevel(ShapeWord::OptionalSeq, "item"),
      "at type level `optional(seq(...))` takes switches only",
    ),
    (
      Rule::UnknownSeqKey("push_all".into()),
      "`push_all` is not a `seq` key",
    ),
    (
      Rule::SeqOptionAtTypeLevel("item"),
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
    Site::field(2, Some(ident("port")))
      .with_entry(EntrySite::new("setter", 0).with_option("const")),
    Rule::ConstWithInto,
  );
  assert_eq!(
    error.to_string(),
    "field `port`, `setter` entry 0, option `const`: `into` and `try_into` call a trait method, \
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

#[test]
fn every_rule_message_is_neutral_to_crate_and_attribute_name() {
  let id = ident("X");
  let rules: Vec<Rule> = vec![
    Rule::UnknownWord("foo".into()),
    Rule::RenamedWord("vec", "seq"),
    Rule::DuplicateOption("vis"),
    Rule::NameAndRename,
    Rule::NotAtTypeLevel("name"),
    Rule::OptionNotAllowed("name"),
    Rule::SkipWithEntry("setter"),
    Rule::DuplicateEntry("setter"),
    Rule::WrongItemKind("unwrap"),
    Rule::Union,
    Rule::FamilyOnUnitStruct("setter"),
    Rule::TupleFieldNeedsRename,
    Rule::FieldShapeMismatch,
    Rule::CfgOnTupleField,
    Rule::NameCollision(NameCollision::new(id.clone(), Site::item())),
    Rule::ReservedName(ident("__vitrina_x")),
    Rule::ParamNamedLikeItem(id.clone()),
    Rule::ConstOnBareGeneric,
    Rule::FnWithoutType,
    Rule::InsideOptionalWithoutOptional,
    Rule::ConstWithInto,
    Rule::TryWithoutError,
    Rule::ErrorWithoutTry,
    Rule::TypeWithoutFn,
    Rule::ConstUpdate,
    Rule::ConstClear("clear"),
    Rule::ConstTake,
    Rule::OptionalWithSeq,
    Rule::NeedsOptional("maybe_set"),
    Rule::WrapWithoutOptional,
    Rule::NeedsSeq("push"),
    Rule::UnknownSeqKey("foo".into()),
    Rule::SeqOptionAtTypeLevel("vis"),
    Rule::ConstSeqMethod("push"),
    Rule::AppendWithoutItem,
    Rule::TwoShapeWords(ShapeWord::Optional, ShapeWord::Map),
    Rule::TwoShapeWords(ShapeWord::OptionalSeq, ShapeWord::Map),
    Rule::NeedsShape(ShapeWord::Set, "insert"),
    Rule::SkipNeedsShape(ShapeWord::Set),
    Rule::SkipNeedsShape(ShapeWord::Seq),
    Rule::SkipNeedsShape(ShapeWord::Optional),
    Rule::UnknownTableKey(ShapeWord::Set, "foo".into()),
    Rule::UnknownTableKey(ShapeWord::Set, "into".into()),
    Rule::UnknownTableKey(ShapeWord::OptionalMap, "foo".into()),
    Rule::TableOptionAtTypeLevel(ShapeWord::Set, "vis"),
    Rule::TableOptionAtTypeLevel(ShapeWord::OptionalSeq, "vis"),
    Rule::ConstTableMethod(ShapeWord::Set, "insert"),
    Rule::OptionsOnDisabledRow(ShapeWord::Seq, "len"),
    Rule::ElidedLifetimeInStatedType(ShapeWord::Map, "key"),
    Rule::ExplicitBinderInShape(ShapeWord::Set, "member"),
    Rule::CrossedProjection("key"),
    Rule::TryNewWithoutError,
    Rule::OpaqueCtorError(id.clone()),
    Rule::DuplicateCtor(id.clone()),
    Rule::UnknownCtor(id.clone()),
    Rule::DuplicateCtorRole(Some(id.clone())),
    Rule::DuplicateCtorRole(None),
    Rule::TryOutsideTryNew,
    Rule::TryIntoInCtorRole,
    Rule::InitWithParam("arg"),
    Rule::CtorRoleWithoutCtor("init"),
    Rule::DelegateToCtorWithParams(id.clone()),
    Rule::DelegateToFallibleCtor(id.clone()),
    Rule::FieldWithoutDefault,
    Rule::UnusedFieldDefault,
    Rule::AutoDefaultBesideGatedParam(id.clone()),
    Rule::TargetFeatureOnCalledItem(id.clone()),
    Rule::ParamNamedLikeGeneric(id.clone()),
    Rule::DuplicateArg(id.clone()),
    Rule::UnwrapWithoutPayload("unwrap"),
    Rule::StringFormOnNonUnitVariant,
    Rule::DisplayWithoutAsStr,
    Rule::ParseErrorNamedLikeEnum(id.clone()),
    Rule::AliasWithoutFromStr,
    Rule::StrWithoutStringForm,
    Rule::StringCollision(StringCollision::new("a".into(), id.clone())),
    Rule::TrimmedStringWhitespace(" a ".into()),
    Rule::UnparsableString("a/b".into()),
    Rule::VariantsOnNonEnum,
    Rule::EmptyNamedVariant,
    Rule::NonExhaustiveVariant,
    Rule::VisibilityInVariant,
    Rule::VariantStructWithoutFields,
    Rule::VariantStructNameTaken(id.clone()),
    Rule::DuplicateVariantStruct(id.clone()),
    Rule::VariantSelfHiddenByParam(id.clone()),
    Rule::LiteralSuffix(id),
    Rule::AttributedPath,
    Rule::GenericArgsInModulePath,
  ];

  // Exhaustive match keeps the list above synced when a new variant is added to `Rule`.
  let mut covered = 0usize;
  for rule in &rules {
    match rule {
      Rule::UnknownWord(_)
      | Rule::RenamedWord(_, _)
      | Rule::DuplicateOption(_)
      | Rule::NameAndRename
      | Rule::NotAtTypeLevel(_)
      | Rule::OptionNotAllowed(_)
      | Rule::SkipWithEntry(_)
      | Rule::DuplicateEntry(_)
      | Rule::WrongItemKind(_)
      | Rule::Union
      | Rule::FamilyOnUnitStruct(_)
      | Rule::TupleFieldNeedsRename
      | Rule::FieldShapeMismatch
      | Rule::CfgOnTupleField
      | Rule::NameCollision(_)
      | Rule::ReservedName(_)
      | Rule::ParamNamedLikeItem(_)
      | Rule::ConstOnBareGeneric
      | Rule::FnWithoutType
      | Rule::InsideOptionalWithoutOptional
      | Rule::ConstWithInto
      | Rule::TryWithoutError
      | Rule::ErrorWithoutTry
      | Rule::TypeWithoutFn
      | Rule::ConstUpdate
      | Rule::ConstClear(_)
      | Rule::ConstTake
      | Rule::OptionalWithSeq
      | Rule::NeedsOptional(_)
      | Rule::WrapWithoutOptional
      | Rule::NeedsSeq(_)
      | Rule::UnknownSeqKey(_)
      | Rule::SeqOptionAtTypeLevel(_)
      | Rule::ConstSeqMethod(_)
      | Rule::AppendWithoutItem
      | Rule::TwoShapeWords(_, _)
      | Rule::NeedsShape(_, _)
      | Rule::SkipNeedsShape(_)
      | Rule::UnknownTableKey(_, _)
      | Rule::TableOptionAtTypeLevel(_, _)
      | Rule::ConstTableMethod(_, _)
      | Rule::OptionsOnDisabledRow(_, _)
      | Rule::ElidedLifetimeInStatedType(_, _)
      | Rule::ExplicitBinderInShape(_, _)
      | Rule::CrossedProjection(_)
      | Rule::TryNewWithoutError
      | Rule::OpaqueCtorError(_)
      | Rule::DuplicateCtor(_)
      | Rule::UnknownCtor(_)
      | Rule::DuplicateCtorRole(_)
      | Rule::TryOutsideTryNew
      | Rule::TryIntoInCtorRole
      | Rule::InitWithParam(_)
      | Rule::CtorRoleWithoutCtor(_)
      | Rule::DelegateToCtorWithParams(_)
      | Rule::DelegateToFallibleCtor(_)
      | Rule::FieldWithoutDefault
      | Rule::UnusedFieldDefault
      | Rule::AutoDefaultBesideGatedParam(_)
      | Rule::TargetFeatureOnCalledItem(_)
      | Rule::ParamNamedLikeGeneric(_)
      | Rule::DuplicateArg(_)
      | Rule::UnwrapWithoutPayload(_)
      | Rule::StringFormOnNonUnitVariant
      | Rule::DisplayWithoutAsStr
      | Rule::ParseErrorNamedLikeEnum(_)
      | Rule::AliasWithoutFromStr
      | Rule::StrWithoutStringForm
      | Rule::StringCollision(_)
      | Rule::TrimmedStringWhitespace(_)
      | Rule::UnparsableString(_)
      | Rule::VariantsOnNonEnum
      | Rule::EmptyNamedVariant
      | Rule::NonExhaustiveVariant
      | Rule::VisibilityInVariant
      | Rule::VariantStructWithoutFields
      | Rule::VariantStructNameTaken(_)
      | Rule::DuplicateVariantStruct(_)
      | Rule::VariantSelfHiddenByParam(_)
      | Rule::LiteralSuffix(_)
      | Rule::AttributedPath
      | Rule::GenericArgsInModulePath => covered += 1,
    }
    let message = rule.to_string();
    let lower = message.to_ascii_lowercase();
    let without_prefix = lower.replace("__vitrina", "");
    assert!(
      !without_prefix.contains("vitrina"),
      "diagnostic mentions crate name: {message:?} ({rule:?})"
    );
    assert!(
      !lower.contains("#[view"),
      "diagnostic mentions attribute name: {message:?} ({rule:?})"
    );
  }
  assert_eq!(covered, rules.len());
}

#[test]
fn reserved_name_in_method_vis_is_refused() {
  let vis: syn::Visibility = parse_quote!(pub(in crate::__vitrina_mod));
  let reserved = Rule::ReservedName(ident("__vitrina_mod"));

  let s = model(vec![field("a", parse_quote!(u8))]).with_method_vis(vis.clone());
  assert_eq!(
    refusal(s.check()),
    (
      Site::item().with_entry(EntrySite::new("vis", 0)),
      reserved.clone()
    )
  );

  let f = model(vec![
    field("a", parse_quote!(u8)).with_method_vis(vis.clone()),
  ]);
  assert_eq!(
    refusal(f.check()),
    (
      Site::field(0, Some(ident("a"))).with_entry(EntrySite::new("vis", 0)),
      reserved.clone()
    )
  );

  let e = unit_enum(&["A"]).with_method_vis(vis.clone());
  assert_eq!(
    refusal(e.check()),
    (
      Site::item().with_entry(EntrySite::new("vis", 0)),
      reserved.clone()
    )
  );

  let v =
    EnumModel::new(ident("E")).with_variant(VariantModel::new(ident("A")).with_method_vis(vis));
  assert_eq!(
    refusal(v.check()),
    (
      Site::variant(0, ident("A")).with_entry(EntrySite::new("vis", 0)),
      reserved
    )
  );
}

#[test]
fn skip_shape_mismatch_is_refused_in_model() {
  // Field-level `skip(set)` on a plain field.
  let mut balance = field("balance", parse_quote!(u64));
  balance
    .families_mut()
    .skips_extend(SetRow::ALL.iter().copied().map(Family::Set));
  let mut account = model(vec![balance]);
  account.defaults_mut().push_setter(SetterSpec::new());
  let (site, rule) = refusal(account.check());
  assert_eq!(rule, Rule::SkipNeedsShape(ShapeWord::Set));
  assert_eq!(
    site,
    Site::field(0, Some(ident("balance"))).with_entry(EntrySite::new("skip", 0).with_option("set"))
  );
  assert!(rule.to_string().contains("skip(setter)"));

  // Field-level mismatches for every other shape word.
  for (family, expected) in [
    (Family::Seq(SeqKey::Push), ShapeWord::Seq),
    (Family::SeqTake, ShapeWord::Seq),
    (Family::Map(MapRow::Insert), ShapeWord::Map),
    (Family::MapReplace, ShapeWord::Map),
    (Family::SetTake, ShapeWord::Set),
    (Family::MaybeSet, ShapeWord::Optional),
    (
      Family::OptionalSeq(crate::OptionalSeqRow::Map),
      ShapeWord::OptionalSeq,
    ),
    (
      Family::OptionalMap(crate::OptionalMapRow::Map),
      ShapeWord::OptionalMap,
    ),
    (
      Family::OptionalSet(crate::OptionalSetRow::Map),
      ShapeWord::OptionalSet,
    ),
  ] {
    let mut plain = field("x", parse_quote!(u8));
    plain.families_mut().push_skip(family);
    let (_, rule) = refusal(model(vec![plain]).check());
    assert_eq!(rule, Rule::SkipNeedsShape(expected), "{family:?}");
  }

  // Type-level `skip(set)` where no field is a `set`.
  let mut no_set = model(vec![field("x", parse_quote!(u8))]);
  no_set
    .defaults_mut()
    .skips_extend(SetRow::ALL.iter().copied().map(Family::Set));
  let (site, rule) = refusal(no_set.check());
  assert_eq!(rule, Rule::SkipNeedsShape(ShapeWord::Set));
  assert_eq!(
    site,
    Site::item().with_entry(EntrySite::new("skip", 0).with_option("len"))
  );

  // Type-level `skip(set)` is accepted once a `set` field exists.
  let mut has_set = model(vec![
    field("tags", parse_quote!(BTreeSet<u8>)).with_shape(FieldShape::Set(SetShape::new())),
    field("x", parse_quote!(u8)),
  ]);
  has_set
    .defaults_mut()
    .skips_extend(SetRow::ALL.iter().copied().map(Family::Set));
  assert!(has_set.check().is_ok());
}

#[test]
fn explicit_table_replace_false_conflicts_with_inherited_replace() {
  for (shape, word, set_off) in [
    (
      FieldShape::Seq(SeqShape::new()),
      "seq",
      (|d: &mut crate::Families| {
        d.seq_mut().set_replace(false);
      }) as fn(&mut crate::Families),
    ),
    (
      FieldShape::Map(MapShape::new()),
      "map",
      (|d: &mut crate::Families| {
        d.map_mut().set_replace(false);
      }) as fn(&mut crate::Families),
    ),
    (
      FieldShape::Set(SetShape::new()),
      "set",
      (|d: &mut crate::Families| {
        d.set_mut().set_replace(false);
      }) as fn(&mut crate::Families),
    ),
  ] {
    let mut s = model(vec![field("values", parse_quote!(T)).with_shape(shape)]);
    s.defaults_mut().push_replace(crate::ReplaceSpec::new());
    set_off(s.defaults_mut());
    let (site, rule) = refusal(s.check());
    assert_eq!(rule, Rule::SkipWithEntry("replace"), "{word}");
    assert_eq!(
      site,
      Site::item().with_entry(EntrySite::new(word, 0).with_option("replace")),
      "{word}"
    );

    // Settled on the field by `skip(replace)` or an unnamed `replace` entry.
    let mut settled_skip = s.clone();
    settled_skip.fields_mut()[0]
      .families_mut()
      .push_skip(Family::Replace);
    assert!(settled_skip.check().is_ok(), "{word} skip");
    assert!(
      settled_skip
        .merge_field(0)
        .unwrap()
        .families()
        .replaces()
        .is_empty()
    );

    let mut settled_on = s;
    settled_on.fields_mut()[0]
      .families_mut()
      .push_replace(crate::ReplaceSpec::new());
    assert!(settled_on.check().is_ok(), "{word} replace");
    assert_eq!(
      settled_on
        .merge_field(0)
        .unwrap()
        .families()
        .replaces()
        .len(),
      1
    );
  }
}

#[test]
fn explicit_table_take_true_conflicts_with_skip_take_in_model() {
  for (shape, word, scoped_skip, set_on) in [
    (
      FieldShape::Seq(SeqShape::new()),
      "seq",
      Family::SeqTake,
      (|d: &mut crate::Families| {
        d.seq_mut().set_take(true);
      }) as fn(&mut crate::Families),
    ),
    (
      FieldShape::Map(MapShape::new()),
      "map",
      Family::MapTake,
      (|d: &mut crate::Families| {
        d.map_mut().set_take(true);
      }) as fn(&mut crate::Families),
    ),
    (
      FieldShape::Set(SetShape::new()),
      "set",
      Family::SetTake,
      (|d: &mut crate::Families| {
        d.set_mut().set_take(true);
      }) as fn(&mut crate::Families),
    ),
  ] {
    for skip in [Family::Take, scoped_skip] {
      let mut s = model(vec![
        field("values", parse_quote!(Vec<u8>)).with_shape(shape.clone()),
      ]);
      s.defaults_mut().push_skip(skip);
      set_on(s.defaults_mut());
      let (site, rule) = refusal(s.check());
      assert_eq!(rule, Rule::SkipWithEntry("take"), "{word} {skip:?}");
      assert_eq!(
        site,
        Site::item().with_entry(EntrySite::new(word, 0).with_option("take")),
        "{word} {skip:?}"
      );
    }
  }
}

#[test]
fn unit_struct_refuses_skips_and_table_switches_in_model() {
  let mut marker = StructModel::new(ident("Marker"), StructShape::Unit);
  marker.defaults_mut().push_skip(Family::Setter);
  let (site, rule) = refusal(marker.check());
  assert_eq!(rule, Rule::FamilyOnUnitStruct("setter"));
  assert_eq!(
    site,
    Site::item().with_entry(EntrySite::new("skip", 0).with_option("setter"))
  );

  let mut skip_all = StructModel::new(ident("Marker"), StructShape::Unit);
  skip_all.defaults_mut().set_skip_all(true);
  let (site, rule) = refusal(skip_all.check());
  assert_eq!(rule, Rule::FamilyOnUnitStruct("skip"));
  assert_eq!(site, Site::item().with_entry(EntrySite::new("skip", 0)));

  let mut seq_take_false = StructModel::new(ident("Marker"), StructShape::Unit);
  seq_take_false.defaults_mut().seq_mut().set_take(false);
  assert_eq!(
    refusal(seq_take_false.check()),
    (
      Site::item().with_entry(EntrySite::new("seq", 0)),
      Rule::FamilyOnUnitStruct("seq")
    )
  );

  let mut map_replace_false = StructModel::new(ident("Marker"), StructShape::Unit);
  map_replace_false
    .defaults_mut()
    .map_mut()
    .set_replace(false);
  assert_eq!(
    refusal(map_replace_false.check()),
    (
      Site::item().with_entry(EntrySite::new("map", 0)),
      Rule::FamilyOnUnitStruct("map")
    )
  );

  let mut set_take_false = StructModel::new(ident("Marker"), StructShape::Unit);
  set_take_false.defaults_mut().set_mut().set_take(false);
  assert_eq!(
    refusal(set_take_false.check()),
    (
      Site::item().with_entry(EntrySite::new("set", 0)),
      Rule::FamilyOnUnitStruct("set")
    )
  );
}

#[test]
fn callable_expr_checks_reserved_names_and_string_suffixes() {
  let mut pinned = field("a", parse_quote!(String));
  pinned
    .families_mut()
    .push_getter(
      GetterSpec::new().with_view(ViewSpec::Pinned(PinnedView::new(
        parse_quote!(&str),
        Callable::Expr(parse_quote!(|s: &String| {
          let _ = __vitrina_secret;
          s.as_str()
        })),
      ))),
    );
  assert_eq!(
    refusal(model(vec![pinned]).check()),
    (
      Site::field(0, Some(ident("a"))).with_entry(EntrySite::new("get", 0).with_option("fn")),
      Rule::ReservedName(ident("__vitrina_secret"))
    )
  );

  let mut converted = field("a", parse_quote!(u8));
  converted
    .families_mut()
    .push_setter(
      SetterSpec::new().with_conversion(Conversion::from(FnConversion::new(Callable::Expr(
        parse_quote!(|x: u8| {
          let _ = "a"bad;
          x
        }),
      )))),
    );
  assert_eq!(
    refusal(model(vec![converted]).check()),
    (
      Site::field(0, Some(ident("a"))).with_entry(EntrySite::new("setter", 0).with_option("fn")),
      Rule::LiteralSuffix(ident("bad"))
    )
  );
}

#[test]
fn keyword_ctor_selection_distinguishes_gen_and_raw_gen() {
  let gen_ident: syn::Ident = parse_quote!(gen);
  let raw_gen: syn::Ident = parse_quote!(r#gen);

  let mut x = field("x", parse_quote!(u8));
  x.push_ctor_role(
    CtorRole::new()
      .with_ctor(raw_gen.clone())
      .with_init(Init::Value(parse_quote!(7))),
  );
  let s = model(vec![x])
    .with_ctor(CtorModel::new(gen_ident.clone()))
    .with_ctor(CtorModel::new(raw_gen.clone()))
    .with_default(DefaultModel::new().with_mode(DefaultMode::Delegate(raw_gen.clone())));
  assert!(s.check().is_ok());

  let emitted = s.emit_impls().unwrap().to_string();
  assert!(emitted.contains("fn gen_ (x : u8)"), "{emitted}");
  assert!(emitted.contains("fn r#gen ()"), "{emitted}");
  assert_eq!(
    emitted
      .matches("impl :: core :: default :: Default")
      .count(),
    1,
    "{emitted}"
  );
  assert!(emitted.contains("Self :: r#gen ()"), "{emitted}");

  // Distinct roles targeting `gen` and `r#gen` do not collide.
  let mut y = field("y", parse_quote!(u8));
  y.push_ctor_role(
    CtorRole::new()
      .with_ctor(gen_ident.clone())
      .with_init(Init::Value(parse_quote!(1))),
  );
  y.push_ctor_role(
    CtorRole::new()
      .with_ctor(raw_gen.clone())
      .with_init(Init::Value(parse_quote!(2))),
  );
  let both = model(vec![y])
    .with_ctor(CtorModel::new(gen_ident))
    .with_ctor(CtorModel::new(raw_gen));
  assert!(both.check().is_ok());

  // `gen` and `gen_` denote the same emitted constructor name and collide in ctor roles.
  let mut dup = field("z", parse_quote!(u8));
  dup.push_ctor_role(
    CtorRole::new()
      .with_ctor(parse_quote!(gen))
      .with_init(Init::Value(parse_quote!(1))),
  );
  dup.push_ctor_role(
    CtorRole::new()
      .with_ctor(parse_quote!(gen_))
      .with_init(Init::Value(parse_quote!(2))),
  );
  let dup_model = model(vec![dup]).with_ctor(CtorModel::new(parse_quote!(gen)));
  assert_eq!(
    rule_of(dup_model.check()),
    Rule::DuplicateCtorRole(Some(parse_quote!(gen_)))
  );
}

#[test]
fn ctor_role_without_applicable_constructor_is_refused() {
  // No constructor declared at all: `init`, `into`, and `fn` are each refused at their option.
  let mut with_init = field("x", parse_quote!(u8));
  with_init.push_ctor_role(CtorRole::new().with_init(Init::Path(parse_quote!(missing_factory))));
  let s_init =
    model(vec![with_init]).with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  assert_eq!(
    refusal(s_init.check()),
    (
      Site::field(0, Some(ident("x"))).with_entry(EntrySite::new("new", 0).with_option("init")),
      Rule::CtorRoleWithoutCtor("init")
    )
  );

  let mut with_into = field("x", parse_quote!(String));
  with_into.push_ctor_role(CtorRole::new().with_conversion(Conversion::Into));
  assert_eq!(
    refusal(model(vec![with_into]).check()),
    (
      Site::field(0, Some(ident("x"))).with_entry(EntrySite::new("new", 0).with_option("into")),
      Rule::CtorRoleWithoutCtor("into")
    )
  );

  let mut with_fn = field("x", parse_quote!(u8));
  with_fn.push_ctor_role(CtorRole::new().with_conversion(Conversion::from(
    FnConversion::new(Callable::Path(parse_quote!(parse_u8))).with_fallible(true),
  )));
  assert_eq!(
    refusal(model(vec![with_fn]).check()),
    (
      Site::field(0, Some(ident("x"))).with_entry(EntrySite::new("new", 0).with_option("fn")),
      Rule::CtorRoleWithoutCtor("fn")
    )
  );

  // Every constructor already has its own explicit role on the field, leaving the unrestricted
  // role with no constructor to apply to.
  let mut shadowed = field("x", parse_quote!(u8));
  shadowed.push_ctor_role(CtorRole::new().with_ctor(ident("new")).with_arg(true));
  shadowed.push_ctor_role(CtorRole::new().with_init(Init::Value(parse_quote!(1))));
  let s_shadowed = model(vec![shadowed]).with_ctor(CtorModel::new(ident("new")));
  assert_eq!(
    refusal(s_shadowed.check()),
    (
      Site::field(0, Some(ident("x"))).with_entry(EntrySite::new("new", 1).with_option("init")),
      Rule::CtorRoleWithoutCtor("init")
    )
  );
}

#[test]
fn table_row_options_on_inactive_or_disabled_rows_are_refused_in_all_tables() {
  let rename_count = CommonOptions::new().with_rename(parse_quote!(count));

  // 1. `seq`: opt-in row `Len` with options but not enabled, and explicitly disabled `Push`.
  let mut seq_inactive = model(vec![vec_field("items")]);
  seq_inactive.fields_mut()[0]
    .families_mut()
    .seq_mut()
    .set_row(
      SeqKey::Len,
      SeqMethodSpec::new().with_common(rename_count.clone()),
    );
  assert_eq!(
    rule_of(seq_inactive.check()),
    Rule::OptionsOnDisabledRow(ShapeWord::Seq, "len")
  );

  let mut seq_disabled = model(vec![vec_field("items")]);
  seq_disabled.fields_mut()[0]
    .families_mut()
    .seq_mut()
    .set_row(
      SeqKey::Push,
      SeqMethodSpec::new()
        .with_enabled(false)
        .with_common(rename_count.clone()),
    );
  assert_eq!(
    rule_of(seq_disabled.check()),
    Rule::OptionsOnDisabledRow(ShapeWord::Seq, "push")
  );

  // 2. `map`: opt-in row `Len` inactive, and explicitly disabled `Insert`.
  let mut map_inactive = model(vec![map_field("scores")]);
  map_inactive.fields_mut()[0]
    .families_mut()
    .map_mut()
    .set_row(
      MapRow::Len,
      MapMethodSpec::new().with_common(rename_count.clone()),
    );
  assert_eq!(
    rule_of(map_inactive.check()),
    Rule::OptionsOnDisabledRow(ShapeWord::Map, "len")
  );

  let mut map_disabled = model(vec![map_field("scores")]);
  map_disabled.fields_mut()[0]
    .families_mut()
    .map_mut()
    .set_row(
      MapRow::Insert,
      MapMethodSpec::new()
        .with_enabled(false)
        .with_common(rename_count.clone()),
    );
  assert_eq!(
    rule_of(map_disabled.check()),
    Rule::OptionsOnDisabledRow(ShapeWord::Map, "insert")
  );

  // 3. `set`: opt-in row `Len` inactive, and explicitly disabled `Insert`.
  let mut set_inactive = model(vec![members_field("tags")]);
  set_inactive.fields_mut()[0]
    .families_mut()
    .set_mut()
    .set_row(
      SetRow::Len,
      SetMethodSpec::new().with_common(rename_count.clone()),
    );
  assert_eq!(
    rule_of(set_inactive.check()),
    Rule::OptionsOnDisabledRow(ShapeWord::Set, "len")
  );

  let mut set_disabled = model(vec![members_field("tags")]);
  set_disabled.fields_mut()[0]
    .families_mut()
    .set_mut()
    .set_row(
      SetRow::Insert,
      SetMethodSpec::new()
        .with_enabled(false)
        .with_common(rename_count.clone()),
    );
  assert_eq!(
    rule_of(set_disabled.check()),
    Rule::OptionsOnDisabledRow(ShapeWord::Set, "insert")
  );

  // 4. Optional-collection tables: `optional(seq)`, `optional(map)`, `optional(set)`.
  let mut opt_seq = field("xs", parse_quote!(Option<Vec<u8>>))
    .with_optional_collection(crate::OptionalCollection::Seq);
  opt_seq.families_mut().optional_seq_mut().set_row(
    crate::OptionalSeqRow::MapMut,
    crate::OptionalSeqMethodSpec::new().with_common(rename_count.clone()),
  );
  assert_eq!(
    rule_of(model(vec![opt_seq]).check()),
    Rule::OptionsOnDisabledRow(ShapeWord::OptionalSeq, "map_mut")
  );

  let mut opt_map = field("m", parse_quote!(Option<BTreeMap<u8, u8>>))
    .with_optional_collection(crate::OptionalCollection::Map);
  opt_map.families_mut().optional_map_mut().set_row(
    crate::OptionalMapRow::Map,
    crate::OptionalMapMethodSpec::new()
      .with_enabled(false)
      .with_common(rename_count.clone()),
  );
  assert_eq!(
    rule_of(model(vec![opt_map]).check()),
    Rule::OptionsOnDisabledRow(ShapeWord::OptionalMap, "map")
  );

  let mut opt_set = field("s", parse_quote!(Option<BTreeSet<u8>>))
    .with_optional_collection(crate::OptionalCollection::Set);
  opt_set.families_mut().optional_set_mut().set_row(
    crate::OptionalSetRow::Replace,
    crate::OptionalSetMethodSpec::new().with_common(rename_count),
  );
  assert_eq!(
    rule_of(model(vec![opt_set]).check()),
    Rule::OptionsOnDisabledRow(ShapeWord::OptionalSet, "replace")
  );
}

#[test]
fn model_checks_attributed_expr_paths_and_generic_module_paths() {
  let attributed: syn::ExprPath = parse_quote!(
    #[cfg(any())]
    make
  );

  // `DefaultSource::Path`
  let with_default = field("a", parse_quote!(u8))
    .with_default(FieldDefault::new(DefaultSource::Path(attributed.clone())));
  assert_eq!(
    rule_of(model(vec![with_default]).check()),
    Rule::AttributedPath
  );

  // `Init::Path`
  let mut with_init = field("a", parse_quote!(u8));
  with_init.push_ctor_role(CtorRole::new().with_init(Init::Path(attributed.clone())));
  assert_eq!(
    rule_of(
      model(vec![with_init])
        .with_ctor(CtorModel::new(ident("new")))
        .check()
    ),
    Rule::AttributedPath
  );

  // `Callable::Path` in getter, setter, and ctor role
  let mut with_getter = field("a", parse_quote!(u8));
  with_getter
    .families_mut()
    .push_getter(
      GetterSpec::new().with_view(ViewSpec::Pinned(PinnedView::new(
        parse_quote!(u8),
        Callable::Path(attributed.clone()),
      ))),
    );
  assert_eq!(
    rule_of(model(vec![with_getter]).check()),
    Rule::AttributedPath
  );

  let mut with_setter = field("a", parse_quote!(u8));
  with_setter
    .families_mut()
    .push_setter(
      SetterSpec::new().with_conversion(Conversion::from(FnConversion::new(Callable::Path(
        attributed.clone(),
      )))),
    );
  assert_eq!(
    rule_of(model(vec![with_setter]).check()),
    Rule::AttributedPath
  );

  let mut with_ctor_fn = field("a", parse_quote!(u8));
  with_ctor_fn.push_ctor_role(CtorRole::new().with_conversion(Conversion::from(
    FnConversion::new(Callable::Path(attributed)),
  )));
  assert_eq!(
    rule_of(
      model(vec![with_ctor_fn])
        .with_ctor(CtorModel::new(ident("new")))
        .check()
    ),
    Rule::AttributedPath
  );

  // Generic arguments in module paths: `crate_path` and `derives` on structs, enums, and variants.
  let bad_mod: syn::Path = parse_quote!(::vitrina::<u8>);
  let bad_derive: syn::Path = parse_quote!(Clone::<u8>);

  assert_eq!(
    rule_of(
      model(vec![field("a", parse_quote!(u8))])
        .with_crate_path(bad_mod.clone())
        .check()
    ),
    Rule::GenericArgsInModulePath
  );
  assert_eq!(
    rule_of(
      model(vec![field("a", parse_quote!(u8))])
        .with_derive(bad_derive.clone())
        .check()
    ),
    Rule::GenericArgsInModulePath
  );
  assert_eq!(
    rule_of(unit_enum(&["A"]).with_crate_path(bad_mod.clone()).check()),
    Rule::GenericArgsInModulePath
  );
  assert_eq!(
    rule_of(unit_enum(&["A"]).with_derive(bad_derive.clone()).check()),
    Rule::GenericArgsInModulePath
  );

  let item_enum: syn::ItemEnum = parse_quote!(
    enum E {
      A { x: u8 },
    }
  );
  assert_eq!(
    rule_of(
      crate::VariantStructs::new(item_enum.clone())
        .with_crate_path(bad_mod)
        .check()
    ),
    Rule::GenericArgsInModulePath
  );
  assert_eq!(
    rule_of(
      crate::VariantStructs::new(item_enum.clone())
        .with_derive(bad_derive.clone())
        .check()
    ),
    Rule::GenericArgsInModulePath
  );
  let mut variant_derive = crate::VariantStructs::new(item_enum);
  variant_derive.spec_mut(0).push_derive(bad_derive);
  assert_eq!(
    rule_of(variant_derive.check()),
    Rule::GenericArgsInModulePath
  );
}

#[test]
fn skip_optional_stays_scoped_to_optional_fields_and_suppresses_take_and_replace() {
  use crate::{OptionalShape, RefSpec, ReplaceSpec, TakeSpec};

  let mut m = model(vec![
    field("count", parse_quote!(u8)),
    field("limit", parse_quote!(Option<u8>)).with_shape(FieldShape::Optional(OptionalShape::new())),
  ]);
  m.defaults_mut().push_ref(RefSpec::new());
  m.defaults_mut().push_take(TakeSpec::new());
  m.defaults_mut().push_replace(ReplaceSpec::new());
  m.defaults_mut().skips_extend([
    Family::OptionalRef,
    Family::OptionalRefMut,
    Family::MaybeSet,
    Family::MaybeWith,
    Family::OptionalTake,
    Family::OptionalReplace,
  ]);
  let merged = m.merge_fields().unwrap();
  assert_eq!(merged[0].families().refs().len(), 1);
  assert_eq!(merged[0].families().takes().len(), 1);
  assert_eq!(merged[0].families().replaces().len(), 1);
  assert!(merged[1].families().refs().is_empty());
  assert!(merged[1].families().ref_muts().is_empty());
  assert!(merged[1].families().takes().is_empty());
  assert!(merged[1].families().replaces().is_empty());

  // Field-level `skip(optional)` on a plain field is refused with `SkipNeedsShape(Optional)`.
  let mut plain = field("count", parse_quote!(u8));
  plain.families_mut().push_skip(Family::OptionalRef);
  assert_eq!(
    rule_of(model(vec![plain]).check()),
    Rule::SkipNeedsShape(ShapeWord::Optional)
  );

  // Field-level `ref` plus `skip(optional)` on an optional field conflicts.
  let mut conflict =
    field("limit", parse_quote!(Option<u8>)).with_shape(FieldShape::Optional(OptionalShape::new()));
  conflict.families_mut().push_ref(RefSpec::new());
  conflict.families_mut().push_skip(Family::OptionalRef);
  assert_eq!(
    rule_of(model(vec![conflict]).check()),
    Rule::SkipWithEntry("ref")
  );
}

#[test]
fn unused_field_default_is_refused_unless_consumed() {
  let raw = field("count", parse_quote!(u32))
    .with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(3))));
  let (site, rule) = refusal(model(vec![raw.clone()]).check());
  assert_eq!(rule, Rule::UnusedFieldDefault);
  assert_eq!(
    site,
    Site::field(0, Some(ident("count"))).with_entry(EntrySite::new("default", 0))
  );

  // Any of the four consumers satisfies the check.
  assert!(
    model(vec![raw.clone()])
      .with_ctor(CtorModel::new(ident("new")))
      .check()
      .is_ok()
  );
  assert!(
    model(vec![raw.clone()])
      .with_default(DefaultModel::new())
      .check()
      .is_ok()
  );
  let with_fn = field("count", parse_quote!(u32)).with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(3))).with_func(DefaultFnSpec::new()),
  );
  assert!(model(vec![with_fn]).check().is_ok());
  let with_const = field("count", parse_quote!(u32)).with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(3))).with_constant(DefaultConstSpec::new()),
  );
  assert!(model(vec![with_const]).check().is_ok());
}

#[test]
fn ctor_role_arg_without_applicable_ctor_is_refused() {
  let arg_field = field("count", parse_quote!(u32))
    .with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(3))))
    .with_ctor_role(CtorRole::new().with_arg(true));
  let m = model(vec![arg_field]).with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  let (site, rule) = refusal(m.check());
  assert_eq!(rule, Rule::CtorRoleWithoutCtor("arg"));
  assert_eq!(
    site,
    Site::field(0, Some(ident("count"))).with_entry(EntrySite::new("new", 0).with_option("arg"))
  );

  // Also refused when every declared constructor already has an explicit role on that field.
  let shadowed = field("x", parse_quote!(u8))
    .with_ctor_role(
      CtorRole::new()
        .with_ctor(ident("new"))
        .with_init(Init::Value(parse_quote!(1))),
    )
    .with_ctor_role(CtorRole::new().with_arg(true));
  let m = model(vec![shadowed]).with_ctor(CtorModel::new(ident("new")));
  let (site, rule) = refusal(m.check());
  assert_eq!(rule, Rule::CtorRoleWithoutCtor("arg"));
  assert_eq!(
    site,
    Site::field(0, Some(ident("x"))).with_entry(EntrySite::new("new", 1).with_option("arg"))
  );
}

#[test]
fn two_shape_words_on_one_field_are_refused_in_model() {
  for (first, second, expected_rule, expected_word) in [
    (
      FieldShape::Optional(OptionalShape::new()),
      FieldShape::Seq(SeqShape::new()),
      Rule::OptionalWithSeq,
      "seq",
    ),
    (
      FieldShape::Seq(SeqShape::new()),
      FieldShape::Optional(OptionalShape::new()),
      Rule::OptionalWithSeq,
      "optional",
    ),
    (
      FieldShape::Optional(OptionalShape::new()),
      FieldShape::Map(MapShape::new()),
      Rule::TwoShapeWords(ShapeWord::Optional, ShapeWord::Map),
      "map",
    ),
    (
      FieldShape::Optional(OptionalShape::new()),
      FieldShape::Set(SetShape::new()),
      Rule::TwoShapeWords(ShapeWord::Optional, ShapeWord::Set),
      "set",
    ),
    (
      FieldShape::Seq(SeqShape::new()),
      FieldShape::Map(MapShape::new()),
      Rule::TwoShapeWords(ShapeWord::Seq, ShapeWord::Map),
      "map",
    ),
    (
      FieldShape::Map(MapShape::new()),
      FieldShape::Set(SetShape::new()),
      Rule::TwoShapeWords(ShapeWord::Map, ShapeWord::Set),
      "set",
    ),
  ] {
    let f = field("items", parse_quote!(Vec<u8>))
      .with_shape(first)
      .with_shape(second);
    let m = model(vec![f]);
    let (site, rule) = refusal(m.check());
    assert_eq!(rule, expected_rule);
    assert_eq!(
      site,
      Site::field(0, Some(ident("items"))).with_entry(EntrySite::new(expected_word, 0))
    );
    assert_eq!(rule_of(m.emit_impls()), expected_rule);
  }

  for (first, second, expected_word) in [
    (
      crate::OptionalCollection::Seq,
      crate::OptionalCollection::Map,
      "optional(map)",
    ),
    (
      crate::OptionalCollection::Map,
      crate::OptionalCollection::Set,
      "optional(set)",
    ),
    (
      crate::OptionalCollection::Set,
      crate::OptionalCollection::Seq,
      "optional(seq)",
    ),
  ] {
    let f = field("items", parse_quote!(Option<Vec<u8>>))
      .with_optional_collection(first)
      .with_optional_collection(second);
    let m = model(vec![f]);
    let (site, rule) = refusal(m.check());
    assert_eq!(rule, Rule::TwoShapeWords(first.word(), second.word()));
    assert_eq!(
      site,
      Site::field(0, Some(ident("items"))).with_entry(EntrySite::new(expected_word, 0))
    );
  }

  // Updating the same shape, combining `optional` with an optional-collection table, or
  // explicitly resetting to `Plain` / `None` before choosing another shape remains valid.
  let same_shape = field("items", parse_quote!(Vec<u8>))
    .with_shape(FieldShape::Seq(SeqShape::new()))
    .with_shape(FieldShape::Seq(
      SeqShape::new().with_singular(ident("item")),
    ));
  assert!(model(vec![same_shape]).check().is_ok());

  let opt_with_opt_seq = field("items", parse_quote!(Option<Vec<u8>>))
    .with_shape(FieldShape::Optional(OptionalShape::new()))
    .with_optional_collection(crate::OptionalCollection::Seq);
  assert!(model(vec![opt_with_opt_seq]).check().is_ok());

  let reset_shape = field("items", parse_quote!(Vec<u8>))
    .with_shape(FieldShape::Optional(OptionalShape::new()))
    .with_shape(FieldShape::Plain)
    .with_shape(FieldShape::Seq(SeqShape::new()));
  assert!(model(vec![reset_shape]).check().is_ok());

  let reset_opt_col = field("items", parse_quote!(Option<Vec<u8>>))
    .with_optional_collection(crate::OptionalCollection::Seq)
    .without_optional_collection()
    .with_optional_collection(crate::OptionalCollection::Map);
  assert!(model(vec![reset_opt_col]).check().is_ok());
}

#[test]
fn type_level_skips_must_fit_at_least_one_field_for_every_shape_word() {
  use crate::{OptionalCollection, OptionalMapRow, OptionalSeqRow, OptionalSetRow, OptionalShape};

  let plain_field = || field("x", parse_quote!(u8));
  let optional_field = || {
    field("opt", parse_quote!(Option<u8>)).with_shape(FieldShape::Optional(OptionalShape::new()))
  };
  let seq_field =
    || field("items", parse_quote!(Vec<u8>)).with_shape(FieldShape::Seq(SeqShape::new()));
  let map_field =
    || field("scores", parse_quote!(BTreeMap<u8, u8>)).with_shape(FieldShape::Map(MapShape::new()));
  let set_field =
    || field("tags", parse_quote!(BTreeSet<u8>)).with_shape(FieldShape::Set(SetShape::new()));
  let opt_seq_field = || {
    field("opt_items", parse_quote!(Option<Vec<u8>>))
      .with_optional_collection(OptionalCollection::Seq)
  };
  let opt_map_field = || {
    field("opt_scores", parse_quote!(Option<BTreeMap<u8, u8>>))
      .with_optional_collection(OptionalCollection::Map)
  };
  let opt_set_field = || {
    field("opt_tags", parse_quote!(Option<BTreeSet<u8>>))
      .with_optional_collection(OptionalCollection::Set)
  };

  type FieldFactory = fn() -> FieldModel;

  // Whole-shape type-level skips are refused on a struct with no field of that shape,
  // and accepted once one field carries it.
  let whole_cases: [(ShapeWord, Vec<Family>, FieldFactory); 7] = [
    (
      ShapeWord::Optional,
      vec![
        Family::OptionalRef,
        Family::OptionalRefMut,
        Family::MaybeSet,
        Family::MaybeWith,
        Family::OptionalTake,
        Family::OptionalReplace,
      ],
      optional_field,
    ),
    (
      ShapeWord::Seq,
      SeqKey::ALL
        .into_iter()
        .map(Family::Seq)
        .chain([Family::SeqTake, Family::SeqReplace])
        .collect(),
      seq_field,
    ),
    (
      ShapeWord::Map,
      MapRow::ALL
        .iter()
        .copied()
        .map(Family::Map)
        .chain([Family::MapTake, Family::MapReplace])
        .collect(),
      map_field,
    ),
    (
      ShapeWord::Set,
      SetRow::ALL
        .iter()
        .copied()
        .map(Family::Set)
        .chain([Family::SetTake, Family::SetReplace])
        .collect(),
      set_field,
    ),
    (
      ShapeWord::OptionalSeq,
      OptionalSeqRow::ALL
        .iter()
        .copied()
        .map(Family::OptionalSeq)
        .collect(),
      opt_seq_field,
    ),
    (
      ShapeWord::OptionalMap,
      OptionalMapRow::ALL
        .iter()
        .copied()
        .map(Family::OptionalMap)
        .collect(),
      opt_map_field,
    ),
    (
      ShapeWord::OptionalSet,
      OptionalSetRow::ALL
        .iter()
        .copied()
        .map(Family::OptionalSet)
        .collect(),
      opt_set_field,
    ),
  ];

  for (word, skips, matching) in whole_cases {
    let mut without = model(vec![plain_field()]);
    without.defaults_mut().skips_extend(skips.clone());
    let (site, rule) = refusal(without.check());
    assert_eq!(rule, Rule::SkipNeedsShape(word), "{word:?}");
    assert_eq!(
      site,
      Site::item().with_entry(EntrySite::new("skip", 0).with_option(skips[0].word())),
      "{word:?}"
    );

    let mut with = model(vec![plain_field(), matching()]);
    with.defaults_mut().skips_extend(skips);
    assert!(with.check().is_ok(), "{word:?}");
  }

  // Whole-shape skips on a struct that only has another collection shape are still refused.
  let mut map_on_seq = model(vec![seq_field()]);
  map_on_seq.defaults_mut().skips_extend(
    MapRow::ALL
      .iter()
      .copied()
      .map(Family::Map)
      .chain([Family::MapTake, Family::MapReplace]),
  );
  assert_eq!(
    rule_of(map_on_seq.check()),
    Rule::SkipNeedsShape(ShapeWord::Map)
  );

  let mut set_on_seq = model(vec![seq_field()]);
  set_on_seq.defaults_mut().skips_extend(
    SetRow::ALL
      .iter()
      .copied()
      .map(Family::Set)
      .chain([Family::SetTake, Family::SetReplace]),
  );
  assert_eq!(
    rule_of(set_on_seq.check()),
    Rule::SkipNeedsShape(ShapeWord::Set)
  );

  let mut opt_set_on_opt_seq = model(vec![opt_seq_field()]);
  opt_set_on_opt_seq
    .defaults_mut()
    .skips_extend(OptionalSetRow::ALL.iter().copied().map(Family::OptionalSet));
  assert_eq!(
    rule_of(opt_set_on_opt_seq.check()),
    Rule::SkipNeedsShape(ShapeWord::OptionalSet)
  );

  // Single-shape bare words and shape-qualified skips at type level are refused when no field
  // matches, and accepted once a matching field exists.
  let single_cases: [(Family, ShapeWord, &'static str, FieldFactory); 11] = [
    (Family::Seq(SeqKey::Push), ShapeWord::Seq, "push", seq_field),
    (Family::SeqTake, ShapeWord::Seq, "take", seq_field),
    (
      Family::Map(MapRow::ContainsKey),
      ShapeWord::Map,
      "contains_key",
      map_field,
    ),
    (Family::MapReplace, ShapeWord::Map, "replace", map_field),
    (
      Family::Set(SetRow::Insert),
      ShapeWord::Set,
      "insert",
      set_field,
    ),
    (Family::SetTake, ShapeWord::Set, "take", set_field),
    (
      Family::MaybeSet,
      ShapeWord::Optional,
      "maybe_set",
      optional_field,
    ),
    (
      Family::OptionalSeq(OptionalSeqRow::OrEmpty),
      ShapeWord::OptionalSeq,
      "or_empty",
      opt_seq_field,
    ),
    (
      Family::OptionalSeq(OptionalSeqRow::Map),
      ShapeWord::OptionalSeq,
      "map",
      opt_seq_field,
    ),
    (
      Family::OptionalMap(OptionalMapRow::Map),
      ShapeWord::OptionalMap,
      "map",
      opt_map_field,
    ),
    (
      Family::OptionalSet(OptionalSetRow::Map),
      ShapeWord::OptionalSet,
      "map",
      opt_set_field,
    ),
  ];

  for (family, word, opt, matching) in single_cases {
    let mut without = model(vec![plain_field()]);
    without.defaults_mut().push_skip(family);
    let (site, rule) = refusal(without.check());
    assert_eq!(rule, Rule::SkipNeedsShape(word), "{family:?}");
    assert_eq!(
      site,
      Site::item().with_entry(EntrySite::new("skip", 0).with_option(opt)),
      "{family:?}"
    );

    let mut with = model(vec![plain_field(), matching()]);
    with.defaults_mut().push_skip(family);
    assert!(with.check().is_ok(), "{family:?}");
  }

  // Empty named struct refuses shape-scoped type-level skips.
  let mut empty = model(Vec::new());
  empty.defaults_mut().push_skip(Family::Seq(SeqKey::Push));
  assert_eq!(rule_of(empty.check()), Rule::SkipNeedsShape(ShapeWord::Seq));

  // Shared bare word `contains` (`seq` or `set`): refused on a `map`-only struct, accepted once
  // a `seq` or `set` field exists.
  let contains = [Family::Seq(SeqKey::Contains), Family::Set(SetRow::Contains)];
  let mut map_only = model(vec![map_field()]);
  map_only.defaults_mut().skips_extend(contains);
  let (site, rule) = refusal(map_only.check());
  assert_eq!(rule, Rule::SkipNeedsShape(ShapeWord::Seq));
  assert_eq!(
    site,
    Site::item().with_entry(EntrySite::new("skip", 0).with_option("contains"))
  );

  let mut with_set = model(vec![map_field(), set_field()]);
  with_set.defaults_mut().skips_extend(contains);
  assert!(with_set.check().is_ok());

  // Shared bare word `insert` (`seq`, `map`, or `set`): refused on plain/`optional`, accepted on
  // a `map`-only struct.
  let insert = [
    Family::Seq(SeqKey::Insert),
    Family::Map(MapRow::Insert),
    Family::Set(SetRow::Insert),
  ];
  let mut opt_only = model(vec![optional_field()]);
  opt_only.defaults_mut().skips_extend(insert);
  assert_eq!(
    refusal(opt_only.check()),
    (
      Site::item().with_entry(EntrySite::new("skip", 0).with_option("insert")),
      Rule::SkipNeedsShape(ShapeWord::Seq),
    )
  );
  let mut map_accepts_insert = model(vec![map_field()]);
  map_accepts_insert.defaults_mut().skips_extend(insert);
  assert!(map_accepts_insert.check().is_ok());

  // Shared bare word `map_each` (`optional(seq)` or `optional(map)`, not `optional(set)`):
  // refused on an `optional(set)`-only struct, accepted once `optional(map)` exists.
  let map_each = [
    Family::OptionalSeq(OptionalSeqRow::MapEach),
    Family::OptionalMap(OptionalMapRow::MapEach),
  ];
  let mut opt_set_only = model(vec![opt_set_field()]);
  opt_set_only.defaults_mut().skips_extend(map_each);
  assert_eq!(
    refusal(opt_set_only.check()),
    (
      Site::item().with_entry(EntrySite::new("skip", 0).with_option("map_each")),
      Rule::SkipNeedsShape(ShapeWord::OptionalSeq),
    )
  );
  let mut opt_map_accepts = model(vec![opt_set_field(), opt_map_field()]);
  opt_map_accepts.defaults_mut().skips_extend(map_each);
  assert!(opt_map_accepts.check().is_ok());

  // Shared bare word `map_or` (`optional(seq/map/set)`): refused on bare `optional`, accepted on
  // `optional(set)`.
  let map_or = [
    Family::OptionalSeq(OptionalSeqRow::MapOr),
    Family::OptionalMap(OptionalMapRow::MapOr),
    Family::OptionalSet(OptionalSetRow::MapOr),
  ];
  let mut bare_opt = model(vec![optional_field()]);
  bare_opt.defaults_mut().skips_extend(map_or);
  assert_eq!(
    refusal(bare_opt.check()),
    (
      Site::item().with_entry(EntrySite::new("skip", 0).with_option("map_or")),
      Rule::SkipNeedsShape(ShapeWord::OptionalSeq),
    )
  );
  let mut opt_set_accepts_map_or = model(vec![opt_set_field()]);
  opt_set_accepts_map_or.defaults_mut().skips_extend(map_or);
  assert!(opt_set_accepts_map_or.check().is_ok());

  // Bare `skip(replace)` applies to plain fields too, while a lone shape-scoped `replace` skip
  // still needs that shape.
  let bare_replace = [
    Family::Replace,
    Family::OptionalSeq(OptionalSeqRow::Replace),
    Family::OptionalMap(OptionalMapRow::Replace),
    Family::OptionalSet(OptionalSetRow::Replace),
  ];
  let mut plain_replace = model(vec![plain_field()]);
  plain_replace.defaults_mut().skips_extend(bare_replace);
  assert!(plain_replace.check().is_ok());

  let mut opt_seq_replace = model(vec![plain_field()]);
  opt_seq_replace
    .defaults_mut()
    .push_skip(Family::OptionalSeq(OptionalSeqRow::Replace));
  assert_eq!(
    rule_of(opt_seq_replace.check()),
    Rule::SkipNeedsShape(ShapeWord::OptionalSeq)
  );
}
