//! The impls for the types of other crates, one module and one feature per crate.
//!
//! A type is `const` where the crate's own accessor is a `const fn` at the pinned version, and
//! runtime otherwise; each module says which.

#[cfg(feature = "arrayvec_0_7")]
mod arrayvec;
#[cfg(feature = "bytes_1")]
mod bytes;
#[cfg(feature = "compact_str_0_10")]
mod compact_str;
#[cfg(feature = "hipstr_0_8")]
mod hipstr_0_8;
#[cfg(feature = "hipstr_0_9")]
mod hipstr_0_9;
#[cfg(feature = "indexmap_2")]
mod indexmap;
#[cfg(feature = "smallvec_1")]
mod smallvec;
#[cfg(feature = "smol_str_0_3")]
mod smol_str;
#[cfg(feature = "uuid_1")]
mod uuid;
