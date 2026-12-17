pub struct S<T: ?Sized, M, B> {
    m: M,
    s: B,
    __phantom: ::core::marker::PhantomData<Box<T>>,
}
impl<T: ?Sized, M, B> S<T, M, B> {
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
    ) -> ::core::option::Option<&[T; 2]>
    where
        M: ::vitrina::MapLookup<__VitrinaI, Value = [T; 2]>,
        [T; 2]: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::get(&self.m, __vitrina_key)
    }
    /// Returns the value under `key` in `m`, mutably, if any.
    pub fn get_entry_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut [T; 2]>
    where
        M: ::vitrina::MapLookup<__VitrinaI, Value = [T; 2]>,
        [T; 2]: ::core::marker::Sized,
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
        __vitrina_value: [T; 2],
    ) -> ::core::option::Option<[T; 2]>
    where
        M: ::vitrina::Mapping<Value = [T; 2]>,
        ::vitrina::Key<M>: ::core::marker::Sized,
        [T; 2]: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::insert(&mut self.m, __vitrina_key, __vitrina_value)
    }
    /// Inserts `value` under `key` in `m` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_entry(
        mut self,
        __vitrina_key: ::vitrina::Key<M>,
        __vitrina_value: [T; 2],
    ) -> Self
    where
        M: ::vitrina::Mapping<Value = [T; 2]>,
        ::vitrina::Key<M>: ::core::marker::Sized,
        [T; 2]: ::core::marker::Sized,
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
            Item = (::vitrina::Key<M>, [T; 2]),
        >,
    ) -> &mut Self
    where
        M: ::vitrina::Mapping<Value = [T; 2]>,
        ::vitrina::Key<M>: ::core::marker::Sized,
        [T; 2]: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::extend_from(&mut self.m, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `m`, and returns its value, if any.
    pub fn remove_entry<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<[T; 2]>
    where
        M: ::vitrina::MapLookup<__VitrinaI, Value = [T; 2]>,
        [T; 2]: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.m, __vitrina_key)
    }
    /// Keeps only the entries of `m` for which `f` returns `true`.
    pub fn m_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<M>,
            &mut [T; 2],
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        M: ::vitrina::Mapping<Value = [T; 2]>,
        ::vitrina::Key<M>: ::core::marker::Sized,
        [T; 2]: ::core::marker::Sized,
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
    pub fn insert_tag(&mut self, __vitrina_member: [T; 2]) -> ::core::primitive::bool
    where
        B: ::vitrina::Set<Member = [T; 2]>,
        [T; 2]: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::insert(&mut self.s, __vitrina_member)
    }
    /// Adds `member` to `s` and returns `self`.
    #[must_use]
    pub fn with_tag(mut self, __vitrina_member: [T; 2]) -> Self
    where
        B: ::vitrina::Set<Member = [T; 2]>,
        [T; 2]: ::core::marker::Sized,
        T: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::insert(&mut self.s, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `s`.
    pub fn s_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = [T; 2]>,
    ) -> &mut Self
    where
        B: ::vitrina::Set<Member = [T; 2]>,
        [T; 2]: ::core::marker::Sized,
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
        __vitrina_f: impl ::core::ops::FnMut(&[T; 2]) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        B: ::vitrina::Set<Member = [T; 2]>,
        [T; 2]: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::retain(&mut self.s, __vitrina_f);
        self
    }
}
