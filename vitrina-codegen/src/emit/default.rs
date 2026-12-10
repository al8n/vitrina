//! `impl ::core::default::Default` emission (§10, F16, F17, F23).
//!
//! Under `DefaultMode::Auto`, `Default` delegates to `Self::new()` only when a constructor named
//! `new` exists, is infallible, takes no parameters, and no field has an `init` in `new` that
//! differs from the field's own `default` (F16). Otherwise it builds field by field, adding
//! `where FieldTy: ::core::default::Default` for each active field initialised by
//! `Default::default()` whose type mentions a type or const parameter of the item (F17), and
//! carrying any bounds required by a called `default_x()` helper.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::parse_quote;

use super::{
  ConditionalBounds, FieldCx, ctors::ctor_default_bounds, deprecated_allow, has_deprecated_attr,
  lifetime_allows, options, push_unique_tokens,
};
use crate::{
  ModelError,
  model::{
    CtorModel, CtorRole, DefaultMode, DefaultSource, FieldIdent, FieldModel, Init, StructModel,
    StructShape, merge::role_for,
  },
};

/// Emits `impl ::core::default::Default` for `model`, or nothing when `model.default()` is `None`.
pub(super) fn emit(
  model: &StructModel,
  fields: &[FieldCx<'_>],
  item_cfgs: &[TokenStream],
  item_deprecated: bool,
) -> Result<TokenStream, ModelError> {
  let Some(default_model) = model.default() else {
    return Ok(TokenStream::new());
  };

  let delegate = match default_model.mode() {
    DefaultMode::Auto => auto_delegate(model),
    DefaultMode::Delegate(name) => model.ctors().iter().find(|ctor| ctor.name() == name),
    DefaultMode::Fields => None,
  };

  let mut body_allow = None;
  let mut cond_bounds = ConditionalBounds::default();
  let mut extra_uncond: Vec<TokenStream> = Vec::new();

  let body = if let Some(ctor) = delegate {
    let ctor_const = ctor.common().constness().unwrap_or(false);
    cond_bounds = ctor_default_bounds(model, fields, ctor, ctor_const)?;
    for bound in ctor.common().bounds() {
      push_unique_tokens(&mut extra_uncond, bound.to_token_stream());
    }
    if has_deprecated_attr(ctor.common().attrs()) {
      body_allow = Some(quote!(#[allow(deprecated)]));
    }
    let name = ctor.name();
    quote!(Self::#name())
  } else {
    let mut field_inits = Vec::new();
    let has_deprecated = fields.iter().any(|cx| {
      has_deprecated_attr(cx.field.attrs())
        || cx.field.default().is_some_and(|default| {
          default
            .constant()
            .is_some_and(|c| has_deprecated_attr(c.common().attrs()))
            || default
              .func()
              .is_some_and(|f| has_deprecated_attr(f.common().attrs()))
        })
    });
    if has_deprecated {
      body_allow = Some(quote!(#[allow(deprecated)]));
    }

    for cx in fields {
      let field = cx.field;
      let cfgs = cx.cfgs();
      let ty = cx.ty();
      let expr = match field.default() {
        Some(default) => {
          let init = options::default_init(cx, default, false)?;
          cond_bounds.push(cx.raw_preds(), init.bounds);
          init.expr
        }
        None => {
          if field.mentions_param(model.generics()) {
            cond_bounds.push(cx.raw_preds(), [quote!(#ty: ::core::default::Default)]);
          }
          quote!(::core::default::Default::default())
        }
      };

      match model.shape() {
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

    match model.shape() {
      StructShape::Named => quote!(Self { #(#field_inits,)* }),
      StructShape::Tuple => quote!(Self(#(#field_inits,)*)),
      StructShape::Unit => quote!(Self),
    }
  };

  for bound in default_model.bounds() {
    push_unique_tokens(&mut extra_uncond, bound.to_token_stream());
  }

  let ident = model.ident();
  let dep_allow = deprecated_allow(item_deprecated);

  let emit_with = |branch_cfg: Option<TokenStream>, preds: Vec<TokenStream>| -> TokenStream {
    let mut generics = model.generics().clone();
    let mut all_preds = preds;
    for bound in &extra_uncond {
      push_unique_tokens(&mut all_preds, bound.clone());
    }
    if !all_preds.is_empty() {
      let clause = generics.make_where_clause();
      for pred in all_preds {
        clause.predicates.push(parse_quote!(#pred));
      }
    }
    let allow = lifetime_allows(&generics);
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    quote! {
      #(#item_cfgs)*
      #branch_cfg
      #[automatically_derived]
      #dep_allow
      #allow
      impl #impl_generics ::core::default::Default for #ident #ty_generics #where_clause {
        #body_allow
        fn default() -> Self {
          #body
        }
      }
    }
  };

  if !cond_bounds.has_gated() {
    Ok(emit_with(None, cond_bounds.unconditional().to_vec()))
  } else if cond_bounds.uses_direct_branches() {
    let impls: Vec<TokenStream> = cond_bounds
      .direct_branches()
      .into_iter()
      .map(|(branch_cfg, preds)| emit_with(Some(branch_cfg), preds))
      .collect();
    Ok(quote!(#(#impls)*))
  } else {
    let mut base_preds: Vec<TokenStream> = model
      .generics()
      .where_clause
      .iter()
      .flat_map(|w| w.predicates.iter().map(ToTokens::to_token_stream))
      .collect();
    for bound in &extra_uncond {
      push_unique_tokens(&mut base_preds, bound.clone());
    }
    let allow = lifetime_allows(model.generics());
    let (impl_generics, ty_generics, _) = model.generics().split_for_impl();
    let impl_head = quote! {
      #[automatically_derived]
      #dep_allow
      #allow
      impl #impl_generics ::core::default::Default for #ident #ty_generics
    };
    let impl_body = quote! {
      {
        #body_allow
        fn default() -> Self {
          #body
        }
      }
    };
    Ok(cond_bounds.macro_chain_impl(item_cfgs, &base_preds, impl_head, impl_body))
  }
}

/// Returns the `new` constructor if `DefaultMode::Auto` may delegate to it (F16).
fn auto_delegate(model: &StructModel) -> Option<&CtorModel> {
  let ctor = model.ctors().iter().find(|ctor| ctor.name() == "new")?;
  if ctor.is_fallible() || model.ctor_takes_params(ctor) {
    return None;
  }
  let contradicts = model
    .fields()
    .iter()
    .any(|field| init_differs_from_default(field, role_for(field, ctor.name())));
  (!contradicts).then_some(ctor)
}

/// Whether a field has an `init` in `new` that disagrees with its own `default` (F16).
fn init_differs_from_default(field: &FieldModel, role: Option<&CtorRole>) -> bool {
  let Some(init) = role.and_then(CtorRole::init) else {
    return false;
  };
  let Some(default) = field.default() else {
    return false;
  };
  match (init, default.source()) {
    (Init::Path(a), DefaultSource::Path(b)) => a != b,
    (Init::Value(a), DefaultSource::Value(b)) => a != b,
    _ => true,
  }
}
