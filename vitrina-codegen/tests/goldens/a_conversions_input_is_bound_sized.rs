pub struct S<T: ?Sized> {
    payload: Box<T>,
}
#[allow(rustdoc::all)]
impl<T: ?Sized> S<T> {
    #[inline(always)]
    fn __vitrina_ctor_0_0(__vitrina_value: T) -> Box<T>
    where
        T: ::core::marker::Sized,
    {
        box_value(__vitrina_value)
    }
    /// Creates a new instance.
    pub fn new(payload: T) -> Self
    where
        T: ::core::marker::Sized,
    {
        Self {
            payload: Self::__vitrina_ctor_0_0(payload),
        }
    }
    /// Sets `payload`.
    pub fn set_payload(&mut self, __vitrina_value: T) -> &mut Self
    where
        T: ::core::marker::Sized,
    {
        self.payload = box_value(__vitrina_value);
        self
    }
}
