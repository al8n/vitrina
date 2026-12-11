pub struct S {
    at: &'static ::core::panic::Location<'static>,
    n: u8,
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    #[allow(clippy::too_many_arguments)]
    #[track_caller]
    #[cfg_attr(all(), allow(deprecated))]
    fn __vitrina_ctor_0() -> Self {
        Self {
            at: ::core::panic::Location::caller(),
            n: old_seven(),
        }
    }
    /// Creates a new instance.
    #[track_caller]
    #[cfg_attr(all(), allow(deprecated))]
    pub fn new() -> Self {
        Self::__vitrina_ctor_0()
    }
}
