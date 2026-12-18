pub struct S<'a, K, V, C> {
    tags: Option<C>,
    scores: Option<BTreeMap<&'a str, V>>,
    flags: Option<BTreeSet<K>>,
}
impl<'a, K, V, C> S<'a, K, V, C> {
    /// Applies `f` to `tags` when present, returning `None` when absent.
    pub fn tags_map<'__vitrina, __VitrinaR, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::option::Option<__VitrinaR>
    where
        Option<C>: ::vitrina::OptionalSequence,
        <Option<C> as ::vitrina::OptionalSequence>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<C> as ::vitrina::OptionalSequence>::Collection,
        ) -> __VitrinaR,
    {
        <Option<C> as ::vitrina::OptionalSequence>::map(&self.tags, __vitrina_f)
    }
    /// Applies `f` to `tags` when present, or returns `default`.
    pub fn tags_map_or<'__vitrina, __VitrinaR, __VitrinaF>(
        &'__vitrina self,
        __vitrina_default: __VitrinaR,
        __vitrina_f: __VitrinaF,
    ) -> __VitrinaR
    where
        Option<C>: ::vitrina::OptionalSequence,
        <Option<C> as ::vitrina::OptionalSequence>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<C> as ::vitrina::OptionalSequence>::Collection,
        ) -> __VitrinaR,
    {
        <Option<C> as ::vitrina::OptionalSequence>::map_or(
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
        Option<C>: ::vitrina::OptionalSequence,
        <Option<C> as ::vitrina::OptionalSequence>::Collection: '__vitrina,
        __VitrinaD: ::core::ops::FnOnce() -> __VitrinaR,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<C> as ::vitrina::OptionalSequence>::Collection,
        ) -> __VitrinaR,
    {
        <Option<C> as ::vitrina::OptionalSequence>::map_or_else(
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
        Option<C>: ::vitrina::OptionalSequence,
        <Option<C> as ::vitrina::OptionalSequence>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<C> as ::vitrina::OptionalSequence>::Collection,
        ) -> ::core::primitive::bool,
    {
        <Option<C> as ::vitrina::OptionalSequence>::is_some_and(&self.tags, __vitrina_f)
    }
    /// Returns whether `tags` is absent or satisfies `f`.
    pub fn tags_is_none_or<'__vitrina, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::primitive::bool
    where
        Option<C>: ::vitrina::OptionalSequence,
        <Option<C> as ::vitrina::OptionalSequence>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<C> as ::vitrina::OptionalSequence>::Collection,
        ) -> ::core::primitive::bool,
    {
        <Option<C> as ::vitrina::OptionalSequence>::is_none_or(&self.tags, __vitrina_f)
    }
    /// Maps every element of `tags` with `f` into `B`, preserving `None` vs `Some`.
    pub fn tags_map_into<'__vitrina, __VitrinaB, __VitrinaU, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::option::Option<__VitrinaB>
    where
        Option<C>: ::vitrina::OptionalSequence,
        <Option<C> as ::vitrina::OptionalSequence>::Collection: '__vitrina,
        ::vitrina::Item<
            <Option<C> as ::vitrina::OptionalSequence>::Collection,
        >: '__vitrina,
        __VitrinaF: ::core::ops::FnMut(
            &'__vitrina ::vitrina::Item<
                <Option<C> as ::vitrina::OptionalSequence>::Collection,
            >,
        ) -> __VitrinaU,
        __VitrinaB: ::core::iter::FromIterator<__VitrinaU>,
    {
        <Option<C> as ::vitrina::OptionalSequence>::map_into(&self.tags, __vitrina_f)
    }
    /// Returns `tags` as a slice, or an empty slice when absent.
    pub fn tags_or_empty(
        &self,
    ) -> &[::vitrina::Item<<Option<C> as ::vitrina::OptionalSequence>::Collection>]
    where
        Option<C>: ::vitrina::OptionalSequence,
    {
        <Option<C> as ::vitrina::OptionalSequence>::or_empty(&self.tags)
    }
    /// Borrows `tags` when present, or returns `None`.
    pub fn tags_as_deref(
        &self,
    ) -> ::core::option::Option<
        &[::vitrina::Item<<Option<C> as ::vitrina::OptionalSequence>::Collection>],
    >
    where
        Option<C>: ::vitrina::OptionalSequence,
    {
        <Option<C> as ::vitrina::OptionalSequence>::as_deref(&self.tags)
    }
    /// Returns whether `tags` is absent or empty.
    pub fn tags_is_none_or_empty(&self) -> ::core::primitive::bool
    where
        Option<C>: ::vitrina::OptionalSequence,
    {
        <Option<C> as ::vitrina::OptionalSequence>::is_none_or_empty(&self.tags)
    }
    /// Applies `f` to `scores` when present, returning `None` when absent.
    pub fn scores_map<'__vitrina, __VitrinaR, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::option::Option<__VitrinaR>
    where
        Option<BTreeMap<&'a str, V>>: ::vitrina::OptionalMapping,
        <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<
                BTreeMap<&'a str, V>,
            > as ::vitrina::OptionalMapping>::Collection,
        ) -> __VitrinaR,
    {
        <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::map(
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
        Option<BTreeMap<&'a str, V>>: ::vitrina::OptionalMapping,
        <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<
                BTreeMap<&'a str, V>,
            > as ::vitrina::OptionalMapping>::Collection,
        ) -> __VitrinaR,
    {
        <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::map_or(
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
        Option<BTreeMap<&'a str, V>>: ::vitrina::OptionalMapping,
        <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::Collection: '__vitrina,
        __VitrinaD: ::core::ops::FnOnce() -> __VitrinaR,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<
                BTreeMap<&'a str, V>,
            > as ::vitrina::OptionalMapping>::Collection,
        ) -> __VitrinaR,
    {
        <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::map_or_else(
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
        Option<BTreeMap<&'a str, V>>: ::vitrina::OptionalMapping,
        <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<
                BTreeMap<&'a str, V>,
            > as ::vitrina::OptionalMapping>::Collection,
        ) -> ::core::primitive::bool,
    {
        <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::is_some_and(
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
        Option<BTreeMap<&'a str, V>>: ::vitrina::OptionalMapping,
        <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<
                BTreeMap<&'a str, V>,
            > as ::vitrina::OptionalMapping>::Collection,
        ) -> ::core::primitive::bool,
    {
        <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::is_none_or(
            &self.scores,
            __vitrina_f,
        )
    }
    /// Edits every element of `scores` in place when present, doing nothing when absent.
    pub fn scores_map_each<__VitrinaF>(&mut self, __vitrina_f: __VitrinaF) -> &mut Self
    where
        Option<BTreeMap<&'a str, V>>: ::vitrina::OptionalMapping,
        __VitrinaF: ::core::ops::FnMut(
            &::vitrina::Key<
                <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::Collection,
            >,
            &mut ::vitrina::Value<
                <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::Collection,
            >,
        ),
    {
        <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::map_each(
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
        Option<BTreeMap<&'a str, V>>: ::vitrina::OptionalMapping,
        <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::Collection: '__vitrina,
        ::vitrina::Key<
            <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::Collection,
        >: '__vitrina,
        ::vitrina::Value<
            <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::Collection,
        >: '__vitrina,
        &'__vitrina <Option<
            BTreeMap<&'a str, V>,
        > as ::vitrina::OptionalMapping>::Collection: ::core::iter::IntoIterator<
            Item = (
                &'__vitrina ::vitrina::Key<
                    <Option<
                        BTreeMap<&'a str, V>,
                    > as ::vitrina::OptionalMapping>::Collection,
                >,
                &'__vitrina ::vitrina::Value<
                    <Option<
                        BTreeMap<&'a str, V>,
                    > as ::vitrina::OptionalMapping>::Collection,
                >,
            ),
        >,
        __VitrinaF: ::core::ops::FnMut(
            &'__vitrina ::vitrina::Key<
                <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::Collection,
            >,
            &'__vitrina ::vitrina::Value<
                <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::Collection,
            >,
        ) -> __VitrinaU,
        __VitrinaB: ::core::iter::FromIterator<__VitrinaU>,
    {
        <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::map_into(
            &self.scores,
            __vitrina_f,
        )
    }
    /// Borrows `scores` when present, or returns `None`.
    pub fn scores_as_deref(
        &self,
    ) -> ::core::option::Option<
        &<Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::Collection,
    >
    where
        Option<BTreeMap<&'a str, V>>: ::vitrina::OptionalMapping,
    {
        <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::as_deref(
            &self.scores,
        )
    }
    /// Inserts an empty collection into `scores` if absent and returns a mutable borrow.
    pub fn scores_or_insert_default(
        &mut self,
    ) -> &mut <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::Collection
    where
        Option<BTreeMap<&'a str, V>>: ::vitrina::OptionalMapping,
        <Option<
            BTreeMap<&'a str, V>,
        > as ::vitrina::OptionalMapping>::Collection: ::core::default::Default,
    {
        <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::or_insert_default(
            &mut self.scores,
        )
    }
    /// Returns whether `scores` is absent or empty.
    pub fn scores_is_none_or_empty(&self) -> ::core::primitive::bool
    where
        Option<BTreeMap<&'a str, V>>: ::vitrina::OptionalMapping,
    {
        <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::is_none_or_empty(
            &self.scores,
        )
    }
    /// Sets `scores` to `None`.
    pub fn scores_set_none(&mut self) -> &mut Self
    where
        Option<BTreeMap<&'a str, V>>: ::vitrina::OptionalMapping,
    {
        <Option<BTreeMap<&'a str, V>> as ::vitrina::OptionalMapping>::set_none(
            &mut self.scores,
        );
        self
    }
    /// Applies `f` to `flags` when present, returning `None` when absent.
    pub fn flags_map<'__vitrina, __VitrinaR, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::option::Option<__VitrinaR>
    where
        Option<BTreeSet<K>>: ::vitrina::OptionalSet,
        <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::Collection,
        ) -> __VitrinaR,
    {
        <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::map(&self.flags, __vitrina_f)
    }
    /// Applies `f` to `flags` when present, or returns `default`.
    pub fn flags_map_or<'__vitrina, __VitrinaR, __VitrinaF>(
        &'__vitrina self,
        __vitrina_default: __VitrinaR,
        __vitrina_f: __VitrinaF,
    ) -> __VitrinaR
    where
        Option<BTreeSet<K>>: ::vitrina::OptionalSet,
        <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::Collection,
        ) -> __VitrinaR,
    {
        <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::map_or(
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
        Option<BTreeSet<K>>: ::vitrina::OptionalSet,
        <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::Collection: '__vitrina,
        __VitrinaD: ::core::ops::FnOnce() -> __VitrinaR,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::Collection,
        ) -> __VitrinaR,
    {
        <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::map_or_else(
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
        Option<BTreeSet<K>>: ::vitrina::OptionalSet,
        <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::Collection,
        ) -> ::core::primitive::bool,
    {
        <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::is_some_and(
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
        Option<BTreeSet<K>>: ::vitrina::OptionalSet,
        <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::Collection: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::Collection,
        ) -> ::core::primitive::bool,
    {
        <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::is_none_or(
            &self.flags,
            __vitrina_f,
        )
    }
    /// Maps every element of `flags` with `f` into `B`, preserving `None` vs `Some`.
    pub fn flags_map_into<'__vitrina, __VitrinaB, __VitrinaU, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::option::Option<__VitrinaB>
    where
        Option<BTreeSet<K>>: ::vitrina::OptionalSet,
        <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::Collection: '__vitrina,
        ::vitrina::Member<
            <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::Collection,
        >: '__vitrina,
        &'__vitrina <Option<
            BTreeSet<K>,
        > as ::vitrina::OptionalSet>::Collection: ::core::iter::IntoIterator<
            Item = &'__vitrina ::vitrina::Member<
                <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::Collection,
            >,
        >,
        __VitrinaF: ::core::ops::FnMut(
            &'__vitrina ::vitrina::Member<
                <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::Collection,
            >,
        ) -> __VitrinaU,
        __VitrinaB: ::core::iter::FromIterator<__VitrinaU>,
    {
        <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::map_into(&self.flags, __vitrina_f)
    }
    /// Borrows `flags` when present, or returns `None`.
    pub fn flags_as_deref(
        &self,
    ) -> ::core::option::Option<
        &<Option<BTreeSet<K>> as ::vitrina::OptionalSet>::Collection,
    >
    where
        Option<BTreeSet<K>>: ::vitrina::OptionalSet,
    {
        <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::as_deref(&self.flags)
    }
    /// Inserts an empty collection into `flags` if absent and returns a mutable borrow.
    pub fn flags_or_insert_default(
        &mut self,
    ) -> &mut <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::Collection
    where
        Option<BTreeSet<K>>: ::vitrina::OptionalSet,
        <Option<
            BTreeSet<K>,
        > as ::vitrina::OptionalSet>::Collection: ::core::default::Default,
    {
        <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::or_insert_default(&mut self.flags)
    }
    /// Returns whether `flags` is absent or empty.
    pub fn flags_is_none_or_empty(&self) -> ::core::primitive::bool
    where
        Option<BTreeSet<K>>: ::vitrina::OptionalSet,
    {
        <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::is_none_or_empty(&self.flags)
    }
    /// Sets `flags` to `None`.
    pub fn flags_set_none(&mut self) -> &mut Self
    where
        Option<BTreeSet<K>>: ::vitrina::OptionalSet,
    {
        <Option<BTreeSet<K>> as ::vitrina::OptionalSet>::set_none(&mut self.flags);
        self
    }
}
