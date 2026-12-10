pub struct S {
    port: u16,
    host: String,
}
impl S {
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_new(port: &str, host: &str) -> ::core::result::Result<Self, ConfigError> {
        ::core::result::Result::Ok(Self {
            port: parse_port(port)?,
            host: check_host(host)?,
        })
    }
}
