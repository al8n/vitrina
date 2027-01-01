pub struct S<T: ?Sized> {
    id: u8,
    body: T,
}
#[allow(rustdoc::all)]
impl<T: ?Sized> S<T> {
    /// Returns the view of `id`.
    pub fn id(&self) -> ::vitrina::View<'_, u8> {
        <u8 as ::vitrina::Viewable>::view(&self.id)
    }
    /// Returns `id` by value, consuming `self`.
    pub fn into_id(self) -> u8
    where
        Self: ::core::marker::Sized,
    {
        self.id
    }
    /// Sets `id` and returns `self`.
    #[must_use]
    pub fn with_id(mut self, __vitrina_value: u8) -> Self
    where
        Self: ::core::marker::Sized,
    {
        self.id = __vitrina_value;
        self
    }
}
