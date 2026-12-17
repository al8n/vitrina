pub struct S {
    scores: F,
    tags: G,
}
impl S {
    /// Clears `scores`.
    pub fn clear_scores(&mut self) -> &mut Self {
        <F as ::vitrina::Mapping>::clear(&mut self.scores);
        self
    }
    /// Clears `scores` and returns `self`.
    #[must_use]
    pub fn without_scores(mut self) -> Self {
        <F as ::vitrina::Mapping>::clear(&mut self.scores);
        self
    }
    /// Takes `scores` out, leaving its default value.
    pub fn take_scores(&mut self) -> F {
        ::core::mem::take(&mut self.scores)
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
    pub fn get_score<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&u32>
    where
        F: ::vitrina::MapLookup<__VitrinaI, Value = u32>,
    {
        <F as ::vitrina::MapLookup<__VitrinaI>>::get(&self.scores, __vitrina_key)
    }
    /// Returns the value under `key` in `scores`, mutably, if any.
    pub fn get_score_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut u32>
    where
        F: ::vitrina::MapLookup<__VitrinaI, Value = u32>,
    {
        <F as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.scores, __vitrina_key)
    }
    /// Returns whether `scores` has an entry under `key`.
    pub fn contains_score<__VitrinaI: ?::core::marker::Sized>(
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
    pub fn insert_score(
        &mut self,
        __vitrina_key: String,
        __vitrina_value: u32,
    ) -> ::core::option::Option<u32>
    where
        F: ::vitrina::Mapping<Key = String, Value = u32>,
    {
        <F as ::vitrina::Mapping>::insert(
            &mut self.scores,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Inserts `value` under `key` in `scores` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_score(mut self, __vitrina_key: String, __vitrina_value: u32) -> Self
    where
        F: ::vitrina::Mapping<Key = String, Value = u32>,
    {
        <F as ::vitrina::Mapping>::insert(
            &mut self.scores,
            __vitrina_key,
            __vitrina_value,
        );
        self
    }
    /// Inserts every entry of `iter` into `scores`.
    pub fn scores_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = (String, u32)>,
    ) -> &mut Self
    where
        F: ::vitrina::Mapping<Key = String, Value = u32>,
    {
        <F as ::vitrina::Mapping>::extend_from(&mut self.scores, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `scores`, and returns its value, if any.
    pub fn remove_score<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<u32>
    where
        F: ::vitrina::MapLookup<__VitrinaI, Value = u32>,
    {
        <F as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.scores, __vitrina_key)
    }
    /// Keeps only the entries of `scores` for which `f` returns `true`.
    pub fn scores_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &String,
            &mut u32,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        F: ::vitrina::Mapping<Key = String, Value = u32>,
    {
        <F as ::vitrina::Mapping>::retain(&mut self.scores, __vitrina_f);
        self
    }
    /// Clears `tags`.
    pub fn clear_tags(&mut self) -> &mut Self {
        <G as ::vitrina::Set>::clear(&mut self.tags);
        self
    }
    /// Clears `tags` and returns `self`.
    #[must_use]
    pub fn without_tags(mut self) -> Self {
        <G as ::vitrina::Set>::clear(&mut self.tags);
        self
    }
    /// Takes `tags` out, leaving its default value.
    pub fn take_tags(&mut self) -> G {
        ::core::mem::take(&mut self.tags)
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
    pub fn contains_tag<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        G: ::vitrina::SetLookup<__VitrinaI>,
    {
        <G as ::vitrina::SetLookup<__VitrinaI>>::contains(&self.tags, __vitrina_member)
    }
    /// Adds `member` to `tags`, and returns whether it was not there.
    pub fn insert_tag(&mut self, __vitrina_member: String) -> ::core::primitive::bool
    where
        G: ::vitrina::Set<Member = String>,
    {
        <G as ::vitrina::Set>::insert(&mut self.tags, __vitrina_member)
    }
    /// Adds `member` to `tags` and returns `self`.
    #[must_use]
    pub fn with_tag(mut self, __vitrina_member: String) -> Self
    where
        G: ::vitrina::Set<Member = String>,
    {
        <G as ::vitrina::Set>::insert(&mut self.tags, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `tags`.
    pub fn tags_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = String>,
    ) -> &mut Self
    where
        G: ::vitrina::Set<Member = String>,
    {
        <G as ::vitrina::Set>::extend_from(&mut self.tags, __vitrina_iter);
        self
    }
    /// Removes `member` from `tags`, and returns whether it was there.
    pub fn remove_tag<__VitrinaI: ?::core::marker::Sized>(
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
        __vitrina_f: impl ::core::ops::FnMut(&String) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        G: ::vitrina::Set<Member = String>,
    {
        <G as ::vitrina::Set>::retain(&mut self.tags, __vitrina_f);
        self
    }
}
