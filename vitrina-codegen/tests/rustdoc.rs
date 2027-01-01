//! Verifies that emitted `impl` blocks carry `#[allow(rustdoc::all)]` so field and variant docs
//! containing broken links, bare URLs, or unclosed HTML are judged once at their source item and
//! pass `RUSTDOCFLAGS="-D warnings" cargo doc` for both `#[derive(View)]` and `vitrina-codegen`.

use std::{env, fs, path::PathBuf, process::Command};

use proc_macro2::{Ident, Span};
use syn::{Visibility, parse_quote};
use vitrina_codegen::{
  AsStrSpec, DefaultConstSpec, DefaultFnSpec, DefaultSource, EnumModel, Families, FieldDefault,
  FieldIdent, FieldModel, SetterSpec, StructModel, StructShape, TryUnwrapSpec, UnwrapSpec,
  VariantFamilies, VariantModel, VariantShape, ViewImpl, WithSpec,
};

fn ident(name: &str) -> Ident {
  Ident::new(name, Span::call_site())
}

fn pub_vis() -> Visibility {
  parse_quote!(pub)
}

fn doc_lines() -> Vec<String> {
  vec![
    String::from("Broken link [`MissingType`]."),
    String::new(),
    String::from("Bare URL https://example.org"),
    String::new(),
    String::from("Open HTML <unclosed>"),
  ]
}

fn emit_codegen_items() -> String {
  let field = FieldModel::new(FieldIdent::Named(ident("note")), parse_quote!(String))
    .with_docs(doc_lines())
    .with_default(
      FieldDefault::new(DefaultSource::Value(parse_quote!(String::new())))
        .with_func(DefaultFnSpec::new()),
    )
    .with_families(
      Families::new()
        .with_setter(SetterSpec::new())
        .with_with(WithSpec::new()),
    );
  let const_field = FieldModel::new(FieldIdent::Named(ident("code")), parse_quote!(u16))
    .with_docs(doc_lines())
    .with_default(
      FieldDefault::new(DefaultSource::Value(parse_quote!(7)))
        .with_constant(DefaultConstSpec::new()),
    );
  let codegen_struct = StructModel::new(ident("CodegenStruct"), StructShape::Named)
    .with_vis(pub_vis())
    .with_view_impl(ViewImpl::None)
    .with_item_attrs(vec![parse_quote!(#[allow(rustdoc::all)])])
    .with_fields(vec![field, const_field]);

  let codegen_enum = EnumModel::new(ident("CodegenEnum"))
    .with_vis(pub_vis())
    .with_view_impl(ViewImpl::None)
    .with_variants(vec![
      VariantModel::new(ident("Text"))
        .with_shape(VariantShape::Tuple(vec![parse_quote!(String)]))
        .with_docs(doc_lines())
        .with_attrs(vec![parse_quote!(#[allow(rustdoc::all)])])
        .with_families(
          VariantFamilies::new()
            .with_unwrap(UnwrapSpec::new())
            .with_try_unwrap(TryUnwrapSpec::new()),
        ),
      VariantModel::new(ident("Empty"))
        .with_docs(doc_lines())
        .with_attrs(vec![parse_quote!(#[allow(rustdoc::all)])]),
    ]);

  let codegen_unit_enum = EnumModel::new(ident("CodegenUnitEnum"))
    .with_vis(pub_vis())
    .with_view_impl(ViewImpl::None)
    .with_item_attrs(vec![parse_quote!(#[allow(rustdoc::all)])])
    .with_as_str(AsStrSpec::new())
    .with_display(true)
    .with_variants(vec![
      VariantModel::new(ident("First")).with_docs(doc_lines()),
    ]);

  let mut out = String::new();
  for tokens in [
    codegen_struct.emit_item().expect("emit CodegenStruct"),
    codegen_enum.emit_item().expect("emit CodegenEnum"),
    codegen_unit_enum.emit_item().expect("emit CodegenUnitEnum"),
  ] {
    let file: syn::File = syn::parse2(tokens).expect("parse emitted codegen item");
    out.push_str(&prettyplease::unparse(&file));
    out.push('\n');
  }
  out
}

#[test]
fn copied_field_and_variant_docs_pass_rustdoc_deny_warnings_for_derive_and_codegen() {
  let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
  let workspace_root = manifest_dir
    .parent()
    .expect("vitrina-codegen sits inside the workspace root");
  let vitrina_dir = workspace_root.join("vitrina");

  let base_target = env::var_os("CARGO_TARGET_DIR")
    .map(PathBuf::from)
    .unwrap_or_else(|| workspace_root.join("target"));
  let scratch_dir = base_target.join("tests/rustdoc-impl-allow-ws");
  let allowed_src = scratch_dir.join("allowed/src");
  let unallowed_src = scratch_dir.join("unallowed/src");
  let scratch_target = scratch_dir.join("target");
  fs::create_dir_all(&allowed_src).expect("create allowed rustdoc probe dir");
  fs::create_dir_all(&unallowed_src).expect("create unallowed rustdoc probe dir");

  let vitrina_path = vitrina_dir.to_string_lossy().replace('\\', "/");
  let workspace_toml = "[workspace]\nresolver = \"2\"\nmembers = [\"allowed\", \"unallowed\"]\n";
  let write_if_changed = |path: &PathBuf, content: &str| {
    if fs::read_to_string(path).ok().as_deref() != Some(content) {
      fs::write(path, content).expect("write rustdoc probe file");
    }
  };
  write_if_changed(&scratch_dir.join("Cargo.toml"), workspace_toml);

  let member_toml = |name: &str| {
    format!(
      "[package]\n\
       name = \"{name}\"\n\
       version = \"0.0.0\"\n\
       edition = \"2024\"\n\
       publish = false\n\n\
       [dependencies]\n\
       vitrina = {{ path = \"{vitrina_path}\", default-features = false, features = [\"std\", \"derive\"] }}\n"
    )
  };
  write_if_changed(
    &scratch_dir.join("allowed/Cargo.toml"),
    &member_toml("vitrina-rustdoc-allowed"),
  );
  write_if_changed(
    &scratch_dir.join("unallowed/Cargo.toml"),
    &member_toml("vitrina-rustdoc-unallowed"),
  );

  let workspace_lock = workspace_root.join("Cargo.lock");
  let scratch_lock = scratch_dir.join("Cargo.lock");
  if workspace_lock.exists() {
    let _ = fs::copy(&workspace_lock, &scratch_lock);
  }

  let generated = emit_codegen_items();
  let allowed_lib = format!(
    r#"//! Probe crate for `#[allow(rustdoc::all)]` on emitted `impl` blocks.

use vitrina::View;

#[allow(rustdoc::all)]
#[derive(View)]
#[view(view = none, new, setter, with, default(fields))]
pub struct DeriveStructAllowedOnItem {{
  /// Broken link [`MissingType`].
  ///
  /// Bare URL https://example.org
  ///
  /// Open HTML <unclosed>
  #[view(default(value = 7, fn, const))]
  pub code: u16,
}}

#[derive(View)]
#[view(view = none, new, setter, with)]
pub struct DeriveStructAllowedOnField {{
  #[allow(rustdoc::broken_intra_doc_links, rustdoc::bare_urls, rustdoc::invalid_html_tags)]
  /// Broken link [`MissingType`].
  ///
  /// Bare URL https://example.org
  ///
  /// Open HTML <unclosed>
  pub title: String,
}}

#[allow(rustdoc::all)]
#[derive(View)]
#[view(view = none, unwrap, try_unwrap)]
pub enum DeriveEnumAllowedOnItem {{
  /// Broken link [`MissingType`].
  ///
  /// Bare URL https://example.org
  ///
  /// Open HTML <unclosed>
  Text(String),
  /// Broken link [`MissingType`].
  ///
  /// Bare URL https://example.org
  ///
  /// Open HTML <unclosed>
  Empty,
}}

#[derive(View)]
#[view(view = none, unwrap, try_unwrap)]
pub enum DeriveEnumAllowedOnVariant {{
  #[allow(rustdoc::broken_intra_doc_links, rustdoc::bare_urls, rustdoc::invalid_html_tags)]
  /// Broken link [`MissingType`].
  ///
  /// Bare URL https://example.org
  ///
  /// Open HTML <unclosed>
  Text(String),
}}

{generated}
"#
  );

  let unallowed_lib = r#"//! Unallowed source items still report rustdoc lints at their source.

use vitrina::View;

#[derive(View)]
#[view(view = none)]
pub struct UnallowedStruct {
  /// Broken link [`MissingType`].
  ///
  /// Bare URL https://example.org
  ///
  /// Open HTML <unclosed>
  pub code: u16,
}

#[derive(View)]
#[view(view = none, unwrap)]
pub enum UnallowedEnum {
  /// Broken link [`MissingType`].
  ///
  /// Bare URL https://example.org
  ///
  /// Open HTML <unclosed>
  Text(String),
}
"#;

  write_if_changed(&allowed_src.join("lib.rs"), &allowed_lib);
  write_if_changed(&unallowed_src.join("lib.rs"), unallowed_lib);

  let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
  let run_doc = |package: &str| {
    let clean = Command::new(&cargo)
      .current_dir(&scratch_dir)
      .env("CARGO_TARGET_DIR", &scratch_target)
      .args(["clean", "--offline", "-p", package])
      .output()
      .expect("run cargo clean");
    assert!(
      clean.status.success(),
      "cargo clean -p {package} failed:\n{}",
      String::from_utf8_lossy(&clean.stderr),
    );
    Command::new(&cargo)
      .current_dir(&scratch_dir)
      .env("CARGO_TARGET_DIR", &scratch_target)
      .env_remove("RUSTFLAGS")
      .env_remove("CARGO_ENCODED_RUSTFLAGS")
      .env_remove("CARGO_ENCODED_RUSTDOCFLAGS")
      .env("RUSTDOCFLAGS", "-D warnings")
      .args([
        "doc",
        "--offline",
        "--no-deps",
        "--color=never",
        "-p",
        package,
      ])
      .output()
      .expect("run cargo doc")
  };

  let output = run_doc("vitrina-rustdoc-allowed");
  assert!(
    output.status.success(),
    "expected `RUSTDOCFLAGS=-D warnings cargo doc` to pass on allowed items:\nstdout:\n{}\nstderr:\n{}",
    String::from_utf8_lossy(&output.stdout),
    String::from_utf8_lossy(&output.stderr),
  );

  // Confirm the source field and variant themselves are still judged when the author does not
  // silence rustdoc lints on the item or field/variant.
  let output = run_doc("vitrina-rustdoc-unallowed");
  let stderr = String::from_utf8_lossy(&output.stderr);
  assert!(
    !output.status.success(),
    "expected unallowed source items to fail rustdoc -D warnings:\nstdout:\n{}\nstderr:\n{}",
    String::from_utf8_lossy(&output.stdout),
    stderr,
  );
  // Each of the three lints fires at the source field and source variant (2 occurrences each),
  // never a second time on the generated impl methods.
  assert_eq!(
    stderr.matches("unresolved link to `MissingType`").count(),
    2,
    "{stderr}"
  );
  assert_eq!(
    stderr.matches("this URL is not a hyperlink").count(),
    2,
    "{stderr}"
  );
  assert_eq!(
    stderr.matches("unclosed HTML tag `unclosed`").count(),
    2,
    "{stderr}"
  );
}
