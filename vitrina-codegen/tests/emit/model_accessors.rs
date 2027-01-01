//! Checks that the model's own accessors match what vitrina generates.
//!
//! Each part of a model type gets what vitrina would generate for its shape with every family on.
//! The accessors are written by hand, through `accessors!`, since vitrina-codegen cannot derive
//! with its own macro. This test reads every `accessors!` entry in `src/model/`, describes the part
//! as a field of a `StructModel`, and compares generated methods with the entry. It checks method
//! names and receivers, and each mutator's `&mut Self` or `Self` return.

use proc_macro2::Ident;
use syn::{
  Attribute, FnArg, ImplItem, Item, LitStr, ReceiverKind, ReturnType, Token, Type,
  ext::IdentExt,
  parse::{Parse, ParseStream},
};
use vitrina_codegen::{
  ClearSpec, Families, Family, FieldIdent, FieldModel, FieldShape, GetterSpec, MaybeSetSpec,
  MaybeWithSpec, MutSpec, OptionalShape, SeqShape, SetterSpec, StructModel, StructShape, TakeSpec,
  ViewImpl, ViewSpec, WithSpec, WithoutSpec,
};

use super::common::{ident, ty};

/// The model's sources, each with its `accessors!` entries.
const SOURCES: &[(&str, &str)] = &[
  ("common.rs", include_str!("../../src/model/common.rs")),
  ("ctor.rs", include_str!("../../src/model/ctor.rs")),
  ("default.rs", include_str!("../../src/model/default.rs")),
  ("field.rs", include_str!("../../src/model/field.rs")),
  ("item.rs", include_str!("../../src/model/item.rs")),
  ("map.rs", include_str!("../../src/model/map.rs")),
  (
    "optional_collection.rs",
    include_str!("../../src/model/optional_collection.rs"),
  ),
  ("seq.rs", include_str!("../../src/model/seq.rs")),
  ("set.rs", include_str!("../../src/model/set.rs")),
  ("spec.rs", include_str!("../../src/model/spec.rs")),
  ("strings.rs", include_str!("../../src/model/strings.rs")),
  ("variant.rs", include_str!("../../src/model/variant.rs")),
  ("variants.rs", include_str!("../../src/model/variants.rs")),
];

/// The kind of a part, as `accessors!` spells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
  Ref,
  Copy,
  Option,
  OptionCopy,
  OptionStr,
  List,
}

/// One `accessors!` entry: `kind field: Type, "what" => names...;`.
struct Entry {
  kind: Kind,
  field: Ident,
  ty: Option<Type>,
  names: Vec<Ident>,
}

struct Entries(Vec<Entry>);

impl Parse for Entries {
  fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
    let mut entries = Vec::new();
    while !input.is_empty() {
      input.call(Attribute::parse_outer)?;
      let kind = input.call(Ident::parse_any)?;
      let kind = match kind.to_string().as_str() {
        "ref" => Kind::Ref,
        "copy" => Kind::Copy,
        "option" => Kind::Option,
        "option_copy" => Kind::OptionCopy,
        "option_str" => Kind::OptionStr,
        "list" => Kind::List,
        other => {
          return Err(syn::Error::new(
            kind.span(),
            format!("unknown kind `{other}`"),
          ));
        }
      };
      let field = input.call(Ident::parse_any)?;
      let ty = if input.peek(Token![:]) {
        input.parse::<Token![:]>()?;
        Some(input.parse()?)
      } else {
        None
      };
      input.parse::<Token![,]>()?;
      input.parse::<LitStr>()?;
      input.parse::<Token![=>]>()?;
      let mut names = Vec::new();
      loop {
        names.push(input.call(Ident::parse_any)?);
        if input.peek(Token![;]) {
          input.parse::<Token![;]>()?;
          break;
        }
        input.parse::<Token![,]>()?;
      }
      entries.push(Entry {
        kind,
        field,
        ty,
        names,
      });
    }
    Ok(Self(entries))
  }
}

/// Every `accessors!` entry of `source`.
fn entries(file: &str, source: &str) -> Vec<Entry> {
  let file_ast = syn::parse_file(source).unwrap_or_else(|err| panic!("{file}: {err}"));
  let mut out = Vec::new();
  for item in file_ast.items {
    let Item::Impl(item_impl) = item else {
      continue;
    };
    for impl_item in item_impl.items {
      let ImplItem::Macro(mac) = impl_item else {
        continue;
      };
      if !mac.mac.path.is_ident("accessors") {
        continue;
      }
      let Entries(found) = mac
        .mac
        .parse_body()
        .unwrap_or_else(|err| panic!("{file}: {err}"));
      out.extend(found);
    }
  }
  out
}

/// What a method takes as `self`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Receiver {
  Ref,
  Mut,
  Value,
}

/// What a method returns, as far as the check compares it: `&mut Self`, `Self`, or anything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Returns {
  MutSelf,
  OwnedSelf,
  Other,
}

/// The methods an entry writes, as `accessors!` writes them for its kind.
fn written(entry: &Entry) -> Vec<(String, Receiver, Returns)> {
  use Receiver::{Mut, Ref, Value};
  use Returns::{MutSelf, Other, OwnedSelf};

  let shapes: &[(Receiver, Returns)] = match entry.kind {
    Kind::Ref | Kind::Copy => &[(Mut, Other), (Mut, MutSelf), (Value, OwnedSelf)],
    Kind::Option | Kind::OptionCopy | Kind::OptionStr => &[
      (Mut, Other),
      (Mut, MutSelf),
      (Value, OwnedSelf),
      (Mut, MutSelf),
      (Value, OwnedSelf),
      (Mut, MutSelf),
      (Value, OwnedSelf),
      (Mut, Other),
    ],
    Kind::List => &[
      (Mut, Other),
      (Mut, MutSelf),
      (Value, OwnedSelf),
      (Mut, MutSelf),
      (Value, OwnedSelf),
      (Mut, MutSelf),
      (Mut, MutSelf),
      (Mut, Other),
      (Mut, Other),
      (Mut, MutSelf),
      (Mut, MutSelf),
      (Mut, Other),
    ],
  };
  assert_eq!(
    entry.names.len(),
    shapes.len(),
    "`{}`: the entry names {} methods besides the getter",
    entry.field,
    shapes.len()
  );
  let mut methods = vec![(entry.field.unraw().to_string(), Ref, Other)];
  for (name, (receiver, returns)) in entry.names.iter().zip(shapes) {
    methods.push((name.unraw().to_string(), *receiver, *returns));
  }
  methods
}

/// The part described as a field, with every family on that its shape takes.
fn described(entry: &Entry) -> FieldModel {
  let field_ty = || -> Type {
    entry
      .ty
      .clone()
      .unwrap_or_else(|| panic!("`{}`: the entry states no type", entry.field))
  };
  let get = |view: Option<ViewSpec>| match view {
    Some(view) => GetterSpec::new().with_view(view),
    None => GetterSpec::new(),
  };
  let get_mut = |view: Option<ViewSpec>| match view {
    Some(view) => MutSpec::new().with_view(view),
    None => MutSpec::new(),
  };
  let base = Families::new()
    .with_setters(vec![SetterSpec::new()])
    .with_withs(vec![WithSpec::new()]);
  // The `option` method families are distinct from the storage roles it also enables.
  let option_families = |families: Families| {
    families
      .with_skips(vec![Family::Ref, Family::RefMut])
      .with_maybe_sets(vec![MaybeSetSpec::new()])
      .with_maybe_withs(vec![MaybeWithSpec::new()])
      .with_clears(vec![ClearSpec::new()])
      .with_withouts(vec![WithoutSpec::new()])
      .with_takes(vec![TakeSpec::new()])
  };
  let name = FieldIdent::Named(entry.field.clone());
  match entry.kind {
    Kind::Ref => FieldModel::new(name, field_ty()).with_families(
      base
        .with_getters(vec![get(Some(ViewSpec::ByRef))])
        .with_muts(vec![get_mut(Some(ViewSpec::ByRef))]),
    ),
    Kind::Copy => FieldModel::new(name, field_ty()).with_families(
      base
        .with_getters(vec![get(Some(ViewSpec::ByCopy))])
        .with_muts(vec![get_mut(Some(ViewSpec::ByCopy))]),
    ),
    Kind::Option | Kind::OptionCopy => {
      let inner = field_ty();
      let getter = if entry.kind == Kind::Option {
        ViewSpec::AsRef
      } else {
        ViewSpec::ByCopy
      };
      FieldModel::new(name, ty(&format!("Option<{}>", quote::quote!(#inner))))
        .with_shape(FieldShape::Optional(OptionalShape::new().with_inner(inner)))
        .with_families(option_families(
          base
            .with_getters(vec![get(Some(getter))])
            .with_muts(vec![get_mut(Some(ViewSpec::AsRef))]),
        ))
    }
    Kind::OptionStr => FieldModel::new(name, ty("Option<String>"))
      .with_shape(FieldShape::Optional(
        OptionalShape::new().with_inner(ty("String")),
      ))
      .with_families(option_families(
        base
          .with_getters(vec![get(None)])
          .with_muts(vec![get_mut(None)]),
      )),
    Kind::List => {
      let element = field_ty();
      // The singular is what the entry's `push_` names.
      let push = entry.names[3].to_string();
      let singular = push
        .strip_prefix("push_")
        .unwrap_or_else(|| panic!("`{}`: `{push}` is no `push_` row", entry.field));
      FieldModel::new(name, ty(&format!("Vec<{}>", quote::quote!(#element))))
        .with_shape(FieldShape::Seq(
          SeqShape::new()
            .with_singular(ident(singular))
            .with_element(element),
        ))
        .with_families(
          base
            .with_getters(vec![get(None)])
            .with_muts(vec![get_mut(None)]),
        )
    }
  }
}

/// The methods vitrina generates for the part.
fn generated(entry: &Entry) -> Vec<(String, Receiver, Returns)> {
  let model = StructModel::new(ident("Part"), StructShape::Named)
    .with_view_impl(ViewImpl::None)
    .with_field(described(entry));
  let tokens = model
    .emit_impls()
    .unwrap_or_else(|err| panic!("`{}`: {err}", entry.field));
  let file: syn::File = syn::parse2(tokens).unwrap();
  let mut methods = Vec::new();
  for item in file.items {
    let Item::Impl(item_impl) = item else {
      continue;
    };
    for impl_item in item_impl.items {
      let ImplItem::Fn(method) = impl_item else {
        continue;
      };
      let receiver = match method.sig.inputs.first() {
        Some(FnArg::Receiver(receiver)) => match &receiver.kind {
          ReceiverKind::Reference(_, _, Some(_)) => Receiver::Mut,
          ReceiverKind::Reference(_, _, None) => Receiver::Ref,
          _ => Receiver::Value,
        },
        _ => panic!("`{}`: `{}` takes no `self`", entry.field, method.sig.ident),
      };
      let returns = match &method.sig.output {
        ReturnType::Type(_, ty) => match quote::quote!(#ty).to_string().as_str() {
          "& mut Self" => Returns::MutSelf,
          "Self" => Returns::OwnedSelf,
          _ => Returns::Other,
        },
        ReturnType::Default => Returns::Other,
      };
      methods.push((method.sig.ident.unraw().to_string(), receiver, returns));
    }
  }
  methods
}

#[test]
fn the_models_accessors_are_what_vitrina_generates() {
  let mut checked = 0;
  for (file, source) in SOURCES {
    for entry in entries(file, source) {
      let mut written = written(&entry);
      let mut generated = generated(&entry);
      written.sort();
      generated.sort();
      assert_eq!(written, generated, "{file}: `{}`", entry.field);
      checked += 1;
    }
  }
  // Every model type with a part has its entries read: a parser that finds none checks nothing.
  assert!(checked > 100, "only {checked} entries were read");
}
