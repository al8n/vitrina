pub struct Bag<C> {
    items: C,
}
#[allow(rustdoc::all)]
impl<C> Bag<C> {
    /// Clears `items`.
    pub fn clear_items(&mut self) -> &mut Self
    where
        C: ::vitrina::Sequence<Item = u8>,
    {
        <C as ::vitrina::Sequence>::truncate(&mut self.items, 0);
        self
    }
    /// Clears `items` and returns `self`.
    #[must_use]
    pub fn without_items(mut self) -> Self
    where
        C: ::vitrina::Sequence<Item = u8>,
        Self: ::core::marker::Sized,
    {
        <C as ::vitrina::Sequence>::truncate(&mut self.items, 0);
        self
    }
    /// Takes `items` out, leaving the default of its type.
    pub fn take_items(&mut self) -> C
    where
        C: ::vitrina::__private::TakeDefault,
    {
        <C as ::vitrina::__private::TakeDefault>::take_default(&mut self.items)
    }
    /// Returns the number of items in `items`.
    pub fn items_len(&self) -> ::core::primitive::usize
    where
        C: ::vitrina::Sequence<Item = u8>,
    {
        <[u8]>::len(<C as ::vitrina::Sequence>::as_slice(&self.items))
    }
    /// Returns whether `items` is empty.
    pub fn items_is_empty(&self) -> ::core::primitive::bool
    where
        C: ::vitrina::Sequence<Item = u8>,
    {
        <[u8]>::is_empty(<C as ::vitrina::Sequence>::as_slice(&self.items))
    }
    /// Returns the item of `items` at `index`, if any.
    pub fn item_at(
        &self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::core::option::Option<&u8>
    where
        C: ::vitrina::Sequence<Item = u8>,
    {
        <[u8]>::get(<C as ::vitrina::Sequence>::as_slice(&self.items), __vitrina_index)
    }
    /// Returns the item of `items` at `index`, mutably, if any.
    pub fn item_at_mut(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::core::option::Option<&mut u8>
    where
        C: ::vitrina::Sequence<Item = u8>,
    {
        <[u8]>::get_mut(
            <C as ::vitrina::Sequence>::as_mut_slice(&mut self.items),
            __vitrina_index,
        )
    }
    /// Returns whether `items` contains `value`.
    pub fn contains_item<__VitrinaI>(
        &self,
        __vitrina_value: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        C: ::vitrina::__private::SequenceContains<__VitrinaI>,
    {
        <C as ::vitrina::__private::SequenceContains<
            __VitrinaI,
        >>::contains(&self.items, __vitrina_value)
    }
    /// Returns an iterator over the items of `items`.
    pub fn items_iter(&self) -> ::core::slice::Iter<'_, u8>
    where
        C: ::vitrina::Sequence<Item = u8>,
    {
        <[u8]>::iter(<C as ::vitrina::Sequence>::as_slice(&self.items))
    }
    /// Returns a mutable iterator over the items of `items`.
    pub fn items_iter_mut(&mut self) -> ::core::slice::IterMut<'_, u8>
    where
        C: ::vitrina::Sequence<Item = u8>,
    {
        <[u8]>::iter_mut(<C as ::vitrina::Sequence>::as_mut_slice(&mut self.items))
    }
    /// Appends `value` to `items`.
    pub fn push_item(&mut self, __vitrina_value: u8) -> &mut Self
    where
        C: ::vitrina::Sequence<Item = u8>,
    {
        <C as ::vitrina::Sequence>::push(&mut self.items, __vitrina_value);
        self
    }
    /// Appends `value` to `items` and returns `self`.
    #[must_use]
    pub fn with_item(mut self, __vitrina_value: u8) -> Self
    where
        C: ::vitrina::Sequence<Item = u8>,
        Self: ::core::marker::Sized,
    {
        <C as ::vitrina::Sequence>::push(&mut self.items, __vitrina_value);
        self
    }
    /// Appends every item of `iter` to `items`.
    pub fn items_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = u8>,
    ) -> &mut Self
    where
        C: ::vitrina::Sequence<Item = u8>,
    {
        <C as ::vitrina::Sequence>::extend_from(&mut self.items, __vitrina_iter);
        self
    }
    /// Inserts `value` into `items` at `index`.
    pub fn insert_item(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
        __vitrina_value: u8,
    ) -> &mut Self
    where
        C: ::vitrina::Sequence<Item = u8>,
    {
        <C as ::vitrina::Sequence>::insert(
            &mut self.items,
            __vitrina_index,
            __vitrina_value,
        );
        self
    }
    /// Removes and returns the item of `items` at `index`.
    pub fn remove_item(&mut self, __vitrina_index: ::core::primitive::usize) -> u8
    where
        C: ::vitrina::Sequence<Item = u8>,
    {
        <C as ::vitrina::Sequence>::remove(&mut self.items, __vitrina_index)
    }
    /// Removes and returns the last item of `items`, if any.
    pub fn pop_item(&mut self) -> ::core::option::Option<u8>
    where
        C: ::vitrina::Sequence<Item = u8>,
    {
        <C as ::vitrina::Sequence>::pop(&mut self.items)
    }
    /// Keeps only the items of `items` for which `f` returns `true`.
    pub fn items_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(&u8) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        C: ::vitrina::Sequence<Item = u8>,
    {
        <C as ::vitrina::Sequence>::retain(&mut self.items, __vitrina_f);
        self
    }
    /// Shortens `items` to at most `len` items.
    pub fn items_truncate(
        &mut self,
        __vitrina_len: ::core::primitive::usize,
    ) -> &mut Self
    where
        C: ::vitrina::Sequence<Item = u8>,
    {
        <C as ::vitrina::Sequence>::truncate(&mut self.items, __vitrina_len);
        self
    }
}
