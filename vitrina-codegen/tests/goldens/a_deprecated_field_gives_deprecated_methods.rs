pub struct S {
    #[deprecated = "use `current`"]
    old: u32,
    current: u32,
}
impl S {
    /// Returns the view of `old`.
    #[deprecated = "use `current`"]
    pub fn old(&self) -> ::vitrina::View<'_, u32> {
        <u32 as ::vitrina::Viewable>::view({
            #[allow(deprecated)]
            &self.old
        })
    }
    /// Returns the mutable view of `old`.
    #[deprecated = "use `current`"]
    pub fn old_mut(&mut self) -> ::vitrina::ViewMut<'_, u32> {
        <u32 as ::vitrina::ViewableMut>::view_mut({
            #[allow(deprecated)]
            &mut self.old
        })
    }
    /// Returns the view of `current`.
    pub fn current(&self) -> ::vitrina::View<'_, u32> {
        <u32 as ::vitrina::Viewable>::view(&self.current)
    }
    /// Returns the mutable view of `current`.
    pub fn current_mut(&mut self) -> ::vitrina::ViewMut<'_, u32> {
        <u32 as ::vitrina::ViewableMut>::view_mut(&mut self.current)
    }
}
