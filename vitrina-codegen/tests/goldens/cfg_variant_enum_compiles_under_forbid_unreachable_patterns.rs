pub enum TwoCfg {
    A(i64),
    #[cfg(any())]
    B(i64),
}
#[allow(rustdoc::all)]
impl TwoCfg {
    /// Returns whether `self` is `A`.
    pub const fn is_a(&self) -> ::core::primitive::bool {
        match *self {
            Self::A(..) => true,
            #[cfg(any())]
            _ => false,
        }
    }
    /// Returns the payload of `A`, panicking on any other variant.
    pub const fn unwrap_a(self) -> i64 {
        match self {
            Self::A(__vitrina_value) => __vitrina_value,
            #[cfg(any())]
            ref __vitrina_other => {
                ::core::panic!("{}", Self::__vitrina_variant_name(__vitrina_other))
            }
        }
    }
    /// Returns a reference to the payload of `A`, panicking on any other variant.
    pub const fn unwrap_a_ref(&self) -> &i64 {
        match *self {
            Self::A(ref __vitrina_value) => __vitrina_value,
            #[cfg(any())]
            _ => ::core::panic!("{}", Self::__vitrina_variant_name(self)),
        }
    }
    /// Returns a mutable reference to the payload of `A`, panicking on any other variant.
    pub const fn unwrap_a_mut(&mut self) -> &mut i64 {
        match *self {
            Self::A(ref mut __vitrina_value) => __vitrina_value,
            #[cfg(any())]
            _ => ::core::panic!("{}", Self::__vitrina_variant_name(self)),
        }
    }
    /// Returns the payload of `A`, or `Err(self)` on any other variant.
    pub const fn try_unwrap_a(self) -> ::core::result::Result<i64, Self> {
        match self {
            Self::A(__vitrina_value) => ::core::result::Result::Ok(__vitrina_value),
            #[cfg(any())]
            __vitrina_other => ::core::result::Result::Err(__vitrina_other),
        }
    }
    /// Returns a reference to the payload of `A`, or `Err(self)` on any other variant.
    pub const fn try_unwrap_a_ref(&self) -> ::core::result::Result<&i64, &Self> {
        match *self {
            Self::A(ref __vitrina_value) => ::core::result::Result::Ok(__vitrina_value),
            #[cfg(any())]
            _ => ::core::result::Result::Err(self),
        }
    }
    /// Returns a mutable reference to the payload of `A`, or `Err(self)` on any other variant.
    pub const fn try_unwrap_a_mut(
        &mut self,
    ) -> ::core::result::Result<&mut i64, &mut Self> {
        match *self {
            Self::A(ref mut __vitrina_value) => {
                ::core::result::Result::Ok(__vitrina_value)
            }
            #[cfg(any())]
            _ => ::core::result::Result::Err(self),
        }
    }
    #[cfg(any())]
    /// Returns whether `self` is `B`.
    pub const fn is_b(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::B(..))
    }
    #[cfg(any())]
    /// Returns the payload of `B`, panicking on any other variant.
    pub const fn unwrap_b(self) -> i64 {
        match self {
            Self::B(__vitrina_value) => __vitrina_value,
            ref __vitrina_other => {
                ::core::panic!("{}", Self::__vitrina_variant_name(__vitrina_other))
            }
        }
    }
    #[cfg(any())]
    /// Returns a reference to the payload of `B`, panicking on any other variant.
    pub const fn unwrap_b_ref(&self) -> &i64 {
        match *self {
            Self::B(ref __vitrina_value) => __vitrina_value,
            _ => ::core::panic!("{}", Self::__vitrina_variant_name(self)),
        }
    }
    #[cfg(any())]
    /// Returns a mutable reference to the payload of `B`, panicking on any other variant.
    pub const fn unwrap_b_mut(&mut self) -> &mut i64 {
        match *self {
            Self::B(ref mut __vitrina_value) => __vitrina_value,
            _ => ::core::panic!("{}", Self::__vitrina_variant_name(self)),
        }
    }
    #[cfg(any())]
    /// Returns the payload of `B`, or `Err(self)` on any other variant.
    pub const fn try_unwrap_b(self) -> ::core::result::Result<i64, Self> {
        match self {
            Self::B(__vitrina_value) => ::core::result::Result::Ok(__vitrina_value),
            __vitrina_other => ::core::result::Result::Err(__vitrina_other),
        }
    }
    #[cfg(any())]
    /// Returns a reference to the payload of `B`, or `Err(self)` on any other variant.
    pub const fn try_unwrap_b_ref(&self) -> ::core::result::Result<&i64, &Self> {
        match *self {
            Self::B(ref __vitrina_value) => ::core::result::Result::Ok(__vitrina_value),
            _ => ::core::result::Result::Err(self),
        }
    }
    #[cfg(any())]
    /// Returns a mutable reference to the payload of `B`, or `Err(self)` on any other variant.
    pub const fn try_unwrap_b_mut(
        &mut self,
    ) -> ::core::result::Result<&mut i64, &mut Self> {
        match *self {
            Self::B(ref mut __vitrina_value) => {
                ::core::result::Result::Ok(__vitrina_value)
            }
            _ => ::core::result::Result::Err(self),
        }
    }
    #[cfg(any())]
    const fn __vitrina_variant_name(&self) -> &'static ::core::primitive::str {
        match *self {
            Self::A(..) => "unexpected variant `A`",
            #[cfg(any())]
            Self::B(..) => "unexpected variant `B`",
        }
    }
}
