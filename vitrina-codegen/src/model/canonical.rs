//! One canonical form for a `syn::Type`, so that two spellings of one type compare equal. Every
//! comparison of a stated type with a field's type reads it: a field's own projection, a crossed
//! one, and the equalities of the item's bounds.

use quote::ToTokens;
use syn::{
  AngleBracketedGenericArguments, GenericArgument, LitStr, Path, PathArguments, ReturnType, Token,
  Type, TypeParamBound, ext::IdentExt, punctuated::Punctuated,
};

/// Whether `a` and `b` are one type, up to the syntax [`canonical`] removes.
pub(crate) fn same_type(a: &Type, b: &Type) -> bool {
  canonical(a) == canonical(b)
}

/// `ty` without the syntax that does not change it: parentheses and invisible groups, the optional
/// `::` before a list of type arguments, an empty `<>`, a trailing comma in any list, the `r#` of
/// a name, the names of a function pointer's parameters, an empty `for<>`, a unit return type, the
/// `Rust` ABI and the implicit `C` one, the `dyn` of a trait object, and the order of a list of
/// bounds. A path's leading `::` stays, since it chooses where the path starts.
pub(crate) fn canonical(ty: &Type) -> Type {
  let mut ty = ty.clone();
  canonicalize(&mut ty);
  ty
}

/// `path` as [`canonical`] writes the paths of a type.
pub(crate) fn canonical_path(path: &Path) -> Path {
  let mut path = path.clone();
  canonicalize_path(&mut path);
  path
}

fn canonicalize(ty: &mut Type) {
  loop {
    let inner = match ty {
      Type::Group(group) => (*group.elem).clone(),
      Type::Paren(paren) => (*paren.elem).clone(),
      _ => break,
    };
    *ty = inner;
  }
  match ty {
    Type::Path(path) => {
      if let Some(qself) = &mut path.qself {
        canonicalize(&mut qself.ty);
      }
      canonicalize_path(&mut path.path);
    }
    Type::Array(array) => canonicalize(&mut array.elem),
    Type::Ptr(ptr) => canonicalize(&mut ptr.elem),
    Type::Reference(reference) => canonicalize(&mut reference.elem),
    Type::Slice(slice) => canonicalize(&mut slice.elem),
    Type::Tuple(tuple) => {
      // `(T,)` is a tuple and `(T)` is `T`: a one-element tuple keeps its comma.
      if tuple.elems.len() > 1 {
        drop_trailing(&mut tuple.elems);
      }
      for elem in &mut tuple.elems {
        canonicalize(elem);
      }
    }
    Type::FnPtr(fn_ptr) => {
      if fn_ptr
        .lifetimes
        .as_ref()
        .is_some_and(|binder| binder.lifetimes.is_empty())
      {
        fn_ptr.lifetimes = None;
      }
      if let Some(binder) = &mut fn_ptr.lifetimes {
        drop_trailing(&mut binder.lifetimes);
      }
      if let Some(abi) = &mut fn_ptr.abi {
        // `extern fn` is `extern "C" fn`, and `extern "Rust" fn` is `fn`.
        let name = abi
          .name
          .as_ref()
          .map_or_else(|| "C".to_owned(), LitStr::value);
        if name == "Rust" {
          fn_ptr.abi = None;
        } else {
          abi.name = Some(LitStr::new(&name, abi.extern_token.span));
        }
      }
      drop_trailing(&mut fn_ptr.inputs);
      for input in &mut fn_ptr.inputs {
        input.name = None;
        canonicalize(&mut input.ty);
      }
      if let Some(variadic) = &mut fn_ptr.variadic {
        variadic.name = None;
        variadic.comma = None;
      }
      canonicalize_output(&mut fn_ptr.output);
    }
    Type::ImplTrait(impl_trait) => canonicalize_bounds(&mut impl_trait.bounds),
    Type::TraitObject(object) => {
      object.dyn_token = None;
      canonicalize_bounds(&mut object.bounds);
    }
    _ => {}
  }
}

fn canonicalize_path(path: &mut Path) {
  for segment in &mut path.segments {
    segment.ident = segment.ident.unraw();
    match &mut segment.arguments {
      PathArguments::AngleBracketed(arguments) if arguments.args.is_empty() => {
        segment.arguments = PathArguments::None;
      }
      PathArguments::AngleBracketed(arguments) => canonicalize_arguments(arguments),
      PathArguments::Parenthesized(arguments) => {
        drop_trailing(&mut arguments.inputs);
        for input in &mut arguments.inputs {
          input.name = None;
          canonicalize(&mut input.ty);
        }
        canonicalize_output(&mut arguments.output);
      }
      PathArguments::None => {}
    }
  }
}

/// A list of type arguments, `<…>`, of a path's segment or of an associated type's binding.
fn canonicalize_arguments(arguments: &mut AngleBracketedGenericArguments) {
  arguments.colon2_token = None;
  drop_trailing(&mut arguments.args);
  for argument in &mut arguments.args {
    match argument {
      GenericArgument::Type(ty) => canonicalize(ty),
      GenericArgument::AssocType(assoc) => {
        assoc.ident = assoc.ident.unraw();
        canonicalize_generics(&mut assoc.generics);
        canonicalize(&mut assoc.ty);
      }
      GenericArgument::Constraint(constraint) => {
        constraint.ident = constraint.ident.unraw();
        canonicalize_generics(&mut constraint.generics);
        canonicalize_bounds(&mut constraint.bounds);
      }
      _ => {}
    }
  }
}

/// The arguments of a generic associated type, `Item<…> = T`, where an empty `<>` is none.
fn canonicalize_generics(generics: &mut Option<AngleBracketedGenericArguments>) {
  if generics
    .as_ref()
    .is_some_and(|arguments| arguments.args.is_empty())
  {
    *generics = None;
  }
  if let Some(arguments) = generics {
    canonicalize_arguments(arguments);
  }
}

/// A list of bounds, `A + B`, which says the same in any order.
fn canonicalize_bounds(bounds: &mut Punctuated<TypeParamBound, Token![+]>) {
  let mut sorted: Vec<(String, TypeParamBound)> = bounds
    .iter()
    .cloned()
    .map(|mut bound| {
      if let TypeParamBound::Trait(bound) = &mut bound {
        bound.paren_token = None;
        if bound
          .lifetimes
          .as_ref()
          .is_some_and(|binder| binder.lifetimes.is_empty())
        {
          bound.lifetimes = None;
        }
        if let Some(binder) = &mut bound.lifetimes {
          drop_trailing(&mut binder.lifetimes);
        }
        canonicalize_path(&mut bound.path);
      }
      (bound.to_token_stream().to_string(), bound)
    })
    .collect();
  sorted.sort_by(|a, b| a.0.cmp(&b.0));
  *bounds = sorted.into_iter().map(|(_, bound)| bound).collect();
}

/// `-> ()` is the return type a signature without one has.
fn canonicalize_output(output: &mut ReturnType) {
  let unit = match output {
    ReturnType::Type(_, ty) => {
      canonicalize(ty);
      matches!(&**ty, Type::Tuple(unit) if unit.elems.is_empty())
    }
    ReturnType::Default => false,
  };
  if unit {
    *output = ReturnType::Default;
  }
}

fn drop_trailing<T, P>(list: &mut Punctuated<T, P>) {
  if list.trailing_punct() {
    list.pop_punct();
  }
}
