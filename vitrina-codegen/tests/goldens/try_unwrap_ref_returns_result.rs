pub enum Msg {
    Ping,
    Text(String),
}
impl Msg {
    /// Returns whether `self` is `Ping`.
    pub const fn is_ping(&self) -> bool {
        ::core::matches!(self, Self::Ping)
    }
    /// Returns whether `self` is `Text`.
    pub const fn is_text(&self) -> bool {
        ::core::matches!(self, Self::Text(_))
    }
    /// Returns the payload of `Text`, or `Err(self)` on any other variant.
    pub fn payload(self) -> ::core::result::Result<String, Self> {
        match self {
            Self::Text(value) => ::core::result::Result::Ok(value),
            other => ::core::result::Result::Err(other),
        }
    }
    /// Returns a reference to the payload of `Text`, or `Err(self)` on any other variant.
    pub const fn payload_ref(&self) -> ::core::result::Result<&String, &Self> {
        match self {
            Self::Text(value) => ::core::result::Result::Ok(value),
            other => ::core::result::Result::Err(other),
        }
    }
    /// Returns a mutable reference to the payload of `Text`, or `Err(self)` on any other variant.
    pub const fn payload_mut(
        &mut self,
    ) -> ::core::result::Result<&mut String, &mut Self> {
        match self {
            Self::Text(value) => ::core::result::Result::Ok(value),
            other => ::core::result::Result::Err(other),
        }
    }
}
