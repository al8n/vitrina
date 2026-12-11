pub struct S {
    flag: bool,
    n: usize,
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_0<'__vitrina>(
        __vitrina_value: u8,
    ) -> ::core::result::Result<bool, &'__vitrina str> {
        ::core::result::Result::map_err(
            parse_flag(__vitrina_value),
            ::core::convert::From::from,
        )
    }
    #[inline(always)]
    #[allow(dead_code)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0(
        __vitrina_flag: u8,
        src: &str,
    ) -> ::core::result::Result<Self, &str> {
        ::core::result::Result::Ok(Self {
            flag: Self::__vitrina_ctor_0_0(__vitrina_flag)?,
            n: src.len(),
        })
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_new(flag: u8, src: &str) -> ::core::result::Result<Self, &str> {
        Self::__vitrina_ctor_0(flag, src)
    }
}
