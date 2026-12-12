#[deprecated = "old tree"]
pub struct Node<T = u32> {
    val: T,
    next: ::core::option::Option<::std::boxed::Box<Node<T>>>,
    fixed: ::core::option::Option<::std::boxed::Box<Node<u8>>>,
    defaulted: ::core::option::Option<::std::boxed::Box<Node>>,
}
const _: () = {
    #[allow(deprecated)]
    type __VitrinaItem<T = u32> = Node<T>;
    impl<T> __VitrinaItem<T> {
        /// Creates a new instance.
        pub fn new(
            val: T,
            next: ::core::option::Option<::std::boxed::Box<Self>>,
            fixed: ::core::option::Option<::std::boxed::Box<__VitrinaItem<u8>>>,
            defaulted: ::core::option::Option<::std::boxed::Box<__VitrinaItem>>,
        ) -> Self
        where
            T: ::core::marker::Sized,
        {
            Self {
                #[allow(deprecated)]
                val,
                #[allow(deprecated)]
                next,
                #[allow(deprecated)]
                fixed,
                #[allow(deprecated)]
                defaulted,
            }
        }
        /// Returns a reference to `val`.
        pub fn val(&self) -> &T {
            {
                #[allow(deprecated)]
                let __vitrina_dep = &self.val;
                __vitrina_dep
            }
        }
        /// Sets `val`.
        pub fn set_val(&mut self, __vitrina_value: T) -> &mut Self
        where
            T: ::core::marker::Sized,
        {
            let __vitrina_rhs = __vitrina_value;
            #[allow(deprecated)]
            {
                self.val = __vitrina_rhs;
            }
            self
        }
        /// Returns a reference to `next`.
        pub fn next(&self) -> &::core::option::Option<::std::boxed::Box<Self>> {
            {
                #[allow(deprecated)]
                let __vitrina_dep = &self.next;
                __vitrina_dep
            }
        }
        /// Sets `next`.
        pub fn set_next(
            &mut self,
            __vitrina_value: ::core::option::Option<::std::boxed::Box<Self>>,
        ) -> &mut Self {
            let __vitrina_rhs = __vitrina_value;
            #[allow(deprecated)]
            {
                self.next = __vitrina_rhs;
            }
            self
        }
        /// Returns a reference to `fixed`.
        pub fn fixed(
            &self,
        ) -> &::core::option::Option<::std::boxed::Box<__VitrinaItem<u8>>> {
            {
                #[allow(deprecated)]
                let __vitrina_dep = &self.fixed;
                __vitrina_dep
            }
        }
        /// Sets `fixed`.
        pub fn set_fixed(
            &mut self,
            __vitrina_value: ::core::option::Option<::std::boxed::Box<__VitrinaItem<u8>>>,
        ) -> &mut Self {
            let __vitrina_rhs = __vitrina_value;
            #[allow(deprecated)]
            {
                self.fixed = __vitrina_rhs;
            }
            self
        }
        /// Returns a reference to `defaulted`.
        pub fn defaulted(
            &self,
        ) -> &::core::option::Option<::std::boxed::Box<__VitrinaItem>> {
            {
                #[allow(deprecated)]
                let __vitrina_dep = &self.defaulted;
                __vitrina_dep
            }
        }
        /// Sets `defaulted`.
        pub fn set_defaulted(
            &mut self,
            __vitrina_value: ::core::option::Option<::std::boxed::Box<__VitrinaItem>>,
        ) -> &mut Self {
            let __vitrina_rhs = __vitrina_value;
            #[allow(deprecated)]
            {
                self.defaulted = __vitrina_rhs;
            }
            self
        }
    }
};
