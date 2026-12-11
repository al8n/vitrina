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
    view(v) -> &'a ConstRecord { v }
    view_ref(v) -> &'a ConstRecord { v }
    view_mut(v) -> &'a mut ConstRecord { v }
    view_ref_mut(v) -> &'a mut ConstRecord { v }
  }
}

pub struct ConstMutRecord(pub u8);

vitrina::viewable! {
  const_mut impl [] ConstMutRecord {
    view(v) -> &'a ConstMutRecord { v }
    view_ref(v) -> &'a ConstMutRecord { v }
    view_mut(v) -> &'a mut ConstMutRecord { v }
    view_ref_mut(v) -> &'a mut ConstMutRecord { v }
  }
}

pub struct RuntimeRecord(pub u8);

vitrina::viewable! {
  runtime impl [] RuntimeRecord {
    view(v) -> &'a RuntimeRecord { v }
    view_ref(v) -> &'a RuntimeRecord { v }
    view_mut(v) -> &'a mut RuntimeRecord { v }
    view_ref_mut(v) -> &'a mut RuntimeRecord { v }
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
}
