//! The names of generated methods: the stem of a field, the default method of each role, and the
//! registry that refuses two methods with one name.

use proc_macro2::{Ident, Span};
use quote::ToTokens;
use syn::{Attribute, ext::IdentExt};

use crate::{ModelError, NameCollision, Rule, Site};

/// Rust's keywords, strict and reserved, and `gen`, which edition 2024 reserves. A generated method
/// is never named one: its name takes a trailing `_`, as `r#type` gives `type_`.
const KEYWORDS: &[&str] = &[
  "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate", "do",
  "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let",
  "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref", "return",
  "self", "Self", "static", "struct", "super", "trait", "true", "try", "type", "typeof", "unsafe",
  "unsized", "use", "virtual", "where", "while", "yield",
];

/// The text of `ident` without the `r#` of a raw identifier.
pub(crate) fn unraw(ident: &Ident) -> String {
  ident.unraw().to_string()
}

/// Returns the identifier `name`, with `_` appended if `name` is a keyword.
pub(crate) fn method_ident(name: &str, span: Span) -> Ident {
  if KEYWORDS.contains(&name) {
    Ident::new(&format!("{name}_"), span)
  } else {
    Ident::new(name, span)
  }
}

/// A view role of a field: the four methods through which a field is read or written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
  /// `x()`: the view.
  Get,
  /// `x_mut()`: the mutable view.
  Mut,
  /// `x_ref()`: the storage, read.
  Ref,
  /// `x_ref_mut()`: the storage, written.
  RefMut,
}

impl Role {
  /// Returns whether the role takes `&mut self`.
  pub(crate) const fn is_write(self) -> bool {
    matches!(self, Self::Mut | Self::RefMut)
  }

  /// Returns the name of the role's default method for a field whose stem is `stem`.
  pub(crate) fn default_name(self, stem: &str) -> String {
    match self {
      Self::Get => stem.to_owned(),
      Self::Mut => format!("{stem}_mut"),
      Self::Ref => format!("{stem}_ref"),
      Self::RefMut => format!("{stem}_ref_mut"),
    }
  }
}

/// Returns the name of the `into` method for a field whose stem is `stem`.
pub(crate) fn into_name(stem: &str) -> String {
  format!("into_{stem}")
}

/// One method name taken, and where it was taken.
struct Taken {
  name: String,
  site: Site,
  cfgs: String,
}

/// The names generated methods have taken, so that two methods with one name are refused here and
/// not as a duplicate-method error inside the expansion.
#[derive(Default)]
pub(crate) struct Registry {
  taken: Vec<Taken>,
}

impl Registry {
  /// Takes `name` for a method of the field at `site`, which `cfgs` gate.
  ///
  /// Two fields' methods can share a name only under cfgs that exclude each other, which the
  /// registry cannot see: it refuses a repeated name unless both sides are gated, and by
  /// different cfgs.
  ///
  /// # Errors
  ///
  /// [`Rule::NameCollision`], at `site`, naming the site that took `name` first.
  pub(crate) fn take(
    &mut self,
    name: &Ident,
    site: Site,
    cfgs: &[Attribute],
  ) -> Result<(), ModelError> {
    let name = unraw(name);
    let cfgs = cfgs
      .iter()
      .map(|attr| attr.to_token_stream().to_string())
      .collect::<Vec<_>>()
      .join(" ");
    if let Some(first) = self.taken.iter().find(|taken| {
      taken.name == name && (taken.cfgs.is_empty() || cfgs.is_empty() || taken.cfgs == cfgs)
    }) {
      return Err(ModelError::new(
        site,
        Rule::NameCollision(NameCollision::new(
          Ident::new(&name, Span::call_site()),
          first.site.clone(),
        )),
      ));
    }
    self.taken.push(Taken { name, site, cfgs });
    Ok(())
  }
}
