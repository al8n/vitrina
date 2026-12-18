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
        M: ::vitrina::__private::TakeDefault,
    {
        <M as ::vitrina::__private::TakeDefault>::take_default(&mut self.m)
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
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<Box<[T]>, Out = ::vitrina::Value<M>>,
        T: ::core::marker::Sized,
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
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<Box<[T]>, Out = ::vitrina::Value<M>>,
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
        __vitrina_value: ::vitrina::Value<M>,
    ) -> ::core::option::Option<::vitrina::Value<M>>
    where
        M: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<M>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<Box<[T]>, Out = ::vitrina::Value<M>>,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::insert(&mut self.m, __vitrina_key, __vitrina_value)
    }
    /// Inserts `value` under `key` in `m` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_entry(
        mut self,
        __vitrina_key: ::vitrina::Key<M>,
        __vitrina_value: ::vitrina::Value<M>,
    ) -> Self
    where
        M: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<M>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<Box<[T]>, Out = ::vitrina::Value<M>>,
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
            Item = (::vitrina::Key<M>, ::vitrina::Value<M>),
        >,
    ) -> &mut Self
    where
        M: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<M>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<Box<[T]>, Out = ::vitrina::Value<M>>,
        T: ::core::marker::Sized,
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
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<Box<[T]>, Out = ::vitrina::Value<M>>,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.m, __vitrina_key)
    }
    /// Keeps only the entries of `m` for which `f` returns `true`.
    pub fn m_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<M>,
            &mut ::vitrina::Value<M>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        M: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<M>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<Box<[T]>, Out = ::vitrina::Value<M>>,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::retain(&mut self.m, __vitrina_f);
        self
    }
    /// Takes `s` out, leaving its default value.
    pub fn take_s(&mut self) -> B
    where
        B: ::vitrina::__private::TakeDefault,
    {
        <B as ::vitrina::__private::TakeDefault>::take_default(&mut self.s)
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
        __vitrina_member: ::vitrina::Member<B>,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            fn([T; 2]) -> u8,
            Out = ::vitrina::Member<B>,
        >,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::insert(&mut self.s, __vitrina_member)
    }
    /// Adds `member` to `s` and returns `self`.
    #[must_use]
    pub fn with_tag(mut self, __vitrina_member: ::vitrina::Member<B>) -> Self
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            fn([T; 2]) -> u8,
            Out = ::vitrina::Member<B>,
        >,
        T: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::insert(&mut self.s, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `s`.
    pub fn s_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = ::vitrina::Member<B>>,
    ) -> &mut Self
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            fn([T; 2]) -> u8,
            Out = ::vitrina::Member<B>,
        >,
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
            &::vitrina::Member<B>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            fn([T; 2]) -> u8,
            Out = ::vitrina::Member<B>,
        >,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::retain(&mut self.s, __vitrina_f);
        self
    }
    /// Takes `n` out, leaving its default value.
    pub fn take_n(&mut self) -> N
    where
        N: ::vitrina::__private::TakeDefault,
    {
        <N as ::vitrina::__private::TakeDefault>::take_default(&mut self.n)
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
    ) -> ::core::option::Option<&::vitrina::Value<N>>
    where
        N: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<N>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<fn([W<'_, T>; 2]), Out = ::vitrina::Value<N>>,
    {
        <N as ::vitrina::MapLookup<__VitrinaI>>::get(&self.n, __vitrina_key)
    }
    /// Returns the value under `key` in `n`, mutably, if any.
    pub fn get_pair_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut ::vitrina::Value<N>>
    where
        N: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<N>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<fn([W<'_, T>; 2]), Out = ::vitrina::Value<N>>,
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
        __vitrina_value: ::vitrina::Value<N>,
    ) -> ::core::option::Option<::vitrina::Value<N>>
    where
        N: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<N>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<N>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<fn([W<'_, T>; 2]), Out = ::vitrina::Value<N>>,
    {
        <N as ::vitrina::Mapping>::insert(&mut self.n, __vitrina_key, __vitrina_value)
    }
    /// Inserts `value` under `key` in `n` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_pair(
        mut self,
        __vitrina_key: ::vitrina::Key<N>,
        __vitrina_value: ::vitrina::Value<N>,
    ) -> Self
    where
        N: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<N>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<N>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<fn([W<'_, T>; 2]), Out = ::vitrina::Value<N>>,
        Self: ::core::marker::Sized,
    {
        <N as ::vitrina::Mapping>::insert(&mut self.n, __vitrina_key, __vitrina_value);
        self
    }
    /// Inserts every entry of `iter` into `n`.
    pub fn n_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (::vitrina::Key<N>, ::vitrina::Value<N>),
        >,
    ) -> &mut Self
    where
        N: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<N>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<N>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<fn([W<'_, T>; 2]), Out = ::vitrina::Value<N>>,
    {
        <N as ::vitrina::Mapping>::extend_from(&mut self.n, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `n`, and returns its value, if any.
    pub fn remove_pair<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<N>>
    where
        N: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<N>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<fn([W<'_, T>; 2]), Out = ::vitrina::Value<N>>,
    {
        <N as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.n, __vitrina_key)
    }
    /// Keeps only the entries of `n` for which `f` returns `true`.
    pub fn n_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<N>,
            &mut ::vitrina::Value<N>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        N: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<N>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<N>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<fn([W<'_, T>; 2]), Out = ::vitrina::Value<N>>,
    {
        <N as ::vitrina::Mapping>::retain(&mut self.n, __vitrina_f);
        self
    }
}
