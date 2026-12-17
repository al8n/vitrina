pub struct S<
    T: ?Sized,
    Q: ::vitrina::Sequence<Item = T>,
    R: ::vitrina::Sequence<Item = T>,
> {
    items: Q,
    more: R,
    __phantom: ::core::marker::PhantomData<Box<T>>,
}
impl<
    T: ?Sized,
    Q: ::vitrina::Sequence<Item = T>,
    R: ::vitrina::Sequence<Item = T>,
> S<T, Q, R> {
    /// Takes `items` out, leaving its default value.
    pub fn take_items(&mut self) -> Q
    where
        Q: ::core::default::Default,
    {
        ::core::mem::take(&mut self.items)
    }
    /// Returns the number of items in `items`.
    pub fn items_len(&self) -> ::core::primitive::usize
    where
        ::vitrina::Item<Q>: ::core::marker::Sized,
    {
        <[::vitrina::Item<Q>]>::len(<Q as ::vitrina::Sequence>::as_slice(&self.items))
    }
    /// Returns whether `items` is empty.
    pub fn items_is_empty(&self) -> ::core::primitive::bool
    where
        ::vitrina::Item<Q>: ::core::marker::Sized,
    {
        <[::vitrina::Item<
            Q,
        >]>::is_empty(<Q as ::vitrina::Sequence>::as_slice(&self.items))
    }
    /// Returns the item of `items` at `index`, if any.
    pub fn item_at(
        &self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::core::option::Option<&::vitrina::Item<Q>>
    where
        ::vitrina::Item<Q>: ::core::marker::Sized,
    {
        <[::vitrina::Item<
            Q,
        >]>::get(<Q as ::vitrina::Sequence>::as_slice(&self.items), __vitrina_index)
    }
    /// Returns the item of `items` at `index`, mutably, if any.
    pub fn item_at_mut(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::core::option::Option<&mut ::vitrina::Item<Q>>
    where
        ::vitrina::Item<Q>: ::core::marker::Sized,
    {
        <[::vitrina::Item<
            Q,
        >]>::get_mut(
            <Q as ::vitrina::Sequence>::as_mut_slice(&mut self.items),
            __vitrina_index,
        )
    }
    /// Returns whether `items` contains `value`.
    pub fn contains_item<__VitrinaI>(
        &self,
        __vitrina_value: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        Q: ::vitrina::__private::SequenceContains<__VitrinaI>,
    {
        <Q as ::vitrina::__private::SequenceContains<
            __VitrinaI,
        >>::contains(&self.items, __vitrina_value)
    }
    /// Returns an iterator over the items of `items`.
    pub fn items_iter(&self) -> ::core::slice::Iter<'_, ::vitrina::Item<Q>>
    where
        ::vitrina::Item<Q>: ::core::marker::Sized,
    {
        <[::vitrina::Item<Q>]>::iter(<Q as ::vitrina::Sequence>::as_slice(&self.items))
    }
    /// Returns a mutable iterator over the items of `items`.
    pub fn items_iter_mut(&mut self) -> ::core::slice::IterMut<'_, ::vitrina::Item<Q>>
    where
        ::vitrina::Item<Q>: ::core::marker::Sized,
    {
        <[::vitrina::Item<
            Q,
        >]>::iter_mut(<Q as ::vitrina::Sequence>::as_mut_slice(&mut self.items))
    }
    /// Appends `value` to `items`.
    pub fn push_item(&mut self, __vitrina_value: ::vitrina::Item<Q>) -> &mut Self
    where
        ::vitrina::Item<Q>: ::core::marker::Sized,
    {
        <Q as ::vitrina::Sequence>::push(&mut self.items, __vitrina_value);
        self
    }
    /// Appends `value` to `items` and returns `self`.
    #[must_use]
    pub fn with_item(mut self, __vitrina_value: ::vitrina::Item<Q>) -> Self
    where
        ::vitrina::Item<Q>: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <Q as ::vitrina::Sequence>::push(&mut self.items, __vitrina_value);
        self
    }
    /// Appends every item of `iter` to `items`.
    pub fn items_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = ::vitrina::Item<Q>>,
    ) -> &mut Self {
        <Q as ::vitrina::Sequence>::extend_from(&mut self.items, __vitrina_iter);
        self
    }
    /// Inserts `value` into `items` at `index`.
    pub fn insert_item(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
        __vitrina_value: ::vitrina::Item<Q>,
    ) -> &mut Self
    where
        ::vitrina::Item<Q>: ::core::marker::Sized,
    {
        <Q as ::vitrina::Sequence>::insert(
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
    ) -> ::vitrina::Item<Q>
    where
        ::vitrina::Item<Q>: ::core::marker::Sized,
    {
        <Q as ::vitrina::Sequence>::remove(&mut self.items, __vitrina_index)
    }
    /// Removes and returns the last item of `items`, if any.
    pub fn pop_item(&mut self) -> ::core::option::Option<::vitrina::Item<Q>>
    where
        ::vitrina::Item<Q>: ::core::marker::Sized,
    {
        <Q as ::vitrina::Sequence>::pop(&mut self.items)
    }
    /// Keeps only the items of `items` for which `f` returns `true`.
    pub fn items_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Item<Q>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self {
        <Q as ::vitrina::Sequence>::retain(&mut self.items, __vitrina_f);
        self
    }
    /// Shortens `items` to at most `len` items.
    pub fn items_truncate(
        &mut self,
        __vitrina_len: ::core::primitive::usize,
    ) -> &mut Self {
        <Q as ::vitrina::Sequence>::truncate(&mut self.items, __vitrina_len);
        self
    }
    /// Takes `more` out, leaving its default value.
    pub fn take_more(&mut self) -> R
    where
        R: ::core::default::Default,
    {
        ::core::mem::take(&mut self.more)
    }
    /// Returns the number of items in `more`.
    pub fn more_len(&self) -> ::core::primitive::usize
    where
        T: ::core::marker::Sized,
    {
        <[T]>::len(<R as ::vitrina::Sequence>::as_slice(&self.more))
    }
    /// Returns whether `more` is empty.
    pub fn more_is_empty(&self) -> ::core::primitive::bool
    where
        T: ::core::marker::Sized,
    {
        <[T]>::is_empty(<R as ::vitrina::Sequence>::as_slice(&self.more))
    }
    /// Returns the item of `more` at `index`, if any.
    pub fn one_at(
        &self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::core::option::Option<&T>
    where
        T: ::core::marker::Sized,
    {
        <[T]>::get(<R as ::vitrina::Sequence>::as_slice(&self.more), __vitrina_index)
    }
    /// Returns the item of `more` at `index`, mutably, if any.
    pub fn one_at_mut(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::core::option::Option<&mut T>
    where
        T: ::core::marker::Sized,
    {
        <[T]>::get_mut(
            <R as ::vitrina::Sequence>::as_mut_slice(&mut self.more),
            __vitrina_index,
        )
    }
    /// Returns whether `more` contains `value`.
    pub fn contains_one<__VitrinaI>(
        &self,
        __vitrina_value: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        R: ::vitrina::__private::SequenceContains<__VitrinaI>,
    {
        <R as ::vitrina::__private::SequenceContains<
            __VitrinaI,
        >>::contains(&self.more, __vitrina_value)
    }
    /// Returns an iterator over the items of `more`.
    pub fn more_iter(&self) -> ::core::slice::Iter<'_, T>
    where
        T: ::core::marker::Sized,
    {
        <[T]>::iter(<R as ::vitrina::Sequence>::as_slice(&self.more))
    }
    /// Returns a mutable iterator over the items of `more`.
    pub fn more_iter_mut(&mut self) -> ::core::slice::IterMut<'_, T>
    where
        T: ::core::marker::Sized,
    {
        <[T]>::iter_mut(<R as ::vitrina::Sequence>::as_mut_slice(&mut self.more))
    }
    /// Appends `value` to `more`.
    pub fn push_one(&mut self, __vitrina_value: T) -> &mut Self
    where
        T: ::core::marker::Sized,
    {
        <R as ::vitrina::Sequence>::push(&mut self.more, __vitrina_value);
        self
    }
    /// Appends `value` to `more` and returns `self`.
    #[must_use]
    pub fn with_one(mut self, __vitrina_value: T) -> Self
    where
        T: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        <R as ::vitrina::Sequence>::push(&mut self.more, __vitrina_value);
        self
    }
    /// Appends every item of `iter` to `more`.
    pub fn more_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = T>,
    ) -> &mut Self {
        <R as ::vitrina::Sequence>::extend_from(&mut self.more, __vitrina_iter);
        self
    }
    /// Inserts `value` into `more` at `index`.
    pub fn insert_one(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
        __vitrina_value: T,
    ) -> &mut Self
    where
        T: ::core::marker::Sized,
    {
        <R as ::vitrina::Sequence>::insert(
            &mut self.more,
            __vitrina_index,
            __vitrina_value,
        );
        self
    }
    /// Removes and returns the item of `more` at `index`.
    pub fn remove_one(&mut self, __vitrina_index: ::core::primitive::usize) -> T
    where
        T: ::core::marker::Sized,
    {
        <R as ::vitrina::Sequence>::remove(&mut self.more, __vitrina_index)
    }
    /// Removes and returns the last item of `more`, if any.
    pub fn pop_one(&mut self) -> ::core::option::Option<T>
    where
        T: ::core::marker::Sized,
    {
        <R as ::vitrina::Sequence>::pop(&mut self.more)
    }
    /// Keeps only the items of `more` for which `f` returns `true`.
    pub fn more_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(&T) -> ::core::primitive::bool,
    ) -> &mut Self {
        <R as ::vitrina::Sequence>::retain(&mut self.more, __vitrina_f);
        self
    }
    /// Shortens `more` to at most `len` items.
    pub fn more_truncate(
        &mut self,
        __vitrina_len: ::core::primitive::usize,
    ) -> &mut Self {
        <R as ::vitrina::Sequence>::truncate(&mut self.more, __vitrina_len);
        self
    }
}
