//! Constructors: `new`, `try_new` and named constructors (§9, F18, F23, §21.1).
//!
//! Parameters keep the fields' declaration order, followed by the constructor's `args(...)`.
//! An `option`-shaped field parameter takes the whole `Option<T>` (§21.1). A `#[cfg]`-gated field
//! carries its `#[cfg]` onto both its parameter and its struct-literal initialiser (F23), and any
//! `where` predicate it implies is gated by the same condition.

use proc_macro2::{Ident, TokenStream, TokenTree};
use quote::{ToTokens, quote};
use syn::ExprPath;

use super::{
  ChainMethod, ConditionalBounds, FieldCx, deprecated_allow, existence_cfgs, fresh_param_ident,
  has_deprecated_attr,
  method::{Method, Receiver},
  names::{Registry, method_ident, unraw},
  options, push_unique_tokens, single_segment_ident,
};
use crate::{
  EntrySite, ModelError, NameCollision, Rule, Site,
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
      init.push_bounds_into(&mut bounds, cx.raw_preds());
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
  let common = ctor.common();
  let constness = common.constness().unwrap_or(false);
  let ctor_cfgs = existence_cfgs(&[common.attrs()]);
  names.take(ctor.name(), ctor_site, &ctor_cfgs)?;
  let ctor_bounds: Vec<TokenStream> = common
    .bounds()
    .iter()
    .map(ToTokens::to_token_stream)
    .collect();
  let mut params = Vec::new();
  let mut field_inits = Vec::new();
  let default_bounds = ctor_default_bounds(model, fields, ctor, constness)?;

  let arg_names: Vec<String> = ctor.args().iter().map(|arg| unraw(arg.name())).collect();

  // Single-segment callee paths referenced directly in this constructor body must not be shadowed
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
      } else {
        None
      }
    })
    .collect();

  // Check logical parameter-name collisions under the conjunction of the item, constructor, and
  // parameter `#[cfg]` gates. Implicit field parameters bind to reserved `__vitrina_*` names
  // (immune to module-constant E0530), while explicit `args(...)` keep their declared Rust
  // parameter names directly in the signature so caller `init(value = …)` expressions and macros
  // use standard Rust lexical scoping and hygiene.
  let mut used_param_idents: Vec<String> = arg_names;
  let mut seen_logical_params: Vec<(String, Site, Vec<TokenStream>)> = Vec::new();
  let mut check_logical_param = |ident: &Ident,
                                 raw_name: &str,
                                 site: Site,
                                 own_cfgs: &[TokenStream]|
   -> Result<(), ModelError> {
    let always_active_in_ctor = |cfgs: &[TokenStream]| {
      cfgs.is_empty()
        || cfgs.iter().all(|c| {
          let key = c.to_string();
          item_cfgs.iter().any(|ic| ic.to_string() == key)
            || ctor_cfgs.iter().any(|cc| cc.to_string() == key)
        })
    };
    let cur_always_active = always_active_in_ctor(own_cfgs);
    for (prev_name, prev_site, prev_cfgs) in &seen_logical_params {
      if prev_name != raw_name {
        continue;
      }
      if cur_always_active && always_active_in_ctor(prev_cfgs) {
        return Err(ModelError::new(
          site,
          Rule::NameCollision(NameCollision::new(ident.clone(), prev_site.clone())),
        ));
      }
      let mut guard_cfgs = Vec::new();
      for cfg in item_cfgs
        .iter()
        .chain(ctor_cfgs.iter())
        .chain(prev_cfgs.iter())
        .chain(own_cfgs.iter())
      {
        push_unique_tokens(&mut guard_cfgs, cfg.clone());
      }
      let ctor_name = ctor.name();
      let msg = format!("duplicate constructor parameter `{raw_name}` in `{ctor_name}`");
      extra_impls.push(quote! {
        #(#guard_cfgs)*
        const _: () = {
          ::core::compile_error!(#msg);
        };
      });
    }
    seen_logical_params.push((raw_name.to_owned(), site, own_cfgs.to_vec()));
    Ok(())
  };

  let mut resolved_params: Vec<Option<Ident>> = Vec::with_capacity(fields.len());
  for cx in fields {
    let role = role_for(cx.field, ctor.name());
    if !is_parameter(cx.field, role) {
      resolved_params.push(None);
      continue;
    }
    let base_param = method_ident(cx.stem()?, cx.span());
    let raw_name = unraw(&base_param);
    check_logical_param(&base_param, &raw_name, cx.site(), cx.cfgs())?;
    let reserved = Ident::new(&format!("__vitrina_{raw_name}"), cx.span());
    let param = fresh_param_ident(&reserved, &avoid_paths, &used_param_idents);
    used_param_idents.push(unraw(&param));
    resolved_params.push(Some(param));
  }
  let args_site = Site::item().with_entry(EntrySite::new("new", ctor_index).with_option("args"));
  for arg in ctor.args() {
    let raw_name = unraw(arg.name());
    check_logical_param(arg.name(), &raw_name, args_site.clone(), &[])?;
  }
  let shadowed_by_param = |path: &ExprPath| -> bool { path_captures_any(path, &used_param_idents) };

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

    let init_expr = if is_parameter(field, role) {
      let param = resolved_params[field_idx]
        .clone()
        .expect("parameter field has a resolved ident");
      let conversion = role.map(CtorRole::conversion).unwrap_or(&Conversion::None);
      match conversion {
        Conversion::None => {
          params.push(quote!(#(#cfgs)* #param: #ty));
          quote!(#param)
        }
        Conversion::Into => {
          if constness {
            let mut guard_cfgs = Vec::new();
            for cfg in item_cfgs.iter().chain(ctor_cfgs.iter()).chain(cfgs.iter()) {
              push_unique_tokens(&mut guard_cfgs, cfg.clone());
            }
            let ctor_name = ctor.name();
            let msg =
              format!("`into` conversion cannot be used in `const` constructor `{ctor_name}`");
            extra_impls.push(quote! {
              #(#guard_cfgs)*
              const _: () = {
                ::core::compile_error!(#msg);
              };
            });
          }
          params.push(quote!(#(#cfgs)* #param: impl ::core::convert::Into<#ty>));
          quote!(::core::convert::Into::<#ty>::into(#param))
        }
        Conversion::Fn(fn_conv) => {
          let param_ty = fn_conv
            .ty()
            .map(ToTokens::to_token_stream)
            .unwrap_or_else(|| quote!(#ty));
          params.push(quote!(#(#cfgs)* #param: #param_ty));
          let func = fn_conv.func();
          if fn_conv.fallible() && ctor.error().is_none() {
            let mut guard_cfgs = Vec::new();
            for cfg in item_cfgs.iter().chain(ctor_cfgs.iter()).chain(cfgs.iter()) {
              push_unique_tokens(&mut guard_cfgs, cfg.clone());
            }
            let ctor_name = ctor.name();
            let msg =
              format!("fallible conversion cannot be used in infallible constructor `{ctor_name}`");
            extra_impls.push(quote! {
              #(#guard_cfgs)*
              const _: () = {
                ::core::compile_error!(#msg);
              };
            });
            quote!(::core::unreachable!())
          } else if shadowed_by_param(func) {
            let h_cfgs = helper_cfgs();
            let helper = names.fresh_hidden(
              &format!("__vitrina_ctor_{ctor_index}_{field_idx}"),
              cx.site(),
              &h_cfgs,
            );
            let arg_ident =
              fresh_param_ident(&Ident::new("__vitrina_arg", cx.span()), &[func], &[]);
            if fn_conv.fallible() {
              let err_ty = ctor
                .error()
                .ok_or_else(|| ModelError::new(cx.site(), Rule::TryWithoutError))?;
              let h_body = if constness {
                quote!(#func(#arg_ident))
              } else {
                quote!(::core::result::Result::map_err(#func(#arg_ident), ::core::convert::From::from))
              };
              emit_ctor_helper(
                &CtorHelper {
                  ctor_cx,
                  cfgs: &h_cfgs,
                  constness,
                  name: &helper,
                  params: quote!(#arg_ident: #param_ty),
                  ret_ty: quote!(::core::result::Result<#ty, #err_ty>),
                  default_bounds: &default_bounds,
                  ctor_bounds: &ctor_bounds,
                  body: h_body,
                },
                out,
                extra_impls,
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
                  ctor_cx,
                  cfgs: &h_cfgs,
                  constness,
                  name: &helper,
                  params: quote!(#arg_ident: #param_ty),
                  ret_ty: quote!(#ty),
                  default_bounds: &default_bounds,
                  ctor_bounds: &ctor_bounds,
                  body: quote!(#func(#arg_ident)),
                },
                out,
                extra_impls,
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
          }
        }
        Conversion::TryInto(_) => {
          return Err(ModelError::new(cx.site(), Rule::TryIntoInCtorRole));
        }
      }
    } else if let Some(init) = role.and_then(CtorRole::init) {
      match init {
        Init::Path(path) if shadowed_by_param(path) => {
          let h_cfgs = helper_cfgs();
          let helper = names.fresh_hidden(
            &format!("__vitrina_ctor_{ctor_index}_{field_idx}"),
            cx.site(),
            &h_cfgs,
          );
          emit_ctor_helper(
            &CtorHelper {
              ctor_cx,
              cfgs: &h_cfgs,
              constness,
              name: &helper,
              params: TokenStream::new(),
              ret_ty: quote!(#ty),
              default_bounds: &default_bounds,
              ctor_bounds: &ctor_bounds,
              body: quote!(#path()),
            },
            out,
            extra_impls,
          );
          quote!(Self::#helper())
        }
        Init::Path(path) => quote!(#path()),
        Init::Value(expr) => quote!(#expr),
      }
    } else if let Some(default) = field.default() {
      let init = options::default_init(cx, default, constness)?;
      if init.needs_param_isolation {
        let h_cfgs = helper_cfgs();
        let helper = names.fresh_hidden(
          &format!("__vitrina_ctor_{ctor_index}_{field_idx}"),
          cx.site(),
          &h_cfgs,
        );
        emit_ctor_helper(
          &CtorHelper {
            ctor_cx,
            cfgs: &h_cfgs,
            constness,
            name: &helper,
            params: TokenStream::new(),
            ret_ty: quote!(#ty),
            default_bounds: &default_bounds,
            ctor_bounds: &ctor_bounds,
            body: init.expr,
          },
          out,
          extra_impls,
        );
        quote!(Self::#helper())
      } else {
        init.expr
      }
    } else {
      quote!(::core::default::Default::default())
    };

    match model.shape() {
      StructShape::Named => {
        let FieldIdent::Named(field_name) = field.ident() else {
          continue;
        };
        field_inits.push(quote!(#(#cfgs)* #field_name: #init_expr));
      }
      StructShape::Tuple => {
        field_inits.push(quote!(#(#cfgs)* #init_expr));
      }
      StructShape::Unit => {}
    }
  }

  for arg in ctor.args() {
    let arg_name = arg.name();
    let ty = arg.ty();
    params.push(quote!(#arg_name: #ty));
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

  let vis = common.vis().unwrap_or(model.vis());
  let params_tokens = quote!(#(#params),*);

  if !default_bounds.has_gated() {
    let mut predicates = default_bounds.unconditional().to_vec();
    for bound in ctor_bounds {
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
      for bound in &ctor_bounds {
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
    let dep_allow = deprecated_allow(item_deprecated);
    let doc_attrs = super::method::doc_attrs(&docs);
    let const_kw = constness.then(|| quote!(const));
    let name = ctor.name();
    let fn_head = quote! {
      #doc_attrs
      #(#attrs)*
      #vis #const_kw fn #name(#params_tokens) #ret
    };
    let fn_body = quote!({ #body });
    extra_impls.push(default_bounds.macro_chain_method(ChainMethod {
      item_cfgs,
      generics: model.generics(),
      ident: model.ident(),
      impl_attrs: quote!(#dep_allow),
      base_preds: &ctor_bounds,
      fn_head,
      fn_body,
    }));
  }
  Ok(())
}

/// Returns whether `path` can resolve any identifier (directly as a single-segment callee, or
/// inside a `qself` or generic/const argument, including any macro invocation there) against a
/// local parameter in `names`.
fn path_captures_any(path: &ExprPath, names: &[String]) -> bool {
  if names.is_empty() {
    return false;
  }
  if single_segment_ident(path).is_some_and(|name| names.contains(&name)) {
    return true;
  }
  if path
    .qself
    .as_ref()
    .is_some_and(|qself| tokens_mention_any_or_macro(&qself.ty.to_token_stream(), names))
  {
    return true;
  }
  path.path.segments.iter().any(|seg| {
    !matches!(seg.arguments, syn::PathArguments::None)
      && tokens_mention_any_or_macro(&seg.arguments.to_token_stream(), names)
  })
}

/// Returns whether `tokens` contains any identifier whose unraw name is in `names` or any macro
/// bang (`!`) that could expand to one.
fn tokens_mention_any_or_macro(tokens: &TokenStream, names: &[String]) -> bool {
  for tt in tokens.clone() {
    match tt {
      TokenTree::Ident(ident) => {
        if names.contains(&unraw(&ident)) {
          return true;
        }
      }
      TokenTree::Punct(punct) if punct.as_char() == '!' => return true,
      TokenTree::Group(group) => {
        if tokens_mention_any_or_macro(&group.stream(), names) {
          return true;
        }
      }
      TokenTree::Punct(_) | TokenTree::Literal(_) => {}
    }
  }
  false
}

/// Parameters for emitting a private associated helper that isolates a field conversion, path
/// initialiser, or field-default expression from the constructor's parameter scope while carrying
/// the constructor's full effective bounds (explicit and inferred `cfg`-gated default bounds).
struct CtorHelper<'a, 'b> {
  ctor_cx: &'a CtorCx<'b>,
  cfgs: &'a [TokenStream],
  constness: bool,
  name: &'a Ident,
  params: TokenStream,
  ret_ty: TokenStream,
  default_bounds: &'a ConditionalBounds,
  ctor_bounds: &'a [TokenStream],
  body: TokenStream,
}

fn emit_ctor_helper(
  spec: &CtorHelper<'_, '_>,
  out: &mut Vec<TokenStream>,
  extra_impls: &mut Vec<TokenStream>,
) {
  let CtorHelper {
    ctor_cx,
    cfgs,
    constness,
    name,
    params,
    ret_ty,
    default_bounds,
    ctor_bounds,
    body,
  } = spec;
  let const_kw = constness.then(|| quote!(const));
  let dep_allow = deprecated_allow(ctor_cx.has_deprecated);

  if !default_bounds.has_gated() {
    let mut predicates = default_bounds.unconditional().to_vec();
    for bound in *ctor_bounds {
      push_unique_tokens(&mut predicates, bound.clone());
    }
    let where_clause = (!predicates.is_empty()).then(|| quote!(where #(#predicates),*));
    out.push(quote! {
      #(#cfgs)*
      #[inline(always)]
      #[allow(dead_code)]
      #dep_allow
      #const_kw fn #name(#params) -> #ret_ty #where_clause {
        #body
      }
    });
  } else if default_bounds.uses_direct_branches() {
    for (branch_cfg, mut predicates) in default_bounds.direct_branches() {
      for bound in *ctor_bounds {
        push_unique_tokens(&mut predicates, bound.clone());
      }
      let where_clause = (!predicates.is_empty()).then(|| quote!(where #(#predicates),*));
      out.push(quote! {
        #(#cfgs)*
        #branch_cfg
        #[inline(always)]
        #[allow(dead_code)]
        #dep_allow
        #const_kw fn #name(#params) -> #ret_ty #where_clause {
          #body
        }
      });
    }
  } else {
    let mut outer_cfgs = ctor_cx.item_cfgs.to_vec();
    outer_cfgs.extend(cfgs.iter().cloned());
    let item_dep_allow = deprecated_allow(ctor_cx.item_deprecated);
    let fn_head = quote! {
      #[inline(always)]
      #[allow(dead_code)]
      #dep_allow
      #const_kw fn #name(#params) -> #ret_ty
    };
    let fn_body = quote!({ #body });
    extra_impls.push(default_bounds.macro_chain_method(ChainMethod {
      item_cfgs: &outer_cfgs,
      generics: ctor_cx.model.generics(),
      ident: ctor_cx.model.ident(),
      impl_attrs: quote!(#item_dep_allow),
      base_preds: ctor_bounds,
      fn_head,
      fn_body,
    }));
  }
}
