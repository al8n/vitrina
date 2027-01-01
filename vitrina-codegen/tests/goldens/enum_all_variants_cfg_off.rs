pub enum EmptyAfterCfg {
    #[cfg(any())]
    Alpha,
    #[cfg(any())]
    Beta,
}
/// The error returned when parsing `EmptyAfterCfg` from a string fails.
pub struct ParseEmptyAfterCfgError<'a>(
    ::vitrina::__private::Cow<'a, ::core::primitive::str>,
);
impl<'a> ParseEmptyAfterCfgError<'a> {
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
    pub fn into_owned(self) -> ParseEmptyAfterCfgError<'static> {
        ParseEmptyAfterCfgError(::vitrina::__private::into_owned_str(self.0))
    }
}
impl ::core::fmt::Debug for ParseEmptyAfterCfgError<'_> {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::DebugTuple::finish(
            ::core::fmt::DebugTuple::field(
                &mut ::core::fmt::Formatter::debug_tuple(
                    __vitrina_f,
                    "ParseEmptyAfterCfgError",
                ),
                &::vitrina::__private::cow_as_str(&self.0),
            ),
        )
    }
}
#[automatically_derived]
impl ::core::clone::Clone for ParseEmptyAfterCfgError<'_> {
    fn clone(&self) -> Self {
        Self(::core::clone::Clone::clone(&self.0))
    }
}
impl ::core::cmp::PartialEq for ParseEmptyAfterCfgError<'_> {
    fn eq(&self, __vitrina_other: &Self) -> ::core::primitive::bool {
        ::core::cmp::PartialEq::eq(
            ::vitrina::__private::cow_as_str(&self.0),
            ::vitrina::__private::cow_as_str(&__vitrina_other.0),
        )
    }
}
impl ::core::cmp::Eq for ParseEmptyAfterCfgError<'_> {}
impl ::core::fmt::Display for ParseEmptyAfterCfgError<'_> {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::vitrina::__private::fmt_parse_error(
            __vitrina_f,
            "EmptyAfterCfg",
            ::vitrina::__private::cow_as_str(&self.0),
            &[#[cfg(any())] "Alpha", #[cfg(any())] "Beta"],
        )
    }
}
impl ::core::error::Error for ParseEmptyAfterCfgError<'_> {}
#[allow(rustdoc::all)]
impl EmptyAfterCfg {
    #[cfg(any())]
    /// Returns whether `self` is `Alpha`.
    pub const fn is_alpha(&self) -> ::core::primitive::bool {
        match *self {
            Self::Alpha => true,
            #[cfg(any())]
            _ => false,
        }
    }
    #[cfg(any())]
    /// Returns whether `self` is `Beta`.
    pub const fn is_beta(&self) -> ::core::primitive::bool {
        match *self {
            Self::Beta => true,
            #[cfg(any())]
            _ => false,
        }
    }
    #[inline(always)]
    const fn __vitrina_as_str(&self) -> &'static ::core::primitive::str {
        match *self {
            #[cfg(any())]
            Self::Alpha => "Alpha",
            #[cfg(any())]
            Self::Beta => "Beta",
        }
    }
    /// Returns the string form of this variant.
    pub const fn as_str(&self) -> &'static ::core::primitive::str {
        Self::__vitrina_as_str(self)
    }
    /// Parses a variant from its string form.
    #[allow(clippy::needless_lifetimes)]
    pub const fn try_from_str<'__vitrina>(
        __vitrina_s: &'__vitrina ::core::primitive::str,
    ) -> ::core::result::Result<Self, ParseEmptyAfterCfgError<'__vitrina>> {
        match <::core::primitive::str>::as_bytes(__vitrina_s) {
            #[cfg(any())]
            b"Alpha" => ::core::result::Result::Ok(Self::Alpha),
            #[cfg(any())]
            b"Beta" => ::core::result::Result::Ok(Self::Beta),
            _ => {
                ::core::result::Result::Err(
                    <ParseEmptyAfterCfgError<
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
    }
}
#[allow(rustdoc::all)]
impl ::core::fmt::Display for EmptyAfterCfg {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(__vitrina_f, Self::__vitrina_as_str(self))
    }
}
#[allow(rustdoc::all)]
impl ::core::str::FromStr for EmptyAfterCfg {
    type Err = ParseEmptyAfterCfgError<'static>;
    fn from_str(
        __vitrina_s: &::core::primitive::str,
    ) -> ::core::result::Result<Self, <Self as ::core::str::FromStr>::Err> {
        ::core::result::Result::map_err(
            Self::try_from_str(__vitrina_s),
            ParseEmptyAfterCfgError::into_owned,
        )
    }
}
#[allow(rustdoc::all)]
impl<'__vitrina> ::core::convert::TryFrom<&'__vitrina ::core::primitive::str>
for EmptyAfterCfg {
    type Error = ParseEmptyAfterCfgError<'__vitrina>;
    fn try_from(
        __vitrina_s: &'__vitrina ::core::primitive::str,
    ) -> ::core::result::Result<
        Self,
        <Self as ::core::convert::TryFrom<&'__vitrina ::core::primitive::str>>::Error,
    > {
        Self::try_from_str(__vitrina_s)
    }
}
