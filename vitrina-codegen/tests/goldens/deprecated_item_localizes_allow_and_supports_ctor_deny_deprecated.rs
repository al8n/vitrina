#[deprecated = "old struct"]
pub struct OldStruct {
    count: u8,
}
const _: () = {
    #[allow(deprecated)]
    type __VitrinaItem = OldStruct;
    #[allow(rustdoc::all)]
    impl __VitrinaItem {
        #[inline(always)]
        #[allow(clippy::too_many_arguments)]
        #[deny(deprecated)]
        fn __vitrina_ctor_0_build(__vitrina_f0: u8) -> Self {
            Self {
                #[allow(deprecated)]
                count: __vitrina_f0,
            }
        }
        #[inline(always)]
        #[allow(clippy::too_many_arguments)]
        #[deny(deprecated)]
        fn __vitrina_ctor_0() -> Self {
            Self::__vitrina_ctor_0_build(1 + 2)
        }
        /// Creates a new instance.
        #[deny(deprecated)]
        pub fn new() -> Self {
            Self::__vitrina_ctor_0()
        }
        /// Returns the view of `count`.
        #[deny(deprecated)]
        pub fn count(&self) -> ::vitrina::View<'_, u8> {
            <u8 as ::vitrina::Viewable>::view({
                #[allow(deprecated)]
                let __vitrina_dep = &self.count;
                __vitrina_dep
            })
        }
        /// Sets `count`.
        #[deny(deprecated)]
        pub fn set_count(&mut self, __vitrina_value: u8) -> &mut Self {
            let __vitrina_rhs = __vitrina_value;
            #[allow(deprecated)]
            {
                self.count = __vitrina_rhs;
            }
            self
        }
    }
};
