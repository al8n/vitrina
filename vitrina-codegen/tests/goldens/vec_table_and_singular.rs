pub struct S {
    items: Vec<u32>,
    tags: Vec<String>,
    nodes: Vec<Opaque>,
}
#[allow(rustdoc::all)]
impl S {
    /// Sets `items` and returns `self`.
    #[must_use]
    pub fn with_items(mut self, __vitrina_value: Vec<u32>) -> Self {
        self.items = __vitrina_value;
        self
    }
    /// Clears `items`.
    pub fn clear_items(&mut self) -> &mut Self {
        <Vec<u32> as ::vitrina::Sequence>::truncate(&mut self.items, 0);
        self
    }
    /// Takes `items` out, leaving the default of its type.
    pub fn take_items(&mut self) -> Vec<u32> {
        ::core::mem::take(&mut self.items)
    }
    /// Appends `value` to `items`.
    pub fn items_push(
        &mut self,
        __vitrina_value: ::vitrina::Item<Vec<u32>>,
    ) -> &mut Self {
        <Vec<u32> as ::vitrina::Sequence>::push(&mut self.items, __vitrina_value);
        self
    }
    /// Appends every item of `iter` to `items`.
    pub fn items_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = ::vitrina::Item<Vec<u32>>>,
    ) -> &mut Self {
        <Vec<u32> as ::vitrina::Sequence>::extend_from(&mut self.items, __vitrina_iter);
        self
    }
    /// Inserts `value` into `items` at `index`.
    pub fn items_insert(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
        __vitrina_value: ::vitrina::Item<Vec<u32>>,
    ) -> &mut Self {
        <Vec<
            u32,
        > as ::vitrina::Sequence>::insert(
            &mut self.items,
            __vitrina_index,
            __vitrina_value,
        );
        self
    }
    /// Removes and returns the item of `items` at `index`.
    pub fn items_remove(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::vitrina::Item<Vec<u32>> {
        <Vec<u32> as ::vitrina::Sequence>::remove(&mut self.items, __vitrina_index)
    }
    /// Removes and returns the last item of `items`, if any.
    pub fn items_pop(&mut self) -> ::core::option::Option<::vitrina::Item<Vec<u32>>> {
        <Vec<u32> as ::vitrina::Sequence>::pop(&mut self.items)
    }
    /// Keeps only the items of `items` for which `f` returns `true`.
    pub fn items_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Item<Vec<u32>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self {
        <Vec<u32> as ::vitrina::Sequence>::retain(&mut self.items, __vitrina_f);
        self
    }
    /// Shortens `items` to at most `len` items.
    pub fn items_truncate(
        &mut self,
        __vitrina_len: ::core::primitive::usize,
    ) -> &mut Self {
        <Vec<u32> as ::vitrina::Sequence>::truncate(&mut self.items, __vitrina_len);
        self
    }
    /// Takes `tags` out, leaving the default of its type.
    pub fn take_tags(&mut self) -> Vec<String> {
        ::core::mem::take(&mut self.tags)
    }
    /// Returns the number of items in `tags`.
    pub fn tags_len(&self) -> ::core::primitive::usize {
        <[::vitrina::Item<
            Vec<String>,
        >]>::len(<Vec<String> as ::vitrina::Sequence>::as_slice(&self.tags))
    }
    /// Returns whether `tags` is empty.
    pub fn tags_is_empty(&self) -> ::core::primitive::bool {
        <[::vitrina::Item<
            Vec<String>,
        >]>::is_empty(<Vec<String> as ::vitrina::Sequence>::as_slice(&self.tags))
    }
    /// Returns the item of `tags` at `index`, if any.
    pub fn tag_at(
        &self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::core::option::Option<&::vitrina::Item<Vec<String>>> {
        <[::vitrina::Item<
            Vec<String>,
        >]>::get(
            <Vec<String> as ::vitrina::Sequence>::as_slice(&self.tags),
            __vitrina_index,
        )
    }
    /// Returns the item of `tags` at `index`, mutably, if any.
    pub fn tag_at_mut(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::core::option::Option<&mut ::vitrina::Item<Vec<String>>> {
        <[::vitrina::Item<
            Vec<String>,
        >]>::get_mut(
            <Vec<String> as ::vitrina::Sequence>::as_mut_slice(&mut self.tags),
            __vitrina_index,
        )
    }
    /// Returns whether `tags` contains `value`.
    pub fn contains_tag<__VitrinaI>(
        &self,
        __vitrina_value: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        Vec<String>: ::vitrina::__private::SequenceContains<__VitrinaI>,
    {
        <Vec<
            String,
        > as ::vitrina::__private::SequenceContains<
            __VitrinaI,
        >>::contains(&self.tags, __vitrina_value)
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
    pub fn add_tag(
        &mut self,
        __vitrina_value: ::vitrina::Item<Vec<String>>,
    ) -> &mut Self {
        <Vec<String> as ::vitrina::Sequence>::push(&mut self.tags, __vitrina_value);
        self
    }
    /// Appends `value` to `tags` and returns `self`.
    #[must_use]
    pub fn with_tag(mut self, __vitrina_value: ::vitrina::Item<Vec<String>>) -> Self {
        <Vec<String> as ::vitrina::Sequence>::push(&mut self.tags, __vitrina_value);
        self
    }
    /// Appends every item of `iter` to `tags`.
    pub fn tags_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = ::vitrina::Item<Vec<String>>,
        >,
    ) -> &mut Self {
        <Vec<
            String,
        > as ::vitrina::Sequence>::extend_from(&mut self.tags, __vitrina_iter);
        self
    }
    /// Inserts `value` into `tags` at `index`.
    pub fn insert_tag(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
        __vitrina_value: ::vitrina::Item<Vec<String>>,
    ) -> &mut Self {
        <Vec<
            String,
        > as ::vitrina::Sequence>::insert(
            &mut self.tags,
            __vitrina_index,
            __vitrina_value,
        );
        self
    }
    /// Removes and returns the item of `tags` at `index`.
    pub fn remove_tag(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::vitrina::Item<Vec<String>> {
        <Vec<String> as ::vitrina::Sequence>::remove(&mut self.tags, __vitrina_index)
    }
    /// Removes and returns the last item of `tags`, if any.
    pub fn pop_tag(&mut self) -> ::core::option::Option<::vitrina::Item<Vec<String>>> {
        <Vec<String> as ::vitrina::Sequence>::pop(&mut self.tags)
    }
    /// Keeps only the items of `tags` for which `f` returns `true`.
    pub fn tags_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Item<Vec<String>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self {
        <Vec<String> as ::vitrina::Sequence>::retain(&mut self.tags, __vitrina_f);
        self
    }
    /// Shortens `tags` to at most `len` items.
    pub fn tags_truncate(
        &mut self,
        __vitrina_len: ::core::primitive::usize,
    ) -> &mut Self {
        <Vec<String> as ::vitrina::Sequence>::truncate(&mut self.tags, __vitrina_len);
        self
    }
    /// Takes `nodes` out, leaving the default of its type.
    pub fn take_nodes(&mut self) -> Vec<Opaque> {
        ::core::mem::take(&mut self.nodes)
    }
    /// Returns whether `nodes` contains `value`.
    pub fn contains_node<__VitrinaI>(
        &self,
        __vitrina_value: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        Vec<Opaque>: ::vitrina::__private::SequenceContains<__VitrinaI>,
    {
        <Vec<
            Opaque,
        > as ::vitrina::__private::SequenceContains<
            __VitrinaI,
        >>::contains(&self.nodes, __vitrina_value)
    }
    /// Appends `value` to `nodes`.
    pub fn push_node(&mut self, __vitrina_value: Opaque) -> &mut Self {
        <Vec<Opaque> as ::vitrina::Sequence>::push(&mut self.nodes, __vitrina_value);
        self
    }
    /// Appends `value` to `nodes` and returns `self`.
    #[must_use]
    pub fn with_node(mut self, __vitrina_value: Opaque) -> Self {
        <Vec<Opaque> as ::vitrina::Sequence>::push(&mut self.nodes, __vitrina_value);
        self
    }
    /// Appends every item of `iter` to `nodes`.
    pub fn nodes_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = Opaque>,
    ) -> &mut Self {
        <Vec<
            Opaque,
        > as ::vitrina::Sequence>::extend_from(&mut self.nodes, __vitrina_iter);
        self
    }
    /// Inserts `value` into `nodes` at `index`.
    pub fn insert_node(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
        __vitrina_value: Opaque,
    ) -> &mut Self {
        <Vec<
            Opaque,
        > as ::vitrina::Sequence>::insert(
            &mut self.nodes,
            __vitrina_index,
            __vitrina_value,
        );
        self
    }
    /// Removes and returns the item of `nodes` at `index`.
    pub fn remove_node(&mut self, __vitrina_index: ::core::primitive::usize) -> Opaque {
        <Vec<Opaque> as ::vitrina::Sequence>::remove(&mut self.nodes, __vitrina_index)
    }
    /// Removes and returns the last item of `nodes`, if any.
    pub fn pop_node(&mut self) -> ::core::option::Option<Opaque> {
        <Vec<Opaque> as ::vitrina::Sequence>::pop(&mut self.nodes)
    }
    /// Keeps only the items of `nodes` for which `f` returns `true`.
    pub fn nodes_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(&Opaque) -> ::core::primitive::bool,
    ) -> &mut Self {
        <Vec<Opaque> as ::vitrina::Sequence>::retain(&mut self.nodes, __vitrina_f);
        self
    }
    /// Shortens `nodes` to at most `len` items.
    pub fn nodes_truncate(
        &mut self,
        __vitrina_len: ::core::primitive::usize,
    ) -> &mut Self {
        <Vec<Opaque> as ::vitrina::Sequence>::truncate(&mut self.nodes, __vitrina_len);
        self
    }
}
