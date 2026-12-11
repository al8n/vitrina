//! The getter families: `get`, `mut`, `ref`, `ref_mut` and `into`.
//!
//! The four view roles read a field the same way and differ in the trait method they reach: `x()`
//! is the view, `x_mut()` the mutable view, `x_ref()` the storage and `x_ref_mut()` the storage,
//! written. Each takes a view: through the traits (runtime, or const through the viewer), a
//! reference or a copy that bypasses them, `Option::as_ref`, or a pinned type and function.
//!
//! - **The trait path, at run time.** `<F as Viewable>::view(&self.x)`. When the field's type names
//!   a type parameter of the item the method carries `where F: Viewable`, so that a missing impl is
//!   reported where the getter is called; no other path carries a clause on the field type.
//! - **The trait path, in a `const fn`.** The viewer is called by path,
//!   `<<F as ConstViewable>::Viewer>::view(&<F as ConstViewable>::VIEWER, &self.x)`, and never has a
//!   clause: a clause on `F` would stop the projection from normalising.
//! - **`option` shape.** `x_ref()` and `x_ref_mut()` are on by default and are `const fn`s through
//!   `Option::as_ref` and `Option::as_mut`, which work for every inner type. `x()` and `x_mut()`
//!   keep the trait path, since `Option::as_deref` is not `const`.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{Path, Type};

use super::{
  FieldCx, borrow_target, combined_cfgs, has_deprecated_attr, inherited_deprecation,
  method::{Method, Receiver, method_docs},
  names::{Registry, Role, into_name, method_ident},
};
use crate::{
  ModelError,
  model::{CommonOptions, FieldShape, PinnedView, ViewSpec},
};

/// Emits the methods of the getter families of a merged field.
pub(super) fn emit(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
) -> Result<(), ModelError> {
  let families = cx.field.families();
  for spec in families.getters() {
    view_role(cx, names, out, Role::Get, spec.common(), spec.view())?;
  }
  for spec in families.muts() {
    view_role(cx, names, out, Role::Mut, spec.common(), spec.view())?;
  }
  for spec in families.refs() {
    view_role(cx, names, out, Role::Ref, spec.common(), spec.view())?;
  }
  for spec in families.ref_muts() {
    view_role(cx, names, out, Role::RefMut, spec.common(), spec.view())?;
  }
  for spec in families.intos() {
    into(cx, names, out, spec.common())?;
  }
  Ok(())
}

/// How a role reads the field, with the model's defaults filled in.
enum Resolved<'a> {
  /// Through the view traits, with the return type the entry states, if it does.
  Trait(Option<&'a Type>),
  /// `&F` or `&mut F`.
  ByRef,
  /// `F` by copy, or `&mut F` for a write role.
  ByCopy,
  /// `Option<&Inner>` or `Option<&mut Inner>`.
  AsRef,
  /// A pinned type and function.
  Pinned(&'a PinnedView),
}

/// Emits one method of a view role.
fn view_role(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  role: Role,
  common: &CommonOptions,
  view: Option<&ViewSpec>,
) -> Result<(), ModelError> {
  let c = cx.item.crate_path;
  let ty = cx.ty();
  let write = role.is_write();

  // Under `option`, the storage roles are `Option::as_ref` and `Option::as_mut`, which are `const`
  // for every inner type, unless the entry says otherwise.
  let option_storage = cx.is_option() && matches!(role, Role::Ref | Role::RefMut);
  let (resolved, default_const) = match view {
    None if option_storage => (Resolved::AsRef, true),
    None | Some(ViewSpec::Trait) => (Resolved::Trait(None), false),
    Some(ViewSpec::TraitAs(stated)) => (Resolved::Trait(Some(stated)), false),
    Some(ViewSpec::ByRef) => (Resolved::ByRef, false),
    Some(ViewSpec::ByCopy) => (Resolved::ByCopy, false),
    Some(ViewSpec::AsRef) => (Resolved::AsRef, true),
    Some(ViewSpec::Pinned(pinned)) => (Resolved::Pinned(pinned), false),
  };
  let constness = common.constness().unwrap_or(default_const);

  let mut predicates = Vec::new();
  let mut extra_attrs = Vec::new();
  let (ret, body) = match resolved {
    Resolved::Trait(stated) => {
      let ret = match stated {
        Some(stated) => quote!(#stated),
        None => trait_ret(c, ty, role),
      };
      if constness {
        (
          ret,
          cx.ref_body(write, |place| const_call(c, ty, role, &place)),
        )
      } else {
        // The clause is for the field whose type names a parameter of the item, a lifetime
        // included, and for no other: a view may be implemented for some of the item's lifetimes
        // only, as one for `Label<'static>` is. A stated return type (`TraitAs`) omits the
        // automatic clause so the concrete impl can normalise its associated view type; explicit
        // user `bound` predicates still apply.
        if stated.is_none() && cx.field.mentions_generic(cx.item.generics) {
          let bound = if write {
            quote!(ViewableMut)
          } else {
            quote!(Viewable)
          };
          predicates.push(quote!(#ty: #c::#bound));
        }
        (
          ret,
          cx.ref_body(write, |place| runtime_call(c, ty, role, &place)),
        )
      }
    }
    Resolved::ByRef => {
      let target = borrow_target(c, ty);
      let ret = if write {
        quote!(&mut #target)
      } else {
        quote!(&#target)
      };
      (ret, cx.ref_body(write, |place| place))
    }
    Resolved::ByCopy => {
      if write {
        let target = borrow_target(c, ty);
        (quote!(&mut #target), cx.ref_body(true, |place| place))
      } else {
        (quote!(#ty), cx.copy_body())
      }
    }
    Resolved::AsRef => {
      // A stated inner type leaves `Inner<F>` out of the signature, which would have checked that
      // the field is an `Option`, so the body asserts it.
      let (inner, assertion) = match cx.field.shape() {
        FieldShape::Option(shape) => match shape.inner() {
          Some(inner) => (borrow_target(c, inner), assert_optional(c, ty)),
          None => (quote!(#c::Inner<#ty>), TokenStream::new()),
        },
        _ => (quote!(#c::Inner<#ty>), TokenStream::new()),
      };
      if write {
        let call = cx.ref_body(true, |place| quote!(::core::option::Option::as_mut(#place)));
        (
          quote!(::core::option::Option<&mut #inner>),
          quote! {
            #assertion
            #call
          },
        )
      } else {
        let call = cx.ref_body(
          false,
          |place| quote!(::core::option::Option::as_ref(#place)),
        );
        (
          quote!(::core::option::Option<&#inner>),
          quote! {
            #assertion
            #call
          },
        )
      }
    }
    Resolved::Pinned(pinned) => {
      let pinned_ty = pinned.ty();
      let func = pinned.func();
      if pinned.inside_option() {
        // `Option::map` is not `const`, and `is_some` + `as_ref`/`as_mut` + `unwrap` avoids any
        // caller-resolved pattern binding that an in-scope constant could capture or shadow.
        extra_attrs.push(quote!(#[allow(clippy::unnecessary_unwrap)]));
        (
          quote!(::core::option::Option<#pinned_ty>),
          cx.match_option_body(write, func, assert_optional(c, ty)),
        )
      } else {
        (
          quote!(#pinned_ty),
          cx.ref_body(write, |place| quote!(#func(#place))),
        )
      }
    }
  };

  let label = cx.stem.as_deref().unwrap_or("this field");
  let summary = summary(role, &resolved, label);
  let name = match (common.name(), common.rename()) {
    (Some(name), _) | (None, Some(name)) => name.clone(),
    (None, None) => method_ident(&role.default_name(cx.stem()?), cx.span()),
  };

  finish(
    cx,
    names,
    out,
    Built {
      common,
      name,
      summary,
      constness,
      receiver: if write { Receiver::Mut } else { Receiver::Ref },
      ret: quote!(-> #ret),
      predicates,
      attrs: extra_attrs,
      body,
    },
  )
}

/// Emits `into_x`: the field by value.
fn into(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  common: &CommonOptions,
) -> Result<(), ModelError> {
  let ty = cx.ty();
  let name = match (common.name(), common.rename()) {
    (Some(name), _) | (None, Some(name)) => name.clone(),
    (None, None) => method_ident(&into_name(cx.stem()?), cx.span()),
  };
  let label = cx.stem.as_deref().unwrap_or("this field");
  finish(
    cx,
    names,
    out,
    Built {
      common,
      name,
      summary: format!("Returns `{label}` by value, consuming `self`."),
      constness: common.constness().unwrap_or(false),
      receiver: Receiver::Value,
      ret: quote!(-> #ty),
      predicates: cx.sized_bound().into_iter().collect(),
      attrs: Vec::new(),
      body: cx.move_body(),
    },
  )
}

/// A method, before the field's attributes and docs are put on it.
struct Built<'a> {
  common: &'a CommonOptions,
  name: proc_macro2::Ident,
  summary: String,
  constness: bool,
  receiver: Receiver,
  ret: TokenStream,
  predicates: Vec<TokenStream>,
  /// Attributes the emitter adds: after the field's `deprecated`, before the entry's own.
  attrs: Vec<TokenStream>,
  body: TokenStream,
}

/// Takes the method's name, puts the field's docs, `cfg`s and `deprecated` on it, and adds it.
fn finish(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  built: Built<'_>,
) -> Result<(), ModelError> {
  let Built {
    common,
    name,
    summary,
    constness,
    receiver,
    ret,
    mut predicates,
    attrs: extra_attrs,
    body,
  } = built;
  let reg_cfgs = combined_cfgs(cx.cfgs(), common.attrs());
  names.take(&name, cx.site(), &reg_cfgs)?;

  if cx.item.generic && matches!(receiver, Receiver::Value | Receiver::MutValue) {
    predicates.push(quote!(Self: ::core::marker::Sized));
  }
  predicates.extend(common.bounds().iter().map(ToTokens::to_token_stream));
  let mut attrs = deprecated(cx, common.attrs());
  attrs.extend(extra_attrs);
  attrs.extend(common.attrs().iter().map(ToTokens::to_token_stream));

  let method = Method {
    cfgs: cx.cfgs(),
    docs: method_docs(cx.field.docs(), common, summary),
    attrs,
    vis: common.vis().unwrap_or(cx.item.vis),
    constness,
    name,
    generics: TokenStream::new(),
    receiver,
    params: TokenStream::new(),
    ret,
    predicates,
    body,
  };
  out.push(method.into_token_stream());
  Ok(())
}

/// The field's `#[deprecated]` attributes (including conditional `#[cfg_attr(..., deprecated)]`),
/// which its methods carry, and the `allow` that lets their bodies read it. A field without one
/// gives nothing.
pub(super) fn deprecated(cx: &FieldCx<'_>, own: &[syn::Attribute]) -> Vec<TokenStream> {
  let mut attrs = inherited_deprecation(cx.field.attrs(), own);
  if has_deprecated_attr(cx.field.attrs()) {
    attrs.push(quote!(#[allow(deprecated)]));
  }
  attrs
}

/// A statement that asserts the field's type is an `Option`, with `Optional`'s diagnostic, for a
/// method whose signature does not name `Inner<F>`. It is a call in the body, never a clause on the
/// method, and it is `const`.
pub(super) fn assert_optional(c: &Path, ty: &Type) -> TokenStream {
  quote!(#c::__private::__assert_optional::<#ty>();)
}

/// The return type of a role through the traits: `View<'_, F>`, `ViewMut<'_, F>`, `Ref<'_, F>` or
/// `RefMut<'_, F>`.
fn trait_ret(c: &Path, ty: &Type, role: Role) -> TokenStream {
  match role {
    Role::Get => quote!(#c::View<'_, #ty>),
    Role::Mut => quote!(#c::ViewMut<'_, #ty>),
    Role::Ref => quote!(#c::Ref<'_, #ty>),
    Role::RefMut => quote!(#c::RefMut<'_, #ty>),
  }
}

/// The call of a role through the traits, at run time.
fn runtime_call(c: &Path, ty: &Type, role: Role, place: &TokenStream) -> TokenStream {
  let (view_trait, method) = match role {
    Role::Get => (quote!(Viewable), quote!(view)),
    Role::Mut => (quote!(ViewableMut), quote!(view_mut)),
    Role::Ref => (quote!(Viewable), quote!(view_ref)),
    Role::RefMut => (quote!(ViewableMut), quote!(view_ref_mut)),
  };
  quote!(<#ty as #c::#view_trait>::#method(#place))
}

/// The call of a role through the viewer, in a `const fn`: by path, so that a trait in the user's
/// scope cannot take it over.
fn const_call(c: &Path, ty: &Type, role: Role, place: &TokenStream) -> TokenStream {
  let (view_trait, viewer, value, method) = match role {
    Role::Get => (
      quote!(ConstViewable),
      quote!(Viewer),
      quote!(VIEWER),
      quote!(view),
    ),
    Role::Mut => (
      quote!(ConstViewableMut),
      quote!(ViewerMut),
      quote!(VIEWER_MUT),
      quote!(view_mut),
    ),
    Role::Ref => (
      quote!(ConstViewable),
      quote!(Viewer),
      quote!(VIEWER),
      quote!(view_ref),
    ),
    Role::RefMut => (
      quote!(ConstViewableMut),
      quote!(ViewerMut),
      quote!(VIEWER_MUT),
      quote!(view_ref_mut),
    ),
  };
  quote! {
    <<#ty as #c::#view_trait>::#viewer>::#method(&<#ty as #c::#view_trait>::#value, #place)
  }
}

/// The first line of a method's documentation, when the entry gives none.
fn summary(role: Role, resolved: &Resolved<'_>, label: &str) -> String {
  match (resolved, role) {
    (Resolved::Trait(_), Role::Get) => format!("Returns the view of `{label}`."),
    (Resolved::Trait(_), Role::Mut) => format!("Returns the mutable view of `{label}`."),
    (Resolved::Trait(_), Role::Ref) => format!("Returns the storage of `{label}`, by reference."),
    (Resolved::Trait(_), Role::RefMut) => {
      format!("Returns the storage of `{label}`, by mutable reference.")
    }
    (Resolved::ByRef, Role::Get | Role::Ref) => format!("Returns a reference to `{label}`."),
    (Resolved::ByRef, Role::Mut | Role::RefMut) => {
      format!("Returns a mutable reference to `{label}`.")
    }
    (Resolved::ByCopy, Role::Get | Role::Ref) => format!("Returns a copy of `{label}`."),
    (Resolved::ByCopy, Role::Mut | Role::RefMut) => {
      format!("Returns a mutable reference to `{label}`.")
    }
    (Resolved::AsRef, Role::Get | Role::Ref) => {
      format!("Returns `{label}` as an `Option` of a reference.")
    }
    (Resolved::AsRef, Role::Mut | Role::RefMut) => {
      format!("Returns `{label}` as an `Option` of a mutable reference.")
    }
    (Resolved::Pinned(_), Role::Get | Role::Ref) => {
      format!("Returns the pinned view of `{label}`.")
    }
    (Resolved::Pinned(_), Role::Mut | Role::RefMut) => {
      format!("Returns the pinned mutable view of `{label}`.")
    }
  }
}
