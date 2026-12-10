//! Constructors: `new`, `try_new` and named constructors (§9, F18, F23, §21.1).
//!
//! Parameters keep the fields' declaration order, followed by the constructor's `args(...)`.
//! An `option`-shaped field parameter takes the whole `Option<T>` (§21.1). A `#[cfg]`-gated field
//! carries its `#[cfg]` onto both its parameter and its struct-literal initialiser (F23).

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};

use super::{
  FieldCx,
  method::{Method, Receiver},
  names::{Registry, method_ident},
  options,
};
use crate::{
  EntrySite, ModelError, Rule, Site,
  model::{
    Conversion, CtorModel, CtorRole, FieldIdent, Init, StructModel, StructShape,
    merge::{is_parameter, role_for},
  },
};

/// Emits every constructor declared on `model`.
pub(super) fn emit(
  model: &StructModel,
  fields: &[FieldCx<'_>],
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
) -> Result<(), ModelError> {
  let has_deprecated = fields.iter().any(|cx| {
    cx.field
      .attrs()
      .iter()
      .any(|attr| attr.path().is_ident("deprecated"))
  });

  for (ctor_index, ctor) in model.ctors().iter().enumerate() {
    emit_one(model, fields, ctor_index, ctor, has_deprecated, names, out)?;
  }
  Ok(())
}

fn emit_one(
  model: &StructModel,
  fields: &[FieldCx<'_>],
  ctor_index: usize,
  ctor: &CtorModel,
  has_deprecated: bool,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
) -> Result<(), ModelError> {
  let ctor_site = Site::item().with_entry(EntrySite::new("new", ctor_index));
  names.take(ctor.name(), ctor_site, &[])?;

  let common = ctor.common();
  let constness = common.constness().unwrap_or(false);
  let mut param_names = Registry::default();
  let mut params = Vec::new();
  let mut field_inits = Vec::new();
  let mut default_bound_tys = Vec::new();

  for cx in fields {
    let field = cx.field;
    let cfgs = cx.cfgs();
    let ty = cx.ty();
    let role = role_for(field, ctor.name());

    let (init_expr, shorthand_param) = if is_parameter(field, role) {
      let param = method_ident(cx.stem()?, cx.span());
      param_names.take(&param, cx.site(), cfgs)?;
      let conversion = role.map(CtorRole::conversion).unwrap_or(&Conversion::None);
      match conversion {
        Conversion::None => {
          params.push(quote!(#(#cfgs)* #param: #ty));
          (quote!(#param), Some(param))
        }
        Conversion::Into => {
          params.push(quote!(#(#cfgs)* #param: impl ::core::convert::Into<#ty>));
          (quote!(::core::convert::Into::<#ty>::into(#param)), None)
        }
        Conversion::Fn(fn_conv) => {
          let param_ty = fn_conv
            .ty()
            .map(ToTokens::to_token_stream)
            .unwrap_or_else(|| quote!(#ty));
          params.push(quote!(#(#cfgs)* #param: #param_ty));
          let func = fn_conv.func();
          let expr = if fn_conv.fallible() {
            if constness {
              quote! {
                match #func(#param) {
                  #[allow(unused_mut)]
                  ::core::result::Result::Ok(mut __vitrina_value) => __vitrina_value,
                  #[allow(unused_mut)]
                  ::core::result::Result::Err(mut __vitrina_err) => {
                    return ::core::result::Result::Err(__vitrina_err);
                  }
                }
              }
            } else {
              quote!(#func(#param)?)
            }
          } else {
            quote!(#func(#param))
          };
          (expr, None)
        }
        Conversion::TryInto(_) => {
          return Err(ModelError::new(cx.site(), Rule::TryIntoInCtorRole));
        }
      }
    } else if let Some(init) = role.and_then(CtorRole::init) {
      let expr = match init {
        Init::Path(path) => quote!(#path()),
        Init::Value(expr) => quote!(#expr),
      };
      (expr, None)
    } else if let Some(default) = field.default() {
      if options::default_needs_trait_bound(default) && field.mentions_param(model.generics()) {
        push_unique_ty(&mut default_bound_tys, ty);
      }
      (options::default_expr(cx, default, constness)?, None)
    } else {
      if field.mentions_param(model.generics()) {
        push_unique_ty(&mut default_bound_tys, ty);
      }
      (quote!(::core::default::Default::default()), None)
    };

    match model.shape() {
      StructShape::Named => {
        let FieldIdent::Named(field_name) = field.ident() else {
          continue;
        };
        let entry = if shorthand_param.as_ref() == Some(field_name) {
          quote!(#(#cfgs)* #field_name)
        } else {
          quote!(#(#cfgs)* #field_name: #init_expr)
        };
        field_inits.push(entry);
      }
      StructShape::Tuple => {
        field_inits.push(quote!(#(#cfgs)* #init_expr));
      }
      StructShape::Unit => {}
    }
  }

  let args_site = Site::item().with_entry(EntrySite::new("new", ctor_index).with_option("args"));
  for arg in ctor.args() {
    param_names.take(arg.name(), args_site.clone(), &[])?;
    let name = arg.name();
    let ty = arg.ty();
    params.push(quote!(#name: #ty));
  }

  let construct = match model.shape() {
    StructShape::Named => quote!(Self { #(#field_inits,)* }),
    StructShape::Tuple => quote!(Self(#(#field_inits,)*)),
    StructShape::Unit => quote!(Self),
  };

  let (ret, body) = match ctor.error() {
    Some(err_ty) => (
      quote!(-> ::core::result::Result<Self, #err_ty>),
      quote!(::core::result::Result::Ok(#construct)),
    ),
    None => (quote!(-> Self), construct),
  };

  let docs = match common.doc() {
    Some(doc) => doc.lines().map(str::to_owned).collect(),
    None if ctor.is_fallible() => {
      vec!["Creates a new instance, returning an error if a conversion fails.".to_owned()]
    }
    None => vec!["Creates a new instance.".to_owned()],
  };

  let mut attrs = Vec::new();
  if has_deprecated {
    attrs.push(quote!(#[allow(deprecated)]));
  }
  attrs.extend(common.attrs().iter().map(ToTokens::to_token_stream));

  let mut predicates: Vec<TokenStream> = default_bound_tys
    .into_iter()
    .map(|ty| quote!(#ty: ::core::default::Default))
    .collect();
  predicates.extend(common.bounds().iter().map(ToTokens::to_token_stream));

  let method = Method {
    cfgs: &[],
    docs,
    attrs,
    vis: common.vis().unwrap_or(model.vis()),
    constness,
    name: ctor.name().clone(),
    generics: TokenStream::new(),
    receiver: Receiver::None,
    params: quote!(#(#params),*),
    ret,
    predicates,
    body,
  };
  out.push(method.into_token_stream());
  Ok(())
}

/// Pushes `ty` to `list` if no equal type is already present.
pub(super) fn push_unique_ty<'a>(list: &mut Vec<&'a syn::Type>, ty: &'a syn::Type) {
  if !list.contains(&ty) {
    list.push(ty);
  }
}
