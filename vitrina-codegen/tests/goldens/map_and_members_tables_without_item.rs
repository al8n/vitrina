pub struct S {
    scores: F,
    tags: G,
}
impl S {
    /// Takes `scores` out, leaving its default value.
    pub fn take_scores(&mut self) -> F {
        <F as ::vitrina::__private::TakeDefault>::take_default(&mut self.scores)
    }
    /// Returns the number of entries in `scores`.
    pub fn scores_len(&self) -> ::core::primitive::usize {
        <F as ::vitrina::Mapping>::len(&self.scores)
    }
    /// Returns whether `scores` has no entry.
    pub fn scores_is_empty(&self) -> ::core::primitive::bool {
        <F as ::vitrina::Mapping>::is_empty(&self.scores)
    }
    /// Returns the value under `key` in `scores`, if any.
    pub fn scores_get<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&::vitrina::Value<F>>
    where
        F: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<F>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <F as ::vitrina::MapLookup<__VitrinaI>>::get(&self.scores, __vitrina_key)
    }
    /// Returns the value under `key` in `scores`, mutably, if any.
    pub fn scores_get_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut ::vitrina::Value<F>>
    where
        F: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<F>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <F as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.scores, __vitrina_key)
    }
    /// Returns whether `scores` has an entry under `key`.
    pub fn scores_contains_key<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        F: ::vitrina::MapLookup<__VitrinaI>,
    {
        <F as ::vitrina::MapLookup<
            __VitrinaI,
        >>::contains_key(&self.scores, __vitrina_key)
    }
    /// Inserts `value` under `key` in `scores`, and returns the value it replaces, if any.
    pub fn scores_insert(
        &mut self,
        __vitrina_key: ::vitrina::Key<F>,
        __vitrina_value: ::vitrina::Value<F>,
    ) -> ::core::option::Option<::vitrina::Value<F>>
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<F>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<F>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <F as ::vitrina::Mapping>::insert(
            &mut self.scores,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Inserts every entry of `iter` into `scores`.
    pub fn scores_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (::vitrina::Key<F>, ::vitrina::Value<F>),
        >,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<F>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<F>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <F as ::vitrina::Mapping>::extend_from(&mut self.scores, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `scores`, and returns its value, if any.
    pub fn scores_remove<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<F>>
    where
        F: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<F>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <F as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.scores, __vitrina_key)
    }
    /// Keeps only the entries of `scores` for which `f` returns `true`.
    pub fn scores_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<F>,
            &mut ::vitrina::Value<F>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<F>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<F>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <F as ::vitrina::Mapping>::retain(&mut self.scores, __vitrina_f);
        self
    }
    /// Takes `tags` out, leaving its default value.
    pub fn take_tags(&mut self) -> G {
        <G as ::vitrina::__private::TakeDefault>::take_default(&mut self.tags)
    }
    /// Returns the number of members of `tags`.
    pub fn tags_len(&self) -> ::core::primitive::usize {
        <G as ::vitrina::Set>::len(&self.tags)
    }
    /// Returns whether `tags` has no member.
    pub fn tags_is_empty(&self) -> ::core::primitive::bool {
        <G as ::vitrina::Set>::is_empty(&self.tags)
    }
    /// Returns whether `tags` holds `member`.
    pub fn tags_contains<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        G: ::vitrina::SetLookup<__VitrinaI>,
    {
        <G as ::vitrina::SetLookup<__VitrinaI>>::contains(&self.tags, __vitrina_member)
    }
    /// Adds `member` to `tags`, and returns whether it was not there.
    pub fn tags_insert(
        &mut self,
        __vitrina_member: ::vitrina::Member<G>,
    ) -> ::core::primitive::bool
    where
        ::vitrina::__private::Via<::vitrina::Member<G>, (Self,)>: ::core::marker::Sized,
    {
        <G as ::vitrina::Set>::insert(&mut self.tags, __vitrina_member)
    }
    /// Adds every member of `iter` to `tags`.
    pub fn tags_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = ::vitrina::Member<G>>,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<::vitrina::Member<G>, (Self,)>: ::core::marker::Sized,
    {
        <G as ::vitrina::Set>::extend_from(&mut self.tags, __vitrina_iter);
        self
    }
    /// Removes `member` from `tags`, and returns whether it was there.
    pub fn tags_remove<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        G: ::vitrina::SetLookup<__VitrinaI>,
    {
        <G as ::vitrina::SetLookup<__VitrinaI>>::remove(&mut self.tags, __vitrina_member)
    }
    /// Keeps only the members of `tags` for which `f` returns `true`.
    pub fn tags_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<G>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<::vitrina::Member<G>, (Self,)>: ::core::marker::Sized,
    {
        <G as ::vitrina::Set>::retain(&mut self.tags, __vitrina_f);
        self
    }
}
