//! The names of generated methods: the stem of a field, the default method of each role, and the
//! registry that refuses two methods with one name.

use proc_macro2::{Ident, Span, TokenStream};
use syn::ext::IdentExt;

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

/// Returns whether `name` is a Rust keyword (including `gen` in edition 2024).
pub(crate) fn is_keyword(name: &str) -> bool {
  KEYWORDS.contains(&name)
}

/// Returns the identifier `name`, with `_` appended if `name` is a keyword.
pub fn method_ident(name: &str, span: Span) -> Ident {
  if is_keyword(name) {
    Ident::new(&format!("{name}_"), span)
  } else {
    Ident::new(name, span)
  }
}

/// Normalizes an explicit identifier: raw identifiers (`r#type`, `r#gen`) are preserved as
/// written, while any non-raw edition 2024 keyword takes a trailing `_`, matching generated
/// default names.
pub fn explicit_method_ident(ident: &Ident) -> Ident {
  let text = ident.to_string();
  if is_keyword(&text) {
    Ident::new(&format!("{text}_"), ident.span())
  } else {
    ident.clone()
  }
}

/// Returns the canonical comparison key of an explicit identifier, matching Rust's identifier
/// equality on the emitted name: `gen` and `gen_` both become `gen_`, `r#gen` becomes `gen`,
/// and `new` and `r#new` both become `new`.
pub fn ident_key(ident: &Ident) -> Ident {
  explicit_method_ident(ident).unraw()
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

/// Returns the default name of a `set` method for a field whose stem is `stem`.
pub(crate) fn set_name(stem: &str) -> String {
  format!("set_{stem}")
}

/// Returns the default name of a `with` method for a field whose stem is `stem`.
pub(crate) fn with_name(stem: &str) -> String {
  format!("with_{stem}")
}

/// Returns the default name of a `clear` method for a field whose stem is `stem`.
pub(crate) fn clear_name(stem: &str) -> String {
  format!("clear_{stem}")
}

/// Returns the default name of an `update` method for a field whose stem is `stem`.
pub(crate) fn update_name(stem: &str) -> String {
  format!("update_{stem}")
}

/// Returns the default name of a `maybe_set` method for a field whose stem is `stem`.
pub(crate) fn maybe_set_name(stem: &str) -> String {
  format!("maybe_set_{stem}")
}

/// Returns the default name of a `maybe_with` method for a field whose stem is `stem`.
pub(crate) fn maybe_with_name(stem: &str) -> String {
  format!("maybe_with_{stem}")
}

/// Returns the default name of a `without` method for a field whose stem is `stem`.
pub(crate) fn without_name(stem: &str) -> String {
  format!("without_{stem}")
}

/// Returns the default name of a `take` method for a field whose stem is `stem`.
pub(crate) fn take_name(stem: &str) -> String {
  format!("take_{stem}")
}

/// Returns the default name of a `replace` method for a field whose stem is `stem`.
pub(crate) fn replace_name(stem: &str) -> String {
  format!("replace_{stem}")
}

/// Returns the default name of a `toggle` method for a field whose stem is `stem`.
pub(crate) fn toggle_name(stem: &str) -> String {
  format!("toggle_{stem}")
}

/// Returns the default name of a `set_if` method for a field whose stem is `stem`.
pub(crate) fn set_if_name(stem: &str) -> String {
  format!("set_{stem}_if")
}

/// Returns the default name of a `with_if` method for a field whose stem is `stem`.
pub(crate) fn with_if_name(stem: &str) -> String {
  format!("with_{stem}_if")
}

/// Returns the default name of a field's generated default function.
pub(crate) fn default_fn_name(stem: &str) -> String {
  format!("default_{stem}")
}

/// Returns the default name of a field's generated default constant.
pub(crate) fn default_const_name(stem: &str) -> String {
  format!("DEFAULT_{}", stem.to_ascii_uppercase())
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
    cfgs: &[TokenStream],
  ) -> Result<(), ModelError> {
    let raw_name = unraw(name);
    let mut cfg_parts: Vec<String> = cfgs.iter().map(ToString::to_string).collect();
    cfg_parts.sort();
    cfg_parts.dedup();
    let cfgs = cfg_parts.join(" ");
    if let Some(first) = self.taken.iter().find(|taken| {
      taken.name == raw_name && (taken.cfgs.is_empty() || cfgs.is_empty() || taken.cfgs == cfgs)
    }) {
      return Err(ModelError::new(
        site,
        Rule::NameCollision(NameCollision::new(name.clone(), first.site.clone())),
      ));
    }
    self.taken.push(Taken {
      name: raw_name,
      site,
      cfgs,
    });
    Ok(())
  }

  /// Reserves and returns a fresh hidden identifier starting with `base` that does not collide
  /// with any name already registered.
  pub(crate) fn fresh_hidden(&mut self, base: &str, site: Site, cfgs: &[TokenStream]) -> Ident {
    self.fresh_hidden_avoiding(base, &[], site, cfgs)
  }

  /// Reserves and returns a fresh hidden identifier starting with `base` that does not collide
  /// with any name already registered or any name in `avoid`.
  pub(crate) fn fresh_hidden_avoiding(
    &mut self,
    base: &str,
    avoid: &[String],
    site: Site,
    cfgs: &[TokenStream],
  ) -> Ident {
    let mut name = base.to_owned();
    while self.taken.iter().any(|taken| taken.name == name) || avoid.contains(&name) {
      name.push('_');
    }
    let ident = Ident::new(&name, Span::call_site());
    let cfgs = cfgs
      .iter()
      .map(ToString::to_string)
      .collect::<Vec<_>>()
      .join(" ");
    self.taken.push(Taken { name, site, cfgs });
    ident
  }
}
