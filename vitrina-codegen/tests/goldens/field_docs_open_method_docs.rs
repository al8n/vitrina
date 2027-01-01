pub struct S {
    /// The name.
    ///
    /// Longer text.
    #[allow(dead_code)]
    name: String,
    /// Field doc.
    custom: u8,
}
#[allow(rustdoc::all)]
impl S {
    /// The name.
    ///
    /// Longer text.
    ///
    /// Returns the view of `name`.
    pub fn name(&self) -> ::vitrina::View<'_, String> {
        <String as ::vitrina::Viewable>::view(&self.name)
    }
    /// Field doc.
    ///
    /// Custom text.
    /// Second line.
    pub fn custom(&self) -> ::vitrina::View<'_, u8> {
        <u8 as ::vitrina::Viewable>::view(&self.custom)
    }
}
