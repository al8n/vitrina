pub struct S<
    'a,
    T: ?Sized,
    P: ::core::ops::Deref,
    Q: Tr<'a>,
    B,
    C,
    D,
    M: ::vitrina::Mapping<Key = (u8, P::Target)>,
> {
    wrapped: B,
    aliased: C,
    outs: D,
    keyed: M,
    marker: ::core::marker::PhantomData<(&'a (), *const T, P, Q)>,
}
#[allow(rustdoc::all)]
impl<
    'a,
    T: ?Sized,
    P: ::core::ops::Deref,
    Q: Tr<'a>,
    B,
    C,
    D,
    M: ::vitrina::Mapping<Key = (u8, P::Target)>,
> S<'a, T, P, Q, B, C, D, M> {
    /// Takes `wrapped` out, leaving the default of its type.
    pub fn take_wrapped(&mut self) -> B
    where
        B: ::vitrina::__private::TakeDefault,
        W<'a, T>: ::core::marker::Sized,
    {
        <B as ::vitrina::__private::TakeDefault>::take_default(&mut self.wrapped)
    }
    /// Adds `member` to `wrapped`, and returns whether it was not there.
    pub fn insert_wrap(
        &mut self,
        __vitrina_member: ::vitrina::Member<B>,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<(W<'a, T>, u8), Out = ::vitrina::Member<B>>,
        W<'a, T>: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::insert(&mut self.wrapped, __vitrina_member)
    }
    /// Adds `member` to `wrapped` and returns `self`.
    #[must_use]
    pub fn with_wrap(mut self, __vitrina_member: ::vitrina::Member<B>) -> Self
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<(W<'a, T>, u8), Out = ::vitrina::Member<B>>,
        Self: ::core::marker::Sized,
        W<'a, T>: ::core::marker::Sized,
    {
        let _ = <B as ::vitrina::Set>::insert(&mut self.wrapped, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `wrapped`.
    pub fn wrapped_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = ::vitrina::Member<B>>,
    ) -> &mut Self
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<(W<'a, T>, u8), Out = ::vitrina::Member<B>>,
        W<'a, T>: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::extend_from(&mut self.wrapped, __vitrina_iter);
        self
    }
    /// Removes `member` from `wrapped`, and returns whether it was there.
    pub fn remove_wrap<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::SetLookup<__VitrinaI>,
        W<'a, T>: ::core::marker::Sized,
    {
        <B as ::vitrina::SetLookup<
            __VitrinaI,
        >>::remove(&mut self.wrapped, __vitrina_member)
    }
    /// Keeps only the members of `wrapped` for which `f` returns `true`.
    pub fn wrapped_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<B>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        B: ::vitrina::Set,
        Self: ::vitrina::__private::Witness<(W<'a, T>, u8), Out = ::vitrina::Member<B>>,
        W<'a, T>: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::retain(&mut self.wrapped, __vitrina_f);
        self
    }
    /// Takes `aliased` out, leaving the default of its type.
    pub fn take_aliased(&mut self) -> C
    where
        C: ::vitrina::__private::TakeDefault,
        <P as ::core::ops::Deref>::Target: ::core::marker::Sized,
    {
        <C as ::vitrina::__private::TakeDefault>::take_default(&mut self.aliased)
    }
    /// Adds `member` to `aliased`, and returns whether it was not there.
    pub fn insert_alias(
        &mut self,
        __vitrina_member: ::vitrina::Member<C>,
    ) -> ::core::primitive::bool
    where
        C: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<C>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            (A<P::Target>, Al<P::Target>, ()),
            Out = ::vitrina::Member<C>,
        >,
        <P as ::core::ops::Deref>::Target: ::core::marker::Sized,
    {
        <C as ::vitrina::Set>::insert(&mut self.aliased, __vitrina_member)
    }
    /// Adds `member` to `aliased` and returns `self`.
    #[must_use]
    pub fn with_alias(mut self, __vitrina_member: ::vitrina::Member<C>) -> Self
    where
        C: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<C>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            (A<P::Target>, Al<P::Target>, ()),
            Out = ::vitrina::Member<C>,
        >,
        Self: ::core::marker::Sized,
        <P as ::core::ops::Deref>::Target: ::core::marker::Sized,
    {
        let _ = <C as ::vitrina::Set>::insert(&mut self.aliased, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `aliased`.
    pub fn aliased_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = ::vitrina::Member<C>>,
    ) -> &mut Self
    where
        C: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<C>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            (A<P::Target>, Al<P::Target>, ()),
            Out = ::vitrina::Member<C>,
        >,
        <P as ::core::ops::Deref>::Target: ::core::marker::Sized,
    {
        <C as ::vitrina::Set>::extend_from(&mut self.aliased, __vitrina_iter);
        self
    }
    /// Removes `member` from `aliased`, and returns whether it was there.
    pub fn remove_alias<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        C: ::vitrina::SetLookup<__VitrinaI>,
        <P as ::core::ops::Deref>::Target: ::core::marker::Sized,
    {
        <C as ::vitrina::SetLookup<
            __VitrinaI,
        >>::remove(&mut self.aliased, __vitrina_member)
    }
    /// Keeps only the members of `aliased` for which `f` returns `true`.
    pub fn aliased_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<C>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        C: ::vitrina::Set,
        Self: ::vitrina::__private::Witness<
            (A<P::Target>, Al<P::Target>, ()),
            Out = ::vitrina::Member<C>,
        >,
        <P as ::core::ops::Deref>::Target: ::core::marker::Sized,
    {
        <C as ::vitrina::Set>::retain(&mut self.aliased, __vitrina_f);
        self
    }
    /// Takes `outs` out, leaving the default of its type.
    pub fn take_outs(&mut self) -> D
    where
        D: ::vitrina::__private::TakeDefault,
    {
        <D as ::vitrina::__private::TakeDefault>::take_default(&mut self.outs)
    }
    /// Adds `member` to `outs`, and returns whether it was not there.
    pub fn insert_out(
        &mut self,
        __vitrina_member: ::vitrina::Member<D>,
    ) -> ::core::primitive::bool
    where
        D: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<D>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            (Out<'a, Q>, u8),
            Out = ::vitrina::Member<D>,
        >,
    {
        <D as ::vitrina::Set>::insert(&mut self.outs, __vitrina_member)
    }
    /// Adds `member` to `outs` and returns `self`.
    #[must_use]
    pub fn with_out(mut self, __vitrina_member: ::vitrina::Member<D>) -> Self
    where
        D: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<D>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            (Out<'a, Q>, u8),
            Out = ::vitrina::Member<D>,
        >,
        Self: ::core::marker::Sized,
    {
        let _ = <D as ::vitrina::Set>::insert(&mut self.outs, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `outs`.
    pub fn outs_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = ::vitrina::Member<D>>,
    ) -> &mut Self
    where
        D: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<D>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            (Out<'a, Q>, u8),
            Out = ::vitrina::Member<D>,
        >,
    {
        <D as ::vitrina::Set>::extend_from(&mut self.outs, __vitrina_iter);
        self
    }
    /// Removes `member` from `outs`, and returns whether it was there.
    pub fn remove_out<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        D: ::vitrina::SetLookup<__VitrinaI>,
    {
        <D as ::vitrina::SetLookup<__VitrinaI>>::remove(&mut self.outs, __vitrina_member)
    }
    /// Keeps only the members of `outs` for which `f` returns `true`.
    pub fn outs_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<D>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        D: ::vitrina::Set,
        Self: ::vitrina::__private::Witness<
            (Out<'a, Q>, u8),
            Out = ::vitrina::Member<D>,
        >,
    {
        <D as ::vitrina::Set>::retain(&mut self.outs, __vitrina_f);
        self
    }
    /// Takes `keyed` out, leaving the default of its type.
    pub fn take_keyed(&mut self) -> M
    where
        M: ::vitrina::__private::TakeDefault,
        <P as ::core::ops::Deref>::Target: ::core::marker::Sized,
    {
        <M as ::vitrina::__private::TakeDefault>::take_default(&mut self.keyed)
    }
    /// Inserts `value` under `key` in `keyed`, and returns the value it replaces, if any.
    pub fn insert_key(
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
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        <P as ::core::ops::Deref>::Target: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::insert(
            &mut self.keyed,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Inserts `value` under `key` in `keyed` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_key(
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
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        Self: ::core::marker::Sized,
        <P as ::core::ops::Deref>::Target: ::core::marker::Sized,
    {
        let _ = <M as ::vitrina::Mapping>::insert(
            &mut self.keyed,
            __vitrina_key,
            __vitrina_value,
        );
        self
    }
    /// Inserts every entry of `iter` into `keyed`.
    pub fn keyed_extend(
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
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        <P as ::core::ops::Deref>::Target: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::extend_from(&mut self.keyed, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `keyed`, and returns its value, if any.
    pub fn remove_key<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<M>>
    where
        M: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        <P as ::core::ops::Deref>::Target: ::core::marker::Sized,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.keyed, __vitrina_key)
    }
    /// Keeps only the entries of `keyed` for which `f` returns `true`.
    pub fn keyed_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<M>,
            &mut ::vitrina::Value<M>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        M: ::vitrina::Mapping,
        <P as ::core::ops::Deref>::Target: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::retain(&mut self.keyed, __vitrina_f);
        self
    }
}
