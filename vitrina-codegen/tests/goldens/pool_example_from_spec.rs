pub struct Pool {
    name: Name,
    size: usize,
    items: Vec<Item>,
    retries: u32,
}
impl Pool {
    #[inline(always)]
    #[allow(dead_code)]
    const fn __vitrina_ctor_0_1() -> usize {
        8
    }
    #[inline(always)]
    #[allow(dead_code)]
    const fn __vitrina_ctor_0_2() -> Vec<Item> {
        Vec::new()
    }
    /// Creates a new instance.
    pub const fn new(name: Name, retries: u32) -> Self {
        Self {
            name,
            size: Self::__vitrina_ctor_0_1(),
            items: Self::__vitrina_ctor_0_2(),
            retries,
        }
    }
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_1_1() -> usize {
        8
    }
    #[inline(always)]
    #[allow(dead_code)]
    #[allow(clippy::too_many_arguments)]
    fn __vitrina_ctor_1(
        __vitrina_name: Name,
        __vitrina_retries: u32,
        cap: usize,
    ) -> Self {
        Self {
            name: __vitrina_name,
            size: Self::__vitrina_ctor_1_1(),
            items: Vec::with_capacity(cap),
            retries: __vitrina_retries,
        }
    }
    /// Creates a new instance.
    pub fn with_capacity(name: Name, retries: u32, cap: usize) -> Self {
        Self::__vitrina_ctor_1(name, retries, cap)
    }
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_2_0(
        __vitrina_value: &str,
    ) -> ::core::result::Result<Name, ConfigError> {
        ::core::result::Result::map_err(
            parse_name(__vitrina_value),
            ::core::convert::From::from,
        )
    }
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_2_1() -> usize {
        8
    }
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_ctor_2_2() -> Vec<Item> {
        Vec::new()
    }
    /// Creates a new instance, returning an error if a conversion fails.
    pub fn try_new(
        name: &str,
        retries: u32,
    ) -> ::core::result::Result<Self, ConfigError> {
        ::core::result::Result::Ok(Self {
            name: Self::__vitrina_ctor_2_0(name)?,
            size: Self::__vitrina_ctor_2_1(),
            items: Self::__vitrina_ctor_2_2(),
            retries,
        })
    }
}
impl Pool {
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_default_1() -> usize {
        8
    }
}
impl Pool {
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_default_2() -> Vec<Item> {
        Vec::new()
    }
}
impl Pool {
    #[inline(always)]
    #[allow(dead_code)]
    fn __vitrina_default_3() -> u32 {
        3
    }
}
#[automatically_derived]
impl ::core::default::Default for Pool {
    fn default() -> Self {
        Self {
            name: ::core::default::Default::default(),
            size: Self::__vitrina_default_1(),
            items: Self::__vitrina_default_2(),
            retries: Self::__vitrina_default_3(),
        }
    }
}
