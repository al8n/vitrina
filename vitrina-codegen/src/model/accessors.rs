// The accessors of the model types.
//
// The model follows the rule it implements: each part of a model type gets what vitrina would
// generate for its shape with every family on.
//
// - A part read by reference (`ref`, `str`) or by copy (`copy`) gets its getter, `_mut`, `set_`
//   and `with_`.
// - An optional part (`option`, `option_copy`, `option_str`) gets those, with `set_` and `with_`
//   taking the inner value and wrapping it in `Some`, and the `option` families: `maybe_set_`,
//   `maybe_with_`, `clear_`, `without_` and `take_`.
// - A list part (`list`) gets those, with the getters through the slice, and the rows of the `vec`
//   table that are on by default, under its singular: `push_`, the append builder `with_`,
//   `_extend`, `insert_`, `remove_`, `pop_`, `_retain`, `_truncate` and `take_`.
//
// The in-place mutators return `&mut Self`, as vitrina's do under `chain`. The getters are
// `const fn`. Every method name is spelled out at the call, so that a text search finds it.
macro_rules! accessors {
  () => {};

  // A part read by reference: `x(&self) -> &T`.
  (
    $(#[$doc:meta])*
    ref $field:ident: $ty:ty, $what:literal => $x_mut:ident, $set_x:ident, $with_x:ident;
    $($rest:tt)*
  ) => {
    #[doc = concat!("Returns ", $what, ".")]
    #[doc = ""]
    $(#[$doc])*
    pub const fn $field(&self) -> &$ty {
      &self.$field
    }

    #[doc = concat!("Returns ", $what, ", mutably.")]
    pub const fn $x_mut(&mut self) -> &mut $ty {
      &mut self.$field
    }

    #[doc = concat!("Sets ", $what, ".")]
    pub fn $set_x(&mut self, value: $ty) -> &mut Self {
      self.$field = value;
      self
    }

    #[doc = concat!("Sets ", $what, ", and returns `self`.")]
    #[must_use]
    pub fn $with_x(mut self, value: $ty) -> Self {
      self.$field = value;
      self
    }

    accessors!($($rest)*);
  };

  // A `Copy` part read by value: `x(&self) -> T`.
  (
    $(#[$doc:meta])*
    copy $field:ident: $ty:ty, $what:literal => $x_mut:ident, $set_x:ident, $with_x:ident;
    $($rest:tt)*
  ) => {
    #[doc = concat!("Returns ", $what, ".")]
    #[doc = ""]
    $(#[$doc])*
    pub const fn $field(&self) -> $ty {
      self.$field
    }

    #[doc = concat!("Returns ", $what, ", mutably.")]
    pub const fn $x_mut(&mut self) -> &mut $ty {
      &mut self.$field
    }

    #[doc = concat!("Sets ", $what, ".")]
    pub fn $set_x(&mut self, value: $ty) -> &mut Self {
      self.$field = value;
      self
    }

    #[doc = concat!("Sets ", $what, ", and returns `self`.")]
    #[must_use]
    pub fn $with_x(mut self, value: $ty) -> Self {
      self.$field = value;
      self
    }

    accessors!($($rest)*);
  };

  // A `String` part read as `&str`.
  (
    $(#[$doc:meta])*
    str $field:ident, $what:literal => $x_mut:ident, $set_x:ident, $with_x:ident;
    $($rest:tt)*
  ) => {
    #[doc = concat!("Returns ", $what, ".")]
    #[doc = ""]
    $(#[$doc])*
    pub const fn $field(&self) -> &str {
      self.$field.as_str()
    }

    #[doc = concat!("Returns ", $what, ", mutably.")]
    pub const fn $x_mut(&mut self) -> &mut str {
      self.$field.as_mut_str()
    }

    #[doc = concat!("Sets ", $what, ".")]
    pub fn $set_x(&mut self, value: String) -> &mut Self {
      self.$field = value;
      self
    }

    #[doc = concat!("Sets ", $what, ", and returns `self`.")]
    #[must_use]
    pub fn $with_x(mut self, value: String) -> Self {
      self.$field = value;
      self
    }

    accessors!($($rest)*);
  };

  // An optional part read as `Option<&T>`, with the `option` families.
  (
    $(#[$doc:meta])*
    option $field:ident: $ty:ty, $what:literal =>
      $x_mut:ident, $set_x:ident, $with_x:ident,
      $maybe_set_x:ident, $maybe_with_x:ident, $clear_x:ident, $without_x:ident, $take_x:ident;
    $($rest:tt)*
  ) => {
    #[doc = concat!("Returns ", $what, ", if it is set.")]
    #[doc = ""]
    $(#[$doc])*
    pub const fn $field(&self) -> Option<&$ty> {
      self.$field.as_ref()
    }

    #[doc = concat!("Returns ", $what, ", mutably, if it is set.")]
    pub const fn $x_mut(&mut self) -> Option<&mut $ty> {
      self.$field.as_mut()
    }

    accessors!(@option_setters $field: $ty, $what =>
      $set_x, $with_x, $maybe_set_x, $maybe_with_x, $clear_x, $without_x, $take_x);
    accessors!($($rest)*);
  };

  // An optional `Copy` part read as `Option<T>`, with the `option` families.
  (
    $(#[$doc:meta])*
    option_copy $field:ident: $ty:ty, $what:literal =>
      $x_mut:ident, $set_x:ident, $with_x:ident,
      $maybe_set_x:ident, $maybe_with_x:ident, $clear_x:ident, $without_x:ident, $take_x:ident;
    $($rest:tt)*
  ) => {
    #[doc = concat!("Returns ", $what, ", if it is set.")]
    #[doc = ""]
    $(#[$doc])*
    pub const fn $field(&self) -> Option<$ty> {
      self.$field
    }

    #[doc = concat!("Returns ", $what, ", mutably, if it is set.")]
    pub const fn $x_mut(&mut self) -> Option<&mut $ty> {
      self.$field.as_mut()
    }

    accessors!(@option_setters $field: $ty, $what =>
      $set_x, $with_x, $maybe_set_x, $maybe_with_x, $clear_x, $without_x, $take_x);
    accessors!($($rest)*);
  };

  // An optional `String` part read as `Option<&str>`, with the `option` families.
  (
    $(#[$doc:meta])*
    option_str $field:ident, $what:literal =>
      $x_mut:ident, $set_x:ident, $with_x:ident,
      $maybe_set_x:ident, $maybe_with_x:ident, $clear_x:ident, $without_x:ident, $take_x:ident;
    $($rest:tt)*
  ) => {
    #[doc = concat!("Returns ", $what, ", if it is set.")]
    #[doc = ""]
    $(#[$doc])*
    pub const fn $field(&self) -> Option<&str> {
      match &self.$field {
        Some(value) => Some(value.as_str()),
        None => None,
      }
    }

    #[doc = concat!("Returns ", $what, ", mutably, if it is set.")]
    pub const fn $x_mut(&mut self) -> Option<&mut str> {
      match &mut self.$field {
        Some(value) => Some(value.as_mut_str()),
        None => None,
      }
    }

    accessors!(@option_setters $field: String, $what =>
      $set_x, $with_x, $maybe_set_x, $maybe_with_x, $clear_x, $without_x, $take_x);
    accessors!($($rest)*);
  };

  // A list part read as `&[T]`, with the default rows of the `vec` table under its singular.
  (
    $(#[$doc:meta])*
    list $field:ident: $ty:ty, $what:literal =>
      $x_mut:ident, $set_x:ident, $with_x:ident,
      $push:ident, $append:ident, $extend:ident, $insert:ident, $remove:ident, $pop:ident,
      $retain:ident, $truncate:ident, $take:ident;
    $($rest:tt)*
  ) => {
    #[doc = concat!("Returns ", $what, ".")]
    #[doc = ""]
    $(#[$doc])*
    pub const fn $field(&self) -> &[$ty] {
      self.$field.as_slice()
    }

    #[doc = concat!("Returns ", $what, ", mutably.")]
    pub const fn $x_mut(&mut self) -> &mut [$ty] {
      self.$field.as_mut_slice()
    }

    #[doc = concat!("Sets ", $what, ".")]
    pub fn $set_x(&mut self, value: Vec<$ty>) -> &mut Self {
      self.$field = value;
      self
    }

    #[doc = concat!("Sets ", $what, ", and returns `self`.")]
    #[must_use]
    pub fn $with_x(mut self, value: Vec<$ty>) -> Self {
      self.$field = value;
      self
    }

    #[doc = concat!("Appends `value` to ", $what, ".")]
    pub fn $push(&mut self, value: $ty) -> &mut Self {
      self.$field.push(value);
      self
    }

    #[doc = concat!("Appends `value` to ", $what, ", and returns `self`.")]
    #[must_use]
    pub fn $append(mut self, value: $ty) -> Self {
      self.$field.push(value);
      self
    }

    #[doc = concat!("Appends every item of `iter` to ", $what, ".")]
    pub fn $extend(&mut self, iter: impl IntoIterator<Item = $ty>) -> &mut Self {
      self.$field.extend(iter);
      self
    }

    #[doc = concat!("Inserts `value` into ", $what, " at `index`, shifting the later ones.")]
    #[doc = ""]
    #[doc = "# Panics"]
    #[doc = ""]
    #[doc = "If `index` is greater than the length, as `Vec::insert` does."]
    pub fn $insert(&mut self, index: usize, value: $ty) -> &mut Self {
      self.$field.insert(index, value);
      self
    }

    #[doc = concat!("Removes the item at `index` from ", $what, ", and returns it.")]
    #[doc = ""]
    #[doc = "# Panics"]
    #[doc = ""]
    #[doc = "If `index` is out of bounds, as `Vec::remove` does."]
    pub fn $remove(&mut self, index: usize) -> $ty {
      self.$field.remove(index)
    }

    #[doc = concat!("Removes the last item of ", $what, ", and returns it, or `None` if there is none.")]
    pub fn $pop(&mut self) -> Option<$ty> {
      self.$field.pop()
    }

    #[doc = concat!("Keeps only the items of ", $what, " for which `f` returns `true`.")]
    pub fn $retain(&mut self, f: impl FnMut(&$ty) -> bool) -> &mut Self {
      self.$field.retain(f);
      self
    }

    #[doc = concat!("Shortens ", $what, " to its first `len` items; a longer `len` changes nothing.")]
    pub fn $truncate(&mut self, len: usize) -> &mut Self {
      self.$field.truncate(len);
      self
    }

    #[doc = concat!("Takes ", $what, " out, and leaves an empty list.")]
    pub fn $take(&mut self) -> Vec<$ty> {
      core::mem::take(&mut self.$field)
    }

    accessors!($($rest)*);
  };

  // The setters of an optional part: `set_` and `with_` wrap the value in `Some`.
  (
    @option_setters $field:ident: $ty:ty, $what:literal =>
      $set_x:ident, $with_x:ident,
      $maybe_set_x:ident, $maybe_with_x:ident, $clear_x:ident, $without_x:ident, $take_x:ident
  ) => {
    #[doc = concat!("Sets ", $what, " to `Some(value)`.")]
    pub fn $set_x(&mut self, value: $ty) -> &mut Self {
      self.$field = Some(value);
      self
    }

    #[doc = concat!("Sets ", $what, " to `Some(value)`, and returns `self`.")]
    #[must_use]
    pub fn $with_x(mut self, value: $ty) -> Self {
      self.$field = Some(value);
      self
    }

    #[doc = concat!("Sets ", $what, " to `value`, which may be `None`.")]
    pub fn $maybe_set_x(&mut self, value: Option<$ty>) -> &mut Self {
      self.$field = value;
      self
    }

    #[doc = concat!("Sets ", $what, " to `value`, which may be `None`, and returns `self`.")]
    #[must_use]
    pub fn $maybe_with_x(mut self, value: Option<$ty>) -> Self {
      self.$field = value;
      self
    }

    #[doc = concat!("Sets ", $what, " to `None`.")]
    pub fn $clear_x(&mut self) -> &mut Self {
      self.$field = None;
      self
    }

    #[doc = concat!("Sets ", $what, " to `None`, and returns `self`.")]
    #[must_use]
    pub fn $without_x(mut self) -> Self {
      self.$field = None;
      self
    }

    #[doc = concat!("Takes ", $what, " out, and leaves `None`.")]
    pub fn $take_x(&mut self) -> Option<$ty> {
      self.$field.take()
    }
  };
}
