# Changelog

All notable changes to this workspace are documented here. The project follows semantic versioning;
before 1.0, a minor bump (0.x to 0.y) signals a breaking change.

New entries go under `## Unreleased`. A release renames that section to `## X.Y.Z (YYYY-MM-DD)` and
opens a new, empty `## Unreleased` above it. `ci/changelog.sh` checks this structure on every pull
request, and `release.yml` publishes the released section as the GitHub Release notes.

## Unreleased

- `Given<T>`: a member of an input that has a default, its value and whether somebody gave it. It
  has the views of `T`, and under `serde_1` it writes what was given and refuses what was left out.

### 0.2

Breaking attribute-word and codegen-API renames (no 0.1 word is kept):

| Word in 0.1 | In 0.2 | Trait |
| --- | --- | --- |
| `set` (writes `set_x`; in 0.2 `#[view(set)] tags: BTreeSet<u8>` writes `Set` mutators and `take_tags`, not `set_tags`) | `setter` | |
| `vec` | `seq` | `Sequence` |
| `members` | `set` | `Set` |
| `map` | `map` | `Mapping` |
| `option` | `optional` | `Optional` |
| `option_vec(..)`, `option_map(..)`, `option_members(..)` | `optional(seq(..))`, `optional(map(..))`, `optional(set(..))` | |

- The new words apply at type level, on fields, and inside `skip(...)`. `optional(...)` takes at
  most one collection (`seq`, `map`, or `set`).
- Removed 0.1 words (`vec`, `members`, `option`, `option_vec`, `option_map`, `option_members`) are
  refused with a message naming the 0.2 word. On a non-set field, `set` reports through
  `vitrina::Set`'s diagnostic note that `setter` writes `set_x`.
- `optional` no longer switches `x_ref_mut` on by default; `ref_mut` is now opt-in on `optional`
  fields, matching every other mutable accessor (`at_mut`, `iter_mut`, `get_mut`, `map_mut`,
  `as_deref_mut`), while `x_ref` stays on by default.
- Bare `vis = ...` on a type, field, or variant sets the default visibility for all of its
  generated methods; an entry's own `vis = ...` overrides it.
- Neutralized diagnostic sentences in `vitrina-codegen` and `vitrina-grammar` so none names the
  crate or the `#[view(...)]` attribute.
- `vitrina-codegen`: renamed public types, enum variants, accessors, and `Rule` variants to follow
  the 0.2 words (`Family::Setter`, `Family::Seq`, `Family::Set`, `Family::OptionalSeq`,
  `Family::OptionalMap`, `Family::OptionalSet`, `SeqKey`, `SeqMethodSpec`, `SeqTable`, `SeqShape`,
  `OptionalShape`, `OptionalCollection`, `OptionalSeq*`, `OptionalMap*`, `OptionalSet*`,
  `ShapeWord::{Optional, Seq, Set, OptionalSeq, OptionalMap, OptionalSet}`,
  `FieldShape::{Optional, Seq, Set}`, `Families::{seq*, set*, optional_seq*, optional_map*,
  optional_set*}`, `FieldModel::optional_collection*`), added `method_vis` accessors, added
  `Rule::RenamedWord`, and removed the deprecated `Family::WORDS` and `ShapeWord::ALL` arrays.
- Unified attribute value syntax:
  - `init` and `default` follow the short/long and path/expression rules: `init = "make_id"`,
    `init(value = "make_id")`, `default = "make_id"`, and `default(value = "make_id")` call
    `make_id()`, while unquoted `init = 7`, `init = Id::new(7)`, `init(value = ...)`,
    `default = 7`, `default = Vec::new()`, and `default(value = ...)` evaluate as value
    expressions.
  - **Breaking change in unquoted paths:** `init = make_id` and `default = make_id` without quotes
    no longer call `make_id()`; an unquoted `make_id` is now the expression itself (the function
    item), so write `init = "make_id"` / `default = "make_id"` (or `make_id()`) to call it. Text
    values in `init` or `default` take an expression such as `String::from("hello")`, because a
    bare string literal is read as a path.
  - Removed `init(path = ...)` and `default(path = ...)`, reporting an error that names the new
    `init = "..."` / `init(value = "...")` and `default = "..."` / `default(value = "...")` forms.
  - `fn = ...` on `get`, `mut`, `ref`, `ref_mut`, `setter`, `with`, and field `new(...)` now
    accepts arbitrary callable expressions, closures included (`fn = |v: &String| v.len()`), as
    well as quoted and bare paths.
  - `rename_all` now accepts bare words (`rename_all = snake_case`, `rename_all = kebab-case`)
    with the same meaning as quoted strings (`rename_all = "snake_case"`).
  - `vitrina-codegen`: added `Callable` (`Callable::Path(ExprPath)` and `Callable::Expr(Expr)`)
    for `PinnedView::func` and `FnConversion::func`, keeping whether a quoted path or an
    expression was written.
- Emitted `impl` blocks now carry `#[allow(rustdoc::all)]` so field and variant documentation
  copied onto generated methods is checked once at its source rather than failing `rustdoc` a
  second time on generated copies.

## 0.1.6 (2026-12-26)

- `skip(replace)` now skips both `Family::Replace` and the `replace` row of `option_vec`,
  `option_map` and `option_members`, fixing a 0.1.5 regression where `skip(replace)` still emitted
  optional-collection `replace` methods.
- Generic `vec` `take` methods now route through `vitrina::__private::TakeDefault` (matching `map`
  and `members`), avoiding `E0283` when a type already carries a matching `Default` bound over
  lifetimes.
- `#[vitrina::variants]`:
  - One-segment expression paths now mark const parameters alone, rather than mistaking a constant
    in scope for an identically named type parameter.
  - Refuses a type parameter sharing the enum's own name when a generated struct rewrites `Self` in
    a field type.
- Docs: noted that `replace` and `take` borrow the field on `#[repr(packed)]` structs (E0793),
  documented the `E0283` limit on two inferred-default fields differing only in lifetimes, and
  qualified the 0.1.5 `allocator_api` optional-viewer inference note.

## 0.1.5 (2026-12-25)

- Feature `allocator_api` on `vitrina` (off by default; requires Rust 1.100 for
  `core::alloc::Allocator`; crate `rust-version` remains 1.87):
  - Generalizes every `Vec<T>` and `Box<T>` impl in `vitrina` to `Vec<T, A>` and `Box<T, A>` for
    any `A: core::alloc::Allocator` (`Viewable`, `ViewableMut`, `ConstViewable`,
    `ConstViewableMut`, `ConstOptionViewable`, `ConstOptionViewableMut`, `Sequence`, `Layer` and
    `Nested`), without requiring `A: Clone`.
  - Generalizes the `const` viewers `SliceViewer`, `SliceMutViewer`, `BoxViewer`, `BoxMutViewer`,
    `OptionSliceViewer`, `OptionSliceMutViewer`, `OptionBoxViewer` and `OptionBoxMutViewer` with a
    second `A: core::alloc::Allocator` type parameter on their `view*` methods when `allocator_api`
    is enabled. Note: explicit turbofish calls such as `SliceViewer::view::<T>(&SliceViewer, v)`
    will need the allocator type argument when `allocator_api` is enabled anywhere in the dependency
    graph; inferred calls whose argument names its type and generated getters are unaffected, while
    untyped calls such as `OptionSliceViewer.view(&None)` (and its three optional-viewer siblings)
    need a typed argument such as `&None::<Vec<u8>>`.
  - With `allocator_api` disabled, generated tokens and signatures are unchanged.
- `Family::Replace`, the opt-in type-blind `replace` family: `fn replace_<stem>(&mut self, value: T) -> T`
  through `core::mem::replace`, with no `Default` bound and `const` support when requested.
  - Also accepted as an opt-in key of `vec`, `map` and `members` (`vec(take = false, replace)`,
    `map(...)`, `members(...)`), for collections whose allocator or hasher does not implement `Default`.
  - Distinct from `option_vec`/`option_map`/`option_members`'s `<stem>_replace(&mut self, new: C) -> Option<C>`,
    which wraps `new` in `Some`; both can be enabled together on one `Option<C>` field.
  - `vitrina-codegen`: added `Family::Replace`, `Family::ALL_WORDS` (a `&'static [Family]` slice;
    `Family::WORDS` is kept at `[Family; 16]` and deprecated), `ReplaceSpec`, `Families::replaces*`,
    and `replace`/`set_replace`/`with_replace` on `VecTable`, `MapTable` and `SetTable`.
  - Pointed `core::mem::take` in generated `take_<stem>` methods at the field's span (with call-site
    hygiene) so `E0277` highlights the field directly without changing generated tokens.

## 0.1.4 (2026-12-24)

- `#[vitrina::variants]`, an attribute macro on an enum, with the `derive` feature. Each variant with
  named fields becomes a newtype variant around a generated struct with private fields:
  `KeySize { has: usize }` becomes `KeySize(KeySize)`.
  - The struct has the enum's visibility, the variant's docs, the generic parameters its fields use,
    the enum's derives of `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `PartialOrd`, `Ord` and
    `Hash`, and `View` with a `pub(crate)` `new`.
  - `prefix`, `suffix`, `derive(...)`, `view(...)` and `crate` on the attribute, and `rename`,
    `derive(...)` and `view(...)` in `#[variant(...)]` on a variant, change what it writes.
- `vitrina-codegen`: `VariantStructs` and `VariantStructSpec`, the model of that rewriting, with
  `emit_item`, and the rules it refuses by. `vitrina-grammar`: `parse_variants`, which reads the
  attribute into it.
- The package of `vitrina` has a skill for coding agents, `skills/vitrina/SKILL.md`: which attribute
  writes which method, what is on by default, and what the common errors mean.
- The docs of `#[derive(View)]` have a table of the `vec` rows, and say how a method's docs are made,
  what `get(by = as_ref)` returns, and that the only field of a tuple struct is called `inner`.

## 0.1.3 (2026-12-23)

- `Presence<T>`, what an input says about one field: `Absent`, `Null` or `Value(T)`. It has
  `is_absent`, `is_null`, `is_value`, `as_ref`, `as_mut`, `as_deref` and `map`, `From<T>`, and the
  runtime views that `T` has. It has no conversion from or into `Option<T>`, no comparison with one,
  and no `Deref`, `IntoIterator` or order.
- Feature `serde_1`, off by default: `Serialize` and `Deserialize` for `Presence<T>`, through
  `serde_core` alone, as a newtype struct around an optional value. A field takes
  `#[serde(default, skip_serializing_if = "::vitrina::Presence::is_absent")]`; without it, a missing
  field and an absent one are errors.
- The layer traits `Layer`, `Nested` and `Keyed`, and the module `layer` of their kinds, `Nullable`,
  `List`, `Set`, `Map` and `Pointer`:
  - `Nested` names the type inside, and `Keyed` the key and the value of a map.
  - `visit` walks the values inside until the closure answers `true`. It takes `this` and is not a
    method, so importing the traits changes no method call.
  - Implemented for `Option`, slices, arrays, `&T` and `&mut T`; under `std` or `alloc` for `Vec`,
    `BTreeSet`, `BTreeMap`, `Box`, `Rc` and `Arc`; under `std` for `HashSet` and `HashMap`; and for
    `SmallVec` (`smallvec_1`), `ArrayVec` (`arrayvec_0_7`), and `IndexSet` and `IndexMap`
    (`indexmap_2`).
- `Sequence`, `Mapping`, `MapLookup<Q>`, `Set` and `SetLookup<Q>` implementations for `Option<C>`
  where `C` implements the corresponding trait and `Default`, enabling existing `vec`, `map` and
  `members` tables to operate directly on optional collections while keeping absent (`None`)
  distinct from present-and-empty (`Some(empty)`):
  - Reads treat `None` as empty; `remaining_capacity` on `None` returns `C::default().remaining_capacity()`.
  - Adding writes (`push`, `with`, `extend`, `insert`) materialize `Some(C::default())` first.
  - In-place edits (`remove`, `pop`, `retain`, `truncate`, `at_mut`, `get_mut`, `iter_mut`) and
    advisory capacity hints (`reserve_exact`, `reserve`) do nothing on `None` without creating a
    collection.
  - `clear` and `without` empty a present collection into `Some(empty)` while leaving `None` as
    `None`; `take` leaves `None`.
- Runtime traits `OptionalSequence`, `OptionalMapping` and `OptionalSet` (with associated element
  types and aliases `OptionalItem`, `OptionalKey`, `OptionalValue` and `OptionalMember`)
  implemented for `Option<C>` (with no `Default` requirement except on `or_insert_default`). All
  operations are associated functions taking `this: &Self` / `this: &mut Self` so importing the
  traits never alters `Option` dot-method resolution. Provided operations:
  - Whole-collection `Option` combinators: `map`, `map_or`, `map_or_else`, `is_some_and`,
    `is_none_or` and `map_mut`.
  - Element-wise transforms preserving `None` vs `Some`: `map_each` (on sequences over `&mut Item`
    and maps over `(&Key, &mut Value)`) and `map_into` (collecting into any `B: FromIterator<U>`
    over `&Item`, `(&Key, &Value)` or `&Member`).
  - Optional-collection accessors: `or_empty` (sequences), `as_deref`, `as_deref_mut`,
    `or_insert_default`, `or_insert_with`, `is_none_or_empty`, `replace` and `set_none`.
- Orthogonal attribute tables `option_vec`, `option_map` and `option_members` in `vitrina-codegen`,
  `vitrina-grammar` and `vitrina-derive` (model types `OptionCollection`, `OptionVecRow`,
  `OptionMapRow`, `OptionSetRow`, `OptionVecTable`, `OptionMapTable`, `OptionSetTable`,
  `OptionVecMethodSpec`, `OptionMapMethodSpec`, `OptionSetMethodSpec`, and `ShapeWord` / `Family`
  variants):
  - Read rows are on by default; mutating rows are opt-in.
  - Each table may stand alone on a plain field, beside `option`, or beside its matching
    collection word (`vec` + `option_vec`, `map` + `option_map`, `members` + `option_members`).
  - Every generated row forwards through a single thin UFCS call on the corresponding runtime trait.

## 0.1.2 (2026-12-18)

- Provided reservation and capacity-hint methods on the container shape traits, additive for
  downstream impls:
  - `Sequence::reserve_exact(&mut self, additional: usize)` (default no-op), overridden by `Vec`
    and `SmallVec` (`smallvec_1`) to forward to their inherent `reserve_exact`; `ArrayVec`
    (`arrayvec_0_7`) keeps the default no-op.
  - `Sequence::remaining_capacity(&self) -> Option<usize>` (default `None`, meaning the container
    grows), overridden by `ArrayVec` (`arrayvec_0_7`) to return `Some(self.capacity() - self.len())`.
  - `Mapping::reserve(&mut self, additional: usize)` and `Set::reserve(&mut self, additional: usize)`
    (default no-op), overridden by `HashMap` and `HashSet` under `std`, and by `IndexMap` and
    `IndexSet` under `indexmap_2`; `BTreeMap` and `BTreeSet` keep the default no-op.

## 0.1.1 (2026-12-18)

- `Nullness<S>`, the non-null form of a type argument that a schema passes, which GraphQL writes
  `T!`, as the associated type `NonNull`, in the scope `S` that a generated tree defines. vitrina
  implements it for `Option<T>`, stripping one layer, and for nothing else, in every release: a
  tree implements the identity for each type it passes, in its own scope, which the orphan rule
  admits for a foreign type too. It needs no feature.
- The map shape, `Mapping` with `Key<F>` and `Value<F>`, and `MapLookup<Q>` for a lookup by a
  borrowed form of the key; the set shape, `Set` with `Member<F>`, and `SetLookup<Q>`. Each
  method of each impl forwards to the collection's own: `HashMap` and `HashSet` under `std`,
  `BTreeMap` and `BTreeSet` under `std` or `alloc`. The modules holding the impls deny
  `unconditional_recursion`, and each method of each impl has a test.
- The ecosystem feature `indexmap_2`, which implements the two shapes for indexmap 2's `IndexMap`
  and `IndexSet`, and their views, `&Self` with every role `const`. `remove` is `shift_remove`,
  which keeps the order of the rest; `swap_remove` stays one call away on the storage. indexmap
  2.15 needs Rust 1.85, so the `msrv` job builds the feature at the floor.
- The `map` and `members` shape words, in the model, the grammar and the emitters:
  `FieldShape::Map` and `FieldShape::Members`, `Family::Map(MapRow)` and
  `Family::Members(SetRow)`, `ShapeWord::Map` and `ShapeWord::Members`, the tables `MapTable` and
  `SetTable` with `MapMethodSpec` and `SetMethodSpec`, and `Families`' parts `map` and `members`.
  The set shape's word is `members`, since `set` is the setter family's. `MapRow::ALL` and
  `SetRow::ALL` are slices, and neither enum has a `COUNT`.
- A `map` or `members` row carries the field's shape trait when the field's type names an item
  parameter in a path's first segment or as a lifetime, or may name one through `Self` or a macro:
  `!(…)` and `break 'done !(…)` are negations, an expression's label `'a` is no use of a lifetime
  `'a`, `crate::T` names no parameter, and `N::SIZE` names a type `N`, never a const parameter `N`.
  Lookup rows carry the lookup trait. A stated key, value or member must equal the associated type
  for each row that names it; rustc resolves these equalities and checks user-provided bounds.
  Signatures use the field's associated types, with separate witness contexts for a map's key and
  value. Lookup bounds apply to the borrowed form at the call site. `take` on such a field goes
  through a hidden helper implemented for every `T: Default`, so its clause never repeats a
  `Default` predicate of the item. The helper is `Sized`, as `Default` is, so `take` also compiles
  on a field whose type is a parameter declared `?Sized`.
- A known limitation: a second, different predicate on a `map` or `members` field's type, for a
  trait its rows require. A row writes its own, `MapLookup` or `SetLookup` on a lookup and `Mapping`
  or `Set` on the other rows, `clear` and `without` when the type names a parameter. A predicate in
  the item's where-clause or a field's or row's bound on the same type, for one of these traits
  directly or through a supertrait, is a second where-clause candidate to the trait solver of Rust
  1.87 to at least 1.100.1 unless it is the same predicate, and rustc reports E0283 or E0284 at the
  generated method; the next-generation solver accepts the code. Each written occurrence of a
  higher-ranked type, a callback such as `fn(&str)`, is a type of its own, and a predicate with its
  own `for<>` binder is another predicate. Name a callback type through one alias, write the
  predicate as the field's type is written, or drop a predicate the item does not need. In an item
  that declares a parameter `?Sized`, on Rust 1.87 to 1.89, storage that writes out a higher-ranked
  type also fails with E0282 at some rows that hold a projection of it by value when a predicate's
  subject is that projection, as the docs of the derive list; 1.95 and later accept these, and the
  alias avoids them. On Rust 1.87 alone, one more shape fails with E0282: in such an item, a map
  whose bounds make its key and value two types that differ only in a lifetime.
- A row that holds a key, value or member by value requires it to be `Sized`. The shape traits
  declare each one `Sized`, so a row bounds it itself only in an item that declares a parameter
  `?Sized`, which a bound such as `B: Set<Member = T>` can make it; lookups and `retain` hold them
  behind references and bound none. In a stated type, where a nested element's well-formedness needs
  `Sized`, a row bounds a type parameter declared `?Sized`, such as `T` in `[T; 2]`, and nothing
  else. Every other part that may be unsized takes the user's bound at its own lifetimes, on the
  field, the item or the row: an associated type, an alias that hides one, a wrapper over a `?Sized`
  parameter, a tuple whose last element is one of these, and a key, value or member that a bound
  makes such a type, as `M: Mapping<Key = (u8, P::Target)>` does in an item with no `?Sized`
  parameter. Without it rustc reports E0277 for the type that may be unsized; with it, as
  `W<'a, T>: Sized` or `P::Target: Sized`, the rows run. Two such bounds that differ only in a
  lifetime, or on two aliases of one type, can be two candidates (E0282): bound the type inside them
  once instead. A row also preserves explicit reference outlives requirements when the referent and
  lifetime can be named outside their binder. Bounds do not move a signature-local lifetime outside
  its binder. A caller can supply bounds for nominal requirements and paths that may hide a
  lifetime. User-written equalities are not inspected for structural bounds: a bound
  `F: Set<Member = [T; 2]>` with `T: ?Sized` needs a field or row bound `T: Sized`.
- A stated key, value or member containing a nonempty explicit `for<…>` binder is refused with
  `ExplicitBinderInShape`. A stated type that elides a lifetime is refused where a row names it;
  elided lifetimes in function signatures remain supported. User-provided higher-ranked bounds
  are checked by rustc.
- `ShapeWord::WORDS` lists every shape word. `ShapeWord::ALL` keeps 0.1.0's type and value, the
  two words `option` and `vec`, and is deprecated.
- The rules `TwoShapeWords`, `NeedsShape`, `UnknownTableKey`, `TableOptionAtTypeLevel`,
  `ConstTableMethod`, `ElidedLifetimeInStatedType` and `ExplicitBinderInShape`. The message of
  `AppendWithoutItem` names every table, since a `map` or `members` field breaks it too, and on
  those fields its site names the word.
- In `skip(...)`, a key that several tables share, such as `insert`, names the row of each of
  them, and a field reaches the row of its own table: `Families::skips()` of a parsed 0.1.0 input
  lists more rows, and what is emitted for it is unchanged. The families `get` and `with` win
  where a key shares their spelling. An enum refuses `map` and `members` as words of a struct.
- Inside the workspace, `vitrina-grammar` requires `vitrina-codegen` 0.1.1, `vitrina-derive`
  requires both, and `vitrina` requires `vitrina-derive` 0.1.1, so that a lockfile cannot pair a
  grammar that parses `map` with a model that lacks it.

## 0.1.0 (2026-12-14)

- Rust checks caller-authored types, expressions, paths and lint settings in generated code.
  Under strict deprecation lints, use `Self` for an equivalent self-reference or add an explicit
  allowance at the relevant item, method or expression. Arbitrary lint combinations may produce
  Rust diagnostics.
- `viewable!` accepts omitted role lifetimes for owned results and values borrowed from the type.
  A role that names its projection borrow declares it explicitly, as in `view<'a>(v) -> &'a T`.
- The workspace includes `vitrina`, `vitrina-derive`, `vitrina-grammar` and `vitrina-codegen`
  as edition 2024 crates with a minimum Rust of 1.87. CI, coverage, dependency and release
  workflows support the workspace.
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
- A direct field-level `#[view(bound = "T: Copy")]` adds predicates to that field's methods and
  default sources, and to constructors and `Default` under the field's `cfg`. The predicates do not
  constrain the type, other fields' methods or the type's view trait implementations.
- The `vitrina-codegen` emitters for the getter families, in the two emit modes. `emit_impls` writes
  the impls and nothing else, as a derive must; `emit_item` writes the item first, with its docs,
  derives and attributes and each field private. The views `get`, `mut`, `ref`, `ref_mut` and
  `into` go through the traits, a reference, a copy, `Option::as_ref`, a stated return type or a
  pinned function, in a `const fn` through the viewer where asked; under `option` the two storage
  roles are `const` for every inner type. The impls of the view traits for the item itself, for
  structs and enums, are written from `ViewImpl`. Generated code has no method-call syntax on the
  runtime and no relative path. The tests compare the goldens and compile them against the real
  runtime.
- The `vitrina-codegen` emitters for the mutators, constructors, `Default`, the enum helpers and
  the options pattern. Every mutator returns what its receiver gives: `&mut Self` from `&mut self`,
  `Self` from `self`, and the value it takes out otherwise. A constructor names its parameters after
  the fields. Inputs with anonymous types inside paths and inputs containing type macros stay in
  the constructor's context, and independent default expressions keep their own return scope.
  `from_str(ignore_case)` splits words as heck does, and a string it could not read back is refused.
  A `#[cfg]` on a field of a tuple struct is refused, since the positions after it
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
  carries `Self: Sized`, and a generated function that moves a field's value, a constructor and
  its helpers and `Default` included, bounds the field's type `Sized` under the field's `cfg`s.
- vitrina refuses `target_feature`, plain or under a `cfg_attr`, on what its generated code calls:
  a constructor that `Default` delegates to, a generated default function or constant, and an
  enum's parser. A constructor's `error = impl …` is refused, since each helper would make an
  opaque type of its own.
- An automatic `Default` is `Self::new()` whenever a `new` takes no parameter, under that `new`'s
  `cfg`s, and is refused when that `new` is fallible or has `target_feature`; without one it builds
  field by field from the declared defaults, and refuses a field that has none. Same-named
  constructors may repeat under different `cfg`s, a constructor parameter keeps its field's name
  as written, raw or not, a type parameter named like a constructor parameter is refused, and a
  bare type parameter or an associated type taken by value, a conversion's input or an extra
  argument's included, is bound `Sized`. An automatic `Default` beside a `new` with a
  `cfg`-gated parameter is refused.
- Every variant shape is supported: `VariantShape` is unit, a tuple or named fields, the
  predicates match any shape, and `unwrap` and `try_unwrap` are refused on a variant that is no
  newtype. A method's own `deprecated` replaces its field's or variant's where it applies. The
  model refuses a suffixed string literal in a value, at the literal, and the reserved prefix
  in an attribute's path: an entry's `attrs(...)`, a nested `cfg_attr`, or an attribute or a
  derive the item keeps on itself, a field or a variant.
- vitrina is serde- and clap-agnostic. The code generator passes field attributes through
  unchanged. `StructModel::default_sources` names each generated default function and constant
  through `Self`, and `StructModel::default_sources_for` names them through an explicit host.
  A generator can use `#[serde(default = "Options::default_port")]` and
  `#[arg(default_value_t = Self::DEFAULT_PORT)]`. Serde calls a default from a visitor with its
  own `Self`.
- A type macro counts as naming the item's lifetimes, and `'r#a` is `'a`. The tokens of a macro
  call, a format string's included, are the user's to keep off the reserved prefix, and
  `viewable!` refuses `Self` in its generics and predicates (E0411) and `'_` in its type (E0106).
- The `vitrina-grammar` parser of the `#[view(...)]` attribute, with bare `#[view]` equivalent
  to `#[view()]`. It reasons about no configuration: generated items may share a name under `cfg`s
  the user makes exclusive, and a real overlap is rustc's duplicate definition. A derive's
  surviving `#[cfg]` on a field or variant is dropped, and built-in attributes are read by their
  unrawed name. The derive leaves
  `#[serde(...)]`, `#[arg(...)]` and `#[clap(...)]` attributes to their respective crates. A string
  literal with a suffix in a vitrina value is refused, a type-level `vec(take = false)` turns off
  only the `vec` fields' default `take`, and the model refuses two extra arguments of one
  constructor with one name. Every variant shape parses. A refusal points at its token: a
  suffixed literal, a reserved attribute path, the refused duplicate argument, and the
  `target_feature` of an item that generated code calls.
- `#[derive(View)]` expands through the grammar and the emitters, and its documentation covers
  every family and option, with an example each, and the surface it supports. An end-to-end suite
  compiles a pool with constructors and defaults, fallible setters, borrowed and `const` getters,
  and a re-exported runtime against the real crate, and pins the derive's refusals.
