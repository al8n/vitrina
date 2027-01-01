pub struct S {
    name: ::std::string::String,
    tags: ::std::vec::Vec<u8>,
    nick: ::core::option::Option<::std::string::String>,
    id: u64,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns the view of `name`.
    pub const fn name(&self) -> ::vitrina::View<'_, ::std::string::String> {
        <<::std::string::String as ::vitrina::ConstViewable>::Viewer>::view(
            &<::std::string::String as ::vitrina::ConstViewable>::VIEWER,
            &self.name,
        )
    }
    /// Returns the mutable view of `name`.
    pub const fn name_mut(&mut self) -> ::vitrina::ViewMut<'_, ::std::string::String> {
        <<::std::string::String as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
            &<::std::string::String as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.name,
        )
    }
    /// Returns the storage of `name`, by reference.
    pub fn name_ref(&self) -> ::vitrina::Ref<'_, ::std::string::String> {
        <::std::string::String as ::vitrina::Viewable>::view_ref(&self.name)
    }
    /// Returns the storage of `name`, by mutable reference.
    pub fn name_ref_mut(&mut self) -> ::vitrina::RefMut<'_, ::std::string::String> {
        <::std::string::String as ::vitrina::ViewableMut>::view_ref_mut(&mut self.name)
    }
    /// Returns `name` by value, consuming `self`.
    pub fn into_name(self) -> ::std::string::String {
        self.name
    }
    /// Returns the view of `tags`.
    pub const fn tags(&self) -> ::vitrina::View<'_, ::std::vec::Vec<u8>> {
        <<::std::vec::Vec<
            u8,
        > as ::vitrina::ConstViewable>::Viewer>::view(
            &<::std::vec::Vec<u8> as ::vitrina::ConstViewable>::VIEWER,
            &self.tags,
        )
    }
    /// Returns the mutable view of `tags`.
    pub const fn tags_mut(&mut self) -> ::vitrina::ViewMut<'_, ::std::vec::Vec<u8>> {
        <<::std::vec::Vec<
            u8,
        > as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
            &<::std::vec::Vec<u8> as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.tags,
        )
    }
    /// Returns the storage of `tags`, by reference.
    pub fn tags_ref(&self) -> ::vitrina::Ref<'_, ::std::vec::Vec<u8>> {
        <::std::vec::Vec<u8> as ::vitrina::Viewable>::view_ref(&self.tags)
    }
    /// Returns the storage of `tags`, by mutable reference.
    pub fn tags_ref_mut(&mut self) -> ::vitrina::RefMut<'_, ::std::vec::Vec<u8>> {
        <::std::vec::Vec<u8> as ::vitrina::ViewableMut>::view_ref_mut(&mut self.tags)
    }
    /// Returns `tags` by value, consuming `self`.
    pub fn into_tags(self) -> ::std::vec::Vec<u8> {
        self.tags
    }
    /// Returns the view of `nick`.
    pub const fn nick(
        &self,
    ) -> ::vitrina::View<'_, ::core::option::Option<::std::string::String>> {
        <<::core::option::Option<
            ::std::string::String,
        > as ::vitrina::ConstViewable>::Viewer>::view(
            &<::core::option::Option<
                ::std::string::String,
            > as ::vitrina::ConstViewable>::VIEWER,
            &self.nick,
        )
    }
    /// Returns the mutable view of `nick`.
    pub const fn nick_mut(
        &mut self,
    ) -> ::vitrina::ViewMut<'_, ::core::option::Option<::std::string::String>> {
        <<::core::option::Option<
            ::std::string::String,
        > as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
            &<::core::option::Option<
                ::std::string::String,
            > as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.nick,
        )
    }
    /// Returns the storage of `nick`, by reference.
    pub fn nick_ref(
        &self,
    ) -> ::vitrina::Ref<'_, ::core::option::Option<::std::string::String>> {
        <::core::option::Option<
            ::std::string::String,
        > as ::vitrina::Viewable>::view_ref(&self.nick)
    }
    /// Returns the storage of `nick`, by mutable reference.
    pub fn nick_ref_mut(
        &mut self,
    ) -> ::vitrina::RefMut<'_, ::core::option::Option<::std::string::String>> {
        <::core::option::Option<
            ::std::string::String,
        > as ::vitrina::ViewableMut>::view_ref_mut(&mut self.nick)
    }
    /// Returns `nick` by value, consuming `self`.
    pub fn into_nick(self) -> ::core::option::Option<::std::string::String> {
        self.nick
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
    /// Returns the storage of `id`, by reference.
    pub fn id_ref(&self) -> ::vitrina::Ref<'_, u64> {
        <u64 as ::vitrina::Viewable>::view_ref(&self.id)
    }
    /// Returns the storage of `id`, by mutable reference.
    pub fn id_ref_mut(&mut self) -> ::vitrina::RefMut<'_, u64> {
        <u64 as ::vitrina::ViewableMut>::view_ref_mut(&mut self.id)
    }
    /// Returns `id` by value, consuming `self`.
    pub fn into_id(self) -> u64 {
        self.id
    }
}
