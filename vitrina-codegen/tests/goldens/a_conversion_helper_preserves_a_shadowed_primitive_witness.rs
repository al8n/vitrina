pub struct S {
    value: u8,
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0_0(
        __vitrina_value: u8,
        _: ::core::marker::PhantomData<*const bool>,
    ) -> ::core::result::Result<u8, &str> {
        let __vitrina_value = parse_u8(__vitrina_value)?;
        ::core::result::Result::Ok(__vitrina_value)
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_new(value: u8, _ctx: bool) -> ::core::result::Result<Self, &str> {
        ::core::result::Result::Ok(Self {
            value: Self::__vitrina_ctor_0_0(value, ::core::marker::PhantomData)?,
        })
    }
}
