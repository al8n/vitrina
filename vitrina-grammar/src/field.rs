//! Struct field parsing (`#[view(...)]` on fields, plus shared struct family entry dispatch).

#[cfg(test)]
mod tests;

use proc_macro2::{Ident, Span};
use syn::{Field, Token, ext::IdentExt, parse::ParseStream, spanned::Spanned};
use vitrina_codegen::{
  ClearSpec, Families, Family, FieldIdent, FieldModel, FieldShape, GetterSpec, IntoSpec, MapShape,
  MaybeSetSpec, MaybeWithSpec, MutSpec, OptionCollection, OptionShape, RefMutSpec, RefSpec,
  ReplaceSpec, Rule, SetIfSpec, SetShape, SetterSpec, ShapeWord, TakeSpec, ToggleSpec, UpdateSpec,
  VecShape, WithIfSpec, WithSpec, WithoutSpec,
};

use crate::{
  entry::{self, EntryCtx, OptionTable, Table},
  spans::{SpanMap, TargetKey},
  value, words,
};

/// Parses one struct `syn::Field` at `index` into a `FieldModel`.
pub(crate) fn parse_field(
  index: usize,
  field: &Field,
  spans: &mut SpanMap,
) -> syn::Result<FieldModel> {
  let field_span = field
    .ident
    .as_ref()
    .map(Ident::span)
    .unwrap_or_else(|| field.ty.span());
  spans.push_field_span(field_span);
  value::check_reserved_vis(&field.vis)?;
  value::check_attr_values_reserved(&field.attrs)?;
  if let Some((_, default)) = &field.default {
    value::check_expr_reserved(default)?;
  }

  let ident = match &field.ident {
    Some(name) => FieldIdent::Named(name.clone()),
    None => FieldIdent::Index(
      u32::try_from(index)
        .map_err(|_| syn::Error::new(field_span, "tuple struct has too many fields"))?,
    ),
  };

  let mut model = FieldModel::new(ident, field.ty.clone());
  let mut state = FieldParseState::default();

  for attr in &field.attrs {
    if value::path_is_ident_unraw(attr.path(), "view") {
      value::parse_view_args(attr, |input: ParseStream<'_>| {
        parse_field_view_list(input, index, &mut model, &mut state, spans)
      })?;
    } else if let Some(lines) = value::extract_doc_attr(attr) {
      model.docs_extend(lines);
    } else if value::path_is_ident_unraw(attr.path(), "cfg") {
      // Dropped: in derive input, rustc already removed disabled fields and kept only fields
      // whose `#[cfg(...)]` evaluated true.
    } else {
      model.push_attr(attr.clone());
    }
  }
  if let Some(cfg_span) = value::first_existence_cfg_span(model.attrs()) {
    spans.record_field_cfg(index, cfg_span);
  }

  state
    .pending
    .finalize(TargetKey::Field(index), model.families_mut(), spans)?;

  match state.shape_state {
    ShapeState::Plain => {}
    ShapeState::Option => {
      model.set_shape(FieldShape::Option(OptionShape::new()));
    }
    ShapeState::Vec(vec_shape) => {
      model.set_shape(FieldShape::Vec(*vec_shape));
    }
    ShapeState::Map(singular) => {
      model.set_shape(FieldShape::Map(
        MapShape::new().maybe_with_singular(singular),
      ));
    }
    ShapeState::Members(singular) => {
      model.set_shape(FieldShape::Members(
        SetShape::new().maybe_with_singular(singular),
      ));
    }
  }
  if let Some(opt_col) = state.option_collection {
    model.set_option_collection(opt_col);
  }

  Ok(model)
}

#[derive(Default)]
struct FieldParseState {
  shape_state: ShapeState,
  option_collection: Option<OptionCollection>,
  seen_vec_keys: Vec<&'static str>,
  seen_table_keys: Vec<&'static str>,
  seen_option_table_keys: Vec<&'static str>,
  has_rename: bool,
  pending: PendingFieldEntries,
}

#[derive(Default)]
enum ShapeState {
  #[default]
  Plain,
  Option,
  Vec(Box<VecShape>),
  /// `map`, with the singular its `item = …` gives.
  Map(Option<Ident>),
  /// `members`, with the singular its `item = …` gives.
  Members(Option<Ident>),
}

impl ShapeState {
  /// The shape word written so far, if any.
  fn word(&self) -> Option<ShapeWord> {
    match self {
      Self::Plain => None,
      Self::Option => Some(ShapeWord::Option),
      Self::Vec(_) => Some(ShapeWord::Vec),
      Self::Map(_) => Some(ShapeWord::Map),
      Self::Members(_) => Some(ShapeWord::Members),
    }
  }
}

#[derive(Default)]
struct PendingFieldEntries {
  get: Option<Box<entry::PendingViewRole>>,
  mut_: Option<Box<entry::PendingViewRole>>,
  ref_: Option<Box<entry::PendingViewRole>>,
  ref_mut: Option<Box<entry::PendingViewRole>>,
  set: Option<Box<entry::PendingSetter>>,
  with: Option<Box<entry::PendingSetter>>,
}

impl PendingFieldEntries {
  fn push_view_role(
    slot: &mut Option<Box<entry::PendingViewRole>>,
    raw: entry::RawViewRole,
  ) -> syn::Result<()> {
    match slot {
      None => *slot = Some(Box::new(entry::PendingViewRole::new(raw))),
      Some(acc) => acc.merge(raw)?,
    }
    Ok(())
  }

  fn push_setter(
    slot: &mut Option<Box<entry::PendingSetter>>,
    raw: entry::RawSetter,
  ) -> syn::Result<()> {
    match slot {
      None => *slot = Some(Box::new(entry::PendingSetter::new(raw))),
      Some(acc) => acc.merge(raw)?,
    }
    Ok(())
  }

  fn finalize(
    self,
    target: TargetKey,
    families: &mut Families,
    spans: &mut SpanMap,
  ) -> syn::Result<()> {
    macro_rules! finish_role {
      ($pending:expr, $word:expr, $list:ident, $push:ident, $spec:ident) => {
        if let Some(acc) = $pending {
          let index = families.$list().len();
          let ctx = EntryCtx {
            target,
            word: $word,
            index,
            at_type_level: false,
          };
          let (common, view) = acc.finalize(spans, ctx)?;
          let mut spec = $spec::new().with_common(common);
          if let Some(view) = view {
            spec.set_view(view);
          }
          families.$push(spec);
        }
      };
    }

    finish_role!(
      self.get,
      Family::Get.word(),
      getters,
      push_getter,
      GetterSpec
    );
    finish_role!(self.mut_, Family::Mut.word(), muts, push_mut, MutSpec);
    finish_role!(self.ref_, Family::Ref.word(), refs, push_ref, RefSpec);
    finish_role!(
      self.ref_mut,
      Family::RefMut.word(),
      ref_muts,
      push_ref_mut,
      RefMutSpec
    );

    if let Some(acc) = self.set {
      let index = families.setters().len();
      let ctx = EntryCtx {
        target,
        word: Family::Set.word(),
        index,
        at_type_level: false,
      };
      let (common, conversion) = acc.finalize(spans, ctx)?;
      let mut spec = SetterSpec::new().with_common(common);
      if let Some(conversion) = conversion {
        spec.set_conversion(conversion);
      }
      families.push_setter(spec);
    }
    if let Some(acc) = self.with {
      let index = families.withs().len();
      let ctx = EntryCtx {
        target,
        word: Family::With.word(),
        index,
        at_type_level: false,
      };
      let (common, conversion) = acc.finalize(spans, ctx)?;
      let mut spec = WithSpec::new().with_common(common);
      if let Some(conversion) = conversion {
        spec.set_conversion(conversion);
      }
      families.push_with(spec);
    }
    Ok(())
  }
}

fn parse_field_view_list(
  input: ParseStream<'_>,
  field_index: usize,
  model: &mut FieldModel,
  state: &mut FieldParseState,
  spans: &mut SpanMap,
) -> syn::Result<()> {
  let target = TargetKey::Field(field_index);
  while !input.is_empty() {
    let word_ident = input.call(Ident::parse_any)?;
    let word = value::grammar_word(&word_ident);
    let word_span = word_ident.span();

    if let Some(family) = words::family_from_word(&word) {
      parse_field_family(
        family,
        word_span,
        input,
        model.families_mut(),
        &mut state.pending,
        spans,
        target,
      )?;
    } else {
      match word.as_str() {
        "bound" => {
          let _eq: Token![=] = input.parse()?;
          for bound in value::parse_bounds(input)? {
            spans.record_entry(target, "bound", model.bounds().len(), word_span);
            model.push_bound(bound);
          }
        }
        "rename" => {
          if state.has_rename {
            return Err(syn::Error::new(word_span, Rule::DuplicateOption("rename")));
          }
          let _eq: Token![=] = input.parse()?;
          let ident = value::parse_ident(input)?;
          spans.record_entry(target, "rename", 0, word_span);
          model.set_rename(ident);
          state.has_rename = true;
        }
        "option" => {
          entry::reject_args_or_eq(input, "option")?;
          match state.shape_state {
            ShapeState::Plain => {
              spans.record_entry(target, "option", 0, word_span);
              state.shape_state = ShapeState::Option;
            }
            ShapeState::Option => {
              return Err(syn::Error::new(word_span, Rule::DuplicateOption("option")));
            }
            ShapeState::Vec(_) => {
              return Err(syn::Error::new(word_span, Rule::OptionWithVec));
            }
            ShapeState::Map(_) => {
              return Err(syn::Error::new(
                word_span,
                Rule::TwoShapeWords(ShapeWord::Map, ShapeWord::Option),
              ));
            }
            ShapeState::Members(_) => {
              return Err(syn::Error::new(
                word_span,
                Rule::TwoShapeWords(ShapeWord::Members, ShapeWord::Option),
              ));
            }
          }
        }
        "vec" => {
          if let Some(opt_col) = state.option_collection {
            if opt_col != OptionCollection::Vec {
              return Err(syn::Error::new(
                word_span,
                Rule::TwoShapeWords(opt_col.word(), ShapeWord::Vec),
              ));
            }
          }
          let vec_shape = match &mut state.shape_state {
            ShapeState::Option => {
              return Err(syn::Error::new(word_span, Rule::OptionWithVec));
            }
            ShapeState::Map(_) => {
              return Err(syn::Error::new(
                word_span,
                Rule::TwoShapeWords(ShapeWord::Map, ShapeWord::Vec),
              ));
            }
            ShapeState::Members(_) => {
              return Err(syn::Error::new(
                word_span,
                Rule::TwoShapeWords(ShapeWord::Members, ShapeWord::Vec),
              ));
            }
            ShapeState::Plain => {
              state.shape_state = ShapeState::Vec(Box::new(VecShape::new()));
              match &mut state.shape_state {
                ShapeState::Vec(s) => s.as_mut(),
                _ => unreachable!(),
              }
            }
            ShapeState::Vec(s) => s.as_mut(),
          };
          entry::parse_vec_field_level(
            word_span,
            input,
            vec_shape,
            model.families_mut(),
            &mut state.seen_vec_keys,
            spans,
            field_index,
          )?;
        }
        "map" | "members" => {
          let table = if word == "map" {
            Table::Map
          } else {
            Table::Members
          };
          if let Some(opt_col) = state.option_collection {
            let expected = match table {
              Table::Map => OptionCollection::Map,
              Table::Members => OptionCollection::Members,
            };
            if opt_col != expected {
              return Err(syn::Error::new(
                word_span,
                Rule::TwoShapeWords(opt_col.word(), table.word()),
              ));
            }
          }
          match state.shape_state.word() {
            None => {
              state.shape_state = match table {
                Table::Map => ShapeState::Map(None),
                Table::Members => ShapeState::Members(None),
              };
            }
            Some(first) if first != table.word() => {
              return Err(syn::Error::new(
                word_span,
                Rule::TwoShapeWords(first, table.word()),
              ));
            }
            // A second entry of the same word adds to the first, as a second `vec(...)` does.
            Some(_) => {}
          }
          let singular = match &mut state.shape_state {
            ShapeState::Map(singular) | ShapeState::Members(singular) => singular,
            _ => unreachable!("the field's shape is the table's"),
          };
          entry::parse_table_field_level(
            table,
            word_span,
            input,
            singular,
            model.families_mut(),
            &mut state.seen_table_keys,
            spans,
            field_index,
          )?;
        }
        "option_vec" | "option_map" | "option_members" => {
          let table = match word.as_str() {
            "option_vec" => OptionTable::Vec,
            "option_map" => OptionTable::Map,
            "option_members" => OptionTable::Members,
            _ => unreachable!(),
          };
          if let Some(existing) = state.option_collection {
            if existing != table.collection() {
              return Err(syn::Error::new(
                word_span,
                Rule::TwoShapeWords(existing.word(), table.word()),
              ));
            }
          }
          if let Some(shape_word) = state.shape_state.word() {
            let compatible = matches!(
              (shape_word, table),
              (ShapeWord::Option, _)
                | (ShapeWord::Vec, OptionTable::Vec)
                | (ShapeWord::Map, OptionTable::Map)
                | (ShapeWord::Members, OptionTable::Members)
            );
            if !compatible {
              return Err(syn::Error::new(
                word_span,
                Rule::TwoShapeWords(shape_word, table.word()),
              ));
            }
          }
          state.option_collection = Some(table.collection());
          entry::parse_option_table_field_level(
            table,
            word_span,
            input,
            model.families_mut(),
            &mut state.seen_option_table_keys,
            spans,
            field_index,
          )?;
        }
        "skip" => {
          entry::parse_struct_skip(input, model.families_mut())?;
        }
        "new" => {
          let role_index = model.ctor_roles().len();
          let role =
            entry::parse_field_ctor_role(word_span, input, spans, field_index, role_index)?;
          model.push_ctor_role(role);
        }
        "default" => {
          if model.default().is_some() {
            return Err(syn::Error::new(word_span, Rule::DuplicateEntry("default")));
          }
          let default = entry::parse_field_default(word_span, input, spans, field_index)?;
          model.set_default(default);
        }
        "try_new" => {
          return Err(syn::Error::new(
            word_span,
            "`try_new` belongs at type level; on a field write `new(ctor = try_new, ...)`",
          ));
        }
        "ctor" => {
          return Err(syn::Error::new(
            word_span,
            "`ctor` is only allowed inside a field's `new(...)`",
          ));
        }
        "crate" | "view" | "debug" => {
          return Err(syn::Error::new(
            word_span,
            format!("`{word}` belongs at type level, not on a field"),
          ));
        }
        _ => {
          if let Some(enum_word) = words::is_enum_only_word(&word) {
            return Err(syn::Error::new(word_span, Rule::WrongItemKind(enum_word)));
          }
          return Err(syn::Error::new(word_span, Rule::UnknownWord(word)));
        }
      }
    }

    value::consume_comma_if_more(input)?;
  }
  Ok(())
}

/// Parses a field-level struct method family entry, buffering unnamed view-role and setter/with
/// entries in `pending` so disjoint options merge before validation.
fn parse_field_family(
  family: Family,
  word_span: Span,
  input: ParseStream<'_>,
  families: &mut Families,
  pending: &mut PendingFieldEntries,
  spans: &mut SpanMap,
  target: TargetKey,
) -> syn::Result<()> {
  let word = family.word();
  macro_rules! field_role {
    ($slot:expr, $list:ident, $push:ident, $spec:ident) => {{
      let raw = entry::RawViewRole::parse(word, word_span, input, false)?;
      if raw.is_named() {
        let index = families.$list().len();
        let ctx = EntryCtx {
          target,
          word,
          index,
          at_type_level: false,
        };
        let (common, view) = raw.into_spec(spans, ctx)?;
        let mut spec = $spec::new().with_common(common);
        if let Some(view) = view {
          spec.set_view(view);
        }
        families.$push(spec);
      } else {
        PendingFieldEntries::push_view_role($slot, raw)?;
      }
    }};
  }

  match family {
    Family::Get => field_role!(&mut pending.get, getters, push_getter, GetterSpec),
    Family::Mut => field_role!(&mut pending.mut_, muts, push_mut, MutSpec),
    Family::Ref => field_role!(&mut pending.ref_, refs, push_ref, RefSpec),
    Family::RefMut => field_role!(&mut pending.ref_mut, ref_muts, push_ref_mut, RefMutSpec),
    Family::Set => {
      let raw = entry::RawSetter::parse(word, word_span, input, false)?;
      if raw.is_named() {
        let index = families.setters().len();
        let ctx = EntryCtx {
          target,
          word,
          index,
          at_type_level: false,
        };
        let (common, conversion) = raw.into_spec(spans, ctx)?;
        let mut spec = SetterSpec::new().with_common(common);
        if let Some(conversion) = conversion {
          spec.set_conversion(conversion);
        }
        families.push_setter(spec);
      } else {
        PendingFieldEntries::push_setter(&mut pending.set, raw)?;
      }
    }
    Family::With => {
      let raw = entry::RawSetter::parse(word, word_span, input, false)?;
      if raw.is_named() {
        let index = families.withs().len();
        let ctx = EntryCtx {
          target,
          word,
          index,
          at_type_level: false,
        };
        let (common, conversion) = raw.into_spec(spans, ctx)?;
        let mut spec = WithSpec::new().with_common(common);
        if let Some(conversion) = conversion {
          spec.set_conversion(conversion);
        }
        families.push_with(spec);
      } else {
        PendingFieldEntries::push_setter(&mut pending.with, raw)?;
      }
    }
    _ => parse_struct_family(family, word_span, input, families, spans, target, false)?,
  }
  Ok(())
}

/// Parses one of the 17 non-table struct method families and appends it to `families`.
pub(crate) fn parse_struct_family(
  family: Family,
  word_span: Span,
  input: ParseStream<'_>,
  families: &mut Families,
  spans: &mut SpanMap,
  target: TargetKey,
  at_type_level: bool,
) -> syn::Result<()> {
  let word = family.word();
  macro_rules! role {
    ($list:ident, $push:ident, $spec:ident) => {{
      let index = families.$list().len();
      let ctx = EntryCtx {
        target,
        word,
        index,
        at_type_level,
      };
      let (common, view) = entry::parse_view_role_entry(word_span, input, spans, ctx)?;
      let mut spec = $spec::new().with_common(common);
      if let Some(view) = view {
        spec.set_view(view);
      }
      families.$push(spec);
    }};
  }
  macro_rules! common_only {
    ($list:ident, $push:ident, $spec:ident) => {{
      let index = families.$list().len();
      spans.record_entry(target, word, index, word_span);
      let ctx = EntryCtx {
        target,
        word,
        index,
        at_type_level,
      };
      let common = entry::parse_common_only_entry(input, spans, ctx)?;
      families.$push($spec::new().with_common(common));
    }};
  }

  match family {
    Family::Get => role!(getters, push_getter, GetterSpec),
    Family::Mut => role!(muts, push_mut, MutSpec),
    Family::Ref => role!(refs, push_ref, RefSpec),
    Family::RefMut => role!(ref_muts, push_ref_mut, RefMutSpec),
    Family::Into => common_only!(intos, push_into, IntoSpec),
    Family::Set => {
      let index = families.setters().len();
      let ctx = EntryCtx {
        target,
        word,
        index,
        at_type_level,
      };
      let (common, conversion) = entry::parse_setter_entry(word_span, input, spans, ctx)?;
      let mut spec = SetterSpec::new().with_common(common);
      if let Some(conversion) = conversion {
        spec.set_conversion(conversion);
      }
      families.push_setter(spec);
    }
    Family::With => {
      let index = families.withs().len();
      let ctx = EntryCtx {
        target,
        word,
        index,
        at_type_level,
      };
      let (common, conversion) = entry::parse_setter_entry(word_span, input, spans, ctx)?;
      let mut spec = WithSpec::new().with_common(common);
      if let Some(conversion) = conversion {
        spec.set_conversion(conversion);
      }
      families.push_with(spec);
    }
    Family::Clear => common_only!(clears, push_clear, ClearSpec),
    Family::Update => common_only!(updates, push_update, UpdateSpec),
    Family::MaybeSet => common_only!(maybe_sets, push_maybe_set, MaybeSetSpec),
    Family::MaybeWith => common_only!(maybe_withs, push_maybe_with, MaybeWithSpec),
    Family::Without => common_only!(withouts, push_without, WithoutSpec),
    Family::Take => common_only!(takes, push_take, TakeSpec),
    Family::Replace => common_only!(replaces, push_replace, ReplaceSpec),
    Family::Toggle => common_only!(toggles, push_toggle, ToggleSpec),
    Family::SetIf => common_only!(set_ifs, push_set_if, SetIfSpec),
    Family::WithIf => common_only!(with_ifs, push_with_if, WithIfSpec),
    _ => unreachable!("`family_from_word` returns only non-`vec` families"),
  }
  Ok(())
}
