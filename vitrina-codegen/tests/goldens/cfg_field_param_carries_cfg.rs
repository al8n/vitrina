pub struct S {
    plain: u8,
    #[cfg(test)]
    on: u8,
    #[cfg(any())]
    off: u8,
}
impl S {
    /// Creates a new instance.
    pub fn new(
        __vitrina_plain: u8,
        #[cfg(test)]
        __vitrina_on: u8,
        #[cfg(any())]
        __vitrina_off: u8,
    ) -> Self {
        Self {
            plain: __vitrina_plain,
            #[cfg(test)]
            on: __vitrina_on,
            #[cfg(any())]
            off: __vitrina_off,
        }
    }
}
#[automatically_derived]
impl ::core::default::Default for S {
    fn default() -> Self {
        Self {
            plain: ::core::default::Default::default(),
            #[cfg(test)]
            on: ::core::default::Default::default(),
            #[cfg(any())]
            off: ::core::default::Default::default(),
        }
    }
}
