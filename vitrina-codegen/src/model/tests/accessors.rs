//! The accessors of a few model types: each kind of part, as the model writes it.

use syn::{Attribute, Path, Type, Visibility, WherePredicate, parse_quote};

use super::{field, ident};
use crate::{
  Callable, CommonOptions, CtorModel, DebugOut, Families, Family, FieldShape, MapMethodSpec,
  MapRow, MapShape, MapTable, OptionalCollection, OptionalMapMethodSpec, OptionalMapRow,
  OptionalMapTable, OptionalSeqMethodSpec, OptionalSeqRow, OptionalSeqTable, OptionalSetMethodSpec,
  OptionalSetRow, OptionalSetTable, PinnedView, SeqKey, SeqMethodSpec, SeqShape, SeqTable,
  SetMethodSpec, SetRow, SetShape, SetTable, StructModel, StructShape, ViewImpl, ViewSpec,
};

#[test]
fn an_optional_part() {
  let mut options = CommonOptions::new();
  assert!(options.is_empty());
  assert_eq!(options.name(), None);

  options.set_name(ident("n"));
  assert_eq!(options.name(), Some(&ident("n")));
  *options.name_mut().unwrap() = ident("m");
  assert_eq!(options.take_name(), Some(ident("m")));
  assert_eq!(options.name(), None);

  options.maybe_set_rename(Some(ident("r"))).clear_rename();
  assert_eq!(options.rename(), None);
  options.maybe_set_rename(Some(ident("r")));
  assert_eq!(options.rename(), Some(&ident("r")));
  options.clear_rename();
  assert_eq!(options.rename(), None);

  let options = options
    .with_rename(ident("r"))
    .without_rename()
    .maybe_with_name(None)
    .with_vis(parse_quote!(pub(crate)));
  assert_eq!(options.rename(), None);
  let restricted: Visibility = parse_quote!(pub(crate));
  assert_eq!(options.vis(), Some(&restricted));
  assert!(!options.is_empty());
}

#[test]
fn an_optional_copy_part_and_an_optional_string() {
  let mut options = CommonOptions::new().with_constness(true);
  assert_eq!(options.constness(), Some(true));
  if let Some(constness) = options.constness_mut() {
    *constness = false;
  }
  assert_eq!(options.take_constness(), Some(false));
  assert_eq!(options.constness(), None);

  let mut options = options.with_doc("Returns the port.".to_owned());
  assert_eq!(options.doc(), Some("Returns the port."));
  options.doc_mut().unwrap().make_ascii_uppercase();
  assert_eq!(options.doc(), Some("RETURNS THE PORT."));
  assert_eq!(options.take_doc().as_deref(), Some("RETURNS THE PORT."));
}

#[test]
fn a_list_part() {
  let inline: Attribute = parse_quote!(#[inline]);
  let cold: Attribute = parse_quote!(#[cold]);
  let track: Attribute = parse_quote!(#[track_caller]);

  let mut options = CommonOptions::new()
    .with_attr(inline.clone())
    .with_attr(cold.clone());
  assert_eq!(options.attrs(), [inline.clone(), cold.clone()]);

  options
    .insert_attr(1, track.clone())
    .push_attr(inline.clone());
  assert_eq!(
    options.attrs(),
    [inline.clone(), track.clone(), cold.clone(), inline.clone()]
  );
  assert_eq!(options.remove_attr(1), track);
  assert_eq!(options.pop_attr(), Some(inline.clone()));

  options.attrs_extend([track.clone(), track.clone()]);
  options.attrs_retain(|attr| *attr != track);
  assert_eq!(options.attrs(), [inline.clone(), cold.clone()]);
  options.attrs_truncate(1);
  assert_eq!(options.attrs(), core::slice::from_ref(&inline));
  options.attrs_mut()[0] = cold.clone();
  assert_eq!(options.take_attrs(), vec![cold.clone()]);
  assert!(options.attrs().is_empty());

  let options = options.with_attrs(vec![inline.clone()]);
  assert_eq!(options.attrs(), [inline]);
}

#[test]
fn parts_by_reference_and_by_copy() {
  let mut model = StructModel::new(ident("Server"), StructShape::Named);
  assert_eq!(model.ident(), &ident("Server"));
  let runtime: Path = parse_quote!(::vitrina);
  assert_eq!(model.crate_path(), &runtime);
  let private: Visibility = parse_quote!();
  assert_eq!(model.vis(), &private);
  assert_eq!(model.shape(), StructShape::Named);
  assert_eq!(model.view_impl(), ViewImpl::ByRef);

  *model.ident_mut() = ident("Client");
  model
    .set_crate_path(parse_quote!(my::vitrina))
    .set_view_impl(ViewImpl::ByCopy)
    .set_debug(DebugOut::Stderr);
  *model.shape_mut() = StructShape::Tuple;
  assert_eq!(model.ident(), &ident("Client"));
  let reexport: Path = parse_quote!(my::vitrina);
  assert_eq!(model.crate_path(), &reexport);
  assert_eq!(model.view_impl(), ViewImpl::ByCopy);
  assert_eq!(model.debug(), Some(&DebugOut::Stderr));
  assert_eq!(model.shape(), StructShape::Tuple);

  let model = model
    .with_vis(parse_quote!(pub))
    .with_field(field("port", parse_quote!(u16)))
    .with_ctor(CtorModel::new(ident("new")))
    .with_doc("A client.".to_owned());
  let public: Visibility = parse_quote!(pub);
  assert_eq!(model.vis(), &public);
  assert_eq!(model.fields().len(), 1);
  assert_eq!(model.ctors()[0].name(), &ident("new"));
  assert!(!model.ctors()[0].is_fallible());
  assert_eq!(model.docs(), ["A client."]);
}

#[test]
fn a_field_and_its_families() {
  let mut port = field("tags", parse_quote!(Vec<String>))
    .with_shape(FieldShape::Seq(SeqShape::new().with_singular(ident("tag"))))
    .with_rename(ident("labels"))
    .with_cfg(parse_quote!(#[cfg(feature = "tags")]));
  port.families_mut().push_skip(Family::Take);
  let ty: Type = parse_quote!(Vec<String>);
  assert_eq!(port.ty(), &ty);
  assert_eq!(port.rename(), Some(&ident("labels")));
  assert_eq!(port.cfgs().len(), 1);
  assert!(port.families().skips_family(Family::Take));
  assert!(!port.families().skips_family(Family::Get));
  match port.shape() {
    FieldShape::Seq(shape) => assert_eq!(shape.singular(), Some(&ident("tag"))),
    shape => panic!("{shape:?}"),
  }
}

#[test]
fn a_field_has_an_ordered_list_of_bounds() {
  let first: WherePredicate = parse_quote!(T: Clone);
  let second: WherePredicate = parse_quote!(T: Copy);
  let mut value = field("value", parse_quote!(T))
    .with_bound(first.clone())
    .with_bound(second.clone());
  assert_eq!(value.bounds(), [first.clone(), second.clone()]);
  value.bounds_mut().swap(0, 1);
  assert_eq!(value.take_bounds(), vec![second, first]);
  assert!(value.bounds().is_empty());
}

#[test]
fn the_seq_table_by_key() {
  let mut table = SeqTable::new();
  for key in SeqKey::ALL {
    assert_eq!(table.row(key), &SeqMethodSpec::new());
  }
  table.row_mut(SeqKey::Len).set_enabled(true);
  table.set_row(SeqKey::Pop, SeqMethodSpec::new().with_enabled(false));
  let table = table.with_row(
    SeqKey::Push,
    SeqMethodSpec::new().with_common(CommonOptions::new().with_rename(ident("add_tag"))),
  );
  assert_eq!(table.row(SeqKey::Len).enabled(), Some(true));
  assert_eq!(table.row(SeqKey::Pop).enabled(), Some(false));
  assert_eq!(
    table.row(SeqKey::Push).common().rename(),
    Some(&ident("add_tag"))
  );
  assert_eq!(
    table.row(SeqKey::IsEmpty).enabled(),
    None,
    "rows are distinct"
  );
}

#[test]
fn a_pinned_view() {
  let pinned = PinnedView::new(
    parse_quote!(&[u8]),
    Callable::Path(parse_quote!(<[u8]>::as_ref)),
  );
  assert!(!pinned.inside_option());
  let pinned = pinned.with_inside_option(true);
  assert!(pinned.inside_option());
  let func = Callable::Path(parse_quote!(<[u8]>::as_ref));
  assert_eq!(pinned.func(), &func);
  let view = ViewSpec::Pinned(pinned);
  let ty: Type = parse_quote!(&[u8]);
  assert!(matches!(view, ViewSpec::Pinned(ref pinned) if *pinned.ty() == ty));
}

#[test]
fn the_map_and_members_tables_by_row() {
  let mut table = MapTable::new();
  for &row in MapRow::ALL {
    assert_eq!(table.row(row), &MapMethodSpec::new());
  }
  assert_eq!(table.take(), None);
  assert_eq!(table.replace(), None);
  table.row_mut(MapRow::Len).set_enabled(true);
  table.set_row(MapRow::Remove, MapMethodSpec::new().with_enabled(false));
  let table = table
    .with_row(
      MapRow::Get,
      MapMethodSpec::new().with_common(CommonOptions::new().with_rename(ident("score_of"))),
    )
    .with_take(false);
  assert_eq!(table.row(MapRow::Len).enabled(), Some(true));
  assert_eq!(table.row(MapRow::Remove).enabled(), Some(false));
  assert_eq!(
    table.row(MapRow::Get).common().rename(),
    Some(&ident("score_of"))
  );
  assert_eq!(
    table.row(MapRow::GetMut).enabled(),
    None,
    "rows are distinct"
  );
  assert_eq!(table.take(), Some(false));

  let mut table = SetTable::new();
  for &row in SetRow::ALL {
    assert_eq!(table.row(row), &SetMethodSpec::new());
  }
  table
    .set_take(false)
    .row_mut(SetRow::Contains)
    .set_enabled(true);
  assert_eq!(table.row(SetRow::Contains).enabled(), Some(true));
  assert_eq!(
    table.row(SetRow::Insert).enabled(),
    None,
    "rows are distinct"
  );
  assert_eq!(table.take(), Some(false));
}

#[test]
fn the_map_and_members_shapes_and_families_parts() {
  let key: Type = parse_quote!(String);
  let value: Type = parse_quote!(u32);
  let mut shape = MapShape::new()
    .with_singular(ident("score"))
    .with_key(key.clone());
  shape.set_value(value.clone());
  assert_eq!(shape.singular(), Some(&ident("score")));
  assert_eq!((shape.key(), shape.value()), (Some(&key), Some(&value)));
  assert_eq!(shape.take_key(), Some(key.clone()));
  assert_eq!(shape.key(), None);

  let shape = SetShape::new()
    .with_singular(ident("tag"))
    .with_member(key.clone());
  assert_eq!(shape.singular(), Some(&ident("tag")));
  assert_eq!(shape.member(), Some(&key));

  let mut families = Families::new();
  families.map_mut().row_mut(MapRow::Len).set_enabled(true);
  let families = families.with_set(SetTable::new().with_take(false));
  assert_eq!(families.map().row(MapRow::Len).enabled(), Some(true));
  assert_eq!(families.set().take(), Some(false));
  assert_eq!(families.seq().take(), None, "the parts are distinct");
  assert_eq!(families.seq().replace(), None);
  assert_eq!(families.map().replace(), None);
  assert_eq!(families.set().replace(), None);
  let families = families
    .with_seq(SeqTable::new().with_replace(true))
    .with_map(MapTable::new().with_replace(true))
    .with_set(SetTable::new().with_replace(true));
  assert_eq!(families.seq().replace(), Some(true));
  assert_eq!(families.map().replace(), Some(true));
  assert_eq!(families.set().replace(), Some(true));
}

#[test]
fn the_optional_collection_tables_by_row() {
  let mut seq_table = OptionalSeqTable::new();
  for &row in OptionalSeqRow::ALL {
    assert_eq!(seq_table.row(row), &OptionalSeqMethodSpec::new());
  }
  seq_table.row_mut(OptionalSeqRow::MapMut).set_enabled(true);
  seq_table.set_row(
    OptionalSeqRow::OrEmpty,
    OptionalSeqMethodSpec::new()
      .with_enabled(true)
      .with_common(CommonOptions::new().with_rename(ident("tags_slice"))),
  );
  let seq_table = seq_table.with_row(
    OptionalSeqRow::SetNone,
    OptionalSeqMethodSpec::new().with_enabled(true),
  );
  assert_eq!(seq_table.row(OptionalSeqRow::MapMut).enabled(), Some(true));
  assert_eq!(
    seq_table.row(OptionalSeqRow::OrEmpty).common().rename(),
    Some(&ident("tags_slice"))
  );
  assert_eq!(seq_table.row(OptionalSeqRow::SetNone).enabled(), Some(true));
  assert_eq!(seq_table.row(OptionalSeqRow::Map).enabled(), None);

  let mut map_table = OptionalMapTable::new();
  for &row in OptionalMapRow::ALL {
    assert_eq!(map_table.row(row), &OptionalMapMethodSpec::new());
  }
  map_table.row_mut(OptionalMapRow::MapEach).set_enabled(true);
  assert_eq!(map_table.row(OptionalMapRow::MapEach).enabled(), Some(true));
  assert_eq!(map_table.row(OptionalMapRow::Map).enabled(), None);

  let mut set_table = OptionalSetTable::new();
  for &row in OptionalSetRow::ALL {
    assert_eq!(set_table.row(row), &OptionalSetMethodSpec::new());
  }
  set_table
    .row_mut(OptionalSetRow::OrInsertDefault)
    .set_enabled(true);
  assert_eq!(
    set_table.row(OptionalSetRow::OrInsertDefault).enabled(),
    Some(true)
  );
  assert_eq!(set_table.row(OptionalSetRow::Map).enabled(), None);

  let mut f = field("tags", parse_quote!(Option<Vec<String>>))
    .with_optional_collection(OptionalCollection::Seq);
  assert_eq!(f.optional_collection(), Some(OptionalCollection::Seq));
  assert_eq!(f.take_optional_collection(), Some(OptionalCollection::Seq));
  assert_eq!(f.optional_collection(), None);

  let families = Families::new()
    .with_optional_seq(seq_table)
    .with_optional_map(map_table)
    .with_optional_set(set_table);
  assert_eq!(
    families
      .optional_seq()
      .row(OptionalSeqRow::MapMut)
      .enabled(),
    Some(true)
  );
  assert_eq!(
    families
      .optional_map()
      .row(OptionalMapRow::MapEach)
      .enabled(),
    Some(true)
  );
  assert_eq!(
    families
      .optional_set()
      .row(OptionalSetRow::OrInsertDefault)
      .enabled(),
    Some(true)
  );
}

#[test]
fn callable_keeps_path_and_expr_distinct() {
  let path: syn::ExprPath = parse_quote!(String::len);
  let expr: syn::Expr = parse_quote!(String::len);
  let as_path = Callable::from(path);
  let as_expr = Callable::from(expr);
  assert_ne!(as_path, as_expr);
  assert!(matches!(as_path, Callable::Path(_)));
  assert!(matches!(as_expr, Callable::Expr(_)));

  let closure = Callable::Expr(parse_quote!(|s: &String| s.len()));
  let mut pinned = PinnedView::new(parse_quote!(usize), as_path.clone());
  assert_eq!(pinned.func(), &as_path);
  pinned.set_func(closure.clone());
  assert_eq!(pinned.func(), &closure);

  let mut conv = crate::FnConversion::new(as_path);
  conv.set_func(as_expr.clone());
  assert_eq!(conv.func(), &as_expr);
}
