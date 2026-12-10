pub struct Pool {
    name: Name,
    size: usize,
    items: Vec<Item>,
    retries: u32,
}
impl Pool {
    /// Creates a new instance.
    pub const fn new(name: Name, retries: u32) -> Self {
        Self {
            name,
            size: 8,
            items: Vec::new(),
            retries,
        }
    }
    /// Creates a new instance.
    pub fn with_capacity(name: Name, retries: u32, cap: usize) -> Self {
        Self {
            name,
            size: 8,
            items: Vec::with_capacity(cap),
            retries,
        }
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_new(
        name: &str,
        retries: u32,
    ) -> ::core::result::Result<Self, ConfigError> {
        ::core::result::Result::Ok(Self {
            name: parse_name(name)?,
            size: 8,
            items: Vec::new(),
            retries,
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
