#[derive(Clone, Copy)]
pub struct Meters(u32);
#[allow(rustdoc::all)]
impl Meters {
    /// Returns the view of `inner`.
    pub fn inner(&self) -> ::vitrina::View<'_, u32> {
        <u32 as ::vitrina::Viewable>::view(&self.0)
    }
}
impl ::vitrina::Viewable for Meters
where
    Self: ::core::marker::Copy,
{
    type View<'a> = Self where Self: 'a;
    type Ref<'a> = &'a Self where Self: 'a;
    fn view(&self) -> <Self as ::vitrina::Viewable>::View<'_> {
        *self
    }
    fn view_ref(&self) -> <Self as ::vitrina::Viewable>::Ref<'_> {
        self
    }
}
impl ::vitrina::ViewableMut for Meters
where
    Self: ::core::marker::Copy,
{
    type ViewMut<'a> = &'a mut Self where Self: 'a;
    type RefMut<'a> = &'a mut Self where Self: 'a;
    fn view_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::ViewMut<'_> {
        self
    }
    fn view_ref_mut(&mut self) -> <Self as ::vitrina::ViewableMut>::RefMut<'_> {
        self
    }
}
impl ::vitrina::ConstViewable for Meters
where
    Self: ::core::marker::Copy,
{
    type Viewer = ::vitrina::CopyViewer<Self>;
    const VIEWER: ::vitrina::CopyViewer<Self> = ::vitrina::CopyViewer::new();
}
impl ::vitrina::ConstViewableMut for Meters
where
    Self: ::core::marker::Copy,
{
    type ViewerMut = ::vitrina::RefMutViewer<Self>;
    const VIEWER_MUT: ::vitrina::RefMutViewer<Self> = ::vitrina::RefMutViewer::new();
}
impl ::vitrina::ConstOptionViewable for Meters
where
    Self: ::core::marker::Copy,
{
    type OptionViewer = ::vitrina::OptionCopyViewer<Self>;
    const OPTION_VIEWER: ::vitrina::OptionCopyViewer<Self> = ::vitrina::OptionCopyViewer::new();
}
impl ::vitrina::ConstOptionViewableMut for Meters
where
    Self: ::core::marker::Copy,
{
    type OptionViewerMut = ::vitrina::OptionRefMutViewer<Self>;
    const OPTION_VIEWER_MUT: ::vitrina::OptionRefMutViewer<Self> = ::vitrina::OptionRefMutViewer::new();
}
