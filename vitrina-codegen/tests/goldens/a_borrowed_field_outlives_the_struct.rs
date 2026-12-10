pub struct S<'a> {
    src: &'a str,
}
#[allow(single_use_lifetimes, clippy::needless_lifetimes)]
impl<'a> S<'a> {
    /// Returns the view of `src`.
    pub fn src(&self) -> ::vitrina::View<'_, &'a str> {
        <&'a str as ::vitrina::Viewable>::view(&self.src)
    }
}
