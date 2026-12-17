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
impl<T: ?Sized, A, B, C, D, E, F, G> S<T, A, B, C, D, E, F, G> {
    /// Takes `first` out, leaving its default value.
    pub fn take_first(&mut self) -> A
    where
        A: ::core::default::Default,
    {
        ::core::mem::take(&mut self.first)
    }
    /// Inserts `value` under `key` in `first`, and returns the value it replaces, if any.
    pub fn insert_first(
        &mut self,
        __vitrina_key: ::vitrina::Key<A>,
        __vitrina_value: Box<dyn Fn(T, u8)>,
    ) -> ::core::option::Option<Box<dyn Fn(T, u8)>>
    where
        A: ::vitrina::Mapping<Value = Box<dyn Fn(T, u8)>>,
        ::vitrina::Key<A>: ::core::marker::Sized,
        Box<dyn Fn(T, u8)>: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <A as ::vitrina::Mapping>::insert(
            &mut self.first,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Takes `middle` out, leaving its default value.
    pub fn take_middle(&mut self) -> B
    where
        B: ::core::default::Default,
    {
        ::core::mem::take(&mut self.middle)
    }
    /// Inserts `value` under `key` in `middle`, and returns the value it replaces, if any.
    pub fn insert_middle(
        &mut self,
        __vitrina_key: ::vitrina::Key<B>,
        __vitrina_value: Box<dyn FnMut(u8, T, u16)>,
    ) -> ::core::option::Option<Box<dyn FnMut(u8, T, u16)>>
    where
        B: ::vitrina::Mapping<Value = Box<dyn FnMut(u8, T, u16)>>,
        ::vitrina::Key<B>: ::core::marker::Sized,
        Box<dyn FnMut(u8, T, u16)>: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <B as ::vitrina::Mapping>::insert(
            &mut self.middle,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Takes `once` out, leaving its default value.
    pub fn take_once(&mut self) -> C
    where
        C: ::core::default::Default,
    {
        ::core::mem::take(&mut self.once)
    }
    /// Inserts `value` under `key` in `once`, and returns the value it replaces, if any.
    pub fn insert_once(
        &mut self,
        __vitrina_key: ::vitrina::Key<C>,
        __vitrina_value: Box<dyn FnOnce(T, u8)>,
    ) -> ::core::option::Option<Box<dyn FnOnce(T, u8)>>
    where
        C: ::vitrina::Mapping<Value = Box<dyn FnOnce(T, u8)>>,
        ::vitrina::Key<C>: ::core::marker::Sized,
        Box<dyn FnOnce(T, u8)>: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <C as ::vitrina::Mapping>::insert(&mut self.once, __vitrina_key, __vitrina_value)
    }
    /// Takes `alias` out, leaving its default value.
    pub fn take_alias(&mut self) -> D
    where
        D: ::core::default::Default,
    {
        ::core::mem::take(&mut self.alias)
    }
    /// Inserts `value` under `key` in `alias`, and returns the value it replaces, if any.
    pub fn insert_alias(
        &mut self,
        __vitrina_key: ::vitrina::Key<D>,
        __vitrina_value: Box<dyn Callback(T, u8)>,
    ) -> ::core::option::Option<Box<dyn Callback(T, u8)>>
    where
        D: ::vitrina::Mapping<Value = Box<dyn Callback(T, u8)>>,
        ::vitrina::Key<D>: ::core::marker::Sized,
        Box<dyn Callback(T, u8)>: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <D as ::vitrina::Mapping>::insert(
            &mut self.alias,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Takes `last` out, leaving its default value.
    pub fn take_last(&mut self) -> E
    where
        E: ::core::default::Default,
    {
        ::core::mem::take(&mut self.last)
    }
    /// Inserts `value` under `key` in `last`, and returns the value it replaces, if any.
    pub fn insert_last(
        &mut self,
        __vitrina_key: ::vitrina::Key<E>,
        __vitrina_value: Box<dyn Fn(u8, T)>,
    ) -> ::core::option::Option<Box<dyn Fn(u8, T)>>
    where
        E: ::vitrina::Mapping<Value = Box<dyn Fn(u8, T)>>,
        ::vitrina::Key<E>: ::core::marker::Sized,
        Box<dyn Fn(u8, T)>: ::core::marker::Sized,
    {
        <E as ::vitrina::Mapping>::insert(&mut self.last, __vitrina_key, __vitrina_value)
    }
    /// Takes `nested` out, leaving its default value.
    pub fn take_nested(&mut self) -> F
    where
        F: ::core::default::Default,
    {
        ::core::mem::take(&mut self.nested)
    }
    /// Inserts `value` under `key` in `nested`, and returns the value it replaces, if any.
    pub fn insert_nested(
        &mut self,
        __vitrina_key: ::vitrina::Key<F>,
        __vitrina_value: Box<dyn Fn(u8, [T; 2]) -> [T; 2]>,
    ) -> ::core::option::Option<Box<dyn Fn(u8, [T; 2]) -> [T; 2]>>
    where
        F: ::vitrina::Mapping<Value = Box<dyn Fn(u8, [T; 2]) -> [T; 2]>>,
        ::vitrina::Key<F>: ::core::marker::Sized,
        Box<dyn Fn(u8, [T; 2]) -> [T; 2]>: ::core::marker::Sized,
        T: ::core::marker::Sized,
    {
        <F as ::vitrina::Mapping>::insert(
            &mut self.nested,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Takes `bare` out, leaving its default value.
    pub fn take_bare(&mut self) -> G
    where
        G: ::core::default::Default,
    {
        ::core::mem::take(&mut self.bare)
    }
    /// Inserts `value` under `key` in `bare`, and returns the value it replaces, if any.
    pub fn insert_bare(
        &mut self,
        __vitrina_key: ::vitrina::Key<G>,
        __vitrina_value: fn(T, u8),
    ) -> ::core::option::Option<fn(T, u8)>
    where
        G: ::vitrina::Mapping<Value = fn(T, u8)>,
        ::vitrina::Key<G>: ::core::marker::Sized,
        fn(T, u8): ::core::marker::Sized,
    {
        <G as ::vitrina::Mapping>::insert(&mut self.bare, __vitrina_key, __vitrina_value)
    }
}
