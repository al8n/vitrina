pub struct S<T: Codec> {
    witness_1: usize,
    fixed: ::core::marker::PhantomData<T>,
}
#[allow(rustdoc::all)]
impl<T: Codec> S<T> {
    #[inline(always)]
    const fn __vitrina_ctor_0_0(
        __vitrina_value: impl ::core::marker::Copy,
        _: ::core::marker::PhantomData<*const &impl ::core::marker::Copy>,
        _: ::core::marker::PhantomData<*const u8>,
    ) -> ::core::result::Result<usize, &str> {
        let __vitrina_value = match size_of_copy(__vitrina_value) {
            ::core::result::Result::Ok(__vitrina_value) => __vitrina_value,
            ::core::result::Result::Err(__vitrina_err) => {
                return ::core::result::Result::Err(__vitrina_err);
            }
        };
        ::core::result::Result::Ok(__vitrina_value)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    const fn __vitrina_ctor_0(
        __vitrina_witness_1: impl ::core::marker::Copy,
        _src: &impl ::core::marker::Copy,
        _marker: u8,
    ) -> ::core::result::Result<Self, &str> {
        let __vitrina_witness_1_ = ::vitrina::__private::witness(&_src);
        let _ = __vitrina_witness_1_;
        ::core::result::Result::Ok(Self {
            witness_1: match Self::__vitrina_ctor_0_0(
                __vitrina_witness_1,
                __vitrina_witness_1_,
                ::core::marker::PhantomData,
            ) {
                ::core::result::Result::Ok(__vitrina_value) => __vitrina_value,
                ::core::result::Result::Err(__vitrina_err) => {
                    return ::core::result::Result::Err(__vitrina_err);
                }
            },
            fixed: ::core::marker::PhantomData,
        })
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub const fn try_new(
        witness_1: impl ::core::marker::Copy,
        _src: &impl ::core::marker::Copy,
        _marker: u8,
    ) -> ::core::result::Result<Self, &str> {
        Self::__vitrina_ctor_0(witness_1, _src, _marker)
    }
    #[inline(always)]
    fn __vitrina_ctor_2_0(__vitrina_value: T::Arg<Input<'_>>) -> usize {
        T::arg_len(__vitrina_value)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_2(__vitrina_witness_1: T::Arg<Input<'_>>) -> Self {
        Self {
            witness_1: Self::__vitrina_ctor_2_0(__vitrina_witness_1),
            fixed: ::core::marker::PhantomData,
        }
    }
    /// Creates a new instance.
    pub fn from_proj(witness_1: T::Arg<Input<'_>>) -> Self {
        Self::__vitrina_ctor_2(witness_1)
    }
}
const _: () = {
    macro_rules! __vitrina_define_ctor {
        (
            $d:tt, $body:expr, $__vitrina_binding_0:ident, $__vitrina_binding_1:ident,
            $__vitrina_expr_0:expr, $__vitrina_ty_0:ty,
        ) => {
            macro_rules! __vitrina_call_0 { () => { $__vitrina_expr_0 }; (ty) => {
            $__vitrina_ty_0 }; } macro_rules! __vitrina_run_ctor { ($d __vitrina_arg_0 :
            expr, $d __vitrina_arg_1 : expr,) => { { let $__vitrina_binding_0 = $d
            __vitrina_arg_0; let $__vitrina_binding_1 = $d __vitrina_arg_1; $body } }; }
        };
    }
    __vitrina_define_ctor!(
        $, { ::core::result::Result::Ok(Self { witness_1 : { let __vitrina_value :
        __vitrina_call_0!(ty) = __vitrina_call_0!() (__vitrina_witness_1) ?;
        __vitrina_value }, fixed : ::core::marker::PhantomData, }) },
        __vitrina_witness_1, _src, check_usize, usize,
    );
    #[allow(rustdoc::all)]
    impl<T: Codec> S<T> {
        /// Creates a new instance, returning an error if a conversion fails.
        pub fn try_macro(
            witness_1: usize,
            _src: input!(),
        ) -> ::core::result::Result<Self, &str> {
            __vitrina_run_ctor!(witness_1, _src,)
        }
    }
};
