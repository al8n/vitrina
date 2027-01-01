#[derive(Debug, PartialEq, Eq)]
pub enum Kind {
    Member,
    UserPost,
}
/// The error returned when parsing `Kind` from a string fails.
pub struct BadKind<'a>(::vitrina::__private::Cow<'a, ::core::primitive::str>);
impl<'a> BadKind<'a> {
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
    pub fn into_owned(self) -> BadKind<'static> {
        BadKind(::vitrina::__private::into_owned_str(self.0))
    }
}
impl ::core::fmt::Debug for BadKind<'_> {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::DebugTuple::finish(
            ::core::fmt::DebugTuple::field(
                &mut ::core::fmt::Formatter::debug_tuple(__vitrina_f, "BadKind"),
                &::vitrina::__private::cow_as_str(&self.0),
            ),
        )
    }
}
#[automatically_derived]
impl ::core::clone::Clone for BadKind<'_> {
    fn clone(&self) -> Self {
        Self(::core::clone::Clone::clone(&self.0))
    }
}
impl ::core::cmp::PartialEq for BadKind<'_> {
    fn eq(&self, __vitrina_other: &Self) -> ::core::primitive::bool {
        ::core::cmp::PartialEq::eq(
            ::vitrina::__private::cow_as_str(&self.0),
            ::vitrina::__private::cow_as_str(&__vitrina_other.0),
        )
    }
}
impl ::core::cmp::Eq for BadKind<'_> {}
impl ::core::fmt::Display for BadKind<'_> {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::vitrina::__private::fmt_parse_error(
            __vitrina_f,
            "Kind",
            ::vitrina::__private::cow_as_str(&self.0),
            &["Member", "UserPost"],
        )
    }
}
impl ::core::error::Error for BadKind<'_> {}
#[allow(rustdoc::all)]
impl Kind {
    /// Returns whether `self` is `Member`.
    pub const fn is_member(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Member)
    }
    /// Returns whether `self` is `UserPost`.
    pub const fn is_user_post(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::UserPost)
    }
    /// Returns the string form of this variant.
    pub const fn as_str(&self) -> &'static ::core::primitive::str {
        match *self {
            Self::Member => "Member",
            Self::UserPost => "UserPost",
        }
    }
    /// Parses a variant from its string form.
    #[allow(clippy::needless_lifetimes)]
    pub const fn try_from_str<'__vitrina>(
        __vitrina_s: &'__vitrina ::core::primitive::str,
    ) -> ::core::result::Result<Self, BadKind<'__vitrina>> {
        let __vitrina_bytes = <::core::primitive::str>::as_bytes(
            <::core::primitive::str>::trim_ascii(__vitrina_s),
        );
        if ::vitrina::__private::eq_ignore_ascii_case(__vitrina_bytes, b"member")
            || ::vitrina::__private::eq_ignore_ascii_case(__vitrina_bytes, b"usr")
        {
            return ::core::result::Result::Ok(Self::Member);
        }
        if ::vitrina::__private::eq_ignore_ascii_case(__vitrina_bytes, b"userpost")
            || ::vitrina::__private::eq_ignore_ascii_case(__vitrina_bytes, b"user_post")
            || ::vitrina::__private::eq_ignore_ascii_case(__vitrina_bytes, b"user-post")
            || ::vitrina::__private::eq_ignore_ascii_case(__vitrina_bytes, b"user post")
        {
            return ::core::result::Result::Ok(Self::UserPost);
        }
        ::core::result::Result::Err(
            <BadKind<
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
impl ::core::str::FromStr for Kind {
    type Err = BadKind<'static>;
    fn from_str(
        __vitrina_s: &::core::primitive::str,
    ) -> ::core::result::Result<Self, <Self as ::core::str::FromStr>::Err> {
        ::core::result::Result::map_err(
            Self::try_from_str(__vitrina_s),
            BadKind::into_owned,
        )
    }
}
