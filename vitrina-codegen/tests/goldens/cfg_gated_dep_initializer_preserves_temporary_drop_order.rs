pub struct BorrowOrder {
    #[cfg(all())]
    #[cfg_attr(any(), deprecated)]
    first: bool,
    free: bool,
}
#[allow(rustdoc::all)]
impl BorrowOrder {
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0_build(
        #[cfg(all())]
        __vitrina_f0: bool,
        __vitrina_f1: bool,
    ) -> Self {
        Self {
            #[cfg(all())]
            #[cfg_attr(all(all(), any()), allow(deprecated))]
            first: __vitrina_f0,
            free: __vitrina_f1,
        }
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0(c: &::core::cell::RefCell<bool>) -> Self {
        Self::__vitrina_ctor_0_build(
            #[cfg(all())]
            (*c.borrow()),
            c.try_borrow_mut().is_ok(),
        )
    }
    /// Creates a new instance.
    pub fn new(c: &::core::cell::RefCell<bool>) -> Self {
        Self::__vitrina_ctor_0(c)
    }
    #[cfg(all())]
    /// Returns the view of `first`.
    #[cfg_attr(any(), deprecated)]
    pub fn first(&self) -> ::vitrina::View<'_, bool> {
        <bool as ::vitrina::Viewable>::view({
            #[cfg_attr(all(all(), any()), allow(deprecated))]
            let __vitrina_dep = &self.first;
            __vitrina_dep
        })
    }
    /// Returns the view of `free`.
    pub fn free(&self) -> ::vitrina::View<'_, bool> {
        <bool as ::vitrina::Viewable>::view(&self.free)
    }
}
