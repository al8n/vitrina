pub struct S {
    items: Vec<u32>,
    tags: Vec<String>,
    nodes: Vec<Opaque>,
}
impl S {
    /// Sets `items` and returns `self`.
    #[must_use]
    pub fn with_items(mut self, value: Vec<u32>) -> Self {
        self.items = value;
        self
    }
    /// Clears `items`.
    pub fn clear_items(&mut self) -> &mut Self {
        <Vec<u32> as ::vitrina::Sequence>::truncate(&mut self.items, 0);
        self
    }
    /// Takes `items` out, leaving its default value.
    pub fn take_items(&mut self) -> Vec<u32> {
        ::core::mem::take(&mut self.items)
    }
    /// Appends `value` to `items`.
    pub fn items_push(&mut self, value: ::vitrina::Item<Vec<u32>>) -> &mut Self {
        <Vec<u32> as ::vitrina::Sequence>::push(&mut self.items, value);
        self
    }
    /// Appends every item of `iter` to `items`.
    pub fn items_extend(
        &mut self,
        iter: impl ::core::iter::IntoIterator<Item = ::vitrina::Item<Vec<u32>>>,
    ) -> &mut Self {
        <Vec<u32> as ::vitrina::Sequence>::extend_from(&mut self.items, iter);
        self
    }
    /// Inserts `value` into `items` at `index`.
    pub fn items_insert(
        &mut self,
        index: usize,
        value: ::vitrina::Item<Vec<u32>>,
    ) -> &mut Self {
        <Vec<u32> as ::vitrina::Sequence>::insert(&mut self.items, index, value);
        self
    }
    /// Removes and returns the item of `items` at `index`.
    pub fn items_remove(&mut self, index: usize) -> ::vitrina::Item<Vec<u32>> {
        <Vec<u32> as ::vitrina::Sequence>::remove(&mut self.items, index)
    }
    /// Removes and returns the last item of `items`, if any.
    pub fn items_pop(&mut self) -> ::core::option::Option<::vitrina::Item<Vec<u32>>> {
        <Vec<u32> as ::vitrina::Sequence>::pop(&mut self.items)
    }
    /// Keeps only the items of `items` for which `f` returns `true`.
    pub fn items_retain(
        &mut self,
        f: impl ::core::ops::FnMut(&::vitrina::Item<Vec<u32>>) -> bool,
    ) -> &mut Self {
        <Vec<u32> as ::vitrina::Sequence>::retain(&mut self.items, f);
        self
    }
    /// Shortens `items` to at most `len` items.
    pub fn items_truncate(&mut self, len: usize) -> &mut Self {
        <Vec<u32> as ::vitrina::Sequence>::truncate(&mut self.items, len);
        self
    }
    /// Takes `tags` out, leaving its default value.
    pub fn take_tags(&mut self) -> Vec<String> {
        ::core::mem::take(&mut self.tags)
    }
    /// Returns the number of items in `tags`.
    pub fn tags_len(&self) -> usize {
        <[::vitrina::Item<
            Vec<String>,
        >]>::len(<Vec<String> as ::vitrina::Sequence>::as_slice(&self.tags))
    }
    /// Returns whether `tags` is empty.
    pub fn tags_is_empty(&self) -> bool {
        <[::vitrina::Item<
            Vec<String>,
        >]>::is_empty(<Vec<String> as ::vitrina::Sequence>::as_slice(&self.tags))
    }
    /// Returns the item of `tags` at `index`, if any.
    pub fn tag_at(
        &self,
        index: usize,
    ) -> ::core::option::Option<&::vitrina::Item<Vec<String>>> {
        <[::vitrina::Item<
            Vec<String>,
        >]>::get(<Vec<String> as ::vitrina::Sequence>::as_slice(&self.tags), index)
    }
    /// Returns the item of `tags` at `index`, mutably, if any.
    pub fn tag_at_mut(
        &mut self,
        index: usize,
    ) -> ::core::option::Option<&mut ::vitrina::Item<Vec<String>>> {
        <[::vitrina::Item<
            Vec<String>,
        >]>::get_mut(
            <Vec<String> as ::vitrina::Sequence>::as_mut_slice(&mut self.tags),
            index,
        )
    }
    /// Returns whether `tags` contains `value`.
    pub fn contains_tag<__I>(&self, value: &__I) -> bool
    where
        Vec<String>: ::vitrina::Sequence<Item = __I>,
        __I: ::core::cmp::PartialEq,
    {
        <[__I]>::contains(
            <Vec<String> as ::vitrina::Sequence>::as_slice(&self.tags),
            value,
        )
    }
    /// Returns an iterator over the items of `tags`.
    pub fn tags_iter(&self) -> ::core::slice::Iter<'_, ::vitrina::Item<Vec<String>>> {
        <[::vitrina::Item<
            Vec<String>,
        >]>::iter(<Vec<String> as ::vitrina::Sequence>::as_slice(&self.tags))
    }
    /// Returns a mutable iterator over the items of `tags`.
    pub fn tags_iter_mut(
        &mut self,
    ) -> ::core::slice::IterMut<'_, ::vitrina::Item<Vec<String>>> {
        <[::vitrina::Item<
            Vec<String>,
        >]>::iter_mut(<Vec<String> as ::vitrina::Sequence>::as_mut_slice(&mut self.tags))
    }
    /// Appends `value` to `tags`.
    pub fn add_tag(&mut self, value: ::vitrina::Item<Vec<String>>) -> &mut Self {
        <Vec<String> as ::vitrina::Sequence>::push(&mut self.tags, value);
        self
    }
    /// Appends `value` to `tags` and returns `self`.
    #[must_use]
    pub fn with_tag(mut self, value: ::vitrina::Item<Vec<String>>) -> Self {
        <Vec<String> as ::vitrina::Sequence>::push(&mut self.tags, value);
        self
    }
    /// Appends every item of `iter` to `tags`.
    pub fn tags_extend(
        &mut self,
        iter: impl ::core::iter::IntoIterator<Item = ::vitrina::Item<Vec<String>>>,
    ) -> &mut Self {
        <Vec<String> as ::vitrina::Sequence>::extend_from(&mut self.tags, iter);
        self
    }
    /// Inserts `value` into `tags` at `index`.
    pub fn insert_tag(
        &mut self,
        index: usize,
        value: ::vitrina::Item<Vec<String>>,
    ) -> &mut Self {
        <Vec<String> as ::vitrina::Sequence>::insert(&mut self.tags, index, value);
        self
    }
    /// Removes and returns the item of `tags` at `index`.
    pub fn remove_tag(&mut self, index: usize) -> ::vitrina::Item<Vec<String>> {
        <Vec<String> as ::vitrina::Sequence>::remove(&mut self.tags, index)
    }
    /// Removes and returns the last item of `tags`, if any.
    pub fn pop_tag(&mut self) -> ::core::option::Option<::vitrina::Item<Vec<String>>> {
        <Vec<String> as ::vitrina::Sequence>::pop(&mut self.tags)
    }
    /// Keeps only the items of `tags` for which `f` returns `true`.
    pub fn tags_retain(
        &mut self,
        f: impl ::core::ops::FnMut(&::vitrina::Item<Vec<String>>) -> bool,
    ) -> &mut Self {
        <Vec<String> as ::vitrina::Sequence>::retain(&mut self.tags, f);
        self
    }
    /// Shortens `tags` to at most `len` items.
    pub fn tags_truncate(&mut self, len: usize) -> &mut Self {
        <Vec<String> as ::vitrina::Sequence>::truncate(&mut self.tags, len);
        self
    }
    /// Takes `nodes` out, leaving its default value.
    pub fn take_nodes(&mut self) -> Vec<Opaque> {
        ::core::mem::take(&mut self.nodes)
    }
    /// Returns whether `nodes` contains `value`.
    pub fn contains_node<__I>(&self, value: &__I) -> bool
    where
        Vec<Opaque>: ::vitrina::Sequence<Item = __I>,
        __I: ::core::cmp::PartialEq,
    {
        <[__I]>::contains(
            <Vec<Opaque> as ::vitrina::Sequence>::as_slice(&self.nodes),
            value,
        )
    }
    /// Appends `value` to `nodes`.
    pub fn push_node(&mut self, value: Opaque) -> &mut Self {
        <Vec<Opaque> as ::vitrina::Sequence>::push(&mut self.nodes, value);
        self
    }
    /// Appends `value` to `nodes` and returns `self`.
    #[must_use]
    pub fn with_node(mut self, value: Opaque) -> Self {
        <Vec<Opaque> as ::vitrina::Sequence>::push(&mut self.nodes, value);
        self
    }
    /// Appends every item of `iter` to `nodes`.
    pub fn nodes_extend(
        &mut self,
        iter: impl ::core::iter::IntoIterator<Item = Opaque>,
    ) -> &mut Self {
        <Vec<Opaque> as ::vitrina::Sequence>::extend_from(&mut self.nodes, iter);
        self
    }
    /// Inserts `value` into `nodes` at `index`.
    pub fn insert_node(&mut self, index: usize, value: Opaque) -> &mut Self {
        <Vec<Opaque> as ::vitrina::Sequence>::insert(&mut self.nodes, index, value);
        self
    }
    /// Removes and returns the item of `nodes` at `index`.
    pub fn remove_node(&mut self, index: usize) -> Opaque {
        <Vec<Opaque> as ::vitrina::Sequence>::remove(&mut self.nodes, index)
    }
    /// Removes and returns the last item of `nodes`, if any.
    pub fn pop_node(&mut self) -> ::core::option::Option<Opaque> {
        <Vec<Opaque> as ::vitrina::Sequence>::pop(&mut self.nodes)
    }
    /// Keeps only the items of `nodes` for which `f` returns `true`.
    pub fn nodes_retain(
        &mut self,
        f: impl ::core::ops::FnMut(&Opaque) -> bool,
    ) -> &mut Self {
        <Vec<Opaque> as ::vitrina::Sequence>::retain(&mut self.nodes, f);
        self
    }
    /// Shortens `nodes` to at most `len` items.
    pub fn nodes_truncate(&mut self, len: usize) -> &mut Self {
        <Vec<Opaque> as ::vitrina::Sequence>::truncate(&mut self.nodes, len);
        self
    }
}
