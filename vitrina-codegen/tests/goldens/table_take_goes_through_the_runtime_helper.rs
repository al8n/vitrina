pub struct S<K: Ord>
where
    BTreeMap<K, fn(&str)>: ::core::default::Default,
    BTreeSet<(K, fn(&str))>: ::core::default::Default,
{
    entries: BTreeMap<K, fn(&str)>,
    members: BTreeSet<(K, fn(&str))>,
    fixed: BTreeMap<u8, u8>,
    items: Vec<K>,
}
impl<K: Ord> S<K>
where
    BTreeMap<K, fn(&str)>: ::core::default::Default,
    BTreeSet<(K, fn(&str))>: ::core::default::Default,
{
    /// Clears `entries`.
    pub fn clear_entries(&mut self) -> &mut Self
    where
        BTreeMap<K, fn(&str)>: ::vitrina::Mapping,
    {
        <BTreeMap<K, fn(&str)> as ::vitrina::Mapping>::clear(&mut self.entries);
        self
    }
    /// Clears `entries` and returns `self`.
    #[must_use]
    pub fn without_entries(mut self) -> Self
    where
        BTreeMap<K, fn(&str)>: ::vitrina::Mapping,
        Self: ::core::marker::Sized,
    {
        <BTreeMap<K, fn(&str)> as ::vitrina::Mapping>::clear(&mut self.entries);
        self
    }
    /// Takes `entries` out, leaving its default value.
    pub fn take_entries(&mut self) -> BTreeMap<K, fn(&str)>
    where
        BTreeMap<K, fn(&str)>: ::vitrina::__private::TakeDefault,
    {
        <BTreeMap<
            K,
            fn(&str),
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.entries)
    }
    /// Inserts `value` under `key` in `entries`, and returns the value it replaces, if any.
    pub fn insert_entry(
        &mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<K, fn(&str)>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<K, fn(&str)>>,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<K, fn(&str)>>>
    where
        BTreeMap<K, fn(&str)>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<K, fn(&str)>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<K, fn(&str)>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            K,
            fn(&str),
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
        __vitrina_key: ::vitrina::Key<BTreeMap<K, fn(&str)>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<K, fn(&str)>>,
    ) -> Self
    where
        BTreeMap<K, fn(&str)>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<K, fn(&str)>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<K, fn(&str)>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <BTreeMap<
            K,
            fn(&str),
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
                ::vitrina::Key<BTreeMap<K, fn(&str)>>,
                ::vitrina::Value<BTreeMap<K, fn(&str)>>,
            ),
        >,
    ) -> &mut Self
    where
        BTreeMap<K, fn(&str)>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<K, fn(&str)>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<K, fn(&str)>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            K,
            fn(&str),
        > as ::vitrina::Mapping>::extend_from(&mut self.entries, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `entries`, and returns its value, if any.
    pub fn remove_entry<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<K, fn(&str)>>>
    where
        BTreeMap<K, fn(&str)>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<K, fn(&str)>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            K,
            fn(&str),
        > as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.entries, __vitrina_key)
    }
    /// Keeps only the entries of `entries` for which `f` returns `true`.
    pub fn entries_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<BTreeMap<K, fn(&str)>>,
            &mut ::vitrina::Value<BTreeMap<K, fn(&str)>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        BTreeMap<K, fn(&str)>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<K, fn(&str)>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<K, fn(&str)>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            K,
            fn(&str),
        > as ::vitrina::Mapping>::retain(&mut self.entries, __vitrina_f);
        self
    }
    /// Clears `members`.
    pub fn clear_members(&mut self) -> &mut Self
    where
        BTreeSet<(K, fn(&str))>: ::vitrina::Set,
    {
        <BTreeSet<(K, fn(&str))> as ::vitrina::Set>::clear(&mut self.members);
        self
    }
    /// Clears `members` and returns `self`.
    #[must_use]
    pub fn without_members(mut self) -> Self
    where
        BTreeSet<(K, fn(&str))>: ::vitrina::Set,
        Self: ::core::marker::Sized,
    {
        <BTreeSet<(K, fn(&str))> as ::vitrina::Set>::clear(&mut self.members);
        self
    }
    /// Takes `members` out, leaving its default value.
    pub fn take_members(&mut self) -> BTreeSet<(K, fn(&str))>
    where
        BTreeSet<(K, fn(&str))>: ::vitrina::__private::TakeDefault,
    {
        <BTreeSet<
            (K, fn(&str)),
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.members)
    }
    /// Adds `member` to `members`, and returns whether it was not there.
    pub fn insert_member(
        &mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<(K, fn(&str))>>,
    ) -> ::core::primitive::bool
    where
        BTreeSet<(K, fn(&str))>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<(K, fn(&str))>>,
            (Self,),
        >: ::core::marker::Sized,
    {
        <BTreeSet<
            (K, fn(&str)),
        > as ::vitrina::Set>::insert(&mut self.members, __vitrina_member)
    }
    /// Adds `member` to `members` and returns `self`.
    #[must_use]
    pub fn with_member(
        mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<(K, fn(&str))>>,
    ) -> Self
    where
        BTreeSet<(K, fn(&str))>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<(K, fn(&str))>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <BTreeSet<
            (K, fn(&str)),
        > as ::vitrina::Set>::insert(&mut self.members, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `members`.
    pub fn members_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = ::vitrina::Member<BTreeSet<(K, fn(&str))>>,
        >,
    ) -> &mut Self
    where
        BTreeSet<(K, fn(&str))>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<(K, fn(&str))>>,
            (Self,),
        >: ::core::marker::Sized,
    {
        <BTreeSet<
            (K, fn(&str)),
        > as ::vitrina::Set>::extend_from(&mut self.members, __vitrina_iter);
        self
    }
    /// Removes `member` from `members`, and returns whether it was there.
    pub fn remove_member<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeSet<(K, fn(&str))>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <BTreeSet<
            (K, fn(&str)),
        > as ::vitrina::SetLookup<
            __VitrinaI,
        >>::remove(&mut self.members, __vitrina_member)
    }
    /// Keeps only the members of `members` for which `f` returns `true`.
    pub fn members_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<BTreeSet<(K, fn(&str))>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        BTreeSet<(K, fn(&str))>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<(K, fn(&str))>>,
            (Self,),
        >: ::core::marker::Sized,
    {
        <BTreeSet<
            (K, fn(&str)),
        > as ::vitrina::Set>::retain(&mut self.members, __vitrina_f);
        self
    }
    /// Takes `fixed` out, leaving its default value.
    pub fn take_fixed(&mut self) -> BTreeMap<u8, u8> {
        <BTreeMap<
            u8,
            u8,
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.fixed)
    }
    /// Inserts `value` under `key` in `fixed`, and returns the value it replaces, if any.
    pub fn insert_fixed(
        &mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<u8, u8>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<u8, u8>>,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<u8, u8>>>
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<u8, u8>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, u8>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            u8,
            u8,
        > as ::vitrina::Mapping>::insert(&mut self.fixed, __vitrina_key, __vitrina_value)
    }
    /// Inserts `value` under `key` in `fixed` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_fixed(
        mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<u8, u8>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<u8, u8>>,
    ) -> Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<u8, u8>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, u8>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <BTreeMap<
            u8,
            u8,
        > as ::vitrina::Mapping>::insert(
            &mut self.fixed,
            __vitrina_key,
            __vitrina_value,
        );
        self
    }
    /// Inserts every entry of `iter` into `fixed`.
    pub fn fixed_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (::vitrina::Key<BTreeMap<u8, u8>>, ::vitrina::Value<BTreeMap<u8, u8>>),
        >,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<u8, u8>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, u8>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            u8,
            u8,
        > as ::vitrina::Mapping>::extend_from(&mut self.fixed, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `fixed`, and returns its value, if any.
    pub fn remove_fixed<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<u8, u8>>>
    where
        BTreeMap<u8, u8>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, u8>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            u8,
            u8,
        > as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.fixed, __vitrina_key)
    }
    /// Keeps only the entries of `fixed` for which `f` returns `true`.
    pub fn fixed_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<BTreeMap<u8, u8>>,
            &mut ::vitrina::Value<BTreeMap<u8, u8>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<u8, u8>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<u8, u8>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<u8, u8> as ::vitrina::Mapping>::retain(&mut self.fixed, __vitrina_f);
        self
    }
    /// Returns the view of `items`.
    pub fn items(&self) -> ::vitrina::View<'_, Vec<K>>
    where
        Vec<K>: ::vitrina::Viewable,
    {
        <Vec<K> as ::vitrina::Viewable>::view(&self.items)
    }
    /// Takes `items` out, leaving its default value.
    pub fn take_items(&mut self) -> Vec<K>
    where
        Vec<K>: ::core::default::Default,
    {
        ::core::mem::take(&mut self.items)
    }
    /// Appends `value` to `items`.
    pub fn items_push(&mut self, __vitrina_value: ::vitrina::Item<Vec<K>>) -> &mut Self {
        <Vec<K> as ::vitrina::Sequence>::push(&mut self.items, __vitrina_value);
        self
    }
    /// Appends every item of `iter` to `items`.
    pub fn items_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = ::vitrina::Item<Vec<K>>>,
    ) -> &mut Self {
        <Vec<K> as ::vitrina::Sequence>::extend_from(&mut self.items, __vitrina_iter);
        self
    }
    /// Inserts `value` into `items` at `index`.
    pub fn items_insert(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
        __vitrina_value: ::vitrina::Item<Vec<K>>,
    ) -> &mut Self {
        <Vec<
            K,
        > as ::vitrina::Sequence>::insert(
            &mut self.items,
            __vitrina_index,
            __vitrina_value,
        );
        self
    }
    /// Removes and returns the item of `items` at `index`.
    pub fn items_remove(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::vitrina::Item<Vec<K>> {
        <Vec<K> as ::vitrina::Sequence>::remove(&mut self.items, __vitrina_index)
    }
    /// Removes and returns the last item of `items`, if any.
    pub fn items_pop(&mut self) -> ::core::option::Option<::vitrina::Item<Vec<K>>> {
        <Vec<K> as ::vitrina::Sequence>::pop(&mut self.items)
    }
    /// Keeps only the items of `items` for which `f` returns `true`.
    pub fn items_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Item<Vec<K>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self {
        <Vec<K> as ::vitrina::Sequence>::retain(&mut self.items, __vitrina_f);
        self
    }
    /// Shortens `items` to at most `len` items.
    pub fn items_truncate(
        &mut self,
        __vitrina_len: ::core::primitive::usize,
    ) -> &mut Self {
        <Vec<K> as ::vitrina::Sequence>::truncate(&mut self.items, __vitrina_len);
        self
    }
}
