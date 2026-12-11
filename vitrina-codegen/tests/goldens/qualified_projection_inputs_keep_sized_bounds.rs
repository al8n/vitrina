pub struct S<T: Source> {
    len: usize,
    marker: ::core::marker::PhantomData<T>,
}
impl<T: Source> S<T> {
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0(extra: <T as Source>::Arg) -> Self
    where
        <T as Source>::Arg: ::core::marker::Sized,
    {
        Self {
            len: T::len(&extra),
            marker: ::core::marker::PhantomData,
        }
    }
    /// Creates a new instance.
    pub fn from_extra(extra: <T as Source>::Arg) -> Self
    where
        <T as Source>::Arg: ::core::marker::Sized,
    {
        Self::__vitrina_ctor_0(extra)
    }
    #[inline(always)]
    fn __vitrina_ctor_1_0(__vitrina_value: <T as Source>::Arg) -> usize
    where
        <T as Source>::Arg: ::core::marker::Sized,
    {
        T::into_len(__vitrina_value)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_1(__vitrina_len: <T as Source>::Arg) -> Self
    where
        <T as Source>::Arg: ::core::marker::Sized,
    {
        Self {
            len: Self::__vitrina_ctor_1_0(__vitrina_len),
            marker: ::core::marker::PhantomData,
        }
    }
    /// Creates a new instance.
    pub fn from_conv(len: <T as Source>::Arg) -> Self
    where
        <T as Source>::Arg: ::core::marker::Sized,
    {
        Self::__vitrina_ctor_1(len)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_2(extra: <T as Super>::SuperArg) -> Self
    where
        for<'__vitrina> ::vitrina::__private::PointeeOf<
            '__vitrina,
            fn(&()) -> *const <T as Super>::SuperArg,
        >: ::core::marker::Sized,
    {
        Self {
            len: T::super_len(&extra),
            marker: ::core::marker::PhantomData,
        }
    }
    /// Creates a new instance.
    pub fn from_super(extra: <T as Super>::SuperArg) -> Self
    where
        for<'__vitrina> ::vitrina::__private::PointeeOf<
            '__vitrina,
            fn(&()) -> *const <T as Super>::SuperArg,
        >: ::core::marker::Sized,
    {
        Self::__vitrina_ctor_2(extra)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_3(extra: T::Prim<::core::primitive::u8>) -> Self
    where
        T::Prim<::core::primitive::u8>: ::core::marker::Sized,
    {
        Self {
            len: T::prim_len(&extra),
            marker: ::core::marker::PhantomData,
        }
    }
    /// Creates a new instance.
    pub fn from_prim(extra: T::Prim<::core::primitive::u8>) -> Self
    where
        T::Prim<::core::primitive::u8>: ::core::marker::Sized,
    {
        Self::__vitrina_ctor_3(extra)
    }
    /// Sets `len`.
    pub fn set_len(&mut self, __vitrina_value: <T as Source>::Arg) -> &mut Self
    where
        <T as Source>::Arg: ::core::marker::Sized,
    {
        self.len = T::into_len(__vitrina_value);
        self
    }
}
