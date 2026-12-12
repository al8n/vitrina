//! Constructors and `Default`: each test builds a model, checks its golden, and says what the text
//! must show. `tests/compiled.rs` compiles the same files and calls what they define.

use quote::quote;
use syn::{ExprPath, Generics, parse_quote};
use vitrina_codegen::{
  CommonOptions, Conversion, CtorArg, CtorModel, CtorRole, DefaultFnSpec, DefaultMode,
  DefaultModel, DefaultSource, Families, FieldDefault, FieldIdent, FieldModel, FieldShape,
  FnConversion, GetterSpec, Init, IntoSpec, OptionShape, Rule, SetterSpec, Site, StructModel,
  StructShape, ViewImpl, ViewSpec, WithSpec,
};

use super::common::{attr, constant, golden, ident, model, named, pub_vis, ty};

fn path(text: &str) -> ExprPath {
  syn::parse_str(text).unwrap()
}

fn no_getters() -> Families {
  Families::new().with_skip_all(true)
}

#[test]
fn pool_example_from_spec() {
  // Spec §9 `Pool` example: exact three constructor signatures plus `Default`.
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
  // Specific `ctor = from_parts` replaces the general `init` role as a whole; an `option`-shaped
  // field parameter takes the whole `Option<T>` (§21.1).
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
fn an_edition_2021_name_keeps_its_parameter() {
  // In edition 2021 `gen` is a name, and `gen` and `gen_` are two parameters: no keyword is
  // rewritten for a parameter.
  let s = model(vec![named("gen", "u8"), named("gen_", "u8")])
    .with_defaults(no_getters())
    .with_ctor(CtorModel::new(ident("new")));
  let text = super::common::pretty(s.emit_item().unwrap());
  assert!(
    text.contains("pub fn new(gen: u8, gen_: u8) -> Self"),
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
  // 1. Generic struct with `new` taking a parameter: `default(fields)` builds field by field and
  //    adds `where T: ::core::default::Default` plus `default(bound = …)` (F17).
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
  // §10: `new` takes no parameter, so `Default` is `Self::new()`, one source of truth: `new`
  // initialises `size` to 16, and `Default` gives 16 too, the field's own default of 8
  // notwithstanding.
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
  // Review Focus 3 / F23: `#[cfg]` goes on the parameter, the constructor field initialiser, and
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
  // F18: `args` names are checked against field parameter names.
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
  // A deprecated unit struct with `new`, `Default`, and `ViewImpl::ByCopy` adds
  // `#[allow(deprecated)]` to its inherent impl, `Default` impl, and all 6 view trait impls.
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
  // Two `new`s under `cfg`s the user makes exclusive may share the name (§22.1), and `Default`
  // delegates under each one's `cfg`s: `Self::new()` names the active one.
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
  assert!(text.contains("fn __vitrina_ctor_0_1() -> T"));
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
  // `new` takes no parameter, so `Default` delegates to it and agrees with it (§10).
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
  // §10: `Default` is `Self::new()` whatever an initialiser holds, one that may leave `new()`, a
  // `?`, a `return` or a macro, included.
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
  // `try_new(label: &'a str, flag: u8) -> Result<Self, &str>` gives its error `'a`. The helper
  // takes `flag` alone, which has no lifetime to give, so it spells `'a`.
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
  assert!(
    text.contains("pub fn try_new(label: &'a str, flag: u8) -> ::core::result::Result<Self, &str>")
  );
}

#[test]
fn a_conversion_helper_names_a_lifetime_of_its_own() {
  // The error's lifetime is the extra argument's elided one, which the helper cannot name and its
  // value cannot borrow from: it declares one of its own, which each call fills.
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
  assert!(text.contains("fn __vitrina_ctor_0_0<'__vitrina>("));
  assert!(text.contains(") -> ::core::result::Result<bool, &'__vitrina str> {"));
}

#[test]
fn a_conversion_helper_follows_the_gated_parameters() {
  // A borrowed parameter that may be absent: with `label` always there, `'a` is the lifetime
  // wherever the constructor's signature has one.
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
  assert!(text.contains("::core::result::Result<bool,&'astr>"));
  assert!(!text.contains("::core::result::Result<bool,&str>"));
  assert!(!text.contains("#[cfg(all("));

  // Two borrowed parameters that exclude each other: the helper is written once for each, under
  // the configurations where that one is the only one, and as written where neither is.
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
    "#[cfg(all(feature=\"a\",not(not(feature=\"a\"))))]",
    "#[cfg(all(not(feature=\"a\"),not(feature=\"a\")))]",
    "->::core::result::Result<bool,&'astr>{",
    "->::core::result::Result<bool,&'bstr>{",
    "->::core::result::Result<bool,&str>{",
  ] {
    assert!(text.contains(part), "{part}");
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
  // `Ok(…)` is the coercion site of the field's type: a conversion that returns `&[u8; 4]` fills a
  // field of `&[u8]`, at run time and in a `const` constructor.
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
  assert!(text.contains("let __vitrina_value = magic(__vitrina_value)?;"));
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

  // Explicit `&'_ str` in a constructor error is also rewritten when spelling a named lifetime.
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
}

#[test]
fn a_conversion_helper_preserves_a_borrowed_impl_trait_witness() {
  // A parameter containing `impl Trait` (`&impl Debug`, `(&str, impl Copy)`, or a path hiding a
  // lifetime with an `impl Copy` argument) preserves its outer borrows in both 2-parameter and
  // multi-parameter witness paths via `__private::witness(&arg)`.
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
  assert!(text.contains("_: ::core::marker::PhantomData<*const Ctx<impl ::core::marker::Copy>>,"));
  assert!(text.contains("let __vitrina_witness_1 = ::vitrina::__private::witness(&_ctx);"));
  assert!(text.contains("n: Self::__vitrina_ctor_0_0(n, __vitrina_witness_1)?,"));
  assert!(text.contains("fn __vitrina_ctor_1_0<'__vitrina>("));
  assert!(text.contains("fn __vitrina_ctor_2_0<'__vitrina>("));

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
  // 2. A parameter typed with a macro (`input!()`) captures `witness(&arg)` so an expansion to
  //    `&impl Debug` remains inferable.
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
  assert!(text.contains("_: ::core::marker::PhantomData<*const input!()>,"));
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
  // 3. A function pointer containing a type macro (`fn(hook_arg!()) -> u8`) traverses `Type::FnPtr`
  //    in `holds_type_macro` and captures `witness(&arg)`.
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
  let hook_text = super::common::pretty(fn_ptr_macro.emit_item().unwrap());
  assert!(
    hook_text.contains("let __vitrina_witness_1 = ::vitrina::__private::witness(&_hook);"),
    "{hook_text}"
  );
}

#[test]
fn const_param_shadowed_by_borrowing_alias_in_projection() {
  // Under §22.3, a borrowing alias `type N<'a> = &'a str` shadowing `const N: usize` is written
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
  //    explicit elided lifetimes (`T::Arg<Pair<'_, '_>>`, §22.3) imposes no common output lifetime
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
  assert!(text.contains("#[deny(deprecated)]\n        fn __vitrina_ctor_0() -> Self {\n            Self::__vitrina_ctor_0_build(1 + 2)\n        }"));
}

#[test]
fn cfg_gated_dep_initializer_preserves_temporary_drop_order() {
  // Parenthesising `#[cfg]`-gated initializers in `__vitrina_ctor_<c>_build(...)` keeps temporary
  // borrows alive across the full call expression, matching a direct struct literal in both
  // editions 2021 and 2024.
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
  // Evaluating the converted value into `__vitrina_rhs` before `Option::Some` keeps user
  // conversions outside `allow(deprecated)` while preserving inner coercions (`&[u8; 4]` ->
  // `&[u8]`) across infallible and fallible `set` and `with`.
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
  assert!(text.contains("let __vitrina_rhs = to_arr(__vitrina_value);"));
  assert!(text.contains("self.buf = ::core::option::Option::Some(__vitrina_rhs);"));
}

#[test]
fn deprecated_recursive_struct_rewrites_self_and_alias() {
  // A deprecated generic recursive struct spells uniform self-references (`Node<T>`) as `Self`
  // and non-uniform or defaulted recursive references (`Node<u8>`, `Node`) through the private
  // localized alias `__VitrinaItem`.
  let by_ref = || GetterSpec::new().with_view(ViewSpec::ByRef);
  let val = named("val", "T").with_families(
    Families::new()
      .with_getters(vec![by_ref()])
      .with_setters(vec![SetterSpec::new()]),
  );
  let next = named("next", "Option<Box<Node<T>>>").with_families(
    Families::new()
      .with_getters(vec![by_ref()])
      .with_setters(vec![SetterSpec::new()]),
  );
  let fixed = named("fixed", "Option<Box<Node<u8>>>").with_families(
    Families::new()
      .with_getters(vec![by_ref()])
      .with_setters(vec![SetterSpec::new()]),
  );
  let defaulted = named("defaulted", "Option<Box<Node>>").with_families(
    Families::new()
      .with_getters(vec![by_ref()])
      .with_setters(vec![SetterSpec::new()]),
  );
  let node = StructModel::new(ident("Node"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(parse_quote!(<T = u32>))
    .with_item_attrs(vec![attr(quote!(#[deprecated = "old tree"]))])
    .with_view_impl(ViewImpl::None)
    .with_fields(vec![val, next, fixed, defaulted])
    .with_ctor(CtorModel::new(ident("new")));
  let text = golden("deprecated_recursive_struct_rewrites_self_and_alias", &node);
  assert!(text.contains("type __VitrinaItem<T = u32> = Node<T>;"));
  assert!(text.contains("-> &Option<Box<Self>>"));
  assert!(text.contains("-> &Option<Box<__VitrinaItem<u8>>>"));
  assert!(text.contains("-> &Option<Box<__VitrinaItem>>"));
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
fn deprecated_qualified_recursive_paths() {
  // Qualified self-references (`self::Node<T>`, `crate::...::Node`) use path-preserving localized
  // aliases (`__VitrinaPath<k>`) while leaving unrelated same-named types (`other::Node<u8, u16>`)
  // untouched, omitting unused aliases for skipped fields, and gating `#[cfg]`-only aliases.
  let by_ref = || GetterSpec::new().with_view(ViewSpec::ByRef);
  let val = named("val", "T").with_families(Families::new().with_getters(vec![by_ref()]));
  let tail = named("tail", "Option<Box<self::Node<T>>>").with_families(
    Families::new()
      .with_getters(vec![by_ref()])
      .with_setters(vec![SetterSpec::new()]),
  );
  let root = named(
    "root",
    "Option<Box<crate::goldens::deprecated_qualified_recursive_paths::Node>>",
  )
  .with_families(Families::new().with_getters(vec![by_ref()]));
  let other = named("other", "other::Node<u8, u16>")
    .with_families(Families::new().with_getters(vec![by_ref()]));
  let node = StructModel::new(ident("Node"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(parse_quote!(<T = u32>))
    .with_item_attrs(vec![attr(quote!(#[deprecated = "old tree"]))])
    .with_view_impl(ViewImpl::None)
    .with_fields(vec![val, tail, root, other])
    .with_ctor(CtorModel::new(ident("new")));
  let text = golden("deprecated_qualified_recursive_paths", &node);
  assert!(
    text.contains(
      "type __VitrinaPath0<__Vitrina0: ?::core::marker::Sized> = self::Node<__Vitrina0>;"
    )
  );
  assert!(
    text.contains(
      "type __VitrinaPath1 = crate::goldens::deprecated_qualified_recursive_paths::Node;"
    )
  );
  assert!(text.contains("pub fn other(&self) -> &other::Node<u8, u16>"));

  let skipped = named("skipped", "Option<Box<self::Node>>").with_families(no_getters());
  let gated = named("gated", "Option<Box<self::Node<u8>>>")
    .with_cfgs(vec![attr(quote!(#[cfg(any())]))])
    .with_families(Families::new().with_getters(vec![by_ref()]));
  let live = named("live", "u8").with_families(Families::new().with_getters(vec![by_ref()]));
  let dead_check = StructModel::new(ident("Node"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(parse_quote!(<T = u32>))
    .with_item_attrs(vec![attr(quote!(#[deprecated = "old"]))])
    .with_view_impl(ViewImpl::None)
    .with_fields(vec![skipped, gated, live]);
  let dead_text = super::common::pretty(dead_check.emit_item().unwrap());
  assert!(!dead_text.contains("__VitrinaPath0"));
  assert!(dead_text.contains(
    "#[cfg(any())]\n    #[allow(deprecated)]\n    type __VitrinaPath1 = self::Node<u8>;"
  ));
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
