pub struct S {
    count: usize,
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    const fn __vitrina_ctor_0_0() -> usize {
        4
    }
    /// Creates a new instance.
    pub const fn new() -> Self {
        Self {
            count: Self::__vitrina_ctor_0_0(),
        }
    }
}
#[automatically_derived]
impl ::core::default::Default for S {
    fn default() -> Self {
        Self::new()
    }
}
