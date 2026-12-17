//! A hasher for the tests of `IndexMap` and `IndexSet`, which have no default hasher without
//! `std`.

use core::hash::{BuildHasherDefault, Hasher};

/// FNV-1a, 64-bit: deterministic, and enough for the small maps of a test.
pub(crate) struct Fnv(u64);

impl Default for Fnv {
  fn default() -> Self {
    Self(0xcbf2_9ce4_8422_2325)
  }
}

impl Hasher for Fnv {
  fn finish(&self) -> u64 {
    self.0
  }

  fn write(&mut self, bytes: &[u8]) {
    for byte in bytes {
      self.0 = (self.0 ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3);
    }
  }
}

/// The hasher of every `IndexMap` and `IndexSet` in the tests.
pub(crate) type State = BuildHasherDefault<Fnv>;
