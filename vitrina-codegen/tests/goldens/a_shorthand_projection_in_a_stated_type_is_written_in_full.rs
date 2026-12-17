pub struct S<M, N> {
    m: M,
    n: N,
}
impl<M, N> S<M, N> {
    /// Takes `m` out, leaving its default value.
    pub fn take_m(&mut self) -> M
    where
        M: ::core::default::Default,
    {
        ::core::mem::take(&mut self.m)
    }
    /// Returns the number of entries in `m`.
    pub fn m_len(&self) -> ::core::primitive::usize
    where
        M: ::vitrina::Mapping,
    {
        <M as ::vitrina::Mapping>::len(&self.m)
    }
    /// Returns whether `m` has no entry.
    pub fn m_is_empty(&self) -> ::core::primitive::bool
    where
        M: ::vitrina::Mapping,
    {
        <M as ::vitrina::Mapping>::is_empty(&self.m)
    }
    /// Returns the value under `key` in `m`, if any.
    pub fn get_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&::vitrina::Value<M>>
    where
        M: ::vitrina::MapLookup<__VitrinaI>,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::get(&self.m, __vitrina_key)
    }
    /// Returns the value under `key` in `m`, mutably, if any.
    pub fn get_entry_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut ::vitrina::Value<M>>
    where
        M: ::vitrina::MapLookup<__VitrinaI>,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.m, __vitrina_key)
    }
    /// Returns whether `m` has an entry under `key`.
    pub fn contains_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        M: ::vitrina::MapLookup<__VitrinaI>,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::contains_key(&self.m, __vitrina_key)
    }
    /// Inserts `value` under `key` in `m`, and returns the value it replaces, if any.
    pub fn insert_entry(
        &mut self,
        __vitrina_key: M::Value,
        __vitrina_value: ::vitrina::Value<M>,
    ) -> ::core::option::Option<::vitrina::Value<M>>
    where
        M: ::vitrina::Mapping<Key = <M as ::vitrina::Mapping>::Value>,
        M::Value: ::core::marker::Sized,
        ::vitrina::Value<M>: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::insert(&mut self.m, __vitrina_key, __vitrina_value)
    }
    /// Inserts `value` under `key` in `m` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_entry(
        mut self,
        __vitrina_key: M::Value,
        __vitrina_value: ::vitrina::Value<M>,
    ) -> Self
    where
        M: ::vitrina::Mapping<Key = <M as ::vitrina::Mapping>::Value>,
        M::Value: ::core::marker::Sized,
        ::vitrina::Value<M>: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::insert(&mut self.m, __vitrina_key, __vitrina_value);
        self
    }
    /// Inserts every entry of `iter` into `m`.
    pub fn m_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (M::Value, ::vitrina::Value<M>),
        >,
    ) -> &mut Self
    where
        M: ::vitrina::Mapping<Key = <M as ::vitrina::Mapping>::Value>,
        M::Value: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::extend_from(&mut self.m, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `m`, and returns its value, if any.
    pub fn remove_entry<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<M>>
    where
        M: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::Value<M>: ::core::marker::Sized,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.m, __vitrina_key)
    }
    /// Keeps only the entries of `m` for which `f` returns `true`.
    pub fn m_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &M::Value,
            &mut ::vitrina::Value<M>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        M: ::vitrina::Mapping<Key = <M as ::vitrina::Mapping>::Value>,
    {
        <M as ::vitrina::Mapping>::retain(&mut self.m, __vitrina_f);
        self
    }
    /// Takes `n` out, leaving its default value.
    pub fn take_n(&mut self) -> N
    where
        N: ::core::default::Default,
    {
        ::core::mem::take(&mut self.n)
    }
    /// Returns the number of entries in `n`.
    pub fn n_len(&self) -> ::core::primitive::usize
    where
        N: ::vitrina::Mapping,
    {
        <N as ::vitrina::Mapping>::len(&self.n)
    }
    /// Returns whether `n` has no entry.
    pub fn n_is_empty(&self) -> ::core::primitive::bool
    where
        N: ::vitrina::Mapping,
    {
        <N as ::vitrina::Mapping>::is_empty(&self.n)
    }
    /// Returns the value under `key` in `n`, if any.
    pub fn get_pair<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&Option<N::Key>>
    where
        N: ::vitrina::MapLookup<
            __VitrinaI,
            Value = Option<<N as ::vitrina::Mapping>::Key>,
        >,
    {
        <N as ::vitrina::MapLookup<__VitrinaI>>::get(&self.n, __vitrina_key)
    }
    /// Returns the value under `key` in `n`, mutably, if any.
    pub fn get_pair_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut Option<N::Key>>
    where
        N: ::vitrina::MapLookup<
            __VitrinaI,
            Value = Option<<N as ::vitrina::Mapping>::Key>,
        >,
    {
        <N as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.n, __vitrina_key)
    }
    /// Returns whether `n` has an entry under `key`.
    pub fn contains_pair<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        N: ::vitrina::MapLookup<__VitrinaI>,
    {
        <N as ::vitrina::MapLookup<__VitrinaI>>::contains_key(&self.n, __vitrina_key)
    }
    /// Inserts `value` under `key` in `n`, and returns the value it replaces, if any.
    pub fn insert_pair(
        &mut self,
        __vitrina_key: ::vitrina::Key<N>,
        __vitrina_value: Option<N::Key>,
    ) -> ::core::option::Option<Option<N::Key>>
    where
        N: ::vitrina::Mapping<Value = Option<<N as ::vitrina::Mapping>::Key>>,
        ::vitrina::Key<N>: ::core::marker::Sized,
    {
        <N as ::vitrina::Mapping>::insert(&mut self.n, __vitrina_key, __vitrina_value)
    }
    /// Inserts `value` under `key` in `n` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_pair(
        mut self,
        __vitrina_key: ::vitrina::Key<N>,
        __vitrina_value: Option<N::Key>,
    ) -> Self
    where
        N: ::vitrina::Mapping<Value = Option<<N as ::vitrina::Mapping>::Key>>,
        ::vitrina::Key<N>: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <N as ::vitrina::Mapping>::insert(&mut self.n, __vitrina_key, __vitrina_value);
        self
    }
    /// Inserts every entry of `iter` into `n`.
    pub fn n_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (::vitrina::Key<N>, Option<N::Key>),
        >,
    ) -> &mut Self
    where
        N: ::vitrina::Mapping<Value = Option<<N as ::vitrina::Mapping>::Key>>,
        ::vitrina::Key<N>: ::core::marker::Sized,
    {
        <N as ::vitrina::Mapping>::extend_from(&mut self.n, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `n`, and returns its value, if any.
    pub fn remove_pair<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<Option<N::Key>>
    where
        N: ::vitrina::MapLookup<
            __VitrinaI,
            Value = Option<<N as ::vitrina::Mapping>::Key>,
        >,
    {
        <N as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.n, __vitrina_key)
    }
    /// Keeps only the entries of `n` for which `f` returns `true`.
    pub fn n_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<N>,
            &mut Option<N::Key>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        N: ::vitrina::Mapping<Value = Option<<N as ::vitrina::Mapping>::Key>>,
    {
        <N as ::vitrina::Mapping>::retain(&mut self.n, __vitrina_f);
        self
    }
}
