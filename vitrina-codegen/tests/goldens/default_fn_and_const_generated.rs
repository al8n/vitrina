pub struct S {
    size: usize,
    retries: u32,
    items: Vec<u8>,
    flag: bool,
}
#[allow(rustdoc::all)]
impl S {
    /// The default value of `size`.
    pub const DEFAULT_SIZE: usize = 8;
    /// Returns the default value of `size`.
    fn default_size() -> usize {
        Self::DEFAULT_SIZE
    }
    /// Returns the default value of `retries`.
    pub const fn initial_retries() -> u32 {
        3
    }
    /// Returns the default value of `items`.
    fn default_items() -> Vec<u8> {
        Vec::new()
    }
    /// The default value of `flag`.
    pub const DEFAULT_ENABLED: bool = true;
    /// Creates a new instance.
    pub fn new() -> Self {
        Self {
            size: Self::default_size(),
            retries: Self::initial_retries(),
            items: Self::default_items(),
            flag: Self::DEFAULT_ENABLED,
        }
    }
}
#[automatically_derived]
#[allow(rustdoc::all)]
impl ::core::default::Default for S {
    fn default() -> Self {
        Self::new()
    }
}
