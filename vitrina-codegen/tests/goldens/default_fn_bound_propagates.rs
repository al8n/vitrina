pub struct S<T> {
    x: T,
}
#[allow(rustdoc::all)]
impl<T> S<T> {
    /// Returns the default value of `x`.
    fn default_x() -> T
    where
        T: ::core::marker::Sized,
        T: Factory,
    {
        T::make()
    }
    /// Creates a new instance.
    pub fn new() -> Self
    where
        T: ::core::marker::Sized,
        T: Factory,
    {
        Self { x: Self::default_x() }
    }
}
#[automatically_derived]
#[allow(rustdoc::all)]
impl<T> ::core::default::Default for S<T>
where
    T: ::core::marker::Sized,
    T: Factory,
{
    fn default() -> Self {
        Self::new()
    }
}
