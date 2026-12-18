pub struct S<T>
where
    BTreeMap<[u8; !(usize::MAX)], fn(&str)>: ::vitrina::Mapping,
    BTreeMap<[u8; self::T], fn(&str)>: ::vitrina::Mapping,
{
    negated: BTreeMap<[u8; !(usize::MAX)], fn(&str)>,
    qualified: BTreeMap<[u8; self::T], fn(&str)>,
    marker: ::core::marker::PhantomData<T>,
}
impl<T> S<T>
where
    BTreeMap<[u8; !(usize::MAX)], fn(&str)>: ::vitrina::Mapping,
    BTreeMap<[u8; self::T], fn(&str)>: ::vitrina::Mapping,
{
    /// Clears `negated`.
    pub fn clear_negated(&mut self) -> &mut Self {
        <BTreeMap<
            [u8; !(usize::MAX)],
            fn(&str),
        > as ::vitrina::Mapping>::clear(&mut self.negated);
        self
    }
    /// Clears `negated` and returns `self`.
    #[must_use]
    pub fn without_negated(mut self) -> Self
    where
        Self: ::core::marker::Sized,
    {
        <BTreeMap<
            [u8; !(usize::MAX)],
            fn(&str),
        > as ::vitrina::Mapping>::clear(&mut self.negated);
        self
    }
    /// Takes `negated` out, leaving its default value.
    pub fn take_negated(&mut self) -> BTreeMap<[u8; !(usize::MAX)], fn(&str)> {
        <BTreeMap<
            [u8; !(usize::MAX)],
            fn(&str),
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.negated)
    }
    /// Returns the number of entries in `negated`.
    pub fn negated_len(&self) -> ::core::primitive::usize {
        <BTreeMap<
            [u8; !(usize::MAX)],
            fn(&str),
        > as ::vitrina::Mapping>::len(&self.negated)
    }
    /// Returns whether `negated` has no entry.
    pub fn negated_is_empty(&self) -> ::core::primitive::bool {
        <BTreeMap<
            [u8; !(usize::MAX)],
            fn(&str),
        > as ::vitrina::Mapping>::is_empty(&self.negated)
    }
    /// Inserts `value` under `key` in `negated`, and returns the value it replaces, if any.
    pub fn insert_negated(
        &mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<[u8; !(usize::MAX)], fn(&str)>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<[u8; !(usize::MAX)], fn(&str)>>,
    ) -> ::core::option::Option<
        ::vitrina::Value<BTreeMap<[u8; !(usize::MAX)], fn(&str)>>,
    >
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<[u8; !(usize::MAX)], fn(&str)>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<[u8; !(usize::MAX)], fn(&str)>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            [u8; !(usize::MAX)],
            fn(&str),
        > as ::vitrina::Mapping>::insert(
            &mut self.negated,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Inserts `value` under `key` in `negated` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_negated(
        mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<[u8; !(usize::MAX)], fn(&str)>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<[u8; !(usize::MAX)], fn(&str)>>,
    ) -> Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<[u8; !(usize::MAX)], fn(&str)>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<[u8; !(usize::MAX)], fn(&str)>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <BTreeMap<
            [u8; !(usize::MAX)],
            fn(&str),
        > as ::vitrina::Mapping>::insert(
            &mut self.negated,
            __vitrina_key,
            __vitrina_value,
        );
        self
    }
    /// Inserts every entry of `iter` into `negated`.
    pub fn negated_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (
                ::vitrina::Key<BTreeMap<[u8; !(usize::MAX)], fn(&str)>>,
                ::vitrina::Value<BTreeMap<[u8; !(usize::MAX)], fn(&str)>>,
            ),
        >,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<[u8; !(usize::MAX)], fn(&str)>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<[u8; !(usize::MAX)], fn(&str)>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            [u8; !(usize::MAX)],
            fn(&str),
        > as ::vitrina::Mapping>::extend_from(&mut self.negated, __vitrina_iter);
        self
    }
    /// Keeps only the entries of `negated` for which `f` returns `true`.
    pub fn negated_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<BTreeMap<[u8; !(usize::MAX)], fn(&str)>>,
            &mut ::vitrina::Value<BTreeMap<[u8; !(usize::MAX)], fn(&str)>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<[u8; !(usize::MAX)], fn(&str)>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<[u8; !(usize::MAX)], fn(&str)>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            [u8; !(usize::MAX)],
            fn(&str),
        > as ::vitrina::Mapping>::retain(&mut self.negated, __vitrina_f);
        self
    }
    /// Clears `qualified`.
    pub fn clear_qualified(&mut self) -> &mut Self {
        <BTreeMap<
            [u8; self::T],
            fn(&str),
        > as ::vitrina::Mapping>::clear(&mut self.qualified);
        self
    }
    /// Clears `qualified` and returns `self`.
    #[must_use]
    pub fn without_qualified(mut self) -> Self
    where
        Self: ::core::marker::Sized,
    {
        <BTreeMap<
            [u8; self::T],
            fn(&str),
        > as ::vitrina::Mapping>::clear(&mut self.qualified);
        self
    }
    /// Takes `qualified` out, leaving its default value.
    pub fn take_qualified(&mut self) -> BTreeMap<[u8; self::T], fn(&str)> {
        <BTreeMap<
            [u8; self::T],
            fn(&str),
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.qualified)
    }
    /// Returns the number of entries in `qualified`.
    pub fn qualified_len(&self) -> ::core::primitive::usize {
        <BTreeMap<[u8; self::T], fn(&str)> as ::vitrina::Mapping>::len(&self.qualified)
    }
    /// Returns whether `qualified` has no entry.
    pub fn qualified_is_empty(&self) -> ::core::primitive::bool {
        <BTreeMap<
            [u8; self::T],
            fn(&str),
        > as ::vitrina::Mapping>::is_empty(&self.qualified)
    }
    /// Inserts `value` under `key` in `qualified`, and returns the value it replaces, if any.
    pub fn insert_qualified(
        &mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<[u8; self::T], fn(&str)>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<[u8; self::T], fn(&str)>>,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<[u8; self::T], fn(&str)>>>
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<[u8; self::T], fn(&str)>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<[u8; self::T], fn(&str)>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            [u8; self::T],
            fn(&str),
        > as ::vitrina::Mapping>::insert(
            &mut self.qualified,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Inserts `value` under `key` in `qualified` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_qualified(
        mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<[u8; self::T], fn(&str)>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<[u8; self::T], fn(&str)>>,
    ) -> Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<[u8; self::T], fn(&str)>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<[u8; self::T], fn(&str)>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <BTreeMap<
            [u8; self::T],
            fn(&str),
        > as ::vitrina::Mapping>::insert(
            &mut self.qualified,
            __vitrina_key,
            __vitrina_value,
        );
        self
    }
    /// Inserts every entry of `iter` into `qualified`.
    pub fn qualified_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (
                ::vitrina::Key<BTreeMap<[u8; self::T], fn(&str)>>,
                ::vitrina::Value<BTreeMap<[u8; self::T], fn(&str)>>,
            ),
        >,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<[u8; self::T], fn(&str)>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<[u8; self::T], fn(&str)>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            [u8; self::T],
            fn(&str),
        > as ::vitrina::Mapping>::extend_from(&mut self.qualified, __vitrina_iter);
        self
    }
    /// Keeps only the entries of `qualified` for which `f` returns `true`.
    pub fn qualified_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<BTreeMap<[u8; self::T], fn(&str)>>,
            &mut ::vitrina::Value<BTreeMap<[u8; self::T], fn(&str)>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<[u8; self::T], fn(&str)>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<[u8; self::T], fn(&str)>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
    {
        <BTreeMap<
            [u8; self::T],
            fn(&str),
        > as ::vitrina::Mapping>::retain(&mut self.qualified, __vitrina_f);
        self
    }
}
