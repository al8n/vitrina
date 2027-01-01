pub struct S {
    plain: u8,
    #[cfg(test)]
    on: u8,
    #[cfg(any())]
    #[cfg(all())]
    off: u8,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns the view of `plain`.
    pub fn plain(&self) -> ::vitrina::View<'_, u8> {
        <u8 as ::vitrina::Viewable>::view(&self.plain)
    }
    /// Returns the mutable view of `plain`.
    pub fn plain_mut(&mut self) -> ::vitrina::ViewMut<'_, u8> {
        <u8 as ::vitrina::ViewableMut>::view_mut(&mut self.plain)
    }
    #[cfg(test)]
    /// Returns the view of `on`.
    pub fn on(&self) -> ::vitrina::View<'_, u8> {
        <u8 as ::vitrina::Viewable>::view(&self.on)
    }
    #[cfg(test)]
    /// Returns the mutable view of `on`.
    pub fn on_mut(&mut self) -> ::vitrina::ViewMut<'_, u8> {
        <u8 as ::vitrina::ViewableMut>::view_mut(&mut self.on)
    }
    #[cfg(any())]
    #[cfg(all())]
    /// Returns the view of `off`.
    pub fn off(&self) -> ::vitrina::View<'_, u8> {
        <u8 as ::vitrina::Viewable>::view(&self.off)
    }
    #[cfg(any())]
    #[cfg(all())]
    /// Returns the mutable view of `off`.
    pub fn off_mut(&mut self) -> ::vitrina::ViewMut<'_, u8> {
        <u8 as ::vitrina::ViewableMut>::view_mut(&mut self.off)
    }
}
