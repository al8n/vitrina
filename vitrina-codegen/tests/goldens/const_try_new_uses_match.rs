pub struct S {
    port: u16,
    limit: u32,
}
impl S {
    /// Creates a new instance, returning an error if a conversion fails.
    pub const fn try_new(port: u16) -> ::core::result::Result<Self, PortError> {
        ::core::result::Result::Ok(Self {
            port: match validate_port(port) {
                ::core::result::Result::Ok(value) => value,
                ::core::result::Result::Err(err) => {
                    return ::core::result::Result::Err(err);
                }
            },
            limit: 16,
        })
    }
}
