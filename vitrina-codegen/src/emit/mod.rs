//! The emitters: a model goes in, tokens come out.
//!
//! [`StructModel::emit_impls`] and [`EnumModel::emit_impls`] write the impls of an item and nothing
//! else, as a derive must, since a derive cannot re-emit the item. [`StructModel::emit_item`] and
//! [`EnumModel::emit_item`] write the item first, with its attributes, derives and docs, and each
//! field private with its own docs and attributes, and then the same impls, as a code generator
//! needs that writes the type itself.
//!
//! Generated code has no method-call syntax on the runtime and no relative path, so that nothing
//! in the user's scope, a trait with a method named `view` or a type alias named `Result`, can take
//! a call over: every runtime name goes through the model's crate path, and every other one is
//! absolute, `::core::option::Option`. Both modes check the model against every rule first, and
//! return the first one it breaks.
//!
//! # Layout
//!
//! One module per family of methods, each consuming a merged field. `names` holds the method
//! names and the registry that refuses two methods with one name, `method` assembles one method,
//! `item` writes the item, and `views` writes the impls of the view traits for the item itself.

mod ctors;
mod debug;
mod default;
mod enums;
mod getters;
mod item;
mod method;
mod names;
mod options;
mod setters;
mod views;

use proc_macro2::{Ident, Span, TokenStream, TokenTree};
use quote::quote;
use syn::{Attribute, ExprPath, Generics, Index, Meta, Path, Type, Visibility};

use crate::{
  ModelError, Rule, Site,
  model::{EnumModel, FieldIdent, FieldModel, FieldShape, StructModel, StructShape},
};

use self::names::{Registry, unraw};

impl StructModel {
  /// Emits the impls of the struct and nothing else: its methods, then the impls of the view
  /// traits for the struct itself ([`view_impl`](Self::view_impl)).
  ///
  /// This is the mode of a derive, which cannot re-emit the item.
  ///
  /// # Errors
  ///
  /// The first rule the struct breaks: [`check`](Self::check), then two methods with one name.
  pub fn emit_impls(&self) -> Result<TokenStream, ModelError> {
    let tokens = self.emit_impls_tokens()?;
    debug::emit(self.debug(), &tokens);
    Ok(tokens)
  }

  /// Emits the whole item, the struct with its attributes, derives and docs and each field
  /// private with its docs, `cfg`s and attributes, and then [`emit_impls`](Self::emit_impls).
  ///
  /// This is the mode of a code generator that writes the type itself.
  ///
  /// # Errors
  ///
  /// The same as [`emit_impls`](Self::emit_impls).
  pub fn emit_item(&self) -> Result<TokenStream, ModelError> {
    let impls = self.emit_impls_tokens()?;
    let item = item::struct_item(self);
    let tokens = quote! {
      #item
      #impls
    };
    debug::emit(self.debug(), &tokens);
    Ok(tokens)
  }

  fn emit_impls_tokens(&self) -> Result<TokenStream, ModelError> {
    self.check()?;
    let fields = self.merge_fields()?;
    let item_cfgs = existence_cfgs(self.item_attrs());
    let has_deprecated_field = fields.iter().any(|field| {
      field
        .attrs()
        .iter()
        .any(|attr| attr.path().is_ident("deprecated"))
    });
    let item = ItemCx {
      crate_path: self.crate_path(),
      generics: self.generics(),
      vis: self.vis(),
      has_deprecated_field,
    };
    let all_field_cfgs: Vec<Vec<TokenStream>> = fields
      .iter()
      .map(|field| existence_cfgs(field.cfgs().iter().chain(field.attrs())))
      .collect();
    let field_cxs: Vec<FieldCx<'_>> = fields
      .iter()
      .enumerate()
      .map(|(index, field)| {
        let needs_tuple_layout = self.shape() == StructShape::Tuple
          && all_field_cfgs[..index].iter().any(|cfgs| !cfgs.is_empty());
        FieldCx {
          item: &item,
          index,
          field,
          stem: stem(field, self.shape(), fields.len()),
          cfgs: all_field_cfgs[index].clone(),
          tuple_layout_cfgs: needs_tuple_layout.then(|| all_field_cfgs.clone()),
        }
      })
      .collect();
    let methods = self.emit_methods(&field_cxs, &item_cfgs)?;
    let default = default::emit(self, &field_cxs, &item_cfgs)?;
    let views = views::emit(
      self.ident(),
      self.generics(),
      self.crate_path(),
      self.view_impl(),
      &item_cfgs,
    );
    Ok(quote! {
      #methods
      #default
      #views
    })
  }

  /// Writes the inherent impl: default helpers, constructors, and every method of every merged
  /// field, in field order.
  fn emit_methods(
    &self,
    fields: &[FieldCx<'_>],
    item_cfgs: &[TokenStream],
  ) -> Result<TokenStream, ModelError> {
    let mut registry = Registry::default();
    let mut methods = Vec::new();
    for cx in fields {
      options::emit(cx, &mut registry, &mut methods)?;
    }
    ctors::emit(self, fields, &mut registry, &mut methods)?;
    for cx in fields {
      getters::emit(cx, &mut registry, &mut methods)?;
      setters::emit(cx, &mut registry, &mut methods)?;
    }
    if methods.is_empty() {
      return Ok(TokenStream::new());
    }
    let ident = self.ident();
    let lifetimes = lifetime_allows(self.generics());
    let (impl_generics, ty_generics, where_clause) = self.generics().split_for_impl();
    Ok(quote! {
      #(#item_cfgs)*
      #lifetimes
      impl #impl_generics #ident #ty_generics #where_clause {
        #(#methods)*
      }
    })
  }
}

impl EnumModel {
  /// Emits the impls of the enum and nothing else: the impls of the view traits for the enum
  /// itself ([`view_impl`](Self::view_impl)).
  ///
  /// This is the mode of a derive, which cannot re-emit the item.
  ///
  /// # Errors
  ///
  /// The first rule the enum breaks: [`check`](Self::check).
  pub fn emit_impls(&self) -> Result<TokenStream, ModelError> {
    let tokens = self.emit_impls_tokens()?;
    debug::emit(self.debug(), &tokens);
    Ok(tokens)
  }

  /// Emits the whole item, the enum with its attributes, derives and docs and each variant with
  /// its docs, `cfg`s and attributes, and then [`emit_impls`](Self::emit_impls).
  ///
  /// This is the mode of a code generator that writes the type itself.
  ///
  /// # Errors
  ///
  /// The same as [`emit_impls`](Self::emit_impls).
  pub fn emit_item(&self) -> Result<TokenStream, ModelError> {
    let impls = self.emit_impls_tokens()?;
    let item = item::enum_item(self);
    let tokens = quote! {
      #item
      #impls
    };
    debug::emit(self.debug(), &tokens);
    Ok(tokens)
  }

  fn emit_impls_tokens(&self) -> Result<TokenStream, ModelError> {
    self.check()?;
    let item_cfgs = existence_cfgs(self.item_attrs());
    let helpers = enums::emit(self, &item_cfgs)?;
    let views = views::emit(
      self.ident(),
      self.generics(),
      self.crate_path(),
      self.view_impl(),
      &item_cfgs,
    );
    Ok(quote! {
      #helpers
      #views
    })
  }
}

/// What every method of an item reads from the item.
pub(crate) struct ItemCx<'a> {
  /// The path of the vitrina runtime.
  pub crate_path: &'a Path,
  /// The item's generics.
  pub generics: &'a Generics,
  /// The item's visibility, the default of every method.
  pub vis: &'a Visibility,
  /// Whether any field on the struct carries `#[deprecated]`.
  pub has_deprecated_field: bool,
}

/// What every method of a field reads from the field: the merged field, its existence `cfg`s,
/// optional tuple-layout pattern metadata, and the stem of its method names.
pub(crate) struct FieldCx<'a> {
  /// The item the field belongs to.
  pub item: &'a ItemCx<'a>,
  /// The field's position.
  pub index: usize,
  /// The merged field.
  pub field: &'a FieldModel,
  /// The stem of the field's method names, or `None` for a field of a tuple struct with several
  /// fields and no `rename`.
  pub stem: Option<String>,
  /// Existence `#[cfg(...)]` attributes from `field.cfgs()` and `field.attrs()`, including
  /// `cfg(...)` nested inside `cfg_attr(...)`.
  pub cfgs: Vec<TokenStream>,
  /// For a tuple-struct field preceded by at least one `cfg`-gated field, the existence `cfg`s of
  /// every field in declaration order. `None` when direct `self.x` / `self.N` access is always
  /// valid.
  pub tuple_layout_cfgs: Option<Vec<Vec<TokenStream>>>,
}

impl FieldCx<'_> {
  /// Returns the site of the field.
  pub(crate) fn site(&self) -> Site {
    Site::field(
      self.index,
      match self.field.ident() {
        FieldIdent::Named(name) => Some(name.clone()),
        FieldIdent::Index(_) => None,
      },
    )
  }

  /// Returns the stem of the field's method names.
  ///
  /// # Errors
  ///
  /// [`Rule::TupleFieldNeedsRename`], for a field that has none.
  pub(crate) fn stem(&self) -> Result<&str, ModelError> {
    self
      .stem
      .as_deref()
      .ok_or_else(|| ModelError::new(self.site(), Rule::TupleFieldNeedsRename))
  }

  /// Returns the span the field's methods are named at: the field's own name, if it has one.
  pub(crate) fn span(&self) -> Span {
    match self.field.ident() {
      FieldIdent::Named(name) => name.span(),
      FieldIdent::Index(_) => Span::call_site(),
    }
  }

  /// Returns the field's type.
  pub(crate) fn ty(&self) -> &Type {
    self.field.ty()
  }

  /// Returns `self.x`, or `self.0`.
  pub(crate) fn access(&self) -> TokenStream {
    match self.field.ident() {
      FieldIdent::Named(name) => quote!(self.#name),
      FieldIdent::Index(position) => {
        let position = Index::from(*position as usize);
        quote!(self.#position)
      }
    }
  }

  /// Returns whether the field says it is an `Option`.
  pub(crate) fn is_option(&self) -> bool {
    matches!(self.field.shape(), FieldShape::Option(_))
  }

  /// Returns the field's existence `#[cfg(...)]` attributes, which every method of the field
  /// carries.
  pub(crate) fn cfgs(&self) -> &[TokenStream] {
    &self.cfgs
  }

  /// Returns whether accessing this field destructures a tuple struct because an earlier field is
  /// `cfg`-gated.
  pub(crate) fn uses_tuple_pattern(&self) -> bool {
    self.tuple_layout_cfgs.is_some()
  }

  /// Builds a tuple-struct destructuring pattern matching the active field layout with `binding`
  /// at `self.index` and `#[cfg(...)] _` at every other position.
  fn tuple_pattern(&self, all_cfgs: &[Vec<TokenStream>], binding: TokenStream) -> TokenStream {
    let pats = all_cfgs.iter().enumerate().map(|(i, cfgs)| {
      if i == self.index {
        binding.clone()
      } else {
        quote!(#(#cfgs)* _)
      }
    });
    quote!(Self(#(#pats),*))
  }

  /// Emits a method body that reads or mutably borrows this field as a reference (`&F` or `&mut F`)
  /// and passes that reference expression to `make`.
  pub(crate) fn ref_body(
    &self,
    write: bool,
    avoid: Option<&ExprPath>,
    make: impl FnOnce(TokenStream) -> TokenStream,
  ) -> TokenStream {
    match &self.tuple_layout_cfgs {
      None => {
        let access = self.access();
        let place = if write {
          quote!(&mut #access)
        } else {
          quote!(&#access)
        };
        make(place)
      }
      Some(all_cfgs) => {
        let var = fresh_ident("__vitrina_field", avoid);
        let bind = if write {
          quote!(ref mut #var)
        } else {
          quote!(ref #var)
        };
        let pat = self.tuple_pattern(all_cfgs, bind);
        let expr = make(quote!(#var));
        quote! {
          let #pat = *self;
          #expr
        }
      }
    }
  }

  /// Emits a method body that returns a copy of this field from `&self`.
  pub(crate) fn copy_body(&self) -> TokenStream {
    match &self.tuple_layout_cfgs {
      None => self.access(),
      Some(all_cfgs) => {
        let pat = self.tuple_pattern(all_cfgs, quote!(ref __vitrina_field));
        quote! {
          let #pat = *self;
          *__vitrina_field
        }
      }
    }
  }

  /// Emits a method body that moves this field out of `self` by value.
  pub(crate) fn into_body(&self) -> TokenStream {
    match &self.tuple_layout_cfgs {
      None => self.access(),
      Some(all_cfgs) => {
        let pat = self.tuple_pattern(all_cfgs, quote!(mut __vitrina_field));
        quote! {
          #[allow(unused_mut)]
          let #pat = self;
          __vitrina_field
        }
      }
    }
  }

  /// Emits a `const`-capable `Option` projection calling `func` on a borrowed inner value without
  /// allowing an in-scope constant to capture the pattern or a local binding to shadow `func`.
  pub(crate) fn match_option_body(
    &self,
    write: bool,
    func: &ExprPath,
    assertion: TokenStream,
  ) -> TokenStream {
    let inner = fresh_ident("__vitrina_inner", Some(func));
    let inner_pat = if write {
      quote!(ref mut #inner)
    } else {
      quote!(ref #inner)
    };
    match &self.tuple_layout_cfgs {
      None => {
        let access = self.access();
        quote! {
          #assertion
          match #access {
            ::core::option::Option::Some(#inner_pat) => {
              ::core::option::Option::Some(#func(#inner))
            }
            ::core::option::Option::None => ::core::option::Option::None,
          }
        }
      }
      Some(all_cfgs) => {
        let var = fresh_ident("__vitrina_field", Some(func));
        let bind = if write {
          quote!(ref mut #var)
        } else {
          quote!(ref #var)
        };
        let pat = self.tuple_pattern(all_cfgs, bind);
        quote! {
          #assertion
          let #pat = *self;
          match *#var {
            ::core::option::Option::Some(#inner_pat) => {
              ::core::option::Option::Some(#func(#inner))
            }
            ::core::option::Option::None => ::core::option::Option::None,
          }
        }
      }
    }
  }

  /// Emits a statement assigning `rhs` to this field, releasing any mutable borrow of `self`
  /// before `self` is returned.
  pub(crate) fn assign_stmt(
    &self,
    consuming: bool,
    avoid: Option<&ExprPath>,
    rhs: TokenStream,
  ) -> TokenStream {
    match &self.tuple_layout_cfgs {
      None => {
        let access = self.access();
        quote!(#access = #rhs;)
      }
      Some(all_cfgs) => {
        let var = fresh_ident("__vitrina_field", avoid);
        let pat = self.tuple_pattern(all_cfgs, quote!(ref mut #var));
        let scrutinee = if consuming {
          quote!(self)
        } else {
          quote!(*self)
        };
        quote! {
          {
            let #pat = #scrutinee;
            *#var = #rhs;
          }
        }
      }
    }
  }

  /// Emits a statement that mutably borrows this field as `&mut F`, runs the statement built by
  /// `make`, and releases the borrow before `self` is returned.
  pub(crate) fn mutate_stmt(
    &self,
    consuming: bool,
    make: impl FnOnce(TokenStream) -> TokenStream,
  ) -> TokenStream {
    match &self.tuple_layout_cfgs {
      None => {
        let access = self.access();
        make(quote!(&mut #access))
      }
      Some(all_cfgs) => {
        let pat = self.tuple_pattern(all_cfgs, quote!(ref mut __vitrina_field));
        let scrutinee = if consuming {
          quote!(self)
        } else {
          quote!(*self)
        };
        let stmt = make(quote!(__vitrina_field));
        quote! {
          {
            let #pat = #scrutinee;
            #stmt
          }
        }
      }
    }
  }

  /// Emits a statement that verifies the field is `bool` and flips it in place.
  pub(crate) fn toggle_stmt(&self) -> TokenStream {
    match &self.tuple_layout_cfgs {
      None => {
        let access = self.access();
        quote! {
          let _: &::core::primitive::bool = &#access;
          #access = !#access;
        }
      }
      Some(all_cfgs) => {
        let pat = self.tuple_pattern(all_cfgs, quote!(ref mut __vitrina_field));
        quote! {
          {
            let #pat = *self;
            let _: &mut ::core::primitive::bool = __vitrina_field;
            *__vitrina_field = !*__vitrina_field;
          }
        }
      }
    }
  }
}

/// Returns `base` (with `_` appended as needed) so that it does not shadow a single-segment
/// function path in the value namespace.
pub(crate) fn fresh_ident(base: &str, avoid: Option<&ExprPath>) -> Ident {
  let mut name = base.to_owned();
  if let Some(expr_path) = avoid {
    if expr_path.qself.is_none()
      && expr_path.path.leading_colon.is_none()
      && expr_path.path.segments.len() == 1
    {
      let seg = unraw(&expr_path.path.segments[0].ident);
      while name == seg {
        name.push('_');
      }
    }
  }
  Ident::new(&name, Span::call_site())
}

/// Returns the `#[cfg(...)]` attributes governing whether an item, field or variant exists,
/// extracting direct `#[cfg(...)]` attributes and any `cfg(...)` nested inside `#[cfg_attr(...)]`
/// (recursively).
pub(crate) fn existence_cfgs<'a>(
  attrs: impl IntoIterator<Item = &'a Attribute>,
) -> Vec<TokenStream> {
  let mut out = Vec::new();
  for attr in attrs {
    if let Meta::List(list) = &attr.meta {
      if list.path.is_ident("cfg") {
        let pred = &list.tokens;
        out.push(quote!(#[cfg(#pred)]));
      } else if list.path.is_ident("cfg_attr") {
        for pred in cfg_attr_existence_preds(&list.tokens) {
          out.push(quote!(#[cfg(#pred)]));
        }
      }
    }
  }
  out
}

/// Extracts existence predicates from `cfg_attr(cond, attr1, attr2, ...)`.
///
/// An inner `cfg(pred)` applies only when `cond` holds, so the target exists iff
/// `any(not(cond), pred)`. Nested `cfg_attr` attributes compose the same way.
fn cfg_attr_existence_preds(tokens: &TokenStream) -> Vec<TokenStream> {
  let mut segments = split_top_level_commas(tokens);
  if segments.len() < 2 {
    return Vec::new();
  }
  let cond = segments.remove(0);
  if cond.is_empty() {
    return Vec::new();
  }
  let mut preds = Vec::new();
  for segment in segments {
    if segment.is_empty() {
      continue;
    }
    let Ok(Meta::List(list)) = syn::parse2::<Meta>(segment) else {
      continue;
    };
    if list.path.is_ident("cfg") {
      let inner = &list.tokens;
      preds.push(quote!(any(not(#cond), #inner)));
    } else if list.path.is_ident("cfg_attr") {
      for inner in cfg_attr_existence_preds(&list.tokens) {
        preds.push(quote!(any(not(#cond), #inner)));
      }
    }
  }
  preds
}

/// Splits `tokens` on top-level commas, keeping grouped token trees intact.
fn split_top_level_commas(tokens: &TokenStream) -> Vec<TokenStream> {
  let mut parts = Vec::new();
  let mut current = Vec::new();
  for tt in tokens.clone() {
    match &tt {
      TokenTree::Punct(p) if p.as_char() == ',' => {
        parts.push(current.into_iter().collect());
        current = Vec::new();
      }
      _ => current.push(tt),
    }
  }
  parts.push(current.into_iter().collect());
  parts
}

/// The stem of a field's method names: its `rename`, or its name, or `inner` for the only field of
/// a newtype.
fn stem(field: &FieldModel, shape: StructShape, field_count: usize) -> Option<String> {
  if let Some(rename) = field.rename() {
    return Some(unraw(rename));
  }
  match field.ident() {
    FieldIdent::Named(name) => Some(unraw(name)),
    FieldIdent::Index(_) if shape == StructShape::Tuple && field_count == 1 => {
      Some("inner".to_owned())
    }
    FieldIdent::Index(_) => None,
  }
}

/// The lints that an impl of an item with a lifetime parameter can trip, and the user cannot fix:
/// the impl may use the lifetime once, in the type it is written for. An item with none needs no
/// attribute.
pub(crate) fn lifetime_allows(generics: &Generics) -> Option<TokenStream> {
  generics
    .lifetimes()
    .next()
    .map(|_| quote!(#[allow(single_use_lifetimes, clippy::needless_lifetimes)]))
}
