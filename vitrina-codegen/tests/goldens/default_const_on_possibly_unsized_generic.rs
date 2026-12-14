pub struct S<T: Seed + ?Sized> {
    head: u8,
    tail: T,
}
impl<T: Seed + ?Sized> S<T> {
    /// Returns a copy of `head`.
    pub fn head(&self) -> u8 {
        self.head
    }
}
#[allow(clippy::needless_maybe_sized)]
impl<T: Seed + ?Sized> S<T>
where
    T: ::core::marker::Sized,
{
    /// The default value of `tail`.
    pub const DEFAULT_TAIL: T = T::SEED;
}
