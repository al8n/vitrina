//! Constructors: `new`, `try_new` and named constructors (§9, F18, F23, §21.1).
//!
//! Parameters keep the fields' declaration order, followed by the constructor's `args(...)`. A
//! field's parameter is named after the field, so the signature reads as a hand-written one would.
//! An `option`-shaped field parameter takes the whole `Option<T>` (§21.1). A `#[cfg]`-gated field
//! carries its `#[cfg]` onto both its parameter and its struct-literal initialiser (F23), and any
//! `where` predicate it implies is gated by the same condition.
//!
//! # Where the user's expressions run
//!
//! No user expression is ever written into the body of the constructor, where the parameters
//! named after the fields would be in scope. Each runs in a hidden `__vitrina_ctor_*` helper that
//! carries the constructor's whole where-clause, and its `track_caller` and lint attributes, under
//! the same `cfg_attr`s, so that an expression runs as it would in the constructor's body:
//!
//! - a conversion function, `fn = f`, in a helper that takes the parameter as `__vitrina_value`;
//! - an initialiser path, `init = p`, and a field's default value or path, in a helper with no
//!   parameter at all, so an extra argument cannot shadow the path either;
//! - every `init(value = …)` of a constructor in one builder, `__vitrina_ctor_<n>`, which takes
//!   the field parameters under reserved names and the extra arguments under their own, so that an
//!   initialiser sees the arguments the design lets it use, and nothing named after a field. The
//!   arguments move into it once, and its initialisers run in declaration order. The constructor
//!   is then a call of the builder.

use proc_macro2::{Ident, Span, TokenStream};
use quote::{ToTokens, quote};
use syn::{Lifetime, Type};

use super::{
  ChainMethod, ConditionalBounds, FieldCx, Presence, cfg_all, cfg_any, evaluation_attrs,
  existence_cfgs, is_builtin,
  lifetimes::{
    Elision, Single, fill_elided, holds_type_macro, may_hide_lifetime, same as same_lifetime,
  },
  method::{Method, Receiver},
  names::{Registry, unraw},
  options, presence, push_unique_tokens, sized_bound_of_input,
};
use crate::{
  EntrySite, ModelError, NameCollision, Rule, Site,
  model::{
    Conversion, CtorModel, CtorRole, FieldIdent, Init, StructModel, StructShape,
    merge::{holds_impl_trait, is_parameter, role_for},
  },
};

/// Shared context for emitting constructors on `model`.
struct CtorCx<'a> {
  model: &'a StructModel,
  fields: &'a [FieldCx<'a>],
  item_cfgs: &'a [TokenStream],
  target_ident: &'a Ident,
}

/// Emits every constructor declared on `model`.
pub(super) fn emit(
  model: &StructModel,
  fields: &[FieldCx<'_>],
  item_cfgs: &[TokenStream],
  target_ident: &Ident,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  extra_impls: &mut Vec<TokenStream>,
) -> Result<(), ModelError> {
  let cx = CtorCx {
    model,
    fields,
    item_cfgs,
    target_ident,
  };

  for (ctor_index, ctor) in model.ctors().iter().enumerate() {
    emit_one(&cx, ctor_index, ctor, names, out, extra_impls)?;
  }
  Ok(())
}

/// Collects the unconditional and `cfg`-gated `where` predicates that calling `ctor` requires:
/// `Ty: Sized` for each type that moves by value, an extra argument's, a field's and a
/// conversion's input, under the field's `cfg`s, and the inferred `Default` and explicit
/// `default_x()` bounds of each non-parameter field. The constructor, its helpers and a `Default`
/// that delegates to it carry them all.
pub(super) fn ctor_field_bounds(
  model: &StructModel,
  fields: &[FieldCx<'_>],
  ctor: &CtorModel,
  in_const: bool,
) -> Result<ConditionalBounds, ModelError> {
  let mut bounds = ConditionalBounds::default();
  let ungated_field_tys: Vec<&Type> = fields
    .iter()
    .filter(|cx| cx.raw_preds().is_empty())
    .map(FieldCx::ty)
    .collect();
  let extra_bounds = ctor.common().bounds();
  for arg in ctor.args() {
    bounds.push(
      &[],
      sized_bound_of_input(
        arg.ty(),
        model.crate_path(),
        model.generics(),
        extra_bounds,
        &ungated_field_tys,
      ),
    );
  }
  for cx in fields {
    bounds.push(cx.raw_preds(), cx.sized_bound());
    let field = cx.field;
    let role = role_for(field, ctor.name());
    // A conversion's input moves in by value too.
    if is_parameter(field, role) {
      if let Some(Conversion::Fn(fn_conv)) = role.map(CtorRole::conversion) {
        if let Some(input) = fn_conv.ty() {
          let mut scoped_tys = ungated_field_tys.clone();
          if !cx.raw_preds().is_empty() {
            scoped_tys.push(cx.ty());
          }
          bounds.push(
            cx.raw_preds(),
            sized_bound_of_input(
              input,
              model.crate_path(),
              model.generics(),
              extra_bounds,
              &scoped_tys,
            ),
          );
        }
      }
    }
    if is_parameter(field, role) || role.and_then(CtorRole::init).is_some() {
      continue;
    }
    if let Some(default) = field.default() {
      let init = options::default_init(cx, default, in_const)?;
      init.push_bounds_into(&mut bounds, cx.raw_preds());
    } else if field.mentions_generic(model.generics()) {
      let ty = cx.ty();
      bounds.push(cx.raw_preds(), [quote!(#ty: ::core::default::Default)]);
    }
  }
  Ok(bounds)
}

/// What every hidden helper of one constructor shares: its `const`, its existence `cfg`s, its
/// whole where-clause and the attributes that govern how its expressions run.
struct CtorScope<'a, 'b> {
  ctor_cx: &'a CtorCx<'b>,
  ctor_index: usize,
  constness: bool,
  ctor_cfgs: &'a [TokenStream],
  default_bounds: &'a ConditionalBounds,
  ctor_bounds: &'a [TokenStream],
  eval_attrs: &'a [TokenStream],
  /// `#[inline(always)]`, wherever no `target_feature` of the constructor's is active: rustc
  /// refuses the two on one function.
  inline: &'a TokenStream,
}

impl CtorScope<'_, '_> {
  /// Emits a helper of the field at `field_idx` that evaluates `body`, a user expression, once for
  /// each of `sigs`, and returns the helper's name.
  #[allow(clippy::too_many_arguments)]
  fn isolate(
    &self,
    names: &mut Registry,
    out: &mut Vec<TokenStream>,
    extra_impls: &mut Vec<TokenStream>,
    field_idx: usize,
    cx: &FieldCx<'_>,
    attrs: TokenStream,
    params: TokenStream,
    sigs: Vec<HelperSig>,
    body: TokenStream,
  ) -> Ident {
    let mut cfgs = self.ctor_cfgs.to_vec();
    cfgs.extend(cx.cfgs().iter().cloned());
    let name = names.fresh_hidden(
      &format!("__vitrina_ctor_{}_{field_idx}", self.ctor_index),
      cx.site(),
      &cfgs,
    );
    for sig in sigs {
      let mut sig_cfgs = cfgs.clone();
      if let Some(cfg) = &sig.cfg {
        sig_cfgs.push(quote!(#[cfg(#cfg)]));
      }
      emit_ctor_helper(
        &CtorHelper {
          scope: self,
          cfgs: &sig_cfgs,
          name: &name,
          attrs: attrs.clone(),
          generics: sig.generics,
          params: params.clone(),
          ret_ty: sig.ret_ty,
          body: body.clone(),
        },
        out,
        extra_impls,
      );
    }
    name
  }
}

/// One signature of a helper, and the `cfg` it is emitted under when its return type depends on
/// the configuration.
struct HelperSig {
  cfg: Option<TokenStream>,
  generics: TokenStream,
  ret_ty: TokenStream,
}

impl HelperSig {
  /// The one signature of a helper that returns `ret_ty` in every configuration.
  fn plain(ret_ty: TokenStream) -> Vec<Self> {
    vec![Self {
      cfg: None,
      generics: TokenStream::new(),
      ret_ty,
    }]
  }
}

fn emit_one(
  ctor_cx: &CtorCx<'_>,
  ctor_index: usize,
  ctor: &CtorModel,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  extra_impls: &mut Vec<TokenStream>,
) -> Result<(), ModelError> {
  let CtorCx {
    model,
    fields,
    item_cfgs,
    target_ident,
  } = *ctor_cx;
  let ctor_site = Site::item().with_entry(EntrySite::new("new", ctor_index));
  let common = ctor.common();
  let constness = common.constness().unwrap_or(false);
  let ctor_cfgs = existence_cfgs(&[common.attrs()]);
  names.take(ctor.name(), ctor_site.clone(), &ctor_cfgs)?;
  let ctor_bounds: Vec<TokenStream> = common
    .bounds()
    .iter()
    .map(ToTokens::to_token_stream)
    .collect();
  let default_bounds = ctor_field_bounds(model, fields, ctor, constness)?;
  let param_names = param_names(ctor_cx, ctor_index, ctor, &ctor_cfgs, extra_impls)?;
  let eval_attrs = evaluation_attrs(common.attrs());
  let inline = match presence(common.attrs(), &|meta| {
    is_builtin(meta.path(), "target_feature")
  }) {
    Presence::Never => quote!(#[inline(always)]),
    Presence::Always => quote!(#[inline]),
    Presence::Under(conds) => {
      let enabled = cfg_any(conds);
      quote! {
        #[cfg_attr(not(#enabled), inline(always))]
        #[cfg_attr(#enabled, inline)]
      }
    }
  };
  let scope = CtorScope {
    ctor_cx,
    ctor_index,
    constness,
    ctor_cfgs: &ctor_cfgs,
    default_bounds: &default_bounds,
    ctor_bounds: &ctor_bounds,
    eval_attrs: &eval_attrs,
    inline: &inline,
  };

  // `init(value = …)` may use the extra arguments, so the constructor's initialisers run in one
  // builder that holds the arguments and no parameter named after a field.
  let builds_in_helper = fields.iter().any(|cx| {
    matches!(
      role_for(cx.field, ctor.name()).and_then(CtorRole::init),
      Some(Init::Value(_))
    )
  });

  // How Rust's lifetime elision reads each parameter: each field's, with its existence `cfg`s, and
  // then each extra argument's. A helper that returns the constructor's error spells from these the
  // lifetime the constructor's signature resolves.
  let elisions: Vec<ParamElision<'_>> = fields
    .iter()
    .enumerate()
    .filter_map(|(field_idx, cx)| {
      let param = param_names[field_idx].as_ref()?;
      let binding = if builds_in_helper {
        Ident::new(&format!("__vitrina_{}", unraw(param)), param.span())
      } else {
        param.clone()
      };
      let conversion =
        role_for(cx.field, ctor.name()).map_or(&Conversion::None, CtorRole::conversion);
      let (elision, witness_ty, uses_witness_fn) = match conversion {
        Conversion::Fn(fn_conv) => {
          let actual_ty = fn_conv.ty().unwrap_or(cx.ty());
          let keep = !is_top_impl_trait(actual_ty);
          (
            Elision::of(actual_ty),
            keep.then(|| actual_ty.clone()),
            keep && (holds_impl_trait(actual_ty) || holds_type_macro(actual_ty)),
          )
        }
        // Rust counts no lifetime of a top-level `impl Trait` parameter.
        Conversion::Into | Conversion::TryInto(_) => (Elision::default(), None, false),
        Conversion::None => {
          let keep = !is_top_impl_trait(cx.ty());
          (
            Elision::of(cx.ty()),
            keep.then(|| cx.ty().clone()),
            keep && (holds_impl_trait(cx.ty()) || holds_type_macro(cx.ty())),
          )
        }
      };
      Some(ParamElision {
        field_idx: Some(field_idx),
        binding,
        cfgs: cx.cfgs(),
        preds: cx.raw_preds(),
        elision,
        witness_ty,
        uses_witness_fn,
      })
    })
    .chain(ctor.args().iter().map(|arg| {
      let keep = !is_top_impl_trait(arg.ty());
      ParamElision {
        field_idx: None,
        binding: arg.name().clone(),
        cfgs: &[],
        preds: &[],
        elision: Elision::of(arg.ty()),
        witness_ty: keep.then(|| arg.ty().clone()),
        uses_witness_fn: keep && (holds_impl_trait(arg.ty()) || holds_type_macro(arg.ty())),
      }
    }))
    .collect();

  // Keep every witness local disjoint from builder parameters (`__vitrina_<field>`) and arguments.
  let mut avoid_witness_names: Vec<String> = elisions
    .iter()
    .map(|param| unraw(&param.binding))
    .chain(param_names.iter().flatten().map(unraw))
    .chain(ctor.args().iter().map(|arg| unraw(arg.name())))
    .collect();
  let witness_idents: Vec<Ident> = (0..elisions.len())
    .map(|idx| {
      let mut candidate = format!("__vitrina_witness_{idx}");
      while avoid_witness_names.contains(&candidate) {
        candidate.push('_');
      }
      avoid_witness_names.push(candidate.clone());
      Ident::new(&candidate, Span::call_site())
    })
    .collect();

  let mut params = Vec::new();
  let mut builder_params = Vec::new();
  let mut builder_args = Vec::new();
  let mut field_inits = Vec::new();
  let mut build_fn_params = Vec::new();
  let mut build_fn_fields = Vec::new();
  let mut build_call_args = Vec::new();
  let mut needs_dep_build_helper = false;
  let mut used_witness_params: Vec<usize> = Vec::new();

  for (field_idx, cx) in fields.iter().enumerate() {
    let field = cx.field;
    let cfgs = cx.cfgs();
    let ty = cx.ty();
    let role = role_for(field, ctor.name());

    let mut own_field_shorthand = false;
    let init_expr = if let Some(param) = &param_names[field_idx] {
      // In the builder, the field's value is bound under a reserved name.
      let binding = if builds_in_helper {
        Ident::new(&format!("__vitrina_{}", unraw(param)), param.span())
      } else {
        param.clone()
      };
      let conversion = role.map(CtorRole::conversion).unwrap_or(&Conversion::None);
      let param_ty = match conversion {
        Conversion::None => quote!(#ty),
        Conversion::Into => quote!(impl ::core::convert::Into<#ty>),
        Conversion::Fn(fn_conv) => fn_conv
          .ty()
          .map(ToTokens::to_token_stream)
          .unwrap_or_else(|| quote!(#ty)),
        Conversion::TryInto(_) => {
          return Err(ModelError::new(cx.site(), Rule::TryIntoInCtorRole));
        }
      };
      params.push(quote!(#(#cfgs)* #param: #param_ty));
      if builds_in_helper {
        builder_params.push(quote!(#(#cfgs)* #binding: #param_ty));
        builder_args.push(quote!(#(#cfgs)* #param));
      }
      match conversion {
        Conversion::None => {
          own_field_shorthand = !builds_in_helper && field.rename().is_none();
          quote!(#binding)
        }
        Conversion::Into => quote!(::core::convert::Into::into(#binding)),
        Conversion::Fn(fn_conv) => {
          let func = fn_conv.func();
          if fn_conv.fallible() {
            // `check` refuses a fallible conversion that reaches an infallible constructor.
            match ctor.error() {
              None => return Err(ModelError::new(cx.site(), Rule::TryOutsideTryNew)),
              Some(err_ty) => {
                // A `const` constructor cannot call `From::from`, so its conversion must return the
                // constructor's error exactly (§9 rule 5). The value is written into `Ok(…)` on its
                // own, the coercion site of the field's type: a conversion may return a type that
                // coerces to it, as `&[u8; 4]` does to `&[u8]`.
                let body = if constness {
                  quote! {
                    let __vitrina_value = match #func(__vitrina_value) {
                      ::core::result::Result::Ok(__vitrina_value) => __vitrina_value,
                      ::core::result::Result::Err(__vitrina_err) => {
                        return ::core::result::Result::Err(__vitrina_err);
                      }
                    };
                    ::core::result::Result::Ok(__vitrina_value)
                  }
                } else {
                  quote! {
                    let __vitrina_value = #func(__vitrina_value)?;
                    ::core::result::Result::Ok(__vitrina_value)
                  }
                };
                let err_has_macro = holds_type_macro(err_ty);
                let needs_witnesses = (Elision::of(err_ty).elided > 0
                  && elisions.iter().any(|param| {
                    param.field_idx != Some(field_idx)
                      && param.elision.is_empty()
                      && param
                        .witness_ty
                        .as_ref()
                        .is_some_and(|wty| may_hide_lifetime(wty, model.generics()))
                  }))
                  || (err_has_macro
                    && elisions.iter().any(|param| {
                      param.field_idx != Some(field_idx)
                        && param.witness_ty.as_ref().is_some_and(|wty| {
                          !param.elision.is_empty() || may_hide_lifetime(wty, model.generics())
                        })
                    }));
                let (helper_attrs, helper_params, sigs, call_args) = if needs_witnesses {
                  let mut h_params = vec![quote!(__vitrina_value: #param_ty)];
                  let mut c_args = vec![quote!(#binding)];
                  for (elision_idx, param) in elisions.iter().enumerate() {
                    if param.field_idx == Some(field_idx) {
                      continue;
                    }
                    let Some(wty) = &param.witness_ty else {
                      continue;
                    };
                    if param.elision.is_empty() && !may_hide_lifetime(wty, model.generics()) {
                      continue;
                    }
                    let p_cfgs = param.cfgs;
                    let ptr_target = if needs_ptr_parens(wty) {
                      quote!((#wty))
                    } else {
                      quote!(#wty)
                    };
                    h_params.push(quote!(
                      #(#p_cfgs)* _: ::core::marker::PhantomData<*const #ptr_target>
                    ));
                    if param.uses_witness_fn {
                      if !used_witness_params.contains(&elision_idx) {
                        used_witness_params.push(elision_idx);
                      }
                      let w_ident = &witness_idents[elision_idx];
                      c_args.push(quote!(#(#p_cfgs)* #w_ident));
                    } else {
                      c_args.push(quote!(#(#p_cfgs)* ::core::marker::PhantomData));
                    }
                  }
                  (
                    quote!(#[allow(clippy::too_many_arguments)]),
                    quote!(#(#h_params),*),
                    HelperSig::plain(quote!(::core::result::Result<#ty, #err_ty>)),
                    quote!(#(#c_args),*),
                  )
                } else {
                  (
                    TokenStream::new(),
                    quote!(__vitrina_value: #param_ty),
                    error_sigs(ctor_cx, &ctor_cfgs, cx, field_idx, &elisions, err_ty),
                    quote!(#binding),
                  )
                };
                let helper = scope.isolate(
                  names,
                  out,
                  extra_impls,
                  field_idx,
                  cx,
                  helper_attrs,
                  helper_params,
                  sigs,
                  body,
                );
                if constness {
                  quote! {
                    match Self::#helper(#call_args) {
                      ::core::result::Result::Ok(__vitrina_value) => __vitrina_value,
                      ::core::result::Result::Err(__vitrina_err) => {
                        return ::core::result::Result::Err(__vitrina_err);
                      }
                    }
                  }
                } else {
                  quote!(Self::#helper(#call_args)?)
                }
              }
            }
          } else {
            let helper = scope.isolate(
              names,
              out,
              extra_impls,
              field_idx,
              cx,
              TokenStream::new(),
              quote!(__vitrina_value: #param_ty),
              HelperSig::plain(quote!(#ty)),
              quote!(#func(__vitrina_value)),
            );
            quote!(Self::#helper(#binding))
          }
        }
        Conversion::TryInto(_) => unreachable!("refused above"),
      }
    } else if let Some(init) = role.and_then(CtorRole::init) {
      match init {
        Init::Path(path) => {
          let helper = scope.isolate(
            names,
            out,
            extra_impls,
            field_idx,
            cx,
            TokenStream::new(),
            TokenStream::new(),
            HelperSig::plain(quote!(#ty)),
            quote!(#path()),
          );
          quote!(Self::#helper())
        }
        // Written into the builder, where the extra arguments are in scope.
        Init::Value(expr) => quote!(#expr),
      }
    } else if let Some(default) = field.default() {
      let init = options::default_init(cx, default, constness)?;
      if init.runs_user_expr {
        let helper = scope.isolate(
          names,
          out,
          extra_impls,
          field_idx,
          cx,
          TokenStream::new(),
          TokenStream::new(),
          HelperSig::plain(quote!(#ty)),
          init.body,
        );
        quote!(Self::#helper())
      } else {
        init.expr
      }
    } else {
      quote!(::core::default::Default::default())
    };

    match model.shape() {
      StructShape::Named => {
        let FieldIdent::Named(field_name) = field.ident() else {
          continue;
        };
        let field_dep_allow = cx.access_dep_allow();
        if field_dep_allow.is_some()
          && matches!(role.and_then(CtorRole::init), Some(Init::Value(_)))
        {
          needs_dep_build_helper = true;
        }
        let build_param = Ident::new(&format!("__vitrina_f{field_idx}"), Span::call_site());
        build_fn_params.push(quote!(#(#cfgs)* #build_param: #ty));
        build_fn_fields.push(quote!(#(#cfgs)* #field_dep_allow #field_name: #build_param));
        if cfgs.is_empty() {
          build_call_args.push(init_expr.clone());
        } else {
          build_call_args.push(quote!(#(#cfgs)* { #init_expr }));
        }
        // Use shorthand only when the emitter bound the parameter from `field_name` itself; a
        // user-provided expression (`init(value = …)`) or `rename` keeps its own token hygiene,
        // wrapped in `{ … }` when spelled like `field_name` to satisfy `redundant_field_names`.
        if own_field_shorthand {
          field_inits.push(quote!(#(#cfgs)* #field_dep_allow #field_name));
        } else if *field_name == init_expr.to_string() {
          field_inits.push(quote!(#(#cfgs)* #field_dep_allow #field_name: { #init_expr }));
        } else {
          field_inits.push(quote!(#(#cfgs)* #field_dep_allow #field_name: #init_expr));
        }
      }
      StructShape::Tuple => {
        if cfgs.is_empty() {
          field_inits.push(init_expr);
        } else {
          field_inits.push(quote!(#(#cfgs)* { #init_expr }));
        }
      }
      StructShape::Unit => {}
    }
  }

  for arg in ctor.args() {
    let arg_name = arg.name();
    let ty = arg.ty();
    params.push(quote!(#arg_name: #ty));
    if builds_in_helper {
      builder_params.push(quote!(#arg_name: #ty));
      builder_args.push(quote!(#arg_name));
    }
  }

  let construct = match model.shape() {
    StructShape::Named if needs_dep_build_helper => {
      let build_helper = names.fresh_hidden(
        &format!("__vitrina_ctor_{ctor_index}_build"),
        ctor_site.clone(),
        &ctor_cfgs,
      );
      emit_ctor_helper(
        &CtorHelper {
          scope: &scope,
          cfgs: &ctor_cfgs,
          name: &build_helper,
          attrs: quote!(#[allow(clippy::too_many_arguments)]),
          generics: TokenStream::new(),
          params: quote!(#(#build_fn_params),*),
          ret_ty: quote!(Self),
          body: quote!(Self { #(#build_fn_fields,)* }),
        },
        out,
        extra_impls,
      );
      quote!(Self::#build_helper(#(#build_call_args),*))
    }
    StructShape::Named => quote!(Self { #(#field_inits,)* }),
    StructShape::Tuple => quote!(Self(#(#field_inits,)*)),
    StructShape::Unit => quote!(Self),
  };

  let c = model.crate_path();
  let mut witness_lets = Vec::new();
  for &elision_idx in &used_witness_params {
    let param = &elisions[elision_idx];
    let p_cfgs = param.cfgs;
    let w_ident = &witness_idents[elision_idx];
    let binding = &param.binding;
    witness_lets.push(quote! {
      #(#p_cfgs)*
      let #w_ident = #c::__private::witness(&#binding);
      #(#p_cfgs)*
      let _ = #w_ident;
    });
  }

  let (ret_ty, built) = match ctor.error() {
    Some(err_ty) => {
      let ok_expr = quote!(::core::result::Result::Ok(#construct));
      let built = if witness_lets.is_empty() {
        ok_expr
      } else {
        quote! {
          #(#witness_lets)*
          #ok_expr
        }
      };
      (quote!(::core::result::Result<Self, #err_ty>), built)
    }
    None => (quote!(Self), construct),
  };

  let body = if builds_in_helper {
    let builder = names.fresh_hidden(
      &format!("__vitrina_ctor_{ctor_index}"),
      ctor_site,
      &ctor_cfgs,
    );
    emit_ctor_helper(
      &CtorHelper {
        scope: &scope,
        cfgs: &ctor_cfgs,
        name: &builder,
        attrs: quote!(#[allow(clippy::too_many_arguments)]),
        generics: TokenStream::new(),
        params: quote!(#(#builder_params),*),
        ret_ty: ret_ty.clone(),
        body: built,
      },
      out,
      extra_impls,
    );
    quote!(Self::#builder(#(#builder_args),*))
  } else {
    built
  };
  let ret = quote!(-> #ret_ty);

  let docs = match common.doc() {
    Some(doc) => doc.lines().map(str::to_owned).collect(),
    None if ctor.is_fallible() => {
      vec!["Creates a new instance, returning an error if a conversion fails.".to_owned()]
    }
    None => vec!["Creates a new instance.".to_owned()],
  };

  let attrs: Vec<TokenStream> = common
    .attrs()
    .iter()
    .map(ToTokens::to_token_stream)
    .collect();

  let vis = common.vis().unwrap_or(model.vis());
  let params_tokens = quote!(#(#params),*);

  if !default_bounds.has_gated() {
    let mut predicates = default_bounds.unconditional().to_vec();
    for bound in ctor_bounds {
      push_unique_tokens(&mut predicates, bound);
    }
    let method = Method {
      cfgs: &[],
      docs,
      attrs,
      vis,
      constness,
      name: ctor.name().clone(),
      generics: TokenStream::new(),
      receiver: Receiver::None,
      params: params_tokens,
      ret,
      predicates,
      body,
    };
    out.push(method.into_token_stream());
  } else if default_bounds.uses_direct_branches() {
    for (branch_cfg, mut predicates) in default_bounds.direct_branches() {
      for bound in &ctor_bounds {
        push_unique_tokens(&mut predicates, bound.clone());
      }
      let cfgs = [branch_cfg];
      let method = Method {
        cfgs: &cfgs,
        docs: docs.clone(),
        attrs: attrs.clone(),
        vis,
        constness,
        name: ctor.name().clone(),
        generics: TokenStream::new(),
        receiver: Receiver::None,
        params: params_tokens.clone(),
        ret: ret.clone(),
        predicates,
        body: body.clone(),
      };
      out.push(method.into_token_stream());
    }
  } else {
    let doc_attrs = super::method::doc_attrs(&docs);
    let const_kw = constness.then(|| quote!(const));
    let name = ctor.name();
    let fn_head = quote! {
      #doc_attrs
      #(#attrs)*
      #vis #const_kw fn #name(#params_tokens) #ret
    };
    let fn_body = quote!({ #body });
    extra_impls.push(default_bounds.macro_chain_method(ChainMethod {
      item_cfgs,
      crate_path: model.crate_path(),
      generics: model.generics(),
      ident: target_ident,
      impl_attrs: TokenStream::new(),
      base_preds: &ctor_bounds,
      fn_head,
      fn_body,
    }));
  }
  Ok(())
}

/// Names each field's parameter of `ctor` after the field, or gives `None` for a field that is no
/// parameter, and checks that no two parameters share a name.
///
/// Two parameters with one name are refused when both always exist with the constructor. When
/// either is `cfg`-gated, the overlap is a `compile_error!` under the conjunction of the gates.
fn param_names(
  ctor_cx: &CtorCx<'_>,
  ctor_index: usize,
  ctor: &CtorModel,
  ctor_cfgs: &[TokenStream],
  extra_impls: &mut Vec<TokenStream>,
) -> Result<Vec<Option<Ident>>, ModelError> {
  let item_cfgs = ctor_cx.item_cfgs;
  let always_active_in_ctor = |cfgs: &[TokenStream]| {
    cfgs.iter().all(|c| {
      let key = c.to_string();
      item_cfgs.iter().any(|ic| ic.to_string() == key)
        || ctor_cfgs.iter().any(|cc| cc.to_string() == key)
    })
  };
  let mut seen: Vec<(String, Site, Vec<TokenStream>)> = Vec::new();
  let mut check = |ident: &Ident, site: Site, own_cfgs: &[TokenStream]| -> Result<(), ModelError> {
    let raw_name = unraw(ident);
    for (prev_name, prev_site, prev_cfgs) in &seen {
      if *prev_name != raw_name {
        continue;
      }
      if always_active_in_ctor(own_cfgs) && always_active_in_ctor(prev_cfgs) {
        return Err(ModelError::new(
          site,
          Rule::NameCollision(NameCollision::new(ident.clone(), prev_site.clone())),
        ));
      }
      let mut guard_cfgs = prev_cfgs.clone();
      for cfg in own_cfgs {
        push_unique_tokens(&mut guard_cfgs, cfg.clone());
      }
      let ctor_name = ctor.name();
      extra_impls.push(guard(
        item_cfgs,
        ctor_cfgs,
        &guard_cfgs,
        &format!("duplicate constructor parameter `{raw_name}` in `{ctor_name}`"),
      ));
    }
    seen.push((raw_name, site, own_cfgs.to_vec()));
    Ok(())
  };

  let mut names = Vec::with_capacity(ctor_cx.fields.len());
  for cx in ctor_cx.fields {
    if is_parameter(cx.field, role_for(cx.field, ctor.name())) {
      let param = param_ident(cx)?;
      check(&param, cx.site(), cx.cfgs())?;
      names.push(Some(param));
    } else {
      names.push(None);
    }
  }
  let args_site = Site::item().with_entry(EntrySite::new("new", ctor_index).with_option("args"));
  for arg in ctor.args() {
    check(arg.name(), args_site.clone(), &[])?;
  }
  Ok(names)
}

/// The name of a field's constructor parameter: its `rename` or its own name as written, with its
/// span and so its edition, a raw one included, so that `r#type` and `type_`, or `gen` and `gen_`
/// in edition 2021, stay apart; or `inner` for a newtype's field. No keyword is rewritten.
fn param_ident(cx: &FieldCx<'_>) -> Result<Ident, ModelError> {
  match (cx.field.rename(), cx.field.ident()) {
    (Some(rename), _) => Ok(rename.clone()),
    (None, FieldIdent::Named(name)) => Ok(name.clone()),
    (None, FieldIdent::Index(_)) => Ok(Ident::new(cx.stem()?, cx.span())),
  }
}

/// A `compile_error!` that fires in the configurations where the item, the constructor and `cfgs`
/// all exist.
fn guard(
  item_cfgs: &[TokenStream],
  ctor_cfgs: &[TokenStream],
  cfgs: &[TokenStream],
  msg: &str,
) -> TokenStream {
  let mut guard_cfgs = Vec::new();
  for cfg in item_cfgs.iter().chain(ctor_cfgs).chain(cfgs) {
    push_unique_tokens(&mut guard_cfgs, cfg.clone());
  }
  quote! {
    #(#guard_cfgs)*
    const _: () = {
      ::core::compile_error!(#msg);
    };
  }
}

/// A hidden helper of a constructor: a conversion, an initialiser path, a field's default, or the
/// builder that holds the constructor's `init(value = …)` expressions. It carries the
/// constructor's `const`, its existence `cfg`s and its whole where-clause, the inferred and
/// `cfg`-gated bounds of the sibling fields' defaults included.
struct CtorHelper<'a> {
  scope: &'a CtorScope<'a, 'a>,
  cfgs: &'a [TokenStream],
  name: &'a Ident,
  /// Attributes beyond the ones every helper carries.
  attrs: TokenStream,
  generics: TokenStream,
  params: TokenStream,
  ret_ty: TokenStream,
  body: TokenStream,
}

fn emit_ctor_helper(
  spec: &CtorHelper<'_>,
  out: &mut Vec<TokenStream>,
  extra_impls: &mut Vec<TokenStream>,
) {
  let CtorHelper {
    scope,
    cfgs,
    name,
    attrs,
    generics,
    params,
    ret_ty,
    body,
  } = spec;
  let CtorScope {
    ctor_cx,
    constness,
    default_bounds,
    ctor_bounds,
    eval_attrs,
    inline,
    ..
  } = scope;
  let const_kw = constness.then(|| quote!(const));

  if !default_bounds.has_gated() {
    let mut predicates = default_bounds.unconditional().to_vec();
    for bound in *ctor_bounds {
      push_unique_tokens(&mut predicates, bound.clone());
    }
    let where_clause = (!predicates.is_empty()).then(|| quote!(where #(#predicates),*));
    out.push(quote! {
      #(#cfgs)*
      #inline
      #attrs
      #(#eval_attrs)*
      #const_kw fn #name #generics (#params) -> #ret_ty #where_clause {
        #body
      }
    });
  } else if default_bounds.uses_direct_branches() {
    for (branch_cfg, mut predicates) in default_bounds.direct_branches() {
      for bound in *ctor_bounds {
        push_unique_tokens(&mut predicates, bound.clone());
      }
      let where_clause = (!predicates.is_empty()).then(|| quote!(where #(#predicates),*));
      out.push(quote! {
        #(#cfgs)*
        #branch_cfg
        #inline
        #attrs
        #(#eval_attrs)*
        #const_kw fn #name #generics (#params) -> #ret_ty #where_clause {
          #body
        }
      });
    }
  } else {
    let mut outer_cfgs = ctor_cx.item_cfgs.to_vec();
    outer_cfgs.extend(cfgs.iter().cloned());
    let fn_head = quote! {
      #inline
      #attrs
      #(#eval_attrs)*
      #const_kw fn #name #generics (#params) -> #ret_ty
    };
    let fn_body = quote!({ #body });
    extra_impls.push(default_bounds.macro_chain_method(ChainMethod {
      item_cfgs: &outer_cfgs,
      crate_path: ctor_cx.model.crate_path(),
      generics: ctor_cx.model.generics(),
      ident: ctor_cx.target_ident,
      impl_attrs: TokenStream::new(),
      base_preds: ctor_bounds,
      fn_head,
      fn_body,
    }));
  }
}

/// One parameter of a constructor as Rust's lifetime elision reads it: a field's, with the field's
/// existence `cfg`s, or an extra argument's.
struct ParamElision<'a> {
  field_idx: Option<usize>,
  binding: Ident,
  cfgs: &'a [TokenStream],
  preds: &'a [TokenStream],
  elision: Elision,
  witness_ty: Option<Type>,
  uses_witness_fn: bool,
}

/// Whether `ty` is a top-level `impl Trait` (through invisible groups and parentheses), which
/// contributes no lifetime to Rust's return-type elision.
fn is_top_impl_trait(ty: &Type) -> bool {
  match ty {
    Type::Group(group) => is_top_impl_trait(&group.elem),
    Type::Paren(paren) => is_top_impl_trait(&paren.elem),
    Type::ImplTrait(_) => true,
    _ => false,
  }
}

/// Whether `*const ty` needs parentheses around `ty` to avoid ambiguity (`*const (dyn A + B)`).
fn needs_ptr_parens(ty: &Type) -> bool {
  match ty {
    Type::Group(group) => needs_ptr_parens(&group.elem),
    Type::TraitObject(obj) => obj.bounds.len() > 1 || obj.bounds.trailing_punct(),
    Type::ImplTrait(imp) => imp.bounds.len() > 1 || imp.bounds.trailing_punct(),
    _ => false,
  }
}

/// The signatures of the helper that converts the parameter of the field at `field_idx` and
/// returns the constructor's error, `Result<T, E>`.
///
/// Rust fills an elided lifetime of `E` in the constructor's signature from its parameters: from
/// the one parameter with a lifetime, when that parameter has exactly one. The helper takes the
/// field's parameter only, so it spells the lifetime the constructor resolves: a named one as it
/// is, and an elided one of another parameter, which the helper's value cannot borrow from, as a
/// lifetime of the helper's own, which each call fills. When `cfg`-gated parameters make the
/// resolved lifetime depend on the configuration, the helper is written once per configuration. A
/// lifetime that the field's own parameter gives, or that no parameter can give, is left to the
/// helper's own elision, which then reads as the constructor's does.
fn error_sigs(
  ctor_cx: &CtorCx<'_>,
  ctor_cfgs: &[TokenStream],
  cx: &FieldCx<'_>,
  field_idx: usize,
  elisions: &[ParamElision<'_>],
  err_ty: &Type,
) -> Vec<HelperSig> {
  let ty = cx.ty();
  let ret = |err_ty: &Type| quote!(::core::result::Result<#ty, #err_ty>);
  let spelled = |lifetime: Option<&Lifetime>, cfg: Option<TokenStream>| match lifetime {
    Some(lifetime) => HelperSig {
      cfg,
      generics: TokenStream::new(),
      ret_ty: ret(&fill_elided(err_ty, lifetime)),
    },
    None => {
      let own = Lifetime::new("'__vitrina", Span::call_site());
      HelperSig {
        cfg,
        generics: quote!(<#own>),
        ret_ty: ret(&fill_elided(err_ty, &own)),
      }
    }
  };
  let as_written = || HelperSig::plain(ret(err_ty));

  let own_gives = elisions
    .iter()
    .any(|param| param.field_idx == Some(field_idx) && !param.elision.is_empty());
  if Elision::of(err_ty).elided == 0 || own_gives {
    return as_written();
  }

  // Each other parameter with a lifetime, with the condition under which it exists where the
  // helper does: `None` when it exists wherever the helper does.
  let always: Vec<String> = ctor_cx
    .item_cfgs
    .iter()
    .chain(ctor_cfgs)
    .chain(cx.cfgs())
    .map(ToString::to_string)
    .collect();
  let bearing: Vec<(Option<TokenStream>, &Elision)> = elisions
    .iter()
    .filter(|param| param.field_idx != Some(field_idx) && !param.elision.is_empty())
    .map(|param| {
      let gates: Vec<TokenStream> = param
        .cfgs
        .iter()
        .zip(param.preds)
        .filter(|(cfg, _)| !always.contains(&cfg.to_string()))
        .map(|(_, pred)| pred.clone())
        .collect();
      let presence = (!gates.is_empty()).then(|| cfg_all(gates));
      (presence, &param.elision)
    })
    .collect();

  let unconditional: Vec<&Elision> = bearing
    .iter()
    .filter(|(presence, _)| presence.is_none())
    .map(|(_, elision)| *elision)
    .collect();
  match unconditional.as_slice() {
    [] => {}
    // The one parameter with a lifetime wherever the helper exists; with a gated one beside it,
    // the constructor's own elision fails.
    [elision] => {
      return match elision.single() {
        Some(Single::Named(lifetime)) => vec![spelled(Some(lifetime), None)],
        Some(Single::Elided) => vec![spelled(None, None)],
        None => as_written(),
      };
    }
    // Two parameters with a lifetime: the constructor's own elision fails.
    _ => return as_written(),
  }

  // Every parameter with a lifetime is `cfg`-gated, and resolves the lifetime in the
  // configurations where it is the only one.
  let mut resolved: Vec<Option<&Lifetime>> = Vec::new();
  for (_, elision) in &bearing {
    match elision.single() {
      Some(Single::Named(lifetime)) => resolved.push(Some(lifetime)),
      Some(Single::Elided) => resolved.push(None),
      None => {}
    }
  }
  let Some(first) = resolved.first().copied() else {
    return as_written();
  };
  let own_may_hide = elisions.iter().any(|param| {
    param.field_idx == Some(field_idx)
      && param.elision.is_empty()
      && param
        .witness_ty
        .as_ref()
        .is_some_and(|wty| may_hide_lifetime(wty, ctor_cx.model.generics()))
  });
  let same = |a: Option<&Lifetime>, b: Option<&Lifetime>| match (a, b) {
    (Some(a), Some(b)) => same_lifetime(a, b),
    (a, b) => a.is_none() && b.is_none(),
  };
  if !own_may_hide
    && resolved.len() == bearing.len()
    && resolved.iter().all(|other| same(*other, first))
  {
    return vec![spelled(first, None)];
  }

  let presences: Vec<&TokenStream> = bearing
    .iter()
    .filter_map(|(presence, _)| presence.as_ref())
    .collect();
  let mut sigs = Vec::new();
  let mut conds = Vec::new();
  for (index, (_, elision)) in bearing.iter().enumerate() {
    let lifetime = match elision.single() {
      Some(Single::Named(lifetime)) => Some(lifetime),
      Some(Single::Elided) => None,
      None => continue,
    };
    let rest: Vec<TokenStream> = presences
      .iter()
      .enumerate()
      .filter(|(other, _)| *other != index)
      .map(|(_, presence)| (*presence).clone())
      .collect();
    let mut terms = vec![presences[index].clone()];
    if !rest.is_empty() {
      let others = cfg_any(rest);
      terms.push(quote!(not(#others)));
    }
    let cond = cfg_all(terms);
    sigs.push(spelled(lifetime, Some(cond.clone())));
    conds.push(cond);
  }
  // Where no parameter resolves it, the constructor's own elision fails.
  let resolved = cfg_any(conds);
  sigs.push(HelperSig {
    cfg: Some(quote!(not(#resolved))),
    generics: TokenStream::new(),
    ret_ty: ret(err_ty),
  });
  sigs
}
