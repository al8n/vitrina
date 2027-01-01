pub enum ActiveMode {
    Live,
    #[cfg(any())]
    #[deprecated = "legacy"]
    Legacy,
}
/// The error returned when parsing `ActiveMode` from a string fails.
pub struct ParseActiveModeError<'a>(
    ::vitrina::__private::Cow<'a, ::core::primitive::str>,
);
impl<'a> ParseActiveModeError<'a> {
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
    pub fn into_owned(self) -> ParseActiveModeError<'static> {
        ParseActiveModeError(::vitrina::__private::into_owned_str(self.0))
    }
}
impl ::core::fmt::Debug for ParseActiveModeError<'_> {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::DebugTuple::finish(
            ::core::fmt::DebugTuple::field(
                &mut ::core::fmt::Formatter::debug_tuple(
                    __vitrina_f,
                    "ParseActiveModeError",
                ),
                &::vitrina::__private::cow_as_str(&self.0),
            ),
        )
    }
}
#[automatically_derived]
impl ::core::clone::Clone for ParseActiveModeError<'_> {
    fn clone(&self) -> Self {
        Self(::core::clone::Clone::clone(&self.0))
    }
}
impl ::core::cmp::PartialEq for ParseActiveModeError<'_> {
    fn eq(&self, __vitrina_other: &Self) -> ::core::primitive::bool {
        ::core::cmp::PartialEq::eq(
            ::vitrina::__private::cow_as_str(&self.0),
            ::vitrina::__private::cow_as_str(&__vitrina_other.0),
        )
    }
}
impl ::core::cmp::Eq for ParseActiveModeError<'_> {}
impl ::core::fmt::Display for ParseActiveModeError<'_> {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::vitrina::__private::fmt_parse_error(
            __vitrina_f,
            "ActiveMode",
            ::vitrina::__private::cow_as_str(&self.0),
            &["Live", #[cfg(any())] "Legacy"],
        )
    }
}
impl ::core::error::Error for ParseActiveModeError<'_> {}
#[allow(rustdoc::all)]
impl ActiveMode {
    /// Returns whether `self` is `Live`.
    pub const fn is_live(&self) -> ::core::primitive::bool {
        match *self {
            Self::Live => true,
            #[cfg(any())]
            _ => false,
        }
    }
    #[cfg(any())]
    /// Returns whether `self` is `Legacy`.
    #[deprecated = "legacy"]
    pub const fn is_legacy(&self) -> ::core::primitive::bool {
        #[cfg_attr(any(), allow(deprecated))] { ::core::matches!(self, Self::Legacy) }
    }
    #[inline(always)]
    #[cfg_attr(any(), allow(deprecated))]
    const fn __vitrina_as_str(&self) -> &'static ::core::primitive::str {
        match *self {
            Self::Live => "Live",
            #[cfg(any())]
            Self::Legacy => "Legacy",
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
    ) -> ::core::result::Result<Self, ParseActiveModeError<'__vitrina>> {
        match <::core::primitive::str>::as_bytes(__vitrina_s) {
            b"Live" => ::core::result::Result::Ok(Self::Live),
            #[cfg(any())]
            b"Legacy" => {
                #[cfg_attr(any(), allow(deprecated))]
                let __vitrina_dep = ::core::result::Result::Ok(Self::Legacy);
                __vitrina_dep
            }
            _ => {
                ::core::result::Result::Err(
                    <ParseActiveModeError<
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
impl ::core::fmt::Display for ActiveMode {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(__vitrina_f, Self::__vitrina_as_str(self))
    }
}
#[allow(rustdoc::all)]
impl ::core::str::FromStr for ActiveMode {
    type Err = ParseActiveModeError<'static>;
    fn from_str(
        __vitrina_s: &::core::primitive::str,
    ) -> ::core::result::Result<Self, <Self as ::core::str::FromStr>::Err> {
        ::core::result::Result::map_err(
            Self::try_from_str(__vitrina_s),
            ParseActiveModeError::into_owned,
        )
    }
}
#[allow(rustdoc::all)]
impl<'__vitrina> ::core::convert::TryFrom<&'__vitrina ::core::primitive::str>
for ActiveMode {
    type Error = ParseActiveModeError<'__vitrina>;
    fn try_from(
        __vitrina_s: &'__vitrina ::core::primitive::str,
    ) -> ::core::result::Result<
        Self,
        <Self as ::core::convert::TryFrom<&'__vitrina ::core::primitive::str>>::Error,
    > {
        Self::try_from_str(__vitrina_s)
    }
}
