#[cfg(any())]
pub struct Gated {
    id: u32,
}
#[cfg(any())]
#[allow(rustdoc::all)]
impl Gated {
    /// Creates a new instance.
    pub fn new(id: u32) -> Self {
        Self { id }
    }
    /// Returns the view of `id`.
    pub fn id(&self) -> ::vitrina::View<'_, u32> {
        <u32 as ::vitrina::Viewable>::view(&self.id)
    }
}
#[cfg(any())]
#[automatically_derived]
#[allow(rustdoc::all)]
impl ::core::default::Default for Gated {
    fn default() -> Self {
        Self {
            id: ::core::default::Default::default(),
        }
    }
}
#[cfg(any())]
impl ::vitrina::Viewable for Gated {
    type View<'a> = &'a Self where Self: 'a;
    type Ref<'a> = &'a Self where Self: 'a;
    fn view(&self) -> <Self as ::vitrina::Viewable>::View<'_> {
        self
    }
    fn view_ref(&self) -> <Self as ::vitrina::Viewable>::Ref<'_> {
        self
    }
}
#[cfg(any())]
impl ::vitrina::ViewableMut for Gated {
    type ViewMut<'a> = &'a mut Self where Self: 'a;
    type RefMut<'a> = &'a mut Self where Self: 'a;
    fn view_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::ViewMut<'_> {
        self
    }
    fn view_ref_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::RefMut<'_> {
        self
    }
}
#[cfg(any())]
impl ::vitrina::ConstViewable for Gated {
    type Viewer = ::vitrina::RefViewer<Self>;
    const VIEWER: ::vitrina::RefViewer<Self> = ::vitrina::RefViewer::new();
}
#[cfg(any())]
impl ::vitrina::ConstViewableMut for Gated {
    type ViewerMut = ::vitrina::RefMutViewer<Self>;
    const VIEWER_MUT: ::vitrina::RefMutViewer<Self> = ::vitrina::RefMutViewer::new();
}
#[cfg(any())]
impl ::vitrina::ConstOptionViewable for Gated {
    type OptionViewer = ::vitrina::OptionRefViewer<Self>;
    const OPTION_VIEWER: ::vitrina::OptionRefViewer<Self> = ::vitrina::OptionRefViewer::new();
}
#[cfg(any())]
impl ::vitrina::ConstOptionViewableMut for Gated {
    type OptionViewerMut = ::vitrina::OptionRefMutViewer<Self>;
    const OPTION_VIEWER_MUT: ::vitrina::OptionRefMutViewer<Self> = ::vitrina::OptionRefMutViewer::new();
}
