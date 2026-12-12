pub struct S<T: Codec> {
    witness_1: usize,
    fixed: ::core::marker::PhantomData<T>,
}
impl<T: Codec> S<T> {
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    const fn __vitrina_ctor_0_0(
        __vitrina_value: impl ::core::marker::Copy,
        _: ::core::marker::PhantomData<*const &impl ::core::marker::Copy>,
        _: ::core::marker::PhantomData<*const u8>,
    ) -> ::core::result::Result<usize, &str> {
        let __vitrina_value = match size_of_copy(__vitrina_value) {
            ::core::result::Result::Ok(__vitrina_value) => __vitrina_value,
            ::core::result::Result::Err(__vitrina_err) => {
                return ::core::result::Result::Err(__vitrina_err);
            }
        };
        ::core::result::Result::Ok(__vitrina_value)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    const fn __vitrina_ctor_0(
        __vitrina_witness_1: impl ::core::marker::Copy,
        _src: &impl ::core::marker::Copy,
        _marker: u8,
    ) -> ::core::result::Result<Self, &str> {
        let __vitrina_witness_1_ = ::vitrina::__private::witness(&_src);
        let _ = __vitrina_witness_1_;
        ::core::result::Result::Ok(Self {
            witness_1: match Self::__vitrina_ctor_0_0(
                __vitrina_witness_1,
                __vitrina_witness_1_,
                ::core::marker::PhantomData,
            ) {
                ::core::result::Result::Ok(__vitrina_value) => __vitrina_value,
                ::core::result::Result::Err(__vitrina_err) => {
                    return ::core::result::Result::Err(__vitrina_err);
                }
            },
            fixed: ::core::marker::PhantomData,
        })
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub const fn try_new(
        witness_1: impl ::core::marker::Copy,
        _src: &impl ::core::marker::Copy,
        _marker: u8,
    ) -> ::core::result::Result<Self, &str> {
        Self::__vitrina_ctor_0(witness_1, _src, _marker)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_1_0(
        __vitrina_value: usize,
        _: ::core::marker::PhantomData<*const input!()>,
    ) -> ::core::result::Result<usize, &str> {
        let __vitrina_value = check_usize(__vitrina_value)?;
        ::core::result::Result::Ok(__vitrina_value)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_1(
        __vitrina_witness_1: usize,
        _src: input!(),
    ) -> ::core::result::Result<Self, &str> {
        let __vitrina_witness_1_ = ::vitrina::__private::witness(&_src);
        let _ = __vitrina_witness_1_;
        ::core::result::Result::Ok(Self {
            witness_1: Self::__vitrina_ctor_1_0(
                __vitrina_witness_1,
                __vitrina_witness_1_,
            )?,
            fixed: ::core::marker::PhantomData,
        })
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_macro(
        witness_1: usize,
        _src: input!(),
    ) -> ::core::result::Result<Self, &str> {
        Self::__vitrina_ctor_1(witness_1, _src)
    }
    #[inline(always)]
    fn __vitrina_ctor_2_0(__vitrina_value: T::Arg<Input>) -> usize
    where
        for<'__vitrina_sized> ::vitrina::__private::PointeeOf<
            '__vitrina_sized,
            fn(&'__vitrina_sized ()) -> *const T::Arg<Input>,
        >: ::core::marker::Sized,
    {
        T::arg_len(__vitrina_value)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_2(__vitrina_witness_1: T::Arg<Input>) -> Self
    where
        for<'__vitrina_sized> ::vitrina::__private::PointeeOf<
            '__vitrina_sized,
            fn(&'__vitrina_sized ()) -> *const T::Arg<Input>,
        >: ::core::marker::Sized,
    {
        Self {
            witness_1: Self::__vitrina_ctor_2_0(__vitrina_witness_1),
            fixed: ::core::marker::PhantomData,
        }
    }
    /// Creates a new instance.
    pub fn from_proj(witness_1: T::Arg<Input>) -> Self
    where
        for<'__vitrina_sized> ::vitrina::__private::PointeeOf<
            '__vitrina_sized,
            fn(&'__vitrina_sized ()) -> *const T::Arg<Input>,
        >: ::core::marker::Sized,
    {
        Self::__vitrina_ctor_2(witness_1)
    }
}
