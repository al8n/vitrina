//! The refusals: the rule a model breaks, and where it breaks it.

use core::fmt;

use proc_macro2::Ident;
use syn::ext::IdentExt;

use crate::ShapeWord;

/// A refusal: the rule a model breaks, and the site where it breaks it.
///
/// It carries no span. A grammar maps the site back to the attribute it parsed and puts the caret
/// on the token there; a code generator maps it to its own source, such as a schema position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelError {
  inner: Box<Inner>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Inner {
  site: Site,
  rule: Rule,
}

impl ModelError {
  /// Creates the refusal of `rule` at `site`.
  pub fn new(site: Site, rule: Rule) -> Self {
    Self {
      inner: Box::new(Inner { site, rule }),
    }
  }

  /// Returns where the rule is broken.
  pub fn site(&self) -> &Site {
    &self.inner.site
  }

  /// Returns the rule that is broken.
  pub fn rule(&self) -> &Rule {
    &self.inner.rule
  }

  /// Returns the site and the rule.
  pub fn into_parts(self) -> (Site, Rule) {
    let Inner { site, rule } = *self.inner;
    (site, rule)
  }
}

impl fmt::Display for ModelError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}: {}", self.inner.site, self.inner.rule)
  }
}

impl std::error::Error for ModelError {}

/// Where a rule is broken: the item, a field or a variant, and the attribute entry in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Site {
  target: Target,
  entry: Option<EntrySite>,
}

impl Site {
  /// Creates the site of `target`, with no entry.
  pub const fn new(target: Target) -> Self {
    Self {
      target,
      entry: None,
    }
  }

  /// The item itself: its type-level entries.
  pub const fn item() -> Self {
    Self::new(Target::Item)
  }

  /// The field at `index`, named `name` unless it is a field of a tuple struct.
  pub const fn field(index: usize, name: Option<Ident>) -> Self {
    Self::new(Target::Field(FieldSite::new(index, name)))
  }

  /// The variant at `index`, named `name`.
  pub const fn variant(index: usize, name: Ident) -> Self {
    Self::new(Target::Variant(VariantSite::new(index, name)))
  }

  /// Returns the item, field or variant.
  pub const fn target(&self) -> &Target {
    &self.target
  }

  /// Returns the attribute entry, if the rule is broken by one entry.
  pub const fn entry(&self) -> Option<&EntrySite> {
    self.entry.as_ref()
  }

  /// Sets the attribute entry, and returns `self`.
  #[must_use]
  pub fn with_entry(mut self, entry: EntrySite) -> Self {
    self.entry = Some(entry);
    self
  }
}

impl fmt::Display for Site {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match &self.target {
      Target::Item => f.write_str("the item")?,
      Target::Field(field) => match field.name() {
        Some(name) => write!(f, "field `{name}`")?,
        None => write!(f, "field {}", field.index())?,
      },
      Target::Variant(variant) => write!(f, "variant `{}`", variant.name())?,
    }
    if let Some(entry) = &self.entry {
      write!(f, ", `{}` entry {}", entry.word(), entry.index())?;
      if let Some(option) = entry.option() {
        write!(f, ", option `{option}`")?;
      }
    }
    Ok(())
  }
}

/// The part of an item that breaks a rule.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Target {
  /// The item itself: its type-level entries, its constructors or its string forms.
  Item,
  /// A field.
  Field(FieldSite),
  /// A variant.
  Variant(VariantSite),
}

/// A field, by its position and, unless it is a field of a tuple struct, its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldSite {
  index: usize,
  name: Option<Ident>,
}

impl FieldSite {
  /// Creates the site of the field at `index`, named `name`.
  pub const fn new(index: usize, name: Option<Ident>) -> Self {
    Self { index, name }
  }

  /// Returns the position of the field among the item's fields.
  pub const fn index(&self) -> usize {
    self.index
  }

  /// Returns the name of the field, or `None` for a field of a tuple struct.
  pub const fn name(&self) -> Option<&Ident> {
    self.name.as_ref()
  }
}

/// A variant, by its position and its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantSite {
  index: usize,
  name: Ident,
}

impl VariantSite {
  /// Creates the site of the variant at `index`, named `name`.
  pub const fn new(index: usize, name: Ident) -> Self {
    Self { index, name }
  }

  /// Returns the position of the variant among the enum's variants.
  pub const fn index(&self) -> usize {
    self.index
  }

  /// Returns the name of the variant.
  pub const fn name(&self) -> &Ident {
    &self.name
  }
}

/// One attribute entry: its word, its position among the entries of that word, and the option
/// in it that breaks the rule.
///
/// The word is the attribute's own, such as `setter`, `seq` or `new`; a row of the `seq` table is
/// named by its key, such as `push`. The position counts the entries of that word on the item,
/// field or variant, from 0, in the order the model holds them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntrySite {
  word: &'static str,
  index: usize,
  option: Option<&'static str>,
}

impl EntrySite {
  /// Creates the site of entry `index` of `word`, with no option.
  pub const fn new(word: &'static str, index: usize) -> Self {
    Self {
      word,
      index,
      option: None,
    }
  }

  /// Returns the entry's word.
  pub const fn word(&self) -> &'static str {
    self.word
  }

  /// Returns the entry's position among the entries of its word.
  pub const fn index(&self) -> usize {
    self.index
  }

  /// Returns the option that breaks the rule, if one does.
  pub const fn option(&self) -> Option<&'static str> {
    self.option
  }

  /// Sets the option that breaks the rule, and returns `self`.
  #[must_use]
  pub const fn with_option(mut self, option: &'static str) -> Self {
    self.option = Some(option);
    self
  }
}

/// A rule of the model, the grammar or the emitters: each refusal has one name and one message.
///
/// Some rules can only be broken in a grammar because the model cannot represent what they
/// refuse, such as an unknown word or two shape words on one field. They are here so that a
/// grammar reports them with the same names and messages.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Rule {
  // ---- words and levels ----
  /// A word the attribute does not know (grammar).
  UnknownWord(String),
  /// A 0.1 word that was renamed in 0.2 (grammar): `(old, new)`.
  RenamedWord(&'static str, &'static str),
  /// An option given twice in one entry or across merged unnamed entries.
  DuplicateOption(&'static str),
  /// `name` and `rename` are both set on one entry.
  NameAndRename,
  /// An option that is refused at type level: `name`, `rename`, `type`, `fn`, `doc`, `error` or
  /// `ctor`.
  NotAtTypeLevel(&'static str),
  /// An option that the entry does not take.
  OptionNotAllowed(&'static str),
  /// `skip` switches a family off, and an entry of that family asks for it.
  SkipWithEntry(&'static str),
  /// Two unnamed entries of one family: a family has one default method.
  DuplicateEntry(&'static str),
  /// A word that does not apply to this kind of item, such as `unwrap` on a struct (grammar).
  WrongItemKind(&'static str),
  /// The derive on a union (grammar).
  Union,
  /// A field family on a unit struct, which has no fields.
  FamilyOnUnitStruct(&'static str),
  /// A field of a tuple struct with several fields that generates something without a `rename`.
  TupleFieldNeedsRename,
  /// A field's identifier does not match the struct's shape or its declaration position.
  FieldShapeMismatch,
  /// A `#[cfg]` on a field of a tuple struct, directly or in a `cfg_attr`. The fields after it
  /// would have positions that depend on the configuration.
  CfgOnTupleField,
  /// Two generated methods with one name, under the same `cfg`s or one of them under none: a pair
  /// that collides wherever both exist. Under `cfg`s the user makes exclusive the names may
  /// repeat, and a real overlap is rustc's duplicate definition.
  NameCollision(NameCollision),
  /// An identifier of the user's that begins with `__vitrina`, the prefix vitrina reserves for the
  /// names its emitters introduce. It is compared without its `r#` and without regard to ASCII
  /// case: a generic parameter, a field, a `rename`, a singular, an `args(...)` argument, the name
  /// an entry, a default helper or a constructor takes, or any identifier in an expression, path,
  /// type or bound that the model holds. The tokens of a macro call are not read, since vitrina
  /// cannot see what they expand to: there, and in a format string, the prefix is the user's to
  /// avoid.
  ReservedName(Ident),
  /// A type or const parameter with the item's name, which would hide the item in the impls the
  /// emitters write for it.
  ParamNamedLikeItem(Ident),

  // ---- getters ----
  /// A `const` view role on a field whose type is a type parameter of the item.
  ConstOnBareGeneric,
  /// A getter with `fn` and no `type` (grammar).
  FnWithoutType,
  /// A view marked as reading inside the `Option` on a field without the `optional` word.
  InsideOptionalWithoutOptional,

  // ---- setters and the other mutators ----
  /// `const` with `into` or `try_into`.
  ConstWithInto,
  /// `try` on `setter` or `with` without `error = E`.
  TryWithoutError,
  /// `error = E` without `try` or `try_into`.
  ErrorWithoutTry,
  /// `type` on `setter` or `with` without `fn` (grammar).
  TypeWithoutFn,
  /// `update(const)`.
  ConstUpdate,
  /// `clear(const)` or `without(const)` on a field without the `optional` word.
  ConstClear(&'static str),
  /// `take(const)`.
  ConstTake,

  // ---- the shape words ----
  /// `optional` and `seq` on one field.
  OptionalWithSeq,
  /// A family that needs the `optional` word, on a field without it.
  NeedsOptional(&'static str),
  /// The `Some` wrapping on a field without the `optional` word.
  WrapWithoutOptional,
  /// A row of the `seq` table on a field without the `seq` word.
  NeedsSeq(&'static str),
  /// A key that the `seq` table does not have (grammar).
  UnknownSeqKey(String),
  /// An option of `seq(...)` at type level, which takes switches only; `item` among them.
  SeqOptionAtTypeLevel(&'static str),
  /// `const` on a row of the `seq` table.
  ConstSeqMethod(&'static str),
  /// The append builder on a field whose table has no `item`: `seq`, `map` or `set`. On a `map` or
  /// `set` field the site's entry is the word, with the option `with`.
  AppendWithoutItem,
  /// Two shape words on one field, other than `optional` with `seq`, which is
  /// [`OptionalWithSeq`](Rule::OptionalWithSeq): a field has one shape.
  TwoShapeWords(ShapeWord, ShapeWord),
  /// A row of the `map`, `set`, `optional(seq)`, `optional(map)` or `optional(set)` table, named
  /// by its key, on a field without that word.
  NeedsShape(ShapeWord, &'static str),
  /// A shape word in `skip(...)` that does not match the field's shape, or a type-level
  /// shape-scoped or bare-word `skip(...)` that fits no field on the struct.
  SkipNeedsShape(ShapeWord),
  /// A key that the `map`, `set` or optional-collection table does not have (grammar).
  UnknownTableKey(ShapeWord, String),
  /// An option of `map(...)`, `set(...)` or an optional-collection table at type level, which
  /// takes switches only; `item` among them.
  TableOptionAtTypeLevel(ShapeWord, &'static str),
  /// `const` on a row of the `map`, `set` or optional-collection table.
  ConstTableMethod(ShapeWord, &'static str),
  /// Method options on a table row that is disabled or not turned on.
  OptionsOnDisabledRow(ShapeWord, &'static str),
  /// A stated key, value or member of a `map` or `set` field, named by its option, that elides a
  /// lifetime, as `&str` and `'_` do, where a row names it: the row binds it in a where-clause,
  /// which cannot elide one (E0637).
  ElidedLifetimeInStatedType(ShapeWord, &'static str),
  /// A stated key, value or member contains an explicit nonempty `for<…>` binder.
  ExplicitBinderInShape(ShapeWord, &'static str),
  /// A formerly emitted diagnostic for crossed map projections, retained for compatibility.
  CrossedProjection(&'static str),

  // ---- constructors and `Default` ----
  /// `try_new` without `error = E` (grammar).
  TryNewWithoutError,
  /// A constructor's `error = …` that holds an `impl Trait`: each hidden helper that returns the
  /// error would mint an opaque type of its own, distinct from the constructor's.
  OpaqueCtorError(Ident),
  /// Two constructors with one name.
  DuplicateCtor(Ident),
  /// A constructor entry or a `default(new = …)` that names no constructor.
  UnknownCtor(Ident),
  /// Two entries of one field for one constructor; `None` names the entry for every constructor.
  DuplicateCtorRole(Option<Ident>),
  /// `try` in a field's entry for a constructor that is not fallible.
  TryOutsideTryNew,
  /// `try_into` in a field's constructor entry.
  TryIntoInCtorRole,
  /// `init` combined with `arg` or a parameter conversion in one constructor entry.
  InitWithParam(&'static str),
  /// `init`, `arg`, or a parameter conversion in a field's constructor entry that applies to no
  /// constructor.
  CtorRoleWithoutCtor(&'static str),
  /// `default(new = …)` that names a constructor with parameters.
  DelegateToCtorWithParams(Ident),
  /// `default(new = …)`, or an automatic `default` beside a `new` that takes no parameter, that
  /// would call a fallible constructor.
  DelegateToFallibleCtor(Ident),
  /// An automatic `default` with no `new` that takes no parameter builds field by field from the
  /// declared defaults, and this field has none.
  FieldWithoutDefault,
  /// A field's `default` with no consumer: no constructor, no generated `Default` implementation,
  /// no default function (`fn`), and no default constant (`const`).
  UnusedFieldDefault,
  /// An automatic `default` beside this `new`, which takes a `cfg`-gated field as a parameter in
  /// some configurations only. `Default`'s source would change with the configuration.
  AutoDefaultBesideGatedParam(Ident),
  /// `target_feature`, plain or under any `cfg_attr`, on a function that generated code calls from
  /// a safe function without the feature (E0133): a constructor that `Default` delegates to,
  /// automatically or by `default(new = …)`, a generated default function or constant, or an
  /// enum's parser, which `FromStr` and `TryFrom` call. A constructor that only the user calls may
  /// have it.
  TargetFeatureOnCalledItem(Ident),
  /// A constructor parameter, a field's or an extra argument, named like this type or const
  /// parameter of the item, compared unrawed.
  ParamNamedLikeGeneric(Ident),
  /// Two extra arguments of one constructor with this name, whatever the constructor's `cfg`s.
  DuplicateArg(Ident),

  // ---- enums ----
  /// `unwrap` or `try_unwrap` written on a variant that is no newtype: a unit variant, a tuple of
  /// several fields, or named fields. They return the value of one unnamed field.
  UnwrapWithoutPayload(&'static str),
  /// A string form on an enum with a variant that is not a unit variant.
  StringFormOnNonUnitVariant,
  /// `display` without `as_str`.
  DisplayWithoutAsStr,
  /// The generated `from_str` error type has the same name as the enum, compared unrawed.
  ParseErrorNamedLikeEnum(Ident),
  /// `alias` without `from_str`.
  AliasWithoutFromStr,
  /// `str` or `rename_all` without `as_str` and without `from_str`.
  StrWithoutStringForm,
  /// One string accepted by two variants.
  StringCollision(StringCollision),
  /// A variant string or alias has leading or trailing ASCII whitespace while `from_str(trim)`
  /// trims its input, making that spelling unreachable.
  TrimmedStringWhitespace(String),
  /// A variant's string or alias that `from_str(ignore_case)` would not accept as input: no
  /// joining of its words spells it.
  UnparsableString(String),

  // ---- structs of variants ----
  /// `#[variants]` on an item that is not an enum (grammar).
  VariantsOnNonEnum,
  /// A variant with braces and no field, which would give an empty struct.
  EmptyNamedVariant,
  /// `#[non_exhaustive]`, plain or in a `cfg_attr`, on a variant whose fields become a struct.
  NonExhaustiveVariant,
  /// A visibility on a variant (grammar), or on a field of one whose fields become a struct.
  VisibilityInVariant,
  /// `#[variant(...)]` on a unit or a tuple variant, which gets no struct.
  VariantStructWithoutFields,
  /// The struct of a variant would have the name of the enum, which the module already holds, or
  /// of a type or const parameter of it, which would hide the struct in the variant.
  VariantStructNameTaken(Ident),
  /// Two variants, under the same `cfg`s or one of them under none, would each give a struct of
  /// this name.
  DuplicateVariantStruct(Ident),
  /// A type parameter of an enum with `#[variants]` has the enum's own name, and a generated
  /// struct rewrites `Self` to the enum, where the parameter would hide the enum (E0109).
  VariantSelfHiddenByParam(Ident),

  // ---- values ----
  /// A string literal with a suffix in a vitrina value, `"copy"const`: Rust reads it as one
  /// literal, and the suffix would be dropped. The suffix is an identifier with the literal's
  /// span.
  LiteralSuffix(Ident),
  /// A path value carrying outer attributes (`DefaultSource::Path`, `Init::Path`,
  /// `Callable::Path`).
  AttributedPath,
  /// A module-style path carrying generic arguments (`crate = ...` or `derive(...)`).
  GenericArgsInModulePath,
}

impl fmt::Display for Rule {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::UnknownWord(word) => write!(f, "`{word}` is not a known word"),
      Self::RenamedWord(old, new) => write!(f, "`{old}` was renamed to `{new}`"),
      Self::DuplicateOption(option) => write!(f, "`{option}` is given twice in one entry"),
      Self::NameAndRename => f.write_str("`name` and `rename` cannot both be set in one entry"),
      Self::NotAtTypeLevel(option) => write!(
        f,
        "`{option}` is not allowed at type level: it belongs to one field or variant"
      ),
      Self::OptionNotAllowed(option) => write!(f, "`{option}` is not allowed in this entry"),
      Self::SkipWithEntry(word) => write!(
        f,
        "`skip` switches `{word}` off, and an entry of `{word}` asks for it: remove one of the two"
      ),
      Self::DuplicateEntry(word) => write!(
        f,
        "two unnamed `{word}` entries: a family has one default method, so its options go in \
         one entry, and each extra method takes a `name`"
      ),
      Self::WrongItemKind(word) => write!(f, "`{word}` does not apply to this kind of item"),
      Self::Union => f.write_str("only structs and enums are supported, not unions"),
      Self::FamilyOnUnitStruct(word) => write!(
        f,
        "a unit struct has no fields for `{word}` to act on: it takes only `new`, `default` and \
         `vis`"
      ),
      Self::TupleFieldNeedsRename => f.write_str(
        "a field of a tuple struct with several fields needs `rename = ...` to name its methods",
      ),
      Self::FieldShapeMismatch => {
        f.write_str("field identifier does not match the struct's shape or declaration position")
      }
      Self::CfgOnTupleField => f.write_str(
        "a field of a tuple struct cannot carry `#[cfg]`, since the positions of the fields after \
         it would depend on the configuration; use a struct with named fields",
      ),
      Self::NameCollision(collision) => write!(
        f,
        "two generated methods are named `{}`; the other one comes from {}",
        collision.name(),
        collision.other()
      ),
      Self::ReservedName(name) => write!(
        f,
        "`{name}` begins with the reserved prefix `__vitrina`: choose another name"
      ),
      Self::ParamNamedLikeItem(name) => write!(
        f,
        "the generic parameter `{name}` has the item's name, so in each generated impl, \
         `impl<{name}> {name}<{name}>`, it would hide the item: rename the parameter"
      ),
      Self::ConstOnBareGeneric => f.write_str(
        "a field whose type is a type parameter of the item has no const view: write \
         `const = false` on this field",
      ),
      Self::FnWithoutType => f.write_str("a getter's `fn` needs `type`, the type it returns"),
      Self::InsideOptionalWithoutOptional => {
        f.write_str("a view that reads inside the `Option` needs the `optional` word on the field")
      }
      Self::ConstWithInto => f.write_str(
        "`into` and `try_into` call a trait method, which a `const fn` cannot: write \
         `const = false`",
      ),
      Self::TryWithoutError => f.write_str(
        "`try` on `setter` or `with` needs `error = E`, the error type the method returns",
      ),
      Self::ErrorWithoutTry => f.write_str("`error` needs `try` or `try_into`"),
      Self::TypeWithoutFn => {
        f.write_str("`type` on `setter` or `with` needs `fn`, the function that converts it")
      }
      Self::ConstUpdate => {
        f.write_str("`update` calls a closure, which a `const fn` cannot: remove `const`")
      }
      Self::ConstClear(word) => write!(
        f,
        "`{word}` is const only on an `optional` field: elsewhere it assigns \
         `Default::default()` or truncates a list, which a `const fn` cannot"
      ),
      Self::ConstTake => {
        f.write_str("`take` calls `core::mem::take`, which a `const fn` cannot: remove `const`")
      }
      Self::OptionalWithSeq => f.write_str(
        "`optional` and `seq` on one field: a field has one shape; for an `Option` of a list, \
         write `seq` alone (or with `optional(seq)`)",
      ),
      Self::NeedsOptional(word) => write!(f, "`{word}` needs the `optional` word on the field"),
      Self::WrapWithoutOptional => {
        f.write_str("wrapping the value in `Some` needs the `optional` word on the field")
      }
      Self::NeedsSeq(key) => write!(f, "`{key}` is a `seq` method: write `seq` on the field"),
      Self::UnknownSeqKey(key) => write!(
        f,
        "`{key}` is not a `seq` key; the keys are `len`, `is_empty`, `at`, `at_mut`, \
         `contains`, `iter`, `iter_mut`, `push`, `with`, `extend`, `insert`, `remove`, `pop`, \
         `retain`, `truncate`, `take` and `replace`"
      ),
      Self::SeqOptionAtTypeLevel(option) => write!(
        f,
        "at type level `seq(...)` takes switches only, such as `len` or `remove = false`: \
         `{option}` belongs on a field"
      ),
      Self::ConstSeqMethod(key) => write!(
        f,
        "the `seq` methods are never const, and `{key}` asks for `const`: the const reads are \
         `x()` and `x_mut()`"
      ),
      Self::AppendWithoutItem => f.write_str(
        "the append builder `with_<item>` needs a singular name: write `item = ...` in the \
         field's table, as `seq(item = ...)`, `map(item = ...)` or `set(item = ...)`",
      ),
      Self::TwoShapeWords(first, second) => {
        if matches!(
          first,
          ShapeWord::OptionalSeq | ShapeWord::OptionalMap | ShapeWord::OptionalSet
        ) || matches!(
          second,
          ShapeWord::OptionalSeq | ShapeWord::OptionalMap | ShapeWord::OptionalSet
        ) {
          write!(
            f,
            "`{}` and `{}` on one field: an optional-collection table combines only with its \
             matching collection shape (`seq` with `optional(seq)`, `map` with `optional(map)`, \
             `set` with `optional(set)`) or `optional`",
            first.word(),
            second.word()
          )
        } else if let Some((kind, shape, opt)) = match (first, second) {
          (ShapeWord::Optional, ShapeWord::Seq) | (ShapeWord::Seq, ShapeWord::Optional) => {
            Some(("list", "seq", "optional(seq)"))
          }
          (ShapeWord::Optional, ShapeWord::Map) | (ShapeWord::Map, ShapeWord::Optional) => {
            Some(("map", "map", "optional(map)"))
          }
          (ShapeWord::Optional, ShapeWord::Set) | (ShapeWord::Set, ShapeWord::Optional) => {
            Some(("set", "set", "optional(set)"))
          }
          _ => None,
        } {
          write!(
            f,
            "`{}` and `{}` on one field: a field has one shape; for an `Option` of a {kind}, \
             write `{shape}` alone (or with `{opt}`)",
            first.word(),
            second.word()
          )
        } else {
          write!(
            f,
            "`{}` and `{}` on one field: a field has one shape",
            first.word(),
            second.word()
          )
        }
      }
      Self::NeedsShape(word, row) => {
        let word = word.word();
        write!(
          f,
          "`{row}` is a row of the `{word}` table: write `{word}` on the field"
        )
      }
      Self::SkipNeedsShape(ShapeWord::Set) => f.write_str(
        "`skip(set)` applies only to a `set` field: to leave `set_x` out, write `skip(setter)`",
      ),
      Self::SkipNeedsShape(word) => {
        let article = match word {
          ShapeWord::Optional
          | ShapeWord::OptionalSeq
          | ShapeWord::OptionalMap
          | ShapeWord::OptionalSet => "an",
          ShapeWord::Seq | ShapeWord::Map | ShapeWord::Set => "a",
        };
        write!(
          f,
          "`skip({})` applies only to {article} `{}` field",
          word.word(),
          word.word()
        )
      }
      Self::UnknownTableKey(word, key) => {
        if *word == ShapeWord::Set
          && matches!(
            key.as_str(),
            "into"
              | "try_into"
              | "fn"
              | "type"
              | "try"
              | "error"
              | "const"
              | "vis"
              | "name"
              | "rename"
              | "doc"
              | "attrs"
              | "bound"
          )
        {
          write!(
            f,
            "`{key}` is not a key of `{}`; to generate `set_x`, write `setter(...)`",
            word.table_spelling()
          )
        } else {
          write!(f, "`{key}` is not a key of `{}`", word.table_spelling())
        }
      }
      Self::TableOptionAtTypeLevel(word, option) => {
        let example = match word {
          ShapeWord::OptionalSeq | ShapeWord::OptionalMap | ShapeWord::OptionalSet => {
            "`map = false` or `set_none`"
          }
          _ => "`len` or `remove = false`",
        };
        write!(
          f,
          "at type level `{}` takes switches only, such as {example}: `{option}` belongs on a \
           field",
          word.table_spelling()
        )
      }
      Self::ConstTableMethod(word, key) => write!(
        f,
        "the `{}` methods are never const, and `{key}` asks for `const`: the const reads are \
         `x()` and `x_mut()`",
        word.word()
      ),
      Self::OptionsOnDisabledRow(word, key) => write!(
        f,
        "row `{key}` of `{}` carries options but is not enabled: enable the row or remove its \
         options",
        word.table_spelling()
      ),
      Self::CrossedProjection(option) => {
        let other = if *option == "key" { "Value" } else { "Key" };
        write!(
          f,
          "the stated `{option}` type of a `map` field is the field's own `{other}`, and a key \
           stated as the value's projection, or a value as the key's, is refused: state the type \
           itself"
        )
      }
      Self::ElidedLifetimeInStatedType(word, option) => write!(
        f,
        "the stated `{option}` type of a `{}` field elides a lifetime, and the rows that name it \
         bind it in a where-clause, which cannot elide one: name it, as in `&'a str` with a \
         lifetime of the item or `&'static str`",
        word.word()
      ),
      Self::ExplicitBinderInShape(word, option) => write!(
        f,
        "the `{option}` of a `{}` field contains an explicit `for<...>` binder: omit the stated \
         type to use the field's projection",
        word.word()
      ),
      Self::TryNewWithoutError => f.write_str("`try_new` needs `error = E`"),
      Self::OpaqueCtorError(name) => write!(
        f,
        "the error type of `{name}` holds an `impl Trait`, and each helper that returns it would \
         make an opaque type of its own: name a concrete error type"
      ),
      Self::DuplicateCtor(name) => write!(f, "two constructors are named `{name}`"),
      Self::UnknownCtor(name) => write!(f, "no constructor is named `{name}`"),
      Self::DuplicateCtorRole(Some(name)) => {
        write!(f, "two entries of this field for constructor `{name}`")
      }
      Self::DuplicateCtorRole(None) => {
        f.write_str("two entries of this field for every constructor")
      }
      Self::TryOutsideTryNew => f.write_str(
        "`try` in a field's constructor entry needs a fallible constructor, one declared by \
         `try_new`",
      ),
      Self::TryIntoInCtorRole => {
        f.write_str("a constructor parameter takes `into`, or `type` with `fn`, but not `try_into`")
      }
      Self::InitWithParam(option) => write!(
        f,
        "`init` cannot be combined with `{option}`: a field with `init` is not a constructor \
         parameter"
      ),
      Self::CtorRoleWithoutCtor(option) => write!(
        f,
        "`{option}` in a field's constructor entry applies to no constructor: declare `new` or \
         `try_new` on the struct, or remove the entry"
      ),
      Self::DelegateToCtorWithParams(name) => write!(
        f,
        "`default` delegates to `{name}`, which takes parameters: write `default(fields)`"
      ),
      Self::DelegateToFallibleCtor(name) => write!(
        f,
        "`default` delegates to `{name}`, which is fallible: write `default(fields)`"
      ),
      Self::AutoDefaultBesideGatedParam(name) => write!(
        f,
        "an automatic `default` would call `{name}`, which takes this `cfg`-gated field as a \
         parameter in some configurations only, so `Default` would change with the \
         configuration: write `default(fields)`, or give the field a `default` or an `init`"
      ),
      Self::FieldWithoutDefault => f.write_str(
        "`default` builds field by field, since no `new` takes zero parameters, and this field \
         has no `default`: declare one, or write `default(fields)`, which gives it \
         `Default::default()`",
      ),
      Self::UnusedFieldDefault => f.write_str(
        "this field's `default` is not used by any generated item: declare `new` or `default` on \
         the struct, or add `fn` or `const` to the field's `default(...)`",
      ),
      Self::DuplicateArg(name) => write!(
        f,
        "two extra arguments of this constructor are named `{name}`: rename one"
      ),
      Self::TargetFeatureOnCalledItem(name) => write!(
        f,
        "generated code calls `{name}`, which has `target_feature`, from a safe function \
         without the feature (E0133): remove the attribute, or, for a `Default` that delegates \
         to `{name}`, write `default(fields)`"
      ),
      Self::ParamNamedLikeGeneric(name) => write!(
        f,
        "a constructor parameter is named `{name}`, like a generic parameter of the item, and \
         Rust reads a pattern named like a const parameter as the constant (E0158): rename the \
         field's parameter with `rename`, or the argument, or the generic parameter"
      ),
      Self::UnwrapWithoutPayload(word) => write!(
        f,
        "`{word}` returns the value inside a variant with exactly one unnamed field, and this \
         variant has another shape"
      ),
      Self::StringFormOnNonUnitVariant => f.write_str(
        "the string forms (`as_str`, `display`, `from_str`, `str` and `alias`) need every \
         variant to be a unit variant",
      ),
      Self::DisplayWithoutAsStr => f.write_str("`display` writes `as_str()`: switch `as_str` on"),
      Self::ParseErrorNamedLikeEnum(name) => {
        let name = name.unraw();
        write!(
          f,
          "`from_str(error = {name})` cannot reuse the enum's own type name `{name}`"
        )
      }
      Self::AliasWithoutFromStr => {
        f.write_str("`alias` is read only by `from_str`: switch `from_str` on")
      }
      Self::StrWithoutStringForm => f.write_str(
        "`str` and `rename_all` are read only by `as_str` and `from_str`: switch one of them on",
      ),
      Self::StringCollision(collision) => write!(
        f,
        "\"{}\" is accepted by variant `{}` and by this variant",
        collision.value(),
        collision.other()
      ),
      Self::TrimmedStringWhitespace(value) => write!(
        f,
        "\"{value}\" has leading or trailing ASCII whitespace, which `from_str(trim)` strips \
         from every input"
      ),
      Self::UnparsableString(value) => write!(
        f,
        "`from_str(ignore_case)` cannot parse \"{value}\" back: it accepts the words of a string \
         joined by nothing, `_`, `-` or a space; use `strict`, or a string whose words are so \
         joined"
      ),
      Self::VariantsOnNonEnum => f.write_str(
        "`#[variants]` takes an enum, and gives each variant with named fields a struct: remove it \
         from this item",
      ),
      Self::EmptyNamedVariant => {
        f.write_str("this variant has braces and no field: write it as a unit variant")
      }
      Self::NonExhaustiveVariant => f.write_str(
        "the fields of this variant become the private fields of a struct, which already leaves it \
         open: remove `#[non_exhaustive]`",
      ),
      Self::VisibilityInVariant => f.write_str(
        "a variant and its fields take no visibility: remove it. The struct of a variant has the \
         enum's visibility, and its fields are private",
      ),
      Self::VariantStructWithoutFields => f.write_str(
        "`#[variant(...)]` configures the struct of a variant with named fields, and this variant \
         has none: remove it",
      ),
      Self::VariantStructNameTaken(name) => write!(
        f,
        "the struct of this variant would be named `{name}`, like the enum or a generic parameter \
         of it: write `#[variant(rename = ...)]`, or `prefix` or `suffix` on the enum"
      ),
      Self::DuplicateVariantStruct(name) => write!(
        f,
        "two variants would each give a struct named `{name}`: write `#[variant(rename = ...)]` on \
         one of them"
      ),
      Self::VariantSelfHiddenByParam(name) => write!(
        f,
        "the type parameter `{name}` has the enum's name, so rewriting `Self` into a generated \
         struct would refer to the parameter instead of the enum: rename the parameter"
      ),
      Self::LiteralSuffix(suffix) => write!(
        f,
        "this string literal ends in the suffix `{suffix}`, which would be dropped: a comma is \
         missing before it"
      ),
      Self::AttributedPath => f.write_str("attributes are not allowed on a path value"),
      Self::GenericArgsInModulePath => {
        f.write_str("generic arguments are not allowed in a module path")
      }
    }
  }
}

/// Two generated methods with one name: the name, and the site of the other method.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameCollision {
  name: Ident,
  other: Box<Site>,
}

impl NameCollision {
  /// Creates the collision of `name` with the method generated at `other`.
  pub fn new(name: Ident, other: Site) -> Self {
    Self {
      name,
      other: Box::new(other),
    }
  }

  /// Returns the name the two methods share.
  pub const fn name(&self) -> &Ident {
    &self.name
  }

  /// Returns the site of the other method.
  pub fn other(&self) -> &Site {
    &self.other
  }
}

/// One string accepted by two variants: the string, and the other variant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StringCollision {
  value: String,
  other: Ident,
}

impl StringCollision {
  /// Creates the collision of `value`, which the variant `other` accepts too.
  pub const fn new(value: String, other: Ident) -> Self {
    Self { value, other }
  }

  /// Returns the string the two variants accept.
  pub const fn value(&self) -> &str {
    self.value.as_str()
  }

  /// Returns the name of the other variant.
  pub const fn other(&self) -> &Ident {
    &self.other
  }
}
