#[repr(C, packed)]
pub struct S(u8, u8, u8, u8, u8, u32, bool);
#[allow(rustdoc::all)]
impl S {
    /// Creates a new instance.
    pub const fn new(
        g0: u8,
        g1: u8,
        g2: u8,
        g3: u8,
        g4: u8,
        tail: u32,
        flag: bool,
    ) -> Self {
        Self(g0, g1, g2, g3, g4, tail, flag)
    }
    /// Returns a copy of `tail`.
    pub const fn tail(&self) -> u32 {
        self.5
    }
    /// Sets `tail`.
    pub const fn set_tail(&mut self, __vitrina_value: u32) -> &mut Self {
        self.5 = __vitrina_value;
        self
    }
    /// Flips `flag`.
    pub const fn toggle_flag(&mut self) -> &mut Self {
        let __vitrina_prev: ::core::primitive::bool = self.6;
        self.6 = !__vitrina_prev;
        self
    }
}
