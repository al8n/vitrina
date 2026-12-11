pub struct S<'a> {
    label: Label<'a>,
}
#[allow(single_use_lifetimes, clippy::needless_lifetimes)]
impl<'a> S<'a> {
    /// Takes `label` out, leaving its default value.
    pub fn take_label(&mut self) -> Label<'a>
    where
        Label<'a>: ::core::default::Default,
    {
        ::core::mem::take(&mut self.label)
    }
}
