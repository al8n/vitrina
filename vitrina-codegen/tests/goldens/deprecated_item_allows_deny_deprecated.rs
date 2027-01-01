#[derive(Clone, Copy)]
#[deprecated = "use NewUnit"]
pub struct OldUnit;
const _: () = {
    #[allow(deprecated)]
    type __VitrinaItem = OldUnit;
    #[allow(rustdoc::all)]
    impl __VitrinaItem {
        /// Creates a new instance.
        pub const fn new() -> Self {
            Self
        }
    }
    #[automatically_derived]
    #[allow(rustdoc::all)]
    impl ::core::default::Default for __VitrinaItem {
        fn default() -> Self {
            Self::new()
        }
    }
};
#[allow(deprecated)]
impl ::vitrina::Viewable for OldUnit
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
#[allow(deprecated)]
impl ::vitrina::ViewableMut for OldUnit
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
#[allow(deprecated)]
impl ::vitrina::ConstViewable for OldUnit
where
    Self: ::core::marker::Copy,
{
    type Viewer = ::vitrina::CopyViewer<Self>;
    const VIEWER: ::vitrina::CopyViewer<Self> = ::vitrina::CopyViewer::new();
}
#[allow(deprecated)]
impl ::vitrina::ConstViewableMut for OldUnit
where
    Self: ::core::marker::Copy,
{
    type ViewerMut = ::vitrina::RefMutViewer<Self>;
    const VIEWER_MUT: ::vitrina::RefMutViewer<Self> = ::vitrina::RefMutViewer::new();
}
#[allow(deprecated)]
impl ::vitrina::ConstOptionViewable for OldUnit
where
    Self: ::core::marker::Copy,
{
    type OptionViewer = ::vitrina::OptionCopyViewer<Self>;
    const OPTION_VIEWER: ::vitrina::OptionCopyViewer<Self> = ::vitrina::OptionCopyViewer::new();
}
#[allow(deprecated)]
impl ::vitrina::ConstOptionViewableMut for OldUnit
where
    Self: ::core::marker::Copy,
{
    type OptionViewerMut = ::vitrina::OptionRefMutViewer<Self>;
    const OPTION_VIEWER_MUT: ::vitrina::OptionRefMutViewer<Self> = ::vitrina::OptionRefMutViewer::new();
}
