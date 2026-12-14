pub struct S<'a> {
    label: label!(),
}
impl<'a> S<'a>
where
    (): ::vitrina::__private::UseLt<'a>,
{
    /// Takes `label` out, leaving its default value.
    pub fn take_label(&mut self) -> label!()
    where
        label!(): ::core::default::Default,
    {
        ::core::mem::take(&mut self.label)
    }
}
