pub struct S<T: ?Sized, M, B, N> {
    m: M,
    s: B,
    n: N,
    __phantom: ::core::marker::PhantomData<Box<T>>,
}
impl<T: ?Sized, M, B, N> S<T, M, B, N> {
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
    ) -> ::core::option::Option<&Box<[T]>>
    where
        M: ::vitrina::MapLookup<__VitrinaI, Value = Box<[T]>>,
        Box<[T]>: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::get(&self.m, __vitrina_key)
    }
    /// Returns the value under `key` in `m`, mutably, if any.
    pub fn get_entry_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut Box<[T]>>
    where
        M: ::vitrina::MapLookup<__VitrinaI, Value = Box<[T]>>,
        Box<[T]>: ::core::marker::Sized,
        T: ::core::marker::Sized,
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
        __vitrina_key: ::vitrina::Key<M>,
        __vitrina_value: Box<[T]>,
    ) -> ::core::option::Option<Box<[T]>>
    where
        M: ::vitrina::Mapping<Value = Box<[T]>>,
        ::vitrina::Key<M>: ::core::marker::Sized,
        Box<[T]>: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::insert(&mut self.m, __vitrina_key, __vitrina_value)
    }
    /// Inserts `value` under `key` in `m` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_entry(
        mut self,
        __vitrina_key: ::vitrina::Key<M>,
        __vitrina_value: Box<[T]>,
    ) -> Self
    where
        M: ::vitrina::Mapping<Value = Box<[T]>>,
        ::vitrina::Key<M>: ::core::marker::Sized,
        Box<[T]>: ::core::marker::Sized,
        T: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::insert(&mut self.m, __vitrina_key, __vitrina_value);
        self
    }
    /// Inserts every entry of `iter` into `m`.
    pub fn m_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (::vitrina::Key<M>, Box<[T]>),
        >,
    ) -> &mut Self
    where
        M: ::vitrina::Mapping<Value = Box<[T]>>,
        ::vitrina::Key<M>: ::core::marker::Sized,
        Box<[T]>: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::extend_from(&mut self.m, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `m`, and returns its value, if any.
    pub fn remove_entry<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<Box<[T]>>
    where
        M: ::vitrina::MapLookup<__VitrinaI, Value = Box<[T]>>,
        Box<[T]>: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.m, __vitrina_key)
    }
    /// Keeps only the entries of `m` for which `f` returns `true`.
    pub fn m_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<M>,
            &mut Box<[T]>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        M: ::vitrina::Mapping<Value = Box<[T]>>,
        ::vitrina::Key<M>: ::core::marker::Sized,
        Box<[T]>: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::retain(&mut self.m, __vitrina_f);
        self
    }
    /// Takes `s` out, leaving its default value.
    pub fn take_s(&mut self) -> B
    where
        B: ::core::default::Default,
    {
        ::core::mem::take(&mut self.s)
    }
    /// Returns the number of members of `s`.
    pub fn s_len(&self) -> ::core::primitive::usize
    where
        B: ::vitrina::Set,
    {
        <B as ::vitrina::Set>::len(&self.s)
    }
    /// Returns whether `s` has no member.
    pub fn s_is_empty(&self) -> ::core::primitive::bool
    where
        B: ::vitrina::Set,
    {
        <B as ::vitrina::Set>::is_empty(&self.s)
    }
    /// Returns whether `s` holds `member`.
    pub fn contains_tag<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::SetLookup<__VitrinaI>,
    {
        <B as ::vitrina::SetLookup<__VitrinaI>>::contains(&self.s, __vitrina_member)
    }
    /// Adds `member` to `s`, and returns whether it was not there.
    pub fn insert_tag(
        &mut self,
        __vitrina_member: fn([T; 2]) -> u8,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::Set<Member = fn([T; 2]) -> u8>,
        fn([T; 2]) -> u8: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::insert(&mut self.s, __vitrina_member)
    }
    /// Adds `member` to `s` and returns `self`.
    #[must_use]
    pub fn with_tag(mut self, __vitrina_member: fn([T; 2]) -> u8) -> Self
    where
        B: ::vitrina::Set<Member = fn([T; 2]) -> u8>,
        fn([T; 2]) -> u8: ::core::marker::Sized,
        T: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::insert(&mut self.s, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `s`.
    pub fn s_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = fn([T; 2]) -> u8>,
    ) -> &mut Self
    where
        B: ::vitrina::Set<Member = fn([T; 2]) -> u8>,
        fn([T; 2]) -> u8: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::extend_from(&mut self.s, __vitrina_iter);
        self
    }
    /// Removes `member` from `s`, and returns whether it was there.
    pub fn remove_tag<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::SetLookup<__VitrinaI>,
    {
        <B as ::vitrina::SetLookup<__VitrinaI>>::remove(&mut self.s, __vitrina_member)
    }
    /// Keeps only the members of `s` for which `f` returns `true`.
    pub fn s_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &fn([T; 2]) -> u8,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        B: ::vitrina::Set<Member = fn([T; 2]) -> u8>,
        fn([T; 2]) -> u8: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::retain(&mut self.s, __vitrina_f);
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
    ) -> ::core::option::Option<&for<'a> fn(&'a u8, [W<'a, T>; 2])>
    where
        N: ::vitrina::MapLookup<__VitrinaI, Value = for<'a> fn(&'a u8, [W<'a, T>; 2])>,
        (for<'a> fn(&'a u8, [W<'a, T>; 2])): ::core::marker::Sized,
    {
        <N as ::vitrina::MapLookup<__VitrinaI>>::get(&self.n, __vitrina_key)
    }
    /// Returns the value under `key` in `n`, mutably, if any.
    pub fn get_pair_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut for<'a> fn(&'a u8, [W<'a, T>; 2])>
    where
        N: ::vitrina::MapLookup<__VitrinaI, Value = for<'a> fn(&'a u8, [W<'a, T>; 2])>,
        (for<'a> fn(&'a u8, [W<'a, T>; 2])): ::core::marker::Sized,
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
        __vitrina_value: for<'a> fn(&'a u8, [W<'a, T>; 2]),
    ) -> ::core::option::Option<for<'a> fn(&'a u8, [W<'a, T>; 2])>
    where
        N: ::vitrina::Mapping<Value = for<'a> fn(&'a u8, [W<'a, T>; 2])>,
        ::vitrina::Key<N>: ::core::marker::Sized,
        (for<'a> fn(&'a u8, [W<'a, T>; 2])): ::core::marker::Sized,
    {
        <N as ::vitrina::Mapping>::insert(&mut self.n, __vitrina_key, __vitrina_value)
    }
    /// Inserts `value` under `key` in `n` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_pair(
        mut self,
        __vitrina_key: ::vitrina::Key<N>,
        __vitrina_value: for<'a> fn(&'a u8, [W<'a, T>; 2]),
    ) -> Self
    where
        N: ::vitrina::Mapping<Value = for<'a> fn(&'a u8, [W<'a, T>; 2])>,
        ::vitrina::Key<N>: ::core::marker::Sized,
        (for<'a> fn(&'a u8, [W<'a, T>; 2])): ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <N as ::vitrina::Mapping>::insert(&mut self.n, __vitrina_key, __vitrina_value);
        self
    }
    /// Inserts every entry of `iter` into `n`.
    pub fn n_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (::vitrina::Key<N>, for<'a> fn(&'a u8, [W<'a, T>; 2])),
        >,
    ) -> &mut Self
    where
        N: ::vitrina::Mapping<Value = for<'a> fn(&'a u8, [W<'a, T>; 2])>,
        ::vitrina::Key<N>: ::core::marker::Sized,
        (for<'a> fn(&'a u8, [W<'a, T>; 2])): ::core::marker::Sized,
    {
        <N as ::vitrina::Mapping>::extend_from(&mut self.n, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `n`, and returns its value, if any.
    pub fn remove_pair<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<for<'a> fn(&'a u8, [W<'a, T>; 2])>
    where
        N: ::vitrina::MapLookup<__VitrinaI, Value = for<'a> fn(&'a u8, [W<'a, T>; 2])>,
        (for<'a> fn(&'a u8, [W<'a, T>; 2])): ::core::marker::Sized,
    {
        <N as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.n, __vitrina_key)
    }
    /// Keeps only the entries of `n` for which `f` returns `true`.
    pub fn n_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<N>,
            &mut for<'a> fn(&'a u8, [W<'a, T>; 2]),
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        N: ::vitrina::Mapping<Value = for<'a> fn(&'a u8, [W<'a, T>; 2])>,
        ::vitrina::Key<N>: ::core::marker::Sized,
        (for<'a> fn(&'a u8, [W<'a, T>; 2])): ::core::marker::Sized,
    {
        <N as ::vitrina::Mapping>::retain(&mut self.n, __vitrina_f);
        self
    }
}
