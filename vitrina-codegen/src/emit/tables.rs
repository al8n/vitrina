//! The `map` and `members` tables: the rows of a field with either word.
//!
//! Every body calls the shape trait by path, `<F as Mapping>::insert(&mut self.x, …)`. A lookup
//! takes the borrowed form of the key or member as a parameter of its own, `__VitrinaI: ?Sized`,
//! and carries `F: MapLookup<__VitrinaI>` or `F: SetLookup<__VitrinaI>` on every field, so that a
//! form the key does not borrow as refuses the call and never the struct.
//!
//! Any other clause on the field type is for a field whose type names a parameter of the item, a
//! lifetime included: the impls are bounded, and on a concrete field the impl answers for the type.
//! That clause binds each type the row's signature states, `F: Mapping<Key = K, Value = V>`: a bare
//! clause answers for `Key` and `Value` itself, and a stated `K` would not meet
//! `<F as Mapping>::Key`. A type the model does not state is written `Key<F>`, `Value<F>` or
//! `Member<F>`, and is left out of the clause.

use proc_macro2::{Ident, Span, TokenStream};
use quote::{ToTokens, quote};

use super::{
  FieldCx, borrow_target,
  method::Receiver,
  names::{Registry, method_ident, unraw},
  predicate_subject,
  setters::{Built, finish, push_must_use},
};
use crate::{
  EntrySite, ModelError, Rule,
  model::{CommonOptions, FieldShape, GeneratedParam, MapRow, MapShape, SetRow, SetShape},
};

/// Emits every enabled row of a merged field's `map` or `members` table.
pub(super) fn emit(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
) -> Result<(), ModelError> {
  match cx.field.shape() {
    FieldShape::Map(shape) => map_rows(cx, names, out, shape),
    FieldShape::Members(shape) => members_rows(cx, names, out, shape),
    FieldShape::Plain | FieldShape::Option(_) | FieldShape::Vec(_) => Ok(()),
  }
}

/// Emits every enabled row of a field's `map` table.
fn map_rows(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  shape: &MapShape,
) -> Result<(), ModelError> {
  let c = cx.item.crate_path;
  let ty = cx.ty();
  let subject = predicate_subject(ty);
  let generic = cx.field.mentions_generic(cx.item.generics);
  let item = Ident::new(GeneratedParam::Item.name(), Span::call_site());
  let singular = shape.singular().map(unraw);

  let key = shape
    .key()
    .map_or_else(|| quote!(#c::Key<#ty>), ToTokens::to_token_stream);
  let value = shape
    .value()
    .map_or_else(|| quote!(#c::Value<#ty>), ToTokens::to_token_stream);
  let key_ref = shape
    .key()
    .map_or_else(|| quote!(#c::Key<#ty>), |key| borrow_target(c, key));
  let value_ref = shape
    .value()
    .map_or_else(|| quote!(#c::Value<#ty>), |value| borrow_target(c, value));

  // The clause of a row that states the key and the value: `Mapping`, with each stated type bound.
  let mut bindings = Vec::new();
  if let Some(key) = shape.key() {
    bindings.push(quote!(Key = #key));
  }
  if let Some(value) = shape.value() {
    bindings.push(quote!(Value = #value));
  }
  let mapping = if bindings.is_empty() {
    quote!(#c::Mapping)
  } else {
    quote!(#c::Mapping<#(#bindings),*>)
  };
  // The trait the lookups call, and the clause of a lookup that states the value.
  let map_lookup = quote!(#c::MapLookup<#item>);
  let value_lookup = match shape.value() {
    Some(value) if generic => quote!(#c::MapLookup<#item, Value = #value>),
    _ => map_lookup.clone(),
  };

  let label = cx.stem.as_deref().unwrap_or("this field");
  let table = cx.field.families().map();
  for &row in MapRow::ALL {
    let spec = table.row(row);
    if spec.enabled() != Some(true) {
      continue;
    }
    let common = spec.common();
    let name = row_name(cx, common, "map", |stem| {
      row.method_name(stem, singular.as_deref())
    })?;

    let mut generics = TokenStream::new();
    let mut predicates = Vec::new();
    let mut extra_attrs = Vec::new();
    let (receiver, params, ret, body, summary) = match row {
      MapRow::Len => {
        if generic {
          predicates.push(quote!(#subject: #c::Mapping));
        }
        (
          Receiver::Ref,
          TokenStream::new(),
          quote!(-> ::core::primitive::usize),
          cx.ref_body(false, |place| quote!(<#ty as #c::Mapping>::len(#place))),
          format!("Returns the number of entries in `{label}`."),
        )
      }
      MapRow::IsEmpty => {
        if generic {
          predicates.push(quote!(#subject: #c::Mapping));
        }
        (
          Receiver::Ref,
          TokenStream::new(),
          quote!(-> ::core::primitive::bool),
          cx.ref_body(
            false,
            |place| quote!(<#ty as #c::Mapping>::is_empty(#place)),
          ),
          format!("Returns whether `{label}` has no entry."),
        )
      }
      MapRow::Get => {
        generics = quote!(<#item: ?::core::marker::Sized>);
        predicates.push(quote!(#subject: #value_lookup));
        (
          Receiver::Ref,
          quote!(__vitrina_key: &#item),
          quote!(-> ::core::option::Option<&#value_ref>),
          cx.ref_body(
            false,
            |place| quote!(<#ty as #map_lookup>::get(#place, __vitrina_key)),
          ),
          format!("Returns the value under `key` in `{label}`, if any."),
        )
      }
      MapRow::GetMut => {
        generics = quote!(<#item: ?::core::marker::Sized>);
        predicates.push(quote!(#subject: #value_lookup));
        (
          Receiver::Mut,
          quote!(__vitrina_key: &#item),
          quote!(-> ::core::option::Option<&mut #value_ref>),
          cx.ref_body(
            true,
            |place| quote!(<#ty as #map_lookup>::get_mut(#place, __vitrina_key)),
          ),
          format!("Returns the value under `key` in `{label}`, mutably, if any."),
        )
      }
      MapRow::ContainsKey => {
        generics = quote!(<#item: ?::core::marker::Sized>);
        predicates.push(quote!(#subject: #map_lookup));
        (
          Receiver::Ref,
          quote!(__vitrina_key: &#item),
          quote!(-> ::core::primitive::bool),
          cx.ref_body(
            false,
            |place| quote!(<#ty as #map_lookup>::contains_key(#place, __vitrina_key)),
          ),
          format!("Returns whether `{label}` has an entry under `key`."),
        )
      }
      MapRow::Insert => {
        if generic {
          predicates.push(quote!(#subject: #mapping));
        }
        (
          Receiver::Mut,
          quote!(__vitrina_key: #key, __vitrina_value: #value),
          quote!(-> ::core::option::Option<#value>),
          cx.ref_body(
            true,
            |place| quote!(<#ty as #c::Mapping>::insert(#place, __vitrina_key, __vitrina_value)),
          ),
          format!(
            "Inserts `value` under `key` in `{label}`, and returns the value it replaces, if \
             any."
          ),
        )
      }
      MapRow::With => {
        push_must_use(common, &mut extra_attrs);
        if generic {
          predicates.push(quote!(#subject: #mapping));
        }
        let call = cx.mutate_stmt(
          |place| quote!(<#ty as #c::Mapping>::insert(#place, __vitrina_key, __vitrina_value);),
        );
        (
          Receiver::MutValue,
          quote!(__vitrina_key: #key, __vitrina_value: #value),
          quote!(-> Self),
          quote! {
            #call
            self
          },
          format!(
            "Inserts `value` under `key` in `{label}` and returns `self`. A value it replaces is \
             dropped."
          ),
        )
      }
      MapRow::Extend => {
        if generic {
          predicates.push(quote!(#subject: #mapping));
        }
        let call = cx
          .mutate_stmt(|place| quote!(<#ty as #c::Mapping>::extend_from(#place, __vitrina_iter);));
        (
          Receiver::Mut,
          quote!(__vitrina_iter: impl ::core::iter::IntoIterator<Item = (#key, #value)>),
          quote!(-> &mut Self),
          quote! {
            #call
            self
          },
          format!("Inserts every entry of `iter` into `{label}`."),
        )
      }
      MapRow::Remove => {
        generics = quote!(<#item: ?::core::marker::Sized>);
        predicates.push(quote!(#subject: #value_lookup));
        (
          Receiver::Mut,
          quote!(__vitrina_key: &#item),
          quote!(-> ::core::option::Option<#value>),
          cx.ref_body(
            true,
            |place| quote!(<#ty as #map_lookup>::remove(#place, __vitrina_key)),
          ),
          format!("Removes the entry under `key` from `{label}`, and returns its value, if any."),
        )
      }
      MapRow::Retain => {
        if generic {
          predicates.push(quote!(#subject: #mapping));
        }
        let call =
          cx.mutate_stmt(|place| quote!(<#ty as #c::Mapping>::retain(#place, __vitrina_f);));
        (
          Receiver::Mut,
          quote!(
            __vitrina_f: impl ::core::ops::FnMut(&#key_ref, &mut #value_ref)
              -> ::core::primitive::bool
          ),
          quote!(-> &mut Self),
          quote! {
            #call
            self
          },
          format!("Keeps only the entries of `{label}` for which `f` returns `true`."),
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

/// Emits every enabled row of a field's `members` table.
fn members_rows(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  shape: &SetShape,
) -> Result<(), ModelError> {
  let c = cx.item.crate_path;
  let ty = cx.ty();
  let subject = predicate_subject(ty);
  let generic = cx.field.mentions_generic(cx.item.generics);
  let item = Ident::new(GeneratedParam::Item.name(), Span::call_site());
  let singular = shape.singular().map(unraw);

  let member = shape
    .member()
    .map_or_else(|| quote!(#c::Member<#ty>), ToTokens::to_token_stream);
  let member_ref = shape.member().map_or_else(
    || quote!(#c::Member<#ty>),
    |member| borrow_target(c, member),
  );

  // The clause of a row that states the member: `Set`, with the stated type bound.
  let set = match shape.member() {
    Some(member) => quote!(#c::Set<Member = #member>),
    None => quote!(#c::Set),
  };
  let set_lookup = quote!(#c::SetLookup<#item>);

  let label = cx.stem.as_deref().unwrap_or("this field");
  let table = cx.field.families().members();
  for &row in SetRow::ALL {
    let spec = table.row(row);
    if spec.enabled() != Some(true) {
      continue;
    }
    let common = spec.common();
    let name = row_name(cx, common, "members", |stem| {
      row.method_name(stem, singular.as_deref())
    })?;

    let mut generics = TokenStream::new();
    let mut predicates = Vec::new();
    let mut extra_attrs = Vec::new();
    let (receiver, params, ret, body, summary) = match row {
      SetRow::Len => {
        if generic {
          predicates.push(quote!(#subject: #c::Set));
        }
        (
          Receiver::Ref,
          TokenStream::new(),
          quote!(-> ::core::primitive::usize),
          cx.ref_body(false, |place| quote!(<#ty as #c::Set>::len(#place))),
          format!("Returns the number of members of `{label}`."),
        )
      }
      SetRow::IsEmpty => {
        if generic {
          predicates.push(quote!(#subject: #c::Set));
        }
        (
          Receiver::Ref,
          TokenStream::new(),
          quote!(-> ::core::primitive::bool),
          cx.ref_body(false, |place| quote!(<#ty as #c::Set>::is_empty(#place))),
          format!("Returns whether `{label}` has no member."),
        )
      }
      SetRow::Contains => {
        generics = quote!(<#item: ?::core::marker::Sized>);
        predicates.push(quote!(#subject: #set_lookup));
        (
          Receiver::Ref,
          quote!(__vitrina_member: &#item),
          quote!(-> ::core::primitive::bool),
          cx.ref_body(
            false,
            |place| quote!(<#ty as #set_lookup>::contains(#place, __vitrina_member)),
          ),
          format!("Returns whether `{label}` holds `member`."),
        )
      }
      SetRow::Insert => {
        if generic {
          predicates.push(quote!(#subject: #set));
        }
        (
          Receiver::Mut,
          quote!(__vitrina_member: #member),
          quote!(-> ::core::primitive::bool),
          cx.ref_body(
            true,
            |place| quote!(<#ty as #c::Set>::insert(#place, __vitrina_member)),
          ),
          format!("Adds `member` to `{label}`, and returns whether it was not there."),
        )
      }
      SetRow::With => {
        push_must_use(common, &mut extra_attrs);
        if generic {
          predicates.push(quote!(#subject: #set));
        }
        let call =
          cx.mutate_stmt(|place| quote!(<#ty as #c::Set>::insert(#place, __vitrina_member);));
        (
          Receiver::MutValue,
          quote!(__vitrina_member: #member),
          quote!(-> Self),
          quote! {
            #call
            self
          },
          format!("Adds `member` to `{label}` and returns `self`."),
        )
      }
      SetRow::Extend => {
        if generic {
          predicates.push(quote!(#subject: #set));
        }
        let call =
          cx.mutate_stmt(|place| quote!(<#ty as #c::Set>::extend_from(#place, __vitrina_iter);));
        (
          Receiver::Mut,
          quote!(__vitrina_iter: impl ::core::iter::IntoIterator<Item = #member>),
          quote!(-> &mut Self),
          quote! {
            #call
            self
          },
          format!("Adds every member of `iter` to `{label}`."),
        )
      }
      SetRow::Remove => {
        generics = quote!(<#item: ?::core::marker::Sized>);
        predicates.push(quote!(#subject: #set_lookup));
        (
          Receiver::Mut,
          quote!(__vitrina_member: &#item),
          quote!(-> ::core::primitive::bool),
          cx.ref_body(
            true,
            |place| quote!(<#ty as #set_lookup>::remove(#place, __vitrina_member)),
          ),
          format!("Removes `member` from `{label}`, and returns whether it was there."),
        )
      }
      SetRow::Retain => {
        if generic {
          predicates.push(quote!(#subject: #set));
        }
        let call = cx.mutate_stmt(|place| quote!(<#ty as #c::Set>::retain(#place, __vitrina_f);));
        (
          Receiver::Mut,
          quote!(__vitrina_f: impl ::core::ops::FnMut(&#member_ref) -> ::core::primitive::bool),
          quote!(-> &mut Self),
          quote! {
            #call
            self
          },
          format!("Keeps only the members of `{label}` for which `f` returns `true`."),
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

/// The name of a row's method: its `rename`, or the table's name for it from the field's stem,
/// which the append builder has only with a singular.
fn row_name(
  cx: &FieldCx<'_>,
  common: &CommonOptions,
  word: &'static str,
  default: impl FnOnce(&str) -> Option<String>,
) -> Result<Ident, ModelError> {
  if let Some(rename) = common.rename() {
    return Ok(rename.clone());
  }
  let default = default(cx.stem()?).ok_or_else(|| {
    ModelError::new(
      cx.site()
        .with_entry(EntrySite::new(word, 0).with_option("with")),
      Rule::AppendWithoutItem,
    )
  })?;
  Ok(method_ident(&default, cx.span()))
}
