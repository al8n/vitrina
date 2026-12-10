pub struct S<T> {
    x: T,
}
impl<T> S<T> {
    /// Returns the default value of `x`.
    fn default_x() -> T
    where
        T: Factory,
    {
        T::make()
    }
    /// Creates a new instance.
    pub fn new() -> Self
    where
        T: Factory,
    {
        Self { x: Self::default_x() }
    }
}
#[automatically_derived]
impl<T> ::core::default::Default for S<T>
where
    T: Factory,
{
    fn default() -> Self {
        Self::new()
    }
}
