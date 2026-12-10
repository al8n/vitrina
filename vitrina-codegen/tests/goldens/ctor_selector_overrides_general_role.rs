pub struct S {
    label: String,
    timeout: Option<u64>,
}
impl S {
    /// Creates a new instance.
    pub fn new(__vitrina_timeout: Option<u64>) -> Self {
        Self {
            label: String::from("default"),
            timeout: __vitrina_timeout,
        }
    }
    /// Creates a new instance.
    pub fn from_parts(
        __vitrina_label: impl ::core::convert::Into<String>,
        __vitrina_timeout: Option<u64>,
    ) -> Self {
        Self {
            label: ::core::convert::Into::into(__vitrina_label),
            timeout: __vitrina_timeout,
        }
    }
}
