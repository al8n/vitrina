pub struct S<'a, T> {
    marker: ::core::marker::PhantomData<&'a T>,
    #[cfg(all(all(), not(any())))]
    g0: Active<'a, T>,
    #[cfg(all(any(), debug_assertions))]
    g1: Missing1<'a, T>,
    #[cfg(all(any(), unix))]
    g2: Missing2<'a, T>,
    #[cfg(all(any(), windows))]
    g3: Missing3<'a, T>,
    #[cfg(all(any(), doctest))]
    g4: Missing4<'a, T>,
}
const _: () = {
    macro_rules! __vitrina_emit {
        (
            [] [$($__vitrina_impl:tt)*] [$($__vitrina_fn:tt)*] [$($__vitrina_body:tt)*]
        ) => {
            $($__vitrina_impl)* { $($__vitrina_fn)* $($__vitrina_body)* }
        };
        (
            [$($__vitrina_p:tt)+] [$($__vitrina_impl:tt)*] [$($__vitrina_fn:tt)*]
            [$($__vitrina_body:tt)*]
        ) => {
            $($__vitrina_impl)* { $($__vitrina_fn)* where $($__vitrina_p)+
            $($__vitrina_body)* }
        };
    }
    #[cfg(all(any(), doctest))]
    macro_rules! __vitrina_b4 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_emit!([$($__vitrina_acc)* $($__vitrina_cur)*] $($__vitrina_rest)*);
        };
    }
    #[cfg(not(all(any(), doctest)))]
    macro_rules! __vitrina_b4 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_emit!([$($__vitrina_acc)*] $($__vitrina_rest)*);
        };
    }
    #[cfg(all(any(), windows))]
    macro_rules! __vitrina_b3 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_b4!([$($__vitrina_acc)* $($__vitrina_cur)*] $($__vitrina_rest)*);
        };
    }
    #[cfg(not(all(any(), windows)))]
    macro_rules! __vitrina_b3 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_b4!([$($__vitrina_acc)*] $($__vitrina_rest)*);
        };
    }
    #[cfg(all(any(), unix))]
    macro_rules! __vitrina_b2 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_b3!([$($__vitrina_acc)* $($__vitrina_cur)*] $($__vitrina_rest)*);
        };
    }
    #[cfg(not(all(any(), unix)))]
    macro_rules! __vitrina_b2 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_b3!([$($__vitrina_acc)*] $($__vitrina_rest)*);
        };
    }
    #[cfg(all(any(), debug_assertions))]
    macro_rules! __vitrina_b1 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_b2!([$($__vitrina_acc)* $($__vitrina_cur)*] $($__vitrina_rest)*);
        };
    }
    #[cfg(not(all(any(), debug_assertions)))]
    macro_rules! __vitrina_b1 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_b2!([$($__vitrina_acc)*] $($__vitrina_rest)*);
        };
    }
    #[cfg(all(all(), not(any())))]
    macro_rules! __vitrina_b0 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_b1!([$($__vitrina_acc)* $($__vitrina_cur)*] $($__vitrina_rest)*);
        };
    }
    #[cfg(not(all(all(), not(any()))))]
    macro_rules! __vitrina_b0 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_b1!([$($__vitrina_acc)*] $($__vitrina_rest)*);
        };
    }
    __vitrina_b0!(
        [] [(::core::marker::PhantomData < [(); 1] >, Active < 'a, T >) :
        ::core::default::Default,] [(::core::marker::PhantomData < [(); 2] >, Missing1 <
        'a, T >) : ::core::default::Default,] [(::core::marker::PhantomData < [(); 3] >,
        Missing2 < 'a, T >) : ::core::default::Default,] [(::core::marker::PhantomData <
        [(); 4] >, Missing3 < 'a, T >) : ::core::default::Default,]
        [(::core::marker::PhantomData < [(); 5] >, Missing4 < 'a, T >) :
        ::core::default::Default,] [impl < 'a, T > S < 'a, T >] [#[doc =
        " Creates a new instance."] pub fn new(marker : ::core::marker::PhantomData < &
        'a T >) -> Self] [{ Self { marker, #[cfg(all(all(), not(any())))] g0 : <
        (::core::marker::PhantomData < [(); 1] >, _) as ::core::default::Default >
        ::default().1, #[cfg(all(any(), debug_assertions))] g1 : <
        (::core::marker::PhantomData < [(); 2] >, _) as ::core::default::Default >
        ::default().1, #[cfg(all(any(), unix))] g2 : < (::core::marker::PhantomData <
        [(); 3] >, _) as ::core::default::Default > ::default().1, #[cfg(all(any(),
        windows))] g3 : < (::core::marker::PhantomData < [(); 4] >, _) as
        ::core::default::Default > ::default().1, #[cfg(all(any(), doctest))] g4 : <
        (::core::marker::PhantomData < [(); 5] >, _) as ::core::default::Default >
        ::default().1, } }]
    );
};
const _: () = {
    macro_rules! __vitrina_emit {
        ([] [$($__vitrina_head:tt)*] [$($__vitrina_body:tt)*]) => {
            $($__vitrina_head)* $($__vitrina_body)*
        };
        ([$($__vitrina_p:tt)+] [$($__vitrina_head:tt)*] [$($__vitrina_body:tt)*]) => {
            $($__vitrina_head)* where $($__vitrina_p)+ $($__vitrina_body)*
        };
    }
    #[cfg(all(any(), doctest))]
    macro_rules! __vitrina_b4 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_emit!([$($__vitrina_acc)* $($__vitrina_cur)*] $($__vitrina_rest)*);
        };
    }
    #[cfg(not(all(any(), doctest)))]
    macro_rules! __vitrina_b4 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_emit!([$($__vitrina_acc)*] $($__vitrina_rest)*);
        };
    }
    #[cfg(all(any(), windows))]
    macro_rules! __vitrina_b3 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_b4!([$($__vitrina_acc)* $($__vitrina_cur)*] $($__vitrina_rest)*);
        };
    }
    #[cfg(not(all(any(), windows)))]
    macro_rules! __vitrina_b3 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_b4!([$($__vitrina_acc)*] $($__vitrina_rest)*);
        };
    }
    #[cfg(all(any(), unix))]
    macro_rules! __vitrina_b2 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_b3!([$($__vitrina_acc)* $($__vitrina_cur)*] $($__vitrina_rest)*);
        };
    }
    #[cfg(not(all(any(), unix)))]
    macro_rules! __vitrina_b2 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_b3!([$($__vitrina_acc)*] $($__vitrina_rest)*);
        };
    }
    #[cfg(all(any(), debug_assertions))]
    macro_rules! __vitrina_b1 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_b2!([$($__vitrina_acc)* $($__vitrina_cur)*] $($__vitrina_rest)*);
        };
    }
    #[cfg(not(all(any(), debug_assertions)))]
    macro_rules! __vitrina_b1 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_b2!([$($__vitrina_acc)*] $($__vitrina_rest)*);
        };
    }
    #[cfg(all(all(), not(any())))]
    macro_rules! __vitrina_b0 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_b1!([$($__vitrina_acc)* $($__vitrina_cur)*] $($__vitrina_rest)*);
        };
    }
    #[cfg(not(all(all(), not(any()))))]
    macro_rules! __vitrina_b0 {
        ([$($__vitrina_acc:tt)*] [$($__vitrina_cur:tt)*] $($__vitrina_rest:tt)*) => {
            __vitrina_b1!([$($__vitrina_acc)*] $($__vitrina_rest)*);
        };
    }
    __vitrina_b0!(
        [(::core::marker::PhantomData < [(); 0] >, ::core::marker::PhantomData < & 'a T
        >) : ::core::default::Default,] [(::core::marker::PhantomData < [(); 1] >, Active
        < 'a, T >) : ::core::default::Default,] [(::core::marker::PhantomData < [(); 2]
        >, Missing1 < 'a, T >) : ::core::default::Default,] [(::core::marker::PhantomData
        < [(); 3] >, Missing2 < 'a, T >) : ::core::default::Default,]
        [(::core::marker::PhantomData < [(); 4] >, Missing3 < 'a, T >) :
        ::core::default::Default,] [(::core::marker::PhantomData < [(); 5] >, Missing4 <
        'a, T >) : ::core::default::Default,] [#[automatically_derived] impl < 'a, T >
        ::core::default::Default for S < 'a, T >] [{ fn default() -> Self { Self { marker
        : < (::core::marker::PhantomData < [(); 0] >, _) as ::core::default::Default >
        ::default().1, #[cfg(all(all(), not(any())))] g0 : < (::core::marker::PhantomData
        < [(); 1] >, _) as ::core::default::Default > ::default().1, #[cfg(all(any(),
        debug_assertions))] g1 : < (::core::marker::PhantomData < [(); 2] >, _) as
        ::core::default::Default > ::default().1, #[cfg(all(any(), unix))] g2 : <
        (::core::marker::PhantomData < [(); 3] >, _) as ::core::default::Default >
        ::default().1, #[cfg(all(any(), windows))] g3 : < (::core::marker::PhantomData <
        [(); 4] >, _) as ::core::default::Default > ::default().1, #[cfg(all(any(),
        doctest))] g4 : < (::core::marker::PhantomData < [(); 5] >, _) as
        ::core::default::Default > ::default().1, } } }]
    );
};
