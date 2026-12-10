pub struct S {
    label: Option<String>,
}
impl S {
    /// Returns the pinned view of `label`.
    #[allow(clippy::manual_map)]
    pub const fn label(&self) -> ::core::option::Option<&str> {
        ::vitrina::__private::__assert_optional::<Option<String>>();
        match self.label {
            ::core::option::Option::Some(ref __vitrina_inner_) => {
                ::core::option::Option::Some(__vitrina_inner(__vitrina_inner_))
            }
            ::core::option::Option::None => ::core::option::Option::None,
        }
    }
    /// Returns the pinned mutable view of `label`.
    #[allow(clippy::manual_map)]
    pub const fn label_mut(&mut self) -> ::core::option::Option<&mut str> {
        ::vitrina::__private::__assert_optional::<Option<String>>();
        match self.label {
            ::core::option::Option::Some(ref mut __vitrina_inner) => {
                ::core::option::Option::Some(__vitrina_inner_mut(__vitrina_inner))
            }
            ::core::option::Option::None => ::core::option::Option::None,
        }
    }
    /// Returns `label` as an `Option` of a reference.
    pub const fn label_ref(
        &self,
    ) -> ::core::option::Option<&::vitrina::Inner<Option<String>>> {
        ::core::option::Option::as_ref(&self.label)
    }
    /// Returns `label` as an `Option` of a mutable reference.
    pub const fn label_ref_mut(
        &mut self,
    ) -> ::core::option::Option<&mut ::vitrina::Inner<Option<String>>> {
        ::core::option::Option::as_mut(&mut self.label)
    }
}
