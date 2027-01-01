pub struct S {
    count: u32,
    data: Vec<u8>,
    code: u8,
    label: String,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns a copy of `count`.
    pub const fn count(&self) -> u32 {
        self.count
    }
    /// Returns a reference to `data`.
    pub const fn data(&self) -> &Vec<u8> {
        &self.data
    }
    /// Returns the pinned view of `data`.
    pub const fn data_slice(&self) -> &[u8] {
        Vec::as_slice(&self.data)
    }
    /// Returns a copy of `code`.
    pub fn code(&self) -> u8 {
        self.code
    }
    /// Returns the pinned view of `label`.
    pub const fn label(&self) -> &str {
        String::as_str(&self.label)
    }
    /// Returns the pinned view of `label`.
    pub fn label_len(&self) -> usize {
        String::len(&self.label)
    }
}
