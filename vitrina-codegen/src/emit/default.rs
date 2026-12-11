//! `impl ::core::default::Default` emission (§10, F16, F17, F23).
//!
//! Under `DefaultMode::Auto`, `Default` delegates to `Self::new()` only when a constructor named
//! `new` exists in the active `cfg` configuration, is infallible, takes no active parameters, no
//! active field has an `init` in `new` that differs from the field's own `default` (F16), and no
//! `init` of a field without a `default` can leave `new()` early, past a sibling's `default`. The
//! safe `default` cannot call a `new` with `target_feature`, plain or under a `cfg_attr` (E0133):
//! it builds field by field where that yields what `new()` does, every field `new()` initialises
//! having a declared `default`, and the model is refused otherwise.
//! Otherwise it builds field by field, adding `where FieldTy: ::core::default::Default` for each
//! active field initialised by `Default::default()` whose type mentions a type, const or lifetime
//! parameter of the item (F17), and carrying any bounds required by a called `default_x()` helper.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{ext::IdentExt, parse_quote};

use super::{
  ChainImpl, ChainMethod, ConditionalBounds, FieldCx, ImplItem, ctors::ctor_field_bounds,
  deprecated_allow, emit_impl_item, existence_cfgs, existence_predicates, has_deprecated_attr,
  has_target_feature, names::Registry, options, push_unique_tokens,
};
use crate::{
  EntrySite, ModelError, Rule, Site,
  model::{
    CtorModel, CtorRole, DefaultMode, DefaultModel, DefaultSource, FieldIdent, FieldModel, Init,
    StructModel, StructShape,
    merge::{is_parameter, role_for},
  },
};

/// Shared context for emitting `impl Default` variants of `model`.
struct DefaultCx<'a> {
  model: &'a StructModel,
  fields: &'a [FieldCx<'a>],
  default_model: &'a DefaultModel,
  item_deprecated: bool,
}

/// Emits `impl ::core::default::Default` for `model`, or nothing when `model.default()` is `None`.
pub(super) fn emit(
  model: &StructModel,
  fields: &[FieldCx<'_>],
  item_cfgs: &[TokenStream],
  item_deprecated: bool,
  names: &mut Registry,
) -> Result<TokenStream, ModelError> {
  let Some(default_model) = model.default() else {
    return Ok(TokenStream::new());
  };
  let cx = DefaultCx {
    model,
    fields,
    default_model,
    item_deprecated,
  };

  match default_model.mode() {
    DefaultMode::Fields => emit_fields_default(&cx, item_cfgs, names),
    DefaultMode::Delegate(name) => {
      let raw_name = name.unraw();
      let ctor = model
        .ctors()
        .iter()
        .find(|ctor| ctor.name().unraw() == raw_name)
        .expect("`check` ensures the delegate constructor exists");
      // `check` refuses a delegate that takes a parameter, `cfg`-gated or not.
      let delegate_cfgs = existence_cfgs(&[model.item_attrs(), ctor.common().attrs()]);
      emit_delegate_default(&cx, ctor, &delegate_cfgs)
    }
    DefaultMode::Auto => match without_target_feature(auto_plan(model, fields), fields)? {
      AutoPlan::FieldsOnly => emit_fields_default(&cx, item_cfgs, names),
      AutoPlan::DelegateOnly(ctor) => emit_delegate_default(&cx, ctor, item_cfgs),
      AutoPlan::Conditional {
        ctor,
        delegate_pred,
        fields_pred,
      } => {
        let mut del_cfgs = item_cfgs.to_vec();
        del_cfgs.push(quote!(#[cfg(#delegate_pred)]));
        let mut fld_cfgs = item_cfgs.to_vec();
        fld_cfgs.push(quote!(#[cfg(#fields_pred)]));
        let delegate_impl = emit_delegate_default(&cx, ctor, &del_cfgs)?;
        let fields_impl = emit_fields_default(&cx, &fld_cfgs, names)?;
        Ok(quote! {
          #delegate_impl
          #fields_impl
        })
      }
    },
  }
}

fn emit_delegate_default(
  cx: &DefaultCx<'_>,
  ctor: &CtorModel,
  outer_cfgs: &[TokenStream],
) -> Result<TokenStream, ModelError> {
  let ctor_const = ctor.common().constness().unwrap_or(false);
  let cond_bounds = ctor_field_bounds(cx.model, cx.fields, ctor, ctor_const)?;
  let mut extra_uncond: Vec<TokenStream> = Vec::new();
  for bound in ctor.common().bounds() {
    push_unique_tokens(&mut extra_uncond, bound.to_token_stream());
  }
  for bound in cx.default_model.bounds() {
    push_unique_tokens(&mut extra_uncond, bound.to_token_stream());
  }
  let body_allow = has_deprecated_attr(ctor.common().attrs()).then(|| quote!(#[allow(deprecated)]));
  let name = ctor.name();
  let body = quote!(Self::#name());
  Ok(emit_impl(
    cx,
    outer_cfgs,
    DefaultBody {
      body_allow,
      body,
      cond_bounds: &cond_bounds,
      extra_uncond: &extra_uncond,
    },
  ))
}

fn emit_fields_default(
  cx: &DefaultCx<'_>,
  outer_cfgs: &[TokenStream],
  names: &mut Registry,
) -> Result<TokenStream, ModelError> {
  let mut cond_bounds = ConditionalBounds::default();
  let mut extra_uncond: Vec<TokenStream> = Vec::new();
  let has_deprecated = cx.fields.iter().any(|field_cx| {
    has_deprecated_attr(field_cx.field.attrs())
      || field_cx.field.default().is_some_and(|default| {
        default
          .constant()
          .is_some_and(|c| has_deprecated_attr(c.common().attrs()))
          || default
            .func()
            .is_some_and(|f| has_deprecated_attr(f.common().attrs()))
      })
  });
  let body_allow = has_deprecated.then(|| quote!(#[allow(deprecated)]));

  let mut planned = Vec::with_capacity(cx.fields.len());
  for field_cx in cx.fields {
    cond_bounds.push(field_cx.raw_preds(), field_cx.sized_bound());
    let field = field_cx.field;
    let ty = field_cx.ty();
    match field.default() {
      Some(default) => {
        let init = options::default_init(field_cx, default, false)?;
        init.push_bounds_into(&mut cond_bounds, field_cx.raw_preds());
        if init.runs_user_expr {
          planned.push((field_cx, init.body, true));
        } else {
          planned.push((field_cx, init.expr, false));
        }
      }
      None => {
        if field.mentions_generic(cx.model.generics()) {
          cond_bounds.push(
            field_cx.raw_preds(),
            [quote!(#ty: ::core::default::Default)],
          );
        }
        planned.push((field_cx, quote!(::core::default::Default::default()), false));
      }
    }
  }

  for bound in cx.default_model.bounds() {
    push_unique_tokens(&mut extra_uncond, bound.to_token_stream());
  }

  let mut helper_impls = Vec::new();
  let mut field_inits = Vec::with_capacity(planned.len());
  for (field_cx, raw_expr, needs_helper) in planned {
    let field = field_cx.field;
    let cfgs = field_cx.cfgs();
    let expr = if needs_helper {
      let mut h_cfgs = outer_cfgs.to_vec();
      h_cfgs.extend(cfgs.iter().cloned());
      let helper = names.fresh_hidden(
        &format!("__vitrina_default_{}", field_cx.index),
        field_cx.site(),
        &h_cfgs,
      );
      let ty = field_cx.ty();
      helper_impls.push(emit_default_helper(DefaultHelper {
        cx,
        outer_cfgs: &h_cfgs,
        name: &helper,
        ret_ty: quote!(#ty),
        body_allow: &body_allow,
        body: raw_expr,
        cond_bounds: &cond_bounds,
        extra_uncond: &extra_uncond,
      }));
      quote!(Self::#helper())
    } else {
      raw_expr
    };

    match cx.model.shape() {
      StructShape::Named => {
        let FieldIdent::Named(field_name) = field.ident() else {
          continue;
        };
        field_inits.push(quote!(#(#cfgs)* #field_name: #expr));
      }
      StructShape::Tuple => {
        field_inits.push(quote!(#(#cfgs)* #expr));
      }
      StructShape::Unit => {}
    }
  }

  let body = match cx.model.shape() {
    StructShape::Named => quote!(Self { #(#field_inits,)* }),
    StructShape::Tuple => quote!(Self(#(#field_inits,)*)),
    StructShape::Unit => quote!(Self),
  };

  let default_impl = emit_impl(
    cx,
    outer_cfgs,
    DefaultBody {
      body_allow,
      body,
      cond_bounds: &cond_bounds,
      extra_uncond: &extra_uncond,
    },
  );
  Ok(quote! {
    #(#helper_impls)*
    #default_impl
  })
}

/// Parameters for emitting a private field-typed default helper on `Self`.
struct DefaultHelper<'a, 'b> {
  cx: &'a DefaultCx<'b>,
  outer_cfgs: &'a [TokenStream],
  name: &'a proc_macro2::Ident,
  ret_ty: TokenStream,
  body_allow: &'a Option<TokenStream>,
  body: TokenStream,
  cond_bounds: &'a ConditionalBounds,
  extra_uncond: &'a [TokenStream],
}

/// Emits a private field-typed associated helper for evaluating a non-literal field default
/// consistently with constructors (so control flow such as `return` stays inside the field
/// initializer rather than escaping `Default::default()`).
fn emit_default_helper(spec: DefaultHelper<'_, '_>) -> TokenStream {
  let DefaultHelper {
    cx,
    outer_cfgs,
    name,
    ret_ty,
    body_allow,
    body,
    cond_bounds,
    extra_uncond,
  } = spec;
  let model = cx.model;
  let dep_allow = deprecated_allow(cx.item_deprecated);

  let emit_with = |branch_cfg: Option<TokenStream>, preds: Vec<TokenStream>| -> TokenStream {
    let mut all_preds = preds;
    for bound in extra_uncond {
      push_unique_tokens(&mut all_preds, bound.clone());
    }
    let where_clause = (!all_preds.is_empty()).then(|| quote!(where #(#all_preds),*));
    let mut cfgs = outer_cfgs.to_vec();
    if let Some(cfg) = branch_cfg {
      cfgs.push(cfg);
    }
    emit_impl_item(ImplItem {
      outer_cfgs: &cfgs,
      item_attrs: quote!(#dep_allow),
      generics: model.generics(),
      extra_impl_lt: None,
      trait_prefix: TokenStream::new(),
      ident: model.ident(),
      body: quote! {
        {
          #[inline(always)]
          #[allow(dead_code)]
          #body_allow
          fn #name() -> #ret_ty #where_clause {
            #body
          }
        }
      },
    })
  };

  if !cond_bounds.has_gated() {
    emit_with(None, cond_bounds.unconditional().to_vec())
  } else if cond_bounds.uses_direct_branches() {
    let impls: Vec<TokenStream> = cond_bounds
      .direct_branches()
      .into_iter()
      .map(|(branch_cfg, preds)| emit_with(Some(branch_cfg), preds))
      .collect();
    quote!(#(#impls)*)
  } else {
    let fn_head = quote! {
      #[inline(always)]
      #[allow(dead_code)]
      #body_allow
      fn #name() -> #ret_ty
    };
    let fn_body = quote!({ #body });
    cond_bounds.macro_chain_method(ChainMethod {
      item_cfgs: outer_cfgs,
      generics: model.generics(),
      ident: model.ident(),
      impl_attrs: quote!(#dep_allow),
      base_preds: extra_uncond,
      fn_head,
      fn_body,
    })
  }
}

struct DefaultBody<'a> {
  body_allow: Option<TokenStream>,
  body: TokenStream,
  cond_bounds: &'a ConditionalBounds,
  extra_uncond: &'a [TokenStream],
}

fn emit_impl(cx: &DefaultCx<'_>, outer_cfgs: &[TokenStream], spec: DefaultBody<'_>) -> TokenStream {
  let model = cx.model;
  let ident = model.ident();
  let dep_allow = deprecated_allow(cx.item_deprecated);
  let DefaultBody {
    body_allow,
    body,
    cond_bounds,
    extra_uncond,
  } = spec;

  let emit_with = |branch_cfg: Option<TokenStream>, preds: Vec<TokenStream>| -> TokenStream {
    let mut generics = model.generics().clone();
    let mut all_preds = preds;
    for bound in extra_uncond {
      push_unique_tokens(&mut all_preds, bound.clone());
    }
    if !all_preds.is_empty() {
      let clause = generics.make_where_clause();
      for pred in all_preds {
        clause.predicates.push(parse_quote!(#pred));
      }
    }
    let mut cfgs = outer_cfgs.to_vec();
    if let Some(cfg) = branch_cfg {
      cfgs.push(cfg);
    }
    emit_impl_item(ImplItem {
      outer_cfgs: &cfgs,
      item_attrs: quote!(#[automatically_derived] #dep_allow),
      generics: &generics,
      extra_impl_lt: None,
      trait_prefix: quote!(::core::default::Default for),
      ident,
      body: quote! {
        {
          #body_allow
          fn default() -> Self {
            #body
          }
        }
      },
    })
  };

  if !cond_bounds.has_gated() {
    emit_with(None, cond_bounds.unconditional().to_vec())
  } else if cond_bounds.uses_direct_branches() {
    let impls: Vec<TokenStream> = cond_bounds
      .direct_branches()
      .into_iter()
      .map(|(branch_cfg, preds)| emit_with(Some(branch_cfg), preds))
      .collect();
    quote!(#(#impls)*)
  } else {
    let mut base_preds: Vec<TokenStream> = model
      .generics()
      .where_clause
      .iter()
      .flat_map(|w| w.predicates.iter().map(ToTokens::to_token_stream))
      .collect();
    for bound in extra_uncond {
      push_unique_tokens(&mut base_preds, bound.clone());
    }
    let impl_body = quote! {
      {
        #body_allow
        fn default() -> Self {
          #body
        }
      }
    };
    cond_bounds.macro_chain_impl(ChainImpl {
      item_cfgs: outer_cfgs,
      generics: model.generics(),
      ident,
      item_attrs: quote!(#[automatically_derived] #dep_allow),
      trait_prefix: quote!(::core::default::Default for),
      base_preds: &base_preds,
      impl_body,
    })
  }
}

/// How `DefaultMode::Auto` selects between delegating to `Self::new()` and initialising fields.
enum AutoPlan<'a> {
  FieldsOnly,
  DelegateOnly(&'a CtorModel),
  Conditional {
    ctor: &'a CtorModel,
    delegate_pred: TokenStream,
    fields_pred: TokenStream,
  },
}

impl<'a> AutoPlan<'a> {
  /// The constructor the plan delegates to, in some configuration.
  fn delegate(&self) -> Option<&'a CtorModel> {
    match self {
      Self::FieldsOnly => None,
      Self::DelegateOnly(ctor) | Self::Conditional { ctor, .. } => Some(*ctor),
    }
  }
}

/// A plan that delegates to a `new` with `target_feature`, which the safe `default` cannot call
/// (E0133), builds field by field instead where that yields what `new()` returns: every field
/// that `new()` initialises has a declared default, which F16 has checked its `init` equals.
/// Otherwise the model is refused, naming `new`.
fn without_target_feature<'a>(
  plan: AutoPlan<'a>,
  fields: &[FieldCx<'_>],
) -> Result<AutoPlan<'a>, ModelError> {
  let Some(ctor) = plan.delegate() else {
    return Ok(plan);
  };
  if !has_target_feature(ctor.common().attrs()) {
    return Ok(plan);
  }
  let same_values = fields.iter().all(|cx| {
    cx.field.default().is_some()
      || role_for(cx.field, ctor.name())
        .and_then(CtorRole::init)
        .is_none()
  });
  if same_values {
    Ok(AutoPlan::FieldsOnly)
  } else {
    Err(ModelError::new(
      Site::item().with_entry(EntrySite::new("default", 0)),
      Rule::TargetFeatureOnCalledItem(ctor.name().clone()),
    ))
  }
}

/// Determines whether `DefaultMode::Auto` delegates to `new()` unconditionally, never, or under a
/// configuration-dependent `#[cfg]` condition (F16).
fn auto_plan<'a>(model: &'a StructModel, fields: &[FieldCx<'_>]) -> AutoPlan<'a> {
  let Some(ctor) = model
    .ctors()
    .iter()
    .find(|ctor| ctor.name().unraw() == "new")
  else {
    return AutoPlan::FieldsOnly;
  };
  if ctor.is_fallible() || !ctor.args().is_empty() {
    return AutoPlan::FieldsOnly;
  }

  let must_hold = existence_predicates(&[ctor.common().attrs()]);
  let mut must_not_hold: Vec<TokenStream> = Vec::new();
  for cx in fields {
    let role = role_for(cx.field, ctor.name());
    let blocks_delegate = is_parameter(cx.field, role) || init_differs_from_default(cx.field, role);
    if blocks_delegate {
      let preds = cx.raw_preds();
      if preds.is_empty() {
        return AutoPlan::FieldsOnly;
      }
      let combined = if preds.len() == 1 {
        preds[0].clone()
      } else {
        quote!(all(#(#preds),*))
      };
      push_unique_tokens(&mut must_not_hold, combined);
    } else if cx.field.default().is_none()
      && matches!(
        role.and_then(CtorRole::init),
        Some(Init::Value(expr)) if may_leave_the_constructor(expr)
      )
    {
      // An initialiser of `new()` runs in `new()`'s own builder, so a `return` or `?` in it, or a
      // macro that may expand to one, can leave `new()` with a value that skips an active
      // sibling's declared default. Delegation is then blocked whenever such a sibling is active
      // alongside this field. An initialiser that cannot leave still delegates (F16).
      for sib in fields {
        if sib.index == cx.index || sib.field.default().is_none() {
          continue;
        }
        let mut pair_preds = cx.raw_preds().to_vec();
        for pred in sib.raw_preds() {
          push_unique_tokens(&mut pair_preds, pred.clone());
        }
        if pair_preds.is_empty() {
          return AutoPlan::FieldsOnly;
        }
        let combined = if pair_preds.len() == 1 {
          pair_preds.pop().expect("non-empty")
        } else {
          quote!(all(#(#pair_preds),*))
        };
        push_unique_tokens(&mut must_not_hold, combined);
      }
    }
  }

  if must_hold.is_empty() && must_not_hold.is_empty() {
    return AutoPlan::DelegateOnly(ctor);
  }

  let mut del_terms: Vec<TokenStream> = Vec::with_capacity(must_hold.len() + must_not_hold.len());
  let mut fld_terms: Vec<TokenStream> = Vec::with_capacity(must_hold.len() + must_not_hold.len());
  for pred in &must_hold {
    del_terms.push(pred.clone());
    fld_terms.push(quote!(not(#pred)));
  }
  for pred in &must_not_hold {
    del_terms.push(quote!(not(#pred)));
    fld_terms.push(pred.clone());
  }

  let delegate_pred = if del_terms.len() == 1 {
    del_terms.pop().expect("non-empty")
  } else {
    quote!(all(#(#del_terms),*))
  };
  let fields_pred = if fld_terms.len() == 1 {
    fld_terms.pop().expect("non-empty")
  } else {
    quote!(any(#(#fld_terms),*))
  };

  AutoPlan::Conditional {
    ctor,
    delegate_pred,
    fields_pred,
  }
}

/// Whether evaluating `expr` may leave the function it is written in: it holds a `return`, a `?`,
/// a `yield` or a `become`, or a macro call, which may expand to one. A closure, an `async` block,
/// a `const` block and an item declared in a block each have a body of their own, which nothing
/// in them can leave the constructor through, so the walk does not enter them. A kind of syntax
/// the walk does not know counts as leaving.
///
/// `break` and `continue` need no check: an initialiser is written into no loop and under no
/// label, so in one they can only target a loop or block of their own.
fn may_leave_the_constructor(expr: &syn::Expr) -> bool {
  exits::expr(expr)
}

/// The walk of [`may_leave_the_constructor`].
mod exits {
  use syn::{Block, Expr, Item, Pat, Stmt};

  pub(super) fn expr(expr: &Expr) -> bool {
    match expr {
      Expr::Return(_) | Expr::Try(_) | Expr::Yield(_) | Expr::Macro(_) | Expr::Verbatim(_) => true,
      // A body of its own: a `return` or `?` in it leaves the closure or the block.
      Expr::Closure(_) | Expr::Async(_) | Expr::Const(_) => false,
      Expr::Continue(_) | Expr::Infer(_) | Expr::Lit(_) | Expr::Path(_) => false,
      Expr::Array(e) => e.elems.iter().any(self::expr),
      Expr::Assign(e) => self::expr(&e.left) || self::expr(&e.right),
      Expr::Await(e) => self::expr(&e.base),
      Expr::Binary(e) => self::expr(&e.left) || self::expr(&e.right),
      Expr::Block(e) => block(&e.block),
      Expr::Break(e) => e.expr.as_deref().is_some_and(self::expr),
      Expr::Call(e) => self::expr(&e.func) || e.args.iter().any(self::expr),
      Expr::Cast(e) => self::expr(&e.expr),
      Expr::Field(e) => self::expr(&e.base),
      Expr::ForLoop(e) => pat(&e.pat) || self::expr(&e.expr) || block(&e.body),
      Expr::Group(e) => self::expr(&e.expr),
      Expr::If(e) => {
        self::expr(&e.cond)
          || block(&e.then_branch)
          || e.else_branch.as_ref().is_some_and(|(_, e)| self::expr(e))
      }
      Expr::Index(e) => self::expr(&e.expr) || self::expr(&e.index),
      Expr::Let(e) => pat(&e.pat) || self::expr(&e.expr),
      Expr::Loop(e) => block(&e.body),
      Expr::Match(e) => {
        self::expr(&e.expr)
          || e
            .arms
            .iter()
            .any(|arm| pat(&arm.pat) || self::expr(&arm.body))
      }
      Expr::MethodCall(e) => self::expr(&e.receiver) || e.args.iter().any(self::expr),
      Expr::Paren(e) => self::expr(&e.expr),
      Expr::Range(e) => {
        e.start.as_deref().is_some_and(self::expr) || e.end.as_deref().is_some_and(self::expr)
      }
      Expr::RawAddr(e) => self::expr(&e.expr),
      Expr::Reference(e) => self::expr(&e.expr),
      // The length is a constant, which nothing can leave a function from.
      Expr::Repeat(e) => self::expr(&e.expr),
      Expr::Struct(e) => {
        e.fields.iter().any(|field| self::expr(&field.expr))
          || e.rest.as_deref().is_some_and(self::expr)
      }
      Expr::TryBlock(e) => block(&e.block),
      Expr::Tuple(e) => e.elems.iter().any(self::expr),
      Expr::Unary(e) => self::expr(&e.expr),
      Expr::Unsafe(e) => block(&e.block),
      Expr::While(e) => self::expr(&e.cond) || block(&e.body),
      _ => true,
    }
  }

  fn block(block: &Block) -> bool {
    block.stmts.iter().any(|stmt| match stmt {
      Stmt::Local(local) => {
        pat(&local.pat)
          || local.init.as_ref().is_some_and(|init| {
            expr(&init.expr) || init.diverge.as_ref().is_some_and(|(_, e)| expr(e))
          })
      }
      // An item has a body of its own, but a macro call in item position may expand to anything.
      Stmt::Item(Item::Macro(mac)) => mac.ident.is_none(),
      Stmt::Item(_) => false,
      Stmt::Expr(e, _) => expr(e),
      Stmt::Macro(_) => true,
    })
  }

  /// A pattern holds an expression in a guard, `x if …`.
  fn pat(pat: &Pat) -> bool {
    match pat {
      Pat::Guard(p) => self::pat(&p.pat) || expr(&p.guard),
      Pat::Ident(p) => p.subpat.as_ref().is_some_and(|(_, p)| self::pat(p)),
      Pat::Or(p) => p.cases.iter().any(self::pat),
      Pat::Paren(p) => self::pat(&p.pat),
      Pat::Reference(p) => self::pat(&p.pat),
      Pat::Slice(p) => p.elems.iter().any(self::pat),
      Pat::Struct(p) => p.fields.iter().any(|field| self::pat(&field.pat)),
      Pat::Tuple(p) => p.elems.iter().any(self::pat),
      Pat::TupleStruct(p) => p.elems.iter().any(self::pat),
      Pat::Type(p) => self::pat(&p.pat),
      Pat::Const(_) | Pat::Lit(_) | Pat::Path(_) | Pat::Range(_) | Pat::Rest(_) | Pat::Wild(_) => {
        false
      }
      _ => true,
    }
  }
}

/// Whether a field has an `init` in `new` that may disagree with its own `default` (F16).
///
/// For arbitrary `init(value = …)` expressions, syntactic equality does not guarantee equal
/// behaviour (for example `return` targets `Self` in `new()` rather than the field type in
/// `default_<field>()`), so automatic delegation is restricted to matching plain literals.
fn init_differs_from_default(field: &FieldModel, role: Option<&CtorRole>) -> bool {
  let Some(init) = role.and_then(CtorRole::init) else {
    return false;
  };
  let Some(default) = field.default() else {
    return false;
  };
  match (init, default.source()) {
    (Init::Path(a), DefaultSource::Path(b)) => a != b,
    (Init::Value(a), DefaultSource::Value(b)) => !(options::is_pure_literal(a) && a == b),
    _ => true,
  }
}
