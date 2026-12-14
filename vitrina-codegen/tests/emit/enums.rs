//! Enum helpers (`is_`, `unwrap`, `try_unwrap`) and string forms (`as_str`, `display`, `from_str`):
//! each test builds an `EnumModel`, checks its golden, and says what the text must show.
//! `tests/compiled.rs` compiles the same files and calls what they define.

use quote::{ToTokens, quote};
use syn::parse_quote;
use vitrina_codegen::{
  AsStrSpec, CommonOptions, EnumModel, FromStrMode, FromStrSpec, RenameRule, Rule, TryUnwrapSpec,
  UnwrapSpec, VariantFamilies, VariantModel, VariantShape, ViewImpl,
};

use super::common::{attr, constant, golden_enum, ident, pub_vis, ty};

fn enum_model(name: &str, variants: Vec<VariantModel>) -> EnumModel {
  EnumModel::new(ident(name))
    .with_vis(pub_vis())
    .with_view_impl(ViewImpl::None)
    .with_variants(variants)
}

#[test]
fn string_form_siblings_keep_only_relief_for_copied_bounds() {
  let common = CommonOptions::new()
    .with_bounds(vec![parse_quote!(u8: Legacy)])
    .with_attrs(vec![
      attr(quote!(#[cfg_attr(all(), warn(deprecated))])),
      attr(quote!(#[expect(unused_mut)])),
      attr(quote!(#[deny(unused_imports)])),
    ]);
  let model = enum_model("E", vec![VariantModel::new(ident("A"))])
    .with_as_str(AsStrSpec::new().with_common(common.clone()))
    .with_display(true)
    .with_parse(FromStrSpec::new().with_common(common.clone()));
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let text: String = super::common::pretty(tokens).split_whitespace().collect();
    let relief = "#[cfg_attr(all(),allow(deprecated))]#[allow(unused_mut)]";
    assert_eq!(text.matches(relief).count(), 4, "{text}");
    assert_eq!(
      text.matches("#[cfg_attr(all(),warn(deprecated))]").count(),
      2,
      "{text}"
    );
    assert_eq!(text.matches("#[deny(unused_imports)]").count(), 2, "{text}");
  }

  let no_bounds = common.with_bounds(Vec::new());
  let model = enum_model("E", vec![VariantModel::new(ident("A"))])
    .with_as_str(AsStrSpec::new().with_common(no_bounds.clone()))
    .with_display(true)
    .with_parse(FromStrSpec::new().with_common(no_bounds));
  let text: String = super::common::pretty(model.emit_impls().unwrap())
    .split_whitespace()
    .collect();
  assert!(!text.contains("#[allow(unused_mut)]"), "{text}");
}

#[test]
fn every_variant_shape_takes_the_predicates() {
  // Predicates match unit, two-field tuple and named variants.
  let model = enum_model(
    "Shape",
    vec![
      VariantModel::new(ident("Dot")),
      VariantModel::new(ident("Pair")).with_shape(VariantShape::Tuple(vec![ty("u8"), ty("u16")])),
      VariantModel::new(ident("Rect")).with_shape(VariantShape::Named(vec![
        (ident("w"), ty("u8")),
        (ident("h"), ty("u8")),
      ])),
    ],
  );
  let text = golden_enum("every_variant_shape_takes_the_predicates", &model);
  assert!(text.contains("::core::matches!(self, Self::Pair(..))"));
  assert!(text.contains("::core::matches!(self, Self::Rect { .. })"));
}

#[test]
fn unit_variant_only_is() {
  let model = enum_model(
    "State",
    vec![
      VariantModel::new(ident("Idle")),
      VariantModel::new(ident("HTTPReady")),
      VariantModel::new(ident("Done")).with_rename(ident("finished")),
    ],
  );
  let text = golden_enum("unit_variant_only_is", &model);
  for part in [
    "pub const fn is_idle(&self) -> ::core::primitive::bool",
    "pub const fn is_http_ready(&self) -> ::core::primitive::bool",
    "pub const fn is_finished(&self) -> ::core::primitive::bool",
  ] {
    assert!(text.contains(part), "{part}");
  }
  assert!(!text.contains("unwrap"));
}

#[test]
fn newtype_variant_all_six() {
  // Unit + newtype variants with `unwrap(const)` and `try_unwrap(const)` at enum level:
  // type-level unwrap reaches newtype variants only, owned is `const` when asked, `_ref` and
  // `_mut` are always `const`, and `__vitrina_variant_name` feeds the const panic messages.
  let defaults = VariantFamilies::new()
    .with_unwraps(vec![UnwrapSpec::new().with_common(constant())])
    .with_try_unwraps(vec![TryUnwrapSpec::new().with_common(constant())]);
  let model = enum_model(
    "Value",
    vec![
      VariantModel::new(ident("Empty")),
      VariantModel::new(ident("Int")).with_payload(ty("i64")),
      VariantModel::new(ident("Pair"))
        .with_payload(ty("(u32, u32)"))
        .with_cfgs(vec![attr(quote!(#[cfg(all())]))]),
    ],
  )
  .with_defaults(defaults);

  let text = golden_enum("newtype_variant_all_six", &model);
  for part in [
    "pub const fn is_empty(&self) -> ::core::primitive::bool",
    "pub const fn unwrap_int(self) -> i64",
    "pub const fn unwrap_int_ref(&self) -> &i64",
    "pub const fn unwrap_int_mut(&mut self) -> &mut i64",
    "pub const fn try_unwrap_int(self) -> ::core::result::Result<i64, Self>",
    "pub const fn try_unwrap_int_ref(",
    "::core::result::Result<&i64, &Self>",
    "pub const fn try_unwrap_int_mut(",
    "::core::result::Result<&mut i64, &mut Self>",
    "const fn __vitrina_variant_name(&self) -> &'static ::core::primitive::str",
    "Self::__vitrina_variant_name(self)",
    "\"unexpected variant `Empty`\"",
  ] {
    assert!(text.contains(part), "{part}");
  }
  assert!(!text.contains("unwrap_empty"));
}

#[test]
fn try_unwrap_ref_returns_result_without_panic_helper() {
  // When only `try_unwrap` is requested (no `unwrap`), `__vitrina_variant_name` is not emitted.
  let mut payload = VariantModel::new(ident("Text")).with_payload(ty("String"));
  payload.families_mut().push_try_unwrap(
    TryUnwrapSpec::new().with_common(CommonOptions::new().with_rename(ident("payload"))),
  );
  let model = enum_model("Msg", vec![VariantModel::new(ident("Ping")), payload]);

  let text = golden_enum("try_unwrap_ref_returns_result", &model);
  for part in [
    "pub fn payload(self) -> ::core::result::Result<String, Self>",
    "pub const fn payload_ref(",
    "::core::result::Result<&String, &Self>",
    "pub const fn payload_mut(",
    "::core::result::Result<&mut String, &mut Self>",
  ] {
    assert!(text.contains(part), "{part}");
  }
  assert!(!text.contains("__vitrina_variant_name"));
}

#[test]
fn enum_string_forms_strict() {
  // `as_str`, `display`, and `from_str(strict)` with `rename_all`, `str`, `alias`, and custom error.
  let member = VariantModel::new(ident("Member")).with_alias("user".to_owned());
  let user_post = VariantModel::new(ident("UserPost"));
  let admin = VariantModel::new(ident("Admin")).with_str("SUPER".to_owned());
  let model = enum_model("Role", vec![member, user_post, admin])
    .with_derives(vec![
      parse_quote!(Debug),
      parse_quote!(Clone),
      parse_quote!(Copy),
      parse_quote!(PartialEq),
      parse_quote!(Eq),
    ])
    .with_rename_all(RenameRule::ScreamingSnake)
    .with_as_str(AsStrSpec::new())
    .with_display(true)
    .with_parse(FromStrSpec::new());

  let text = golden_enum("enum_string_forms_strict", &model);
  for part in [
    "pub const fn as_str(&self) -> &'static ::core::primitive::str",
    "match *self {",
    "Self::Member => \"MEMBER\",",
    "Self::UserPost => \"USER_POST\",",
    "Self::Admin => \"SUPER\",",
    "pub const fn try_from_str<'__vitrina>(",
    "__vitrina_s: &'__vitrina ::core::primitive::str,",
    "-> ::core::result::Result<Self, ParseRoleError<'__vitrina>>",
    "::from_ref(__vitrina_s)",
    "pub struct ParseRoleError<'a>(::vitrina::__private::Cow<'a, ::core::primitive::str>);",
    "pub const fn input(&self) -> &::core::primitive::str",
    "pub fn into_owned(self) -> ParseRoleError<'static>",
    "impl ::core::fmt::Display for Role",
    "impl ::core::str::FromStr for Role",
    "::core::convert::TryFrom<&'__vitrina ::core::primitive::str>",
    "impl ::core::error::Error for ParseRoleError<'_>",
  ] {
    assert!(text.contains(part), "{part}");
  }
}

#[test]
fn enum_string_forms_ignore_case_trim_custom_error() {
  let member = VariantModel::new(ident("Member")).with_alias("usr".to_owned());
  let user_post = VariantModel::new(ident("UserPost"));
  let model = enum_model("Kind", vec![member, user_post])
    .with_derives(vec![
      parse_quote!(Debug),
      parse_quote!(PartialEq),
      parse_quote!(Eq),
    ])
    .with_as_str(AsStrSpec::new())
    .with_parse(
      FromStrSpec::new()
        .with_mode(FromStrMode::IgnoreCase)
        .with_trim(true)
        .with_error(ident("BadKind"))
        .with_try_from(false),
    );

  let text = golden_enum("enum_string_forms_ignore_case_trim_custom_error", &model);
  for part in [
    "pub struct BadKind<'a>(::vitrina::__private::Cow<'a, ::core::primitive::str>);",
    "<::core::primitive::str>::trim_ascii(__vitrina_s)",
    "::vitrina::__private::eq_ignore_ascii_case(__vitrina_bytes, b\"user_post\")",
    "::vitrina::__private::eq_ignore_ascii_case(__vitrina_bytes, b\"user-post\")",
    "::vitrina::__private::eq_ignore_ascii_case(__vitrina_bytes, b\"user post\")",
    "::vitrina::__private::eq_ignore_ascii_case(__vitrina_bytes, b\"userpost\")",
    "impl ::core::str::FromStr for Kind",
  ] {
    assert!(text.contains(part), "{part}");
  }
  assert!(
    !text.contains("TryFrom"),
    "`try_from = false` drops TryFrom"
  );
}

#[test]
fn enum_string_form_rules_are_refused() {
  // Non-unit variant refuses string forms; `display` without `as_str` is refused.
  let model = enum_model(
    "Bad",
    vec![VariantModel::new(ident("Wrap")).with_payload(ty("u8"))],
  )
  .with_as_str(AsStrSpec::new());
  assert_eq!(
    model.emit_impls().unwrap_err().rule(),
    &Rule::StringFormOnNonUnitVariant
  );

  let model = enum_model("NoAsStr", vec![VariantModel::new(ident("A"))]).with_display(true);
  assert_eq!(
    model.emit_impls().unwrap_err().rule(),
    &Rule::DisplayWithoutAsStr
  );
}

#[test]
fn item_level_cfg_gates_enum_impls() {
  // Item-level `#[cfg(...)]` on an enum propagates to its inherent impl, `Display`, error type
  // and its impls, `FromStr`, `TryFrom`, and all 6 view trait impls.
  let model = EnumModel::new(ident("GatedEnum"))
    .with_vis(pub_vis())
    .with_item_attrs(vec![attr(quote!(#[cfg(any())]))])
    .with_variants(vec![
      VariantModel::new(ident("Alpha")),
      VariantModel::new(ident("Beta")),
    ])
    .with_as_str(AsStrSpec::new())
    .with_display(true)
    .with_parse(FromStrSpec::new());
  let text = golden_enum("item_level_cfg_gates_enum_impls", &model);
  // Item (1) + inherent (1) + Display (1) + error struct + 7 error impls (8)
  // + FromStr (1) + TryFrom (1) + 6 view trait impls = 19 occurrences.
  assert_eq!(text.matches("#[cfg(any())]").count(), 19);
}

#[test]
fn enum_ignore_case_non_ascii_exact() {
  // Under `from_str(ignore_case)`, non-ASCII bytes compare verbatim while ASCII letters fold.
  let model = enum_model(
    "Accent",
    vec![
      VariantModel::new(ident("Upper")).with_str("É".to_owned()),
      VariantModel::new(ident("Lower")).with_str("é".to_owned()),
      VariantModel::new(ident("CafeUpper")).with_str("cafÉ".to_owned()),
      VariantModel::new(ident("CafeLower")).with_str("café".to_owned()),
    ],
  )
  .with_derives(vec![
    parse_quote!(Debug),
    parse_quote!(Clone),
    parse_quote!(Copy),
    parse_quote!(PartialEq),
    parse_quote!(Eq),
  ])
  .with_as_str(AsStrSpec::new())
  .with_parse(FromStrSpec::new().with_mode(FromStrMode::IgnoreCase));
  let text = golden_enum("enum_ignore_case_non_ascii_exact", &model);
  assert!(text.contains("eq_ignore_ascii_case(__vitrina_bytes, b\"\\xC3\\x89\")"));
  assert!(text.contains("eq_ignore_ascii_case(__vitrina_bytes, b\"\\xC3\\xA9\")"));
  assert!(text.contains("eq_ignore_ascii_case(__vitrina_bytes, b\"caf\\xC3\\x89\")"));
  assert!(text.contains("eq_ignore_ascii_case(__vitrina_bytes, b\"caf\\xC3\\xA9\")"));
}

#[test]
fn enum_all_variants_cfg_off() {
  // An enum whose every variant is disabled by `#[cfg(any())]` still produces exhaustive
  // `match *self` bodies in `as_str` and `__vitrina_variant_name`.
  let unit = enum_model(
    "EmptyAfterCfg",
    vec![
      VariantModel::new(ident("Alpha")).with_cfgs(vec![attr(quote!(#[cfg(any())]))]),
      VariantModel::new(ident("Beta")).with_cfgs(vec![attr(quote!(#[cfg(any())]))]),
    ],
  )
  .with_as_str(AsStrSpec::new())
  .with_display(true)
  .with_parse(FromStrSpec::new());
  let text = golden_enum("enum_all_variants_cfg_off", &unit);
  assert!(text.contains("match *self {"));
  assert!(!text.contains("match self {"));
}

#[test]
fn enum_ignore_case_digits_and_non_ascii_letters() {
  // Words split as heck splits them: digits keep the case before them (`HTTP2XXResponse` ->
  // `http2xx_response`), and so do letters with no case (`foo東京Bar` -> `foo東京_bar`).
  let model = enum_model(
    "StatusCode",
    vec![
      VariantModel::new(ident("HTTP2XXResponse")),
      VariantModel::new(ident("CafeOrder")).with_str("CaféOrder".to_owned()),
      VariantModel::new(ident("TokyoBar")).with_str("foo東京Bar".to_owned()),
    ],
  )
  .with_derives(vec![
    parse_quote!(Debug),
    parse_quote!(Clone),
    parse_quote!(Copy),
    parse_quote!(PartialEq),
    parse_quote!(Eq),
  ])
  .with_as_str(AsStrSpec::new())
  .with_parse(FromStrSpec::new().with_mode(FromStrMode::IgnoreCase));
  let text = golden_enum("enum_ignore_case_digits_and_non_ascii_letters", &model);
  assert!(text.contains("b\"http2xx_response\""));
  assert!(text.contains("b\"http2xx-response\""));
  assert!(text.contains("b\"http2xx response\""));
  assert!(text.contains("b\"http2xxresponse\""));
  assert!(text.contains("b\"caf\\xC3\\xA9_order\""));
  assert!(text.contains("b\"caf\\xC3\\xA9-order\""));
  assert!(text.contains("b\"caf\\xC3\\xA9 order\""));
  assert!(text.contains("b\"caf\\xC3\\xA9order\""));
  assert!(text.contains("b\"foo\\xE6\\x9D\\xB1\\xE4\\xBA\\xAC_bar\""));
  assert!(text.contains("b\"foo\\xE6\\x9D\\xB1\\xE4\\xBA\\xAC-bar\""));
  assert!(text.contains("b\"foo\\xE6\\x9D\\xB1\\xE4\\xBA\\xAC bar\""));
  assert!(text.contains("b\"foo\\xE6\\x9D\\xB1\\xE4\\xBA\\xACbar\""));
}

#[test]
fn deprecated_enum_allows_deny_deprecated() {
  // An enum marked `#[cfg_attr(all(), deprecated)]` adds `#[allow(deprecated)]` to every
  // generated impl (inherent, `Display`, `FromStr`, `TryFrom`, and all 6 view trait impls).
  let model = EnumModel::new(ident("LegacyMode"))
    .with_vis(pub_vis())
    .with_item_attrs(vec![attr(quote!(#[cfg_attr(all(), deprecated = "old")]))])
    .with_variants(vec![
      VariantModel::new(ident("Fast")),
      VariantModel::new(ident("Slow")),
    ])
    .with_as_str(AsStrSpec::new())
    .with_display(true)
    .with_parse(FromStrSpec::new());
  let text = golden_enum("deprecated_enum_allows_deny_deprecated", &model);
  // Private alias + 2 predicates + __vitrina_as_str + 2 parse arms + 6 view trait impls = 12.
  assert!(text.contains("type __VitrinaItem = LegacyMode;"));
  assert_eq!(
    text
      .matches("#[cfg_attr(all(), allow(deprecated))]")
      .count(),
    12
  );
  assert!(!text.contains("#[allow(deprecated)]"));
}

#[test]
fn enum_cfg_gated_string_helpers() {
  // Helper-level `#[cfg(any())]` on `as_str` propagates to `Display`, and on `from_str`
  // propagates to `Parse<Enum>Error`, `FromStr`, and `TryFrom`.
  let model = enum_model(
    "CfgText",
    vec![
      VariantModel::new(ident("On")),
      VariantModel::new(ident("Off")),
    ],
  )
  .with_as_str(
    AsStrSpec::new()
      .with_common(CommonOptions::new().with_attrs(vec![attr(quote!(#[cfg(any())]))])),
  )
  .with_display(true)
  .with_parse(
    FromStrSpec::new()
      .with_common(CommonOptions::new().with_attrs(vec![attr(quote!(#[cfg(any())]))])),
  );
  let text = golden_enum("enum_cfg_gated_string_helpers", &model);
  // __vitrina_as_str (1) + as_str (1) + Display (1) + try_from_str (1)
  // + error struct + 7 error impls (8) + FromStr (1) + TryFrom (1) = 14
  assert_eq!(text.matches("#[cfg(any())]").count(), 14);
}

#[test]
fn mutually_exclusive_cfg_variants_share_alias() {
  // Two mutually exclusive `#[cfg]` variants sharing an alias pass validation and emit a
  // cfg-gated `compile_error!` that only fires if both predicates hold simultaneously.
  let model = enum_model(
    "Platform",
    vec![
      VariantModel::new(ident("Unix"))
        .with_cfgs(vec![attr(quote!(#[cfg(all())]))])
        .with_alias("native".to_owned()),
      VariantModel::new(ident("Other"))
        .with_cfgs(vec![attr(quote!(#[cfg(not(all()))]))])
        .with_alias("native".to_owned()),
    ],
  )
  .with_parse(FromStrSpec::new());
  let text = super::common::pretty(model.emit_item().unwrap());
  assert!(text.contains("b\"native\" => ::core::result::Result::Ok(Self::Unix)"));
  assert!(text.contains("b\"native\" => ::core::result::Result::Ok(Self::Other)"));
  assert!(text.contains("::core::compile_error!"));
}

#[test]
fn enum_as_str_rename_matching_variant_routes_display_via_helper() {
  // When `as_str(rename = Label)` matches a unit variant `Label`, `Display` and `Label(&self)`
  // both call the reserved `__vitrina_as_str` helper instead of `Self::Label(self)` (E0618).
  let model = enum_model("Role", vec![VariantModel::new(ident("Label"))])
    .with_as_str(AsStrSpec::new().with_common(CommonOptions::new().with_rename(ident("Label"))))
    .with_display(true);
  let text = super::common::pretty(model.emit_item().unwrap());
  assert!(text.contains("const fn __vitrina_as_str(&self)"));
  assert!(text.contains("pub const fn Label(&self)"));
  assert!(text.contains("Self::__vitrina_as_str(self)"));
  assert!(!text.contains("Self::Label(self)"));
}

#[test]
fn enum_from_str_matching_variant_is_diagnosed() {
  // A unit variant sharing the public associated parser's name is refused at validation when
  // always active, and guarded by a cfg-gated `compile_error!` when variant-cfg-gated.
  let model = enum_model("Role", vec![VariantModel::new(ident("Label"))])
    .with_parse(FromStrSpec::new().with_common(CommonOptions::new().with_rename(ident("Label"))));
  let err = model.emit_impls().unwrap_err();
  assert!(matches!(err.rule(), Rule::NameCollision(c) if c.name() == "Label"));

  let default_name = enum_model("Bad", vec![VariantModel::new(ident("try_from_str"))])
    .with_parse(FromStrSpec::new());
  let err = default_name.emit_impls().unwrap_err();
  assert!(matches!(err.rule(), Rule::NameCollision(c) if c.name() == "try_from_str"));

  let disjoint = enum_model(
    "Disjoint",
    vec![
      VariantModel::new(ident("Active")),
      VariantModel::new(ident("Label")).with_cfgs(vec![attr(quote!(#[cfg(not(all()))]))]),
    ],
  )
  .with_parse(
    FromStrSpec::new().with_common(
      CommonOptions::new()
        .with_rename(ident("Label"))
        .with_attrs(vec![attr(quote!(#[cfg(all())]))]),
    ),
  );
  let text = super::common::pretty(disjoint.emit_item().unwrap());
  assert!(text.contains("pub const fn Label<'__vitrina>("));
  assert!(text.contains("::core::compile_error!"));
}

#[test]
fn enum_cfg_disjoint_payload_variant_allows_string_helpers() {
  // A `#[cfg(any())]` payload variant must not block `#[cfg(not(any()))]` string helpers;
  // conditional overlaps emit cfg-gated `compile_error!` guards.
  let model = enum_model(
    "Mode",
    vec![
      VariantModel::new(ident("Known")),
      VariantModel::new(ident("Custom"))
        .with_payload(ty("String"))
        .with_cfgs(vec![attr(quote!(#[cfg(any())]))]),
    ],
  )
  .with_as_str(
    AsStrSpec::new()
      .with_common(CommonOptions::new().with_attrs(vec![attr(quote!(#[cfg(not(any()))]))])),
  )
  .with_display(true)
  .with_parse(
    FromStrSpec::new()
      .with_common(CommonOptions::new().with_attrs(vec![attr(quote!(#[cfg(not(any()))]))])),
  );
  let text = super::common::pretty(model.emit_item().unwrap());
  assert!(text.contains("pub const fn as_str(&self)"));
  assert!(text.contains("pub const fn try_from_str<'__vitrina>("));
  assert!(text.contains("Self::Custom(..) => ::core::unreachable!(),"));
  assert_eq!(text.matches("::core::compile_error!").count(), 2);
}

#[test]
fn enum_from_str_error_matching_const_param_uses_type_path_constructor() {
  let model = enum_model("Mode", vec![VariantModel::new(ident("Known"))])
    .with_generics(parse_quote!(<const N: usize>))
    .with_defaults(VariantFamilies::new().with_skip_all(true))
    .with_parse(FromStrSpec::new().with_error(ident("N")));
  let text = super::common::pretty(model.emit_item().unwrap());
  assert!(text.contains("impl<'a> N<'a>"));
  assert!(text.contains("const fn __vitrina_new("));
  // The type path `<N<'__vitrina>>::__vitrina_new`, which a const parameter `N` cannot take.
  let tokens: String = model
    .emit_item()
    .unwrap()
    .to_string()
    .split_whitespace()
    .collect();
  assert!(tokens.contains("<N<'__vitrina>>::__vitrina_new("));
  assert!(!text.contains("::core::result::Result::Err(N("));
}

#[test]
fn enum_from_str_trim_rejects_untrimmed_variant_spellings() {
  let model = enum_model(
    "Door",
    vec![
      VariantModel::new(ident("Open")).with_str(String::from("open")),
      VariantModel::new(ident("Spaced")).with_str(String::from(" open ")),
    ],
  )
  .with_parse(
    FromStrSpec::new()
      .with_mode(FromStrMode::Strict)
      .with_trim(true),
  );
  assert_eq!(
    model.emit_item().unwrap_err().rule(),
    &Rule::TrimmedStringWhitespace(" open ".into())
  );
  assert_eq!(
    model.emit_impls().unwrap_err().rule(),
    &Rule::TrimmedStringWhitespace(" open ".into())
  );

  // When the untrimmed variant is cfg-gated, emit a cfg-gated compile_error! under the combined
  // parser and variant gates.
  let gated = enum_model(
    "Door",
    vec![
      VariantModel::new(ident("Open")).with_str(String::from("open")),
      VariantModel::new(ident("Spaced"))
        .with_str(String::from(" open "))
        .with_cfgs(vec![attr(quote!(#[cfg(any())]))]),
    ],
  )
  .with_parse(
    FromStrSpec::new()
      .with_mode(FromStrMode::Strict)
      .with_trim(true),
  );
  let text = super::common::pretty(gated.emit_item().unwrap());
  assert!(text.contains("#[cfg(any())]"));
  assert!(text.contains("::core::compile_error!"));
}

#[test]
fn a_gated_parser_checks_its_strings_under_its_gate() {
  // `from_str` carries a `cfg` of its own: a configuration without it must still compile, so the
  // strings it cannot read back are a `compile_error!` under its gate, not a refusal of the enum.
  let model = enum_model(
    "Mime",
    vec![VariantModel::new(ident("Text")).with_str(String::from("text/plain"))],
  )
  .with_as_str(AsStrSpec::new())
  .with_parse(
    FromStrSpec::new()
      .with_mode(FromStrMode::IgnoreCase)
      .with_common(CommonOptions::new().with_attrs(vec![attr(quote!(#[cfg(feature = "parse")]))])),
  );
  let text = super::common::pretty(model.emit_item().unwrap());
  assert!(text.contains("#[cfg(feature = \"parse\")]"));
  assert!(text.contains("cannot parse \\\"text/plain\\\" back"));

  // Under a gated `from_str(ignore_case, trim)`, a whitespace-only alias is rejected by a
  // `compile_error!` guard under the gate and never adds `b""` to `try_from_str`.
  let space_alias = enum_model(
    "Door",
    vec![
      VariantModel::new(ident("Open"))
        .with_str(String::from("open"))
        .with_alias(String::from(" ")),
    ],
  )
  .with_parse(
    FromStrSpec::new()
      .with_mode(FromStrMode::IgnoreCase)
      .with_trim(true)
      .with_common(CommonOptions::new().with_attrs(vec![attr(quote!(#[cfg(feature = "parse")]))])),
  );
  let space_text = super::common::pretty(space_alias.emit_item().unwrap());
  assert!(space_text.contains("cannot parse \\\" \\\" back"));
  assert!(!space_text.contains("b\"\""));
}

#[test]
fn cfg_variant_enum_compiles_under_forbid_unreachable_patterns() {
  // Neither a 2-variant enum whose sibling is `#[cfg(any())]`-disabled nor a 3-variant enum with
  // two active variants and one `#[cfg(any())]` variant emits `#[allow(unreachable_patterns)]`,
  // and fallback wildcard arms + `__vitrina_variant_name` are gated on sibling cfg conditions when
  // all sibling variants are cfg-gated.
  let defaults = VariantFamilies::new()
    .with_unwraps(vec![UnwrapSpec::new().with_common(constant())])
    .with_try_unwraps(vec![TryUnwrapSpec::new().with_common(constant())]);
  let two_cfg = enum_model(
    "TwoCfg",
    vec![
      VariantModel::new(ident("A")).with_payload(ty("i64")),
      VariantModel::new(ident("B"))
        .with_payload(ty("i64"))
        .with_cfgs(vec![attr(quote!(#[cfg(any())]))]),
    ],
  )
  .with_defaults(defaults);
  let text = golden_enum(
    "cfg_variant_enum_compiles_under_forbid_unreachable_patterns",
    &two_cfg,
  );
  assert!(!text.contains("unreachable_patterns"));
  assert!(text.contains("#[cfg(any())]\n    const fn __vitrina_variant_name("));

  let three_cfg = enum_model(
    "E",
    vec![
      VariantModel::new(ident("A")),
      VariantModel::new(ident("B")),
      VariantModel::new(ident("C")).with_cfgs(vec![attr(quote!(#[cfg(any())]))]),
    ],
  );
  let three_text = super::common::pretty(three_cfg.emit_item().unwrap());
  assert!(!three_text.contains("unreachable_patterns"));
  assert!(three_text.contains("::core::matches!(self, Self::A)"));
  assert!(three_text.contains("::core::matches!(self, Self::B)"));
}

#[test]
fn disabled_deprecated_enum_variant_compiles_under_forbid_deprecated() {
  // A `#[cfg(any())]`-disabled variant carrying `#[deprecated]` conjoins its existence and
  // deprecation conditions (`#[cfg_attr(any(), allow(deprecated))]`), emitting zero unconditional
  // `#[allow(deprecated)]` across predicates, `as_str`, `Display`, and `try_from_str`.
  let model = enum_model(
    "ActiveMode",
    vec![
      VariantModel::new(ident("Live")),
      VariantModel::new(ident("Legacy"))
        .with_cfgs(vec![attr(quote!(#[cfg(any())]))])
        .with_attrs(vec![attr(quote!(#[deprecated = "legacy"]))]),
    ],
  )
  .with_as_str(AsStrSpec::new())
  .with_display(true)
  .with_parse(FromStrSpec::new());
  let text = golden_enum(
    "disabled_deprecated_enum_variant_compiles_under_forbid_deprecated",
    &model,
  );
  assert!(!text.contains("#[allow(deprecated)]"));
  assert_eq!(
    text
      .matches("#[cfg_attr(any(), allow(deprecated))]")
      .count(),
    3
  );
}

#[test]
fn deprecated_recursive_enum_preserves_payload_signatures() {
  // Recursive payloads keep their original type name and impls target the reserved alias.
  let allow = || CommonOptions::new().with_attrs(vec![attr(quote!(#[allow(deprecated)]))]);
  let model = enum_model(
    "List",
    vec![
      VariantModel::new(ident("End")),
      VariantModel::new(ident("Tail"))
        .with_payload(ty("Vec<List>"))
        .with_families(
          VariantFamilies::new()
            .with_unwraps(vec![UnwrapSpec::new().with_common(allow())])
            .with_try_unwraps(vec![TryUnwrapSpec::new().with_common(allow())]),
        ),
    ],
  )
  .with_item_attrs(vec![attr(quote!(#[deprecated = "old list"]))]);
  let text = golden_enum(
    "deprecated_recursive_enum_rewrites_payload_signatures",
    &model,
  );
  assert!(text.contains("type __VitrinaItem = List;"));
  assert!(!text.contains("type List = __VitrinaItem;"));
  assert!(text.contains("impl __VitrinaItem"));
  assert!(text.contains("pub fn unwrap_tail(self) -> Vec<List>"));
  assert!(text.contains("pub fn try_unwrap_tail(self) -> ::core::result::Result<Vec<List>, Self>"));
}

#[test]
fn deprecated_enum_keeps_variant_imports_and_nominal_bounds() {
  let imported: syn::WherePredicate = parse_quote!(Self: Enabled<{
    #[allow(deprecated)]
    use Mode::Write;
    #[allow(deprecated)]
    { Write as u8 }
  }>);
  let nominal: syn::WherePredicate = parse_quote!(Self: Enabled<{
    #[allow(deprecated)]
    { Mode::N }
  }>);
  let model = enum_model(
    "Mode",
    vec![
      VariantModel::new(ident("Read")),
      VariantModel::new(ident("Write")),
    ],
  )
  .with_item_attrs(vec![attr(quote!(#[deprecated]))])
  .with_defaults(VariantFamilies::new().with_skip_all(true))
  .with_as_str(
    AsStrSpec::new().with_common(CommonOptions::new().with_bounds(vec![imported.clone()])),
  )
  .with_parse(
    FromStrSpec::new().with_common(CommonOptions::new().with_bounds(vec![nominal.clone()])),
  );
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let text: String = tokens.to_string().split_whitespace().collect();
    let imported: String = imported
      .to_token_stream()
      .to_string()
      .split_whitespace()
      .collect();
    let nominal: String = nominal
      .to_token_stream()
      .to_string()
      .split_whitespace()
      .collect();
    assert!(text.contains("type__VitrinaItem=Mode;"), "{text}");
    assert!(!text.contains("typeMode=__VitrinaItem;"), "{text}");
    assert!(text.contains(&imported), "{text}");
    assert!(text.contains(&nominal), "{text}");
  }
}

#[test]
fn deprecated_enum_preserves_nominal_object_lifetime_defaults() {
  let mut generics: syn::Generics = parse_quote!(<'a, T>);
  generics.where_clause = Some(parse_quote!(where T: ?Sized + 'a));
  let model = enum_model(
    "Node",
    vec![VariantModel::new(ident("Value")).with_payload(ty("&'a T"))],
  )
  .with_generics(generics)
  .with_item_attrs(vec![attr(quote!(#[deprecated]))]);
  let text = super::common::pretty(model.emit_impls().unwrap());
  assert!(text.contains("type __VitrinaItem<'a, T> = Node<'a, T>;"));
  assert!(!text.contains("type Node<'a, T> = __VitrinaItem<'a, T>;"));
  assert!(text.contains("__VitrinaItem<'a, T>"));
}

#[test]
fn payload_deprecation_guards_only_generated_projections() {
  for (attrs, expected) in [
    (vec![parse_quote!(#[deprecated])], "#[allow(deprecated)]"),
    (
      vec![parse_quote!(#[cfg_attr(all(), deprecated)])],
      "#[cfg_attr(all(), allow(deprecated))]",
    ),
    (
      vec![parse_quote!(#[cfg_attr(any(), deprecated)])],
      "#[cfg_attr(any(), allow(deprecated))]",
    ),
  ] {
    let mut variant = VariantModel::new(ident("Code"))
      .with_payload(ty("u16"))
      .with_families(
        VariantFamilies::new()
          .with_unwraps(vec![UnwrapSpec::new()])
          .with_try_unwraps(vec![TryUnwrapSpec::new()]),
      );
    variant.set_payload_deprecation_from_attrs(&attrs);
    let model = enum_model("Status", vec![variant, VariantModel::new(ident("Pending"))]);
    for tokens in [model.emit_impls().unwrap(), model.emit_item().unwrap()] {
      let text = super::common::pretty(tokens);
      assert_eq!(text.matches(expected).count(), 6, "{text}");
      assert!(text.contains("pub const fn is_code(&self)"), "{text}");
      assert!(!text.contains("#[deprecated]"), "{text}");
    }
  }

  let mut variant = VariantModel::new(ident("Code"))
    .with_payload(ty("u16"))
    .with_attrs(vec![parse_quote!(#[deprecated])])
    .with_families(VariantFamilies::new().with_unwraps(vec![UnwrapSpec::new()]));
  variant.set_payload_deprecation_from_attrs(&[parse_quote!(#[deprecated])]);
  let model = enum_model("Status", vec![variant, VariantModel::new(ident("Pending"))]);
  let text = super::common::pretty(model.emit_impls().unwrap());
  let compact: String = text.chars().filter(|ch| !ch.is_whitespace()).collect();
  assert!(
    compact.contains("#[allow(deprecated)]{#[allow(deprecated)]{match"),
    "{text}"
  );
}
