//! Constructors: the ones a type declares, and how each field takes part in them.

use proc_macro2::Ident;
use syn::{Expr, ExprPath, Type};

use super::{CommonOptions, Conversion};

/// A constructor the type declares: `new(...)`, `try_new(...)` or a named one.
///
/// Its parameters are the fields that have no initialiser for it, in declaration order, then its
/// extra arguments. The common options give it `const`, `vis`, `attrs`, `bound` and `doc`; its
/// name is its own, so `name` and `rename` are refused there.
///
/// A field's parameter is named after the field, as written, a raw name included, or after its
/// `rename`: `pub const fn new(name: Name, retries: u32) -> Self`. Rust reads a parameter named like a constant or a unit struct in scope
/// as that item's pattern, so a field `retries` beside `const retries: u32 = 3;` in the same module
/// does not compile (E0005; E0308 for a unit struct). A parameter also hides a function or a
/// constant of its name from the types of the parameters after it: with a field `width` and a
/// field `payload: [u8; width()]`, `width()` in the signature names the parameter (E0435). In
/// either case give the field a `rename`, or initialise it from an extra argument instead:
/// `args(n: u32)` on the constructor and `init(value = n)` on the field. A type or const parameter
/// of the item named like a constructor parameter is refused, as [`Rule::ParamNamedLikeGeneric`].
///
/// A constructor's conversion and initializer expressions use its `track_caller` and lint
/// attributes. Inputs with anonymous types inside paths and inputs containing type macros stay in
/// the constructor's context. Independent default expressions keep their own return scope. A
/// constructor's `expect` covers its own body, and helpers get `allow` for the same lints, since a
/// helper need not trip the lint the constructor expects.
///
/// A fallible constructor's error type may elide a lifetime, `error = &str`, which Rust fills from
/// the constructor's parameters. A lifetime hidden in a path, `ParseError` for `ParseError<'a>`,
/// is spelled `ParseError<'_>` there. The hidden helpers that run the conversions spell the
/// lifetime the constructor resolves, and can only find one the tokens show. Where no parameter
/// gives the lifetime, the constructor's own signature is invalid, and a helper repeats its
/// E0106.
///
/// [`Rule::ParamNamedLikeGeneric`]: crate::Rule::ParamNamedLikeGeneric
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtorModel {
  name: Ident,
  common: CommonOptions,
  error: Option<Type>,
  args: Vec<CtorArg>,
}

impl CtorModel {
  /// Creates the infallible constructor `name`, with no extra argument.
  pub const fn new(name: Ident) -> Self {
    Self {
      name,
      common: CommonOptions::new(),
      error: None,
      args: Vec::new(),
    }
  }

  /// Returns whether the constructor is fallible: it has an error type.
  pub const fn is_fallible(&self) -> bool {
    self.error.is_some()
  }

  accessors! {
    /// `new` and `try_new` without `name = …`.
    ref name: Ident, "the constructor's name" => name_mut, set_name, with_name;

    ref common: CommonOptions, "the constructor's common options" =>
      common_mut, set_common, with_common;

    /// `try_new(error = E)`: the constructor returns `Result<Self, E>`, and each fallible field
    /// conversion's error converts into `E` through `From`.
    option error: Type, "the constructor's error type" =>
      error_mut, set_error, with_error,
      maybe_set_error, maybe_with_error, clear_error, without_error, take_error;

    /// `args(p: T, …)`: parameters that are not fields. They come after the field parameters,
    /// and the field initialisers may use them.
    list args: CtorArg, "the constructor's extra arguments" =>
      args_mut, set_args, with_args,
      push_arg, with_arg, args_extend, insert_arg, remove_arg, pop_arg,
      args_retain, args_truncate, take_args;
  }
}

/// An extra argument of a constructor: `p: T` in `args(p: T)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtorArg {
  name: Ident,
  ty: Type,
}

impl CtorArg {
  /// Creates the argument `name: ty`.
  pub const fn new(name: Ident, ty: Type) -> Self {
    Self { name, ty }
  }

  accessors! {
    ref name: Ident, "the argument's name" => name_mut, set_name, with_name;
    ref ty: Type, "the argument's type" => ty_mut, set_ty, with_ty;
  }
}

/// How a field takes part in one constructor, or in every constructor: a field's `new(...)`.
///
/// A field is a parameter of a constructor unless it has an initialiser for it, through `init`
/// or through its `default`. An entry for one constructor replaces the entry for every
/// constructor as a whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtorRole {
  ctor: Option<Ident>,
  arg: bool,
  init: Option<Init>,
  conversion: Conversion,
}

impl CtorRole {
  /// Creates the entry for every constructor that sets nothing.
  pub const fn new() -> Self {
    Self {
      ctor: None,
      arg: false,
      init: None,
      conversion: Conversion::None,
    }
  }

  accessors! {
    /// `ctor = n`: the entry applies to that constructor only. Without it, it applies to every
    /// constructor that has no entry of its own.
    option ctor: Ident, "the constructor the entry applies to" =>
      ctor_mut, set_ctor, with_ctor,
      maybe_set_ctor, maybe_with_ctor, clear_ctor, without_ctor, take_ctor;

    /// `arg`: the field is a parameter even though it has a default.
    copy arg: bool, "whether the field is always a parameter" => arg_mut, set_arg, with_arg;

    /// `init = "path"`, `init = expr`, or `init(value = …)`: the field is initialised so, and is
    /// no parameter.
    option init: Init, "the field's initialiser" =>
      init_mut, set_init, with_init,
      maybe_set_init, maybe_with_init, clear_init, without_init, take_init;

    /// `into`, or `type = A` with `fn = f` and `try`; `try_into` is refused here. A fallible
    /// conversion is allowed only in a fallible constructor, and uses its error.
    ref conversion: Conversion, "how the parameter becomes the field's value" =>
      conversion_mut, set_conversion, with_conversion;
  }
}

impl Default for CtorRole {
  fn default() -> Self {
    Self::new()
  }
}

/// A field's initialiser in a constructor.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Init {
  /// `init = "path"` or `init(value = "path")`: calls `path()`.
  Path(ExprPath),
  /// `init = expr` or `init(value = expr)`: the expression, which may use the constructor's extra
  /// arguments.
  Value(Expr),
}
