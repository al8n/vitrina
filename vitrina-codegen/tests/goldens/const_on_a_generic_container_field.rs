pub struct S<'a, T> {
    tags: Vec<T>,
    borrowed: &'a T,
    boxed: Option<Box<T>>,
    nested: Option<Vec<T>>,
}
#[allow(single_use_lifetimes, clippy::needless_lifetimes)]
impl<'a, T> S<'a, T> {
    /// Returns the view of `tags`.
    pub const fn tags(&self) -> ::vitrina::View<'_, Vec<T>> {
        <<Vec<
            T,
        > as ::vitrina::ConstViewable>::Viewer>::view(
            &<Vec<T> as ::vitrina::ConstViewable>::VIEWER,
            &self.tags,
        )
    }
    /// Returns the mutable view of `tags`.
    pub const fn tags_mut(&mut self) -> ::vitrina::ViewMut<'_, Vec<T>> {
        <<Vec<
            T,
        > as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
            &<Vec<T> as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.tags,
        )
    }
    /// Returns the view of `borrowed`.
    pub const fn borrowed(&self) -> ::vitrina::View<'_, &'a T> {
        <<&'a T as ::vitrina::ConstViewable>::Viewer>::view(
            &<&'a T as ::vitrina::ConstViewable>::VIEWER,
            &self.borrowed,
        )
    }
    /// Returns the mutable view of `borrowed`.
    pub const fn borrowed_mut(&mut self) -> ::vitrina::ViewMut<'_, &'a T> {
        <<&'a T as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
            &<&'a T as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.borrowed,
        )
    }
    /// Returns the view of `boxed`.
    pub const fn boxed(&self) -> ::vitrina::View<'_, Option<Box<T>>> {
        <<Option<
            Box<T>,
        > as ::vitrina::ConstViewable>::Viewer>::view(
            &<Option<Box<T>> as ::vitrina::ConstViewable>::VIEWER,
            &self.boxed,
        )
    }
    /// Returns the mutable view of `boxed`.
    pub const fn boxed_mut(&mut self) -> ::vitrina::ViewMut<'_, Option<Box<T>>> {
        <<Option<
            Box<T>,
        > as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
            &<Option<Box<T>> as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.boxed,
        )
    }
    /// Returns the view of `nested`.
    pub const fn nested(&self) -> ::vitrina::View<'_, Option<Vec<T>>> {
        <<Option<
            Vec<T>,
        > as ::vitrina::ConstViewable>::Viewer>::view(
            &<Option<Vec<T>> as ::vitrina::ConstViewable>::VIEWER,
            &self.nested,
        )
    }
    /// Returns the mutable view of `nested`.
    pub const fn nested_mut(&mut self) -> ::vitrina::ViewMut<'_, Option<Vec<T>>> {
        <<Option<
            Vec<T>,
        > as ::vitrina::ConstViewableMut>::ViewerMut>::view_mut(
            &<Option<Vec<T>> as ::vitrina::ConstViewableMut>::VIEWER_MUT,
            &mut self.nested,
        )
    }
}
