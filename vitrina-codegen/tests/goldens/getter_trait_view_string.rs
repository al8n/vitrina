pub struct S {
    name: String,
    tags: Vec<u8>,
    id: u64,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns the view of `name`.
    pub fn name(&self) -> ::vitrina::View<'_, String> {
        <String as ::vitrina::Viewable>::view(&self.name)
    }
    /// Returns the view of `tags`.
    pub fn tags(&self) -> ::vitrina::View<'_, Vec<u8>> {
        <Vec<u8> as ::vitrina::Viewable>::view(&self.tags)
    }
    /// Returns the view of `id`.
    pub fn id(&self) -> ::vitrina::View<'_, u64> {
        <u64 as ::vitrina::Viewable>::view(&self.id)
    }
}
