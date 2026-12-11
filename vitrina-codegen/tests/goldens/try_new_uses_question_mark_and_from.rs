pub struct S {
    port: u16,
    host: String,
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_0(
        __vitrina_value: &str,
    ) -> ::core::result::Result<u16, ConfigError> {
        let __vitrina_value = parse_port(__vitrina_value)?;
        ::core::result::Result::Ok(__vitrina_value)
    }
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_1(
        __vitrina_value: &str,
    ) -> ::core::result::Result<String, ConfigError> {
        let __vitrina_value = check_host(__vitrina_value)?;
        ::core::result::Result::Ok(__vitrina_value)
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_new(port: &str, host: &str) -> ::core::result::Result<Self, ConfigError> {
        ::core::result::Result::Ok(Self {
            port: Self::__vitrina_ctor_0_0(port)?,
            host: Self::__vitrina_ctor_0_1(host)?,
        })
    }
}
