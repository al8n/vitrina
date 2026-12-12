//! How Rust's lifetime elision reads a type: which lifetimes of a parameter it counts, and where
//! an elided lifetime sits, for the signatures the emitters spell out.

use proc_macro2::Ident;
use syn::{
  AngleBracketedGenericArguments, GenericArgument, GenericParam, Generics, Lifetime, Path,
  PathArguments, PathSegment, ReturnType, Token, Type, TypeParamBound, WherePredicate,
  ext::IdentExt, punctuated::Punctuated,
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
      self.angle_args(arguments);
    }
  }

  fn angle_args(&mut self, arguments: &mut AngleBracketedGenericArguments) {
    for argument in &mut arguments.args {
      match argument {
        GenericArgument::Lifetime(lifetime) => {
          if self.free(lifetime) {
            (self.f)(Slot::Lifetime(lifetime));
          }
        }
        GenericArgument::Type(ty) => self.ty(ty),
        GenericArgument::AssocType(assoc) => {
          if let Some(generics) = &mut assoc.generics {
            self.angle_args(generics);
          }
          self.ty(&mut assoc.ty);
        }
        GenericArgument::Constraint(constraint) => {
          if let Some(generics) = &mut constraint.generics {
            self.angle_args(generics);
          }
          self.bounds(&mut constraint.bounds);
        }
        _ => {}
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

/// Type and trait paths syntactically established as taking zero lifetime parameters in the item's
/// scope (via the item's generics, method `where` bounds, or active field types, where Rust
/// rejects omitted path lifetimes with E0106 outside `fn(…)` and `Fn(…)`).
#[derive(Default)]
struct KnownLifetimeFree {
  paths: Vec<(bool, Vec<Ident>)>,
}

impl KnownLifetimeFree {
  fn from_scope(generics: &Generics, extra_bounds: &[WherePredicate], field_tys: &[&Type]) -> Self {
    let mut this = Self::default();
    for param in &generics.params {
      match param {
        GenericParam::Type(tp) if super::existence_predicates(&[&tp.attrs]).is_empty() => {
          for bound in &tp.bounds {
            this.collect_bound(bound, generics);
          }
          if let Some((_, default)) = &tp.default {
            this.collect_ty(default, generics);
          }
        }
        GenericParam::Const(cp) if super::existence_predicates(&[&cp.attrs]).is_empty() => {
          this.collect_ty(&cp.ty, generics);
        }
        _ => {}
      }
    }
    if let Some(clause) = &generics.where_clause {
      for pred in &clause.predicates {
        this.collect_predicate(pred, generics);
      }
    }
    for pred in extra_bounds {
      this.collect_predicate(pred, generics);
    }
    for ty in field_tys {
      this.collect_ty(ty, generics);
    }
    this
  }

  fn record(&mut self, leading_colon: bool, segments: &[Ident]) {
    if !segments.is_empty()
      && !self
        .paths
        .iter()
        .any(|(lc, segs)| *lc == leading_colon && segs.as_slice() == segments)
    {
      self.paths.push((leading_colon, segments.to_vec()));
    }
  }

  fn contains_prefix(
    &self,
    leading_colon: bool,
    segments: &Punctuated<PathSegment, Token![::]>,
    take: usize,
  ) -> bool {
    self.paths.iter().any(|(lc, segs)| {
      *lc == leading_colon
        && segs.len() == take
        && segs
          .iter()
          .zip(segments.iter().take(take))
          .all(|(known, seg)| *known == seg.ident.unraw())
    })
  }

  fn collect_predicate(&mut self, pred: &WherePredicate, generics: &Generics) {
    if let WherePredicate::Type(pt) = pred {
      self.collect_ty(&pt.bounded_ty, generics);
      for bound in &pt.bounds {
        self.collect_bound(bound, generics);
      }
    }
  }

  fn collect_ty(&mut self, ty: &Type, generics: &Generics) {
    match ty {
      Type::Array(a) => self.collect_ty(&a.elem, generics),
      Type::Group(g) => self.collect_ty(&g.elem, generics),
      Type::Paren(p) => self.collect_ty(&p.elem, generics),
      Type::Ptr(p) => self.collect_ty(&p.elem, generics),
      Type::Reference(r) => self.collect_ty(&r.elem, generics),
      Type::Slice(s) => self.collect_ty(&s.elem, generics),
      Type::Tuple(t) => {
        for elem in &t.elems {
          self.collect_ty(elem, generics);
        }
      }
      Type::TraitObject(o) => {
        for bound in &o.bounds {
          self.collect_bound(bound, generics);
        }
      }
      Type::ImplTrait(i) => {
        for bound in &i.bounds {
          self.collect_bound(bound, generics);
        }
      }
      Type::Path(path) => {
        if let Some(qself) = &path.qself {
          self.collect_ty(&qself.ty, generics);
          if qself.position > 0 {
            if let Some(trait_last) = path.path.segments.iter().nth(qself.position - 1) {
              if !segment_takes_lifetime_or_parens(trait_last) {
                let idents: Vec<Ident> = path
                  .path
                  .segments
                  .iter()
                  .take(qself.position)
                  .map(|seg| seg.ident.unraw())
                  .collect();
                self.record(path.path.leading_colon.is_some(), &idents);
              }
            }
          }
        } else if !starts_at_self_or_param(&path.path, generics)
          && !shares_const_param_name(&path.path, generics)
        {
          if let Some(last) = path.path.segments.last() {
            if !segment_takes_lifetime_or_parens(last) {
              let idents: Vec<Ident> = path
                .path
                .segments
                .iter()
                .map(|seg| seg.ident.unraw())
                .collect();
              self.record(path.path.leading_colon.is_some(), &idents);
            }
          }
        }
        for seg in &path.path.segments {
          self.collect_segment_args(seg, generics);
        }
      }
      // `fn(…) -> …` binds its own lifetimes, and a macro's expansion cannot be inspected.
      _ => {}
    }
  }

  fn collect_bound(&mut self, bound: &TypeParamBound, generics: &Generics) {
    if let TypeParamBound::Trait(tb) = bound {
      if let Some(last) = tb.path.segments.last() {
        if !segment_takes_lifetime_or_parens(last) {
          let idents: Vec<Ident> = tb
            .path
            .segments
            .iter()
            .map(|seg| seg.ident.unraw())
            .collect();
          self.record(tb.path.leading_colon.is_some(), &idents);
        }
      }
      for seg in &tb.path.segments {
        self.collect_segment_args(seg, generics);
      }
    }
  }

  fn collect_segment_args(&mut self, seg: &PathSegment, generics: &Generics) {
    if let PathArguments::AngleBracketed(args) = &seg.arguments {
      self.collect_angle_args(args, generics);
    }
  }

  fn collect_angle_args(&mut self, args: &AngleBracketedGenericArguments, generics: &Generics) {
    for arg in &args.args {
      match arg {
        GenericArgument::Type(t) => self.collect_ty(t, generics),
        GenericArgument::AssocType(a) => {
          if let Some(g) = &a.generics {
            self.collect_angle_args(g, generics);
          }
          self.collect_ty(&a.ty, generics);
        }
        GenericArgument::Constraint(c) => {
          if let Some(g) = &c.generics {
            self.collect_angle_args(g, generics);
          }
          for bound in &c.bounds {
            self.collect_bound(bound, generics);
          }
        }
        _ => {}
      }
    }
  }
}

fn segment_takes_lifetime_or_parens(seg: &PathSegment) -> bool {
  match &seg.arguments {
    PathArguments::None => false,
    PathArguments::AngleBracketed(args) => args
      .args
      .iter()
      .any(|a| matches!(a, GenericArgument::Lifetime(_))),
    PathArguments::Parenthesized(_) => true,
  }
}

fn starts_at_self_or_param(path: &Path, generics: &Generics) -> bool {
  path.leading_colon.is_none()
    && path.segments.first().is_some_and(|first| {
      matches!(first.arguments, PathArguments::None) && {
        let raw = first.ident.unraw();
        first.ident == "Self" || generics.type_params().any(|p| p.ident.unraw() == raw)
      }
    })
}

fn shares_const_param_name(path: &Path, generics: &Generics) -> bool {
  path.leading_colon.is_none()
    && path.segments.len() == 1
    && path.segments.first().is_some_and(|first| {
      matches!(first.arguments, PathArguments::None) && {
        let raw = first.ident.unraw();
        generics.const_params().any(|p| p.ident.unraw() == raw)
      }
    })
}

fn is_primitive_name(name: &str) -> bool {
  matches!(
    name,
    "bool"
      | "char"
      | "str"
      | "u8"
      | "u16"
      | "u32"
      | "u64"
      | "u128"
      | "usize"
      | "i8"
      | "i16"
      | "i32"
      | "i64"
      | "i128"
      | "isize"
      | "f32"
      | "f64"
  )
}

fn is_unqualified_primitive(path: &Path) -> bool {
  path.leading_colon.is_none()
    && path.segments.len() == 1
    && path.segments.first().is_some_and(|first| {
      matches!(first.arguments, PathArguments::None)
        && is_primitive_name(first.ident.unraw().to_string().as_str())
    })
}

fn is_qualified_primitive(path: &Path) -> bool {
  if path.leading_colon.is_none() || path.segments.len() != 3 {
    return false;
  }
  let mut iter = path.segments.iter();
  let (Some(root), Some(prim_mod), Some(prim)) = (iter.next(), iter.next(), iter.next()) else {
    return false;
  };
  if !matches!(root.arguments, PathArguments::None)
    || !matches!(prim_mod.arguments, PathArguments::None)
    || !matches!(prim.arguments, PathArguments::None)
  {
    return false;
  }
  let root_str = root.ident.unraw().to_string();
  let mod_str = prim_mod.ident.unraw().to_string();
  let prim_str = prim.ident.unraw().to_string();
  matches!(root_str.as_str(), "core" | "std")
    && mod_str == "primitive"
    && is_primitive_name(prim_str.as_str())
}

#[derive(Clone, Copy)]
enum HideMode {
  Strict,
  AliasArgsOnly,
}

/// Whether `ty` contains a type path or macro that may hide an elided lifetime (`Input` for
/// `Input<'a>`, or an unqualified primitive name shadowed by `type bool<'a> = &'a str`), which
/// token-level [`Elision`] cannot see.
///
/// An associated-type segment (`<T as Tr>::Assoc` or `T::Assoc`) cannot omit a GAT lifetime
/// parameter in Rust (E0107), so only its generic arguments (and, for a qualified path, the trait
/// segment before `::Assoc`) can hide an elided lifetime.
pub(super) fn may_hide_lifetime(ty: &Type, generics: &Generics) -> bool {
  may_hide_lifetime_with(
    ty,
    generics,
    &KnownLifetimeFree::default(),
    HideMode::Strict,
  )
}

/// Like [`may_hide_lifetime`], discounting trait and type paths already established as taking zero
/// lifetime parameters in the enclosing item or method scope.
pub(super) fn input_may_hide_lifetime(
  ty: &Type,
  generics: &Generics,
  extra_bounds: &[WherePredicate],
  field_tys: &[&Type],
) -> bool {
  let known = KnownLifetimeFree::from_scope(generics, extra_bounds, field_tys);
  may_hide_lifetime_with(ty, generics, &known, HideMode::Strict)
}

/// Whether `ty` contains an unknown non-primitive, non-const-param path in a non-trait position (a
/// type argument, `qself.ty`, or a trait-object bound) that could resolve to a multi-lifetime or
/// single-lifetime borrowing type alias (`Pair<'a, 'b>`, `Input<'a>`).
pub(super) fn input_alias_arg_may_hide_lifetime(
  ty: &Type,
  generics: &Generics,
  extra_bounds: &[WherePredicate],
  field_tys: &[&Type],
) -> bool {
  let known = KnownLifetimeFree::from_scope(generics, extra_bounds, field_tys);
  may_hide_lifetime_with(ty, generics, &known, HideMode::AliasArgsOnly)
}

fn may_hide_lifetime_with(
  ty: &Type,
  generics: &Generics,
  known: &KnownLifetimeFree,
  mode: HideMode,
) -> bool {
  match ty {
    Type::Macro(_) => true,
    Type::Path(path) => {
      if let Some(qself) = &path.qself {
        if may_hide_lifetime_with(&qself.ty, generics, known, mode) {
          return true;
        }
        let trait_end = qself.position;
        let trait_is_free = matches!(mode, HideMode::AliasArgsOnly)
          || (trait_end > 0
            && known.contains_prefix(
              path.path.leading_colon.is_some(),
              &path.path.segments,
              trait_end,
            ));
        for (idx, seg) in path.path.segments.iter().enumerate() {
          let is_trait_seg = trait_end > 0 && idx + 1 == trait_end;
          if segment_may_hide_lifetime(seg, is_trait_seg && !trait_is_free, generics, known, mode) {
            return true;
          }
        }
        return false;
      }
      if is_qualified_primitive(&path.path) {
        return false;
      }
      if matches!(mode, HideMode::AliasArgsOnly)
        && (is_unqualified_primitive(&path.path) || shares_const_param_name(&path.path, generics))
      {
        return false;
      }
      if starts_at_self_or_param(&path.path, generics) {
        return path
          .path
          .segments
          .iter()
          .skip(1)
          .any(|seg| segment_may_hide_lifetime(seg, false, generics, known, mode));
      }
      let len = path.path.segments.len();
      let path_is_free =
        known.contains_prefix(path.path.leading_colon.is_some(), &path.path.segments, len);
      path.path.segments.iter().enumerate().any(|(idx, seg)| {
        segment_may_hide_lifetime(seg, idx + 1 == len && !path_is_free, generics, known, mode)
      })
    }
    Type::Reference(r) => may_hide_lifetime_with(&r.elem, generics, known, mode),
    Type::Array(a) => may_hide_lifetime_with(&a.elem, generics, known, mode),
    Type::Group(g) => may_hide_lifetime_with(&g.elem, generics, known, mode),
    Type::Paren(p) => may_hide_lifetime_with(&p.elem, generics, known, mode),
    Type::Ptr(p) => may_hide_lifetime_with(&p.elem, generics, known, mode),
    Type::Slice(s) => may_hide_lifetime_with(&s.elem, generics, known, mode),
    Type::Tuple(t) => t
      .elems
      .iter()
      .any(|e| may_hide_lifetime_with(e, generics, known, mode)),
    Type::TraitObject(o) => o
      .bounds
      .iter()
      .any(|b| bound_may_hide_lifetime(b, generics, known, mode)),
    _ => false,
  }
}

fn segment_may_hide_lifetime(
  seg: &PathSegment,
  can_elide_own_lifetime: bool,
  generics: &Generics,
  known: &KnownLifetimeFree,
  mode: HideMode,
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
      angle_args_may_hide_lifetime(args, generics, known, mode)
    }
    // `Fn(&T) -> &U` binds its own lifetimes.
    PathArguments::Parenthesized(_) => false,
  }
}

fn angle_args_may_hide_lifetime(
  args: &AngleBracketedGenericArguments,
  generics: &Generics,
  known: &KnownLifetimeFree,
  mode: HideMode,
) -> bool {
  args.args.iter().any(|arg| match arg {
    GenericArgument::Type(t) => may_hide_lifetime_with(t, generics, known, mode),
    GenericArgument::AssocType(a) => {
      a.generics
        .as_ref()
        .is_some_and(|g| angle_args_may_hide_lifetime(g, generics, known, mode))
        || may_hide_lifetime_with(&a.ty, generics, known, mode)
    }
    GenericArgument::Constraint(c) => {
      c.generics
        .as_ref()
        .is_some_and(|g| angle_args_may_hide_lifetime(g, generics, known, mode))
        || c
          .bounds
          .iter()
          .any(|b| bound_may_hide_lifetime(b, generics, known, mode))
    }
    _ => false,
  })
}

/// Whether `ty` contains a type macro (`foo!()`), whose expansion could hold `impl Trait` or an
/// elided lifetime.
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
    Type::FnPtr(f) => {
      f.inputs.iter().any(|arg| holds_type_macro(&arg.ty)) || return_holds_type_macro(&f.output)
    }
    _ => false,
  }
}

fn return_holds_type_macro(output: &ReturnType) -> bool {
  match output {
    ReturnType::Default => false,
    ReturnType::Type(_, out) => holds_type_macro(out),
  }
}

fn path_holds_type_macro(path: &Path) -> bool {
  path.segments.iter().any(|seg| match &seg.arguments {
    PathArguments::None => false,
    PathArguments::AngleBracketed(args) => angle_holds_type_macro(args),
    PathArguments::Parenthesized(args) => {
      args.inputs.iter().any(|arg| holds_type_macro(&arg.ty))
        || return_holds_type_macro(&args.output)
    }
  })
}

fn angle_holds_type_macro(args: &AngleBracketedGenericArguments) -> bool {
  args.args.iter().any(|arg| match arg {
    GenericArgument::Type(t) => holds_type_macro(t),
    GenericArgument::AssocType(a) => {
      a.generics.as_ref().is_some_and(angle_holds_type_macro) || holds_type_macro(&a.ty)
    }
    GenericArgument::Constraint(c) => {
      c.generics.as_ref().is_some_and(angle_holds_type_macro)
        || c.bounds.iter().any(bound_holds_type_macro)
    }
    _ => false,
  })
}

fn bound_holds_type_macro(bound: &TypeParamBound) -> bool {
  matches!(bound, TypeParamBound::Trait(tb) if path_holds_type_macro(&tb.path))
}

fn bound_may_hide_lifetime(
  bound: &TypeParamBound,
  generics: &Generics,
  known: &KnownLifetimeFree,
  mode: HideMode,
) -> bool {
  match bound {
    TypeParamBound::Trait(tb) => {
      let len = tb.path.segments.len();
      let trait_is_free =
        known.contains_prefix(tb.path.leading_colon.is_some(), &tb.path.segments, len);
      tb.path.segments.iter().enumerate().any(|(idx, seg)| {
        segment_may_hide_lifetime(seg, idx + 1 == len && !trait_is_free, generics, known, mode)
      })
    }
    _ => false,
  }
}
