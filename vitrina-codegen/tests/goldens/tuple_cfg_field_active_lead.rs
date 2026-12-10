pub struct S(#[cfg(all())] u8, u16, u32);
impl S {
    /// Creates a new instance.
    pub const fn new(
        #[cfg(all())]
        __vitrina_lead: u8,
        __vitrina_mid: u16,
        __vitrina_tail: u32,
    ) -> Self {
        Self(#[cfg(all())] __vitrina_lead, __vitrina_mid, __vitrina_tail)
    }
    #[cfg(all())]
    /// Returns the view of `lead`.
    pub const fn lead(&self) -> ::vitrina::View<'_, u8> {
        <<u8 as ::vitrina::ConstViewable>::Viewer>::view(
            &<u8 as ::vitrina::ConstViewable>::VIEWER,
            &self.0,
        )
    }
    /// Returns the view of `mid`.
    pub const fn mid(&self) -> ::vitrina::View<'_, u16> {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(all()))]
            () => {
                <<u16 as ::vitrina::ConstViewable>::Viewer>::view(
                    &<u16 as ::vitrina::ConstViewable>::VIEWER,
                    &self.0,
                )
            }
            #[cfg(all())]
            () => {
                <<u16 as ::vitrina::ConstViewable>::Viewer>::view(
                    &<u16 as ::vitrina::ConstViewable>::VIEWER,
                    &self.1,
                )
            }
        }
    }
    /// Returns the mutable view of `mid`.
    pub const fn mid_mut(&mut self) -> ::vitrina::ViewMut<'_, u16> {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(all()))]
            () => {
                <<u16 as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
                    &<u16 as ::vitrina::ConstViewableMut>::VIEWER_MUT,
                    &mut self.0,
                )
            }
            #[cfg(all())]
            () => {
                <<u16 as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
                    &<u16 as ::vitrina::ConstViewableMut>::VIEWER_MUT,
                    &mut self.1,
                )
            }
        }
    }
    /// Returns `mid` by value, consuming `self`.
    pub const fn into_mid(self) -> u16 {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(all()))]
            () => self.0,
            #[cfg(all())]
            () => self.1,
        }
    }
    /// Sets `mid`.
    pub const fn set_mid(&mut self, __vitrina_value: u16) -> &mut Self {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(all()))]
            () => {
                self.0 = __vitrina_value;
            }
            #[cfg(all())]
            () => {
                self.1 = __vitrina_value;
            }
        }
        self
    }
    /// Sets `mid` and returns `self`.
    #[must_use]
    pub const fn with_mid(mut self, __vitrina_value: u16) -> Self {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(all()))]
            () => {
                self.0 = __vitrina_value;
            }
            #[cfg(all())]
            () => {
                self.1 = __vitrina_value;
            }
        }
        self
    }
    /// Returns the view of `tail`.
    pub const fn tail(&self) -> ::vitrina::View<'_, u32> {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(all()))]
            () => {
                <<u32 as ::vitrina::ConstViewable>::Viewer>::view(
                    &<u32 as ::vitrina::ConstViewable>::VIEWER,
                    &self.1,
                )
            }
            #[cfg(all())]
            () => {
                <<u32 as ::vitrina::ConstViewable>::Viewer>::view(
                    &<u32 as ::vitrina::ConstViewable>::VIEWER,
                    &self.2,
                )
            }
        }
    }
}
