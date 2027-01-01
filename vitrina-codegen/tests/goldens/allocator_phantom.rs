pub struct Phantom<A: ::core::alloc::Allocator = ::std::alloc::Global> {
    id: u64,
    _alloc: ::core::marker::PhantomData<A>,
}
#[allow(rustdoc::all)]
impl<A: ::core::alloc::Allocator> Phantom<A> {
    /// Creates a new instance.
    pub fn new(id: u64, _alloc: ::core::marker::PhantomData<A>) -> Self {
        Self { id, _alloc }
    }
    /// Returns the view of `id`.
    pub fn id(&self) -> ::vitrina::View<'_, u64> {
        <u64 as ::vitrina::Viewable>::view(&self.id)
    }
}
