pub struct S<T> {
    item: Option<T>,
    nick: Option<String>,
    port: Option<u16>,
}
impl<T> S<T> {
    /// Sets `item`.
    pub fn set_item(&mut self, value: ::vitrina::Inner<Option<T>>) -> &mut Self {
        self.item = ::core::option::Option::Some(value);
        self
    }
    /// Sets `item` and returns `self`.
    #[must_use]
    pub fn with_item(mut self, value: ::vitrina::Inner<Option<T>>) -> Self {
        self.item = ::core::option::Option::Some(value);
        self
    }
    /// Sets `nick`.
    pub fn set_nick(
        &mut self,
        value: impl ::core::convert::Into<::vitrina::Inner<Option<String>>>,
    ) -> &mut Self {
        self.nick = ::core::option::Option::Some(
            ::core::convert::Into::<::vitrina::Inner<Option<String>>>::into(value),
        );
        self
    }
    /// Sets `nick` and returns `self`.
    #[must_use]
    pub fn with_nick(mut self, value: &str) -> ::core::result::Result<Self, NickError> {
        ::vitrina::__private::__assert_optional::<Option<String>>();
        let value = parse_nick(value)?;
        self.nick = ::core::option::Option::Some(value);
        ::core::result::Result::Ok(self)
    }
    /// Sets `port`.
    pub const fn set_port(&mut self, value: u16) -> &mut Self {
        ::vitrina::__private::__assert_optional::<Option<u16>>();
        self.port = ::core::option::Option::Some(value);
        self
    }
}
