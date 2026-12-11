pub struct S {
    x: u8,
    y: u8,
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_0(__vitrina_value: u8) -> u8 {
        convert(__vitrina_value)
    }
    #[inline(always)]
    #[allow(dead_code)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0(__vitrina_x: u8, convert: fn(u8) -> u8) -> Self {
        Self {
            x: Self::__vitrina_ctor_0_0(__vitrina_x),
            y: convert(1),
        }
    }
    /// Creates a new instance.
    pub fn new(x: u8, convert: fn(u8) -> u8) -> Self {
        Self::__vitrina_ctor_0(x, convert)
    }
}
