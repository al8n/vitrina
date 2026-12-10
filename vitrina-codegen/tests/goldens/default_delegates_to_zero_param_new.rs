pub struct S {
    count: usize,
}
impl S {
    /// Creates a new instance.
    pub const fn new() -> Self {
        Self { count: 4 }
    }
}
#[automatically_derived]
impl ::core::default::Default for S {
    fn default() -> Self {
        Self::new()
    }
}
