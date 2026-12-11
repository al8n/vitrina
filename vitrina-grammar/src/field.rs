//! Struct field parsing (`#[vitrina(...)]` on fields, plus shared struct family entry dispatch).

use proc_macro2::{Ident, Span};
use syn::{Field, Token, ext::IdentExt, parse::ParseStream, spanned::Spanned};
use vitrina_codegen::{
  ClearSpec, Families, Family, FieldIdent, FieldModel, FieldShape, GetterSpec, IntoSpec,
  MaybeSetSpec, MaybeWithSpec, MutSpec, OptionShape, RefMutSpec, RefSpec, Rule, SetIfSpec,
  SetterSpec, TakeSpec, ToggleSpec, UpdateSpec, VecShape, WithIfSpec, WithSpec, WithoutSpec,
};

use crate::{
  entry::{self, EntryCtx},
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

  let ident = match &field.ident {
    Some(name) => FieldIdent::Named(name.clone()),
    None => FieldIdent::Index(
      u32::try_from(index)
        .map_err(|_| syn::Error::new(field_span, "tuple struct has too many fields"))?,
    ),
  };

  let mut model = FieldModel::new(ident, field.ty.clone());
  let mut shape_state = ShapeState::Plain;
  let mut seen_vec_keys: Vec<&'static str> = Vec::new();
  let mut has_rename = false;

  for attr in &field.attrs {
    if attr.path().is_ident("vitrina") {
      attr.parse_args_with(|input: ParseStream<'_>| {
        parse_field_vitrina_list(
          input,
          index,
          &mut model,
          &mut shape_state,
          &mut seen_vec_keys,
          &mut has_rename,
          spans,
        )
      })?;
    } else if let Some(lines) = value::extract_doc_attr(attr) {
      model.docs_extend(lines);
    } else if attr.path().is_ident("cfg") {
      model.push_cfg(attr.clone());
    } else {
      model.push_attr(attr.clone());
    }
  }

  match shape_state {
    ShapeState::Plain => {}
    ShapeState::Option => {
      model.set_shape(FieldShape::Option(OptionShape::new()));
    }
    ShapeState::Vec(vec_shape) => {
      model.set_shape(FieldShape::Vec(vec_shape));
    }
  }

  Ok(model)
}

enum ShapeState {
  Plain,
  Option,
  Vec(VecShape),
}

fn parse_field_vitrina_list(
  input: ParseStream<'_>,
  field_index: usize,
  model: &mut FieldModel,
  shape_state: &mut ShapeState,
  seen_vec_keys: &mut Vec<&'static str>,
  has_rename: &mut bool,
  spans: &mut SpanMap,
) -> syn::Result<()> {
  let target = TargetKey::Field(field_index);
  while !input.is_empty() {
    let word_ident = input.call(Ident::parse_any)?;
    let word = word_ident.to_string();
    let word_span = word_ident.span();

    if let Some(family) = words::family_from_word(&word) {
      parse_struct_family(
        family,
        word_span,
        input,
        model.families_mut(),
        spans,
        target,
        false,
      )?;
    } else {
      match word.as_str() {
        "rename" => {
          if *has_rename {
            return Err(syn::Error::new(word_span, Rule::DuplicateOption("rename")));
          }
          let _eq: Token![=] = input.parse()?;
          let ident = value::parse_ident(input)?;
          spans.record_entry(target, "rename", 0, word_span);
          model.set_rename(ident);
          *has_rename = true;
        }
        "option" => {
          entry::reject_args_or_eq(input, "option")?;
          match shape_state {
            ShapeState::Plain => {
              spans.record_entry(target, "option", 0, word_span);
              *shape_state = ShapeState::Option;
            }
            ShapeState::Option => {
              return Err(syn::Error::new(word_span, Rule::DuplicateOption("option")));
            }
            ShapeState::Vec(_) => {
              return Err(syn::Error::new(word_span, Rule::OptionWithVec));
            }
          }
        }
        "vec" => {
          let vec_shape = match shape_state {
            ShapeState::Option => {
              return Err(syn::Error::new(word_span, Rule::OptionWithVec));
            }
            ShapeState::Plain => {
              *shape_state = ShapeState::Vec(VecShape::new());
              match shape_state {
                ShapeState::Vec(s) => s,
                _ => unreachable!(),
              }
            }
            ShapeState::Vec(s) => s,
          };
          entry::parse_vec_field_level(
            word_span,
            input,
            vec_shape,
            model.families_mut(),
            seen_vec_keys,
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
        "crate" | "view" | "debug" | "check" => {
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

/// Parses one of the 16 non-`vec` struct method families and appends it to `families`.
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
      spans.record_entry(target, word, index, word_span);
      let ctx = EntryCtx {
        target,
        word,
        index,
        at_type_level,
      };
      let (common, view) = entry::parse_view_role_entry(input, spans, ctx)?;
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
      spans.record_entry(target, word, index, word_span);
      let ctx = EntryCtx {
        target,
        word,
        index,
        at_type_level,
      };
      let (common, conversion) = entry::parse_setter_entry(input, spans, ctx)?;
      let mut spec = SetterSpec::new().with_common(common);
      if let Some(conversion) = conversion {
        spec.set_conversion(conversion);
      }
      families.push_setter(spec);
    }
    Family::With => {
      let index = families.withs().len();
      spans.record_entry(target, word, index, word_span);
      let ctx = EntryCtx {
        target,
        word,
        index,
        at_type_level,
      };
      let (common, conversion) = entry::parse_setter_entry(input, spans, ctx)?;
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
    Family::Toggle => common_only!(toggles, push_toggle, ToggleSpec),
    Family::SetIf => common_only!(set_ifs, push_set_if, SetIfSpec),
    Family::WithIf => common_only!(with_ifs, push_with_if, WithIfSpec),
    _ => unreachable!("`family_from_word` returns only non-`vec` families"),
  }
  Ok(())
}
