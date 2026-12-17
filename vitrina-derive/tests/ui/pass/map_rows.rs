//! A `map` field with `item` and one without, each calling every row of its table.
#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use std::collections::{BTreeMap, HashMap};

use vitrina::View;

#[derive(View, Default)]
#[view(skip(get))]
pub struct Board {
  #[view(map(item = score, len, is_empty, get, get_mut, contains_key), clear, without)]
  scores: HashMap<String, u32>,
  #[view(map(len, is_empty, get, get_mut, contains_key))]
  ranks: BTreeMap<u32, String>,
}

fn main() {
  let mut board = Board::default().with_score(String::from("ada"), 1);
  assert_eq!(board.insert_score(String::from("bob"), 2), None);
  assert_eq!(board.insert_score(String::from("bob"), 3), Some(2));
  assert_eq!(board.scores_len(), 2);
  assert!(!board.scores_is_empty());
  // A lookup takes any form the key borrows as.
  let owned = String::from("ada");
  assert_eq!(board.get_score("ada"), Some(&1));
  assert_eq!(board.get_score(&owned), Some(&1));
  if let Some(score) = board.get_score_mut("ada") {
    *score += 10;
  }
  assert!(board.contains_score("bob"));
  board
    .scores_extend([(String::from("cy"), 4)])
    .scores_retain(|name, _| name != "cy");
  assert_eq!(board.remove_score("bob"), Some(3));
  assert_eq!(board.take_scores().len(), 1);
  board.insert_score(String::from("dee"), 5);
  board.clear_scores();
  assert!(board.scores_is_empty());
  let mut board = board.with_score(String::from("eve"), 6).without_scores();
  assert!(board.scores_is_empty());

  // Without `item`, every row is `<field>_<key>`, and there is no append builder.
  assert_eq!(board.ranks_insert(1, String::from("gold")), None);
  board
    .ranks_extend([(2, String::from("silver"))])
    .ranks_retain(|rank, _| *rank < 3);
  assert_eq!((board.ranks_len(), board.ranks_is_empty()), (2, false));
  assert_eq!(board.ranks_get(&1).map(String::as_str), Some("gold"));
  if let Some(rank) = board.ranks_get_mut(&2) {
    rank.push('!');
  }
  assert!(board.ranks_contains_key(&2));
  assert_eq!(board.ranks_remove(&2).as_deref(), Some("silver!"));
  assert_eq!(board.take_ranks().len(), 1);
}
