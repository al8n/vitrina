pub struct S<'a, T> {
    s: BTreeSet<[T; (2)]>,
    words: BTreeMap<&'r#a str, u8>,
    functions: BTreeSet<fn(&str)>,
}
impl<'a, T> S<'a, T> {
    /// Takes `s` out, leaving its default value.
    pub fn take_s(&mut self) -> BTreeSet<[T; (2)]>
    where
        BTreeSet<[T; (2)]>: ::vitrina::__private::TakeDefault,
    {
        <BTreeSet<
            [T; (2)],
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.s)
    }
    /// Returns the number of members of `s`.
    pub fn s_len(&self) -> ::core::primitive::usize
    where
        BTreeSet<[T; (2)]>: ::vitrina::Set,
    {
        <BTreeSet<[T; (2)]> as ::vitrina::Set>::len(&self.s)
    }
    /// Returns whether `s` has no member.
    pub fn s_is_empty(&self) -> ::core::primitive::bool
    where
        BTreeSet<[T; (2)]>: ::vitrina::Set,
    {
        <BTreeSet<[T; (2)]> as ::vitrina::Set>::is_empty(&self.s)
    }
    /// Returns whether `s` holds `member`.
    pub fn contains_member<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeSet<[T; (2)]>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <BTreeSet<
            [T; (2)],
        > as ::vitrina::SetLookup<__VitrinaI>>::contains(&self.s, __vitrina_member)
    }
    /// Adds `member` to `s`, and returns whether it was not there.
    pub fn insert_member(
        &mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<[T; (2)]>>,
    ) -> ::core::primitive::bool
    where
        BTreeSet<[T; (2)]>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<[T; (2)]>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            ::vitrina::Member<BTreeSet<[T; 2]>>,
            Out = ::vitrina::Member<BTreeSet<[T; (2)]>>,
        >,
        T: ::core::marker::Sized,
    {
        <BTreeSet<[T; (2)]> as ::vitrina::Set>::insert(&mut self.s, __vitrina_member)
    }
    /// Adds `member` to `s` and returns `self`.
    #[must_use]
    pub fn with_member(
        mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<[T; (2)]>>,
    ) -> Self
    where
        BTreeSet<[T; (2)]>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<[T; (2)]>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            ::vitrina::Member<BTreeSet<[T; 2]>>,
            Out = ::vitrina::Member<BTreeSet<[T; (2)]>>,
        >,
        T: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <BTreeSet<[T; (2)]> as ::vitrina::Set>::insert(&mut self.s, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `s`.
    pub fn s_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = ::vitrina::Member<BTreeSet<[T; (2)]>>,
        >,
    ) -> &mut Self
    where
        BTreeSet<[T; (2)]>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<[T; (2)]>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            ::vitrina::Member<BTreeSet<[T; 2]>>,
            Out = ::vitrina::Member<BTreeSet<[T; (2)]>>,
        >,
        T: ::core::marker::Sized,
    {
        <BTreeSet<[T; (2)]> as ::vitrina::Set>::extend_from(&mut self.s, __vitrina_iter);
        self
    }
    /// Removes `member` from `s`, and returns whether it was there.
    pub fn remove_member<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeSet<[T; (2)]>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <BTreeSet<
            [T; (2)],
        > as ::vitrina::SetLookup<__VitrinaI>>::remove(&mut self.s, __vitrina_member)
    }
    /// Keeps only the members of `s` for which `f` returns `true`.
    pub fn s_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<BTreeSet<[T; (2)]>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        BTreeSet<[T; (2)]>: ::vitrina::Set,
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<[T; (2)]>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            ::vitrina::Member<BTreeSet<[T; 2]>>,
            Out = ::vitrina::Member<BTreeSet<[T; (2)]>>,
        >,
        T: ::core::marker::Sized,
    {
        <BTreeSet<[T; (2)]> as ::vitrina::Set>::retain(&mut self.s, __vitrina_f);
        self
    }
    /// Takes `words` out, leaving its default value.
    pub fn take_words(&mut self) -> BTreeMap<&'r#a str, u8>
    where
        BTreeMap<&'r#a str, u8>: ::vitrina::__private::TakeDefault,
    {
        <BTreeMap<
            &'r#a str,
            u8,
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.words)
    }
    /// Returns the number of entries in `words`.
    pub fn words_len(&self) -> ::core::primitive::usize
    where
        BTreeMap<&'r#a str, u8>: ::vitrina::Mapping,
    {
        <BTreeMap<&'r#a str, u8> as ::vitrina::Mapping>::len(&self.words)
    }
    /// Returns whether `words` has no entry.
    pub fn words_is_empty(&self) -> ::core::primitive::bool
    where
        BTreeMap<&'r#a str, u8>: ::vitrina::Mapping,
    {
        <BTreeMap<&'r#a str, u8> as ::vitrina::Mapping>::is_empty(&self.words)
    }
    /// Returns the value under `key` in `words`, if any.
    pub fn get_word<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&::vitrina::Value<BTreeMap<&'r#a str, u8>>>
    where
        BTreeMap<&'r#a str, u8>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<&'r#a str, u8>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            ::vitrina::Value<BTreeMap<&'a str, u8>>,
            Out = ::vitrina::Value<BTreeMap<&'r#a str, u8>>,
        >,
        str: 'a,
    {
        <BTreeMap<
            &'r#a str,
            u8,
        > as ::vitrina::MapLookup<__VitrinaI>>::get(&self.words, __vitrina_key)
    }
    /// Returns the value under `key` in `words`, mutably, if any.
    pub fn get_word_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut ::vitrina::Value<BTreeMap<&'r#a str, u8>>>
    where
        BTreeMap<&'r#a str, u8>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<&'r#a str, u8>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            ::vitrina::Value<BTreeMap<&'a str, u8>>,
            Out = ::vitrina::Value<BTreeMap<&'r#a str, u8>>,
        >,
        str: 'a,
    {
        <BTreeMap<
            &'r#a str,
            u8,
        > as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.words, __vitrina_key)
    }
    /// Returns whether `words` has an entry under `key`.
    pub fn contains_word<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeMap<&'r#a str, u8>: ::vitrina::MapLookup<__VitrinaI>,
    {
        <BTreeMap<
            &'r#a str,
            u8,
        > as ::vitrina::MapLookup<__VitrinaI>>::contains_key(&self.words, __vitrina_key)
    }
    /// Inserts `value` under `key` in `words`, and returns the value it replaces, if any.
    pub fn insert_word(
        &mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<&'r#a str, u8>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<&'r#a str, u8>>,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<&'r#a str, u8>>>
    where
        BTreeMap<&'r#a str, u8>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<&'r#a str, u8>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<&'r#a str, u8>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            ::vitrina::Value<BTreeMap<&'a str, u8>>,
            Out = ::vitrina::Value<BTreeMap<&'r#a str, u8>>,
        >,
        str: 'a,
    {
        <BTreeMap<
            &'r#a str,
            u8,
        > as ::vitrina::Mapping>::insert(&mut self.words, __vitrina_key, __vitrina_value)
    }
    /// Inserts `value` under `key` in `words` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_word(
        mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<&'r#a str, u8>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<&'r#a str, u8>>,
    ) -> Self
    where
        BTreeMap<&'r#a str, u8>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<&'r#a str, u8>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<&'r#a str, u8>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            ::vitrina::Value<BTreeMap<&'a str, u8>>,
            Out = ::vitrina::Value<BTreeMap<&'r#a str, u8>>,
        >,
        str: 'a,
        Self: ::core::marker::Sized,
    {
        <BTreeMap<
            &'r#a str,
            u8,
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
                ::vitrina::Key<BTreeMap<&'r#a str, u8>>,
                ::vitrina::Value<BTreeMap<&'r#a str, u8>>,
            ),
        >,
    ) -> &mut Self
    where
        BTreeMap<&'r#a str, u8>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<&'r#a str, u8>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<&'r#a str, u8>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            ::vitrina::Value<BTreeMap<&'a str, u8>>,
            Out = ::vitrina::Value<BTreeMap<&'r#a str, u8>>,
        >,
        str: 'a,
    {
        <BTreeMap<
            &'r#a str,
            u8,
        > as ::vitrina::Mapping>::extend_from(&mut self.words, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `words`, and returns its value, if any.
    pub fn remove_word<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<&'r#a str, u8>>>
    where
        BTreeMap<&'r#a str, u8>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<&'r#a str, u8>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            ::vitrina::Value<BTreeMap<&'a str, u8>>,
            Out = ::vitrina::Value<BTreeMap<&'r#a str, u8>>,
        >,
        str: 'a,
    {
        <BTreeMap<
            &'r#a str,
            u8,
        > as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.words, __vitrina_key)
    }
    /// Keeps only the entries of `words` for which `f` returns `true`.
    pub fn words_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<BTreeMap<&'r#a str, u8>>,
            &mut ::vitrina::Value<BTreeMap<&'r#a str, u8>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        BTreeMap<&'r#a str, u8>: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<&'r#a str, u8>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<&'r#a str, u8>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            ::vitrina::Value<BTreeMap<&'a str, u8>>,
            Out = ::vitrina::Value<BTreeMap<&'r#a str, u8>>,
        >,
        str: 'a,
    {
        <BTreeMap<
            &'r#a str,
            u8,
        > as ::vitrina::Mapping>::retain(&mut self.words, __vitrina_f);
        self
    }
    /// Takes `functions` out, leaving its default value.
    pub fn take_functions(&mut self) -> BTreeSet<fn(&str)> {
        <BTreeSet<
            fn(&str),
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.functions)
    }
    /// Returns the number of members of `functions`.
    pub fn functions_len(&self) -> ::core::primitive::usize {
        <BTreeSet<fn(&str)> as ::vitrina::Set>::len(&self.functions)
    }
    /// Returns whether `functions` has no member.
    pub fn functions_is_empty(&self) -> ::core::primitive::bool {
        <BTreeSet<fn(&str)> as ::vitrina::Set>::is_empty(&self.functions)
    }
    /// Returns whether `functions` holds `member`.
    pub fn contains_function<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeSet<fn(&str)>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <BTreeSet<
            fn(&str),
        > as ::vitrina::SetLookup<
            __VitrinaI,
        >>::contains(&self.functions, __vitrina_member)
    }
    /// Adds `member` to `functions`, and returns whether it was not there.
    pub fn insert_function(
        &mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<fn(&str)>>,
    ) -> ::core::primitive::bool
    where
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<fn(&str)>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            ::vitrina::Member<BTreeSet<fn(&'_ str)>>,
            Out = ::vitrina::Member<BTreeSet<fn(&str)>>,
        >,
    {
        <BTreeSet<
            fn(&str),
        > as ::vitrina::Set>::insert(&mut self.functions, __vitrina_member)
    }
    /// Adds `member` to `functions` and returns `self`.
    #[must_use]
    pub fn with_function(
        mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<fn(&str)>>,
    ) -> Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<fn(&str)>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            ::vitrina::Member<BTreeSet<fn(&'_ str)>>,
            Out = ::vitrina::Member<BTreeSet<fn(&str)>>,
        >,
        Self: ::core::marker::Sized,
    {
        <BTreeSet<
            fn(&str),
        > as ::vitrina::Set>::insert(&mut self.functions, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `functions`.
    pub fn functions_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = ::vitrina::Member<BTreeSet<fn(&str)>>,
        >,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<fn(&str)>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            ::vitrina::Member<BTreeSet<fn(&'_ str)>>,
            Out = ::vitrina::Member<BTreeSet<fn(&str)>>,
        >,
    {
        <BTreeSet<
            fn(&str),
        > as ::vitrina::Set>::extend_from(&mut self.functions, __vitrina_iter);
        self
    }
    /// Removes `member` from `functions`, and returns whether it was there.
    pub fn remove_function<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        BTreeSet<fn(&str)>: ::vitrina::SetLookup<__VitrinaI>,
    {
        <BTreeSet<
            fn(&str),
        > as ::vitrina::SetLookup<
            __VitrinaI,
        >>::remove(&mut self.functions, __vitrina_member)
    }
    /// Keeps only the members of `functions` for which `f` returns `true`.
    pub fn functions_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<BTreeSet<fn(&str)>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<fn(&str)>>,
            (Self,),
        >: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            ::vitrina::Member<BTreeSet<fn(&'_ str)>>,
            Out = ::vitrina::Member<BTreeSet<fn(&str)>>,
        >,
    {
        <BTreeSet<fn(&str)> as ::vitrina::Set>::retain(&mut self.functions, __vitrina_f);
        self
    }
}
