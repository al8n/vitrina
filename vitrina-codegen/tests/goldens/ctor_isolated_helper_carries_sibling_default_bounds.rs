pub struct S<T> {
    a: T,
    b: T,
}
#[allow(rustdoc::all)]
impl<T> S<T> {
    #[inline(always)]
    fn __vitrina_ctor_0_1(_: ::core::marker::PhantomData<*const fn() -> T>) -> T
    where
        T: ::core::marker::Sized,
        T: ::core::default::Default,
    {
        make()
    }
    /// Creates a new instance.
    pub fn new(make: fn() -> T) -> Self
    where
        T: ::core::marker::Sized,
        T: ::core::default::Default,
    {
        Self {
            a: ::core::default::Default::default(),
            b: Self::__vitrina_ctor_0_1(::core::marker::PhantomData),
        }
    }
}
