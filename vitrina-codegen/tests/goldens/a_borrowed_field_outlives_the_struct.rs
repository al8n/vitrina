pub struct S<'a> {
    src: &'a str,
}
#[allow(rustdoc::all)]
impl<'a> S<'a> {
    /// Returns the view of `src`.
    pub fn src(&self) -> ::vitrina::View<'_, &'a str>
    where
        &'a str: ::vitrina::Viewable,
    {
        <&'a str as ::vitrina::Viewable>::view(&self.src)
    }
}
