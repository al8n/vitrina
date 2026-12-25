//! Parsers for individual entries inside `#[view(...)]`.

use proc_macro2::{Ident, Span};
use syn::{Expr, ExprPath, Token, Type, ext::IdentExt, parenthesized, parse::ParseStream, token};
use vitrina_codegen::{
  AsStrSpec, CommonOptions, Conversion, CtorArg, CtorModel, CtorRole, DefaultConstSpec,
  DefaultFnSpec, DefaultMode, DefaultModel, DefaultSource, Families, Family, FieldDefault,
  FnConversion, FromStrMode, FromStrSpec, Init, MapMethodSpec, MapRow, OptionCollection,
  OptionMapMethodSpec, OptionMapRow, OptionSetMethodSpec, OptionSetRow, OptionVecMethodSpec,
  OptionVecRow, PinnedView, ReplaceSpec, Rule, SetMethodSpec, SetRow, ShapeWord, TakeSpec,
  TryIntoConversion, VariantFamilies, VecMethodSpec, VecShape, ViewSpec,
};

use crate::{
  spans::{SpanMap, TargetKey, table_span_word, vec_span_word},
  value, words,
};

/// Context for recording spans and enforcing type-level vs field/variant-level option rules.
#[derive(Clone, Copy)]
pub(crate) struct EntryCtx {
  pub(crate) target: TargetKey,
  pub(crate) word: &'static str,
  pub(crate) index: usize,
  pub(crate) at_type_level: bool,
}

/// Rejects an unexpected `=` immediately after a word that expects bare form or `(...)`.
pub(crate) fn reject_eq(input: ParseStream<'_>, word: &str) -> syn::Result<()> {
  if input.peek(Token![=]) {
    let eq: Token![=] = input.parse()?;
    return Err(syn::Error::new(
      eq.span,
      format!("unexpected `=` after `{word}`; write `{word}(...)`"),
    ));
  }
  Ok(())
}

/// Rejects an unexpected `=` or `(...)` immediately after a bare-only word.
pub(crate) fn reject_args_or_eq(input: ParseStream<'_>, word: &str) -> syn::Result<()> {
  if input.peek(Token![=]) {
    let eq: Token![=] = input.parse()?;
    return Err(syn::Error::new(
      eq.span,
      format!("`{word}` takes no value; write `{word}` alone"),
    ));
  }
  if input.peek(token::Paren) {
    let content;
    let paren = parenthesized!(content in input);
    return Err(syn::Error::new(
      paren.span.join(),
      format!("`{word}` takes no arguments; write `{word}` alone"),
    ));
  }
  Ok(())
}

/// Recorded spans of options parsed inside one entry, for span-preserving merging of unnamed
/// field entries.
#[derive(Default)]
struct OptionSpans {
  entries: Vec<(&'static str, Span)>,
}

impl OptionSpans {
  fn push(&mut self, opt: &'static str, span: Span) {
    self.entries.push((opt, span));
  }

  fn span_of(&self, opt: &'static str) -> Option<Span> {
    self
      .entries
      .iter()
      .find(|(k, _)| *k == opt)
      .map(|(_, s)| *s)
  }

  fn flush_to(&self, spans: &mut SpanMap, target: TargetKey, word: &'static str, index: usize) {
    for &(opt, span) in &self.entries {
      spans.record_option(target, word, index, opt, span);
    }
  }
}

/// Folds a later unnamed entry's common options into `acc`, reporting the later entry's span on
/// any duplicate single-value option.
fn merge_unnamed_common(
  acc: &mut CommonOptions,
  acc_spans: &mut OptionSpans,
  later: CommonOptions,
  later_spans: &OptionSpans,
  fallback_span: Span,
) -> syn::Result<()> {
  if let Some(rename) = later.rename() {
    if acc.rename().is_some() {
      let span = later_spans.span_of("rename").unwrap_or(fallback_span);
      return Err(syn::Error::new(span, Rule::DuplicateOption("rename")));
    }
    acc.set_rename(rename.clone());
  }
  if let Some(constness) = later.constness() {
    if acc.constness().is_some() {
      let span = later_spans.span_of("const").unwrap_or(fallback_span);
      return Err(syn::Error::new(span, Rule::DuplicateOption("const")));
    }
    acc.set_constness(constness);
  }
  if let Some(vis) = later.vis() {
    if acc.vis().is_some() {
      let span = later_spans.span_of("vis").unwrap_or(fallback_span);
      return Err(syn::Error::new(span, Rule::DuplicateOption("vis")));
    }
    acc.set_vis(vis.clone());
  }
  if let Some(doc) = later.doc() {
    if acc.doc().is_some() {
      let span = later_spans.span_of("doc").unwrap_or(fallback_span);
      return Err(syn::Error::new(span, Rule::DuplicateOption("doc")));
    }
    acc.set_doc(doc.to_owned());
  }
  acc.attrs_extend(later.attrs().iter().cloned());
  acc.bounds_extend(later.bounds().iter().cloned());
  for &(opt, span) in &later_spans.entries {
    acc_spans.push(opt, span);
  }
  Ok(())
}

/// Parses a known common option if `opt_name` matches one; returns `Ok(true)` if handled.
fn try_parse_common_option(
  opt_name: &str,
  opt_span: Span,
  input: ParseStream<'_>,
  common: &mut CommonOptions,
  spans: &mut SpanMap,
  ctx: EntryCtx,
) -> syn::Result<bool> {
  try_parse_common_option_with(
    opt_name,
    opt_span,
    input,
    common,
    ctx.at_type_level,
    |opt, span| {
      spans.record_option(ctx.target, ctx.word, ctx.index, opt, span);
    },
  )
}

fn try_parse_common_option_with(
  opt_name: &str,
  opt_span: Span,
  input: ParseStream<'_>,
  common: &mut CommonOptions,
  at_type_level: bool,
  mut record_opt: impl FnMut(&'static str, Span),
) -> syn::Result<bool> {
  match opt_name {
    "name" => {
      if at_type_level {
        return Err(syn::Error::new(opt_span, Rule::NotAtTypeLevel("name")));
      }
      if common.name().is_some() {
        return Err(syn::Error::new(opt_span, Rule::DuplicateOption("name")));
      }
      if common.rename().is_some() {
        return Err(syn::Error::new(opt_span, Rule::NameAndRename));
      }
      let _eq: Token![=] = input.parse()?;
      let ident = value::parse_ident(input)?;
      record_opt("name", opt_span);
      common.set_name(ident);
      Ok(true)
    }
    "rename" => {
      if at_type_level {
        return Err(syn::Error::new(opt_span, Rule::NotAtTypeLevel("rename")));
      }
      if common.rename().is_some() {
        return Err(syn::Error::new(opt_span, Rule::DuplicateOption("rename")));
      }
      if common.name().is_some() {
        return Err(syn::Error::new(opt_span, Rule::NameAndRename));
      }
      let _eq: Token![=] = input.parse()?;
      let ident = value::parse_ident(input)?;
      record_opt("rename", opt_span);
      common.set_rename(ident);
      Ok(true)
    }
    "const" => {
      if common.constness().is_some() {
        return Err(syn::Error::new(opt_span, Rule::DuplicateOption("const")));
      }
      let flag = value::parse_bool_flag(input)?;
      record_opt("const", opt_span);
      common.set_constness(flag);
      Ok(true)
    }
    "vis" => {
      if common.vis().is_some() {
        return Err(syn::Error::new(opt_span, Rule::DuplicateOption("vis")));
      }
      let _eq: Token![=] = input.parse()?;
      let vis = value::parse_vis(input)?;
      record_opt("vis", opt_span);
      common.set_vis(vis);
      Ok(true)
    }
    "attrs" => {
      let attrs = value::parse_attrs(input)?;
      record_opt("attrs", opt_span);
      common.attrs_extend(attrs);
      Ok(true)
    }
    "bound" => {
      let _eq: Token![=] = input.parse()?;
      let bounds = value::parse_bounds(input)?;
      record_opt("bound", opt_span);
      common.bounds_extend(bounds);
      Ok(true)
    }
    "doc" => {
      if at_type_level {
        return Err(syn::Error::new(opt_span, Rule::NotAtTypeLevel("doc")));
      }
      if common.doc().is_some() {
        return Err(syn::Error::new(opt_span, Rule::DuplicateOption("doc")));
      }
      let _eq: Token![=] = input.parse()?;
      let lit = value::parse_string(input)?;
      record_opt("doc", opt_span);
      common.set_doc(lit.value());
      Ok(true)
    }
    _ => Ok(false),
  }
}

/// Maps an unhandled option name inside an entry to `NotAtTypeLevel`, `OptionNotAllowed`, or
/// `UnknownWord`.
fn unexpected_entry_option(opt_name: &str, opt_span: Span, at_type_level: bool) -> syn::Error {
  if at_type_level {
    match opt_name {
      "name" => return syn::Error::new(opt_span, Rule::NotAtTypeLevel("name")),
      "rename" => return syn::Error::new(opt_span, Rule::NotAtTypeLevel("rename")),
      "type" => return syn::Error::new(opt_span, Rule::NotAtTypeLevel("type")),
      "fn" => return syn::Error::new(opt_span, Rule::NotAtTypeLevel("fn")),
      "doc" => return syn::Error::new(opt_span, Rule::NotAtTypeLevel("doc")),
      "error" => return syn::Error::new(opt_span, Rule::NotAtTypeLevel("error")),
      "ctor" => return syn::Error::new(opt_span, Rule::NotAtTypeLevel("ctor")),
      "try" => return syn::Error::new(opt_span, Rule::NotAtTypeLevel("try")),
      _ => {}
    }
  }
  match opt_name {
    "by" => syn::Error::new(opt_span, Rule::OptionNotAllowed("by")),
    "type" => syn::Error::new(opt_span, Rule::OptionNotAllowed("type")),
    "fn" => syn::Error::new(opt_span, Rule::OptionNotAllowed("fn")),
    "into" => syn::Error::new(opt_span, Rule::OptionNotAllowed("into")),
    "try_into" => syn::Error::new(opt_span, Rule::OptionNotAllowed("try_into")),
    "try" => syn::Error::new(opt_span, Rule::OptionNotAllowed("try")),
    "error" => syn::Error::new(opt_span, Rule::OptionNotAllowed("error")),
    "ctor" => syn::Error::new(opt_span, Rule::OptionNotAllowed("ctor")),
    "arg" => syn::Error::new(opt_span, Rule::OptionNotAllowed("arg")),
    "args" => syn::Error::new(opt_span, Rule::OptionNotAllowed("args")),
    "init" => syn::Error::new(opt_span, Rule::OptionNotAllowed("init")),
    "item" => syn::Error::new(opt_span, Rule::OptionNotAllowed("item")),
    "path" => syn::Error::new(opt_span, Rule::OptionNotAllowed("path")),
    "value" => syn::Error::new(opt_span, Rule::OptionNotAllowed("value")),
    "new" => syn::Error::new(opt_span, Rule::OptionNotAllowed("new")),
    "fields" => syn::Error::new(opt_span, Rule::OptionNotAllowed("fields")),
    "strict" => syn::Error::new(opt_span, Rule::OptionNotAllowed("strict")),
    "ignore_case" => syn::Error::new(opt_span, Rule::OptionNotAllowed("ignore_case")),
    "trim" => syn::Error::new(opt_span, Rule::OptionNotAllowed("trim")),
    "try_from" => syn::Error::new(opt_span, Rule::OptionNotAllowed("try_from")),
    _ => syn::Error::new(opt_span, Rule::UnknownWord(opt_name.to_owned())),
  }
}

/// Parses an entry that takes only the common options (`into`, `clear`, `update`, `maybe_set`,
/// `maybe_with`, `without`, `take`, `replace`, `toggle`, `set_if`, `with_if`, `is`, `unwrap`,
/// `try_unwrap`).
pub(crate) fn parse_common_only_entry(
  input: ParseStream<'_>,
  spans: &mut SpanMap,
  ctx: EntryCtx,
) -> syn::Result<CommonOptions> {
  reject_eq(input, ctx.word)?;
  let mut common = CommonOptions::new();
  if input.peek(token::Paren) {
    let content;
    let _paren = parenthesized!(content in input);
    while !content.is_empty() {
      let opt_ident = content.call(Ident::parse_any)?;
      let opt_name = value::grammar_word(&opt_ident);
      let opt_span = opt_ident.span();
      if !try_parse_common_option(&opt_name, opt_span, &content, &mut common, spans, ctx)? {
        return Err(unexpected_entry_option(
          &opt_name,
          opt_span,
          ctx.at_type_level,
        ));
      }
      value::consume_comma_if_more(&content)?;
    }
  }
  if !ctx.at_type_level && common.name().is_none() {
    spans.mark_unnamed(ctx.target, ctx.word, ctx.index);
  }
  Ok(common)
}

/// Parsed, unvalidated options of a single view-role entry (`get`, `mut`, `ref`, `ref_mut`).
///
/// Unnamed field entries can be merged through [`PendingViewRole`] before checking that `fn` has a
/// matching `type`. Named and type-level entries validate immediately.
pub(crate) struct RawViewRole {
  word_span: Span,
  common: CommonOptions,
  option_spans: OptionSpans,
  by: Option<(ViewSpec, Span)>,
  ty: Option<(Type, Span)>,
  func: Option<(ExprPath, Span)>,
}

impl RawViewRole {
  /// Parses a single view-role entry without yet enforcing cross-option dependencies (`fn` without
  /// `type`).
  pub(crate) fn parse(
    word: &'static str,
    word_span: Span,
    input: ParseStream<'_>,
    at_type_level: bool,
  ) -> syn::Result<Self> {
    reject_eq(input, word)?;
    let mut common = CommonOptions::new();
    let mut option_spans = OptionSpans::default();
    let mut by: Option<(ViewSpec, Span)> = None;
    let mut ty: Option<(Type, Span)> = None;
    let mut func: Option<(ExprPath, Span)> = None;

    if input.peek(token::Paren) {
      let content;
      let _paren = parenthesized!(content in input);
      while !content.is_empty() {
        let opt_ident = content.call(Ident::parse_any)?;
        let opt_name = value::grammar_word(&opt_ident);
        let opt_span = opt_ident.span();
        if try_parse_common_option_with(
          &opt_name,
          opt_span,
          &content,
          &mut common,
          at_type_level,
          |opt, span| option_spans.push(opt, span),
        )? {
          value::consume_comma_if_more(&content)?;
          continue;
        }
        match opt_name.as_str() {
          "by" => {
            if by.is_some() {
              return Err(syn::Error::new(opt_span, Rule::DuplicateOption("by")));
            }
            if ty.is_some() || func.is_some() {
              return Err(syn::Error::new(
                opt_span,
                "`by` cannot be combined with `type` or `fn`",
              ));
            }
            let _eq: Token![=] = content.parse()?;
            let spec = value::parse_view_by(&content)?;
            option_spans.push("by", opt_span);
            by = Some((spec, opt_span));
          }
          "type" => {
            if at_type_level {
              return Err(syn::Error::new(opt_span, Rule::NotAtTypeLevel("type")));
            }
            if ty.is_some() {
              return Err(syn::Error::new(opt_span, Rule::DuplicateOption("type")));
            }
            if by.is_some() {
              return Err(syn::Error::new(
                opt_span,
                "`type` cannot be combined with `by`",
              ));
            }
            let _eq: Token![=] = content.parse()?;
            let parsed_ty = value::parse_type(&content)?;
            option_spans.push("type", opt_span);
            ty = Some((parsed_ty, opt_span));
          }
          "fn" => {
            if at_type_level {
              return Err(syn::Error::new(opt_span, Rule::NotAtTypeLevel("fn")));
            }
            if func.is_some() {
              return Err(syn::Error::new(opt_span, Rule::DuplicateOption("fn")));
            }
            if by.is_some() {
              return Err(syn::Error::new(
                opt_span,
                "`fn` cannot be combined with `by`",
              ));
            }
            let _eq: Token![=] = content.parse()?;
            let parsed_fn = value::parse_expr_path(&content)?;
            option_spans.push("fn", opt_span);
            func = Some((parsed_fn, opt_span));
          }
          _ => {
            return Err(unexpected_entry_option(&opt_name, opt_span, at_type_level));
          }
        }
        value::consume_comma_if_more(&content)?;
      }
    }

    Ok(Self {
      word_span,
      common,
      option_spans,
      by,
      ty,
      func,
    })
  }

  /// Returns whether this entry declares a named extra method (`name = …`).
  pub(crate) fn is_named(&self) -> bool {
    self.common.name().is_some()
  }

  /// Validates the collected view options and records the entry and option spans under `ctx`.
  pub(crate) fn into_spec(
    self,
    spans: &mut SpanMap,
    ctx: EntryCtx,
  ) -> syn::Result<(CommonOptions, Option<ViewSpec>)> {
    let view = match (self.by, self.ty, self.func) {
      (Some((spec, _)), None, None) => Some(spec),
      (None, Some((ret_ty, _)), None) => Some(ViewSpec::TraitAs(ret_ty)),
      (None, Some((ret_ty, _)), Some((fn_path, _))) => {
        Some(ViewSpec::Pinned(PinnedView::new(ret_ty, fn_path)))
      }
      (None, None, Some((_, fn_span))) => {
        return Err(syn::Error::new(fn_span, Rule::FnWithoutType));
      }
      (None, None, None) => None,
      _ => unreachable!("`by` conflict checked while parsing and merging options"),
    };
    spans.record_entry(ctx.target, ctx.word, ctx.index, self.word_span);
    self
      .option_spans
      .flush_to(spans, ctx.target, ctx.word, ctx.index);
    if !ctx.at_type_level && self.common.name().is_none() {
      spans.mark_unnamed(ctx.target, ctx.word, ctx.index);
    }
    Ok((self.common, view))
  }
}

/// Accumulator folding unnamed field-level entries of one view role in declaration order before
/// validating combined options.
pub(crate) struct PendingViewRole {
  raw: RawViewRole,
}

impl PendingViewRole {
  /// Starts an accumulator from the first unnamed entry.
  pub(crate) fn new(first: RawViewRole) -> Self {
    Self { raw: first }
  }

  /// Merges a later unnamed entry of the same family into `self`.
  pub(crate) fn merge(&mut self, later: RawViewRole) -> syn::Result<()> {
    merge_unnamed_common(
      &mut self.raw.common,
      &mut self.raw.option_spans,
      later.common,
      &later.option_spans,
      later.word_span,
    )?;
    if let Some((spec, span)) = later.by {
      if self.raw.by.is_some() {
        return Err(syn::Error::new(span, Rule::DuplicateOption("by")));
      }
      if self.raw.ty.is_some() || self.raw.func.is_some() {
        return Err(syn::Error::new(
          span,
          "`by` cannot be combined with `type` or `fn`",
        ));
      }
      self.raw.by = Some((spec, span));
    }
    if let Some((ty, span)) = later.ty {
      if self.raw.ty.is_some() {
        return Err(syn::Error::new(span, Rule::DuplicateOption("type")));
      }
      if self.raw.by.is_some() {
        return Err(syn::Error::new(span, "`type` cannot be combined with `by`"));
      }
      self.raw.ty = Some((ty, span));
    }
    if let Some((func, span)) = later.func {
      if self.raw.func.is_some() {
        return Err(syn::Error::new(span, Rule::DuplicateOption("fn")));
      }
      if self.raw.by.is_some() {
        return Err(syn::Error::new(span, "`fn` cannot be combined with `by`"));
      }
      self.raw.func = Some((func, span));
    }
    Ok(())
  }

  /// Validates the merged unnamed entry and records its spans under `ctx`.
  pub(crate) fn finalize(
    self,
    spans: &mut SpanMap,
    ctx: EntryCtx,
  ) -> syn::Result<(CommonOptions, Option<ViewSpec>)> {
    self.raw.into_spec(spans, ctx)
  }
}

/// Parses and immediately validates a single view-role entry (`get`, `mut`, `ref`, `ref_mut`).
pub(crate) fn parse_view_role_entry(
  word_span: Span,
  input: ParseStream<'_>,
  spans: &mut SpanMap,
  ctx: EntryCtx,
) -> syn::Result<(CommonOptions, Option<ViewSpec>)> {
  RawViewRole::parse(ctx.word, word_span, input, ctx.at_type_level)?.into_spec(spans, ctx)
}

/// Parsed, unvalidated options of a single `set` or `with` entry, which does not take `chain`.
pub(crate) struct RawSetter {
  word_span: Span,
  common: CommonOptions,
  option_spans: OptionSpans,
  into: Option<(bool, Span)>,
  try_into: Option<(bool, Span)>,
  ty: Option<(Type, Span)>,
  func: Option<(ExprPath, Span)>,
  fallible: Option<(bool, Span)>,
  error: Option<(Type, Span)>,
}

impl RawSetter {
  /// Parses a single `set`/`with` entry without yet enforcing cross-option dependencies (`type` or
  /// `try` without `fn`, `error` without `try`/`try_into`).
  pub(crate) fn parse(
    word: &'static str,
    word_span: Span,
    input: ParseStream<'_>,
    at_type_level: bool,
  ) -> syn::Result<Self> {
    reject_eq(input, word)?;
    let mut common = CommonOptions::new();
    let mut option_spans = OptionSpans::default();
    let mut into: Option<(bool, Span)> = None;
    let mut try_into: Option<(bool, Span)> = None;
    let mut ty: Option<(Type, Span)> = None;
    let mut func: Option<(ExprPath, Span)> = None;
    let mut fallible: Option<(bool, Span)> = None;
    let mut error: Option<(Type, Span)> = None;

    if input.peek(token::Paren) {
      let content;
      let _paren = parenthesized!(content in input);
      while !content.is_empty() {
        let opt_ident = content.call(Ident::parse_any)?;
        let opt_name = value::grammar_word(&opt_ident);
        let opt_span = opt_ident.span();
        if try_parse_common_option_with(
          &opt_name,
          opt_span,
          &content,
          &mut common,
          at_type_level,
          |opt, span| option_spans.push(opt, span),
        )? {
          value::consume_comma_if_more(&content)?;
          continue;
        }
        match opt_name.as_str() {
          "into" => {
            if into.is_some() {
              return Err(syn::Error::new(opt_span, Rule::DuplicateOption("into")));
            }
            let flag = value::parse_bool_flag(&content)?;
            option_spans.push("into", opt_span);
            into = Some((flag, opt_span));
          }
          "try_into" => {
            if try_into.is_some() {
              return Err(syn::Error::new(opt_span, Rule::DuplicateOption("try_into")));
            }
            let flag = value::parse_bool_flag(&content)?;
            option_spans.push("try_into", opt_span);
            try_into = Some((flag, opt_span));
          }
          "type" => {
            if at_type_level {
              return Err(syn::Error::new(opt_span, Rule::NotAtTypeLevel("type")));
            }
            if ty.is_some() {
              return Err(syn::Error::new(opt_span, Rule::DuplicateOption("type")));
            }
            let _eq: Token![=] = content.parse()?;
            let parsed_ty = value::parse_type(&content)?;
            option_spans.push("type", opt_span);
            ty = Some((parsed_ty, opt_span));
          }
          "fn" => {
            if at_type_level {
              return Err(syn::Error::new(opt_span, Rule::NotAtTypeLevel("fn")));
            }
            if func.is_some() {
              return Err(syn::Error::new(opt_span, Rule::DuplicateOption("fn")));
            }
            let _eq: Token![=] = content.parse()?;
            let parsed_fn = value::parse_expr_path(&content)?;
            option_spans.push("fn", opt_span);
            func = Some((parsed_fn, opt_span));
          }
          "try" => {
            if at_type_level {
              return Err(syn::Error::new(opt_span, Rule::NotAtTypeLevel("try")));
            }
            if fallible.is_some() {
              return Err(syn::Error::new(opt_span, Rule::DuplicateOption("try")));
            }
            let flag = value::parse_bool_flag(&content)?;
            option_spans.push("try", opt_span);
            fallible = Some((flag, opt_span));
          }
          "error" => {
            if at_type_level {
              return Err(syn::Error::new(opt_span, Rule::NotAtTypeLevel("error")));
            }
            if error.is_some() {
              return Err(syn::Error::new(opt_span, Rule::DuplicateOption("error")));
            }
            let _eq: Token![=] = content.parse()?;
            let err_ty = value::parse_type(&content)?;
            option_spans.push("error", opt_span);
            error = Some((err_ty, opt_span));
          }
          _ => {
            return Err(unexpected_entry_option(&opt_name, opt_span, at_type_level));
          }
        }
        value::consume_comma_if_more(&content)?;
      }
    }

    Ok(Self {
      word_span,
      common,
      option_spans,
      into,
      try_into,
      ty,
      func,
      fallible,
      error,
    })
  }

  /// Returns whether this entry declares a named extra method (`name = …`).
  pub(crate) fn is_named(&self) -> bool {
    self.common.name().is_some()
  }

  fn first_fn_part_span(&self) -> Option<Span> {
    self
      .func
      .as_ref()
      .map(|(_, s)| *s)
      .or_else(|| self.ty.as_ref().map(|(_, s)| *s))
      .or_else(|| self.fallible.map(|(_, s)| s))
  }

  /// Validates the collected conversion options and records the entry and option spans under `ctx`.
  pub(crate) fn into_spec(
    self,
    spans: &mut SpanMap,
    ctx: EntryCtx,
  ) -> syn::Result<(CommonOptions, Option<Conversion>)> {
    let fn_part_span = self.first_fn_part_span();
    if let (Some(_), Some((_, try_into_span))) = (self.into, self.try_into) {
      return Err(syn::Error::new(
        try_into_span,
        "`into` and `try_into` cannot both be set in one entry",
      ));
    }
    if self.into.is_some() {
      if let Some(conflict_span) = fn_part_span {
        return Err(syn::Error::new(
          conflict_span,
          "`into` cannot be combined with `fn`, `type`, or `try`",
        ));
      }
    }
    if self.try_into.is_some() {
      if let Some(conflict_span) = fn_part_span {
        return Err(syn::Error::new(
          conflict_span,
          "`try_into` cannot be combined with `fn`, `type`, or `try`",
        ));
      }
    }

    let conversion = if let Some((flag, _)) = self.into {
      if let Some((_, err_span)) = self.error {
        return Err(syn::Error::new(err_span, Rule::ErrorWithoutTry));
      }
      Some(if flag {
        Conversion::Into
      } else {
        Conversion::None
      })
    } else if let Some((flag, _)) = self.try_into {
      if flag {
        let mut conv = TryIntoConversion::new();
        if let Some((err_ty, _)) = self.error {
          conv.set_error(err_ty);
        }
        Some(Conversion::from(conv))
      } else {
        if let Some((_, err_span)) = self.error {
          return Err(syn::Error::new(err_span, Rule::ErrorWithoutTry));
        }
        Some(Conversion::None)
      }
    } else if let Some((fn_path, _)) = self.func {
      let mut conv = FnConversion::new(fn_path);
      if let Some((param_ty, _)) = self.ty {
        conv.set_ty(param_ty);
      }
      let is_try = self.fallible.is_some_and(|(b, _)| b);
      conv.set_fallible(is_try);
      if is_try {
        match self.error {
          Some((err_ty, _)) => {
            conv.set_error(err_ty);
          }
          None => {
            let try_span = self
              .fallible
              .map(|(_, s)| s)
              .unwrap_or_else(Span::call_site);
            return Err(syn::Error::new(try_span, Rule::TryWithoutError));
          }
        }
      } else if let Some((_, err_span)) = self.error {
        return Err(syn::Error::new(err_span, Rule::ErrorWithoutTry));
      }
      Some(Conversion::from(conv))
    } else {
      if let Some((_, ty_span)) = self.ty {
        return Err(syn::Error::new(ty_span, Rule::TypeWithoutFn));
      }
      if let Some((_, try_span)) = self.fallible {
        return Err(syn::Error::new(
          try_span,
          "`try` on `set` or `with` needs `fn`, the conversion function",
        ));
      }
      if let Some((_, err_span)) = self.error {
        return Err(syn::Error::new(err_span, Rule::ErrorWithoutTry));
      }
      None
    };

    spans.record_entry(ctx.target, ctx.word, ctx.index, self.word_span);
    self
      .option_spans
      .flush_to(spans, ctx.target, ctx.word, ctx.index);
    if !ctx.at_type_level && self.common.name().is_none() {
      spans.mark_unnamed(ctx.target, ctx.word, ctx.index);
    }
    Ok((self.common, conversion))
  }
}

/// Accumulator folding unnamed field-level `set` or `with` entries in declaration order before
/// validating combined conversion options.
pub(crate) struct PendingSetter {
  raw: RawSetter,
}

impl PendingSetter {
  /// Starts an accumulator from the first unnamed entry.
  pub(crate) fn new(first: RawSetter) -> Self {
    Self { raw: first }
  }

  /// Merges a later unnamed entry of the same family into `self`.
  pub(crate) fn merge(&mut self, later: RawSetter) -> syn::Result<()> {
    merge_unnamed_common(
      &mut self.raw.common,
      &mut self.raw.option_spans,
      later.common,
      &later.option_spans,
      later.word_span,
    )?;
    if let Some((flag, span)) = later.into {
      if self.raw.into.is_some() {
        return Err(syn::Error::new(span, Rule::DuplicateOption("into")));
      }
      if self.raw.try_into.is_some() {
        return Err(syn::Error::new(
          span,
          "`into` and `try_into` cannot both be set in one entry",
        ));
      }
      if self.raw.first_fn_part_span().is_some() {
        return Err(syn::Error::new(
          span,
          "`into` cannot be combined with `fn`, `type`, or `try`",
        ));
      }
      self.raw.into = Some((flag, span));
    }
    if let Some((flag, span)) = later.try_into {
      if self.raw.try_into.is_some() {
        return Err(syn::Error::new(span, Rule::DuplicateOption("try_into")));
      }
      if self.raw.into.is_some() {
        return Err(syn::Error::new(
          span,
          "`into` and `try_into` cannot both be set in one entry",
        ));
      }
      if self.raw.first_fn_part_span().is_some() {
        return Err(syn::Error::new(
          span,
          "`try_into` cannot be combined with `fn`, `type`, or `try`",
        ));
      }
      self.raw.try_into = Some((flag, span));
    }
    if let Some((ty, span)) = later.ty {
      if self.raw.ty.is_some() {
        return Err(syn::Error::new(span, Rule::DuplicateOption("type")));
      }
      if self.raw.into.is_some() {
        return Err(syn::Error::new(
          span,
          "`into` cannot be combined with `fn`, `type`, or `try`",
        ));
      }
      if self.raw.try_into.is_some() {
        return Err(syn::Error::new(
          span,
          "`try_into` cannot be combined with `fn`, `type`, or `try`",
        ));
      }
      self.raw.ty = Some((ty, span));
    }
    if let Some((func, span)) = later.func {
      if self.raw.func.is_some() {
        return Err(syn::Error::new(span, Rule::DuplicateOption("fn")));
      }
      if self.raw.into.is_some() {
        return Err(syn::Error::new(
          span,
          "`into` cannot be combined with `fn`, `type`, or `try`",
        ));
      }
      if self.raw.try_into.is_some() {
        return Err(syn::Error::new(
          span,
          "`try_into` cannot be combined with `fn`, `type`, or `try`",
        ));
      }
      self.raw.func = Some((func, span));
    }
    if let Some((flag, span)) = later.fallible {
      if self.raw.fallible.is_some() {
        return Err(syn::Error::new(span, Rule::DuplicateOption("try")));
      }
      if self.raw.into.is_some() {
        return Err(syn::Error::new(
          span,
          "`into` cannot be combined with `fn`, `type`, or `try`",
        ));
      }
      if self.raw.try_into.is_some() {
        return Err(syn::Error::new(
          span,
          "`try_into` cannot be combined with `fn`, `type`, or `try`",
        ));
      }
      self.raw.fallible = Some((flag, span));
    }
    if let Some((err_ty, span)) = later.error {
      if self.raw.error.is_some() {
        return Err(syn::Error::new(span, Rule::DuplicateOption("error")));
      }
      self.raw.error = Some((err_ty, span));
    }
    Ok(())
  }

  /// Validates the merged unnamed entry and records its spans under `ctx`.
  pub(crate) fn finalize(
    self,
    spans: &mut SpanMap,
    ctx: EntryCtx,
  ) -> syn::Result<(CommonOptions, Option<Conversion>)> {
    self.raw.into_spec(spans, ctx)
  }
}

/// Parses and immediately validates a single `set` or `with` entry, which does not take `chain`.
pub(crate) fn parse_setter_entry(
  word_span: Span,
  input: ParseStream<'_>,
  spans: &mut SpanMap,
  ctx: EntryCtx,
) -> syn::Result<(CommonOptions, Option<Conversion>)> {
  RawSetter::parse(ctx.word, word_span, input, ctx.at_type_level)?.into_spec(spans, ctx)
}

/// Parses a type-level `new` or `try_new` constructor declaration.
pub(crate) fn parse_type_ctor(
  is_try_new: bool,
  word_span: Span,
  input: ParseStream<'_>,
  spans: &mut SpanMap,
  ctor_index: usize,
) -> syn::Result<CtorModel> {
  let word = if is_try_new { "try_new" } else { "new" };
  reject_eq(input, word)?;
  // `vitrina-codegen`'s `StructModel::check()` indexes every constructor under `"new"`.
  spans.record_entry(TargetKey::Item, "new", ctor_index, word_span);

  let mut name: Option<Ident> = None;
  let mut common = CommonOptions::new();
  let mut error: Option<Type> = None;
  let mut args: Option<Vec<CtorArg>> = None;

  if input.peek(token::Paren) {
    let content;
    let _paren = parenthesized!(content in input);
    let ctx = EntryCtx {
      target: TargetKey::Item,
      word: "new",
      index: ctor_index,
      at_type_level: false,
    };
    while !content.is_empty() {
      let opt_ident = content.call(Ident::parse_any)?;
      let opt_name = value::grammar_word(&opt_ident);
      let opt_span = opt_ident.span();
      match opt_name.as_str() {
        "name" => {
          if name.is_some() {
            return Err(syn::Error::new(opt_span, Rule::DuplicateOption("name")));
          }
          let _eq: Token![=] = content.parse()?;
          let parsed = value::parse_ident(&content)?;
          spans.record_option(TargetKey::Item, "new", ctor_index, "name", opt_span);
          name = Some(parsed);
        }
        "rename" => {
          return Err(syn::Error::new(opt_span, Rule::OptionNotAllowed("rename")));
        }
        "error" => {
          if !is_try_new {
            return Err(syn::Error::new(opt_span, Rule::OptionNotAllowed("error")));
          }
          if error.is_some() {
            return Err(syn::Error::new(opt_span, Rule::DuplicateOption("error")));
          }
          let _eq: Token![=] = content.parse()?;
          let err_ty = value::parse_type(&content)?;
          spans.record_option(TargetKey::Item, "new", ctor_index, "error", opt_span);
          error = Some(err_ty);
        }
        "args" => {
          if args.is_some() {
            return Err(syn::Error::new(opt_span, Rule::DuplicateOption("args")));
          }
          let parsed_args = parse_ctor_args(&content)?;
          spans.record_option(TargetKey::Item, "new", ctor_index, "args", opt_span);
          args = Some(parsed_args);
        }
        _ => {
          if !try_parse_common_option(&opt_name, opt_span, &content, &mut common, spans, ctx)? {
            return Err(unexpected_entry_option(&opt_name, opt_span, false));
          }
        }
      }
      value::consume_comma_if_more(&content)?;
    }
  }

  if is_try_new && error.is_none() {
    return Err(syn::Error::new(word_span, Rule::TryNewWithoutError));
  }

  let ctor_name = name.unwrap_or_else(|| Ident::new(word, word_span));
  let mut ctor = CtorModel::new(ctor_name).with_common(common);
  if let Some(err_ty) = error {
    ctor.set_error(err_ty);
  }
  if let Some(extra_args) = args {
    ctor.set_args(extra_args);
  }
  Ok(ctor)
}

fn parse_ctor_args(input: ParseStream<'_>) -> syn::Result<Vec<CtorArg>> {
  let content;
  let paren = parenthesized!(content in input);
  let mut args = Vec::new();
  while !content.is_empty() {
    let ident = value::parse_ident(&content)?;
    let _colon: Token![:] = content.parse()?;
    let ty = value::parse_type(&content)?;
    args.push(CtorArg::new(ident, ty));
    value::consume_comma_if_more(&content)?;
  }
  if args.is_empty() {
    return Err(syn::Error::new(
      paren.span.join(),
      "expected at least one `name: Type` argument inside `args(...)`",
    ));
  }
  Ok(args)
}

/// Parses a field-level `new(...)` constructor role entry.
pub(crate) fn parse_field_ctor_role(
  word_span: Span,
  input: ParseStream<'_>,
  spans: &mut SpanMap,
  field_index: usize,
  role_index: usize,
) -> syn::Result<CtorRole> {
  reject_eq(input, "new")?;
  let target = TargetKey::Field(field_index);
  spans.record_entry(target, "new", role_index, word_span);

  if !input.peek(token::Paren) {
    return Err(syn::Error::new(
      word_span,
      "expected `new(...)` with options such as `arg`, `init`, `into`, or `ctor = ...`",
    ));
  }
  let content;
  let paren = parenthesized!(content in input);
  if content.is_empty() {
    return Err(syn::Error::new(
      paren.span.join(),
      "expected at least one option inside `new(...)`",
    ));
  }

  let mut ctor: Option<Ident> = None;
  let mut arg: Option<(bool, Span)> = None;
  let mut init: Option<(Init, Span)> = None;
  let mut into: Option<(bool, Span)> = None;
  let mut ty: Option<(Type, Span)> = None;
  let mut func: Option<(ExprPath, Span)> = None;
  let mut fallible: Option<(bool, Span)> = None;

  while !content.is_empty() {
    let opt_ident = content.call(Ident::parse_any)?;
    let opt_name = value::grammar_word(&opt_ident);
    let opt_span = opt_ident.span();
    match opt_name.as_str() {
      "ctor" => {
        if ctor.is_some() {
          return Err(syn::Error::new(opt_span, Rule::DuplicateOption("ctor")));
        }
        let _eq: Token![=] = content.parse()?;
        let parsed = value::parse_ident(&content)?;
        spans.record_option(target, "new", role_index, "ctor", opt_span);
        ctor = Some(parsed);
      }
      "arg" => {
        if arg.is_some() {
          return Err(syn::Error::new(opt_span, Rule::DuplicateOption("arg")));
        }
        let flag = value::parse_bool_flag(&content)?;
        spans.record_option(target, "new", role_index, "arg", opt_span);
        arg = Some((flag, opt_span));
      }
      "init" => {
        if init.is_some() {
          return Err(syn::Error::new(opt_span, Rule::DuplicateOption("init")));
        }
        let parsed = parse_init(&content, opt_span)?;
        spans.record_option(target, "new", role_index, "init", opt_span);
        init = Some((parsed, opt_span));
      }
      "into" => {
        if into.is_some() {
          return Err(syn::Error::new(opt_span, Rule::DuplicateOption("into")));
        }
        let flag = value::parse_bool_flag(&content)?;
        spans.record_option(target, "new", role_index, "into", opt_span);
        into = Some((flag, opt_span));
      }
      "try_into" => {
        return Err(syn::Error::new(opt_span, Rule::TryIntoInCtorRole));
      }
      "type" => {
        if ty.is_some() {
          return Err(syn::Error::new(opt_span, Rule::DuplicateOption("type")));
        }
        let _eq: Token![=] = content.parse()?;
        let parsed = value::parse_type(&content)?;
        spans.record_option(target, "new", role_index, "type", opt_span);
        ty = Some((parsed, opt_span));
      }
      "fn" => {
        if func.is_some() {
          return Err(syn::Error::new(opt_span, Rule::DuplicateOption("fn")));
        }
        let _eq: Token![=] = content.parse()?;
        let parsed = value::parse_expr_path(&content)?;
        spans.record_option(target, "new", role_index, "fn", opt_span);
        func = Some((parsed, opt_span));
      }
      "try" => {
        if fallible.is_some() {
          return Err(syn::Error::new(opt_span, Rule::DuplicateOption("try")));
        }
        let flag = value::parse_bool_flag(&content)?;
        spans.record_option(target, "new", role_index, "try", opt_span);
        fallible = Some((flag, opt_span));
      }
      "error" => {
        return Err(syn::Error::new(opt_span, Rule::OptionNotAllowed("error")));
      }
      _ => return Err(unexpected_entry_option(&opt_name, opt_span, false)),
    }
    value::consume_comma_if_more(&content)?;
  }

  let has_fn_part = func.is_some() || ty.is_some() || fallible.is_some();
  if into.is_some() && has_fn_part {
    let conflict_span = func
      .as_ref()
      .map(|(_, s)| *s)
      .or_else(|| ty.as_ref().map(|(_, s)| *s))
      .or_else(|| fallible.map(|(_, s)| s))
      .unwrap_or(word_span);
    return Err(syn::Error::new(
      conflict_span,
      "`into` cannot be combined with `fn`, `type`, or `try`",
    ));
  }

  let conversion = if let Some((flag, _)) = into {
    if flag {
      Conversion::Into
    } else {
      Conversion::None
    }
  } else if let Some((fn_path, _)) = func {
    let mut conv = FnConversion::new(fn_path);
    if let Some((param_ty, _)) = ty {
      conv.set_ty(param_ty);
    }
    if let Some((is_try, _)) = fallible {
      conv.set_fallible(is_try);
    }
    Conversion::from(conv)
  } else {
    if let Some((_, ty_span)) = ty {
      return Err(syn::Error::new(ty_span, Rule::TypeWithoutFn));
    }
    if let Some((_, try_span)) = fallible {
      return Err(syn::Error::new(
        try_span,
        "`try` in `new(...)` needs `fn`, the conversion function",
      ));
    }
    Conversion::None
  };

  let mut role = CtorRole::new().with_conversion(conversion);
  if let Some(ctor_name) = ctor {
    role.set_ctor(ctor_name);
  }
  if let Some((is_arg, _)) = arg {
    role.set_arg(is_arg);
  }
  if let Some((init_val, _)) = init {
    role.set_init(init_val);
  }
  Ok(role)
}

fn parse_init(input: ParseStream<'_>, init_span: Span) -> syn::Result<Init> {
  if input.peek(Token![=]) {
    let _eq: Token![=] = input.parse()?;
    let path = value::parse_expr_path(input)?;
    Ok(Init::Path(path))
  } else if input.peek(token::Paren) {
    let content;
    let paren = parenthesized!(content in input);
    let mut source: Option<Init> = None;
    while !content.is_empty() {
      let opt_ident = content.call(Ident::parse_any)?;
      let opt_name = value::grammar_word(&opt_ident);
      let opt_span = opt_ident.span();
      match opt_name.as_str() {
        "value" => {
          if source.is_some() {
            return Err(syn::Error::new(
              opt_span,
              "`init(...)` accepts only one of `value` or `path`",
            ));
          }
          let _eq: Token![=] = content.parse()?;
          let expr: Expr = value::parse_expr(&content)?;
          source = Some(Init::Value(expr));
        }
        "path" => {
          if source.is_some() {
            return Err(syn::Error::new(
              opt_span,
              "`init(...)` accepts only one of `value` or `path`",
            ));
          }
          let _eq: Token![=] = content.parse()?;
          let path = value::parse_expr_path(&content)?;
          source = Some(Init::Path(path));
        }
        _ => {
          return Err(syn::Error::new(
            opt_span,
            format!(
              "unexpected `{opt_name}` inside `init(...)`; expected `value = ...` or `path = ...`"
            ),
          ));
        }
      }
      value::consume_comma_if_more(&content)?;
    }
    source.ok_or_else(|| {
      syn::Error::new(
        paren.span.join(),
        "expected `value = ...` or `path = ...` inside `init(...)`",
      )
    })
  } else {
    Err(syn::Error::new(
      init_span,
      "expected `init = <path>` or `init(value = <expr>)`",
    ))
  }
}

/// Parses a type-level `default` or `default(...)`.
pub(crate) fn parse_type_default(
  word_span: Span,
  input: ParseStream<'_>,
  spans: &mut SpanMap,
) -> syn::Result<DefaultModel> {
  if input.peek(Token![=]) {
    let eq: Token![=] = input.parse()?;
    return Err(syn::Error::new(
      eq.span,
      "expected `default` or `default(...)` at type level; to delegate to a constructor write \
       `default(new = ...)`",
    ));
  }
  spans.record_entry(TargetKey::Item, "default", 0, word_span);
  let mut model = DefaultModel::new();
  let mut mode_set = false;
  if input.peek(token::Paren) {
    let content;
    let _paren = parenthesized!(content in input);
    while !content.is_empty() {
      let opt_ident = content.call(Ident::parse_any)?;
      let opt_name = value::grammar_word(&opt_ident);
      let opt_span = opt_ident.span();
      match opt_name.as_str() {
        "new" => {
          if mode_set {
            return Err(syn::Error::new(
              opt_span,
              "`default(...)` accepts at most one of `new = ...` or `fields`",
            ));
          }
          let _eq: Token![=] = content.parse()?;
          let ctor_name = value::parse_ident(&content)?;
          spans.record_option(TargetKey::Item, "default", 0, "new", opt_span);
          model.set_mode(DefaultMode::Delegate(ctor_name));
          mode_set = true;
        }
        "fields" => {
          if mode_set {
            return Err(syn::Error::new(
              opt_span,
              "`default(...)` accepts at most one of `new = ...` or `fields`",
            ));
          }
          reject_args_or_eq(&content, "fields")?;
          spans.record_option(TargetKey::Item, "default", 0, "fields", opt_span);
          model.set_mode(DefaultMode::Fields);
          mode_set = true;
        }
        "bound" => {
          let _eq: Token![=] = content.parse()?;
          let bounds = value::parse_bounds(&content)?;
          spans.record_option(TargetKey::Item, "default", 0, "bound", opt_span);
          model.bounds_extend(bounds);
        }
        _ => return Err(unexpected_entry_option(&opt_name, opt_span, false)),
      }
      value::consume_comma_if_more(&content)?;
    }
  }
  Ok(model)
}

/// Parses a field-level `default`, `default = path`, or `default(...)`.
pub(crate) fn parse_field_default(
  word_span: Span,
  input: ParseStream<'_>,
  spans: &mut SpanMap,
  field_index: usize,
) -> syn::Result<FieldDefault> {
  let target = TargetKey::Field(field_index);
  spans.record_entry(target, "default", 0, word_span);

  if input.peek(Token![=]) {
    let _eq: Token![=] = input.parse()?;
    let path = value::parse_expr_path(input)?;
    return Ok(FieldDefault::new(DefaultSource::Path(path)));
  }

  let mut source: Option<DefaultSource> = None;
  let mut func: Option<DefaultFnSpec> = None;
  let mut constant: Option<DefaultConstSpec> = None;

  if input.peek(token::Paren) {
    let content;
    let _paren = parenthesized!(content in input);
    while !content.is_empty() {
      let opt_ident = content.call(Ident::parse_any)?;
      let opt_name = value::grammar_word(&opt_ident);
      let opt_span = opt_ident.span();
      match opt_name.as_str() {
        "path" => {
          if source.is_some() {
            return Err(syn::Error::new(
              opt_span,
              "`default(...)` accepts at most one of `path` or `value`",
            ));
          }
          let _eq: Token![=] = content.parse()?;
          let path = value::parse_expr_path(&content)?;
          spans.record_option(target, "default", 0, "path", opt_span);
          source = Some(DefaultSource::Path(path));
        }
        "value" => {
          if source.is_some() {
            return Err(syn::Error::new(
              opt_span,
              "`default(...)` accepts at most one of `path` or `value`",
            ));
          }
          let _eq: Token![=] = content.parse()?;
          let expr = value::parse_expr(&content)?;
          spans.record_option(target, "default", 0, "value", opt_span);
          source = Some(DefaultSource::Value(expr));
        }
        "fn" => {
          if func.is_some() {
            return Err(syn::Error::new(opt_span, Rule::DuplicateOption("fn")));
          }
          spans.record_option(target, "default", 0, "fn", opt_span);
          let spec = parse_default_fn_spec(&content, spans, target)?;
          func = Some(spec);
        }
        "const" => {
          if constant.is_some() {
            return Err(syn::Error::new(opt_span, Rule::DuplicateOption("const")));
          }
          spans.record_option(target, "default", 0, "const", opt_span);
          let spec = parse_default_const_spec(&content, spans, target)?;
          constant = Some(spec);
        }
        _ => return Err(unexpected_entry_option(&opt_name, opt_span, false)),
      }
      value::consume_comma_if_more(&content)?;
    }
  }

  let mut default = FieldDefault::new(source.unwrap_or(DefaultSource::Default));
  if let Some(fn_spec) = func {
    default.set_func(fn_spec);
  }
  if let Some(const_spec) = constant {
    default.set_constant(const_spec);
  }
  Ok(default)
}

fn parse_default_fn_spec(
  input: ParseStream<'_>,
  spans: &mut SpanMap,
  target: TargetKey,
) -> syn::Result<DefaultFnSpec> {
  reject_eq(input, "fn")?;
  let mut common = CommonOptions::new();
  if input.peek(token::Paren) {
    let content;
    let _paren = parenthesized!(content in input);
    let ctx = EntryCtx {
      target,
      word: "default_fn",
      index: 0,
      at_type_level: false,
    };
    while !content.is_empty() {
      let opt_ident = content.call(Ident::parse_any)?;
      let opt_name = value::grammar_word(&opt_ident);
      let opt_span = opt_ident.span();
      if opt_name == "rename" {
        return Err(syn::Error::new(opt_span, Rule::OptionNotAllowed("rename")));
      }
      if !try_parse_common_option(&opt_name, opt_span, &content, &mut common, spans, ctx)? {
        return Err(unexpected_entry_option(&opt_name, opt_span, false));
      }
      value::consume_comma_if_more(&content)?;
    }
  }
  Ok(DefaultFnSpec::new().with_common(common))
}

fn parse_default_const_spec(
  input: ParseStream<'_>,
  spans: &mut SpanMap,
  target: TargetKey,
) -> syn::Result<DefaultConstSpec> {
  reject_eq(input, "const")?;
  let mut common = CommonOptions::new();
  if input.peek(token::Paren) {
    let content;
    let _paren = parenthesized!(content in input);
    let ctx = EntryCtx {
      target,
      word: "default_const",
      index: 0,
      at_type_level: false,
    };
    while !content.is_empty() {
      let opt_ident = content.call(Ident::parse_any)?;
      let opt_name = value::grammar_word(&opt_ident);
      let opt_span = opt_ident.span();
      match opt_name.as_str() {
        "rename" => return Err(syn::Error::new(opt_span, Rule::OptionNotAllowed("rename"))),
        "const" => return Err(syn::Error::new(opt_span, Rule::OptionNotAllowed("const"))),
        "bound" => return Err(syn::Error::new(opt_span, Rule::OptionNotAllowed("bound"))),
        _ => {}
      }
      if !try_parse_common_option(&opt_name, opt_span, &content, &mut common, spans, ctx)? {
        return Err(unexpected_entry_option(&opt_name, opt_span, false));
      }
      value::consume_comma_if_more(&content)?;
    }
  }
  Ok(DefaultConstSpec::new().with_common(common))
}

/// Parses a `vec(...)` entry at type level (switches only; `item` and per-row options refused).
pub(crate) fn parse_vec_type_level(
  word_span: Span,
  input: ParseStream<'_>,
  defaults: &mut Families,
  seen_keys: &mut Vec<&'static str>,
  take_enabled_span: &mut Option<Span>,
  spans: &mut SpanMap,
) -> syn::Result<()> {
  reject_eq(input, "vec")?;
  spans.record_entry(TargetKey::Item, "vec", 0, word_span);
  if !input.peek(token::Paren) {
    return Err(syn::Error::new(
      word_span,
      "at type level `vec(...)` takes row switches such as `len` or `remove = false`",
    ));
  }
  let content;
  let paren = parenthesized!(content in input);
  if content.is_empty() {
    return Err(syn::Error::new(
      paren.span.join(),
      "at type level `vec(...)` expects at least one row switch",
    ));
  }

  while !content.is_empty() {
    let key_ident = content.call(Ident::parse_any)?;
    let key_name = value::grammar_word(&key_ident);
    let key_span = key_ident.span();
    if key_name == "item" {
      return Err(syn::Error::new(
        key_span,
        Rule::VecOptionAtTypeLevel("item"),
      ));
    }
    if key_name == "take" {
      if seen_keys.contains(&"take") {
        return Err(syn::Error::new(key_span, Rule::DuplicateOption("take")));
      }
      seen_keys.push("take");
      if content.peek(token::Paren) {
        let row_content;
        let row_paren = parenthesized!(row_content in content);
        if let Ok(first) = row_content.call(Ident::parse_any) {
          let first_name = value::grammar_word(&first);
          let option = vec_row_option_label(&first_name);
          return Err(syn::Error::new(
            first.span(),
            Rule::VecOptionAtTypeLevel(option),
          ));
        }
        return Err(syn::Error::new(
          row_paren.span.join(),
          Rule::VecOptionAtTypeLevel("take"),
        ));
      }
      let enabled = value::parse_bool_flag(&content)?;
      spans.record_option(TargetKey::Item, "vec", 0, "take", key_span);
      // The `vec` fields' default only: a field's own unnamed `take` turns it back on.
      defaults.vec_mut().set_take(enabled);
      if enabled {
        *take_enabled_span = Some(key_span);
      }
    } else if key_name == "replace" {
      if seen_keys.contains(&"replace") {
        return Err(syn::Error::new(key_span, Rule::DuplicateOption("replace")));
      }
      seen_keys.push("replace");
      if content.peek(token::Paren) {
        let row_content;
        let row_paren = parenthesized!(row_content in content);
        if let Ok(first) = row_content.call(Ident::parse_any) {
          let first_name = value::grammar_word(&first);
          let option = vec_row_option_label(&first_name);
          return Err(syn::Error::new(
            first.span(),
            Rule::VecOptionAtTypeLevel(option),
          ));
        }
        return Err(syn::Error::new(
          row_paren.span.join(),
          Rule::VecOptionAtTypeLevel("replace"),
        ));
      }
      let enabled = value::parse_bool_flag(&content)?;
      spans.record_option(TargetKey::Item, "vec", 0, "replace", key_span);
      defaults.vec_mut().set_replace(enabled);
    } else if let Some(vec_key) = words::vec_key_from_word(&key_name) {
      let key_str = vec_key.key();
      if seen_keys.contains(&key_str) {
        return Err(syn::Error::new(key_span, Rule::DuplicateOption(key_str)));
      }
      seen_keys.push(key_str);
      let span_word = vec_span_word(vec_key);
      spans.record_entry(TargetKey::Item, span_word, 0, key_span);
      if content.peek(token::Paren) {
        let row_content;
        let row_paren = parenthesized!(row_content in content);
        if row_content.is_empty() {
          return Err(syn::Error::new(
            row_paren.span.join(),
            Rule::VecOptionAtTypeLevel(key_str),
          ));
        }
        let ctx = EntryCtx {
          target: TargetKey::Item,
          word: span_word,
          index: 0,
          at_type_level: false,
        };
        let common = parse_vec_row_options_inner(&row_content, spans, ctx)?;
        let row = VecMethodSpec::new().with_enabled(true).with_common(common);
        defaults.vec_mut().set_row(vec_key, row);
      } else {
        let enabled = value::parse_bool_flag(&content)?;
        defaults.vec_mut().row_mut(vec_key).set_enabled(enabled);
      }
    } else {
      return Err(syn::Error::new(key_span, Rule::UnknownVecKey(key_name)));
    }
    value::consume_comma_if_more(&content)?;
  }
  Ok(())
}

/// Parses a `vec` or `vec(...)` entry on a field.
pub(crate) fn parse_vec_field_level(
  word_span: Span,
  input: ParseStream<'_>,
  shape: &mut VecShape,
  families: &mut Families,
  seen_keys: &mut Vec<&'static str>,
  spans: &mut SpanMap,
  field_index: usize,
) -> syn::Result<()> {
  reject_eq(input, "vec")?;
  let target = TargetKey::Field(field_index);
  spans.record_entry(target, "vec", 0, word_span);

  if !input.peek(token::Paren) {
    return Ok(());
  }
  let content;
  let _paren = parenthesized!(content in input);
  while !content.is_empty() {
    let key_ident = content.call(Ident::parse_any)?;
    let key_name = value::grammar_word(&key_ident);
    let key_span = key_ident.span();
    if key_name == "item" {
      if shape.singular().is_some() {
        return Err(syn::Error::new(key_span, Rule::DuplicateOption("item")));
      }
      let _eq: Token![=] = content.parse()?;
      let singular = value::parse_ident(&content)?;
      spans.record_option(target, "vec", 0, "item", key_span);
      shape.set_singular(singular);
    } else if key_name == "take" {
      if seen_keys.contains(&"take") {
        return Err(syn::Error::new(key_span, Rule::DuplicateOption("take")));
      }
      seen_keys.push("take");
      if content.peek(token::Paren) {
        let take_index = families.takes().len();
        spans.record_entry(target, "take", take_index, key_span);
        let row_content;
        let _row_paren = parenthesized!(row_content in content);
        let ctx = EntryCtx {
          target,
          word: "take",
          index: take_index,
          at_type_level: false,
        };
        let common = parse_vec_row_options_inner(&row_content, spans, ctx)?;
        spans.mark_unnamed(target, "take", take_index);
        families.push_take(TakeSpec::new().with_common(common));
      } else {
        let enabled = value::parse_bool_flag(&content)?;
        if enabled {
          let take_index = families.takes().len();
          spans.record_entry(target, "take", take_index, key_span);
          spans.mark_unnamed(target, "take", take_index);
          families.push_take(TakeSpec::new());
        } else {
          families.push_skip(Family::Take);
        }
      }
    } else if key_name == "replace" {
      if seen_keys.contains(&"replace") {
        return Err(syn::Error::new(key_span, Rule::DuplicateOption("replace")));
      }
      seen_keys.push("replace");
      if content.peek(token::Paren) {
        let replace_index = families.replaces().len();
        spans.record_entry(target, "replace", replace_index, key_span);
        let row_content;
        let _row_paren = parenthesized!(row_content in content);
        let ctx = EntryCtx {
          target,
          word: "replace",
          index: replace_index,
          at_type_level: false,
        };
        let common = parse_vec_row_options_inner(&row_content, spans, ctx)?;
        spans.mark_unnamed(target, "replace", replace_index);
        families.push_replace(ReplaceSpec::new().with_common(common));
      } else {
        let enabled = value::parse_bool_flag(&content)?;
        if enabled {
          let replace_index = families.replaces().len();
          spans.record_entry(target, "replace", replace_index, key_span);
          spans.mark_unnamed(target, "replace", replace_index);
          families.push_replace(ReplaceSpec::new());
        } else {
          families.push_skip(Family::Replace);
        }
      }
    } else if let Some(vec_key) = words::vec_key_from_word(&key_name) {
      let key_str = vec_key.key();
      if seen_keys.contains(&key_str) {
        return Err(syn::Error::new(key_span, Rule::DuplicateOption(key_str)));
      }
      seen_keys.push(key_str);
      let span_word = vec_span_word(vec_key);
      spans.record_entry(target, span_word, 0, key_span);
      spans.mark_unnamed(target, span_word, 0);
      if content.peek(token::Paren) {
        let row_content;
        let _row_paren = parenthesized!(row_content in content);
        let ctx = EntryCtx {
          target,
          word: span_word,
          index: 0,
          at_type_level: false,
        };
        let common = parse_vec_row_options_inner(&row_content, spans, ctx)?;
        let row = VecMethodSpec::new().with_enabled(true).with_common(common);
        families.vec_mut().set_row(vec_key, row);
      } else {
        let enabled = value::parse_bool_flag(&content)?;
        families.vec_mut().row_mut(vec_key).set_enabled(enabled);
      }
    } else {
      return Err(syn::Error::new(key_span, Rule::UnknownVecKey(key_name)));
    }
    value::consume_comma_if_more(&content)?;
  }
  Ok(())
}

/// The `map` or the `members` table, as the grammar parses either.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Table {
  Map,
  Members,
}

impl Table {
  /// The table's shape word.
  pub(crate) fn word(self) -> ShapeWord {
    match self {
      Self::Map => ShapeWord::Map,
      Self::Members => ShapeWord::Members,
    }
  }

  /// The row of the table that `key` spells, if the table has one.
  fn row(self, key: &str) -> Option<TableRow> {
    match self {
      Self::Map => words::map_row_from_word(key).map(TableRow::Map),
      Self::Members => words::set_row_from_word(key).map(TableRow::Members),
    }
  }

  /// Sets whether the word switches the `take` family on, at type level.
  fn set_take(self, defaults: &mut Families, take: bool) {
    match self {
      Self::Map => {
        defaults.map_mut().set_take(take);
      }
      Self::Members => {
        defaults.members_mut().set_take(take);
      }
    }
  }

  /// Sets whether the word switches the `replace` family on, at type level.
  fn set_replace(self, defaults: &mut Families, replace: bool) {
    match self {
      Self::Map => {
        defaults.map_mut().set_replace(replace);
      }
      Self::Members => {
        defaults.members_mut().set_replace(replace);
      }
    }
  }
}

/// A row of the `map` or the `members` table.
#[derive(Clone, Copy)]
enum TableRow {
  Map(MapRow),
  Members(SetRow),
}

impl TableRow {
  fn key(self) -> &'static str {
    match self {
      Self::Map(row) => row.key(),
      Self::Members(row) => row.key(),
    }
  }

  /// Switches the row in `families`' table, with the options of its entry when it has some.
  fn set(self, families: &mut Families, enabled: bool, common: Option<CommonOptions>) {
    match (self, common) {
      (Self::Map(row), Some(common)) => {
        let spec = MapMethodSpec::new()
          .with_enabled(enabled)
          .with_common(common);
        families.map_mut().set_row(row, spec);
      }
      (Self::Map(row), None) => {
        families.map_mut().row_mut(row).set_enabled(enabled);
      }
      (Self::Members(row), Some(common)) => {
        let spec = SetMethodSpec::new()
          .with_enabled(enabled)
          .with_common(common);
        families.members_mut().set_row(row, spec);
      }
      (Self::Members(row), None) => {
        families.members_mut().row_mut(row).set_enabled(enabled);
      }
    }
  }
}

/// Parses a `map(...)` or `members(...)` entry at type level: row switches and `take` only, as
/// `vec(...)` takes there; `item` and a row's options are refused.
pub(crate) fn parse_table_type_level(
  table: Table,
  word_span: Span,
  input: ParseStream<'_>,
  defaults: &mut Families,
  seen_keys: &mut Vec<&'static str>,
  take_enabled_span: &mut Option<Span>,
  spans: &mut SpanMap,
) -> syn::Result<()> {
  let word = table.word();
  let name = word.word();
  reject_eq(input, name)?;
  spans.record_entry(TargetKey::Item, name, 0, word_span);
  if !input.peek(token::Paren) {
    return Err(syn::Error::new(
      word_span,
      format!("at type level `{name}(...)` takes row switches such as `len` or `remove = false`"),
    ));
  }
  let content;
  let paren = parenthesized!(content in input);
  if content.is_empty() {
    return Err(syn::Error::new(
      paren.span.join(),
      format!("at type level `{name}(...)` expects at least one row switch"),
    ));
  }

  while !content.is_empty() {
    let key_ident = content.call(Ident::parse_any)?;
    let key_name = value::grammar_word(&key_ident);
    let key_span = key_ident.span();
    if key_name == "item" {
      return Err(syn::Error::new(
        key_span,
        Rule::TableOptionAtTypeLevel(word, "item"),
      ));
    }
    if key_name == "take" {
      if seen_keys.contains(&"take") {
        return Err(syn::Error::new(key_span, Rule::DuplicateOption("take")));
      }
      seen_keys.push("take");
      if content.peek(token::Paren) {
        let row_content;
        let row_paren = parenthesized!(row_content in content);
        if let Ok(first) = row_content.call(Ident::parse_any) {
          let first_name = value::grammar_word(&first);
          let option = vec_row_option_label(&first_name);
          return Err(syn::Error::new(
            first.span(),
            Rule::TableOptionAtTypeLevel(word, option),
          ));
        }
        return Err(syn::Error::new(
          row_paren.span.join(),
          Rule::TableOptionAtTypeLevel(word, "take"),
        ));
      }
      let enabled = value::parse_bool_flag(&content)?;
      spans.record_option(TargetKey::Item, name, 0, "take", key_span);
      // The fields of this word only: a field's own unnamed `take` turns it back on.
      table.set_take(defaults, enabled);
      if enabled {
        *take_enabled_span = Some(key_span);
      }
    } else if key_name == "replace" {
      if seen_keys.contains(&"replace") {
        return Err(syn::Error::new(key_span, Rule::DuplicateOption("replace")));
      }
      seen_keys.push("replace");
      if content.peek(token::Paren) {
        let row_content;
        let row_paren = parenthesized!(row_content in content);
        if let Ok(first) = row_content.call(Ident::parse_any) {
          let first_name = value::grammar_word(&first);
          let option = vec_row_option_label(&first_name);
          return Err(syn::Error::new(
            first.span(),
            Rule::TableOptionAtTypeLevel(word, option),
          ));
        }
        return Err(syn::Error::new(
          row_paren.span.join(),
          Rule::TableOptionAtTypeLevel(word, "replace"),
        ));
      }
      let enabled = value::parse_bool_flag(&content)?;
      spans.record_option(TargetKey::Item, name, 0, "replace", key_span);
      table.set_replace(defaults, enabled);
    } else if let Some(row) = table.row(&key_name) {
      let key = row.key();
      if seen_keys.contains(&key) {
        return Err(syn::Error::new(key_span, Rule::DuplicateOption(key)));
      }
      seen_keys.push(key);
      let span_word = table_span_word(word, key);
      spans.record_entry(TargetKey::Item, span_word, 0, key_span);
      if content.peek(token::Paren) {
        let row_content;
        let row_paren = parenthesized!(row_content in content);
        if row_content.is_empty() {
          return Err(syn::Error::new(
            row_paren.span.join(),
            Rule::TableOptionAtTypeLevel(word, key),
          ));
        }
        let ctx = EntryCtx {
          target: TargetKey::Item,
          word: span_word,
          index: 0,
          at_type_level: false,
        };
        let common = parse_vec_row_options_inner(&row_content, spans, ctx)?;
        row.set(defaults, true, Some(common));
      } else {
        let enabled = value::parse_bool_flag(&content)?;
        row.set(defaults, enabled, None);
      }
    } else {
      return Err(syn::Error::new(
        key_span,
        Rule::UnknownTableKey(word, key_name),
      ));
    }
    value::consume_comma_if_more(&content)?;
  }
  Ok(())
}

/// Parses a `map` or `members` entry on a field, alone or as `map(...)` with `item = …`, `take` and
/// the rows' switches and options. The singular goes to `singular`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn parse_table_field_level(
  table: Table,
  word_span: Span,
  input: ParseStream<'_>,
  singular: &mut Option<Ident>,
  families: &mut Families,
  seen_keys: &mut Vec<&'static str>,
  spans: &mut SpanMap,
  field_index: usize,
) -> syn::Result<()> {
  let word = table.word();
  let name = word.word();
  reject_eq(input, name)?;
  let target = TargetKey::Field(field_index);
  spans.record_entry(target, name, 0, word_span);

  if !input.peek(token::Paren) {
    return Ok(());
  }
  let content;
  let _paren = parenthesized!(content in input);
  while !content.is_empty() {
    let key_ident = content.call(Ident::parse_any)?;
    let key_name = value::grammar_word(&key_ident);
    let key_span = key_ident.span();
    if key_name == "item" {
      if singular.is_some() {
        return Err(syn::Error::new(key_span, Rule::DuplicateOption("item")));
      }
      let _eq: Token![=] = content.parse()?;
      *singular = Some(value::parse_ident(&content)?);
      spans.record_option(target, name, 0, "item", key_span);
    } else if key_name == "take" {
      if seen_keys.contains(&"take") {
        return Err(syn::Error::new(key_span, Rule::DuplicateOption("take")));
      }
      seen_keys.push("take");
      if content.peek(token::Paren) {
        let take_index = families.takes().len();
        spans.record_entry(target, "take", take_index, key_span);
        let row_content;
        let _row_paren = parenthesized!(row_content in content);
        let ctx = EntryCtx {
          target,
          word: "take",
          index: take_index,
          at_type_level: false,
        };
        let common = parse_vec_row_options_inner(&row_content, spans, ctx)?;
        spans.mark_unnamed(target, "take", take_index);
        families.push_take(TakeSpec::new().with_common(common));
      } else {
        let enabled = value::parse_bool_flag(&content)?;
        if enabled {
          let take_index = families.takes().len();
          spans.record_entry(target, "take", take_index, key_span);
          spans.mark_unnamed(target, "take", take_index);
          families.push_take(TakeSpec::new());
        } else {
          families.push_skip(Family::Take);
        }
      }
    } else if key_name == "replace" {
      if seen_keys.contains(&"replace") {
        return Err(syn::Error::new(key_span, Rule::DuplicateOption("replace")));
      }
      seen_keys.push("replace");
      if content.peek(token::Paren) {
        let replace_index = families.replaces().len();
        spans.record_entry(target, "replace", replace_index, key_span);
        let row_content;
        let _row_paren = parenthesized!(row_content in content);
        let ctx = EntryCtx {
          target,
          word: "replace",
          index: replace_index,
          at_type_level: false,
        };
        let common = parse_vec_row_options_inner(&row_content, spans, ctx)?;
        spans.mark_unnamed(target, "replace", replace_index);
        families.push_replace(ReplaceSpec::new().with_common(common));
      } else {
        let enabled = value::parse_bool_flag(&content)?;
        if enabled {
          let replace_index = families.replaces().len();
          spans.record_entry(target, "replace", replace_index, key_span);
          spans.mark_unnamed(target, "replace", replace_index);
          families.push_replace(ReplaceSpec::new());
        } else {
          families.push_skip(Family::Replace);
        }
      }
    } else if let Some(row) = table.row(&key_name) {
      let key = row.key();
      if seen_keys.contains(&key) {
        return Err(syn::Error::new(key_span, Rule::DuplicateOption(key)));
      }
      seen_keys.push(key);
      let span_word = table_span_word(word, key);
      spans.record_entry(target, span_word, 0, key_span);
      spans.mark_unnamed(target, span_word, 0);
      if key == "with" {
        // The append builder's refusal cannot name the table, so its site does: the table's word,
        // with the option `with`.
        spans.record_option(target, name, 0, "with", key_span);
      }
      if content.peek(token::Paren) {
        let row_content;
        let _row_paren = parenthesized!(row_content in content);
        let ctx = EntryCtx {
          target,
          word: span_word,
          index: 0,
          at_type_level: false,
        };
        let common = parse_vec_row_options_inner(&row_content, spans, ctx)?;
        row.set(families, true, Some(common));
      } else {
        let enabled = value::parse_bool_flag(&content)?;
        row.set(families, enabled, None);
      }
    } else {
      return Err(syn::Error::new(
        key_span,
        Rule::UnknownTableKey(word, key_name),
      ));
    }
    value::consume_comma_if_more(&content)?;
  }
  Ok(())
}

/// The `option_vec`, `option_map` or `option_members` table, as the grammar parses each.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum OptionTable {
  Vec,
  Map,
  Members,
}

impl OptionTable {
  /// The table's shape word.
  pub(crate) fn word(self) -> ShapeWord {
    match self {
      Self::Vec => ShapeWord::OptionVec,
      Self::Map => ShapeWord::OptionMap,
      Self::Members => ShapeWord::OptionMembers,
    }
  }

  /// The field's optional-collection kind.
  pub(crate) fn collection(self) -> OptionCollection {
    match self {
      Self::Vec => OptionCollection::Vec,
      Self::Map => OptionCollection::Map,
      Self::Members => OptionCollection::Members,
    }
  }

  /// The row of the table that `key` spells, if the table has one.
  fn row(self, key: &str) -> Option<OptionTableRow> {
    match self {
      Self::Vec => words::option_vec_row_from_word(key).map(OptionTableRow::Vec),
      Self::Map => words::option_map_row_from_word(key).map(OptionTableRow::Map),
      Self::Members => words::option_set_row_from_word(key).map(OptionTableRow::Members),
    }
  }
}

/// A row of `option_vec`, `option_map` or `option_members`.
#[derive(Clone, Copy)]
enum OptionTableRow {
  Vec(OptionVecRow),
  Map(OptionMapRow),
  Members(OptionSetRow),
}

impl OptionTableRow {
  fn key(self) -> &'static str {
    match self {
      Self::Vec(row) => row.key(),
      Self::Map(row) => row.key(),
      Self::Members(row) => row.key(),
    }
  }

  fn set(self, families: &mut Families, enabled: bool, common: Option<CommonOptions>) {
    match (self, common) {
      (Self::Vec(row), Some(common)) => {
        let spec = OptionVecMethodSpec::new()
          .with_enabled(enabled)
          .with_common(common);
        families.option_vec_mut().set_row(row, spec);
      }
      (Self::Vec(row), None) => {
        families.option_vec_mut().row_mut(row).set_enabled(enabled);
      }
      (Self::Map(row), Some(common)) => {
        let spec = OptionMapMethodSpec::new()
          .with_enabled(enabled)
          .with_common(common);
        families.option_map_mut().set_row(row, spec);
      }
      (Self::Map(row), None) => {
        families.option_map_mut().row_mut(row).set_enabled(enabled);
      }
      (Self::Members(row), Some(common)) => {
        let spec = OptionSetMethodSpec::new()
          .with_enabled(enabled)
          .with_common(common);
        families.option_members_mut().set_row(row, spec);
      }
      (Self::Members(row), None) => {
        families
          .option_members_mut()
          .row_mut(row)
          .set_enabled(enabled);
      }
    }
  }
}

/// Parses an `option_vec(...)`, `option_map(...)` or `option_members(...)` entry at type level:
/// row switches only.
pub(crate) fn parse_option_table_type_level(
  table: OptionTable,
  word_span: Span,
  input: ParseStream<'_>,
  defaults: &mut Families,
  seen_keys: &mut Vec<&'static str>,
  spans: &mut SpanMap,
) -> syn::Result<()> {
  let word = table.word();
  let name = word.word();
  reject_eq(input, name)?;
  spans.record_entry(TargetKey::Item, name, 0, word_span);
  if !input.peek(token::Paren) {
    return Err(syn::Error::new(
      word_span,
      format!("at type level `{name}(...)` takes row switches such as `map = false` or `set_none`"),
    ));
  }
  let content;
  let paren = parenthesized!(content in input);
  if content.is_empty() {
    return Err(syn::Error::new(
      paren.span.join(),
      format!("at type level `{name}(...)` expects at least one row switch"),
    ));
  }

  while !content.is_empty() {
    let key_ident = content.call(Ident::parse_any)?;
    let key_name = value::grammar_word(&key_ident);
    let key_span = key_ident.span();
    let Some(row) = table.row(&key_name) else {
      return Err(syn::Error::new(
        key_span,
        Rule::UnknownTableKey(word, key_name),
      ));
    };
    let key = row.key();
    if seen_keys.contains(&key) {
      return Err(syn::Error::new(key_span, Rule::DuplicateOption(key)));
    }
    seen_keys.push(key);
    let span_word = table_span_word(word, key);
    spans.record_entry(TargetKey::Item, span_word, 0, key_span);
    if content.peek(token::Paren) {
      let row_content;
      let row_paren = parenthesized!(row_content in content);
      if row_content.is_empty() {
        return Err(syn::Error::new(
          row_paren.span.join(),
          Rule::TableOptionAtTypeLevel(word, key),
        ));
      }
      let ctx = EntryCtx {
        target: TargetKey::Item,
        word: span_word,
        index: 0,
        at_type_level: false,
      };
      let common = parse_vec_row_options_inner(&row_content, spans, ctx)?;
      row.set(defaults, true, Some(common));
    } else {
      let enabled = value::parse_bool_flag(&content)?;
      row.set(defaults, enabled, None);
    }
    value::consume_comma_if_more(&content)?;
  }
  Ok(())
}

/// Parses an `option_vec`, `option_map` or `option_members` entry on a field, alone or with row
/// switches and per-row options.
pub(crate) fn parse_option_table_field_level(
  table: OptionTable,
  word_span: Span,
  input: ParseStream<'_>,
  families: &mut Families,
  seen_keys: &mut Vec<&'static str>,
  spans: &mut SpanMap,
  field_index: usize,
) -> syn::Result<()> {
  let word = table.word();
  let name = word.word();
  reject_eq(input, name)?;
  let target = TargetKey::Field(field_index);
  spans.record_entry(target, name, 0, word_span);

  if !input.peek(token::Paren) {
    return Ok(());
  }
  let content;
  let _paren = parenthesized!(content in input);
  while !content.is_empty() {
    let key_ident = content.call(Ident::parse_any)?;
    let key_name = value::grammar_word(&key_ident);
    let key_span = key_ident.span();
    let Some(row) = table.row(&key_name) else {
      return Err(syn::Error::new(
        key_span,
        Rule::UnknownTableKey(word, key_name),
      ));
    };
    let key = row.key();
    if seen_keys.contains(&key) {
      return Err(syn::Error::new(key_span, Rule::DuplicateOption(key)));
    }
    seen_keys.push(key);
    let span_word = table_span_word(word, key);
    spans.record_entry(target, span_word, 0, key_span);
    spans.mark_unnamed(target, span_word, 0);
    if content.peek(token::Paren) {
      let row_content;
      let _row_paren = parenthesized!(row_content in content);
      let ctx = EntryCtx {
        target,
        word: span_word,
        index: 0,
        at_type_level: false,
      };
      let common = parse_vec_row_options_inner(&row_content, spans, ctx)?;
      row.set(families, true, Some(common));
    } else {
      let enabled = value::parse_bool_flag(&content)?;
      row.set(families, enabled, None);
    }
    value::consume_comma_if_more(&content)?;
  }
  Ok(())
}

fn parse_vec_row_options_inner(
  content: ParseStream<'_>,
  spans: &mut SpanMap,
  ctx: EntryCtx,
) -> syn::Result<CommonOptions> {
  let mut common = CommonOptions::new();
  while !content.is_empty() {
    let opt_ident = content.call(Ident::parse_any)?;
    let opt_name = value::grammar_word(&opt_ident);
    let opt_span = opt_ident.span();
    if opt_name == "name" {
      return Err(syn::Error::new(opt_span, Rule::OptionNotAllowed("name")));
    }
    if !try_parse_common_option(&opt_name, opt_span, content, &mut common, spans, ctx)? {
      return Err(unexpected_entry_option(&opt_name, opt_span, false));
    }
    value::consume_comma_if_more(content)?;
  }
  Ok(common)
}

fn vec_row_option_label(name: &str) -> &'static str {
  match name {
    "name" => "name",
    "rename" => "rename",
    "const" => "const",
    "vis" => "vis",
    "attrs" => "attrs",
    "bound" => "bound",
    "doc" => "doc",
    _ => "option",
  }
}

/// Parses `skip` or `skip(family1, family2, ...)` on a struct or struct field.
pub(crate) fn parse_struct_skip(
  input: ParseStream<'_>,
  families: &mut Families,
) -> syn::Result<()> {
  reject_eq(input, "skip")?;
  if !input.peek(token::Paren) {
    families.set_skip_all(true);
    return Ok(());
  }
  let content;
  let paren = parenthesized!(content in input);
  let mut count = 0usize;
  while !content.is_empty() {
    let ident = content.call(Ident::parse_any)?;
    let word = value::grammar_word(&ident);
    let span = ident.span();
    let skipped = words::skip_families_from_word(&word);
    if !skipped.is_empty() {
      families.skips_extend(skipped);
      count += 1;
    } else if let Some(enum_word) = words::is_enum_only_word(&word) {
      return Err(syn::Error::new(span, Rule::WrongItemKind(enum_word)));
    } else {
      return Err(syn::Error::new(span, Rule::UnknownWord(word)));
    }
    value::consume_comma_if_more(&content)?;
  }
  if count == 0 {
    return Err(syn::Error::new(
      paren.span.join(),
      "expected at least one family name inside `skip(...)`",
    ));
  }
  Ok(())
}

/// Parses `skip` or `skip(is, unwrap, try_unwrap)` on an enum or enum variant.
pub(crate) fn parse_enum_skip(
  input: ParseStream<'_>,
  families: &mut VariantFamilies,
) -> syn::Result<()> {
  reject_eq(input, "skip")?;
  if !input.peek(token::Paren) {
    families.set_skip_all(true);
    return Ok(());
  }
  let content;
  let paren = parenthesized!(content in input);
  let mut count = 0usize;
  while !content.is_empty() {
    let ident = content.call(Ident::parse_any)?;
    let word = value::grammar_word(&ident);
    let span = ident.span();
    if let Some(family) = words::variant_family_from_word(&word) {
      families.push_skip(family);
      count += 1;
    } else if let Some(struct_word) = words::is_struct_only_word(&word) {
      return Err(syn::Error::new(span, Rule::WrongItemKind(struct_word)));
    } else {
      return Err(syn::Error::new(span, Rule::UnknownWord(word)));
    }
    value::consume_comma_if_more(&content)?;
  }
  if count == 0 {
    return Err(syn::Error::new(
      paren.span.join(),
      "expected at least one variant family inside `skip(...)`",
    ));
  }
  Ok(())
}

/// Parses `as_str` or `as_str(...)` at enum type level.
pub(crate) fn parse_as_str(
  word_span: Span,
  input: ParseStream<'_>,
  spans: &mut SpanMap,
) -> syn::Result<AsStrSpec> {
  reject_eq(input, "as_str")?;
  spans.record_entry(TargetKey::Item, "as_str", 0, word_span);
  let mut common = CommonOptions::new();
  if input.peek(token::Paren) {
    let content;
    let _paren = parenthesized!(content in input);
    let ctx = EntryCtx {
      target: TargetKey::Item,
      word: "as_str",
      index: 0,
      at_type_level: false,
    };
    while !content.is_empty() {
      let opt_ident = content.call(Ident::parse_any)?;
      let opt_name = value::grammar_word(&opt_ident);
      let opt_span = opt_ident.span();
      if opt_name == "name" {
        return Err(syn::Error::new(opt_span, Rule::OptionNotAllowed("name")));
      }
      if !try_parse_common_option(&opt_name, opt_span, &content, &mut common, spans, ctx)? {
        return Err(unexpected_entry_option(&opt_name, opt_span, false));
      }
      value::consume_comma_if_more(&content)?;
    }
  }
  Ok(AsStrSpec::new().with_common(common))
}

/// Parses `from_str` or `from_str(...)` at enum type level.
pub(crate) fn parse_from_str(
  word_span: Span,
  input: ParseStream<'_>,
  spans: &mut SpanMap,
) -> syn::Result<FromStrSpec> {
  reject_eq(input, "from_str")?;
  spans.record_entry(TargetKey::Item, "from_str", 0, word_span);
  let mut common = CommonOptions::new();
  let mut mode: Option<FromStrMode> = None;
  let mut trim: Option<bool> = None;
  let mut error: Option<Ident> = None;
  let mut try_from: Option<bool> = None;

  if input.peek(token::Paren) {
    let content;
    let _paren = parenthesized!(content in input);
    let ctx = EntryCtx {
      target: TargetKey::Item,
      word: "from_str",
      index: 0,
      at_type_level: false,
    };
    while !content.is_empty() {
      let opt_ident = content.call(Ident::parse_any)?;
      let opt_name = value::grammar_word(&opt_ident);
      let opt_span = opt_ident.span();
      if opt_name == "name" {
        return Err(syn::Error::new(opt_span, Rule::OptionNotAllowed("name")));
      }
      if try_parse_common_option(&opt_name, opt_span, &content, &mut common, spans, ctx)? {
        value::consume_comma_if_more(&content)?;
        continue;
      }
      match opt_name.as_str() {
        "strict" => {
          reject_args_or_eq(&content, "strict")?;
          if mode == Some(FromStrMode::Strict) {
            return Err(syn::Error::new(opt_span, Rule::DuplicateOption("strict")));
          }
          if mode.is_some() {
            return Err(syn::Error::new(
              opt_span,
              "`strict` and `ignore_case` cannot both be set in `from_str(...)`",
            ));
          }
          mode = Some(FromStrMode::Strict);
        }
        "ignore_case" => {
          reject_args_or_eq(&content, "ignore_case")?;
          if mode == Some(FromStrMode::IgnoreCase) {
            return Err(syn::Error::new(
              opt_span,
              Rule::DuplicateOption("ignore_case"),
            ));
          }
          if mode.is_some() {
            return Err(syn::Error::new(
              opt_span,
              "`strict` and `ignore_case` cannot both be set in `from_str(...)`",
            ));
          }
          mode = Some(FromStrMode::IgnoreCase);
        }
        "trim" => {
          if trim.is_some() {
            return Err(syn::Error::new(opt_span, Rule::DuplicateOption("trim")));
          }
          trim = Some(value::parse_bool_flag(&content)?);
        }
        "error" => {
          if error.is_some() {
            return Err(syn::Error::new(opt_span, Rule::DuplicateOption("error")));
          }
          let _eq: Token![=] = content.parse()?;
          error = Some(value::parse_ident(&content)?);
          spans.record_option(TargetKey::Item, "from_str", 0, "error", opt_span);
        }
        "try_from" => {
          if try_from.is_some() {
            return Err(syn::Error::new(opt_span, Rule::DuplicateOption("try_from")));
          }
          try_from = Some(value::parse_bool_flag(&content)?);
        }
        _ => return Err(unexpected_entry_option(&opt_name, opt_span, false)),
      }
      value::consume_comma_if_more(&content)?;
    }
  }

  let mut spec = FromStrSpec::new().with_common(common);
  if let Some(m) = mode {
    spec.set_mode(m);
  }
  if let Some(t) = trim {
    spec.set_trim(t);
  }
  if let Some(err_ident) = error {
    spec.set_error(err_ident);
  }
  if let Some(tf) = try_from {
    spec.set_try_from(tf);
  }
  Ok(spec)
}
