pub struct S {
    by_ref: Vec<u8>,
    by_copy: u32,
    by_as_ref: Option<String>,
}
#[allow(rustdoc::all)]
impl S {
    /// Returns a reference to `by_ref`.
    pub const fn by_ref(&self) -> &Vec<u8> {
        &self.by_ref
    }
    /// Returns a mutable reference to `by_ref`.
    pub const fn by_ref_mut(&mut self) -> &mut Vec<u8> {
        &mut self.by_ref
    }
    /// Returns a reference to `by_ref`.
    pub const fn by_ref_ref(&self) -> &Vec<u8> {
        &self.by_ref
    }
    /// Returns a mutable reference to `by_ref`.
    pub const fn by_ref_ref_mut(&mut self) -> &mut Vec<u8> {
        &mut self.by_ref
    }
    /// Returns a copy of `by_copy`.
    pub const fn by_copy(&self) -> u32 {
        self.by_copy
    }
    /// Returns a mutable reference to `by_copy`.
    pub const fn by_copy_mut(&mut self) -> &mut u32 {
        &mut self.by_copy
    }
    /// Returns a copy of `by_copy`.
    pub const fn by_copy_ref(&self) -> u32 {
        self.by_copy
    }
    /// Returns a mutable reference to `by_copy`.
    pub const fn by_copy_ref_mut(&mut self) -> &mut u32 {
        &mut self.by_copy
    }
    /// Returns `by_as_ref` as an `Option` of a reference.
    pub const fn by_as_ref(
        &self,
    ) -> ::core::option::Option<&::vitrina::Inner<Option<String>>> {
        ::core::option::Option::as_ref(&self.by_as_ref)
    }
    /// Returns `by_as_ref` as an `Option` of a mutable reference.
    pub const fn by_as_ref_mut(
        &mut self,
    ) -> ::core::option::Option<&mut ::vitrina::Inner<Option<String>>> {
        ::core::option::Option::as_mut(&mut self.by_as_ref)
    }
    /// Returns `by_as_ref` as an `Option` of a reference.
    pub const fn by_as_ref_ref(
        &self,
    ) -> ::core::option::Option<&::vitrina::Inner<Option<String>>> {
        ::core::option::Option::as_ref(&self.by_as_ref)
    }
    /// Returns `by_as_ref` as an `Option` of a mutable reference.
    pub const fn by_as_ref_ref_mut(
        &mut self,
    ) -> ::core::option::Option<&mut ::vitrina::Inner<Option<String>>> {
        ::core::option::Option::as_mut(&mut self.by_as_ref)
    }
}
