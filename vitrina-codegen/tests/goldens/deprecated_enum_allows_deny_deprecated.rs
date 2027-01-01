#[cfg_attr(all(), deprecated = "old")]
pub enum LegacyMode {
    Fast,
    Slow,
}
/// The error returned when parsing `LegacyMode` from a string fails.
pub struct ParseLegacyModeError<'a>(
    ::vitrina::__private::Cow<'a, ::core::primitive::str>,
);
impl<'a> ParseLegacyModeError<'a> {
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
    pub fn into_owned(self) -> ParseLegacyModeError<'static> {
        ParseLegacyModeError(::vitrina::__private::into_owned_str(self.0))
    }
}
impl ::core::fmt::Debug for ParseLegacyModeError<'_> {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::DebugTuple::finish(
            ::core::fmt::DebugTuple::field(
                &mut ::core::fmt::Formatter::debug_tuple(
                    __vitrina_f,
                    "ParseLegacyModeError",
                ),
                &::vitrina::__private::cow_as_str(&self.0),
            ),
        )
    }
}
#[automatically_derived]
impl ::core::clone::Clone for ParseLegacyModeError<'_> {
    fn clone(&self) -> Self {
        Self(::core::clone::Clone::clone(&self.0))
    }
}
impl ::core::cmp::PartialEq for ParseLegacyModeError<'_> {
    fn eq(&self, __vitrina_other: &Self) -> ::core::primitive::bool {
        ::core::cmp::PartialEq::eq(
            ::vitrina::__private::cow_as_str(&self.0),
            ::vitrina::__private::cow_as_str(&__vitrina_other.0),
        )
    }
}
impl ::core::cmp::Eq for ParseLegacyModeError<'_> {}
impl ::core::fmt::Display for ParseLegacyModeError<'_> {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::vitrina::__private::fmt_parse_error(
            __vitrina_f,
            "LegacyMode",
            ::vitrina::__private::cow_as_str(&self.0),
            &["Fast", "Slow"],
        )
    }
}
impl ::core::error::Error for ParseLegacyModeError<'_> {}
const _: () = {
    #[cfg_attr(all(), allow(deprecated))]
    type __VitrinaItem = LegacyMode;
    #[allow(rustdoc::all)]
    impl __VitrinaItem {
        /// Returns whether `self` is `Fast`.
        pub const fn is_fast(&self) -> ::core::primitive::bool {
            #[cfg_attr(all(), allow(deprecated))] { ::core::matches!(self, Self::Fast) }
        }
        /// Returns whether `self` is `Slow`.
        pub const fn is_slow(&self) -> ::core::primitive::bool {
            #[cfg_attr(all(), allow(deprecated))] { ::core::matches!(self, Self::Slow) }
        }
        #[inline(always)]
        #[cfg_attr(all(), allow(deprecated))]
        const fn __vitrina_as_str(&self) -> &'static ::core::primitive::str {
            match *self {
                Self::Fast => "Fast",
                Self::Slow => "Slow",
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
        ) -> ::core::result::Result<Self, ParseLegacyModeError<'__vitrina>> {
            match <::core::primitive::str>::as_bytes(__vitrina_s) {
                b"Fast" => {
                    #[cfg_attr(all(), allow(deprecated))]
                    let __vitrina_dep = ::core::result::Result::Ok(Self::Fast);
                    __vitrina_dep
                }
                b"Slow" => {
                    #[cfg_attr(all(), allow(deprecated))]
                    let __vitrina_dep = ::core::result::Result::Ok(Self::Slow);
                    __vitrina_dep
                }
                _ => {
                    ::core::result::Result::Err(
                        <ParseLegacyModeError<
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
    impl ::core::fmt::Display for __VitrinaItem {
        fn fmt(
            &self,
            __vitrina_f: &mut ::core::fmt::Formatter<'_>,
        ) -> ::core::fmt::Result {
            ::core::fmt::Formatter::write_str(__vitrina_f, Self::__vitrina_as_str(self))
        }
    }
    #[allow(rustdoc::all)]
    impl ::core::str::FromStr for __VitrinaItem {
        type Err = ParseLegacyModeError<'static>;
        fn from_str(
            __vitrina_s: &::core::primitive::str,
        ) -> ::core::result::Result<Self, <Self as ::core::str::FromStr>::Err> {
            ::core::result::Result::map_err(
                Self::try_from_str(__vitrina_s),
                ParseLegacyModeError::into_owned,
            )
        }
    }
    #[allow(rustdoc::all)]
    impl<'__vitrina> ::core::convert::TryFrom<&'__vitrina ::core::primitive::str>
    for __VitrinaItem {
        type Error = ParseLegacyModeError<'__vitrina>;
        fn try_from(
            __vitrina_s: &'__vitrina ::core::primitive::str,
        ) -> ::core::result::Result<
            Self,
            <Self as ::core::convert::TryFrom<&'__vitrina ::core::primitive::str>>::Error,
        > {
            Self::try_from_str(__vitrina_s)
        }
    }
};
#[cfg_attr(all(), allow(deprecated))]
impl ::vitrina::Viewable for LegacyMode {
    type View<'a> = &'a Self where Self: 'a;
    type Ref<'a> = &'a Self where Self: 'a;
    fn view(&self) -> <Self as ::vitrina::Viewable>::View<'_> {
        self
    }
    fn view_ref(&self) -> <Self as ::vitrina::Viewable>::Ref<'_> {
        self
    }
}
#[cfg_attr(all(), allow(deprecated))]
impl ::vitrina::ViewableMut for LegacyMode {
    type ViewMut<'a> = &'a mut Self where Self: 'a;
    type RefMut<'a> = &'a mut Self where Self: 'a;
    fn view_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::ViewMut<'_> {
        self
    }
    fn view_ref_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::RefMut<'_> {
        self
    }
}
#[cfg_attr(all(), allow(deprecated))]
impl ::vitrina::ConstViewable for LegacyMode {
    type Viewer = ::vitrina::RefViewer<Self>;
    const VIEWER: ::vitrina::RefViewer<Self> = ::vitrina::RefViewer::new();
}
#[cfg_attr(all(), allow(deprecated))]
impl ::vitrina::ConstViewableMut for LegacyMode {
    type ViewerMut = ::vitrina::RefMutViewer<Self>;
    const VIEWER_MUT: ::vitrina::RefMutViewer<Self> = ::vitrina::RefMutViewer::new();
}
#[cfg_attr(all(), allow(deprecated))]
impl ::vitrina::ConstOptionViewable for LegacyMode {
    type OptionViewer = ::vitrina::OptionRefViewer<Self>;
    const OPTION_VIEWER: ::vitrina::OptionRefViewer<Self> = ::vitrina::OptionRefViewer::new();
}
#[cfg_attr(all(), allow(deprecated))]
impl ::vitrina::ConstOptionViewableMut for LegacyMode {
    type OptionViewerMut = ::vitrina::OptionRefMutViewer<Self>;
    const OPTION_VIEWER_MUT: ::vitrina::OptionRefMutViewer<Self> = ::vitrina::OptionRefMutViewer::new();
}
