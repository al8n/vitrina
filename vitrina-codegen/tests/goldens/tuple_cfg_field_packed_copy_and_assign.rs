#[repr(packed)]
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
    u32,
    bool,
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
        (@ at $k:ident $t:expr; 0 0) => {
            __vitrina_tuple!(@ p $k $t; 0)
        };
        (@ at $k:ident $t:expr; 1 0) => {
            __vitrina_tuple!(@ p $k $t; 1)
        };
        (@ at $k:ident $t:expr; 2 0) => {
            __vitrina_tuple!(@ p $k $t; 2)
        };
        (@ at $k:ident $t:expr; 3 0) => {
            __vitrina_tuple!(@ p $k $t; 3)
        };
        (@ at $k:ident $t:expr; 0 1) => {
            __vitrina_tuple!(@ p $k $t; 4)
        };
        (@ at $k:ident $t:expr; 1 1) => {
            __vitrina_tuple!(@ p $k $t; 5)
        };
        (@ at $k:ident $t:expr; 2 1) => {
            __vitrina_tuple!(@ p $k $t; 6)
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
            not(all(all(), all(), all(), all())),
            not(all(all(), all(), all(), all(), all()))
        )
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g1 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*); (($($s0_0:tt)*) ($($s0_1:tt)*))
            (($($s1_0:tt)*) ($($s1_1:tt)*))
        ) => {
            __vitrina_tuple!(@ c $k $t; (); 0; ($($c0)*); ($($c1)*))
        };
    }
    #[cfg(
        all(all(all(), all(), all(), all()), not(all(all(), all(), all(), all(), all())))
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g1 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*); (($($s0_0:tt)*) ($($s0_1:tt)*))
            (($($s1_0:tt)*) ($($s1_1:tt)*))
        ) => {
            __vitrina_tuple!(@ c $k $t; (); 0; ($($c0)* $($s0_0)*); ($($c1)* $($s0_1)*))
        };
    }
    #[cfg(
        all(not(all(all(), all(), all(), all())), all(all(), all(), all(), all(), all()))
    )]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g1 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*); (($($s0_0:tt)*) ($($s0_1:tt)*))
            (($($s1_0:tt)*) ($($s1_1:tt)*))
        ) => {
            __vitrina_tuple!(@ c $k $t; (); 0; ($($c0)* $($s1_0)*); ($($c1)* $($s1_1)*))
        };
    }
    #[cfg(all(all(all(), all(), all(), all()), all(all(), all(), all(), all(), all())))]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g1 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*); (($($s0_0:tt)*) ($($s0_1:tt)*))
            (($($s1_0:tt)*) ($($s1_1:tt)*))
        ) => {
            __vitrina_tuple!(@ c $k $t; (); 0; ($($c0)* $($s0_0)* $($s1_0)*); ($($c1)*
            $($s0_1)* $($s1_1)*))
        };
    }
    #[cfg(all(not(all(all())), not(all(all(), all())), not(all(all(), all(), all()))))]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g0 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*); (($($s0_0:tt)*) ($($s0_1:tt)*))
            (($($s1_0:tt)*) ($($s1_1:tt)*)) (($($s2_0:tt)*) ($($s2_1:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g1!($k $t; ($($c0)*) ($($c1)*); $($r)*)
        };
    }
    #[cfg(all(all(all()), not(all(all(), all())), not(all(all(), all(), all()))))]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g0 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*); (($($s0_0:tt)*) ($($s0_1:tt)*))
            (($($s1_0:tt)*) ($($s1_1:tt)*)) (($($s2_0:tt)*) ($($s2_1:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g1!($k $t; ($($c0)* $($s0_0)*) ($($c1)* $($s0_1)*); $($r)*)
        };
    }
    #[cfg(all(not(all(all())), all(all(), all()), not(all(all(), all(), all()))))]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g0 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*); (($($s0_0:tt)*) ($($s0_1:tt)*))
            (($($s1_0:tt)*) ($($s1_1:tt)*)) (($($s2_0:tt)*) ($($s2_1:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g1!($k $t; ($($c0)* $($s1_0)*) ($($c1)* $($s1_1)*); $($r)*)
        };
    }
    #[cfg(all(all(all()), all(all(), all()), not(all(all(), all(), all()))))]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g0 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*); (($($s0_0:tt)*) ($($s0_1:tt)*))
            (($($s1_0:tt)*) ($($s1_1:tt)*)) (($($s2_0:tt)*) ($($s2_1:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g1!($k $t; ($($c0)* $($s0_0)* $($s1_0)*) ($($c1)* $($s0_1)*
            $($s1_1)*); $($r)*)
        };
    }
    #[cfg(all(not(all(all())), not(all(all(), all())), all(all(), all(), all())))]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g0 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*); (($($s0_0:tt)*) ($($s0_1:tt)*))
            (($($s1_0:tt)*) ($($s1_1:tt)*)) (($($s2_0:tt)*) ($($s2_1:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g1!($k $t; ($($c0)* $($s2_0)*) ($($c1)* $($s2_1)*); $($r)*)
        };
    }
    #[cfg(all(all(all()), not(all(all(), all())), all(all(), all(), all())))]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g0 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*); (($($s0_0:tt)*) ($($s0_1:tt)*))
            (($($s1_0:tt)*) ($($s1_1:tt)*)) (($($s2_0:tt)*) ($($s2_1:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g1!($k $t; ($($c0)* $($s0_0)* $($s2_0)*) ($($c1)* $($s0_1)*
            $($s2_1)*); $($r)*)
        };
    }
    #[cfg(all(not(all(all())), all(all(), all()), all(all(), all(), all())))]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g0 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*); (($($s0_0:tt)*) ($($s0_1:tt)*))
            (($($s1_0:tt)*) ($($s1_1:tt)*)) (($($s2_0:tt)*) ($($s2_1:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g1!($k $t; ($($c0)* $($s1_0)* $($s2_0)*) ($($c1)* $($s1_1)*
            $($s2_1)*); $($r)*)
        };
    }
    #[cfg(all(all(all()), all(all(), all()), all(all(), all(), all())))]
    #[allow(unused_macros)]
    macro_rules! __vitrina_g0 {
        (
            $k:ident $t:expr; ($($c0:tt)*) ($($c1:tt)*); (($($s0_0:tt)*) ($($s0_1:tt)*))
            (($($s1_0:tt)*) ($($s1_1:tt)*)) (($($s2_0:tt)*) ($($s2_1:tt)*)) $($r:tt)*
        ) => {
            __vitrina_g1!($k $t; ($($c0)* $($s0_0)* $($s1_0)* $($s2_0)*) ($($c1)*
            $($s0_1)* $($s1_1)* $($s2_1)*); $($r)*)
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
            __vitrina_tail: u32,
            __vitrina_flag: bool,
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
                __vitrina_tail,
                __vitrina_flag,
            )
        }
        /// Returns a copy of `tail`.
        pub const fn tail(&self) -> u32 {
            __vitrina_g0!(move self; () (); ((1) ()) ((1) ()) ((1) ()) ((1) ()) ((1) ()))
        }
        /// Sets `tail`.
        pub const fn set_tail(&mut self, __vitrina_value: u32) -> &mut Self {
            __vitrina_g0!(
                move self; () (); ((1) ()) ((1) ()) ((1) ()) ((1) ()) ((1) ())
            ) = __vitrina_value;
            self
        }
        /// Flips `flag`.
        pub const fn toggle_flag(&mut self) -> &mut Self {
            let __vitrina_prev: ::core::primitive::bool = __vitrina_g0!(
                move self; (1) (); ((1) ()) ((1) ()) ((1) ()) ((1) ()) ((1) ())
            );
            __vitrina_g0!(
                move self; (1) (); ((1) ()) ((1) ()) ((1) ()) ((1) ()) ((1) ())
            ) = !__vitrina_prev;
            self
        }
    }
};
