//! Each module `include!`s one golden next to tests that call what it defines.
//!
//! The files are what `tests/emit` compares the emitters' output with, so what is compiled here is
//! what the string goldens check. Nothing is imported: the emitted code names every path in full.
//! The unused code of a golden, the methods this module does not call, is not a failure.
#![allow(dead_code, unused_imports)]

// A path to the runtime that is not `::vitrina`, for the golden of `crate = …`.
pub use vitrina as runtime;

mod higher_ranked_callback_field {
  #![deny(unused_parens)]

  include!("higher_ranked_callback_field.rs");

  fn identity<T>(value: &T) -> &T {
    value
  }

  #[test]
  fn constructor_keeps_the_callback() {
    let slot = S::new(identity::<u32>);
    let value = 7;
    assert_eq!((slot.callback)(&value), &7);
  }
}

mod getter_trait_view_string {
  include!("getter_trait_view_string.rs");

  #[test]
  fn the_views_are_the_most_effective_ones() {
    let s = S {
      name: String::from("ab"),
      tags: vec![1, 2],
      id: 7,
    };
    let name: &str = s.name();
    let tags: &[u8] = s.tags();
    let id: u64 = s.id();
    assert_eq!((name, tags, id), ("ab", &[1u8, 2][..], 7));
  }
}

mod getter_const_view {
  include!("getter_const_view.rs");

  const fn name_len(s: &S) -> usize {
    s.name().len()
  }

  const fn tags_len(s: &S) -> usize {
    s.tags().len()
  }

  const fn nick_len(s: &S) -> usize {
    match s.nick() {
      Some(nick) => nick.len(),
      None => 0,
    }
  }

  const fn id_of(s: &S) -> u64 {
    s.id()
  }

  const fn mutable(s: &mut S) -> usize {
    *s.id_mut() = 9;
    if let Some(nick) = s.nick_mut() {
      return nick.len();
    }
    s.name_mut().len() + s.tags_mut().len()
  }

  #[test]
  fn the_getters_are_const() {
    let mut s = S {
      name: String::from("ab"),
      tags: vec![1, 2, 3],
      nick: Some(String::from("n")),
      id: 7,
    };
    assert_eq!(name_len(&s), 2);
    assert_eq!(tags_len(&s), 3);
    assert_eq!(nick_len(&s), 1);
    assert_eq!(id_of(&s), 7);
    assert_eq!(mutable(&mut s), 1);
    assert_eq!(id_of(&s), 9);
    s.nick = None;
    assert_eq!(nick_len(&s), 0);
    assert_eq!(mutable(&mut s), 5);
  }
}

mod getter_by_ref_by_copy_pinned {
  include!("getter_by_ref_by_copy_pinned.rs");

  const fn count_of(s: &S) -> u32 {
    s.count()
  }

  const fn data_len(s: &S) -> usize {
    s.data().len() + s.data_slice().len()
  }

  const fn label_bytes(s: &S) -> usize {
    s.label().len()
  }

  #[test]
  fn the_views_bypass_the_traits() {
    let s = S {
      count: 4,
      data: vec![1, 2],
      code: 3,
      label: String::from("abc"),
    };
    assert_eq!(count_of(&s), 4);
    assert_eq!(data_len(&s), 4);
    assert_eq!(s.code(), 3);
    assert_eq!(s.label(), "abc");
    assert_eq!(label_bytes(&s), 3);
    assert_eq!(s.label_len(), 3);
  }
}

mod mut_ref_ref_mut_into {
  include!("mut_ref_ref_mut_into.rs");

  #[test]
  fn the_four_roles_and_into() {
    let mut s = S {
      name: String::from("a"),
      tags: vec![1],
    };
    s.name_mut().make_ascii_uppercase();
    assert_eq!(s.name(), "A");
    let storage: &String = s.name_ref();
    assert_eq!(storage, "A");
    s.name_ref_mut().push('b');
    s.tags_mut()[0] = 5;
    s.tags_ref_mut().push(6);
    let tags: &Vec<u8> = s.tags_ref();
    assert_eq!(tags, &[5, 6]);
    let (name, tags) = (s.name().to_owned(), s.tags().to_vec());
    assert_eq!(name, "Ab");
    assert_eq!(s.into_tags(), tags);
    let s = S {
      name: name.clone(),
      tags: tags.clone(),
    };
    assert_eq!(s.into_name(), name);
  }
}

mod newtype_inner_names {
  include!("newtype_inner_names.rs");

  #[test]
  fn the_only_field_of_a_newtype_is_inner() {
    let mut s = S(vec![1, 2]);
    assert_eq!(s.inner(), &[1, 2]);
    s.inner_mut()[0] = 3;
    s.inner_ref_mut().push(4);
    assert_eq!(s.inner_ref(), &vec![3, 2, 4]);
    assert_eq!(s.into_inner(), vec![3, 2, 4]);
  }
}

mod generic_lifetimes_and_where_clauses {
  include!("generic_lifetimes_and_where_clauses.rs");

  // `r()` returns `&'a T`, the field's own lifetime: the result outlives the struct, which is
  // dropped at the end of the function.
  fn keep(value: &u32) -> &u32 {
    let s = S {
      r: value,
      v: vec![1u32],
    };
    s.r()
  }

  #[test]
  fn the_impl_carries_every_parameter_and_predicate() {
    assert_eq!(*keep(&5), 5);
    let mut s = S {
      r: &1u32,
      v: vec![1, 2],
    };
    assert_eq!(s.v(), &[1, 2]);
    s.v_mut()[1] = 3;
    assert_eq!(s.v(), &[1, 3]);
  }
}

mod cfg_on_field_propagates {
  include!("cfg_on_field_propagates.rs");

  #[test]
  fn a_gated_field_has_gated_methods() {
    let mut s = S { plain: 1, on: 2 };
    assert_eq!((s.plain(), s.on()), (1, 2));
    *s.on_mut() = 3;
    assert_eq!(s.on(), 3);
  }
}

mod field_docs_open_method_docs {
  include!("field_docs_open_method_docs.rs");

  #[test]
  fn the_methods_exist() {
    let s = S {
      name: String::from("n"),
      custom: 3,
    };
    assert_eq!((s.name(), s.custom()), ("n", 3));
  }
}

mod crate_path_is_used_everywhere {
  include!("crate_path_is_used_everywhere.rs");

  const fn tags_len(s: &S) -> usize {
    s.tags().len()
  }

  const fn nick_ref_is_some(s: &mut S) -> bool {
    s.nick_ref().is_some() && s.nick_ref_mut().is_some()
  }

  #[test]
  fn nothing_names_the_default_path() {
    let mut s = S {
      tags: vec![1],
      nick: Some(String::new()),
    };
    assert_eq!(tags_len(&s), 1);
    assert!(nick_ref_is_some(&mut s));
    assert_eq!(s.tags_mut(), &mut [1]);
    assert_eq!(s.nick(), Some(""));
  }
}

mod keyword_and_raw_field_names {
  include!("keyword_and_raw_field_names.rs");

  #[test]
  fn r_type_is_type_underscore() {
    let mut s = S { r#type: 1 };
    assert_eq!(s.type_(), 1);
    *s.type_mut() = 2;
    assert_eq!(s.into_type(), 2);
  }
}

mod rename_name_vis_attrs_and_bound_options {
  include!("rename_name_vis_attrs_and_bound_options.rs");

  #[test]
  fn the_options_are_copied_onto_the_methods() {
    let s = S { size: 5 };
    assert_eq!((s.size_bytes(), s.size_again()), (5, 5));
  }
}

mod tuple_struct_with_several_fields_takes_renames {
  include!("tuple_struct_with_several_fields_takes_renames.rs");

  #[test]
  fn each_field_is_named_by_its_rename() {
    let s = S(1, String::from("r"));
    assert_eq!((s.left(), s.right()), (1, "r"));
  }
}

mod view_roles_apply_to_all_four_shapes {
  include!("view_roles_apply_to_all_four_shapes.rs");

  const fn references(s: &mut S) -> usize {
    s.by_ref_ref().len() + s.by_ref().len() + s.by_ref_mut().len() + s.by_ref_ref_mut().len()
  }

  const fn copies(s: &mut S) -> u32 {
    *s.by_copy_mut() += 1;
    s.by_copy() + s.by_copy_ref()
  }

  const fn options(s: &mut S) -> bool {
    s.by_as_ref().is_some()
      && s.by_as_ref_ref().is_some()
      && s.by_as_ref_mut().is_some()
      && s.by_as_ref_ref_mut().is_some()
  }

  #[test]
  fn by_ref_by_copy_and_as_ref_reach_every_role() {
    let mut s = S {
      by_ref: vec![1, 2],
      by_copy: 1,
      by_as_ref: Some(String::new()),
    };
    assert_eq!(references(&mut s), 8);
    assert_eq!(copies(&mut s), 4);
    assert!(options(&mut s));
    s.by_as_ref = None;
    assert!(!options(&mut s));
  }
}

mod trait_as_states_the_return_type {
  include!("trait_as_states_the_return_type.rs");

  const fn tags(s: &S) -> &[u8] {
    s.tags()
  }

  #[test]
  fn the_stated_type_is_the_traits() {
    let mut s = S {
      name: String::from("n"),
      tags: vec![1],
    };
    let name: &str = s.name();
    assert_eq!(name, "n");
    let name_mut: &mut str = s.name_mut();
    name_mut.make_ascii_uppercase();
    assert_eq!(s.name(), "N");
    assert_eq!(tags(&s), &[1]);
  }
}

mod option_const_refs {
  // A foreign type: no vitrina impl, so only the storage roles can reach it.
  pub struct Foreign(pub u32);

  include!("option_const_refs.rs");

  const fn foreign_is_some(s: &S) -> bool {
    s.foreign_ref().is_some()
  }

  const fn foreign_value(s: &mut S) -> u32 {
    match s.foreign_ref_mut() {
      Some(foreign) => {
        foreign.0 += 1;
        foreign.0
      }
      None => 0,
    }
  }

  const fn nick_len(s: &S) -> usize {
    let a = match s.nick_ref() {
      Some(nick) => nick.as_str().len(),
      None => 0,
    };
    let c = match s.nick() {
      Some(nick) => nick.len(),
      None => 0,
    };
    a + c
  }

  #[test]
  fn the_storage_roles_are_const_for_every_inner_type() {
    let mut s = S {
      nick: Some(String::from("ab")),
      stated: Some(String::from("c")),
      foreign: Some(Foreign(1)),
      plain: None,
    };
    assert!(foreign_is_some(&s));
    assert_eq!(foreign_value(&mut s), 2);
    assert_eq!(nick_len(&s), 4);
    let stated: Option<&String> = s.stated_ref();
    assert_eq!(stated.map(String::as_str), Some("c"));
    let plain: Option<&String> = s.plain_ref();
    assert!(plain.is_none() && s.plain().is_none() && s.plain_ref_mut().is_none());
    s.foreign = None;
    assert!(!foreign_is_some(&s));
  }
}

mod pinned_inside_option {
  // An in-scope constant of the same name must not capture the Option match binding.
  #[allow(non_upper_case_globals, dead_code)]
  const __vitrina_inner: &str = "wrong";

  include!("pinned_inside_option.rs");

  const fn label_len(s: &mut S) -> usize {
    let a = match s.label() {
      Some(label) => label.len(),
      None => 0,
    };
    let b = match s.label_mut() {
      Some(label) => label.len(),
      None => 0,
    };
    a + b
  }

  #[test]
  fn a_pin_is_lifted_over_the_option_in_a_const_fn() {
    let mut s = S {
      label: Some(String::from("abc")),
    };
    assert_eq!(label_len(&mut s), 6);
    s.label = None;
    assert_eq!(label_len(&mut s), 0);
  }
}

mod const_on_a_generic_container_field {
  include!("const_on_a_generic_container_field.rs");

  const fn tags_len<T>(s: &S<'_, T>) -> usize {
    s.tags().len()
  }

  const fn boxed_is_some<T>(s: &S<'_, T>) -> bool {
    s.boxed().is_some()
  }

  const fn nested_len<T>(s: &mut S<'_, T>) -> usize {
    match s.nested_mut() {
      Some(nested) => nested.len(),
      None => 0,
    }
  }

  #[test]
  fn a_const_getter_on_a_container_of_t_has_no_clause() {
    let value = 3u32;
    let mut s = S {
      tags: vec![1u32, 2],
      borrowed: &value,
      boxed: Some(Box::new(4)),
      nested: Some(vec![5]),
    };
    assert_eq!(tags_len(&s), 2);
    assert!(boxed_is_some(&s));
    assert_eq!(nested_len(&mut s), 1);
    assert_eq!(*s.borrowed(), 3);
    assert_eq!(s.boxed().copied(), Some(4));
  }
}

mod a_hostile_scope_cannot_change_what_the_code_means {
  // The names the generated code uses are shadowed, and a trait that every type implements has the
  // viewers' method names and the names of the calls the code makes. The test sits outside, so
  // that only the generated code is read in the hostile scope.
  mod scope {
    #![allow(non_camel_case_types, non_snake_case)]

    pub trait Lens: Sized {
      fn view<A>(self, _value: A) -> u8 {
        0
      }
      fn view_ref<A>(self, _value: A) -> u8 {
        0
      }
      fn view_mut<A>(self, _value: A) -> u8 {
        0
      }
      fn view_ref_mut<A>(self, _value: A) -> u8 {
        0
      }
      fn into(self) -> u8 {
        0
      }
      fn take(self) -> u8 {
        0
      }
      fn default() -> u8 {
        0
      }
      // The names the generated code calls by path; by value on purpose, since a by-value method
      // is what method syntax would pick first.
      #[allow(clippy::wrong_self_convention)]
      fn as_ref(self) -> u8 {
        0
      }
      #[allow(clippy::wrong_self_convention)]
      fn as_mut(self) -> u8 {
        0
      }
    }

    impl<T> Lens for T {}

    pub type Option = ();
    pub type Result = ();
    pub type String = ();
    pub type Vec = ();
    pub struct Some;
    pub struct None;
    pub struct Ok;
    pub struct Err;
    pub trait Default {}
    pub trait Into {}
    pub trait FnOnce {}

    include!("a_hostile_scope_cannot_change_what_the_code_means.rs");

    pub const fn name_len(s: &S) -> usize {
      s.name().len() + s.tags().len() + s.id() as usize
    }

    pub const fn nick_len(s: &mut S) -> usize {
      match s.nick() {
        ::core::option::Option::Some(nick) => nick.len(),
        ::core::option::Option::None => 0,
      }
    }

    pub fn make() -> S {
      S {
        name: ::std::string::String::from("ab"),
        tags: ::std::vec![1, 2, 3],
        nick: ::core::option::Option::Some(::std::string::String::from("n")),
        id: 4,
      }
    }

    pub fn edit(s: &mut S) -> ::std::string::String {
      s.name_ref_mut().push('c');
      ::std::assert_eq!(s.tags_mut().len(), 3);
      ::std::assert_eq!(s.name_ref(), "abc");
      s.name().to_owned()
    }
  }

  #[test]
  fn the_getters_mean_what_they_say() {
    let mut s = scope::make();
    assert_eq!(scope::name_len(&s), 9);
    assert_eq!(scope::nick_len(&mut s), 1);
    assert_eq!(scope::edit(&mut s), "abc");
    assert_eq!(s.into_name(), "abc");
  }
}

mod an_option_box_of_self_has_a_const_view {
  include!("an_option_box_of_self_has_a_const_view.rs");

  const fn depth(node: &S) -> usize {
    match node.child() {
      Some(child) => 1 + depth(child),
      None => 0,
    }
  }

  #[test]
  fn a_recursive_node_is_walked_in_a_const_fn() {
    let mut node = S {
      child: Some(Box::new(S {
        child: Some(Box::new(S {
          child: None,
          value: 3,
        })),
        value: 2,
      })),
      value: 1,
    };
    assert_eq!(depth(&node), 2);
    assert_eq!(node.value(), 1);
    if let Some(child) = node.child_mut() {
      *child.value_mut() = 9;
    }
    assert_eq!(node.child().map(|child| child.value()), Some(9));
  }
}

mod a_type_with_drop_has_its_getters {
  include!("a_type_with_drop_has_its_getters.rs");

  impl Drop for S {
    fn drop(&mut self) {}
  }

  #[test]
  fn the_getters_borrow_and_never_move() {
    let mut s = S {
      name: String::from("n"),
      id: 1,
    };
    s.name_mut().make_ascii_uppercase();
    *s.id_ref_mut() += 1;
    assert_eq!((s.name(), s.name_ref().len(), s.id_ref()), ("N", 1, &2));
  }
}

mod a_deprecated_field_gives_deprecated_methods {
  #![deny(deprecated, warnings)]

  include!("a_deprecated_field_gives_deprecated_methods.rs");

  // The methods carry the field's deprecation, so a caller is told; the bodies read the field
  // under `allow`, so the definition is clean under `deny(warnings)`.
  #[test]
  #[allow(deprecated)]
  fn the_definition_is_clean() {
    let s = S { old: 1, current: 2 };
    let old = s.old();
    assert_eq!((old, s.current()), (1, 2));
  }
}

mod raw_builtin_attributes_are_recognised {
  #![deny(deprecated, warnings)]

  include!("raw_builtin_attributes_are_recognised.rs");

  // `r#deprecated` deprecates the getter and allows its body, and `r#cfg` removes the field and its
  // getter together.
  #[test]
  #[allow(deprecated)]
  fn raw_builtins_mean_what_rustc_reads() {
    let s = S { old: 1, current: 2 };
    assert_eq!((s.old(), s.current()), (1, 2));
  }
}

#[forbid(single_use_lifetimes)]
mod a_borrowed_field_outlives_the_struct {
  include!("a_borrowed_field_outlives_the_struct.rs");

  fn keep(text: &str) -> &str {
    let s = S { src: text };
    s.src()
  }

  #[test]
  fn the_view_is_the_fields_own_lifetime() {
    assert_eq!(keep("q"), "q");
  }
}

#[forbid(single_use_lifetimes)]
mod a_getter_requires_viewable_for_a_lifetime_only_field {
  pub struct Label<'a>(&'a str);

  // The view exists for the `'static` label only.
  impl ::vitrina::Viewable for Label<'static> {
    type View<'v>
      = &'v str
    where
      Self: 'v;
    type Ref<'v>
      = &'v Self
    where
      Self: 'v;

    fn view(&self) -> Self::View<'_> {
      self.0
    }

    fn view_ref(&self) -> Self::Ref<'_> {
      self
    }
  }

  include!("a_getter_requires_viewable_for_a_lifetime_only_field.rs");

  #[test]
  fn the_getter_is_there_for_the_lifetime_with_a_view() {
    let s = S {
      label: Label("static"),
    };
    assert_eq!(s.label(), "static");
  }
}

mod emit_item_keeps_fields_private_and_attrs {
  include!("emit_item_keeps_fields_private_and_attrs.rs");

  #[test]
  fn the_item_is_written_with_its_derives() {
    let s = S {
      name: String::from("n"),
      id: 1,
    };
    assert_eq!(format!("{s:?}"), "S { name: \"n\", id: 1 }");
    assert_eq!(s.clone().name(), "n");
  }
}

mod derived_type_views_as_ref_self {
  include!("derived_type_views_as_ref_self.rs");
  include!("derived_type_views_as_ref_self_in_a_field.rs");

  #[test]
  fn an_option_of_the_type_has_a_const_view() {
    let holder = Holder {
      one: Some(S { id: 7 }),
      many: vec![S { id: 1 }, S { id: 2 }],
    };
    const fn one(holder: &Holder) -> Option<&S> {
      holder.one()
    }
    assert_eq!(one(&holder).map(|s| s.id), Some(7));
    assert_eq!(holder.many()[1].id, 2);
  }
}

mod view_copy_is_a_copy_through_copy_viewer {
  include!("view_copy_is_a_copy_through_copy_viewer.rs");
  include!("view_copy_is_a_copy_through_copy_viewer_in_a_field.rs");

  const fn length(trip: &Trip) -> u32 {
    trip.length().0
  }

  #[test]
  fn a_copy_type_is_viewed_by_value() {
    let trip = Trip {
      length: Meters(3),
      reach: Some(Meters(4)),
    };
    assert_eq!(length(&trip), 3);
    let reach: Option<Meters> = trip.reach();
    assert_eq!(reach.map(|meters| meters.0), Some(4));
  }
}

mod view_none_writes_no_view_impl {
  include!("view_none_writes_no_view_impl.rs");

  #[test]
  fn the_item_is_written_alone() {
    assert_eq!(S { id: 1 }.id, 1);
  }
}

#[forbid(single_use_lifetimes)]
mod the_view_impls_carry_the_generics_and_a_fresh_lifetime {
  include!("the_view_impls_carry_the_generics_and_a_fresh_lifetime.rs");

  fn views<'a, 'b, T: Clone + ::core::fmt::Debug>(s: &'b S<'a, T>) -> &'b S<'a, T> {
    <S<'a, T> as ::vitrina::Viewable>::view(s)
  }

  #[test]
  fn the_associated_types_do_not_shadow_the_items_lifetime() {
    let s = S { r: &1u8 };
    assert_eq!(*views(&s).r, 1);
  }
}

mod an_enum_gets_the_same_view_impls {
  include!("an_enum_gets_the_same_view_impls.rs");

  const fn check_predicates() -> bool {
    Shape::Dot.is_dot() && !Shape::Dot.is_line() && Shape::Line(3).is_line()
  }

  const _: () = assert!(check_predicates());

  #[test]
  fn an_enum_is_viewed_as_a_reference_to_itself() {
    let shape = Shape::Line(3);
    assert!(shape.is_line());
    assert!(!shape.is_dot());
    let viewed: &Shape = ::vitrina::Viewable::view(&shape);
    assert!(matches!(viewed, Shape::Line(3)));
    const fn option(shape: &Option<Shape>) -> Option<&Shape> {
      <<Option<Shape> as ::vitrina::ConstViewable>::Viewer>::view(
        &<Option<Shape> as ::vitrina::ConstViewable>::VIEWER,
        shape,
      )
    }
    assert!(option(&Some(Shape::Dot)).is_some());
  }
}

mod set_with_plain {
  include!("set_with_plain.rs");

  const fn set_port_const(s: &mut S, port: u16) -> u16 {
    s.set_port(port);
    s.port
  }

  const fn with_port_const(s: S, port: u16) -> S {
    s.with_port(port)
  }

  #[test]
  fn plain_setters_and_builders_chain() {
    let mut s = S {
      port: 80,
      name: String::from("a"),
    };
    assert_eq!(set_port_const(&mut s, 8080), 8080);
    s.set_port_plus(9000).set_name(String::from("b"));
    assert_eq!((s.port(), s.name()), (9000, "b"));
    let s = with_port_const(s, 443).named(String::from("c"));
    assert_eq!((s.port(), s.name()), (443, "c"));
  }
}

mod option_set_takes_inner {
  #[derive(Debug, PartialEq, Eq)]
  pub struct NickError;

  fn parse_nick(s: &str) -> Result<String, NickError> {
    if s.is_empty() {
      Err(NickError)
    } else {
      Ok(s.to_owned())
    }
  }

  include!("option_set_takes_inner.rs");

  const fn set_port_const<T>(s: &mut S<T>, port: u16) {
    s.set_port(port);
  }

  #[test]
  fn option_set_and_with_wrap_inner_values() {
    let mut s = S {
      item: None,
      nick: None,
      port: None,
    };
    s.set_item(7u32).set_nick("alice");
    set_port_const(&mut s, 80);
    assert_eq!(s.item, Some(7));
    assert_eq!(s.nick.as_deref(), Some("alice"));
    assert_eq!(s.port, Some(80));

    let s = s.with_item(9).with_nick("bob").unwrap();
    assert_eq!(s.item, Some(9));
    assert_eq!(s.nick.as_deref(), Some("bob"));
    assert_eq!(s.with_nick("").err(), Some(NickError));
  }
}

mod maybe_set_with_take_without {
  include!("maybe_set_with_take_without.rs");

  const fn edit_timeout<T>(s: &mut S<T>) {
    s.maybe_set_timeout(Some(42)).clear_timeout();
  }

  const fn build_timeout<T>(s: S<T>) -> S<T> {
    s.maybe_with_timeout(Some(9)).without_timeout()
  }

  #[test]
  fn option_and_generic_mutators_work() {
    let mut s = S {
      timeout: None,
      value: String::from("hi"),
    };
    edit_timeout(&mut s);
    assert_eq!(s.timeout, None);
    s.maybe_set_timeout(Some(5))
      .update_timeout(|t| *t = Some(6));
    assert_eq!(s.take_timeout(), Some(6));
    assert_eq!(s.timeout, None);

    s.update_value(|v| v.push('!'));
    assert_eq!(s.take_value(), "hi!");
    assert_eq!(s.value, "");
    s.value = String::from("x");
    s.clear_value();
    assert_eq!(s.value, "");

    let s = build_timeout(s).without_value();
    assert_eq!(s.timeout, None);
    assert_eq!(s.value, "");
  }
}

mod bool_toggle_set_if_with_if_clear {
  #[allow(non_upper_case_globals, dead_code)]
  const value: bool = true;

  include!("bool_toggle_set_if_with_if_clear.rs");

  const fn flip_const() -> bool {
    let mut s = S { tls: false };
    s.toggle_tls().set_tls_if(false);
    let s = s.with_tls_if(true);
    s.tls
  }

  const _: () = assert!(flip_const());

  #[test]
  fn bool_mutators_toggle_and_set_conditionally() {
    let mut s = S { tls: false };
    s.set_tls_if(false);
    assert!(!s.tls);
    s.set_tls_if(true);
    assert!(s.tls);
    s.toggle_tls();
    assert!(!s.tls);
    let mut s = s.with_tls_if(true);
    assert!(s.tls);
    s.clear_tls();
    assert!(!s.tls);
    let s = s.with_tls_if(true).without_tls();
    assert!(!s.tls);
  }
}

#[allow(clippy::type_complexity)]
mod into_try_into_fn_try {
  #[derive(Debug, PartialEq, Eq)]
  pub struct PortError;

  impl From<core::num::TryFromIntError> for PortError {
    fn from(_: core::num::TryFromIntError) -> Self {
      Self
    }
  }

  fn parse_port(s: &str) -> Result<u16, PortError> {
    s.parse::<u16>().map_err(|_| PortError)
  }

  const fn check_port(port: u16) -> Result<u16, PortError> {
    match port {
      0 => Err(PortError),
      _ => Ok(port),
    }
  }

  const fn double_port(port: u16) -> u16 {
    port.saturating_mul(2)
  }

  #[allow(non_upper_case_globals, dead_code)]
  const err: PortError = PortError;

  include!("into_try_into_fn_try.rs");

  const fn set_const(s: &mut S, port: u16) -> Result<u16, PortError> {
    match s.set_port_const(port) {
      Ok(s) => Ok(s.port),
      Err(e) => Err(e),
    }
  }

  const fn doubled_const(s: S, port: u16) -> S {
    s.with_port_doubled(port)
  }

  #[test]
  fn conversions_convert_and_report_errors() {
    let mut s = S {
      port: 1,
      name: String::new(),
    };
    assert!(s.set_port(80u32).is_ok());
    assert_eq!(s.port, 80);
    assert!(s.set_port(u32::MAX).is_err());

    let set = S::set_port_mapped::<u32>;
    set(&mut s, 443).unwrap();
    set(&mut s, 444).unwrap();
    let set: fn(&mut S, u32) -> Result<&mut S, PortError> = S::set_port_mapped::<u32>;
    set(&mut s, 445).unwrap();
    assert_eq!(s.port, 445);
    assert_eq!(s.set_port_mapped(u32::MAX).err(), Some(PortError));

    assert!(s.set_port_str("8080").is_ok());
    assert_eq!(s.port, 8080);
    assert_eq!(s.set_port_str("nope").err(), Some(PortError));

    assert_eq!(set_const(&mut s, 90), Ok(90));
    assert_eq!(set_const(&mut s, 0), Err(PortError));

    s.set_name("alpha");
    assert_eq!(s.name, "alpha");

    let s = s.with_port(22u32).unwrap().with_port_str("23").unwrap();
    let s = doubled_const(s, 50).with_name("beta");
    assert_eq!((s.port, s.name.as_str()), (100, "beta"));
  }
}

mod vec_table_and_singular {
  pub struct Opaque(pub u8);

  include!("vec_table_and_singular.rs");

  #[test]
  fn vec_table_rows_and_non_partial_eq_elements_work() {
    let mut s = S {
      items: Vec::new(),
      tags: Vec::new(),
      nodes: Vec::new(),
    };
    s.items_push(1).items_extend([2, 3]).items_insert(1, 9);
    assert_eq!(s.items_remove(1), 9);
    assert_eq!(s.items_pop(), Some(3));
    s.items_retain(|x| *x > 1).items_truncate(1);
    assert_eq!(s.take_items(), vec![2]);
    let mut s = s.with_items(vec![4, 5]);
    s.clear_items();
    assert!(s.items.is_empty());

    assert!(s.tags_is_empty());
    s.add_tag(String::from("a"))
      .tags_extend([String::from("b")])
      .insert_tag(1, String::from("m"));
    assert_eq!(s.tags_len(), 3);
    assert_eq!(s.tag_at(1).map(String::as_str), Some("m"));
    if let Some(tag) = s.tag_at_mut(1) {
      tag.push('!');
    }
    assert!(s.contains_tag(&String::from("m!")));
    assert_eq!(s.tags_iter().count(), 3);
    for tag in s.tags_iter_mut() {
      tag.make_ascii_uppercase();
    }
    assert_eq!(s.remove_tag(1), "M!");
    assert_eq!(s.pop_tag().as_deref(), Some("B"));
    s.tags_retain(|t| t == "A").tags_truncate(1);
    assert_eq!(s.take_tags(), vec![String::from("A")]);

    let mut s = s.with_tag(String::from("z")).with_node(Opaque(1));
    s.push_node(Opaque(2))
      .nodes_extend([Opaque(3)])
      .insert_node(0, Opaque(0));
    assert_eq!(s.remove_node(0).0, 0);
    assert_eq!(s.pop_node().map(|n| n.0), Some(3));
    s.nodes_retain(|n| n.0 >= 1).nodes_truncate(2);
    assert_eq!(s.take_nodes().len(), 2);
  }
}

mod mutators_hostile_scope {
  mod scope {
    #![allow(non_camel_case_types, non_snake_case)]

    pub trait Lens: Sized {
      fn into(self) -> u8 {
        0
      }
      fn try_into(self) -> u8 {
        0
      }
      fn take(self) -> u8 {
        0
      }
      fn default() -> u8 {
        0
      }
      fn push<A>(self, _: A) -> u8 {
        0
      }
      fn extend_from<A>(self, _: A) -> u8 {
        0
      }
      fn insert<A>(self, _: usize, _: A) -> u8 {
        0
      }
      fn remove(self, _: usize) -> u8 {
        0
      }
      fn pop(self) -> u8 {
        0
      }
      fn retain<A>(self, _: A) -> u8 {
        0
      }
      fn truncate(self, _: usize) -> u8 {
        0
      }
      fn contains<A>(self, _: &A) -> u8 {
        0
      }
      fn iter(self) -> u8 {
        0
      }
      fn len(self) -> u8 {
        0
      }
      fn get(self, _: usize) -> u8 {
        0
      }
      #[allow(clippy::wrong_self_convention)]
      fn as_slice(self) -> u8 {
        0
      }
      #[allow(clippy::wrong_self_convention)]
      fn as_mut_slice(self) -> u8 {
        0
      }
    }

    impl<T> Lens for T {}

    pub type Option = ();
    pub type Result = ();
    pub type String = ();
    pub type Vec = ();
    pub struct Some;
    pub struct None;
    pub struct Ok;
    pub struct Err;
    pub trait Default {}
    pub trait Into {}
    pub trait TryInto {}
    pub trait IntoIterator {}
    pub trait FnOnce {}
    pub trait FnMut {}
    pub trait PartialEq {}

    include!("mutators_hostile_scope.rs");

    pub fn exercise() {
      let mut s = S {
        name: ::std::string::String::new(),
        port: 0,
        nick: ::core::option::Option::None,
        flag: false,
        items: ::std::vec::Vec::new(),
      };
      s.set_name("hi").update_name(|n| n.push('!'));
      ::std::assert_eq!(s.take_name(), "hi!");
      s.set_name("x").clear_name();
      ::std::assert!(s.set_port(80u32).is_ok());
      s.set_nick(::std::string::String::from("n"))
        .maybe_set_nick(::core::option::Option::None)
        .clear_nick();
      s.toggle_flag().set_flag_if(true);
      ::std::assert!(s.flag);
      s.push_item(1).items_extend([2, 3]).insert_item(0, 0);
      ::std::assert_eq!(s.items_len(), 4);
      ::std::assert_eq!(s.item_at(2), ::core::option::Option::Some(&2));
      ::std::assert!(s.contains_item(&2));
      ::std::assert_eq!(s.items_iter().count(), 4);
      ::std::assert_eq!(s.remove_item(0), 0);
      ::std::assert_eq!(s.pop_item(), ::core::option::Option::Some(3));
      s.items_retain(|x| *x == 2).items_truncate(1);
      ::std::assert_eq!(s.take_items(), ::std::vec![2]);
      let s = s.with_name("end").with_item(9);
      ::std::assert_eq!(s.name, "end");
      ::std::assert_eq!(s.items, ::std::vec![9]);
    }
  }

  #[test]
  fn the_mutators_mean_what_they_say() {
    scope::exercise();
  }
}

mod pool_example_from_spec {
  #[derive(Debug, Default, PartialEq, Eq)]
  pub struct Name(pub String);

  #[derive(Debug, PartialEq, Eq)]
  pub struct Item(pub u8);

  #[derive(Debug, PartialEq, Eq)]
  pub struct ConfigError;

  fn parse_name(s: &str) -> Result<Name, ConfigError> {
    if s.is_empty() {
      Err(ConfigError)
    } else {
      Ok(Name(s.to_owned()))
    }
  }

  include!("pool_example_from_spec.rs");

  const fn make_const_pool() -> Pool {
    Pool::new(Name(String::new()), 5)
  }

  #[test]
  fn spec_pool_constructors_and_default_match() {
    let p = make_const_pool();
    assert_eq!((p.size, p.retries, p.items.len()), (8, 5, 0));

    let p = Pool::with_capacity(Name(String::from("main")), 2, 16);
    assert_eq!((p.name.0.as_str(), p.size, p.retries), ("main", 8, 2));
    assert!(p.items.capacity() >= 16);

    let p = Pool::try_new("db", 4).unwrap();
    assert_eq!((p.name.0.as_str(), p.size, p.retries), ("db", 8, 4));
    assert_eq!(Pool::try_new("", 1).err(), Some(ConfigError));

    let d = Pool::default();
    assert_eq!((d.name.0.as_str(), d.size, d.retries), ("", 8, 3));
  }
}

mod ctor_selector_overrides_general_role {
  include!("ctor_selector_overrides_general_role.rs");

  #[test]
  fn specific_ctor_role_replaces_general_init() {
    let a = S::new(Some(10));
    assert_eq!((a.label.as_str(), a.timeout), ("default", Some(10)));
    let b = S::from_parts("custom", None);
    assert_eq!((b.label.as_str(), b.timeout), ("custom", None));
  }
}

mod try_new_uses_question_mark_and_from {
  #[derive(Debug, PartialEq, Eq)]
  pub struct PortErr;

  #[derive(Debug, PartialEq, Eq)]
  pub struct HostErr;

  #[derive(Debug, PartialEq, Eq)]
  pub enum ConfigError {
    Port,
    Host,
  }

  impl From<PortErr> for ConfigError {
    fn from(_: PortErr) -> Self {
      Self::Port
    }
  }

  impl From<HostErr> for ConfigError {
    fn from(_: HostErr) -> Self {
      Self::Host
    }
  }

  fn parse_port(s: &str) -> Result<u16, PortErr> {
    s.parse::<u16>().map_err(|_| PortErr)
  }

  fn check_host(s: &str) -> Result<String, HostErr> {
    if s.is_empty() {
      Err(HostErr)
    } else {
      Ok(s.to_owned())
    }
  }

  include!("try_new_uses_question_mark_and_from.rs");

  #[test]
  fn try_new_converts_distinct_errors_via_from() {
    let s = S::try_new("80", "example.com").unwrap();
    assert_eq!((s.port, s.host.as_str()), (80, "example.com"));
    assert_eq!(
      S::try_new("bad", "example.com").err(),
      Some(ConfigError::Port)
    );
    assert_eq!(S::try_new("80", "").err(), Some(ConfigError::Host));
  }
}

mod const_try_new_uses_match {
  #[derive(Debug, PartialEq, Eq)]
  pub struct PortError;

  const fn validate_port(port: u16) -> Result<u16, PortError> {
    match port {
      0 => Err(PortError),
      _ => Ok(port),
    }
  }

  #[allow(non_upper_case_globals, dead_code)]
  const value: u16 = 0;
  #[allow(non_upper_case_globals, dead_code)]
  const err: PortError = PortError;

  include!("const_try_new_uses_match.rs");

  const fn check_const() -> bool {
    let ok_sum = match S::try_new(80) {
      Ok(s) => s.port as u32 + s.limit,
      Err(_) => 0,
    };
    ok_sum == 96 && S::try_new(0).is_err()
  }

  const _: () = assert!(check_const());

  #[test]
  fn const_try_new_evaluates_in_const_and_runtime() {
    let s = S::try_new(443).unwrap();
    assert_eq!((s.port, s.limit), (443, 16));
    assert_eq!(S::try_new(0).err(), Some(PortError));
  }
}

mod default_delegates_to_zero_param_new {
  include!("default_delegates_to_zero_param_new.rs");

  const NEW_COUNT: usize = S::new().count;
  const _: () = assert!(NEW_COUNT == 4);

  #[test]
  fn default_delegates_to_new() {
    assert_eq!(S::default().count, 4);
  }
}

mod default_fields_when_new_has_params {
  include!("default_fields_when_new_has_params.rs");

  #[test]
  fn default_builds_field_by_field_with_bounds() {
    let a = S::new(7u32);
    assert_eq!((a.item, a.count), (7, 1));
    let b = S::<u32>::default();
    assert_eq!((b.item, b.count), (0, 1));
  }
}

mod default_auto_delegates_whatever_new_initialises {
  include!("default_auto_delegates_whatever_new_initialises.rs");

  #[test]
  fn default_is_new() {
    assert_eq!(S::new().size, 16);
    assert_eq!(S::default().size, 16);
  }
}

mod cfg_field_param_carries_cfg {
  include!("cfg_field_param_carries_cfg.rs");

  #[test]
  fn cfg_propagates_to_ctor_and_default() {
    let s = S::new(1, 2);
    assert_eq!((s.plain, s.on), (1, 2));
    let d = S::default();
    assert_eq!((d.plain, d.on), (0, 0));
  }
}

mod every_variant_shape_takes_the_predicates {
  include!("every_variant_shape_takes_the_predicates.rs");

  #[test]
  fn each_shape_is_told_apart() {
    let shapes = [Shape::Dot, Shape::Pair(1, 2), Shape::Rect { w: 3, h: 4 }];
    assert_eq!(shapes.iter().filter(|shape| shape.is_dot()).count(), 1);
    assert!(shapes[1].is_pair() && !shapes[1].is_rect());
    assert!(shapes[2].is_rect() && !shapes[2].is_dot());
    if let Shape::Pair(a, b) = &shapes[1] {
      assert_eq!(u16::from(*a) + *b, 3);
    }
    if let Shape::Rect { w, h } = &shapes[2] {
      assert_eq!(w + h, 7);
    }
  }
}

mod unit_variant_only_is {
  include!("unit_variant_only_is.rs");

  const _: () = {
    assert!(State::Idle.is_idle());
    assert!(State::HTTPReady.is_http_ready());
    assert!(State::Done.is_finished());
    assert!(!State::Done.is_idle());
  };

  #[test]
  fn unit_predicates_work() {
    assert!(State::Idle.is_idle());
    assert!(State::HTTPReady.is_http_ready());
    assert!(State::Done.is_finished());
  }
}

#[forbid(unreachable_patterns)]
mod newtype_variant_all_six {
  #[allow(non_upper_case_globals, dead_code)]
  const value: i64 = -1;
  #[allow(non_upper_case_globals, dead_code)]
  const other: Value = Value::Empty;

  include!("newtype_variant_all_six.rs");

  const _: () = {
    assert!(Value::Empty.is_empty());
    assert!(Value::Int(7).unwrap_int() == 7);
    assert!(*Value::Int(7).unwrap_int_ref() == 7);
    assert!(matches!(Value::Int(7).try_unwrap_int(), Ok(7)));
    assert!(Value::Empty.try_unwrap_int().is_err());
    assert!(Value::Pair((1, 2)).unwrap_pair().1 == 2);
  };

  #[test]
  fn unwrap_and_try_unwrap_families_work() {
    let mut v = Value::Int(5);
    *v.unwrap_int_mut() = 9;
    assert_eq!(v.try_unwrap_int_ref().copied().ok(), Some(9));
    *v.try_unwrap_int_mut().ok().unwrap() = 11;
    assert_eq!(v.unwrap_int(), 11);

    let mut p = Value::Pair((3, 4));
    assert_eq!(p.unwrap_pair_ref(), &(3, 4));
    p.unwrap_pair_mut().0 = 8;
    assert_eq!(p.try_unwrap_pair_ref().ok(), Some(&(8, 4)));
    p.try_unwrap_pair_mut().ok().unwrap().1 = 9;
    assert_eq!(p.try_unwrap_pair().ok(), Some((8, 9)));
  }

  #[test]
  #[should_panic(expected = "unexpected variant `Empty`")]
  fn unwrap_panics_with_found_variant_name() {
    let _ = Value::Empty.unwrap_int();
  }
}

mod try_unwrap_ref_returns_result {
  include!("try_unwrap_ref_returns_result.rs");

  const fn has_payload_ref(m: &Msg) -> bool {
    m.payload_ref().is_ok()
  }

  const fn has_payload_mut(m: &mut Msg) -> bool {
    m.payload_mut().is_ok()
  }

  #[test]
  fn try_unwrap_works_without_panic_helper() {
    let mut msg = Msg::Text(String::from("hi"));
    assert!(has_payload_ref(&msg));
    assert!(has_payload_mut(&mut msg));
    msg.payload_mut().ok().unwrap().push('!');
    assert_eq!(msg.payload().ok().as_deref(), Some("hi!"));
    assert!(matches!(Msg::Ping.payload(), Err(Msg::Ping)));
  }
}

mod enum_string_forms_strict {
  include!("enum_string_forms_strict.rs");

  static MEMBER: Result<Role, ParseRoleError<'static>> = Role::try_from_str("MEMBER");
  static ALIAS: Result<Role, ParseRoleError<'static>> = Role::try_from_str("user");
  static USER_POST: Result<Role, ParseRoleError<'static>> = Role::try_from_str("USER_POST");
  static ADMIN: Result<Role, ParseRoleError<'static>> = Role::try_from_str("SUPER");
  static BAD: Result<Role, ParseRoleError<'static>> = Role::try_from_str("nope");

  const _: () = {
    assert!(matches!(&MEMBER, Ok(Role::Member)));
    assert!(matches!(&ALIAS, Ok(Role::Member)));
    assert!(matches!(&USER_POST, Ok(Role::UserPost)));
    assert!(matches!(&ADMIN, Ok(Role::Admin)));
    match &BAD {
      Ok(_) => panic!("expected Err"),
      Err(err) => assert!(err.input().len() == 4),
    }
  };

  #[test]
  fn strict_string_forms_and_error_traits_work() {
    assert_eq!(Role::Member.as_str(), "MEMBER");
    assert_eq!(Role::UserPost.as_str(), "USER_POST");
    assert_eq!(Role::Admin.as_str(), "SUPER");
    assert_eq!(format!("{}", Role::UserPost), "USER_POST");

    assert_eq!("MEMBER".parse::<Role>(), Ok(Role::Member));
    assert_eq!("user".parse::<Role>(), Ok(Role::Member));
    assert_eq!(Role::try_from("SUPER"), Ok(Role::Admin));

    let err = Role::try_from_str("nope").unwrap_err();
    assert_eq!(err.input(), "nope");
    let cloned = err.clone();
    assert_eq!(cloned, err);
    assert_eq!(format!("{err:?}"), "ParseRoleError(\"nope\")");
    assert_eq!(
      format!("{err}"),
      "invalid Role \"nope\": expected one of MEMBER, USER_POST, SUPER"
    );
    let _: &dyn core::error::Error = &err;
    let owned: ParseRoleError<'static> = err.into_owned();
    assert_eq!(owned.input(), "nope");
  }
}

mod enum_string_forms_ignore_case_trim_custom_error {
  #[allow(non_upper_case_globals, dead_code)]
  const bytes: &[u8] = b"wrong";

  include!("enum_string_forms_ignore_case_trim_custom_error.rs");

  static FROM_ALIAS: Result<Kind, BadKind<'static>> = Kind::try_from_str("  USR\t");
  static FROM_KEBAB: Result<Kind, BadKind<'static>> = Kind::try_from_str("user-post");
  static FROM_SPACE: Result<Kind, BadKind<'static>> = Kind::try_from_str("USER POST");
  static FROM_SNAKE: Result<Kind, BadKind<'static>> = Kind::try_from_str("User_Post");

  const _: () = {
    assert!(matches!(&FROM_ALIAS, Ok(Kind::Member)));
    assert!(matches!(&FROM_KEBAB, Ok(Kind::UserPost)));
    assert!(matches!(&FROM_SPACE, Ok(Kind::UserPost)));
    assert!(matches!(&FROM_SNAKE, Ok(Kind::UserPost)));
  };

  #[test]
  fn ignore_case_trim_and_custom_error_work() {
    assert_eq!("  member ".parse::<Kind>(), Ok(Kind::Member));
    assert_eq!("user-post".parse::<Kind>(), Ok(Kind::UserPost));
    let err = "  bad  ".parse::<Kind>().unwrap_err();
    assert_eq!(err.input(), "  bad  ");
    assert_eq!(format!("{err:?}"), "BadKind(\"  bad  \")");
    assert_eq!(
      format!("{err}"),
      "invalid Kind \"  bad  \": expected one of Member, UserPost"
    );
  }
}

mod default_fn_and_const_generated {
  include!("default_fn_and_const_generated.rs");

  const fn check_defaults() -> bool {
    S::DEFAULT_SIZE == 8 && S::initial_retries() == 3 && S::DEFAULT_ENABLED
  }

  const _: () = assert!(check_defaults());

  #[test]
  fn default_helpers_feed_new_and_default() {
    let a = S::new();
    let b = S::default();
    assert_eq!((a.size, a.retries, a.items.len(), a.flag), (8, 3, 0, true));
    assert_eq!((b.size, b.retries, b.items.len(), b.flag), (8, 3, 0, true));
  }
}

mod pinned_inside_option_shadow_fn {
  // Pinned projections on `Option<String>` take `&String` / `&mut String` directly.
  #[allow(clippy::ptr_arg)]
  const fn projected_inner(s: &String) -> &str {
    s.as_str()
  }

  #[allow(clippy::ptr_arg)]
  const fn projected_inner_mut(s: &mut String) -> &mut str {
    s.as_mut_str()
  }

  include!("pinned_inside_option_shadow_fn.rs");

  const fn check_len(s: &mut S) -> usize {
    let a = match s.label() {
      Some(label) => label.len(),
      None => 0,
    };
    let b = match s.label_mut() {
      Some(label) => label.len(),
      None => 0,
    };
    a + b
  }

  #[test]
  fn a_pinned_projection_inside_an_option_compiles() {
    let mut s = S {
      label: Some(String::from("ok")),
    };
    assert_eq!(check_len(&mut s), 4);
    assert_eq!(s.label(), Some("ok"));
  }
}

mod runtime_trait_as_on_generic_container {
  include!("runtime_trait_as_on_generic_container.rs");

  #[test]
  fn runtime_trait_as_normalises_on_generic_container() {
    let mut s = S {
      items: vec![1u32, 2, 3],
      bound_items: vec![4u32, 5],
    };
    assert_eq!(s.items(), &[1, 2, 3]);
    s.items_mut()[0] = 9;
    assert_eq!(s.items(), &[9, 2, 3]);
    assert_eq!(s.bound_items(), &[4, 5]);
  }
}

mod item_level_cfg_gates_impls {
  include!("item_level_cfg_gates_impls.rs");
  include!("item_level_cfg_attr_gates_impls.rs");
  include!("item_level_cfg_gates_enum_impls.rs");

  #[test]
  fn gated_items_leave_no_orphan_impls() {}
}

mod unsized_struct_gets_default_views {
  include!("unsized_struct_gets_default_views.rs");

  // Borrowing associated viewer constants in a generic `const fn` requires `Copy` (drop-free)
  // viewers. Rust rejects this with E0493 if the traits lack the `Copy` bound.
  const fn borrow_viewers<T: ::vitrina::ConstViewable + ::vitrina::ConstViewableMut + ?Sized>() {
    let _ = &<T as ::vitrina::ConstViewable>::VIEWER;
    let _ = &<T as ::vitrina::ConstViewableMut>::VIEWER_MUT;
  }

  const fn borrow_option_viewers<
    T: ::vitrina::ConstOptionViewable + ::vitrina::ConstOptionViewableMut + ?Sized,
  >() {
    let _ = &<T as ::vitrina::ConstOptionViewable>::OPTION_VIEWER;
    let _ = &<T as ::vitrina::ConstOptionViewableMut>::OPTION_VIEWER_MUT;
  }

  const _: () = {
    borrow_viewers::<Tail<[u8]>>();
    borrow_viewers::<Tail<str>>();
    borrow_option_viewers::<Tail<[u8]>>();
    borrow_option_viewers::<Tail<u32>>();
  };

  #[test]
  fn unsized_struct_views_and_copy_viewers_work() {
    let mut owned = Tail([1u8, 2, 3]);
    let dst: &mut Tail<[u8]> = &mut owned;
    assert_eq!(dst.inner(), &[1, 2, 3]);
    let v: &Tail<[u8]> = <Tail<[u8]> as ::vitrina::Viewable>::view(dst);
    assert_eq!(v.inner(), &[1, 2, 3]);
    let vm: &mut Tail<[u8]> = <Tail<[u8]> as ::vitrina::ViewableMut>::view_mut(dst);
    vm.0[0] = 9;
    assert_eq!(dst.inner(), &[9, 2, 3]);
  }
}

mod enum_ignore_case_non_ascii_exact {
  include!("enum_ignore_case_non_ascii_exact.rs");

  static UPPER: Result<Accent, ParseAccentError<'static>> = Accent::try_from_str("É");
  static LOWER: Result<Accent, ParseAccentError<'static>> = Accent::try_from_str("é");
  static CAFE_UPPER: Result<Accent, ParseAccentError<'static>> = Accent::try_from_str("CAFÉ");
  static CAFE_LOWER: Result<Accent, ParseAccentError<'static>> = Accent::try_from_str("CAFé");

  const _: () = {
    assert!(matches!(&UPPER, Ok(Accent::Upper)));
    assert!(matches!(&LOWER, Ok(Accent::Lower)));
    assert!(matches!(&CAFE_UPPER, Ok(Accent::CafeUpper)));
    assert!(matches!(&CAFE_LOWER, Ok(Accent::CafeLower)));
  };

  #[test]
  fn non_ascii_bytes_compare_verbatim_under_ignore_case() {
    assert_eq!("É".parse::<Accent>(), Ok(Accent::Upper));
    assert_eq!("é".parse::<Accent>(), Ok(Accent::Lower));
    assert_eq!("cafÉ".parse::<Accent>(), Ok(Accent::CafeUpper));
    assert_eq!("CAFÉ".parse::<Accent>(), Ok(Accent::CafeUpper));
    assert_eq!("café".parse::<Accent>(), Ok(Accent::CafeLower));
    assert_eq!("CAFé".parse::<Accent>(), Ok(Accent::CafeLower));
    assert!("CAFÉ ".parse::<Accent>().is_err());
  }
}

mod auto_default_delegates_to_the_active_new {
  include!("auto_default_delegates_to_the_active_new.rs");

  #[test]
  fn default_is_the_active_new() {
    assert_eq!(S::new().x, 7);
    assert_eq!(S::default().x, 7);
  }
}

mod by_ref_trait_object_parens {
  pub trait Tag {
    fn tag(&self) -> u8;
  }

  include!("by_ref_trait_object_parens.rs");

  fn check_refs(s: &mut S) -> u8 {
    let head = s.head();
    let static_ref: &(dyn Tag + Send + 'static) = s.tail();
    let shared = static_ref.tag();
    let static_mut: &mut (dyn Tag + Send + 'static) = s.tail_mut();
    head + shared + static_mut.tag()
  }

  #[test]
  fn parenthesised_trait_object_references_compile() {
    let _: fn(&mut S) -> u8 = check_refs;
  }
}

mod cfg_attr_deprecated_forwards_to_getter {
  #![deny(deprecated, warnings)]

  include!("cfg_attr_deprecated_forwards_to_getter.rs");

  #[test]
  #[allow(deprecated)]
  fn cfg_attr_deprecated_compiles_under_deny_deprecated() {
    let s = S { legacy: 7 };
    assert_eq!(s.legacy(), 7);
  }
}

mod cfg_gated_default_fn_keeps_bounds {
  pub trait Make {
    fn make() -> Self;
  }

  struct Made(u8);

  impl Make for Made {
    fn make() -> Self {
      Self(42)
    }
  }

  include!("cfg_gated_default_fn_keeps_bounds.rs");

  #[test]
  fn active_default_fn_bound_applies_without_leaking_disabled_bound() {
    let a = S::<Made>::new();
    let b = S::<Made>::default();
    assert_eq!((a.x.0, a.y, b.x.0, b.y), (42, 0, 42, 0));
  }
}

mod cfg_generic_field_default_and_ctor {
  struct NoDefault;

  include!("cfg_generic_field_default_and_ctor.rs");

  #[test]
  fn disabled_cfg_generic_field_imposes_no_default_bound() {
    let a = S::<NoDefault>::new(::core::marker::PhantomData, 5);
    let b = S::<NoDefault>::default();
    assert_eq!((a.base, b.base), (5, 0));
  }
}

#[forbid(single_use_lifetimes)]
mod cfg_generic_field_many_gates {
  pub struct Active<'a, T>(pub ::core::marker::PhantomData<&'a T>);

  impl<T> ::core::default::Default for Active<'_, T> {
    fn default() -> Self {
      Self(::core::marker::PhantomData)
    }
  }

  struct NoDefault;

  include!("cfg_generic_field_many_gates.rs");

  #[test]
  fn many_cfg_generic_gates_macro_chain_compiles() {
    let a: S<'_, NoDefault> = S::new(::core::marker::PhantomData);
    let b: S<'_, NoDefault> = S::default();
    assert_eq!(a.marker, b.marker);
    assert_eq!(a.g0.0, b.g0.0);
  }
}

mod ctor_arg_does_not_shadow_default_value {
  fn seed() -> u8 {
    11
  }

  include!("ctor_arg_does_not_shadow_default_value.rs");

  #[test]
  fn default_value_evaluates_outside_ctor_params() {
    fn custom() -> u8 {
      99
    }

    let a = S::new(custom);
    assert_eq!((a.x, a.y, (a.seed)()), (11, 0, 99));

    let b = S::from_seed(custom);
    assert_eq!((b.x, b.y, (b.seed)()), (11, 99, 11));

    let d = S::default();
    assert_eq!((d.x, d.y, (d.seed)()), (11, 0, 11));
  }
}

mod ctor_arg_does_not_shadow_fn {
  fn convert(v: u8) -> u8 {
    v + 10
  }

  include!("ctor_arg_does_not_shadow_fn.rs");

  #[test]
  fn fn_conversion_isolates_from_same_named_ctor_arg() {
    let s = S::new(5, |v| v * 3);
    assert_eq!((s.x, s.y), (15, 3));
  }
}

// Explicit `args(make)` intentionally stays unused in `new` so it shadows `fn make()` in
// `default(value = make())`.
#[allow(unused_variables)]
mod ctor_isolated_helper_carries_sibling_default_bounds {
  fn make<T: ::core::default::Default>() -> T {
    T::default()
  }

  include!("ctor_isolated_helper_carries_sibling_default_bounds.rs");

  #[test]
  fn isolated_helper_inherits_sibling_default_bounds() {
    let s = S::<u32>::new(|| 7);
    assert_eq!((s.a, s.b), (0, 0));
  }
}

mod default_fn_bound_propagates {
  pub trait Factory {
    fn make() -> Self;
  }

  struct Built(u8);

  impl Factory for Built {
    fn make() -> Self {
      Self(9)
    }
  }

  include!("default_fn_bound_propagates.rs");

  #[test]
  fn explicit_default_fn_bound_propagates_to_new_and_default() {
    assert_eq!(S::<Built>::new().x.0, 9);
    assert_eq!(S::<Built>::default().x.0, 9);
  }
}

mod deprecated_enum_allows_deny_deprecated {
  #![deny(deprecated, warnings)]

  include!("deprecated_enum_allows_deny_deprecated.rs");

  #[test]
  #[allow(deprecated)]
  fn deprecated_enum_compiles_under_deny_deprecated() {
    assert!(LegacyMode::Fast.is_fast());
    assert_eq!(LegacyMode::Slow.as_str(), "Slow");
    assert_eq!(format!("{}", LegacyMode::Fast), "Fast");
    assert!(matches!("Fast".parse::<LegacyMode>(), Ok(LegacyMode::Fast)));
    assert!(matches!(LegacyMode::try_from("Slow"), Ok(LegacyMode::Slow)));
  }
}

mod deprecated_item_allows_deny_deprecated {
  #![deny(deprecated, warnings)]

  include!("deprecated_item_allows_deny_deprecated.rs");

  #[test]
  // The generated `Default` is what the test calls, so the unit struct is built through it.
  #[allow(deprecated, clippy::default_constructed_unit_structs)]
  fn deprecated_unit_struct_compiles_under_deny_deprecated() {
    let u = OldUnit::new();
    let _ = OldUnit::default();
    let _: OldUnit = ::vitrina::Viewable::view(&u);
  }
}

#[forbid(unreachable_patterns)]
mod enum_all_variants_cfg_off {
  include!("enum_all_variants_cfg_off.rs");

  #[test]
  fn empty_enum_after_cfg_rejects_parse_cleanly() {
    match "Alpha".parse::<EmptyAfterCfg>() {
      Err(err) => assert_eq!(err.input(), "Alpha"),
      Ok(never) => match never {},
    }
  }
}

mod enum_cfg_gated_string_helpers {
  include!("enum_cfg_gated_string_helpers.rs");

  #[test]
  fn cfg_gated_enum_string_helpers_leave_predicates_intact() {
    assert!(CfgText::On.is_on());
    assert!(CfgText::Off.is_off());
  }
}

mod enum_ignore_case_digits_and_non_ascii_letters {
  include!("enum_ignore_case_digits_and_non_ascii_letters.rs");

  #[test]
  fn ignore_case_splits_words_as_heck_does() {
    assert_eq!(
      "http2xx_response".parse::<StatusCode>(),
      Ok(StatusCode::HTTP2XXResponse)
    );
    assert_eq!(
      "HTTP2XX-RESPONSE".parse::<StatusCode>(),
      Ok(StatusCode::HTTP2XXResponse)
    );
    assert_eq!(
      "café-order".parse::<StatusCode>(),
      Ok(StatusCode::CafeOrder)
    );
    assert_eq!(
      "foo東京_bar".parse::<StatusCode>(),
      Ok(StatusCode::TokyoBar)
    );
    for variant in [
      StatusCode::HTTP2XXResponse,
      StatusCode::CafeOrder,
      StatusCode::TokyoBar,
    ] {
      assert_eq!(variant.as_str().parse::<StatusCode>(), Ok(variant));
    }
  }
}

mod packed_tuple_copy_and_assign {
  include!("packed_tuple_copy_and_assign.rs");

  const fn check_packed() -> (u32, bool) {
    let mut s = S::new(1, 2, 3, 4, 5, 77, false);
    s.set_tail(88).toggle_flag();
    (s.tail(), s.6)
  }

  const _: () = {
    let (tail, flag) = check_packed();
    assert!(tail == 88 && flag);
  };

  #[test]
  fn packed_tuple_copy_assign_and_toggle_compile_and_run() {
    let mut s = S::new(1, 2, 3, 4, 5, 10, true);
    assert_eq!(s.tail(), 10);
    s.set_tail(20).toggle_flag();
    let flag = s.6;
    assert_eq!(s.tail(), 20);
    assert!(!flag);
  }
}

mod enum_from_str_const_param_error {
  pub enum Mode<const N: usize> {
    Known,
  }

  impl<const N: usize> Mode<{ N }> {
    #[allow(clippy::needless_lifetimes)]
    pub const fn try_from_str<'__vitrina>(
      __vitrina_s: &'__vitrina ::core::primitive::str,
    ) -> ::core::result::Result<Self, N<'__vitrina>> {
      match <::core::primitive::str>::as_bytes(__vitrina_s) {
        b"Known" => ::core::result::Result::Ok(Self::Known),
        _ => {
          ::core::result::Result::Err(<N<'__vitrina>>::__vitrina_new(::vitrina::__private::Cow::<
            '__vitrina,
            ::core::primitive::str,
          >::from_ref(
            __vitrina_s
          )))
        }
      }
    }
  }

  pub struct N<'a>(::vitrina::__private::Cow<'a, ::core::primitive::str>);

  impl<'a> N<'a> {
    #[inline(always)]
    const fn __vitrina_new(
      __vitrina_input: ::vitrina::__private::Cow<'a, ::core::primitive::str>,
    ) -> Self {
      Self(__vitrina_input)
    }

    pub const fn input(&self) -> &::core::primitive::str {
      ::vitrina::__private::cow_as_str(&self.0)
    }

    pub fn into_owned(self) -> N<'static> {
      N(::vitrina::__private::into_owned_str(self.0))
    }
  }

  impl<const N: usize> ::core::str::FromStr for Mode<{ N }> {
    type Err = N<'static>;

    fn from_str(
      __vitrina_s: &::core::primitive::str,
    ) -> ::core::result::Result<Self, <Self as ::core::str::FromStr>::Err> {
      ::core::result::Result::map_err(Self::try_from_str(__vitrina_s), N::into_owned)
    }
  }

  impl<'__vitrina, const N: usize> ::core::convert::TryFrom<&'__vitrina ::core::primitive::str>
    for Mode<{ N }>
  {
    type Error = N<'__vitrina>;

    fn try_from(
      __vitrina_s: &'__vitrina ::core::primitive::str,
    ) -> ::core::result::Result<
      Self,
      <Self as ::core::convert::TryFrom<&'__vitrina ::core::primitive::str>>::Error,
    > {
      Self::try_from_str(__vitrina_s)
    }
  }

  #[test]
  fn const_param_same_name_as_parse_error_compiles_and_runs() {
    const PARSED: Result<Mode<4>, N<'static>> = Mode::<4>::try_from_str("Known");
    assert!(matches!(PARSED, Ok(Mode::Known)));
    let err = Mode::<4>::try_from_str("nope").err().unwrap();
    assert_eq!(err.input(), "nope");
    assert_eq!(err.into_owned().input(), "nope");
    let from_str_err = "bad".parse::<Mode<4>>().err().unwrap();
    assert_eq!(from_str_err.input(), "bad");
    let try_from_err = <Mode<4> as TryFrom<&str>>::try_from("oops").err().unwrap();
    assert_eq!(try_from_err.input(), "oops");
  }
}

mod generated_type_params_and_trait_object_downcast {
  // What the setters and `contains` emit, by hand: the module's own `__V` and `__I`, and a type
  // macro that expands to `__V`, stay the user's.
  type __V = u8;
  type __I = ::std::vec::Vec<u8>;

  macro_rules! byte {
    () => {
      __V
    };
  }

  pub struct S {
    value: __V,
    byte: byte!(),
    items: __I,
  }

  impl S {
    pub fn set_value<__VitrinaV: ::core::convert::TryInto<__V>>(
      &mut self,
      __vitrina_value: __VitrinaV,
    ) -> ::core::result::Result<&mut Self, <__VitrinaV as ::core::convert::TryInto<__V>>::Error>
    {
      let __vitrina_value =
        <__VitrinaV as ::core::convert::TryInto<__V>>::try_into(__vitrina_value)?;
      self.value = __vitrina_value;
      ::core::result::Result::Ok(self)
    }

    pub fn set_byte<__VitrinaV: ::core::convert::TryInto<byte!()>>(
      &mut self,
      __vitrina_value: __VitrinaV,
    ) -> ::core::result::Result<&mut Self, <__VitrinaV as ::core::convert::TryInto<byte!()>>::Error>
    {
      let __vitrina_value =
        <__VitrinaV as ::core::convert::TryInto<byte!()>>::try_into(__vitrina_value)?;
      self.byte = __vitrina_value;
      ::core::result::Result::Ok(self)
    }

    pub fn items_contains<__VitrinaI>(
      &self,
      __vitrina_value: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
      __I: ::vitrina::__private::SequenceContains<__VitrinaI>,
    {
      <__I as ::vitrina::__private::SequenceContains<__VitrinaI>>::contains(
        &self.items,
        __vitrina_value,
      )
    }
  }

  pub struct Holder {
    cause: dyn ::std::error::Error + Send,
  }

  impl Holder {
    pub const fn cause(&self) -> &::vitrina::__private::Identity<dyn ::std::error::Error + Send> {
      &self.cause
    }
  }

  fn downcast_io(holder: &Holder) -> Option<&::std::io::Error> {
    holder.cause().downcast_ref::<::std::io::Error>()
  }

  #[test]
  fn module_alias_try_into_and_contains_and_error_downcast_work() {
    let mut s = S {
      value: 0,
      byte: 0,
      items: vec![1, 2, 3],
    };
    s.set_value(42u16).unwrap();
    s.set_byte(7u32).unwrap();
    assert_eq!((s.value, s.byte), (42, 7));
    assert!(s.items_contains(&2));
    assert!(!s.items_contains(&9));

    let _: fn(&Holder) -> Option<&::std::io::Error> = downcast_io;
  }
}

mod init_value_cannot_see_field_parameters {
  fn seed() -> u8 {
    11
  }

  include!("init_value_cannot_see_field_parameters.rs");

  #[test]
  fn the_initialiser_calls_the_module_function() {
    fn custom() -> u8 {
      99
    }

    let s = S::new(custom);
    assert_eq!(((s.seed)(), s.y), (99, 11));
  }
}

mod const_ctor_builder_keeps_drop_glue_out_of_const_eval {
  include!("const_ctor_builder_keeps_drop_glue_out_of_const_eval.rs");

  const N: u8 = {
    let s = S::new(7);
    let n = s.n;
    ::core::mem::forget(s);
    n
  };

  #[test]
  fn the_const_constructor_runs_in_const() {
    assert_eq!(N, 7);
    assert!(S::new(3).items.is_empty());
  }
}

mod auto_default_delegates_when_ctor_only_init_cannot_leave {
  include!("auto_default_delegates_when_ctor_only_init_cannot_leave.rs");

  #[test]
  fn default_agrees_with_new() {
    let (n, d) = (S::new(), S::default());
    assert_eq!((n.a, n.b, d.a, d.b), (5, 9, 5, 9));
  }
}

mod auto_default_delegates_past_a_closures_return {
  #![allow(clippy::needless_return, clippy::redundant_closure_call)]

  include!("auto_default_delegates_past_a_closures_return.rs");

  #[test]
  fn default_agrees_with_new() {
    let (n, d) = (S::new(), S::default());
    assert_eq!((n.a, n.b, d.a, d.b), (7, 9, 7, 9));
  }
}

/// The conversion that both lifetime goldens call: its error borrows nothing.
fn parse_flag(value: u8) -> Result<bool, &'static str> {
  match value {
    0 => Ok(false),
    1 => Ok(true),
    _ => Err("not a flag"),
  }
}

mod a_conversion_helper_spells_the_constructors_error_lifetime {
  // `-> Result<Self, &str>` takes `'a`, as the item writes it. The lint that says so has another
  // name on a newer toolchain, and the first lint level allows the name the toolchain lacks.
  #![allow(unknown_lints, renamed_and_removed_lints)]
  #![allow(elided_named_lifetimes, mismatched_lifetime_syntaxes)]

  use super::parse_flag;

  include!("a_conversion_helper_spells_the_constructors_error_lifetime.rs");

  #[test]
  fn the_error_takes_the_lifetime_of_the_label() {
    let label = String::from("on");
    let s = S::try_new(&label, 1).unwrap();
    assert_eq!((s.label, s.flag), ("on", true));
    assert_eq!(S::try_new(&label, 2).err(), Some("not a flag"));
  }
}

mod a_conversion_helper_names_a_lifetime_of_its_own {
  use super::parse_flag;

  include!("a_conversion_helper_names_a_lifetime_of_its_own.rs");

  #[test]
  fn the_error_borrows_as_the_signature_says() {
    let source = String::from("abc");
    let s = S::try_new(1, &source).unwrap();
    assert_eq!((s.flag, s.n), (true, 3));
    assert_eq!(S::try_new(2, &source).err(), Some("not a flag"));
  }
}

mod ctor_helpers_carry_the_constructors_evaluation_attributes {
  #![deny(deprecated)]

  #[deprecated = "a stand-in for a deprecated initialiser"]
  fn old_seven() -> u8 {
    7
  }

  include!("ctor_helpers_carry_the_constructors_evaluation_attributes.rs");

  #[test]
  fn an_initialiser_runs_as_in_the_constructor() {
    let s = S::new();
    let line = line!() - 1;
    assert_eq!((s.at.line(), s.n), (line, 7));
    assert!(s.at.file().ends_with("mod.rs"), "{}", s.at.file());
  }
}

#[forbid(single_use_lifetimes)]
mod take_requires_default_for_a_type_macro_field {
  pub struct Label<'a>(&'a str);

  impl Default for Label<'static> {
    fn default() -> Self {
      Label("none")
    }
  }

  // The expansion names the item's lifetime, which the field's tokens do not show.
  macro_rules! label {
    () => {
      Label<'a>
    };
  }

  include!("take_requires_default_for_a_type_macro_field.rs");

  #[test]
  fn take_is_there_for_the_lifetime_with_a_default() {
    let mut s = S {
      label: Label("first"),
    };
    assert_eq!(s.take_label().0, "first");
    assert_eq!(s.label.0, "none");
  }
}

#[forbid(single_use_lifetimes)]
mod take_requires_default_for_a_lifetime_only_field {
  pub struct Label<'a>(&'a str);

  impl Default for Label<'static> {
    fn default() -> Self {
      Label("none")
    }
  }

  include!("take_requires_default_for_a_lifetime_only_field.rs");

  #[test]
  fn take_is_there_for_the_lifetime_with_a_default() {
    let mut s = S {
      label: Label("first"),
    };
    assert_eq!(s.take_label().0, "first");
    assert_eq!(s.label.0, "none");
  }
}

mod a_conditional_must_use_replaces_the_default_one {
  #![deny(unused_attributes)]

  include!("a_conditional_must_use_replaces_the_default_one.rs");

  #[test]
  fn each_builder_has_one_must_use() {
    let s = S { x: 0, y: 0, z: 0 }.with_x(1).with_y(2).with_z(3);
    assert_eq!((s.x, s.y, s.z), (1, 2, 3));
  }
}

mod a_fallible_conversion_keeps_the_fields_coercion {
  const fn magic(input: u8) -> Result<&'static [u8; 4], ()> {
    match input {
      0 => Ok(b"VITR"),
      _ => Err(()),
    }
  }

  include!("a_fallible_conversion_keeps_the_fields_coercion.rs");

  const MADE: Result<S, ()> = S::try_make(0);

  #[test]
  fn the_array_coerces_to_the_slice() {
    assert_eq!(S::try_new(0).map(|s| s.tag), Ok(&b"VITR"[..]));
    assert!(S::try_new(1).is_err());
    assert_eq!(MADE.map(|s| s.tag), Ok(&b"VITR"[..]));
  }
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
mod ctor_helpers_carry_target_features {
  #[target_feature(enable = "aes")]
  fn aes_seed() -> u8 {
    7
  }

  include!("ctor_helpers_carry_target_features.rs");

  #[test]
  fn the_initialiser_runs_with_the_feature() {
    #[cfg(target_arch = "x86_64")]
    let enabled = std::arch::is_x86_feature_detected!("aes");
    #[cfg(target_arch = "aarch64")]
    let enabled = std::arch::is_aarch64_feature_detected!("aes");
    if enabled {
      // SAFETY: the processor has the feature the constructor enables.
      let s = unsafe { S::new() };
      assert_eq!(s.n, 7);
    }
  }
}

#[forbid(single_use_lifetimes)]
mod take_requires_default_for_a_self_projection {
  pub trait Storage {
    type Slot;
  }

  pub struct Label<'a>(&'a str);

  impl Default for Label<'static> {
    fn default() -> Self {
      Label("none")
    }
  }

  impl<'a> Storage for S<'a> {
    type Slot = Label<'a>;
  }

  include!("take_requires_default_for_a_self_projection.rs");

  #[test]
  fn take_is_there_for_the_lifetime_with_a_default() {
    let mut s: S<'static> = S {
      slot: Label("first"),
    };
    assert_eq!(s.take_slot().0, "first");
    assert_eq!(s.slot.0, "none");
  }
}

mod a_try_into_setter_names_its_receivers_lifetime {
  pub struct Failure<'a>(&'a str);

  impl From<::core::num::TryFromIntError> for Failure<'_> {
    fn from(_: ::core::num::TryFromIntError) -> Self {
      Failure("out of range")
    }
  }

  include!("a_try_into_setter_names_its_receivers_lifetime.rs");

  #[test]
  fn the_error_borrows_for_the_receivers_lifetime() {
    let mut s = S { port: 0 };
    assert_eq!(
      s.set_port(70_000_u32).err().map(|failure| failure.0),
      Some("out of range")
    );
    assert!(s.set_port(80_u32).is_ok());
    assert_eq!(s.port, 80);
  }
}

mod a_conversions_input_is_bound_sized {
  fn box_value<T>(value: T) -> Box<T> {
    Box::new(value)
  }

  include!("a_conversions_input_is_bound_sized.rs");

  #[test]
  fn a_sized_instance_converts() {
    let mut s = S::<u8>::new(1);
    assert_eq!(*s.payload, 1);
    s.set_payload(2);
    assert_eq!(*s.payload, 2);
    let unsized_one: Option<&S<[u8]>> = None;
    assert!(unsized_one.is_none());
  }
}

mod the_raw_field_name_is_the_parameter {
  include!("the_raw_field_name_is_the_parameter.rs");

  #[test]
  fn both_inputs_land() {
    let s = S::new(1, 2);
    assert_eq!((s.r#type, s.type_), (1, 2));
  }
}

mod a_constructor_bounds_a_generic_tail_sized {
  include!("a_constructor_bounds_a_generic_tail_sized.rs");

  #[test]
  fn a_sized_instance_is_made() {
    assert_eq!(S::<u8>::new(1).value, 1);
    let unsized_one: Option<&S<[u8]>> = None;
    assert!(unsized_one.is_none());
  }
}

mod an_associated_type_tail_is_sized_for_consuming_methods {
  pub trait Store {
    type Tail: ?Sized;
  }

  pub struct Words;

  impl Store for Words {
    type Tail = u32;
  }

  pub struct Bytes;

  impl Store for Bytes {
    type Tail = [u8];
  }

  include!("an_associated_type_tail_is_sized_for_consuming_methods.rs");

  #[test]
  fn a_sized_instance_consumes() {
    let s: S<Words> = S { head: 1, tail: 2 };
    let s = s.with_head(3).with_tail(4);
    assert_eq!(s.with_head(5).into_head(), 5);
    let s: S<Words> = S { head: 1, tail: 9 };
    assert_eq!(s.into_tail(), 9);
    let unsized_one: Option<&S<Bytes>> = None;
    assert!(unsized_one.is_none());
  }
}

mod consuming_methods_on_a_possibly_unsized_item {
  include!("consuming_methods_on_a_possibly_unsized_item.rs");

  #[test]
  fn a_sized_instance_consumes_and_an_unsized_one_reads() {
    let s = S {
      id: 1,
      body: [0_u8; 4],
    }
    .with_id(2);
    let unsized_view: &S<[u8]> = &s;
    assert_eq!(unsized_view.id(), 2);
    assert_eq!(s.into_id(), 2);
  }
}

mod default_const_on_possibly_unsized_generic {
  pub trait Seed {
    const SEED: Self;
  }

  impl Seed for u8 {
    const SEED: Self = 42;
  }

  fn read_unsized<T: Seed + ?Sized>(s: &S<T>) -> u8 {
    s.head()
  }

  include!("default_const_on_possibly_unsized_generic.rs");

  #[test]
  fn sized_constant_and_unsized_borrow_both_work() {
    assert_eq!(S::<u8>::DEFAULT_TAIL, 42);
    let sized = S {
      head: 7,
      tail: 9_u8,
    };
    assert_eq!(read_unsized(&sized), 7);
  }
}

mod a_try_into_setter_replaces_an_explicit_wildcard_reference_lifetime {
  pub struct PortText<'a>(&'a str);

  impl<'a> TryFrom<PortText<'a>> for u16 {
    type Error = &'a str;

    fn try_from(value: PortText<'a>) -> Result<Self, Self::Error> {
      value.0.parse().map_err(|_| value.0)
    }
  }

  include!("a_try_into_setter_replaces_an_explicit_wildcard_reference_lifetime.rs");

  #[test]
  fn explicit_wildcard_reference_error_borrows_receiver_or_input() {
    let mut s = S { port: 0 };
    let bad = String::from("nope");
    assert_eq!(s.set_port(PortText(bad.as_str())).err(), Some("nope"));
    assert!(s.set_port(PortText("8080")).is_ok());
    assert_eq!(s.port, 8080);
  }
}

// Exercises a signature whose parameter intentionally elides a path lifetime (`Input`).
#[allow(unknown_lints, elided_lifetimes_in_paths, mismatched_lifetime_syntaxes)]
mod a_conversion_helper_preserves_a_hidden_input_lifetime {
  pub struct Input<'a>(&'a str);

  fn parse_n(value: u8) -> Result<u8, &'static str> {
    (value != 0).then_some(value).ok_or("zero")
  }

  fn input_len(input: Input<'_>) -> usize {
    input.0.len()
  }

  include!("a_conversion_helper_preserves_a_hidden_input_lifetime.rs");

  #[test]
  fn hidden_input_lifetime_resolves_constructor_error() {
    let text = String::from("hello");
    let ok = S::try_new(3, Input(text.as_str())).unwrap();
    assert_eq!((ok.n, ok.len), (3, 5));
    assert_eq!(S::try_new(0, Input(text.as_str())).err(), Some("zero"));
  }
}

// Exercises a setter error type whose lifetime is intentionally hidden in its path (`ErrAlias`).
#[allow(clippy::type_complexity, elided_lifetimes_in_paths)]
mod a_try_into_setter_preserves_a_hidden_error_lifetime {
  #[derive(Debug, PartialEq, Eq)]
  pub struct ErrAlias<'a>(pub &'a str);

  #[derive(Debug, PartialEq, Eq)]
  pub struct PortErr;

  impl From<core::num::TryFromIntError> for ErrAlias<'_> {
    fn from(_: core::num::TryFromIntError) -> Self {
      ErrAlias("overflow")
    }
  }

  impl<'a> From<&'a str> for ErrAlias<'a> {
    fn from(value: &'a str) -> Self {
      ErrAlias(value)
    }
  }

  struct PortText<'a>(&'a str);

  impl<'a> TryFrom<PortText<'a>> for u16 {
    type Error = &'a str;

    fn try_from(value: PortText<'a>) -> Result<Self, Self::Error> {
      value.0.parse().map_err(|_| value.0)
    }
  }

  const fn check_port(value: u16) -> Result<u16, PortErr> {
    match value {
      0 => Err(PortErr),
      other => Ok(other),
    }
  }

  include!("a_try_into_setter_preserves_a_hidden_error_lifetime.rs");

  #[test]
  fn hidden_and_wildcard_error_lifetimes_and_forbid_unused_mut_work() {
    let mut s = S { port: 0 };
    assert!(s.set_port(80_u32).is_ok());
    assert_eq!(s.port, 80);
    assert_eq!(s.set_port(70_000_u32).err(), Some(ErrAlias("overflow")));
    let input = String::from("not a port");
    assert_eq!(s.set_port(PortText(&input)).err(), Some(ErrAlias(&input)));
    assert!(s.set_port_wildcard(443_u32).is_ok());
    assert_eq!(s.port, 443);
    assert_eq!(
      s.set_port_wildcard(70_000_u32).err(),
      Some(ErrAlias("overflow"))
    );
    assert!(s.set_port_forbid(8080).is_ok());
    assert_eq!(s.port, 8080);
    assert_eq!(s.set_port_forbid(0).err(), Some(PortErr));
  }
}

// Exercises a constructor parameter intentionally hiding a lifetime around `impl Copy` (`Ctx`).
#[allow(unknown_lints, elided_lifetimes_in_paths, mismatched_lifetime_syntaxes)]
mod a_conversion_helper_preserves_a_borrowed_impl_trait_witness {
  pub struct Ctx<'a, T>(pub &'a str, pub T);

  fn parse_str(value: String) -> Result<u8, &'static str> {
    (!value.is_empty())
      .then_some(value.len() as u8)
      .ok_or("empty")
  }

  include!("a_conversion_helper_preserves_a_borrowed_impl_trait_witness.rs");

  #[test]
  fn borrowed_impl_trait_witnesses_compile_and_run() {
    let tag = String::from("ctx");
    assert_eq!(
      S::try_new(String::from("abc"), Ctx(tag.as_str(), 1_u8))
        .unwrap()
        .n,
      3
    );
    assert_eq!(
      S::try_new(String::new(), Ctx(tag.as_str(), 1_u8)).err(),
      Some("empty")
    );
    assert_eq!(S::try_ref(String::from("abcd"), &42).unwrap().n, 4);
    assert_eq!(
      S::try_tup(String::from("ab"), (tag.as_str(), 7_u8))
        .unwrap()
        .n,
      2
    );
  }
}

// Exercises an unqualified primitive name (`bool`) shadowed by a lifetime-bearing type alias.
#[allow(
  unknown_lints,
  non_camel_case_types,
  elided_lifetimes_in_paths,
  mismatched_lifetime_syntaxes
)]
mod a_conversion_helper_preserves_a_shadowed_primitive_witness {
  pub type bool<'a> = &'a str;

  fn parse_u8(value: u8) -> Result<u8, &'static str> {
    (value != 0).then_some(value).ok_or("zero")
  }

  include!("a_conversion_helper_preserves_a_shadowed_primitive_witness.rs");

  #[test]
  fn shadowed_primitive_witness_resolves_error_lifetime() {
    let tag = String::from("ctx");
    assert_eq!(S::try_new(9, tag.as_str()).unwrap().value, 9);
    assert_eq!(S::try_new(0, tag.as_str()).err(), Some("zero"));
  }
}

#[forbid(dead_code)]
mod const_try_new_allows_forbid_unused_mut {
  #[derive(Debug, PartialEq, Eq)]
  pub struct CtorErr;

  const fn check_u8(value: u8) -> Result<u8, CtorErr> {
    match value {
      0 => Err(CtorErr),
      other => Ok(other),
    }
  }

  include!("const_try_new_allows_forbid_unused_mut.rs");

  #[test]
  fn const_try_new_compiles_under_forbid_unused_mut() {
    const OK: Result<S, CtorErr> = S::try_new(5);
    const BAD: Result<S, CtorErr> = S::try_new(0);
    assert_eq!(OK.unwrap().value, 5);
    assert_eq!(BAD.err(), Some(CtorErr));
  }
}

#[forbid(dead_code, single_use_lifetimes)]
mod a_try_into_setter_projects_error_at_receiver_lifetime {
  pub trait Errs<'r> {
    type E;
  }

  #[derive(Debug, PartialEq, Eq)]
  pub struct ConversionError<'a>(pub &'a str);

  impl From<core::num::TryFromIntError> for ConversionError<'_> {
    fn from(_: core::num::TryFromIntError) -> Self {
      ConversionError("overflow")
    }
  }

  impl<'a, 'r> Errs<'r> for S<'a>
  where
    'a: 'r,
  {
    type E = ConversionError<'r>;
  }

  include!("a_try_into_setter_projects_error_at_receiver_lifetime.rs");

  #[test]
  fn stack_borrowed_receiver_projects_error_without_static_requirement() {
    let local = String::from("stack");
    let mut s = S {
      tag: local.as_str(),
      port: 0,
    };
    assert!(s.set_port(443_u32).is_ok());
    assert_eq!((s.tag, s.port), ("stack", 443));
    assert_eq!(
      s.set_port(70_000_u32).err(),
      Some(ConversionError("overflow"))
    );
  }
}

// Exercises an explicit elided lifetime on a type alias (`Input<'_>`) and macro expansion to `&impl Debug`.
#[forbid(dead_code)]
mod ctor_witness_avoids_builder_collision_and_handles_macro_and_projection {
  pub type Input<'a> = &'a str;

  pub trait Codec {
    type Arg<A>;

    fn arg_len(value: Self::Arg<Input<'_>>) -> usize;
  }

  pub struct StrCodec;

  impl Codec for StrCodec {
    type Arg<A> = A;

    fn arg_len(value: Self::Arg<Input<'_>>) -> usize {
      value.len()
    }
  }

  macro_rules! input {
    () => {
      &impl ::core::fmt::Debug
    };
  }

  const fn size_of_copy<V: Copy>(_: V) -> Result<usize, &'static str> {
    Ok(core::mem::size_of::<V>())
  }

  fn check_usize(value: usize) -> Result<usize, &'static str> {
    (value != 0).then_some(value).ok_or("zero")
  }

  include!("ctor_witness_avoids_builder_collision_and_handles_macro_and_projection.rs");

  const _: () = {
    let ok = match S::<StrCodec>::try_new(7_u64, &0_u8, 1) {
      Ok(built) => built,
      Err(_) => panic!("7u64 conversion failed"),
    };
    assert!(ok.witness_1 == 8);
  };

  #[test]
  fn witness_disambiguation_macro_witness_and_projection_all_work() {
    let built = S::<StrCodec>::try_new(7_u64, &0_u8, 1).unwrap();
    assert_eq!(built.witness_1, 8);

    let tag = 99_u32;
    let via_macro = S::<StrCodec>::try_macro(5, &tag).unwrap();
    assert_eq!(via_macro.witness_1, 5);
    assert_eq!(S::<StrCodec>::try_macro(0, &tag).err(), Some("zero"));

    let text = String::from("abcd");
    let via_proj = S::<StrCodec>::from_proj(text.as_str());
    assert_eq!(via_proj.witness_1, 4);
  }
}

mod constructor_projection_inputs_keep_equalities_and_evaluation_scope {
  pub trait Family {
    type Arg<X>;
  }

  impl Family for () {
    type Arg<X> = X;
  }

  macro_rules! input {
    () => {
      impl Copy
    };
  }

  fn len<X>(_: X) -> usize {
    core::mem::size_of::<X>()
  }

  include!("constructor_projection_inputs_keep_equalities_and_evaluation_scope.rs");

  #[test]
  fn projected_input_resolves_the_unshadowed_function() {
    let value = S::<()>::new((), 123_u32);
    assert_eq!(value.len, 4);
  }
}

mod qualified_projection_inputs_keep_sized_bounds {
  pub trait Super {
    type SuperArg: ?Sized;

    fn super_len(arg: &Self::SuperArg) -> usize;

    fn try_super_len(arg: Self::SuperArg) -> Result<usize, &'static ()>
    where
      Self::SuperArg: Sized,
    {
      let len = Self::super_len(&arg);
      (len > 0).then_some(len).ok_or(&())
    }
  }

  pub struct Input;

  pub trait Source: Super {
    type Arg: ?Sized;
    type Prim<A>: ?Sized;
    type Chunk<const N: usize>: ?Sized;
    type SizedArg<A>;

    fn len(arg: &Self::Arg) -> usize;
    fn prim_len(arg: &Self::Prim<u8>) -> usize;
    fn nominal_len(arg: &Self::Prim<Input>) -> usize;
    fn chunk_len<const N: usize>(arg: &Self::Chunk<N>) -> usize;
    fn sized_len<A>(arg: &Self::SizedArg<A>) -> usize;

    fn into_len(arg: Self::Arg) -> usize
    where
      Self::Arg: Sized,
    {
      Self::len(&arg)
    }
  }

  pub struct BytesSource;

  impl Super for BytesSource {
    type SuperArg = [u8; 4];

    fn super_len(arg: &Self::SuperArg) -> usize {
      arg.len()
    }
  }

  impl Source for BytesSource {
    type Arg = [u8; 3];
    type Prim<A> = [A; 2];
    type Chunk<const N: usize> = [u8; N];
    type SizedArg<A> = [A; 1];

    fn len(arg: &Self::Arg) -> usize {
      arg.len()
    }

    fn prim_len(arg: &Self::Prim<u8>) -> usize {
      arg.len()
    }

    fn nominal_len(arg: &Self::Prim<Input>) -> usize {
      arg.len()
    }

    fn chunk_len<const N: usize>(arg: &Self::Chunk<N>) -> usize {
      arg.len()
    }

    fn sized_len<A>(arg: &Self::SizedArg<A>) -> usize {
      arg.len()
    }
  }

  pub struct UnsizedSource;

  impl Super for UnsizedSource {
    type SuperArg = str;

    fn super_len(arg: &Self::SuperArg) -> usize {
      arg.len()
    }
  }

  impl Source for UnsizedSource {
    type Arg = str;
    type Prim<A> = [A];
    type Chunk<const N: usize> = [u8];
    type SizedArg<A> = A;

    fn len(arg: &Self::Arg) -> usize {
      arg.len()
    }

    fn prim_len(arg: &Self::Prim<u8>) -> usize {
      arg.len()
    }

    fn nominal_len(arg: &Self::Prim<Input>) -> usize {
      arg.len()
    }

    fn chunk_len<const N: usize>(arg: &Self::Chunk<N>) -> usize {
      arg.len()
    }

    fn sized_len<A>(_: &Self::SizedArg<A>) -> usize {
      1
    }
  }

  include!("qualified_projection_inputs_keep_sized_bounds.rs");

  fn build_generic<T: Source>(
    a: <T as Source>::Arg,
    b: <T as Source>::Arg,
    c: <T as Super>::SuperArg,
    d: T::Prim<u8>,
    e: T::Chunk<2>,
    f: <T as Super>::SuperArg,
  ) -> (usize, usize, usize, usize, usize)
  where
    <T as Source>::Arg: Sized,
    <T as Super>::SuperArg: Sized,
    T::Prim<u8>: Sized,
    T::Chunk<2>: Sized,
  {
    let mut s = S::<T>::from_extra(a);
    s.set_len(b);
    let sup = S::<T>::from_super(c);
    let prim = S::<T>::from_prim(d);
    let chunk = S::<T>::from_chunk(e);
    let ctx = ();
    let try_sup = S::<T>::try_from_super(f, &ctx).unwrap();
    (s.len, sup.len, prim.len, chunk.len, try_sup.len)
  }

  fn build_u8_generic<T: Source>(arg: T::Prim<u8>) -> usize
  where
    T::Prim<u8>: Sized,
  {
    S::<T>::from_u8(arg).len
  }

  #[test]
  fn qualified_projection_inputs_compile_for_sized_and_allow_unsized_struct_type() {
    let a = S::<BytesSource>::from_extra([1, 2, 3]);
    let b = S::<BytesSource>::from_conv([4, 5, 6]);
    let c = S::<BytesSource>::from_super([1, 2, 3, 4]);
    let d = S::<BytesSource>::from_prim([9, 10]);
    let e = S::<BytesSource, 5>::from_chunk([1, 2, 3, 4, 5]);
    let ctx = ();
    let f = S::<BytesSource>::try_from_super([1, 2, 3, 4], &ctx).unwrap();
    let g = S::<BytesSource>::from_opaque([42_u16]);
    let h = S::<BytesSource>::from_u8([11, 12]);
    let i = S::<BytesSource>::from_nominal([Input, Input]);
    let lens = (
      a.len, b.len, c.len, d.len, e.len, f.len, g.len, h.len, i.len,
    );
    assert_eq!(lens, (3, 3, 4, 2, 5, 4, 1, 2, 2));
    assert_eq!(build_u8_generic::<BytesSource>([3, 4]), 2);
    assert_eq!(
      build_generic::<BytesSource>(
        [1, 2, 3],
        [7, 8, 9],
        [1, 2, 3, 4],
        [5, 6],
        [8, 9],
        [1, 2, 3, 4],
      ),
      (3, 4, 2, 2, 4)
    );
    // `S<UnsizedSource>` itself remains a well-formed type even though its associated types are DSTs.
    let _: Option<S<UnsizedSource>> = None;
  }
}

#[forbid(dead_code)]
mod ctor_init_value_preserves_macro_hygiene {
  fn x() -> u8 {
    1
  }

  include!("ctor_init_value_preserves_macro_hygiene.rs");

  macro_rules! define_macro_callback_holder {
    ($arg:ident) => {
      pub struct MacroS {
        x: fn() -> u8,
      }

      impl MacroS {
        #[inline(always)]
        #[allow(clippy::too_many_arguments)]
        fn __vitrina_ctor_0($arg: fn() -> u8) -> Self {
          Self { x: { $arg } }
        }

        pub fn new($arg: fn() -> u8) -> Self {
          Self::__vitrina_ctor_0($arg)
        }

        pub fn invoke(&self) -> u8 {
          (self.x)()
        }
      }
    };
  }

  define_macro_callback_holder!(x);

  #[test]
  fn explicit_init_preserves_passed_callback_over_module_fn() {
    assert_eq!(x(), 1);
    let cb: fn() -> u8 = || 2;
    let plain = S::new(cb);
    assert_eq!((plain.x)(), 2);
    let via_macro = MacroS::new(cb);
    assert_eq!(via_macro.invoke(), 2);
  }
}

#[allow(unknown_lints, elided_lifetimes_in_paths, mismatched_lifetime_syntaxes)]
#[forbid(dead_code)]
mod ctor_helper_preserves_macro_error_and_hrtb_hidden_lifetime {
  pub struct Input<'b>(pub &'b str);

  pub trait Op<'a, T> {}

  struct Noop;

  impl Op<'_, Input<'_>> for Noop {}

  macro_rules! err {
    ($lt:lifetime) => {
      &$lt str
    };
  }

  fn parse_u8(value: u8) -> Result<u8, &'static str> {
    (value != 0).then_some(value).ok_or("zero")
  }

  include!("ctor_helper_preserves_macro_error_and_hrtb_hidden_lifetime.rs");

  #[test]
  fn macro_error_and_hrtb_hidden_lifetime_compile_and_preserve_errors() {
    let local = String::from("ctx");
    assert_eq!(S::try_err(7, local.as_str()).unwrap().n, 7);
    assert_eq!(S::try_err(0, local.as_str()).err(), Some("zero"));

    let op = Noop;
    let cb: *const dyn for<'a> Op<'a, Input<'_>> = &op;
    let _ = Input(local.as_str()).0;
    assert_eq!(S::try_hrtb(9, cb).unwrap().n, 9);
    assert_eq!(S::try_hrtb(0, cb).err(), Some("zero"));
  }
}

#[forbid(single_use_lifetimes)]
mod borrowed_impls_compile_under_forbid_single_use_lifetimes {
  include!("borrowed_impls_compile_under_forbid_single_use_lifetimes.rs");

  #[test]
  fn borrowed_item_compiles_and_runs_under_forbid_single_use_lifetimes() {
    let d = Borrowed::default();
    assert_eq!((d.src(), d.port()), ("", 80));

    let local = String::from("live");
    let b = Borrowed {
      src: local.as_str(),
      port: 443,
    };
    assert_eq!((b.src(), b.port()), ("live", 443));
    let viewed = <Borrowed<'_> as ::vitrina::Viewable>::view(&b);
    assert_eq!(viewed.port(), 443);
  }
}

#[deny(warnings)]
#[allow(unknown_lints, renamed_and_removed_lints)]
#[deny(elided_named_lifetimes, mismatched_lifetime_syntaxes)]
#[forbid(dead_code)]
mod const_param_shadowed_by_borrowing_alias_in_projection {
  #[allow(non_camel_case_types)]
  pub type N<'a> = &'a str;

  pub trait Family {
    type Arg<X>: ?Sized;
    type Chunk<const K: usize>: ?Sized;

    fn arg_len(arg: &Self::Arg<N<'_>>) -> usize;
    fn chunk_len<const K: usize>(arg: &Self::Chunk<K>) -> usize;
  }

  pub struct StrFamily;

  impl Family for StrFamily {
    type Arg<X> = X;
    type Chunk<const K: usize> = [u8; K];

    fn arg_len(arg: &Self::Arg<N<'_>>) -> usize {
      arg.len()
    }

    fn chunk_len<const K: usize>(arg: &Self::Chunk<K>) -> usize {
      arg.len()
    }
  }

  pub struct UnsizedFamily;

  impl Family for UnsizedFamily {
    type Arg<X> = str;
    type Chunk<const K: usize> = [u8];

    fn arg_len(arg: &Self::Arg<N<'_>>) -> usize {
      arg.len()
    }

    fn chunk_len<const K: usize>(arg: &Self::Chunk<K>) -> usize {
      arg.len()
    }
  }

  include!("const_param_shadowed_by_borrowing_alias_in_projection.rs");

  #[test]
  fn borrowing_alias_shadowing_const_param_compiles_and_runs() {
    let local = String::from("hello");
    let built = S::<StrFamily, 4>::from_alias(local.as_str());
    assert_eq!(built.len, 5);
    let chunked = S::<StrFamily, 4>::from_const([1, 2, 3, 4]);
    assert_eq!(chunked.len, 4);
    let _: Option<S<UnsizedFamily, 4>> = None;
  }
}

#[forbid(unreachable_patterns, dead_code)]
mod cfg_variant_enum_compiles_under_forbid_unreachable_patterns {
  include!("cfg_variant_enum_compiles_under_forbid_unreachable_patterns.rs");

  const _: () = {
    assert!(TwoCfg::A(5).is_a());
    assert!(TwoCfg::A(5).unwrap_a() == 5);
    assert!(*TwoCfg::A(5).unwrap_a_ref() == 5);
    assert!(matches!(TwoCfg::A(5).try_unwrap_a(), Ok(5)));
  };

  #[test]
  fn two_cfg_enum_methods_run_under_forbid_unreachable_patterns() {
    let mut v = TwoCfg::A(3);
    assert!(v.is_a());
    assert_eq!(*v.unwrap_a_ref(), 3);
    *v.unwrap_a_mut() = 7;
    assert_eq!(v.try_unwrap_a_ref().copied().ok(), Some(7));
    *v.try_unwrap_a_mut().ok().unwrap() = 9;
    assert_eq!(TwoCfg::A(4).try_unwrap_a().ok(), Some(4));
    assert_eq!(v.unwrap_a(), 9);
  }
}

#[forbid(deprecated, dead_code)]
mod field_deprecation_scopes_allows_away_from_user_exprs {
  include!("field_deprecation_scopes_allows_away_from_user_exprs.rs");

  #[test]
  fn inactive_field_deprecation_compiles_under_forbid_deprecated() {
    let a = InactiveDep::new();
    assert_eq!((a.gated(), a.plain()), (1, 2));
    let b = InactiveDep::with_extra(5);
    assert_eq!((b.gated(), b.plain()), (1, 7));
    let c = InactiveDep::default();
    assert_eq!((c.gated(), c.plain()), (1, 2));
  }
}

#[deny(warnings)]
mod multi_lifetime_projection_alias_and_cfg_gated_dep_initializers {
  pub type Pair<'a, 'b> = (&'a str, &'b str);

  pub trait Map {
    type Arg<X>;
  }

  pub struct PairMap;

  impl Map for PairMap {
    type Arg<X> = X;
  }

  fn to_count<X>(_: X) -> u8 {
    7
  }

  include!("multi_lifetime_projection_alias_and_cfg_gated_dep_initializers.rs");

  #[test]
  #[allow(deprecated)]
  fn independent_lifetimes_and_cfg_gated_binary_inits_work() {
    let mut s = S::<PairMap>::new();
    assert_eq!((s.count, s.on), (0, 3));

    let outer = String::from("longer");
    {
      let inner = String::from("shorter");
      s.set_count((outer.as_str(), inner.as_str()));
      let built = S::<PairMap>::from_pair((outer.as_str(), inner.as_str()));
      assert_eq!((built.count, built.on), (7, 3));
    }
    assert_eq!(s.count, 7);
  }
}

#[deny(deprecated, warnings)]
mod deprecated_item_localizes_allow_and_supports_ctor_deny_deprecated {
  include!("deprecated_item_localizes_allow_and_supports_ctor_deny_deprecated.rs");

  #[test]
  #[allow(deprecated)]
  fn deprecated_struct_with_deny_deprecated_methods_runs() {
    let mut s = OldStruct::new();
    assert_eq!(s.count(), 3);
    s.set_count(9);
    assert_eq!(s.count(), 9);
  }
}

#[forbid(deprecated, dead_code)]
#[deny(warnings)]
mod disabled_deprecated_enum_variant_compiles_under_forbid_deprecated {
  include!("disabled_deprecated_enum_variant_compiles_under_forbid_deprecated.rs");

  #[test]
  fn active_variant_methods_and_parsers_run_under_forbid_deprecated() {
    let m = ActiveMode::Live;
    assert!(m.is_live());
    assert_eq!(m.as_str(), "Live");
    assert_eq!(format!("{m}"), "Live");
    assert!(matches!("Live".parse::<ActiveMode>(), Ok(ActiveMode::Live)));
    assert!(matches!(ActiveMode::try_from("Live"), Ok(ActiveMode::Live)));
    let Err(err) = "Legacy".parse::<ActiveMode>() else {
      panic!("Legacy should not parse");
    };
    assert_eq!(err.input(), "Legacy");
    assert_eq!(err.into_owned().input(), "Legacy");
  }
}

#[forbid(deprecated, dead_code)]
#[deny(warnings)]
mod cfg_gated_dep_initializer_preserves_temporary_drop_order {
  include!("cfg_gated_dep_initializer_preserves_temporary_drop_order.rs");

  #[test]
  fn parenthesised_cfg_gated_initializer_keeps_borrow_until_end_of_call() {
    let cell = ::core::cell::RefCell::new(true);
    let built = BorrowOrder::new(&cell);
    assert_eq!((built.first(), built.free()), (true, false));
  }
}

#[forbid(deprecated, dead_code)]
#[deny(warnings)]
mod deprecated_option_setter_preserves_coercion {
  fn to_arr((): ()) -> &'static [u8; 4] {
    b"abcd"
  }

  fn try_to_arr(ok: bool) -> Result<&'static [u8; 4], &'static str> {
    ok.then_some(b"efgh").ok_or("nope")
  }

  include!("deprecated_option_setter_preserves_coercion.rs");

  #[test]
  fn option_setter_and_builder_preserve_array_to_slice_coercion() {
    let mut item = OptCoerce::new(None);
    assert_eq!(item.buf_ref(), None);
    assert_eq!(item.buf(), None);
    item.set_buf(());
    assert_eq!(item.buf(), Some(&b"abcd"[..]));
    let item = item.with_buf(());
    assert_eq!(item.buf(), Some(&b"abcd"[..]));

    let mut item = item.try_with_buf(true).unwrap();
    assert_eq!(item.buf(), Some(&b"efgh"[..]));
    assert_eq!(item.try_set_buf(false).err(), Some("nope"));
    item.try_set_buf(true).unwrap();
    assert_eq!(item.buf(), Some(&b"efgh"[..]));
  }
}

#[deny(deprecated, warnings)]
mod deprecated_recursive_struct_rewrites_self_and_alias {
  include!("deprecated_recursive_struct_rewrites_self_and_alias.rs");

  #[test]
  #[allow(deprecated)]
  fn deprecated_recursive_struct_getters_and_setters_run() {
    let leaf_u8 = Node::<u8>::new(1, None, None, None);
    let leaf_default = Node::<u32>::new(2, None, None, None);
    let mut root = Node::<u16>::new(
      3,
      Some(Box::new(Node::<u16>::new(4, None, None, None))),
      Some(Box::new(leaf_u8)),
      Some(Box::new(leaf_default)),
    );
    assert_eq!(*root.val(), 3);
    assert_eq!(*root.next().as_ref().unwrap().val(), 4);
    assert_eq!(*root.fixed().as_ref().unwrap().val(), 1);
    assert_eq!(*root.defaulted().as_ref().unwrap().val(), 2);
    root
      .set_val(9)
      .set_next(None)
      .set_fixed(None)
      .set_defaulted(None);
    assert_eq!(*root.val(), 9);
    assert!(root.next().is_none());
  }
}

#[deny(deprecated, warnings)]
mod deprecated_recursive_enum_rewrites_payload_signatures {
  include!("deprecated_recursive_enum_rewrites_payload_signatures.rs");

  #[test]
  #[allow(deprecated)]
  fn deprecated_recursive_enum_unwraps_run() {
    let mut list = List::Tail(vec![List::End]);
    assert!(list.is_tail());
    assert!(!list.is_end());
    assert!(list.unwrap_tail_ref()[0].is_end());
    list.unwrap_tail_mut().clear();
    assert!(list.try_unwrap_tail_ref().ok().unwrap().is_empty());
    let _ = list.try_unwrap_tail_mut().ok().unwrap();
    let inner = list.try_unwrap_tail().ok().unwrap();
    assert!(inner.is_empty());
    let tail = List::Tail(inner).unwrap_tail();
    assert!(tail.is_empty());
  }
}

#[forbid(deprecated, dead_code)]
#[deny(non_camel_case_types, warnings)]
mod deprecated_item_preserves_generic_param_lint_attrs {
  include!("deprecated_item_preserves_generic_param_lint_attrs.rs");

  #[test]
  fn generic_param_allow_and_expect_compile_under_deny_non_camel_case_types() {
    let wrapped = Wrap::new(7_u8, 9_u16);
    assert_eq!((*wrapped.data(), *wrapped.extra()), (7, 9));
  }
}

#[forbid(dead_code)]
#[deny(unfulfilled_lint_expectations, warnings)]
mod view_impl_converts_generic_param_expect_to_allow {
  include!("view_impl_converts_generic_param_expect_to_allow.rs");

  #[test]
  fn view_impls_and_methods_compile_under_deny_unfulfilled_lint_expectations() {
    let c: C = C::new(42);
    assert_eq!(*c.value(), 42);
    let viewed = <C as ::vitrina::Viewable>::view(&c);
    assert_eq!(*viewed.value(), 42);
  }
}

#[forbid(dead_code)]
#[deny(warnings)]
mod empty_generic_arg_list_keeps_sized_bounds {
  fn id_param<X>(x: X) -> X {
    x
  }

  include!("empty_generic_arg_list_keeps_sized_bounds.rs");

  pub struct RawEmptyArgs<T: ?Sized> {
    x: T,
  }

  impl<T: ?Sized> RawEmptyArgs<T> {
    pub fn new(x: T) -> Self
    where
      T: ::core::marker::Sized,
    {
      Self { x }
    }

    pub fn into_x(self) -> T
    where
      T: ::core::marker::Sized,
      Self: ::core::marker::Sized,
    {
      self.x
    }
  }

  #[test]
  fn empty_generic_arg_list_methods_run() {
    let mut foo = Foo::<u32>::new(5);
    foo.set_x(9);
    assert_eq!(foo.into_x(), 9);
    let raw = RawEmptyArgs::<u32>::new(13);
    assert_eq!(raw.into_x(), 13);
  }
}

#[forbid(type_alias_bounds, dead_code)]
#[deny(deprecated, warnings)]
mod deprecated_unqualified_dyn_and_macro_chain_ctor_cfgs {
  // 1. Unqualified `Node<'a, dyn Tr>` preserves RFC 599 object-lifetime defaults in-place, while
  //    `super::Node<u8>` namesakes and `id!(T)` macro hygiene remain untouched.
  pub struct Node<X>(pub X);

  #[allow(explicit_outlives_requirements)]
  pub mod inner {
    pub type T = u8;
    macro_rules! id {
      ($x:ty) => {
        $x
      };
    }

    pub trait Tr {}
    impl Tr for String {}

    #[deprecated]
    pub struct Node<'a, T: ?Sized + 'a> {
      value: &'a T,
      arg: Option<&'a Node<'a, dyn Tr>>,
      parent: super::Node<u8>,
      measured: usize,
    }

    const _: () = {
      #[allow(deprecated)]
      type __VitrinaItem<'a, T> = Node<'a, T>;
      impl<'a, T: ?Sized + 'a> __VitrinaItem<'a, T> {
        #[allow(deprecated)]
        pub fn leaf(value: &'a T, arg: Option<&'a Node<'a, dyn Tr>>) -> Self {
          Self {
            #[allow(deprecated)]
            value,
            #[allow(deprecated)]
            arg,
            #[allow(deprecated)]
            parent: super::Node(7),
            #[allow(deprecated)]
            measured: ::core::mem::size_of_val(value),
          }
        }
        #[allow(deprecated)]
        pub fn from_source(value: &'a T, source: Node<'a, id!(T)>) -> Self
        where
          T: ::core::marker::Sized,
        {
          Self {
            #[allow(deprecated)]
            value,
            #[allow(deprecated)]
            arg: None,
            #[allow(deprecated)]
            parent: source.parent,
            #[allow(deprecated)]
            measured: ::core::mem::size_of_val(source.value),
          }
        }
        pub fn value(&self) -> &&'a T {
          {
            #[allow(deprecated)]
            let __vitrina_dep = &self.value;
            __vitrina_dep
          }
        }
        #[allow(deprecated)]
        pub fn arg(&self) -> &Option<&'a Node<'a, dyn Tr>> {
          {
            #[allow(deprecated)]
            let __vitrina_dep = &self.arg;
            __vitrina_dep
          }
        }
        pub fn parent(&self) -> &super::Node<u8> {
          {
            #[allow(deprecated)]
            let __vitrina_dep = &self.parent;
            __vitrina_dep
          }
        }
        pub fn measured(&self) -> &usize {
          {
            #[allow(deprecated)]
            let __vitrina_dep = &self.measured;
            __vitrina_dep
          }
        }
      }
    };
  }

  // 2. Disabled `#[cfg(any())]` constructor taking the `>4` gated-field macro-chain path gates the
  //    entire `const _: () = { ... };` block so unavailable `MissingType` is never evaluated.
  pub struct ChainNode<T> {
    marker: ::core::marker::PhantomData<T>,
  }

  #[cfg(any())]
  const _: () = {
    macro_rules! __vitrina_emit {
      ([] [$($__vitrina_impl:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
        $($__vitrina_impl)* { $($__vitrina_fn)* $($__vitrina_body)* }
      };
      ([$($__vitrina_p:tt)+] [$($__vitrina_impl:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]) => {
        $($__vitrina_impl)* { $($__vitrina_fn)* where $($__vitrina_p)+ $($__vitrina_body)* }
      };
    }
    __vitrina_emit!(
      [T: Into<MissingType>,]
      [impl<T> ChainNode<T>]
      [#[cfg(any())] pub fn new() -> Self]
      [{ Self { marker: ::core::marker::PhantomData } }]
    );
  };

  impl<T> ChainNode<T> {
    pub const fn live() -> Self {
      Self {
        marker: ::core::marker::PhantomData,
      }
    }
    pub const fn marker(&self) -> &::core::marker::PhantomData<T> {
      &self.marker
    }
  }

  #[test]
  #[allow(deprecated)]
  fn unqualified_dyn_macro_hygiene_and_gated_macro_chain_work() {
    let _: inner::T = 1u8;
    let local = String::from("short-lived");
    let dyn_leaf: inner::Node<'_, dyn inner::Tr> = inner::Node::leaf(&local, None);
    let top: inner::Node<'_, str> = inner::Node::leaf(local.as_str(), Some(&dyn_leaf));
    assert_eq!(*top.value(), "short-lived");
    assert!(top.arg().is_some());
    assert_eq!(top.parent().0, 7);

    let u64_val = 42u64;
    let src = inner::Node::<u64>::leaf(&u64_val, None);
    let copied = inner::Node::<u64>::from_source(&u64_val, src);
    assert_eq!(*copied.measured(), ::core::mem::size_of::<u64>());

    let c = ChainNode::<u32>::live();
    let _ = c.marker();
  }
}

#[deny(deprecated)]
#[forbid(type_alias_bounds, single_use_lifetimes)]
mod default_grouping_sequence_contains_and_anon_dyn_lt {
  use core::fmt::Debug;
  use core::ops::{Neg, Sub};

  pub struct Unit;

  impl Sub<Unit> for () {
    type Output = i32;

    fn sub(self, _: Unit) -> i32 {
      2
    }
  }

  impl Neg for Unit {
    type Output = i32;

    fn neg(self) -> i32 {
      3
    }
  }

  fn flag() -> bool {
    false
  }

  macro_rules! one {
    () => {
      1
    };
  }

  pub struct GroupedDefaults {
    sub: i32,
    cond: i32,
    mac: i32,
  }

  impl GroupedDefaults {
    fn default_sub() -> i32 {
      ({}) - Unit
    }

    fn __vitrina_ctor_0_1() -> i32 {
      #[allow(clippy::match_single_binding)]
      match () {
        #[cfg(not(docsrs))]
        () => (if flag() { 1 } else { 2 }) + 3,
        #[cfg(docsrs)]
        () => 0,
      }
    }

    fn __vitrina_ctor_0_2() -> i32 {
      (one! {}) - 1
    }

    pub fn new() -> Self {
      Self {
        sub: Self::default_sub(),
        cond: Self::__vitrina_ctor_0_1(),
        mac: Self::__vitrina_ctor_0_2(),
      }
    }
  }

  pub struct Bytes<V: ::vitrina::Sequence<Item = u8>> {
    items: V,
  }

  impl<V: ::vitrina::Sequence<Item = u8>> Bytes<V> {
    pub fn items_contains<__VitrinaI>(
      &self,
      __vitrina_value: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
      V: ::vitrina::__private::SequenceContains<__VitrinaI>,
    {
      <V as ::vitrina::__private::SequenceContains<__VitrinaI>>::contains(
        &self.items,
        __vitrina_value,
      )
    }
  }

  pub struct NoEq;

  pub struct NonEqHolder {
    items: Vec<NoEq>,
  }

  impl NonEqHolder {
    pub fn items_contains<__VitrinaI>(
      &self,
      __vitrina_value: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
      Vec<NoEq>: ::vitrina::__private::SequenceContains<__VitrinaI>,
    {
      <Vec<NoEq> as ::vitrina::__private::SequenceContains<__VitrinaI>>::contains(
        &self.items,
        __vitrina_value,
      )
    }
  }

  #[deprecated]
  #[allow(explicit_outlives_requirements)]
  pub struct Node<'a, T: ?Sized + 'a> {
    val: &'a T,
    callback: fn(Node<'_, dyn Debug>),
    cb_ret: fn(Node<'_, dyn Debug>) -> &str,
    cb_out: fn(&u8) -> Node<'_, dyn Debug>,
  }

  const _: () = {
    #[allow(deprecated)]
    type __VitrinaItem<'a, T> = Node<'a, T>;

    #[allow(explicit_outlives_requirements)]
    impl<'a, T: ?Sized + 'a> __VitrinaItem<'a, T> {
      pub fn val(&self) -> &'a T {
        #[allow(deprecated)]
        let __vitrina_dep = self.val;
        __vitrina_dep
      }

      #[allow(deprecated)]
      pub fn callback_ref_mut(&mut self) -> &mut fn(Node<'_, dyn Debug>) {
        #[allow(deprecated)]
        let __vitrina_dep = &mut self.callback;
        __vitrina_dep
      }

      #[allow(deprecated)]
      pub fn cb_ret_ref_mut(&mut self) -> &mut fn(Node<'_, dyn Debug>) -> &str {
        #[allow(deprecated)]
        let __vitrina_dep = &mut self.cb_ret;
        __vitrina_dep
      }

      #[allow(deprecated)]
      pub fn cb_out_ref_mut(&mut self) -> &mut fn(&u8) -> Node<'_, dyn Debug> {
        #[allow(deprecated)]
        let __vitrina_dep = &mut self.cb_out;
        __vitrina_dep
      }
    }
  };

  #[test]
  #[allow(deprecated)]
  fn grouped_defaults_sequence_contains_and_anon_dyn_lifetimes_work() {
    let grouped = GroupedDefaults::new();
    assert_eq!((grouped.sub, grouped.cond, grouped.mac), (2, 5, 0));

    let bytes = Bytes {
      items: vec![1_u8, 7_u8],
    };
    assert!(bytes.items_contains(&7));
    assert!(!bytes.items_contains(&9));

    let _non_eq = NonEqHolder { items: vec![NoEq] };

    fn noop(_: Node<'_, dyn Debug>) {}
    fn echo(_: Node<'_, dyn Debug>) -> &'static str {
      "ok"
    }
    fn build(x: &u8) -> Node<'_, dyn Debug> {
      Node {
        val: x,
        callback: noop,
        cb_ret: echo,
        cb_out: build,
      }
    }

    let n = 5_u8;
    let mut node = build(&n);
    assert_eq!(format!("{:?}", node.val()), "5");
    let _ = node.callback_ref_mut();
    let _ = node.cb_ret_ref_mut();
    let _ = node.cb_out_ref_mut();
  }
}

mod tuple_tail_sized_multi_placeholder_and_nested_fn_lifetimes {
  #![allow(clippy::type_complexity)]

  use core::fmt::Debug;

  #[repr(transparent)]
  pub struct Wrapper<T: ?Sized> {
    x: (T,),
  }

  impl<T: ?Sized> Wrapper<T> {
    pub fn new(x: (T,)) -> Self
    where
      T: ::core::marker::Sized,
    {
      Self { x }
    }

    pub fn x_ref(&self) -> &(T,) {
      &self.x
    }

    pub fn set_x(&mut self, __vitrina_value: (T,)) -> &mut Self
    where
      T: ::core::marker::Sized,
    {
      self.x = __vitrina_value;
      self
    }

    pub fn into_x(self) -> (T,)
    where
      Self: ::core::marker::Sized,
      T: ::core::marker::Sized,
    {
      self.x
    }
  }

  #[deprecated]
  #[allow(explicit_outlives_requirements)]
  pub struct MultiNode<'a, 'b, T: ?Sized + 'a> {
    v: &'a mut T,
    other: &'b (),
    code: usize,
  }

  #[allow(deprecated)]
  fn extract_multi(n: MultiNode<'_, '_, dyn Debug>) -> usize {
    format!("{:?}", n.v).len() + n.code
  }

  const _: () = {
    #[allow(deprecated)]
    type __VitrinaItem<'a, 'b, T> = MultiNode<'a, 'b, T>;

    #[allow(explicit_outlives_requirements, single_use_lifetimes)]
    impl<'a, 'b, T: ?Sized + 'a> __VitrinaItem<'a, 'b, T> {
      pub fn code(&self) -> usize {
        #[allow(deprecated)]
        let __vitrina_dep = self.code;
        __vitrina_dep
      }

      #[allow(deprecated)]
      pub fn set_code(&mut self, __vitrina_value: MultiNode<'_, '_, dyn Debug>) -> &mut Self {
        #[allow(deprecated)]
        {
          self.code = extract_multi(__vitrina_value);
        }
        self
      }
    }
  };

  #[deprecated]
  #[allow(explicit_outlives_requirements)]
  pub struct NestedNode<'a, T: ?Sized + 'a> {
    v: &'a T,
    f: fn(NestedNode<'_, dyn Debug>, fn(NestedNode<'_, dyn Debug>)),
    g: Box<dyn Fn(NestedNode<'_, dyn Debug>, Box<dyn Fn(NestedNode<'_, dyn Debug>)>)>,
  }

  const _: () = {
    #[allow(deprecated)]
    type __VitrinaItem<'a, T> = NestedNode<'a, T>;

    #[allow(explicit_outlives_requirements)]
    impl<'a, T: ?Sized + 'a> __VitrinaItem<'a, T> {
      pub fn v(&self) -> &&'a T {
        #[allow(deprecated)]
        let __vitrina_dep = &self.v;
        __vitrina_dep
      }

      #[allow(deprecated)]
      pub fn f(&self) -> &fn(NestedNode<'_, dyn Debug>, fn(NestedNode<'_, dyn Debug>)) {
        #[allow(deprecated)]
        let __vitrina_dep = &self.f;
        __vitrina_dep
      }

      #[allow(deprecated)]
      pub fn g(
        &self,
      ) -> &Box<dyn Fn(NestedNode<'_, dyn Debug>, Box<dyn Fn(NestedNode<'_, dyn Debug>)>)> {
        #[allow(deprecated)]
        let __vitrina_dep = &self.g;
        __vitrina_dep
      }
    }
  };

  #[test]
  #[allow(deprecated)]
  fn tuple_sized_multi_placeholder_and_nested_binders_compile_and_run() {
    fn borrow_unsized(w: &Wrapper<[u8]>) -> &[u8] {
      &w.x_ref().0
    }
    let _: fn(&Wrapper<[u8]>) -> &[u8] = borrow_unsized;

    let mut w = Wrapper::new((4_u8,));
    w.set_x((9_u8,));
    assert_eq!(w.x_ref(), &(9_u8,));
    assert_eq!(w.into_x(), (9_u8,));

    let u = ();
    let mut a_val = 42_i32;
    let mut target = MultiNode {
      v: &mut a_val,
      other: &u,
      code: 0,
    };
    {
      let mut local = 123_i32;
      let short_u = ();
      let input: MultiNode<'_, '_, dyn Debug> = MultiNode {
        v: &mut local,
        other: &short_u,
        code: 5,
      };
      target.set_code(input);
    }
    assert_eq!(target.code(), 8);
    assert_eq!(target.other, &u);

    fn inner_cb(_: NestedNode<'_, dyn Debug>) {}
    fn outer_cb(a: NestedNode<'_, dyn Debug>, inner: fn(NestedNode<'_, dyn Debug>)) {
      inner(a);
    }
    let val = 7_u8;
    let nested = NestedNode {
      v: &val,
      f: outer_cb,
      g: Box::new(|n, k| k(n)),
    };
    assert_eq!(**nested.v(), 7);
    let _ = inner_cb as fn(NestedNode<'_, dyn Debug>);
    let _ = nested.f();
    let _ = nested.g();
  }
}

mod projection_over_deprecated_self_does_not_leak_param_lifetime {
  use core::{fmt::Debug, marker::PhantomData};

  pub trait Proj {
    type Out<X>;
  }

  pub struct TakeLen;

  impl Proj for TakeLen {
    type Out<X> = usize;
  }

  #[deprecated]
  #[allow(explicit_outlives_requirements)]
  pub struct ProjNode<'a, A: Proj, T: ?Sized + 'a> {
    marker: PhantomData<(&'a T, A)>,
    code: usize,
  }

  const _: () = {
    #[allow(deprecated)]
    type __VitrinaItem<'a, A, T> = ProjNode<'a, A, T>;

    #[allow(explicit_outlives_requirements)]
    impl<'a, A: Proj, T: ?Sized + 'a> __VitrinaItem<'a, A, T> {
      #[inline(always)]
      fn __vitrina_ctor_0_1() -> usize
      where
        PhantomData<(&'a T, A)>: ::core::default::Default,
      {
        7
      }

      #[allow(deprecated)]
      pub fn with_proj(_ctx: A::Out<ProjNode<'_, A, dyn Debug>>) -> Self
      where
        PhantomData<(&'a T, A)>: ::core::default::Default,
      {
        Self {
          #[allow(deprecated)]
          marker: ::core::default::Default::default(),
          #[allow(deprecated)]
          code: Self::__vitrina_ctor_0_1(),
        }
      }
    }
  };

  #[test]
  #[allow(deprecated)]
  fn projection_with_lifted_param_lifetime_compiles_beside_ctor_helper() {
    let node = ProjNode::<TakeLen, str>::with_proj(3);
    assert_eq!(node.code, 7);
  }
}

#[deny(deprecated)]
mod deprecated_hrtb_predicate_and_array_len {
  use core::fmt::Debug;

  #[derive(Debug, PartialEq, Eq)]
  pub struct Holder<const N: usize>(pub [u8; N]);

  #[deprecated]
  #[allow(explicit_outlives_requirements)]
  pub struct HrtbNode<'a, T: ?Sized + 'a> {
    v: &'a T,
  }

  const _: () = {
    #[allow(deprecated)]
    type __VitrinaItem<'a, T> = HrtbNode<'a, T>;

    #[allow(explicit_outlives_requirements)]
    impl<'a, T: ?Sized + 'a> __VitrinaItem<'a, T> {
      #[allow(deprecated)]
      #[must_use]
      pub fn v(&self) -> &&'a T
      where
        for<'b, 'c, 'd> T: ::core::ops::Fn(&'b str, HrtbNode<'c, dyn Debug + 'c>)
          + ::core::ops::FnMut(&'b str, HrtbNode<'d, dyn Debug + 'd>),
      {
        #[allow(deprecated)]
        let __vitrina_dep = &self.v;
        __vitrina_dep
      }
    }
  };

  #[deprecated]
  pub struct ArrayNode {
    bytes: [u8; ::core::mem::size_of::<*const ArrayNode>() + ArrayNode::PAD],
    holder: Holder<{ ::core::mem::size_of::<*const ArrayNode>() }>,
  }

  #[allow(deprecated)]
  impl ArrayNode {
    pub const PAD: usize = 2;
  }

  const _: () = {
    #[allow(deprecated)]
    type __VitrinaItem = ArrayNode;

    impl __VitrinaItem {
      #[allow(deprecated)]
      #[must_use]
      pub fn new(
        bytes: [u8; ::core::mem::size_of::<*const ArrayNode>() + ArrayNode::PAD],
        holder: Holder<{ ::core::mem::size_of::<*const ArrayNode>() }>,
      ) -> Self {
        Self {
          #[allow(deprecated)]
          bytes,
          #[allow(deprecated)]
          holder,
        }
      }

      #[allow(deprecated)]
      #[must_use]
      pub fn bytes(&self) -> &[u8; ::core::mem::size_of::<*const ArrayNode>() + ArrayNode::PAD] {
        #[allow(deprecated)]
        let __vitrina_dep = &self.bytes;
        __vitrina_dep
      }

      #[allow(deprecated)]
      pub fn set_bytes(
        &mut self,
        __vitrina_value: [u8; ::core::mem::size_of::<*const ArrayNode>() + ArrayNode::PAD],
      ) -> &mut Self {
        #[allow(deprecated)]
        {
          self.bytes = __vitrina_value;
        }
        self
      }

      #[allow(deprecated)]
      #[must_use]
      pub fn with_bytes(
        mut self,
        __vitrina_value: [u8; ::core::mem::size_of::<*const ArrayNode>() + ArrayNode::PAD],
      ) -> Self {
        #[allow(deprecated)]
        {
          self.bytes = __vitrina_value;
        }
        self
      }

      #[allow(deprecated)]
      #[must_use]
      pub fn holder(&self) -> &Holder<{ ::core::mem::size_of::<*const ArrayNode>() }> {
        #[allow(deprecated)]
        let __vitrina_dep = &self.holder;
        __vitrina_dep
      }
    }
  };

  #[test]
  #[allow(deprecated)]
  fn hrtb_predicate_and_array_len_work() {
    fn handler(_: &str, _: HrtbNode<'_, dyn Debug>) {}
    let fp: fn(&str, HrtbNode<'_, dyn Debug>) = handler;
    let hrtb = HrtbNode { v: &fp };
    let got = hrtb.v();
    let dbg_val = 42_u8;
    (**got)("abc", HrtbNode { v: &dbg_val });

    let mut arr = ArrayNode::new(
      [1_u8; ::core::mem::size_of::<*const ArrayNode>() + ArrayNode::PAD],
      Holder([2_u8; ::core::mem::size_of::<*const ArrayNode>()]),
    );
    assert_eq!(arr.bytes()[0], 1);
    assert_eq!(arr.holder().0[0], 2);
    arr.set_bytes([5_u8; ::core::mem::size_of::<*const ArrayNode>() + ArrayNode::PAD]);
    arr = arr.with_bytes([9_u8; ::core::mem::size_of::<*const ArrayNode>() + ArrayNode::PAD]);
    assert_eq!(arr.bytes()[0], 9);
  }
}

#[deny(deprecated)]
#[forbid(dead_code, type_alias_bounds, single_use_lifetimes)]
mod deprecated_grouped_imports_and_initializer_helpers {
  pub mod other {
    pub enum Node {}

    impl Node {
      pub const N: usize = 2;
    }
  }

  pub mod other_mod {
    #[allow(non_snake_case)]
    pub mod Node {
      pub const EXTRA: usize = 4;
    }
  }

  pub const fn array_len<const N: usize>(_: [u8; N]) -> usize {
    N
  }

  #[deprecated]
  pub struct Node {
    grouped: usize,
    limit: usize,
    raw_default: usize,
    by_path: usize,
    converted: usize,
  }

  #[allow(deprecated)]
  impl Node {
    pub const N: usize = 1;
    pub const LIMIT: usize = 10;
    pub const RAW: usize = 20;
    pub const INIT_VAL: usize = 30;

    pub const fn make_limit() -> usize {
      40
    }

    pub const fn convert(v: usize) -> usize {
      v + 5
    }

    pub const fn pin_view(v: &usize) -> usize {
      *v + 1
    }
  }

  const _: () = {
    #[allow(deprecated)]
    type __VitrinaItem = Node;

    impl __VitrinaItem {
      #[allow(deprecated)]
      pub const DEFAULT_LIMIT: usize = {
        use other_mod::Node::EXTRA;
        Node::LIMIT + EXTRA
      };

      #[must_use]
      pub fn default_limit() -> usize {
        Self::DEFAULT_LIMIT
      }

      #[inline(always)]
      fn __vitrina_ctor_0_0(
        __vitrina_value: [u8; {
          use other::Node::{self};
          Node::N
        }],
      ) -> usize {
        array_len(__vitrina_value)
      }

      #[inline(always)]
      #[allow(deprecated)]
      fn __vitrina_ctor_0_2() -> usize {
        Node::RAW
      }

      #[inline(always)]
      #[allow(deprecated)]
      fn __vitrina_ctor_0_3() -> usize {
        Node::make_limit()
      }

      #[inline(always)]
      #[allow(deprecated)]
      fn __vitrina_ctor_0_4(__vitrina_value: usize) -> usize {
        Node::convert(__vitrina_value)
      }

      #[must_use]
      pub fn new(
        grouped: [u8; {
          use other::Node::{self};
          Node::N
        }],
        converted: usize,
      ) -> Self {
        Self {
          #[allow(deprecated)]
          grouped: Self::__vitrina_ctor_0_0(grouped),
          #[allow(deprecated)]
          limit: Self::DEFAULT_LIMIT,
          #[allow(deprecated)]
          raw_default: Self::__vitrina_ctor_0_2(),
          #[allow(deprecated)]
          by_path: Self::__vitrina_ctor_0_3(),
          #[allow(deprecated)]
          converted: Self::__vitrina_ctor_0_4(converted),
        }
      }

      #[inline(always)]
      #[allow(deprecated)]
      fn __vitrina_ctor_1_3() -> usize {
        Node::make_limit()
      }

      #[inline(always)]
      #[allow(clippy::too_many_arguments)]
      fn __vitrina_ctor_1_build(
        __vitrina_f0: usize,
        __vitrina_f1: usize,
        __vitrina_f2: usize,
        __vitrina_f3: usize,
        __vitrina_f4: usize,
      ) -> Self {
        Self {
          #[allow(deprecated)]
          grouped: __vitrina_f0,
          #[allow(deprecated)]
          limit: __vitrina_f1,
          #[allow(deprecated)]
          raw_default: __vitrina_f2,
          #[allow(deprecated)]
          by_path: __vitrina_f3,
          #[allow(deprecated)]
          converted: __vitrina_f4,
        }
      }

      #[inline(always)]
      #[allow(clippy::too_many_arguments)]
      #[allow(deprecated)]
      fn __vitrina_ctor_1() -> Self {
        Self::__vitrina_ctor_1_build(
          {
            use other::Node::{self};
            Node::N
          },
          Self::DEFAULT_LIMIT,
          Node::INIT_VAL,
          Self::__vitrina_ctor_1_3(),
          Node::convert(7),
        )
      }

      #[must_use]
      pub fn preset() -> Self {
        Self::__vitrina_ctor_1()
      }

      #[must_use]
      pub fn grouped(&self) -> usize {
        #[allow(deprecated)]
        let __vitrina_dep = self.grouped;
        __vitrina_dep
      }

      #[must_use]
      pub fn limit(&self) -> usize {
        #[allow(deprecated)]
        let __vitrina_dep = self.limit;
        __vitrina_dep
      }

      #[must_use]
      pub fn raw_default(&self) -> usize {
        #[allow(deprecated)]
        let __vitrina_dep = self.raw_default;
        __vitrina_dep
      }

      #[must_use]
      pub fn by_path(&self) -> usize {
        #[allow(deprecated)]
        let __vitrina_dep = self.by_path;
        __vitrina_dep
      }

      #[must_use]
      #[allow(deprecated)]
      pub fn converted(&self) -> usize {
        Node::pin_view(
          #[allow(deprecated)]
          &self.converted,
        )
      }

      #[allow(deprecated)]
      pub fn set_converted(&mut self, __vitrina_value: usize) -> &mut Self {
        let __vitrina_rhs = Node::convert(__vitrina_value);
        #[allow(deprecated)]
        {
          self.converted = __vitrina_rhs;
        }
        self
      }

      #[must_use]
      #[allow(deprecated)]
      pub fn with_converted(mut self, __vitrina_value: usize) -> Self {
        let __vitrina_rhs = Node::convert(__vitrina_value);
        #[allow(deprecated)]
        {
          self.converted = __vitrina_rhs;
        }
        self
      }

      #[inline(always)]
      #[allow(deprecated)]
      fn __vitrina_default_0() -> usize {
        use other::Node::{self as Other};
        Node::N + Other::N
      }

      #[inline(always)]
      #[allow(deprecated)]
      fn __vitrina_default_2() -> usize {
        Node::RAW
      }

      #[inline(always)]
      #[allow(deprecated)]
      fn __vitrina_default_3() -> usize {
        Node::make_limit()
      }

      #[inline(always)]
      #[allow(deprecated)]
      fn __vitrina_default_4() -> usize {
        Node::convert(1)
      }
    }

    impl ::core::default::Default for __VitrinaItem {
      fn default() -> Self {
        Self {
          #[allow(deprecated)]
          grouped: Self::__vitrina_default_0(),
          #[allow(deprecated)]
          limit: Self::DEFAULT_LIMIT,
          #[allow(deprecated)]
          raw_default: Self::__vitrina_default_2(),
          #[allow(deprecated)]
          by_path: Self::__vitrina_default_3(),
          #[allow(deprecated)]
          converted: Self::__vitrina_default_4(),
        }
      }
    }
  };

  #[test]
  #[allow(deprecated)]
  fn grouped_imports_and_deprecated_helpers_preserve_values() {
    let mut n = Node::new([0_u8; 2], 3);
    assert_eq!(n.grouped(), 2);
    assert_eq!(Node::default_limit(), 14);
    assert_eq!(n.limit(), 14);
    assert_eq!(n.raw_default(), 20);
    assert_eq!(n.by_path(), 40);
    assert_eq!(n.converted(), 9);
    n.set_converted(10);
    assert_eq!(n.converted(), 16);
    n = n.with_converted(20);
    assert_eq!(n.converted(), 26);

    let preset = Node::preset();
    assert_eq!(preset.grouped(), 2);
    assert_eq!(preset.raw_default(), 30);
    assert_eq!(preset.converted(), 13);

    let def = Node::default();
    assert_eq!(def.grouped(), 3);
    assert_eq!(def.limit(), 14);
    assert_eq!(def.raw_default(), 20);
    assert_eq!(def.by_path(), 40);
    assert_eq!(def.converted(), 7);
  }
}

mod map_and_members_tables_with_stated_types {
  type F = ::std::collections::HashMap<String, u32>;
  type G = ::std::collections::BTreeSet<String>;

  include!("map_and_members_tables_with_stated_types.rs");

  #[test]
  fn every_row_of_both_tables() {
    let s = S {
      scores: F::new(),
      tags: G::new(),
    };
    let mut s = s
      .with_score(String::from("a"), 1)
      .with_tag(String::from("t"));
    assert_eq!(s.insert_score(String::from("b"), 2), None);
    assert_eq!(s.insert_score(String::from("b"), 3), Some(2));
    assert!(s.insert_tag(String::from("u")));
    assert!(!s.insert_tag(String::from("u")));
    assert_eq!((s.scores_len(), s.tags_len()), (2, 2));
    assert!(!s.scores_is_empty());
    assert!(!s.tags_is_empty());

    // A lookup takes any form the key borrows as.
    let owned = String::from("a");
    assert_eq!(s.get_score("a"), Some(&1));
    assert_eq!(s.get_score(&owned), Some(&1));
    if let Some(score) = s.get_score_mut("a") {
      *score += 10;
    }
    assert!(s.contains_score("a"));
    assert!(!s.contains_score("z"));
    assert!(s.contains_tag("t"));
    assert!(!s.contains_tag("z"));

    s.scores_extend([(String::from("c"), 4)])
      .scores_retain(|key, value| {
        *value += 1;
        key != "b"
      });
    s.tags_extend([String::from("v")])
      .tags_retain(|tag| tag != "u");
    assert_eq!(s.remove_score("a"), Some(12));
    assert_eq!(s.remove_score("a"), None);
    assert!(s.remove_tag("t"));
    assert!(!s.remove_tag("t"));
    assert_eq!(s.get_score("c"), Some(&5));
    assert_eq!(s.take_scores().len(), 1);
    assert_eq!(s.take_tags().len(), 1);

    s.insert_score(String::from("d"), 6);
    s.insert_tag(String::from("d"));
    s.clear_scores().clear_tags();
    assert!(s.scores_is_empty());
    assert!(s.tags_is_empty());
    let s = s
      .with_score(String::from("e"), 7)
      .with_tag(String::from("e"))
      .without_scores()
      .without_tags();
    assert!(s.scores.is_empty());
    assert!(s.tags.is_empty());
  }
}

mod map_and_members_tables_without_stated_types {
  type F = ::std::collections::HashMap<String, u32>;
  type G = ::std::collections::BTreeSet<String>;

  include!("map_and_members_tables_without_stated_types.rs");

  #[test]
  fn every_row_names_the_shape_traits_aliases() {
    let mut s = S {
      scores: F::new(),
      tags: G::new(),
    }
    .with_score(String::from("a"), 1)
    .with_tag(String::from("t"));
    let key: ::vitrina::Key<F> = String::from("b");
    let value: ::vitrina::Value<F> = 2;
    assert_eq!(s.insert_score(key, value), None);
    let member: ::vitrina::Member<G> = String::from("u");
    assert!(s.insert_tag(member));
    assert_eq!((s.scores_len(), s.tags_len()), (2, 2));
    assert!(!s.scores_is_empty());
    assert!(!s.tags_is_empty());
    assert_eq!(s.get_score("a"), Some(&1));
    *s.get_score_mut("b").unwrap() += 1;
    assert!(s.contains_score("b"));
    assert!(s.contains_tag("u"));
    s.scores_extend([(String::from("c"), 3)])
      .scores_retain(|key, _| key != "a");
    s.tags_extend([String::from("v")])
      .tags_retain(|tag| tag != "t");
    assert_eq!(s.remove_score("b"), Some(3));
    assert!(s.remove_tag("u"));
    assert_eq!(s.take_scores().len(), 1);
    assert_eq!(s.take_tags().len(), 1);
    s.clear_scores().clear_tags();
    let s = s.without_scores().without_tags();
    assert!(s.scores.is_empty());
    assert!(s.tags.is_empty());
  }
}

mod map_and_members_tables_without_item {
  type F = ::std::collections::HashMap<String, u32>;
  type G = ::std::collections::BTreeSet<String>;

  include!("map_and_members_tables_without_item.rs");

  #[test]
  fn every_row_is_named_after_the_field() {
    let mut s = S {
      scores: F::new(),
      tags: G::new(),
    };
    assert!(s.scores_is_empty());
    assert!(s.tags_is_empty());
    assert_eq!(s.scores_insert(String::from("a"), 1), None);
    assert!(s.tags_insert(String::from("t")));
    s.scores_extend([(String::from("b"), 2)])
      .scores_retain(|_, value| *value > 0);
    s.tags_extend([String::from("u")])
      .tags_retain(|tag| !tag.is_empty());
    assert_eq!((s.scores_len(), s.tags_len()), (2, 2));
    assert_eq!(s.scores_get("a"), Some(&1));
    *s.scores_get_mut("a").unwrap() += 1;
    assert!(s.scores_contains_key("a"));
    assert!(s.tags_contains("t"));
    assert_eq!(s.scores_remove("a"), Some(2));
    assert!(s.tags_remove("t"));
    assert_eq!(s.take_scores().len(), 1);
    assert_eq!(s.take_tags().len(), 1);
  }
}

mod map_and_members_rows_bind_their_stated_types {
  use std::collections::{BTreeSet, HashMap};

  include!("map_and_members_rows_bind_their_stated_types.rs");

  // A key with none of its maps' bounds: the rows exist where the bounds hold, and the item is a
  // type for any key.
  struct NoHash;

  fn any_key(_: &S<NoHash, u32>) {}

  #[test]
  fn the_item_is_a_type_for_any_key() {
    let s: S<NoHash, u32> = S {
      m: HashMap::new(),
      s: BTreeSet::new(),
    };
    let _key = NoHash;
    any_key(&s);
  }

  #[test]
  fn every_row_binds_the_types_it_states() {
    let s: S<String, u32> = S {
      m: HashMap::new(),
      s: BTreeSet::new(),
    };
    let mut s = s
      .with_entry(String::from("a"), 1)
      .with_member(String::from("a"));
    assert_eq!(s.insert_entry(String::from("b"), 2), None);
    assert!(s.insert_member(String::from("b")));
    assert_eq!((s.m_len(), s.s_len()), (2, 2));
    assert!(!s.m_is_empty());
    assert!(!s.s_is_empty());
    assert_eq!(s.get_entry("a"), Some(&1));
    if let Some(value) = s.get_entry_mut("b") {
      *value += 1;
    }
    assert!(s.contains_entry("b"));
    assert!(s.contains_member("b"));
    s.m_extend([(String::from("c"), 4)])
      .m_retain(|key, _| key != "a");
    s.s_extend([String::from("c")])
      .s_retain(|member| member != "a");
    assert_eq!(s.remove_entry("b"), Some(3));
    assert!(s.remove_member("b"));
    assert_eq!(s.take_m().len(), 1);
    assert_eq!(s.take_s().len(), 1);
    s.insert_entry(String::from("d"), 5);
    s.clear_m().clear_s();
    let s = s.without_m().without_s();
    assert!(s.m.is_empty());
    assert!(s.s.is_empty());
  }
}

mod table_stated_types_accept_equal_lifetimes {
  use std::{
    collections::{BTreeMap, BTreeSet},
    marker::PhantomData,
  };

  include!("table_stated_types_accept_equal_lifetimes.rs");

  fn insert_crossed<'s>(key: &'s str, value: &'s str) {
    let mut s: S<'s, 's, BTreeMap<&'s str, &'s str>> = S {
      map: BTreeMap::new(),
      set: BTreeSet::new(),
      marker: PhantomData,
    };
    assert_eq!(s.insert_entry(key, value), None);
    assert_eq!(s.map.get(key), Some(&value));
  }

  #[test]
  fn equal_lifetimes_and_static_members_work() {
    let key = String::from("key");
    let value = String::from("value");
    insert_crossed(&key, &value);

    let mut s: S<'static, 'static, BTreeMap<&'static str, &'static str>> = S {
      map: BTreeMap::new(),
      set: BTreeSet::new(),
      marker: PhantomData,
    };
    assert!(s.insert_member("member"));
    assert!(s.set.contains("member"));
  }
}

#[allow(clippy::type_complexity)]
mod table_references_preserve_outlives_requirements {
  use std::{collections::BTreeMap, marker::PhantomData};

  include!("table_references_preserve_outlives_requirements.rs");

  type Map<V> = BTreeMap<u8, V>;

  fn use_references<'a, 'b>(value: &'a u8, nested: &'a &'b u8) {
    let mut s: S<
      'a,
      'b,
      u8,
      Map<&'a u8>,
      Map<(&'a u8, &'a u8, &'a &'b u8)>,
      Map<fn(&'static u8)>,
      Map<fn(&'a u8)>,
    > = S {
      direct: Map::new(),
      nested: Map::new(),
      callback: Map::new(),
      free: Map::new(),
      marker: PhantomData,
    };
    assert!(s.insert_direct(1, value).is_none());
    assert!(s.insert_nested(1, (value, value, nested)).is_none());
    assert!(s.insert_callback(1, |_| ()).is_none());
    assert!(s.insert_free(1, |_| ()).is_none());
    assert_eq!(s.direct_len(), 1);
  }

  fn len_without_a_bound_on_t<'a>(s: &S<'a, 'a, &str, Map<u8>, (), (), ()>) -> usize {
    s.direct_len()
  }

  #[test]
  fn references_and_unrelated_rows_work() {
    let value = 7;
    let inner = &value;
    use_references(&value, &inner);

    fn with_short_value<'short>(value: &'short str) -> usize {
      let s: S<'static, 'static, &'short str, Map<u8>, (), (), ()> = S {
        direct: Map::new(),
        nested: (),
        callback: (),
        free: (),
        marker: PhantomData,
      };
      assert!(!value.is_empty());
      len_without_a_bound_on_t(&s)
    }

    let value = String::from("short");
    assert_eq!(with_short_value(&value), 0);
  }
}

#[allow(clippy::type_complexity)]
mod map_and_members_rows_on_a_non_null_key {
  use std::collections::{BTreeSet, HashMap};

  pub enum Scope {}

  impl ::vitrina::Nullness<Scope> for String {
    type NonNull = Self;
  }

  include!("map_and_members_rows_on_a_non_null_key.rs");

  fn exercise<K: ::vitrina::Nullness<Scope, NonNull = String>>() {
    let s: S<K, u32> = S {
      m: HashMap::new(),
      s: BTreeSet::new(),
      __phantom: ::core::marker::PhantomData,
    };
    let mut s = s
      .with_entry(String::from("a"), 1)
      .with_member(String::from("a"));
    assert_eq!(s.insert_entry(String::from("b"), 2), None);
    assert!(s.insert_member(String::from("b")));
    assert_eq!((s.m_len(), s.s_len()), (2, 2));
    assert!(!s.m_is_empty());
    assert!(!s.s_is_empty());
    assert_eq!(s.get_entry("a"), Some(&1));
    *s.get_entry_mut("a").unwrap() += 1;
    assert!(s.contains_entry("a"));
    assert!(s.contains_member("a"));
    s.m_extend([(String::from("c"), 3)])
      .m_retain(|key, _| key != "b");
    s.s_extend([String::from("c")])
      .s_retain(|member| member != "b");
    assert_eq!(s.remove_entry("a"), Some(2));
    assert!(s.remove_member("a"));
    assert_eq!(s.take_m().len(), 1);
    assert_eq!(s.take_s().len(), 1);
  }

  #[test]
  fn a_nullable_and_a_non_null_argument_take_the_non_null_key() {
    // `S<String>` in the schema, and `S<String!>`: the key is a `String` in both.
    exercise::<Option<String>>();
    exercise::<String>();
  }
}

mod a_map_on_a_field_that_names_only_a_lifetime {
  use std::collections::HashMap;

  include!("a_map_on_a_field_that_names_only_a_lifetime.rs");

  #[test]
  fn every_row_binds_its_borrowed_key() {
    let text = String::from("one two");
    let (one, two) = text.split_at(3);
    let mut s = S {
      words: HashMap::new(),
    }
    .with_word(one, 1);
    assert_eq!(s.insert_word(two.trim(), 2), None);
    assert_eq!(s.words_len(), 2);
    assert!(!s.words_is_empty());
    assert_eq!(s.get_word("one"), Some(&1));
    *s.get_word_mut("two").unwrap() += 1;
    assert!(s.contains_word("two"));
    s.words_extend([("three", 3)])
      .words_retain(|word, _| *word != "one");
    assert_eq!(s.remove_word("two"), Some(3));
    assert_eq!(s.take_words().len(), 1);
  }
}

mod map_and_members_rows_bound_sized_every_type_they_name {
  use std::collections::{BTreeSet, HashMap};

  include!("map_and_members_rows_bound_sized_every_type_they_name.rs");

  #[test]
  fn every_row_exists_for_sized_parameters() {
    // `T`, `K` and `V` are `?Sized` on the item: a row that names one is bounded `Sized`.
    let s: S<String, String, u32, BTreeSet<String>, HashMap<String, u32>> = S {
      tags: BTreeSet::new(),
      index: HashMap::new(),
      __phantom: ::core::marker::PhantomData,
    };
    let mut s = s
      .with_tag(String::from("a"))
      .with_entry(String::from("a"), 1);
    assert!(s.insert_tag(String::from("b")));
    assert_eq!(s.insert_entry(String::from("b"), 2), None);
    assert_eq!((s.tags_len(), s.index_len()), (2, 2));
    assert!(!s.tags_is_empty());
    assert!(!s.index_is_empty());
    assert!(s.contains_tag("a"));
    assert!(s.contains_entry("a"));
    assert_eq!(s.get_entry("a"), Some(&1));
    *s.get_entry_mut("b").unwrap() += 1;
    s.tags_extend([String::from("c")])
      .tags_retain(|tag| tag != "c");
    s.index_extend([(String::from("c"), 3)])
      .index_retain(|key, _| key != "c");
    assert!(s.remove_tag("a"));
    assert_eq!(s.remove_entry("b"), Some(3));
    assert_eq!(s.take_tags().len(), 1);
    assert_eq!(s.take_index().len(), 1);
    s.insert_tag(String::from("d"));
    s.insert_entry(String::from("d"), 4);
    s.clear_tags().clear_index();
    let s = s
      .with_tag(String::from("e"))
      .with_entry(String::from("e"), 5)
      .without_tags()
      .without_index();
    assert!(s.tags.is_empty());
    assert!(s.index.is_empty());
  }
}

mod map_and_members_rows_bound_sized_a_stated_unsized_parameter {
  use std::collections::{BTreeMap, HashSet};

  include!("map_and_members_rows_bound_sized_a_stated_unsized_parameter.rs");

  fn forward<T: ?Sized, K, V, B, M>(value: &mut S<T, K, V, B, M>, key: K, item: V) -> Option<V>
  where
    B: ::vitrina::Set<Member = T>,
    M: ::vitrina::Mapping<Key = K, Value = V>,
  {
    value.insert_entry(key, item)
  }

  #[test]
  fn every_row_binds_and_bounds_its_stated_parameters() {
    let s: S<String, u32, String, HashSet<String>, BTreeMap<u32, String>> = S {
      tags: HashSet::new(),
      index: BTreeMap::new(),
      __phantom: ::core::marker::PhantomData,
    };
    let mut s = s
      .with_tag(String::from("a"))
      .with_entry(1, String::from("a"));
    assert!(s.insert_tag(String::from("b")));
    assert_eq!(s.insert_entry(2, String::from("b")), None);
    assert_eq!((s.tags_len(), s.index_len()), (2, 2));
    assert!(!s.tags_is_empty());
    assert!(!s.index_is_empty());
    assert!(s.contains_tag("b"));
    assert!(s.contains_entry(&2));
    assert_eq!(s.get_entry(&1).map(String::as_str), Some("a"));
    s.get_entry_mut(&2).unwrap().push('!');
    s.tags_extend([String::from("c")])
      .tags_retain(|tag| tag != "c");
    s.index_extend([(3, String::from("c"))])
      .index_retain(|key, _| *key != 3);
    assert!(s.remove_tag("a"));
    assert_eq!(s.remove_entry(&2).as_deref(), Some("b!"));
    assert_eq!(s.take_tags().len(), 1);
    assert_eq!(s.take_index().len(), 1);
  }

  #[test]
  fn generic_forwarding_also_works_when_key_and_value_are_equal() {
    let mut s: S<String, u8, u8, HashSet<String>, BTreeMap<u8, u8>> = S {
      tags: HashSet::new(),
      index: BTreeMap::new(),
      __phantom: ::core::marker::PhantomData,
    };
    assert_eq!(forward(&mut s, 1, 2), None);
    assert_eq!(forward(&mut s, 1, 3), Some(2));
  }
}

mod a_stated_own_projection_is_left_out_of_the_clause {
  use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

  include!("a_stated_own_projection_is_left_out_of_the_clause.rs");

  type Own = S<HashMap<String, u32>, BTreeMap<u32, u32>, BTreeSet<String>, HashSet<String>>;

  #[test]
  fn every_row_on_a_stated_own_projection() {
    // Each stated type but `n`'s key and `d`'s key is the field's own projection, written
    // through the runtime's path, as a qualified path or as the runtime's alias.
    let mut s: Own = S {
      m: HashMap::new(),
      n: BTreeMap::new(),
      b: BTreeSet::new(),
      c: HashSet::new(),
      d: HashMap::new(),
    };
    assert_eq!(s.insert_entry(String::from("a"), 1), None);
    assert_eq!(s.insert_pair(1, 2), None);
    assert!(s.insert_tag(String::from("a")));
    assert!(s.insert_label(String::from("a")));
    assert_eq!(s.insert_score(String::from("a"), 3), None);
    let mut s = s
      .with_entry(String::from("b"), 4)
      .with_pair(2, 5)
      .with_tag(String::from("b"))
      .with_label(String::from("b"))
      .with_score(String::from("b"), 6);
    assert_eq!(
      (s.m_len(), s.n_len(), s.b_len(), s.c_len(), s.d_len()),
      (2, 2, 2, 2, 2)
    );
    assert!(!(s.m_is_empty() || s.n_is_empty() || s.b_is_empty() || s.c_is_empty()));
    assert!(!s.d_is_empty());
    assert_eq!(s.get_entry("a"), Some(&1));
    assert_eq!(s.get_pair(&1), Some(&2));
    assert_eq!(s.get_score("a"), Some(&3));
    *s.get_entry_mut("a").unwrap() += 10;
    *s.get_pair_mut(&1).unwrap() += 10;
    *s.get_score_mut("a").unwrap() += 10;
    assert!(s.contains_entry("b") && s.contains_pair(&2) && s.contains_score("b"));
    assert!(s.contains_tag("b") && s.contains_label("b"));
    s.m_extend([(String::from("c"), 7)])
      .n_extend([(3, 8)])
      .b_extend([String::from("c")])
      .c_extend([String::from("c")])
      .d_extend([(String::from("c"), 9)]);
    s.m_retain(|key, _| key != "c")
      .n_retain(|key, _| *key != 3)
      .b_retain(|tag| tag != "c")
      .c_retain(|label| label != "c")
      .d_retain(|key, _| key != "c");
    assert_eq!(s.remove_entry("a"), Some(11));
    assert_eq!(s.remove_pair(&1), Some(12));
    assert_eq!(s.remove_score("a"), Some(13));
    assert!(s.remove_tag("a") && s.remove_label("a"));
    assert_eq!(s.take_m().len(), 1);
    assert_eq!(s.take_n().len(), 1);
    assert_eq!(s.take_b().len(), 1);
    assert_eq!(s.take_c().len(), 1);
    assert_eq!(s.take_d().len(), 1);
  }
}

mod concrete_storage_binds_a_stated_type_that_names_a_parameter {
  use std::collections::{BTreeSet, HashMap};

  include!("concrete_storage_binds_a_stated_type_that_names_a_parameter.rs");

  // The rows exist where `T` is the storage's type; the item is a type for any `T`.
  fn any_other(_: &S<String>) {}

  #[test]
  fn the_item_is_a_type_for_any_parameter() {
    any_other(&S {
      data: HashMap::new(),
      tags: BTreeSet::new(),
      other: String::new(),
    });
  }

  #[test]
  fn every_row_exists_where_the_parameter_is_the_storage_type() {
    let h: S<usize> = S {
      data: HashMap::new(),
      tags: BTreeSet::new(),
      other: 0,
    };
    let mut h = h.with_entry(String::from("a"), 1).with_tag(1);
    assert_eq!(h.insert_entry(String::from("b"), 2), None);
    assert!(h.insert_tag(2));
    assert_eq!((h.data_len(), h.tags_len()), (2, 2));
    assert!(!h.data_is_empty());
    assert!(!h.tags_is_empty());
    assert_eq!(h.get_entry("a"), Some(&1));
    *h.get_entry_mut("b").unwrap() += 1;
    assert!(h.contains_entry("b"));
    assert!(h.contains_tag(&2));
    h.data_extend([(String::from("c"), 3)])
      .data_retain(|key, _| key != "c");
    h.tags_extend([3]).tags_retain(|tag| *tag != 3);
    assert_eq!(h.remove_entry("b"), Some(3));
    assert!(h.remove_tag(&2));
    assert_eq!(h.take_data().len(), 1);
    assert_eq!(h.take_tags().len(), 1);
    assert_eq!(h.other, 0);
  }
}

mod an_ordinary_spelling_of_a_projection_is_bound {
  use std::collections::BTreeMap;

  // A trait of the user's that shares `Mapping`'s name: the stated type is bound as any other.
  mod other {
    pub trait Mapping {
      type Value;
    }

    impl<K, V> Mapping for std::collections::BTreeMap<K, V> {
      type Value = V;
    }
  }

  include!("an_ordinary_spelling_of_a_projection_is_bound.rs");

  #[test]
  fn every_row_binds_the_other_trait_s_projection() {
    let s: S<BTreeMap<String, u32>> = S { m: BTreeMap::new() };
    let mut s = s.with_entry(String::from("a"), 1);
    assert_eq!(s.insert_entry(String::from("b"), 2), None);
    assert_eq!((s.m_len(), s.m_is_empty()), (2, false));
    assert_eq!(s.get_entry("a"), Some(&1));
    *s.get_entry_mut("b").unwrap() += 1;
    assert!(s.contains_entry("b"));
    s.m_extend([(String::from("c"), 4)])
      .m_retain(|key, _| key != "c");
    assert_eq!(s.remove_entry("b"), Some(3));
    assert_eq!(s.take_m().len(), 1);
  }
}

mod an_array_stated_type_bounds_its_element {
  use std::collections::{BTreeMap, BTreeSet};

  include!("an_array_stated_type_bounds_its_element.rs");

  #[test]
  fn every_row_exists_for_a_sized_element() {
    // `T` is `?Sized` on the item, and `[T; 2]` needs it `Sized` wherever it is written.
    let s: S<u8, BTreeMap<u32, [u8; 2]>, BTreeSet<[u8; 2]>> = S {
      m: BTreeMap::new(),
      s: BTreeSet::new(),
      __phantom: ::core::marker::PhantomData,
    };
    let mut s = s.with_entry(1, [1, 2]).with_tag([1, 2]);
    assert_eq!(s.insert_entry(2, [3, 4]), None);
    assert!(s.insert_tag([3, 4]));
    assert_eq!((s.m_len(), s.s_len()), (2, 2));
    assert!(!s.m_is_empty() && !s.s_is_empty());
    assert_eq!(s.get_entry(&1), Some(&[1, 2]));
    s.get_entry_mut(&2).unwrap()[0] = 5;
    assert!(s.contains_entry(&2) && s.contains_tag(&[3, 4]));
    s.m_extend([(3, [6, 7])]).m_retain(|key, _| *key != 3);
    s.s_extend([[6, 7]]).s_retain(|tag| tag[0] != 6);
    assert_eq!(s.remove_entry(&2), Some([5, 4]));
    assert!(s.remove_tag(&[3, 4]));
    assert_eq!(s.take_m().len(), 1);
    assert_eq!(s.take_s().len(), 1);
  }
}

mod concrete_storage_bounds_the_type_its_equality_gives {
  use std::collections::{BTreeMap, BTreeSet};

  include!("concrete_storage_bounds_the_type_its_equality_gives.rs");

  #[test]
  fn every_row_exists_for_the_storage_s_types() {
    // The where-clause equates the storage's value and member with `?Sized` parameters: the rows
    // bound those, and the projections, which name no parameter, are not bounded themselves.
    let s: S<u8, u8> = S {
      m: BTreeMap::new(),
      s: BTreeSet::new(),
      __phantom: ::core::marker::PhantomData,
    };
    let mut s = s.with_entry(1, 1).with_tag(1);
    assert_eq!(s.insert_entry(2, 2), None);
    assert!(s.insert_tag(2));
    assert_eq!((s.m_len(), s.s_len()), (2, 2));
    assert!(!s.m_is_empty() && !s.s_is_empty());
    assert_eq!(s.get_entry(&1), Some(&1));
    *s.get_entry_mut(&2).unwrap() += 1;
    assert!(s.contains_entry(&2) && s.contains_tag(&2));
    s.m_extend([(3, 3)]).m_retain(|key, _| *key != 3);
    s.s_extend([3]).s_retain(|tag| *tag != 3);
    assert_eq!(s.remove_entry(&2), Some(3));
    assert!(s.remove_tag(&2));
    assert_eq!(s.take_m().len(), 1);
    assert_eq!(s.take_s().len(), 1);
  }
}

mod lifetime_only_storage_bounds_its_projection_sized {
  use std::collections::{BTreeMap, BTreeSet};

  include!("lifetime_only_storage_bounds_its_projection_sized.rs");

  #[test]
  fn every_row_exists_for_the_storage_s_types() {
    // The storage names only `'a`, and the where-clause equates its value and member with
    // `?Sized` parameters: the projections are bounded, and normalise to those parameters.
    let s: S<'static, &'static str, u32> = S {
      m: BTreeMap::new(),
      s: BTreeSet::new(),
      __phantom: ::core::marker::PhantomData,
    };
    let mut s = s.with_entry("a", 1).with_tag("a");
    assert_eq!(s.insert_entry("b", 2), None);
    assert!(s.insert_tag("b"));
    assert_eq!((s.m_len(), s.s_len()), (2, 2));
    assert!(!s.m_is_empty() && !s.s_is_empty());
    assert_eq!(s.get_entry("a"), Some(&1));
    *s.get_entry_mut("b").unwrap() += 1;
    assert!(s.contains_entry("b") && s.contains_tag("b"));
    s.m_extend([("c", 3)]).m_retain(|key, _| *key != "c");
    s.s_extend(["c"]).s_retain(|tag| *tag != "c");
    assert_eq!(s.remove_entry("b"), Some(3));
    assert!(s.remove_tag("b"));
    assert_eq!(s.take_m().len(), 1);
    assert_eq!(s.take_s().len(), 1);
  }
}

// The stated types are what a user might write: `&Box<[T]>` and the long function pointers are
// theirs, as the lints on them are.
mod a_nested_element_is_bound_sized {
  #![allow(clippy::borrowed_box, clippy::type_complexity)]

  use std::collections::{BTreeMap, BTreeSet};

  // A type whose last field may be unsized, as `T` may be.
  pub struct W<'a, T: ?Sized>(&'a (), T);

  include!("a_nested_element_is_bound_sized.rs");

  fn first(pair: [u8; 2]) -> u8 {
    pair[0]
  }

  fn second(pair: [u8; 2]) -> u8 {
    pair[1]
  }

  fn ignore(_: [W<'_, u8>; 2]) {}

  #[test]
  fn every_row_exists_for_a_sized_element() {
    // `T` is `?Sized` on the item, and `[T]` and `[T; 2]` need it `Sized` wherever they nest.
    type Pair = fn([W<'_, u8>; 2]);
    let s: S<u8, BTreeMap<u32, Box<[u8]>>, BTreeSet<fn([u8; 2]) -> u8>, BTreeMap<u32, Pair>> = S {
      m: BTreeMap::new(),
      s: BTreeSet::new(),
      n: BTreeMap::new(),
      __phantom: ::core::marker::PhantomData,
    };
    let mut s = s
      .with_entry(1, Box::from([1]))
      .with_tag(first)
      .with_pair(1, ignore);
    assert_eq!(s.insert_entry(2, Box::from([2, 3])), None);
    assert!(s.insert_tag(second));
    assert!(s.insert_pair(2, ignore).is_none());
    assert_eq!((s.m_len(), s.s_len(), s.n_len()), (2, 2, 2));
    assert!(!s.m_is_empty() && !s.s_is_empty() && !s.n_is_empty());
    assert_eq!(s.get_entry(&1).map(|value| &value[..]), Some(&[1][..]));
    s.get_entry_mut(&2).unwrap()[0] = 4;
    assert!(s.get_pair(&1).is_some() && s.get_pair_mut(&2).is_some());
    assert!(s.contains_entry(&2) && s.contains_pair(&2));
    assert!(s.contains_tag(&(first as fn([u8; 2]) -> u8)));
    s.m_extend([(3, Box::from([5]))])
      .m_retain(|key, _| *key != 3);
    s.s_extend([first as fn([u8; 2]) -> u8]).s_retain(|_| true);
    s.n_extend([(3, ignore as Pair)])
      .n_retain(|key, _| *key != 3);
    assert_eq!(s.remove_entry(&2).as_deref(), Some(&[4, 3][..]));
    assert!(s.remove_tag(&(second as fn([u8; 2]) -> u8)));
    assert!(s.remove_pair(&2).is_some());
    assert_eq!(
      (s.take_m().len(), s.take_s().len(), s.take_n().len()),
      (1, 1, 1)
    );
  }
}

mod parenthesized_trait_arguments_bound_nonfinal_elements {
  #![allow(clippy::type_complexity)]

  use core::ops::Fn as Callback;
  use std::collections::BTreeMap;

  include!("parenthesized_trait_arguments_bound_nonfinal_elements.rs");

  fn bare(_: u8, _: u8) {}

  #[test]
  fn named_rows_exist_for_sized_arguments() {
    type Pair = Box<dyn Fn(u8, u8)>;
    type TripleMut = Box<dyn FnMut(u8, u8, u16)>;
    type Once = Box<dyn FnOnce(u8, u8)>;
    type Nested = Box<dyn Fn(u8, [u8; 2]) -> [u8; 2]>;
    type Bare = fn(u8, u8);
    type M<T> = BTreeMap<u8, T>;
    let mut s: S<u8, M<Pair>, M<TripleMut>, M<Once>, M<Pair>, M<Pair>, M<Nested>, M<Bare>> = S {
      first: M::new(),
      middle: M::new(),
      once: M::new(),
      alias: M::new(),
      last: M::new(),
      nested: M::new(),
      bare: M::new(),
      marker: ::core::marker::PhantomData,
    };
    assert!(s.insert_first(1, Box::new(|_, _| {})).is_none());
    assert!(s.insert_middle(1, Box::new(|_, _, _| {})).is_none());
    assert!(s.insert_once(1, Box::new(|_, _| {})).is_none());
    assert!(s.insert_alias(1, Box::new(|_, _| {})).is_none());
    assert!(s.insert_last(1, Box::new(|_, _| {})).is_none());
    assert!(s.insert_nested(1, Box::new(|_, values| values)).is_none());
    assert!(s.insert_bare(1, bare).is_none());
    assert_eq!(s.take_first().len(), 1);
    assert_eq!(s.take_middle().len(), 1);
    assert_eq!(s.take_once().len(), 1);
    assert_eq!(s.take_alias().len(), 1);
    assert_eq!(s.take_last().len(), 1);
    assert_eq!(s.take_nested().len(), 1);
    assert_eq!(s.take_bare().len(), 1);

    // The struct itself need not constrain `T` to `Sized`.
    let _: Option<S<str, (), (), (), (), (), (), ()>> = None;
  }
}

mod equality_bounds_keep_the_original_types_and_closed_binders {
  #![allow(non_camel_case_types, clippy::type_complexity)]
  #![allow(
    single_use_lifetimes,
    reason = "the fixture tests preservation of an explicit binder and raw lifetime"
  )]

  use std::collections::{BTreeMap, BTreeSet};

  pub struct W<'a, T: ?Sized>(&'a (), T);

  include!("equality_bounds_keep_the_original_types_and_closed_binders.rs");

  fn f(_: [W<'_, u8>; 2]) {}

  #[test]
  fn original_rhs_types_compile_and_the_rows_work() {
    let mut s: S<u8, u8> = S {
      m: BTreeMap::new(),
      s: BTreeSet::new(),
      n: BTreeSet::new(),
      marker: ::core::marker::PhantomData,
    };
    assert!(s.insert_entry(1, Box::new(|_| {})).is_none());
    assert!(s.insert_member(1));
    assert!(s.insert_function(f));
    assert_eq!(s.take_m().len(), 1);
    assert_eq!(s.take_s().len(), 1);
    assert_eq!(s.take_n().len(), 1);
  }
}

mod projections_match_grouped_lengths_raw_and_elided_lifetimes {
  #![allow(unused_parens)]

  use std::collections::{BTreeMap, BTreeSet};

  include!("projections_match_grouped_lengths_raw_and_elided_lifetimes.rs");

  fn f(_: &str) {}

  #[test]
  fn equivalent_projection_spellings_do_not_form_recursive_equalities() {
    let s = S {
      s: BTreeSet::<[u8; 2]>::new(),
      words: BTreeMap::new(),
      functions: BTreeSet::new(),
    };
    let callback: fn(&str) = f;
    let mut s = s
      .with_member([0, 0])
      .with_word("b", 7)
      .with_function(callback);
    assert!(s.insert_member([1, 2]));
    assert_eq!(s.insert_word("a", 3), None);
    assert!(!s.insert_function(callback));
    assert_eq!(s.functions_len(), 1);
    assert_eq!(s.get_word("a"), Some(&3));
    *s.get_word_mut("a").unwrap() += 1;
    assert!(s.contains_word("a"));
    assert!(s.contains_member(&[1, 2]));
    assert!(s.contains_function(&callback));
    assert!(s.remove_function(&callback));
    assert!(s.functions_is_empty());
    s.s_extend([[3, 4]]).s_retain(|member| member[0] != 3);
    s.words_extend([("c", 5)])
      .words_retain(|key, _| *key != "c");
    s.functions_extend([callback]).functions_retain(|_| true);
    assert!(s.remove_member(&[0, 0]));
    assert_eq!(s.remove_word("b"), Some(7));
    assert_eq!((s.s_len(), s.words_len(), s.functions_len()), (1, 1, 1));
    assert!(!s.s_is_empty() && !s.words_is_empty() && !s.functions_is_empty());
    assert_eq!(s.take_s().len(), 1);
    assert_eq!(s.take_words().get("a"), Some(&4));
    assert_eq!(s.take_functions().len(), 1);
  }
}

mod const_spellings_match_own_map_and_set_projections {
  #![allow(unused_braces, unused_parens)]

  use std::collections::{BTreeMap, BTreeSet};

  const N: usize = 2;

  #[derive(Debug, PartialEq, Eq)]
  pub struct Tag<const LENGTH: usize>(u8);

  include!("const_spellings_match_own_map_and_set_projections.rs");

  #[test]
  fn both_rows_accept_values_with_equivalent_const_syntax() {
    let _: Option<S<str>> = None;
    let mut s: S<Tag<2>> = S {
      s: BTreeSet::new(),
      m: BTreeMap::new(),
      marker: ::core::marker::PhantomData,
    };
    assert!(s.insert_member([1, 2]));
    assert!(!s.insert_member([1, 2]));
    assert_eq!(s.insert_entry(1, Tag(3)), None);
    assert_eq!(s.insert_entry(1, Tag(4)), Some(Tag(3)));
  }
}

mod concrete_tables_with_negation_and_qualified_constants_use_equalities {
  #![allow(unused_parens)]

  use std::collections::{BTreeMap, BTreeSet};

  mod limits {
    pub const T: usize = 0;
  }

  include!("concrete_tables_with_negation_and_qualified_constants_use_equalities.rs");

  #[test]
  fn every_row_operates_on_the_concrete_storage() {
    let s: S<[u8; 0]> = S {
      s: BTreeSet::new(),
      m: BTreeMap::new(),
      marker: ::core::marker::PhantomData,
    };
    assert!(s.s_is_empty() && s.m_is_empty());
    let mut s = s.with_tag([]).with_entry(1, []);
    assert_eq!((s.s_len(), s.m_len()), (1, 1));
    assert!(!s.insert_tag([]));
    assert_eq!(s.insert_entry(2, []), None);
    assert!(s.contains_tag(&[]) && s.contains_entry(&1));
    assert_eq!(s.get_entry(&1), Some(&[]));
    assert_eq!(s.get_entry_mut(&2), Some(&mut []));
    s.s_extend([[]]).s_retain(|_| true);
    s.m_extend([(3, [])]).m_retain(|key, _| *key != 3);
    assert!(s.remove_tag(&[]));
    assert_eq!(s.remove_entry(&2), Some([]));
    s.clear_s().clear_m();
    assert!(s.s_is_empty() && s.m_is_empty());
    let mut s = s.with_tag([]).with_entry(4, []).without_s().without_m();
    assert!(s.s_is_empty() && s.m_is_empty());
    assert!(s.insert_tag([]));
    assert_eq!(s.insert_entry(5, []), None);
    assert_eq!((s.take_s().len(), s.take_m().len()), (1, 1));
  }
}

mod a_bound_of_the_field_or_the_row_equates_concrete_storage {
  use std::collections::{BTreeMap, BTreeSet};

  include!("a_bound_of_the_field_or_the_row_equates_concrete_storage.rs");

  #[test]
  fn every_row_exists_for_the_storage_s_types() {
    // The field's bound equates the map's value with `V`, and `insert`'s the set's member with
    // `T`: each row that names one of them, under that equality, bounds the parameter.
    let s: S<u8, u8> = S {
      m: BTreeMap::new(),
      s: BTreeSet::new(),
      __phantom: ::core::marker::PhantomData,
    };
    let mut s = s.with_entry(String::from("a"), 1).with_tag(1);
    assert_eq!(s.insert_entry(String::from("b"), 2), None);
    assert!(s.insert_tag(2));
    assert_eq!((s.m_len(), s.s_len()), (2, 2));
    assert!(!s.m_is_empty() && !s.s_is_empty());
    assert_eq!(s.get_entry("a"), Some(&1));
    *s.get_entry_mut("b").unwrap() += 1;
    assert!(s.contains_entry("b") && s.contains_tag(&2));
    s.m_extend([(String::from("c"), 3)])
      .m_retain(|key, _| key != "c");
    s.s_extend([3]).s_retain(|tag| *tag != 3);
    assert_eq!(s.remove_entry("b"), Some(3));
    assert!(s.remove_tag(&2));
    assert_eq!(s.take_m().len(), 1);
    assert_eq!(s.take_s().len(), 1);
  }
}

mod an_equivalent_spelling_of_an_own_projection_is_left_out {
  use std::collections::{BTreeMap, BTreeSet};

  include!("an_equivalent_spelling_of_an_own_projection_is_left_out.rs");

  fn ignore(_: u8) {}

  #[test]
  fn every_row_exists_in_any_spelling_of_the_field_s_type() {
    let s: S<u8> = S {
      s: BTreeSet::new(),
      m: BTreeMap::new(),
    };
    let callback: fn(u8) = ignore;
    let mut s = s.with_tag(callback).with_entry(1, 1);
    assert!(!s.insert_tag(callback));
    assert_eq!(s.insert_entry(2, 2), None);
    assert_eq!((s.s_len(), s.m_len()), (1, 2));
    assert!(!s.s_is_empty() && !s.m_is_empty());
    assert!(s.contains_tag(&callback));
    assert!(s.remove_tag(&callback));
    assert!(s.s_is_empty());
    assert_eq!(s.get_entry(&1), Some(&1));
    *s.get_entry_mut(&2).unwrap() += 1;
    assert!(s.contains_entry(&2));
    s.s_extend([callback]).s_retain(|_| true);
    s.m_extend([(3, 3)]).m_retain(|key, _| *key != 3);
    assert_eq!(s.remove_entry(&2), Some(3));
    assert_eq!((s.take_s().len(), s.take_m().len()), (1, 1));
  }
}

mod user_equality_supplies_nested_sized_bound {
  use std::collections::BTreeSet;

  include!("user_equality_supplies_nested_sized_bound.rs");

  #[test]
  fn the_row_accepts_the_explicit_structural_bound() {
    let mut value = S::<u8> {
      entries: BTreeSet::new(),
      marker: ::core::marker::PhantomData,
    };
    assert!(value.insert_entry([1, 2]));
    assert!(!value.insert_entry([1, 2]));
    assert_eq!(value.take_entries().len(), 1);
  }
}

mod callback_storage_through_an_alias_takes_item_and_field_bounds {
  use std::collections::{BTreeMap, BTreeSet};

  /// The callback, spelled once: the storage and every predicate on it name this alias.
  pub type Callback = fn(&str);

  include!("callback_storage_through_an_alias_takes_item_and_field_bounds.rs");

  fn ignore(_: &str) {}

  #[test]
  fn every_row_runs_beside_the_item_and_field_bounds() {
    let callback: Callback = ignore;
    let mut s = S::<u8> {
      entries: BTreeMap::new(),
      slots: BTreeMap::new(),
      members: BTreeSet::new(),
    };
    assert!(s.insert_entry(1, callback).is_none());
    let mut s = s.with_entry(2, callback);
    s.entries_extend([(3, callback)])
      .entries_retain(|_, _| true);
    assert_eq!((s.entries_len(), s.entries_is_empty()), (3, false));
    assert!(s.get_entry(&1).is_some() && s.get_entry_mut(&2).is_some());
    assert!(s.contains_entry(&3));
    assert!(s.remove_entry(&3).is_some());
    assert_eq!(s.take_entries().len(), 2);
    assert!(s.insert_slot(1, callback).is_none());
    assert!(s.get_slot(&1).is_some());
    assert!(s.insert_member((1, callback)));
    let mut s = s.with_member((2, callback));
    s.members_extend([(3, callback)]).members_retain(|_| true);
    assert_eq!((s.members_len(), s.members_is_empty()), (3, false));
    assert!(s.contains_member(&(1, callback)));
    assert!(s.remove_member(&(1, callback)));
    assert_eq!(s.take_members().len(), 2);
    s.clear_entries().clear_members();
    let s = s.without_entries().without_members();
    assert!(s.entries.is_empty() && s.members.is_empty());
  }
}

mod callback_storage_through_an_alias_takes_row_bounds {
  use std::collections::BTreeMap;

  /// The callback, spelled once: the storage and every predicate on it name this alias.
  pub type Callback = fn(&str);

  /// The type that `N::SIZE` reads while the golden's const parameter shares its name.
  pub enum N {}

  impl N {
    pub const SIZE: usize = 1;
  }

  include!("callback_storage_through_an_alias_takes_row_bounds.rs");

  #[test]
  fn row_bounds_on_alias_spelled_storage_run() {
    let mut s = S::<u8, Callback, 2> {
      arrays: BTreeMap::new(),
      copies: BTreeMap::new(),
      marker: ::core::marker::PhantomData,
    };
    assert!(s.insert_array([0], |_| ()).is_none());
    assert!(s.insert_copy(1, |_| ()).is_none());
    assert_eq!((s.arrays.len(), s.copies.len()), (1, 1));
  }
}

mod concrete_callback_storage_through_an_alias_takes_a_field_equality {
  use std::collections::BTreeMap;

  /// The callback, spelled once: the storage and every predicate on it name this alias.
  pub type Closed = fn(&u8);

  include!("concrete_callback_storage_through_an_alias_takes_a_field_equality.rs");

  fn read(_: &u8) {}

  #[test]
  fn every_row_runs_beside_the_field_equality() {
    let callback: Closed = read;
    let mut s = S::<u8> {
      closed: BTreeMap::new(),
      marker: ::core::marker::PhantomData,
    };
    assert!(s.insert_entry(1, callback).is_none());
    let mut s = s.with_entry(2, callback);
    s.closed_extend([(3, callback)]).closed_retain(|_, _| true);
    assert_eq!((s.closed_len(), s.closed_is_empty()), (3, false));
    assert!(s.get_entry(&1).is_some() && s.get_entry_mut(&2).is_some());
    assert!(s.contains_entry(&3));
    assert!(s.remove_entry(&3).is_some());
    assert_eq!(s.take_closed().len(), 2);
    s.clear_closed();
    let s = s.without_closed();
    assert!(s.closed.is_empty());
  }
}

#[allow(clippy::type_complexity)]
mod tuple_elements_bound_only_the_part_that_can_be_unsized {
  use std::collections::{BTreeMap, BTreeSet};

  include!("tuple_elements_bound_only_the_part_that_can_be_unsized.rs");

  fn filled<'s, 't>(
    first: &'s u8,
    second: &'t u8,
  ) -> S<
    's,
    't,
    u8,
    BTreeSet<((&'s u8, u8), (&'t u8, u8), ())>,
    BTreeMap<[(&'s u8, u8); 1], [(&'t u8, u8); 1]>,
  > {
    let mut s = S {
      pairs: BTreeSet::new(),
      arrays: BTreeMap::new(),
      marker: ::core::marker::PhantomData,
    };
    assert!(s.insert_pair(((first, 1), (second, 2), ())));
    assert!(s.insert_array([(first, 1)], [(second, 2)]).is_none());
    s
  }

  #[test]
  fn equal_and_distinct_lifetimes_insert() {
    let first = 1;
    let second = 2;
    let same = filled(&first, &first);
    let distinct = filled(&first, &second);
    assert_eq!((same.pairs.len(), same.arrays.len()), (1, 1));
    assert_eq!((distinct.pairs.len(), distinct.arrays.len()), (1, 1));
  }
}

#[allow(clippy::type_complexity)]
mod table_take_goes_through_the_runtime_helper {
  use std::collections::{BTreeMap, BTreeSet};

  include!("table_take_goes_through_the_runtime_helper.rs");

  fn ignore(_: &str) {}

  #[test]
  fn take_runs_beside_the_items_default_predicates() {
    let callback: fn(&str) = ignore;
    let mut s = S::<u8> {
      entries: BTreeMap::new(),
      members: BTreeSet::new(),
      fixed: BTreeMap::new(),
      items: Vec::new(),
    };
    assert!(s.insert_entry(1, callback).is_none());
    assert!(s.insert_member((1, callback)));
    assert!(s.insert_fixed(1, 2).is_none());
    s.items_push(3);
    assert_eq!(s.take_entries().len(), 1);
    assert_eq!(s.take_members().len(), 1);
    assert_eq!(s.take_fixed().len(), 1);
    assert_eq!(s.take_items(), [3]);
    assert!(s.entries.is_empty() && s.members.is_empty());
    assert!(s.fixed.is_empty() && s.items.is_empty());
  }
}

#[allow(clippy::type_complexity)]
mod negation_and_qualified_constants_name_no_parameter {
  use std::collections::BTreeMap;

  /// The constant that `self::T` reads, whose name the item's type parameter shares.
  pub const T: usize = 1;

  include!("negation_and_qualified_constants_name_no_parameter.rs");

  fn ignore(_: &str) {}

  #[test]
  fn the_rows_run_beside_the_items_mapping_predicates() {
    let callback: fn(&str) = ignore;
    let mut s = S::<u8> {
      negated: BTreeMap::new(),
      qualified: BTreeMap::new(),
      marker: ::core::marker::PhantomData,
    };
    assert!(s.insert_negated([], callback).is_none());
    assert!(s.insert_qualified([0], callback).is_none());
    let mut s = s.with_qualified([1], callback);
    s.negated_extend([([], callback)])
      .negated_retain(|_, _| true);
    s.qualified_extend([([2], callback)])
      .qualified_retain(|_, _| true);
    assert_eq!((s.negated_len(), s.qualified_len()), (1, 3));
    assert!(!s.negated_is_empty() && !s.qualified_is_empty());
    assert_eq!((s.take_negated().len(), s.take_qualified().len()), (1, 3));
    s.clear_negated().clear_qualified();
    let s = s.without_negated().without_qualified();
    assert!(s.negated.is_empty() && s.qualified.is_empty());
  }
}

mod table_take_returns_map_storage_declared_unsized {
  use std::collections::BTreeMap;

  include!("table_take_returns_map_storage_declared_unsized.rs");

  /// The storage may be unsized: the struct and its impl are a type for any `M`.
  fn by_reference(storage: &S<dyn ::core::any::Any>) -> &dyn ::core::any::Any {
    &storage.m
  }

  #[test]
  fn take_returns_sized_storage() {
    let mut s = S {
      m: BTreeMap::<u8, u8>::new(),
    };
    assert!(s.insert_entry(1, 2).is_none());
    assert!(by_reference(&s).is::<BTreeMap<u8, u8>>());
    assert_eq!(s.take_m().len(), 1);
    assert!(s.m_is_empty());
  }
}

mod table_take_returns_set_storage_declared_unsized {
  use std::collections::BTreeSet;

  include!("table_take_returns_set_storage_declared_unsized.rs");

  #[test]
  fn take_returns_sized_storage() {
    let mut s = S {
      m: BTreeSet::<u8>::new(),
    };
    assert!(s.insert_member(1));
    assert_eq!(s.take_m().len(), 1);
    assert!(s.m_is_empty());
  }
}

// The array length is R10's input as Codex wrote it: a loop that breaks at once, by design.
#[allow(clippy::type_complexity, clippy::never_loop)]
mod a_labeled_negation_names_no_parameter {
  use std::collections::BTreeMap;

  include!("a_labeled_negation_names_no_parameter.rs");

  fn ignore(_: &str) {}

  #[test]
  fn the_rows_run_beside_the_items_mapping_predicate() {
    let callback: fn(&str) = ignore;
    let mut s = S::<2> {
      labeled: BTreeMap::new(),
    };
    assert!(s.insert_labeled([], callback).is_none());
    let mut s = s.with_labeled([], callback);
    s.labeled_extend([([], callback)])
      .labeled_retain(|_, _| true);
    assert_eq!(s.labeled_len(), 1);
    assert!(!s.labeled_is_empty());
    assert_eq!(s.take_labeled().len(), 1);
    s.clear_labeled();
    let s = s.without_labeled();
    assert!(s.labeled.is_empty());
  }
}

#[allow(clippy::type_complexity)]
mod only_an_item_that_relaxes_sized_bounds_its_projections {
  use std::collections::BTreeMap;

  include!("only_an_item_that_relaxes_sized_bounds_its_projections.rs");

  fn ignore(_: &str) {}

  fn filled<'s, 't>(
    first: &'s (),
    second: &'t (),
  ) -> S<'s, 't, u8, BTreeMap<(&'s (), u8), (&'t (), u8)>> {
    let callback: fn(&str) = ignore;
    let mut s = S {
      pairs: BTreeMap::new(),
      callbacks: BTreeMap::new(),
      marker: ::core::marker::PhantomData,
    };
    assert!(s.insert_pair((first, 1), (second, 2)).is_none());
    let mut s = s.with_pair((first, 3), (second, 4));
    s.pairs_extend([((first, 5), (second, 6))])
      .pairs_retain(|_, _| true);
    assert!(s.get_pair(&(first, 1)).is_some());
    assert!(s.get_pair_mut(&(first, 3)).is_some());
    assert!(s.contains_pair(&(first, 5)));
    assert!(s.remove_pair(&(first, 5)).is_some());
    assert!(s.insert_callback((callback,), (callback,)).is_none());
    let mut s = s.with_callback((callback,), (callback,));
    s.callbacks_extend([((callback,), (callback,))])
      .callbacks_retain(|_, _| true);
    assert!(s.get_callback(&(callback,)).is_some());
    assert!(s.get_callback_mut(&(callback,)).is_some());
    assert!(s.contains_callback(&(callback,)));
    s
  }

  #[test]
  fn equal_and_distinct_lifetimes_and_callbacks_insert() {
    let (first, second) = ((), ());
    let mut same = filled(&first, &first);
    let distinct = filled(&first, &second);
    assert_eq!((same.pairs_len(), same.callbacks_len()), (2, 1));
    assert_eq!((distinct.pairs_len(), distinct.callbacks_len()), (2, 1));
    assert_eq!(
      (same.take_pairs().len(), same.take_callbacks().len()),
      (2, 1)
    );
  }
}

#[allow(clippy::type_complexity)]
mod a_wrapper_or_an_alias_takes_the_users_bound {
  use std::collections::{BTreeMap, BTreeSet};

  /// A wrapper around a lifetime and a type that may be unsized.
  #[derive(PartialEq, Eq, PartialOrd, Ord)]
  pub struct W<'x, T: ?Sized>(&'x (), T);

  /// The same pair through an alias.
  pub type A<'x, T> = (&'x (), T);

  include!("a_wrapper_or_an_alias_takes_the_users_bound.rs");

  fn filled<'s, 't>(
    first: &'s (),
    second: &'t (),
  ) -> S<'s, 't, u8, BTreeSet<(W<'s, u8>, W<'t, u8>, ())>, BTreeMap<[A<'s, u8>; 1], [A<'t, u8>; 1]>>
  {
    let mut s = S {
      pairs: BTreeSet::new(),
      arrays: BTreeMap::new(),
      marker: ::core::marker::PhantomData,
    };
    assert!(s.insert_pair((W(first, 1), W(second, 2), ())));
    let mut s = s.with_pair((W(first, 3), W(second, 4), ()));
    s.pairs_extend([(W(first, 5), W(second, 6), ())])
      .pairs_retain(|_| true);
    assert!(s.contains_pair(&(W(first, 1), W(second, 2), ())));
    assert!(s.remove_pair(&(W(first, 5), W(second, 6), ())));
    assert!(s.insert_array([(first, 1)], [(second, 2)]).is_none());
    let mut s = s.with_array([(first, 3)], [(second, 4)]);
    s.arrays_extend([([(first, 5)], [(second, 6)])])
      .arrays_retain(|_, _| true);
    assert!(s.get_array(&[(first, 1)]).is_some());
    assert!(s.get_array_mut(&[(first, 3)]).is_some());
    assert!(s.remove_array(&[(first, 5)]).is_some());
    s
  }

  #[test]
  fn equal_and_distinct_lifetimes_insert() {
    let (first, second) = ((), ());
    let same = filled(&first, &first);
    let distinct = filled(&first, &second);
    assert_eq!((same.pairs_len(), same.arrays_len()), (2, 2));
    assert_eq!((distinct.pairs_len(), distinct.arrays_len()), (2, 2));
  }
}

#[allow(clippy::type_complexity)]
mod an_associated_type_takes_the_users_bound {
  use std::collections::BTreeSet;

  /// A trait implemented at `'static` alone, whose associated type may be unsized.
  pub trait Tr<'x> {
    type Out: Ord + ?Sized;
  }

  impl Tr<'static> for u8 {
    type Out = &'static str;
  }

  /// A wrapper around a lifetime and a type that may be unsized.
  #[derive(PartialEq, Eq, PartialOrd, Ord)]
  pub struct W<'x, T: ?Sized>(&'x (), T);

  include!("an_associated_type_takes_the_users_bound.rs");

  /// A caller that knows `P: Tr<'a>` alone, and bounds the associated type itself.
  fn forward<'a, P: Tr<'a>, C>(
    s: &mut S<'a, 'a, P, BTreeSet<(<P as Tr<'a>>::Out, u8)>, C>,
    out: <P as Tr<'a>>::Out,
  ) -> bool
  where
    <P as Tr<'a>>::Out: Sized,
  {
    s.insert_pair((out, 1))
  }

  #[test]
  fn the_rows_run_at_static_and_through_a_generic_caller() {
    let u: &'static () = &();
    let mut s: S<
      'static,
      'static,
      u8,
      BTreeSet<(&'static str, u8)>,
      BTreeSet<(W<'static, &'static str>, W<'static, &'static str>, ())>,
    > = S {
      pairs: BTreeSet::new(),
      wrapped: BTreeSet::new(),
      marker: ::core::marker::PhantomData,
    };
    assert!(s.insert_pair(("a", 0)));
    assert!(forward(&mut s, "b"));
    assert!(s.insert_wrap((W(u, "c"), W(u, "d"), ())));
    assert_eq!((s.pairs.len(), s.wrapped.len()), (2, 1));
  }
}

#[allow(clippy::type_complexity)]
mod only_a_relaxed_parameter_is_bound_sized {
  use std::collections::BTreeSet;

  /// A wrapper around a lifetime and a type that may be unsized.
  #[derive(PartialEq, Eq, PartialOrd, Ord)]
  pub struct W<'x, T: ?Sized>(&'x (), T);

  include!("only_a_relaxed_parameter_is_bound_sized.rs");

  #[test]
  fn the_row_runs_with_the_users_bound() {
    let u: &'static () = &();
    let mut s: S<
      'static,
      u8,
      u8,
      Box<u8>,
      BTreeSet<([u8; 1], [u8; 1], (u8, u8), W<'static, u8>, ())>,
    > = S {
      parts: BTreeSet::new(),
      marker: ::core::marker::PhantomData,
    };
    assert!(s.insert_part(([1], [2], (3, 4), W(u, 5), ())));
    assert_eq!(s.parts.len(), 1);
  }
}

#[allow(clippy::type_complexity)]
mod the_users_bound_sizes_what_vitrina_does_not {
  use std::collections::{BTreeMap, BTreeSet};

  /// A wrapper around a lifetime and a type that may be unsized.
  #[derive(PartialEq, Eq, PartialOrd, Ord)]
  pub struct W<'x, T: ?Sized>(&'x (), T);

  /// Two aliases of one type.
  pub type A<T> = (fn(&str), T);
  pub type Al<T> = (fn(&str), T);

  /// A trait implemented at `'static` alone, whose associated type is `Sized`.
  pub trait Tr<'x> {
    type Out;
  }

  impl Tr<'static> for () {
    type Out = u8;
  }

  /// An alias of the associated type.
  pub type Out<'x, P> = <P as Tr<'x>>::Out;

  include!("the_users_bound_sizes_what_vitrina_does_not.rs");

  fn ignore(_: &str) {}

  /// A caller that knows `W<'a, T>: Sized`, and not `T: Sized`.
  fn forward<'a, T: ?Sized, P: ::core::ops::Deref, Q: Tr<'a>, B, C, D, M>(
    s: &mut S<'a, T, P, Q, B, C, D, M>,
    member: (W<'a, T>, u8),
  ) -> bool
  where
    W<'a, T>: Sized,
    B: ::vitrina::Set<Member = (W<'a, T>, u8)>,
    M: ::vitrina::Mapping<Key = (u8, P::Target)>,
  {
    s.insert_wrap(member)
  }

  #[test]
  fn each_shape_runs_with_its_bound() {
    let u: &'static () = &();
    let callback: fn(&str) = ignore;
    let mut s: S<
      'static,
      u8,
      Box<u8>,
      (),
      BTreeSet<(W<'static, u8>, u8)>,
      BTreeSet<(A<u8>, Al<u8>, ())>,
      BTreeSet<(u8, u8)>,
      BTreeMap<(u8, u8), u8>,
    > = S {
      wrapped: BTreeSet::new(),
      aliased: BTreeSet::new(),
      outs: BTreeSet::new(),
      keyed: BTreeMap::new(),
      marker: ::core::marker::PhantomData,
    };
    assert!(forward(&mut s, (W(u, 1), 2)));
    assert!(s.insert_alias(((callback, 1), (callback, 2), ())));
    assert!(s.insert_out((3, 4)));
    assert!(s.insert_key((5, 6), 7).is_none());
    assert_eq!(
      (
        s.wrapped.len(),
        s.aliased.len(),
        s.outs.len(),
        s.keyed.len()
      ),
      (1, 1, 1, 1)
    );
  }
}

// The array lengths are R11's inputs as Codex wrote them: a loop that breaks at once, by design.
#[allow(clippy::type_complexity, clippy::never_loop)]
mod a_label_or_a_const_path_names_no_parameter {
  use std::collections::BTreeMap;

  /// The type whose constant `N::SIZE` reads, named like the const parameter.
  pub enum N {}

  impl N {
    pub const SIZE: usize = 1;
  }

  include!("a_label_or_a_const_path_names_no_parameter.rs");

  fn ignore(_: &str) {}

  #[test]
  fn the_rows_run_beside_the_value_bound() {
    let callback: fn(&str) = ignore;
    let mut s = S::<'static, u8, 2> {
      labeled: BTreeMap::new(),
      sized: BTreeMap::new(),
      marker: ::core::marker::PhantomData,
    };
    assert!(s.insert_labeled([], callback).is_none());
    assert!(s.insert_sized([0], callback).is_none());
    assert_eq!((s.labeled_len(), s.sized_len()), (1, 1));
  }
}

mod option_collections_tables {
  use std::collections::{BTreeMap, BTreeSet};

  include!("option_collections_tables.rs");

  #[test]
  fn optional_collection_tables_distinguish_none_empty_and_non_empty() {
    let empty_tags: &[String] = &[];
    let mut s = S {
      tags: None,
      scores: None,
      flags: None,
    };

    // Sequence: None -> Some(empty) -> Some(non-empty) -> Some(empty) -> None
    assert_eq!(s.tags_len(), 0);
    assert!(s.tags_is_empty());
    assert_eq!(s.tag_at(0), None);
    assert_eq!(s.tag_at_mut(0), None);
    assert!(!s.contains_tag(&String::from("a")));
    assert_eq!(s.tags_iter().count(), 0);
    assert_eq!(s.tags_iter_mut().count(), 0);
    assert_eq!(s.pop_tag(), None);
    s.tags_retain(|_| true).tags_truncate(0).clear_tags();
    assert!(s.tags.is_none());
    assert_eq!(s.tags_map(|v| v.len()), None);
    assert_eq!(s.tags_map_or(7, |v| v.len()), 7);
    assert_eq!(s.tags_map_or_else(|| 9, |v| v.len()), 9);
    assert!(!s.tags_is_some_and(|v| v.is_empty()));
    assert!(s.tags_is_none_or(|v| !v.is_empty()));
    assert_eq!(s.tags_map_mut(|v| v.len()), None);
    s.tags_map_each(|x| x.push('!'));
    let none_vec: Option<Vec<usize>> = s.tags_map_into(|x| x.len());
    assert_eq!(none_vec, None);
    assert_eq!(s.tags_or_empty(), empty_tags);
    assert_eq!(s.tags_as_deref(), None);
    assert_eq!(s.tags_as_deref_mut(), None);
    assert!(s.tags_is_none_or_empty());
    assert!(s.tags.is_none());

    s.tags_or_insert_default();
    assert_eq!(s.tags_as_deref(), Some(empty_tags));
    assert!(s.tags_is_some_and(|v| v.is_empty()));
    assert!(s.tags_is_none_or_empty());
    let empty_mapped: Option<Vec<usize>> = s.tags_map_into(|x| x.len());
    assert_eq!(empty_mapped, Some(Vec::new()));

    s.push_tag(String::from("b"))
      .insert_tag(0, String::from("a"))
      .tags_extend([String::from("c")]);
    s.tags_map_each(|x| x.make_ascii_uppercase());
    let borrowed: Option<Vec<&str>> = s.tags_map_into(|x| x.as_str());
    assert_eq!(borrowed, Some(vec!["A", "B", "C"]));
    assert_eq!(s.remove_tag(1), "B");
    assert_eq!(s.pop_tag(), Some(String::from("C")));
    s.clear_tags();
    assert_eq!(s.tags_as_deref(), Some(empty_tags));
    assert_eq!(s.tags_replace(vec![String::from("z")]), Some(Vec::new()));
    assert_eq!(s.take_tags(), Some(vec![String::from("z")]));
    assert!(s.tags.is_none());
    let mut s = s.with_tag(String::from("w")).without_tags();
    assert_eq!(s.tags_as_deref(), Some(empty_tags));
    s.tags_set_none();
    assert!(s.tags.is_none());
    s.tags_or_insert_with(|| vec![String::from("ok")]);
    assert_eq!(s.tags_or_empty(), &[String::from("ok")]);

    // Map: None -> Some(empty) -> Some(non-empty) -> Some(empty) -> None
    assert_eq!(s.scores_len(), 0);
    assert!(s.scores_is_empty());
    assert_eq!(s.get_score("a"), None);
    assert_eq!(s.get_score_mut("a"), None);
    assert!(!s.contains_score("a"));
    assert_eq!(s.remove_score("a"), None);
    s.scores_retain(|_, _| true).clear_scores();
    assert!(s.scores.is_none());
    assert_eq!(s.scores_map(|m| m.len()), None);
    assert_eq!(s.scores_map_or(3, |m| m.len()), 3);
    assert_eq!(s.scores_map_or_else(|| 4, |m| m.len()), 4);
    assert!(!s.scores_is_some_and(|m| m.is_empty()));
    assert!(s.scores_is_none_or(|m| !m.is_empty()));
    assert_eq!(s.scores_map_mut(|m| m.len()), None);
    s.scores_map_each(|_, v| *v += 1);
    let none_map: Option<Vec<(String, u32)>> = s.scores_map_into(|k, v| (k.clone(), *v));
    assert_eq!(none_map, None);
    assert_eq!(s.scores_as_deref(), None);
    assert_eq!(s.scores_as_deref_mut(), None);
    assert!(s.scores_is_none_or_empty());

    s.scores_or_insert_default();
    assert!(s.scores_is_some_and(|m| m.is_empty()));
    assert_eq!(s.insert_score(String::from("a"), 2), None);
    s.scores_extend([(String::from("b"), 3)]);
    s.scores_map_each(|_, v| *v *= 2);
    let entries: Option<Vec<(&str, u32)>> = s.scores_map_into(|k, v| (k.as_str(), *v));
    assert_eq!(entries, Some(vec![("a", 4), ("b", 6)]));
    assert_eq!(s.remove_score("b"), Some(6));
    s.clear_scores();
    assert_eq!(s.scores, Some(BTreeMap::new()));
    assert_eq!(
      s.scores_replace(BTreeMap::from([(String::from("x"), 1)])),
      Some(BTreeMap::new())
    );
    assert_eq!(
      s.take_scores(),
      Some(BTreeMap::from([(String::from("x"), 1)]))
    );
    assert!(s.scores.is_none());
    let mut s = s.with_score(String::from("k"), 5).without_scores();
    assert_eq!(s.scores, Some(BTreeMap::new()));
    s.scores_set_none();
    assert!(s.scores.is_none());
    s.scores_or_insert_with(|| BTreeMap::from([(String::from("m"), 8)]));
    assert_eq!(s.get_score("m"), Some(&8));

    // Set: None -> Some(empty) -> Some(non-empty) -> Some(empty) -> None
    assert_eq!(s.flags_len(), 0);
    assert!(s.flags_is_empty());
    assert!(!s.contains_flag("a"));
    assert!(!s.remove_flag("a"));
    s.flags_retain(|_| true).clear_flags();
    assert!(s.flags.is_none());
    assert_eq!(s.flags_map(|f| f.len()), None);
    assert_eq!(s.flags_map_or(3, |f| f.len()), 3);
    assert_eq!(s.flags_map_or_else(|| 4, |f| f.len()), 4);
    assert!(!s.flags_is_some_and(|f| f.is_empty()));
    assert!(s.flags_is_none_or(|f| !f.is_empty()));
    assert_eq!(s.flags_map_mut(|f| f.len()), None);
    let none_set: Option<Vec<usize>> = s.flags_map_into(|m| m.len());
    assert_eq!(none_set, None);
    assert_eq!(s.flags_as_deref(), None);
    assert_eq!(s.flags_as_deref_mut(), None);
    assert!(s.flags_is_none_or_empty());

    s.flags_or_insert_default();
    assert!(s.flags_is_some_and(|f| f.is_empty()));
    assert!(s.insert_flag(String::from("a")));
    s.flags_extend([String::from("bb")]);
    let flag_lens: Option<Vec<usize>> = s.flags_map_into(|m| m.len());
    assert_eq!(flag_lens, Some(vec![1, 2]));
    assert!(s.remove_flag("bb"));
    s.clear_flags();
    assert_eq!(s.flags, Some(BTreeSet::new()));
    assert_eq!(
      s.flags_replace(BTreeSet::from([String::from("x")])),
      Some(BTreeSet::new())
    );
    assert_eq!(s.take_flags(), Some(BTreeSet::from([String::from("x")])));
    assert!(s.flags.is_none());
    let mut s = s.with_flag(String::from("k")).without_flags();
    assert_eq!(s.flags, Some(BTreeSet::new()));
    s.flags_set_none();
    assert!(s.flags.is_none());
    s.flags_or_insert_with(|| BTreeSet::from([String::from("ok")]));
    assert!(s.contains_flag("ok"));
  }
}

mod option_collections_defaults_and_generic {
  use std::collections::{BTreeMap, BTreeSet};

  include!("option_collections_defaults_and_generic.rs");

  #[test]
  fn generic_and_lifetime_optional_collections_run() {
    let key = String::from("k");
    let mut s: S<'_, u32, u32, Vec<u8>> = S {
      tags: Some(vec![1, 2]),
      scores: None,
      flags: None,
    };
    assert_eq!(s.tags_or_empty(), &[1, 2]);
    assert_eq!(s.tags_as_deref(), Some(&[1u8, 2][..]));
    let doubled: Option<Vec<u16>> = s.tags_map_into(|x| u16::from(*x) * 2);
    assert_eq!(doubled, Some(vec![2, 4]));
    assert!(!s.tags_is_none_or_empty());

    s.scores_or_insert_default().insert(key.as_str(), 10);
    s.scores_map_each(|_, v| *v += 5);
    let pairs: Option<Vec<(&str, u32)>> = s.scores_map_into(|k, v| (*k, *v));
    assert_eq!(pairs, Some(vec![("k", 15)]));
    s.scores_set_none();
    assert!(s.scores_is_none_or_empty());

    s.flags_or_insert_default().insert(7);
    let vals: Option<Vec<u32>> = s.flags_map_into(|m| *m);
    assert_eq!(vals, Some(vec![7]));
    s.flags_set_none();
    assert!(s.flags_is_none_or_empty());
  }
}

mod generic_sequence_with_stated_element {
  include!("generic_sequence_with_stated_element.rs");

  #[test]
  fn generic_sequence_with_stated_element_compiles_and_runs() {
    let non_seq = Bag { items: 0u8 };
    assert_eq!(non_seq.items, 0);

    let mut bag = Bag {
      items: vec![1u8, 2],
    };
    assert_eq!(bag.items_len(), 2);
    assert!(!bag.items_is_empty());
    assert_eq!(bag.item_at(1), Some(&2));
    assert!(bag.contains_item(&1));
    bag.push_item(3);
    assert_eq!(bag.items_iter().copied().collect::<Vec<_>>(), vec![1, 2, 3]);
    assert_eq!(bag.pop_item(), Some(3));
    bag.clear_items();
    assert!(bag.items_is_empty());
    let bag = Bag { items: vec![9u8] }.with_item(10);
    assert_eq!(bag.items, vec![9, 10]);
    let bag = bag.without_items();
    assert!(bag.items.is_empty());
  }
}

#[deny(unused_results)]
mod map_and_set_builders_unused_results {
  use std::collections::{BTreeMap, BTreeSet};

  include!("map_and_set_builders_unused_results.rs");

  #[test]
  fn builders_pass_deny_unused_results() {
    let s = S {
      scores: BTreeMap::new(),
      tags: BTreeSet::new(),
    }
    .with_score(1, 10)
    .with_tag(7);
    assert_eq!(s.scores().get(&1), Some(&10));
    assert!(s.tags().contains(&7));
  }
}
