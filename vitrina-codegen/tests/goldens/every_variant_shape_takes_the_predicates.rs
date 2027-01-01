pub enum Shape {
    Dot,
    Pair(u8, u16),
    Rect { w: u8, h: u8 },
}
#[allow(rustdoc::all)]
impl Shape {
    /// Returns whether `self` is `Dot`.
    pub const fn is_dot(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Dot)
    }
    /// Returns whether `self` is `Pair`.
    pub const fn is_pair(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Pair(..))
    }
    /// Returns whether `self` is `Rect`.
    pub const fn is_rect(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Rect { .. })
    }
}
