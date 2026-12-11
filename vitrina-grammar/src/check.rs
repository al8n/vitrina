//! Validation of `#[serde(...)]` and `#[arg(...)]` defaults under `check(serde, clap)` (§12,
//! F26, F29).

use proc_macro2::{Ident, Span, TokenStream};
use syn::{
  Data, DeriveInput, Expr, ExprPath, LitStr, PathArguments, Token, Type, ext::IdentExt,
  parse::Parser, spanned::Spanned,
};
use vitrina_codegen::{DefaultSource, FieldModel, Rule, StructModel};

use crate::{conflict, entry::CheckConfig, value};

/// Validates `#[serde(...)]` and `#[arg(...)]` attributes on `input` against `model`'s vitrina
/// defaults.
pub(crate) fn check_struct(
  input: &DeriveInput,
  model: &StructModel,
  config: CheckConfig,
) -> syn::Result<()> {
  let Data::Struct(data) = &input.data else {
    return Ok(());
  };
  let type_name = conflict::unraw(model.ident());

  if config.serde {
    check_serde_container(input, model)?;
  }

  let field_count = model.fields().len();
  for (syn_field, field_model) in data.fields.iter().zip(model.fields()) {
    let expected = ExpectedDefaults::for_field(field_model, model, field_count);
    if config.serde {
      check_serde_field(&syn_field.attrs, field_model, &type_name, &expected)?;
    }
    if config.clap {
      check_clap_field(&syn_field.attrs, field_model, &type_name, &expected)?;
    }
  }

  Ok(())
}

struct ExpectedDefaults {
  func: Option<String>,
  constant: Option<String>,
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
    let func = default.func().map(|spec| match spec.common().name() {
      Some(name) => conflict::unraw(name),
      None => {
        let s = stem.as_deref().unwrap_or("");
        conflict::unraw(&conflict::method_ident(
          &conflict::default_fn_name(s),
          Span::call_site(),
        ))
      }
    });
    let constant = default.constant().map(|spec| match spec.common().name() {
      Some(name) => conflict::unraw(name),
      None => {
        let s = stem.as_deref().unwrap_or("");
        conflict::unraw(&conflict::method_ident(
          &conflict::default_const_name(s),
          Span::call_site(),
        ))
      }
    });
    Self { func, constant }
  }
}

/// F26: refuses a container-level `#[serde(default)]` whenever any field lacks a vitrina `default`.
fn check_serde_container(input: &DeriveInput, model: &StructModel) -> syn::Result<()> {
  let has_required_field = model.fields().iter().any(|f| f.default().is_none());
  if !has_required_field {
    return Ok(());
  }
  for list in value::collect_attr_lists(&input.attrs, "serde") {
    for segment in value::split_top_level_commas(&list.tokens) {
      let Some((key_name, key_span)) = leading_ident(&segment) else {
        continue;
      };
      if key_name == "default" {
        return Err(syn::Error::new(key_span, Rule::SerdeContainerDefault));
      }
    }
  }
  Ok(())
}

fn check_serde_field(
  attrs: &[syn::Attribute],
  field: &FieldModel,
  type_name: &str,
  expected: &ExpectedDefaults,
) -> syn::Result<()> {
  for list in value::collect_attr_lists(attrs, "serde") {
    for segment in value::split_top_level_commas(&list.tokens) {
      let Some((key_name, key_span)) = leading_ident(&segment) else {
        continue;
      };
      if key_name != "default" {
        continue;
      }

      let parsed = parse_key_rhs(segment)?;
      let Some(default) = field.default() else {
        return Err(syn::Error::new(key_span, Rule::SerdeDefaultOnRequiredField));
      };

      match parsed {
        KeyRhs::Bare => {
          if !matches!(default.source(), DefaultSource::Default) {
            return Err(syn::Error::new(key_span, Rule::SerdeDefaultElsewhere));
          }
        }
        KeyRhs::Eq(rhs) => {
          let rhs_span = if rhs.is_empty() { key_span } else { rhs.span() };
          let lit: LitStr =
            syn::parse2(rhs).map_err(|_| syn::Error::new(rhs_span, Rule::SerdeDefaultElsewhere))?;
          let Some(expected_fn) = expected.func.as_deref() else {
            return Err(syn::Error::new(lit.span(), Rule::SerdeDefaultElsewhere));
          };
          let expr_path: ExprPath = lit
            .parse()
            .map_err(|_| syn::Error::new(lit.span(), Rule::SerdeDefaultElsewhere))?;
          // F26: serde splices the path into its visitor impl where `Self` is the visitor, so
          // `<Type>::default_<field>` is required (`Self::...` is refused).
          if !path_matches_type_item(&expr_path, type_name, expected_fn, false) {
            return Err(syn::Error::new(lit.span(), Rule::SerdeDefaultElsewhere));
          }
        }
        KeyRhs::Other(span) => {
          return Err(syn::Error::new(span, Rule::SerdeDefaultElsewhere));
        }
      }
    }
  }
  Ok(())
}

fn check_clap_field(
  attrs: &[syn::Attribute],
  field: &FieldModel,
  type_name: &str,
  expected: &ExpectedDefaults,
) -> syn::Result<()> {
  for list in value::collect_attr_lists(attrs, "arg") {
    for segment in value::split_top_level_commas(&list.tokens) {
      let Some((key_name, key_span)) = leading_ident(&segment) else {
        continue;
      };
      let is_typed_default = matches!(
        key_name.as_str(),
        "default_value_t" | "default_value_os_t" | "default_values_t" | "default_values_os_t"
      );
      let is_str_default = matches!(
        key_name.as_str(),
        "default_value" | "default_value_os" | "default_values" | "default_values_os"
      );
      if !is_typed_default && !is_str_default {
        continue;
      }

      let parsed = parse_key_rhs(segment)?;
      match parsed {
        KeyRhs::Bare => {
          // Bare `default_value_t` uses `Default::default()`, which agrees only with a field
          // whose vitrina default is `DefaultSource::Default`.
          let agrees = is_typed_default
            && field
              .default()
              .is_some_and(|fd| matches!(fd.source(), DefaultSource::Default));
          if !agrees {
            return Err(syn::Error::new(key_span, Rule::ClapDefaultElsewhere));
          }
        }
        KeyRhs::Eq(rhs) => {
          let rhs_span = if rhs.is_empty() { key_span } else { rhs.span() };
          let expr: Expr =
            syn::parse2(rhs).map_err(|_| syn::Error::new(rhs_span, Rule::ClapDefaultElsewhere))?;
          if !clap_expr_matches_vitrina(
            &expr,
            type_name,
            expected.constant.as_deref(),
            expected.func.as_deref(),
          ) {
            return Err(syn::Error::new(expr.span(), Rule::ClapDefaultElsewhere));
          }
        }
        KeyRhs::Other(span) => {
          return Err(syn::Error::new(span, Rule::ClapDefaultElsewhere));
        }
      }
    }
  }
  Ok(())
}

enum KeyRhs {
  Bare,
  Eq(TokenStream),
  Other(Span),
}

fn leading_ident(segment: &TokenStream) -> Option<(String, Span)> {
  let parser = |input: syn::parse::ParseStream<'_>| {
    let ident = input.call(Ident::parse_any)?;
    let _rest: TokenStream = input.parse()?;
    Ok((ident.to_string(), ident.span()))
  };
  parser.parse2(segment.clone()).ok()
}

fn parse_key_rhs(segment: TokenStream) -> syn::Result<KeyRhs> {
  let parser = |input: syn::parse::ParseStream<'_>| {
    let _ident = input.call(Ident::parse_any)?;
    if input.is_empty() {
      return Ok(KeyRhs::Bare);
    }
    if input.peek(Token![=]) {
      let _eq: Token![=] = input.parse()?;
      let rest: TokenStream = input.parse()?;
      return Ok(KeyRhs::Eq(rest));
    }
    let span = input.span();
    let _rest: TokenStream = input.parse()?;
    Ok(KeyRhs::Other(span))
  };
  parser.parse2(segment)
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
/// `<Type>::default_<field>()`, or `Self::default_<field>()` (respecting custom `name = …`).
fn clap_expr_matches_vitrina(
  expr: &Expr,
  type_name: &str,
  expected_const: Option<&str>,
  expected_fn: Option<&str>,
) -> bool {
  match unwrap_expr(expr) {
    Expr::Path(ep) => expected_const
      .is_some_and(|const_name| path_matches_type_item(ep, type_name, const_name, true)),
    Expr::Call(call) if call.attrs.is_empty() && call.args.is_empty() => {
      if let Expr::Path(ep) = unwrap_expr(&call.func) {
        expected_fn.is_some_and(|fn_name| path_matches_type_item(ep, type_name, fn_name, true))
      } else {
        false
      }
    }
    _ => false,
  }
}

/// Returns whether `ep` names `<Type>::<item_name>` (or `Self::<item_name>` when `allow_self`),
/// including module-qualified paths (`crate::Pool::default_size`), turbofish generics
/// (`Pool::<T>::default_size`), and angle-bracketed qualified types (`<Pool<T>>::default_size`).
fn path_matches_type_item(
  ep: &ExprPath,
  type_name: &str,
  item_name: &str,
  allow_self: bool,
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
      let prev = &ep.path.segments[ep.path.segments.len() - 2];
      let prev_name = conflict::unraw(&prev.ident);
      if prev_name == "Self" {
        allow_self
          && ep.path.leading_colon.is_none()
          && ep.path.segments.len() == 2
          && matches!(prev.arguments, PathArguments::None)
      } else {
        prev_name == type_name && !matches!(prev.arguments, PathArguments::Parenthesized(_))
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
      let Some(seg) = tp.path.segments.last() else {
        return false;
      };
      let seg_name = conflict::unraw(&seg.ident);
      if seg_name == "Self" {
        allow_self
          && tp.path.leading_colon.is_none()
          && tp.path.segments.len() == 1
          && matches!(seg.arguments, PathArguments::None)
      } else {
        seg_name == type_name && !matches!(seg.arguments, PathArguments::Parenthesized(_))
      }
    }
  }
}
