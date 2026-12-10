pub struct S {
    label: String,
    timeout: Option<u64>,
}
impl S {
    /// Creates a new instance.
    pub fn new(timeout: Option<u64>) -> Self {
        Self {
            label: String::from("default"),
            timeout,
        }
    }
    /// Creates a new instance.
    pub fn from_parts(
        label: impl ::core::convert::Into<String>,
        timeout: Option<u64>,
    ) -> Self {
        Self {
            label: ::core::convert::Into::<String>::into(label),
            timeout,
        }
    }
}
