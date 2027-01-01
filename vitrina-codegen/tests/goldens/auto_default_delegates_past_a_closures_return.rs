pub struct S {
    a: u8,
    b: u8,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns the default value of `b`.
    fn default_b() -> u8 {
        9
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0() -> Self {
        Self {
            a: (|| {
                return 7u8;
            })(),
            b: Self::default_b(),
        }
    }
    /// Creates a new instance.
    pub fn new() -> Self {
        Self::__vitrina_ctor_0()
    }
}
#[automatically_derived]
#[allow(rustdoc::all)]
impl ::core::default::Default for S {
    fn default() -> Self {
        Self::new()
    }
}
