#[cfg_attr(all(), derive(Debug), cfg(any()))]
#[cfg_attr(all(), allow(dead_code))]
pub struct GatedAttr {
    id: u32,
}
#[cfg(any(not(all()), any()))]
#[cfg_attr(all(), allow(dead_code))]
#[allow(rustdoc::all)]
impl GatedAttr {
    /// Returns the view of `id`.
    pub fn id(&self) -> ::vitrina::View<'_, u32> {
        <u32 as ::vitrina::Viewable>::view(&self.id)
    }
}
#[cfg(any(not(all()), any()))]
#[automatically_derived]
#[cfg_attr(all(), allow(dead_code))]
#[allow(rustdoc::all)]
impl ::core::default::Default for GatedAttr {
    fn default() -> Self {
        Self {
            id: ::core::default::Default::default(),
        }
    }
}
#[cfg(any(not(all()), any()))]
#[cfg_attr(all(), allow(dead_code))]
impl ::vitrina::Viewable for GatedAttr {
    type View<'a> = &'a Self where Self: 'a;
    type Ref<'a> = &'a Self where Self: 'a;
    fn view(&self) -> <Self as ::vitrina::Viewable>::View<'_> {
        self
    }
    fn view_ref(&self) -> <Self as ::vitrina::Viewable>::Ref<'_> {
        self
    }
}
#[cfg(any(not(all()), any()))]
#[cfg_attr(all(), allow(dead_code))]
impl ::vitrina::ViewableMut for GatedAttr {
    type ViewMut<'a> = &'a mut Self where Self: 'a;
    type RefMut<'a> = &'a mut Self where Self: 'a;
    fn view_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::ViewMut<'_> {
        self
    }
    fn view_ref_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::RefMut<'_> {
        self
    }
}
#[cfg(any(not(all()), any()))]
#[cfg_attr(all(), allow(dead_code))]
impl ::vitrina::ConstViewable for GatedAttr {
    type Viewer = ::vitrina::RefViewer<Self>;
    const VIEWER: ::vitrina::RefViewer<Self> = ::vitrina::RefViewer::new();
}
#[cfg(any(not(all()), any()))]
#[cfg_attr(all(), allow(dead_code))]
impl ::vitrina::ConstViewableMut for GatedAttr {
    type ViewerMut = ::vitrina::RefMutViewer<Self>;
    const VIEWER_MUT: ::vitrina::RefMutViewer<Self> = ::vitrina::RefMutViewer::new();
}
#[cfg(any(not(all()), any()))]
#[cfg_attr(all(), allow(dead_code))]
impl ::vitrina::ConstOptionViewable for GatedAttr {
    type OptionViewer = ::vitrina::OptionRefViewer<Self>;
    const OPTION_VIEWER: ::vitrina::OptionRefViewer<Self> = ::vitrina::OptionRefViewer::new();
}
#[cfg(any(not(all()), any()))]
#[cfg_attr(all(), allow(dead_code))]
impl ::vitrina::ConstOptionViewableMut for GatedAttr {
    type OptionViewerMut = ::vitrina::OptionRefMutViewer<Self>;
    const OPTION_VIEWER_MUT: ::vitrina::OptionRefMutViewer<Self> = ::vitrina::OptionRefMutViewer::new();
}
