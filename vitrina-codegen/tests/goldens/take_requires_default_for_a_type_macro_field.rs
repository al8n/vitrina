pub struct S<'a> {
    label: label!(),
}
#[allow(rustdoc::all)]
impl<'a> S<'a>
where
    (): ::vitrina::__private::UseLt<'a>,
{
    /// Takes `label` out, leaving the default of its type.
    pub fn take_label(&mut self) -> label!()
    where
        label!(): ::core::default::Default,
    {
        ::core::mem::take(&mut self.label)
    }
}
