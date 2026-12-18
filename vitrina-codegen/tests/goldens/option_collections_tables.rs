pub struct S {
    tags: Option<Vec<String>>,
    scores: Option<BTreeMap<String, u32>>,
    flags: Option<BTreeSet<String>>,
}
impl S {
    /// Clears `tags`.
    pub fn clear_tags(&mut self) -> &mut Self {
        <Option<Vec<String>> as ::vitrina::Sequence>::truncate(&mut self.tags, 0);
        self
    }
    /// Clears `tags` and returns `self`.
    #[must_use]
    pub fn without_tags(mut self) -> Self {
        <Option<Vec<String>> as ::vitrina::Sequence>::truncate(&mut self.tags, 0);
        self
    }
    /// Takes `tags` out, leaving its default value.
    pub fn take_tags(&mut self) -> Option<Vec<String>> {
        ::core::mem::take(&mut self.tags)
    }
    /// Returns the number of items in `tags`.
    pub fn tags_len(&self) -> ::core::primitive::usize {
        <[::vitrina::Item<Option<Vec<String>>>]>::len(
            <Option<Vec<String>> as ::vitrina::Sequence>::as_slice(&self.tags),
        )
    }
    /// Returns whether `tags` is empty.
    pub fn tags_is_empty(&self) -> ::core::primitive::bool {
        <[::vitrina::Item<Option<Vec<String>>>]>::is_empty(
            <Option<Vec<String>> as ::vitrina::Sequence>::as_slice(&self.tags),
        )
    }
    /// Returns the item of `tags` at `index`, if any.
    pub fn tag_at(
        &self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::core::option::Option<&::vitrina::Item<Option<Vec<String>>>> {
        <[::vitrina::Item<Option<Vec<String>>>]>::get(
            <Option<Vec<String>> as ::vitrina::Sequence>::as_slice(&self.tags),
            __vitrina_index,
        )
    }
    /// Returns the item of `tags` at `index`, mutably, if any.
    pub fn tag_at_mut(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::core::option::Option<&mut ::vitrina::Item<Option<Vec<String>>>> {
        <[::vitrina::Item<Option<Vec<String>>>]>::get_mut(
            <Option<Vec<String>> as ::vitrina::Sequence>::as_mut_slice(&mut self.tags),
            __vitrina_index,
        )
    }
    /// Returns whether `tags` contains `value`.
    pub fn contains_tag<__VitrinaI>(
        &self,
        __vitrina_value: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        Option<Vec<String>>: ::vitrina::__private::SequenceContains<__VitrinaI>,
    {
        <Option<
            Vec<String>,
        > as ::vitrina::__private::SequenceContains<
            __VitrinaI,
        >>::contains(&self.tags, __vitrina_value)
    }
    /// Returns an iterator over the items of `tags`.
    pub fn tags_iter(
        &self,
    ) -> ::core::slice::Iter<'_, ::vitrina::Item<Option<Vec<String>>>> {
        <[::vitrina::Item<Option<Vec<String>>>]>::iter(
            <Option<Vec<String>> as ::vitrina::Sequence>::as_slice(&self.tags),
        )
    }
    /// Returns a mutable iterator over the items of `tags`.
    pub fn tags_iter_mut(
        &mut self,
    ) -> ::core::slice::IterMut<'_, ::vitrina::Item<Option<Vec<String>>>> {
        <[::vitrina::Item<Option<Vec<String>>>]>::iter_mut(
            <Option<Vec<String>> as ::vitrina::Sequence>::as_mut_slice(&mut self.tags),
        )
    }
    /// Appends `value` to `tags`.
    pub fn push_tag(
        &mut self,
        __vitrina_value: ::vitrina::Item<Option<Vec<String>>>,
    ) -> &mut Self {
        <Option<Vec<String>> as ::vitrina::Sequence>::push(
            &mut self.tags,
            __vitrina_value,
        );
        self
    }
    /// Appends `value` to `tags` and returns `self`.
    #[must_use]
    pub fn with_tag(
        mut self,
        __vitrina_value: ::vitrina::Item<Option<Vec<String>>>,
    ) -> Self {
        <Option<Vec<String>> as ::vitrina::Sequence>::push(
            &mut self.tags,
            __vitrina_value,
        );
        self
    }
    /// Appends every item of `iter` to `tags`.
    pub fn tags_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = ::vitrina::Item<Option<Vec<String>>>,
        >,
    ) -> &mut Self {
        <Option<Vec<String>> as ::vitrina::Sequence>::extend_from(
            &mut self.tags,
            __vitrina_iter,
        );
        self
    }
    /// Inserts `value` into `tags` at `index`.
    pub fn insert_tag(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
        __vitrina_value: ::vitrina::Item<Option<Vec<String>>>,
    ) -> &mut Self {
        <Option<Vec<String>> as ::vitrina::Sequence>::insert(
            &mut self.tags,
            __vitrina_index,
            __vitrina_value,
        );
        self
    }
    /// Removes and returns the item of `tags` at `index`.
    pub fn remove_tag(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::vitrina::Item<Option<Vec<String>>> {
        <Option<Vec<String>> as ::vitrina::Sequence>::remove(
            &mut self.tags,
            __vitrina_index,
        )
    }
    /// Removes and returns the last item of `tags`, if any.
    pub fn pop_tag(
        &mut self,
    ) -> ::core::option::Option<::vitrina::Item<Option<Vec<String>>>> {
        <Option<Vec<String>> as ::vitrina::Sequence>::pop(&mut self.tags)
    }
    /// Keeps only the items of `tags` for which `f` returns `true`.
    pub fn tags_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Item<Option<Vec<String>>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self {
        <Option<Vec<String>> as ::vitrina::Sequence>::retain(&mut self.tags, __vitrina_f);
        self
    }
    /// Shortens `tags` to at most `len` items.
    pub fn tags_truncate(&mut self, __vitrina_len: ::core::primitive::usize) -> &mut Self {
        <Option<Vec<String>> as ::vitrina::Sequence>::truncate(
            &mut self.tags,
            __vitrina_len,
        );
        self
    }
    /// Applies `f` to `tags` when present, returning `None` when absent.
    pub fn tags_map<'__vitrina, __VitrinaR, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::option::Option<__VitrinaR>
    where
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection,
        ) -> __VitrinaR,
    {
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::map(&self.tags, __vitrina_f)
    }
    /// Applies `f` to `tags` when present, or returns `default`.
    pub fn tags_map_or<'__vitrina, __VitrinaR, __VitrinaF>(
        &'__vitrina self,
        __vitrina_default: __VitrinaR,
        __vitrina_f: __VitrinaF,
    ) -> __VitrinaR
    where
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection,
        ) -> __VitrinaR,
    {
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::map_or(
            &self.tags,
            __vitrina_default,
            __vitrina_f,
        )
    }
    /// Applies `f` to `tags` when present, or computes a fallback with `default`.
    pub fn tags_map_or_else<'__vitrina, __VitrinaR, __VitrinaD, __VitrinaF>(
        &'__vitrina self,
        __vitrina_default: __VitrinaD,
        __vitrina_f: __VitrinaF,
    ) -> __VitrinaR
    where
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection: '__vitrina,
        __VitrinaD: ::core::ops::FnOnce() -> __VitrinaR,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection,
        ) -> __VitrinaR,
    {
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::map_or_else(
            &self.tags,
            __vitrina_default,
            __vitrina_f,
        )
    }
    /// Returns whether `tags` is present and satisfies `f`.
    pub fn tags_is_some_and<'__vitrina, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::primitive::bool
    where
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection,
        ) -> ::core::primitive::bool,
    {
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::is_some_and(
            &self.tags,
            __vitrina_f,
        )
    }
    /// Returns whether `tags` is absent or satisfies `f`.
    pub fn tags_is_none_or<'__vitrina, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::primitive::bool
    where
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection,
        ) -> ::core::primitive::bool,
    {
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::is_none_or(
            &self.tags,
            __vitrina_f,
        )
    }
    /// Applies `f` to a mutable borrow of `tags` when present, doing nothing when absent.
    pub fn tags_map_mut<'__vitrina, __VitrinaR, __VitrinaF>(
        &'__vitrina mut self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::option::Option<__VitrinaR>
    where
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina mut <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection,
        ) -> __VitrinaR,
    {
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::map_mut(
            &mut self.tags,
            __vitrina_f,
        )
    }
    /// Edits every element of `tags` in place when present, doing nothing when absent.
    pub fn tags_map_each<__VitrinaF>(&mut self, __vitrina_f: __VitrinaF) -> &mut Self
    where
        __VitrinaF: ::core::ops::FnMut(
            &mut ::vitrina::Item<
                <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection,
            >,
        ),
    {
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::map_each(
            &mut self.tags,
            __vitrina_f,
        );
        self
    }
    /// Maps every element of `tags` with `f` into `B`, preserving `None` vs `Some`.
    pub fn tags_map_into<'__vitrina, __VitrinaB, __VitrinaU, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::option::Option<__VitrinaB>
    where
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection: '__vitrina,
        ::vitrina::Item<
            <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection,
        >: '__vitrina,
        __VitrinaF: ::core::ops::FnMut(
            &'__vitrina ::vitrina::Item<
                <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection,
            >,
        ) -> __VitrinaU,
        __VitrinaB: ::core::iter::FromIterator<__VitrinaU>,
    {
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::map_into(
            &self.tags,
            __vitrina_f,
        )
    }
    /// Returns `tags` as a slice, or an empty slice when absent.
    pub fn tags_or_empty(
        &self,
    ) -> &[::vitrina::Item<
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection,
    >] {
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::or_empty(&self.tags)
    }
    /// Borrows `tags` when present, or returns `None`.
    pub fn tags_as_deref(
        &self,
    ) -> ::core::option::Option<
        &[::vitrina::Item<
            <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection,
        >],
    > {
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::as_deref(&self.tags)
    }
    /// Mutably borrows `tags` when present, returning `None` when absent.
    pub fn tags_as_deref_mut(
        &mut self,
    ) -> ::core::option::Option<
        &mut [::vitrina::Item<
            <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection,
        >],
    > {
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::as_deref_mut(&mut self.tags)
    }
    /// Inserts an empty collection into `tags` if absent and returns a mutable borrow.
    pub fn tags_or_insert_default(
        &mut self,
    ) -> &mut <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection {
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::or_insert_default(
            &mut self.tags,
        )
    }
    /// Inserts the collection computed by `f` into `tags` if absent and returns a mutable borrow.
    pub fn tags_or_insert_with<__VitrinaF>(
        &mut self,
        __vitrina_f: __VitrinaF,
    ) -> &mut <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection
    where
        __VitrinaF: ::core::ops::FnOnce() -> <Option<
            Vec<String>,
        > as ::vitrina::OptionalSequence>::Collection,
    {
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::or_insert_with(
            &mut self.tags,
            __vitrina_f,
        )
    }
    /// Returns whether `tags` is absent or empty.
    pub fn tags_is_none_or_empty(&self) -> ::core::primitive::bool {
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::is_none_or_empty(&self.tags)
    }
    /// Replaces `tags` with `Some(new)` and returns the previous value.
    pub fn tags_replace(
        &mut self,
        __vitrina_new: <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection,
    ) -> ::core::option::Option<
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::Collection,
    > {
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::replace(
            &mut self.tags,
            __vitrina_new,
        )
    }
    /// Sets `tags` to `None`.
    pub fn tags_set_none(&mut self) -> &mut Self {
        <Option<Vec<String>> as ::vitrina::OptionalSequence>::set_none(&mut self.tags);
        self
    }
    /// Clears `scores`.
    pub fn clear_scores(&mut self) -> &mut Self {
        <Option<BTreeMap<String, u32>> as ::vitrina::Mapping>::clear(&mut self.scores);
        self
    }
    /// Clears `scores` and returns `self`.
    #[must_use]
    pub fn without_scores(mut self) -> Self {
        <Option<BTreeMap<String, u32>> as ::vitrina::Mapping>::clear(&mut self.scores);
        self
    }
    /// Takes `scores` out, leaving its default value.
    pub fn take_scores(&mut self) -> Option<BTreeMap<String, u32>> {
        <Option<BTreeMap<String, u32>> as ::vitrina::__private::TakeDefault>::take_default(
            &mut self.scores,
        )
    }
    /// Returns the number of entries in `scores`.
    pub fn scores_len(&self) -> ::core::primitive::usize {
        <Option<BTreeMap<String, u32>> as ::vitrina::Mapping>::len(&self.scores)
    }
    /// Returns whether `scores` has no entry.
    pub fn scores_is_empty(&self) -> ::core::primitive::bool {
        <Option<BTreeMap<String, u32>> as ::vitrina::Mapping>::is_empty(&self.scores)
    }
    /// Returns the value under `key` in `scores`, if any.
    pub fn get_score<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&::vitrina::Value<Option<BTreeMap<String, u32>>>>
    where
        Option<BTreeMap<String, u32>>: ::vitrina::MapLookup<__VitrinaI>,
    {
        <Option<
            BTreeMap<String, u32>,
        > as ::vitrina::MapLookup<__VitrinaI>>::get(&self.scores, __vitrina_key)
    }
    /// Returns the value under `key` in `scores`, mutably, if any.
    pub fn get_score_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut ::vitrina::Value<Option<BTreeMap<String, u32>>>>
    where
        Option<BTreeMap<String, u32>>: ::vitrina::MapLookup<__VitrinaI>,
    {
        <Option<
            BTreeMap<String, u32>,
        > as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.scores, __vitrina_key)
    }
    /// Returns whether `scores` has an entry under `key`.
    pub fn contains_score<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        Option<BTreeMap<String, u32>>: ::vitrina::MapLookup<__VitrinaI>,
    {
        <Option<
            BTreeMap<String, u32>,
        > as ::vitrina::MapLookup<__VitrinaI>>::contains_key(&self.scores, __vitrina_key)
    }
    /// Inserts `value` under `key` in `scores`, and returns the value it replaces, if any.
    pub fn insert_score(
        &mut self,
        __vitrina_key: ::vitrina::Key<Option<BTreeMap<String, u32>>>,
        __vitrina_value: ::vitrina::Value<Option<BTreeMap<String, u32>>>,
    ) -> ::core::option::Option<::vitrina::Value<Option<BTreeMap<String, u32>>>> {
        <Option<BTreeMap<String, u32>> as ::vitrina::Mapping>::insert(
            &mut self.scores,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Inserts `value` under `key` in `scores` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_score(
        mut self,
        __vitrina_key: ::vitrina::Key<Option<BTreeMap<String, u32>>>,
        __vitrina_value: ::vitrina::Value<Option<BTreeMap<String, u32>>>,
    ) -> Self {
        <Option<BTreeMap<String, u32>> as ::vitrina::Mapping>::insert(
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
            Item = (
                ::vitrina::Key<Option<BTreeMap<String, u32>>>,
                ::vitrina::Value<Option<BTreeMap<String, u32>>>,
            ),
        >,
    ) -> &mut Self {
        <Option<BTreeMap<String, u32>> as ::vitrina::Mapping>::extend_from(
            &mut self.scores,
            __vitrina_iter,
        );
        self
    }
    /// Removes the entry under `key` from `scores`, and returns its value, if any.
    pub fn remove_score<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<Option<BTreeMap<String, u32>>>>
    where
        Option<BTreeMap<String, u32>>: ::vitrina::MapLookup<__VitrinaI>,
    {
        <Option<
            BTreeMap<String, u32>,
        > as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.scores, __vitrina_key)
    }
    /// Keeps only the entries of `scores` for which `f` returns `true`.
    pub fn scores_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<Option<BTreeMap<String, u32>>>,
            &mut ::vitrina::Value<Option<BTreeMap<String, u32>>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self {
        <Option<BTreeMap<String, u32>> as ::vitrina::Mapping>::retain(
            &mut self.scores,
            __vitrina_f,
        );
        self
    }
    /// Applies `f` to `scores` when present, returning `None` when absent.
    pub fn scores_map<'__vitrina, __VitrinaR, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::option::Option<__VitrinaR>
    where
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<
                BTreeMap<String, u32>,
            > as ::vitrina::OptionalMapping>::Collection,
        ) -> __VitrinaR,
    {
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::map(
            &self.scores,
            __vitrina_f,
        )
    }
    /// Applies `f` to `scores` when present, or returns `default`.
    pub fn scores_map_or<'__vitrina, __VitrinaR, __VitrinaF>(
        &'__vitrina self,
        __vitrina_default: __VitrinaR,
        __vitrina_f: __VitrinaF,
    ) -> __VitrinaR
    where
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<
                BTreeMap<String, u32>,
            > as ::vitrina::OptionalMapping>::Collection,
        ) -> __VitrinaR,
    {
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::map_or(
            &self.scores,
            __vitrina_default,
            __vitrina_f,
        )
    }
    /// Applies `f` to `scores` when present, or computes a fallback with `default`.
    pub fn scores_map_or_else<'__vitrina, __VitrinaR, __VitrinaD, __VitrinaF>(
        &'__vitrina self,
        __vitrina_default: __VitrinaD,
        __vitrina_f: __VitrinaF,
    ) -> __VitrinaR
    where
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::Collection: '__vitrina,
        __VitrinaD: ::core::ops::FnOnce() -> __VitrinaR,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<
                BTreeMap<String, u32>,
            > as ::vitrina::OptionalMapping>::Collection,
        ) -> __VitrinaR,
    {
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::map_or_else(
            &self.scores,
            __vitrina_default,
            __vitrina_f,
        )
    }
    /// Returns whether `scores` is present and satisfies `f`.
    pub fn scores_is_some_and<'__vitrina, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::primitive::bool
    where
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<
                BTreeMap<String, u32>,
            > as ::vitrina::OptionalMapping>::Collection,
        ) -> ::core::primitive::bool,
    {
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::is_some_and(
            &self.scores,
            __vitrina_f,
        )
    }
    /// Returns whether `scores` is absent or satisfies `f`.
    pub fn scores_is_none_or<'__vitrina, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::primitive::bool
    where
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<
                BTreeMap<String, u32>,
            > as ::vitrina::OptionalMapping>::Collection,
        ) -> ::core::primitive::bool,
    {
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::is_none_or(
            &self.scores,
            __vitrina_f,
        )
    }
    /// Applies `f` to a mutable borrow of `scores` when present, doing nothing when absent.
    pub fn scores_map_mut<'__vitrina, __VitrinaR, __VitrinaF>(
        &'__vitrina mut self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::option::Option<__VitrinaR>
    where
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina mut <Option<
                BTreeMap<String, u32>,
            > as ::vitrina::OptionalMapping>::Collection,
        ) -> __VitrinaR,
    {
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::map_mut(
            &mut self.scores,
            __vitrina_f,
        )
    }
    /// Edits every element of `scores` in place when present, doing nothing when absent.
    pub fn scores_map_each<__VitrinaF>(&mut self, __vitrina_f: __VitrinaF) -> &mut Self
    where
        __VitrinaF: ::core::ops::FnMut(
            &::vitrina::Key<
                <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::Collection,
            >,
            &mut ::vitrina::Value<
                <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::Collection,
            >,
        ),
    {
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::map_each(
            &mut self.scores,
            __vitrina_f,
        );
        self
    }
    /// Maps every element of `scores` with `f` into `B`, preserving `None` vs `Some`.
    pub fn scores_map_into<'__vitrina, __VitrinaB, __VitrinaU, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::option::Option<__VitrinaB>
    where
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::Collection: '__vitrina,
        ::vitrina::Key<
            <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::Collection,
        >: '__vitrina,
        ::vitrina::Value<
            <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::Collection,
        >: '__vitrina,
        &'__vitrina <Option<
            BTreeMap<String, u32>,
        > as ::vitrina::OptionalMapping>::Collection: ::core::iter::IntoIterator<
            Item = (
                &'__vitrina ::vitrina::Key<
                    <Option<
                        BTreeMap<String, u32>,
                    > as ::vitrina::OptionalMapping>::Collection,
                >,
                &'__vitrina ::vitrina::Value<
                    <Option<
                        BTreeMap<String, u32>,
                    > as ::vitrina::OptionalMapping>::Collection,
                >,
            ),
        >,
        __VitrinaF: ::core::ops::FnMut(
            &'__vitrina ::vitrina::Key<
                <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::Collection,
            >,
            &'__vitrina ::vitrina::Value<
                <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::Collection,
            >,
        ) -> __VitrinaU,
        __VitrinaB: ::core::iter::FromIterator<__VitrinaU>,
    {
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::map_into(
            &self.scores,
            __vitrina_f,
        )
    }
    /// Borrows `scores` when present, or returns `None`.
    pub fn scores_as_deref(
        &self,
    ) -> ::core::option::Option<
        &<Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::Collection,
    > {
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::as_deref(
            &self.scores,
        )
    }
    /// Mutably borrows `scores` when present, returning `None` when absent.
    pub fn scores_as_deref_mut(
        &mut self,
    ) -> ::core::option::Option<
        &mut <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::Collection,
    > {
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::as_deref_mut(
            &mut self.scores,
        )
    }
    /// Inserts an empty collection into `scores` if absent and returns a mutable borrow.
    pub fn scores_or_insert_default(
        &mut self,
    ) -> &mut <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::Collection {
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::or_insert_default(
            &mut self.scores,
        )
    }
    /// Inserts the collection computed by `f` into `scores` if absent and returns a mutable borrow.
    pub fn scores_or_insert_with<__VitrinaF>(
        &mut self,
        __vitrina_f: __VitrinaF,
    ) -> &mut <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::Collection
    where
        __VitrinaF: ::core::ops::FnOnce() -> <Option<
            BTreeMap<String, u32>,
        > as ::vitrina::OptionalMapping>::Collection,
    {
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::or_insert_with(
            &mut self.scores,
            __vitrina_f,
        )
    }
    /// Returns whether `scores` is absent or empty.
    pub fn scores_is_none_or_empty(&self) -> ::core::primitive::bool {
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::is_none_or_empty(
            &self.scores,
        )
    }
    /// Replaces `scores` with `Some(new)` and returns the previous value.
    pub fn scores_replace(
        &mut self,
        __vitrina_new: <Option<
            BTreeMap<String, u32>,
        > as ::vitrina::OptionalMapping>::Collection,
    ) -> ::core::option::Option<
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::Collection,
    > {
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::replace(
            &mut self.scores,
            __vitrina_new,
        )
    }
    /// Sets `scores` to `None`.
    pub fn scores_set_none(&mut self) -> &mut Self {
        <Option<BTreeMap<String, u32>> as ::vitrina::OptionalMapping>::set_none(
            &mut self.scores,
        );
        self
    }
    /// Clears `flags`.
    pub fn clear_flags(&mut self) -> &mut Self {
        <Option<BTreeSet<String>> as ::vitrina::Set>::clear(&mut self.flags);
        self
    }
    /// Clears `flags` and returns `self`.
    #[must_use]
    pub fn without_flags(mut self) -> Self {
        <Option<BTreeSet<String>> as ::vitrina::Set>::clear(&mut self.flags);
        self
    }
    /// Takes `flags` out, leaving its default value.
    pub fn take_flags(&mut self) -> Option<BTreeSet<String>> {
        <Option<BTreeSet<String>> as ::vitrina::__private::TakeDefault>::take_default(
            &mut self.flags,
        )
    }
    /// Returns the number of members of `flags`.
    pub fn flags_len(&self) -> ::core::primitive::usize {
        <Option<BTreeSet<String>> as ::vitrina::Set>::len(&self.flags)
    }
    /// Returns whether `flags` has no member.
    pub fn flags_is_empty(&self) -> ::core::primitive::bool {
        <Option<BTreeSet<String>> as ::vitrina::Set>::is_empty(&self.flags)
    }
    /// Returns whether `flags` holds `member`.
    pub fn contains_flag<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        Option<BTreeSet<String>>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <Option<
            BTreeSet<String>,
        > as ::vitrina::SetLookup<__VitrinaI>>::contains(&self.flags, __vitrina_member)
    }
    /// Adds `member` to `flags`, and returns whether it was not there.
    pub fn insert_flag(
        &mut self,
        __vitrina_member: ::vitrina::Member<Option<BTreeSet<String>>>,
    ) -> ::core::primitive::bool {
        <Option<BTreeSet<String>> as ::vitrina::Set>::insert(
            &mut self.flags,
            __vitrina_member,
        )
    }
    /// Adds `member` to `flags` and returns `self`.
    #[must_use]
    pub fn with_flag(
        mut self,
        __vitrina_member: ::vitrina::Member<Option<BTreeSet<String>>>,
    ) -> Self {
        <Option<BTreeSet<String>> as ::vitrina::Set>::insert(
            &mut self.flags,
            __vitrina_member,
        );
        self
    }
    /// Adds every member of `iter` to `flags`.
    pub fn flags_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = ::vitrina::Member<Option<BTreeSet<String>>>,
        >,
    ) -> &mut Self {
        <Option<BTreeSet<String>> as ::vitrina::Set>::extend_from(
            &mut self.flags,
            __vitrina_iter,
        );
        self
    }
    /// Removes `member` from `flags`, and returns whether it was there.
    pub fn remove_flag<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        Option<BTreeSet<String>>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <Option<
            BTreeSet<String>,
        > as ::vitrina::SetLookup<__VitrinaI>>::remove(&mut self.flags, __vitrina_member)
    }
    /// Keeps only the members of `flags` for which `f` returns `true`.
    pub fn flags_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<Option<BTreeSet<String>>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self {
        <Option<BTreeSet<String>> as ::vitrina::Set>::retain(&mut self.flags, __vitrina_f);
        self
    }
    /// Applies `f` to `flags` when present, returning `None` when absent.
    pub fn flags_map<'__vitrina, __VitrinaR, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::option::Option<__VitrinaR>
    where
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection,
        ) -> __VitrinaR,
    {
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::map(&self.flags, __vitrina_f)
    }
    /// Applies `f` to `flags` when present, or returns `default`.
    pub fn flags_map_or<'__vitrina, __VitrinaR, __VitrinaF>(
        &'__vitrina self,
        __vitrina_default: __VitrinaR,
        __vitrina_f: __VitrinaF,
    ) -> __VitrinaR
    where
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection,
        ) -> __VitrinaR,
    {
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::map_or(
            &self.flags,
            __vitrina_default,
            __vitrina_f,
        )
    }
    /// Applies `f` to `flags` when present, or computes a fallback with `default`.
    pub fn flags_map_or_else<'__vitrina, __VitrinaR, __VitrinaD, __VitrinaF>(
        &'__vitrina self,
        __vitrina_default: __VitrinaD,
        __vitrina_f: __VitrinaF,
    ) -> __VitrinaR
    where
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection: '__vitrina,
        __VitrinaD: ::core::ops::FnOnce() -> __VitrinaR,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection,
        ) -> __VitrinaR,
    {
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::map_or_else(
            &self.flags,
            __vitrina_default,
            __vitrina_f,
        )
    }
    /// Returns whether `flags` is present and satisfies `f`.
    pub fn flags_is_some_and<'__vitrina, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::primitive::bool
    where
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection,
        ) -> ::core::primitive::bool,
    {
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::is_some_and(
            &self.flags,
            __vitrina_f,
        )
    }
    /// Returns whether `flags` is absent or satisfies `f`.
    pub fn flags_is_none_or<'__vitrina, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::primitive::bool
    where
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection,
        ) -> ::core::primitive::bool,
    {
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::is_none_or(
            &self.flags,
            __vitrina_f,
        )
    }
    /// Applies `f` to a mutable borrow of `flags` when present, doing nothing when absent.
    pub fn flags_map_mut<'__vitrina, __VitrinaR, __VitrinaF>(
        &'__vitrina mut self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::option::Option<__VitrinaR>
    where
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina mut <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection,
        ) -> __VitrinaR,
    {
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::map_mut(
            &mut self.flags,
            __vitrina_f,
        )
    }
    /// Maps every element of `flags` with `f` into `B`, preserving `None` vs `Some`.
    pub fn flags_map_into<'__vitrina, __VitrinaB, __VitrinaU, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::option::Option<__VitrinaB>
    where
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection: '__vitrina,
        ::vitrina::Member<
            <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection,
        >: '__vitrina,
        &'__vitrina <Option<
            BTreeSet<String>,
        > as ::vitrina::OptionalSet>::Collection: ::core::iter::IntoIterator<
            Item = &'__vitrina ::vitrina::Member<
                <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection,
            >,
        >,
        __VitrinaF: ::core::ops::FnMut(
            &'__vitrina ::vitrina::Member<
                <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection,
            >,
        ) -> __VitrinaU,
        __VitrinaB: ::core::iter::FromIterator<__VitrinaU>,
    {
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::map_into(
            &self.flags,
            __vitrina_f,
        )
    }
    /// Borrows `flags` when present, or returns `None`.
    pub fn flags_as_deref(
        &self,
    ) -> ::core::option::Option<
        &<Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection,
    > {
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::as_deref(&self.flags)
    }
    /// Mutably borrows `flags` when present, returning `None` when absent.
    pub fn flags_as_deref_mut(
        &mut self,
    ) -> ::core::option::Option<
        &mut <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection,
    > {
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::as_deref_mut(&mut self.flags)
    }
    /// Inserts an empty collection into `flags` if absent and returns a mutable borrow.
    pub fn flags_or_insert_default(
        &mut self,
    ) -> &mut <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection {
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::or_insert_default(
            &mut self.flags,
        )
    }
    /// Inserts the collection computed by `f` into `flags` if absent and returns a mutable borrow.
    pub fn flags_or_insert_with<__VitrinaF>(
        &mut self,
        __vitrina_f: __VitrinaF,
    ) -> &mut <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection
    where
        __VitrinaF: ::core::ops::FnOnce() -> <Option<
            BTreeSet<String>,
        > as ::vitrina::OptionalSet>::Collection,
    {
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::or_insert_with(
            &mut self.flags,
            __vitrina_f,
        )
    }
    /// Returns whether `flags` is absent or empty.
    pub fn flags_is_none_or_empty(&self) -> ::core::primitive::bool {
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::is_none_or_empty(&self.flags)
    }
    /// Replaces `flags` with `Some(new)` and returns the previous value.
    pub fn flags_replace(
        &mut self,
        __vitrina_new: <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection,
    ) -> ::core::option::Option<
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::Collection,
    > {
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::replace(
            &mut self.flags,
            __vitrina_new,
        )
    }
    /// Sets `flags` to `None`.
    pub fn flags_set_none(&mut self) -> &mut Self {
        <Option<BTreeSet<String>> as ::vitrina::OptionalSet>::set_none(&mut self.flags);
        self
    }
}
