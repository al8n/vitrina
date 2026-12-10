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

use std::collections::BTreeMap;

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
    let item_cfgs = existence_cfgs(&[self.item_attrs()]);
    let item = ItemCx {
      crate_path: self.crate_path(),
      generics: self.generics(),
      vis: self.vis(),
    };
    let all_field_preds: Vec<Vec<TokenStream>> = fields
      .iter()
      .map(|field| existence_predicates(&[field.cfgs(), field.attrs()]))
      .collect();
    let field_cxs: Vec<FieldCx<'_>> = fields
      .iter()
      .enumerate()
      .map(|(index, field)| {
        let cfgs = preds_to_cfgs(&all_field_preds[index]);
        let tuple_shift = (self.shape() == StructShape::Tuple)
          .then(|| TupleShift::from_preceding(&all_field_preds[..index]))
          .flatten();
        FieldCx {
          item: &item,
          index,
          field,
          stem: stem(field, self.shape(), fields.len()),
          cfgs,
          tuple_shift,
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
    let item_cfgs = existence_cfgs(&[self.item_attrs()]);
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
}

/// Active-index metadata for a tuple-struct field preceded by at least one `cfg`-gated field.
pub(crate) struct TupleShift {
  /// Number of unconditional fields before this field.
  base: usize,
  /// Distinct preceding existence predicates paired with how many preceding fields carry each.
  gated: Vec<(TokenStream, usize)>,
}

#[derive(Clone, Copy)]
enum TupleAccess {
  Ref,
  Mut,
  Move,
}

impl TupleShift {
  /// Maximum number of distinct preceding `cfg` predicates emitted as a direct `match ()` table;
  /// larger counts use a linear `#[cfg]`-gated local macro chain to avoid exponential expansion.
  const DIRECT_MATCH_LIMIT: usize = 4;

  fn from_preceding(preceding: &[Vec<TokenStream>]) -> Option<Self> {
    let mut base = 0usize;
    let mut gated: Vec<(String, TokenStream, usize)> = Vec::new();
    for preds in preceding {
      if preds.is_empty() {
        base += 1;
        continue;
      }
      let combined = if preds.len() == 1 {
        preds[0].clone()
      } else {
        quote!(all(#(#preds),*))
      };
      let key = combined.to_string();
      match gated.iter_mut().find(|(k, _, _)| *k == key) {
        Some((_, _, count)) => *count += 1,
        None => gated.push((key, combined, 1)),
      }
    }
    if gated.is_empty() {
      return None;
    }
    Some(Self {
      base,
      gated: gated
        .into_iter()
        .map(|(_, pred, count)| (pred, count))
        .collect(),
    })
  }

  fn uses_direct_match(&self) -> bool {
    self.gated.len() <= Self::DIRECT_MATCH_LIMIT
  }

  /// Groups every active/inactive combination of `self.gated` by the resulting active tuple index.
  fn cfg_arms(&self) -> Vec<(TokenStream, usize)> {
    let k = self.gated.len();
    let mut by_index: BTreeMap<usize, Vec<TokenStream>> = BTreeMap::new();
    for mask in 0..(1usize << k) {
      let mut idx = self.base;
      let mut terms = Vec::with_capacity(k);
      for (bit, (pred, count)) in self.gated.iter().enumerate() {
        if (mask & (1usize << bit)) != 0 {
          idx += *count;
          terms.push(pred.clone());
        } else {
          terms.push(quote!(not(#pred)));
        }
      }
      let conj = if terms.len() == 1 {
        terms.pop().expect("non-empty")
      } else {
        quote!(all(#(#terms),*))
      };
      by_index.entry(idx).or_default().push(conj);
    }
    by_index
      .into_iter()
      .map(|(idx, mut conjs)| {
        let pred = if conjs.len() == 1 {
          conjs.pop().expect("non-empty")
        } else {
          quote!(any(#(#conjs),*))
        };
        (quote!(#[cfg(#pred)]), idx)
      })
      .collect()
  }

  /// Emits a `match ()` whose `#[cfg]`-gated arms receive `self.<active_index>` for every
  /// reachable index.
  fn direct_match(&self, make_arm: impl Fn(TokenStream) -> TokenStream) -> TokenStream {
    let arms = self.cfg_arms().into_iter().map(|(cfg, idx)| {
      let pos = Index::from(idx);
      let arm_body = make_arm(quote!(self.#pos));
      quote! {
        #cfg
        () => #arm_body,
      }
    });
    // Only one arm survives `#[cfg]` stripping, so `clippy::match_single_binding` is a false
    // positive here.
    quote! {
      #[allow(clippy::match_single_binding)]
      match () {
        #(#arms)*
      }
    }
  }

  /// Emits a linear-depth `#[cfg]`-gated local macro chain resolving the active tuple index
  /// without enumerating `2^k` combinations.
  fn macro_expr(&self, kind: TupleAccess) -> TokenStream {
    let max_extra: usize = self.gated.iter().map(|(_, count)| *count).sum();
    let at_arms = (0..=max_extra).map(|offset| {
      let marks = vec![quote!(@); offset];
      let pos = Index::from(self.base + offset);
      let access = match kind {
        TupleAccess::Ref => quote!(&$this.#pos),
        TupleAccess::Mut => quote!(&mut $this.#pos),
        TupleAccess::Move => quote!($this.#pos),
      };
      quote!(($this:expr; #(#marks)*) => { #access };)
    });
    let at_def = quote! {
      macro_rules! __vitrina_at {
        #(#at_arms)*
      }
    };
    let k = self.gated.len();
    let mut step_defs = Vec::with_capacity(k);
    for j in (0..k).rev() {
      let step_ident = Ident::new(&format!("__vitrina_s{j}"), Span::call_site());
      let next_ident = if j + 1 == k {
        Ident::new("__vitrina_at", Span::call_site())
      } else {
        Ident::new(&format!("__vitrina_s{}", j + 1), Span::call_site())
      };
      let (pred, count) = &self.gated[j];
      let add = vec![quote!(@); *count];
      step_defs.push(quote! {
        #[cfg(#pred)]
        macro_rules! #step_ident {
          ($this:expr; $($t:tt)*) => {
            #next_ident!($this; $($t)* #(#add)*)
          };
        }
        #[cfg(not(#pred))]
        macro_rules! #step_ident {
          ($this:expr; $($t:tt)*) => {
            #next_ident!($this; $($t)*)
          };
        }
      });
    }
    quote! {
      {
        #at_def
        #(#step_defs)*
        __vitrina_s0!(self;)
      }
    }
  }
}

/// What every method of a field reads from the field: the merged field, its existence `cfg`s,
/// optional tuple-shift dispatch metadata, and the stem of its method names.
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
  /// Active-index shift metadata for a tuple-struct field preceded by at least one `cfg`-gated
  /// field. `None` when direct `self.x` / `self.N` access is unconditionally valid.
  pub tuple_shift: Option<TupleShift>,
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

  /// Emits a method body that reads or mutably borrows this field as a reference (`&F` or `&mut F`)
  /// and passes that reference expression to `make`.
  pub(crate) fn ref_body(
    &self,
    write: bool,
    make: impl Fn(TokenStream) -> TokenStream,
  ) -> TokenStream {
    match &self.tuple_shift {
      None => {
        let access = self.access();
        let place = if write {
          quote!(&mut #access)
        } else {
          quote!(&#access)
        };
        make(place)
      }
      Some(shift) if shift.uses_direct_match() => shift.direct_match(|access| {
        let place = if write {
          quote!(&mut #access)
        } else {
          quote!(&#access)
        };
        make(place)
      }),
      Some(shift) => {
        let place = shift.macro_expr(if write {
          TupleAccess::Mut
        } else {
          TupleAccess::Ref
        });
        make(place)
      }
    }
  }

  /// Emits a method body that returns a copy of this field from `&self`.
  pub(crate) fn copy_body(&self) -> TokenStream {
    match &self.tuple_shift {
      None => self.access(),
      Some(shift) if shift.uses_direct_match() => shift.direct_match(|access| access),
      Some(shift) => {
        let place = shift.macro_expr(TupleAccess::Ref);
        quote!(*#place)
      }
    }
  }

  /// Emits a method body that moves this field out of `self` by value.
  pub(crate) fn move_body(&self) -> TokenStream {
    match &self.tuple_shift {
      None => self.access(),
      Some(shift) if shift.uses_direct_match() => shift.direct_match(|access| access),
      Some(shift) => shift.macro_expr(TupleAccess::Move),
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
    let match_over = |scrutinee: TokenStream| {
      quote! {
        match #scrutinee {
          ::core::option::Option::Some(#inner_pat) => {
            ::core::option::Option::Some(#func(#inner))
          }
          ::core::option::Option::None => ::core::option::Option::None,
        }
      }
    };
    let body = match &self.tuple_shift {
      None => match_over(self.access()),
      Some(shift) if shift.uses_direct_match() => shift.direct_match(match_over),
      Some(shift) => {
        let place = shift.macro_expr(if write {
          TupleAccess::Mut
        } else {
          TupleAccess::Ref
        });
        match_over(quote!(*#place))
      }
    };
    quote! {
      #assertion
      #body
    }
  }

  /// Emits a statement assigning `rhs` to this field.
  pub(crate) fn assign_stmt(&self, rhs: TokenStream) -> TokenStream {
    match &self.tuple_shift {
      None => {
        let access = self.access();
        quote!(#access = #rhs;)
      }
      Some(shift) if shift.uses_direct_match() => shift.direct_match(|access| {
        quote! {
          {
            #access = #rhs;
          }
        }
      }),
      Some(shift) => {
        let place = shift.macro_expr(TupleAccess::Mut);
        quote!(*#place = #rhs;)
      }
    }
  }

  /// Emits a statement that mutably borrows this field as `&mut F` and runs `make`.
  pub(crate) fn mutate_stmt(&self, make: impl Fn(TokenStream) -> TokenStream) -> TokenStream {
    match &self.tuple_shift {
      None => {
        let access = self.access();
        make(quote!(&mut #access))
      }
      Some(shift) if shift.uses_direct_match() => shift.direct_match(|access| {
        let stmt = make(quote!(&mut #access));
        quote! {
          {
            #stmt
          }
        }
      }),
      Some(shift) => {
        let place = shift.macro_expr(TupleAccess::Mut);
        make(place)
      }
    }
  }

  /// Emits a statement that verifies the field is `bool` and flips it in place.
  pub(crate) fn toggle_stmt(&self) -> TokenStream {
    match &self.tuple_shift {
      None => {
        let access = self.access();
        quote! {
          let _: &::core::primitive::bool = &#access;
          #access = !#access;
        }
      }
      Some(shift) if shift.uses_direct_match() => shift.direct_match(|access| {
        quote! {
          {
            let _: &::core::primitive::bool = &#access;
            #access = !#access;
          }
        }
      }),
      Some(shift) => {
        let place = shift.macro_expr(TupleAccess::Mut);
        quote! {
          #[allow(unused_mut)]
          let mut __vitrina_flag: &mut ::core::primitive::bool = #place;
          *__vitrina_flag = !*__vitrina_flag;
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

/// Wraps raw existence predicates as `#[cfg(...)]` attributes.
fn preds_to_cfgs(preds: &[TokenStream]) -> Vec<TokenStream> {
  preds.iter().map(|pred| quote!(#[cfg(#pred)])).collect()
}

/// Returns the `#[cfg(...)]` attributes governing whether an item, field or variant exists,
/// extracting direct `#[cfg(...)]` attributes and any `cfg(...)` nested inside `#[cfg_attr(...)]`
/// (recursively).
pub(crate) fn existence_cfgs(slices: &[&[Attribute]]) -> Vec<TokenStream> {
  preds_to_cfgs(&existence_predicates(slices))
}

/// Extracts the raw `cfg` predicates governing whether an item, field or variant exists.
pub(crate) fn existence_predicates(slices: &[&[Attribute]]) -> Vec<TokenStream> {
  let mut out = Vec::new();
  for attrs in slices {
    for attr in *attrs {
      if let Meta::List(list) = &attr.meta {
        if list.path.is_ident("cfg") {
          out.push(list.tokens.clone());
        } else if list.path.is_ident("cfg_attr") {
          out.extend(cfg_attr_existence_preds(&list.tokens));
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
