pub struct S {
    size: u32,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns the view of `size`.
    #[inline]
    pub(crate) fn size_bytes(&self) -> ::vitrina::View<'_, u32>
    where
        u32: ::core::marker::Copy,
    {
        <u32 as ::vitrina::Viewable>::view(&self.size)
    }
    /// Returns the view of `size`.
    pub fn size_again(&self) -> ::vitrina::View<'_, u32> {
        <u32 as ::vitrina::Viewable>::view(&self.size)
    }
}
