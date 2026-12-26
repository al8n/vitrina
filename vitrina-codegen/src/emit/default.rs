//! `impl ::core::default::Default` emission.
//!
//! Under `DefaultMode::Auto`, `Default` is `Self::new()` whenever a constructor named `new`
//! takes no parameter in any configuration. Its initialisers determine the default values.
//! Each such `new` gets a delegating impl under its own `cfg`s. Where none is active, `Default`
//! builds from declared field defaults; a field without one is an error in that configuration.
//! A `new` that `default` cannot call, a fallible one or one with `target_feature`, is refused by
//! `check`, with no fallback. `DefaultMode::Delegate` delegates to the constructor it
//! names, and `DefaultMode::Fields` builds field by field, a field without a `default` taking
//! `Default::default()`, with `where FieldTy: ::core::default::Default` when its type mentions a
//! type, const or lifetime parameter of the item, and carrying any bounds required by a
//! called `default_x()` helper.

use proc_macro2::{Ident, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::{ext::IdentExt, parse_quote, spanned::Spanned};

use super::{
  ChainImpl, ChainMethod, ConditionalBounds, FieldCx, ImplItem, allow_dep_expr,
  authored_impl_lints, cfg_all, cfg_any, cfg_call_arg, copied_bound_lints,
  ctors::ctor_field_bounds, deprecation_allow_for, emit_impl_item, existence_cfgs,
  existence_predicates, names::Registry, options, predicate_subject, push_unique_tokens,
};
use crate::{
  ModelError,
  model::{CtorModel, DefaultMode, DefaultModel, FieldIdent, StructModel, StructShape},
};

/// Shared context for emitting `impl Default` variants of `model`.
struct DefaultCx<'a> {
  model: &'a StructModel,
  fields: &'a [FieldCx<'a>],
  default_model: &'a DefaultModel,
  target_ident: &'a Ident,
}

fn default_bounds_covered(
  cx: &DefaultCx<'_>,
  fields: &ConditionalBounds,
  ctor_bounds: &[TokenStream],
) -> bool {
  cx.default_model.bounds().iter().all(|bound| {
    let bound = bound.to_token_stream();
    let key = super::bound_key(&bound);
    ctor_bounds.iter().any(|ctor| super::bound_key(ctor) == key) || fields.has_source_bound(&key)
  })
}

/// Emits `impl ::core::default::Default` for `model`, or nothing when `model.default()` is `None`.
pub(super) fn emit(
  model: &StructModel,
  fields: &[FieldCx<'_>],
  item_cfgs: &[TokenStream],
  target_ident: &Ident,
  names: &mut Registry,
) -> Result<TokenStream, ModelError> {
  let Some(default_model) = model.default() else {
    return Ok(TokenStream::new());
  };
  let cx = DefaultCx {
    model,
    fields,
    default_model,
    target_ident,
  };

  // An automatic `Default` delegates to each `new` that takes no parameter, under its `cfg`s,
  // so `Self::new()` names the active one. With no such `new` it builds field by field. `check`
  // has refused a delegate that cannot be called.
  let delegates: Vec<&CtorModel> = match default_model.mode() {
    DefaultMode::Fields => return emit_fields_default(&cx, item_cfgs, names, false),
    DefaultMode::Delegate(name) => {
      let raw_name = name.unraw();
      model
        .ctors()
        .iter()
        .filter(|ctor| ctor.name().unraw() == raw_name)
        .collect()
    }
    DefaultMode::Auto => {
      let delegates = model.auto_delegates();
      if delegates.is_empty() {
        if fields.iter().any(|field| field.field.default().is_none()) {
          return emit_auto_fallback(&cx, item_cfgs, None, names);
        }
        return emit_fields_default(&cx, item_cfgs, names, false);
      }
      delegates
    }
  };
  let mut impls = TokenStream::new();
  for ctor in &delegates {
    let delegate_cfgs = existence_cfgs(&[model.item_attrs(), ctor.common().attrs()]);
    impls.extend(emit_delegate_default(&cx, ctor, &delegate_cfgs)?);
  }
  if matches!(default_model.mode(), DefaultMode::Auto) {
    let gates: Vec<Vec<TokenStream>> = delegates
      .iter()
      .map(|ctor| existence_predicates(&[ctor.common().attrs()]))
      .collect();
    if gates.iter().all(|preds| !preds.is_empty()) {
      let active = cfg_any(gates.into_iter().map(cfg_all).collect());
      let fallback = quote!(#[cfg(not(#active))]);
      impls.extend(emit_auto_fallback(&cx, item_cfgs, Some(fallback), names)?);
    }
  }
  Ok(impls)
}

fn emit_auto_fallback(
  cx: &DefaultCx<'_>,
  item_cfgs: &[TokenStream],
  fallback: Option<TokenStream>,
  names: &mut Registry,
) -> Result<TokenStream, ModelError> {
  let mut fallback_cfgs = item_cfgs.to_vec();
  if let Some(fallback) = fallback {
    fallback_cfgs.push(fallback);
  }
  let missing: Vec<&FieldCx<'_>> = cx
    .fields
    .iter()
    .filter(|field| field.field.default().is_none())
    .collect();
  let mut errors = Vec::new();
  for field in &missing {
    let mut cfgs = fallback_cfgs.clone();
    cfgs.extend(field.cfgs().iter().cloned());
    let message = "automatic `default` requires a declared field default when no zero-argument \
                   `new` is active. Declare one or use `default(fields)`";
    let span = match field.field.ident() {
      FieldIdent::Named(name) => name.span(),
      FieldIdent::Index(_) => field.ty().span(),
    };
    let error = quote_spanned!(span=> ::core::compile_error!(#message););
    errors.push(quote!(#(#cfgs)* #error));
  }
  // An ungated missing field precludes the fallback in every configuration.
  if missing.iter().any(|field| field.raw_preds().is_empty()) {
    return Ok(quote!(#(#errors)*));
  }
  if !missing.is_empty() {
    let active_missing = cfg_any(
      missing
        .iter()
        .map(|field| cfg_all(field.raw_preds().to_vec()))
        .collect(),
    );
    fallback_cfgs.push(quote!(#[cfg(not(#active_missing))]));
  }
  let fields = emit_fields_default(cx, &fallback_cfgs, names, true)?;
  Ok(quote!(#(#errors)* #fields))
}

fn emit_delegate_default(
  cx: &DefaultCx<'_>,
  ctor: &CtorModel,
  outer_cfgs: &[TokenStream],
) -> Result<TokenStream, ModelError> {
  let ctor_const = ctor.common().constness().unwrap_or(false);
  let cond_bounds = ctor_field_bounds(cx.model, cx.fields, ctor, ctor_const)?;
  let mut extra_uncond: Vec<TokenStream> = Vec::new();
  for bound in ctor.common().bounds() {
    push_unique_tokens(&mut extra_uncond, bound.to_token_stream());
  }
  let ctor_bound_count = extra_uncond.len();
  for bound in cx.default_model.bounds() {
    push_unique_tokens(&mut extra_uncond, bound.to_token_stream());
  }
  let name = ctor.name();
  let allow = deprecation_allow_for(ctor.common().attrs());
  let body = allow_dep_expr(allow.as_ref(), quote!(Self::#name()));
  // An impl-level allowance would also hide diagnostics in distinct Default-only bounds.
  let bound_lints = if default_bounds_covered(cx, &cond_bounds, &extra_uncond[..ctor_bound_count]) {
    let ctor_lints = copied_bound_lints(ctor.common());
    let field_lints = cond_bounds.source_lints();
    quote!(#ctor_lints #field_lints)
  } else {
    TokenStream::new()
  };
  Ok(emit_impl(
    cx,
    outer_cfgs,
    DefaultBody {
      body,
      cond_bounds: &cond_bounds,
      extra_uncond: &extra_uncond,
      bound_lints,
    },
  ))
}

fn emit_fields_default(
  cx: &DefaultCx<'_>,
  outer_cfgs: &[TokenStream],
  names: &mut Registry,
  declared_only: bool,
) -> Result<TokenStream, ModelError> {
  let mut cond_bounds = ConditionalBounds::default();
  let mut extra_uncond: Vec<TokenStream> = Vec::new();

  let mut planned = Vec::with_capacity(cx.fields.len());
  for field_cx in cx.fields {
    let field = field_cx.field;
    if declared_only && field.default().is_none() {
      continue;
    }
    cond_bounds.push(field_cx.raw_preds(), field_cx.sized_bounds());
    cond_bounds.push(field_cx.raw_preds(), field_cx.field_bounds());
    let ty = field_cx.ty();
    match field.default() {
      Some(default) => {
        let init = options::default_init(field_cx, default, false)?;
        init.push_bounds_into(&mut cond_bounds, field_cx.raw_preds());
        if init.runs_user_expr {
          let own_lints = init.source_lints();
          planned.push((field_cx, init.body, true, own_lints));
        } else {
          planned.push((field_cx, init.expr, false, TokenStream::new()));
        }
      }
      None => {
        if options::uses_indexed_default(field_cx) {
          cond_bounds.push(
            field_cx.raw_preds(),
            [options::indexed_default_predicate(field_cx)],
          );
          planned.push((
            field_cx,
            options::indexed_default_expr(field_cx),
            false,
            TokenStream::new(),
          ));
        } else {
          if field.mentions_generic(cx.model.generics()) {
            let subject = predicate_subject(ty);
            cond_bounds.push(
              field_cx.raw_preds(),
              [quote!(#subject: ::core::default::Default)],
            );
          }
          planned.push((
            field_cx,
            quote!(::core::default::Default::default()),
            false,
            TokenStream::new(),
          ));
        }
      }
    }
  }

  for bound in cx.default_model.bounds() {
    push_unique_tokens(&mut extra_uncond, bound.to_token_stream());
  }
  let copy_field_lints = default_bounds_covered(cx, &cond_bounds, &[]);

  let mut helper_impls = Vec::new();
  let mut field_inits = Vec::with_capacity(planned.len());
  for (field_cx, raw_expr, needs_helper, own_lints) in planned {
    let field = field_cx.field;
    let cfgs = field_cx.cfgs();
    let expr = if needs_helper {
      let mut h_cfgs = outer_cfgs.to_vec();
      h_cfgs.extend(cfgs.iter().cloned());
      let helper = names.fresh_hidden(
        &format!("__vitrina_default_{}", field_cx.index),
        field_cx.site(),
        &h_cfgs,
      );
      let ty = field_cx.ty();
      helper_impls.push(emit_default_helper(DefaultHelper {
        cx,
        outer_cfgs: &h_cfgs,
        name: &helper,
        ret_ty: quote!(#ty),
        body: raw_expr,
        cond_bounds: &cond_bounds,
        extra_uncond: &extra_uncond,
        bound_lints: if copy_field_lints {
          own_lints
        } else {
          TokenStream::new()
        },
      }));
      quote!(Self::#helper())
    } else {
      raw_expr
    };

    match cx.model.shape() {
      StructShape::Named => {
        let FieldIdent::Named(field_name) = field.ident() else {
          continue;
        };
        let field_dep_allow = field_cx.access_dep_allow();
        field_inits.push(quote!(#(#cfgs)* #field_dep_allow #field_name: #expr));
      }
      StructShape::Tuple => {
        field_inits.push(cfg_call_arg(cfgs, expr));
      }
      StructShape::Unit => {}
    }
  }

  let body = match cx.model.shape() {
    StructShape::Named => quote!(Self { #(#field_inits,)* }),
    StructShape::Tuple => quote!(Self(#(#field_inits,)*)),
    StructShape::Unit => quote!(Self),
  };

  let default_impl = emit_impl(
    cx,
    outer_cfgs,
    DefaultBody {
      body,
      cond_bounds: &cond_bounds,
      extra_uncond: &extra_uncond,
      bound_lints: if copy_field_lints {
        cond_bounds.source_lints()
      } else {
        TokenStream::new()
      },
    },
  );
  Ok(quote! {
    #(#helper_impls)*
    #default_impl
  })
}

/// Parameters for emitting a private field-typed default helper on `Self`.
struct DefaultHelper<'a, 'b> {
  cx: &'a DefaultCx<'b>,
  outer_cfgs: &'a [TokenStream],
  name: &'a proc_macro2::Ident,
  ret_ty: TokenStream,
  body: TokenStream,
  cond_bounds: &'a ConditionalBounds,
  extra_uncond: &'a [TokenStream],
  bound_lints: TokenStream,
}

/// Emits a private field-typed helper for raw defaults, including literals.
/// The helper keeps control flow and lint scope separate from `Default::default()`.
fn emit_default_helper(spec: DefaultHelper<'_, '_>) -> TokenStream {
  let DefaultHelper {
    cx,
    outer_cfgs,
    name,
    ret_ty,
    body,
    cond_bounds,
    extra_uncond,
    bound_lints,
  } = spec;
  let model = cx.model;
  let ident = cx.target_ident;

  let emit_with = |branch_cfg: Option<TokenStream>, preds: Vec<TokenStream>| -> TokenStream {
    let mut all_preds = preds;
    for bound in extra_uncond {
      push_unique_tokens(&mut all_preds, bound.clone());
    }
    let where_clause = (!all_preds.is_empty()).then(|| quote!(where #(#all_preds),*));
    let mut cfgs = outer_cfgs.to_vec();
    if let Some(cfg) = branch_cfg {
      cfgs.push(cfg);
    }
    emit_impl_item(ImplItem {
      outer_cfgs: &cfgs,
      item_attrs: authored_impl_lints(model.item_attrs()),
      crate_path: model.crate_path(),
      generics: model.generics(),
      extra_impl_lt: None,
      trait_prefix: TokenStream::new(),
      ident,
      body: quote! {
        {
          #[inline(always)]
          #bound_lints
          fn #name() -> #ret_ty #where_clause {
            #body
          }
        }
      },
    })
  };

  if !cond_bounds.has_gated() {
    emit_with(None, cond_bounds.unconditional().to_vec())
  } else if cond_bounds.uses_direct_branches() {
    let impls: Vec<TokenStream> = cond_bounds
      .direct_branches()
      .into_iter()
      .map(|(branch_cfg, preds)| emit_with(Some(branch_cfg), preds))
      .collect();
    quote!(#(#impls)*)
  } else {
    let fn_head = quote! {
      #[inline(always)]
      #bound_lints
      fn #name() -> #ret_ty
    };
    let fn_body = quote!({ #body });
    cond_bounds.macro_chain_method(ChainMethod {
      item_cfgs: outer_cfgs,
      crate_path: model.crate_path(),
      generics: model.generics(),
      ident,
      impl_attrs: authored_impl_lints(model.item_attrs()),
      base_preds: extra_uncond,
      fn_head,
      fn_body,
    })
  }
}

struct DefaultBody<'a> {
  body: TokenStream,
  cond_bounds: &'a ConditionalBounds,
  extra_uncond: &'a [TokenStream],
  bound_lints: TokenStream,
}

fn emit_impl(cx: &DefaultCx<'_>, outer_cfgs: &[TokenStream], spec: DefaultBody<'_>) -> TokenStream {
  let model = cx.model;
  let ident = cx.target_ident;
  let DefaultBody {
    body,
    cond_bounds,
    extra_uncond,
    bound_lints,
  } = spec;

  let emit_with = |branch_cfg: Option<TokenStream>, preds: Vec<TokenStream>| -> TokenStream {
    let mut generics = model.generics().clone();
    let mut all_preds = preds;
    for bound in extra_uncond {
      push_unique_tokens(&mut all_preds, bound.clone());
    }
    if !all_preds.is_empty() {
      let clause = generics.make_where_clause();
      for pred in all_preds {
        clause.predicates.push(parse_quote!(#pred));
      }
    }
    let mut cfgs = outer_cfgs.to_vec();
    if let Some(cfg) = branch_cfg {
      cfgs.push(cfg);
    }
    let lints = authored_impl_lints(model.item_attrs());
    emit_impl_item(ImplItem {
      outer_cfgs: &cfgs,
      item_attrs: quote!(#[automatically_derived] #lints #bound_lints),
      crate_path: model.crate_path(),
      generics: &generics,
      extra_impl_lt: None,
      trait_prefix: quote!(::core::default::Default for),
      ident,
      body: quote! {
        {
          fn default() -> Self {
            #body
          }
        }
      },
    })
  };

  if !cond_bounds.has_gated() {
    emit_with(None, cond_bounds.unconditional().to_vec())
  } else if cond_bounds.uses_direct_branches() {
    let impls: Vec<TokenStream> = cond_bounds
      .direct_branches()
      .into_iter()
      .map(|(branch_cfg, preds)| emit_with(Some(branch_cfg), preds))
      .collect();
    quote!(#(#impls)*)
  } else {
    let mut base_preds: Vec<TokenStream> = model
      .generics()
      .where_clause
      .iter()
      .flat_map(|w| w.predicates.iter().map(ToTokens::to_token_stream))
      .collect();
    for bound in extra_uncond {
      push_unique_tokens(&mut base_preds, bound.clone());
    }
    let impl_body = quote! {
      {
        fn default() -> Self {
          #body
        }
      }
    };
    let lints = authored_impl_lints(model.item_attrs());
    cond_bounds.macro_chain_impl(ChainImpl {
      item_cfgs: outer_cfgs,
      crate_path: model.crate_path(),
      generics: model.generics(),
      ident,
      item_attrs: quote!(#[automatically_derived] #lints #bound_lints),
      trait_prefix: quote!(::core::default::Default for),
      base_preds: &base_preds,
      impl_body,
    })
  }
}
