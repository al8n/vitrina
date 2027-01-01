pub struct S<T: Source, const N: usize = 2> {
    len: usize,
    marker: ::core::marker::PhantomData<T>,
}
#[allow(rustdoc::all)]
impl<T: Source, const N: usize> S<T, { N }> {
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0(extra: <T as Source>::Arg) -> Self
    where
        <T as Source>::Arg: ::core::marker::Sized,
    {
        Self {
            len: T::len(&extra),
            marker: ::core::marker::PhantomData,
        }
    }
    /// Creates a new instance.
    pub fn from_extra(extra: <T as Source>::Arg) -> Self
    where
        <T as Source>::Arg: ::core::marker::Sized,
    {
        Self::__vitrina_ctor_0(extra)
    }
    #[inline(always)]
    fn __vitrina_ctor_1_0(__vitrina_value: <T as Source>::Arg) -> usize
    where
        <T as Source>::Arg: ::core::marker::Sized,
    {
        T::into_len(__vitrina_value)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_1(__vitrina_len: <T as Source>::Arg) -> Self
    where
        <T as Source>::Arg: ::core::marker::Sized,
    {
        Self {
            len: Self::__vitrina_ctor_1_0(__vitrina_len),
            marker: ::core::marker::PhantomData,
        }
    }
    /// Creates a new instance.
    pub fn from_conv(len: <T as Source>::Arg) -> Self
    where
        <T as Source>::Arg: ::core::marker::Sized,
    {
        Self::__vitrina_ctor_1(len)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_2(extra: <T as Super>::SuperArg) -> Self
    where
        <T as Super>::SuperArg: ::core::marker::Sized,
    {
        Self {
            len: T::super_len(&extra),
            marker: ::core::marker::PhantomData,
        }
    }
    /// Creates a new instance.
    pub fn from_super(extra: <T as Super>::SuperArg) -> Self
    where
        <T as Super>::SuperArg: ::core::marker::Sized,
    {
        Self::__vitrina_ctor_2(extra)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_3(extra: T::Prim<::core::primitive::r#u8>) -> Self
    where
        T::Prim<::core::primitive::r#u8>: ::core::marker::Sized,
    {
        Self {
            len: T::prim_len(&extra),
            marker: ::core::marker::PhantomData,
        }
    }
    /// Creates a new instance.
    pub fn from_prim(extra: T::Prim<::core::primitive::r#u8>) -> Self
    where
        T::Prim<::core::primitive::r#u8>: ::core::marker::Sized,
    {
        Self::__vitrina_ctor_3(extra)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_4(extra: T::Chunk<N>) -> Self
    where
        T::Chunk<N>: ::core::marker::Sized,
    {
        Self {
            len: T::chunk_len(&extra),
            marker: ::core::marker::PhantomData,
        }
    }
    /// Creates a new instance.
    pub fn from_chunk(extra: T::Chunk<N>) -> Self
    where
        T::Chunk<N>: ::core::marker::Sized,
    {
        Self::__vitrina_ctor_4(extra)
    }
    #[inline(always)]
    fn __vitrina_ctor_5_0(
        __vitrina_value: <T as Super>::SuperArg,
        _: ::core::marker::PhantomData<*const &()>,
    ) -> ::core::result::Result<usize, &'_ ()>
    where
        <T as Super>::SuperArg: ::core::marker::Sized,
    {
        let __vitrina_value: usize = T::try_super_len(__vitrina_value)?;
        ::core::result::Result::Ok(__vitrina_value)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_5(
        __vitrina_len: <T as Super>::SuperArg,
        source: &(),
    ) -> ::core::result::Result<Self, &'_ ()>
    where
        <T as Super>::SuperArg: ::core::marker::Sized,
    {
        ::core::result::Result::Ok(Self {
            len: Self::__vitrina_ctor_5_0(__vitrina_len, ::core::marker::PhantomData)?,
            marker: {
                let _ = source;
                ::core::marker::PhantomData
            },
        })
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_from_super(
        len: <T as Super>::SuperArg,
        source: &(),
    ) -> ::core::result::Result<Self, &'_ ()>
    where
        <T as Super>::SuperArg: ::core::marker::Sized,
    {
        Self::__vitrina_ctor_5(len, source)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_7(extra: T::Prim<u8>) -> Self
    where
        T::Prim<u8>: ::core::marker::Sized,
    {
        Self {
            len: T::prim_len(&extra),
            marker: ::core::marker::PhantomData,
        }
    }
    /// Creates a new instance.
    pub fn from_u8(extra: T::Prim<u8>) -> Self
    where
        T::Prim<u8>: ::core::marker::Sized,
    {
        Self::__vitrina_ctor_7(extra)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_8(extra: T::Prim<Input>) -> Self
    where
        T::Prim<Input>: ::core::marker::Sized,
    {
        Self {
            len: T::nominal_len(&extra),
            marker: ::core::marker::PhantomData,
        }
    }
    /// Creates a new instance.
    pub fn from_nominal(extra: T::Prim<Input>) -> Self
    where
        T::Prim<Input>: ::core::marker::Sized,
    {
        Self::__vitrina_ctor_8(extra)
    }
    /// Sets `len`.
    pub fn set_len(&mut self, __vitrina_value: <T as Source>::Arg) -> &mut Self
    where
        <T as Source>::Arg: ::core::marker::Sized,
    {
        self.len = T::into_len(__vitrina_value);
        self
    }
}
const _: () = {
    macro_rules! __vitrina_define_ctor {
        ($d:tt, $body:expr, $__vitrina_binding_0:ident,) => {
            macro_rules! __vitrina_run_ctor { ($d __vitrina_arg_0 : expr,) => { { let
            $__vitrina_binding_0 = $d __vitrina_arg_0; $body } }; }
        };
    }
    __vitrina_define_ctor!(
        $, { Self { len : T::sized_len(& extra), marker : ::core::marker::PhantomData, }
        }, extra,
    );
    #[allow(rustdoc::all)]
    impl<T: Source, const N: usize> S<T, { N }> {
        /// Creates a new instance.
        pub fn from_opaque(extra: T::SizedArg<impl Copy>) -> Self {
            __vitrina_run_ctor!(extra,)
        }
    }
};
