pub struct S<'a> {
    label: label!(),
}
#[allow(single_use_lifetimes, clippy::needless_lifetimes)]
impl<'a> S<'a> {
    /// Takes `label` out, leaving its default value.
    pub fn take_label(&mut self) -> label!()
    where
        label!(): ::core::default::Default,
    {
        ::core::mem::take(&mut self.label)
    }
}
