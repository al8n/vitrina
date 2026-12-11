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
    let mut registry = Registry::default();
    let methods = self.emit_methods(
      &field_cxs,
      &item_cfgs,
      item_deprecated,
      tuple_dispatch.as_ref(),
      &mut registry,
    )?;
    let default = default::emit(self, &field_cxs, &item_cfgs, item_deprecated, &mut registry)?;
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
    registry: &mut Registry,
  ) -> Result<TokenStream, ModelError> {
    let mut methods = Vec::new();
    let mut extra_impls = Vec::new();
    for cx in fields {
      options::emit(cx, registry, &mut methods)?;
    }
    ctors::emit(
      self,
      fields,
      item_cfgs,
      item_deprecated,
      registry,
      &mut methods,
      &mut extra_impls,
    )?;
    for cx in fields {
      getters::emit(cx, registry, &mut methods)?;
      setters::emit(cx, registry, &mut methods)?;
    }
    let dep_allow = deprecated_allow(item_deprecated);
    let inherent = (!methods.is_empty()).then(|| {
      emit_impl_item(ImplItem {
        outer_cfgs: item_cfgs,
        prefix_items: tuple_dispatch
          .map(TupleDispatch::emit_macros)
          .unwrap_or_default(),
        item_attrs: quote!(#dep_allow),
        generics: self.generics(),
        extra_impl_lt: None,
        trait_prefix: TokenStream::new(),
        ident: self.ident(),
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
  /// Shared base-4 column dispatch plan when the struct emits struct-wide tuple index macros.
  shared: Option<SharedTupleShift>,
}

/// Per-field argument vector for a struct-wide shared base-4 column tuple index dispatch macro.
struct SharedTupleShift {
  width: usize,
  counts: Vec<usize>,
}

/// Struct-wide shared base-4 column-wise carry-save `macro_rules!` table for `cfg`-shifted tuple
/// fields when direct `match ()` tables would grow too large by predicate count or field count.
struct TupleDispatch {
  max_index: usize,
  width: usize,
  preds: Vec<TokenStream>,
}

impl TupleDispatch {
  /// Maximum total direct-match arms allowed across all shifted fields before switching the
  /// struct to shared base-4 column dispatch.
  const DIRECT_ARM_BUDGET: usize = 128;

  /// Number of `cfg` predicates evaluated per gate macro step (`2^3 = 8` mutually-exclusive
  /// `#[cfg]` definitions per chunk, keeping both token volume and macro recursion depth small).
  const GATE_CHUNK: usize = 3;

  /// Decides whether `shifts` should use shared base-4 column dispatch; when so, attaches
  /// per-field gate-count vectors to every shifted field that switches to shared dispatch.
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
    let width = base4_width(max_index);
    let gate_count = preds.len();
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
      shift.shared = Some(SharedTupleShift { width, counts });
    }
    Some(Self {
      max_index,
      width,
      preds,
    })
  }

  /// Emits the struct-wide base-4 column-wise tuple index lookup and chunked `#[cfg]` gate macros
  /// once.
  fn emit_macros(&self) -> TokenStream {
    let at_arms = (0..=self.max_index).map(|idx| {
      let digits: Vec<Literal> = base4_digits(idx, self.width)
        .into_iter()
        .map(Literal::usize_unsuffixed)
        .collect();
      let pos = Index::from(idx);
      quote! {
        (@at $k:ident $t:expr; #(#digits)*) => {
          __vitrina_tuple!(@p $k $t; #pos)
        };
      }
    });

    let mut col_arms = Vec::new();
    col_arms.push(quote! {
      (@c $k:ident $t:expr; ($($d:tt)*); $a:tt; ();) => {
        __vitrina_tuple!(@at $k $t; $($d)* $a)
      };
    });
    if self.width > 1 {
      col_arms.push(quote! {
        (@c $k:ident $t:expr; ($($d:tt)*); $a:tt; (); ($($n:tt)*) $($m:tt)*) => {
          __vitrina_tuple!(@c $k $t; ($($d)* $a); 0; ($($n)*); $($m)*)
        };
      });
      for digit in 1usize..4 {
        let lit = Literal::usize_unsuffixed(digit);
        col_arms.push(quote! {
          (@c $k:ident $t:expr; ($($d:tt)*); $a:tt; (#lit #lit #lit #lit $($r:tt)*); ($($n:tt)*) $($m:tt)*) => {
            __vitrina_tuple!(@c $k $t; ($($d)*); $a; ($($r)*); ($($n)* #lit) $($m)*)
          };
        });
      }
    }
    for acc in 0usize..4 {
      let acc_lit = Literal::usize_unsuffixed(acc);
      for x in 1usize..4 {
        let x_lit = Literal::usize_unsuffixed(x);
        for y in 1usize..4 {
          let y_lit = Literal::usize_unsuffixed(y);
          let total = acc + x + y;
          let rem_lit = Literal::usize_unsuffixed(total % 4);
          let carry = total / 4;
          if carry == 0 {
            col_arms.push(quote! {
              (@c $k:ident $t:expr; ($($d:tt)*); #acc_lit; (#x_lit #y_lit $($r:tt)*); $($m:tt)*) => {
                __vitrina_tuple!(@c $k $t; ($($d)*); #rem_lit; ($($r)*); $($m)*)
              };
            });
          } else if self.width > 1 {
            let carry_lit = Literal::usize_unsuffixed(carry);
            col_arms.push(quote! {
              (@c $k:ident $t:expr; ($($d:tt)*); #acc_lit; (#x_lit #y_lit $($r:tt)*); ($($n:tt)*) $($m:tt)*) => {
                __vitrina_tuple!(@c $k $t; ($($d)*); #rem_lit; ($($r)*); ($($n)* #carry_lit) $($m)*)
              };
            });
          }
        }
      }
    }
    for acc in 0usize..4 {
      let acc_lit = Literal::usize_unsuffixed(acc);
      for x in 1usize..4 {
        let x_lit = Literal::usize_unsuffixed(x);
        let total = acc + x;
        let rem_lit = Literal::usize_unsuffixed(total % 4);
        let carry = total / 4;
        if carry == 0 {
          col_arms.push(quote! {
            (@c $k:ident $t:expr; ($($d:tt)*); #acc_lit; (#x_lit $($r:tt)*); $($m:tt)*) => {
              __vitrina_tuple!(@c $k $t; ($($d)*); #rem_lit; ($($r)*); $($m)*)
            };
          });
        } else if self.width > 1 {
          col_arms.push(quote! {
            (@c $k:ident $t:expr; ($($d:tt)*); #acc_lit; (#x_lit $($r:tt)*); ($($n:tt)*) $($m:tt)*) => {
              __vitrina_tuple!(@c $k $t; ($($d)*); #rem_lit; ($($r)*); ($($n)* 1) $($m)*)
            };
          });
        }
      }
    }

    let tuple_def = quote! {
      #[allow(unused_macros)]
      macro_rules! __vitrina_tuple {
        (@p ref $t:expr; $i:tt) => { &$t.$i };
        (@p mut $t:expr; $i:tt) => { &mut $t.$i };
        (@p move $t:expr; $i:tt) => { $t.$i };
        #(#at_arms)*
        #(#col_arms)*
      }
    };

    let col_acc_pats: Vec<TokenStream> = (0..self.width)
      .map(|col| {
        let c_var = Ident::new(&format!("c{col}"), Span::call_site());
        quote!(($($#c_var:tt)*))
      })
      .collect();

    let chunks: Vec<&[TokenStream]> = self.preds.chunks(Self::GATE_CHUNK).collect();
    let num_chunks = chunks.len();
    let mut gate_defs = Vec::with_capacity(num_chunks);
    for c in (0..num_chunks).rev() {
      let step = Ident::new(&format!("__vitrina_g{c}"), Span::call_site());
      let chunk = chunks[c];
      let m = chunk.len();
      let is_last = c + 1 == num_chunks;
      let slot_pats: Vec<TokenStream> = (0..m)
        .map(|j| {
          let col_pats = (0..self.width).map(|col| {
            let v = Ident::new(&format!("s{j}_{col}"), Span::call_site());
            quote!(($($#v:tt)*))
          });
          quote!((#(#col_pats)*))
        })
        .collect();
      let mut defs = Vec::with_capacity(1usize << m);
      for mask in 0usize..(1usize << m) {
        let mut terms = Vec::with_capacity(m);
        let mut active_bits = Vec::with_capacity(m);
        for (bit, pred) in chunk.iter().enumerate() {
          if (mask & (1usize << bit)) != 0 {
            terms.push(pred.clone());
            active_bits.push(bit);
          } else {
            terms.push(quote!(not(#pred)));
          }
        }
        let cfg_pred = if terms.len() == 1 {
          terms.pop().expect("non-empty")
        } else {
          quote!(all(#(#terms),*))
        };
        let col_outs: Vec<TokenStream> = (0..self.width)
          .map(|col| {
            let c_var = Ident::new(&format!("c{col}"), Span::call_site());
            let active_vars = active_bits.iter().map(|&j| {
              let v = Ident::new(&format!("s{j}_{col}"), Span::call_site());
              quote!($($#v)*)
            });
            quote!(($($#c_var)* #(#active_vars)*))
          })
          .collect();
        let rule = if is_last {
          let first_col = &col_outs[0];
          let rest_cols = &col_outs[1..];
          quote! {
            ($k:ident $t:expr; #(#col_acc_pats)*; #(#slot_pats)*) => {
              __vitrina_tuple!(@c $k $t; (); 0; #first_col; #(#rest_cols)*)
            };
          }
        } else {
          let next = Ident::new(&format!("__vitrina_g{}", c + 1), Span::call_site());
          quote! {
            ($k:ident $t:expr; #(#col_acc_pats)*; #(#slot_pats)* $($r:tt)*) => {
              #next!($k $t; #(#col_outs)*; $($r)*)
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

/// Number of base-4 digits needed to represent indices `0..=max_index`.
fn base4_width(max_index: usize) -> usize {
  let mut width = 1usize;
  let mut cap = 4usize;
  while cap <= max_index {
    width += 1;
    match cap.checked_mul(4) {
      Some(next) => cap = next,
      None => break,
    }
  }
  width
}

/// Encodes `value` in LSB-first base-4 digits padded to `width`.
fn base4_digits(mut value: usize, width: usize) -> Vec<usize> {
  let mut digits = Vec::with_capacity(width);
  for _ in 0..width {
    digits.push(value % 4);
    value /= 4;
  }
  digits
}

/// Encodes `value` as `width` base-4 digit columns where zero digits are `()` and non-zero digits
/// are `(d)`.
fn base4_col_tokens(value: usize, width: usize) -> Vec<TokenStream> {
  base4_digits(value, width)
    .into_iter()
    .map(|d| {
      if d == 0 {
        quote!(())
      } else {
        let lit = Literal::usize_unsuffixed(d);
        quote!((#lit))
      }
    })
    .collect()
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

  /// Invokes the struct-wide shared base-4 column dispatch macro for this field's active tuple
  /// index.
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
    let base_cols = base4_col_tokens(self.base, shared.width);
    let gate_args = shared.counts.iter().map(|&count| {
      let cols = base4_col_tokens(count, shared.width);
      quote!((#(#cols)*))
    });
    quote!(__vitrina_g0!(#kind_tok self; #(#base_cols)*; #(#gate_args)*))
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

  /// Emits a statement that reads the field by value as `bool` (preventing deref coercion and
  /// unaligned references on packed structs) and writes its boolean negation back in place (F8).
  pub(crate) fn toggle_stmt(&self) -> TokenStream {
    match &self.tuple_shift {
      None => {
        let access = self.access();
        quote! {
          let __vitrina_prev: ::core::primitive::bool = #access;
          #access = !__vitrina_prev;
        }
      }
      Some(shift) if shift.uses_direct_match() => shift.direct_match(|access| {
        quote! {
          {
            let __vitrina_prev: ::core::primitive::bool = #access;
            #access = !__vitrina_prev;
          }
        }
      }),
      Some(shift) => {
        let place = shift.macro_expr(TupleAccess::Move);
        quote! {
          let __vitrina_prev: ::core::primitive::bool = #place;
          #place = !__vitrina_prev;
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

/// Extracts the raw `cfg` predicates governing whether an item, field or variant exists.
pub(crate) fn existence_predicates(slices: &[&[Attribute]]) -> Vec<TokenStream> {
  let mut out = Vec::new();
  for attrs in slices {
    for attr in *attrs {
      if let Meta::List(list) = &attr.meta {
        if list.path.is_ident("cfg") {
          if let Some(pred) = normalize_cfg_predicate(&list.tokens) {
            out.push(pred);
          }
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
      if let Some(inner) = normalize_cfg_predicate(&list.tokens) {
        preds.push(quote!(any(not(#cond), #inner)));
      }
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

/// Returns a fresh method type-parameter identifier starting from `base` (appending `_` until
/// unused) that does not appear in `generics` or any of the given token streams (field type,
/// target or error types, user bounds, crate path).
pub(crate) fn fresh_type_param(base: &str, generics: &Generics, tokens: &[TokenStream]) -> Ident {
  let generics_tokens = quote!(#generics);
  let where_tokens = generics.where_clause.as_ref().map(|w| quote!(#w));
  let mut name = base.to_owned();
  while tokens_contain_ident(&generics_tokens, &name)
    || where_tokens
      .as_ref()
      .is_some_and(|w| tokens_contain_ident(w, &name))
    || tokens.iter().any(|ts| tokens_contain_ident(ts, &name))
  {
    name.push('_');
  }
  Ident::new(&name, Span::call_site())
}

fn tokens_contain_ident(tokens: &TokenStream, target: &str) -> bool {
  for tt in tokens.clone() {
    match tt {
      TokenTree::Ident(ident) if unraw(&ident) == target => return true,
      TokenTree::Group(group) if tokens_contain_ident(&group.stream(), target) => return true,
      _ => {}
    }
  }
  false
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
  /// so macro hygiene cannot separate `where` predicates from generic parameters, and matching
  /// active `cfg`-gated generic parameters between `impl<...>` and `Target<...>`.
  pub(crate) fn macro_chain_impl(&self, spec: ChainImpl<'_>) -> TokenStream {
    let ChainImpl {
      item_cfgs,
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
          let allow = lifetime_allows(&active_gen);
          let (impl_generics, _, _) = active_gen.split_for_impl();
          let ty_generics = ty_generics_tokens(&active_gen);
          let impl_head = quote! {
            #item_attrs
            #allow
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
            base_preds,
            emit_def,
            quote!([#impl_head] [#impl_body]),
          )
        })
        .collect();
      return quote!(#(#out)*);
    }

    let allow = lifetime_allows(generics);
    let pre = quote!(#item_attrs #allow);
    let mid = quote!(#trait_prefix #ident);
    let emit_def = quote! {
      macro_rules! __vitrina_emit {
        ([] [] [] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_mid)* $($__vitrina_body)*
        };
        ([] [] [$($__vitrina_p:tt)+] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_mid)* where $($__vitrina_p)+ $($__vitrina_body)*
        };
        ([$($__vitrina_gp:tt)+] [$($__vitrina_ta:tt)+] [] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl<$($__vitrina_gp)+> $($__vitrina_mid)* <$($__vitrina_ta)+> $($__vitrina_body)*
        };
        ([$($__vitrina_gp:tt)+] [$($__vitrina_ta:tt)+] [$($__vitrina_p:tt)+] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl<$($__vitrina_gp)+> $($__vitrina_mid)* <$($__vitrina_ta)+> where $($__vitrina_p)+ $($__vitrina_body)*
        };
      }
    };
    self.emit_macro_chain_with_generics(
      item_cfgs,
      generics,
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
      generics,
      ident,
      impl_attrs,
      base_preds,
      fn_head,
      fn_body,
    } = spec;
    if let Some(branches) = active_generics_branches(generics) {
      let out: Vec<TokenStream> = branches
        .into_iter()
        .map(|(branch_cfg, active_gen)| {
          let mut outer = item_cfgs.to_vec();
          if let Some(cfg) = branch_cfg {
            outer.push(cfg);
          }
          let allow = lifetime_allows(&active_gen);
          let (impl_generics, _, where_clause) = active_gen.split_for_impl();
          let ty_generics = ty_generics_tokens(&active_gen);
          let impl_head = quote! {
            #impl_attrs
            #allow
            impl #impl_generics #ident #ty_generics #where_clause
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

    let allow = lifetime_allows(generics);
    let pre = quote!(#impl_attrs #allow);
    let wc = &generics.where_clause;
    let emit_def = quote! {
      macro_rules! __vitrina_emit {
        ([] [] [] [$($__vitrina_pre:tt)*] [$($__vitrina_id:tt)*] [$($__vitrina_wc:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_id)* $($__vitrina_wc)* {
            $($__vitrina_fn)* $($__vitrina_body)*
          }
        };
        ([] [] [$($__vitrina_p:tt)+] [$($__vitrina_pre:tt)*] [$($__vitrina_id:tt)*] [$($__vitrina_wc:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_id)* $($__vitrina_wc)* {
            $($__vitrina_fn)* where $($__vitrina_p)+ $($__vitrina_body)*
          }
        };
        ([$($__vitrina_gp:tt)+] [$($__vitrina_ta:tt)+] [] [$($__vitrina_pre:tt)*] [$($__vitrina_id:tt)*] [$($__vitrina_wc:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl<$($__vitrina_gp)+> $($__vitrina_id)* <$($__vitrina_ta)+> $($__vitrina_wc)* {
            $($__vitrina_fn)* $($__vitrina_body)*
          }
        };
        ([$($__vitrina_gp:tt)+] [$($__vitrina_ta:tt)+] [$($__vitrina_p:tt)+] [$($__vitrina_pre:tt)*] [$($__vitrina_id:tt)*] [$($__vitrina_wc:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
          $($__vitrina_pre)* impl<$($__vitrina_gp)+> $($__vitrina_id)* <$($__vitrina_ta)+> $($__vitrina_wc)* {
            $($__vitrina_fn)* where $($__vitrina_p)+ $($__vitrina_body)*
          }
        };
      }
    };
    self.emit_macro_chain_with_generics(
      item_cfgs,
      generics,
      base_preds,
      emit_def,
      quote!([#pre] [#ident] [#wc] [#fn_head] [#fn_body]),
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

  fn emit_macro_chain_with_generics(
    &self,
    item_cfgs: &[TokenStream],
    generics: &Generics,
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
            ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] [$($__vitrina_igp:tt)*] [$($__vitrina_ita:tt)*] $($__vitrina_rest:tt)*) => {
              __vitrina_gp0!([$($__vitrina_igp)*] [$($__vitrina_ita)*] [$($__vitrina_acc)* $($__vitrina_cur)*] $($__vitrina_rest)*);
            };
          }
          #[cfg(not(#pred))]
          macro_rules! #step_ident {
            ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] [$($__vitrina_igp:tt)*] [$($__vitrina_ita:tt)*] $($__vitrina_rest:tt)*) => {
              __vitrina_gp0!([$($__vitrina_igp)*] [$($__vitrina_ita)*] [$($__vitrina_acc)*] $($__vitrina_rest)*);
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

    let (init_gp, init_ta, gp_steps) = partition_generic_steps(generics, None);
    let m = gp_steps.len();
    let mut gp_defs = Vec::with_capacity(m);
    let mut gp_groups = Vec::with_capacity(m);
    for (_, cur_gp, cur_ta, aft_gp, aft_ta) in &gp_steps {
      gp_groups.push(quote!([#cur_gp] [#cur_ta] [#aft_gp] [#aft_ta]));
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
          ([$($__vitrina_gp:tt)*] [$($__vitrina_ta:tt)*] [$($__vitrina_p:tt)*] [$($__vitrina_cgp:tt)*] [$($__vitrina_cta:tt)*] [$($__vitrina_agp:tt)*] [$($__vitrina_ata:tt)*] $($__vitrina_rest:tt)*) => {
            #next_ident!([$($__vitrina_gp)* $($__vitrina_cgp)* $($__vitrina_agp)*] [$($__vitrina_ta)* $($__vitrina_cta)* $($__vitrina_ata)*] [$($__vitrina_p)*] $($__vitrina_rest)*);
          };
        }
        #[cfg(not(#pred))]
        macro_rules! #step_ident {
          ([$($__vitrina_gp:tt)*] [$($__vitrina_ta:tt)*] [$($__vitrina_p:tt)*] [$($__vitrina_cgp:tt)*] [$($__vitrina_cta:tt)*] [$($__vitrina_agp:tt)*] [$($__vitrina_ata:tt)*] $($__vitrina_rest:tt)*) => {
            #next_ident!([$($__vitrina_gp)* $($__vitrina_agp)*] [$($__vitrina_ta)* $($__vitrina_ata)*] [$($__vitrina_p)*] $($__vitrina_rest)*);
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
        __vitrina_b0!([#(#init_preds,)*] #(#gated_groups)* [#init_gp] [#init_ta] #(#gp_groups)* #tail_args);
      };
    }
  }
}

/// Parameters for [`ConditionalBounds::macro_chain_impl`].
pub(crate) struct ChainImpl<'a> {
  pub item_cfgs: &'a [TokenStream],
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
  pub prefix_items: TokenStream,
  pub item_attrs: TokenStream,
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
    prefix_items,
    item_attrs,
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
        let allow = lifetime_allows(&active_gen);
        let (_, _, where_clause) = active_gen.split_for_impl();
        let ty_generics = ty_generics_tokens(&active_gen);
        let impl_block = if let Some(lt) = &extra_impl_lt {
          let mut with_lt = active_gen.clone();
          with_lt.params.insert(
            0,
            syn::GenericParam::Lifetime(syn::LifetimeParam::new(lt.clone())),
          );
          let (impl_generics, _, _) = with_lt.split_for_impl();
          quote! {
            #item_attrs
            #allow
            impl #impl_generics #trait_prefix #ident #ty_generics #where_clause #body
          }
        } else {
          let (impl_generics, _, _) = active_gen.split_for_impl();
          quote! {
            #item_attrs
            #allow
            impl #impl_generics #trait_prefix #ident #ty_generics #where_clause #body
          }
        };
        if prefix_items.is_empty() {
          quote! {
            #(#outer_cfgs)*
            #branch_cfg
            #impl_block
          }
        } else {
          quote! {
            #branch_cfg
            #impl_block
          }
        }
      })
      .collect();
    if prefix_items.is_empty() {
      return quote!(#(#impls)*);
    }
    return quote! {
      #(#outer_cfgs)*
      const _: () = {
        #prefix_items
        #(#impls)*
      };
    };
  }

  let allow = lifetime_allows(generics);
  let pre = quote!(#item_attrs #allow);
  let mid = quote!(#trait_prefix #ident);
  let wc = &generics.where_clause;
  let post = quote!(#wc #body);
  let (init_gp, init_ta, gp_steps) = partition_generic_steps(generics, extra_impl_lt.as_ref());
  let m = gp_steps.len();
  let mut gp_defs = Vec::with_capacity(m);
  let mut gp_groups = Vec::with_capacity(m);
  for (_, cur_gp, cur_ta, aft_gp, aft_ta) in &gp_steps {
    gp_groups.push(quote!([#cur_gp] [#cur_ta] [#aft_gp] [#aft_ta]));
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
    #(#outer_cfgs)*
    const _: () = {
      #prefix_items
      macro_rules! __vitrina_gen_emit {
        ([] [] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_post:tt)*]) => {
          $($__vitrina_pre)* impl $($__vitrina_mid)* $($__vitrina_post)*
        };
        ([$($__vitrina_gp:tt)+] [] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_post:tt)*]) => {
          $($__vitrina_pre)* impl<$($__vitrina_gp)+> $($__vitrina_mid)* $($__vitrina_post)*
        };
        ([$($__vitrina_gp:tt)+] [$($__vitrina_ta:tt)+] [$($__vitrina_pre:tt)*] [$($__vitrina_mid:tt)*] [$($__vitrina_post:tt)*]) => {
          $($__vitrina_pre)* impl<$($__vitrina_gp)+> $($__vitrina_mid)* <$($__vitrina_ta)+> $($__vitrina_post)*
        };
      }
      #(#gp_defs)*
      __vitrina_gp0!([#init_gp] [#init_ta] #(#gp_groups)* [#pre] [#mid] [#post]);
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
    return Some(vec![(None, generics.clone())]);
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

fn strip_plain_cfg_attrs(param: &mut syn::GenericParam) {
  let attrs = match param {
    syn::GenericParam::Lifetime(p) => &mut p.attrs,
    syn::GenericParam::Type(p) => &mut p.attrs,
    syn::GenericParam::Const(p) => &mut p.attrs,
  };
  attrs.retain(|attr| !attr.path().is_ident("cfg"));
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

fn generic_param_tokens(param: &syn::GenericParam) -> (TokenStream, TokenStream) {
  let target = generic_target_arg(param);
  let decl = match param {
    syn::GenericParam::Lifetime(lt) => {
      let mut decl = lt.clone();
      decl.attrs.retain(|attr| !attr.path().is_ident("cfg"));
      quote!(#decl,)
    }
    syn::GenericParam::Type(tp) => {
      let mut decl = tp.clone();
      decl.attrs.retain(|attr| !attr.path().is_ident("cfg"));
      decl.default = None;
      quote!(#decl,)
    }
    syn::GenericParam::Const(cp) => {
      let mut decl = cp.clone();
      decl.attrs.retain(|attr| !attr.path().is_ident("cfg"));
      decl.default = None;
      quote!(#decl,)
    }
  };
  (decl, quote!(#target,))
}

type GenericStep = (
  TokenStream,
  TokenStream,
  TokenStream,
  TokenStream,
  TokenStream,
);

fn partition_generic_steps(
  generics: &Generics,
  extra_impl_lt: Option<&syn::Lifetime>,
) -> (TokenStream, TokenStream, Vec<GenericStep>) {
  let mut init_gp = TokenStream::new();
  let mut init_ta = TokenStream::new();
  if let Some(lt) = extra_impl_lt {
    init_gp.extend(quote!(#lt,));
  }
  let mut steps: Vec<GenericStep> = Vec::new();
  for param in ordered_generic_params(generics) {
    let raw = generic_param_preds(param);
    let (gp, ta) = generic_param_tokens(param);
    if raw.is_empty() {
      if let Some(last) = steps.last_mut() {
        last.3.extend(gp);
        last.4.extend(ta);
      } else {
        init_gp.extend(gp);
        init_ta.extend(ta);
      }
    } else {
      let pred = if raw.len() == 1 {
        raw[0].clone()
      } else {
        quote!(all(#(#raw),*))
      };
      steps.push((pred, gp, ta, TokenStream::new(), TokenStream::new()));
    }
  }
  (init_gp, init_ta, steps)
}

/// Pushes `tokens` into `list` if no existing item formats identically.
pub(crate) fn push_unique_tokens(list: &mut Vec<TokenStream>, tokens: TokenStream) {
  let key = tokens.to_string();
  if !list.iter().any(|existing| existing.to_string() == key) {
    list.push(tokens);
  }
}
