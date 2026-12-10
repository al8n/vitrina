pub struct S<'a, T: Clone>
where
    Vec<T>: ::core::fmt::Debug,
{
    r: &'a T,
    v: Vec<T>,
}
#[allow(single_use_lifetimes, clippy::needless_lifetimes)]
impl<'a, T: Clone> S<'a, T>
where
    Vec<T>: ::core::fmt::Debug,
{
    /// Returns the view of `r`.
    pub fn r(&self) -> ::vitrina::View<'_, &'a T>
    where
        &'a T: ::vitrina::Viewable,
    {
        <&'a T as ::vitrina::Viewable>::view(&self.r)
    }
    /// Returns the mutable view of `r`.
    pub fn r_mut(&mut self) -> ::vitrina::ViewMut<'_, &'a T>
    where
        &'a T: ::vitrina::ViewableMut,
    {
        <&'a T as ::vitrina::ViewableMut>::view_mut(&mut self.r)
    }
    /// Returns the view of `v`.
    pub fn v(&self) -> ::vitrina::View<'_, Vec<T>>
    where
        Vec<T>: ::vitrina::Viewable,
    {
        <Vec<T> as ::vitrina::Viewable>::view(&self.v)
    }
    /// Returns the mutable view of `v`.
    pub fn v_mut(&mut self) -> ::vitrina::ViewMut<'_, Vec<T>>
    where
        Vec<T>: ::vitrina::ViewableMut,
    {
        <Vec<T> as ::vitrina::ViewableMut>::view_mut(&mut self.v)
    }
}
