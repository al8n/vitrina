//! Method-name and constructor-parameter collision detection across structs and enums.
//!
//! Mirrors `vitrina-codegen`'s method naming so collisions after affixes (such as fields `x` with
//! `ref` and `x_ref`), constructors, `default_<field>` / `DEFAULT_<FIELD>`, `vec` rows, enum
//! helpers, and constructor `args(...)` parameters are refused at parse time with spans and error
//! messages naming both sites.

use proc_macro2::{Ident, Span};
use syn::{Fields, Token, Variant, ext::IdentExt, punctuated::Punctuated};
use vitrina_codegen::{
  CommonOptions, Conversion, CtorRole, EntrySite, EnumModel, Family, FieldIdent, FieldModel,
  FieldShape, ModelError, NameCollision, Rule, Site, StructModel, StructShape, VariantFamily,
  VariantModel, VecKey,
};

use crate::{
  spans::{SpanMap, TargetKey, vec_span_word},
  value,
};

/// Rust keywords (strict, reserved, and edition 2024's `gen`). Matches `vitrina-codegen`'s naming.
const KEYWORDS: &[&str] = &[
  "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate", "do",
  "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let",
  "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref", "return",
  "self", "Self", "static", "struct", "super", "trait", "true", "try", "type", "typeof", "unsafe",
  "unsized", "use", "virtual", "where", "while", "yield",
];

/// Returns `ident` without any leading `r#`.
pub(crate) fn unraw(ident: &Ident) -> String {
  ident.unraw().to_string()
}

/// Returns `name` as an `Ident`, appending `_` if `name` is a Rust keyword.
pub(crate) fn method_ident(name: &str, span: Span) -> Ident {
  if KEYWORDS.contains(&name) {
    Ident::new(&format!("{name}_"), span)
  } else {
    Ident::new(name, span)
  }
}

/// Returns the method-name stem of `field`, or `None` for an unnamed multi-field tuple field.
pub(crate) fn field_stem(
  field: &FieldModel,
  shape: StructShape,
  field_count: usize,
) -> Option<String> {
  if let Some(rename) = field.rename() {
    return Some(unraw(rename));
  }
  match field.ident() {
    FieldIdent::Named(name) => Some(unraw(name)),
    FieldIdent::Index(_) if shape == StructShape::Tuple && field_count == 1 => {
      Some("inner".to_owned())
    }
    FieldIdent::Index(_) => None,
  }
}

/// Returns the default generated function name `default_<stem>`.
pub(crate) fn default_fn_name(stem: &str) -> String {
  format!("default_{stem}")
}

/// Returns the default generated constant name `DEFAULT_<STEM>`.
pub(crate) fn default_const_name(stem: &str) -> String {
  format!("DEFAULT_{}", stem.to_ascii_uppercase())
}

fn variant_stem(variant: &VariantModel) -> String {
  match variant.rename() {
    Some(rename) => unraw(rename),
    None => heck::ToSnakeCase::to_snake_case(unraw(variant.ident()).as_str()),
  }
}

struct Taken {
  raw_name: String,
  site: Site,
  direct_cfgs: Vec<String>,
  unresolved_cfgs: Vec<String>,
}

struct Registry {
  item_cfgs: Vec<String>,
  taken: Vec<Taken>,
}

impl Registry {
  fn new(item_cfgs: Vec<String>) -> Self {
    Self {
      item_cfgs,
      taken: Vec::new(),
    }
  }

  fn take(
    &mut self,
    name: &Ident,
    site: Site,
    direct_cfgs: Vec<String>,
    unresolved_cfgs: Vec<String>,
    span: Span,
  ) -> syn::Result<()> {
    if value::cfg_groups_contradict(&[&self.item_cfgs, &direct_cfgs, &unresolved_cfgs]) {
      return Ok(());
    }
    let raw_name = unraw(name);
    if let Some(first) = self.taken.iter().find(|taken| {
      if taken.raw_name != raw_name {
        return false;
      }
      let known_true = [
        self.item_cfgs.as_slice(),
        taken.direct_cfgs.as_slice(),
        direct_cfgs.as_slice(),
      ];
      if value::cfg_groups_contradict(&known_true) {
        return false;
      }
      let both_known_active = value::cfg_groups_imply(&known_true, &taken.unresolved_cfgs)
        && value::cfg_groups_imply(&known_true, &unresolved_cfgs);
      if both_known_active {
        return true;
      }
      // Identical non-empty method guards on matching surviving context always collide when active.
      taken.direct_cfgs == direct_cfgs
        && !taken.unresolved_cfgs.is_empty()
        && !unresolved_cfgs.is_empty()
        && !value::cfg_groups_contradict(&[
          self.item_cfgs.as_slice(),
          taken.direct_cfgs.as_slice(),
          direct_cfgs.as_slice(),
          taken.unresolved_cfgs.as_slice(),
          unresolved_cfgs.as_slice(),
        ])
        && value::cfg_groups_imply(
          &[
            self.item_cfgs.as_slice(),
            taken.direct_cfgs.as_slice(),
            direct_cfgs.as_slice(),
            unresolved_cfgs.as_slice(),
          ],
          &taken.unresolved_cfgs,
        )
        && value::cfg_groups_imply(
          &[
            self.item_cfgs.as_slice(),
            taken.direct_cfgs.as_slice(),
            direct_cfgs.as_slice(),
            taken.unresolved_cfgs.as_slice(),
          ],
          &unresolved_cfgs,
        )
    }) {
      let err = ModelError::new(
        site,
        Rule::NameCollision(NameCollision::new(name.clone(), first.site.clone())),
      );
      return Err(syn::Error::new(span, err.to_string()));
    }
    self.taken.push(Taken {
      raw_name,
      site,
      direct_cfgs,
      unresolved_cfgs,
    });
    Ok(())
  }
}

fn field_site(index: usize, field: &FieldModel) -> Site {
  let name = match field.ident() {
    FieldIdent::Named(ident) => Some(ident.clone()),
    FieldIdent::Index(_) => None,
  };
  Site::field(index, name)
}

fn method_span(
  common: &CommonOptions,
  spans: &SpanMap,
  target: TargetKey,
  word: &'static str,
  stem_rename: Option<&Ident>,
) -> Span {
  if let Some(name) = common.name() {
    return name.span();
  }
  if let Some(rename) = common.rename() {
    return rename.span();
  }
  spans
    .lookup_unnamed_entry(target, word)
    .or_else(|| stem_rename.map(Ident::span))
    .unwrap_or_else(|| spans.target_span(target))
}

fn resolve_name(common: &CommonOptions, default_name: &str, fallback_span: Span) -> Ident {
  match (common.name(), common.rename()) {
    (Some(name), _) | (None, Some(name)) => name.clone(),
    (None, None) => method_ident(default_name, fallback_span),
  }
}

/// Checks every generated method, associated constant, and constructor parameter name on a struct
/// for collisions.
pub(crate) fn check_struct(
  model: &StructModel,
  syn_fields: &Fields,
  spans: &SpanMap,
) -> syn::Result<()> {
  let merged_fields = model
    .merge_fields()
    .map_err(|err| spans.map_struct_error(&err, model))?;
  let syn_field_attrs: Vec<&[syn::Attribute]> =
    syn_fields.iter().map(|f| f.attrs.as_slice()).collect();
  let field_count = merged_fields.len();
  let shape = model.shape();
  let item_cfgs = value::direct_cfg_keys(model.item_attrs());
  let mut registry = Registry::new(item_cfgs.clone());

  // 1. Generated default constants and functions (`options::emit`).
  for (index, field) in merged_fields.iter().enumerate() {
    let Some(default) = field.default() else {
      continue;
    };
    let target = TargetKey::Field(index);
    let site = field_site(index, field);
    let fallback_span = spans.target_span(target);
    let stem = field_stem(field, shape, field_count);
    let orig_attrs = syn_field_attrs.get(index).copied().unwrap_or(&[]);
    let direct_cfgs = value::direct_cfg_keys(orig_attrs);

    if let Some(const_spec) = default.constant() {
      let name = match const_spec.common().name() {
        Some(name) => name.clone(),
        None => {
          let stem = stem.as_deref().unwrap_or("");
          method_ident(&default_const_name(stem), fallback_span)
        }
      };
      let span = const_spec
        .common()
        .name()
        .map(Ident::span)
        .or_else(|| spans.lookup(target, "default", 0, Some("const")))
        .unwrap_or(fallback_span);
      let mut unresolved = value::cfg_attr_cfg_keys(orig_attrs);
      unresolved.extend(value::existence_cfg_keys(&[const_spec.common().attrs()]));
      registry.take(&name, site.clone(), direct_cfgs.clone(), unresolved, span)?;
    }
    if let Some(fn_spec) = default.func() {
      let name = match fn_spec.common().name() {
        Some(name) => name.clone(),
        None => {
          let stem = stem.as_deref().unwrap_or("");
          method_ident(&default_fn_name(stem), fallback_span)
        }
      };
      let span = fn_spec
        .common()
        .name()
        .map(Ident::span)
        .or_else(|| spans.lookup(target, "default", 0, Some("fn")))
        .unwrap_or(fallback_span);
      let mut unresolved = value::cfg_attr_cfg_keys(orig_attrs);
      unresolved.extend(value::existence_cfg_keys(&[fn_spec.common().attrs()]));
      registry.take(&name, site, direct_cfgs, unresolved, span)?;
    }
  }

  // 2. Constructors and their parameter names (`ctors::emit`).
  let ctor_ctx = CtorCheckCtx {
    model,
    fields: &merged_fields,
    syn_field_attrs: &syn_field_attrs,
    item_cfgs: &item_cfgs,
    spans,
  };
  for (ctor_index, ctor) in model.ctors().iter().enumerate() {
    let ctor_site = Site::item().with_entry(EntrySite::new("new", ctor_index));
    let ctor_cfgs = value::existence_cfg_keys(&[ctor.common().attrs()]);
    let ctor_span = spans
      .lookup(TargetKey::Item, "new", ctor_index, Some("name"))
      .or_else(|| spans.lookup(TargetKey::Item, "new", ctor_index, None))
      .unwrap_or_else(|| ctor.name().span());
    registry.take(
      ctor.name(),
      ctor_site,
      Vec::new(),
      ctor_cfgs.clone(),
      ctor_span,
    )?;

    check_ctor_params(&ctor_ctx, ctor_index, ctor, &ctor_cfgs)?;
  }

  // 3. Field accessors, mutators, and `vec` rows.
  for (index, field) in merged_fields.iter().enumerate() {
    let target = TargetKey::Field(index);
    let site = field_site(index, field);
    let fallback_span = spans.target_span(target);
    let stem = field_stem(field, shape, field_count);
    let families = field.families();
    let orig_attrs = syn_field_attrs.get(index).copied().unwrap_or(&[]);
    let direct_cfgs = value::direct_cfg_keys(orig_attrs);
    let field_attr_cfgs = value::cfg_attr_cfg_keys(orig_attrs);

    let mut take_family = |common: &CommonOptions,
                           word: &'static str,
                           default_name: Option<String>|
     -> syn::Result<()> {
      let name = match (common.name(), common.rename()) {
        (Some(n), _) | (None, Some(n)) => n.clone(),
        (None, None) => {
          let def = default_name.as_deref().unwrap_or("");
          method_ident(def, fallback_span)
        }
      };
      let span = method_span(common, spans, target, word, field.rename());
      let mut unresolved = field_attr_cfgs.clone();
      unresolved.extend(value::existence_cfg_keys(&[common.attrs()]));
      registry.take(&name, site.clone(), direct_cfgs.clone(), unresolved, span)
    };

    for spec in families.getters() {
      take_family(spec.common(), Family::Get.word(), stem.clone())?;
    }
    for spec in families.muts() {
      take_family(
        spec.common(),
        Family::Mut.word(),
        stem.as_deref().map(|s| format!("{s}_mut")),
      )?;
    }
    for spec in families.refs() {
      take_family(
        spec.common(),
        Family::Ref.word(),
        stem.as_deref().map(|s| format!("{s}_ref")),
      )?;
    }
    for spec in families.ref_muts() {
      take_family(
        spec.common(),
        Family::RefMut.word(),
        stem.as_deref().map(|s| format!("{s}_ref_mut")),
      )?;
    }
    for spec in families.intos() {
      take_family(
        spec.common(),
        Family::Into.word(),
        stem.as_deref().map(|s| format!("into_{s}")),
      )?;
    }
    for spec in families.setters() {
      take_family(
        spec.common(),
        Family::Set.word(),
        stem.as_deref().map(|s| format!("set_{s}")),
      )?;
    }
    for spec in families.withs() {
      take_family(
        spec.common(),
        Family::With.word(),
        stem.as_deref().map(|s| format!("with_{s}")),
      )?;
    }
    for spec in families.clears() {
      take_family(
        spec.common(),
        Family::Clear.word(),
        stem.as_deref().map(|s| format!("clear_{s}")),
      )?;
    }
    for spec in families.updates() {
      take_family(
        spec.common(),
        Family::Update.word(),
        stem.as_deref().map(|s| format!("update_{s}")),
      )?;
    }
    for spec in families.maybe_sets() {
      take_family(
        spec.common(),
        Family::MaybeSet.word(),
        stem.as_deref().map(|s| format!("maybe_set_{s}")),
      )?;
    }
    for spec in families.maybe_withs() {
      take_family(
        spec.common(),
        Family::MaybeWith.word(),
        stem.as_deref().map(|s| format!("maybe_with_{s}")),
      )?;
    }
    for spec in families.withouts() {
      take_family(
        spec.common(),
        Family::Without.word(),
        stem.as_deref().map(|s| format!("without_{s}")),
      )?;
    }
    for spec in families.takes() {
      take_family(
        spec.common(),
        Family::Take.word(),
        stem.as_deref().map(|s| format!("take_{s}")),
      )?;
    }
    for spec in families.toggles() {
      take_family(
        spec.common(),
        Family::Toggle.word(),
        stem.as_deref().map(|s| format!("toggle_{s}")),
      )?;
    }
    for spec in families.set_ifs() {
      take_family(
        spec.common(),
        Family::SetIf.word(),
        stem.as_deref().map(|s| format!("set_{s}_if")),
      )?;
    }
    for spec in families.with_ifs() {
      take_family(
        spec.common(),
        Family::WithIf.word(),
        stem.as_deref().map(|s| format!("with_{s}_if")),
      )?;
    }

    let singular = match field.shape() {
      FieldShape::Vec(vec_shape) => vec_shape.singular().map(unraw),
      _ => None,
    };
    for key in VecKey::ALL {
      let row = families.vec().row(key);
      if row.enabled() != Some(true) {
        continue;
      }
      let default_name = stem
        .as_deref()
        .and_then(|s| key.method_name(s, singular.as_deref()));
      if row.common().rename().is_none() && default_name.is_none() {
        continue;
      }
      take_family(row.common(), vec_span_word(key), default_name)?;
    }
  }

  Ok(())
}

struct CtorCheckCtx<'a> {
  model: &'a StructModel,
  fields: &'a [FieldModel],
  syn_field_attrs: &'a [&'a [syn::Attribute]],
  item_cfgs: &'a [String],
  spans: &'a SpanMap,
}

fn check_ctor_params(
  ctx: &CtorCheckCtx<'_>,
  ctor_index: usize,
  ctor: &vitrina_codegen::CtorModel,
  ctor_cfgs: &[String],
) -> syn::Result<()> {
  let item_cfgs = ctx.item_cfgs;
  if value::cfg_groups_contradict(&[item_cfgs, ctor_cfgs]) {
    return Ok(());
  }

  struct SeenParam {
    raw_name: String,
    site: Site,
    direct_cfgs: Vec<String>,
    unresolved_cfgs: Vec<String>,
  }

  struct ConstParamInfo {
    name: String,
    direct_cfgs: Vec<String>,
    unresolved_cfgs: Vec<String>,
  }

  let mut seen: Vec<SeenParam> = Vec::new();
  let const_params: Vec<ConstParamInfo> = ctx
    .model
    .generics()
    .const_params()
    .map(|cp| ConstParamInfo {
      name: unraw(&cp.ident),
      direct_cfgs: value::direct_cfg_keys(&cp.attrs),
      unresolved_cfgs: value::cfg_attr_cfg_keys(&cp.attrs),
    })
    .collect();
  let shape = ctx.model.shape();
  let field_count = ctx.fields.len();

  let const_param_conflicts = |name: &str, direct_cfgs: &[String], unresolved_cfgs: &[String]| {
    const_params.iter().any(|cp| {
      if cp.name != name {
        return false;
      }
      let known_true = [item_cfgs, direct_cfgs, cp.direct_cfgs.as_slice()];
      !value::cfg_groups_contradict(&known_true)
        && value::cfg_groups_imply(&known_true, ctor_cfgs)
        && value::cfg_groups_imply(&known_true, unresolved_cfgs)
        && value::cfg_groups_imply(&known_true, &cp.unresolved_cfgs)
    })
  };

  let mut record_param = |ident: &Ident,
                          site: Site,
                          direct_cfgs: Vec<String>,
                          unresolved_cfgs: Vec<String>,
                          span: Span|
   -> syn::Result<()> {
    if value::cfg_groups_contradict(&[item_cfgs, ctor_cfgs, &direct_cfgs, &unresolved_cfgs]) {
      return Ok(());
    }
    let raw_name = unraw(ident);
    if const_param_conflicts(&raw_name, &direct_cfgs, &unresolved_cfgs) {
      return Err(syn::Error::new(
        span,
        format!(
          "{site}: constructor parameter `{raw_name}` in `{}` conflicts with const generic \
           parameter `{raw_name}`",
          ctor.name()
        ),
      ));
    }
    if let Some(first) = seen.iter().find(|prev| {
      if prev.raw_name != raw_name {
        return false;
      }
      let known_true = [
        item_cfgs,
        prev.direct_cfgs.as_slice(),
        direct_cfgs.as_slice(),
      ];
      !value::cfg_groups_contradict(&known_true)
        && value::cfg_groups_imply(&known_true, ctor_cfgs)
        && value::cfg_groups_imply(&known_true, &prev.unresolved_cfgs)
        && value::cfg_groups_imply(&known_true, &unresolved_cfgs)
    }) {
      return Err(syn::Error::new(
        span,
        format!(
          "{site}: duplicate constructor parameter `{raw_name}` in `{}`; the other one comes \
           from {}",
          ctor.name(),
          first.site
        ),
      ));
    }
    seen.push(SeenParam {
      raw_name,
      site,
      direct_cfgs,
      unresolved_cfgs,
    });
    Ok(())
  };

  for (index, field) in ctx.fields.iter().enumerate() {
    let role = role_for(field, ctor.name());
    if !is_parameter(field, role) {
      continue;
    }
    let Some(stem) = field_stem(field, shape, field_count) else {
      continue;
    };
    let target = TargetKey::Field(index);
    let span = field
      .rename()
      .map(Ident::span)
      .unwrap_or_else(|| ctx.spans.target_span(target));
    let param_ident = method_ident(&stem, span);
    let orig_attrs = ctx.syn_field_attrs.get(index).copied().unwrap_or(&[]);
    let direct_cfgs = value::direct_cfg_keys(orig_attrs);
    let unresolved_cfgs = value::cfg_attr_cfg_keys(orig_attrs);
    let site = field_site(index, field);
    record_param(&param_ident, site, direct_cfgs, unresolved_cfgs, span)?;
  }

  let args_site = Site::item().with_entry(EntrySite::new("new", ctor_index).with_option("args"));
  for arg in ctor.args() {
    record_param(
      arg.name(),
      args_site.clone(),
      Vec::new(),
      Vec::new(),
      arg.name().span(),
    )?;
  }

  Ok(())
}

fn role_for<'a>(field: &'a FieldModel, ctor: &Ident) -> Option<&'a CtorRole> {
  let roles = field.ctor_roles();
  let raw_ctor = ctor.unraw();
  roles
    .iter()
    .find(|role| role.ctor().is_some_and(|c| c.unraw() == raw_ctor))
    .or_else(|| roles.iter().find(|role| role.ctor().is_none()))
}

fn is_parameter(field: &FieldModel, role: Option<&CtorRole>) -> bool {
  match role {
    Some(role) if role.arg() => true,
    Some(role) if role.init().is_some() => false,
    Some(role) => field.default().is_none() || !matches!(role.conversion(), Conversion::None),
    None => field.default().is_none(),
  }
}

/// Checks every generated method name on an enum for collisions.
pub(crate) fn check_enum(
  model: &EnumModel,
  syn_variants: &Punctuated<Variant, Token![,]>,
  spans: &SpanMap,
) -> syn::Result<()> {
  let merged_variants = model
    .merge_variants()
    .map_err(|err| spans.map_enum_error(&err, model))?;
  let syn_variant_attrs: Vec<&[syn::Attribute]> =
    syn_variants.iter().map(|v| v.attrs.as_slice()).collect();
  let item_cfgs = value::direct_cfg_keys(model.item_attrs());
  let mut registry = Registry::new(item_cfgs.clone());

  for (index, variant) in merged_variants.iter().enumerate() {
    let target = TargetKey::Variant(index);
    let site = Site::variant(index, variant.ident().clone());
    let fallback_span = spans.target_span(target);
    let stem = variant_stem(variant);
    let orig_attrs = syn_variant_attrs.get(index).copied().unwrap_or(&[]);
    let direct_cfgs = value::direct_cfg_keys(orig_attrs);
    let variant_attr_cfgs = value::cfg_attr_cfg_keys(orig_attrs);

    for spec in variant.families().predicates() {
      let common = spec.common();
      let name = resolve_name(common, &format!("is_{stem}"), fallback_span);
      let span = method_span(
        common,
        spans,
        target,
        VariantFamily::Is.word(),
        variant.rename(),
      );
      let mut unresolved = variant_attr_cfgs.clone();
      unresolved.extend(value::existence_cfg_keys(&[common.attrs()]));
      registry.take(&name, site.clone(), direct_cfgs.clone(), unresolved, span)?;
    }

    if !variant.is_unit() {
      for spec in variant.families().unwraps() {
        let common = spec.common();
        let owned_name = resolve_name(common, &format!("unwrap_{stem}"), fallback_span);
        let owned_stem = unraw(&owned_name);
        let ref_name = method_ident(&format!("{owned_stem}_ref"), fallback_span);
        let mut_name = method_ident(&format!("{owned_stem}_mut"), fallback_span);
        let span = method_span(
          common,
          spans,
          target,
          VariantFamily::Unwrap.word(),
          variant.rename(),
        );
        let mut unresolved = variant_attr_cfgs.clone();
        unresolved.extend(value::existence_cfg_keys(&[common.attrs()]));
        registry.take(
          &owned_name,
          site.clone(),
          direct_cfgs.clone(),
          unresolved.clone(),
          span,
        )?;
        registry.take(
          &ref_name,
          site.clone(),
          direct_cfgs.clone(),
          unresolved.clone(),
          span,
        )?;
        registry.take(
          &mut_name,
          site.clone(),
          direct_cfgs.clone(),
          unresolved,
          span,
        )?;
      }

      for spec in variant.families().try_unwraps() {
        let common = spec.common();
        let owned_name = resolve_name(common, &format!("try_unwrap_{stem}"), fallback_span);
        let owned_stem = unraw(&owned_name);
        let ref_name = method_ident(&format!("{owned_stem}_ref"), fallback_span);
        let mut_name = method_ident(&format!("{owned_stem}_mut"), fallback_span);
        let span = method_span(
          common,
          spans,
          target,
          VariantFamily::TryUnwrap.word(),
          variant.rename(),
        );
        let mut unresolved = variant_attr_cfgs.clone();
        unresolved.extend(value::existence_cfg_keys(&[common.attrs()]));
        registry.take(
          &owned_name,
          site.clone(),
          direct_cfgs.clone(),
          unresolved.clone(),
          span,
        )?;
        registry.take(
          &ref_name,
          site.clone(),
          direct_cfgs.clone(),
          unresolved.clone(),
          span,
        )?;
        registry.take(
          &mut_name,
          site.clone(),
          direct_cfgs.clone(),
          unresolved,
          span,
        )?;
      }
    }
  }

  if let Some(as_str) = model.as_str() {
    let common = as_str.common();
    let span = common
      .rename()
      .map(Ident::span)
      .or_else(|| spans.lookup(TargetKey::Item, "as_str", 0, None))
      .unwrap_or_else(|| spans.target_span(TargetKey::Item));
    let name = common
      .rename()
      .cloned()
      .unwrap_or_else(|| Ident::new("as_str", span));
    let site = Site::item().with_entry(EntrySite::new("as_str", 0));
    let cfgs = value::existence_cfg_keys(&[common.attrs()]);
    registry.take(&name, site, Vec::new(), cfgs, span)?;
  }

  if let Some(parse) = model.parse() {
    let common = parse.common();
    let span = common
      .rename()
      .map(Ident::span)
      .or_else(|| spans.lookup(TargetKey::Item, "from_str", 0, None))
      .unwrap_or_else(|| spans.target_span(TargetKey::Item));
    let name = common
      .rename()
      .cloned()
      .unwrap_or_else(|| Ident::new("try_from_str", span));
    let site = Site::item().with_entry(EntrySite::new("from_str", 0));
    let cfgs = value::existence_cfg_keys(&[common.attrs()]);
    if let Some(err_ident) = parse.error() {
      if unraw(err_ident) == unraw(model.ident())
        && !value::cfg_groups_contradict(&[&item_cfgs])
        && value::cfg_groups_imply(&[&item_cfgs], &cfgs)
      {
        return Err(syn::Error::new(
          err_ident.span(),
          format!(
            "`from_str(error = {})` cannot reuse the enum's own type name `{}`",
            unraw(err_ident),
            unraw(model.ident())
          ),
        ));
      }
    }
    registry.take(&name, site, Vec::new(), cfgs, span)?;
  }

  Ok(())
}
