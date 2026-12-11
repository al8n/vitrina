pub struct S<T> {
    a: T,
    b: T,
}
impl<T> S<T> {
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_1() -> T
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
            b: Self::__vitrina_ctor_0_1(),
        }
    }
}
