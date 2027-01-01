pub struct S<T: Map> {
    count: u8,
    #[cfg(all())]
    #[deprecated = "old"]
    on: u8,
    #[cfg(any())]
    #[deprecated = "gone"]
    off: u8,
    marker: ::core::marker::PhantomData<T>,
}
#[allow(rustdoc::all)]
impl<T: Map> S<T> {
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0_build(
        __vitrina_f0: u8,
        #[cfg(all())]
        __vitrina_f1: u8,
        #[cfg(any())]
        __vitrina_f2: u8,
        __vitrina_f3: ::core::marker::PhantomData<T>,
    ) -> Self {
        Self {
            count: __vitrina_f0,
            #[cfg(all())]
            #[cfg_attr(all(), allow(deprecated))]
            on: __vitrina_f1,
            #[cfg(any())]
            #[cfg_attr(any(), allow(deprecated))]
            off: __vitrina_f2,
            marker: __vitrina_f3,
        }
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0() -> Self {
        Self::__vitrina_ctor_0_build(
            0,
            #[cfg(all())]
            (1 + 2),
            #[cfg(any())]
            (3 + 4),
            ::core::marker::PhantomData,
        )
    }
    /// Creates a new instance.
    pub fn new() -> Self {
        Self::__vitrina_ctor_0()
    }
    #[inline(always)]
    fn __vitrina_ctor_1_0(__vitrina_value: T::Arg<Pair<'_, '_>>) -> u8 {
        to_count(__vitrina_value)
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_1_build(
        __vitrina_f0: u8,
        #[cfg(all())]
        __vitrina_f1: u8,
        #[cfg(any())]
        __vitrina_f2: u8,
        __vitrina_f3: ::core::marker::PhantomData<T>,
    ) -> Self {
        Self {
            count: __vitrina_f0,
            #[cfg(all())]
            #[cfg_attr(all(), allow(deprecated))]
            on: __vitrina_f1,
            #[cfg(any())]
            #[cfg_attr(any(), allow(deprecated))]
            off: __vitrina_f2,
            marker: __vitrina_f3,
        }
    }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_1(__vitrina_count: T::Arg<Pair<'_, '_>>) -> Self {
        Self::__vitrina_ctor_1_build(
            Self::__vitrina_ctor_1_0(__vitrina_count),
            #[cfg(all())]
            (1 + 2),
            #[cfg(any())]
            (3 + 4),
            ::core::marker::PhantomData,
        )
    }
    /// Creates a new instance.
    pub fn from_pair(count: T::Arg<Pair<'_, '_>>) -> Self {
        Self::__vitrina_ctor_1(count)
    }
    /// Sets `count`.
    pub fn set_count(&mut self, __vitrina_value: T::Arg<Pair<'_, '_>>) -> &mut Self {
        self.count = to_count(__vitrina_value);
        self
    }
}
