pub struct S<'a, 'b, M: ::vitrina::Mapping<Key = &'a str, Value = &'b str>> {
    map: M,
    set: BTreeSet<&'static str>,
    marker: ::core::marker::PhantomData<(&'a (), &'b ())>,
}
impl<'a, 'b, M: ::vitrina::Mapping<Key = &'a str, Value = &'b str>> S<'a, 'b, M> {
    /// Inserts `value` under `key` in `map`, and returns the value it replaces, if any.
    pub fn insert_entry(
        &mut self,
        __vitrina_key: ::vitrina::Key<M>,
        __vitrina_value: ::vitrina::Value<M>,
    ) -> ::core::option::Option<::vitrina::Value<M>>
    where
        M: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<M>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<::vitrina::Value<M>, Out = ::vitrina::Key<M>>,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::insert(&mut self.map, __vitrina_key, __vitrina_value)
    }
    /// Adds `member` to `set`, and returns whether it was not there.
    pub fn insert_member(
        &mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<&'static str>>,
    ) -> ::core::primitive::bool
    where
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<&'static str>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            &'a str,
            Out = ::vitrina::Member<BTreeSet<&'static str>>,
        >,
        str: 'a,
    {
        <BTreeSet<
            &'static str,
        > as ::vitrina::Set>::insert(&mut self.set, __vitrina_member)
    }
}
