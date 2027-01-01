pub struct S {
    name: ::std::string::String,
    port: u16,
    nick: ::core::option::Option<::std::string::String>,
    flag: bool,
    items: ::std::vec::Vec<u32>,
}
#[allow(rustdoc::all)]
impl S {
    /// Sets `name`.
    pub fn set_name(
        &mut self,
        __vitrina_value: impl ::core::convert::Into<::std::string::String>,
    ) -> &mut Self {
        self.name = ::core::convert::Into::<
            ::std::string::String,
        >::into(__vitrina_value);
        self
    }
    /// Sets `name` and returns `self`.
    #[must_use]
    pub fn with_name(
        mut self,
        __vitrina_value: impl ::core::convert::Into<::std::string::String>,
    ) -> Self {
        self.name = ::core::convert::Into::<
            ::std::string::String,
        >::into(__vitrina_value);
        self
    }
    /// Clears `name`.
    pub fn clear_name(&mut self) -> &mut Self {
        self.name = ::core::default::Default::default();
        self
    }
    /// Updates `name` in place with `f`.
    pub fn update_name(
        &mut self,
        __vitrina_f: impl ::core::ops::FnOnce(&mut ::std::string::String),
    ) -> &mut Self {
        __vitrina_f(&mut self.name);
        self
    }
    /// Takes `name` out, leaving the default of its type.
    pub fn take_name(&mut self) -> ::std::string::String {
        ::core::mem::take(&mut self.name)
    }
    /// Sets `port`.
    pub fn set_port<__VitrinaV: ::core::convert::TryInto<u16>>(
        &mut self,
        __vitrina_value: __VitrinaV,
    ) -> ::core::result::Result<
        &mut Self,
        <__VitrinaV as ::core::convert::TryInto<u16>>::Error,
    > {
        let __vitrina_value = <__VitrinaV as ::core::convert::TryInto<
            u16,
        >>::try_into(__vitrina_value)?;
        self.port = __vitrina_value;
        ::core::result::Result::Ok(self)
    }
    /// Sets `nick`.
    pub fn set_nick(
        &mut self,
        __vitrina_value: ::vitrina::Inner<::core::option::Option<::std::string::String>>,
    ) -> &mut Self {
        self.nick = ::core::option::Option::Some(__vitrina_value);
        self
    }
    /// Clears `nick`.
    pub fn clear_nick(&mut self) -> &mut Self {
        ::vitrina::__private::__assert_optional::<
            ::core::option::Option<::std::string::String>,
        >();
        self.nick = ::core::option::Option::None;
        self
    }
    /// Sets `nick` to `value` (or `None` to clear it).
    pub fn maybe_set_nick(
        &mut self,
        __vitrina_value: ::core::option::Option<
            ::vitrina::Inner<::core::option::Option<::std::string::String>>,
        >,
    ) -> &mut Self {
        self.nick = __vitrina_value;
        self
    }
    /// Flips `flag`.
    pub fn toggle_flag(&mut self) -> &mut Self {
        let __vitrina_prev: ::core::primitive::bool = self.flag;
        self.flag = !__vitrina_prev;
        self
    }
    /// Sets `flag` to `true` when `cond` holds.
    pub fn set_flag_if(&mut self, __vitrina_cond: ::core::primitive::bool) -> &mut Self {
        if __vitrina_cond {
            self.flag = true;
        }
        self
    }
    /// Takes `items` out, leaving the default of its type.
    pub fn take_items(&mut self) -> ::std::vec::Vec<u32> {
        ::core::mem::take(&mut self.items)
    }
    /// Returns the number of items in `items`.
    pub fn items_len(&self) -> ::core::primitive::usize {
        <[::vitrina::Item<
            ::std::vec::Vec<u32>,
        >]>::len(<::std::vec::Vec<u32> as ::vitrina::Sequence>::as_slice(&self.items))
    }
    /// Returns the item of `items` at `index`, if any.
    pub fn item_at(
        &self,
        __vitrina_index: ::core::primitive::usize,
    ) -> ::core::option::Option<&::vitrina::Item<::std::vec::Vec<u32>>> {
        <[::vitrina::Item<
            ::std::vec::Vec<u32>,
        >]>::get(
            <::std::vec::Vec<u32> as ::vitrina::Sequence>::as_slice(&self.items),
            __vitrina_index,
        )
    }
    /// Returns whether `items` contains `value`.
    pub fn contains_item<__VitrinaI>(
        &self,
        __vitrina_value: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        ::std::vec::Vec<u32>: ::vitrina::__private::SequenceContains<__VitrinaI>,
    {
        <::std::vec::Vec<
            u32,
        > as ::vitrina::__private::SequenceContains<
            __VitrinaI,
        >>::contains(&self.items, __vitrina_value)
    }
    /// Returns an iterator over the items of `items`.
    pub fn items_iter(
        &self,
    ) -> ::core::slice::Iter<'_, ::vitrina::Item<::std::vec::Vec<u32>>> {
        <[::vitrina::Item<
            ::std::vec::Vec<u32>,
        >]>::iter(<::std::vec::Vec<u32> as ::vitrina::Sequence>::as_slice(&self.items))
    }
    /// Appends `value` to `items`.
    pub fn push_item(
        &mut self,
        __vitrina_value: ::vitrina::Item<::std::vec::Vec<u32>>,
    ) -> &mut Self {
        <::std::vec::Vec<
            u32,
        > as ::vitrina::Sequence>::push(&mut self.items, __vitrina_value);
        self
    }
    /// Appends `value` to `items` and returns `self`.
    #[must_use]
    pub fn with_item(
        mut self,
        __vitrina_value: ::vitrina::Item<::std::vec::Vec<u32>>,
    ) -> Self {
        <::std::vec::Vec<
            u32,
        > as ::vitrina::Sequence>::push(&mut self.items, __vitrina_value);
        self
    }
    /// Appends every item of `iter` to `items`.
    pub fn items_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = ::vitrina::Item<::std::vec::Vec<u32>>,
        >,
    ) -> &mut Self {
        <::std::vec::Vec<
            u32,
        > as ::vitrina::Sequence>::extend_from(&mut self.items, __vitrina_iter);
        self
    }
    /// Inserts `value` into `items` at `index`.
    pub fn insert_item(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
        __vitrina_value: ::vitrina::Item<::std::vec::Vec<u32>>,
    ) -> &mut Self {
        <::std::vec::Vec<
            u32,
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
    ) -> ::vitrina::Item<::std::vec::Vec<u32>> {
        <::std::vec::Vec<
            u32,
        > as ::vitrina::Sequence>::remove(&mut self.items, __vitrina_index)
    }
    /// Removes and returns the last item of `items`, if any.
    pub fn pop_item(
        &mut self,
    ) -> ::core::option::Option<::vitrina::Item<::std::vec::Vec<u32>>> {
        <::std::vec::Vec<u32> as ::vitrina::Sequence>::pop(&mut self.items)
    }
    /// Keeps only the items of `items` for which `f` returns `true`.
    pub fn items_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Item<::std::vec::Vec<u32>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self {
        <::std::vec::Vec<
            u32,
        > as ::vitrina::Sequence>::retain(&mut self.items, __vitrina_f);
        self
    }
    /// Shortens `items` to at most `len` items.
    pub fn items_truncate(
        &mut self,
        __vitrina_len: ::core::primitive::usize,
    ) -> &mut Self {
        <::std::vec::Vec<
            u32,
        > as ::vitrina::Sequence>::truncate(&mut self.items, __vitrina_len);
        self
    }
}
