pub struct S {
    x: u8,
    #[cfg(any())]
    extra: u8,
}
impl S {
    /// Creates a new instance.
    #[cfg(all())]
    pub fn make(#[cfg(any())] __vitrina_extra: u8) -> Self {
        Self {
            x: 7,
            #[cfg(any())]
            extra: __vitrina_extra,
        }
    }
}
#[cfg(all())]
#[cfg(any())]
const _: () = {
    ::core::compile_error!(
        "`default = make` cannot delegate to `make` while `extra` is a constructor parameter"
    );
};
#[cfg(all())]
#[cfg(not(any()))]
#[automatically_derived]
impl ::core::default::Default for S {
    fn default() -> Self {
        Self::make()
    }
}
