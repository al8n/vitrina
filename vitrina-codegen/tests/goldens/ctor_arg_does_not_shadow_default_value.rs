pub struct S {
    x: u8,
    y: u8,
    seed: fn() -> u8,
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_0() -> u8 {
        seed()
    }
    /// Creates a new instance.
    pub fn new(__vitrina_seed: fn() -> u8) -> Self {
        Self {
            x: Self::__vitrina_ctor_0_0(),
            y: 0,
            seed: __vitrina_seed,
        }
    }
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_1_0() -> u8 {
        seed()
    }
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_1_2() -> fn() -> u8 {
        seed
    }
    /// Creates a new instance.
    pub fn from_seed(seed: fn() -> u8) -> Self {
        Self {
            x: Self::__vitrina_ctor_1_0(),
            y: seed(),
            seed: Self::__vitrina_ctor_1_2(),
        }
    }
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_default_0() -> u8 {
        seed()
    }
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_default_2() -> fn() -> u8 {
        seed
    }
}
#[automatically_derived]
impl ::core::default::Default for S {
    fn default() -> Self {
        Self {
            x: Self::__vitrina_default_0(),
            y: 0,
            seed: Self::__vitrina_default_2(),
        }
    }
}
