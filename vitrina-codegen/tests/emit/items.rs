//! The two emit modes: the item, the view impls of the item itself, and enums.

use quote::{ToTokens, quote};
use syn::{Generics, parse_quote};
use vitrina_codegen::{
  AsStrSpec, CommonOptions, CtorModel, DefaultMode, DefaultModel, DefaultSource, EnumModel,
  Families, FieldDefault, FieldIdent, FieldModel, FromStrSpec, StructModel, StructShape,
  VariantFamilies, VariantModel, ViewImpl, ViewSpec,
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
  // A generator puts serde and clap attributes among a field's attributes. The item keeps them
  // in order, and vitrina does not read them.
  let field = named("port", "u16").with_attrs(vec![
    attr(quote!(#[allow(dead_code)])),
    attr(quote!(#[serde(default = "S::default_port")])),
    attr(quote!(#[arg(long, default_value_t = Self::DEFAULT_PORT)])),
  ]);
  let text = pretty(model(vec![field]).emit_item().unwrap());
  assert!(text.contains(
    "    #[allow(dead_code)]\n    #[serde(default = \"S::default_port\")]\n    #[arg(long, default_value_t = Self::DEFAULT_PORT)]\n    port: u16,"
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
fn reserved_alias_omits_defaults_and_keeps_active_arguments() {
  fn computed_default(generics: &mut Generics) {
    generics.const_params_mut().next().unwrap().default =
      Some((Default::default(), parse_quote!(1 + 2)));
  }

  let mut generics: Generics = parse_quote!(<const N: usize>);
  computed_default(&mut generics);
  let page = StructModel::new(ident("Page"), StructShape::Unit)
    .with_generics(generics)
    .with_item_attrs(vec![attr(quote!(#[deprecated]))])
    .with_view_impl(ViewImpl::None)
    .with_ctor(CtorModel::new(ident("new")));
  let item: String = page
    .emit_item()
    .unwrap()
    .to_string()
    .split_whitespace()
    .collect();
  assert!(item.contains("structPage<constN:usize={1+2}>;"), "{item}");
  for tokens in [page.emit_item().unwrap(), page.emit_impls().unwrap()] {
    let text: String = tokens.to_string().split_whitespace().collect();
    assert!(
      text.contains("type__VitrinaItem<constN:usize>=Page<{N}>;"),
      "{text}"
    );
    assert!(!text.contains("type__VitrinaItem<constN:usize="), "{text}");
  }

  let mut mixed: Generics = parse_quote!(<T = u8, const N: usize>);
  computed_default(&mut mixed);
  let page = StructModel::new(ident("Page"), StructShape::Named)
    .with_generics(mixed)
    .with_item_attrs(vec![attr(quote!(#[deprecated]))])
    .with_view_impl(ViewImpl::None)
    .with_defaults(Families::new().with_skip_all(true))
    .with_fields(vec![named("marker", "::core::marker::PhantomData<T>")])
    .with_ctor(CtorModel::new(ident("new")));
  let item: String = page
    .emit_item()
    .unwrap()
    .to_string()
    .split_whitespace()
    .collect();
  assert!(
    item.contains("structPage<T=u8,constN:usize={1+2}>"),
    "{item}"
  );
  for tokens in [page.emit_item().unwrap(), page.emit_impls().unwrap()] {
    let text: String = tokens.to_string().split_whitespace().collect();
    assert!(
      text.contains("type__VitrinaItem<T,constN:usize>=Page<T,{N}>;"),
      "{text}"
    );
  }

  let mut gated: Generics = parse_quote!(<
    'a,
    #[allow(non_camel_case_types)] t = &'a u8,
    const N: usize,
    #[cfg(all())] const A: usize = 1,
    #[cfg(any())] const B: usize = 2,
    #[cfg(not(all()))] const C: usize = 3,
    #[cfg(not(any()))] const D: usize = 4,
    #[cfg(all(all()))] const E: usize = 5,
  >);
  computed_default(&mut gated);
  let page = page
    .with_generics(gated)
    .with_fields(vec![named("marker", "::core::marker::PhantomData<&'a t>")]);
  let item: String = page
    .emit_item()
    .unwrap()
    .to_string()
    .split_whitespace()
    .collect();
  assert!(item.contains("t=&'au8,constN:usize={1+2}"), "{item}");
  for tokens in [page.emit_item().unwrap(), page.emit_impls().unwrap()] {
    let text: String = tokens.to_string().split_whitespace().collect();
    let alias = &text[text
      .find("macro_rules!__vitrina_alias_emit")
      .expect("macro-chain alias")..];
    assert!(
      alias.contains("#[allow(non_camel_case_types)]t,"),
      "{alias}"
    );
    assert!(
      alias.contains("constN:usize,") && alias.contains("{N},"),
      "{alias}"
    );
    for name in ["N", "A", "B", "C", "D", "E"] {
      assert!(!alias.contains(&format!("const{name}:usize=")), "{alias}");
    }
  }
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
  // while the conditional lint allowance reaches the view impls.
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
  assert_eq!(
    text.matches("#[cfg_attr(all(), allow(dead_code))]").count(),
    9
  );
}

#[test]
fn view_impls_forward_ordered_item_lints_in_every_emission_branch() {
  fn check(tokens: proc_macro2::TokenStream, count: usize, includes_item: bool) {
    let text: String = pretty(tokens).split_whitespace().collect();
    let lints = "#[allow(unused)]#[cfg_attr(all(),allow(deprecated))]\
      #[cfg_attr(all(all(),any()),allow(unused_variables))]#[cfg_attr(any(),warn(dead_code))]";
    assert_eq!(text.matches(lints).count(), count, "{text}");
    assert_eq!(
      text.matches("#[repr(C)]").count(),
      usize::from(includes_item)
    );
  }

  let attrs = vec![
    attr(quote!(#[allow(unused)])),
    attr(quote!(#[cfg_attr(all(), allow(deprecated))])),
    attr(quote!(#[r#cfg_attr(all(), r#cfg_attr(any(), r#expect(unused_variables)))])),
    attr(quote!(#[cfg_attr(any(), warn(dead_code))])),
    attr(quote!(#[repr(C)])),
  ];
  let generics: Generics = parse_quote!(<T: Legacy>);
  let structure = StructModel::new(ident("S"), StructShape::Named)
    .with_generics(generics.clone())
    .with_item_attrs(attrs.clone())
    .with_fields(vec![named("value", "T")])
    .with_defaults(Families::new().with_skip_all(true));
  check(structure.emit_impls().unwrap(), 6, false);
  check(structure.emit_item().unwrap(), 6, true);

  let enumeration = EnumModel::new(ident("E"))
    .with_generics(generics)
    .with_item_attrs(attrs.clone())
    .with_variants(vec![
      VariantModel::new(ident("Value")).with_payload(ty("T")),
    ])
    .with_defaults(VariantFamilies::new().with_skip_all(true));
  check(enumeration.emit_impls().unwrap(), 6, false);
  check(enumeration.emit_item().unwrap(), 6, true);

  let branched: Generics = parse_quote!(<T: Legacy, #[cfg(all())] A>);
  let structure = structure.clone().with_generics(branched);
  check(structure.emit_impls().unwrap(), 12, false);
  check(structure.emit_item().unwrap(), 12, true);

  let macro_fallback: Generics = parse_quote!(<
    T: Legacy,
    #[cfg(all())] A,
    #[cfg(any())] B,
    #[cfg(not(all()))] C,
    #[cfg(not(any()))] D,
    #[cfg(all(all()))] Z,
  >);
  let structure = structure.with_generics(macro_fallback.clone());
  check(structure.emit_impls().unwrap(), 6, false);
  check(structure.emit_item().unwrap(), 6, true);
  let enumeration = enumeration.with_generics(macro_fallback);
  check(enumeration.emit_impls().unwrap(), 6, false);
  check(enumeration.emit_item().unwrap(), 6, true);
}

#[test]
fn view_impl_forbid_is_gated_away_when_the_item_is_deprecated() {
  let conditional = StructModel::new(ident("S"), StructShape::Named)
    .with_fields(vec![named("value", "u8")])
    .with_defaults(Families::new().with_skip_all(true))
    .with_item_attrs(vec![
      attr(quote!(#[cfg_attr(all(), deprecated)])),
      attr(quote!(#[forbid(deprecated)])),
      attr(quote!(#[cfg_attr(any(), allow(unused))])),
      attr(quote!(#[allow(non_camel_case_types)])),
    ]);
  for tokens in [
    conditional.emit_impls().unwrap(),
    conditional.emit_item().unwrap(),
  ] {
    let text: String = pretty(tokens).split_whitespace().collect();
    let lints = "#[cfg_attr(not(all()),forbid(deprecated))]\
      #[cfg_attr(any(),allow(unused))]\
      #[allow(non_camel_case_types)]\
      #[cfg_attr(all(),allow(deprecated))]";
    assert_eq!(text.matches(lints).count(), 6, "{text}");
  }

  let deprecated = conditional.with_item_attrs(vec![
    attr(quote!(#[deprecated])),
    attr(quote!(#[forbid(deprecated)])),
    attr(quote!(#[allow(non_camel_case_types)])),
  ]);
  let text: String = pretty(deprecated.emit_impls().unwrap())
    .split_whitespace()
    .collect();
  assert_eq!(text.matches("#[allow(deprecated)]").count(), 6, "{text}");
  assert_eq!(
    text.matches("#[allow(non_camel_case_types)]").count(),
    6,
    "{text}"
  );
  assert!(!text.contains("#[forbid(deprecated)]"), "{text}");
}

#[test]
fn generic_body_impls_keep_authored_lints_without_copying_forbid() {
  fn check(tokens: proc_macro2::TokenStream, target: &str, expected: &[&str]) {
    let file: syn::File = syn::parse2(tokens).unwrap();
    let mut seen = Vec::new();
    for item in file.items {
      let syn::Item::Impl(item) = item else {
        continue;
      };
      let syn::Type::Path(ty) = item.self_ty.as_ref() else {
        continue;
      };
      if ty
        .path
        .segments
        .last()
        .is_none_or(|part| part.ident != target)
      {
        continue;
      }
      let name = item.trait_.as_ref().map_or_else(
        || String::from("inherent"),
        |(path, _)| path.segments.last().unwrap().ident.to_string(),
      );
      if !expected.contains(&name.as_str()) {
        continue;
      }
      let attr_text = item
        .attrs
        .iter()
        .map(|attr| attr.to_token_stream().to_string())
        .collect::<String>();
      let attrs: String = attr_text.split_whitespace().collect();
      assert!(
        attrs.contains("#[cfg_attr(all(),allow(deprecated))]"),
        "{attrs}"
      );
      assert!(attrs.contains("#[allow(unused_variables)]"), "{attrs}");
      assert!(!attrs.contains("forbid"), "{attrs}");
      assert!(!attrs.contains("repr"), "{attrs}");
      if target == "S" && name == "inherent" {
        let method = item
          .items
          .iter()
          .find_map(|entry| match entry {
            syn::ImplItem::Fn(method) if method.sig.ident == "value" => Some(method),
            _ => None,
          })
          .expect("value getter");
        assert!(method.attrs.iter().any(|attr| {
          let text: String = attr
            .to_token_stream()
            .to_string()
            .split_whitespace()
            .collect();
          text == "#[deny(deprecated)]"
        }));
      }
      seen.push(name);
    }
    seen.sort();
    let mut expected: Vec<String> = expected.iter().map(|name| (*name).to_owned()).collect();
    expected.sort();
    assert_eq!(seen, expected);
  }

  let attrs = vec![
    attr(quote!(#[cfg_attr(all(), allow(deprecated))])),
    attr(quote!(#[r#expect(unused_variables)])),
    attr(quote!(#[cfg_attr(any(), forbid(deprecated))])),
    attr(quote!(#[repr(C)])),
  ];
  let structure = StructModel::new(ident("S"), StructShape::Named)
    .with_generics(parse_quote!(<T: Legacy>))
    .with_item_attrs(attrs.clone())
    .with_fields(vec![named("value", "T").with_families(
      Families::new().with_getters(vec![getter(
        CommonOptions::new().with_attrs(vec![attr(quote!(#[deny(deprecated)]))]),
      )]),
    )])
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  check(
    structure.emit_impls().unwrap(),
    "S",
    &["inherent", "Default"],
  );
  check(
    structure.emit_item().unwrap(),
    "S",
    &["inherent", "Default"],
  );

  let mut generics: Generics = parse_quote!(<const N: usize>);
  generics.where_clause = Some(parse_quote!(where u8: Legacy));
  let enumeration = EnumModel::new(ident("E"))
    .with_generics(generics)
    .with_item_attrs(attrs)
    .with_variants(vec![VariantModel::new(ident("A"))])
    .with_as_str(AsStrSpec::new())
    .with_display(true)
    .with_parse(FromStrSpec::new());
  let expected = ["inherent", "Display", "FromStr", "TryFrom"];
  check(enumeration.emit_impls().unwrap(), "E", &expected);
  check(enumeration.emit_item().unwrap(), "E", &expected);

  let nongeneric = StructModel::new(ident("Plain"), StructShape::Named)
    .with_item_attrs(vec![attr(quote!(#[allow(deprecated)]))])
    .with_fields(vec![named("value", "u8")]);
  let file: syn::File = syn::parse2(nongeneric.emit_impls().unwrap()).unwrap();
  let inherent = file.items.iter().find_map(|item| match item {
    syn::Item::Impl(item) if item.trait_.is_none() => Some(item),
    _ => None,
  });
  assert!(inherent.unwrap().attrs.iter().any(|attr| {
    let text: String = attr
      .to_token_stream()
      .to_string()
      .split_whitespace()
      .collect();
    text == "#[allow(deprecated)]"
  }));
  let without_attrs = nongeneric.with_item_attrs(Vec::new());
  let file: syn::File = syn::parse2(without_attrs.emit_impls().unwrap()).unwrap();
  let inherent = file.items.iter().find_map(|item| match item {
    syn::Item::Impl(item) if item.trait_.is_none() => Some(item),
    _ => None,
  });
  let inherent_attrs: Vec<String> = inherent
    .unwrap()
    .attrs
    .iter()
    .map(|attr| {
      attr
        .to_token_stream()
        .to_string()
        .split_whitespace()
        .collect()
    })
    .collect();
  assert_eq!(inherent_attrs, vec!["#[allow(rustdoc::all)]"]);

  // An item that already carries `#[allow(rustdoc::all)]` does not duplicate it on emitted impls,
  // while a `#[warn(rustdoc::all)]` on the item is overridden by a trailing `#[allow(rustdoc::all)]`.
  let already_allowed = StructModel::new(ident("Allowed"), StructShape::Named)
    .with_item_attrs(vec![attr(quote!(#[allow(rustdoc::all)]))])
    .with_fields(vec![named("value", "u8")]);
  let file: syn::File = syn::parse2(already_allowed.emit_impls().unwrap()).unwrap();
  let inherent = file.items.iter().find_map(|item| match item {
    syn::Item::Impl(item) if item.trait_.is_none() => Some(item),
    _ => None,
  });
  let allowed_attrs: Vec<String> = inherent
    .unwrap()
    .attrs
    .iter()
    .map(|attr| {
      attr
        .to_token_stream()
        .to_string()
        .split_whitespace()
        .collect()
    })
    .collect();
  assert_eq!(allowed_attrs, vec!["#[allow(rustdoc::all)]"]);

  let warned = StructModel::new(ident("Warned"), StructShape::Named)
    .with_item_attrs(vec![attr(quote!(#[warn(rustdoc::all)]))])
    .with_fields(vec![named("value", "u8")]);
  let file: syn::File = syn::parse2(warned.emit_impls().unwrap()).unwrap();
  let inherent = file.items.iter().find_map(|item| match item {
    syn::Item::Impl(item) if item.trait_.is_none() => Some(item),
    _ => None,
  });
  let warned_attrs: Vec<String> = inherent
    .unwrap()
    .attrs
    .iter()
    .map(|attr| {
      attr
        .to_token_stream()
        .to_string()
        .split_whitespace()
        .collect()
    })
    .collect();
  assert_eq!(
    warned_attrs,
    vec!["#[warn(rustdoc::all)]", "#[allow(rustdoc::all)]"]
  );

  let old = StructModel::new(ident("Old"), StructShape::Named)
    .with_generics(parse_quote!(<t>))
    .with_item_attrs(vec![
      attr(quote!(#[deprecated])),
      attr(quote!(#[allow(non_camel_case_types)])),
    ])
    .with_fields(vec![named("value", "t")]);
  for tokens in [old.emit_impls().unwrap(), old.emit_item().unwrap()] {
    let text: String = pretty(tokens).split_whitespace().collect();
    assert!(
      text
        .contains("#[allow(non_camel_case_types)]#[allow(deprecated)]type__VitrinaItem<t>=Old<t>;"),
      "{text}"
    );
  }
}

#[test]
fn nongeneric_item_lints_cover_repeated_field_types_and_method_lints_remain_local() {
  let field = named("value", "Legacy").with_families(Families::new().with_getters(vec![
    getter(CommonOptions::new().with_attrs(vec![attr(quote!(#[deny(deprecated)]))]))
      .with_view(ViewSpec::ByRef),
  ]));
  let model = StructModel::new(ident("Plain"), StructShape::Named)
    .with_item_attrs(vec![attr(quote!(#[allow(deprecated)]))])
    .with_view_impl(ViewImpl::None)
    .with_fields(vec![field])
    .with_ctor(CtorModel::new(ident("new")));
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let file: syn::File = syn::parse2(tokens).unwrap();
    let inherent = file
      .items
      .iter()
      .find_map(|item| match item {
        syn::Item::Impl(item) if item.trait_.is_none() => Some(item),
        _ => None,
      })
      .expect("inherent impl");
    assert!(
      inherent
        .attrs
        .iter()
        .any(|attr| attr.path().is_ident("allow"))
    );
    let getter = inherent
      .items
      .iter()
      .find_map(|item| match item {
        syn::ImplItem::Fn(method) if method.sig.ident == "value" => Some(method),
        _ => None,
      })
      .expect("value getter");
    assert!(getter.attrs.iter().any(|attr| attr.path().is_ident("deny")));
    assert!(
      inherent
        .items
        .iter()
        .any(|item| { matches!(item, syn::ImplItem::Fn(method) if method.sig.ident == "new") })
    );
  }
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
