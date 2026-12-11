//! Options-pattern emission (`default_<field>()`, `DEFAULT_<FIELD>` and the accessor that names
//! them) and `debug` output (§12, §23, §6, F13, F27).

use syn::{ExprPath, parse_quote};
use vitrina_codegen::{
  CommonOptions, CtorModel, DebugOut, DefaultConstSpec, DefaultFnSpec, DefaultModel, DefaultSource,
  Families, FieldDefault, FieldIdent, FieldModel, GetterSpec, Rule, StructModel, StructShape,
  ViewSpec,
};

use super::common::{constant, golden, ident, model, named, pub_vis, with_families};

fn path(text: &str) -> ExprPath {
  syn::parse_str(text).unwrap()
}

#[test]
fn default_fn_and_const_generated() {
  // F13: `DEFAULT_<FIELD>` takes the type's visibility, `default_<field>()` is private by default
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
    "#[allow(clippy::needless_maybe_sized)]\nimpl<T: Seed + ?Sized> S<T>\nwhere\n    T: ::core::marker::Sized,\n{\n    /// The default value of `tail`.\n    pub const DEFAULT_TAIL: T = T::SEED;\n}"
  ));
}
