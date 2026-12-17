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
//!   left out of the clause. So is a stated type that is exactly the field's own projection,
//!   through the runtime's path: `<F as vitrina::Mapping>::Value` or `vitrina::Value<F>`. An
//!   equality of the projection with itself overflows (E0275). Any other spelling is an ordinary
//!   type, and is bound; the model refuses a key stated as the value's own projection, or the
//!   reverse. Every comparison of two types here, these and the equalities below, reads both in
//!   one canonical form, `model::canonical`, which drops the syntax that does not change a type and
//!   keeps a path's leading `::`.
//! - **A row bounds `Sized` each key, value or member type it names,** whether it moves, borrows or
//!   iterates it, and each element its well-formedness needs `Sized`, wherever the element nests:
//!   an array's or a slice's, and each of a tuple's but the last, in a path's arguments, behind a
//!   reference, in a function pointer or in a trait object alike. An element that names a lifetime
//!   a `for<…>` or a signature binds is one rustc does not check, and a bound on it would name the
//!   lifetime outside its binder: it has none, and the elements nested in it have theirs.
//! - **A projection of a field whose type names no parameter of the item** may be a `?Sized`
//!   parameter all the same, through an equality `S: vitrina::Set<Member = T>`. A bound on the
//!   projection would name no parameter, and rustc checks such a bound where it is written, against
//!   that equality, refusing it for every `T`: the row bounds the type the equality gives instead.
//!   An equality is read where it is in scope: the item's where-clause and the field's own bounds in
//!   every row of the field, and a row's own bounds in that row.

use proc_macro2::{Ident, Span, TokenStream, TokenTree};
use quote::{ToTokens, quote};
use syn::{
  GenericArgument, Generics, Path, PathArguments, ReturnType, Type, WherePredicate, ext::IdentExt,
};

use super::{
  FieldCx, borrow_target,
  lifetimes::may_hide_lifetime,
  method::Receiver,
  names::{Registry, method_ident, unraw},
  predicate_subject, push_unique_tokens,
  setters::{Built, finish, push_must_use},
  table_generics,
};
use crate::{
  EntrySite, ModelError, Rule,
  model::{
    CommonOptions, FieldModel, FieldShape, GeneratedParam, MapRow, MapShape, SetRow, SetShape,
    ShapeWord, canonical, same_type,
  },
};

/// A shape trait, by what its associated types are called.
#[derive(Clone, Copy)]
pub(crate) enum ShapeTrait {
  Mapping,
  Set,
}

impl ShapeTrait {
  /// The trait's name.
  fn name(self) -> &'static str {
    match self {
      Self::Mapping => "Mapping",
      Self::Set => "Set",
    }
  }

  /// The lookup trait, whose bounds can bind the trait's associated types too.
  fn lookup(self) -> &'static str {
    match self {
      Self::Mapping => "MapLookup",
      Self::Set => "SetLookup",
    }
  }

  /// The trait's associated types.
  fn items(self) -> &'static [&'static str] {
    match self {
      Self::Mapping => &["Key", "Value"],
      Self::Set => &["Member"],
    }
  }
}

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

  fn option(self) -> &'static str {
    match self {
      Self::Key => "key",
      Self::Value => "value",
      Self::Member => "member",
    }
  }

  fn index(self) -> usize {
    match self {
      Self::Key => 0,
      Self::Value => 1,
      Self::Member => 2,
    }
  }
}

fn map_slots(row: MapRow) -> &'static [SlotName] {
  match row {
    MapRow::Get | MapRow::GetMut | MapRow::Remove => &[SlotName::Value],
    MapRow::Insert | MapRow::With | MapRow::Extend | MapRow::Retain => {
      &[SlotName::Key, SlotName::Value]
    }
    MapRow::Len | MapRow::IsEmpty | MapRow::ContainsKey => &[],
  }
}

fn set_slots(row: SetRow) -> &'static [SlotName] {
  match row {
    SetRow::Insert | SetRow::With | SetRow::Extend | SetRow::Retain => &[SlotName::Member],
    SetRow::Len | SetRow::IsEmpty | SetRow::Contains | SetRow::Remove => &[],
  }
}

/// A stated ordinary type, or the field's projection classified by the field's dependencies.
#[derive(Clone, Copy)]
enum SlotKind {
  Ordinary,
  ConcreteProjection,
  GenericProjection,
}

fn slot_kind(
  stated: Option<&Type>,
  field: &FieldModel,
  generics: &Generics,
  crate_path: &Path,
  shape: ShapeTrait,
  item: &str,
) -> SlotKind {
  if stated.is_some_and(|ty| own_projection(ty, field.ty(), crate_path, shape) != Some(item)) {
    SlotKind::Ordinary
  } else if table_generics::mentions(field.ty(), generics) {
    SlotKind::GenericProjection
  } else {
    SlotKind::ConcreteProjection
  }
}

/// One associated type of a field's shape, as the rows write it: the type the model states, or the
/// runtime's alias for the field's own, `vitrina::Key<F>`.
struct Slot {
  /// The type a signature names.
  ty: TokenStream,
  /// The type a signature names behind `&`.
  by_ref: TokenStream,
  /// `Key = K`, for a clause on the field type, where the model states a type other than the
  /// field's own projection.
  binding: Option<TokenStream>,
  /// The `Sized` bounds of a row that names the type, but for those a row's own bounds give.
  sized: Vec<TokenStream>,
  /// For a projection of a field whose type names no parameter of the item: the trait and the
  /// associated type, which a row's own bounds may equate with a type as well.
  equated: Option<(ShapeTrait, &'static str)>,
}

impl Slot {
  /// The slot `item` of the field's `shape`, with the type the model states, if any.
  fn new(cx: &FieldCx<'_>, stated: Option<&Type>, shape: ShapeTrait, item: &'static str) -> Self {
    let c = cx.item.crate_path;
    let field = cx.ty();
    let generics = cx.item.generics;
    let alias = Ident::new(item, Span::call_site());
    let mut sized = Vec::new();
    let kind = slot_kind(stated, cx.field, generics, c, shape, item);
    let Some(stated) = stated else {
      let ty = quote!(#c::#alias<#field>);
      let equated = if matches!(kind, SlotKind::ConcreteProjection) {
        item_equalities(cx, shape, item, &mut sized);
        Some((shape, item))
      } else {
        sized.push(quote!(#ty: ::core::marker::Sized));
        None
      };
      return Self {
        by_ref: ty.clone(),
        ty,
        binding: None,
        sized,
        equated,
      };
    };
    let mut equated = None;
    match kind {
      SlotKind::ConcreteProjection => {
        item_equalities(cx, shape, item, &mut sized);
        equated = Some((shape, item));
      }
      SlotKind::Ordinary | SlotKind::GenericProjection => {
        sized_and_well_formed(stated, generics, &mut sized);
      }
    }
    Self {
      ty: stated.to_token_stream(),
      by_ref: borrow_target(c, stated),
      binding: matches!(kind, SlotKind::Ordinary).then(|| quote!(#alias = #stated)),
      sized,
      equated,
    }
  }
}

/// The `Sized` bounds of a row that names each of `slots`, with the predicates the row itself
/// carries, `row`.
fn sized_of(cx: &FieldCx<'_>, slots: &[&Slot], row: &[WherePredicate]) -> Vec<TokenStream> {
  let mut out = Vec::new();
  for slot in slots {
    for bound in &slot.sized {
      push_unique_tokens(&mut out, bound.clone());
    }
    if let Some((shape, item)) = slot.equated {
      bound_equalities(cx, row.iter(), shape, item, &mut out);
    }
  }
  out
}

/// `ty: Sized`, and the `Sized` bounds its well-formedness needs, each where the type names a
/// parameter of the item.
fn sized_and_well_formed(ty: &Type, generics: &Generics, out: &mut Vec<TokenStream>) {
  if !table_generics::mentions(ty, generics) {
    return;
  }
  let subject = predicate_subject(ty);
  push_unique_tokens(out, quote!(#subject: ::core::marker::Sized));
  let scope = Scope {
    generics,
    bound: Vec::new(),
    in_signature: false,
  };
  well_formed(ty, &scope, out);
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

/// The `Sized` bounds the well-formedness of `ty` needs, wherever it nests: an array's or a
/// slice's element, each element of a tuple but the last, and each parenthesized trait argument but
/// the last. rustc refuses an unsized one even where the type is only borrowed, or inside a
/// function pointer, and `[T; 2]: Sized` does not bound `T`. Bare function-pointer arguments and
/// returns, other type arguments, and associated type bindings do not themselves ask for `Sized`.
fn well_formed(ty: &Type, scope: &Scope<'_>, out: &mut Vec<TokenStream>) {
  match ty {
    Type::Group(group) => well_formed(&group.elem, scope, out),
    Type::Paren(paren) => well_formed(&paren.elem, scope, out),
    Type::Array(array) => element(&array.elem, scope, out),
    Type::Slice(slice) => element(&slice.elem, scope, out),
    Type::Reference(reference) => well_formed(&reference.elem, scope, out),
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
/// formed. An element that names no parameter of the item needs no bound of the row's. Nor does
/// one that names a lifetime a binder around it binds, or one that may hide such a lifetime in a
/// path in a signature: rustc does not check those, and a bound on one would name a lifetime
/// outside its binder. The elements nested in it still need theirs.
fn element(ty: &Type, scope: &Scope<'_>, out: &mut Vec<TokenStream>) {
  if !table_generics::mentions(ty, scope.generics) {
    return;
  }
  let escapes = names_bound_lifetime(ty, &scope.bound, scope.in_signature)
    || (scope.in_signature && may_hide_lifetime(ty, scope.generics));
  if !escapes {
    let subject = predicate_subject(ty);
    push_unique_tokens(out, quote!(#subject: ::core::marker::Sized));
  }
  well_formed(ty, scope, out);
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

/// The `Sized` bounds of the types the item's where-clause and the field's own bounds equate the
/// field's `item` with, for a projection of a field whose type names no parameter of the item.
fn item_equalities(cx: &FieldCx<'_>, shape: ShapeTrait, item: &str, out: &mut Vec<TokenStream>) {
  if let Some(where_clause) = &cx.item.generics.where_clause {
    bound_equalities(cx, where_clause.predicates.iter(), shape, item, out);
  }
  bound_equalities(cx, cx.field.bounds().iter(), shape, item, out);
}

/// The `Sized` bounds of the types `predicates` equate the field's `item` with: a bound on the
/// field's type, `F: vitrina::Set<Member = T>` or the lookup trait's, read exactly as
/// [`own_projection`] reads a projection. A bound on the projection itself would name no parameter
/// of the item, and rustc checks such a bound where it is written, through that same equality,
/// refusing it for every `T`.
fn bound_equalities<'a>(
  cx: &'a FieldCx<'_>,
  predicates: impl IntoIterator<Item = &'a WherePredicate>,
  shape: ShapeTrait,
  item: &str,
  out: &mut Vec<TokenStream>,
) {
  for_each_equality(
    cx.ty(),
    cx.item.crate_path,
    predicates,
    shape,
    item,
    |ty, _, _| {
      sized_and_well_formed(ty, cx.item.generics, out);
    },
  );
}

/// Visits the original RHS of each equality the emitter reads, and says whether the predicate or
/// the trait bound itself has an explicit binder. Equivalent subject and path spellings match
/// without transforming the RHS.
fn for_each_equality<'a>(
  field: &Type,
  crate_path: &Path,
  predicates: impl IntoIterator<Item = &'a WherePredicate>,
  shape: ShapeTrait,
  item: &str,
  mut visit: impl FnMut(&'a Type, bool, usize),
) {
  for (index, predicate) in predicates.into_iter().enumerate() {
    let WherePredicate::Type(predicate) = predicate else {
      continue;
    };
    if !same_type(&predicate.bounded_ty, field) {
      continue;
    }
    for bound in &predicate.bounds {
      let syn::TypeParamBound::Trait(bound) = bound else {
        continue;
      };
      let path = &bound.path;
      let segments = &path.segments;
      let Some(last) = segments.last() else {
        continue;
      };
      let named = last.ident.unraw() == shape.name() || last.ident.unraw() == shape.lookup();
      let through_crate = is_crate_path(path, segments.len() - 1, crate_path);
      let PathArguments::AngleBracketed(arguments) = &last.arguments else {
        continue;
      };
      if !(named && through_crate) {
        continue;
      }
      for argument in &arguments.args {
        match argument {
          GenericArgument::AssocType(assoc)
            if assoc.ident.unraw() == item
              && assoc
                .generics
                .as_ref()
                .is_none_or(|generics| generics.args.is_empty()) =>
          {
            let has_binder = [predicate.lifetimes.as_ref(), bound.lifetimes.as_ref()]
              .into_iter()
              .flatten()
              .any(|binder| !binder.lifetimes.is_empty());
            visit(&assoc.ty, has_binder, index);
          }
          _ => {}
        }
      }
    }
  }
}

/// Refuses an explicitly bound equality only when an enabled row reads that equality through the
/// same slot and matching logic that the emitter uses. Binders inside the RHS remain closed there.
pub(crate) fn check_shape_binders(
  generics: &Generics,
  crate_path: &Path,
  field: &FieldModel,
  site: &crate::Site,
) -> Result<(), ModelError> {
  let mut shared_checked = [false; 3];
  let mut reads_equalities = [None; 3];
  let mut check = |shape: ShapeTrait,
                   word: ShapeWord,
                   slot: SlotName,
                   stated: Option<&Type>,
                   row_key: &'static str,
                   row_bounds: &[WherePredicate]| {
    let reads = reads_equalities[slot.index()].get_or_insert_with(|| {
      matches!(
        slot_kind(stated, field, generics, crate_path, shape, slot.item()),
        SlotKind::ConcreteProjection
      )
    });
    if !*reads {
      return Ok(());
    }
    let mut origin = None;
    if !shared_checked[slot.index()] {
      if let Some(where_clause) = &generics.where_clause {
        for_each_equality(
          field.ty(),
          crate_path,
          where_clause.predicates.iter(),
          shape,
          slot.item(),
          |_, bound, index| {
            if bound && origin.is_none() {
              origin = Some(crate::Site::item().with_entry(EntrySite::new("where", index)));
            }
          },
        );
      }
      for_each_equality(
        field.ty(),
        crate_path,
        field.bounds().iter(),
        shape,
        slot.item(),
        |_, bound, index| {
          if bound && origin.is_none() {
            origin = Some(site.clone().with_entry(EntrySite::new("bound", index)));
          }
        },
      );
      shared_checked[slot.index()] = true;
    }
    for_each_equality(
      field.ty(),
      crate_path,
      row_bounds.iter(),
      shape,
      slot.item(),
      |_, bound, index| {
        if bound && origin.is_none() {
          origin = Some(
            site
              .clone()
              .with_entry(EntrySite::new(row_key, index).with_option("bound")),
          );
        }
      },
    );
    if let Some(origin) = origin {
      Err(ModelError::new(
        origin,
        Rule::ExplicitBinderInShape(word, slot.option()),
      ))
    } else {
      Ok(())
    }
  };

  match field.shape() {
    FieldShape::Map(shape) => {
      for &row in MapRow::ALL {
        let spec = field.families().map().row(row);
        if spec.enabled() != Some(true) {
          continue;
        }
        for &slot in map_slots(row) {
          let stated = match slot {
            SlotName::Key => shape.key(),
            SlotName::Value => shape.value(),
            SlotName::Member => unreachable!("a map has no member slot"),
          };
          check(
            ShapeTrait::Mapping,
            ShapeWord::Map,
            slot,
            stated,
            row.key(),
            spec.common().bounds(),
          )?;
        }
      }
    }
    FieldShape::Members(shape) => {
      for &row in SetRow::ALL {
        let spec = field.families().members().row(row);
        if spec.enabled() == Some(true) {
          for &slot in set_slots(row) {
            check(
              ShapeTrait::Set,
              ShapeWord::Members,
              slot,
              shape.member(),
              row.key(),
              spec.common().bounds(),
            )?;
          }
        }
      }
    }
    FieldShape::Plain | FieldShape::Option(_) | FieldShape::Vec(_) => {}
  }
  Ok(())
}

/// Which of the field's own associated types `stated` is, written exactly through the runtime's
/// path: `<F as vitrina::Mapping>::Value` or `vitrina::Value<F>`, with `F` the field's type, both
/// read in their canonical form. Any other spelling is an ordinary type: `F::Value`, an imported
/// `Value<F>`, another crate's `Mapping`, or a type of the user's that is called `Value`.
pub(crate) fn own_projection(
  stated: &Type,
  field: &Type,
  crate_path: &Path,
  shape: ShapeTrait,
) -> Option<&'static str> {
  let stated = canonical(stated);
  let field = canonical(field);
  let Type::Path(path) = &stated else {
    return None;
  };
  let segments = &path.path.segments;
  let last = segments.last()?;
  let item = shape
    .items()
    .iter()
    .copied()
    .find(|item| last.ident == item)?;
  let matched = match &path.qself {
    // `<F as vitrina::Mapping>::Value`: the trait names the crate's path, and it is the last of
    // the segments but one.
    Some(qself) => {
      let position = qself.position;
      last.arguments.is_none()
        && position >= 1
        && position + 1 == segments.len()
        && segments
          .iter()
          .nth(position - 1)
          .is_some_and(|tr| tr.ident == shape.name() && tr.arguments.is_none())
        && is_crate_path(&path.path, position - 1, crate_path)
        && *qself.ty == field
    }
    // `vitrina::Value<F>`.
    None => {
      is_crate_path(&path.path, segments.len() - 1, crate_path)
        && matches!(
          &last.arguments,
          PathArguments::AngleBracketed(arguments)
            if arguments.args.len() == 1
              && matches!(
                arguments.args.first(),
                Some(GenericArgument::Type(argument)) if *argument == field
              )
        )
    }
  };
  matched.then_some(item)
}

/// Whether the first `len` segments of `path`, with its leading `::` or without, are the crate's
/// path as configured.
fn is_crate_path(path: &Path, len: usize, crate_path: &Path) -> bool {
  path.leading_colon.is_some() == crate_path.leading_colon.is_some()
    && len == crate_path.segments.len()
    && path
      .segments
      .iter()
      .take(len)
      .zip(&crate_path.segments)
      .all(|(segment, root)| {
        segment.ident.unraw() == root.ident.unraw()
          && (segment.arguments.is_none()
            || matches!(&segment.arguments, PathArguments::AngleBracketed(args) if args.args.is_empty()))
          && root.arguments.is_none()
      })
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
  let generic = table_generics::mentions(ty, cx.item.generics);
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

    let slots: Vec<&Slot> = map_slots(row)
      .iter()
      .map(|slot| match slot {
        SlotName::Key => &key_slot,
        SlotName::Value => &value_slot,
        SlotName::Member => unreachable!("a map has no member slot"),
      })
      .collect();
    predicates.extend(sized_of(cx, &slots, common.bounds()));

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
  let generic = table_generics::mentions(ty, cx.item.generics);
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

    let slots: Vec<&Slot> = set_slots(row).iter().map(|_| &member_slot).collect();
    predicates.extend(sized_of(cx, &slots, common.bounds()));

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
