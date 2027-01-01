pub struct S(Vec<u8>);
#[allow(rustdoc::all)]
impl S {
    /// Returns the view of `inner`.
    pub fn inner(&self) -> ::vitrina::View<'_, Vec<u8>> {
        <Vec<u8> as ::vitrina::Viewable>::view(&self.0)
    }
    /// Returns the mutable view of `inner`.
    pub fn inner_mut(&mut self) -> ::vitrina::ViewMut<'_, Vec<u8>> {
        <Vec<u8> as ::vitrina::ViewableMut>::view_mut(&mut self.0)
    }
    /// Returns the storage of `inner`, by reference.
    pub fn inner_ref(&self) -> ::vitrina::Ref<'_, Vec<u8>> {
        <Vec<u8> as ::vitrina::Viewable>::view_ref(&self.0)
    }
    /// Returns the storage of `inner`, by mutable reference.
    pub fn inner_ref_mut(&mut self) -> ::vitrina::RefMut<'_, Vec<u8>> {
        <Vec<u8> as ::vitrina::ViewableMut>::view_ref_mut(&mut self.0)
    }
    /// Returns `inner` by value, consuming `self`.
    pub fn into_inner(self) -> Vec<u8> {
        self.0
    }
}
