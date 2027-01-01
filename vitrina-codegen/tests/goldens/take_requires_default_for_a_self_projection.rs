pub struct S<'a> {
    slot: <Self as Storage>::Slot,
}
#[allow(rustdoc::all)]
impl S<'_> {
    /// Takes `slot` out, leaving the default of its type.
    pub fn take_slot(&mut self) -> <Self as Storage>::Slot
    where
        <Self as Storage>::Slot: ::core::default::Default,
    {
        ::core::mem::take(&mut self.slot)
    }
}
