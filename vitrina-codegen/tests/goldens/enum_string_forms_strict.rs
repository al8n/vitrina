#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Member,
    UserPost,
    Admin,
}
/// The error returned when parsing `Role` from a string fails.
pub struct ParseRoleError<'a>(::vitrina::__private::Cow<'a, ::core::primitive::str>);
impl<'a> ParseRoleError<'a> {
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
    pub fn into_owned(self) -> ParseRoleError<'static> {
        ParseRoleError(::vitrina::__private::into_owned_str(self.0))
    }
}
impl ::core::fmt::Debug for ParseRoleError<'_> {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::DebugTuple::finish(
            ::core::fmt::DebugTuple::field(
                &mut ::core::fmt::Formatter::debug_tuple(__vitrina_f, "ParseRoleError"),
                &::vitrina::__private::cow_as_str(&self.0),
            ),
        )
    }
}
#[automatically_derived]
impl ::core::clone::Clone for ParseRoleError<'_> {
    fn clone(&self) -> Self {
        Self(::core::clone::Clone::clone(&self.0))
    }
}
impl ::core::cmp::PartialEq for ParseRoleError<'_> {
    fn eq(&self, __vitrina_other: &Self) -> ::core::primitive::bool {
        ::core::cmp::PartialEq::eq(
            ::vitrina::__private::cow_as_str(&self.0),
            ::vitrina::__private::cow_as_str(&__vitrina_other.0),
        )
    }
}
impl ::core::cmp::Eq for ParseRoleError<'_> {}
impl ::core::fmt::Display for ParseRoleError<'_> {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::vitrina::__private::fmt_parse_error(
            __vitrina_f,
            "Role",
            ::vitrina::__private::cow_as_str(&self.0),
            &["MEMBER", "USER_POST", "SUPER"],
        )
    }
}
impl ::core::error::Error for ParseRoleError<'_> {}
#[allow(rustdoc::all)]
impl Role {
    /// Returns whether `self` is `Member`.
    pub const fn is_member(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Member)
    }
    /// Returns whether `self` is `UserPost`.
    pub const fn is_user_post(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::UserPost)
    }
    /// Returns whether `self` is `Admin`.
    pub const fn is_admin(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Admin)
    }
    #[inline(always)]
    const fn __vitrina_as_str(&self) -> &'static ::core::primitive::str {
        match *self {
            Self::Member => "MEMBER",
            Self::UserPost => "USER_POST",
            Self::Admin => "SUPER",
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
    ) -> ::core::result::Result<Self, ParseRoleError<'__vitrina>> {
        match <::core::primitive::str>::as_bytes(__vitrina_s) {
            b"MEMBER" | b"user" => ::core::result::Result::Ok(Self::Member),
            b"USER_POST" => ::core::result::Result::Ok(Self::UserPost),
            b"SUPER" => ::core::result::Result::Ok(Self::Admin),
            _ => {
                ::core::result::Result::Err(
                    <ParseRoleError<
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
impl ::core::fmt::Display for Role {
    fn fmt(&self, __vitrina_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(__vitrina_f, Self::__vitrina_as_str(self))
    }
}
#[allow(rustdoc::all)]
impl ::core::str::FromStr for Role {
    type Err = ParseRoleError<'static>;
    fn from_str(
        __vitrina_s: &::core::primitive::str,
    ) -> ::core::result::Result<Self, <Self as ::core::str::FromStr>::Err> {
        ::core::result::Result::map_err(
            Self::try_from_str(__vitrina_s),
            ParseRoleError::into_owned,
        )
    }
}
#[allow(rustdoc::all)]
impl<'__vitrina> ::core::convert::TryFrom<&'__vitrina ::core::primitive::str> for Role {
    type Error = ParseRoleError<'__vitrina>;
    fn try_from(
        __vitrina_s: &'__vitrina ::core::primitive::str,
    ) -> ::core::result::Result<
        Self,
        <Self as ::core::convert::TryFrom<&'__vitrina ::core::primitive::str>>::Error,
    > {
        Self::try_from_str(__vitrina_s)
    }
}
