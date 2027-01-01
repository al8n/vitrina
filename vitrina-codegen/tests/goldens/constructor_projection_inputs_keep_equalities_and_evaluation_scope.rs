pub struct S<T: Family<Arg<u8> = u8>> {
    family: T,
    len: usize,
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
        $, { Self { family : __vitrina_family, len : { let __vitrina_value :
        __vitrina_call_0!(ty) = __vitrina_call_0!() (__vitrina_len); __vitrina_value }, }
        }, __vitrina_family, __vitrina_len, len, usize,
    );
    #[allow(rustdoc::all)]
    impl<T: Family<Arg<u8> = u8>> S<T> {
        /// Creates a new instance.
        pub fn new(family: T, len: T::Arg<input!()>) -> Self
        where
            T: ::core::marker::Sized,
        {
            __vitrina_run_ctor!(family, len,)
        }
    }
};
