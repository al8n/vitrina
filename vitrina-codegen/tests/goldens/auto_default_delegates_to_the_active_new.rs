pub struct S {
    x: u8,
}
#[allow(rustdoc::all)]
impl S {
    #[cfg(all())]
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0() -> Self {
        Self { x: 7 }
    }
    /// Creates a new instance.
    #[cfg(all())]
    pub fn new() -> Self {
        Self::__vitrina_ctor_0()
    }
    #[cfg(not(all()))]
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_1() -> Self {
        Self { x: 7 }
    }
    /// Creates a new instance.
    #[cfg(not(all()))]
    pub fn new() -> Self {
        Self::__vitrina_ctor_1()
    }
}
#[cfg(all())]
#[automatically_derived]
#[allow(rustdoc::all)]
impl ::core::default::Default for S {
    fn default() -> Self {
        Self::new()
    }
}
#[cfg(not(all()))]
#[automatically_derived]
#[allow(rustdoc::all)]
impl ::core::default::Default for S {
    fn default() -> Self {
        Self::new()
    }
}
#[cfg(not(any(all(), not(all()))))]
::core::compile_error!(
    "automatic `default` requires a declared field default when no zero-argument `new` is active. Declare one or use `default(fields)`"
);
