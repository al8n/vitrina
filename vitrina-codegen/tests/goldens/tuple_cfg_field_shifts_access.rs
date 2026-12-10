pub struct S(
    #[cfg(any())]
    u8,
    #[cfg_attr(any(), cfg(any()))]
    u16,
    Option<String>,
    Vec<u32>,
    bool,
);
impl S {
    /// Creates a new instance.
    pub fn new(
        #[cfg(any())]
        __vitrina_lead: u8,
        #[cfg(any(not(any()), any()))]
        __vitrina_mid: u16,
        __vitrina_label: Option<String>,
        __vitrina_items: Vec<u32>,
        __vitrina_flag: bool,
    ) -> Self {
        Self(
            #[cfg(any())]
            __vitrina_lead,
            #[cfg(any(not(any()), any()))]
            __vitrina_mid,
            __vitrina_label,
            __vitrina_items,
            __vitrina_flag,
        )
    }
    #[cfg(any())]
    /// Returns the view of `lead`.
    pub fn lead(&self) -> ::vitrina::View<'_, u8> {
        <u8 as ::vitrina::Viewable>::view(&self.0)
    }
    #[cfg(any(not(any()), any()))]
    /// Returns the view of `mid`.
    pub const fn mid(&self) -> ::vitrina::View<'_, u16> {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(any()))]
            () => {
                <<u16 as ::vitrina::ConstViewable>::Viewer>::view(
                    &<u16 as ::vitrina::ConstViewable>::VIEWER,
                    &self.0,
                )
            }
            #[cfg(any())]
            () => {
                <<u16 as ::vitrina::ConstViewable>::Viewer>::view(
                    &<u16 as ::vitrina::ConstViewable>::VIEWER,
                    &self.1,
                )
            }
        }
    }
    #[cfg(any(not(any()), any()))]
    /// Returns the mutable view of `mid`.
    pub const fn mid_mut(&mut self) -> ::vitrina::ViewMut<'_, u16> {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(any()))]
            () => {
                <<u16 as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
                    &<u16 as ::vitrina::ConstViewableMut>::VIEWER_MUT,
                    &mut self.0,
                )
            }
            #[cfg(any())]
            () => {
                <<u16 as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
                    &<u16 as ::vitrina::ConstViewableMut>::VIEWER_MUT,
                    &mut self.1,
                )
            }
        }
    }
    #[cfg(any(not(any()), any()))]
    /// Returns `mid` by value, consuming `self`.
    pub fn into_mid(self) -> u16 {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(any()))]
            () => self.0,
            #[cfg(any())]
            () => self.1,
        }
    }
    #[cfg(any(not(any()), any()))]
    /// Sets `mid`.
    pub const fn set_mid(&mut self, __vitrina_value: u16) -> &mut Self {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(any()))]
            () => {
                self.0 = __vitrina_value;
            }
            #[cfg(any())]
            () => {
                self.1 = __vitrina_value;
            }
        }
        self
    }
    #[cfg(any(not(any()), any()))]
    /// Sets `mid` and returns `self`.
    #[must_use]
    pub const fn with_mid(mut self, __vitrina_value: u16) -> Self {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(any()))]
            () => {
                self.0 = __vitrina_value;
            }
            #[cfg(any())]
            () => {
                self.1 = __vitrina_value;
            }
        }
        self
    }
    /// Returns the pinned view of `label`.
    #[allow(clippy::unnecessary_unwrap)]
    pub const fn label(&self) -> ::core::option::Option<&str> {
        ::vitrina::__private::__assert_optional::<Option<String>>();
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(all(not(any()), not(any(not(any()), any()))))]
            () => {
                if ::core::option::Option::is_some(&self.0) {
                    ::core::option::Option::Some(
                        String::as_str(
                            ::core::option::Option::unwrap(
                                ::core::option::Option::as_ref(&self.0),
                            ),
                        ),
                    )
                } else {
                    ::core::option::Option::None
                }
            }
            #[cfg(
                any(
                    all(any(), not(any(not(any()), any()))),
                    all(not(any()), any(not(any()), any()))
                )
            )]
            () => {
                if ::core::option::Option::is_some(&self.1) {
                    ::core::option::Option::Some(
                        String::as_str(
                            ::core::option::Option::unwrap(
                                ::core::option::Option::as_ref(&self.1),
                            ),
                        ),
                    )
                } else {
                    ::core::option::Option::None
                }
            }
            #[cfg(all(any(), any(not(any()), any())))]
            () => {
                if ::core::option::Option::is_some(&self.2) {
                    ::core::option::Option::Some(
                        String::as_str(
                            ::core::option::Option::unwrap(
                                ::core::option::Option::as_ref(&self.2),
                            ),
                        ),
                    )
                } else {
                    ::core::option::Option::None
                }
            }
        }
    }
    /// Returns `label` as an `Option` of a reference.
    pub const fn label_ref(
        &self,
    ) -> ::core::option::Option<&::vitrina::Inner<Option<String>>> {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(all(not(any()), not(any(not(any()), any()))))]
            () => ::core::option::Option::as_ref(&self.0),
            #[cfg(
                any(
                    all(any(), not(any(not(any()), any()))),
                    all(not(any()), any(not(any()), any()))
                )
            )]
            () => ::core::option::Option::as_ref(&self.1),
            #[cfg(all(any(), any(not(any()), any())))]
            () => ::core::option::Option::as_ref(&self.2),
        }
    }
    /// Returns `label` as an `Option` of a mutable reference.
    pub const fn label_ref_mut(
        &mut self,
    ) -> ::core::option::Option<&mut ::vitrina::Inner<Option<String>>> {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(all(not(any()), not(any(not(any()), any()))))]
            () => ::core::option::Option::as_mut(&mut self.0),
            #[cfg(
                any(
                    all(any(), not(any(not(any()), any()))),
                    all(not(any()), any(not(any()), any()))
                )
            )]
            () => ::core::option::Option::as_mut(&mut self.1),
            #[cfg(all(any(), any(not(any()), any())))]
            () => ::core::option::Option::as_mut(&mut self.2),
        }
    }
    /// Returns the view of `items`.
    pub const fn items(&self) -> ::vitrina::View<'_, Vec<u32>> {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(all(not(any()), not(any(not(any()), any()))))]
            () => {
                <<Vec<
                    u32,
                > as ::vitrina::ConstViewable>::Viewer>::view(
                    &<Vec<u32> as ::vitrina::ConstViewable>::VIEWER,
                    &self.1,
                )
            }
            #[cfg(
                any(
                    all(any(), not(any(not(any()), any()))),
                    all(not(any()), any(not(any()), any()))
                )
            )]
            () => {
                <<Vec<
                    u32,
                > as ::vitrina::ConstViewable>::Viewer>::view(
                    &<Vec<u32> as ::vitrina::ConstViewable>::VIEWER,
                    &self.2,
                )
            }
            #[cfg(all(any(), any(not(any()), any())))]
            () => {
                <<Vec<
                    u32,
                > as ::vitrina::ConstViewable>::Viewer>::view(
                    &<Vec<u32> as ::vitrina::ConstViewable>::VIEWER,
                    &self.3,
                )
            }
        }
    }
    /// Takes `items` out, leaving its default value.
    pub fn take_items(&mut self) -> Vec<u32> {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(all(not(any()), not(any(not(any()), any()))))]
            () => ::core::mem::take(&mut self.1),
            #[cfg(
                any(
                    all(any(), not(any(not(any()), any()))),
                    all(not(any()), any(not(any()), any()))
                )
            )]
            () => ::core::mem::take(&mut self.2),
            #[cfg(all(any(), any(not(any()), any())))]
            () => ::core::mem::take(&mut self.3),
        }
    }
    /// Appends `value` to `items`.
    pub fn push_item(
        &mut self,
        __vitrina_value: ::vitrina::Item<Vec<u32>>,
    ) -> &mut Self {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(all(not(any()), not(any(not(any()), any()))))]
            () => {
                <Vec<u32> as ::vitrina::Sequence>::push(&mut self.1, __vitrina_value);
            }
            #[cfg(
                any(
                    all(any(), not(any(not(any()), any()))),
                    all(not(any()), any(not(any()), any()))
                )
            )]
            () => {
                <Vec<u32> as ::vitrina::Sequence>::push(&mut self.2, __vitrina_value);
            }
            #[cfg(all(any(), any(not(any()), any())))]
            () => {
                <Vec<u32> as ::vitrina::Sequence>::push(&mut self.3, __vitrina_value);
            }
        }
        self
    }
    /// Appends `value` to `items` and returns `self`.
    #[must_use]
    pub fn with_item(mut self, __vitrina_value: ::vitrina::Item<Vec<u32>>) -> Self {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(all(not(any()), not(any(not(any()), any()))))]
            () => {
                <Vec<u32> as ::vitrina::Sequence>::push(&mut self.1, __vitrina_value);
            }
            #[cfg(
                any(
                    all(any(), not(any(not(any()), any()))),
                    all(not(any()), any(not(any()), any()))
                )
            )]
            () => {
                <Vec<u32> as ::vitrina::Sequence>::push(&mut self.2, __vitrina_value);
            }
            #[cfg(all(any(), any(not(any()), any())))]
            () => {
                <Vec<u32> as ::vitrina::Sequence>::push(&mut self.3, __vitrina_value);
            }
        }
        self
    }
    /// Appends every item of `iter` to `items`.
    pub fn items_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = ::vitrina::Item<Vec<u32>>>,
    ) -> &mut Self {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(all(not(any()), not(any(not(any()), any()))))]
            () => {
                <Vec<
                    u32,
                > as ::vitrina::Sequence>::extend_from(&mut self.1, __vitrina_iter);
            }
            #[cfg(
                any(
                    all(any(), not(any(not(any()), any()))),
                    all(not(any()), any(not(any()), any()))
                )
            )]
            () => {
                <Vec<
                    u32,
                > as ::vitrina::Sequence>::extend_from(&mut self.2, __vitrina_iter);
            }
            #[cfg(all(any(), any(not(any()), any())))]
            () => {
                <Vec<
                    u32,
                > as ::vitrina::Sequence>::extend_from(&mut self.3, __vitrina_iter);
            }
        }
        self
    }
    /// Inserts `value` into `items` at `index`.
    pub fn insert_item(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
        __vitrina_value: ::vitrina::Item<Vec<u32>>,
    ) -> &mut Self {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(all(not(any()), not(any(not(any()), any()))))]
            () => {
                <Vec<
                    u32,
                > as ::vitrina::Sequence>::insert(
                    &mut self.1,
                    __vitrina_index,
                    __vitrina_value,
                );
            }
            #[cfg(
                any(
                    all(any(), not(any(not(any()), any()))),
                    all(not(any()), any(not(any()), any()))
                )
            )]
            () => {
                <Vec<
                    u32,
                > as ::vitrina::Sequence>::insert(
                    &mut self.2,
                    __vitrina_index,
                    __vitrina_value,
                );
            }
            #[cfg(all(any(), any(not(any()), any())))]
            () => {
                <Vec<
                    u32,
                > as ::vitrina::Sequence>::insert(
                    &mut self.3,
                    __vitrina_index,
                    __vitrina_value,
                );
            }
        }
        self
    }
    /// Removes and returns the item of `items` at `index`.
    pub fn remove_item(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::vitrina::Item<Vec<u32>> {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(all(not(any()), not(any(not(any()), any()))))]
            () => <Vec<u32> as ::vitrina::Sequence>::remove(&mut self.1, __vitrina_index),
            #[cfg(
                any(
                    all(any(), not(any(not(any()), any()))),
                    all(not(any()), any(not(any()), any()))
                )
            )]
            () => <Vec<u32> as ::vitrina::Sequence>::remove(&mut self.2, __vitrina_index),
            #[cfg(all(any(), any(not(any()), any())))]
            () => <Vec<u32> as ::vitrina::Sequence>::remove(&mut self.3, __vitrina_index),
        }
    }
    /// Removes and returns the last item of `items`, if any.
    pub fn pop_item(&mut self) -> ::core::option::Option<::vitrina::Item<Vec<u32>>> {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(all(not(any()), not(any(not(any()), any()))))]
            () => <Vec<u32> as ::vitrina::Sequence>::pop(&mut self.1),
            #[cfg(
                any(
                    all(any(), not(any(not(any()), any()))),
                    all(not(any()), any(not(any()), any()))
                )
            )]
            () => <Vec<u32> as ::vitrina::Sequence>::pop(&mut self.2),
            #[cfg(all(any(), any(not(any()), any())))]
            () => <Vec<u32> as ::vitrina::Sequence>::pop(&mut self.3),
        }
    }
    /// Keeps only the items of `items` for which `f` returns `true`.
    pub fn items_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Item<Vec<u32>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(all(not(any()), not(any(not(any()), any()))))]
            () => {
                <Vec<u32> as ::vitrina::Sequence>::retain(&mut self.1, __vitrina_f);
            }
            #[cfg(
                any(
                    all(any(), not(any(not(any()), any()))),
                    all(not(any()), any(not(any()), any()))
                )
            )]
            () => {
                <Vec<u32> as ::vitrina::Sequence>::retain(&mut self.2, __vitrina_f);
            }
            #[cfg(all(any(), any(not(any()), any())))]
            () => {
                <Vec<u32> as ::vitrina::Sequence>::retain(&mut self.3, __vitrina_f);
            }
        }
        self
    }
    /// Shortens `items` to at most `len` items.
    pub fn items_truncate(
        &mut self,
        __vitrina_len: ::core::primitive::usize,
    ) -> &mut Self {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(all(not(any()), not(any(not(any()), any()))))]
            () => {
                <Vec<u32> as ::vitrina::Sequence>::truncate(&mut self.1, __vitrina_len);
            }
            #[cfg(
                any(
                    all(any(), not(any(not(any()), any()))),
                    all(not(any()), any(not(any()), any()))
                )
            )]
            () => {
                <Vec<u32> as ::vitrina::Sequence>::truncate(&mut self.2, __vitrina_len);
            }
            #[cfg(all(any(), any(not(any()), any())))]
            () => {
                <Vec<u32> as ::vitrina::Sequence>::truncate(&mut self.3, __vitrina_len);
            }
        }
        self
    }
    /// Flips `flag`.
    pub const fn toggle_flag(&mut self) -> &mut Self {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(all(not(any()), not(any(not(any()), any()))))]
            () => {
                let __vitrina_prev: ::core::primitive::bool = self.2;
                self.2 = !__vitrina_prev;
            }
            #[cfg(
                any(
                    all(any(), not(any(not(any()), any()))),
                    all(not(any()), any(not(any()), any()))
                )
            )]
            () => {
                let __vitrina_prev: ::core::primitive::bool = self.3;
                self.3 = !__vitrina_prev;
            }
            #[cfg(all(any(), any(not(any()), any())))]
            () => {
                let __vitrina_prev: ::core::primitive::bool = self.4;
                self.4 = !__vitrina_prev;
            }
        }
        self
    }
}
