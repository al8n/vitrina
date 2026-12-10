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

use proc_macro2::{Ident, Literal, Span, TokenStream, TokenTree};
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
    let item_deprecated = has_deprecated_attr(self.item_attrs());
    let item = ItemCx {
      crate_path: self.crate_path(),
      generics: self.generics(),
      vis: self.vis(),
    };
    let all_field_preds: Vec<Vec<TokenStream>> = fields
      .iter()
      .map(|field| existence_predicates(&[field.cfgs(), field.attrs()]))
      .collect();
    let mut shifts: Vec<Option<TupleShift>> = (0..fields.len())
      .map(|index| {
        (self.shape() == StructShape::Tuple)
          .then(|| TupleShift::from_preceding(&all_field_preds[..index]))
          .flatten()
      })
      .collect();
    let tuple_dispatch = TupleDispatch::attach(&mut shifts);
    let field_cxs: Vec<FieldCx<'_>> = fields
      .iter()
      .enumerate()
      .zip(shifts)
      .map(|((index, field), tuple_shift)| {
        let raw_preds = all_field_preds[index].clone();
        let cfgs = preds_to_cfgs(&raw_preds);
        FieldCx {
          item: &item,
          index,
          field,
          stem: stem(field, self.shape(), fields.len()),
          cfgs,
          raw_preds,
          tuple_shift,
        }
      })
      .collect();
    let methods = self.emit_methods(
      &field_cxs,
      &item_cfgs,
      item_deprecated,
      tuple_dispatch.as_ref(),
    )?;
    let default = default::emit(self, &field_cxs, &item_cfgs, item_deprecated)?;
    let views = views::emit(
      self.ident(),
      self.generics(),
      self.crate_path(),
      self.view_impl(),
      &item_cfgs,
      item_deprecated,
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
    item_deprecated: bool,
    tuple_dispatch: Option<&TupleDispatch>,
  ) -> Result<TokenStream, ModelError> {
    let mut registry = Registry::default();
    let mut methods = Vec::new();
    let mut extra_impls = Vec::new();
    for cx in fields {
      options::emit(cx, &mut registry, &mut methods)?;
    }
    ctors::emit(
      self,
      fields,
      item_cfgs,
      item_deprecated,
      &mut registry,
      &mut methods,
      &mut extra_impls,
    )?;
    for cx in fields {
      getters::emit(cx, &mut registry, &mut methods)?;
      setters::emit(cx, &mut registry, &mut methods)?;
    }
    let ident = self.ident();
    let lifetimes = lifetime_allows(self.generics());
    let dep_allow = deprecated_allow(item_deprecated);
    let (impl_generics, ty_generics, where_clause) = self.generics().split_for_impl();
    let inherent = (!methods.is_empty()).then(|| {
      let impl_block = quote! {
        #dep_allow
        #lifetimes
        impl #impl_generics #ident #ty_generics #where_clause {
          #(#methods)*
        }
      };
      match tuple_dispatch {
        Some(dispatch) => {
          let macros = dispatch.emit_macros();
          quote! {
            #(#item_cfgs)*
            const _: () = {
              #macros
              #impl_block
            };
          }
        }
        None => quote! {
          #(#item_cfgs)*
          #impl_block
        },
      }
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
    let item_deprecated = has_deprecated_attr(self.item_attrs());
    let helpers = enums::emit(self, &item_cfgs, item_deprecated)?;
    let views = views::emit(
      self.ident(),
      self.generics(),
      self.crate_path(),
      self.view_impl(),
      &item_cfgs,
      item_deprecated,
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
  /// Shared base-8 dispatch plan when the struct emits struct-wide tuple index macros.
  shared: Option<SharedTupleShift>,
}

/// Per-field argument vector for a struct-wide shared base-8 tuple index dispatch macro.
struct SharedTupleShift {
  width: usize,
  counts: Vec<usize>,
}

/// Struct-wide shared base-8 `macro_rules!` table for `cfg`-shifted tuple fields when direct
/// `match ()` tables would grow too large by predicate count or field count.
struct TupleDispatch {
  max_index: usize,
  width: usize,
  preds: Vec<TokenStream>,
  used_digits: [bool; 8],
  has_multi_digit: bool,
}

impl TupleDispatch {
  /// Maximum total direct-match arms allowed across all shifted fields before switching the
  /// struct to shared base-8 dispatch.
  const DIRECT_ARM_BUDGET: usize = 128;

  /// Number of `cfg` predicates evaluated per gate macro step (`2^4 = 16` mutually-exclusive
  /// `#[cfg]` definitions per chunk, keeping macro recursion depth shallow for dozens of gates).
  const GATE_CHUNK: usize = 4;

  /// Decides whether `shifts` should use shared base-8 dispatch; when so, attaches per-field
  /// gate-count vectors to every shifted field that switches to shared dispatch.
  fn attach(shifts: &mut [Option<TupleShift>]) -> Option<Self> {
    let needs_for_k = shifts
      .iter()
      .flatten()
      .any(|shift| shift.gated.len() > TupleShift::DIRECT_MATCH_LIMIT);
    let total_direct_arms: usize = shifts
      .iter()
      .flatten()
      .map(|shift| {
        if shift.gated.len() > TupleShift::DIRECT_MATCH_LIMIT {
          usize::MAX / 4
        } else {
          let max_extra: usize = shift.gated.iter().map(|(_, c)| *c).sum();
          (1usize << shift.gated.len()).min(max_extra + 1)
        }
      })
      .fold(0usize, usize::saturating_add);
    let use_shared_for_all = total_direct_arms > Self::DIRECT_ARM_BUDGET;
    if !needs_for_k && !use_shared_for_all {
      return None;
    }

    let mut pred_keys: Vec<String> = Vec::new();
    let mut preds: Vec<TokenStream> = Vec::new();
    let mut max_index = 0usize;
    for shift in shifts.iter().flatten() {
      if !use_shared_for_all && shift.gated.len() <= TupleShift::DIRECT_MATCH_LIMIT {
        continue;
      }
      let extra: usize = shift.gated.iter().map(|(_, c)| *c).sum();
      max_index = max_index.max(shift.base + extra);
      for (pred, _) in &shift.gated {
        let key = pred.to_string();
        if !pred_keys.contains(&key) {
          pred_keys.push(key);
          preds.push(pred.clone());
        }
      }
    }
    let width = base8_width(max_index);
    let gate_count = preds.len();
    let mut used_digits = [false; 8];
    let mut has_multi_digit = false;
    for shift in shifts.iter_mut().flatten() {
      if !use_shared_for_all && shift.gated.len() <= TupleShift::DIRECT_MATCH_LIMIT {
        continue;
      }
      let mut counts = vec![0usize; gate_count];
      for (pred, count) in &shift.gated {
        let key = pred.to_string();
        if let Some(pos) = pred_keys.iter().position(|k| *k == key) {
          counts[pos] += *count;
        }
      }
      for &count in &counts {
        if count >= 8 {
          has_multi_digit = true;
          used_digits[7] = true;
          let rem = count % 7;
          if rem > 0 {
            used_digits[rem] = true;
          }
        } else if count > 0 {
          used_digits[count] = true;
        }
      }
      shift.shared = Some(SharedTupleShift { width, counts });
    }
    Some(Self {
      max_index,
      width,
      preds,
      used_digits,
      has_multi_digit,
    })
  }

  /// Emits the struct-wide base-8 tuple index lookup and chunked `#[cfg]` gate macros once.
  fn emit_macros(&self) -> TokenStream {
    let at_arms = (0..=self.max_index).map(|idx| {
      let digits = base8_digits(idx, self.width);
      let pos = Index::from(idx);
      quote! {
        (@at $kind:ident $this:expr; #(#digits)*) => {
          __vitrina_tuple!(@proj $kind $this; #pos)
        };
      }
    });

    let mut eval_arms = Vec::new();
    let push_delta = |arms: &mut Vec<TokenStream>, pat: TokenStream, delta: usize| {
      for d0 in 0usize..8 {
        let total = d0 + delta;
        let d0_lit = Literal::usize_unsuffixed(d0);
        if total < 8 {
          let sum_lit = Literal::usize_unsuffixed(total);
          arms.push(quote! {
            (@eval $kind:ident $this:expr; (#d0_lit $($tail:tt)*); #pat $($rest:tt)*) => {
              __vitrina_tuple!(@eval $kind $this; (#sum_lit $($tail)*); $($rest)*)
            };
          });
        } else if self.width > 1 {
          let rem_lit = Literal::usize_unsuffixed(total - 8);
          arms.push(quote! {
            (@eval $kind:ident $this:expr; (#d0_lit $($tail:tt)*); #pat $($rest:tt)*) => {
              __vitrina_tuple!(@carry $kind $this; (#rem_lit) ($($tail)*); $($rest)*)
            };
          });
        }
      }
    };
    if self.used_digits[1] {
      push_delta(&mut eval_arms, quote!(1 1 1 1 1 1 1), 7);
      push_delta(&mut eval_arms, quote!(1 1 1 1), 4);
      push_delta(&mut eval_arms, quote!(1 1), 2);
      push_delta(&mut eval_arms, quote!(1), 1);
    }
    if self.used_digits[2] {
      push_delta(&mut eval_arms, quote!(2 2 2), 6);
      push_delta(&mut eval_arms, quote!(2 2), 4);
      push_delta(&mut eval_arms, quote!(2), 2);
    }
    if self.used_digits[3] {
      push_delta(&mut eval_arms, quote!(3 3), 6);
      push_delta(&mut eval_arms, quote!(3), 3);
    }
    for (digit, &used) in self.used_digits.iter().enumerate().skip(4) {
      if used {
        let lit = Literal::usize_unsuffixed(digit);
        push_delta(&mut eval_arms, quote!(#lit), digit);
      }
    }

    let mut carry_arms = Vec::new();
    if self.width > 1 && self.used_digits[1..].iter().any(|&used| used) {
      for d in 0usize..7 {
        let d_lit = Literal::usize_unsuffixed(d);
        let next_lit = Literal::usize_unsuffixed(d + 1);
        carry_arms.push(quote! {
          (@carry $kind:ident $this:expr; ($($lo:tt)*) (#d_lit $($hi:tt)*); $($rest:tt)*) => {
            __vitrina_tuple!(@eval $kind $this; ($($lo)* #next_lit $($hi)*); $($rest)*)
          };
        });
      }
      carry_arms.push(quote! {
        (@carry $kind:ident $this:expr; ($($lo:tt)*) (7 $($hi:tt)*); $($rest:tt)*) => {
          __vitrina_tuple!(@carry $kind $this; ($($lo)* 0) ($($hi)*); $($rest)*)
        };
      });
    }

    if self.has_multi_digit {
      eval_arms.push(quote! {
        (@eval $kind:ident $this:expr; ($($acc:tt)*); ($($a:tt)+) ($($b:tt)+) ($($c:tt)+) ($($d:tt)+) $($rest:tt)*) => {
          __vitrina_tuple!(@eval $kind $this; ($($acc)*); $($a)+ $($b)+ $($c)+ $($d)+ $($rest)*)
        };
        (@eval $kind:ident $this:expr; ($($acc:tt)*); ($($inner:tt)+) $($rest:tt)*) => {
          __vitrina_tuple!(@eval $kind $this; ($($acc)*); $($inner)+ $($rest)*)
        };
      });
    }

    let tuple_def = quote! {
      #[allow(unused_macros)]
      macro_rules! __vitrina_tuple {
        (@proj ref $this:expr; $idx:tt) => { &$this.$idx };
        (@proj mut $this:expr; $idx:tt) => { &mut $this.$idx };
        (@proj move $this:expr; $idx:tt) => { $this.$idx };
        #(#at_arms)*
        (@eval $kind:ident $this:expr; ($($acc:tt)*);) => {
          __vitrina_tuple!(@at $kind $this; $($acc)*)
        };
        (@eval $kind:ident $this:expr; ($($acc:tt)*); () () () () () () () () $($rest:tt)*) => {
          __vitrina_tuple!(@eval $kind $this; ($($acc)*); $($rest)*)
        };
        (@eval $kind:ident $this:expr; ($($acc:tt)*); () () () () $($rest:tt)*) => {
          __vitrina_tuple!(@eval $kind $this; ($($acc)*); $($rest)*)
        };
        (@eval $kind:ident $this:expr; ($($acc:tt)*); () () $($rest:tt)*) => {
          __vitrina_tuple!(@eval $kind $this; ($($acc)*); $($rest)*)
        };
        (@eval $kind:ident $this:expr; ($($acc:tt)*); () $($rest:tt)*) => {
          __vitrina_tuple!(@eval $kind $this; ($($acc)*); $($rest)*)
        };
        #(#eval_arms)*
        #(#carry_arms)*
      }
    };

    let chunks: Vec<&[TokenStream]> = self.preds.chunks(Self::GATE_CHUNK).collect();
    let num_chunks = chunks.len();
    let mut gate_defs = Vec::with_capacity(num_chunks);
    for c in (0..num_chunks).rev() {
      let step = Ident::new(&format!("__vitrina_g{c}"), Span::call_site());
      let chunk = chunks[c];
      let m = chunk.len();
      let is_last = c + 1 == num_chunks;
      let slot_idents: Vec<Ident> = (0..m)
        .map(|i| Ident::new(&format!("s{i}"), Span::call_site()))
        .collect();
      let mut defs = Vec::with_capacity(1usize << m);
      for mask in 0usize..(1usize << m) {
        let mut terms = Vec::with_capacity(m);
        let mut active_slots = Vec::with_capacity(m);
        for (bit, pred) in chunk.iter().enumerate() {
          if (mask & (1usize << bit)) != 0 {
            terms.push(pred.clone());
            let slot = &slot_idents[bit];
            active_slots.push(quote!($#slot));
          } else {
            terms.push(quote!(not(#pred)));
          }
        }
        let cfg_pred = if terms.len() == 1 {
          terms.pop().expect("non-empty")
        } else {
          quote!(all(#(#terms),*))
        };
        let slot_pats = slot_idents.iter().map(|slot| quote!($#slot:tt));
        let rule = if is_last {
          quote! {
            ($kind:ident $this:expr; ($($acc:tt)*); [$($act:tt)*] #(#slot_pats)*) => {
              __vitrina_tuple!(@eval $kind $this; ($($acc)*); $($act)* #(#active_slots)*)
            };
          }
        } else {
          let next = Ident::new(&format!("__vitrina_g{}", c + 1), Span::call_site());
          quote! {
            ($kind:ident $this:expr; ($($acc:tt)*); [$($act:tt)*] #(#slot_pats)* $($rest:tt)*) => {
              #next!($kind $this; ($($acc)*); [$($act)* #(#active_slots)*] $($rest)*)
            };
          }
        };
        defs.push(quote! {
          #[cfg(#cfg_pred)]
          #[allow(unused_macros)]
          macro_rules! #step {
            #rule
          }
        });
      }
      gate_defs.push(quote!(#(#defs)*));
    }

    quote! {
      #tuple_def
      #(#gate_defs)*
    }
  }
}

/// Number of base-8 digits needed to represent indices `0..=max_index`.
fn base8_width(max_index: usize) -> usize {
  let mut width = 1usize;
  let mut cap = 8usize;
  while cap <= max_index {
    width += 1;
    cap = cap.saturating_mul(8);
  }
  width
}

/// Encodes `value` in LSB-first base-8 digits padded to `width`.
fn base8_digits(mut value: usize, width: usize) -> Vec<Literal> {
  let mut digits = Vec::with_capacity(width);
  for _ in 0..width {
    digits.push(Literal::usize_unsuffixed(value % 8));
    value /= 8;
  }
  digits
}

#[derive(Clone, Copy)]
enum TupleAccess {
  Ref,
  Mut,
  Move,
}

impl TupleShift {
  /// Maximum number of distinct preceding `cfg` predicates emitted as a direct `match ()` table;
  /// larger counts (or structs exceeding the direct-arm budget) use shared base-8 dispatch.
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
      shared: None,
    })
  }

  fn uses_direct_match(&self) -> bool {
    self.shared.is_none()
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

  /// Invokes the struct-wide shared base-8 dispatch macro for this field's active tuple index.
  fn macro_expr(&self, kind: TupleAccess) -> TokenStream {
    let shared = self
      .shared
      .as_ref()
      .expect("`macro_expr` is called only when shared tuple dispatch is attached");
    let kind_tok = match kind {
      TupleAccess::Ref => quote!(ref),
      TupleAccess::Mut => quote!(mut),
      TupleAccess::Move => quote!(move),
    };
    let base_digits = base8_digits(self.base, shared.width);
    let gate_args = shared.counts.iter().map(|&count| {
      if count == 0 {
        quote!(())
      } else if count < 8 {
        let lit = Literal::usize_unsuffixed(count);
        quote!(#lit)
      } else {
        let mut parts = Vec::with_capacity(count / 7 + 1);
        let mut rem = count;
        while rem >= 7 {
          parts.push(Literal::usize_unsuffixed(7));
          rem -= 7;
        }
        if rem > 0 {
          parts.push(Literal::usize_unsuffixed(rem));
        }
        quote!((#(#parts)*))
      }
    });
    quote!(__vitrina_g0!(#kind_tok self; (#(#base_digits)*); [] #(#gate_args)*))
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
  /// Raw existence predicates matching [`cfgs`](Self::cfgs), without the outer `#[cfg(...)]`.
  pub raw_preds: Vec<TokenStream>,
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

  /// Returns the raw `cfg` predicates governing whether this field exists.
  pub(crate) fn raw_preds(&self) -> &[TokenStream] {
    &self.raw_preds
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
      Some(shift) => shift.macro_expr(TupleAccess::Move),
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
  /// any pattern binding that an in-scope constant could capture or shadow.
  pub(crate) fn match_option_body(
    &self,
    write: bool,
    func: &ExprPath,
    assertion: TokenStream,
  ) -> TokenStream {
    let project = |read_place: TokenStream, target_place: TokenStream| {
      let unwrap_inner = if write {
        quote!(::core::option::Option::unwrap(::core::option::Option::as_mut(#target_place)))
      } else {
        quote!(::core::option::Option::unwrap(::core::option::Option::as_ref(#target_place)))
      };
      quote! {
        if ::core::option::Option::is_some(#read_place) {
          ::core::option::Option::Some(#func(#unwrap_inner))
        } else {
          ::core::option::Option::None
        }
      }
    };
    let body = match &self.tuple_shift {
      None => {
        let access = self.access();
        let read = quote!(&#access);
        let target = if write {
          quote!(&mut #access)
        } else {
          quote!(&#access)
        };
        project(read, target)
      }
      Some(shift) if shift.uses_direct_match() => shift.direct_match(|access| {
        let read = quote!(&#access);
        let target = if write {
          quote!(&mut #access)
        } else {
          quote!(&#access)
        };
        project(read, target)
      }),
      Some(shift) => {
        let read = shift.macro_expr(TupleAccess::Ref);
        let target = shift.macro_expr(if write {
          TupleAccess::Mut
        } else {
          TupleAccess::Ref
        });
        project(read, target)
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
        let place = shift.macro_expr(TupleAccess::Move);
        quote!(#place = #rhs;)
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
        let place = shift.macro_expr(TupleAccess::Move);
        quote! {
          let _: ::core::primitive::bool = #place;
          #place = !#place;
        }
      }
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

/// Extracts `#[deprecated...]` attributes from `attrs`, preserving any enclosing `#[cfg_attr(...)]`
/// conditions (recursively) while filtering out unrelated attributes in the same `cfg_attr`.
pub(crate) fn deprecation_attrs(attrs: &[Attribute]) -> Vec<TokenStream> {
  let mut out = Vec::new();
  for attr in attrs {
    collect_deprecation_meta(&attr.meta, &mut out);
  }
  out
}

fn collect_deprecation_meta(meta: &Meta, out: &mut Vec<TokenStream>) {
  if meta.path().is_ident("deprecated") {
    out.push(quote!(#[#meta]));
    return;
  }
  let Meta::List(list) = meta else {
    return;
  };
  if !list.path.is_ident("cfg_attr") {
    return;
  }
  let mut segments = split_top_level_commas(&list.tokens);
  if segments.len() < 2 {
    return;
  }
  let cond = segments.remove(0);
  if cond.is_empty() {
    return;
  }
  for segment in segments {
    if segment.is_empty() {
      continue;
    }
    let Ok(inner) = syn::parse2::<Meta>(segment) else {
      continue;
    };
    collect_deprecation_under_cfg(&cond, &inner, out);
  }
}

fn collect_deprecation_under_cfg(cond: &TokenStream, meta: &Meta, out: &mut Vec<TokenStream>) {
  if meta.path().is_ident("deprecated") {
    out.push(quote!(#[cfg_attr(#cond, #meta)]));
    return;
  }
  let Meta::List(list) = meta else {
    return;
  };
  if !list.path.is_ident("cfg_attr") {
    return;
  }
  let mut segments = split_top_level_commas(&list.tokens);
  if segments.len() < 2 {
    return;
  }
  let inner_cond = segments.remove(0);
  if inner_cond.is_empty() {
    return;
  }
  let combined = quote!(all(#cond, #inner_cond));
  for segment in segments {
    if segment.is_empty() {
      continue;
    }
    let Ok(inner) = syn::parse2::<Meta>(segment) else {
      continue;
    };
    collect_deprecation_under_cfg(&combined, &inner, out);
  }
}

/// Returns whether `attrs` contains a `#[deprecated]` attribute, directly or nested inside
/// `#[cfg_attr(...)]` (recursively).
pub(crate) fn has_deprecated_attr(attrs: &[Attribute]) -> bool {
  !deprecation_attrs(attrs).is_empty()
}

/// Returns `#[allow(deprecated)]` when `deprecated` holds.
pub(crate) fn deprecated_allow(deprecated: bool) -> Option<TokenStream> {
  deprecated.then(|| quote!(#[allow(deprecated)]))
}

/// Formats `ty` for placement directly behind `&` or `&mut`, parenthesising multi-bound trait
/// objects (`dyn Trait + Send`) and `impl Trait + …` so Rust parses the reference target
/// unambiguously.
pub(crate) fn borrow_target(ty: &Type) -> TokenStream {
  if needs_borrow_parens(ty) {
    quote!((#ty))
  } else {
    quote!(#ty)
  }
}

fn needs_borrow_parens(ty: &Type) -> bool {
  match ty {
    Type::Group(group) => needs_borrow_parens(&group.elem),
    Type::TraitObject(obj) => obj.bounds.len() > 1 || obj.bounds.trailing_punct(),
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
  /// branches; larger counts use an O(k) `const _: () = { macro_rules! … }` chain.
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
  /// so macro hygiene cannot separate `where` predicates from generic parameters.
  pub(crate) fn macro_chain_impl(
    &self,
    item_cfgs: &[TokenStream],
    base_preds: &[TokenStream],
    impl_head: TokenStream,
    impl_body: TokenStream,
  ) -> TokenStream {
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
      item_cfgs,
      base_preds,
      emit_def,
      quote!([#impl_head] [#impl_body]),
    )
  }

  /// Emits an O(k) `const _: () = { macro_rules! … }` chain for an inherent method inside an
  /// `impl` block, keeping every user token at the single call site for full hygiene.
  pub(crate) fn macro_chain_method(
    &self,
    item_cfgs: &[TokenStream],
    base_preds: &[TokenStream],
    impl_head: TokenStream,
    fn_head: TokenStream,
    fn_body: TokenStream,
  ) -> TokenStream {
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
      item_cfgs,
      base_preds,
      emit_def,
      quote!([#impl_head] [#fn_head] [#fn_body]),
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
}

/// Pushes `tokens` into `list` if no existing item formats identically.
pub(crate) fn push_unique_tokens(list: &mut Vec<TokenStream>, tokens: TokenStream) {
  let key = tokens.to_string();
  if !list.iter().any(|existing| existing.to_string() == key) {
    list.push(tokens);
  }
}
