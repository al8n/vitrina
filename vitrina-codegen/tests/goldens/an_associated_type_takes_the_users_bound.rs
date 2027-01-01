pub struct S<'a, 'b, P: Tr<'a>, B, C> {
    pairs: B,
    wrapped: C,
    marker: ::core::marker::PhantomData<(&'a (), &'b (), P)>,
}
#[allow(rustdoc::all)]
impl<'a, 'b, P: Tr<'a>, B, C> S<'a, 'b, P, B, C> {
    /// Takes `pairs` out, leaving the default of its type.
    pub fn take_pairs(&mut self) -> B
    where
        B: ::vitrina::__private::TakeDefault,
        <P as Tr<'a>>::Out: ::core::marker::Sized,
    {
        <B as ::vitrina::__private::TakeDefault>::take_default(&mut self.pairs)
    }
    /// Adds `member` to `pairs`, and returns whether it was not there.
    pub fn insert_pair(
        &mut self,
        __vitrina_member: ::vitrina::Member<B>,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::Set,
        Self: ::vitrina::__private::Witness<
            (<P as Tr<'a>>::Out, u8),
            Out = ::vitrina::Member<B>,
        >,
        <P as Tr<'a>>::Out: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::insert(&mut self.pairs, __vitrina_member)
    }
    /// Adds `member` to `pairs` and returns `self`.
    #[must_use]
    pub fn with_pair(mut self, __vitrina_member: ::vitrina::Member<B>) -> Self
    where
        B: ::vitrina::Set,
        Self: ::vitrina::__private::Witness<
            (<P as Tr<'a>>::Out, u8),
            Out = ::vitrina::Member<B>,
        >,
        Self: ::core::marker::Sized,
        <P as Tr<'a>>::Out: ::core::marker::Sized,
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
        Self: ::vitrina::__private::Witness<
            (<P as Tr<'a>>::Out, u8),
            Out = ::vitrina::Member<B>,
        >,
        <P as Tr<'a>>::Out: ::core::marker::Sized,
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
        <P as Tr<'a>>::Out: ::core::marker::Sized,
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
            (<P as Tr<'a>>::Out, u8),
            Out = ::vitrina::Member<B>,
        >,
        <P as Tr<'a>>::Out: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::retain(&mut self.pairs, __vitrina_f);
        self
    }
    /// Takes `wrapped` out, leaving the default of its type.
    pub fn take_wrapped(&mut self) -> C
    where
        C: ::vitrina::__private::TakeDefault,
        <P as Tr<'a>>::Out: ::core::marker::Sized,
    {
        <C as ::vitrina::__private::TakeDefault>::take_default(&mut self.wrapped)
    }
    /// Adds `member` to `wrapped`, and returns whether it was not there.
    pub fn insert_wrap(
        &mut self,
        __vitrina_member: ::vitrina::Member<C>,
    ) -> ::core::primitive::bool
    where
        C: ::vitrina::Set,
        Self: ::vitrina::__private::Witness<
            (W<'a, <P as Tr<'a>>::Out>, W<'b, <P as Tr<'a>>::Out>, ()),
            Out = ::vitrina::Member<C>,
        >,
        <P as Tr<'a>>::Out: ::core::marker::Sized,
    {
        <C as ::vitrina::Set>::insert(&mut self.wrapped, __vitrina_member)
    }
    /// Adds `member` to `wrapped` and returns `self`.
    #[must_use]
    pub fn with_wrap(mut self, __vitrina_member: ::vitrina::Member<C>) -> Self
    where
        C: ::vitrina::Set,
        Self: ::vitrina::__private::Witness<
            (W<'a, <P as Tr<'a>>::Out>, W<'b, <P as Tr<'a>>::Out>, ()),
            Out = ::vitrina::Member<C>,
        >,
        Self: ::core::marker::Sized,
        <P as Tr<'a>>::Out: ::core::marker::Sized,
    {
        let _ = <C as ::vitrina::Set>::insert(&mut self.wrapped, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `wrapped`.
    pub fn wrapped_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = ::vitrina::Member<C>>,
    ) -> &mut Self
    where
        C: ::vitrina::Set,
        Self: ::vitrina::__private::Witness<
            (W<'a, <P as Tr<'a>>::Out>, W<'b, <P as Tr<'a>>::Out>, ()),
            Out = ::vitrina::Member<C>,
        >,
        <P as Tr<'a>>::Out: ::core::marker::Sized,
    {
        <C as ::vitrina::Set>::extend_from(&mut self.wrapped, __vitrina_iter);
        self
    }
    /// Removes `member` from `wrapped`, and returns whether it was there.
    pub fn remove_wrap<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        C: ::vitrina::SetLookup<__VitrinaI>,
        <P as Tr<'a>>::Out: ::core::marker::Sized,
    {
        <C as ::vitrina::SetLookup<
            __VitrinaI,
        >>::remove(&mut self.wrapped, __vitrina_member)
    }
    /// Keeps only the members of `wrapped` for which `f` returns `true`.
    pub fn wrapped_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<C>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        C: ::vitrina::Set,
        Self: ::vitrina::__private::Witness<
            (W<'a, <P as Tr<'a>>::Out>, W<'b, <P as Tr<'a>>::Out>, ()),
            Out = ::vitrina::Member<C>,
        >,
        <P as Tr<'a>>::Out: ::core::marker::Sized,
    {
        <C as ::vitrina::Set>::retain(&mut self.wrapped, __vitrina_f);
        self
    }
}
