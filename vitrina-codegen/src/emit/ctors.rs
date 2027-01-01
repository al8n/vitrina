//! Emission of `new`, `try_new` and named constructors.
//!
//! Parameters keep the fields' declaration order, followed by the constructor's `args(...)`. A
//! field's parameter is named after the field, so the signature reads as a hand-written one would.
//! An `option`-shaped field parameter takes the whole `Option<T>`. A `#[cfg]`-gated field
//! carries its `#[cfg]` onto both its parameter and its struct-literal initialiser, and any
//! `where` predicate it implies is gated by the same condition.
//!
//! # Where the user's expressions run
//!
//! Ordinary constructors evaluate user expressions in hidden `__vitrina_ctor_*` helpers. The
//! helpers isolate field parameter names and carry the constructor's where-clause, `track_caller`
//! and lint attributes under the same `cfg_attr`s:
//!
//! - a conversion function, `fn = f`, in a helper that takes the parameter as `__vitrina_value`;
//! - an initialiser path, `init = p`, and a field's default value or path, in a helper with no
//!   parameter at all, so an extra argument cannot shadow the path either;
//! - every `init(value = …)` of a constructor in one builder, `__vitrina_ctor_<n>`, which takes
//!   the field parameters under reserved names and the extra arguments under their own, so that an
//!   initialiser sees the extra arguments, with field parameters under reserved names. The
//!   arguments move into it once, and its initialisers run in declaration order. The constructor
//!   is then a call of the builder.
//!
//! An input containing a type macro or an anonymous type nested in a path stays in the public
//! constructor. A local macro preserves expression hygiene without repeating that input type. A
//! default value still runs in its own helper to keep its `return` local to that value.

mod inline;
mod inputs;

use proc_macro2::{Ident, Span, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::Type;

use self::{
  inline::{InlineCtor, InlineInput},
  inputs::{Inputs, Strategy, missing_ordinary_presence},
};
use super::{
  ChainMethod, ConditionalBounds, FieldCx, ImplItem, Presence, cfg_any, cfg_call_arg,
  emit_impl_item, evaluation_attrs, existence_cfgs, impl_lints, input_sized_bounds_of, is_builtin,
  lifetimes::{Elision, Single, fill_elided, holds_type_macro},
  method::{Method, Receiver},
  names::{Registry, explicit_method_ident, unraw},
  options, predicate_subject, presence, push_unique_tokens, starts_with_attr,
};

use crate::{
  EntrySite, ModelError, NameCollision, Rule, Site,
  model::{
    Conversion, CtorModel, CtorRole, DefaultSource, FieldIdent, Init, StructModel, StructShape,
    is_bare_param, mentions_generic,
    merge::{is_parameter, role_for},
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
  for arg in ctor.args() {
    bounds.push(&[], input_sized_bounds_of(arg.ty(), model.generics()));
  }
  for cx in fields {
    bounds.push(cx.raw_preds(), cx.sized_bounds());
    bounds.push(cx.raw_preds(), cx.field_bounds());
    let field = cx.field;
    let role = role_for(field, ctor.name());
    // A conversion's input moves in by value too.
    if is_parameter(field, role) {
      if let Some(Conversion::Fn(fn_conv)) = role.map(CtorRole::conversion) {
        if let Some(input) = fn_conv.ty() {
          bounds.push(
            cx.raw_preds(),
            input_sized_bounds_of(input, model.generics()),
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
      let subject = predicate_subject(cx.ty());
      bounds.push(cx.raw_preds(), [quote!(#subject: ::core::default::Default)]);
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
  /// Emits a helper of the field at `field_idx` that evaluates `body` and returns its name.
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
    ret_ty: TokenStream,
    body: TokenStream,
    alternate: Option<HelperAlternate>,
  ) -> Ident {
    let mut cfgs = self.ctor_cfgs.to_vec();
    cfgs.extend(cx.cfgs().iter().cloned());
    let name = names.fresh_hidden(
      &format!("__vitrina_ctor_{}_{field_idx}", self.ctor_index),
      cx.site(),
      &cfgs,
    );
    let alternate = alternate.map(|alternate| {
      let predicate = &alternate.predicate;
      let mut alternate_cfgs = cfgs.clone();
      alternate_cfgs.push(quote!(#[cfg(#predicate)]));
      cfgs.push(quote!(#[cfg(not(#predicate))]));
      (alternate, alternate_cfgs, attrs.clone(), body.clone())
    });
    emit_ctor_helper(
      &CtorHelper {
        scope: self,
        cfgs: &cfgs,
        name: &name,
        attrs,
        params,
        ret_ty,
        body,
      },
      out,
      extra_impls,
    );
    if let Some((alternate, cfgs, attrs, body)) = alternate {
      emit_ctor_helper(
        &CtorHelper {
          scope: self,
          cfgs: &cfgs,
          name: &name,
          attrs,
          params: alternate.params,
          ret_ty: alternate.ret_ty,
          body,
        },
        out,
        extra_impls,
      );
    }
    name
  }
}

struct HelperAlternate {
  predicate: TokenStream,
  params: TokenStream,
  ret_ty: TokenStream,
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
  let ctor_name = explicit_method_ident(ctor.name());
  let ctor_cfgs = existence_cfgs(&[common.attrs()]);
  names.take(&ctor_name, ctor_site.clone(), &ctor_cfgs)?;
  let ctor_bounds: Vec<TokenStream> = common
    .bounds()
    .iter()
    .map(ToTokens::to_token_stream)
    .collect();
  let default_bounds = ctor_field_bounds(model, fields, ctor, constness)?;
  let param_names = param_names(ctor_cx, ctor_index, ctor, &ctor_cfgs, extra_impls)?;
  let inputs = Inputs::new(model, fields, ctor, &param_names)?;
  let strategy = inputs.strategy;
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

  let inline = strategy == Strategy::Inline;
  let builds_in_helper = strategy == Strategy::Builder;
  let mut inline_ctor = InlineCtor::default();

  let error_for_helpers = ctor.error().filter(|ty| {
    !model.generics().params.is_empty()
      && ((!is_bare_param(ty, model.generics()) && mentions_generic(ty, model.generics()))
        || holds_type_macro(ty))
  });
  let error_needs_witnesses =
    error_for_helpers.is_some_and(|ty| Elision::of(ty).elided > 0 || holds_type_macro(ty));
  let resolved_error = error_for_helpers
    .filter(|ty| Elision::of(ty).elided > 0)
    .map(|ty| resolve_named_ctor_err(ctor_cx, &ctor_cfgs, &inputs, ty));
  let error_for_helpers = resolved_error.as_ref().or(error_for_helpers);
  let skipped = if inline {
    inputs.skipped_presence()
  } else {
    Presence::Never
  };
  let ordinary = inputs.ordinary_presence();
  let input_error =
    error_for_helpers.filter(|ty| Elision::of(ty).elided > 0 || holds_type_macro(ty));
  let input_presence = if input_error.is_some() {
    missing_ordinary_presence(skipped, ordinary)
  } else {
    Presence::Never
  };
  let helper_error = if matches!(input_presence, Presence::Always) {
    None
  } else {
    error_for_helpers
  };
  let helper_ret = |ty: &Type| match helper_error {
    Some(err_ty) => {
      let c = model.crate_path();
      quote!(#c::__private::ValueWithError<#ty, #err_ty>)
    }
    None => quote!(#ty),
  };

  let mut params = Vec::new();
  let mut builder_params = Vec::new();
  let mut builder_args = Vec::new();
  for input in &inputs.list {
    let cfgs = input.cfgs;
    let name = &input.name;
    let binding = &input.binding;
    let ty = &input.param_ty;
    params.push(quote!(#(#cfgs)* #name: #ty));
    if inline {
      inline_ctor.inputs.push(InlineInput {
        binding: binding.clone(),
        source: name.clone(),
        cfgs: cfgs.to_vec(),
      });
    }
    if builds_in_helper {
      builder_params.push(quote!(#(#cfgs)* #binding: #ty));
      builder_args.push(quote!(#(#cfgs)* #name));
    }
  }
  let mut field_inits = Vec::new();
  let mut build_fn_params = Vec::new();
  let mut build_fn_fields = Vec::new();
  let mut build_call_args = Vec::new();
  let mut needs_build_helper = false;
  let mut used_witnesses: Vec<(usize, usize)> = Vec::new();

  for (field_idx, cx) in fields.iter().enumerate() {
    let field = cx.field;
    let cfgs = cx.cfgs();
    let ty = cx.ty();
    let role = inputs.roles[field_idx];

    let mut own_field_shorthand = false;
    let init_expr = if let Some(input) = inputs.field(field_idx) {
      let binding = &input.binding;
      let conversion = input.conversion;
      let param_ty = &input.param_ty;
      match conversion {
        Conversion::None => {
          own_field_shorthand = !builds_in_helper
            && !inline
            && field.rename().is_none()
            && matches!(field.ident(), FieldIdent::Named(name) if name == binding);
          quote!(#binding)
        }
        Conversion::Into => quote!(::core::convert::Into::into(#binding)),
        Conversion::Fn(fn_conv) => {
          let func = fn_conv.func();
          let c = model.crate_path();
          if inline {
            let call = inline_ctor.callee(func.inline_callee_tokens(), ty, cfgs);
            let invoke = if !constness && func.is_closure() {
              quote_spanned!(func.span() => #c::__private::apply(#call!(), #binding))
            } else if func.plain_path().is_some() {
              quote!(#call!()(#binding))
            } else {
              quote_spanned!(func.span() => #call!()(#binding))
            };
            if fn_conv.fallible() {
              if ctor.error().is_none() {
                return Err(ModelError::new(cx.site(), Rule::TryOutsideTryNew));
              }
              if constness {
                quote!({
                  let __vitrina_value: #call!(ty) = match #invoke {
                    ::core::result::Result::Ok(__vitrina_value) => __vitrina_value,
                    ::core::result::Result::Err(__vitrina_err) => {
                      return ::core::result::Result::Err(__vitrina_err);
                    }
                  };
                  __vitrina_value
                })
              } else {
                quote!({
                  let __vitrina_value: #call!(ty) = #invoke?;
                  __vitrina_value
                })
              }
            } else {
              quote!({
                let __vitrina_value: #call!(ty) = #invoke;
                __vitrina_value
              })
            }
          } else if fn_conv.fallible() {
            // `check` refuses a fallible conversion that reaches an infallible constructor.
            match ctor.error() {
              None => return Err(ModelError::new(cx.site(), Rule::TryOutsideTryNew)),
              Some(err_ty) => {
                // A `const` constructor cannot call `From::from`, so its conversion must return the
                // constructor's error exactly. Its `Ok(…)` coerces the value to the field type. At
                // runtime the typed local performs that coercion before the callable is dropped.
                let call = func.emit_call(c, quote!(__vitrina_value), constness);
                let body = if constness {
                  quote! {
                    let __vitrina_value = match #call {
                      ::core::result::Result::Ok(__vitrina_value) => __vitrina_value,
                      ::core::result::Result::Err(__vitrina_err) => {
                        return ::core::result::Result::Err(__vitrina_err);
                      }
                    };
                    ::core::result::Result::Ok(__vitrina_value)
                  }
                } else {
                  quote! {
                    let __vitrina_value: #ty = #call?;
                    ::core::result::Result::Ok(__vitrina_value)
                  }
                };
                let err_has_macro = holds_type_macro(err_ty);
                let needs_witnesses = (Elision::of(err_ty).elided > 0 || err_has_macro)
                  && inputs.needs_elision_witnesses(field_idx);
                let witnesses = inputs.witnesses(field_idx, needs_witnesses, &mut used_witnesses);
                let mut h_params = vec![quote!(__vitrina_value: #param_ty)];
                h_params.extend(witnesses.params);
                let mut c_args = vec![quote!(#binding)];
                c_args.extend(witnesses.args);
                let helper_attrs = if h_params.len() > 7 {
                  quote!(#[allow(clippy::too_many_arguments)])
                } else {
                  TokenStream::new()
                };
                let h_err = if needs_witnesses && Elision::of(err_ty).elided > 0 {
                  resolve_named_ctor_err(ctor_cx, &ctor_cfgs, &inputs, err_ty)
                } else {
                  err_ty.clone()
                };
                let helper_params = quote!(#(#h_params),*);
                let call_args = quote!(#(#c_args),*);
                let helper = scope.isolate(
                  names,
                  out,
                  extra_impls,
                  field_idx,
                  cx,
                  helper_attrs,
                  helper_params,
                  quote!(::core::result::Result<#ty, #h_err>),
                  body,
                  None,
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
            let witnesses = inputs.witnesses(field_idx, error_needs_witnesses, &mut used_witnesses);
            let mut h_params = vec![quote!(__vitrina_value: #param_ty)];
            h_params.extend(witnesses.params);
            let mut c_args = vec![quote!(#binding)];
            c_args.extend(witnesses.args);
            let helper = scope.isolate(
              names,
              out,
              extra_impls,
              field_idx,
              cx,
              if h_params.len() > 7 {
                quote!(#[allow(clippy::too_many_arguments)])
              } else {
                TokenStream::new()
              },
              quote!(#(#h_params),*),
              helper_ret(ty),
              func.emit_call(c, quote!(__vitrina_value), constness),
              None,
            );
            quote!(Self::#helper(#(#c_args),*))
          }
        }
        Conversion::TryInto(_) => unreachable!("refused above"),
      }
    } else {
      let (init, runs_user_expr, own_lints) = match role.and_then(CtorRole::init) {
        Some(Init::Path(path)) if inline => {
          let call = inline_ctor.callee(quote!(#path), ty, cfgs);
          (
            quote!({ let __vitrina_value: #call!(ty) = #call!()(); __vitrina_value }),
            false,
            TokenStream::new(),
          )
        }
        Some(Init::Path(path)) => (quote!(#path()), true, TokenStream::new()),
        // Written into the builder, where the extra arguments are in scope.
        Some(Init::Value(expr)) => (quote!(#expr), false, TokenStream::new()),
        None => match field.default() {
          Some(default) => {
            let init = options::default_init(cx, default, constness)?;
            if inline && init.runs_user_expr && matches!(default.source(), DefaultSource::Path(_)) {
              let own_lints = init.source_lints();
              let call = inline_ctor.callee(init.expr, ty, cfgs);
              (
                quote!({ #own_lints let __vitrina_value: #call!(ty) = #call!(); __vitrina_value }),
                false,
                TokenStream::new(),
              )
            } else if init.runs_user_expr {
              let own_lints = init.source_lints();
              (init.body, true, own_lints)
            } else {
              (init.expr, false, TokenStream::new())
            }
          }
          None => (
            quote!(::core::default::Default::default()),
            false,
            TokenStream::new(),
          ),
        },
      };
      if runs_user_expr {
        let witnesses = inputs.witnesses(field_idx, error_needs_witnesses, &mut used_witnesses);
        let mut h_params = witnesses.params;
        let mut c_args = witnesses.args;
        let mut alternate = None;
        if let Some(err_ty) = input_error {
          let target = if needs_ptr_parens(err_ty) {
            quote!((#err_ty))
          } else {
            quote!(#err_ty)
          };
          let witness = quote!(_: ::core::marker::PhantomData<*const #target>);
          match &input_presence {
            Presence::Always => {
              h_params.push(witness);
              c_args.push(quote!(::core::marker::PhantomData));
            }
            Presence::Under(conditions) => {
              let predicate = cfg_any(conditions.clone());
              let mut params = h_params.clone();
              params.push(witness);
              c_args.push(quote!(
                #[cfg(#predicate)]
                ::core::marker::PhantomData
              ));
              alternate = Some(HelperAlternate {
                predicate,
                params: quote!(#(#params),*),
                ret_ty: quote!(#ty),
              });
            }
            Presence::Never => {}
          }
        }
        let count = h_params.len() + usize::from(alternate.is_some());
        let many_params = (count > 7).then(|| quote!(#[allow(clippy::too_many_arguments)]));
        let helper = scope.isolate(
          names,
          out,
          extra_impls,
          field_idx,
          cx,
          quote!(#many_params #own_lints),
          quote!(#(#h_params),*),
          helper_ret(ty),
          init,
          alternate,
        );
        quote!(Self::#helper(#(#c_args),*))
      } else {
        init
      }
    };

    match model.shape() {
      StructShape::Named => {
        let FieldIdent::Named(field_name) = field.ident() else {
          continue;
        };
        let field_dep_allow = cx.access_dep_allow();
        // Passing attributed initializers as arguments keeps their temporaries alive while later
        // initializers run.
        if matches!(role.and_then(CtorRole::init), Some(Init::Value(_)))
          && (field_dep_allow.is_some() || starts_with_attr(&init_expr))
        {
          needs_build_helper = true;
        }
        let build_param = Ident::new(&format!("__vitrina_f{field_idx}"), Span::call_site());
        build_fn_params.push(quote!(#(#cfgs)* #build_param: #ty));
        build_fn_fields.push(quote!(#(#cfgs)* #field_dep_allow #field_name: #build_param));
        build_call_args.push(cfg_call_arg(cfgs, init_expr.clone()));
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
        field_inits.push(cfg_call_arg(cfgs, init_expr));
      }
      StructShape::Unit => {}
    }
  }

  let construct = match model.shape() {
    StructShape::Named if needs_build_helper => {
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

  let witness_lets = inputs.witness_lets(model.crate_path(), &used_witnesses);

  let (ret_ty, built) = match ctor.error() {
    Some(err_ty) => {
      let ok_expr = quote!(::core::result::Result::Ok(#construct));
      (quote!(::core::result::Result<Self, #err_ty>), ok_expr)
    }
    None => (quote!(Self), construct),
  };
  let built = if witness_lets.is_empty() {
    built
  } else {
    quote! {
      #(#witness_lets)*
      #built
    }
  };

  let mut inline_definition = None;
  let body = if inline {
    let (definition, call) = inline_ctor.emit(&built);
    inline_definition = Some(definition);
    call
  } else if builds_in_helper {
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

  let mut attrs: Vec<TokenStream> = Vec::new();
  if params.len() > 7 {
    attrs.push(quote!(#[allow(clippy::too_many_arguments)]));
  }
  attrs.extend(common.attrs().iter().map(ToTokens::to_token_stream));

  let vis = common.vis().or(model.method_vis()).unwrap_or(model.vis());
  let params_tokens = quote!(#(#params),*);
  let mut inline_methods = Vec::new();
  let mut inline_impls = Vec::new();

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
      name: ctor_name.clone(),
      generics: TokenStream::new(),
      receiver: Receiver::None,
      params: params_tokens,
      ret,
      predicates,
      body,
    };
    if inline {
      inline_methods.push(method.into_token_stream());
    } else {
      out.push(method.into_token_stream());
    }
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
        name: ctor_name.clone(),
        generics: TokenStream::new(),
        receiver: Receiver::None,
        params: params_tokens.clone(),
        ret: ret.clone(),
        predicates,
        body: body.clone(),
      };
      if inline {
        inline_methods.push(method.into_token_stream());
      } else {
        out.push(method.into_token_stream());
      }
    }
  } else {
    let doc_attrs = super::method::doc_attrs(&docs);
    let const_kw = constness.then(|| quote!(const));
    let name = &ctor_name;
    let fn_head = quote! {
      #doc_attrs
      #(#attrs)*
      #vis #const_kw fn #name (#params_tokens) #ret
    };
    let fn_body = quote!({ #body });
    let mut outer_cfgs = item_cfgs.to_vec();
    outer_cfgs.extend(ctor_cfgs.iter().cloned());
    let generated = default_bounds.macro_chain_method(ChainMethod {
      item_cfgs: &outer_cfgs,
      crate_path: model.crate_path(),
      generics: model.generics(),
      ident: target_ident,
      impl_attrs: impl_lints(model.item_attrs()),
      base_preds: &ctor_bounds,
      fn_head,
      fn_body,
    });
    if inline {
      inline_impls.push(generated);
    } else {
      extra_impls.push(generated);
    }
  }
  if let Some(definition) = inline_definition {
    let inherent = (!inline_methods.is_empty()).then(|| {
      emit_impl_item(ImplItem {
        outer_cfgs: item_cfgs,
        item_attrs: impl_lints(model.item_attrs()),
        crate_path: model.crate_path(),
        generics: model.generics(),
        extra_impl_lt: None,
        trait_prefix: TokenStream::new(),
        ident: target_ident,
        body: quote!({ #(#inline_methods)* }),
      })
    });
    extra_impls.push(quote! {
      #(#item_cfgs)*
      #(#ctor_cfgs)*
      const _: () = {
        #definition
        #inherent
        #(#inline_impls)*
      };
    });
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
      let ctor_name = explicit_method_ident(ctor.name());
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
    let arg_ident = explicit_method_ident(arg.name());
    check(&arg_ident, args_site.clone(), &[])?;
  }
  Ok(names)
}

/// The name of a field's constructor parameter: its `rename` or its own name, preserving raw
/// identifiers (`r#type`, `r#gen`) and appending `_` to any non-raw edition 2024 keyword. A
/// newtype's field is `inner`.
fn param_ident(cx: &FieldCx<'_>) -> Result<Ident, ModelError> {
  match (cx.field.rename(), cx.field.ident()) {
    (Some(rename), _) => Ok(explicit_method_ident(rename)),
    (None, FieldIdent::Named(name)) => Ok(explicit_method_ident(name)),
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
      #const_kw fn #name (#params) -> #ret_ty #where_clause {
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
        #const_kw fn #name (#params) -> #ret_ty #where_clause {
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
      #const_kw fn #name (#params) -> #ret_ty
    };
    let fn_body = quote!({ #body });
    extra_impls.push(default_bounds.macro_chain_method(ChainMethod {
      item_cfgs: &outer_cfgs,
      crate_path: ctor_cx.model.crate_path(),
      generics: ctor_cx.model.generics(),
      ident: ctor_cx.target_ident,
      impl_attrs: impl_lints(ctor_cx.model.item_attrs()),
      base_preds: ctor_bounds,
      fn_head,
      fn_body,
    }));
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

/// Names an elided helper error lifetime when one unconditional input supplies a named lifetime.
fn resolve_named_ctor_err(
  ctor_cx: &CtorCx<'_>,
  ctor_cfgs: &[TokenStream],
  inputs: &Inputs<'_>,
  err_ty: &Type,
) -> Type {
  let bearing: Vec<_> = inputs
    .list
    .iter()
    .filter(|param| !param.elision.is_empty())
    .collect();
  let [only] = bearing.as_slice() else {
    return err_ty.clone();
  };
  let always_active = only.cfgs.iter().all(|c| {
    let key = c.to_string();
    ctor_cx.item_cfgs.iter().any(|ic| ic.to_string() == key)
      || ctor_cfgs.iter().any(|cc| cc.to_string() == key)
  });
  if !always_active {
    return err_ty.clone();
  }
  match only.elision.single() {
    Some(Single::Named(sole)) => fill_elided(err_ty, sole),
    _ => err_ty.clone(),
  }
}
