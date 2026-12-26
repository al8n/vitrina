//! One spec type per method family of a field, and what the specs of the view roles and of the
//! setters carry: the view and the conversion.

use syn::{ExprPath, Type};

use super::{CommonOptions, Family};

/// How a view role reads the field: `by = …`, or a pinned type and function.
///
/// The four roles take it alike: `get` (`x()`), `mut` (`x_mut()`), `ref` (`x_ref()`) and
/// `ref_mut` (`x_ref_mut()`). An entry that sets it replaces the inherited one as a whole.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ViewSpec {
  /// Through the view traits, `by = view`: `View<'_, T>` from `Viewable` for `x()`, and the
  /// matching role of `ViewableMut` for the others; under `const`, through `ConstViewable`'s
  /// viewer. A field whose type is a type parameter of the item has no const form.
  Trait,
  /// Through the view traits, with this return type stated in the signature: `type = R` without
  /// `fn`. The compiler checks that the trait's type is `R`.
  TraitAs(Type),
  /// `by = ref`: `&T` for a read role and `&mut T` for a write role, bypassing the traits.
  ByRef,
  /// `by = copy`: `T` by copy for a read role and `&mut T` for a write role. The compiler checks
  /// that `T` is `Copy`.
  ByCopy,
  /// `by = as_ref`: `Option<&T>` for a read role and `Option<&mut T>` for a write role, through
  /// `Option::as_ref` and `Option::as_mut`, for an `Option` field.
  AsRef,
  /// A pinned type and function: `type = R, fn = f`.
  Pinned(PinnedView),
}

/// A pinned view: the method returns `ty`, and its body calls `func`.
///
/// `func` takes the storage, `&F` for a read role and `&mut F` for a write role. Marked as
/// reading inside the `Option`, it takes the inner value instead, and the emitter writes the
/// `match` (`Option::as_deref` is not `const`); the mark needs the `option` word on the field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinnedView {
  ty: Type,
  func: ExprPath,
  inside_option: bool,
}

impl PinnedView {
  /// Creates the pin of `func`, returning `ty`, applied to the storage.
  pub const fn new(ty: Type, func: ExprPath) -> Self {
    Self {
      ty,
      func,
      inside_option: false,
    }
  }

  accessors! {
    /// With `inside_option`, the type is the type of the view of the inner value, wrapped in
    /// `Option` by the emitter.
    ref ty: Type, "the type the view returns" => ty_mut, set_ty, with_ty;

    /// A path such as `String::as_str`, `<[u8]>::len` or `<T as Trait>::f`.
    ref func: ExprPath, "the function that takes the field and returns the view" =>
      func_mut, set_func, with_func;

    /// The function then takes the value inside the `Option`, and the view of `None` is
    /// `None`.
    copy inside_option: bool, "whether the function views the value inside the `Option`" =>
      inside_option_mut, set_inside_option, with_inside_option;
  }
}

/// How `set` and `with` turn their parameter into the value they store.
///
/// Under the `option` word every conversion produces the inner value, and the emitter wraps it
/// in `Some`; the wrapping is a flag of the spec, beside the conversion. An entry that sets the
/// conversion replaces the inherited one as a whole.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Conversion {
  /// The parameter is the value itself.
  None,
  /// `into`: the parameter is `impl Into<T>`. Never `const`.
  Into,
  /// `try_into`: the parameter is a named type parameter `__VitrinaV: TryInto<T>`. Never `const`.
  TryInto(Box<TryIntoConversion>),
  /// `fn = f`, with `type = A` and `try`: the parameter is converted by a function.
  Fn(Box<FnConversion>),
}

impl From<TryIntoConversion> for Conversion {
  fn from(conversion: TryIntoConversion) -> Self {
    Self::TryInto(Box::new(conversion))
  }
}

impl From<FnConversion> for Conversion {
  fn from(conversion: FnConversion) -> Self {
    Self::Fn(Box::new(conversion))
  }
}

impl Conversion {
  /// Returns whether the conversion is a trait call, which a `const fn` cannot make.
  pub(crate) fn is_trait_call(&self) -> bool {
    matches!(self, Self::Into | Self::TryInto(_))
  }
}

/// `try_into`: the parameter is `__VitrinaV: TryInto<T>`.
///
/// Without an error type the method returns `<__VitrinaV as TryInto<T>>::Error`; with `error = E`
/// it returns `E`, under the clause `E: From<<__VitrinaV as TryInto<T>>::Error>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TryIntoConversion {
  error: Option<Type>,
}

impl TryIntoConversion {
  /// Creates the conversion that returns the trait's own error.
  pub const fn new() -> Self {
    Self { error: None }
  }

  accessors! {
    /// `error = E`. Refused at type level.
    option error: Type, "the error type the method returns" =>
      error_mut, set_error, with_error,
      maybe_set_error, maybe_with_error, clear_error, without_error, take_error;
  }
}

impl Default for TryIntoConversion {
  fn default() -> Self {
    Self::new()
  }
}

/// `fn = f`: the parameter is converted by a function.
///
/// On `set` and `with`, `try` needs `error = E`. In a constructor entry `try` stays bare, and the
/// constructor's error applies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FnConversion {
  ty: Option<Type>,
  func: ExprPath,
  fallible: bool,
  error: Option<Type>,
}

impl FnConversion {
  /// Creates the conversion by `func`, whose parameter is the field's type.
  pub const fn new(func: ExprPath) -> Self {
    Self {
      ty: None,
      func,
      fallible: false,
      error: None,
    }
  }

  accessors! {
    /// `type = A`. Without it the parameter is the field's type, or under the `option` word the
    /// inner type.
    option ty: Type, "the type of the parameter" =>
      ty_mut, set_ty, with_ty,
      maybe_set_ty, maybe_with_ty, clear_ty, without_ty, take_ty;

    /// It takes the parameter and returns the value to store, or with `try` a `Result` of it.
    ref func: ExprPath, "the conversion function" => func_mut, set_func, with_func;

    /// `try`: the function returns a `Result`, and so does the method.
    copy fallible: bool, "whether the function can fail" =>
      fallible_mut, set_fallible, with_fallible;

    /// `error = E`: the error type that `set` and `with` return, into which the function's error
    /// converts through `From`.
    option error: Type, "the error type the method returns" =>
      error_mut, set_error, with_error,
      maybe_set_error, maybe_with_error, clear_error, without_error, take_error;
  }
}

/// A spec of one method family, so that merging is written once.
pub(crate) trait FamilySpec: Clone {
  /// The family's word, as error sites name it.
  const WORD: &'static str;

  /// Creates an entry that sets no option.
  fn fresh() -> Self;

  /// Returns the common options.
  fn spec_common(&self) -> &CommonOptions;

  /// Returns the common options, mutably.
  fn spec_common_mut(&mut self) -> &mut CommonOptions;

  /// Fills the family's own options that this entry leaves unset from `type_level`.
  fn inherit_family(&mut self, type_level: &Self) {
    let _ = type_level;
  }

  /// Folds a later unnamed entry's family-specific options into `self`, returning
  /// the name of the first single-value option set in both entries.
  fn merge_unnamed_family(&mut self, later: &Self) -> Result<(), &'static str> {
    let _ = later;
    Ok(())
  }

  /// Returns the first of the family's own options set here that is refused at type level.
  fn family_type_level_refusal(&self) -> Option<&'static str> {
    None
  }
}

/// A spec of a view role, whose view the checks read.
pub(crate) trait ViewRole: FamilySpec {
  /// Returns how the role reads the field, if the entry says.
  fn role_view(&self) -> Option<&ViewSpec>;
}

// A family whose entries take the common options only.
macro_rules! common_spec {
  ($(#[$doc:meta])* $name:ident, $word:expr) => {
    $(#[$doc])*
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct $name {
      common: CommonOptions,
    }

    impl $name {
      /// Creates an entry that sets no option.
      pub const fn new() -> Self {
        Self {
          common: CommonOptions::new(),
        }
      }

      accessors! {
        ref common: CommonOptions, "the options common to every method" =>
          common_mut, set_common, with_common;
      }
    }

    impl Default for $name {
      fn default() -> Self {
        Self::new()
      }
    }

    impl FamilySpec for $name {
      const WORD: &'static str = $word;

      fn fresh() -> Self {
        Self::new()
      }

      fn spec_common(&self) -> &CommonOptions {
        &self.common
      }

      fn spec_common_mut(&mut self) -> &mut CommonOptions {
        &mut self.common
      }
    }
  };
}

// A view role: the common options and the view.
macro_rules! role_spec {
  ($(#[$doc:meta])* $name:ident, $word:expr) => {
    $(#[$doc])*
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct $name {
      common: CommonOptions,
      view: Option<ViewSpec>,
    }

    impl $name {
      /// Creates an entry that sets no option.
      pub const fn new() -> Self {
        Self {
          common: CommonOptions::new(),
          view: None,
        }
      }

      accessors! {
        ref common: CommonOptions, "the options common to every method" =>
          common_mut, set_common, with_common;

        /// `None` inherits, and in the end reads through the view traits.
        option view: ViewSpec, "how the method reads the field" =>
          view_mut, set_view, with_view,
          maybe_set_view, maybe_with_view, clear_view, without_view, take_view;
      }
    }

    impl Default for $name {
      fn default() -> Self {
        Self::new()
      }
    }

    impl FamilySpec for $name {
      const WORD: &'static str = $word;

      fn fresh() -> Self {
        Self::new()
      }

      fn spec_common(&self) -> &CommonOptions {
        &self.common
      }

      fn spec_common_mut(&mut self) -> &mut CommonOptions {
        &mut self.common
      }

      fn inherit_family(&mut self, type_level: &Self) {
        if self.view.is_none() {
          self.view.clone_from(&type_level.view);
        }
      }

      fn merge_unnamed_family(&mut self, later: &Self) -> Result<(), &'static str> {
        if later.view.is_some() {
          if self.view.is_some() {
            return Err(match later.view {
              Some(ViewSpec::TraitAs(_) | ViewSpec::Pinned(_)) => "type",
              _ => "by",
            });
          }
          self.view.clone_from(&later.view);
        }
        Ok(())
      }

      fn family_type_level_refusal(&self) -> Option<&'static str> {
        match self.view {
          Some(ViewSpec::TraitAs(_) | ViewSpec::Pinned(_)) => Some("type"),
          _ => None,
        }
      }
    }

    impl ViewRole for $name {
      fn role_view(&self) -> Option<&ViewSpec> {
        self.view.as_ref()
      }
    }
  };
}

role_spec! {
  /// An entry of `get`: the view getter, `fn x(&self)`.
  GetterSpec, Family::Get.word()
}

role_spec! {
  /// An entry of `mut`: the mutable view, `fn x_mut(&mut self)`.
  MutSpec, Family::Mut.word()
}

role_spec! {
  /// An entry of `ref`: the storage, read, `fn x_ref(&self)`.
  ///
  /// Under the `option` word it is on, and is `Option<&Inner<F>>` through `Option::as_ref`,
  /// `const` for every inner type.
  RefSpec, Family::Ref.word()
}

role_spec! {
  /// An entry of `ref_mut`: the storage, written, `fn x_ref_mut(&mut self)`.
  ///
  /// Under the `option` word it is on, and is `Option<&mut Inner<F>>` through `Option::as_mut`,
  /// `const` for every inner type.
  RefMutSpec, Family::RefMut.word()
}

common_spec! {
  /// An entry of `into`: the field by value, `fn into_x(self)`.
  IntoSpec, Family::Into.word()
}

/// An entry of `set`: `fn set_x(&mut self, v) -> &mut Self`.
///
/// With a fallible conversion it returns `Result<&mut Self, E>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetterSpec {
  common: CommonOptions,
  conversion: Option<Conversion>,
  wrap_some: Option<bool>,
}

impl SetterSpec {
  /// Creates an entry that sets no option.
  pub const fn new() -> Self {
    Self {
      common: CommonOptions::new(),
      conversion: None,
      wrap_some: None,
    }
  }

  accessors! {
    ref common: CommonOptions, "the options common to every method" =>
      common_mut, set_common, with_common;

    /// `None` inherits, and in the end stores the parameter as it is.
    option conversion: Conversion, "how the parameter becomes the stored value" =>
      conversion_mut, set_conversion, with_conversion,
      maybe_set_conversion, maybe_with_conversion, clear_conversion, without_conversion,
      take_conversion;

    /// `None` follows the field's shape: the value is wrapped under the `option` word and not
    /// otherwise. Wrapping needs the word.
    option_copy wrap_some: bool, "whether the converted value is wrapped in `Some`" =>
      wrap_some_mut, set_wrap_some, with_wrap_some,
      maybe_set_wrap_some, maybe_with_wrap_some, clear_wrap_some, without_wrap_some,
      take_wrap_some;
  }
}

impl Default for SetterSpec {
  fn default() -> Self {
    Self::new()
  }
}

impl FamilySpec for SetterSpec {
  const WORD: &'static str = Family::Set.word();

  fn fresh() -> Self {
    Self::new()
  }

  fn spec_common(&self) -> &CommonOptions {
    &self.common
  }

  fn spec_common_mut(&mut self) -> &mut CommonOptions {
    &mut self.common
  }

  fn inherit_family(&mut self, type_level: &Self) {
    if self.conversion.is_none() {
      self.conversion.clone_from(&type_level.conversion);
    }
    if self.wrap_some.is_none() {
      self.wrap_some = type_level.wrap_some;
    }
  }

  fn merge_unnamed_family(&mut self, later: &Self) -> Result<(), &'static str> {
    merge_setter_unnamed(
      &mut self.conversion,
      &mut self.wrap_some,
      later.conversion.as_ref(),
      later.wrap_some,
    )
  }

  fn family_type_level_refusal(&self) -> Option<&'static str> {
    conversion_type_level_refusal(self.conversion.as_ref())
  }
}

/// An entry of `with`: the builder, `fn with_x(self, v) -> Self`, always `#[must_use]`.
///
/// With a fallible conversion it returns `Result<Self, E>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WithSpec {
  common: CommonOptions,
  conversion: Option<Conversion>,
  wrap_some: Option<bool>,
}

impl WithSpec {
  /// Creates an entry that sets no option.
  pub const fn new() -> Self {
    Self {
      common: CommonOptions::new(),
      conversion: None,
      wrap_some: None,
    }
  }

  accessors! {
    ref common: CommonOptions, "the options common to every method" =>
      common_mut, set_common, with_common;

    /// `None` inherits, and in the end stores the parameter as it is.
    option conversion: Conversion, "how the parameter becomes the stored value" =>
      conversion_mut, set_conversion, with_conversion,
      maybe_set_conversion, maybe_with_conversion, clear_conversion, without_conversion,
      take_conversion;

    /// `None` follows the field's shape: the value is wrapped under the `option` word and not
    /// otherwise. Wrapping needs the word.
    option_copy wrap_some: bool, "whether the converted value is wrapped in `Some`" =>
      wrap_some_mut, set_wrap_some, with_wrap_some,
      maybe_set_wrap_some, maybe_with_wrap_some, clear_wrap_some, without_wrap_some,
      take_wrap_some;
  }
}

impl Default for WithSpec {
  fn default() -> Self {
    Self::new()
  }
}

impl FamilySpec for WithSpec {
  const WORD: &'static str = Family::With.word();

  fn fresh() -> Self {
    Self::new()
  }

  fn spec_common(&self) -> &CommonOptions {
    &self.common
  }

  fn spec_common_mut(&mut self) -> &mut CommonOptions {
    &mut self.common
  }

  fn inherit_family(&mut self, type_level: &Self) {
    if self.conversion.is_none() {
      self.conversion.clone_from(&type_level.conversion);
    }
    if self.wrap_some.is_none() {
      self.wrap_some = type_level.wrap_some;
    }
  }

  fn merge_unnamed_family(&mut self, later: &Self) -> Result<(), &'static str> {
    merge_setter_unnamed(
      &mut self.conversion,
      &mut self.wrap_some,
      later.conversion.as_ref(),
      later.wrap_some,
    )
  }

  fn family_type_level_refusal(&self) -> Option<&'static str> {
    conversion_type_level_refusal(self.conversion.as_ref())
  }
}

/// The option of a conversion that is refused at type level: `fn` (with `type` and `try`), and
/// `error`.
fn conversion_type_level_refusal(conversion: Option<&Conversion>) -> Option<&'static str> {
  match conversion {
    Some(Conversion::Fn(_)) => Some("fn"),
    Some(Conversion::TryInto(conversion)) if conversion.error.is_some() => Some("error"),
    _ => None,
  }
}

/// Folds the family-specific options of a later unnamed `set` or `with` entry into an earlier one.
fn merge_setter_unnamed(
  conversion: &mut Option<Conversion>,
  wrap_some: &mut Option<bool>,
  later_conversion: Option<&Conversion>,
  later_wrap_some: Option<bool>,
) -> Result<(), &'static str> {
  if let Some(later) = later_conversion {
    if conversion.is_some() {
      return Err(match later {
        Conversion::Into => "into",
        Conversion::TryInto(_) => "try_into",
        Conversion::Fn(_) => "fn",
        _ => "conversion",
      });
    }
    *conversion = Some(later.clone());
  }
  if later_wrap_some.is_some() {
    if wrap_some.is_some() {
      return Err("option");
    }
    *wrap_some = later_wrap_some;
  }
  Ok(())
}

common_spec! {
  /// An entry of `clear`: `fn clear_x(&mut self) -> &mut Self`.
  ///
  /// Under the `option` word it assigns `None`, `const` where the old value has no drop glue;
  /// under `vec` it truncates the list to length 0; otherwise it assigns `Default::default()`,
  /// never `const`.
  ClearSpec, Family::Clear.word()
}

common_spec! {
  /// An entry of `update`: `fn update_x(&mut self, f: impl FnOnce(&mut T)) -> &mut Self`. Never `const`.
  UpdateSpec, Family::Update.word()
}

common_spec! {
  /// An entry of `maybe_set`: `fn maybe_set_x(&mut self, v: Option<Inner<F>>) -> &mut Self`, which
  /// assigns exactly, `None` included. It needs the `option` word.
  MaybeSetSpec, Family::MaybeSet.word()
}

common_spec! {
  /// An entry of `maybe_with`: `fn maybe_with_x(self, v: Option<Inner<F>>) -> Self`. It needs the
  /// `option` word.
  MaybeWithSpec, Family::MaybeWith.word()
}

common_spec! {
  /// An entry of `without`: the consuming clearer, `fn without_x(self) -> Self`, which clears as
  /// `clear` does.
  WithoutSpec, Family::Without.word()
}

common_spec! {
  /// An entry of `take`: `fn take_x(&mut self) -> F`, through `core::mem::take`, for any field
  /// whose type is `Default`. Never `const`; the `vec`, `map` and `members` words switch it on.
  /// Borrows the field by mutable reference, so rustc refuses it on a `#[repr(packed)]` struct
  /// (E0793).
  TakeSpec, Family::Take.word()
}

common_spec! {
  /// An entry of `replace`: `fn replace_x(&mut self, value: F) -> F`, through `core::mem::replace`,
  /// for any field without a `Default` bound. Opt-in everywhere; `const` when requested. Borrows
  /// the field by mutable reference, so rustc refuses it on a `#[repr(packed)]` struct (E0793).
  ReplaceSpec, Family::Replace.word()
}

common_spec! {
  /// An entry of `toggle`: `fn toggle_x(&mut self) -> &mut Self`, which flips a `bool`.
  ToggleSpec, Family::Toggle.word()
}

common_spec! {
  /// An entry of `set_if`: `fn set_x_if(&mut self, cond: bool) -> &mut Self`, which sets a `bool`
  /// to `true` when `cond` holds and leaves it otherwise.
  SetIfSpec, Family::SetIf.word()
}

common_spec! {
  /// An entry of `with_if`: `fn with_x_if(self, cond: bool) -> Self`, the consuming `set_if`.
  WithIfSpec, Family::WithIf.word()
}

// The specs of the variant families and of the string forms take the common options only, as do
// the default function and constant of a field; they are defined beside their models.
pub(crate) use common_spec;
