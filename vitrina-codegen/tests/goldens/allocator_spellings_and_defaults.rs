pub struct S<A: ::core::alloc::Allocator = ::std::alloc::Global> {
    fills: Vec<u32, A>,
    qualified: std::vec::Vec<u16, A>,
    maybe_list: Option<Vec<u8, A>>,
    boxed_slice: Box<[u32], A>,
    maybe_box: Option<Box<u64, A>>,
}
#[allow(rustdoc::all)]
impl<A: ::core::alloc::Allocator> S<A> {
    /// Creates a new instance.
    pub fn new(
        fills: Vec<u32, A>,
        qualified: std::vec::Vec<u16, A>,
        maybe_list: Option<Vec<u8, A>>,
        boxed_slice: Box<[u32], A>,
        maybe_box: Option<Box<u64, A>>,
    ) -> Self {
        Self {
            fills,
            qualified,
            maybe_list,
            boxed_slice,
            maybe_box,
        }
    }
    /// Returns the view of `fills`.
    pub const fn fills(&self) -> ::vitrina::View<'_, Vec<u32, A>> {
        <<Vec<
            u32,
            A,
        > as ::vitrina::ConstViewable>::Viewer>::view(
            &<Vec<u32, A> as ::vitrina::ConstViewable>::VIEWER,
            &self.fills,
        )
    }
    /// Returns the mutable view of `fills`.
    pub const fn fills_mut(&mut self) -> ::vitrina::ViewMut<'_, Vec<u32, A>> {
        <<Vec<
            u32,
            A,
        > as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
            &<Vec<u32, A> as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.fills,
        )
    }
    /// Returns the storage of `fills`, by reference.
    pub const fn fills_ref(&self) -> ::vitrina::Ref<'_, Vec<u32, A>> {
        <<Vec<
            u32,
            A,
        > as ::vitrina::ConstViewable>::Viewer>::view_ref(
            &<Vec<u32, A> as ::vitrina::ConstViewable>::VIEWER,
            &self.fills,
        )
    }
    /// Returns the storage of `fills`, by mutable reference.
    pub const fn fills_ref_mut(&mut self) -> ::vitrina::RefMut<'_, Vec<u32, A>> {
        <<Vec<
            u32,
            A,
        > as ::vitrina::ConstViewableMut>::ViewerMut>::view_ref_mut(
            &<Vec<u32, A> as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.fills,
        )
    }
    /// Takes `fills` out, leaving the default of its type.
    pub fn take_fills(&mut self) -> Vec<u32, A>
    where
        Vec<u32, A>: ::vitrina::__private::TakeDefault,
    {
        <Vec<u32, A> as ::vitrina::__private::TakeDefault>::take_default(&mut self.fills)
    }
    /// Replaces `fills` with `value`, returning the previous value.
    pub fn replace_fills(&mut self, __vitrina_value: Vec<u32, A>) -> Vec<u32, A> {
        ::core::mem::replace(&mut self.fills, __vitrina_value)
    }
    /// Returns the number of items in `fills`.
    pub fn fills_len(&self) -> ::core::primitive::usize
    where
        Vec<u32, A>: ::vitrina::Sequence,
    {
        <[::vitrina::Item<
            Vec<u32, A>,
        >]>::len(<Vec<u32, A> as ::vitrina::Sequence>::as_slice(&self.fills))
    }
    /// Appends `value` to `fills`.
    pub fn push_fill(
        &mut self,
        __vitrina_value: ::vitrina::Item<Vec<u32, A>>,
    ) -> &mut Self
    where
        Vec<u32, A>: ::vitrina::Sequence,
    {
        <Vec<u32, A> as ::vitrina::Sequence>::push(&mut self.fills, __vitrina_value);
        self
    }
    /// Appends `value` to `fills` and returns `self`.
    #[must_use]
    pub fn with_fill(mut self, __vitrina_value: ::vitrina::Item<Vec<u32, A>>) -> Self
    where
        Vec<u32, A>: ::vitrina::Sequence,
        Self: ::core::marker::Sized,
    {
        <Vec<u32, A> as ::vitrina::Sequence>::push(&mut self.fills, __vitrina_value);
        self
    }
    /// Appends every item of `iter` to `fills`.
    pub fn fills_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = ::vitrina::Item<Vec<u32, A>>,
        >,
    ) -> &mut Self
    where
        Vec<u32, A>: ::vitrina::Sequence,
    {
        <Vec<
            u32,
            A,
        > as ::vitrina::Sequence>::extend_from(&mut self.fills, __vitrina_iter);
        self
    }
    /// Inserts `value` into `fills` at `index`.
    pub fn insert_fill(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
        __vitrina_value: ::vitrina::Item<Vec<u32, A>>,
    ) -> &mut Self
    where
        Vec<u32, A>: ::vitrina::Sequence,
    {
        <Vec<
            u32,
            A,
        > as ::vitrina::Sequence>::insert(
            &mut self.fills,
            __vitrina_index,
            __vitrina_value,
        );
        self
    }
    /// Removes and returns the item of `fills` at `index`.
    pub fn remove_fill(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::vitrina::Item<Vec<u32, A>>
    where
        Vec<u32, A>: ::vitrina::Sequence,
    {
        <Vec<u32, A> as ::vitrina::Sequence>::remove(&mut self.fills, __vitrina_index)
    }
    /// Removes and returns the last item of `fills`, if any.
    pub fn pop_fill(&mut self) -> ::core::option::Option<::vitrina::Item<Vec<u32, A>>>
    where
        Vec<u32, A>: ::vitrina::Sequence,
    {
        <Vec<u32, A> as ::vitrina::Sequence>::pop(&mut self.fills)
    }
    /// Keeps only the items of `fills` for which `f` returns `true`.
    pub fn fills_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Item<Vec<u32, A>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        Vec<u32, A>: ::vitrina::Sequence,
    {
        <Vec<u32, A> as ::vitrina::Sequence>::retain(&mut self.fills, __vitrina_f);
        self
    }
    /// Shortens `fills` to at most `len` items.
    pub fn fills_truncate(
        &mut self,
        __vitrina_len: ::core::primitive::usize,
    ) -> &mut Self
    where
        Vec<u32, A>: ::vitrina::Sequence,
    {
        <Vec<u32, A> as ::vitrina::Sequence>::truncate(&mut self.fills, __vitrina_len);
        self
    }
    /// Returns the view of `qualified`.
    pub const fn qualified(&self) -> ::vitrina::View<'_, std::vec::Vec<u16, A>> {
        <<std::vec::Vec<
            u16,
            A,
        > as ::vitrina::ConstViewable>::Viewer>::view(
            &<std::vec::Vec<u16, A> as ::vitrina::ConstViewable>::VIEWER,
            &self.qualified,
        )
    }
    /// Returns the mutable view of `qualified`.
    pub const fn qualified_mut(
        &mut self,
    ) -> ::vitrina::ViewMut<'_, std::vec::Vec<u16, A>> {
        <<std::vec::Vec<
            u16,
            A,
        > as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
            &<std::vec::Vec<u16, A> as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.qualified,
        )
    }
    /// Takes `qualified` out, leaving the default of its type.
    pub fn take_qualified(&mut self) -> std::vec::Vec<u16, A>
    where
        std::vec::Vec<u16, A>: ::vitrina::__private::TakeDefault,
    {
        <std::vec::Vec<
            u16,
            A,
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.qualified)
    }
    /// Appends `value` to `qualified`.
    pub fn qualified_push(
        &mut self,
        __vitrina_value: ::vitrina::Item<std::vec::Vec<u16, A>>,
    ) -> &mut Self
    where
        std::vec::Vec<u16, A>: ::vitrina::Sequence,
    {
        <std::vec::Vec<
            u16,
            A,
        > as ::vitrina::Sequence>::push(&mut self.qualified, __vitrina_value);
        self
    }
    /// Appends every item of `iter` to `qualified`.
    pub fn qualified_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = ::vitrina::Item<std::vec::Vec<u16, A>>,
        >,
    ) -> &mut Self
    where
        std::vec::Vec<u16, A>: ::vitrina::Sequence,
    {
        <std::vec::Vec<
            u16,
            A,
        > as ::vitrina::Sequence>::extend_from(&mut self.qualified, __vitrina_iter);
        self
    }
    /// Inserts `value` into `qualified` at `index`.
    pub fn qualified_insert(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
        __vitrina_value: ::vitrina::Item<std::vec::Vec<u16, A>>,
    ) -> &mut Self
    where
        std::vec::Vec<u16, A>: ::vitrina::Sequence,
    {
        <std::vec::Vec<
            u16,
            A,
        > as ::vitrina::Sequence>::insert(
            &mut self.qualified,
            __vitrina_index,
            __vitrina_value,
        );
        self
    }
    /// Removes and returns the item of `qualified` at `index`.
    pub fn qualified_remove(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::vitrina::Item<std::vec::Vec<u16, A>>
    where
        std::vec::Vec<u16, A>: ::vitrina::Sequence,
    {
        <std::vec::Vec<
            u16,
            A,
        > as ::vitrina::Sequence>::remove(&mut self.qualified, __vitrina_index)
    }
    /// Removes and returns the last item of `qualified`, if any.
    pub fn qualified_pop(
        &mut self,
    ) -> ::core::option::Option<::vitrina::Item<std::vec::Vec<u16, A>>>
    where
        std::vec::Vec<u16, A>: ::vitrina::Sequence,
    {
        <std::vec::Vec<u16, A> as ::vitrina::Sequence>::pop(&mut self.qualified)
    }
    /// Keeps only the items of `qualified` for which `f` returns `true`.
    pub fn qualified_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Item<std::vec::Vec<u16, A>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        std::vec::Vec<u16, A>: ::vitrina::Sequence,
    {
        <std::vec::Vec<
            u16,
            A,
        > as ::vitrina::Sequence>::retain(&mut self.qualified, __vitrina_f);
        self
    }
    /// Shortens `qualified` to at most `len` items.
    pub fn qualified_truncate(
        &mut self,
        __vitrina_len: ::core::primitive::usize,
    ) -> &mut Self
    where
        std::vec::Vec<u16, A>: ::vitrina::Sequence,
    {
        <std::vec::Vec<
            u16,
            A,
        > as ::vitrina::Sequence>::truncate(&mut self.qualified, __vitrina_len);
        self
    }
    /// Returns the view of `maybe_list`.
    pub const fn maybe_list(&self) -> ::vitrina::View<'_, Option<Vec<u8, A>>> {
        <<Option<
            Vec<u8, A>,
        > as ::vitrina::ConstViewable>::Viewer>::view(
            &<Option<Vec<u8, A>> as ::vitrina::ConstViewable>::VIEWER,
            &self.maybe_list,
        )
    }
    /// Returns the mutable view of `maybe_list`.
    pub const fn maybe_list_mut(
        &mut self,
    ) -> ::vitrina::ViewMut<'_, Option<Vec<u8, A>>> {
        <<Option<
            Vec<u8, A>,
        > as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
            &<Option<Vec<u8, A>> as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.maybe_list,
        )
    }
    /// Returns `maybe_list` as an `Option` of a reference.
    pub const fn maybe_list_ref(
        &self,
    ) -> ::core::option::Option<&::vitrina::Inner<Option<Vec<u8, A>>>> {
        ::core::option::Option::as_ref(&self.maybe_list)
    }
    /// Applies `f` to `maybe_list` when present, returning `None` when absent.
    pub fn maybe_list_map<'__vitrina, __VitrinaR, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::option::Option<__VitrinaR>
    where
        Option<Vec<u8, A>>: ::vitrina::__private::OptionalSequenceOps,
        ::vitrina::__private::OptionalSequenceCol<Option<Vec<u8, A>>>: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina ::vitrina::__private::OptionalSequenceCol<Option<Vec<u8, A>>>,
        ) -> __VitrinaR,
    {
        <Option<
            Vec<u8, A>,
        > as ::vitrina::__private::OptionalSequenceOps>::map(
            &self.maybe_list,
            __vitrina_f,
        )
    }
    /// Applies `f` to `maybe_list` when present, or returns `default`.
    pub fn maybe_list_map_or<'__vitrina, __VitrinaR, __VitrinaF>(
        &'__vitrina self,
        __vitrina_default: __VitrinaR,
        __vitrina_f: __VitrinaF,
    ) -> __VitrinaR
    where
        Option<Vec<u8, A>>: ::vitrina::__private::OptionalSequenceOps,
        ::vitrina::__private::OptionalSequenceCol<Option<Vec<u8, A>>>: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina ::vitrina::__private::OptionalSequenceCol<Option<Vec<u8, A>>>,
        ) -> __VitrinaR,
    {
        <Option<
            Vec<u8, A>,
        > as ::vitrina::__private::OptionalSequenceOps>::map_or(
            &self.maybe_list,
            __vitrina_default,
            __vitrina_f,
        )
    }
    /// Applies `f` to `maybe_list` when present, or computes a fallback with `default`.
    pub fn maybe_list_map_or_else<'__vitrina, __VitrinaR, __VitrinaD, __VitrinaF>(
        &'__vitrina self,
        __vitrina_default: __VitrinaD,
        __vitrina_f: __VitrinaF,
    ) -> __VitrinaR
    where
        Option<Vec<u8, A>>: ::vitrina::__private::OptionalSequenceOps,
        ::vitrina::__private::OptionalSequenceCol<Option<Vec<u8, A>>>: '__vitrina,
        __VitrinaD: ::core::ops::FnOnce() -> __VitrinaR,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina ::vitrina::__private::OptionalSequenceCol<Option<Vec<u8, A>>>,
        ) -> __VitrinaR,
    {
        <Option<
            Vec<u8, A>,
        > as ::vitrina::__private::OptionalSequenceOps>::map_or_else(
            &self.maybe_list,
            __vitrina_default,
            __vitrina_f,
        )
    }
    /// Returns whether `maybe_list` is present and satisfies `f`.
    pub fn maybe_list_is_some_and<'__vitrina, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::primitive::bool
    where
        Option<Vec<u8, A>>: ::vitrina::__private::OptionalSequenceOps,
        ::vitrina::__private::OptionalSequenceCol<Option<Vec<u8, A>>>: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina ::vitrina::__private::OptionalSequenceCol<Option<Vec<u8, A>>>,
        ) -> ::core::primitive::bool,
    {
        <Option<
            Vec<u8, A>,
        > as ::vitrina::__private::OptionalSequenceOps>::is_some_and(
            &self.maybe_list,
            __vitrina_f,
        )
    }
    /// Returns whether `maybe_list` is absent or satisfies `f`.
    pub fn maybe_list_is_none_or<'__vitrina, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::primitive::bool
    where
        Option<Vec<u8, A>>: ::vitrina::__private::OptionalSequenceOps,
        ::vitrina::__private::OptionalSequenceCol<Option<Vec<u8, A>>>: '__vitrina,
        __VitrinaF: ::core::ops::FnOnce(
            &'__vitrina ::vitrina::__private::OptionalSequenceCol<Option<Vec<u8, A>>>,
        ) -> ::core::primitive::bool,
    {
        <Option<
            Vec<u8, A>,
        > as ::vitrina::__private::OptionalSequenceOps>::is_none_or(
            &self.maybe_list,
            __vitrina_f,
        )
    }
    /// Maps every element of `maybe_list` with `f` into `B`, preserving `None` vs `Some`.
    pub fn maybe_list_map_into<'__vitrina, __VitrinaB, __VitrinaU, __VitrinaF>(
        &'__vitrina self,
        __vitrina_f: __VitrinaF,
    ) -> ::core::option::Option<__VitrinaB>
    where
        Option<Vec<u8, A>>: ::vitrina::__private::OptionalSequenceOps,
        ::vitrina::__private::OptionalSequenceCol<Option<Vec<u8, A>>>: '__vitrina,
        ::vitrina::__private::OptionalSequenceItem<Option<Vec<u8, A>>>: '__vitrina,
        __VitrinaF: ::core::ops::FnMut(
            &'__vitrina ::vitrina::__private::OptionalSequenceItem<Option<Vec<u8, A>>>,
        ) -> __VitrinaU,
        __VitrinaB: ::core::iter::FromIterator<__VitrinaU>,
    {
        <Option<
            Vec<u8, A>,
        > as ::vitrina::__private::OptionalSequenceOps>::map_into(
            &self.maybe_list,
            __vitrina_f,
        )
    }
    /// Returns `maybe_list` as a slice, or an empty slice when absent.
    pub fn maybe_list_or_empty(
        &self,
    ) -> &[::vitrina::__private::OptionalSequenceItem<Option<Vec<u8, A>>>]
    where
        Option<Vec<u8, A>>: ::vitrina::__private::OptionalSequenceOps,
    {
        <Option<
            Vec<u8, A>,
        > as ::vitrina::__private::OptionalSequenceOps>::or_empty(&self.maybe_list)
    }
    /// Borrows `maybe_list` when present, or returns `None`.
    pub fn maybe_list_as_deref(
        &self,
    ) -> ::core::option::Option<
        &[::vitrina::__private::OptionalSequenceItem<Option<Vec<u8, A>>>],
    >
    where
        Option<Vec<u8, A>>: ::vitrina::__private::OptionalSequenceOps,
    {
        <Option<
            Vec<u8, A>,
        > as ::vitrina::__private::OptionalSequenceOps>::as_deref(&self.maybe_list)
    }
    /// Inserts the collection computed by `f` into `maybe_list` if absent and returns a mutable borrow.
    pub fn maybe_list_or_insert_with<__VitrinaF>(
        &mut self,
        __vitrina_f: __VitrinaF,
    ) -> &mut ::vitrina::__private::OptionalSequenceCol<Option<Vec<u8, A>>>
    where
        Option<Vec<u8, A>>: ::vitrina::__private::OptionalSequenceOps,
        __VitrinaF: ::core::ops::FnOnce(
        ) -> ::vitrina::__private::OptionalSequenceCol<Option<Vec<u8, A>>>,
    {
        <Option<
            Vec<u8, A>,
        > as ::vitrina::__private::OptionalSequenceOps>::or_insert_with(
            &mut self.maybe_list,
            __vitrina_f,
        )
    }
    /// Returns whether `maybe_list` is absent or empty.
    pub fn maybe_list_is_none_or_empty(&self) -> ::core::primitive::bool
    where
        Option<Vec<u8, A>>: ::vitrina::__private::OptionalSequenceOps,
    {
        <Option<
            Vec<u8, A>,
        > as ::vitrina::__private::OptionalSequenceOps>::is_none_or_empty(
            &self.maybe_list,
        )
    }
    /// Replaces `maybe_list` with `Some(new)` and returns the previous value.
    pub fn maybe_list_replace(
        &mut self,
        __vitrina_new: ::vitrina::__private::OptionalSequenceCol<Option<Vec<u8, A>>>,
    ) -> ::core::option::Option<
        ::vitrina::__private::OptionalSequenceCol<Option<Vec<u8, A>>>,
    >
    where
        Option<Vec<u8, A>>: ::vitrina::__private::OptionalSequenceOps,
    {
        <Option<
            Vec<u8, A>,
        > as ::vitrina::__private::OptionalSequenceOps>::replace(
            &mut self.maybe_list,
            __vitrina_new,
        )
    }
    /// Returns the view of `boxed_slice`.
    pub const fn boxed_slice(&self) -> ::vitrina::View<'_, Box<[u32], A>> {
        <<Box<
            [u32],
            A,
        > as ::vitrina::ConstViewable>::Viewer>::view(
            &<Box<[u32], A> as ::vitrina::ConstViewable>::VIEWER,
            &self.boxed_slice,
        )
    }
    /// Returns the mutable view of `boxed_slice`.
    pub const fn boxed_slice_mut(&mut self) -> ::vitrina::ViewMut<'_, Box<[u32], A>> {
        <<Box<
            [u32],
            A,
        > as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
            &<Box<[u32], A> as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.boxed_slice,
        )
    }
    /// Replaces `boxed_slice` with `value`, returning the previous value.
    pub fn replace_boxed_slice(
        &mut self,
        __vitrina_value: Box<[u32], A>,
    ) -> Box<[u32], A> {
        ::core::mem::replace(&mut self.boxed_slice, __vitrina_value)
    }
    /// Returns the view of `maybe_box`.
    pub const fn maybe_box(&self) -> ::vitrina::View<'_, Option<Box<u64, A>>> {
        <<Option<
            Box<u64, A>,
        > as ::vitrina::ConstViewable>::Viewer>::view(
            &<Option<Box<u64, A>> as ::vitrina::ConstViewable>::VIEWER,
            &self.maybe_box,
        )
    }
    /// Returns the mutable view of `maybe_box`.
    pub const fn maybe_box_mut(
        &mut self,
    ) -> ::vitrina::ViewMut<'_, Option<Box<u64, A>>> {
        <<Option<
            Box<u64, A>,
        > as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
            &<Option<Box<u64, A>> as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.maybe_box,
        )
    }
    /// Returns `maybe_box` as an `Option` of a reference.
    pub const fn maybe_box_ref(
        &self,
    ) -> ::core::option::Option<&::vitrina::Inner<Option<Box<u64, A>>>> {
        ::core::option::Option::as_ref(&self.maybe_box)
    }
}
