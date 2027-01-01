//! Optional collections combining `seq`/`map`/`set` and `optional` with `optional(seq)`,
//! `optional(map)` and `optional(set)`.
#![allow(dead_code)]

extern crate vitrina_runtime as vitrina;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use vitrina::View;

#[derive(View, Default)]
#[view(optional(seq(map_mut, map_each, set_none)))]
pub struct Payload {
  #[view(
    seq(item = tag, len, is_empty, at, at_mut, contains, iter, iter_mut),
    clear,
    without,
    optional(seq(as_deref_mut, or_insert_default, or_insert_with, replace))
  )]
  tags: Option<Vec<String>>,
  #[view(
    map(item = score, len, is_empty, get, get_mut, contains_key),
    clear,
    without,
    optional(map(
      map_mut,
      map_each,
      as_deref_mut,
      or_insert_default,
      or_insert_with,
      replace,
      set_none
    ))
  )]
  scores: Option<HashMap<String, u32>>,
  #[view(
    set(item = flag, len, is_empty, contains),
    clear,
    without,
    optional(set(
      map_mut,
      as_deref_mut,
      or_insert_default,
      or_insert_with,
      replace,
      set_none
    ))
  )]
  flags: Option<BTreeSet<String>>,
  #[view(optional, setter, with, clear, optional(map(set_none)))]
  meta: Option<BTreeMap<String, u32>>,
}

fn main() {
  let mut payload = Payload::default();

  // `None` state on optional sequence.
  assert!(payload.tags_is_empty());
  assert_eq!(payload.tags_len(), 0);
  assert_eq!(payload.tags_or_empty(), &[] as &[String]);
  assert_eq!(payload.tags_as_deref(), None);
  assert!(payload.tags_is_none_or_empty());
  assert!(payload.tags_is_none_or(|v| !v.is_empty()));
  assert!(!payload.tags_is_some_and(|v| v.is_empty()));
  assert_eq!(payload.tags_map(|v| v.len()), None);
  assert_eq!(payload.tags_map_or(9, |v| v.len()), 9);
  assert_eq!(payload.tags_map_or_else(|| 11, |v| v.len()), 11);
  assert_eq!(payload.tags_map_mut(|v| v.push(String::from("x"))), None);
  payload.tags_map_each(|s| s.push('!'));
  let mapped: Option<Vec<usize>> = payload.tags_map_into(|s| s.len());
  assert_eq!(mapped, None);
  assert_eq!(payload.tags(), None);

  // Materialize via `push_tag`, then clear keeps `Some(empty)`.
  payload.push_tag(String::from("a")).push_tag(String::from("bb"));
  assert_eq!(payload.tags_len(), 2);
  payload.tags_map_each(|s| s.push('!'));
  let lens: Option<Vec<usize>> = payload.tags_map_into(|s| s.len());
  assert_eq!(lens, Some(vec![2, 3]));
  payload.clear_tags();
  assert_eq!(payload.tags_as_deref(), Some(&[] as &[String]));
  assert!(payload.tags_is_none_or_empty());
  payload.tags_set_none();
  assert_eq!(payload.tags_as_deref(), None);

  // Optional map and set.
  assert!(payload.scores_is_none_or_empty());
  assert_eq!(payload.insert_score(String::from("k"), 2), None);
  payload.scores_map_each(|_, v| *v *= 5);
  assert_eq!(payload.get_score("k"), Some(&10));
  let entries: Option<Vec<(String, u32)>> = payload.scores_map_into(|k, v| (k.clone(), *v));
  assert_eq!(entries, Some(vec![(String::from("k"), 10)]));
  payload.clear_scores();
  assert!(payload.scores_as_deref().is_some());
  payload.scores_set_none();
  assert!(payload.scores_as_deref().is_none());

  assert!(payload.flags_is_none_or_empty());
  assert!(payload.insert_flag(String::from("beta")));
  let listed: Option<Vec<String>> = payload.flags_map_into(|m| m.clone());
  assert_eq!(listed, Some(vec![String::from("beta")]));
  payload.clear_flags();
  assert!(payload.flags_as_deref().is_some());
  payload.flags_set_none();
  assert!(payload.flags_as_deref().is_none());

  // `optional` + `optional(map)` composition.
  let mut m = BTreeMap::new();
  m.insert(String::from("a"), 1);
  payload.set_meta(m);
  assert_eq!(payload.meta_map(|inner| inner.len()), Some(1));
  payload.meta_set_none();
  assert!(payload.meta_is_none_or_empty());
}
