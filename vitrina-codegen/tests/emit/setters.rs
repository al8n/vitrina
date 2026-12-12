//! The mutator families and the `vec` table: each test builds a model, checks its golden, and says
//! what the text must show. `tests/compiled.rs` compiles the same files and calls what they define.

use quote::quote;
use syn::{ExprPath, Generics, parse_quote};
use vitrina_codegen::{
  ClearSpec, CommonOptions, Conversion, Family, FieldShape, FnConversion, IntoSpec, MaybeSetSpec,
  MaybeWithSpec, OptionShape, SetIfSpec, SetterSpec, StructModel, StructShape, TakeSpec,
  ToggleSpec, TryIntoConversion, UpdateSpec, VecKey, VecMethodSpec, VecShape, ViewImpl, WithIfSpec,
  WithSpec, WithoutSpec,
};

use super::common::{attr, constant, golden, ident, model, named, pub_vis, ty, with_families};

fn path(text: &str) -> ExprPath {
  syn::parse_str(text).unwrap()
}

#[test]
fn set_with_plain() {
  // Every `&mut self` mutator returns `&mut Self`, including `const` setters, and `with` returns
  // `Self` with `#[must_use]`.
  let port = with_families(named("port", "u16"), |f| {
    f.with_setters(vec![
      SetterSpec::new().with_common(constant()),
      SetterSpec::new().with_common(
        CommonOptions::new()
          .with_name(ident("set_port_plus"))
          .with_vis(parse_quote!(pub(crate))),
      ),
    ])
    .with_withs(vec![WithSpec::new().with_common(constant())])
  });
  let name = with_families(named("name", "String"), |f| {
    f.with_setters(vec![SetterSpec::new()]).with_withs(vec![
      WithSpec::new().with_common(
        CommonOptions::new()
          .with_rename(ident("named"))
          .with_attrs(vec![attr(quote!(#[inline]))]),
      ),
    ])
  });
  let text = golden("set_with_plain", &model(vec![port, name]));
  for part in [
    "pub const fn set_port(&mut self, __vitrina_value: u16) -> &mut Self",
    "pub(crate) fn set_port_plus(&mut self, __vitrina_value: u16) -> &mut Self",
    "#[must_use]\n    pub const fn with_port(mut self, __vitrina_value: u16) -> Self",
    "pub fn set_name(&mut self, __vitrina_value: String) -> &mut Self",
    "#[must_use]\n    #[inline]\n    pub fn named(mut self, __vitrina_value: String) -> Self",
  ] {
    assert!(text.contains(part), "{part}");
  }
}

#[test]
fn option_set_takes_inner() {
  // Under `option`, `set` and `with` take the inner type and wrap in `Some`, with no where-clause
  // on `Option<T>: Optional` (F2/R10). Every conversion produces the inner value and is wrapped
  // (R12).
  let opt = || FieldShape::Option(OptionShape::new());
  let generic = with_families(named("item", "Option<T>").with_shape(opt()), |f| {
    f.with_setters(vec![SetterSpec::new()])
      .with_withs(vec![WithSpec::new()])
      .with_skips(vec![Family::Get, Family::Ref, Family::RefMut])
  });
  let nick = with_families(named("nick", "Option<String>").with_shape(opt()), |f| {
    f.with_setters(vec![SetterSpec::new().with_conversion(Conversion::Into)])
      .with_withs(vec![
        WithSpec::new().with_conversion(Conversion::from(
          FnConversion::new(path("parse_nick"))
            .with_ty(ty("&str"))
            .with_fallible(true)
            .with_error(ty("NickError")),
        )),
      ])
      .with_skips(vec![Family::Get, Family::Ref, Family::RefMut])
  });
  let stated = with_families(
    named("port", "Option<u16>")
      .with_shape(FieldShape::Option(OptionShape::new().with_inner(ty("u16")))),
    |f| {
      f.with_setters(vec![SetterSpec::new().with_common(constant())])
        .with_skips(vec![Family::Get, Family::Ref, Family::RefMut])
    },
  );
  let generics: Generics = parse_quote!(<T>);
  let text = golden(
    "option_set_takes_inner",
    &model(vec![generic, nick, stated]).with_generics(generics),
  );
  assert!(!text.contains("Optional"), "no `Optional` clause: {text}");
  for part in [
    "pub fn set_item(",
    "__vitrina_value: ::vitrina::Inner<Option<T>>",
    "self.item = ::core::option::Option::Some(__vitrina_value);",
    "impl ::core::convert::Into<::vitrina::Inner<Option<String>>>",
    "::vitrina::__private::__assert_optional::<Option<String>>();",
    "let __vitrina_value = parse_nick(__vitrina_value)?;",
    "self.nick = ::core::option::Option::Some(__vitrina_value);",
    "pub const fn set_port(&mut self, __vitrina_value: u16) -> &mut Self",
    "::vitrina::__private::__assert_optional::<Option<u16>>();",
  ] {
    assert!(text.contains(part), "{part}");
  }
}

#[test]
fn maybe_set_with_take_without() {
  // Option families (`maybe_set`, `maybe_with`, `without`, `clear` const) alongside plain `clear`,
  // `without`, `take`, `update` on a generic field.
  let opt_num = with_families(
    named("timeout", "Option<u64>").with_shape(FieldShape::Option(OptionShape::new())),
    |f| {
      f.with_maybe_sets(vec![MaybeSetSpec::new().with_common(constant())])
        .with_maybe_withs(vec![MaybeWithSpec::new().with_common(constant())])
        .with_clears(vec![ClearSpec::new().with_common(constant())])
        .with_withouts(vec![WithoutSpec::new().with_common(constant())])
        .with_takes(vec![TakeSpec::new()])
        .with_updates(vec![UpdateSpec::new()])
        .with_skips(vec![Family::Get, Family::Ref, Family::RefMut])
    },
  );
  let generic = with_families(named("value", "T"), |f| {
    f.with_clears(vec![ClearSpec::new()])
      .with_withouts(vec![WithoutSpec::new()])
      .with_takes(vec![TakeSpec::new()])
      .with_updates(vec![UpdateSpec::new()])
      .with_skips(vec![Family::Get])
  });
  let generics: Generics = parse_quote!(<T>);
  let text = golden(
    "maybe_set_with_take_without",
    &model(vec![opt_num, generic]).with_generics(generics),
  );
  for part in [
    "pub const fn clear_timeout(&mut self) -> &mut Self",
    "self.timeout = ::core::option::Option::None;",
    "pub const fn maybe_set_timeout(",
    "-> &mut Self",
    "#[must_use]\n    pub const fn maybe_with_timeout(",
    "#[must_use]\n    pub const fn without_timeout(mut self) -> Self",
    "pub fn take_timeout(&mut self) -> Option<u64>",
    "::core::mem::take(&mut self.timeout)",
    "pub fn update_timeout(",
    "f: impl ::core::ops::FnOnce(&mut Option<u64>)",
    "pub fn clear_value(&mut self) -> &mut Self\n    where\n        T: ::core::default::Default,",
    "pub fn take_value(&mut self) -> T\n    where\n        T: ::core::default::Default,",
  ] {
    assert!(text.contains(part), "{part}");
  }
}

#[test]
fn bool_toggle_set_if_with_if_clear() {
  let flag = with_families(named("tls", "bool"), |f| {
    f.with_toggles(vec![ToggleSpec::new().with_common(constant())])
      .with_set_ifs(vec![SetIfSpec::new().with_common(constant())])
      .with_with_ifs(vec![WithIfSpec::new().with_common(constant())])
      .with_clears(vec![ClearSpec::new()])
      .with_withouts(vec![WithoutSpec::new()])
      .with_skips(vec![Family::Get])
  });
  let text = golden("bool_toggle_set_if_with_if_clear", &model(vec![flag]));
  for part in [
    "pub const fn toggle_tls(&mut self) -> &mut Self",
    "let __vitrina_prev: ::core::primitive::bool = self.tls;",
    "self.tls = !__vitrina_prev;",
    "pub const fn set_tls_if(",
    "__vitrina_cond: ::core::primitive::bool",
    "pub const fn with_tls_if(",
    "pub fn clear_tls(&mut self) -> &mut Self",
    "self.tls = ::core::default::Default::default();",
    "#[must_use]\n    pub fn without_tls(mut self) -> Self",
  ] {
    assert!(text.contains(part), "{part}");
  }
}

#[test]
fn into_try_into_fn_try() {
  let port = with_families(named("port", "u16"), |f| {
    f.with_setters(vec![
      SetterSpec::new().with_conversion(TryIntoConversion::new().into()),
      SetterSpec::new()
        .with_common(CommonOptions::new().with_name(ident("set_port_mapped")))
        .with_conversion(TryIntoConversion::new().with_error(ty("PortError")).into()),
      SetterSpec::new()
        .with_common(CommonOptions::new().with_name(ident("set_port_str")))
        .with_conversion(Conversion::from(
          FnConversion::new(path("parse_port"))
            .with_ty(ty("&str"))
            .with_fallible(true)
            .with_error(ty("PortError")),
        )),
      SetterSpec::new()
        .with_common(constant().with_name(ident("set_port_const")))
        .with_conversion(Conversion::from(
          FnConversion::new(path("check_port"))
            .with_fallible(true)
            .with_error(ty("PortError")),
        )),
    ])
    .with_withs(vec![
      WithSpec::new().with_conversion(TryIntoConversion::new().with_error(ty("PortError")).into()),
      WithSpec::new()
        .with_common(CommonOptions::new().with_name(ident("with_port_str")))
        .with_conversion(Conversion::from(
          FnConversion::new(path("parse_port"))
            .with_ty(ty("&str"))
            .with_fallible(true)
            .with_error(ty("PortError")),
        )),
      WithSpec::new()
        .with_common(constant().with_name(ident("with_port_doubled")))
        .with_conversion(Conversion::from(FnConversion::new(path("double_port")))),
    ])
    .with_skips(vec![Family::Get])
  });
  let name = with_families(named("name", "String"), |f| {
    f.with_setters(vec![SetterSpec::new().with_conversion(Conversion::Into)])
      .with_withs(vec![WithSpec::new().with_conversion(Conversion::Into)])
      .with_skips(vec![Family::Get])
  });
  let text = golden("into_try_into_fn_try", &model(vec![port, name]));
  for part in [
    "pub fn set_port<__VitrinaV: ::core::convert::TryInto<u16>>(",
    "<__VitrinaV as ::core::convert::TryInto<u16>>::Error",
    "pub fn set_port_mapped<'__vitrina, __VitrinaV: ::core::convert::TryInto<u16>>(",
    "PortError: ::core::convert::From<",
    "pub fn set_port_str(",
    "pub const fn set_port_const(",
    "match check_port(__vitrina_value) {",
    "pub fn with_port<__VitrinaV: ::core::convert::TryInto<u16>>(",
    "pub fn set_name(",
    "__vitrina_value: impl ::core::convert::Into<String>",
  ] {
    assert!(text.contains(part), "{part}");
  }
}

#[test]
fn vec_table_and_singular() {
  // 1. Bare `vec` beside `with` and `clear`: `<field>_<verb>` names, no `with_items` clash,
  //    `clear_items` truncates to 0, `take_items` is on.
  let items = with_families(
    named("items", "Vec<u32>").with_shape(FieldShape::Vec(VecShape::new())),
    |f| {
      f.with_withs(vec![WithSpec::new()])
        .with_clears(vec![ClearSpec::new()])
        .with_skips(vec![Family::Get])
    },
  );
  // 2. `vec(item = tag)` with all seven opt-in reads switched on and `push` renamed.
  let mut tags = named("tags", "Vec<String>")
    .with_shape(FieldShape::Vec(VecShape::new().with_singular(ident("tag"))));
  {
    let f = tags.families_mut();
    f.push_skip(Family::Get);
    let vec = f.vec_mut();
    for key in [
      VecKey::Len,
      VecKey::IsEmpty,
      VecKey::At,
      VecKey::AtMut,
      VecKey::Contains,
      VecKey::Iter,
      VecKey::IterMut,
    ] {
      vec.row_mut(key).set_enabled(true);
    }
    vec.set_row(
      VecKey::Push,
      VecMethodSpec::new().with_common(CommonOptions::new().with_rename(ident("add_tag"))),
    );
  }
  // 3. Concrete element type on a non-`PartialEq` element, with `contains` on (R1).
  let mut nodes = named("nodes", "Vec<Opaque>").with_shape(FieldShape::Vec(
    VecShape::new()
      .with_singular(ident("node"))
      .with_element(ty("Opaque")),
  ));
  nodes.families_mut().push_skip(Family::Get);
  nodes
    .families_mut()
    .vec_mut()
    .row_mut(VecKey::Contains)
    .set_enabled(true);

  let text = golden("vec_table_and_singular", &model(vec![items, tags, nodes]));
  for part in [
    "pub fn with_items(mut self, __vitrina_value: Vec<u32>) -> Self",
    "pub fn clear_items(&mut self) -> &mut Self {\n        <Vec<u32> as ::vitrina::Sequence>::truncate(&mut self.items, 0);",
    "pub fn items_push(",
    "__vitrina_value: ::vitrina::Item<Vec<u32>>",
    "pub fn items_extend(",
    "<Vec<u32> as ::vitrina::Sequence>::extend_from(&mut self.items, __vitrina_iter);",
    "pub fn take_items(&mut self) -> Vec<u32>",
    "pub fn tags_len(&self) -> ::core::primitive::usize",
    "pub fn tag_at(",
    "::core::option::Option<&::vitrina::Item<Vec<String>>>",
    "pub fn contains_tag<__VitrinaI>(",
    "Vec<String>: ::vitrina::Sequence<Item = __VitrinaI>,",
    "__VitrinaI: ::core::cmp::PartialEq,",
    "pub fn add_tag(",
    "#[must_use]\n    pub fn with_tag(",
    "pub fn pop_tag(",
    "::core::option::Option<::vitrina::Item<Vec<String>>>",
    "pub fn push_node(&mut self, __vitrina_value: Opaque) -> &mut Self",
    "pub fn contains_node<__VitrinaI>(",
  ] {
    assert!(text.contains(part), "{part}");
  }
}

#[test]
fn mutators_hostile_scope() {
  let name = with_families(named("name", "::std::string::String"), |f| {
    f.with_setters(vec![SetterSpec::new().with_conversion(Conversion::Into)])
      .with_withs(vec![WithSpec::new().with_conversion(Conversion::Into)])
      .with_clears(vec![ClearSpec::new()])
      .with_takes(vec![TakeSpec::new()])
      .with_updates(vec![UpdateSpec::new()])
      .with_skips(vec![Family::Get])
  });
  let port = with_families(named("port", "u16"), |f| {
    f.with_setters(vec![
      SetterSpec::new().with_conversion(TryIntoConversion::new().into()),
    ])
    .with_skips(vec![Family::Get])
  });
  let nick = with_families(
    named("nick", "::core::option::Option<::std::string::String>")
      .with_shape(FieldShape::Option(OptionShape::new())),
    |f| {
      f.with_setters(vec![SetterSpec::new()])
        .with_maybe_sets(vec![MaybeSetSpec::new()])
        .with_clears(vec![ClearSpec::new()])
        .with_skips(vec![Family::Get, Family::Ref, Family::RefMut])
    },
  );
  let flag = with_families(named("flag", "bool"), |f| {
    f.with_toggles(vec![ToggleSpec::new()])
      .with_set_ifs(vec![SetIfSpec::new()])
      .with_skips(vec![Family::Get])
  });
  let mut items = named("items", "::std::vec::Vec<u32>").with_shape(FieldShape::Vec(
    VecShape::new().with_singular(ident("item")),
  ));
  items.families_mut().push_skip(Family::Get);
  for key in [VecKey::Len, VecKey::At, VecKey::Contains, VecKey::Iter] {
    items
      .families_mut()
      .vec_mut()
      .row_mut(key)
      .set_enabled(true);
  }
  let struct_model = StructModel::new(ident("S"), StructShape::Named)
    .with_vis(pub_vis())
    .with_view_impl(ViewImpl::None)
    .with_fields(vec![name, port, nick, flag, items]);
  let text = golden("mutators_hostile_scope", &struct_model);
  assert!(!text.contains(".into("), "no method syntax: {text}");
  assert!(!text.contains(".try_into("), "no method syntax: {text}");
  assert!(!text.contains(".push("), "no method syntax: {text}");
  assert!(!text.contains(".contains("), "no method syntax: {text}");
}

#[test]
fn setter_fn_named_value() {
  // A conversion function literally named `value` must not be shadowed by the setter's parameter.
  let name = with_families(named("name", "String"), |f| {
    f.with_setters(vec![
      SetterSpec::new().with_conversion(Conversion::from(
        FnConversion::new(path("value")).with_ty(ty("&str")),
      )),
      SetterSpec::new()
        .with_common(CommonOptions::new().with_name(ident("try_set_name")))
        .with_conversion(Conversion::from(
          FnConversion::new(path("value"))
            .with_ty(ty("&str"))
            .with_fallible(true)
            .with_error(ty("NameError")),
        )),
    ])
    .with_withs(vec![WithSpec::new().with_conversion(Conversion::from(
      FnConversion::new(path("value")).with_ty(ty("&str")),
    ))])
    .with_skips(vec![Family::Get])
  });
  let port = with_families(named("port", "u16"), |f| {
    f.with_setters(vec![
      SetterSpec::new()
        .with_common(constant())
        .with_conversion(Conversion::from(
          FnConversion::new(path("value"))
            .with_fallible(true)
            .with_error(ty("NameError")),
        )),
    ])
    .with_skips(vec![Family::Get])
  });
  let text = super::common::pretty(model(vec![name, port]).emit_item().unwrap());
  for part in [
    "pub fn set_name(&mut self, __vitrina_value: &str) -> &mut Self",
    "self.name = value(__vitrina_value);",
    "let __vitrina_value = value(__vitrina_value)?;",
    "pub fn with_name(mut self, __vitrina_value: &str) -> Self",
    "pub const fn set_port(",
    "match value(__vitrina_value) {",
  ] {
    assert!(text.contains(part), "{part}");
  }
}

#[test]
fn generated_method_type_params_take_the_reserved_prefix() {
  // The type parameters of `try_into` and `vec(contains)` are `__VitrinaV` and `__VitrinaI`, so
  // no name in the user's scope can be the one the signature means: not a module alias `__V`, and
  // not the expansion of a type macro, which no scan of the field's type can see.
  let value = with_families(named("value", "__V"), |f| {
    f.with_setters(vec![
      SetterSpec::new().with_conversion(Conversion::from(TryIntoConversion::new())),
    ])
    .with_withs(vec![WithSpec::new().with_conversion(Conversion::from(
      TryIntoConversion::new().with_error(ty("__V")),
    ))])
    .with_skips(vec![Family::Get])
  });
  let byte = with_families(named("byte", "byte!()"), |f| {
    f.with_setters(vec![
      SetterSpec::new().with_conversion(Conversion::from(TryIntoConversion::new())),
    ])
    .with_skips(vec![Family::Get])
  });
  let items = with_families(
    named("items", "__I").with_shape(FieldShape::Vec(VecShape::new())),
    |f| {
      let mut table = f.vec().clone();
      table.row_mut(VecKey::Contains).set_enabled(true);
      f.with_vec(table).with_skips(vec![Family::Get])
    },
  );
  let s = model(vec![value, byte, items]).with_generics(parse_quote!(<__V_>));
  let text = super::common::pretty(s.emit_item().unwrap());
  assert!(text.contains("pub fn set_value<__VitrinaV: ::core::convert::TryInto<__V>>("));
  assert!(text.contains("pub fn with_value<__VitrinaV: ::core::convert::TryInto<__V>>("));
  assert!(text.contains("pub fn set_byte<__VitrinaV: ::core::convert::TryInto<byte!()>>("));
  assert!(text.contains("pub fn items_contains<__VitrinaI>("));
  assert!(text.contains("__I: ::vitrina::Sequence<Item = __VitrinaI>,"));
  // A scan of the item's names would have picked `__V__`, past the item's own `__V_`.
  assert!(!text.contains("__V__"));
}

#[test]
fn take_requires_default_for_a_lifetime_only_field() {
  // `Default` may hold for some of the item's lifetimes only, as one for `Label<'static>` does: the
  // clause names the field's type, and `take_label` exists for those lifetimes.
  let label = with_families(named("label", "Label<'a>"), |f| {
    f.with_takes(vec![TakeSpec::new()])
      .with_skips(vec![Family::Get])
  });
  let generics: Generics = parse_quote!(<'a>);
  let text = golden(
    "take_requires_default_for_a_lifetime_only_field",
    &model(vec![label]).with_generics(generics),
  );
  assert!(text.contains("Label<'a>: ::core::default::Default,"));
}

#[test]
fn take_requires_default_for_a_type_macro_field() {
  // `label!()` may expand to `Label<'a>` without writing the lifetime: a type macro counts as
  // naming the item's lifetimes, as it does its type and const parameters.
  let label = with_families(named("label", "label!()"), |f| {
    f.with_takes(vec![TakeSpec::new()])
      .with_skips(vec![Family::Get])
  });
  let generics: Generics = parse_quote!(<'a>);
  let text = golden(
    "take_requires_default_for_a_type_macro_field",
    &model(vec![label]).with_generics(generics),
  );
  assert!(text.contains("label!(): ::core::default::Default,"));
}

#[test]
fn a_conditional_must_use_replaces_the_default_one() {
  // The default `#[must_use]` applies where the entry's own does not, a nested `cfg_attr`
  // included: rustc warns of a second one and ignores its message.
  let with_attr = |name: &str, tokens: proc_macro2::TokenStream| {
    with_families(named(name, "u8"), |f| {
      f.with_withs(vec![
        WithSpec::new().with_common(CommonOptions::new().with_attrs(vec![attr(tokens)])),
      ])
      .with_skips(vec![Family::Get])
    })
  };
  let x = with_attr(
    "x",
    quote!(#[cfg_attr(all(), must_use = "keep the updated value")]),
  );
  let y = with_attr("y", quote!(#[cfg_attr(all(), cfg_attr(any(), must_use))]));
  let z = with_attr("z", quote!(#[must_use = "keep it"]));
  let text = golden(
    "a_conditional_must_use_replaces_the_default_one",
    &model(vec![x, y, z]),
  );
  assert!(text.contains("#[cfg_attr(not(all()), must_use)]"));
  assert!(text.contains("#[cfg_attr(not(all(all(), any())), must_use)]"));
  assert_eq!(text.matches("must_use").count(), 5);
}

#[test]
fn take_requires_default_for_a_self_projection() {
  // A projection through `Self` may name the item's lifetimes without writing them: the clause
  // names the field's type, as for a lifetime written out.
  let slot = with_families(named("slot", "<Self as Storage>::Slot"), |f| {
    f.with_takes(vec![TakeSpec::new()])
      .with_skips(vec![Family::Get])
  });
  let generics: Generics = parse_quote!(<'a>);
  let text = golden(
    "take_requires_default_for_a_self_projection",
    &model(vec![slot]).with_generics(generics),
  );
  assert!(text.contains("<Self as Storage>::Slot: ::core::default::Default,"));
}

#[test]
fn a_try_into_setter_names_its_receivers_lifetime() {
  // `Failure<'_>` takes the receiver's lifetime, and the where-clause, which cannot elide one,
  // names it: the receiver names it too.
  let port = with_families(named("port", "u16"), |f| {
    f.with_setters(vec![SetterSpec::new().with_conversion(Conversion::from(
      TryIntoConversion::new().with_error(ty("Failure<'_>")),
    ))])
    .with_skips(vec![Family::Get])
  });
  let text = golden(
    "a_try_into_setter_names_its_receivers_lifetime",
    &model(vec![port]),
  );
  assert!(text.contains("&'__vitrina mut self,"));
  assert!(!text.replace("'__vitrina", "").contains("'_"));
}

#[test]
fn a_try_into_setter_replaces_an_explicit_wildcard_reference_lifetime() {
  // `&'_ str` is an elided reference lifetime too, and must be rewritten to `'__vitrina` in both
  // the return type and the `where`-clause predicate (avoiding E0637 on Rust 1.87).
  let port = with_families(named("port", "u16"), |f| {
    f.with_setters(vec![SetterSpec::new().with_conversion(Conversion::from(
      TryIntoConversion::new().with_error(ty("&'_ str")),
    ))])
    .with_skips(vec![Family::Get])
  });
  let text = golden(
    "a_try_into_setter_replaces_an_explicit_wildcard_reference_lifetime",
    &model(vec![port]),
  );
  assert!(text.contains("&'__vitrina mut self,"));
  assert!(text.contains(
    "-> ::vitrina::__private::TrySetResult<'__vitrina, Self, fn(&()) -> &'__vitrina str>"
  ));
  assert!(!text.replace("'__vitrina", "").contains("'_"));
}

#[test]
fn an_associated_type_tail_is_sized_for_consuming_methods() {
  // `A::Tail` may be unsized, and no `?Sized` is written: every method that takes `self` by value
  // on a generic item carries `Self: Sized`, and one that moves the tail's value carries
  // `A::Tail: Sized` too.
  let consuming = |field| {
    with_families(field, |f| {
      f.with_intos(vec![IntoSpec::new()])
        .with_withs(vec![WithSpec::new()])
        .with_skips(vec![Family::Get])
    })
  };
  let generics: Generics = parse_quote!(<A: Store>);
  let text = golden(
    "an_associated_type_tail_is_sized_for_consuming_methods",
    &model(vec![
      consuming(named("head", "u8")),
      consuming(named("tail", "A::Tail")),
    ])
    .with_generics(generics),
  );
  assert_eq!(text.matches("Self: ::core::marker::Sized,").count(), 4);
  assert_eq!(text.matches("A::Tail: ::core::marker::Sized,").count(), 2);
}

#[test]
fn consuming_methods_on_a_possibly_unsized_item() {
  // On `S<T: ?Sized>` a method that takes `self` exists for the sized instances: it carries
  // `Self: Sized`, and the methods that borrow serve `S<[u8]>` too.
  let id = with_families(named("id", "u8"), |f| {
    f.with_intos(vec![IntoSpec::new()])
      .with_withs(vec![WithSpec::new()])
  });
  let body = with_families(named("body", "T"), |f| f.with_skip_all(true));
  let generics: Generics = parse_quote!(<T: ?Sized>);
  let text = golden(
    "consuming_methods_on_a_possibly_unsized_item",
    &model(vec![id, body]).with_generics(generics),
  );
  assert_eq!(text.matches("Self: ::core::marker::Sized,").count(), 2);
}

#[test]
fn a_try_into_setter_preserves_a_hidden_error_lifetime() {
  // `ErrAlias` hides its lifetime (`ErrAlias<'a>`), while `ErrAlias<'_>` writes an explicit
  // wildcard; both evaluate at `'__vitrina` in the return type and `From` predicate, and a const
  // fallible setter emits no `#[allow(unused_mut)]` beneath `#[forbid(unused_mut)]`.
  let port = with_families(named("port", "u16"), |f| {
    f.with_setters(vec![
      SetterSpec::new().with_conversion(Conversion::from(
        TryIntoConversion::new().with_error(ty("ErrAlias")),
      )),
      SetterSpec::new()
        .with_common(CommonOptions::new().with_name(ident("set_port_wildcard")))
        .with_conversion(Conversion::from(
          TryIntoConversion::new().with_error(ty("ErrAlias<'_>")),
        )),
      SetterSpec::new()
        .with_common(
          constant()
            .with_name(ident("set_port_forbid"))
            .with_attrs(vec![attr(quote!(#[forbid(unused_mut)]))]),
        )
        .with_conversion(Conversion::from(
          FnConversion::new(path("check_port"))
            .with_fallible(true)
            .with_error(ty("PortErr")),
        )),
    ])
    .with_skips(vec![Family::Get])
  });
  let text = golden(
    "a_try_into_setter_preserves_a_hidden_error_lifetime",
    &model(vec![port]),
  );
  assert!(
    text.contains("-> ::vitrina::__private::TrySetResult<'__vitrina, Self, fn(&()) -> ErrAlias>")
  );
  assert!(text.contains("fn(&()) -> ErrAlias,"));
  assert!(text.contains("-> ::core::result::Result<&'__vitrina mut Self, ErrAlias<'__vitrina>>"));
  assert!(text.contains("#[forbid(unused_mut)]"));
  assert!(!text.contains("unused_mut)\n"));
}

#[test]
fn a_try_into_setter_projects_error_at_receiver_lifetime() {
  // `<Self as Errs<'_>>::E` is an associated-type projection whose trait lifetime is `'_` (not a
  // hidden GAT lifetime, which Rust rejects with E0107): substituting `'__vitrina` directly keeps
  // the projection scoped to the receiver borrow rather than quantifying over all lifetimes.
  let port = with_families(named("port", "u16"), |f| {
    f.with_setters(vec![SetterSpec::new().with_conversion(Conversion::from(
      TryIntoConversion::new().with_error(ty("<Self as Errs<'_>>::E")),
    ))])
    .with_skips(vec![Family::Get])
  });
  let tag = with_families(named("tag", "&'a str"), |f| f.with_skip_all(true));
  let s = model(vec![tag, port]).with_generics(parse_quote!(<'a>));
  let text = golden("a_try_into_setter_projects_error_at_receiver_lifetime", &s);
  assert!(
    text.contains("-> ::core::result::Result<&'__vitrina mut Self, <Self as Errs<'__vitrina>>::E>")
  );
  assert!(text.contains(">>::E: ::core::convert::From<"));
  assert!(!text.contains("TrySetResult"));
}
