pub struct S<'a, 'b, T: ?Sized, B, M> {
    pairs: B,
    arrays: M,
    marker: ::core::marker::PhantomData<(&'a (), &'b (), *const T)>,
}
#[allow(rustdoc::all)]
impl<'a, 'b, T: ?Sized, B, M> S<'a, 'b, T, B, M> {
    /// Clears `pairs`.
    pub fn clear_pairs(&mut self) -> &mut Self
    where
        B: ::vitrina::Set,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::clear(&mut self.pairs);
        self
    }
    /// Clears `pairs` and returns `self`.
    #[must_use]
    pub fn without_pairs(mut self) -> Self
    where
        B: ::vitrina::Set,
        Self: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::clear(&mut self.pairs);
        self
    }
    /// Takes `pairs` out, leaving the default of its type.
    pub fn take_pairs(&mut self) -> B
    where
        B: ::vitrina::__private::TakeDefault,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::__private::TakeDefault>::take_default(&mut self.pairs)
    }
    /// Returns the number of members of `pairs`.
    pub fn pairs_len(&self) -> ::core::primitive::usize
    where
        B: ::vitrina::Set,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::len(&self.pairs)
    }
    /// Returns whether `pairs` has no member.
    pub fn pairs_is_empty(&self) -> ::core::primitive::bool
    where
        B: ::vitrina::Set,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::is_empty(&self.pairs)
    }
    /// Returns whether `pairs` holds `member`.
    pub fn contains_pair<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::SetLookup<__VitrinaI>,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::SetLookup<__VitrinaI>>::contains(&self.pairs, __vitrina_member)
    }
    /// Adds `member` to `pairs`, and returns whether it was not there.
    pub fn insert_pair(
        &mut self,
        __vitrina_member: ::vitrina::Member<B>,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            (W<'a, T>, W<'b, T>, ()),
            Out = ::vitrina::Member<B>,
        >,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::insert(&mut self.pairs, __vitrina_member)
    }
    /// Adds `member` to `pairs` and returns `self`.
    #[must_use]
    pub fn with_pair(mut self, __vitrina_member: ::vitrina::Member<B>) -> Self
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            (W<'a, T>, W<'b, T>, ()),
            Out = ::vitrina::Member<B>,
        >,
        Self: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        let _ = <B as ::vitrina::Set>::insert(&mut self.pairs, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `pairs`.
    pub fn pairs_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = ::vitrina::Member<B>>,
    ) -> &mut Self
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            (W<'a, T>, W<'b, T>, ()),
            Out = ::vitrina::Member<B>,
        >,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::extend_from(&mut self.pairs, __vitrina_iter);
        self
    }
    /// Removes `member` from `pairs`, and returns whether it was there.
    pub fn remove_pair<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::SetLookup<__VitrinaI>,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::SetLookup<
            __VitrinaI,
        >>::remove(&mut self.pairs, __vitrina_member)
    }
    /// Keeps only the members of `pairs` for which `f` returns `true`.
    pub fn pairs_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<B>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        B: ::vitrina::Set,
        Self: ::vitrina::__private::Witness<
            (W<'a, T>, W<'b, T>, ()),
            Out = ::vitrina::Member<B>,
        >,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::retain(&mut self.pairs, __vitrina_f);
        self
    }
    /// Clears `arrays`.
    pub fn clear_arrays(&mut self) -> &mut Self
    where
        M: ::vitrina::Mapping,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::clear(&mut self.arrays);
        self
    }
    /// Clears `arrays` and returns `self`.
    #[must_use]
    pub fn without_arrays(mut self) -> Self
    where
        M: ::vitrina::Mapping,
        Self: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::clear(&mut self.arrays);
        self
    }
    /// Takes `arrays` out, leaving the default of its type.
    pub fn take_arrays(&mut self) -> M
    where
        M: ::vitrina::__private::TakeDefault,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::__private::TakeDefault>::take_default(&mut self.arrays)
    }
    /// Returns the number of entries in `arrays`.
    pub fn arrays_len(&self) -> ::core::primitive::usize
    where
        M: ::vitrina::Mapping,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::len(&self.arrays)
    }
    /// Returns whether `arrays` has no entry.
    pub fn arrays_is_empty(&self) -> ::core::primitive::bool
    where
        M: ::vitrina::Mapping,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::is_empty(&self.arrays)
    }
    /// Returns the value under `key` in `arrays`, if any.
    pub fn get_array<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&::vitrina::Value<M>>
    where
        M: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<[A<'b, T>; 1], Out = ::vitrina::Value<M>>,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::get(&self.arrays, __vitrina_key)
    }
    /// Returns the value under `key` in `arrays`, mutably, if any.
    pub fn get_array_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut ::vitrina::Value<M>>
    where
        M: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<[A<'b, T>; 1], Out = ::vitrina::Value<M>>,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.arrays, __vitrina_key)
    }
    /// Returns whether `arrays` has an entry under `key`.
    pub fn contains_array<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        M: ::vitrina::MapLookup<__VitrinaI>,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::MapLookup<
            __VitrinaI,
        >>::contains_key(&self.arrays, __vitrina_key)
    }
    /// Inserts `value` under `key` in `arrays`, and returns the value it replaces, if any.
    pub fn insert_array(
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
        >: ::vitrina::__private::Witness<[A<'a, T>; 1], Out = ::vitrina::Key<M>>,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<[A<'b, T>; 1], Out = ::vitrina::Value<M>>,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::insert(
            &mut self.arrays,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Inserts `value` under `key` in `arrays` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_array(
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
        >: ::vitrina::__private::Witness<[A<'a, T>; 1], Out = ::vitrina::Key<M>>,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<[A<'b, T>; 1], Out = ::vitrina::Value<M>>,
        Self: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        let _ = <M as ::vitrina::Mapping>::insert(
            &mut self.arrays,
            __vitrina_key,
            __vitrina_value,
        );
        self
    }
    /// Inserts every entry of `iter` into `arrays`.
    pub fn arrays_extend(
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
        >: ::vitrina::__private::Witness<[A<'a, T>; 1], Out = ::vitrina::Key<M>>,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<[A<'b, T>; 1], Out = ::vitrina::Value<M>>,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::extend_from(&mut self.arrays, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `arrays`, and returns its value, if any.
    pub fn remove_array<__VitrinaI: ?::core::marker::Sized>(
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
        >: ::vitrina::__private::Witness<[A<'b, T>; 1], Out = ::vitrina::Value<M>>,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.arrays, __vitrina_key)
    }
    /// Keeps only the entries of `arrays` for which `f` returns `true`.
    pub fn arrays_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<M>,
            &mut ::vitrina::Value<M>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        M: ::vitrina::Mapping,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<[A<'a, T>; 1], Out = ::vitrina::Key<M>>,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<[A<'b, T>; 1], Out = ::vitrina::Value<M>>,
        T: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::retain(&mut self.arrays, __vitrina_f);
        self
    }
}
