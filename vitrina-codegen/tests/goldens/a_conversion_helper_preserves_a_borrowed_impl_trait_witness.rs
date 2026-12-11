pub struct S {
    n: u8,
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0_0(
        __vitrina_value: String,
        _: ::core::marker::PhantomData<*const Ctx<impl ::core::marker::Copy>>,
    ) -> ::core::result::Result<u8, &str> {
        let __vitrina_value = parse_str(__vitrina_value)?;
        ::core::result::Result::Ok(__vitrina_value)
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_new(
        n: String,
        _ctx: Ctx<impl ::core::marker::Copy>,
    ) -> ::core::result::Result<Self, &str> {
        let __vitrina_witness_1 = ::vitrina::__private::witness(&_ctx);
        let _ = __vitrina_witness_1;
        ::core::result::Result::Ok(Self {
            n: Self::__vitrina_ctor_0_0(n, __vitrina_witness_1)?,
        })
    }
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_1_0<'__vitrina>(
        __vitrina_value: String,
    ) -> ::core::result::Result<u8, &'__vitrina str> {
        let __vitrina_value = parse_str(__vitrina_value)?;
        ::core::result::Result::Ok(__vitrina_value)
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_ref(
        n: String,
        _ctx: &impl ::core::fmt::Debug,
    ) -> ::core::result::Result<Self, &str> {
        ::core::result::Result::Ok(Self {
            n: Self::__vitrina_ctor_1_0(n)?,
        })
    }
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_2_0<'__vitrina>(
        __vitrina_value: String,
    ) -> ::core::result::Result<u8, &'__vitrina str> {
        let __vitrina_value = parse_str(__vitrina_value)?;
        ::core::result::Result::Ok(__vitrina_value)
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_tup(
        n: String,
        _ctx: (&str, impl ::core::marker::Copy),
    ) -> ::core::result::Result<Self, &str> {
        ::core::result::Result::Ok(Self {
            n: Self::__vitrina_ctor_2_0(n)?,
        })
    }
}
