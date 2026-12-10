//! What every golden test shares: building a model, printing it, and reading a golden file.

use std::{fs, path::PathBuf};

use proc_macro2::{Ident, Span, TokenStream};
use syn::{Attribute, Type, Visibility, parse_quote};
use vitrina_codegen::{
  CommonOptions, EnumModel, Families, FieldIdent, FieldModel, GetterSpec, StructModel, StructShape,
  ViewImpl,
};

pub fn ident(name: &str) -> Ident {
  Ident::new(name, Span::call_site())
}

pub fn ty(text: &str) -> Type {
  syn::parse_str(text).unwrap()
}

pub fn pub_vis() -> Visibility {
  parse_quote!(pub)
}

pub fn attr(tokens: TokenStream) -> Attribute {
  syn::parse_quote!(#tokens)
}

/// A named field.
pub fn named(name: &str, ty_text: &str) -> FieldModel {
  FieldModel::new(FieldIdent::Named(ident(name)), ty(ty_text))
}

/// A public struct `S` with no view impls, so that a golden shows the methods and nothing else.
pub fn model(fields: Vec<FieldModel>) -> StructModel {
  StructModel::new(ident("S"), StructShape::Named)
    .with_vis(pub_vis())
    .with_view_impl(ViewImpl::None)
    .with_fields(fields)
}

/// The common options of an entry that is `const`.
pub fn constant() -> CommonOptions {
  CommonOptions::new().with_constness(true)
}

/// A field with the given entries of its own.
pub fn with_families(field: FieldModel, edit: impl FnOnce(Families) -> Families) -> FieldModel {
  let families = edit(field.families().clone());
  field.with_families(families)
}

/// A getter entry with the given common options.
pub fn getter(common: CommonOptions) -> GetterSpec {
  GetterSpec::new().with_common(common)
}

/// Prints the tokens as a file.
pub fn pretty(tokens: TokenStream) -> String {
  let file: syn::File = syn::parse2(tokens).expect("the emitted tokens parse as a file");
  prettyplease::unparse(&file)
}

fn path(name: &str) -> PathBuf {
  PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("tests")
    .join("goldens")
    .join(format!("{name}.rs"))
}

/// Compares `text` with the golden file `name`, or rewrites it under `VITRINA_BLESS`.
#[track_caller]
pub fn check_file(name: &str, text: &str) {
  let path = path(name);
  if std::env::var_os("VITRINA_BLESS").is_some() {
    fs::write(&path, text).unwrap();
    return;
  }
  // A missing golden panics with its whole text between two marks, so that a run that cannot write
  // files, a CI job, still shows what to check in.
  let expected = fs::read_to_string(&path).unwrap_or_else(|error| {
    panic!(
      "the golden {} is missing ({error}); bless it\n<<<GOLDEN {name}\n{text}>>>GOLDEN {name}",
      path.display()
    )
  });
  assert_eq!(
    text, expected,
    "the emitted text differs from the golden {name}"
  );
}

/// The golden of a struct: `emit_item()` printed, which must be the item followed by exactly
/// `emit_impls()`. Returns the text.
#[track_caller]
pub fn golden(name: &str, model: &StructModel) -> String {
  let item = model.emit_item().unwrap();
  let impls = model.emit_impls().unwrap();
  assert!(
    item.to_string().ends_with(&impls.to_string()),
    "emit_item is the item followed by emit_impls"
  );
  let text = pretty(item);
  check_file(name, &text);
  text
}

/// The golden of an enum.
#[track_caller]
pub fn golden_enum(name: &str, model: &EnumModel) -> String {
  let item = model.emit_item().unwrap();
  let impls = model.emit_impls().unwrap();
  assert!(
    item.to_string().ends_with(&impls.to_string()),
    "emit_item is the item followed by emit_impls"
  );
  let text = pretty(item);
  check_file(name, &text);
  text
}
