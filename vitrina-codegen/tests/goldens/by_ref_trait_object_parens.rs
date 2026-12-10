pub struct S {
    head: u8,
    tail: dyn Tag + Send,
}
impl S {
    /// Returns a copy of `head`.
    pub const fn head(&self) -> u8 {
        self.head
    }
    /// Returns a reference to `tail`.
    pub const fn tail(&self) -> &(dyn Tag + Send) {
        &self.tail
    }
    /// Returns a mutable reference to `tail`.
    pub const fn tail_mut(&mut self) -> &mut (dyn Tag + Send) {
        &mut self.tail
    }
}
