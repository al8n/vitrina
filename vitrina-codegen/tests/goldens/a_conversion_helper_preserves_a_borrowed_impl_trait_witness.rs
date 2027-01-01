pub struct S {
    n: u8,
}
#[allow(rustdoc::all)]
impl S {
    #[inline(always)]
    fn __vitrina_ctor_1_0(
        __vitrina_value: String,
        _: ::core::marker::PhantomData<*const &impl ::core::fmt::Debug>,
    ) -> ::core::result::Result<u8, &str> {
        let __vitrina_value: u8 = parse_str(__vitrina_value)?;
        ::core::result::Result::Ok(__vitrina_value)
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_ref(
        n: String,
        _ctx: &impl ::core::fmt::Debug,
    ) -> ::core::result::Result<Self, &str> {
        let __vitrina_witness_1 = ::vitrina::__private::witness(&_ctx);
        let _ = __vitrina_witness_1;
        ::core::result::Result::Ok(Self {
            n: Self::__vitrina_ctor_1_0(n, __vitrina_witness_1)?,
        })
    }
    #[inline(always)]
    fn __vitrina_ctor_2_0(
        __vitrina_value: String,
        _: ::core::marker::PhantomData<*const (&str, impl ::core::marker::Copy)>,
    ) -> ::core::result::Result<u8, &str> {
        let __vitrina_value: u8 = parse_str(__vitrina_value)?;
        ::core::result::Result::Ok(__vitrina_value)
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_tup(
        n: String,
        _ctx: (&str, impl ::core::marker::Copy),
    ) -> ::core::result::Result<Self, &str> {
        let __vitrina_witness_1 = ::vitrina::__private::witness(&_ctx);
        let _ = __vitrina_witness_1;
        ::core::result::Result::Ok(Self {
            n: Self::__vitrina_ctor_2_0(n, __vitrina_witness_1)?,
        })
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
        $, { ::core::result::Result::Ok(Self { n : { let __vitrina_value :
        __vitrina_call_0!(ty) = __vitrina_call_0!() (__vitrina_n) ?; __vitrina_value },
        }) }, __vitrina_n, _ctx, parse_str, u8,
    );
    #[allow(rustdoc::all)]
    impl S {
        /// Creates a new instance, returning an error if a conversion fails.
        pub fn try_new(
            n: String,
            _ctx: Ctx<impl ::core::marker::Copy>,
        ) -> ::core::result::Result<Self, &str> {
            __vitrina_run_ctor!(n, _ctx,)
        }
    }
};
