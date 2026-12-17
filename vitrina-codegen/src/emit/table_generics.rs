//! Parameter references in map and set table types, read from the original syntax tree.

use proc_macro2::{Ident, TokenStream};
use syn::{
  Expr, Generics, Path, Type, TypeParamBound,
  ext::IdentExt,
  visit::{self, Visit},
};

/// Whether `ty` can depend on one of the item's parameters. Opaque syntax is conservative only
/// when the item has parameters; macro tokens and attributes are never inspected.
pub(super) fn mentions(ty: &Type, generics: &Generics) -> bool {
  if generics.params.is_empty() {
    return false;
  }
  let mut finder = Finder {
    generics,
    found: false,
  };
  finder.visit_type(ty);
  finder.found
}

struct Finder<'a> {
  generics: &'a Generics,
  found: bool,
}

impl Finder<'_> {
  fn type_parameter(&self, ident: &Ident) -> bool {
    let name = ident.unraw();
    self
      .generics
      .type_params()
      .any(|param| param.ident.unraw() == name)
  }

  fn const_parameter(&self, ident: &Ident) -> bool {
    let name = ident.unraw();
    self
      .generics
      .const_params()
      .any(|param| param.ident.unraw() == name)
  }

  fn parameter(&self, ident: &Ident) -> bool {
    self.type_parameter(ident) || self.const_parameter(ident)
  }

  fn path(&mut self, path: &Path, type_root: bool) {
    if path.leading_colon.is_none()
      && path.segments.first().is_some_and(|segment| {
        segment.ident == "Self"
          || self.const_parameter(&segment.ident)
          || (type_root && self.type_parameter(&segment.ident))
      })
    {
      self.found = true;
    }
    if !self.found {
      for segment in &path.segments {
        self.visit_path_arguments(&segment.arguments);
      }
    }
  }
}

impl<'ast> Visit<'ast> for Finder<'_> {
  fn visit_path(&mut self, path: &'ast Path) {
    self.path(path, true);
  }

  fn visit_expr_path(&mut self, expr: &'ast syn::ExprPath) {
    if let Some(qself) = &expr.qself {
      self.visit_type(&qself.ty);
    }
    self.path(&expr.path, expr.path.segments.len() > 1);
  }

  fn visit_lifetime(&mut self, lifetime: &'ast syn::Lifetime) {
    let name = lifetime.ident.unraw();
    self.found |= self
      .generics
      .lifetimes()
      .any(|param| param.lifetime.ident.unraw() == name);
  }

  fn visit_type(&mut self, ty: &'ast Type) {
    match ty {
      Type::Array(_)
      | Type::FnPtr(_)
      | Type::Group(_)
      | Type::ImplTrait(_)
      | Type::Infer(_)
      | Type::Macro(_)
      | Type::Never(_)
      | Type::Paren(_)
      | Type::Path(_)
      | Type::Ptr(_)
      | Type::Reference(_)
      | Type::Slice(_)
      | Type::TraitObject(_)
      | Type::Tuple(_) => {
        visit::visit_type(self, ty);
      }
      _ => self.found = true,
    }
  }

  fn visit_expr(&mut self, expr: &'ast Expr) {
    match expr {
      Expr::Array(_)
      | Expr::Assign(_)
      | Expr::Async(_)
      | Expr::Await(_)
      | Expr::Binary(_)
      | Expr::Block(_)
      | Expr::Break(_)
      | Expr::Call(_)
      | Expr::Cast(_)
      | Expr::Closure(_)
      | Expr::Const(_)
      | Expr::Continue(_)
      | Expr::Field(_)
      | Expr::ForLoop(_)
      | Expr::Group(_)
      | Expr::If(_)
      | Expr::Index(_)
      | Expr::Infer(_)
      | Expr::Let(_)
      | Expr::Lit(_)
      | Expr::Loop(_)
      | Expr::Macro(_)
      | Expr::Match(_)
      | Expr::MethodCall(_)
      | Expr::Paren(_)
      | Expr::Path(_)
      | Expr::Range(_)
      | Expr::RawAddr(_)
      | Expr::Reference(_)
      | Expr::Repeat(_)
      | Expr::Return(_)
      | Expr::Struct(_)
      | Expr::Try(_)
      | Expr::TryBlock(_)
      | Expr::Tuple(_)
      | Expr::Unary(_)
      | Expr::Unsafe(_)
      | Expr::While(_)
      | Expr::Yield(_) => {
        visit::visit_expr(self, expr);
      }
      _ => self.found = true,
    }
  }

  fn visit_generic_argument(&mut self, arg: &'ast syn::GenericArgument) {
    match arg {
      syn::GenericArgument::Lifetime(_)
      | syn::GenericArgument::Type(_)
      | syn::GenericArgument::Const(_)
      | syn::GenericArgument::AssocType(_)
      | syn::GenericArgument::AssocConst(_)
      | syn::GenericArgument::Constraint(_) => {
        visit::visit_generic_argument(self, arg);
      }
      _ => self.found = true,
    }
  }

  fn visit_type_param_bound(&mut self, bound: &'ast TypeParamBound) {
    match bound {
      TypeParamBound::Trait(_)
      | TypeParamBound::Lifetime(_)
      | TypeParamBound::PreciseCapture(_) => {
        visit::visit_type_param_bound(self, bound);
      }
      _ => self.found = true,
    }
  }

  fn visit_captured_param(&mut self, param: &'ast syn::CapturedParam) {
    match param {
      syn::CapturedParam::Ident(ident) => self.found |= self.parameter(ident),
      syn::CapturedParam::Lifetime(lifetime) => self.visit_lifetime(lifetime),
      _ => self.found = true,
    }
  }

  fn visit_macro(&mut self, _: &'ast syn::Macro) {
    self.found = true;
  }

  fn visit_token_stream(&mut self, _: &'ast TokenStream) {
    self.found = true;
  }

  fn visit_attribute(&mut self, _: &'ast syn::Attribute) {}
  fn visit_label(&mut self, _: &'ast syn::Label) {}
  fn visit_expr_continue(&mut self, _: &'ast syn::ExprContinue) {}

  fn visit_expr_break(&mut self, expr: &'ast syn::ExprBreak) {
    if let Some(value) = &expr.expr {
      self.visit_expr(value);
    }
  }
}

#[cfg(test)]
mod tests;
