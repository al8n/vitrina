//! The options that every generated method takes.

use proc_macro2::Ident;
use syn::{Attribute, Visibility, WherePredicate};

/// The options common to every generated method: `name`, `rename`, `const`, `vis`, `attrs`,
/// `bound` and `doc`. Every spec holds one.
///
/// Under inheritance a field's entry merges into the type-level entry of its family option by
/// option: the flag inherits while it is `None`, `vis` replaces the inherited one, and `attrs` and
/// `bound` are appended to the inherited ones. `name`, `rename` and `doc` belong to one field or
/// variant, and are refused at type level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommonOptions {
  name: Option<Ident>,
  rename: Option<Ident>,
  constness: Option<bool>,
  vis: Option<Visibility>,
  attrs: Vec<Attribute>,
  bounds: Vec<WherePredicate>,
  doc: Option<String>,
}

impl CommonOptions {
  /// Creates the options of an entry that sets none.
  pub const fn new() -> Self {
    Self {
      name: None,
      rename: None,
      constness: None,
      vis: None,
      attrs: Vec::new(),
      bounds: Vec::new(),
      doc: None,
    }
  }

  /// Returns whether the entry sets no option: every option is unset and every list is empty.
  pub fn is_empty(&self) -> bool {
    self == &Self::new()
  }

  accessors! {
    /// With a name, the entry adds an extra method of its family, named so; without one, it
    /// configures the family's default method. An extra method inherits only the visibility of
    /// the family's type-level entry.
    option name: Ident, "the name of the extra method this entry adds" =>
      name_mut, set_name, with_name,
      maybe_set_name, maybe_with_name, clear_name, without_name, take_name;

    /// It replaces the name of the family's default method, as `rename = …` does.
    option rename: Ident, "the new name of the default method" =>
      rename_mut, set_rename, with_rename,
      maybe_set_rename, maybe_with_rename, clear_rename, without_rename, take_rename;

    /// `Some(true)` makes the method a `const fn`, `Some(false)` switches an inherited `const`
    /// off, and `None` inherits.
    option_copy constness: bool, "whether the method is a `const fn`" =>
      constness_mut, set_constness, with_constness,
      maybe_set_constness, maybe_with_constness, clear_constness, without_constness,
      take_constness;

    /// `None` inherits, and in the end gives the item's own visibility.
    option vis: Visibility, "the visibility of the method" =>
      vis_mut, set_vis, with_vis,
      maybe_set_vis, maybe_with_vis, clear_vis, without_vis, take_vis;

    /// They are copied onto the method, after the inherited ones, as `attrs(inline)` does.
    list attrs: Attribute, "the attributes of the method" =>
      attrs_mut, set_attrs, with_attrs,
      push_attr, with_attr, attrs_extend, insert_attr, remove_attr, pop_attr,
      attrs_retain, attrs_truncate, take_attrs;

    /// They join the method's where-clause, after the inherited ones, as `bound = …` does.
    list bounds: WherePredicate, "the extra where-predicates of the method" =>
      bounds_mut, set_bounds, with_bounds,
      push_bound, with_bound, bounds_extend, insert_bound, remove_bound, pop_bound,
      bounds_retain, bounds_truncate, take_bounds;

    /// It is the method's documentation, as `doc = "…"` gives it.
    option_str doc, "the documentation of the method" =>
      doc_mut, set_doc, with_doc,
      maybe_set_doc, maybe_with_doc, clear_doc, without_doc, take_doc;
  }

  /// Merges the options of the family's type-level entry under these: a flag or a single value
  /// that is unset here is inherited, and the inherited lists go first.
  pub(crate) fn inherit(&mut self, type_level: &Self) {
    if self.constness.is_none() {
      self.constness = type_level.constness;
    }
    if self.vis.is_none() {
      self.vis.clone_from(&type_level.vis);
    }
    prepend(&mut self.attrs, &type_level.attrs);
    prepend(&mut self.bounds, &type_level.bounds);
  }

  /// Folds a later unnamed entry of the same family into `self` (F12 rule 6): list options
  /// (`attrs`, `bounds`) append in declaration order; setting any single-value option twice
  /// returns that option's name.
  pub(crate) fn merge_unnamed(&mut self, later: &Self) -> Result<(), &'static str> {
    if later.rename.is_some() {
      if self.rename.is_some() {
        return Err("rename");
      }
      self.rename.clone_from(&later.rename);
    }
    if later.constness.is_some() {
      if self.constness.is_some() {
        return Err("const");
      }
      self.constness = later.constness;
    }
    if later.vis.is_some() {
      if self.vis.is_some() {
        return Err("vis");
      }
      self.vis.clone_from(&later.vis);
    }
    if later.doc.is_some() {
      if self.doc.is_some() {
        return Err("doc");
      }
      self.doc.clone_from(&later.doc);
    }
    self.attrs.extend(later.attrs.iter().cloned());
    self.bounds.extend(later.bounds.iter().cloned());
    Ok(())
  }

  /// Gives an extra method the visibility of the family's type-level entry, if it has none: the
  /// one option an extra method inherits.
  pub(crate) fn inherit_vis(&mut self, type_level: &Self) {
    if self.vis.is_none() {
      self.vis.clone_from(&type_level.vis);
    }
  }

  /// Returns the first option set here that is refused at type level.
  pub(crate) fn type_level_refusal(&self) -> Option<&'static str> {
    if self.name.is_some() {
      Some("name")
    } else if self.rename.is_some() {
      Some("rename")
    } else if self.doc.is_some() {
      Some("doc")
    } else {
      None
    }
  }

  /// Returns the first option set here, for an entry that takes none at type level.
  pub(crate) fn first_set(&self) -> Option<&'static str> {
    if self.name.is_some() {
      Some("name")
    } else if self.rename.is_some() {
      Some("rename")
    } else if self.constness.is_some() {
      Some("const")
    } else if self.vis.is_some() {
      Some("vis")
    } else if !self.attrs.is_empty() {
      Some("attrs")
    } else if !self.bounds.is_empty() {
      Some("bound")
    } else if self.doc.is_some() {
      Some("doc")
    } else {
      None
    }
  }
}

impl Default for CommonOptions {
  fn default() -> Self {
    Self::new()
  }
}

/// Puts `inherited` before the items of `list`.
fn prepend<T: Clone>(list: &mut Vec<T>, inherited: &[T]) {
  if !inherited.is_empty() {
    list.splice(0..0, inherited.iter().cloned());
  }
}
