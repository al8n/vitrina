pub struct S<'a> {
    words: HashMap<&'a str, u32>,
}
impl<'a> S<'a> {
    /// Takes `words` out, leaving its default value.
    pub fn take_words(&mut self) -> HashMap<&'a str, u32>
    where
        HashMap<&'a str, u32>: ::vitrina::__private::TakeDefault,
    {
        <HashMap<
            &'a str,
            u32,
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.words)
    }
    /// Returns the number of entries in `words`.
    pub fn words_len(&self) -> ::core::primitive::usize
    where
        HashMap<&'a str, u32>: ::vitrina::Mapping,
    {
        <HashMap<&'a str, u32> as ::vitrina::Mapping>::len(&self.words)
    }
    /// Returns whether `words` has no entry.
    pub fn words_is_empty(&self) -> ::core::primitive::bool
    where
        HashMap<&'a str, u32>: ::vitrina::Mapping,
    {
        <HashMap<&'a str, u32> as ::vitrina::Mapping>::is_empty(&self.words)
    }
    /// Returns the value under `key` in `words`, if any.
    pub fn get_word<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&::vitrina::Value<HashMap<&'a str, u32>>>
    where
        HashMap<&'a str, u32>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<&'a str, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            u32,
            Out = ::vitrina::Value<HashMap<&'a str, u32>>,
        >,
    {
        <HashMap<
            &'a str,
            u32,
        > as ::vitrina::MapLookup<__VitrinaI>>::get(&self.words, __vitrina_key)
    }
    /// Returns the value under `key` in `words`, mutably, if any.
    pub fn get_word_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut ::vitrina::Value<HashMap<&'a str, u32>>>
    where
        HashMap<&'a str, u32>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<&'a str, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            u32,
            Out = ::vitrina::Value<HashMap<&'a str, u32>>,
        >,
    {
        <HashMap<
            &'a str,
            u32,
        > as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.words, __vitrina_key)
    }
    /// Returns whether `words` has an entry under `key`.
    pub fn contains_word<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        HashMap<&'a str, u32>: ::vitrina::MapLookup<__VitrinaI>,
    {
        <HashMap<
            &'a str,
            u32,
        > as ::vitrina::MapLookup<__VitrinaI>>::contains_key(&self.words, __vitrina_key)
    }
    /// Inserts `value` under `key` in `words`, and returns the value it replaces, if any.
    pub fn insert_word(
        &mut self,
        __vitrina_key: ::vitrina::Key<HashMap<&'a str, u32>>,
        __vitrina_value: ::vitrina::Value<HashMap<&'a str, u32>>,
    ) -> ::core::option::Option<::vitrina::Value<HashMap<&'a str, u32>>>
    where
        HashMap<&'a str, u32>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<HashMap<&'a str, u32>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<
            &'a str,
            Out = ::vitrina::Key<HashMap<&'a str, u32>>,
        >,
        str: 'a,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<&'a str, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            u32,
            Out = ::vitrina::Value<HashMap<&'a str, u32>>,
        >,
    {
        <HashMap<
            &'a str,
            u32,
        > as ::vitrina::Mapping>::insert(&mut self.words, __vitrina_key, __vitrina_value)
    }
    /// Inserts `value` under `key` in `words` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_word(
        mut self,
        __vitrina_key: ::vitrina::Key<HashMap<&'a str, u32>>,
        __vitrina_value: ::vitrina::Value<HashMap<&'a str, u32>>,
    ) -> Self
    where
        HashMap<&'a str, u32>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<HashMap<&'a str, u32>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<
            &'a str,
            Out = ::vitrina::Key<HashMap<&'a str, u32>>,
        >,
        str: 'a,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<&'a str, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            u32,
            Out = ::vitrina::Value<HashMap<&'a str, u32>>,
        >,
        Self: ::core::marker::Sized,
    {
        <HashMap<
            &'a str,
            u32,
        > as ::vitrina::Mapping>::insert(
            &mut self.words,
            __vitrina_key,
            __vitrina_value,
        );
        self
    }
    /// Inserts every entry of `iter` into `words`.
    pub fn words_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (
                ::vitrina::Key<HashMap<&'a str, u32>>,
                ::vitrina::Value<HashMap<&'a str, u32>>,
            ),
        >,
    ) -> &mut Self
    where
        HashMap<&'a str, u32>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<HashMap<&'a str, u32>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<
            &'a str,
            Out = ::vitrina::Key<HashMap<&'a str, u32>>,
        >,
        str: 'a,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<&'a str, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            u32,
            Out = ::vitrina::Value<HashMap<&'a str, u32>>,
        >,
    {
        <HashMap<
            &'a str,
            u32,
        > as ::vitrina::Mapping>::extend_from(&mut self.words, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `words`, and returns its value, if any.
    pub fn remove_word<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<HashMap<&'a str, u32>>>
    where
        HashMap<&'a str, u32>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<&'a str, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            u32,
            Out = ::vitrina::Value<HashMap<&'a str, u32>>,
        >,
    {
        <HashMap<
            &'a str,
            u32,
        > as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.words, __vitrina_key)
    }
    /// Keeps only the entries of `words` for which `f` returns `true`.
    pub fn words_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<HashMap<&'a str, u32>>,
            &mut ::vitrina::Value<HashMap<&'a str, u32>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        HashMap<&'a str, u32>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<HashMap<&'a str, u32>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<
            &'a str,
            Out = ::vitrina::Key<HashMap<&'a str, u32>>,
        >,
        str: 'a,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<&'a str, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            u32,
            Out = ::vitrina::Value<HashMap<&'a str, u32>>,
        >,
    {
        <HashMap<
            &'a str,
            u32,
        > as ::vitrina::Mapping>::retain(&mut self.words, __vitrina_f);
        self
    }
}
