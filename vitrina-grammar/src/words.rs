//! Classification of `#[view(...)]` words, family names, and the keys of the collection and
//! optional-collection tables.

use vitrina_codegen::{
  Family, MapRow, OptionMapRow, OptionSetRow, OptionVecRow, SetRow, VariantFamily, VecKey,
};

/// Looks up one of the 17 non-table struct method families by its attribute word.
pub(crate) fn family_from_word(word: &str) -> Option<Family> {
  Family::ALL_WORDS
    .iter()
    .copied()
    .find(|family| family.word() == word)
}

/// Looks up one of the 15 `VecKey` rows of the `vec` table by its key spelling.
///
/// `take` and `replace` map to `Family::Take` and `Family::Replace` and are handled beside this
/// lookup.
pub(crate) fn vec_key_from_word(word: &str) -> Option<VecKey> {
  VecKey::ALL.into_iter().find(|key| key.key() == word)
}

/// Looks up one of the 10 rows of the `map` table by its key spelling. `take` and `replace` map
/// to `Family::Take` and `Family::Replace`, as the `vec` table's do.
pub(crate) fn map_row_from_word(word: &str) -> Option<MapRow> {
  MapRow::ALL.iter().copied().find(|row| row.key() == word)
}

/// Looks up one of the 8 rows of the `members` table by its key spelling. `take` and `replace`
/// map to `Family::Take` and `Family::Replace`.
pub(crate) fn set_row_from_word(word: &str) -> Option<SetRow> {
  SetRow::ALL.iter().copied().find(|row| row.key() == word)
}

/// Looks up one of the 16 rows of the `option_vec` table by its key spelling.
pub(crate) fn option_vec_row_from_word(word: &str) -> Option<OptionVecRow> {
  OptionVecRow::ALL
    .iter()
    .copied()
    .find(|row| row.key() == word)
}

/// Looks up one of the 15 rows of the `option_map` table by its key spelling.
pub(crate) fn option_map_row_from_word(word: &str) -> Option<OptionMapRow> {
  OptionMapRow::ALL
    .iter()
    .copied()
    .find(|row| row.key() == word)
}

/// Looks up one of the 14 rows of the `option_members` table by its key spelling.
pub(crate) fn option_set_row_from_word(word: &str) -> Option<OptionSetRow> {
  OptionSetRow::ALL
    .iter()
    .copied()
    .find(|row| row.key() == word)
}

/// Looks up a struct `skip(...)` argument: one of the 17 field families, or the row of each table
/// that has the key. A family wins where a key shares its spelling: `with` is `Family::With`, `get`
/// is `Family::Get` and `take` is `Family::Take`; `replace` names both `Family::Replace` and the
/// `replace` rows of `option_vec`, `option_map` and `option_members`, while table-qualified
/// switches (`option_vec(replace = false)`, `vec(replace = false)`) stay independent. A key that
/// several tables share, such as `insert`, names the row of each of them, and a field reaches the
/// row of its own table. An unknown word gives no family.
pub(crate) fn skip_families_from_word(word: &str) -> Vec<Family> {
  if let Some(family) = family_from_word(word) {
    if family == Family::Replace {
      return vec![
        Family::Replace,
        Family::OptionVec(OptionVecRow::Replace),
        Family::OptionMap(OptionMapRow::Replace),
        Family::OptionMembers(OptionSetRow::Replace),
      ];
    }
    return vec![family];
  }
  vec_key_from_word(word)
    .map(Family::Vec)
    .into_iter()
    .chain(map_row_from_word(word).map(Family::Map))
    .chain(set_row_from_word(word).map(Family::Members))
    .chain(option_vec_row_from_word(word).map(Family::OptionVec))
    .chain(option_map_row_from_word(word).map(Family::OptionMap))
    .chain(option_set_row_from_word(word).map(Family::OptionMembers))
    .collect()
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
    "map" => Some("map"),
    "members" => Some("members"),
    "option_vec" => Some("option_vec"),
    "option_map" => Some("option_map"),
    "option_members" => Some("option_members"),
    "new" => Some("new"),
    "try_new" => Some("try_new"),
    "default" => Some("default"),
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
