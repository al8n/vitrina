pub enum Value {
    Empty,
    Int(i64),
    #[cfg(all())]
    Pair((u32, u32)),
}
impl Value {
    /// Returns whether `self` is `Empty`.
    #[allow(unreachable_patterns)]
    pub const fn is_empty(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Empty)
    }
    /// Returns whether `self` is `Int`.
    #[allow(unreachable_patterns)]
    pub const fn is_int(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Int(..))
    }
    /// Returns the payload of `Int`, panicking on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn unwrap_int(self) -> i64 {
        match self {
            #[allow(unused_mut)]
            Self::Int(mut __vitrina_value) => __vitrina_value,
            ref __vitrina_other => {
                ::core::panic!("{}", Self::__vitrina_variant_name(__vitrina_other))
            }
        }
    }
    /// Returns a reference to the payload of `Int`, panicking on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn unwrap_int_ref(&self) -> &i64 {
        match *self {
            Self::Int(ref __vitrina_value) => __vitrina_value,
            _ => ::core::panic!("{}", Self::__vitrina_variant_name(self)),
        }
    }
    /// Returns a mutable reference to the payload of `Int`, panicking on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn unwrap_int_mut(&mut self) -> &mut i64 {
        match *self {
            Self::Int(ref mut __vitrina_value) => __vitrina_value,
            _ => ::core::panic!("{}", Self::__vitrina_variant_name(self)),
        }
    }
    /// Returns the payload of `Int`, or `Err(self)` on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn try_unwrap_int(self) -> ::core::result::Result<i64, Self> {
        match self {
            #[allow(unused_mut)]
            Self::Int(mut __vitrina_value) => ::core::result::Result::Ok(__vitrina_value),
            #[allow(unused_mut)]
            mut __vitrina_other => ::core::result::Result::Err(__vitrina_other),
        }
    }
    /// Returns a reference to the payload of `Int`, or `Err(self)` on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn try_unwrap_int_ref(&self) -> ::core::result::Result<&i64, &Self> {
        match *self {
            Self::Int(ref __vitrina_value) => ::core::result::Result::Ok(__vitrina_value),
            _ => ::core::result::Result::Err(self),
        }
    }
    /// Returns a mutable reference to the payload of `Int`, or `Err(self)` on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn try_unwrap_int_mut(
        &mut self,
    ) -> ::core::result::Result<&mut i64, &mut Self> {
        match *self {
            Self::Int(ref mut __vitrina_value) => {
                ::core::result::Result::Ok(__vitrina_value)
            }
            _ => ::core::result::Result::Err(self),
        }
    }
    #[cfg(all())]
    /// Returns whether `self` is `Pair`.
    #[allow(unreachable_patterns)]
    pub const fn is_pair(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Pair(..))
    }
    #[cfg(all())]
    /// Returns the payload of `Pair`, panicking on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn unwrap_pair(self) -> (u32, u32) {
        match self {
            #[allow(unused_mut)]
            Self::Pair(mut __vitrina_value) => __vitrina_value,
            ref __vitrina_other => {
                ::core::panic!("{}", Self::__vitrina_variant_name(__vitrina_other))
            }
        }
    }
    #[cfg(all())]
    /// Returns a reference to the payload of `Pair`, panicking on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn unwrap_pair_ref(&self) -> &(u32, u32) {
        match *self {
            Self::Pair(ref __vitrina_value) => __vitrina_value,
            _ => ::core::panic!("{}", Self::__vitrina_variant_name(self)),
        }
    }
    #[cfg(all())]
    /// Returns a mutable reference to the payload of `Pair`, panicking on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn unwrap_pair_mut(&mut self) -> &mut (u32, u32) {
        match *self {
            Self::Pair(ref mut __vitrina_value) => __vitrina_value,
            _ => ::core::panic!("{}", Self::__vitrina_variant_name(self)),
        }
    }
    #[cfg(all())]
    /// Returns the payload of `Pair`, or `Err(self)` on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn try_unwrap_pair(self) -> ::core::result::Result<(u32, u32), Self> {
        match self {
            #[allow(unused_mut)]
            Self::Pair(mut __vitrina_value) => {
                ::core::result::Result::Ok(__vitrina_value)
            }
            #[allow(unused_mut)]
            mut __vitrina_other => ::core::result::Result::Err(__vitrina_other),
        }
    }
    #[cfg(all())]
    /// Returns a reference to the payload of `Pair`, or `Err(self)` on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn try_unwrap_pair_ref(
        &self,
    ) -> ::core::result::Result<&(u32, u32), &Self> {
        match *self {
            Self::Pair(ref __vitrina_value) => {
                ::core::result::Result::Ok(__vitrina_value)
            }
            _ => ::core::result::Result::Err(self),
        }
    }
    #[cfg(all())]
    /// Returns a mutable reference to the payload of `Pair`, or `Err(self)` on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn try_unwrap_pair_mut(
        &mut self,
    ) -> ::core::result::Result<&mut (u32, u32), &mut Self> {
        match *self {
            Self::Pair(ref mut __vitrina_value) => {
                ::core::result::Result::Ok(__vitrina_value)
            }
            _ => ::core::result::Result::Err(self),
        }
    }
    #[allow(dead_code)]
    const fn __vitrina_variant_name(&self) -> &'static ::core::primitive::str {
        match *self {
            Self::Empty => "unexpected variant `Empty`",
            Self::Int(..) => "unexpected variant `Int`",
            #[cfg(all())]
            Self::Pair(..) => "unexpected variant `Pair`",
        }
    }
}
