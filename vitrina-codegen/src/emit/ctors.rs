//! Constructors: `new`, `try_new` and named constructors (§9, F18, F23, §21.1).
//!
//! Parameters keep the fields' declaration order, followed by the constructor's `args(...)`.
//! An `option`-shaped field parameter takes the whole `Option<T>` (§21.1). A `#[cfg]`-gated field
//! carries its `#[cfg]` onto both its parameter and its struct-literal initialiser (F23), and any
//! `where` predicate it implies is gated by the same condition.

use proc_macro2::{Group, Ident, TokenStream, TokenTree};
use quote::{ToTokens, quote};
use syn::{
  Block, Expr, ExprPath, Item, Pat, PathArguments, Stmt, Token, UseTree, parse::Parser,
  punctuated::Punctuated,
};

use super::{
  ChainMethod, ConditionalBounds, FieldCx, deprecated_allow, existence_cfgs, fresh_param_ident,
  has_deprecated_attr,
  method::{Method, Receiver},
  names::{Registry, is_keyword, method_ident, unraw},
  options, push_unique_tokens, single_segment_ident,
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
  names.take(ctor.name(), ctor_site, &ctor_cfgs)?;
  let ctor_bounds: Vec<TokenStream> = common
    .bounds()
    .iter()
    .map(ToTokens::to_token_stream)
    .collect();
  let mut params = Vec::new();
  let mut field_inits = Vec::new();
  let default_bounds = ctor_default_bounds(model, fields, ctor, constness)?;

  // Single-segment callee paths referenced directly in this constructor body must not be shadowed
  // by generated parameter identifiers.
  let avoid_paths: Vec<&ExprPath> = fields
    .iter()
    .filter_map(|cx| {
      let role = role_for(cx.field, ctor.name());
      if is_parameter(cx.field, role) {
        match role?.conversion() {
          Conversion::Fn(fn_conv) => Some(fn_conv.func()),
          _ => None,
        }
      } else if let Some(Init::Path(path)) = role.and_then(CtorRole::init) {
        Some(path)
      } else {
        None
      }
    })
    .collect();

  // Check logical parameter-name collisions under the conjunction of the item, constructor, and
  // parameter `#[cfg]` gates, while binding every signature parameter to a reserved `__vitrina_*`
  // identifier so module constants or unit structs cannot trigger E0530/E0005.
  let mut used_param_idents: Vec<String> = Vec::new();
  let mut seen_logical_params: Vec<(String, Site, Vec<TokenStream>)> = Vec::new();
  let mut check_logical_param = |ident: &Ident,
                                 raw_name: &str,
                                 site: Site,
                                 own_cfgs: &[TokenStream]|
   -> Result<(), ModelError> {
    let always_active_in_ctor = |cfgs: &[TokenStream]| {
      cfgs.is_empty()
        || cfgs.iter().all(|c| {
          let key = c.to_string();
          item_cfgs.iter().any(|ic| ic.to_string() == key)
            || ctor_cfgs.iter().any(|cc| cc.to_string() == key)
        })
    };
    let cur_always_active = always_active_in_ctor(own_cfgs);
    for (prev_name, prev_site, prev_cfgs) in &seen_logical_params {
      if prev_name != raw_name {
        continue;
      }
      if cur_always_active && always_active_in_ctor(prev_cfgs) {
        return Err(ModelError::new(
          site,
          Rule::NameCollision(NameCollision::new(ident.clone(), prev_site.clone())),
        ));
      }
      let mut guard_cfgs = Vec::new();
      for cfg in item_cfgs
        .iter()
        .chain(ctor_cfgs.iter())
        .chain(prev_cfgs.iter())
        .chain(own_cfgs.iter())
      {
        push_unique_tokens(&mut guard_cfgs, cfg.clone());
      }
      let ctor_name = ctor.name();
      let msg = format!("duplicate constructor parameter `{raw_name}` in `{ctor_name}`");
      extra_impls.push(quote! {
        #(#guard_cfgs)*
        const _: () = {
          ::core::compile_error!(#msg);
        };
      });
    }
    seen_logical_params.push((raw_name.to_owned(), site, own_cfgs.to_vec()));
    Ok(())
  };

  let mut resolved_params: Vec<Option<Ident>> = Vec::with_capacity(fields.len());
  for cx in fields {
    let role = role_for(cx.field, ctor.name());
    if !is_parameter(cx.field, role) {
      resolved_params.push(None);
      continue;
    }
    let base_param = method_ident(cx.stem()?, cx.span());
    let raw_name = unraw(&base_param);
    check_logical_param(&base_param, &raw_name, cx.site(), cx.cfgs())?;
    let reserved = Ident::new(&format!("__vitrina_{raw_name}"), cx.span());
    let param = fresh_param_ident(&reserved, &avoid_paths, &used_param_idents);
    used_param_idents.push(unraw(&param));
    resolved_params.push(Some(param));
  }
  let args_site = Site::item().with_entry(EntrySite::new("new", ctor_index).with_option("args"));
  let mut resolved_args: Vec<(Ident, &syn::Type)> = Vec::with_capacity(ctor.args().len());
  let mut arg_rewrites: Vec<(String, Ident)> = Vec::with_capacity(ctor.args().len());
  for arg in ctor.args() {
    let raw_name = unraw(arg.name());
    check_logical_param(arg.name(), &raw_name, args_site.clone(), &[])?;
    let reserved = Ident::new(&format!("__vitrina_arg_{raw_name}"), arg.name().span());
    let arg_param = fresh_param_ident(&reserved, &avoid_paths, &used_param_idents);
    used_param_idents.push(unraw(&arg_param));
    arg_rewrites.push((raw_name, arg_param.clone()));
    resolved_args.push((arg_param, arg.ty()));
  }
  let shadowed_by_param = |path: &ExprPath| -> bool { path_captures_any(path, &used_param_idents) };

  for (field_idx, cx) in fields.iter().enumerate() {
    let field = cx.field;
    let cfgs = cx.cfgs();
    let ty = cx.ty();
    let role = role_for(field, ctor.name());
    let helper_cfgs = || -> Vec<TokenStream> {
      let mut all = ctor_cfgs.clone();
      all.extend(cfgs.iter().cloned());
      all
    };

    let init_expr = if is_parameter(field, role) {
      let param = resolved_params[field_idx]
        .clone()
        .expect("parameter field has a resolved ident");
      let conversion = role.map(CtorRole::conversion).unwrap_or(&Conversion::None);
      match conversion {
        Conversion::None => {
          params.push(quote!(#(#cfgs)* #param: #ty));
          quote!(#param)
        }
        Conversion::Into => {
          params.push(quote!(#(#cfgs)* #param: impl ::core::convert::Into<#ty>));
          quote!(::core::convert::Into::<#ty>::into(#param))
        }
        Conversion::Fn(fn_conv) => {
          let param_ty = fn_conv
            .ty()
            .map(ToTokens::to_token_stream)
            .unwrap_or_else(|| quote!(#ty));
          params.push(quote!(#(#cfgs)* #param: #param_ty));
          let func = fn_conv.func();
          if shadowed_by_param(func) {
            let h_cfgs = helper_cfgs();
            let helper = names.fresh_hidden(
              &format!("__vitrina_ctor_{ctor_index}_{field_idx}"),
              cx.site(),
              &h_cfgs,
            );
            let arg_ident =
              fresh_param_ident(&Ident::new("__vitrina_arg", cx.span()), &[func], &[]);
            if fn_conv.fallible() {
              let err_ty = ctor
                .error()
                .ok_or_else(|| ModelError::new(cx.site(), Rule::TryWithoutError))?;
              let h_body = if constness {
                quote!(#func(#arg_ident))
              } else {
                quote!(::core::result::Result::map_err(#func(#arg_ident), ::core::convert::From::from))
              };
              emit_ctor_helper(
                &CtorHelper {
                  ctor_cx,
                  cfgs: &h_cfgs,
                  constness,
                  name: &helper,
                  params: quote!(#arg_ident: #param_ty),
                  ret_ty: quote!(::core::result::Result<#ty, #err_ty>),
                  default_bounds: &default_bounds,
                  ctor_bounds: &ctor_bounds,
                  body: h_body,
                },
                out,
                extra_impls,
              );
              if constness {
                quote! {
                  match Self::#helper(#param) {
                    #[allow(unused_mut)]
                    ::core::result::Result::Ok(mut __vitrina_value) => __vitrina_value,
                    #[allow(unused_mut)]
                    ::core::result::Result::Err(mut __vitrina_err) => {
                      return ::core::result::Result::Err(__vitrina_err);
                    }
                  }
                }
              } else {
                quote!(Self::#helper(#param)?)
              }
            } else {
              emit_ctor_helper(
                &CtorHelper {
                  ctor_cx,
                  cfgs: &h_cfgs,
                  constness,
                  name: &helper,
                  params: quote!(#arg_ident: #param_ty),
                  ret_ty: quote!(#ty),
                  default_bounds: &default_bounds,
                  ctor_bounds: &ctor_bounds,
                  body: quote!(#func(#arg_ident)),
                },
                out,
                extra_impls,
              );
              quote!(Self::#helper(#param))
            }
          } else if fn_conv.fallible() {
            if constness {
              quote! {
                match #func(#param) {
                  #[allow(unused_mut)]
                  ::core::result::Result::Ok(mut __vitrina_value) => __vitrina_value,
                  #[allow(unused_mut)]
                  ::core::result::Result::Err(mut __vitrina_err) => {
                    return ::core::result::Result::Err(__vitrina_err);
                  }
                }
              }
            } else {
              quote!(#func(#param)?)
            }
          } else {
            quote!(#func(#param))
          }
        }
        Conversion::TryInto(_) => {
          return Err(ModelError::new(cx.site(), Rule::TryIntoInCtorRole));
        }
      }
    } else if let Some(init) = role.and_then(CtorRole::init) {
      match init {
        Init::Path(path) if shadowed_by_param(path) => {
          let h_cfgs = helper_cfgs();
          let helper = names.fresh_hidden(
            &format!("__vitrina_ctor_{ctor_index}_{field_idx}"),
            cx.site(),
            &h_cfgs,
          );
          emit_ctor_helper(
            &CtorHelper {
              ctor_cx,
              cfgs: &h_cfgs,
              constness,
              name: &helper,
              params: TokenStream::new(),
              ret_ty: quote!(#ty),
              default_bounds: &default_bounds,
              ctor_bounds: &ctor_bounds,
              body: quote!(#path()),
            },
            out,
            extra_impls,
          );
          quote!(Self::#helper())
        }
        Init::Path(path) => quote!(#path()),
        Init::Value(expr) => rewrite_arg_refs(expr, &arg_rewrites),
      }
    } else if let Some(default) = field.default() {
      let init = options::default_init(cx, default, constness)?;
      if init.needs_param_isolation {
        let h_cfgs = helper_cfgs();
        let helper = names.fresh_hidden(
          &format!("__vitrina_ctor_{ctor_index}_{field_idx}"),
          cx.site(),
          &h_cfgs,
        );
        emit_ctor_helper(
          &CtorHelper {
            ctor_cx,
            cfgs: &h_cfgs,
            constness,
            name: &helper,
            params: TokenStream::new(),
            ret_ty: quote!(#ty),
            default_bounds: &default_bounds,
            ctor_bounds: &ctor_bounds,
            body: init.expr,
          },
          out,
          extra_impls,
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
        field_inits.push(quote!(#(#cfgs)* #field_name: #init_expr));
      }
      StructShape::Tuple => {
        field_inits.push(quote!(#(#cfgs)* #init_expr));
      }
      StructShape::Unit => {}
    }
  }

  for (arg_param, ty) in resolved_args {
    params.push(quote!(#arg_param: #ty));
  }

  let construct = match model.shape() {
    StructShape::Named => quote!(Self { #(#field_inits,)* }),
    StructShape::Tuple => quote!(Self(#(#field_inits,)*)),
    StructShape::Unit => quote!(Self),
  };

  let (ret, body) = match ctor.error() {
    Some(err_ty) => (
      quote!(-> ::core::result::Result<Self, #err_ty>),
      quote!(::core::result::Result::Ok(#construct)),
    ),
    None => (quote!(-> Self), construct),
  };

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

/// Rewrites references to explicit constructor `args(...)` in an `init(value = …)` expression to
/// their reserved `__vitrina_arg_*` parameter identifiers, respecting lexical shadowing and
/// leaving const contexts, field/method names, qualified paths, and nested items untouched.
fn rewrite_arg_refs(expr: &Expr, arg_rewrites: &[(String, Ident)]) -> TokenStream {
  if arg_rewrites.is_empty() {
    return quote!(#expr);
  }
  let mut rewritten = expr.clone();
  rewrite_expr(&mut rewritten, arg_rewrites);
  quote!(#rewritten)
}

fn filter_active(active: &[(String, Ident)], shadowed: &[String]) -> Vec<(String, Ident)> {
  if shadowed.is_empty() {
    return active.to_vec();
  }
  active
    .iter()
    .filter(|(name, _)| !shadowed.iter().any(|s| s == name))
    .cloned()
    .collect()
}

fn is_bare_ident_expr(expr: &Expr) -> bool {
  matches!(
    expr,
    Expr::Path(ep)
      if ep.qself.is_none()
        && ep.path.leading_colon.is_none()
        && ep.path.segments.len() == 1
        && matches!(ep.path.segments[0].arguments, PathArguments::None)
  )
}

fn rewrite_expr(expr: &mut Expr, active: &[(String, Ident)]) -> bool {
  if active.is_empty() {
    return false;
  }
  match expr {
    Expr::Array(e) => {
      let mut changed = false;
      for elem in &mut e.elems {
        changed |= rewrite_expr(elem, active);
      }
      changed
    }
    Expr::Assign(e) => {
      let left = rewrite_expr(&mut e.left, active);
      let right = rewrite_expr(&mut e.right, active);
      left | right
    }
    Expr::Async(e) => rewrite_block(&mut e.block, active),
    Expr::Await(e) => rewrite_expr(&mut e.base, active),
    Expr::Binary(e) => {
      let left = rewrite_expr(&mut e.left, active);
      let right = rewrite_expr(&mut e.right, active);
      left | right
    }
    Expr::Block(e) => rewrite_block(&mut e.block, active),
    Expr::Break(e) => e
      .expr
      .as_deref_mut()
      .is_some_and(|inner| rewrite_expr(inner, active)),
    Expr::Call(e) => {
      let mut changed = rewrite_expr(&mut e.func, active);
      for arg in &mut e.args {
        changed |= rewrite_expr(arg, active);
      }
      changed
    }
    Expr::Cast(e) => rewrite_expr(&mut e.expr, active),
    Expr::Closure(e) => {
      let mut shadowed = Vec::new();
      for input in &e.inputs {
        collect_pat_bindings(input, &mut shadowed);
      }
      let child = filter_active(active, &shadowed);
      rewrite_expr(&mut e.body, &child)
    }
    Expr::Const(_) | Expr::Continue(_) | Expr::Infer(_) | Expr::Lit(_) => false,
    Expr::Field(e) => rewrite_expr(&mut e.base, active),
    Expr::ForLoop(e) => {
      let mut changed = rewrite_expr(&mut e.expr, active);
      let mut shadowed = Vec::new();
      collect_pat_bindings(&e.pat, &mut shadowed);
      let child = filter_active(active, &shadowed);
      changed |= rewrite_block(&mut e.body, &child);
      changed
    }
    Expr::Group(e) => rewrite_expr(&mut e.expr, active),
    Expr::If(e) => {
      let (mut changed, then_active) = rewrite_cond(&mut e.cond, active);
      changed |= rewrite_block(&mut e.then_branch, &then_active);
      if let Some((_, else_expr)) = &mut e.else_branch {
        changed |= rewrite_expr(else_expr, active);
      }
      changed
    }
    Expr::Index(e) => {
      let base = rewrite_expr(&mut e.expr, active);
      let idx = rewrite_expr(&mut e.index, active);
      base | idx
    }
    Expr::Let(e) => rewrite_expr(&mut e.expr, active),
    Expr::Loop(e) => rewrite_block(&mut e.body, active),
    Expr::Macro(e) => rewrite_macro(&mut e.mac, active),
    Expr::Match(e) => {
      let mut changed = rewrite_expr(&mut e.expr, active);
      for arm in &mut e.arms {
        changed |= rewrite_match_arm(arm, active);
      }
      changed
    }
    Expr::MethodCall(e) => {
      let mut changed = rewrite_expr(&mut e.receiver, active);
      for arg in &mut e.args {
        changed |= rewrite_expr(arg, active);
      }
      changed
    }
    Expr::Paren(e) => rewrite_expr(&mut e.expr, active),
    Expr::Path(e) => {
      if e.qself.is_none()
        && e.path.leading_colon.is_none()
        && e.path.segments.len() == 1
        && matches!(e.path.segments[0].arguments, PathArguments::None)
      {
        let seg = &mut e.path.segments[0];
        let raw = unraw(&seg.ident);
        if let Some((_, replacement)) = active.iter().find(|(name, _)| *name == raw) {
          seg.ident = Ident::new(&replacement.to_string(), seg.ident.span());
          return true;
        }
      }
      false
    }
    Expr::Range(e) => {
      let mut changed = false;
      if let Some(start) = &mut e.start {
        changed |= rewrite_expr(start, active);
      }
      if let Some(end) = &mut e.end {
        changed |= rewrite_expr(end, active);
      }
      changed
    }
    Expr::RawAddr(e) => rewrite_expr(&mut e.expr, active),
    Expr::Reference(e) => rewrite_expr(&mut e.expr, active),
    Expr::Repeat(e) => rewrite_expr(&mut e.expr, active),
    Expr::Return(e) => e
      .expr
      .as_deref_mut()
      .is_some_and(|inner| rewrite_expr(inner, active)),
    Expr::Struct(e) => {
      let mut changed = false;
      for field in &mut e.fields {
        let was_shorthand = field.colon_token.is_none();
        let field_changed = rewrite_expr(&mut field.expr, active);
        if was_shorthand && field_changed {
          field.colon_token = Some(<Token![:]>::default());
        }
        changed |= field_changed;
      }
      if let Some(rest) = &mut e.rest {
        changed |= rewrite_expr(rest, active);
      }
      changed
    }
    Expr::Try(e) => rewrite_expr(&mut e.expr, active),
    Expr::TryBlock(e) => rewrite_block(&mut e.block, active),
    Expr::Tuple(e) => {
      let mut changed = false;
      for elem in &mut e.elems {
        changed |= rewrite_expr(elem, active);
      }
      changed
    }
    Expr::Unary(e) => rewrite_expr(&mut e.expr, active),
    Expr::Unsafe(e) => rewrite_block(&mut e.block, active),
    Expr::Verbatim(tokens) => {
      if tokens.is_empty() {
        return false;
      }
      let (rewritten, changed) = rewrite_macro_tokens(tokens.clone(), active);
      if changed {
        *tokens = rewritten;
      }
      changed
    }
    Expr::While(e) => {
      let (mut changed, body_active) = rewrite_cond(&mut e.cond, active);
      changed |= rewrite_block(&mut e.body, &body_active);
      changed
    }
    Expr::Yield(e) => e
      .expr
      .as_deref_mut()
      .is_some_and(|inner| rewrite_expr(inner, active)),
    _ => false,
  }
}

fn rewrite_cond(cond: &mut Expr, active: &[(String, Ident)]) -> (bool, Vec<(String, Ident)>) {
  match cond {
    Expr::Let(expr_let) => {
      let changed = rewrite_expr(&mut expr_let.expr, active);
      let mut shadowed = Vec::new();
      collect_pat_bindings(&expr_let.pat, &mut shadowed);
      (changed, filter_active(active, &shadowed))
    }
    Expr::Binary(bin) if matches!(bin.op, syn::BinOp::And(_)) => {
      let (left_changed, after_left) = rewrite_cond(&mut bin.left, active);
      let (right_changed, after_right) = rewrite_cond(&mut bin.right, &after_left);
      (left_changed | right_changed, after_right)
    }
    _ => (rewrite_expr(cond, active), active.to_vec()),
  }
}

fn rewrite_match_arm(arm: &mut syn::Arm, active: &[(String, Ident)]) -> bool {
  let mut shadowed = Vec::new();
  let mut changed = false;
  if let Pat::Guard(guarded) = &mut arm.pat {
    collect_pat_bindings(&guarded.pat, &mut shadowed);
    let child = filter_active(active, &shadowed);
    changed |= rewrite_expr(&mut guarded.guard, &child);
    changed |= rewrite_expr(&mut arm.body, &child);
  } else {
    collect_pat_bindings(&arm.pat, &mut shadowed);
    let child = filter_active(active, &shadowed);
    changed |= rewrite_expr(&mut arm.body, &child);
  }
  changed
}

fn rewrite_block(block: &mut Block, active: &[(String, Ident)]) -> bool {
  rewrite_stmts(&mut block.stmts, active)
}

fn rewrite_stmts(stmts: &mut [Stmt], active: &[(String, Ident)]) -> bool {
  if active.is_empty() {
    return false;
  }
  let mut item_shadowed = Vec::new();
  for stmt in stmts.iter() {
    if let Stmt::Item(item) = stmt {
      collect_item_value_bindings(item, &mut item_shadowed);
    }
  }
  let mut current = filter_active(active, &item_shadowed);
  let mut changed = false;
  for stmt in stmts {
    if current.is_empty() {
      break;
    }
    match stmt {
      Stmt::Local(local) => {
        if let Some(init) = &mut local.init {
          changed |= rewrite_expr(&mut init.expr, &current);
          if let Some((_, diverge)) = &mut init.diverge {
            changed |= rewrite_expr(diverge, &current);
          }
        }
        let mut local_shadowed = Vec::new();
        collect_pat_bindings(&local.pat, &mut local_shadowed);
        current = filter_active(&current, &local_shadowed);
      }
      Stmt::Item(_) => {}
      Stmt::Expr(expr, _) => {
        changed |= rewrite_expr(expr, &current);
      }
      Stmt::Macro(stmt_mac) => {
        changed |= rewrite_macro(&mut stmt_mac.mac, &current);
      }
    }
  }
  changed
}

fn parse_repeat_args(input: syn::parse::ParseStream<'_>) -> syn::Result<(Expr, Token![;], Expr)> {
  if input.peek(Token![let]) {
    return Err(input.error("let statement is not a repeat expression"));
  }
  let elem = input.parse()?;
  let semi = input.parse()?;
  let len = input.parse()?;
  Ok((elem, semi, len))
}

fn rewrite_macro(mac: &mut syn::Macro, active: &[(String, Ident)]) -> bool {
  if mac.tokens.is_empty() || active.is_empty() {
    return false;
  }
  if mac
    .path
    .segments
    .last()
    .is_some_and(|seg| unraw(&seg.ident) == "stringify")
  {
    return false;
  }
  if let Ok(mut args) = Punctuated::<Expr, Token![,]>::parse_terminated.parse2(mac.tokens.clone()) {
    let mut changed = false;
    for arg in &mut args {
      match arg {
        Expr::Assign(assign) if is_bare_ident_expr(&assign.left) => {
          changed |= rewrite_expr(&mut assign.right, active);
        }
        other => {
          changed |= rewrite_expr(other, active);
        }
      }
    }
    if changed {
      mac.tokens = args.into_token_stream();
    }
    return changed;
  }
  if let Ok((mut elem, semi, mut len)) = parse_repeat_args.parse2(mac.tokens.clone()) {
    let left = rewrite_expr(&mut elem, active);
    let right = rewrite_expr(&mut len, active);
    let changed = left | right;
    if changed {
      mac.tokens = quote!(#elem #semi #len);
    }
    return changed;
  }
  if let Ok(mut stmts) = Block::parse_within.parse2(mac.tokens.clone()) {
    let changed = rewrite_stmts(&mut stmts, active);
    if changed {
      mac.tokens = quote!(#(#stmts)*);
    }
    return changed;
  }
  let (rewritten, changed) = rewrite_macro_tokens(mac.tokens.clone(), active);
  if changed {
    mac.tokens = rewritten;
  }
  changed
}

fn is_punct(tt: &TokenTree, ch: char) -> bool {
  matches!(tt, TokenTree::Punct(p) if p.as_char() == ch)
}

fn rewrite_macro_tokens(tokens: TokenStream, active: &[(String, Ident)]) -> (TokenStream, bool) {
  let tts: Vec<TokenTree> = tokens.into_iter().collect();
  let mut out = Vec::with_capacity(tts.len());
  let mut changed = false;
  for i in 0..tts.len() {
    match &tts[i] {
      TokenTree::Group(group) => {
        let (inner, sub_changed) = rewrite_macro_tokens(group.stream(), active);
        if sub_changed {
          let mut rebuilt = Group::new(group.delimiter(), inner);
          rebuilt.set_span(group.span());
          out.push(TokenTree::Group(rebuilt));
          changed = true;
        } else {
          out.push(tts[i].clone());
        }
      }
      TokenTree::Ident(id) => {
        let printed = id.to_string();
        let raw = unraw(id);
        let replacement = (!is_keyword(&printed))
          .then(|| active.iter().find(|(name, _)| *name == raw))
          .flatten();
        if let Some((_, target)) = replacement {
          let prev_is_single_dot =
            i > 0 && is_punct(&tts[i - 1], '.') && !(i >= 2 && is_punct(&tts[i - 2], '.'));
          let prev_is_colon2 = i >= 2 && is_punct(&tts[i - 2], ':') && is_punct(&tts[i - 1], ':');
          let prev_is_quote_or_dollar =
            i > 0 && (is_punct(&tts[i - 1], '\'') || is_punct(&tts[i - 1], '$'));
          let prev_is_decl_kw = i > 0
            && matches!(
              &tts[i - 1],
              TokenTree::Ident(prev)
                if matches!(
                  prev.to_string().as_str(),
                  "fn" | "struct"
                    | "enum"
                    | "trait"
                    | "type"
                    | "mod"
                    | "const"
                    | "static"
                    | "let"
                    | "mut"
                    | "ref"
                )
            );
          let next_is_colon2 =
            i + 2 < tts.len() && is_punct(&tts[i + 1], ':') && is_punct(&tts[i + 2], ':');
          let next_is_macro_bang = i + 1 < tts.len()
            && is_punct(&tts[i + 1], '!')
            && !(i + 2 < tts.len() && is_punct(&tts[i + 2], '='));
          let next_is_single_colon =
            i + 1 < tts.len() && is_punct(&tts[i + 1], ':') && !next_is_colon2;
          let next_is_single_eq = i + 1 < tts.len()
            && is_punct(&tts[i + 1], '=')
            && !(i + 2 < tts.len() && (is_punct(&tts[i + 2], '=') || is_punct(&tts[i + 2], '>')));

          if !(prev_is_single_dot
            || prev_is_colon2
            || prev_is_quote_or_dollar
            || prev_is_decl_kw
            || next_is_colon2
            || next_is_macro_bang
            || next_is_single_colon
            || next_is_single_eq)
          {
            out.push(TokenTree::Ident(Ident::new(&target.to_string(), id.span())));
            changed = true;
            continue;
          }
        }
        out.push(tts[i].clone());
      }
      _ => out.push(tts[i].clone()),
    }
  }
  (out.into_iter().collect(), changed)
}

fn collect_pat_bindings(pat: &Pat, out: &mut Vec<String>) {
  match pat {
    Pat::Guard(g) => collect_pat_bindings(&g.pat, out),
    Pat::Ident(ident) => {
      out.push(unraw(&ident.ident));
      if let Some((_, sub)) = &ident.subpat {
        collect_pat_bindings(sub, out);
      }
    }
    Pat::Or(or) => {
      for case in &or.cases {
        collect_pat_bindings(case, out);
      }
    }
    Pat::Paren(p) => collect_pat_bindings(&p.pat, out),
    Pat::Reference(r) => collect_pat_bindings(&r.pat, out),
    Pat::Slice(s) => {
      for elem in &s.elems {
        collect_pat_bindings(elem, out);
      }
    }
    Pat::Struct(s) => {
      for field in &s.fields {
        collect_pat_bindings(&field.pat, out);
      }
    }
    Pat::Tuple(t) => {
      for elem in &t.elems {
        collect_pat_bindings(elem, out);
      }
    }
    Pat::TupleStruct(ts) => {
      for elem in &ts.elems {
        collect_pat_bindings(elem, out);
      }
    }
    Pat::Type(t) => collect_pat_bindings(&t.pat, out),
    _ => {}
  }
}

fn collect_item_value_bindings(item: &Item, out: &mut Vec<String>) {
  match item {
    Item::Const(item) => out.push(unraw(&item.ident)),
    Item::Fn(item) => out.push(unraw(&item.sig.ident)),
    Item::Static(item) => out.push(unraw(&item.ident)),
    Item::Struct(item) if !matches!(item.fields, syn::Fields::Named(_)) => {
      out.push(unraw(&item.ident));
    }
    Item::ForeignMod(item) => {
      for foreign in &item.items {
        match foreign {
          syn::ForeignItem::Fn(f) => out.push(unraw(&f.sig.ident)),
          syn::ForeignItem::Static(s) => out.push(unraw(&s.ident)),
          _ => {}
        }
      }
    }
    Item::Use(item) => collect_use_tree_bindings(&item.tree, out),
    _ => {}
  }
}

fn collect_use_tree_bindings(tree: &UseTree, out: &mut Vec<String>) {
  match tree {
    UseTree::Path(path) => collect_use_tree_bindings(&path.tree, out),
    UseTree::Name(name) => {
      let raw = unraw(&name.ident);
      if raw != "self" {
        out.push(raw);
      }
    }
    UseTree::Rename(rename) => {
      let raw = unraw(&rename.rename);
      if raw != "_" {
        out.push(raw);
      }
    }
    UseTree::Group(group) => {
      for item in &group.items {
        collect_use_tree_bindings(item, out);
      }
    }
    UseTree::Glob(_) => {}
  }
}

/// Returns whether `path` can resolve any identifier (directly as a single-segment callee, or
/// inside a `qself` or generic/const argument, including any macro invocation there) against a
/// local parameter in `names`.
fn path_captures_any(path: &ExprPath, names: &[String]) -> bool {
  if names.is_empty() {
    return false;
  }
  if single_segment_ident(path).is_some_and(|name| names.contains(&name)) {
    return true;
  }
  if path
    .qself
    .as_ref()
    .is_some_and(|qself| tokens_mention_any_or_macro(&qself.ty.to_token_stream(), names))
  {
    return true;
  }
  path.path.segments.iter().any(|seg| {
    !matches!(seg.arguments, syn::PathArguments::None)
      && tokens_mention_any_or_macro(&seg.arguments.to_token_stream(), names)
  })
}

/// Returns whether `tokens` contains any identifier whose unraw name is in `names` or any macro
/// bang (`!`) that could expand to one.
fn tokens_mention_any_or_macro(tokens: &TokenStream, names: &[String]) -> bool {
  for tt in tokens.clone() {
    match tt {
      TokenTree::Ident(ident) => {
        if names.contains(&unraw(&ident)) {
          return true;
        }
      }
      TokenTree::Punct(punct) if punct.as_char() == '!' => return true,
      TokenTree::Group(group) => {
        if tokens_mention_any_or_macro(&group.stream(), names) {
          return true;
        }
      }
      TokenTree::Punct(_) | TokenTree::Literal(_) => {}
    }
  }
  false
}

/// Parameters for emitting a private associated helper that isolates a field conversion, path
/// initialiser, or field-default expression from the constructor's parameter scope while carrying
/// the constructor's full effective bounds (explicit and inferred `cfg`-gated default bounds).
struct CtorHelper<'a, 'b> {
  ctor_cx: &'a CtorCx<'b>,
  cfgs: &'a [TokenStream],
  constness: bool,
  name: &'a Ident,
  params: TokenStream,
  ret_ty: TokenStream,
  default_bounds: &'a ConditionalBounds,
  ctor_bounds: &'a [TokenStream],
  body: TokenStream,
}

fn emit_ctor_helper(
  spec: &CtorHelper<'_, '_>,
  out: &mut Vec<TokenStream>,
  extra_impls: &mut Vec<TokenStream>,
) {
  let CtorHelper {
    ctor_cx,
    cfgs,
    constness,
    name,
    params,
    ret_ty,
    default_bounds,
    ctor_bounds,
    body,
  } = spec;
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
