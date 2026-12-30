//! Integers that a program keeps apart: a type of its own for each kind.
//!
//! The translator prints `pub struct Pointer(pub i32)` and gives it the
//! operations that mean something. Each does what the `i32` inside would do, in
//! a debug build and in a release build, so that the types cost nothing and
//! change nothing.

/// The operators in the list, on the `i32` inside.
#[doc(hidden)]
#[macro_export]
macro_rules! kind_ops {
    ($($op:ident $f:ident ($l:ty, $r:ty) -> $o:ident = |$a:ident, $b:ident| $e:expr;)*) => {$(
        impl ::std::ops::$op<$r> for $l {
            type Output = $o;
            #[inline]
            fn $f(self, other: $r) -> $o {
                let ($a, $b) = (self, other);
                $e
            }
        }
    )*};
    (assign $($op:ident $f:ident ($l:ty, $r:ty) = |$a:ident, $b:ident| $e:expr;)*) => {$(
        impl ::std::ops::$op<$r> for $l {
            #[inline]
            fn $f(&mut self, other: $r) {
                let ($a, $b) = (self, other);
                $e
            }
        }
    )*};
}

/// What every kind has: a zero, its number, and comparison with a plain number.
#[doc(hidden)]
#[macro_export]
macro_rules! kind {
    ($t:ident) => {
        impl $crate::Zero for $t {
            #[inline]
            fn zero() -> Self {
                $t(0)
            }
        }
        impl ::std::convert::From<$t> for i32 {
            #[inline]
            fn from(x: $t) -> i32 {
                x.0
            }
        }
        impl ::std::cmp::PartialEq<i32> for $t {
            #[inline]
            fn eq(&self, n: &i32) -> bool {
                self.0 == *n
            }
        }
        impl ::std::cmp::PartialEq<$t> for i32 {
            #[inline]
            fn eq(&self, x: &$t) -> bool {
                *self == x.0
            }
        }
        impl ::std::cmp::PartialOrd<i32> for $t {
            #[inline]
            fn partial_cmp(&self, n: &i32) -> Option<::std::cmp::Ordering> {
                self.0.partial_cmp(n)
            }
        }
        impl ::std::cmp::PartialOrd<$t> for i32 {
            #[inline]
            fn partial_cmp(&self, x: &$t) -> Option<::std::cmp::Ordering> {
                self.partial_cmp(&x.0)
            }
        }
    };
}

/// A number added to one of a kind.
#[doc(hidden)]
#[macro_export]
macro_rules! kind_steps {
    ($t:ident) => {
        $crate::kind_ops! {
            Add add ($t, i32) -> $t = |x, n| $t(x.0 + n);
            Add add (i32, $t) -> $t = |n, x| $t(n + x.0);
            Sub sub ($t, i32) -> $t = |x, n| $t(x.0 - n);
        }
        $crate::kind_ops! { assign
            AddAssign add_assign ($t, i32) = |x, n| x.0 += n;
            SubAssign sub_assign ($t, i32) = |x, n| x.0 -= n;
        }
    };
}

/// A kind that only tells things apart.
#[macro_export]
macro_rules! code {
    ($t:ident) => {
        $crate::kind!($t);
    };
}

/// A kind that says where something is. A number can be added to it, and the
/// difference of two is a number.
#[macro_export]
macro_rules! index {
    ($t:ident) => {
        $crate::kind!($t);
        $crate::kind_steps!($t);
        impl $t {
            /// The place in an array that starts at 0.
            #[inline]
            pub fn index(self) -> usize {
                self.0 as usize
            }
        }
        $crate::kind_ops! {
            Sub sub ($t, $t) -> i32 = |x, y| x.0 - y.0;
        }
    };
}

/// A kind that says how much there is of something. Two can be added, and one
/// can be multiplied or divided by a number.
#[macro_export]
macro_rules! amount {
    ($t:ident) => {
        $crate::kind!($t);
        $crate::kind_steps!($t);
        impl $t {
            #[inline]
            pub fn abs(self) -> Self {
                $t(self.0.abs())
            }
        }
        impl ::std::ops::Neg for $t {
            type Output = $t;
            #[inline]
            fn neg(self) -> $t {
                $t(-self.0)
            }
        }
        $crate::kind_ops! {
            Add add ($t, $t) -> $t = |x, y| $t(x.0 + y.0);
            Sub sub ($t, $t) -> $t = |x, y| $t(x.0 - y.0);
            Sub sub (i32, $t) -> $t = |n, x| $t(n - x.0);
            Mul mul ($t, i32) -> $t = |x, n| $t(x.0 * n);
            Mul mul (i32, $t) -> $t = |n, x| $t(n * x.0);
            Div div ($t, i32) -> $t = |x, n| $t(x.0 / n);
            Div div ($t, $t) -> i32 = |x, y| x.0 / y.0;
        }
        $crate::kind_ops! { assign
            AddAssign add_assign ($t, $t) = |x, y| x.0 += y.0;
            SubAssign sub_assign ($t, $t) = |x, y| x.0 -= y.0;
            MulAssign mul_assign ($t, i32) = |x, n| x.0 *= n;
        }
    };
}

#[cfg(test)]
mod tests {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    struct Pointer(i32);
    index!(Pointer);
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    struct Scaled(i32);
    amount!(Scaled);
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    struct Command(i32);
    code!(Command);

    #[test]
    fn an_index_moves_by_numbers() {
        let mut p = Pointer(3) + 2;
        p -= 1;
        assert_eq!((p, p.index(), p - Pointer(1)), (Pointer(4), 4, 3));
        assert!(p == 4 && 3 < p && p < Pointer(5));
    }

    #[test]
    fn an_amount_is_added_and_scaled() {
        let mut x = Scaled(7) * 2 + Scaled(1);
        x += Scaled(-30);
        assert_eq!((x, x.abs(), -x), (Scaled(-15), Scaled(15), Scaled(15)));
        // Division cuts toward zero, as Pascal's `div` does.
        assert_eq!((x / 2, x / Scaled(4)), (Scaled(-7), -3));
    }

    #[test]
    fn a_code_is_only_compared() {
        assert!(Command(3) == 3 && Command(3) < Command(4));
        assert_eq!(i32::from(Command(3)), 3);
    }
}
