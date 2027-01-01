//! Classification of `#[view(...)]` words, family names, and the keys of the collection and
//! optional-collection tables.

use vitrina_codegen::{
  Family, MapRow, OptionalMapRow, OptionalSeqRow, OptionalSetRow, SeqKey, SetRow, VariantFamily,
};

/// Returns `(old, new)` if `word` is a 0.1 word that was renamed in 0.2.
pub(crate) fn renamed_word(word: &str) -> Option<(&'static str, &'static str)> {
  match word {
    "vec" => Some(("vec", "seq")),
    "members" => Some(("members", "set")),
    "option" => Some(("option", "optional")),
    "option_vec" => Some(("option_vec", "optional(seq)")),
    "option_map" => Some(("option_map", "optional(map)")),
    "option_members" => Some(("option_members", "optional(set)")),
    _ => None,
  }
}

/// Looks up one of the 17 non-table struct method families by its attribute word.
pub(crate) fn family_from_word(word: &str) -> Option<Family> {
  Family::ALL_WORDS
    .iter()
    .copied()
    .find(|family| family.word() == word)
}

/// Looks up one of the 15 `SeqKey` rows of the `seq` table by its key spelling.
///
/// `take` and `replace` map to `Family::Take` and `Family::Replace` and are handled beside this
/// lookup.
pub(crate) fn seq_key_from_word(word: &str) -> Option<SeqKey> {
  SeqKey::ALL.into_iter().find(|key| key.key() == word)
}

/// Looks up one of the 10 rows of the `map` table by its key spelling. `take` and `replace` map
/// to `Family::Take` and `Family::Replace`, as the `seq` table's do.
pub(crate) fn map_row_from_word(word: &str) -> Option<MapRow> {
  MapRow::ALL.iter().copied().find(|row| row.key() == word)
}

/// Looks up one of the 8 rows of the `set` table by its key spelling. `take` and `replace`
/// map to `Family::Take` and `Family::Replace`.
pub(crate) fn set_row_from_word(word: &str) -> Option<SetRow> {
  SetRow::ALL.iter().copied().find(|row| row.key() == word)
}

/// Looks up one of the 16 rows of the `optional(seq)` table by its key spelling.
pub(crate) fn optional_seq_row_from_word(word: &str) -> Option<OptionalSeqRow> {
  OptionalSeqRow::ALL
    .iter()
    .copied()
    .find(|row| row.key() == word)
}

/// Looks up one of the 15 rows of the `optional(map)` table by its key spelling.
pub(crate) fn optional_map_row_from_word(word: &str) -> Option<OptionalMapRow> {
  OptionalMapRow::ALL
    .iter()
    .copied()
    .find(|row| row.key() == word)
}

/// Looks up one of the 14 rows of the `optional(set)` table by its key spelling.
pub(crate) fn optional_set_row_from_word(word: &str) -> Option<OptionalSetRow> {
  OptionalSetRow::ALL
    .iter()
    .copied()
    .find(|row| row.key() == word)
}

/// Looks up a bare struct `skip(...)` argument: one of the 17 field families, or the row of each
/// table that has the key. A family wins where a key shares its spelling: `with` is `Family::With`,
/// `get` is `Family::Get` and `take` is `Family::Take`; `replace` names both `Family::Replace` and
/// the `replace` rows of `optional(seq)`, `optional(map)` and `optional(set)`, while
/// table-qualified switches (`optional(seq(replace = false))`, `seq(replace = false)`) stay
/// independent. A key that several tables share, such as `insert`, names the row of each of them,
/// and a field reaches the row of its own table. An unknown word gives no family.
pub(crate) fn skip_families_from_word(word: &str) -> Vec<Family> {
  if let Some(family) = family_from_word(word) {
    if family == Family::Replace {
      return vec![
        Family::Replace,
        Family::OptionalSeq(OptionalSeqRow::Replace),
        Family::OptionalMap(OptionalMapRow::Replace),
        Family::OptionalSet(OptionalSetRow::Replace),
      ];
    }
    return vec![family];
  }
  seq_key_from_word(word)
    .map(Family::Seq)
    .into_iter()
    .chain(map_row_from_word(word).map(Family::Map))
    .chain(set_row_from_word(word).map(Family::Set))
    .chain(optional_seq_row_from_word(word).map(Family::OptionalSeq))
    .chain(optional_map_row_from_word(word).map(Family::OptionalMap))
    .chain(optional_set_row_from_word(word).map(Family::OptionalSet))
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
    "optional" => Some("optional"),
    "seq" => Some("seq"),
    "map" => Some("map"),
    "set" => Some("set"),
    "new" => Some("new"),
    "try_new" => Some("try_new"),
    "default" => Some("default"),
    _ => None,
  }
}

/// Returns the static canonical spelling of a known option word that is never valid at struct type
/// level (such as `ctor` outside `new(...)`, or field words at type level).
pub(crate) fn is_known_struct_type_refusal(word: &str) -> Option<&'static str> {
  match word {
    "rename" => Some("rename"),
    "item" => Some("item"),
    "ctor" => Some("ctor"),
    _ => None,
  }
}
