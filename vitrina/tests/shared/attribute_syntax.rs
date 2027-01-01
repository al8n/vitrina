//! Unified attribute value syntax: `init` / `default` short & long forms, closures on every `fn`
//! row (including closures returning borrows of their arguments), bare `rename_all`, and
//! `macro_rules!` fragment forwarding (`$e:expr`, `$t:ty`, `$l:literal`).

use core::ops::RangeInclusive;

use vitrina::View;

#[derive(Debug, PartialEq, Eq)]
struct Id(u32);

impl Id {
  fn new(value: u32) -> Self {
    Self(value)
  }
}

fn make_id() -> Id {
  Id(42)
}

#[derive(Debug, PartialEq, Eq)]
struct Pair {
  a: u8,
  b: u8,
}

#[derive(Debug, PartialEq, Eq)]
struct RawErr(&'static str);

#[derive(Debug, PartialEq, Eq)]
struct MappedErr(&'static str);

impl From<RawErr> for MappedErr {
  fn from(err: RawErr) -> Self {
    Self(err.0)
  }
}

fn trim_str(s: &str) -> &str {
  s.trim()
}

fn try_trim_str(s: &str) -> Result<&str, RawErr> {
  let trimmed = s.trim();
  if trimmed.is_empty() {
    Err(RawErr("empty"))
  } else {
    Ok(trimmed)
  }
}

#[derive(View)]
#[view(
  view = none,
  new(args(seed: u32)),
  default(fields),
)]
struct InitAndDefaultValues {
  // Quoted paths call the function (both short and long forms).
  #[view(get(by = ref), new(init = "make_id"), default = "make_id")]
  init_short_path: Id,
  #[view(get(by = ref), new(init(value = "make_id")), default(value = "make_id"))]
  init_long_path: Id,
  // Unquoted expressions evaluate directly, including string-literal-headed expressions, ranges,
  // struct literals, closures, and unquoted function items (NOT calls!).
  #[view(new(init = 7), default = 9)]
  num: u32,
  #[view(get(by = ref), new(init = Id::new(seed + 1)), default = Id::new(3))]
  built: Id,
  #[view(new(init = "hello".to_string()), default = "world".to_string())]
  text: String,
  #[view(get(by = ref), new(init = 1..=10), default = 2..=8)]
  range: RangeInclusive<u8>,
  #[view(get(by = ref), new(init = Pair { a: 1, b: 2 }), default = Pair { a: 3, b: 4 })]
  pair: Pair,
  #[view(get(by = copy), new(init = make_id), default = make_id)]
  fn_item_value: fn() -> Id,
  #[view(get(by = copy), new(init = |x: u8| x + 1), default = |x: u8| x + 2)]
  closure_value: fn(u8) -> u8,
  #[view(get(by = ref), default(value = "make_id", fn))]
  helper_from_path: Id,
  #[view(default(value = 8080, fn, const))]
  helper_from_value: u16,
}

#[test]
fn init_and_default_distinguish_quoted_paths_from_expressions() {
  let constructed = InitAndDefaultValues::new(10);
  assert_eq!(constructed.init_short_path(), &Id(42));
  assert_eq!(constructed.init_long_path(), &Id(42));
  assert_eq!(constructed.num(), 7);
  assert_eq!(constructed.built(), &Id(11));
  assert_eq!(constructed.text(), "hello");
  assert_eq!(constructed.range(), &(1..=10));
  assert_eq!(constructed.pair(), &Pair { a: 1, b: 2 });
  assert_eq!((constructed.fn_item_value())(), Id(42));
  assert_eq!((constructed.closure_value())(5), 6);
  assert_eq!(constructed.helper_from_path(), &Id(42));
  assert_eq!(constructed.helper_from_value(), 8080);

  let defaulted = InitAndDefaultValues::default();
  assert_eq!(defaulted.init_short_path(), &Id(42));
  assert_eq!(defaulted.init_long_path(), &Id(42));
  assert_eq!(defaulted.num(), 9);
  assert_eq!(defaulted.built(), &Id(3));
  assert_eq!(defaulted.text(), "world");
  assert_eq!(defaulted.range(), &(2..=8));
  assert_eq!(defaulted.pair(), &Pair { a: 3, b: 4 });
  assert_eq!((defaulted.fn_item_value())(), Id(42));
  assert_eq!((defaulted.closure_value())(5), 7);
  assert_eq!(InitAndDefaultValues::default_helper_from_path(), Id(42));
  assert_eq!(InitAndDefaultValues::DEFAULT_HELPER_FROM_VALUE, 8080);
}

// Borrow-returning closures across ALL view roles (plain + optional) and setter/with rows.
#[derive(View)]
#[view(view = none)]
struct BorrowClosures<'a> {
  #[view(
    get(type = &str, fn = |s: &String| s.as_str()),
    get(name = name_trimmed, type = &str, fn = |s: &String| s.trim()),
    get(name = name_len, type = usize, fn = |s: &String| s.len()),
    ref(type = &str, fn = |s: &String| s.as_str()),
    mut(type = &mut str, fn = |s: &mut String| s.as_mut_str()),
    ref_mut(type = &mut str, fn = |s: &mut String| s.as_mut_str()),
  )]
  name: String,

  #[view(
    optional,
    get(type = Option<&str>, fn = |o: &Option<String>| o.as_deref()),
    ref(type = Option<&str>, fn = |o: &Option<String>| o.as_deref()),
    mut(type = Option<&mut str>, fn = |o: &mut Option<String>| o.as_deref_mut()),
    ref_mut(type = Option<&mut str>, fn = |o: &mut Option<String>| o.as_deref_mut()),
  )]
  opt_name: Option<String>,

  #[view(
    get(by = copy),
    setter(type = &'a str, fn = |s: &str| s.trim()),
    with(type = &'a str, fn = |s: &str| s.trim()),
    setter(
      name = try_set_slice,
      type = &'a str,
      fn = |s: &str| if s.trim().is_empty() { Err(RawErr("blank")) } else { Ok(s.trim()) },
      try,
      error = MappedErr,
    ),
    with(
      name = try_with_slice,
      type = &'a str,
      fn = |s: &str| if s.trim().is_empty() { Err(RawErr("blank")) } else { Ok(s.trim()) },
      try,
      error = MappedErr,
    ),
  )]
  slice: &'a str,

  #[view(
    optional,
    setter(type = &'a str, fn = |s: &str| s.trim()),
    with(type = &'a str, fn = |s: &str| s.trim()),
    setter(
      name = try_set_opt_slice,
      type = &'a str,
      fn = |s: &str| if s.trim().is_empty() { Err(RawErr("blank")) } else { Ok(s.trim()) },
      try,
      error = MappedErr,
    ),
    with(
      name = try_with_opt_slice,
      type = &'a str,
      fn = |s: &str| if s.trim().is_empty() { Err(RawErr("blank")) } else { Ok(s.trim()) },
      try,
      error = MappedErr,
    ),
  )]
  opt_slice: Option<&'a str>,
}

#[test]
fn borrow_returning_closures_compile_and_run_for_all_view_and_setter_rows() {
  let mut record = BorrowClosures {
    name: String::from("  ada  "),
    opt_name: Some(String::from("grace")),
    slice: "init",
    opt_slice: None,
  };

  assert_eq!(record.name(), "  ada  ");
  assert_eq!(record.name_trimmed(), "ada");
  assert_eq!(record.name_len(), 7);
  assert_eq!(record.name_ref(), "  ada  ");
  record.name_mut().make_ascii_uppercase();
  assert_eq!(record.name(), "  ADA  ");
  record.name_ref_mut().make_ascii_lowercase();
  assert_eq!(record.name(), "  ada  ");

  assert_eq!(record.opt_name(), Some("grace"));
  assert_eq!(record.opt_name_ref(), Some("grace"));
  record.opt_name_mut().unwrap().make_ascii_uppercase();
  assert_eq!(record.opt_name(), Some("GRACE"));
  record.opt_name_ref_mut().unwrap().make_ascii_lowercase();
  assert_eq!(record.opt_name(), Some("grace"));

  record.set_slice("  ok  ");
  assert_eq!(record.slice(), "ok");
  assert_eq!(record.try_set_slice("   ").err(), Some(MappedErr("blank")));
  record.try_set_slice("  fine ").unwrap();
  assert_eq!(record.slice(), "fine");

  record.set_opt_slice("  opt  ");
  assert_eq!(record.opt_slice(), Some("opt"));
  assert_eq!(
    record.try_set_opt_slice(" ").err(),
    Some(MappedErr("blank"))
  );
  record.try_set_opt_slice("  ok ").unwrap();
  assert_eq!(record.opt_slice(), Some("ok"));

  let record = record.with_slice("  built  ").with_opt_slice("  opt2  ");
  assert_eq!(
    (record.slice(), record.opt_slice()),
    ("built", Some("opt2"))
  );
  let record = record
    .try_with_slice("  final  ")
    .unwrap()
    .try_with_opt_slice("  done ")
    .unwrap();
  assert_eq!(
    (record.slice(), record.opt_slice()),
    ("final", Some("done"))
  );
}

// Borrow-returning closures across ALL 3 constructor strategies: direct, builder, and inline.
#[derive(View)]
#[view(
  view = none,
  new,
  new(name = with_tag, args(tag: u8)),
  try_new(error = MappedErr),
)]
struct DirectAndBuilderCtorClosures<'a> {
  #[view(
    get(by = copy),
    new(type = &'a str, fn = |s: &str| s.trim()),
    new(
      ctor = try_new,
      type = &'a str,
      fn = |s: &str| if s.trim().is_empty() { Err(RawErr("empty")) } else { Ok(s.trim()) },
      try,
    ),
  )]
  primary: &'a str,

  #[view(
    get(by = copy),
    new(type = &'a str, fn = "trim_str"),
    new(ctor = try_new, type = &'a str, fn = "try_trim_str", try),
  )]
  quoted_path: &'a str,

  #[view(
    get(by = copy),
    new(type = &'a str, fn = trim_str),
    new(ctor = try_new, type = &'a str, fn = try_trim_str, try),
  )]
  bare_path: &'a str,

  #[view(
    get(by = copy),
    default = 0,
    new(ctor = with_tag, init = tag + 1),
  )]
  tag: u8,
}

fn into_u16(v: impl Copy + Into<u16>) -> u16 {
  v.into()
}

#[derive(View)]
#[view(view = none, new, try_new(error = MappedErr))]
struct InlineCtorClosures<'a> {
  // `impl Copy` forces the inline `macro_rules!` constructor strategy.
  #[view(
    get(by = copy),
    new(type = impl Copy + Into<u16>, fn = into_u16),
    new(ctor = try_new, type = impl Copy + Into<u16>, fn = into_u16),
  )]
  code: u16,

  #[view(
    get(by = copy),
    new(type = &'a str, fn = |s: &str| s.trim()),
    new(
      ctor = try_new,
      type = &'a str,
      fn = |s: &str| if s.trim().is_empty() { Err(RawErr("inline")) } else { Ok(s.trim()) },
      try,
    ),
  )]
  slice: &'a str,
}

#[test]
fn borrow_returning_closures_compile_and_run_in_direct_builder_and_inline_ctors() {
  let d = DirectAndBuilderCtorClosures::new("  a ", "  b ", "  c ");
  assert_eq!(
    (d.primary(), d.quoted_path(), d.bare_path(), d.tag()),
    ("a", "b", "c", 0)
  );

  let b = DirectAndBuilderCtorClosures::with_tag(" x ", " y ", " z ", 4);
  assert_eq!(
    (b.primary(), b.quoted_path(), b.bare_path(), b.tag()),
    ("x", "y", "z", 5)
  );

  let t = DirectAndBuilderCtorClosures::try_new(" p ", " q ", " r ").unwrap();
  assert_eq!(
    (t.primary(), t.quoted_path(), t.bare_path()),
    ("p", "q", "r")
  );
  assert_eq!(
    DirectAndBuilderCtorClosures::try_new("  ", "q", "r").err(),
    Some(MappedErr("empty"))
  );

  let i = InlineCtorClosures::new(7u8, "  inline  ");
  assert_eq!((i.code(), i.slice()), (7, "inline"));
  let it = InlineCtorClosures::try_new(9u8, "  ok  ").unwrap();
  assert_eq!((it.code(), it.slice()), (9, "ok"));
  assert_eq!(
    InlineCtorClosures::try_new(9u8, "   ").err(),
    Some(MappedErr("inline"))
  );
}

// Bare `rename_all` fixed words (both identifier and hyphenated forms).
#[derive(Debug, PartialEq, Eq, View)]
#[view(view = none, as_str, display, from_str, rename_all = snake_case)]
enum SnakeMode {
  FastPath,
  SlowPath,
}

#[derive(Debug, PartialEq, Eq, View)]
#[view(view = none, as_str, display, from_str, rename_all = kebab-case)]
enum KebabMode {
  FastPath,
  SlowPath,
}

#[test]
fn bare_rename_all_matches_quoted_runtime_behavior() {
  assert_eq!(SnakeMode::FastPath.as_str(), "fast_path");
  assert_eq!(
    "slow_path".parse::<SnakeMode>().ok(),
    Some(SnakeMode::SlowPath)
  );
  assert_eq!(KebabMode::FastPath.as_str(), "fast-path");
  assert_eq!(
    "slow-path".parse::<KebabMode>().ok(),
    Some(KebabMode::SlowPath)
  );
}

// `macro_rules!` forwarding `$e:expr`, `$t:ty`, and `$l:literal` into every attribute form.
macro_rules! define_from_macro {
  (
    crate_path = $crate_lit:literal,
    vis_lit = $vis_lit:literal,
    view_lit = $view_lit:literal,
    by_lit = $by_lit:literal,
    rename_lit = $rename_lit:literal,
    name_lit = $name_lit:literal,
    ret_ty = $ret_ty:ty,
    ret_ty_lit = $ret_ty_lit:literal,
    init_path_lit = $init_path_lit:literal,
    init_path_expr = $init_path_expr:expr,
    init_val_expr = $init_val_expr:expr,
    default_expr = $default_expr:expr,
    fn_path_lit = $fn_path_lit:literal,
    fn_path_expr = $fn_path_expr:expr,
    fn_closure_expr = $fn_closure_expr:expr,
    bound_lit = $bound_lit:literal,
    rename_all_lit = $rename_all_lit:literal
  ) => {
    #[derive(View)]
    #[view(crate = $crate_lit, view = $view_lit, vis = $vis_lit, new, default(fields))]
    struct MacroBuilt<T = ()> {
      #[view(rename = $rename_lit, get(by = $by_lit), default = $default_expr)]
      #[view(get(name = $name_lit, type = $ret_ty, fn = $fn_closure_expr))]
      #[view(get(name = as_len, type = $ret_ty_lit, fn = $fn_path_lit))]
      #[view(get(name = as_len_expr, type = $ret_ty_lit, fn = $fn_path_expr))]
      #[view(setter(type = $ret_ty, fn = |s: &str| s.trim().to_owned()))]
      text: String,
      #[view(get(by = ref), new(init = $init_path_lit), default = $init_path_lit)]
      id_from_lit: Id,
      #[view(get(by = ref), new(init = $init_path_expr), default(value = $init_path_expr))]
      id_from_expr_lit: Id,
      #[view(new(init = $init_val_expr), default = $init_val_expr)]
      count: u32,
      #[view(bound = $bound_lit, get(by = copy), default)]
      marker: T,
    }

    #[derive(Debug, PartialEq, Eq, View)]
    #[view(crate = $crate_lit, view = none, as_str, from_str, rename_all = $rename_all_lit)]
    enum MacroEnum {
      FirstItem,
    }
  };
}

define_from_macro!(
  crate_path = "::vitrina",
  vis_lit = "pub(crate)",
  view_lit = "none",
  by_lit = "ref",
  rename_lit = "label",
  name_lit = "label_trimmed",
  ret_ty = &str,
  ret_ty_lit = "usize",
  init_path_lit = "make_id",
  init_path_expr = "make_id",
  init_val_expr = 12 + 3,
  default_expr = "  macro  ".to_string(),
  fn_path_lit = "String::len",
  fn_path_expr = String::len,
  fn_closure_expr = |s: &String| s.trim(),
  bound_lit = "T: Copy",
  rename_all_lit = "snake_case"
);

#[test]
fn macro_rules_fragments_work_for_expr_ty_and_literal() {
  let mut item = MacroBuilt::<u8>::new();
  assert_eq!(item.label(), "  macro  ");
  assert_eq!(item.label_trimmed(), "macro");
  assert_eq!(item.as_len(), 9);
  assert_eq!(item.as_len_expr(), 9);
  assert_eq!(item.id_from_lit(), &Id(42));
  assert_eq!(item.id_from_expr_lit(), &Id(42));
  assert_eq!(item.count(), 15);
  assert_eq!(item.marker(), 0);
  item.set_label("  updated  ");
  assert_eq!(item.label(), "updated");
  assert_eq!(MacroEnum::FirstItem.as_str(), "first_item");
}

// Distinct keyword constructor names: `gen` -> `gen_`, `r#gen` -> `r#gen`.
#[derive(View)]
#[view(view = none, new(name = gen), new(name = r#gen), default(new = r#gen))]
struct KeywordCtors {
  #[view(new(ctor = r#gen, init = 7))]
  x: u8,
}

#[test]
fn keyword_ctors_gen_and_raw_gen_stay_distinct() {
  assert_eq!(KeywordCtors::gen_(99).x(), 99);
  assert_eq!(KeywordCtors::r#gen().x(), 7);
  assert_eq!(KeywordCtors::default().x(), 7);
}

// Non-closure callables are called in place: `Deref`-callable wrappers and callable struct fields.
#[derive(View)]
#[view(view = none, new)]
struct DerefCallable {
  #[view(
    get(type = u8, fn = core::mem::ManuallyDrop::new(|v: &u8| *v + 1)),
    new(fn = core::mem::ManuallyDrop::new(|v: u8| v + 2)),
  )]
  x: u8,
}

#[derive(View)]
#[view(view = none)]
struct FieldCallable<F: Fn(u8) -> u8> {
  #[view(skip)]
  convert: F,
  #[view(setter(fn = self.convert), with(fn = self.convert))]
  x: u8,
}

#[test]
fn non_closure_callables_use_ordinary_rust_call_semantics() {
  let d = DerefCallable::new(10);
  assert_eq!(d.x(), 13);

  let tag = String::from("abc");
  let mut s = FieldCallable {
    convert: move |v: u8| v + tag.len() as u8,
    x: 0,
  };
  s.set_x(10);
  assert_eq!(s.x(), 13);
  let s = s.with_x(20);
  assert_eq!(s.x(), 23);
}

// `default_x()` inherits explicit field `vis` and type `vis`.
mod default_vis_scope {
  use vitrina::View;

  #[derive(View)]
  #[view(view = none)]
  pub struct FieldVis {
    #[view(vis = pub, default(value = 7, fn, const))]
    pub x: u8,
  }

  #[derive(View)]
  #[view(view = none, vis = pub)]
  pub struct TypeVis {
    #[view(default(value = 8, fn))]
    pub y: u8,
  }
}

#[test]
fn default_fn_inherits_field_and_type_vis_across_modules() {
  assert_eq!(default_vis_scope::FieldVis::DEFAULT_X, 7);
  assert_eq!(default_vis_scope::FieldVis::default_x(), 7);
  assert_eq!(default_vis_scope::FieldVis { x: 1 }.x(), 1);
  assert_eq!(default_vis_scope::TypeVis::default_y(), 8);
  assert_eq!(default_vis_scope::TypeVis { y: 2 }.y(), 2);
}

// Attributed `macro_rules!` `$e:expr` group keeps its attributes and remains a value expression.
macro_rules! make_attributed_macro_default {
  ($s:expr) => {
    #[derive(View)]
    #[view(view = none)]
    struct AttributedMacroDefault {
      #[view(default(value = #[allow(deprecated)] $s, fn))]
      text: &'static str,
    }
  };
}
make_attributed_macro_default!("two words");

#[test]
fn attributed_macro_group_stays_an_expression() {
  assert_eq!(AttributedMacroDefault::default_text(), "two words");
  assert_eq!(
    AttributedMacroDefault {
      text: AttributedMacroDefault::default_text()
    }
    .text(),
    "two words"
  );
}

// Generic sequence storage carries `C: ::vitrina::Sequence` on `seq`, `clear`, and `without`.
#[derive(View)]
#[view(view = none)]
struct GenericSequence<C> {
  #[view(
    seq(len, is_empty, at, at_mut, contains, iter, iter_mut),
    clear,
    without,
    skip(get)
  )]
  items: C,
}

#[test]
fn generic_sequence_methods_compile_with_storage_bound() {
  let non_seq = GenericSequence { items: 0u8 };
  assert_eq!(non_seq.items, 0);

  let mut s = GenericSequence {
    items: vec![1u8, 2],
  };
  assert_eq!(s.items_len(), 2);
  assert!(!s.items_is_empty());
  assert_eq!(s.items_at(1), Some(&2));
  assert!(s.items_contains(&1));
  s.items_push(3);
  assert_eq!(s.items_pop(), Some(3));
  s.clear_items();
  assert!(s.items_is_empty());
  let s = GenericSequence { items: vec![9u8] }.without_items();
  assert!(s.items_is_empty());
}

// `skip(optional)` stays scoped to optional fields and leaves other fields' `ref`/`take`/`replace`
// alone while suppressing them on the optional field.
#[derive(View)]
#[view(view = none, ref, skip(optional))]
struct SkipOptionalAtType {
  count: u8,
  #[view(optional)]
  limit: Option<u8>,
}

#[derive(View)]
#[view(view = none, take, replace)]
struct SkipOptionalOnField {
  count: u8,
  #[view(optional, skip(optional))]
  limit: Option<u8>,
}

#[test]
fn skip_optional_leaves_plain_fields_alone() {
  let s = SkipOptionalAtType {
    count: 4,
    limit: Some(9),
  };
  assert_eq!(s.count_ref(), &4);
  assert_eq!(s.limit(), Some(9));

  let mut f = SkipOptionalOnField {
    count: 2,
    limit: Some(5),
  };
  assert_eq!(f.replace_count(7), 2);
  assert_eq!(f.take_count(), 7);
  assert_eq!(f.limit(), Some(5));
}

// Map and set consuming builders drop `insert`'s return value explicitly under `deny(unused_results)`.
#[deny(unused_results)]
mod deny_unused_results_builders {
  use std::collections::{BTreeMap, BTreeSet};

  use vitrina::View;

  #[derive(View)]
  #[view(view = none)]
  pub struct Bags {
    #[view(map(item = score))]
    scores: BTreeMap<u8, u8>,
    #[view(set(item = tag))]
    tags: BTreeSet<u8>,
  }

  pub fn run() {
    let bags = Bags {
      scores: BTreeMap::new(),
      tags: BTreeSet::new(),
    }
    .with_score(1, 10)
    .with_tag(7);
    assert_eq!(bags.scores().get(&1), Some(&10));
    assert!(bags.tags().contains(&7));
  }
}

#[test]
fn map_and_set_builders_compile_under_deny_unused_results() {
  deny_unused_results_builders::run();
}
