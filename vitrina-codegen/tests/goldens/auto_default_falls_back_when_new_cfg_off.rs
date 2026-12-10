pub struct S {
    x: u8,
}
impl S {
    /// Creates a new instance.
    #[cfg(any())]
    pub fn new() -> Self {
        Self { x: 7 }
    }
}
#[cfg(any())]
#[automatically_derived]
impl ::core::default::Default for S {
    fn default() -> Self {
        Self::new()
    }
}
#[cfg(not(any()))]
#[automatically_derived]
impl ::core::default::Default for S {
    fn default() -> Self {
        Self { x: 7 }
    }
}
