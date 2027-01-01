pub struct S {
    scores: BTreeMap<u8, u8>,
    tags: BTreeSet<u8>,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns the view of `scores`.
    pub fn scores(&self) -> ::vitrina::View<'_, BTreeMap<u8, u8>> {
        <BTreeMap<u8, u8> as ::vitrina::Viewable>::view(&self.scores)
    }
    /// Takes `scores` out, leaving the default of its type.
    pub fn take_scores(&mut self) -> BTreeMap<u8, u8> {
        <BTreeMap<
            u8,
            u8,
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.scores)
    }
    /// Inserts `value` under `key` in `scores`, and returns the value it replaces, if any.
    pub fn insert_score(
        &mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<u8, u8>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<u8, u8>>,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<u8, u8>>> {
        <BTreeMap<
            u8,
            u8,
        > as ::vitrina::Mapping>::insert(
            &mut self.scores,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Inserts `value` under `key` in `scores` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_score(
        mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<u8, u8>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<u8, u8>>,
    ) -> Self {
        let _ = <BTreeMap<
            u8,
            u8,
        > as ::vitrina::Mapping>::insert(
            &mut self.scores,
            __vitrina_key,
            __vitrina_value,
        );
        self
    }
    /// Inserts every entry of `iter` into `scores`.
    pub fn scores_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (::vitrina::Key<BTreeMap<u8, u8>>, ::vitrina::Value<BTreeMap<u8, u8>>),
        >,
    ) -> &mut Self {
        <BTreeMap<
            u8,
            u8,
        > as ::vitrina::Mapping>::extend_from(&mut self.scores, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `scores`, and returns its value, if any.
    pub fn remove_score<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<u8, u8>>>
    where
        BTreeMap<u8, u8>: ::vitrina::MapLookup<__VitrinaI>,
    {
        <BTreeMap<
            u8,
            u8,
        > as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.scores, __vitrina_key)
    }
    /// Keeps only the entries of `scores` for which `f` returns `true`.
    pub fn scores_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<BTreeMap<u8, u8>>,
            &mut ::vitrina::Value<BTreeMap<u8, u8>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self {
        <BTreeMap<u8, u8> as ::vitrina::Mapping>::retain(&mut self.scores, __vitrina_f);
        self
    }
    /// Returns the view of `tags`.
    pub fn tags(&self) -> ::vitrina::View<'_, BTreeSet<u8>> {
        <BTreeSet<u8> as ::vitrina::Viewable>::view(&self.tags)
    }
    /// Takes `tags` out, leaving the default of its type.
    pub fn take_tags(&mut self) -> BTreeSet<u8> {
        <BTreeSet<u8> as ::vitrina::__private::TakeDefault>::take_default(&mut self.tags)
    }
    /// Adds `member` to `tags`, and returns whether it was not there.
    pub fn insert_tag(
        &mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<u8>>,
    ) -> ::core::primitive::bool {
        <BTreeSet<u8> as ::vitrina::Set>::insert(&mut self.tags, __vitrina_member)
    }
    /// Adds `member` to `tags` and returns `self`.
    #[must_use]
    pub fn with_tag(
        mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<u8>>,
    ) -> Self {
        let _ = <BTreeSet<
            u8,
        > as ::vitrina::Set>::insert(&mut self.tags, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `tags`.
    pub fn tags_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = ::vitrina::Member<BTreeSet<u8>>,
        >,
    ) -> &mut Self {
        <BTreeSet<u8> as ::vitrina::Set>::extend_from(&mut self.tags, __vitrina_iter);
        self
    }
    /// Removes `member` from `tags`, and returns whether it was there.
    pub fn remove_tag<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeSet<u8>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <BTreeSet<
            u8,
        > as ::vitrina::SetLookup<__VitrinaI>>::remove(&mut self.tags, __vitrina_member)
    }
    /// Keeps only the members of `tags` for which `f` returns `true`.
    pub fn tags_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<BTreeSet<u8>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self {
        <BTreeSet<u8> as ::vitrina::Set>::retain(&mut self.tags, __vitrina_f);
        self
    }
}
