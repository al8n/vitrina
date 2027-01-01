//! Value parsers (bare-or-quoted forms, expressions inside `value = …`, doc lines, and attribute
//! token helpers).

use std::path::PathBuf;

use proc_macro2::{Ident, Span, TokenStream, TokenTree};
use quote::ToTokens;
use syn::{
  AttrStyle, Attribute, Expr, ExprLit, ExprPath, Lit, LitBool, LitStr, Meta, Path, Token, Type,
  Visibility, WherePredicate,
  ext::IdentExt,
  parenthesized,
  parse::{ParseStream, Parser},
  punctuated::Punctuated,
  spanned::Spanned,
  token,
};
use vitrina_codegen::__private::{
  CfgAttr, PathRef, check_path, first_reserved, first_string_suffix, parse_cfg_attr,
};
use vitrina_codegen::{
  Callable, DebugOut, DefaultSource, Init, RenameRule, Rule, ViewImpl, ViewSpec,
};

/// A function or value argument: a quoted path or an unquoted expression.
pub(crate) enum Arg {
  Path(ExprPath),
  Expr(Expr),
}

impl Arg {
  pub(crate) fn into_callable(self) -> Callable {
    match self {
      Self::Path(path) => Callable::Path(path),
      Self::Expr(expr) => Callable::Expr(expr),
    }
  }

  pub(crate) fn into_init(self) -> Init {
    match self {
      Self::Path(path) => Init::Path(path),
      Self::Expr(expr) => Init::Value(expr),
    }
  }

  pub(crate) fn into_default_source(self) -> DefaultSource {
    match self {
      Self::Path(path) => DefaultSource::Path(path),
      Self::Expr(expr) => DefaultSource::Value(expr),
    }
  }
}

/// Parses a bare identifier or a quoted string containing an identifier.
pub(crate) fn parse_ident(input: ParseStream<'_>) -> syn::Result<Ident> {
  if input.peek(LitStr) {
    let lit = lit_str(input)?;
    lit.parse::<Ident>()
  } else {
    input.parse::<Ident>()
  }
}

/// Parses a bare or quoted module-style path (`::vitrina`, `crate::vitrina`, `my::vitrina`).
pub(crate) fn parse_mod_path(input: ParseStream<'_>) -> syn::Result<Path> {
  let (path, span) = if input.peek(LitStr) {
    let lit = lit_str(input)?;
    (lit.parse_with(Path::parse_mod_style)?, lit.span())
  } else {
    let path = input.call(Path::parse_mod_style)?;
    let span = path.span();
    (path, span)
  };
  check_path(PathRef::Module(&path)).map_err(|rule| syn::Error::new(span, rule))?;
  Ok(path)
}

/// Parses a function or value argument: a single string literal as an expression path, or any
/// other expression as an expression.
///
/// Parses the full [`Expr`] first (never peeking `LitStr`) so expressions beginning with a string
/// literal such as `"a".to_string()` remain expressions. Unwraps attribute-free invisible
/// `Expr::Group` wrappers produced by `macro_rules!` fragments before testing for a lone string
/// literal.
pub(crate) fn parse_arg(input: ParseStream<'_>) -> syn::Result<Arg> {
  let expr: Expr = input.parse()?;
  let mut inner = &expr;
  while let Expr::Group(group) = inner {
    if !group.attrs.is_empty() {
      break;
    }
    inner = &group.expr;
  }
  match inner {
    Expr::Lit(ExprLit {
      attrs,
      lit: Lit::Str(lit),
    }) if attrs.is_empty() => {
      if !lit.suffix().is_empty() {
        return Err(syn::Error::new(
          lit.span(),
          Rule::LiteralSuffix(Ident::new(lit.suffix(), lit.span())),
        ));
      }
      let path: ExprPath = lit.parse().map_err(|_| {
        syn::Error::new(
          lit.span(),
          "a quoted value is a path; for text, write an expression such as \
           `String::from(\"..\")`",
        )
      })?;
      check_path(PathRef::Expr(&path)).map_err(|rule| syn::Error::new(lit.span(), rule))?;
      Ok(Arg::Path(path))
    }
    _ => Ok(Arg::Expr(expr)),
  }
}

/// Parses a bare or quoted Rust type.
pub(crate) fn parse_type(input: ParseStream<'_>) -> syn::Result<Type> {
  if input.peek(LitStr) {
    let lit = lit_str(input)?;
    lit.parse::<Type>()
  } else {
    input.parse::<Type>()
  }
}

/// Parses a bare or quoted visibility (`pub`, `pub(crate)`, `pub(self)`, `pub(super)`,
/// `pub(in path)`).
pub(crate) fn parse_vis(input: ParseStream<'_>) -> syn::Result<Visibility> {
  if input.peek(LitStr) {
    let lit = lit_str(input)?;
    lit.parse_with(parse_non_empty_vis)
  } else {
    parse_non_empty_vis(input)
  }
}

fn parse_non_empty_vis(input: ParseStream<'_>) -> syn::Result<Visibility> {
  if !input.peek(Token![pub]) {
    return Err(syn::Error::new(
      input.span(),
      "expected a visibility such as `pub`, `pub(crate)`, or `pub(self)`",
    ));
  }
  let vis: Visibility = input.parse()?;
  // `Visibility::parse` leaves an unrecognized `(...)` restriction unconsumed after `pub`.
  if input.peek(token::Paren) {
    return Err(syn::Error::new(
      input.span(),
      "invalid visibility restriction; expected `crate`, `self`, `super`, or `in <path>`",
    ));
  }
  Ok(vis)
}

/// Parses a bare single where-predicate or a quoted comma-separated list of where-predicates.
pub(crate) fn parse_bounds(input: ParseStream<'_>) -> syn::Result<Vec<WherePredicate>> {
  if input.peek(LitStr) {
    let lit = lit_str(input)?;
    let predicates: Punctuated<WherePredicate, Token![,]> =
      lit.parse_with(Punctuated::parse_terminated)?;
    if predicates.is_empty() {
      return Err(syn::Error::new(
        lit.span(),
        "expected at least one where-predicate",
      ));
    }
    Ok(predicates.into_iter().collect())
  } else {
    Ok(vec![input.parse::<WherePredicate>()?])
  }
}

/// Parses `attrs(...)`, wrapping each meta item into an outer `syn::Attribute`.
pub(crate) fn parse_attrs(input: ParseStream<'_>) -> syn::Result<Vec<Attribute>> {
  let content;
  let paren = parenthesized!(content in input);
  let raw_tokens: TokenStream = content.parse()?;
  let metas: Punctuated<Meta, Token![,]> = Punctuated::parse_terminated.parse2(raw_tokens)?;
  if metas.is_empty() {
    return Err(syn::Error::new(
      paren.span.join(),
      "expected at least one attribute inside `attrs(...)`",
    ));
  }
  for meta in &metas {
    check_meta_paths_reserved(meta)?;
  }
  for meta in &metas {
    check_explicit_meta_values(meta)?;
  }
  Ok(metas.into_iter().map(meta_to_attr).collect())
}

fn check_explicit_meta_values(meta: &Meta) -> syn::Result<()> {
  match meta {
    Meta::Path(_) => Ok(()),
    Meta::NameValue(nv) => {
      let value_tokens = nv.value.to_token_stream();
      check_tokens_reserved(value_tokens.clone())?;
      check_tokens_string_suffix(value_tokens)
    }
    Meta::List(list) => {
      if path_is_ident_unraw(&list.path, "cfg_attr") {
        let CfgAttr {
          predicate: cond,
          metas,
          ..
        } = parse_cfg_attr(&list.tokens);
        check_tokens_reserved(cond.clone())?;
        check_tokens_string_suffix(cond)?;
        for inner in metas {
          check_explicit_meta_values(&inner)?;
        }
        Ok(())
      } else if path_is_ident_unraw(&list.path, "cfg") {
        check_tokens_reserved(list.tokens.clone())?;
        check_tokens_string_suffix(list.tokens.clone())
      } else if is_builtin_attr_list(&list.path) {
        check_tokens_string_suffix(list.tokens.clone())
      } else {
        Ok(())
      }
    }
  }
}

fn is_builtin_attr_list(path: &Path) -> bool {
  const BUILTINS: [&str; 11] = [
    "allow",
    "cfg",
    "deny",
    "deprecated",
    "doc",
    "expect",
    "forbid",
    "must_use",
    "target_feature",
    "track_caller",
    "warn",
  ];
  BUILTINS.iter().any(|name| path_is_ident_unraw(path, name))
}

fn is_builtin_attr_value(path: &Path) -> bool {
  ["doc", "deprecated", "must_use"]
    .iter()
    .any(|name| path_is_ident_unraw(path, name))
}

fn check_tokens_reserved(tokens: TokenStream) -> syn::Result<()> {
  if let Some(name) = first_reserved(tokens) {
    return Err(syn::Error::new(name.span(), Rule::ReservedName(name)));
  }
  Ok(())
}

/// Checks identifiers visible in a Rust expression, leaving macro arguments opaque.
pub(crate) fn check_expr_reserved(expr: &Expr) -> syn::Result<()> {
  check_tokens_reserved(expr.to_token_stream())
}

/// Checks visible cfg predicates and built-in attribute values before derive input drops them.
pub(crate) fn check_attr_values_reserved(attrs: &[Attribute]) -> syn::Result<()> {
  for attr in attrs {
    check_meta_values_reserved(&attr.meta)?;
  }
  Ok(())
}

fn check_meta_values_reserved(meta: &Meta) -> syn::Result<()> {
  let list = match meta {
    Meta::NameValue(nv) if is_builtin_attr_value(&nv.path) => {
      return check_tokens_reserved(nv.value.to_token_stream());
    }
    Meta::List(list) => list,
    _ => return Ok(()),
  };
  if path_is_ident_unraw(&list.path, "cfg") {
    check_tokens_reserved(list.tokens.clone())?;
  } else if path_is_ident_unraw(&list.path, "cfg_attr") {
    let CfgAttr {
      predicate: cond,
      metas,
      ..
    } = parse_cfg_attr(&list.tokens);
    check_tokens_reserved(cond)?;
    for inner in metas {
      check_meta_values_reserved(&inner)?;
    }
  }
  Ok(())
}

fn check_tokens_string_suffix(tokens: TokenStream) -> syn::Result<()> {
  if let Some(suffix) = first_string_suffix(tokens) {
    return Err(syn::Error::new(suffix.span(), Rule::LiteralSuffix(suffix)));
  }
  Ok(())
}

fn meta_to_attr(meta: Meta) -> Attribute {
  let span = meta.span();
  Attribute {
    pound_token: Token![#](span),
    style: AttrStyle::Outer,
    bracket_token: token::Bracket(span),
    meta,
  }
}

/// Returns whether `path` is a lone identifier whose name (with any leading `r#` stripped) equals
/// `name`. Used for built-in attributes (`cfg`, `cfg_attr`, `deprecated`, `allow`, `doc`,
/// `derive`) and `#[view(...)]`.
pub(crate) fn path_is_ident_unraw(path: &Path, name: &str) -> bool {
  path.get_ident().is_some_and(|ident| ident.unraw() == name)
}

/// Parses the arguments of a `#[view]` or `#[view(...)]` attribute.
pub(crate) fn parse_view_args(
  attr: &Attribute,
  parser: impl Parser<Output = ()>,
) -> syn::Result<()> {
  if matches!(&attr.meta, Meta::Path(_)) {
    Ok(())
  } else {
    attr.parse_args_with(parser)
  }
}

/// Parses an optional `= true` / `= false` suffix on a flag; a bare flag evaluates to `true`.
pub(crate) fn parse_bool_flag(input: ParseStream<'_>) -> syn::Result<bool> {
  if input.peek(Token![=]) {
    let _eq: Token![=] = input.parse()?;
    let lit: LitBool = input.parse()?;
    Ok(lit.value())
  } else {
    Ok(true)
  }
}

/// Returns the spelling of a grammar word without a raw identifier prefix.
pub(crate) fn grammar_word(ident: &Ident) -> String {
  ident.unraw().to_string()
}

/// Parses a bare identifier (including Rust keywords) or a string literal.
pub(crate) fn parse_word_or_str(input: ParseStream<'_>) -> syn::Result<(String, Span)> {
  if input.peek(LitStr) {
    let lit = lit_str(input)?;
    Ok((lit.value(), lit.span()))
  } else {
    let ident = input.call(Ident::parse_any)?;
    let span = ident.span();
    Ok((grammar_word(&ident), span))
  }
}

/// Parses the value of `by = view | ref | copy | as_ref` (bare or quoted).
pub(crate) fn parse_view_by(input: ParseStream<'_>) -> syn::Result<ViewSpec> {
  let (word, span) = parse_word_or_str(input)?;
  match word.as_str() {
    "view" => Ok(ViewSpec::Trait),
    "ref" => Ok(ViewSpec::ByRef),
    "copy" => Ok(ViewSpec::ByCopy),
    "as_ref" => Ok(ViewSpec::AsRef),
    _ => Err(syn::Error::new(
      span,
      "expected `view`, `ref`, `copy`, or `as_ref`",
    )),
  }
}

/// Parses the value of `view = ref | copy | none` (bare or quoted).
pub(crate) fn parse_view_impl(input: ParseStream<'_>) -> syn::Result<ViewImpl> {
  let (word, span) = parse_word_or_str(input)?;
  match word.as_str() {
    "ref" => Ok(ViewImpl::ByRef),
    "copy" => Ok(ViewImpl::ByCopy),
    "none" => Ok(ViewImpl::None),
    _ => Err(syn::Error::new(span, "expected `ref`, `copy`, or `none`")),
  }
}

/// Parses the value of `debug = stdout | stderr | "path"`.
pub(crate) fn parse_debug_out(input: ParseStream<'_>) -> syn::Result<DebugOut> {
  if input.peek(LitStr) {
    let lit = lit_str(input)?;
    if lit.value().is_empty() {
      return Err(syn::Error::new(
        lit.span(),
        "debug output path must not be empty",
      ));
    }
    Ok(DebugOut::Path(PathBuf::from(lit.value())))
  } else {
    let ident = input.call(Ident::parse_any)?;
    match grammar_word(&ident).as_str() {
      "stdout" => Ok(DebugOut::Stdout),
      "stderr" => Ok(DebugOut::Stderr),
      _ => Err(syn::Error::new(
        ident.span(),
        "expected `stdout`, `stderr`, or a file path string literal",
      )),
    }
  }
}

/// Parses the value of `rename_all = snake_case | "snake_case" | …` (bare or quoted).
pub(crate) fn parse_rename_rule(input: ParseStream<'_>) -> syn::Result<RenameRule> {
  let (word, span) = parse_rename_word_or_str(input)?;
  RenameRule::from_name(&word).ok_or_else(|| {
    syn::Error::new(
      span,
      "unknown `rename_all` rule; expected one of \"lowercase\", \"UPPERCASE\", \"PascalCase\", \
       \"camelCase\", \"snake_case\", \"SCREAMING_SNAKE_CASE\", \"kebab-case\", or \
       \"SCREAMING-KEBAB-CASE\"",
    )
  })
}

fn parse_rename_word_or_str(input: ParseStream<'_>) -> syn::Result<(String, Span)> {
  if input.peek(LitStr) {
    let lit = lit_str(input)?;
    return Ok((lit.value(), lit.span()));
  }
  let first = input.call(Ident::parse_any)?;
  let mut span = first.span();
  let mut word = grammar_word(&first);
  while input.peek(Token![-]) {
    let _dash: Token![-] = input.parse()?;
    let next = input.call(Ident::parse_any)?;
    word.push('-');
    word.push_str(&grammar_word(&next));
    span = span.join(next.span()).unwrap_or(span);
  }
  Ok((word, span))
}

/// Parses a string literal (`doc = "…"`, `str = "…"`, `alias = "…"`).
pub(crate) fn parse_string(input: ParseStream<'_>) -> syn::Result<LitStr> {
  lit_str(input)
}

/// Parses a string literal with no suffix. Rust reads `"copy"const` as one literal with the
/// suffix `const`, which a missing comma leaves and `LitStr::value` would drop: every string a
/// vitrina value reads comes through here, and a suffix is refused at the literal.
fn lit_str(input: ParseStream<'_>) -> syn::Result<LitStr> {
  let lit: LitStr = input.parse()?;
  if lit.suffix().is_empty() {
    Ok(lit)
  } else {
    Err(syn::Error::new(
      lit.span(),
      Rule::LiteralSuffix(Ident::new(lit.suffix(), lit.span())),
    ))
  }
}

/// Consumes a trailing comma separator between options when more tokens remain.
pub(crate) fn consume_comma_if_more(input: ParseStream<'_>) -> syn::Result<()> {
  if !input.is_empty() {
    let _comma: Token![,] = input.parse()?;
  }
  Ok(())
}

/// Extracts normalized `///` doc lines from an outer `#[doc = "…"]` attribute.
///
/// Matches codegen's convention: each model doc string is one line without the single leading
/// space that `///` carries, so emitting `" "` plus non-empty text round-trips cleanly. Non-string
/// `#[doc(...)]` or `#[doc = include_str!(...)]` attributes return `None` and stay untouched.
pub(crate) fn extract_doc_attr(attr: &Attribute) -> Option<Vec<String>> {
  if !matches!(attr.style, AttrStyle::Outer) || !path_is_ident_unraw(attr.path(), "doc") {
    return None;
  }
  let Meta::NameValue(nv) = &attr.meta else {
    return None;
  };
  let Expr::Lit(ExprLit {
    attrs,
    lit: Lit::Str(lit),
  }) = &nv.value
  else {
    return None;
  };
  if !attrs.is_empty() || !lit.suffix().is_empty() {
    return None;
  }
  let value = lit.value();
  if value.is_empty() {
    return Some(vec![String::new()]);
  }
  let lines = value
    .split('\n')
    .map(|raw| {
      let line = raw.strip_suffix('\r').unwrap_or(raw);
      line.strip_prefix(' ').unwrap_or(line).to_owned()
    })
    .collect();
  Some(lines)
}

/// Normalizes a `cfg` predicate by stripping an optional trailing top-level comma.
fn normalize_cfg_tokens(tokens: &TokenStream) -> Option<TokenStream> {
  let mut tts: Vec<TokenTree> = tokens.clone().into_iter().collect();
  if matches!(tts.last(), Some(TokenTree::Punct(p)) if p.as_char() == ',') {
    tts.pop();
  }
  if tts.is_empty() {
    return None;
  }
  Some(tts.into_iter().collect())
}

fn wrap_any_not(cond: &TokenStream, pred: &TokenStream) -> TokenStream {
  let not_group = TokenTree::Group(proc_macro2::Group::new(
    proc_macro2::Delimiter::Parenthesis,
    cond.clone(),
  ));
  let mut any_inner: TokenStream = [
    TokenTree::Ident(Ident::new("not", Span::call_site())),
    not_group,
    TokenTree::Punct(proc_macro2::Punct::new(',', proc_macro2::Spacing::Alone)),
  ]
  .into_iter()
  .collect();
  any_inner.extend(pred.clone());
  [
    TokenTree::Ident(Ident::new("any", Span::call_site())),
    TokenTree::Group(proc_macro2::Group::new(
      proc_macro2::Delimiter::Parenthesis,
      any_inner,
    )),
  ]
  .into_iter()
  .collect()
}

/// Returns the span of the first direct `#[cfg(...)]` or nested `#[cfg_attr(..., cfg(...))]`
/// existence attribute in `attrs`.
pub(crate) fn first_existence_cfg_span(attrs: &[Attribute]) -> Option<Span> {
  for attr in attrs {
    let Meta::List(list) = &attr.meta else {
      continue;
    };
    if path_is_ident_unraw(&list.path, "cfg") {
      return Some(attr.span());
    }
    if path_is_ident_unraw(&list.path, "cfg_attr") {
      let mut out = Vec::new();
      collect_cfg_attr_existence_preds(&list.tokens, &mut out);
      if !out.is_empty() {
        return Some(attr.span());
      }
    }
  }
  None
}

/// The span of the first `target_feature` in `attrs`, written directly or nested in a `cfg_attr`
/// (recursively): what makes an item that generated code calls uncallable (E0133).
pub(crate) fn first_target_feature_span(attrs: &[Attribute]) -> Option<Span> {
  attrs
    .iter()
    .find_map(|attr| target_feature_span(&attr.meta))
}

fn target_feature_span(meta: &Meta) -> Option<Span> {
  if let Some(ident) = meta
    .path()
    .get_ident()
    .filter(|ident| ident.unraw() == "target_feature")
  {
    return Some(ident.span());
  }
  let Meta::List(list) = meta else {
    return None;
  };
  if !path_is_ident_unraw(&list.path, "cfg_attr") {
    return None;
  }
  let CfgAttr { metas, .. } = parse_cfg_attr(&list.tokens);
  metas
    .into_iter()
    .find_map(|meta| target_feature_span(&meta))
}

/// The text of each existence `cfg` predicate nested inside `#[cfg_attr(...)]` attributes
/// (ignoring top-level `#[cfg(...)]`), sorted and without repeats.
pub(crate) fn cfg_attr_cfg_keys(attrs: &[Attribute]) -> Vec<String> {
  let mut out = Vec::new();
  for attr in attrs {
    let Meta::List(list) = &attr.meta else {
      continue;
    };
    if path_is_ident_unraw(&list.path, "cfg_attr") {
      collect_cfg_attr_existence_preds(&list.tokens, &mut out);
    }
  }
  out.sort();
  out.dedup();
  out
}

/// The text of each existence `cfg` predicate, from direct `#[cfg(...)]` attributes and any
/// `cfg(...)` nested inside `#[cfg_attr(...)]` (recursively), sorted and without repeats. Two
/// generated items compare their `cfg`s by this text and nothing more.
pub(crate) fn existence_cfg_keys(slices: &[&[Attribute]]) -> Vec<String> {
  let mut out = Vec::new();
  for attrs in slices {
    for attr in *attrs {
      let Meta::List(list) = &attr.meta else {
        continue;
      };
      if path_is_ident_unraw(&list.path, "cfg") {
        if let Some(pred) = normalize_cfg_tokens(&list.tokens) {
          out.push(pred.to_string());
        }
      } else if path_is_ident_unraw(&list.path, "cfg_attr") {
        collect_cfg_attr_existence_preds(&list.tokens, &mut out);
      }
    }
  }
  out.sort();
  out.dedup();
  out
}

fn collect_cfg_attr_existence_preds(tokens: &TokenStream, out: &mut Vec<String>) {
  let mut preds = Vec::new();
  collect_cfg_attr_existence_tokens(tokens, &mut preds);
  out.extend(preds.into_iter().map(|p| p.to_string()));
}

fn collect_cfg_attr_existence_tokens(tokens: &TokenStream, out: &mut Vec<TokenStream>) {
  let CfgAttr {
    predicate: cond,
    comma,
    metas,
    ..
  } = parse_cfg_attr(tokens);
  if comma.is_none() {
    return;
  }
  let Some(cond) = normalize_cfg_tokens(&cond) else {
    return;
  };
  for meta in metas {
    let Meta::List(list) = meta else {
      continue;
    };
    if path_is_ident_unraw(&list.path, "cfg") {
      if let Some(pred) = normalize_cfg_tokens(&list.tokens) {
        out.push(wrap_any_not(&cond, &pred));
      }
    } else if path_is_ident_unraw(&list.path, "cfg_attr") {
      let mut inner = Vec::new();
      collect_cfg_attr_existence_tokens(&list.tokens, &mut inner);
      for pred in inner {
        out.push(wrap_any_not(&cond, &pred));
      }
    }
  }
}

fn is_reserved_ident(ident: &Ident) -> bool {
  const PREFIX: &[u8] = b"__vitrina";
  let raw = ident.unraw().to_string();
  raw
    .as_bytes()
    .get(..PREFIX.len())
    .is_some_and(|head| head.eq_ignore_ascii_case(PREFIX))
}

/// Refuses any segment identifier in `path` that begins with `__vitrina`.
pub(crate) fn check_reserved_path(path: &Path) -> syn::Result<()> {
  for segment in &path.segments {
    if is_reserved_ident(&segment.ident) {
      return Err(syn::Error::new(
        segment.ident.span(),
        Rule::ReservedName(segment.ident.clone()),
      ));
    }
  }
  Ok(())
}

/// Refuses any identifier in `vis` (`pub(in path)`) that begins with `__vitrina`.
pub(crate) fn check_reserved_vis(vis: &Visibility) -> syn::Result<()> {
  if let Visibility::Restricted(restricted) = vis {
    check_reserved_path(&restricted.path)?;
  }
  Ok(())
}

/// Returns the span of the first `#[view(...)]` attribute in `attrs`, direct or nested in
/// `cfg_attr`.
pub(crate) fn first_view_attr_span(attrs: &[Attribute]) -> Option<Span> {
  attrs.iter().find_map(|attr| {
    if path_is_ident_unraw(attr.path(), "view") {
      Some(attr.span())
    } else {
      attr_meta_span(&attr.meta, "view")
    }
  })
}

/// Returns the span of the attribute `name` in `meta`: `meta` itself, or one nested in its
/// `cfg_attr`.
pub(crate) fn attr_meta_span(meta: &Meta, name: &str) -> Option<Span> {
  if path_is_ident_unraw(meta.path(), name) {
    return Some(meta.span());
  }
  let Meta::List(list) = meta else {
    return None;
  };
  if !path_is_ident_unraw(&list.path, "cfg_attr") {
    return None;
  }
  let CfgAttr { metas, .. } = parse_cfg_attr(&list.tokens);
  metas
    .into_iter()
    .find_map(|inner| attr_meta_span(&inner, name))
}

/// Refuses any attribute path in `attrs` (direct, nested in `cfg_attr`, or inside `derive(...)`)
/// that begins with `__vitrina`.
pub(crate) fn check_attr_paths_reserved(attrs: &[Attribute]) -> syn::Result<()> {
  for attr in attrs {
    check_meta_paths_reserved(&attr.meta)?;
  }
  Ok(())
}

fn check_meta_paths_reserved(meta: &Meta) -> syn::Result<()> {
  if let Meta::List(list) = meta {
    if path_is_ident_unraw(&list.path, "cfg_attr") {
      let CfgAttr { metas, .. } = parse_cfg_attr(&list.tokens);
      for inner in metas {
        check_meta_paths_reserved(&inner)?;
      }
      return Ok(());
    }
    if path_is_ident_unraw(&list.path, "derive") {
      if let Ok(paths) = list.parse_args_with(Punctuated::<Path, Token![,]>::parse_terminated) {
        for path in paths {
          check_reserved_path(&path)?;
        }
      }
      return Ok(());
    }
  }
  check_reserved_path(meta.path())
}
