//! The vitrina runtime.
//!
//! vitrina generates the accessors, constructors and enum helpers of a type, through a derive
//! macro for hand-written types and a codegen API for generated ones. This crate is the part a
//! user's code depends on: the traits that choose the most effective view of a field, and the
//! viewers that read one in a `const fn`. It also holds the shape traits that the methods of a
//! field's shape word call, [`Optional`], [`Sequence`], [`Mapping`], [`Set`],
//! [`OptionalSequence`], [`OptionalMapping`] and [`OptionalSet`]; [`Nullness`], the non-null
//! form of a type argument; [`Presence`], what an input says about one field; [`Given`], a member
//! of an input that has a default, and whether it was given; and [`Layer`],
//! [`Nested`] and [`Keyed`], which say what a type is a layer around. With the default `derive`
//! feature it also re-exports the `View` derive macro. It shares its name with the `View<'a, T>`
//! type alias. One `use vitrina::View` brings both into scope. The attribute macro `variants` comes
//! with it, and gives the variants of an enum with named fields structs of their own.
//!
//! The crate follows the house feature tiers: with no feature it is `no_std` and allocates
//! nothing, `alloc` adds the heap types, and `std` adds the standard library. `std` and `alloc`
//! are independent.
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, allow(unused_attributes))]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(all(not(feature = "std"), feature = "alloc"))]
extern crate alloc as std;

#[cfg(feature = "std")]
extern crate std;

mod given;
mod impls;
mod layers;
mod macros;
mod mapping;
mod nullness;
mod presence;
mod sequence;
mod set;
mod traits;
mod viewer;

#[cfg(all(test, feature = "indexmap_2"))]
mod test_hasher;

#[doc(hidden)]
pub mod __private;

pub use given::Given;
pub use layers::{Keyed, Layer, Nested, layer};
pub use mapping::{Key, MapLookup, Mapping, OptionalKey, OptionalMapping, OptionalValue, Value};
pub use nullness::Nullness;
pub use presence::Presence;
pub use sequence::{Item, OptionalItem, OptionalSequence, Sequence};
pub use set::{Member, OptionalMember, OptionalSet, Set, SetLookup};
pub use traits::{
  ConstOptionViewable, ConstOptionViewableMut, ConstViewable, ConstViewableMut, Inner, Optional,
  Ref, RefMut, View, ViewMut, Viewable, ViewableMut,
};
pub use viewer::{
  BorrowViewer, CopyViewer, OptionBorrowViewer, OptionCopyViewer, OptionRefMutViewer,
  OptionRefViewer, ReborrowMutViewer, ReborrowViewer, RefMutViewer, RefViewer,
};

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use viewer::{
  BoxMutViewer, BoxViewer, OptionBoxMutViewer, OptionBoxViewer, OptionSliceMutViewer,
  OptionSliceViewer, OptionStrMutViewer, OptionStrViewer, SliceMutViewer, SliceViewer,
  StrMutViewer, StrViewer,
};

/// Not public API: `viewable!` reaches `PhantomData` through this path.
#[doc(hidden)]
pub use core::marker::PhantomData as __PhantomData;

#[cfg(feature = "derive")]
#[cfg_attr(docsrs, doc(cfg(feature = "derive")))]
pub use vitrina_derive::{View, variants};

/// Compiles the examples of the skill that ships with the crate.
#[cfg(all(doctest, feature = "std", feature = "derive"))]
#[doc = include_str!("../skills/vitrina/SKILL.md")]
mod skill {}
