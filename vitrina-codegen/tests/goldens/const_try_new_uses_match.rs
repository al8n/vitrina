pub struct S {
    port: u16,
    limit: u32,
}
impl S {
    /// Creates a new instance, returning an error if a conversion fails.
    pub const fn try_new(
        __vitrina_port: u16,
    ) -> ::core::result::Result<Self, PortError> {
        ::core::result::Result::Ok(Self {
            port: match validate_port(__vitrina_port) {
                #[allow(unused_mut)]
                ::core::result::Result::Ok(mut __vitrina_value) => __vitrina_value,
                #[allow(unused_mut)]
                ::core::result::Result::Err(mut __vitrina_err) => {
                    return ::core::result::Result::Err(__vitrina_err);
                }
            },
            limit: 16,
        })
    }
}
