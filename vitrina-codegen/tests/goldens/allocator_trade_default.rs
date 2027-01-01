pub struct Trade<A: ::core::alloc::Allocator = ::std::alloc::Global> {
    id: u64,
    fills: Vec<u32, A>,
}
#[allow(rustdoc::all)]
impl<A: ::core::alloc::Allocator> Trade<A> {
    #[inline(always)]
    fn __vitrina_ctor_0_0() -> u64
    where
        Vec<u32, A>: ::core::default::Default,
    {
        0
    }
    /// Creates a new instance.
    pub fn new() -> Self
    where
        Vec<u32, A>: ::core::default::Default,
    {
        Self {
            id: Self::__vitrina_ctor_0_0(),
            fills: ::core::default::Default::default(),
        }
    }
    /// Returns the view of `id`.
    pub fn id(&self) -> ::vitrina::View<'_, u64> {
        <u64 as ::vitrina::Viewable>::view(&self.id)
    }
    /// Returns the view of `fills`.
    pub fn fills(&self) -> ::vitrina::View<'_, Vec<u32, A>>
    where
        Vec<u32, A>: ::vitrina::Viewable,
    {
        <Vec<u32, A> as ::vitrina::Viewable>::view(&self.fills)
    }
    /// Takes `fills` out, leaving the default of its type.
    pub fn take_fills(&mut self) -> Vec<u32, A>
    where
        Vec<u32, A>: ::vitrina::__private::TakeDefault,
    {
        <Vec<u32, A> as ::vitrina::__private::TakeDefault>::take_default(&mut self.fills)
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
}
#[automatically_derived]
#[allow(rustdoc::all)]
impl<A: ::core::alloc::Allocator> ::core::default::Default for Trade<A>
where
    Vec<u32, A>: ::core::default::Default,
{
    fn default() -> Self {
        Self::new()
    }
}
