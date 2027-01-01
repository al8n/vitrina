pub struct S {
    port: u16,
}
#[allow(rustdoc::all)]
impl S {
    /// Sets `port`.
    pub fn set_port<'__vitrina, __VitrinaV: ::core::convert::TryInto<u16>>(
        &'__vitrina mut self,
        __vitrina_value: __VitrinaV,
    ) -> ::core::result::Result<&'__vitrina mut Self, Failure<'__vitrina>>
    where
        Failure<
            '__vitrina,
        >: ::core::convert::From<<__VitrinaV as ::core::convert::TryInto<u16>>::Error>,
    {
        let __vitrina_value = <__VitrinaV as ::core::convert::TryInto<
            u16,
        >>::try_into(__vitrina_value)?;
        self.port = __vitrina_value;
        ::core::result::Result::Ok(self)
    }
}
