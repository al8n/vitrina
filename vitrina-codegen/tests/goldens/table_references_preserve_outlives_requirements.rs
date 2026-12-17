pub struct S<'a, 'b, T, M, N, C, F> {
    direct: M,
    nested: N,
    callback: C,
    free: F,
    marker: ::core::marker::PhantomData<(&'a (), &'b (), T)>,
}
impl<'a, 'b, T, M, N, C, F> S<'a, 'b, T, M, N, C, F> {
    /// Returns the number of entries in `direct`.
    pub fn direct_len(&self) -> ::core::primitive::usize
    where
        M: ::vitrina::Mapping,
    {
        <M as ::vitrina::Mapping>::len(&self.direct)
    }
    /// Inserts `value` under `key` in `direct`, and returns the value it replaces, if any.
    pub fn insert_direct(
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
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<&'a T, Out = ::vitrina::Value<M>>,
        T: 'a,
    {
        <M as ::vitrina::Mapping>::insert(
            &mut self.direct,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Inserts `value` under `key` in `nested`, and returns the value it replaces, if any.
    pub fn insert_nested(
        &mut self,
        __vitrina_key: ::vitrina::Key<N>,
        __vitrina_value: ::vitrina::Value<N>,
    ) -> ::core::option::Option<::vitrina::Value<N>>
    where
        N: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<N>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<N>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            (&'a T, &'a T, &'a &'b T),
            Out = ::vitrina::Value<N>,
        >,
        &'a T: ::core::marker::Sized,
        T: 'a,
        &'b T: 'a,
        T: 'b,
    {
        <N as ::vitrina::Mapping>::insert(
            &mut self.nested,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Inserts `value` under `key` in `callback`, and returns the value it replaces, if any.
    pub fn insert_callback(
        &mut self,
        __vitrina_key: ::vitrina::Key<C>,
        __vitrina_value: ::vitrina::Value<C>,
    ) -> ::core::option::Option<::vitrina::Value<C>>
    where
        C: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<C>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<C>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<fn(&'static T), Out = ::vitrina::Value<C>>,
        T: 'static,
    {
        <C as ::vitrina::Mapping>::insert(
            &mut self.callback,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Inserts `value` under `key` in `free`, and returns the value it replaces, if any.
    pub fn insert_free(
        &mut self,
        __vitrina_key: ::vitrina::Key<F>,
        __vitrina_value: ::vitrina::Value<F>,
    ) -> ::core::option::Option<::vitrina::Value<F>>
    where
        F: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<F>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<F>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<fn(&'a T), Out = ::vitrina::Value<F>>,
        T: 'a,
    {
        <F as ::vitrina::Mapping>::insert(&mut self.free, __vitrina_key, __vitrina_value)
    }
}
