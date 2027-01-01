#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accent {
    Upper,
    Lower,
    CafeUpper,
    CafeLower,
}
/// The error returned when parsing `Accent` from a string fails.
pub struct ParseAccentError<'a>(::vitrina::__private::Cow<'a, ::core::primitive::str>);
impl<'a> ParseAccentError<'a> {
    #[inline(always)]
    const fn __vitrina_new(
        __vitrina_input: ::vitrina::__private::Cow<'a, ::core::primitive::str>,
    ) -> Self {
        Self(__vitrina_input)
    }
    /// Returns the input that was rejected.
    pub const fn input(&self) -> &::core::primitive::str {
        ::vitrina::__private::cow_as_str(&self.0)
    }
    /// Converts this error into an owned `'static` error.
    pub fn into_owned(self) -> ParseAccentError<'static> {
        ParseAccentError(::vitrina::__private::into_owned_str(self.0))
    }
}
impl ::core::fmt::Debug for ParseAccentError<'_> {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::DebugTuple::finish(
            ::core::fmt::DebugTuple::field(
                &mut ::core::fmt::Formatter::debug_tuple(
                    __vitrina_f,
                    "ParseAccentError",
                ),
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
    fn eq(&self, __vitrina_other: &Self) -> ::core::primitive::bool {
        ::core::cmp::PartialEq::eq(
            ::vitrina::__private::cow_as_str(&self.0),
            ::vitrina::__private::cow_as_str(&__vitrina_other.0),
        )
    }
}
impl ::core::cmp::Eq for ParseAccentError<'_> {}
impl ::core::fmt::Display for ParseAccentError<'_> {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::vitrina::__private::fmt_parse_error(
            __vitrina_f,
            "Accent",
            ::vitrina::__private::cow_as_str(&self.0),
            &["É", "é", "cafÉ", "café"],
        )
    }
}
impl ::core::error::Error for ParseAccentError<'_> {}
#[allow(rustdoc::all)]
impl Accent {
    /// Returns whether `self` is `Upper`.
    pub const fn is_upper(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Upper)
    }
    /// Returns whether `self` is `Lower`.
    pub const fn is_lower(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Lower)
    }
    /// Returns whether `self` is `CafeUpper`.
    pub const fn is_cafe_upper(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::CafeUpper)
    }
    /// Returns whether `self` is `CafeLower`.
    pub const fn is_cafe_lower(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::CafeLower)
    }
    /// Returns the string form of this variant.
    pub const fn as_str(&self) -> &'static ::core::primitive::str {
        match *self {
            Self::Upper => "É",
            Self::Lower => "é",
            Self::CafeUpper => "cafÉ",
            Self::CafeLower => "café",
        }
    }
    /// Parses a variant from its string form.
    #[allow(clippy::needless_lifetimes)]
    pub const fn try_from_str<'__vitrina>(
        __vitrina_s: &'__vitrina ::core::primitive::str,
    ) -> ::core::result::Result<Self, ParseAccentError<'__vitrina>> {
        let __vitrina_bytes = <::core::primitive::str>::as_bytes(__vitrina_s);
        if ::vitrina::__private::eq_ignore_ascii_case(__vitrina_bytes, b"\xC3\x89") {
            return ::core::result::Result::Ok(Self::Upper);
        }
        if ::vitrina::__private::eq_ignore_ascii_case(__vitrina_bytes, b"\xC3\xA9") {
            return ::core::result::Result::Ok(Self::Lower);
        }
        if ::vitrina::__private::eq_ignore_ascii_case(__vitrina_bytes, b"caf\xC3\x89")
            || ::vitrina::__private::eq_ignore_ascii_case(
                __vitrina_bytes,
                b"caf_\xC3\x89",
            )
            || ::vitrina::__private::eq_ignore_ascii_case(
                __vitrina_bytes,
                b"caf-\xC3\x89",
            )
            || ::vitrina::__private::eq_ignore_ascii_case(
                __vitrina_bytes,
                b"caf \xC3\x89",
            )
        {
            return ::core::result::Result::Ok(Self::CafeUpper);
        }
        if ::vitrina::__private::eq_ignore_ascii_case(__vitrina_bytes, b"caf\xC3\xA9") {
            return ::core::result::Result::Ok(Self::CafeLower);
        }
        ::core::result::Result::Err(
            <ParseAccentError<
                '__vitrina,
            >>::__vitrina_new(
                ::vitrina::__private::Cow::<
                    '__vitrina,
                    ::core::primitive::str,
                >::from_ref(__vitrina_s),
            ),
        )
    }
}
#[allow(rustdoc::all)]
impl ::core::str::FromStr for Accent {
    type Err = ParseAccentError<'static>;
    fn from_str(
        __vitrina_s: &::core::primitive::str,
    ) -> ::core::result::Result<Self, <Self as ::core::str::FromStr>::Err> {
        ::core::result::Result::map_err(
            Self::try_from_str(__vitrina_s),
            ParseAccentError::into_owned,
        )
    }
}
#[allow(rustdoc::all)]
impl<'__vitrina> ::core::convert::TryFrom<&'__vitrina ::core::primitive::str>
for Accent {
    type Error = ParseAccentError<'__vitrina>;
    fn try_from(
        __vitrina_s: &'__vitrina ::core::primitive::str,
    ) -> ::core::result::Result<
        Self,
        <Self as ::core::convert::TryFrom<&'__vitrina ::core::primitive::str>>::Error,
    > {
        Self::try_from_str(__vitrina_s)
    }
}
