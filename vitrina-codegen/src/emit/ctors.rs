//! Constructors: `new`, `try_new` and named constructors (§9, F18, F23, §21.1).
//!
//! Parameters keep the fields' declaration order, followed by the constructor's `args(...)`.
//! An `option`-shaped field parameter takes the whole `Option<T>` (§21.1). A `#[cfg]`-gated field
//! carries its `#[cfg]` onto both its parameter and its struct-literal initialiser (F23), and any
//! `where` predicate it implies is gated by the same condition.

use proc_macro2::{Ident, TokenStream};
use quote::{ToTokens, quote};
use syn::ExprPath;

use super::{
  ConditionalBounds, FieldCx, deprecated_allow, existence_cfgs, fresh_param_ident,
  has_deprecated_attr, lifetime_allows,
  method::{Method, Receiver},
  names::{Registry, method_ident, unraw},
  options, push_unique_tokens, single_segment_ident,
};
use crate::{
  EntrySite, ModelError, Rule, Site,
  model::{
    Conversion, CtorModel, CtorRole, FieldIdent, Init, StructModel, StructShape,
    merge::{is_parameter, role_for},
  },
};

/// Shared context for emitting constructors on `model`.
struct CtorCx<'a> {
  model: &'a StructModel,
  fields: &'a [FieldCx<'a>],
  item_cfgs: &'a [TokenStream],
  item_deprecated: bool,
  has_deprecated: bool,
}

/// Emits every constructor declared on `model`.
pub(super) fn emit(
  model: &StructModel,
  fields: &[FieldCx<'_>],
  item_cfgs: &[TokenStream],
  item_deprecated: bool,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  extra_impls: &mut Vec<TokenStream>,
) -> Result<(), ModelError> {
  let cx = CtorCx {
    model,
    fields,
    item_cfgs,
    item_deprecated,
    has_deprecated: fields.iter().any(|cx| {
      has_deprecated_attr(cx.field.attrs())
        || cx.field.default().is_some_and(|default| {
          default
            .constant()
            .is_some_and(|c| has_deprecated_attr(c.common().attrs()))
            || default
              .func()
              .is_some_and(|f| has_deprecated_attr(f.common().attrs()))
        })
    }),
  };

  for (ctor_index, ctor) in model.ctors().iter().enumerate() {
    emit_one(&cx, ctor_index, ctor, names, out, extra_impls)?;
  }
  Ok(())
}

/// Collects the unconditional and `cfg`-gated `where` predicates that calling `ctor` requires
/// from its non-parameter fields (inferred `Default` bounds and explicit `default_x()` bounds).
pub(super) fn ctor_default_bounds(
  model: &StructModel,
  fields: &[FieldCx<'_>],
  ctor: &CtorModel,
  in_const: bool,
) -> Result<ConditionalBounds, ModelError> {
  let mut bounds = ConditionalBounds::default();
  for cx in fields {
    let field = cx.field;
    let role = role_for(field, ctor.name());
    if is_parameter(field, role) || role.and_then(CtorRole::init).is_some() {
      continue;
    }
    if let Some(default) = field.default() {
      let init = options::default_init(cx, default, in_const)?;
      bounds.push(cx.raw_preds(), init.bounds);
    } else if field.mentions_param(model.generics()) {
      let ty = cx.ty();
      bounds.push(cx.raw_preds(), [quote!(#ty: ::core::default::Default)]);
    }
  }
  Ok(bounds)
}

fn emit_one(
  ctor_cx: &CtorCx<'_>,
  ctor_index: usize,
  ctor: &CtorModel,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  extra_impls: &mut Vec<TokenStream>,
) -> Result<(), ModelError> {
  let CtorCx {
    model,
    fields,
    item_cfgs,
    item_deprecated,
    has_deprecated,
  } = *ctor_cx;
  let ctor_site = Site::item().with_entry(EntrySite::new("new", ctor_index));
  names.take(ctor.name(), ctor_site, &[])?;

  let common = ctor.common();
  let constness = common.constness().unwrap_or(false);
  let ctor_cfgs = existence_cfgs(&[common.attrs()]);
  let ctor_bounds: Vec<TokenStream> = common
    .bounds()
    .iter()
    .map(ToTokens::to_token_stream)
    .collect();
  let mut param_names = Registry::default();
  let mut params = Vec::new();
  let mut field_inits = Vec::new();
  let mut default_bounds = ConditionalBounds::default();

  let arg_names: Vec<String> = ctor.args().iter().map(|arg| unraw(arg.name())).collect();
  let field_param_names: Vec<Option<String>> = fields
    .iter()
    .map(|cx| {
      let role = role_for(cx.field, ctor.name());
      if is_parameter(cx.field, role) {
        Ok(Some(unraw(&method_ident(cx.stem()?, cx.span()))))
      } else {
        Ok(None)
      }
    })
    .collect::<Result<_, ModelError>>()?;
  let mut renamed_params: Vec<String> = Vec::new();

  // Single-segment callee paths referenced anywhere in this constructor body must not be shadowed
  // by generated parameter identifiers.
  let avoid_paths: Vec<&ExprPath> = fields
    .iter()
    .filter_map(|cx| {
      let role = role_for(cx.field, ctor.name());
      if is_parameter(cx.field, role) {
        match role?.conversion() {
          Conversion::Fn(fn_conv) => Some(fn_conv.func()),
          _ => None,
        }
      } else if let Some(Init::Path(path)) = role.and_then(CtorRole::init) {
        Some(path)
      } else if role.and_then(CtorRole::init).is_none() {
        options::raw_default_path(cx.field.default()?)
      } else {
        None
      }
    })
    .collect();

  let shadowed_by_arg = |path: &ExprPath| -> bool {
    single_segment_ident(path).is_some_and(|name| arg_names.iter().any(|arg| *arg == name))
  };

  for (field_idx, cx) in fields.iter().enumerate() {
    let field = cx.field;
    let cfgs = cx.cfgs();
    let ty = cx.ty();
    let role = role_for(field, ctor.name());
    let helper_cfgs = || -> Vec<TokenStream> {
      let mut all = ctor_cfgs.clone();
      all.extend(cfgs.iter().cloned());
      all
    };

    let (init_expr, shorthand_param) = if is_parameter(field, role) {
      let base_param = method_ident(cx.stem()?, cx.span());
      param_names.take(&base_param, cx.site(), cfgs)?;
      let mut avoid_names = arg_names.clone();
      for name in field_param_names
        .iter()
        .enumerate()
        .filter_map(|(idx, name)| (idx != field_idx).then_some(name.as_deref()).flatten())
      {
        avoid_names.push(name.to_owned());
      }
      avoid_names.extend(renamed_params.iter().cloned());
      let param = fresh_param_ident(&base_param, &avoid_paths, &avoid_names);
      if param != base_param {
        renamed_params.push(unraw(&param));
      }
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
          let expr = if shadowed_by_arg(func) {
            let h_cfgs = helper_cfgs();
            let helper = names.fresh_hidden(
              &format!("__vitrina_ctor_{ctor_index}_{field_idx}"),
              cx.site(),
              &h_cfgs,
            );
            if fn_conv.fallible() {
              let err_ty = ctor
                .error()
                .ok_or_else(|| ModelError::new(cx.site(), Rule::TryWithoutError))?;
              let h_body = if constness {
                quote!(#func(__vitrina_arg))
              } else {
                quote!(::core::result::Result::map_err(#func(__vitrina_arg), ::core::convert::From::from))
              };
              emit_ctor_helper(
                &CtorHelper {
                  cfgs: &h_cfgs,
                  constness,
                  has_deprecated,
                  name: &helper,
                  params: quote!(__vitrina_arg: #param_ty),
                  ret_ty: quote!(::core::result::Result<#ty, #err_ty>),
                  bounds: &ctor_bounds,
                  body: h_body,
                },
                out,
              );
              if constness {
                quote! {
                  match Self::#helper(#param) {
                    #[allow(unused_mut)]
                    ::core::result::Result::Ok(mut __vitrina_value) => __vitrina_value,
                    #[allow(unused_mut)]
                    ::core::result::Result::Err(mut __vitrina_err) => {
                      return ::core::result::Result::Err(__vitrina_err);
                    }
                  }
                }
              } else {
                quote!(Self::#helper(#param)?)
              }
            } else {
              emit_ctor_helper(
                &CtorHelper {
                  cfgs: &h_cfgs,
                  constness,
                  has_deprecated,
                  name: &helper,
                  params: quote!(__vitrina_arg: #param_ty),
                  ret_ty: quote!(#ty),
                  bounds: &ctor_bounds,
                  body: quote!(#func(__vitrina_arg)),
                },
                out,
              );
              quote!(Self::#helper(#param))
            }
          } else if fn_conv.fallible() {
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
        Init::Path(path) if shadowed_by_arg(path) => {
          let h_cfgs = helper_cfgs();
          let helper = names.fresh_hidden(
            &format!("__vitrina_ctor_{ctor_index}_{field_idx}"),
            cx.site(),
            &h_cfgs,
          );
          emit_ctor_helper(
            &CtorHelper {
              cfgs: &h_cfgs,
              constness,
              has_deprecated,
              name: &helper,
              params: TokenStream::new(),
              ret_ty: quote!(#ty),
              bounds: &ctor_bounds,
              body: quote!(#path()),
            },
            out,
          );
          quote!(Self::#helper())
        }
        Init::Path(path) => quote!(#path()),
        Init::Value(expr) => quote!(#expr),
      };
      (expr, None)
    } else if let Some(default) = field.default() {
      let init = options::default_init(cx, default, constness)?;
      default_bounds.push(cx.raw_preds(), init.bounds);
      let expr = match options::raw_default_path(default) {
        Some(path) if shadowed_by_arg(path) => {
          let h_cfgs = helper_cfgs();
          let helper = names.fresh_hidden(
            &format!("__vitrina_ctor_{ctor_index}_{field_idx}"),
            cx.site(),
            &h_cfgs,
          );
          emit_ctor_helper(
            &CtorHelper {
              cfgs: &h_cfgs,
              constness,
              has_deprecated,
              name: &helper,
              params: TokenStream::new(),
              ret_ty: quote!(#ty),
              bounds: &ctor_bounds,
              body: quote!(#path()),
            },
            out,
          );
          quote!(Self::#helper())
        }
        _ => init.expr,
      };
      (expr, None)
    } else {
      if field.mentions_param(model.generics()) {
        default_bounds.push(cx.raw_preds(), [quote!(#ty: ::core::default::Default)]);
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

  let explicit_bounds: Vec<TokenStream> = common
    .bounds()
    .iter()
    .map(ToTokens::to_token_stream)
    .collect();
  let vis = common.vis().unwrap_or(model.vis());
  let params_tokens = quote!(#(#params),*);

  if !default_bounds.has_gated() {
    let mut predicates = default_bounds.unconditional().to_vec();
    for bound in explicit_bounds {
      push_unique_tokens(&mut predicates, bound);
    }
    let method = Method {
      cfgs: &[],
      docs,
      attrs,
      vis,
      constness,
      name: ctor.name().clone(),
      generics: TokenStream::new(),
      receiver: Receiver::None,
      params: params_tokens,
      ret,
      predicates,
      body,
    };
    out.push(method.into_token_stream());
  } else if default_bounds.uses_direct_branches() {
    for (branch_cfg, mut predicates) in default_bounds.direct_branches() {
      for bound in &explicit_bounds {
        push_unique_tokens(&mut predicates, bound.clone());
      }
      let cfgs = [branch_cfg];
      let method = Method {
        cfgs: &cfgs,
        docs: docs.clone(),
        attrs: attrs.clone(),
        vis,
        constness,
        name: ctor.name().clone(),
        generics: TokenStream::new(),
        receiver: Receiver::None,
        params: params_tokens.clone(),
        ret: ret.clone(),
        predicates,
        body: body.clone(),
      };
      out.push(method.into_token_stream());
    }
  } else {
    let ident = model.ident();
    let lifetimes = lifetime_allows(model.generics());
    let dep_allow = deprecated_allow(item_deprecated);
    let (impl_generics, ty_generics, where_clause) = model.generics().split_for_impl();
    let doc_attrs = super::method::doc_attrs(&docs);
    let const_kw = constness.then(|| quote!(const));
    let name = ctor.name();
    let impl_head = quote! {
      #dep_allow
      #lifetimes
      impl #impl_generics #ident #ty_generics #where_clause
    };
    let fn_head = quote! {
      #doc_attrs
      #(#attrs)*
      #vis #const_kw fn #name(#params_tokens) #ret
    };
    let fn_body = quote!({ #body });
    extra_impls.push(default_bounds.macro_chain_method(
      item_cfgs,
      &explicit_bounds,
      impl_head,
      fn_head,
      fn_body,
    ));
  }
  Ok(())
}

/// Parameters for emitting a private associated helper that isolates a single-segment callee path
/// from the constructor's `args(...)` parameter scope.
struct CtorHelper<'a> {
  cfgs: &'a [TokenStream],
  constness: bool,
  has_deprecated: bool,
  name: &'a Ident,
  params: TokenStream,
  ret_ty: TokenStream,
  bounds: &'a [TokenStream],
  body: TokenStream,
}

fn emit_ctor_helper(spec: &CtorHelper<'_>, out: &mut Vec<TokenStream>) {
  let CtorHelper {
    cfgs,
    constness,
    has_deprecated,
    name,
    params,
    ret_ty,
    bounds,
    body,
  } = spec;
  let const_kw = constness.then(|| quote!(const));
  let dep_allow = deprecated_allow(*has_deprecated);
  let where_clause = (!bounds.is_empty()).then(|| quote!(where #(#bounds),*));
  out.push(quote! {
    #(#cfgs)*
    #[inline(always)]
    #[allow(dead_code)]
    #dep_allow
    #const_kw fn #name(#params) -> #ret_ty #where_clause {
      #body
    }
  });
}
