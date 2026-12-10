pub struct S<T> {
    base: u8,
    #[cfg(any())]
    extra: Missing<T>,
}
impl<T> S<T> {
    #[cfg(not(any()))]
    /// Creates a new instance.
    pub fn new(__vitrina_base: u8) -> Self {
        Self {
            base: __vitrina_base,
            #[cfg(any())]
            extra: ::core::default::Default::default(),
        }
    }
    #[cfg(any())]
    /// Creates a new instance.
    pub fn new(__vitrina_base: u8) -> Self
    where
        Missing<T>: ::core::default::Default,
    {
        Self {
            base: __vitrina_base,
            #[cfg(any())]
            extra: ::core::default::Default::default(),
        }
    }
}
#[cfg(not(any()))]
#[automatically_derived]
impl<T> ::core::default::Default for S<T> {
    fn default() -> Self {
        Self {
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
    Missing<T>: ::core::default::Default,
{
    fn default() -> Self {
        Self {
            base: ::core::default::Default::default(),
            #[cfg(any())]
            extra: ::core::default::Default::default(),
        }
    }
}
