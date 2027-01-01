pub struct S {
    id: u32,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns the view of `id`.
    pub fn id(&self) -> ::vitrina::View<'_, u32> {
        <u32 as ::vitrina::Viewable>::view(&self.id)
    }
}
