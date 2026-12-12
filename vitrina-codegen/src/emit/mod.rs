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
mod lifetimes;
mod method;
mod names;
mod options;
mod setters;
mod views;

use proc_macro2::{Delimiter, Ident, Span, TokenStream, TokenTree};
use quote::{ToTokens, quote};
use syn::{
  AngleBracketedGenericArguments, Attribute, ExprPath, GenericArgument, GenericParam, Generics,
  Index, Lifetime, Meta, Path, PathArguments, ReturnType, Type, TypeParamBound, Visibility,
  WherePredicate, parse_quote,
};

use crate::{
  ModelError, Rule, Site,
  model::{
    CommonOptions, Conversion, EnumModel, Families, FieldIdent, FieldModel, FieldShape,
    StructModel, StructShape, VariantFamilies, VariantShape, VecKey, ViewSpec,
  },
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
    let sanitized_storage;
    let mut path_aliases = Vec::new();
    let active_model = if item_dep_allow.is_some() {
      let (sanitized, aliases) = sanitize_struct_for_localized_impls(self, "__VitrinaItem");
      sanitized_storage = sanitized;
      path_aliases = aliases;
      &sanitized_storage
    } else {
      self
    };
    let fields = active_model.merge_fields()?;
    let item = ItemCx {
      attrs: active_model.item_attrs(),
      crate_path: active_model.crate_path(),
      generics: active_model.generics(),
      vis: active_model.vis(),
      generic: !active_model.generics().params.is_empty(),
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
          stem: stem(field, active_model.shape(), fields.len()),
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
    let methods = active_model.emit_methods(&field_cxs, &item_cfgs, target_ident, &mut registry)?;
    let default = default::emit(
      active_model,
      &field_cxs,
      &item_cfgs,
      target_ident,
      &mut registry,
    )?;
    let main_impls = match &item_dep_allow {
      Some(allow) => emit_localized_impl_scope(
        &item_cfgs,
        allow,
        &alias_ident,
        self.ident(),
        self.generics(),
        &path_aliases,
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
    }
    let inherent = (!methods.is_empty()).then(|| {
      emit_impl_item(ImplItem {
        outer_cfgs: item_cfgs,
        item_attrs: TokenStream::new(),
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
    let item_dep_allow = deprecation_allow_for(self.item_attrs());
    let sanitized_storage;
    let mut path_aliases = Vec::new();
    let active_model = if item_dep_allow.is_some() {
      let (sanitized, aliases) = sanitize_enum_for_localized_impls(self, "__VitrinaItem");
      sanitized_storage = sanitized;
      path_aliases = aliases;
      &sanitized_storage
    } else {
      self
    };
    let helpers = enums::emit(
      active_model,
      self.generics(),
      &item_cfgs,
      item_dep_allow.as_ref(),
      &path_aliases,
    )?;
    let views = views::emit(
      self.ident(),
      self.generics(),
      self.crate_path(),
      self.view_impl(),
      &item_cfgs,
      item_dep_allow.as_ref(),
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

  /// `Field: Sized`, for a method that moves the field's value: [`sized_bound_of`] the field's
  /// type.
  pub(crate) fn sized_bound(&self) -> Option<TokenStream> {
    sized_bound_of(self.ty(), self.item.generics)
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

  /// Returns the raw `cfg` predicates governing whether this field exists.
  pub(crate) fn raw_preds(&self) -> &[TokenStream] {
    &self.raw_preds
  }

  /// Returns the localized `allow(deprecated)` attribute needed when generated code reads, writes,
  /// or constructs this field, combining inherited item deprecation with the field's own
  /// existence-conjoined deprecation.
  pub(crate) fn access_dep_allow(&self) -> Option<TokenStream> {
    gated_deprecation_allow(&[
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
    func: &ExprPath,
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
    quote! {
      #assertion
      if ::core::option::Option::is_some(#shared_ref) {
        ::core::option::Option::Some(#func(#unwrap_inner))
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

  /// Emits a statement that mutably borrows this field as `&mut F` and runs `make`.
  pub(crate) fn mutate_stmt(&self, make: impl Fn(TokenStream) -> TokenStream) -> TokenStream {
    let access = self.access();
    let allow = self.access_dep_allow();
    make(allow_dep_expr(allow.as_ref(), quote!(&mut #access)))
  }

  /// Emits a statement that reads the field by value as `bool` (preventing deref coercion and
  /// unaligned references on packed structs) and writes its boolean negation back in place (F8).
  pub(crate) fn toggle_stmt(&self) -> TokenStream {
    let access = self.access();
    match self.access_dep_allow() {
      Some(allow) => quote! {
        #allow
        {
          let __vitrina_prev: ::core::primitive::bool = #access;
          #access = !__vitrina_prev;
        }
      },
      None => quote! {
        let __vitrina_prev: ::core::primitive::bool = #access;
        #access = !__vitrina_prev;
      },
    }
  }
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

/// The name of a field's parameter in a constructor, unrawed: its `rename` or its own name, which
/// the signature keeps as written, or `inner` for a newtype's field.
pub(crate) fn ctor_param_name(
  field: &FieldModel,
  shape: StructShape,
  field_count: usize,
) -> Option<String> {
  stem(field, shape, field_count)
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
  let mut segments = split_top_level_commas(&list.tokens);
  if segments.len() < 2 {
    return;
  }
  let inner = segments.remove(0);
  if inner.is_empty() {
    return;
  }
  let combined = match cond {
    Some(outer) => quote!(all(#outer, #inner)),
    None => inner,
  };
  for segment in segments {
    if segment.is_empty() {
      continue;
    }
    let Ok(meta) = syn::parse2::<Meta>(segment) else {
      continue;
    };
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

/// The `deprecated` a generated method inherits from its field or variant, `owner`, beside the
/// method's own attributes `own`: the method's own wins wherever it applies, and the owner's
/// applies elsewhere, each under its `cfg_attr`s, since rustc refuses two on one item.
pub(crate) fn inherited_deprecation(owner: &[Attribute], own: &[Attribute]) -> Vec<TokenStream> {
  let wanted = |meta: &Meta| is_builtin(meta.path(), "deprecated");
  let inherited = select_attrs(owner, &wanted);
  if inherited.is_empty() {
    return Vec::new();
  }
  match presence(own, &wanted) {
    Presence::Always => Vec::new(),
    Presence::Never => write_selected(inherited),
    Presence::Under(conds) => {
      let own_applies = cfg_any(conds);
      write_selected(
        inherited
          .into_iter()
          .map(|(cond, meta)| {
            let cond = match cond {
              Some(cond) => quote!(all(#cond, not(#own_applies))),
              None => quote!(not(#own_applies)),
            };
            (Some(cond), meta)
          })
          .collect(),
      )
    }
  }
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

/// `Ty: Sized` for a stored or by-value input type when the type at its top level may be unsized
/// for some of the item's parameters (§22.1): a bare type parameter, `T`, or an associated type
/// through one or through `Self`, `A::Tail` or `<T as Tr>::Out`. Any other type is sized whatever
/// it holds, a reference, `Option<&T>` or `Box<T>`, and is never copied into a predicate, where an
/// elided lifetime would not be allowed (E0637); nor is a projection that elides one (§22.3).
pub(crate) fn sized_bound_of(ty: &Type, generics: &Generics) -> Option<TokenStream> {
  let mut form = ty;
  loop {
    form = match form {
      Type::Group(group) => &*group.elem,
      Type::Paren(paren) => &*paren.elem,
      _ => break,
    };
  }
  let may_be_unsized = crate::model::is_bare_param(form, generics) || is_projection(form, generics);
  if !may_be_unsized
    || lifetimes::Elision::of(form).elided > 0
    || crate::model::merge::holds_impl_trait(form)
  {
    return None;
  }
  Some(quote!(#form: ::core::marker::Sized))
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

/// Wraps `expr` in a two-statement block carrying `allow` on its `let` binding, so `allow`
/// applies strictly to `expr` in any expression position (call arguments, struct initializers,
/// `return`, tail expressions, and packed field reads) without triggering `unused_braces`,
/// `E0658`, or `clippy::let_and_return`.
pub(crate) fn allow_dep_expr(allow: Option<&TokenStream>, expr: TokenStream) -> TokenStream {
  match allow {
    Some(allow) => quote!({
      #allow
      let __vitrina_dep = #expr;
      __vitrina_dep
    }),
    None => expr,
  }
}

/// Returns `#[allow(deprecated)]` under the exact condition(s) where `attrs` carries
/// `#[deprecated]`: unconditional `#[allow(deprecated)]` for a plain `#[deprecated]`,
/// `#[cfg_attr(cond, allow(deprecated))]` when nested under `#[cfg_attr]`, or `None` when absent.
pub(crate) fn deprecation_allow_for(attrs: &[Attribute]) -> Option<TokenStream> {
  gated_deprecation_allow(&[(&[], attrs)])
}

/// Combines `(existence_slices, dep_attrs)` pairs, conjoining each entry's `#[cfg]` existence
/// predicates with its `#[deprecated]` condition before taking their union across entries.
pub(crate) fn gated_deprecation_allow(
  entries: &[(&[&[Attribute]], &[Attribute])],
) -> Option<TokenStream> {
  let wanted = |meta: &Meta| is_builtin(meta.path(), "deprecated");
  let mut conds = Vec::new();
  for (existence_slices, dep_attrs) in entries {
    let mut preds = existence_predicates(existence_slices);
    match presence(dep_attrs, &wanted) {
      Presence::Never => {}
      Presence::Always => {
        if preds.is_empty() {
          return Some(quote!(#[allow(deprecated)]));
        }
        push_unique_tokens(&mut conds, cfg_all(preds));
      }
      Presence::Under(sub) => {
        let dep_cond = cfg_any(sub);
        if preds.is_empty() {
          push_unique_tokens(&mut conds, dep_cond);
        } else {
          preds.push(dep_cond);
          push_unique_tokens(&mut conds, cfg_all(preds));
        }
      }
    }
  }
  if conds.is_empty() {
    None
  } else {
    let cond = cfg_any(conds);
    Some(quote!(#[cfg_attr(#cond, allow(deprecated))]))
  }
}

/// Formats a `#[cfg]`-gated call or tuple-constructor argument.
///
/// Compound expressions (`1 + 2`, `*c.borrow()`) are parenthesised so `#[cfg(...)]` attaches to
/// the whole argument rather than its leading operand (E0658) while keeping the enclosing call's
/// temporary lifetime scope in both editions 2021 and 2024. Expressions already enclosed in
/// `(...)` need no outer parentheses, avoiding `clippy::double_parens`.
pub(crate) fn cfg_call_arg(cfgs: &[TokenStream], expr: TokenStream) -> TokenStream {
  if cfgs.is_empty() {
    return expr;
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

fn param_lint_attrs(attrs: &[Attribute]) -> Vec<TokenStream> {
  const LEVELS: [&str; 5] = ["allow", "warn", "deny", "forbid", "expect"];
  let selected = select_attrs(attrs, &|meta| {
    LEVELS.iter().any(|level| is_builtin(meta.path(), level))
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
      let default = tp.default.as_ref().map(|(eq, ty)| quote!(#eq #ty));
      quote!(#(#lint_attrs)* #ident #default)
    }
    GenericParam::Const(cp) => {
      let lint_attrs = param_lint_attrs(&cp.attrs);
      let ident = &cp.ident;
      let ty = &cp.ty;
      let default = cp.default.as_ref().map(|(eq, expr)| quote!(#eq #expr));
      quote!(#(#lint_attrs)* const #ident: #ty #default)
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

pub(crate) struct LocalizedPathAlias {
  ident: Ident,
  has_type_param_bounds: bool,
  decl_generics: TokenStream,
  rhs_path: TokenStream,
}

/// Wraps `impls` in `const _: () = { #item_dep_allow type #alias_ident ... = #ident ...; #impls };`
/// so item-level deprecation is localized to the private type alias and never suppresses
/// deprecation diagnostics inside associated methods, constants, or isolated helpers.
pub(crate) fn emit_localized_impl_scope(
  item_cfgs: &[TokenStream],
  item_dep_allow: &TokenStream,
  alias_ident: &Ident,
  ident: &Ident,
  generics: &Generics,
  path_aliases: &[LocalizedPathAlias],
  impls: TokenStream,
) -> TokenStream {
  if impls.is_empty() {
    return TokenStream::new();
  }
  let alias_defs = match active_generics_branches(generics) {
    Some(branches) => {
      let defs = branches.into_iter().map(|(branch_cfg, active_gen)| {
        let alias_gen = alias_generics_tokens(&active_gen);
        let ty_gen = ty_generics_tokens(&active_gen);
        quote! {
          #branch_cfg
          #item_dep_allow
          type #alias_ident #alias_gen = #ident #ty_gen;
        }
      });
      quote!(#(#defs)*)
    }
    None => emit_macro_chain_alias(item_dep_allow, alias_ident, ident, generics),
  };
  let extra_path_defs = path_aliases.iter().filter_map(|pa| {
    let usage_cfg = usage_cfg_of_ident(&impls, &pa.ident)?;
    let pa_ident = &pa.ident;
    let decl_gen = &pa.decl_generics;
    let rhs_path = &pa.rhs_path;
    let tab_allow = pa
      .has_type_param_bounds
      .then(|| quote!(#[allow(type_alias_bounds)]));
    Some(quote! {
      #usage_cfg
      #item_dep_allow
      #tab_allow
      type #pa_ident #decl_gen = #rhs_path;
    })
  });
  quote! {
    #(#item_cfgs)*
    const _: () = {
      #alias_defs
      #(#extra_path_defs)*
      #impls
    };
  }
}

struct LeadingOuterAttrs(Vec<Attribute>);

impl syn::parse::Parse for LeadingOuterAttrs {
  fn parse(input: syn::parse::ParseStream<'_>) -> syn::Result<Self> {
    let attrs = input.call(Attribute::parse_outer)?;
    let _: TokenStream = input.parse()?;
    Ok(Self(attrs))
  }
}

fn token_stream_mentions_ident(tokens: &TokenStream, target_raw: &str) -> bool {
  for tt in tokens.clone() {
    match tt {
      TokenTree::Ident(id) if unraw(&id) == target_raw => return true,
      TokenTree::Group(g) if token_stream_mentions_ident(&g.stream(), target_raw) => return true,
      _ => {}
    }
  }
  false
}

/// Determines whether `ident` is referenced in `impls` and, if every reference sits under
/// `#[cfg(...)]` attributes, returns their disjunction `Some(Some(quote!(#[cfg(...)])))` so the
/// private path alias is never dead code under `#![forbid(dead_code)]`.
fn usage_cfg_of_ident(impls: &TokenStream, ident: &Ident) -> Option<Option<TokenStream>> {
  let target_raw = unraw(ident);
  if !token_stream_mentions_ident(impls, &target_raw) {
    return None;
  }
  let Ok(file) = syn::parse2::<syn::File>(impls.clone()) else {
    return Some(None);
  };
  let mut or_branches: Vec<TokenStream> = Vec::new();
  let mut or_keys: Vec<String> = Vec::new();
  let mut record_use = |preds: Vec<TokenStream>| -> bool {
    if preds.is_empty() {
      return true;
    }
    let branch = cfg_all(preds);
    let key = branch.to_string();
    if !or_keys.contains(&key) {
      or_keys.push(key);
      or_branches.push(branch);
    }
    false
  };
  let assoc_attrs = |assoc: &syn::ImplItem| -> &[Attribute] {
    match assoc {
      syn::ImplItem::Fn(f) => &f.attrs,
      syn::ImplItem::Const(c) => &c.attrs,
      syn::ImplItem::Type(t) => &t.attrs,
      syn::ImplItem::Macro(m) => &m.attrs,
      _ => &[],
    }
  };

  for item in &file.items {
    match item {
      syn::Item::Impl(item_impl) => {
        let impl_preds = existence_predicates(&[&item_impl.attrs]);
        let mut hdr = item_impl.generics.to_token_stream();
        if let Some((path, _)) = &item_impl.trait_ {
          path.to_tokens(&mut hdr);
        }
        item_impl.self_ty.to_tokens(&mut hdr);
        if token_stream_mentions_ident(&hdr, &target_raw) && record_use(impl_preds.clone()) {
          return Some(None);
        }
        for assoc in &item_impl.items {
          if token_stream_mentions_ident(&assoc.to_token_stream(), &target_raw) {
            let mut preds = impl_preds.clone();
            preds.extend(existence_predicates(&[assoc_attrs(assoc)]));
            if record_use(preds) {
              return Some(None);
            }
          }
        }
      }
      syn::Item::Const(item_const) => {
        if !token_stream_mentions_ident(&item_const.to_token_stream(), &target_raw) {
          continue;
        }
        let const_preds = existence_predicates(&[&item_const.attrs]);
        let mut handled_macro = false;
        if let syn::Expr::Block(eb) = &*item_const.expr {
          if let Some(syn::Stmt::Macro(sm)) = eb.block.stmts.last() {
            let groups: Vec<TokenStream> = sm
              .mac
              .tokens
              .clone()
              .into_iter()
              .filter_map(|tt| match tt {
                TokenTree::Group(g) if g.delimiter() == Delimiter::Bracket => Some(g.stream()),
                _ => None,
              })
              .collect();
            if let Some(last_bracket) = groups.last() {
              let mut inner_iter = last_bracket.clone().into_iter();
              if let (Some(TokenTree::Group(brace)), None) = (inner_iter.next(), inner_iter.next())
              {
                if brace.delimiter() == Delimiter::Brace {
                  let brace_stream = brace.stream();
                  if let Ok(dummy_impl) =
                    syn::parse2::<syn::ItemImpl>(quote!(impl __VitrinaDummy { #brace_stream }))
                  {
                    handled_macro = true;
                    for prev in &groups[..groups.len() - 1] {
                      if token_stream_mentions_ident(prev, &target_raw)
                        && record_use(const_preds.clone())
                      {
                        return Some(None);
                      }
                    }
                    for assoc in &dummy_impl.items {
                      if token_stream_mentions_ident(&assoc.to_token_stream(), &target_raw) {
                        let mut preds = const_preds.clone();
                        preds.extend(existence_predicates(&[assoc_attrs(assoc)]));
                        if record_use(preds) {
                          return Some(None);
                        }
                      }
                    }
                  }
                }
              }
            }
            if !handled_macro && groups.len() >= 3 {
              let fn_head = &groups[groups.len() - 2];
              let fn_body = &groups[groups.len() - 1];
              if let Ok(LeadingOuterAttrs(attrs)) =
                syn::parse2::<LeadingOuterAttrs>(fn_head.clone())
              {
                handled_macro = true;
                for prev in &groups[..groups.len() - 2] {
                  if token_stream_mentions_ident(prev, &target_raw)
                    && record_use(const_preds.clone())
                  {
                    return Some(None);
                  }
                }
                if token_stream_mentions_ident(fn_head, &target_raw)
                  || token_stream_mentions_ident(fn_body, &target_raw)
                {
                  let mut preds = const_preds.clone();
                  preds.extend(existence_predicates(&[&attrs]));
                  if record_use(preds) {
                    return Some(None);
                  }
                }
              }
            }
          }
        }
        if !handled_macro && record_use(const_preds) {
          return Some(None);
        }
      }
      other => {
        if token_stream_mentions_ident(&other.to_token_stream(), &target_raw) {
          return Some(None);
        }
      }
    }
  }
  if or_branches.is_empty() {
    None
  } else {
    let pred = cfg_any(or_branches);
    Some(Some(quote!(#[cfg(#pred)])))
  }
}

fn emit_macro_chain_alias(
  item_dep_allow: &TokenStream,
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
        #item_dep_allow
        type #alias_ident = #ident;
      };
      ([$($__vitrina_gp:tt)+] [$($__vitrina_ta:tt)+]) => {
        #item_dep_allow
        type #alias_ident<$($__vitrina_gp)+> = #ident<$($__vitrina_ta)+>;
      };
    }
    #(#gp_defs)*
    __vitrina_alias_gp0!([#init_gp] [#init_ta] #(#gp_groups)*);
  }
}

/// Rewrites type-level self-references to a deprecated item into `Self` (for an identical
/// unqualified generic instantiation), `alias_name` (`__VitrinaItem`, for non-uniform or
/// lifetime/defaulted unqualified instantiations), or a path-preserving localized alias
/// (`__VitrinaPath<k>`, for `self::`, `super::`, or `crate::`-qualified recursive paths), leaving
/// user value expressions and unrelated types untouched.
struct ItemSelfSanitizer<'a> {
  item_raw: String,
  alias_name: &'a str,
  generics: &'a Generics,
  can_use_self_for_matching_args: bool,
  path_aliases: Vec<LocalizedPathAlias>,
  path_alias_keys: Vec<(bool, String, String)>,
}

impl<'a> ItemSelfSanitizer<'a> {
  fn new(ident: &Ident, alias_name: &'a str, generics: &'a Generics) -> Self {
    let can_use_self_for_matching_args = generics.lifetimes().next().is_none()
      && generics
        .params
        .iter()
        .all(|param| generic_param_preds(param).is_empty());
    Self {
      item_raw: unraw(ident),
      alias_name,
      generics,
      can_use_self_for_matching_args,
      path_aliases: Vec::new(),
      path_alias_keys: Vec::new(),
    }
  }

  fn is_same_instantiation(&self, args: &PathArguments) -> bool {
    if self.generics.params.is_empty() {
      return args.is_empty();
    }
    if !self.can_use_self_for_matching_args {
      return false;
    }
    let PathArguments::AngleBracketed(ab) = args else {
      return false;
    };
    if ab.args.len() != self.generics.params.len() {
      return false;
    }
    ab.args
      .iter()
      .zip(self.generics.params.iter())
      .all(|(arg, param)| match param {
        GenericParam::Type(tp) => is_bare_type_arg(arg, &tp.ident),
        GenericParam::Const(cp) => is_bare_const_arg(arg, &cp.ident),
        GenericParam::Lifetime(_) => false,
      })
  }

  fn is_qualified_self_candidate(&self, path: &Path) -> bool {
    if path.leading_colon.is_some() || path.segments.len() < 2 {
      return false;
    }
    let len = path.segments.len();
    let last = &path.segments[len - 1];
    if unraw(&last.ident) != self.item_raw
      || matches!(last.arguments, PathArguments::Parenthesized(_))
    {
      return false;
    }
    if path.segments[..len - 1]
      .iter()
      .any(|seg| !matches!(seg.arguments, PathArguments::None))
    {
      return false;
    }
    let first = &path.segments[0].ident;
    (first == "self" && len == 2) || first == "crate" || first == "super"
  }

  fn intern_qualified_path(&mut self, path: &Path) -> Option<Path> {
    let len = path.segments.len();
    let last = &path.segments[len - 1];
    let mut prefix_path = path.clone();
    prefix_path.segments[len - 1].arguments = PathArguments::None;

    let mut lt_decls: Vec<TokenStream> = Vec::new();
    let mut tc_decls: Vec<TokenStream> = Vec::new();
    let mut rhs_args: Vec<TokenStream> = Vec::new();
    let mut call_args: Vec<TokenStream> = Vec::new();
    let mut has_bounds = false;

    match &last.arguments {
      PathArguments::Parenthesized(_) => return None,
      PathArguments::None => {}
      PathArguments::AngleBracketed(ab) => {
        for (idx, arg) in ab.args.iter().enumerate() {
          match arg {
            GenericArgument::Lifetime(lt) => {
              if lt.ident == "static" {
                rhs_args.push(quote!(#lt));
              } else {
                let p_lt = Lifetime::new(&format!("'__vitrina_{idx}"), Span::call_site());
                lt_decls.push(quote!(#p_lt));
                rhs_args.push(quote!(#p_lt));
                call_args.push(quote!(#lt));
              }
            }
            GenericArgument::Const(expr) => {
              if let Some(cp) = self
                .generics
                .const_params()
                .find(|cp| is_bare_const_arg(arg, &cp.ident))
              {
                let p_c = Ident::new(&format!("__VITRINA_{idx}"), Span::call_site());
                let cp_ty = &cp.ty;
                let cp_ident = &cp.ident;
                tc_decls.push(quote!(const #p_c: #cp_ty));
                rhs_args.push(quote!({ #p_c }));
                call_args.push(quote!({ #cp_ident }));
              } else if tokens_mention_item_or_reserved(expr.to_token_stream(), self.generics) {
                return None;
              } else {
                rhs_args.push(quote!(#expr));
              }
            }
            GenericArgument::Type(ty) => {
              if let Some(cp) = self
                .generics
                .const_params()
                .find(|cp| is_bare_const_arg(arg, &cp.ident))
              {
                let p_c = Ident::new(&format!("__VITRINA_{idx}"), Span::call_site());
                let cp_ty = &cp.ty;
                let cp_ident = &cp.ident;
                tc_decls.push(quote!(const #p_c: #cp_ty));
                rhs_args.push(quote!({ #p_c }));
                call_args.push(quote!({ #cp_ident }));
              } else if crate::model::mentions_param(ty, self.generics)
                || tokens_mention_vitrina_or_lifetime(ty.to_token_stream())
                || crate::model::merge::holds_impl_trait(ty)
              {
                let p_t = Ident::new(&format!("__Vitrina{idx}"), Span::call_site());
                tc_decls.push(quote!(#p_t: ?::core::marker::Sized));
                rhs_args.push(quote!(#p_t));
                call_args.push(quote!(#ty));
                has_bounds = true;
              } else {
                rhs_args.push(quote!(#ty));
              }
            }
            _ => return None,
          }
        }
      }
    }

    let all_decls: Vec<TokenStream> = lt_decls.into_iter().chain(tc_decls).collect();
    let decl_generics = if all_decls.is_empty() {
      TokenStream::new()
    } else {
      quote!(<#(#all_decls),*>)
    };
    let rhs_path = if rhs_args.is_empty() {
      quote!(#prefix_path)
    } else {
      quote!(#prefix_path<#(#rhs_args),*>)
    };

    let key = (has_bounds, decl_generics.to_string(), rhs_path.to_string());
    let alias_ident = match self.path_alias_keys.iter().position(|k| *k == key) {
      Some(existing) => self.path_aliases[existing].ident.clone(),
      None => {
        let next_idx = self.path_aliases.len();
        let ident = Ident::new(&format!("__VitrinaPath{next_idx}"), Span::call_site());
        self.path_alias_keys.push(key);
        self.path_aliases.push(LocalizedPathAlias {
          ident: ident.clone(),
          has_type_param_bounds: has_bounds,
          decl_generics,
          rhs_path,
        });
        ident
      }
    };

    let span = last.ident.span();
    let call_ident = Ident::new(&alias_ident.to_string(), span);
    if call_args.is_empty() {
      Some(Path::from(call_ident))
    } else {
      Some(parse_quote!(#call_ident<#(#call_args),*>))
    }
  }

  fn ty(&mut self, ty: &mut Type) {
    match ty {
      Type::Array(array) => self.ty(&mut array.elem),
      Type::FnPtr(fn_ptr) => {
        for arg in &mut fn_ptr.inputs {
          self.ty(&mut arg.ty);
        }
        self.ret(&mut fn_ptr.output);
      }
      Type::Group(group) => self.ty(&mut group.elem),
      Type::ImplTrait(imp) => {
        for bound in &mut imp.bounds {
          self.bound(bound);
        }
      }
      Type::Paren(paren) => self.ty(&mut paren.elem),
      Type::Path(tp) => {
        if let Some(qself) = &mut tp.qself {
          self.ty(&mut qself.ty);
        }
        for seg in &mut tp.path.segments {
          self.segment_args(&mut seg.arguments);
        }
        if tp.qself.is_none() && tp.path.leading_colon.is_none() {
          if tp.path.segments.len() == 1 {
            let first = &mut tp.path.segments[0];
            if unraw(&first.ident) == self.item_raw
              && !matches!(first.arguments, PathArguments::Parenthesized(_))
            {
              if self.is_same_instantiation(&first.arguments) {
                first.ident = Ident::new("Self", first.ident.span());
                first.arguments = PathArguments::None;
              } else {
                first.ident = Ident::new(self.alias_name, first.ident.span());
                if first.arguments.is_empty() {
                  first.arguments = PathArguments::None;
                }
              }
            }
          } else if self.is_qualified_self_candidate(&tp.path) {
            if let Some(rewritten) = self.intern_qualified_path(&tp.path) {
              tp.path = rewritten;
            }
          }
        }
      }
      Type::Ptr(ptr) => self.ty(&mut ptr.elem),
      Type::Reference(reference) => self.ty(&mut reference.elem),
      Type::Slice(slice) => self.ty(&mut slice.elem),
      Type::TraitObject(object) => {
        for bound in &mut object.bounds {
          self.bound(bound);
        }
      }
      Type::Tuple(tuple) => {
        for elem in &mut tuple.elems {
          self.ty(elem);
        }
      }
      _ => {}
    }
  }

  fn segment_args(&mut self, args: &mut PathArguments) {
    match args {
      PathArguments::None => {}
      PathArguments::AngleBracketed(ab) => self.angle_args(ab),
      PathArguments::Parenthesized(parens) => {
        for arg in &mut parens.inputs {
          self.ty(&mut arg.ty);
        }
        self.ret(&mut parens.output);
      }
    }
  }

  fn angle_args(&mut self, ab: &mut AngleBracketedGenericArguments) {
    for arg in &mut ab.args {
      match arg {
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
          for bound in &mut constraint.bounds {
            self.bound(bound);
          }
        }
        _ => {}
      }
    }
  }

  fn bound(&mut self, bound: &mut TypeParamBound) {
    if let TypeParamBound::Trait(tb) = bound {
      for seg in &mut tb.path.segments {
        self.segment_args(&mut seg.arguments);
      }
    }
  }

  fn ret(&mut self, output: &mut ReturnType) {
    if let ReturnType::Type(_, ty) = output {
      self.ty(ty);
    }
  }

  fn where_predicate(&mut self, pred: &mut WherePredicate) {
    if let WherePredicate::Type(pt) = pred {
      self.ty(&mut pt.bounded_ty);
      for bound in &mut pt.bounds {
        self.bound(bound);
      }
    }
  }

  fn generics_bounds(&mut self, generics: &mut Generics) {
    for param in &mut generics.params {
      if let GenericParam::Type(tp) = param {
        for bound in &mut tp.bounds {
          self.bound(bound);
        }
      }
    }
    if let Some(wc) = &mut generics.where_clause {
      for pred in &mut wc.predicates {
        self.where_predicate(pred);
      }
    }
  }

  fn common(&mut self, common: &mut CommonOptions) {
    for pred in common.bounds_mut() {
      self.where_predicate(pred);
    }
  }

  fn view(&mut self, view: &mut ViewSpec) {
    match view {
      ViewSpec::TraitAs(ty) => self.ty(ty),
      ViewSpec::Pinned(pinned) => self.ty(pinned.ty_mut()),
      _ => {}
    }
  }

  fn conversion(&mut self, conv: &mut Conversion) {
    match conv {
      Conversion::TryInto(try_into) => {
        if let Some(err) = try_into.error_mut() {
          self.ty(err);
        }
      }
      Conversion::Fn(fn_conv) => {
        if let Some(ty) = fn_conv.ty_mut() {
          self.ty(ty);
        }
        if let Some(err) = fn_conv.error_mut() {
          self.ty(err);
        }
      }
      _ => {}
    }
  }

  fn families(&mut self, families: &mut Families) {
    for spec in families.getters_mut() {
      self.common(spec.common_mut());
      if let Some(view) = spec.view_mut() {
        self.view(view);
      }
    }
    for spec in families.muts_mut() {
      self.common(spec.common_mut());
      if let Some(view) = spec.view_mut() {
        self.view(view);
      }
    }
    for spec in families.refs_mut() {
      self.common(spec.common_mut());
      if let Some(view) = spec.view_mut() {
        self.view(view);
      }
    }
    for spec in families.ref_muts_mut() {
      self.common(spec.common_mut());
      if let Some(view) = spec.view_mut() {
        self.view(view);
      }
    }
    for spec in families.intos_mut() {
      self.common(spec.common_mut());
    }
    for spec in families.setters_mut() {
      self.common(spec.common_mut());
      if let Some(conv) = spec.conversion_mut() {
        self.conversion(conv);
      }
    }
    for spec in families.withs_mut() {
      self.common(spec.common_mut());
      if let Some(conv) = spec.conversion_mut() {
        self.conversion(conv);
      }
    }
    for spec in families.clears_mut() {
      self.common(spec.common_mut());
    }
    for spec in families.updates_mut() {
      self.common(spec.common_mut());
    }
    for spec in families.maybe_sets_mut() {
      self.common(spec.common_mut());
    }
    for spec in families.maybe_withs_mut() {
      self.common(spec.common_mut());
    }
    for spec in families.withouts_mut() {
      self.common(spec.common_mut());
    }
    for spec in families.takes_mut() {
      self.common(spec.common_mut());
    }
    for spec in families.toggles_mut() {
      self.common(spec.common_mut());
    }
    for spec in families.set_ifs_mut() {
      self.common(spec.common_mut());
    }
    for spec in families.with_ifs_mut() {
      self.common(spec.common_mut());
    }
    for key in VecKey::ALL {
      self.common(families.vec_mut().row_mut(key).common_mut());
    }
  }

  fn variant_families(&mut self, families: &mut VariantFamilies) {
    for spec in families.predicates_mut() {
      self.common(spec.common_mut());
    }
    for spec in families.unwraps_mut() {
      self.common(spec.common_mut());
    }
    for spec in families.try_unwraps_mut() {
      self.common(spec.common_mut());
    }
  }
}

fn tokens_mention_vitrina_or_lifetime(tokens: TokenStream) -> bool {
  let mut iter = tokens.into_iter().peekable();
  while let Some(tt) = iter.next() {
    match tt {
      TokenTree::Punct(p) if p.as_char() == '\'' => {
        if let Some(TokenTree::Ident(id)) = iter.peek() {
          if unraw(id) != "static" {
            return true;
          }
          iter.next();
        }
      }
      TokenTree::Punct(p) if p.as_char() == '&' => return true,
      TokenTree::Ident(id) if unraw(&id).starts_with("__Vitrina") => return true,
      TokenTree::Group(g) if tokens_mention_vitrina_or_lifetime(g.stream()) => return true,
      _ => {}
    }
  }
  false
}

fn tokens_mention_item_or_reserved(tokens: TokenStream, generics: &Generics) -> bool {
  for tt in tokens {
    match tt {
      TokenTree::Ident(id) => {
        let raw = unraw(&id);
        if id == "Self"
          || raw.starts_with("__Vitrina")
          || raw.starts_with("__vitrina")
          || raw.starts_with("__VITRINA")
          || generics.type_params().any(|tp| unraw(&tp.ident) == raw)
          || generics.const_params().any(|cp| unraw(&cp.ident) == raw)
        {
          return true;
        }
      }
      TokenTree::Group(g) if tokens_mention_item_or_reserved(g.stream(), generics) => return true,
      _ => {}
    }
  }
  false
}

fn is_bare_type_arg(arg: &GenericArgument, expected: &Ident) -> bool {
  matches!(
    arg,
    GenericArgument::Type(Type::Path(tp))
      if tp.qself.is_none()
        && tp.path.leading_colon.is_none()
        && tp.path.segments.len() == 1
        && tp.path.segments[0].arguments.is_empty()
        && unraw(&tp.path.segments[0].ident) == unraw(expected)
  )
}

fn is_bare_const_arg(arg: &GenericArgument, expected: &Ident) -> bool {
  if is_bare_type_arg(arg, expected) {
    return true;
  }
  let GenericArgument::Const(expr) = arg else {
    return false;
  };
  let is_matching_expr_path = |ep: &ExprPath| {
    ep.attrs.is_empty()
      && ep.qself.is_none()
      && ep.path.leading_colon.is_none()
      && ep.path.segments.len() == 1
      && ep.path.segments[0].arguments.is_empty()
      && unraw(&ep.path.segments[0].ident) == unraw(expected)
  };
  match expr {
    syn::Expr::Path(ep) => is_matching_expr_path(ep),
    syn::Expr::Block(eb)
      if eb.attrs.is_empty() && eb.label.is_none() && eb.block.stmts.len() == 1 =>
    {
      matches!(
        &eb.block.stmts[0],
        syn::Stmt::Expr(syn::Expr::Path(ep), None) if is_matching_expr_path(ep)
      )
    }
    _ => false,
  }
}

fn sanitize_struct_for_localized_impls(
  model: &StructModel,
  alias_name: &str,
) -> (StructModel, Vec<LocalizedPathAlias>) {
  let mut out = model.clone();
  let mut sanitizer = ItemSelfSanitizer::new(model.ident(), alias_name, model.generics());
  sanitizer.generics_bounds(out.generics_mut());
  sanitizer.families(out.defaults_mut());
  for field in out.fields_mut() {
    sanitizer.ty(field.ty_mut());
    match field.shape_mut() {
      FieldShape::Option(opt) => {
        if let Some(inner) = opt.inner_mut() {
          sanitizer.ty(inner);
        }
      }
      FieldShape::Vec(vec) => {
        if let Some(elem) = vec.element_mut() {
          sanitizer.ty(elem);
        }
      }
      FieldShape::Plain => {}
    }
    sanitizer.families(field.families_mut());
    for role in field.ctor_roles_mut() {
      sanitizer.conversion(role.conversion_mut());
    }
    if let Some(default) = field.default_mut() {
      if let Some(func) = default.func_mut() {
        sanitizer.common(func.common_mut());
      }
      if let Some(constant) = default.constant_mut() {
        sanitizer.common(constant.common_mut());
      }
    }
  }
  for ctor in out.ctors_mut() {
    sanitizer.common(ctor.common_mut());
    if let Some(err) = ctor.error_mut() {
      sanitizer.ty(err);
    }
    for arg in ctor.args_mut() {
      sanitizer.ty(arg.ty_mut());
    }
  }
  if let Some(default) = out.default_mut() {
    for pred in default.bounds_mut() {
      sanitizer.where_predicate(pred);
    }
  }
  (out, sanitizer.path_aliases)
}

fn sanitize_enum_for_localized_impls(
  model: &EnumModel,
  alias_name: &str,
) -> (EnumModel, Vec<LocalizedPathAlias>) {
  let mut out = model.clone();
  let mut sanitizer = ItemSelfSanitizer::new(model.ident(), alias_name, model.generics());
  sanitizer.generics_bounds(out.generics_mut());
  sanitizer.variant_families(out.defaults_mut());
  for variant in out.variants_mut() {
    match variant.shape_mut() {
      VariantShape::Unit => {}
      VariantShape::Tuple(types) => {
        for ty in types {
          sanitizer.ty(ty);
        }
      }
      VariantShape::Named(fields) => {
        for (_, ty) in fields {
          sanitizer.ty(ty);
        }
      }
    }
    sanitizer.variant_families(variant.families_mut());
  }
  if let Some(as_str) = out.as_str_mut() {
    sanitizer.common(as_str.common_mut());
  }
  if let Some(parse) = out.parse_mut() {
    sanitizer.common(parse.common_mut());
  }
  (out, sanitizer.path_aliases)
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
}

impl ConditionalBounds {
  /// Maximum number of distinct gated predicates emitted as direct mutually-exclusive `#[cfg]`
  /// branches; larger counts use an O(k) `const _: () = { macro_rules! … }` chain, one level of
  /// macro recursion per predicate, which rustc's default limit of 128 bounds at about 120.
  const DIRECT_LIMIT: usize = 4;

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

fn rewrite_expect_in_meta(meta: &Meta) -> Option<Meta> {
  let Meta::List(list) = meta else {
    return None;
  };
  if is_builtin(&list.path, "expect") {
    let lints = &list.tokens;
    return Some(parse_quote!(allow(#lints)));
  }
  if !is_builtin(&list.path, "cfg_attr") {
    return None;
  }
  let mut segments = split_top_level_commas(&list.tokens);
  if segments.len() < 2 {
    return None;
  }
  let cond = segments.remove(0);
  if cond.is_empty() {
    return None;
  }
  let mut changed = false;
  let mut out_items = Vec::with_capacity(segments.len());
  for segment in segments {
    if segment.is_empty() {
      continue;
    }
    if let Ok(inner_meta) = syn::parse2::<Meta>(segment.clone()) {
      if let Some(rewritten) = rewrite_expect_in_meta(&inner_meta) {
        changed = true;
        out_items.push(quote!(#rewritten));
        continue;
      }
    }
    out_items.push(segment);
  }
  changed.then(|| parse_quote!(cfg_attr(#cond, #(#out_items),*)))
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
