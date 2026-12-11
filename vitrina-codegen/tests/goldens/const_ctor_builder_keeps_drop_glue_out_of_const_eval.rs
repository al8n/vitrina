pub struct S {
    n: u8,
    items: Vec<u8>,
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    #[allow(clippy::too_many_arguments)]
    const fn __vitrina_ctor_0(__vitrina_n: u8) -> Self {
        Self {
            n: __vitrina_n,
            items: ::std::vec::Vec::new(),
        }
    }
    /// Creates a new instance.
    pub const fn new(n: u8) -> Self {
        Self::__vitrina_ctor_0(n)
    }
}
