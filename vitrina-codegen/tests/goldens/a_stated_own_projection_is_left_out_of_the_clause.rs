pub struct S<M, N, B, C> {
    m: M,
    n: N,
    b: B,
    c: C,
    d: HashMap<String, u32>,
}
impl<M, N, B, C> S<M, N, B, C> {
    /// Takes `m` out, leaving its default value.
    pub fn take_m(&mut self) -> M
    where
        M: ::vitrina::__private::TakeDefault,
    {
        <M as ::vitrina::__private::TakeDefault>::take_default(&mut self.m)
    }
    /// Returns the number of entries in `m`.
    pub fn m_len(&self) -> ::core::primitive::usize
    where
        M: ::vitrina::Mapping,
    {
        <M as ::vitrina::Mapping>::len(&self.m)
    }
    /// Returns whether `m` has no entry.
    pub fn m_is_empty(&self) -> ::core::primitive::bool
    where
        M: ::vitrina::Mapping,
    {
        <M as ::vitrina::Mapping>::is_empty(&self.m)
    }
    /// Returns the value under `key` in `m`, if any.
    pub fn get_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&::vitrina::Value<M>>
    where
        M: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<::vitrina::Value<M>, Out = ::vitrina::Value<M>>,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::get(&self.m, __vitrina_key)
    }
    /// Returns the value under `key` in `m`, mutably, if any.
    pub fn get_entry_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut ::vitrina::Value<M>>
    where
        M: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<::vitrina::Value<M>, Out = ::vitrina::Value<M>>,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.m, __vitrina_key)
    }
    /// Returns whether `m` has an entry under `key`.
    pub fn contains_entry<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        M: ::vitrina::MapLookup<__VitrinaI>,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::contains_key(&self.m, __vitrina_key)
    }
    /// Inserts `value` under `key` in `m`, and returns the value it replaces, if any.
    pub fn insert_entry(
        &mut self,
        __vitrina_key: ::vitrina::Key<M>,
        __vitrina_value: ::vitrina::Value<M>,
    ) -> ::core::option::Option<::vitrina::Value<M>>
    where
        M: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<M>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<
            <M as ::vitrina::Mapping>::Key,
            Out = ::vitrina::Key<M>,
        >,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<::vitrina::Value<M>, Out = ::vitrina::Value<M>>,
    {
        <M as ::vitrina::Mapping>::insert(&mut self.m, __vitrina_key, __vitrina_value)
    }
    /// Inserts `value` under `key` in `m` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_entry(
        mut self,
        __vitrina_key: ::vitrina::Key<M>,
        __vitrina_value: ::vitrina::Value<M>,
    ) -> Self
    where
        M: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<M>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<
            <M as ::vitrina::Mapping>::Key,
            Out = ::vitrina::Key<M>,
        >,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<::vitrina::Value<M>, Out = ::vitrina::Value<M>>,
        Self: ::core::marker::Sized,
    {
        <M as ::vitrina::Mapping>::insert(&mut self.m, __vitrina_key, __vitrina_value);
        self
    }
    /// Inserts every entry of `iter` into `m`.
    pub fn m_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (::vitrina::Key<M>, ::vitrina::Value<M>),
        >,
    ) -> &mut Self
    where
        M: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<M>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<
            <M as ::vitrina::Mapping>::Key,
            Out = ::vitrina::Key<M>,
        >,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<::vitrina::Value<M>, Out = ::vitrina::Value<M>>,
    {
        <M as ::vitrina::Mapping>::extend_from(&mut self.m, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `m`, and returns its value, if any.
    pub fn remove_entry<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<M>>
    where
        M: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<::vitrina::Value<M>, Out = ::vitrina::Value<M>>,
    {
        <M as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.m, __vitrina_key)
    }
    /// Keeps only the entries of `m` for which `f` returns `true`.
    pub fn m_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<M>,
            &mut ::vitrina::Value<M>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        M: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<M>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<
            <M as ::vitrina::Mapping>::Key,
            Out = ::vitrina::Key<M>,
        >,
        ::vitrina::__private::Via<
            ::vitrina::Value<M>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<::vitrina::Value<M>, Out = ::vitrina::Value<M>>,
    {
        <M as ::vitrina::Mapping>::retain(&mut self.m, __vitrina_f);
        self
    }
    /// Takes `n` out, leaving its default value.
    pub fn take_n(&mut self) -> N
    where
        N: ::vitrina::__private::TakeDefault,
    {
        <N as ::vitrina::__private::TakeDefault>::take_default(&mut self.n)
    }
    /// Returns the number of entries in `n`.
    pub fn n_len(&self) -> ::core::primitive::usize
    where
        N: ::vitrina::Mapping,
    {
        <N as ::vitrina::Mapping>::len(&self.n)
    }
    /// Returns whether `n` has no entry.
    pub fn n_is_empty(&self) -> ::core::primitive::bool
    where
        N: ::vitrina::Mapping,
    {
        <N as ::vitrina::Mapping>::is_empty(&self.n)
    }
    /// Returns the value under `key` in `n`, if any.
    pub fn get_pair<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&::vitrina::Value<N>>
    where
        N: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<N>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            <N as ::vitrina::Mapping>::Value,
            Out = ::vitrina::Value<N>,
        >,
    {
        <N as ::vitrina::MapLookup<__VitrinaI>>::get(&self.n, __vitrina_key)
    }
    /// Returns the value under `key` in `n`, mutably, if any.
    pub fn get_pair_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut ::vitrina::Value<N>>
    where
        N: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<N>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            <N as ::vitrina::Mapping>::Value,
            Out = ::vitrina::Value<N>,
        >,
    {
        <N as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.n, __vitrina_key)
    }
    /// Returns whether `n` has an entry under `key`.
    pub fn contains_pair<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        N: ::vitrina::MapLookup<__VitrinaI>,
    {
        <N as ::vitrina::MapLookup<__VitrinaI>>::contains_key(&self.n, __vitrina_key)
    }
    /// Inserts `value` under `key` in `n`, and returns the value it replaces, if any.
    pub fn insert_pair(
        &mut self,
        __vitrina_key: ::vitrina::Key<N>,
        __vitrina_value: ::vitrina::Value<N>,
    ) -> ::core::option::Option<::vitrina::Value<N>>
    where
        N: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<N>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<u32, Out = ::vitrina::Key<N>>,
        ::vitrina::__private::Via<
            ::vitrina::Value<N>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            <N as ::vitrina::Mapping>::Value,
            Out = ::vitrina::Value<N>,
        >,
    {
        <N as ::vitrina::Mapping>::insert(&mut self.n, __vitrina_key, __vitrina_value)
    }
    /// Inserts `value` under `key` in `n` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_pair(
        mut self,
        __vitrina_key: ::vitrina::Key<N>,
        __vitrina_value: ::vitrina::Value<N>,
    ) -> Self
    where
        N: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<N>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<u32, Out = ::vitrina::Key<N>>,
        ::vitrina::__private::Via<
            ::vitrina::Value<N>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            <N as ::vitrina::Mapping>::Value,
            Out = ::vitrina::Value<N>,
        >,
        Self: ::core::marker::Sized,
    {
        <N as ::vitrina::Mapping>::insert(&mut self.n, __vitrina_key, __vitrina_value);
        self
    }
    /// Inserts every entry of `iter` into `n`.
    pub fn n_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (::vitrina::Key<N>, ::vitrina::Value<N>),
        >,
    ) -> &mut Self
    where
        N: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<N>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<u32, Out = ::vitrina::Key<N>>,
        ::vitrina::__private::Via<
            ::vitrina::Value<N>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            <N as ::vitrina::Mapping>::Value,
            Out = ::vitrina::Value<N>,
        >,
    {
        <N as ::vitrina::Mapping>::extend_from(&mut self.n, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `n`, and returns its value, if any.
    pub fn remove_pair<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<N>>
    where
        N: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<N>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            <N as ::vitrina::Mapping>::Value,
            Out = ::vitrina::Value<N>,
        >,
    {
        <N as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.n, __vitrina_key)
    }
    /// Keeps only the entries of `n` for which `f` returns `true`.
    pub fn n_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<N>,
            &mut ::vitrina::Value<N>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        N: ::vitrina::Mapping,
        ::vitrina::__private::Via<
            ::vitrina::Key<N>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<u32, Out = ::vitrina::Key<N>>,
        ::vitrina::__private::Via<
            ::vitrina::Value<N>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            <N as ::vitrina::Mapping>::Value,
            Out = ::vitrina::Value<N>,
        >,
    {
        <N as ::vitrina::Mapping>::retain(&mut self.n, __vitrina_f);
        self
    }
    /// Takes `b` out, leaving its default value.
    pub fn take_b(&mut self) -> B
    where
        B: ::vitrina::__private::TakeDefault,
    {
        <B as ::vitrina::__private::TakeDefault>::take_default(&mut self.b)
    }
    /// Returns the number of members of `b`.
    pub fn b_len(&self) -> ::core::primitive::usize
    where
        B: ::vitrina::Set,
    {
        <B as ::vitrina::Set>::len(&self.b)
    }
    /// Returns whether `b` has no member.
    pub fn b_is_empty(&self) -> ::core::primitive::bool
    where
        B: ::vitrina::Set,
    {
        <B as ::vitrina::Set>::is_empty(&self.b)
    }
    /// Returns whether `b` holds `member`.
    pub fn contains_tag<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::SetLookup<__VitrinaI>,
    {
        <B as ::vitrina::SetLookup<__VitrinaI>>::contains(&self.b, __vitrina_member)
    }
    /// Adds `member` to `b`, and returns whether it was not there.
    pub fn insert_tag(
        &mut self,
        __vitrina_member: ::vitrina::Member<B>,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            <B as ::vitrina::Set>::Member,
            Out = ::vitrina::Member<B>,
        >,
    {
        <B as ::vitrina::Set>::insert(&mut self.b, __vitrina_member)
    }
    /// Adds `member` to `b` and returns `self`.
    #[must_use]
    pub fn with_tag(mut self, __vitrina_member: ::vitrina::Member<B>) -> Self
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            <B as ::vitrina::Set>::Member,
            Out = ::vitrina::Member<B>,
        >,
        Self: ::core::marker::Sized,
    {
        <B as ::vitrina::Set>::insert(&mut self.b, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `b`.
    pub fn b_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = ::vitrina::Member<B>>,
    ) -> &mut Self
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            <B as ::vitrina::Set>::Member,
            Out = ::vitrina::Member<B>,
        >,
    {
        <B as ::vitrina::Set>::extend_from(&mut self.b, __vitrina_iter);
        self
    }
    /// Removes `member` from `b`, and returns whether it was there.
    pub fn remove_tag<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        B: ::vitrina::SetLookup<__VitrinaI>,
    {
        <B as ::vitrina::SetLookup<__VitrinaI>>::remove(&mut self.b, __vitrina_member)
    }
    /// Keeps only the members of `b` for which `f` returns `true`.
    pub fn b_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<B>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        B: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<B>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            <B as ::vitrina::Set>::Member,
            Out = ::vitrina::Member<B>,
        >,
    {
        <B as ::vitrina::Set>::retain(&mut self.b, __vitrina_f);
        self
    }
    /// Takes `c` out, leaving its default value.
    pub fn take_c(&mut self) -> C
    where
        C: ::vitrina::__private::TakeDefault,
    {
        <C as ::vitrina::__private::TakeDefault>::take_default(&mut self.c)
    }
    /// Returns the number of members of `c`.
    pub fn c_len(&self) -> ::core::primitive::usize
    where
        C: ::vitrina::Set,
    {
        <C as ::vitrina::Set>::len(&self.c)
    }
    /// Returns whether `c` has no member.
    pub fn c_is_empty(&self) -> ::core::primitive::bool
    where
        C: ::vitrina::Set,
    {
        <C as ::vitrina::Set>::is_empty(&self.c)
    }
    /// Returns whether `c` holds `member`.
    pub fn contains_label<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        C: ::vitrina::SetLookup<__VitrinaI>,
    {
        <C as ::vitrina::SetLookup<__VitrinaI>>::contains(&self.c, __vitrina_member)
    }
    /// Adds `member` to `c`, and returns whether it was not there.
    pub fn insert_label(
        &mut self,
        __vitrina_member: ::vitrina::Member<C>,
    ) -> ::core::primitive::bool
    where
        C: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<C>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            ::vitrina::Member<C>,
            Out = ::vitrina::Member<C>,
        >,
    {
        <C as ::vitrina::Set>::insert(&mut self.c, __vitrina_member)
    }
    /// Adds `member` to `c` and returns `self`.
    #[must_use]
    pub fn with_label(mut self, __vitrina_member: ::vitrina::Member<C>) -> Self
    where
        C: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<C>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            ::vitrina::Member<C>,
            Out = ::vitrina::Member<C>,
        >,
        Self: ::core::marker::Sized,
    {
        <C as ::vitrina::Set>::insert(&mut self.c, __vitrina_member);
        self
    }
    /// Adds every member of `iter` to `c`.
    pub fn c_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<Item = ::vitrina::Member<C>>,
    ) -> &mut Self
    where
        C: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<C>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            ::vitrina::Member<C>,
            Out = ::vitrina::Member<C>,
        >,
    {
        <C as ::vitrina::Set>::extend_from(&mut self.c, __vitrina_iter);
        self
    }
    /// Removes `member` from `c`, and returns whether it was there.
    pub fn remove_label<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_member: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        C: ::vitrina::SetLookup<__VitrinaI>,
    {
        <C as ::vitrina::SetLookup<__VitrinaI>>::remove(&mut self.c, __vitrina_member)
    }
    /// Keeps only the members of `c` for which `f` returns `true`.
    pub fn c_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Member<C>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        C: ::vitrina::Set,
        ::vitrina::__private::Via<::vitrina::Member<C>, (Self,)>: ::core::marker::Sized,
        Self: ::vitrina::__private::Witness<
            ::vitrina::Member<C>,
            Out = ::vitrina::Member<C>,
        >,
    {
        <C as ::vitrina::Set>::retain(&mut self.c, __vitrina_f);
        self
    }
    /// Takes `d` out, leaving its default value.
    pub fn take_d(&mut self) -> HashMap<String, u32> {
        <HashMap<
            String,
            u32,
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.d)
    }
    /// Returns the number of entries in `d`.
    pub fn d_len(&self) -> ::core::primitive::usize {
        <HashMap<String, u32> as ::vitrina::Mapping>::len(&self.d)
    }
    /// Returns whether `d` has no entry.
    pub fn d_is_empty(&self) -> ::core::primitive::bool {
        <HashMap<String, u32> as ::vitrina::Mapping>::is_empty(&self.d)
    }
    /// Returns the value under `key` in `d`, if any.
    pub fn get_score<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&::vitrina::Value<HashMap<String, u32>>>
    where
        HashMap<String, u32>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<String, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            ::vitrina::Value<HashMap<String, u32>>,
            Out = ::vitrina::Value<HashMap<String, u32>>,
        >,
    {
        <HashMap<
            String,
            u32,
        > as ::vitrina::MapLookup<__VitrinaI>>::get(&self.d, __vitrina_key)
    }
    /// Returns the value under `key` in `d`, mutably, if any.
    pub fn get_score_mut<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<&mut ::vitrina::Value<HashMap<String, u32>>>
    where
        HashMap<String, u32>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<String, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            ::vitrina::Value<HashMap<String, u32>>,
            Out = ::vitrina::Value<HashMap<String, u32>>,
        >,
    {
        <HashMap<
            String,
            u32,
        > as ::vitrina::MapLookup<__VitrinaI>>::get_mut(&mut self.d, __vitrina_key)
    }
    /// Returns whether `d` has an entry under `key`.
    pub fn contains_score<__VitrinaI: ?::core::marker::Sized>(
        &self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::primitive::bool
    where
        HashMap<String, u32>: ::vitrina::MapLookup<__VitrinaI>,
    {
        <HashMap<
            String,
            u32,
        > as ::vitrina::MapLookup<__VitrinaI>>::contains_key(&self.d, __vitrina_key)
    }
    /// Inserts `value` under `key` in `d`, and returns the value it replaces, if any.
    pub fn insert_score(
        &mut self,
        __vitrina_key: ::vitrina::Key<HashMap<String, u32>>,
        __vitrina_value: ::vitrina::Value<HashMap<String, u32>>,
    ) -> ::core::option::Option<::vitrina::Value<HashMap<String, u32>>>
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<HashMap<String, u32>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<
            String,
            Out = ::vitrina::Key<HashMap<String, u32>>,
        >,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<String, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            ::vitrina::Value<HashMap<String, u32>>,
            Out = ::vitrina::Value<HashMap<String, u32>>,
        >,
    {
        <HashMap<
            String,
            u32,
        > as ::vitrina::Mapping>::insert(&mut self.d, __vitrina_key, __vitrina_value)
    }
    /// Inserts `value` under `key` in `d` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_score(
        mut self,
        __vitrina_key: ::vitrina::Key<HashMap<String, u32>>,
        __vitrina_value: ::vitrina::Value<HashMap<String, u32>>,
    ) -> Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<HashMap<String, u32>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<
            String,
            Out = ::vitrina::Key<HashMap<String, u32>>,
        >,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<String, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            ::vitrina::Value<HashMap<String, u32>>,
            Out = ::vitrina::Value<HashMap<String, u32>>,
        >,
        Self: ::core::marker::Sized,
    {
        <HashMap<
            String,
            u32,
        > as ::vitrina::Mapping>::insert(&mut self.d, __vitrina_key, __vitrina_value);
        self
    }
    /// Inserts every entry of `iter` into `d`.
    pub fn d_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (
                ::vitrina::Key<HashMap<String, u32>>,
                ::vitrina::Value<HashMap<String, u32>>,
            ),
        >,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<HashMap<String, u32>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<
            String,
            Out = ::vitrina::Key<HashMap<String, u32>>,
        >,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<String, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            ::vitrina::Value<HashMap<String, u32>>,
            Out = ::vitrina::Value<HashMap<String, u32>>,
        >,
    {
        <HashMap<
            String,
            u32,
        > as ::vitrina::Mapping>::extend_from(&mut self.d, __vitrina_iter);
        self
    }
    /// Removes the entry under `key` from `d`, and returns its value, if any.
    pub fn remove_score<__VitrinaI: ?::core::marker::Sized>(
        &mut self,
        __vitrina_key: &__VitrinaI,
    ) -> ::core::option::Option<::vitrina::Value<HashMap<String, u32>>>
    where
        HashMap<String, u32>: ::vitrina::MapLookup<__VitrinaI>,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<String, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            ::vitrina::Value<HashMap<String, u32>>,
            Out = ::vitrina::Value<HashMap<String, u32>>,
        >,
    {
        <HashMap<
            String,
            u32,
        > as ::vitrina::MapLookup<__VitrinaI>>::remove(&mut self.d, __vitrina_key)
    }
    /// Keeps only the entries of `d` for which `f` returns `true`.
    pub fn d_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<HashMap<String, u32>>,
            &mut ::vitrina::Value<HashMap<String, u32>>,
        ) -> ::core::primitive::bool,
    ) -> &mut Self
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<HashMap<String, u32>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::KeyCtx<
            Self,
        >: ::vitrina::__private::Witness<
            String,
            Out = ::vitrina::Key<HashMap<String, u32>>,
        >,
        ::vitrina::__private::Via<
            ::vitrina::Value<HashMap<String, u32>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::ValueCtx<
            Self,
        >: ::vitrina::__private::Witness<
            ::vitrina::Value<HashMap<String, u32>>,
            Out = ::vitrina::Value<HashMap<String, u32>>,
        >,
    {
        <HashMap<String, u32> as ::vitrina::Mapping>::retain(&mut self.d, __vitrina_f);
        self
    }
}
