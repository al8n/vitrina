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
//! carries the constructor's whole where-clause:
//!
//! - a conversion function, `fn = f`, in a helper that takes the parameter as `__vitrina_value`;
//! - an initialiser path, `init = p`, and a field's default value or path, in a helper with no
//!   parameter at all, so an extra argument cannot shadow the path either;
//! - every `init(value = …)` of a constructor in one builder, `__vitrina_ctor_<n>`, which takes
//!   the field parameters under reserved names and the extra arguments under their own, so that an
//!   initialiser sees the arguments the design lets it use, and nothing named after a field. The
//!   arguments move into it once, and its initialisers run in declaration order. The constructor
//!   is then a call of the builder.

use proc_macro2::{Ident, TokenStream};
use quote::{ToTokens, quote};

use super::{
  ChainMethod, ConditionalBounds, FieldCx, deprecated_allow, existence_cfgs, has_deprecated_attr,
  method::{Method, Receiver},
  names::{Registry, method_ident, unraw},
  options, push_unique_tokens,
};
use crate::{
  EntrySite, ModelError, NameCollision, Rule, Site,
  model::{
    Conversion, CtorModel, CtorRole, FieldIdent, Init, StructModel, StructShape,
    merge::{is_parameter, role_for},
  },
};

/// Shared context for emitting constructors on `model`.
struct CtorCx<'a> {
  model: &'a StructModel,
  fields: &'a [FieldCx<'a>],
  item_cfgs: &'a [TokenStream],
  item_deprecated: bool,
  has_deprecated: bool,
}

/// Emits every constructor declared on `model`.
pub(super) fn emit(
  model: &StructModel,
  fields: &[FieldCx<'_>],
  item_cfgs: &[TokenStream],
  item_deprecated: bool,
  names: &mut Registry,
  out: &mut Vec<TokenStream>,
  extra_impls: &mut Vec<TokenStream>,
) -> Result<(), ModelError> {
  let cx = CtorCx {
    model,
    fields,
    item_cfgs,
    item_deprecated,
    has_deprecated: fields.iter().any(|cx| {
      has_deprecated_attr(cx.field.attrs())
        || cx.field.default().is_some_and(|default| {
          default
            .constant()
            .is_some_and(|c| has_deprecated_attr(c.common().attrs()))
            || default
              .func()
              .is_some_and(|f| has_deprecated_attr(f.common().attrs()))
        })
    }),
  };

  for (ctor_index, ctor) in model.ctors().iter().enumerate() {
    emit_one(&cx, ctor_index, ctor, names, out, extra_impls)?;
  }
  Ok(())
}

/// Collects the unconditional and `cfg`-gated `where` predicates that calling `ctor` requires
/// from its non-parameter fields (inferred `Default` bounds and explicit `default_x()` bounds).
pub(super) fn ctor_default_bounds(
  model: &StructModel,
  fields: &[FieldCx<'_>],
  ctor: &CtorModel,
  in_const: bool,
) -> Result<ConditionalBounds, ModelError> {
  let mut bounds = ConditionalBounds::default();
  for cx in fields {
    let field = cx.field;
    let role = role_for(field, ctor.name());
    if is_parameter(field, role) || role.and_then(CtorRole::init).is_some() {
      continue;
    }
    if let Some(default) = field.default() {
      let init = options::default_init(cx, default, in_const)?;
      init.push_bounds_into(&mut bounds, cx.raw_preds());
    } else if field.mentions_param(model.generics()) {
      let ty = cx.ty();
      bounds.push(cx.raw_preds(), [quote!(#ty: ::core::default::Default)]);
    }
  }
  Ok(bounds)
}

/// What every hidden helper of one constructor shares: its `const`, its existence `cfg`s and its
/// whole where-clause.
struct CtorScope<'a, 'b> {
  ctor_cx: &'a CtorCx<'b>,
  ctor_index: usize,
  constness: bool,
  ctor_cfgs: &'a [TokenStream],
  default_bounds: &'a ConditionalBounds,
  ctor_bounds: &'a [TokenStream],
}

impl CtorScope<'_, '_> {
  /// Emits a helper of the field at `field_idx` that evaluates `body`, a user expression, and
  /// returns the helper's name.
  #[allow(clippy::too_many_arguments)]
  fn isolate(
    &self,
    names: &mut Registry,
    out: &mut Vec<TokenStream>,
    extra_impls: &mut Vec<TokenStream>,
    field_idx: usize,
    cx: &FieldCx<'_>,
    params: TokenStream,
    ret_ty: TokenStream,
    body: TokenStream,
  ) -> Ident {
    let mut cfgs = self.ctor_cfgs.to_vec();
    cfgs.extend(cx.cfgs().iter().cloned());
    let name = names.fresh_hidden(
      &format!("__vitrina_ctor_{}_{field_idx}", self.ctor_index),
      cx.site(),
      &cfgs,
    );
    emit_ctor_helper(
      &CtorHelper {
        scope: self,
        cfgs: &cfgs,
        name: &name,
        attrs: TokenStream::new(),
        params,
        ret_ty,
        body,
      },
      out,
      extra_impls,
    );
    name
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
    item_deprecated,
    has_deprecated,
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
  let default_bounds = ctor_default_bounds(model, fields, ctor, constness)?;
  let param_names = param_names(ctor_cx, ctor_index, ctor, &ctor_cfgs, extra_impls)?;
  let scope = CtorScope {
    ctor_cx,
    ctor_index,
    constness,
    ctor_cfgs: &ctor_cfgs,
    default_bounds: &default_bounds,
    ctor_bounds: &ctor_bounds,
  };

  // `init(value = …)` may use the extra arguments, so the constructor's initialisers run in one
  // builder that holds the arguments and no parameter named after a field.
  let builds_in_helper = fields.iter().any(|cx| {
    matches!(
      role_for(cx.field, ctor.name()).and_then(CtorRole::init),
      Some(Init::Value(_))
    )
  });

  let mut params = Vec::new();
  let mut builder_params = Vec::new();
  let mut builder_args = Vec::new();
  let mut field_inits = Vec::new();

  for (field_idx, cx) in fields.iter().enumerate() {
    let field = cx.field;
    let cfgs = cx.cfgs();
    let ty = cx.ty();
    let role = role_for(field, ctor.name());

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
        Conversion::None => quote!(#binding),
        Conversion::Into => {
          if constness {
            let ctor_name = ctor.name();
            extra_impls.push(guard(
              item_cfgs,
              &ctor_cfgs,
              cfgs,
              &format!("`into` conversion cannot be used in `const` constructor `{ctor_name}`"),
            ));
          }
          quote!(::core::convert::Into::into(#binding))
        }
        Conversion::Fn(fn_conv) => {
          let func = fn_conv.func();
          if fn_conv.fallible() {
            match ctor.error() {
              None => {
                let ctor_name = ctor.name();
                extra_impls.push(guard(
                  item_cfgs,
                  &ctor_cfgs,
                  cfgs,
                  &format!(
                    "fallible conversion cannot be used in infallible constructor `{ctor_name}`"
                  ),
                ));
                quote!(::core::unreachable!())
              }
              Some(err_ty) => {
                // A `const` constructor cannot call `From::from`, so its conversion must return the
                // constructor's error exactly (§9 rule 5).
                let body = if constness {
                  quote!(#func(__vitrina_value))
                } else {
                  quote! {
                    ::core::result::Result::map_err(#func(__vitrina_value), ::core::convert::From::from)
                  }
                };
                let helper = scope.isolate(
                  names,
                  out,
                  extra_impls,
                  field_idx,
                  cx,
                  quote!(__vitrina_value: #param_ty),
                  quote!(::core::result::Result<#ty, #err_ty>),
                  body,
                );
                if constness {
                  quote! {
                    match Self::#helper(#binding) {
                      #[allow(unused_mut)]
                      ::core::result::Result::Ok(mut __vitrina_value) => __vitrina_value,
                      #[allow(unused_mut)]
                      ::core::result::Result::Err(mut __vitrina_err) => {
                        return ::core::result::Result::Err(__vitrina_err);
                      }
                    }
                  }
                } else {
                  quote!(Self::#helper(#binding)?)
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
              quote!(__vitrina_value: #param_ty),
              quote!(#ty),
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
            quote!(#ty),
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
          quote!(#ty),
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
        // `name: name` is `clippy::redundant_field_names`; the shorthand says the same.
        if init_expr.to_string() == unraw(field_name) {
          field_inits.push(quote!(#(#cfgs)* #field_name));
        } else {
          field_inits.push(quote!(#(#cfgs)* #field_name: #init_expr));
        }
      }
      StructShape::Tuple => {
        field_inits.push(quote!(#(#cfgs)* #init_expr));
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
    StructShape::Named => quote!(Self { #(#field_inits,)* }),
    StructShape::Tuple => quote!(Self(#(#field_inits,)*)),
    StructShape::Unit => quote!(Self),
  };

  let (ret_ty, built) = match ctor.error() {
    Some(err_ty) => (
      quote!(::core::result::Result<Self, #err_ty>),
      quote!(::core::result::Result::Ok(#construct)),
    ),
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

  let mut attrs = Vec::new();
  if has_deprecated {
    attrs.push(quote!(#[allow(deprecated)]));
  }
  attrs.extend(common.attrs().iter().map(ToTokens::to_token_stream));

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
    let dep_allow = deprecated_allow(item_deprecated);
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
      generics: model.generics(),
      ident: model.ident(),
      impl_attrs: quote!(#dep_allow),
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
      let param = method_ident(cx.stem()?, cx.span());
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
    ..
  } = scope;
  let const_kw = constness.then(|| quote!(const));
  let dep_allow = deprecated_allow(ctor_cx.has_deprecated);

  if !default_bounds.has_gated() {
    let mut predicates = default_bounds.unconditional().to_vec();
    for bound in *ctor_bounds {
      push_unique_tokens(&mut predicates, bound.clone());
    }
    let where_clause = (!predicates.is_empty()).then(|| quote!(where #(#predicates),*));
    out.push(quote! {
      #(#cfgs)*
      #[inline(always)]
      #[allow(dead_code)]
      #attrs
      #dep_allow
      #const_kw fn #name(#params) -> #ret_ty #where_clause {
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
        #[inline(always)]
        #[allow(dead_code)]
        #attrs
        #dep_allow
        #const_kw fn #name(#params) -> #ret_ty #where_clause {
          #body
        }
      });
    }
  } else {
    let mut outer_cfgs = ctor_cx.item_cfgs.to_vec();
    outer_cfgs.extend(cfgs.iter().cloned());
    let item_dep_allow = deprecated_allow(ctor_cx.item_deprecated);
    let fn_head = quote! {
      #[inline(always)]
      #[allow(dead_code)]
      #attrs
      #dep_allow
      #const_kw fn #name(#params) -> #ret_ty
    };
    let fn_body = quote!({ #body });
    extra_impls.push(default_bounds.macro_chain_method(ChainMethod {
      item_cfgs: &outer_cfgs,
      generics: ctor_cx.model.generics(),
      ident: ctor_cx.model.ident(),
      impl_attrs: quote!(#item_dep_allow),
      base_preds: ctor_bounds,
      fn_head,
      fn_body,
    }));
  }
}
