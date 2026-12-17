//! The model's tests: merging, the rules, the shape data and the accessors.

use proc_macro2::{Ident, Span};
use syn::Type;

use super::{FieldIdent, FieldModel, StructModel, StructShape};
use crate::{ModelError, Rule, Site};

mod accessors;
mod canonical;
mod generics;
mod merge;
mod rules;
mod strings;
mod words;

fn ident(name: &str) -> Ident {
  Ident::new(name, Span::call_site())
}

/// A named field.
fn field(name: &str, ty: Type) -> FieldModel {
  FieldModel::new(FieldIdent::Named(ident(name)), ty)
}

/// A named struct `S` with `fields`.
fn model(fields: Vec<FieldModel>) -> StructModel {
  StructModel::new(ident("S"), StructShape::Named).with_fields(fields)
}

/// The rule of a refusal, which must be one.
#[track_caller]
fn rule_of<T: core::fmt::Debug>(result: Result<T, ModelError>) -> Rule {
  result.unwrap_err().rule().clone()
}

/// The refusal, which must be one.
#[track_caller]
fn refusal<T: core::fmt::Debug>(result: Result<T, ModelError>) -> (Site, Rule) {
  result.unwrap_err().into_parts()
}
