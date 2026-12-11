pub struct S {
    tag: &'static [u8],
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_0(
        __vitrina_value: u8,
    ) -> ::core::result::Result<&'static [u8], ()> {
        let __vitrina_value = magic(__vitrina_value)?;
        ::core::result::Result::Ok(__vitrina_value)
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_new(tag: u8) -> ::core::result::Result<Self, ()> {
        ::core::result::Result::Ok(Self {
            tag: Self::__vitrina_ctor_0_0(tag)?,
        })
    }
    #[inline(always)]
    #[allow(dead_code)]
    const fn __vitrina_ctor_1_0(
        __vitrina_value: u8,
    ) -> ::core::result::Result<&'static [u8], ()> {
        let __vitrina_value = match magic(__vitrina_value) {
            #[allow(unused_mut)]
            ::core::result::Result::Ok(mut __vitrina_value) => __vitrina_value,
            #[allow(unused_mut)]
            ::core::result::Result::Err(mut __vitrina_err) => {
                return ::core::result::Result::Err(__vitrina_err);
            }
        };
        ::core::result::Result::Ok(__vitrina_value)
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub const fn try_make(tag: u8) -> ::core::result::Result<Self, ()> {
        ::core::result::Result::Ok(Self {
            tag: match Self::__vitrina_ctor_1_0(tag) {
                #[allow(unused_mut)]
                ::core::result::Result::Ok(mut __vitrina_value) => __vitrina_value,
                #[allow(unused_mut)]
                ::core::result::Result::Err(mut __vitrina_err) => {
                    return ::core::result::Result::Err(__vitrina_err);
                }
            },
        })
    }
}
