//! Value parsers (bare-or-quoted forms, expressions inside `value = …`, doc lines, and attribute
//! token helpers).

use std::{collections::HashMap, path::PathBuf};

use proc_macro2::{Ident, Span, TokenStream, TokenTree};
use syn::{
  AttrStyle, Attribute, Expr, ExprLit, ExprPath, Lit, LitBool, LitStr, Meta, Path, Token, Type,
  Visibility, WherePredicate, ext::IdentExt, parenthesized, parse::ParseStream,
  punctuated::Punctuated, spanned::Spanned, token,
};
use vitrina_codegen::{DebugOut, RenameRule, ViewImpl, ViewSpec};

/// Parses a bare identifier or a quoted string containing an identifier.
pub(crate) fn parse_ident(input: ParseStream<'_>) -> syn::Result<Ident> {
  if input.peek(LitStr) {
    let lit: LitStr = input.parse()?;
    lit.parse::<Ident>()
  } else {
    input.parse::<Ident>()
  }
}

/// Parses a bare or quoted module-style path (`::vitrina`, `crate::vitrina`, `my::vitrina`).
pub(crate) fn parse_mod_path(input: ParseStream<'_>) -> syn::Result<Path> {
  if input.peek(LitStr) {
    let lit: LitStr = input.parse()?;
    lit.parse_with(Path::parse_mod_style)
  } else {
    input.call(Path::parse_mod_style)
  }
}

/// Parses a bare or quoted expression path (`String::as_bytes`, `<[u8]>::len`, `<T as Tr>::f`).
pub(crate) fn parse_expr_path(input: ParseStream<'_>) -> syn::Result<ExprPath> {
  let (path, span) = if input.peek(LitStr) {
    let lit: LitStr = input.parse()?;
    let span = lit.span();
    (lit.parse::<ExprPath>()?, span)
  } else {
    let span = input.span();
    (input.parse::<ExprPath>()?, span)
  };
  if !path.attrs.is_empty() {
    return Err(syn::Error::new(
      span,
      "attributes are not allowed on a path value",
    ));
  }
  Ok(path)
}

/// Parses a bare or quoted Rust type.
pub(crate) fn parse_type(input: ParseStream<'_>) -> syn::Result<Type> {
  if input.peek(LitStr) {
    let lit: LitStr = input.parse()?;
    lit.parse::<Type>()
  } else {
    input.parse::<Type>()
  }
}

/// Parses a bare or quoted visibility (`pub`, `pub(crate)`, `pub(self)`, `pub(super)`,
/// `pub(in path)`).
pub(crate) fn parse_vis(input: ParseStream<'_>) -> syn::Result<Visibility> {
  if input.peek(LitStr) {
    let lit: LitStr = input.parse()?;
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
    let lit: LitStr = input.parse()?;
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
  let metas: Punctuated<Meta, Token![,]> = Punctuated::parse_terminated(&content)?;
  if metas.is_empty() {
    return Err(syn::Error::new(
      paren.span.join(),
      "expected at least one attribute inside `attrs(...)`",
    ));
  }
  Ok(metas.into_iter().map(meta_to_attr).collect())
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
/// `derive`) and `#[vitrina(...)]`.
pub(crate) fn path_is_ident_unraw(path: &Path, name: &str) -> bool {
  path.get_ident().is_some_and(|ident| ident.unraw() == name)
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

/// Parses a bare identifier (including Rust keywords) or a string literal.
pub(crate) fn parse_word_or_str(input: ParseStream<'_>) -> syn::Result<(String, Span)> {
  if input.peek(LitStr) {
    let lit: LitStr = input.parse()?;
    Ok((lit.value(), lit.span()))
  } else {
    let ident = input.call(Ident::parse_any)?;
    let span = ident.span();
    Ok((ident.to_string(), span))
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
    let lit: LitStr = input.parse()?;
    if lit.value().is_empty() {
      return Err(syn::Error::new(
        lit.span(),
        "debug output path must not be empty",
      ));
    }
    Ok(DebugOut::Path(PathBuf::from(lit.value())))
  } else {
    let ident = input.call(Ident::parse_any)?;
    match ident.to_string().as_str() {
      "stdout" => Ok(DebugOut::Stdout),
      "stderr" => Ok(DebugOut::Stderr),
      _ => Err(syn::Error::new(
        ident.span(),
        "expected `stdout`, `stderr`, or a file path string literal",
      )),
    }
  }
}

/// Parses the string literal value of `rename_all = "…"`.
pub(crate) fn parse_rename_rule(input: ParseStream<'_>) -> syn::Result<RenameRule> {
  let lit: LitStr = input.parse()?;
  RenameRule::from_name(&lit.value()).ok_or_else(|| {
    syn::Error::new(
      lit.span(),
      "unknown `rename_all` rule; expected one of \"lowercase\", \"UPPERCASE\", \"PascalCase\", \
       \"camelCase\", \"snake_case\", \"SCREAMING_SNAKE_CASE\", \"kebab-case\", or \
       \"SCREAMING-KEBAB-CASE\"",
    )
  })
}

/// Parses a string literal (`doc = "…"`, `str = "…"`, `alias = "…"`).
pub(crate) fn parse_string(input: ParseStream<'_>) -> syn::Result<LitStr> {
  input.parse::<LitStr>()
}

/// Parses a Rust expression (only inside `value = …`).
pub(crate) fn parse_expr(input: ParseStream<'_>) -> syn::Result<Expr> {
  input.parse::<Expr>()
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
  if !attrs.is_empty() {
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

/// Splits a token stream into comma-separated top-level segments, ignoring commas inside groups.
pub(crate) fn split_top_level_commas(tokens: &TokenStream) -> Vec<TokenStream> {
  let mut segments = Vec::new();
  let mut current = Vec::new();
  for tt in tokens.clone() {
    if matches!(&tt, TokenTree::Punct(p) if p.as_char() == ',') {
      segments.push(current.into_iter().collect());
      current = Vec::new();
    } else {
      current.push(tt);
    }
  }
  if !current.is_empty() {
    segments.push(current.into_iter().collect());
  }
  segments
}

/// Normalizes a `cfg` predicate by stripping an optional trailing top-level comma.
fn normalize_cfg_predicate(tokens: &TokenStream) -> Option<String> {
  let mut tts: Vec<TokenTree> = tokens.clone().into_iter().collect();
  if matches!(tts.last(), Some(TokenTree::Punct(p)) if p.as_char() == ',') {
    tts.pop();
  }
  if tts.is_empty() {
    return None;
  }
  let stream: TokenStream = tts.into_iter().collect();
  Some(stream.to_string())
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

/// Collects every top-level `#[cfg(...)]` predicate on the surviving derive item itself, its
/// generic parameters, and its surviving fields or variants. In derive mode, `rustc` removes
/// disabled items, fields, variants, and generic parameters before invoking the derive, so every
/// surviving top-level `#[cfg(...)]` is known true for the current compilation.
pub(crate) fn derive_known_cfgs(input: &syn::DeriveInput) -> Vec<String> {
  let mut out = direct_cfg_keys(&input.attrs);
  for param in &input.generics.params {
    let attrs = match param {
      syn::GenericParam::Lifetime(p) => &p.attrs,
      syn::GenericParam::Type(p) => &p.attrs,
      syn::GenericParam::Const(p) => &p.attrs,
    };
    out.extend(direct_cfg_keys(attrs));
  }
  match &input.data {
    syn::Data::Struct(data) => {
      for field in &data.fields {
        out.extend(direct_cfg_keys(&field.attrs));
      }
    }
    syn::Data::Enum(data) => {
      for variant in &data.variants {
        out.extend(direct_cfg_keys(&variant.attrs));
        for field in &variant.fields {
          out.extend(direct_cfg_keys(&field.attrs));
        }
      }
    }
    syn::Data::Union(_) => {}
  }
  out.sort();
  out.dedup();
  out
}

/// Extracts canonicalized existence `cfg` predicate strings from top-level `#[cfg(...)]`
/// attributes (ignoring `#[cfg_attr(...)]`).
fn direct_cfg_keys(attrs: &[Attribute]) -> Vec<String> {
  let mut out = Vec::new();
  for attr in attrs {
    let Meta::List(list) = &attr.meta else {
      continue;
    };
    if path_is_ident_unraw(&list.path, "cfg") {
      if let Some(pred) = normalize_cfg_predicate(&list.tokens) {
        out.push(pred);
      }
    }
  }
  out.sort();
  out.dedup();
  out
}

/// Extracts canonicalized existence `cfg` predicate strings nested inside `#[cfg_attr(...)]`
/// attributes (ignoring top-level `#[cfg(...)]`).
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

/// Extracts canonicalized existence `cfg` predicate strings from direct `#[cfg(...)]` attributes
/// and any `cfg(...)` nested inside `#[cfg_attr(...)]` (recursively).
pub(crate) fn existence_cfg_keys(slices: &[&[Attribute]]) -> Vec<String> {
  let mut out = Vec::new();
  for attrs in slices {
    for attr in *attrs {
      let Meta::List(list) = &attr.meta else {
        continue;
      };
      if path_is_ident_unraw(&list.path, "cfg") {
        if let Some(pred) = normalize_cfg_predicate(&list.tokens) {
          out.push(pred);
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
  let mut segments = split_top_level_commas(tokens);
  if segments.len() < 2 {
    return;
  }
  let Some(cond) = normalize_cfg_predicate(&segments.remove(0)) else {
    return;
  };
  for segment in segments {
    if segment.is_empty() {
      continue;
    }
    let Ok(Meta::List(list)) = syn::parse2::<Meta>(segment) else {
      continue;
    };
    if path_is_ident_unraw(&list.path, "cfg") {
      if let Some(pred) = normalize_cfg_predicate(&list.tokens) {
        out.push(format!("any (not ({cond}) , {pred})"));
      }
    } else if path_is_ident_unraw(&list.path, "cfg_attr") {
      let mut inner = Vec::new();
      collect_cfg_attr_existence_preds(&list.tokens, &mut inner);
      for pred in inner {
        out.push(format!("any (not ({cond}) , {pred})"));
      }
    }
  }
}

/// A collected `MetaList` paired with any enclosing `#[cfg_attr(cond, ...)]` conditions required
/// for that attribute to apply.
pub(crate) struct GuardedAttrList {
  pub(crate) conds: Vec<String>,
  pub(crate) list: syn::MetaList,
}

/// Collects every `MetaList` matching any ident in `target_idents` directly in `attrs` or nested
/// inside `#[cfg_attr(...)]` (recursively), retaining the enclosing `cfg_attr` conditions.
pub(crate) fn collect_attr_lists_with_cfgs(
  attrs: &[Attribute],
  target_idents: &[&str],
) -> Vec<GuardedAttrList> {
  let mut out = Vec::new();
  let mut conds = Vec::new();
  for attr in attrs {
    if let Meta::List(list) = &attr.meta {
      collect_meta_list_guarded(list, target_idents, &mut conds, &mut out);
    }
  }
  out
}

fn collect_meta_list_guarded(
  list: &syn::MetaList,
  target_idents: &[&str],
  conds: &mut Vec<String>,
  out: &mut Vec<GuardedAttrList>,
) {
  // Outer derive attributes (`serde`, `arg`, `clap`, `structopt`) are matched with exact
  // `is_ident` to mirror `serde_derive` and `clap_derive` (which ignore `#[r#serde]` / `#[r#arg]`).
  if target_idents.iter().any(|ident| list.path.is_ident(ident)) {
    out.push(GuardedAttrList {
      conds: conds.clone(),
      list: list.clone(),
    });
    return;
  }
  if !path_is_ident_unraw(&list.path, "cfg_attr") {
    return;
  }
  let mut segments = split_top_level_commas(&list.tokens);
  if segments.len() < 2 {
    return;
  }
  let Some(cond) = normalize_cfg_predicate(&segments.remove(0)) else {
    return;
  };
  conds.push(cond);
  for segment in segments {
    if segment.is_empty() {
      continue;
    }
    if let Ok(Meta::List(inner)) = syn::parse2::<Meta>(segment) {
      collect_meta_list_guarded(&inner, target_idents, conds, out);
    }
  }
  conds.pop();
}

/// Simplified Boolean representation of a Rust `cfg` predicate for contradiction detection.
#[derive(Clone, Debug, PartialEq, Eq)]
enum CfgPred {
  True,
  False,
  Atom(String),
  Not(Box<CfgPred>),
  All(Vec<CfgPred>),
  Any(Vec<CfgPred>),
}

fn parse_cfg_pred(src: &str) -> CfgPred {
  let Ok(tokens) = src.parse::<TokenStream>() else {
    return CfgPred::Atom(src.to_owned());
  };
  parse_cfg_tokens(tokens)
}

fn parse_cfg_tokens(tokens: TokenStream) -> CfgPred {
  let raw = tokens.to_string();
  if raw == "true" {
    return CfgPred::True;
  }
  if raw == "false" {
    return CfgPred::False;
  }
  let Ok(meta) = syn::parse2::<Meta>(tokens.clone()) else {
    return CfgPred::Atom(format!("raw:{raw}"));
  };
  match meta {
    Meta::Path(path) => {
      if let Some(ident) = path.get_ident() {
        CfgPred::Atom(format!("ident:{}", ident.unraw()))
      } else {
        CfgPred::Atom(format!("raw:{raw}"))
      }
    }
    Meta::NameValue(nv) => {
      if let Some(ident) = nv.path.get_ident() {
        let key = ident.unraw();
        let mut expr = &nv.value;
        while let Expr::Group(group) = expr {
          if !group.attrs.is_empty() {
            break;
          }
          expr = &group.expr;
        }
        if let Expr::Lit(ExprLit {
          attrs,
          lit: Lit::Str(lit),
        }) = expr
        {
          if attrs.is_empty() {
            return CfgPred::Atom(format!("kv:{key}={}", lit.value()));
          }
        }
      }
      CfgPred::Atom(format!("raw:{raw}"))
    }
    Meta::List(list) if path_is_ident_unraw(&list.path, "all") => {
      let items: Vec<CfgPred> = split_top_level_commas(&list.tokens)
        .into_iter()
        .filter(|s| !s.is_empty())
        .map(parse_cfg_tokens)
        .collect();
      if items.is_empty() {
        CfgPred::True
      } else {
        CfgPred::All(items)
      }
    }
    Meta::List(list) if path_is_ident_unraw(&list.path, "any") => {
      let items: Vec<CfgPred> = split_top_level_commas(&list.tokens)
        .into_iter()
        .filter(|s| !s.is_empty())
        .map(parse_cfg_tokens)
        .collect();
      if items.is_empty() {
        CfgPred::False
      } else {
        CfgPred::Any(items)
      }
    }
    Meta::List(list) if path_is_ident_unraw(&list.path, "not") => {
      let mut items: Vec<TokenStream> = split_top_level_commas(&list.tokens)
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect();
      if items.len() == 1 {
        negate_pred(parse_cfg_tokens(items.remove(0)))
      } else {
        CfgPred::Atom(format!("raw:{raw}"))
      }
    }
    _ => CfgPred::Atom(format!("raw:{raw}")),
  }
}

fn negate_pred(pred: CfgPred) -> CfgPred {
  match pred {
    CfgPred::True => CfgPred::False,
    CfgPred::False => CfgPred::True,
    CfgPred::Not(inner) => *inner,
    CfgPred::Any(items) => CfgPred::All(items.into_iter().map(negate_pred).collect()),
    CfgPred::All(items) => CfgPred::Any(items.into_iter().map(negate_pred).collect()),
    atom @ CfgPred::Atom(_) => CfgPred::Not(Box::new(atom)),
  }
}

fn flatten_conjuncts(pred: CfgPred, out: &mut Vec<CfgPred>) {
  match pred {
    CfgPred::True => {}
    CfgPred::All(items) => {
      for item in items {
        flatten_conjuncts(item, out);
      }
    }
    other => out.push(other),
  }
}

/// Returns `true` when the conjunction of all `cfg` predicate slices in `groups` is provably
/// unsatisfiable (for example, contains `any()`, `P` together with `not(P)`, or nested
/// `cfg_attr` / `any` / `all` combinations with no satisfying truth assignment).
pub(crate) fn cfg_groups_contradict(groups: &[&[String]]) -> bool {
  let mut conjuncts = Vec::new();
  for group in groups {
    for raw in *group {
      flatten_conjuncts(parse_cfg_pred(raw), &mut conjuncts);
    }
  }
  let mut budget = 256usize;
  is_unsat(conjuncts, HashMap::new(), &mut budget)
}

/// Returns `true` when the conjunction of all `cfg` predicates in `premise_groups` provably
/// implies every predicate in `required` (`premises ∧ ¬r` is unsatisfiable for every `r`).
pub(crate) fn cfg_groups_imply(premise_groups: &[&[String]], required: &[String]) -> bool {
  if required.is_empty() {
    return true;
  }
  let mut base = Vec::new();
  for group in premise_groups {
    for raw in *group {
      flatten_conjuncts(parse_cfg_pred(raw), &mut base);
    }
  }
  required.iter().all(|req| {
    let mut conjuncts = base.clone();
    flatten_conjuncts(negate_pred(parse_cfg_pred(req)), &mut conjuncts);
    let mut budget = 256usize;
    is_unsat(conjuncts, HashMap::new(), &mut budget)
  })
}

fn simplify_pred(pred: CfgPred, env: &HashMap<String, bool>) -> CfgPred {
  match pred {
    CfgPred::True => CfgPred::True,
    CfgPred::False => CfgPred::False,
    CfgPred::Atom(name) => match env.get(&name) {
      Some(true) => CfgPred::True,
      Some(false) => CfgPred::False,
      None => CfgPred::Atom(name),
    },
    CfgPred::Not(inner) => match simplify_pred(*inner, env) {
      CfgPred::True => CfgPred::False,
      CfgPred::False => CfgPred::True,
      CfgPred::Not(x) => *x,
      other => negate_pred(other),
    },
    CfgPred::All(items) => {
      let mut out = Vec::new();
      for item in items {
        match simplify_pred(item, env) {
          CfgPred::False => return CfgPred::False,
          CfgPred::True => {}
          CfgPred::All(sub) => out.extend(sub),
          other => out.push(other),
        }
      }
      match out.len() {
        0 => CfgPred::True,
        1 => out.pop().expect("len == 1"),
        _ => CfgPred::All(out),
      }
    }
    CfgPred::Any(items) => {
      let mut out = Vec::new();
      for item in items {
        match simplify_pred(item, env) {
          CfgPred::True => return CfgPred::True,
          CfgPred::False => {}
          CfgPred::Any(sub) => out.extend(sub),
          other => out.push(other),
        }
      }
      match out.len() {
        0 => CfgPred::False,
        1 => out.pop().expect("len == 1"),
        _ => CfgPred::Any(out),
      }
    }
  }
}

fn first_atom(pred: &CfgPred) -> Option<String> {
  match pred {
    CfgPred::Atom(name) => Some(name.clone()),
    CfgPred::Not(inner) => first_atom(inner),
    CfgPred::All(items) | CfgPred::Any(items) => items.iter().find_map(first_atom),
    CfgPred::True | CfgPred::False => None,
  }
}

/// Unit-propagation + bounded DPLL unsatisfiability check on `CfgPred` conjuncts.
///
/// Conservatively returns `false` (possibly satisfiable) if the split budget is exhausted.
fn is_unsat(
  mut conjuncts: Vec<CfgPred>,
  mut env: HashMap<String, bool>,
  budget: &mut usize,
) -> bool {
  loop {
    let mut changed = false;
    let mut stack = Vec::new();
    for pred in conjuncts {
      flatten_conjuncts(simplify_pred(pred, &env), &mut stack);
    }
    let mut remaining = Vec::new();
    for pred in stack {
      match pred {
        CfgPred::True => {}
        CfgPred::False => return true,
        CfgPred::Atom(name) => match env.get(&name) {
          Some(false) => return true,
          Some(true) => {}
          None => {
            env.insert(name, true);
            changed = true;
          }
        },
        CfgPred::Not(inner) => match *inner {
          CfgPred::Atom(name) => match env.get(&name) {
            Some(true) => return true,
            Some(false) => {}
            None => {
              env.insert(name, false);
              changed = true;
            }
          },
          other => remaining.push(negate_pred(other)),
        },
        other => remaining.push(other),
      }
    }
    conjuncts = remaining;
    if !changed {
      break;
    }
  }

  let Some(branch_atom) = conjuncts.iter().find_map(first_atom) else {
    return false;
  };
  if *budget == 0 {
    return false;
  }
  *budget -= 1;

  let mut env_true = env.clone();
  env_true.insert(branch_atom.clone(), true);
  if !is_unsat(conjuncts.clone(), env_true, budget) {
    return false;
  }

  env.insert(branch_atom, false);
  is_unsat(conjuncts, env, budget)
}
