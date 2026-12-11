pub struct S {
    seed: fn() -> u8,
    y: u8,
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0(__vitrina_seed: fn() -> u8) -> Self {
        Self {
            seed: __vitrina_seed,
            y: seed(),
        }
    }
    /// Creates a new instance.
    pub fn new(seed: fn() -> u8) -> Self {
        Self::__vitrina_ctor_0(seed)
    }
}
