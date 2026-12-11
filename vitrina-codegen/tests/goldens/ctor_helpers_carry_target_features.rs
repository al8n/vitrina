pub struct S {
    n: u8,
}
impl S {
    #[inline]
    #[allow(dead_code)]
    #[allow(clippy::too_many_arguments)]
    #[target_feature(enable = "aes")]
    fn __vitrina_ctor_0() -> Self {
        Self { n: aes_seed() }
    }
    /// Creates a new instance.
    #[target_feature(enable = "aes")]
    pub fn new() -> Self {
        Self::__vitrina_ctor_0()
    }
}
