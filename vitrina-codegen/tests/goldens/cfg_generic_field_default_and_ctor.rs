pub struct S<T> {
    marker: ::core::marker::PhantomData<T>,
    base: u8,
    #[cfg(any())]
    extra: Missing<T>,
}
impl<T> S<T> {
    #[cfg(not(any()))]
    /// Creates a new instance.
    pub fn new(
        __vitrina_marker: ::core::marker::PhantomData<T>,
        __vitrina_base: u8,
    ) -> Self {
        Self {
            marker: __vitrina_marker,
            base: __vitrina_base,
            #[cfg(any())]
            extra: ::core::default::Default::default(),
        }
    }
    #[cfg(any())]
    /// Creates a new instance.
    pub fn new(
        __vitrina_marker: ::core::marker::PhantomData<T>,
        __vitrina_base: u8,
    ) -> Self
    where
        Missing<T>: ::core::default::Default,
    {
        Self {
            marker: __vitrina_marker,
            base: __vitrina_base,
            #[cfg(any())]
            extra: ::core::default::Default::default(),
        }
    }
}
#[cfg(not(any()))]
#[automatically_derived]
impl<T> ::core::default::Default for S<T>
where
    ::core::marker::PhantomData<T>: ::core::default::Default,
{
    fn default() -> Self {
        Self {
            marker: ::core::default::Default::default(),
            base: ::core::default::Default::default(),
            #[cfg(any())]
            extra: ::core::default::Default::default(),
        }
    }
}
#[cfg(any())]
#[automatically_derived]
impl<T> ::core::default::Default for S<T>
where
    ::core::marker::PhantomData<T>: ::core::default::Default,
    Missing<T>: ::core::default::Default,
{
    fn default() -> Self {
        Self {
            marker: ::core::default::Default::default(),
            base: ::core::default::Default::default(),
            #[cfg(any())]
            extra: ::core::default::Default::default(),
        }
    }
}
