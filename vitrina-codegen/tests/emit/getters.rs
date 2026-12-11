//! The getter families: each test builds a model, checks its golden, and says what the text must
//! show. `tests/compiled.rs` compiles the same files and calls what they define.

use quote::quote;
use syn::{ExprPath, Generics, parse_quote};
use vitrina_codegen::{
  CommonOptions, CtorModel, Families, Family, FieldIdent, FieldModel, FieldShape, GetterSpec,
  IntoSpec, MutSpec, OptionShape, PinnedView, RefMutSpec, RefSpec, SetterSpec, StructShape,
  ToggleSpec, VecShape, ViewImpl, ViewSpec, WithSpec,
};

use super::common::{attr, constant, getter, golden, ident, model, named, ty, with_families};

fn path(text: &str) -> ExprPath {
  syn::parse_str(text).unwrap()
}

fn view_getter(view: ViewSpec, common: CommonOptions) -> GetterSpec {
  getter(common).with_view(view)
}

#[test]
fn getter_trait_view_string() {
  let text = golden(
    "getter_trait_view_string",
    &model(vec![
      named("name", "String"),
      named("tags", "Vec<u8>"),
      named("id", "u64"),
    ]),
  );
  assert!(text.contains(
    "pub fn name(&self) -> ::vitrina::View<'_, String> {\n        \
     <String as ::vitrina::Viewable>::view(&self.name)\n    }"
  ));
  // No clause: none of the three types names a type parameter.
  assert!(!text.contains("where"));
}

#[test]
fn getter_const_view() {
  // `get(const)` and `mut(const)` at type level reach every field.
  let defaults = Families::new()
    .with_getters(vec![getter(constant())])
    .with_muts(vec![MutSpec::new().with_common(constant())]);
  let text = golden(
    "getter_const_view",
    &model(vec![
      named("name", "String"),
      named("tags", "Vec<u8>"),
      named("nick", "Option<String>"),
      named("id", "u64"),
    ])
    .with_defaults(defaults),
  );
  assert!(text.contains(
    "pub const fn name(&self) -> ::vitrina::View<'_, String> {\n        \
     <<String as ::vitrina::ConstViewable>::Viewer>::view(\n            \
     &<String as ::vitrina::ConstViewable>::VIEWER,\n            &self.name,\n        )\n    }"
  ));
  assert!(text.contains("<<String as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut("));
  assert!(!text.contains("where"));
}

#[test]
fn getter_by_ref_by_copy_pinned() {
  let count = with_families(named("count", "u32"), |families| {
    families.with_getters(vec![view_getter(ViewSpec::ByCopy, constant())])
  });
  // A reference, and a pinned extra getter, both `const`: `Vec::as_slice` is `const`.
  let data = with_families(named("data", "Vec<u8>"), |families| {
    families.with_getters(vec![
      view_getter(ViewSpec::ByRef, constant()),
      view_getter(
        ViewSpec::Pinned(PinnedView::new(ty("&[u8]"), path("Vec::as_slice"))),
        constant().with_name(ident("data_slice")),
      ),
    ])
  });
  let code = with_families(named("code", "u8"), |families| {
    families.with_getters(vec![view_getter(ViewSpec::ByCopy, CommonOptions::new())])
  });
  // A pinned default getter that is `const`, and a pinned extra one that is not.
  let label = with_families(named("label", "String"), |families| {
    let pinned =
      |ty_text: &str, func: &str| ViewSpec::Pinned(PinnedView::new(ty(ty_text), path(func)));
    families.with_getters(vec![
      view_getter(pinned("&str", "String::as_str"), constant()),
      view_getter(
        pinned("usize", "String::len"),
        CommonOptions::new().with_name(ident("label_len")),
      ),
    ])
  });
  let text = golden(
    "getter_by_ref_by_copy_pinned",
    &model(vec![count, data, code, label]),
  );
  assert!(text.contains("pub const fn count(&self) -> u32 {\n        self.count\n    }"));
  assert!(text.contains("pub const fn data(&self) -> &Vec<u8> {\n        &self.data\n    }"));
  assert!(
    text.contains("pub const fn data_slice(&self) -> &[u8] {\n        Vec::as_slice(&self.data)")
  );
  assert!(text.contains("pub fn code(&self) -> u8 {"));
  assert!(
    text.contains("pub const fn label(&self) -> &str {\n        String::as_str(&self.label)")
  );
  assert!(text.contains("pub fn label_len(&self) -> usize {\n        String::len(&self.label)"));
}

#[test]
fn mut_ref_ref_mut_into() {
  let defaults = Families::new()
    .with_muts(vec![MutSpec::new()])
    .with_refs(vec![RefSpec::new()])
    .with_ref_muts(vec![RefMutSpec::new()])
    .with_intos(vec![IntoSpec::new()]);
  let text = golden(
    "mut_ref_ref_mut_into",
    &model(vec![named("name", "String"), named("tags", "Vec<u8>")]).with_defaults(defaults),
  );
  for method in [
    "pub fn name(&self)",
    "pub fn name_mut(&mut self) -> ::vitrina::ViewMut<'_, String>",
    "pub fn name_ref(&self) -> ::vitrina::Ref<'_, String>",
    "pub fn name_ref_mut(&mut self) -> ::vitrina::RefMut<'_, String>",
    "pub fn into_name(self) -> String",
    "<String as ::vitrina::ViewableMut>::view_ref_mut(&mut self.name)",
    "<Vec<u8> as ::vitrina::Viewable>::view_ref(&self.tags)",
  ] {
    assert!(text.contains(method), "{method}");
  }
}

#[test]
fn newtype_inner_names() {
  let field = FieldModel::new(FieldIdent::Index(0), ty("Vec<u8>"));
  let defaults = Families::new()
    .with_muts(vec![MutSpec::new()])
    .with_refs(vec![RefSpec::new()])
    .with_ref_muts(vec![RefMutSpec::new()])
    .with_intos(vec![IntoSpec::new()]);
  let text = golden(
    "newtype_inner_names",
    &model(vec![field])
      .with_shape(StructShape::Tuple)
      .with_defaults(defaults),
  );
  for method in [
    "pub fn inner(&self)",
    "pub fn inner_mut(&mut self)",
    "pub fn inner_ref(&self)",
    "pub fn inner_ref_mut(&mut self)",
    "pub fn into_inner(self) -> Vec<u8>",
    "<Vec<u8> as ::vitrina::Viewable>::view(&self.0)",
  ] {
    assert!(text.contains(method), "{method}");
  }
}

#[test]
fn generic_lifetimes_and_where_clauses() {
  // Review Focus 1: `struct S<'a, T: Clone> where T: Debug { r: &'a T, v: Vec<T> }`.
  let generics: Generics = parse_quote!(<'a, T: Clone>);
  let generics = Generics {
    where_clause: Some(parse_quote!(where Vec<T>: ::core::fmt::Debug)),
    ..generics
  };
  let defaults = Families::new().with_muts(vec![MutSpec::new()]);
  let text = golden(
    "generic_lifetimes_and_where_clauses",
    &model(vec![named("r", "&'a T"), named("v", "Vec<T>")])
      .with_generics(generics)
      .with_defaults(defaults),
  );
  // The impl carries every parameter and predicate.
  assert!(text.contains("impl<'a, T: Clone> S<'a, T>\nwhere\n    Vec<T>: ::core::fmt::Debug,\n{"));
  // The runtime path names the field's type in a clause, because it names `T`.
  assert!(text.contains(
    "pub fn r(&self) -> ::vitrina::View<'_, &'a T>\n    where\n        &'a T: ::vitrina::Viewable,"
  ));
  assert!(text.contains("Vec<T>: ::vitrina::ViewableMut,"));
}

#[test]
fn cfg_on_field_propagates() {
  // Review Focus 3: every method of a gated field carries the field's `cfg`.
  let on = named("on", "u8").with_cfgs(vec![attr(quote!(#[cfg(test)]))]);
  let off = named("off", "u8").with_cfgs(vec![
    attr(quote!(#[cfg(any())])),
    attr(quote!(#[cfg(all())])),
  ]);
  let defaults = Families::new().with_muts(vec![MutSpec::new()]);
  let text = golden(
    "cfg_on_field_propagates",
    &model(vec![named("plain", "u8"), on, off]).with_defaults(defaults),
  );
  assert_eq!(
    text.matches("#[cfg(test)]").count(),
    3,
    "the field and its two methods"
  );
  assert!(text.matches("#[cfg(any())]").count() >= 3);
}

#[test]
fn field_docs_open_method_docs() {
  // Review Focus 4: a field's docs open its methods' docs, and its other attributes stay.
  let name = named("name", "String")
    .with_docs(vec![
      "The name.".to_owned(),
      String::new(),
      "Longer text.".to_owned(),
    ])
    .with_attrs(vec![attr(quote!(#[allow(dead_code)]))]);
  let custom = with_families(
    named("custom", "u8").with_docs(vec!["Field doc.".to_owned()]),
    |f| {
      f.with_getters(vec![getter(
        CommonOptions::new().with_doc("Custom text.\nSecond line.".to_owned()),
      )])
    },
  );
  let text = golden("field_docs_open_method_docs", &model(vec![name, custom]));
  assert!(text.contains(
    "    /// The name.\n    ///\n    /// Longer text.\n    ///\n    /// Returns the view of `name`.\n    pub fn name("
  ));
  assert!(text.contains(
    "    /// Field doc.\n    ///\n    /// Custom text.\n    /// Second line.\n    pub fn custom("
  ));
  // The field keeps its docs and its attribute in the item.
  assert!(text.contains(
    "    /// The name.\n    ///\n    /// Longer text.\n    #[allow(dead_code)]\n    name: String,"
  ));
}

#[test]
fn crate_path_is_used_everywhere() {
  // Every runtime path goes through the model's crate path, the view impls too.
  let defaults = Families::new()
    .with_getters(vec![getter(constant())])
    .with_muts(vec![MutSpec::new()])
    .with_refs(vec![RefSpec::new()])
    .with_ref_muts(vec![RefMutSpec::new().with_common(constant())]);
  let shaped = named("nick", "Option<String>").with_shape(FieldShape::Option(OptionShape::new()));
  let text = golden(
    "crate_path_is_used_everywhere",
    &model(vec![named("tags", "Vec<u8>"), shaped])
      .with_crate_path(parse_quote!(crate::goldens::runtime))
      .with_view_impl(ViewImpl::ByRef)
      .with_defaults(defaults),
  );
  assert!(
    !text.contains("vitrina"),
    "no path of the default crate: {text}"
  );
  assert!(text.contains("crate::goldens::runtime::ConstViewable"));
  assert!(text.contains("crate::goldens::runtime::RefViewer"));
}

#[test]
fn keyword_and_raw_field_names() {
  // `r#type` is `type_`, and its other roles are plain affixes.
  let raw = FieldModel::new(
    FieldIdent::Named(proc_macro2::Ident::new_raw(
      "type",
      proc_macro2::Span::call_site(),
    )),
    ty("u8"),
  );
  let defaults = Families::new()
    .with_muts(vec![MutSpec::new()])
    .with_intos(vec![IntoSpec::new()]);
  let text = golden(
    "keyword_and_raw_field_names",
    &model(vec![raw]).with_defaults(defaults),
  );
  for method in [
    "pub fn type_(&self)",
    "pub fn type_mut(&mut self)",
    "pub fn into_type(self)",
    "self.r#type",
  ] {
    assert!(text.contains(method), "{method}");
  }
}

#[test]
fn rename_name_vis_attrs_and_bound_options() {
  // `rename` renames the default method, `name` adds one, and `vis`, `attrs`, `bound` and `doc`
  // are copied on.
  let field = with_families(named("size", "u32"), |families| {
    families.with_getters(vec![
      getter(
        CommonOptions::new()
          .with_rename(ident("size_bytes"))
          .with_vis(parse_quote!(pub(crate)))
          .with_attrs(vec![attr(quote!(#[inline]))])
          .with_bound(parse_quote!(u32: ::core::marker::Copy)),
      ),
      getter(CommonOptions::new().with_name(ident("size_again"))),
    ])
  });
  let text = golden(
    "rename_name_vis_attrs_and_bound_options",
    &model(vec![field]),
  );
  assert!(text.contains("#[inline]\n    pub(crate) fn size_bytes(&self) -> ::vitrina::View<'_, u32>\n    where\n        u32: ::core::marker::Copy,\n"));
  assert!(text.contains("pub fn size_again(&self)"));
  assert!(!text.contains("fn size("));
}

#[test]
fn tuple_struct_with_several_fields_takes_renames() {
  let first = FieldModel::new(FieldIdent::Index(0), ty("u32")).with_rename(ident("left"));
  let second = FieldModel::new(FieldIdent::Index(1), ty("String")).with_rename(ident("right"));
  let text = golden(
    "tuple_struct_with_several_fields_takes_renames",
    &model(vec![first, second]).with_shape(StructShape::Tuple),
  );
  assert!(text.contains("pub fn left(&self)"));
  assert!(text.contains("pub fn right(&self)"));
  assert!(text.contains("pub struct S(u32, String);"));
}

#[test]
fn view_roles_apply_to_all_four_shapes() {
  // `by = ref`, `by = copy`, `by = as_ref` and a pin reach all four roles.
  let by = |view: ViewSpec| {
    Families::new()
      .with_getters(vec![view_getter(view.clone(), constant())])
      .with_muts(vec![
        MutSpec::new()
          .with_common(constant())
          .with_view(view.clone()),
      ])
      .with_refs(vec![
        RefSpec::new()
          .with_common(constant())
          .with_view(view.clone()),
      ])
      .with_ref_muts(vec![
        RefMutSpec::new().with_common(constant()).with_view(view),
      ])
  };
  let by_ref = with_families(named("by_ref", "Vec<u8>"), |_| by(ViewSpec::ByRef));
  let by_copy = with_families(named("by_copy", "u32"), |_| by(ViewSpec::ByCopy));
  let by_as_ref = with_families(named("by_as_ref", "Option<String>"), |_| {
    by(ViewSpec::AsRef)
  });
  let text = golden(
    "view_roles_apply_to_all_four_shapes",
    &model(vec![by_ref, by_copy, by_as_ref]),
  );
  for method in [
    "pub const fn by_ref_ref(&self) -> &Vec<u8>",
    "pub const fn by_ref_ref_mut(&mut self) -> &mut Vec<u8>",
    "pub const fn by_copy_ref(&self) -> u32",
    "pub const fn by_copy_mut(&mut self) -> &mut u32",
    "pub const fn by_as_ref(\n        &self,\n    ) -> ::core::option::Option<&::vitrina::Inner<Option<String>>> {\n        ::core::option::Option::as_ref(&self.by_as_ref)",
    "pub const fn by_as_ref_ref_mut(\n        &mut self,\n    ) -> ::core::option::Option<&mut ::vitrina::Inner<Option<String>>> {\n        ::core::option::Option::as_mut(&mut self.by_as_ref)",
  ] {
    assert!(text.contains(method), "{method}");
  }
}

#[test]
fn trait_as_states_the_return_type() {
  // `get(type = &str)` keeps the trait body and writes the stated type in the signature.
  let name = with_families(named("name", "String"), |f| {
    f.with_getters(vec![view_getter(
      ViewSpec::TraitAs(ty("&str")),
      CommonOptions::new(),
    )])
    .with_muts(vec![
      MutSpec::new().with_view(ViewSpec::TraitAs(ty("&mut str"))),
    ])
  });
  let tags = with_families(named("tags", "Vec<u8>"), |f| {
    f.with_getters(vec![view_getter(
      ViewSpec::TraitAs(ty("&[u8]")),
      constant(),
    )])
  });
  let text = golden("trait_as_states_the_return_type", &model(vec![name, tags]));
  assert!(text.contains(
    "pub fn name(&self) -> &str {\n        <String as ::vitrina::Viewable>::view(&self.name)"
  ));
  assert!(text.contains("pub fn name_mut(&mut self) -> &mut str {"));
  assert!(text.contains("pub const fn tags(&self) -> &[u8] {"));
  assert!(text.contains("&<Vec<u8> as ::vitrina::ConstViewable>::VIEWER,"));
}

#[test]
fn option_const_refs() {
  // The `option` word switches on `x_ref()` and `x_ref_mut()`: `const` for every inner type, a
  // foreign one with no vitrina impl included. `x()` and `x_mut()` keep the trait path.
  let option = || FieldShape::Option(OptionShape::new());
  let nick = with_families(named("nick", "Option<String>").with_shape(option()), |f| {
    f.with_getters(vec![getter(constant())])
      .with_muts(vec![MutSpec::new().with_common(constant())])
  });
  // A stated inner type is written in the signature.
  let stated = named("stated", "Option<String>").with_shape(FieldShape::Option(
    OptionShape::new().with_inner(ty("String")),
  ));
  // `Foreign` has no vitrina impl, so it has no `get`: only the two storage roles.
  let foreign = with_families(
    named("foreign", "Option<Foreign>").with_shape(option()),
    |f| f.with_skips(vec![Family::Get]),
  );
  // An explicit entry beats the default: not `const` here.
  let plain = with_families(named("plain", "Option<String>").with_shape(option()), |f| {
    f.with_refs(vec![
      RefSpec::new().with_common(CommonOptions::new().with_constness(false)),
    ])
  });
  let text = golden(
    "option_const_refs",
    &model(vec![nick, stated, foreign, plain]),
  );
  for method in [
    "pub const fn nick_ref(\n        &self,\n    ) -> ::core::option::Option<&::vitrina::Inner<Option<String>>> {\n        ::core::option::Option::as_ref(&self.nick)",
    "pub const fn stated_ref(&self) -> ::core::option::Option<&String> {\n        ::vitrina::__private::__assert_optional::<Option<String>>();\n        ::core::option::Option::as_ref(&self.stated)",
    "pub const fn foreign_ref(\n        &self,\n    ) -> ::core::option::Option<&::vitrina::Inner<Option<Foreign>>> {",
    "pub const fn foreign_ref_mut(\n        &mut self,\n    ) -> ::core::option::Option<&mut ::vitrina::Inner<Option<Foreign>>> {\n        ::core::option::Option::as_mut(&mut self.foreign)",
    "pub fn plain_ref(\n        &self,\n    ) -> ::core::option::Option<&::vitrina::Inner<Option<String>>> {",
    "pub const fn plain_ref_mut(",
  ] {
    assert!(text.contains(method), "{method}");
  }
  assert!(!text.contains("fn foreign("), "`skip(get)`");
}

#[test]
fn pinned_inside_option() {
  // The function is lifted over the `Option` with a `match`, because `as_deref` is not `const`.
  let option = || FieldShape::Option(OptionShape::new());
  let pinned = |ty_text: &str, func: &str| {
    ViewSpec::Pinned(PinnedView::new(ty(ty_text), path(func)).with_inside_option(true))
  };
  let label = with_families(named("label", "Option<String>").with_shape(option()), |f| {
    f.with_getters(vec![view_getter(
      pinned("&str", "String::as_str"),
      constant(),
    )])
    .with_muts(vec![
      MutSpec::new()
        .with_common(constant())
        .with_view(pinned("&mut str", "String::as_mut_str")),
    ])
  });
  let text = golden("pinned_inside_option", &model(vec![label]));
  assert!(text.contains("if ::core::option::Option::is_some(&self.label) {"));
  assert!(text.contains("::core::option::Option::as_ref(&self.label)"));
  assert!(text.contains("::core::option::Option::as_mut(&mut self.label)"));
}

#[test]
fn pinned_inside_option_shadow_fn() {
  // Even when a projection function and an in-scope constant share `__vitrina_inner`, the
  // zero-binding `Option` projection introduces no local binding to capture or shadow them.
  let option = || FieldShape::Option(OptionShape::new());
  let pinned = |ty_text: &str, func: &str| {
    ViewSpec::Pinned(PinnedView::new(ty(ty_text), path(func)).with_inside_option(true))
  };
  let label = with_families(named("label", "Option<String>").with_shape(option()), |f| {
    f.with_getters(vec![view_getter(
      pinned("&str", "__vitrina_inner"),
      constant(),
    )])
    .with_muts(vec![
      MutSpec::new()
        .with_common(constant())
        .with_view(pinned("&mut str", "__vitrina_inner_mut")),
    ])
  });
  let text = golden("pinned_inside_option_shadow_fn", &model(vec![label]));
  assert!(text.contains("__vitrina_inner("));
  assert!(text.contains("__vitrina_inner_mut("));
}

#[test]
fn runtime_trait_as_on_generic_container() {
  // Runtime `TraitAs` omits the automatic `where Vec<T>: Viewable` predicate so the concrete impl
  // normalises to `&[T]`, while preserving explicit user `bound = …` predicates.
  let items = with_families(named("items", "Vec<T>"), |f| {
    f.with_getters(vec![view_getter(
      ViewSpec::TraitAs(ty("&[T]")),
      CommonOptions::new(),
    )])
    .with_muts(vec![
      MutSpec::new().with_view(ViewSpec::TraitAs(ty("&mut [T]"))),
    ])
  });
  let bound_items = with_families(named("bound_items", "Vec<T>"), |f| {
    f.with_getters(vec![view_getter(
      ViewSpec::TraitAs(ty("&[T]")),
      CommonOptions::new().with_bound(parse_quote!(T: ::core::clone::Clone)),
    )])
  });
  let generics: Generics = parse_quote!(<T>);
  let text = golden(
    "runtime_trait_as_on_generic_container",
    &model(vec![items, bound_items]).with_generics(generics),
  );
  assert!(!text.contains("Vec<T>: ::vitrina::Viewable"));
  assert!(!text.contains("Vec<T>: ::vitrina::ViewableMut"));
  assert!(text.contains("T: ::core::clone::Clone,"));
}

#[test]
fn tuple_cfg_field_shifts_access() {
  // A `cfg`-gated leading tuple field shifts the active indices of later fields, so later fields
  // destructure `Self(#[cfg(...)] _, ...)` instead of indexing `self.1` / `self.2`.
  let lead = FieldModel::new(FieldIdent::Index(0), ty("u8"))
    .with_rename(ident("lead"))
    .with_cfgs(vec![attr(quote!(#[cfg(any())]))]);
  let mid = with_families(
    FieldModel::new(FieldIdent::Index(1), ty("u16"))
      .with_rename(ident("mid"))
      .with_attrs(vec![attr(quote!(#[cfg_attr(any(), cfg(any()))]))]),
    |f| {
      f.with_getters(vec![getter(constant())])
        .with_muts(vec![MutSpec::new().with_common(constant())])
        .with_setters(vec![SetterSpec::new().with_common(constant())])
        .with_withs(vec![WithSpec::new().with_common(constant())])
        .with_intos(vec![IntoSpec::new()])
    },
  );
  let label = with_families(
    FieldModel::new(FieldIdent::Index(2), ty("Option<String>"))
      .with_rename(ident("label"))
      .with_shape(FieldShape::Option(OptionShape::new())),
    |f| {
      f.with_getters(vec![view_getter(
        ViewSpec::Pinned(
          PinnedView::new(ty("&str"), path("String::as_str")).with_inside_option(true),
        ),
        constant(),
      )])
    },
  );
  let items = with_families(
    FieldModel::new(FieldIdent::Index(3), ty("Vec<u32>"))
      .with_rename(ident("items"))
      .with_shape(FieldShape::Vec(
        VecShape::new().with_singular(ident("item")),
      )),
    |f| f.with_getters(vec![getter(constant())]),
  );
  let flag = with_families(
    FieldModel::new(FieldIdent::Index(4), ty("bool")).with_rename(ident("flag")),
    |f| {
      f.with_toggles(vec![ToggleSpec::new().with_common(constant())])
        .with_skips(vec![Family::Get])
    },
  );
  let text = golden(
    "tuple_cfg_field_shifts_access",
    &model(vec![lead, mid, label, items, flag])
      .with_shape(StructShape::Tuple)
      .with_ctor(CtorModel::new(ident("new"))),
  );
  assert!(text.contains("#[cfg(not(any()))]"));
  assert!(text.contains("#[cfg(any())]"));
  assert!(text.contains("#[cfg(any(not(any()), any()))]"));
  assert!(text.contains("match ()"));
}

#[test]
fn tuple_cfg_field_active_lead() {
  // The same dispatch works when the leading `cfg`-gated tuple field IS active.
  let lead = with_families(
    FieldModel::new(FieldIdent::Index(0), ty("u8"))
      .with_rename(ident("lead"))
      .with_cfgs(vec![attr(quote!(#[cfg(all())]))]),
    |f| f.with_getters(vec![getter(constant())]),
  );
  let mid = with_families(
    FieldModel::new(FieldIdent::Index(1), ty("u16")).with_rename(ident("mid")),
    |f| {
      f.with_getters(vec![getter(constant())])
        .with_muts(vec![MutSpec::new().with_common(constant())])
        .with_setters(vec![SetterSpec::new().with_common(constant())])
        .with_withs(vec![WithSpec::new().with_common(constant())])
        .with_intos(vec![IntoSpec::new().with_common(constant())])
    },
  );
  let tail = with_families(
    FieldModel::new(FieldIdent::Index(2), ty("u32")).with_rename(ident("tail")),
    |f| f.with_getters(vec![getter(constant())]),
  );
  let text = golden(
    "tuple_cfg_field_active_lead",
    &model(vec![lead, mid, tail])
      .with_shape(StructShape::Tuple)
      .with_ctor(CtorModel::new(ident("new")).with_common(constant())),
  );
  assert!(text.contains("#[cfg(not(all()))]"));
  assert!(text.contains("#[cfg(all())]"));
  assert!(text.contains("match ()"));
}

#[test]
fn tuple_cfg_field_many_gates() {
  // More than 4 distinct preceding `cfg` predicates switch to the linear macro chain instead of
  // enumerating `2^k` arms.
  let fields = vec![
    FieldModel::new(FieldIdent::Index(0), ty("u8"))
      .with_rename(ident("a"))
      .with_cfgs(vec![attr(quote!(#[cfg(any())]))]),
    FieldModel::new(FieldIdent::Index(1), ty("u8"))
      .with_rename(ident("b"))
      .with_cfgs(vec![attr(quote!(#[cfg(all())]))]),
    FieldModel::new(FieldIdent::Index(2), ty("u8"))
      .with_rename(ident("c"))
      .with_cfgs(vec![attr(quote!(#[cfg(not(all()))]))]),
    FieldModel::new(FieldIdent::Index(3), ty("u8"))
      .with_rename(ident("d"))
      .with_cfgs(vec![attr(quote!(#[cfg(not(any()))]))]),
    FieldModel::new(FieldIdent::Index(4), ty("u8"))
      .with_rename(ident("e"))
      .with_cfgs(vec![attr(quote!(#[cfg(any(all()))]))]),
    with_families(
      FieldModel::new(FieldIdent::Index(5), ty("u32")).with_rename(ident("target")),
      |f| {
        f.with_getters(vec![getter(constant())])
          .with_setters(vec![SetterSpec::new().with_common(constant())])
          .with_intos(vec![IntoSpec::new().with_common(constant())])
      },
    ),
  ];
  let text = golden(
    "tuple_cfg_field_many_gates",
    &model(fields)
      .with_shape(StructShape::Tuple)
      .with_ctor(CtorModel::new(ident("new")).with_common(constant())),
  );
  assert!(text.contains("macro_rules! __vitrina_tuple"));
  assert!(text.contains("__vitrina_g0!(ref self;"));
  assert!(
    !text.contains("@ @"),
    "shared base-4 dispatch emits no unary `@ @` tokens"
  );
}

#[test]
fn const_on_a_generic_container_field() {
  // Review Focus (F1): a const getter on a field whose type contains a parameter has no clause.
  let generics: Generics = parse_quote!(<'a, T>);
  let defaults = Families::new()
    .with_getters(vec![getter(constant())])
    .with_muts(vec![MutSpec::new().with_common(constant())]);
  let text = golden(
    "const_on_a_generic_container_field",
    &model(vec![
      named("tags", "Vec<T>"),
      named("borrowed", "&'a T"),
      named("boxed", "Option<Box<T>>"),
      named("nested", "Option<Vec<T>>"),
    ])
    .with_generics(generics)
    .with_defaults(defaults),
  );
  assert!(
    !text.contains("where"),
    "a const path never has a clause: {text}"
  );
  assert!(text.contains("&<Vec<T> as ::vitrina::ConstViewable>::VIEWER,"));
}

#[test]
fn a_hostile_scope_cannot_change_what_the_code_means() {
  // Absolute paths and no method syntax: the twin compiles this in a module that shadows the
  // names the code uses and keeps a blanket trait with the viewers' method names in scope.
  let defaults = Families::new()
    .with_getters(vec![getter(constant())])
    .with_muts(vec![MutSpec::new().with_common(constant())])
    .with_refs(vec![RefSpec::new()])
    .with_ref_muts(vec![RefMutSpec::new()])
    .with_intos(vec![IntoSpec::new()]);
  let text = golden(
    "a_hostile_scope_cannot_change_what_the_code_means",
    &model(vec![
      named("name", "::std::string::String"),
      named("tags", "::std::vec::Vec<u8>"),
      named("nick", "::core::option::Option<::std::string::String>"),
      named("id", "u64"),
    ])
    .with_defaults(defaults),
  );
  assert!(!text.contains(".view"), "no method syntax on the runtime");
}

#[test]
fn an_option_box_of_self_has_a_const_view() {
  let defaults = Families::new()
    .with_getters(vec![getter(constant())])
    .with_muts(vec![MutSpec::new().with_common(constant())]);
  golden(
    "an_option_box_of_self_has_a_const_view",
    &model(vec![
      named("child", "Option<Box<Self>>"),
      named("value", "u32"),
    ])
    .with_defaults(defaults),
  );
}

#[test]
fn a_type_with_drop_has_its_getters() {
  // `into_x` moves out of `self`, which a `Drop` type refuses (E0509), so it is not asked for.
  let defaults = Families::new()
    .with_muts(vec![MutSpec::new()])
    .with_refs(vec![RefSpec::new()])
    .with_ref_muts(vec![RefMutSpec::new()]);
  golden(
    "a_type_with_drop_has_its_getters",
    &model(vec![named("name", "String"), named("id", "u32")]).with_defaults(defaults),
  );
}

#[test]
fn a_deprecated_field_gives_deprecated_methods() {
  // The methods carry the field's `deprecated`, and an `allow` lets their bodies read it.
  let old = named("old", "u32").with_attrs(vec![attr(quote!(#[deprecated = "use `current`"]))]);
  let defaults = Families::new().with_muts(vec![MutSpec::new()]);
  let text = golden(
    "a_deprecated_field_gives_deprecated_methods",
    &model(vec![old, named("current", "u32")]).with_defaults(defaults),
  );
  assert_eq!(text.matches("#[deprecated = \"use `current`\"]").count(), 3);
  assert_eq!(text.matches("#[allow(deprecated)]").count(), 2);
}

#[test]
fn a_borrowed_field_outlives_the_struct() {
  // The view of `&'a T` is `&'a T`, so a caller keeps it after dropping the struct.
  let generics: Generics = parse_quote!(<'a>);
  golden(
    "a_borrowed_field_outlives_the_struct",
    &model(vec![named("src", "&'a str")]).with_generics(generics),
  );
}

#[test]
fn by_ref_trait_object_parens() {
  // A multi-bound trait object tail in an unsized struct must be parenthesised behind `&`/`&mut`.
  let head = with_families(named("head", "u8"), |f| {
    f.with_getters(vec![view_getter(ViewSpec::ByCopy, constant())])
  });
  let tail = with_families(named("tail", "dyn Tag + Send"), |f| {
    f.with_getters(vec![view_getter(ViewSpec::ByRef, constant())])
      .with_muts(vec![
        MutSpec::new()
          .with_view(ViewSpec::ByRef)
          .with_common(constant()),
      ])
  });
  let text = golden("by_ref_trait_object_parens", &model(vec![head, tail]));
  assert!(
    text.contains("pub const fn tail(&self) -> &::vitrina::__private::Identity<dyn Tag + Send>")
  );
  assert!(text.contains(") -> &mut ::vitrina::__private::Identity<dyn Tag + Send>"));
}

#[test]
fn cfg_attr_deprecated_forwards_to_getter() {
  // Conditional `#[cfg_attr(..., deprecated = ...)]` on a field is forwarded with its original
  // condition to generated getters, alongside `#[allow(deprecated)]` for internal field reads.
  let legacy = named("legacy", "u32").with_attrs(vec![attr(
    quote!(#[cfg_attr(all(), allow(dead_code), deprecated = "use `fresh`")]),
  )]);
  let text = golden(
    "cfg_attr_deprecated_forwards_to_getter",
    &model(vec![legacy]),
  );
  assert!(text.contains("#[cfg_attr(all(), deprecated = \"use `fresh`\")]"));
  assert!(text.contains("#[allow(deprecated)]"));
}

#[test]
fn tuple_cfg_field_large_stays_compact() {
  // A 64-field tuple cycling through 5 distinct `cfg` predicates uses the struct-wide shared
  // base-4 column dispatch once rather than quadratic per-getter unary tables.
  let gates = [
    quote!(#[cfg(all(any(), debug_assertions))]),
    quote!(#[cfg(all(any(), test))]),
    quote!(#[cfg(all(any(), unix))]),
    quote!(#[cfg(all(any(), windows))]),
    quote!(#[cfg(all(any(), doctest))]),
  ];
  let fields: Vec<FieldModel> = (0usize..64)
    .map(|i| {
      let mut f =
        FieldModel::new(FieldIdent::Index(i as u32), ty("u8")).with_rename(ident(&format!("f{i}")));
      if i < 63 {
        f = f.with_cfgs(vec![attr(gates[i % gates.len()].clone())]);
      }
      f
    })
    .collect();
  let s = model(fields).with_shape(StructShape::Tuple);
  let tokens = s.emit_item().expect("large cfg-gated tuple emits cleanly");
  let text = tokens.to_string();
  assert!(text.contains("macro_rules ! __vitrina_tuple"));
  assert!(!text.contains("@ @"));
  assert!(
    text.len() < 50_000,
    "expected compact shared base-4 output, got {} bytes",
    text.len()
  );
}

#[test]
fn tuple_cfg_field_packed_copy_and_assign() {
  // Shared tuple dispatch must project `self.N` directly (not `*&self.N` / `*&mut self.N`) for
  // by-copy getters, assignments and toggles so `#[repr(packed)]` tuples compile without E0793.
  let mut fields: Vec<FieldModel> = (0usize..5)
    .map(|i| {
      let all_terms = vec![quote!(all()); i + 1];
      let cfg = attr(quote!(#[cfg(all(#(#all_terms),*))]));
      FieldModel::new(FieldIdent::Index(i as u32), ty("u8"))
        .with_rename(ident(&format!("g{i}")))
        .with_cfgs(vec![cfg])
        .with_families(Families::new().with_skip_all(true))
    })
    .collect();
  fields.push(with_families(
    FieldModel::new(FieldIdent::Index(5), ty("u32")).with_rename(ident("tail")),
    |f| {
      f.with_getters(vec![view_getter(ViewSpec::ByCopy, constant())])
        .with_setters(vec![SetterSpec::new().with_common(constant())])
    },
  ));
  fields.push(with_families(
    FieldModel::new(FieldIdent::Index(6), ty("bool")).with_rename(ident("flag")),
    |f| {
      f.with_skips(vec![Family::Get])
        .with_toggles(vec![ToggleSpec::new().with_common(constant())])
    },
  ));
  let s = model(fields)
    .with_shape(StructShape::Tuple)
    .with_item_attrs(vec![attr(quote!(#[repr(packed)]))])
    .with_ctor(CtorModel::new(ident("new")).with_common(constant()));
  let text = golden("tuple_cfg_field_packed_copy_and_assign", &s);
  assert!(text.contains("#[repr(packed)]"));
  assert!(text.contains("__vitrina_g0!(move self;"));
  assert!(!text.contains("*__vitrina_g0!("));
}

#[test]
fn tuple_cfg_field_24_gates_all_active() {
  // Twenty-four independently active `#[cfg]` gates before a tuple getter stay well within
  // rustc's default `recursion_limit = 128`.
  let mut fields: Vec<FieldModel> = (0usize..24)
    .map(|i| {
      let all_terms = vec![quote!(all()); i + 1];
      let cfg = attr(quote!(#[cfg(all(#(#all_terms),*))]));
      FieldModel::new(FieldIdent::Index(i as u32), ty("u8"))
        .with_rename(ident(&format!("g{i}")))
        .with_cfgs(vec![cfg])
        .with_families(Families::new().with_skip_all(true))
    })
    .collect();
  fields.push(with_families(
    FieldModel::new(FieldIdent::Index(24), ty("u32")).with_rename(ident("tail")),
    |f| f.with_getters(vec![view_getter(ViewSpec::ByCopy, constant())]),
  ));
  let s = model(fields)
    .with_shape(StructShape::Tuple)
    .with_ctor(CtorModel::new(ident("new")).with_common(constant()));
  let text = golden("tuple_cfg_field_24_gates_all_active", &s);
  assert!(text.contains("macro_rules! __vitrina_g0"));
  assert!(text.contains("macro_rules! __vitrina_g7"));
  assert!(!text.contains("macro_rules! __vitrina_g8"));
}

#[test]
fn complementary_method_cfgs_do_not_collide() {
  // Two always-present fields exposing the same getter name under complementary method-level
  // `#[cfg]` predicates must not fail with `NameCollision`.
  let a = with_families(named("unix_key", "u8"), |f| {
    f.with_getters(vec![
      GetterSpec::new().with_common(
        CommonOptions::new()
          .with_rename(ident("key"))
          .with_attrs(vec![attr(quote!(#[cfg(all())]))]),
      ),
    ])
  });
  let b = with_families(named("other_key", "u16"), |f| {
    f.with_getters(vec![
      GetterSpec::new().with_common(
        CommonOptions::new()
          .with_rename(ident("key"))
          .with_attrs(vec![attr(quote!(#[cfg(not(all()))]))]),
      ),
    ])
  });
  let text = super::common::pretty(model(vec![a, b]).emit_item().unwrap());
  assert!(text.contains("#[cfg(all())]"));
  assert!(text.contains("#[cfg(not(all()))]"));
  assert_eq!(text.matches("pub fn key(").count(), 2);
}

#[test]
fn explicit_by_as_ref_defaults_to_const_and_honors_const_false() {
  // F7: explicit `by = as_ref` defaults to `const fn`, while `const = false` still opts out.
  let a = with_families(named("a", "Option<String>"), |f| {
    f.with_getters(vec![view_getter(ViewSpec::AsRef, CommonOptions::new())])
  });
  let b = with_families(named("b", "Option<String>"), |f| {
    f.with_getters(vec![view_getter(
      ViewSpec::AsRef,
      CommonOptions::new().with_constness(false),
    )])
  });
  let text = super::common::pretty(model(vec![a, b]).emit_item().unwrap());
  assert!(text.contains("pub const fn a("));
  assert!(text.contains("pub fn b("));
  assert!(!text.contains("pub const fn b("));
}
