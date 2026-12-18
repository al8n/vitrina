//! The `map` and `members` tables: the rows of a field with either word.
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
//! lookup and `retain` hold them behind references and bound none. For stated types a row also
//! bounds the part that can be unsized of each nested element whose well-formedness requires
//! `Sized`, higher-ranked over its lifetimes, and the referents of explicit references, except
//! where the bound would let a bound lifetime escape.

use proc_macro2::{Ident, Span, TokenStream, TokenTree};
use quote::{ToTokens, quote};
use syn::{GenericArgument, Generics, Path, PathArguments, ReturnType, Type, ext::IdentExt};

use super::{
  FieldCx,
  lifetimes::may_hide_lifetime,
  method::Receiver,
  names::{Registry, method_ident, unraw},
  predicate_subject, push_unique_tokens,
  setters::{Built, finish, push_must_use},
};
use crate::{
  EntrySite, ModelError, Rule,
  model::{CommonOptions, FieldShape, GeneratedParam, MapRow, MapShape, SetRow, SetShape},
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
    let field = cx.ty();
    let alias = Ident::new(item.item(), Span::call_site());
    let projection = quote!(#c::#alias<#field>);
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
/// last must be `Sized`, which [`sized_part`] bounds through the part that can be unsized. rustc
/// refuses an unsized one even where the type is only borrowed, or inside a function pointer, and
/// `[T; 2]: Sized` does not bound `T`. A referent must outlive its reference when both can be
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
/// formed: [`sized_part`] bounds the part of it that can be unsized, and the walk bounds the
/// elements nested in it.
fn element(ty: &Type, scope: &Scope<'_>, out: &mut Vec<TokenStream>) {
  sized_part(ty, scope, out);
  well_formed(ty, scope, out);
}

/// Bounds `Sized` the part of `ty` that decides whether it is `Sized`. A tuple is `Sized` when its
/// last element is, so the bound goes on that element, recursively. A reference, a pointer, a
/// function pointer and an array always are, and need none: the walk bounds an array's element
/// where it nests. What remains, a path among them, can be unsized, and [`sized_bound`] bounds it
/// higher-ranked over its lifetimes. A part that names a lifetime a binder around it binds, or one
/// that may hide such a lifetime in a path in a signature, is not bounded outside that binder.
fn sized_part(ty: &Type, scope: &Scope<'_>, out: &mut Vec<TokenStream>) {
  match ty {
    Type::Group(group) => sized_part(&group.elem, scope, out),
    Type::Paren(paren) => sized_part(&paren.elem, scope, out),
    Type::Tuple(tuple) => {
      if let Some(last) = tuple.elems.last() {
        sized_part(last, scope, out);
      }
    }
    Type::Reference(_) | Type::Ptr(_) | Type::FnPtr(_) | Type::Array(_) | Type::Never(_) => {}
    _ => {
      if !escapes_scope(ty, scope) {
        push_unique_tokens(out, sized_bound(ty, scope.generics));
      }
    }
  }
}

/// `ty: Sized`, higher-ranked over each lifetime `ty` names, `'static` included, one binder per
/// occurrence: both `W<'a, 'b, T>` and `W<'a, 'a, T>` give
/// `for<'__vitrina_0, '__vitrina_1> W<'__vitrina_0, '__vitrina_1, T>: Sized`. Whether a type is
/// `Sized` never depends on a lifetime, and two bounds that differ only in one, as two elements
/// `W<'a, T>` and `W<'b, T>` would write, leave the trait solver unable to choose (E0282), so
/// every such variant writes this one bound. A lifetime that a binder inside `ty` binds, `'_`, and
/// one in a macro's tokens or an expression keep their names, and so does every lifetime of an
/// associated type, `<P as Tr<'a>>::Out` or `P::Out<'a>`: over a binder it would ask for the trait
/// at every lifetime, which an impl for `Tr<'static>` alone, or a caller that knows only
/// `P: Tr<'a>`, cannot give.
fn sized_bound(ty: &Type, generics: &Generics) -> TokenStream {
  let mut ty = ty.clone();
  let mut fresh = Vec::new();
  Quantifier {
    generics,
    fresh: &mut fresh,
  }
  .ty(&mut ty, &[]);
  let subject = predicate_subject(&ty);
  if fresh.is_empty() {
    quote!(#subject: ::core::marker::Sized)
  } else {
    quote!(for<#(#fresh),*> #subject: ::core::marker::Sized)
  }
}

/// Renames to a fresh lifetime each lifetime of a type that is not `'_`, that no binder inside the
/// type binds, and that no associated type holds.
struct Quantifier<'a> {
  generics: &'a Generics,
  fresh: &'a mut Vec<syn::Lifetime>,
}

impl Quantifier<'_> {
  fn ty(&mut self, ty: &mut Type, bound: &[Ident]) {
    match ty {
      Type::Array(array) => self.ty(&mut array.elem, bound),
      Type::Group(group) => self.ty(&mut group.elem, bound),
      Type::Paren(paren) => self.ty(&mut paren.elem, bound),
      Type::Ptr(ptr) => self.ty(&mut ptr.elem, bound),
      Type::Slice(slice) => self.ty(&mut slice.elem, bound),
      Type::Reference(reference) => {
        if let Some(lifetime) = &mut reference.lifetime {
          self.rename(lifetime, bound);
        }
        self.ty(&mut reference.elem, bound);
      }
      Type::Tuple(tuple) => {
        for elem in &mut tuple.elems {
          self.ty(elem, bound);
        }
      }
      Type::Path(path) => {
        if !is_associated(path, self.generics) {
          self.path(&mut path.path, bound);
        }
      }
      Type::FnPtr(fn_ptr) => {
        let inner = binder_scope(bound, fn_ptr.lifetimes.as_ref());
        for input in &mut fn_ptr.inputs {
          self.ty(&mut input.ty, &inner);
        }
        if let ReturnType::Type(_, output) = &mut fn_ptr.output {
          self.ty(output, &inner);
        }
      }
      Type::ImplTrait(impl_trait) => self.bounds(&mut impl_trait.bounds, bound),
      Type::TraitObject(object) => self.bounds(&mut object.bounds, bound),
      _ => {}
    }
  }

  /// A path's type and lifetime arguments, associated types' bindings and `Fn(…)` sugar.
  fn path(&mut self, path: &mut Path, bound: &[Ident]) {
    for segment in &mut path.segments {
      match &mut segment.arguments {
        PathArguments::AngleBracketed(arguments) => self.arguments(arguments, bound),
        PathArguments::Parenthesized(arguments) => {
          for input in &mut arguments.inputs {
            self.ty(&mut input.ty, bound);
          }
          if let ReturnType::Type(_, output) = &mut arguments.output {
            self.ty(output, bound);
          }
        }
        PathArguments::None => {}
      }
    }
  }

  /// A list of generic arguments, `<…>`. A const argument is an expression.
  fn arguments(&mut self, arguments: &mut syn::AngleBracketedGenericArguments, bound: &[Ident]) {
    for argument in &mut arguments.args {
      match argument {
        GenericArgument::Lifetime(lifetime) => self.rename(lifetime, bound),
        GenericArgument::Type(ty) => self.ty(ty, bound),
        GenericArgument::AssocType(assoc) => {
          if let Some(generics) = &mut assoc.generics {
            self.arguments(generics, bound);
          }
          self.ty(&mut assoc.ty, bound);
        }
        GenericArgument::Constraint(constraint) => {
          if let Some(generics) = &mut constraint.generics {
            self.arguments(generics, bound);
          }
          self.bounds(&mut constraint.bounds, bound);
        }
        _ => {}
      }
    }
  }

  /// The bounds of a trait object, an `impl Trait` or an associated type, each trait bound with
  /// its own `for<…>` binder.
  fn bounds<P>(
    &mut self,
    bounds: &mut syn::punctuated::Punctuated<syn::TypeParamBound, P>,
    bound: &[Ident],
  ) {
    for item in bounds.iter_mut() {
      match item {
        syn::TypeParamBound::Trait(item) => {
          let inner = binder_scope(bound, item.lifetimes.as_ref());
          self.path(&mut item.path, &inner);
        }
        syn::TypeParamBound::Lifetime(lifetime) => self.rename(lifetime, bound),
        _ => {}
      }
    }
  }

  /// Renames `lifetime` to the next fresh lifetime, unless it is `'_` or `bound` binds it.
  fn rename(&mut self, lifetime: &mut syn::Lifetime, bound: &[Ident]) {
    if lifetime.ident == "_" || bound.contains(&lifetime.ident.unraw()) {
      return;
    }
    let name = syn::Lifetime::new(
      &format!("'__vitrina_{}", self.fresh.len()),
      Span::call_site(),
    );
    *lifetime = name.clone();
    self.fresh.push(name);
  }
}

/// Whether `path` is an associated type: a qualified path, `<X as Tr>::Out`, or one that starts at
/// a type parameter of the item or at `Self` and goes on, `P::Out<'a>`.
fn is_associated(path: &syn::TypePath, generics: &Generics) -> bool {
  path.qself.is_some()
    || (path.path.leading_colon.is_none()
      && path.path.segments.len() >= 2
      && path.path.segments.first().is_some_and(|first| {
        first.ident == "Self"
          || generics
            .type_params()
            .any(|param| unraw(&param.ident) == unraw(&first.ident))
      }))
}

/// `bound` with the lifetimes of `binder`.
fn binder_scope(bound: &[Ident], binder: Option<&syn::BoundLifetimes>) -> Vec<Ident> {
  let mut inner = bound.to_vec();
  if let Some(binder) = binder {
    for param in &binder.lifetimes {
      if let syn::GenericParam::Lifetime(param) = param {
        inner.push(param.lifetime.ident.unraw());
      }
    }
  }
  inner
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
  let generic = cx.field.names_item_param(cx.item.generics);
  let item = Ident::new(GeneratedParam::Item.name(), Span::call_site());
  let singular = shape.singular().map(unraw);

  let member_slot = Slot::new(cx, shape.member(), SlotName::Member);
  let member = &member_slot.ty;

  let set = generic.then(|| quote!(#subject: #c::Set));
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
