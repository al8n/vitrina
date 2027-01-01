//! Enum variant parsing (`#[view(...)]` on variants, plus shared variant family dispatch).

use proc_macro2::{Ident, Span};
use syn::{Fields, Token, Variant, ext::IdentExt, parse::ParseStream};
use vitrina_codegen::{
  IsSpec, Rule, TryUnwrapSpec, UnwrapSpec, VariantFamilies, VariantFamily, VariantModel,
  VariantShape,
};

use crate::{
  entry::{self, EntryCtx},
  spans::{SpanMap, TargetKey},
  value, words,
};

/// Parses one enum `syn::Variant` at `index` into a `VariantModel`.
pub(crate) fn parse_variant(
  index: usize,
  variant: &Variant,
  spans: &mut SpanMap,
) -> syn::Result<VariantModel> {
  spans.push_variant_span(variant.ident.span());
  value::check_attr_values_reserved(&variant.attrs)?;
  if let Some((_, discriminant)) = &variant.discriminant {
    value::check_expr_reserved(discriminant)?;
  }

  // Every shape is kept. Predicates match any of them, and the model refuses `unwrap` and
  // `try_unwrap` on a variant that is not a newtype.
  for field in &variant.fields {
    if let Some(span) = value::first_view_attr_span(&field.attrs) {
      return Err(syn::Error::new(
        span,
        "variant options belong on the enum variant, not on one of its fields",
      ));
    }
    value::check_reserved_vis(&field.vis)?;
    value::check_attr_paths_reserved(&field.attrs)?;
    value::check_attr_values_reserved(&field.attrs)?;
    if let Some((_, default)) = &field.default {
      value::check_expr_reserved(default)?;
    }
  }
  let shape = match &variant.fields {
    Fields::Unit => VariantShape::Unit,
    Fields::Unnamed(fields) => VariantShape::Tuple(
      fields
        .unnamed
        .iter()
        .map(|field| field.ty.clone())
        .collect(),
    ),
    Fields::Named(fields) => VariantShape::Named(
      fields
        .named
        .iter()
        .filter_map(|field| Some((field.ident.clone()?, field.ty.clone())))
        .collect(),
    ),
  };

  let mut model = VariantModel::new(variant.ident.clone()).with_shape(shape);
  let payload_field = match &variant.fields {
    Fields::Unnamed(fields) if fields.unnamed.len() == 1 => fields.unnamed.first(),
    _ => None,
  };
  if let Some(field) = payload_field {
    model.set_payload_deprecation_from_attrs(&field.attrs);
  }
  let mut has_rename = false;
  let mut has_vis = false;
  let mut has_str = false;

  for attr in &variant.attrs {
    if value::path_is_ident_unraw(attr.path(), "view") {
      value::parse_view_args(attr, |input: ParseStream<'_>| {
        parse_variant_view_list(
          input,
          index,
          &mut model,
          &mut has_rename,
          &mut has_vis,
          &mut has_str,
          spans,
        )
      })?;
    } else if let Some(lines) = value::extract_doc_attr(attr) {
      model.docs_extend(lines);
    } else if value::path_is_ident_unraw(attr.path(), "cfg") {
      // Dropped: in derive input, rustc already removed disabled variants and kept only variants
      // whose `#[cfg(...)]` evaluated true.
    } else {
      model.push_attr(attr.clone());
    }
  }

  Ok(model)
}

fn parse_variant_view_list(
  input: ParseStream<'_>,
  variant_index: usize,
  model: &mut VariantModel,
  has_rename: &mut bool,
  has_vis: &mut bool,
  has_str: &mut bool,
  spans: &mut SpanMap,
) -> syn::Result<()> {
  let target = TargetKey::Variant(variant_index);
  while !input.is_empty() {
    let word_ident = input.call(Ident::parse_any)?;
    let word = value::grammar_word(&word_ident);
    let word_span = word_ident.span();

    if let Some((old, new)) = words::renamed_word(&word) {
      return Err(syn::Error::new(word_span, Rule::RenamedWord(old, new)));
    }

    if let Some(family) = words::variant_family_from_word(&word) {
      parse_variant_family(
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
        "vis" => {
          if *has_vis {
            return Err(syn::Error::new(word_span, Rule::DuplicateOption("vis")));
          }
          let _eq: Token![=] = input.parse()?;
          let vis = value::parse_vis(input)?;
          spans.record_entry(target, "vis", 0, word_span);
          model.set_method_vis(vis);
          *has_vis = true;
        }
        "skip" => {
          entry::parse_enum_skip(input, model.families_mut())?;
        }
        "str" => {
          if *has_str {
            return Err(syn::Error::new(word_span, Rule::DuplicateOption("str")));
          }
          let _eq: Token![=] = input.parse()?;
          let lit = value::parse_string(input)?;
          let text = lit.value();
          spans.record_entry(target, "str", 0, word_span);
          spans.record_variant_str(variant_index, text.clone(), lit.span());
          model.set_str(text);
          *has_str = true;
        }
        "alias" => {
          let _eq: Token![=] = input.parse()?;
          let lit = value::parse_string(input)?;
          let text = lit.value();
          let alias_index = model.aliases().len();
          spans.record_entry(target, "alias", alias_index, word_span);
          spans.record_variant_alias(variant_index, text.clone(), lit.span());
          model.push_alias(text);
        }
        "as_str" | "display" | "from_str" | "rename_all" | "crate" | "view" | "debug" => {
          return Err(syn::Error::new(
            word_span,
            format!("`{word}` belongs at enum type level, not on a variant"),
          ));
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

/// Parses one of the 3 enum variant method families (`is`, `unwrap`, `try_unwrap`) and appends it
/// to `families`.
pub(crate) fn parse_variant_family(
  family: VariantFamily,
  word_span: Span,
  input: ParseStream<'_>,
  families: &mut VariantFamilies,
  spans: &mut SpanMap,
  target: TargetKey,
  at_type_level: bool,
) -> syn::Result<()> {
  let word = family.word();
  macro_rules! variant_spec {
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
    VariantFamily::Is => variant_spec!(predicates, push_predicate, IsSpec),
    VariantFamily::Unwrap => variant_spec!(unwraps, push_unwrap, UnwrapSpec),
    VariantFamily::TryUnwrap => variant_spec!(try_unwraps, push_try_unwrap, TryUnwrapSpec),
    _ => unreachable!("`variant_family_from_word` returns only known variant families"),
  }
  Ok(())
}
