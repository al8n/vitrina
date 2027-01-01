#[deprecated = "old tree"]
pub struct Node<T = u32> {
    val: T,
    next: Option<Box<Node<T>>>,
    fixed: Option<Box<Node<u8>>>,
    defaulted: Option<Box<Node>>,
}
const _: () = {
    #[allow(deprecated)]
    type __VitrinaItem<T> = Node<T>;
    #[allow(rustdoc::all)]
    impl<T> __VitrinaItem<T> {
        /// Creates a new instance.
        #[allow(deprecated)]
        pub fn new(
            val: T,
            next: Option<Box<Node<T>>>,
            fixed: Option<Box<Node<u8>>>,
            defaulted: Option<Box<Node>>,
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
        #[allow(deprecated)]
        pub fn next(&self) -> &Option<Box<Node<T>>> {
            {
                #[allow(deprecated)]
                let __vitrina_dep = &self.next;
                __vitrina_dep
            }
        }
        /// Sets `next`.
        #[allow(deprecated)]
        pub fn set_next(&mut self, __vitrina_value: Option<Box<Node<T>>>) -> &mut Self {
            let __vitrina_rhs = __vitrina_value;
            #[allow(deprecated)]
            {
                self.next = __vitrina_rhs;
            }
            self
        }
        /// Returns a reference to `fixed`.
        #[allow(deprecated)]
        pub fn fixed(&self) -> &Option<Box<Node<u8>>> {
            {
                #[allow(deprecated)]
                let __vitrina_dep = &self.fixed;
                __vitrina_dep
            }
        }
        /// Sets `fixed`.
        #[allow(deprecated)]
        pub fn set_fixed(
            &mut self,
            __vitrina_value: Option<Box<Node<u8>>>,
        ) -> &mut Self {
            let __vitrina_rhs = __vitrina_value;
            #[allow(deprecated)]
            {
                self.fixed = __vitrina_rhs;
            }
            self
        }
        /// Returns a reference to `defaulted`.
        #[allow(deprecated)]
        pub fn defaulted(&self) -> &Option<Box<Node>> {
            {
                #[allow(deprecated)]
                let __vitrina_dep = &self.defaulted;
                __vitrina_dep
            }
        }
        /// Sets `defaulted`.
        #[allow(deprecated)]
        pub fn set_defaulted(
            &mut self,
            __vitrina_value: Option<Box<Node>>,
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
