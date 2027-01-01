pub struct S {
    name: String,
    tags: Vec<u8>,
    nick: Option<String>,
    id: u64,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns the view of `name`.
    pub const fn name(&self) -> ::vitrina::View<'_, String> {
        <<String as ::vitrina::ConstViewable>::Viewer>::view(
            &<String as ::vitrina::ConstViewable>::VIEWER,
            &self.name,
        )
    }
    /// Returns the mutable view of `name`.
    pub const fn name_mut(&mut self) -> ::vitrina::ViewMut<'_, String> {
        <<String as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
            &<String as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.name,
        )
    }
    /// Returns the view of `tags`.
    pub const fn tags(&self) -> ::vitrina::View<'_, Vec<u8>> {
        <<Vec<
            u8,
        > as ::vitrina::ConstViewable>::Viewer>::view(
            &<Vec<u8> as ::vitrina::ConstViewable>::VIEWER,
            &self.tags,
        )
    }
    /// Returns the mutable view of `tags`.
    pub const fn tags_mut(&mut self) -> ::vitrina::ViewMut<'_, Vec<u8>> {
        <<Vec<
            u8,
        > as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
            &<Vec<u8> as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.tags,
        )
    }
    /// Returns the view of `nick`.
    pub const fn nick(&self) -> ::vitrina::View<'_, Option<String>> {
        <<Option<
            String,
        > as ::vitrina::ConstViewable>::Viewer>::view(
            &<Option<String> as ::vitrina::ConstViewable>::VIEWER,
            &self.nick,
        )
    }
    /// Returns the mutable view of `nick`.
    pub const fn nick_mut(&mut self) -> ::vitrina::ViewMut<'_, Option<String>> {
        <<Option<
            String,
        > as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
            &<Option<String> as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.nick,
        )
    }
    /// Returns the view of `id`.
    pub const fn id(&self) -> ::vitrina::View<'_, u64> {
        <<u64 as ::vitrina::ConstViewable>::Viewer>::view(
            &<u64 as ::vitrina::ConstViewable>::VIEWER,
            &self.id,
        )
    }
    /// Returns the mutable view of `id`.
    pub const fn id_mut(&mut self) -> ::vitrina::ViewMut<'_, u64> {
        <<u64 as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
            &<u64 as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.id,
        )
    }
}
