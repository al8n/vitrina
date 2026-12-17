pub struct S<K: ::vitrina::Nullness<Scope>, V> {
    m: HashMap<K::NonNull, V>,
    s: BTreeSet<K::NonNull>,
    __phantom: ::core::marker::PhantomData<fn() -> (K, V, K::NonNull)>,
}
impl<K: ::vitrina::Nullness<Scope>, V> S<K, V> {
    /// Takes `m` out, leaving its default value.
    pub fn take_m(&mut self) -> HashMap<K::NonNull, V>
    where
        HashMap<K::NonNull, V>: ::core::default::Default,
    {
        ::core::mem::take(&mut self.m)
    }
    /// Returns the number of entries in `m`.
    pub fn m_len(&self) -> ::core::primitive::usize
    where
        HashMap<K::NonNull, V>: ::vitrina::Mapping,
    {
        <HashMap<K::NonNull, V> as ::vitrina::Mapping>::len(&self.m)
    }
    /// Returns whether `m` has no entry.
    pub fn m_is_empty(&self) -> ::core::primitive::bool
    where
        HashMap<K::NonNull, V>: ::vitrina::Mapping,
    {
        <HashMap<K::NonNull, V> as ::vitrina::Mapping>::is_empty(&self.m)
    }
    /// Returns the value under `key` in `m`, if any.
    pub fn get_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&V>
    where
        HashMap<K::NonNull, V>: ::vitrina::MapLookup<__VitrinaI, Value = V>,
        V: ::core::marker::Sized,
    {
        <HashMap<
            K::NonNull,
            V,
        > as ::vitrina::MapLookup<__VitrinaI>>::get(&self.m, __vitrina_key)
    }
    /// Returns the value under `key` in `m`, mutably, if any.
    pub fn get_entry_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut V>
    where
        HashMap<K::NonNull, V>: ::vitrina::MapLookup<__VitrinaI, Value = V>,
        V: ::core::marker::Sized,
    {
        <HashMap<
            K::NonNull,
            V,
        > as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.m, __vitrina_key)
    }
    /// Returns whether `m` has an entry under `key`.
    pub fn contains_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        HashMap<K::NonNull, V>: ::vitrina::MapLookup<__VitrinaI>,
    {
        <HashMap<
            K::NonNull,
            V,
        > as ::vitrina::MapLookup<__VitrinaI>>::contains_key(&self.m, __vitrina_key)
    }
    /// Inserts `value` under `key` in `m`, and returns the value it replaces, if any.
    pub fn insert_entry(
        &mut self,
        __vitrina_key: K::NonNull,
        __vitrina_value: V,
    ) -> ::core::option::Option<V>
    where
        HashMap<K::NonNull, V>: ::vitrina::Mapping<Key = K::NonNull, Value = V>,
        K::NonNull: ::core::marker::Sized,
        V: ::core::marker::Sized,
    {
        <HashMap<
            K::NonNull,
            V,
        > as ::vitrina::Mapping>::insert(&mut self.m, __vitrina_key, __vitrina_value)
    }
    /// Inserts `value` under `key` in `m` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_entry(mut self, __vitrina_key: K::NonNull, __vitrina_value: V) -> Self
    where
        HashMap<K::NonNull, V>: ::vitrina::Mapping<Key = K::NonNull, Value = V>,
        K::NonNull: ::core::marker::Sized,
        V: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <HashMap<
            K::NonNull,
            V,
        > as ::vitrina::Mapping>::insert(&mut self.m, __vitrina_key, __vitrina_value);
        self
    }
    /// Inserts every entry of `iter` into `m`.
    pub fn m_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = (K::NonNull, V)>,
    ) -> &mut Self
    where
        HashMap<K::NonNull, V>: ::vitrina::Mapping<Key = K::NonNull, Value = V>,
        K::NonNull: ::core::marker::Sized,
        V: ::core::marker::Sized,
    {
        <HashMap<
            K::NonNull,
            V,
        > as ::vitrina::Mapping>::extend_from(&mut self.m, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `m`, and returns its value, if any.
    pub fn remove_entry<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<V>
    where
        HashMap<K::NonNull, V>: ::vitrina::MapLookup<__VitrinaI, Value = V>,
        V: ::core::marker::Sized,
    {
        <HashMap<
            K::NonNull,
            V,
        > as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.m, __vitrina_key)
    }
    /// Keeps only the entries of `m` for which `f` returns `true`.
    pub fn m_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &K::NonNull,
            &mut V,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        HashMap<K::NonNull, V>: ::vitrina::Mapping<Key = K::NonNull, Value = V>,
        K::NonNull: ::core::marker::Sized,
        V: ::core::marker::Sized,
    {
        <HashMap<K::NonNull, V> as ::vitrina::Mapping>::retain(&mut self.m, __vitrina_f);
        self
    }
    /// Takes `s` out, leaving its default value.
    pub fn take_s(&mut self) -> BTreeSet<K::NonNull>
    where
        BTreeSet<K::NonNull>: ::core::default::Default,
    {
        ::core::mem::take(&mut self.s)
    }
    /// Returns the number of members of `s`.
    pub fn s_len(&self) -> ::core::primitive::usize
    where
        BTreeSet<K::NonNull>: ::vitrina::Set,
    {
        <BTreeSet<K::NonNull> as ::vitrina::Set>::len(&self.s)
    }
    /// Returns whether `s` has no member.
    pub fn s_is_empty(&self) -> ::core::primitive::bool
    where
        BTreeSet<K::NonNull>: ::vitrina::Set,
    {
        <BTreeSet<K::NonNull> as ::vitrina::Set>::is_empty(&self.s)
    }
    /// Returns whether `s` holds `member`.
    pub fn contains_member<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeSet<K::NonNull>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <BTreeSet<
            K::NonNull,
        > as ::vitrina::SetLookup<__VitrinaI>>::contains(&self.s, __vitrina_member)
    }
    /// Adds `member` to `s`, and returns whether it was not there.
    pub fn insert_member(
        &mut self,
        __vitrina_member: K::NonNull,
    ) -> ::core::primitive::bool
    where
        BTreeSet<K::NonNull>: ::vitrina::Set<Member = K::NonNull>,
        K::NonNull: ::core::marker::Sized,
    {
        <BTreeSet<K::NonNull> as ::vitrina::Set>::insert(&mut self.s, __vitrina_member)
    }
    /// Adds `member` to `s` and returns `self`.
    #[must_use]
    pub fn with_member(mut self, __vitrina_member: K::NonNull) -> Self
    where
        BTreeSet<K::NonNull>: ::vitrina::Set<Member = K::NonNull>,
        K::NonNull: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <BTreeSet<K::NonNull> as ::vitrina::Set>::insert(&mut self.s, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `s`.
    pub fn s_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = K::NonNull>,
    ) -> &mut Self
    where
        BTreeSet<K::NonNull>: ::vitrina::Set<Member = K::NonNull>,
        K::NonNull: ::core::marker::Sized,
    {
        <BTreeSet<
            K::NonNull,
        > as ::vitrina::Set>::extend_from(&mut self.s, __vitrina_iter);
        self
    }
    /// Removes `member` from `s`, and returns whether it was there.
    pub fn remove_member<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeSet<K::NonNull>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <BTreeSet<
            K::NonNull,
        > as ::vitrina::SetLookup<__VitrinaI>>::remove(&mut self.s, __vitrina_member)
    }
    /// Keeps only the members of `s` for which `f` returns `true`.
    pub fn s_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(&K::NonNull) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        BTreeSet<K::NonNull>: ::vitrina::Set<Member = K::NonNull>,
        K::NonNull: ::core::marker::Sized,
    {
        <BTreeSet<K::NonNull> as ::vitrina::Set>::retain(&mut self.s, __vitrina_f);
        self
    }
}
