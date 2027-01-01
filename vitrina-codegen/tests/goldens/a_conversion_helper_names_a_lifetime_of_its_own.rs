pub struct S {
    flag: bool,
    n: usize,
}
#[allow(rustdoc::all)]
impl S {
    #[inline(always)]
    fn __vitrina_ctor_0_0(
        __vitrina_value: u8,
        _: ::core::marker::PhantomData<*const &str>,
    ) -> ::core::result::Result<bool, &str> {
        let __vitrina_value: bool = parse_flag(__vitrina_value)?;
        ::core::result::Result::Ok(__vitrina_value)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0(
        __vitrina_flag: u8,
        src: &str,
    ) -> ::core::result::Result<Self, &str> {
        ::core::result::Result::Ok(Self {
            flag: Self::__vitrina_ctor_0_0(__vitrina_flag, ::core::marker::PhantomData)?,
            n: src.len(),
        })
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_new(flag: u8, src: &str) -> ::core::result::Result<Self, &str> {
        Self::__vitrina_ctor_0(flag, src)
    }
}
