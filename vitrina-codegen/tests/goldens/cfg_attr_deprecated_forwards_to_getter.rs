pub struct S {
    #[cfg_attr(all(), allow(dead_code), deprecated = "use `fresh`")]
    legacy: u32,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns the view of `legacy`.
    #[cfg_attr(all(), deprecated = "use `fresh`")]
    pub fn legacy(&self) -> ::vitrina::View<'_, u32> {
        <u32 as ::vitrina::Viewable>::view({
            #[cfg_attr(all(), allow(deprecated))]
            let __vitrina_dep = &self.legacy;
            __vitrina_dep
        })
    }
}
