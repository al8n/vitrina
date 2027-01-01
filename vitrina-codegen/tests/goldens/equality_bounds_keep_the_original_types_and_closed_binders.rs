pub struct S<T: ?Sized, r#type: ?Sized> {
    m: BTreeMap<u8, Box<dyn Fn(u8)>>,
    s: BTreeSet<u8>,
    n: BTreeSet<for<'a> fn([W<'a, u8>; 2])>,
    marker: ::core::marker::PhantomData<fn(&T, &r#type)>,
}
#[allow(rustdoc::all)]
impl<T: ?Sized, r#type: ?Sized> S<T, r#type> {
    /// Takes `m` out, leaving the default of its type.
    pub fn take_m(&mut self) -> BTreeMap<u8, Box<dyn Fn(u8)>>
    where
        BTreeMap<u8, Box<dyn Fn(u8)>>: ::vitrina::Mapping<Value = Box<dyn Fn(T)>>,
    {
        <BTreeMap<
            u8,
            Box<dyn Fn(u8)>,
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.m)
    }
    /// Inserts `value` under `key` in `m`, and returns the value it replaces, if any.
    pub fn insert_entry(
        &mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<u8, Box<dyn Fn(u8)>>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<u8, Box<dyn Fn(u8)>>>,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<u8, Box<dyn Fn(u8)>>>>
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<u8, Box<dyn Fn(u8)>>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, Box<dyn Fn(u8)>>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        BTreeMap<u8, Box<dyn Fn(u8)>>: ::vitrina::Mapping<Value = Box<dyn Fn(T)>>,
    {
        <BTreeMap<
            u8,
            Box<dyn Fn(u8)>,
        > as ::vitrina::Mapping>::insert(&mut self.m, __vitrina_key, __vitrina_value)
    }
    /// Takes `s` out, leaving the default of its type.
    pub fn take_s(&mut self) -> BTreeSet<u8> {
        <BTreeSet<u8> as ::vitrina::__private::TakeDefault>::take_default(&mut self.s)
    }
    /// Adds `member` to `s`, and returns whether it was not there.
    pub fn insert_member(
        &mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<u8>>,
    ) -> ::core::primitive::bool
    where
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<u8>>,
            (Self,),
        >: ::core::marker::Sized,
        BTreeSet<u8>: ::vitrina::Set<Member = r#type>,
    {
        <BTreeSet<u8> as ::vitrina::Set>::insert(&mut self.s, __vitrina_member)
    }
    /// Takes `n` out, leaving the default of its type.
    pub fn take_n(&mut self) -> BTreeSet<for<'a> fn([W<'a, u8>; 2])>
    where
        BTreeSet<
            for<'a> fn([W<'a, u8>; 2]),
        >: ::vitrina::Set<Member = for<'a> fn([W<'r#a, T>; 2])>,
    {
        <BTreeSet<
            for<'a> fn([W<'a, u8>; 2]),
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.n)
    }
    /// Adds `member` to `n`, and returns whether it was not there.
    pub fn insert_function(
        &mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<for<'a> fn([W<'a, u8>; 2])>>,
    ) -> ::core::primitive::bool
    where
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<for<'a> fn([W<'a, u8>; 2])>>,
            (Self,),
        >: ::core::marker::Sized,
        BTreeSet<
            for<'a> fn([W<'a, u8>; 2]),
        >: ::vitrina::Set<Member = for<'a> fn([W<'r#a, T>; 2])>,
    {
        <BTreeSet<
            for<'a> fn([W<'a, u8>; 2]),
        > as ::vitrina::Set>::insert(&mut self.n, __vitrina_member)
    }
}
