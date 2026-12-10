//! The impls for the types of `std` that `alloc` does not have.

use std::{
  collections::{HashMap, HashSet},
  ffi::{OsStr, OsString},
  path::{Path, PathBuf},
  sync::{Mutex, OnceLock, RwLock},
  time::{Instant, SystemTime},
};

// The two clocks are `Copy`: the view is a copy.
copy_types!(Instant, SystemTime);

// Locks, `OnceLock` and the hash collections: the view is `&Self`.
ref_types!(
  [T] Mutex<T>,
  [T] RwLock<T>,
  [T] OnceLock<T>,
  [K, V, S] HashMap<K, V, S>,
  [T, S] HashSet<T, S>,
);

// `PathBuf` and `OsString`: the views are `&Path` and `&OsStr`, which `Deref` provides. None of
// `as_path`, `as_os_str` and the mutable `Deref` is `const` at the MSRV, so every role is runtime.
crate::viewable! {
  runtime impl [] PathBuf {
    view(path) -> &'a Path { path }
    view_ref(path) -> &'a PathBuf { path }
    view_mut(path) -> &'a mut Path { path }
    view_ref_mut(path) -> &'a mut PathBuf { path }
  }
}

crate::viewable! {
  runtime impl [] OsString {
    view(string) -> &'a OsStr { string }
    view_ref(string) -> &'a OsString { string }
    view_mut(string) -> &'a mut OsStr { string }
    view_ref_mut(string) -> &'a mut OsString { string }
  }
}
