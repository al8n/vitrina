pub struct S {
    id: u32,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns the view of `id`.
    pub fn id(&self) -> ::vitrina::View<'_, u32> {
        <u32 as ::vitrina::Viewable>::view(&self.id)
    }
}
impl ::vitrina::Viewable for S {
    type View<'a> = &'a Self where Self: 'a;
    type Ref<'a> = &'a Self where Self: 'a;
    fn view(&self) -> <Self as ::vitrina::Viewable>::View<'_> {
        self
    }
    fn view_ref(&self) -> <Self as ::vitrina::Viewable>::Ref<'_> {
        self
    }
}
impl ::vitrina::ViewableMut for S {
    type ViewMut<'a> = &'a mut Self where Self: 'a;
    type RefMut<'a> = &'a mut Self where Self: 'a;
    fn view_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::ViewMut<'_> {
        self
    }
    fn view_ref_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::RefMut<'_> {
        self
    }
}
impl ::vitrina::ConstViewable for S {
    type Viewer = ::vitrina::RefViewer<Self>;
    const VIEWER: ::vitrina::RefViewer<Self> = ::vitrina::RefViewer::new();
}
impl ::vitrina::ConstViewableMut for S {
    type ViewerMut = ::vitrina::RefMutViewer<Self>;
    const VIEWER_MUT: ::vitrina::RefMutViewer<Self> = ::vitrina::RefMutViewer::new();
}
impl ::vitrina::ConstOptionViewable for S {
    type OptionViewer = ::vitrina::OptionRefViewer<Self>;
    const OPTION_VIEWER: ::vitrina::OptionRefViewer<Self> = ::vitrina::OptionRefViewer::new();
}
impl ::vitrina::ConstOptionViewableMut for S {
    type OptionViewerMut = ::vitrina::OptionRefMutViewer<Self>;
    const OPTION_VIEWER_MUT: ::vitrina::OptionRefMutViewer<Self> = ::vitrina::OptionRefMutViewer::new();
}
