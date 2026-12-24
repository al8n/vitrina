//! What the model computes from an item's generics: whether a field's type is or mentions a
//! parameter, and the parameters that generated methods declare.
//!
//! Reading a `syn::Type` that the model already holds is not parsing. The only syntactic facts
//! used are the item's own parameter list and the paths in the type.

use proc_macro2::{Ident, Spacing, TokenStream, TokenTree};
use quote::ToTokens;
use syn::{
  GenericArgument, Generics, Path, PathArguments, ReturnType, Type, TypeParamBound, WherePredicate,
  ext::IdentExt,
};

/// A generic parameter that a generated method declares.
///
/// Each takes the prefix vitrina reserves, `__vitrina` (`__Vitrina` for a type parameter, as Rust
/// spells those), so that no name in the user's scope, an alias or a type macro's expansion
/// included, can be the one a generated signature means, and the model refuses an item that
/// declares a parameter with that prefix (`Rule::ReservedName`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GeneratedParam {
  /// `__VitrinaV`: the parameter of a `try_into` conversion in `set` and `with`,
  /// `fn set_x<__VitrinaV: TryInto<F>>(&mut self, v: __VitrinaV)`.
  Value,
  /// `__VitrinaI`: the element of the `vec` row `contains`,
  /// `fn items_contains<__VitrinaI>(&self, v: &__VitrinaI) -> bool where F: Sequence<Item =
  /// __VitrinaI>`, and the borrowed key or member of a `map` or `members` lookup (`get`,
  /// `get_mut`, `contains_key`, `contains`, `remove`),
  /// `fn scores_get<__VitrinaI: ?Sized>(&self, key: &__VitrinaI) where F: MapLookup<__VitrinaI>`.
  Item,
  /// `'__vitrina`: the input lifetime of an enum's `try_from_str`,
  /// `const fn try_from_str<'__vitrina>(s: &'__vitrina str) -> Result<Self, ParseError<'__vitrina>>`.
  Lifetime,
}

impl GeneratedParam {
  /// Every generated generic parameter.
  pub const ALL: [Self; 3] = [Self::Value, Self::Item, Self::Lifetime];

  /// Returns the parameter's name.
  pub const fn name(self) -> &'static str {
    match self {
      Self::Value => "__VitrinaV",
      Self::Item => "__VitrinaI",
      Self::Lifetime => "'__vitrina",
    }
  }

  /// Returns whether `generics` declares a generic parameter of this name.
  pub fn is_declared_in(self, generics: &Generics) -> bool {
    match self {
      Self::Value | Self::Item => {
        let name = self.name();
        generics
          .type_params()
          .any(|param| param.ident.unraw() == name)
          || generics
            .const_params()
            .any(|param| param.ident.unraw() == name)
      }
      Self::Lifetime => generics
        .lifetimes()
        .any(|param| param.lifetime.ident.unraw() == "__vitrina"),
    }
  }
}

/// Whether `ty` is exactly one type parameter of `generics`, through invisible groups,
/// parentheses, and empty generic argument lists (`T<>`).
pub(crate) fn is_bare_param(ty: &Type, generics: &Generics) -> bool {
  match ty {
    Type::Group(group) => is_bare_param(&group.elem, generics),
    Type::Paren(paren) => is_bare_param(&paren.elem, generics),
    Type::Path(path)
      if path.qself.is_none()
        && path.path.leading_colon.is_none()
        && path.path.segments.len() == 1 =>
    {
      let seg = &path.path.segments[0];
      seg.arguments.is_empty() && {
        let raw = seg.ident.unraw();
        generics
          .type_params()
          .any(|param| param.ident.unraw() == raw)
      }
    }
    _ => false,
  }
}

/// Whether `ty` mentions a type, const or lifetime parameter of `generics`: the field types whose
/// view or `Default` a method requires by a where-clause, since an impl may hold for some of the
/// item's lifetimes only, as one for `Label<'static>` does. A projection through `Self`, such as
/// `<Self as Storage>::Slot`, and a type macro, whose expansion `Label<'a>` the tokens `label!()`
/// do not show, may name any of them without writing it.
pub(crate) fn mentions_generic(ty: &Type, generics: &Generics) -> bool {
  names_generic(ty, generics, false)
}

/// Whether `ty` names a type, const or lifetime parameter of `generics`, as the `map` and
/// `members` tables read it: precisely where the tokens show the answer. A path names a parameter
/// only when its first segment does, so `crate::T`, `self::T`, `super::T` and `<X as Y>::T` name
/// none, and a const parameter only alone, so `N::SIZE` names a type or a module `N`, never the
/// const parameter `N`; an identifier after an apostrophe is a lifetime or a label, never a type
/// or const parameter, and an expression's label, `'a: loop` or `break 'a`, never uses the
/// lifetime `'a`; and `!` begins a macro call only after the macro's name, so `!(usize::MAX)` and
/// `break 'done !(usize::MAX)` are negations. `Self`, a type macro and a macro call may still name
/// any parameter. The other families keep 0.1.0's reading, [`mentions_generic`].
pub(crate) fn names_item_param(ty: &Type, generics: &Generics) -> bool {
  names_generic(ty, generics, true)
}

/// Whether `generics` relaxes `Sized` on a type parameter, `T: ?Sized` inline or in `where`. A
/// `map` or `members` row bounds `Sized` the key, value or member it moves only then: a bound such
/// as `B: Set<Member = T>` makes rustc read the member as `T`, and the trait's declaration, which
/// makes every member `Sized`, no longer proves it.
pub(crate) fn relaxes_sized(generics: &Generics) -> bool {
  !relaxed_params(generics).is_empty()
}

/// Whether `ty` is exactly a type parameter of `generics` declared `?Sized`, inline or in `where`:
/// the one part of a stated key, value or member that a `map` or `members` row bounds `Sized`
/// itself. Any other part that may be unsized takes the user's own bound.
pub(crate) fn is_relaxed_param(ty: &Type, generics: &Generics) -> bool {
  bare_param(ty, generics).is_some_and(|name| relaxed_params(generics).contains(&name))
}

/// The type parameters of `generics` declared `?Sized`, inline or by a `where` predicate whose
/// subject is the parameter itself.
fn relaxed_params(generics: &Generics) -> Vec<Ident> {
  let relaxed = |bounds: &syn::punctuated::Punctuated<TypeParamBound, syn::Token![+]>| {
    bounds
      .iter()
      .any(|bound| matches!(bound, TypeParamBound::Trait(bound) if bound.maybe.is_some()))
  };
  let mut names: Vec<Ident> = generics
    .type_params()
    .filter(|param| relaxed(&param.bounds))
    .map(|param| param.ident.unraw())
    .collect();
  if let Some(clause) = &generics.where_clause {
    for predicate in &clause.predicates {
      if let WherePredicate::Type(predicate) = predicate {
        if relaxed(&predicate.bounds) {
          if let Some(name) = bare_param(&predicate.bounded_ty, generics) {
            names.push(name);
          }
        }
      }
    }
  }
  names
}

/// The name of the type parameter of `generics` that `ty` is exactly, as [`is_bare_param`] reads it.
fn bare_param(ty: &Type, generics: &Generics) -> Option<Ident> {
  match ty {
    Type::Group(group) => bare_param(&group.elem, generics),
    Type::Paren(paren) => bare_param(&paren.elem, generics),
    Type::Path(path) if is_bare_param(ty, generics) => path
      .path
      .segments
      .first()
      .map(|segment| segment.ident.unraw()),
    _ => None,
  }
}

fn names_generic(ty: &Type, generics: &Generics, precise: bool) -> bool {
  let lifetimes: Vec<Ident> = generics
    .lifetimes()
    .map(|param| param.lifetime.ident.unraw())
    .collect();
  param_in(ty, generics, precise)
    || (!lifetimes.is_empty() && may_name_lifetime(ty.to_token_stream(), &lifetimes, precise))
}

/// Whether `tokens` hold one of `lifetimes`, by its name after the apostrophe, `Self`, or a macro
/// call, which may expand to either. Unless `precise`, a `!` before a group counts as a macro call
/// wherever it stands.
fn may_name_lifetime(tokens: TokenStream, lifetimes: &[Ident], precise: bool) -> bool {
  let tokens: Vec<TokenTree> = tokens.into_iter().collect();
  for (index, token) in tokens.iter().enumerate() {
    match token {
      TokenTree::Ident(ident) if ident == "Self" => return true,
      TokenTree::Punct(punct) if punct.as_char() == '\'' => {
        if let Some(TokenTree::Ident(ident)) = tokens.get(index + 1) {
          if lifetimes.contains(&ident.unraw()) && !(precise && is_label(&tokens, index)) {
            return true;
          }
        }
      }
      TokenTree::Punct(punct)
        if punct.as_char() == '!'
          && matches!(tokens.get(index + 1), Some(TokenTree::Group(_)))
          && (!precise || follows_macro_name(&tokens, index)) =>
      {
        return true;
      }
      TokenTree::Group(group) => {
        if may_name_lifetime(group.stream(), lifetimes, precise) {
          return true;
        }
      }
      TokenTree::Ident(_) | TokenTree::Punct(_) | TokenTree::Literal(_) => {}
    }
  }
  false
}

/// Whether the `!` at `index` follows a macro's name: an identifier that is not a keyword or a
/// label, as in `count!(…)` or `r#count!(…)`. After an operator, a delimiter, a keyword or a label
/// it is a negation, as in `break 'done !(…)`.
fn follows_macro_name(tokens: &[TokenTree], index: usize) -> bool {
  let Some(before) = index.checked_sub(1) else {
    return false;
  };
  let Some(TokenTree::Ident(ident)) = tokens.get(before) else {
    return false;
  };
  if follows_apostrophe(tokens, before) {
    return false;
  }
  !matches!(
    ident.to_string().as_str(),
    "as"
      | "async"
      | "await"
      | "box"
      | "break"
      | "const"
      | "continue"
      | "crate"
      | "dyn"
      | "else"
      | "enum"
      | "extern"
      | "false"
      | "fn"
      | "for"
      | "if"
      | "impl"
      | "in"
      | "let"
      | "loop"
      | "match"
      | "mod"
      | "move"
      | "mut"
      | "pub"
      | "ref"
      | "return"
      | "self"
      | "Self"
      | "static"
      | "struct"
      | "super"
      | "trait"
      | "true"
      | "type"
      | "unsafe"
      | "use"
      | "where"
      | "while"
      | "yield"
  )
}

/// Whether the apostrophe at `index` begins an expression's label: one that a `:` follows, as in
/// `'done: loop`, or one after `break` or `continue`, as in `break 'done`. A type's lifetime is
/// neither.
fn is_label(tokens: &[TokenTree], index: usize) -> bool {
  let defines = matches!(
    tokens.get(index + 2),
    Some(TokenTree::Punct(punct)) if punct.as_char() == ':' && punct.spacing() == Spacing::Alone
  );
  let uses = index
    .checked_sub(1)
    .and_then(|before| tokens.get(before))
    .is_some_and(
      |token| matches!(token, TokenTree::Ident(ident) if ident == "break" || ident == "continue"),
    );
  defines || uses
}

/// Whether the identifier at `index` follows an apostrophe, and so is a lifetime or a label:
/// `done` in `'done: loop` or `break 'done`.
pub(crate) fn follows_apostrophe(tokens: &[TokenTree], index: usize) -> bool {
  index
    .checked_sub(1)
    .and_then(|before| tokens.get(before))
    .is_some_and(|token| matches!(token, TokenTree::Punct(punct) if punct.as_char() == '\''))
}

/// Whether a path separator, `::`, follows the identifier at `index`, as `N` in `N::SIZE`.
pub(crate) fn precedes_path_separator(tokens: &[TokenTree], index: usize) -> bool {
  matches!(
    tokens.get(index + 1),
    Some(TokenTree::Punct(punct)) if punct.as_char() == ':' && punct.spacing() == Spacing::Joint
  ) && matches!(
    tokens.get(index + 2),
    Some(TokenTree::Punct(punct)) if punct.as_char() == ':'
  )
}

/// Whether the identifier at `index` follows a path separator, `::`, and so is not the first
/// segment of its path: `T` in `crate::T`, `::T` or `<X as Y>::T`.
pub(crate) fn follows_path_separator(tokens: &[TokenTree], index: usize) -> bool {
  index >= 2
    && matches!(&tokens[index - 1], TokenTree::Punct(punct) if punct.as_char() == ':')
    && matches!(
      &tokens[index - 2],
      TokenTree::Punct(punct) if punct.as_char() == ':' && punct.spacing() == Spacing::Joint
    )
}

/// Whether `ty` mentions a type or const parameter of `generics`.
pub(crate) fn mentions_param(ty: &Type, generics: &Generics) -> bool {
  param_in(ty, generics, false)
}

fn param_in(ty: &Type, generics: &Generics, precise: bool) -> bool {
  let params: Vec<Ident> = generics
    .type_params()
    .map(|param| param.ident.unraw())
    .chain(generics.const_params().map(|param| param.ident.unraw()))
    .collect();
  let consts: Vec<Ident> = generics
    .const_params()
    .map(|param| param.ident.unraw())
    .collect();
  !params.is_empty()
    && Finder {
      params: &params,
      consts: &consts,
      precise,
    }
    .ty(ty)
}

struct Finder<'a> {
  params: &'a [Ident],
  /// The const parameters among `params`: a value, which no path goes on from.
  consts: &'a [Ident],
  /// Whether tokens are read as the tables read them: see [`names_item_param`].
  precise: bool,
}

impl Finder<'_> {
  fn is_param(&self, ident: &Ident) -> bool {
    let raw = ident.unraw();
    self.params.contains(&raw)
  }

  /// Whether `ident` is a const parameter's name at the head of a path that goes on, as `N` in
  /// `N::SIZE`: a const parameter is a value, so the path names a type or a module of that name.
  fn is_const_path_head(&self, ident: &Ident, goes_on: bool) -> bool {
    self.precise && goes_on && self.consts.contains(&ident.unraw())
  }

  fn ty(&self, ty: &Type) -> bool {
    match ty {
      Type::Array(array) => self.ty(&array.elem) || self.tokens(array.len.to_token_stream()),
      Type::FnPtr(fn_ptr) => {
        fn_ptr.inputs.iter().any(|arg| self.ty(&arg.ty)) || self.output(&fn_ptr.output)
      }
      Type::Group(group) => self.ty(&group.elem),
      Type::ImplTrait(impl_trait) => impl_trait.bounds.iter().any(|bound| self.bound(bound)),
      Type::Infer(_) | Type::Never(_) => false,
      Type::Macro(_) => true,
      Type::Paren(paren) => self.ty(&paren.elem),
      Type::Path(path) => {
        path.qself.as_ref().is_some_and(|qself| self.ty(&qself.ty)) || self.path(&path.path)
      }
      Type::Ptr(ptr) => self.ty(&ptr.elem),
      Type::Reference(reference) => self.ty(&reference.elem),
      Type::Slice(slice) => self.ty(&slice.elem),
      Type::TraitObject(object) => object.bounds.iter().any(|bound| self.bound(bound)),
      Type::Tuple(tuple) => tuple.elems.iter().any(|elem| self.ty(elem)),
      // A macro, verbatim tokens, or a kind of type that syn adds later: what is inside cannot be
      // read as a type, so any identifier of a parameter counts.
      other => self.tokens(other.to_token_stream()),
    }
  }

  fn path(&self, path: &Path) -> bool {
    let first = path.segments.first().is_some_and(|segment| {
      path.leading_colon.is_none()
        && (segment.ident == "Self"
          || (self.is_param(&segment.ident)
            && !self.is_const_path_head(&segment.ident, path.segments.len() > 1)))
    });
    first
      || path
        .segments
        .iter()
        .any(|segment| match &segment.arguments {
          PathArguments::None => false,
          PathArguments::AngleBracketed(arguments) => arguments
            .args
            .iter()
            .any(|argument| self.argument(argument)),
          PathArguments::Parenthesized(arguments) => {
            arguments.inputs.iter().any(|arg| self.ty(&arg.ty)) || self.output(&arguments.output)
          }
        })
  }

  fn argument(&self, argument: &GenericArgument) -> bool {
    match argument {
      GenericArgument::Lifetime(_) => false,
      GenericArgument::Type(ty) => self.ty(ty),
      GenericArgument::AssocType(assoc) => self.ty(&assoc.ty),
      GenericArgument::Constraint(constraint) => {
        constraint.bounds.iter().any(|bound| self.bound(bound))
      }
      // A const expression, an associated const, or a kind that syn adds later.
      other => self.tokens(other.to_token_stream()),
    }
  }

  fn bound(&self, bound: &TypeParamBound) -> bool {
    match bound {
      TypeParamBound::Trait(bound) => self.path(&bound.path),
      TypeParamBound::Lifetime(_) => false,
      other => self.tokens(other.to_token_stream()),
    }
  }

  fn output(&self, output: &ReturnType) -> bool {
    match output {
      ReturnType::Default => false,
      ReturnType::Type(_, ty) => self.ty(ty),
    }
  }

  fn tokens(&self, tokens: TokenStream) -> bool {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    for (index, token) in tokens.iter().enumerate() {
      match token {
        TokenTree::Ident(ident) => {
          if ident == "Self"
            || (self.is_param(ident)
              && !(self.precise
                && (follows_path_separator(&tokens, index) || follows_apostrophe(&tokens, index)))
              && !self.is_const_path_head(ident, precedes_path_separator(&tokens, index)))
          {
            return true;
          }
        }
        TokenTree::Punct(punct)
          if punct.as_char() == '!'
            && matches!(tokens.get(index + 1), Some(TokenTree::Group(_)))
            && (!self.precise || follows_macro_name(&tokens, index)) =>
        {
          return true;
        }
        TokenTree::Group(group) => {
          if self.tokens(group.stream()) {
            return true;
          }
        }
        TokenTree::Punct(_) | TokenTree::Literal(_) => {}
      }
    }
    false
  }
}
