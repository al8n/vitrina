pub struct Trip {
    length: Meters,
    reach: Option<Meters>,
}
#[allow(rustdoc::all)]
impl Trip {
    /// Returns the view of `length`.
    pub const fn length(&self) -> ::vitrina::View<'_, Meters> {
        <<Meters as ::vitrina::ConstViewable>::Viewer>::view(
            &<Meters as ::vitrina::ConstViewable>::VIEWER,
            &self.length,
        )
    }
    /// Returns the view of `reach`.
    pub const fn reach(&self) -> ::vitrina::View<'_, Option<Meters>> {
        <<Option<
            Meters,
        > as ::vitrina::ConstViewable>::Viewer>::view(
            &<Option<Meters> as ::vitrina::ConstViewable>::VIEWER,
            &self.reach,
        )
    }
}
