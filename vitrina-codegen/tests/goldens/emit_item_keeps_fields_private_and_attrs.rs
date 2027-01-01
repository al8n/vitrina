/// A client.
/// With two lines.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct S {
    /// The name.
    #[allow(dead_code)]
    name: String,
    id: u64,
}
#[allow(dead_code)]
#[allow(rustdoc::all)]
impl S {
    /// The name.
    ///
    /// Returns the view of `name`.
    pub fn name(&self) -> ::vitrina::View<'_, String> {
        <String as ::vitrina::Viewable>::view(&self.name)
    }
    /// Returns the view of `id`.
    pub fn id(&self) -> ::vitrina::View<'_, u64> {
        <u64 as ::vitrina::Viewable>::view(&self.id)
    }
}
