//! How Rust's lifetime elision reads a type: which lifetimes of a parameter it counts, and where
//! an elided lifetime sits, for the signatures the emitters spell out.

use proc_macro2::Ident;
use syn::{
  GenericArgument, GenericParam, Generics, Lifetime, Path, PathArguments, ReturnType, Token, Type,
  TypeParamBound, ext::IdentExt, punctuated::Punctuated,
};

/// The lifetimes of a type that Rust's elision counts: each named one once, and each elided one,
/// `&T` or `'_`, on its own. Rust counts none inside a function pointer, an `Fn(…)` bound or an
/// `impl Trait`, nor one that a `for<…>` binder introduces, while a free lifetime inside a
/// `for<…>` bound counts. `'r#a` is `'a`, and each is kept as written. A lifetime hidden in a
/// path, `Error` for `Error<'a>`, cannot be seen in the tokens, and is not counted here.
#[derive(Default)]
pub(super) struct Elision {
  named: Vec<Lifetime>,
  pub(super) elided: usize,
}

/// The one lifetime of a type that has exactly one.
pub(super) enum Single<'a> {
  Named(&'a Lifetime),
  Elided,
}

impl Elision {
  pub(super) fn of(ty: &Type) -> Self {
    let mut this = Self::default();
    let mut ty = ty.clone();
    walk_lifetimes(&mut ty, &mut |slot| {
      let lifetime = match slot {
        Slot::Reference(lifetime) => lifetime.clone(),
        Slot::Lifetime(lifetime) => Some(lifetime.clone()),
      };
      match lifetime.filter(|lifetime| lifetime.ident != "_") {
        Some(lifetime) => {
          if !this.named.iter().any(|seen| same(seen, &lifetime)) {
            this.named.push(lifetime);
          }
        }
        None => this.elided += 1,
      }
    });
    this
  }

  pub(super) fn is_empty(&self) -> bool {
    self.named.is_empty() && self.elided == 0
  }

  pub(super) fn single(&self) -> Option<Single<'_>> {
    match (self.named.as_slice(), self.elided) {
      ([lifetime], 0) => Some(Single::Named(lifetime)),
      ([], 1) => Some(Single::Elided),
      _ => None,
    }
  }
}

/// Whether two lifetimes are one: `'r#a` is `'a`.
pub(super) fn same(a: &Lifetime, b: &Lifetime) -> bool {
  a.ident.unraw() == b.ident.unraw()
}

/// A place in a type that holds a lifetime: a reference's, which may be elided, or a named one,
/// which may be `'_`.
pub(super) enum Slot<'a> {
  Reference(&'a mut Option<Lifetime>),
  Lifetime(&'a mut Lifetime),
}

/// Calls `f` on each place of `ty` whose lifetime Rust's elision reads, as [`Elision`] describes.
pub(super) fn walk_lifetimes(ty: &mut Type, f: &mut dyn FnMut(Slot<'_>)) {
  Walk {
    binders: Vec::new(),
    f,
  }
  .ty(ty);
}

/// `ty` with `lifetime` written in each of its elided lifetimes that Rust's elision reads.
pub(super) fn fill_elided(ty: &Type, lifetime: &Lifetime) -> Type {
  let mut ty = ty.clone();
  walk_lifetimes(&mut ty, &mut |slot| match slot {
    Slot::Reference(elided) => {
      if elided.as_ref().is_none_or(|lt| lt.ident == "_") {
        *elided = Some(lifetime.clone());
      }
    }
    Slot::Lifetime(elided) => {
      if elided.ident == "_" {
        *elided = lifetime.clone();
      }
    }
  });
  ty
}

/// The walk of [`walk_lifetimes`], with the lifetimes the enclosing `for<…>` binders introduce,
/// unrawed.
struct Walk<'f> {
  binders: Vec<Ident>,
  f: &'f mut dyn for<'s> FnMut(Slot<'s>),
}

impl Walk<'_> {
  /// Whether `lifetime` is not one an enclosing binder introduces, `'r#b` being `'b`.
  fn free(&self, lifetime: &Lifetime) -> bool {
    !self.binders.contains(&lifetime.ident.unraw())
  }

  fn ty(&mut self, ty: &mut Type) {
    match ty {
      Type::Reference(reference) => {
        if reference
          .lifetime
          .as_ref()
          .is_none_or(|lifetime| self.free(lifetime))
        {
          (self.f)(Slot::Reference(&mut reference.lifetime));
        }
        self.ty(&mut reference.elem);
      }
      Type::Path(path) => {
        if let Some(qself) = &mut path.qself {
          self.ty(&mut qself.ty);
        }
        self.path(&mut path.path);
      }
      Type::TraitObject(object) => self.bounds(&mut object.bounds),
      Type::Array(array) => self.ty(&mut array.elem),
      Type::Group(group) => self.ty(&mut group.elem),
      Type::Paren(paren) => self.ty(&mut paren.elem),
      Type::Ptr(ptr) => self.ty(&mut ptr.elem),
      Type::Slice(slice) => self.ty(&mut slice.elem),
      Type::Tuple(tuple) => {
        for elem in &mut tuple.elems {
          self.ty(elem);
        }
      }
      // A function pointer or an `impl Trait` binds its own lifetimes, and a macro cannot be read.
      _ => {}
    }
  }

  fn path(&mut self, path: &mut Path) {
    for segment in &mut path.segments {
      // `Fn(&T) -> &U` binds its own lifetimes.
      let PathArguments::AngleBracketed(arguments) = &mut segment.arguments else {
        continue;
      };
      for argument in &mut arguments.args {
        match argument {
          GenericArgument::Lifetime(lifetime) => {
            if self.free(lifetime) {
              (self.f)(Slot::Lifetime(lifetime));
            }
          }
          GenericArgument::Type(ty) => self.ty(ty),
          GenericArgument::AssocType(assoc) => self.ty(&mut assoc.ty),
          GenericArgument::Constraint(constraint) => self.bounds(&mut constraint.bounds),
          _ => {}
        }
      }
    }
  }

  fn bounds(&mut self, bounds: &mut Punctuated<TypeParamBound, Token![+]>) {
    for bound in bounds {
      match bound {
        TypeParamBound::Trait(bound) => {
          let depth = self.binders.len();
          if let Some(binder) = &bound.lifetimes {
            self
              .binders
              .extend(binder.lifetimes.iter().filter_map(|param| match param {
                GenericParam::Lifetime(param) => Some(param.lifetime.ident.unraw()),
                _ => None,
              }));
          }
          self.path(&mut bound.path);
          self.binders.truncate(depth);
        }
        TypeParamBound::Lifetime(lifetime) if self.free(lifetime) => {
          (self.f)(Slot::Lifetime(lifetime));
        }
        _ => {}
      }
    }
  }
}

/// Whether `ty` contains a type path or macro that may hide an elided lifetime (`Input` for
/// `Input<'a>`, or an unqualified primitive name shadowed by `type bool<'a> = &'a str`), which
/// token-level [`Elision`] cannot see.
///
/// An associated-type segment (`<T as Tr>::Assoc` or `T::Assoc`) cannot omit a GAT lifetime
/// parameter in Rust (E0107), so only its generic arguments (and, for a qualified path, the trait
/// segment before `::Assoc`) can hide an elided lifetime.
pub(super) fn may_hide_lifetime(ty: &Type, generics: &Generics) -> bool {
  match ty {
    Type::Macro(_) => true,
    Type::Path(path) => {
      if let Some(qself) = &path.qself {
        if may_hide_lifetime(&qself.ty, generics) {
          return true;
        }
        let trait_end = qself.position;
        for (idx, seg) in path.path.segments.iter().enumerate() {
          let is_trait_seg = trait_end > 0 && idx + 1 == trait_end;
          if segment_may_hide_lifetime(seg, is_trait_seg, generics) {
            return true;
          }
        }
        return false;
      }
      if path.path.leading_colon.is_none() {
        if let Some(first) = path.path.segments.first() {
          if matches!(first.arguments, PathArguments::None) {
            let raw = first.ident.unraw();
            let is_self_or_param =
              first.ident == "Self" || generics.type_params().any(|p| p.ident.unraw() == raw);
            if is_self_or_param {
              return path
                .path
                .segments
                .iter()
                .skip(1)
                .any(|seg| segment_may_hide_lifetime(seg, false, generics));
            }
          }
        }
      }
      let len = path.path.segments.len();
      path
        .path
        .segments
        .iter()
        .enumerate()
        .any(|(idx, seg)| segment_may_hide_lifetime(seg, idx + 1 == len, generics))
    }
    Type::Reference(r) => may_hide_lifetime(&r.elem, generics),
    Type::Array(a) => may_hide_lifetime(&a.elem, generics),
    Type::Group(g) => may_hide_lifetime(&g.elem, generics),
    Type::Paren(p) => may_hide_lifetime(&p.elem, generics),
    Type::Ptr(p) => may_hide_lifetime(&p.elem, generics),
    Type::Slice(s) => may_hide_lifetime(&s.elem, generics),
    Type::Tuple(t) => t.elems.iter().any(|e| may_hide_lifetime(e, generics)),
    Type::TraitObject(o) => o
      .bounds
      .iter()
      .any(|b| bound_may_hide_lifetime(b, generics)),
    _ => false,
  }
}

fn segment_may_hide_lifetime(
  seg: &syn::PathSegment,
  can_elide_own_lifetime: bool,
  generics: &Generics,
) -> bool {
  match &seg.arguments {
    PathArguments::None => can_elide_own_lifetime,
    PathArguments::AngleBracketed(args) => {
      let has_lt = args
        .args
        .iter()
        .any(|a| matches!(a, GenericArgument::Lifetime(_)));
      if can_elide_own_lifetime && !has_lt {
        return true;
      }
      args.args.iter().any(|arg| match arg {
        GenericArgument::Type(t) => may_hide_lifetime(t, generics),
        GenericArgument::AssocType(a) => may_hide_lifetime(&a.ty, generics),
        GenericArgument::Constraint(c) => c
          .bounds
          .iter()
          .any(|b| bound_may_hide_lifetime(b, generics)),
        _ => false,
      })
    }
    // `Fn(&T) -> &U` binds its own lifetimes.
    PathArguments::Parenthesized(_) => false,
  }
}

/// Whether `ty` contains a type macro (`foo!()`), whose expansion could hold `impl Trait`.
pub(super) fn holds_type_macro(ty: &Type) -> bool {
  match ty {
    Type::Macro(_) => true,
    Type::Array(a) => holds_type_macro(&a.elem),
    Type::Group(g) => holds_type_macro(&g.elem),
    Type::Paren(p) => holds_type_macro(&p.elem),
    Type::Ptr(p) => holds_type_macro(&p.elem),
    Type::Reference(r) => holds_type_macro(&r.elem),
    Type::Slice(s) => holds_type_macro(&s.elem),
    Type::Tuple(t) => t.elems.iter().any(holds_type_macro),
    Type::Path(p) => {
      p.qself.as_ref().is_some_and(|q| holds_type_macro(&q.ty)) || path_holds_type_macro(&p.path)
    }
    Type::TraitObject(o) => o.bounds.iter().any(bound_holds_type_macro),
    Type::ImplTrait(i) => i.bounds.iter().any(bound_holds_type_macro),
    Type::BareFn(f) => {
      f.inputs.iter().any(|arg| holds_type_macro(&arg.ty))
        || matches!(&f.output, ReturnType::Type(_, out) if holds_type_macro(out))
    }
    _ => false,
  }
}

fn path_holds_type_macro(path: &Path) -> bool {
  path.segments.iter().any(|seg| match &seg.arguments {
    PathArguments::None => false,
    PathArguments::AngleBracketed(args) => args.args.iter().any(|arg| match arg {
      GenericArgument::Type(t) => holds_type_macro(t),
      GenericArgument::AssocType(a) => holds_type_macro(&a.ty),
      GenericArgument::Constraint(c) => c.bounds.iter().any(bound_holds_type_macro),
      _ => false,
    }),
    PathArguments::Parenthesized(args) => {
      args.inputs.iter().any(|arg| holds_type_macro(&arg.ty))
        || matches!(&args.output, ReturnType::Type(_, out) if holds_type_macro(out))
    }
  })
}

fn bound_holds_type_macro(bound: &TypeParamBound) -> bool {
  matches!(bound, TypeParamBound::Trait(tb) if path_holds_type_macro(&tb.path))
}

fn bound_may_hide_lifetime(bound: &TypeParamBound, generics: &Generics) -> bool {
  match bound {
    TypeParamBound::Trait(tb) => {
      tb.lifetimes.is_none()
        && tb
          .path
          .segments
          .last()
          .is_some_and(|last| match &last.arguments {
            PathArguments::Parenthesized(_) => false,
            PathArguments::None => true,
            PathArguments::AngleBracketed(args) => {
              !args
                .args
                .iter()
                .any(|a| matches!(a, GenericArgument::Lifetime(_)))
                || args.args.iter().any(|a| match a {
                  GenericArgument::Type(t) => may_hide_lifetime(t, generics),
                  GenericArgument::AssocType(at) => may_hide_lifetime(&at.ty, generics),
                  GenericArgument::Constraint(c) => c
                    .bounds
                    .iter()
                    .any(|b| bound_may_hide_lifetime(b, generics)),
                  _ => false,
                })
            }
          })
    }
    _ => false,
  }
}
