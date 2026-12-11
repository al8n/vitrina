//! Span table mapping `vitrina-codegen` error sites back to the exact attribute token.

use std::collections::HashMap;

use proc_macro2::Span;
use syn::Generics;
use vitrina_codegen::{ModelError, Rule, Site, Target};

/// The target part of an item in [`SpanMap`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum TargetKey {
  Item,
  Field(usize),
  Variant(usize),
}

/// Lookup key for a recorded attribute entry or option span.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct SpanKey {
  target: TargetKey,
  word: &'static str,
  index: usize,
  option: Option<&'static str>,
}

/// Maps `vitrina_codegen::Site` values back to the source token `Span` that produced them.
pub(crate) struct SpanMap {
  item_span: Span,
  field_spans: Vec<Span>,
  variant_spans: Vec<Span>,
  entries: HashMap<SpanKey, Span>,
  /// Recorded in insertion order so merged unnamed field entries can locate an option span
  /// recorded on a later unnamed entry of the same family.
  unnamed_entries: Vec<(TargetKey, &'static str, usize)>,
}

impl SpanMap {
  /// Creates a new span map rooted at `item_span`.
  pub(crate) fn new(item_span: Span) -> Self {
    Self {
      item_span,
      field_spans: Vec::new(),
      variant_spans: Vec::new(),
      entries: HashMap::new(),
      unnamed_entries: Vec::new(),
    }
  }

  /// Appends a field's fallback span (its identifier, or its type for tuple fields).
  pub(crate) fn push_field_span(&mut self, span: Span) {
    self.field_spans.push(span);
  }

  /// Appends a variant's fallback span (its identifier).
  pub(crate) fn push_variant_span(&mut self, span: Span) {
    self.variant_spans.push(span);
  }

  /// Records the span of an attribute entry (`word` at `index` on `target`).
  pub(crate) fn record_entry(
    &mut self,
    target: TargetKey,
    word: &'static str,
    index: usize,
    span: Span,
  ) {
    self.entries.insert(
      SpanKey {
        target,
        word,
        index,
        option: None,
      },
      span,
    );
  }

  /// Marks `(target, word, index)` as an unnamed entry of a family so option lookups on merged
  /// unnamed entries can find spans recorded on later unnamed entries.
  pub(crate) fn mark_unnamed(&mut self, target: TargetKey, word: &'static str, index: usize) {
    self.unnamed_entries.push((target, word, index));
  }

  /// Records the span of a specific `option` inside an attribute entry.
  pub(crate) fn record_option(
    &mut self,
    target: TargetKey,
    word: &'static str,
    index: usize,
    option: &'static str,
    span: Span,
  ) {
    self.entries.insert(
      SpanKey {
        target,
        word,
        index,
        option: Some(option),
      },
      span,
    );
  }

  /// Resolves the best token span for `target`, `word`, `index`, and optional `option`.
  pub(crate) fn lookup(
    &self,
    target: TargetKey,
    word: &'static str,
    index: usize,
    option: Option<&'static str>,
  ) -> Option<Span> {
    if let Some(opt) = option {
      if let Some(&span) = self.entries.get(&SpanKey {
        target,
        word,
        index,
        option: Some(opt),
      }) {
        return Some(span);
      }
      // If an unnamed entry folded options from a later unnamed entry, locate the option span on
      // any unnamed entry of the same family on this target.
      if self.unnamed_entries.contains(&(target, word, index)) {
        for &(t, w, idx) in &self.unnamed_entries {
          if t != target || w != word {
            continue;
          }
          if let Some(&span) = self.entries.get(&SpanKey {
            target,
            word,
            index: idx,
            option: Some(opt),
          }) {
            return Some(span);
          }
        }
      }
    }
    if let Some(&span) = self.entries.get(&SpanKey {
      target,
      word,
      index,
      option: None,
    }) {
      return Some(span);
    }
    if index != 0 {
      if let Some(&span) = self.entries.get(&SpanKey {
        target,
        word,
        index: 0,
        option,
      }) {
        return Some(span);
      }
      if let Some(&span) = self.entries.get(&SpanKey {
        target,
        word,
        index: 0,
        option: None,
      }) {
        return Some(span);
      }
    }
    None
  }

  /// Returns the fallback span for `target`.
  pub(crate) fn target_span(&self, target: TargetKey) -> Span {
    match target {
      TargetKey::Item => self.item_span,
      TargetKey::Field(i) => self.field_spans.get(i).copied().unwrap_or(self.item_span),
      TargetKey::Variant(i) => self.variant_spans.get(i).copied().unwrap_or(self.item_span),
    }
  }

  /// Resolves the best source span for a `Site`.
  pub(crate) fn span_for_site(&self, site: &Site) -> Span {
    let target = match site.target() {
      Target::Item => TargetKey::Item,
      Target::Field(field) => TargetKey::Field(field.index()),
      Target::Variant(variant) => TargetKey::Variant(variant.index()),
      _ => TargetKey::Item,
    };
    site
      .entry()
      .and_then(|entry| self.lookup(target, entry.word(), entry.index(), entry.option()))
      .unwrap_or_else(|| self.target_span(target))
  }

  /// Maps a `ModelError` from `vitrina-codegen` into a spanned `syn::Error`.
  pub(crate) fn map_error(&self, err: &ModelError, generics: &Generics) -> syn::Error {
    let span = match err.rule() {
      Rule::GeneratedParamTaken(param) => find_generic_param_span(generics, param.name())
        .unwrap_or_else(|| self.span_for_site(err.site())),
      Rule::StringCollision(_) | Rule::TrimmedStringWhitespace(_) => {
        if let Target::Variant(v) = err.site().target() {
          let target = TargetKey::Variant(v.index());
          if self.lookup(target, "alias", 0, None).is_none() {
            self
              .lookup(target, "str", 0, None)
              .unwrap_or_else(|| self.target_span(target))
          } else {
            self.target_span(target)
          }
        } else {
          self.span_for_site(err.site())
        }
      }
      _ => self.span_for_site(err.site()),
    };
    // For rules whose message references another site (such as `NameCollision`), include the
    // full `site: rule` display so both sites are always named in the diagnostic.
    let message = match err.rule() {
      Rule::NameCollision(_) => err.to_string(),
      _ => err.rule().to_string(),
    };
    syn::Error::new(span, message)
  }
}

fn find_generic_param_span(generics: &Generics, name: &str) -> Option<Span> {
  use syn::ext::IdentExt;
  if let Some(lt_name) = name.strip_prefix('\'') {
    generics
      .lifetimes()
      .find(|p| p.lifetime.ident.unraw() == lt_name)
      .map(|p| p.lifetime.span())
  } else {
    generics
      .type_params()
      .find(|p| p.ident.unraw() == name)
      .map(|p| p.ident.span())
      .or_else(|| {
        generics
          .const_params()
          .find(|p| p.ident.unraw() == name)
          .map(|p| p.ident.span())
      })
  }
}
