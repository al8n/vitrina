pub enum Msg {
    Ping,
    Text(String),
}
impl Msg {
    /// Returns whether `self` is `Ping`.
    pub const fn is_ping(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Ping)
    }
    /// Returns whether `self` is `Text`.
    pub const fn is_text(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Text(..))
    }
    /// Returns the payload of `Text`, or `Err(self)` on any other variant.
    pub fn payload(self) -> ::core::result::Result<String, Self> {
        match self {
            #[allow(unused_mut)]
            Self::Text(mut __vitrina_value) => {
                ::core::result::Result::Ok(__vitrina_value)
            }
            #[allow(unused_mut)]
            mut __vitrina_other => ::core::result::Result::Err(__vitrina_other),
        }
    }
    /// Returns a reference to the payload of `Text`, or `Err(self)` on any other variant.
    pub const fn payload_ref(&self) -> ::core::result::Result<&String, &Self> {
        match *self {
            Self::Text(ref __vitrina_value) => {
                ::core::result::Result::Ok(__vitrina_value)
            }
            _ => ::core::result::Result::Err(self),
        }
    }
    /// Returns a mutable reference to the payload of `Text`, or `Err(self)` on any other variant.
    pub const fn payload_mut(
        &mut self,
    ) -> ::core::result::Result<&mut String, &mut Self> {
        match *self {
            Self::Text(ref mut __vitrina_value) => {
                ::core::result::Result::Ok(__vitrina_value)
            }
            _ => ::core::result::Result::Err(self),
        }
    }
}
