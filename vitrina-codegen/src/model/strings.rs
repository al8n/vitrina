//! The string forms of an enum whose variants are all unit variants: `as_str`, `display` and
//! `from_str`, and the strings each variant gets.

use proc_macro2::Ident;
use syn::ext::IdentExt;

use super::{CommonOptions, spec::FamilySpec, spec::common_spec};

common_spec! {
  /// `as_str`: `pub const fn as_str(&self) -> &'static str`.
  ///
  /// Each variant's string is its `str = "…"`, or its name under the enum's `rename_all`, or its
  /// name. `rename` renames the method.
  AsStrSpec, "as_str"
}

/// `from_str(strict | ignore_case, trim, error = Name)`: parsing a variant from its string.
///
/// It generates the const core `try_from_str`, which `impl FromStr` and
/// `impl<'a> TryFrom<&'a str>` both call. The error is `Parse<Enum>Error<'a>`, with the enum's
/// visibility. A variant accepts its string and its aliases, and no string may be accepted by two
/// variants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FromStrSpec {
  common: CommonOptions,
  mode: FromStrMode,
  trim: bool,
  error: Option<Ident>,
  try_from: bool,
}

impl FromStrSpec {
  /// Creates the strict form, without trimming, with the default error name and `TryFrom`.
  pub const fn new() -> Self {
    Self {
      common: CommonOptions::new(),
      mode: FromStrMode::Strict,
      trim: false,
      error: None,
      try_from: true,
    }
  }

  accessors! {
    /// They apply to `try_from_str`.
    ref common: CommonOptions, "the options of `try_from_str`" =>
      common_mut, set_common, with_common;

    copy mode: FromStrMode, "how the input is compared" => mode_mut, set_mode, with_mode;

    /// `trim`: the input is trimmed with `str::trim_ascii` first.
    copy trim: bool, "whether the input is trimmed" => trim_mut, set_trim, with_trim;

    /// `error = Name`, in place of `Parse<Enum>Error`.
    option error: Ident, "the name of the error type" =>
      error_mut, set_error, with_error,
      maybe_set_error, maybe_with_error, clear_error, without_error, take_error;

    /// `try_from = false` drops `impl TryFrom<&str>`.
    copy try_from: bool, "whether `TryFrom<&str>` is implemented" =>
      try_from_mut, set_try_from, with_try_from;
  }
}

impl Default for FromStrSpec {
  fn default() -> Self {
    Self::new()
  }
}

/// How `from_str` compares its input with a variant's strings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FromStrMode {
  /// `strict`: the input equals the string, byte for byte.
  #[default]
  Strict,
  /// `ignore_case`: the string is split into words, and the input equals one of the words'
  /// four joinings (no separator, `_`, `-` and a space) under ASCII case folding. That accepts
  /// every case of the string's words: camel, Pascal, snake, shouty, kebab, train, title and
  /// flat.
  IgnoreCase,
}

/// An enum's `rename_all`: the case that its variants' names are written in, with serde's case
/// names and serde's conversions, so that `as_str` agrees with a serde form under the same rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RenameRule {
  /// `"lowercase"`.
  Lower,
  /// `"UPPERCASE"`.
  Upper,
  /// `"PascalCase"`: the variant's name as it is.
  Pascal,
  /// `"camelCase"`.
  Camel,
  /// `"snake_case"`.
  Snake,
  /// `"SCREAMING_SNAKE_CASE"`.
  ScreamingSnake,
  /// `"kebab-case"`.
  Kebab,
  /// `"SCREAMING-KEBAB-CASE"`.
  ScreamingKebab,
}

impl RenameRule {
  /// Every rule.
  pub const ALL: [Self; 8] = [
    Self::Lower,
    Self::Upper,
    Self::Pascal,
    Self::Camel,
    Self::Snake,
    Self::ScreamingSnake,
    Self::Kebab,
    Self::ScreamingKebab,
  ];

  /// Returns the rule's name, as `rename_all = "…"` spells it.
  pub const fn name(self) -> &'static str {
    match self {
      Self::Lower => "lowercase",
      Self::Upper => "UPPERCASE",
      Self::Pascal => "PascalCase",
      Self::Camel => "camelCase",
      Self::Snake => "snake_case",
      Self::ScreamingSnake => "SCREAMING_SNAKE_CASE",
      Self::Kebab => "kebab-case",
      Self::ScreamingKebab => "SCREAMING-KEBAB-CASE",
    }
  }

  /// Returns the rule named `name`, as `rename_all = "…"` spells it.
  pub fn from_name(name: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|rule| rule.name() == name)
  }

  /// Writes the variant name `variant`, in Pascal case, in this case, as serde does.
  pub fn apply(self, variant: &str) -> String {
    match self {
      Self::Pascal => variant.to_owned(),
      Self::Lower => variant.to_ascii_lowercase(),
      Self::Upper => variant.to_ascii_uppercase(),
      Self::Camel => {
        let mut chars = variant.chars();
        match chars.next() {
          Some(first) => {
            let mut camel = String::with_capacity(variant.len());
            camel.push(first.to_ascii_lowercase());
            camel.push_str(chars.as_str());
            camel
          }
          None => String::new(),
        }
      }
      Self::Snake => {
        let mut snake = String::with_capacity(variant.len() + 4);
        for (i, ch) in variant.char_indices() {
          if i > 0 && ch.is_uppercase() {
            snake.push('_');
          }
          snake.push(ch.to_ascii_lowercase());
        }
        snake
      }
      Self::ScreamingSnake => Self::Snake.apply(variant).to_ascii_uppercase(),
      Self::Kebab => Self::Snake.apply(variant).replace('_', "-"),
      Self::ScreamingKebab => Self::ScreamingSnake.apply(variant).replace('_', "-"),
    }
  }
}

/// The string of a variant named `ident`: its `str`, or its name under `rename_all`, or its name.
pub(crate) fn variant_string(
  ident: &Ident,
  explicit: Option<&str>,
  rename_all: Option<RenameRule>,
) -> String {
  match explicit {
    Some(explicit) => explicit.to_owned(),
    None => {
      let name = ident.unraw().to_string();
      match rename_all {
        Some(rule) => rule.apply(&name),
        None => name,
      }
    }
  }
}

/// The forms of `value` that `from_str` accepts, compared as they are listed: the string itself
/// under `strict`, and under `ignore_case` the four joinings of its words with ASCII case folding.
///
/// Words split at non-alphanumeric separators and ASCII case transitions while preserving
/// non-ASCII bytes verbatim, so `UserPost`, `user_post` and `USER-POST` all give `user` and
/// `post`, whereas non-ASCII strings such as `"É"` and `"é"` stay distinct.
pub(crate) fn accepted_forms(value: &str, mode: FromStrMode) -> Vec<String> {
  match mode {
    FromStrMode::Strict => vec![value.to_owned()],
    FromStrMode::IgnoreCase => {
      let words = split_words_ascii(value);
      if words.is_empty() {
        return vec![value.to_ascii_lowercase()];
      }
      let mut forms: Vec<String> = ["", "_", "-", " "]
        .into_iter()
        .map(|separator| words.join(separator))
        .collect();
      forms.dedup();
      forms
    }
  }
}

/// Splits `value` into words on ASCII non-alphanumeric separators and `heck`-compatible ASCII case
/// transitions, ASCII-lowercasing each word while preserving all non-ASCII bytes verbatim.
fn split_words_ascii(value: &str) -> Vec<String> {
  #[derive(Clone, Copy, PartialEq, Eq)]
  enum WordMode {
    Boundary,
    Lowercase,
    Uppercase,
  }

  let mut words = Vec::new();
  for chunk in value.split(|ch: char| ch.is_ascii() && !ch.is_ascii_alphanumeric()) {
    if chunk.is_empty() {
      continue;
    }
    let mut char_indices = chunk.char_indices().peekable();
    let mut init = 0;
    let mut mode = WordMode::Boundary;

    while let Some((index, ch)) = char_indices.next() {
      if let Some(&(next_index, next)) = char_indices.peek() {
        let next_mode = if ch.is_ascii_lowercase() {
          WordMode::Lowercase
        } else if ch.is_ascii_uppercase() {
          WordMode::Uppercase
        } else if ch.is_ascii_digit() {
          mode
        } else {
          WordMode::Boundary
        };

        if next_mode == WordMode::Lowercase && next.is_ascii_uppercase() {
          words.push(chunk[init..next_index].to_ascii_lowercase());
          init = next_index;
          mode = WordMode::Boundary;
        } else if mode == WordMode::Uppercase
          && ch.is_ascii_uppercase()
          && next.is_ascii_lowercase()
        {
          words.push(chunk[init..index].to_ascii_lowercase());
          init = index;
          mode = WordMode::Boundary;
        } else {
          mode = next_mode;
        }
      } else {
        words.push(chunk[init..].to_ascii_lowercase());
        break;
      }
    }
  }
  words
}
