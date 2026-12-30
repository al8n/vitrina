//! `Given` through serde's derives, JSON, serde's own buffer and `serde_test`'s tokens.
#![cfg(feature = "serde_1")]

use serde::{Deserialize, Serialize};
use serde_test::{Token, assert_tokens};
use vitrina::Given;

fn left_out_first() -> Given<u32> {
  Given::left_out(20)
}

fn left_out_after() -> Given<Option<String>> {
  Given::left_out(Some(String::from("a")))
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Args {
  #[serde(
    default = "left_out_first",
    skip_serializing_if = "::vitrina::Given::is_left_out"
  )]
  first: Given<u32>,
  #[serde(
    default = "left_out_after",
    skip_serializing_if = "::vitrina::Given::is_left_out"
  )]
  after: Given<Option<String>>,
}

/// The fields without their attributes.
#[derive(Debug, Serialize, Deserialize)]
struct Forgot {
  after: Given<Option<String>>,
}

#[test]
fn json_has_what_was_given_and_nothing_else() {
  for (json, first, after) in [
    ("{}", None, None),
    (r#"{"first":20}"#, Some(20), None),
    (r#"{"first":7,"after":null}"#, Some(7), Some(None)),
    (r#"{"after":"b"}"#, None, Some(Some("b"))),
  ] {
    let args: Args = serde_json::from_str(json).unwrap();
    assert_eq!(args.first.given().copied(), first, "{json}");
    let given = args.after.given().map(|after| after.as_deref());
    assert_eq!(given, after, "{json}");
    assert_eq!(serde_json::to_string(&args).unwrap(), json);
  }
}

#[test]
fn a_missing_member_reads_as_its_default() {
  let args: Args = serde_json::from_str("{}").unwrap();
  assert_eq!(
    (*args.first.get(), args.after.get().as_deref()),
    (20, Some("a"))
  );
}

#[test]
fn a_forgotten_default_is_an_error_and_no_null() {
  let error = serde_json::from_str::<Forgot>("{}")
    .unwrap_err()
    .to_string();
  assert!(error.contains("missing field `after`"), "{error}");
  let null: Forgot = serde_json::from_str(r#"{"after":null}"#).unwrap();
  assert_eq!(null.after.given(), Some(&None));
}

#[test]
fn a_forgotten_skip_is_an_error_that_names_the_attribute() {
  let error = serde_json::to_string(&Forgot {
    after: Given::left_out(None),
  })
  .unwrap_err()
  .to_string();
  assert!(
    error.contains(r#"skip_serializing_if = "::vitrina::Given::is_left_out""#),
    "{error}"
  );
}

#[test]
fn a_null_where_none_is_taken_is_the_types_error() {
  assert!(serde_json::from_str::<Args>(r#"{"first":null}"#).is_err());
  assert!(serde_json::from_str::<Args>(r#"{"first":"20"}"#).is_err());
}

#[test]
fn a_flattened_struct_reads_its_members_through_serdes_buffer() {
  #[derive(Debug, Deserialize)]
  struct Input {
    id: u8,
    #[serde(flatten)]
    args: Args,
  }

  let input: Input = serde_json::from_str(r#"{"id":1,"after":null}"#).unwrap();
  assert_eq!((input.id, input.args.first.given()), (1, None));
  assert_eq!(input.args.after.given(), Some(&None));
}

#[test]
fn a_default_that_is_an_object_is_sent_as_it_reads() {
  fn eur() -> Given<String> {
    Given::left_out(String::from("EUR"))
  }
  fn ten() -> Given<u32> {
    Given::left_out(10)
  }
  /// `input Filter { currency: String! = "EUR"  limit: Int! = 10 }`
  #[derive(Clone, Serialize, Deserialize)]
  struct Filter {
    #[serde(default = "eur", skip_serializing_if = "::vitrina::Given::is_left_out")]
    currency: Given<String>,
    #[serde(default = "ten", skip_serializing_if = "::vitrina::Given::is_left_out")]
    limit: Given<u32>,
  }
  /// `products(filter: Filter! = { currency: "NZD" })`
  fn nzd() -> Given<Filter> {
    Given::left_out(Filter {
      currency: Given::new(String::from("NZD")),
      limit: ten(),
    })
  }
  #[derive(Serialize, Deserialize)]
  struct Args {
    #[serde(default = "nzd", skip_serializing_if = "::vitrina::Given::is_left_out")]
    filter: Given<Filter>,
  }

  let mut args = Args { filter: nzd() };
  assert_eq!(serde_json::to_string(&args).unwrap(), "{}");

  args.filter.get_mut().limit = Given::new(5);
  let sent = serde_json::to_string(&args).unwrap();
  assert_eq!(sent, r#"{"filter":{"currency":"NZD","limit":5}}"#);

  let taken: Args = serde_json::from_str(&sent).unwrap();
  let (sent, taken) = (args.filter.get(), taken.filter.get());
  assert_eq!(
    (&sent.currency, &sent.limit),
    (&taken.currency, &taken.limit)
  );
}

#[test]
fn the_tokens_are_a_newtype_struct() {
  assert_tokens(
    &Given::new(20_u32),
    &[Token::NewtypeStruct { name: "Given" }, Token::U32(20)],
  );
}
