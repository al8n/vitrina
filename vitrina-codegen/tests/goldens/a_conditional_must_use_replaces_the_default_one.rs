pub struct S {
    x: u8,
    y: u8,
    z: u8,
}
#[allow(rustdoc::all)]
impl S {
    /// Sets `x` and returns `self`.
    #[cfg_attr(not(all()), must_use)]
    #[cfg_attr(all(), must_use = "keep the updated value")]
    pub fn with_x(mut self, __vitrina_value: u8) -> Self {
        self.x = __vitrina_value;
        self
    }
    /// Sets `y` and returns `self`.
    #[cfg_attr(not(all(all(), any())), must_use)]
    #[cfg_attr(all(), cfg_attr(any(), must_use))]
    pub fn with_y(mut self, __vitrina_value: u8) -> Self {
        self.y = __vitrina_value;
        self
    }
    /// Sets `z` and returns `self`.
    #[must_use = "keep it"]
    pub fn with_z(mut self, __vitrina_value: u8) -> Self {
        self.z = __vitrina_value;
        self
    }
}
