#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accent {
    Upper,
    Lower,
    CafeUpper,
    CafeLower,
}
impl Accent {
    /// Returns whether `self` is `Upper`.
    pub const fn is_upper(&self) -> bool {
        ::core::matches!(self, Self::Upper)
    }
    /// Returns whether `self` is `Lower`.
    pub const fn is_lower(&self) -> bool {
        ::core::matches!(self, Self::Lower)
    }
    /// Returns whether `self` is `CafeUpper`.
    pub const fn is_cafe_upper(&self) -> bool {
        ::core::matches!(self, Self::CafeUpper)
    }
    /// Returns whether `self` is `CafeLower`.
    pub const fn is_cafe_lower(&self) -> bool {
        ::core::matches!(self, Self::CafeLower)
    }
    /// Returns the string form of this variant.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Upper => "É",
            Self::Lower => "é",
            Self::CafeUpper => "cafÉ",
            Self::CafeLower => "café",
        }
    }
    /// Parses a variant from its string form.
    #[allow(clippy::needless_lifetimes)]
    pub const fn try_from_str<'__vitrina>(
        s: &'__vitrina str,
    ) -> ::core::result::Result<Self, ParseAccentError<'__vitrina>> {
        let __vitrina_bytes = <::core::primitive::str>::as_bytes(s);
        if ::vitrina::__private::eq_ignore_ascii_case(__vitrina_bytes, b"\xC3\x89") {
            return ::core::result::Result::Ok(Self::Upper);
        }
        if ::vitrina::__private::eq_ignore_ascii_case(__vitrina_bytes, b"\xC3\xA9") {
            return ::core::result::Result::Ok(Self::Lower);
        }
        if ::vitrina::__private::eq_ignore_ascii_case(__vitrina_bytes, b"caf\xC3\x89") {
            return ::core::result::Result::Ok(Self::CafeUpper);
        }
        if ::vitrina::__private::eq_ignore_ascii_case(__vitrina_bytes, b"caf\xC3\xA9") {
            return ::core::result::Result::Ok(Self::CafeLower);
        }
        ::core::result::Result::Err(
            ParseAccentError(::vitrina::__private::Cow::<'__vitrina, str>::from_ref(s)),
        )
    }
}
/// The error returned when parsing `Accent` from a string fails.
pub struct ParseAccentError<'a>(::vitrina::__private::Cow<'a, str>);
impl ParseAccentError<'_> {
    /// Returns the input that was rejected.
    pub const fn input(&self) -> &str {
        ::vitrina::__private::cow_as_str(&self.0)
    }
    /// Converts this error into an owned `'static` error.
    pub fn into_owned(self) -> ParseAccentError<'static> {
        ParseAccentError(::vitrina::__private::into_owned_str(self.0))
    }
}
impl ::core::fmt::Debug for ParseAccentError<'_> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::DebugTuple::finish(
            ::core::fmt::DebugTuple::field(
                &mut ::core::fmt::Formatter::debug_tuple(f, "ParseAccentError"),
                &::vitrina::__private::cow_as_str(&self.0),
            ),
        )
    }
}
#[automatically_derived]
impl ::core::clone::Clone for ParseAccentError<'_> {
    fn clone(&self) -> Self {
        Self(::core::clone::Clone::clone(&self.0))
    }
}
impl ::core::cmp::PartialEq for ParseAccentError<'_> {
    fn eq(&self, other: &Self) -> bool {
        ::core::cmp::PartialEq::eq(
            ::vitrina::__private::cow_as_str(&self.0),
            ::vitrina::__private::cow_as_str(&other.0),
        )
    }
}
impl ::core::cmp::Eq for ParseAccentError<'_> {}
impl ::core::fmt::Display for ParseAccentError<'_> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::vitrina::__private::fmt_parse_error(
            f,
            "Accent",
            ::vitrina::__private::cow_as_str(&self.0),
            &["É", "é", "cafÉ", "café"],
        )
    }
}
impl ::core::error::Error for ParseAccentError<'_> {}
impl ::core::str::FromStr for Accent {
    type Err = ParseAccentError<'static>;
    fn from_str(
        s: &str,
    ) -> ::core::result::Result<Self, <Self as ::core::str::FromStr>::Err> {
        ::core::result::Result::map_err(
            Self::try_from_str(s),
            ParseAccentError::into_owned,
        )
    }
}
impl<'__vitrina> ::core::convert::TryFrom<&'__vitrina str> for Accent {
    type Error = ParseAccentError<'__vitrina>;
    fn try_from(
        s: &'__vitrina str,
    ) -> ::core::result::Result<
        Self,
        <Self as ::core::convert::TryFrom<&'__vitrina str>>::Error,
    > {
        Self::try_from_str(s)
    }
}
