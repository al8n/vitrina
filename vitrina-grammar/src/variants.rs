//! The options of `#[variants(...)]` on an enum and of `#[variant(...)]` on its variants.

use proc_macro2::{Ident, Span, TokenStream};
use syn::{
  Attribute, Fields, Generics, Item, ItemEnum, Path, Token, Variant, Visibility, WhereClause,
  braced,
  ext::IdentExt,
  parenthesized,
  parse::{ParseStream, Parser},
  punctuated::Punctuated,
  spanned::Spanned,
};
use vitrina_codegen::{ModelError, Rule, Target, VariantStructSpec, VariantStructs};

use crate::value;

/// Parses the enum `item` under `#[variants(args)]`.
pub(crate) fn parse(args: TokenStream, item: TokenStream) -> syn::Result<VariantStructs> {
  let mut item = parse_enum.parse2(item)?;
  let specs = item
    .variants
    .iter_mut()
    .map(take_spec)
    .collect::<syn::Result<Vec<_>>>()?;
  let mut model = VariantStructs::new(item);
  for (index, spec) in specs.into_iter().enumerate() {
    *model.spec_mut(index) = spec;
  }
  (|input: ParseStream<'_>| parse_enum_options(input, &mut model)).parse2(args)?;
  model
    .check()
    .map_err(|err| syn::Error::new(refusal_span(&err, model.item()), err.rule()))?;
  Ok(model)
}

fn parse_enum(input: ParseStream<'_>) -> syn::Result<ItemEnum> {
  let ahead = input.fork();
  match input.parse::<Item>()? {
    Item::Enum(item) => {
      refuse_variant_visibility(&ahead)?;
      Ok(item)
    }
    Item::Struct(item) => Err(syn::Error::new(
      item.struct_token.span,
      Rule::VariantsOnNonEnum,
    )),
    Item::Union(item) => Err(syn::Error::new(
      item.union_token.span,
      Rule::VariantsOnNonEnum,
    )),
    item => Err(syn::Error::new_spanned(item, Rule::VariantsOnNonEnum)),
  }
}

/// Refuses a visibility before a variant's name in an enum that parses. `Variant` reads one and
/// drops it, so what rustc refuses on the enum as written would pass.
fn refuse_variant_visibility(input: ParseStream<'_>) -> syn::Result<()> {
  input.call(Attribute::parse_outer)?;
  input.parse::<Visibility>()?;
  input.parse::<Token![enum]>()?;
  input.parse::<Ident>()?;
  input.parse::<Generics>()?;
  input.parse::<Option<WhereClause>>()?;
  let variants;
  braced!(variants in input);
  while !variants.is_empty() {
    let ahead = variants.fork();
    ahead.call(Attribute::parse_outer)?;
    let vis: Visibility = ahead.parse()?;
    if !matches!(vis, Visibility::Inherited) {
      return Err(syn::Error::new_spanned(vis, Rule::VisibilityInVariant));
    }
    variants.parse::<Variant>()?;
    value::consume_comma_if_more(&variants)?;
  }
  Ok(())
}

/// Where a refusal of the model falls: the attribute, the visibility or the braces it is about, or
/// the variant's name.
fn refusal_span(err: &ModelError, item: &ItemEnum) -> Span {
  if let Rule::VariantSelfHiddenByParam(param) = err.rule() {
    let raw = param.unraw();
    return item
      .generics
      .type_params()
      .find(|p| p.ident.unraw() == raw)
      .map_or_else(|| param.span(), |p| p.ident.span());
  }
  let Target::Variant(site) = err.site().target() else {
    return item.ident.span();
  };
  let variant = &item.variants[site.index()];
  let token = match (err.rule(), &variant.fields) {
    (Rule::NonExhaustiveVariant, _) => variant
      .attrs
      .iter()
      .find_map(|attr| value::attr_meta_span(&attr.meta, "non_exhaustive")),
    (Rule::EmptyNamedVariant, Fields::Named(fields)) => Some(fields.brace_token.span.join()),
    (Rule::VisibilityInVariant, Fields::Named(fields)) => fields
      .named
      .iter()
      .find(|field| !matches!(field.vis, Visibility::Inherited))
      .map(|field| field.vis.span()),
    (Rule::VariantCfgOnlyParam(field_name, _), Fields::Named(fields)) => fields
      .named
      .iter()
      .find(|field| {
        field
          .ident
          .as_ref()
          .is_some_and(|ident| ident.unraw() == field_name.unraw())
      })
      .and_then(|field| field.ident.as_ref().map(Ident::span)),
    _ => None,
  };
  token.unwrap_or_else(|| variant.ident.span())
}

/// Takes the `#[variant(...)]` attributes off `variant`, and reads their options.
fn take_spec(variant: &mut Variant) -> syn::Result<VariantStructSpec> {
  let (own, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut variant.attrs)
    .into_iter()
    .partition(|attr| value::path_is_ident_unraw(attr.path(), "variant"));
  variant.attrs = kept;
  let mut spec = VariantStructSpec::new();
  for attr in &own {
    if !matches!(variant.fields, Fields::Named(_)) {
      return Err(syn::Error::new(
        attr.path().span(),
        Rule::VariantStructWithoutFields,
      ));
    }
    value::parse_view_args(attr, |input: ParseStream<'_>| {
      parse_variant_options(input, &mut spec)
    })?;
  }
  Ok(spec)
}

fn parse_enum_options(input: ParseStream<'_>, model: &mut VariantStructs) -> syn::Result<()> {
  while !input.is_empty() {
    let word_ident = input.call(Ident::parse_any)?;
    let word = value::grammar_word(&word_ident);
    let word_span = word_ident.span();
    match word.as_str() {
      "prefix" => {
        refuse_repeat(model.prefix().is_some(), "prefix", word_span)?;
        input.parse::<Token![=]>()?;
        model.set_prefix(value::parse_ident(input)?);
      }
      "suffix" => {
        refuse_repeat(model.suffix().is_some(), "suffix", word_span)?;
        input.parse::<Token![=]>()?;
        model.set_suffix(value::parse_ident(input)?);
      }
      "derive" => {
        model.derives_extend(parse_derives(input)?);
      }
      "view" => {
        refuse_repeat(model.view().is_some(), "view", word_span)?;
        model.set_view(parse_view(input)?);
      }
      "crate" => {
        refuse_repeat(model.crate_path().is_some(), "crate", word_span)?;
        input.parse::<Token![=]>()?;
        model.set_crate_path(value::parse_mod_path(input)?);
      }
      "rename" => {
        return Err(syn::Error::new(word_span, Rule::NotAtTypeLevel("rename")));
      }
      _ => return Err(syn::Error::new(word_span, Rule::UnknownWord(word))),
    }
    value::consume_comma_if_more(input)?;
  }
  Ok(())
}

fn parse_variant_options(input: ParseStream<'_>, spec: &mut VariantStructSpec) -> syn::Result<()> {
  while !input.is_empty() {
    let word_ident = input.call(Ident::parse_any)?;
    let word = value::grammar_word(&word_ident);
    let word_span = word_ident.span();
    match word.as_str() {
      "rename" => {
        refuse_repeat(spec.rename().is_some(), "rename", word_span)?;
        input.parse::<Token![=]>()?;
        spec.set_rename(value::parse_ident(input)?);
      }
      "derive" => {
        spec.derives_extend(parse_derives(input)?);
      }
      "view" => {
        refuse_repeat(spec.view().is_some(), "view", word_span)?;
        spec.set_view(parse_view(input)?);
      }
      "prefix" | "suffix" | "crate" => {
        return Err(syn::Error::new(
          word_span,
          format!("`{word}` belongs at enum type level, not on a variant"),
        ));
      }
      _ => return Err(syn::Error::new(word_span, Rule::UnknownWord(word))),
    }
    value::consume_comma_if_more(input)?;
  }
  Ok(())
}

fn refuse_repeat(is_set: bool, option: &'static str, span: Span) -> syn::Result<()> {
  if is_set {
    return Err(syn::Error::new(span, Rule::DuplicateOption(option)));
  }
  Ok(())
}

fn parse_derives(input: ParseStream<'_>) -> syn::Result<Punctuated<Path, Token![,]>> {
  let content;
  parenthesized!(content in input);
  Punctuated::parse_terminated_with(&content, Path::parse_mod_style)
}

/// The tokens of `view(...)`, which the `View` of the struct parses.
fn parse_view(input: ParseStream<'_>) -> syn::Result<TokenStream> {
  let content;
  parenthesized!(content in input);
  content.parse()
}
