//! The mutator families (`set`, `with`, `clear`, `update`, `maybe_set`, `maybe_with`, `without`,
//! `take`, `toggle`, `set_if`, `with_if`) and the `vec` table.
//!
//! Every mutator's return type follows its receiver (§21):
//!
//! - `&mut self` mutators that yield no value return `&mut Self`;
//! - `mut self` builders return `Self` and carry `#[must_use]`;
//! - methods that yield a value (`take`, `remove`, `pop`) return that value;
//! - fallible `set` and `with` return `Result<&mut Self, E>` and `Result<Self, E>`.
//!
//! No method carries a where-clause on the field type for `Optional` or `Sequence`: a signature
//! that names `Inner<F>` or `Item<F>` carries the check itself, and a method whose signature names
//! neither asserts in its body through `__private::__assert_optional` or calls `Sequence` by path.

use proc_macro2::{Ident, TokenStream};
use quote::{ToTokens, quote};

use super::{
  FieldCx,
  getters::{assert_optional, deprecated},
  method::{Method, Receiver, method_docs},
  names::{
    Registry, clear_name, maybe_set_name, maybe_with_name, method_ident, set_if_name, set_name,
    take_name, toggle_name, unraw, update_name, with_if_name, with_name, without_name,
  },
};
use crate::{
  ModelError, Rule,
  model::{CommonOptions, Conversion, FieldShape, VecKey},
};

/// Emits the methods of the mutator families and the `vec` table of a merged field.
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
  let receiver = if consuming {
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

  let store = |avoid: Option<&syn::ExprPath>, value: TokenStream| {
    let rhs = if wrap_some {
      quote!(::core::option::Option::Some(#value))
    } else {
      value
    };
    cx.assign_stmt(consuming, avoid, rhs)
  };

  let mut generics = TokenStream::new();
  let mut predicates = Vec::new();
  let (params, ret, body) = match conversion {
    Conversion::None => {
      let assign = store(None, quote!(value));
      (
        quote!(value: #target_ty),
        quote!(-> #ok_ty),
        quote! {
          #assertion
          #assign
          self
        },
      )
    }
    Conversion::Into => {
      let assign = store(
        None,
        quote!(::core::convert::Into::<#target_ty>::into(value)),
      );
      (
        quote!(value: impl ::core::convert::Into<#target_ty>),
        quote!(-> #ok_ty),
        quote! {
          #assertion
          #assign
          self
        },
      )
    }
    Conversion::TryInto(try_into) => {
      generics = quote!(<__V: ::core::convert::TryInto<#target_ty>>);
      let err_ty = match try_into.error() {
        Some(err_ty) => {
          predicates.push(quote!(
            #err_ty: ::core::convert::From<<__V as ::core::convert::TryInto<#target_ty>>::Error>
          ));
          quote!(#err_ty)
        }
        None => quote!(<__V as ::core::convert::TryInto<#target_ty>>::Error),
      };
      let assign = store(None, quote!(value));
      (
        quote!(value: __V),
        quote!(-> ::core::result::Result<#ok_ty, #err_ty>),
        quote! {
          #assertion
          let value = <__V as ::core::convert::TryInto<#target_ty>>::try_into(value)?;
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
      if fn_conv.fallible() {
        let err_ty = fn_conv
          .error()
          .ok_or_else(|| ModelError::new(cx.site(), Rule::TryWithoutError))?;
        let assign = store(None, quote!(value));
        let converted = if constness {
          quote! {
            let value = match #func(value) {
              #[allow(unused_mut)]
              ::core::result::Result::Ok(mut value) => value,
              #[allow(unused_mut)]
              ::core::result::Result::Err(mut err) => return ::core::result::Result::Err(err),
            };
          }
        } else {
          quote!(let value = #func(value)?;)
        };
        (
          quote!(value: #param_ty),
          quote!(-> ::core::result::Result<#ok_ty, #err_ty>),
          quote! {
            #assertion
            #converted
            #assign
            ::core::result::Result::Ok(self)
          },
        )
      } else {
        let assign = store(Some(func), quote!(#func(value)));
        (
          quote!(value: #param_ty),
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
    FieldShape::Option(_) => {
      let assertion = assert_optional(c, ty);
      let assign = cx.assign_stmt(consuming, None, quote!(::core::option::Option::None));
      quote! {
        #assertion
        #assign
        self
      }
    }
    FieldShape::Vec(_) => {
      let truncate = cx.mutate_stmt(
        consuming,
        |place| quote!(<#ty as #c::Sequence>::truncate(#place, 0);),
      );
      quote! {
        #truncate
        self
      }
    }
    FieldShape::Plain => {
      if cx.field.mentions_param(cx.item.generics) {
        predicates.push(quote!(#ty: ::core::default::Default));
      }
      let assign = cx.assign_stmt(consuming, None, quote!(::core::default::Default::default()));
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
  let label = cx.stem.as_deref().unwrap_or("this field");
  let name = entry_name(cx, common, update_name)?;
  let call = cx.mutate_stmt(false, |place| quote!(f(#place);));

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
      params: quote!(f: impl ::core::ops::FnOnce(&mut #ty)),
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
  let assign = cx.assign_stmt(consuming, None, quote!(value));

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
      params: quote!(value: ::core::option::Option<#inner_ty>),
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
fn take(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  common: &CommonOptions,
) -> Result<(), ModelError> {
  let ty = cx.ty();
  let mut predicates = Vec::new();
  if cx.field.mentions_param(cx.item.generics) {
    predicates.push(quote!(#ty: ::core::default::Default));
  }
  let label = cx.stem.as_deref().unwrap_or("this field");
  let name = entry_name(cx, common, take_name)?;

  finish(
    cx,
    names,
    out,
    Built {
      common,
      name,
      summary: format!("Takes `{label}` out, leaving its default value."),
      constness: false,
      generics: TokenStream::new(),
      receiver: Receiver::Mut,
      params: TokenStream::new(),
      ret: quote!(-> #ty),
      predicates,
      attrs: Vec::new(),
      body: cx.ref_body(true, None, |place| quote!(::core::mem::take(#place))),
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
      // Pin `bool` so integer fields fail to compile instead of flipping bits (F8).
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
  let assign = cx.assign_stmt(consuming, None, quote!(true));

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
      params: quote!(cond: bool),
      ret: if consuming {
        quote!(-> Self)
      } else {
        quote!(-> &mut Self)
      },
      predicates: Vec::new(),
      attrs: extra_attrs,
      body: quote! {
        if cond {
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
  let (singular, elem_ty) = match cx.field.shape() {
    FieldShape::Vec(shape) => (
      shape.singular().map(unraw),
      shape
        .element()
        .map(ToTokens::to_token_stream)
        .unwrap_or_else(|| quote!(#c::Item<#ty>)),
    ),
    _ => return Ok(()),
  };

  let label = cx.stem.as_deref().unwrap_or("this field");
  let table = cx.field.families().vec();
  for key in VecKey::ALL {
    let row = table.row(key);
    if row.enabled() != Some(true) {
      continue;
    }
    let common = row.common();
    let name = match common.rename() {
      Some(rename) => rename.clone(),
      None => {
        let default = key
          .method_name(cx.stem()?, singular.as_deref())
          .ok_or_else(|| ModelError::new(cx.site(), Rule::AppendWithoutItem))?;
        method_ident(&default, cx.span())
      }
    };

    let mut generics = TokenStream::new();
    let mut predicates = Vec::new();
    let mut extra_attrs = Vec::new();
    let (receiver, params, ret, body, summary) = match key {
      VecKey::Len => (
        Receiver::Ref,
        TokenStream::new(),
        quote!(-> usize),
        cx.ref_body(
          false,
          None,
          |place| quote!(<[#elem_ty]>::len(<#ty as #c::Sequence>::as_slice(#place))),
        ),
        format!("Returns the number of items in `{label}`."),
      ),
      VecKey::IsEmpty => (
        Receiver::Ref,
        TokenStream::new(),
        quote!(-> bool),
        cx.ref_body(
          false,
          None,
          |place| quote!(<[#elem_ty]>::is_empty(<#ty as #c::Sequence>::as_slice(#place))),
        ),
        format!("Returns whether `{label}` is empty."),
      ),
      VecKey::At => (
        Receiver::Ref,
        quote!(index: usize),
        quote!(-> ::core::option::Option<&#elem_ty>),
        cx.ref_body(
          false,
          None,
          |place| quote!(<[#elem_ty]>::get(<#ty as #c::Sequence>::as_slice(#place), index)),
        ),
        format!("Returns the item of `{label}` at `index`, if any."),
      ),
      VecKey::AtMut => (
        Receiver::Mut,
        quote!(index: usize),
        quote!(-> ::core::option::Option<&mut #elem_ty>),
        cx.ref_body(
          true,
          None,
          |place| quote!(<[#elem_ty]>::get_mut(<#ty as #c::Sequence>::as_mut_slice(#place), index)),
        ),
        format!("Returns the item of `{label}` at `index`, mutably, if any."),
      ),
      VecKey::Contains => {
        // Element `PartialEq` bound lives on a method type parameter so a concrete struct with a
        // non-`PartialEq` element still compiles unless `contains` is called (R1).
        generics = quote!(<__I>);
        predicates.push(quote!(#ty: #c::Sequence<Item = __I>));
        predicates.push(quote!(__I: ::core::cmp::PartialEq));
        (
          Receiver::Ref,
          quote!(value: &__I),
          quote!(-> bool),
          cx.ref_body(
            false,
            None,
            |place| quote!(<[__I]>::contains(<#ty as #c::Sequence>::as_slice(#place), value)),
          ),
          format!("Returns whether `{label}` contains `value`."),
        )
      }
      VecKey::Iter => (
        Receiver::Ref,
        TokenStream::new(),
        quote!(-> ::core::slice::Iter<'_, #elem_ty>),
        cx.ref_body(
          false,
          None,
          |place| quote!(<[#elem_ty]>::iter(<#ty as #c::Sequence>::as_slice(#place))),
        ),
        format!("Returns an iterator over the items of `{label}`."),
      ),
      VecKey::IterMut => (
        Receiver::Mut,
        TokenStream::new(),
        quote!(-> ::core::slice::IterMut<'_, #elem_ty>),
        cx.ref_body(
          true,
          None,
          |place| quote!(<[#elem_ty]>::iter_mut(<#ty as #c::Sequence>::as_mut_slice(#place))),
        ),
        format!("Returns a mutable iterator over the items of `{label}`."),
      ),
      VecKey::Push => {
        let call = cx.mutate_stmt(
          false,
          |place| quote!(<#ty as #c::Sequence>::push(#place, value);),
        );
        (
          Receiver::Mut,
          quote!(value: #elem_ty),
          quote!(-> &mut Self),
          quote! {
            #call
            self
          },
          format!("Appends `value` to `{label}`."),
        )
      }
      VecKey::With => {
        push_must_use(common, &mut extra_attrs);
        let call = cx.mutate_stmt(
          true,
          |place| quote!(<#ty as #c::Sequence>::push(#place, value);),
        );
        (
          Receiver::MutValue,
          quote!(value: #elem_ty),
          quote!(-> Self),
          quote! {
            #call
            self
          },
          format!("Appends `value` to `{label}` and returns `self`."),
        )
      }
      VecKey::Extend => {
        let call = cx.mutate_stmt(
          false,
          |place| quote!(<#ty as #c::Sequence>::extend_from(#place, iter);),
        );
        (
          Receiver::Mut,
          quote!(iter: impl ::core::iter::IntoIterator<Item = #elem_ty>),
          quote!(-> &mut Self),
          quote! {
            #call
            self
          },
          format!("Appends every item of `iter` to `{label}`."),
        )
      }
      VecKey::Insert => {
        let call = cx.mutate_stmt(
          false,
          |place| quote!(<#ty as #c::Sequence>::insert(#place, index, value);),
        );
        (
          Receiver::Mut,
          quote!(index: usize, value: #elem_ty),
          quote!(-> &mut Self),
          quote! {
            #call
            self
          },
          format!("Inserts `value` into `{label}` at `index`."),
        )
      }
      VecKey::Remove => (
        Receiver::Mut,
        quote!(index: usize),
        quote!(-> #elem_ty),
        cx.ref_body(
          true,
          None,
          |place| quote!(<#ty as #c::Sequence>::remove(#place, index)),
        ),
        format!("Removes and returns the item of `{label}` at `index`."),
      ),
      VecKey::Pop => (
        Receiver::Mut,
        TokenStream::new(),
        quote!(-> ::core::option::Option<#elem_ty>),
        cx.ref_body(
          true,
          None,
          |place| quote!(<#ty as #c::Sequence>::pop(#place)),
        ),
        format!("Removes and returns the last item of `{label}`, if any."),
      ),
      VecKey::Retain => {
        let call = cx.mutate_stmt(
          false,
          |place| quote!(<#ty as #c::Sequence>::retain(#place, f);),
        );
        (
          Receiver::Mut,
          quote!(f: impl ::core::ops::FnMut(&#elem_ty) -> bool),
          quote!(-> &mut Self),
          quote! {
            #call
            self
          },
          format!("Keeps only the items of `{label}` for which `f` returns `true`."),
        )
      }
      VecKey::Truncate => {
        let call = cx.mutate_stmt(
          false,
          |place| quote!(<#ty as #c::Sequence>::truncate(#place, len);),
        );
        (
          Receiver::Mut,
          quote!(len: usize),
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
  let c = cx.item.crate_path;
  let ty = cx.ty();
  match cx.field.shape() {
    FieldShape::Option(shape) => match shape.inner() {
      Some(inner) => (quote!(#inner), true),
      None => (quote!(#c::Inner<#ty>), false),
    },
    _ => (quote!(#c::Inner<#ty>), false),
  }
}

/// Resolves an entry's method name from `name`, `rename`, or its family default.
fn entry_name(
  cx: &FieldCx<'_>,
  common: &CommonOptions,
  default: fn(&str) -> String,
) -> Result<Ident, ModelError> {
  match (common.name(), common.rename()) {
    (Some(name), _) | (None, Some(name)) => Ok(name.clone()),
    (None, None) => Ok(method_ident(&default(cx.stem()?), cx.span())),
  }
}

/// Adds `#[must_use]` unless the entry already carries one.
fn push_must_use(common: &CommonOptions, attrs: &mut Vec<TokenStream>) {
  if !common
    .attrs()
    .iter()
    .any(|attr| attr.path().is_ident("must_use"))
  {
    attrs.push(quote!(#[must_use]));
  }
}

/// A method, before the field's attributes and docs are put on it.
struct Built<'a> {
  common: &'a CommonOptions,
  name: Ident,
  summary: String,
  constness: bool,
  generics: TokenStream,
  receiver: Receiver,
  params: TokenStream,
  ret: TokenStream,
  predicates: Vec<TokenStream>,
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
    generics,
    receiver,
    params,
    ret,
    mut predicates,
    attrs: extra_attrs,
    body,
  } = built;
  names.take(&name, cx.site(), cx.cfgs())?;

  predicates.extend(common.bounds().iter().map(ToTokens::to_token_stream));
  let mut attrs = deprecated(cx);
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
