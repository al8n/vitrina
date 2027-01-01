pub struct S<T: ?Sized> {
    value: T,
}
#[allow(rustdoc::all)]
impl<T: ?Sized> S<T> {
    /// Creates a new instance.
    pub fn new(value: T) -> Self
    where
        T: ::core::marker::Sized,
    {
        Self { value }
    }
}
