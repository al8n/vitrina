//! Validation of `#[serde(...)]` and `#[arg(...)]`/`#[clap(...)]`/`#[structopt(...)]` defaults
//! under `check(serde, clap)` (§12, F26, F29).

use proc_macro2::{Ident, Span, TokenStream, TokenTree};
use syn::{
  Data, DeriveInput, Expr, ExprLit, ExprPath, GenericArgument, GenericParam, Generics, Lit, LitStr,
  PathArguments, Stmt, Token, Type, ext::IdentExt, parenthesized, parse::ParseStream,
  parse::Parser, punctuated::Punctuated, spanned::Spanned, token,
};
use vitrina_codegen::{DefaultSource, FieldModel, Rule, StructModel};

use crate::{conflict, entry::CheckConfig, value};

/// Validates `#[serde(...)]` and `#[arg(...)]`/`#[clap(...)]` attributes on `input` against
/// `model`'s vitrina defaults.
pub(crate) fn check_struct(
  input: &DeriveInput,
  model: &StructModel,
  config: CheckConfig,
) -> syn::Result<()> {
  let Data::Struct(data) = &input.data else {
    return Ok(());
  };
  let type_name = conflict::unraw(model.ident());
  let generics = model.generics();
  let mut item_cfgs = value::derive_known_cfgs(input);
  item_cfgs.extend(value::cfg_attr_cfg_keys(&input.attrs));

  if config.serde {
    check_serde_container(input, &data.fields, model, &item_cfgs)?;
  }

  let field_count = model.fields().len();
  for (syn_field, field_model) in data.fields.iter().zip(model.fields()) {
    let field_cfgs = value::existence_cfg_keys(&[syn_field.attrs.as_slice()]);
    let expected = ExpectedDefaults::for_field(field_model, model, field_count);
    if config.serde {
      check_serde_field(
        &item_cfgs,
        &field_cfgs,
        &syn_field.attrs,
        field_model,
        &type_name,
        generics,
        &expected,
      )?;
    }
    if config.clap {
      check_clap_field(
        &item_cfgs,
        &field_cfgs,
        &syn_field.attrs,
        field_model,
        &type_name,
        generics,
        &expected,
      )?;
    }
  }

  Ok(())
}

struct ExpectedHelper {
  name: String,
  cfgs: Vec<String>,
}

impl ExpectedHelper {
  /// Returns the helper name unless its existence guard provably contradicts the reference's
  /// active configuration (e.g. `cfg(any())` or `not(wire)` vs `wire`).
  ///
  /// When a helper carries a satisfiable feature gate such as `cfg(feature = "serde")`, rustc
  /// expands an outer `#[cfg_attr(feature = "serde", serde(default = ...))]` before the derive
  /// runs, leaving an unguarded reference alongside the gated helper. Accepting satisfiable
  /// feature-gated helpers avoids rejecting valid derives while still rejecting missing and
  /// provably disabled helpers immediately.
  fn active_under(&self, ctx_cfgs: &[&[String]]) -> Option<&str> {
    let mut groups = ctx_cfgs.to_vec();
    groups.push(self.cfgs.as_slice());
    (!value::cfg_groups_contradict(&groups)).then_some(self.name.as_str())
  }
}

struct ExpectedDefaults {
  func: Option<ExpectedHelper>,
  constant: Option<ExpectedHelper>,
}

impl ExpectedDefaults {
  fn for_field(field: &FieldModel, model: &StructModel, field_count: usize) -> Self {
    let Some(default) = field.default() else {
      return Self {
        func: None,
        constant: None,
      };
    };
    let stem = conflict::field_stem(field, model.shape(), field_count);
    let func = default.func().map(|spec| {
      let name = match spec.common().name() {
        Some(name) => conflict::unraw(name),
        None => {
          let s = stem.as_deref().unwrap_or("");
          conflict::unraw(&conflict::method_ident(
            &conflict::default_fn_name(s),
            Span::call_site(),
          ))
        }
      };
      let cfgs = value::existence_cfg_keys(&[spec.common().attrs()]);
      ExpectedHelper { name, cfgs }
    });
    let constant = default.constant().map(|spec| {
      let name = match spec.common().name() {
        Some(name) => conflict::unraw(name),
        None => {
          let s = stem.as_deref().unwrap_or("");
          conflict::unraw(&conflict::method_ident(
            &conflict::default_const_name(s),
            Span::call_site(),
          ))
        }
      };
      let cfgs = value::existence_cfg_keys(&[spec.common().attrs()]);
      ExpectedHelper { name, cfgs }
    });
    Self { func, constant }
  }
}

/// F26: refuses a container-level `#[serde(default)]` whenever any required field can coexist
/// with the attribute's `cfg_attr` conditions.
fn check_serde_container(
  input: &DeriveInput,
  syn_fields: &syn::Fields,
  model: &StructModel,
  item_cfgs: &[String],
) -> syn::Result<()> {
  let required_field_cfgs: Vec<Vec<String>> = syn_fields
    .iter()
    .zip(model.fields())
    .filter(|(_, f)| f.default().is_none())
    .map(|(sf, _)| value::existence_cfg_keys(&[sf.attrs.as_slice()]))
    .collect();
  if required_field_cfgs.is_empty() {
    return Ok(());
  }

  for guarded in value::collect_attr_lists_with_cfgs(&input.attrs, &["serde"]) {
    let items = parse_serde_items(&guarded.list.tokens);
    for item in items {
      if item.key != "default" {
        continue;
      }
      let applies_to_required = required_field_cfgs
        .iter()
        .any(|field_cfgs| !value::cfg_groups_contradict(&[item_cfgs, &guarded.conds, field_cfgs]));
      if applies_to_required {
        return Err(syn::Error::new(item.key_span, Rule::SerdeContainerDefault));
      }
    }
  }
  Ok(())
}

fn check_serde_field(
  item_cfgs: &[String],
  field_cfgs: &[String],
  attrs: &[syn::Attribute],
  field: &FieldModel,
  type_name: &str,
  generics: &Generics,
  expected: &ExpectedDefaults,
) -> syn::Result<()> {
  for guarded in value::collect_attr_lists_with_cfgs(attrs, &["serde"]) {
    let ctx_cfgs = [item_cfgs, field_cfgs, guarded.conds.as_slice()];
    if value::cfg_groups_contradict(&ctx_cfgs) {
      continue;
    }
    for item in parse_serde_items(&guarded.list.tokens) {
      if item.key != "default" {
        continue;
      }

      let Some(default) = field.default() else {
        return Err(syn::Error::new(
          item.key_span,
          Rule::SerdeDefaultOnRequiredField,
        ));
      };

      match item.rhs {
        SerdeRhs::Bare => {
          if !matches!(default.source(), DefaultSource::Default) {
            return Err(syn::Error::new(item.key_span, Rule::SerdeDefaultElsewhere));
          }
        }
        SerdeRhs::Eq(expr) => {
          let Some(lit) = extract_lit_str(&expr) else {
            return Err(syn::Error::new(expr.span(), Rule::SerdeDefaultElsewhere));
          };
          let Some(expected_fn) = expected
            .func
            .as_ref()
            .and_then(|helper| helper.active_under(&ctx_cfgs))
          else {
            return Err(syn::Error::new(lit.span(), Rule::SerdeDefaultElsewhere));
          };
          let expr_path: ExprPath = lit
            .parse()
            .map_err(|_| syn::Error::new(lit.span(), Rule::SerdeDefaultElsewhere))?;
          // F26: serde splices the path into its visitor impl where `Self` is the visitor, so
          // `<Type>::default_<field>` is required (`Self::...` is refused).
          if !path_matches_type_item(&expr_path, type_name, generics, expected_fn, false) {
            return Err(syn::Error::new(lit.span(), Rule::SerdeDefaultElsewhere));
          }
        }
        SerdeRhs::Other(span) => {
          return Err(syn::Error::new(span, Rule::SerdeDefaultElsewhere));
        }
      }
    }
  }
  Ok(())
}

fn check_clap_field(
  item_cfgs: &[String],
  field_cfgs: &[String],
  attrs: &[syn::Attribute],
  field: &FieldModel,
  type_name: &str,
  generics: &Generics,
  expected: &ExpectedDefaults,
) -> syn::Result<()> {
  for guarded in value::collect_attr_lists_with_cfgs(attrs, &["arg", "clap", "structopt"]) {
    let ctx_cfgs = [item_cfgs, field_cfgs, guarded.conds.as_slice()];
    if value::cfg_groups_contradict(&ctx_cfgs) {
      continue;
    }
    let active_const = expected
      .constant
      .as_ref()
      .and_then(|helper| helper.active_under(&ctx_cfgs));
    let active_fn = expected
      .func
      .as_ref()
      .and_then(|helper| helper.active_under(&ctx_cfgs));

    for item in parse_clap_items(&guarded.list.tokens) {
      let is_typed_default = matches!(
        item.key.as_str(),
        "default_value_t" | "default_value_os_t" | "default_values_t" | "default_values_os_t"
      );
      let is_str_default = matches!(
        item.key.as_str(),
        "default_value" | "default_value_os" | "default_values" | "default_values_os"
      );
      if !is_typed_default && !is_str_default {
        continue;
      }

      match item.rhs {
        ClapRhs::Bare => {
          // Clap accepts bare form only for singular `default_value_t` / `default_value_os_t`,
          // which call `Default::default()` and agree only with `DefaultSource::Default`.
          let allows_bare = matches!(item.key.as_str(), "default_value_t" | "default_value_os_t");
          let agrees = allows_bare
            && field
              .default()
              .is_some_and(|fd| matches!(fd.source(), DefaultSource::Default));
          if !agrees {
            return Err(syn::Error::new(item.key_span, Rule::ClapDefaultElsewhere));
          }
        }
        ClapRhs::Eq(expr) => {
          if !clap_expr_matches_vitrina(&expr, type_name, generics, active_const, active_fn) {
            return Err(syn::Error::new(expr.span(), Rule::ClapDefaultElsewhere));
          }
        }
        ClapRhs::Call(paren_span, args) => {
          if is_str_default && args.len() == 1 {
            if !clap_expr_matches_vitrina(&args[0], type_name, generics, active_const, active_fn) {
              return Err(syn::Error::new(args[0].span(), Rule::ClapDefaultElsewhere));
            }
          } else {
            return Err(syn::Error::new(paren_span, Rule::ClapDefaultElsewhere));
          }
        }
        ClapRhs::Malformed(span) => {
          return Err(syn::Error::new(span, Rule::ClapDefaultElsewhere));
        }
      }
    }
  }
  Ok(())
}

struct SerdeAttrItem {
  key: String,
  key_span: Span,
  rhs: SerdeRhs,
}

enum SerdeRhs {
  Bare,
  Eq(Box<Expr>),
  Other(Span),
}

fn parse_serde_items(tokens: &TokenStream) -> Vec<SerdeAttrItem> {
  let mut items = Vec::new();
  let parser = |input: ParseStream<'_>| -> syn::Result<()> {
    while !input.is_empty() {
      let Ok(key_ident) = input.call(Ident::parse_any) else {
        skip_to_next_comma(input);
        consume_optional_comma(input);
        continue;
      };
      let key = key_ident.to_string();
      let key_span = key_ident.span();
      let rhs = if input.is_empty() || input.peek(Token![,]) {
        SerdeRhs::Bare
      } else if input.peek(Token![=]) {
        let eq: Token![=] = input.parse()?;
        match input.parse::<Expr>() {
          Ok(expr) => {
            if !input.is_empty() && !input.peek(Token![,]) {
              let span = input.span();
              skip_to_next_comma(input);
              SerdeRhs::Other(span)
            } else {
              SerdeRhs::Eq(Box::new(expr))
            }
          }
          Err(_) => {
            skip_to_next_comma(input);
            SerdeRhs::Other(eq.span)
          }
        }
      } else if input.peek(token::Paren) {
        let content;
        let paren = parenthesized!(content in input);
        let _: TokenStream = content.parse()?;
        if !input.is_empty() && !input.peek(Token![,]) {
          skip_to_next_comma(input);
        }
        SerdeRhs::Other(paren.span.join())
      } else {
        let span = input.span();
        skip_to_next_comma(input);
        SerdeRhs::Other(span)
      };
      items.push(SerdeAttrItem { key, key_span, rhs });
      consume_optional_comma(input);
    }
    Ok(())
  };
  let _ = parser.parse2(tokens.clone());
  items
}

struct ClapAttrItem {
  key: String,
  key_span: Span,
  rhs: ClapRhs,
}

enum ClapRhs {
  Bare,
  Eq(Box<Expr>),
  Call(Span, Vec<Expr>),
  Malformed(Span),
}

fn parse_clap_items(tokens: &TokenStream) -> Vec<ClapAttrItem> {
  let mut items = Vec::new();
  let parser = |input: ParseStream<'_>| -> syn::Result<()> {
    while !input.is_empty() {
      let Ok(key_ident) = input.call(Ident::parse_any) else {
        skip_to_next_comma(input);
        consume_optional_comma(input);
        continue;
      };
      // Clap forwards raw identifiers as builder method calls (`.r#default_value(...)`), so
      // normalize with `unraw()` while retaining the original token span.
      let key = conflict::unraw(&key_ident);
      let key_span = key_ident.span();
      let rhs = if input.is_empty() || input.peek(Token![,]) {
        ClapRhs::Bare
      } else if input.peek(Token![=]) {
        let eq: Token![=] = input.parse()?;
        match input.parse::<Expr>() {
          Ok(expr) => {
            if !input.is_empty() && !input.peek(Token![,]) {
              let span = input.span();
              skip_to_next_comma(input);
              ClapRhs::Malformed(span)
            } else {
              ClapRhs::Eq(Box::new(expr))
            }
          }
          Err(_) => {
            skip_to_next_comma(input);
            ClapRhs::Malformed(eq.span)
          }
        }
      } else if input.peek(token::Paren) {
        let content;
        let paren = parenthesized!(content in input);
        let paren_span = paren.span.join();
        let parsed_args = Punctuated::<Expr, Token![,]>::parse_terminated(&content);
        if !input.is_empty() && !input.peek(Token![,]) {
          let span = input.span();
          skip_to_next_comma(input);
          ClapRhs::Malformed(span)
        } else {
          match parsed_args {
            Ok(args) => ClapRhs::Call(paren_span, args.into_iter().collect()),
            Err(_) => ClapRhs::Malformed(paren_span),
          }
        }
      } else {
        let span = input.span();
        skip_to_next_comma(input);
        ClapRhs::Malformed(span)
      };
      items.push(ClapAttrItem { key, key_span, rhs });
      consume_optional_comma(input);
    }
    Ok(())
  };
  let _ = parser.parse2(tokens.clone());
  items
}

fn skip_to_next_comma(input: ParseStream<'_>) {
  while !input.is_empty() && !input.peek(Token![,]) {
    let _ = input.parse::<TokenTree>();
  }
}

fn consume_optional_comma(input: ParseStream<'_>) {
  if input.peek(Token![,]) {
    let _ = input.parse::<Token![,]>();
  }
}

fn extract_lit_str(mut expr: &Expr) -> Option<&LitStr> {
  while let Expr::Group(group) = expr {
    if !group.attrs.is_empty() {
      return None;
    }
    expr = &group.expr;
  }
  match expr {
    Expr::Lit(ExprLit {
      attrs,
      lit: Lit::Str(lit),
    }) if attrs.is_empty() => Some(lit),
    _ => None,
  }
}

fn unwrap_expr(mut expr: &Expr) -> &Expr {
  loop {
    match expr {
      Expr::Group(group) if group.attrs.is_empty() => expr = &group.expr,
      Expr::Paren(paren) if paren.attrs.is_empty() => expr = &paren.expr,
      _ => return expr,
    }
  }
}

fn unwrap_type(mut ty: &Type) -> &Type {
  loop {
    match ty {
      Type::Group(group) => ty = &group.elem,
      Type::Paren(paren) => ty = &paren.elem,
      _ => return ty,
    }
  }
}

/// F26 / F29: accepts `<Type>::DEFAULT_<FIELD>`, `Self::DEFAULT_<FIELD>`,
/// `<Type>::default_<field>()`, or `Self::default_<field>()` (respecting custom `name = …` and
/// declaring generic parameters).
fn clap_expr_matches_vitrina(
  expr: &Expr,
  type_name: &str,
  generics: &Generics,
  expected_const: Option<&str>,
  expected_fn: Option<&str>,
) -> bool {
  match unwrap_expr(expr) {
    Expr::Path(ep) => expected_const
      .is_some_and(|const_name| path_matches_type_item(ep, type_name, generics, const_name, true)),
    Expr::Call(call) if call.attrs.is_empty() && call.args.is_empty() => {
      if let Expr::Path(ep) = unwrap_expr(&call.func) {
        expected_fn
          .is_some_and(|fn_name| path_matches_type_item(ep, type_name, generics, fn_name, true))
      } else {
        false
      }
    }
    _ => false,
  }
}

/// Returns whether `ep` names `<Type>::<item_name>` (or `Self::<item_name>` for clap).
///
/// For clap (`is_clap`), only unambiguous local paths (`Self::…`, `<Self>::…`, `<Type>::…`,
/// `<Type>::<generics>::…`, `<<Type><generics>>::…`) are accepted so a same-named type in another
/// module cannot silently supply a different default. For serde (`!is_clap`), module-qualified
/// paths ending in `<Type>::<item_name>` are accepted per F26 (`Self::…` is refused). Both reject
/// explicit generic substitutions that select another specialization.
fn path_matches_type_item(
  ep: &ExprPath,
  type_name: &str,
  generics: &Generics,
  item_name: &str,
  is_clap: bool,
) -> bool {
  if !ep.attrs.is_empty() {
    return false;
  }
  let Some(last) = ep.path.segments.last() else {
    return false;
  };
  if conflict::unraw(&last.ident) != item_name || !matches!(last.arguments, PathArguments::None) {
    return false;
  }

  match &ep.qself {
    None => {
      if ep.path.segments.len() < 2 {
        return false;
      }
      if !ep
        .path
        .segments
        .iter()
        .take(ep.path.segments.len() - 2)
        .all(|seg| matches!(seg.arguments, PathArguments::None))
      {
        return false;
      }
      let prev = &ep.path.segments[ep.path.segments.len() - 2];
      let prev_name = conflict::unraw(&prev.ident);
      if prev_name == "Self" {
        is_clap
          && ep.path.leading_colon.is_none()
          && ep.path.segments.len() == 2
          && matches!(prev.arguments, PathArguments::None)
      } else {
        if is_clap && (ep.path.leading_colon.is_some() || ep.path.segments.len() != 2) {
          return false;
        }
        prev_name == type_name && type_args_match_generics(&prev.arguments, generics, false)
      }
    }
    Some(qself) => {
      if qself.position != 0 || qself.as_token.is_some() || ep.path.segments.len() != 1 {
        return false;
      }
      let Type::Path(tp) = unwrap_type(&qself.ty) else {
        return false;
      };
      if tp.qself.is_some() {
        return false;
      }
      if !tp
        .path
        .segments
        .iter()
        .take(tp.path.segments.len().saturating_sub(1))
        .all(|seg| matches!(seg.arguments, PathArguments::None))
      {
        return false;
      }
      let Some(seg) = tp.path.segments.last() else {
        return false;
      };
      let seg_name = conflict::unraw(&seg.ident);
      if seg_name == "Self" {
        is_clap
          && tp.path.leading_colon.is_none()
          && tp.path.segments.len() == 1
          && matches!(seg.arguments, PathArguments::None)
      } else {
        if is_clap && (tp.path.leading_colon.is_some() || tp.path.segments.len() != 1) {
          return false;
        }
        seg_name == type_name && type_args_match_generics(&seg.arguments, generics, true)
      }
    }
  }
}

/// Verifies that generic arguments written on `<Type>` preserve the declaring `generics` rather
/// than specializing a lifetime, type, or const parameter to another value.
fn type_args_match_generics(args: &PathArguments, generics: &Generics, in_type_pos: bool) -> bool {
  let mut declared_lifetimes = Vec::new();
  let mut declared_tc = Vec::new();
  for param in &generics.params {
    match param {
      GenericParam::Lifetime(lt) => declared_lifetimes.push(lt),
      GenericParam::Type(_) | GenericParam::Const(_) => declared_tc.push(param),
    }
  }

  match args {
    PathArguments::None => {
      // In `<Pool>::item` type position, omitting type/const arguments applies any generic
      // defaults rather than forwarding `Self`'s parameters.
      !in_type_pos || declared_tc.is_empty()
    }
    PathArguments::Parenthesized(_) => false,
    PathArguments::AngleBracketed(ab) => {
      let mut lt_args = Vec::new();
      let mut tc_args = Vec::new();
      for arg in &ab.args {
        match arg {
          GenericArgument::Lifetime(lt) => {
            if !tc_args.is_empty() {
              return false;
            }
            lt_args.push(lt);
          }
          GenericArgument::Type(_) | GenericArgument::Const(_) => {
            tc_args.push(arg);
          }
          _ => return false,
        }
      }

      if !lt_args.is_empty() {
        if lt_args.len() != declared_lifetimes.len() {
          return false;
        }
        for (lt_arg, lt_param) in lt_args.iter().zip(&declared_lifetimes) {
          let arg_name = conflict::unraw(&lt_arg.ident);
          let param_name = conflict::unraw(&lt_param.lifetime.ident);
          if arg_name != "_" && arg_name != param_name {
            return false;
          }
        }
      }

      if tc_args.len() != declared_tc.len() {
        return false;
      }

      for (arg, param) in tc_args.iter().zip(&declared_tc) {
        match param {
          GenericParam::Type(tp) => {
            if !generic_arg_matches_type_param(arg, &tp.ident) {
              return false;
            }
          }
          GenericParam::Const(cp) => {
            if !generic_arg_matches_const_param(arg, &cp.ident) {
              return false;
            }
          }
          GenericParam::Lifetime(_) => unreachable!(),
        }
      }
      true
    }
  }
}

fn generic_arg_matches_type_param(arg: &GenericArgument, param_ident: &Ident) -> bool {
  let GenericArgument::Type(ty) = arg else {
    return false;
  };
  type_matches_param_or_infer(ty, param_ident)
}

fn generic_arg_matches_const_param(arg: &GenericArgument, param_ident: &Ident) -> bool {
  match arg {
    // `syn` parses an unbraced const generic argument `N` or `_` as `GenericArgument::Type`.
    GenericArgument::Type(ty) => type_matches_param_or_infer(ty, param_ident),
    GenericArgument::Const(expr) => const_expr_matches_param(expr, param_ident),
    _ => false,
  }
}

fn type_matches_param_or_infer(ty: &Type, param_ident: &Ident) -> bool {
  match unwrap_type(ty) {
    Type::Infer(_) => true,
    Type::Path(tp) => {
      if tp.qself.is_some() || tp.path.leading_colon.is_some() || tp.path.segments.len() != 1 {
        return false;
      }
      let seg = &tp.path.segments[0];
      matches!(seg.arguments, PathArguments::None)
        && conflict::unraw(&seg.ident) == conflict::unraw(param_ident)
    }
    _ => false,
  }
}

fn const_expr_matches_param(expr: &Expr, param_ident: &Ident) -> bool {
  let mut cur = unwrap_expr(expr);
  while let Expr::Block(block) = cur {
    if !block.attrs.is_empty() || block.label.is_some() || block.block.stmts.len() != 1 {
      return false;
    }
    let Stmt::Expr(inner, None) = &block.block.stmts[0] else {
      return false;
    };
    cur = unwrap_expr(inner);
  }
  match cur {
    Expr::Path(ep) => {
      if !ep.attrs.is_empty()
        || ep.qself.is_some()
        || ep.path.leading_colon.is_some()
        || ep.path.segments.len() != 1
      {
        return false;
      }
      let seg = &ep.path.segments[0];
      matches!(seg.arguments, PathArguments::None)
        && conflict::unraw(&seg.ident) == conflict::unraw(param_ident)
    }
    _ => false,
  }
}
