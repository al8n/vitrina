//! serde for `Given<T>` (feature `serde_1`): a newtype struct named `Given` around the value, both
//! ways.

use core::{fmt, marker::PhantomData};

use serde_1::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use crate::Given;

const NAME: &str = "Given";

const LEFT_OUT: &str = "a `Given` that was left out cannot be written: add `#[serde(default = \
  \"..\", skip_serializing_if = \"::vitrina::Given::is_left_out\")]` to the field";

/// Writes what was given as its value.
///
/// # Errors
///
/// A member that was [left out](Given::left_out) is an error, which names the attribute that keeps
/// the field out: written as its default, it would be sent as the sender's own word.
#[cfg_attr(docsrs, doc(cfg(feature = "serde_1")))]
impl<T: Serialize> Serialize for Given<T> {
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    match self.given() {
      Some(value) => serializer.serialize_newtype_struct(NAME, value),
      None => Err(<S::Error as ser::Error>::custom(LEFT_OUT)),
    }
  }
}

/// Reads whatever is there as [given](Given::new).
///
/// It never answers a member left out: the function of `#[serde(default = "..")]` does that for a
/// missing field.
///
/// `Given` stands on a member, not on a flattened group. Under `#[serde(flatten)]`,
/// `Given<Option<T>>` reads what serde's own `Option` reads there, `None`, and calls it given;
/// where a flattened group may be missing, use [`Presence`](crate::Presence), which refuses
/// `flatten`, or put `Given` on the members.
#[cfg_attr(docsrs, doc(cfg(feature = "serde_1")))]
impl<'de, T: Deserialize<'de>> Deserialize<'de> for Given<T> {
  // serde's derive reads a missing field through a deserializer that answers `deserialize_option`
  // with none and refuses every other request. Asking for a newtype struct first makes a
  // forgotten `default` the error "missing field", where a `Given<Option<T>>` would read as a null
  // that somebody gave.
  fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
    deserializer.deserialize_newtype_struct(NAME, GivenVisitor(PhantomData))
  }
}

/// Reads the newtype struct, and then the value inside it.
struct GivenVisitor<T>(PhantomData<T>);

impl<'de, T: Deserialize<'de>> de::Visitor<'de> for GivenVisitor<T> {
  type Value = Given<T>;

  fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str("a value")
  }

  fn visit_newtype_struct<D: Deserializer<'de>>(
    self,
    deserializer: D,
  ) -> Result<Self::Value, D::Error> {
    T::deserialize(deserializer).map(Given::new)
  }
}
