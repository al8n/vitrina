//! The `map`, `set`, and optional-collection tables: the rows of a field with those words.
//!
//! Every body calls the shape trait by path, `<F as Mapping>::insert(&mut self.x, …)`. A lookup
//! takes the borrowed form of the key or member as a parameter of its own, `__VitrinaI: ?Sized`,
//! and carries `F: MapLookup<__VitrinaI>` or `F: SetLookup<__VitrinaI>` on every field, so that a
//! form the key does not borrow as refuses the call and never the struct.
//!
//! A non-lookup row carries the field's shape trait when the field's type names an item
//! parameter, read precisely (`FieldModel::names_item_param`); lookup rows always carry the lookup
//! trait. A stated type is equated to the associated type
//! through a context-dependent identity witness. This leaves name and projection resolution to
//! rustc, while requiring an exact match instead of a coercion. Signatures use the associated type
//! aliases whether the model states a type or not.
//!
//! The trait declares each key, value and member `Sized`. rustc reads that declaration unless a
//! bound of the item resolves the associated type to a type it cannot prove `Sized`: a parameter
//! declared `?Sized`, as `B: Set<Member = T>` does, or an associated type declared so, such as
//! `P::Target`. A row that holds one by value bounds it `Sized`, through a witness of its own, only
//! in an item that declares a parameter `?Sized`; the other case needs a bound the user writes. A
//! lookup and `retain` hold them behind references and bound none. In a stated type, a row bounds
//! `Sized` a type parameter declared `?Sized` where an element's well-formedness needs it, and the
//! referents of explicit references, except where the bound would let a bound lifetime escape.
//! Every other part that may be unsized takes the user's bound: the bounds vitrina writes are the
//! owner's narrow set, so that none can meet a user's bound on the same type in another spelling.

use proc_macro2::{Ident, Span, TokenStream, TokenTree};
use quote::{ToTokens, quote};
use syn::{GenericArgument, Generics, Path, PathArguments, ReturnType, Type, ext::IdentExt};

use super::{
  FieldCx,
  lifetimes::may_hide_lifetime,
  method::Receiver,
  names::{Registry, explicit_method_ident, method_ident, unraw},
  predicate_subject, push_unique_tokens,
  setters::{Built, finish, push_must_use},
};
use crate::{
  EntrySite, ModelError, Rule,
  model::{
    CommonOptions, FieldShape, GeneratedParam, MapRow, MapShape, OptionalCollection,
    OptionalMapRow, OptionalSeqRow, OptionalSetRow, SetRow, SetShape,
  },
};

/// The associated types whose `Sized` bounds a row reads.
#[derive(Clone, Copy)]
enum SlotName {
  Key,
  Value,
  Member,
}

impl SlotName {
  fn item(self) -> &'static str {
    match self {
      Self::Key => "Key",
      Self::Value => "Value",
      Self::Member => "Member",
    }
  }
}

/// The associated types a row names, and whether its signature holds them by value, which asks
/// them `Sized`: a lookup and `retain` hold them behind references.
fn map_slots(row: MapRow) -> (&'static [SlotName], bool) {
  match row {
    MapRow::Get | MapRow::GetMut => (&[SlotName::Value], false),
    MapRow::Remove => (&[SlotName::Value], true),
    MapRow::Insert | MapRow::With | MapRow::Extend => (&[SlotName::Key, SlotName::Value], true),
    MapRow::Retain => (&[SlotName::Key, SlotName::Value], false),
    MapRow::Len | MapRow::IsEmpty | MapRow::ContainsKey => (&[], false),
  }
}

/// [`map_slots`] for a set.
fn set_slots(row: SetRow) -> (&'static [SlotName], bool) {
  match row {
    SetRow::Insert | SetRow::With | SetRow::Extend => (&[SlotName::Member], true),
    SetRow::Retain => (&[SlotName::Member], false),
    SetRow::Len | SetRow::IsEmpty | SetRow::Contains | SetRow::Remove => (&[], false),
  }
}

/// One associated type of a field's shape, with the predicates of each row that names it.
struct Slot {
  ty: TokenStream,
  /// The sizing witness, for a row that holds the slot by value.
  sizing: Option<TokenStream>,
  /// A stated type's equality witness and well-formedness, for each row that names the slot.
  predicates: Vec<TokenStream>,
}

impl Slot {
  fn new(cx: &FieldCx<'_>, stated: Option<&Type>, item: SlotName) -> Self {
    let c = cx.item.crate_path;
    let projection = cx.projection(item.item());
    let context = match item {
      SlotName::Key => quote!(#c::__private::KeyCtx<Self>),
      SlotName::Value => quote!(#c::__private::ValueCtx<Self>),
      SlotName::Member => quote!(Self),
    };
    // The trait declares the projection `Sized`, and the witness is written only where the item
    // declares a parameter `?Sized`, which a bound such as `B: Set<Member = T>` can make the
    // projection (the module's header). Elsewhere it would be redundant, and on Rust 1.87 a second
    // candidate beside a bound that differs from it only in a lifetime or in its spelling of a
    // higher-ranked type, which the solver cannot choose between (E0282). Distinct contexts keep
    // the sizing witness from unifying lifetimes in the equality witness.
    let sizing = crate::model::relaxes_sized(cx.item.generics)
      .then(|| quote!(#c::__private::Via<#projection, (#context,)>: ::core::marker::Sized));
    let mut predicates = Vec::new();
    if let Some(stated) = stated {
      predicates.push(quote!(#context: #c::__private::Witness<#stated, Out = #projection>));
      let scope = Scope {
        generics: cx.item.generics,
        bound: Vec::new(),
        in_signature: false,
      };
      well_formed(stated, &scope, &mut predicates);
    }
    Self {
      ty: projection,
      sizing,
      predicates,
    }
  }
}

/// Predicates for the associated types named by a row, with their sizing witnesses where the row
/// holds them by value.
fn slot_predicates(slots: &[&Slot], by_value: bool) -> Vec<TokenStream> {
  let mut out = Vec::new();
  for slot in slots {
    if by_value {
      if let Some(sizing) = &slot.sizing {
        push_unique_tokens(&mut out, sizing.clone());
      }
    }
    for bound in &slot.predicates {
      push_unique_tokens(&mut out, bound.clone());
    }
  }
  out
}

/// Where a well-formedness walk is: the item's generics, the lifetimes the `for<…>` binders around
/// it bind, and whether it is in a function's signature, where an elided lifetime is one the
/// signature binds.
#[derive(Clone)]
struct Scope<'a> {
  generics: &'a Generics,
  bound: Vec<Ident>,
  in_signature: bool,
}

impl Scope<'_> {
  /// The scope of a signature, `fn(…)` or `Fn(…)`, with the lifetimes of its binder.
  fn signature(&self, binder: Option<&syn::BoundLifetimes>) -> Self {
    let mut inner = self.clone();
    inner.in_signature = true;
    inner.bind(binder);
    inner
  }

  fn bind(&mut self, binder: Option<&syn::BoundLifetimes>) {
    if let Some(binder) = binder {
      for param in &binder.lifetimes {
        if let syn::GenericParam::Lifetime(param) = param {
          self.bound.push(param.lifetime.ident.unraw());
        }
      }
    }
  }
}

/// The bounds the well-formedness of `ty` needs, wherever it nests: an array's or a slice's
/// element, each element of a tuple but the last, and each parenthesized trait argument but the
/// last must be `Sized`, which [`sized_part`] bounds where the part that decides it is a type
/// parameter declared `?Sized`. rustc refuses an unsized one even where the type is only borrowed,
/// or inside a function pointer, and `[T; 2]: Sized` does not bound `T`. A referent must outlive its reference when both can be
/// named outside their binders. Bare function-pointer arguments and returns, other type arguments,
/// and associated type bindings do not themselves ask for `Sized`.
fn well_formed(ty: &Type, scope: &Scope<'_>, out: &mut Vec<TokenStream>) {
  match ty {
    Type::Group(group) => well_formed(&group.elem, scope, out),
    Type::Paren(paren) => well_formed(&paren.elem, scope, out),
    Type::Array(array) => element(&array.elem, scope, out),
    Type::Slice(slice) => element(&slice.elem, scope, out),
    Type::Reference(reference) => {
      if let Some(lifetime) = &reference.lifetime {
        if !is_bound(lifetime, &scope.bound, true) && !escapes_scope(&reference.elem, scope) {
          let subject = predicate_subject(&reference.elem);
          push_unique_tokens(out, quote!(#subject: #lifetime));
        }
      }
      well_formed(&reference.elem, scope, out);
    }
    Type::Ptr(ptr) => well_formed(&ptr.elem, scope, out),
    Type::Tuple(tuple) => {
      let last = tuple.elems.len().saturating_sub(1);
      for (index, elem) in tuple.elems.iter().enumerate() {
        if index < last {
          element(elem, scope, out);
        } else {
          well_formed(elem, scope, out);
        }
      }
    }
    Type::Path(path) => {
      if let Some(qself) = &path.qself {
        well_formed(&qself.ty, scope, out);
      }
      path_well_formed(&path.path, scope, out);
    }
    Type::FnPtr(fn_ptr) => {
      let inner = scope.signature(fn_ptr.lifetimes.as_ref());
      for input in &fn_ptr.inputs {
        well_formed(&input.ty, &inner, out);
      }
      if let ReturnType::Type(_, output) = &fn_ptr.output {
        well_formed(output, &inner, out);
      }
    }
    Type::ImplTrait(impl_trait) => bounds_well_formed(&impl_trait.bounds, scope, out),
    Type::TraitObject(object) => bounds_well_formed(&object.bounds, scope, out),
    _ => {}
  }
}

/// [`well_formed`] over a path's type arguments, associated types' bindings and `Fn(…)` sugar.
fn path_well_formed(path: &Path, scope: &Scope<'_>, out: &mut Vec<TokenStream>) {
  for segment in &path.segments {
    match &segment.arguments {
      PathArguments::AngleBracketed(arguments) => arguments_well_formed(arguments, scope, out),
      PathArguments::Parenthesized(arguments) => {
        let inner = scope.signature(None);
        let last = arguments.inputs.len().saturating_sub(1);
        for (index, input) in arguments.inputs.iter().enumerate() {
          if index < last {
            element(&input.ty, &inner, out);
          } else {
            well_formed(&input.ty, &inner, out);
          }
        }
        if let ReturnType::Type(_, output) = &arguments.output {
          well_formed(output, &inner, out);
        }
      }
      PathArguments::None => {}
    }
  }
}

/// [`well_formed`] over a list of type arguments, `<…>`.
fn arguments_well_formed(
  arguments: &syn::AngleBracketedGenericArguments,
  scope: &Scope<'_>,
  out: &mut Vec<TokenStream>,
) {
  for argument in &arguments.args {
    match argument {
      GenericArgument::Type(ty) => well_formed(ty, scope, out),
      GenericArgument::AssocType(assoc) => {
        if let Some(generics) = &assoc.generics {
          arguments_well_formed(generics, scope, out);
        }
        well_formed(&assoc.ty, scope, out);
      }
      GenericArgument::Constraint(constraint) => {
        if let Some(generics) = &constraint.generics {
          arguments_well_formed(generics, scope, out);
        }
        bounds_well_formed(&constraint.bounds, scope, out);
      }
      _ => {}
    }
  }
}

/// [`well_formed`] over the trait bounds of a trait object or an `impl Trait`, each with its own
/// `for<…>` binder.
fn bounds_well_formed<P>(
  bounds: &syn::punctuated::Punctuated<syn::TypeParamBound, P>,
  scope: &Scope<'_>,
  out: &mut Vec<TokenStream>,
) {
  for bound in bounds {
    if let syn::TypeParamBound::Trait(bound) = bound {
      let mut inner = scope.clone();
      inner.bind(bound.lifetimes.as_ref());
      path_well_formed(&bound.path, &inner, out);
    }
  }
}

/// `ty` in a place that needs it `Sized`, an array's element or a tuple's but the last, and well
/// formed: [`sized_part`] bounds the part of it that decides that, when it is a type parameter
/// declared `?Sized`, and the walk goes on to the elements nested in it.
fn element(ty: &Type, scope: &Scope<'_>, out: &mut Vec<TokenStream>) {
  sized_part(ty, scope, out);
  well_formed(ty, scope, out);
}

/// Bounds `Sized` the part of `ty` that decides whether it is `Sized`, when that part is a type
/// parameter of the item declared `?Sized`. A tuple is `Sized` when its last element is, so the
/// walk goes on to that element, recursively. A reference, a pointer, a function pointer and an
/// array always are; the walk bounds an array's element where it nests. Any other part that may be
/// unsized, an associated type, an alias, a wrapper over a `?Sized` parameter or a tuple whose last
/// element is one of these, takes the user's own bound at its own lifetimes: vitrina cannot read
/// whether it is `Sized` without its definition. A part that names a lifetime a binder around it
/// binds, or one that may hide such a lifetime in a path in a signature, is not bounded outside
/// that binder.
fn sized_part(ty: &Type, scope: &Scope<'_>, out: &mut Vec<TokenStream>) {
  match ty {
    Type::Group(group) => sized_part(&group.elem, scope, out),
    Type::Paren(paren) => sized_part(&paren.elem, scope, out),
    Type::Tuple(tuple) => {
      if let Some(last) = tuple.elems.last() {
        sized_part(last, scope, out);
      }
    }
    _ => {
      if crate::model::is_relaxed_param(ty, scope.generics) && !escapes_scope(ty, scope) {
        let subject = predicate_subject(ty);
        push_unique_tokens(out, quote!(#subject: ::core::marker::Sized));
      }
    }
  }
}

/// Whether a predicate on `ty` could name a lifetime bound in the scope it leaves.
fn escapes_scope(ty: &Type, scope: &Scope<'_>) -> bool {
  names_bound_lifetime(ty, &scope.bound, scope.in_signature)
    || (scope.in_signature && may_hide_lifetime(ty, scope.generics))
}

/// Whether `ty` names a lifetime that a binder around it binds: one of `bound`, or, where `elided`
/// says `ty` is in a function's signature, an elided one, `'_` or a `&` without a lifetime. A
/// signature nested in `ty` binds the lifetimes it elides itself.
fn names_bound_lifetime(ty: &Type, bound: &[Ident], elided: bool) -> bool {
  match ty {
    Type::Group(group) => names_bound_lifetime(&group.elem, bound, elided),
    Type::Paren(paren) => names_bound_lifetime(&paren.elem, bound, elided),
    Type::Array(array) => names_bound_lifetime(&array.elem, bound, elided),
    Type::Slice(slice) => names_bound_lifetime(&slice.elem, bound, elided),
    Type::Ptr(ptr) => names_bound_lifetime(&ptr.elem, bound, elided),
    Type::Reference(reference) => {
      reference
        .lifetime
        .as_ref()
        .map_or(elided, |lifetime| is_bound(lifetime, bound, elided))
        || names_bound_lifetime(&reference.elem, bound, elided)
    }
    Type::Tuple(tuple) => tuple
      .elems
      .iter()
      .any(|elem| names_bound_lifetime(elem, bound, elided)),
    Type::Path(path) => {
      path
        .qself
        .as_ref()
        .is_some_and(|qself| names_bound_lifetime(&qself.ty, bound, elided))
        || path_names_bound_lifetime(&path.path, bound, elided)
    }
    Type::FnPtr(fn_ptr) => {
      fn_ptr
        .inputs
        .iter()
        .any(|input| names_bound_lifetime(&input.ty, bound, false))
        || matches!(
          &fn_ptr.output,
          ReturnType::Type(_, output) if names_bound_lifetime(output, bound, false)
        )
    }
    Type::ImplTrait(impl_trait) => bounds_name_bound_lifetime(&impl_trait.bounds, bound, elided),
    Type::TraitObject(object) => bounds_name_bound_lifetime(&object.bounds, bound, elided),
    // A macro's expansion is not known: any lifetime it may name counts.
    Type::Macro(_) | Type::Verbatim(_) => {
      elided || tokens_name_bound_lifetime(ty.to_token_stream(), bound)
    }
    _ => false,
  }
}

fn is_bound(lifetime: &syn::Lifetime, bound: &[Ident], elided: bool) -> bool {
  bound.contains(&lifetime.ident.unraw()) || (elided && lifetime.ident == "_")
}

fn path_names_bound_lifetime(path: &Path, bound: &[Ident], elided: bool) -> bool {
  path
    .segments
    .iter()
    .any(|segment| match &segment.arguments {
      PathArguments::AngleBracketed(arguments) => {
        arguments_name_bound_lifetime(arguments, bound, elided)
      }
      PathArguments::Parenthesized(arguments) => {
        arguments
          .inputs
          .iter()
          .any(|input| names_bound_lifetime(&input.ty, bound, false))
          || matches!(
            &arguments.output,
            ReturnType::Type(_, output) if names_bound_lifetime(output, bound, false)
          )
      }
      PathArguments::None => false,
    })
}

fn arguments_name_bound_lifetime(
  arguments: &syn::AngleBracketedGenericArguments,
  bound: &[Ident],
  elided: bool,
) -> bool {
  let generics = |generics: &Option<syn::AngleBracketedGenericArguments>| {
    generics
      .as_ref()
      .is_some_and(|generics| arguments_name_bound_lifetime(generics, bound, elided))
  };
  arguments.args.iter().any(|argument| match argument {
    GenericArgument::Lifetime(lifetime) => is_bound(lifetime, bound, elided),
    GenericArgument::Type(ty) => names_bound_lifetime(ty, bound, elided),
    GenericArgument::AssocType(assoc) => {
      generics(&assoc.generics) || names_bound_lifetime(&assoc.ty, bound, elided)
    }
    GenericArgument::Constraint(constraint) => {
      generics(&constraint.generics)
        || bounds_name_bound_lifetime(&constraint.bounds, bound, elided)
    }
    _ => false,
  })
}

fn bounds_name_bound_lifetime<P>(
  bounds: &syn::punctuated::Punctuated<syn::TypeParamBound, P>,
  bound: &[Ident],
  elided: bool,
) -> bool {
  bounds.iter().any(|item| match item {
    syn::TypeParamBound::Trait(item) => path_names_bound_lifetime(&item.path, bound, elided),
    syn::TypeParamBound::Lifetime(lifetime) => is_bound(lifetime, bound, elided),
    other => tokens_name_bound_lifetime(other.to_token_stream(), bound),
  })
}

/// Whether `tokens` name a lifetime of `bound`.
fn tokens_name_bound_lifetime(tokens: TokenStream, bound: &[Ident]) -> bool {
  let mut iter = tokens.into_iter().peekable();
  while let Some(token) = iter.next() {
    match token {
      TokenTree::Punct(punct) if punct.as_char() == '\'' => {
        if matches!(iter.peek(), Some(TokenTree::Ident(ident)) if bound.contains(&ident.unraw())) {
          return true;
        }
      }
      TokenTree::Group(group) if tokens_name_bound_lifetime(group.stream(), bound) => return true,
      _ => {}
    }
  }
  false
}

/// Emits every enabled row of a merged field's `map`, `set`, `optional(seq)`, `optional(map)` and
/// `optional(set)` tables.
pub(super) fn emit(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
) -> Result<(), ModelError> {
  match cx.field.shape() {
    FieldShape::Map(shape) => map_rows(cx, names, out, shape)?,
    FieldShape::Set(shape) => set_rows(cx, names, out, shape)?,
    FieldShape::Plain | FieldShape::Optional(_) | FieldShape::Seq(_) => {}
  }
  match cx.field.optional_collection() {
    Some(OptionalCollection::Seq) => optional_seq_rows(cx, names, out)?,
    Some(OptionalCollection::Map) => optional_map_rows(cx, names, out)?,
    Some(OptionalCollection::Set) => optional_set_rows(cx, names, out)?,
    None => {}
  }
  Ok(())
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
  let generic = cx.field.names_item_param(cx.item.generics);
  let item = Ident::new(GeneratedParam::Item.name(), Span::call_site());
  let singular = shape.singular().map(unraw);

  let key_slot = Slot::new(cx, shape.key(), SlotName::Key);
  let value_slot = Slot::new(cx, shape.value(), SlotName::Value);
  let key = &key_slot.ty;
  let value = &value_slot.ty;

  let mapping = generic.then(|| quote!(#subject: #c::Mapping));
  let map_lookup = quote!(#c::MapLookup<#item>);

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
        predicates.extend(mapping.clone());
        (
          Receiver::Ref,
          TokenStream::new(),
          quote!(-> ::core::primitive::usize),
          cx.ref_body(false, |place| quote!(<#ty as #c::Mapping>::len(#place))),
          format!("Returns the number of entries in `{label}`."),
        )
      }
      MapRow::IsEmpty => {
        predicates.extend(mapping.clone());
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
        predicates.push(quote!(#subject: #map_lookup));
        (
          Receiver::Ref,
          quote!(__vitrina_key: &#item),
          quote!(-> ::core::option::Option<&#value>),
          cx.ref_body(
            false,
            |place| quote!(<#ty as #map_lookup>::get(#place, __vitrina_key)),
          ),
          format!("Returns the value under `key` in `{label}`, if any."),
        )
      }
      MapRow::GetMut => {
        generics = quote!(<#item: ?::core::marker::Sized>);
        predicates.push(quote!(#subject: #map_lookup));
        (
          Receiver::Mut,
          quote!(__vitrina_key: &#item),
          quote!(-> ::core::option::Option<&mut #value>),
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
        let call = cx.mutate_stmt(|place| {
          quote!(let _ = <#ty as #c::Mapping>::insert(#place, __vitrina_key, __vitrina_value);)
        });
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
        predicates.extend(mapping.clone());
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
        predicates.push(quote!(#subject: #map_lookup));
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
            __vitrina_f: impl ::core::ops::FnMut(&#key, &mut #value)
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

    let (named, by_value) = map_slots(row);
    let slots: Vec<&Slot> = named
      .iter()
      .map(|slot| match slot {
        SlotName::Key => &key_slot,
        SlotName::Value => &value_slot,
        SlotName::Member => unreachable!("a map has no member slot"),
      })
      .collect();
    predicates.extend(slot_predicates(&slots, by_value));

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

/// Emits every enabled row of a field's `set` table.
fn set_rows(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  shape: &SetShape,
) -> Result<(), ModelError> {
  let c = cx.item.crate_path;
  let ty = cx.ty();
  let subject = predicate_subject(ty);
  let generic = cx.field.names_item_param(cx.item.generics);
  let item = Ident::new(GeneratedParam::Item.name(), Span::call_site());
  let singular = shape.singular().map(unraw);

  let member_slot = Slot::new(cx, shape.member(), SlotName::Member);
  let member = &member_slot.ty;

  let set = generic.then(|| quote!(#subject: #c::Set));
  let set_lookup = quote!(#c::SetLookup<#item>);

  let label = cx.stem.as_deref().unwrap_or("this field");
  let table = cx.field.families().set();
  for &row in SetRow::ALL {
    let spec = table.row(row);
    if spec.enabled() != Some(true) {
      continue;
    }
    let common = spec.common();
    let name = row_name(cx, common, "set", |stem| {
      row.method_name(stem, singular.as_deref())
    })?;

    let mut generics = TokenStream::new();
    let mut predicates = Vec::new();
    let mut extra_attrs = Vec::new();
    let (receiver, params, ret, body, summary) = match row {
      SetRow::Len => {
        predicates.extend(set.clone());
        (
          Receiver::Ref,
          TokenStream::new(),
          quote!(-> ::core::primitive::usize),
          cx.ref_body(false, |place| quote!(<#ty as #c::Set>::len(#place))),
          format!("Returns the number of members of `{label}`."),
        )
      }
      SetRow::IsEmpty => {
        predicates.extend(set.clone());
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
        let call = cx
          .mutate_stmt(|place| quote!(let _ = <#ty as #c::Set>::insert(#place, __vitrina_member);));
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
          quote!(__vitrina_f: impl ::core::ops::FnMut(&#member) -> ::core::primitive::bool),
          quote!(-> &mut Self),
          quote! {
            #call
            self
          },
          format!("Keeps only the members of `{label}` for which `f` returns `true`."),
        )
      }
    };

    let (named, by_value) = set_slots(row);
    let slots: Vec<&Slot> = named.iter().map(|_| &member_slot).collect();
    predicates.extend(slot_predicates(&slots, by_value));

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

/// Which optional-collection trait is being emitted.
#[derive(Clone, Copy)]
enum OptKind {
  Seq,
  Map,
  Set,
}

/// Unified row tag across `OptionalSeqRow`, `OptionalMapRow` and `OptionalSetRow`.
#[derive(Clone, Copy)]
enum OptRow {
  Map,
  MapOr,
  MapOrElse,
  IsSomeAnd,
  IsNoneOr,
  MapMut,
  MapEach,
  MapInto,
  OrEmpty,
  AsDeref,
  AsDerefMut,
  OrInsertDefault,
  OrInsertWith,
  IsNoneOrEmpty,
  Replace,
  SetNone,
}

/// Emits every enabled row of a field's `optional(seq)` table.
fn optional_seq_rows(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
) -> Result<(), ModelError> {
  let table = cx.field.families().optional_seq();
  for &row in OptionalSeqRow::ALL {
    let spec = table.row(row);
    if spec.enabled() != Some(true) {
      continue;
    }
    let kind_row = match row {
      OptionalSeqRow::Map => OptRow::Map,
      OptionalSeqRow::MapOr => OptRow::MapOr,
      OptionalSeqRow::MapOrElse => OptRow::MapOrElse,
      OptionalSeqRow::IsSomeAnd => OptRow::IsSomeAnd,
      OptionalSeqRow::IsNoneOr => OptRow::IsNoneOr,
      OptionalSeqRow::MapMut => OptRow::MapMut,
      OptionalSeqRow::MapEach => OptRow::MapEach,
      OptionalSeqRow::MapInto => OptRow::MapInto,
      OptionalSeqRow::OrEmpty => OptRow::OrEmpty,
      OptionalSeqRow::AsDeref => OptRow::AsDeref,
      OptionalSeqRow::AsDerefMut => OptRow::AsDerefMut,
      OptionalSeqRow::OrInsertDefault => OptRow::OrInsertDefault,
      OptionalSeqRow::OrInsertWith => OptRow::OrInsertWith,
      OptionalSeqRow::IsNoneOrEmpty => OptRow::IsNoneOrEmpty,
      OptionalSeqRow::Replace => OptRow::Replace,
      OptionalSeqRow::SetNone => OptRow::SetNone,
    };
    emit_option_row(
      cx,
      names,
      out,
      OptKind::Seq,
      kind_row,
      spec.common(),
      |stem| row.method_name(stem),
    )?;
  }
  Ok(())
}

/// Emits every enabled row of a field's `optional(map)` table.
fn optional_map_rows(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
) -> Result<(), ModelError> {
  let table = cx.field.families().optional_map();
  for &row in OptionalMapRow::ALL {
    let spec = table.row(row);
    if spec.enabled() != Some(true) {
      continue;
    }
    let kind_row = match row {
      OptionalMapRow::Map => OptRow::Map,
      OptionalMapRow::MapOr => OptRow::MapOr,
      OptionalMapRow::MapOrElse => OptRow::MapOrElse,
      OptionalMapRow::IsSomeAnd => OptRow::IsSomeAnd,
      OptionalMapRow::IsNoneOr => OptRow::IsNoneOr,
      OptionalMapRow::MapMut => OptRow::MapMut,
      OptionalMapRow::MapEach => OptRow::MapEach,
      OptionalMapRow::MapInto => OptRow::MapInto,
      OptionalMapRow::AsDeref => OptRow::AsDeref,
      OptionalMapRow::AsDerefMut => OptRow::AsDerefMut,
      OptionalMapRow::OrInsertDefault => OptRow::OrInsertDefault,
      OptionalMapRow::OrInsertWith => OptRow::OrInsertWith,
      OptionalMapRow::IsNoneOrEmpty => OptRow::IsNoneOrEmpty,
      OptionalMapRow::Replace => OptRow::Replace,
      OptionalMapRow::SetNone => OptRow::SetNone,
    };
    emit_option_row(
      cx,
      names,
      out,
      OptKind::Map,
      kind_row,
      spec.common(),
      |stem| row.method_name(stem),
    )?;
  }
  Ok(())
}

/// Emits every enabled row of a field's `optional(set)` table.
fn optional_set_rows(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
) -> Result<(), ModelError> {
  let table = cx.field.families().optional_set();
  for &row in OptionalSetRow::ALL {
    let spec = table.row(row);
    if spec.enabled() != Some(true) {
      continue;
    }
    let kind_row = match row {
      OptionalSetRow::Map => OptRow::Map,
      OptionalSetRow::MapOr => OptRow::MapOr,
      OptionalSetRow::MapOrElse => OptRow::MapOrElse,
      OptionalSetRow::IsSomeAnd => OptRow::IsSomeAnd,
      OptionalSetRow::IsNoneOr => OptRow::IsNoneOr,
      OptionalSetRow::MapMut => OptRow::MapMut,
      OptionalSetRow::MapInto => OptRow::MapInto,
      OptionalSetRow::AsDeref => OptRow::AsDeref,
      OptionalSetRow::AsDerefMut => OptRow::AsDerefMut,
      OptionalSetRow::OrInsertDefault => OptRow::OrInsertDefault,
      OptionalSetRow::OrInsertWith => OptRow::OrInsertWith,
      OptionalSetRow::IsNoneOrEmpty => OptRow::IsNoneOrEmpty,
      OptionalSetRow::Replace => OptRow::Replace,
      OptionalSetRow::SetNone => OptRow::SetNone,
    };
    emit_option_row(
      cx,
      names,
      out,
      OptKind::Set,
      kind_row,
      spec.common(),
      |stem| row.method_name(stem),
    )?;
  }
  Ok(())
}

/// Emits one row of `optional(seq)`, `optional(map)` or `optional(set)` as a thin UFCS forwarding
/// call.
///
/// Fields that name an item parameter (`cx.field.names_item_param(cx.item.generics)`) bound and
/// project through the private `Optional{Sequence,Mapping,Set}Ops` bridge instead of repeating
/// `#ty: Optional*`, so methods stay conditional on unconstrained generic fields without
/// introducing a second `Optional*` predicate that competes with an enclosing higher-ranked bound.
/// Concrete fields on generic items keep direct `Optional*` projections, add `Via<…, (Self,)>`
/// sizing witnesses (covering both `?Sized` parameters and potentially unsized associated
/// projections such as `T::Target`), and defer `or_insert_default` through
/// `Optional*Default<Via<Collection, (Self,)>>` so enclosing equalities never require `Sized` or
/// `Default` at definition time.
fn emit_option_row(
  cx: &FieldCx<'_>,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  kind: OptKind,
  row: OptRow,
  common: &CommonOptions,
  default_name: impl FnOnce(&str) -> String,
) -> Result<(), ModelError> {
  let c = cx.item.crate_path;
  let ty = cx.ty();
  let field_generic = cx.field.names_item_param(cx.item.generics);
  let item_generic = cx.item.generic;
  let need_sizing_witness = !field_generic && item_generic;
  let label = cx.stem.as_deref().unwrap_or("this field");
  let name = match common.rename() {
    Some(rename) => explicit_method_ident(rename),
    None => method_ident(&default_name(cx.stem()?), cx.span()),
  };

  let target_ty = quote!(#ty);
  let target_subject = predicate_subject(ty);
  let (trait_path, col, item_ty, key_ty, value_ty, member_ty) = if field_generic {
    let (trait_path, col) = match kind {
      OptKind::Seq => (
        quote!(#c::__private::OptionalSequenceOps),
        quote!(#c::__private::OptionalSequenceCol<#ty>),
      ),
      OptKind::Map => (
        quote!(#c::__private::OptionalMappingOps),
        quote!(#c::__private::OptionalMappingCol<#ty>),
      ),
      OptKind::Set => (
        quote!(#c::__private::OptionalSetOps),
        quote!(#c::__private::OptionalSetCol<#ty>),
      ),
    };
    (
      trait_path,
      col,
      quote!(#c::__private::OptionalSequenceItem<#ty>),
      quote!(#c::__private::OptionalMappingKey<#ty>),
      quote!(#c::__private::OptionalMappingValue<#ty>),
      quote!(#c::__private::OptionalSetMember<#ty>),
    )
  } else {
    let trait_path = match kind {
      OptKind::Seq => quote!(#c::OptionalSequence),
      OptKind::Map => quote!(#c::OptionalMapping),
      OptKind::Set => quote!(#c::OptionalSet),
    };
    (
      trait_path.clone(),
      quote!(<#ty as #trait_path>::Collection),
      quote!(#c::OptionalItem<#ty>),
      quote!(#c::OptionalKey<#ty>),
      quote!(#c::OptionalValue<#ty>),
      quote!(#c::OptionalMember<#ty>),
    )
  };
  let trait_bound = field_generic.then(|| quote!(#target_subject: #trait_path));

  let lt = syn::Lifetime::new(GeneratedParam::Lifetime.name(), Span::call_site());
  let r_param = Ident::new("__VitrinaR", Span::call_site());
  let f_param = Ident::new("__VitrinaF", Span::call_site());
  let d_param = Ident::new("__VitrinaD", Span::call_site());
  let b_param = Ident::new("__VitrinaB", Span::call_site());
  let u_param = Ident::new("__VitrinaU", Span::call_site());

  let mut generics = TokenStream::new();
  let mut predicates = Vec::new();
  predicates.extend(trait_bound);

  let (receiver, params, ret, body, summary) = match row {
    OptRow::Map => {
      generics = quote!(<#lt, #r_param, #f_param>);
      predicates.push(quote!(#col: #lt));
      predicates.push(quote!(#f_param: ::core::ops::FnOnce(&#lt #col) -> #r_param));
      (
        Receiver::RefNamed,
        quote!(__vitrina_f: #f_param),
        quote!(-> ::core::option::Option<#r_param>),
        cx.ref_body(
          false,
          |place| quote!(<#target_ty as #trait_path>::map(#place, __vitrina_f)),
        ),
        format!("Applies `f` to `{label}` when present, returning `None` when absent."),
      )
    }
    OptRow::MapOr => {
      generics = quote!(<#lt, #r_param, #f_param>);
      predicates.push(quote!(#col: #lt));
      predicates.push(quote!(#f_param: ::core::ops::FnOnce(&#lt #col) -> #r_param));
      (
        Receiver::RefNamed,
        quote!(__vitrina_default: #r_param, __vitrina_f: #f_param),
        quote!(-> #r_param),
        cx.ref_body(
          false,
          |place| quote!(<#target_ty as #trait_path>::map_or(#place, __vitrina_default, __vitrina_f)),
        ),
        format!("Applies `f` to `{label}` when present, or returns `default`."),
      )
    }
    OptRow::MapOrElse => {
      generics = quote!(<#lt, #r_param, #d_param, #f_param>);
      predicates.push(quote!(#col: #lt));
      predicates.push(quote!(#d_param: ::core::ops::FnOnce() -> #r_param));
      predicates.push(quote!(#f_param: ::core::ops::FnOnce(&#lt #col) -> #r_param));
      (
        Receiver::RefNamed,
        quote!(__vitrina_default: #d_param, __vitrina_f: #f_param),
        quote!(-> #r_param),
        cx.ref_body(
          false,
          |place| quote!(<#target_ty as #trait_path>::map_or_else(#place, __vitrina_default, __vitrina_f)),
        ),
        format!("Applies `f` to `{label}` when present, or computes a fallback with `default`."),
      )
    }
    OptRow::IsSomeAnd => {
      generics = quote!(<#lt, #f_param>);
      predicates.push(quote!(#col: #lt));
      predicates.push(quote!(
        #f_param: ::core::ops::FnOnce(&#lt #col) -> ::core::primitive::bool
      ));
      (
        Receiver::RefNamed,
        quote!(__vitrina_f: #f_param),
        quote!(-> ::core::primitive::bool),
        cx.ref_body(
          false,
          |place| quote!(<#target_ty as #trait_path>::is_some_and(#place, __vitrina_f)),
        ),
        format!("Returns whether `{label}` is present and satisfies `f`."),
      )
    }
    OptRow::IsNoneOr => {
      generics = quote!(<#lt, #f_param>);
      predicates.push(quote!(#col: #lt));
      predicates.push(quote!(
        #f_param: ::core::ops::FnOnce(&#lt #col) -> ::core::primitive::bool
      ));
      (
        Receiver::RefNamed,
        quote!(__vitrina_f: #f_param),
        quote!(-> ::core::primitive::bool),
        cx.ref_body(
          false,
          |place| quote!(<#target_ty as #trait_path>::is_none_or(#place, __vitrina_f)),
        ),
        format!("Returns whether `{label}` is absent or satisfies `f`."),
      )
    }
    OptRow::MapMut => {
      generics = quote!(<#lt, #r_param, #f_param>);
      predicates.push(quote!(#col: #lt));
      predicates.push(quote!(#f_param: ::core::ops::FnOnce(&#lt mut #col) -> #r_param));
      (
        Receiver::MutNamed,
        quote!(__vitrina_f: #f_param),
        quote!(-> ::core::option::Option<#r_param>),
        cx.ref_body(
          true,
          |place| quote!(<#target_ty as #trait_path>::map_mut(#place, __vitrina_f)),
        ),
        format!(
          "Applies `f` to a mutable borrow of `{label}` when present, doing nothing when absent."
        ),
      )
    }
    OptRow::MapEach => {
      generics = quote!(<#f_param>);
      match kind {
        OptKind::Seq => {
          predicates.push(quote!(#f_param: ::core::ops::FnMut(&mut #item_ty)));
        }
        OptKind::Map => {
          predicates.push(quote!(
            #f_param: ::core::ops::FnMut(&#key_ty, &mut #value_ty)
          ));
        }
        OptKind::Set => unreachable!("`optional(set)` has no `map_each` row"),
      }
      let call =
        cx.mutate_stmt(|place| quote!(<#target_ty as #trait_path>::map_each(#place, __vitrina_f);));
      (
        Receiver::Mut,
        quote!(__vitrina_f: #f_param),
        quote!(-> &mut Self),
        quote! {
          #call
          self
        },
        format!(
          "Edits every element of `{label}` in place when present, doing nothing when absent."
        ),
      )
    }
    OptRow::MapInto => {
      generics = quote!(<#lt, #b_param, #u_param, #f_param>);
      let call = match kind {
        OptKind::Seq => {
          predicates.push(quote!(#col: #lt));
          predicates.push(quote!(#item_ty: #lt));
          predicates.push(quote!(
            #f_param: ::core::ops::FnMut(&#lt #item_ty) -> #u_param
          ));
          cx.ref_body(
            false,
            |place| quote!(<#target_ty as #trait_path>::map_into(#place, __vitrina_f)),
          )
        }
        OptKind::Map => {
          let iter_trait = quote!(
            #c::__private::OptionalMappingIter<#lt, #key_ty, #value_ty>
          );
          predicates.push(quote!(#key_ty: #lt));
          predicates.push(quote!(#value_ty: #lt));
          predicates.push(quote!(#target_subject: #iter_trait));
          predicates.push(quote!(
            #f_param: ::core::ops::FnMut(&#lt #key_ty, &#lt #value_ty) -> #u_param
          ));
          cx.ref_body(
            false,
            |place| quote!(<#target_ty as #iter_trait>::map_into(#place, __vitrina_f)),
          )
        }
        OptKind::Set => {
          let iter_trait = quote!(
            #c::__private::OptionalSetIter<#lt, #member_ty>
          );
          predicates.push(quote!(#member_ty: #lt));
          predicates.push(quote!(#target_subject: #iter_trait));
          predicates.push(quote!(
            #f_param: ::core::ops::FnMut(&#lt #member_ty) -> #u_param
          ));
          cx.ref_body(
            false,
            |place| quote!(<#target_ty as #iter_trait>::map_into(#place, __vitrina_f)),
          )
        }
      };
      predicates.push(quote!(#b_param: ::core::iter::FromIterator<#u_param>));
      (
        Receiver::RefNamed,
        quote!(__vitrina_f: #f_param),
        quote!(-> ::core::option::Option<#b_param>),
        call,
        format!("Maps every element of `{label}` with `f` into `B`, preserving `None` vs `Some`."),
      )
    }
    OptRow::OrEmpty => {
      if need_sizing_witness {
        predicates.push(quote!(
          #c::__private::Via<#item_ty, (Self,)>: ::core::marker::Sized
        ));
      }
      (
        Receiver::Ref,
        TokenStream::new(),
        quote!(-> &[#item_ty]),
        cx.ref_body(
          false,
          |place| quote!(<#target_ty as #trait_path>::or_empty(#place)),
        ),
        format!("Returns `{label}` as a slice, or an empty slice when absent."),
      )
    }
    OptRow::AsDeref => {
      let ret = match kind {
        OptKind::Seq => {
          if need_sizing_witness {
            predicates.push(quote!(
              #c::__private::Via<#item_ty, (Self,)>: ::core::marker::Sized
            ));
          }
          quote!(-> ::core::option::Option<&[#item_ty]>)
        }
        OptKind::Map | OptKind::Set => quote!(-> ::core::option::Option<&#col>),
      };
      (
        Receiver::Ref,
        TokenStream::new(),
        ret,
        cx.ref_body(
          false,
          |place| quote!(<#target_ty as #trait_path>::as_deref(#place)),
        ),
        format!("Borrows `{label}` when present, or returns `None`."),
      )
    }
    OptRow::AsDerefMut => {
      let ret = match kind {
        OptKind::Seq => {
          if need_sizing_witness {
            predicates.push(quote!(
              #c::__private::Via<#item_ty, (Self,)>: ::core::marker::Sized
            ));
          }
          quote!(-> ::core::option::Option<&mut [#item_ty]>)
        }
        OptKind::Map | OptKind::Set => quote!(-> ::core::option::Option<&mut #col>),
      };
      (
        Receiver::Mut,
        TokenStream::new(),
        ret,
        cx.ref_body(
          true,
          |place| quote!(<#target_ty as #trait_path>::as_deref_mut(#place)),
        ),
        format!("Mutably borrows `{label}` when present, returning `None` when absent."),
      )
    }
    OptRow::OrInsertDefault => {
      let body = if item_generic {
        let default_col = if field_generic {
          col.clone()
        } else {
          quote!(#c::__private::Via<#col, (Self,)>)
        };
        let default_trait = match kind {
          OptKind::Seq => quote!(#c::__private::OptionalSequenceDefault<#default_col>),
          OptKind::Map => quote!(#c::__private::OptionalMappingDefault<#default_col>),
          OptKind::Set => quote!(#c::__private::OptionalSetDefault<#default_col>),
        };
        predicates.push(quote!(#target_subject: #default_trait));
        cx.ref_body(
          true,
          |place| quote!(<#target_ty as #default_trait>::or_insert_default(#place)),
        )
      } else {
        cx.ref_body(
          true,
          |place| quote!(<#target_ty as #trait_path>::or_insert_default(#place)),
        )
      };
      (
        Receiver::Mut,
        TokenStream::new(),
        quote!(-> &mut #col),
        body,
        format!(
          "Inserts an empty collection into `{label}` if absent and returns a mutable borrow."
        ),
      )
    }
    OptRow::OrInsertWith => {
      generics = quote!(<#f_param>);
      if need_sizing_witness {
        predicates.push(quote!(
          #c::__private::Via<#col, (Self,)>: ::core::marker::Sized
        ));
      }
      predicates.push(quote!(#f_param: ::core::ops::FnOnce() -> #col));
      (
        Receiver::Mut,
        quote!(__vitrina_f: #f_param),
        quote!(-> &mut #col),
        cx.ref_body(
          true,
          |place| quote!(<#target_ty as #trait_path>::or_insert_with(#place, __vitrina_f)),
        ),
        format!(
          "Inserts the collection computed by `f` into `{label}` if absent and returns a mutable \
           borrow."
        ),
      )
    }
    OptRow::IsNoneOrEmpty => (
      Receiver::Ref,
      TokenStream::new(),
      quote!(-> ::core::primitive::bool),
      cx.ref_body(
        false,
        |place| quote!(<#target_ty as #trait_path>::is_none_or_empty(#place)),
      ),
      format!("Returns whether `{label}` is absent or empty."),
    ),
    OptRow::Replace => {
      if need_sizing_witness {
        predicates.push(quote!(
          #c::__private::Via<#col, (Self,)>: ::core::marker::Sized
        ));
      }
      (
        Receiver::Mut,
        quote!(__vitrina_new: #col),
        quote!(-> ::core::option::Option<#col>),
        cx.ref_body(
          true,
          |place| quote!(<#target_ty as #trait_path>::replace(#place, __vitrina_new)),
        ),
        format!("Replaces `{label}` with `Some(new)` and returns the previous value."),
      )
    }
    OptRow::SetNone => {
      let call = cx.mutate_stmt(|place| quote!(<#target_ty as #trait_path>::set_none(#place);));
      (
        Receiver::Mut,
        TokenStream::new(),
        quote!(-> &mut Self),
        quote! {
          #call
          self
        },
        format!("Sets `{label}` to `None`."),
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
      attrs: Vec::new(),
      body,
    },
  )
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
    return Ok(explicit_method_ident(rename));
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
