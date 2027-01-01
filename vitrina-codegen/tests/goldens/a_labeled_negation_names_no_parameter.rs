pub struct S<const N: usize>
where
    BTreeMap<
        [u8; {
            'done: loop {
                break 'done !(usize::MAX);
            }
        }],
        fn(&str),
    >: ::vitrina::Mapping,
{
    labeled: BTreeMap<
        [u8; {
            'done: loop {
                break 'done !(usize::MAX);
            }
        }],
        fn(&str),
    >,
}
#[allow(rustdoc::all)]
impl<const N: usize> S<{ N }>
where
    BTreeMap<
        [u8; {
            'done: loop {
                break 'done !(usize::MAX);
            }
        }],
        fn(&str),
    >: ::vitrina::Mapping,
{
    /// Clears `labeled`.
    pub fn clear_labeled(&mut self) -> &mut Self {
        <BTreeMap<
            [u8; {
                'done: loop {
                    break 'done !(usize::MAX);
                }
            }],
            fn(&str),
        > as ::vitrina::Mapping>::clear(&mut self.labeled);
        self
    }
    /// Clears `labeled` and returns `self`.
    #[must_use]
    pub fn without_labeled(mut self) -> Self
    where
        Self: ::core::marker::Sized,
    {
        <BTreeMap<
            [u8; {
                'done: loop {
                    break 'done !(usize::MAX);
                }
            }],
            fn(&str),
        > as ::vitrina::Mapping>::clear(&mut self.labeled);
        self
    }
    /// Takes `labeled` out, leaving the default of its type.
    pub fn take_labeled(
        &mut self,
    ) -> BTreeMap<
        [u8; {
            'done: loop {
                break 'done !(usize::MAX);
            }
        }],
        fn(&str),
    > {
        <BTreeMap<
            [u8; {
                'done: loop {
                    break 'done !(usize::MAX);
                }
            }],
            fn(&str),
        > as ::vitrina::__private::TakeDefault>::take_default(&mut self.labeled)
    }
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
    /// Returns whether `labeled` has no entry.
    pub fn labeled_is_empty(&self) -> ::core::primitive::bool {
        <BTreeMap<
            [u8; {
                'done: loop {
                    break 'done !(usize::MAX);
                }
            }],
            fn(&str),
        > as ::vitrina::Mapping>::is_empty(&self.labeled)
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
    /// Inserts `value` under `key` in `labeled` and returns `self`. A value it replaces is dropped.
    #[must_use]
    pub fn with_labeled(
        mut self,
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
    ) -> Self
    where
        Self: ::core::marker::Sized,
    {
        let _ = <BTreeMap<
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
        );
        self
    }
    /// Inserts every entry of `iter` into `labeled`.
    pub fn labeled_extend(
        &mut self,
        __vitrina_iter: impl ::core::iter::IntoIterator<
            Item = (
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
            ),
        >,
    ) -> &mut Self {
        <BTreeMap<
            [u8; {
                'done: loop {
                    break 'done !(usize::MAX);
                }
            }],
            fn(&str),
        > as ::vitrina::Mapping>::extend_from(&mut self.labeled, __vitrina_iter);
        self
    }
    /// Keeps only the entries of `labeled` for which `f` returns `true`.
    pub fn labeled_retain(
        &mut self,
        __vitrina_f: impl ::core::ops::FnMut(
            &::vitrina::Key<
                BTreeMap<
                    [u8; {
                        'done: loop {
                            break 'done !(usize::MAX);
                        }
                    }],
                    fn(&str),
                >,
            >,
            &mut ::vitrina::Value<
                BTreeMap<
                    [u8; {
                        'done: loop {
                            break 'done !(usize::MAX);
                        }
                    }],
                    fn(&str),
                >,
            >,
        ) -> ::core::primitive::bool,
    ) -> &mut Self {
        <BTreeMap<
            [u8; {
                'done: loop {
                    break 'done !(usize::MAX);
                }
            }],
            fn(&str),
        > as ::vitrina::Mapping>::retain(&mut self.labeled, __vitrina_f);
        self
    }
}
