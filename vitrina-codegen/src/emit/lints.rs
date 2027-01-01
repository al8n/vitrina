//! Lint and deprecation handling for generated code.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::quote;
use syn::{Attribute, Meta, parse::Parser, parse_quote};

use super::{
  Presence, cfg_all, cfg_any, existence_predicates, is_builtin,
  names::{self, unraw},
  presence, push_unique_tokens, select_attrs, write_selected,
};
use crate::model::CommonOptions;

/// The `deprecated` a generated method inherits from its field or variant, `owner`, beside the
/// method's own attributes `own`: the method's own wins wherever it applies, and the owner's
/// applies elsewhere, each under its `cfg_attr`s, since rustc refuses two on one item.
pub(super) fn inherited_deprecation(owner: &[Attribute], own: &[Attribute]) -> Vec<TokenStream> {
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

/// Wraps `expr` in a two-statement block carrying `allow` on its `let` binding, so `allow`
/// applies strictly to `expr` in any expression position (call arguments, struct initializers,
/// `return`, tail expressions, and packed field reads) without triggering `unused_braces`,
/// `E0658`, or `clippy::let_and_return`.
pub(super) fn allow_dep_expr(allow: Option<&TokenStream>, expr: TokenStream) -> TokenStream {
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
pub(super) fn gated_deprecation_allow(
  entries: &[(&[&[Attribute]], &[Attribute])],
) -> Option<TokenStream> {
  deprecation_allow(gated_deprecation_presence(entries))
}

pub(super) fn deprecation_allow(presence: Presence) -> Option<TokenStream> {
  match presence {
    Presence::Never => None,
    Presence::Always => Some(quote!(#[allow(deprecated)])),
    Presence::Under(conditions) => {
      let condition = cfg_any(conditions);
      Some(quote!(#[cfg_attr(#condition, allow(deprecated))]))
    }
  }
}

pub(super) fn gated_deprecation_presence(entries: &[(&[&[Attribute]], &[Attribute])]) -> Presence {
  let wanted = |meta: &Meta| is_builtin(meta.path(), "deprecated");
  let mut conds = Vec::new();
  for (existence_slices, dep_attrs) in entries {
    let mut preds = existence_predicates(existence_slices);
    match presence(dep_attrs, &wanted) {
      Presence::Never => {}
      Presence::Always => {
        if preds.is_empty() {
          return Presence::Always;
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
    Presence::Never
  } else {
    Presence::Under(conds)
  }
}

pub(super) fn param_lint_attrs(attrs: &[Attribute]) -> Vec<TokenStream> {
  param_lint_attrs_under(attrs, None, true)
}

pub(super) fn authored_impl_lints(attrs: &[Attribute]) -> TokenStream {
  // `forbid` stays on the original item. Repeating it on a generated body would prevent the
  // narrower allowances used for accesses to deprecated fields.
  let lints = param_lint_attrs_under(attrs, None, false);
  quote!(#(#lints)*)
}

/// Like [`authored_impl_lints`], plus a trailing `#[allow(rustdoc::all)]` so documentation copied
/// from fields or variants onto generated methods is judged once at its source rather than a
/// second time on each copy.
pub(super) fn impl_lints(attrs: &[Attribute]) -> TokenStream {
  let lints: Vec<TokenStream> = param_lint_attrs_under(attrs, None, false)
    .into_iter()
    .filter(|tokens| !is_standalone_allow_rustdoc_all(tokens))
    .collect();
  quote!(#(#lints)* #[allow(rustdoc::all)])
}

fn is_standalone_allow_rustdoc_all(tokens: &TokenStream) -> bool {
  let Ok(attrs) = Attribute::parse_outer.parse2(tokens.clone()) else {
    return false;
  };
  let [attr] = attrs.as_slice() else {
    return false;
  };
  let Meta::List(list) = &attr.meta else {
    return false;
  };
  if !is_builtin(&list.path, "allow") {
    return false;
  }
  let Ok(path) = syn::parse2::<syn::Path>(list.tokens.clone()) else {
    return false;
  };
  path.leading_colon.is_none()
    && path.segments.len() == 2
    && path.segments[0].ident == "rustdoc"
    && path.segments[1].ident == "all"
    && path.segments.iter().all(|seg| seg.arguments.is_empty())
}

pub(super) fn copied_bound_lints(common: &CommonOptions) -> TokenStream {
  if common.bounds().is_empty() {
    return TokenStream::new();
  }
  copied_bound_lints_under(common.attrs(), &[])
}

pub(super) fn copied_bound_lints_under(
  attrs: &[Attribute],
  predicates: &[TokenStream],
) -> TokenStream {
  let guard = (!predicates.is_empty()).then(|| cfg_all(predicates.to_vec()));
  let selected = select_attrs(attrs, &|meta| {
    ["allow", "warn", "expect"]
      .iter()
      .any(|level| is_builtin(meta.path(), level))
  });
  let lints = write_selected(
    selected
      .into_iter()
      .map(|(cond, meta)| {
        let cond = match (&guard, cond) {
          (Some(guard), Some(cond)) => Some(quote!(all(#guard, #cond))),
          (Some(guard), None) => Some(guard.clone()),
          (None, cond) => cond,
        };
        match meta {
          // The originating method still emits warnings; repeating one on the sibling would also
          // apply it to unrelated item bounds and could override an item-level allowance.
          Meta::List(list)
            if is_builtin(&list.path, "warn") || is_builtin(&list.path, "expect") =>
          {
            let lints = list.tokens;
            (cond, parse_quote!(allow(#lints)))
          }
          meta => (cond, meta),
        }
      })
      .collect(),
  );
  quote!(#(#lints)*)
}

fn param_lint_attrs_under(
  attrs: &[Attribute],
  forbid_guard: Option<&TokenStream>,
  include_forbid: bool,
) -> Vec<TokenStream> {
  const LEVELS: [&str; 5] = ["allow", "warn", "deny", "forbid", "expect"];
  let selected = select_attrs(attrs, &|meta| {
    LEVELS
      .iter()
      .any(|level| (include_forbid || *level != "forbid") && is_builtin(meta.path(), level))
  });
  write_selected(
    selected
      .into_iter()
      .map(|(cond, meta)| {
        let guard = if is_builtin(meta.path(), "forbid") {
          forbid_guard
        } else {
          None
        };
        let cond = match (cond, guard) {
          (Some(cond), Some(guard)) => Some(quote!(all(#cond, #guard))),
          (None, Some(guard)) => Some(guard.clone()),
          (cond, None) => cond,
        };
        match meta {
          Meta::List(list) if is_builtin(&list.path, "expect") => {
            let lints = list.tokens;
            (cond, parse_quote!(allow(#lints)))
          }
          meta => (cond, meta),
        }
      })
      .collect(),
  )
}

pub(super) fn view_lint_attrs(attrs: &[Attribute]) -> Vec<TokenStream> {
  // A deprecated item needs its own generated self-use allowance; a forwarded `forbid` would
  // prevent that allowance. The original item still enforces its lint attributes.
  match presence(attrs, &|meta| is_builtin(meta.path(), "deprecated")) {
    Presence::Never => param_lint_attrs(attrs),
    Presence::Always => param_lint_attrs_under(attrs, None, false),
    Presence::Under(conditions) => {
      let deprecated = cfg_any(conditions);
      let guard = quote!(not(#deprecated));
      param_lint_attrs_under(attrs, Some(&guard), true)
    }
  }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum BoundTokenKey {
  Ident(String),
  Punct(char, proc_macro2::Spacing),
  Literal(String),
  Group(Delimiter, Vec<BoundTokenKey>),
}

/// Compares authored bounds without changing emitted tokens or normalizing macro arguments.
pub(super) fn bound_key(tokens: &TokenStream) -> Vec<BoundTokenKey> {
  fn collect(tokens: TokenStream, normalize: bool) -> Vec<BoundTokenKey> {
    let mut out = Vec::new();
    let mut tokens = tokens.into_iter().peekable();
    let mut after_tick = false;
    let mut after_name = false;
    while let Some(token) = tokens.next() {
      match token {
        TokenTree::Punct(punct) if normalize && punct.as_char() == '\'' => {
          out.push(BoundTokenKey::Punct(punct.as_char(), punct.spacing()));
          after_tick = true;
          after_name = false;
          continue;
        }
        TokenTree::Ident(ident) => {
          after_name = normalize && !after_tick && !crate::model::merge::is_keyword(&ident);
          after_tick = false;
          let spelling = if normalize {
            let name = unraw(&ident);
            if names::is_keyword(&name) {
              ident.to_string()
            } else {
              name
            }
          } else {
            ident.to_string()
          };
          out.push(BoundTokenKey::Ident(spelling));
          continue;
        }
        TokenTree::Punct(punct) if normalize && punct.as_char() == '!' && after_name => {
          out.push(BoundTokenKey::Punct(punct.as_char(), punct.spacing()));
          if let Some(TokenTree::Group(group)) =
            tokens.next_if(|next| matches!(next, TokenTree::Group(_)))
          {
            out.push(BoundTokenKey::Group(
              group.delimiter(),
              collect(group.stream(), false),
            ));
          }
        }
        TokenTree::Group(group) => {
          out.push(BoundTokenKey::Group(
            group.delimiter(),
            collect(group.stream(), normalize),
          ));
        }
        TokenTree::Punct(punct) => {
          out.push(BoundTokenKey::Punct(punct.as_char(), punct.spacing()));
        }
        TokenTree::Literal(literal) => out.push(BoundTokenKey::Literal(literal.to_string())),
      }
      after_tick = false;
      after_name = false;
    }
    out
  }
  collect(tokens.clone(), true)
}

pub(super) fn rewrite_expect_in_meta(meta: &Meta) -> Option<Meta> {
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
  let crate::__private::CfgAttr {
    predicate: cond,
    comma,
    mut metas,
    complete,
  } = crate::__private::parse_cfg_attr(&list.tokens);
  if cond.is_empty() || !complete {
    return None;
  }
  let comma = comma?;
  let mut changed = false;
  for meta in &mut metas {
    if let Some(rewritten) = rewrite_expect_in_meta(meta) {
      changed = true;
      *meta = rewritten;
    }
  }
  changed.then(|| {
    let mut list = list.clone();
    list.tokens = quote!(#cond #comma #metas);
    Meta::List(list)
  })
}
