//! The `map` and `members` tables: the rows of a field with either word.
//!
//! Every body calls the shape trait by path, `<F as Mapping>::insert(&mut self.x, …)`. A lookup
//! takes the borrowed form of the key or member as a parameter of its own, `__VitrinaI: ?Sized`,
//! and carries `F: MapLookup<__VitrinaI>` or `F: SetLookup<__VitrinaI>` on every field, so that a
//! form the key does not borrow as refuses the call and never the struct.
//!
//! Any other row carries a clause on the field type where the field's type names a parameter of
//! the item, a lifetime included, since the impls are bounded; and where the row's signature names
//! a type the model states. On a concrete field with nothing stated, the impl answers for the type.
//!
//! - **The clause binds each type the model states that the row's signature names,**
//!   `F: Mapping<Key = K, Value = V>`, on any field. A bare clause answers for `Key` and `Value`
//!   itself, so a stated `K` would not meet `<F as Mapping>::Key` (E0308). Without a clause, the
//!   impl's `Key` would have to match a stated type that names a parameter, which it never does,
//!   and a by-value argument could coerce to it instead of agreeing.
//! - **A type the model does not state** is written `Key<F>`, `Value<F>` or `Member<F>`, and is
//!   left out of the clause. So is a stated type that is the field's own projection,
//!   `vitrina::Value<F>`, `F::Value` or `<F as vitrina::Mapping>::Value`: an equality of the
//!   projection with itself overflows (E0275), and the shorthand cycles (E0391). Inside any other
//!   stated type, the clause writes that shorthand in full.
//! - **A row bounds `Sized` each key, value or member it takes or returns by value,** and
//!   `extend` the key of its pairs: on a field whose type names a type parameter, `Member<F>` may
//!   be a `?Sized` parameter of the item, through `S: Set<Member = T>`. A borrowed one needs none.

use proc_macro2::{Ident, Span, TokenStream};
use quote::{ToTokens, quote};
use syn::{
  GenericArgument, Generics, Path, PathArguments, ReturnType, Type, TypeParamBound, parse_quote,
};

use super::{
  FieldCx, borrow_target,
  method::Receiver,
  names::{Registry, method_ident, unraw},
  predicate_subject, push_unique_tokens,
  setters::{Built, finish, push_must_use},
  sized_bounds_of,
};
use crate::{
  EntrySite, ModelError, Rule,
  model::{
    CommonOptions, FieldShape, GeneratedParam, MapRow, MapShape, SetRow, SetShape, is_bare_param,
  },
};

/// A shape trait, by what its associated types are called.
#[derive(Clone, Copy)]
pub(super) enum ShapeTrait {
  Mapping,
  Set,
  Sequence,
}

impl ShapeTrait {
  /// The trait's name, which also names the associated types.
  fn name(self) -> &'static str {
    match self {
      Self::Mapping => "Mapping",
      Self::Set => "Set",
      Self::Sequence => "Sequence",
    }
  }

  /// The traits a qualified path to an associated type may name: the trait, and its lookup.
  fn names(self) -> &'static [&'static str] {
    match self {
      Self::Mapping => &["Mapping", "MapLookup"],
      Self::Set => &["Set", "SetLookup"],
      Self::Sequence => &["Sequence"],
    }
  }

  /// The trait's associated types.
  fn items(self) -> &'static [&'static str] {
    match self {
      Self::Mapping => &["Key", "Value"],
      Self::Set => &["Member"],
      Self::Sequence => &["Item"],
    }
  }
}

/// One associated type of a field's shape, as the rows write it: the type the model states, or the
/// runtime's alias for the field's own, `vitrina::Key<F>`.
pub(super) struct Slot {
  /// The type a signature names.
  pub(super) ty: TokenStream,
  /// The type a signature names behind `&`.
  pub(super) by_ref: TokenStream,
  /// `Key = K`, for a clause on the field type, where the model states a type other than the
  /// field's own projection.
  binding: Option<TokenStream>,
  /// The `Sized` bounds of a row that takes or returns the type by value.
  pub(super) sized: Vec<TokenStream>,
}

impl Slot {
  /// The slot `item` of the field's `shape`, with the type the model states, if any.
  pub(super) fn new(
    cx: &FieldCx<'_>,
    stated: Option<&Type>,
    shape: ShapeTrait,
    item: &'static str,
  ) -> Self {
    let c = cx.item.crate_path;
    let field = cx.ty();
    let generics = cx.item.generics;
    // Only a type parameter can be `?Sized`: a projection through a field that names none
    // normalises to a type its impl proves `Sized`.
    let through_param = cx.field.mentions_param(generics);
    let alias = Ident::new(item, Span::call_site());
    let Some(stated) = stated else {
      let ty = quote!(#c::#alias<#field>);
      let sized = if through_param {
        vec![quote!(#ty: ::core::marker::Sized)]
      } else {
        Vec::new()
      };
      return Self {
        by_ref: ty.clone(),
        ty,
        binding: None,
        sized,
      };
    };
    let param = bare_param(field, generics);
    let mut sized = sized_bounds_of(stated, generics);
    let binding = if is_own_projection(stated, field, param, c, shape, item) {
      if through_param {
        push_unique_tokens(&mut sized, quote!(#stated: ::core::marker::Sized));
      }
      None
    } else {
      let mut bound = stated.clone();
      if let Some(param) = param {
        let name = Ident::new(shape.name(), Span::call_site());
        qualify_own(&mut bound, param, &quote!(#c::#name), shape.items());
      }
      Some(quote!(#alias = #bound))
    };
    Self {
      ty: stated.to_token_stream(),
      by_ref: borrow_target(c, stated),
      binding,
      sized,
    }
  }
}

/// The `Sized` bounds of a row that takes or returns each of `slots` by value.
fn sized_of(slots: &[&Slot]) -> Vec<TokenStream> {
  let mut out = Vec::new();
  for slot in slots {
    for bound in &slot.sized {
      push_unique_tokens(&mut out, bound.clone());
    }
  }
  out
}

/// `ty` through invisible groups and parentheses.
fn peel(ty: &Type) -> &Type {
  match ty {
    Type::Group(group) => peel(&group.elem),
    Type::Paren(paren) => peel(&paren.elem),
    _ => ty,
  }
}

/// The parameter a field's type is, where it is one: the `F` of a shorthand `F::Key`.
fn bare_param<'a>(ty: &'a Type, generics: &Generics) -> Option<&'a Ident> {
  if !is_bare_param(ty, generics) {
    return None;
  }
  match peel(ty) {
    Type::Path(path) => path.path.segments.first().map(|segment| &segment.ident),
    _ => None,
  }
}

/// Whether `stated` is the field's own `item`: the runtime's alias, through the crate's path or
/// imported, `vitrina::Value<F>` or `Value<F>`; the shorthand `F::Value` on a field whose type is
/// the parameter `F`; or `<F as vitrina::Mapping>::Value`, with `Mapping`, `MapLookup` or the set's
/// traits by name.
fn is_own_projection(
  stated: &Type,
  field: &Type,
  param: Option<&Ident>,
  crate_path: &Path,
  shape: ShapeTrait,
  item: &str,
) -> bool {
  let Type::Path(path) = peel(stated) else {
    return false;
  };
  let segments = &path.path.segments;
  let Some(last) = segments.last() else {
    return false;
  };
  if last.ident != item {
    return false;
  }
  if let Some(qself) = &path.qself {
    return last.arguments.is_none()
      && qself.position >= 1
      && qself.position + 1 == segments.len()
      && shape
        .names()
        .iter()
        .any(|name| segments[qself.position - 1].ident == name)
      && peel(&qself.ty) == peel(field);
  }
  let shorthand = param.is_some_and(|param| {
    path.path.leading_colon.is_none()
      && segments.len() == 2
      && segments[0].arguments.is_none()
      && unraw(&segments[0].ident) == unraw(param)
      && last.arguments.is_none()
  });
  let through_crate = segments.len() == crate_path.segments.len() + 1
    && segments
      .iter()
      .zip(&crate_path.segments)
      .all(|(segment, root)| segment.ident == root.ident && segment.arguments.is_none());
  let imported = segments.len() == 1 && path.path.leading_colon.is_none();
  let alias = (through_crate || imported)
    && matches!(
      &last.arguments,
      PathArguments::AngleBracketed(arguments)
        if arguments.args.len() == 1
          && matches!(
            arguments.args.first(),
            Some(GenericArgument::Type(argument)) if peel(argument) == peel(field)
          )
    );
  shorthand || alias
}

/// Writes each shorthand of the field's own parameter inside `ty` in full, `F::Key` as
/// `<F as vitrina::Mapping>::Key`: a clause on `F` that holds the shorthand asks for `F`'s bounds
/// while rustc computes them (E0391).
fn qualify_own(ty: &mut Type, param: &Ident, shape: &TokenStream, items: &[&str]) {
  match ty {
    Type::Path(path) => {
      let segments = &path.path.segments;
      let shorthand = path.qself.is_none()
        && path.path.leading_colon.is_none()
        && segments.len() == 2
        && segments[0].arguments.is_none()
        && unraw(&segments[0].ident) == unraw(param)
        && segments[1].arguments.is_none()
        && items.iter().any(|item| segments[1].ident == item);
      if shorthand {
        let item = segments[1].ident.clone();
        *ty = parse_quote!(<#param as #shape>::#item);
        return;
      }
      if let Some(qself) = &mut path.qself {
        qualify_own(&mut qself.ty, param, shape, items);
      }
      qualify_path(&mut path.path, param, shape, items);
    }
    Type::Array(array) => qualify_own(&mut array.elem, param, shape, items),
    Type::Group(group) => qualify_own(&mut group.elem, param, shape, items),
    Type::Paren(paren) => qualify_own(&mut paren.elem, param, shape, items),
    Type::Ptr(ptr) => qualify_own(&mut ptr.elem, param, shape, items),
    Type::Reference(reference) => qualify_own(&mut reference.elem, param, shape, items),
    Type::Slice(slice) => qualify_own(&mut slice.elem, param, shape, items),
    Type::Tuple(tuple) => {
      for elem in &mut tuple.elems {
        qualify_own(elem, param, shape, items);
      }
    }
    Type::FnPtr(fn_ptr) => {
      for input in &mut fn_ptr.inputs {
        qualify_own(&mut input.ty, param, shape, items);
      }
      if let ReturnType::Type(_, output) = &mut fn_ptr.output {
        qualify_own(output, param, shape, items);
      }
    }
    Type::ImplTrait(impl_trait) => {
      for bound in &mut impl_trait.bounds {
        if let TypeParamBound::Trait(bound) = bound {
          qualify_path(&mut bound.path, param, shape, items);
        }
      }
    }
    Type::TraitObject(object) => {
      for bound in &mut object.bounds {
        if let TypeParamBound::Trait(bound) = bound {
          qualify_path(&mut bound.path, param, shape, items);
        }
      }
    }
    _ => {}
  }
}

/// [`qualify_own`] over the type arguments of each segment of `path`.
fn qualify_path(path: &mut Path, param: &Ident, shape: &TokenStream, items: &[&str]) {
  for segment in &mut path.segments {
    match &mut segment.arguments {
      PathArguments::AngleBracketed(arguments) => {
        for argument in &mut arguments.args {
          match argument {
            GenericArgument::Type(ty) => qualify_own(ty, param, shape, items),
            GenericArgument::AssocType(assoc) => qualify_own(&mut assoc.ty, param, shape, items),
            _ => {}
          }
        }
      }
      PathArguments::Parenthesized(arguments) => {
        for input in &mut arguments.inputs {
          qualify_own(&mut input.ty, param, shape, items);
        }
        if let ReturnType::Type(_, output) = &mut arguments.output {
          qualify_own(output, param, shape, items);
        }
      }
      PathArguments::None => {}
    }
  }
}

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

  let key_slot = Slot::new(cx, shape.key(), ShapeTrait::Mapping, "Key");
  let value_slot = Slot::new(cx, shape.value(), ShapeTrait::Mapping, "Value");
  let (key, key_ref) = (&key_slot.ty, &key_slot.by_ref);
  let (value, value_ref) = (&value_slot.ty, &value_slot.by_ref);

  // The clause of a row that names the key and the value: `Mapping`, with each stated type bound.
  // It is there on a field that names a parameter, and wherever it binds a type.
  let bindings: Vec<&TokenStream> = [&key_slot.binding, &value_slot.binding]
    .into_iter()
    .flatten()
    .collect();
  let mapping = (generic || !bindings.is_empty()).then(|| {
    if bindings.is_empty() {
      quote!(#subject: #c::Mapping)
    } else {
      quote!(#subject: #c::Mapping<#(#bindings),*>)
    }
  });
  // The trait the lookups call, and the clause of a lookup that names the value.
  let map_lookup = quote!(#c::MapLookup<#item>);
  let value_lookup = match &value_slot.binding {
    Some(binding) => quote!(#c::MapLookup<#item, #binding>),
    None => map_lookup.clone(),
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
        predicates.extend(mapping.clone());
        predicates.extend(sized_of(&[&key_slot, &value_slot]));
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
        predicates.extend(mapping.clone());
        predicates.extend(sized_of(&[&key_slot, &value_slot]));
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
        // A pair's first element is `Sized` as every element of a tuple but the last.
        predicates.extend(mapping.clone());
        predicates.extend(sized_of(&[&key_slot]));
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
        predicates.extend(sized_of(&[&value_slot]));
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
        predicates.extend(mapping.clone());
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

  let member_slot = Slot::new(cx, shape.member(), ShapeTrait::Set, "Member");
  let (member, member_ref) = (&member_slot.ty, &member_slot.by_ref);

  // The clause of a row that names the member: `Set`, with the stated type bound. It is there on
  // a field that names a parameter, and wherever it binds a type.
  let set = (generic || member_slot.binding.is_some()).then(|| match &member_slot.binding {
    Some(binding) => quote!(#subject: #c::Set<#binding>),
    None => quote!(#subject: #c::Set),
  });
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
        predicates.extend(set.clone());
        predicates.extend(sized_of(&[&member_slot]));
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
        predicates.extend(set.clone());
        predicates.extend(sized_of(&[&member_slot]));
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
        predicates.extend(set.clone());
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
        predicates.extend(set.clone());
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
