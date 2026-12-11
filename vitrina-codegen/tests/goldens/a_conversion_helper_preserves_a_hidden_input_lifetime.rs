pub struct S {
    n: u8,
    len: usize,
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0_0(
        __vitrina_value: u8,
        _: ::core::marker::PhantomData<*const Input>,
    ) -> ::core::result::Result<u8, &str> {
        let __vitrina_value = parse_n(__vitrina_value)?;
        ::core::result::Result::Ok(__vitrina_value)
    }
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_1(__vitrina_value: Input) -> usize {
        input_len(__vitrina_value)
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_new(n: u8, len: Input) -> ::core::result::Result<Self, &str> {
        ::core::result::Result::Ok(Self {
            n: Self::__vitrina_ctor_0_0(n, ::core::marker::PhantomData)?,
            len: Self::__vitrina_ctor_0_1(len),
        })
    }
}
