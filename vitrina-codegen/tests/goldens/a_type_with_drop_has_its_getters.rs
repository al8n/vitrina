pub struct S {
    name: String,
    id: u32,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns the view of `name`.
    pub fn name(&self) -> ::vitrina::View<'_, String> {
        <String as ::vitrina::Viewable>::view(&self.name)
    }
    /// Returns the mutable view of `name`.
    pub fn name_mut(&mut self) -> ::vitrina::ViewMut<'_, String> {
        <String as ::vitrina::ViewableMut>::view_mut(&mut self.name)
    }
    /// Returns the storage of `name`, by reference.
    pub fn name_ref(&self) -> ::vitrina::Ref<'_, String> {
        <String as ::vitrina::Viewable>::view_ref(&self.name)
    }
    /// Returns the storage of `name`, by mutable reference.
    pub fn name_ref_mut(&mut self) -> ::vitrina::RefMut<'_, String> {
        <String as ::vitrina::ViewableMut>::view_ref_mut(&mut self.name)
    }
    /// Returns the view of `id`.
    pub fn id(&self) -> ::vitrina::View<'_, u32> {
        <u32 as ::vitrina::Viewable>::view(&self.id)
    }
    /// Returns the mutable view of `id`.
    pub fn id_mut(&mut self) -> ::vitrina::ViewMut<'_, u32> {
        <u32 as ::vitrina::ViewableMut>::view_mut(&mut self.id)
    }
    /// Returns the storage of `id`, by reference.
    pub fn id_ref(&self) -> ::vitrina::Ref<'_, u32> {
        <u32 as ::vitrina::Viewable>::view_ref(&self.id)
    }
    /// Returns the storage of `id`, by mutable reference.
    pub fn id_ref_mut(&mut self) -> ::vitrina::RefMut<'_, u32> {
        <u32 as ::vitrina::ViewableMut>::view_ref_mut(&mut self.id)
    }
}
