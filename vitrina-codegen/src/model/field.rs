//! The field model, its shape, and the families of methods a field or a type asks for.

use proc_macro2::Ident;
use syn::{Attribute, Generics, Type, Visibility, WherePredicate};

use super::{
  ClearSpec, CtorRole, Family, FieldDefault, GetterSpec, IntoSpec, MapTable, MaybeSetSpec,
  MaybeWithSpec, MutSpec, OptionalCollection, OptionalMapTable, OptionalSeqTable, OptionalSetTable,
  RefMutSpec, RefSpec, ReplaceSpec, SeqTable, SetIfSpec, SetTable, SetterSpec, ShapeWord, TakeSpec,
  ToggleSpec, UpdateSpec, WithIfSpec, WithSpec, WithoutSpec, generics,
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
  method_vis: Option<Visibility>,
  ty: Type,
  cfgs: Vec<Attribute>,
  docs: Vec<String>,
  attrs: Vec<Attribute>,
  bounds: Vec<WherePredicate>,
  shape: FieldShape,
  optional_collection: Option<OptionalCollection>,
  shape_conflict: Option<(ShapeWord, ShapeWord)>,
  optional_collection_conflict: Option<(ShapeWord, ShapeWord)>,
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
      method_vis: None,
      ty,
      cfgs: Vec::new(),
      docs: Vec::new(),
      attrs: Vec::new(),
      bounds: Vec::new(),
      shape: FieldShape::Plain,
      optional_collection: None,
      shape_conflict: None,
      optional_collection_conflict: None,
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

    /// The field's bare `vis = …`: the default visibility for every method generated for this
    /// field, unless the entry sets its own `vis`.
    option method_vis: Visibility, "the default visibility of the field's generated methods" =>
      method_vis_mut, set_method_vis, with_method_vis,
      maybe_set_method_vis, maybe_with_method_vis, clear_method_vis, without_method_vis,
      take_method_vis;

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

  /// Returns the field's shape.
  pub const fn shape(&self) -> &FieldShape {
    &self.shape
  }

  /// Returns the field's shape, mutably.
  pub const fn shape_mut(&mut self) -> &mut FieldShape {
    &mut self.shape
  }

  /// Sets the field's shape.
  ///
  /// Setting a second distinct non-plain shape records a shape conflict that model validation
  /// refuses; setting [`FieldShape::Plain`] clears any recorded conflict.
  pub fn set_shape(&mut self, value: FieldShape) -> &mut Self {
    if let (Some(first), Some(second)) = (self.shape.word(), value.word()) {
      if first != second && self.shape_conflict.is_none() {
        self.shape_conflict = Some((first, second));
      }
    } else if matches!(value, FieldShape::Plain) {
      self.shape_conflict = None;
    }
    self.shape = value;
    self
  }

  /// Sets the field's shape, and returns `self`.
  ///
  /// Setting a second distinct non-plain shape records a shape conflict that model validation
  /// refuses; setting [`FieldShape::Plain`] clears any recorded conflict.
  #[must_use]
  pub fn with_shape(mut self, value: FieldShape) -> Self {
    self.set_shape(value);
    self
  }

  /// Returns the field's optional-collection table, if it is set.
  ///
  /// The field's optional-collection table (`optional(seq)`, `optional(map)` or `optional(set)`).
  pub const fn optional_collection(&self) -> Option<OptionalCollection> {
    self.optional_collection
  }

  /// Returns the field's optional-collection table, mutably, if it is set.
  pub const fn optional_collection_mut(&mut self) -> Option<&mut OptionalCollection> {
    self.optional_collection.as_mut()
  }

  /// Sets the field's optional-collection table to `Some(value)`.
  ///
  /// Setting a second distinct optional-collection table records a shape conflict that model
  /// validation refuses.
  pub fn set_optional_collection(&mut self, value: OptionalCollection) -> &mut Self {
    if let Some(first) = self.optional_collection {
      if first != value && self.optional_collection_conflict.is_none() {
        self.optional_collection_conflict = Some((first.word(), value.word()));
      }
    }
    self.optional_collection = Some(value);
    self
  }

  /// Sets the field's optional-collection table to `Some(value)`, and returns `self`.
  ///
  /// Setting a second distinct optional-collection table records a shape conflict that model
  /// validation refuses.
  #[must_use]
  pub fn with_optional_collection(mut self, value: OptionalCollection) -> Self {
    self.set_optional_collection(value);
    self
  }

  /// Sets the field's optional-collection table to `value`, which may be `None`.
  pub fn maybe_set_optional_collection(&mut self, value: Option<OptionalCollection>) -> &mut Self {
    match value {
      Some(value) => self.set_optional_collection(value),
      None => self.clear_optional_collection(),
    }
  }

  /// Sets the field's optional-collection table to `value`, which may be `None`, and returns
  /// `self`.
  #[must_use]
  pub fn maybe_with_optional_collection(mut self, value: Option<OptionalCollection>) -> Self {
    self.maybe_set_optional_collection(value);
    self
  }

  /// Sets the field's optional-collection table to `None`.
  pub fn clear_optional_collection(&mut self) -> &mut Self {
    self.optional_collection = None;
    self.optional_collection_conflict = None;
    self
  }

  /// Sets the field's optional-collection table to `None`, and returns `self`.
  #[must_use]
  pub fn without_optional_collection(mut self) -> Self {
    self.clear_optional_collection();
    self
  }

  /// Takes the field's optional-collection table out, and leaves `None`.
  pub fn take_optional_collection(&mut self) -> Option<OptionalCollection> {
    self.optional_collection_conflict = None;
    self.optional_collection.take()
  }

  /// Returns any conflicting pair of shape words recorded on this field.
  pub(crate) const fn shape_conflict(&self) -> Option<(ShapeWord, ShapeWord)> {
    match self.shape_conflict {
      Some(pair) => Some(pair),
      None => self.optional_collection_conflict,
    }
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

  /// Returns whether the field's type names a type, const or lifetime parameter of `generics` as
  /// the `map` and `set` tables read it, precisely where the tokens show the answer: the rows,
  /// `clear`, `without` and `take` of such a field carry their storage predicate.
  pub(crate) fn names_item_param(&self, generics: &Generics) -> bool {
    generics::names_item_param(&self.ty, generics)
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
/// says it. An `optional` or `seq` signature writes its stated inner or element type. A `map` or
/// `set` signature uses associated projections and checks any stated types against them. Method
/// bodies call the shape trait by path.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[allow(
  clippy::large_enum_variant,
  reason = "boxing a shape would change the public variants and add an allocation"
)]
pub enum FieldShape {
  /// No shape word.
  Plain,
  /// `optional`: the field is an `Option`.
  Optional(OptionalShape),
  /// `seq`, or `seq(item = …)`: the field is a `vitrina::Sequence`.
  Seq(SeqShape),
  /// `map`, or `map(item = …)`: the field is a `vitrina::Mapping`.
  Map(MapShape),
  /// `set`, or `set(item = …)`: the field is a `vitrina::Set`.
  Set(SetShape),
}

impl FieldShape {
  /// Returns the shape word, or `None` for a plain field.
  pub const fn word(&self) -> Option<ShapeWord> {
    match self {
      Self::Plain => None,
      Self::Optional(_) => Some(ShapeWord::Optional),
      Self::Seq(_) => Some(ShapeWord::Seq),
      Self::Map(_) => Some(ShapeWord::Map),
      Self::Set(_) => Some(ShapeWord::Set),
    }
  }
}

/// The `optional` shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionalShape {
  inner: Option<Type>,
}

impl OptionalShape {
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

impl Default for OptionalShape {
  fn default() -> Self {
    Self::new()
  }
}

/// The `seq` shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeqShape {
  singular: Option<Ident>,
  element: Option<Type>,
}

impl SeqShape {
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

impl Default for SeqShape {
  fn default() -> Self {
    Self::new()
  }
}

/// The `map` shape.
///
/// A stated key or value must equal the field's associated key or value for each row that names
/// it. Signatures use the associated types, with distinct contexts for keys and values. Rust
/// resolves the equalities, even when a type is written as a projection or through an alias;
/// they do not permit coercion.
///
/// A stated type names every lifetime it carries, such as `&'a str` or `&'static str`. A type
/// that elides a lifetime is refused with `Rule::ElidedLifetimeInStatedType` when a row names it,
/// since a where-clause cannot elide one. Rust diagnoses a lifetime hidden inside a path. An
/// explicit nonempty `for<…>` binder anywhere in a stated type is refused with
/// `Rule::ExplicitBinderInShape`. Elided lifetimes in function signatures remain available, and
/// user-provided where-predicates are left to rustc.
///
/// A row that holds a key or value by value requires it to be `Sized`, and bounds it itself only in
/// an item that declares a parameter `?Sized`, which a bound such as `M: Mapping<Key = K>` with
/// `K: ?Sized` can make it; a lookup and `retain` hold them behind references and bound none. An
/// item with no `?Sized` parameter whose bound makes a key or value a type that may be unsized,
/// such as `M: Mapping<Key = (u8, P::Target)>`, needs `P::Target: Sized` of its own. For stated
/// types, where a nested element's well-formedness needs `Sized`, rows bound a type parameter
/// declared `?Sized`, such as `T` in `[T; 2]` or `Box<[T]>`, and nothing else. An associated type,
/// an alias that hides one, a wrapper over a `?Sized` parameter or a tuple whose last element is
/// one of these takes the user's bound at its own lifetimes, such as `W<'a, T>: Sized` on the
/// field; without it rustc reports E0277 for the type that may be unsized. Two such bounds that
/// differ only in a lifetime, or on two aliases of one type, can be two candidates (E0282): bound
/// the type inside them once instead. They also preserve explicit reference requirements when the
/// referent and lifetime can be named outside their binder, such as `T: 'a` for `&'a T`. A bound
/// cannot carry a lifetime out of its signature. A path within a signature can hide such a
/// lifetime, including an unqualified `u8` that could be an alias; write `::core::primitive::u8` or
/// supply a field or row bound when required. Requirements imposed by a nominal type's own
/// declaration must also be supplied by the caller. User-written bounds are not inspected for
/// structural requirements: for example, a bound `F: Set<Member = [T; 2]>` with `T: ?Sized` also
/// needs a field or row bound `T: Sized`.
///
/// A row writes a predicate of its own on the field's type: a lookup on any field,
/// `MapLookup<__VitrinaI>`, whose supertrait is `Mapping`, and the other rows, `clear` and
/// `without`, `Mapping`, on a field whose type names a parameter of the item in a path's first
/// segment, a const parameter only alone, or as a lifetime outside an expression's labels, or may
/// name one through `Self` or a macro. A bound among the item's
/// where-clause or the field's or the row's bounds on the same type, for `Mapping` or `MapLookup`
/// directly or through a supertrait, is a second where-clause candidate to the trait solver of Rust
/// 1.87 to at least 1.100.1 unless it is the same predicate, and rustc reports E0283 or E0284 at
/// the generated method. Spellings that resolve to one type merge, but each written occurrence of a
/// higher-ranked type, a callback such as `fn(&str)` or `Box<dyn Fn(&str)>`, is a type of its own,
/// and a bound with its own `for<>` binder, such as `for<'x> BTreeMap<&'x str, u8>: Mapping` beside
/// a field `BTreeMap<&'a str, u8>`, is another predicate. The next-generation solver accepts the
/// code. Name a callback type through one alias in the field's type and the bound, write the bound
/// as the field's type is written, or leave out a bound the item does not need. In an item that
/// declares a parameter `?Sized`, whose rows bound a key or value `Sized` themselves, Rust 1.87 to
/// 1.89 also fail with E0282 on a field whose type writes out a higher-ranked type, at a row that
/// holds one of its projections, `Key<F>` or `Value<F>`, by value, when a bound's subject is that
/// projection: 1.87 and 1.88 at every such row, except Insert, With and Extend on concrete storage;
/// 1.89 only at Insert and With, and Extend under `Key<F>`, on generic storage, and at Remove under
/// `Value<F>`. 1.95 and later accept these, and the alias avoids them. On Rust 1.87 alone, the same
/// item fails with E0282 at Insert, With and Extend when its bounds make the key and the value two
/// types that differ only in a lifetime, `M: Mapping<Key = (&'a (), T), Value = (&'b (), T)>`.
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

/// The `set` shape.
///
/// A stated member must equal the field's associated member for each row that names it. An unstated
/// member uses the associated type directly. The lifetime, explicit binder and `Sized` rules are
/// the same as for the key and value of [`MapShape`], and so is its limitation on a second
/// predicate on the field's type, with `Set` and `SetLookup<__VitrinaI>` in place of `Mapping` and
/// `MapLookup<__VitrinaI>`. The E0282 facet differs: on Rust 1.87 a bound whose subject is
/// `Member<F>` fails at Insert, With and Extend on concrete storage as well, 1.88 accepts those
/// rows on concrete storage, and 1.89 refuses only Insert and With on generic storage.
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
/// `get` always, the storage roles under `optional`, and `take` under `seq`, `map` and `set`.
/// `skip` on the field switches a family off, and an entry of a family the field skips is refused.
/// A family that needs a shape word (`maybe_set`, `maybe_with` and the rows of the `seq`, `map`
/// and `set` tables) is refused on a field without the word when the field asks for it, and a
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
  replaces: Vec<ReplaceSpec>,
  toggles: Vec<ToggleSpec>,
  set_ifs: Vec<SetIfSpec>,
  with_ifs: Vec<WithIfSpec>,
  seq: SeqTable,
  map: MapTable,
  set: SetTable,
  optional_seq: OptionalSeqTable,
  optional_map: OptionalMapTable,
  optional_set: OptionalSetTable,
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
      replaces: Vec::new(),
      toggles: Vec::new(),
      set_ifs: Vec::new(),
      with_ifs: Vec::new(),
      seq: SeqTable::new(),
      map: MapTable::new(),
      set: SetTable::new(),
      optional_seq: OptionalSeqTable::new(),
      optional_map: OptionalMapTable::new(),
      optional_set: OptionalSetTable::new(),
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

    /// `skip(setter, with)`: those families are off.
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

    list setters: SetterSpec, "the `setter` entries" =>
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

    list replaces: ReplaceSpec, "the `replace` entries" =>
      replaces_mut, set_replaces, with_replaces,
      push_replace, with_replace, replaces_extend, insert_replace, remove_replace, pop_replace,
      replaces_retain, replaces_truncate, take_replaces;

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

    /// It applies to a field with the `seq` word; at type level it holds switch defaults only.
    ref seq: SeqTable, "the `seq` table" => seq_mut, set_seq, with_seq;

    /// It applies to a field with the `map` word; at type level it holds switch defaults only.
    ref map: MapTable, "the `map` table" => map_mut, set_map, with_map;

    /// It applies to a field with the `set` word; at type level it holds switch defaults only.
    ref set: SetTable, "the `set` table" => set_mut, set_set, with_set;

    /// It applies to a field with the `optional(seq)` word; at type level it holds switch defaults
    /// only.
    ref optional_seq: OptionalSeqTable, "the `optional(seq)` table" =>
      optional_seq_mut, set_optional_seq, with_optional_seq;

    /// It applies to a field with the `optional(map)` word; at type level it holds switch defaults
    /// only.
    ref optional_map: OptionalMapTable, "the `optional(map)` table" =>
      optional_map_mut, set_optional_map, with_optional_map;

    /// It applies to a field with the `optional(set)` word; at type level it holds switch defaults
    /// only.
    ref optional_set: OptionalSetTable, "the `optional(set)` table" =>
      optional_set_mut, set_optional_set, with_optional_set;
  }
}

impl Default for Families {
  fn default() -> Self {
    Self::new()
  }
}
