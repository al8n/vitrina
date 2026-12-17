// One module and one test per ecosystem feature. Each asserts the view values, and where the
// crate's accessor is a `const fn` it calls the const view in a `const fn` or a constant.

#[cfg(feature = "arrayvec_0_7")]
mod arrayvec {
  use arrayvec_0_7::{ArrayString, ArrayVec};

  use super::super::{runtime_view, runtime_view_mut};
  use crate::{Viewable, ViewableMut};

  #[test]
  fn arrayvec_0_7_views() {
    runtime_only!(ArrayVec<u8, 4>, ArrayString<8>, Option<ArrayVec<u8, 4>>);

    let mut vec = ArrayVec::<u8, 4>::new();
    vec.push(1);
    vec.push(2);
    assert_eq!(vec.view(), &[1, 2]);
    vec.view_mut()[0] = 9;
    assert_eq!(vec.view_ref().len(), 2);
    vec.view_ref_mut().push(3);
    assert_eq!(vec.as_slice(), &[9, 2, 3]);

    let mut string = ArrayString::<8>::from("ab").unwrap();
    assert_eq!(string.view(), "ab");
    string.view_mut().make_ascii_uppercase();
    assert_eq!(string.view_ref().as_str(), "AB");
    string.view_ref_mut().push('c');
    assert_eq!(string.as_str(), "ABc");
  }
}

#[cfg(feature = "bytes_1")]
mod bytes {
  use bytes_1::{Bytes, BytesMut};

  use super::super::{const_view_mut, runtime_view, runtime_view_mut};
  use crate::{Viewable, ViewableMut};

  const fn bytes_mut(bytes: &mut Bytes) -> &mut Bytes {
    cview_mut!(Bytes, bytes)
  }

  const fn maybe_bytes_mut(bytes: &mut Option<Bytes>) -> Option<&mut Bytes> {
    cview_mut!(Option<Bytes>, bytes)
  }

  #[test]
  fn bytes_1_views() {
    const_in_the_mutable_roles!(Bytes, Option<Bytes>);
    runtime_only!(BytesMut, Option<BytesMut>);

    let mut bytes = Bytes::from_static(b"ab");
    assert_eq!(bytes.view(), b"ab");
    assert_eq!(bytes.view_ref().len(), 2);
    assert_eq!(bytes_mut(&mut bytes).len(), 2);
    assert_eq!(bytes.view_ref_mut().len(), 2);
    let mut maybe = Some(bytes);
    assert_eq!(
      maybe_bytes_mut(&mut maybe).map(|bytes| bytes.len()),
      Some(2)
    );
    assert_eq!(maybe.view(), Some(&b"ab"[..]));

    let mut buffer = BytesMut::from(&b"ab"[..]);
    assert_eq!(buffer.view(), b"ab");
    buffer.view_mut()[0] = b'x';
    assert_eq!(buffer.view_ref().len(), 2);
    buffer.view_ref_mut().extend_from_slice(b"c");
    assert_eq!(&buffer[..], b"xbc");
  }
}

#[cfg(feature = "compact_str_0_10")]
mod compact_str {
  use compact_str_0_10::CompactString;

  use super::super::{const_view_mut, runtime_view, runtime_view_mut};
  use crate::{Viewable, ViewableMut};

  const fn string_mut(string: &mut CompactString) -> &mut CompactString {
    cview_mut!(CompactString, string)
  }

  const fn maybe_string_mut(string: &mut Option<CompactString>) -> Option<&mut CompactString> {
    cview_mut!(Option<CompactString>, string)
  }

  #[test]
  fn compact_str_0_10_views() {
    const_in_the_mutable_roles!(CompactString, Option<CompactString>);

    // A long static literal must not allocate or copy merely to take its mutable view.
    let mut long = CompactString::const_new("a static compact string longer than inline capacity");
    let before_ptr = long.as_ptr();
    assert!(!long.is_heap_allocated());
    let view: &mut CompactString = long.view_mut();
    assert_eq!(view.as_ptr(), before_ptr);
    assert!(!view.is_heap_allocated());
    assert_eq!(string_mut(&mut long).as_ptr(), before_ptr);
    assert!(!long.is_heap_allocated());

    let mut string = CompactString::new("ab");
    assert_eq!(string.view(), "ab");
    assert_eq!(string.view_ref().as_str(), "ab");
    string_mut(&mut string).push('c');
    assert_eq!(string.as_str(), "abc");
    string.view_ref_mut().push('d');
    assert_eq!(string.as_str(), "abcd");

    let mut maybe = Some(string);
    assert_eq!(maybe_string_mut(&mut maybe).map(|s| s.len()), Some(4));
    assert_eq!(maybe.view(), Some("abcd"));
  }
}

#[cfg(feature = "hipstr_0_8")]
mod hipstr_0_8 {
  use hipstr_0_8::{HipStr, LocalHipStr};

  use super::super::{const_view, const_view_mut, runtime_view, runtime_view_mut};
  use crate::{Viewable, ViewableMut};

  // `HipStr::as_str` is a `const fn`, so the read view is `const`.
  const STATIC: &HipStr<'static> = &HipStr::from_static("hi");
  const STATIC_LOCAL: &LocalHipStr<'static> = &LocalHipStr::from_static("hey");
  const SOME_STATIC: &Option<HipStr<'static>> = &Some(HipStr::from_static("hi"));
  const AS_STR: &str = cview!(HipStr<'static>, STATIC);
  const AS_LOCAL_STR: &str = cview!(LocalHipStr<'static>, STATIC_LOCAL);
  const MAYBE_STR: Option<&str> = cview!(Option<HipStr<'static>>, SOME_STATIC);

  const _: () = {
    assert!(AS_STR.len() == 2);
    assert!(AS_LOCAL_STR.len() == 3);
    assert!(MAYBE_STR.is_some());
  };

  const fn string_mut<'a, 'b>(string: &'a mut HipStr<'b>) -> &'a mut HipStr<'b> {
    cview_mut!(HipStr<'b>, string)
  }

  #[test]
  fn hipstr_0_8_views() {
    const_in_every_role!(
      HipStr<'static>,
      LocalHipStr<'static>,
      Option<HipStr<'static>>
    );

    assert_eq!(AS_STR, "hi");
    assert_eq!(AS_LOCAL_STR, "hey");
    assert_eq!(MAYBE_STR, Some("hi"));

    let mut string = HipStr::from("ab");
    assert_eq!(string.view(), "ab");
    assert_eq!(string.view_ref().len(), 2);
    assert_eq!(string_mut(&mut string).as_str(), "ab");
    assert_eq!(string.view_ref_mut().as_str(), "ab");

    let local = LocalHipStr::from("cd");
    assert_eq!(local.view(), "cd");
  }
}

#[cfg(feature = "hipstr_0_9")]
mod hipstr_0_9 {
  use hipstr_0_9::{HipStr, LocalHipStr};

  use super::super::{const_view, const_view_mut, runtime_view, runtime_view_mut};
  use crate::{Viewable, ViewableMut};

  // `HipStr::as_str` is a `const fn`, so the read view is `const`.
  const STATIC: &HipStr<'static> = &HipStr::from_static("hi");
  const STATIC_LOCAL: &LocalHipStr<'static> = &LocalHipStr::from_static("hey");
  const SOME_STATIC: &Option<HipStr<'static>> = &Some(HipStr::from_static("hi"));
  const AS_STR: &str = cview!(HipStr<'static>, STATIC);
  const AS_LOCAL_STR: &str = cview!(LocalHipStr<'static>, STATIC_LOCAL);
  const MAYBE_STR: Option<&str> = cview!(Option<HipStr<'static>>, SOME_STATIC);

  const _: () = {
    assert!(AS_STR.len() == 2);
    assert!(AS_LOCAL_STR.len() == 3);
    assert!(MAYBE_STR.is_some());
  };

  // 0.9's `DerefMut` copies a shared string, so the mutable view is `&mut HipStr`, which is `const`.
  const fn string_mut<'a, 'b>(string: &'a mut HipStr<'b>) -> &'a mut HipStr<'b> {
    cview_mut!(HipStr<'b>, string)
  }

  #[test]
  fn hipstr_0_9_views() {
    const_in_every_role!(
      HipStr<'static>,
      LocalHipStr<'static>,
      Option<HipStr<'static>>
    );

    assert_eq!(AS_STR, "hi");
    assert_eq!(AS_LOCAL_STR, "hey");
    assert_eq!(MAYBE_STR, Some("hi"));

    let mut string = HipStr::from("ab");
    assert_eq!(string.view(), "ab");
    assert_eq!(string.view_ref().len(), 2);
    assert_eq!(string_mut(&mut string).as_str(), "ab");
    assert_eq!(string.view_ref_mut().as_str(), "ab");

    let local = LocalHipStr::from("cd");
    assert_eq!(local.view(), "cd");
  }
}

#[cfg(feature = "indexmap_2")]
mod indexmap {
  use indexmap_2::{IndexMap, IndexSet};

  use super::super::{const_view, const_view_mut, runtime_view, runtime_view_mut};
  use crate::{Viewable, ViewableMut, test_hasher::State};

  type Map = IndexMap<u8, u8, State>;
  type Members = IndexSet<u8, State>;

  // The view is `&Self`, as for `HashMap` and `HashSet`, so every role is `const`.
  const fn map_ref(map: &Map) -> &Map {
    cview!(Map, map)
  }

  const fn map_mut(map: &mut Map) -> &mut Map {
    cview_mut!(Map, map)
  }

  const fn maybe_members(set: &Option<Members>) -> Option<&Members> {
    cview!(Option<Members>, set)
  }

  #[test]
  fn indexmap_2_views() {
    const_in_every_role!(Map, Members, Option<Map>, Option<Members>);

    let mut map = Map::default();
    map.view_mut().insert(1, 2);
    assert_eq!(map.view().len(), 1);
    map_mut(&mut map).insert(3, 4);
    assert_eq!(map_ref(&map).len(), 2);
    map.view_ref_mut().insert(5, 6);
    assert_eq!(map.view_ref().len(), 3);

    let mut set = Members::default();
    set.view_mut().insert(1);
    set.view_ref_mut().insert(2);
    assert_eq!((set.view().len(), set.view_ref().len()), (2, 2));
    let maybe = Some(set);
    assert_eq!(maybe_members(&maybe).map(IndexSet::len), Some(2));
    assert_eq!(maybe.view().map(IndexSet::len), Some(2));
  }
}

#[cfg(feature = "smallvec_1")]
mod smallvec {
  use smallvec_1::SmallVec;

  use super::super::{runtime_view, runtime_view_mut};
  use crate::{Viewable, ViewableMut};

  #[test]
  fn smallvec_1_views() {
    runtime_only!(SmallVec<[u8; 4]>, Option<SmallVec<[u8; 4]>>);

    let mut vec = SmallVec::<[u8; 4]>::new();
    vec.push(1);
    vec.push(2);
    assert_eq!(vec.view(), &[1, 2]);
    vec.view_mut()[0] = 9;
    assert_eq!(vec.view_ref().len(), 2);
    vec.view_ref_mut().push(3);
    assert_eq!(vec.as_slice(), &[9, 2, 3]);
    assert_eq!(Some(vec).view(), Some(&[9, 2, 3][..]));
  }
}

#[cfg(feature = "smol_str_0_3")]
mod smol_str {
  use smol_str_0_3::SmolStr;

  use super::super::{const_view_mut, runtime_view, runtime_view_mut};
  use crate::{Viewable, ViewableMut};

  const fn string_mut(string: &mut SmolStr) -> &mut SmolStr {
    cview_mut!(SmolStr, string)
  }

  const fn maybe_string_mut(string: &mut Option<SmolStr>) -> Option<&mut SmolStr> {
    cview_mut!(Option<SmolStr>, string)
  }

  #[test]
  fn smol_str_0_3_views() {
    const_in_the_mutable_roles!(SmolStr, Option<SmolStr>);

    let mut string = SmolStr::new("ab");
    assert_eq!(string.view(), "ab");
    assert_eq!(string.view_ref().len(), 2);
    assert_eq!(string_mut(&mut string).as_str(), "ab");
    assert_eq!(string.view_ref_mut().as_str(), "ab");
    let mut maybe = Some(string);
    assert_eq!(
      maybe_string_mut(&mut maybe).map(|string| string.len()),
      Some(2)
    );
    assert_eq!(maybe.view(), Some("ab"));
  }
}

#[cfg(feature = "uuid_1")]
mod uuid {
  use uuid_1::Uuid;

  use super::super::{const_view, const_view_mut, runtime_view, runtime_view_mut};
  use crate::{Viewable, ViewableMut};

  // A `Uuid` is `Copy`, so the view is the value, and every role is `const`.
  const ID: Uuid = Uuid::from_u128(1);
  const VIEW: Uuid = cview!(Uuid, &ID);
  const MAYBE: Option<Uuid> = cview!(Option<Uuid>, &Some(ID));

  const _: () = {
    assert!(VIEW.as_u128() == 1);
    assert!(MAYBE.is_some());
  };

  #[test]
  fn uuid_1_views() {
    const_in_every_role!(Uuid, Option<Uuid>);

    assert_eq!(VIEW, ID);
    assert_eq!(MAYBE, Some(ID));
    let mut id = Uuid::from_u128(2);
    assert_eq!(id.view(), Uuid::from_u128(2));
    assert_eq!(id.view_ref().as_u128(), 2);
    *id.view_mut() = Uuid::nil();
    assert_eq!(id, Uuid::nil());
    *id.view_ref_mut() = Uuid::from_u128(3);
    assert_eq!(id.as_u128(), 3);
    assert_eq!(Some(id).view(), Some(Uuid::from_u128(3)));
  }
}
