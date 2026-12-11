# Changelog

All notable changes to this workspace are documented here. The project follows semantic versioning;
before 1.0, a minor bump (0.x to 0.y) signals a breaking change.

New entries go under `## Unreleased`. A release renames that section to `## X.Y.Z (YYYY-MM-DD)` and
opens a new, empty `## Unreleased` above it. `ci/changelog.sh` checks this structure on every pull
request, and `release.yml` publishes the released section as the GitHub Release notes.

## Unreleased

- The workspace scaffold: the `vitrina`, `vitrina-derive`, `vitrina-grammar` and `vitrina-codegen`
  crates, each empty for now, on edition 2024 with a minimum Rust of 1.87, and the CI, coverage,
  dependency and release workflows adapted to the workspace.
- The `vitrina` runtime: the view traits `Viewable` and `ViewableMut` and their const counterparts
  `ConstViewable` and `ConstViewableMut`, `Optional`, and the inner-type traits
  `ConstOptionViewable` and `ConstOptionViewableMut` that give `Option<UserType>` a const view. The
  generic viewers `RefViewer`, `RefMutViewer` and `CopyViewer`, the `viewable!` helper macro, and
  the impls for the types of `core`, `alloc` and `std`.
- The ecosystem features `bytes_1`, `smol_str_0_3`, `hipstr_0_8`, `hipstr_0_9`, `smallvec_1`,
  `arrayvec_0_7`, `compact_str_0_10` and `uuid_1`, which implement the view traits for the types of
  those crates. `smol_str_0_3` and `uuid_1` need Rust 1.89, and `hipstr_0_9` 1.100. The cargo-hack
  powerset in CI is bounded with `--depth 2`.
- `Sequence`, the list shape of the `vec` word, with `Item<F>`: `as_slice`, `as_mut_slice`, `push`,
  `insert`, `remove`, `pop`, `retain`, `truncate`, and the provided `extend_from`, which `Vec`,
  `SmallVec` (`smallvec_1`) and `ArrayVec` (`arrayvec_0_7`) override with their own `Extend`. After
  1.0 the trait grows only by provided methods. The module holding the impls denies
  `unconditional_recursion`, and each method of each impl has a test.
- The hidden `__private` helpers that generated code calls: `__assert_optional`,
  `__assert_sequence` and the `const` `eq_ignore_ascii_case`. The note of `Optional`'s diagnostic
  now names the `option` word.
- The workspace is on syn 3 and prettyplease 0.3, at the minimums of `proc-macro2` and `quote` that
  syn 3 declares.
- The `vitrina-codegen` model: `StructModel` and `EnumModel` with their fields and variants, one spec
  per method family with the common options, the shape words `option` and `vec` with the `vec`
  table, the conversions and views, constructors, `Default` and the enum string forms; the merge of
  type-level entries; and `ModelError`, which names the rule and the site. It depends on heck.
- The `vitrina-codegen` emitters for the getter families, in the two emit modes. `emit_impls` writes
  the impls and nothing else, as a derive must; `emit_item` writes the item first, with its docs,
  derives and attributes and each field private. The views `get`, `mut`, `ref`, `ref_mut` and
  `into` go through the traits, a reference, a copy, `Option::as_ref`, a stated return type or a
  pinned function, in a `const fn` through the viewer where asked; under `option` the two storage
  roles are `const` for every inner type. The impls of the view traits for the item itself, for
  structs and enums, are written from `ViewImpl`. Generated code has no method-call syntax on the
  runtime and no relative path. The goldens are files that the tests compare and that two test
  packages, one of them in edition 2021, compile against the real runtime.
- The `vitrina-codegen` emitters for the mutators, constructors, `Default`, the enum helpers and
  the options pattern. Every mutator returns what its receiver gives: `&mut Self` from `&mut self`,
  `Self` from `self`, and the value it takes out otherwise. A constructor names its parameters after
  the fields, and evaluates every expression of the user's, a conversion, an initialiser or a
  default, in a hidden helper that carries its whole where-clause, so no parameter can capture a
  name in it. `from_str(ignore_case)` splits words as heck does, and a string it could not read
  back is refused. A `#[cfg]` on a field of a tuple struct is refused, since the positions after it
  would depend on the configuration. The type parameters that generated methods declare are
  `__VitrinaV` and `__VitrinaI`, under the reserved prefix.
- The model refuses the reserved prefix `__vitrina` in every identifier of the user's, those in its
  expressions, paths, types and bounds included; a generic parameter with the item's name; and a
  constructor parameter named like a const parameter of the item. The helpers that run a
  constructor's expressions carry its `track_caller` and lint attributes, and spell the lifetime its
  error type elides. A `Default` bound counts the item's lifetimes, a user's conditional
  `must_use` replaces the default one where it applies, and `viewable!` accepts `Self` in a
  projection's result type.
- A fallible conversion's value meets the field's type at `Ok(…)`, its coercion site. A borrowed
  `try_into` error names the receiver's lifetime, and the helpers that run a constructor's
  expressions carry its `target_feature`. On a generic struct, a method that takes `self` by value
  carries `Self: Sized`, and one that moves a field's value bounds the field's type `Sized`.
  `Default` never calls a constructor with `target_feature`: `default(new = …)` naming one is
  refused, and the automatic `Default` builds field by field. A type macro counts as naming the
  item's lifetimes, and `'r#a` is `'a`. The tokens of a macro call, a format string's included,
  are the user's to keep off the reserved prefix, and `viewable!` refuses `Self` in its generics
  and predicates (E0411).
- The `vitrina-grammar` parser of the `#[vitrina(...)]` attribute and `check(serde, clap)`. It
  reasons about no configuration: generated items may share a name under `cfg`s the user makes
  exclusive, a real overlap is rustc's duplicate definition, and a `serde` or `clap` default that
  names a helper vitrina generates for another field is refused. A derive's surviving `#[cfg]` on
  a field or variant is dropped, built-in attributes are read by their unrawed name, and `serde`
  and `clap` attributes by their exact one. The model refuses two extra arguments of one
  constructor with one name.
