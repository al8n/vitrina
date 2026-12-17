//! The canonical form of a type: the spellings of one type it makes equal, and the types it keeps
//! apart.

use syn::Type;

use crate::model::{canonical, same_type};

fn ty(text: &str) -> Type {
  syn::parse_str(text).unwrap()
}

#[test]
fn equivalent_spellings_canonicalise_equally() {
  for (a, b) in [
    // The optional `::` before a list of type arguments.
    ("BTreeSet::<T>", "BTreeSet<T>"),
    (
      "::vitrina::Member::<BTreeSet<T>>",
      "::vitrina::Member<BTreeSet<T>>",
    ),
    ("Option::<Vec::<T>>", "Option<Vec<T>>"),
    // A trailing comma in every list.
    ("fn(T,)", "fn(T)"),
    ("BTreeSet<fn(T,)>", "BTreeSet<fn(T)>"),
    ("BTreeMap<K, V,>", "BTreeMap<K, V>"),
    ("(A, B,)", "(A, B)"),
    ("Box<dyn Fn(T,) -> U>", "Box<dyn Fn(T) -> U>"),
    (
      "Box<dyn Iterator<Item = T,>>",
      "Box<dyn Iterator<Item = T>>",
    ),
    ("for<'a,> fn(&'a T)", "for<'a> fn(&'a T)"),
    ("Box<dyn for<'a,> Fn(&'a T)>", "Box<dyn for<'a> Fn(&'a T)>"),
    // Redundant parentheses and an empty `<>`.
    ("(M)", "M"),
    ("M<>", "M"),
    ("&(T)", "&T"),
    ("[(T); 2]", "[T; 2]"),
    ("[T; ((2))]", "[T; 2]"),
    ("[T; (1 + 2) * (3)]", "[T; (1 + 2) * 3]"),
    ("fn(T) -> (U)", "fn(T) -> U"),
    ("Box<(dyn Trait)>", "Box<dyn Trait>"),
    ("Box<dyn (Trait) + Send>", "Box<dyn Trait + Send>"),
    (
      "<(M) as ::vitrina::Mapping<>>::Value",
      "<M as ::vitrina::Mapping>::Value",
    ),
    ("Box<dyn Lend<Item<> = T>>", "Box<dyn Lend<Item = T>>"),
    // What else says nothing: an empty `for<>`, a parameter's name, a unit return type, the
    // `Rust` ABI, the implicit `C` one, an `r#` and the order of a list of bounds.
    ("for<> fn(T)", "fn(T)"),
    ("fn(x: u8) -> ()", "fn(u8)"),
    ("extern \"Rust\" fn(u8)", "fn(u8)"),
    ("extern fn(u8)", "extern \"C\" fn(u8)"),
    ("r#Foo<T>", "Foo<T>"),
    ("&'r#a T", "&'a T"),
    ("&'r#a dyn Trait<'r#a>", "&'a dyn Trait<'a>"),
    ("for<'r#a> fn(&'r#a T)", "for<'a> fn(&'a T)"),
    ("fn(&'_ T)", "fn(&T)"),
    ("Box<dyn Fn(&'_ T)>", "Box<dyn Fn(&T)>"),
    ("Box<dyn Callback(&'_ T)>", "Box<dyn Callback(&T)>"),
    ("Box<dyn Send + Trait>", "Box<dyn Trait + Send>"),
    (
      "impl Iterator<Item: Send + Clone>",
      "impl Iterator<Item: Clone + Send>",
    ),
  ] {
    assert!(same_type(&ty(a), &ty(b)), "`{a}` and `{b}` are one type");
    let once = canonical(&ty(a));
    assert!(
      canonical(&once) == once,
      "`{a}` is canonical once canonicalised"
    );
  }
}

#[test]
fn inequivalent_types_stay_apart() {
  for (a, b) in [
    // A one-element tuple keeps its comma: `(T)` is `T`.
    ("(T,)", "T"),
    ("(T,)", "(T)"),
    // The leading `::` chooses where a path starts.
    ("::vitrina::Value<M>", "vitrina::Value<M>"),
    ("fn(T)", "fn(T) -> T"),
    ("fn(T) -> ((),)", "fn(T)"),
    ("BTreeSet<T>", "BTreeSet<U>"),
    ("Vec<T>", "Vec<T, A>"),
    ("&T", "&mut T"),
    ("*const T", "*mut T"),
    ("&'a T", "&T"),
    ("&'_ T", "&T"),
    ("for<'a> fn(&'a T)", "fn(&'a T)"),
    ("for<'a> fn(&'a T)", "for<'b> fn(&'b T)"),
    ("[T; 2]", "[T; 3]"),
    ("[T; (1 + 2) * 3]", "[T; 1 + 2 * 3]"),
    ("dyn Trait", "dyn Trait + Send"),
    ("Box<dyn Trait + Send>", "Box<dyn Trait + Sync>"),
    ("fn(u8)", "unsafe fn(u8)"),
    ("fn(u8)", "extern \"C\" fn(u8)"),
    ("extern \"C\" fn(u8)", "extern \"system\" fn(u8)"),
  ] {
    assert!(!same_type(&ty(a), &ty(b)), "`{a}` and `{b}` are two types");
  }
}
