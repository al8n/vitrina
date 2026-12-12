pub struct S {
    port: u16,
    name: String,
}
impl S {
    /// Sets `port`.
    pub fn set_port<__VitrinaV: ::core::convert::TryInto<u16>>(
        &mut self,
        __vitrina_value: __VitrinaV,
    ) -> ::core::result::Result<
        &mut Self,
        <__VitrinaV as ::core::convert::TryInto<u16>>::Error,
    > {
        let __vitrina_value = <__VitrinaV as ::core::convert::TryInto<
            u16,
        >>::try_into(__vitrina_value)?;
        self.port = __vitrina_value;
        ::core::result::Result::Ok(self)
    }
    /// Sets `port`.
    pub fn set_port_mapped<'__vitrina, __VitrinaV: ::core::convert::TryInto<u16>>(
        &'__vitrina mut self,
        __vitrina_value: __VitrinaV,
    ) -> ::vitrina::__private::TrySetResult<'__vitrina, Self, fn(&()) -> PortError>
    where
        ::vitrina::__private::ReturnOf<
            '__vitrina,
            fn(&()) -> PortError,
        >: ::core::convert::From<<__VitrinaV as ::core::convert::TryInto<u16>>::Error>,
    {
        let __vitrina_value = <__VitrinaV as ::core::convert::TryInto<
            u16,
        >>::try_into(__vitrina_value)?;
        self.port = __vitrina_value;
        ::core::result::Result::Ok(self)
    }
    /// Sets `port`.
    pub fn set_port_str(
        &mut self,
        __vitrina_value: &str,
    ) -> ::core::result::Result<&mut Self, PortError> {
        let __vitrina_value = parse_port(__vitrina_value)?;
        self.port = __vitrina_value;
        ::core::result::Result::Ok(self)
    }
    /// Sets `port`.
    pub const fn set_port_const(
        &mut self,
        __vitrina_value: u16,
    ) -> ::core::result::Result<&mut Self, PortError> {
        let __vitrina_value = match check_port(__vitrina_value) {
            ::core::result::Result::Ok(__vitrina_value) => __vitrina_value,
            ::core::result::Result::Err(__vitrina_err) => {
                return ::core::result::Result::Err(__vitrina_err);
            }
        };
        self.port = __vitrina_value;
        ::core::result::Result::Ok(self)
    }
    /// Sets `port` and returns `self`.
    pub fn with_port<__VitrinaV: ::core::convert::TryInto<u16>>(
        mut self,
        __vitrina_value: __VitrinaV,
    ) -> ::core::result::Result<Self, PortError>
    where
        PortError: ::core::convert::From<
            <__VitrinaV as ::core::convert::TryInto<u16>>::Error,
        >,
    {
        let __vitrina_value = <__VitrinaV as ::core::convert::TryInto<
            u16,
        >>::try_into(__vitrina_value)?;
        self.port = __vitrina_value;
        ::core::result::Result::Ok(self)
    }
    /// Sets `port` and returns `self`.
    pub fn with_port_str(
        mut self,
        __vitrina_value: &str,
    ) -> ::core::result::Result<Self, PortError> {
        let __vitrina_value = parse_port(__vitrina_value)?;
        self.port = __vitrina_value;
        ::core::result::Result::Ok(self)
    }
    /// Sets `port` and returns `self`.
    #[must_use]
    pub const fn with_port_doubled(mut self, __vitrina_value: u16) -> Self {
        self.port = double_port(__vitrina_value);
        self
    }
    /// Sets `name`.
    pub fn set_name(
        &mut self,
        __vitrina_value: impl ::core::convert::Into<String>,
    ) -> &mut Self {
        self.name = ::core::convert::Into::<String>::into(__vitrina_value);
        self
    }
    /// Sets `name` and returns `self`.
    #[must_use]
    pub fn with_name(
        mut self,
        __vitrina_value: impl ::core::convert::Into<String>,
    ) -> Self {
        self.name = ::core::convert::Into::<String>::into(__vitrina_value);
        self
    }
}
