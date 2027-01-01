pub struct S {
    count: usize,
}
#[allow(rustdoc::all)]
impl S {
    #[inline(always)]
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
#[allow(rustdoc::all)]
impl ::core::default::Default for S {
    fn default() -> Self {
        Self::new()
    }
}
