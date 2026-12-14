//! The variants' strings: serde's cases, the accepted forms, and the string of each variant.

use syn::parse_quote;

use super::ident;
use crate::{
  AsStrSpec, EnumModel, FromStrMode, RenameRule, VariantModel,
  model::strings::{accepted_forms, parses_back},
};

#[test]
fn rename_rules_are_serdes() {
  let cases = [
    (RenameRule::Lower, "userpost", "httprequest"),
    (RenameRule::Upper, "USERPOST", "HTTPREQUEST"),
    (RenameRule::Pascal, "UserPost", "HTTPRequest"),
    (RenameRule::Camel, "userPost", "hTTPRequest"),
    (RenameRule::Snake, "user_post", "h_t_t_p_request"),
    (RenameRule::ScreamingSnake, "USER_POST", "H_T_T_P_REQUEST"),
    (RenameRule::Kebab, "user-post", "h-t-t-p-request"),
    (RenameRule::ScreamingKebab, "USER-POST", "H-T-T-P-REQUEST"),
  ];
  for (rule, user_post, http_request) in cases {
    assert_eq!(rule.apply("UserPost"), user_post, "{rule:?}");
    assert_eq!(rule.apply("HTTPRequest"), http_request, "{rule:?}");
    assert_eq!(RenameRule::from_name(rule.name()), Some(rule));
  }
  assert_eq!(RenameRule::from_name("Title Case"), None);
  assert_eq!(RenameRule::Camel.apply(""), "");
}

#[test]
fn the_names_are_serdes() {
  let names: Vec<&str> = RenameRule::ALL.into_iter().map(RenameRule::name).collect();
  assert_eq!(
    names,
    [
      "lowercase",
      "UPPERCASE",
      "PascalCase",
      "camelCase",
      "snake_case",
      "SCREAMING_SNAKE_CASE",
      "kebab-case",
      "SCREAMING-KEBAB-CASE",
    ]
  );
}

#[test]
fn accepted_forms_are_the_four_joinings_of_the_words() {
  assert_eq!(
    accepted_forms("UserPost", FromStrMode::Strict),
    ["UserPost"]
  );
  for value in [
    "UserPost",
    "userPost",
    "user_post",
    "USER-POST",
    "User Post",
    "User-Post",
  ] {
    assert_eq!(
      accepted_forms(value, FromStrMode::IgnoreCase),
      ["userpost", "user_post", "user-post", "user post"],
      "{value}"
    );
  }
  assert_eq!(
    accepted_forms("Member", FromStrMode::IgnoreCase),
    ["member"]
  );
  assert_eq!(
    accepted_forms("HTTPRequest", FromStrMode::IgnoreCase),
    [
      "httprequest",
      "http_request",
      "http-request",
      "http request"
    ]
  );
  assert_eq!(
    accepted_forms("V2Api", FromStrMode::IgnoreCase),
    ["v2api", "v2_api", "v2-api", "v2 api"]
  );
  assert_eq!(
    accepted_forms("HTTP2XXResponse", FromStrMode::IgnoreCase),
    [
      "http2xxresponse",
      "http2xx_response",
      "http2xx-response",
      "http2xx response",
    ]
  );
  assert_eq!(
    accepted_forms("foo2Bar", FromStrMode::IgnoreCase),
    ["foo2bar", "foo2_bar", "foo2-bar", "foo2 bar"]
  );
}

#[test]
fn accepted_forms_preserves_non_ascii_bytes_and_folds_ascii_only() {
  assert_eq!(accepted_forms("É", FromStrMode::IgnoreCase), ["É"]);
  assert_eq!(accepted_forms("é", FromStrMode::IgnoreCase), ["é"]);
  assert_ne!(
    accepted_forms("É", FromStrMode::IgnoreCase),
    accepted_forms("é", FromStrMode::IgnoreCase)
  );
  assert_eq!(
    accepted_forms("cafÉ", FromStrMode::IgnoreCase),
    ["cafÉ", "caf_É", "caf-É", "caf É"]
  );
  assert_eq!(accepted_forms("CAFÉ", FromStrMode::IgnoreCase), ["cafÉ"]);
  assert_eq!(accepted_forms("café", FromStrMode::IgnoreCase), ["café"]);
  assert_eq!(
    accepted_forms("CAFé", FromStrMode::IgnoreCase),
    ["café", "ca_fé", "ca-fé", "ca fé"]
  );
  assert_eq!(
    accepted_forms("CaféOrder", FromStrMode::IgnoreCase),
    ["caféorder", "café_order", "café-order", "café order"]
  );
  assert_eq!(
    accepted_forms("foo東京Bar", FromStrMode::IgnoreCase),
    ["foo東京bar", "foo東京_bar", "foo東京-bar", "foo東京 bar"]
  );
  assert_eq!(
    accepted_forms("É_Post", FromStrMode::IgnoreCase),
    ["Épost", "É_post", "É-post", "É post"]
  );
  // As heck does, a character that is not alphanumeric separates words, an ASCII one or not.
  assert_eq!(
    accepted_forms("A—B", FromStrMode::IgnoreCase),
    ["ab", "a_b", "a-b", "a b"]
  );
  assert_eq!(accepted_forms("", FromStrMode::IgnoreCase), [""]);
}

#[test]
fn a_variants_string() {
  let mut model = EnumModel::new(ident("Role"))
    .with_as_str(AsStrSpec::new())
    .with_variant(VariantModel::new(ident("UserPost")))
    .with_variant(VariantModel::new(ident("Member")).with_str("MEMBER_ROLE".into()))
    .with_variant(VariantModel::new(parse_quote!(r#Type)));
  assert_eq!(model.variant_string(0), "UserPost");
  assert_eq!(model.variant_string(1), "MEMBER_ROLE");
  assert_eq!(model.variant_string(2), "Type");

  model.set_rename_all(RenameRule::ScreamingSnake);
  assert_eq!(model.variant_string(0), "USER_POST");
  assert_eq!(
    model.variant_string(1),
    "MEMBER_ROLE",
    "`str` wins over `rename_all`"
  );
  assert_eq!(model.variant_string(2), "TYPE");
}

#[test]
fn accepted_forms_split_words_as_heck_does() {
  // heck 0.5's `ToSnakeCase` is the reference: the forms' `_` joining is its output, in ASCII
  // lowercase.
  for value in [
    "UserPost",
    "HTTPRequest",
    "HTTP2XXResponse",
    "V2Api",
    "foo2Bar",
    "CaféOrder",
    "foo東京Bar",
    "A—B",
    "text/plain",
    "__a__b__",
    "XMLHttpRequest",
    "ABC",
    "abc",
    "a1B2c3",
  ] {
    let snake = heck::ToSnakeCase::to_snake_case(value);
    let forms = accepted_forms(value, FromStrMode::IgnoreCase);
    assert!(
      forms
        .iter()
        .any(|form| form.as_bytes().eq_ignore_ascii_case(snake.as_bytes())),
      "{value}: {forms:?} lacks heck's {snake}"
    );
  }
}

#[test]
fn parses_back_is_whether_a_string_reads_as_itself() {
  for value in [
    "UserPost",
    "user_post",
    "USER-POST",
    "User Post",
    "CaféOrder",
    "foo東京Bar",
  ] {
    assert!(
      parses_back(value, FromStrMode::IgnoreCase, false),
      "{value}"
    );
  }
  for value in [
    "text/plain",
    "A—B",
    "a__b",
    "_a",
    "a-b_c",
    "_-",
    "!",
    " ! ",
    " ",
    "\t",
  ] {
    assert!(
      !parses_back(value, FromStrMode::IgnoreCase, false),
      "{value}"
    );
  }
  assert_eq!(accepted_forms("", FromStrMode::IgnoreCase), vec![""]);
  assert!(accepted_forms("_-", FromStrMode::IgnoreCase).is_empty());
  assert!(accepted_forms(" ", FromStrMode::IgnoreCase).is_empty());
  assert_eq!(accepted_forms("_-", FromStrMode::Strict), vec!["_-"]);
  assert!(!parses_back("_-", FromStrMode::IgnoreCase, true));
  assert!(!parses_back(" ", FromStrMode::IgnoreCase, true));
  assert!(parses_back("", FromStrMode::IgnoreCase, true));
  assert!(parses_back("_-", FromStrMode::Strict, true));
  // `trim` applies to the input first: `" open "` reads as `open` under `ignore_case`.
  assert!(parses_back(" open ", FromStrMode::IgnoreCase, true));
  assert!(!parses_back(" open ", FromStrMode::IgnoreCase, false));
  assert!(parses_back("open", FromStrMode::Strict, true));
  assert!(!parses_back(" open ", FromStrMode::Strict, true));
  assert!(parses_back(" open ", FromStrMode::Strict, false));
}
