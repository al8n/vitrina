pub struct Borrowed<'a> {
    src: &'a str,
    port: u16,
}
#[allow(rustdoc::all)]
impl<'a> Borrowed<'a> {
    /// Returns the view of `src`.
    pub fn src(&self) -> ::vitrina::View<'_, &'a str>
    where
        &'a str: ::vitrina::Viewable,
    {
        <&'a str as ::vitrina::Viewable>::view(&self.src)
    }
    /// Returns the view of `port`.
    pub fn port(&self) -> ::vitrina::View<'_, u16> {
        <u16 as ::vitrina::Viewable>::view(&self.port)
    }
}
#[allow(rustdoc::all)]
impl<'a> Borrowed<'a> {
    #[inline(always)]
    fn __vitrina_default_0() -> &'a str {
        ""
    }
}
#[allow(rustdoc::all)]
impl Borrowed<'_> {
    #[inline(always)]
    fn __vitrina_default_1() -> u16 {
        80
    }
}
#[automatically_derived]
#[allow(rustdoc::all)]
impl ::core::default::Default for Borrowed<'_> {
    fn default() -> Self {
        Self {
            src: Self::__vitrina_default_0(),
            port: Self::__vitrina_default_1(),
        }
    }
}
impl<'a> ::vitrina::Viewable for Borrowed<'a> {
    type View<'a_> = &'a_ Self where Self: 'a_;
    type Ref<'a_> = &'a_ Self where Self: 'a_;
    fn view(&self) -> <Borrowed<'a> as ::vitrina::Viewable>::View<'_> {
        self
    }
    fn view_ref(&self) -> <Borrowed<'a> as ::vitrina::Viewable>::Ref<'_> {
        self
    }
}
impl<'a> ::vitrina::ViewableMut for Borrowed<'a> {
    type ViewMut<'a_> = &'a_ mut Self where Self: 'a_;
    type RefMut<'a_> = &'a_ mut Self where Self: 'a_;
    fn view_mut(&mut self) -> <Borrowed<'a> as ::vitrina::ViewableMut>::ViewMut<'_> {
        self
    }
    fn view_ref_mut(&mut self) -> <Borrowed<'a> as ::vitrina::ViewableMut>::RefMut<'_> {
        self
    }
}
impl<'a> ::vitrina::ConstViewable for Borrowed<'a> {
    type Viewer = ::vitrina::RefViewer<Borrowed<'a>>;
    const VIEWER: ::vitrina::RefViewer<Borrowed<'a>> = ::vitrina::RefViewer::new();
}
impl<'a> ::vitrina::ConstViewableMut for Borrowed<'a> {
    type ViewerMut = ::vitrina::RefMutViewer<Borrowed<'a>>;
    const VIEWER_MUT: ::vitrina::RefMutViewer<Borrowed<'a>> = ::vitrina::RefMutViewer::new();
}
impl<'a> ::vitrina::ConstOptionViewable for Borrowed<'a> {
    type OptionViewer = ::vitrina::OptionRefViewer<Borrowed<'a>>;
    const OPTION_VIEWER: ::vitrina::OptionRefViewer<Borrowed<'a>> = ::vitrina::OptionRefViewer::new();
}
impl<'a> ::vitrina::ConstOptionViewableMut for Borrowed<'a> {
    type OptionViewerMut = ::vitrina::OptionRefMutViewer<Borrowed<'a>>;
    const OPTION_VIEWER_MUT: ::vitrina::OptionRefMutViewer<Borrowed<'a>> = ::vitrina::OptionRefMutViewer::new();
}
