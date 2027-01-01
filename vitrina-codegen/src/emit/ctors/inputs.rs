//! Constructor inputs and the well-formedness witnesses they can safely provide.

use proc_macro2::{Ident, Span, TokenStream};
use quote::{ToTokens, quote};
use syn::{Index, Lifetime, Type};

use super::super::{
  FieldCx, Presence, cfg_all, cfg_any,
  lifetimes::{Elision, Single, holds_type_macro, may_hide_lifetime},
  names::{explicit_method_ident, unraw},
  push_unique_tokens,
};
use super::needs_ptr_parens;
use crate::{
  ModelError, Rule,
  model::{
    Conversion, CtorModel, CtorRole, Init, StructModel, is_bare_param, mentions_generic,
    merge::{holds_impl_trait, role_for},
  },
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Strategy {
  Direct,
  Builder,
  Inline,
}

#[derive(Clone, PartialEq, Eq)]
enum WitnessKind {
  Direct,
  Borrowed,
  // The visible type shape carries well-formedness facts without repeating opaque leaves.
  Shape(Box<Type>),
  // A visible named lifetime survives even when the rest of the type is opaque.
  Lifetime(Lifetime),
  // An opaque leaf cannot be repeated in another parameter's type.
  Omitted,
}

struct Witness<'a> {
  ty: &'a Type,
  // Visible retained lifetimes can anchor an error's elision in the helper.
  visible_lifetime: bool,
  for_elision: bool,
  for_wf: bool,
  // Tuple indices identify a borrowable component without moving the enclosing input.
  path: Vec<Index>,
  kind: WitnessKind,
  ident: Ident,
}

pub(super) struct Input<'a> {
  pub(super) field_idx: Option<usize>,
  pub(super) name: Ident,
  pub(super) binding: Ident,
  pub(super) param_ty: TokenStream,
  pub(super) conversion: &'a Conversion,
  pub(super) cfgs: &'a [TokenStream],
  raw_preds: &'a [TokenStream],
  pub(super) elision: Elision,
  opaque: bool,
  witnesses: Vec<Witness<'a>>,
}

pub(super) struct Inputs<'a> {
  pub(super) list: Vec<Input<'a>>,
  pub(super) roles: Vec<Option<&'a CtorRole>>,
  pub(super) strategy: Strategy,
  field_map: Vec<Option<usize>>,
}

impl<'a> Inputs<'a> {
  pub(super) fn new(
    model: &StructModel,
    fields: &'a [FieldCx<'_>],
    ctor: &'a CtorModel,
    names: &[Option<Ident>],
  ) -> Result<Self, ModelError> {
    let roles: Vec<_> = fields
      .iter()
      .map(|cx| role_for(cx.field, ctor.name()))
      .collect();
    let mut list = Vec::new();
    let mut field_map = vec![None; fields.len()];
    for (idx, cx) in fields.iter().enumerate() {
      let Some(name) = &names[idx] else { continue };
      let conversion = roles[idx]
        .map(CtorRole::conversion)
        .unwrap_or(&Conversion::None);
      let field_ty = cx.ty();
      let (param_ty, ty) = match conversion {
        Conversion::None => (quote!(#field_ty), Some(field_ty)),
        Conversion::Into => (quote!(impl ::core::convert::Into<#field_ty>), None),
        Conversion::Fn(func) => {
          let ty = func.ty().unwrap_or(field_ty);
          (ty.to_token_stream(), Some(ty))
        }
        Conversion::TryInto(_) => return Err(ModelError::new(cx.site(), Rule::TryIntoInCtorRole)),
      };
      field_map[idx] = Some(list.len());
      list.push(Input::new(
        Some(idx),
        name.clone(),
        param_ty,
        conversion,
        ty,
        (cx.cfgs(), cx.raw_preds()),
        model,
      ));
    }
    for arg in ctor.args() {
      let ty = arg.ty();
      list.push(Input::new(
        None,
        explicit_method_ident(arg.name()),
        ty.to_token_stream(),
        &Conversion::None,
        Some(ty),
        (&[], &[]),
        model,
      ));
    }
    let strategy = if list.iter().any(|input| input.opaque) {
      Strategy::Inline
    } else if roles
      .iter()
      .any(|role| matches!(role.and_then(CtorRole::init), Some(Init::Value(_))))
    {
      Strategy::Builder
    } else {
      Strategy::Direct
    };
    if strategy != Strategy::Direct {
      for input in &mut list {
        if input.field_idx.is_some() {
          input.binding = Ident::new(
            &format!("__vitrina_{}", unraw(&input.name)),
            input.name.span(),
          );
        }
      }
    }
    let mut this = Self {
      list,
      roles,
      strategy,
      field_map,
    };
    this.assign_witness_names();
    Ok(this)
  }

  pub(super) fn field(&self, idx: usize) -> Option<&Input<'a>> {
    self.field_map[idx].map(|position| &self.list[position])
  }

  fn assign_witness_names(&mut self) {
    let mut avoid: Vec<String> = self
      .list
      .iter()
      .flat_map(|input| {
        [
          unraw(&input.name),
          format!("__vitrina_{}", unraw(&input.name)),
        ]
      })
      .collect();
    for (input_idx, input) in self.list.iter_mut().enumerate() {
      let whole = input.witnesses.len() == 1 && input.witnesses[0].path.is_empty();
      for (witness_idx, witness) in input.witnesses.iter_mut().enumerate() {
        let mut name = if whole {
          format!("__vitrina_witness_{input_idx}")
        } else {
          format!("__vitrina_witness_{input_idx}_{witness_idx}")
        };
        while avoid.contains(&name) {
          name.push('_');
        }
        avoid.push(name.clone());
        witness.ident = Ident::new(&name, Span::call_site());
      }
    }
  }

  pub(super) fn skipped_presence(&self) -> Presence {
    self.presence(|part| part.kind == WitnessKind::Omitted && part.for_elision)
  }

  pub(super) fn ordinary_presence(&self) -> Presence {
    self.presence(|part| part.kind != WitnessKind::Omitted && part.visible_lifetime)
  }

  fn presence(&self, wanted: impl Fn(&Witness<'_>) -> bool) -> Presence {
    let mut conditions = Vec::new();
    for input in &self.list {
      if !input.witnesses.iter().any(&wanted) {
        continue;
      }
      if input.raw_preds.is_empty() {
        return Presence::Always;
      }
      push_unique_tokens(&mut conditions, cfg_all(input.raw_preds.to_vec()));
    }
    if conditions.is_empty() {
      Presence::Never
    } else {
      Presence::Under(conditions)
    }
  }

  pub(super) fn needs_elision_witnesses(&self, field_idx: usize) -> bool {
    self.list.iter().any(|input| {
      input.field_idx != Some(field_idx) && input.witnesses.iter().any(|part| part.for_elision)
    })
  }

  pub(super) fn witnesses(
    &self,
    field_idx: usize,
    include_elision: bool,
    used: &mut Vec<(usize, usize)>,
  ) -> HelperWitnesses {
    let mut result = HelperWitnesses::default();
    for (input_idx, input) in self.list.iter().enumerate() {
      if input.field_idx == Some(field_idx) {
        continue;
      }
      let mut types = Vec::new();
      let mut arguments = Vec::new();
      for (part_idx, part) in input.witnesses.iter().enumerate() {
        if part.kind == WitnessKind::Omitted {
          continue;
        }
        if !part.for_wf && (!include_elision || !part.for_elision) {
          continue;
        }
        let ty = match &part.kind {
          WitnessKind::Shape(shape) => shape.as_ref(),
          _ => part.ty,
        };
        let target = match &part.kind {
          WitnessKind::Lifetime(lifetime) => quote!(&#lifetime ()),
          _ if needs_ptr_parens(ty) => quote!((#ty)),
          _ => quote!(#ty),
        };
        types.push(quote!(::core::marker::PhantomData<*const #target>));
        if part.kind == WitnessKind::Borrowed {
          let key = (input_idx, part_idx);
          if !used.contains(&key) {
            used.push(key);
          }
          let ident = &part.ident;
          arguments.push(quote!(#ident));
        } else {
          arguments.push(quote!(::core::marker::PhantomData));
        }
      }
      let cfgs = &input.cfgs;
      match types.len() {
        0 => {}
        1 => {
          let ty = &types[0];
          let argument = &arguments[0];
          result.params.push(quote!(#(#cfgs)* _: #ty));
          result.args.push(quote!(#(#cfgs)* #argument));
        }
        _ => {
          // One helper parameter preserves lifetime elision for one original tuple input.
          result.params.push(quote!(#(#cfgs)* _: (#(#types,)*)));
          result.args.push(quote!(#(#cfgs)* (#(#arguments,)*)));
        }
      }
    }
    result
  }

  pub(super) fn witness_lets(
    &self,
    crate_path: &syn::Path,
    used: &[(usize, usize)],
  ) -> Vec<TokenStream> {
    used
      .iter()
      .map(|&(input_idx, part_idx)| {
        let input = &self.list[input_idx];
        let part = &input.witnesses[part_idx];
        let cfgs = &input.cfgs;
        let ident = &part.ident;
        let binding = &input.binding;
        let path = &part.path;
        quote! {
          #(#cfgs)*
          let #ident = #crate_path::__private::witness(&#binding #(.#path)*);
          #(#cfgs)*
          let _ = #ident;
        }
      })
      .collect()
  }
}

impl<'a> Input<'a> {
  fn new(
    field_idx: Option<usize>,
    name: Ident,
    param_ty: TokenStream,
    conversion: &'a Conversion,
    ty: Option<&'a Type>,
    gates: (&'a [TokenStream], &'a [TokenStream]),
    model: &StructModel,
  ) -> Self {
    let (cfgs, raw_preds) = gates;
    let opaque = ty.is_some_and(has_opaque_projection);
    let elision = ty.map_or_else(Elision::default, Elision::of);
    let mut witnesses = Vec::new();
    if let Some(ty) = ty {
      if !is_top_impl_trait(ty) {
        collect_witnesses(
          ty,
          opaque,
          opaque,
          &mut Vec::new(),
          &mut witnesses,
          model.generics(),
        );
      }
    }
    Self {
      field_idx,
      binding: name.clone(),
      name,
      param_ty,
      conversion,
      cfgs,
      raw_preds,
      elision,
      opaque,
      witnesses,
    }
  }
}

fn collect_witnesses<'a>(
  ty: &'a Type,
  split: bool,
  opaque: bool,
  path: &mut Vec<Index>,
  out: &mut Vec<Witness<'a>>,
  generics: &syn::Generics,
) {
  if split {
    match ty {
      Type::Group(group) => {
        return collect_witnesses(&group.elem, true, opaque, path, out, generics);
      }
      Type::Paren(paren) => {
        return collect_witnesses(&paren.elem, true, opaque, path, out, generics);
      }
      Type::Tuple(tuple) => {
        for (idx, elem) in tuple.elems.iter().enumerate() {
          path.push(Index::from(idx));
          collect_witnesses(elem, true, has_opaque_projection(elem), path, out, generics);
          path.pop();
        }
        return;
      }
      _ => {}
    }
  }
  if is_top_impl_trait(ty) {
    return;
  }
  let shape = if opaque { visible_shape(ty) } else { None };
  if let Some(shape) = shape {
    let has_lifetime = push_witness(ty, WitnessKind::Shape(Box::new(shape)), path, out, generics);
    if !has_lifetime {
      // Keep error-lifetime evidence that the pruned shape cannot express.
      let original_elision = Elision::of(ty);
      match original_elision.single() {
        Some(Single::Named(lifetime)) => {
          push_witness(
            ty,
            WitnessKind::Lifetime(lifetime.clone()),
            path,
            out,
            generics,
          );
        }
        _ if !original_elision.is_empty() || may_hide_lifetime(ty, generics) => {
          push_witness(ty, WitnessKind::Omitted, path, out, generics);
        }
        _ => {}
      }
    }
    return;
  }
  let kind = if opaque {
    match Elision::of(ty).single() {
      Some(Single::Named(lifetime)) => WitnessKind::Lifetime(lifetime.clone()),
      _ => WitnessKind::Omitted,
    }
  } else if holds_impl_trait(ty) || holds_type_macro(ty) {
    WitnessKind::Borrowed
  } else {
    WitnessKind::Direct
  };
  push_witness(ty, kind, path, out, generics);
}

fn push_witness<'a>(
  original: &'a Type,
  kind: WitnessKind,
  path: &[Index],
  out: &mut Vec<Witness<'a>>,
  generics: &syn::Generics,
) -> bool {
  let ty = match &kind {
    WitnessKind::Shape(shape) => shape.as_ref(),
    _ => original,
  };
  let elision = Elision::of(ty);
  let visible_lifetime = !elision.is_empty();
  let for_elision = visible_lifetime || may_hide_lifetime(ty, generics);
  let for_wf = !matches!(kind, WitnessKind::Lifetime(_))
    && !generics.params.is_empty()
    && ((!is_bare_param(ty, generics) && mentions_generic(ty, generics)) || holds_type_macro(ty));
  out.push(Witness {
    ty: original,
    visible_lifetime,
    for_elision,
    for_wf,
    path: path.to_vec(),
    kind,
    ident: Ident::new("__vitrina_witness", Span::call_site()),
  });
  visible_lifetime
}

/// Retains transparent type structure and replaces opaque leaves without inspecting them.
fn visible_shape(ty: &Type) -> Option<Type> {
  fn prune(ty: &mut Type) -> (bool, usize) {
    match ty {
      Type::Group(group) => prune(&mut group.elem),
      Type::Paren(paren) => prune(&mut paren.elem),
      Type::Reference(reference) => {
        let (retained, references) = prune(&mut reference.elem);
        (retained, references + 1)
      }
      Type::Ptr(ptr) => prune(&mut ptr.elem),
      Type::Array(array) => prune(&mut array.elem),
      Type::Slice(slice) => prune(&mut slice.elem),
      Type::Tuple(tuple) => {
        let mut retained = tuple.elems.is_empty();
        let mut references = 0;
        for elem in &mut tuple.elems {
          let (keep, count) = prune(elem);
          retained |= keep;
          references += count;
        }
        (retained, references)
      }
      _ if holds_type_macro(ty) || holds_impl_trait(ty) => {
        *ty = syn::parse_quote!(());
        (false, 0)
      }
      _ => (true, 0),
    }
  }
  let mut shape = ty.clone();
  let (retained, references) = prune(&mut shape);
  (retained || references > 1).then_some(shape)
}

#[derive(Default)]
pub(super) struct HelperWitnesses {
  pub(super) params: Vec<TokenStream>,
  pub(super) args: Vec<TokenStream>,
}

pub(super) fn missing_ordinary_presence(skipped: Presence, ordinary: Presence) -> Presence {
  match (skipped, ordinary) {
    (Presence::Never, _) | (_, Presence::Always) => Presence::Never,
    (Presence::Always, Presence::Never) => Presence::Always,
    (Presence::Under(conditions), Presence::Never) => Presence::Under(conditions),
    (Presence::Always, Presence::Under(conditions)) => {
      let ordinary = cfg_any(conditions);
      Presence::Under(vec![quote!(not(#ordinary))])
    }
    (Presence::Under(skipped), Presence::Under(ordinary)) => {
      let skipped = cfg_any(skipped);
      let ordinary = cfg_any(ordinary);
      Presence::Under(vec![quote!(all(#skipped, not(#ordinary)))])
    }
  }
}

/// Whether an input path or type macro may resolve to a projection with an opaque argument.
fn has_opaque_projection(ty: &Type) -> bool {
  match ty {
    Type::Array(ty) => has_opaque_projection(&ty.elem),
    Type::Group(ty) => has_opaque_projection(&ty.elem),
    Type::Paren(ty) => has_opaque_projection(&ty.elem),
    Type::Ptr(ty) => has_opaque_projection(&ty.elem),
    Type::Reference(ty) => has_opaque_projection(&ty.elem),
    Type::Slice(ty) => has_opaque_projection(&ty.elem),
    Type::Tuple(ty) => ty.elems.iter().any(has_opaque_projection),
    Type::ImplTrait(_) => holds_type_macro(ty),
    _ => holds_type_macro(ty) || holds_impl_trait(ty),
  }
}

fn is_top_impl_trait(ty: &Type) -> bool {
  match ty {
    Type::Group(group) => is_top_impl_trait(&group.elem),
    Type::Paren(paren) => is_top_impl_trait(&paren.elem),
    Type::ImplTrait(_) => true,
    _ => false,
  }
}
