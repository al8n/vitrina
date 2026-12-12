pub struct S<T: Family, const N: usize = 2> {
    len: usize,
    marker: ::core::marker::PhantomData<T>,
}
impl<T: Family, const N: usize> S<T, { N }> {
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0(extra: T::Arg<N>) -> Self
    where
        for<'__vitrina_sized> ::vitrina::__private::PointeeOf<
            '__vitrina_sized,
            fn(&'__vitrina_sized ()) -> *const T::Arg<N>,
        >: ::core::marker::Sized,
    {
        Self {
            len: T::arg_len(&extra),
            marker: ::core::marker::PhantomData,
        }
    }
    /// Creates a new instance.
    pub fn from_alias(extra: T::Arg<N>) -> Self
    where
        for<'__vitrina_sized> ::vitrina::__private::PointeeOf<
            '__vitrina_sized,
            fn(&'__vitrina_sized ()) -> *const T::Arg<N>,
        >: ::core::marker::Sized,
    {
        Self::__vitrina_ctor_0(extra)
    }
}
