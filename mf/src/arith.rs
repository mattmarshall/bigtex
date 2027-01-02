//! Arithmetic with scaled numbers.
//!
//! Methods of [`Mf`]:
//!
//! - [`print_scaled`](crate::Mf::print_scaled): Prints scaled real, rounded to five digits.
//! - [`print_two`](crate::Mf::print_two): Prints ‘`(x,y)`’.
//! - [`clear_arith`](crate::Mf::clear_arith): At crucial points the program will say `check_arith`, to test if an arithmetic error has been detected.
//!
//! # Arithmetic with scaled numbers
//!
//! Part 7 of the book, §95 to §119.
//!
//! ## §95
//!
//! The principal computations performed by METAFONT are done entirely in terms of
//! integers less than `2^31` in magnitude; thus, the arithmetic specified in this
//! program can be carried out in exactly the same way on a wide variety of
//! computers, including some small ones.
//!
//! But Pascal does not define the `div`
//! operation in the case of negative dividends; for example, the result of
//! `(-2*n-1) div 2` is `-(n+1)` on some computers and `-n` on others.
//! There are two principal types of arithmetic: “translation-preserving,”
//! in which the identity `(a+q*b)div b=(a div b)+q` is valid; and
//! “negation-preserving,” in which `(-a)div b=-(a div b)`. This leads to
//! two METAFONTs, which can produce different results, although the differences
//! should be negligible when the language is being used properly.
//! The TeX processor has been defined carefully so that both varieties
//! of arithmetic will produce identical output, but it would be too
//! inefficient to constrain METAFONT in a similar way.
//!
//! ## §96
//!
//! One of METAFONT’s most common operations is the calculation of
//! `⌊(a+b)/2⌋`,
//! the midpoint of two given integers `a` and `b`. The only decent way to do
//! this in Pascal is to write ‘`(a+b) div 2`’; but on most machines it is
//! far more efficient to calculate ‘`(a+b)` right shifted one bit’.
//!
//! Therefore the midpoint operation will always be denoted by ‘`half(a+b)`’
//! in this program. If METAFONT is being implemented with languages that permit
//! binary shifting, the `half` macro should be changed to make this operation
//! as efficient as possible.
//!
//! ## §97
//!
//! A single computation might use several subroutine calls, and it is
//! desirable to avoid producing multiple error messages in case of arithmetic
//! overflow. So the routines below set the global variable [`arith_error`] to `true`
//! instead of reporting errors directly to the user.
//!
//! ## §101
//!
//! Fixed-point arithmetic is done on *scaled integers* that are multiples
//! of `2^(-16)`. In other words, a binary point is assumed to be sixteen bit
//! positions from the right end of a binary computer word.
//!
//! ## §105
//!
//! The [`scaled`] quantities in METAFONT programs are generally supposed to be
//! less than `2^12` in absolute value, so METAFONT does much of its internal
//! arithmetic with 28 significant bits of precision. A [`fraction`] denotes
//! a scaled integer whose binary point is assumed to be 28 bit positions
//! from the right.
//!
//! ## §106
//!
//! In fact, the two sorts of scaling discussed above aren’t quite
//! sufficient; METAFONT has yet another, used internally to keep track of angles
//! in units of `2^(-20)` degrees.
//!
//! ## §108
//!
//! The `repeat` loop here preserves the following invariant relations
//! between `f`, `p`, and `q`:
//! (i) `0<=p<q`; (ii) `fq+p=2^k(q+p_0)`, where `k` is an integer and
//! `p_0` is the original value of `p`.
//!
//! Notice that the computation specifies
//! `(p-q)+p` instead of `(p+p)-q`, because the latter could overflow.
//! Let us hope that optimizing compilers do not miss this point; a
//! special variable `be_careful` is used to emphasize the necessary
//! order of computation. Optimizing compilers should keep `be_careful`
//! in a register, not store it in memory.
//!
//! ## §111
//!
//! The invariant relations in this case are (i) `⌊(qf+p)/2^k⌋=⌊qf_0/2^28+1/2⌋`, where `k` is an integer and
//! `f_0` is the original value of `f`; (ii) `2^k≤f<2^(k+1)`.
//!
//! [`arith_error`]: field@crate::arith::Arithmetic::arith_error
//! [`fraction`]: crate::arith::Fraction
//! [`scaled`]: crate::arith::Scaled

use crate::Mf;
use crate::print::Printer;
use crate::errors::{ERROR_STOP_MODE, Exit};
use pascal_rt::{amount, odd};

pub mod functions;

/// This type is used for scaled fractions.
///
/// §105
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fraction(pub i32);

amount!(Fraction);

/// This type is used for scaled integers.
///
/// §101
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Scaled(pub i32);

amount!(Scaled);

/// Arithmetic with scaled numbers.
pub struct Arithmetic {
    /// Has arithmetic overflow occurred recently?
    ///
    /// §97
    pub arith_error: bool,
}

impl Default for Arithmetic {
    fn default() -> Self {
        Arithmetic { arith_error: false }
    }
}

impl Arithmetic {
    /// Addition is not always checked to make sure that it doesn’t overflow,
    /// but in places where overflow isn’t too unlikely the `slow_add` routine
    /// is used.
    ///
    /// §100
    pub fn slow_add(&mut self, mut x: i32, mut y: i32) -> i32 {
        let mut ret: i32 = 0;
        if x >= 0 {
            if y <= 2147483647 - x {
                ret = x + y;
            } else {
                self.arith_error = true;
                ret = 2147483647;
            };
        } else if -y <= 2147483647 + x {
            ret = x + y;
        } else {
            self.arith_error = true;
            ret = -2147483647;
        };
        ret
    }

    /// The `make_fraction` routine produces the [`fraction`] equivalent of
    /// `p/q`, given integers `p` and `q`; it computes the integer
    /// `f=⌊2^28p/q+1/2⌋`, when `p` and `q` are
    /// positive. If `p` and `q` are both of the same scaled type `t`,
    /// the “type relation” `make_fraction(t,t)=fraction` is valid;
    /// and it’s also possible to use the subroutine “backwards,” using
    /// the relation `make_fraction(t,fraction)=t` between scaled types.
    ///
    /// If the result would have magnitude `2^31` or more, `make_fraction`
    /// sets `arith_error:=true`. Most of METAFONT’s internal computations have
    /// been designed to avoid this sort of error.
    ///
    /// Notice that if 64-bit integer arithmetic were available,
    /// we could simply compute `*p+q)div (2*q)`.
    /// But when we are restricted to Pascal’s 32-bit arithmetic we
    /// must either resort to multiple-precision maneuvering
    /// or use a simple but slow iteration. The multiple-precision technique
    /// would be about three times faster than the code adopted here, but it
    /// would be comparatively long and tricky, involving about sixteen
    /// additional multiplications and divisions.
    ///
    /// This operation is part of METAFONT’s “inner loop”; indeed, it will
    /// consume nearly 10% of the running time (exclusive of input and output)
    /// if the code below is left unchanged. A machine-dependent recoding
    /// will therefore make METAFONT run faster. The present implementation
    /// is highly portable, but slow; it avoids multiplication and division
    /// except in the initial stage. System wizards should be careful to
    /// replace it with a routine that is guaranteed to produce identical
    /// results in all cases.
    ///
    /// As noted below, a few more routines should also be replaced by machine-dependent
    /// code, for efficiency. But when a procedure is not part of the “inner loop,”
    /// such changes aren’t advisable; simplicity and robustness are
    /// preferable to trickery, unless the cost is too high.
    ///
    /// §107
    ///
    /// [`fraction`]: crate::arith::Fraction
    pub fn make_fraction(&mut self, mut p: i32, mut q: i32) -> Fraction {
        let mut ret: Fraction = Fraction(0);
        let mut f: i32 = 0;
        let mut n: i32 = 0;
        let mut negative: bool = false;
        let mut be_careful: i32 = 0;
        if p >= 0 {
            negative = false;
        } else {
            p = -p;
            negative = true;
        };
        if q <= 0 {
            q = -q;
            negative = !negative;
        }
        n = p / q;
        p = p % q;
        if n >= 8 {
            self.arith_error = true;
            if negative {
                ret = Fraction(-2147483647);
            } else {
                ret = Fraction(2147483647);
            };
        } else {
            n = (n - 1) * 268435456;
            f = 1;
            loop {
                be_careful = p - q;
                p = be_careful + p;
                if p >= 0 {
                    f = f + f + 1;
                } else {
                    f += f;
                    p += q;
                };
                if f >= 268435456 {
                    break;
                }
            };
            be_careful = p - q;
            if be_careful + p >= 0 {
                f += 1;
            }
            if negative {
                ret = Fraction(-(f + n));
            } else {
                ret = Fraction(f + n);
            };
        };
        ret
    }

    /// The dual of [`make_fraction`] is `take_fraction`, which multiplies a
    /// given integer `q` by a fraction `f`. When the operands are positive, it
    /// computes `p=⌊qf/2^28+1/2⌋`, a symmetric function
    /// of `q` and `f`.
    ///
    /// This routine is even more “inner loopy” than [`make_fraction`];
    /// the present implementation consumes almost 20% of METAFONT’s computation
    /// time during typical jobs, so a machine-language or 64-bit
    /// substitute is advisable.
    ///
    /// §109
    ///
    /// [`make_fraction`]: crate::arith::Arithmetic::make_fraction
    pub fn take_fraction(&mut self, mut q: i32, mut f: Fraction) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        let mut negative: bool = false;
        let mut n: i32 = 0;
        let mut be_careful: i32 = 0;
        if f >= 0 {
            negative = false;
        } else {
            f = -f;
            negative = true;
        };
        if q < 0 {
            q = -q;
            negative = !negative;
        }
        if f < 268435456 {
            n = 0;
        } else {
            n = (f / 268435456).0;
            f = Fraction(f.0 % 268435456);
            if q <= 2147483647 / n {
                n *= q;
            } else {
                self.arith_error = true;
                n = 2147483647;
            };
        };
        f += 268435456;
        p = 134217728;
        if q < 1073741824 {
            loop {
                if odd(f.0) {
                    p = (p + q) / 2;
                } else {
                    p = p / 2;
                };
                f = f / 2;
                if f == 1 {
                    break;
                }
            };
        } else {
            loop {
                if odd(f.0) {
                    p += (q - p) / 2;
                } else {
                    p = p / 2;
                };
                f = f / 2;
                if f == 1 {
                    break;
                }
            };
        };
        be_careful = n - 2147483647;
        if be_careful + p > 0 {
            self.arith_error = true;
            n = 2147483647 - p;
        }
        if negative {
            ret = -(n + p);
        } else {
            ret = n + p;
        };
        ret
    }

    /// When we want to multiply something by a [`scaled`] quantity, we use a scheme
    /// analogous to [`take_fraction`] but with a different scaling.
    /// Given positive operands, `take_scaled`
    /// computes the quantity `p=⌊qf/2^16+1/2⌋`.
    ///
    /// Once again it is a good idea to use 64-bit arithmetic if
    /// possible; otherwise `take_scaled` will use more than 2% of the running time
    /// when the Computer Modern fonts are being generated.
    ///
    /// §112
    ///
    /// [`scaled`]: crate::arith::Scaled
    /// [`take_fraction`]: crate::arith::Arithmetic::take_fraction
    pub fn take_scaled(&mut self, mut q: i32, mut f: Scaled) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        let mut negative: bool = false;
        let mut n: i32 = 0;
        let mut be_careful: i32 = 0;
        if f >= 0 {
            negative = false;
        } else {
            f = -f;
            negative = true;
        };
        if q < 0 {
            q = -q;
            negative = !negative;
        }
        if f < 65536 {
            n = 0;
        } else {
            n = (f / 65536).0;
            f = Scaled(f.0 % 65536);
            if q <= 2147483647 / n {
                n *= q;
            } else {
                self.arith_error = true;
                n = 2147483647;
            };
        };
        f += 65536;
        p = 32768;
        if q < 1073741824 {
            loop {
                if odd(f.0) {
                    p = (p + q) / 2;
                } else {
                    p = p / 2;
                };
                f = f / 2;
                if f == 1 {
                    break;
                }
            };
        } else {
            loop {
                if odd(f.0) {
                    p += (q - p) / 2;
                } else {
                    p = p / 2;
                };
                f = f / 2;
                if f == 1 {
                    break;
                }
            };
        };
        be_careful = n - 2147483647;
        if be_careful + p > 0 {
            self.arith_error = true;
            n = 2147483647 - p;
        }
        if negative {
            ret = -(n + p);
        } else {
            ret = n + p;
        };
        ret
    }

    /// For completeness, there’s also `make_scaled`, which computes a
    /// quotient as a [`scaled`] number instead of as a [`fraction`].
    /// In other words, the result is `⌊2^16p/q+1/2⌋`, if the
    /// operands are positive.  (This procedure is not used especially often,
    /// so it is not part of METAFONT’s inner loop.)
    ///
    /// §114
    ///
    /// [`fraction`]: crate::arith::Fraction
    /// [`scaled`]: crate::arith::Scaled
    pub fn make_scaled(&mut self, mut p: i32, mut q: i32) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut f: i32 = 0;
        let mut n: i32 = 0;
        let mut negative: bool = false;
        let mut be_careful: i32 = 0;
        if p >= 0 {
            negative = false;
        } else {
            p = -p;
            negative = true;
        };
        if q <= 0 {
            q = -q;
            negative = !negative;
        }
        n = p / q;
        p = p % q;
        if n >= 32768 {
            self.arith_error = true;
            if negative {
                ret = Scaled(-2147483647);
            } else {
                ret = Scaled(2147483647);
            };
        } else {
            n = (n - 1) * 65536;
            f = 1;
            loop {
                be_careful = p - q;
                p = be_careful + p;
                if p >= 0 {
                    f = f + f + 1;
                } else {
                    f += f;
                    p += q;
                };
                if f >= 65536 {
                    break;
                }
            };
            be_careful = p - q;
            if be_careful + p >= 0 {
                f += 1;
            }
            if negative {
                ret = Scaled(-(f + n));
            } else {
                ret = Scaled(f + n);
            };
        };
        ret
    }

    /// Here is a typical example of how the routines above can be used.
    /// It computes the function
    ///
    /// ~~~text
    /// 1/(3τ)f(θ,φ)=
    /// (τ^(-1)(2+√2 (sin θ-1/16sin φ)
    ///  (sin φ-1/16sin θ)(cos θ-cos φ)))/(3 (1+1/2(√5-1)cos θ+1/2(3-√5 )cos φ)),
    /// ~~~
    ///
    /// where `τ` is a [`scaled`] “tension” parameter. This is METAFONT’s magic
    /// fudge factor for placing the first control point of a curve that starts
    /// at an angle `θ` and ends at an angle `φ` from the straight path.
    /// (Actually, if the stated quantity exceeds 4, METAFONT reduces it to 4.)
    ///
    /// The trigonometric quantity to be multiplied by `√2` is less than `√2`.
    /// (It’s a sum of eight terms whose absolute values can be bounded using
    /// relations such as `sin θcos θ≤1/2`.) Thus the numerator
    /// is positive; and since the tension `τ` is constrained to be at least
    /// `3/4`, the numerator is less than `16/3`. The denominator is
    /// nonnegative and at most 6.  Hence the fixed-point calculations below
    /// are guaranteed to stay within the bounds of a 32-bit computer word.
    ///
    /// The angles `θ` and `φ` are given implicitly in terms of [`fraction`]
    /// arguments `st`, `ct`, `sf`, and `cf`, representing `sin θ`, `cos θ`,
    /// `sin φ`, and `cos φ`, respectively.
    ///
    /// §116
    ///
    /// [`fraction`]: crate::arith::Fraction
    /// [`scaled`]: crate::arith::Scaled
    pub fn velocity(
        &mut self,
        mut st: Fraction,
        mut ct: Fraction,
        mut sf: Fraction,
        mut cf: Fraction,
        mut t: Scaled,
    ) -> Fraction {
        let mut ret: Fraction = Fraction(0);
        let mut acc: i32 = 0;
        let mut num: i32 = 0;
        let mut denom: i32 = 0;
        acc = self.take_fraction((st - sf / 16).0, sf - st / 16);
        acc = self.take_fraction(acc, ct - cf);
        num = 536870912 + self.take_fraction(acc, Fraction(379625062));
        denom = 805306368 + self.take_fraction(ct.0, Fraction(497706707))
            + self.take_fraction(cf.0, Fraction(307599661));
        if t != 65536 {
            num = self.make_scaled(num, t.0).0;
        }
        if num / 4 >= denom {
            ret = Fraction(1073741824);
        } else {
            ret = self.make_fraction(num, denom);
        };
        ret
    }
}

impl Printer {
    /// Converts a decimal fraction.
    ///
    /// The following function is used to create a scaled integer from a given decimal
    /// fraction `(.d_0d_1…d_(k-1))`, where `0<=k<=17`. The digit `d_i` is
    /// given in `dig[i]`, and the calculation produces a correctly rounded result.
    ///
    /// §102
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

/// The following somewhat different subroutine tests rigorously if `ab` is
/// greater than, equal to, or less than `cd`,
/// given integers `(a,b,c,d)`. In most cases a quick decision is reached.
/// The result is `+1`, 0, or `-1` in the three respective cases.
///
/// §117
pub fn ab_vs_cd(mut a: i32, mut b: i32, mut c: i32, mut d: i32) -> i32 {
    let mut ret: i32 = 0;
    let mut q: i32 = 0;
    let mut r: i32 = 0;
    if a < 0 {
        a = -a;
        b = -b;
    }
    if c < 0 {
        c = -c;
        d = -d;
    }
    if d <= 0 {
        if b >= 0 {
            if (a == 0 || b == 0) && (c == 0 || d == 0) {
                ret = 0;
                return ret;
            } else {
                ret = 1;
                return ret;
            };
        }
        if d == 0 {
            if a == 0 {
                ret = 0;
                return ret;
            } else {
                ret = -1;
                return ret;
            };
        }
        q = a;
        a = c;
        c = q;
        q = -b;
        b = -d;
        d = q;
    } else if b <= 0 {
        if b < 0 {
            if a > 0 {
                ret = -1;
                return ret;
            }
        }
        if c == 0 {
            ret = 0;
            return ret;
        } else {
            ret = -1;
            return ret;
        };
    }
    loop {
        q = a / d;
        r = c / b;
        if q != r {
            if q > r {
                ret = 1;
                return ret;
            } else {
                ret = -1;
                return ret;
            };
        }
        q = a % d;
        r = c % b;
        if r == 0 {
            if q == 0 {
                ret = 0;
                return ret;
            } else {
                ret = 1;
                return ret;
            };
        }
        if q == 0 {
            ret = -1;
            return ret;
        }
        a = b;
        b = q;
        c = d;
        d = r;
    };
    ret
}

/// `2^16⌊x/2^16⌋`.
///
/// We conclude this set of elementary routines with some simple rounding
/// and truncation operations that are coded in a machine-independent fashion.
/// The routines are slightly complicated because we want them to work
/// without overflow whenever `-2^31≤x<2^31`.
///
/// §119
pub fn floor_scaled(mut x: Scaled) -> Scaled {
    let mut ret: Scaled = Scaled(0);
    let mut be_careful: i32 = 0;
    if x >= 0 {
        ret = x - Scaled(x.0 % 65536);
    } else {
        be_careful = (x + 1).0;
        ret = x + Scaled(-be_careful % 65536) - 65535;
    };
    ret
}

/// `⌊x/2^16⌋`.
///
/// §119
pub fn floor_unscaled(mut x: Scaled) -> i32 {
    let mut ret: i32 = 0;
    let mut be_careful: i32 = 0;
    if x >= 0 {
        ret = (x / 65536).0;
    } else {
        be_careful = (x + 1).0;
        ret = -(1 + -be_careful / 65536);
    };
    ret
}

/// `⌊x/2^16+.5⌋`.
///
/// §119
pub fn round_unscaled(mut x: Scaled) -> i32 {
    let mut ret: i32 = 0;
    let mut be_careful: i32 = 0;
    if x >= 32768 {
        ret = (1 + (x - 32768) / 65536).0;
    } else if x >= -32768 {
        ret = 0;
    } else {
        be_careful = (x + 1).0;
        ret = -(1 + (-be_careful - 32768) / 65536);
    };
    ret
}

/// `⌊x/2^12+.5⌋`.
///
/// §119
pub fn round_fraction(mut x: Fraction) -> Scaled {
    let mut ret: Scaled = Scaled(0);
    let mut be_careful: i32 = 0;
    if x >= 2048 {
        ret = Scaled((1 + (x - 2048) / 4096).0);
    } else if x >= -2048 {
        ret = Scaled(0);
    } else {
        be_careful = (x + 1).0;
        ret = Scaled(-(1 + (-be_careful - 2048) / 4096));
    };
    ret
}

/// # Arithmetic with scaled numbers
///
/// See [`arith`](crate::arith).
impl Mf {
    /// Prints scaled real, rounded to five digits.
    ///
    /// Conversely, here is a procedure analogous to [`print_int`]. If the output
    /// of this procedure is subsequently read by METAFONT and converted by the
    /// [`round_decimals`] routine above, it turns out that the original value will
    /// be reproduced exactly. A decimal point is printed only if the value is
    /// not an integer. If there is more than one way to print the result with
    /// the optimum number of digits following the decimal point, the closest
    /// possible value is given.
    ///
    /// The invariant relation in the `repeat` loop is that a sequence of
    /// decimal digits yet to be printed will yield the original number if and only if
    /// they form a fraction `f` in the range `s-δ≤10·2^16f<s`.
    /// We can stop if and only if `f=0` satisfies this condition; the loop will
    /// terminate before `s` can possibly become zero.
    ///
    /// §103
    ///
    /// [`print_int`]: crate::Mf::print_int
    /// [`round_decimals`]: crate::print::Printer::round_decimals
    pub fn print_scaled(&mut self, mut s: Scaled) {
        let mut delta: Scaled = Scaled(0);
        if s < 0 {
            self.print_char(45);
            s = -s;
        }
        self.print_int((s / 65536).0);
        s = Scaled(10 * (s.0 % 65536) + 5);
        if s != 5 {
            delta = Scaled(10);
            self.print_char(46);
            loop {
                if delta > 65536 {
                    s = s + 32768 - delta / 2;
                }
                self.print_char((48 + s / 65536).0);
                s = Scaled(10 * (s.0 % 65536));
                delta *= 10;
                if s <= delta {
                    break;
                }
            };
        }
    }

    /// Prints ‘`(x,y)`’.
    ///
    /// We often want to print two scaled quantities in parentheses,
    /// separated by a comma.
    ///
    /// §104
    pub fn print_two(&mut self, mut x: Scaled, mut y: Scaled) {
        self.print_char(40);
        self.print_scaled(x);
        self.print_char(44);
        self.print_scaled(y);
        self.print_char(41);
    }

    /// At crucial points the program will say `check_arith`, to test if
    /// an arithmetic error has been detected.
    ///
    /// §99
    pub fn clear_arith(&mut self) -> Result<(), Exit> {
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.print_nl(261);
        self.print(301);
        self.errors.help_ptr = 4;
        self.errors.help_line[3] = 302;
        self.errors.help_line[2] = 303;
        self.errors.help_line[1] = 304;
        self.errors.help_line[0] = 305;
        self.error()?;
        self.arith.arith_error = false;
        Ok(())
    }
}
