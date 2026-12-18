pub struct S<K, V> {
    m: HashMap<K, V>,
    s: BTreeSet<K>,
}
impl<K, V> S<K, V> {
    /// Clears `m`.
    pub fn clear_m(&mut self) -> &mut Self
    where
        HashMap<K, V>: ::vitrina::Mapping,
    {
        <HashMap<K, V> as ::vitrina::Mapping>::clear(&mut self.m);
        self
    }
    /// Clears `m` and returns `self`.
    #[must_use]
    pub fn without_m(mut self) -> Self
    where
        HashMap<K, V>: ::vitrina::Mapping,
        Self: ::core::marker::Sized,
    {
        <HashMap<K, V> as ::vitrina::Mapping>::clear(&mut self.m);
        self
    }
    /// Takes `m` out, leaving its default value.
    pub fn take_m(&mut self) -> HashMap<K, V>
    where
        HashMap<K, V>: ::vitrina::__private::TakeDefault,
    {
        <HashMap<K, V> as ::vitrina::__private::TakeDefault>::take_default(&mut self.m)
    }
    /// Returns the number of entries in `m`.
    pub fn m_len(&self) -> ::core::primitive::usize
    where
        HashMap<K, V>: ::vitrina::Mapping,
    {
        <HashMap<K, V> as ::vitrina::Mapping>::len(&self.m)
    }
    /// Returns whether `m` has no entry.
    pub fn m_is_empty(&self) -> ::core::primitive::bool
    where
        HashMap<K, V>: ::vitrina::Mapping,
    {
        <HashMap<K, V> as ::vitrina::Mapping>::is_empty(&self.m)
    }
    /// Returns the value under `key` in `m`, if any.
    pub fn get_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&::vitrina::Value<HashMap<K, V>>>
    where
        HashMap<K, V>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<K, V>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<V, Out = ::vitrina::Value<HashMap<K, V>>>,
    {
        <HashMap<K, V> as ::vitrina::MapLookup<__VitrinaI>>::get(&self.m, __vitrina_key)
    }
    /// Returns the value under `key` in `m`, mutably, if any.
    pub fn get_entry_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut ::vitrina::Value<HashMap<K, V>>>
    where
        HashMap<K, V>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<K, V>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<V, Out = ::vitrina::Value<HashMap<K, V>>>,
    {
        <HashMap<
            K,
            V,
        > as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.m, __vitrina_key)
    }
    /// Returns whether `m` has an entry under `key`.
    pub fn contains_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        HashMap<K, V>: ::vitrina::MapLookup<__VitrinaI>,
    {
        <HashMap<
            K,
            V,
        > as ::vitrina::MapLookup<__VitrinaI>>::contains_key(&self.m, __vitrina_key)
    }
    /// Inserts `value` under `key` in `m`, and returns the value it replaces, if any.
    pub fn insert_entry(
        &mut self,
        __vitrina_key: ::vitrina::Key<HashMap<K, V>>,
        __vitrina_value: ::vitrina::Value<HashMap<K, V>>,
    ) -> ::core::option::Option<::vitrina::Value<HashMap<K, V>>>
    where
        HashMap<K, V>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<HashMap<K, V>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<K, Out = ::vitrina::Key<HashMap<K, V>>>,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<K, V>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<V, Out = ::vitrina::Value<HashMap<K, V>>>,
    {
        <HashMap<
            K,
            V,
        > as ::vitrina::Mapping>::insert(&mut self.m, __vitrina_key, __vitrina_value)
    }
    /// Inserts `value` under `key` in `m` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_entry(
        mut self,
        __vitrina_key: ::vitrina::Key<HashMap<K, V>>,
        __vitrina_value: ::vitrina::Value<HashMap<K, V>>,
    ) -> Self
    where
        HashMap<K, V>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<HashMap<K, V>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<K, Out = ::vitrina::Key<HashMap<K, V>>>,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<K, V>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<V, Out = ::vitrina::Value<HashMap<K, V>>>,
        Self: ::core::marker::Sized,
    {
        <HashMap<
            K,
            V,
        > as ::vitrina::Mapping>::insert(&mut self.m, __vitrina_key, __vitrina_value);
        self
    }
    /// Inserts every entry of `iter` into `m`.
    pub fn m_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (::vitrina::Key<HashMap<K, V>>, ::vitrina::Value<HashMap<K, V>>),
        >,
    ) -> &mut Self
    where
        HashMap<K, V>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<HashMap<K, V>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<K, Out = ::vitrina::Key<HashMap<K, V>>>,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<K, V>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<V, Out = ::vitrina::Value<HashMap<K, V>>>,
    {
        <HashMap<K, V> as ::vitrina::Mapping>::extend_from(&mut self.m, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `m`, and returns its value, if any.
    pub fn remove_entry<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<HashMap<K, V>>>
    where
        HashMap<K, V>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<K, V>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<V, Out = ::vitrina::Value<HashMap<K, V>>>,
    {
        <HashMap<
            K,
            V,
        > as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.m, __vitrina_key)
    }
    /// Keeps only the entries of `m` for which `f` returns `true`.
    pub fn m_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<HashMap<K, V>>,
            &mut ::vitrina::Value<HashMap<K, V>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        HashMap<K, V>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<HashMap<K, V>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<K, Out = ::vitrina::Key<HashMap<K, V>>>,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<K, V>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<V, Out = ::vitrina::Value<HashMap<K, V>>>,
    {
        <HashMap<K, V> as ::vitrina::Mapping>::retain(&mut self.m, __vitrina_f);
        self
    }
    /// Clears `s`.
    pub fn clear_s(&mut self) -> &mut Self
    where
        BTreeSet<K>: ::vitrina::Set,
    {
        <BTreeSet<K> as ::vitrina::Set>::clear(&mut self.s);
        self
    }
    /// Clears `s` and returns `self`.
    #[must_use]
    pub fn without_s(mut self) -> Self
    where
        BTreeSet<K>: ::vitrina::Set,
        Self: ::core::marker::Sized,
    {
        <BTreeSet<K> as ::vitrina::Set>::clear(&mut self.s);
        self
    }
    /// Takes `s` out, leaving its default value.
    pub fn take_s(&mut self) -> BTreeSet<K>
    where
        BTreeSet<K>: ::vitrina::__private::TakeDefault,
    {
        <BTreeSet<K> as ::vitrina::__private::TakeDefault>::take_default(&mut self.s)
    }
    /// Returns the number of members of `s`.
    pub fn s_len(&self) -> ::core::primitive::usize
    where
        BTreeSet<K>: ::vitrina::Set,
    {
        <BTreeSet<K> as ::vitrina::Set>::len(&self.s)
    }
    /// Returns whether `s` has no member.
    pub fn s_is_empty(&self) -> ::core::primitive::bool
    where
        BTreeSet<K>: ::vitrina::Set,
    {
        <BTreeSet<K> as ::vitrina::Set>::is_empty(&self.s)
    }
    /// Returns whether `s` holds `member`.
    pub fn contains_member<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeSet<K>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <BTreeSet<
            K,
        > as ::vitrina::SetLookup<__VitrinaI>>::contains(&self.s, __vitrina_member)
    }
    /// Adds `member` to `s`, and returns whether it was not there.
    pub fn insert_member(
        &mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<K>>,
    ) -> ::core::primitive::bool
    where
        BTreeSet<K>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<K>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<K, Out = ::vitrina::Member<BTreeSet<K>>>,
    {
        <BTreeSet<K> as ::vitrina::Set>::insert(&mut self.s, __vitrina_member)
    }
    /// Adds `member` to `s` and returns `self`.
    #[must_use]
    pub fn with_member(
        mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<K>>,
    ) -> Self
    where
        BTreeSet<K>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<K>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<K, Out = ::vitrina::Member<BTreeSet<K>>>,
        Self: ::core::marker::Sized,
    {
        <BTreeSet<K> as ::vitrina::Set>::insert(&mut self.s, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `s`.
    pub fn s_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = ::vitrina::Member<BTreeSet<K>>,
        >,
    ) -> &mut Self
    where
        BTreeSet<K>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<K>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<K, Out = ::vitrina::Member<BTreeSet<K>>>,
    {
        <BTreeSet<K> as ::vitrina::Set>::extend_from(&mut self.s, __vitrina_iter);
        self
    }
    /// Removes `member` from `s`, and returns whether it was there.
    pub fn remove_member<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeSet<K>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <BTreeSet<
            K,
        > as ::vitrina::SetLookup<__VitrinaI>>::remove(&mut self.s, __vitrina_member)
    }
    /// Keeps only the members of `s` for which `f` returns `true`.
    pub fn s_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<BTreeSet<K>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        BTreeSet<K>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<K>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<K, Out = ::vitrina::Member<BTreeSet<K>>>,
    {
        <BTreeSet<K> as ::vitrina::Set>::retain(&mut self.s, __vitrina_f);
        self
    }
}
