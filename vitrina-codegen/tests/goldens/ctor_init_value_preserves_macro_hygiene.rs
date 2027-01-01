pub struct S {
    x: fn() -> u8,
}
#[allow(rustdoc::all)]
impl S {
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0(x: fn() -> u8) -> Self {
        Self { x: { x } }
    }
    /// Creates a new instance.
    pub fn new(x: fn() -> u8) -> Self {
        Self::__vitrina_ctor_0(x)
    }
}
