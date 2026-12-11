pub struct S {
    size: usize,
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0() -> Self {
        Self { size: 16 }
    }
    /// Creates a new instance.
    pub fn new() -> Self {
        Self::__vitrina_ctor_0()
    }
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_default_0() -> usize {
        8
    }
}
#[automatically_derived]
impl ::core::default::Default for S {
    fn default() -> Self {
        Self {
            size: Self::__vitrina_default_0(),
        }
    }
}
