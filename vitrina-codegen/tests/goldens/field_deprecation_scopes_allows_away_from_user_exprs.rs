pub struct InactiveDep {
    #[cfg_attr(any(), deprecated = "not active")]
    gated: u32,
    plain: u32,
}
#[allow(rustdoc::all)]
impl InactiveDep {
    #[inline(always)]
    fn __vitrina_ctor_0_0() -> u32 {
        1
    }
    #[inline(always)]
    fn __vitrina_ctor_0_1() -> u32 {
        2
    }
    /// Creates a new instance.
    pub fn new() -> Self {
        Self {
            #[cfg_attr(any(), allow(deprecated))]
            gated: Self::__vitrina_ctor_0_0(),
            plain: Self::__vitrina_ctor_0_1(),
        }
    }
    #[inline(always)]
    fn __vitrina_ctor_1_0() -> u32 {
        1
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_1(extra: u32) -> Self {
        Self {
            #[cfg_attr(any(), allow(deprecated))]
            gated: Self::__vitrina_ctor_1_0(),
            plain: extra + 2,
        }
    }
    /// Creates a new instance.
    pub fn with_extra(extra: u32) -> Self {
        Self::__vitrina_ctor_1(extra)
    }
    /// Returns the view of `gated`.
    #[cfg_attr(any(), deprecated = "not active")]
    pub fn gated(&self) -> ::vitrina::View<'_, u32> {
        <u32 as ::vitrina::Viewable>::view({
            #[cfg_attr(any(), allow(deprecated))]
            let __vitrina_dep = &self.gated;
            __vitrina_dep
        })
    }
    /// Returns the view of `plain`.
    pub fn plain(&self) -> ::vitrina::View<'_, u32> {
        <u32 as ::vitrina::Viewable>::view(&self.plain)
    }
}
#[allow(rustdoc::all)]
impl InactiveDep {
    #[inline(always)]
    fn __vitrina_default_0() -> u32 {
        1
    }
}
#[allow(rustdoc::all)]
impl InactiveDep {
    #[inline(always)]
    fn __vitrina_default_1() -> u32 {
        2
    }
}
#[automatically_derived]
#[allow(rustdoc::all)]
impl ::core::default::Default for InactiveDep {
    fn default() -> Self {
        Self {
            #[cfg_attr(any(), allow(deprecated))]
            gated: Self::__vitrina_default_0(),
            plain: Self::__vitrina_default_1(),
        }
    }
}
