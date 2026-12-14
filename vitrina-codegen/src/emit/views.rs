//! The impls of the view traits for the item itself, so that a field of this type has a view.
//!
//! `ViewImpl::ByRef` views the item as `&Self`, through `RefViewer<Self>`, and `ByCopy` as a copy
//! of itself, through `CopyViewer<Self>`; the mutable side is `&mut Self` for both. Besides the
//! four view traits the impls give `ConstOptionViewable` and `ConstOptionViewableMut`, so that
//! `Option<Item>` has a const view too, which neither the item's crate nor vitrina could write
//! for `Option` directly. `ViewImpl::None` writes nothing.

use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;
use syn::{Attribute, Generics, Path, ext::IdentExt, parse_quote};

use super::{
  ImplItem, active_generics_branches, emit_impl_item, ty_generics_tokens, view_lint_attrs,
};
use crate::model::ViewImpl;

/// Writes the view impls of the item `ident`.
pub(super) fn emit(
  ident: &Ident,
  generics: &Generics,
  crate_path: &Path,
  view_impl: ViewImpl,
  item_cfgs: &[TokenStream],
  item_dep_allow: Option<&TokenStream>,
  item_attrs: &[Attribute],
) -> TokenStream {
  let by_copy = match view_impl {
    ViewImpl::None => return TokenStream::new(),
    ViewImpl::ByRef => false,
    // `ViewImpl` is `non_exhaustive`: a later way to view the item is written here.
    _ => true,
  };

  // Under `view = copy` every impl needs the item to be `Copy`: `Viewable` is a supertrait of the
  // others. The compiler checks it, for a type that is not.
  let mut generics = generics.clone();
  if by_copy {
    generics
      .make_where_clause()
      .predicates
      .push(parse_quote!(Self: ::core::marker::Copy));
  }
  let c = crate_path;
  let lifetime = fresh_lifetime(&generics);
  let dep_allow = item_dep_allow;
  let lint_attrs = view_lint_attrs(item_attrs);

  let (view, view_body, viewer, option_viewer) = if by_copy {
    (
      quote!(Self),
      quote!(*self),
      quote!(#c::CopyViewer),
      quote!(#c::OptionCopyViewer),
    )
  } else {
    (
      quote!(&#lifetime Self),
      quote!(self),
      quote!(#c::RefViewer),
      quote!(#c::OptionRefViewer),
    )
  };

  let bodies_for = |target: &TokenStream| {
    let viewable_body = quote! {
      {
        type View<#lifetime> = #view where Self: #lifetime;
        type Ref<#lifetime> = &#lifetime Self where Self: #lifetime;

        fn view(&self) -> <#target as #c::Viewable>::View<'_> {
          #view_body
        }

        fn view_ref(&self) -> <#target as #c::Viewable>::Ref<'_> {
          self
        }
      }
    };
    let viewable_mut_body = quote! {
      {
        type ViewMut<#lifetime> = &#lifetime mut Self where Self: #lifetime;
        type RefMut<#lifetime> = &#lifetime mut Self where Self: #lifetime;

        fn view_mut(&mut self) -> <#target as #c::ViewableMut>::ViewMut<'_> {
          self
        }

        fn view_ref_mut(&mut self) -> <#target as #c::ViewableMut>::RefMut<'_> {
          self
        }
      }
    };
    let const_viewable_body = quote! {
      {
        type Viewer = #viewer<#target>;

        const VIEWER: #viewer<#target> = #viewer::new();
      }
    };
    let const_viewable_mut_body = quote! {
      {
        type ViewerMut = #c::RefMutViewer<#target>;

        const VIEWER_MUT: #c::RefMutViewer<#target> = #c::RefMutViewer::new();
      }
    };
    let const_opt_body = quote! {
      {
        type OptionViewer = #option_viewer<#target>;

        const OPTION_VIEWER: #option_viewer<#target> = #option_viewer::new();
      }
    };
    let const_opt_mut_body = quote! {
      {
        type OptionViewerMut = #c::OptionRefMutViewer<#target>;

        const OPTION_VIEWER_MUT: #c::OptionRefMutViewer<#target> = #c::OptionRefMutViewer::new();
      }
    };
    (
      viewable_body,
      viewable_mut_body,
      const_viewable_body,
      const_viewable_mut_body,
      const_opt_body,
      const_opt_mut_body,
    )
  };

  if let Some(branches) = active_generics_branches(&generics) {
    let blocks: Vec<TokenStream> = branches
      .into_iter()
      .map(|(branch_cfg, active_gen)| {
        let (impl_generics, _, where_clause) = active_gen.split_for_impl();
        let ty_generics = ty_generics_tokens(&active_gen);
        let item = quote!(#ident #ty_generics);
        let target = if active_gen.lifetimes().next().is_some() {
          item.clone()
        } else {
          quote!(Self)
        };
        let (
          viewable_body,
          viewable_mut_body,
          const_viewable_body,
          const_viewable_mut_body,
          const_opt_body,
          const_opt_mut_body,
        ) = bodies_for(&target);
        quote! {
          #(#item_cfgs)*
          #branch_cfg
          #(#lint_attrs)*
          #dep_allow
          impl #impl_generics #c::Viewable for #item #where_clause #viewable_body

          #(#item_cfgs)*
          #branch_cfg
          #(#lint_attrs)*
          #dep_allow
          impl #impl_generics #c::ViewableMut for #item #where_clause #viewable_mut_body

          #(#item_cfgs)*
          #branch_cfg
          #(#lint_attrs)*
          #dep_allow
          impl #impl_generics #c::ConstViewable for #item #where_clause #const_viewable_body

          #(#item_cfgs)*
          #branch_cfg
          #(#lint_attrs)*
          #dep_allow
          impl #impl_generics #c::ConstViewableMut for #item #where_clause #const_viewable_mut_body

          #(#item_cfgs)*
          #branch_cfg
          #(#lint_attrs)*
          #dep_allow
          impl #impl_generics #c::ConstOptionViewable for #item #where_clause #const_opt_body

          #(#item_cfgs)*
          #branch_cfg
          #(#lint_attrs)*
          #dep_allow
          impl #impl_generics #c::ConstOptionViewableMut for #item #where_clause #const_opt_mut_body
        }
      })
      .collect();
    return quote!(#(#blocks)*);
  }

  let (
    viewable_body,
    viewable_mut_body,
    const_viewable_body,
    const_viewable_mut_body,
    const_opt_body,
    const_opt_mut_body,
  ) = bodies_for(&quote!(Self));
  let emit_one = |trait_prefix: TokenStream, body: TokenStream| {
    emit_impl_item(ImplItem {
      outer_cfgs: item_cfgs,
      item_attrs: quote!(#(#lint_attrs)* #dep_allow),
      crate_path: c,
      generics: &generics,
      extra_impl_lt: None,
      trait_prefix,
      ident,
      body,
    })
  };
  let t1 = emit_one(quote!(#c::Viewable for), viewable_body);
  let t2 = emit_one(quote!(#c::ViewableMut for), viewable_mut_body);
  let t3 = emit_one(quote!(#c::ConstViewable for), const_viewable_body);
  let t4 = emit_one(quote!(#c::ConstViewableMut for), const_viewable_mut_body);
  let t5 = emit_one(quote!(#c::ConstOptionViewable for), const_opt_body);
  let t6 = emit_one(quote!(#c::ConstOptionViewableMut for), const_opt_mut_body);
  quote! {
    #t1
    #t2
    #t3
    #t4
    #t5
    #t6
  }
}

/// Returns a lifetime that the item does not declare: `'a`, or the first of `'a_`, `'a__`, … that
/// is free. The associated types of the impls declare it, and it must not shadow the item's own.
fn fresh_lifetime(generics: &Generics) -> syn::Lifetime {
  let mut name = String::from("a");
  while generics
    .lifetimes()
    .any(|param| param.lifetime.ident.unraw() == name)
  {
    name.push('_');
  }
  syn::Lifetime::new(&format!("'{name}"), Span::call_site())
}
