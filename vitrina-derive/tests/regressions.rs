//! End-to-end `#[derive(View)]` coverage for expression grouping in generated default helpers,
//! `seq(contains)` beside concrete `Sequence<Item = …>` bounds and non-`PartialEq` sequence items,
//! and anonymous trait-object lifetimes on deprecated self-referential types.
#![deny(deprecated)]
#![forbid(type_alias_bounds, single_use_lifetimes)]

extern crate vitrina_runtime as vitrina;

use core::{
  fmt::Debug,
  ops::{Neg, Sub},
};
use vitrina::View;

pub struct Unit;

impl Sub<Unit> for () {
  type Output = i32;

  fn sub(self, _: Unit) -> i32 {
    2
  }
}

impl Neg for Unit {
  type Output = i32;

  fn neg(self) -> i32 {
    3
  }
}

fn flag() -> bool {
  false
}

macro_rules! one {
  () => {
    1
  };
}

#[derive(View)]
#[view(new, default)]
pub struct GroupedDefaults {
  #[view(default(value = {} - Unit, fn))]
  sub: i32,
  #[view(default(value = if flag() { 1 } else { 2 } + 3, fn(attrs(cfg(docsrs)))))]
  cond: i32,
  #[view(default(value = one! {} - 1, fn))]
  mac: i32,
}

#[derive(View)]
#[view(default(fields))]
pub struct GroupedFieldDefaults {
  #[view(default(value = {} - Unit))]
  sub: i32,
  #[view(default(value = if flag() { 1 } else { 2 } + 3, fn(attrs(cfg(docsrs)))))]
  cond: i32,
  #[view(default(value = one! {} - 1, fn(attrs(cfg(docsrs)))))]
  mac: i32,
}

#[derive(View)]
pub struct Bytes<V: vitrina::Sequence<Item = u8>> {
  #[view(skip(get), seq(contains, take = false))]
  items: V,
}

pub struct NoEq;

#[derive(View)]
pub struct NonEqItems {
  #[view(skip(get), seq(contains, take = false))]
  items: Vec<NoEq>,
}

#[deprecated]
#[allow(deprecated, explicit_outlives_requirements)]
#[derive(View)]
#[view(skip(get))]
pub struct Node<'a, T: ?Sized + 'a> {
  #[view(get)]
  val: &'a T,
  #[view(ref_mut(by = ref))]
  callback: fn(Node<'_, dyn Debug>),
  #[view(ref_mut(by = ref))]
  cb_ret: fn(Node<'_, dyn Debug>) -> &str,
  #[view(ref_mut(by = ref))]
  cb_out: fn(&u8) -> Node<'_, dyn Debug>,
}

#[test]
fn default_grouping_preserves_binary_subtraction_and_control_flow() {
  let from_new = GroupedDefaults::new();
  let from_default = GroupedDefaults::default();
  let from_fields = GroupedFieldDefaults::default();
  assert_eq!((from_new.sub(), from_new.cond(), from_new.mac()), (2, 5, 0));
  assert_eq!(
    (from_default.sub(), from_default.cond(), from_default.mac()),
    (2, 5, 0)
  );
  assert_eq!(
    (from_fields.sub(), from_fields.cond(), from_fields.mac()),
    (2, 5, 0)
  );
}

#[test]
fn sequence_contains_works_with_associated_item_bound_and_non_eq_elements() {
  let mut bytes = Bytes {
    items: vec![1_u8, 4_u8],
  };
  bytes.items_push(9);
  assert!(bytes.items_contains(&4));
  assert!(bytes.items_contains(&9));
  assert!(!bytes.items_contains(&2));

  let mut non_eq = NonEqItems { items: Vec::new() };
  non_eq.items_push(NoEq);
  assert!(non_eq.items_pop().is_some());
}

#[test]
#[allow(deprecated)]
fn deprecated_item_preserves_anonymous_trait_object_lifetimes() {
  fn noop(_: Node<'_, dyn Debug>) {}
  fn echo(_: Node<'_, dyn Debug>) -> &'static str {
    "ok"
  }
  fn make(v: &u8) -> Node<'_, dyn Debug> {
    Node {
      val: v,
      callback: noop,
      cb_ret: echo,
      cb_out: make,
    }
  }

  let x = 11_u8;
  let mut node = make(&x);
  assert_eq!(format!("{:?}", node.val()), "11");
  let _ = node.callback_ref_mut();
  let _ = node.cb_ret_ref_mut();
  let _ = node.cb_out_ref_mut();
}

#[derive(View)]
#[view(view = none, new)]
pub struct TupleWrapper<T: ?Sized> {
  #[view(ref, setter, into)]
  x: (T,),
}

#[deprecated]
#[allow(deprecated, explicit_outlives_requirements)]
#[derive(View)]
#[view(skip(get), view = none)]
pub struct MultiPlaceholderNode<'a, 'b, T: ?Sized + 'a> {
  v: &'a mut T,
  other: &'b (),
  #[view(
    get(by = copy),
    setter(type = MultiPlaceholderNode<'_, '_, dyn Debug>, fn = extract_multi),
    with(
      type = MultiPlaceholderNode<'_, '_, dyn Debug>,
      fn = try_extract_multi,
      try,
      error = &'static str
    )
  )]
  code: usize,
}

#[allow(deprecated)]
fn extract_multi(n: MultiPlaceholderNode<'_, '_, dyn Debug>) -> usize {
  let _ = n.other;
  format!("{:?}", n.v).len() + n.code
}

#[allow(deprecated)]
fn try_extract_multi(n: MultiPlaceholderNode<'_, '_, dyn Debug>) -> Result<usize, &'static str> {
  Ok(extract_multi(n))
}

#[deprecated]
#[allow(deprecated, explicit_outlives_requirements, clippy::type_complexity)]
#[derive(View)]
#[view(get(by = ref, attrs(allow(clippy::type_complexity))), view = none)]
pub struct NestedFnNode<'a, T: ?Sized + 'a> {
  v: &'a T,
  f: fn(NestedFnNode<'_, dyn Debug>, fn(NestedFnNode<'_, dyn Debug>)),
  g: Box<dyn Fn(NestedFnNode<'_, dyn Debug>, Box<dyn Fn(NestedFnNode<'_, dyn Debug>)>)>,
}

#[test]
#[allow(deprecated, clippy::type_complexity)]
fn tuple_tail_sized_multi_placeholder_and_nested_fn_derive_cases_work() {
  fn borrow_unsized(w: &TupleWrapper<[u8]>) -> (&[u8], &[u8]) {
    (&w.x().0, &w.x_ref().0)
  }
  let _: fn(&TupleWrapper<[u8]>) -> (&[u8], &[u8]) = borrow_unsized;

  let mut wrapped = TupleWrapper::new((10_u8,));
  wrapped.set_x((25_u8,));
  assert_eq!(wrapped.x_ref(), &(25_u8,));
  assert_eq!(wrapped.into_x(), (25_u8,));

  let base_unit = ();
  let mut base_val = 99_i32;
  let mut target = MultiPlaceholderNode {
    v: &mut base_val,
    other: &base_unit,
    code: 0,
  };
  {
    let mut short_val = 100_i32;
    let short_unit = ();
    let arg: MultiPlaceholderNode<'_, '_, dyn Debug> = MultiPlaceholderNode {
      v: &mut short_val,
      other: &short_unit,
      code: 4,
    };
    target.set_code(arg);
  }
  assert_eq!(target.code(), 7);
  {
    let mut short_val = 7_i32;
    let short_unit = ();
    let arg: MultiPlaceholderNode<'_, '_, dyn Debug> = MultiPlaceholderNode {
      v: &mut short_val,
      other: &short_unit,
      code: 2,
    };
    target = target.with_code(arg).unwrap();
  }
  assert_eq!(target.code(), 3);

  fn inner_fn(_: NestedFnNode<'_, dyn Debug>) {}
  fn outer_fn(a: NestedFnNode<'_, dyn Debug>, inner: fn(NestedFnNode<'_, dyn Debug>)) {
    inner(a);
  }
  let _ = inner_fn as fn(NestedFnNode<'_, dyn Debug>);
  let v = 5_u8;
  let nested = NestedFnNode {
    v: &v,
    f: outer_fn,
    g: Box::new(|n, inner| inner(n)),
  };
  assert_eq!(**nested.v(), 5);
  let _ = nested.f();
  let _ = nested.g();
}

pub trait AssocProj {
  type Out<X>;
}

pub struct UsizeProj;

impl AssocProj for UsizeProj {
  type Out<X> = usize;
}

#[deprecated]
#[allow(deprecated, explicit_outlives_requirements)]
#[derive(View)]
#[view(
  skip(get),
  view = none,
  new(name = with_proj, args(_ctx: A::Out<ProjDepNode<'_, A, dyn Debug>>))
)]
pub struct ProjDepNode<'a, A: AssocProj, T: ?Sized + 'a> {
  #[view(default)]
  marker: core::marker::PhantomData<(&'a T, A)>,
  #[view(get(by = copy), default(value = 19))]
  code: usize,
}

#[test]
#[allow(deprecated)]
fn projection_over_deprecated_self_in_ctor_arg_does_not_leak_param_lifetime() {
  let item = ProjDepNode::<UsizeProj, str>::with_proj(4);
  assert_eq!(item.code(), 19);
}

#[derive(Debug, PartialEq, Eq)]
pub struct ArrayHolder<const N: usize>(pub [u8; N]);

#[deprecated]
#[allow(deprecated, explicit_outlives_requirements)]
#[derive(View)]
#[view(skip(get), view = none)]
pub struct HrtbPredNode<'a, T: ?Sized + 'a> {
  #[view(get(
    by = ref,
    bound = "for<'b> T: Fn(&'b str, HrtbPredNode<'_, dyn Debug>) + FnMut(&'b str, HrtbPredNode<'_, dyn Debug>)"
  ))]
  v: &'a T,
}

#[deprecated]
#[allow(deprecated)]
#[derive(View)]
#[view(get(by = ref), setter, with, new, view = none)]
pub struct ArraySelfNode {
  bytes: [u8; core::mem::size_of::<*const ArraySelfNode>() + ArraySelfNode::PAD],
  holder: ArrayHolder<{ core::mem::size_of::<*const ArraySelfNode>() }>,
  shadowed: [u8; {
    type ArraySelfNode = u16;
    core::mem::size_of::<ArraySelfNode>()
  }],
}

#[allow(deprecated)]
impl ArraySelfNode {
  pub const PAD: usize = 2;
}

#[test]
#[allow(deprecated)]
fn deprecated_hrtb_predicate_and_array_len_derive_cases_work() {
  fn handler(_: &str, _: HrtbPredNode<'_, dyn Debug>) {}
  let fp: fn(&str, HrtbPredNode<'_, dyn Debug>) = handler;
  let hrtb = HrtbPredNode { v: &fp };
  let got = hrtb.v();
  let dbg_val = 42_u8;
  (**got)("abc", HrtbPredNode { v: &dbg_val });

  let mut node = ArraySelfNode::new(
    [4_u8; core::mem::size_of::<*const ArraySelfNode>() + ArraySelfNode::PAD],
    ArrayHolder([7_u8; core::mem::size_of::<*const ArraySelfNode>()]),
    [8_u8; 2],
  );
  assert_eq!(node.bytes()[0], 4);
  assert_eq!(node.holder().0[0], 7);
  assert_eq!(node.shadowed(), &[8_u8, 8_u8]);
  node.set_bytes([6_u8; core::mem::size_of::<*const ArraySelfNode>() + ArraySelfNode::PAD]);
  node = node.with_bytes([9_u8; core::mem::size_of::<*const ArraySelfNode>() + ArraySelfNode::PAD]);
  assert_eq!(node.bytes()[0], 9);
}

pub mod shadowed_group {
  pub enum GroupedDepNode {}

  impl GroupedDepNode {
    pub const N: usize = 2;
  }
}

pub mod shadowed_mod {
  #[allow(non_snake_case)]
  pub mod GroupedDepNode {
    pub const EXTRA: usize = 4;
  }
}

pub const fn array_len<const N: usize>(_: [u8; N]) -> usize {
  N
}

#[deprecated]
#[allow(deprecated)]
#[derive(View)]
#[view(
  get(by = copy),
  new,
  new(name = preset),
  default(fields),
  view = none
)]
pub struct GroupedDepNode {
  #[view(
    default(value = {
      use shadowed_group::GroupedDepNode::{self as Other};
      GroupedDepNode::N + Other::N
    }),
    new(ctor = new, type = [u8; { use shadowed_group::GroupedDepNode::{self}; GroupedDepNode::N }], fn = array_len),
    new(ctor = preset, init(value = {
      use shadowed_group::{GroupedDepNode::{self}};
      GroupedDepNode::N
    }))
  )]
  grouped: usize,

  #[view(default(
    value = {
      use shadowed_mod::GroupedDepNode::{EXTRA};
      GroupedDepNode::LIMIT + EXTRA
    },
    fn(vis = pub),
    const
  ))]
  limit: usize,

  #[view(
    default(value = GroupedDepNode::RAW),
    new(ctor = preset, init(value = GroupedDepNode::INIT_VAL))
  )]
  raw_default: usize,

  #[view(
    default = "GroupedDepNode::make_limit",
    new(ctor = preset, init = "GroupedDepNode::make_init")
  )]
  by_path: usize,

  #[view(
    get(type = usize, fn = GroupedDepNode::pin_view),
    setter(fn = GroupedDepNode::convert),
    with(fn = GroupedDepNode::convert),
    default(value = GroupedDepNode::convert(1)),
    new(ctor = new, arg, fn = GroupedDepNode::convert),
    new(ctor = preset, init(value = GroupedDepNode::convert(7)))
  )]
  converted: usize,
}

#[allow(deprecated)]
impl GroupedDepNode {
  pub const N: usize = 1;
  pub const LIMIT: usize = 10;
  pub const RAW: usize = 20;
  pub const INIT_VAL: usize = 30;

  pub const fn make_limit() -> usize {
    40
  }

  pub const fn make_init() -> usize {
    50
  }

  pub const fn convert(v: usize) -> usize {
    v + 5
  }

  pub const fn pin_view(v: &usize) -> usize {
    *v + 1
  }
}

#[test]
#[allow(deprecated)]
fn grouped_self_imports_and_deprecated_initializer_helpers_work_via_derive() {
  let mut node = GroupedDepNode::new([0_u8; 2], 3);
  assert_eq!(node.grouped(), 2);
  assert_eq!(GroupedDepNode::DEFAULT_LIMIT, 14);
  assert_eq!(GroupedDepNode::default_limit(), 14);
  assert_eq!(node.limit(), 14);
  assert_eq!(node.raw_default(), 20);
  assert_eq!(node.by_path(), 40);
  assert_eq!(node.converted(), 9);
  node.set_converted(10);
  assert_eq!(node.converted(), 16);
  node = node.with_converted(20);
  assert_eq!(node.converted(), 26);

  let preset = GroupedDepNode::preset();
  assert_eq!(preset.grouped(), 2);
  assert_eq!(preset.limit(), 14);
  assert_eq!(preset.raw_default(), 30);
  assert_eq!(preset.by_path(), 50);
  assert_eq!(preset.converted(), 13);

  let def = GroupedDepNode::default();
  assert_eq!(def.grouped(), 3);
  assert_eq!(def.limit(), 14);
  assert_eq!(def.raw_default(), 20);
  assert_eq!(def.by_path(), 40);
  assert_eq!(def.converted(), 7);
}

#[derive(View)]
#[view(optional(seq(replace)), optional(map(replace)), optional(set(replace)))]
pub struct SkipReplaceFilter {
  #[view(optional(seq), skip(replace))]
  tags: Option<Vec<u8>>,
  #[view(optional(map), skip(replace))]
  scores: Option<std::collections::BTreeMap<u8, u8>>,
  #[view(optional(set), skip(replace))]
  flags: Option<std::collections::BTreeSet<u8>>,
}

trait SkipReplaceExt {
  fn tags_replace(&mut self, _: Vec<u8>) -> Option<Vec<u8>> {
    None
  }

  fn scores_replace(
    &mut self,
    _: std::collections::BTreeMap<u8, u8>,
  ) -> Option<std::collections::BTreeMap<u8, u8>> {
    None
  }

  fn flags_replace(
    &mut self,
    _: std::collections::BTreeSet<u8>,
  ) -> Option<std::collections::BTreeSet<u8>> {
    None
  }
}

impl SkipReplaceExt for SkipReplaceFilter {}

#[test]
fn skip_replace_does_not_emit_optional_collection_replace_methods() {
  let mut filter = SkipReplaceFilter {
    tags: Some(vec![1]),
    scores: Some(std::collections::BTreeMap::from([(1, 10)])),
    flags: Some(std::collections::BTreeSet::from([7])),
  };

  assert_eq!(filter.tags_replace(vec![2]), None);
  assert_eq!(filter.tags(), Some(&[1][..]));

  assert_eq!(
    filter.scores_replace(std::collections::BTreeMap::from([(2, 20)])),
    None
  );
  assert_eq!(filter.scores().unwrap().get(&1), Some(&10));

  assert_eq!(
    filter.flags_replace(std::collections::BTreeSet::from([9])),
    None
  );
  assert!(filter.flags().unwrap().contains(&7));
}

#[derive(View)]
#[view(view = none)]
pub struct OptionalRefMutOptIn {
  #[view(optional, setter)]
  limit: Option<u32>,
  #[view(optional, ref_mut)]
  editable: Option<u32>,
}

impl OptionalRefMutOptIn {
  pub fn limit_ref_mut(&self) -> u32 {
    99
  }
}

#[test]
fn optional_does_not_emit_ref_mut_unless_requested() {
  let mut item = OptionalRefMutOptIn {
    limit: Some(10),
    editable: Some(20),
  };
  assert_eq!(item.limit_ref(), Some(&10));
  assert_eq!(item.limit_ref_mut(), 99);
  item.set_limit(15);
  assert_eq!(item.limit(), Some(15));
  if let Some(v) = item.editable_ref_mut() {
    *v += 5;
  }
  assert_eq!(item.editable(), Some(25));
}

#[derive(View)]
#[view(new, view = none)]
pub struct NineFields {
  f1: u8,
  f2: u8,
  f3: u8,
  f4: u8,
  f5: u8,
  f6: u8,
  f7: u8,
  f8: u8,
  f9: u8,
}

#[test]
fn constructor_with_more_than_seven_fields_is_clippy_clean() {
  let item = NineFields::new(1, 2, 3, 4, 5, 6, 7, 8, 9);
  assert_eq!(
    (
      item.f1(),
      item.f2(),
      item.f3(),
      item.f4(),
      item.f5(),
      item.f6(),
      item.f7(),
      item.f8(),
      item.f9(),
    ),
    (1, 2, 3, 4, 5, 6, 7, 8, 9)
  );
}

#[derive(View)]
#[view(view = none, skip(push, contains))]
pub struct MixedWithBareTypeSkips {
  x: u8,
  #[view(seq)]
  items: Vec<u8>,
  #[view(set)]
  tags: std::collections::BTreeSet<u8>,
}

impl MixedWithBareTypeSkips {
  pub fn items_push(&self) -> u8 {
    self.x
  }

  pub fn tags_contains(&self) -> bool {
    self.tags.is_empty()
  }
}

#[test]
fn type_level_bare_skips_apply_when_matching_field_exists() {
  let mut mixed = MixedWithBareTypeSkips {
    x: 42,
    items: vec![1, 2],
    tags: std::collections::BTreeSet::new(),
  };
  assert_eq!(mixed.items_push(), 42);
  assert!(mixed.tags_contains());
  assert_eq!(mixed.items_pop(), Some(2));
  assert!(mixed.tags_insert(7));
  assert!(!mixed.tags_contains());
}
