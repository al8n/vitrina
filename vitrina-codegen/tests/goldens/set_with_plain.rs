pub struct S {
    port: u16,
    name: String,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns the view of `port`.
    pub fn port(&self) -> ::vitrina::View<'_, u16> {
        <u16 as ::vitrina::Viewable>::view(&self.port)
    }
    /// Sets `port`.
    pub const fn set_port(&mut self, __vitrina_value: u16) -> &mut Self {
        self.port = __vitrina_value;
        self
    }
    /// Sets `port`.
    pub(crate) fn set_port_plus(&mut self, __vitrina_value: u16) -> &mut Self {
        self.port = __vitrina_value;
        self
    }
    /// Sets `port` and returns `self`.
    #[must_use]
    pub const fn with_port(mut self, __vitrina_value: u16) -> Self {
        self.port = __vitrina_value;
        self
    }
    /// Returns the view of `name`.
    pub fn name(&self) -> ::vitrina::View<'_, String> {
        <String as ::vitrina::Viewable>::view(&self.name)
    }
    /// Sets `name`.
    pub fn set_name(&mut self, __vitrina_value: String) -> &mut Self {
        self.name = __vitrina_value;
        self
    }
    /// Sets `name` and returns `self`.
    #[must_use]
    #[inline]
    pub fn named(mut self, __vitrina_value: String) -> Self {
        self.name = __vitrina_value;
        self
    }
}
