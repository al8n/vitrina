pub struct Renamed<Alloc: ::core::alloc::Allocator = ::std::alloc::Global> {
    items: Vec<u32, Alloc>,
}
#[allow(rustdoc::all)]
impl<Alloc: ::core::alloc::Allocator> Renamed<Alloc> {
    /// Creates a new instance.
    pub fn new(items: Vec<u32, Alloc>) -> Self {
        Self { items }
    }
    /// Returns the view of `items`.
    pub fn items(&self) -> ::vitrina::View<'_, Vec<u32, Alloc>>
    where
        Vec<u32, Alloc>: ::vitrina::Viewable,
    {
        <Vec<u32, Alloc> as ::vitrina::Viewable>::view(&self.items)
    }
    /// Takes `items` out, leaving the default of its type.
    pub fn take_items(&mut self) -> Vec<u32, Alloc>
    where
        Vec<u32, Alloc>: ::vitrina::__private::TakeDefault,
    {
        <Vec<
            u32,
            Alloc,
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.items)
    }
    /// Replaces `items` with `value`, returning the previous value.
    pub fn replace_items(
        &mut self,
        __vitrina_value: Vec<u32, Alloc>,
    ) -> Vec<u32, Alloc> {
        ::core::mem::replace(&mut self.items, __vitrina_value)
    }
    /// Appends `value` to `items`.
    pub fn push_item(
        &mut self,
        __vitrina_value: ::vitrina::Item<Vec<u32, Alloc>>,
    ) -> &mut Self
    where
        Vec<u32, Alloc>: ::vitrina::Sequence,
    {
        <Vec<u32, Alloc> as ::vitrina::Sequence>::push(&mut self.items, __vitrina_value);
        self
    }
    /// Appends `value` to `items` and returns `self`.
    #[must_use]
    pub fn with_item(mut self, __vitrina_value: ::vitrina::Item<Vec<u32, Alloc>>) -> Self
    where
        Vec<u32, Alloc>: ::vitrina::Sequence,
        Self: ::core::marker::Sized,
    {
        <Vec<u32, Alloc> as ::vitrina::Sequence>::push(&mut self.items, __vitrina_value);
        self
    }
    /// Appends every item of `iter` to `items`.
    pub fn items_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = ::vitrina::Item<Vec<u32, Alloc>>,
        >,
    ) -> &mut Self
    where
        Vec<u32, Alloc>: ::vitrina::Sequence,
    {
        <Vec<
            u32,
            Alloc,
        > as ::vitrina::Sequence>::extend_from(&mut self.items, __vitrina_iter);
        self
    }
    /// Inserts `value` into `items` at `index`.
    pub fn insert_item(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
        __vitrina_value: ::vitrina::Item<Vec<u32, Alloc>>,
    ) -> &mut Self
    where
        Vec<u32, Alloc>: ::vitrina::Sequence,
    {
        <Vec<
            u32,
            Alloc,
        > as ::vitrina::Sequence>::insert(
            &mut self.items,
            __vitrina_index,
            __vitrina_value,
        );
        self
    }
    /// Removes and returns the item of `items` at `index`.
    pub fn remove_item(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::vitrina::Item<Vec<u32, Alloc>>
    where
        Vec<u32, Alloc>: ::vitrina::Sequence,
    {
        <Vec<
            u32,
            Alloc,
        > as ::vitrina::Sequence>::remove(&mut self.items, __vitrina_index)
    }
    /// Removes and returns the last item of `items`, if any.
    pub fn pop_item(
        &mut self,
    ) -> ::core::option::Option<::vitrina::Item<Vec<u32, Alloc>>>
    where
        Vec<u32, Alloc>: ::vitrina::Sequence,
    {
        <Vec<u32, Alloc> as ::vitrina::Sequence>::pop(&mut self.items)
    }
    /// Keeps only the items of `items` for which `f` returns `true`.
    pub fn items_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Item<Vec<u32, Alloc>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        Vec<u32, Alloc>: ::vitrina::Sequence,
    {
        <Vec<u32, Alloc> as ::vitrina::Sequence>::retain(&mut self.items, __vitrina_f);
        self
    }
    /// Shortens `items` to at most `len` items.
    pub fn items_truncate(
        &mut self,
        __vitrina_len: ::core::primitive::usize,
    ) -> &mut Self
    where
        Vec<u32, Alloc>: ::vitrina::Sequence,
    {
        <Vec<
            u32,
            Alloc,
        > as ::vitrina::Sequence>::truncate(&mut self.items, __vitrina_len);
        self
    }
}
