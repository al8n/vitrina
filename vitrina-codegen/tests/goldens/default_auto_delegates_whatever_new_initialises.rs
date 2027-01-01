pub struct S {
    size: usize,
}
#[allow(rustdoc::all)]
impl S {
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0() -> Self {
        Self { size: 16 }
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
