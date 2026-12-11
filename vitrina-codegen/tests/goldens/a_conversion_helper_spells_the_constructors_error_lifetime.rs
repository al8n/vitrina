pub struct S<'a> {
    label: &'a str,
    flag: bool,
}
#[allow(single_use_lifetimes, clippy::needless_lifetimes)]
impl<'a> S<'a> {
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_1(__vitrina_value: u8) -> ::core::result::Result<bool, &'a str> {
        ::core::result::Result::map_err(
            parse_flag(__vitrina_value),
            ::core::convert::From::from,
        )
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_new(label: &'a str, flag: u8) -> ::core::result::Result<Self, &str> {
        ::core::result::Result::Ok(Self {
            label,
            flag: Self::__vitrina_ctor_0_1(flag)?,
        })
    }
}
