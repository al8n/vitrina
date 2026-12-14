pub struct OptCoerce {
    #[cfg_attr(any(), deprecated)]
    buf: Option<&'static [u8]>,
}
impl OptCoerce {
    /// Creates a new instance.
    pub fn new(buf: Option<&'static [u8]>) -> Self {
        Self {
            #[cfg_attr(any(), allow(deprecated))]
            buf,
        }
    }
    /// Returns the view of `buf`.
    #[cfg_attr(any(), deprecated)]
    pub fn buf(&self) -> ::vitrina::View<'_, Option<&'static [u8]>> {
        <Option<
            &'static [u8],
        > as ::vitrina::Viewable>::view({
            #[cfg_attr(any(), allow(deprecated))]
            let __vitrina_dep = &self.buf;
            __vitrina_dep
        })
    }
    /// Returns `buf` as an `Option` of a reference.
    #[cfg_attr(any(), deprecated)]
    pub const fn buf_ref(
        &self,
    ) -> ::core::option::Option<&::vitrina::Inner<Option<&'static [u8]>>> {
        ::core::option::Option::as_ref({
            #[cfg_attr(any(), allow(deprecated))]
            let __vitrina_dep = &self.buf;
            __vitrina_dep
        })
    }
    /// Returns `buf` as an `Option` of a mutable reference.
    #[cfg_attr(any(), deprecated)]
    pub const fn buf_ref_mut(
        &mut self,
    ) -> ::core::option::Option<&mut ::vitrina::Inner<Option<&'static [u8]>>> {
        ::core::option::Option::as_mut({
            #[cfg_attr(any(), allow(deprecated))]
            let __vitrina_dep = &mut self.buf;
            __vitrina_dep
        })
    }
    /// Sets `buf`.
    #[cfg_attr(any(), deprecated)]
    pub fn set_buf(&mut self, __vitrina_value: ()) -> &mut Self {
        ::vitrina::__private::__assert_optional::<Option<&'static [u8]>>();
        #[cfg(any())]
        {
            #[allow(deprecated)]
            let __vitrina_some = ::core::option::Option::<Option<&'static [u8]>>::Some;
            if let ::core::option::Option::Some(__vitrina_rhs) = __vitrina_some(
                ::core::option::Option::Some(to_arr(__vitrina_value)),
            ) {
                #[allow(deprecated)]
                {
                    self.buf = __vitrina_rhs;
                }
            }
        }
        #[cfg(not(any()))]
        {
            self.buf = ::core::option::Option::Some(to_arr(__vitrina_value));
        }
        self
    }
    /// Sets `buf`.
    #[cfg_attr(any(), deprecated)]
    pub fn try_set_buf(
        &mut self,
        __vitrina_value: bool,
    ) -> ::core::result::Result<&mut Self, &'static str> {
        ::vitrina::__private::__assert_optional::<Option<&'static [u8]>>();
        #[cfg(any())]
        {
            #[allow(deprecated)]
            let __vitrina_some = ::core::option::Option::<Option<&'static [u8]>>::Some;
            if let ::core::option::Option::Some(__vitrina_rhs) = __vitrina_some(
                ::core::option::Option::Some(try_to_arr(__vitrina_value)?),
            ) {
                #[allow(deprecated)]
                {
                    self.buf = __vitrina_rhs;
                }
            }
        }
        #[cfg(not(any()))]
        {
            self.buf = ::core::option::Option::Some(try_to_arr(__vitrina_value)?);
        }
        ::core::result::Result::Ok(self)
    }
    /// Sets `buf` and returns `self`.
    #[cfg_attr(any(), deprecated)]
    #[must_use]
    pub fn with_buf(mut self, __vitrina_value: ()) -> Self {
        ::vitrina::__private::__assert_optional::<Option<&'static [u8]>>();
        #[cfg(any())]
        {
            #[allow(deprecated)]
            let __vitrina_some = ::core::option::Option::<Option<&'static [u8]>>::Some;
            if let ::core::option::Option::Some(__vitrina_rhs) = __vitrina_some(
                ::core::option::Option::Some(to_arr(__vitrina_value)),
            ) {
                #[allow(deprecated)]
                {
                    self.buf = __vitrina_rhs;
                }
            }
        }
        #[cfg(not(any()))]
        {
            self.buf = ::core::option::Option::Some(to_arr(__vitrina_value));
        }
        self
    }
    /// Sets `buf` and returns `self`.
    #[cfg_attr(any(), deprecated)]
    pub fn try_with_buf(
        mut self,
        __vitrina_value: bool,
    ) -> ::core::result::Result<Self, &'static str> {
        ::vitrina::__private::__assert_optional::<Option<&'static [u8]>>();
        #[cfg(any())]
        {
            #[allow(deprecated)]
            let __vitrina_some = ::core::option::Option::<Option<&'static [u8]>>::Some;
            if let ::core::option::Option::Some(__vitrina_rhs) = __vitrina_some(
                ::core::option::Option::Some(try_to_arr(__vitrina_value)?),
            ) {
                #[allow(deprecated)]
                {
                    self.buf = __vitrina_rhs;
                }
            }
        }
        #[cfg(not(any()))]
        {
            self.buf = ::core::option::Option::Some(try_to_arr(__vitrina_value)?);
        }
        ::core::result::Result::Ok(self)
    }
}
