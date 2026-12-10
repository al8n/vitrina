pub struct S<T> {
    x: T,
    y: u8,
}
impl<T> S<T> {
    /// Returns the default value of `x`.
    #[cfg(all())]
    fn default_x() -> T
    where
        T: Make,
    {
        T::make()
    }
    /// Returns the default value of `y`.
    #[cfg(any())]
    fn default_y() -> u8
    where
        T: DisabledTrait,
    {
        0
    }
    #[cfg(all(not(all()), not(any())))]
    /// Creates a new instance.
    pub fn new() -> Self {
        Self {
            x: {
                #[allow(clippy::match_single_binding)]
                match () {
                    #[cfg(not(all()))]
                    () => T::make(),
                    #[cfg(all())]
                    () => Self::default_x(),
                }
            },
            y: {
                #[allow(clippy::match_single_binding)]
                match () {
                    #[cfg(not(any()))]
                    () => 0,
                    #[cfg(any())]
                    () => Self::default_y(),
                }
            },
        }
    }
    #[cfg(all(all(), not(any())))]
    /// Creates a new instance.
    pub fn new() -> Self
    where
        T: Make,
    {
        Self {
            x: {
                #[allow(clippy::match_single_binding)]
                match () {
                    #[cfg(not(all()))]
                    () => T::make(),
                    #[cfg(all())]
                    () => Self::default_x(),
                }
            },
            y: {
                #[allow(clippy::match_single_binding)]
                match () {
                    #[cfg(not(any()))]
                    () => 0,
                    #[cfg(any())]
                    () => Self::default_y(),
                }
            },
        }
    }
    #[cfg(all(not(all()), any()))]
    /// Creates a new instance.
    pub fn new() -> Self
    where
        T: DisabledTrait,
    {
        Self {
            x: {
                #[allow(clippy::match_single_binding)]
                match () {
                    #[cfg(not(all()))]
                    () => T::make(),
                    #[cfg(all())]
                    () => Self::default_x(),
                }
            },
            y: {
                #[allow(clippy::match_single_binding)]
                match () {
                    #[cfg(not(any()))]
                    () => 0,
                    #[cfg(any())]
                    () => Self::default_y(),
                }
            },
        }
    }
    #[cfg(all(all(), any()))]
    /// Creates a new instance.
    pub fn new() -> Self
    where
        T: Make,
        T: DisabledTrait,
    {
        Self {
            x: {
                #[allow(clippy::match_single_binding)]
                match () {
                    #[cfg(not(all()))]
                    () => T::make(),
                    #[cfg(all())]
                    () => Self::default_x(),
                }
            },
            y: {
                #[allow(clippy::match_single_binding)]
                match () {
                    #[cfg(not(any()))]
                    () => 0,
                    #[cfg(any())]
                    () => Self::default_y(),
                }
            },
        }
    }
}
#[cfg(all(not(all()), not(any())))]
#[automatically_derived]
impl<T> ::core::default::Default for S<T> {
    fn default() -> Self {
        Self::new()
    }
}
#[cfg(all(all(), not(any())))]
#[automatically_derived]
impl<T> ::core::default::Default for S<T>
where
    T: Make,
{
    fn default() -> Self {
        Self::new()
    }
}
#[cfg(all(not(all()), any()))]
#[automatically_derived]
impl<T> ::core::default::Default for S<T>
where
    T: DisabledTrait,
{
    fn default() -> Self {
        Self::new()
    }
}
#[cfg(all(all(), any()))]
#[automatically_derived]
impl<T> ::core::default::Default for S<T>
where
    T: Make,
    T: DisabledTrait,
{
    fn default() -> Self {
        Self::new()
    }
}
