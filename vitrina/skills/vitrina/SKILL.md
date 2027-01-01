---
name: vitrina
description: How to use the vitrina derive macro instead of writing accessors by hand. Load it when a Rust crate depends on vitrina, or when writing or reviewing structs and enums with private fields, getters, setters, `with_*` builders, constructors, `Default`, methods that add to, remove from or look up in a list, map or set field, or enum variants with fields.
---

# vitrina

`#[derive(vitrina::View)]` writes a type's accessors, constructors and enum helpers, as its
`#[view(...)]` attributes ask.

**The rule.** A method that only reads or writes one field is generated. Write by hand only a method
that checks a value, touches two fields, or adds a type parameter. Before you write a `fn x`,
`set_x`, `with_x`, `push_x`, `new` or `is_x`, look for it in the tables below.

The derive only adds `impl` blocks, so write yours beside them. Where yours takes the name of a
generated method, switch the generated one off.

## You want to write this: write this attribute

The field is `x: T`, and the attribute stands on the field unless the table says otherwise. Entries
go together in one attribute: `#[view(setter, with(into), clear)]`.

**Value syntax.** Every attribute value follows three rules:

- **Short and long:** `word = value` is `word(...)` with its main option alone (`default = 8` is
  `default(value = 8)`, `init = 8` is `init(value = 8)`).
- **Functions and values (`default`, `init`, `fn`):** in quotes it is a path
  (`default = "Vec::new"`, `default(value = "Vec::new")`, and `init = "make_id"` call the
  function; `fn = "String::len"` names the function); without quotes it is an expression
  (`default = 8`, `init = Id::new(7)`, `fn = String::len`, `fn = |s: &String| s.len()`). Text
  values in `default` or `init` need an expression (`default = String::from("hello")`); an
  unquoted function name in `default` or `init` is the function value rather than a call (write
  `"make_id"` or `make_id()`); closures should name their argument types (`|s: &String| ...`).
- **Types, modules, visibilities, names, bounds, and fixed words:** bare or quoted means the same
  (`type = &str` / `"&str"`, `crate = ::my::vitrina` / `"::my::vitrina"`, `rename_all = snake_case`
  / `"snake_case"`). Words whose value is text by nature (`doc = "..."`, `str = "..."`,
  `alias = "..."`, and file-path `debug = "path/to/file"`) take a string literal as text.

### Read a field

| Method | Attribute |
| --- | --- |
| `fn x(&self)`: `&str` for a `String`, `&[T]` for a `Vec<T>`, a copy for a `u64` | none: on by default |
| `fn x(&self) -> &T` | `get(by = ref)` |
| `fn x(&self) -> T` for a `Copy` type | `get(by = copy)` |
| `const fn x(&self)` | `get(const)` |
| all of them `const` and by copy, for a small value type | `get(by = copy, const)` on the type; for a field `value: T`, `get(by = copy, const, bound = "T: Copy")` |
| `fn x(&self) -> Option<&str>` on an `Option<String>`: an `Option` of the inner view | none: on by default |
| `const fn x(&self) -> Option<&U>` on an `Option<U>`, whatever `U` is | `get(by = as_ref)`, `const` unless `const = false`; beside the default getter, `optional` adds it as `x_ref` |
| `fn x(&self) -> R { f(&self.x) }`, in place of the default getter | `get(type = R, fn = f)` or `get(type = R, fn = \|v: &T\| ...)` |
| `fn is_exact(&self) -> bool` on the field `exact` | `get(rename = is_exact)` |
| a second getter, `fn n(&self) -> R { f(&self.x) }` | `get(name = n, type = R, fn = f)` or a closure |
| `fn x_mut(&mut self)`: `&mut str` for a `String` | `mut` |
| `fn x_ref(&self) -> &T`, `fn x_ref_mut(&mut self) -> &mut T`: the storage itself | `ref`, `ref_mut` |
| `fn into_x(self) -> T` | `into` |
| `fn inner(&self)` on a newtype, `struct Id(u64)` | none: the only field is called `inner` |
| `fn get(&self) -> u64` on that newtype | `struct Id(#[view(get(rename = get, by = copy))] u64);` |

A getter takes `&self`, for a `Copy` type too. If yours must take `self`, write it by hand.

**Docs.** Every method of a field starts with the field's own `///`, and a generated sentence follows,
such as "Returns a copy of `x`.". `doc = "…"` in an entry replaces that sentence and nothing else. A
second getter starts with the field's docs too, so a predicate made with `get(name = …)` reads badly
on a documented field: write that one by hand.

### Write a field

`set_x` takes `&mut self` and returns `&mut Self`. `with_x` takes `self` and returns `Self`.

| Method | Attribute |
| --- | --- |
| `set_x(v: T)`, `with_x(v: T)` | `setter`, `with` |
| the same, taking `impl Into<T>` | `setter(into)`, `with(into)` |
| the same on an `Option<U>`, taking a `U` and storing `Some` | `optional, setter, with` |
| the same on an `Option<U>`, taking the whole `Option<U>` | `optional, maybe_set, maybe_with` |
| `set_x(v: A) -> Result<&mut Self, E>` through `f: fn(A) -> Result<T, E>` | `setter(type = A, fn = f, try, error = E)` (`fn` also accepts closures) |
| `clear_x(&mut self)`: `None`, an empty collection, or `Default::default()` | `clear` |
| `without_x(self) -> Self` for an `Option` | `optional, without` |
| `update_x(&mut self, f: impl FnOnce(&mut T))` | `update` |
| `take_x(&mut self) -> T`, leaving the default of its type (`Default::default()`) | `take` |
| `replace_x(&mut self, v: T) -> T`, with no `Default` bound (`const` when asked); takes the whole `Option` on an `optional` field | `replace` |
| `toggle_x`, `set_x_if(cond)`, `with_x_if(cond)` for a `bool` | `toggle`, `set_if`, `with_if` |

### Add to a list, a map or a set, and look up

The field says its shape with a word. **`item = …`, the singular, is what gives the builder that adds
one element.** Without `item` there is no such builder, and the other rows are `xs_insert`,
`xs_contains` and so on.

| Method | Attribute |
| --- | --- |
| `with_header(self, v) -> Self` on `headers: Vec<_>` | `seq(item = header)` |
| `with_score(self, k, v) -> Self` on `scores: HashMap<_, _>` or a `BTreeMap` | `map(item = score)` |
| `with_tag(self, v) -> Self` on `tags: BTreeSet<_>` or a `HashSet` | `set(item = tag)` (`setter` writes `set_x`) |
| `get_score(&k)`, `get_score_mut(&k)`, `contains_score(&k)` | `map(item = score, get, get_mut, contains_key)` |
| `contains_tag(&v)`, `contains_header(&v)` | `set(item = tag, contains)`, `seq(item = header, contains)` |
| `scores_len()`, `scores_is_empty()` | `len`, `is_empty` in the same parentheses |

A map or set lookup takes any form the key borrows as: `get_score("ada")` for a `String` key. The
words work on an `Option` of a collection too, and `optional(seq)`, `optional(map)` and
`optional(set)` add rows for one (note that their `replace` row generates
`<stem>_replace(&mut self, new: C) -> Option<C>`, wrapping `new` in `Some`, whereas the type-blind
`replace` family generates `replace_<stem>(&mut self, v: T) -> T`). On a field whose collection has
no `Default` (such as a fixed allocator or a non-`Default` hasher), write `seq(take = false,
replace)`, `map(take = false, replace)` or `set(take = false, replace)`.

### Construct

| Method | Attribute |
| --- | --- |
| `new(...)`, with each field as a parameter in declaration order | `new` on the type |
| `pub(crate) fn new`, `const fn new` | `new(vis = pub(crate))`, `new(const)` on the type |
| a field that is no parameter, and starts at a value | `default = 8`, `default = "Vec::new"`, `default(value = 8)` or `default` on the field |
| a field that has a default, and is a parameter all the same | `new(arg)` beside its `default` |
| a field initialised for one constructor only | `new(ctor = c, init = "make_id")` or `new(ctor = c, init = expr)` |
| a parameter that takes `impl Into<T>` | `new(into)` on the field |
| another constructor, with parameters that are no fields | `new(name = with_capacity, args(cap: usize))` on the type |
| `try_new(...) -> Result<Self, E>` | `try_new(error = E)` on the type; `new(ctor = try_new, type = A, fn = f, try)` on the field that can fail |
| `impl Default` | `default` on the type; `default(fields)` gives fields without a default `Default::default()` |
| `default_x()` and `DEFAULT_X`, for serde or clap | `default(value = 8080, fn, const)` on the field |

### Enums

| Method | Attribute |
| --- | --- |
| `is_v(&self) -> bool` | none: on by default |
| `unwrap_v(self) -> T`, `unwrap_v_ref`, `unwrap_v_mut` for a variant with one unnamed field | `unwrap` on the enum or the variant |
| `try_unwrap_v(self) -> Result<T, Self>` | `try_unwrap` |
| `as_str`, `Display`, `FromStr` for an enum of unit variants | `as_str, display, from_str, rename_all = snake_case` (or `"snake_case"`) on the enum |
| a struct with private fields, a getter each and a `new`, for each variant with named fields | `#[vitrina::variants]` above the derives |

## Examples

```rust
#[derive(vitrina::View)]
#[view(view = none, new(const), get(by = copy, const, bound = "T: Copy"))]
pub struct Cell<T> {
  /// The row, from zero.
  row: u32,
  value: T,
  #[view(get(by = as_ref))]
  tag: Option<[u8; 2]>,
}

#[derive(vitrina::View)]
pub struct Id(#[view(get(rename = get, by = copy, const))] u64);

const CELL: Cell<char> = Cell::new(1, 'a', Some([1, 2]));
const VALUE: char = CELL.value();
assert_eq!((CELL.row(), VALUE, CELL.tag()), (1, 'a', Some(&[1, 2])));
assert_eq!(Id(7).get(), 7);
```

```rust
#[derive(vitrina::View)]
#[view(new, setter, with)]
pub struct Column {
  #[view(setter(into), with(into), new(into))]
  name: String,
  #[view(get(rename = is_exact, const))]
  exact: bool,
  #[view(optional, maybe_set, clear, default)]
  width: Option<u32>,
  // Read only: the type's `setter` and `with` stop here.
  #[view(get(by = ref), skip(setter, with))]
  origin: [u8; 2],
}

let mut column = Column::new("id", true, [1, 2]).with_name("key").with_width(8);
assert_eq!((column.name(), column.width(), column.origin()), ("key", Some(8), &[1, 2]));
column.set_exact(false).maybe_set_width(Some(9)).clear_width();
assert_eq!((column.is_exact(), column.width()), (false, None));
```

```rust
use std::collections::{BTreeSet, HashMap};

// The lists only grow, through their builders.
#[derive(vitrina::View, Default)]
#[view(skip(push, extend, insert, remove, pop, retain, truncate, take))]
pub struct Request {
  #[view(seq(item = header, len))]
  headers: Vec<String>,
  #[view(map(item = score, get, contains_key))]
  scores: HashMap<String, u32>,
  #[view(set(item = tag, contains))]
  tags: BTreeSet<String>,
}

let request = Request::default()
  .with_header(String::from("accept"))
  .with_score(String::from("ada"), 3)
  .with_tag(String::from("new"));
assert_eq!((request.headers_len(), request.get_score("ada")), (1, Some(&3)));
assert!(request.contains_score("ada") && request.contains_tag("new"));
```

```rust
use core::num::ParseIntError;

fn parse_retries(s: &str) -> Result<u32, ParseIntError> {
  s.parse()
}

#[derive(vitrina::View)]
#[view(new, try_new(error = ParseIntError), default(fields))]
pub struct Options {
  #[view(default(value = 8080, fn, const))]
  port: u16,
  #[view(new(ctor = try_new, type = &str, fn = parse_retries, try))]
  retries: u32,
}

assert_eq!((Options::new(2).port(), Options::DEFAULT_PORT), (8080, 8080));
assert_eq!(Options::try_new("5").map(|options| options.retries()), Ok(5));
assert!(Options::try_new("five").is_err());
assert_eq!((Options::default().port(), Options::default().retries()), (8080, 0));
```

`#[vitrina::variants]` turns `KeySize { … }` into `KeySize(KeySize)`. Its `new` is `pub(crate)` unless
`view(...)` says otherwise, and `prefix`, `suffix` and `#[variant(rename = …)]` name the structs.

```rust
#[vitrina::variants]
#[derive(Debug, vitrina::View)]
#[view(unwrap)]
pub enum ModelError {
  KeySize { definition: String, has: usize },
  Empty,
}

let error = ModelError::KeySize(KeySize::new(String::from("user"), 3));
assert!(error.is_key_size());
assert_eq!(error.unwrap_key_size().definition(), "user");
```

## Keep the surface small

**On by default:** `get` on every field, `x_ref` on `optional` fields, `is` on every variant, the
rows of `optional(seq)`, `optional(map)` and `optional(set)` that read, and the rows that write of
the other three: `insert`, `extend`, `remove`, `retain`, `take` and, with an `item`, `with`; on
`seq` also `push`, `pop` and `truncate`.

**The derive also implements vitrina's view traits for the type itself**, `Viewable` and its
relatives, so that a field of this type has a default getter in another type. Those impls are part of
your public API. By default the view is `&Self`. On the type, `view = copy` makes it a copy, for a
`Copy` type, and **`view = none` writes no impl: take it when a public API must not change.** A field
of this type elsewhere then needs `get(by = ref)` or `get(by = copy)`.

Everything else is off until you ask. To switch off what nobody calls:

| Where | Write |
| --- | --- |
| all getters of the type | `skip(get)` on the type; a field's own `get` switches its getter on again |
| a family on one field | `skip(setter, with)` on the field |
| everything on one field | `skip` on the field |
| rows of one collection | `seq(item = header, pop = false, truncate = false)` on the field |
| rows of every collection | `skip(insert, remove, retain)` on the type (`skip(map)` targets the `map` shape; write `optional(seq(map = false))` for the `map` combinator row) |
| the builder that adds one element | `seq(item = header, with = false)`; `skip(with)` is the setter's `with_x` alone |
| not off, but not public | bare `vis = pub(crate)` on a type or field, or `vis = pub(crate)` in one entry (which wins) |

An entry on the type is the default for every field, and a field's own entry merges into it. A flag
goes off with `= false`, as in `get(const = false)`.

## Mistakes, and what the compiler says

| Message | Cause and cure |
| --- | --- |
| `` `Opaque` has no `vitrina::Viewable` impl `` | the default getter of a field whose type has no view: `get(by = ref)` or `get(by = copy)` |
| `` a field whose type is a type parameter of the item has no const view: write `const = false` on this field `` | `get(const)` on the type reaches a field `value: T` |
| `` `into` and `try_into` call a trait method, which a `const fn` cannot: write `const = false` `` | `setter(const, into)`: drop one of the two |
| `` `maybe_set` needs the `optional` word on the field `` | add `optional`; the macro does not guess from the type |
| ``field `x_ref`: two generated methods are named `x_ref`; the other one comes from field `x` `` | `rename = …` in one entry, or `skip` one |
| `` a field of a tuple struct with several fields needs `rename = ...` to name its methods `` | `#[view(rename = first)]` on each field, or a struct with named fields |
| `` `try` in a field's constructor entry needs a fallible constructor, one declared by `try_new` `` | `try_new(error = E)` on the type, and `ctor = try_new` in the field's entry |
| `` automatic `default` requires a declared field default when no zero-argument `new` is active. Declare one or use `default(fields)` `` | `default(fields)` on the type, or a `default` on each field |
| `` `unwrap` returns the value inside a variant with exactly one unnamed field, and this variant has another shape `` | `#[vitrina::variants]` for a variant with named fields |

## Versions, features and the reference

- 0.2 renames `set` to `setter`, `vec` to `seq`, `members` to `set`, `option` to `optional`, and
  `option_vec`/`option_map`/`option_members` to `optional(seq)`/`optional(map)`/`optional(set)`,
  adds bare `vis = ...`, unifies attribute values (`init = "make_id"` /
  `default = "make_id"` for path calls, bare expressions for values, `fn = |...| ...` for closures,
  bare or quoted `rename_all`, and removes `init(path = ...)` and `default(path = ...)`). Look at
  the version in `Cargo.lock` first.
- `std` and `derive` are on by default. `derive` brings `View` and `variants`. Without `std`, `alloc`
  gives the heap types. With neither, the crate is `no_std` and allocates nothing. `allocator_api`
  (Rust 1.100+) generalizes `Vec<T, A>` and `Box<T, A>` views, viewers, `Sequence`, `Layer` and
  `Nested` over any `core::alloc::Allocator` (pass the list to `new` rather than `default` for
  non-`Global` allocators, and write `seq(take = false, replace)` when `A` has no `Default`).
- A library with tiers of its own passes each one on, since `std` does not imply `alloc`:
  `std = ["vitrina/std"]` and `alloc = ["vitrina/alloc"]`, over the dependency
  `vitrina = { version = "0.2", default-features = false, features = ["derive"] }`.
- The whole reference, with every option and limit, is the documentation of the `View` derive macro
  and of the `variants` attribute macro: <https://docs.rs/vitrina>, or `src/lib.rs` of the
  `vitrina-derive` crate in the registry's sources. If an option is not there, it does not exist.
