pub struct S<T> {
    item: T,
    count: usize,
}
impl<T> S<T> {
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_1() -> usize {
        1
    }
    /// Creates a new instance.
    pub fn new(item: T) -> Self {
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
        T: ::core::default::Default,
        T: ::core::clone::Clone,
    {
        1
    }
}
#[automatically_derived]
impl<T> ::core::default::Default for S<T>
where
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
