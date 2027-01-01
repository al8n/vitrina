pub struct S<'a> {
    label: &'a str,
    flag: bool,
}
#[allow(rustdoc::all)]
impl<'a> S<'a> {
    #[inline(always)]
    fn __vitrina_ctor_0_1(
        __vitrina_value: u8,
        _: ::core::marker::PhantomData<*const &'a str>,
    ) -> ::core::result::Result<bool, &'a str> {
        let __vitrina_value: bool = parse_flag(__vitrina_value)?;
        ::core::result::Result::Ok(__vitrina_value)
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_new(label: &'a str, flag: u8) -> ::core::result::Result<Self, &str> {
        ::core::result::Result::Ok(Self {
            label,
            flag: Self::__vitrina_ctor_0_1(flag, ::core::marker::PhantomData)?,
        })
    }
}
