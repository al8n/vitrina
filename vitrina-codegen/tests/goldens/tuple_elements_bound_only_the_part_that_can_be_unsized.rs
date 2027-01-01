pub struct S<'a, 'b, T: ?Sized, B, M> {
    pairs: B,
    arrays: M,
    marker: ::core::marker::PhantomData<(&'a (), &'b (), *const T)>,
}
#[allow(rustdoc::all)]
impl<'a, 'b, T: ?Sized, B, M> S<'a, 'b, T, B, M> {
    /// Adds `member` to `pairs`, and returns whether it was not there.
    pub fn insert_pair(
        &mut self,
        __vitrina_member: ::vitrina::Member<B>,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            ((&'a T, T), (&'b T, T), ()),
            Out = ::vitrina::Member<B>,
        >,
        T: ::core::marker::Sized,
        T: 'a,
        T: 'b,
    {
        <B as ::vitrina::Set>::insert(&mut self.pairs, __vitrina_member)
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
        >: ::vitrina::__private::Witness<[(&'a T, T); 1], Out = ::vitrina::Key<M>>,
        T: ::core::marker::Sized,
        T: 'a,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<[(&'b T, T); 1], Out = ::vitrina::Value<M>>,
        T: 'b,
    {
        <M as ::vitrina::Mapping>::insert(
            &mut self.arrays,
            __vitrina_key,
            __vitrina_value,
        )
    }
}
