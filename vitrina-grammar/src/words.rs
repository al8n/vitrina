//! Classification of `#[vitrina(...)]` words, family names, and `vec` table keys.

use vitrina_codegen::{Family, VariantFamily, VecKey};

/// Looks up one of the 16 non-`vec` struct method families by its attribute word.
pub(crate) fn family_from_word(word: &str) -> Option<Family> {
  Family::WORDS
    .into_iter()
    .find(|family| family.word() == word)
}

/// Looks up one of the 15 `VecKey` rows of the `vec` table by its key spelling.
///
/// The 16th `vec` key, `take`, maps to `Family::Take` and is handled beside this lookup.
pub(crate) fn vec_key_from_word(word: &str) -> Option<VecKey> {
  VecKey::ALL.into_iter().find(|key| key.key() == word)
}

/// Looks up a struct `skip(...)` argument: any of the 16 field families or any of the 14
/// non-overlapping `vec` keys (`with` resolves to `Family::With`; `take` resolves to
/// `Family::Take`).
pub(crate) fn skip_family_from_word(word: &str) -> Option<Family> {
  if let Some(family) = family_from_word(word) {
    return Some(family);
  }
  vec_key_from_word(word).map(Family::Vec)
}

/// Looks up one of the 3 enum variant method families (`is`, `unwrap`, `try_unwrap`).
pub(crate) fn variant_family_from_word(word: &str) -> Option<VariantFamily> {
  VariantFamily::ALL
    .into_iter()
    .find(|family| family.word() == word)
}

/// Returns whether `word` is a known enum-only word (used to produce `WrongItemKind` on structs).
pub(crate) fn is_enum_only_word(word: &str) -> Option<&'static str> {
  match word {
    "is" => Some("is"),
    "unwrap" => Some("unwrap"),
    "try_unwrap" => Some("try_unwrap"),
    "as_str" => Some("as_str"),
    "display" => Some("display"),
    "from_str" => Some("from_str"),
    "rename_all" => Some("rename_all"),
    "str" => Some("str"),
    "alias" => Some("alias"),
    _ => None,
  }
}

/// Returns whether `word` is a known struct-only word (used to produce `WrongItemKind` on enums).
pub(crate) fn is_struct_only_word(word: &str) -> Option<&'static str> {
  if let Some(family) = family_from_word(word) {
    return Some(family.word());
  }
  match word {
    "option" => Some("option"),
    "vec" => Some("vec"),
    "new" => Some("new"),
    "try_new" => Some("try_new"),
    "default" => Some("default"),
    "check" => Some("check"),
    _ => None,
  }
}

/// Returns the static canonical spelling of a known option word that is never valid at top level
/// (such as `ctor` outside `new(...)`, or field/variant words at type level).
pub(crate) fn is_known_struct_type_refusal(word: &str) -> Option<&'static str> {
  match word {
    "option" => Some("option"),
    "rename" => Some("rename"),
    "item" => Some("item"),
    "ctor" => Some("ctor"),
    _ => None,
  }
}
