pub struct S<M: ?Sized> {
    m: M,
}
#[allow(rustdoc::all)]
impl<M: ?Sized> S<M> {
    /// Clears `m`.
    pub fn clear_m(&mut self) -> &mut Self
    where
        M: ::vitrina::Set,
    {
        <M as ::vitrina::Set>::clear(&mut self.m);
        self
    }
    /// Clears `m` and returns `self`.
    #[must_use]
    pub fn without_m(mut self) -> Self
    where
        M: ::vitrina::Set,
        Self: ::core::marker::Sized,
    {
        <M as ::vitrina::Set>::clear(&mut self.m);
        self
    }
    /// Takes `m` out, leaving the default of its type.
    pub fn take_m(&mut self) -> M
    where
        M: ::vitrina::__private::TakeDefault,
    {
        <M as ::vitrina::__private::TakeDefault>::take_default(&mut self.m)
    }
    /// Returns the number of members of `m`.
    pub fn m_len(&self) -> ::core::primitive::usize
    where
        M: ::vitrina::Set,
    {
        <M as ::vitrina::Set>::len(&self.m)
    }
    /// Returns whether `m` has no member.
    pub fn m_is_empty(&self) -> ::core::primitive::bool
    where
        M: ::vitrina::Set,
    {
        <M as ::vitrina::Set>::is_empty(&self.m)
    }
    /// Returns whether `m` holds `member`.
    pub fn contains_member<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        M: ::vitrina::SetLookup<__VitrinaI>,
    {
        <M as ::vitrina::SetLookup<__VitrinaI>>::contains(&self.m, __vitrina_member)
    }
    /// Adds `member` to `m`, and returns whether it was not there.
    pub fn insert_member(
        &mut self,
        __vitrina_member: ::vitrina::Member<M>,
    ) -> ::core::primitive::bool
    where
        M: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<M>, (Self,)>: ::core::marker::Sized,
    {
        <M as ::vitrina::Set>::insert(&mut self.m, __vitrina_member)
    }
    /// Adds `member` to `m` and returns `self`.
    #[must_use]
    pub fn with_member(mut self, __vitrina_member: ::vitrina::Member<M>) -> Self
    where
        M: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<M>, (Self,)>: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        let _ = <M as ::vitrina::Set>::insert(&mut self.m, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `m`.
    pub fn m_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = ::vitrina::Member<M>>,
    ) -> &mut Self
    where
        M: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<M>, (Self,)>: ::core::marker::Sized,
    {
        <M as ::vitrina::Set>::extend_from(&mut self.m, __vitrina_iter);
        self
    }
    /// Removes `member` from `m`, and returns whether it was there.
    pub fn remove_member<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        M: ::vitrina::SetLookup<__VitrinaI>,
    {
        <M as ::vitrina::SetLookup<__VitrinaI>>::remove(&mut self.m, __vitrina_member)
    }
    /// Keeps only the members of `m` for which `f` returns `true`.
    pub fn m_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<M>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        M: ::vitrina::Set,
    {
        <M as ::vitrina::Set>::retain(&mut self.m, __vitrina_f);
        self
    }
}
