pub struct S {
    port: u16,
    limit: u32,
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    const fn __vitrina_ctor_0_0(
        __vitrina_value: u16,
    ) -> ::core::result::Result<u16, PortError> {
        let __vitrina_value = match validate_port(__vitrina_value) {
            #[allow(unused_mut)]
            ::core::result::Result::Ok(mut __vitrina_value) => __vitrina_value,
            #[allow(unused_mut)]
            ::core::result::Result::Err(mut __vitrina_err) => {
                return ::core::result::Result::Err(__vitrina_err);
            }
        };
        ::core::result::Result::Ok(__vitrina_value)
    }
    #[inline(always)]
    #[allow(dead_code)]
    const fn __vitrina_ctor_0_1() -> u32 {
        16
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub const fn try_new(port: u16) -> ::core::result::Result<Self, PortError> {
        ::core::result::Result::Ok(Self {
            port: match Self::__vitrina_ctor_0_0(port) {
                #[allow(unused_mut)]
                ::core::result::Result::Ok(mut __vitrina_value) => __vitrina_value,
                #[allow(unused_mut)]
                ::core::result::Result::Err(mut __vitrina_err) => {
                    return ::core::result::Result::Err(__vitrina_err);
                }
            },
            limit: Self::__vitrina_ctor_0_1(),
        })
    }
}
