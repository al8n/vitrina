//! Field predicates in generated methods, constants, constructors, and `Default`.

use quote::{ToTokens, quote};
use syn::{Generics, ImplItem, Item, ItemImpl, WherePredicate, parse_quote};
use vitrina_codegen::{
  CommonOptions, CtorModel, DefaultConstSpec, DefaultFnSpec, DefaultMode, DefaultModel,
  DefaultSource, Families, FieldDefault, FieldShape, GetterSpec, OptionalShape, RefMutSpec,
  SeqShape, SetterSpec, StructModel, ViewImpl,
};

use super::common::{attr, constant, ident, model, named, with_families};

fn impls(file: &syn::File) -> impl Iterator<Item = &ItemImpl> {
  file.items.iter().filter_map(|item| match item {
    Item::Impl(item) => Some(item),
    _ => None,
  })
}

fn methods(file: &syn::File) -> impl Iterator<Item = &syn::ImplItemFn> {
  impls(file).flat_map(|item| {
    item.items.iter().filter_map(|entry| match entry {
      ImplItem::Fn(method) => Some(method),
      _ => None,
    })
  })
}

fn method<'a>(file: &'a syn::File, name: &str) -> &'a syn::ImplItemFn {
  methods(file)
    .find(|method| method.sig.ident == name)
    .unwrap_or_else(|| panic!("missing {name}"))
}

fn count(generics: &Generics, expected: &WherePredicate) -> usize {
  generics
    .where_clause
    .iter()
    .flat_map(|clause| clause.predicates.iter())
    .filter(|predicate| *predicate == expected)
    .count()
}

fn outputs(model: &StructModel) -> [syn::File; 2] {
  [model.emit_item().unwrap(), model.emit_impls().unwrap()]
    .map(|tokens| syn::parse2(tokens).unwrap())
}

#[test]
fn fields_add_predicates_only_to_their_operations_and_callers() {
  let policy: WherePredicate = parse_quote!(T: Policy);
  let helper: WherePredicate = parse_quote!(T: Helper);
  let get_bound: WherePredicate = parse_quote!(T: Get);
  let named_bound: WherePredicate = parse_quote!(T: Named);
  let set_bound: WherePredicate = parse_quote!(T: Set);
  let inherited: WherePredicate = parse_quote!(T: Inherited);
  let size = with_families(
    named("size", "u8")
      .with_bound(policy.clone())
      .with_bound(policy.clone())
      .with_default(
        FieldDefault::new(DefaultSource::Value(parse_quote!(T::VALUE)))
          .with_func(
            DefaultFnSpec::new().with_common(CommonOptions::new().with_bound(helper.clone())),
          )
          .with_constant(DefaultConstSpec::new()),
      ),
    |families| {
      families
        .with_getters(vec![
          GetterSpec::new().with_common(
            CommonOptions::new()
              .with_bound(policy.clone())
              .with_bound(get_bound.clone()),
          ),
          GetterSpec::new().with_common(
            CommonOptions::new()
              .with_name(ident("named_size"))
              .with_bound(named_bound.clone()),
          ),
        ])
        .with_setters(vec![
          SetterSpec::new().with_common(CommonOptions::new().with_bound(set_bound.clone())),
        ])
    },
  );
  let sibling = named("sibling", "u8").with_default(
    FieldDefault::new(DefaultSource::Value(parse_quote!(4)))
      .with_func(DefaultFnSpec::new().with_common(constant())),
  );
  let marker = with_families(
    named("marker", "::core::marker::PhantomData<T>").with_default(FieldDefault::new(
      DefaultSource::Value(parse_quote!(::core::marker::PhantomData)),
    )),
    |families| families.with_skip_all(true),
  );
  let model = model(vec![size, sibling, marker])
    .with_generics(parse_quote!(<T>))
    .with_defaults(Families::new().with_getters(vec![
      GetterSpec::new().with_common(CommonOptions::new().with_bound(inherited.clone())),
    ]))
    .with_view_impl(ViewImpl::ByRef)
    .with_ctor(CtorModel::new(ident("new")))
    .with_ctor(CtorModel::new(ident("named_ctor")).with_common(constant()))
    .with_ctor(CtorModel::new(ident("try_new")).with_error(parse_quote!(())))
    .with_default(DefaultModel::new());

  for mode in [DefaultMode::Auto, DefaultMode::Fields] {
    let model = model
      .clone()
      .with_default(DefaultModel::new().with_mode(mode));
    for file in outputs(&model) {
      for (name, extra) in [
        ("size", Some(&get_bound)),
        ("named_size", Some(&named_bound)),
        ("set_size", Some(&set_bound)),
        ("default_size", Some(&helper)),
        ("new", Some(&helper)),
        ("named_ctor", None),
        ("try_new", Some(&helper)),
      ] {
        let generics = &method(&file, name).sig.generics;
        assert_eq!(count(generics, &policy), 1, "{name}");
        if let Some(extra) = extra {
          assert_eq!(count(generics, extra), 1, "{name}");
        }
      }
      for name in ["sibling", "default_sibling"] {
        assert_eq!(
          count(&method(&file, name).sig.generics, &policy),
          0,
          "{name}"
        );
      }
      assert_eq!(count(&method(&file, "size").sig.generics, &inherited), 1);
      assert_eq!(
        count(&method(&file, "named_size").sig.generics, &inherited),
        0
      );
      let constant_impl = impls(&file)
        .find(|item| {
          item.items.iter().any(
            |entry| matches!(entry, ImplItem::Const(constant) if constant.ident == "DEFAULT_SIZE"),
          )
        })
        .unwrap();
      assert_eq!(count(&constant_impl.generics, &policy), 1);
      assert_eq!(count(&constant_impl.generics, &helper), 0);
      let constant_allows: Vec<String> = constant_impl
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("allow"))
        .map(|attr| {
          attr
            .to_token_stream()
            .to_string()
            .split_whitespace()
            .collect()
        })
        .collect();
      assert_eq!(constant_allows, vec!["#[allow(rustdoc::all)]"]);
      let default_impl = impls(&file)
        .find(|item| {
          item.trait_.as_ref().is_some_and(|(path, _)| {
            path
              .segments
              .last()
              .is_some_and(|segment| segment.ident == "Default")
          })
        })
        .unwrap();
      assert_eq!(count(&default_impl.generics, &policy), 1);
      assert_eq!(count(&default_impl.generics, &helper), 1);
      for item in impls(&file).filter(|item| {
        item.trait_.as_ref().is_some_and(|(path, _)| {
          path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "Viewable")
        })
      }) {
        assert_eq!(count(&item.generics, &policy), 0);
      }
      if let Some(Item::Struct(item)) = file.items.first() {
        assert_eq!(count(&item.generics, &policy), 0);
      }
    }
  }
}

#[test]
fn many_gated_field_predicates_use_the_linear_chain() {
  let mut fields: Vec<_> = (0..5)
    .map(|index| {
      let trait_name = ident(&format!("Policy{index}"));
      let flag = ident(&format!("field{index}"));
      with_families(
        named(&format!("field{index}"), "u8")
          .with_cfg(attr(quote!(#[cfg(#flag)])))
          .with_bound(parse_quote!(T: #trait_name))
          .with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(0)))),
        |families| families.with_skip_all(true),
      )
    })
    .collect();
  fields.push(with_families(
    named("marker", "::core::marker::PhantomData<T>").with_default(FieldDefault::new(
      DefaultSource::Value(parse_quote!(::core::marker::PhantomData)),
    )),
    |families| families.with_skip_all(true),
  ));
  let model = model(fields)
    .with_generics(parse_quote!(<T>))
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new().with_mode(DefaultMode::Fields));
  for tokens in [model.emit_item().unwrap(), model.emit_impls().unwrap()] {
    let text = tokens.to_string();
    assert!(text.contains("__vitrina_b4"));
    let file: syn::File = syn::parse2(tokens).unwrap();
    let mut seen = [false; 2];
    for item in file.items {
      let Item::Const(item) = item else { continue };
      let syn::Expr::Block(block) = *item.expr else {
        continue;
      };
      for statement in block.block.stmts {
        let invocation = match statement {
          syn::Stmt::Macro(statement) => statement.mac,
          syn::Stmt::Expr(syn::Expr::Macro(expression), _) => expression.mac,
          _ => continue,
        };
        if !invocation.path.is_ident("__vitrina_b0") {
          continue;
        }
        let body: String = invocation.tokens.to_string().split_whitespace().collect();
        let index = if body.contains("fnnew(") {
          0
        } else if body.contains("::core::default::DefaultforS") {
          1
        } else {
          continue;
        };
        let groups: Vec<_> = invocation
          .tokens
          .into_iter()
          .filter_map(|token| match token {
            proc_macro2::TokenTree::Group(group)
              if group.delimiter() == proc_macro2::Delimiter::Bracket =>
            {
              Some(group)
            }
            _ => None,
          })
          .collect();
        assert!(groups.len() >= 6);
        for (field, group) in (0..5).zip(&groups[1..6]) {
          let trait_name = ident(&format!("Policy{field}"));
          assert_eq!(
            group.stream().to_string(),
            quote!(T: #trait_name,).to_string()
          );
        }
        seen[index] = true;
      }
    }
    assert_eq!(seen, [true, true]);
  }
}

#[test]
fn inferred_option_and_sequence_methods_keep_the_field_predicate() {
  let policy: WherePredicate = parse_quote!(T: Policy);
  let generic = named("generic", "T").with_bound(policy.clone());
  let option = with_families(
    named("option", "Option<u8>")
      .with_bound(policy.clone())
      .with_shape(FieldShape::Optional(OptionalShape::new())),
    |families| {
      families
        .with_setters(vec![SetterSpec::new()])
        .with_ref_muts(vec![RefMutSpec::new()])
    },
  );
  let sequence = named("items", "Vec<u8>")
    .with_bound(policy.clone())
    .with_shape(FieldShape::Seq(
      SeqShape::new().with_singular(ident("item")),
    ));
  let model = model(vec![generic, option, sequence]).with_generics(parse_quote!(<T>));
  for file in outputs(&model) {
    for name in [
      "generic",
      "option_ref",
      "option_ref_mut",
      "set_option",
      "push_item",
      "take_items",
    ] {
      assert_eq!(
        count(&method(&file, name).sig.generics, &policy),
        1,
        "{name}"
      );
    }
    let viewable: WherePredicate = parse_quote!(T: ::vitrina::Viewable);
    assert_eq!(count(&method(&file, "generic").sig.generics, &viewable), 1);
  }
}

#[test]
fn constant_impl_combines_field_and_constant_cfgs_and_sized_bounds() {
  let policy: WherePredicate = parse_quote!(T: Policy);
  let sized: WherePredicate = parse_quote!(T: ::core::marker::Sized);
  let field = named("value", "T")
    .with_cfg(attr(quote!(#[cfg(field_on)])))
    .with_bound(policy.clone())
    .with_default(
      FieldDefault::new(DefaultSource::Value(parse_quote!(T::VALUE)))
        .with_func(DefaultFnSpec::new())
        .with_constant(
          DefaultConstSpec::new()
            .with_common(CommonOptions::new().with_attr(attr(quote!(#[cfg(const_on)])))),
        ),
    );
  let mut generics: Generics = parse_quote!(<T: ?Sized>);
  generics.make_where_clause().predicates.push(policy.clone());
  let model = model(vec![field]).with_generics(generics);
  for file in outputs(&model) {
    let item = impls(&file)
      .find(|item| {
        item.items.iter().any(
          |entry| matches!(entry, ImplItem::Const(constant) if constant.ident == "DEFAULT_VALUE"),
        )
      })
      .unwrap();
    assert_eq!(count(&item.generics, &policy), 1);
    assert_eq!(count(&item.generics, &sized), 1);
    let attrs: String = item
      .attrs
      .iter()
      .map(ToTokens::to_token_stream)
      .collect::<proc_macro2::TokenStream>()
      .to_string()
      .split_whitespace()
      .collect();
    assert!(attrs.contains("#[cfg(field_on)]"), "{attrs}");
    assert!(attrs.contains("#[cfg(const_on)]"), "{attrs}");
    let functions: Vec<_> = methods(&file)
      .filter(|method| method.sig.ident == "default_value")
      .collect();
    assert_eq!(functions.len(), 2);
    for function in functions {
      assert_eq!(count(&function.sig.generics, &policy), 1);
      assert_eq!(count(&function.sig.generics, &sized), 1);
    }
  }
}

#[test]
fn cfg_and_skip_gate_constructor_and_default_predicates() {
  let policy: WherePredicate = parse_quote!(T: Policy);
  let gated = with_families(
    named("gated", "u8")
      .with_bound(policy.clone())
      .with_cfg(attr(quote!(#[cfg(test)])))
      .with_default(FieldDefault::new(DefaultSource::Value(parse_quote!(1)))),
    |families| families.with_skip_all(true),
  );
  let marker = named("marker", "::core::marker::PhantomData<T>")
    .with_default(FieldDefault::new(DefaultSource::Default));
  let model = model(vec![gated, marker])
    .with_generics(parse_quote!(<T>))
    .with_ctor(CtorModel::new(ident("new")))
    .with_default(DefaultModel::new());
  for mode in [DefaultMode::Auto, DefaultMode::Fields] {
    let model = model
      .clone()
      .with_default(DefaultModel::new().with_mode(mode));
    for file in outputs(&model) {
      assert!(!methods(&file).any(|method| method.sig.ident == "gated"));
      let mut seen = [false; 2];
      for ctor in methods(&file).filter(|method| method.sig.ident == "new") {
        let attrs: String = ctor
          .attrs
          .iter()
          .map(ToTokens::to_token_stream)
          .collect::<proc_macro2::TokenStream>()
          .to_string()
          .split_whitespace()
          .collect();
        let enabled = attrs.contains("#[cfg(test)]");
        let disabled = attrs.contains("#[cfg(not(test))]");
        if enabled || disabled {
          assert_eq!(count(&ctor.sig.generics, &policy), usize::from(enabled));
          seen[usize::from(enabled)] = true;
        }
      }
      assert_eq!(seen, [true, true]);
      let mut seen = [false; 2];
      for item in impls(&file).filter(|item| {
        item.trait_.as_ref().is_some_and(|(path, _)| {
          path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "Default")
        })
      }) {
        let attrs: String = item
          .attrs
          .iter()
          .map(ToTokens::to_token_stream)
          .collect::<proc_macro2::TokenStream>()
          .to_string()
          .split_whitespace()
          .collect();
        let enabled = attrs.contains("#[cfg(test)]");
        let disabled = attrs.contains("#[cfg(not(test))]");
        if enabled || disabled {
          assert_eq!(count(&item.generics, &policy), usize::from(enabled));
          seen[usize::from(enabled)] = true;
        }
      }
      assert_eq!(seen, [true, true]);
    }
  }
}
