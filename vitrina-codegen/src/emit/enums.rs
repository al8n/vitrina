//! Enum helpers (`is_`, `unwrap`, `try_unwrap`) and string forms (`as_str`, `display`, `from_str`).
//!
//! - Variant stems use the variant's `rename`, or `heck::ToSnakeCase` of its identifier.
//! - `unwrap` and `try_unwrap` emit owned, `_ref`, and `_mut` together; `_ref` and `_mut` are
//!   always `const`, and `const` on the entry applies to the owned one.
//! - Panic messages come from a private `const fn __vitrina_variant_name(&self) -> &'static str`
//!   returning the full sentence for each found variant so `panic!("{}", ...)` is `const` on MSRV
//!   1.87.
//! - `from_str` emits a `const fn try_from_str<'__vitrina>` using `cower::Cow::<'__vitrina, str>::from_ref`,
//!   plus `Parse<Enum>Error<'a>`, `impl FromStr`, and (unless `try_from = false`) `impl TryFrom<&str>`.

use proc_macro2::{Ident, Span, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::{Lifetime, LitByteStr};

use super::{
  ImplItem, allow_dep_expr, borrow_target, cfg_all, cfg_any, combined_cfgs, copied_bound_lints,
  deprecation_allow_for, emit_impl_item, emit_localized_impl_scope, existence_cfgs,
  existence_predicates, gated_deprecation_allow, impl_lints, inherited_deprecation,
  method::{Method, Receiver, method_docs},
  names::{Registry, explicit_method_ident, method_ident, unraw},
  push_unique_tokens,
};
use crate::{
  EntrySite, ModelError, Site,
  model::{
    AsStrSpec, CommonOptions, EnumModel, FromStrMode, FromStrSpec, VariantModel, VariantShape,
    strings,
  },
};

enum Fallback {
  Never,
  Always,
  Under(TokenStream),
}

type SpellingLookup<'a> = dyn Fn(usize, Option<usize>) -> Option<Span> + 'a;

fn diagnostic(span: Span, message: &str) -> TokenStream {
  quote_spanned!(span=> ::core::compile_error!(#message);)
}

/// Emits the inherent impl (variant helpers, `as_str`, `try_from_str`), `Display`, and the
/// `from_str` error type and trait impls for `model`.
pub(super) fn emit(
  model: &EnumModel,
  item_cfgs: &[TokenStream],
  item_dep_allow: Option<&TokenStream>,
  spelling_lookup: &SpellingLookup<'_>,
) -> Result<TokenStream, ModelError> {
  let variants = model.merge_variants()?;
  let variant_names: Vec<String> = variants.iter().map(|v| unraw(v.ident())).collect();
  let mut variant_name_str = String::from("__vitrina_variant_name");
  while variant_names.contains(&variant_name_str) {
    variant_name_str.push('_');
  }
  let variant_name_helper = Ident::new(&variant_name_str, Span::call_site());
  let variant_preds: Vec<Option<TokenStream>> = variants
    .iter()
    .map(|v| {
      let preds = existence_predicates(&[v.cfgs(), v.attrs()]);
      (!preds.is_empty()).then(|| cfg_all(preds))
    })
    .collect();
  let variant_cfgs: Vec<Vec<TokenStream>> = variants
    .iter()
    .map(|v| existence_cfgs(&[v.cfgs(), v.attrs()]))
    .collect();
  let variant_exist_slices: Vec<[&[syn::Attribute]; 2]> =
    variants.iter().map(|v| [v.cfgs(), v.attrs()]).collect();
  let mut dep_entries: Vec<(&[&[syn::Attribute]], &[syn::Attribute])> =
    Vec::with_capacity(variants.len() + 1);
  dep_entries.push((&[], model.item_attrs()));
  for (idx, v) in variants.iter().enumerate() {
    dep_entries.push((&variant_exist_slices[idx], v.attrs()));
  }
  let variants_dep_allow = gated_deprecation_allow(&dep_entries);
  let variant_access_allows: Vec<Option<TokenStream>> = variants
    .iter()
    .enumerate()
    .map(|(idx, v)| {
      gated_deprecation_allow(&[
        (&[], model.item_attrs()),
        (&variant_exist_slices[idx], v.attrs()),
      ])
    })
    .collect();
  let mut registry = Registry::default();
  let mut methods = Vec::new();
  let mut variant_name_uncond = false;
  let mut variant_name_preds: Vec<TokenStream> = Vec::new();

  for (index, variant) in variants.iter().enumerate() {
    let site = Site::variant(index, variant.ident().clone());
    let vident = variant.ident();
    let stem = variant_stem(variant);
    let span = vident.span();
    let cfgs = &variant_cfgs[index];
    let label = unraw(vident);
    let fallback = if variant_preds
      .iter()
      .enumerate()
      .any(|(j, pred)| j != index && pred.is_none())
    {
      Fallback::Always
    } else {
      let mut other_preds = Vec::new();
      for (j, pred) in variant_preds.iter().enumerate() {
        if j != index {
          if let Some(p) = pred {
            push_unique_tokens(&mut other_preds, p.clone());
          }
        }
      }
      if other_preds.is_empty() {
        Fallback::Never
      } else {
        Fallback::Under(cfg_any(other_preds))
      }
    };

    for spec in variant.families().predicates() {
      let common = spec.common();
      let name = match (common.name(), common.rename()) {
        (Some(name), _) | (None, Some(name)) => explicit_method_ident(name),
        (None, None) => method_ident(&format!("is_{stem}"), span),
      };
      let reg_cfgs = combined_cfgs(cfgs, common.attrs());
      registry.take(&name, site.clone(), &reg_cfgs)?;

      let mut attrs = variant_deprecated(variant, common.attrs());
      let pat = variant_pattern(variant);
      let v_allow = &variant_access_allows[index];
      let wrap_v = |expr: TokenStream| match v_allow {
        Some(allow) => quote! {
          #allow
          {
            #expr
          }
        },
        None => expr,
      };
      let body = match &fallback {
        Fallback::Never => quote!(true),
        Fallback::Always => wrap_v(quote!(::core::matches!(self, #pat))),
        Fallback::Under(other_any) => wrap_v(quote! {
          match *self {
            #pat => true,
            #[cfg(#other_any)]
            _ => false,
          }
        }),
      };
      attrs.extend(common.attrs().iter().map(ToTokens::to_token_stream));

      let method = Method {
        cfgs,
        docs: method_docs(
          variant.docs(),
          common,
          format!("Returns whether `self` is `{label}`."),
        ),
        attrs,
        vis: common.vis().or(model.method_vis()).unwrap_or(model.vis()),
        constness: common.constness().unwrap_or(true),
        name,
        generics: TokenStream::new(),
        receiver: Receiver::Ref,
        params: TokenStream::new(),
        ret: quote!(-> ::core::primitive::bool),
        predicates: common
          .bounds()
          .iter()
          .map(ToTokens::to_token_stream)
          .collect(),
        body,
      };
      methods.push(method.into_token_stream());
    }

    if let Some(payload) = variant.payload() {
      let payload_ref = borrow_target(model.crate_path(), payload);
      let v_allow = &variant_access_allows[index];
      let payload_allow = variant.payload_deprecation_allow();
      let wrap_v = |expr: TokenStream| {
        let expr = match payload_allow {
          Some(allow) => quote!(#allow { #expr }),
          None => expr,
        };
        match v_allow {
          Some(allow) => quote!(#allow { #expr }),
          None => expr,
        }
      };
      for spec in variant.families().unwraps() {
        let common = spec.common();
        let owned_name = match (common.name(), common.rename()) {
          (Some(name), _) | (None, Some(name)) => explicit_method_ident(name),
          (None, None) => method_ident(&format!("unwrap_{stem}"), span),
        };
        let owned_stem = unraw(&owned_name);
        let ref_name = method_ident(&format!("{owned_stem}_ref"), span);
        let mut_name = method_ident(&format!("{owned_stem}_mut"), span);
        let reg_cfgs = combined_cfgs(cfgs, common.attrs());
        registry.take(&owned_name, site.clone(), &reg_cfgs)?;
        registry.take(&ref_name, site.clone(), &reg_cfgs)?;
        registry.take(&mut_name, site.clone(), &reg_cfgs)?;

        match &fallback {
          Fallback::Never => {}
          Fallback::Always => {
            let preds = existence_predicates(&[variant.cfgs(), variant.attrs(), common.attrs()]);
            if preds.is_empty() {
              variant_name_uncond = true;
            } else if !variant_name_uncond {
              push_unique_tokens(&mut variant_name_preds, cfg_all(preds));
            }
          }
          Fallback::Under(other_any) => {
            if !variant_name_uncond {
              let mut preds =
                existence_predicates(&[variant.cfgs(), variant.attrs(), common.attrs()]);
              preds.push(other_any.clone());
              push_unique_tokens(&mut variant_name_preds, cfg_all(preds));
            }
          }
        }
        let mut base_attrs = variant_deprecated(variant, common.attrs());
        base_attrs.extend(common.attrs().iter().map(ToTokens::to_token_stream));
        let vis = common.vis().or(model.method_vis()).unwrap_or(model.vis());
        let predicates: Vec<TokenStream> = common
          .bounds()
          .iter()
          .map(ToTokens::to_token_stream)
          .collect();

        let (owned_body, ref_body, mut_body) = match &fallback {
          Fallback::Never => (
            quote! {
              match self {
                Self::#vident(__vitrina_value) => __vitrina_value,
              }
            },
            quote! {
              match *self {
                Self::#vident(ref __vitrina_value) => __vitrina_value,
              }
            },
            quote! {
              match *self {
                Self::#vident(ref mut __vitrina_value) => __vitrina_value,
              }
            },
          ),
          Fallback::Always => (
            quote! {
              match self {
                Self::#vident(__vitrina_value) => __vitrina_value,
                ref __vitrina_other => ::core::panic!("{}", Self::#variant_name_helper(__vitrina_other)),
              }
            },
            quote! {
              match *self {
                Self::#vident(ref __vitrina_value) => __vitrina_value,
                _ => ::core::panic!("{}", Self::#variant_name_helper(self)),
              }
            },
            quote! {
              match *self {
                Self::#vident(ref mut __vitrina_value) => __vitrina_value,
                _ => ::core::panic!("{}", Self::#variant_name_helper(self)),
              }
            },
          ),
          Fallback::Under(other_any) => (
            quote! {
              match self {
                Self::#vident(__vitrina_value) => __vitrina_value,
                #[cfg(#other_any)]
                ref __vitrina_other => ::core::panic!("{}", Self::#variant_name_helper(__vitrina_other)),
              }
            },
            quote! {
              match *self {
                Self::#vident(ref __vitrina_value) => __vitrina_value,
                #[cfg(#other_any)]
                _ => ::core::panic!("{}", Self::#variant_name_helper(self)),
              }
            },
            quote! {
              match *self {
                Self::#vident(ref mut __vitrina_value) => __vitrina_value,
                #[cfg(#other_any)]
                _ => ::core::panic!("{}", Self::#variant_name_helper(self)),
              }
            },
          ),
        };

        methods.push(
          Method {
            cfgs,
            docs: method_docs(
              variant.docs(),
              common,
              format!("Returns the payload of `{label}`, panicking on any other variant."),
            ),
            attrs: base_attrs.clone(),
            vis,
            constness: common.constness().unwrap_or(false),
            name: owned_name,
            generics: TokenStream::new(),
            receiver: Receiver::Value,
            params: TokenStream::new(),
            ret: quote!(-> #payload),
            predicates: predicates.clone(),
            body: wrap_v(owned_body),
          }
          .into_token_stream(),
        );
        methods.push(
          Method {
            cfgs,
            docs: method_docs(
              variant.docs(),
              common,
              format!(
                "Returns a reference to the payload of `{label}`, panicking on any other variant."
              ),
            ),
            attrs: base_attrs.clone(),
            vis,
            constness: true,
            name: ref_name,
            generics: TokenStream::new(),
            receiver: Receiver::Ref,
            params: TokenStream::new(),
            ret: quote!(-> &#payload_ref),
            predicates: predicates.clone(),
            body: wrap_v(ref_body),
          }
          .into_token_stream(),
        );
        methods.push(
          Method {
            cfgs,
            docs: method_docs(
              variant.docs(),
              common,
              format!(
                "Returns a mutable reference to the payload of `{label}`, panicking on any other variant."
              ),
            ),
            attrs: base_attrs,
            vis,
            constness: true,
            name: mut_name,
            generics: TokenStream::new(),
            receiver: Receiver::Mut,
            params: TokenStream::new(),
            ret: quote!(-> &mut #payload_ref),
            predicates,
            body: wrap_v(mut_body),
          }
          .into_token_stream(),
        );
      }

      for spec in variant.families().try_unwraps() {
        let common = spec.common();
        let owned_name = match (common.name(), common.rename()) {
          (Some(name), _) | (None, Some(name)) => explicit_method_ident(name),
          (None, None) => method_ident(&format!("try_unwrap_{stem}"), span),
        };
        let owned_stem = unraw(&owned_name);
        let ref_name = method_ident(&format!("{owned_stem}_ref"), span);
        let mut_name = method_ident(&format!("{owned_stem}_mut"), span);
        let reg_cfgs = combined_cfgs(cfgs, common.attrs());
        registry.take(&owned_name, site.clone(), &reg_cfgs)?;
        registry.take(&ref_name, site.clone(), &reg_cfgs)?;
        registry.take(&mut_name, site.clone(), &reg_cfgs)?;

        let mut base_attrs = variant_deprecated(variant, common.attrs());
        base_attrs.extend(common.attrs().iter().map(ToTokens::to_token_stream));
        let vis = common.vis().or(model.method_vis()).unwrap_or(model.vis());
        let predicates: Vec<TokenStream> = common
          .bounds()
          .iter()
          .map(ToTokens::to_token_stream)
          .collect();

        let (owned_body, ref_body, mut_body) = match &fallback {
          Fallback::Never => (
            quote! {
              match self {
                Self::#vident(__vitrina_value) => ::core::result::Result::Ok(__vitrina_value),
              }
            },
            quote! {
              match *self {
                Self::#vident(ref __vitrina_value) => ::core::result::Result::Ok(__vitrina_value),
              }
            },
            quote! {
              match *self {
                Self::#vident(ref mut __vitrina_value) => ::core::result::Result::Ok(__vitrina_value),
              }
            },
          ),
          Fallback::Always => (
            quote! {
              match self {
                Self::#vident(__vitrina_value) => ::core::result::Result::Ok(__vitrina_value),
                __vitrina_other => ::core::result::Result::Err(__vitrina_other),
              }
            },
            quote! {
              match *self {
                Self::#vident(ref __vitrina_value) => ::core::result::Result::Ok(__vitrina_value),
                _ => ::core::result::Result::Err(self),
              }
            },
            quote! {
              match *self {
                Self::#vident(ref mut __vitrina_value) => ::core::result::Result::Ok(__vitrina_value),
                _ => ::core::result::Result::Err(self),
              }
            },
          ),
          Fallback::Under(other_any) => (
            quote! {
              match self {
                Self::#vident(__vitrina_value) => ::core::result::Result::Ok(__vitrina_value),
                #[cfg(#other_any)]
                __vitrina_other => ::core::result::Result::Err(__vitrina_other),
              }
            },
            quote! {
              match *self {
                Self::#vident(ref __vitrina_value) => ::core::result::Result::Ok(__vitrina_value),
                #[cfg(#other_any)]
                _ => ::core::result::Result::Err(self),
              }
            },
            quote! {
              match *self {
                Self::#vident(ref mut __vitrina_value) => ::core::result::Result::Ok(__vitrina_value),
                #[cfg(#other_any)]
                _ => ::core::result::Result::Err(self),
              }
            },
          ),
        };

        methods.push(
          Method {
            cfgs,
            docs: method_docs(
              variant.docs(),
              common,
              format!("Returns the payload of `{label}`, or `Err(self)` on any other variant."),
            ),
            attrs: base_attrs.clone(),
            vis,
            constness: common.constness().unwrap_or(false),
            name: owned_name,
            generics: TokenStream::new(),
            receiver: Receiver::Value,
            params: TokenStream::new(),
            ret: quote!(-> ::core::result::Result<#payload, Self>),
            predicates: predicates.clone(),
            body: wrap_v(owned_body),
          }
          .into_token_stream(),
        );
        methods.push(
          Method {
            cfgs,
            docs: method_docs(
              variant.docs(),
              common,
              format!(
                "Returns a reference to the payload of `{label}`, or `Err(self)` on any other variant."
              ),
            ),
            attrs: base_attrs.clone(),
            vis,
            constness: true,
            name: ref_name,
            generics: TokenStream::new(),
            receiver: Receiver::Ref,
            params: TokenStream::new(),
            ret: quote!(-> ::core::result::Result<&#payload_ref, &Self>),
            predicates: predicates.clone(),
            body: wrap_v(ref_body),
          }
          .into_token_stream(),
        );
        methods.push(
          Method {
            cfgs,
            docs: method_docs(
              variant.docs(),
              common,
              format!(
                "Returns a mutable reference to the payload of `{label}`, or `Err(self)` on any other variant."
              ),
            ),
            attrs: base_attrs,
            vis,
            constness: true,
            name: mut_name,
            generics: TokenStream::new(),
            receiver: Receiver::Mut,
            params: TokenStream::new(),
            ret: quote!(-> ::core::result::Result<&mut #payload_ref, &mut Self>),
            predicates,
            body: wrap_v(mut_body),
          }
          .into_token_stream(),
        );
      }
    }
  }

  let alias_ident = Ident::new("__VitrinaItem", Span::call_site());
  let target_ident = if item_dep_allow.is_some() {
    &alias_ident
  } else {
    model.ident()
  };
  let enum_cx = EnumCx {
    model,
    target_ident,
    variants: &variants,
    variant_names: &variant_names,
    variant_cfgs: &variant_cfgs,
    variant_access_allows: &variant_access_allows,
    variants_dep_allow: variants_dep_allow.as_ref(),
    spelling_lookup,
  };

  let mut extra_items = Vec::new();
  let as_str_helper = if let Some(spec) = model.as_str() {
    emit_as_str(
      &enum_cx,
      spec,
      &mut registry,
      &mut methods,
      &mut extra_items,
    )?
  } else {
    None
  };

  let (parse_module_items, parse_impls) = if let Some(spec) = model.parse() {
    emit_from_str(&enum_cx, spec, &mut registry, &mut methods)?
  } else {
    (TokenStream::new(), TokenStream::new())
  };

  if variant_name_uncond || !variant_name_preds.is_empty() {
    let helper_cfg = (!variant_name_uncond).then(|| {
      let pred = cfg_any(variant_name_preds);
      quote!(#[cfg(#pred)])
    });
    let reg_cfgs: Vec<TokenStream> = helper_cfg.iter().cloned().collect();
    registry.take(&variant_name_helper, Site::item(), &reg_cfgs)?;
    let arms = variants.iter().enumerate().map(|(index, variant)| {
      let cfgs = &variant_cfgs[index];
      let vident = variant.ident();
      let pat = variant_pattern(variant);
      let sentence = format!("unexpected variant `{}`", unraw(vident));
      quote! {
        #(#cfgs)*
        #pat => #sentence,
      }
    });
    let allow = &variants_dep_allow;
    methods.push(quote! {
      #helper_cfg
      #allow
      const fn #variant_name_helper(&self) -> &'static ::core::primitive::str {
        match *self {
          #(#arms)*
        }
      }
    });
  }

  let inherent = (!methods.is_empty()).then(|| {
    emit_impl_item(ImplItem {
      outer_cfgs: item_cfgs,
      item_attrs: impl_lints(model.item_attrs()),
      crate_path: model.crate_path(),
      generics: model.generics(),
      extra_impl_lt: None,
      trait_prefix: TokenStream::new(),
      ident: target_ident,
      body: quote!({ #(#methods)* }),
    })
  });

  let display_impl = if model.display() {
    let as_str_spec = model
      .as_str()
      .expect("`check` ensures `display` has `as_str`");
    let as_str_helper = as_str_helper.expect("`check` ensures `display` has `as_str`");
    let mut display_generics = model.generics().clone();
    if !as_str_spec.common().bounds().is_empty() {
      display_generics
        .make_where_clause()
        .predicates
        .extend(as_str_spec.common().bounds().iter().cloned());
    }
    let display_cfgs = existence_cfgs(&[model.item_attrs(), as_str_spec.common().attrs()]);
    let item_lints = impl_lints(model.item_attrs());
    let bound_lints = copied_bound_lints(as_str_spec.common());
    emit_impl_item(ImplItem {
      outer_cfgs: &display_cfgs,
      item_attrs: quote!(#item_lints #bound_lints),
      crate_path: model.crate_path(),
      generics: &display_generics,
      extra_impl_lt: None,
      trait_prefix: quote!(::core::fmt::Display for),
      ident: target_ident,
      body: quote! {
        {
          fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            ::core::fmt::Formatter::write_str(__vitrina_f, Self::#as_str_helper(self))
          }
        }
      },
    })
  } else {
    TokenStream::new()
  };

  let target_impls = match item_dep_allow {
    Some(allow) => emit_localized_impl_scope(
      item_cfgs,
      allow,
      model.ident(),
      model.item_attrs(),
      model.generics(),
      quote! {
        #inherent
        #display_impl
        #parse_impls
      },
    ),
    None => quote! {
      #inherent
      #display_impl
      #parse_impls
    },
  };

  Ok(quote! {
    #(#extra_items)*
    #parse_module_items
    #target_impls
  })
}

/// Shared context for enum string-form emitters.
struct EnumCx<'a> {
  model: &'a EnumModel,
  target_ident: &'a Ident,
  variants: &'a [VariantModel],
  variant_names: &'a [String],
  variant_cfgs: &'a [Vec<TokenStream>],
  variant_access_allows: &'a [Option<TokenStream>],
  variants_dep_allow: Option<&'a TokenStream>,
  spelling_lookup: &'a SpellingLookup<'a>,
}

/// Emits `as_str` into `methods` and, when `display` is enabled, routes both `as_str` and
/// `Display` through a shared reserved helper so a variant sharing `as_str`'s name cannot hide it.
fn emit_as_str(
  cx: &EnumCx<'_>,
  spec: &AsStrSpec,
  registry: &mut Registry,
  methods: &mut Vec<TokenStream>,
  extra_items: &mut Vec<TokenStream>,
) -> Result<Option<Ident>, ModelError> {
  let EnumCx {
    model,
    variants,
    variant_names,
    variant_cfgs,
    variants_dep_allow,
    ..
  } = *cx;
  let common = spec.common();
  let name = common
    .rename()
    .map(explicit_method_ident)
    .unwrap_or_else(|| Ident::new("as_str", Span::call_site()));
  let reg_cfgs = existence_cfgs(&[common.attrs()]);
  let as_str_cfgs = existence_cfgs(&[model.item_attrs(), common.attrs()]);
  let site = Site::item().with_entry(EntrySite::new("as_str", 0));
  registry.take(&name, site.clone(), &reg_cfgs)?;

  let mut arms = Vec::with_capacity(variants.len());
  for (index, variant) in variants.iter().enumerate() {
    let cfgs = &variant_cfgs[index];
    let vident = variant.ident();
    if variant.is_unit() {
      let lit = model.variant_string(index);
      arms.push(quote! {
        #(#cfgs)*
        Self::#vident => #lit,
      });
    } else {
      let mut guard_cfgs = Vec::new();
      for cfg in as_str_cfgs.iter().chain(cfgs.iter()) {
        push_unique_tokens(&mut guard_cfgs, cfg.clone());
      }
      let vname = unraw(vident);
      let msg = format!("`as_str` cannot be used when non-unit variant `{vname}` is enabled");
      let error = diagnostic(vident.span(), &msg);
      extra_items.push(quote! {
        #(#guard_cfgs)*
        const _: () = {
          #error
        };
      });
      let pat = variant_pattern(variant);
      arms.push(quote! {
        #(#cfgs)*
        #pat => ::core::unreachable!(),
      });
    }
  }
  let match_body = quote! {
    match *self {
      #(#arms)*
    }
  };
  let predicates: Vec<TokenStream> = common
    .bounds()
    .iter()
    .map(ToTokens::to_token_stream)
    .collect();

  let (helper, body) = if model.display() {
    let helper = registry.fresh_hidden_avoiding("__vitrina_as_str", variant_names, site, &reg_cfgs);
    let where_clause = (!predicates.is_empty()).then(|| quote!(where #(#predicates),*));
    let bound_lints = copied_bound_lints(common);
    methods.push(quote! {
      #(#reg_cfgs)*
      #[inline(always)]
      #bound_lints
      #variants_dep_allow
      const fn #helper(&self) -> &'static ::core::primitive::str #where_clause {
        #match_body
      }
    });
    let call = quote!(Self::#helper(self));
    (Some(helper), call)
  } else {
    let body = match variants_dep_allow {
      Some(allow) => quote! {
        #allow
        {
          #match_body
        }
      },
      None => match_body,
    };
    (None, body)
  };

  let attrs: Vec<TokenStream> = common
    .attrs()
    .iter()
    .map(ToTokens::to_token_stream)
    .collect();

  let method = Method {
    cfgs: &[],
    docs: item_docs(common, "Returns the string form of this variant."),
    attrs,
    vis: common.vis().or(model.method_vis()).unwrap_or(model.vis()),
    constness: common.constness().unwrap_or(true),
    name,
    generics: TokenStream::new(),
    receiver: Receiver::Ref,
    params: TokenStream::new(),
    ret: quote!(-> &'static ::core::primitive::str),
    predicates,
    body,
  };
  methods.push(method.into_token_stream());
  Ok(helper)
}

/// Emits `try_from_str` into `methods`, plus the `Parse<Enum>Error<'a>` type, `FromStr` and
/// optional `TryFrom<&str>`.
fn emit_from_str(
  cx: &EnumCx<'_>,
  spec: &FromStrSpec,
  registry: &mut Registry,
  methods: &mut Vec<TokenStream>,
) -> Result<(TokenStream, TokenStream), ModelError> {
  let EnumCx {
    model,
    target_ident,
    variants,
    variant_cfgs,
    variant_access_allows,
    spelling_lookup,
    ..
  } = *cx;
  let c = model.crate_path();
  let enum_ident = model.ident();
  let enum_name = unraw(enum_ident);
  let common = spec.common();
  let fn_name = common
    .rename()
    .map(explicit_method_ident)
    .unwrap_or_else(|| Ident::new("try_from_str", Span::call_site()));
  let reg_cfgs = existence_cfgs(&[common.attrs()]);
  registry.take(
    &fn_name,
    Site::item().with_entry(EntrySite::new("from_str", 0)),
    &reg_cfgs,
  )?;

  let err_ident = spec
    .error()
    .map(explicit_method_ident)
    .unwrap_or_else(|| Ident::new(&format!("Parse{enum_name}Error"), enum_ident.span()));
  let err_name_str = unraw(&err_ident);

  let err_expr = quote! {
    ::core::result::Result::Err(<#err_ident<'__vitrina>>::__vitrina_new(
      #c::__private::Cow::<'__vitrina, ::core::primitive::str>::from_ref(__vitrina_s),
    ))
  };

  let body = if !variants.iter().any(VariantModel::is_unit) {
    err_expr
  } else {
    let input_expr = if spec.trim() {
      quote!(<::core::primitive::str>::trim_ascii(__vitrina_s))
    } else {
      quote!(__vitrina_s)
    };
    match spec.mode() {
      FromStrMode::Strict => {
        let arms = variants.iter().enumerate().filter_map(|(index, variant)| {
          if !variant.is_unit() {
            return None;
          }
          let cfgs = &variant_cfgs[index];
          let vident = variant.ident();
          let canonical = model.variant_string(index);
          let mut forms = Vec::new();
          for value in
            core::iter::once(canonical.as_str()).chain(variant.aliases().iter().map(String::as_str))
          {
            if !forms.iter().any(|seen: &String| seen == value) {
              forms.push(value.to_owned());
            }
          }
          let lits = forms
            .iter()
            .map(|form| LitByteStr::new(form.as_bytes(), Span::call_site()));
          let ok_expr = allow_dep_expr(
            variant_access_allows[index].as_ref(),
            quote!(::core::result::Result::Ok(Self::#vident)),
          );
          Some(quote! {
            #(#cfgs)*
            #(#lits)|* => #ok_expr,
          })
        });
        quote! {
          match <::core::primitive::str>::as_bytes(#input_expr) {
            #(#arms)*
            _ => #err_expr,
          }
        }
      }
      FromStrMode::IgnoreCase => {
        // `FromStrMode::IgnoreCase`: four word-joinings per value, matched via const ASCII
        // case folding with zero allocation.
        let checks = variants.iter().enumerate().filter_map(|(index, variant)| {
          if !variant.is_unit() {
            return None;
          }
          let cfgs = &variant_cfgs[index];
          let vident = variant.ident();
          let canonical = model.variant_string(index);
          let mut forms = Vec::new();
          for value in
            core::iter::once(canonical.as_str()).chain(variant.aliases().iter().map(String::as_str))
          {
            for form in strings::accepted_forms(value, FromStrMode::IgnoreCase) {
              if !forms.contains(&form) {
                forms.push(form);
              }
            }
          }
          if forms.is_empty() {
            return None;
          }
          let conds = forms.iter().map(|form| {
            let lit = LitByteStr::new(form.as_bytes(), Span::call_site());
            quote!(#c::__private::eq_ignore_ascii_case(__vitrina_bytes, #lit))
          });
          let ok_expr = allow_dep_expr(
            variant_access_allows[index].as_ref(),
            quote!(::core::result::Result::Ok(Self::#vident)),
          );
          Some(quote! {
            #(#cfgs)*
            if #(#conds)||* {
              return #ok_expr;
            }
          })
        });
        quote! {
          let __vitrina_bytes = <::core::primitive::str>::as_bytes(#input_expr);
          #(#checks)*
          #err_expr
        }
      }
    }
  };

  let mut attrs = vec![quote!(#[allow(clippy::needless_lifetimes)])];
  attrs.extend(common.attrs().iter().map(ToTokens::to_token_stream));

  let method = Method {
    cfgs: &[],
    docs: item_docs(common, "Parses a variant from its string form."),
    attrs,
    vis: common.vis().or(model.method_vis()).unwrap_or(model.vis()),
    constness: common.constness().unwrap_or(true),
    name: fn_name.clone(),
    generics: quote!(<'__vitrina>),
    receiver: Receiver::None,
    params: quote!(__vitrina_s: &'__vitrina ::core::primitive::str),
    ret: quote!(-> ::core::result::Result<Self, #err_ident<'__vitrina>>),
    predicates: common
      .bounds()
      .iter()
      .map(ToTokens::to_token_stream)
      .collect(),
    body,
  };
  methods.push(method.into_token_stream());

  let err_vis = model.vis();
  let expected_entries = variants.iter().enumerate().filter_map(|(index, variant)| {
    if !variant.is_unit() {
      return None;
    }
    let cfgs = &variant_cfgs[index];
    let lit = model.variant_string(index);
    Some(quote!(#(#cfgs)* #lit,))
  });
  let err_doc = format!(" The error returned when parsing `{enum_name}` from a string fails.");
  let parse_cfgs = existence_cfgs(&[model.item_attrs(), common.attrs()]);

  let error_type = quote! {
    #(#parse_cfgs)*
    #[doc = #err_doc]
    #err_vis struct #err_ident<'a>(#c::__private::Cow<'a, ::core::primitive::str>);

    #(#parse_cfgs)*
    impl<'a> #err_ident<'a> {
      #[inline(always)]
      const fn __vitrina_new(
        __vitrina_input: #c::__private::Cow<'a, ::core::primitive::str>,
      ) -> Self {
        Self(__vitrina_input)
      }

      #[doc = " Returns the input that was rejected."]
      #err_vis const fn input(&self) -> &::core::primitive::str {
        #c::__private::cow_as_str(&self.0)
      }

      #[doc = " Converts this error into an owned `'static` error."]
      #err_vis fn into_owned(self) -> #err_ident<'static> {
        #err_ident(#c::__private::into_owned_str(self.0))
      }
    }

    #(#parse_cfgs)*
    impl ::core::fmt::Debug for #err_ident<'_> {
      fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::DebugTuple::finish(::core::fmt::DebugTuple::field(
          &mut ::core::fmt::Formatter::debug_tuple(__vitrina_f, #err_name_str),
          &#c::__private::cow_as_str(&self.0),
        ))
      }
    }

    #(#parse_cfgs)*
    #[automatically_derived]
    impl ::core::clone::Clone for #err_ident<'_> {
      fn clone(&self) -> Self {
        Self(::core::clone::Clone::clone(&self.0))
      }
    }

    #(#parse_cfgs)*
    impl ::core::cmp::PartialEq for #err_ident<'_> {
      fn eq(&self, __vitrina_other: &Self) -> ::core::primitive::bool {
        ::core::cmp::PartialEq::eq(
          #c::__private::cow_as_str(&self.0),
          #c::__private::cow_as_str(&__vitrina_other.0),
        )
      }
    }

    #(#parse_cfgs)*
    impl ::core::cmp::Eq for #err_ident<'_> {}

    #(#parse_cfgs)*
    impl ::core::fmt::Display for #err_ident<'_> {
      fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        #c::__private::fmt_parse_error(
          __vitrina_f,
          #enum_name,
          #c::__private::cow_as_str(&self.0),
          &[#(#expected_entries)*],
        )
      }
    }

    #(#parse_cfgs)*
    impl ::core::error::Error for #err_ident<'_> {}
  };

  let mut parse_generics = model.generics().clone();
  if !common.bounds().is_empty() {
    parse_generics
      .make_where_clause()
      .predicates
      .extend(common.bounds().iter().cloned());
  }
  let parse_allow = deprecation_allow_for(common.attrs());
  let parse_call = allow_dep_expr(parse_allow.as_ref(), quote!(Self::#fn_name(__vitrina_s)));
  let item_lints = impl_lints(model.item_attrs());
  let bound_lints = copied_bound_lints(common);

  let from_str_impl = emit_impl_item(ImplItem {
    outer_cfgs: &parse_cfgs,
    item_attrs: quote!(#item_lints #bound_lints),
    crate_path: model.crate_path(),
    generics: &parse_generics,
    extra_impl_lt: None,
    trait_prefix: quote!(::core::str::FromStr for),
    ident: target_ident,
    body: quote! {
      {
        type Err = #err_ident<'static>;

        fn from_str(
          __vitrina_s: &::core::primitive::str,
        ) -> ::core::result::Result<Self, <Self as ::core::str::FromStr>::Err> {
          ::core::result::Result::map_err(#parse_call, #err_ident::into_owned)
        }
      }
    },
  });

  let try_from_impl = if spec.try_from() {
    emit_impl_item(ImplItem {
      outer_cfgs: &parse_cfgs,
      item_attrs: quote!(#item_lints #bound_lints),
      crate_path: model.crate_path(),
      generics: &parse_generics,
      extra_impl_lt: Some(Lifetime::new("'__vitrina", Span::call_site())),
      trait_prefix: quote!(::core::convert::TryFrom<&'__vitrina ::core::primitive::str> for),
      ident: target_ident,
      body: quote! {
        {
          type Error = #err_ident<'__vitrina>;

          fn try_from(
            __vitrina_s: &'__vitrina ::core::primitive::str,
          ) -> ::core::result::Result<
            Self,
            <Self as ::core::convert::TryFrom<&'__vitrina ::core::primitive::str>>::Error,
          > {
            #parse_call
          }
        }
      },
    })
  } else {
    TokenStream::new()
  };

  // Emit `#[cfg]`-gated `compile_error!` guards for any cfg-gated variant whose name collides
  // with the public associated parser, and for any pair of variants that share a parse spelling
  // under `#[cfg]` predicates (mutually-exclusive variants compile cleanly, while any
  // configuration where a collision is active is rejected at compile time).
  let mut collision_errors = Vec::new();
  let fn_raw = unraw(&fn_name);
  for (index, variant) in variants.iter().enumerate() {
    if !variant.is_unit() {
      let mut guard_cfgs = Vec::new();
      for cfg in parse_cfgs.iter().chain(variant_cfgs[index].iter()) {
        push_unique_tokens(&mut guard_cfgs, cfg.clone());
      }
      let vname = unraw(variant.ident());
      let msg = format!("`from_str` cannot be used when non-unit variant `{vname}` is enabled");
      let error = diagnostic(variant.ident().span(), &msg);
      collision_errors.push(quote! {
        #(#guard_cfgs)*
        const _: () = {
          #error
        };
      });
    }
    if unraw(variant.ident()) == fn_raw {
      let mut guard_cfgs = Vec::new();
      for cfg in parse_cfgs.iter().chain(variant_cfgs[index].iter()) {
        push_unique_tokens(&mut guard_cfgs, cfg.clone());
      }
      let msg = format!("parser method `{fn_raw}` collides with enum variant `{fn_raw}`");
      let span = common
        .rename()
        .map_or_else(|| variant.ident().span(), Ident::span);
      let error = diagnostic(span, &msg);
      collision_errors.push(quote! {
        #(#guard_cfgs)*
        const _: () = {
          #error
        };
      });
    }
    if variant.is_unit() {
      let own = model.variant_string(index);
      let mut reported_values: Vec<&str> = Vec::new();
      for (spelling_index, value) in core::iter::once(own.as_str())
        .chain(variant.aliases().iter().map(String::as_str))
        .enumerate()
      {
        if reported_values.contains(&value) {
          continue;
        }
        let has_untrimmed = spec.trim()
          && strings::accepted_forms(value, spec.mode())
            .iter()
            .any(|form| form.trim_ascii() != form);
        let msg = if has_untrimmed {
          format!(
            "\"{value}\" has leading or trailing ASCII whitespace, which `from_str(trim)` strips from every input"
          )
        } else if !strings::parses_back(value, spec.mode(), spec.trim()) {
          format!(
            "`from_str(ignore_case)` cannot parse \"{value}\" back: it accepts the words of a string joined by nothing, `_`, `-` or a space"
          )
        } else {
          continue;
        };
        reported_values.push(value);
        let mut guard_cfgs = Vec::new();
        for cfg in parse_cfgs.iter().chain(variant_cfgs[index].iter()) {
          push_unique_tokens(&mut guard_cfgs, cfg.clone());
        }
        let span = spelling_lookup(index, spelling_index.checked_sub(1))
          .unwrap_or_else(|| variant.ident().span());
        let error = diagnostic(span, &msg);
        collision_errors.push(quote! {
          #(#guard_cfgs)*
          const _: () = {
            #error
          };
        });
      }
    }
  }
  let mut seen_forms: Vec<(String, usize)> = Vec::new();
  let mut reported_pairs: Vec<(usize, usize)> = Vec::new();
  for (index, variant) in variants.iter().enumerate() {
    if !variant.is_unit() {
      continue;
    }
    let own = model.variant_string(index);
    for (spelling_index, value) in core::iter::once(own.as_str())
      .chain(variant.aliases().iter().map(String::as_str))
      .enumerate()
    {
      for form in strings::accepted_forms(value, spec.mode()) {
        for (other_form, owner) in &seen_forms {
          if *other_form == form && *owner != index && !reported_pairs.contains(&(*owner, index)) {
            reported_pairs.push((*owner, index));
            let owner_cfgs = &variant_cfgs[*owner];
            let cur_cfgs = &variant_cfgs[index];
            let msg = format!(
              "\"{form}\" is accepted by both variant `{}` and variant `{}`",
              unraw(variants[*owner].ident()),
              unraw(variant.ident()),
            );
            let span = spelling_lookup(index, spelling_index.checked_sub(1))
              .unwrap_or_else(|| variant.ident().span());
            let error = diagnostic(span, &msg);
            collision_errors.push(quote! {
              #(#parse_cfgs)*
              #(#owner_cfgs)*
              #(#cur_cfgs)*
              const _: () = {
                #error
              };
            });
          }
        }
        if !seen_forms
          .iter()
          .any(|(other_form, owner)| *other_form == form && *owner == index)
        {
          seen_forms.push((form, index));
        }
      }
    }
  }

  Ok((
    quote! {
      #(#collision_errors)*
      #error_type
    },
    quote! {
      #from_str_impl
      #try_from_impl
    },
  ))
}

/// The pattern that matches the variant whatever it holds: `Self::V`, `Self::V(..)` or
/// `Self::V { .. }`.
fn variant_pattern(variant: &VariantModel) -> TokenStream {
  let vident = variant.ident();
  match variant.shape() {
    VariantShape::Unit => quote!(Self::#vident),
    VariantShape::Tuple(_) => quote!(Self::#vident(..)),
    VariantShape::Named(_) => quote!(Self::#vident { .. }),
  }
}

/// The stem of a variant's method names: its `rename`, or its name in snake case.
fn variant_stem(variant: &VariantModel) -> String {
  match variant.rename() {
    Some(rename) => unraw(rename),
    None => heck::ToSnakeCase::to_snake_case(unraw(variant.ident()).as_str()),
  }
}

/// The `#[deprecated]` a helper of the variant inherits beside its own attributes `own`.
fn variant_deprecated(variant: &VariantModel, own: &[syn::Attribute]) -> Vec<TokenStream> {
  inherited_deprecation(variant.attrs(), own)
}

/// Doc lines for an item-level method (`as_str`, `try_from_str`).
fn item_docs(common: &CommonOptions, summary: &str) -> Vec<String> {
  match common.doc() {
    Some(doc) => doc.lines().map(str::to_owned).collect(),
    None => vec![summary.to_owned()],
  }
}
