pub struct S {
    x: u8,
    #[cfg(any())]
    extra: u8,
}
impl S {
    /// Creates a new instance.
    pub fn new(#[cfg(any())] __vitrina_extra: u8) -> Self {
        Self {
            x: 7,
            #[cfg(any())]
            extra: __vitrina_extra,
        }
    }
}
#[cfg(not(any()))]
#[automatically_derived]
impl ::core::default::Default for S {
    fn default() -> Self {
        Self::new()
    }
}
#[cfg(any())]
#[automatically_derived]
impl ::core::default::Default for S {
    fn default() -> Self {
        Self {
            x: ::core::default::Default::default(),
            #[cfg(any())]
            extra: ::core::default::Default::default(),
        }
    }
}
