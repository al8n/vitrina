pub struct S<K, T: ?Sized, const N: usize> {
    arrays: BTreeMap<[u8; N::SIZE], Callback>,
    copies: BTreeMap<K, Callback>,
    marker: ::core::marker::PhantomData<*const T>,
}
impl<K, T: ?Sized, const N: usize> S<K, T, { N }> {
    /// Inserts `value` under `key` in `arrays`, and returns the value it replaces, if any.
    pub fn insert_array(
        &mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<[u8; N::SIZE], Callback>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<[u8; N::SIZE], Callback>>,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<[u8; N::SIZE], Callback>>>
    where
        BTreeMap<[u8; N::SIZE], Callback>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<[u8; N::SIZE], Callback>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<[u8; N::SIZE], Callback>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        BTreeMap<[u8; N::SIZE], Callback>: ::vitrina::Mapping<Value = T>,
    {
        <BTreeMap<
            [u8; N::SIZE],
            Callback,
        > as ::vitrina::Mapping>::insert(
            &mut self.arrays,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Inserts `value` under `key` in `copies`, and returns the value it replaces, if any.
    pub fn insert_copy(
        &mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<K, Callback>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<K, Callback>>,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<K, Callback>>>
    where
        BTreeMap<K, Callback>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<K, Callback>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<K, Callback>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::Value<BTreeMap<K, Callback>>: ::core::marker::Copy,
    {
        <BTreeMap<
            K,
            Callback,
        > as ::vitrina::Mapping>::insert(
            &mut self.copies,
            __vitrina_key,
            __vitrina_value,
        )
    }
}
