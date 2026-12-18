pub struct S<
    T: ?Sized,
    K: ?Sized,
    V: ?Sized,
    B: ::vitrina::Set<Member = T>,
    M: ::vitrina::Mapping<Key = K, Value = V>,
> {
    tags: B,
    index: M,
    __phantom: ::core::marker::PhantomData<(Box<T>, Box<K>, Box<V>)>,
}
impl<
    T: ?Sized,
    K: ?Sized,
    V: ?Sized,
    B: ::vitrina::Set<Member = T>,
    M: ::vitrina::Mapping<Key = K, Value = V>,
> S<T, K, V, B, M> {
    /// Takes `tags` out, leaving its default value.
    pub fn take_tags(&mut self) -> B
    where
        B: ::vitrina::__private::TakeDefault,
    {
        <B as ::vitrina::__private::TakeDefault>::take_default(&mut self.tags)
    }
    /// Returns the number of members of `tags`.
    pub fn tags_len(&self) -> ::core::primitive::usize
    where
        B: ::vitrina::Set,
    {
        <B as ::vitrina::Set>::len(&self.tags)
    }
    /// Returns whether `tags` has no member.
    pub fn tags_is_empty(&self) -> ::core::primitive::bool
    where
        B: ::vitrina::Set,
    {
        <B as ::vitrina::Set>::is_empty(&self.tags)
    }
    /// Returns whether `tags` holds `member`.
    pub fn contains_tag<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::SetLookup<__VitrinaI>,
    {
        <B as ::vitrina::SetLookup<__VitrinaI>>::contains(&self.tags, __vitrina_member)
    }
    /// Adds `member` to `tags`, and returns whether it was not there.
    pub fn insert_tag(
        &mut self,
        __vitrina_member: ::vitrina::Member<B>,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<T, Out = ::vitrina::Member<B>>,
    {
        <B as ::vitrina::Set>::insert(&mut self.tags, __vitrina_member)
    }
    /// Adds `member` to `tags` and returns `self`.
    #[must_use]
    pub fn with_tag(mut self, __vitrina_member: ::vitrina::Member<B>) -> Self
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<T, Out = ::vitrina::Member<B>>,
        Self: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::insert(&mut self.tags, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `tags`.
    pub fn tags_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = ::vitrina::Member<B>>,
    ) -> &mut Self
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<T, Out = ::vitrina::Member<B>>,
    {
        <B as ::vitrina::Set>::extend_from(&mut self.tags, __vitrina_iter);
        self
    }
    /// Removes `member` from `tags`, and returns whether it was there.
    pub fn remove_tag<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::SetLookup<__VitrinaI>,
    {
        <B as ::vitrina::SetLookup<__VitrinaI>>::remove(&mut self.tags, __vitrina_member)
    }
    /// Keeps only the members of `tags` for which `f` returns `true`.
    pub fn tags_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<B>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<T, Out = ::vitrina::Member<B>>,
    {
        <B as ::vitrina::Set>::retain(&mut self.tags, __vitrina_f);
        self
    }
    /// Takes `index` out, leaving its default value.
    pub fn take_index(&mut self) -> M
    where
        M: ::vitrina::__private::TakeDefault,
    {
        <M as ::vitrina::__private::TakeDefault>::take_default(&mut self.index)
    }
    /// Returns the number of entries in `index`.
    pub fn index_len(&self) -> ::core::primitive::usize
    where
        M: ::vitrina::Mapping,
    {
        <M as ::vitrina::Mapping>::len(&self.index)
    }
    /// Returns whether `index` has no entry.
    pub fn index_is_empty(&self) -> ::core::primitive::bool
    where
        M: ::vitrina::Mapping,
    {
        <M as ::vitrina::Mapping>::is_empty(&self.index)
    }
    /// Returns the value under `key` in `index`, if any.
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
        >: ::vitrina::__private::Witness<V, Out = ::vitrina::Value<M>>,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::get(&self.index, __vitrina_key)
    }
    /// Returns the value under `key` in `index`, mutably, if any.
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
        >: ::vitrina::__private::Witness<V, Out = ::vitrina::Value<M>>,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.index, __vitrina_key)
    }
    /// Returns whether `index` has an entry under `key`.
    pub fn contains_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        M: ::vitrina::MapLookup<__VitrinaI>,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::contains_key(&self.index, __vitrina_key)
    }
    /// Inserts `value` under `key` in `index`, and returns the value it replaces, if any.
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
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<K, Out = ::vitrina::Key<M>>,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<V, Out = ::vitrina::Value<M>>,
    {
        <M as ::vitrina::Mapping>::insert(
            &mut self.index,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Inserts `value` under `key` in `index` and returns `self`. A value it replaces is dropped.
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
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<K, Out = ::vitrina::Key<M>>,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<V, Out = ::vitrina::Value<M>>,
        Self: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::insert(
            &mut self.index,
            __vitrina_key,
            __vitrina_value,
        );
        self
    }
    /// Inserts every entry of `iter` into `index`.
    pub fn index_extend(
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
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<K, Out = ::vitrina::Key<M>>,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<V, Out = ::vitrina::Value<M>>,
    {
        <M as ::vitrina::Mapping>::extend_from(&mut self.index, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `index`, and returns its value, if any.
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
        >: ::vitrina::__private::Witness<V, Out = ::vitrina::Value<M>>,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.index, __vitrina_key)
    }
    /// Keeps only the entries of `index` for which `f` returns `true`.
    pub fn index_retain(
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
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<K, Out = ::vitrina::Key<M>>,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<V, Out = ::vitrina::Value<M>>,
    {
        <M as ::vitrina::Mapping>::retain(&mut self.index, __vitrina_f);
        self
    }
}
