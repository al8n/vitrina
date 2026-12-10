pub struct S<'a, T: Clone>
where
    Vec<T>: ::core::fmt::Debug,
{
    r: &'a T,
}
#[allow(single_use_lifetimes, clippy::needless_lifetimes)]
impl<'a, T: Clone> ::vitrina::Viewable for S<'a, T>
where
    Vec<T>: ::core::fmt::Debug,
{
    type View<'a_> = &'a_ Self where Self: 'a_;
    type Ref<'a_> = &'a_ Self where Self: 'a_;
    fn view(&self) -> <Self as ::vitrina::Viewable>::View<'_> {
        self
    }
    fn view_ref(&self) -> <Self as ::vitrina::Viewable>::Ref<'_> {
        self
    }
}
#[allow(single_use_lifetimes, clippy::needless_lifetimes)]
impl<'a, T: Clone> ::vitrina::ViewableMut for S<'a, T>
where
    Vec<T>: ::core::fmt::Debug,
{
    type ViewMut<'a_> = &'a_ mut Self where Self: 'a_;
    type RefMut<'a_> = &'a_ mut Self where Self: 'a_;
    fn view_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::ViewMut<'_> {
        self
    }
    fn view_ref_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::RefMut<'_> {
        self
    }
}
#[allow(single_use_lifetimes, clippy::needless_lifetimes)]
impl<'a, T: Clone> ::vitrina::ConstViewable for S<'a, T>
where
    Vec<T>: ::core::fmt::Debug,
{
    type Viewer = ::vitrina::RefViewer<Self>;
    const VIEWER: ::vitrina::RefViewer<Self> = ::vitrina::RefViewer::new();
}
#[allow(single_use_lifetimes, clippy::needless_lifetimes)]
impl<'a, T: Clone> ::vitrina::ConstViewableMut for S<'a, T>
where
    Vec<T>: ::core::fmt::Debug,
{
    type ViewerMut = ::vitrina::RefMutViewer<Self>;
    const VIEWER_MUT: ::vitrina::RefMutViewer<Self> = ::vitrina::RefMutViewer::new();
}
#[allow(single_use_lifetimes, clippy::needless_lifetimes)]
impl<'a, T: Clone> ::vitrina::ConstOptionViewable for S<'a, T>
where
    Vec<T>: ::core::fmt::Debug,
{
    type OptionViewer = ::vitrina::OptionRefViewer<Self>;
    const OPTION_VIEWER: ::vitrina::OptionRefViewer<Self> = ::vitrina::OptionRefViewer::new();
}
#[allow(single_use_lifetimes, clippy::needless_lifetimes)]
impl<'a, T: Clone> ::vitrina::ConstOptionViewableMut for S<'a, T>
where
    Vec<T>: ::core::fmt::Debug,
{
    type OptionViewerMut = ::vitrina::OptionRefMutViewer<Self>;
    const OPTION_VIEWER_MUT: ::vitrina::OptionRefMutViewer<Self> = ::vitrina::OptionRefMutViewer::new();
}
