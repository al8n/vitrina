pub struct S<'a> {
    slot: <Self as Storage>::Slot,
}
impl S<'_> {
    /// Takes `slot` out, leaving its default value.
    pub fn take_slot(&mut self) -> <Self as Storage>::Slot
    where
        <Self as Storage>::Slot: ::core::default::Default,
    {
        ::core::mem::take(&mut self.slot)
    }
}
