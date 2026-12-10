pub struct S {
    size: usize,
}
impl S {
    /// Creates a new instance.
    pub fn new() -> Self {
        Self { size: 16 }
    }
}
impl ::core::default::Default for S {
    fn default() -> Self {
        Self { size: 8 }
    }
}
