//! What every golden test shares: building a model, printing it, and reading a golden file.

use std::{fmt, fs, ops::Deref, path::PathBuf};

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
///
/// A missing or different golden prints the emitted text between two marks, so that a run that
/// cannot write files, a CI job, still shows what to check in.
#[track_caller]
fn check_file(name: &str, text: &str) {
  let path = path(name);
  if std::env::var_os("VITRINA_BLESS").is_some() {
    fs::write(&path, text).unwrap();
    return;
  }
  let expected = fs::read_to_string(&path).ok();
  if expected.as_deref() != Some(text) {
    eprintln!("<<<GOLDEN {name}\n{text}>>>GOLDEN {name}");
  }
  match expected {
    Some(expected) => assert_eq!(
      text, expected,
      "the emitted text differs from the golden {name}"
    ),
    None => panic!("the golden {} is missing; bless it", path.display()),
  }
}

/// The emitted text of a golden: it reads as a `str`, and is compared with the golden file when it
/// goes out of scope, after the test's own assertions about it have run.
pub struct Golden {
  name: &'static str,
  text: String,
}

impl Deref for Golden {
  type Target = str;

  fn deref(&self) -> &str {
    &self.text
  }
}

impl fmt::Display for Golden {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(&self.text)
  }
}

impl Drop for Golden {
  fn drop(&mut self) {
    if std::thread::panicking() {
      // A failed assertion already says what is wrong; the text is still printed for blessing.
      eprintln!(
        "<<<GOLDEN {}\n{}>>>GOLDEN {}",
        self.name, self.text, self.name
      );
    } else {
      check_file(self.name, &self.text);
    }
  }
}

/// The golden of a struct: `emit_item()` printed, which must be the item followed by exactly
/// `emit_impls()`.
#[track_caller]
pub fn golden(name: &'static str, model: &StructModel) -> Golden {
  let item = model.emit_item().unwrap();
  let impls = model.emit_impls().unwrap();
  assert!(
    item.to_string().ends_with(&impls.to_string()),
    "emit_item is the item followed by emit_impls"
  );
  Golden {
    name,
    text: pretty(item),
  }
}

/// The golden of an enum.
#[track_caller]
pub fn golden_enum(name: &'static str, model: &EnumModel) -> Golden {
  let item = model.emit_item().unwrap();
  let impls = model.emit_impls().unwrap();
  assert!(
    item.to_string().ends_with(&impls.to_string()),
    "emit_item is the item followed by emit_impls"
  );
  Golden {
    name,
    text: pretty(item),
  }
}
