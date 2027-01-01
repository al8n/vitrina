//! The mutator families (`setter`, `with`, `clear`, `update`, `maybe_set`, `maybe_with`,
//! `without`, `take`, `toggle`, `set_if`, `with_if`) and the `seq` table. The `map`, `set`, and
//! optional-collection tables are `tables`', which assemble their methods through `finish` here.
//!
//! Every mutator's return type follows its receiver.
//!
//! - `&mut self` mutators that yield no value return `&mut Self`;
//! - `mut self` builders return `Self` and carry `#[must_use]`;
//! - methods that yield a value (`take`, `remove`, `pop`) return that value;
//! - fallible `setter` and `with` return `Result<&mut Self, E>` and `Result<Self, E>`.
//!
//! No method carries a where-clause on the field type for `Optional`: a signature that names
//! `Inner<F>` carries the check itself, and a method whose signature does not asserts in its body
//! through `__private::__assert_optional`. For `Sequence`, methods on fields whose type names an
//! item generic parameter carry `<field_ty>: Sequence` (or `Sequence<Item = E>` when an element
//! type is stated, and `SequenceContains<…>` for `contains`) so generic storage types stay
//! instantiable without an impl-level bound.

use proc_macro2::{Ident, Span, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::Lifetime;

use super::{
  FieldCx, Presence, borrow_target, cfg_any, combined_cfgs, fresh_param_ident,
  getters::{assert_optional, deprecated},
  input_sized_bounds_of, is_builtin,
  lifetimes::{Elision, fill_elided, may_hide_lifetime},
  method::{Method, Receiver, method_docs},
  names::{
    Registry, clear_name, explicit_method_ident, maybe_set_name, maybe_with_name, method_ident,
    replace_name, set_if_name, set_name, take_name, toggle_name, unraw, update_name, with_if_name,
    with_name, without_name,
  },
  predicate_subject, presence, push_unique_tokens, sized_bounds_of,
};
use crate::{
  ModelError, Rule,
  model::{CommonOptions, Conversion, FieldShape, GeneratedParam, SeqKey},
};

/// Emits the methods of the mutator families and the `seq` table of a merged field.
pub(super) fn emit(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
) -> Result<(), ModelError> {
  let families = cx.field.families();
  for spec in families.setters() {
    assign(
      cx,
      names,
      out,
      spec.common(),
      spec.conversion(),
      spec.wrap_some().unwrap_or(false),
      false,
    )?;
  }
  for spec in families.withs() {
    assign(
      cx,
      names,
      out,
      spec.common(),
      spec.conversion(),
      spec.wrap_some().unwrap_or(false),
      true,
    )?;
  }
  for spec in families.clears() {
    clear(cx, names, out, spec.common(), false)?;
  }
  for spec in families.updates() {
    update(cx, names, out, spec.common())?;
  }
  for spec in families.maybe_sets() {
    maybe(cx, names, out, spec.common(), false)?;
  }
  for spec in families.maybe_withs() {
    maybe(cx, names, out, spec.common(), true)?;
  }
  for spec in families.withouts() {
    clear(cx, names, out, spec.common(), true)?;
  }
  for spec in families.takes() {
    take(cx, names, out, spec.common())?;
  }
  for spec in families.replaces() {
    replace(cx, names, out, spec.common())?;
  }
  for spec in families.toggles() {
    toggle(cx, names, out, spec.common())?;
  }
  for spec in families.set_ifs() {
    flag_if(cx, names, out, spec.common(), false)?;
  }
  for spec in families.with_ifs() {
    flag_if(cx, names, out, spec.common(), true)?;
  }
  vec_rows(cx, names, out)?;
  Ok(())
}

/// Emits one `set` (`consuming = false`) or `with` (`consuming = true`) method.
fn assign(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  common: &CommonOptions,
  conversion: Option<&Conversion>,
  wrap_some: bool,
  consuming: bool,
) -> Result<(), ModelError> {
  let c = cx.item.crate_path;
  let ty = cx.ty();
  let constness = common.constness().unwrap_or(false);
  let (inner_ty, inner_stated) = option_inner(cx);
  let target_ty = if wrap_some { inner_ty } else { quote!(#ty) };
  let ok_ty = if consuming {
    quote!(Self)
  } else {
    quote!(&mut Self)
  };
  let mut receiver = if consuming {
    Receiver::MutValue
  } else {
    Receiver::Mut
  };
  let conversion = conversion.unwrap_or(&Conversion::None);
  let fallible = match conversion {
    Conversion::TryInto(_) => true,
    Conversion::Fn(fn_conv) => fn_conv.fallible(),
    Conversion::None | Conversion::Into => false,
  };
  let mut extra_attrs = Vec::new();
  if consuming && !fallible {
    push_must_use(common, &mut extra_attrs);
  }
  let sig_names_inner = wrap_some
    && !inner_stated
    && !matches!(conversion, Conversion::Fn(fn_conv) if fn_conv.ty().is_some());
  let assertion = if wrap_some && !sig_names_inner {
    assert_optional(c, ty)
  } else {
    TokenStream::new()
  };

  let store = |value: TokenStream| cx.assign_value_stmt(value, wrap_some);

  let mut generics = TokenStream::new();
  let mut predicates = Vec::new();
  let (params, ret, body) = match conversion {
    Conversion::None => {
      let assign = store(quote!(__vitrina_value));
      (
        quote!(__vitrina_value: #target_ty),
        quote!(-> #ok_ty),
        quote! {
          #assertion
          #assign
          self
        },
      )
    }
    Conversion::Into => {
      let assign = store(quote!(::core::convert::Into::<#target_ty>::into(__vitrina_value)));
      (
        quote!(__vitrina_value: impl ::core::convert::Into<#target_ty>),
        quote!(-> #ok_ty),
        quote! {
          #assertion
          #assign
          self
        },
      )
    }
    Conversion::TryInto(try_into) => {
      let v_param = Ident::new(GeneratedParam::Value.name(), Span::call_site());
      generics = quote!(<#v_param: ::core::convert::TryInto<#target_ty>>);
      // A visible elided lifetime in the error names the receiver's borrow. The where-clause
      // cannot elide it (E0637 / E0106), so it must be named. For a path that may hide a lifetime,
      // `fn(&()) -> #err_ty` evaluates the error at a lifetime the conversion bound can infer.
      let ret = match try_into.error() {
        Some(err_ty) if !consuming && may_hide_lifetime(err_ty, cx.item.generics) => {
          let lifetime = Lifetime::new(GeneratedParam::Lifetime.name(), Span::call_site());
          let filled_err = fill_elided(err_ty, &lifetime);
          generics = quote!(<#lifetime, #v_param: ::core::convert::TryInto<#target_ty>>);
          predicates.push(quote!(
            #c::__private::ReturnOf<#lifetime, fn(&()) -> #filled_err>:
              ::core::convert::From<<#v_param as ::core::convert::TryInto<#target_ty>>::Error>
          ));
          if Elision::of(err_ty).elided == 0 {
            quote!(-> ::core::result::Result<&mut Self, #c::__private::ReturnOf<#lifetime, fn(&()) -> #filled_err>>)
          } else {
            receiver = Receiver::MutNamed;
            quote!(-> #c::__private::TrySetResult<#lifetime, Self, fn(&()) -> #filled_err>)
          }
        }
        Some(err_ty) => {
          let mut ok_ty = ok_ty.clone();
          let err_ty = if !consuming && Elision::of(err_ty).elided > 0 {
            let lifetime = Lifetime::new(GeneratedParam::Lifetime.name(), Span::call_site());
            receiver = Receiver::MutNamed;
            ok_ty = quote!(&#lifetime mut Self);
            generics = quote!(<#lifetime, #v_param: ::core::convert::TryInto<#target_ty>>);
            fill_elided(err_ty, &lifetime)
          } else {
            err_ty.clone()
          };
          let subject = predicate_subject(&err_ty);
          predicates.push(quote!(
            #subject: ::core::convert::From<<#v_param as ::core::convert::TryInto<#target_ty>>::Error>
          ));
          quote!(-> ::core::result::Result<#ok_ty, #err_ty>)
        }
        None => {
          quote!(-> ::core::result::Result<#ok_ty, <#v_param as ::core::convert::TryInto<#target_ty>>::Error>)
        }
      };
      let assign = store(quote!(__vitrina_value));
      (
        quote!(__vitrina_value: #v_param),
        ret,
        quote! {
          #assertion
          let __vitrina_value = <#v_param as ::core::convert::TryInto<#target_ty>>::try_into(__vitrina_value)?;
          #assign
          ::core::result::Result::Ok(self)
        },
      )
    }
    Conversion::Fn(fn_conv) => {
      let param_ty = fn_conv
        .ty()
        .map(ToTokens::to_token_stream)
        .unwrap_or_else(|| target_ty.clone());
      let func = fn_conv.func();
      let avoid_paths: Vec<&syn::ExprPath> = func.plain_path().into_iter().collect();
      let param = fresh_param_ident(
        &Ident::new("__vitrina_value", Span::call_site()),
        &avoid_paths,
        &[],
      );
      let call = func.emit_call(c, quote!(#param), constness);
      if fn_conv.fallible() {
        let err_ty = fn_conv
          .error()
          .ok_or_else(|| ModelError::new(cx.site(), Rule::TryWithoutError))?;
        let assign = if constness {
          let assign = store(quote!(#param));
          quote! {
            let #param = match #call {
              ::core::result::Result::Ok(__vitrina_value) => __vitrina_value,
              ::core::result::Result::Err(__vitrina_err) => {
                return ::core::result::Result::Err(__vitrina_err);
              }
            };
            #assign
          }
        } else {
          cx.assign_conversion_stmt(quote!(#call?), wrap_some)
        };
        (
          quote!(#param: #param_ty),
          quote!(-> ::core::result::Result<#ok_ty, #err_ty>),
          quote! {
            #assertion
            #assign
            ::core::result::Result::Ok(self)
          },
        )
      } else {
        let assign = cx.assign_conversion_stmt(call, wrap_some);
        (
          quote!(#param: #param_ty),
          quote!(-> #ok_ty),
          quote! {
            #assertion
            #assign
            self
          },
        )
      }
    }
  };

  // The value moves in by value, as does a conversion's input: each such type is sized.
  if wrap_some {
    if let Ok(target) = syn::parse2::<syn::Type>(target_ty.clone()) {
      for bound in sized_bounds_of(&target, cx.item.generics) {
        push_unique_tokens(&mut predicates, bound);
      }
    }
  } else {
    for bound in cx.sized_bounds() {
      push_unique_tokens(&mut predicates, bound);
    }
  }
  if let Conversion::Fn(fn_conv) = conversion {
    if let Some(input) = fn_conv.ty() {
      for bound in input_sized_bounds_of(input, cx.item.generics) {
        push_unique_tokens(&mut predicates, bound);
      }
    }
  }

  let label = cx.stem.as_deref().unwrap_or("this field");
  let summary = if consuming {
    format!("Sets `{label}` and returns `self`.")
  } else {
    format!("Sets `{label}`.")
  };
  let name = entry_name(cx, common, if consuming { with_name } else { set_name })?;

  finish(
    cx,
    names,
    out,
    Built {
      common,
      name,
      summary,
      constness,
      generics,
      receiver,
      params,
      ret,
      predicates,
      attrs: extra_attrs,
      body,
    },
  )
}

/// Emits `clear_x` (`consuming = false`) or `without_x` (`consuming = true`).
fn clear(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  common: &CommonOptions,
  consuming: bool,
) -> Result<(), ModelError> {
  let c = cx.item.crate_path;
  let ty = cx.ty();
  let constness = common.constness().unwrap_or(false);
  let mut predicates = Vec::new();
  let mut extra_attrs = Vec::new();
  if consuming {
    push_must_use(common, &mut extra_attrs);
  }

  let body = match cx.field.shape() {
    FieldShape::Optional(_) => {
      let assertion = assert_optional(c, ty);
      let assign = cx.assign_stmt(quote!(::core::option::Option::None));
      quote! {
        #assertion
        #assign
        self
      }
    }
    FieldShape::Seq(shape) => {
      if cx.field.names_item_param(cx.item.generics) {
        let subject = predicate_subject(ty);
        let bound = match shape.element() {
          Some(elem) => quote!(#subject: #c::Sequence<Item = #elem>),
          None => quote!(#subject: #c::Sequence),
        };
        predicates.push(bound);
      }
      let truncate = cx.mutate_stmt(|place| quote!(<#ty as #c::Sequence>::truncate(#place, 0);));
      quote! {
        #truncate
        self
      }
    }
    // A shape impl may hold only for some of the item's parameters.
    FieldShape::Map(_) | FieldShape::Set(_) => {
      let shape_trait = if matches!(cx.field.shape(), FieldShape::Map(_)) {
        quote!(#c::Mapping)
      } else {
        quote!(#c::Set)
      };
      if cx.field.names_item_param(cx.item.generics) {
        let subject = predicate_subject(ty);
        predicates.push(quote!(#subject: #shape_trait));
      }
      let call = cx.mutate_stmt(|place| quote!(<#ty as #shape_trait>::clear(#place);));
      quote! {
        #call
        self
      }
    }
    FieldShape::Plain => {
      if cx.field.mentions_generic(cx.item.generics) {
        let subject = predicate_subject(ty);
        predicates.push(quote!(#subject: ::core::default::Default));
      }
      let assign = cx.assign_stmt(quote!(::core::default::Default::default()));
      quote! {
        #assign
        self
      }
    }
  };

  let label = cx.stem.as_deref().unwrap_or("this field");
  let summary = if consuming {
    format!("Clears `{label}` and returns `self`.")
  } else {
    format!("Clears `{label}`.")
  };
  let name = entry_name(
    cx,
    common,
    if consuming { without_name } else { clear_name },
  )?;

  finish(
    cx,
    names,
    out,
    Built {
      common,
      name,
      summary,
      constness,
      generics: TokenStream::new(),
      receiver: if consuming {
        Receiver::MutValue
      } else {
        Receiver::Mut
      },
      params: TokenStream::new(),
      ret: if consuming {
        quote!(-> Self)
      } else {
        quote!(-> &mut Self)
      },
      predicates,
      attrs: extra_attrs,
      body,
    },
  )
}

/// Emits `update_x`.
fn update(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  common: &CommonOptions,
) -> Result<(), ModelError> {
  let ty = cx.ty();
  let ty_ref = borrow_target(cx.item.crate_path, ty);
  let label = cx.stem.as_deref().unwrap_or("this field");
  let name = entry_name(cx, common, update_name)?;
  let call = cx.mutate_stmt(|place| quote!(__vitrina_f(#place);));

  finish(
    cx,
    names,
    out,
    Built {
      common,
      name,
      summary: format!("Updates `{label}` in place with `f`."),
      constness: false,
      generics: TokenStream::new(),
      receiver: Receiver::Mut,
      params: quote!(__vitrina_f: impl ::core::ops::FnOnce(&mut #ty_ref)),
      ret: quote!(-> &mut Self),
      predicates: Vec::new(),
      attrs: Vec::new(),
      body: quote! {
        #call
        self
      },
    },
  )
}

/// Emits `maybe_set_x` (`consuming = false`) or `maybe_with_x` (`consuming = true`).
fn maybe(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  common: &CommonOptions,
  consuming: bool,
) -> Result<(), ModelError> {
  let c = cx.item.crate_path;
  let ty = cx.ty();
  let (inner_ty, inner_stated) = option_inner(cx);
  let assertion = if inner_stated {
    assert_optional(c, ty)
  } else {
    TokenStream::new()
  };
  let mut extra_attrs = Vec::new();
  if consuming {
    push_must_use(common, &mut extra_attrs);
  }

  let label = cx.stem.as_deref().unwrap_or("this field");
  let summary = if consuming {
    format!("Sets `{label}` to `value` (or `None` to clear it) and returns `self`.")
  } else {
    format!("Sets `{label}` to `value` (or `None` to clear it).")
  };
  let name = entry_name(
    cx,
    common,
    if consuming {
      maybe_with_name
    } else {
      maybe_set_name
    },
  )?;
  let assign = cx.assign_stmt(quote!(__vitrina_value));

  finish(
    cx,
    names,
    out,
    Built {
      common,
      name,
      summary,
      constness: common.constness().unwrap_or(false),
      generics: TokenStream::new(),
      receiver: if consuming {
        Receiver::MutValue
      } else {
        Receiver::Mut
      },
      params: quote!(__vitrina_value: ::core::option::Option<#inner_ty>),
      ret: if consuming {
        quote!(-> Self)
      } else {
        quote!(-> &mut Self)
      },
      predicates: Vec::new(),
      attrs: extra_attrs,
      body: quote! {
        #assertion
        #assign
        self
      },
    },
  )
}

/// Emits `take_x`.
///
/// A `map`, `members`, or generic `vec` field takes through the runtime's `TakeDefault`, whose
/// one impl covers every `T: Default`, so that the method's clause never repeats a `Default`
/// predicate that the item states in another spelling of the field's type. Concrete `vec` fields
/// and every other field take as 0.1.0 does.
fn take(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  common: &CommonOptions,
) -> Result<(), ModelError> {
  let ty = cx.ty();
  let mut predicates = Vec::new();
  let table = matches!(cx.field.shape(), FieldShape::Map(_) | FieldShape::Set(_));
  let generic_vec =
    matches!(cx.field.shape(), FieldShape::Seq(_)) && cx.field.mentions_generic(cx.item.generics);
  let use_take_default = table || generic_vec;
  let take_default = {
    let c = cx.item.crate_path;
    quote!(#c::__private::TakeDefault)
  };
  if use_take_default {
    if generic_vec || cx.field.names_item_param(cx.item.generics) {
      let subject = predicate_subject(ty);
      predicates.push(quote!(#subject: #take_default));
    }
  } else if cx.field.mentions_generic(cx.item.generics) {
    let subject = predicate_subject(ty);
    predicates.push(quote!(#subject: ::core::default::Default));
  }
  let body = if use_take_default {
    cx.ref_body(
      true,
      |place| quote!(<#ty as #take_default>::take_default(#place)),
    )
  } else {
    let take_span = cx.span().resolved_at(Span::call_site());
    cx.ref_body_spanned(
      true,
      take_span,
      |place| quote_spanned!(take_span=> ::core::mem::take(#place)),
    )
  };
  let label = cx.stem.as_deref().unwrap_or("this field");
  let name = entry_name(cx, common, take_name)?;

  finish(
    cx,
    names,
    out,
    Built {
      common,
      name,
      summary: format!("Takes `{label}` out, leaving the default of its type."),
      constness: false,
      generics: TokenStream::new(),
      receiver: Receiver::Mut,
      params: TokenStream::new(),
      ret: quote!(-> #ty),
      predicates,
      attrs: Vec::new(),
      body,
    },
  )
}

/// Emits `replace_x`.
fn replace(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  common: &CommonOptions,
) -> Result<(), ModelError> {
  let ty = cx.ty();
  let predicates = cx.sized_bounds();
  let body = cx.ref_body(
    true,
    |place| quote!(::core::mem::replace(#place, __vitrina_value)),
  );
  let label = cx.stem.as_deref().unwrap_or("this field");
  let name = entry_name(cx, common, replace_name)?;

  finish(
    cx,
    names,
    out,
    Built {
      common,
      name,
      summary: format!("Replaces `{label}` with `value`, returning the previous value."),
      constness: common.constness().unwrap_or(false),
      generics: TokenStream::new(),
      receiver: Receiver::Mut,
      params: quote!(__vitrina_value: #ty),
      ret: quote!(-> #ty),
      predicates,
      attrs: Vec::new(),
      body,
    },
  )
}

/// Emits `toggle_x`.
fn toggle(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  common: &CommonOptions,
) -> Result<(), ModelError> {
  let label = cx.stem.as_deref().unwrap_or("this field");
  let name = entry_name(cx, common, toggle_name)?;
  let flip = cx.toggle_stmt();

  finish(
    cx,
    names,
    out,
    Built {
      common,
      name,
      summary: format!("Flips `{label}`."),
      constness: common.constness().unwrap_or(false),
      generics: TokenStream::new(),
      receiver: Receiver::Mut,
      params: TokenStream::new(),
      ret: quote!(-> &mut Self),
      predicates: Vec::new(),
      attrs: Vec::new(),
      // Require `bool` to reject integer fields, whose `!` operator flips bits.
      body: quote! {
        #flip
        self
      },
    },
  )
}

/// Emits `set_x_if` (`consuming = false`) or `with_x_if` (`consuming = true`).
fn flag_if(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  common: &CommonOptions,
  consuming: bool,
) -> Result<(), ModelError> {
  let mut extra_attrs = Vec::new();
  if consuming {
    push_must_use(common, &mut extra_attrs);
  }
  let label = cx.stem.as_deref().unwrap_or("this field");
  let summary = if consuming {
    format!("Sets `{label}` to `true` when `cond` holds, and returns `self`.")
  } else {
    format!("Sets `{label}` to `true` when `cond` holds.")
  };
  let name = entry_name(
    cx,
    common,
    if consuming { with_if_name } else { set_if_name },
  )?;
  let span = cx.ty_span();
  let assign = cx.assign_stmt(quote_spanned!(span=> true));

  finish(
    cx,
    names,
    out,
    Built {
      common,
      name,
      summary,
      constness: common.constness().unwrap_or(false),
      generics: TokenStream::new(),
      receiver: if consuming {
        Receiver::MutValue
      } else {
        Receiver::Mut
      },
      params: quote!(__vitrina_cond: ::core::primitive::bool),
      ret: if consuming {
        quote!(-> Self)
      } else {
        quote!(-> &mut Self)
      },
      predicates: Vec::new(),
      attrs: extra_attrs,
      body: quote! {
        if __vitrina_cond {
          #assign
        }
        self
      },
    },
  )
}

/// Emits every enabled row of a field's `vec` table.
fn vec_rows(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
) -> Result<(), ModelError> {
  let c = cx.item.crate_path;
  let ty = cx.ty();
  let (singular, elem_ty, elem_ref, stated_elem) = match cx.field.shape() {
    FieldShape::Seq(shape) => (
      shape.singular().map(unraw),
      shape
        .element()
        .map(ToTokens::to_token_stream)
        .unwrap_or_else(|| cx.projection("Item")),
      shape
        .element()
        .map(|elem| borrow_target(c, elem))
        .unwrap_or_else(|| cx.projection("Item")),
      shape.element(),
    ),
    _ => return Ok(()),
  };

  let label = cx.stem.as_deref().unwrap_or("this field");
  let subject = predicate_subject(ty);
  let sequence = cx
    .field
    .names_item_param(cx.item.generics)
    .then(|| match stated_elem {
      Some(elem) => quote!(#subject: #c::Sequence<Item = #elem>),
      None => quote!(#subject: #c::Sequence),
    });
  let table = cx.field.families().seq();
  for key in SeqKey::ALL {
    let row = table.row(key);
    if row.enabled() != Some(true) {
      continue;
    }
    let common = row.common();
    let name = match common.rename() {
      Some(rename) => explicit_method_ident(rename),
      None => {
        let default = key
          .method_name(cx.stem()?, singular.as_deref())
          .ok_or_else(|| ModelError::new(cx.site(), Rule::AppendWithoutItem))?;
        method_ident(&default, cx.span())
      }
    };

    let mut generics = TokenStream::new();
    let mut predicates = Vec::new();
    if !matches!(key, SeqKey::Contains) {
      predicates.extend(sequence.clone());
    }
    let mut extra_attrs = Vec::new();
    let (receiver, params, ret, body, summary) = match key {
      SeqKey::Len => (
        Receiver::Ref,
        TokenStream::new(),
        quote!(-> ::core::primitive::usize),
        cx.ref_body(
          false,
          |place| quote!(<[#elem_ty]>::len(<#ty as #c::Sequence>::as_slice(#place))),
        ),
        format!("Returns the number of items in `{label}`."),
      ),
      SeqKey::IsEmpty => (
        Receiver::Ref,
        TokenStream::new(),
        quote!(-> ::core::primitive::bool),
        cx.ref_body(
          false,
          |place| quote!(<[#elem_ty]>::is_empty(<#ty as #c::Sequence>::as_slice(#place))),
        ),
        format!("Returns whether `{label}` is empty."),
      ),
      SeqKey::At => (
        Receiver::Ref,
        quote!(__vitrina_index: ::core::primitive::usize),
        quote!(-> ::core::option::Option<&#elem_ref>),
        cx.ref_body(
          false,
          |place| quote!(<[#elem_ty]>::get(<#ty as #c::Sequence>::as_slice(#place), __vitrina_index)),
        ),
        format!("Returns the item of `{label}` at `index`, if any."),
      ),
      SeqKey::AtMut => (
        Receiver::Mut,
        quote!(__vitrina_index: ::core::primitive::usize),
        quote!(-> ::core::option::Option<&mut #elem_ref>),
        cx.ref_body(
          true,
          |place| quote!(<[#elem_ty]>::get_mut(<#ty as #c::Sequence>::as_mut_slice(#place), __vitrina_index)),
        ),
        format!("Returns the item of `{label}` at `index`, mutably, if any."),
      ),
      SeqKey::Contains => {
        // Element equality and `PartialEq` live on a blanket helper trait parameterized by a
        // method type parameter so a concrete struct with a non-`PartialEq` element still compiles
        // unless `contains` is called, without adding a `Sequence<Item = …>` projection
        // equality that conflicts with an enclosing `V: Sequence<Item = T>` bound.
        let item_param = Ident::new(GeneratedParam::Item.name(), Span::call_site());
        generics = quote!(<#item_param>);
        let subject = predicate_subject(ty);
        predicates.push(quote!(#subject: #c::__private::SequenceContains<#item_param>));
        (
          Receiver::Ref,
          quote!(__vitrina_value: &#item_param),
          quote!(-> ::core::primitive::bool),
          cx.ref_body(false, |place| {
            quote!(<#ty as #c::__private::SequenceContains<#item_param>>::contains(
              #place,
              __vitrina_value,
            ))
          }),
          format!("Returns whether `{label}` contains `value`."),
        )
      }
      SeqKey::Iter => (
        Receiver::Ref,
        TokenStream::new(),
        quote!(-> ::core::slice::Iter<'_, #elem_ty>),
        cx.ref_body(
          false,
          |place| quote!(<[#elem_ty]>::iter(<#ty as #c::Sequence>::as_slice(#place))),
        ),
        format!("Returns an iterator over the items of `{label}`."),
      ),
      SeqKey::IterMut => (
        Receiver::Mut,
        TokenStream::new(),
        quote!(-> ::core::slice::IterMut<'_, #elem_ty>),
        cx.ref_body(
          true,
          |place| quote!(<[#elem_ty]>::iter_mut(<#ty as #c::Sequence>::as_mut_slice(#place))),
        ),
        format!("Returns a mutable iterator over the items of `{label}`."),
      ),
      SeqKey::Push => {
        let call = cx.mutate_stmt(|place| quote!(<#ty as #c::Sequence>::push(#place, __vitrina_value);));
        (
          Receiver::Mut,
          quote!(__vitrina_value: #elem_ty),
          quote!(-> &mut Self),
          quote! {
            #call
            self
          },
          format!("Appends `value` to `{label}`."),
        )
      }
      SeqKey::With => {
        push_must_use(common, &mut extra_attrs);
        let call = cx.mutate_stmt(|place| quote!(<#ty as #c::Sequence>::push(#place, __vitrina_value);));
        (
          Receiver::MutValue,
          quote!(__vitrina_value: #elem_ty),
          quote!(-> Self),
          quote! {
            #call
            self
          },
          format!("Appends `value` to `{label}` and returns `self`."),
        )
      }
      SeqKey::Extend => {
        let call =
          cx.mutate_stmt(|place| quote!(<#ty as #c::Sequence>::extend_from(#place, __vitrina_iter);));
        (
          Receiver::Mut,
          quote!(__vitrina_iter: impl ::core::iter::IntoIterator<Item = #elem_ty>),
          quote!(-> &mut Self),
          quote! {
            #call
            self
          },
          format!("Appends every item of `iter` to `{label}`."),
        )
      }
      SeqKey::Insert => {
        let call = cx.mutate_stmt(|place| {
          quote!(<#ty as #c::Sequence>::insert(#place, __vitrina_index, __vitrina_value);)
        });
        (
          Receiver::Mut,
          quote!(__vitrina_index: ::core::primitive::usize, __vitrina_value: #elem_ty),
          quote!(-> &mut Self),
          quote! {
            #call
            self
          },
          format!("Inserts `value` into `{label}` at `index`."),
        )
      }
      SeqKey::Remove => (
        Receiver::Mut,
        quote!(__vitrina_index: ::core::primitive::usize),
        quote!(-> #elem_ty),
        cx.ref_body(
          true,
          |place| quote!(<#ty as #c::Sequence>::remove(#place, __vitrina_index)),
        ),
        format!("Removes and returns the item of `{label}` at `index`."),
      ),
      SeqKey::Pop => (
        Receiver::Mut,
        TokenStream::new(),
        quote!(-> ::core::option::Option<#elem_ty>),
        cx.ref_body(true, |place| quote!(<#ty as #c::Sequence>::pop(#place))),
        format!("Removes and returns the last item of `{label}`, if any."),
      ),
      SeqKey::Retain => {
        let call = cx.mutate_stmt(|place| quote!(<#ty as #c::Sequence>::retain(#place, __vitrina_f);));
        (
          Receiver::Mut,
          quote!(__vitrina_f: impl ::core::ops::FnMut(&#elem_ref) -> ::core::primitive::bool),
          quote!(-> &mut Self),
          quote! {
            #call
            self
          },
          format!("Keeps only the items of `{label}` for which `f` returns `true`."),
        )
      }
      SeqKey::Truncate => {
        let call = cx.mutate_stmt(|place| quote!(<#ty as #c::Sequence>::truncate(#place, __vitrina_len);));
        (
          Receiver::Mut,
          quote!(__vitrina_len: ::core::primitive::usize),
          quote!(-> &mut Self),
          quote! {
            #call
            self
          },
          format!("Shortens `{label}` to at most `len` items."),
        )
      }
    };

    finish(
      cx,
      names,
      out,
      Built {
        common,
        name,
        summary,
        constness: false,
        generics,
        receiver,
        params,
        ret,
        predicates,
        attrs: extra_attrs,
        body,
      },
    )?;
  }
  Ok(())
}

/// Returns the inner type of an `option` field and whether it was stated concretely in the model.
fn option_inner(cx: &FieldCx<'_>) -> (TokenStream, bool) {
  match cx.field.shape() {
    FieldShape::Optional(shape) => match shape.inner() {
      Some(inner) => (quote!(#inner), true),
      None => (cx.projection("Inner"), false),
    },
    _ => (cx.projection("Inner"), false),
  }
}

/// Resolves an entry's method name from `name`, `rename`, or its family default.
fn entry_name(
  cx: &FieldCx<'_>,
  common: &CommonOptions,
  default: fn(&str) -> String,
) -> Result<Ident, ModelError> {
  match (common.name(), common.rename()) {
    (Some(name), _) | (None, Some(name)) => Ok(explicit_method_ident(name)),
    (None, None) => Ok(method_ident(&default(cx.stem()?), cx.span())),
  }
}

/// Adds `#[must_use]` where the entry gives none of its own: nowhere when one of its attributes is
/// `must_use`, and under `not(…)` of their conditions when each one sits in a `cfg_attr`, nested
/// ones included, since rustc warns of a second `must_use` and ignores its message.
pub(super) fn push_must_use(common: &CommonOptions, attrs: &mut Vec<TokenStream>) {
  match presence(common.attrs(), &|meta| is_builtin(meta.path(), "must_use")) {
    Presence::Always => {}
    Presence::Never => attrs.push(quote!(#[must_use])),
    Presence::Under(conds) => {
      let given = cfg_any(conds);
      attrs.push(quote!(#[cfg_attr(not(#given), must_use)]));
    }
  }
}

/// A method, before the field's attributes and docs are put on it.
pub(super) struct Built<'a> {
  pub(super) common: &'a CommonOptions,
  pub(super) name: Ident,
  pub(super) summary: String,
  pub(super) constness: bool,
  pub(super) generics: TokenStream,
  pub(super) receiver: Receiver,
  pub(super) params: TokenStream,
  pub(super) ret: TokenStream,
  pub(super) predicates: Vec<TokenStream>,
  pub(super) attrs: Vec<TokenStream>,
  pub(super) body: TokenStream,
}

/// Takes the method's name, puts the field's docs, `cfg`s and `deprecated` on it, and adds it.
pub(super) fn finish(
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
    generics,
    receiver,
    params,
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
  cx.extend_bounds(&mut predicates, common.bounds());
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
    generics,
    receiver,
    params,
    ret,
    predicates,
    body,
  };
  out.push(method.into_token_stream());
  Ok(())
}
