//! The proc-macro entry point of vitrina.
//!
//! This crate holds the entry points and nothing else: it parses the input with `syn`, hands the
//! `#[view(...)]` attributes to `vitrina-grammar`, asks `vitrina-codegen` to emit the code of
//! the model that comes back, and returns the tokens. A proc-macro crate cannot be linked by a
//! library, so the parser and the emitters live in crates of their own. Use the derive and the
//! attribute macro [`macro@variants`] through the `vitrina` crate, which re-exports them.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

use proc_macro::TokenStream;
use syn::{DeriveInput, parse_macro_input};
use vitrina_codegen::ItemModel;

/// Derives vitrina's accessors, constructors and enum helpers for a struct or an enum, as the
/// `#[view(...)]` attributes on it ask.
///
/// The derive writes impls and never the item. A refusal is a `compile_error!` at the offending
/// token.
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use vitrina::View;
///
/// #[derive(View)]
/// #[view(new, setter)]
/// pub struct Server {
///   port: u16,
///   name: String,
/// }
///
/// let mut server = Server::new(80, String::from("main"));
/// server.set_port(8080);
/// assert_eq!((server.port(), server.name()), (8080, "main"));
/// ```
///
/// # The attribute
///
/// `#[view(...)]` stands on the type, on a field and on a variant. A bare `#[view]` is
/// equivalent to `#[view()]`.
///
/// - **Words.** Each word is the name of a family of methods: `get`, `ref`, `mut`, `ref_mut`,
///   `into`, `setter`, `with`, `clear`, `update`, `maybe_set`, `maybe_with`, `without`, `take`,
///   `replace`, `toggle`, `set_if` and `with_if` on a field; `is`, `unwrap` and `try_unwrap` on a
///   variant; and `skip`, `new`, `try_new` and `default`. Keywords are words too: `ref`, `mut`,
///   `fn`, `try`.
/// - **Entries.** An entry without `name` configures its family's default method, and `rename = n`
///   renames it. An entry with `name = n` adds another method of the family.
/// - **Inheritance.** A type-level entry sets the defaults of every field or variant, and a field's
///   or a variant's own entry merges into them option by option: a flag is switched off with `=
///   false`, as in `get(const = false)`; `attrs` and `bound` append; every other option replaces
///   the inherited one. A named entry inherits only the visibility. `skip` switches every family
///   off for a field, and `skip(setter, with)` only those named.
/// - **Values.** Every option value follows three rules:
///   - **Short and long:** `word = value` is `word(...)` with its main option alone (`default = 8`
///     is `default(value = 8)`, `init = 8` is `init(value = 8)`).
///   - **Functions and values (`default`, `init`, `fn`):** a quoted string is read as a path
///     (`default = "make_id"`, `default(value = "make_id")`, `init = "make_id"`, and
///     `init(value = "make_id")` call `make_id()`; `fn = "String::len"` names the function). An
///     unquoted value is an expression (`default = 8`, `init = Id::new(7)`, `fn = String::len`,
///     `fn = |v: &String| v.len()`). Text values in `default` or `init` take an expression such as
///     `String::from("hello")`, because a bare string literal is a path; an unquoted function name
///     in `default` or `init` is the function value itself and not a call (write `"make_id"` or
///     `make_id()`); and closures should name their argument types (`|v: &String| …`).
///   - **Types, modules, visibilities, names, bounds, and fixed words:** bare or quoted means the
///     same (`name = x` or `name = "x"`, `type = &[u8]` or `type = "&[u8]"`,
///     `crate = ::my::vitrina` or `crate = "::my::vitrina"`, `rename_all = snake_case` or
///     `rename_all = "snake_case"`).
///   - **Text literals:** `doc = "…"`, `str = "…"`, `alias = "…"`, and file-path `debug = "…"`
///     always take a string literal as text.
/// - **Common options**, on every generated method: `const`, `vis = …` (the type's visibility by
///   default, overridable for every method of a type, field or variant with a bare `vis = …`, where
///   an entry's own `vis` wins), `attrs(...)` (attributes copied onto the method, such as
///   `attrs(inline)` or `attrs(cfg(unix))`), `doc = "…"` and `bound = …` (extra where-predicates).
///
/// A direct field-level `bound = …` applies to that field's generated methods, including named and
/// inherited entries and its default function or constant. Active fields also add their bounds to
/// constructors and `Default`. A field's `cfg` gates its bounds there. These bounds do not constrain
/// the type, other fields' methods or the type's view trait implementations. Repeated bounds append,
/// and a quoted value can contain several comma-separated predicates.
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use vitrina::View;
///
/// #[derive(View)]
/// #[view(new, view = none)]
/// struct Cache<T> {
///   #[view(bound = "T: Copy", get(by = copy))]
///   value: T,
/// }
///
/// assert_eq!(Cache::new(7_u32).value(), 7);
/// let _cache = Cache { value: String::from("entry") };
/// ```
///
/// # Getters
///
/// Getters are on by default; a type-level `skip(get)` switches them off.
///
/// | Entry | Generates |
/// |---|---|
/// | `get` | `fn x(&self) -> View<'_, T>`, the most effective view of the field: `&str` for a `String`, `&[T]` for a `Vec<T>`, a copy for a `u64`. With `const`, a `const fn`. |
/// | `get(by = ref)`, `get(by = copy)` | the field by reference, or by copy, bypassing the view traits |
/// | `get(by = as_ref)` | `fn x(&self) -> Option<&U>` for an `Option<U>`, whatever `U` is; a `const fn` unless `const = false` |
/// | `get(type = R, fn = f)` | `fn x(&self) -> R { f(&self.x) }`, in place of the view; `f` may be a quoted path, bare path, or closure |
/// | `get(name = n, type = R, fn = f)` | another getter, `fn n(&self) -> R { f(&self.x) }` |
/// | `mut` | `fn x_mut(&mut self) -> ViewMut<'_, T>`, the mutable view: `&mut str` for a `String` |
/// | `ref`, `ref_mut` | `fn x_ref(&self)` and `fn x_ref_mut(&mut self)`, the storage itself: `&String` |
/// | `into` | `fn into_x(self) -> T` |
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use vitrina::View;
///
/// #[derive(View)]
/// pub struct User {
///   #[view(mut, ref, into, get(name = name_len, type = usize, fn = String::len))]
///   name: String,
///   #[view(get(by = copy, const))]
///   id: u64,
///   #[view(get(by = ref))]
///   scores: [u8; 3],
/// }
///
/// let mut user = User { name: String::from("ada"), id: 7, scores: [1, 2, 3] };
/// assert_eq!(user.name(), "ada");
/// assert_eq!(user.name_len(), 3);
/// user.name_mut().make_ascii_uppercase();
/// assert_eq!(user.name_ref().len(), 3);
/// assert_eq!((user.id(), user.scores()), (7, &[1, 2, 3]));
/// assert_eq!(user.into_name(), "ADA");
/// ```
///
/// A field whose type is a type parameter of the item, `value: T`, has no `const` getter through its
/// view: `T`'s view cannot be named in a `const fn`, and a `const` there is refused. A `const` getter
/// that bypasses the view traits works, such as `get(by = copy, const, bound = "T: Copy")`.
///
/// The only field of a tuple struct is called `inner`, so its getter is `inner()`, and `rename`
/// changes that. With several fields, each one that generates a method needs a `rename`. A field
/// whose name is a Rust keyword (such as `r#type` or `r#gen`) gets a trailing `_` on its default
/// getter (`type_()`, `gen_()`), while prefixed methods keep the unraw name (`set_type`,
/// `into_type`).
///
/// # The docs of a method
///
/// Each method of a field starts with the field's own docs. A generated sentence follows, such as
/// "Returns the view of `name`.", and an entry's `doc = "…"` replaces that sentence only.
///
/// # Setters and builders
///
/// These are opt in. A method that takes `&mut self` returns `&mut Self`, one that takes `self`
/// returns `Self` and is `#[must_use]`.
///
/// | Family | Default method |
/// |---|---|
/// | `setter` | `fn set_x(&mut self, v: T) -> &mut Self` |
/// | `with` | `fn with_x(self, v: T) -> Self` |
/// | `clear` | `fn clear_x(&mut self) -> &mut Self`, which assigns `Default::default()` (the type's default, not a field `default = …`) |
/// | `update` | `fn update_x(&mut self, f: impl FnOnce(&mut T)) -> &mut Self` |
/// | `take` | `fn take_x(&mut self) -> T`, through `core::mem::take`, leaving the default of its type (not a field `default = …`); borrows the field (refused on `#[repr(packed)]` structs, E0793) |
/// | `replace` | `fn replace_x(&mut self, v: T) -> T`, through `core::mem::replace`, with no `Default` bound; `const` when asked; borrows the field (refused on `#[repr(packed)]` structs, E0793) |
///
/// `setter` and `with` take these options as well: `type = A` with `fn = f` (a path or closure),
/// to take an `A` and convert it; `into`, to take `impl Into<T>`; `try_into`, to take any
/// `TryInto<T>` and return a `Result`; and `try` with `error = E`, for a fallible `fn`, which
/// then returns `Result<_, E>`.
///
/// A mutable `setter(try_into, error = E)` with an owned error type can be saved and called
/// repeatedly. Select the input type when saving it, as in `Type::set_field::<V>`. When the error's
/// lifetime is entirely hidden, rustc infers it from the conversion's `From` bound independently of
/// the receiver borrow. Write `Error<'_>` when the error lifetime should follow the receiver
/// borrow.
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use core::num::ParseIntError;
///
/// use vitrina::View;
///
/// fn parse_port(s: &str) -> Result<u16, ParseIntError> {
///   s.parse()
/// }
///
/// #[derive(View)]
/// #[view(setter, with)]
/// pub struct Server {
///   #[view(
///     setter(name = set_port_str, type = &str, fn = parse_port, try, error = ParseIntError),
///     update,
///     clear,
///   )]
///   port: u16,
///   #[view(setter(into), with(into, rename = named))]
///   name: String,
/// }
///
/// let mut server = Server { port: 80, name: String::new() };
/// server.set_port(81).set_name("edge");
/// server.update_port(|port| *port += 1);
/// assert_eq!((server.port(), server.name()), (82, "edge"));
/// assert!(server.set_port_str("x").is_err());
/// server.clear_port();
/// assert_eq!(server.port(), 0);
/// let server = server.with_port(443).named("main");
/// assert_eq!((server.port(), server.name()), (443, "main"));
/// ```
///
/// # Field shapes: `optional` and `seq`
///
/// A field states its shape with a word, since a type's spelling does not tell an `Option` or a
/// `Vec` for sure.
///
/// - **`optional`:** `setter` and `with` take the inner type and wrap it in `Some`; `clear` and
///   `without` assign `None`; `maybe_set` and `maybe_with`, which take the whole `Option`, need the
///   word; `replace` is unchanged by `optional` and takes the whole `Option<T>` (unlike the
///   `replace` row inside `optional(seq)`, `optional(map)` and `optional(set)`, which wraps a bare
///   collection in `Some`); `x_ref` is on by default and returns `Option<&T>`, while `ref_mut` is
///   opt in and writes `x_ref_mut` returning `Option<&mut T>`.
/// - **`seq`,** or `seq(item = singular)`: the table of list methods, through the runtime's
///   `Sequence`, and `clear` empties the list. On by default: `push`, `extend`, `insert`, `remove`,
///   `pop`, `retain`, `truncate`, `take`, and the append builder `with`, which needs a singular.
///   Opt in: `len`, `is_empty`, `at`, `at_mut`, `contains`, `iter`, `iter_mut` and `replace`. Each
///   switches with `seq(pop = false)` and takes `vis`, `attrs`, `doc`, `rename` and `bound`.
///   `take` needs `Default`; a list over a non-`Default` allocator writes
///   `#[view(seq(take = false, replace))]`.
/// - **Flags:** `toggle` flips a `bool`; `set_if` and `with_if` set it to `true` when their
///   argument is.
///
/// `tags: Vec<String>` under `seq(item = tag)` gets these rows. Without `item` each row is
/// `tags_<key>`, as `tags_push` and `tags_at`, `take` is still `take_tags`, and there is no `with`:
///
/// | Key | Method | Returns |
/// |---|---|---|
/// | `len`, `is_empty` | `tags_len(&self)`, `tags_is_empty(&self)` | `usize`, `bool` |
/// | `at`, `at_mut` | `tag_at(&self, index: usize)`, `tag_at_mut(&mut self, index: usize)` | `Option<&String>`, `Option<&mut String>` |
/// | `contains` | `contains_tag(&self, value: &String)` | `bool` |
/// | `iter`, `iter_mut` | `tags_iter(&self)`, `tags_iter_mut(&mut self)` | the slice's iterators |
/// | `push` | `push_tag(&mut self, value: String)` | `&mut Self` |
/// | `with` | `with_tag(self, value: String)`, which appends | `Self` |
/// | `extend` | `tags_extend(&mut self, iter)` | `&mut Self` |
/// | `insert` | `insert_tag(&mut self, index: usize, value: String)` | `&mut Self` |
/// | `remove` | `remove_tag(&mut self, index: usize)` | `String`, the item removed |
/// | `pop` | `pop_tag(&mut self)` | `Option<String>` |
/// | `retain` | `tags_retain(&mut self, f: impl FnMut(&String) -> bool)` | `&mut Self` |
/// | `truncate` | `tags_truncate(&mut self, len: usize)` | `&mut Self` |
/// | `take` | `take_tags(&mut self)` | the list |
/// | `replace` | `replace_tags(&mut self, value: Vec<String>)` | the previous list (opt in) |
///
/// `skip(with)` switches off the setter family's `with_tags`. The append builder, in this table and
/// in those of `map` and `set`, goes off with `seq(with = false)` or `skip(seq(with))`.
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use vitrina::View;
///
/// #[derive(View, Default)]
/// #[view(setter, with)]
/// pub struct Request {
///   #[view(optional, maybe_set, without, take)]
///   timeout: Option<u64>,
///   #[view(seq(item = header, len, contains))]
///   headers: Vec<String>,
///   #[view(toggle, set_if, with_if)]
///   verbose: bool,
/// }
///
/// let mut request = Request::default()
///   .with_timeout(30)
///   .with_header(String::from("accept"))
///   .with_verbose_if(true);
/// assert_eq!(request.take_timeout(), Some(30));
/// request.maybe_set_timeout(Some(5)).push_header(String::from("host"));
/// assert_eq!((request.timeout(), request.headers_len()), (Some(5), 2));
/// assert!(request.contains_header(&String::from("host")));
/// assert_eq!(request.pop_header().as_deref(), Some("host"));
/// request.toggle_verbose();
/// let request = request.without_timeout();
/// assert_eq!((request.timeout(), request.verbose()), (None, false));
/// ```
///
/// # Maps and sets: `map` and `set`
///
/// - **`map`,** or `map(item = singular)`: the table of map methods, through the runtime's
///   `Mapping` and `MapLookup`, for a `HashMap`, a `BTreeMap`, or an `IndexMap` under the runtime's
///   `indexmap_2` feature. On by default: `insert`, `extend`, `remove`, `retain`, `take`, and the
///   append builder `with`, which needs a singular. Opt in: `len`, `is_empty`, `get`, `get_mut`,
///   `contains_key` and `replace`. `clear` and `without` empty the map.
/// - **`set`,** or `set(item = singular)`: the set's table, through `Set` and `SetLookup`, for a
///   `HashSet`, a `BTreeSet` or an `IndexSet`. On by default: `insert`, `extend`, `remove`,
///   `retain`, `take` and `with`. Opt in: `len`, `is_empty`, `contains` and `replace`. To generate
///   a setter (`set_x`), write `setter`.
/// - **The rows.** A lookup takes any form the key or member borrows as, `get_score("ada")` for a
///   `String` key. `insert` and `remove` return what the collection's own methods return, and the
///   append builder drops a value it replaces. On an `IndexMap` or `IndexSet`, `remove` keeps the
///   order of the rest; `x_ref_mut().swap_remove(&k)` is the O(1) form. Each row switches with
///   `map(remove = false)` and takes `vis`, `attrs`, `doc`, `rename` and `bound`, and
///   `skip(insert)` switches off the row of each table that has the key. `skip(map)` always names
///   the `map` shape and not the `map` row of `optional(...)`; to turn that combinator row off,
///   write `optional(seq(map = false))` or `skip(optional(seq(map)))` (and likewise for `map` and
///   `set`).
/// - **`take`** needs the field's type to be `Default`: a map or set whose hasher has none writes
///   `map(take = false, replace)` or `set(take = false, replace)`.
///
/// `scores: HashMap<String, u32>` under `map(item = score)` gets these rows. Without `item` each
/// row is `scores_<key>`, as `scores_get` and `scores_contains_key`, and there is no `with`:
///
/// | Key | Method | Returns |
/// |---|---|---|
/// | `len`, `is_empty` | `scores_len(&self)`, `scores_is_empty(&self)` | `usize`, `bool` |
/// | `get`, `get_mut` | `get_score(&self, key: &Q)`, `get_score_mut(&mut self, key: &Q)` | `Option<&u32>`, `Option<&mut u32>` |
/// | `contains_key` | `contains_score(&self, key: &Q)` | `bool` |
/// | `insert` | `insert_score(&mut self, key: String, value: u32)` | `Option<u32>`, the value it replaces |
/// | `with` | `with_score(self, key: String, value: u32)` | `Self` |
/// | `extend` | `scores_extend(&mut self, iter)` | `&mut Self` |
/// | `remove` | `remove_score(&mut self, key: &Q)` | `Option<u32>`, the value removed |
/// | `retain` | `scores_retain(&mut self, f: impl FnMut(&String, &mut u32) -> bool)` | `&mut Self` |
/// | `take` | `take_scores(&mut self)` | the map |
/// | `replace` | `replace_scores(&mut self, value: HashMap<String, u32>)` | the previous map (opt in) |
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use std::collections::HashMap;
///
/// use vitrina::View;
///
/// #[derive(View, Default)]
/// pub struct Scoreboard {
///   #[view(map(item = score, get, contains_key, len))]
///   scores: HashMap<String, u32>,
/// }
///
/// let mut board = Scoreboard::default().with_score(String::from("ada"), 3);
/// assert_eq!(board.insert_score(String::from("ada"), 5), Some(3));
/// assert_eq!(board.get_score("ada"), Some(&5));
/// assert!(board.contains_score("ada"));
/// board.scores_extend([(String::from("bob"), 1)]).scores_retain(|_, score| *score > 1);
/// assert_eq!(board.scores_len(), 1);
/// assert_eq!(board.remove_score("ada"), Some(5));
/// ```
///
/// `tags: BTreeSet<String>` under `set(item = tag)` gets `tags_len`, `tags_is_empty`,
/// `contains_tag(&self, member: &Q) -> bool`, `insert_tag(&mut self, member: String) -> bool`,
/// which is whether the member is new, `with_tag(self, member) -> Self`, `tags_extend`,
/// `remove_tag(&mut self, member: &Q) -> bool`, which is whether it was there, `tags_retain` and
/// `take_tags`:
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use std::collections::BTreeSet;
///
/// use vitrina::View;
///
/// #[derive(View, Default)]
/// pub struct Article {
///   #[view(set(item = tag, contains), clear)]
///   tags: BTreeSet<String>,
/// }
///
/// let mut article = Article::default().with_tag(String::from("rust"));
/// assert!(article.insert_tag(String::from("macros")));
/// assert!(!article.insert_tag(String::from("rust")));
/// assert!(article.contains_tag("macros"));
/// assert!(article.remove_tag("macros"));
/// article.clear_tags();
/// assert!(article.tags().is_empty());
/// ```
///
/// # Optional collections: `optional(seq)`, `optional(map)` and `optional(set)`
///
/// When a field stores `Option<C>` and absent (`None`) must stay distinct from present-and-empty
/// (`Some(empty)`), the runtime implements `Sequence`, `Mapping`, `MapLookup`, `Set` and
/// `SetLookup` for `Option<C>` whenever `C: Default`, and adds `OptionalSequence`,
/// `OptionalMapping` and `OptionalSet` for optional-collection combinators and accessors.
///
/// - **Existing collection tables on `Option<C>`:** `seq`, `map` and `set` work directly on
///   `Option<C>`. Reads treat `None` as empty; adding writes (`push`, `with`, `extend`, `insert`)
///   materialise `Some(C::default())` first; in-place edits (`remove`, `pop`, `retain`, `truncate`,
///   `at_mut`, `get_mut`, `iter_mut`) do nothing on `None` without creating a collection; `clear`
///   and `without` empty `Some(c)` into `Some(empty)` while keeping `None` as `None`; `take` leaves
///   `None`.
/// - **Optional-collection tables:** `optional(seq)`, `optional(map)` and `optional(set)` add the
///   rows exclusive to optional collections, each forwarded through a single trait call:
///   - Read rows (on by default): `map`, `map_or`, `map_or_else`, `is_some_and`, `is_none_or`,
///     `map_into`, `as_deref`, `is_none_or_empty`, plus `or_empty` on `optional(seq)`.
///   - Mutating rows (opt in): `map_mut`, `as_deref_mut`, `or_insert_default`, `or_insert_with`,
///     `replace`, `set_none`, plus `map_each` on `optional(seq)` and `optional(map)`. In these
///     tables, `replace` writes `<stem>_replace(&mut self, new: Collection) -> Option<Collection>`
///     (wrapping `new` in `Some`), distinct from the type-blind `replace` family's
///     `replace_<stem>(&mut self, value: Option<Collection>) -> Option<Collection>`.
/// - **Composition:** each optional-collection word may stand alone, beside `optional`, or beside
///   its matching collection word (`seq` + `optional(seq)`, `map` + `optional(map)`, `set` +
///   `optional(set)`). Mismatched pairs such as `map` + `optional(seq)` are refused.
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use std::collections::BTreeMap;
///
/// use vitrina::View;
///
/// #[derive(View, Default)]
/// pub struct Filter {
///   #[view(seq(item = tag, len), clear, optional(seq(map_each, set_none)))]
///   tags: Option<Vec<String>>,
///   #[view(map(item = label, get), clear, optional(map(map_each, set_none)))]
///   labels: Option<BTreeMap<String, u32>>,
/// }
///
/// let mut filter = Filter::default();
/// assert!(filter.tags_is_none_or_empty());
/// assert_eq!(filter.tags_or_empty(), &[] as &[String]);
/// filter.push_tag(String::from("a"));
/// filter.tags_map_each(|tag| tag.make_ascii_uppercase());
/// assert_eq!(filter.tags_or_empty(), &[String::from("A")]);
/// filter.clear_tags();
/// assert_eq!(filter.tags_as_deref(), Some(&[] as &[String]));
/// filter.tags_set_none();
/// assert_eq!(filter.tags_as_deref(), None);
///
/// filter.insert_label(String::from("tier"), 2);
/// filter.labels_map_each(|_, v| *v += 1);
/// assert_eq!(filter.get_label("tier"), Some(&3));
/// filter.labels_set_none();
/// assert!(filter.labels_is_none_or_empty());
/// ```
///
/// # Constructors
///
/// Constructors are opt in, and there may be several. At type level, each `new(...)` or
/// `try_new(...)` declares one: `name = n` names it, `args(p: T, …)` adds parameters that are not
/// fields, and a `try_new` names its `error = E`. A field is a parameter of each constructor, in
/// declaration order, unless it has a `default` or a field-level `new(...)` initialises it:
///
/// - `new(arg)` keeps the field a parameter although it has a default;
/// - `new(init = "path")` or `new(init(value = "path"))` calls `path()`, and `new(init = expr)` or
///   `new(init(value = expr))` evaluates `expr`, which may use the `args`;
/// - `new(into)`, or `new(type = A, fn = f)` (a path or closure), converts the parameter, and
///   `try` makes the conversion fallible, in a `try_new` only;
/// - `ctor = n` restricts the entry to the constructor `n`.
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use core::num::ParseIntError;
///
/// use vitrina::View;
///
/// fn parse_retries(s: &str) -> Result<u32, ParseIntError> {
///   s.parse()
/// }
///
/// #[derive(View)]
/// #[view(
///   skip(get),
///   new(const),
///   new(name = with_capacity, args(cap: usize)),
///   try_new(error = ParseIntError),
/// )]
/// pub struct Pool {
///   #[view(default = 8)]
///   size: usize,
///   #[view(
///     default = "Vec::new",
///     new(ctor = with_capacity, init = Vec::with_capacity(cap)),
///   )]
///   items: Vec<u8>,
///   #[view(new(ctor = try_new, type = &str, fn = parse_retries, try))]
///   retries: u32,
/// }
///
/// const fn fixed() -> Pool {
///   Pool::new(3)
/// }
///
/// let pool = fixed();
/// assert_eq!((pool.size, pool.retries), (8, 3));
/// assert!(Pool::with_capacity(1, 16).items.capacity() >= 16);
/// assert_eq!(Pool::try_new("5").unwrap().retries, 5);
/// assert!(Pool::try_new("five").is_err());
/// ```
///
/// A constructor parameter is named as its field is, so a constant or a unit struct in scope with
/// that name turns the parameter into a pattern (E0530): give the field a `rename`, or initialise
/// it from an `args` parameter. A type or const parameter of the item named like a constructor
/// parameter is refused.
///
/// A field with `default` constructs its initial value through `Default::default()`. On a type
/// carrying an allocator parameter (`struct Custom<A: Allocator = Lane>`), a `Vec<T, A>` only
/// implements `Default` for `Global`, so a constructor that fills such a list by itself is
/// unavailable for a custom allocator `Lane`: omit `default` (or use `new(arg)`) so the caller
/// passes the list to `new`.
///
/// # `Default`
///
/// A type-level `default` generates `impl Default`:
///
/// - when an active `new` takes no parameter, `default()` calls it, so that the two cannot differ;
/// - otherwise each active field takes its own `default`, and a field without one is an error in
///   that configuration;
/// - `default(fields)` builds field by field whatever the constructors are, and a field without a
///   `default` takes `Default::default()`, as `derive(Default)` does;
/// - `default(new = n)` calls the constructor `n`, which takes no parameter.
///
/// Beside a `new` that takes a `cfg`-gated field as a parameter in some configurations only, the
/// first form is refused, since `Default` would change with the configuration: write
/// `default(fields)` or `default(new = n)`.
///
/// `Default` may reuse lint allowances from copied constructor and field default function bounds. An
/// additional `default(bound = …)` predicate without an unconditional matching source needs its
/// allowance on the item.
///
/// A field default function's bounds may also be repeated on constructors and isolated helpers
/// for other fields. Put any lint allowance those repetitions need on the constructor or item.
/// Method-specific attributes remain local except for relief needed by their copied bounds.
/// Rust checks caller-authored types, bounds and expressions where they appear in generated code.
/// With strict deprecation lints, use `Self` for equivalent self-references or add an explicit
/// allowance at the relevant item, method or expression. Rust determines the diagnostics for
/// those lint settings; arbitrary combinations are not guaranteed to compile.
///
/// At field level, `default` is `Default::default()`, `default = "path"` and
/// `default(value = "path")` call `path()`, and `default = expr` and `default(value = expr)`
/// evaluate the expression. Two fields with an inferred default whose types differ in nothing but
/// a lifetime, such as `Vec<&'a str, A>` and `Vec<&'b str, A>`, are refused by rustc (E0283); give
/// them one lifetime, or write the `Default` by hand.
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use vitrina::View;
///
/// #[derive(View)]
/// #[view(new, default)]
/// pub struct Retry {
///   #[view(default(value = 3))]
///   attempts: u32,
///   #[view(new(init(value = 100)))]
///   delay_ms: u64,
/// }
///
/// #[derive(View)]
/// #[view(new, default(fields))]
/// pub struct Window {
///   #[view(default(value = 640))]
///   width: u32,
///   title: String,
/// }
///
/// assert_eq!((Retry::default().attempts(), Retry::default().delay_ms()), (3, 100));
/// assert_eq!(Window::new(String::from("main")).width(), 640);
/// assert_eq!((Window::default().width(), Window::default().title()), (640, ""));
/// ```
///
/// # The options pattern
///
/// A field default's `fn` and `const` options generate its source, `default_x()` and `DEFAULT_X`,
/// which `new`, `Default` and a user's own attributes then share. vitrina reads no serde or clap
/// attribute: name the source yourself, with the type's name for serde, which calls the function
/// from a visitor of its own, where `Self` is not your type.
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use vitrina::View;
///
/// #[derive(View)]
/// #[view(new, default)]
/// pub struct Options {
///   // With serde and clap, this field would also carry
///   // `#[serde(default = "Options::default_port")]` and
///   // `#[arg(default_value_t = Self::DEFAULT_PORT)]`.
///   #[view(default(value = 8080, fn, const))]
///   port: u16,
/// }
///
/// assert_eq!(Options::default_port(), Options::DEFAULT_PORT);
/// assert_eq!(Options::new().port(), 8080);
/// assert_eq!(Options::default().port(), 8080);
/// ```
///
/// `fn(name = n, vis = …)` and `const(name = N)` rename the source and set its visibility.
///
/// # Enums
///
/// Every variant has a predicate, `is_v`, which is `const`. `unwrap` and `try_unwrap`, opt in at
/// enum or variant level, need a variant with one unnamed field: `unwrap_v(self) -> T`, with
/// `unwrap_v_ref` and `unwrap_v_mut`, and `try_unwrap_v(self) -> Result<T, Self>`, which gives the
/// value back. An enum-level entry leaves the other shapes out, and a variant's own entry on one is
/// refused.
///
/// For an enum whose variants are all units, `as_str` returns each variant's string, `display`
/// implements `Display` through it, and `from_str` implements `FromStr` and `TryFrom<&str>`, with
/// `from_str(ignore_case)` and `from_str(trim)` as options. `rename_all = snake_case` (bare or
/// quoted) sets the case of every string, and on a variant `str = "…"` sets its own and
/// `alias = "…"` adds another that `from_str` accepts (both take string literals as text).
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use vitrina::View;
///
/// #[derive(Debug, PartialEq, Eq, View)]
/// #[view(unwrap, try_unwrap)]
/// pub enum Event {
///   Tick,
///   Key(char),
///   Resize { w: u32, h: u32 },
/// }
///
/// #[derive(Debug, PartialEq, Eq, View)]
/// #[view(as_str, display, from_str, rename_all = "snake_case")]
/// pub enum Mode {
///   Fast,
///   #[view(str = "slow-mode", alias = "slow")]
///   Slow,
/// }
///
/// assert!(Event::Resize { w: 1, h: 2 }.is_resize());
/// assert_eq!(Event::Key('q').unwrap_key(), 'q');
/// assert_eq!(Event::Tick.try_unwrap_key(), Err(Event::Tick));
/// assert_eq!((Mode::Fast.as_str(), Mode::Slow.to_string()), ("fast", String::from("slow-mode")));
/// assert_eq!("slow".parse::<Mode>().ok(), Some(Mode::Slow));
/// ```
///
/// # The item
///
/// - `crate = path` sets the path to the runtime, for a crate that reaches vitrina through a
///   re-export: `crate = my_crate::vitrina`.
/// - `view = ref | copy | none` chooses the type's own view, so that a field of this type has one:
///   `&Self` by default, a copy, or no impl for one written by hand. The impls of the view traits
///   are part of the type's public API, and `view = none` leaves them out.
/// - `debug = stdout | stderr | "path"` prints the expansion.
///
/// # What the derive supports
///
/// For every input inside the surface below, the generated code compiles on Rust 1.87 in edition
/// 2024 and does what these docs say. An input outside it is refused with a
/// `compile_error!`, or listed below as unsupported, where rustc's error is the outcome.
///
/// - **Inside:**
///   - structs, named, tuple and unit, and enums with unit, tuple and struct variants;
///   - type, const and lifetime parameters, with bounds inline or in `where`, and defaults;
///     `?Sized` on a type parameter; and associated types in field types, a projection such as
///     `T::NonNull` included;
///   - `map` and `set` fields whose types implement `Mapping` or `Set`, concrete or naming the
///     item's parameters;
///   - `cfg` on the item, on a field and on a variant, and on a generated method through
///     `attrs(cfg(…))`. vitrina reasons about no configuration: generated items may share a name
///     under `cfg`s the user makes exclusive, such as `#[cfg(unix)]` and `#[cfg(not(unix))]`, and a
///     real overlap is rustc's duplicate-definition error;
///   - `doc`, `cfg_attr`, `deprecated`, the lint levels, `track_caller`, `must_use` and, on a
///     constructor that only your code calls, `target_feature`, forwarded where they apply.
/// - **Refused:**
///   - an identifier with the prefix `__vitrina`, which generated code keeps for itself, in a name,
///     a path, a type, a bound or an `args`;
///   - a type or const parameter named like a constructor parameter or like the item;
///   - `target_feature` on what generated code calls: a constructor that `Default` calls, a field
///     default's `fn` or `const`, or the `from_str` parser;
///   - an `impl Trait` error type in a `try_new`;
///   - two `args` with one name, and a string literal with a suffix, `"copy"const`, where a comma
///     is missing.
/// - **Unsupported, and rustc reports it:**
///   - a constant or a unit struct named like a field used as a constructor parameter (E0530), and
///     a value named like a field in a field's type (E0435);
///   - the prefix `__vitrina` inside a macro's tokens or a format string;
///   - a `try_new` error type that hides a lifetime in a path: write `ParseError<'_>` for
///     `ParseError<'a>` (E0106);
///   - a by-value associated-type projection that hides a lifetime in a path: write
///     `T::Arg<Input<'_>>` or `<T as Trait<'_>>::Out` (E0106);
///   - a mutable `setter(try_into, error = …)` with a borrowed associated-type projection that
///     hides the trait lifetime when the trait impl holds only for constrained lifetimes. Write
///     `#[view(setter(try_into, error = &<Self as Errors<'_>>::Message))]`. The `'_` ties the trait
///     argument to the receiver borrow.
///   - a by-value projection with a visible elided lifetime when rustc cannot prove it is `Sized`:
///     add an explicit bound on the method, such as
///     `bound = "for<'a> <S as Source<'a>>::Input: Sized"`, or an equivalent item `where` clause
///     (E0277);
///   - an input projection containing a type macro is left to rustc to check for `Sized`. An
///     associated type declared `?Sized` may need a bound such as `bound = "T::Arg<u8>: Sized"`,
///     or `bound = "for<'a> T::Arg<&'a str>: Sized"` for a hidden reference. An associated type
///     that is `Sized` by default needs no extra bound.
///   - an independent `default(value = …)` whose well-formedness depends on a fact visible only
///     through an input path with an opaque type argument or a type macro. Add the needed
///     constructor or item bound, such as `bound = "U: 'a"`, for the default helper (E0309).
///   - a nominal wrapper around a `?Sized` type parameter or associated type (`Cell<T>`,
///     `Mutex<T>`, or a user-defined `Inner<T>`) moved by value without a `Sized` bound: write
///     `bound = "T: Sized"` or `bound = "Cell<T>: Sized"` on by-value methods (E0277);
///   - a caller-authored reference that triggers a Rust lint in generated code. For a deprecated
///     item, use `Self` when equivalent, or an explicit local `#[allow(deprecated)]`;
///   - more than about 128 fields under distinct `cfg`s in one `Default` (the macro recursion
///     limit);
///   - a map or set whose key or member lacks its collection's bound, `Eq` and `Hash` or `Ord`:
///     no code can fill it, and rustc names the missing trait at its rows, lookups included;
///   - a user-written table bound with a nested unsized parameter, such as
///     `F: Set<Member = [T; 2]>` with `T: ?Sized`: add `T: Sized` to the same field or row, since
///     generated bounds do not inspect user-written equalities;
///   - a part of a key, value or member that may be unsized and is not a type parameter declared
///     `?Sized` (E0277, naming the type in it that may be). A row bounds `Sized` only such a
///     parameter, where a stated type's element needs it, and, in an item that declares one, the
///     key, value or member it holds by value. Any other such part takes your bound, at its own
///     lifetimes, on the field, the item or each row that names it: an associated type,
///     `<P as Tr<'a>>::Out`; an alias that hides one; a wrapper over a `?Sized` parameter,
///     `W<'a, T>`; a tuple whose last element is one of these; and a key, value or member that a
///     bound makes such a type, as `M: Mapping<Key = (u8, P::Target)>` does in an item with no
///     `?Sized` parameter. Write, for instance, `bound = "W<'a, T>: Sized"` or
///     `bound = "P::Target: Sized"`. An associated type that its trait declares `Sized` needs none.
///     Where two such parts differ only in a lifetime, or are two aliases of one type, bound the
///     type inside them once, `T: Sized` or `P::Target: Sized`: a bound on each can be two
///     candidates to the solver (E0282);
///   - `take` on a map or set whose hasher has no `Default` (E0277): write `map(take = false)` or
///     `set(take = false)`;
///   - a second, different predicate on a `map` or `set` field's type, for a trait its rows
///     require (E0283 or E0284 at the generated method). A row writes its own: a lookup row
///     `MapLookup` or `SetLookup`, whose supertrait is `Mapping` or `Set`, on any field, and the
///     other rows, `clear` and `without`, `Mapping` or `Set` on a field whose type names a
///     parameter of the item in a path's first segment, a const parameter only alone, or as a
///     lifetime outside an expression's labels, or may name one through `Self` or a macro. A
///     predicate in the item's `where` or a field's or row's `bound` on the same type, for one of
///     these traits directly or through a supertrait, is a second where-clause candidate to the
///     trait solver of Rust 1.87 to at least 1.100.1 unless it is the same predicate: spellings
///     that resolve to one type merge, but each written occurrence of a higher-ranked type, a
///     callback such as `fn(&str)` or `Box<dyn Fn(&str)>`, is a type of its own, and a predicate
///     with its own `for<>` binder, such as `for<'x> BTreeMap<&'x str, u8>: Mapping` beside a field
///     `BTreeMap<&'a str, u8>`, is another predicate. The next-generation solver, nightly's
///     default, accepts the code. Name a callback type through one alias,
///     `type Callback = fn(&str);`, in the field and the predicate; write the predicate as the
///     field's type is written; or drop a predicate the item does not need. In an item that
///     declares a parameter `?Sized`, the only kind whose rows bound a key, value or member `Sized`
///     themselves, Rust 1.87 to 1.89 also fail with E0282 on a field whose type writes out a
///     higher-ranked type, at a row that holds one of its projections, `Key<F>`, `Value<F>` or
///     `Member<F>`, by value, when a predicate's subject is that projection: 1.87 at every such
///     row, except a map's Insert, With and Extend on concrete storage; 1.88 also accepts a set's
///     rows on concrete storage; 1.89 refuses only Insert and With and a map's Extend under
///     `Key<F>` on generic storage, and Remove under `Value<F>`. 1.95 and later accept these, and
///     the alias avoids them;
///   - on Rust 1.87 alone, in an item that declares a parameter `?Sized`, a map whose bounds make
///     its key and value two types that differ only in a lifetime, as
///     `M: Mapping<Key = (&'a (), T), Value = (&'b (), T)>` does, at Insert, With and Extend
///     (E0282): use one lifetime;
///   - a `const` getter through the view traits on a field whose type is a projection,
///     `T::NonNull`, which does not normalise there: pin the view with `get(by = ref)`.
#[proc_macro_derive(View, attributes(view))]
pub fn derive_view(input: TokenStream) -> TokenStream {
  let input = parse_macro_input!(input as DeriveInput);
  match expand(&input) {
    Ok(tokens) => tokens.into(),
    Err(err) => err.to_compile_error().into(),
  }
}

/// Parses `input`'s `#[view(...)]` attributes into a model and emits its impls. The grammar
/// spans its refusals; an emitter's refusal, which the grammar did not foresee, falls on the
/// item's name.
fn expand(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
  let (model, lookup) = vitrina_grammar::parse_with_spans(input)?;
  let emitted = match &model {
    ItemModel::Struct(model) => model.emit_impls(),
    ItemModel::Enum(model) => model.emit_impls_with_spans(&lookup),
  };
  emitted.map_err(|err| syn::Error::new(input.ident.span(), err))
}

/// Gives each variant with named fields a struct of its own, with private fields, and makes the
/// variant a newtype around it.
///
/// The fields of a variant are as public as its enum. This macro keeps the short way of writing
/// them, and moves them into a struct whose surface `#[derive(View)]` writes.
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use vitrina::View;
///
/// #[vitrina::variants]
/// #[derive(Clone, Debug, PartialEq, Eq, View)]
/// #[view(unwrap, try_unwrap)]
/// pub enum ModelError {
///   /// The key has another size than was said.
///   KeySize { definition: String, has: usize },
///   Empty,
///   Io(std::io::ErrorKind),
/// }
///
/// let error = ModelError::KeySize(KeySize::new(String::from("user"), 3));
/// assert!(error.is_key_size());
/// let key_size = error.unwrap_key_size();
/// assert_eq!((key_size.definition(), key_size.has()), ("user", 3));
/// ```
///
/// The macro writes this enum and this struct:
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// # use vitrina::View;
/// #[derive(Clone, Debug, PartialEq, Eq, View)]
/// #[view(unwrap, try_unwrap)]
/// pub enum ModelError {
///   /// The key has another size than was said.
///   KeySize(KeySize),
///   Empty,
///   Io(std::io::ErrorKind),
/// }
///
/// /// The key has another size than was said.
/// #[derive(Clone, Debug, PartialEq, Eq, ::vitrina::View)]
/// #[view(new(vis = pub(crate)))]
/// pub struct KeySize {
///   definition: String,
///   has: usize,
/// }
/// ```
///
/// **Write the attribute above the derives.** A derive above it reads the enum as it was written,
/// and its impls do not fit the enum that this macro writes.
///
/// Unit and tuple variants stay as they are. The enum need not derive `View`: the macro adds
/// nothing to it, and its `is_x` and `unwrap_x` come from `View` alone.
///
/// # The struct
///
/// - It has the enum's visibility and the variant's docs. Its fields are private, and keep their
///   own docs and attributes. A `#[view(...)]` on a field belongs to the struct's `View`, and one on
///   the variant to the enum's.
/// - Of the enum's derives it takes `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`
///   and `Hash`, and `derive(...)` adds others.
/// - It derives `View` with `#[view(new(vis = pub(crate)))]`, unless `view(...)` says otherwise.
///   Each field then has a getter, so a field whose type has no view takes
///   `#[view(get(by = ref))]` or `#[view(get(by = copy))]`.
/// - It takes the parameters of the enum that its fields use, in the enum's order. Of their bounds,
///   their defaults and the `where` clause it takes what names no other parameter.
/// - `Self` in a field, as in `Box<Self>`, is the enum.
/// - It takes the `cfg`s of the enum and of the variant, and their `allow`, `warn`, `deny` and
///   `forbid`. Every other attribute stays on the enum or the variant.
///
/// # Options
///
/// They stand on the attribute, and on a variant in `#[variant(...)]`:
///
/// | Option | On the enum | On a variant |
/// |---|---|---|
/// | `prefix = X`, `suffix = X` | go around the variant's name in the struct's name | |
/// | `rename = X` | | the struct's whole name |
/// | `derive(...)` | more derives, for every struct | more derives, for this one |
/// | `view(...)` | replaces `new(vis = pub(crate))` in every struct's `#[view(...)]` | replaces it, or the enum's `view(...)`, for this one |
/// | `crate = path` | the path to the runtime, as in `#[view]` | |
///
/// A name or a path is written bare or quoted, as in `#[view]`.
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// #[vitrina::variants(suffix = Shape, derive(Default), view(new))]
/// #[derive(Clone, Copy, Debug, PartialEq)]
/// pub enum Shape<T> {
///   Circle {
///     #[view(get(by = ref))]
///     radius: T,
///   },
///   #[variant(rename = Oblong, view(new, with))]
///   Rectangle { width: u32, height: u32 },
/// }
///
/// let circle: Shape<f32> = Shape::Circle(CircleShape::new(1.5));
/// assert!(matches!(circle, Shape::Circle(circle) if *circle.radius() == 1.5));
/// // `Oblong` uses no `T`, so it has no parameter.
/// let oblong: Oblong = Oblong::default().with_width(2);
/// assert_eq!((oblong.width(), oblong.height()), (2, 0));
/// ```
///
/// # What it refuses
///
/// An item that is not an enum; a variant with braces and no field; `#[non_exhaustive]` on a variant
/// with named fields; a visibility on a variant or on a field of one that gets a struct;
/// `#[variant(...)]` on a unit or a tuple variant; an option it does not know; a type parameter
/// with the enum's own name where a field of a generated struct names `Self`; and a struct named
/// like the enum, like a type or const parameter of it, or like another of the structs, unless
/// their variants are under different `cfg`s.
///
/// # What to know
///
/// - A struct is an item beside the enum, so its name must be free there. One named like a type of
///   the prelude, such as `String`, hides that type in the module, its own fields included.
/// - An attribute of another derive on the variant, such as serde's or thiserror's, now stands on a
///   variant with one unnamed field.
/// - rustc reports a generated method that nothing can reach and nothing calls (`dead_code`): a
///   getter of a struct that is not public, or a `pub(crate)` `new`. An `#[allow(dead_code)]` on the enum or the variant
///   reaches the struct.
/// - rustc refuses a parameter that only a field turned off by a `cfg` uses (E0392), and the macro
///   cannot tell which parameters a type macro uses beyond those its tokens name.
/// - A field that needs a bound naming a parameter it does not use, as `I::Item` does under
///   `I: Lookup<K>`, does not compile in the struct.
#[proc_macro_attribute]
pub fn variants(args: TokenStream, item: TokenStream) -> TokenStream {
  match expand_variants(args.into(), item.into()) {
    Ok(tokens) => tokens.into(),
    Err(err) => err.to_compile_error().into(),
  }
}

fn expand_variants(
  args: proc_macro2::TokenStream,
  item: proc_macro2::TokenStream,
) -> syn::Result<proc_macro2::TokenStream> {
  let model = vitrina_grammar::parse_variants(args, item)?;
  model
    .emit_item()
    .map_err(|err| syn::Error::new(model.item().ident.span(), err))
}
