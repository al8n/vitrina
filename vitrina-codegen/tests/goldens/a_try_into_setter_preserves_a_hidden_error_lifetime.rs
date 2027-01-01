pub struct S {
    port: u16,
}
#[allow(rustdoc::all)]
impl S {
    /// Sets `port`.
    pub fn set_port<'__vitrina, __VitrinaV: ::core::convert::TryInto<u16>>(
        &mut self,
        __vitrina_value: __VitrinaV,
    ) -> ::core::result::Result<
        &mut Self,
        ::vitrina::__private::ReturnOf<'__vitrina, fn(&()) -> ErrAlias>,
    >
    where
        ::vitrina::__private::ReturnOf<
            '__vitrina,
            fn(&()) -> ErrAlias,
        >: ::core::convert::From<<__VitrinaV as ::core::convert::TryInto<u16>>::Error>,
    {
        let __vitrina_value = <__VitrinaV as ::core::convert::TryInto<
            u16,
        >>::try_into(__vitrina_value)?;
        self.port = __vitrina_value;
        ::core::result::Result::Ok(self)
    }
    /// Sets `port`.
    pub fn set_port_wildcard<'__vitrina, __VitrinaV: ::core::convert::TryInto<u16>>(
        &'__vitrina mut self,
        __vitrina_value: __VitrinaV,
    ) -> ::core::result::Result<&'__vitrina mut Self, ErrAlias<'__vitrina>>
    where
        ErrAlias<
            '__vitrina,
        >: ::core::convert::From<<__VitrinaV as ::core::convert::TryInto<u16>>::Error>,
    {
        let __vitrina_value = <__VitrinaV as ::core::convert::TryInto<
            u16,
        >>::try_into(__vitrina_value)?;
        self.port = __vitrina_value;
        ::core::result::Result::Ok(self)
    }
    /// Sets `port`.
    #[forbid(unused_mut)]
    pub const fn set_port_forbid(
        &mut self,
        __vitrina_value: u16,
    ) -> ::core::result::Result<&mut Self, PortErr> {
        let __vitrina_value = match check_port(__vitrina_value) {
            ::core::result::Result::Ok(__vitrina_value) => __vitrina_value,
            ::core::result::Result::Err(__vitrina_err) => {
                return ::core::result::Result::Err(__vitrina_err);
            }
        };
        self.port = __vitrina_value;
        ::core::result::Result::Ok(self)
    }
}
