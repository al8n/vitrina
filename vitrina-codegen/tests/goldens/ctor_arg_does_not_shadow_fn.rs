pub struct S {
    x: u8,
    y: u8,
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_0(__vitrina_arg: u8) -> u8 {
        convert(__vitrina_arg)
    }
    /// Creates a new instance.
    pub fn new(__vitrina_x: u8, convert: fn(u8) -> u8) -> Self {
        Self {
            x: Self::__vitrina_ctor_0_0(__vitrina_x),
            y: convert(1),
        }
    }
}
