pub struct S {
    x: u8,
    #[cfg(any())]
    extra: u8,
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0(#[cfg(any())] __vitrina_extra: u8) -> Self {
        Self {
            x: 7,
            #[cfg(any())]
            extra: __vitrina_extra,
        }
    }
    /// Creates a new instance.
    pub fn new(#[cfg(any())] extra: u8) -> Self {
        Self::__vitrina_ctor_0(#[cfg(any())] extra)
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
