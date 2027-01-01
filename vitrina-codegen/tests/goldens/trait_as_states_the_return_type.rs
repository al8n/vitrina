pub struct S {
    name: String,
    tags: Vec<u8>,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns the view of `name`.
    pub fn name(&self) -> &str {
        <String as ::vitrina::Viewable>::view(&self.name)
    }
    /// Returns the mutable view of `name`.
    pub fn name_mut(&mut self) -> &mut str {
        <String as ::vitrina::ViewableMut>::view_mut(&mut self.name)
    }
    /// Returns the view of `tags`.
    pub const fn tags(&self) -> &[u8] {
        <<Vec<
            u8,
        > as ::vitrina::ConstViewable>::Viewer>::view(
            &<Vec<u8> as ::vitrina::ConstViewable>::VIEWER,
            &self.tags,
        )
    }
}
