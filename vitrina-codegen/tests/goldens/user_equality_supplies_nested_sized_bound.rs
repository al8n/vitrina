pub struct S<T: ?Sized> {
    entries: BTreeSet<[u8; 2]>,
    marker: ::core::marker::PhantomData<*const T>,
}
#[allow(rustdoc::all)]
impl<T: ?Sized> S<T> {
    /// Takes `entries` out, leaving the default of its type.
    pub fn take_entries(&mut self) -> BTreeSet<[u8; 2]> {
        <BTreeSet<
            [u8; 2],
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.entries)
    }
    /// Adds `member` to `entries`, and returns whether it was not there.
    pub fn insert_entry(
        &mut self,
        __vitrina_member: ::vitrina::Member<BTreeSet<[u8; 2]>>,
    ) -> ::core::primitive::bool
    where
        ::vitrina::__private::Via<
            ::vitrina::Member<BTreeSet<[u8; 2]>>,
            (Self,),
        >: ::core::marker::Sized,
        BTreeSet<[u8; 2]>: ::vitrina::Set<Member = [T; 2]>,
        T: ::core::marker::Sized,
    {
        <BTreeSet<
            [u8; 2],
        > as ::vitrina::Set>::insert(&mut self.entries, __vitrina_member)
    }
}
