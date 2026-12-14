//! Hygienic in-place constructor expansion for opaque inputs.

use proc_macro2::{Ident, Span, TokenStream};
use quote::{ToTokens, quote};
use syn::Type;

pub(super) struct InlineInput {
  pub(super) binding: Ident,
  pub(super) source: Ident,
  pub(super) cfgs: Vec<TokenStream>,
}

struct InlineCallee {
  name: Ident,
  expr: TokenStream,
  ty: TokenStream,
  cfgs: Vec<TokenStream>,
}

#[derive(Default)]
pub(super) struct InlineCtor {
  pub(super) inputs: Vec<InlineInput>,
  callees: Vec<InlineCallee>,
}

impl InlineCtor {
  pub(super) fn callee(&mut self, expr: TokenStream, ty: &Type, cfgs: &[TokenStream]) -> Ident {
    let name = Ident::new(
      &format!("__vitrina_call_{}", self.callees.len()),
      Span::call_site(),
    );
    self.callees.push(InlineCallee {
      name: name.clone(),
      expr,
      ty: ty.to_token_stream(),
      cfgs: cfgs.to_vec(),
    });
    name
  }

  pub(super) fn emit(&self, body: &TokenStream) -> (TokenStream, TokenStream) {
    let binders: Vec<Ident> = (0..self.inputs.len())
      .map(|i| Ident::new(&format!("__vitrina_binding_{i}"), Span::call_site()))
      .collect();
    let arguments: Vec<Ident> = (0..self.inputs.len())
      .map(|i| Ident::new(&format!("__vitrina_arg_{i}"), Span::call_site()))
      .collect();
    let captures: Vec<Ident> = (0..self.callees.len())
      .map(|i| Ident::new(&format!("__vitrina_expr_{i}"), Span::call_site()))
      .collect();
    let types: Vec<Ident> = (0..self.callees.len())
      .map(|i| Ident::new(&format!("__vitrina_ty_{i}"), Span::call_site()))
      .collect();
    let bindings = self.inputs.iter().map(|input| &input.binding);
    let sources = self.inputs.iter().map(|input| &input.source);
    let capture_args: Vec<_> = self
      .callees
      .iter()
      .map(|callee| {
        let expr = &callee.expr;
        let ty = &callee.ty;
        quote!(#expr, #ty,)
      })
      .collect();
    let binder_patterns: Vec<_> = binders
      .iter()
      .map(|binder| quote!($ #binder:ident,))
      .collect();
    let capture_patterns: Vec<_> = captures
      .iter()
      .zip(&types)
      .map(|(capture, ty)| quote!($ #capture:expr, $ #ty:ty,))
      .collect();
    let argument_patterns: Vec<_> = arguments
      .iter()
      .map(|argument| quote!($d #argument:expr,))
      .collect();
    let callees: Vec<_> = self
      .callees
      .iter()
      .zip(&captures)
      .zip(&types)
      .map(|((callee, capture), ty)| {
        let name = &callee.name;
        let cfgs = &callee.cfgs;
        quote! {
          #(#cfgs)*
          macro_rules! #name {
            () => { $ #capture };
            (ty) => { $ #ty };
          }
        }
      })
      .collect();
    let rebindings: Vec<_> = self
      .inputs
      .iter()
      .zip(&binders)
      .zip(&arguments)
      .map(|((input, binder), argument)| {
        let cfgs = &input.cfgs;
        quote! {
          #(#cfgs)*
          let $ #binder = $d #argument;
        }
      })
      .collect();
    let definition = quote! {
      macro_rules! __vitrina_define_ctor {
        ($d:tt, $body:expr, #(#binder_patterns)* #(#capture_patterns)*) => {
          #(#callees)*
          macro_rules! __vitrina_run_ctor {
            (#(#argument_patterns)*) => {{
              #(#rebindings)*
              $body
            }};
          }
        };
      }
      __vitrina_define_ctor!($, { #body }, #(#bindings,)* #(#capture_args)*);
    };
    let call = quote!(__vitrina_run_ctor!(#(#sources,)*));
    (definition, call)
  }
}
