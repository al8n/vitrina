pub struct S {
    tls: bool,
}
#[allow(rustdoc::all)]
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
        let __vitrina_prev: ::core::primitive::bool = self.tls;
        self.tls = !__vitrina_prev;
        self
    }
    /// Sets `tls` to `true` when `cond` holds.
    pub const fn set_tls_if(
        &mut self,
        __vitrina_cond: ::core::primitive::bool,
    ) -> &mut Self {
        if __vitrina_cond {
            self.tls = true;
        }
        self
    }
    /// Sets `tls` to `true` when `cond` holds, and returns `self`.
    #[must_use]
    pub const fn with_tls_if(mut self, __vitrina_cond: ::core::primitive::bool) -> Self {
        if __vitrina_cond {
            self.tls = true;
        }
        self
    }
}
