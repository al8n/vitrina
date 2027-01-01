pub struct Foo<T: ?Sized> {
    x: T,
}
#[allow(rustdoc::all)]
impl<T: ?Sized> Foo<T> {
    /// Creates a new instance.
    pub fn new(x: T) -> Self
    where
        T: ::core::marker::Sized,
    {
        Self { x }
    }
    /// Returns `x` by value, consuming `self`.
    pub fn into_x(self) -> T
    where
        T: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        self.x
    }
    /// Sets `x`.
    pub fn set_x(&mut self, __vitrina_value: T) -> &mut Self
    where
        T: ::core::marker::Sized,
    {
        self.x = id_param(__vitrina_value);
        self
    }
}
