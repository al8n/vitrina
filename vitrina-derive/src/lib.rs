//! The proc-macro entry point of vitrina.
//!
//! This crate holds the entry points and nothing else: it parses the input with `syn`, hands the
//! `#[vitrina(...)]` attributes to `vitrina-grammar`, asks `vitrina-codegen` to emit the code of
//! the model that comes back, and returns the tokens. A proc-macro crate cannot be linked by a
//! library, so the parser and the emitters live in crates of their own. Use the derive through
//! the `vitrina` crate, which re-exports it.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

use proc_macro::TokenStream;
use syn::{DeriveInput, parse_macro_input};
use vitrina_codegen::ItemModel;

/// Derives vitrina's accessors, constructors and enum helpers for a struct or an enum, as the
/// `#[vitrina(...)]` attributes on it ask.
///
/// The derive writes impls and never the item. A refusal is a `compile_error!` at the offending
/// token.
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use vitrina::Vitrina;
///
/// #[derive(Vitrina)]
/// #[vitrina(new, set)]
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
/// `#[vitrina(...)]` stands on the type, on a field and on a variant.
///
/// - **Words.** Each word is the name of a family of methods: `get`, `ref`, `mut`, `ref_mut`,
///   `into`, `set`, `with`, `clear`, `update`, `maybe_set`, `maybe_with`, `without`, `take`,
///   `toggle`, `set_if` and `with_if` on a field; `is`, `unwrap` and `try_unwrap` on a variant; and
///   `skip`, `new`, `try_new` and `default`. Keywords are words too: `ref`, `mut`, `fn`, `try`.
/// - **Entries.** An entry without `name` configures its family's default method, and `rename = n`
///   renames it. An entry with `name = n` adds another method of the family.
/// - **Inheritance.** A type-level entry sets the defaults of every field or variant, and a field's
///   or a variant's own entry merges into them option by option: a flag is switched off with `=
///   false`, as in `get(const = false)`; `attrs` and `bound` append; every other option replaces
///   the inherited one. A named entry inherits only the visibility. `skip` switches every family
///   off for a field, and `skip(set, with)` only those named.
/// - **Values.** A name, a path, a type or a where-predicate is written bare or quoted: `name = x`
///   or `name = "x"`, `type = &[u8]` or `type = "&[u8]"`. An expression appears only in `value =
///   …`, where a string literal is a string: `default(value = "abc")`.
/// - **Common options**, on every generated method: `const`, `vis = …` (the type's visibility by
///   default), `attrs(...)` (attributes copied onto the method, such as `attrs(inline)` or
///   `attrs(cfg(unix))`), `doc = "…"` and `bound = …` (extra where-predicates).
///
/// # Getters
///
/// Getters are on by default; a type-level `skip(get)` switches them off.
///
/// | Entry | Generates |
/// |---|---|
/// | `get` | `fn x(&self) -> View<'_, T>`, the most effective view of the field: `&str` for a `String`, `&[T]` for a `Vec<T>`, a copy for a `u64`. With `const`, a `const fn`. |
/// | `get(by = ref)`, `get(by = copy)` | the field by reference, or by copy, bypassing the view traits |
/// | `get(name = n, type = R, fn = f)` | another getter, `fn n(&self) -> R { f(&self.x) }` |
/// | `mut` | `fn x_mut(&mut self) -> ViewMut<'_, T>`, the mutable view: `&mut str` for a `String` |
/// | `ref`, `ref_mut` | `fn x_ref(&self)` and `fn x_ref_mut(&mut self)`, the storage itself: `&String` |
/// | `into` | `fn into_x(self) -> T` |
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use vitrina::Vitrina;
///
/// #[derive(Vitrina)]
/// pub struct User {
///   #[vitrina(mut, ref, into, get(name = name_len, type = usize, fn = String::len))]
///   name: String,
///   #[vitrina(get(by = copy, const))]
///   id: u64,
///   #[vitrina(get(by = ref))]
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
/// A field whose type is a type parameter of the item, `value: T`, has no `const` getter: `T`'s
/// view cannot be named in a `const fn`, and a `const` there is refused.
///
/// # Setters and builders
///
/// These are opt in. A method that takes `&mut self` returns `&mut Self`, one that takes `self`
/// returns `Self` and is `#[must_use]`.
///
/// | Family | Default method |
/// |---|---|
/// | `set` | `fn set_x(&mut self, v: T) -> &mut Self` |
/// | `with` | `fn with_x(self, v: T) -> Self` |
/// | `clear` | `fn clear_x(&mut self) -> &mut Self`, which assigns `Default::default()` |
/// | `update` | `fn update_x(&mut self, f: impl FnOnce(&mut T)) -> &mut Self` |
/// | `take` | `fn take_x(&mut self) -> T`, through `core::mem::take` |
///
/// `set` and `with` take these options as well: `type = A` with `fn = f`, to take an `A` and
/// convert it; `into`, to take `impl Into<T>`; `try_into`, to take any `TryInto<T>` and return a
/// `Result`; and `try` with `error = E`, for a fallible `fn`, which then returns `Result<_, E>`.
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use core::num::ParseIntError;
///
/// use vitrina::Vitrina;
///
/// fn parse_port(s: &str) -> Result<u16, ParseIntError> {
///   s.parse()
/// }
///
/// #[derive(Vitrina)]
/// #[vitrina(set, with)]
/// pub struct Server {
///   #[vitrina(
///     set(name = set_port_str, type = &str, fn = parse_port, try, error = ParseIntError),
///     update,
///     clear,
///   )]
///   port: u16,
///   #[vitrina(set(into), with(into, rename = named))]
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
/// # Field shapes: `option` and `vec`
///
/// A field states its shape with a word, since a type's spelling does not tell an `Option` or a
/// `Vec` for sure.
///
/// - **`option`:** `set` and `with` take the inner type and wrap it in `Some`; `clear` and
///   `without` assign `None`; `maybe_set` and `maybe_with`, which take the whole `Option`, need the
///   word; and `x_ref` and `x_ref_mut` return `Option<&T>` and `Option<&mut T>`.
/// - **`vec`,** or `vec(item = singular)`: the table of list methods, through the runtime's
///   `Sequence`, and `clear` empties the list. On by default: `push`, `extend`, `insert`, `remove`,
///   `pop`, `retain`, `truncate`, `take`, and the append builder `with`, which needs a singular.
///   Opt in: `len`, `is_empty`, `at`, `at_mut`, `contains`, `iter` and `iter_mut`. Each switches
///   with `vec(pop = false)` and takes `vis`, `attrs`, `doc`, `rename` and `bound`.
/// - **Flags:** `toggle` flips a `bool`; `set_if` and `with_if` set it to `true` when their
///   argument is.
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use vitrina::Vitrina;
///
/// #[derive(Vitrina, Default)]
/// #[vitrina(set, with)]
/// pub struct Request {
///   #[vitrina(option, maybe_set, without, take)]
///   timeout: Option<u64>,
///   #[vitrina(vec(item = header, len, contains))]
///   headers: Vec<String>,
///   #[vitrina(toggle, set_if, with_if)]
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
/// # Constructors
///
/// Constructors are opt in, and there may be several. At type level, each `new(...)` or
/// `try_new(...)` declares one: `name = n` names it, `args(p: T, …)` adds parameters that are not
/// fields, and a `try_new` names its `error = E`. A field is a parameter of each constructor, in
/// declaration order, unless it has a `default` or a field-level `new(...)` initialises it:
///
/// - `new(arg)` keeps the field a parameter although it has a default;
/// - `new(init = path)` or `new(init(value = expr))` initialises it, and `expr` may use the `args`;
/// - `new(into)`, or `new(type = A, fn = f)`, converts the parameter, and `try` makes the
///   conversion fallible, in a `try_new` only;
/// - `ctor = n` restricts the entry to the constructor `n`.
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use core::num::ParseIntError;
///
/// use vitrina::Vitrina;
///
/// fn parse_retries(s: &str) -> Result<u32, ParseIntError> {
///   s.parse()
/// }
///
/// #[derive(Vitrina)]
/// #[vitrina(
///   skip(get),
///   new(const),
///   new(name = with_capacity, args(cap: usize)),
///   try_new(error = ParseIntError),
/// )]
/// pub struct Pool {
///   #[vitrina(default(value = 8))]
///   size: usize,
///   #[vitrina(
///     default = Vec::new,
///     new(ctor = with_capacity, init(value = Vec::with_capacity(cap))),
///   )]
///   items: Vec<u8>,
///   #[vitrina(new(ctor = try_new, type = &str, fn = parse_retries, try))]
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
/// # `Default`
///
/// A type-level `default` generates `impl Default`:
///
/// - when a `new` takes no parameter, `default()` calls it, so that the two cannot differ;
/// - otherwise each field takes its own `default`, and a field without one is refused;
/// - `default(fields)` builds field by field whatever the constructors are, and a field without a
///   `default` takes `Default::default()`, as `derive(Default)` does;
/// - `default(new = n)` calls the constructor `n`, which takes no parameter.
///
/// Beside a `new` that takes a `cfg`-gated field as a parameter in some configurations only, the
/// first form is refused, since `Default` would change with the configuration: write
/// `default(fields)` or `default(new = n)`.
///
/// At field level, `default` is `Default::default()`, `default = path` calls `path()`, and
/// `default(value = expr)` is the expression.
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use vitrina::Vitrina;
///
/// #[derive(Vitrina)]
/// #[vitrina(new, default)]
/// pub struct Retry {
///   #[vitrina(default(value = 3))]
///   attempts: u32,
///   #[vitrina(new(init(value = 100)))]
///   delay_ms: u64,
/// }
///
/// #[derive(Vitrina)]
/// #[vitrina(new, default(fields))]
/// pub struct Window {
///   #[vitrina(default(value = 640))]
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
/// use vitrina::Vitrina;
///
/// #[derive(Vitrina)]
/// #[vitrina(new, default)]
/// pub struct Options {
///   // With serde and clap, this field would also carry
///   // `#[serde(default = "Options::default_port")]` and
///   // `#[arg(default_value_t = Self::DEFAULT_PORT)]`.
///   #[vitrina(default(value = 8080, fn, const))]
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
/// `from_str(ignore_case)` and `from_str(trim)` as options. `rename_all = "…"` sets the case of
/// every string, and on a variant `str = "…"` sets its own and `alias = "…"` adds another that
/// `from_str` accepts.
///
/// ```
/// # extern crate vitrina_runtime as vitrina;
/// use vitrina::Vitrina;
///
/// #[derive(Debug, PartialEq, Eq, Vitrina)]
/// #[vitrina(unwrap, try_unwrap)]
/// pub enum Event {
///   Tick,
///   Key(char),
///   Resize { w: u32, h: u32 },
/// }
///
/// #[derive(Debug, PartialEq, Eq, Vitrina)]
/// #[vitrina(as_str, display, from_str, rename_all = "snake_case")]
/// pub enum Mode {
///   Fast,
///   #[vitrina(str = "slow-mode", alias = "slow")]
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
///   `&Self` by default, a copy, or no impl for one written by hand.
/// - `debug = stdout | stderr | "path"` prints the expansion.
///
/// # What the derive supports
///
/// For every input inside the surface below, the generated code compiles, on Rust 1.87 and in
/// editions 2021 and 2024, and does what these docs say. An input outside it is refused with a
/// `compile_error!`, or listed below as unsupported, where rustc's error is the outcome.
///
/// - **Inside:**
///   - structs, named, tuple and unit, and enums with unit, tuple and struct variants;
///   - type, const and lifetime parameters, with bounds inline or in `where`, and defaults;
///     `?Sized` on a type parameter; and associated types in field types;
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
///   - more than about 128 fields under distinct `cfg`s in one `Default` (the macro recursion
///     limit).
#[proc_macro_derive(Vitrina, attributes(vitrina))]
pub fn derive_vitrina(input: TokenStream) -> TokenStream {
  let input = parse_macro_input!(input as DeriveInput);
  match expand(&input) {
    Ok(tokens) => tokens.into(),
    Err(err) => err.to_compile_error().into(),
  }
}

/// Parses `input`'s `#[vitrina(...)]` attributes into a model and emits its impls. The grammar
/// spans its refusals; an emitter's refusal, which the grammar did not foresee, falls on the
/// item's name.
fn expand(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
  let model = vitrina_grammar::parse(input)?;
  let emitted = match &model {
    ItemModel::Struct(model) => model.emit_impls(),
    ItemModel::Enum(model) => model.emit_impls(),
  };
  emitted.map_err(|err| syn::Error::new(input.ident.span(), err))
}
