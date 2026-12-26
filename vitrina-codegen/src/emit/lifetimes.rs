//! How Rust's lifetime elision reads a type: which lifetimes of a parameter it counts, and where
//! an elided lifetime sits, for the signatures the emitters spell out.

use proc_macro2::Ident;
use syn::{
  AngleBracketedGenericArguments, GenericArgument, GenericParam, Generics, Lifetime, Path,
  PathArguments, PathSegment, ReturnType, Token, Type, TypeParamBound, ext::IdentExt,
  punctuated::Punctuated,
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
    this.record(ty);
    this
  }

  pub(super) fn record(&mut self, ty: &Type) {
    let mut ty = ty.clone();
    walk_lifetimes(&mut ty, &mut |slot| {
      let lifetime = match slot {
        Slot::Reference(lifetime) => lifetime.clone(),
        Slot::Lifetime(lifetime) => Some(lifetime.clone()),
      };
      match lifetime.filter(|lifetime| lifetime.ident != "_") {
        Some(lifetime) => {
          if !self.named.iter().any(|seen| same(seen, &lifetime)) {
            self.named.push(lifetime);
          }
        }
        None => self.elided += 1,
      }
    });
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

fn starts_at_self_or_param(path: &Path, generics: &Generics) -> bool {
  path.leading_colon.is_none()
    && path.segments.first().is_some_and(|first| {
      first.arguments.is_empty() && {
        let raw = first.ident.unraw();
        first.ident == "Self" || generics.type_params().any(|p| p.ident.unraw() == raw)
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

fn is_qualified_primitive(path: &Path) -> bool {
  if path.leading_colon.is_none() || path.segments.len() != 3 {
    return false;
  }
  let mut iter = path.segments.iter();
  let (Some(root), Some(prim_mod), Some(prim)) = (iter.next(), iter.next(), iter.next()) else {
    return false;
  };
  if !root.arguments.is_empty() || !prim_mod.arguments.is_empty() || !prim.arguments.is_empty() {
    return false;
  }
  let root_str = root.ident.unraw().to_string();
  let mod_str = prim_mod.ident.unraw().to_string();
  let prim_str = prim.ident.unraw().to_string();
  matches!(root_str.as_str(), "core" | "std")
    && mod_str == "primitive"
    && is_primitive_name(prim_str.as_str())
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
      if is_qualified_primitive(&path.path) {
        return false;
      }
      if starts_at_self_or_param(&path.path, generics) {
        return path
          .path
          .segments
          .iter()
          .skip(1)
          .any(|seg| segment_may_hide_lifetime(seg, false, generics));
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
  seg: &PathSegment,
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
      angle_args_may_hide_lifetime(args, generics)
    }
    // `Fn(&T) -> &U` binds its own lifetimes.
    PathArguments::Parenthesized(_) => false,
  }
}

fn angle_args_may_hide_lifetime(
  args: &AngleBracketedGenericArguments,
  generics: &Generics,
) -> bool {
  args.args.iter().any(|arg| match arg {
    GenericArgument::Type(t) => may_hide_lifetime(t, generics),
    GenericArgument::AssocType(a) => {
      a.generics
        .as_ref()
        .is_some_and(|g| angle_args_may_hide_lifetime(g, generics))
        || may_hide_lifetime(&a.ty, generics)
    }
    GenericArgument::Constraint(c) => {
      c.generics
        .as_ref()
        .is_some_and(|g| angle_args_may_hide_lifetime(g, generics))
        || c
          .bounds
          .iter()
          .any(|b| bound_may_hide_lifetime(b, generics))
    }
    _ => false,
  })
}

/// Whether `ty` names a lifetime anywhere: a named one, `'static`, `'_`, one omitted behind `&`,
/// or one inside `for<..>`, `fn(..)`, or `Fn(..)`. Const expressions inside array lengths and
/// const generic arguments are skipped; `Type::Macro` tokens are scanned for a non-label lifetime
/// or single `&`.
pub(super) fn names_lifetime(ty: &Type) -> bool {
  use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
  use syn::visit::{self, Visit};

  struct Finder {
    found: bool,
  }

  fn tokens_name_lifetime(tokens: TokenStream) -> bool {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    for (index, token) in tokens.iter().enumerate() {
      match token {
        TokenTree::Punct(punct) if punct.as_char() == '&' => {
          let prev_amp = index > 0
            && matches!(
              tokens.get(index - 1),
              Some(TokenTree::Punct(p)) if p.as_char() == '&' && p.spacing() == Spacing::Joint
            );
          let next_amp = punct.spacing() == Spacing::Joint
            && matches!(tokens.get(index + 1), Some(TokenTree::Punct(p)) if p.as_char() == '&');
          if !prev_amp && !next_amp {
            return true;
          }
        }
        TokenTree::Punct(punct)
          if punct.as_char() == '\''
            && matches!(tokens.get(index + 1), Some(TokenTree::Ident(_))) =>
        {
          let defines = matches!(
            tokens.get(index + 2),
            Some(TokenTree::Punct(p)) if p.as_char() == ':' && p.spacing() == Spacing::Alone
          ) && matches!(
            tokens.get(index + 3),
            Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace
          ) || matches!(
            (tokens.get(index + 2), tokens.get(index + 3)),
            (Some(TokenTree::Punct(p)), Some(TokenTree::Ident(id)))
              if p.as_char() == ':'
                && p.spacing() == Spacing::Alone
                && (id == "loop" || id == "while" || id == "for")
          );
          let uses = index
            .checked_sub(1)
            .and_then(|before| tokens.get(before))
            .is_some_and(
              |t| matches!(t, TokenTree::Ident(id) if id == "break" || id == "continue"),
            );
          if !defines && !uses {
            return true;
          }
        }
        TokenTree::Group(group) if tokens_name_lifetime(group.stream()) => {
          return true;
        }
        _ => {}
      }
    }
    false
  }

  impl<'ast> Visit<'ast> for Finder {
    fn visit_lifetime(&mut self, _: &'ast Lifetime) {
      self.found = true;
    }

    fn visit_type_reference(&mut self, _: &'ast syn::TypeReference) {
      self.found = true;
    }

    fn visit_expr(&mut self, _: &'ast syn::Expr) {}

    fn visit_type_macro(&mut self, mac: &'ast syn::TypeMacro) {
      if tokens_name_lifetime(mac.mac.tokens.clone()) {
        self.found = true;
      }
    }

    fn visit_type(&mut self, ty: &'ast Type) {
      if !self.found {
        visit::visit_type(self, ty);
      }
    }
  }

  let mut finder = Finder { found: false };
  finder.visit_type(ty);
  finder.found
}

/// Whether `ty` carries a higher-ranked lifetime: an explicit `for<..>` binder, or a lifetime
/// omitted (`&T`, `&mut T`, `&'_ T`, `'_`) inside `fn(..)` or a parenthesised trait bound such as
/// `Fn(..)`.
pub(super) fn has_higher_ranked_lifetime(ty: &Type) -> bool {
  use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
  use syn::visit::{self, Visit};

  struct Finder {
    in_hrtb_scope: bool,
    found: bool,
  }

  fn is_fn_like(token: Option<&TokenTree>) -> bool {
    matches!(
      token,
      Some(TokenTree::Ident(id))
        if matches!(
          id.to_string().as_str(),
          "fn" | "Fn" | "FnMut" | "FnOnce" | "AsyncFn" | "AsyncFnMut" | "AsyncFnOnce"
        )
    )
  }

  fn tokens_have_hrtb(tokens: TokenStream, in_hrtb_scope: bool) -> bool {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    let mut angle_depth: usize = 0;
    let mut return_angle_depth: Option<usize> = None;
    for (index, token) in tokens.iter().enumerate() {
      let active_scope = in_hrtb_scope && return_angle_depth.is_none();
      match token {
        TokenTree::Punct(p)
          if p.as_char() == '-'
            && p.spacing() == Spacing::Joint
            && matches!(tokens.get(index + 1), Some(TokenTree::Punct(q)) if q.as_char() == '>') =>
        {
          if return_angle_depth.is_none() {
            return_angle_depth = Some(angle_depth);
          }
        }
        TokenTree::Punct(p) if p.as_char() == '<' => {
          angle_depth += 1;
        }
        TokenTree::Punct(p) if p.as_char() == '>' => {
          let prev_arrow_or_fat = index > 0
            && matches!(
              tokens.get(index - 1),
              Some(TokenTree::Punct(q))
                if (q.as_char() == '-' || q.as_char() == '=') && q.spacing() == Spacing::Joint
            );
          if !prev_arrow_or_fat {
            angle_depth = angle_depth.saturating_sub(1);
            if return_angle_depth.is_some_and(|depth| angle_depth < depth) {
              return_angle_depth = None;
            }
          }
        }
        TokenTree::Punct(p) if p.as_char() == ',' => {
          if return_angle_depth.is_some_and(|depth| angle_depth <= depth) {
            return_angle_depth = None;
          }
        }
        TokenTree::Punct(p) if p.as_char() == ';' => {
          return_angle_depth = None;
        }
        TokenTree::Ident(id)
          if id == "for"
            && matches!(tokens.get(index + 1), Some(TokenTree::Punct(p)) if p.as_char() == '<')
            && !matches!(tokens.get(index + 2), Some(TokenTree::Punct(p)) if p.as_char() == '>') =>
        {
          return true;
        }
        TokenTree::Punct(punct) if active_scope && punct.as_char() == '&' => {
          let prev_amp = index > 0
            && matches!(
              tokens.get(index - 1),
              Some(TokenTree::Punct(p)) if p.as_char() == '&' && p.spacing() == Spacing::Joint
            );
          let next_amp = punct.spacing() == Spacing::Joint
            && matches!(tokens.get(index + 1), Some(TokenTree::Punct(p)) if p.as_char() == '&');
          if !prev_amp && !next_amp {
            let explicit_named = matches!(
              (tokens.get(index + 1), tokens.get(index + 2)),
              (Some(TokenTree::Punct(p)), Some(TokenTree::Ident(lt)))
                if p.as_char() == '\'' && lt != "_"
            );
            if !explicit_named {
              return true;
            }
          }
        }
        TokenTree::Punct(punct)
          if active_scope
            && punct.as_char() == '\''
            && matches!(tokens.get(index + 1), Some(TokenTree::Ident(lt)) if lt == "_") =>
        {
          return true;
        }
        TokenTree::Group(group) => {
          let group_scope = if group.delimiter() == Delimiter::Parenthesis
            && index > 0
            && is_fn_like(tokens.get(index - 1))
          {
            true
          } else {
            active_scope
          };
          if tokens_have_hrtb(group.stream(), group_scope) {
            return true;
          }
        }
        _ => {}
      }
    }
    false
  }

  impl<'ast> Visit<'ast> for Finder {
    fn visit_bound_lifetimes(&mut self, i: &'ast syn::BoundLifetimes) {
      if !i.lifetimes.is_empty() {
        self.found = true;
      }
    }

    fn visit_type_fn_ptr(&mut self, i: &'ast syn::TypeFnPtr) {
      if self.found {
        return;
      }
      if i
        .lifetimes
        .as_ref()
        .is_some_and(|l| !l.lifetimes.is_empty())
      {
        self.found = true;
        return;
      }
      let prev = self.in_hrtb_scope;
      self.in_hrtb_scope = true;
      for input in &i.inputs {
        self.visit_type(&input.ty);
      }
      self.in_hrtb_scope = false;
      if let syn::ReturnType::Type(_, ret) = &i.output {
        self.visit_type(ret);
      }
      self.in_hrtb_scope = prev;
    }

    fn visit_parenthesized_generic_arguments(
      &mut self,
      i: &'ast syn::ParenthesizedGenericArguments,
    ) {
      if self.found {
        return;
      }
      let prev = self.in_hrtb_scope;
      self.in_hrtb_scope = true;
      for input in &i.inputs {
        self.visit_type(&input.ty);
      }
      self.in_hrtb_scope = false;
      if let syn::ReturnType::Type(_, ret) = &i.output {
        self.visit_type(ret);
      }
      self.in_hrtb_scope = prev;
    }

    fn visit_type_reference(&mut self, i: &'ast syn::TypeReference) {
      if self.found {
        return;
      }
      if self.in_hrtb_scope && i.lifetime.is_none() {
        self.found = true;
        return;
      }
      visit::visit_type_reference(self, i);
    }

    fn visit_lifetime(&mut self, i: &'ast Lifetime) {
      if self.in_hrtb_scope && i.ident == "_" {
        self.found = true;
      }
    }

    fn visit_expr(&mut self, _: &'ast syn::Expr) {}

    fn visit_type_macro(&mut self, mac: &'ast syn::TypeMacro) {
      if tokens_have_hrtb(mac.mac.tokens.clone(), self.in_hrtb_scope) {
        self.found = true;
      }
    }

    fn visit_type(&mut self, ty: &'ast Type) {
      if !self.found {
        visit::visit_type(self, ty);
      }
    }
  }

  let mut finder = Finder {
    in_hrtb_scope: false,
    found: false,
  };
  finder.visit_type(ty);
  finder.found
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

fn bound_may_hide_lifetime(bound: &TypeParamBound, generics: &Generics) -> bool {
  match bound {
    TypeParamBound::Trait(tb) => {
      let len = tb.path.segments.len();
      tb.path
        .segments
        .iter()
        .enumerate()
        .any(|(idx, seg)| segment_may_hide_lifetime(seg, idx + 1 == len, generics))
    }
    _ => false,
  }
}
