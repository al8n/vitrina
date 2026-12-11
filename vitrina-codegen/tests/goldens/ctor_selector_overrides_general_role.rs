pub struct S {
    label: String,
    timeout: Option<u64>,
}
impl S {
    #[inline(always)]
    #[allow(dead_code)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_0(__vitrina_timeout: Option<u64>) -> Self {
        Self {
            label: String::from("default"),
            timeout: __vitrina_timeout,
        }
    }
    /// Creates a new instance.
    pub fn new(timeout: Option<u64>) -> Self {
        Self::__vitrina_ctor_0(timeout)
    }
    /// Creates a new instance.
    pub fn from_parts(
        label: impl ::core::convert::Into<String>,
        timeout: Option<u64>,
    ) -> Self {
        Self {
            label: ::core::convert::Into::into(label),
            timeout,
        }
    }
}
