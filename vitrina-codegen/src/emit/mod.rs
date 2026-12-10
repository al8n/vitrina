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

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{Attribute, Generics, Index, Path, Type, Visibility};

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
    let item = ItemCx {
      crate_path: self.crate_path(),
      generics: self.generics(),
      vis: self.vis(),
    };
    let field_cxs: Vec<FieldCx<'_>> = fields
      .iter()
      .enumerate()
      .map(|(index, field)| FieldCx {
        item: &item,
        index,
        field,
        stem: stem(field, self.shape(), fields.len()),
      })
      .collect();
    let methods = self.emit_methods(&field_cxs)?;
    let default = default::emit(self, &field_cxs)?;
    let views = views::emit(
      self.ident(),
      self.generics(),
      self.crate_path(),
      self.view_impl(),
    );
    Ok(quote! {
      #methods
      #default
      #views
    })
  }

  /// Writes the inherent impl: default helpers, constructors, and every method of every merged
  /// field, in field order.
  fn emit_methods(&self, fields: &[FieldCx<'_>]) -> Result<TokenStream, ModelError> {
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
    let helpers = enums::emit(self)?;
    let views = views::emit(
      self.ident(),
      self.generics(),
      self.crate_path(),
      self.view_impl(),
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
}

/// What every method of a field reads from the field: the merged field, and the stem of its
/// method names.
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

  /// Returns the field's `cfg`s, which every method of the field carries.
  pub(crate) fn cfgs(&self) -> &[Attribute] {
    self.field.cfgs()
  }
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
