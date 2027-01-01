pub enum State {
    Idle,
    HTTPReady,
    Done,
}
#[allow(rustdoc::all)]
impl State {
    /// Returns whether `self` is `Idle`.
    pub const fn is_idle(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Idle)
    }
    /// Returns whether `self` is `HTTPReady`.
    pub const fn is_http_ready(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::HTTPReady)
    }
    /// Returns whether `self` is `Done`.
    pub const fn is_finished(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Done)
    }
}
