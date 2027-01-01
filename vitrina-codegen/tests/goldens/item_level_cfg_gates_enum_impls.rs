#[cfg(any())]
pub enum GatedEnum {
    Alpha,
    Beta,
}
#[cfg(any())]
/// The error returned when parsing `GatedEnum` from a string fails.
pub struct ParseGatedEnumError<'a>(
    ::vitrina::__private::Cow<'a, ::core::primitive::str>,
);
#[cfg(any())]
impl<'a> ParseGatedEnumError<'a> {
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
    pub fn into_owned(self) -> ParseGatedEnumError<'static> {
        ParseGatedEnumError(::vitrina::__private::into_owned_str(self.0))
    }
}
#[cfg(any())]
impl ::core::fmt::Debug for ParseGatedEnumError<'_> {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::DebugTuple::finish(
            ::core::fmt::DebugTuple::field(
                &mut ::core::fmt::Formatter::debug_tuple(
                    __vitrina_f,
                    "ParseGatedEnumError",
                ),
                &::vitrina::__private::cow_as_str(&self.0),
            ),
        )
    }
}
#[cfg(any())]
#[automatically_derived]
impl ::core::clone::Clone for ParseGatedEnumError<'_> {
    fn clone(&self) -> Self {
        Self(::core::clone::Clone::clone(&self.0))
    }
}
#[cfg(any())]
impl ::core::cmp::PartialEq for ParseGatedEnumError<'_> {
    fn eq(&self, __vitrina_other: &Self) -> ::core::primitive::bool {
        ::core::cmp::PartialEq::eq(
            ::vitrina::__private::cow_as_str(&self.0),
            ::vitrina::__private::cow_as_str(&__vitrina_other.0),
        )
    }
}
#[cfg(any())]
impl ::core::cmp::Eq for ParseGatedEnumError<'_> {}
#[cfg(any())]
impl ::core::fmt::Display for ParseGatedEnumError<'_> {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::vitrina::__private::fmt_parse_error(
            __vitrina_f,
            "GatedEnum",
            ::vitrina::__private::cow_as_str(&self.0),
            &["Alpha", "Beta"],
        )
    }
}
#[cfg(any())]
impl ::core::error::Error for ParseGatedEnumError<'_> {}
#[cfg(any())]
#[allow(rustdoc::all)]
impl GatedEnum {
    /// Returns whether `self` is `Alpha`.
    pub const fn is_alpha(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Alpha)
    }
    /// Returns whether `self` is `Beta`.
    pub const fn is_beta(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Beta)
    }
    #[inline(always)]
    const fn __vitrina_as_str(&self) -> &'static ::core::primitive::str {
        match *self {
            Self::Alpha => "Alpha",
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
    ) -> ::core::result::Result<Self, ParseGatedEnumError<'__vitrina>> {
        match <::core::primitive::str>::as_bytes(__vitrina_s) {
            b"Alpha" => ::core::result::Result::Ok(Self::Alpha),
            b"Beta" => ::core::result::Result::Ok(Self::Beta),
            _ => {
                ::core::result::Result::Err(
                    <ParseGatedEnumError<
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
impl ::core::fmt::Display for GatedEnum {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(__vitrina_f, Self::__vitrina_as_str(self))
    }
}
#[cfg(any())]
#[allow(rustdoc::all)]
impl ::core::str::FromStr for GatedEnum {
    type Err = ParseGatedEnumError<'static>;
    fn from_str(
        __vitrina_s: &::core::primitive::str,
    ) -> ::core::result::Result<Self, <Self as ::core::str::FromStr>::Err> {
        ::core::result::Result::map_err(
            Self::try_from_str(__vitrina_s),
            ParseGatedEnumError::into_owned,
        )
    }
}
#[cfg(any())]
#[allow(rustdoc::all)]
impl<'__vitrina> ::core::convert::TryFrom<&'__vitrina ::core::primitive::str>
for GatedEnum {
    type Error = ParseGatedEnumError<'__vitrina>;
    fn try_from(
        __vitrina_s: &'__vitrina ::core::primitive::str,
    ) -> ::core::result::Result<
        Self,
        <Self as ::core::convert::TryFrom<&'__vitrina ::core::primitive::str>>::Error,
    > {
        Self::try_from_str(__vitrina_s)
    }
}
#[cfg(any())]
impl ::vitrina::Viewable for GatedEnum {
    type View<'a> = &'a Self where Self: 'a;
    type Ref<'a> = &'a Self where Self: 'a;
    fn view(&self) -> <Self as ::vitrina::Viewable>::View<'_> {
        self
    }
    fn view_ref(&self) -> <Self as ::vitrina::Viewable>::Ref<'_> {
        self
    }
}
#[cfg(any())]
impl ::vitrina::ViewableMut for GatedEnum {
    type ViewMut<'a> = &'a mut Self where Self: 'a;
    type RefMut<'a> = &'a mut Self where Self: 'a;
    fn view_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::ViewMut<'_> {
        self
    }
    fn view_ref_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::RefMut<'_> {
        self
    }
}
#[cfg(any())]
impl ::vitrina::ConstViewable for GatedEnum {
    type Viewer = ::vitrina::RefViewer<Self>;
    const VIEWER: ::vitrina::RefViewer<Self> = ::vitrina::RefViewer::new();
}
#[cfg(any())]
impl ::vitrina::ConstViewableMut for GatedEnum {
    type ViewerMut = ::vitrina::RefMutViewer<Self>;
    const VIEWER_MUT: ::vitrina::RefMutViewer<Self> = ::vitrina::RefMutViewer::new();
}
#[cfg(any())]
impl ::vitrina::ConstOptionViewable for GatedEnum {
    type OptionViewer = ::vitrina::OptionRefViewer<Self>;
    const OPTION_VIEWER: ::vitrina::OptionRefViewer<Self> = ::vitrina::OptionRefViewer::new();
}
#[cfg(any())]
impl ::vitrina::ConstOptionViewableMut for GatedEnum {
    type OptionViewerMut = ::vitrina::OptionRefMutViewer<Self>;
    const OPTION_VIEWER_MUT: ::vitrina::OptionRefMutViewer<Self> = ::vitrina::OptionRefMutViewer::new();
}
