pub struct C<#[cfg_attr(all(), expect(unused_parens))] T = (u8)> {
    value: T,
}
#[allow(rustdoc::all)]
impl<#[cfg_attr(all(), allow(unused_parens))] T> C<T> {
    /// Creates a new instance.
    pub fn new(value: T) -> Self
    where
        T: ::core::marker::Sized,
    {
        Self { value }
    }
    /// Returns a reference to `value`.
    pub fn value(&self) -> &T {
        &self.value
    }
}
impl<#[cfg_attr(all(), allow(unused_parens))] T> ::vitrina::Viewable for C<T> {
    type View<'a> = &'a Self where Self: 'a;
    type Ref<'a> = &'a Self where Self: 'a;
    fn view(&self) -> <Self as ::vitrina::Viewable>::View<'_> {
        self
    }
    fn view_ref(&self) -> <Self as ::vitrina::Viewable>::Ref<'_> {
        self
    }
}
impl<#[cfg_attr(all(), allow(unused_parens))] T> ::vitrina::ViewableMut for C<T> {
    type ViewMut<'a> = &'a mut Self where Self: 'a;
    type RefMut<'a> = &'a mut Self where Self: 'a;
    fn view_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::ViewMut<'_> {
        self
    }
    fn view_ref_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::RefMut<'_> {
        self
    }
}
impl<#[cfg_attr(all(), allow(unused_parens))] T> ::vitrina::ConstViewable for C<T> {
    type Viewer = ::vitrina::RefViewer<Self>;
    const VIEWER: ::vitrina::RefViewer<Self> = ::vitrina::RefViewer::new();
}
impl<#[cfg_attr(all(), allow(unused_parens))] T> ::vitrina::ConstViewableMut for C<T> {
    type ViewerMut = ::vitrina::RefMutViewer<Self>;
    const VIEWER_MUT: ::vitrina::RefMutViewer<Self> = ::vitrina::RefMutViewer::new();
}
impl<#[cfg_attr(all(), allow(unused_parens))] T> ::vitrina::ConstOptionViewable
for C<T> {
    type OptionViewer = ::vitrina::OptionRefViewer<Self>;
    const OPTION_VIEWER: ::vitrina::OptionRefViewer<Self> = ::vitrina::OptionRefViewer::new();
}
impl<#[cfg_attr(all(), allow(unused_parens))] T> ::vitrina::ConstOptionViewableMut
for C<T> {
    type OptionViewerMut = ::vitrina::OptionRefMutViewer<Self>;
    const OPTION_VIEWER_MUT: ::vitrina::OptionRefMutViewer<Self> = ::vitrina::OptionRefMutViewer::new();
}
