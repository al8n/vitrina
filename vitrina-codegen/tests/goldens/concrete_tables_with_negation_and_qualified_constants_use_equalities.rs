pub struct S<T: ?Sized> {
    s: BTreeSet<[u8; !(usize::MAX)]>,
    m: BTreeMap<u8, [u8; limits::T]>,
    marker: ::core::marker::PhantomData<fn(&T)>,
}
impl<T: ?Sized> S<T> {
    /// Clears `s`.
    pub fn clear_s(&mut self) -> &mut Self
    where
        BTreeSet<[u8; !(usize::MAX)]>: ::vitrina::Set,
    {
        <BTreeSet<[u8; !(usize::MAX)]> as ::vitrina::Set>::clear(&mut self.s);
        self
    }
    /// Clears `s` and returns `self`.
    #[must_use]
    pub fn without_s(mut self) -> Self
    where
        BTreeSet<[u8; !(usize::MAX)]>: ::vitrina::Set,
        Self: ::core::marker::Sized,
    {
        <BTreeSet<[u8; !(usize::MAX)]> as ::vitrina::Set>::clear(&mut self.s);
        self
    }
    /// Takes `s` out, leaving its default value.
    pub fn take_s(&mut self) -> BTreeSet<[u8; !(usize::MAX)]>
    where
        BTreeSet<[u8; !(usize::MAX)]>: ::core::default::Default,
    {
        ::core::mem::take(&mut self.s)
    }
    /// Returns the number of members of `s`.
    pub fn s_len(&self) -> ::core::primitive::usize
    where
        BTreeSet<[u8; !(usize::MAX)]>: ::vitrina::Set,
    {
        <BTreeSet<[u8; !(usize::MAX)]> as ::vitrina::Set>::len(&self.s)
    }
    /// Returns whether `s` has no member.
    pub fn s_is_empty(&self) -> ::core::primitive::bool
    where
        BTreeSet<[u8; !(usize::MAX)]>: ::vitrina::Set,
    {
        <BTreeSet<[u8; !(usize::MAX)]> as ::vitrina::Set>::is_empty(&self.s)
    }
    /// Returns whether `s` holds `member`.
    pub fn contains_tag<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeSet<[u8; !(usize::MAX)]>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <BTreeSet<
            [u8; !(usize::MAX)],
        > as ::vitrina::SetLookup<__VitrinaI>>::contains(&self.s, __vitrina_member)
    }
    /// Adds `member` to `s`, and returns whether it was not there.
    pub fn insert_tag(
        &mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<[u8; !(usize::MAX)]>>,
    ) -> ::core::primitive::bool
    where
        BTreeSet<[u8; !(usize::MAX)]>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<[u8; !(usize::MAX)]>>,
            (Self,),
        >: ::core::marker::Sized,
        BTreeSet<[u8; !usize::MAX]>: ::vitrina::Set<Member = T>,
    {
        <BTreeSet<
            [u8; !(usize::MAX)],
        > as ::vitrina::Set>::insert(&mut self.s, __vitrina_member)
    }
    /// Adds `member` to `s` and returns `self`.
    #[must_use]
    pub fn with_tag(
        mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<[u8; !(usize::MAX)]>>,
    ) -> Self
    where
        BTreeSet<[u8; !(usize::MAX)]>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<[u8; !(usize::MAX)]>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <BTreeSet<
            [u8; !(usize::MAX)],
        > as ::vitrina::Set>::insert(&mut self.s, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `s`.
    pub fn s_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = ::vitrina::Member<BTreeSet<[u8; !(usize::MAX)]>>,
        >,
    ) -> &mut Self
    where
        BTreeSet<[u8; !(usize::MAX)]>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<[u8; !(usize::MAX)]>>,
            (Self,),
        >: ::core::marker::Sized,
    {
        <BTreeSet<
            [u8; !(usize::MAX)],
        > as ::vitrina::Set>::extend_from(&mut self.s, __vitrina_iter);
        self
    }
    /// Removes `member` from `s`, and returns whether it was there.
    pub fn remove_tag<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeSet<[u8; !(usize::MAX)]>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <BTreeSet<
            [u8; !(usize::MAX)],
        > as ::vitrina::SetLookup<__VitrinaI>>::remove(&mut self.s, __vitrina_member)
    }
    /// Keeps only the members of `s` for which `f` returns `true`.
    pub fn s_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<BTreeSet<[u8; !(usize::MAX)]>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        BTreeSet<[u8; !(usize::MAX)]>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<[u8; !(usize::MAX)]>>,
            (Self,),
        >: ::core::marker::Sized,
    {
        <BTreeSet<
            [u8; !(usize::MAX)],
        > as ::vitrina::Set>::retain(&mut self.s, __vitrina_f);
        self
    }
    /// Clears `m`.
    pub fn clear_m(&mut self) -> &mut Self
    where
        BTreeMap<u8, [u8; limits::T]>: ::vitrina::Mapping,
    {
        <BTreeMap<u8, [u8; limits::T]> as ::vitrina::Mapping>::clear(&mut self.m);
        self
    }
    /// Clears `m` and returns `self`.
    #[must_use]
    pub fn without_m(mut self) -> Self
    where
        BTreeMap<u8, [u8; limits::T]>: ::vitrina::Mapping,
        Self: ::core::marker::Sized,
    {
        <BTreeMap<u8, [u8; limits::T]> as ::vitrina::Mapping>::clear(&mut self.m);
        self
    }
    /// Takes `m` out, leaving its default value.
    pub fn take_m(&mut self) -> BTreeMap<u8, [u8; limits::T]>
    where
        BTreeMap<u8, [u8; limits::T]>: ::core::default::Default,
    {
        ::core::mem::take(&mut self.m)
    }
    /// Returns the number of entries in `m`.
    pub fn m_len(&self) -> ::core::primitive::usize
    where
        BTreeMap<u8, [u8; limits::T]>: ::vitrina::Mapping,
    {
        <BTreeMap<u8, [u8; limits::T]> as ::vitrina::Mapping>::len(&self.m)
    }
    /// Returns whether `m` has no entry.
    pub fn m_is_empty(&self) -> ::core::primitive::bool
    where
        BTreeMap<u8, [u8; limits::T]>: ::vitrina::Mapping,
    {
        <BTreeMap<u8, [u8; limits::T]> as ::vitrina::Mapping>::is_empty(&self.m)
    }
    /// Returns the value under `key` in `m`, if any.
    pub fn get_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&::vitrina::Value<BTreeMap<u8, [u8; limits::T]>>>
    where
        BTreeMap<u8, [u8; limits::T]>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, [u8; limits::T]>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            u8,
            [u8; limits::T],
        > as ::vitrina::MapLookup<__VitrinaI>>::get(&self.m, __vitrina_key)
    }
    /// Returns the value under `key` in `m`, mutably, if any.
    pub fn get_entry_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut ::vitrina::Value<BTreeMap<u8, [u8; limits::T]>>>
    where
        BTreeMap<u8, [u8; limits::T]>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, [u8; limits::T]>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            u8,
            [u8; limits::T],
        > as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.m, __vitrina_key)
    }
    /// Returns whether `m` has an entry under `key`.
    pub fn contains_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeMap<u8, [u8; limits::T]>: ::vitrina::MapLookup<__VitrinaI>,
    {
        <BTreeMap<
            u8,
            [u8; limits::T],
        > as ::vitrina::MapLookup<__VitrinaI>>::contains_key(&self.m, __vitrina_key)
    }
    /// Inserts `value` under `key` in `m`, and returns the value it replaces, if any.
    pub fn insert_entry(
        &mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<u8, [u8; limits::T]>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<u8, [u8; limits::T]>>,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<u8, [u8; limits::T]>>>
    where
        BTreeMap<u8, [u8; limits::T]>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<u8, [u8; limits::T]>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, [u8; limits::T]>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        BTreeMap<u8, [u8; limits::T]>: ::vitrina::Mapping<Value = T>,
    {
        <BTreeMap<
            u8,
            [u8; limits::T],
        > as ::vitrina::Mapping>::insert(&mut self.m, __vitrina_key, __vitrina_value)
    }
    /// Inserts `value` under `key` in `m` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_entry(
        mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<u8, [u8; limits::T]>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<u8, [u8; limits::T]>>,
    ) -> Self
    where
        BTreeMap<u8, [u8; limits::T]>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<u8, [u8; limits::T]>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, [u8; limits::T]>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <BTreeMap<
            u8,
            [u8; limits::T],
        > as ::vitrina::Mapping>::insert(&mut self.m, __vitrina_key, __vitrina_value);
        self
    }
    /// Inserts every entry of `iter` into `m`.
    pub fn m_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (
                ::vitrina::Key<BTreeMap<u8, [u8; limits::T]>>,
                ::vitrina::Value<BTreeMap<u8, [u8; limits::T]>>,
            ),
        >,
    ) -> &mut Self
    where
        BTreeMap<u8, [u8; limits::T]>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<u8, [u8; limits::T]>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, [u8; limits::T]>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            u8,
            [u8; limits::T],
        > as ::vitrina::Mapping>::extend_from(&mut self.m, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `m`, and returns its value, if any.
    pub fn remove_entry<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<u8, [u8; limits::T]>>>
    where
        BTreeMap<u8, [u8; limits::T]>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, [u8; limits::T]>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            u8,
            [u8; limits::T],
        > as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.m, __vitrina_key)
    }
    /// Keeps only the entries of `m` for which `f` returns `true`.
    pub fn m_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<BTreeMap<u8, [u8; limits::T]>>,
            &mut ::vitrina::Value<BTreeMap<u8, [u8; limits::T]>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        BTreeMap<u8, [u8; limits::T]>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<u8, [u8; limits::T]>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, [u8; limits::T]>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            u8,
            [u8; limits::T],
        > as ::vitrina::Mapping>::retain(&mut self.m, __vitrina_f);
        self
    }
}
