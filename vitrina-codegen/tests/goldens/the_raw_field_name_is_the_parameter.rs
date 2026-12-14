pub struct S {
    r#type: u8,
    type_: u16,
}
impl S {
    /// Creates a new instance.
    pub fn new(r#type: u8, type_: u16) -> Self {
        Self { r#type, type_ }
    }
}
