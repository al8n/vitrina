pub struct S<'a> {
    label: Label<'a>,
}
#[allow(rustdoc::all)]
impl<'a> S<'a> {
    /// Takes `label` out, leaving the default of its type.
    pub fn take_label(&mut self) -> Label<'a>
    where
        Label<'a>: ::core::default::Default,
    {
        ::core::mem::take(&mut self.label)
    }
}
