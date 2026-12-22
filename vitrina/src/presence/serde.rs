//! serde for `Presence<T>` (feature `serde_1`): a newtype struct named `Presence` around an
//! optional value, both ways.

use core::{fmt, marker::PhantomData};

use serde_1::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

use crate::Presence;

const NAME: &str = "Presence";

const ABSENT: &str = "an absent `Presence` cannot be written: add `#[serde(default, \
  skip_serializing_if = \"::vitrina::Presence::is_absent\")]` to the field";

/// Writes [`Null`](Presence::Null) as a null, and [`Value`](Presence::Value) as the value.
///
/// # Errors
///
/// [`Absent`](Presence::Absent) is an error, which names the attribute that leaves the field out.
#[cfg_attr(docsrs, doc(cfg(feature = "serde_1")))]
impl<T: Serialize> Serialize for Presence<T> {
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    match self {
      Self::Absent => Err(<S::Error as ser::Error>::custom(ABSENT)),
      Self::Null => serializer.serialize_newtype_struct(NAME, &None::<&T>),
      Self::Value(value) => serializer.serialize_newtype_struct(NAME, &Some(value)),
    }
  }
}

/// Reads a null as [`Null`](Presence::Null) and anything else as [`Value`](Presence::Value).
///
/// It never answers [`Absent`](Presence::Absent): `#[serde(default)]` does that for a missing
/// field.
#[cfg_attr(docsrs, doc(cfg(feature = "serde_1")))]
impl<'de, T: Deserialize<'de>> Deserialize<'de> for Presence<T> {
  // serde's derive reads a missing field through a deserializer that answers `deserialize_option`
  // with none and refuses every other request. Asking for a newtype struct first makes a
  // forgotten `default` the error "missing field", where an option would read as `Null`.
  fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
    deserializer.deserialize_newtype_struct(NAME, PresenceVisitor(PhantomData))
  }
}

/// Reads the newtype struct, and then the option inside it.
///
/// It does not go through `Option<T>`'s impl. serde's `flatten` asks `Option`'s visitor alone
/// whether the fields parse, and takes a failure for a none, so a flattened field that does not
/// parse would read as `Null`.
struct PresenceVisitor<T>(PhantomData<T>);

impl<'de, T: Deserialize<'de>> de::Visitor<'de> for PresenceVisitor<T> {
  type Value = Presence<T>;

  fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str("null or a value")
  }

  fn visit_newtype_struct<D: Deserializer<'de>>(
    self,
    deserializer: D,
  ) -> Result<Self::Value, D::Error> {
    deserializer.deserialize_option(self)
  }

  fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
    Ok(Presence::Null)
  }

  // A null that went through serde's buffer, as under `flatten` or in an untagged enum, arrives
  // as a unit.
  fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
    Ok(Presence::Null)
  }

  fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
    T::deserialize(deserializer).map(Presence::Value)
  }
}
