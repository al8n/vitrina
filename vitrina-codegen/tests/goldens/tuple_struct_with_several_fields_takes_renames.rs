pub struct S(u32, String);
#[allow(rustdoc::all)]
impl S {
    /// Returns the view of `left`.
    pub fn left(&self) -> ::vitrina::View<'_, u32> {
        <u32 as ::vitrina::Viewable>::view(&self.0)
    }
    /// Returns the view of `right`.
    pub fn right(&self) -> ::vitrina::View<'_, String> {
        <String as ::vitrina::Viewable>::view(&self.1)
    }
}
