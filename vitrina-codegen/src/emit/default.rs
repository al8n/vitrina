//! `impl ::core::default::Default` emission (§10, F16, F17, F23).
//!
//! Under `DefaultMode::Auto`, `Default` delegates to `Self::new()` only when a constructor named
//! `new` exists, is infallible, takes no parameters, and no field has an `init` in `new` that
//! differs from the field's own `default` (F16). Otherwise it builds field by field, adding
//! `where FieldTy: ::core::default::Default` for each field initialised by `Default::default()`
//! whose type mentions a type or const parameter of the item (F17).

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse_quote;

use super::{FieldCx, ctors::push_unique_ty, lifetime_allows, options};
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
) -> Result<TokenStream, ModelError> {
  let Some(default_model) = model.default() else {
    return Ok(TokenStream::new());
  };

  let delegate = match default_model.mode() {
    DefaultMode::Auto => auto_delegate(model),
    DefaultMode::Delegate(name) => model.ctors().iter().find(|ctor| ctor.name() == name),
    DefaultMode::Fields => None,
  };

  let mut generics = model.generics().clone();
  let mut body_allow = None;

  let body = if let Some(ctor) = delegate {
    let mut default_bound_tys = Vec::new();
    for cx in fields {
      let field = cx.field;
      if role_for(field, ctor.name())
        .and_then(CtorRole::init)
        .is_some()
      {
        continue;
      }
      let needs_default = match field.default() {
        Some(default) => options::default_needs_trait_bound(default),
        None => true,
      };
      if needs_default && field.mentions_param(model.generics()) {
        push_unique_ty(&mut default_bound_tys, cx.ty());
      }
    }
    for ty in default_bound_tys {
      generics
        .make_where_clause()
        .predicates
        .push(parse_quote!(#ty: ::core::default::Default));
    }
    if !ctor.common().bounds().is_empty() {
      generics
        .make_where_clause()
        .predicates
        .extend(ctor.common().bounds().iter().cloned());
    }
    let name = ctor.name();
    quote!(Self::#name())
  } else {
    let mut default_bound_tys = Vec::new();
    let mut field_inits = Vec::new();
    let has_deprecated = fields.iter().any(|cx| {
      cx.field
        .attrs()
        .iter()
        .any(|attr| attr.path().is_ident("deprecated"))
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
          if options::default_needs_trait_bound(default) && field.mentions_param(model.generics()) {
            push_unique_ty(&mut default_bound_tys, ty);
          }
          options::default_expr(cx, default, false)?
        }
        None => {
          if field.mentions_param(model.generics()) {
            push_unique_ty(&mut default_bound_tys, ty);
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

    for ty in default_bound_tys {
      generics
        .make_where_clause()
        .predicates
        .push(parse_quote!(#ty: ::core::default::Default));
    }

    match model.shape() {
      StructShape::Named => quote!(Self { #(#field_inits,)* }),
      StructShape::Tuple => quote!(Self(#(#field_inits,)*)),
      StructShape::Unit => quote!(Self),
    }
  };

  if !default_model.bounds().is_empty() {
    generics
      .make_where_clause()
      .predicates
      .extend(default_model.bounds().iter().cloned());
  }

  let ident = model.ident();
  let allow = lifetime_allows(&generics);
  let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
  Ok(quote! {
    #(#item_cfgs)*
    #[automatically_derived]
    #allow
    impl #impl_generics ::core::default::Default for #ident #ty_generics #where_clause {
      #body_allow
      fn default() -> Self {
        #body
      }
    }
  })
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
