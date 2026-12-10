pub enum State {
    Idle,
    HTTPReady,
    Done,
}
impl State {
    /// Returns whether `self` is `Idle`.
    pub const fn is_idle(&self) -> bool {
        ::core::matches!(self, Self::Idle)
    }
    /// Returns whether `self` is `HTTPReady`.
    pub const fn is_http_ready(&self) -> bool {
        ::core::matches!(self, Self::HTTPReady)
    }
    /// Returns whether `self` is `Done`.
    pub const fn is_finished(&self) -> bool {
        ::core::matches!(self, Self::Done)
    }
}
