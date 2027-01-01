//! `Default`: a field's own default value, the function and constant generated from it, and the
//! type's `impl Default`.

use proc_macro2::{Ident, TokenStream};
use syn::{Expr, ExprPath, WherePredicate};

use super::CommonOptions;

/// A field's `default`: its default value, and the function and constant generated from it.
///
/// When either is generated, `new` and `Default` call it, so the value has one source, which
/// a generated attribute can name too. [`StructModel::default_sources_for`](crate::StructModel::default_sources_for)
/// names them through an explicit host, while [`StructModel::default_sources`](crate::StructModel::default_sources)
/// uses `Self`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDefault {
  source: DefaultSource,
  func: Option<DefaultFnSpec>,
  constant: Option<DefaultConstSpec>,
}

impl FieldDefault {
  /// Creates the default given by `source`, with no function and no constant.
  pub const fn new(source: DefaultSource) -> Self {
    Self {
      source,
      func: None,
      constant: None,
    }
  }

  accessors! {
    ref source: DefaultSource, "where the default value comes from" =>
      source_mut, set_source, with_source;

    /// `default(…, fn)`: `fn default_<field>() -> T`, private by default.
    option func: DefaultFnSpec, "the default function generated for the field" =>
      func_mut, set_func, with_func,
      maybe_set_func, maybe_with_func, clear_func, without_func, take_func;

    /// `default(…, const)`: `const DEFAULT_<FIELD>: T`, with the type's visibility by default.
    option constant: DefaultConstSpec, "the default constant generated for the field" =>
      constant_mut, set_constant, with_constant,
      maybe_set_constant, maybe_with_constant, clear_constant, without_constant, take_constant;
  }
}

/// Where a field's default value comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DefaultSource {
  /// `default`: `Default::default()`.
  Default,
  /// `default = "path"` or `default(value = "path")`: calls `path()`.
  Path(ExprPath),
  /// `default = expr` or `default(value = expr)`: the expression.
  Value(Expr),
}

/// `default(…, fn(name = …, vis = …, const, doc = …))`: the generated default function.
///
/// `name` names it, in place of `default_<field>`; `const` makes it a `const fn`; `rename` is
/// refused, since there is one function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefaultFnSpec {
  common: CommonOptions,
}

/// `default(…, const(name = …, vis = …, doc = …))`: the generated default constant.
///
/// `name` names it, in place of `DEFAULT_<FIELD>`; `rename`, `const` and `bound` are refused,
/// since there is one constant, it is a constant, and an associated constant takes no `where`
/// clause.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefaultConstSpec {
  common: CommonOptions,
}

macro_rules! default_spec {
  ($name:ident) => {
    impl $name {
      /// Creates the default spec, with every option left to its default.
      pub const fn new() -> Self {
        Self {
          common: CommonOptions::new(),
        }
      }

      accessors! {
        ref common: CommonOptions, "the options of the generated item" =>
          common_mut, set_common, with_common;
      }
    }

    impl Default for $name {
      fn default() -> Self {
        Self::new()
      }
    }
  };
}

default_spec!(DefaultFnSpec);
default_spec!(DefaultConstSpec);

/// The type's `impl Default`, independent of its constructors.
///
/// A field whose `cfg` gates a bound of the impl, its type's `Default` or the bound of its own
/// default, adds a case to the impl's where-clause. Past four distinct such `cfg`s the cases are
/// chosen by a chain of macro calls, one level each, so a model with about 120 of them reaches
/// rustc's default macro recursion limit of 128; such a crate raises `#![recursion_limit]`. A
/// constructor chooses its gated bounds the same way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefaultModel {
  mode: DefaultMode,
  bounds: Vec<WherePredicate>,
}

impl DefaultModel {
  /// Creates the `impl Default` that chooses its body by itself.
  pub const fn new() -> Self {
    Self {
      mode: DefaultMode::Auto,
      bounds: Vec::new(),
    }
  }

  accessors! {
    ref mode: DefaultMode, "how `default()` builds the value" => mode_mut, set_mode, with_mode;

    /// `default(bound = …)`: they join the impl's where-clause, after the clauses on the field
    /// types that are initialised by `Default::default()` and mention a parameter of the item, a
    /// lifetime included.
    list bounds: WherePredicate, "the extra where-predicates of the impl" =>
      bounds_mut, set_bounds, with_bounds,
      push_bound, with_bound, bounds_extend, insert_bound, remove_bound, pop_bound,
      bounds_retain, bounds_truncate, take_bounds;
  }
}

impl Default for DefaultModel {
  fn default() -> Self {
    Self::new()
  }
}

/// How `default()` builds the value.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DefaultMode {
  /// `default`: `Self::new()` whenever an active constructor `new` takes no parameter, whatever
  /// its initialisers give; such a `new` must be infallible and have no `target_feature`. In a
  /// configuration with no such constructor, every active field needs a declared default.
  Auto,
  /// `default(new = n)`: `Self::n()`. `n` must take no parameters, must not be fallible, and must
  /// have no `target_feature`.
  Delegate(Ident),
  /// `default(fields)`: field by field, each from its `default` or `Default::default()`.
  Fields,
}

/// The generated function and constant for a field's default, each as a path. The host is `Self`
/// when obtained from [`StructModel::default_sources`](crate::StructModel::default_sources), or
/// the supplied path when obtained from [`StructModel::default_sources_for`](crate::StructModel::default_sources_for).
/// A generator can use an explicit host for `#[serde(default = "…")]`: serde's visitor has a
/// different `Self`. A path through `Self` can be used for clap's `default_value_t`.
#[derive(Clone, Debug)]
pub struct DefaultSources {
  function: Option<TokenStream>,
  constant: Option<TokenStream>,
}

impl DefaultSources {
  pub(crate) const fn new(function: Option<TokenStream>, constant: Option<TokenStream>) -> Self {
    Self { function, constant }
  }

  /// The path of the generated default function, if there is one.
  pub const fn function(&self) -> Option<&TokenStream> {
    self.function.as_ref()
  }

  /// The path of the generated default constant, if there is one.
  pub const fn constant(&self) -> Option<&TokenStream> {
    self.constant.as_ref()
  }
}
