//! The field model, its shape, and the families of methods a field or a type asks for.

use proc_macro2::Ident;
use syn::{Attribute, Generics, Type, WherePredicate};

use super::{
  ClearSpec, CtorRole, Family, FieldDefault, GetterSpec, IntoSpec, MapTable, MaybeSetSpec,
  MaybeWithSpec, MutSpec, RefMutSpec, RefSpec, SetIfSpec, SetTable, SetterSpec, ShapeWord,
  TakeSpec, ToggleSpec, UpdateSpec, VecTable, WithIfSpec, WithSpec, WithoutSpec, generics,
};

/// A field: what identifies it, its type and shape, what the generated item keeps on it, and the
/// methods it asks for.
///
/// The model is built before inheritance: [`families`](FieldModel::families) holds the field's own
/// entries, and [`StructModel::merge_field`](super::StructModel::merge_field) merges the
/// type-level entries into them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldModel {
  ident: FieldIdent,
  rename: Option<Ident>,
  ty: Type,
  cfgs: Vec<Attribute>,
  docs: Vec<String>,
  attrs: Vec<Attribute>,
  bounds: Vec<WherePredicate>,
  shape: FieldShape,
  families: Families,
  ctor_roles: Vec<CtorRole>,
  default: Option<FieldDefault>,
}

impl FieldModel {
  /// Creates the field `ident` of type `ty`, plain, with no entry of its own.
  pub fn new(ident: FieldIdent, ty: Type) -> Self {
    Self {
      ident,
      rename: None,
      ty,
      cfgs: Vec::new(),
      docs: Vec::new(),
      attrs: Vec::new(),
      bounds: Vec::new(),
      shape: FieldShape::Plain,
      families: Families::new(),
      ctor_roles: Vec::new(),
      default: None,
    }
  }

  accessors! {
    ref ident: FieldIdent, "what identifies the field" => ident_mut, set_ident, with_ident;

    /// The field's `rename = …`: the stem of its method names and of its constructor parameter,
    /// in place of its name. A field of a tuple struct with several fields needs one.
    option rename: Ident, "the stem of the field's method names" =>
      rename_mut, set_rename, with_rename,
      maybe_set_rename, maybe_with_rename, clear_rename, without_rename, take_rename;

    ref ty: Type, "the field's type" => ty_mut, set_ty, with_ty;

    /// Each is a whole `#[cfg(...)]` attribute. Every method generated for the field carries
    /// them, as do its constructor parameters and initialisers.
    list cfgs: Attribute, "the field's `cfg` attributes" =>
      cfgs_mut, set_cfgs, with_cfgs,
      push_cfg, with_cfg, cfgs_extend, insert_cfg, remove_cfg, pop_cfg,
      cfgs_retain, cfgs_truncate, take_cfgs;

    /// One string per line, as `///` gives them. They open the docs of the field's methods, and
    /// the whole item keeps them on the field.
    list docs: String, "the field's documentation" =>
      docs_mut, set_docs, with_docs,
      push_doc, with_doc, docs_extend, insert_doc, remove_doc, pop_doc,
      docs_retain, docs_truncate, take_docs;

    /// The attributes the whole item keeps on the field, apart from its docs and its `cfg`s. They
    /// pass through unchanged: a generator that writes the item puts `#[serde(...)]` or
    /// `#[arg(...)]` here, naming the default's sources through
    /// [`StructModel::default_sources`](crate::StructModel::default_sources).
    list attrs: Attribute, "the field's other attributes" =>
      attrs_mut, set_attrs, with_attrs,
      push_attr, with_attr, attrs_extend, insert_attr, remove_attr, pop_attr,
      attrs_retain, attrs_truncate, take_attrs;

    /// The field's extra where-predicates, applied to its generated methods, default sources,
    /// constructors and `Default` under the field's `cfg`s.
    list bounds: WherePredicate, "the field's extra where-predicates" =>
      bounds_mut, set_bounds, with_bounds,
      push_bound, with_bound, bounds_extend, insert_bound, remove_bound, pop_bound,
      bounds_retain, bounds_truncate, take_bounds;

    ref shape: FieldShape, "the field's shape" => shape_mut, set_shape, with_shape;

    ref families: Families, "the methods the field asks for" =>
      families_mut, set_families, with_families;

    /// Each says how the field takes part in one constructor, or in every one.
    list ctor_roles: CtorRole, "the field's constructor entries" =>
      ctor_roles_mut, set_ctor_roles, with_ctor_roles,
      push_ctor_role, with_ctor_role, ctor_roles_extend, insert_ctor_role, remove_ctor_role,
      pop_ctor_role, ctor_roles_retain, ctor_roles_truncate, take_ctor_roles;

    /// The field's `default`: its own default value, and the function and constant generated
    /// from it.
    option default: FieldDefault, "the field's default" =>
      default_mut, set_default, with_default,
      maybe_set_default, maybe_with_default, clear_default, without_default, take_default;

  }

  /// Returns whether the field's type *is* a type parameter of `generics`, the item's generics,
  /// as `T` is in `any: T`.
  ///
  /// Such a field has no const view through the traits: `<T as ConstViewable>::Viewer` cannot
  /// normalise. A field whose type merely contains a parameter, such as `Vec<T>`, is not one.
  pub fn is_bare_generic(&self, generics: &Generics) -> bool {
    generics::is_bare_param(&self.ty, generics)
  }

  /// Returns whether the field's type mentions a type or const parameter of `generics`, the
  /// item's generics.
  ///
  /// Lifetime parameters do not count. The answer errs towards `true` for a type it cannot see
  /// into, a macro or a const expression that names an identifier of a parameter, which costs
  /// only a clause that holds anyway.
  pub fn mentions_param(&self, generics: &Generics) -> bool {
    generics::mentions_param(&self.ty, generics)
  }

  /// Returns whether the field's type mentions a type, const or lifetime parameter of
  /// `generics`: the fields whose getters through the traits, and whose `Default` a method
  /// requires, carry a where-clause on their type, since an impl may hold for some of the item's
  /// lifetimes only.
  pub(crate) fn mentions_generic(&self, generics: &Generics) -> bool {
    generics::mentions_generic(&self.ty, generics)
  }
}

/// What identifies a field: its name, or its position in a tuple struct.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldIdent {
  /// A named field.
  Named(Ident),
  /// A field of a tuple struct, by its position. Its methods are named after the field's
  /// `rename`, or `inner` for the only field of a newtype.
  Index(u32),
}

/// What a field states about its type, through a shape word.
///
/// The macro cannot tell an `Option`, a list, a map or a set from a type's spelling, so a field
/// says it. A stated inner, element, key, value or member type is written in the signatures; the
/// body stays the path call, and the compiler checks that the two agree. On a field whose type
/// names a parameter of the item, the clause of each `map` and `members` row binds the types it
/// states.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[allow(
  clippy::large_enum_variant,
  reason = "boxing a shape would change the public variants and add an allocation"
)]
pub enum FieldShape {
  /// No shape word.
  Plain,
  /// `option`: the field is an `Option`.
  Option(OptionShape),
  /// `vec`, or `vec(item = …)`: the field is a `vitrina::Sequence`.
  Vec(VecShape),
  /// `map`, or `map(item = …)`: the field is a `vitrina::Mapping`.
  Map(MapShape),
  /// `members`, or `members(item = …)`: the field is a `vitrina::Set`. The variant is named after
  /// its word, as the others are.
  Members(SetShape),
}

impl FieldShape {
  /// Returns the shape word, or `None` for a plain field.
  pub const fn word(&self) -> Option<ShapeWord> {
    match self {
      Self::Plain => None,
      Self::Option(_) => Some(ShapeWord::Option),
      Self::Vec(_) => Some(ShapeWord::Vec),
      Self::Map(_) => Some(ShapeWord::Map),
      Self::Members(_) => Some(ShapeWord::Members),
    }
  }
}

/// The `option` shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionShape {
  inner: Option<Type>,
}

impl OptionShape {
  /// Creates the shape, with the inner type left to `vitrina::Inner<F>`.
  pub const fn new() -> Self {
    Self { inner: None }
  }

  accessors! {
    /// Without it, signatures name `vitrina::Inner<F>`.
    option inner: Type, "the type inside the `Option`" =>
      inner_mut, set_inner, with_inner,
      maybe_set_inner, maybe_with_inner, clear_inner, without_inner, take_inner;
  }
}

impl Default for OptionShape {
  fn default() -> Self {
    Self::new()
  }
}

/// The `vec` shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VecShape {
  singular: Option<Ident>,
  element: Option<Type>,
}

impl VecShape {
  /// Creates the shape, with no singular and the element type left to `vitrina::Item<F>`.
  pub const fn new() -> Self {
    Self {
      singular: None,
      element: None,
    }
  }

  accessors! {
    /// `item = tag`: the singular slots are named after it (`push_tag`, `tag_at`), and the
    /// append builder `with_tag` exists only with it.
    option singular: Ident, "the singular name of an element" =>
      singular_mut, set_singular, with_singular,
      maybe_set_singular, maybe_with_singular, clear_singular, without_singular, take_singular;

    /// Without it, signatures name `vitrina::Item<F>`.
    option element: Type, "the element type" =>
      element_mut, set_element, with_element,
      maybe_set_element, maybe_with_element, clear_element, without_element, take_element;
  }
}

impl Default for VecShape {
  fn default() -> Self {
    Self::new()
  }
}

/// The `map` shape.
///
/// A stated key or value is written in the signatures, and each row that names it binds it in its
/// clause on the field type, `F: vitrina::Mapping<Key = K, Value = V>`, on any field: the two agree
/// exactly, and a row whose stated type names a parameter of the item exists where they do.
///
/// - **The field's own projection, stated, binds nothing,** as an unstated type does, when it is
///   written exactly through the runtime's path: `<F as vitrina::Mapping>::Key` or
///   `vitrina::Key<F>`, with the crate's path as the model configures it and `F` the field's type.
///   The two are compared in one canonical form, which drops the syntax that does not change a
///   type: parentheses, an empty `<>`, the `::` of `Vec::<T>`, a trailing comma in any list, and
///   the like. A path's leading `::` stays, since it chooses where the path starts. Every other
///   spelling is an ordinary type, and is bound: the shorthand `F::Key`, an imported `Key<F>`,
///   another crate's `Mapping`, or a type of the user's called `Key`. A projection so spelled
///   binds to itself, which rustc refuses (E0275, or E0391 through the shorthand): state a
///   projection only in the qualified form, or state no type.
/// - **A key stated as the field's own `Value`, or a value as its own `Key`,** is refused with
///   `Rule::CrossedProjection` where a row names it.
/// - **A stated type names every lifetime it carries,** as `&'a str` with a lifetime of the item
///   or `&'static str`, since a where-clause cannot elide one. A stated type that elides one,
///   `&str` or `'_`, is refused with `Rule::ElidedLifetimeInStatedType` where a row names it. A
///   lifetime that a path hides, `Cow<str>` for `Cow<'a, str>`, cannot be seen in the tokens, and
///   rustc refuses the clause (E0106).
/// - **Explicit higher-ranked binders are refused** with `Rule::ExplicitBinderInShape` in a stated
///   key or value, even inside a nested type. The same rule refuses an equality under a nonempty
///   `for<…>` on its predicate or trait bound when an enabled row reads it. The model does not
///   compare bound lifetimes by position. Omit the stated type to use the field's projection.
///   Elided lifetimes in `fn` and `Fn(…)` signatures and binders closed inside an equality's
///   right-hand type remain available. A macro's tokens are not inspected.
/// - **The rows need the key and the value `Sized`.** Each row that names one bounds it, and each
///   element its well-formedness needs `Sized` wherever it nests: `T` in `[T; 2]`, in `Box<[T]>`
///   and in `fn([T; 2])`. An element that names a lifetime a `for<…>` binds, or one a signature
///   elides, is one rustc does not check, and is not bound. The model does not see a declaration:
///   a nominal type's own requirement, `T: Sized` for `Vec<T>`, is not bound. Nor is an element in
///   a signature if it contains a path that may hide such a lifetime, including a path inside a
///   composite element such as `fn([(T, W<U>); 2])`. Even an unqualified `u8` can name an alias;
///   `::core::primitive::u8` names the primitive. A bound of the field or row states what those
///   elements need.
/// - **On a field whose type names no parameter of the item,** the rows bound instead the type an
///   equality gives the key or the value, `HashMap<String, u8>: vitrina::Mapping<Value = V>`, read
///   through the runtime's path and in the canonical form as above. An equality in the item's
///   where-clause or the field's own bounds is in every row of the field; one in a row's own bounds
///   is in that row alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapShape {
  singular: Option<Ident>,
  key: Option<Type>,
  value: Option<Type>,
}

impl MapShape {
  /// Creates the shape, with no singular and the key and value types left to `vitrina::Key<F>`
  /// and `vitrina::Value<F>`.
  pub const fn new() -> Self {
    Self {
      singular: None,
      key: None,
      value: None,
    }
  }

  accessors! {
    /// `item = score`: the singular slots are named after it (`get_score`, `insert_score`), and
    /// the append builder `with_score` exists only with it.
    option singular: Ident, "the singular name of an entry" =>
      singular_mut, set_singular, with_singular,
      maybe_set_singular, maybe_with_singular, clear_singular, without_singular, take_singular;

    /// Without it, signatures name `vitrina::Key<F>`.
    option key: Type, "the key type" =>
      key_mut, set_key, with_key,
      maybe_set_key, maybe_with_key, clear_key, without_key, take_key;

    /// Without it, signatures name `vitrina::Value<F>`.
    option value: Type, "the value type" =>
      value_mut, set_value, with_value,
      maybe_set_value, maybe_with_value, clear_value, without_value, take_value;
  }
}

impl Default for MapShape {
  fn default() -> Self {
    Self::new()
  }
}

/// The `members` shape: the set shape.
///
/// A stated member is written in the signatures, and each row that names it binds it in its clause
/// on the field type, `F: vitrina::Set<Member = M>`, on any field, as [`MapShape`] binds its key
/// and value.
///
/// - **The field's own projection, stated, binds nothing** when it is written exactly through the
///   runtime's path, `<F as vitrina::Set>::Member` or `vitrina::Member<F>`, compared in the
///   canonical form a map's is. Every other spelling is an ordinary type, and is bound.
/// - **A stated member names every lifetime it carries,** as `&'a str` or `&'static str`, since a
///   where-clause cannot elide one. A member that elides one, `&str` or `'_`, is refused with
///   `Rule::ElidedLifetimeInStatedType` where a row names it. A lifetime that a path hides,
///   `Cow<str>`, cannot be seen in the tokens, and rustc refuses the clause (E0106).
/// - **Explicit higher-ranked binders are refused** with `Rule::ExplicitBinderInShape` in a stated
///   member, or on a predicate or trait bound whose equality an enabled row reads, as for
///   [`MapShape`]. A binder closed inside the equality's right-hand type is allowed.
/// - **The rows need the member `Sized`,** and bound it, its nested elements and the type an
///   equality gives it as a map's rows bound the key and value. An element in a signature that
///   contains a path which may hide a lifetime is not bound, even when the path is inside a
///   composite element, as with `fn([(T, W<U>); 2])`. An unqualified `u8` may be an alias; write
///   `::core::primitive::u8` to name the primitive, or state the needed bound on the field or row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetShape {
  singular: Option<Ident>,
  member: Option<Type>,
}

impl SetShape {
  /// Creates the shape, with no singular and the member type left to `vitrina::Member<F>`.
  pub const fn new() -> Self {
    Self {
      singular: None,
      member: None,
    }
  }

  accessors! {
    /// `item = tag`: the singular slots are named after it (`contains_tag`, `insert_tag`), and
    /// the append builder `with_tag` exists only with it.
    option singular: Ident, "the singular name of a member" =>
      singular_mut, set_singular, with_singular,
      maybe_set_singular, maybe_with_singular, clear_singular, without_singular, take_singular;

    /// Without it, signatures name `vitrina::Member<F>`.
    option member: Type, "the member type" =>
      member_mut, set_member, with_member,
      maybe_set_member, maybe_with_member, clear_member, without_member, take_member;
  }
}

impl Default for SetShape {
  fn default() -> Self {
    Self::new()
  }
}

/// The method families a field asks for, or, at type level, the defaults every field inherits.
///
/// Each list holds a family's entries: the one without a `name` configures the family's default
/// method, and each named one adds a method. At type level a family has at most one entry, and it
/// has no `name`.
///
/// A family is on for a field when the field has an unnamed entry of it. Otherwise it is on when
/// the type has an entry of it and does not skip it, or, failing both, when it is on by default:
/// `get` always, the storage roles under `option`, and `take` under `vec`, `map` and `members`.
/// `skip` on the field switches a family off, and an entry of a family the field skips is refused.
/// A family that needs a shape word (`maybe_set`, `maybe_with` and the rows of the `vec`, `map`
/// and `members` tables) is refused on a field without the word when the field asks for it, and a
/// type-level entry of it reaches only the fields with the word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Families {
  skip_all: bool,
  skips: Vec<Family>,
  getters: Vec<GetterSpec>,
  muts: Vec<MutSpec>,
  refs: Vec<RefSpec>,
  ref_muts: Vec<RefMutSpec>,
  intos: Vec<IntoSpec>,
  setters: Vec<SetterSpec>,
  withs: Vec<WithSpec>,
  clears: Vec<ClearSpec>,
  updates: Vec<UpdateSpec>,
  maybe_sets: Vec<MaybeSetSpec>,
  maybe_withs: Vec<MaybeWithSpec>,
  withouts: Vec<WithoutSpec>,
  takes: Vec<TakeSpec>,
  toggles: Vec<ToggleSpec>,
  set_ifs: Vec<SetIfSpec>,
  with_ifs: Vec<WithIfSpec>,
  vec: VecTable,
  map: MapTable,
  members: SetTable,
}

impl Families {
  /// Creates a set with no entry and no skip.
  pub fn new() -> Self {
    Self {
      skip_all: false,
      skips: Vec::new(),
      getters: Vec::new(),
      muts: Vec::new(),
      refs: Vec::new(),
      ref_muts: Vec::new(),
      intos: Vec::new(),
      setters: Vec::new(),
      withs: Vec::new(),
      clears: Vec::new(),
      updates: Vec::new(),
      maybe_sets: Vec::new(),
      maybe_withs: Vec::new(),
      withouts: Vec::new(),
      takes: Vec::new(),
      toggles: Vec::new(),
      set_ifs: Vec::new(),
      with_ifs: Vec::new(),
      vec: VecTable::new(),
      map: MapTable::new(),
      members: SetTable::new(),
    }
  }

  /// Returns whether `skip` switches `family` off here: alone, or by naming it.
  pub fn skips_family(&self, family: Family) -> bool {
    self.skip_all || self.skips.contains(&family)
  }

  accessors! {
    /// `skip` alone: every family is off, and an entry of any family is refused.
    copy skip_all: bool, "whether `skip` switches every family off" =>
      skip_all_mut, set_skip_all, with_skip_all;

    /// `skip(set, with)`: those families are off.
    list skips: Family, "the families that `skip(...)` switches off" =>
      skips_mut, set_skips, with_skips,
      push_skip, with_skip, skips_extend, insert_skip, remove_skip, pop_skip,
      skips_retain, skips_truncate, take_skips;

    list getters: GetterSpec, "the `get` entries" =>
      getters_mut, set_getters, with_getters,
      push_getter, with_getter, getters_extend, insert_getter, remove_getter, pop_getter,
      getters_retain, getters_truncate, take_getters;

    list muts: MutSpec, "the `mut` entries" =>
      muts_mut, set_muts, with_muts,
      push_mut, with_mut, muts_extend, insert_mut, remove_mut, pop_mut,
      muts_retain, muts_truncate, take_muts;

    list refs: RefSpec, "the `ref` entries" =>
      refs_mut, set_refs, with_refs,
      push_ref, with_ref, refs_extend, insert_ref, remove_ref, pop_ref,
      refs_retain, refs_truncate, take_refs;

    list ref_muts: RefMutSpec, "the `ref_mut` entries" =>
      ref_muts_mut, set_ref_muts, with_ref_muts,
      push_ref_mut, with_ref_mut, ref_muts_extend, insert_ref_mut, remove_ref_mut, pop_ref_mut,
      ref_muts_retain, ref_muts_truncate, take_ref_muts;

    list intos: IntoSpec, "the `into` entries" =>
      intos_mut, set_intos, with_intos,
      push_into, with_into, intos_extend, insert_into, remove_into, pop_into,
      intos_retain, intos_truncate, take_intos;

    list setters: SetterSpec, "the `set` entries" =>
      setters_mut, set_setters, with_setters,
      push_setter, with_setter, setters_extend, insert_setter, remove_setter, pop_setter,
      setters_retain, setters_truncate, take_setters;

    list withs: WithSpec, "the `with` entries" =>
      withs_mut, set_withs, with_withs,
      push_with, with_with, withs_extend, insert_with, remove_with, pop_with,
      withs_retain, withs_truncate, take_withs;

    list clears: ClearSpec, "the `clear` entries" =>
      clears_mut, set_clears, with_clears,
      push_clear, with_clear, clears_extend, insert_clear, remove_clear, pop_clear,
      clears_retain, clears_truncate, take_clears;

    list updates: UpdateSpec, "the `update` entries" =>
      updates_mut, set_updates, with_updates,
      push_update, with_update, updates_extend, insert_update, remove_update, pop_update,
      updates_retain, updates_truncate, take_updates;

    list maybe_sets: MaybeSetSpec, "the `maybe_set` entries" =>
      maybe_sets_mut, set_maybe_sets, with_maybe_sets,
      push_maybe_set, with_maybe_set, maybe_sets_extend, insert_maybe_set, remove_maybe_set,
      pop_maybe_set, maybe_sets_retain, maybe_sets_truncate, take_maybe_sets;

    list maybe_withs: MaybeWithSpec, "the `maybe_with` entries" =>
      maybe_withs_mut, set_maybe_withs, with_maybe_withs,
      push_maybe_with, with_maybe_with, maybe_withs_extend, insert_maybe_with,
      remove_maybe_with, pop_maybe_with, maybe_withs_retain, maybe_withs_truncate,
      take_maybe_withs;

    list withouts: WithoutSpec, "the `without` entries" =>
      withouts_mut, set_withouts, with_withouts,
      push_without, with_without, withouts_extend, insert_without, remove_without,
      pop_without, withouts_retain, withouts_truncate, take_withouts;

    list takes: TakeSpec, "the `take` entries" =>
      takes_mut, set_takes, with_takes,
      push_take, with_take, takes_extend, insert_take, remove_take, pop_take,
      takes_retain, takes_truncate, take_takes;

    list toggles: ToggleSpec, "the `toggle` entries" =>
      toggles_mut, set_toggles, with_toggles,
      push_toggle, with_toggle, toggles_extend, insert_toggle, remove_toggle, pop_toggle,
      toggles_retain, toggles_truncate, take_toggles;

    list set_ifs: SetIfSpec, "the `set_if` entries" =>
      set_ifs_mut, set_set_ifs, with_set_ifs,
      push_set_if, with_set_if, set_ifs_extend, insert_set_if, remove_set_if, pop_set_if,
      set_ifs_retain, set_ifs_truncate, take_set_ifs;

    list with_ifs: WithIfSpec, "the `with_if` entries" =>
      with_ifs_mut, set_with_ifs, with_with_ifs,
      push_with_if, with_with_if, with_ifs_extend, insert_with_if, remove_with_if, pop_with_if,
      with_ifs_retain, with_ifs_truncate, take_with_ifs;

    /// It applies to a field with the `vec` word; at type level it holds switch defaults only.
    ref vec: VecTable, "the `vec` table" => vec_mut, set_vec, with_vec;

    /// It applies to a field with the `map` word; at type level it holds switch defaults only.
    ref map: MapTable, "the `map` table" => map_mut, set_map, with_map;

    /// It applies to a field with the `members` word; at type level it holds switch defaults only.
    /// The part is not named `set`, whose setter would read `set_set`.
    ref members: SetTable, "the `members` table" => members_mut, set_members, with_members;
  }
}

impl Default for Families {
  fn default() -> Self {
    Self::new()
  }
}
