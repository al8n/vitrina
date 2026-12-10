//! Options-pattern helpers: the `default_<field>()` function and `DEFAULT_<FIELD>` constant
//! generated from a field's `FieldDefault` (§12, F13).
//!
//! When either is generated, constructors and `Default` reference it instead of repeating the
//! default expression, keeping one source of truth across `new`, `Default`, serde and clap.

use proc_macro2::{Ident, TokenStream};
use quote::{ToTokens, quote};
use syn::Visibility;

use super::{
  FieldCx,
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
  let field_deprecated: Vec<TokenStream> = cx
    .field
    .attrs()
    .iter()
    .filter(|attr| attr.path().is_ident("deprecated"))
    .map(ToTokens::to_token_stream)
    .collect();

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
    Some(name)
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
    let mut attrs = field_deprecated;
    if !attrs.is_empty() && const_ident.is_some() {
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

/// Returns the expression that initialises a field from `default` inside a constructor or
/// `Default::default()`: references the field's generated constant or function when present (F13),
/// otherwise evaluates the source directly.
pub(super) fn default_expr(
  cx: &FieldCx<'_>,
  default: &FieldDefault,
  in_const: bool,
) -> Result<TokenStream, ModelError> {
  if in_const {
    if let Some(spec) = default.constant() {
      let name = const_name(cx, spec)?;
      return Ok(quote!(Self::#name));
    }
    if let Some(spec) = default.func() {
      let name = fn_name(cx, spec)?;
      return Ok(quote!(Self::#name()));
    }
  } else {
    if let Some(spec) = default.func() {
      let name = fn_name(cx, spec)?;
      return Ok(quote!(Self::#name()));
    }
    if let Some(spec) = default.constant() {
      let name = const_name(cx, spec)?;
      return Ok(quote!(Self::#name));
    }
  }
  Ok(source_expr(default.source()))
}

/// Evaluates `source` directly as an expression.
pub(super) fn source_expr(source: &DefaultSource) -> TokenStream {
  match source {
    DefaultSource::Default => quote!(::core::default::Default::default()),
    DefaultSource::Path(path) => quote!(#path()),
    DefaultSource::Value(expr) => quote!(#expr),
  }
}

/// Whether initialising a field from `default` needs `FieldTy: Default` in scope.
pub(super) fn default_needs_trait_bound(default: &FieldDefault) -> bool {
  matches!(default.source(), DefaultSource::Default) && default.constant().is_none()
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
