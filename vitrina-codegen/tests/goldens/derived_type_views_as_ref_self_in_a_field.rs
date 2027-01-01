pub struct Holder {
    one: Option<S>,
    many: Vec<S>,
}
#[allow(rustdoc::all)]
impl Holder {
    /// Returns the view of `one`.
    pub const fn one(&self) -> ::vitrina::View<'_, Option<S>> {
        <<Option<
            S,
        > as ::vitrina::ConstViewable>::Viewer>::view(
            &<Option<S> as ::vitrina::ConstViewable>::VIEWER,
            &self.one,
        )
    }
    /// Returns the view of `many`.
    pub const fn many(&self) -> ::vitrina::View<'_, Vec<S>> {
        <<Vec<
            S,
        > as ::vitrina::ConstViewable>::Viewer>::view(
            &<Vec<S> as ::vitrina::ConstViewable>::VIEWER,
            &self.many,
        )
    }
}
