pub struct S {
    child: Option<Box<Self>>,
    value: u32,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns the view of `child`.
    pub const fn child(&self) -> ::vitrina::View<'_, Option<Box<Self>>> {
        <<Option<
            Box<Self>,
        > as ::vitrina::ConstViewable>::Viewer>::view(
            &<Option<Box<Self>> as ::vitrina::ConstViewable>::VIEWER,
            &self.child,
        )
    }
    /// Returns the mutable view of `child`.
    pub const fn child_mut(&mut self) -> ::vitrina::ViewMut<'_, Option<Box<Self>>> {
        <<Option<
            Box<Self>,
        > as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
            &<Option<Box<Self>> as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.child,
        )
    }
    /// Returns the view of `value`.
    pub const fn value(&self) -> ::vitrina::View<'_, u32> {
        <<u32 as ::vitrina::ConstViewable>::Viewer>::view(
            &<u32 as ::vitrina::ConstViewable>::VIEWER,
            &self.value,
        )
    }
    /// Returns the mutable view of `value`.
    pub const fn value_mut(&mut self) -> ::vitrina::ViewMut<'_, u32> {
        <<u32 as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
            &<u32 as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.value,
        )
    }
}
