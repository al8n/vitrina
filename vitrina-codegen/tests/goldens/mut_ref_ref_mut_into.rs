pub struct S {
    name: String,
    tags: Vec<u8>,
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
    /// Returns `name` by value, consuming `self`.
    pub fn into_name(self) -> String {
        self.name
    }
    /// Returns the view of `tags`.
    pub fn tags(&self) -> ::vitrina::View<'_, Vec<u8>> {
        <Vec<u8> as ::vitrina::Viewable>::view(&self.tags)
    }
    /// Returns the mutable view of `tags`.
    pub fn tags_mut(&mut self) -> ::vitrina::ViewMut<'_, Vec<u8>> {
        <Vec<u8> as ::vitrina::ViewableMut>::view_mut(&mut self.tags)
    }
    /// Returns the storage of `tags`, by reference.
    pub fn tags_ref(&self) -> ::vitrina::Ref<'_, Vec<u8>> {
        <Vec<u8> as ::vitrina::Viewable>::view_ref(&self.tags)
    }
    /// Returns the storage of `tags`, by mutable reference.
    pub fn tags_ref_mut(&mut self) -> ::vitrina::RefMut<'_, Vec<u8>> {
        <Vec<u8> as ::vitrina::ViewableMut>::view_ref_mut(&mut self.tags)
    }
    /// Returns `tags` by value, consuming `self`.
    pub fn into_tags(self) -> Vec<u8> {
        self.tags
    }
}
