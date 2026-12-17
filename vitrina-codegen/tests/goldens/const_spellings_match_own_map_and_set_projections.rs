pub struct S<T: ?Sized> {
    s: BTreeSet<[u8; r#N]>,
    m: BTreeMap<u8, Tag<{ (2) }>>,
    marker: ::core::marker::PhantomData<fn(&T)>,
}
impl<T: ?Sized> S<T> {
    /// Adds `member` to `s`, and returns whether it was not there.
    pub fn insert_member(
        &mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<[u8; r#N]>>,
    ) -> ::core::primitive::bool
    where
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<[u8; r#N]>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            ::vitrina::Member<BTreeSet<[u8; N]>>,
            Out = ::vitrina::Member<BTreeSet<[u8; r#N]>>,
        >,
        u8: ::core::marker::Sized,
    {
        <BTreeSet<[u8; r#N]> as ::vitrina::Set>::insert(&mut self.s, __vitrina_member)
    }
    /// Inserts `value` under `key` in `m`, and returns the value it replaces, if any.
    pub fn insert_entry(
        &mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<u8, Tag<{ (2) }>>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<u8, Tag<{ (2) }>>>,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<u8, Tag<{ (2) }>>>>
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<u8, Tag<{ (2) }>>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, Tag<{ (2) }>>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            ::vitrina::Value<BTreeMap<u8, Tag<2>>>,
            Out = ::vitrina::Value<BTreeMap<u8, Tag<{ (2) }>>>,
        >,
        BTreeMap<u8, Tag<2>>: ::vitrina::Mapping<Value = T>,
    {
        <BTreeMap<
            u8,
            Tag<{ (2) }>,
        > as ::vitrina::Mapping>::insert(&mut self.m, __vitrina_key, __vitrina_value)
    }
}
