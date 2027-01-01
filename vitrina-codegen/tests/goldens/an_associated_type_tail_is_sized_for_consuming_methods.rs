pub struct S<A: Store> {
    head: u8,
    tail: A::Tail,
}
#[allow(rustdoc::all)]
impl<A: Store> S<A> {
    /// Returns `head` by value, consuming `self`.
    pub fn into_head(self) -> u8
    where
        Self: ::core::marker::Sized,
    {
        self.head
    }
    /// Sets `head` and returns `self`.
    #[must_use]
    pub fn with_head(mut self, __vitrina_value: u8) -> Self
    where
        Self: ::core::marker::Sized,
    {
        self.head = __vitrina_value;
        self
    }
    /// Returns `tail` by value, consuming `self`.
    pub fn into_tail(self) -> A::Tail
    where
        A::Tail: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        self.tail
    }
    /// Sets `tail` and returns `self`.
    #[must_use]
    pub fn with_tail(mut self, __vitrina_value: A::Tail) -> Self
    where
        A::Tail: ::core::marker::Sized,
        Self: ::core::marker::Sized,
    {
        self.tail = __vitrina_value;
        self
    }
}
