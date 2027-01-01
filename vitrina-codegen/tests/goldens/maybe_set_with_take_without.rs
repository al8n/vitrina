pub struct S<T> {
    timeout: Option<u64>,
    value: T,
}
#[allow(rustdoc::all)]
impl<T> S<T> {
    /// Clears `timeout`.
    pub const fn clear_timeout(&mut self) -> &mut Self {
        ::vitrina::__private::__assert_optional::<Option<u64>>();
        self.timeout = ::core::option::Option::None;
        self
    }
    /// Updates `timeout` in place with `f`.
    pub fn update_timeout(
        &mut self,
        __vitrina_f: impl ::core::ops::FnOnce(&mut Option<u64>),
    ) -> &mut Self {
        __vitrina_f(&mut self.timeout);
        self
    }
    /// Sets `timeout` to `value` (or `None` to clear it).
    pub const fn maybe_set_timeout(
        &mut self,
        __vitrina_value: ::core::option::Option<::vitrina::Inner<Option<u64>>>,
    ) -> &mut Self {
        self.timeout = __vitrina_value;
        self
    }
    /// Sets `timeout` to `value` (or `None` to clear it) and returns `self`.
    #[must_use]
    pub const fn maybe_with_timeout(
        mut self,
        __vitrina_value: ::core::option::Option<::vitrina::Inner<Option<u64>>>,
    ) -> Self
    where
        Self: ::core::marker::Sized,
    {
        self.timeout = __vitrina_value;
        self
    }
    /// Clears `timeout` and returns `self`.
    #[must_use]
    pub const fn without_timeout(mut self) -> Self
    where
        Self: ::core::marker::Sized,
    {
        ::vitrina::__private::__assert_optional::<Option<u64>>();
        self.timeout = ::core::option::Option::None;
        self
    }
    /// Takes `timeout` out, leaving the default of its type.
    pub fn take_timeout(&mut self) -> Option<u64> {
        ::core::mem::take(&mut self.timeout)
    }
    /// Clears `value`.
    pub fn clear_value(&mut self) -> &mut Self
    where
        T: ::core::default::Default,
    {
        self.value = ::core::default::Default::default();
        self
    }
    /// Updates `value` in place with `f`.
    pub fn update_value(
        &mut self,
        __vitrina_f: impl ::core::ops::FnOnce(&mut T),
    ) -> &mut Self {
        __vitrina_f(&mut self.value);
        self
    }
    /// Clears `value` and returns `self`.
    #[must_use]
    pub fn without_value(mut self) -> Self
    where
        T: ::core::default::Default,
        Self: ::core::marker::Sized,
    {
        self.value = ::core::default::Default::default();
        self
    }
    /// Takes `value` out, leaving the default of its type.
    pub fn take_value(&mut self) -> T
    where
        T: ::core::default::Default,
    {
        ::core::mem::take(&mut self.value)
    }
}
