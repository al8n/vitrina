//! The item itself, for the mode that writes it: attributes, derives and docs, and the fields or
//! variants with their own docs, `cfg`s and attributes. Fields keep their privacy: the item never
//! changes a field's visibility, so a field is written with none.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Attribute, Path};

use super::method::doc_attrs;
use crate::model::{
  EnumModel, FieldIdent, FieldModel, StructModel, StructShape, VariantModel, VariantShape,
};

/// Writes the struct's definition.
pub(super) fn struct_item(model: &StructModel) -> TokenStream {
  let head = item_head(model.docs(), model.derives(), model.item_attrs());
  let vis = model.vis();
  let ident = model.ident();
  let generics = model.generics();
  let where_clause = &generics.where_clause;
  let fields = model.fields().iter().map(field);
  match model.shape() {
    StructShape::Named => quote! {
      #head
      #vis struct #ident #generics #where_clause {
        #(#fields,)*
      }
    },
    StructShape::Tuple => quote! {
      #head
      #vis struct #ident #generics (#(#fields,)*) #where_clause;
    },
    StructShape::Unit => quote! {
      #head
      #vis struct #ident #generics #where_clause;
    },
  }
}

/// Writes the enum's definition.
pub(super) fn enum_item(model: &EnumModel) -> TokenStream {
  let head = item_head(model.docs(), model.derives(), model.item_attrs());
  let vis = model.vis();
  let ident = model.ident();
  let generics = model.generics();
  let where_clause = &generics.where_clause;
  let variants = model.variants().iter().map(variant);
  quote! {
    #head
    #vis enum #ident #generics #where_clause {
      #(#variants,)*
    }
  }
}

/// The docs, the derive and the attributes of an item, in that order: a helper attribute of a
/// derive may not come before it.
fn item_head(docs: &[String], derives: &[Path], attrs: &[Attribute]) -> TokenStream {
  let docs = doc_attrs(docs);
  let derives = (!derives.is_empty()).then(|| quote!(#[derive(#(#derives),*)]));
  quote! {
    #docs
    #derives
    #(#attrs)*
  }
}

/// A field: its `cfg`s, docs and attributes, then its name and type.
fn field(field: &FieldModel) -> TokenStream {
  let cfgs = field.cfgs();
  let docs = doc_attrs(field.docs());
  let attrs = field.attrs();
  let ty = field.ty();
  let name = match field.ident() {
    FieldIdent::Named(name) => Some(quote!(#name:)),
    FieldIdent::Index(_) => None,
  };
  quote! {
    #(#cfgs)*
    #docs
    #(#attrs)*
    #name #ty
  }
}

/// A variant: its `cfg`s, docs and attributes, then its name and its fields.
fn variant(variant: &VariantModel) -> TokenStream {
  let cfgs = variant.cfgs();
  let docs = doc_attrs(variant.docs());
  let attrs = variant.attrs();
  let ident = variant.ident();
  let payload = match variant.shape() {
    VariantShape::Unit => TokenStream::new(),
    VariantShape::Tuple(types) => quote!((#(#types),*)),
    VariantShape::Named(fields) => {
      let names = fields.iter().map(|(name, _)| name);
      let types = fields.iter().map(|(_, ty)| ty);
      quote!({ #(#names: #types),* })
    }
  };
  quote! {
    #(#cfgs)*
    #docs
    #(#attrs)*
    #ident #payload
  }
}
