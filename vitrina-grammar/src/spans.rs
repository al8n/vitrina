//! Span table mapping `vitrina-codegen` error sites back to the exact attribute token.

use std::collections::HashMap;

use proc_macro2::{Ident, Span};
use syn::ext::IdentExt;
use vitrina_codegen::{
  __private::ident_key, Conversion, EnumModel, Family, FieldShape, FromStrMode, ModelError,
  OptionalMapRow, OptionalSeqRow, OptionalSetRow, Rule, SeqKey, ShapeWord, Site, StructModel,
  Target, ViewSpec,
};

use crate::value;

/// The `target_feature` that keeps generated code from calling an item (E0133): on a field's
/// default function or constant, or on the constructor named `name` that `Default` delegates to,
/// nested in a `cfg_attr` or not.
fn struct_target_feature_span(site: &Site, model: &StructModel, name: &Ident) -> Option<Span> {
  match site.target() {
    Target::Field(f) => {
      let default = model.fields().get(f.index())?.default()?;
      let attrs = match site.entry()?.option()? {
        "fn" => default.func()?.common().attrs(),
        "const" => default.constant()?.common().attrs(),
        _ => return None,
      };
      value::first_target_feature_span(attrs)
    }
    Target::Item => {
      let ctor_key = ident_key(name);
      model
        .ctors()
        .iter()
        .filter(|ctor| {
          ident_key(ctor.name()) == ctor_key
            && !ctor.is_fallible()
            && !crate::conflict::ctor_takes_params(model, ctor)
        })
        .find_map(|ctor| value::first_target_feature_span(ctor.common().attrs()))
    }
    _ => None,
  }
}

/// Returns the span-map key for a `seq` row, distinguishing `SeqKey::With` (`"seq::with"`) from
/// the ordinary `with` family (`"with"`).
pub(crate) fn seq_span_word(key: SeqKey) -> &'static str {
  match key {
    SeqKey::With => "seq::with",
    _ => key.key(),
  }
}

/// Returns the span-map key for the row `key` of a collection or optional-collection table. The
/// rows spelled like a family (`get`, `with`) or shared across optional-collection tables take
/// their table's word as a prefix, as `seq::with` does.
pub(crate) fn table_span_word(word: ShapeWord, key: &'static str) -> &'static str {
  match (word, key) {
    (ShapeWord::Map, "get") => "map::get",
    (ShapeWord::Map, "with") => "map::with",
    (ShapeWord::Set, "with") => "set::with",
    (ShapeWord::OptionalSeq, "map") => "optional_seq::map",
    (ShapeWord::OptionalSeq, "map_or") => "optional_seq::map_or",
    (ShapeWord::OptionalSeq, "map_or_else") => "optional_seq::map_or_else",
    (ShapeWord::OptionalSeq, "is_some_and") => "optional_seq::is_some_and",
    (ShapeWord::OptionalSeq, "is_none_or") => "optional_seq::is_none_or",
    (ShapeWord::OptionalSeq, "map_mut") => "optional_seq::map_mut",
    (ShapeWord::OptionalSeq, "map_each") => "optional_seq::map_each",
    (ShapeWord::OptionalSeq, "map_into") => "optional_seq::map_into",
    (ShapeWord::OptionalSeq, "or_empty") => "optional_seq::or_empty",
    (ShapeWord::OptionalSeq, "as_deref") => "optional_seq::as_deref",
    (ShapeWord::OptionalSeq, "as_deref_mut") => "optional_seq::as_deref_mut",
    (ShapeWord::OptionalSeq, "or_insert_default") => "optional_seq::or_insert_default",
    (ShapeWord::OptionalSeq, "or_insert_with") => "optional_seq::or_insert_with",
    (ShapeWord::OptionalSeq, "is_none_or_empty") => "optional_seq::is_none_or_empty",
    (ShapeWord::OptionalSeq, "replace") => "optional_seq::replace",
    (ShapeWord::OptionalSeq, "set_none") => "optional_seq::set_none",
    (ShapeWord::OptionalMap, "map") => "optional_map::map",
    (ShapeWord::OptionalMap, "map_or") => "optional_map::map_or",
    (ShapeWord::OptionalMap, "map_or_else") => "optional_map::map_or_else",
    (ShapeWord::OptionalMap, "is_some_and") => "optional_map::is_some_and",
    (ShapeWord::OptionalMap, "is_none_or") => "optional_map::is_none_or",
    (ShapeWord::OptionalMap, "map_mut") => "optional_map::map_mut",
    (ShapeWord::OptionalMap, "map_each") => "optional_map::map_each",
    (ShapeWord::OptionalMap, "map_into") => "optional_map::map_into",
    (ShapeWord::OptionalMap, "as_deref") => "optional_map::as_deref",
    (ShapeWord::OptionalMap, "as_deref_mut") => "optional_map::as_deref_mut",
    (ShapeWord::OptionalMap, "or_insert_default") => "optional_map::or_insert_default",
    (ShapeWord::OptionalMap, "or_insert_with") => "optional_map::or_insert_with",
    (ShapeWord::OptionalMap, "is_none_or_empty") => "optional_map::is_none_or_empty",
    (ShapeWord::OptionalMap, "replace") => "optional_map::replace",
    (ShapeWord::OptionalMap, "set_none") => "optional_map::set_none",
    (ShapeWord::OptionalSet, "map") => "optional_set::map",
    (ShapeWord::OptionalSet, "map_or") => "optional_set::map_or",
    (ShapeWord::OptionalSet, "map_or_else") => "optional_set::map_or_else",
    (ShapeWord::OptionalSet, "is_some_and") => "optional_set::is_some_and",
    (ShapeWord::OptionalSet, "is_none_or") => "optional_set::is_none_or",
    (ShapeWord::OptionalSet, "map_mut") => "optional_set::map_mut",
    (ShapeWord::OptionalSet, "map_into") => "optional_set::map_into",
    (ShapeWord::OptionalSet, "as_deref") => "optional_set::as_deref",
    (ShapeWord::OptionalSet, "as_deref_mut") => "optional_set::as_deref_mut",
    (ShapeWord::OptionalSet, "or_insert_default") => "optional_set::or_insert_default",
    (ShapeWord::OptionalSet, "or_insert_with") => "optional_set::or_insert_with",
    (ShapeWord::OptionalSet, "is_none_or_empty") => "optional_set::is_none_or_empty",
    (ShapeWord::OptionalSet, "replace") => "optional_set::replace",
    (ShapeWord::OptionalSet, "set_none") => "optional_set::set_none",
    _ => key,
  }
}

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
  field_cfg_spans: HashMap<usize, Span>,
  variant_spans: Vec<Span>,
  variant_str_spans: HashMap<usize, (String, Span)>,
  variant_alias_spans: HashMap<usize, Vec<(String, Span)>>,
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
      field_cfg_spans: HashMap::new(),
      variant_spans: Vec::new(),
      variant_str_spans: HashMap::new(),
      variant_alias_spans: HashMap::new(),
      entries: HashMap::new(),
      unnamed_entries: Vec::new(),
    }
  }

  /// Appends a field's fallback span (its identifier, or its type for tuple fields).
  pub(crate) fn push_field_span(&mut self, span: Span) {
    self.field_spans.push(span);
  }

  /// Records the span of the first existence `#[cfg]` / `#[cfg_attr(..., cfg(...))]` attribute on
  /// field `field_index` (for mapping `Rule::CfgOnTupleField`).
  pub(crate) fn record_field_cfg(&mut self, field_index: usize, span: Span) {
    self.field_cfg_spans.entry(field_index).or_insert(span);
  }

  /// Appends a variant's fallback span (its identifier).
  pub(crate) fn push_variant_span(&mut self, span: Span) {
    self.variant_spans.push(span);
  }

  /// Records the `str = "…"` literal value and span of variant `variant_index`.
  pub(crate) fn record_variant_str(&mut self, variant_index: usize, value: String, span: Span) {
    self.variant_str_spans.insert(variant_index, (value, span));
  }

  /// Records one `alias = "…"` literal value and span of variant `variant_index`.
  pub(crate) fn record_variant_alias(&mut self, variant_index: usize, value: String, span: Span) {
    self
      .variant_alias_spans
      .entry(variant_index)
      .or_default()
      .push((value, span));
  }

  /// Returns an explicit canonical or alias literal's span by its position on the variant.
  pub(crate) fn variant_spelling_span(
    &self,
    variant_index: usize,
    alias: Option<usize>,
  ) -> Option<Span> {
    match alias {
      None => self
        .variant_str_spans
        .get(&variant_index)
        .map(|(_, span)| *span),
      Some(index) => self
        .variant_alias_spans
        .get(&variant_index)
        .and_then(|aliases| aliases.get(index))
        .map(|(_, span)| *span),
    }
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

  /// Resolves the span of the first unnamed entry recorded for `(target, word)`, ignoring any
  /// independent named entries (`name = …`) at earlier indices.
  pub(crate) fn lookup_unnamed_entry(&self, target: TargetKey, word: &'static str) -> Option<Span> {
    let (_, _, idx) = self
      .unnamed_entries
      .iter()
      .copied()
      .find(|&(t, w, _)| t == target && w == word)?;
    self
      .entries
      .get(&SpanKey {
        target,
        word,
        index: idx,
        option: None,
      })
      .copied()
  }

  /// Looks up an exact `(target, word, index, Some(option))` span without falling back to the
  /// enclosing entry or target span.
  fn lookup_exact_option(
    &self,
    target: TargetKey,
    word: &'static str,
    index: usize,
    option: &'static str,
  ) -> Option<Span> {
    if let Some(&span) = self.entries.get(&SpanKey {
      target,
      word,
      index,
      option: Some(option),
    }) {
      return Some(span);
    }
    if self.unnamed_entries.contains(&(target, word, index)) {
      for &(t, w, idx) in &self.unnamed_entries {
        if t != target || w != word {
          continue;
        }
        if let Some(&span) = self.entries.get(&SpanKey {
          target,
          word,
          index: idx,
          option: Some(option),
        }) {
          return Some(span);
        }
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
    let target = target_key_of(site.target());
    site
      .entry()
      .and_then(|entry| self.lookup(target, entry.word(), entry.index(), entry.option()))
      .unwrap_or_else(|| self.target_span(target))
  }

  /// Maps a struct `ModelError` from `vitrina-codegen` into a spanned `syn::Error`.
  pub(crate) fn map_struct_error(&self, err: &ModelError, model: &StructModel) -> syn::Error {
    let span = match err.rule() {
      // The identifier the rule carries is the offending token: a name, a suffix with its
      // literal's span, or the duplicate argument the model refused.
      Rule::ReservedName(ident)
      | Rule::ParamNamedLikeItem(ident)
      | Rule::LiteralSuffix(ident)
      | Rule::DuplicateArg(ident) => ident.span(),
      Rule::ParamNamedLikeGeneric(name) => self
        .ctor_param_span(err, model, name)
        .unwrap_or_else(|| self.span_for_site(err.site())),
      Rule::TargetFeatureOnCalledItem(name) => struct_target_feature_span(err.site(), model, name)
        .unwrap_or_else(|| self.span_for_site(err.site())),
      Rule::NameCollision(_) => self.helper_collision_span(err.site(), model),
      Rule::CfgOnTupleField => {
        if let Target::Field(f) = err.site().target() {
          self
            .field_cfg_spans
            .get(&f.index())
            .copied()
            .unwrap_or_else(|| self.span_for_site(err.site()))
        } else {
          self.span_for_site(err.site())
        }
      }
      Rule::ConstOnBareGeneric => self.const_on_bare_generic_span(err.site(), model),
      Rule::ConstUpdate => self.inherited_const_span(err.site(), "update"),
      Rule::ConstTake => self.inherited_const_span(err.site(), "take"),
      Rule::ConstClear(word) => self.inherited_const_span(err.site(), word),
      Rule::ConstWithInto => self.const_with_into_span(err.site(), model),
      Rule::AppendWithoutItem
      | Rule::ConstSeqMethod("with")
      | Rule::NeedsSeq("with")
      | Rule::SeqOptionAtTypeLevel(_)
        if err
          .site()
          .entry()
          .is_some_and(|entry| entry.word() == "with") =>
      {
        let target = target_key_of(err.site().target());
        let opt = err.site().entry().and_then(|e| e.option());
        self
          .lookup(target, "seq::with", 0, opt)
          .unwrap_or_else(|| self.span_for_site(err.site()))
      }
      Rule::SkipWithEntry("with") => self.skip_with_span(err.site(), model),
      Rule::SkipWithEntry(key) => self.skip_option_row_span(err.site(), model, key),
      // A row of the `map` or `members` table is recorded under its table's key for the row.
      Rule::ConstTableMethod(word, key) | Rule::NeedsShape(word, key) => {
        let target = target_key_of(err.site().target());
        let opt = err.site().entry().and_then(|entry| entry.option());
        self
          .lookup(target, table_span_word(*word, key), 0, opt)
          .unwrap_or_else(|| self.span_for_site(err.site()))
      }
      Rule::TableOptionAtTypeLevel(word, _) => match err.site().entry() {
        Some(entry) => self
          .lookup(
            TargetKey::Item,
            table_span_word(*word, entry.word()),
            0,
            entry.option(),
          )
          .unwrap_or_else(|| self.span_for_site(err.site())),
        None => self.span_for_site(err.site()),
      },
      _ => self.span_for_site(err.site()),
    };
    format_model_error(span, err)
  }

  /// The span of the constructor parameter a rule about the generic parameter `name` refuses: the
  /// last extra argument of that name, for a refusal at an `args` site, or the field's `rename`
  /// or name.
  fn ctor_param_span(&self, err: &ModelError, model: &StructModel, name: &Ident) -> Option<Span> {
    let site = err.site();
    match site.target() {
      Target::Field(f) => {
        let field = model.fields().get(f.index())?;
        Some(
          field
            .rename()
            .map_or_else(|| self.span_for_site(site), Ident::span),
        )
      }
      Target::Item => {
        let entry = site.entry()?;
        let ctor = model.ctors().get(entry.index())?;
        let raw = name.unraw();
        ctor
          .args()
          .iter()
          .rev()
          .find(|arg| ident_key(arg.name()) == raw)
          .map(|arg| arg.name().span())
      }
      _ => None,
    }
  }

  /// Maps an enum `ModelError` from `vitrina-codegen` into a spanned `syn::Error`.
  pub(crate) fn map_enum_error(&self, err: &ModelError, model: &EnumModel) -> syn::Error {
    let span = match err.rule() {
      Rule::ReservedName(ident)
      | Rule::ParamNamedLikeItem(ident)
      | Rule::LiteralSuffix(ident)
      | Rule::ParseErrorNamedLikeEnum(ident) => ident.span(),
      Rule::TargetFeatureOnCalledItem(_) => model
        .parse()
        .and_then(|parse| value::first_target_feature_span(parse.common().attrs()))
        .unwrap_or_else(|| self.span_for_site(err.site())),
      Rule::NameCollision(_)
        if err
          .site()
          .entry()
          .is_some_and(|entry| entry.word() == "from_str") =>
      {
        self
          .lookup_exact_option(TargetKey::Item, "from_str", 0, "rename")
          .unwrap_or_else(|| self.span_for_site(err.site()))
      }
      Rule::TrimmedStringWhitespace(bad_value) | Rule::UnparsableString(bad_value) => {
        if let Target::Variant(v) = err.site().target() {
          self
            .variant_literal_span(v.index(), bad_value)
            .unwrap_or_else(|| self.target_span(TargetKey::Variant(v.index())))
        } else {
          self.span_for_site(err.site())
        }
      }
      Rule::StringCollision(collision) => {
        if let Target::Variant(v) = err.site().target() {
          self
            .variant_collision_span(model, v.index(), collision.value())
            .unwrap_or_else(|| self.target_span(TargetKey::Variant(v.index())))
        } else {
          self.span_for_site(err.site())
        }
      }
      _ => self.span_for_site(err.site()),
    };
    format_model_error(span, err)
  }

  fn const_on_bare_generic_span(&self, site: &Site, model: &StructModel) -> Span {
    if let Some(entry) = site.entry() {
      return self.inherited_const_span(site, entry.word());
    }
    let field = match site.target() {
      Target::Field(f) => model.fields().get(f.index()),
      _ => None,
    };
    let defaults = model.defaults();
    let is_const_trait_view = |common: &vitrina_codegen::CommonOptions, view: Option<&ViewSpec>| {
      common.constness() == Some(true)
        && matches!(view, None | Some(ViewSpec::Trait | ViewSpec::TraitAs(_)))
    };
    let roles: [(Family, bool, bool); 4] = [
      (
        Family::Get,
        defaults
          .getters()
          .first()
          .is_some_and(|s| is_const_trait_view(s.common(), s.view())),
        field.is_some_and(|f| {
          f.families().skips_family(Family::Get)
            || f
              .families()
              .getters()
              .iter()
              .any(|s| s.common().name().is_none())
        }),
      ),
      (
        Family::Mut,
        defaults
          .muts()
          .first()
          .is_some_and(|s| is_const_trait_view(s.common(), s.view())),
        field.is_some_and(|f| {
          f.families().skips_family(Family::Mut)
            || f
              .families()
              .muts()
              .iter()
              .any(|s| s.common().name().is_none())
        }),
      ),
      (
        Family::Ref,
        defaults
          .refs()
          .first()
          .is_some_and(|s| is_const_trait_view(s.common(), s.view())),
        field.is_some_and(|f| {
          f.families().skips_family(Family::Ref)
            || (matches!(f.shape(), FieldShape::Optional(_))
              && f.families().skips_family(Family::OptionalRef))
            || f
              .families()
              .refs()
              .iter()
              .any(|s| s.common().name().is_none())
        }),
      ),
      (
        Family::RefMut,
        defaults
          .ref_muts()
          .first()
          .is_some_and(|s| is_const_trait_view(s.common(), s.view())),
        field.is_some_and(|f| {
          f.families().skips_family(Family::RefMut)
            || (matches!(f.shape(), FieldShape::Optional(_))
              && f.families().skips_family(Family::OptionalRefMut))
            || f
              .families()
              .ref_muts()
              .iter()
              .any(|s| s.common().name().is_none())
        }),
      ),
    ];
    for (family, type_const, handled_on_field) in roles {
      if !type_const || handled_on_field {
        continue;
      }
      if let Some(span) = self.lookup_exact_option(TargetKey::Item, family.word(), 0, "const") {
        return span;
      }
    }
    self.span_for_site(site)
  }

  fn const_with_into_span(&self, site: &Site, model: &StructModel) -> Span {
    if let Some(entry) = site.entry() {
      if entry.word() == "new" {
        return self.span_for_site(site);
      }
      return self.inherited_const_span(site, entry.word());
    }
    let field = match site.target() {
      Target::Field(f) => model.fields().get(f.index()),
      _ => None,
    };
    let defaults = model.defaults();
    let set_handled = field.is_some_and(|f| {
      f.families().skips_family(Family::Setter)
        || f
          .families()
          .setters()
          .iter()
          .any(|s| s.common().name().is_none())
    });
    let set_conflict = !set_handled
      && defaults.setters().first().is_some_and(|s| {
        s.common().constness() == Some(true)
          && matches!(
            s.conversion(),
            Some(Conversion::Into | Conversion::TryInto(_))
          )
      });
    if set_conflict {
      if let Some(span) = self.lookup_exact_option(TargetKey::Item, "setter", 0, "const") {
        return span;
      }
    }
    let with_handled = field.is_some_and(|f| {
      f.families().skips_family(Family::With)
        || f
          .families()
          .withs()
          .iter()
          .any(|s| s.common().name().is_none())
    });
    let with_conflict = !with_handled
      && defaults.withs().first().is_some_and(|s| {
        s.common().constness() == Some(true)
          && matches!(
            s.conversion(),
            Some(Conversion::Into | Conversion::TryInto(_))
          )
      });
    if with_conflict {
      if let Some(span) = self.lookup_exact_option(TargetKey::Item, "with", 0, "const") {
        return span;
      }
    }
    self
      .lookup_exact_option(TargetKey::Item, "setter", 0, "const")
      .or_else(|| self.lookup_exact_option(TargetKey::Item, "with", 0, "const"))
      .unwrap_or_else(|| self.span_for_site(site))
  }

  fn helper_collision_span(&self, site: &Site, model: &StructModel) -> Span {
    if let Some(entry) = site.entry() {
      match (site.target(), entry.word(), entry.option()) {
        (Target::Field(f), "default", Some("fn")) => {
          if let Some(span) = model
            .fields()
            .get(f.index())
            .and_then(|field| field.default())
            .and_then(|default| default.func())
            .and_then(|spec| spec.common().name())
            .map(Ident::span)
          {
            return span;
          }
        }
        (Target::Field(f), "default", Some("const")) => {
          if let Some(span) = model
            .fields()
            .get(f.index())
            .and_then(|field| field.default())
            .and_then(|default| default.constant())
            .and_then(|spec| spec.common().name())
            .map(Ident::span)
          {
            return span;
          }
        }
        (Target::Item, "new", None) => {
          if let Some(span) = model.ctors().get(entry.index()).map(|c| c.name().span()) {
            return span;
          }
        }
        _ => {}
      }
    }
    self.span_for_site(site)
  }

  fn skip_with_span(&self, site: &Site, model: &StructModel) -> Span {
    let target = target_key_of(site.target());
    let ordinary_with_failed = match target {
      TargetKey::Item => {
        model.defaults().skips_family(Family::With) && !model.defaults().withs().is_empty()
      }
      TargetKey::Field(idx) => model.fields().get(idx).is_some_and(|f| {
        f.families().skips_family(Family::With) && !f.families().withs().is_empty()
      }),
      TargetKey::Variant(_) => true,
    };
    if ordinary_with_failed {
      self.span_for_site(site)
    } else {
      self
        .lookup(target, "seq::with", 0, None)
        .or_else(|| self.lookup(target, "map::with", 0, None))
        .or_else(|| self.lookup(target, "set::with", 0, None))
        .unwrap_or_else(|| self.span_for_site(site))
    }
  }

  fn skip_option_row_span(&self, site: &Site, model: &StructModel, key: &'static str) -> Span {
    if site.entry().is_some_and(|entry| {
      matches!(entry.word(), "seq" | "map" | "set")
        && matches!(entry.option(), Some("take" | "replace"))
    }) {
      return self.span_for_site(site);
    }
    let target = target_key_of(site.target());
    let families = match target {
      TargetKey::Item => Some(model.defaults()),
      TargetKey::Field(idx) => model.fields().get(idx).map(|f| f.families()),
      TargetKey::Variant(_) => None,
    };
    if let Some(families) = families {
      if key == "replace"
        && (families.skips_family(Family::Replace)
          || families.skips_family(Family::OptionalReplace)
          || families.skips_family(Family::SeqReplace)
          || families.skips_family(Family::MapReplace)
          || families.skips_family(Family::SetReplace))
        && (!families.replaces().is_empty()
          || (target == TargetKey::Item
            && (families.seq().replace() == Some(true)
              || families.map().replace() == Some(true)
              || families.set().replace() == Some(true))))
      {
        return self.span_for_site(site);
      }
      if let Some(&row) = OptionalSeqRow::ALL.iter().find(|row| row.key() == key) {
        if families.optional_seq().row(row).enabled() == Some(true)
          && families.skips_family(Family::OptionalSeq(row))
        {
          if let Some(span) = self.lookup(
            target,
            table_span_word(ShapeWord::OptionalSeq, key),
            0,
            None,
          ) {
            return span;
          }
        }
      }
      if let Some(&row) = OptionalMapRow::ALL.iter().find(|row| row.key() == key) {
        if families.optional_map().row(row).enabled() == Some(true)
          && families.skips_family(Family::OptionalMap(row))
        {
          if let Some(span) = self.lookup(
            target,
            table_span_word(ShapeWord::OptionalMap, key),
            0,
            None,
          ) {
            return span;
          }
        }
      }
      if let Some(&row) = OptionalSetRow::ALL.iter().find(|row| row.key() == key) {
        if families.optional_set().row(row).enabled() == Some(true)
          && families.skips_family(Family::OptionalSet(row))
        {
          if let Some(span) = self.lookup(
            target,
            table_span_word(ShapeWord::OptionalSet, key),
            0,
            None,
          ) {
            return span;
          }
        }
      }
    }
    self.span_for_site(site)
  }

  /// Resolves the `const` option span for a family that cannot be `const` here, preferring an
  /// explicit field-level `const` and falling back to an inherited type-level `const`.
  fn inherited_const_span(&self, site: &Site, word: &'static str) -> Span {
    let target = target_key_of(site.target());
    if let Some(entry) = site.entry() {
      if let Some(span) = self.lookup_exact_option(target, entry.word(), entry.index(), "const") {
        return span;
      }
    }
    if let Some(span) = self.lookup_exact_option(TargetKey::Item, word, 0, "const") {
      return span;
    }
    self.span_for_site(site)
  }

  fn variant_literal_span(&self, variant_index: usize, raw_value: &str) -> Option<Span> {
    if let Some((str_val, span)) = self.variant_str_spans.get(&variant_index) {
      if str_val == raw_value {
        return Some(*span);
      }
    }
    if let Some(aliases) = self.variant_alias_spans.get(&variant_index) {
      if let Some((_, span)) = aliases.iter().find(|(alias, _)| alias == raw_value) {
        return Some(*span);
      }
    }
    None
  }

  fn variant_collision_span(
    &self,
    model: &EnumModel,
    variant_index: usize,
    colliding_form: &str,
  ) -> Option<Span> {
    let mode = model
      .parse()
      .map(|spec| spec.mode())
      .unwrap_or(FromStrMode::Strict);
    let own = model.variant_string(variant_index);
    if accepted_forms(&own, mode)
      .iter()
      .any(|form| form == colliding_form)
    {
      return self
        .variant_str_spans
        .get(&variant_index)
        .map(|(_, span)| *span)
        .or_else(|| Some(self.target_span(TargetKey::Variant(variant_index))));
    }
    if let Some(aliases) = self.variant_alias_spans.get(&variant_index) {
      for (alias, span) in aliases {
        if accepted_forms(alias, mode)
          .iter()
          .any(|form| form == colliding_form)
        {
          return Some(*span);
        }
      }
    }
    None
  }
}

fn target_key_of(target: &Target) -> TargetKey {
  match target {
    Target::Item => TargetKey::Item,
    Target::Field(field) => TargetKey::Field(field.index()),
    Target::Variant(variant) => TargetKey::Variant(variant.index()),
    _ => TargetKey::Item,
  }
}

fn format_model_error(span: Span, err: &ModelError) -> syn::Error {
  let message = match err.rule() {
    Rule::NameCollision(_) => err.to_string(),
    _ => err.rule().to_string(),
  };
  syn::Error::new(span, message)
}

/// Mirrors `vitrina-codegen`'s `strings::accepted_forms` so collision diagnostics locate the exact
/// `str = "…"` or `alias = "…"` literal that produced the colliding form.
fn accepted_forms(value: &str, mode: FromStrMode) -> Vec<String> {
  match mode {
    FromStrMode::Strict => vec![value.to_owned()],
    FromStrMode::IgnoreCase => {
      let words = split_words(value);
      if !value.is_empty() && words.is_empty() {
        return Vec::new();
      }
      let mut forms: Vec<String> = ["", "_", "-", " "]
        .into_iter()
        .map(|sep| words.join(sep))
        .collect();
      forms.dedup();
      forms
    }
    _ => vec![value.to_owned()],
  }
}

fn split_words(value: &str) -> Vec<String> {
  #[derive(Clone, Copy, PartialEq, Eq)]
  enum WordMode {
    Boundary,
    Lowercase,
    Uppercase,
  }

  let mut words = Vec::new();
  for chunk in value.split(|ch: char| !ch.is_alphanumeric()) {
    let mut char_indices = chunk.char_indices().peekable();
    let mut init = 0;
    let mut mode = WordMode::Boundary;

    while let Some((index, ch)) = char_indices.next() {
      if let Some(&(next_index, next)) = char_indices.peek() {
        let next_mode = if ch.is_lowercase() {
          WordMode::Lowercase
        } else if ch.is_uppercase() {
          WordMode::Uppercase
        } else {
          mode
        };

        if next_mode == WordMode::Lowercase && next.is_uppercase() {
          words.push(chunk[init..next_index].to_ascii_lowercase());
          init = next_index;
          mode = WordMode::Boundary;
        } else if mode == WordMode::Uppercase && ch.is_uppercase() && next.is_lowercase() {
          words.push(chunk[init..index].to_ascii_lowercase());
          init = index;
          mode = WordMode::Boundary;
        } else {
          mode = next_mode;
        }
      } else {
        words.push(chunk[init..].to_ascii_lowercase());
        break;
      }
    }
  }
  words
}
