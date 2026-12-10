//! Each module `include!`s one golden next to tests that call what it defines.
//!
//! The files are what `tests/emit` compares the emitters' output with, so what is compiled here is
//! what the string goldens check. Nothing is imported: the emitted code names every path in full.
//! The unused code of a golden, the methods this module does not call, is not a failure.
#![allow(dead_code, unused_imports)]

// A path to the runtime that is not `::vitrina`, for the golden of `crate = …`.
pub use ::vitrina as runtime;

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
    s.data().as_slice().len() + s.data_slice().len()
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
    s.by_ref_ref().as_slice().len()
      + s.by_ref().as_slice().len()
      + s.by_ref_mut().as_slice().len()
      + s.by_ref_ref_mut().as_slice().len()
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

  const fn nick_len(s: &mut S) -> usize {
    let a = match s.nick_ref() {
      Some(nick) => nick.as_str().len(),
      None => 0,
    };
    let b = match s.nick_ref_mut() {
      Some(nick) => nick.as_str().len(),
      None => 0,
    };
    let c = match s.nick() {
      Some(nick) => nick.len(),
      None => 0,
    };
    a + b + c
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
    assert_eq!(nick_len(&mut s), 6);
    let stated: Option<&String> = s.stated_ref();
    assert_eq!(stated.map(String::as_str), Some("c"));
    let plain: Option<&String> = s.plain_ref();
    assert!(plain.is_none() && s.plain().is_none() && s.plain_ref_mut().is_none());
    s.foreign = None;
    assert!(!foreign_is_some(&s));
  }
}

mod pinned_inside_option {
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

  #[test]
  fn an_enum_is_viewed_as_a_reference_to_itself() {
    let shape = Shape::Line(3);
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
