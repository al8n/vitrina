//! `Presence` through serde's derives, JSON, serde's own buffer and `serde_test`'s tokens.
#![cfg(feature = "serde_1")]

use serde::{Deserialize, Serialize};
use serde_test::{Token, assert_tokens};
use vitrina::{Given, Presence};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Patch {
  #[serde(default, skip_serializing_if = "::vitrina::Presence::is_absent")]
  bio: Presence<String>,
}

/// The field without its attribute.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Forgot {
  bio: Presence<String>,
}

fn value(text: &str) -> Presence<String> {
  Presence::Value(String::from(text))
}

#[test]
fn json_round_trips_the_three_states() {
  for (json, bio) in [
    ("{}", Presence::Absent),
    (r#"{"bio":null}"#, Presence::Null),
    (r#"{"bio":"ada"}"#, value("ada")),
  ] {
    let patch: Patch = serde_json::from_str(json).unwrap();
    assert_eq!(patch, Patch { bio });
    assert_eq!(serde_json::to_string(&patch).unwrap(), json);
  }
}

#[test]
fn a_missing_field_without_the_attribute_is_an_error_that_names_it() {
  let error = serde_json::from_str::<Forgot>("{}")
    .unwrap_err()
    .to_string();
  assert!(error.contains("missing field `bio`"), "{error}");

  let null: Forgot = serde_json::from_str(r#"{"bio":null}"#).unwrap();
  assert_eq!(null.bio, Presence::Null);
  let ada: Forgot = serde_json::from_str(r#"{"bio":"ada"}"#).unwrap();
  assert_eq!(ada.bio, value("ada"));
}

#[test]
fn an_absent_field_without_the_attribute_is_an_error_that_names_the_attribute() {
  let error = serde_json::to_string(&Forgot {
    bio: Presence::Absent,
  })
  .unwrap_err()
  .to_string();
  assert!(
    error.contains(r#"#[serde(default, skip_serializing_if = "::vitrina::Presence::is_absent")]"#),
    "{error}"
  );

  let null = Forgot {
    bio: Presence::Null,
  };
  assert_eq!(serde_json::to_string(&null).unwrap(), r#"{"bio":null}"#);
}

#[test]
fn a_value_of_another_type_is_an_error() {
  assert!(serde_json::from_str::<Patch>(r#"{"bio":1}"#).is_err());
}

#[test]
fn a_flattened_struct_reads_its_fields_through_serdes_buffer() {
  #[derive(Debug, PartialEq, Deserialize)]
  struct Input {
    id: u8,
    #[serde(flatten)]
    patch: Patch,
  }

  for (json, bio) in [
    (r#"{"id":1}"#, Presence::Absent),
    (r#"{"id":1,"bio":null}"#, Presence::Null),
    (r#"{"id":1,"bio":"ada"}"#, value("ada")),
  ] {
    let input: Input = serde_json::from_str(json).unwrap();
    let patch = Patch { bio };
    assert_eq!(input, Input { id: 1, patch });
  }
}

#[test]
fn an_untagged_enum_reads_its_fields_through_serdes_buffer() {
  #[derive(Debug, PartialEq, Deserialize)]
  #[serde(untagged)]
  enum Input {
    Patch(Patch),
  }

  for (json, bio) in [
    ("{}", Presence::Absent),
    (r#"{"bio":null}"#, Presence::Null),
    (r#"{"bio":"ada"}"#, value("ada")),
  ] {
    let input: Input = serde_json::from_str(json).unwrap();
    assert_eq!(input, Input::Patch(Patch { bio }));
  }
}

#[test]
fn a_flattened_presence_is_an_error() {
  #[derive(Debug, PartialEq, Deserialize)]
  struct Name {
    first: String,
  }

  #[derive(Debug, PartialEq, Deserialize)]
  struct Input {
    #[serde(flatten)]
    name: Presence<Name>,
  }

  // The first would parse as a `Name`, and the second would not.
  for json in [r#"{"first":"ada"}"#, "{}"] {
    let error = serde_json::from_str::<Input>(json).unwrap_err().to_string();
    assert!(error.contains("can only flatten"), "{error}");
  }
}

#[test]
fn a_flattened_given_option_reads_serdes_none_as_given() {
  #[derive(Debug, PartialEq, Deserialize)]
  struct Filter {
    limit: u32,
  }

  #[derive(Debug, PartialEq, Deserialize)]
  struct Args {
    #[serde(flatten)]
    filter: Given<Option<Filter>>,
  }

  #[derive(Debug, PartialEq, Deserialize)]
  struct PlainArgs {
    #[serde(flatten)]
    filter: Option<Filter>,
  }

  // This is serde's own `#[serde(flatten)]` behaviour on `Option<T>`: serde's
  // `FlatMapDeserializer` turns missing or unparseable inner fields into `None`, and
  // `Given<Option<T>>` forwards to `Option<T>` unchanged, recording that `None` as given.
  for json in ["{}", r#"{"limit":"bad"}"#] {
    let plain: PlainArgs = serde_json::from_str(json).unwrap();
    assert_eq!(plain.filter, None, "{json}");

    let args: Args = serde_json::from_str(json).unwrap();
    assert_eq!(args.filter, Given::new(None), "{json}");
  }
}

#[test]
fn the_tokens_are_a_newtype_struct_around_an_option() {
  let name = "Presence";
  assert_tokens(
    &Presence::Value(1_u8),
    &[Token::NewtypeStruct { name }, Token::Some, Token::U8(1)],
  );
  assert_tokens(
    &Presence::<u8>::Null,
    &[Token::NewtypeStruct { name }, Token::None],
  );
}
