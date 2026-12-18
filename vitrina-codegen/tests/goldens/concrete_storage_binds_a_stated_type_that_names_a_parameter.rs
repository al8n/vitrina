pub struct S<T> {
    data: HashMap<String, usize>,
    tags: BTreeSet<usize>,
    other: T,
}
impl<T> S<T> {
    /// Takes `data` out, leaving its default value.
    pub fn take_data(&mut self) -> HashMap<String, usize> {
        <HashMap<
            String,
            usize,
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.data)
    }
    /// Returns the number of entries in `data`.
    pub fn data_len(&self) -> ::core::primitive::usize {
        <HashMap<String, usize> as ::vitrina::Mapping>::len(&self.data)
    }
    /// Returns whether `data` has no entry.
    pub fn data_is_empty(&self) -> ::core::primitive::bool {
        <HashMap<String, usize> as ::vitrina::Mapping>::is_empty(&self.data)
    }
    /// Returns the value under `key` in `data`, if any.
    pub fn get_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&::vitrina::Value<HashMap<String, usize>>>
    where
        HashMap<String, usize>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<String, usize>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            T,
            Out = ::vitrina::Value<HashMap<String, usize>>,
        >,
    {
        <HashMap<
            String,
            usize,
        > as ::vitrina::MapLookup<__VitrinaI>>::get(&self.data, __vitrina_key)
    }
    /// Returns the value under `key` in `data`, mutably, if any.
    pub fn get_entry_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut ::vitrina::Value<HashMap<String, usize>>>
    where
        HashMap<String, usize>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<String, usize>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            T,
            Out = ::vitrina::Value<HashMap<String, usize>>,
        >,
    {
        <HashMap<
            String,
            usize,
        > as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.data, __vitrina_key)
    }
    /// Returns whether `data` has an entry under `key`.
    pub fn contains_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        HashMap<String, usize>: ::vitrina::MapLookup<__VitrinaI>,
    {
        <HashMap<
            String,
            usize,
        > as ::vitrina::MapLookup<__VitrinaI>>::contains_key(&self.data, __vitrina_key)
    }
    /// Inserts `value` under `key` in `data`, and returns the value it replaces, if any.
    pub fn insert_entry(
        &mut self,
        __vitrina_key: ::vitrina::Key<HashMap<String, usize>>,
        __vitrina_value: ::vitrina::Value<HashMap<String, usize>>,
    ) -> ::core::option::Option<::vitrina::Value<HashMap<String, usize>>>
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<HashMap<String, usize>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<
            String,
            Out = ::vitrina::Key<HashMap<String, usize>>,
        >,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<String, usize>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            T,
            Out = ::vitrina::Value<HashMap<String, usize>>,
        >,
    {
        <HashMap<
            String,
            usize,
        > as ::vitrina::Mapping>::insert(&mut self.data, __vitrina_key, __vitrina_value)
    }
    /// Inserts `value` under `key` in `data` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_entry(
        mut self,
        __vitrina_key: ::vitrina::Key<HashMap<String, usize>>,
        __vitrina_value: ::vitrina::Value<HashMap<String, usize>>,
    ) -> Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<HashMap<String, usize>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<
            String,
            Out = ::vitrina::Key<HashMap<String, usize>>,
        >,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<String, usize>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            T,
            Out = ::vitrina::Value<HashMap<String, usize>>,
        >,
        Self: ::core::marker::Sized,
    {
        <HashMap<
            String,
            usize,
        > as ::vitrina::Mapping>::insert(&mut self.data, __vitrina_key, __vitrina_value);
        self
    }
    /// Inserts every entry of `iter` into `data`.
    pub fn data_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (
                ::vitrina::Key<HashMap<String, usize>>,
                ::vitrina::Value<HashMap<String, usize>>,
            ),
        >,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<HashMap<String, usize>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<
            String,
            Out = ::vitrina::Key<HashMap<String, usize>>,
        >,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<String, usize>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            T,
            Out = ::vitrina::Value<HashMap<String, usize>>,
        >,
    {
        <HashMap<
            String,
            usize,
        > as ::vitrina::Mapping>::extend_from(&mut self.data, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `data`, and returns its value, if any.
    pub fn remove_entry<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<HashMap<String, usize>>>
    where
        HashMap<String, usize>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<String, usize>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            T,
            Out = ::vitrina::Value<HashMap<String, usize>>,
        >,
    {
        <HashMap<
            String,
            usize,
        > as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.data, __vitrina_key)
    }
    /// Keeps only the entries of `data` for which `f` returns `true`.
    pub fn data_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<HashMap<String, usize>>,
            &mut ::vitrina::Value<HashMap<String, usize>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<HashMap<String, usize>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<
            String,
            Out = ::vitrina::Key<HashMap<String, usize>>,
        >,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<String, usize>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            T,
            Out = ::vitrina::Value<HashMap<String, usize>>,
        >,
    {
        <HashMap<
            String,
            usize,
        > as ::vitrina::Mapping>::retain(&mut self.data, __vitrina_f);
        self
    }
    /// Takes `tags` out, leaving its default value.
    pub fn take_tags(&mut self) -> BTreeSet<usize> {
        <BTreeSet<
            usize,
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.tags)
    }
    /// Returns the number of members of `tags`.
    pub fn tags_len(&self) -> ::core::primitive::usize {
        <BTreeSet<usize> as ::vitrina::Set>::len(&self.tags)
    }
    /// Returns whether `tags` has no member.
    pub fn tags_is_empty(&self) -> ::core::primitive::bool {
        <BTreeSet<usize> as ::vitrina::Set>::is_empty(&self.tags)
    }
    /// Returns whether `tags` holds `member`.
    pub fn contains_tag<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeSet<usize>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <BTreeSet<
            usize,
        > as ::vitrina::SetLookup<__VitrinaI>>::contains(&self.tags, __vitrina_member)
    }
    /// Adds `member` to `tags`, and returns whether it was not there.
    pub fn insert_tag(
        &mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<usize>>,
    ) -> ::core::primitive::bool
    where
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<usize>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<T, Out = ::vitrina::Member<BTreeSet<usize>>>,
    {
        <BTreeSet<usize> as ::vitrina::Set>::insert(&mut self.tags, __vitrina_member)
    }
    /// Adds `member` to `tags` and returns `self`.
    #[must_use]
    pub fn with_tag(
        mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<usize>>,
    ) -> Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<usize>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<T, Out = ::vitrina::Member<BTreeSet<usize>>>,
        Self: ::core::marker::Sized,
    {
        <BTreeSet<usize> as ::vitrina::Set>::insert(&mut self.tags, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `tags`.
    pub fn tags_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = ::vitrina::Member<BTreeSet<usize>>,
        >,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<usize>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<T, Out = ::vitrina::Member<BTreeSet<usize>>>,
    {
        <BTreeSet<usize> as ::vitrina::Set>::extend_from(&mut self.tags, __vitrina_iter);
        self
    }
    /// Removes `member` from `tags`, and returns whether it was there.
    pub fn remove_tag<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeSet<usize>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <BTreeSet<
            usize,
        > as ::vitrina::SetLookup<__VitrinaI>>::remove(&mut self.tags, __vitrina_member)
    }
    /// Keeps only the members of `tags` for which `f` returns `true`.
    pub fn tags_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<BTreeSet<usize>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<usize>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<T, Out = ::vitrina::Member<BTreeSet<usize>>>,
    {
        <BTreeSet<usize> as ::vitrina::Set>::retain(&mut self.tags, __vitrina_f);
        self
    }
}
