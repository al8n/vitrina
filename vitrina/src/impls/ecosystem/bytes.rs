//! `Bytes` and `BytesMut`, of `bytes` 1 (feature `bytes_1`).
//!
//! `Bytes` is immutable, so its mutable view is `&mut Bytes`, which is `const`; its read view,
//! `&[u8]`, goes through `Deref`, which is not. `BytesMut` has a safe `DerefMut`, so both of its
//! views are the slice, and neither is `const`.

use bytes_1::{Bytes, BytesMut};

crate::viewable! {
  const_mut impl [] Bytes {
    view<'a>(bytes) -> &'a [u8] { bytes }
    view_ref<'a>(bytes) -> &'a Bytes { bytes }
    view_mut<'a>(bytes) -> &'a mut Bytes { bytes }
    view_ref_mut<'a>(bytes) -> &'a mut Bytes { bytes }
  }
}

crate::viewable! {
  runtime impl [] BytesMut {
    view<'a>(bytes) -> &'a [u8] { bytes }
    view_ref<'a>(bytes) -> &'a BytesMut { bytes }
    view_mut<'a>(bytes) -> &'a mut [u8] { bytes }
    view_ref_mut<'a>(bytes) -> &'a mut BytesMut { bytes }
  }
}
