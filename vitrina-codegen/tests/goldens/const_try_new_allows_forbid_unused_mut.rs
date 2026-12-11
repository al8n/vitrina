pub struct S {
    value: u8,
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    #[forbid(unused_mut)]
    const fn __vitrina_ctor_0_0(
        __vitrina_value: u8,
    ) -> ::core::result::Result<u8, CtorErr> {
        let __vitrina_value = match check_u8(__vitrina_value) {
            ::core::result::Result::Ok(__vitrina_value) => __vitrina_value,
            ::core::result::Result::Err(__vitrina_err) => {
                return ::core::result::Result::Err(__vitrina_err);
            }
        };
        ::core::result::Result::Ok(__vitrina_value)
    }
    /// Creates a new instance, returning an error if a conversion fails.
    #[forbid(unused_mut)]
    pub const fn try_new(value: u8) -> ::core::result::Result<Self, CtorErr> {
        ::core::result::Result::Ok(Self {
            value: match Self::__vitrina_ctor_0_0(value) {
                ::core::result::Result::Ok(__vitrina_value) => __vitrina_value,
                ::core::result::Result::Err(__vitrina_err) => {
                    return ::core::result::Result::Err(__vitrina_err);
                }
            },
        })
    }
}
