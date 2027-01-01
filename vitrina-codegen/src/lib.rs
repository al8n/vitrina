//! The vitrina model and its emitters.
//!
//! This crate accepts a model directly and emits tokens. The model is plain values, with `syn`
//! types where Rust syntax must be carried. The emitters turn it into the impls of a type or the
//! whole item. The attribute grammar parses `#[view(...)]` into a model. The derive and external
//! code generators use the model, and generators can build it directly. The `debug` feature adds
//! `prettyplease` to print the emitted code.
//!
//! A model is built before inheritance: an item holds its type-level entries beside its fields'
//! or variants' own, and [`StructModel::merge_field`] and [`EnumModel::merge_variant`] merge
//! them. A rule that a model breaks is a [`ModelError`], which names the [`Rule`] and the
//! [`Site`], and carries no span.
//!
//! # Emitting
//!
//! There are two modes, on [`StructModel`] and on [`EnumModel`]. `emit_impls` writes the impls of
//! the item and nothing else, which is all a derive can do, since a derive cannot re-emit the item.
//! `emit_item` writes the item first, with its docs, derives and attributes and each field or
//! variant with its own, and then the same impls: the mode of a code generator that writes the
//! type itself. Both check the model against every rule first.
//!
//! [`VariantStructs`] is another model, of an enum alone: its `emit_item` writes the enum with a
//! struct in each variant that had named fields, and the structs, which derive `View`.
//!
//! Generated code never uses method-call syntax on the runtime and never a relative path, so
//! nothing in the user's scope can change what it means: every runtime name goes through the
//! model's crate path, and every other one is absolute. A field's getters are `const fn`s through
//! the runtime's viewers where the model asks for `const`, and none carries a clause on the
//! field's type except the runtime path of a field whose type names a parameter of the item, a
//! lifetime included.
//!
//! Two limits belong to the language. A getter that takes a reference is refused by rustc on a
//! `#[repr(packed)]` struct (E0793), so such a struct takes `by = copy`; `replace` and `take`
//! borrow the field through `&mut self.x` as well, so rustc refuses them on a packed struct too
//! (E0793). And `into_x` moves out of `self`, which a type with a `Drop` impl refuses (E0509).
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod emit;
mod error;
mod model;

/// Internal syntax validation shared with the grammar.
#[doc(hidden)]
pub mod __private {
  use proc_macro2::{TokenStream, TokenTree};
  use syn::{
    Meta, Token,
    parse::{ParseStream, Parser, discouraged::Speculative},
    punctuated::Punctuated,
  };

  pub use crate::{
    emit::names::{explicit_method_ident, ident_key, method_ident},
    model::merge::{PathRef, check_path, first_reserved, first_string_suffix},
  };

  /// The predicate and parsed entries of a `cfg_attr(...)`.
  #[doc(hidden)]
  pub struct CfgAttr {
    /// The original predicate tokens.
    pub predicate: TokenStream,
    /// The separator after the predicate, if present.
    pub comma: Option<TokenTree>,
    /// The parsed attribute entries.
    pub metas: Punctuated<Meta, Token![,]>,
    /// Whether the entire metadata tail parsed without recovery.
    pub complete: bool,
  }

  /// Separates the opaque predicate from the metadata in `cfg_attr(...)`.
  #[doc(hidden)]
  pub fn parse_cfg_attr(tokens: &TokenStream) -> CfgAttr {
    let mut predicate = TokenStream::new();
    let mut iter = tokens.clone().into_iter();
    while let Some(token) = iter.next() {
      if matches!(&token, TokenTree::Punct(punct) if punct.as_char() == ',') {
        let rest: TokenStream = iter.collect();
        let parsed = Punctuated::<Meta, Token![,]>::parse_terminated.parse2(rest.clone());
        let (metas, complete) = match parsed {
          Ok(metas) => (metas, true),
          Err(_) => (recover_metas.parse2(rest).unwrap_or_default(), false),
        };
        return CfgAttr {
          predicate,
          comma: Some(token),
          metas,
          complete,
        };
      }
      predicate.extend([token]);
    }
    CfgAttr {
      predicate,
      comma: None,
      metas: Punctuated::new(),
      complete: true,
    }
  }

  /// Keeps valid siblings when a malformed nested entry cannot be parsed.
  fn recover_metas(input: ParseStream<'_>) -> syn::Result<Punctuated<Meta, Token![,]>> {
    let mut metas = Punctuated::new();
    while !input.is_empty() {
      let candidate = input.fork();
      match candidate.parse::<Meta>() {
        Ok(meta) if candidate.is_empty() || candidate.peek(Token![,]) => {
          input.advance_to(&candidate);
          metas.push_value(meta);
          if !input.is_empty() {
            metas.push_punct(input.parse()?);
          }
        }
        _ => {
          while !input.is_empty() && !input.peek(Token![,]) {
            let _: TokenTree = input.parse()?;
          }
          if !input.is_empty() {
            let _: Token![,] = input.parse()?;
          }
        }
      }
    }
    Ok(metas)
  }
}

pub use error::{
  EntrySite, FieldSite, ModelError, NameCollision, Rule, Site, StringCollision, Target, VariantSite,
};
pub use model::{
  AsStrSpec, Callable, ClearSpec, CommonOptions, Conversion, CtorArg, CtorModel, CtorRole,
  DebugOut, DefaultConstSpec, DefaultFnSpec, DefaultMode, DefaultModel, DefaultSource,
  DefaultSources, EnumModel, Families, Family, FieldDefault, FieldIdent, FieldModel, FieldShape,
  FnConversion, FromStrMode, FromStrSpec, GeneratedParam, GetterSpec, Init, IntoSpec, IsSpec,
  ItemModel, MapMethodSpec, MapRow, MapShape, MapTable, MaybeSetSpec, MaybeWithSpec, MutSpec,
  OptionalCollection, OptionalMapMethodSpec, OptionalMapRow, OptionalMapTable,
  OptionalSeqMethodSpec, OptionalSeqRow, OptionalSeqTable, OptionalSetMethodSpec, OptionalSetRow,
  OptionalSetTable, OptionalShape, PinnedView, RefMutSpec, RefSpec, RenameRule, ReplaceSpec,
  SeqKey, SeqMethodSpec, SeqShape, SeqTable, SetIfSpec, SetMethodSpec, SetRow, SetShape, SetTable,
  SetterSpec, ShapeWord, StructModel, StructShape, TakeSpec, ToggleSpec, TryIntoConversion,
  TryUnwrapSpec, UnwrapSpec, UpdateSpec, VariantFamilies, VariantFamily, VariantModel,
  VariantShape, VariantStructSpec, VariantStructs, ViewImpl, ViewSpec, WithIfSpec, WithSpec,
  WithoutSpec,
};
