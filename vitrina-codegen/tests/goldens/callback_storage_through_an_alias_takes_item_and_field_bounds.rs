pub struct S<K: Ord>
where
    BTreeMap<K, Callback>: ::vitrina::Mapping,
    BTreeSet<(K, Callback)>: ::vitrina::Set,
{
    entries: BTreeMap<K, Callback>,
    slots: BTreeMap<K, Callback>,
    members: BTreeSet<(K, Callback)>,
}
impl<K: Ord> S<K>
where
    BTreeMap<K, Callback>: ::vitrina::Mapping,
    BTreeSet<(K, Callback)>: ::vitrina::Set,
{
    /// Clears `entries`.
    pub fn clear_entries(&mut self) -> &mut Self
    where
        BTreeMap<K, Callback>: ::vitrina::Mapping,
    {
        <BTreeMap<K, Callback> as ::vitrina::Mapping>::clear(&mut self.entries);
        self
    }
    /// Clears `entries` and returns `self`.
    #[must_use]
    pub fn without_entries(mut self) -> Self
    where
        BTreeMap<K, Callback>: ::vitrina::Mapping,
        Self: ::core::marker::Sized,
    {
        <BTreeMap<K, Callback> as ::vitrina::Mapping>::clear(&mut self.entries);
        self
    }
    /// Takes `entries` out, leaving its default value.
    pub fn take_entries(&mut self) -> BTreeMap<K, Callback>
    where
        BTreeMap<K, Callback>: ::vitrina::__private::TakeDefault,
    {
        <BTreeMap<
            K,
            Callback,
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.entries)
    }
    /// Returns the number of entries in `entries`.
    pub fn entries_len(&self) -> ::core::primitive::usize
    where
        BTreeMap<K, Callback>: ::vitrina::Mapping,
    {
        <BTreeMap<K, Callback> as ::vitrina::Mapping>::len(&self.entries)
    }
    /// Returns whether `entries` has no entry.
    pub fn entries_is_empty(&self) -> ::core::primitive::bool
    where
        BTreeMap<K, Callback>: ::vitrina::Mapping,
    {
        <BTreeMap<K, Callback> as ::vitrina::Mapping>::is_empty(&self.entries)
    }
    /// Returns the value under `key` in `entries`, if any.
    pub fn get_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&::vitrina::Value<BTreeMap<K, Callback>>>
    where
        BTreeMap<K, Callback>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<K, Callback>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            K,
            Callback,
        > as ::vitrina::MapLookup<__VitrinaI>>::get(&self.entries, __vitrina_key)
    }
    /// Returns the value under `key` in `entries`, mutably, if any.
    pub fn get_entry_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut ::vitrina::Value<BTreeMap<K, Callback>>>
    where
        BTreeMap<K, Callback>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<K, Callback>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            K,
            Callback,
        > as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.entries, __vitrina_key)
    }
    /// Returns whether `entries` has an entry under `key`.
    pub fn contains_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeMap<K, Callback>: ::vitrina::MapLookup<__VitrinaI>,
    {
        <BTreeMap<
            K,
            Callback,
        > as ::vitrina::MapLookup<
            __VitrinaI,
        >>::contains_key(&self.entries, __vitrina_key)
    }
    /// Inserts `value` under `key` in `entries`, and returns the value it replaces, if any.
    pub fn insert_entry(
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
    {
        <BTreeMap<
            K,
            Callback,
        > as ::vitrina::Mapping>::insert(
            &mut self.entries,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Inserts `value` under `key` in `entries` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_entry(
        mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<K, Callback>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<K, Callback>>,
    ) -> Self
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
        Self: ::core::marker::Sized,
    {
        <BTreeMap<
            K,
            Callback,
        > as ::vitrina::Mapping>::insert(
            &mut self.entries,
            __vitrina_key,
            __vitrina_value,
        );
        self
    }
    /// Inserts every entry of `iter` into `entries`.
    pub fn entries_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (
                ::vitrina::Key<BTreeMap<K, Callback>>,
                ::vitrina::Value<BTreeMap<K, Callback>>,
            ),
        >,
    ) -> &mut Self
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
    {
        <BTreeMap<
            K,
            Callback,
        > as ::vitrina::Mapping>::extend_from(&mut self.entries, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `entries`, and returns its value, if any.
    pub fn remove_entry<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<K, Callback>>>
    where
        BTreeMap<K, Callback>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<K, Callback>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            K,
            Callback,
        > as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.entries, __vitrina_key)
    }
    /// Keeps only the entries of `entries` for which `f` returns `true`.
    pub fn entries_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<BTreeMap<K, Callback>>,
            &mut ::vitrina::Value<BTreeMap<K, Callback>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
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
    {
        <BTreeMap<
            K,
            Callback,
        > as ::vitrina::Mapping>::retain(&mut self.entries, __vitrina_f);
        self
    }
    /// Returns the value under `key` in `slots`, if any.
    pub fn get_slot<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&::vitrina::Value<BTreeMap<K, Callback>>>
    where
        BTreeMap<K, Callback>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<K, Callback>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            Callback,
            Out = ::vitrina::Value<BTreeMap<K, Callback>>,
        >,
        BTreeMap<K, Callback>: ::vitrina::Mapping<Value = Callback>,
    {
        <BTreeMap<
            K,
            Callback,
        > as ::vitrina::MapLookup<__VitrinaI>>::get(&self.slots, __vitrina_key)
    }
    /// Inserts `value` under `key` in `slots`, and returns the value it replaces, if any.
    pub fn insert_slot(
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
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<K, Out = ::vitrina::Key<BTreeMap<K, Callback>>>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<K, Callback>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            Callback,
            Out = ::vitrina::Value<BTreeMap<K, Callback>>,
        >,
        BTreeMap<K, Callback>: ::vitrina::Mapping<Value = Callback>,
    {
        <BTreeMap<
            K,
            Callback,
        > as ::vitrina::Mapping>::insert(&mut self.slots, __vitrina_key, __vitrina_value)
    }
    /// Clears `members`.
    pub fn clear_members(&mut self) -> &mut Self
    where
        BTreeSet<(K, Callback)>: ::vitrina::Set,
    {
        <BTreeSet<(K, Callback)> as ::vitrina::Set>::clear(&mut self.members);
        self
    }
    /// Clears `members` and returns `self`.
    #[must_use]
    pub fn without_members(mut self) -> Self
    where
        BTreeSet<(K, Callback)>: ::vitrina::Set,
        Self: ::core::marker::Sized,
    {
        <BTreeSet<(K, Callback)> as ::vitrina::Set>::clear(&mut self.members);
        self
    }
    /// Takes `members` out, leaving its default value.
    pub fn take_members(&mut self) -> BTreeSet<(K, Callback)>
    where
        BTreeSet<(K, Callback)>: ::vitrina::__private::TakeDefault,
    {
        <BTreeSet<
            (K, Callback),
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.members)
    }
    /// Returns the number of members of `members`.
    pub fn members_len(&self) -> ::core::primitive::usize
    where
        BTreeSet<(K, Callback)>: ::vitrina::Set,
    {
        <BTreeSet<(K, Callback)> as ::vitrina::Set>::len(&self.members)
    }
    /// Returns whether `members` has no member.
    pub fn members_is_empty(&self) -> ::core::primitive::bool
    where
        BTreeSet<(K, Callback)>: ::vitrina::Set,
    {
        <BTreeSet<(K, Callback)> as ::vitrina::Set>::is_empty(&self.members)
    }
    /// Returns whether `members` holds `member`.
    pub fn contains_member<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeSet<(K, Callback)>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <BTreeSet<
            (K, Callback),
        > as ::vitrina::SetLookup<__VitrinaI>>::contains(&self.members, __vitrina_member)
    }
    /// Adds `member` to `members`, and returns whether it was not there.
    pub fn insert_member(
        &mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<(K, Callback)>>,
    ) -> ::core::primitive::bool
    where
        BTreeSet<(K, Callback)>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<(K, Callback)>>,
            (Self,),
        >: ::core::marker::Sized,
    {
        <BTreeSet<
            (K, Callback),
        > as ::vitrina::Set>::insert(&mut self.members, __vitrina_member)
    }
    /// Adds `member` to `members` and returns `self`.
    #[must_use]
    pub fn with_member(
        mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<(K, Callback)>>,
    ) -> Self
    where
        BTreeSet<(K, Callback)>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<(K, Callback)>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <BTreeSet<
            (K, Callback),
        > as ::vitrina::Set>::insert(&mut self.members, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `members`.
    pub fn members_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = ::vitrina::Member<BTreeSet<(K, Callback)>>,
        >,
    ) -> &mut Self
    where
        BTreeSet<(K, Callback)>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<(K, Callback)>>,
            (Self,),
        >: ::core::marker::Sized,
    {
        <BTreeSet<
            (K, Callback),
        > as ::vitrina::Set>::extend_from(&mut self.members, __vitrina_iter);
        self
    }
    /// Removes `member` from `members`, and returns whether it was there.
    pub fn remove_member<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeSet<(K, Callback)>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <BTreeSet<
            (K, Callback),
        > as ::vitrina::SetLookup<
            __VitrinaI,
        >>::remove(&mut self.members, __vitrina_member)
    }
    /// Keeps only the members of `members` for which `f` returns `true`.
    pub fn members_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<BTreeSet<(K, Callback)>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        BTreeSet<(K, Callback)>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<(K, Callback)>>,
            (Self,),
        >: ::core::marker::Sized,
    {
        <BTreeSet<
            (K, Callback),
        > as ::vitrina::Set>::retain(&mut self.members, __vitrina_f);
        self
    }
}
