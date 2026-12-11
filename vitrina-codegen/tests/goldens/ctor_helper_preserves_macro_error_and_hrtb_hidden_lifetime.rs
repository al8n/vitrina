pub struct S {
    n: u8,
}
impl S {
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0_0(
        __vitrina_value: u8,
        _: ::core::marker::PhantomData<*const &str>,
    ) -> ::core::result::Result<u8, err!('_)> {
        let __vitrina_value = parse_u8(__vitrina_value)?;
        ::core::result::Result::Ok(__vitrina_value)
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_err(n: u8, _src: &str) -> ::core::result::Result<Self, err!('_)> {
        ::core::result::Result::Ok(Self {
            n: Self::__vitrina_ctor_0_0(n, ::core::marker::PhantomData)?,
        })
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_1_0(
        __vitrina_value: u8,
        _: ::core::marker::PhantomData<*const *const dyn for<'a> Op<'a, Input>>,
    ) -> ::core::result::Result<u8, &str> {
        let __vitrina_value = parse_u8(__vitrina_value)?;
        ::core::result::Result::Ok(__vitrina_value)
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_hrtb(
        n: u8,
        _cb: *const dyn for<'a> Op<'a, Input>,
    ) -> ::core::result::Result<Self, &str> {
        ::core::result::Result::Ok(Self {
            n: Self::__vitrina_ctor_1_0(n, ::core::marker::PhantomData)?,
        })
    }
}
