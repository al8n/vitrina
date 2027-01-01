pub struct S {
    #[r#deprecated = "use `current`"]
    old: u32,
    current: u32,
    #[r#cfg(any())]
    gone: u32,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns the view of `old`.
    #[r#deprecated = "use `current`"]
    pub fn old(&self) -> ::vitrina::View<'_, u32> {
        <u32 as ::vitrina::Viewable>::view({
            #[allow(deprecated)]
            let __vitrina_dep = &self.old;
            __vitrina_dep
        })
    }
    /// Returns the view of `current`.
    pub fn current(&self) -> ::vitrina::View<'_, u32> {
        <u32 as ::vitrina::Viewable>::view(&self.current)
    }
    #[cfg(any())]
    /// Returns the view of `gone`.
    pub fn gone(&self) -> ::vitrina::View<'_, u32> {
        <u32 as ::vitrina::Viewable>::view(&self.gone)
    }
}
