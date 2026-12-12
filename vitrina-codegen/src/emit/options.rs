//! Options-pattern helpers: the `default_<field>()` function and `DEFAULT_<FIELD>` constant
//! generated from a field's `FieldDefault` (§12, F13).
//!
//! When either is generated, constructors and `Default` reference it instead of repeating the
//! default expression, keeping one source of truth across `new` and `Default`, which a user's
//! `#[serde(default = …)]` or `#[arg(default_value_t = …)]` can name too (§23).

use proc_macro2::{Ident, TokenStream};
use quote::{ToTokens, quote};
use syn::Visibility;

use super::{
  ConditionalBounds, FieldCx, ImplItem, combined_cfgs, emit_impl_item, existence_predicates,
  gated_deprecation_allow, inherited_deprecation,
  method::{Method, Receiver, doc_attrs, method_docs},
  names::{Registry, default_const_name, default_fn_name, method_ident},
  push_unique_tokens,
};
use crate::{
  ModelError,
  model::{
    DefaultConstSpec, DefaultFnSpec, DefaultSource, DefaultSources, FieldDefault, StructModel,
  },
};

impl StructModel {
  /// The sources vitrina generates for the default of the field at `index`: its function and its
  /// constant, named as the emitters name them, a `rename`, a custom `name` and a newtype's
  /// `inner` included. `None` for a field with no default, or with none of the two, or one whose
  /// names vitrina cannot form (a field of a tuple struct with several fields and no `rename`).
  pub fn default_sources(&self, index: usize) -> Option<DefaultSources> {
    let field = self.fields().get(index)?;
    let default = field.default()?;
    let stem = super::stem(field, self.shape(), self.fields().len());
    let named = |name: Option<&Ident>, default_name: fn(&str) -> String| match name {
      Some(name) => Some(name.clone()),
      None => stem
        .as_deref()
        .map(|stem| method_ident(&default_name(stem), proc_macro2::Span::call_site())),
    };
    let function = default
      .func()
      .and_then(|spec| named(spec.common().name(), default_fn_name))
      .map(|name| quote!(Self::#name));
    let constant = default
      .constant()
      .and_then(|spec| named(spec.common().name(), default_const_name))
      .map(|name| quote!(Self::#name));
    (function.is_some() || constant.is_some()).then(|| DefaultSources::new(function, constant))
  }
}

/// Emits a field's generated default constant and default function, if its `FieldDefault` asks for
/// either.
pub(super) fn emit(
  model: &StructModel,
  cx: &FieldCx<'_>,
  item_cfgs: &[TokenStream],
  target_ident: &Ident,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  extra_impls: &mut Vec<TokenStream>,
) -> Result<(), ModelError> {
  let Some(default) = cx.field.default() else {
    return Ok(());
  };

  let ty = cx.ty();
  let label = cx.stem.as_deref().unwrap_or("this field");

  let const_info = if let Some(spec) = default.constant() {
    let name = const_name(cx, spec)?;
    let reg_cfgs = combined_cfgs(cx.cfgs(), spec.common().attrs());
    names.take(&name, cx.site(), &reg_cfgs)?;
    let common = spec.common();
    let cfgs = cx.cfgs();
    let docs = doc_attrs(&method_docs(
      cx.field.docs(),
      common,
      format!("The default value of `{label}`."),
    ));
    let mut attrs = inherited_deprecation(cx.field.attrs(), common.attrs());
    attrs.extend(common.attrs().iter().map(ToTokens::to_token_stream));
    let vis = common.vis().unwrap_or(cx.item.vis);
    let value = source_expr(default.source());
    if let Some(sized_bound) = cx.sized_bound() {
      // An associated constant takes no `where` clause of its own on Rust 1.87, and its type must
      // be `Sized` (E0277): isolate it in an inherent impl that carries the field's `Sized` bound,
      // keeping the item's main inherent impl available to unsized instances.
      let mut generics = model.generics().clone();
      let bound_key = sized_bound.to_string();
      let clause = generics.make_where_clause();
      if !clause
        .predicates
        .iter()
        .any(|existing| existing.to_token_stream().to_string() == bound_key)
      {
        clause.predicates.push(syn::parse_quote!(#sized_bound));
      }
      let mut outer_cfgs = item_cfgs.to_vec();
      for cfg in &reg_cfgs {
        push_unique_tokens(&mut outer_cfgs, cfg.clone());
      }
      // The item's generics may relax `?Sized` on the parameter this impl bounds `Sized`.
      extra_impls.push(emit_impl_item(ImplItem {
        outer_cfgs: &outer_cfgs,
        item_attrs: quote!(#[allow(clippy::needless_maybe_sized)]),
        crate_path: model.crate_path(),
        generics: &generics,
        extra_impl_lt: None,
        trait_prefix: TokenStream::new(),
        ident: target_ident,
        body: quote! {
          {
            #docs
            #(#attrs)*
            #vis const #name: #ty = #value;
          }
        },
      }));
    } else {
      out.push(quote! {
        #(#cfgs)*
        #docs
        #(#attrs)*
        #vis const #name: #ty = #value;
      });
    }
    Some((
      name,
      combine_preds(&existence_predicates(&[common.attrs()])),
    ))
  } else {
    None
  };

  if let Some(spec) = default.func() {
    let name = fn_name(cx, spec)?;
    let reg_cfgs = combined_cfgs(cx.cfgs(), spec.common().attrs());
    names.take(&name, cx.site(), &reg_cfgs)?;
    let common = spec.common();
    // F13: the default function is private by default; `vis = …` overrides it.
    let private = Visibility::Inherited;
    let vis = common.vis().unwrap_or(&private);
    let const_ref_allow = default.constant().and_then(|c| {
      gated_deprecation_allow(&[
        (&[cx.field.cfgs(), cx.field.attrs()], cx.field.attrs()),
        (
          &[cx.field.cfgs(), cx.field.attrs(), c.common().attrs()],
          c.common().attrs(),
        ),
      ])
    });
    let docs = method_docs(
      cx.field.docs(),
      common,
      format!("Returns the default value of `{label}`."),
    );
    let constness = common.constness().unwrap_or(false);
    let explicit_bounds: Vec<TokenStream> = common
      .bounds()
      .iter()
      .map(ToTokens::to_token_stream)
      .collect();
    let needs_default_bound = matches!(default.source(), DefaultSource::Default)
      && cx.field.mentions_generic(cx.item.generics);

    let emit_fn = |extra_cfg: Option<TokenStream>, use_const: Option<&Ident>| {
      let mut cfgs = cx.cfgs().to_vec();
      if let Some(cfg) = extra_cfg {
        cfgs.push(cfg);
      }
      let mut attrs = inherited_deprecation(cx.field.attrs(), common.attrs());
      attrs.extend(common.attrs().iter().map(ToTokens::to_token_stream));

      let mut predicates: Vec<TokenStream> = cx.sized_bound().into_iter().collect();
      let body = match use_const {
        Some(const_ident) => match &const_ref_allow {
          Some(allow) => quote!({ #allow Self::#const_ident }),
          None => quote!(Self::#const_ident),
        },
        None => {
          if needs_default_bound {
            predicates.push(quote!(#ty: ::core::default::Default));
          }
          source_expr(default.source())
        }
      };
      predicates.extend(explicit_bounds.iter().cloned());

      Method {
        cfgs: &cfgs,
        docs: docs.clone(),
        attrs,
        vis,
        constness,
        name: name.clone(),
        generics: TokenStream::new(),
        receiver: Receiver::None,
        params: TokenStream::new(),
        ret: quote!(-> #ty),
        predicates,
        body,
      }
      .into_token_stream()
    };

    match &const_info {
      Some((c_name, None)) => out.push(emit_fn(None, Some(c_name))),
      Some((c_name, Some(c_pred))) => {
        out.push(emit_fn(Some(quote!(#[cfg(#c_pred)])), Some(c_name)));
        out.push(emit_fn(Some(quote!(#[cfg(not(#c_pred))])), None));
      }
      None => out.push(emit_fn(None, None)),
    }
  }

  Ok(())
}

/// The expression and required `where`-clause bounds for initialising a field from `FieldDefault`.
pub(super) struct DefaultInit {
  /// The initialiser expression (`Self::DEFAULT_X`, `Self::default_x()`, the raw source, or a
  /// `#[cfg]`-dispatched `match ()` selecting among cfg-gated helpers and the fallback source), as
  /// it is written after a field's colon: the attributed `match ()` sits in a block there.
  pub expr: TokenStream,
  /// The same, as the body of a function: the attributed `match ()` needs no block of its own.
  pub body: TokenStream,
  /// `(extra_preds, bounds)` pairs to attach to `ConditionalBounds` under
  /// `[field_preds..., extra_preds...]`.
  gated_bounds: Vec<(Vec<TokenStream>, Vec<TokenStream>)>,
  /// Whether `expr` evaluates the user's own expression, a `DefaultSource::Path` or
  /// `DefaultSource::Value`, which then runs in a hidden helper of its own: never in a scope that
  /// holds a constructor's parameters, and with a `return` that leaves the helper only.
  pub runs_user_expr: bool,
}

impl DefaultInit {
  /// Records all bounds required by this initialiser into `target`, gated by `field_preds` and
  /// any helper-level `cfg` predicates.
  pub(super) fn push_bounds_into(
    &self,
    target: &mut ConditionalBounds,
    field_preds: &[TokenStream],
  ) {
    for (extra, bounds) in &self.gated_bounds {
      if extra.is_empty() {
        target.push(field_preds, bounds.iter().cloned());
      } else {
        let mut combined = field_preds.to_vec();
        combined.extend(extra.iter().cloned());
        target.push(&combined, bounds.iter().cloned());
      }
    }
  }
}

/// Returns the expression and required `where` predicates for initialising a field from `default`
/// inside a constructor or `Default::default()` (F13).
///
/// When a `default(const)` or `default(fn)` sub-entry carries its own `#[cfg]` predicates, emits
/// a `#[cfg]`-selected dispatch so the helper and its bounds apply whenever enabled and the raw
/// fallback source (with its needed bounds) runs whenever disabled.
pub(super) fn default_init(
  cx: &FieldCx<'_>,
  default: &FieldDefault,
  in_const: bool,
) -> Result<DefaultInit, ModelError> {
  let ty = cx.ty();
  let mentions_generic = cx.field.mentions_generic(cx.item.generics);
  let raw_needs_default = matches!(default.source(), DefaultSource::Default) && mentions_generic;
  let raw_is_user_expr = !matches!(default.source(), DefaultSource::Default);
  let raw_expr = source_expr(default.source());
  let default_pred = || quote!(#ty: ::core::default::Default);

  let const_info = match default.constant() {
    Some(spec) => {
      let name = const_name(cx, spec)?;
      let call = match gated_deprecation_allow(&[
        (&[cx.field.cfgs(), cx.field.attrs()], cx.field.attrs()),
        (
          &[cx.field.cfgs(), cx.field.attrs(), spec.common().attrs()],
          spec.common().attrs(),
        ),
      ]) {
        Some(allow) => quote!({ #allow Self::#name }),
        None => quote!(Self::#name),
      };
      Some((
        call,
        combine_preds(&existence_predicates(&[spec.common().attrs()])),
      ))
    }
    None => None,
  };
  let func_info = match default.func() {
    Some(spec) => {
      let explicit: Vec<TokenStream> = spec
        .common()
        .bounds()
        .iter()
        .map(ToTokens::to_token_stream)
        .collect();
      let name = fn_name(cx, spec)?;
      let call = match gated_deprecation_allow(&[
        (&[cx.field.cfgs(), cx.field.attrs()], cx.field.attrs()),
        (
          &[cx.field.cfgs(), cx.field.attrs(), spec.common().attrs()],
          spec.common().attrs(),
        ),
      ]) {
        Some(allow) => quote!({ #allow Self::#name() }),
        None => quote!(Self::#name()),
      };
      Some((
        call,
        combine_preds(&existence_predicates(&[spec.common().attrs()])),
        explicit,
      ))
    }
    None => None,
  };

  // Fast path: unconditional primary helper (no extra cfg on the chosen helper).
  if in_const {
    if let Some((c_call, None)) = &const_info {
      return Ok(DefaultInit {
        expr: c_call.clone(),
        body: c_call.clone(),
        gated_bounds: Vec::new(),
        runs_user_expr: false,
      });
    }
    if const_info.is_none() {
      if let Some((f_call, None, f_bounds)) = &func_info {
        let mut bounds = Vec::new();
        if raw_needs_default {
          bounds.push(default_pred());
        }
        bounds.extend(f_bounds.iter().cloned());
        return Ok(DefaultInit {
          expr: f_call.clone(),
          body: f_call.clone(),
          gated_bounds: if bounds.is_empty() {
            Vec::new()
          } else {
            vec![(Vec::new(), bounds)]
          },
          runs_user_expr: false,
        });
      }
    }
  } else if let Some((f_call, None, f_bounds)) = &func_info {
    let mut gated_bounds = Vec::new();
    if !f_bounds.is_empty() {
      gated_bounds.push((Vec::new(), f_bounds.clone()));
    }
    if raw_needs_default {
      match &const_info {
        None => gated_bounds.push((Vec::new(), vec![default_pred()])),
        Some((_, Some(c_pred))) => {
          gated_bounds.push((vec![quote!(not(#c_pred))], vec![default_pred()]));
        }
        Some((_, None)) => {}
      }
    }
    return Ok(DefaultInit {
      expr: f_call.clone(),
      body: f_call.clone(),
      gated_bounds,
      runs_user_expr: false,
    });
  } else if func_info.is_none() {
    if let Some((c_call, None)) = &const_info {
      return Ok(DefaultInit {
        expr: c_call.clone(),
        body: c_call.clone(),
        gated_bounds: Vec::new(),
        runs_user_expr: false,
      });
    }
  }

  // No helpers configured at all: direct source expression.
  if const_info.is_none() && func_info.is_none() {
    let gated_bounds = if raw_needs_default {
      vec![(Vec::new(), vec![default_pred()])]
    } else {
      Vec::new()
    };
    return Ok(DefaultInit {
      expr: raw_expr.clone(),
      body: raw_expr,
      gated_bounds,
      runs_user_expr: raw_is_user_expr,
    });
  }

  // General path: at least one helper is cfg-gated. Enumerate the mutually-exclusive truth
  // assignments of up to two distinct helper predicates (`const_pred`, `func_pred`).
  let mut preds: Vec<TokenStream> = Vec::new();
  let c_idx = match &const_info {
    Some((_, Some(p))) => {
      preds.push(p.clone());
      Some(0usize)
    }
    _ => None,
  };
  let f_idx = match &func_info {
    Some((_, Some(p), _)) => {
      let key = p.to_string();
      match preds
        .iter()
        .position(|existing| existing.to_string() == key)
      {
        Some(idx) => Some(idx),
        None => {
          preds.push(p.clone());
          Some(preds.len() - 1)
        }
      }
    }
    _ => None,
  };

  let mut arms = Vec::with_capacity(1usize << preds.len());
  let mut used_raw = false;

  for mask in 0usize..(1usize << preds.len()) {
    let const_on = match (&const_info, c_idx) {
      (None, _) => false,
      (Some(_), None) => true,
      (Some(_), Some(idx)) => (mask & (1usize << idx)) != 0,
    };
    let fn_on = match (&func_info, f_idx) {
      (None, _) => false,
      (Some(_), None) => true,
      (Some(_), Some(idx)) => (mask & (1usize << idx)) != 0,
    };
    let mut terms = Vec::with_capacity(preds.len());
    for (bit, pred) in preds.iter().enumerate() {
      if (mask & (1usize << bit)) != 0 {
        terms.push(pred.clone());
      } else {
        terms.push(quote!(not(#pred)));
      }
    }
    let branch_pred = if terms.len() == 1 {
      terms.pop().expect("non-empty")
    } else {
      quote!(all(#(#terms),*))
    };

    let arm_expr = if (in_const && const_on) || (!in_const && !fn_on && const_on) {
      const_info.as_ref().expect("const_on").0.clone()
    } else if fn_on {
      func_info.as_ref().expect("fn_on").0.clone()
    } else {
      used_raw = true;
      raw_expr.clone()
    };

    arms.push(quote! {
      #[cfg(#branch_pred)]
      () => #arm_expr,
    });
  }

  // Record minimal gated bounds:
  // - `raw_needs_default` applies whenever `DEFAULT_X` is absent (`!const_on`).
  // - `f_explicit` applies ONLY in configurations that actually call `Self::default_x()`
  //   (`!const_on && fn_on` in `const` context; `fn_on` in runtime context), never on raw
  //   fallbacks where `default_x()` is disabled.
  let mut gated_bounds = Vec::new();
  if raw_needs_default {
    match &const_info {
      None => gated_bounds.push((Vec::new(), vec![default_pred()])),
      Some((_, Some(c_pred))) => {
        gated_bounds.push((vec![quote!(not(#c_pred))], vec![default_pred()]));
      }
      Some((_, None)) => {}
    }
  }
  if let Some((_, f_pred_opt, f_explicit)) = &func_info {
    if !f_explicit.is_empty() {
      if in_const {
        match (&const_info, f_pred_opt) {
          (None, Some(f_pred)) => {
            gated_bounds.push((vec![f_pred.clone()], f_explicit.clone()));
          }
          (None, None) => {
            gated_bounds.push((Vec::new(), f_explicit.clone()));
          }
          (Some((_, Some(c_pred))), None) => {
            gated_bounds.push((vec![quote!(not(#c_pred))], f_explicit.clone()));
          }
          (Some((_, Some(c_pred))), Some(f_pred)) => {
            if c_pred.to_string() != f_pred.to_string() {
              gated_bounds.push((
                vec![quote!(not(#c_pred)), f_pred.clone()],
                f_explicit.clone(),
              ));
            }
          }
          (Some((_, None)), _) => {}
        }
      } else {
        match f_pred_opt {
          Some(f_pred) => gated_bounds.push((vec![f_pred.clone()], f_explicit.clone())),
          None => gated_bounds.push((Vec::new(), f_explicit.clone())),
        }
      }
    }
  }

  let body = quote! {
    #[allow(clippy::match_single_binding)]
    match () {
      #(#arms)*
    }
  };
  Ok(DefaultInit {
    expr: quote!({ #body }),
    body,
    gated_bounds,
    runs_user_expr: used_raw && raw_is_user_expr,
  })
}

fn combine_preds(preds: &[TokenStream]) -> Option<TokenStream> {
  match preds.len() {
    0 => None,
    1 => Some(preds[0].clone()),
    _ => Some(quote!(all(#(#preds),*))),
  }
}

/// Evaluates `source` directly as an expression.
pub(super) fn source_expr(source: &DefaultSource) -> TokenStream {
  match source {
    DefaultSource::Default => quote!(::core::default::Default::default()),
    DefaultSource::Path(path) => quote!(#path()),
    DefaultSource::Value(expr) => quote!(#expr),
  }
}

fn fn_name(cx: &FieldCx<'_>, spec: &DefaultFnSpec) -> Result<Ident, ModelError> {
  match spec.common().name() {
    Some(name) => Ok(name.clone()),
    None => Ok(method_ident(&default_fn_name(cx.stem()?), cx.span())),
  }
}

fn const_name(cx: &FieldCx<'_>, spec: &DefaultConstSpec) -> Result<Ident, ModelError> {
  match spec.common().name() {
    Some(name) => Ok(name.clone()),
    None => Ok(method_ident(&default_const_name(cx.stem()?), cx.span())),
  }
}
