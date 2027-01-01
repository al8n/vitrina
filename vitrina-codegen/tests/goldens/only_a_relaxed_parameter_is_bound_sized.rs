pub struct S<'a, T: ?Sized, U, P: ::core::ops::Deref, B> {
    parts: B,
    marker: ::core::marker::PhantomData<(&'a (), *const T, U, P)>,
}
#[allow(rustdoc::all)]
impl<'a, T: ?Sized, U, P: ::core::ops::Deref, B> S<'a, T, U, P, B> {
    /// Takes `parts` out, leaving the default of its type.
    pub fn take_parts(&mut self) -> B
    where
        B: ::vitrina::__private::TakeDefault,
        <P as ::core::ops::Deref>::Target: ::core::marker::Sized,
    {
        <B as ::vitrina::__private::TakeDefault>::take_default(&mut self.parts)
    }
    /// Adds `member` to `parts`, and returns whether it was not there.
    pub fn insert_part(
        &mut self,
        __vitrina_member: ::vitrina::Member<B>,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            ([T; 1], [U; 1], (u8, P::Target), W<'a, T>, ()),
            Out = ::vitrina::Member<B>,
        >,
        T: ::core::marker::Sized,
        <P as ::core::ops::Deref>::Target: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::insert(&mut self.parts, __vitrina_member)
    }
    /// Adds `member` to `parts` and returns `self`.
    #[must_use]
    pub fn with_part(mut self, __vitrina_member: ::vitrina::Member<B>) -> Self
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            ([T; 1], [U; 1], (u8, P::Target), W<'a, T>, ()),
            Out = ::vitrina::Member<B>,
        >,
        T: ::core::marker::Sized,
        Self: ::core::marker::Sized,
        <P as ::core::ops::Deref>::Target: ::core::marker::Sized,
    {
        let _ = <B as ::vitrina::Set>::insert(&mut self.parts, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `parts`.
    pub fn parts_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = ::vitrina::Member<B>>,
    ) -> &mut Self
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            ([T; 1], [U; 1], (u8, P::Target), W<'a, T>, ()),
            Out = ::vitrina::Member<B>,
        >,
        T: ::core::marker::Sized,
        <P as ::core::ops::Deref>::Target: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::extend_from(&mut self.parts, __vitrina_iter);
        self
    }
    /// Removes `member` from `parts`, and returns whether it was there.
    pub fn remove_part<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::SetLookup<__VitrinaI>,
        <P as ::core::ops::Deref>::Target: ::core::marker::Sized,
    {
        <B as ::vitrina::SetLookup<
            __VitrinaI,
        >>::remove(&mut self.parts, __vitrina_member)
    }
    /// Keeps only the members of `parts` for which `f` returns `true`.
    pub fn parts_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<B>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        B: ::vitrina::Set,
        Self: ::vitrina::__private::Witness<
            ([T; 1], [U; 1], (u8, P::Target), W<'a, T>, ()),
            Out = ::vitrina::Member<B>,
        >,
        T: ::core::marker::Sized,
        <P as ::core::ops::Deref>::Target: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::retain(&mut self.parts, __vitrina_f);
        self
    }
}
