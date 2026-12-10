//! Options-pattern helpers: the `default_<field>()` function and `DEFAULT_<FIELD>` constant
//! generated from a field's `FieldDefault` (§12, F13).
//!
//! When either is generated, constructors and `Default` reference it instead of repeating the
//! default expression, keeping one source of truth across `new`, `Default`, serde and clap.

use proc_macro2::{Ident, TokenStream};
use quote::{ToTokens, quote};
use syn::{ExprPath, Visibility};

use super::{
  FieldCx, deprecation_attrs, existence_predicates, has_deprecated_attr,
  method::{Method, Receiver, doc_attrs, method_docs},
  names::{Registry, default_const_name, default_fn_name, method_ident},
};
use crate::{
  ModelError,
  model::{DefaultConstSpec, DefaultFnSpec, DefaultSource, FieldDefault},
};

/// Emits a field's generated default constant and default function, if its `FieldDefault` asks for
/// either.
pub(super) fn emit(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
) -> Result<(), ModelError> {
  let Some(default) = cx.field.default() else {
    return Ok(());
  };

  let ty = cx.ty();
  let label = cx.stem.as_deref().unwrap_or("this field");
  let field_deprecated = deprecation_attrs(cx.field.attrs());

  let const_ident = if let Some(spec) = default.constant() {
    let name = const_name(cx, spec)?;
    names.take(&name, cx.site(), cx.cfgs())?;
    let common = spec.common();
    let cfgs = cx.cfgs();
    let docs = doc_attrs(&method_docs(
      cx.field.docs(),
      common,
      format!("The default value of `{label}`."),
    ));
    let mut attrs = field_deprecated.clone();
    attrs.extend(common.attrs().iter().map(ToTokens::to_token_stream));
    let vis = common.vis().unwrap_or(cx.item.vis);
    let value = source_expr(default.source());
    out.push(quote! {
      #(#cfgs)*
      #docs
      #(#attrs)*
      #vis const #name: #ty = #value;
    });
    // Only reuse `Self::DEFAULT_X` from `default_x()` when the constant has no extra `#[cfg]`
    // predicates of its own beyond the field's existence `cfg`.
    existence_predicates(&[common.attrs()])
      .is_empty()
      .then_some(name)
  } else {
    None
  };

  if let Some(spec) = default.func() {
    let name = fn_name(cx, spec)?;
    names.take(&name, cx.site(), cx.cfgs())?;
    let common = spec.common();
    // F13: the default function is private by default; `vis = …` overrides it.
    let private = Visibility::Inherited;
    let vis = common.vis().unwrap_or(&private);
    let const_deprecated = default
      .constant()
      .is_some_and(|c| has_deprecated_attr(c.common().attrs()));
    let mut attrs = field_deprecated;
    if (!attrs.is_empty() || const_deprecated) && const_ident.is_some() {
      attrs.push(quote!(#[allow(deprecated)]));
    }
    attrs.extend(common.attrs().iter().map(ToTokens::to_token_stream));

    let mut predicates = Vec::new();
    let body = match &const_ident {
      Some(const_ident) => quote!(Self::#const_ident),
      None => {
        if matches!(default.source(), DefaultSource::Default)
          && cx.field.mentions_param(cx.item.generics)
        {
          predicates.push(quote!(#ty: ::core::default::Default));
        }
        source_expr(default.source())
      }
    };
    predicates.extend(common.bounds().iter().map(ToTokens::to_token_stream));

    let method = Method {
      cfgs: cx.cfgs(),
      docs: method_docs(
        cx.field.docs(),
        common,
        format!("Returns the default value of `{label}`."),
      ),
      attrs,
      vis,
      constness: common.constness().unwrap_or(false),
      name,
      generics: TokenStream::new(),
      receiver: Receiver::None,
      params: TokenStream::new(),
      ret: quote!(-> #ty),
      predicates,
      body,
    };
    out.push(method.into_token_stream());
  }

  Ok(())
}

/// The expression and required `where`-clause bounds for initialising a field from `FieldDefault`.
pub(super) struct DefaultInit {
  /// The initialiser expression (`Self::DEFAULT_X`, `Self::default_x()`, or the raw source).
  pub expr: TokenStream,
  /// Predicates required by the selected expression (inferred `Default` bound and any explicit
  /// `bound = …` on a called `default_x()` helper).
  pub bounds: Vec<TokenStream>,
}

/// Returns the expression and required `where` predicates for initialising a field from `default`
/// inside a constructor or `Default::default()` (F13).
///
/// Helpers carrying their own existence `#[cfg]` predicates in `common().attrs()` are not called
/// from unconditionally-emitted initialisers so disabling the helper's cfg never breaks callers.
pub(super) fn default_init(
  cx: &FieldCx<'_>,
  default: &FieldDefault,
  in_const: bool,
) -> Result<DefaultInit, ModelError> {
  let ty = cx.ty();
  let mentions_param = cx.field.mentions_param(cx.item.generics);
  let const_spec = default
    .constant()
    .filter(|spec| existence_predicates(&[spec.common().attrs()]).is_empty());
  let func_spec = default
    .func()
    .filter(|spec| existence_predicates(&[spec.common().attrs()]).is_empty());
  let trait_bound =
    (matches!(default.source(), DefaultSource::Default) && const_spec.is_none() && mentions_param)
      .then(|| quote!(#ty: ::core::default::Default));

  if in_const {
    if let Some(spec) = const_spec {
      let name = const_name(cx, spec)?;
      return Ok(DefaultInit {
        expr: quote!(Self::#name),
        bounds: Vec::new(),
      });
    }
    if let Some(spec) = func_spec {
      let name = fn_name(cx, spec)?;
      let mut bounds: Vec<TokenStream> = trait_bound.into_iter().collect();
      bounds.extend(spec.common().bounds().iter().map(ToTokens::to_token_stream));
      return Ok(DefaultInit {
        expr: quote!(Self::#name()),
        bounds,
      });
    }
  } else {
    if let Some(spec) = func_spec {
      let name = fn_name(cx, spec)?;
      let mut bounds: Vec<TokenStream> = trait_bound.into_iter().collect();
      bounds.extend(spec.common().bounds().iter().map(ToTokens::to_token_stream));
      return Ok(DefaultInit {
        expr: quote!(Self::#name()),
        bounds,
      });
    }
    if let Some(spec) = const_spec {
      let name = const_name(cx, spec)?;
      return Ok(DefaultInit {
        expr: quote!(Self::#name),
        bounds: Vec::new(),
      });
    }
  }

  let bounds = (matches!(default.source(), DefaultSource::Default) && mentions_param)
    .then(|| quote!(#ty: ::core::default::Default))
    .into_iter()
    .collect();
  Ok(DefaultInit {
    expr: source_expr(default.source()),
    bounds,
  })
}

/// Returns the bare callee path if `default_init` will emit a direct `#path()` call rather than
/// calling a generated `Self::DEFAULT_X` or `Self::default_x()` helper.
pub(super) fn raw_default_path(default: &FieldDefault) -> Option<&ExprPath> {
  let has_uncond_const = default
    .constant()
    .is_some_and(|spec| existence_predicates(&[spec.common().attrs()]).is_empty());
  let has_uncond_func = default
    .func()
    .is_some_and(|spec| existence_predicates(&[spec.common().attrs()]).is_empty());
  if has_uncond_const || has_uncond_func {
    return None;
  }
  match default.source() {
    DefaultSource::Path(path) => Some(path),
    _ => None,
  }
}

/// Evaluates `source` directly as an expression.
pub(super) fn source_expr(source: &DefaultSource) -> TokenStream {
  match source {
    DefaultSource::Default => quote!(::core::default::Default::default()),
    DefaultSource::Path(path) => quote!(#path()),
    DefaultSource::Value(expr) => quote!(#expr),
  }
}

fn fn_name(cx: &FieldCx<'_>, spec: &DefaultFnSpec) -> Result<Ident, ModelError> {
  match spec.common().name() {
    Some(name) => Ok(name.clone()),
    None => Ok(method_ident(&default_fn_name(cx.stem()?), cx.span())),
  }
}

fn const_name(cx: &FieldCx<'_>, spec: &DefaultConstSpec) -> Result<Ident, ModelError> {
  match spec.common().name() {
    Some(name) => Ok(name.clone()),
    None => Ok(method_ident(&default_const_name(cx.stem()?), cx.span())),
  }
}
