pub struct S {
    nick: Option<String>,
    stated: Option<String>,
    foreign: Option<Foreign>,
    plain: Option<String>,
}
impl S {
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
    /// Returns `nick` as an `Option` of a reference.
    pub const fn nick_ref(
        &self,
    ) -> ::core::option::Option<&::vitrina::Inner<Option<String>>> {
        ::core::option::Option::as_ref(&self.nick)
    }
    /// Returns `nick` as an `Option` of a mutable reference.
    pub const fn nick_ref_mut(
        &mut self,
    ) -> ::core::option::Option<&mut ::vitrina::Inner<Option<String>>> {
        ::core::option::Option::as_mut(&mut self.nick)
    }
    /// Returns the view of `stated`.
    pub fn stated(&self) -> ::vitrina::View<'_, Option<String>> {
        <Option<String> as ::vitrina::Viewable>::view(&self.stated)
    }
    /// Returns `stated` as an `Option` of a reference.
    pub const fn stated_ref(&self) -> ::core::option::Option<&String> {
        ::vitrina::__private::__assert_optional::<Option<String>>();
        ::core::option::Option::as_ref(&self.stated)
    }
    /// Returns `stated` as an `Option` of a mutable reference.
    pub const fn stated_ref_mut(&mut self) -> ::core::option::Option<&mut String> {
        ::vitrina::__private::__assert_optional::<Option<String>>();
        ::core::option::Option::as_mut(&mut self.stated)
    }
    /// Returns `foreign` as an `Option` of a reference.
    pub const fn foreign_ref(
        &self,
    ) -> ::core::option::Option<&::vitrina::Inner<Option<Foreign>>> {
        ::core::option::Option::as_ref(&self.foreign)
    }
    /// Returns `foreign` as an `Option` of a mutable reference.
    pub const fn foreign_ref_mut(
        &mut self,
    ) -> ::core::option::Option<&mut ::vitrina::Inner<Option<Foreign>>> {
        ::core::option::Option::as_mut(&mut self.foreign)
    }
    /// Returns the view of `plain`.
    pub fn plain(&self) -> ::vitrina::View<'_, Option<String>> {
        <Option<String> as ::vitrina::Viewable>::view(&self.plain)
    }
    /// Returns `plain` as an `Option` of a reference.
    pub fn plain_ref(
        &self,
    ) -> ::core::option::Option<&::vitrina::Inner<Option<String>>> {
        ::core::option::Option::as_ref(&self.plain)
    }
    /// Returns `plain` as an `Option` of a mutable reference.
    pub const fn plain_ref_mut(
        &mut self,
    ) -> ::core::option::Option<&mut ::vitrina::Inner<Option<String>>> {
        ::core::option::Option::as_mut(&mut self.plain)
    }
}
