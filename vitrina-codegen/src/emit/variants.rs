//! The enum whose variants hold structs, and the structs.
//!
//! A struct is written as an item with `#[derive(View)]` on it, so that the user's derives, the
//! attributes of its fields and its `#[view(...)]` read it as they would one written by hand.

use proc_macro2::{Group, Ident, Span, TokenStream, TokenTree};
use quote::{ToTokens, quote};
use syn::{
  Attribute, Field, Fields, GenericParam, Generics, ItemEnum, Lifetime, Macro, Path, Token,
  WhereClause, WherePredicate,
  ext::IdentExt,
  parse::Parse,
  punctuated::Punctuated,
  visit::{self, Visit},
};

use super::{is_builtin, select_attrs, ty_generics_tokens, write_selected};
use crate::{
  ModelError,
  model::{
    VariantStructSpec, VariantStructs, follows_apostrophe, follows_path_separator,
    precedes_path_separator,
  },
};

/// The derives of the enum that its structs take. Any other may need helper attributes.
const INHERITED_DERIVES: [&str; 8] = [
  "Clone",
  "Copy",
  "Debug",
  "PartialEq",
  "Eq",
  "PartialOrd",
  "Ord",
  "Hash",
];

/// The lint levels that a struct takes. An `expect` stays on the enum alone, since a struct need
/// not trip the lint.
const LINT_LEVELS: [&str; 4] = ["allow", "warn", "deny", "forbid"];

impl VariantStructs {
  /// Emits the enum, each variant with named fields now around a struct, and then the structs.
  ///
  /// # Errors
  ///
  /// The first rule a variant breaks; see [`check`](Self::check).
  pub fn emit_item(&self) -> Result<TokenStream, ModelError> {
    self.check()?;
    let item = self.item();
    let generics = generics_without_self(item);
    let mut variants = Vec::with_capacity(item.variants.len());
    let mut structs = Vec::new();
    for (index, variant) in item.variants.iter().enumerate() {
      let Fields::Named(fields) = &variant.fields else {
        variants.push(variant.to_token_stream());
        continue;
      };
      let fields: Vec<Field> = fields
        .named
        .iter()
        .map(|field| Field {
          ty: without_self(&field.ty, item),
          ..field.clone()
        })
        .collect();
      let generics = struct_generics(&generics, &fields);
      let name = self.struct_ident(index);

      let attrs = &variant.attrs;
      let ident = &variant.ident;
      let args = ty_generics_tokens(&generics);
      let discriminant = variant
        .discriminant
        .as_ref()
        .map(|(eq, value)| quote!(#eq #value));
      variants.push(quote!(#(#attrs)* #ident(#name #args) #discriminant));

      let head = self.struct_head(attrs, self.spec(index), ident.span());
      let vis = &item.vis;
      let where_clause = &generics.where_clause;
      structs.push(quote! {
        #head
        #vis struct #name #generics #where_clause {
          #(#fields,)*
        }
      });
    }

    let ItemEnum {
      attrs,
      vis,
      enum_token,
      ident,
      generics,
      ..
    } = item;
    let where_clause = &generics.where_clause;
    Ok(quote! {
      #(#attrs)*
      #vis #enum_token #ident #generics #where_clause {
        #(#variants,)*
      }
      #(#structs)*
    })
  }

  /// The attributes of a struct: the `cfg`s of the enum and the variant, the variant's docs, the
  /// derives, the lint levels of both, and `#[view(...)]`. `span` is the variant's name, where
  /// rustc reports what the struct's `View` cannot do.
  fn struct_head(
    &self,
    variant_attrs: &[Attribute],
    spec: &VariantStructSpec,
    span: Span,
  ) -> TokenStream {
    let enum_attrs = &self.item().attrs;
    let enum_cfgs = copied(enum_attrs, &["cfg"]);
    let cfgs_and_docs = copied(variant_attrs, &["cfg", "doc"]);
    let enum_lints = copied(enum_attrs, &LINT_LEVELS);
    let lints = copied(variant_attrs, &LINT_LEVELS);
    let derives = self.struct_derives(spec, span);

    let crate_option = self.crate_path().map(|path| quote!(crate = #path,));
    let view = match spec.view().or(self.view()) {
      Some(view) => view.clone(),
      None => quote!(new(vis = pub(crate))),
    };
    quote! {
      #(#enum_cfgs)*
      #(#cfgs_and_docs)*
      #derives
      #(#enum_lints)*
      #(#lints)*
      #[view(#crate_option #view)]
    }
  }

  /// The derives a struct takes from the enum, each under its `cfg_attr`, then those asked for,
  /// then `View`.
  fn struct_derives(&self, spec: &VariantStructSpec, span: Span) -> TokenStream {
    let mut derives: Vec<Path> = Vec::new();
    let mut conditional = Vec::new();
    for (cond, meta) in select_attrs(&self.item().attrs, &|meta| {
      is_builtin(meta.path(), "derive")
    }) {
      // rustc reports a malformed `derive` on the enum, which keeps it.
      let Ok(paths) = meta
        .require_list()
        .and_then(|list| list.parse_args_with(Punctuated::<Path, Token![,]>::parse_terminated))
      else {
        continue;
      };
      let paths = paths.into_iter().filter(|path| {
        path
          .segments
          .last()
          .is_some_and(|segment| INHERITED_DERIVES.iter().any(|name| segment.ident == *name))
      });
      match cond {
        None => derives.extend(paths),
        Some(cond) => {
          let paths: Vec<Path> = paths.collect();
          if !paths.is_empty() {
            conditional.push(quote!(#[cfg_attr(#cond, derive(#(#paths),*))]));
          }
        }
      }
    }
    for path in self.derives().iter().chain(spec.derives()) {
      if !derives.contains(path) {
        derives.push(path.clone());
      }
    }

    let runtime = match self.crate_path() {
      Some(path) => path.to_token_stream(),
      None => quote!(::vitrina),
    };
    let view = located_at(quote!(#runtime::View), span);
    quote! {
      #[derive(#(#derives,)* #view)]
      #(#conditional)*
    }
  }
}

/// The attributes of `attrs` with one of `names`, each under its `cfg_attr`.
fn copied(attrs: &[Attribute], names: &[&str]) -> Vec<TokenStream> {
  write_selected(select_attrs(attrs, &|meta| {
    names.iter().any(|name| is_builtin(meta.path(), name))
  }))
}

/// `tokens`, reported at `span` and resolved where they were.
fn located_at(tokens: TokenStream, span: Span) -> TokenStream {
  tokens
    .into_iter()
    .map(|mut token| {
      if let TokenTree::Group(group) = &token {
        token = regroup(group, located_at(group.stream(), span));
      }
      token.set_span(token.span().located_at(span));
      token
    })
    .collect()
}

fn regroup(group: &Group, stream: TokenStream) -> TokenTree {
  let mut out = Group::new(group.delimiter(), stream);
  out.set_span(group.span());
  TokenTree::Group(out)
}

/// `node`, a part of the enum, with `Self` written out as the enum: in a struct, `Self` would be
/// the struct.
fn without_self<T: Clone + Parse + ToTokens>(node: &T, item: &ItemEnum) -> T {
  let ident = &item.ident;
  let args = ty_generics_tokens(&item.generics);
  // A turbofish stands in a type and in an expression, such as an array's length.
  let name = if args.is_empty() {
    quote!(#ident)
  } else {
    quote!(#ident::#args)
  };
  let mut found = false;
  let tokens = write_self_as(node.to_token_stream(), &name, &mut found);
  if found {
    syn::parse2(tokens).unwrap_or_else(|_| node.clone())
  } else {
    node.clone()
  }
}

fn write_self_as(tokens: TokenStream, name: &TokenStream, found: &mut bool) -> TokenStream {
  let mut out = TokenStream::new();
  for token in tokens {
    match token {
      TokenTree::Ident(ident) if ident == "Self" => {
        *found = true;
        out.extend(located_at(name.clone(), ident.span()));
      }
      TokenTree::Group(group) => {
        out.extend([regroup(&group, write_self_as(group.stream(), name, found))]);
      }
      token => out.extend([token]),
    }
  }
  out
}

/// The enum's generics, with `Self` written out in their bounds.
fn generics_without_self(item: &ItemEnum) -> Generics {
  let mut generics = item.generics.clone();
  for param in &mut generics.params {
    *param = without_self(param, item);
  }
  if let Some(clause) = &mut generics.where_clause {
    for predicate in &mut clause.predicates {
      *predicate = without_self(predicate, item);
    }
  }
  generics
}

fn contains_self(tokens: TokenStream) -> bool {
  tokens.into_iter().any(|token| match token {
    TokenTree::Ident(ident) => ident == "Self",
    TokenTree::Group(group) => contains_self(group.stream()),
    TokenTree::Punct(_) | TokenTree::Literal(_) => false,
  })
}

/// Refuses an enum that declares a type parameter with the enum's own name when a generated struct
/// rewrites `Self` in a field or in a copied bound, default, or `where` predicate: in the struct,
/// the parameter would hide the enum (E0109).
pub(crate) fn check_variant_self_hidden_by_param(item: &ItemEnum) -> Result<(), ModelError> {
  let Some(type_param) = item
    .generics
    .type_params()
    .find(|param| param.ident.unraw() == item.ident.unraw())
  else {
    return Ok(());
  };
  let refuse = || {
    Err(ModelError::new(
      crate::Site::item(),
      crate::Rule::VariantSelfHiddenByParam(type_param.ident.clone()),
    ))
  };
  let rewritten_generics = generics_without_self(item);
  for variant in &item.variants {
    let Fields::Named(fields) = &variant.fields else {
      continue;
    };
    if fields
      .named
      .iter()
      .any(|field| contains_self(field.ty.to_token_stream()))
    {
      return refuse();
    }
    let mut uses = Uses::new(&rewritten_generics);
    for field in &fields.named {
      uses.visit_type(&field.ty);
    }
    let taken = uses.used;
    let names_only_taken = |visit: &dyn Fn(&mut Uses<'_>)| {
      let mut uses = Uses::new(&rewritten_generics);
      visit(&mut uses);
      uses
        .used
        .iter()
        .zip(&taken)
        .all(|(used, taken)| !used || *taken)
    };
    for ((orig, rew), &is_taken) in item
      .generics
      .params
      .iter()
      .zip(&rewritten_generics.params)
      .zip(&taken)
    {
      if !is_taken {
        continue;
      }
      if let (GenericParam::Type(orig_p), GenericParam::Type(rew_p)) = (orig, rew) {
        for (orig_b, rew_b) in orig_p.bounds.iter().zip(&rew_p.bounds) {
          if contains_self(orig_b.to_token_stream())
            && names_only_taken(&|u| u.visit_type_param_bound(rew_b))
          {
            return refuse();
          }
        }
      }
    }
    let mut trailing = true;
    for ((orig, rew), &is_taken) in item
      .generics
      .params
      .iter()
      .zip(&rewritten_generics.params)
      .zip(&taken)
      .rev()
    {
      if !is_taken {
        continue;
      }
      match (orig, rew) {
        (GenericParam::Lifetime(_), _) => {}
        (GenericParam::Type(orig_p), GenericParam::Type(rew_p)) => {
          let kept = trailing
            && rew_p
              .default
              .as_ref()
              .is_some_and(|(_, d)| names_only_taken(&|u| u.visit_type(d)));
          if kept
            && orig_p
              .default
              .as_ref()
              .is_some_and(|(_, d)| contains_self(d.to_token_stream()))
          {
            return refuse();
          }
          trailing = kept;
        }
        (GenericParam::Const(orig_p), GenericParam::Const(rew_p)) => {
          let kept = trailing
            && rew_p
              .default
              .as_ref()
              .is_some_and(|(_, d)| names_only_taken(&|u| u.visit_expr(d)));
          if kept
            && orig_p
              .default
              .as_ref()
              .is_some_and(|(_, d)| contains_self(d.to_token_stream()))
          {
            return refuse();
          }
          trailing = kept;
        }
        _ => {}
      }
    }
    let orig_preds = item
      .generics
      .where_clause
      .iter()
      .flat_map(|clause| &clause.predicates);
    let rew_preds = rewritten_generics
      .where_clause
      .iter()
      .flat_map(|clause| &clause.predicates);
    for (orig_pred, rew_pred) in orig_preds.zip(rew_preds) {
      let (WherePredicate::Type(orig_t), WherePredicate::Type(rew_t)) = (orig_pred, rew_pred)
      else {
        continue;
      };
      if !names_only_taken(&|u| u.visit_type(&rew_t.bounded_ty)) {
        continue;
      }
      let mut any_kept = false;
      let mut kept_has_self = false;
      for (orig_b, rew_b) in orig_t.bounds.iter().zip(&rew_t.bounds) {
        if names_only_taken(&|u| u.visit_type_param_bound(rew_b)) {
          any_kept = true;
          if contains_self(orig_b.to_token_stream()) {
            kept_has_self = true;
          }
        }
      }
      if any_kept && (kept_has_self || contains_self(orig_t.bounded_ty.to_token_stream())) {
        return refuse();
      }
    }
  }
  Ok(())
}

/// Refuses a variant whose `#[cfg]`-gated fields alone use a type or lifetime parameter of `item`:
/// a macro cannot evaluate `#[cfg]`, so turning the gate off would leave the generated struct with
/// an unused parameter (E0392).
pub(crate) fn check_variant_cfg_only_params(
  item: &ItemEnum,
  variant_index: usize,
  variant_ident: &Ident,
  fields: &syn::FieldsNamed,
) -> Result<(), ModelError> {
  if item.generics.params.is_empty() {
    return Ok(());
  }
  let mut ungated = Uses::new(&item.generics);
  let mut gated_fields: Vec<(&Field, syn::Type)> = Vec::new();
  for field in &fields.named {
    let ty = without_self(&field.ty, item);
    let is_gated = !select_attrs(&field.attrs, &|meta| is_builtin(meta.path(), "cfg")).is_empty();
    if is_gated {
      gated_fields.push((field, ty));
    } else {
      ungated.visit_type(&ty);
    }
  }
  for (field, ty) in gated_fields {
    let mut field_uses = Uses::new(&item.generics);
    field_uses.visit_type(&ty);
    for (param, (&used_here, &used_ungated)) in item
      .generics
      .params
      .iter()
      .zip(field_uses.used.iter().zip(&ungated.used))
    {
      if !used_here || used_ungated {
        continue;
      }
      let param_name = match param {
        GenericParam::Type(p) => p.ident.to_string(),
        GenericParam::Lifetime(p) => p.lifetime.to_string(),
        GenericParam::Const(_) => continue,
      };
      let field_ident = field.ident.clone().unwrap_or_else(|| variant_ident.clone());
      return Err(ModelError::new(
        crate::Site::variant(variant_index, variant_ident.clone()),
        crate::Rule::VariantCfgOnlyParam(field_ident, param_name),
      ));
    }
  }
  Ok(())
}

/// The generics of a struct with `fields`: the parameters its fields use, since rustc refuses one
/// that no field uses, and of their bounds, defaults and predicates those that name no other
/// parameter.
fn struct_generics(generics: &Generics, fields: &[Field]) -> Generics {
  let mut uses = Uses::new(generics);
  for field in fields {
    uses.visit_type(&field.ty);
  }
  let taken = uses.used;
  let names_only_taken = |visit: &dyn Fn(&mut Uses<'_>)| {
    let mut uses = Uses::new(generics);
    visit(&mut uses);
    uses
      .used
      .iter()
      .zip(&taken)
      .all(|(used, taken)| !used || *taken)
  };

  let mut params: Vec<GenericParam> = generics
    .params
    .iter()
    .zip(&taken)
    .filter(|(_, taken)| **taken)
    .map(|(param, _)| param.clone())
    .collect();
  for param in &mut params {
    match param {
      GenericParam::Lifetime(param) => {
        param.bounds = param
          .bounds
          .iter()
          .filter(|bound| names_only_taken(&|uses| uses.visit_lifetime(bound)))
          .cloned()
          .collect();
      }
      GenericParam::Type(param) => {
        param.bounds = param
          .bounds
          .iter()
          .filter(|bound| names_only_taken(&|uses| uses.visit_type_param_bound(bound)))
          .cloned()
          .collect();
      }
      GenericParam::Const(_) => {}
    }
  }
  // Defaults are trailing, so one that is dropped takes those before it along.
  let mut trailing = true;
  for param in params.iter_mut().rev() {
    match param {
      GenericParam::Lifetime(_) => {}
      GenericParam::Type(param) => {
        param.default = param
          .default
          .take()
          .filter(|(_, default)| trailing && names_only_taken(&|uses| uses.visit_type(default)));
        trailing = param.default.is_some();
      }
      GenericParam::Const(param) => {
        param.default = param
          .default
          .take()
          .filter(|(_, default)| trailing && names_only_taken(&|uses| uses.visit_expr(default)));
        trailing = param.default.is_some();
      }
    }
  }

  let predicates: Punctuated<WherePredicate, Token![,]> = generics
    .where_clause
    .iter()
    .flat_map(|clause| &clause.predicates)
    .filter_map(|predicate| {
      let mut predicate = predicate.clone();
      let holds = match &mut predicate {
        WherePredicate::Lifetime(predicate) => {
          predicate.bounds = predicate
            .bounds
            .iter()
            .filter(|bound| names_only_taken(&|uses| uses.visit_lifetime(bound)))
            .cloned()
            .collect();
          !predicate.bounds.is_empty()
            && names_only_taken(&|uses| uses.visit_lifetime(&predicate.lifetime))
        }
        WherePredicate::Type(predicate) => {
          predicate.bounds = predicate
            .bounds
            .iter()
            .filter(|bound| names_only_taken(&|uses| uses.visit_type_param_bound(bound)))
            .cloned()
            .collect();
          !predicate.bounds.is_empty()
            && names_only_taken(&|uses| uses.visit_type(&predicate.bounded_ty))
        }
        // A kind of predicate that syn adds later.
        _ => false,
      };
      holds.then_some(predicate)
    })
    .collect();
  Generics {
    lt_token: None,
    params: params.into_iter().collect(),
    gt_token: None,
    where_clause: (!predicates.is_empty()).then(|| WhereClause {
      where_token: Default::default(),
      predicates,
    }),
  }
}

/// Which parameters of `generics` the visited syntax names. In the tokens of a macro every
/// identifier that may be a parameter counts.
struct Uses<'g> {
  generics: &'g Generics,
  used: Vec<bool>,
}

impl<'g> Uses<'g> {
  fn new(generics: &'g Generics) -> Self {
    Self {
      generics,
      used: vec![false; generics.params.len()],
    }
  }

  fn mark(&mut self, is_named: impl Fn(&GenericParam) -> bool) {
    for (param, used) in self.generics.params.iter().zip(&mut self.used) {
      *used |= is_named(param);
    }
  }

  fn mark_lifetime(&mut self, ident: &Ident) {
    self.mark(|param| match param {
      GenericParam::Lifetime(param) => param.lifetime.ident.unraw() == ident.unraw(),
      GenericParam::Type(_) | GenericParam::Const(_) => false,
    });
  }

  fn mark_const(&mut self, ident: &Ident) {
    self.mark(|param| match param {
      GenericParam::Const(param) => param.ident.unraw() == ident.unraw(),
      GenericParam::Lifetime(_) | GenericParam::Type(_) => false,
    });
  }

  /// Marks the parameter that `ident` names as the first segment of a path. A const parameter is
  /// a value, which no path goes on from.
  fn mark_path_head(&mut self, ident: &Ident, goes_on: bool) {
    self.mark(|param| match param {
      GenericParam::Lifetime(_) => false,
      GenericParam::Type(param) => param.ident.unraw() == ident.unraw(),
      GenericParam::Const(param) => !goes_on && param.ident.unraw() == ident.unraw(),
    });
  }
}

impl<'ast> Visit<'ast> for Uses<'_> {
  fn visit_lifetime(&mut self, lifetime: &'ast Lifetime) {
    self.mark_lifetime(&lifetime.ident);
  }

  fn visit_expr_path(&mut self, expr: &'ast syn::ExprPath) {
    if expr.qself.is_none() && expr.path.leading_colon.is_none() && expr.path.segments.len() == 1 {
      for attr in &expr.attrs {
        self.visit_attribute(attr);
      }
      let segment = &expr.path.segments[0];
      if segment.arguments.is_empty() {
        self.mark_const(&segment.ident);
      }
      self.visit_path_arguments(&segment.arguments);
      return;
    }
    visit::visit_expr_path(self, expr);
  }

  fn visit_path(&mut self, path: &'ast Path) {
    if path.leading_colon.is_none() {
      if let Some(segment) = path.segments.first() {
        self.mark_path_head(&segment.ident, path.segments.len() > 1);
      }
    }
    visit::visit_path(self, path);
  }

  fn visit_macro(&mut self, mac: &'ast Macro) {
    self.visit_token_stream(&mac.tokens);
  }

  fn visit_token_stream(&mut self, tokens: &'ast TokenStream) {
    self.mark_tokens(tokens.clone());
  }
}

impl Uses<'_> {
  fn mark_tokens(&mut self, tokens: TokenStream) {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    for (index, token) in tokens.iter().enumerate() {
      match token {
        TokenTree::Ident(ident) if follows_apostrophe(&tokens, index) => self.mark_lifetime(ident),
        TokenTree::Ident(ident) if !follows_path_separator(&tokens, index) => {
          self.mark_path_head(ident, precedes_path_separator(&tokens, index));
        }
        TokenTree::Group(group) => self.mark_tokens(group.stream()),
        TokenTree::Ident(_) | TokenTree::Punct(_) | TokenTree::Literal(_) => {}
      }
    }
  }
}
