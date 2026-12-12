#[deprecated = "old list"]
pub enum List {
    End,
    Tail(::std::boxed::Box<List>),
}
const _: () = {
    #[allow(deprecated)]
    type __VitrinaItem = List;
    impl __VitrinaItem {
        /// Returns whether `self` is `End`.
        pub const fn is_end(&self) -> ::core::primitive::bool {
            #[allow(deprecated)]
            {
                ::core::matches!(self, Self::End)
            }
        }
        /// Returns whether `self` is `Tail`.
        pub const fn is_tail(&self) -> ::core::primitive::bool {
            #[allow(deprecated)]
            {
                ::core::matches!(self, Self::Tail(..))
            }
        }
        /// Returns the payload of `Tail`, panicking on any other variant.
        pub fn unwrap_tail(self) -> ::std::boxed::Box<Self> {
            #[allow(deprecated)]
            {
                match self {
                    Self::Tail(__vitrina_value) => __vitrina_value,
                    ref __vitrina_other => {
                        ::core::panic!(
                            "{}",
                            Self::__vitrina_variant_name(__vitrina_other),
                        )
                    }
                }
            }
        }
        /// Returns a reference to the payload of `Tail`, panicking on any other variant.
        pub const fn unwrap_tail_ref(&self) -> &::std::boxed::Box<Self> {
            #[allow(deprecated)]
            {
                match *self {
                    Self::Tail(ref __vitrina_value) => __vitrina_value,
                    _ => ::core::panic!("{}", Self::__vitrina_variant_name(self)),
                }
            }
        }
        /// Returns a mutable reference to the payload of `Tail`, panicking on any other variant.
        pub const fn unwrap_tail_mut(&mut self) -> &mut ::std::boxed::Box<Self> {
            #[allow(deprecated)]
            {
                match *self {
                    Self::Tail(ref mut __vitrina_value) => __vitrina_value,
                    _ => ::core::panic!("{}", Self::__vitrina_variant_name(self)),
                }
            }
        }
        /// Returns the payload of `Tail`, or `Err(self)` on any other variant.
        pub fn try_unwrap_tail(
            self,
        ) -> ::core::result::Result<::std::boxed::Box<Self>, Self> {
            #[allow(deprecated)]
            {
                match self {
                    Self::Tail(__vitrina_value) => {
                        ::core::result::Result::Ok(__vitrina_value)
                    }
                    __vitrina_other => ::core::result::Result::Err(__vitrina_other),
                }
            }
        }
        /// Returns a reference to the payload of `Tail`, or `Err(self)` on any other variant.
        pub const fn try_unwrap_tail_ref(
            &self,
        ) -> ::core::result::Result<&::std::boxed::Box<Self>, &Self> {
            #[allow(deprecated)]
            {
                match *self {
                    Self::Tail(ref __vitrina_value) => {
                        ::core::result::Result::Ok(__vitrina_value)
                    }
                    _ => ::core::result::Result::Err(self),
                }
            }
        }
        /// Returns a mutable reference to the payload of `Tail`, or `Err(self)` on any other variant.
        pub const fn try_unwrap_tail_mut(
            &mut self,
        ) -> ::core::result::Result<&mut ::std::boxed::Box<Self>, &mut Self> {
            #[allow(deprecated)]
            {
                match *self {
                    Self::Tail(ref mut __vitrina_value) => {
                        ::core::result::Result::Ok(__vitrina_value)
                    }
                    _ => ::core::result::Result::Err(self),
                }
            }
        }
        #[allow(deprecated)]
        const fn __vitrina_variant_name(&self) -> &'static ::core::primitive::str {
            match *self {
                Self::End => "unexpected variant `End`",
                Self::Tail(..) => "unexpected variant `Tail`",
            }
        }
    }
};
