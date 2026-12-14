pub struct S<'a, T: Clone>
where
    Vec<T>: ::core::fmt::Debug,
{
    r: &'a T,
}
impl<'a, T: Clone> ::vitrina::Viewable for S<'a, T>
where
    Vec<T>: ::core::fmt::Debug,
{
    type View<'a_> = &'a_ Self where Self: 'a_;
    type Ref<'a_> = &'a_ Self where Self: 'a_;
    fn view(&self) -> <S<'a, T> as ::vitrina::Viewable>::View<'_> {
        self
    }
    fn view_ref(&self) -> <S<'a, T> as ::vitrina::Viewable>::Ref<'_> {
        self
    }
}
impl<'a, T: Clone> ::vitrina::ViewableMut for S<'a, T>
where
    Vec<T>: ::core::fmt::Debug,
{
    type ViewMut<'a_> = &'a_ mut Self where Self: 'a_;
    type RefMut<'a_> = &'a_ mut Self where Self: 'a_;
    fn view_mut(&mut self) -> <S<'a, T> as ::vitrina::ViewableMut>::ViewMut<'_> {
        self
    }
    fn view_ref_mut(&mut self) -> <S<'a, T> as ::vitrina::ViewableMut>::RefMut<'_> {
        self
    }
}
impl<'a, T: Clone> ::vitrina::ConstViewable for S<'a, T>
where
    Vec<T>: ::core::fmt::Debug,
{
    type Viewer = ::vitrina::RefViewer<S<'a, T>>;
    const VIEWER: ::vitrina::RefViewer<S<'a, T>> = ::vitrina::RefViewer::new();
}
impl<'a, T: Clone> ::vitrina::ConstViewableMut for S<'a, T>
where
    Vec<T>: ::core::fmt::Debug,
{
    type ViewerMut = ::vitrina::RefMutViewer<S<'a, T>>;
    const VIEWER_MUT: ::vitrina::RefMutViewer<S<'a, T>> = ::vitrina::RefMutViewer::new();
}
impl<'a, T: Clone> ::vitrina::ConstOptionViewable for S<'a, T>
where
    Vec<T>: ::core::fmt::Debug,
{
    type OptionViewer = ::vitrina::OptionRefViewer<S<'a, T>>;
    const OPTION_VIEWER: ::vitrina::OptionRefViewer<S<'a, T>> = ::vitrina::OptionRefViewer::new();
}
impl<'a, T: Clone> ::vitrina::ConstOptionViewableMut for S<'a, T>
where
    Vec<T>: ::core::fmt::Debug,
{
    type OptionViewerMut = ::vitrina::OptionRefMutViewer<S<'a, T>>;
    const OPTION_VIEWER_MUT: ::vitrina::OptionRefMutViewer<S<'a, T>> = ::vitrina::OptionRefMutViewer::new();
}
