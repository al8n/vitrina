//! Downstream behavior of predicates declared on a field.

use core::marker::PhantomData;

use vitrina::View;

trait Policy {
  const VALUE: u8;
}

struct Enabled;

impl Policy for Enabled {
  const VALUE: u8 = 7;
}

struct Disabled;

#[derive(View)]
#[view(new(const), new(name = runtime), try_new(error = ()), default)]
struct Limits<T> {
  #[view(
    bound = "T: Policy",
    default(value = T::VALUE, fn, const),
    get(by = copy),
    get(name = read_size, by = copy),
    setter
  )]
  size: u8,
  #[view(default(value = 9, fn(const)), get(by = copy), setter)]
  independent: u8,
  #[view(skip, default(value = PhantomData))]
  marker: PhantomData<T>,
}

const CONST_LIMITS: Limits<Enabled> = Limits::new();

#[test]
fn bounded_operations_share_the_field_predicate() {
  let mut limits = Limits::<Enabled>::new();
  assert_eq!(CONST_LIMITS.size, 7);
  assert_eq!(Limits::<Enabled>::DEFAULT_SIZE, 7);
  assert_eq!(Limits::<Enabled>::default_size(), 7);
  assert_eq!((limits.size(), limits.read_size()), (7, 7));
  limits.set_size(3);
  assert_eq!(limits.size(), 3);
  assert_eq!(Limits::<Enabled>::runtime().size(), 7);
  assert_eq!(Limits::<Enabled>::try_new().unwrap().size(), 7);
  assert_eq!(Limits::<Enabled>::default().size(), 7);
}

#[test]
fn an_unbounded_instance_keeps_other_fields_and_viewable() {
  let mut limits = Limits::<Disabled> {
    size: 11,
    independent: 12,
    marker: PhantomData,
  };
  assert_eq!(limits.independent(), 12);
  limits.set_independent(13);
  assert_eq!(Limits::<Disabled>::default_independent(), 9);
  let viewed = <Limits<Disabled> as vitrina::Viewable>::view(&limits);
  assert_eq!((viewed.size, viewed.independent()), (11, 13));
}

#[derive(View)]
#[view(new, default(fields))]
struct Fields<T> {
  #[view(bound = "T: Policy", skip, default(value = T::VALUE))]
  size: u8,
  #[view(skip, default(value = PhantomData))]
  marker: PhantomData<T>,
}

#[test]
fn skipped_methods_still_bound_fieldwise_default() {
  assert_eq!(Fields::<Enabled>::new().size, 7);
  assert_eq!(Fields::<Enabled>::default().size, 7);
  let without_policy = Fields::<Disabled> {
    size: 4,
    marker: PhantomData,
  };
  assert_eq!(without_policy.size, 4);
}

#[derive(View)]
#[view(get(by = ref))]
struct Shapes<T> {
  #[view(optional, maybe_set, bound = "T: Policy")]
  value: Option<u8>,
  #[view(seq(item = tag), bound = "T: Policy")]
  tags: Vec<u8>,
  #[view(skip)]
  marker: PhantomData<T>,
  plain: u8,
}

#[test]
fn shape_methods_apply_the_field_predicate() {
  let mut value = Shapes::<Enabled> {
    value: None,
    tags: Vec::new(),
    marker: PhantomData,
    plain: 1,
  };
  value.maybe_set_value(Some(2));
  value.push_tag(3);
  assert_eq!(value.value_ref(), Some(&2));
  assert_eq!(value.tags, [3]);

  let unrestricted = Shapes::<Disabled> {
    value: None,
    tags: Vec::new(),
    marker: PhantomData,
    plain: 4,
  };
  assert_eq!(*unrestricted.plain(), 4);
}
