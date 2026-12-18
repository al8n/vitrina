pub struct S<'a, T: ?Sized, V: ?Sized>
where
    BTreeMap<&'a str, u32>: ::vitrina::Mapping<Value = V>,
    BTreeSet<&'a str>: ::vitrina::Set<Member = T>,
{
    m: BTreeMap<&'a str, u32>,
    s: BTreeSet<&'a str>,
    __phantom: ::core::marker::PhantomData<(Box<T>, Box<V>)>,
}
impl<'a, T: ?Sized, V: ?Sized> S<'a, T, V>
where
    BTreeMap<&'a str, u32>: ::vitrina::Mapping<Value = V>,
    BTreeSet<&'a str>: ::vitrina::Set<Member = T>,
{
    /// Takes `m` out, leaving its default value.
    pub fn take_m(&mut self) -> BTreeMap<&'a str, u32>
    where
        BTreeMap<&'a str, u32>: ::vitrina::__private::TakeDefault,
    {
        <BTreeMap<
            &'a str,
            u32,
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.m)
    }
    /// Returns the number of entries in `m`.
    pub fn m_len(&self) -> ::core::primitive::usize
    where
        BTreeMap<&'a str, u32>: ::vitrina::Mapping,
    {
        <BTreeMap<&'a str, u32> as ::vitrina::Mapping>::len(&self.m)
    }
    /// Returns whether `m` has no entry.
    pub fn m_is_empty(&self) -> ::core::primitive::bool
    where
        BTreeMap<&'a str, u32>: ::vitrina::Mapping,
    {
        <BTreeMap<&'a str, u32> as ::vitrina::Mapping>::is_empty(&self.m)
    }
    /// Returns the value under `key` in `m`, if any.
    pub fn get_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&::vitrina::Value<BTreeMap<&'a str, u32>>>
    where
        BTreeMap<&'a str, u32>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<&'a str, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            &'a str,
            u32,
        > as ::vitrina::MapLookup<__VitrinaI>>::get(&self.m, __vitrina_key)
    }
    /// Returns the value under `key` in `m`, mutably, if any.
    pub fn get_entry_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut ::vitrina::Value<BTreeMap<&'a str, u32>>>
    where
        BTreeMap<&'a str, u32>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<&'a str, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            &'a str,
            u32,
        > as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.m, __vitrina_key)
    }
    /// Returns whether `m` has an entry under `key`.
    pub fn contains_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeMap<&'a str, u32>: ::vitrina::MapLookup<__VitrinaI>,
    {
        <BTreeMap<
            &'a str,
            u32,
        > as ::vitrina::MapLookup<__VitrinaI>>::contains_key(&self.m, __vitrina_key)
    }
    /// Inserts `value` under `key` in `m`, and returns the value it replaces, if any.
    pub fn insert_entry(
        &mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<&'a str, u32>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<&'a str, u32>>,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<&'a str, u32>>>
    where
        BTreeMap<&'a str, u32>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<&'a str, u32>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<&'a str, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            &'a str,
            u32,
        > as ::vitrina::Mapping>::insert(&mut self.m, __vitrina_key, __vitrina_value)
    }
    /// Inserts `value` under `key` in `m` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_entry(
        mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<&'a str, u32>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<&'a str, u32>>,
    ) -> Self
    where
        BTreeMap<&'a str, u32>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<&'a str, u32>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<&'a str, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <BTreeMap<
            &'a str,
            u32,
        > as ::vitrina::Mapping>::insert(&mut self.m, __vitrina_key, __vitrina_value);
        self
    }
    /// Inserts every entry of `iter` into `m`.
    pub fn m_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (
                ::vitrina::Key<BTreeMap<&'a str, u32>>,
                ::vitrina::Value<BTreeMap<&'a str, u32>>,
            ),
        >,
    ) -> &mut Self
    where
        BTreeMap<&'a str, u32>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<&'a str, u32>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<&'a str, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            &'a str,
            u32,
        > as ::vitrina::Mapping>::extend_from(&mut self.m, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `m`, and returns its value, if any.
    pub fn remove_entry<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<&'a str, u32>>>
    where
        BTreeMap<&'a str, u32>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<&'a str, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            &'a str,
            u32,
        > as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.m, __vitrina_key)
    }
    /// Keeps only the entries of `m` for which `f` returns `true`.
    pub fn m_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<BTreeMap<&'a str, u32>>,
            &mut ::vitrina::Value<BTreeMap<&'a str, u32>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        BTreeMap<&'a str, u32>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<&'a str, u32>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<&'a str, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<&'a str, u32> as ::vitrina::Mapping>::retain(&mut self.m, __vitrina_f);
        self
    }
    /// Takes `s` out, leaving its default value.
    pub fn take_s(&mut self) -> BTreeSet<&'a str>
    where
        BTreeSet<&'a str>: ::vitrina::__private::TakeDefault,
    {
        <BTreeSet<
            &'a str,
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.s)
    }
    /// Returns the number of members of `s`.
    pub fn s_len(&self) -> ::core::primitive::usize
    where
        BTreeSet<&'a str>: ::vitrina::Set,
    {
        <BTreeSet<&'a str> as ::vitrina::Set>::len(&self.s)
    }
    /// Returns whether `s` has no member.
    pub fn s_is_empty(&self) -> ::core::primitive::bool
    where
        BTreeSet<&'a str>: ::vitrina::Set,
    {
        <BTreeSet<&'a str> as ::vitrina::Set>::is_empty(&self.s)
    }
    /// Returns whether `s` holds `member`.
    pub fn contains_tag<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeSet<&'a str>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <BTreeSet<
            &'a str,
        > as ::vitrina::SetLookup<__VitrinaI>>::contains(&self.s, __vitrina_member)
    }
    /// Adds `member` to `s`, and returns whether it was not there.
    pub fn insert_tag(
        &mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<&'a str>>,
    ) -> ::core::primitive::bool
    where
        BTreeSet<&'a str>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<&'a str>>,
            (Self,),
        >: ::core::marker::Sized,
    {
        <BTreeSet<&'a str> as ::vitrina::Set>::insert(&mut self.s, __vitrina_member)
    }
    /// Adds `member` to `s` and returns `self`.
    #[must_use]
    pub fn with_tag(
        mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<&'a str>>,
    ) -> Self
    where
        BTreeSet<&'a str>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<&'a str>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <BTreeSet<&'a str> as ::vitrina::Set>::insert(&mut self.s, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `s`.
    pub fn s_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = ::vitrina::Member<BTreeSet<&'a str>>,
        >,
    ) -> &mut Self
    where
        BTreeSet<&'a str>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<&'a str>>,
            (Self,),
        >: ::core::marker::Sized,
    {
        <BTreeSet<&'a str> as ::vitrina::Set>::extend_from(&mut self.s, __vitrina_iter);
        self
    }
    /// Removes `member` from `s`, and returns whether it was there.
    pub fn remove_tag<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeSet<&'a str>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <BTreeSet<
            &'a str,
        > as ::vitrina::SetLookup<__VitrinaI>>::remove(&mut self.s, __vitrina_member)
    }
    /// Keeps only the members of `s` for which `f` returns `true`.
    pub fn s_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<BTreeSet<&'a str>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        BTreeSet<&'a str>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<&'a str>>,
            (Self,),
        >: ::core::marker::Sized,
    {
        <BTreeSet<&'a str> as ::vitrina::Set>::retain(&mut self.s, __vitrina_f);
        self
    }
}
