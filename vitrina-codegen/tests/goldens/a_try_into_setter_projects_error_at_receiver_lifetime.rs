pub struct S<'a> {
    tag: &'a str,
    port: u16,
}
#[allow(single_use_lifetimes, clippy::needless_lifetimes)]
impl<'a> S<'a> {
    /// Sets `port`.
    pub fn set_port<'__vitrina, __VitrinaV: ::core::convert::TryInto<u16>>(
        &'__vitrina mut self,
        __vitrina_value: __VitrinaV,
    ) -> ::core::result::Result<&'__vitrina mut Self, <Self as Errs<'__vitrina>>::E>
    where
        <Self as Errs<
            '__vitrina,
        >>::E: ::core::convert::From<
            <__VitrinaV as ::core::convert::TryInto<u16>>::Error,
        >,
    {
        let __vitrina_value = <__VitrinaV as ::core::convert::TryInto<
            u16,
        >>::try_into(__vitrina_value)?;
        self.port = __vitrina_value;
        ::core::result::Result::Ok(self)
    }
}
