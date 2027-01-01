//! The mutator families and the `vec` table: each test builds a model, checks its golden, and says
//! what the text must show. `tests/compiled.rs` compiles the same files and calls what they define.

use quote::quote;
use syn::{ExprPath, Generics, parse_quote};
use vitrina_codegen::{
  Callable, ClearSpec, CommonOptions, Conversion, Family, FieldShape, FnConversion, IntoSpec,
  MaybeSetSpec, MaybeWithSpec, OptionalShape, SeqKey, SeqMethodSpec, SeqShape, SetIfSpec,
  SetterSpec, StructModel, StructShape, TakeSpec, ToggleSpec, TryIntoConversion, UpdateSpec,
  ViewImpl, WithIfSpec, WithSpec, WithoutSpec,
};

use super::common::{
  attr, constant, golden, ident, model, named, pretty, pub_vis, ty, with_families,
};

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
  // on `Option<T>: Optional`. Every conversion produces the inner value, which is wrapped.
  let opt = || FieldShape::Optional(OptionalShape::new());
  let generic = with_families(named("item", "Option<T>").with_shape(opt()), |f| {
    f.with_setters(vec![SetterSpec::new()])
      .with_withs(vec![WithSpec::new()])
      .with_skips(vec![Family::Get, Family::Ref, Family::RefMut])
  });
  let nick = with_families(named("nick", "Option<String>").with_shape(opt()), |f| {
    f.with_setters(vec![SetterSpec::new().with_conversion(Conversion::Into)])
      .with_withs(vec![
        WithSpec::new().with_conversion(Conversion::from(
          FnConversion::new(Callable::Path(path("parse_nick")))
            .with_ty(ty("&str"))
            .with_fallible(true)
            .with_error(ty("NickError")),
        )),
      ])
      .with_skips(vec![Family::Get, Family::Ref, Family::RefMut])
  });
  let stated = with_families(
    named("port", "Option<u16>").with_shape(FieldShape::Optional(
      OptionalShape::new().with_inner(ty("u16")),
    )),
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
    "self.nick = ::core::option::Option::Some(parse_nick(__vitrina_value)?);",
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
    named("timeout", "Option<u64>").with_shape(FieldShape::Optional(OptionalShape::new())),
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
    "/// Takes `timeout` out, leaving the default of its type.",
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
          FnConversion::new(Callable::Path(path("parse_port")))
            .with_ty(ty("&str"))
            .with_fallible(true)
            .with_error(ty("PortError")),
        )),
      SetterSpec::new()
        .with_common(constant().with_name(ident("set_port_const")))
        .with_conversion(Conversion::from(
          FnConversion::new(Callable::Path(path("check_port")))
            .with_fallible(true)
            .with_error(ty("PortError")),
        )),
    ])
    .with_withs(vec![
      WithSpec::new().with_conversion(TryIntoConversion::new().with_error(ty("PortError")).into()),
      WithSpec::new()
        .with_common(CommonOptions::new().with_name(ident("with_port_str")))
        .with_conversion(Conversion::from(
          FnConversion::new(Callable::Path(path("parse_port")))
            .with_ty(ty("&str"))
            .with_fallible(true)
            .with_error(ty("PortError")),
        )),
      WithSpec::new()
        .with_common(constant().with_name(ident("with_port_doubled")))
        .with_conversion(Conversion::from(FnConversion::new(Callable::Path(path(
          "double_port",
        ))))),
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
fn higher_ranked_function_pointer_errors_keep_their_binder() {
  fn compact(text: &str) -> String {
    let text: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    text
      .replace("fn(&'astr,)", "fn(&'astr)")
      .replace("fn(&str,)", "fn(&str)")
  }

  let higher_ranked = ty("for<'a> fn(&'a str)");
  let grouped = syn::Type::Group(syn::TypeGroup {
    attrs: Vec::new(),
    group_token: Default::default(),
    elem: Box::new(syn::Type::Group(syn::TypeGroup {
      attrs: Vec::new(),
      group_token: Default::default(),
      elem: Box::new(higher_ranked.clone()),
    })),
  });
  let cases = [
    (higher_ranked, "for<'a>fn(&'astr)", "(for<'a>fn(&'astr))"),
    (grouped, "for<'a>fn(&'astr)", "(for<'a>fn(&'astr))"),
    (
      ty("(for<'a> fn(&'a str))"),
      "(for<'a>fn(&'astr))",
      "(for<'a>fn(&'astr))",
    ),
    (ty("fn(&str)"), "fn(&str)", "fn(&str)"),
    (
      ty("::core::primitive::u8"),
      "::core::primitive::u8",
      "::core::primitive::u8",
    ),
  ];

  for (error, result_error, subject) in cases {
    let options =
      || CommonOptions::new().with_bounds(vec![parse_quote!(u16: ::core::marker::Copy)]);
    let value = with_families(named("value", "u8"), |families| {
      families
        .with_setters(vec![
          SetterSpec::new()
            .with_common(options())
            .with_conversion(TryIntoConversion::new().with_error(error.clone()).into()),
        ])
        .with_withs(vec![
          WithSpec::new()
            .with_common(options())
            .with_conversion(TryIntoConversion::new().with_error(error.clone()).into()),
        ])
        .with_skips(vec![Family::Get])
    });
    let model = model(vec![value]);

    for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
      for text in [tokens.to_string(), pretty(tokens)] {
        let text = compact(&text);
        let predicate = format!("{subject}:::core::convert::From<");
        assert_eq!(text.matches(&predicate).count(), 2, "{text}");
        assert_eq!(
          text.matches("u16:::core::marker::Copy").count(),
          2,
          "{text}"
        );
        assert!(
          text.contains(&format!("::core::result::Result<&mutSelf,{result_error}")),
          "{text}"
        );
        assert!(
          text.contains(&format!("::core::result::Result<Self,{result_error}")),
          "{text}"
        );
      }
    }
  }
}

#[test]
fn vec_table_and_singular() {
  // 1. Bare `vec` beside `with` and `clear`: `<field>_<verb>` names, no `with_items` clash,
  //    `clear_items` truncates to 0, `take_items` is on.
  let items = with_families(
    named("items", "Vec<u32>").with_shape(FieldShape::Seq(SeqShape::new())),
    |f| {
      f.with_withs(vec![WithSpec::new()])
        .with_clears(vec![ClearSpec::new()])
        .with_skips(vec![Family::Get])
    },
  );
  // 2. `vec(item = tag)` with all seven opt-in reads switched on and `push` renamed.
  let mut tags = named("tags", "Vec<String>")
    .with_shape(FieldShape::Seq(SeqShape::new().with_singular(ident("tag"))));
  {
    let f = tags.families_mut();
    f.push_skip(Family::Get);
    let vec = f.seq_mut();
    for key in [
      SeqKey::Len,
      SeqKey::IsEmpty,
      SeqKey::At,
      SeqKey::AtMut,
      SeqKey::Contains,
      SeqKey::Iter,
      SeqKey::IterMut,
    ] {
      vec.row_mut(key).set_enabled(true);
    }
    vec.set_row(
      SeqKey::Push,
      SeqMethodSpec::new().with_common(CommonOptions::new().with_rename(ident("add_tag"))),
    );
  }
  // 3. Concrete element type on a non-`PartialEq` element, with `contains` on.
  let mut nodes = named("nodes", "Vec<Opaque>").with_shape(FieldShape::Seq(
    SeqShape::new()
      .with_singular(ident("node"))
      .with_element(ty("Opaque")),
  ));
  nodes.families_mut().push_skip(Family::Get);
  nodes
    .families_mut()
    .seq_mut()
    .row_mut(SeqKey::Contains)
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
    "Vec<String>: ::vitrina::__private::SequenceContains<__VitrinaI>,",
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
      .with_shape(FieldShape::Optional(OptionalShape::new())),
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
  let mut items = named("items", "::std::vec::Vec<u32>").with_shape(FieldShape::Seq(
    SeqShape::new().with_singular(ident("item")),
  ));
  items.families_mut().push_skip(Family::Get);
  for key in [SeqKey::Len, SeqKey::At, SeqKey::Contains, SeqKey::Iter] {
    items
      .families_mut()
      .seq_mut()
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
        FnConversion::new(Callable::Path(path("value"))).with_ty(ty("&str")),
      )),
      SetterSpec::new()
        .with_common(CommonOptions::new().with_name(ident("try_set_name")))
        .with_conversion(Conversion::from(
          FnConversion::new(Callable::Path(path("value")))
            .with_ty(ty("&str"))
            .with_fallible(true)
            .with_error(ty("NameError")),
        )),
    ])
    .with_withs(vec![WithSpec::new().with_conversion(Conversion::from(
      FnConversion::new(Callable::Path(path("value"))).with_ty(ty("&str")),
    ))])
    .with_skips(vec![Family::Get])
  });
  let port = with_families(named("port", "u16"), |f| {
    f.with_setters(vec![
      SetterSpec::new()
        .with_common(constant())
        .with_conversion(Conversion::from(
          FnConversion::new(Callable::Path(path("value")))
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
    "self.name = value(__vitrina_value)?;",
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
    named("items", "__I").with_shape(FieldShape::Seq(SeqShape::new())),
    |f| {
      let mut table = f.seq().clone();
      table.row_mut(SeqKey::Contains).set_enabled(true);
      f.with_seq(table).with_skips(vec![Family::Get])
    },
  );
  let s = model(vec![value, byte, items]).with_generics(parse_quote!(<__V_>));
  let text = super::common::pretty(s.emit_item().unwrap());
  assert!(text.contains("pub fn set_value<__VitrinaV: ::core::convert::TryInto<__V>>("));
  assert!(text.contains("pub fn with_value<__VitrinaV: ::core::convert::TryInto<__V>>("));
  assert!(text.contains("pub fn set_byte<__VitrinaV: ::core::convert::TryInto<byte!()>>("));
  assert!(text.contains("pub fn items_contains<__VitrinaI>("));
  assert!(text.contains("__I: ::vitrina::__private::SequenceContains<__VitrinaI>,"));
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
  // `ErrAlias` hides its lifetime, while `ErrAlias<'_>` names the receiver's borrow explicitly.
  // A const fallible setter emits no `#[allow(unused_mut)]` beneath `#[forbid(unused_mut)]`.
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
          FnConversion::new(Callable::Path(path("check_port")))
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
  assert!(text.contains(
    "pub fn set_port<'__vitrina, __VitrinaV: ::core::convert::TryInto<u16>>(\n        &mut self,"
  ));
  assert!(text.contains("fn(&()) -> ErrAlias,"));
  assert!(text.contains("-> ::core::result::Result<&'__vitrina mut Self, ErrAlias<'__vitrina>>"));
  assert!(!text.contains("TrySetResult"));
  assert!(text.contains("#[forbid(unused_mut)]"));
  assert!(!text.contains("unused_mut)\n"));
}

#[test]
fn a_try_into_setter_keeps_owned_and_opaque_errors_independent_of_the_receiver() {
  for error in [ty("ErrAlias"), ty("error_type!()")] {
    let port = with_families(named("port", "u16"), |families| {
      families
        .with_setters(vec![SetterSpec::new().with_conversion(Conversion::from(
          TryIntoConversion::new().with_error(error.clone()),
        ))])
        .with_skips(vec![Family::Get])
    });
    let model = model(vec![port]);
    for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
      let file: syn::File = syn::parse2(tokens).unwrap();
      let setter = file
        .items
        .iter()
        .find_map(|item| match item {
          syn::Item::Impl(item) => item.items.iter().find_map(|item| match item {
            syn::ImplItem::Fn(method) if method.sig.ident == "set_port" => Some(method),
            _ => None,
          }),
          _ => None,
        })
        .unwrap();
      let receiver = setter.sig.receiver().unwrap();
      assert!(matches!(
        &receiver.kind,
        syn::ReceiverKind::Reference(_, None, Some(_))
      ));
      let output: syn::ReturnType = parse_quote!(
        -> ::core::result::Result<
          &mut Self,
          ::vitrina::__private::ReturnOf<'__vitrina, fn(&()) -> #error>
        >
      );
      assert_eq!(setter.sig.output, output);
      let predicate: syn::WherePredicate = parse_quote!(
        ::vitrina::__private::ReturnOf<'__vitrina, fn(&()) -> #error>:
          ::core::convert::From<<__VitrinaV as ::core::convert::TryInto<u16>>::Error>
      );
      assert!(
        setter
          .sig
          .generics
          .where_clause
          .as_ref()
          .unwrap()
          .predicates
          .iter()
          .any(|p| p == &predicate)
      );
    }
  }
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

#[test]
fn a_try_into_setter_borrows_projected_error() {
  let port = with_families(named("port", "u8"), |families| {
    families
      .with_setters(vec![SetterSpec::new().with_conversion(Conversion::from(
        TryIntoConversion::new().with_error(ty("&<Self as Errors<'_>>::Message")),
      ))])
      .with_skips(vec![Family::Get])
  });
  let tag = with_families(named("tag", "&'s str"), |families| {
    families.with_skip_all(true)
  });
  let s = model(vec![tag, port]).with_generics(parse_quote!(<'s>));
  let error: syn::Type = parse_quote!(&'__vitrina <Self as Errors<'__vitrina>>::Message);
  for tokens in [s.emit_item().unwrap(), s.emit_impls().unwrap()] {
    let file: syn::File = syn::parse2(tokens).unwrap();
    let setter = file
      .items
      .iter()
      .find_map(|item| match item {
        syn::Item::Impl(item) => item.items.iter().find_map(|item| match item {
          syn::ImplItem::Fn(method) if method.sig.ident == "set_port" => Some(method),
          _ => None,
        }),
        _ => None,
      })
      .unwrap();
    let syn::ReturnType::Type(_, output) = &setter.sig.output else {
      panic!("setter must return a Result");
    };
    let syn::Type::Path(result) = output.as_ref() else {
      panic!("setter must return a Result");
    };
    let syn::PathArguments::AngleBracketed(arguments) =
      &result.path.segments.last().unwrap().arguments
    else {
      panic!("Result must have type arguments");
    };
    assert_eq!(
      arguments.args.iter().nth(1),
      Some(&syn::GenericArgument::Type(error.clone()))
    );
    assert!(setter.sig.generics.where_clause.as_ref().unwrap().predicates.iter().any(
      |predicate| matches!(predicate, syn::WherePredicate::Type(bound) if bound.bounded_ty == error)
    ));
  }
}

#[test]
fn deprecated_fn_setters_keep_storage_type_as_the_call_context() {
  for option in [false, true] {
    for conditional in [false, true] {
      let storage = if option {
        "Option<&'static [u8]>"
      } else {
        "&'static [u8]"
      };
      let conversion = || {
        Conversion::from(
          FnConversion::new(Callable::Path(path("convert"))).with_ty(ty("&'static [u8; 1]")),
        )
      };
      let deprecation = if conditional {
        attr(quote!(#[cfg_attr(any(), deprecated)]))
      } else {
        attr(quote!(#[deprecated]))
      };
      let field = with_families(
        named("value", storage).with_attrs(vec![deprecation]),
        |families| {
          families
            .with_setters(vec![SetterSpec::new().with_conversion(conversion())])
            .with_withs(vec![WithSpec::new().with_conversion(conversion())])
        },
      );
      let field = if option {
        field.with_shape(FieldShape::Optional(OptionalShape::new()))
      } else {
        field
      };
      let model = model(vec![field]);
      for tokens in [model.emit_impls().unwrap(), model.emit_item().unwrap()] {
        let text = super::common::pretty(tokens);
        let compact: String = text.chars().filter(|ch| !ch.is_whitespace()).collect();
        if conditional {
          assert!(compact.contains("#[cfg(any())]"), "{text}");
          assert!(compact.contains("#[cfg(not(any()))]"), "{text}");
        } else {
          assert!(!compact.contains("#[cfg(any())]"), "{text}");
        }
        assert_eq!(compact.matches("let__vitrina_some=").count(), 2, "{text}");
        assert_eq!(
          compact
            .matches("iflet::core::option::Option::Some(__vitrina_rhs)=")
            .count(),
          2,
          "{text}"
        );
        assert_eq!(
          compact.matches("convert(__vitrina_value)").count(),
          if conditional { 4 } else { 2 },
          "{text}"
        );
        if option {
          assert!(compact.contains("Option::<Option<&'static[u8]"), "{text}");
          assert!(
            compact
              .contains("__vitrina_some(::core::option::Option::Some(convert(__vitrina_value)"),
            "{text}"
          );
        } else {
          assert!(compact.contains("Option::<&'static[u8]"), "{text}");
          assert!(
            compact.contains("__vitrina_some(convert(__vitrina_value)"),
            "{text}"
          );
        }
      }
    }
  }
}

#[test]
fn fallible_fn_conversion_stays_in_the_assignment() {
  for option in [false, true] {
    for deprecation in 0..3 {
      let storage = if option {
        "Option<&'static [u8]>"
      } else {
        "&'static [u8]"
      };
      let conversion = || {
        Conversion::from(
          FnConversion::new(Callable::Path(path("convert")))
            .with_ty(ty("&'static [u8; 1]"))
            .with_fallible(true)
            .with_error(ty("&'static str")),
        )
      };
      let attrs = match deprecation {
        1 => vec![attr(quote!(#[deprecated]))],
        2 => vec![attr(quote!(#[cfg_attr(any(), deprecated)]))],
        _ => Vec::new(),
      };
      let field = with_families(named("value", storage).with_attrs(attrs), |families| {
        families
          .with_setters(vec![SetterSpec::new().with_conversion(conversion())])
          .with_withs(vec![WithSpec::new().with_conversion(conversion())])
      });
      let field = if option {
        field.with_shape(FieldShape::Optional(OptionalShape::new()))
      } else {
        field
      };
      let model = model(vec![field]);
      for tokens in [model.emit_impls().unwrap(), model.emit_item().unwrap()] {
        let raw: String = tokens.to_string().split_whitespace().collect();
        let text: String = pretty(tokens).split_whitespace().collect();
        assert_eq!(
          raw.matches("convert(__vitrina_value)?").count(),
          if deprecation == 2 { 4 } else { 2 },
          "{raw}"
        );
        assert!(!raw.contains("let__vitrina_value=convert("), "{raw}");
        let value = if option {
          "::core::option::Option::Some(convert(__vitrina_value)?)"
        } else {
          "convert(__vitrina_value)?"
        };
        if deprecation == 0 || deprecation == 2 {
          assert!(raw.contains(&format!("self.value={value};")), "{raw}");
        }
        if deprecation != 0 {
          assert!(raw.contains(&format!("__vitrina_some({value})")), "{raw}");
          assert_eq!(text.matches("let__vitrina_some=").count(), 2, "{text}");
        }
        if deprecation == 2 {
          assert!(text.contains("#[cfg(any())]"), "{text}");
          assert!(text.contains("#[cfg(not(any()))]"), "{text}");
        }
      }
    }
  }
}

#[test]
fn replace_emits_mem_replace_without_default_bound() {
  use vitrina_codegen::ReplaceSpec;

  let plain = with_families(named("value", "T"), |f| {
    f.with_replaces(vec![
      ReplaceSpec::new().with_common(constant()),
      ReplaceSpec::new().with_common(CommonOptions::new().with_name(ident("swap_value"))),
    ])
    .with_skips(vec![Family::Get])
  });
  let model = model(vec![plain]).with_generics(parse_quote!(<T: ?Sized>));
  let text = pretty(model.emit_impls().unwrap());
  for part in [
    "pub const fn replace_value(&mut self, __vitrina_value: T) -> T",
    "where\n        T: ::core::marker::Sized,",
    "::core::mem::replace(&mut self.value, __vitrina_value)",
    "pub fn swap_value(&mut self, __vitrina_value: T) -> T",
  ] {
    assert!(text.contains(part), "missing {part}\n{text}");
  }
  assert!(!text.contains("Default"), "no Default bound: {text}");
}

#[test]
fn explicit_edition_2024_keywords_take_trailing_underscore() {
  use vitrina_codegen::{
    AsStrSpec, CtorArg, CtorModel, DefaultConstSpec, DefaultFnSpec, DefaultSource, EnumModel,
    FieldDefault, FromStrSpec, GetterSpec, VariantModel, VariantStructs,
  };

  const EDITION_2024_KEYWORDS: &[&str] = &[
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "self", "Self", "static", "struct", "super", "trait", "true", "try", "type",
    "typeof", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
  ];

  for &kw in EDITION_2024_KEYWORDS {
    let expected = format!("{kw}_");

    let field = with_families(named("value", "u8"), |f| {
      f.with_setters(vec![
        SetterSpec::new().with_common(CommonOptions::new().with_rename(ident(kw))),
      ])
      .with_skips(vec![Family::Get])
    });
    let tokens = model(vec![field]).emit_impls().unwrap();
    let parsed: syn::File = syn::parse2(tokens.clone())
      .unwrap_or_else(|e| panic!("invalid Rust for keyword `{kw}`: {e}\n{tokens}"));
    let text = pretty(tokens);
    assert!(
      text.contains(&format!("pub fn {expected}(")),
      "expected `pub fn {expected}(` for keyword `{kw}`:\n{text}"
    );
    assert!(!parsed.items.is_empty());
  }

  // Constructors, extra args, default helpers, getters, and enum helpers normalize keywords too,
  // while raw identifiers (`r#type`, `r#gen`) remain as written.
  let f = with_families(named("value", "u8"), |f| {
    f.with_getters(vec![
      GetterSpec::new().with_common(CommonOptions::new().with_rename(ident("gen"))),
      GetterSpec::new().with_common(
        CommonOptions::new().with_name(syn::parse_str::<syn::Ident>("r#gen").unwrap()),
      ),
    ])
  })
  .with_default(
    FieldDefault::new(DefaultSource::Default)
      .with_func(DefaultFnSpec::new().with_common(CommonOptions::new().with_name(ident("match"))))
      .with_constant(
        DefaultConstSpec::new().with_common(CommonOptions::new().with_name(ident("type"))),
      ),
  );
  let ctor = CtorModel::new(ident("async")).with_arg(CtorArg::new(ident("gen"), ty("u8")));
  let s_tokens = model(vec![f])
    .with_ctor(ctor)
    .with_default(
      vitrina_codegen::DefaultModel::new().with_mode(vitrina_codegen::DefaultMode::Fields),
    )
    .emit_impls()
    .unwrap();
  let s_text = pretty(s_tokens.clone());
  assert!(syn::parse2::<syn::File>(s_tokens).is_ok(), "{s_text}");
  for part in [
    "pub fn gen_(&self)",
    "pub fn r#gen(&self)",
    "pub fn async_(gen_: u8)",
    "fn match_() -> u8",
    "pub const type_: u8",
  ] {
    assert!(s_text.contains(part), "missing `{part}`:\n{s_text}");
  }

  let e_tokens = EnumModel::new(ident("Kind"))
    .with_vis(pub_vis())
    .with_variant(VariantModel::new(ident("One")))
    .with_as_str(AsStrSpec::new().with_common(CommonOptions::new().with_rename(ident("gen"))))
    .with_parse(
      FromStrSpec::new()
        .with_common(CommonOptions::new().with_rename(ident("match")))
        .with_error(ident("type")),
    )
    .emit_impls()
    .unwrap();
  let e_text = pretty(e_tokens.clone());
  assert!(syn::parse2::<syn::File>(e_tokens).is_ok(), "{e_text}");
  for part in [
    "pub const fn gen_(&self)",
    "pub const fn match_<",
    "pub struct type_<",
  ] {
    assert!(e_text.contains(part), "missing `{part}`:\n{e_text}");
  }

  let mut vs = VariantStructs::new(parse_quote! {
    enum Event {
      Ping { x: u8 },
    }
  });
  vs.spec_mut(0).set_rename(ident("gen"));
  let vs_tokens = vs.emit_item().unwrap();
  let vs_text = pretty(vs_tokens.clone());
  assert!(syn::parse2::<syn::File>(vs_tokens).is_ok(), "{vs_text}");
  assert!(vs_text.contains("struct gen_"), "{vs_text}");
}

#[test]
fn generic_sequence_with_stated_element_equates_item_in_bounds() {
  let mut items = named("items", "C").with_shape(FieldShape::Seq(
    SeqShape::new()
      .with_singular(ident("item"))
      .with_element(ty("u8")),
  ));
  items.families_mut().push_skip(Family::Get);
  items.families_mut().push_clear(ClearSpec::new());
  items.families_mut().push_without(WithoutSpec::new());
  for key in [
    SeqKey::Len,
    SeqKey::IsEmpty,
    SeqKey::At,
    SeqKey::AtMut,
    SeqKey::Contains,
    SeqKey::Iter,
    SeqKey::IterMut,
  ] {
    items
      .families_mut()
      .seq_mut()
      .row_mut(key)
      .set_enabled(true);
  }

  let bag = StructModel::new(ident("Bag"), StructShape::Named)
    .with_vis(pub_vis())
    .with_generics(parse_quote!(<C>))
    .with_view_impl(ViewImpl::None)
    .with_fields(vec![items]);
  let text = golden("generic_sequence_with_stated_element", &bag);
  assert!(text.contains("C: ::vitrina::Sequence<Item = u8>"), "{text}");
  assert!(text.contains("pub fn push_item("), "{text}");
  assert!(text.contains("pub fn clear_items("), "{text}");
  assert!(text.contains("pub fn without_items("), "{text}");
}

#[test]
fn map_and_set_builders_drop_insert_result_with_let_underscore() {
  use vitrina_codegen::{MapShape, SetShape};

  let scores = named("scores", "BTreeMap<u8, u8>").with_shape(FieldShape::Map(
    MapShape::new().with_singular(ident("score")),
  ));
  let tags = named("tags", "BTreeSet<u8>")
    .with_shape(FieldShape::Set(SetShape::new().with_singular(ident("tag"))));
  let text = golden(
    "map_and_set_builders_unused_results",
    &model(vec![scores, tags]),
  );
  let compact: String = text.split_whitespace().collect();
  assert!(
    compact.contains("let_=<BTreeMap<u8,u8,>as::vitrina::Mapping>::insert(")
      || compact.contains("let_=<BTreeMap<u8,u8>as::vitrina::Mapping>::insert("),
    "{text}"
  );
  assert!(
    compact.contains("let_=<BTreeSet<u8,>as::vitrina::Set>::insert(")
      || compact.contains("let_=<BTreeSet<u8>as::vitrina::Set>::insert("),
    "{text}"
  );
}
