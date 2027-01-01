//! Goldens for allocator-parameterized fields (`Vec<T, A>`, `std::vec::Vec<T, A>`,
//! `Option<Vec<T, A>>`, `Box<[T], A>`, `Option<Box<T, A>>`, renamed allocator parameter, concrete
//! allocator `Vec<T, Lane>`, and generic `A` with no allocator field).
//!
//! These goldens verify that codegen handles every allocator-parameterized field spelling
//! cleanly without syntactic type recognition, and that existing goldens for non-allocator types
//! remain completely unchanged.

use syn::parse_quote;
use vitrina_codegen::{
  CtorModel, DefaultModel, DefaultSource, Family, FieldDefault, FieldShape, MutSpec,
  OptionalCollection, OptionalSeqRow, OptionalShape, RefMutSpec, RefSpec, ReplaceSpec, SeqKey,
  SeqShape, StructModel, StructShape, ViewImpl,
};

use super::common::{constant, getter, golden, ident, model, named, pub_vis, with_families};

#[test]
fn allocator_spellings_and_defaults() {
  let fills = with_families(
    named("fills", "Vec<u32, A>").with_shape(FieldShape::Seq(
      SeqShape::new().with_singular(ident("fill")),
    )),
    |mut f| {
      f.seq_mut().row_mut(SeqKey::Len).set_enabled(true);
      f.with_getters(vec![getter(constant())])
        .with_muts(vec![MutSpec::new().with_common(constant())])
        .with_refs(vec![RefSpec::new().with_common(constant())])
        .with_ref_muts(vec![RefMutSpec::new().with_common(constant())])
        .with_replaces(vec![ReplaceSpec::new()])
    },
  );
  let qualified = with_families(
    named("qualified", "std::vec::Vec<u16, A>").with_shape(FieldShape::Seq(SeqShape::new())),
    |f| {
      f.with_getters(vec![getter(constant())])
        .with_muts(vec![MutSpec::new().with_common(constant())])
    },
  );
  let maybe_list = with_families(
    named("maybe_list", "Option<Vec<u8, A>>")
      .with_shape(FieldShape::Optional(OptionalShape::new()))
      .with_optional_collection(OptionalCollection::Seq),
    |mut f| {
      f.optional_seq_mut()
        .row_mut(OptionalSeqRow::OrInsertWith)
        .set_enabled(true);
      f.optional_seq_mut()
        .row_mut(OptionalSeqRow::Replace)
        .set_enabled(true);
      f.with_getters(vec![getter(constant())])
        .with_muts(vec![MutSpec::new().with_common(constant())])
    },
  );
  let boxed_slice = with_families(named("boxed_slice", "Box<[u32], A>"), |f| {
    f.with_getters(vec![getter(constant())])
      .with_muts(vec![MutSpec::new().with_common(constant())])
      .with_replaces(vec![ReplaceSpec::new()])
  });
  let maybe_box = with_families(
    named("maybe_box", "Option<Box<u64, A>>")
      .with_shape(FieldShape::Optional(OptionalShape::new())),
    |f| {
      f.with_getters(vec![getter(constant())])
        .with_muts(vec![MutSpec::new().with_common(constant())])
    },
  );
  let m = model(vec![fills, qualified, maybe_list, boxed_slice, maybe_box])
    .with_generics(parse_quote!(<A: ::core::alloc::Allocator = ::std::alloc::Global>))
    .with_ctor(CtorModel::new(ident("new")));
  let text = golden("allocator_spellings_and_defaults", &m);
  for part in [
    "pub struct S<A: ::core::alloc::Allocator = ::std::alloc::Global>",
    "pub fn new(",
    "pub const fn fills(&self) -> ::vitrina::View<'_, Vec<u32, A>>",
    "pub fn replace_fills(&mut self, __vitrina_value: Vec<u32, A>) -> Vec<u32, A>",
    "pub const fn qualified(&self) -> ::vitrina::View<'_, std::vec::Vec<u16, A>>",
    "pub const fn maybe_list(&self) -> ::vitrina::View<'_, Option<Vec<u8, A>>>",
    "pub const fn boxed_slice(&self) -> ::vitrina::View<'_, Box<[u32], A>>",
    "pub const fn maybe_box(&self) -> ::vitrina::View<'_, Option<Box<u64, A>>>",
  ] {
    assert!(text.contains(part), "missing {part}\n{text}");
  }
}

#[test]
fn allocator_renamed_concrete_and_phantom() {
  // Renamed allocator parameter `Alloc`.
  let items = with_families(
    named("items", "Vec<u32, Alloc>").with_shape(FieldShape::Seq(
      SeqShape::new().with_singular(ident("item")),
    )),
    |f| f.with_replaces(vec![ReplaceSpec::new()]),
  );
  let renamed = StructModel::new(ident("Renamed"), StructShape::Named)
    .with_vis(pub_vis())
    .with_view_impl(ViewImpl::None)
    .with_generics(parse_quote!(<Alloc: ::core::alloc::Allocator = ::std::alloc::Global>))
    .with_ctor(CtorModel::new(ident("new")))
    .with_fields(vec![items]);
  let text = golden("allocator_renamed_param", &renamed);
  assert!(text.contains("impl<Alloc: ::core::alloc::Allocator> Renamed<Alloc>"));
  assert!(text.contains("pub fn take_items(&mut self) -> Vec<u32, Alloc>"));
  assert!(text.contains("Vec<u32, Alloc>: ::vitrina::__private::TakeDefault"));

  // Concrete allocator `Lane` with `take = false, replace`.
  let concrete_fills = with_families(
    named("fills", "Vec<u32, Lane>").with_shape(FieldShape::Seq(
      SeqShape::new().with_singular(ident("fill")),
    )),
    |f| {
      f.with_skips(vec![Family::Take])
        .with_replaces(vec![ReplaceSpec::new()])
    },
  );
  let concrete = StructModel::new(ident("Concrete"), StructShape::Named)
    .with_vis(pub_vis())
    .with_view_impl(ViewImpl::None)
    .with_ctor(CtorModel::new(ident("new")))
    .with_fields(vec![concrete_fills]);
  let text = golden("allocator_concrete_lane", &concrete);
  assert!(!text.contains("take_fills"), "{text}");
  assert!(text.contains(
    "pub fn replace_fills(&mut self, __vitrina_value: Vec<u32, Lane>) -> Vec<u32, Lane>"
  ));

  // Struct with `A: Allocator` and no allocator-bearing field.
  let id = named("id", "u64");
  let marker = with_families(named("_alloc", "::core::marker::PhantomData<A>"), |f| {
    f.with_skip_all(true)
  });
  let phantom = StructModel::new(ident("Phantom"), StructShape::Named)
    .with_vis(pub_vis())
    .with_view_impl(ViewImpl::None)
    .with_generics(parse_quote!(<A: ::core::alloc::Allocator = ::std::alloc::Global>))
    .with_ctor(CtorModel::new(ident("new")))
    .with_fields(vec![id, marker]);
  let text = golden("allocator_phantom", &phantom);
  assert!(text.contains("pub fn id(&self) -> ::vitrina::View<'_, u64>"));
  assert!(!text.contains("Default"), "{text}");

  // Defaulted allocator field: `new` and `Default` carry `Vec<u32, A>: Default`.
  let trade_id =
    named("id", "u64").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(0))));
  let trade_fills = with_families(
    named("fills", "Vec<u32, A>")
      .with_default(FieldDefault::new(DefaultSource::Default))
      .with_shape(FieldShape::Seq(
        SeqShape::new().with_singular(ident("fill")),
      )),
    |f| f,
  );
  let trade = StructModel::new(ident("Trade"), StructShape::Named)
    .with_vis(pub_vis())
    .with_view_impl(ViewImpl::None)
    .with_generics(parse_quote!(<A: ::core::alloc::Allocator = ::std::alloc::Global>))
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new())
    .with_fields(vec![trade_id, trade_fills]);
  let text = golden("allocator_trade_default", &trade);
  assert!(text.contains("Vec<u32, A>: ::core::default::Default"));
  assert!(text.contains("impl<A: ::core::alloc::Allocator> ::core::default::Default for Trade<A>"));
}
