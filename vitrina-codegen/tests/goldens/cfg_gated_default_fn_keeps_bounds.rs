pub struct S<T> {
    x: T,
    y: u8,
}
impl<T> S<T> {
    /// Returns the default value of `x`.
    #[cfg(all())]
    fn default_x() -> T
    where
        T: ::core::marker::Sized,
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
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_0() -> T
    where
        T: ::core::marker::Sized,
    {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(all()))]
            () => T::make(),
            #[cfg(all())]
            () => Self::default_x(),
        }
    }
    #[cfg(all(all(), not(any())))]
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_0() -> T
    where
        T: ::core::marker::Sized,
        T: Make,
    {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(all()))]
            () => T::make(),
            #[cfg(all())]
            () => Self::default_x(),
        }
    }
    #[cfg(all(not(all()), any()))]
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_0() -> T
    where
        T: ::core::marker::Sized,
        T: DisabledTrait,
    {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(all()))]
            () => T::make(),
            #[cfg(all())]
            () => Self::default_x(),
        }
    }
    #[cfg(all(all(), any()))]
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_0() -> T
    where
        T: ::core::marker::Sized,
        T: Make,
        T: DisabledTrait,
    {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(all()))]
            () => T::make(),
            #[cfg(all())]
            () => Self::default_x(),
        }
    }
    #[cfg(all(not(all()), not(any())))]
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_1() -> u8
    where
        T: ::core::marker::Sized,
    {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(any()))]
            () => 0,
            #[cfg(any())]
            () => Self::default_y(),
        }
    }
    #[cfg(all(all(), not(any())))]
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_1() -> u8
    where
        T: ::core::marker::Sized,
        T: Make,
    {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(any()))]
            () => 0,
            #[cfg(any())]
            () => Self::default_y(),
        }
    }
    #[cfg(all(not(all()), any()))]
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_1() -> u8
    where
        T: ::core::marker::Sized,
        T: DisabledTrait,
    {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(any()))]
            () => 0,
            #[cfg(any())]
            () => Self::default_y(),
        }
    }
    #[cfg(all(all(), any()))]
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_0_1() -> u8
    where
        T: ::core::marker::Sized,
        T: Make,
        T: DisabledTrait,
    {
        #[allow(clippy::match_single_binding)]
        match () {
            #[cfg(not(any()))]
            () => 0,
            #[cfg(any())]
            () => Self::default_y(),
        }
    }
    #[cfg(all(not(all()), not(any())))]
    /// Creates a new instance.
    pub fn new() -> Self
    where
        T: ::core::marker::Sized,
    {
        Self {
            x: Self::__vitrina_ctor_0_0(),
            y: Self::__vitrina_ctor_0_1(),
        }
    }
    #[cfg(all(all(), not(any())))]
    /// Creates a new instance.
    pub fn new() -> Self
    where
        T: ::core::marker::Sized,
        T: Make,
    {
        Self {
            x: Self::__vitrina_ctor_0_0(),
            y: Self::__vitrina_ctor_0_1(),
        }
    }
    #[cfg(all(not(all()), any()))]
    /// Creates a new instance.
    pub fn new() -> Self
    where
        T: ::core::marker::Sized,
        T: DisabledTrait,
    {
        Self {
            x: Self::__vitrina_ctor_0_0(),
            y: Self::__vitrina_ctor_0_1(),
        }
    }
    #[cfg(all(all(), any()))]
    /// Creates a new instance.
    pub fn new() -> Self
    where
        T: ::core::marker::Sized,
        T: Make,
        T: DisabledTrait,
    {
        Self {
            x: Self::__vitrina_ctor_0_0(),
            y: Self::__vitrina_ctor_0_1(),
        }
    }
}
#[cfg(all(not(all()), not(any())))]
#[automatically_derived]
impl<T> ::core::default::Default for S<T>
where
    T: ::core::marker::Sized,
{
    fn default() -> Self {
        Self::new()
    }
}
#[cfg(all(all(), not(any())))]
#[automatically_derived]
impl<T> ::core::default::Default for S<T>
where
    T: ::core::marker::Sized,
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
    T: ::core::marker::Sized,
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
    T: ::core::marker::Sized,
    T: Make,
    T: DisabledTrait,
{
    fn default() -> Self {
        Self::new()
    }
}
