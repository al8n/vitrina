pub struct S {
    tags: Vec<u8>,
    nick: Option<String>,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns the view of `tags`.
    pub const fn tags(&self) -> crate::goldens::runtime::View<'_, Vec<u8>> {
        <<Vec<
            u8,
        > as crate::goldens::runtime::ConstViewable>::Viewer>::view(
            &<Vec<u8> as crate::goldens::runtime::ConstViewable>::VIEWER,
            &self.tags,
        )
    }
    /// Returns the mutable view of `tags`.
    pub fn tags_mut(&mut self) -> crate::goldens::runtime::ViewMut<'_, Vec<u8>> {
        <Vec<u8> as crate::goldens::runtime::ViewableMut>::view_mut(&mut self.tags)
    }
    /// Returns the storage of `tags`, by reference.
    pub fn tags_ref(&self) -> crate::goldens::runtime::Ref<'_, Vec<u8>> {
        <Vec<u8> as crate::goldens::runtime::Viewable>::view_ref(&self.tags)
    }
    /// Returns the storage of `tags`, by mutable reference.
    pub const fn tags_ref_mut(
        &mut self,
    ) -> crate::goldens::runtime::RefMut<'_, Vec<u8>> {
        <<Vec<
            u8,
        > as crate::goldens::runtime::ConstViewableMut>::ViewerMut>::view_ref_mut(
            &<Vec<u8> as crate::goldens::runtime::ConstViewableMut>::VIEWER_MUT,
            &mut self.tags,
        )
    }
    /// Returns the view of `nick`.
    pub const fn nick(&self) -> crate::goldens::runtime::View<'_, Option<String>> {
        <<Option<
            String,
        > as crate::goldens::runtime::ConstViewable>::Viewer>::view(
            &<Option<String> as crate::goldens::runtime::ConstViewable>::VIEWER,
            &self.nick,
        )
    }
    /// Returns the mutable view of `nick`.
    pub fn nick_mut(&mut self) -> crate::goldens::runtime::ViewMut<'_, Option<String>> {
        <Option<
            String,
        > as crate::goldens::runtime::ViewableMut>::view_mut(&mut self.nick)
    }
    /// Returns `nick` as an `Option` of a reference.
    pub const fn nick_ref(
        &self,
    ) -> ::core::option::Option<&crate::goldens::runtime::Inner<Option<String>>> {
        ::core::option::Option::as_ref(&self.nick)
    }
    /// Returns `nick` as an `Option` of a mutable reference.
    pub const fn nick_ref_mut(
        &mut self,
    ) -> ::core::option::Option<&mut crate::goldens::runtime::Inner<Option<String>>> {
        ::core::option::Option::as_mut(&mut self.nick)
    }
}
impl crate::goldens::runtime::Viewable for S {
    type View<'a> = &'a Self where Self: 'a;
    type Ref<'a> = &'a Self where Self: 'a;
    fn view(&self) -> <Self as crate::goldens::runtime::Viewable>::View<'_> {
        self
    }
    fn view_ref(&self) -> <Self as crate::goldens::runtime::Viewable>::Ref<'_> {
        self
    }
}
impl crate::goldens::runtime::ViewableMut for S {
    type ViewMut<'a> = &'a mut Self where Self: 'a;
    type RefMut<'a> = &'a mut Self where Self: 'a;
    fn view_mut(
        &mut self,
    ) -> <Self as crate::goldens::runtime::ViewableMut>::ViewMut<'_> {
        self
    }
    fn view_ref_mut(
        &mut self,
    ) -> <Self as crate::goldens::runtime::ViewableMut>::RefMut<'_> {
        self
    }
}
impl crate::goldens::runtime::ConstViewable for S {
    type Viewer = crate::goldens::runtime::RefViewer<Self>;
    const VIEWER: crate::goldens::runtime::RefViewer<Self> = crate::goldens::runtime::RefViewer::new();
}
impl crate::goldens::runtime::ConstViewableMut for S {
    type ViewerMut = crate::goldens::runtime::RefMutViewer<Self>;
    const VIEWER_MUT: crate::goldens::runtime::RefMutViewer<Self> = crate::goldens::runtime::RefMutViewer::new();
}
impl crate::goldens::runtime::ConstOptionViewable for S {
    type OptionViewer = crate::goldens::runtime::OptionRefViewer<Self>;
    const OPTION_VIEWER: crate::goldens::runtime::OptionRefViewer<Self> = crate::goldens::runtime::OptionRefViewer::new();
}
impl crate::goldens::runtime::ConstOptionViewableMut for S {
    type OptionViewerMut = crate::goldens::runtime::OptionRefMutViewer<Self>;
    const OPTION_VIEWER_MUT: crate::goldens::runtime::OptionRefMutViewer<Self> = crate::goldens::runtime::OptionRefMutViewer::new();
}
