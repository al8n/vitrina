pub struct S<'done, T: ?Sized, const N: usize> {
    labeled: BTreeMap<
        [u8; {
            'done: loop {
                break 'done !(usize::MAX);
            }
        }],
        fn(&str),
    >,
    sized: BTreeMap<[u8; N::SIZE], fn(&str)>,
    marker: ::core::marker::PhantomData<(&'done (), *const T)>,
}
#[allow(rustdoc::all)]
impl<'done, T: ?Sized, const N: usize> S<'done, T, { N }>
where
    (): ::vitrina::__private::UseLt<'done>,
{
    /// Returns the number of entries in `labeled`.
    pub fn labeled_len(&self) -> ::core::primitive::usize {
        <BTreeMap<
            [u8; {
                'done: loop {
                    break 'done !(usize::MAX);
                }
            }],
            fn(&str),
        > as ::vitrina::Mapping>::len(&self.labeled)
    }
    /// Inserts `value` under `key` in `labeled`, and returns the value it replaces, if any.
    pub fn insert_labeled(
        &mut self,
        __vitrina_key: ::vitrina::Key<
            BTreeMap<
                [u8; {
                    'done: loop {
                        break 'done !(usize::MAX);
                    }
                }],
                fn(&str),
            >,
        >,
        __vitrina_value: ::vitrina::Value<
            BTreeMap<
                [u8; {
                    'done: loop {
                        break 'done !(usize::MAX);
                    }
                }],
                fn(&str),
            >,
        >,
    ) -> ::core::option::Option<
        ::vitrina::Value<
            BTreeMap<
                [u8; {
                    'done: loop {
                        break 'done !(usize::MAX);
                    }
                }],
                fn(&str),
            >,
        >,
    >
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<
                BTreeMap<
                    [u8; {
                        'done: loop {
                            break 'done !(usize::MAX);
                        }
                    }],
                    fn(&str),
                >,
            >,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<
                BTreeMap<
                    [u8; {
                        'done: loop {
                            break 'done !(usize::MAX);
                        }
                    }],
                    fn(&str),
                >,
            >,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::Value<
            BTreeMap<
                [u8; {
                    'done: loop {
                        break 'done !(usize::MAX);
                    }
                }],
                fn(&str),
            >,
        >: ::core::marker::Copy,
    {
        <BTreeMap<
            [u8; {
                'done: loop {
                    break 'done !(usize::MAX);
                }
            }],
            fn(&str),
        > as ::vitrina::Mapping>::insert(
            &mut self.labeled,
            __vitrina_key,
            __vitrina_value,
        )
    }
    /// Returns the number of entries in `sized`.
    pub fn sized_len(&self) -> ::core::primitive::usize {
        <BTreeMap<[u8; N::SIZE], fn(&str)> as ::vitrina::Mapping>::len(&self.sized)
    }
    /// Inserts `value` under `key` in `sized`, and returns the value it replaces, if any.
    pub fn insert_sized(
        &mut self,
        __vitrina_key: ::vitrina::Key<BTreeMap<[u8; N::SIZE], fn(&str)>>,
        __vitrina_value: ::vitrina::Value<BTreeMap<[u8; N::SIZE], fn(&str)>>,
    ) -> ::core::option::Option<::vitrina::Value<BTreeMap<[u8; N::SIZE], fn(&str)>>>
    where
        ::vitrina::__private::Via<
            ::vitrina::Key<BTreeMap<[u8; N::SIZE], fn(&str)>>,
            (::vitrina::__private::KeyCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::__private::Via<
            ::vitrina::Value<BTreeMap<[u8; N::SIZE], fn(&str)>>,
            (::vitrina::__private::ValueCtx<Self>,),
        >: ::core::marker::Sized,
        ::vitrina::Value<BTreeMap<[u8; N::SIZE], fn(&str)>>: ::core::marker::Copy,
    {
        <BTreeMap<
            [u8; N::SIZE],
            fn(&str),
        > as ::vitrina::Mapping>::insert(&mut self.sized, __vitrina_key, __vitrina_value)
    }
}
