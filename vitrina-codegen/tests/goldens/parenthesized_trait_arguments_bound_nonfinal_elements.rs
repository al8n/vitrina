pub struct S<T: ?Sized, A, B, C, D, E, F, G> {
    first: A,
    middle: B,
    once: C,
    alias: D,
    last: E,
    nested: F,
    bare: G,
    marker: ::core::marker::PhantomData<fn(&T)>,
}
#[allow(rustdoc::all)]
impl<T: ?Sized, A, B, C, D, E, F, G> S<T, A, B, C, D, E, F, G> {
    /// Takes `first` out, leaving the default of its type.
    pub fn take_first(&mut self) -> A
    where
        A: ::vitrina::__private::TakeDefault,
    {
        <A as ::vitrina::__private::TakeDefault>::take_default(&mut self.first)
    }
    /// Inserts `value` under `key` in `first`, and returns the value it replaces, if any.
    pub fn insert_first(
        &mut self,
        __vitrina_key: ::vitrina::Key<A>,
        __vitrina_value: ::vitrina::Value<A>,
    ) -> ::core::option::Option<::vitrina::Value<A>>
    where
        A: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<A>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<A>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<Box<dyn Fn(T, u8)>, Out = ::vitrina::Value<A>>,
        T: ::core::marker::Sized,
    {
        <A as ::vitrina::Mapping>::insert(
            &mut self.first,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Takes `middle` out, leaving the default of its type.
    pub fn take_middle(&mut self) -> B
    where
        B: ::vitrina::__private::TakeDefault,
    {
        <B as ::vitrina::__private::TakeDefault>::take_default(&mut self.middle)
    }
    /// Inserts `value` under `key` in `middle`, and returns the value it replaces, if any.
    pub fn insert_middle(
        &mut self,
        __vitrina_key: ::vitrina::Key<B>,
        __vitrina_value: ::vitrina::Value<B>,
    ) -> ::core::option::Option<::vitrina::Value<B>>
    where
        B: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<B>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<B>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            Box<dyn FnMut(u8, T, u16)>,
            Out = ::vitrina::Value<B>,
        >,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::Mapping>::insert(
            &mut self.middle,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Takes `once` out, leaving the default of its type.
    pub fn take_once(&mut self) -> C
    where
        C: ::vitrina::__private::TakeDefault,
    {
        <C as ::vitrina::__private::TakeDefault>::take_default(&mut self.once)
    }
    /// Inserts `value` under `key` in `once`, and returns the value it replaces, if any.
    pub fn insert_once(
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
        >: ::vitrina::__private::Witness<
            Box<dyn FnOnce(T, u8)>,
            Out = ::vitrina::Value<C>,
        >,
        T: ::core::marker::Sized,
    {
        <C as ::vitrina::Mapping>::insert(&mut self.once, __vitrina_key, __vitrina_value)
    }
    /// Takes `alias` out, leaving the default of its type.
    pub fn take_alias(&mut self) -> D
    where
        D: ::vitrina::__private::TakeDefault,
    {
        <D as ::vitrina::__private::TakeDefault>::take_default(&mut self.alias)
    }
    /// Inserts `value` under `key` in `alias`, and returns the value it replaces, if any.
    pub fn insert_alias(
        &mut self,
        __vitrina_key: ::vitrina::Key<D>,
        __vitrina_value: ::vitrina::Value<D>,
    ) -> ::core::option::Option<::vitrina::Value<D>>
    where
        D: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<D>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<D>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            Box<dyn Callback(T, u8)>,
            Out = ::vitrina::Value<D>,
        >,
        T: ::core::marker::Sized,
    {
        <D as ::vitrina::Mapping>::insert(
            &mut self.alias,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Takes `last` out, leaving the default of its type.
    pub fn take_last(&mut self) -> E
    where
        E: ::vitrina::__private::TakeDefault,
    {
        <E as ::vitrina::__private::TakeDefault>::take_default(&mut self.last)
    }
    /// Inserts `value` under `key` in `last`, and returns the value it replaces, if any.
    pub fn insert_last(
        &mut self,
        __vitrina_key: ::vitrina::Key<E>,
        __vitrina_value: ::vitrina::Value<E>,
    ) -> ::core::option::Option<::vitrina::Value<E>>
    where
        E: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<E>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<E>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<Box<dyn Fn(u8, T)>, Out = ::vitrina::Value<E>>,
    {
        <E as ::vitrina::Mapping>::insert(&mut self.last, __vitrina_key, __vitrina_value)
    }
    /// Takes `nested` out, leaving the default of its type.
    pub fn take_nested(&mut self) -> F
    where
        F: ::vitrina::__private::TakeDefault,
    {
        <F as ::vitrina::__private::TakeDefault>::take_default(&mut self.nested)
    }
    /// Inserts `value` under `key` in `nested`, and returns the value it replaces, if any.
    pub fn insert_nested(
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
        >: ::vitrina::__private::Witness<
            Box<dyn Fn(u8, [T; 2]) -> [T; 2]>,
            Out = ::vitrina::Value<F>,
        >,
        T: ::core::marker::Sized,
    {
        <F as ::vitrina::Mapping>::insert(
            &mut self.nested,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Takes `bare` out, leaving the default of its type.
    pub fn take_bare(&mut self) -> G
    where
        G: ::vitrina::__private::TakeDefault,
    {
        <G as ::vitrina::__private::TakeDefault>::take_default(&mut self.bare)
    }
    /// Inserts `value` under `key` in `bare`, and returns the value it replaces, if any.
    pub fn insert_bare(
        &mut self,
        __vitrina_key: ::vitrina::Key<G>,
        __vitrina_value: ::vitrina::Value<G>,
    ) -> ::core::option::Option<::vitrina::Value<G>>
    where
        G: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<G>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<G>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<fn(T, u8), Out = ::vitrina::Value<G>>,
    {
        <G as ::vitrina::Mapping>::insert(&mut self.bare, __vitrina_key, __vitrina_value)
    }
}
