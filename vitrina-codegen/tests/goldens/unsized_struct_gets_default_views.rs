pub struct Tail<T: ?Sized>(T);
#[allow(rustdoc::all)]
impl<T: ?Sized> Tail<T> {
    /// Returns a reference to `inner`.
    pub const fn inner(&self) -> &T {
        &self.0
    }
}
impl<T: ?Sized> ::vitrina::Viewable for Tail<T> {
    type View<'a> = &'a Self where Self: 'a;
    type Ref<'a> = &'a Self where Self: 'a;
    fn view(&self) -> <Self as ::vitrina::Viewable>::View<'_> {
        self
    }
    fn view_ref(&self) -> <Self as ::vitrina::Viewable>::Ref<'_> {
        self
    }
}
impl<T: ?Sized> ::vitrina::ViewableMut for Tail<T> {
    type ViewMut<'a> = &'a mut Self where Self: 'a;
    type RefMut<'a> = &'a mut Self where Self: 'a;
    fn view_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::ViewMut<'_> {
        self
    }
    fn view_ref_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::RefMut<'_> {
        self
    }
}
impl<T: ?Sized> ::vitrina::ConstViewable for Tail<T> {
    type Viewer = ::vitrina::RefViewer<Self>;
    const VIEWER: ::vitrina::RefViewer<Self> = ::vitrina::RefViewer::new();
}
impl<T: ?Sized> ::vitrina::ConstViewableMut for Tail<T> {
    type ViewerMut = ::vitrina::RefMutViewer<Self>;
    const VIEWER_MUT: ::vitrina::RefMutViewer<Self> = ::vitrina::RefMutViewer::new();
}
impl<T: ?Sized> ::vitrina::ConstOptionViewable for Tail<T> {
    type OptionViewer = ::vitrina::OptionRefViewer<Self>;
    const OPTION_VIEWER: ::vitrina::OptionRefViewer<Self> = ::vitrina::OptionRefViewer::new();
}
impl<T: ?Sized> ::vitrina::ConstOptionViewableMut for Tail<T> {
    type OptionViewerMut = ::vitrina::OptionRefMutViewer<Self>;
    const OPTION_VIEWER_MUT: ::vitrina::OptionRefMutViewer<Self> = ::vitrina::OptionRefMutViewer::new();
}
