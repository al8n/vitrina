pub struct S {
    port: u16,
    name: String,
}
impl S {
    /// Sets `port`.
    pub fn set_port<__V: ::core::convert::TryInto<u16>>(
        &mut self,
        value: __V,
    ) -> ::core::result::Result<
        &mut Self,
        <__V as ::core::convert::TryInto<u16>>::Error,
    > {
        let value = <__V as ::core::convert::TryInto<u16>>::try_into(value)?;
        self.port = value;
        ::core::result::Result::Ok(self)
    }
    /// Sets `port`.
    pub fn set_port_mapped<__V: ::core::convert::TryInto<u16>>(
        &mut self,
        value: __V,
    ) -> ::core::result::Result<&mut Self, PortError>
    where
        PortError: ::core::convert::From<<__V as ::core::convert::TryInto<u16>>::Error>,
    {
        let value = <__V as ::core::convert::TryInto<u16>>::try_into(value)?;
        self.port = value;
        ::core::result::Result::Ok(self)
    }
    /// Sets `port`.
    pub fn set_port_str(
        &mut self,
        value: &str,
    ) -> ::core::result::Result<&mut Self, PortError> {
        let value = parse_port(value)?;
        self.port = value;
        ::core::result::Result::Ok(self)
    }
    /// Sets `port`.
    pub const fn set_port_const(
        &mut self,
        value: u16,
    ) -> ::core::result::Result<&mut Self, PortError> {
        let value = match check_port(value) {
            #[allow(unused_mut)]
            ::core::result::Result::Ok(mut __vitrina_value) => __vitrina_value,
            #[allow(unused_mut)]
            ::core::result::Result::Err(mut __vitrina_err) => {
                return ::core::result::Result::Err(__vitrina_err);
            }
        };
        self.port = value;
        ::core::result::Result::Ok(self)
    }
    /// Sets `port` and returns `self`.
    pub fn with_port<__V: ::core::convert::TryInto<u16>>(
        mut self,
        value: __V,
    ) -> ::core::result::Result<Self, PortError>
    where
        PortError: ::core::convert::From<<__V as ::core::convert::TryInto<u16>>::Error>,
    {
        let value = <__V as ::core::convert::TryInto<u16>>::try_into(value)?;
        self.port = value;
        ::core::result::Result::Ok(self)
    }
    /// Sets `port` and returns `self`.
    pub fn with_port_str(
        mut self,
        value: &str,
    ) -> ::core::result::Result<Self, PortError> {
        let value = parse_port(value)?;
        self.port = value;
        ::core::result::Result::Ok(self)
    }
    /// Sets `port` and returns `self`.
    #[must_use]
    pub const fn with_port_doubled(mut self, value: u16) -> Self {
        self.port = double_port(value);
        self
    }
    /// Sets `name`.
    pub fn set_name(&mut self, value: impl ::core::convert::Into<String>) -> &mut Self {
        self.name = ::core::convert::Into::<String>::into(value);
        self
    }
    /// Sets `name` and returns `self`.
    #[must_use]
    pub fn with_name(mut self, value: impl ::core::convert::Into<String>) -> Self {
        self.name = ::core::convert::Into::<String>::into(value);
        self
    }
}
