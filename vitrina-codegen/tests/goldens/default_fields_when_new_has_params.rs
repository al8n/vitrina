pub struct S<T> {
    item: T,
    count: usize,
}
impl<T> S<T> {
    /// Creates a new instance.
    pub fn new(__vitrina_item: T) -> Self {
        Self {
            item: __vitrina_item,
            count: 1,
        }
    }
}
#[automatically_derived]
impl<T> ::core::default::Default for S<T>
where
    T: ::core::default::Default,
    T: ::core::clone::Clone,
{
    fn default() -> Self {
        Self {
            item: ::core::default::Default::default(),
            count: 1,
        }
    }
}
