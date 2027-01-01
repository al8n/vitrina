//! Release-gate compatibility checks and end-to-end optional-collection derive semantics.
//!
//! Runs on both Rust 1.87 (MSRV) and stable via `msrv_consumer.rs`.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use vitrina::{
  MapLookup, Mapping, OptionalKey, OptionalMapping, OptionalMember, OptionalSequence, OptionalSet,
  OptionalValue, Sequence, Set, SetLookup, View,
};

// ---------------------------------------------------------------------------
// Release gate: 0.1.2-style call patterns unchanged with `Option<C>` impls
// ---------------------------------------------------------------------------

#[derive(View, Default, Debug, PartialEq, Eq)]
#[view(setter, with)]
pub struct Compat012 {
  #[view(optional, ref_mut, maybe_set, maybe_with, clear, without, take)]
  tags: Option<Vec<String>>,
  #[view(optional, maybe_set, maybe_with, clear, without, take)]
  scores: Option<HashMap<String, u32>>,
  #[view(optional, maybe_set, maybe_with, clear, without, take)]
  flags: Option<BTreeSet<String>>,
  #[view(optional, maybe_set, maybe_with, clear, without, take)]
  note: Option<String>,
  #[view(optional, maybe_set, maybe_with, clear, without, take)]
  limit: Option<u64>,
}

fn generic_seq_ops<S: Sequence<Item = String>>(seq: &mut S) -> (usize, Option<String>) {
  seq.reserve_exact(2);
  seq.push(String::from("a"));
  seq.extend_from([String::from("b")]);
  let len = seq.as_slice().len();
  let last = seq.pop();
  (len, last)
}

fn generic_map_ops<M: MapLookup<str, Key = String, Value = u32>>(map: &mut M) -> (usize, bool) {
  map.reserve(2);
  let _ = map.insert(String::from("k"), 7);
  (map.len(), map.contains_key("k"))
}

fn generic_mapping_len<M: Mapping<Key = String, Value = u32>>(map: &mut M) -> usize {
  let _ = map.insert(String::from("m"), 1);
  map.len()
}

fn generic_set_ops<S: SetLookup<str, Member = String>>(set: &mut S) -> (usize, bool) {
  set.reserve(2);
  let _ = set.insert(String::from("m"));
  (set.len(), set.contains("m"))
}

fn generic_set_len<S: Set<Member = String>>(set: &mut S) -> usize {
  let _ = set.insert(String::from("s"));
  set.len()
}

#[test]
fn release_gate_0_1_2_option_family_and_generic_callers_compile_unchanged() {
  let mut c = Compat012::default();
  assert_eq!(c.tags(), None);
  assert_eq!(c.tags_ref(), None);
  assert_eq!(c.scores(), None);
  assert_eq!(c.flags(), None);
  assert_eq!(c.note(), None);
  assert_eq!(c.limit(), None);

  c.set_tags(vec![String::from("x")])
    .set_scores(HashMap::from([(String::from("a"), 1)]))
    .set_flags(BTreeSet::from([String::from("f")]))
    .set_note(String::from("hi"))
    .set_limit(42);
  assert_eq!(c.tags(), Some(&[String::from("x")][..]));
  assert_eq!(c.tags_ref().map(Vec::len), Some(1));
  c.tags_ref_mut().unwrap().push(String::from("y"));
  assert_eq!(c.tags_ref().map(Vec::len), Some(2));

  // `option` shape's `clear` still sets `None`.
  c.clear_tags().clear_scores().clear_flags();
  assert_eq!(c.tags(), None);
  assert_eq!(c.scores(), None);
  assert_eq!(c.flags(), None);

  let mut c = c
    .with_tags(vec![String::from("z")])
    .maybe_with_note(Some(String::from("ok")))
    .without_limit();
  assert_eq!(c.take_tags(), Some(vec![String::from("z")]));
  assert_eq!(c.tags(), None);
  assert_eq!(c.note(), Some("ok"));
  assert_eq!(c.limit(), None);

  // Generic helpers over 0.1.2 traits resolve unambiguously for both bare and `Option<C>`.
  let mut bare_v = Vec::new();
  assert_eq!(generic_seq_ops(&mut bare_v), (2, Some(String::from("b"))));
  let mut opt_v: Option<Vec<String>> = None;
  assert_eq!(generic_seq_ops(&mut opt_v), (2, Some(String::from("b"))));

  let mut bare_m = HashMap::new();
  assert_eq!(generic_map_ops(&mut bare_m), (1, true));
  assert_eq!(generic_mapping_len(&mut bare_m), 2);
  let mut opt_m: Option<HashMap<String, u32>> = None;
  assert_eq!(generic_map_ops(&mut opt_m), (1, true));
  assert_eq!(generic_mapping_len(&mut opt_m), 2);

  let mut bare_s = BTreeSet::new();
  assert_eq!(generic_set_ops(&mut bare_s), (1, true));
  assert_eq!(generic_set_len(&mut bare_s), 2);
  let mut opt_s: Option<BTreeSet<String>> = None;
  assert_eq!(generic_set_ops(&mut opt_s), (1, true));
  assert_eq!(generic_set_len(&mut opt_s), 2);

  // `OptionalSequence` / `OptionalMapping` / `OptionalSet` in scope do not disrupt `Option`.
  let mut raw: Option<Vec<String>> = Some(vec![String::from("ok")]);
  let owned_len: Option<usize> = raw.as_ref().map(Vec::len);
  assert_eq!(owned_len, Some(1));
  assert_eq!(OptionalSequence::or_empty(&raw), &[String::from("ok")]);
  assert!(OptionalMapping::is_none_or_empty(
    &Option::<BTreeMap<String, u32>>::None
  ));
  assert!(OptionalSet::is_none_or_empty(
    &Option::<HashSet<String>>::None
  ));
  let _taken = raw.take();
  assert!(raw.is_none());
}

// ---------------------------------------------------------------------------
// Full semantics across None, Some(empty), and Some(non-empty)
// ---------------------------------------------------------------------------

#[derive(View, Default)]
#[view(skip(get))]
pub struct FullOptionalCollections {
  #[view(
    seq(item = tag, len, is_empty, at, at_mut, contains, iter, iter_mut),
    clear,
    without,
    optional(seq(
      map_mut,
      map_each,
      as_deref_mut,
      or_insert_default,
      or_insert_with,
      replace,
      set_none
    ))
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
  scores: Option<BTreeMap<String, u32>>,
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
}

#[test]
fn optional_vec_three_state_semantics_across_every_row() {
  let empty: &[String] = &[];
  let mut s = FullOptionalCollections::default();

  // State 1: None
  assert!(s.tags.is_none());
  assert_eq!(s.tags_len(), 0);
  assert!(s.tags_is_empty());
  assert_eq!(s.tag_at(0), None);
  assert_eq!(s.tag_at_mut(0), None);
  assert!(!s.contains_tag(&String::from("a")));
  assert_eq!(s.tags_iter().count(), 0);
  assert_eq!(s.tags_iter_mut().count(), 0);
  assert_eq!(s.pop_tag(), None);
  s.tags_retain(|_| true).tags_truncate(0).clear_tags();
  assert!(s.tags.is_none(), "in-place edits and clear keep None");

  assert_eq!(s.tags_map(|v| v.len()), None);
  assert_eq!(s.tags_map_or(99, |v| v.len()), 99);
  assert_eq!(s.tags_map_or_else(|| 77, |v| v.len()), 77);
  assert!(!s.tags_is_some_and(|v| v.is_empty()));
  assert!(s.tags_is_none_or(|v| !v.is_empty()));
  assert_eq!(s.tags_map_mut(|v| v.len()), None);
  s.tags_map_each(|x| x.push('!'));
  let mapped: Option<Vec<usize>> = s.tags_map_into(|x| x.len());
  assert_eq!(mapped, None);
  assert_eq!(s.tags_or_empty(), empty);
  assert_eq!(s.tags_as_deref(), None);
  assert_eq!(s.tags_as_deref_mut(), None);
  assert!(s.tags_is_none_or_empty());
  assert!(
    s.tags.is_none(),
    "None combinators and reads create nothing"
  );

  // Materialize Some(empty) via or_insert_default
  assert!(s.tags_or_insert_default().is_empty());

  // State 2: Some(empty)
  assert_eq!(s.tags, Some(Vec::new()));
  assert_eq!(s.tags_len(), 0);
  assert!(s.tags_is_empty());
  assert_eq!(s.tags_map(|v| v.len()), Some(0));
  assert_eq!(s.tags_map_or(99, |v| v.len()), 0);
  assert_eq!(s.tags_map_or_else(|| 77, |v| v.len()), 0);
  assert!(s.tags_is_some_and(|v| v.is_empty()));
  assert!(s.tags_is_none_or(|v| v.is_empty()));
  assert!(!s.tags_is_none_or(|v| !v.is_empty()));
  assert_eq!(s.tags_map_mut(|v| v.len()), Some(0));
  let mapped_empty: Option<Vec<usize>> = s.tags_map_into(|x| x.len());
  assert_eq!(mapped_empty, Some(Vec::new()));
  assert_eq!(s.tags_or_empty(), empty);
  assert_eq!(s.tags_as_deref(), Some(empty));
  assert_eq!(s.tags_as_deref_mut().map(|sl| sl.len()), Some(0));
  assert!(s.tags_is_none_or_empty());

  // State 3: Some(non-empty) via push/insert/extend/with
  s.push_tag(String::from("b"))
    .insert_tag(0, String::from("a"))
    .tags_extend([String::from("c")]);
  assert_eq!(s.tags_len(), 3);
  assert!(!s.tags_is_empty());
  assert!(!s.tags_is_none_or_empty());
  assert_eq!(s.tag_at(1).map(String::as_str), Some("b"));
  s.tag_at_mut(1).unwrap().push('1');
  assert!(s.contains_tag(&String::from("b1")));
  s.tags_map_each(|item| item.make_ascii_uppercase());
  let borrowed: Option<Vec<&str>> = s.tags_map_into(|item| item.as_str());
  assert_eq!(borrowed, Some(vec!["A", "B1", "C"]));
  assert_eq!(s.remove_tag(1), "B1");
  assert_eq!(s.pop_tag(), Some(String::from("C")));
  s.tags_retain(|item| item == "A");
  assert_eq!(s.tags_as_deref().map(|sl| sl.len()), Some(1));

  // clear keeps Some(empty); take and set_none leave None
  s.clear_tags();
  assert_eq!(s.tags, Some(Vec::new()));
  let prev = s.tags_replace(vec![String::from("x")]);
  assert_eq!(prev, Some(Vec::new()));
  assert_eq!(s.take_tags(), Some(vec![String::from("x")]));
  assert!(s.tags.is_none());

  let mut s = s.with_tag(String::from("w"));
  assert_eq!(s.tags_len(), 1);
  s = s.without_tags();
  assert_eq!(s.tags, Some(Vec::new()));
  s.tags_set_none();
  assert!(s.tags.is_none());
  s.tags_or_insert_with(|| vec![String::from("init")]);
  assert_eq!(s.tags_len(), 1);
}

#[test]
fn optional_map_three_state_semantics_across_every_row() {
  let mut s = FullOptionalCollections::default();

  // State 1: None
  assert!(s.scores.is_none());
  assert_eq!(s.scores_len(), 0);
  assert!(s.scores_is_empty());
  assert_eq!(s.get_score("a"), None);
  assert_eq!(s.get_score_mut("a"), None);
  assert!(!s.contains_score("a"));
  assert_eq!(s.remove_score("a"), None);
  s.scores_retain(|_, _| true).clear_scores();
  assert!(s.scores.is_none());

  assert_eq!(s.scores_map(|m| m.len()), None);
  assert_eq!(s.scores_map_or(5, |m| m.len()), 5);
  assert_eq!(s.scores_map_or_else(|| 6, |m| m.len()), 6);
  assert!(!s.scores_is_some_and(|m| m.is_empty()));
  assert!(s.scores_is_none_or(|m| !m.is_empty()));
  assert_eq!(s.scores_map_mut(|m| m.len()), None);
  s.scores_map_each(|_, v| *v += 1);
  let mapped: Option<Vec<(String, u32)>> = s.scores_map_into(|k, v| (k.clone(), *v));
  assert_eq!(mapped, None);
  assert_eq!(s.scores_as_deref(), None);
  assert_eq!(s.scores_as_deref_mut(), None);
  assert!(s.scores_is_none_or_empty());
  assert!(s.scores.is_none());

  // State 2: Some(empty)
  s.scores_or_insert_default();
  assert_eq!(s.scores, Some(BTreeMap::new()));
  assert_eq!(s.scores_map(|m| m.len()), Some(0));
  assert!(s.scores_is_some_and(|m| m.is_empty()));
  assert!(s.scores_is_none_or_empty());
  let mapped_empty: Option<Vec<(String, u32)>> = s.scores_map_into(|k, v| (k.clone(), *v));
  assert_eq!(mapped_empty, Some(Vec::new()));

  // State 3: Some(non-empty)
  assert_eq!(s.insert_score(String::from("a"), 2), None);
  s.scores_extend([(String::from("b"), 4)]);
  assert_eq!(s.scores_len(), 2);
  assert!(!s.scores_is_none_or_empty());
  *s.get_score_mut("a").unwrap() += 1;
  s.scores_map_each(|_, v| *v *= 10);
  let pairs: Option<Vec<(&str, u32)>> = s.scores_map_into(|k, v| (k.as_str(), *v));
  assert_eq!(pairs, Some(vec![("a", 30), ("b", 40)]));
  assert_eq!(s.remove_score("b"), Some(40));
  s.clear_scores();
  assert_eq!(s.scores, Some(BTreeMap::new()));
  assert_eq!(
    s.scores_replace(BTreeMap::from([(String::from("z"), 9)])),
    Some(BTreeMap::new())
  );
  assert_eq!(
    s.take_scores(),
    Some(BTreeMap::from([(String::from("z"), 9)]))
  );
  assert!(s.scores.is_none());

  let mut s = s.with_score(String::from("w"), 1);
  assert_eq!(s.scores_len(), 1);
  s = s.without_scores();
  assert_eq!(s.scores, Some(BTreeMap::new()));
  s.scores_set_none();
  assert!(s.scores.is_none());
  s.scores_or_insert_with(|| BTreeMap::from([(String::from("k"), 8)]));
  assert_eq!(s.get_score("k"), Some(&8));
}

#[test]
fn optional_members_three_state_semantics_across_every_row() {
  let mut s = FullOptionalCollections::default();

  // State 1: None
  assert!(s.flags.is_none());
  assert_eq!(s.flags_len(), 0);
  assert!(s.flags_is_empty());
  assert!(!s.contains_flag("a"));
  assert!(!s.remove_flag("a"));
  s.flags_retain(|_| true).clear_flags();
  assert!(s.flags.is_none());

  assert_eq!(s.flags_map(|set| set.len()), None);
  assert_eq!(s.flags_map_or(5, |set| set.len()), 5);
  assert_eq!(s.flags_map_or_else(|| 6, |set| set.len()), 6);
  assert!(!s.flags_is_some_and(|set| set.is_empty()));
  assert!(s.flags_is_none_or(|set| !set.is_empty()));
  assert_eq!(s.flags_map_mut(|set| set.len()), None);
  let mapped: Option<Vec<usize>> = s.flags_map_into(|m| m.len());
  assert_eq!(mapped, None);
  assert_eq!(s.flags_as_deref(), None);
  assert_eq!(s.flags_as_deref_mut(), None);
  assert!(s.flags_is_none_or_empty());
  assert!(s.flags.is_none());

  // State 2: Some(empty)
  s.flags_or_insert_default();
  assert_eq!(s.flags, Some(BTreeSet::new()));
  assert_eq!(s.flags_map(|set| set.len()), Some(0));
  assert!(s.flags_is_some_and(|set| set.is_empty()));
  assert!(s.flags_is_none_or_empty());
  let mapped_empty: Option<Vec<usize>> = s.flags_map_into(|m| m.len());
  assert_eq!(mapped_empty, Some(Vec::new()));

  // State 3: Some(non-empty)
  assert!(s.insert_flag(String::from("a")));
  s.flags_extend([String::from("bb")]);
  assert_eq!(s.flags_len(), 2);
  assert!(!s.flags_is_none_or_empty());
  let borrowed: Option<Vec<&str>> = s.flags_map_into(|m| m.as_str());
  assert_eq!(borrowed, Some(vec!["a", "bb"]));
  assert!(s.remove_flag("bb"));
  s.clear_flags();
  assert_eq!(s.flags, Some(BTreeSet::new()));
  assert_eq!(
    s.flags_replace(BTreeSet::from([String::from("z")])),
    Some(BTreeSet::new())
  );
  assert_eq!(s.take_flags(), Some(BTreeSet::from([String::from("z")])));
  assert!(s.flags.is_none());

  let mut s = s.with_flag(String::from("w"));
  assert_eq!(s.flags_len(), 1);
  s = s.without_flags();
  assert_eq!(s.flags, Some(BTreeSet::new()));
  s.flags_set_none();
  assert!(s.flags.is_none());
  s.flags_or_insert_with(|| BTreeSet::from([String::from("k")]));
  assert!(s.contains_flag("k"));
}

// ---------------------------------------------------------------------------
// Generic bounds: higher-ranked iterators, equated collections, and `?Sized`
// ---------------------------------------------------------------------------

#[derive(View)]
pub struct HigherRankedSetHolder<G>
where
  G: OptionalSet,
  for<'a> &'a G::Collection: IntoIterator<Item = &'a OptionalMember<G>>,
{
  #[view(skip(get), optional(set))]
  data: G,
}

#[derive(View)]
pub struct HigherRankedMapHolder<G>
where
  G: OptionalMapping,
  for<'a> &'a G::Collection: IntoIterator<Item = (&'a OptionalKey<G>, &'a OptionalValue<G>)>,
{
  #[view(skip(get), optional(map))]
  data: G,
}

fn count_hr_set<G>(holder: &HigherRankedSetHolder<G>) -> Option<usize>
where
  G: OptionalSet,
  for<'a> &'a G::Collection: IntoIterator<Item = &'a OptionalMember<G>>,
{
  holder
    .data_map_into::<Vec<()>, _, _>(|_| ())
    .map(|items| items.len())
}

fn count_hr_map<G>(holder: &HigherRankedMapHolder<G>) -> Option<usize>
where
  G: OptionalMapping,
  for<'a> &'a G::Collection: IntoIterator<Item = (&'a OptionalKey<G>, &'a OptionalValue<G>)>,
{
  holder
    .data_map_into::<Vec<()>, _, _>(|_, _| ())
    .map(|items| items.len())
}

#[derive(View)]
pub struct EquatedSeqBatch<T, G: OptionalSequence<Collection = T>> {
  #[view(
    skip(get),
    optional(seq(
      map_mut,
      map_each,
      as_deref_mut,
      or_insert_default,
      or_insert_with,
      replace,
      set_none
    ))
  )]
  data: G,
  #[view(skip)]
  _marker: core::marker::PhantomData<*const T>,
}

#[derive(View)]
pub struct EquatedMapBatch<T, G: OptionalMapping<Collection = T>> {
  #[view(
    skip(get),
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
  data: G,
  #[view(skip)]
  _marker: core::marker::PhantomData<*const T>,
}

#[derive(View)]
pub struct EquatedSetBatch<T, G: OptionalSet<Collection = T>> {
  #[view(
    skip(get),
    optional(set(
      map_mut,
      as_deref_mut,
      or_insert_default,
      or_insert_with,
      replace,
      set_none
    ))
  )]
  data: G,
  #[view(skip)]
  _marker: core::marker::PhantomData<*const T>,
}

#[derive(View)]
pub struct EquatedDefaultSeqBatch<T: Default, G: OptionalSequence<Collection = T>> {
  #[view(skip(get), optional(seq(or_insert_default)))]
  data: G,
  #[view(skip)]
  _marker: core::marker::PhantomData<*const T>,
}

fn insert_default_equated<T: Default, G: OptionalSequence<Collection = T>>(
  batch: &mut EquatedDefaultSeqBatch<T, G>,
) -> &mut T {
  batch.data_or_insert_default()
}

#[derive(View)]
pub struct UnsizedSeqItemHolder<T: ?Sized, G: OptionalSequence<Item = T>> {
  #[view(
    skip(get),
    optional(seq(
      map_mut,
      map_each,
      as_deref_mut,
      or_insert_default,
      or_insert_with,
      replace,
      set_none
    ))
  )]
  data: G,
  #[view(skip)]
  _marker: core::marker::PhantomData<*const T>,
}

#[derive(View)]
pub struct UnsizedSeqColHolder<C: ?Sized, G: OptionalSequence<Collection = C>> {
  #[view(
    skip(get),
    optional(seq(
      map_mut,
      map_each,
      as_deref_mut,
      or_insert_default,
      or_insert_with,
      replace,
      set_none
    ))
  )]
  data: G,
  #[view(skip)]
  _marker: core::marker::PhantomData<*const C>,
}

#[derive(View)]
pub struct UnsizedMapHolder<
  C: ?Sized,
  K: ?Sized,
  V: ?Sized,
  G: OptionalMapping<Collection = C, Key = K, Value = V>,
> {
  #[view(
    skip(get),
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
  data: G,
  #[view(skip)]
  _marker: core::marker::PhantomData<(*const C, *const K, *const V)>,
}

#[derive(View)]
pub struct UnsizedSetHolder<C: ?Sized, M: ?Sized, G: OptionalSet<Collection = C, Member = M>> {
  #[view(
    skip(get),
    optional(set(
      map_mut,
      as_deref_mut,
      or_insert_default,
      or_insert_with,
      replace,
      set_none
    ))
  )]
  data: G,
  #[view(skip)]
  _marker: core::marker::PhantomData<(*const C, *const M)>,
}

#[test]
fn generic_higher_ranked_equated_and_unsized_optional_collections_compile_and_run() {
  let hr_set = HigherRankedSetHolder {
    data: Some(BTreeSet::from([String::from("a"), String::from("b")])),
  };
  assert_eq!(count_hr_set(&hr_set), Some(2));
  let hr_set_none = HigherRankedSetHolder::<Option<BTreeSet<String>>> { data: None };
  assert_eq!(count_hr_set(&hr_set_none), None);

  let hr_map = HigherRankedMapHolder {
    data: Some(BTreeMap::from([(String::from("k"), 1u32)])),
  };
  assert_eq!(count_hr_map(&hr_map), Some(1));

  let mut eq_seq: EquatedSeqBatch<Vec<u32>, Option<Vec<u32>>> = EquatedSeqBatch {
    data: Some(vec![1, 2]),
    _marker: core::marker::PhantomData,
  };
  eq_seq.data_map_each(|x| *x *= 2);
  let doubled: Option<Vec<u32>> = eq_seq.data_map_into(|x| *x + 1);
  assert_eq!(doubled, Some(vec![3, 5]));
  assert_eq!(eq_seq.data_or_empty(), &[2, 4]);

  let mut eq_map: EquatedMapBatch<BTreeMap<String, u32>, Option<BTreeMap<String, u32>>> =
    EquatedMapBatch {
      data: Some(BTreeMap::from([(String::from("x"), 5)])),
      _marker: core::marker::PhantomData,
    };
  eq_map.data_map_each(|_, v| *v += 1);
  let pairs: Option<Vec<(&str, u32)>> = eq_map.data_map_into(|k, v| (k.as_str(), *v));
  assert_eq!(pairs, Some(vec![("x", 6)]));

  let mut eq_set: EquatedSetBatch<BTreeSet<String>, Option<BTreeSet<String>>> = EquatedSetBatch {
    data: Some(BTreeSet::from([String::from("m")])),
    _marker: core::marker::PhantomData,
  };
  let lens: Option<Vec<usize>> = eq_set.data_map_into(|m| m.len());
  assert_eq!(lens, Some(vec![1]));
  eq_set.data_set_none();
  assert!(eq_set.data_is_none_or_empty());

  let mut eq_def: EquatedDefaultSeqBatch<Vec<u8>, Option<Vec<u8>>> = EquatedDefaultSeqBatch {
    data: None,
    _marker: core::marker::PhantomData,
  };
  insert_default_equated(&mut eq_def).push(7);
  assert_eq!(eq_def.data_or_empty(), &[7]);

  let mut us_item: UnsizedSeqItemHolder<u8, Option<Vec<u8>>> = UnsizedSeqItemHolder {
    data: Some(vec![3]),
    _marker: core::marker::PhantomData,
  };
  assert_eq!(us_item.data_or_empty(), &[3]);
  assert_eq!(us_item.data_as_deref(), Some(&[3u8][..]));
  assert_eq!(us_item.data_as_deref_mut(), Some(&mut [3u8][..]));
  assert!(!check_unsized_seq_generic(&us_item));

  let mut us_col: UnsizedSeqColHolder<Vec<u8>, Option<Vec<u8>>> = UnsizedSeqColHolder {
    data: None,
    _marker: core::marker::PhantomData,
  };
  us_col.data_or_insert_with(|| vec![9]);
  assert_eq!(us_col.data_replace(vec![4]), Some(vec![9]));
  assert_eq!(us_col.data_or_empty(), &[4]);

  type StrU32Map = BTreeMap<String, u32>;
  let mut us_map: UnsizedMapHolder<StrU32Map, String, u32, Option<StrU32Map>> = UnsizedMapHolder {
    data: None,
    _marker: core::marker::PhantomData,
  };
  us_map.data_or_insert_default().insert(String::from("a"), 1);
  let entries: Option<Vec<(&str, u32)>> = us_map.data_map_into(|k, v| (k.as_str(), *v));
  assert_eq!(entries, Some(vec![("a", 1)]));

  let mut us_set: UnsizedSetHolder<BTreeSet<String>, String, Option<BTreeSet<String>>> =
    UnsizedSetHolder {
      data: None,
      _marker: core::marker::PhantomData,
    };
  us_set.data_or_insert_default().insert(String::from("z"));
  let members: Option<Vec<&str>> = us_set.data_map_into(|m| m.as_str());
  assert_eq!(members, Some(vec!["z"]));

  // Unsized element call sites (`M: ?Sized`, `K: ?Sized`, `V: ?Sized`) on `Option<C>`.
  assert_eq!(call_unsized_member_set(&hr_set), Some(vec![1, 1]));
  assert_eq!(call_unsized_kv_map(&hr_map), Some(vec![1]));

  // Higher-ranked enclosing `Optional*` bounds on associated field types.
  let mut hr_provider = HrProviderHolder::<'_, ConcreteProvider> {
    tags: Some(vec![String::from("alpha")]),
    scores: Some(BTreeMap::from([(String::from("k"), 3)])),
    flags: Some(BTreeSet::from([String::from("f")])),
  };
  assert!(!check_hr_provider(&hr_provider));
  assert_eq!(hr_provider.tags_or_empty(), &[String::from("alpha")]);
  hr_provider.tags_map_each(|s| s.make_ascii_uppercase());
  assert_eq!(hr_provider.tags_or_empty(), &[String::from("ALPHA")]);
  hr_provider.scores_set_none();
  assert!(hr_provider.scores_is_none_or_empty());
  hr_provider.flags_set_none();
  assert!(hr_provider.flags_is_none_or_empty());

  // Concrete field aliases equated to `?Sized` item parameters.
  let mut alias_item = AliasItemPanel::<String> {
    tags: Some(vec![String::from("hi")]),
    _marker: core::marker::PhantomData,
  };
  assert_eq!(alias_item.tags_or_empty(), &[String::from("hi")]);
  assert_eq!(alias_item.tags_as_deref(), Some(&[String::from("hi")][..]));
  alias_item.tags_set_none();
  assert!(alias_item.tags_is_none_or_empty());

  let mut alias_col = AliasColPanel::<Vec<String>> {
    tags: None,
    _marker: core::marker::PhantomData,
  };
  insert_alias_col_default(&mut alias_col).push(String::from("ok"));
  assert_eq!(
    alias_col.tags_replace(vec![String::from("next")]),
    Some(vec![String::from("ok")])
  );

  type StrMap = BTreeMap<String, u32>;
  type StrSet = BTreeSet<String>;
  let mut alias_ms = AliasMapSetColPanel::<StrMap, StrSet> {
    scores: None,
    flags: None,
    _marker: core::marker::PhantomData,
  };
  alias_ms
    .scores_or_insert_default()
    .insert(String::from("a"), 2);
  alias_ms.flags_or_insert_default().insert(String::from("b"));
  assert!(!alias_ms.scores_is_none_or_empty());
  assert!(!alias_ms.flags_is_none_or_empty());

  let mut alias_elems = AliasMapSetElemPanel::<String, u32, String> {
    scores: Some(BTreeMap::from([(String::from("x"), 4)])),
    flags: Some(BTreeSet::from([String::from("y")])),
    _marker: core::marker::PhantomData,
  };
  alias_elems.scores_map_each(|_, v| *v += 1);
  let pairs: Option<Vec<(&str, u32)>> = alias_elems.scores_map_into(|k, v| (k.as_str(), *v));
  assert_eq!(pairs, Some(vec![("x", 5)]));
  let flag_lens: Option<Vec<usize>> = alias_elems.flags_map_into(|m| m.len());
  assert_eq!(flag_lens, Some(vec![1]));
}

fn check_unsized_seq_generic<T: ?Sized, G: OptionalSequence<Item = T>>(
  holder: &UnsizedSeqItemHolder<T, G>,
) -> bool {
  holder.data_is_none_or_empty()
}

fn call_unsized_member_set<C, M>(holder: &HigherRankedSetHolder<Option<C>>) -> Option<Vec<usize>>
where
  C: Set<Member = M>,
  M: ?Sized,
  for<'a> &'a C: IntoIterator<Item = &'a M>,
{
  holder.data_map_into(|_| 1)
}

fn call_unsized_kv_map<C, K, V>(holder: &HigherRankedMapHolder<Option<C>>) -> Option<Vec<usize>>
where
  C: Mapping<Key = K, Value = V>,
  K: ?Sized,
  V: ?Sized,
  for<'a> &'a C: IntoIterator<Item = (&'a K, &'a V)>,
{
  holder.data_map_into(|_, _| 1)
}

pub trait FieldProvider {
  type SeqField<'a>;
  type MapField<'a>;
  type SetField<'a>;
}

pub struct ConcreteProvider;

impl FieldProvider for ConcreteProvider {
  type SeqField<'a> = Option<Vec<String>>;
  type MapField<'a> = Option<BTreeMap<String, u32>>;
  type SetField<'a> = Option<BTreeSet<String>>;
}

#[derive(View)]
pub struct HrProviderHolder<'s, P: FieldProvider>
where
  for<'b> P::SeqField<'b>: OptionalSequence,
  for<'b> P::MapField<'b>: OptionalMapping,
  for<'b> P::SetField<'b>: OptionalSet,
{
  #[view(
    skip(get),
    optional(seq(
      map_mut,
      map_each,
      as_deref_mut,
      or_insert_default,
      or_insert_with,
      replace,
      set_none
    ))
  )]
  tags: P::SeqField<'s>,
  #[view(
    skip(get),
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
  scores: P::MapField<'s>,
  #[view(
    skip(get),
    optional(set(
      map_mut,
      as_deref_mut,
      or_insert_default,
      or_insert_with,
      replace,
      set_none
    ))
  )]
  flags: P::SetField<'s>,
}

fn check_hr_provider<P: FieldProvider>(holder: &HrProviderHolder<'_, P>) -> bool
where
  for<'b> P::SeqField<'b>: OptionalSequence,
  for<'b> P::MapField<'b>: OptionalMapping,
  for<'b> P::SetField<'b>: OptionalSet,
{
  let _ = holder.tags_or_empty();
  let _ = holder.tags_as_deref();
  let _ = holder.tags_map(|_| ());
  let _: Option<Vec<()>> = holder.tags_map_into(|_| ());
  let _ = holder.scores_as_deref();
  let _ = holder.scores_map(|_| ());
  let _ = holder.flags_as_deref();
  let _ = holder.flags_map(|_| ());
  holder.tags_is_none_or_empty()
    && holder.scores_is_none_or_empty()
    && holder.flags_is_none_or_empty()
}

pub type AliasTags = Option<Vec<String>>;
pub type AliasScores = Option<BTreeMap<String, u32>>;
pub type AliasFlags = Option<BTreeSet<String>>;

#[derive(View)]
pub struct AliasItemPanel<T: ?Sized>
where
  AliasTags: OptionalSequence<Item = T>,
{
  #[view(
    skip(get),
    optional(seq(
      map_mut,
      map_each,
      as_deref_mut,
      or_insert_default,
      or_insert_with,
      replace,
      set_none
    ))
  )]
  tags: AliasTags,
  #[view(skip)]
  _marker: core::marker::PhantomData<*const T>,
}

#[derive(View)]
pub struct AliasColPanel<T: ?Sized>
where
  AliasTags: OptionalSequence<Collection = T>,
{
  #[view(
    skip(get),
    optional(seq(
      map_mut,
      map_each,
      as_deref_mut,
      or_insert_default,
      or_insert_with,
      replace,
      set_none
    ))
  )]
  tags: AliasTags,
  #[view(skip)]
  _marker: core::marker::PhantomData<*const T>,
}

fn insert_alias_col_default<T: Default>(panel: &mut AliasColPanel<T>) -> &mut T
where
  AliasTags: OptionalSequence<Collection = T>,
{
  panel.tags_or_insert_default()
}

#[derive(View)]
pub struct AliasMapSetColPanel<M: ?Sized, S: ?Sized>
where
  AliasScores: OptionalMapping<Collection = M>,
  AliasFlags: OptionalSet<Collection = S>,
{
  #[view(
    skip(get),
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
  scores: AliasScores,
  #[view(
    skip(get),
    optional(set(
      map_mut,
      as_deref_mut,
      or_insert_default,
      or_insert_with,
      replace,
      set_none
    ))
  )]
  flags: AliasFlags,
  #[view(skip)]
  _marker: core::marker::PhantomData<(*const M, *const S)>,
}

#[derive(View)]
pub struct AliasMapSetElemPanel<K: ?Sized, V: ?Sized, M: ?Sized>
where
  AliasScores: OptionalMapping<Key = K, Value = V>,
  AliasFlags: OptionalSet<Member = M>,
{
  #[view(
    skip(get),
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
  scores: AliasScores,
  #[view(
    skip(get),
    optional(set(
      map_mut,
      as_deref_mut,
      or_insert_default,
      or_insert_with,
      replace,
      set_none
    ))
  )]
  flags: AliasFlags,
  #[view(skip)]
  _marker: core::marker::PhantomData<(*const K, *const V, *const M)>,
}

#[derive(View)]
pub struct AliasDerefItemPanel<T: core::ops::Deref>
where
  AliasTags: OptionalSequence<Item = T::Target>,
{
  #[view(
    skip(get),
    optional(seq(
      map_mut,
      map_each,
      as_deref_mut,
      or_insert_default,
      or_insert_with,
      replace,
      set_none
    ))
  )]
  tags: AliasTags,
  #[view(skip)]
  _marker: core::marker::PhantomData<T>,
}

#[derive(View)]
pub struct AliasDerefColPanel<T: core::ops::Deref, M: core::ops::Deref, S: core::ops::Deref>
where
  AliasTags: OptionalSequence<Collection = T::Target>,
  AliasScores: OptionalMapping<Collection = M::Target>,
  AliasFlags: OptionalSet<Collection = S::Target>,
{
  #[view(
    skip(get),
    optional(seq(
      map_mut,
      map_each,
      as_deref_mut,
      or_insert_default,
      or_insert_with,
      replace,
      set_none
    ))
  )]
  tags: AliasTags,
  #[view(
    skip(get),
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
  scores: AliasScores,
  #[view(
    skip(get),
    optional(set(
      map_mut,
      as_deref_mut,
      or_insert_default,
      or_insert_with,
      replace,
      set_none
    ))
  )]
  flags: AliasFlags,
  #[view(skip)]
  _marker: core::marker::PhantomData<(T, M, S)>,
}

pub type StrLenFn = fn(&str) -> usize;

#[derive(View)]
pub struct GenericConcreteCallbackPanel<T> {
  #[view(
    skip(get),
    optional(seq(
      map_mut,
      map_each,
      as_deref_mut,
      or_insert_default,
      or_insert_with,
      replace,
      set_none
    ))
  )]
  handlers: Option<Vec<StrLenFn>>,
  #[view(skip)]
  _marker: core::marker::PhantomData<T>,
}

#[test]
fn concrete_aliases_with_deref_target_projections_and_callbacks_compile_and_run() {
  let mut item_panel = AliasDerefItemPanel::<Box<String>> {
    tags: Some(vec![String::from("one")]),
    _marker: core::marker::PhantomData,
  };
  assert_eq!(item_panel.tags_or_empty(), &[String::from("one")]);
  assert_eq!(item_panel.tags_as_deref(), Some(&[String::from("one")][..]));
  assert_eq!(
    item_panel.tags_as_deref_mut(),
    Some(&mut [String::from("one")][..])
  );

  type BoxVec = Box<Vec<String>>;
  type BoxMap = Box<BTreeMap<String, u32>>;
  type BoxSet = Box<BTreeSet<String>>;
  let mut col_panel = AliasDerefColPanel::<BoxVec, BoxMap, BoxSet> {
    tags: None,
    scores: None,
    flags: None,
    _marker: core::marker::PhantomData,
  };
  col_panel.tags_or_insert_with(|| vec![String::from("a")]);
  assert_eq!(
    col_panel.tags_replace(vec![String::from("b")]),
    Some(vec![String::from("a")])
  );
  col_panel.scores_or_insert_with(|| BTreeMap::from([(String::from("k"), 1)]));
  assert_eq!(
    col_panel.scores_replace(BTreeMap::from([(String::from("k"), 2)])),
    Some(BTreeMap::from([(String::from("k"), 1)]))
  );
  col_panel.flags_or_insert_with(|| BTreeSet::from([String::from("f")]));
  assert_eq!(
    col_panel.flags_replace(BTreeSet::from([String::from("g")])),
    Some(BTreeSet::from([String::from("f")]))
  );

  let mut cb_panel = GenericConcreteCallbackPanel::<u8> {
    handlers: Some(vec![str::len]),
    _marker: core::marker::PhantomData,
  };
  assert_eq!(cb_panel.handlers_or_empty().len(), 1);
  assert_eq!(cb_panel.handlers_or_empty()[0]("hello"), 5);
  cb_panel.handlers_set_none();
  assert!(cb_panel.handlers_is_none_or_empty());
}

#[derive(Debug, PartialEq, Eq)]
struct PreseededSeq {
  items: Vec<u32>,
  cap: usize,
}

impl Default for PreseededSeq {
  fn default() -> Self {
    Self {
      items: vec![7],
      cap: 4,
    }
  }
}

impl Sequence for PreseededSeq {
  type Item = u32;

  fn as_slice(&self) -> &[u32] {
    &self.items
  }

  fn as_mut_slice(&mut self) -> &mut [u32] {
    &mut self.items
  }

  fn push(&mut self, item: u32) {
    self.items.push(item);
  }

  fn insert(&mut self, index: usize, item: u32) {
    self.items.insert(index, item);
  }

  fn remove(&mut self, index: usize) -> u32 {
    self.items.remove(index)
  }

  fn pop(&mut self) -> Option<u32> {
    self.items.pop()
  }

  fn retain<P: FnMut(&u32) -> bool>(&mut self, pred: P) {
    self.items.retain(pred);
  }

  fn truncate(&mut self, len: usize) {
    self.items.truncate(len);
  }

  fn remaining_capacity(&self) -> Option<usize> {
    Some(self.cap.saturating_sub(self.items.len()))
  }
}

#[derive(Debug, PartialEq, Eq)]
struct PreseededMap(BTreeMap<u32, u32>);

impl Default for PreseededMap {
  fn default() -> Self {
    Self(BTreeMap::from([(7, 42), (99, 1)]))
  }
}

impl Mapping for PreseededMap {
  type Key = u32;
  type Value = u32;

  fn len(&self) -> usize {
    self.0.len()
  }

  fn insert(&mut self, key: u32, value: u32) -> Option<u32> {
    self.0.insert(key, value)
  }

  fn retain<P: FnMut(&u32, &mut u32) -> bool>(&mut self, pred: P) {
    self.0.retain(pred);
  }

  fn clear(&mut self) {
    self.0.clear();
  }
}

impl MapLookup<u32> for PreseededMap {
  fn get(&self, key: &u32) -> Option<&u32> {
    self.0.get(key)
  }

  fn get_mut(&mut self, key: &u32) -> Option<&mut u32> {
    self.0.get_mut(key)
  }

  fn contains_key(&self, key: &u32) -> bool {
    self.0.contains_key(key)
  }

  fn remove(&mut self, key: &u32) -> Option<u32> {
    self.0.remove(key)
  }
}

#[derive(Debug, PartialEq, Eq)]
struct PreseededSet(BTreeSet<u32>);

impl Default for PreseededSet {
  fn default() -> Self {
    Self(BTreeSet::from([7, 99]))
  }
}

impl Set for PreseededSet {
  type Member = u32;

  fn len(&self) -> usize {
    self.0.len()
  }

  fn insert(&mut self, member: u32) -> bool {
    self.0.insert(member)
  }

  fn retain<P: FnMut(&u32) -> bool>(&mut self, pred: P) {
    self.0.retain(pred);
  }

  fn clear(&mut self) {
    self.0.clear();
  }
}

impl SetLookup<u32> for PreseededSet {
  fn contains(&self, member: &u32) -> bool {
    self.0.contains(member)
  }

  fn remove(&mut self, member: &u32) -> bool {
    self.0.remove(member)
  }
}

#[test]
fn non_empty_default_collections_initialize_logically_empty() {
  // Sequence: `None` has empty capacity baseline, rejects index 1 without mutating `None`,
  // and `extend_from(empty)` / `push` never leak default elements.
  let mut seq: Option<PreseededSeq> = None;
  assert_eq!(Sequence::remaining_capacity(&seq), Some(4));
  Sequence::extend_from(&mut seq, core::iter::empty());
  assert!(seq.is_some());
  assert_eq!(Sequence::as_slice(&seq), &[]);

  let mut seq_oob: Option<PreseededSeq> = None;
  let oob = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
    Sequence::insert(&mut seq_oob, 1, 9);
  }));
  assert!(oob.is_err());
  assert!(seq_oob.is_none());
  Sequence::push(&mut seq_oob, 9);
  assert_eq!(Sequence::as_slice(&seq_oob), &[9]);

  // Explicit `OptionalSequence::or_insert_default` preserves `Default::default()`.
  let mut seq_def: Option<PreseededSeq> = None;
  assert_eq!(
    OptionalSequence::or_insert_default(&mut seq_def).items,
    vec![7]
  );

  // Mapping: `insert` and `extend_from` on `None` never observe default entries.
  let mut map: Option<PreseededMap> = None;
  assert_eq!(Mapping::len(&map), 0);
  assert_eq!(MapLookup::get(&map, &7), None);
  assert_eq!(Mapping::insert(&mut map, 7, 1), None);
  assert_eq!(Mapping::len(&map), 1);
  assert_eq!(MapLookup::get(&map, &7), Some(&1));
  assert_eq!(MapLookup::get(&map, &99), None);

  let mut map_ext: Option<PreseededMap> = None;
  Mapping::extend_from(&mut map_ext, core::iter::empty());
  assert!(map_ext.is_some());
  assert_eq!(Mapping::len(&map_ext), 0);

  let mut map_def: Option<PreseededMap> = None;
  assert_eq!(
    OptionalMapping::or_insert_default(&mut map_def).0.get(&7),
    Some(&42)
  );

  // Set: `insert` and `extend_from` on `None` never observe default members.
  let mut set: Option<PreseededSet> = None;
  assert_eq!(Set::len(&set), 0);
  assert!(Set::insert(&mut set, 7));
  assert_eq!(Set::len(&set), 1);
  assert!(SetLookup::contains(&set, &7));
  assert!(!SetLookup::contains(&set, &99));

  let mut set_ext: Option<PreseededSet> = None;
  Set::extend_from(&mut set_ext, core::iter::empty());
  assert!(set_ext.is_some());
  assert_eq!(Set::len(&set_ext), 0);

  let mut set_def: Option<PreseededSet> = None;
  assert!(OptionalSet::or_insert_default(&mut set_def).0.contains(&7));
}

mod msrv_wildcard_copy_option_resolution {
  use vitrina::*;

  #[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
  struct CopySet([u64; 4], usize);

  impl Set for CopySet {
    type Member = u64;

    fn len(&self) -> usize {
      self.1
    }

    fn insert(&mut self, member: u64) -> bool {
      if self.0[..self.1].contains(&member) {
        return false;
      }
      self.0[self.1] = member;
      self.1 += 1;
      true
    }

    fn retain<P: FnMut(&u64) -> bool>(&mut self, mut pred: P) {
      let mut write = 0;
      let mut read = 0;
      while read < self.1 {
        if pred(&self.0[read]) {
          self.0[write] = self.0[read];
          write += 1;
        }
        read += 1;
      }
      self.1 = write;
    }

    fn clear(&mut self) {
      self.1 = 0;
    }
  }

  #[test]
  fn wildcard_import_preserves_inherent_option_resolution_on_ref_copy_collection() {
    let opt = Some(CopySet([1, 0, 0, 0], 1));
    let xs: &Option<CopySet> = &opt;
    assert_eq!(
      xs.map(|v| core::mem::size_of_val(&v)),
      Some(core::mem::size_of::<CopySet>())
    );
    assert_eq!(xs.map_or(0, |v: CopySet| v.1), 1);
    let mut fallback_runs = 0_usize;
    assert_eq!(
      xs.map_or_else(
        || {
          fallback_runs += 1;
          0
        },
        |v: CopySet| v.1
      ),
      1
    );
    assert_eq!(fallback_runs, 0);
    assert!(xs.is_some_and(|v: CopySet| v.1 == 1));
    assert!(xs.is_none_or(|v: CopySet| v.1 == 1));
  }
}
