pub struct S {
    r#type: u8,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns the view of `type`.
    pub fn type_(&self) -> ::vitrina::View<'_, u8> {
        <u8 as ::vitrina::Viewable>::view(&self.r#type)
    }
    /// Returns the mutable view of `type`.
    pub fn type_mut(&mut self) -> ::vitrina::ViewMut<'_, u8> {
        <u8 as ::vitrina::ViewableMut>::view_mut(&mut self.r#type)
    }
    /// Returns `type` by value, consuming `self`.
    pub fn into_type(self) -> u8 {
        self.r#type
    }
}
