pub struct S<T> {
    item: T,
    count: usize,
}
impl<T> S<T> {
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_1() -> usize
    where
        T: ::core::marker::Sized,
    {
        1
    }
    /// Creates a new instance.
    pub fn new(item: T) -> Self
    where
        T: ::core::marker::Sized,
    {
        Self {
            item,
            count: Self::__vitrina_ctor_0_1(),
        }
    }
}
impl<T> S<T> {
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_default_1() -> usize
    where
        T: ::core::marker::Sized,
        T: ::core::default::Default,
        T: ::core::clone::Clone,
    {
        1
    }
}
#[automatically_derived]
impl<T> ::core::default::Default for S<T>
where
    T: ::core::marker::Sized,
    T: ::core::default::Default,
    T: ::core::clone::Clone,
{
    fn default() -> Self {
        Self {
            item: ::core::default::Default::default(),
            count: Self::__vitrina_default_1(),
        }
    }
}
