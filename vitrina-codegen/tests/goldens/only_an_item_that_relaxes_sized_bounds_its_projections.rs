pub struct S<'a, 'b, T, M: ::vitrina::Mapping<Key = (&'a (), T), Value = (&'b (), T)>> {
    pairs: M,
    callbacks: BTreeMap<(fn(&str),), (fn(&str),)>,
    marker: ::core::marker::PhantomData<(&'a (), &'b (), T)>,
}
#[allow(rustdoc::all)]
impl<
    'a,
    'b,
    T,
    M: ::vitrina::Mapping<Key = (&'a (), T), Value = (&'b (), T)>,
> S<'a, 'b, T, M> {
    /// Clears `pairs`.
    pub fn clear_pairs(&mut self) -> &mut Self
    where
        M: ::vitrina::Mapping,
    {
        <M as ::vitrina::Mapping>::clear(&mut self.pairs);
        self
    }
    /// Clears `pairs` and returns `self`.
    #[must_use]
    pub fn without_pairs(mut self) -> Self
    where
        M: ::vitrina::Mapping,
        Self: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::clear(&mut self.pairs);
        self
    }
    /// Takes `pairs` out, leaving the default of its type.
    pub fn take_pairs(&mut self) -> M
    where
        M: ::vitrina::__private::TakeDefault,
    {
        <M as ::vitrina::__private::TakeDefault>::take_default(&mut self.pairs)
    }
    /// Returns the number of entries in `pairs`.
    pub fn pairs_len(&self) -> ::core::primitive::usize
    where
        M: ::vitrina::Mapping,
    {
        <M as ::vitrina::Mapping>::len(&self.pairs)
    }
    /// Returns whether `pairs` has no entry.
    pub fn pairs_is_empty(&self) -> ::core::primitive::bool
    where
        M: ::vitrina::Mapping,
    {
        <M as ::vitrina::Mapping>::is_empty(&self.pairs)
    }
    /// Returns the value under `key` in `pairs`, if any.
    pub fn get_pair<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&::vitrina::Value<M>>
    where
        M: ::vitrina::MapLookup<__VitrinaI>,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::get(&self.pairs, __vitrina_key)
    }
    /// Returns the value under `key` in `pairs`, mutably, if any.
    pub fn get_pair_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut ::vitrina::Value<M>>
    where
        M: ::vitrina::MapLookup<__VitrinaI>,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.pairs, __vitrina_key)
    }
    /// Returns whether `pairs` has an entry under `key`.
    pub fn contains_pair<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        M: ::vitrina::MapLookup<__VitrinaI>,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::contains_key(&self.pairs, __vitrina_key)
    }
    /// Inserts `value` under `key` in `pairs`, and returns the value it replaces, if any.
    pub fn insert_pair(
        &mut self,
        __vitrina_key: ::vitrina::Key<M>,
        __vitrina_value: ::vitrina::Value<M>,
    ) -> ::core::option::Option<::vitrina::Value<M>>
    where
        M: ::vitrina::Mapping,
    {
        <M as ::vitrina::Mapping>::insert(
            &mut self.pairs,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Inserts `value` under `key` in `pairs` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_pair(
        mut self,
        __vitrina_key: ::vitrina::Key<M>,
        __vitrina_value: ::vitrina::Value<M>,
    ) -> Self
    where
        M: ::vitrina::Mapping,
        Self: ::core::marker::Sized,
    {
        let _ = <M as ::vitrina::Mapping>::insert(
            &mut self.pairs,
            __vitrina_key,
            __vitrina_value,
        );
        self
    }
    /// Inserts every entry of `iter` into `pairs`.
    pub fn pairs_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (::vitrina::Key<M>, ::vitrina::Value<M>),
        >,
    ) -> &mut Self
    where
        M: ::vitrina::Mapping,
    {
        <M as ::vitrina::Mapping>::extend_from(&mut self.pairs, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `pairs`, and returns its value, if any.
    pub fn remove_pair<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<M>>
    where
        M: ::vitrina::MapLookup<__VitrinaI>,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.pairs, __vitrina_key)
    }
    /// Keeps only the entries of `pairs` for which `f` returns `true`.
    pub fn pairs_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<M>,
            &mut ::vitrina::Value<M>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        M: ::vitrina::Mapping,
    {
        <M as ::vitrina::Mapping>::retain(&mut self.pairs, __vitrina_f);
        self
    }
    /// Clears `callbacks`.
    pub fn clear_callbacks(&mut self) -> &mut Self {
        <BTreeMap<
            (fn(&str),),
            (fn(&str),),
        > as ::vitrina::Mapping>::clear(&mut self.callbacks);
        self
    }
    /// Clears `callbacks` and returns `self`.
    #[must_use]
    pub fn without_callbacks(mut self) -> Self
    where
        Self: ::core::marker::Sized,
    {
        <BTreeMap<
            (fn(&str),),
            (fn(&str),),
        > as ::vitrina::Mapping>::clear(&mut self.callbacks);
        self
    }
    /// Takes `callbacks` out, leaving the default of its type.
    pub fn take_callbacks(&mut self) -> BTreeMap<(fn(&str),), (fn(&str),)> {
        <BTreeMap<
            (fn(&str),),
            (fn(&str),),
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.callbacks)
    }
    /// Returns the number of entries in `callbacks`.
    pub fn callbacks_len(&self) -> ::core::primitive::usize {
        <BTreeMap<(fn(&str),), (fn(&str),)> as ::vitrina::Mapping>::len(&self.callbacks)
    }
    /// Returns whether `callbacks` has no entry.
    pub fn callbacks_is_empty(&self) -> ::core::primitive::bool {
        <BTreeMap<
            (fn(&str),),
            (fn(&str),),
        > as ::vitrina::Mapping>::is_empty(&self.callbacks)
    }
    /// Returns the value under `key` in `callbacks`, if any.
    pub fn get_callback<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&::vitrina::Value<BTreeMap<(fn(&str),), (fn(&str),)>>>
    where
        BTreeMap<(fn(&str),), (fn(&str),)>: ::vitrina::MapLookup<__VitrinaI>,
    {
        <BTreeMap<
            (fn(&str),),
            (fn(&str),),
        > as ::vitrina::MapLookup<__VitrinaI>>::get(&self.callbacks, __vitrina_key)
    }
    /// Returns the value under `key` in `callbacks`, mutably, if any.
    pub fn get_callback_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<
        &mut ::vitrina::Value<BTreeMap<(fn(&str),), (fn(&str),)>>,
    >
    where
        BTreeMap<(fn(&str),), (fn(&str),)>: ::vitrina::MapLookup<__VitrinaI>,
    {
        <BTreeMap<
            (fn(&str),),
            (fn(&str),),
        > as ::vitrina::MapLookup<
            __VitrinaI,
        >>::get_mut(&mut self.callbacks, __vitrina_key)
    }
    /// Returns whether `callbacks` has an entry under `key`.
    pub fn contains_callback<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeMap<(fn(&str),), (fn(&str),)>: ::vitrina::MapLookup<__VitrinaI>,
    {
        <BTreeMap<
            (fn(&str),),
            (fn(&str),),
        > as ::vitrina::MapLookup<
            __VitrinaI,
        >>::contains_key(&self.callbacks, __vitrina_key)
    }
    /// Inserts `value` under `key` in `callbacks`, and returns the value it replaces, if any.
    pub fn insert_callback(
        &mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<(fn(&str),), (fn(&str),)>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<(fn(&str),), (fn(&str),)>>,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<(fn(&str),), (fn(&str),)>>> {
        <BTreeMap<
            (fn(&str),),
            (fn(&str),),
        > as ::vitrina::Mapping>::insert(
            &mut self.callbacks,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Inserts `value` under `key` in `callbacks` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_callback(
        mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<(fn(&str),), (fn(&str),)>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<(fn(&str),), (fn(&str),)>>,
    ) -> Self
    where
        Self: ::core::marker::Sized,
    {
        let _ = <BTreeMap<
            (fn(&str),),
            (fn(&str),),
        > as ::vitrina::Mapping>::insert(
            &mut self.callbacks,
            __vitrina_key,
            __vitrina_value,
        );
        self
    }
    /// Inserts every entry of `iter` into `callbacks`.
    pub fn callbacks_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (
                ::vitrina::Key<BTreeMap<(fn(&str),), (fn(&str),)>>,
                ::vitrina::Value<BTreeMap<(fn(&str),), (fn(&str),)>>,
            ),
        >,
    ) -> &mut Self {
        <BTreeMap<
            (fn(&str),),
            (fn(&str),),
        > as ::vitrina::Mapping>::extend_from(&mut self.callbacks, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `callbacks`, and returns its value, if any.
    pub fn remove_callback<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<(fn(&str),), (fn(&str),)>>>
    where
        BTreeMap<(fn(&str),), (fn(&str),)>: ::vitrina::MapLookup<__VitrinaI>,
    {
        <BTreeMap<
            (fn(&str),),
            (fn(&str),),
        > as ::vitrina::MapLookup<
            __VitrinaI,
        >>::remove(&mut self.callbacks, __vitrina_key)
    }
    /// Keeps only the entries of `callbacks` for which `f` returns `true`.
    pub fn callbacks_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<BTreeMap<(fn(&str),), (fn(&str),)>>,
            &mut ::vitrina::Value<BTreeMap<(fn(&str),), (fn(&str),)>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self {
        <BTreeMap<
            (fn(&str),),
            (fn(&str),),
        > as ::vitrina::Mapping>::retain(&mut self.callbacks, __vitrina_f);
        self
    }
}
