//! Arithmetic with scaled dimensions.
//!
//! # Arithmetic with scaled dimensions
//!
//! Part 7 of the book, §105 to §115.
//!
//! ## §105
//!
//! The principal computations performed by TeX are done entirely in terms of
//! integers less than `2^31` in magnitude; and divisions are done only when both
//! dividend and divisor are nonnegative. Thus, the arithmetic specified in this
//! program can be carried out in exactly the same way on a wide variety of
//! computers, including some small ones. Why? Because the arithmetic
//! calculations need to be spelled out precisely in order to guarantee that
//! TeX will produce identical output on different machines. If some
//! quantities were rounded differently in different implementations, we would
//! find that line breaks and even page breaks might occur in different places.
//! Hence the arithmetic of TeX has been designed with care, and systems that
//! claim to be implementations of TeX82 should follow precisely the
//! calculations as they appear in the present program.
//!
//! (Actually there are three places where TeX uses `div` with a possibly negative
//! numerator. These are harmless; see `div` in the index. Also if the user
//! sets the `\time` or the `\year` to a negative value, some diagnostic
//! information will involve negative-numerator division. The same remarks
//! apply for `mod` as well as for `div`.)
//!
//! ## §107
//!
//! Fixed-point arithmetic is done on *scaled integers* that are multiples
//! of `2^(-16)`. In other words, a binary point is assumed to be sixteen bit
//! positions from the right end of a binary computer word.
//!
//! ## §110
//!
//! Physical sizes that a TeX user specifies for portions of documents are
//! represented internally as scaled points. Thus, if we define an ‘sp’ (scaled
//! point) as a unit equal to `2^(-16)` printer’s points, every dimension
//! inside of TeX is an integer number of sp. There are exactly
//! 4,736,286.72 sp per inch.  Users are not allowed to specify dimensions
//! larger than `2^30-1` sp, which is a distance of about 18.892 feet (5.7583
//! meters); two such quantities can be added without overflow on a 32-bit
//! computer.
//!
//! The present implementation of TeX does not check for overflow when
//! dimensions are added or subtracted. This could be done by inserting a
//! few dozen tests of the form ‘`if x>=0o10000000000 then`’, but the chance of overflow is so remote that
//! such tests do not seem worthwhile.
//!
//! TeX needs to do only a few arithmetic operations on scaled quantities,
//! other than addition and subtraction, and the following subroutines do most of
//! the work. A single computation might use several subroutine calls, and it is
//! desirable to avoid producing multiple error messages in case of arithmetic
//! overflow; so the routines set the global variable [`arith_error`] to `true`
//! instead of reporting errors directly to the user. Another global variable,
//! [`remainder`], holds the remainder after a division.
//!
//! ## §115
//!
//! When TeX “packages” a list into a box, it needs to calculate the
//! proportionality ratio by which the glue inside the box should stretch
//! or shrink. This calculation does not affect TeX’s decision making,
//! so the precise details of rounding, etc., in the glue calculation are not
//! of critical importance for the consistency of results on different computers.
//!
//! We shall use the type `glue_ratio` for such proportionality ratios.
//! A glue ratio should take the same amount of memory as an
//! `integer` (usually 32 bits) if it is to blend smoothly with TeX’s
//! other data structures. Thus `glue_ratio` should be equivalent to
//! `short_real` in some implementations of Pascal. Alternatively,
//! it is possible to deal with glue ratios using nothing but fixed-point
//! arithmetic; see *TUGboat 3*,1 (March 1982), 10–27. (But the
//! routines cited there must be modified to allow negative glue ratios.)
//!
//! [`arith_error`]: field@crate::arith::Arithmetic::arith_error
//! [`remainder`]: field@crate::arith::Arithmetic::remainder

use crate::strings::StringPool;
use crate::print::Printer;
use crate::equivalents::Equivalents;
use pascal_rt::{amount, odd};

pub mod random;

/// Infinitely bad value.
///
/// §114
pub const INF_BAD: i32 = 10000;

/// This type is used for scaled integers.
///
/// §107
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Scaled(pub i32);

amount!(Scaled);

/// Arithmetic with scaled dimensions.
pub struct Arithmetic {
    /// Has arithmetic overflow occurred recently?
    ///
    /// §110
    pub arith_error: bool,
    /// Amount subtracted to get an exact division.
    ///
    /// §110
    pub remainder: Scaled,
}

impl Default for Arithmetic {
    fn default() -> Self {
        Arithmetic {
            arith_error: false,
            remainder: Scaled(0),
        }
    }
}

impl Arithmetic {
    /// The first arithmetical subroutine we need computes `nx+y`, where `x`
    /// and `y` are [`scaled`] and `n` is an integer. We will also use it to
    /// multiply integers.
    ///
    /// §111
    ///
    /// [`scaled`]: crate::arith::Scaled
    pub fn mult_and_add(
        &mut self,
        mut n: i32,
        mut x: Scaled,
        mut y: Scaled,
        mut max_answer: Scaled,
    ) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        if n < 0 {
            x = -x;
            n = -n;
        }
        if n == 0 {
            ret = y;
        } else if x <= (max_answer - y) / n && -x <= (max_answer + y) / n {
            ret = n * x + y;
        } else {
            self.arith_error = true;
            ret = Scaled(0);
        };
        ret
    }

    /// We also need to divide scaled dimensions by integers.
    ///
    /// §112
    pub fn x_over_n(&mut self, mut x: Scaled, mut n: i32) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut negative: bool = false;
        negative = false;
        if n == 0 {
            self.arith_error = true;
            ret = Scaled(0);
            self.remainder = x;
        } else {
            if n < 0 {
                x = -x;
                n = -n;
                negative = true;
            }
            if x >= 0 {
                ret = x / n;
                self.remainder = Scaled(x.0 % n);
            } else {
                ret = -(-x / n);
                self.remainder = Scaled(-((-x).0 % n));
            };
        };
        if negative {
            self.remainder = -self.remainder;
        }
        ret
    }

    /// Then comes the multiplication of a scaled number by a fraction `n/d`,
    /// where `n` and `d` are nonnegative integers `<=` and `d` is
    /// positive. It would be too dangerous to multiply by `n` and then divide
    /// by `d`, in separate operations, since overflow might well occur; and it
    /// would be too inaccurate to divide by `d` and then multiply by `n`. Hence
    /// this subroutine simulates 1.5-precision arithmetic.
    ///
    /// §113
    pub fn xn_over_d(&mut self, mut x: Scaled, mut n: i32, mut d: i32) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut positive: bool = false;
        let mut t: i32 = 0;
        let mut u: Scaled = Scaled(0);
        let mut v: i32 = 0;
        if x >= 0 {
            positive = true;
        } else {
            x = -x;
            positive = false;
        };
        t = x.0 % 32768 * n;
        u = x / 32768 * n + Scaled(t / 32768);
        v = u.0 % d * 32768 + t % 32768;
        if u / d >= 32768 {
            self.arith_error = true;
        } else {
            u = 32768 * (u / d) + Scaled(v / d);
        };
        if positive {
            ret = u;
            self.remainder = Scaled(v % d);
        } else {
            ret = -u;
            self.remainder = Scaled(-(v % d));
        };
        ret
    }
}

impl Equivalents {
    /// Prints scaled real, rounded to five digits.
    ///
    /// Conversely, here is a procedure analogous to [`print_int`]. If the output
    /// of this procedure is subsequently read by TeX and converted by the
    /// [`round_decimals`] routine above, it turns out that the original value will
    /// be reproduced exactly; the “simplest” such decimal number is output,
    /// but there is always at least one digit following the decimal point.
    ///
    /// The invariant relation in the `repeat` loop is that a sequence of
    /// decimal digits yet to be printed will yield the original number if and only if
    /// they form a fraction `f` in the range `s-δ≤10·2^16f<s`.
    /// We can stop if and only if `f=0` satisfies this condition; the loop will
    /// terminate before `s` can possibly become zero.
    ///
    /// §109
    ///
    /// [`print_int`]: crate::print::Printer::print_int
    /// [`round_decimals`]: crate::print::Printer::round_decimals
    pub fn print_scaled(
        &mut self,
        mut s: Scaled,
        printer: &mut Printer,
        strings: &mut StringPool,
    ) {
        let mut delta: Scaled = Scaled(0);
        if s < 0 {
            printer.print_char(45, self, strings);
            s = -s;
        }
        printer.print_int((s / 65536).0, self, strings);
        printer.print_char(46, self, strings);
        s = Scaled(10 * (s.0 % 65536) + 5);
        delta = Scaled(10);
        loop {
            if delta > 65536 {
                s -= 17232;
            }
            printer.print_char((48 + s / 65536).0, self, strings);
            s = Scaled(10 * (s.0 % 65536));
            delta *= 10;
            if s <= delta {
                break;
            }
        };
    }
}

impl Printer {
    /// Converts a decimal fraction.
    ///
    /// The following function is used to create a scaled integer from a given decimal
    /// fraction `(.d_0d_1…d_(k-1))`, where `0<=k<=17`. The digit `d_i` is
    /// given in `dig[i]`, and the calculation produces a correctly rounded result.
    ///
    /// §108
    pub fn round_decimals(&mut self, mut k: i32) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut a: i32 = 0;
        a = 0;
        while k > 0 {
            k -= 1;
            a = (a + self.dig[k as usize] as i32 * 131072) / 10;
        }
        ret = Scaled((a + 1) / 2);
        ret
    }
}

/// Here is a routine that calculates half of an integer, using an
/// unambiguous convention with respect to signed odd numbers.
///
/// §106
pub fn half(mut x: i32) -> i32 {
    let mut ret: i32 = 0;
    if odd(x) {
        ret = (x + 1) / 2;
    } else {
        ret = x / 2;
    };
    ret
}

/// Compute badness, given `t>=0`.
///
/// The next subroutine is used to compute the “badness” of glue, when a
/// total `t` is supposed to be made from amounts that sum to `s`.  According
/// to *The TeXbook*, the badness of this situation is `100(t/s)^3`;
/// however, badness is simply a heuristic, so we need not squeeze out the
/// last drop of accuracy when computing it. All we really want is an
/// approximation that has similar properties.
///
/// The actual method used to compute the badness is easier to read from the
/// program than to describe in words. It produces an integer value that is a
/// reasonably close approximation to `100(t/s)^3`, and all implementations
/// of TeX should use precisely this method. Any badness of `2^13` or more is
/// treated as infinitely bad, and represented by 10000.
///
/// It is not difficult to prove that
///
/// ~~~text
/// badness(t+1,s)>=badness(t,s) >=badness(t,s+1).
/// ~~~
///
/// The badness function defined here is capable of
/// computing at most 1095 distinct values, but that is plenty.
///
/// §114
pub fn badness(mut t: Scaled, mut s: Scaled) -> i32 {
    let mut ret: i32 = 0;
    let mut r: i32 = 0;
    if t == 0 {
        ret = 0;
    } else if s <= 0 {
        ret = INF_BAD;
    } else {
        if t <= 7230584 {
            r = t * 297 / s;
        } else if s >= 1663497 {
            r = t / (s / 297);
        } else {
            r = t.0;
        };
        if r > 1290 {
            ret = INF_BAD;
        } else {
            ret = (r * r * r + 131072) / 262144;
        };
    };
    ret
}
