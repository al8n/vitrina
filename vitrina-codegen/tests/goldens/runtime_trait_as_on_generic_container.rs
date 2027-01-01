pub struct S<T> {
    items: Vec<T>,
    bound_items: Vec<T>,
}
#[allow(rustdoc::all)]
impl<T> S<T> {
    /// Returns the view of `items`.
    pub fn items(&self) -> &[T] {
        <Vec<T> as ::vitrina::Viewable>::view(&self.items)
    }
    /// Returns the mutable view of `items`.
    pub fn items_mut(&mut self) -> &mut [T] {
        <Vec<T> as ::vitrina::ViewableMut>::view_mut(&mut self.items)
    }
    /// Returns the view of `bound_items`.
    pub fn bound_items(&self) -> &[T]
    where
        T: ::core::clone::Clone,
    {
        <Vec<T> as ::vitrina::Viewable>::view(&self.bound_items)
    }
}
