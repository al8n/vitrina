#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusCode {
    HTTP2XXResponse,
    Range,
    CafeOrder,
    TokyoBar,
}
impl StatusCode {
    /// Returns whether `self` is `HTTP2XXResponse`.
    pub const fn is_http2xx_response(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::HTTP2XXResponse)
    }
    /// Returns whether `self` is `Range`.
    pub const fn is_range(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Range)
    }
    /// Returns whether `self` is `CafeOrder`.
    pub const fn is_cafe_order(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::CafeOrder)
    }
    /// Returns whether `self` is `TokyoBar`.
    pub const fn is_tokyo_bar(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::TokyoBar)
    }
    /// Returns the string form of this variant.
    pub const fn as_str(&self) -> &'static ::core::primitive::str {
        match *self {
            Self::HTTP2XXResponse => "HTTP2XXResponse",
            Self::Range => "A—B",
            Self::CafeOrder => "CaféOrder",
            Self::TokyoBar => "foo東京Bar",
        }
    }
    /// Parses a variant from its string form.
    #[allow(clippy::needless_lifetimes)]
    pub const fn try_from_str<'__vitrina>(
        __vitrina_s: &'__vitrina ::core::primitive::str,
    ) -> ::core::result::Result<Self, ParseStatusCodeError<'__vitrina>> {
        let __vitrina_bytes = <::core::primitive::str>::as_bytes(__vitrina_s);
        if ::vitrina::__private::eq_ignore_ascii_case(
            __vitrina_bytes,
            b"http2xxresponse",
        )
            || ::vitrina::__private::eq_ignore_ascii_case(
                __vitrina_bytes,
                b"http2xx_response",
            )
            || ::vitrina::__private::eq_ignore_ascii_case(
                __vitrina_bytes,
                b"http2xx-response",
            )
            || ::vitrina::__private::eq_ignore_ascii_case(
                __vitrina_bytes,
                b"http2xx response",
            )
        {
            return ::core::result::Result::Ok(Self::HTTP2XXResponse);
        }
        if ::vitrina::__private::eq_ignore_ascii_case(
            __vitrina_bytes,
            b"a\xE2\x80\x94b",
        ) {
            return ::core::result::Result::Ok(Self::Range);
        }
        if ::vitrina::__private::eq_ignore_ascii_case(
            __vitrina_bytes,
            b"caf\xC3\xA9order",
        )
            || ::vitrina::__private::eq_ignore_ascii_case(
                __vitrina_bytes,
                b"caf\xC3\xA9_order",
            )
            || ::vitrina::__private::eq_ignore_ascii_case(
                __vitrina_bytes,
                b"caf\xC3\xA9-order",
            )
            || ::vitrina::__private::eq_ignore_ascii_case(
                __vitrina_bytes,
                b"caf\xC3\xA9 order",
            )
        {
            return ::core::result::Result::Ok(Self::CafeOrder);
        }
        if ::vitrina::__private::eq_ignore_ascii_case(
            __vitrina_bytes,
            b"foo\xE6\x9D\xB1\xE4\xBA\xACbar",
        )
            || ::vitrina::__private::eq_ignore_ascii_case(
                __vitrina_bytes,
                b"foo\xE6\x9D\xB1\xE4\xBA\xAC_bar",
            )
            || ::vitrina::__private::eq_ignore_ascii_case(
                __vitrina_bytes,
                b"foo\xE6\x9D\xB1\xE4\xBA\xAC-bar",
            )
            || ::vitrina::__private::eq_ignore_ascii_case(
                __vitrina_bytes,
                b"foo\xE6\x9D\xB1\xE4\xBA\xAC bar",
            )
        {
            return ::core::result::Result::Ok(Self::TokyoBar);
        }
        ::core::result::Result::Err(
            <ParseStatusCodeError<'__vitrina>>::__vitrina_new(
                ::vitrina::__private::Cow::<
                    '__vitrina,
                    ::core::primitive::str,
                >::from_ref(__vitrina_s),
            ),
        )
    }
}
/// The error returned when parsing `StatusCode` from a string fails.
pub struct ParseStatusCodeError<'a>(
    ::vitrina::__private::Cow<'a, ::core::primitive::str>,
);
impl<'a> ParseStatusCodeError<'a> {
    #[inline(always)]
    #[allow(dead_code)]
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
    pub fn into_owned(self) -> ParseStatusCodeError<'static> {
        ParseStatusCodeError(::vitrina::__private::into_owned_str(self.0))
    }
}
impl ::core::fmt::Debug for ParseStatusCodeError<'_> {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::DebugTuple::finish(
            ::core::fmt::DebugTuple::field(
                &mut ::core::fmt::Formatter::debug_tuple(
                    __vitrina_f,
                    "ParseStatusCodeError",
                ),
                &::vitrina::__private::cow_as_str(&self.0),
            ),
        )
    }
}
#[automatically_derived]
impl ::core::clone::Clone for ParseStatusCodeError<'_> {
    fn clone(&self) -> Self {
        Self(::core::clone::Clone::clone(&self.0))
    }
}
impl ::core::cmp::PartialEq for ParseStatusCodeError<'_> {
    fn eq(&self, __vitrina_other: &Self) -> ::core::primitive::bool {
        ::core::cmp::PartialEq::eq(
            ::vitrina::__private::cow_as_str(&self.0),
            ::vitrina::__private::cow_as_str(&__vitrina_other.0),
        )
    }
}
impl ::core::cmp::Eq for ParseStatusCodeError<'_> {}
impl ::core::fmt::Display for ParseStatusCodeError<'_> {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::vitrina::__private::fmt_parse_error(
            __vitrina_f,
            "StatusCode",
            ::vitrina::__private::cow_as_str(&self.0),
            &["HTTP2XXResponse", "A—B", "CaféOrder", "foo東京Bar"],
        )
    }
}
impl ::core::error::Error for ParseStatusCodeError<'_> {}
impl ::core::str::FromStr for StatusCode {
    type Err = ParseStatusCodeError<'static>;
    fn from_str(
        __vitrina_s: &::core::primitive::str,
    ) -> ::core::result::Result<Self, <Self as ::core::str::FromStr>::Err> {
        ::core::result::Result::map_err(
            Self::try_from_str(__vitrina_s),
            ParseStatusCodeError::into_owned,
        )
    }
}
impl<'__vitrina> ::core::convert::TryFrom<&'__vitrina ::core::primitive::str>
for StatusCode {
    type Error = ParseStatusCodeError<'__vitrina>;
    fn try_from(
        __vitrina_s: &'__vitrina ::core::primitive::str,
    ) -> ::core::result::Result<
        Self,
        <Self as ::core::convert::TryFrom<&'__vitrina ::core::primitive::str>>::Error,
    > {
        Self::try_from_str(__vitrina_s)
    }
}
