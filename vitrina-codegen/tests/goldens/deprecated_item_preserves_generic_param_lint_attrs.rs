#[cfg_attr(any(), deprecated)]
pub struct Wrap<#[allow(non_camel_case_types)] t, #[expect(non_camel_case_types)] u> {
    data: t,
    extra: u,
}
const _: () = {
    #[cfg_attr(any(), allow(deprecated))]
    type __VitrinaItem<
        #[allow(non_camel_case_types)]
        t,
        #[allow(non_camel_case_types)]
        u,
    > = Wrap<t, u>;
    #[allow(rustdoc::all)]
    impl<
        #[allow(non_camel_case_types)]
        t,
        #[allow(non_camel_case_types)]
        u,
    > __VitrinaItem<t, u> {
        /// Creates a new instance.
        pub fn new(data: t, extra: u) -> Self
        where
            t: ::core::marker::Sized,
            u: ::core::marker::Sized,
        {
            Self {
                #[cfg_attr(any(), allow(deprecated))]
                data,
                #[cfg_attr(any(), allow(deprecated))]
                extra,
            }
        }
        /// Returns a reference to `data`.
        pub fn data(&self) -> &t {
            {
                #[cfg_attr(any(), allow(deprecated))]
                let __vitrina_dep = &self.data;
                __vitrina_dep
            }
        }
        /// Returns a reference to `extra`.
        pub fn extra(&self) -> &u {
            {
                #[cfg_attr(any(), allow(deprecated))]
                let __vitrina_dep = &self.extra;
                __vitrina_dep
            }
        }
    }
};
