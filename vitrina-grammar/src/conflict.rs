//! Method-name and constructor-parameter collision detection across structs and enums.
//!
//! Mirrors `vitrina-codegen`'s method naming so collisions after affixes (such as fields `x` with
//! `ref` and `x_ref`), constructors, `default_<field>` / `DEFAULT_<FIELD>`, `vec` rows, enum
//! helpers, and constructor `args(...)` parameters are refused at parse time with spans and error
//! messages naming both sites.

use proc_macro2::{Ident, Span};
use syn::ext::IdentExt;
use vitrina_codegen::{
  CommonOptions, Conversion, CtorRole, DefaultSource, EntrySite, EnumModel, Family, FieldDefault,
  FieldIdent, FieldModel, FieldShape, Init, ModelError, NameCollision, Rule, Site, StructModel,
  StructShape, VariantFamily, VariantModel, VecKey,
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
  cfgs: Vec<String>,
  span: Span,
}

#[derive(Default)]
struct Registry {
  taken: Vec<Taken>,
}

impl Registry {
  fn take(&mut self, name: &Ident, site: Site, cfgs: Vec<String>, span: Span) -> syn::Result<()> {
    let raw_name = unraw(name);
    if let Some(first) = self.taken.iter().find(|taken| {
      taken.raw_name == raw_name && (taken.cfgs.is_empty() || cfgs.is_empty() || taken.cfgs == cfgs)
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
      cfgs,
      span,
    });
    Ok(())
  }

  /// Reserves an internal generated helper name; if a user method already claimed it, reports the
  /// collision on the user's span rather than a synthetic helper span.
  fn take_helper(&mut self, name: &Ident, site: Site, cfgs: Vec<String>) -> syn::Result<()> {
    let raw_name = unraw(name);
    if let Some(first) = self.taken.iter().find(|taken| {
      taken.raw_name == raw_name && (taken.cfgs.is_empty() || cfgs.is_empty() || taken.cfgs == cfgs)
    }) {
      let err = ModelError::new(
        site,
        Rule::NameCollision(NameCollision::new(name.clone(), first.site.clone())),
      );
      return Err(syn::Error::new(first.span, err.to_string()));
    }
    self.taken.push(Taken {
      raw_name,
      site,
      cfgs,
      span: name.span(),
    });
    Ok(())
  }

  fn fresh_hidden(&mut self, base: &str, site: Site, cfgs: Vec<String>, span: Span) {
    self.fresh_hidden_avoiding(base, &[], site, cfgs, span);
  }

  fn fresh_hidden_avoiding(
    &mut self,
    base: &str,
    avoid: &[String],
    site: Site,
    cfgs: Vec<String>,
    span: Span,
  ) {
    let mut raw_name = base.to_owned();
    while self.taken.iter().any(|taken| taken.raw_name == raw_name) || avoid.contains(&raw_name) {
      raw_name.push('_');
    }
    self.taken.push(Taken {
      raw_name,
      site,
      cfgs,
      span,
    });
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
pub(crate) fn check_struct(model: &StructModel, spans: &SpanMap) -> syn::Result<()> {
  let merged_fields = model
    .merge_fields()
    .map_err(|err| spans.map_struct_error(&err, model))?;
  let field_count = merged_fields.len();
  let shape = model.shape();
  let mut registry = Registry::default();

  // 1. Generated default constants and functions (`options::emit`).
  for (index, field) in merged_fields.iter().enumerate() {
    let Some(default) = field.default() else {
      continue;
    };
    let target = TargetKey::Field(index);
    let site = field_site(index, field);
    let fallback_span = spans.target_span(target);
    let stem = field_stem(field, shape, field_count);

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
      let cfgs =
        value::existence_cfg_keys(&[field.cfgs(), field.attrs(), const_spec.common().attrs()]);
      registry.take(&name, site.clone(), cfgs, span)?;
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
      let cfgs =
        value::existence_cfg_keys(&[field.cfgs(), field.attrs(), fn_spec.common().attrs()]);
      registry.take(&name, site, cfgs, span)?;
    }
  }

  // 2. Constructors and their parameter names (`ctors::emit`).
  let item_cfgs = value::existence_cfg_keys(&[model.item_attrs()]);
  for (ctor_index, ctor) in model.ctors().iter().enumerate() {
    let ctor_site = Site::item().with_entry(EntrySite::new("new", ctor_index));
    let ctor_cfgs = value::existence_cfg_keys(&[ctor.common().attrs()]);
    let ctor_span = spans
      .lookup(TargetKey::Item, "new", ctor_index, Some("name"))
      .or_else(|| spans.lookup(TargetKey::Item, "new", ctor_index, None))
      .unwrap_or_else(|| ctor.name().span());
    registry.take(ctor.name(), ctor_site.clone(), ctor_cfgs.clone(), ctor_span)?;

    check_ctor_params(
      model,
      &merged_fields,
      ctor_index,
      ctor,
      &item_cfgs,
      &ctor_cfgs,
      spans,
    )?;

    // Mirror `vitrina-codegen/src/emit/ctors.rs` hidden `__vitrina_ctor_*` helper reservations
    // before field getters/setters are checked so collisions are caught at parse time.
    let mut builds_in_helper = false;
    for (field_idx, field) in merged_fields.iter().enumerate() {
      let role = role_for(field, ctor.name());
      if matches!(role.and_then(CtorRole::init), Some(Init::Value(_))) {
        builds_in_helper = true;
      }
      let needs_field_helper = if is_parameter(field, role) {
        matches!(role.map(CtorRole::conversion), Some(Conversion::Fn(_)))
      } else if let Some(init) = role.and_then(CtorRole::init) {
        matches!(init, Init::Path(_))
      } else if let Some(default) = field.default() {
        default_runs_user_expr(default)
      } else {
        false
      };
      if needs_field_helper {
        let cfgs = value::existence_cfg_keys(&[ctor.common().attrs(), field.cfgs(), field.attrs()]);
        registry.fresh_hidden(
          &format!("__vitrina_ctor_{ctor_index}_{field_idx}"),
          field_site(field_idx, field),
          cfgs,
          ctor_span,
        );
      }
    }
    if builds_in_helper {
      registry.fresh_hidden(
        &format!("__vitrina_ctor_{ctor_index}"),
        ctor_site,
        ctor_cfgs,
        ctor_span,
      );
    }
  }

  // 3. Field accessors, mutators, and `vec` rows.
  for (index, field) in merged_fields.iter().enumerate() {
    let target = TargetKey::Field(index);
    let site = field_site(index, field);
    let fallback_span = spans.target_span(target);
    let stem = field_stem(field, shape, field_count);
    let families = field.families();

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
      let cfgs = value::existence_cfg_keys(&[field.cfgs(), field.attrs(), common.attrs()]);
      registry.take(&name, site.clone(), cfgs, span)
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

fn check_ctor_params(
  model: &StructModel,
  fields: &[FieldModel],
  ctor_index: usize,
  ctor: &vitrina_codegen::CtorModel,
  item_cfgs: &[String],
  ctor_cfgs: &[String],
  spans: &SpanMap,
) -> syn::Result<()> {
  let mut seen: Vec<(String, Site, Vec<String>)> = Vec::new();
  let mut builder_bindings: Vec<(String, Site, Vec<String>)> = Vec::new();
  let const_params: Vec<(String, Vec<String>)> = model
    .generics()
    .const_params()
    .map(|cp| (unraw(&cp.ident), value::existence_cfg_keys(&[&cp.attrs])))
    .collect();
  let shape = model.shape();
  let field_count = fields.len();
  let builds_in_helper = fields.iter().any(|field| {
    matches!(
      role_for(field, ctor.name()).and_then(CtorRole::init),
      Some(Init::Value(_))
    )
  });

  let always_active = |cfgs: &[String]| {
    cfgs.is_empty()
      || cfgs
        .iter()
        .all(|c| item_cfgs.contains(c) || ctor_cfgs.contains(c))
  };

  let const_param_conflicts = |name: &str, cfgs: &[String]| {
    always_active(cfgs)
      && const_params
        .iter()
        .any(|(cp_name, cp_cfgs)| cp_name == name && always_active(cp_cfgs))
  };

  let mut record_param =
    |ident: &Ident, site: Site, cfgs: Vec<String>, span: Span| -> syn::Result<()> {
      let raw_name = unraw(ident);
      let cur_always = always_active(&cfgs);
      if const_param_conflicts(&raw_name, &cfgs) {
        return Err(syn::Error::new(
          span,
          format!(
            "{site}: constructor parameter `{raw_name}` in `{}` conflicts with const generic \
             parameter `{raw_name}`",
            ctor.name()
          ),
        ));
      }
      if let Some((_, first_site, _)) = seen.iter().find(|(prev_name, _, prev_cfgs)| {
        *prev_name == raw_name && cur_always && always_active(prev_cfgs)
      }) {
        return Err(syn::Error::new(
          span,
          format!(
            "{site}: duplicate constructor parameter `{raw_name}` in `{}`; the other one comes \
             from {first_site}",
            ctor.name()
          ),
        ));
      }
      seen.push((raw_name, site, cfgs));
      Ok(())
    };

  for (index, field) in fields.iter().enumerate() {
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
      .unwrap_or_else(|| spans.target_span(target));
    let param_ident = method_ident(&stem, span);
    let cfgs = value::existence_cfg_keys(&[field.cfgs(), field.attrs()]);
    let site = field_site(index, field);
    if builds_in_helper {
      let binding = format!("__vitrina_{}", unraw(&param_ident));
      if const_param_conflicts(&binding, &cfgs) {
        return Err(syn::Error::new(
          span,
          format!(
            "{site}: constructor builder binding `{binding}` in `{}` conflicts with const generic \
             parameter `{binding}`",
            ctor.name()
          ),
        ));
      }
      builder_bindings.push((binding, site.clone(), cfgs.clone()));
    }
    record_param(&param_ident, site, cfgs, span)?;
  }

  let args_site = Site::item().with_entry(EntrySite::new("new", ctor_index).with_option("args"));
  for arg in ctor.args() {
    record_param(arg.name(), args_site.clone(), Vec::new(), arg.name().span())?;
    if builds_in_helper {
      let raw_arg = unraw(arg.name());
      if let Some((_, first_site, _)) = builder_bindings
        .iter()
        .find(|(binding, _, field_cfgs)| *binding == raw_arg && always_active(field_cfgs))
      {
        return Err(syn::Error::new(
          arg.name().span(),
          format!(
            "{args_site}: constructor argument `{raw_arg}` collides with the builder binding for \
             {first_site} in `{}`",
            ctor.name()
          ),
        ));
      }
    }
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

fn default_runs_user_expr(default: &FieldDefault) -> bool {
  if matches!(default.source(), DefaultSource::Default) {
    return false;
  }
  let const_always = default
    .constant()
    .is_some_and(|c| value::existence_cfg_keys(&[c.common().attrs()]).is_empty());
  let fn_always = default
    .func()
    .is_some_and(|f| value::existence_cfg_keys(&[f.common().attrs()]).is_empty());
  !const_always && !fn_always
}

/// Checks every generated method name on an enum for collisions.
pub(crate) fn check_enum(model: &EnumModel, spans: &SpanMap) -> syn::Result<()> {
  let merged_variants = model
    .merge_variants()
    .map_err(|err| spans.map_enum_error(&err, model))?;
  let variant_names: Vec<String> = merged_variants.iter().map(|v| unraw(v.ident())).collect();
  let mut variant_name_str = String::from("__vitrina_variant_name");
  while variant_names.contains(&variant_name_str) {
    variant_name_str.push('_');
  }
  let has_variant_cfgs = merged_variants
    .iter()
    .any(|v| !value::existence_cfg_keys(&[v.cfgs(), v.attrs()]).is_empty());
  let single_variant = merged_variants.len() == 1 && !has_variant_cfgs;
  let mut needs_variant_name = false;
  let mut registry = Registry::default();

  for (index, variant) in merged_variants.iter().enumerate() {
    let target = TargetKey::Variant(index);
    let site = Site::variant(index, variant.ident().clone());
    let fallback_span = spans.target_span(target);
    let stem = variant_stem(variant);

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
      let cfgs = value::existence_cfg_keys(&[variant.cfgs(), variant.attrs(), common.attrs()]);
      registry.take(&name, site.clone(), cfgs, span)?;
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
        let cfgs = value::existence_cfg_keys(&[variant.cfgs(), variant.attrs(), common.attrs()]);
        registry.take(&owned_name, site.clone(), cfgs.clone(), span)?;
        registry.take(&ref_name, site.clone(), cfgs.clone(), span)?;
        registry.take(&mut_name, site.clone(), cfgs, span)?;
        if !single_variant {
          needs_variant_name = true;
        }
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
        let cfgs = value::existence_cfg_keys(&[variant.cfgs(), variant.attrs(), common.attrs()]);
        registry.take(&owned_name, site.clone(), cfgs.clone(), span)?;
        registry.take(&ref_name, site.clone(), cfgs.clone(), span)?;
        registry.take(&mut_name, site.clone(), cfgs, span)?;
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
    registry.take(&name, site.clone(), cfgs.clone(), span)?;
    if model.display() {
      registry.fresh_hidden_avoiding("__vitrina_as_str", &variant_names, site, cfgs, span);
    }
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
      let item_cfgs = value::existence_cfg_keys(&[model.item_attrs()]);
      if unraw(err_ident) == unraw(model.ident())
        && !value::cfg_groups_contradict(&[&item_cfgs, &cfgs])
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
    registry.take(&name, site, cfgs, span)?;
  }

  if needs_variant_name {
    let helper = Ident::new(&variant_name_str, spans.target_span(TargetKey::Item));
    registry.take_helper(&helper, Site::item(), Vec::new())?;
  }

  Ok(())
}
