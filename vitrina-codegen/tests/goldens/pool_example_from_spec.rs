pub struct Pool {
    name: Name,
    size: usize,
    items: Vec<Item>,
    retries: u32,
}
impl Pool {
    /// Creates a new instance.
    pub const fn new(__vitrina_name: Name, __vitrina_retries: u32) -> Self {
        Self {
            name: __vitrina_name,
            size: 8,
            items: Vec::new(),
            retries: __vitrina_retries,
        }
    }
    /// Creates a new instance.
    pub fn with_capacity(
        __vitrina_name: Name,
        __vitrina_retries: u32,
        cap: usize,
    ) -> Self {
        Self {
            name: __vitrina_name,
            size: 8,
            items: Vec::with_capacity(cap),
            retries: __vitrina_retries,
        }
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_new(
        __vitrina_name: &str,
        __vitrina_retries: u32,
    ) -> ::core::result::Result<Self, ConfigError> {
        ::core::result::Result::Ok(Self {
            name: parse_name(__vitrina_name)?,
            size: 8,
            items: Vec::new(),
            retries: __vitrina_retries,
        })
    }
}
#[automatically_derived]
impl ::core::default::Default for Pool {
    fn default() -> Self {
        Self {
            name: ::core::default::Default::default(),
            size: 8,
            items: Vec::new(),
            retries: 3,
        }
    }
}
