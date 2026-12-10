pub struct S(
    #[cfg(all(all()))]
    u8,
    #[cfg(all(all(), all()))]
    u8,
    #[cfg(all(all(), all(), all()))]
    u8,
    #[cfg(all(all(), all(), all(), all()))]
    u8,
    #[cfg(all(all(), all(), all(), all(), all()))]
    u8,
    #[cfg(all(all(), all(), all(), all(), all(), all()))]
    u8,
    #[cfg(all(all(), all(), all(), all(), all(), all(), all()))]
    u8,
    #[cfg(all(all(), all(), all(), all(), all(), all(), all(), all()))]
    u8,
    #[cfg(all(all(), all(), all(), all(), all(), all(), all(), all(), all()))]
    u8,
    #[cfg(all(all(), all(), all(), all(), all(), all(), all(), all(), all(), all()))]
    u8,
    #[cfg(
        all(all(), all(), all(), all(), all(), all(), all(), all(), all(), all(), all())
    )]
    u8,
    #[cfg(
        all(
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all()
        )
    )]
    u8,
    #[cfg(
        all(
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all()
        )
    )]
    u8,
    #[cfg(
        all(
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all()
        )
    )]
    u8,
    #[cfg(
        all(
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all()
        )
    )]
    u8,
    #[cfg(
        all(
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all()
        )
    )]
    u8,
    #[cfg(
        all(
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all()
        )
    )]
    u8,
    #[cfg(
        all(
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all()
        )
    )]
    u8,
    #[cfg(
        all(
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all()
        )
    )]
    u8,
    #[cfg(
        all(
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all()
        )
    )]
    u8,
    #[cfg(
        all(
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all()
        )
    )]
    u8,
    #[cfg(
        all(
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all()
        )
    )]
    u8,
    #[cfg(
        all(
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all()
        )
    )]
    u8,
    #[cfg(
        all(
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all(),
            all()
        )
    )]
    u8,
    u32,
);
const _: () = {
    #[allow(unused_macros)]
    macro_rules! __vitrina_tuple {
        (@ p ref $t:expr; $i:tt) => {
            & $t . $i
        };
        (@ p mut $t:expr; $i:tt) => {
            & mut $t . $i
        };
        (@ p move $t:expr; $i:tt) => {
            $t . $i
        };
        (@ at $k:ident $t:expr; 0 0 0) => {
            __vitrina_tuple!(@ p $k $t; 0)
        };
        (@ at $k:ident $t:expr; 1 0 0) => {
            __vitrina_tuple!(@ p $k $t; 1)
        };
        (@ at $k:ident $t:expr; 2 0 0) => {
            __vitrina_tuple!(@ p $k $t; 2)
        };
        (@ at $k:ident $t:expr; 3 0 0) => {
            __vitrina_tuple!(@ p $k $t; 3)
        };
        (@ at $k:ident $t:expr; 0 1 0) => {
            __vitrina_tuple!(@ p $k $t; 4)
        };
        (@ at $k:ident $t:expr; 1 1 0) => {
            __vitrina_tuple!(@ p $k $t; 5)
        };
        (@ at $k:ident $t:expr; 2 1 0) => {
            __vitrina_tuple!(@ p $k $t; 6)
        };
        (@ at $k:ident $t:expr; 3 1 0) => {
            __vitrina_tuple!(@ p $k $t; 7)
        };
        (@ at $k:ident $t:expr; 0 2 0) => {
            __vitrina_tuple!(@ p $k $t; 8)
        };
        (@ at $k:ident $t:expr; 1 2 0) => {
            __vitrina_tuple!(@ p $k $t; 9)
        };
        (@ at $k:ident $t:expr; 2 2 0) => {
            __vitrina_tuple!(@ p $k $t; 10)
        };
        (@ at $k:ident $t:expr; 3 2 0) => {
            __vitrina_tuple!(@ p $k $t; 11)
        };
        (@ at $k:ident $t:expr; 0 3 0) => {
            __vitrina_tuple!(@ p $k $t; 12)
        };
        (@ at $k:ident $t:expr; 1 3 0) => {
            __vitrina_tuple!(@ p $k $t; 13)
        };
        (@ at $k:ident $t:expr; 2 3 0) => {
            __vitrina_tuple!(@ p $k $t; 14)
        };
        (@ at $k:ident $t:expr; 3 3 0) => {
            __vitrina_tuple!(@ p $k $t; 15)
        };
        (@ at $k:ident $t:expr; 0 0 1) => {
            __vitrina_tuple!(@ p $k $t; 16)
        };
        (@ at $k:ident $t:expr; 1 0 1) => {
            __vitrina_tuple!(@ p $k $t; 17)
        };
        (@ at $k:ident $t:expr; 2 0 1) => {
            __vitrina_tuple!(@ p $k $t; 18)
        };
        (@ at $k:ident $t:expr; 3 0 1) => {
            __vitrina_tuple!(@ p $k $t; 19)
        };
        (@ at $k:ident $t:expr; 0 1 1) => {
            __vitrina_tuple!(@ p $k $t; 20)
        };
        (@ at $k:ident $t:expr; 1 1 1) => {
            __vitrina_tuple!(@ p $k $t; 21)
        };
        (@ at $k:ident $t:expr; 2 1 1) => {
            __vitrina_tuple!(@ p $k $t; 22)
        };
        (@ at $k:ident $t:expr; 3 1 1) => {
            __vitrina_tuple!(@ p $k $t; 23)
        };
        (@ at $k:ident $t:expr; 0 2 1) => {
            __vitrina_tuple!(@ p $k $t; 24)
        };
        (@ c $k:ident $t:expr; ($($d:tt)*); $a:tt; ();) => {
            __vitrina_tuple!(@ at $k $t; $($d)* $a)
        };
        (@ c $k:ident $t:expr; ($($d:tt)*); $a:tt; (); ($($n:tt)*) $($m:tt)*) => {
            __vitrina_tuple!(@ c $k $t; ($($d)* $a); 0; ($($n)*); $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); $a:tt; (1 1 1 1 $($r:tt)*); ($($n:tt)*)
            $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); $a; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); $a:tt; (2 2 2 2 $($r:tt)*); ($($n:tt)*)
            $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); $a; ($($r)*); ($($n)* 2) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); $a:tt; (3 3 3 3 $($r:tt)*); ($($n:tt)*)
            $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); $a; ($($r)*); ($($n)* 3) $($m)*)
        };
        (@ c $k:ident $t:expr; ($($d:tt)*); 0; (1 1 $($r:tt)*); $($m:tt)*) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 2; ($($r)*); $($m)*)
        };
        (@ c $k:ident $t:expr; ($($d:tt)*); 0; (1 2 $($r:tt)*); $($m:tt)*) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 3; ($($r)*); $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 0; (1 3 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 0; ($($r)*); ($($n)* 1) $($m)*)
        };
        (@ c $k:ident $t:expr; ($($d:tt)*); 0; (2 1 $($r:tt)*); $($m:tt)*) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 3; ($($r)*); $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 0; (2 2 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 0; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 0; (2 3 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 1; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 0; (3 1 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 0; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 0; (3 2 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 1; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 0; (3 3 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 2; ($($r)*); ($($n)* 1) $($m)*)
        };
        (@ c $k:ident $t:expr; ($($d:tt)*); 1; (1 1 $($r:tt)*); $($m:tt)*) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 3; ($($r)*); $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 1; (1 2 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 0; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 1; (1 3 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 1; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 1; (2 1 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 0; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 1; (2 2 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 1; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 1; (2 3 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 2; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 1; (3 1 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 1; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 1; (3 2 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 2; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 1; (3 3 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 3; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 2; (1 1 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 0; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 2; (1 2 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 1; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 2; (1 3 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 2; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 2; (2 1 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 1; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 2; (2 2 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 2; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 2; (2 3 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 3; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 2; (3 1 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 2; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 2; (3 2 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 3; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 2; (3 3 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 0; ($($r)*); ($($n)* 2) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 3; (1 1 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 1; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 3; (1 2 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 2; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 3; (1 3 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 3; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 3; (2 1 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 2; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 3; (2 2 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 3; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 3; (2 3 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 0; ($($r)*); ($($n)* 2) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 3; (3 1 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 3; ($($r)*); ($($n)* 1) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 3; (3 2 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 0; ($($r)*); ($($n)* 2) $($m)*)
        };
        (
            @ c $k:ident $t:expr; ($($d:tt)*); 3; (3 3 $($r:tt)*); ($($n:tt)*) $($m:tt)*
        ) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 1; ($($r)*); ($($n)* 2) $($m)*)
        };
        (@ c $k:ident $t:expr; ($($d:tt)*); 0; (1 $($r:tt)*); $($m:tt)*) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 1; ($($r)*); $($m)*)
        };
        (@ c $k:ident $t:expr; ($($d:tt)*); 0; (2 $($r:tt)*); $($m:tt)*) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 2; ($($r)*); $($m)*)
        };
        (@ c $k:ident $t:expr; ($($d:tt)*); 0; (3 $($r:tt)*); $($m:tt)*) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 3; ($($r)*); $($m)*)
        };
        (@ c $k:ident $t:expr; ($($d:tt)*); 1; (1 $($r:tt)*); $($m:tt)*) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 2; ($($r)*); $($m)*)
        };
        (@ c $k:ident $t:expr; ($($d:tt)*); 1; (2 $($r:tt)*); $($m:tt)*) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 3; ($($r)*); $($m)*)
        };
        (@ c $k:ident $t:expr; ($($d:tt)*); 1; (3 $($r:tt)*); ($($n:tt)*) $($m:tt)*) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 0; ($($r)*); ($($n)* 1) $($m)*)
        };
        (@ c $k:ident $t:expr; ($($d:tt)*); 2; (1 $($r:tt)*); $($m:tt)*) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 3; ($($r)*); $($m)*)
        };
        (@ c $k:ident $t:expr; ($($d:tt)*); 2; (2 $($r:tt)*); ($($n:tt)*) $($m:tt)*) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 0; ($($r)*); ($($n)* 1) $($m)*)
        };
        (@ c $k:ident $t:expr; ($($d:tt)*); 2; (3 $($r:tt)*); ($($n:tt)*) $($m:tt)*) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 1; ($($r)*); ($($n)* 1) $($m)*)
        };
        (@ c $k:ident $t:expr; ($($d:tt)*); 3; (1 $($r:tt)*); ($($n:tt)*) $($m:tt)*) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 0; ($($r)*); ($($n)* 1) $($m)*)
        };
        (@ c $k:ident $t:expr; ($($d:tt)*); 3; (2 $($r:tt)*); ($($n:tt)*) $($m:tt)*) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 1; ($($r)*); ($($n)* 1) $($m)*)
        };
        (@ c $k:ident $t:expr; ($($d:tt)*); 3; (3 $($r:tt)*); ($($n:tt)*) $($m:tt)*) => {
            __vitrina_tuple!(@ c $k $t; ($($d)*); 2; ($($r)*); ($($n)* 1) $($m)*)
        };
    }
    #[cfg(
        all(
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g7 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*))
        ) => {
            __vitrina_tuple!(@ c $k $t; (); 0; ($($c0)*); ($($c1)*) ($($c2)*))
        };
    }
    #[cfg(
        all(
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g7 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*))
        ) => {
            __vitrina_tuple!(@ c $k $t; (); 0; ($($c0)* $($s0_0)*); ($($c1)* $($s0_1)*)
            ($($c2)* $($s0_2)*))
        };
    }
    #[cfg(
        all(
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g7 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*))
        ) => {
            __vitrina_tuple!(@ c $k $t; (); 0; ($($c0)* $($s1_0)*); ($($c1)* $($s1_1)*)
            ($($c2)* $($s1_2)*))
        };
    }
    #[cfg(
        all(
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g7 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*))
        ) => {
            __vitrina_tuple!(@ c $k $t; (); 0; ($($c0)* $($s0_0)* $($s1_0)*); ($($c1)*
            $($s0_1)* $($s1_1)*) ($($c2)* $($s0_2)* $($s1_2)*))
        };
    }
    #[cfg(
        all(
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g7 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*))
        ) => {
            __vitrina_tuple!(@ c $k $t; (); 0; ($($c0)* $($s2_0)*); ($($c1)* $($s2_1)*)
            ($($c2)* $($s2_2)*))
        };
    }
    #[cfg(
        all(
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g7 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*))
        ) => {
            __vitrina_tuple!(@ c $k $t; (); 0; ($($c0)* $($s0_0)* $($s2_0)*); ($($c1)*
            $($s0_1)* $($s2_1)*) ($($c2)* $($s0_2)* $($s2_2)*))
        };
    }
    #[cfg(
        all(
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g7 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*))
        ) => {
            __vitrina_tuple!(@ c $k $t; (); 0; ($($c0)* $($s1_0)* $($s2_0)*); ($($c1)*
            $($s1_1)* $($s2_1)*) ($($c2)* $($s1_2)* $($s2_2)*))
        };
    }
    #[cfg(
        all(
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g7 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*))
        ) => {
            __vitrina_tuple!(@ c $k $t; (); 0; ($($c0)* $($s0_0)* $($s1_0)* $($s2_0)*);
            ($($c1)* $($s0_1)* $($s1_1)* $($s2_1)*) ($($c2)* $($s0_2)* $($s1_2)*
            $($s2_2)*))
        };
    }
    #[cfg(
        all(
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g6 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g7!($k $t; ($($c0)*) ($($c1)*) ($($c2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g6 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g7!($k $t; ($($c0)* $($s0_0)*) ($($c1)* $($s0_1)*) ($($c2)*
            $($s0_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g6 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g7!($k $t; ($($c0)* $($s1_0)*) ($($c1)* $($s1_1)*) ($($c2)*
            $($s1_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g6 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g7!($k $t; ($($c0)* $($s0_0)* $($s1_0)*) ($($c1)* $($s0_1)*
            $($s1_1)*) ($($c2)* $($s0_2)* $($s1_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g6 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g7!($k $t; ($($c0)* $($s2_0)*) ($($c1)* $($s2_1)*) ($($c2)*
            $($s2_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g6 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g7!($k $t; ($($c0)* $($s0_0)* $($s2_0)*) ($($c1)* $($s0_1)*
            $($s2_1)*) ($($c2)* $($s0_2)* $($s2_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g6 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g7!($k $t; ($($c0)* $($s1_0)* $($s2_0)*) ($($c1)* $($s1_1)*
            $($s2_1)*) ($($c2)* $($s1_2)* $($s2_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g6 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g7!($k $t; ($($c0)* $($s0_0)* $($s1_0)* $($s2_0)*) ($($c1)*
            $($s0_1)* $($s1_1)* $($s2_1)*) ($($c2)* $($s0_2)* $($s1_2)* $($s2_2)*);
            $($r)*)
        };
    }
    #[cfg(
        all(
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g5 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g6!($k $t; ($($c0)*) ($($c1)*) ($($c2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g5 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g6!($k $t; ($($c0)* $($s0_0)*) ($($c1)* $($s0_1)*) ($($c2)*
            $($s0_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g5 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g6!($k $t; ($($c0)* $($s1_0)*) ($($c1)* $($s1_1)*) ($($c2)*
            $($s1_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g5 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g6!($k $t; ($($c0)* $($s0_0)* $($s1_0)*) ($($c1)* $($s0_1)*
            $($s1_1)*) ($($c2)* $($s0_2)* $($s1_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g5 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g6!($k $t; ($($c0)* $($s2_0)*) ($($c1)* $($s2_1)*) ($($c2)*
            $($s2_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g5 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g6!($k $t; ($($c0)* $($s0_0)* $($s2_0)*) ($($c1)* $($s0_1)*
            $($s2_1)*) ($($c2)* $($s0_2)* $($s2_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g5 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g6!($k $t; ($($c0)* $($s1_0)* $($s2_0)*) ($($c1)* $($s1_1)*
            $($s2_1)*) ($($c2)* $($s1_2)* $($s2_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g5 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g6!($k $t; ($($c0)* $($s0_0)* $($s1_0)* $($s2_0)*) ($($c1)*
            $($s0_1)* $($s1_1)* $($s2_1)*) ($($c2)* $($s0_2)* $($s1_2)* $($s2_2)*);
            $($r)*)
        };
    }
    #[cfg(
        all(
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g4 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g5!($k $t; ($($c0)*) ($($c1)*) ($($c2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g4 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g5!($k $t; ($($c0)* $($s0_0)*) ($($c1)* $($s0_1)*) ($($c2)*
            $($s0_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g4 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g5!($k $t; ($($c0)* $($s1_0)*) ($($c1)* $($s1_1)*) ($($c2)*
            $($s1_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g4 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g5!($k $t; ($($c0)* $($s0_0)* $($s1_0)*) ($($c1)* $($s0_1)*
            $($s1_1)*) ($($c2)* $($s0_2)* $($s1_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g4 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g5!($k $t; ($($c0)* $($s2_0)*) ($($c1)* $($s2_1)*) ($($c2)*
            $($s2_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g4 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g5!($k $t; ($($c0)* $($s0_0)* $($s2_0)*) ($($c1)* $($s0_1)*
            $($s2_1)*) ($($c2)* $($s0_2)* $($s2_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g4 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g5!($k $t; ($($c0)* $($s1_0)* $($s2_0)*) ($($c1)* $($s1_1)*
            $($s2_1)*) ($($c2)* $($s1_2)* $($s2_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g4 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g5!($k $t; ($($c0)* $($s0_0)* $($s1_0)* $($s2_0)*) ($($c1)*
            $($s0_1)* $($s1_1)* $($s2_1)*) ($($c2)* $($s0_2)* $($s1_2)* $($s2_2)*);
            $($r)*)
        };
    }
    #[cfg(
        all(
            not(
                all(all(), all(), all(), all(), all(), all(), all(), all(), all(), all())
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g3 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g4!($k $t; ($($c0)*) ($($c1)*) ($($c2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(all(), all(), all(), all(), all(), all(), all(), all(), all(), all()),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g3 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g4!($k $t; ($($c0)* $($s0_0)*) ($($c1)* $($s0_1)*) ($($c2)*
            $($s0_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            not(
                all(all(), all(), all(), all(), all(), all(), all(), all(), all(), all())
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g3 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g4!($k $t; ($($c0)* $($s1_0)*) ($($c1)* $($s1_1)*) ($($c2)*
            $($s1_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(all(), all(), all(), all(), all(), all(), all(), all(), all(), all()),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
^[[1m^[[91merror^[[0m: test failed, to rerun pass `-p vitrina-codegen --test emit`
error: process didn't exit successfully: `/home/runner/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/bin/cargo test --manifest-path /home/runner/work/vitrina/vitrina/Cargo.toml --target-dir /home/runner/work/vitrina/vitrina/target/llvm-cov-target --workspace --all-features` (exit status: 101)
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g3 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g4!($k $t; ($($c0)* $($s0_0)* $($s1_0)*) ($($c1)* $($s0_1)*
            $($s1_1)*) ($($c2)* $($s0_2)* $($s1_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            not(
                all(all(), all(), all(), all(), all(), all(), all(), all(), all(), all())
            ),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g3 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g4!($k $t; ($($c0)* $($s2_0)*) ($($c1)* $($s2_1)*) ($($c2)*
            $($s2_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(all(), all(), all(), all(), all(), all(), all(), all(), all(), all()),
            not(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g3 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g4!($k $t; ($($c0)* $($s0_0)* $($s2_0)*) ($($c1)* $($s0_1)*
            $($s2_1)*) ($($c2)* $($s0_2)* $($s2_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            not(
                all(all(), all(), all(), all(), all(), all(), all(), all(), all(), all())
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g3 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g4!($k $t; ($($c0)* $($s1_0)* $($s2_0)*) ($($c1)* $($s1_1)*
            $($s2_1)*) ($($c2)* $($s1_2)* $($s2_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(all(), all(), all(), all(), all(), all(), all(), all(), all(), all()),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            ),
            all(
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all(),
                all()
            )
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g3 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g4!($k $t; ($($c0)* $($s0_0)* $($s1_0)* $($s2_0)*) ($($c1)*
            $($s0_1)* $($s1_1)* $($s2_1)*) ($($c2)* $($s0_2)* $($s1_2)* $($s2_2)*);
            $($r)*)
        };
    }
    #[cfg(
        all(
            not(all(all(), all(), all(), all(), all(), all(), all())),
            not(all(all(), all(), all(), all(), all(), all(), all(), all())),
            not(all(all(), all(), all(), all(), all(), all(), all(), all(), all()))
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g2 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g3!($k $t; ($($c0)*) ($($c1)*) ($($c2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(all(), all(), all(), all(), all(), all(), all()),
            not(all(all(), all(), all(), all(), all(), all(), all(), all())),
            not(all(all(), all(), all(), all(), all(), all(), all(), all(), all()))
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g2 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g3!($k $t; ($($c0)* $($s0_0)*) ($($c1)* $($s0_1)*) ($($c2)*
            $($s0_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            not(all(all(), all(), all(), all(), all(), all(), all())),
            all(all(), all(), all(), all(), all(), all(), all(), all()),
            not(all(all(), all(), all(), all(), all(), all(), all(), all(), all()))
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g2 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g3!($k $t; ($($c0)* $($s1_0)*) ($($c1)* $($s1_1)*) ($($c2)*
            $($s1_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(all(), all(), all(), all(), all(), all(), all()),
            all(all(), all(), all(), all(), all(), all(), all(), all()),
            not(all(all(), all(), all(), all(), all(), all(), all(), all(), all()))
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g2 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g3!($k $t; ($($c0)* $($s0_0)* $($s1_0)*) ($($c1)* $($s0_1)*
            $($s1_1)*) ($($c2)* $($s0_2)* $($s1_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            not(all(all(), all(), all(), all(), all(), all(), all())),
            not(all(all(), all(), all(), all(), all(), all(), all(), all())),
            all(all(), all(), all(), all(), all(), all(), all(), all(), all())
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g2 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g3!($k $t; ($($c0)* $($s2_0)*) ($($c1)* $($s2_1)*) ($($c2)*
            $($s2_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(all(), all(), all(), all(), all(), all(), all()),
            not(all(all(), all(), all(), all(), all(), all(), all(), all())),
            all(all(), all(), all(), all(), all(), all(), all(), all(), all())
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g2 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g3!($k $t; ($($c0)* $($s0_0)* $($s2_0)*) ($($c1)* $($s0_1)*
            $($s2_1)*) ($($c2)* $($s0_2)* $($s2_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            not(all(all(), all(), all(), all(), all(), all(), all())),
            all(all(), all(), all(), all(), all(), all(), all(), all()),
            all(all(), all(), all(), all(), all(), all(), all(), all(), all())
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g2 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g3!($k $t; ($($c0)* $($s1_0)* $($s2_0)*) ($($c1)* $($s1_1)*
            $($s2_1)*) ($($c2)* $($s1_2)* $($s2_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(all(), all(), all(), all(), all(), all(), all()),
            all(all(), all(), all(), all(), all(), all(), all(), all()),
            all(all(), all(), all(), all(), all(), all(), all(), all(), all())
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g2 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g3!($k $t; ($($c0)* $($s0_0)* $($s1_0)* $($s2_0)*) ($($c1)*
            $($s0_1)* $($s1_1)* $($s2_1)*) ($($c2)* $($s0_2)* $($s1_2)* $($s2_2)*);
            $($r)*)
        };
    }
    #[cfg(
        all(
            not(all(all(), all(), all(), all())),
            not(all(all(), all(), all(), all(), all())),
            not(all(all(), all(), all(), all(), all(), all()))
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g1 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g2!($k $t; ($($c0)*) ($($c1)*) ($($c2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(all(), all(), all(), all()),
            not(all(all(), all(), all(), all(), all())),
            not(all(all(), all(), all(), all(), all(), all()))
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g1 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g2!($k $t; ($($c0)* $($s0_0)*) ($($c1)* $($s0_1)*) ($($c2)*
            $($s0_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            not(all(all(), all(), all(), all())),
            all(all(), all(), all(), all(), all()),
            not(all(all(), all(), all(), all(), all(), all()))
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g1 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g2!($k $t; ($($c0)* $($s1_0)*) ($($c1)* $($s1_1)*) ($($c2)*
            $($s1_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(all(), all(), all(), all()),
            all(all(), all(), all(), all(), all()),
            not(all(all(), all(), all(), all(), all(), all()))
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g1 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g2!($k $t; ($($c0)* $($s0_0)* $($s1_0)*) ($($c1)* $($s0_1)*
            $($s1_1)*) ($($c2)* $($s0_2)* $($s1_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            not(all(all(), all(), all(), all())),
            not(all(all(), all(), all(), all(), all())),
            all(all(), all(), all(), all(), all(), all())
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g1 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g2!($k $t; ($($c0)* $($s2_0)*) ($($c1)* $($s2_1)*) ($($c2)*
            $($s2_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(all(), all(), all(), all()),
            not(all(all(), all(), all(), all(), all())),
            all(all(), all(), all(), all(), all(), all())
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g1 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g2!($k $t; ($($c0)* $($s0_0)* $($s2_0)*) ($($c1)* $($s0_1)*
            $($s2_1)*) ($($c2)* $($s0_2)* $($s2_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            not(all(all(), all(), all(), all())),
            all(all(), all(), all(), all(), all()),
            all(all(), all(), all(), all(), all(), all())
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g1 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g2!($k $t; ($($c0)* $($s1_0)* $($s2_0)*) ($($c1)* $($s1_1)*
            $($s2_1)*) ($($c2)* $($s1_2)* $($s2_2)*); $($r)*)
        };
    }
    #[cfg(
        all(
            all(all(), all(), all(), all()),
            all(all(), all(), all(), all(), all()),
            all(all(), all(), all(), all(), all(), all())
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g1 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g2!($k $t; ($($c0)* $($s0_0)* $($s1_0)* $($s2_0)*) ($($c1)*
            $($s0_1)* $($s1_1)* $($s2_1)*) ($($c2)* $($s0_2)* $($s1_2)* $($s2_2)*);
            $($r)*)
        };
    }
    #[cfg(all(not(all(all())), not(all(all(), all())), not(all(all(), all(), all()))))]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g0 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g1!($k $t; ($($c0)*) ($($c1)*) ($($c2)*); $($r)*)
        };
    }
    #[cfg(all(all(all()), not(all(all(), all())), not(all(all(), all(), all()))))]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g0 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g1!($k $t; ($($c0)* $($s0_0)*) ($($c1)* $($s0_1)*) ($($c2)*
            $($s0_2)*); $($r)*)
        };
    }
    #[cfg(all(not(all(all())), all(all(), all()), not(all(all(), all(), all()))))]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g0 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g1!($k $t; ($($c0)* $($s1_0)*) ($($c1)* $($s1_1)*) ($($c2)*
            $($s1_2)*); $($r)*)
        };
    }
    #[cfg(all(all(all()), all(all(), all()), not(all(all(), all(), all()))))]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g0 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g1!($k $t; ($($c0)* $($s0_0)* $($s1_0)*) ($($c1)* $($s0_1)*
            $($s1_1)*) ($($c2)* $($s0_2)* $($s1_2)*); $($r)*)
        };
    }
    #[cfg(all(not(all(all())), not(all(all(), all())), all(all(), all(), all())))]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g0 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g1!($k $t; ($($c0)* $($s2_0)*) ($($c1)* $($s2_1)*) ($($c2)*
            $($s2_2)*); $($r)*)
        };
    }
    #[cfg(all(all(all()), not(all(all(), all())), all(all(), all(), all())))]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g0 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g1!($k $t; ($($c0)* $($s0_0)* $($s2_0)*) ($($c1)* $($s0_1)*
            $($s2_1)*) ($($c2)* $($s0_2)* $($s2_2)*); $($r)*)
        };
    }
    #[cfg(all(not(all(all())), all(all(), all()), all(all(), all(), all())))]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g0 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g1!($k $t; ($($c0)* $($s1_0)* $($s2_0)*) ($($c1)* $($s1_1)*
            $($s2_1)*) ($($c2)* $($s1_2)* $($s2_2)*); $($r)*)
        };
    }
    #[cfg(all(all(all()), all(all(), all()), all(all(), all(), all())))]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g0 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*) ($($c2:tt)*); (($($s0_0:tt)*)
            ($($s0_1:tt)*) ($($s0_2:tt)*)) (($($s1_0:tt)*) ($($s1_1:tt)*) ($($s1_2:tt)*))
            (($($s2_0:tt)*) ($($s2_1:tt)*) ($($s2_2:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g1!($k $t; ($($c0)* $($s0_0)* $($s1_0)* $($s2_0)*) ($($c1)*
            $($s0_1)* $($s1_1)* $($s2_1)*) ($($c2)* $($s0_2)* $($s1_2)* $($s2_2)*);
            $($r)*)
        };
    }
    impl S {
        /// Creates a new instance.
        pub const fn new(
            #[cfg(all(all()))]
            __vitrina_g0: u8,
            #[cfg(all(all(), all()))]
            __vitrina_g1: u8,
            #[cfg(all(all(), all(), all()))]
            __vitrina_g2: u8,
            #[cfg(all(all(), all(), all(), all()))]
            __vitrina_g3: u8,
            #[cfg(all(all(), all(), all(), all(), all()))]
            __vitrina_g4: u8,
            #[cfg(all(all(), all(), all(), all(), all(), all()))]
            __vitrina_g5: u8,
            #[cfg(all(all(), all(), all(), all(), all(), all(), all()))]
            __vitrina_g6: u8,
            #[cfg(all(all(), all(), all(), all(), all(), all(), all(), all()))]
            __vitrina_g7: u8,
            #[cfg(all(all(), all(), all(), all(), all(), all(), all(), all(), all()))]
            __vitrina_g8: u8,
            #[cfg(
                all(all(), all(), all(), all(), all(), all(), all(), all(), all(), all())
            )]
            __vitrina_g9: u8,
            #[cfg(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )]
            __vitrina_g10: u8,
            #[cfg(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )]
            __vitrina_g11: u8,
            #[cfg(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )]
            __vitrina_g12: u8,
            #[cfg(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )]
            __vitrina_g13: u8,
            #[cfg(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )]
            __vitrina_g14: u8,
            #[cfg(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )]
            __vitrina_g15: u8,
            #[cfg(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )]
            __vitrina_g16: u8,
            #[cfg(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )]
            __vitrina_g17: u8,
            #[cfg(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )]
            __vitrina_g18: u8,
            #[cfg(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )]
            __vitrina_g19: u8,
            #[cfg(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )]
            __vitrina_g20: u8,
            #[cfg(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )]
            __vitrina_g21: u8,
            #[cfg(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )]
            __vitrina_g22: u8,
            #[cfg(
                all(
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all(),
                    all()
                )
            )]
            __vitrina_g23: u8,
            __vitrina_tail: u32,
        ) -> Self {
            Self(
                #[cfg(all(all()))]
                __vitrina_g0,
                #[cfg(all(all(), all()))]
                __vitrina_g1,
                #[cfg(all(all(), all(), all()))]
                __vitrina_g2,
                #[cfg(all(all(), all(), all(), all()))]
                __vitrina_g3,
                #[cfg(all(all(), all(), all(), all(), all()))]
                __vitrina_g4,
                #[cfg(all(all(), all(), all(), all(), all(), all()))]
                __vitrina_g5,
                #[cfg(all(all(), all(), all(), all(), all(), all(), all()))]
                __vitrina_g6,
                #[cfg(all(all(), all(), all(), all(), all(), all(), all(), all()))]
                __vitrina_g7,
                #[cfg(
                    all(all(), all(), all(), all(), all(), all(), all(), all(), all())
                )]
                __vitrina_g8,
                #[cfg(
                    all(
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all()
                    )
                )]
                __vitrina_g9,
                #[cfg(
                    all(
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all()
                    )
                )]
                __vitrina_g10,
                #[cfg(
                    all(
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all()
                    )
                )]
                __vitrina_g11,
                #[cfg(
                    all(
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all()
                    )
                )]
                __vitrina_g12,
                #[cfg(
                    all(
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all()
                    )
                )]
                __vitrina_g13,
                #[cfg(
                    all(
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all()
                    )
                )]
                __vitrina_g14,
                #[cfg(
                    all(
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all()
                    )
                )]
                __vitrina_g15,
                #[cfg(
                    all(
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all()
                    )
                )]
                __vitrina_g16,
                #[cfg(
                    all(
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all()
                    )
                )]
                __vitrina_g17,
                #[cfg(
                    all(
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all()
                    )
                )]
                __vitrina_g18,
                #[cfg(
                    all(
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all()
                    )
                )]
                __vitrina_g19,
                #[cfg(
                    all(
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all()
                    )
                )]
                __vitrina_g20,
                #[cfg(
                    all(
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all()
                    )
                )]
                __vitrina_g21,
                #[cfg(
                    all(
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all()
                    )
                )]
                __vitrina_g22,
                #[cfg(
                    all(
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all(),
                        all()
                    )
                )]
                __vitrina_g23,
                __vitrina_tail,
            )
        }
        /// Returns a copy of `tail`.
        pub const fn tail(&self) -> u32 {
            __vitrina_g0!(
                move self; () () (); ((1) () ()) ((1) () ()) ((1) () ()) ((1) () ()) ((1)
                () ()) ((1) () ()) ((1) () ()) ((1) () ()) ((1) () ()) ((1) () ()) ((1)
                () ()) ((1) () ()) ((1) () ()) ((1) () ()) ((1) () ()) ((1) () ()) ((1)
                () ()) ((1) () ()) ((1) () ()) ((1) () ()) ((1) () ()) ((1) () ()) ((1)
                () ()) ((1) () ())
            )
        }
    }
};
