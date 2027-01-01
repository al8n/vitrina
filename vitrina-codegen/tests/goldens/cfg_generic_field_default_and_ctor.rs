pub struct S<T> {
    marker: ::core::marker::PhantomData<T>,
    base: u8,
    #[cfg(any())]
    extra: Missing<T>,
}
#[allow(rustdoc::all)]
impl<T> S<T> {
    #[cfg(not(any()))]
    /// Creates a new instance.
    pub fn new(marker: ::core::marker::PhantomData<T>, base: u8) -> Self {
        Self {
            marker,
            base,
            #[cfg(any())]
            extra: ::core::default::Default::default(),
        }
    }
    #[cfg(any())]
    /// Creates a new instance.
    pub fn new(marker: ::core::marker::PhantomData<T>, base: u8) -> Self
    where
        Missing<T>: ::core::default::Default,
    {
        Self {
            marker,
            base,
            #[cfg(any())]
            extra: ::core::default::Default::default(),
        }
    }
}
#[cfg(not(any()))]
#[automatically_derived]
#[allow(rustdoc::all)]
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
#[allow(rustdoc::all)]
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
