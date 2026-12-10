pub struct S {
    tls: bool,
}
impl S {
    /// Clears `tls`.
    pub fn clear_tls(&mut self) -> &mut Self {
        self.tls = ::core::default::Default::default();
        self
    }
    /// Clears `tls` and returns `self`.
    #[must_use]
    pub fn without_tls(mut self) -> Self {
        self.tls = ::core::default::Default::default();
        self
    }
    /// Flips `tls`.
    pub const fn toggle_tls(&mut self) -> &mut Self {
        let _: &::core::primitive::bool = &self.tls;
        self.tls = !self.tls;
        self
    }
    /// Sets `tls` to `true` when `cond` holds.
    pub const fn set_tls_if(&mut self, cond: bool) -> &mut Self {
        if cond {
            self.tls = true;
        }
        self
    }
    /// Sets `tls` to `true` when `cond` holds, and returns `self`.
    #[must_use]
    pub const fn with_tls_if(mut self, cond: bool) -> Self {
        if cond {
            self.tls = true;
        }
        self
    }
}
