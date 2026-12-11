pub struct S {
    label: Option<String>,
}
impl S {
    /// Returns the pinned view of `label`.
    #[allow(clippy::unnecessary_unwrap)]
    pub const fn label(&self) -> ::core::option::Option<&str> {
        ::vitrina::__private::__assert_optional::<Option<String>>();
        if ::core::option::Option::is_some(&self.label) {
            ::core::option::Option::Some(
                projected_inner(
                    ::core::option::Option::unwrap(
                        ::core::option::Option::as_ref(&self.label),
                    ),
                ),
            )
        } else {
            ::core::option::Option::None
        }
    }
    /// Returns the pinned mutable view of `label`.
    #[allow(clippy::unnecessary_unwrap)]
    pub const fn label_mut(&mut self) -> ::core::option::Option<&mut str> {
        ::vitrina::__private::__assert_optional::<Option<String>>();
        if ::core::option::Option::is_some(&self.label) {
            ::core::option::Option::Some(
                projected_inner_mut(
                    ::core::option::Option::unwrap(
                        ::core::option::Option::as_mut(&mut self.label),
                    ),
                ),
            )
        } else {
            ::core::option::Option::None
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
