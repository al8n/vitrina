pub enum Value {
    Empty,
    Int(i64),
    #[cfg(all())]
    Pair((u32, u32)),
}
impl Value {
    /// Returns whether `self` is `Empty`.
    #[allow(unreachable_patterns)]
    pub const fn is_empty(&self) -> bool {
        ::core::matches!(self, Self::Empty)
    }
    /// Returns whether `self` is `Int`.
    #[allow(unreachable_patterns)]
    pub const fn is_int(&self) -> bool {
        ::core::matches!(self, Self::Int(_))
    }
    /// Returns the payload of `Int`, panicking on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn unwrap_int(self) -> i64 {
        match self {
            #[allow(unused_mut)]
            Self::Int(mut value) => value,
            ref other => ::core::panic!("{}", Self::__vitrina_variant_name(other)),
        }
    }
    /// Returns a reference to the payload of `Int`, panicking on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn unwrap_int_ref(&self) -> &i64 {
        match *self {
            Self::Int(ref value) => value,
            _ => ::core::panic!("{}", Self::__vitrina_variant_name(self)),
        }
    }
    /// Returns a mutable reference to the payload of `Int`, panicking on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn unwrap_int_mut(&mut self) -> &mut i64 {
        match *self {
            Self::Int(ref mut value) => value,
            ref other => ::core::panic!("{}", Self::__vitrina_variant_name(other)),
        }
    }
    /// Returns the payload of `Int`, or `Err(self)` on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn try_unwrap_int(self) -> ::core::result::Result<i64, Self> {
        match self {
            #[allow(unused_mut)]
            Self::Int(mut value) => ::core::result::Result::Ok(value),
            #[allow(unused_mut)]
            mut other => ::core::result::Result::Err(other),
        }
    }
    /// Returns a reference to the payload of `Int`, or `Err(self)` on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn try_unwrap_int_ref(&self) -> ::core::result::Result<&i64, &Self> {
        match *self {
            Self::Int(ref value) => ::core::result::Result::Ok(value),
            ref other => ::core::result::Result::Err(other),
        }
    }
    /// Returns a mutable reference to the payload of `Int`, or `Err(self)` on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn try_unwrap_int_mut(
        &mut self,
    ) -> ::core::result::Result<&mut i64, &mut Self> {
        match *self {
            Self::Int(ref mut value) => ::core::result::Result::Ok(value),
            ref mut other => ::core::result::Result::Err(other),
        }
    }
    #[cfg(all())]
    /// Returns whether `self` is `Pair`.
    #[allow(unreachable_patterns)]
    pub const fn is_pair(&self) -> bool {
        ::core::matches!(self, Self::Pair(_))
    }
    #[cfg(all())]
    /// Returns the payload of `Pair`, panicking on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn unwrap_pair(self) -> (u32, u32) {
        match self {
            #[allow(unused_mut)]
            Self::Pair(mut value) => value,
            ref other => ::core::panic!("{}", Self::__vitrina_variant_name(other)),
        }
    }
    #[cfg(all())]
    /// Returns a reference to the payload of `Pair`, panicking on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn unwrap_pair_ref(&self) -> &(u32, u32) {
        match *self {
            Self::Pair(ref value) => value,
            _ => ::core::panic!("{}", Self::__vitrina_variant_name(self)),
        }
    }
    #[cfg(all())]
    /// Returns a mutable reference to the payload of `Pair`, panicking on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn unwrap_pair_mut(&mut self) -> &mut (u32, u32) {
        match *self {
            Self::Pair(ref mut value) => value,
            ref other => ::core::panic!("{}", Self::__vitrina_variant_name(other)),
        }
    }
    #[cfg(all())]
    /// Returns the payload of `Pair`, or `Err(self)` on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn try_unwrap_pair(self) -> ::core::result::Result<(u32, u32), Self> {
        match self {
            #[allow(unused_mut)]
            Self::Pair(mut value) => ::core::result::Result::Ok(value),
            #[allow(unused_mut)]
            mut other => ::core::result::Result::Err(other),
        }
    }
    #[cfg(all())]
    /// Returns a reference to the payload of `Pair`, or `Err(self)` on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn try_unwrap_pair_ref(
        &self,
    ) -> ::core::result::Result<&(u32, u32), &Self> {
        match *self {
            Self::Pair(ref value) => ::core::result::Result::Ok(value),
            ref other => ::core::result::Result::Err(other),
        }
    }
    #[cfg(all())]
    /// Returns a mutable reference to the payload of `Pair`, or `Err(self)` on any other variant.
    #[allow(unreachable_patterns)]
    pub const fn try_unwrap_pair_mut(
        &mut self,
    ) -> ::core::result::Result<&mut (u32, u32), &mut Self> {
        match *self {
            Self::Pair(ref mut value) => ::core::result::Result::Ok(value),
            ref mut other => ::core::result::Result::Err(other),
        }
    }
    const fn __vitrina_variant_name(&self) -> &'static str {
        match self {
            Self::Empty => "unexpected variant `Empty`",
            Self::Int(_) => "unexpected variant `Int`",
            #[cfg(all())]
            Self::Pair(_) => "unexpected variant `Pair`",
        }
    }
}
