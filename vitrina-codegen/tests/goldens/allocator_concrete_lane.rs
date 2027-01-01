pub struct Concrete {
    fills: Vec<u32, Lane>,
}
#[allow(rustdoc::all)]
impl Concrete {
    /// Creates a new instance.
    pub fn new(fills: Vec<u32, Lane>) -> Self {
        Self { fills }
    }
    /// Returns the view of `fills`.
    pub fn fills(&self) -> ::vitrina::View<'_, Vec<u32, Lane>> {
        <Vec<u32, Lane> as ::vitrina::Viewable>::view(&self.fills)
    }
    /// Replaces `fills` with `value`, returning the previous value.
    pub fn replace_fills(&mut self, __vitrina_value: Vec<u32, Lane>) -> Vec<u32, Lane> {
        ::core::mem::replace(&mut self.fills, __vitrina_value)
    }
    /// Appends `value` to `fills`.
    pub fn push_fill(
        &mut self,
        __vitrina_value: ::vitrina::Item<Vec<u32, Lane>>,
    ) -> &mut Self {
        <Vec<u32, Lane> as ::vitrina::Sequence>::push(&mut self.fills, __vitrina_value);
        self
    }
    /// Appends `value` to `fills` and returns `self`.
    #[must_use]
    pub fn with_fill(
        mut self,
        __vitrina_value: ::vitrina::Item<Vec<u32, Lane>>,
    ) -> Self {
        <Vec<u32, Lane> as ::vitrina::Sequence>::push(&mut self.fills, __vitrina_value);
        self
    }
    /// Appends every item of `iter` to `fills`.
    pub fn fills_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = ::vitrina::Item<Vec<u32, Lane>>,
        >,
    ) -> &mut Self {
        <Vec<
            u32,
            Lane,
        > as ::vitrina::Sequence>::extend_from(&mut self.fills, __vitrina_iter);
        self
    }
    /// Inserts `value` into `fills` at `index`.
    pub fn insert_fill(
        &mut self,
        __vitrina_index: ::core::primitive::usize,
        __vitrina_value: ::vitrina::Item<Vec<u32, Lane>>,
    ) -> &mut Self {
        <Vec<
            u32,
            Lane,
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
    ) -> ::vitrina::Item<Vec<u32, Lane>> {
        <Vec<u32, Lane> as ::vitrina::Sequence>::remove(&mut self.fills, __vitrina_index)
    }
    /// Removes and returns the last item of `fills`, if any.
    pub fn pop_fill(
        &mut self,
    ) -> ::core::option::Option<::vitrina::Item<Vec<u32, Lane>>> {
        <Vec<u32, Lane> as ::vitrina::Sequence>::pop(&mut self.fills)
    }
    /// Keeps only the items of `fills` for which `f` returns `true`.
    pub fn fills_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Item<Vec<u32, Lane>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self {
        <Vec<u32, Lane> as ::vitrina::Sequence>::retain(&mut self.fills, __vitrina_f);
        self
    }
    /// Shortens `fills` to at most `len` items.
    pub fn fills_truncate(
        &mut self,
        __vitrina_len: ::core::primitive::usize,
    ) -> &mut Self {
        <Vec<
            u32,
            Lane,
        > as ::vitrina::Sequence>::truncate(&mut self.fills, __vitrina_len);
        self
    }
}
