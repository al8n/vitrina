//! One generated method, assembled from its parts: the attributes and docs the field gives it, its
//! signature and its body.

use proc_macro2::{Ident, TokenStream};
use quote::{ToTokens, quote};
use syn::Visibility;

use crate::model::CommonOptions;

/// What a method takes as `self`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Receiver {
  /// No receiver: an associated function such as `new` or `try_from_str`.
  None,
  /// `&self`.
  Ref,
  /// `&'__vitrina self`: the receiver of a method whose where-clause names its lifetime.
  RefNamed,
  /// `&mut self`.
  Mut,
  /// `&'__vitrina mut self`: the receiver of a method whose where-clause names its lifetime.
  MutNamed,
  /// `self`.
  Value,
  /// `mut self`.
  MutValue,
}

impl ToTokens for Receiver {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    match self {
      Self::None => {}
      Self::Ref => quote!(&self).to_tokens(tokens),
      Self::RefNamed => {
        let lifetime = syn::Lifetime::new(
          crate::model::GeneratedParam::Lifetime.name(),
          proc_macro2::Span::call_site(),
        );
        quote!(&#lifetime self).to_tokens(tokens);
      }
      Self::Mut => quote!(&mut self).to_tokens(tokens),
      Self::MutNamed => {
        let lifetime = syn::Lifetime::new(
          crate::model::GeneratedParam::Lifetime.name(),
          proc_macro2::Span::call_site(),
        );
        quote!(&#lifetime mut self).to_tokens(tokens);
      }
      Self::Value => quote!(self).to_tokens(tokens),
      Self::MutValue => quote!(mut self).to_tokens(tokens),
    }
  }
}

/// A method of an inherent impl.
pub(crate) struct Method<'a> {
  /// The field's `cfg`s: every method of a field carries them.
  pub cfgs: &'a [TokenStream],
  /// The lines of the documentation, without the `///`.
  pub docs: Vec<String>,
  /// Attributes written after the docs: the field's `#[deprecated]`, then the spec's own.
  pub attrs: Vec<TokenStream>,
  /// The method's visibility.
  pub vis: &'a Visibility,
  /// Whether the method is a `const fn`.
  pub constness: bool,
  /// The method's name.
  pub name: Ident,
  /// Method-level generic parameters, such as `<__VitrinaI>` or `<'__vitrina>`, or nothing.
  pub generics: TokenStream,
  /// What the method takes as `self`.
  pub receiver: Receiver,
  /// The parameters after `self` (or all parameters when `receiver` is `None`).
  pub params: TokenStream,
  /// The return type, as `-> T`, or nothing.
  pub ret: TokenStream,
  /// The method's where-predicates.
  pub predicates: Vec<TokenStream>,
  /// The body, without its braces.
  pub body: TokenStream,
}

impl ToTokens for Method<'_> {
  fn to_tokens(&self, tokens: &mut TokenStream) {
    let Self {
      cfgs,
      attrs,
      vis,
      name,
      generics,
      receiver,
      params,
      ret,
      body,
      ..
    } = self;
    let docs = doc_attrs(&self.docs);
    let constness = self.constness.then(|| quote!(const));
    let param_list = match receiver {
      Receiver::None => quote!(#params),
      receiver => quote!(#receiver, #params),
    };
    let predicates = (!self.predicates.is_empty()).then(|| {
      let predicates = &self.predicates;
      quote!(where #(#predicates),*)
    });
    quote! {
      #(#cfgs)*
      #docs
      #(#attrs)*
      #vis #constness fn #name #generics (#param_list) #ret #predicates {
        #body
      }
    }
    .to_tokens(tokens);
  }
}

/// Writes the lines as `#[doc = " line"]` attributes, which `///` also gives. An empty line is an
/// empty doc line.
pub(crate) fn doc_attrs(lines: &[String]) -> TokenStream {
  let attrs = lines.iter().map(|line| {
    let text = if line.is_empty() {
      String::new()
    } else {
      format!(" {line}")
    };
    quote!(#[doc = #text])
  });
  quote!(#(#attrs)*)
}

/// The documentation of a field's method: the field's own docs first, then a blank line if there
/// were any, then the entry's `doc`, or `summary` if it has none.
pub(crate) fn method_docs(
  field_docs: &[String],
  common: &CommonOptions,
  summary: String,
) -> Vec<String> {
  let mut lines = field_docs.to_vec();
  if !lines.is_empty() {
    lines.push(String::new());
  }
  match common.doc() {
    Some(doc) => lines.extend(doc.lines().map(str::to_owned)),
    None => lines.push(summary),
  }
  lines
}
