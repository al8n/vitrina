//! Inheritance, and the checks of the rules the model can see.
//!
//! A field's or a variant's entries merge into the type-level entries of their family, option by
//! option:
//!
//! - a flag is an `Option<bool>`, and `None` inherits;
//! - a list (`attrs`, `bound`) is appended to the inherited one;
//! - a single value (`vis`, a view, a conversion) replaces the inherited one, a conversion or a
//!   view as a whole;
//! - an extra method, an entry with a `name`, inherits only the visibility of the type-level
//!   entry;
//! - a type-level `seq(...)`, `map(...)` or `set(...)` gives the rows' switch defaults only;
//! - a family that a shape word switches on merges like any other, so a type-level `skip(...)`
//!   reaches it.

use proc_macro2::{Delimiter, Group, Ident, Span, TokenStream, TokenTree};
use quote::ToTokens;
use syn::{Attribute, Generics, Meta, Path, Type, Visibility, ext::IdentExt, parse::Parser};

use super::{
  Callable, CommonOptions, Conversion, CtorModel, CtorRole, DefaultMode, DefaultSource, EnumModel,
  Families, Family, FieldIdent, FieldModel, FieldShape, Init, MapRow, MapTable, OptionalCollection,
  OptionalMapRow, OptionalMapTable, OptionalSeqRow, OptionalSeqTable, OptionalSetRow,
  OptionalSetTable, SeqKey, SeqTable, SetRow, SetTable, SetterSpec, ShapeWord, StructModel,
  StructShape, VariantFamilies, VariantFamily, VariantModel, VariantShape, ViewSpec, WithSpec,
  spec::{FamilySpec, ViewRole},
  strings,
};
use crate::{EntrySite, ModelError, NameCollision, Rule, Site, StringCollision};

impl StructModel {
  /// Merges the type-level entries into the field at `index`, and returns the field with the
  /// methods to generate.
  ///
  /// In the result each family's list holds exactly the methods to generate, the default one
  /// first, and `skip` is spent. Each row of an applicable table is switched on or off; rows of
  /// an inapplicable `map` or `set` table remain unset. Each `setter` and `with` states whether
  /// it wraps the value in `Some`.
  ///
  /// # Errors
  ///
  /// The first rule that the type-level entries, the field's entries or their merge break.
  ///
  /// # Panics
  ///
  /// If `index` is out of bounds.
  pub fn merge_field(&self, index: usize) -> Result<FieldModel, ModelError> {
    check_type_level(self.defaults())?;
    let field = &self.fields()[index];
    merge_field(
      self.defaults(),
      self.generics(),
      self.method_vis(),
      field,
      &field_site(index, field),
    )
  }

  /// Merges the type-level entries into every field; see [`merge_field`](Self::merge_field).
  ///
  /// # Errors
  ///
  /// The first rule that the type-level entries, a field's entries or their merge break.
  pub fn merge_fields(&self) -> Result<Vec<FieldModel>, ModelError> {
    check_type_level(self.defaults())?;
    self
      .fields()
      .iter()
      .enumerate()
      .map(|(index, field)| {
        merge_field(
          self.defaults(),
          self.generics(),
          self.method_vis(),
          field,
          &field_site(index, field),
        )
      })
      .collect()
  }

  /// Checks the struct against every rule the model can see: the reserved prefix, the names of the
  /// generic parameters, the merge of each field, the families of a unit struct, the `rename` of a
  /// tuple struct's fields, the names of the constructors' parameters, the constructors and
  /// `Default`.
  ///
  /// The check reads the model before any `#[cfg]` is evaluated and reasons about no
  /// configuration. For automatic `Default`, a missing field default whose relevance depends on
  /// `cfg` is instead diagnosed by the emitted code under the corresponding configuration.
  ///
  /// # Errors
  ///
  /// The first rule the struct breaks.
  pub fn check(&self) -> Result<(), ModelError> {
    self.check_field_shape()?;
    check_reserved(self.user_names())?;
    check_reserved_syntax(self.user_syntax())?;
    self.check_paths()?;
    check_item_name(self.ident(), self.generics())?;
    if self.shape() == StructShape::Unit {
      if let Some((entry, word)) = first_written_family(self.defaults()) {
        return Err(ModelError::new(
          Site::item().with_entry(entry),
          Rule::FamilyOnUnitStruct(word),
        ));
      }
    }
    let merged = self.merge_fields()?;

    self.check_type_level_skips()?;

    let has_ctor_or_default = !self.ctors().is_empty() || self.default().is_some();
    for (index, (field, merged)) in self.fields().iter().zip(&merged).enumerate() {
      let site = field_site(index, field);
      if self.shape() == StructShape::Tuple
        && self.fields().len() > 1
        && field.rename().is_none()
        && (generates_any(merged.families())
          || self.is_a_parameter(field)
          || field_default_needs_stem(field))
      {
        return Err(ModelError::new(site, Rule::TupleFieldNeedsRename));
      }
      check_field_default(field, &site, has_ctor_or_default)?;
      let stem = crate::emit::stem(field, self.shape(), self.fields().len());
      check_default_helper_features(field, &site, stem.as_deref().unwrap_or_default())?;
    }

    self.check_generic_params()?;
    self.check_ctors()
  }

  /// Refuses every type-level `skip(...)` family that fits no field on the struct.
  fn check_type_level_skips(&self) -> Result<(), ModelError> {
    if self.shape() == StructShape::Unit || self.defaults().skip_all() {
      return Ok(());
    }
    let skips = self.defaults().skips();
    let has_shape = |word: ShapeWord| {
      self
        .fields()
        .iter()
        .any(|field| field_has_shape(field, word))
    };

    for &family in skips {
      let Some(word) = family.needs() else {
        continue;
      };
      if has_shape(word) {
        continue;
      }
      let key = family.word();
      let shared_fits = skips
        .iter()
        .any(|&other| other.word() == key && other.needs().is_none_or(has_shape));
      if !shared_fits {
        return Err(ModelError::new(
          Site::item().with_entry(EntrySite::new("skip", 0).with_option(key)),
          Rule::SkipNeedsShape(word),
        ));
      }
    }

    Ok(())
  }

  /// Refuses a constructor parameter, a field's or an extra argument, named like a type or const
  /// parameter of the item, compared unrawed: Rust reads a pattern named like a const parameter as
  /// the constant (E0158).
  fn check_generic_params(&self) -> Result<(), ModelError> {
    let generics: Vec<&Ident> = self
      .generics()
      .type_params()
      .map(|param| &param.ident)
      .chain(self.generics().const_params().map(|param| &param.ident))
      .collect();
    let constant = |name: &str| {
      generics
        .iter()
        .find(|generic| generic.unraw() == name)
        .copied()
    };
    for (index, field) in self.fields().iter().enumerate() {
      if !self.is_a_parameter(field) {
        continue;
      }
      let Some(param) = crate::emit::ctor_param_name(field, self.shape(), self.fields().len())
      else {
        continue;
      };
      if let Some(constant) = constant(&param) {
        return Err(ModelError::new(
          field_site(index, field),
          Rule::ParamNamedLikeGeneric(constant.clone()),
        ));
      }
    }
    for (index, ctor) in self.ctors().iter().enumerate() {
      for arg in ctor.args() {
        let arg_name = crate::emit::names::ident_key(arg.name()).to_string();
        if let Some(constant) = constant(&arg_name) {
          let at = EntrySite::new("new", index).with_option("args");
          return Err(ModelError::new(
            Site::item().with_entry(at),
            Rule::ParamNamedLikeGeneric(constant.clone()),
          ));
        }
      }
    }
    Ok(())
  }

  /// Checks every expression path and module path held by the struct model.
  fn check_paths(&self) -> Result<(), ModelError> {
    check_module_path(
      self.crate_path(),
      Site::item().with_entry(EntrySite::new("crate", 0)),
    )?;
    for derive in self.derives() {
      check_module_path(derive, Site::item())?;
    }
    check_families_paths(self.defaults(), &Site::item())?;
    for (index, field) in self.fields().iter().enumerate() {
      let site = field_site(index, field);
      check_families_paths(field.families(), &site)?;
      for (position, role) in field.ctor_roles().iter().enumerate() {
        let at = EntrySite::new("new", position);
        if let Conversion::Fn(conv) = role.conversion() {
          check_callable_path(conv.func(), &site, at.with_option("fn"))?;
        }
        if let Some(Init::Path(path)) = role.init() {
          check_expr_path(path, site.clone().with_entry(at.with_option("init")))?;
        }
      }
      if let Some(default) = field.default() {
        if let DefaultSource::Path(path) = default.source() {
          check_expr_path(
            path,
            site
              .clone()
              .with_entry(EntrySite::new("default", 0).with_option("value")),
          )?;
        }
      }
    }
    Ok(())
  }

  /// The user's expressions, paths, types and bounds that the emitters write into generated code,
  /// each with its site: the item's generics, visibility and runtime path, each field's type, the
  /// views, conversions and bounds of its entries, its constructor entries and its default, each
  /// constructor's error, extra arguments and options, and the bounds of `Default`.
  fn user_syntax(&self) -> Vec<CheckedSyntax> {
    let mut out = Vec::new();
    item_syntax(self.generics(), self.vis(), self.crate_path(), &mut out);
    if let Some(vis) = self.method_vis() {
      push_syntax(
        &mut out,
        Site::item().with_entry(EntrySite::new("vis", 0)),
        vis,
      );
    }
    kept_syntax(self.item_attrs(), self.derives(), &mut out);
    families_syntax(self.defaults(), &Site::item(), &mut out);
    for (index, field) in self.fields().iter().enumerate() {
      let site = field_site(index, field);
      push_syntax(&mut out, site.clone(), field.ty());
      if let Some(vis) = field.method_vis() {
        push_syntax(
          &mut out,
          site.clone().with_entry(EntrySite::new("vis", 0)),
          vis,
        );
      }
      attrs_syntax(field.cfgs(), &site, &mut out);
      attrs_syntax(field.attrs(), &site, &mut out);
      for (position, bound) in field.bounds().iter().enumerate() {
        push_syntax(
          &mut out,
          site.clone().with_entry(EntrySite::new("bound", position)),
          bound,
        );
      }
      match field.shape() {
        FieldShape::Optional(shape) => {
          if let Some(inner) = shape.inner() {
            push_syntax(&mut out, site.clone(), inner);
          }
        }
        FieldShape::Seq(shape) => {
          if let Some(element) = shape.element() {
            push_syntax(&mut out, site.clone(), element);
          }
        }
        FieldShape::Map(shape) => {
          for ty in [shape.key(), shape.value()].into_iter().flatten() {
            push_syntax(&mut out, site.clone(), ty);
          }
        }
        FieldShape::Set(shape) => {
          if let Some(member) = shape.member() {
            push_syntax(&mut out, site.clone(), member);
          }
        }
        FieldShape::Plain => {}
      }
      families_syntax(field.families(), &site, &mut out);
      for (position, role) in field.ctor_roles().iter().enumerate() {
        let at = EntrySite::new("new", position);
        conversion_syntax(role.conversion(), &site, at, &mut out);
        let init = site.clone().with_entry(at.with_option("init"));
        match role.init() {
          Some(Init::Path(path)) => push_syntax(&mut out, init, path),
          Some(Init::Value(expr)) => push_syntax(&mut out, init, expr),
          None => {}
        }
      }
      if let Some(default) = field.default() {
        let at = EntrySite::new("default", 0);
        match default.source() {
          DefaultSource::Default => {}
          DefaultSource::Path(path) => {
            push_syntax(
              &mut out,
              site.clone().with_entry(at.with_option("value")),
              path,
            );
          }
          DefaultSource::Value(expr) => {
            push_syntax(
              &mut out,
              site.clone().with_entry(at.with_option("value")),
              expr,
            );
          }
        }
        if let Some(func) = default.func() {
          common_syntax(func.common(), &site, at, &mut out);
        }
        if let Some(constant) = default.constant() {
          common_syntax(constant.common(), &site, at, &mut out);
        }
      }
    }
    for (index, ctor) in self.ctors().iter().enumerate() {
      let at = EntrySite::new("new", index);
      if let Some(error) = ctor.error() {
        push_syntax(
          &mut out,
          Site::item().with_entry(at.with_option("error")),
          error,
        );
      }
      for arg in ctor.args() {
        push_syntax(
          &mut out,
          Site::item().with_entry(at.with_option("args")),
          arg.ty(),
        );
      }
      common_syntax(ctor.common(), &Site::item(), at, &mut out);
    }
    if let Some(default) = self.default() {
      let at = EntrySite::new("default", 0).with_option("bound");
      for bound in default.bounds() {
        push_syntax(&mut out, Site::item().with_entry(at), bound);
      }
    }
    out
  }

  /// Every identifier of the user's that the struct gives the emitters, with its site: the item's
  /// name and generic parameters, each field's name, `rename`, singular and the names of its
  /// entries, and each constructor's name and extra arguments.
  fn user_names(&self) -> Vec<(Site, &Ident)> {
    let mut names = vec![(Site::item(), self.ident())];
    names.extend(generic_names(self.generics()));
    for (index, field) in self.fields().iter().enumerate() {
      let site = field_site(index, field);
      if let FieldIdent::Named(name) = field.ident() {
        names.push((site.clone(), name));
      }
      if let Some(rename) = field.rename() {
        names.push((site.clone(), rename));
      }
      if let Some(singular) = table_singular(field.shape()) {
        names.push((site.clone(), singular));
      }
      for (at, name) in family_names(field.families()) {
        names.push((site.clone().with_entry(at), name));
      }
      for (position, role) in field.ctor_roles().iter().enumerate() {
        if let Some(ctor) = role.ctor() {
          let at = EntrySite::new("new", position).with_option("ctor");
          names.push((site.clone().with_entry(at), ctor));
        }
      }
      if let Some(default) = field.default() {
        let commons = [
          default.func().map(|spec| spec.common()),
          default.constant().map(|spec| spec.common()),
        ];
        for common in commons.into_iter().flatten() {
          for (option, name) in [("name", common.name()), ("rename", common.rename())] {
            if let Some(name) = name {
              let at = EntrySite::new("default", 0).with_option(option);
              names.push((site.clone().with_entry(at), name));
            }
          }
        }
      }
    }
    for (index, ctor) in self.ctors().iter().enumerate() {
      let at = EntrySite::new("new", index);
      names.push((Site::item().with_entry(at), ctor.name()));
      for arg in ctor.args() {
        names.push((Site::item().with_entry(at.with_option("args")), arg.name()));
      }
    }
    if let Some(default) = self.default() {
      if let DefaultMode::Delegate(name) = default.mode() {
        let at = EntrySite::new("default", 0).with_option("new");
        names.push((Site::item().with_entry(at), name));
      }
    }
    names
  }

  /// Checks that every field's identifier matches the struct's shape and declaration order, and
  /// that no field of a tuple struct is `cfg`-gated.
  fn check_field_shape(&self) -> Result<(), ModelError> {
    match self.shape() {
      StructShape::Unit => {
        if let Some(first) = self.fields().first() {
          return Err(ModelError::new(
            field_site(0, first),
            Rule::FieldShapeMismatch,
          ));
        }
      }
      StructShape::Named => {
        for (index, field) in self.fields().iter().enumerate() {
          if !matches!(field.ident(), FieldIdent::Named(_)) {
            return Err(ModelError::new(
              field_site(index, field),
              Rule::FieldShapeMismatch,
            ));
          }
        }
      }
      StructShape::Tuple => {
        for (index, field) in self.fields().iter().enumerate() {
          let matches_pos =
            matches!(field.ident(), FieldIdent::Index(pos) if usize::try_from(*pos) == Ok(index));
          if !matches_pos {
            return Err(ModelError::new(
              field_site(index, field),
              Rule::FieldShapeMismatch,
            ));
          }
          // A derive never meets one: rustc removes `#[cfg]` before a derive reads the item.
          if !crate::emit::existence_predicates(&[field.cfgs(), field.attrs()]).is_empty() {
            return Err(ModelError::new(
              field_site(index, field),
              Rule::CfgOnTupleField,
            ));
          }
        }
      }
    }
    Ok(())
  }

  /// Returns whether `field` is a parameter of any constructor.
  fn is_a_parameter(&self, field: &FieldModel) -> bool {
    self
      .ctors()
      .iter()
      .any(|ctor| is_parameter(field, role_for(field, ctor.name())))
  }

  fn check_ctors(&self) -> Result<(), ModelError> {
    let ctors = self.ctors();
    // Two constructors with one name collide under the same `cfg` text, or when either has none.
    // They may share a name under `cfg`s the user makes exclusive.
    for (index, ctor) in ctors.iter().enumerate() {
      let at = EntrySite::new("new", index);
      let ctor_name = crate::emit::names::ident_key(ctor.name());
      let cfgs = cfg_text(ctor.common().attrs());
      if ctors[..index].iter().any(|other| {
        let other_cfgs = cfg_text(other.common().attrs());
        crate::emit::names::ident_key(other.name()) == ctor_name
          && (cfgs.is_empty() || other_cfgs.is_empty() || cfgs == other_cfgs)
      }) {
        return Err(ModelError::new(
          Site::item().with_entry(at),
          Rule::DuplicateCtor(ctor.name().clone()),
        ));
      }
      if let Some(option) = name_or_rename(ctor.common()) {
        return Err(ModelError::new(
          Site::item().with_entry(at.with_option(option)),
          Rule::OptionNotAllowed(option),
        ));
      }
      if ctor.error().is_some_and(holds_impl_trait) {
        return Err(ModelError::new(
          Site::item().with_entry(at.with_option("error")),
          Rule::OpaqueCtorError(ctor.name().clone()),
        ));
      }
      let args = ctor.args();
      for (position, arg) in args.iter().enumerate() {
        let name = crate::emit::names::ident_key(arg.name());
        if args[..position]
          .iter()
          .any(|other| crate::emit::names::ident_key(other.name()) == name)
        {
          return Err(ModelError::new(
            Site::item().with_entry(at.with_option("args")),
            Rule::DuplicateArg(arg.name().clone()),
          ));
        }
      }
    }

    for (index, field) in self.fields().iter().enumerate() {
      let site = field_site(index, field);
      let roles = field.ctor_roles();
      for (position, role) in roles.iter().enumerate() {
        let at = EntrySite::new("new", position);
        if let Some(name) = role.ctor() {
          let ctor_key = crate::emit::names::ident_key(name);
          if !ctors
            .iter()
            .any(|ctor| crate::emit::names::ident_key(ctor.name()) == ctor_key)
          {
            return Err(refuse(
              &site,
              at.with_option("ctor"),
              Rule::UnknownCtor(name.clone()),
            ));
          }
        }
        let role_ctor = role.ctor().map(crate::emit::names::ident_key);
        if roles[..position]
          .iter()
          .any(|other| other.ctor().map(crate::emit::names::ident_key) == role_ctor)
        {
          return Err(refuse(
            &site,
            at,
            Rule::DuplicateCtorRole(role.ctor().cloned()),
          ));
        }
        match role.conversion() {
          Conversion::TryInto(_) => {
            return Err(refuse(
              &site,
              at.with_option("try_into"),
              Rule::TryIntoInCtorRole,
            ));
          }
          Conversion::Fn(conversion) if conversion.error().is_some() => {
            return Err(refuse(
              &site,
              at.with_option("error"),
              Rule::OptionNotAllowed("error"),
            ));
          }
          _ => {}
        }
        if role.init().is_some() {
          if role.arg() {
            return Err(refuse(
              &site,
              at.with_option("arg"),
              Rule::InitWithParam("arg"),
            ));
          }
          match role.conversion() {
            Conversion::None => {}
            Conversion::Into => {
              return Err(refuse(
                &site,
                at.with_option("into"),
                Rule::InitWithParam("into"),
              ));
            }
            Conversion::Fn(_) => {
              return Err(refuse(
                &site,
                at.with_option("fn"),
                Rule::InitWithParam("fn"),
              ));
            }
            Conversion::TryInto(_) => unreachable!("checked above"),
          }
        }
        // The constructors this entry applies to: its own, or every one without an entry of its
        // own on this field.
        let applies: Vec<&CtorModel> = ctors
          .iter()
          .filter(|ctor| match &role_ctor {
            Some(name) => crate::emit::names::ident_key(ctor.name()) == *name,
            None => {
              let ctor_key = crate::emit::names::ident_key(ctor.name());
              !roles.iter().any(|other| {
                other
                  .ctor()
                  .is_some_and(|c| crate::emit::names::ident_key(c) == ctor_key)
              })
            }
          })
          .collect();
        if applies.is_empty() {
          let option = if role.init().is_some() {
            Some("init")
          } else {
            match role.conversion() {
              Conversion::Into => Some("into"),
              Conversion::Fn(_) => Some("fn"),
              Conversion::None | Conversion::TryInto(_) => role.arg().then_some("arg"),
            }
          };
          if let Some(option) = option {
            return Err(refuse(
              &site,
              at.with_option(option),
              Rule::CtorRoleWithoutCtor(option),
            ));
          }
        }
        match role.conversion() {
          Conversion::Fn(conversion) => {
            if conversion.fallible() && applies.iter().any(|ctor| !ctor.is_fallible()) {
              return Err(refuse(&site, at.with_option("try"), Rule::TryOutsideTryNew));
            }
          }
          Conversion::Into => {
            if applies
              .iter()
              .any(|ctor| ctor.common().constness() == Some(true))
            {
              return Err(refuse(&site, at.with_option("into"), Rule::ConstWithInto));
            }
          }
          Conversion::None | Conversion::TryInto(_) => {}
        }
      }
    }

    if let Some(default) = self.default() {
      match default.mode() {
        DefaultMode::Delegate(name) => {
          let at = Site::item().with_entry(EntrySite::new("default", 0).with_option("new"));
          let ctor_key = crate::emit::names::ident_key(name);
          let delegates: Vec<&CtorModel> = ctors
            .iter()
            .filter(|ctor| crate::emit::names::ident_key(ctor.name()) == ctor_key)
            .collect();
          if delegates.is_empty() {
            return Err(ModelError::new(at, Rule::UnknownCtor(name.clone())));
          }
          for ctor in delegates {
            if self.ctor_takes_params(ctor) {
              return Err(ModelError::new(
                at,
                Rule::DelegateToCtorWithParams(name.clone()),
              ));
            }
            check_delegate(ctor, &at)?;
          }
        }
        DefaultMode::Auto => {
          // Beside a `new` whose arity changes with the configuration, `Default` would change its
          // source with it. The user writes `default(...)` to select the source explicitly.
          for ctor in ctors
            .iter()
            .filter(|ctor| crate::emit::names::ident_key(ctor.name()) == "new")
          {
            if let Some((index, field)) = self.fields().iter().enumerate().find(|(_, field)| {
              is_parameter(field, role_for(field, ctor.name()))
                && !crate::emit::existence_predicates(&[field.cfgs(), field.attrs()]).is_empty()
            }) {
              return Err(ModelError::new(
                field_site(index, field),
                Rule::AutoDefaultBesideGatedParam(ctor.name().clone()),
              ));
            }
          }
          let delegates = self.auto_delegates();
          if delegates.is_empty()
            && crate::emit::existence_predicates(&[self.item_attrs()]).is_empty()
          {
            if let Some((index, field)) = self.fields().iter().enumerate().find(|(_, field)| {
              field.default().is_none()
                && crate::emit::existence_predicates(&[field.cfgs(), field.attrs()]).is_empty()
            }) {
              return Err(ModelError::new(
                field_site(index, field),
                Rule::FieldWithoutDefault,
              ));
            }
          }
          let at = Site::item().with_entry(EntrySite::new("default", 0));
          for ctor in delegates {
            check_delegate(ctor, &at)?;
          }
        }
        DefaultMode::Fields => {}
      }
    }
    Ok(())
  }

  /// The constructors that an automatic `Default` delegates to: each one named `new` that takes no
  /// parameter, in any configuration. `Default` calls `Self::new()` under each one's `cfg`s,
  /// which resolves to the active one. With no such `new`, it builds field by field.
  pub(crate) fn auto_delegates(&self) -> Vec<&CtorModel> {
    self
      .ctors()
      .iter()
      .filter(|ctor| {
        crate::emit::names::ident_key(ctor.name()) == "new" && !self.ctor_takes_params(ctor)
      })
      .collect()
  }

  /// Whether `ctor` takes a parameter: an extra argument, or a field, `cfg`-gated or not.
  fn ctor_takes_params(&self, ctor: &CtorModel) -> bool {
    !ctor.args().is_empty()
      || self
        .fields()
        .iter()
        .any(|field| is_parameter(field, role_for(field, ctor.name())))
  }
}

impl EnumModel {
  /// Merges the type-level entries into the variant at `index`, and returns the variant with the
  /// methods to generate.
  ///
  /// In the result each family's list holds exactly the methods to generate, the default one
  /// first, and `skip` is spent. A unit variant has no `unwrap` or `try_unwrap`.
  ///
  /// # Errors
  ///
  /// The first rule that the type-level entries, the variant's entries or their merge break.
  ///
  /// # Panics
  ///
  /// If `index` is out of bounds.
  pub fn merge_variant(&self, index: usize) -> Result<VariantModel, ModelError> {
    check_variant_type_level(self.defaults())?;
    let variant = &self.variants()[index];
    merge_variant(
      self.defaults(),
      self.method_vis(),
      variant,
      &variant_site(index, variant),
    )
  }

  /// Merges the type-level entries into every variant; see
  /// [`merge_variant`](Self::merge_variant).
  ///
  /// # Errors
  ///
  /// The first rule that the type-level entries, a variant's entries or their merge break.
  pub fn merge_variants(&self) -> Result<Vec<VariantModel>, ModelError> {
    check_variant_type_level(self.defaults())?;
    self
      .variants()
      .iter()
      .enumerate()
      .map(|(index, variant)| {
        merge_variant(
          self.defaults(),
          self.method_vis(),
          variant,
          &variant_site(index, variant),
        )
      })
      .collect()
  }

  /// Checks the enum against every rule the model can see: the merge of each variant and the
  /// string forms.
  ///
  /// # Errors
  ///
  /// The first rule the enum breaks.
  pub fn check(&self) -> Result<(), ModelError> {
    check_reserved(self.user_names())?;
    check_reserved_syntax(self.user_syntax())?;
    self.check_paths()?;
    check_item_name(self.ident(), self.generics())?;
    self.merge_variants()?;

    if self.display() && self.as_str().is_none() {
      return Err(ModelError::new(
        Site::item().with_entry(EntrySite::new("display", 0)),
        Rule::DisplayWithoutAsStr,
      ));
    }
    for (option, common) in [
      ("as_str", self.as_str().map(|spec| spec.common())),
      ("from_str", self.parse().map(|spec| spec.common())),
    ] {
      if common.is_some_and(|common| common.name().is_some()) {
        return Err(ModelError::new(
          Site::item().with_entry(EntrySite::new(option, 0).with_option("name")),
          Rule::OptionNotAllowed("name"),
        ));
      }
    }

    // `FromStr` and `TryFrom` call the parser from safe functions without its features (E0133).
    if let Some(parse) = self.parse() {
      // The generated error sits beside the enum and therefore shares its type namespace,
      // regardless of any `cfg` on the parser.
      if let Some(error) = parse.error() {
        if crate::emit::names::ident_key(error) == self.ident().unraw() {
          return Err(ModelError::new(
            Site::item().with_entry(EntrySite::new("from_str", 0).with_option("error")),
            Rule::ParseErrorNamedLikeEnum(error.clone()),
          ));
        }
      }
      if crate::emit::has_target_feature(parse.common().attrs()) {
        let name = parse
          .common()
          .rename()
          .cloned()
          .unwrap_or_else(|| Ident::new("try_from_str", Span::call_site()));
        return Err(ModelError::new(
          Site::item().with_entry(EntrySite::new("from_str", 0)),
          Rule::TargetFeatureOnCalledItem(name),
        ));
      }
    }

    let reads_strings = self.as_str().is_some() || self.parse().is_some();
    if self.rename_all().is_some() && !reads_strings {
      return Err(ModelError::new(
        Site::item().with_entry(EntrySite::new("rename_all", 0)),
        Rule::StrWithoutStringForm,
      ));
    }
    for (index, variant) in self.variants().iter().enumerate() {
      let site = variant_site(index, variant);
      let own_strings = variant.str().is_some() || !variant.aliases().is_empty();
      if !variant.is_unit() {
        let always_conflicts_with_as_str = self
          .as_str()
          .is_some_and(|spec| self.always_coexist(variant, spec.common().attrs()));
        let always_conflicts_with_parse = self
          .parse()
          .is_some_and(|spec| self.always_coexist(variant, spec.common().attrs()));
        if own_strings || always_conflicts_with_as_str || always_conflicts_with_parse {
          return Err(ModelError::new(site, Rule::StringFormOnNonUnitVariant));
        }
      }
      if variant.str().is_some() && !reads_strings {
        return Err(refuse(
          &site,
          EntrySite::new("str", 0),
          Rule::StrWithoutStringForm,
        ));
      }
      if !variant.aliases().is_empty() && self.parse().is_none() {
        return Err(refuse(
          &site,
          EntrySite::new("alias", 0),
          Rule::AliasWithoutFromStr,
        ));
      }
    }

    if let Some(parse) = self.parse() {
      // Each accepted form, with the variant that accepts it. A rule that `from_str` breaks with a
      // variant is refused here when both always exist with the enum; when either carries a
      // `cfg` of its own, `emit/enums.rs` checks it at compile time with a `compile_error!` under
      // their gates, so that a configuration without the parser or the variant still compiles.
      let variant_always_active: Vec<bool> = self
        .variants()
        .iter()
        .map(|variant| self.always_coexist(variant, parse.common().attrs()))
        .collect();
      // A unit or tuple variant occupies `Self::<Variant>` in the value namespace, hiding an
      // inherent associated parser of the same name (`Self::<parse_fn>`). Refuse always-active
      // collisions here; variant-cfg-dependent overlaps are checked by cfg-gated `compile_error!`
      // guards.
      let parse_fn = parse
        .common()
        .rename()
        .map(crate::emit::names::explicit_method_ident)
        .unwrap_or_else(|| Ident::new("try_from_str", Span::call_site()));
      let parse_fn_raw = parse_fn.unraw();
      for (index, variant) in self.variants().iter().enumerate() {
        if variant_always_active[index] && variant.ident().unraw() == parse_fn_raw {
          return Err(ModelError::new(
            Site::item().with_entry(EntrySite::new("from_str", 0)),
            Rule::NameCollision(NameCollision::new(parse_fn, variant_site(index, variant))),
          ));
        }
      }
      let mut seen: Vec<(String, usize)> = Vec::new();
      for (index, variant) in self.variants().iter().enumerate() {
        if !variant.is_unit() {
          continue;
        }
        let own = self.variant_string(index);
        for value in
          core::iter::once(own.as_str()).chain(variant.aliases().iter().map(String::as_str))
        {
          let forms = strings::accepted_forms(value, parse.mode());
          if variant_always_active[index] {
            if parse.trim() && forms.iter().any(|form| form.trim_ascii() != form) {
              return Err(ModelError::new(
                variant_site(index, variant),
                Rule::TrimmedStringWhitespace(value.to_owned()),
              ));
            }
            if !strings::parses_back(value, parse.mode(), parse.trim()) {
              return Err(ModelError::new(
                variant_site(index, variant),
                Rule::UnparsableString(value.to_owned()),
              ));
            }
          }
          for form in forms {
            if variant_always_active[index] {
              if let Some((_, owner)) = seen.iter().find(|(other, owner)| {
                *other == form && *owner != index && variant_always_active[*owner]
              }) {
                let other = self.variants()[*owner].ident().clone();
                return Err(ModelError::new(
                  variant_site(index, variant),
                  Rule::StringCollision(StringCollision::new(form, other)),
                ));
              }
            }
            if !seen
              .iter()
              .any(|(other, owner)| *other == form && *owner == index)
            {
              seen.push((form, index));
            }
          }
        }
      }
    }
    Ok(())
  }

  /// Checks every module path held by the enum model.
  fn check_paths(&self) -> Result<(), ModelError> {
    check_module_path(
      self.crate_path(),
      Site::item().with_entry(EntrySite::new("crate", 0)),
    )?;
    for derive in self.derives() {
      check_module_path(derive, Site::item())?;
    }
    Ok(())
  }

  /// The user's types and bounds that the emitters write into generated code, each with its site:
  /// the item's generics, visibility and runtime path, each variant's payload type, and the bounds
  /// of every entry.
  fn user_syntax(&self) -> Vec<CheckedSyntax> {
    let mut out = Vec::new();
    item_syntax(self.generics(), self.vis(), self.crate_path(), &mut out);
    if let Some(vis) = self.method_vis() {
      push_syntax(
        &mut out,
        Site::item().with_entry(EntrySite::new("vis", 0)),
        vis,
      );
    }
    kept_syntax(self.item_attrs(), self.derives(), &mut out);
    variant_families_syntax(self.defaults(), &Site::item(), &mut out);
    for (index, variant) in self.variants().iter().enumerate() {
      let site = variant_site(index, variant);
      if let Some(vis) = variant.method_vis() {
        push_syntax(
          &mut out,
          site.clone().with_entry(EntrySite::new("vis", 0)),
          vis,
        );
      }
      match variant.shape() {
        VariantShape::Unit => {}
        VariantShape::Tuple(types) => {
          for ty in types {
            push_syntax(&mut out, site.clone(), ty);
          }
        }
        VariantShape::Named(fields) => {
          for (_, ty) in fields {
            push_syntax(&mut out, site.clone(), ty);
          }
        }
      }
      attrs_syntax(variant.cfgs(), &site, &mut out);
      attrs_syntax(variant.attrs(), &site, &mut out);
      if let Some(allow) = variant.payload_deprecation_allow() {
        attrs_syntax(core::slice::from_ref(allow), &site, &mut out);
      }
      variant_families_syntax(variant.families(), &site, &mut out);
    }
    if let Some(spec) = self.as_str() {
      let at = EntrySite::new("as_str", 0);
      common_syntax(spec.common(), &Site::item(), at, &mut out);
    }
    if let Some(spec) = self.parse() {
      let at = EntrySite::new("from_str", 0);
      common_syntax(spec.common(), &Site::item(), at, &mut out);
    }
    out
  }

  /// Every identifier of the user's that the enum gives the emitters, with its site: the item's
  /// name and generic parameters, each variant's name, `rename` and the names of its entries, and
  /// the names `as_str` and `from_str` take.
  fn user_names(&self) -> Vec<(Site, &Ident)> {
    let mut names = vec![(Site::item(), self.ident())];
    names.extend(generic_names(self.generics()));
    for (index, variant) in self.variants().iter().enumerate() {
      let site = variant_site(index, variant);
      names.push((site.clone(), variant.ident()));
      if let VariantShape::Named(fields) = variant.shape() {
        for (name, _) in fields {
          names.push((site.clone(), name));
        }
      }
      if let Some(rename) = variant.rename() {
        names.push((site.clone(), rename));
      }
      let families = variant.families();
      let entries = entry_names(families.predicates())
        .chain(entry_names(families.unwraps()))
        .chain(entry_names(families.try_unwraps()));
      for (at, name) in entries {
        names.push((site.clone().with_entry(at), name));
      }
    }
    if let Some(rename) = self.as_str().and_then(|spec| spec.common().rename()) {
      let at = EntrySite::new("as_str", 0).with_option("rename");
      names.push((Site::item().with_entry(at), rename));
    }
    if let Some(parse) = self.parse() {
      if let Some(rename) = parse.common().rename() {
        let at = EntrySite::new("from_str", 0).with_option("rename");
        names.push((Site::item().with_entry(at), rename));
      }
      if let Some(error) = parse.error() {
        let at = EntrySite::new("from_str", 0).with_option("error");
        names.push((Site::item().with_entry(at), error));
      }
    }
    names
  }

  /// Whether an enum string helper carrying `helper_attrs` and `variant` both exist in every
  /// configuration in which the enum does: then a rule they break together is refused here, and
  /// otherwise `emit/enums.rs` refuses it under their `cfg`s, at compile time.
  fn always_coexist(&self, variant: &VariantModel, helper_attrs: &[syn::Attribute]) -> bool {
    let item: Vec<String> = crate::emit::existence_predicates(&[self.item_attrs()])
      .iter()
      .map(ToString::to_string)
      .collect();
    let within_item = |preds: Vec<proc_macro2::TokenStream>| {
      preds.iter().all(|pred| item.contains(&pred.to_string()))
    };
    within_item(crate::emit::existence_predicates(&[helper_attrs]))
      && within_item(crate::emit::existence_predicates(&[
        variant.cfgs(),
        variant.attrs(),
      ]))
  }
}

/// The facts about a field that its merge reads.
struct FieldCx<'a> {
  site: &'a Site,
  is_optional: bool,
  is_seq: bool,
  is_map: bool,
  is_set: bool,
  is_optional_seq: bool,
  is_optional_map: bool,
  is_optional_set: bool,
  bare_generic: bool,
}

/// A merged entry, with the position of the field's own entry it comes from, if any.
struct Merged<S> {
  origin: Option<usize>,
  spec: S,
}

impl<S> Merged<S> {
  fn entry(&self, word: &'static str) -> Option<EntrySite> {
    self.origin.map(|index| EntrySite::new(word, index))
  }
}

fn merge_field(
  defaults: &Families,
  generics: &Generics,
  model_vis: Option<&Visibility>,
  field: &FieldModel,
  site: &Site,
) -> Result<FieldModel, ModelError> {
  if let Some((first, second)) = field.shape_conflict() {
    let rule = if matches!(
      (first, second),
      (ShapeWord::Optional, ShapeWord::Seq) | (ShapeWord::Seq, ShapeWord::Optional)
    ) {
      Rule::OptionalWithSeq
    } else {
      Rule::TwoShapeWords(first, second)
    };
    return Err(ModelError::new(
      site.clone().with_entry(EntrySite::new(second.word(), 0)),
      rule,
    ));
  }
  if let (Some(shape_word), Some(opt_col)) = (field.shape().word(), field.optional_collection()) {
    let compatible = matches!(
      (shape_word, opt_col),
      (ShapeWord::Optional, _)
        | (ShapeWord::Seq, OptionalCollection::Seq)
        | (ShapeWord::Map, OptionalCollection::Map)
        | (ShapeWord::Set, OptionalCollection::Set)
    );
    if !compatible {
      return Err(ModelError::new(
        site.clone(),
        Rule::TwoShapeWords(shape_word, opt_col.word()),
      ));
    }
  }
  let own = field.families();
  for &family in own.skips() {
    if let Some(word) = family.needs() {
      if !field_has_shape(field, word) {
        return Err(refuse(
          site,
          EntrySite::new("skip", 0).with_option(word.word()),
          Rule::SkipNeedsShape(word),
        ));
      }
    }
  }
  let field_vis = field.method_vis();
  let cx = FieldCx {
    site,
    is_optional: matches!(field.shape(), FieldShape::Optional(_)),
    is_seq: matches!(field.shape(), FieldShape::Seq(_)),
    is_map: matches!(field.shape(), FieldShape::Map(_)),
    is_set: matches!(field.shape(), FieldShape::Set(_)),
    is_optional_seq: field.optional_collection() == Some(OptionalCollection::Seq),
    is_optional_map: field.optional_collection() == Some(OptionalCollection::Map),
    is_optional_set: field.optional_collection() == Some(OptionalCollection::Set),
    bare_generic: field.is_bare_generic(generics),
  };
  let skips = |family: Family| (defaults.skips_family(family), own.skips_family(family));
  macro_rules! family {
    ($family:expr, $list:ident, $on_by_default:expr) => {{
      let (type_skips, field_skips) = skips($family);
      merge_family(
        defaults.$list(),
        own.$list(),
        type_skips,
        field_skips,
        $on_by_default,
        field_vis,
        model_vis,
        site,
      )?
    }};
  }

  let getters = family!(Family::Get, getters, true);
  check_roles(&getters, &cx)?;
  let muts = family!(Family::Mut, muts, false);
  check_roles(&muts, &cx)?;
  let type_skips_ref = defaults.skips_family(Family::Ref)
    || (cx.is_optional && defaults.skips_family(Family::OptionalRef));
  let field_skips_ref =
    own.skips_family(Family::Ref) || (cx.is_optional && own.skips_family(Family::OptionalRef));
  let refs = merge_family(
    defaults.refs(),
    own.refs(),
    type_skips_ref,
    field_skips_ref,
    cx.is_optional,
    field_vis,
    model_vis,
    site,
  )?;
  check_roles(&refs, &cx)?;
  let type_skips_ref_mut = defaults.skips_family(Family::RefMut)
    || (cx.is_optional && defaults.skips_family(Family::OptionalRefMut));
  let field_skips_ref_mut = own.skips_family(Family::RefMut)
    || (cx.is_optional && own.skips_family(Family::OptionalRefMut));
  let ref_muts = merge_family(
    defaults.ref_muts(),
    own.ref_muts(),
    type_skips_ref_mut,
    field_skips_ref_mut,
    false,
    field_vis,
    model_vis,
    site,
  )?;
  check_roles(&ref_muts, &cx)?;
  let intos = family!(Family::Into, intos, false);

  // `setter` and `with` state the wrapping: unset, it follows the shape.
  let mut setters = family!(Family::Setter, setters, false);
  for merged in &mut setters {
    let at = merged.entry(Family::Setter.word());
    let spec = &mut merged.spec;
    let wrap_some = spec.wrap_some().unwrap_or(cx.is_optional);
    spec.set_wrap_some(wrap_some);
    check_conversion(
      spec.conversion(),
      spec.common().constness(),
      wrap_some,
      &cx,
      at,
    )?;
  }
  let mut withs = family!(Family::With, withs, false);
  for merged in &mut withs {
    let at = merged.entry(Family::With.word());
    let spec = &mut merged.spec;
    let wrap_some = spec.wrap_some().unwrap_or(cx.is_optional);
    spec.set_wrap_some(wrap_some);
    check_conversion(
      spec.conversion(),
      spec.common().constness(),
      wrap_some,
      &cx,
      at,
    )?;
  }

  let clears = family!(Family::Clear, clears, false);
  let updates = family!(Family::Update, updates, false);
  let mut maybe_sets = family!(Family::MaybeSet, maybe_sets, false);
  let mut maybe_withs = family!(Family::MaybeWith, maybe_withs, false);
  let withouts = family!(Family::Without, withouts, false);
  // The table's word switches `take` on, unless the type-level table switches that default off.
  // Beside a type-level `take` entry, that switch is a conflict for the field to settle.
  let table_take = match field.shape() {
    FieldShape::Seq(_) => Some((ShapeWord::Seq, defaults.seq().take())),
    FieldShape::Map(_) => Some((ShapeWord::Map, defaults.map().take())),
    FieldShape::Set(_) => Some((ShapeWord::Set, defaults.set().take())),
    FieldShape::Plain | FieldShape::Optional(_) => None,
  };
  let own_table_take = match field.shape() {
    FieldShape::Seq(_) => own.seq().take(),
    FieldShape::Map(_) => own.map().take(),
    FieldShape::Set(_) => own.set().take(),
    FieldShape::Plain | FieldShape::Optional(_) => None,
  };
  let shape_take = shape_take_skip(field.shape());
  let type_skips_take =
    defaults.skips_family(Family::Take) || shape_take.is_some_and(|f| defaults.skips_family(f));
  let field_skips_take = own.skips_family(Family::Take)
    || shape_take.is_some_and(|f| own.skips_family(f))
    || own_table_take == Some(false);
  if own_table_take == Some(true) && field_skips_take {
    return Err(refuse(
      site,
      EntrySite::new("take", 0),
      Rule::SkipWithEntry("take"),
    ));
  }
  if let Some((word, Some(false))) = table_take {
    if !defaults.takes().is_empty()
      && !field_skips_take
      && own_table_take != Some(true)
      && !own
        .takes()
        .iter()
        .any(|spec| spec.common().name().is_none())
    {
      return Err(ModelError::new(
        Site::item().with_entry(EntrySite::new(word.word(), 0).with_option("take")),
        Rule::SkipWithEntry("take"),
      ));
    }
  }
  let takes = merge_family(
    defaults.takes(),
    own.takes(),
    type_skips_take && own_table_take != Some(true),
    field_skips_take,
    own_table_take == Some(true) || matches!(table_take, Some((_, None | Some(true)))),
    field_vis,
    model_vis,
    site,
  )?;

  // `replace` is opt-in on collection tables; an explicit `replace = false` at type level beside
  // a type-level `replace` entry is a conflict for the field to settle, as `take = false` is.
  let table_replace = match field.shape() {
    FieldShape::Seq(_) => Some((ShapeWord::Seq, defaults.seq().replace())),
    FieldShape::Map(_) => Some((ShapeWord::Map, defaults.map().replace())),
    FieldShape::Set(_) => Some((ShapeWord::Set, defaults.set().replace())),
    FieldShape::Plain | FieldShape::Optional(_) => None,
  };
  let own_table_replace = match field.shape() {
    FieldShape::Seq(_) => own.seq().replace(),
    FieldShape::Map(_) => own.map().replace(),
    FieldShape::Set(_) => own.set().replace(),
    FieldShape::Plain | FieldShape::Optional(_) => None,
  };
  let shape_replace = shape_replace_skip(field.shape());
  let type_skips_replace = defaults.skips_family(Family::Replace)
    || shape_replace.is_some_and(|f| defaults.skips_family(f));
  let field_skips_replace = own.skips_family(Family::Replace)
    || shape_replace.is_some_and(|f| own.skips_family(f))
    || own_table_replace == Some(false);
  if own_table_replace == Some(true) && field_skips_replace {
    return Err(refuse(
      site,
      EntrySite::new("replace", 0),
      Rule::SkipWithEntry("replace"),
    ));
  }
  if let Some((word, Some(false))) = table_replace {
    if !defaults.replaces().is_empty()
      && !field_skips_replace
      && own_table_replace != Some(true)
      && !own
        .replaces()
        .iter()
        .any(|spec| spec.common().name().is_none())
    {
      return Err(ModelError::new(
        Site::item().with_entry(EntrySite::new(word.word(), 0).with_option("replace")),
        Rule::SkipWithEntry("replace"),
      ));
    }
  }
  let replaces = merge_family(
    defaults.replaces(),
    own.replaces(),
    type_skips_replace && own_table_replace != Some(true),
    field_skips_replace,
    own_table_replace == Some(true) || matches!(table_replace, Some((_, Some(true)))),
    field_vis,
    model_vis,
    site,
  )?;
  let toggles = family!(Family::Toggle, toggles, false);
  let set_ifs = family!(Family::SetIf, set_ifs, false);
  let with_ifs = family!(Family::WithIf, with_ifs, false);

  refuse_const(&updates, site, Rule::ConstUpdate)?;
  refuse_const(&takes, site, Rule::ConstTake)?;
  if !cx.is_optional {
    refuse_const(&clears, site, Rule::ConstClear(Family::Clear.word()))?;
    refuse_const(&withouts, site, Rule::ConstClear(Family::Without.word()))?;
    // A family that needs the word: refused where the field asks for it, and off where only
    // the type does, as a type-level entry reaches only the fields it applies to.
    needs_optional(&mut maybe_sets, site)?;
    needs_optional(&mut maybe_withs, site)?;
  }

  let table_vis = field_vis.or(model_vis);
  let seq = merge_seq(defaults, field, table_vis, &cx)?;
  let map = merge_map(defaults, field, table_vis, &cx)?;
  let set = merge_set(defaults, field, table_vis, &cx)?;
  let optional_seq = merge_optional_seq(defaults, field, table_vis, &cx)?;
  let optional_map = merge_optional_map(defaults, field, table_vis, &cx)?;
  let optional_set = merge_optional_set(defaults, field, table_vis, &cx)?;

  let mut families = Families::new();
  families
    .set_getters(specs(getters))
    .set_muts(specs(muts))
    .set_refs(specs(refs))
    .set_ref_muts(specs(ref_muts))
    .set_intos(specs(intos))
    .set_setters(specs(setters))
    .set_withs(specs(withs))
    .set_clears(specs(clears))
    .set_updates(specs(updates))
    .set_maybe_sets(specs(maybe_sets))
    .set_maybe_withs(specs(maybe_withs))
    .set_withouts(specs(withouts))
    .set_takes(specs(takes))
    .set_replaces(specs(replaces))
    .set_toggles(specs(toggles))
    .set_set_ifs(specs(set_ifs))
    .set_with_ifs(specs(with_ifs))
    .set_seq(seq)
    .set_map(map)
    .set_set(set)
    .set_optional_seq(optional_seq)
    .set_optional_map(optional_map)
    .set_optional_set(optional_set);
  Ok(field.clone().with_families(families))
}

/// Merges the entries of one family: the field's own, and the type's at most one.
#[allow(clippy::too_many_arguments)]
fn merge_family<S: FamilySpec>(
  type_entries: &[S],
  entries: &[S],
  type_skips: bool,
  field_skips: bool,
  on_by_default: bool,
  own_vis: Option<&Visibility>,
  item_vis: Option<&Visibility>,
  site: &Site,
) -> Result<Vec<Merged<S>>, ModelError> {
  let word = S::WORD;
  if field_skips {
    if !entries.is_empty() {
      return Err(refuse(
        site,
        EntrySite::new(word, 0),
        Rule::SkipWithEntry(word),
      ));
    }
    return Ok(Vec::new());
  }

  // Unnamed entries of one family fold in declaration order. Lists append and a repeated
  // single-value option is refused at the second entry.
  let mut default_entry: Option<(usize, S)> = None;
  for (index, entry) in entries.iter().enumerate() {
    let common = entry.spec_common();
    if common.name().is_some() && common.rename().is_some() {
      return Err(refuse(
        site,
        EntrySite::new(word, index).with_option("rename"),
        Rule::NameAndRename,
      ));
    }
    if common.name().is_some() {
      continue;
    }
    match &mut default_entry {
      None => default_entry = Some((index, entry.clone())),
      Some((_, acc)) => {
        if let Err(option) = acc.spec_common_mut().merge_unnamed(entry.spec_common()) {
          return Err(refuse_at(
            site,
            Some(EntrySite::new(word, index)),
            option,
            Rule::DuplicateOption(option),
          ));
        }
        if let Err(option) = acc.merge_unnamed_family(entry) {
          return Err(refuse_at(
            site,
            Some(EntrySite::new(word, index)),
            option,
            Rule::DuplicateOption(option),
          ));
        }
      }
    }
  }

  let inherited = type_entries.first();
  let on = default_entry.is_some() || (!type_skips && (inherited.is_some() || on_by_default));
  let mut merged = Vec::with_capacity(entries.len() + 1);
  if on {
    let (origin, mut spec) = match default_entry {
      Some((index, entry)) => (Some(index), entry),
      None => (None, S::fresh()),
    };
    if spec.spec_common().vis().is_none() {
      if let Some(vis) = own_vis {
        spec.spec_common_mut().set_vis(vis.clone());
      }
    }
    if let Some(type_level) = inherited {
      spec.spec_common_mut().inherit(type_level.spec_common());
      spec.inherit_family(type_level);
    }
    if spec.spec_common().vis().is_none() {
      if let Some(vis) = item_vis {
        spec.spec_common_mut().set_vis(vis.clone());
      }
    }
    merged.push(Merged { origin, spec });
  }
  for (index, entry) in entries.iter().enumerate() {
    if entry.spec_common().name().is_some() {
      let mut spec = entry.clone();
      if spec.spec_common().vis().is_none() {
        if let Some(vis) = own_vis {
          spec.spec_common_mut().set_vis(vis.clone());
        }
      }
      if let Some(type_level) = inherited {
        spec.spec_common_mut().inherit_vis(type_level.spec_common());
      }
      if spec.spec_common().vis().is_none() {
        if let Some(vis) = item_vis {
          spec.spec_common_mut().set_vis(vis.clone());
        }
      }
      merged.push(Merged {
        origin: Some(index),
        spec,
      });
    }
  }
  Ok(merged)
}

/// The view roles: no const view through the traits for a bare type parameter, and a view
/// inside the `Option` only under the word.
fn check_roles<S: ViewRole>(merged: &[Merged<S>], cx: &FieldCx<'_>) -> Result<(), ModelError> {
  for entry in merged {
    let at = entry.entry(S::WORD);
    let view = entry.spec.role_view();
    let through_traits = matches!(view, None | Some(ViewSpec::Trait | ViewSpec::TraitAs(_)));
    if cx.bare_generic && through_traits && entry.spec.spec_common().constness() == Some(true) {
      return Err(refuse_at(cx.site, at, "const", Rule::ConstOnBareGeneric));
    }
    if let Some(ViewSpec::Pinned(pinned)) = view {
      if pinned.inside_option() && !cx.is_optional {
        return Err(refuse_at(
          cx.site,
          at,
          "fn",
          Rule::InsideOptionalWithoutOptional,
        ));
      }
    }
  }
  Ok(())
}

/// The conversion of a `setter` or `with`, with its merged `const` and wrapping.
fn check_conversion(
  conversion: Option<&Conversion>,
  constness: Option<bool>,
  wrap_some: bool,
  cx: &FieldCx<'_>,
  at: Option<EntrySite>,
) -> Result<(), ModelError> {
  if let Some(conversion) = conversion {
    if constness == Some(true) && conversion.is_trait_call() {
      return Err(refuse_at(cx.site, at, "const", Rule::ConstWithInto));
    }
    if let Conversion::Fn(conversion) = conversion {
      if conversion.fallible() && conversion.error().is_none() {
        return Err(refuse_at(cx.site, at, "try", Rule::TryWithoutError));
      }
      if !conversion.fallible() && conversion.error().is_some() {
        return Err(refuse_at(cx.site, at, "error", Rule::ErrorWithoutTry));
      }
    }
  }
  if wrap_some && !cx.is_optional {
    return Err(refuse_entry(cx.site, at, Rule::WrapWithoutOptional));
  }
  Ok(())
}

/// Refuses `const` on a merged entry of a family that is never `const` here.
fn refuse_const<S: FamilySpec>(
  merged: &[Merged<S>],
  site: &Site,
  rule: Rule,
) -> Result<(), ModelError> {
  match merged
    .iter()
    .find(|entry| entry.spec.spec_common().constness() == Some(true))
  {
    Some(entry) => Err(refuse_at(site, entry.entry(S::WORD), "const", rule)),
    None => Ok(()),
  }
}

/// A family that needs the `optional` word, on a field without it: the field's own entries are
/// refused, and an inherited entry is dropped.
fn needs_optional<S: FamilySpec>(
  merged: &mut Vec<Merged<S>>,
  site: &Site,
) -> Result<(), ModelError> {
  if let Some(entry) = merged.iter().find(|entry| entry.origin.is_some()) {
    return Err(refuse_entry(
      site,
      entry.entry(S::WORD),
      Rule::NeedsOptional(S::WORD),
    ));
  }
  merged.clear();
  Ok(())
}

/// Merges the `seq` table: each row's switch.
fn merge_seq(
  defaults: &Families,
  field: &FieldModel,
  table_vis: Option<&Visibility>,
  cx: &FieldCx<'_>,
) -> Result<SeqTable, ModelError> {
  let own = field.families();
  let singular = match field.shape() {
    FieldShape::Seq(shape) => shape.singular(),
    _ => None,
  };
  let mut table = SeqTable::new();
  if !cx.is_seq {
    if own.seq().take().is_some() {
      return Err(refuse(
        cx.site,
        EntrySite::new("take", 0),
        Rule::NeedsSeq("take"),
      ));
    }
    if own.seq().replace().is_some() {
      return Err(refuse(
        cx.site,
        EntrySite::new("replace", 0),
        Rule::NeedsSeq("replace"),
      ));
    }
  }

  for key in SeqKey::ALL {
    let row = own.seq().row(key);
    let word = key.key();
    let at = EntrySite::new(word, 0);
    if !cx.is_seq {
      if row.is_written() {
        return Err(refuse(cx.site, at, Rule::NeedsSeq(word)));
      }
      table.row_mut(key).set_enabled(false);
      continue;
    }
    if row.common().name().is_some() {
      return Err(refuse(
        cx.site,
        at.with_option("name"),
        Rule::OptionNotAllowed("name"),
      ));
    }
    if row.common().constness() == Some(true) {
      return Err(refuse(
        cx.site,
        at.with_option("const"),
        Rule::ConstSeqMethod(word),
      ));
    }
    let has_options = !row.common().is_empty();
    if row.enabled() == Some(false) && has_options {
      return Err(refuse(
        cx.site,
        at,
        Rule::OptionsOnDisabledRow(ShapeWord::Seq, word),
      ));
    }
    let family = Family::Seq(key);
    let field_skips = own.skips_family(family);
    if field_skips && (row.enabled() == Some(true) || has_options) {
      return Err(refuse(cx.site, at, Rule::SkipWithEntry(word)));
    }
    let mut enabled = if field_skips {
      false
    } else if let Some(enabled) = row.enabled() {
      enabled
    } else if defaults.skips_family(family) {
      false
    } else if let Some(enabled) = defaults.seq().row(key).enabled() {
      enabled
    } else {
      key.on_by_default()
    };
    if key.needs_singular() && singular.is_none() {
      if row.enabled() == Some(true) || has_options {
        return Err(refuse(cx.site, at, Rule::AppendWithoutItem));
      }
      enabled = false;
    }
    if !enabled && has_options {
      return Err(refuse(
        cx.site,
        at,
        Rule::OptionsOnDisabledRow(ShapeWord::Seq, word),
      ));
    }
    let mut merged = row.clone();
    merged.set_enabled(enabled);
    if enabled && merged.common().vis().is_none() {
      if let Some(vis) = table_vis {
        merged.common_mut().set_vis(vis.clone());
      }
    }
    table.set_row(key, merged);
  }
  Ok(table)
}

/// Merges the `map` table: each row's switch.
fn merge_map(
  defaults: &Families,
  field: &FieldModel,
  table_vis: Option<&Visibility>,
  cx: &FieldCx<'_>,
) -> Result<MapTable, ModelError> {
  let own = field.families();
  let has_singular = matches!(field.shape(), FieldShape::Map(shape) if shape.singular().is_some());
  let mut table = MapTable::new();
  if !cx.is_map {
    if own.map().take().is_some() {
      return Err(refuse(
        cx.site,
        EntrySite::new("take", 0),
        Rule::NeedsShape(ShapeWord::Map, "take"),
      ));
    }
    if own.map().replace().is_some() {
      return Err(refuse(
        cx.site,
        EntrySite::new("replace", 0),
        Rule::NeedsShape(ShapeWord::Map, "replace"),
      ));
    }
  }
  for &row in MapRow::ALL {
    let spec = own.map().row(row);
    let enabled = merge_table_row(
      defaults,
      own,
      TableRow {
        word: ShapeWord::Map,
        has_word: cx.is_map,
        key: row.key(),
        family: Family::Map(row),
        enabled: spec.enabled(),
        common: spec.common(),
        inherited: defaults.map().row(row).enabled(),
        on_by_default: row.on_by_default(),
        needs_singular: row.needs_singular(),
        has_singular,
      },
      cx.site,
    )?;
    let mut merged = spec.clone();
    if let Some(enabled) = enabled {
      merged.set_enabled(enabled);
      if enabled && merged.common().vis().is_none() {
        if let Some(vis) = table_vis {
          merged.common_mut().set_vis(vis.clone());
        }
      }
    }
    table.set_row(row, merged);
  }
  if let FieldShape::Map(shape) = field.shape() {
    // The rows whose signatures name the key, and the value.
    let named = |rows: &[MapRow]| {
      rows
        .iter()
        .any(|&row| table.row(row).enabled() == Some(true))
    };
    let key = named(&[MapRow::Insert, MapRow::With, MapRow::Extend, MapRow::Retain]);
    let value = named(&[
      MapRow::Get,
      MapRow::GetMut,
      MapRow::Insert,
      MapRow::With,
      MapRow::Extend,
      MapRow::Remove,
      MapRow::Retain,
    ]);
    check_stated_lifetimes(
      ShapeWord::Map,
      &[("key", shape.key(), key), ("value", shape.value(), value)],
      cx.site,
    )?;
  }
  Ok(table)
}

/// Merges the `set` table: each row's switch.
fn merge_set(
  defaults: &Families,
  field: &FieldModel,
  table_vis: Option<&Visibility>,
  cx: &FieldCx<'_>,
) -> Result<SetTable, ModelError> {
  let own = field.families();
  let has_singular = matches!(field.shape(), FieldShape::Set(shape) if shape.singular().is_some());
  let mut table = SetTable::new();
  if !cx.is_set {
    if own.set().take().is_some() {
      return Err(refuse(
        cx.site,
        EntrySite::new("take", 0),
        Rule::NeedsShape(ShapeWord::Set, "take"),
      ));
    }
    if own.set().replace().is_some() {
      return Err(refuse(
        cx.site,
        EntrySite::new("replace", 0),
        Rule::NeedsShape(ShapeWord::Set, "replace"),
      ));
    }
  }
  for &row in SetRow::ALL {
    let spec = own.set().row(row);
    let enabled = merge_table_row(
      defaults,
      own,
      TableRow {
        word: ShapeWord::Set,
        has_word: cx.is_set,
        key: row.key(),
        family: Family::Set(row),
        enabled: spec.enabled(),
        common: spec.common(),
        inherited: defaults.set().row(row).enabled(),
        on_by_default: row.on_by_default(),
        needs_singular: row.needs_singular(),
        has_singular,
      },
      cx.site,
    )?;
    let mut merged = spec.clone();
    if let Some(enabled) = enabled {
      merged.set_enabled(enabled);
      if enabled && merged.common().vis().is_none() {
        if let Some(vis) = table_vis {
          merged.common_mut().set_vis(vis.clone());
        }
      }
    }
    table.set_row(row, merged);
  }
  if let FieldShape::Set(shape) = field.shape() {
    // The rows whose signatures name the member.
    let named = [SetRow::Insert, SetRow::With, SetRow::Extend, SetRow::Retain]
      .iter()
      .any(|&row| table.row(row).enabled() == Some(true));
    check_stated_lifetimes(
      ShapeWord::Set,
      &[("member", shape.member(), named)],
      cx.site,
    )?;
  }
  Ok(table)
}

/// Merges the `optional(seq)` table: each row's switch.
fn merge_optional_seq(
  defaults: &Families,
  field: &FieldModel,
  table_vis: Option<&Visibility>,
  cx: &FieldCx<'_>,
) -> Result<OptionalSeqTable, ModelError> {
  let own = field.families();
  let mut table = OptionalSeqTable::new();
  for &row in OptionalSeqRow::ALL {
    let spec = own.optional_seq().row(row);
    let enabled = merge_table_row(
      defaults,
      own,
      TableRow {
        word: ShapeWord::OptionalSeq,
        has_word: cx.is_optional_seq,
        key: row.key(),
        family: Family::OptionalSeq(row),
        enabled: spec.enabled(),
        common: spec.common(),
        inherited: defaults.optional_seq().row(row).enabled(),
        on_by_default: row.on_by_default(),
        needs_singular: false,
        has_singular: false,
      },
      cx.site,
    )?;
    let mut merged = spec.clone();
    if let Some(enabled) = enabled {
      merged.set_enabled(enabled);
      if enabled && merged.common().vis().is_none() {
        if let Some(vis) = table_vis {
          merged.common_mut().set_vis(vis.clone());
        }
      }
    }
    table.set_row(row, merged);
  }
  Ok(table)
}

/// Merges the `optional(map)` table: each row's switch.
fn merge_optional_map(
  defaults: &Families,
  field: &FieldModel,
  table_vis: Option<&Visibility>,
  cx: &FieldCx<'_>,
) -> Result<OptionalMapTable, ModelError> {
  let own = field.families();
  let mut table = OptionalMapTable::new();
  for &row in OptionalMapRow::ALL {
    let spec = own.optional_map().row(row);
    let enabled = merge_table_row(
      defaults,
      own,
      TableRow {
        word: ShapeWord::OptionalMap,
        has_word: cx.is_optional_map,
        key: row.key(),
        family: Family::OptionalMap(row),
        enabled: spec.enabled(),
        common: spec.common(),
        inherited: defaults.optional_map().row(row).enabled(),
        on_by_default: row.on_by_default(),
        needs_singular: false,
        has_singular: false,
      },
      cx.site,
    )?;
    let mut merged = spec.clone();
    if let Some(enabled) = enabled {
      merged.set_enabled(enabled);
      if enabled && merged.common().vis().is_none() {
        if let Some(vis) = table_vis {
          merged.common_mut().set_vis(vis.clone());
        }
      }
    }
    table.set_row(row, merged);
  }
  Ok(table)
}

/// Merges the `optional(set)` table: each row's switch.
fn merge_optional_set(
  defaults: &Families,
  field: &FieldModel,
  table_vis: Option<&Visibility>,
  cx: &FieldCx<'_>,
) -> Result<OptionalSetTable, ModelError> {
  let own = field.families();
  let mut table = OptionalSetTable::new();
  for &row in OptionalSetRow::ALL {
    let spec = own.optional_set().row(row);
    let enabled = merge_table_row(
      defaults,
      own,
      TableRow {
        word: ShapeWord::OptionalSet,
        has_word: cx.is_optional_set,
        key: row.key(),
        family: Family::OptionalSet(row),
        enabled: spec.enabled(),
        common: spec.common(),
        inherited: defaults.optional_set().row(row).enabled(),
        on_by_default: row.on_by_default(),
        needs_singular: false,
        has_singular: false,
      },
      cx.site,
    )?;
    let mut merged = spec.clone();
    if let Some(enabled) = enabled {
      merged.set_enabled(enabled);
      if enabled && merged.common().vis().is_none() {
        if let Some(vis) = table_vis {
          merged.common_mut().set_vis(vis.clone());
        }
      }
    }
    table.set_row(row, merged);
  }
  Ok(table)
}

/// Refuses a stated key, value or member that elides a lifetime, `&str` or `'_`, where an enabled
/// row names it: each such row binds it in a where-clause, which cannot elide one (E0637). Each
/// entry is the type's option, the type, and whether a row names it.
fn check_stated_lifetimes(
  word: ShapeWord,
  stated: &[(&'static str, Option<&Type>, bool)],
  site: &Site,
) -> Result<(), ModelError> {
  for &(option, ty, named) in stated {
    if ty.is_some_and(contains_explicit_binder) {
      return Err(refuse(
        site,
        EntrySite::new(word.word(), 0).with_option(option),
        Rule::ExplicitBinderInShape(word, option),
      ));
    }
    if named && ty.is_some_and(crate::emit::elides_lifetime) {
      return Err(refuse(
        site,
        EntrySite::new(word.word(), 0).with_option(option),
        Rule::ElidedLifetimeInStatedType(word, option),
      ));
    }
  }
  Ok(())
}

/// The text of the predicates that `attrs` gate an item by, sorted and without repeats.
pub(super) fn cfg_text(attrs: &[Attribute]) -> Vec<String> {
  let mut text: Vec<String> = crate::emit::existence_predicates(&[attrs])
    .iter()
    .map(ToString::to_string)
    .collect();
  text.sort();
  text.dedup();
  text
}

/// A type's actual AST binders, including nested ones; macro tokens have no visible AST.
fn contains_explicit_binder(ty: &Type) -> bool {
  use syn::visit::{self, Visit};

  struct FindBinder(bool);
  impl<'ast> Visit<'ast> for FindBinder {
    fn visit_bound_lifetimes(&mut self, binder: &'ast syn::BoundLifetimes) {
      self.0 |= !binder.lifetimes.is_empty();
      visit::visit_bound_lifetimes(self, binder);
    }

    fn visit_macro(&mut self, _: &'ast syn::Macro) {}
  }

  let mut finder = FindBinder(false);
  finder.visit_type(ty);
  finder.0
}

/// One row of a field's `map` or `members` table, as its merge reads it.
struct TableRow<'a> {
  /// The table's word, and whether the field has it.
  word: ShapeWord,
  has_word: bool,
  /// The row's key, and its family.
  key: &'static str,
  family: Family,
  /// The field's own entry of the row: its switch and its options.
  enabled: Option<bool>,
  common: &'a CommonOptions,
  /// The type-level switch of the row.
  inherited: Option<bool>,
  on_by_default: bool,
  /// Whether the row exists only with a singular, and whether the field has one.
  needs_singular: bool,
  has_singular: bool,
}

/// The switch of one row of a `map` or `members` table: the field's own entry, then its `skip`,
/// the type's `skip`, the type-level switch and the row's default. An entry of the row is refused
/// on a field without the word, with a `name` or with `const`, beside a `skip` of it, and, for the
/// append builder, on a field without a singular.
fn merge_table_row(
  defaults: &Families,
  own: &Families,
  row: TableRow<'_>,
  site: &Site,
) -> Result<Option<bool>, ModelError> {
  let at = EntrySite::new(row.key, 0);
  if !row.has_word {
    if row.enabled.is_some() || !row.common.is_empty() {
      return Err(refuse(site, at, Rule::NeedsShape(row.word, row.key)));
    }
    return Ok(None);
  }
  if row.common.name().is_some() {
    return Err(refuse(
      site,
      at.with_option("name"),
      Rule::OptionNotAllowed("name"),
    ));
  }
  if row.common.constness() == Some(true) {
    return Err(refuse(
      site,
      at.with_option("const"),
      Rule::ConstTableMethod(row.word, row.key),
    ));
  }
  let has_options = !row.common.is_empty();
  if row.enabled == Some(false) && has_options {
    return Err(refuse(
      site,
      at,
      Rule::OptionsOnDisabledRow(row.word, row.key),
    ));
  }
  let field_skips = own.skips_family(row.family);
  if field_skips && (row.enabled == Some(true) || has_options) {
    return Err(refuse(site, at, Rule::SkipWithEntry(row.key)));
  }
  let mut enabled = if field_skips {
    false
  } else if let Some(enabled) = row.enabled {
    enabled
  } else if defaults.skips_family(row.family) {
    false
  } else if let Some(enabled) = row.inherited {
    enabled
  } else {
    row.on_by_default
  };
  if row.needs_singular && !row.has_singular {
    if row.enabled == Some(true) || has_options {
      // The rule cannot name the table, so its site does.
      let at = EntrySite::new(row.word.word(), 0).with_option(row.key);
      return Err(refuse(site, at, Rule::AppendWithoutItem));
    }
    enabled = false;
  }
  if !enabled && has_options {
    return Err(refuse(
      site,
      at,
      Rule::OptionsOnDisabledRow(row.word, row.key),
    ));
  }
  Ok(Some(enabled))
}

fn merge_variant(
  defaults: &VariantFamilies,
  model_vis: Option<&Visibility>,
  variant: &VariantModel,
  site: &Site,
) -> Result<VariantModel, ModelError> {
  let own = variant.families();
  let variant_vis = variant.method_vis();
  let skips = |family: VariantFamily| (defaults.skips_family(family), own.skips_family(family));

  let (type_skips, field_skips) = skips(VariantFamily::Is);
  let predicates = merge_family(
    defaults.predicates(),
    own.predicates(),
    type_skips,
    field_skips,
    true,
    variant_vis,
    model_vis,
    site,
  )?;
  let (type_skips, field_skips) = skips(VariantFamily::Unwrap);
  let mut unwraps = merge_family(
    defaults.unwraps(),
    own.unwraps(),
    type_skips,
    field_skips,
    false,
    variant_vis,
    model_vis,
    site,
  )?;
  let (type_skips, field_skips) = skips(VariantFamily::TryUnwrap);
  let mut try_unwraps = merge_family(
    defaults.try_unwraps(),
    own.try_unwraps(),
    type_skips,
    field_skips,
    false,
    variant_vis,
    model_vis,
    site,
  )?;

  if variant.payload().is_none() {
    needs_payload(&mut unwraps, site)?;
    needs_payload(&mut try_unwraps, site)?;
  }

  let mut families = VariantFamilies::new();
  families
    .set_predicates(specs(predicates))
    .set_unwraps(specs(unwraps))
    .set_try_unwraps(specs(try_unwraps));
  Ok(variant.clone().with_families(families))
}

/// A family that needs a payload, on a variant that is no newtype: the variant's own entries are
/// refused, naming the helper at the variant, and an inherited entry is dropped.
fn needs_payload<S: FamilySpec>(
  merged: &mut Vec<Merged<S>>,
  site: &Site,
) -> Result<(), ModelError> {
  if let Some(entry) = merged.iter().find(|entry| entry.origin.is_some()) {
    return Err(refuse_entry(
      site,
      entry.entry(S::WORD),
      Rule::UnwrapWithoutPayload(S::WORD),
    ));
  }
  merged.clear();
  Ok(())
}

/// The type-level entries of a struct: at most one per family, no option that belongs to one
/// field, no family both skipped and asked for, and switches only in `seq(...)`, `map(...)` and
/// `set(...)`.
fn check_type_level(defaults: &Families) -> Result<(), ModelError> {
  type_level_family(defaults.getters(), defaults.skips_family(Family::Get))?;
  type_level_family(defaults.muts(), defaults.skips_family(Family::Mut))?;
  type_level_family(defaults.refs(), defaults.skips_family(Family::Ref))?;
  type_level_family(defaults.ref_muts(), defaults.skips_family(Family::RefMut))?;
  type_level_family(defaults.intos(), defaults.skips_family(Family::Into))?;
  type_level_family(defaults.setters(), defaults.skips_family(Family::Setter))?;
  type_level_family(defaults.withs(), defaults.skips_family(Family::With))?;
  type_level_family(defaults.clears(), defaults.skips_family(Family::Clear))?;
  type_level_family(defaults.updates(), defaults.skips_family(Family::Update))?;
  type_level_family(
    defaults.maybe_sets(),
    defaults.skips_family(Family::MaybeSet),
  )?;
  type_level_family(
    defaults.maybe_withs(),
    defaults.skips_family(Family::MaybeWith),
  )?;
  type_level_family(defaults.withouts(), defaults.skips_family(Family::Without))?;
  type_level_family(defaults.takes(), defaults.skips_family(Family::Take))?;
  type_level_family(defaults.replaces(), defaults.skips_family(Family::Replace))?;
  type_level_family(defaults.toggles(), defaults.skips_family(Family::Toggle))?;
  type_level_family(defaults.set_ifs(), defaults.skips_family(Family::SetIf))?;
  type_level_family(defaults.with_ifs(), defaults.skips_family(Family::WithIf))?;

  if defaults.seq().take() == Some(true)
    && (defaults.skips_family(Family::Take) || defaults.skips_family(Family::SeqTake))
  {
    return Err(ModelError::new(
      Site::item().with_entry(EntrySite::new("seq", 0).with_option("take")),
      Rule::SkipWithEntry("take"),
    ));
  }
  if defaults.map().take() == Some(true)
    && (defaults.skips_family(Family::Take) || defaults.skips_family(Family::MapTake))
  {
    return Err(ModelError::new(
      Site::item().with_entry(EntrySite::new("map", 0).with_option("take")),
      Rule::SkipWithEntry("take"),
    ));
  }
  if defaults.set().take() == Some(true)
    && (defaults.skips_family(Family::Take) || defaults.skips_family(Family::SetTake))
  {
    return Err(ModelError::new(
      Site::item().with_entry(EntrySite::new("set", 0).with_option("take")),
      Rule::SkipWithEntry("take"),
    ));
  }
  if defaults.seq().replace() == Some(true)
    && (defaults.skips_family(Family::Replace) || defaults.skips_family(Family::SeqReplace))
  {
    return Err(ModelError::new(
      Site::item().with_entry(EntrySite::new("seq", 0).with_option("replace")),
      Rule::SkipWithEntry("replace"),
    ));
  }
  if defaults.map().replace() == Some(true)
    && (defaults.skips_family(Family::Replace) || defaults.skips_family(Family::MapReplace))
  {
    return Err(ModelError::new(
      Site::item().with_entry(EntrySite::new("map", 0).with_option("replace")),
      Rule::SkipWithEntry("replace"),
    ));
  }
  if defaults.set().replace() == Some(true)
    && (defaults.skips_family(Family::Replace) || defaults.skips_family(Family::SetReplace))
  {
    return Err(ModelError::new(
      Site::item().with_entry(EntrySite::new("set", 0).with_option("replace")),
      Rule::SkipWithEntry("replace"),
    ));
  }

  for key in SeqKey::ALL {
    let row = defaults.seq().row(key);
    let at = EntrySite::new(key.key(), 0);
    if let Some(option) = row.common().first_set() {
      return Err(ModelError::new(
        Site::item().with_entry(at.with_option(option)),
        Rule::SeqOptionAtTypeLevel(option),
      ));
    }
    if row.enabled() == Some(true) && defaults.skips_family(Family::Seq(key)) {
      return Err(ModelError::new(
        Site::item().with_entry(at),
        Rule::SkipWithEntry(key.key()),
      ));
    }
  }
  for &row in MapRow::ALL {
    let spec = defaults.map().row(row);
    type_level_table_row(
      defaults,
      ShapeWord::Map,
      row.key(),
      Family::Map(row),
      spec.enabled(),
      spec.common(),
    )?;
  }
  for &row in SetRow::ALL {
    let spec = defaults.set().row(row);
    type_level_table_row(
      defaults,
      ShapeWord::Set,
      row.key(),
      Family::Set(row),
      spec.enabled(),
      spec.common(),
    )?;
  }
  for &row in OptionalSeqRow::ALL {
    let spec = defaults.optional_seq().row(row);
    type_level_table_row(
      defaults,
      ShapeWord::OptionalSeq,
      row.key(),
      Family::OptionalSeq(row),
      spec.enabled(),
      spec.common(),
    )?;
  }
  for &row in OptionalMapRow::ALL {
    let spec = defaults.optional_map().row(row);
    type_level_table_row(
      defaults,
      ShapeWord::OptionalMap,
      row.key(),
      Family::OptionalMap(row),
      spec.enabled(),
      spec.common(),
    )?;
  }
  for &row in OptionalSetRow::ALL {
    let spec = defaults.optional_set().row(row);
    type_level_table_row(
      defaults,
      ShapeWord::OptionalSet,
      row.key(),
      Family::OptionalSet(row),
      spec.enabled(),
      spec.common(),
    )?;
  }
  Ok(())
}

/// A type-level row of the `map` or `members` table: a switch, and no option.
fn type_level_table_row(
  defaults: &Families,
  word: ShapeWord,
  key: &'static str,
  family: Family,
  enabled: Option<bool>,
  common: &CommonOptions,
) -> Result<(), ModelError> {
  let at = EntrySite::new(key, 0);
  if let Some(option) = common.first_set() {
    return Err(ModelError::new(
      Site::item().with_entry(at.with_option(option)),
      Rule::TableOptionAtTypeLevel(word, option),
    ));
  }
  if enabled == Some(true) && defaults.skips_family(family) {
    return Err(ModelError::new(
      Site::item().with_entry(at),
      Rule::SkipWithEntry(key),
    ));
  }
  Ok(())
}

/// The type-level entries of an enum.
fn check_variant_type_level(defaults: &VariantFamilies) -> Result<(), ModelError> {
  type_level_family(
    defaults.predicates(),
    defaults.skips_family(VariantFamily::Is),
  )?;
  type_level_family(
    defaults.unwraps(),
    defaults.skips_family(VariantFamily::Unwrap),
  )?;
  type_level_family(
    defaults.try_unwraps(),
    defaults.skips_family(VariantFamily::TryUnwrap),
  )
}

fn type_level_family<S: FamilySpec>(entries: &[S], skipped: bool) -> Result<(), ModelError> {
  let word = S::WORD;
  for (index, entry) in entries.iter().enumerate() {
    let at = EntrySite::new(word, index);
    let refused = entry
      .spec_common()
      .type_level_refusal()
      .or_else(|| entry.family_type_level_refusal());
    if let Some(option) = refused {
      return Err(ModelError::new(
        Site::item().with_entry(at.with_option(option)),
        Rule::NotAtTypeLevel(option),
      ));
    }
    if index > 0 {
      return Err(ModelError::new(
        Site::item().with_entry(at),
        Rule::DuplicateEntry(word),
      ));
    }
    if skipped {
      return Err(ModelError::new(
        Site::item().with_entry(at),
        Rule::SkipWithEntry(word),
      ));
    }
  }
  Ok(())
}

/// The generated type parameters that a merged field's methods declare, against the item's own.
/// The prefix vitrina reserves for the names its emitters introduce: the `__vitrina_*` locals,
/// parameters and helpers, the type parameters `__VitrinaV` and `__VitrinaI`, and the lifetime
/// `'__vitrina`.
const RESERVED_PREFIX: &str = "__vitrina";

/// Whether `ident` begins with the reserved prefix, without its `r#` and without regard to ASCII
/// case, so that it covers every spelling an emitter uses.
pub(crate) fn is_reserved(ident: &Ident) -> bool {
  let name = ident.unraw().to_string();
  name
    .as_bytes()
    .get(..RESERVED_PREFIX.len())
    .is_some_and(|prefix| prefix.eq_ignore_ascii_case(RESERVED_PREFIX.as_bytes()))
}

/// A path checked by [`check_path`].
#[doc(hidden)]
#[derive(Clone, Copy)]
pub enum PathRef<'a> {
  /// An expression path (`init = "..."`, `default = "..."`, `fn = "..."`): no outer attributes.
  Expr(&'a syn::ExprPath),
  /// A module-style path (`crate = ...`, `derive(...)`): no generic arguments on any segment.
  Module(&'a Path),
}

/// Checks a path for both the grammar and the model: expression paths carry no outer attributes,
/// and module paths carry no generic arguments.
#[doc(hidden)]
pub fn check_path(path: PathRef<'_>) -> Result<(), Rule> {
  match path {
    PathRef::Expr(path) => {
      if !path.attrs.is_empty() {
        return Err(Rule::AttributedPath);
      }
    }
    PathRef::Module(path) => {
      if path.segments.iter().any(|seg| !seg.arguments.is_empty()) {
        return Err(Rule::GenericArgsInModulePath);
      }
    }
  }
  Ok(())
}

fn check_expr_path(path: &syn::ExprPath, site: Site) -> Result<(), ModelError> {
  check_path(PathRef::Expr(path)).map_err(|rule| ModelError::new(site, rule))
}

fn check_module_path(path: &Path, site: Site) -> Result<(), ModelError> {
  check_path(PathRef::Module(path)).map_err(|rule| ModelError::new(site, rule))
}

fn check_callable_path(callable: &Callable, site: &Site, at: EntrySite) -> Result<(), ModelError> {
  if let Callable::Path(path) = callable {
    check_expr_path(path, site.clone().with_entry(at))?;
  }
  Ok(())
}

fn check_role_paths<S: ViewRole>(specs: &[S], site: &Site) -> Result<(), ModelError> {
  for (index, spec) in specs.iter().enumerate() {
    if let Some(ViewSpec::Pinned(pinned)) = spec.role_view() {
      check_callable_path(
        pinned.func(),
        site,
        EntrySite::new(S::WORD, index).with_option("fn"),
      )?;
    }
  }
  Ok(())
}

fn check_conversion_paths<S: FamilySpec>(
  specs: &[S],
  conversion: impl Fn(&S) -> Option<&Conversion>,
  site: &Site,
) -> Result<(), ModelError> {
  for (index, spec) in specs.iter().enumerate() {
    if let Some(Conversion::Fn(conv)) = conversion(spec) {
      check_callable_path(
        conv.func(),
        site,
        EntrySite::new(S::WORD, index).with_option("fn"),
      )?;
    }
  }
  Ok(())
}

fn check_families_paths(families: &Families, site: &Site) -> Result<(), ModelError> {
  check_role_paths(families.getters(), site)?;
  check_role_paths(families.muts(), site)?;
  check_role_paths(families.refs(), site)?;
  check_role_paths(families.ref_muts(), site)?;
  check_conversion_paths(families.setters(), SetterSpec::conversion, site)?;
  check_conversion_paths(families.withs(), WithSpec::conversion, site)?;
  Ok(())
}

/// Refuses the first of `names` that begins with the reserved prefix: then no name of the user's
/// can be one an emitter introduces.
fn check_reserved(names: Vec<(Site, &Ident)>) -> Result<(), ModelError> {
  match names.into_iter().find(|(_, name)| is_reserved(name)) {
    Some((site, name)) => Err(ModelError::new(site, Rule::ReservedName(name.clone()))),
    None => Ok(()),
  }
}

/// Refuses the first identifier in the user's syntax that begins with the reserved prefix: then no
/// expression, path, type or bound of the user's can name what an emitter introduces, such as a
/// builder's parameter or a generated type parameter. The tokens of a macro call are the user's:
/// vitrina cannot read what a macro expands to, so a name it forms or a format string captures is
/// the user's to keep off the prefix.
struct CheckedSyntax {
  site: Site,
  tokens: TokenStream,
  check_reserved: bool,
  check_suffix: bool,
}

fn check_reserved_syntax(syntax: Vec<CheckedSyntax>) -> Result<(), ModelError> {
  for entry in syntax {
    if entry.check_reserved {
      if let Some(name) = first_reserved(entry.tokens.clone()) {
        return Err(ModelError::new(entry.site, Rule::ReservedName(name)));
      }
    }
    if entry.check_suffix {
      if let Some(suffix) = first_string_suffix(entry.tokens) {
        return Err(ModelError::new(entry.site, Rule::LiteralSuffix(suffix)));
      }
    }
  }
  Ok(())
}

#[derive(Clone, Copy)]
enum SyntaxQuery {
  Reserved,
  Suffix,
}

/// Reads Rust syntax, keeping macro arguments and foreign attribute payloads opaque. After a
/// keyword or lifetime label, `!` is negation rather than a macro call, so its group is read.
fn find_outside_macros(tokens: TokenStream, query: SyntaxQuery) -> Option<Ident> {
  let mut tokens = tokens.into_iter().peekable();
  let mut after_tick = false;
  let mut after_name = false;
  let mut after_macro_rules = false;
  while let Some(token) = tokens.next() {
    if matches!(&token, TokenTree::Punct(punct) if punct.as_char() == '#') {
      let bang =
        tokens.next_if(|token| matches!(token, TokenTree::Punct(punct) if punct.as_char() == '!'));
      let group = tokens.next_if(
        |token| matches!(token, TokenTree::Group(group) if group.delimiter() == Delimiter::Bracket),
      );
      if let Some(TokenTree::Group(group)) = group {
        if let Some(attrs) = nested_attribute(token, bang, &group) {
          let mut syntax = Vec::new();
          attrs_syntax_with_values(
            &attrs,
            &Site::item(),
            &mut syntax,
            AttributeValues::Embedded,
          );
          for entry in syntax {
            let enabled = match query {
              SyntaxQuery::Reserved => entry.check_reserved,
              SyntaxQuery::Suffix => entry.check_suffix,
            };
            if enabled {
              if let Some(found) = find_outside_macros(entry.tokens, query) {
                return Some(found);
              }
            }
          }
        } else if let Some(found) = find_outside_macros(group.stream(), query) {
          return Some(found);
        }
      }
      after_tick = false;
      after_name = false;
      after_macro_rules = false;
      continue;
    }
    match (query, &token) {
      (SyntaxQuery::Reserved, TokenTree::Ident(ident)) if is_reserved(ident) => {
        return Some(ident.clone());
      }
      (SyntaxQuery::Suffix, TokenTree::Literal(literal)) => {
        let suffix = match syn::Lit::new(literal.clone()) {
          syn::Lit::Str(lit) => lit.suffix().to_owned(),
          syn::Lit::ByteStr(lit) => lit.suffix().to_owned(),
          syn::Lit::CStr(lit) => lit.suffix().to_owned(),
          _ => String::new(),
        };
        if !suffix.is_empty() {
          return Some(Ident::new(&suffix, literal.span()));
        }
      }
      _ => {}
    }
    match token {
      TokenTree::Punct(punct) if punct.as_char() == '\'' => {
        after_tick = true;
        after_name = false;
        after_macro_rules = false;
        continue;
      }
      TokenTree::Ident(ident) => {
        after_macro_rules = !after_tick && ident == "macro_rules";
        after_name = !after_tick && !is_keyword(&ident);
        after_tick = false;
        continue;
      }
      TokenTree::Punct(punct) if punct.as_char() == '!' && after_macro_rules => {
        if let Some(TokenTree::Ident(name)) =
          tokens.next_if(|token| matches!(token, TokenTree::Ident(_)))
        {
          if matches!(query, SyntaxQuery::Reserved) && is_reserved(&name) {
            return Some(name);
          }
          let body = tokens.next_if(|token| {
            matches!(
              token,
              TokenTree::Group(group)
                if matches!(group.delimiter(), Delimiter::Parenthesis | Delimiter::Bracket | Delimiter::Brace)
            )
          });
          if body.is_none() {
            after_macro_rules = name == "macro_rules";
            after_name = !is_keyword(&name);
            after_tick = false;
            continue;
          }
        } else if matches!(tokens.peek(), Some(TokenTree::Group(_))) {
          tokens.next();
        }
      }
      TokenTree::Punct(punct) if punct.as_char() == '!' && after_name => {
        if matches!(tokens.peek(), Some(TokenTree::Group(_))) {
          tokens.next();
        }
      }
      TokenTree::Group(group) => {
        if let Some(found) = find_outside_macros(group.stream(), query) {
          return Some(found);
        }
      }
      TokenTree::Punct(_) | TokenTree::Literal(_) => {}
    }
    after_tick = false;
    after_name = false;
    after_macro_rules = false;
  }
  None
}

/// Parses one outer or inner attribute; malformed syntax is scanned normally.
fn nested_attribute(
  pound: TokenTree,
  bang: Option<TokenTree>,
  group: &Group,
) -> Option<Vec<Attribute>> {
  let inner = bang.is_some();
  let mut tokens = TokenStream::new();
  tokens.extend([pound]);
  tokens.extend(bang);
  tokens.extend([TokenTree::Group(group.clone())]);
  if inner {
    Attribute::parse_inner.parse2(tokens)
  } else {
    Attribute::parse_outer.parse2(tokens)
  }
  .ok()
}

/// The suffix of the first string literal in `tokens` that has one, `"abc"oops`, outside the
/// tokens of a macro call, with the literal's span: Rust reads it as one literal, and its value
/// would drop the suffix.
#[doc(hidden)]
pub fn first_string_suffix(tokens: TokenStream) -> Option<Ident> {
  find_outside_macros(tokens, SyntaxQuery::Suffix)
}

/// The first identifier in `tokens` that begins with the reserved prefix, a lifetime's included.
/// A macro call's path is read, and its tokens are not: a name that is no keyword or label, then
/// `!`, then a group, as `format!(...)`. After a keyword or label, `!` is a negation, as in
/// `if !(a)` or `break 'done !(a)`, whose group is read.
#[doc(hidden)]
pub fn first_reserved(tokens: TokenStream) -> Option<Ident> {
  find_outside_macros(tokens, SyntaxQuery::Reserved)
}

/// Whether `ty` holds an `impl Trait` in a type position, at any depth: in a reference, a tuple, a
/// slice or an array's element, a path's type arguments, an associated type or a bound. A const
/// expression, an array's length and a macro hold none that this reads.
pub(crate) fn holds_impl_trait(ty: &Type) -> bool {
  match ty {
    Type::ImplTrait(_) => true,
    Type::Array(array) => holds_impl_trait(&array.elem),
    Type::Group(group) => holds_impl_trait(&group.elem),
    Type::Paren(paren) => holds_impl_trait(&paren.elem),
    Type::Ptr(ptr) => holds_impl_trait(&ptr.elem),
    Type::Reference(reference) => holds_impl_trait(&reference.elem),
    Type::Slice(slice) => holds_impl_trait(&slice.elem),
    Type::Tuple(tuple) => tuple.elems.iter().any(holds_impl_trait),
    Type::Path(path) => {
      path
        .qself
        .as_ref()
        .is_some_and(|qself| holds_impl_trait(&qself.ty))
        || path_holds_impl_trait(&path.path)
    }
    Type::TraitObject(object) => object.bounds.iter().any(bound_holds_impl_trait),
    Type::FnPtr(fn_ptr) => {
      fn_ptr.inputs.iter().any(|arg| holds_impl_trait(&arg.ty))
        || matches!(&fn_ptr.output, syn::ReturnType::Type(_, ty) if holds_impl_trait(ty))
    }
    _ => false,
  }
}

fn path_holds_impl_trait(path: &syn::Path) -> bool {
  path
    .segments
    .iter()
    .any(|segment| match &segment.arguments {
      syn::PathArguments::None => false,
      syn::PathArguments::AngleBracketed(arguments) => args_hold_impl_trait(&arguments.args),
      syn::PathArguments::Parenthesized(arguments) => {
        arguments
          .inputs
          .iter()
          .any(|input| holds_impl_trait(&input.ty))
          || matches!(&arguments.output, syn::ReturnType::Type(_, ty) if holds_impl_trait(ty))
      }
    })
}

/// Whether generic arguments hold an `impl Trait`: a type argument, or a binding's type, bounds
/// or own arguments, `Item<impl Send> = u8`.
fn args_hold_impl_trait(
  args: &syn::punctuated::Punctuated<syn::GenericArgument, syn::Token![,]>,
) -> bool {
  args.iter().any(|argument| match argument {
    syn::GenericArgument::Type(ty) => holds_impl_trait(ty),
    syn::GenericArgument::AssocType(assoc) => {
      holds_impl_trait(&assoc.ty)
        || assoc
          .generics
          .as_ref()
          .is_some_and(|generics| args_hold_impl_trait(&generics.args))
    }
    syn::GenericArgument::Constraint(constraint) => {
      constraint.bounds.iter().any(bound_holds_impl_trait)
        || constraint
          .generics
          .as_ref()
          .is_some_and(|generics| args_hold_impl_trait(&generics.args))
    }
    _ => false,
  })
}

fn bound_holds_impl_trait(bound: &syn::TypeParamBound) -> bool {
  matches!(bound, syn::TypeParamBound::Trait(bound) if path_holds_impl_trait(&bound.path))
}

/// Whether `ident` is treated as a non-macro keyword. Raw identifiers and `gen` remain eligible as
/// macro names so their argument tokens stay opaque.
pub(crate) fn is_keyword(ident: &Ident) -> bool {
  const KEYWORDS: [&str; 51] = [
    "Self", "abstract", "as", "async", "await", "become", "box", "break", "const", "continue",
    "crate", "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "self", "static", "struct", "super", "trait", "true", "try", "type", "typeof",
    "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
  ];
  KEYWORDS.contains(&ident.to_string().as_str())
}

fn push_syntax(out: &mut Vec<CheckedSyntax>, site: Site, syntax: &impl ToTokens) {
  out.push(CheckedSyntax {
    site,
    tokens: syntax.to_token_stream(),
    check_reserved: true,
    check_suffix: true,
  });
}

fn push_reserved_only(out: &mut Vec<CheckedSyntax>, site: Site, syntax: &impl ToTokens) {
  out.push(CheckedSyntax {
    site,
    tokens: syntax.to_token_stream(),
    check_reserved: true,
    check_suffix: false,
  });
}

fn push_suffix_only(out: &mut Vec<CheckedSyntax>, site: Site, syntax: &impl ToTokens) {
  out.push(CheckedSyntax {
    site,
    tokens: syntax.to_token_stream(),
    check_reserved: false,
    check_suffix: true,
  });
}

/// The item's generic parameters, with their bounds and defaults, its where-clause, its
/// visibility and the path of the runtime.
fn item_syntax(
  generics: &Generics,
  vis: &Visibility,
  crate_path: &Path,
  out: &mut Vec<CheckedSyntax>,
) {
  push_syntax(out, Site::item(), generics);
  if let Some(where_clause) = &generics.where_clause {
    push_syntax(out, Site::item(), where_clause);
  }
  push_syntax(out, Site::item(), vis);
  push_syntax(out, Site::item(), crate_path);
}

/// The bounds and the visibility of an entry.
fn common_syntax(common: &CommonOptions, site: &Site, at: EntrySite, out: &mut Vec<CheckedSyntax>) {
  for bound in common.bounds() {
    push_syntax(out, site.clone().with_entry(at.with_option("bound")), bound);
  }
  if let Some(vis) = common.vis() {
    push_syntax(out, site.clone().with_entry(at.with_option("vis")), vis);
  }
  explicit_attrs_syntax(
    common.attrs(),
    &site.clone().with_entry(at.with_option("attrs")),
    out,
  );
}

/// The paths of the attributes and the derives the whole item keeps on itself.
fn kept_syntax(attrs: &[Attribute], derives: &[Path], out: &mut Vec<CheckedSyntax>) {
  attrs_syntax(attrs, &Site::item(), out);
  for derive in derives {
    push_syntax(out, Site::item(), derive);
  }
}

/// Checks attribute paths, visible cfg predicates, and built-in attribute values, including those
/// nested in `cfg_attr`.
fn attrs_syntax(attrs: &[Attribute], site: &Site, out: &mut Vec<CheckedSyntax>) {
  attrs_syntax_with_values(attrs, site, out, AttributeValues::Kept);
}

/// Attributes supplied explicitly through vitrina's `attrs(...)` option also have their values
/// checked for reserved identifiers and suffixed strings.
fn explicit_attrs_syntax(attrs: &[Attribute], site: &Site, out: &mut Vec<CheckedSyntax>) {
  attrs_syntax_with_values(attrs, site, out, AttributeValues::Explicit);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AttributeValues {
  Kept,
  Explicit,
  Embedded,
}

fn attrs_syntax_with_values(
  attrs: &[Attribute],
  site: &Site,
  out: &mut Vec<CheckedSyntax>,
  values: AttributeValues,
) {
  let not_cfg_attr = |meta: &Meta| !crate::emit::is_builtin(meta.path(), "cfg_attr");
  for (_, meta) in crate::emit::select_attrs(attrs, &not_cfg_attr) {
    push_syntax(out, site.clone(), meta.path());
    if let Meta::List(list) = &meta {
      if crate::emit::is_builtin(&list.path, "derive") {
        if let Ok(paths) = list
          .parse_args_with(syn::punctuated::Punctuated::<Path, syn::Token![,]>::parse_terminated)
        {
          for path in paths {
            push_syntax(out, site.clone(), &path);
          }
        }
      }
    }
  }
  for attr in attrs {
    meta_value_syntax(&attr.meta, site, out, values);
  }
}

fn meta_value_syntax(
  meta: &Meta,
  site: &Site,
  out: &mut Vec<CheckedSyntax>,
  values: AttributeValues,
) {
  let push_cfg = |out: &mut Vec<CheckedSyntax>, tokens: &TokenStream| {
    if values != AttributeValues::Kept {
      push_syntax(out, site.clone(), tokens);
    } else {
      push_reserved_only(out, site.clone(), tokens);
    }
  };
  match meta {
    Meta::Path(_) => {}
    Meta::NameValue(nv)
      if values == AttributeValues::Explicit
        || (values == AttributeValues::Embedded && is_builtin_attr_value(&nv.path)) =>
    {
      push_syntax(out, site.clone(), &nv.value);
    }
    Meta::NameValue(nv) if is_builtin_attr_value(&nv.path) => {
      push_reserved_only(out, site.clone(), &nv.value);
    }
    Meta::NameValue(_) => {}
    Meta::List(list) => {
      if crate::emit::is_builtin(&list.path, "cfg_attr") {
        let crate::__private::CfgAttr {
          predicate: cond,
          metas,
          ..
        } = crate::__private::parse_cfg_attr(&list.tokens);
        push_cfg(out, &cond);
        for inner in metas {
          meta_value_syntax(&inner, site, out, values);
        }
      } else if crate::emit::is_builtin(&list.path, "cfg") {
        push_cfg(out, &list.tokens);
      } else if values != AttributeValues::Kept && is_builtin_attr_list(&list.path) {
        push_suffix_only(out, site.clone(), &list.tokens);
      }
    }
  }
}

fn is_builtin_attr_value(path: &Path) -> bool {
  ["doc", "deprecated", "must_use"]
    .iter()
    .any(|name| crate::emit::is_builtin(path, name))
}

fn is_builtin_attr_list(path: &Path) -> bool {
  const BUILTINS: [&str; 11] = [
    "allow",
    "cfg",
    "deny",
    "deprecated",
    "doc",
    "expect",
    "forbid",
    "must_use",
    "target_feature",
    "track_caller",
    "warn",
  ];
  BUILTINS
    .iter()
    .any(|name| crate::emit::is_builtin(path, name))
}

/// The types and the function of a conversion.
fn conversion_syntax(
  conversion: &Conversion,
  site: &Site,
  at: EntrySite,
  out: &mut Vec<CheckedSyntax>,
) {
  match conversion {
    Conversion::None | Conversion::Into => {}
    Conversion::TryInto(conversion) => {
      if let Some(error) = conversion.error() {
        push_syntax(out, site.clone().with_entry(at.with_option("error")), error);
      }
    }
    Conversion::Fn(conversion) => {
      if let Some(ty) = conversion.ty() {
        push_syntax(out, site.clone().with_entry(at.with_option("type")), ty);
      }
      callable_syntax(
        conversion.func(),
        site.clone().with_entry(at.with_option("fn")),
        out,
      );
      if let Some(error) = conversion.error() {
        push_syntax(out, site.clone().with_entry(at.with_option("error")), error);
      }
    }
  }
}

fn callable_syntax(callable: &Callable, site: Site, out: &mut Vec<CheckedSyntax>) {
  match callable {
    Callable::Path(path) => push_syntax(out, site, path),
    Callable::Expr(expr) => push_syntax(out, site, expr),
  }
}

/// The bounds and visibility of each entry of a family.
fn entries_syntax<S: FamilySpec>(specs: &[S], site: &Site, out: &mut Vec<CheckedSyntax>) {
  for (index, spec) in specs.iter().enumerate() {
    common_syntax(
      spec.spec_common(),
      site,
      EntrySite::new(S::WORD, index),
      out,
    );
  }
}

/// The bounds, visibility and view of each entry of a view role.
fn roles_syntax<S: ViewRole>(specs: &[S], site: &Site, out: &mut Vec<CheckedSyntax>) {
  entries_syntax(specs, site, out);
  for (index, spec) in specs.iter().enumerate() {
    let at = EntrySite::new(S::WORD, index);
    match spec.role_view() {
      Some(ViewSpec::TraitAs(ty)) => {
        push_syntax(out, site.clone().with_entry(at.with_option("type")), ty);
      }
      Some(ViewSpec::Pinned(pinned)) => {
        push_syntax(
          out,
          site.clone().with_entry(at.with_option("type")),
          pinned.ty(),
        );
        callable_syntax(
          pinned.func(),
          site.clone().with_entry(at.with_option("fn")),
          out,
        );
      }
      _ => {}
    }
  }
}

/// The conversion of each `set` or `with` entry.
fn conversions_syntax<S: FamilySpec>(
  specs: &[S],
  conversion: impl Fn(&S) -> Option<&Conversion>,
  site: &Site,
  out: &mut Vec<CheckedSyntax>,
) {
  entries_syntax(specs, site, out);
  for (index, spec) in specs.iter().enumerate() {
    if let Some(conversion) = conversion(spec) {
      conversion_syntax(conversion, site, EntrySite::new(S::WORD, index), out);
    }
  }
}

/// Everything a field's families hold, the rows of its tables included.
fn families_syntax(families: &Families, site: &Site, out: &mut Vec<CheckedSyntax>) {
  roles_syntax(families.getters(), site, out);
  roles_syntax(families.muts(), site, out);
  roles_syntax(families.refs(), site, out);
  roles_syntax(families.ref_muts(), site, out);
  entries_syntax(families.intos(), site, out);
  conversions_syntax(families.setters(), SetterSpec::conversion, site, out);
  conversions_syntax(families.withs(), WithSpec::conversion, site, out);
  entries_syntax(families.clears(), site, out);
  entries_syntax(families.updates(), site, out);
  entries_syntax(families.maybe_sets(), site, out);
  entries_syntax(families.maybe_withs(), site, out);
  entries_syntax(families.withouts(), site, out);
  entries_syntax(families.takes(), site, out);
  entries_syntax(families.replaces(), site, out);
  entries_syntax(families.toggles(), site, out);
  entries_syntax(families.set_ifs(), site, out);
  entries_syntax(families.with_ifs(), site, out);
  for key in SeqKey::ALL {
    let at = EntrySite::new(key.key(), 0);
    common_syntax(families.seq().row(key).common(), site, at, out);
  }
  for &row in MapRow::ALL {
    let at = EntrySite::new(row.key(), 0);
    common_syntax(families.map().row(row).common(), site, at, out);
  }
  for &row in SetRow::ALL {
    let at = EntrySite::new(row.key(), 0);
    common_syntax(families.set().row(row).common(), site, at, out);
  }
  for &row in OptionalSeqRow::ALL {
    let at = EntrySite::new(row.key(), 0);
    common_syntax(families.optional_seq().row(row).common(), site, at, out);
  }
  for &row in OptionalMapRow::ALL {
    let at = EntrySite::new(row.key(), 0);
    common_syntax(families.optional_map().row(row).common(), site, at, out);
  }
  for &row in OptionalSetRow::ALL {
    let at = EntrySite::new(row.key(), 0);
    common_syntax(families.optional_set().row(row).common(), site, at, out);
  }
}

/// Everything a variant's families hold.
fn variant_families_syntax(families: &VariantFamilies, site: &Site, out: &mut Vec<CheckedSyntax>) {
  entries_syntax(families.predicates(), site, out);
  entries_syntax(families.unwraps(), site, out);
  entries_syntax(families.try_unwraps(), site, out);
}

/// Refuses a type or const parameter with the item's name: every impl the emitters write names
/// the item, as `impl<State> State<State>`, and there the parameter would hide it (E0109, E0747).
fn check_item_name(item: &Ident, generics: &Generics) -> Result<(), ModelError> {
  let item = item.unraw();
  let shadow = generics
    .type_params()
    .map(|param| &param.ident)
    .chain(generics.const_params().map(|param| &param.ident))
    .find(|param| param.unraw() == item);
  match shadow {
    Some(param) => Err(ModelError::new(
      Site::item(),
      Rule::ParamNamedLikeItem(param.clone()),
    )),
    None => Ok(()),
  }
}

/// The names of an item's generic parameters, lifetimes included, at the item's site.
fn generic_names(generics: &Generics) -> impl Iterator<Item = (Site, &Ident)> {
  generics.params.iter().map(|param| {
    let name = match param {
      syn::GenericParam::Lifetime(param) => &param.lifetime.ident,
      syn::GenericParam::Type(param) => &param.ident,
      syn::GenericParam::Const(param) => &param.ident,
    };
    (Site::item(), name)
  })
}

/// The `name` and `rename` of each entry of a family, with the entry's site.
fn entry_names<S: FamilySpec>(specs: &[S]) -> impl Iterator<Item = (EntrySite, &Ident)> {
  specs.iter().enumerate().flat_map(|(index, spec)| {
    let common = spec.spec_common();
    [("name", common.name()), ("rename", common.rename())]
      .into_iter()
      .filter_map(move |(option, name)| {
        name.map(|name| (EntrySite::new(S::WORD, index).with_option(option), name))
      })
  })
}

/// The `name` and `rename` of every entry of a field's families, the rows of its tables included.
fn family_names(families: &Families) -> Vec<(EntrySite, &Ident)> {
  let mut names: Vec<(EntrySite, &Ident)> = entry_names(families.getters())
    .chain(entry_names(families.muts()))
    .chain(entry_names(families.refs()))
    .chain(entry_names(families.ref_muts()))
    .chain(entry_names(families.intos()))
    .chain(entry_names(families.setters()))
    .chain(entry_names(families.withs()))
    .chain(entry_names(families.clears()))
    .chain(entry_names(families.updates()))
    .chain(entry_names(families.maybe_sets()))
    .chain(entry_names(families.maybe_withs()))
    .chain(entry_names(families.withouts()))
    .chain(entry_names(families.takes()))
    .chain(entry_names(families.replaces()))
    .chain(entry_names(families.toggles()))
    .chain(entry_names(families.set_ifs()))
    .chain(entry_names(families.with_ifs()))
    .collect();
  let rows = SeqKey::ALL
    .into_iter()
    .map(|key| (key.key(), families.seq().row(key).common()))
    .chain(
      MapRow::ALL
        .iter()
        .map(|&row| (row.key(), families.map().row(row).common())),
    )
    .chain(
      SetRow::ALL
        .iter()
        .map(|&row| (row.key(), families.set().row(row).common())),
    )
    .chain(
      OptionalSeqRow::ALL
        .iter()
        .map(|&row| (row.key(), families.optional_seq().row(row).common())),
    )
    .chain(
      OptionalMapRow::ALL
        .iter()
        .map(|&row| (row.key(), families.optional_map().row(row).common())),
    )
    .chain(
      OptionalSetRow::ALL
        .iter()
        .map(|&row| (row.key(), families.optional_set().row(row).common())),
    );
  for (key, common) in rows {
    for (option, name) in [("name", common.name()), ("rename", common.rename())] {
      if let Some(name) = name {
        names.push((EntrySite::new(key, 0).with_option(option), name));
      }
    }
  }
  names
}

/// The function and the constant generated from a field's default have one name each, the
/// constant is no `const fn` and takes no `bound`, and the default itself needs a consumer.
fn check_field_default(
  field: &FieldModel,
  site: &Site,
  has_ctor_or_default: bool,
) -> Result<(), ModelError> {
  let Some(default) = field.default() else {
    return Ok(());
  };
  if let Some(func) = default.func() {
    if func.common().rename().is_some() {
      let at = EntrySite::new("default", 0).with_option("rename");
      return Err(refuse(site, at, Rule::OptionNotAllowed("rename")));
    }
  }
  if let Some(constant) = default.constant() {
    let refused = if constant.common().rename().is_some() {
      Some("rename")
    } else if constant.common().constness().is_some() {
      Some("const")
    } else if !constant.common().bounds().is_empty() {
      Some("bound")
    } else {
      None
    };
    if let Some(option) = refused {
      let at = EntrySite::new("default", 0).with_option(option);
      return Err(refuse(site, at, Rule::OptionNotAllowed(option)));
    }
  }
  if !has_ctor_or_default && default.func().is_none() && default.constant().is_none() {
    return Err(refuse(
      site,
      EntrySite::new("default", 0),
      Rule::UnusedFieldDefault,
    ));
  }
  Ok(())
}

/// Refuses a constructor that `Default` would delegate to but cannot call: a fallible one, or one
/// with `target_feature`, which the safe `default` may not call (E0133). There is no fallback.
fn check_delegate(ctor: &CtorModel, at: &Site) -> Result<(), ModelError> {
  if ctor.is_fallible() {
    return Err(ModelError::new(
      at.clone(),
      Rule::DelegateToFallibleCtor(ctor.name().clone()),
    ));
  }
  if crate::emit::has_target_feature(ctor.common().attrs()) {
    return Err(ModelError::new(
      at.clone(),
      Rule::TargetFeatureOnCalledItem(ctor.name().clone()),
    ));
  }
  Ok(())
}

/// Refuses `target_feature` on a field's generated default function or constant: constructors
/// and `Default` call them from safe functions without the feature (E0133).
fn check_default_helper_features(
  field: &FieldModel,
  site: &Site,
  stem: &str,
) -> Result<(), ModelError> {
  let Some(default) = field.default() else {
    return Ok(());
  };
  let named = |name: Option<&Ident>, default_name: String| {
    name
      .cloned()
      .unwrap_or_else(|| Ident::new(&default_name, Span::call_site()))
  };
  if let Some(func) = default.func() {
    if crate::emit::has_target_feature(func.common().attrs()) {
      let name = named(func.common().name(), format!("default_{stem}"));
      let at = EntrySite::new("default", 0).with_option("fn");
      return Err(refuse(site, at, Rule::TargetFeatureOnCalledItem(name)));
    }
  }
  if let Some(constant) = default.constant() {
    if crate::emit::has_target_feature(constant.common().attrs()) {
      let name = named(
        constant.common().name(),
        format!("DEFAULT_{}", stem.to_ascii_uppercase()),
      );
      let at = EntrySite::new("default", 0).with_option("const");
      return Err(refuse(site, at, Rule::TargetFeatureOnCalledItem(name)));
    }
  }
  Ok(())
}

/// The entry of `field` for the constructor `ctor`: its own, or the one for every constructor.
pub(crate) fn role_for<'a>(field: &'a FieldModel, ctor: &Ident) -> Option<&'a CtorRole> {
  let roles = field.ctor_roles();
  let ctor_key = crate::emit::names::ident_key(ctor);
  roles
    .iter()
    .find(|role| {
      role
        .ctor()
        .is_some_and(|c| crate::emit::names::ident_key(c) == ctor_key)
    })
    .or_else(|| roles.iter().find(|role| role.ctor().is_none()))
}

/// Whether `field` is a parameter of a constructor in which its entry is `role`.
///
/// `arg` makes it one, and an initialiser makes it none. Otherwise its own default makes it none,
/// unless the entry converts the parameter, since a conversion needs a parameter to convert.
pub(crate) fn is_parameter(field: &FieldModel, role: Option<&CtorRole>) -> bool {
  match role {
    Some(role) if role.arg() => true,
    Some(role) if role.init().is_some() => false,
    Some(role) => field.default().is_none() || !matches!(role.conversion(), Conversion::None),
    None => field.default().is_none(),
  }
}

/// Whether `field`'s default generates a function or a constant without an explicit `name`.
fn field_default_needs_stem(field: &FieldModel) -> bool {
  let Some(default) = field.default() else {
    return false;
  };
  default
    .func()
    .is_some_and(|spec| spec.common().name().is_none())
    || default
      .constant()
      .is_some_and(|spec| spec.common().name().is_none())
}

/// Whether a merged field generates any method.
fn generates_any(families: &Families) -> bool {
  let empty = [
    families.getters().is_empty(),
    families.muts().is_empty(),
    families.refs().is_empty(),
    families.ref_muts().is_empty(),
    families.intos().is_empty(),
    families.setters().is_empty(),
    families.withs().is_empty(),
    families.clears().is_empty(),
    families.updates().is_empty(),
    families.maybe_sets().is_empty(),
    families.maybe_withs().is_empty(),
    families.withouts().is_empty(),
    families.takes().is_empty(),
    families.replaces().is_empty(),
    families.toggles().is_empty(),
    families.set_ifs().is_empty(),
    families.with_ifs().is_empty(),
  ];
  empty.into_iter().any(|empty| !empty)
    || SeqKey::ALL
      .into_iter()
      .any(|key| families.seq().row(key).enabled() == Some(true))
    || MapRow::ALL
      .iter()
      .any(|&row| families.map().row(row).enabled() == Some(true))
    || SetRow::ALL
      .iter()
      .any(|&row| families.set().row(row).enabled() == Some(true))
    || OptionalSeqRow::ALL
      .iter()
      .any(|&row| families.optional_seq().row(row).enabled() == Some(true))
    || OptionalMapRow::ALL
      .iter()
      .any(|&row| families.optional_map().row(row).enabled() == Some(true))
    || OptionalSetRow::ALL
      .iter()
      .any(|&row| families.optional_set().row(row).enabled() == Some(true))
}

/// The entry site and word of the first family, table switch, or skip that a set of type-level
/// entries writes.
fn first_written_family(defaults: &Families) -> Option<(EntrySite, &'static str)> {
  let written = [
    (!defaults.getters().is_empty(), Family::Get),
    (!defaults.muts().is_empty(), Family::Mut),
    (!defaults.refs().is_empty(), Family::Ref),
    (!defaults.ref_muts().is_empty(), Family::RefMut),
    (!defaults.intos().is_empty(), Family::Into),
    (!defaults.setters().is_empty(), Family::Setter),
    (!defaults.withs().is_empty(), Family::With),
    (!defaults.clears().is_empty(), Family::Clear),
    (!defaults.updates().is_empty(), Family::Update),
    (!defaults.maybe_sets().is_empty(), Family::MaybeSet),
    (!defaults.maybe_withs().is_empty(), Family::MaybeWith),
    (!defaults.withouts().is_empty(), Family::Without),
    (!defaults.takes().is_empty(), Family::Take),
    (!defaults.replaces().is_empty(), Family::Replace),
    (!defaults.toggles().is_empty(), Family::Toggle),
    (!defaults.set_ifs().is_empty(), Family::SetIf),
    (!defaults.with_ifs().is_empty(), Family::WithIf),
  ];
  written
    .into_iter()
    .find_map(|(written, family)| {
      written.then(|| {
        let word = family.word();
        (EntrySite::new(word, 0), word)
      })
    })
    .or_else(|| {
      defaults
        .seq()
        .is_written()
        .then(|| (EntrySite::new("seq", 0), "seq"))
    })
    .or_else(|| {
      defaults
        .map()
        .is_written()
        .then(|| (EntrySite::new("map", 0), "map"))
    })
    .or_else(|| {
      defaults
        .set()
        .is_written()
        .then(|| (EntrySite::new("set", 0), "set"))
    })
    .or_else(|| {
      defaults
        .optional_seq()
        .is_written()
        .then(|| (EntrySite::new("optional(seq)", 0), "optional(seq)"))
    })
    .or_else(|| {
      defaults
        .optional_map()
        .is_written()
        .then(|| (EntrySite::new("optional(map)", 0), "optional(map)"))
    })
    .or_else(|| {
      defaults
        .optional_set()
        .is_written()
        .then(|| (EntrySite::new("optional(set)", 0), "optional(set)"))
    })
    .or_else(|| {
      defaults
        .skip_all()
        .then(|| (EntrySite::new("skip", 0), "skip"))
    })
    .or_else(|| first_skipped_family(defaults.skips()))
}

fn first_skipped_family(skips: &[Family]) -> Option<(EntrySite, &'static str)> {
  let &first = skips.first()?;
  let (opt, word) = if SeqKey::ALL
    .iter()
    .all(|&key| skips.contains(&Family::Seq(key)))
  {
    ("seq", "seq")
  } else if MapRow::ALL
    .iter()
    .all(|&row| skips.contains(&Family::Map(row)))
  {
    ("map", "map")
  } else if SetRow::ALL
    .iter()
    .all(|&row| skips.contains(&Family::Set(row)))
  {
    ("set", "set")
  } else if OptionalSeqRow::ALL
    .iter()
    .all(|&row| skips.contains(&Family::OptionalSeq(row)))
  {
    ("optional(seq)", "optional(seq)")
  } else if OptionalMapRow::ALL
    .iter()
    .all(|&row| skips.contains(&Family::OptionalMap(row)))
  {
    ("optional(map)", "optional(map)")
  } else if OptionalSetRow::ALL
    .iter()
    .all(|&row| skips.contains(&Family::OptionalSet(row)))
  {
    ("optional(set)", "optional(set)")
  } else if [
    Family::OptionalRef,
    Family::OptionalRefMut,
    Family::MaybeSet,
    Family::MaybeWith,
  ]
  .iter()
  .all(|family| skips.contains(family))
  {
    ("optional", "optional")
  } else {
    match first {
      Family::OptionalRef
      | Family::OptionalRefMut
      | Family::OptionalTake
      | Family::OptionalReplace => ("optional", "optional"),
      Family::SeqTake | Family::SeqReplace => ("seq", "seq"),
      Family::MapTake | Family::MapReplace => ("map", "map"),
      Family::SetTake | Family::SetReplace => ("set", "set"),
      _ => (first.word(), first.word()),
    }
  };
  Some((EntrySite::new("skip", 0).with_option(opt), word))
}

/// Whether `field` carries the shape word `word`.
fn field_has_shape(field: &FieldModel, word: ShapeWord) -> bool {
  match word {
    ShapeWord::Optional => matches!(field.shape(), FieldShape::Optional(_)),
    ShapeWord::Seq => matches!(field.shape(), FieldShape::Seq(_)),
    ShapeWord::Map => matches!(field.shape(), FieldShape::Map(_)),
    ShapeWord::Set => matches!(field.shape(), FieldShape::Set(_)),
    ShapeWord::OptionalSeq => field.optional_collection() == Some(OptionalCollection::Seq),
    ShapeWord::OptionalMap => field.optional_collection() == Some(OptionalCollection::Map),
    ShapeWord::OptionalSet => field.optional_collection() == Some(OptionalCollection::Set),
  }
}

/// The shape-scoped `take` skip family for a field's shape, if any.
fn shape_take_skip(shape: &FieldShape) -> Option<Family> {
  match shape {
    FieldShape::Optional(_) => Some(Family::OptionalTake),
    FieldShape::Seq(_) => Some(Family::SeqTake),
    FieldShape::Map(_) => Some(Family::MapTake),
    FieldShape::Set(_) => Some(Family::SetTake),
    FieldShape::Plain => None,
  }
}

/// The shape-scoped `replace` skip family for a field's shape, if any.
fn shape_replace_skip(shape: &FieldShape) -> Option<Family> {
  match shape {
    FieldShape::Optional(_) => Some(Family::OptionalReplace),
    FieldShape::Seq(_) => Some(Family::SeqReplace),
    FieldShape::Map(_) => Some(Family::MapReplace),
    FieldShape::Set(_) => Some(Family::SetReplace),
    FieldShape::Plain => None,
  }
}

/// The singular of a field's table, `item = …`, if the field has a table and the table one.
fn table_singular(shape: &FieldShape) -> Option<&Ident> {
  match shape {
    FieldShape::Seq(shape) => shape.singular(),
    FieldShape::Map(shape) => shape.singular(),
    FieldShape::Set(shape) => shape.singular(),
    FieldShape::Plain | FieldShape::Optional(_) => None,
  }
}

/// The `name` or the `rename` of an entry whose method has a name of its own.
fn name_or_rename(common: &super::CommonOptions) -> Option<&'static str> {
  if common.name().is_some() {
    Some("name")
  } else if common.rename().is_some() {
    Some("rename")
  } else {
    None
  }
}

fn specs<S>(merged: Vec<Merged<S>>) -> Vec<S> {
  merged.into_iter().map(|merged| merged.spec).collect()
}

fn field_site(index: usize, field: &FieldModel) -> Site {
  let name = match field.ident() {
    FieldIdent::Named(name) => Some(name.clone()),
    FieldIdent::Index(_) => None,
  };
  Site::field(index, name)
}

fn variant_site(index: usize, variant: &VariantModel) -> Site {
  Site::variant(index, variant.ident().clone())
}

/// The refusal of `rule` at `entry` of `site`.
fn refuse(site: &Site, entry: EntrySite, rule: Rule) -> ModelError {
  ModelError::new(site.clone().with_entry(entry), rule)
}

/// The refusal of `rule` at `site`, at the entry if one is known.
fn refuse_entry(site: &Site, entry: Option<EntrySite>, rule: Rule) -> ModelError {
  match entry {
    Some(entry) => refuse(site, entry, rule),
    None => ModelError::new(site.clone(), rule),
  }
}

/// The refusal of `rule` at `option` of the entry, if one is known, or at `site`.
fn refuse_at(
  site: &Site,
  entry: Option<EntrySite>,
  option: &'static str,
  rule: Rule,
) -> ModelError {
  refuse_entry(site, entry.map(|entry| entry.with_option(option)), rule)
}
