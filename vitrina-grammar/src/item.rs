//! Top-level struct and enum parsing (`DeriveInput` -> `ItemModel`).

use proc_macro2::{Ident, Span};
use syn::{
  Attribute, Data, DataEnum, DataStruct, DeriveInput, Fields, Path, Token, ext::IdentExt,
  parse::ParseStream, punctuated::Punctuated,
};
use vitrina_codegen::{EnumModel, Family, ItemModel, Rule, StructModel, StructShape};

use crate::{
  conflict,
  entry::{self, OptionTable, Table},
  field,
  spans::{SpanMap, TargetKey},
  value, variant, words,
};

/// Parses a `syn::DeriveInput` into a validated `vitrina_codegen::ItemModel`.
pub(crate) fn parse_input(input: &DeriveInput, spans: &mut SpanMap) -> syn::Result<ItemModel> {
  match &input.data {
    Data::Struct(data) => parse_struct(input, data, spans).map(ItemModel::Struct),
    Data::Enum(data) => parse_enum(input, data, spans).map(ItemModel::Enum),
    Data::Union(data) => Err(syn::Error::new(data.union_token.span, Rule::Union)),
  }
}

fn parse_struct(
  input: &DeriveInput,
  data: &DataStruct,
  spans: &mut SpanMap,
) -> syn::Result<StructModel> {
  let shape = match &data.fields {
    Fields::Named(_) => StructShape::Named,
    Fields::Unnamed(_) => StructShape::Tuple,
    Fields::Unit => StructShape::Unit,
  };
  let mut model = StructModel::new(input.ident.clone(), shape)
    .with_vis(input.vis.clone())
    .with_generics(input.generics.clone());
  let mut state = StructTypeState::default();

  for attr in &input.attrs {
    if value::path_is_ident_unraw(attr.path(), "view") {
      value::parse_view_args(attr, |stream: ParseStream<'_>| {
        parse_struct_view_list(stream, shape, &mut model, &mut state, spans)
      })?;
    } else if let Some(lines) = value::extract_doc_attr(attr) {
      model.docs_extend(lines);
    } else if let Some(derives) = extract_derive_attr(attr) {
      model.derives_extend(derives);
    } else {
      model.push_item_attr(attr.clone());
    }
  }

  if let Some(take_span) = state.take_enabled_span {
    if model.defaults().skips_family(Family::Take) {
      return Err(syn::Error::new(take_span, Rule::SkipWithEntry("take")));
    }
  }

  for (index, f) in data.fields.iter().enumerate() {
    let field_model = field::parse_field(index, f, spans)?;
    model.push_field(field_model);
  }

  model
    .check()
    .map_err(|err| spans.map_struct_error(&err, &model))?;
  conflict::check_struct(&model, &data.fields, spans)?;

  Ok(model)
}

#[derive(Default)]
struct StructTypeState {
  has_crate: bool,
  has_view: bool,
  has_debug: bool,
  has_default: bool,
  seen_vec_keys: Vec<&'static str>,
  seen_map_keys: Vec<&'static str>,
  seen_members_keys: Vec<&'static str>,
  seen_option_vec_keys: Vec<&'static str>,
  seen_option_map_keys: Vec<&'static str>,
  seen_option_members_keys: Vec<&'static str>,
  take_enabled_span: Option<Span>,
}

fn parse_struct_view_list(
  input: ParseStream<'_>,
  shape: StructShape,
  model: &mut StructModel,
  state: &mut StructTypeState,
  spans: &mut SpanMap,
) -> syn::Result<()> {
  while !input.is_empty() {
    let word_ident = input.call(Ident::parse_any)?;
    let word = value::grammar_word(&word_ident);
    let word_span = word_ident.span();

    if let Some(family) = words::family_from_word(&word) {
      if shape == StructShape::Unit {
        return Err(syn::Error::new(
          word_span,
          Rule::FamilyOnUnitStruct(family.word()),
        ));
      }
      field::parse_struct_family(
        family,
        word_span,
        input,
        model.defaults_mut(),
        spans,
        TargetKey::Item,
        true,
      )?;
    } else {
      match word.as_str() {
        "vec" => {
          if shape == StructShape::Unit {
            return Err(syn::Error::new(word_span, Rule::FamilyOnUnitStruct("vec")));
          }
          entry::parse_vec_type_level(
            word_span,
            input,
            model.defaults_mut(),
            &mut state.seen_vec_keys,
            &mut state.take_enabled_span,
            spans,
          )?;
        }
        "map" | "members" => {
          let (table, seen_keys) = if word == "map" {
            (Table::Map, &mut state.seen_map_keys)
          } else {
            (Table::Members, &mut state.seen_members_keys)
          };
          if shape == StructShape::Unit {
            return Err(syn::Error::new(
              word_span,
              Rule::FamilyOnUnitStruct(table.word().word()),
            ));
          }
          entry::parse_table_type_level(
            table,
            word_span,
            input,
            model.defaults_mut(),
            seen_keys,
            &mut state.take_enabled_span,
            spans,
          )?;
        }
        "option_vec" | "option_map" | "option_members" => {
          let (table, seen_keys) = match word.as_str() {
            "option_vec" => (OptionTable::Vec, &mut state.seen_option_vec_keys),
            "option_map" => (OptionTable::Map, &mut state.seen_option_map_keys),
            "option_members" => (OptionTable::Members, &mut state.seen_option_members_keys),
            _ => unreachable!(),
          };
          if shape == StructShape::Unit {
            return Err(syn::Error::new(
              word_span,
              Rule::FamilyOnUnitStruct(table.word().word()),
            ));
          }
          entry::parse_option_table_type_level(
            table,
            word_span,
            input,
            model.defaults_mut(),
            seen_keys,
            spans,
          )?;
        }
        "skip" => {
          if shape == StructShape::Unit {
            return Err(syn::Error::new(word_span, Rule::FamilyOnUnitStruct("skip")));
          }
          entry::parse_struct_skip(input, model.defaults_mut())?;
        }
        "new" => {
          let ctor_index = model.ctors().len();
          let ctor = entry::parse_type_ctor(false, word_span, input, spans, ctor_index)?;
          model.push_ctor(ctor);
        }
        "try_new" => {
          let ctor_index = model.ctors().len();
          let ctor = entry::parse_type_ctor(true, word_span, input, spans, ctor_index)?;
          model.push_ctor(ctor);
        }
        "default" => {
          if state.has_default {
            return Err(syn::Error::new(word_span, Rule::DuplicateEntry("default")));
          }
          let default = entry::parse_type_default(word_span, input, spans)?;
          model.set_default(default);
          state.has_default = true;
        }
        "crate" => {
          if state.has_crate {
            return Err(syn::Error::new(word_span, Rule::DuplicateOption("crate")));
          }
          let _eq: Token![=] = input.parse()?;
          let path = value::parse_mod_path(input)?;
          model.set_crate_path(path);
          state.has_crate = true;
        }
        "view" => {
          if state.has_view {
            return Err(syn::Error::new(word_span, Rule::DuplicateOption("view")));
          }
          let _eq: Token![=] = input.parse()?;
          let view_impl = value::parse_view_impl(input)?;
          model.set_view_impl(view_impl);
          state.has_view = true;
        }
        "debug" => {
          if state.has_debug {
            return Err(syn::Error::new(word_span, Rule::DuplicateOption("debug")));
          }
          let _eq: Token![=] = input.parse()?;
          let out = value::parse_debug_out(input)?;
          model.set_debug(out);
          state.has_debug = true;
        }
        _ => {
          if let Some(refused) = words::is_known_struct_type_refusal(&word) {
            return Err(syn::Error::new(word_span, Rule::NotAtTypeLevel(refused)));
          }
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

fn parse_enum(input: &DeriveInput, data: &DataEnum, spans: &mut SpanMap) -> syn::Result<EnumModel> {
  let mut model = EnumModel::new(input.ident.clone())
    .with_vis(input.vis.clone())
    .with_generics(input.generics.clone());
  let mut state = EnumTypeState::default();

  for attr in &input.attrs {
    if value::path_is_ident_unraw(attr.path(), "view") {
      value::parse_view_args(attr, |stream: ParseStream<'_>| {
        parse_enum_view_list(stream, &mut model, &mut state, spans)
      })?;
    } else if let Some(lines) = value::extract_doc_attr(attr) {
      model.docs_extend(lines);
    } else if let Some(derives) = extract_derive_attr(attr) {
      model.derives_extend(derives);
    } else {
      model.push_item_attr(attr.clone());
    }
  }

  for (index, v) in data.variants.iter().enumerate() {
    let variant_model = variant::parse_variant(index, v, spans)?;
    model.push_variant(variant_model);
  }

  model
    .check()
    .map_err(|err| spans.map_enum_error(&err, &model))?;
  conflict::check_enum(&model, &data.variants, spans)?;

  Ok(model)
}

#[derive(Default)]
struct EnumTypeState {
  has_crate: bool,
  has_view: bool,
  has_debug: bool,
  has_as_str: bool,
  has_display: bool,
  has_from_str: bool,
  has_rename_all: bool,
}

fn parse_enum_view_list(
  input: ParseStream<'_>,
  model: &mut EnumModel,
  state: &mut EnumTypeState,
  spans: &mut SpanMap,
) -> syn::Result<()> {
  while !input.is_empty() {
    let word_ident = input.call(Ident::parse_any)?;
    let word = value::grammar_word(&word_ident);
    let word_span = word_ident.span();

    if let Some(family) = words::variant_family_from_word(&word) {
      variant::parse_variant_family(
        family,
        word_span,
        input,
        model.defaults_mut(),
        spans,
        TargetKey::Item,
        true,
      )?;
    } else {
      match word.as_str() {
        "skip" => {
          entry::parse_enum_skip(input, model.defaults_mut())?;
        }
        "as_str" => {
          if state.has_as_str {
            return Err(syn::Error::new(word_span, Rule::DuplicateEntry("as_str")));
          }
          let spec = entry::parse_as_str(word_span, input, spans)?;
          model.set_as_str(spec);
          state.has_as_str = true;
        }
        "display" => {
          entry::reject_args_or_eq(input, "display")?;
          if state.has_display {
            return Err(syn::Error::new(word_span, Rule::DuplicateOption("display")));
          }
          spans.record_entry(TargetKey::Item, "display", 0, word_span);
          model.set_display(true);
          state.has_display = true;
        }
        "from_str" => {
          if state.has_from_str {
            return Err(syn::Error::new(word_span, Rule::DuplicateEntry("from_str")));
          }
          let spec = entry::parse_from_str(word_span, input, spans)?;
          model.set_parse(spec);
          state.has_from_str = true;
        }
        "rename_all" => {
          if state.has_rename_all {
            return Err(syn::Error::new(
              word_span,
              Rule::DuplicateOption("rename_all"),
            ));
          }
          let _eq: Token![=] = input.parse()?;
          let rule = value::parse_rename_rule(input)?;
          spans.record_entry(TargetKey::Item, "rename_all", 0, word_span);
          model.set_rename_all(rule);
          state.has_rename_all = true;
        }
        "crate" => {
          if state.has_crate {
            return Err(syn::Error::new(word_span, Rule::DuplicateOption("crate")));
          }
          let _eq: Token![=] = input.parse()?;
          let path = value::parse_mod_path(input)?;
          model.set_crate_path(path);
          state.has_crate = true;
        }
        "view" => {
          if state.has_view {
            return Err(syn::Error::new(word_span, Rule::DuplicateOption("view")));
          }
          let _eq: Token![=] = input.parse()?;
          let view_impl = value::parse_view_impl(input)?;
          model.set_view_impl(view_impl);
          state.has_view = true;
        }
        "debug" => {
          if state.has_debug {
            return Err(syn::Error::new(word_span, Rule::DuplicateOption("debug")));
          }
          let _eq: Token![=] = input.parse()?;
          let out = value::parse_debug_out(input)?;
          model.set_debug(out);
          state.has_debug = true;
        }
        "str" => {
          return Err(syn::Error::new(word_span, Rule::NotAtTypeLevel("str")));
        }
        "alias" => {
          return Err(syn::Error::new(word_span, Rule::NotAtTypeLevel("alias")));
        }
        "rename" => {
          return Err(syn::Error::new(word_span, Rule::NotAtTypeLevel("rename")));
        }
        "ctor" => {
          return Err(syn::Error::new(word_span, Rule::NotAtTypeLevel("ctor")));
        }
        _ => {
          if let Some(struct_word) = words::is_struct_only_word(&word) {
            return Err(syn::Error::new(word_span, Rule::WrongItemKind(struct_word)));
          }
          return Err(syn::Error::new(word_span, Rule::UnknownWord(word)));
        }
      }
    }

    value::consume_comma_if_more(input)?;
  }
  Ok(())
}

fn extract_derive_attr(attr: &Attribute) -> Option<Vec<Path>> {
  if !value::path_is_ident_unraw(attr.path(), "derive") {
    return None;
  }
  let paths: Punctuated<Path, Token![,]> =
    attr.parse_args_with(Punctuated::parse_terminated).ok()?;
  Some(paths.into_iter().collect())
}
