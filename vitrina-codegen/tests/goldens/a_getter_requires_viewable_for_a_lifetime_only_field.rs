pub struct S<'a> {
    label: Label<'a>,
}
#[allow(rustdoc::all)]
impl<'a> S<'a> {
    /// Returns the view of `label`.
    pub fn label(&self) -> ::vitrina::View<'_, Label<'a>>
    where
        Label<'a>: ::vitrina::Viewable,
    {
        <Label<'a> as ::vitrina::Viewable>::view(&self.label)
    }
}
