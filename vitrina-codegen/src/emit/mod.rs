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
//! One module per family of methods, each consuming a merged field; `tables` holds the rows of the
//! `map`, `set`, and optional-collection tables. `names` holds the method names and the registry
//! that refuses two
//! methods with one name, `method` assembles one method, `item` writes the item, and `views` writes
//! the impls of the view traits for the item itself. `variants` stands apart: it rewrites an enum so
//! that its variants hold structs, and leaves their impls to `#[derive(View)]`.

mod ctors;
mod debug;
mod default;
mod enums;
mod getters;
mod item;
mod lifetimes;
mod lints;
mod method;
pub(crate) mod names;
mod options;
mod setters;
mod tables;
mod variants;
pub(crate) use self::variants::check_variant_self_hidden_by_param;
mod views;

use proc_macro2::{Delimiter, Ident, Span, TokenStream, TokenTree};
use quote::{ToTokens, quote, quote_spanned};
use syn::{
  Attribute, ExprPath, GenericParam, Generics, Index, Lifetime, Meta, Path, Type, Visibility,
  WherePredicate, parse_quote,
};

use crate::{
  ModelError, Rule, Site,
  model::{Callable, EnumModel, FieldIdent, FieldModel, FieldShape, StructModel, StructShape},
};

pub(crate) use self::lints::deprecation_allow_for;
use self::lints::{
  BoundTokenKey, allow_dep_expr, authored_impl_lints, bound_key, copied_bound_lints,
  copied_bound_lints_under, deprecation_allow, gated_deprecation_allow, gated_deprecation_presence,
  impl_lints, inherited_deprecation, param_lint_attrs, rewrite_expect_in_meta, view_lint_attrs,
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
    let item_cfgs = existence_cfgs(&[self.item_attrs()]);
    let item_dep_allow = deprecation_allow_for(self.item_attrs());
    let alias_ident = Ident::new("__VitrinaItem", Span::call_site());
    let fields = self.merge_fields()?;
    let item = ItemCx {
      attrs: self.item_attrs(),
      crate_path: self.crate_path(),
      generics: self.generics(),
      vis: self.method_vis().unwrap_or(self.vis()),
      generic: !self.generics().params.is_empty(),
    };
    let field_cxs: Vec<FieldCx<'_>> = fields
      .iter()
      .enumerate()
      .map(|(index, field)| {
        let raw_preds = existence_predicates(&[field.cfgs(), field.attrs()]);
        let cfgs = preds_to_cfgs(&raw_preds);
        FieldCx {
          item: &item,
          index,
          field,
          stem: stem(field, self.shape(), fields.len()),
          cfgs,
          raw_preds,
        }
      })
      .collect();
    let target_ident = if item_dep_allow.is_some() {
      &alias_ident
    } else {
      self.ident()
    };
    let mut registry = Registry::default();
    let methods = self.emit_methods(&field_cxs, &item_cfgs, target_ident, &mut registry)?;
    let default = default::emit(self, &field_cxs, &item_cfgs, target_ident, &mut registry)?;
    let main_impls = match &item_dep_allow {
      Some(allow) => emit_localized_impl_scope(
        &item_cfgs,
        allow,
        self.ident(),
        self.item_attrs(),
        self.generics(),
        quote! {
          #methods
          #default
        },
      ),
      None => quote! {
        #methods
        #default
      },
    };
    let views = views::emit(
      self.ident(),
      self.generics(),
      self.crate_path(),
      self.view_impl(),
      &item_cfgs,
      item_dep_allow.as_ref(),
      self.item_attrs(),
    );
    Ok(quote! {
      #main_impls
      #views
    })
  }

  /// Writes the inherent impl: default helpers, constructors, and every method of every merged
  /// field, in field order.
  fn emit_methods(
    &self,
    fields: &[FieldCx<'_>],
    item_cfgs: &[TokenStream],
    target_ident: &Ident,
    registry: &mut Registry,
  ) -> Result<TokenStream, ModelError> {
    let mut methods = Vec::new();
    let mut extra_impls = Vec::new();
    for cx in fields {
      options::emit(
        self,
        cx,
        item_cfgs,
        target_ident,
        registry,
        &mut methods,
        &mut extra_impls,
      )?;
    }
    ctors::emit(
      self,
      fields,
      item_cfgs,
      target_ident,
      registry,
      &mut methods,
      &mut extra_impls,
    )?;
    for cx in fields {
      getters::emit(cx, registry, &mut methods)?;
      setters::emit(cx, registry, &mut methods)?;
      tables::emit(cx, registry, &mut methods)?;
    }
    let inherent = (!methods.is_empty()).then(|| {
      emit_impl_item(ImplItem {
        outer_cfgs: item_cfgs,
        item_attrs: impl_lints(self.item_attrs()),
        crate_path: self.crate_path(),
        generics: self.generics(),
        extra_impl_lt: None,
        trait_prefix: TokenStream::new(),
        ident: target_ident,
        body: quote!({ #(#methods)* }),
      })
    });
    Ok(quote! {
      #inherent
      #(#extra_impls)*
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
    self.emit_impls_with_spans(&|_, _| None)
  }

  /// Emits impls with literal locations for deferred derive diagnostics.
  ///
  /// # Errors
  ///
  /// The same as [`emit_impls`](Self::emit_impls).
  #[doc(hidden)]
  pub fn emit_impls_with_spans(
    &self,
    lookup: &dyn Fn(usize, Option<usize>) -> Option<Span>,
  ) -> Result<TokenStream, ModelError> {
    let tokens = self.emit_impls_tokens(lookup)?;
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
    let impls = self.emit_impls_tokens(&|_, _| None)?;
    let item = item::enum_item(self);
    let tokens = quote! {
      #item
      #impls
    };
    debug::emit(self.debug(), &tokens);
    Ok(tokens)
  }

  fn emit_impls_tokens(
    &self,
    lookup: &dyn Fn(usize, Option<usize>) -> Option<Span>,
  ) -> Result<TokenStream, ModelError> {
    self.check()?;
    let item_cfgs = existence_cfgs(&[self.item_attrs()]);
    let item_dep_allow = deprecation_allow_for(self.item_attrs());
    let helpers = enums::emit(self, &item_cfgs, item_dep_allow.as_ref(), lookup)?;
    let views = views::emit(
      self.ident(),
      self.generics(),
      self.crate_path(),
      self.view_impl(),
      &item_cfgs,
      item_dep_allow.as_ref(),
      self.item_attrs(),
    );
    Ok(quote! {
      #helpers
      #views
    })
  }
}

/// What every method of an item reads from the item.
pub(crate) struct ItemCx<'a> {
  /// The item's outer attributes.
  pub attrs: &'a [Attribute],
  /// The path of the vitrina runtime.
  pub crate_path: &'a Path,
  /// The item's generics.
  pub generics: &'a Generics,
  /// The item's visibility, the default of every method.
  pub vis: &'a Visibility,
  /// Whether the item has a generic parameter. Its size may then depend on them, through a
  /// `?Sized` parameter or an associated type in its last field, which no syntax rules out: a
  /// method that takes `self` by value carries `Self: Sized`, and one that moves a field's value
  /// carries `Field: Sized` when the field's type mentions a parameter. Each exists for the sized
  /// instances.
  pub generic: bool,
}

/// What every method of a field reads from the field: the merged field, its existence `cfg`s, and
/// the stem of its method names.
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
  /// Raw existence predicates matching [`cfgs`](Self::cfgs), without the outer `#[cfg(...)]`.
  pub raw_preds: Vec<TokenStream>,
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

  /// `Field: Sized` bounds for a method that moves the field's value: [`sized_bounds_of`] the
  /// field's type.
  pub(crate) fn sized_bounds(&self) -> Vec<TokenStream> {
    sized_bounds_of(self.ty(), self.item.generics)
  }

  /// User-specified predicates applying to this field's generated operations.
  pub(crate) fn field_bounds(&self) -> Vec<TokenStream> {
    self
      .field
      .bounds()
      .iter()
      .map(ToTokens::to_token_stream)
      .collect()
  }

  /// Appends the field's and the method's predicates after inferred predicates.
  pub(crate) fn extend_bounds(&self, predicates: &mut Vec<TokenStream>, own: &[WherePredicate]) {
    if self.field.bounds().is_empty() {
      predicates.extend(own.iter().map(ToTokens::to_token_stream));
      return;
    }
    for bound in self.field.bounds().iter().chain(own) {
      push_unique_tokens(predicates, bound.to_token_stream());
    }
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
    matches!(self.field.shape(), FieldShape::Optional(_))
  }

  /// Returns the field's existence `#[cfg(...)]` attributes, which every method of the field
  /// carries.
  pub(crate) fn cfgs(&self) -> &[TokenStream] {
    &self.cfgs
  }

  /// Returns the raw `cfg` predicates governing whether this field exists.
  pub(crate) fn raw_preds(&self) -> &[TokenStream] {
    &self.raw_preds
  }

  /// Returns the localized `allow(deprecated)` attribute needed when generated code reads, writes,
  /// or constructs this field, combining inherited item deprecation with the field's own
  /// existence-conjoined deprecation.
  pub(crate) fn access_dep_allow(&self) -> Option<TokenStream> {
    deprecation_allow(self.access_dep_presence())
  }

  fn access_dep_presence(&self) -> Presence {
    gated_deprecation_presence(&[
      (&[], self.item.attrs),
      (&[self.field.cfgs(), self.field.attrs()], self.field.attrs()),
    ])
  }

  /// Emits a method body that reads or mutably borrows this field as a reference (`&F` or `&mut F`)
  /// and passes that reference expression to `make`.
  pub(crate) fn ref_body(
    &self,
    write: bool,
    make: impl Fn(TokenStream) -> TokenStream,
  ) -> TokenStream {
    let access = self.access();
    let allow = self.access_dep_allow();
    let expr = if write {
      quote!(&mut #access)
    } else {
      quote!(&#access)
    };
    make(allow_dep_expr(allow.as_ref(), expr))
  }

  /// Like [`ref_body`](Self::ref_body), but places `span` on the borrow and `self` so trait-bound
  /// errors on the borrowed field point directly at the field.
  pub(crate) fn ref_body_spanned(
    &self,
    write: bool,
    span: Span,
    make: impl Fn(TokenStream) -> TokenStream,
  ) -> TokenStream {
    let self_ident = Ident::new("self", span);
    let access = match self.field.ident() {
      FieldIdent::Named(name) => quote_spanned!(span=> #self_ident.#name),
      FieldIdent::Index(position) => {
        let position = Index::from(*position as usize);
        quote_spanned!(span=> #self_ident.#position)
      }
    };
    let allow = self.access_dep_allow();
    let expr = if write {
      quote_spanned!(span=> &mut #access)
    } else {
      quote_spanned!(span=> &#access)
    };
    make(allow_dep_expr(allow.as_ref(), expr))
  }

  /// Emits a method body that returns a copy of this field from `&self`, or moves it out of
  /// `self`. It reads the field by value, never through a reference, so a packed field is fine.
  pub(crate) fn copy_body(&self) -> TokenStream {
    let allow = self.access_dep_allow();
    allow_dep_expr(allow.as_ref(), self.access())
  }

  /// Emits a method body that moves this field out of `self` by value.
  pub(crate) fn move_body(&self) -> TokenStream {
    self.copy_body()
  }

  /// Emits a `const`-capable `Option` projection calling `func` on a borrowed inner value without
  /// any pattern binding that an in-scope constant could capture or shadow.
  pub(crate) fn match_option_body(
    &self,
    write: bool,
    func: &Callable,
    constness: bool,
    assertion: TokenStream,
  ) -> TokenStream {
    let access = self.access();
    let allow = self.access_dep_allow();
    let shared_ref = allow_dep_expr(allow.as_ref(), quote!(&#access));
    let unwrap_inner = if write {
      let mut_ref = allow_dep_expr(allow.as_ref(), quote!(&mut #access));
      quote!(::core::option::Option::unwrap(::core::option::Option::as_mut(#mut_ref)))
    } else {
      quote!(::core::option::Option::unwrap(::core::option::Option::as_ref(#shared_ref)))
    };
    let call = func.emit_call(self.item.crate_path, unwrap_inner, constness);
    quote! {
      #assertion
      if ::core::option::Option::is_some(#shared_ref) {
        ::core::option::Option::Some(#call)
      } else {
        ::core::option::Option::None
      }
    }
  }

  /// Emits a statement assigning `rhs` to this field.
  pub(crate) fn assign_stmt(&self, rhs: TokenStream) -> TokenStream {
    self.assign_value_stmt(rhs, false)
  }

  /// Emits a statement assigning `value` (or `Option::Some(value)` when `wrap_some` is true) to
  /// this field, evaluating `value` outside any localized `allow(deprecated)` while applying
  /// `Option::Some` directly at the field assignment site so inner coercions hold.
  pub(crate) fn assign_value_stmt(&self, value: TokenStream, wrap_some: bool) -> TokenStream {
    let access = self.access();
    match self.access_dep_allow() {
      Some(allow) => {
        let assigned = if wrap_some {
          quote!(::core::option::Option::Some(__vitrina_rhs))
        } else {
          quote!(__vitrina_rhs)
        };
        quote! {
          let __vitrina_rhs = #value;
          #allow
          {
            #access = #assigned;
          }
        }
      }
      None => {
        let assigned = if wrap_some {
          quote!(::core::option::Option::Some(#value))
        } else {
          value
        };
        quote!(#access = #assigned;)
      }
    }
  }

  /// Evaluates a user conversion with the field's expected type, outside the field-access guard.
  pub(crate) fn assign_conversion_stmt(
    &self,
    conversion: TokenStream,
    wrap_some: bool,
  ) -> TokenStream {
    let access = self.access();
    let value = if wrap_some {
      quote!(::core::option::Option::Some(#conversion))
    } else {
      conversion
    };
    let presence = self.access_dep_presence();
    if matches!(presence, Presence::Never) {
      return quote!(#access = #value;);
    }
    let ty = self.ty();
    // The typed constructor supplies the field's expected type. The `if let` keeps conversion
    // temporaries alive through the assignment while the user call stays outside the lint guard.
    let guarded = quote! {
      #[allow(deprecated)]
      let __vitrina_some = ::core::option::Option::<#ty>::Some;
      if let ::core::option::Option::Some(__vitrina_rhs) = __vitrina_some(#value) {
        #[allow(deprecated)]
        {
          #access = __vitrina_rhs;
        }
      }
    };
    match presence {
      Presence::Never => unreachable!(),
      Presence::Always => guarded,
      Presence::Under(conditions) => {
        let condition = cfg_any(conditions);
        quote! {
          #[cfg(#condition)]
          { #guarded }
          #[cfg(not(#condition))]
          { #access = #value; }
        }
      }
    }
  }

  /// Emits a statement that mutably borrows this field as `&mut F` and runs `make`.
  pub(crate) fn mutate_stmt(&self, make: impl Fn(TokenStream) -> TokenStream) -> TokenStream {
    let access = self.access();
    let allow = self.access_dep_allow();
    make(allow_dep_expr(allow.as_ref(), quote!(&mut #access)))
  }

  /// The field's type span, resolved at the call site, so rustc diagnostics on shape projections
  /// and boolean operations point at the field's type rather than the derive attribute.
  pub(crate) fn ty_span(&self) -> Span {
    syn::spanned::Spanned::span(self.ty()).resolved_at(Span::call_site())
  }

  /// Emits `<crate>::<name><FieldTy>` located at the field's type span.
  pub(crate) fn projection(&self, name: &str) -> TokenStream {
    let span = self.ty_span();
    let ty = self.ty();
    let c = located_at(self.item.crate_path.to_token_stream(), span);
    let alias = Ident::new(name, span);
    quote_spanned!(span=> #c::#alias<#ty>)
  }

  /// Emits a statement that reads the field by value as `bool` (preventing deref coercion and
  /// unaligned references on packed structs) and writes its boolean negation back in place.
  pub(crate) fn toggle_stmt(&self) -> TokenStream {
    let span = self.ty_span();
    let access = located_at(self.access(), span);
    match self.access_dep_allow() {
      Some(allow) => quote_spanned! {span=>
        #allow
        {
          let __vitrina_prev: ::core::primitive::bool = #access;
          #access = !__vitrina_prev;
        }
      },
      None => quote_spanned! {span=>
        let __vitrina_prev: ::core::primitive::bool = #access;
        #access = !__vitrina_prev;
      },
    }
  }
}

/// `tokens`, reported at `span` and resolved where they were.
pub(crate) fn located_at(tokens: TokenStream, span: Span) -> TokenStream {
  tokens
    .into_iter()
    .map(|mut token| {
      if let proc_macro2::TokenTree::Group(group) = &token {
        let mut rebuilt =
          proc_macro2::Group::new(group.delimiter(), located_at(group.stream(), span));
        rebuilt.set_span(group.span());
        token = proc_macro2::TokenTree::Group(rebuilt);
      }
      token.set_span(token.span().located_at(span));
      token
    })
    .collect()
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

/// Combines `base_cfgs` (e.g. a field's or variant's existence `cfg`s) with any existence `cfg`s
/// declared on a method or helper entry in `attrs`.
pub(crate) fn combined_cfgs(base_cfgs: &[TokenStream], attrs: &[Attribute]) -> Vec<TokenStream> {
  let extra = existence_cfgs(&[attrs]);
  if extra.is_empty() {
    return base_cfgs.to_vec();
  }
  let mut all = Vec::with_capacity(base_cfgs.len() + extra.len());
  all.extend(base_cfgs.iter().cloned());
  all.extend(extra);
  all
}

/// Normalizes a single `cfg` predicate by removing an optional trailing top-level comma.
///
/// Rust accepts `#[cfg(first,)]`; stripping the trailing comma prevents `all(first,,second)`
/// when predicates are composed.
fn normalize_cfg_predicate(tokens: &TokenStream) -> Option<TokenStream> {
  let mut tts: Vec<TokenTree> = tokens.clone().into_iter().collect();
  if matches!(tts.last(), Some(TokenTree::Punct(p)) if p.as_char() == ',') {
    tts.pop();
  }
  if tts.is_empty() {
    return None;
  }
  Some(tts.into_iter().collect())
}

/// Whether `path` names the built-in attribute `name`: a lone identifier, compared without its
/// `r#`, since rustc reads `#[r#cfg(...)]` as `#[cfg(...)]` and `#[r#deprecated]` as
/// `#[deprecated]`. Every built-in attribute the emitters read (`cfg`, `cfg_attr`, `deprecated`,
/// `doc`, `must_use`, `track_caller`, `target_feature` and the lint levels) is recognised here and
/// nowhere else.
pub(crate) fn is_builtin(path: &Path, name: &str) -> bool {
  path.get_ident().is_some_and(|ident| unraw(ident) == name)
}

/// Extracts the raw `cfg` predicates governing whether an item, field or variant exists.
pub(crate) fn existence_predicates(slices: &[&[Attribute]]) -> Vec<TokenStream> {
  let mut out = Vec::new();
  for attrs in slices {
    for attr in *attrs {
      if let Meta::List(list) = &attr.meta {
        if is_builtin(&list.path, "cfg") {
          if let Some(pred) = normalize_cfg_predicate(&list.tokens) {
            out.push(pred);
          }
        } else if is_builtin(&list.path, "cfg_attr") {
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
  let crate::__private::CfgAttr {
    predicate: cond,
    comma,
    metas,
    ..
  } = crate::__private::parse_cfg_attr(tokens);
  if comma.is_none() || cond.is_empty() {
    return Vec::new();
  }
  let mut preds = Vec::new();
  for meta in metas {
    let Meta::List(list) = meta else {
      continue;
    };
    if is_builtin(&list.path, "cfg") {
      if let Some(inner) = normalize_cfg_predicate(&list.tokens) {
        preds.push(quote!(any(not(#cond), #inner)));
      }
    } else if is_builtin(&list.path, "cfg_attr") {
      for inner in cfg_attr_existence_preds(&list.tokens) {
        preds.push(quote!(any(not(#cond), #inner)));
      }
    }
  }
  preds
}

/// The name of a field's parameter in a constructor, unrawed: its `rename` or its own name, which
/// the signature keeps as written, or `inner` for a newtype's field.
pub(crate) fn ctor_param_name(
  field: &FieldModel,
  shape: StructShape,
  field_count: usize,
) -> Option<String> {
  if let Some(rename) = field.rename() {
    return Some(unraw(&names::explicit_method_ident(rename)));
  }
  match field.ident() {
    FieldIdent::Named(name) => Some(unraw(&names::explicit_method_ident(name))),
    FieldIdent::Index(_) if shape == StructShape::Tuple && field_count == 1 => {
      Some("inner".to_owned())
    }
    FieldIdent::Index(_) => None,
  }
}

/// The stem of a field's method names: its `rename`, or its name, or `inner` for the only field of
/// a newtype. A constructor's parameter for the field takes it as its name.
pub(crate) fn stem(field: &FieldModel, shape: StructShape, field_count: usize) -> Option<String> {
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

/// Every attribute of `attrs` whose meta `wanted` accepts, written directly or in a `cfg_attr`,
/// nested ones included, with the condition it applies under: `None` when it always applies.
pub(crate) fn select_attrs(
  attrs: &[Attribute],
  wanted: &dyn Fn(&Meta) -> bool,
) -> Vec<(Option<TokenStream>, Meta)> {
  let mut out = Vec::new();
  for attr in attrs {
    select_meta(&attr.meta, None, wanted, &mut out);
  }
  out
}

fn select_meta(
  meta: &Meta,
  cond: Option<&TokenStream>,
  wanted: &dyn Fn(&Meta) -> bool,
  out: &mut Vec<(Option<TokenStream>, Meta)>,
) {
  if wanted(meta) {
    out.push((cond.cloned(), meta.clone()));
    return;
  }
  let Meta::List(list) = meta else {
    return;
  };
  if !is_builtin(&list.path, "cfg_attr") {
    return;
  }
  let crate::__private::CfgAttr {
    predicate: inner,
    comma,
    metas,
    ..
  } = crate::__private::parse_cfg_attr(&list.tokens);
  if comma.is_none() || inner.is_empty() {
    return;
  }
  let combined = match cond {
    Some(outer) => quote!(all(#outer, #inner)),
    None => inner,
  };
  for meta in metas {
    select_meta(&meta, Some(&combined), wanted, out);
  }
}

/// Writes what [`select_attrs`] found back as attributes, each under its `cfg_attr` condition.
fn write_selected(selected: Vec<(Option<TokenStream>, Meta)>) -> Vec<TokenStream> {
  selected
    .into_iter()
    .map(|(cond, meta)| match cond {
      Some(cond) => quote!(#[cfg_attr(#cond, #meta)]),
      None => quote!(#[#meta]),
    })
    .collect()
}

/// The attributes of a constructor that govern how the expressions it runs behave: `track_caller`,
/// `target_feature` and the lint levels, each under its `cfg_attr`s. The hidden helpers that run
/// the expressions carry them, so that an expression runs as it would in the constructor's body.
/// An `expect` becomes an `allow` there, since a helper need not trip the lint that the
/// constructor expects.
pub(crate) fn evaluation_attrs(attrs: &[Attribute]) -> Vec<TokenStream> {
  const LEVELS: [&str; 5] = ["allow", "warn", "deny", "forbid", "expect"];
  let selected = select_attrs(attrs, &|meta| {
    is_builtin(meta.path(), "track_caller")
      || is_builtin(meta.path(), "target_feature")
      || LEVELS.iter().any(|level| is_builtin(meta.path(), level))
  });
  write_selected(
    selected
      .into_iter()
      .map(|(cond, meta)| match meta {
        Meta::List(list) if is_builtin(&list.path, "expect") => {
          let lints = list.tokens;
          (cond, parse_quote!(allow(#lints)))
        }
        meta => (cond, meta),
      })
      .collect(),
  )
}

/// `all(…)` of `preds`, or the one predicate alone, as Clippy's `non_minimal_cfg` asks.
pub(crate) fn cfg_all(mut preds: Vec<TokenStream>) -> TokenStream {
  if preds.len() == 1 {
    preds.pop().expect("one predicate")
  } else {
    quote!(all(#(#preds),*))
  }
}

/// `any(…)` of `preds`, or the one predicate alone, as Clippy's `non_minimal_cfg` asks.
pub(crate) fn cfg_any(mut preds: Vec<TokenStream>) -> TokenStream {
  if preds.len() == 1 {
    preds.pop().expect("one predicate")
  } else {
    quote!(any(#(#preds),*))
  }
}

/// Where the attributes that a predicate accepts apply.
pub(crate) enum Presence {
  /// One of them applies in every configuration.
  Always,
  /// There is none.
  Never,
  /// Each one sits in a `cfg_attr`, and applies under its condition.
  Under(Vec<TokenStream>),
}

/// Where the attributes of `attrs` that `wanted` accepts apply.
pub(crate) fn presence(attrs: &[Attribute], wanted: &dyn Fn(&Meta) -> bool) -> Presence {
  let mut conds = Vec::new();
  for (cond, _) in select_attrs(attrs, wanted) {
    match cond {
      None => return Presence::Always,
      Some(cond) => conds.push(cond),
    }
  }
  if conds.is_empty() {
    Presence::Never
  } else {
    Presence::Under(conds)
  }
}

/// Keeps the lifetime binder attached to the function pointer type in a where-clause.
fn predicate_subject(ty: &Type) -> TokenStream {
  let mut inner = ty;
  while let Type::Group(group) = inner {
    inner = &group.elem;
  }
  if matches!(inner, Type::FnPtr(pointer) if pointer.lifetimes.is_some()) {
    quote!((#ty))
  } else {
    quote!(#ty)
  }
}

/// Whether `ty` elides a lifetime that a where-clause would have to name: `&T` or `'_`, outside a
/// function pointer, an `Fn(…)` bound, an `impl Trait` and a `for<…>` binder, as Rust counts
/// them. A lifetime that a path hides, `Cow<str>` for `Cow<'a, str>`, is not seen.
pub(crate) fn elides_lifetime(ty: &Type) -> bool {
  lifetimes::Elision::of(ty).elided > 0
}

/// `Ty: Sized` bounds for a stored or by-value input type when a bare type parameter (`T`) or an
/// associated type through one or through `Self` (`A::Tail`, `<T as Tr>::Out`) appears at the
/// top level or inline inside a tuple or array (`(T,)`, `(T, U)`, `[T; N]`). Other types are
/// either sized regardless of what they hold, such as a reference, `Option<&T>` or `Box<T>`, or
/// nominal wrappers around a `?Sized` parameter. These types are never copied into a predicate,
/// where an elided lifetime would be rejected (E0637). Projections that elide a lifetime are also
/// omitted.
pub(crate) fn sized_bounds_of(ty: &Type, generics: &Generics) -> Vec<TokenStream> {
  let mut out = Vec::new();
  collect_sized_bounds(ty, generics, SizedBoundSource::Stored, &mut out);
  out
}

/// Input-only projections containing type macros stay in parameter position, where their
/// expansion may contain `impl Trait` or an elided lifetime.
pub(crate) fn input_sized_bounds_of(ty: &Type, generics: &Generics) -> Vec<TokenStream> {
  let mut out = Vec::new();
  collect_sized_bounds(ty, generics, SizedBoundSource::Input, &mut out);
  out
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SizedBoundSource {
  Stored,
  Input,
}

fn collect_sized_bounds(
  ty: &Type,
  generics: &Generics,
  source: SizedBoundSource,
  out: &mut Vec<TokenStream>,
) {
  match ty {
    Type::Group(group) => collect_sized_bounds(&group.elem, generics, source, out),
    Type::Paren(paren) => collect_sized_bounds(&paren.elem, generics, source, out),
    Type::Tuple(tuple) => {
      for elem in &tuple.elems {
        collect_sized_bounds(elem, generics, source, out);
      }
    }
    Type::Array(array) => collect_sized_bounds(&array.elem, generics, source, out),
    _ => {
      let may_be_unsized = crate::model::is_bare_param(ty, generics) || is_projection(ty, generics);
      if may_be_unsized
        && lifetimes::Elision::of(ty).elided == 0
        && !crate::model::merge::holds_impl_trait(ty)
        && !(source == SizedBoundSource::Input && lifetimes::holds_type_macro(ty))
      {
        push_unique_tokens(out, quote!(#ty: ::core::marker::Sized));
      }
    }
  }
}

/// Whether `ty` is an associated type through a parameter of the item or through `Self`: a
/// qualified path, `<T as Tr>::Out`, or a path that starts at a type parameter or `Self`,
/// `A::Tail`, and mentions a parameter of the item.
fn is_projection(ty: &Type, generics: &Generics) -> bool {
  let Type::Path(path) = ty else {
    return false;
  };
  let through_param = path.qself.is_some()
    || (path.path.leading_colon.is_none()
      && path.path.segments.len() >= 2
      && path.path.segments.first().is_some_and(|first| {
        first.ident == "Self"
          || generics
            .type_params()
            .any(|param| unraw(&param.ident) == unraw(&first.ident))
      }));
  through_param && crate::model::mentions_generic(ty, generics)
}

/// Whether `attrs` hold a `target_feature`, plain or under a `cfg_attr`: a function with one is
/// not called from safe code that lacks the feature (E0133).
pub(crate) fn has_target_feature(attrs: &[Attribute]) -> bool {
  !matches!(
    presence(attrs, &|meta| is_builtin(meta.path(), "target_feature")),
    Presence::Never
  )
}

/// Whether the expression starts with an outer attribute, through whole invisible groups.
fn starts_with_attr(tokens: &TokenStream) -> bool {
  let mut current = tokens.clone();
  loop {
    let mut iter = current.into_iter();
    match iter.next() {
      Some(TokenTree::Group(group))
        if group.delimiter() == Delimiter::None && iter.next().is_none() =>
      {
        current = group.stream();
      }
      Some(TokenTree::Punct(punct)) => return punct.as_char() == '#',
      _ => return false,
    }
  }
}

/// Formats a `#[cfg]`-gated call or tuple-constructor argument.
///
/// Compound expressions (`1 + 2`, `*c.borrow()`) are parenthesised so `#[cfg(...)]` attaches to
/// the whole argument rather than its leading operand (E0658) while keeping the enclosing call's
/// temporary lifetime scope. Expressions already enclosed in `(...)` need no outer parentheses,
/// avoiding `clippy::double_parens`. A leading attribute stays directly on the argument.
pub(crate) fn cfg_call_arg(cfgs: &[TokenStream], expr: TokenStream) -> TokenStream {
  if cfgs.is_empty() {
    return expr;
  }
  if starts_with_attr(&expr) {
    return quote!(#(#cfgs)* #expr);
  }
  let already_paren = matches!(
    syn::parse2::<syn::Expr>(expr.clone()),
    Ok(syn::Expr::Tuple(_) | syn::Expr::Paren(_))
  );
  if already_paren {
    quote!(#(#cfgs)* #expr)
  } else {
    quote!(#(#cfgs)* (#expr))
  }
}

// The reserved alias is always used with every active argument, so it needs no defaults.
fn alias_generic_param(param: &GenericParam) -> TokenStream {
  match param {
    GenericParam::Lifetime(lt) => {
      let lint_attrs = param_lint_attrs(&lt.attrs);
      let arg = &lt.lifetime;
      quote!(#(#lint_attrs)* #arg)
    }
    GenericParam::Type(tp) => {
      let lint_attrs = param_lint_attrs(&tp.attrs);
      let ident = &tp.ident;
      quote!(#(#lint_attrs)* #ident)
    }
    GenericParam::Const(cp) => {
      let lint_attrs = param_lint_attrs(&cp.attrs);
      let ident = &cp.ident;
      let ty = &cp.ty;
      quote!(#(#lint_attrs)* const #ident: #ty)
    }
  }
}

fn alias_generics_tokens(generics: &Generics) -> TokenStream {
  if generics.params.is_empty() {
    return TokenStream::new();
  }
  let params = ordered_generic_params(generics).map(alias_generic_param);
  quote!(<#(#params),*>)
}

/// Keeps the deprecation allowance on the reserved alias, outside generated methods.
pub(crate) fn emit_localized_impl_scope(
  item_cfgs: &[TokenStream],
  item_dep_allow: &TokenStream,
  ident: &Ident,
  item_attrs: &[Attribute],
  generics: &Generics,
  impls: TokenStream,
) -> TokenStream {
  if impls.is_empty() {
    return TokenStream::new();
  }
  let alias_ident = Ident::new("__VitrinaItem", Span::call_site());
  let lints = authored_impl_lints(item_attrs);
  let outer_attrs = quote!(#lints #item_dep_allow);
  let outer_alias = emit_localized_alias(&outer_attrs, &alias_ident, ident, generics);
  quote! {
    #(#item_cfgs)*
    const _: () = {
      #outer_alias
      #impls
    };
  }
}

fn emit_localized_alias(
  attrs: &TokenStream,
  alias_ident: &Ident,
  ident: &Ident,
  generics: &Generics,
) -> TokenStream {
  match active_generics_branches(generics) {
    Some(branches) => {
      let defs = branches.into_iter().map(|(branch_cfg, active_gen)| {
        let alias_gen = alias_generics_tokens(&active_gen);
        let ty_gen = ty_generics_tokens(&active_gen);
        quote! {
          #branch_cfg
          #attrs
          type #alias_ident #alias_gen = #ident #ty_gen;
        }
      });
      quote!(#(#defs)*)
    }
    None => emit_macro_chain_alias(attrs, alias_ident, ident, generics),
  }
}

fn emit_macro_chain_alias(
  attrs: &TokenStream,
  alias_ident: &Ident,
  ident: &Ident,
  generics: &Generics,
) -> TokenStream {
  let mut init_gp = TokenStream::new();
  let mut init_ta = TokenStream::new();
  let mut steps: Vec<(
    TokenStream,
    TokenStream,
    TokenStream,
    TokenStream,
    TokenStream,
  )> = Vec::new();
  for param in ordered_generic_params(generics) {
    let raw = generic_param_preds(param);
    let gp = alias_generic_param(param);
    let ta = generic_target_arg(param);
    let gp = quote!(#gp,);
    let ta = quote!(#ta,);
    if raw.is_empty() {
      if let Some(last) = steps.last_mut() {
        last.3.extend(gp);
        last.4.extend(ta);
      } else {
        init_gp.extend(gp);
        init_ta.extend(ta);
      }
    } else {
      let pred = cfg_all(raw);
      steps.push((pred, gp, ta, TokenStream::new(), TokenStream::new()));
    }
  }
  let m = steps.len();
  let mut gp_defs = Vec::with_capacity(m);
  let mut gp_groups = Vec::with_capacity(m);
  for (_, cur_gp, cur_ta, aft_gp, aft_ta) in &steps {
    gp_groups.push(quote!([#cur_gp] [#cur_ta] [#aft_gp] [#aft_ta]));
  }
  for j in (0..m).rev() {
    let step_ident = Ident::new(&format!("__vitrina_alias_gp{j}"), Span::call_site());
    let next_ident = if j + 1 == m {
      Ident::new("__vitrina_alias_emit", Span::call_site())
    } else {
      Ident::new(&format!("__vitrina_alias_gp{}", j + 1), Span::call_site())
    };
    let pred = &steps[j].0;
    gp_defs.push(quote! {
      #[cfg(#pred)]
      macro_rules! #step_ident {
        ([$($__vitrina_gp:tt)*] [$($__vitrina_ta:tt)*] [$($__vitrina_cgp:tt)*] [$($__vitrina_cta:tt)*] [$($__vitrina_agp:tt)*] [$($__vitrina_ata:tt)*] $($__vitrina_rest:tt)*) => {
          #next_ident!([$($__vitrina_gp)* $($__vitrina_cgp)* $($__vitrina_agp)*] [$($__vitrina_ta)* $($__vitrina_cta)* $($__vitrina_ata)*] $($__vitrina_rest)*);
        };
      }
      #[cfg(not(#pred))]
      macro_rules! #step_ident {
        ([$($__vitrina_gp:tt)*] [$($__vitrina_ta:tt)*] [$($__vitrina_cgp:tt)*] [$($__vitrina_cta:tt)*] [$($__vitrina_agp:tt)*] [$($__vitrina_ata:tt)*] $($__vitrina_rest:tt)*) => {
          #next_ident!([$($__vitrina_gp)* $($__vitrina_agp)*] [$($__vitrina_ta)* $($__vitrina_ata)*] $($__vitrina_rest)*);
        };
      }
    });
  }
  quote! {
    macro_rules! __vitrina_alias_emit {
      ([] []) => {
        #attrs
        type #alias_ident = #ident;
      };
      ([$($__vitrina_gp:tt)+] [$($__vitrina_ta:tt)+]) => {
        #attrs
        type #alias_ident<$($__vitrina_gp)+> = #ident<$($__vitrina_ta)+>;
      };
    }
    #(#gp_defs)*
    __vitrina_alias_gp0!([#init_gp] [#init_ta] #(#gp_groups)*);
  }
}

/// Formats `ty` for placement directly behind `&` or `&mut`.
///
/// Trait objects (and macros that may expand to one) are wrapped in
/// `<crate>::__private::Identity<T>` so Rust preserves the storage position's default object
/// lifetime bound (for example `'static` on `dyn Error + Send`) instead of shortening it to the
/// enclosing borrow's lifetime, while also parenthesising multi-bound types unambiguously.
pub(crate) fn borrow_target(crate_path: &Path, ty: &Type) -> TokenStream {
  if needs_identity_wrapper(ty) {
    quote!(#crate_path::__private::Identity<#ty>)
  } else if needs_borrow_parens(ty) {
    quote!((#ty))
  } else {
    quote!(#ty)
  }
}

fn needs_identity_wrapper(ty: &Type) -> bool {
  match ty {
    Type::Group(group) => needs_identity_wrapper(&group.elem),
    Type::Paren(paren) => needs_identity_wrapper(&paren.elem),
    Type::TraitObject(_) | Type::Macro(_) => true,
    _ => false,
  }
}

fn needs_borrow_parens(ty: &Type) -> bool {
  match ty {
    Type::Group(group) => needs_borrow_parens(&group.elem),
    Type::ImplTrait(imp) => imp.bounds.len() > 1 || imp.bounds.trailing_punct(),
    _ => false,
  }
}

/// Returns the unraw identifier if `expr_path` is a bare single-segment path (`foo` or
/// `foo::<T>`), which a local parameter of the same name can shadow.
pub(crate) fn single_segment_ident(expr_path: &ExprPath) -> Option<String> {
  if expr_path.qself.is_none()
    && expr_path.path.leading_colon.is_none()
    && expr_path.path.segments.len() == 1
  {
    Some(unraw(&expr_path.path.segments[0].ident))
  } else {
    None
  }
}

/// Returns an identifier based on `base` that does not shadow any single-segment path in `avoid`
/// or collide with any name in `avoid_names`.
///
/// Preserves raw identifiers (such as `r#type`) when there is no collision.
pub(crate) fn fresh_param_ident(
  base: &Ident,
  avoid: &[&ExprPath],
  avoid_names: &[String],
) -> Ident {
  let raw = unraw(base);
  let conflicts = |candidate: &str| {
    avoid_names.iter().any(|name| name == candidate)
      || avoid
        .iter()
        .any(|expr_path| single_segment_ident(expr_path).as_deref() == Some(candidate))
  };
  if !conflicts(&raw) {
    return base.clone();
  }
  let mut name = format!("__vitrina_{raw}");
  while conflicts(&name) {
    name.push('_');
  }
  Ident::new(&name, base.span())
}

/// Collects `where`-clause predicates that are either unconditional or gated by field existence
/// `cfg` predicates.
#[derive(Default)]
pub(crate) struct ConditionalBounds {
  unconditional: Vec<TokenStream>,
  gated: Vec<(TokenStream, Vec<TokenStream>)>,
  source_lints: TokenStream,
  unconditional_source_bounds: Vec<Vec<BoundTokenKey>>,
}

impl ConditionalBounds {
  /// Maximum number of distinct gated predicates emitted as direct mutually-exclusive `#[cfg]`
  /// branches; larger counts use an O(k) `const _: () = { macro_rules! … }` chain, one level of
  /// macro recursion per predicate, which rustc's default limit of 128 bounds at about 120.
  const DIRECT_LIMIT: usize = 4;

  /// Records the source of explicit helper bounds independently of predicate deduplication.
  fn record_source(
    &mut self,
    predicates: &[TokenStream],
    bounds: &[TokenStream],
    lints: &TokenStream,
  ) {
    if !bounds.is_empty() {
      self.source_lints.extend(lints.clone());
      if predicates.is_empty() {
        for bound in bounds {
          let key = bound_key(bound);
          if !self.unconditional_source_bounds.contains(&key) {
            self.unconditional_source_bounds.push(key);
          }
        }
      }
    }
  }

  fn source_lints(&self) -> TokenStream {
    self.source_lints.clone()
  }

  fn has_source_bound(&self, bound: &[BoundTokenKey]) -> bool {
    self
      .unconditional_source_bounds
      .iter()
      .any(|source| source.as_slice() == bound)
  }

  /// Records `bounds`, gated by `field_preds` when non-empty.
  pub(crate) fn push(
    &mut self,
    field_preds: &[TokenStream],
    bounds: impl IntoIterator<Item = TokenStream>,
  ) {
    let bounds: Vec<TokenStream> = bounds.into_iter().collect();
    if bounds.is_empty() {
      return;
    }
    if field_preds.is_empty() {
      for bound in bounds {
        let key = bound.to_string();
        push_unique_tokens(&mut self.unconditional, bound);
        for (_, gated_bounds) in &mut self.gated {
          gated_bounds.retain(|existing| existing.to_string() != key);
        }
      }
      self
        .gated
        .retain(|(_, gated_bounds)| !gated_bounds.is_empty());
      return;
    }
    let bounds: Vec<TokenStream> = bounds
      .into_iter()
      .filter(|bound| {
        let key = bound.to_string();
        !self.unconditional.iter().any(|u| u.to_string() == key)
      })
      .collect();
    if bounds.is_empty() {
      return;
    }
    let pred = if field_preds.len() == 1 {
      field_preds[0].clone()
    } else {
      quote!(all(#(#field_preds),*))
    };
    let key = pred.to_string();
    if let Some((_, existing)) = self.gated.iter_mut().find(|(p, _)| p.to_string() == key) {
      for bound in bounds {
        push_unique_tokens(existing, bound);
      }
    } else {
      let mut unique = Vec::new();
      for bound in bounds {
        push_unique_tokens(&mut unique, bound);
      }
      self.gated.push((pred, unique));
    }
  }

  /// Returns whether any predicate is gated by a field `cfg`.
  pub(crate) fn has_gated(&self) -> bool {
    !self.gated.is_empty()
  }

  /// Returns whether the gated predicates fit within the direct `#[cfg]` branch threshold.
  pub(crate) fn uses_direct_branches(&self) -> bool {
    self.gated.len() <= Self::DIRECT_LIMIT
  }

  /// Returns the unconditional predicates.
  pub(crate) fn unconditional(&self) -> &[TokenStream] {
    &self.unconditional
  }

  /// Expands `<= 4` distinct gated predicates into mutually-exclusive `(branch_cfg, predicates)`
  /// pairs covering every truth assignment.
  pub(crate) fn direct_branches(&self) -> Vec<(TokenStream, Vec<TokenStream>)> {
    let k = self.gated.len();
    let mut out = Vec::with_capacity(1usize << k);
    for mask in 0usize..(1usize << k) {
      let mut lits = Vec::with_capacity(k);
      let mut preds = self.unconditional.clone();
      for (i, (pred, bounds)) in self.gated.iter().enumerate() {
        if (mask & (1usize << i)) != 0 {
          lits.push(pred.clone());
          for bound in bounds {
            push_unique_tokens(&mut preds, bound.clone());
          }
        } else {
          lits.push(quote!(not(#pred)));
        }
      }
      let branch_cfg = if lits.len() == 1 {
        let single = &lits[0];
        quote!(#[cfg(#single)])
      } else {
        quote!(#[cfg(all(#(#lits),*))])
      };
      out.push((branch_cfg, preds));
    }
    out
  }

  /// Emits an O(k) `const _: () = { macro_rules! … }` chain for a trait `impl` (`impl ... for T`),
  /// keeping every user token (lifetimes, type/const parameters, and body) at the single call site
  /// so macro hygiene cannot separate `where` predicates from generic parameters, and matching
  /// active `cfg`-gated generic parameters between `impl<...>` and `Target<...>`.
  pub(crate) fn macro_chain_impl(&self, spec: ChainImpl<'_>) -> TokenStream {
    let ChainImpl {
      item_cfgs,
      crate_path,
      generics,
      ident,
      item_attrs,
      trait_prefix,
      base_preds,
      impl_body,
    } = spec;
    if let Some(branches) = active_generics_branches(generics) {
      let out: Vec<TokenStream> = branches
        .into_iter()
        .map(|(branch_cfg, active_gen)| {
          let mut outer = item_cfgs.to_vec();
          if let Some(cfg) = branch_cfg {
            outer.push(cfg);
          }
          let uses = classify_impl_lifetimes(
            &active_gen,
            &[&trait_prefix],
            &[base_preds, &self.unconditional],
            &self.gated,
            &impl_body,
          );
          let (impl_generics, ty_generics, extra_preds) =
            format_impl_generics(&active_gen, None, &uses, crate_path);
          let mut branch_preds = base_preds.to_vec();
          for pred in extra_preds {
            push_unique_tokens(&mut branch_preds, pred.to_token_stream());
          }
          let impl_head = quote! {
            #item_attrs
            impl #impl_generics #trait_prefix #ident #ty_generics
          };
          let emit_def = quote! {
            macro_rules! __vitrina_emit {
              ([] [$($__vitrina_head:tt)*] [$($__vitrina_body:tt)*]) => {
                $($__vitrina_head)* $($__vitrina_body)*
              };
              ([$($__vitrina_p:tt)+] [$($__vitrina_head:tt)*] [$($__vitrina_body:tt)*]) => {
                $($__vitrina_head)* where $($__vitrina_p)+ $($__vitrina_body)*
              };
            }
          };
          self.emit_macro_chain(
            &outer,
            &branch_preds,
            emit_def,
            quote!([#impl_head] [#impl_body]),
          )
        })
        .collect();
      return quote!(#(#out)*);
    }

    let uses = classify_impl_lifetimes(
      generics,
      &[&trait_prefix],
      &[base_preds, &self.unconditional],
      &self.gated,
      &impl_body,
    );
    let pre = quote!(#item_attrs);
    let mid = quote!(#trait_prefix #ident);
    let emit_def = quote! {
      macro_rules! __vitrina_emit {
        ([] [] [] [] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_mid)* $($__vitrina_body)*
        };
        ([] [] [$($__vitrina_iwc:tt)+] [$($__vitrina_p:tt)*] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_mid)* where $($__vitrina_p)* $($__vitrina_iwc)+ $($__vitrina_body)*
        };
        ([] [] [] [$($__vitrina_p:tt)+] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_mid)* where $($__vitrina_p)+ $($__vitrina_body)*
        };
        ([] [$($__vitrina_ta:tt)+] [] [] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_mid)* <$($__vitrina_ta)+> $($__vitrina_body)*
        };
        ([] [$($__vitrina_ta:tt)+] [$($__vitrina_iwc:tt)+] [$($__vitrina_p:tt)*] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_mid)* <$($__vitrina_ta)+> where $($__vitrina_p)* $($__vitrina_iwc)+ $($__vitrina_body)*
        };
        ([] [$($__vitrina_ta:tt)+] [] [$($__vitrina_p:tt)+] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_mid)* <$($__vitrina_ta)+> where $($__vitrina_p)+ $($__vitrina_body)*
        };
        ([$($__vitrina_gp:tt)+] [$($__vitrina_ta:tt)+] [] [] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl<$($__vitrina_gp)+> $($__vitrina_mid)* <$($__vitrina_ta)+> $($__vitrina_body)*
        };
        ([$($__vitrina_gp:tt)+] [$($__vitrina_ta:tt)+] [$($__vitrina_iwc:tt)+] [$($__vitrina_p:tt)*] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl<$($__vitrina_gp)+> $($__vitrina_mid)* <$($__vitrina_ta)+> where $($__vitrina_p)* $($__vitrina_iwc)+ $($__vitrina_body)*
        };
        ([$($__vitrina_gp:tt)+] [$($__vitrina_ta:tt)+] [] [$($__vitrina_p:tt)+] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl<$($__vitrina_gp)+> $($__vitrina_mid)* <$($__vitrina_ta)+> where $($__vitrina_p)+ $($__vitrina_body)*
        };
      }
    };
    self.emit_macro_chain_with_generics(
      item_cfgs,
      generics,
      &uses,
      crate_path,
      TokenStream::new(),
      base_preds,
      emit_def,
      quote!([#pre] [#mid] [#impl_body]),
    )
  }

  /// Emits an O(k) `const _: () = { macro_rules! … }` chain for an inherent method inside an
  /// `impl` block, keeping every user token at the single call site for full hygiene and matching
  /// active `cfg`-gated generic parameters between `impl<...>` and `Target<...>`.
  pub(crate) fn macro_chain_method(&self, spec: ChainMethod<'_>) -> TokenStream {
    let ChainMethod {
      item_cfgs,
      crate_path,
      generics,
      ident,
      impl_attrs,
      base_preds,
      fn_head,
      fn_body,
    } = spec;
    let assoc = quote!({ #fn_head #fn_body });
    if let Some(branches) = active_generics_branches(generics) {
      let out: Vec<TokenStream> = branches
        .into_iter()
        .map(|(branch_cfg, active_gen)| {
          let mut outer = item_cfgs.to_vec();
          if let Some(cfg) = branch_cfg {
            outer.push(cfg);
          }
          let wc_stream = active_gen.where_clause.to_token_stream();
          let uses = classify_impl_lifetimes(
            &active_gen,
            &[&wc_stream],
            &[base_preds, &self.unconditional],
            &self.gated,
            &assoc,
          );
          let (impl_generics, ty_generics, extra_preds) =
            format_impl_generics(&active_gen, None, &uses, crate_path);
          let mut wc = active_gen.where_clause.clone();
          if !extra_preds.is_empty() {
            let clause = wc.get_or_insert_with(|| syn::WhereClause {
              where_token: Default::default(),
              predicates: Default::default(),
            });
            clause.predicates.extend(extra_preds);
          }
          let impl_head = quote! {
            #impl_attrs
            impl #impl_generics #ident #ty_generics #wc
          };
          let emit_def = quote! {
            macro_rules! __vitrina_emit {
              ([] [$($__vitrina_impl:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
                $($__vitrina_impl)* {
                  $($__vitrina_fn)* $($__vitrina_body)*
                }
              };
              ([$($__vitrina_p:tt)+] [$($__vitrina_impl:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
                $($__vitrina_impl)* {
                  $($__vitrina_fn)* where $($__vitrina_p)+ $($__vitrina_body)*
                }
              };
            }
          };
          self.emit_macro_chain(
            &outer,
            base_preds,
            emit_def,
            quote!([#impl_head] [#fn_head] [#fn_body]),
          )
        })
        .collect();
      return quote!(#(#out)*);
    }

    let wc_stream = generics.where_clause.to_token_stream();
    let uses = classify_impl_lifetimes(
      generics,
      &[&wc_stream],
      &[base_preds, &self.unconditional],
      &self.gated,
      &assoc,
    );
    let pre = quote!(#impl_attrs);
    let base_iwc: TokenStream = generics
      .where_clause
      .iter()
      .flat_map(|w| w.predicates.iter())
      .map(|p| quote!(#p,))
      .collect();
    let emit_def = quote! {
      macro_rules! __vitrina_emit {
        ([] [] [] [] [$($__vitrina_pre:tt)*] [$($__vitrina_id:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_id)* {
            $($__vitrina_fn)* $($__vitrina_body)*
          }
        };
        ([] [] [$($__vitrina_iwc:tt)+] [] [$($__vitrina_pre:tt)*] [$($__vitrina_id:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_id)* where $($__vitrina_iwc)+ {
            $($__vitrina_fn)* $($__vitrina_body)*
          }
        };
        ([] [] [] [$($__vitrina_p:tt)+] [$($__vitrina_pre:tt)*] [$($__vitrina_id:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_id)* {
            $($__vitrina_fn)* where $($__vitrina_p)+ $($__vitrina_body)*
          }
        };
        ([] [] [$($__vitrina_iwc:tt)+] [$($__vitrina_p:tt)+] [$($__vitrina_pre:tt)*] [$($__vitrina_id:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_id)* where $($__vitrina_iwc)+ {
            $($__vitrina_fn)* where $($__vitrina_p)+ $($__vitrina_body)*
          }
        };
        ([] [$($__vitrina_ta:tt)+] [] [] [$($__vitrina_pre:tt)*] [$($__vitrina_id:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_id)* <$($__vitrina_ta)+> {
            $($__vitrina_fn)* $($__vitrina_body)*
          }
        };
        ([] [$($__vitrina_ta:tt)+] [$($__vitrina_iwc:tt)+] [] [$($__vitrina_pre:tt)*] [$($__vitrina_id:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_id)* <$($__vitrina_ta)+> where $($__vitrina_iwc)+ {
            $($__vitrina_fn)* $($__vitrina_body)*
          }
        };
        ([] [$($__vitrina_ta:tt)+] [] [$($__vitrina_p:tt)+] [$($__vitrina_pre:tt)*] [$($__vitrina_id:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_id)* <$($__vitrina_ta)+> {
            $($__vitrina_fn)* where $($__vitrina_p)+ $($__vitrina_body)*
          }
        };
        ([] [$($__vitrina_ta:tt)+] [$($__vitrina_iwc:tt)+] [$($__vitrina_p:tt)+] [$($__vitrina_pre:tt)*] [$($__vitrina_id:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_id)* <$($__vitrina_ta)+> where $($__vitrina_iwc)+ {
            $($__vitrina_fn)* where $($__vitrina_p)+ $($__vitrina_body)*
          }
        };
        ([$($__vitrina_gp:tt)+] [$($__vitrina_ta:tt)+] [] [] [$($__vitrina_pre:tt)*] [$($__vitrina_id:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl<$($__vitrina_gp)+> $($__vitrina_id)* <$($__vitrina_ta)+> {
            $($__vitrina_fn)* $($__vitrina_body)*
          }
        };
        ([$($__vitrina_gp:tt)+] [$($__vitrina_ta:tt)+] [$($__vitrina_iwc:tt)+] [] [$($__vitrina_pre:tt)*] [$($__vitrina_id:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl<$($__vitrina_gp)+> $($__vitrina_id)* <$($__vitrina_ta)+> where $($__vitrina_iwc)+ {
            $($__vitrina_fn)* $($__vitrina_body)*
          }
        };
        ([$($__vitrina_gp:tt)+] [$($__vitrina_ta:tt)+] [] [$($__vitrina_p:tt)+] [$($__vitrina_pre:tt)*] [$($__vitrina_id:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl<$($__vitrina_gp)+> $($__vitrina_id)* <$($__vitrina_ta)+> {
            $($__vitrina_fn)* where $($__vitrina_p)+ $($__vitrina_body)*
          }
        };
        ([$($__vitrina_gp:tt)+] [$($__vitrina_ta:tt)+] [$($__vitrina_iwc:tt)+] [$($__vitrina_p:tt)+] [$($__vitrina_pre:tt)*] [$($__vitrina_id:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl<$($__vitrina_gp)+> $($__vitrina_id)* <$($__vitrina_ta)+> where $($__vitrina_iwc)+ {
            $($__vitrina_fn)* where $($__vitrina_p)+ $($__vitrina_body)*
          }
        };
      }
    };
    self.emit_macro_chain_with_generics(
      item_cfgs,
      generics,
      &uses,
      crate_path,
      base_iwc,
      base_preds,
      emit_def,
      quote!([#pre] [#ident] [#fn_head] [#fn_body]),
    )
  }

  fn emit_macro_chain(
    &self,
    item_cfgs: &[TokenStream],
    base_preds: &[TokenStream],
    emit_def: TokenStream,
    tail_args: TokenStream,
  ) -> TokenStream {
    let k = self.gated.len();
    let mut step_defs = Vec::with_capacity(k);
    let mut gated_groups = Vec::with_capacity(k);
    for (_, bounds) in &self.gated {
      gated_groups.push(quote!([#(#bounds,)*]));
    }
    for j in (0..k).rev() {
      let step_ident = Ident::new(&format!("__vitrina_b{j}"), Span::call_site());
      let next_ident = if j + 1 == k {
        Ident::new("__vitrina_emit", Span::call_site())
      } else {
        Ident::new(&format!("__vitrina_b{}", j + 1), Span::call_site())
      };
      let (pred, _) = &self.gated[j];
      step_defs.push(quote! {
        #[cfg(#pred)]
        macro_rules! #step_ident {
          ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            #next_ident!([$($__vitrina_acc)* $($__vitrina_cur)*] $($__vitrina_rest)*);
          };
        }
        #[cfg(not(#pred))]
        macro_rules! #step_ident {
          ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            #next_ident!([$($__vitrina_acc)*] $($__vitrina_rest)*);
          };
        }
      });
    }
    let mut init_preds: Vec<TokenStream> = base_preds.to_vec();
    for bound in &self.unconditional {
      push_unique_tokens(&mut init_preds, bound.clone());
    }
    quote! {
      #(#item_cfgs)*
      const _: () = {
        #emit_def
        #(#step_defs)*
        __vitrina_b0!([#(#init_preds,)*] #(#gated_groups)* #tail_args);
      };
    }
  }

  #[allow(clippy::too_many_arguments)]
  fn emit_macro_chain_with_generics(
    &self,
    item_cfgs: &[TokenStream],
    generics: &Generics,
    uses: &[(String, LtUse)],
    crate_path: &Path,
    base_iwc: TokenStream,
    base_preds: &[TokenStream],
    emit_def: TokenStream,
    tail_args: TokenStream,
  ) -> TokenStream {
    let k = self.gated.len();
    let mut b_defs = Vec::with_capacity(k);
    let mut gated_groups = Vec::with_capacity(k);
    for (_, bounds) in &self.gated {
      gated_groups.push(quote!([#(#bounds,)*]));
    }
    for j in (0..k).rev() {
      let step_ident = Ident::new(&format!("__vitrina_b{j}"), Span::call_site());
      let (pred, _) = &self.gated[j];
      if j + 1 == k {
        b_defs.push(quote! {
          #[cfg(#pred)]
          macro_rules! #step_ident {
            ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] [$($__vitrina_igp:tt)*] [$($__vitrina_ita:tt)*] [$($__vitrina_iwc:tt)*] $($__vitrina_rest:tt)*) => {
              __vitrina_gp0!([$($__vitrina_igp)*] [$($__vitrina_ita)*] [$($__vitrina_iwc)*] [$($__vitrina_acc)* $($__vitrina_cur)*] $($__vitrina_rest)*);
            };
          }
          #[cfg(not(#pred))]
          macro_rules! #step_ident {
            ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] [$($__vitrina_igp:tt)*] [$($__vitrina_ita:tt)*] [$($__vitrina_iwc:tt)*] $($__vitrina_rest:tt)*) => {
              __vitrina_gp0!([$($__vitrina_igp)*] [$($__vitrina_ita)*] [$($__vitrina_iwc)*] [$($__vitrina_acc)*] $($__vitrina_rest)*);
            };
          }
        });
      } else {
        let next_ident = Ident::new(&format!("__vitrina_b{}", j + 1), Span::call_site());
        b_defs.push(quote! {
          #[cfg(#pred)]
          macro_rules! #step_ident {
            ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
              #next_ident!([$($__vitrina_acc)* $($__vitrina_cur)*] $($__vitrina_rest)*);
            };
          }
          #[cfg(not(#pred))]
          macro_rules! #step_ident {
            ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
              #next_ident!([$($__vitrina_acc)*] $($__vitrina_rest)*);
            };
          }
        });
      }
    }

    let (init_gp, init_ta, init_wp, gp_steps) =
      partition_generic_steps(generics, None, uses, crate_path);
    let init_iwc = quote!(#base_iwc #init_wp);
    let m = gp_steps.len();
    let mut gp_defs = Vec::with_capacity(m);
    let mut gp_groups = Vec::with_capacity(m);
    for (_, cur_gp, cur_ta, cur_wp, aft_gp, aft_ta, aft_wp) in &gp_steps {
      gp_groups.push(quote!([#cur_gp] [#cur_ta] [#cur_wp] [#aft_gp] [#aft_ta] [#aft_wp]));
    }
    for j in (0..m).rev() {
      let step_ident = Ident::new(&format!("__vitrina_gp{j}"), Span::call_site());
      let next_ident = if j + 1 == m {
        Ident::new("__vitrina_emit", Span::call_site())
      } else {
        Ident::new(&format!("__vitrina_gp{}", j + 1), Span::call_site())
      };
      let pred = &gp_steps[j].0;
      gp_defs.push(quote! {
        #[cfg(#pred)]
        macro_rules! #step_ident {
          ([$($__vitrina_gp:tt)*] [$($__vitrina_ta:tt)*] [$($__vitrina_iwc:tt)*] [$($__vitrina_p:tt)*] [$($__vitrina_cgp:tt)*] [$($__vitrina_cta:tt)*] [$($__vitrina_cwp:tt)*] [$($__vitrina_agp:tt)*] [$($__vitrina_ata:tt)*] [$($__vitrina_awp:tt)*] $($__vitrina_rest:tt)*) => {
            #next_ident!([$($__vitrina_gp)* $($__vitrina_cgp)* $($__vitrina_agp)*] [$($__vitrina_ta)* $($__vitrina_cta)* $($__vitrina_ata)*] [$($__vitrina_iwc)* $($__vitrina_cwp)* $($__vitrina_awp)*] [$($__vitrina_p)*] $($__vitrina_rest)*);
          };
        }
        #[cfg(not(#pred))]
        macro_rules! #step_ident {
          ([$($__vitrina_gp:tt)*] [$($__vitrina_ta:tt)*] [$($__vitrina_iwc:tt)*] [$($__vitrina_p:tt)*] [$($__vitrina_cgp:tt)*] [$($__vitrina_cta:tt)*] [$($__vitrina_cwp:tt)*] [$($__vitrina_agp:tt)*] [$($__vitrina_ata:tt)*] [$($__vitrina_awp:tt)*] $($__vitrina_rest:tt)*) => {
            #next_ident!([$($__vitrina_gp)* $($__vitrina_agp)*] [$($__vitrina_ta)* $($__vitrina_ata)*] [$($__vitrina_iwc)* $($__vitrina_awp)*] [$($__vitrina_p)*] $($__vitrina_rest)*);
          };
        }
      });
    }

    let mut init_preds: Vec<TokenStream> = base_preds.to_vec();
    for bound in &self.unconditional {
      push_unique_tokens(&mut init_preds, bound.clone());
    }
    quote! {
      #(#item_cfgs)*
      const _: () = {
        #emit_def
        #(#gp_defs)*
        #(#b_defs)*
        __vitrina_b0!([#(#init_preds,)*] #(#gated_groups)* [#init_gp] [#init_ta] [#init_iwc] #(#gp_groups)* #tail_args);
      };
    }
  }
}

/// Parameters for [`ConditionalBounds::macro_chain_impl`].
pub(crate) struct ChainImpl<'a> {
  pub item_cfgs: &'a [TokenStream],
  pub crate_path: &'a Path,
  pub generics: &'a Generics,
  pub ident: &'a Ident,
  pub item_attrs: TokenStream,
  pub trait_prefix: TokenStream,
  pub base_preds: &'a [TokenStream],
  pub impl_body: TokenStream,
}

/// Parameters for [`ConditionalBounds::macro_chain_method`].
pub(crate) struct ChainMethod<'a> {
  pub item_cfgs: &'a [TokenStream],
  pub crate_path: &'a Path,
  pub generics: &'a Generics,
  pub ident: &'a Ident,
  pub impl_attrs: TokenStream,
  pub base_preds: &'a [TokenStream],
  pub fn_head: TokenStream,
  pub fn_body: TokenStream,
}

/// Parameters for emitting an `impl` block whose generic parameter list and target type arguments
/// stay synchronized even when individual generic parameters carry `#[cfg(...)]` attributes.
pub(crate) struct ImplItem<'a> {
  pub outer_cfgs: &'a [TokenStream],
  pub item_attrs: TokenStream,
  pub crate_path: &'a Path,
  pub generics: &'a Generics,
  pub extra_impl_lt: Option<syn::Lifetime>,
  pub trait_prefix: TokenStream,
  pub ident: &'a Ident,
  pub body: TokenStream,
}

/// Emits an `impl` block matching `spec`, keeping `impl<...>` and `Target<...>` synchronized
/// across every `#[cfg]`-gated generic parameter combination.
pub(crate) fn emit_impl_item(spec: ImplItem<'_>) -> TokenStream {
  let ImplItem {
    outer_cfgs,
    item_attrs,
    crate_path,
    generics,
    extra_impl_lt,
    trait_prefix,
    ident,
    body,
  } = spec;

  if let Some(branches) = active_generics_branches(generics) {
    let impls: Vec<TokenStream> = branches
      .into_iter()
      .map(|(branch_cfg, active_gen)| {
        let wc_stream = active_gen.where_clause.to_token_stream();
        let uses =
          classify_impl_lifetimes(&active_gen, &[&wc_stream, &trait_prefix], &[], &[], &body);
        let (impl_generics, ty_generics, extra_preds) =
          format_impl_generics(&active_gen, extra_impl_lt.as_ref(), &uses, crate_path);
        let mut wc = active_gen.where_clause.clone();
        if !extra_preds.is_empty() {
          let clause = wc.get_or_insert_with(|| syn::WhereClause {
            where_token: Default::default(),
            predicates: Default::default(),
          });
          clause.predicates.extend(extra_preds);
        }
        quote! {
          #(#outer_cfgs)*
          #branch_cfg
          #item_attrs
          impl #impl_generics #trait_prefix #ident #ty_generics #wc #body
        }
      })
      .collect();
    return quote!(#(#impls)*);
  }

  let wc_stream = generics.where_clause.to_token_stream();
  let uses = classify_impl_lifetimes(generics, &[&wc_stream, &trait_prefix], &[], &[], &body);
  let pre = quote!(#item_attrs);
  let mid = quote!(#trait_prefix #ident);
  let base_wc: TokenStream = generics
    .where_clause
    .iter()
    .flat_map(|w| w.predicates.iter())
    .map(|p| quote!(#p,))
    .collect();
  let (init_gp, init_ta, init_wp, gp_steps) =
    partition_generic_steps(generics, extra_impl_lt.as_ref(), &uses, crate_path);
  let init_wc = quote!(#base_wc #init_wp);
  let m = gp_steps.len();
  let mut gp_defs = Vec::with_capacity(m);
  let mut gp_groups = Vec::with_capacity(m);
  for (_, cur_gp, cur_ta, cur_wp, aft_gp, aft_ta, aft_wp) in &gp_steps {
    gp_groups.push(quote!([#cur_gp] [#cur_ta] [#cur_wp] [#aft_gp] [#aft_ta] [#aft_wp]));
  }
  for j in (0..m).rev() {
    let step_ident = Ident::new(&format!("__vitrina_gp{j}"), Span::call_site());
    let next_ident = if j + 1 == m {
      Ident::new("__vitrina_gen_emit", Span::call_site())
    } else {
      Ident::new(&format!("__vitrina_gp{}", j + 1), Span::call_site())
    };
    let pred = &gp_steps[j].0;
    gp_defs.push(quote! {
      #[cfg(#pred)]
      macro_rules! #step_ident {
        ([$($__vitrina_gp:tt)*] [$($__vitrina_ta:tt)*] [$($__vitrina_wp:tt)*] [$($__vitrina_cgp:tt)*] [$($__vitrina_cta:tt)*] [$($__vitrina_cwp:tt)*] [$($__vitrina_agp:tt)*] [$($__vitrina_ata:tt)*] [$($__vitrina_awp:tt)*] $($__vitrina_rest:tt)*) => {
          #next_ident!([$($__vitrina_gp)* $($__vitrina_cgp)* $($__vitrina_agp)*] [$($__vitrina_ta)* $($__vitrina_cta)* $($__vitrina_ata)*] [$($__vitrina_wp)* $($__vitrina_cwp)* $($__vitrina_awp)*] $($__vitrina_rest)*);
        };
      }
      #[cfg(not(#pred))]
      macro_rules! #step_ident {
        ([$($__vitrina_gp:tt)*] [$($__vitrina_ta:tt)*] [$($__vitrina_wp:tt)*] [$($__vitrina_cgp:tt)*] [$($__vitrina_cta:tt)*] [$($__vitrina_cwp:tt)*] [$($__vitrina_agp:tt)*] [$($__vitrina_ata:tt)*] [$($__vitrina_awp:tt)*] $($__vitrina_rest:tt)*) => {
          #next_ident!([$($__vitrina_gp)* $($__vitrina_agp)*] [$($__vitrina_ta)* $($__vitrina_ata)*] [$($__vitrina_wp)* $($__vitrina_awp)*] $($__vitrina_rest)*);
        };
      }
    });
  }
  quote! {
    #(#outer_cfgs)*
    const _: () = {
      macro_rules! __vitrina_gen_emit {
        ([] [] [] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_mid)* $($__vitrina_body)*
        };
        ([] [] [$($__vitrina_wp:tt)+] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_mid)* where $($__vitrina_wp)+ $($__vitrina_body)*
        };
        ([] [$($__vitrina_ta:tt)+] [] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_mid)* <$($__vitrina_ta)+> $($__vitrina_body)*
        };
        ([] [$($__vitrina_ta:tt)+] [$($__vitrina_wp:tt)+] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_mid)* <$($__vitrina_ta)+> where $($__vitrina_wp)+ $($__vitrina_body)*
        };
        ([$($__vitrina_gp:tt)+] [] [] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl<$($__vitrina_gp)+> $($__vitrina_mid)* $($__vitrina_body)*
        };
        ([$($__vitrina_gp:tt)+] [] [$($__vitrina_wp:tt)+] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl<$($__vitrina_gp)+> $($__vitrina_mid)* where $($__vitrina_wp)+ $($__vitrina_body)*
        };
        ([$($__vitrina_gp:tt)+] [$($__vitrina_ta:tt)+] [] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl<$($__vitrina_gp)+> $($__vitrina_mid)* <$($__vitrina_ta)+> $($__vitrina_body)*
        };
        ([$($__vitrina_gp:tt)+] [$($__vitrina_ta:tt)+] [$($__vitrina_wp:tt)+] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl<$($__vitrina_gp)+> $($__vitrina_mid)* <$($__vitrina_ta)+> where $($__vitrina_wp)+ $($__vitrina_body)*
        };
      }
      #(#gp_defs)*
      __vitrina_gp0!([#init_gp] [#init_ta] [#init_wc] #(#gp_groups)* [#pre] [#mid] [#body]);
    };
  }
}

/// Returns the `(branch_cfg, active_generics)` pairs for `generics` when it has at most 4 distinct
/// `#[cfg]` predicates across its parameter declarations, or `None` when a macro chain is needed.
pub(crate) fn active_generics_branches(
  generics: &Generics,
) -> Option<Vec<(Option<TokenStream>, Generics)>> {
  const DIRECT_LIMIT: usize = 4;

  let mut pred_keys: Vec<String> = Vec::new();
  let mut preds: Vec<TokenStream> = Vec::new();
  let mut param_pred_idx: Vec<Option<usize>> = Vec::with_capacity(generics.params.len());
  for param in &generics.params {
    let raw = generic_param_preds(param);
    if raw.is_empty() {
      param_pred_idx.push(None);
      continue;
    }
    let combined = if raw.len() == 1 {
      raw[0].clone()
    } else {
      quote!(all(#(#raw),*))
    };
    let key = combined.to_string();
    let idx = match pred_keys.iter().position(|existing| *existing == key) {
      Some(idx) => idx,
      None => {
        pred_keys.push(key);
        preds.push(combined);
        preds.len() - 1
      }
    };
    param_pred_idx.push(Some(idx));
  }

  if preds.is_empty() {
    let mut active = generics.clone();
    for param in &mut active.params {
      strip_plain_cfg_attrs(param);
    }
    return Some(vec![(None, active)]);
  }
  if preds.len() > DIRECT_LIMIT {
    return None;
  }

  let k = preds.len();
  let mut out = Vec::with_capacity(1usize << k);
  for mask in 0usize..(1usize << k) {
    let mut lits = Vec::with_capacity(k);
    for (bit, pred) in preds.iter().enumerate() {
      if (mask & (1usize << bit)) != 0 {
        lits.push(pred.clone());
      } else {
        lits.push(quote!(not(#pred)));
      }
    }
    let branch_cfg = if lits.len() == 1 {
      let single = &lits[0];
      quote!(#[cfg(#single)])
    } else {
      quote!(#[cfg(all(#(#lits),*))])
    };
    let mut active = generics.clone();
    active.params.clear();
    for (param, pred_idx) in generics.params.iter().zip(&param_pred_idx) {
      let include = match pred_idx {
        None => true,
        Some(idx) => (mask & (1usize << *idx)) != 0,
      };
      if include {
        let mut kept = param.clone();
        strip_plain_cfg_attrs(&mut kept);
        active.params.push(kept);
      }
    }
    out.push((Some(branch_cfg), active));
  }
  Some(out)
}

fn generic_param_preds(param: &syn::GenericParam) -> Vec<TokenStream> {
  match param {
    syn::GenericParam::Lifetime(p) => existence_predicates(&[&p.attrs]),
    syn::GenericParam::Type(p) => existence_predicates(&[&p.attrs]),
    syn::GenericParam::Const(p) => existence_predicates(&[&p.attrs]),
  }
}

fn normalize_impl_param_attrs_vec(attrs: &mut Vec<Attribute>) {
  attrs.retain(|attr| !is_builtin(attr.path(), "cfg"));
  for attr in attrs {
    if let Some(rewritten) = rewrite_expect_in_meta(&attr.meta) {
      attr.meta = rewritten;
    }
  }
}

fn strip_plain_cfg_attrs(param: &mut syn::GenericParam) {
  let attrs = match param {
    syn::GenericParam::Lifetime(p) => &mut p.attrs,
    syn::GenericParam::Type(p) => &mut p.attrs,
    syn::GenericParam::Const(p) => &mut p.attrs,
  };
  normalize_impl_param_attrs_vec(attrs);
}

/// Renders the target generic arguments (`<...>`) for `generics`, bracing every const-generic
/// argument (`{ N }`) so an in-scope type alias with the same name cannot hijack it (E0747).
pub(crate) fn ty_generics_tokens(generics: &Generics) -> TokenStream {
  if generics.params.is_empty() {
    return TokenStream::new();
  }
  let args = ordered_generic_params(generics).map(generic_target_arg);
  quote!(<#(#args),*>)
}

fn ordered_generic_params(generics: &Generics) -> impl Iterator<Item = &syn::GenericParam> {
  generics
    .params
    .iter()
    .filter(|p| matches!(p, syn::GenericParam::Lifetime(_)))
    .chain(
      generics
        .params
        .iter()
        .filter(|p| !matches!(p, syn::GenericParam::Lifetime(_))),
    )
}

fn generic_target_arg(param: &syn::GenericParam) -> TokenStream {
  match param {
    syn::GenericParam::Lifetime(lt) => {
      let arg = &lt.lifetime;
      quote!(#arg)
    }
    syn::GenericParam::Type(tp) => {
      let arg = &tp.ident;
      quote!(#arg)
    }
    syn::GenericParam::Const(cp) => {
      let arg = &cp.ident;
      quote!({ #arg })
    }
  }
}

fn generic_param_tokens(
  param: &syn::GenericParam,
  uses: &[(String, LtUse)],
  crate_path: &Path,
) -> (TokenStream, TokenStream, TokenStream) {
  match param {
    syn::GenericParam::Lifetime(lt) => {
      let u = lt_use_of(uses, &lt.lifetime.ident);
      if u == LtUse::Unused {
        (TokenStream::new(), quote!('_,), TokenStream::new())
      } else {
        let mut decl = lt.clone();
        normalize_impl_param_attrs_vec(&mut decl.attrs);
        let arg = &lt.lifetime;
        let wp = if u == LtUse::MaybeUsed {
          quote!((): #crate_path::__private::UseLt<#arg>,)
        } else {
          TokenStream::new()
        };
        (quote!(#decl,), quote!(#arg,), wp)
      }
    }
    syn::GenericParam::Type(tp) => {
      let mut decl = tp.clone();
      normalize_impl_param_attrs_vec(&mut decl.attrs);
      decl.default = None;
      let target = generic_target_arg(param);
      (quote!(#decl,), quote!(#target,), TokenStream::new())
    }
    syn::GenericParam::Const(cp) => {
      let mut decl = cp.clone();
      normalize_impl_param_attrs_vec(&mut decl.attrs);
      decl.default = None;
      let target = generic_target_arg(param);
      (quote!(#decl,), quote!(#target,), TokenStream::new())
    }
  }
}

type GenericStep = (
  TokenStream,
  TokenStream,
  TokenStream,
  TokenStream,
  TokenStream,
  TokenStream,
  TokenStream,
);

fn partition_generic_steps(
  generics: &Generics,
  extra_impl_lt: Option<&syn::Lifetime>,
  uses: &[(String, LtUse)],
  crate_path: &Path,
) -> (TokenStream, TokenStream, TokenStream, Vec<GenericStep>) {
  let mut init_gp = TokenStream::new();
  let mut init_ta = TokenStream::new();
  let mut init_wp = TokenStream::new();
  if let Some(lt) = extra_impl_lt {
    init_gp.extend(quote!(#lt,));
  }
  let mut steps: Vec<GenericStep> = Vec::new();
  for param in ordered_generic_params(generics) {
    let raw = generic_param_preds(param);
    let (gp, ta, wp) = generic_param_tokens(param, uses, crate_path);
    if raw.is_empty() {
      if let Some(last) = steps.last_mut() {
        last.4.extend(gp);
        last.5.extend(ta);
        last.6.extend(wp);
      } else {
        init_gp.extend(gp);
        init_ta.extend(ta);
        init_wp.extend(wp);
      }
    } else {
      let pred = if raw.len() == 1 {
        raw[0].clone()
      } else {
        quote!(all(#(#raw),*))
      };
      steps.push((
        pred,
        gp,
        ta,
        wp,
        TokenStream::new(),
        TokenStream::new(),
        TokenStream::new(),
      ));
    }
  }
  (init_gp, init_ta, init_wp, steps)
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum LtUse {
  Unused,
  MaybeUsed,
  Uncond,
}

impl LtUse {
  fn record(&mut self, in_cond: bool) {
    let next = if in_cond {
      Self::MaybeUsed
    } else {
      Self::Uncond
    };
    if next > *self {
      *self = next;
    }
  }
}

fn lt_use_of(uses: &[(String, LtUse)], ident: &Ident) -> LtUse {
  let name = unraw(ident);
  uses
    .iter()
    .find(|(n, _)| *n == name)
    .map_or(LtUse::Uncond, |(_, u)| *u)
}

fn format_impl_generics(
  generics: &Generics,
  extra_impl_lt: Option<&Lifetime>,
  uses: &[(String, LtUse)],
  crate_path: &Path,
) -> (TokenStream, TokenStream, Vec<WherePredicate>) {
  let mut impl_params: Vec<TokenStream> = Vec::new();
  if let Some(lt) = extra_impl_lt {
    impl_params.push(quote!(#lt));
  }
  let mut target_args: Vec<TokenStream> = Vec::new();
  let mut extra_preds: Vec<WherePredicate> = Vec::new();
  for param in ordered_generic_params(generics) {
    match param {
      syn::GenericParam::Lifetime(lt) => {
        let u = lt_use_of(uses, &lt.lifetime.ident);
        if u == LtUse::Unused {
          target_args.push(quote!('_));
        } else {
          let mut decl = lt.clone();
          normalize_impl_param_attrs_vec(&mut decl.attrs);
          impl_params.push(quote!(#decl));
          let arg = &lt.lifetime;
          target_args.push(quote!(#arg));
          if u == LtUse::MaybeUsed {
            extra_preds.push(parse_quote!((): #crate_path::__private::UseLt<#arg>));
          }
        }
      }
      syn::GenericParam::Type(tp) => {
        let mut decl = tp.clone();
        normalize_impl_param_attrs_vec(&mut decl.attrs);
        decl.default = None;
        impl_params.push(quote!(#decl));
        let arg = &tp.ident;
        target_args.push(quote!(#arg));
      }
      syn::GenericParam::Const(cp) => {
        let mut decl = cp.clone();
        normalize_impl_param_attrs_vec(&mut decl.attrs);
        decl.default = None;
        impl_params.push(quote!(#decl));
        let arg = &cp.ident;
        target_args.push(quote!({ #arg }));
      }
    }
  }
  let impl_generics = if impl_params.is_empty() {
    TokenStream::new()
  } else {
    quote!(<#(#impl_params),*>)
  };
  let ty_generics = if target_args.is_empty() {
    TokenStream::new()
  } else {
    quote!(<#(#target_args),*>)
  };
  (impl_generics, ty_generics, extra_preds)
}

fn classify_impl_lifetimes(
  generics: &Generics,
  uncond_streams: &[&TokenStream],
  uncond_slices: &[&[TokenStream]],
  gated_preds: &[(TokenStream, Vec<TokenStream>)],
  assoc_list: &TokenStream,
) -> Vec<(String, LtUse)> {
  let mut uses: Vec<(String, LtUse)> = generics
    .lifetimes()
    .map(|lp| (unraw(&lp.lifetime.ident), LtUse::Unused))
    .collect();
  if uses.is_empty() {
    return uses;
  }
  for param in &generics.params {
    let gated = !generic_param_preds(param).is_empty();
    match param {
      syn::GenericParam::Type(tp) => {
        for bound in &tp.bounds {
          scan_sig_tokens(bound.to_token_stream(), gated, &mut uses);
        }
      }
      syn::GenericParam::Const(cp) => {
        scan_sig_tokens(cp.ty.to_token_stream(), gated, &mut uses);
      }
      syn::GenericParam::Lifetime(_) => {}
    }
  }
  for stream in uncond_streams {
    scan_sig_tokens((*stream).clone(), false, &mut uses);
  }
  for slice in uncond_slices {
    for stream in *slice {
      scan_sig_tokens(stream.clone(), false, &mut uses);
    }
  }
  for (_, bounds) in gated_preds {
    for bound in bounds {
      scan_sig_tokens(bound.clone(), true, &mut uses);
    }
  }
  let mut flat_assoc = Vec::new();
  flatten_none_groups(assoc_list.clone(), &mut flat_assoc);
  if flat_assoc.len() == 1
    && matches!(&flat_assoc[0], TokenTree::Group(g) if g.delimiter() == Delimiter::Brace)
  {
    if let TokenTree::Group(g) = flat_assoc.pop().expect("one brace group") {
      scan_assoc_items(g.stream(), &mut uses);
    }
  } else {
    scan_sig_tokens(assoc_list.clone(), true, &mut uses);
  }

  loop {
    let mut changed = false;
    for param in &generics.params {
      let syn::GenericParam::Lifetime(lp) = param else {
        continue;
      };
      let name = unraw(&lp.lifetime.ident);
      let is_kept = uses
        .iter()
        .find(|(n, _)| *n == name)
        .is_some_and(|(_, u)| *u != LtUse::Unused);
      if !is_kept {
        continue;
      }
      let gated = !generic_param_preds(param).is_empty();
      for bound in &lp.bounds {
        let bname = unraw(&bound.ident);
        if let Some((_, entry)) = uses.iter_mut().find(|(n, _)| *n == bname) {
          let prev = *entry;
          entry.record(gated);
          if *entry != prev {
            changed = true;
          }
        }
      }
    }
    if !changed {
      break;
    }
  }
  uses
}

fn flatten_none_groups(tokens: TokenStream, out: &mut Vec<TokenTree>) {
  for tt in tokens {
    match tt {
      TokenTree::Group(g) if g.delimiter() == Delimiter::None => {
        flatten_none_groups(g.stream(), out);
      }
      other => out.push(other),
    }
  }
}

fn bracket_has_cfg(tokens: TokenStream) -> bool {
  let Ok(meta) = syn::parse2::<Meta>(tokens) else {
    return false;
  };
  let mut out = Vec::new();
  select_meta(&meta, None, &|m| is_builtin(m.path(), "cfg"), &mut out);
  !out.is_empty()
}

fn is_non_macro_keyword(ident: &Ident) -> bool {
  matches!(
    ident.to_string().as_str(),
    "if" | "while" | "match" | "return" | "break" | "let"
  )
}

fn scan_assoc_items(tokens: TokenStream, uses: &mut [(String, LtUse)]) {
  let mut flat = Vec::new();
  flatten_none_groups(tokens, &mut flat);
  let mut iter = flat.into_iter().peekable();
  let mut item_gated = false;
  let mut after_eq = false;
  let mut angle_depth = 0usize;
  let mut prev_ident_for_macro = false;
  let mut prev_was_bang = false;
  let mut prev_punct: Option<char> = None;

  while let Some(tt) = iter.next() {
    match tt {
      TokenTree::Punct(p)
        if p.as_char() == '#'
          && matches!(iter.peek(), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Bracket) =>
      {
        let Some(TokenTree::Group(bracket)) = iter.next() else {
          unreachable!()
        };
        if bracket_has_cfg(bracket.stream()) {
          item_gated = true;
        }
        prev_ident_for_macro = false;
        prev_was_bang = false;
        prev_punct = None;
      }
      TokenTree::Punct(p) => {
        let ch = p.as_char();
        if ch == '\'' {
          if matches!(iter.peek(), Some(TokenTree::Ident(_))) {
            let Some(TokenTree::Ident(id)) = iter.next() else {
              unreachable!()
            };
            let name = unraw(&id);
            if let Some((_, u)) = uses.iter_mut().find(|(n, _)| *n == name) {
              u.record(item_gated || after_eq);
            }
          }
          prev_ident_for_macro = false;
          prev_was_bang = false;
          prev_punct = None;
        } else if ch == '!'
          && prev_ident_for_macro
          && matches!(iter.peek(), Some(TokenTree::Group(_)))
        {
          for (_, u) in uses.iter_mut() {
            u.record(true);
          }
          prev_ident_for_macro = false;
          prev_was_bang = true;
          prev_punct = Some('!');
        } else {
          if ch == '<' {
            angle_depth += 1;
          } else if ch == '>' && !matches!(prev_punct, Some('-' | '=')) {
            angle_depth = angle_depth.saturating_sub(1);
          } else if ch == '='
            && angle_depth == 0
            && !matches!(prev_punct, Some('=' | '!' | '<' | '>'))
            && !matches!(iter.peek(), Some(TokenTree::Punct(np)) if matches!(np.as_char(), '=' | '>'))
          {
            after_eq = true;
          } else if ch == ';' && angle_depth == 0 {
            item_gated = false;
            after_eq = false;
          }
          prev_ident_for_macro = false;
          prev_was_bang = false;
          prev_punct = Some(ch);
        }
      }
      TokenTree::Ident(id) => {
        prev_ident_for_macro = !is_non_macro_keyword(&id);
        prev_was_bang = false;
        prev_punct = None;
      }
      TokenTree::Group(g) => {
        let was_bang = prev_was_bang;
        prev_ident_for_macro = false;
        prev_was_bang = false;
        prev_punct = None;
        match g.delimiter() {
          Delimiter::Brace => {
            scan_sig_tokens(g.stream(), true, uses);
            if angle_depth == 0 && !after_eq && !was_bang {
              item_gated = false;
              after_eq = false;
            }
          }
          Delimiter::Parenthesis | Delimiter::Bracket | Delimiter::None => {
            scan_sig_tokens(g.stream(), item_gated || after_eq || was_bang, uses);
          }
        }
      }
      TokenTree::Literal(_) => {
        prev_ident_for_macro = false;
        prev_was_bang = false;
        prev_punct = None;
      }
    }
  }
}

fn scan_sig_tokens(tokens: TokenStream, parent_cond: bool, uses: &mut [(String, LtUse)]) {
  let mut flat = Vec::new();
  flatten_none_groups(tokens, &mut flat);
  let mut iter = flat.into_iter().peekable();
  let mut elem_gated = false;
  let mut angle_depth = 0usize;
  let mut prev_ident_for_macro = false;
  let mut prev_was_bang = false;
  let mut prev_punct: Option<char> = None;

  while let Some(tt) = iter.next() {
    match tt {
      TokenTree::Punct(p)
        if p.as_char() == '#'
          && matches!(iter.peek(), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Bracket) =>
      {
        let Some(TokenTree::Group(bracket)) = iter.next() else {
          unreachable!()
        };
        if bracket_has_cfg(bracket.stream()) {
          elem_gated = true;
        }
        prev_ident_for_macro = false;
        prev_was_bang = false;
        prev_punct = None;
      }
      TokenTree::Punct(p) => {
        let ch = p.as_char();
        if ch == '\'' {
          if matches!(iter.peek(), Some(TokenTree::Ident(_))) {
            let Some(TokenTree::Ident(id)) = iter.next() else {
              unreachable!()
            };
            let name = unraw(&id);
            if let Some((_, u)) = uses.iter_mut().find(|(n, _)| *n == name) {
              u.record(parent_cond || elem_gated);
            }
          }
          prev_ident_for_macro = false;
          prev_was_bang = false;
          prev_punct = None;
        } else if ch == '!'
          && prev_ident_for_macro
          && matches!(iter.peek(), Some(TokenTree::Group(_)))
        {
          for (_, u) in uses.iter_mut() {
            u.record(true);
          }
          prev_ident_for_macro = false;
          prev_was_bang = true;
          prev_punct = Some('!');
        } else {
          if ch == '<' {
            angle_depth += 1;
          } else if ch == '>' && !matches!(prev_punct, Some('-' | '=')) {
            angle_depth = angle_depth.saturating_sub(1);
          } else if matches!(ch, ',' | ';') && angle_depth == 0 {
            elem_gated = false;
          }
          prev_ident_for_macro = false;
          prev_was_bang = false;
          prev_punct = Some(ch);
        }
      }
      TokenTree::Ident(id) => {
        prev_ident_for_macro = !is_non_macro_keyword(&id);
        prev_was_bang = false;
        prev_punct = None;
      }
      TokenTree::Group(g) => {
        let was_bang = prev_was_bang;
        prev_ident_for_macro = false;
        prev_was_bang = false;
        prev_punct = None;
        match g.delimiter() {
          Delimiter::Brace => {
            scan_sig_tokens(g.stream(), true, uses);
          }
          Delimiter::Parenthesis | Delimiter::Bracket | Delimiter::None => {
            scan_sig_tokens(g.stream(), parent_cond || elem_gated || was_bang, uses);
          }
        }
      }
      TokenTree::Literal(_) => {
        prev_ident_for_macro = false;
        prev_was_bang = false;
        prev_punct = None;
      }
    }
  }
}

/// Pushes `tokens` into `list` if no existing item formats identically.
pub(crate) fn push_unique_tokens(list: &mut Vec<TokenStream>, tokens: TokenStream) {
  let key = tokens.to_string();
  if !list.iter().any(|existing| existing.to_string() == key) {
    list.push(tokens);
  }
}
