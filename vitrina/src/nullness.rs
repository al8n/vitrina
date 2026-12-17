//! `Nullness`, the non-null projection of a type argument.

/// The nullness of a type that a schema passes as a type argument, in the scope `S`: its non-null
/// form, which GraphQL writes `T!`.
///
/// `Option<T>` is nullable, and its non-null form is `T`. Every other type is never null, and is
/// its own non-null form. vitrina implements the first kind, for every scope. A generator
/// implements the second kind, in its tree's own scope, for each type its tree needs.
///
/// `S` is a scope: a type that a generated tree defines. Because `S` is local to the crate that
/// holds the tree, the tree may implement this trait for any type, a foreign one included, and two
/// trees in one crate never conflict.
///
/// vitrina implements `Nullness` for `Option<T>` and for nothing else, in every release. A tree
/// implements it for each type it passes, so any other impl in vitrina, a blanket one above all,
/// would conflict with those of every tree that has one.
///
/// # For generated code
///
/// A schema's `Page<User>` is `Page<Option<User>>`, and its `Page<User!>` is `Page<User>`. In the
/// body of `type Page<T>`, a field written `T` is `T`, and a field written `T!` is `T::NonNull`.
/// A generated tree emits:
///
/// - one scope, a public uninhabited enum: `pub enum Scope {}`;
/// - the bound `T: Nullness<Scope>` on each parameter whose non-null form an item reads, directly
///   or through another generic item;
/// - the projection as `T::NonNull`, never as `<T as Nullness<Scope>>::NonNull`. The built-in
///   derives bound each field type whose path starts with a type parameter, and the qualified
///   form starts with the trait;
/// - on a generic struct, a marker field that names each bounded parameter and its projection,
///   `PhantomData<fn() -> (T, T::NonNull)>`. A derive bounds `T::NonNull` only where a field names
///   it, and a struct that wraps another bounded item names no projection of its own;
/// - the identity impl, `type NonNull = Self`, for each type that reaches a bounded parameter,
///   and never an impl for an `Option`. vitrina's covers every scope: a tree's own is E0119 once
///   the inner type has its impl in that scope, and until then it compiles and makes that
///   `Option` a type that is never null. So that rule is the generator's to keep.
///
/// ```
/// use core::marker::PhantomData;
///
/// use vitrina::Nullness;
///
/// pub enum Scope {}
///
/// #[derive(Debug, Clone)]
/// pub struct User {
///   id: u32,
/// }
///
/// impl Nullness<Scope> for User {
///   type NonNull = Self;
/// }
///
/// #[derive(Debug, Clone)]
/// pub struct Page<T: Nullness<Scope>> {
///   first: T::NonNull, // `first: T!`
///   maybe: T,          // `maybe: T`
///   __phantom: PhantomData<fn() -> (T, T::NonNull)>,
/// }
///
/// #[derive(Debug, Clone)]
/// pub struct Shelf<U: Nullness<Scope>> {
///   page: Page<U>,
///   __phantom: PhantomData<fn() -> (U, U::NonNull)>,
/// }
///
/// // The schema's `Shelf<User>`: `first` is a `User`, and `maybe` an `Option<User>`.
/// let page = Page::<Option<User>> {
///   first: User { id: 1 },
///   maybe: None,
///   __phantom: PhantomData,
/// };
/// let shelf = Shelf { page, __phantom: PhantomData };
/// let copy = shelf.clone();
/// assert_eq!(copy.page.first.id, 1);
/// assert!(copy.page.maybe.is_none());
/// ```
///
/// A derive does not see the qualified form, so it asks for no bound on the projection:
///
/// ```compile_fail,E0277
/// use vitrina::Nullness;
///
/// pub enum Scope {}
///
/// #[derive(Debug, Clone)]
/// pub struct Page<T: Nullness<Scope>> {
///   first: <T as Nullness<Scope>>::NonNull,
///   maybe: T,
/// }
/// ```
///
/// Nor does it bound the projection of a struct that wraps another, unless the marker names it:
///
/// ```compile_fail,E0277
/// use core::marker::PhantomData;
///
/// use vitrina::Nullness;
///
/// pub enum Scope {}
///
/// #[derive(Debug, Clone)]
/// pub struct Page<T: Nullness<Scope>> {
///   first: T::NonNull,
///   __phantom: PhantomData<fn() -> (T, T::NonNull)>,
/// }
///
/// #[derive(Debug, Clone)]
/// pub struct Shelf<U: Nullness<Scope>> {
///   page: Page<U>,
///   __phantom: PhantomData<fn() -> (U,)>,
/// }
/// ```
///
/// A field of type `T` or `T::NonNull` has no `const` view through the view traits, since neither
/// normalises there: its getter pins the view with `get(by = ref)`.
///
/// # For your own types
///
/// A type of your own needs nothing, unless Rust code passes it to a parameter that a tree
/// bounds, as `Page<Option<Money>>` does where the schema never passes `Money` to `Page`. Then one
/// line implements it, in the crate that defines the scope or in the one that defines the type:
///
/// ```
/// # mod schema {
/// #   pub enum Scope {}
/// # }
/// pub struct Money(u64);
///
/// impl vitrina::Nullness<schema::Scope> for Money {
///   type NonNull = Self;
/// }
///
/// fn passes<T: vitrina::Nullness<schema::Scope>>() {}
/// passes::<Option<Money>>();
/// ```
///
/// - A type that is foreign to both crates takes a newtype: no crate can write its impl (E0117).
/// - If the schema later passes the type itself, the tree's impl and yours conflict (E0119), and
///   yours goes.
/// - A generic type of your own that reads the projection writes `T::NonNull` and the marker
///   field, for the derives' sake, as a tree does.
///
/// # Why a scope
///
/// - **The orphan rule.** A tree is included in a user's crate, which owns neither this trait nor
///   the foreign types that a schema maps its scalars to. There, `impl vitrina::Nullness for
///   jiff::Timestamp` would be E0117. `impl vitrina::Nullness<Scope> for jiff::Timestamp` is
///   admitted, since `Scope` is local and comes before any uncovered parameter (RFC 2451).
/// - **Two trees in one crate.** Each implements the trait for `i32`, say. Under one scope both
///   shared, the two impls would conflict (E0119). With a scope for each, `Nullness<a::Scope>` and
///   `Nullness<b::Scope>` are two traits.
#[diagnostic::on_unimplemented(
  message = "`{Self}` has no non-null form in `{S}`",
  label = "`{Self}` does not implement `vitrina::Nullness<{S}>`",
  note = "a generated tree implements `Nullness<{S}>` for each type its schema passes to a parameter it reads as `T!`, and vitrina implements it for `Option<T>` when `T` has it",
  note = "Rust code that passes another type adds `impl vitrina::Nullness<{S}> for {Self} {{ type NonNull = Self; }}` in the crate that defines `{S}`, or in the one that defines `{Self}`"
)]
pub trait Nullness<S> {
  /// The non-null form: `T` for `Option<T>`, and the type itself for a type that is never null.
  ///
  /// The non-null form is its own non-null form, so a projection of a projection is the
  /// projection.
  type NonNull: Nullness<S, NonNull = Self::NonNull>;
}

impl<S, T> Nullness<S> for Option<T>
where
  T: Nullness<S, NonNull = T>,
{
  type NonNull = T;
}
