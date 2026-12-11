pub struct S {
    x: u8,
}
impl S {
    #[cfg(any())]
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_0() -> u8 {
        7
    }
    /// Creates a new instance.
    #[cfg(any())]
    pub fn new() -> Self {
        Self {
            x: Self::__vitrina_ctor_0_0(),
        }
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
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_default_0() -> u8 {
        7
    }
}
#[cfg(not(any()))]
#[automatically_derived]
impl ::core::default::Default for S {
    fn default() -> Self {
        Self {
            x: Self::__vitrina_default_0(),
        }
    }
}
