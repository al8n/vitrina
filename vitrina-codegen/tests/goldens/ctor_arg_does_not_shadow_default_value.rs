pub struct S {
    x: u8,
    y: u8,
    seed: fn() -> u8,
}
#[allow(rustdoc::all)]
impl S {
    #[inline(always)]
    fn __vitrina_ctor_0_0() -> u8 {
        seed()
    }
    #[inline(always)]
    fn __vitrina_ctor_0_1() -> u8 {
        0
    }
    /// Creates a new instance.
    pub fn new(seed: fn() -> u8) -> Self {
        Self {
            x: Self::__vitrina_ctor_0_0(),
            y: Self::__vitrina_ctor_0_1(),
            seed,
        }
    }
    #[inline(always)]
    fn __vitrina_ctor_1_0() -> u8 {
        seed()
    }
    #[inline(always)]
    fn __vitrina_ctor_1_2() -> fn() -> u8 {
        seed
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_1(seed: fn() -> u8) -> Self {
        Self {
            x: Self::__vitrina_ctor_1_0(),
            y: seed(),
            seed: Self::__vitrina_ctor_1_2(),
        }
    }
    /// Creates a new instance.
    pub fn from_seed(seed: fn() -> u8) -> Self {
        Self::__vitrina_ctor_1(seed)
    }
}
#[allow(rustdoc::all)]
impl S {
    #[inline(always)]
    fn __vitrina_default_0() -> u8 {
        seed()
    }
}
#[allow(rustdoc::all)]
impl S {
    #[inline(always)]
    fn __vitrina_default_1() -> u8 {
        0
    }
}
#[allow(rustdoc::all)]
impl S {
    #[inline(always)]
    fn __vitrina_default_2() -> fn() -> u8 {
        seed
    }
}
#[automatically_derived]
#[allow(rustdoc::all)]
impl ::core::default::Default for S {
    fn default() -> Self {
        Self {
            x: Self::__vitrina_default_0(),
            y: Self::__vitrina_default_1(),
            seed: Self::__vitrina_default_2(),
        }
    }
}
