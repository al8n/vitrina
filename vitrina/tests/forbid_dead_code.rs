//! Verifies all three `viewable!` modes (`impl`, `const_mut`, `runtime`) in a downstream crate
//! with `#![forbid(dead_code, unreachable_pub, single_use_lifetimes)]`.
#![forbid(dead_code, unreachable_pub, single_use_lifetimes)]

use vitrina::{
  ConstOptionViewable, ConstOptionViewableMut, ConstViewable, ConstViewableMut, View, ViewMut,
  Viewable, ViewableMut,
};

pub struct ConstRecord(pub u8);

vitrina::viewable! {
  impl [] ConstRecord {
    view<'a>(v) -> &'a ConstRecord { v }
    view_ref<'a>(v) -> &'a ConstRecord { v }
    view_mut<'a>(v) -> &'a mut ConstRecord { v }
    view_ref_mut<'a>(v) -> &'a mut ConstRecord { v }
  }
}

pub struct ConstMutRecord(pub u8);

vitrina::viewable! {
  const_mut impl [] ConstMutRecord {
    view<'a>(v) -> &'a ConstMutRecord { v }
    view_ref<'a>(v) -> &'a ConstMutRecord { v }
    view_mut<'a>(v) -> &'a mut ConstMutRecord { v }
    view_ref_mut<'a>(v) -> &'a mut ConstMutRecord { v }
  }
}

pub struct RuntimeRecord(pub u8);

vitrina::viewable! {
  runtime impl [] RuntimeRecord {
    view<'a>(v) -> &'a RuntimeRecord { v }
    view_ref<'a>(v) -> &'a RuntimeRecord { v }
    view_mut<'a>(v) -> &'a mut RuntimeRecord { v }
    view_ref_mut<'a>(v) -> &'a mut RuntimeRecord { v }
  }
}

pub struct ConstPair<'s>(pub &'s str);

vitrina::viewable! {
  impl ['s] ConstPair<'s> {
    view(v) -> &'s str { v.0 }
    view_ref<'a>(v) -> &'a Self { v }
    view_mut<'a>(v) -> &'a mut Self { v }
    view_ref_mut<'a>(v) -> &'a mut Self { v }
  }
}

pub struct ConstMutPair<'s>(pub &'s str);

vitrina::viewable! {
  const_mut impl ['s] ConstMutPair<'s> {
    view(v) -> &'s str { v.0 }
    view_ref<'a>(v) -> &'a Self { v }
    view_mut<'a>(v) -> &'a mut Self { v }
    view_ref_mut<'a>(v) -> &'a mut Self { v }
  }
}

pub struct RuntimePair<'s>(pub &'s str);

vitrina::viewable! {
  runtime impl ['s] RuntimePair<'s> {
    view(v) -> &'s str { v.0 }
    view_ref<'a>(v) -> &'a Self { v }
    view_mut<'a>(v) -> &'a mut Self { v }
    view_ref_mut<'a>(v) -> &'a mut Self { v }
  }
}

const fn check_const(rec: &ConstRecord) -> View<'_, ConstRecord> {
  <<ConstRecord as ConstViewable>::Viewer>::view(&<ConstRecord as ConstViewable>::VIEWER, rec)
}

const fn check_const_opt(rec: &Option<ConstRecord>) -> Option<View<'_, ConstRecord>> {
  <<ConstRecord as ConstOptionViewable>::OptionViewer>::view(
    &<ConstRecord as ConstOptionViewable>::OPTION_VIEWER,
    rec,
  )
}

const fn check_const_mut(rec: &mut ConstMutRecord) -> ViewMut<'_, ConstMutRecord> {
  <<ConstMutRecord as ConstViewableMut>::ViewerMut>::view_mut(
    &<ConstMutRecord as ConstViewableMut>::VIEWER_MUT,
    rec,
  )
}

const fn check_const_mut_opt(
  rec: &mut Option<ConstMutRecord>,
) -> Option<ViewMut<'_, ConstMutRecord>> {
  <<ConstMutRecord as ConstOptionViewableMut>::OptionViewerMut>::view_mut(
    &<ConstMutRecord as ConstOptionViewableMut>::OPTION_VIEWER_MUT,
    rec,
  )
}

#[test]
fn all_three_viewable_modes_compile_and_run_under_forbid_dead_code() {
  let mut a = ConstRecord(10);
  assert_eq!(check_const(&a).0, 10);
  assert_eq!(Viewable::view_ref(&a).0, 10);
  ViewableMut::view_mut(&mut a).0 = 11;
  assert_eq!(ViewableMut::view_ref_mut(&mut a).0, 11);
  let opt_a = Some(ConstRecord(12));
  assert_eq!(check_const_opt(&opt_a).unwrap().0, 12);

  let mut b = ConstMutRecord(20);
  check_const_mut(&mut b).0 = 21;
  assert_eq!(Viewable::view(&b).0, 21);
  assert_eq!(Viewable::view_ref(&b).0, 21);
  assert_eq!(ViewableMut::view_ref_mut(&mut b).0, 21);
  let mut opt_b = Some(ConstMutRecord(22));
  check_const_mut_opt(&mut opt_b).unwrap().0 = 23;
  assert_eq!(opt_b.unwrap().0, 23);

  let mut c = RuntimeRecord(30);
  assert_eq!(Viewable::view(&c).0, 30);
  assert_eq!(Viewable::view_ref(&c).0, 30);
  ViewableMut::view_mut(&mut c).0 = 31;
  assert_eq!(ViewableMut::view_ref_mut(&mut c).0, 31);

  let mut p1 = ConstPair("alpha");
  assert_eq!(Viewable::view(&p1), "alpha");
  assert_eq!(Viewable::view_ref(&p1).0, "alpha");
  ViewableMut::view_mut(&mut p1).0 = "beta";
  assert_eq!(ViewableMut::view_ref_mut(&mut p1).0, "beta");

  let mut p2 = ConstMutPair("gamma");
  assert_eq!(Viewable::view(&p2), "gamma");
  ViewableMut::view_mut(&mut p2).0 = "delta";
  assert_eq!(Viewable::view_ref(&p2).0, "delta");
  assert_eq!(ViewableMut::view_ref_mut(&mut p2).0, "delta");

  let mut p3 = RuntimePair("eps");
  assert_eq!(Viewable::view(&p3), "eps");
  ViewableMut::view_mut(&mut p3).0 = "zeta";
  assert_eq!(Viewable::view_ref(&p3).0, "zeta");
  assert_eq!(ViewableMut::view_ref_mut(&mut p3).0, "zeta");
}
