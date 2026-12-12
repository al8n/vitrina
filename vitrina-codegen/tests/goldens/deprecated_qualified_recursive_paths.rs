#[deprecated = "old tree"]
pub struct Node<T = u32> {
    val: T,
    tail: Option<Box<self::Node<T>>>,
    root: Option<Box<crate::goldens::deprecated_qualified_recursive_paths::Node>>,
    other: other::Node<u8, u16>,
}
const _: () = {
    #[allow(deprecated)]
    type __VitrinaItem<T = u32> = Node<T>;
    #[allow(deprecated)]
    #[allow(type_alias_bounds)]
    type __VitrinaPath0<__Vitrina0: ?::core::marker::Sized> = self::Node<__Vitrina0>;
    #[allow(deprecated)]
    type __VitrinaPath1 = crate::goldens::deprecated_qualified_recursive_paths::Node;
    impl<T> __VitrinaItem<T> {
        /// Creates a new instance.
        pub fn new(
            val: T,
            tail: Option<Box<__VitrinaPath0<T>>>,
            root: Option<Box<__VitrinaPath1>>,
            other: other::Node<u8, u16>,
        ) -> Self
        where
            T: ::core::marker::Sized,
        {
            Self {
                #[allow(deprecated)]
                val,
                #[allow(deprecated)]
                tail,
                #[allow(deprecated)]
                root,
                #[allow(deprecated)]
                other,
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
        /// Returns a reference to `tail`.
        pub fn tail(&self) -> &Option<Box<__VitrinaPath0<T>>> {
            {
                #[allow(deprecated)]
                let __vitrina_dep = &self.tail;
                __vitrina_dep
            }
        }
        /// Sets `tail`.
        pub fn set_tail(
            &mut self,
            __vitrina_value: Option<Box<__VitrinaPath0<T>>>,
        ) -> &mut Self {
            let __vitrina_rhs = __vitrina_value;
            #[allow(deprecated)]
            {
                self.tail = __vitrina_rhs;
            }
            self
        }
        /// Returns a reference to `root`.
        pub fn root(&self) -> &Option<Box<__VitrinaPath1>> {
            {
                #[allow(deprecated)]
                let __vitrina_dep = &self.root;
                __vitrina_dep
            }
        }
        /// Returns a reference to `other`.
        pub fn other(&self) -> &other::Node<u8, u16> {
            {
                #[allow(deprecated)]
                let __vitrina_dep = &self.other;
                __vitrina_dep
            }
        }
    }
};
