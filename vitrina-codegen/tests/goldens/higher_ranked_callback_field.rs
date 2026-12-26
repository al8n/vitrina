pub struct S<T> {
    callback: for<'a> fn(&'a T) -> &'a T,
}
impl<T> S<T> {
    /// Creates a new instance.
    pub fn new(callback: for<'a> fn(&'a T) -> &'a T) -> Self {
        Self { callback }
    }
    /// Returns the view of `callback`.
    pub fn callback(&self) -> ::vitrina::View<'_, for<'a> fn(&'a T) -> &'a T>
    where
        (for<'a> fn(&'a T) -> &'a T): ::vitrina::Viewable,
    {
        <for<'a> fn(&'a T) -> &'a T as ::vitrina::Viewable>::view(&self.callback)
    }
    /// Clears `callback`.
    pub fn clear_callback(&mut self) -> &mut Self
    where
        (for<'a> fn(&'a T) -> &'a T): ::core::default::Default,
    {
        self.callback = ::core::default::Default::default();
        self
    }
    /// Takes `callback` out, leaving its default value.
    pub fn take_callback(&mut self) -> for<'a> fn(&'a T) -> &'a T
    where
        (for<'a> fn(&'a T) -> &'a T): ::core::default::Default,
    {
        ::core::mem::take(&mut self.callback)
    }
}
#[automatically_derived]
impl<T> ::core::default::Default for S<T>
where
    (
        ::core::marker::PhantomData<[(); 0]>,
        for<'a> fn(&'a T) -> &'a T,
    ): ::core::default::Default,
{
    fn default() -> Self {
        Self {
            callback: <(
                ::core::marker::PhantomData<[(); 0]>,
                _,
            ) as ::core::default::Default>::default()
                .1,
        }
    }
}
