//! End-to-end allocator support tests under `feature = "allocator_api"`.
//!
//! Uses a custom `#[global_allocator]` wrapper (`CountingGlobal`) plus a sized, non-`Global`,
//! non-`Default`, counting allocator (`Lane`) backed directly by `std::alloc::System` so every
//! test proves that no vitrina accessor, viewer, `Sequence`, `Layer`/`Nested` walk, or `replace`
//! call ever touches the global allocator.

// `allocator_api` requires Rust 1.100 (`core::alloc::Allocator`), above the crate's 1.87 MSRV.
#![allow(clippy::incompatible_msrv)]

use core::{
  alloc::{Allocator, GlobalAlloc, Layout},
  cell::Cell,
  ptr::NonNull,
  sync::atomic::{AtomicUsize, Ordering},
};
use std::{
  alloc::{AllocError, Global, System},
  sync::Arc,
};

use vitrina::{
  BoxMutViewer, BoxViewer, ConstOptionViewable, ConstOptionViewableMut, ConstViewable,
  ConstViewableMut, Layer, Nested, OptionBoxMutViewer, OptionBoxViewer, OptionSliceMutViewer,
  OptionSliceViewer, OptionalSequence, Sequence, SliceMutViewer, SliceViewer, View, Viewable,
  ViewableMut, layer,
};

struct CountingGlobal;

thread_local! {
  // `const` initializer on a `Copy` type with no `Drop` uses direct TLS with zero heap allocation.
  static THREAD_GLOBAL_ALLOCS: Cell<usize> = const { Cell::new(0) };
}

#[global_allocator]
static GLOBAL: CountingGlobal = CountingGlobal;

unsafe impl GlobalAlloc for CountingGlobal {
  unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
    let _ = THREAD_GLOBAL_ALLOCS.try_with(|c| c.set(c.get().saturating_add(1)));
    unsafe { System.alloc(layout) }
  }

  unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
    unsafe { System.dealloc(ptr, layout) }
  }

  unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
    let _ = THREAD_GLOBAL_ALLOCS.try_with(|c| c.set(c.get().saturating_add(1)));
    unsafe { System.realloc(ptr, layout, new_size) }
  }

  unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
    let _ = THREAD_GLOBAL_ALLOCS.try_with(|c| c.set(c.get().saturating_add(1)));
    unsafe { System.alloc_zeroed(layout) }
  }
}

/// Runs `f` while asserting that zero global allocations occurred on the current thread during `f`.
fn assert_no_global_allocs<R>(f: impl FnOnce() -> R) -> R {
  let before = THREAD_GLOBAL_ALLOCS.with(Cell::get);
  let out = f();
  let after = THREAD_GLOBAL_ALLOCS.with(Cell::get);
  assert_eq!(
    after - before,
    0,
    "expected zero global allocations, observed {}",
    after - before
  );
  out
}

/// A sized (non-ZST), non-`Global`, non-`Default`, counting allocator delegating to `System`.
#[derive(Clone, Debug)]
pub struct Lane {
  tag: usize,
  allocs: Arc<AtomicUsize>,
  deallocs: Arc<AtomicUsize>,
}

const _: () = assert!(core::mem::size_of::<Lane>() > 0);

impl Lane {
  pub fn new(tag: usize) -> Self {
    Self {
      tag,
      allocs: Arc::new(AtomicUsize::new(0)),
      deallocs: Arc::new(AtomicUsize::new(0)),
    }
  }

  pub fn tag(&self) -> usize {
    self.tag
  }

  pub fn allocs(&self) -> usize {
    self.allocs.load(Ordering::SeqCst)
  }

  pub fn deallocs(&self) -> usize {
    self.deallocs.load(Ordering::SeqCst)
  }
}

unsafe impl Allocator for Lane {
  fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
    self.allocs.fetch_add(1, Ordering::SeqCst);
    System.allocate(layout)
  }

  unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
    self.deallocs.fetch_add(1, Ordering::SeqCst);
    unsafe { System.deallocate(ptr, layout) }
  }

  unsafe fn grow(
    &self,
    ptr: NonNull<u8>,
    old_layout: Layout,
    new_layout: Layout,
  ) -> Result<NonNull<[u8]>, AllocError> {
    self.allocs.fetch_add(1, Ordering::SeqCst);
    unsafe { System.grow(ptr, old_layout, new_layout) }
  }

  unsafe fn shrink(
    &self,
    ptr: NonNull<u8>,
    old_layout: Layout,
    new_layout: Layout,
  ) -> Result<NonNull<[u8]>, AllocError> {
    unsafe { System.shrink(ptr, old_layout, new_layout) }
  }
}

/// Stand-in for a foreign crate's type whose `Default` holds for `Global` alone.
#[derive(Debug, PartialEq, Eq)]
pub struct ForeignBuf<A: Allocator = Global> {
  raw: Vec<u8, A>,
}

impl Default for ForeignBuf<Global> {
  fn default() -> Self {
    Self { raw: Vec::new() }
  }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, View)]
#[view(new, view = copy)]
pub struct Fill {
  qty: u32,
}

#[derive(Debug, PartialEq, Eq, View)]
#[view(new)]
pub struct Note<A: Allocator = Global> {
  #[view(mut, vec(item = byte, len))]
  bytes: Vec<u8, A>,
}

/// Allocator-parameterized field spellings: `Vec<T, A>`, `std::vec::Vec<T, A>`, `Option<Vec<T, A>>`,
/// `Box<[T], A>`, `Option<Box<T, A>>`, `Box<T, A>`, and `replace`.
#[derive(View)]
#[view(new)]
pub struct AllSpellings<A: Allocator = Global> {
  #[view(get(const), mut(const), ref(const), ref_mut(const), vec(item = fill, len, replace))]
  fills: Vec<Fill, A>,
  #[view(get(const), mut(const), ref(const), ref_mut(const), vec(len, replace))]
  qualified: std::vec::Vec<u16, A>,
  #[view(
    get(const),
    mut(const),
    option,
    option_vec(as_deref_mut, or_insert_with, replace, set_none)
  )]
  maybe_list: Option<Vec<u8, A>>,
  #[view(get(const), mut(const), ref(const), ref_mut(const), replace)]
  boxed_slice: Box<[u32], A>,
  #[view(get(const), mut(const), option, replace)]
  maybe_box: Option<Box<Note<A>, A>>,
  #[view(get(const), mut(const), replace)]
  boxed_scalar: Box<u64, A>,
}

/// Differently-named allocator parameter (`Alloc`).
#[derive(View)]
#[view(new)]
pub struct RenamedParam<Alloc: Allocator = Global> {
  #[view(get(const), mut(const), vec(item = item, len, replace))]
  items: Vec<u32, Alloc>,
  #[view(get(const), mut(const))]
  boxed: Box<[u8], Alloc>,
}

/// Concrete non-`Default` allocator (`Lane`) on a non-generic struct: `take = false, replace`.
#[derive(View)]
#[view(new)]
pub struct ConcreteLane {
  #[view(get(const), mut(const), vec(item = fill, len, take = false, replace))]
  fills: Vec<Fill, Lane>,
  #[view(
    get(const),
    mut(const),
    option,
    option_vec(or_insert_with, replace, set_none)
  )]
  extra: Option<Vec<u8, Lane>>,
  #[view(get(const), mut(const), replace)]
  boxed: Box<[u16], Lane>,
}

/// Generic struct over `A: Allocator` that has no allocator-bearing field.
#[derive(View)]
#[view(new)]
pub struct PhantomAlloc<A: Allocator = Global> {
  #[view(get(const))]
  id: u64,
  #[view(skip)]
  _alloc: core::marker::PhantomData<A>,
}

/// Defaulted allocator fields: `Trade::new(1)` and `Trade::default()` infer `A = Global`.
#[derive(View)]
#[view(new, default)]
pub struct Trade<A: Allocator = Global> {
  #[view(default(value = 0))]
  id: u64,
  #[view(default, vec(item = fill, len))]
  fills: Vec<Fill, A>,
  #[view(default, vec(item = code, len))]
  codes: Vec<u16, A>,
}

#[derive(View)]
#[view(new)]
pub struct TradeWithArg<A: Allocator = Global> {
  id: u64,
  #[view(default, vec(item = fill, len))]
  fills: Vec<Fill, A>,
  #[view(default, vec(item = code, len))]
  codes: Vec<u16, A>,
}

/// Second field is a stand-in foreign type with `Default` for `Global` alone.
#[derive(View)]
#[view(new)]
pub struct TradeWithForeign<A: Allocator = Global> {
  id: u64,
  #[view(default, vec(item = fill, len))]
  fills: Vec<Fill, A>,
  #[view(default, get(by = ref))]
  foreign: ForeignBuf<A>,
}

/// Non-`Global` default type parameter (`Lane`): `new` taking all values works for every `A`.
#[derive(View)]
#[view(new)]
pub struct ExplicitLaneCtor<A: Allocator = Lane> {
  id: u64,
  #[view(vec(item = fill, take = false, replace))]
  fills: Vec<Fill, A>,
}

const fn const_reads<A: Allocator>(
  s: &AllSpellings<A>,
) -> (usize, usize, Option<usize>, usize, Option<usize>, u64) {
  (
    s.fills().len(),
    s.qualified().len(),
    match s.maybe_list() {
      Some(slice) => Some(slice.len()),
      None => None,
    },
    s.boxed_slice().len(),
    match s.maybe_box() {
      Some(note) => Some(note.bytes.len()),
      None => None,
    },
    *s.boxed_scalar(),
  )
}

const fn const_writes<A: Allocator>(s: &mut AllSpellings<A>) {
  if let Some(first) = s.fills_mut().first_mut() {
    first.qty += 1;
  }
  if let Some(first) = s.qualified_mut().first_mut() {
    *first += 10;
  }
  if let Some(list) = s.maybe_list_mut() {
    if let Some(first) = list.first_mut() {
      *first += 1;
    }
  }
  if let Some(first) = s.boxed_slice_mut().first_mut() {
    *first += 100;
  }
  if let Some(note) = s.maybe_box_mut() {
    let slice = note.bytes.as_mut_slice();
    if let Some(first) = slice.first_mut() {
      *first ^= 0xff;
    }
  }
  *s.boxed_scalar_mut() += 5;
}

#[test]
fn all_spellings_and_const_viewers_never_touch_global_allocator() {
  let lane = Lane::new(7);
  let mut fills = Vec::new_in(lane.clone());
  fills.push(Fill::new(10));
  let mut qualified = std::vec::Vec::new_in(lane.clone());
  qualified.push(20);
  let mut maybe_inner = Vec::new_in(lane.clone());
  maybe_inner.push(3);
  let mut boxed_vec = Vec::new_in(lane.clone());
  boxed_vec.extend_from_slice(&[5, 6]);
  let boxed_slice: Box<[u32], Lane> = boxed_vec.into_boxed_slice();
  let mut note_bytes = Vec::new_in(lane.clone());
  note_bytes.push(0x0f);
  let maybe_box = Some(Box::new_in(Note::new(note_bytes), lane.clone()));
  let boxed_scalar = Box::new_in(99_u64, lane.clone());

  let mut record = AllSpellings::new(
    fills,
    qualified,
    Some(maybe_inner),
    boxed_slice,
    maybe_box,
    boxed_scalar,
  );
  assert!(lane.allocs() >= 5);

  assert_no_global_allocs(|| {
    assert_eq!(const_reads(&record), (1, 1, Some(1), 2, Some(1), 99));
    const_writes(&mut record);
    assert_eq!(record.fills()[0].qty(), 11);
    assert_eq!(record.qualified(), &[30]);
    assert_eq!(record.maybe_list(), Some(&[4u8][..]));
    assert_eq!(record.boxed_slice(), &[105, 6]);
    assert_eq!(record.maybe_box().unwrap().bytes(), &[0xf0]);
    assert_eq!(record.boxed_scalar(), &104);

    // Sequence mutators grow through `lane`, never through `Global`.
    let before = lane.allocs();
    record.push_fill(Fill::new(22));
    record.fills_extend([Fill::new(33), Fill::new(44), Fill::new(55), Fill::new(66)]);
    assert!(lane.allocs() > before);
    assert_eq!(record.fills_len(), 6);
    assert_eq!(record.pop_fill(), Some(Fill::new(66)));

    // `replace` swaps lists and boxes without `Default` and without touching `Global`.
    let replacement = Vec::new_in(lane.clone());
    let old = record.replace_fills(replacement);
    assert_eq!(old.len(), 5);
    assert_eq!(old.allocator().tag(), 7);
    assert!(record.fills().is_empty());

    // `option_vec` non-Default operations work over `Lane`.
    assert_eq!(record.maybe_list_as_deref_mut().unwrap()[0], 4);
    record.maybe_list_set_none();
    assert!(record.maybe_list().is_none());
    let inserted = record.maybe_list_or_insert_with(|| {
      let mut v = Vec::new_in(lane.clone());
      v.push(42);
      v
    });
    assert_eq!(inserted.as_slice(), &[42]);
    let prev = record.maybe_list_replace(Vec::new_in(lane.clone()));
    assert_eq!(prev.unwrap().as_slice(), &[42]);

    // Direct view trait and const viewer checks for all 6 view traits and 8 viewers.
    let v_ref: &[u16] = Viewable::view(record.qualified_ref());
    assert_eq!(v_ref, &[30]);
    let v_mut: &mut [u16] = ViewableMut::view_mut(record.qualified_ref_mut());
    v_mut[0] = 31;
    assert_eq!(
      <Vec<u16, Lane> as ConstViewable>::VIEWER.view(record.qualified_ref()),
      &[31]
    );
    assert_eq!(
      <Vec<u16, Lane> as ConstViewableMut>::VIEWER_MUT.view_mut(record.qualified_ref_mut()),
      &mut [31]
    );
    assert_eq!(SliceViewer.view(record.qualified_ref()), &[31]);
    assert_eq!(
      SliceMutViewer.view_mut(record.qualified_ref_mut()),
      &mut [31]
    );
    assert_eq!(BoxViewer.view(record.boxed_slice_ref()), &[105, 6]);
    assert_eq!(
      BoxMutViewer.view_mut(record.boxed_slice_ref_mut()),
      &mut [105, 6]
    );
    assert_eq!(OptionSliceViewer.view(&record.maybe_list), Some(&[][..]));
    assert_eq!(
      OptionSliceMutViewer.view_mut(&mut record.maybe_list),
      Some(&mut [][..])
    );
    assert!(OptionBoxViewer.view(&record.maybe_box).is_some());
    assert!(OptionBoxMutViewer.view_mut(&mut record.maybe_box).is_some());
    let _: SliceViewer = <Vec<u16, Lane> as ConstViewable>::VIEWER;
    let _: OptionSliceViewer = <Vec<u16, Lane> as ConstOptionViewable>::OPTION_VIEWER;
    let _: OptionSliceMutViewer = <Vec<u16, Lane> as ConstOptionViewableMut>::OPTION_VIEWER_MUT;
    let _: BoxViewer = <Box<[u32], Lane> as ConstViewable>::VIEWER;
    let _: OptionBoxViewer = <Box<[u32], Lane> as ConstOptionViewable>::OPTION_VIEWER;
    let _: OptionBoxMutViewer = <Box<[u32], Lane> as ConstOptionViewableMut>::OPTION_VIEWER_MUT;
  });

  drop(record);
  assert!(lane.deallocs() > 0);
}

#[test]
fn renamed_param_concrete_lane_and_phantom_alloc_work_without_global_allocs() {
  let lane = Lane::new(9);
  let mut v = Vec::new_in(lane.clone());
  v.push(1);
  let mut b = Vec::new_in(lane.clone());
  b.extend_from_slice(&[2, 3]);
  let mut renamed = RenamedParam::new(v, b.into_boxed_slice());

  let mut fills = Vec::new_in(lane.clone());
  fills.push(Fill::new(5));
  let mut bx = Vec::new_in(lane.clone());
  bx.extend_from_slice(&[7, 8]);
  let mut concrete = ConcreteLane::new(fills, None, bx.into_boxed_slice());

  let phantom = PhantomAlloc::<Lane>::new(42, core::marker::PhantomData);

  let mut explicit = ExplicitLaneCtor::new(100, Vec::new_in(lane.clone()));

  assert_no_global_allocs(|| {
    renamed.push_item(2);
    assert_eq!(renamed.items(), &[1, 2]);
    assert_eq!(renamed.boxed(), &[2, 3]);
    let prev = renamed.replace_items(Vec::new_in(lane.clone()));
    assert_eq!(prev.as_slice(), &[1, 2]);

    concrete.push_fill(Fill::new(6));
    assert_eq!(concrete.fills_len(), 2);
    let old_fills = concrete.replace_fills(Vec::new_in(lane.clone()));
    assert_eq!(old_fills.len(), 2);
    assert_eq!(concrete.boxed(), &[7, 8]);
    let old_box = concrete.replace_boxed(Vec::new_in(lane.clone()).into_boxed_slice());
    assert_eq!(&*old_box, &[7, 8]);
    concrete.extra_or_insert_with(|| {
      let mut e = Vec::new_in(lane.clone());
      e.push(9);
      e
    });
    assert_eq!(concrete.extra(), Some(&[9u8][..]));

    assert_eq!(phantom.id(), 42);

    explicit.push_fill(Fill::new(77));
    assert_eq!(explicit.fills()[0].qty(), 77);
    let swapped = explicit.replace_fills(Vec::new_in(lane.clone()));
    assert_eq!(swapped.len(), 1);
  });
}

#[test]
fn layers_and_nested_walk_over_custom_allocator_without_global_allocs() {
  fn assert_list<L: Layer<Kind = layer::List> + Nested<Inside = u32>>() {}
  fn assert_ptr<L: Layer<Kind = layer::Pointer> + Nested<Inside = [u16]>>() {}

  assert_list::<Vec<u32, Lane>>();
  assert_ptr::<Box<[u16], Lane>>();

  let lane = Lane::new(11);
  let mut list = Vec::new_in(lane.clone());
  list.extend_from_slice(&[10, 20, 30]);
  let mut raw = Vec::new_in(lane.clone());
  raw.extend_from_slice(&[4, 5]);
  let boxed: Box<[u16], Lane> = raw.into_boxed_slice();
  let opt: Option<Box<[u16], Lane>> = Some(boxed);

  assert_no_global_allocs(|| {
    let mut sum = 0_u32;
    let stopped = Nested::visit(&list, &mut |item| {
      sum += *item;
      *item == 20
    });
    assert!(stopped);
    assert_eq!(sum, 30);

    let mut slice_sum = 0_u16;
    let stopped = Nested::visit(&opt, &mut |b| {
      Nested::visit(b, &mut |slice| {
        for &n in slice {
          slice_sum += n;
        }
        false
      })
    });
    assert!(!stopped);
    assert_eq!(slice_sum, 9);

    // `Sequence` & `OptionalSequence` over `Lane`
    assert_eq!(Sequence::as_slice(&list), &[10, 20, 30]);
    let opt_list: Option<Vec<u32, Lane>> = Some(list);
    assert_eq!(OptionalSequence::or_empty(&opt_list), &[10, 20, 30]);
  });
}

#[test]
fn defaulted_allocator_fields_infer_global_without_turbofish() {
  // Single and double defaulted `Vec<_, A>` fields infer `A = Global`.
  let t1 = Trade::new();
  let _: &Trade<Global> = &t1;
  assert_eq!(t1.id(), 0);
  assert!(t1.fills().is_empty());
  assert!(t1.codes().is_empty());

  let t2 = Trade::default();
  let _: &Trade<Global> = &t2;
  assert_eq!(t2.id(), 0);

  let t3 = TradeWithArg::new(1);
  let _: &TradeWithArg<Global> = &t3;
  assert_eq!(t3.id(), 1);
  assert!(t3.fills().is_empty());
  assert!(t3.codes().is_empty());

  // Second field is a stand-in foreign type with `Default` for `Global` alone.
  let t4 = TradeWithForeign::new(7);
  let _: &TradeWithForeign<Global> = &t4;
  assert_eq!(t4.id(), 7);
  assert!(t4.fills().is_empty());
  assert!(t4.foreign().raw.is_empty());

  // Sanity check: pushing into a `Global`-backed field does hit `CountingGlobal`.
  let before = THREAD_GLOBAL_ALLOCS.with(Cell::get);
  let mut t5 = TradeWithArg::new(9);
  t5.push_fill(Fill::new(1));
  let after = THREAD_GLOBAL_ALLOCS.with(Cell::get);
  assert!(
    after > before,
    "expected Global-backed push to count as a global allocation"
  );
}

#[derive(View)]
struct Callbacks<A: Allocator>
where
  Vec<fn(&str), A>: Default,
{
  #[view(vec)]
  hooks: Vec<fn(&str), A>,
}

#[test]
fn generic_vec_take_does_not_repeat_higher_ranked_default_bound() {
  fn noop(_: &str) {}
  let mut callbacks = Callbacks {
    hooks: vec![noop as fn(&str)],
  };
  let taken = callbacks.take_hooks();
  assert_eq!(taken.len(), 1);
  assert!(callbacks.hooks().is_empty());
}

fn make_default<T: Default>() -> T {
  T::default()
}

type StaticStrVec<A> = Vec<&'static str, A>;

#[derive(View)]
#[view(default(fields), replace)]
struct Text<'a, 'b, A: Allocator = Global> {
  left: Vec<&'a str, A>,
  right: Vec<&'b str, A>,
}

#[derive(View)]
#[view(new, default(fields))]
struct TextWithSibling<'a, 'b, T, A: Allocator = Global> {
  #[view(default)]
  left: Vec<&'a str, A>,
  #[view(default)]
  right: Vec<&'b str, A>,
  #[view(default, get(by = ref))]
  item: T,
  #[view(default(value = make_default()), get(by = ref))]
  sibling: T,
}

#[derive(View)]
#[view(new, default)]
struct TextDefaultFn<'a, 'b, A: Allocator = Global> {
  #[view(default(fn))]
  left: Vec<&'a str, A>,
  #[view(default(fn))]
  right: Vec<&'b str, A>,
}

#[derive(View)]
#[view(new, default(fields))]
struct TwoLifetimesAndStaticAlias<'a, 'b, A: Allocator = Global> {
  #[view(default)]
  left: Vec<&'a str, A>,
  #[view(default)]
  mid: Vec<&'b str, A>,
  #[view(default)]
  right: StaticStrVec<A>,
}

#[derive(View)]
#[view(new, default(fields))]
struct SingleLifetimeAllocWithSibling<'a, A: Allocator = Global> {
  #[view(default)]
  left: Vec<&'a str, A>,
  #[view(default(value = Some(Default::default())))]
  sibling: Option<Vec<&'a str, A>>,
}

#[derive(View)]
#[view(new, default(fields))]
struct HooksWithWhere<A: Allocator = Global>
where
  Vec<fn(&str), A>: Default,
{
  #[view(default(fn))]
  hooks: Vec<fn(&str), A>,
}

#[test]
fn lifetime_field_defaults_compile_for_alloc_vecs_siblings_aliases_and_hrtb() {
  let text: Text<'_, '_> = Default::default();
  assert!(text.left().is_empty());
  assert!(text.right().is_empty());

  let sib: TextWithSibling<'_, '_, u32> = TextWithSibling::new();
  assert!(sib.left().is_empty());
  assert!(sib.right().is_empty());
  assert_eq!((*sib.item(), *sib.sibling()), (0, 0));
  let sib_def: TextWithSibling<'_, '_, u32> = Default::default();
  assert_eq!((*sib_def.item(), *sib_def.sibling()), (0, 0));

  let tf: TextDefaultFn<'_, '_> = TextDefaultFn::default();
  assert!(tf.left().is_empty());
  assert!(tf.right().is_empty());

  let aliased: TwoLifetimesAndStaticAlias<'_, '_> = TwoLifetimesAndStaticAlias::new();
  assert!(aliased.left().is_empty());
  assert!(aliased.mid().is_empty());
  assert!(aliased.right().is_empty());
  let aliased_def: TwoLifetimesAndStaticAlias<'_, '_> = Default::default();
  assert!(aliased_def.right().is_empty());

  let single_sib: SingleLifetimeAllocWithSibling<'_> = SingleLifetimeAllocWithSibling::new();
  assert!(single_sib.left().is_empty());
  assert_eq!(single_sib.sibling().map(<[_]>::len), Some(0));
  let single_sib_def: SingleLifetimeAllocWithSibling<'_> = Default::default();
  assert_eq!(single_sib_def.sibling().map(<[_]>::len), Some(0));

  let hooks: HooksWithWhere = HooksWithWhere::new();
  assert!(hooks.hooks().is_empty());
  let hooks_def: HooksWithWhere = Default::default();
  assert!(hooks_def.hooks().is_empty());
}
