pub struct S<T: Family, const N: usize = 2> {
    len: usize,
    marker: ::core::marker::PhantomData<T>,
}
#[allow(rustdoc::all)]
impl<T: Family, const N: usize> S<T, { N }> {
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0(extra: T::Arg<N<'_>>) -> Self
    where
        for<'a> T::Arg<N<'a>>: ::core::marker::Sized,
    {
        Self {
            len: T::arg_len(&extra),
            marker: ::core::marker::PhantomData,
        }
    }
    /// Creates a new instance.
    pub fn from_alias(extra: T::Arg<N<'_>>) -> Self
    where
        for<'a> T::Arg<N<'a>>: ::core::marker::Sized,
    {
        Self::__vitrina_ctor_0(extra)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_1(extra: T::Chunk<{ N }>) -> Self
    where
        T::Chunk<{ N }>: ::core::marker::Sized,
    {
        Self {
            len: T::chunk_len(&extra),
            marker: ::core::marker::PhantomData,
        }
    }
    /// Creates a new instance.
    pub fn from_const(extra: T::Chunk<{ N }>) -> Self
    where
        T::Chunk<{ N }>: ::core::marker::Sized,
    {
        Self::__vitrina_ctor_1(extra)
    }
}
