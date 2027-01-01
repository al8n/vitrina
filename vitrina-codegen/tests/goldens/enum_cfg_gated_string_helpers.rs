pub enum CfgText {
    On,
    Off,
}
#[cfg(any())]
/// The error returned when parsing `CfgText` from a string fails.
pub struct ParseCfgTextError<'a>(::vitrina::__private::Cow<'a, ::core::primitive::str>);
#[cfg(any())]
impl<'a> ParseCfgTextError<'a> {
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
    pub fn into_owned(self) -> ParseCfgTextError<'static> {
        ParseCfgTextError(::vitrina::__private::into_owned_str(self.0))
    }
}
#[cfg(any())]
impl ::core::fmt::Debug for ParseCfgTextError<'_> {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::DebugTuple::finish(
            ::core::fmt::DebugTuple::field(
                &mut ::core::fmt::Formatter::debug_tuple(
                    __vitrina_f,
                    "ParseCfgTextError",
                ),
                &::vitrina::__private::cow_as_str(&self.0),
            ),
        )
    }
}
#[cfg(any())]
#[automatically_derived]
impl ::core::clone::Clone for ParseCfgTextError<'_> {
    fn clone(&self) -> Self {
        Self(::core::clone::Clone::clone(&self.0))
    }
}
#[cfg(any())]
impl ::core::cmp::PartialEq for ParseCfgTextError<'_> {
    fn eq(&self, __vitrina_other: &Self) -> ::core::primitive::bool {
        ::core::cmp::PartialEq::eq(
            ::vitrina::__private::cow_as_str(&self.0),
            ::vitrina::__private::cow_as_str(&__vitrina_other.0),
        )
    }
}
#[cfg(any())]
impl ::core::cmp::Eq for ParseCfgTextError<'_> {}
#[cfg(any())]
impl ::core::fmt::Display for ParseCfgTextError<'_> {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::vitrina::__private::fmt_parse_error(
            __vitrina_f,
            "CfgText",
            ::vitrina::__private::cow_as_str(&self.0),
            &["On", "Off"],
        )
    }
}
#[cfg(any())]
impl ::core::error::Error for ParseCfgTextError<'_> {}
#[allow(rustdoc::all)]
impl CfgText {
    /// Returns whether `self` is `On`.
    pub const fn is_on(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::On)
    }
    /// Returns whether `self` is `Off`.
    pub const fn is_off(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Off)
    }
    #[cfg(any())]
    #[inline(always)]
    const fn __vitrina_as_str(&self) -> &'static ::core::primitive::str {
        match *self {
            Self::On => "On",
            Self::Off => "Off",
        }
    }
    /// Returns the string form of this variant.
    #[cfg(any())]
    pub const fn as_str(&self) -> &'static ::core::primitive::str {
        Self::__vitrina_as_str(self)
    }
    /// Parses a variant from its string form.
    #[allow(clippy::needless_lifetimes)]
    #[cfg(any())]
    pub const fn try_from_str<'__vitrina>(
        __vitrina_s: &'__vitrina ::core::primitive::str,
    ) -> ::core::result::Result<Self, ParseCfgTextError<'__vitrina>> {
        match <::core::primitive::str>::as_bytes(__vitrina_s) {
            b"On" => ::core::result::Result::Ok(Self::On),
            b"Off" => ::core::result::Result::Ok(Self::Off),
            _ => {
                ::core::result::Result::Err(
                    <ParseCfgTextError<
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
#[cfg(any())]
#[allow(rustdoc::all)]
impl ::core::fmt::Display for CfgText {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(__vitrina_f, Self::__vitrina_as_str(self))
    }
}
#[cfg(any())]
#[allow(rustdoc::all)]
impl ::core::str::FromStr for CfgText {
    type Err = ParseCfgTextError<'static>;
    fn from_str(
        __vitrina_s: &::core::primitive::str,
    ) -> ::core::result::Result<Self, <Self as ::core::str::FromStr>::Err> {
        ::core::result::Result::map_err(
            Self::try_from_str(__vitrina_s),
            ParseCfgTextError::into_owned,
        )
    }
}
#[cfg(any())]
#[allow(rustdoc::all)]
impl<'__vitrina> ::core::convert::TryFrom<&'__vitrina ::core::primitive::str>
for CfgText {
    type Error = ParseCfgTextError<'__vitrina>;
    fn try_from(
        __vitrina_s: &'__vitrina ::core::primitive::str,
    ) -> ::core::result::Result<
        Self,
        <Self as ::core::convert::TryFrom<&'__vitrina ::core::primitive::str>>::Error,
    > {
        Self::try_from_str(__vitrina_s)
    }
}
