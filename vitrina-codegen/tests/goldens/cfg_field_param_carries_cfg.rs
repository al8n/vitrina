pub struct S {
    plain: u8,
    #[cfg(test)]
    on: u8,
    #[cfg(any())]
    off: u8,
}
#[allow(rustdoc::all)]
impl S {
    /// Creates a new instance.
    pub fn new(plain: u8, #[cfg(test)] on: u8, #[cfg(any())] off: u8) -> Self {
        Self {
            plain,
            #[cfg(test)]
            on,
            #[cfg(any())]
            off,
        }
    }
}
#[automatically_derived]
#[allow(rustdoc::all)]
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
