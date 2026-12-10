#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Member,
    UserPost,
    Admin,
}
impl Role {
    /// Returns whether `self` is `Member`.
    pub const fn is_member(&self) -> bool {
        ::core::matches!(self, Self::Member)
    }
    /// Returns whether `self` is `UserPost`.
    pub const fn is_user_post(&self) -> bool {
        ::core::matches!(self, Self::UserPost)
    }
    /// Returns whether `self` is `Admin`.
    pub const fn is_admin(&self) -> bool {
        ::core::matches!(self, Self::Admin)
    }
    /// Returns the string form of this variant.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Member => "MEMBER",
            Self::UserPost => "USER_POST",
            Self::Admin => "SUPER",
        }
    }
    /// Parses a variant from its string form.
    #[allow(clippy::needless_lifetimes)]
    pub const fn try_from_str<'__vitrina>(
        s: &'__vitrina str,
    ) -> ::core::result::Result<Self, ParseRoleError<'__vitrina>> {
        match <::core::primitive::str>::as_bytes(s) {
            b"MEMBER" | b"user" => ::core::result::Result::Ok(Self::Member),
            b"USER_POST" => ::core::result::Result::Ok(Self::UserPost),
            b"SUPER" => ::core::result::Result::Ok(Self::Admin),
            _ => {
                ::core::result::Result::Err(
                    ParseRoleError(
                        ::vitrina::__private::Cow::<'__vitrina, str>::from_ref(s),
                    ),
                )
            }
        }
    }
}
impl ::core::fmt::Display for Role {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, Self::as_str(self))
    }
}
/// The error returned when parsing `Role` from a string fails.
pub struct ParseRoleError<'a>(::vitrina::__private::Cow<'a, str>);
impl ParseRoleError<'_> {
    /// Returns the input that was rejected.
    pub const fn input(&self) -> &str {
        ::vitrina::__private::cow_as_str(&self.0)
    }
    /// Converts this error into an owned `'static` error.
    pub fn into_owned(self) -> ParseRoleError<'static> {
        ParseRoleError(::vitrina::__private::into_owned_str(self.0))
    }
}
impl ::core::fmt::Debug for ParseRoleError<'_> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        let mut tuple = ::core::fmt::Formatter::debug_tuple(f, "ParseRoleError");
        ::core::fmt::DebugTuple::field(
            &mut tuple,
            &::vitrina::__private::cow_as_str(&self.0),
        );
        ::core::fmt::DebugTuple::finish(&mut tuple)
    }
}
#[automatically_derived]
impl ::core::clone::Clone for ParseRoleError<'_> {
    fn clone(&self) -> Self {
        Self(::core::clone::Clone::clone(&self.0))
    }
}
impl ::core::cmp::PartialEq for ParseRoleError<'_> {
    fn eq(&self, other: &Self) -> bool {
        ::core::cmp::PartialEq::eq(
            ::vitrina::__private::cow_as_str(&self.0),
            ::vitrina::__private::cow_as_str(&other.0),
        )
    }
}
impl ::core::cmp::Eq for ParseRoleError<'_> {}
impl ::core::fmt::Display for ParseRoleError<'_> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::vitrina::__private::fmt_parse_error(
            f,
            "Role",
            ::vitrina::__private::cow_as_str(&self.0),
            &["MEMBER", "USER_POST", "SUPER"],
        )
    }
}
impl ::core::error::Error for ParseRoleError<'_> {}
impl ::core::str::FromStr for Role {
    type Err = ParseRoleError<'static>;
    fn from_str(
        s: &str,
    ) -> ::core::result::Result<Self, <Self as ::core::str::FromStr>::Err> {
        ::core::result::Result::map_err(
            Self::try_from_str(s),
            ParseRoleError::into_owned,
        )
    }
}
impl<'__vitrina> ::core::convert::TryFrom<&'__vitrina str> for Role {
    type Error = ParseRoleError<'__vitrina>;
    fn try_from(
        s: &'__vitrina str,
    ) -> ::core::result::Result<
        Self,
        <Self as ::core::convert::TryFrom<&'__vitrina str>>::Error,
    > {
        Self::try_from_str(s)
    }
}
