pub struct S<T: ?Sized> {
    closed: BTreeMap<u8, Closed>,
    marker: ::core::marker::PhantomData<*const T>,
}
impl<T: ?Sized> S<T> {
    /// Clears `closed`.
    pub fn clear_closed(&mut self) -> &mut Self
    where
        BTreeMap<u8, Closed>: ::vitrina::Mapping<Value = fn(&T)>,
    {
        <BTreeMap<u8, Closed> as ::vitrina::Mapping>::clear(&mut self.closed);
        self
    }
    /// Clears `closed` and returns `self`.
    #[must_use]
    pub fn without_closed(mut self) -> Self
    where
        Self: ::core::marker::Sized,
        BTreeMap<u8, Closed>: ::vitrina::Mapping<Value = fn(&T)>,
    {
        <BTreeMap<u8, Closed> as ::vitrina::Mapping>::clear(&mut self.closed);
        self
    }
    /// Takes `closed` out, leaving its default value.
    pub fn take_closed(&mut self) -> BTreeMap<u8, Closed>
    where
        BTreeMap<u8, Closed>: ::vitrina::Mapping<Value = fn(&T)>,
    {
        <BTreeMap<
            u8,
            Closed,
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.closed)
    }
    /// Returns the number of entries in `closed`.
    pub fn closed_len(&self) -> ::core::primitive::usize
    where
        BTreeMap<u8, Closed>: ::vitrina::Mapping<Value = fn(&T)>,
    {
        <BTreeMap<u8, Closed> as ::vitrina::Mapping>::len(&self.closed)
    }
    /// Returns whether `closed` has no entry.
    pub fn closed_is_empty(&self) -> ::core::primitive::bool
    where
        BTreeMap<u8, Closed>: ::vitrina::Mapping<Value = fn(&T)>,
    {
        <BTreeMap<u8, Closed> as ::vitrina::Mapping>::is_empty(&self.closed)
    }
    /// Returns the value under `key` in `closed`, if any.
    pub fn get_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&::vitrina::Value<BTreeMap<u8, Closed>>>
    where
        BTreeMap<u8, Closed>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, Closed>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        BTreeMap<u8, Closed>: ::vitrina::Mapping<Value = fn(&T)>,
    {
        <BTreeMap<
            u8,
            Closed,
        > as ::vitrina::MapLookup<__VitrinaI>>::get(&self.closed, __vitrina_key)
    }
    /// Returns the value under `key` in `closed`, mutably, if any.
    pub fn get_entry_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut ::vitrina::Value<BTreeMap<u8, Closed>>>
    where
        BTreeMap<u8, Closed>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, Closed>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        BTreeMap<u8, Closed>: ::vitrina::Mapping<Value = fn(&T)>,
    {
        <BTreeMap<
            u8,
            Closed,
        > as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.closed, __vitrina_key)
    }
    /// Returns whether `closed` has an entry under `key`.
    pub fn contains_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeMap<u8, Closed>: ::vitrina::MapLookup<__VitrinaI>,
        BTreeMap<u8, Closed>: ::vitrina::Mapping<Value = fn(&T)>,
    {
        <BTreeMap<
            u8,
            Closed,
        > as ::vitrina::MapLookup<__VitrinaI>>::contains_key(&self.closed, __vitrina_key)
    }
    /// Inserts `value` under `key` in `closed`, and returns the value it replaces, if any.
    pub fn insert_entry(
        &mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<u8, Closed>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<u8, Closed>>,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<u8, Closed>>>
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<u8, Closed>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, Closed>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        BTreeMap<u8, Closed>: ::vitrina::Mapping<Value = fn(&T)>,
    {
        <BTreeMap<
            u8,
            Closed,
        > as ::vitrina::Mapping>::insert(
            &mut self.closed,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Inserts `value` under `key` in `closed` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_entry(
        mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<u8, Closed>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<u8, Closed>>,
    ) -> Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<u8, Closed>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, Closed>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        Self: ::core::marker::Sized,
        BTreeMap<u8, Closed>: ::vitrina::Mapping<Value = fn(&T)>,
    {
        <BTreeMap<
            u8,
            Closed,
        > as ::vitrina::Mapping>::insert(
            &mut self.closed,
            __vitrina_key,
            __vitrina_value,
        );
        self
    }
    /// Inserts every entry of `iter` into `closed`.
    pub fn closed_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (
                ::vitrina::Key<BTreeMap<u8, Closed>>,
                ::vitrina::Value<BTreeMap<u8, Closed>>,
            ),
        >,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<u8, Closed>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, Closed>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        BTreeMap<u8, Closed>: ::vitrina::Mapping<Value = fn(&T)>,
    {
        <BTreeMap<
            u8,
            Closed,
        > as ::vitrina::Mapping>::extend_from(&mut self.closed, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `closed`, and returns its value, if any.
    pub fn remove_entry<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<u8, Closed>>>
    where
        BTreeMap<u8, Closed>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, Closed>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        BTreeMap<u8, Closed>: ::vitrina::Mapping<Value = fn(&T)>,
    {
        <BTreeMap<
            u8,
            Closed,
        > as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.closed, __vitrina_key)
    }
    /// Keeps only the entries of `closed` for which `f` returns `true`.
    pub fn closed_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<BTreeMap<u8, Closed>>,
            &mut ::vitrina::Value<BTreeMap<u8, Closed>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<u8, Closed>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, Closed>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        BTreeMap<u8, Closed>: ::vitrina::Mapping<Value = fn(&T)>,
    {
        <BTreeMap<
            u8,
            Closed,
        > as ::vitrina::Mapping>::retain(&mut self.closed, __vitrina_f);
        self
    }
}
