//! Options-pattern emission (`default_<field>()`, `DEFAULT_<FIELD>`, serde/clap attributes) and
//! `debug` output (§12, §6, F13, F27).

use quote::quote;
use syn::{ExprPath, parse_quote};
use vitrina_codegen::{
  CommonOptions, CtorModel, DebugOut, DefaultConstSpec, DefaultFnSpec, DefaultModel, DefaultSource,
  Families, FieldDefault, OptionsSpec, Rule,
};

use super::common::{attr, constant, golden, ident, model, named, pretty, pub_vis};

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
fn emit_item_writes_serde_and_clap_attrs() {
  let options = OptionsSpec::new()
    .with_serde_attrs(vec![attr(quote!(#[serde(default = "S::default_size")]))])
    .with_clap_attrs(vec![attr(
      quote!(#[arg(long, default_value_t = S::DEFAULT_SIZE)]),
    )]);
  let size = named("size", "usize")
    .with_default(
      FieldDefault::new(DefaultSource::Value(parse_quote!(8)))
        .with_constant(DefaultConstSpec::new())
        .with_func(DefaultFnSpec::new()),
    )
    .with_options(options);

  let text = pretty(model(vec![size]).emit_item().unwrap());
  assert!(text.contains("#[serde(default = \"S::default_size\")]"));
  assert!(text.contains("#[arg(long, default_value_t = S::DEFAULT_SIZE)]"));
  assert!(text.contains("pub const DEFAULT_SIZE: usize = 8;"));
  assert!(text.contains("fn default_size() -> usize"));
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
  assert_eq!(written, pretty(tokens));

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
