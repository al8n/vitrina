/// A shape.
#[derive(Debug)]
pub enum Shape {
    /// No payload.
    Dot,
    Line(u32),
}
#[allow(rustdoc::all)]
impl Shape {
    /// No payload.
    ///
    /// Returns whether `self` is `Dot`.
    pub const fn is_dot(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Dot)
    }
    /// Returns whether `self` is `Line`.
    pub const fn is_line(&self) -> ::core::primitive::bool {
        ::core::matches!(self, Self::Line(..))
    }
}
impl ::vitrina::Viewable for Shape {
    type View<'a> = &'a Self where Self: 'a;
    type Ref<'a> = &'a Self where Self: 'a;
    fn view(&self) -> <Self as ::vitrina::Viewable>::View<'_> {
        self
    }
    fn view_ref(&self) -> <Self as ::vitrina::Viewable>::Ref<'_> {
        self
    }
}
impl ::vitrina::ViewableMut for Shape {
    type ViewMut<'a> = &'a mut Self where Self: 'a;
    type RefMut<'a> = &'a mut Self where Self: 'a;
    fn view_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::ViewMut<'_> {
        self
    }
    fn view_ref_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::RefMut<'_> {
        self
    }
}
impl ::vitrina::ConstViewable for Shape {
    type Viewer = ::vitrina::RefViewer<Self>;
    const VIEWER: ::vitrina::RefViewer<Self> = ::vitrina::RefViewer::new();
}
impl ::vitrina::ConstViewableMut for Shape {
    type ViewerMut = ::vitrina::RefMutViewer<Self>;
    const VIEWER_MUT: ::vitrina::RefMutViewer<Self> = ::vitrina::RefMutViewer::new();
}
impl ::vitrina::ConstOptionViewable for Shape {
    type OptionViewer = ::vitrina::OptionRefViewer<Self>;
    const OPTION_VIEWER: ::vitrina::OptionRefViewer<Self> = ::vitrina::OptionRefViewer::new();
}
impl ::vitrina::ConstOptionViewableMut for Shape {
    type OptionViewerMut = ::vitrina::OptionRefMutViewer<Self>;
    const OPTION_VIEWER_MUT: ::vitrina::OptionRefMutViewer<Self> = ::vitrina::OptionRefMutViewer::new();
}
