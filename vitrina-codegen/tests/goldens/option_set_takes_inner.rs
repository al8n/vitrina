pub struct S<T> {
    item: Option<T>,
    nick: Option<String>,
    port: Option<u16>,
}
impl<T> S<T> {
    /// Sets `item`.
    pub fn set_item(
        &mut self,
        __vitrina_value: ::vitrina::Inner<Option<T>>,
    ) -> &mut Self {
        self.item = ::core::option::Option::Some(__vitrina_value);
        self
    }
    /// Sets `item` and returns `self`.
    #[must_use]
    pub fn with_item(mut self, __vitrina_value: ::vitrina::Inner<Option<T>>) -> Self
    where
        Self: ::core::marker::Sized,
    {
        self.item = ::core::option::Option::Some(__vitrina_value);
        self
    }
    /// Sets `nick`.
    pub fn set_nick(
        &mut self,
        __vitrina_value: impl ::core::convert::Into<::vitrina::Inner<Option<String>>>,
    ) -> &mut Self {
        self.nick = ::core::option::Option::Some(
            ::core::convert::Into::<
                ::vitrina::Inner<Option<String>>,
            >::into(__vitrina_value),
        );
        self
    }
    /// Sets `nick` and returns `self`.
    pub fn with_nick(
        mut self,
        __vitrina_value: &str,
    ) -> ::core::result::Result<Self, NickError>
    where
        Self: ::core::marker::Sized,
    {
        ::vitrina::__private::__assert_optional::<Option<String>>();
        let __vitrina_value = parse_nick(__vitrina_value)?;
        self.nick = ::core::option::Option::Some(__vitrina_value);
        ::core::result::Result::Ok(self)
    }
    /// Sets `port`.
    pub const fn set_port(&mut self, __vitrina_value: u16) -> &mut Self {
        ::vitrina::__private::__assert_optional::<Option<u16>>();
        self.port = ::core::option::Option::Some(__vitrina_value);
        self
    }
}
