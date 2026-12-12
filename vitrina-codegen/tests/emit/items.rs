//! The two emit modes: the item, the view impls of the item itself, and enums.

use quote::quote;
use syn::{Generics, parse_quote};
use vitrina_codegen::{
  CtorModel, DefaultMode, DefaultModel, DefaultSource, EnumModel, Families, FieldDefault,
  FieldIdent, FieldModel, StructModel, StructShape, VariantModel, ViewImpl, ViewSpec,
};

use super::common::{
  attr, constant, getter, golden, golden_enum, ident, model, named, pretty, pub_vis, ty,
};

#[test]
fn emit_item_keeps_fields_private_and_attrs() {
  let field = named("name", "String")
    .with_docs(vec!["The name.".to_owned()])
    .with_attrs(vec![attr(quote!(#[allow(dead_code)]))]);
  let text = golden(
    "emit_item_keeps_fields_private_and_attrs",
    &model(vec![field, named("id", "u64")])
      .with_docs(vec!["A client.".to_owned(), "With two lines.".to_owned()])
      .with_derives(vec![parse_quote!(Debug), parse_quote!(Clone)])
      .with_item_attrs(vec![attr(quote!(#[allow(dead_code)]))]),
  );
  // Docs, then the derive, then the attributes; fields have no visibility.
  assert!(text.contains(
    "/// A client.\n/// With two lines.\n#[derive(Debug, Clone)]\n#[allow(dead_code)]\npub struct S {\n    /// The name.\n    #[allow(dead_code)]\n    name: String,\n    id: u64,\n}"
  ));
}

#[test]
fn a_fields_attributes_pass_through() {
  // vitrina reads no serde or clap attribute (§23): a generator puts them among a field's
  // attributes, which the item keeps in order.
  let field = named("port", "u16").with_attrs(vec![
    attr(quote!(#[allow(dead_code)])),
    attr(quote!(#[serde(default = "Self::default_port")])),
    attr(quote!(#[arg(long, default_value_t = Self::DEFAULT_PORT)])),
  ]);
  let text = pretty(model(vec![field]).emit_item().unwrap());
  assert!(text.contains(
    "    #[allow(dead_code)]\n    #[serde(default = \"Self::default_port\")]\n    #[arg(long, default_value_t = Self::DEFAULT_PORT)]\n    port: u16,"
  ));
  // `emit_impls` never writes the item.
  let impls = pretty(model(vec![named("port", "u16")]).emit_impls().unwrap());
  assert!(!impls.contains("struct"));
}

#[test]
fn derived_type_views_as_ref_self() {
  // `ViewImpl::ByRef`: the four view traits through `RefViewer<Self>` and `RefMutViewer<Self>`,
  // and `ConstOptionViewable` and its mutable twin, so `Option<S>` has a const view.
  let text = golden(
    "derived_type_views_as_ref_self",
    &StructModel::new(ident("S"), StructShape::Named)
      .with_vis(pub_vis())
      .with_fields(vec![named("id", "u32")]),
  );
  for part in [
    "impl ::vitrina::Viewable for S {\n    type View<'a> = &'a Self where Self: 'a;",
    "impl ::vitrina::ViewableMut for S {",
    "type Viewer = ::vitrina::RefViewer<Self>;",
    "const VIEWER: ::vitrina::RefViewer<Self> = ::vitrina::RefViewer::new();",
    "type ViewerMut = ::vitrina::RefMutViewer<Self>;",
    "impl ::vitrina::ConstOptionViewable for S {",
    "type OptionViewer = ::vitrina::OptionRefViewer<Self>;",
    "type OptionViewerMut = ::vitrina::OptionRefMutViewer<Self>;",
  ] {
    assert!(text.contains(part), "{part}");
  }
}

#[test]
fn derived_type_views_as_ref_self_in_a_field() {
  // The item itself is viewed in a field of another type, `const`.
  let holder = model(vec![named("one", "Option<S>"), named("many", "Vec<S>")])
    .with_ident(ident("Holder"))
    .with_defaults(Families::new().with_getters(vec![getter(constant())]));
  golden("derived_type_views_as_ref_self_in_a_field", &holder);
}

#[test]
fn view_copy_is_a_copy_through_copy_viewer() {
  // `view = copy`: the read side is by value, the mutable side `&mut Self`, and every impl is
  // `where Self: Copy`.
  let text = golden(
    "view_copy_is_a_copy_through_copy_viewer",
    &StructModel::new(ident("Meters"), StructShape::Tuple)
      .with_vis(pub_vis())
      .with_derives(vec![parse_quote!(Clone), parse_quote!(Copy)])
      .with_view_impl(ViewImpl::ByCopy)
      .with_fields(vec![FieldModel::new(FieldIdent::Index(0), ty("u32"))]),
  );
  for part in [
    "impl ::vitrina::Viewable for Meters\nwhere\n    Self: ::core::marker::Copy,\n{\n    type View<'a> = Self where Self: 'a;",
    "type Viewer = ::vitrina::CopyViewer<Self>;",
    "type OptionViewer = ::vitrina::OptionCopyViewer<Self>;",
    "type ViewerMut = ::vitrina::RefMutViewer<Self>;",
    "        *self\n",
  ] {
    assert!(text.contains(part), "{part}");
  }
}

#[test]
fn view_copy_is_a_copy_through_copy_viewer_in_a_field() {
  let holder = model(vec![
    named("length", "Meters"),
    named("reach", "Option<Meters>"),
  ])
  .with_ident(ident("Trip"))
  .with_defaults(Families::new().with_getters(vec![getter(constant())]));
  golden(
    "view_copy_is_a_copy_through_copy_viewer_in_a_field",
    &holder,
  );
}

#[test]
fn view_none_writes_no_view_impl() {
  let text = golden(
    "view_none_writes_no_view_impl",
    &StructModel::new(ident("S"), StructShape::Named)
      .with_vis(pub_vis())
      .with_view_impl(ViewImpl::None)
      .with_fields(vec![named("id", "u32")]),
  );
  assert!(!text.contains("impl ::vitrina"));
}

#[test]
fn the_view_impls_carry_the_generics_and_a_fresh_lifetime() {
  // The item declares `'a`, which the impls' associated types must not shadow.
  let generics: Generics = parse_quote!(<'a, T: Clone>);
  let generics = Generics {
    where_clause: Some(parse_quote!(where Vec<T>: ::core::fmt::Debug)),
    ..generics
  };
  let text = golden(
    "the_view_impls_carry_the_generics_and_a_fresh_lifetime",
    &StructModel::new(ident("S"), StructShape::Named)
      .with_vis(pub_vis())
      .with_generics(generics)
      .with_fields(vec![named("r", "&'a T")])
      .with_defaults(Families::new().with_skip_all(true)),
  );
  assert!(text.contains("impl<'a, T: Clone> ::vitrina::Viewable for S<'a, T>\nwhere\n    Vec<T>: ::core::fmt::Debug,\n{\n    type View<'a_> = &'a_ Self"));
}

#[test]
fn an_enum_gets_the_same_view_impls() {
  let mut model = EnumModel::new(ident("Shape"))
    .with_vis(pub_vis())
    .with_docs(vec!["A shape.".to_owned()])
    .with_derives(vec![parse_quote!(Debug)]);
  model.push_variant(VariantModel::new(ident("Dot")).with_docs(vec!["No payload.".to_owned()]));
  model.push_variant(VariantModel::new(ident("Line")).with_payload(ty("u32")));
  let text = golden_enum("an_enum_gets_the_same_view_impls", &model);
  assert!(text.contains("/// A shape.\n#[derive(Debug)]\npub enum Shape {\n    /// No payload.\n    Dot,\n    Line(u32),\n}"));
  assert!(text.contains("impl ::vitrina::ConstOptionViewableMut for Shape {"));
}

#[test]
fn an_enum_with_view_none_is_only_the_item() {
  let model = EnumModel::new(ident("Shape")).with_view_impl(ViewImpl::None);
  assert!(model.emit_impls().unwrap().is_empty());
}

#[test]
fn a_struct_without_methods_has_no_empty_impl() {
  let defaults = Families::new().with_skip_all(true);
  let model = model(vec![named("id", "u32")]).with_defaults(defaults);
  assert!(model.emit_impls().unwrap().is_empty());
}

#[test]
fn item_level_cfg_gates_impls() {
  // Direct `#[cfg(...)]` on a struct propagates to inherent, `Default`, and all view trait impls.
  let text = golden(
    "item_level_cfg_gates_impls",
    &StructModel::new(ident("Gated"), StructShape::Named)
      .with_vis(pub_vis())
      .with_item_attrs(vec![attr(quote!(#[cfg(any())]))])
      .with_fields(vec![named("id", "u32")])
      .with_ctor(CtorModel::new(ident("new")))
      .with_default(DefaultModel::new().with_mode(DefaultMode::Fields)),
  );
  // Item + inherent impl + Default impl + 6 view trait impls = 9 occurrences.
  assert_eq!(text.matches("#[cfg(any())]").count(), 9);
}

#[test]
fn item_level_cfg_attr_gates_impls() {
  // `#[cfg_attr(A, ..., cfg(B))]` propagates `#[cfg(any(not(A), B))]` to every generated impl,
  // ignoring non-`cfg` attributes inside `cfg_attr`.
  let text = golden(
    "item_level_cfg_attr_gates_impls",
    &StructModel::new(ident("GatedAttr"), StructShape::Named)
      .with_vis(pub_vis())
      .with_item_attrs(vec![
        attr(quote!(#[cfg_attr(all(), derive(Debug), cfg(any()))])),
        attr(quote!(#[cfg_attr(all(), allow(dead_code))])),
      ])
      .with_fields(vec![named("id", "u32")])
      .with_default(DefaultModel::new().with_mode(DefaultMode::Fields)),
  );
  assert_eq!(text.matches("#[cfg(any(not(all()), any()))]").count(), 8);
  assert!(!text.contains("allow(dead_code)]\nimpl"));
}

#[test]
fn unsized_struct_gets_default_views() {
  // A dynamically sized struct (`T: ?Sized`) compiles with default `ViewImpl::ByRef`, including
  // `OptionRefViewer<Self>` and `OptionRefMutViewer<Self>`.
  let field = FieldModel::new(FieldIdent::Index(0), ty("T")).with_families(
    Families::new().with_getters(vec![getter(constant()).with_view(ViewSpec::ByRef)]),
  );
  let generics: Generics = parse_quote!(<T: ?Sized>);
  let text = golden(
    "unsized_struct_gets_default_views",
    &StructModel::new(ident("Tail"), StructShape::Tuple)
      .with_vis(pub_vis())
      .with_generics(generics)
      .with_fields(vec![field]),
  );
  assert!(text.contains("pub struct Tail<T: ?Sized>(T);"));
  assert!(text.contains("impl<T: ?Sized> ::vitrina::ConstOptionViewable for Tail<T>"));
  assert!(text.contains("impl<T: ?Sized> ::vitrina::ConstOptionViewableMut for Tail<T>"));
}

#[test]
fn borrowed_impls_compile_under_forbid_single_use_lifetimes() {
  // Whole-item codegen for a borrowed struct emits zero `#[allow(single_use_lifetimes)]`
  // attributes, elides `'a` on impls that do not mention it (`__vitrina_default_1`, `Default`),
  // and names `Borrowed<'a>` in view trait impls so `#![forbid(single_use_lifetimes)]` passes.
  let src =
    named("src", "&'a str").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(""))));
  let port =
    named("port", "u16").with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(80))));
  let text = golden(
    "borrowed_impls_compile_under_forbid_single_use_lifetimes",
    &StructModel::new(ident("Borrowed"), StructShape::Named)
      .with_vis(pub_vis())
      .with_generics(parse_quote!(<'a>))
      .with_fields(vec![src, port])
      .with_default(DefaultModel::new().with_mode(DefaultMode::Fields)),
  );
  assert!(!text.contains("single_use_lifetimes"));
  assert!(
    text
      .contains("impl Borrowed<'_> {\n    #[inline(always)]\n    fn __vitrina_default_1() -> u16")
  );
  assert!(text.contains("impl ::core::default::Default for Borrowed<'_>"));
  assert!(text.contains("impl<'a> ::vitrina::Viewable for Borrowed<'a>"));
}
