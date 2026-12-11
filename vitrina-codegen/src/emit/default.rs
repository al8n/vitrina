//! `impl ::core::default::Default` emission (§10, F16, F17, F23).
//!
//! Under `DefaultMode::Auto` (§10), `Default` is `Self::new()` whenever a constructor named `new`
//! takes no parameter, in any configuration: one source of truth, whatever its initialisers say.
//! Each such `new` gets a delegating impl under its own `cfg`s. A `new` that `default` cannot call,
//! a fallible one or one with `target_feature`, is refused by `check`, with no fallback. Without
//! such a `new`, `Default` builds field by field from the declared defaults, and `check` refuses
//! a field that has none. `DefaultMode::Delegate` delegates the same way to the constructor it
//! names, and `DefaultMode::Fields` builds field by field, a field without a `default` taking
//! `Default::default()`, with `where FieldTy: ::core::default::Default` when its type mentions a
//! type, const or lifetime parameter of the item (F17), and carrying any bounds required by a
//! called `default_x()` helper.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{ext::IdentExt, parse_quote};

use super::{
  ChainImpl, ChainMethod, ConditionalBounds, FieldCx, ImplItem, ctors::ctor_field_bounds,
  deprecated_allow, emit_impl_item, existence_cfgs, has_deprecated_attr, names::Registry, options,
  push_unique_tokens,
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
  item_deprecated: bool,
}

/// Emits `impl ::core::default::Default` for `model`, or nothing when `model.default()` is `None`.
pub(super) fn emit(
  model: &StructModel,
  fields: &[FieldCx<'_>],
  item_cfgs: &[TokenStream],
  item_deprecated: bool,
  names: &mut Registry,
) -> Result<TokenStream, ModelError> {
  let Some(default_model) = model.default() else {
    return Ok(TokenStream::new());
  };
  let cx = DefaultCx {
    model,
    fields,
    default_model,
    item_deprecated,
  };

  // §10: an automatic `Default` delegates to each `new` that takes no parameter, under its
  // `cfg`s, so `Self::new()` names the active one; without any it builds field by field. `check`
  // has refused a delegate that cannot be called.
  let delegates: Vec<&CtorModel> = match default_model.mode() {
    DefaultMode::Fields => return emit_fields_default(&cx, item_cfgs, names),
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
        return emit_fields_default(&cx, item_cfgs, names);
      }
      delegates
    }
  };
  let mut impls = TokenStream::new();
  for ctor in delegates {
    let delegate_cfgs = existence_cfgs(&[model.item_attrs(), ctor.common().attrs()]);
    impls.extend(emit_delegate_default(&cx, ctor, &delegate_cfgs)?);
  }
  Ok(impls)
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
  for bound in cx.default_model.bounds() {
    push_unique_tokens(&mut extra_uncond, bound.to_token_stream());
  }
  let body_allow = has_deprecated_attr(ctor.common().attrs()).then(|| quote!(#[allow(deprecated)]));
  let name = ctor.name();
  let body = quote!(Self::#name());
  Ok(emit_impl(
    cx,
    outer_cfgs,
    DefaultBody {
      body_allow,
      body,
      cond_bounds: &cond_bounds,
      extra_uncond: &extra_uncond,
    },
  ))
}

fn emit_fields_default(
  cx: &DefaultCx<'_>,
  outer_cfgs: &[TokenStream],
  names: &mut Registry,
) -> Result<TokenStream, ModelError> {
  let mut cond_bounds = ConditionalBounds::default();
  let mut extra_uncond: Vec<TokenStream> = Vec::new();
  let has_deprecated = cx.fields.iter().any(|field_cx| {
    has_deprecated_attr(field_cx.field.attrs())
      || field_cx.field.default().is_some_and(|default| {
        default
          .constant()
          .is_some_and(|c| has_deprecated_attr(c.common().attrs()))
          || default
            .func()
            .is_some_and(|f| has_deprecated_attr(f.common().attrs()))
      })
  });
  let body_allow = has_deprecated.then(|| quote!(#[allow(deprecated)]));

  let mut planned = Vec::with_capacity(cx.fields.len());
  for field_cx in cx.fields {
    cond_bounds.push(field_cx.raw_preds(), field_cx.sized_bound());
    let field = field_cx.field;
    let ty = field_cx.ty();
    match field.default() {
      Some(default) => {
        let init = options::default_init(field_cx, default, false)?;
        init.push_bounds_into(&mut cond_bounds, field_cx.raw_preds());
        if init.runs_user_expr {
          planned.push((field_cx, init.body, true));
        } else {
          planned.push((field_cx, init.expr, false));
        }
      }
      None => {
        if field.mentions_generic(cx.model.generics()) {
          cond_bounds.push(
            field_cx.raw_preds(),
            [quote!(#ty: ::core::default::Default)],
          );
        }
        planned.push((field_cx, quote!(::core::default::Default::default()), false));
      }
    }
  }

  for bound in cx.default_model.bounds() {
    push_unique_tokens(&mut extra_uncond, bound.to_token_stream());
  }

  let mut helper_impls = Vec::new();
  let mut field_inits = Vec::with_capacity(planned.len());
  for (field_cx, raw_expr, needs_helper) in planned {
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
        body_allow: &body_allow,
        body: raw_expr,
        cond_bounds: &cond_bounds,
        extra_uncond: &extra_uncond,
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
        field_inits.push(quote!(#(#cfgs)* #field_name: #expr));
      }
      StructShape::Tuple => {
        field_inits.push(quote!(#(#cfgs)* #expr));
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
      body_allow,
      body,
      cond_bounds: &cond_bounds,
      extra_uncond: &extra_uncond,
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
  body_allow: &'a Option<TokenStream>,
  body: TokenStream,
  cond_bounds: &'a ConditionalBounds,
  extra_uncond: &'a [TokenStream],
}

/// Emits a private field-typed associated helper for evaluating a non-literal field default
/// consistently with constructors (so control flow such as `return` stays inside the field
/// initializer rather than escaping `Default::default()`).
fn emit_default_helper(spec: DefaultHelper<'_, '_>) -> TokenStream {
  let DefaultHelper {
    cx,
    outer_cfgs,
    name,
    ret_ty,
    body_allow,
    body,
    cond_bounds,
    extra_uncond,
  } = spec;
  let model = cx.model;
  let dep_allow = deprecated_allow(cx.item_deprecated);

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
      item_attrs: quote!(#dep_allow),
      crate_path: model.crate_path(),
      generics: model.generics(),
      extra_impl_lt: None,
      trait_prefix: TokenStream::new(),
      ident: model.ident(),
      body: quote! {
        {
          #[inline(always)]
          #body_allow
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
      #body_allow
      fn #name() -> #ret_ty
    };
    let fn_body = quote!({ #body });
    cond_bounds.macro_chain_method(ChainMethod {
      item_cfgs: outer_cfgs,
      crate_path: model.crate_path(),
      generics: model.generics(),
      ident: model.ident(),
      impl_attrs: quote!(#dep_allow),
      base_preds: extra_uncond,
      fn_head,
      fn_body,
    })
  }
}

struct DefaultBody<'a> {
  body_allow: Option<TokenStream>,
  body: TokenStream,
  cond_bounds: &'a ConditionalBounds,
  extra_uncond: &'a [TokenStream],
}

fn emit_impl(cx: &DefaultCx<'_>, outer_cfgs: &[TokenStream], spec: DefaultBody<'_>) -> TokenStream {
  let model = cx.model;
  let ident = model.ident();
  let dep_allow = deprecated_allow(cx.item_deprecated);
  let DefaultBody {
    body_allow,
    body,
    cond_bounds,
    extra_uncond,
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
    emit_impl_item(ImplItem {
      outer_cfgs: &cfgs,
      item_attrs: quote!(#[automatically_derived] #dep_allow),
      crate_path: model.crate_path(),
      generics: &generics,
      extra_impl_lt: None,
      trait_prefix: quote!(::core::default::Default for),
      ident,
      body: quote! {
        {
          #body_allow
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
        #body_allow
        fn default() -> Self {
          #body
        }
      }
    };
    cond_bounds.macro_chain_impl(ChainImpl {
      item_cfgs: outer_cfgs,
      crate_path: model.crate_path(),
      generics: model.generics(),
      ident,
      item_attrs: quote!(#[automatically_derived] #dep_allow),
      trait_prefix: quote!(::core::default::Default for),
      base_preds: &base_preds,
      impl_body,
    })
  }
}
