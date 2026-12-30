//! Random numbers.
//!
//! Methods of [`Tex`]:
//!
//! - [`m_log`](crate::Tex::m_log)
//! - [`norm_rand`](crate::Tex::norm_rand): Finally, a normal deviate with mean zero and unit standard deviation can readily be obtained with the ratio method (Algorithm 3.4.1R in *The Art of Computer Programming*).
//!
//! # Random numbers
//!
//! Part 7b of the book, §116 to §133.
//!
//! ## §116
//!
//! ~~~text
//! %
//! \font\tenlogo=logo10 % font used for the METAFONT logo
//! \def\MP{{\tenlogo META}\-{\tenlogo POST}}
//! %
//! This section is (almost) straight from \MP. I had to change
//! the types (use |integer| instead of |fraction|), but that should
//! not have any influence on the actual calculations (the original
//! comments refer to quantities like |fraction_four| ($2^{30}$), and
//! that is the same as the numeric representation of |maxdimen|).
//! ~~~
//!
//! I’ve copied the low-level variables and routines that are needed, but
//! only those (e.g. [`m_log`]), not the accompanying ones like `m_exp`. Most
//! of the following low-level numeric routines are only needed within the
//! calculation of [`norm_rand`]. I’ve been forced to rename [`make_fraction`]
//! to [`make_frac`] because TeX already has a routine by that name with
//! a wholly different function (it creates a [`fraction_noad`] for math
//! typesetting) – Taco.
//!
//! And now let’s complete our collection of numeric utility routines
//! by considering random number generation.
//! MetaPost generates pseudo-random numbers with the additive scheme recommended
//! in Section 3.6 of *The Art of Computer Programming*; however, the
//! results are random fractions between 0 and `fraction_one-1`, inclusive.
//!
//! There’s an auxiliary array [`randoms`] that contains 55 pseudo-random
//! fractions. Using the recurrence `x_n=(x_(n-55)-x_(n-31)) mod 2^28`,
//! we generate batches of 55 new `x_n`’s at a time by calling [`new_randoms`].
//! The global variable [`j_random`] tells which element has most recently
//! been consumed.
//!
//! ## §117
//!
//! A small bit of METAFONT is needed.
//!
//! ## §119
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
//! ## §122
//!
//! The invariant relations in this case are (i) `⌊(qf+p)/2^k⌋=⌊qf_0/2^28+1/2⌋`, where `k` is an integer and
//! `f_0` is the original value of `f`; (ii) `2^k≤f<2^(k+1)`.
//!
//! ## §123
//!
//! The subroutines for logarithm and exponential involve two tables.
//! The first is simple: `two_to_the[k]` equals `2^k`. The second involves
//! a bit more calculation, which the author claims to have done correctly:
//! `spec_log[k]` is `2^27` times `ln (1/(1-2^(-k)))= 2^(-k)+1/22^(-2k)+1/32^(-3k)+⋯`, rounded to the
//! nearest integer.
//!
//! [`fraction_noad`]: crate::math::FRACTION_NOAD
//! [`j_random`]: field@crate::arith::random::Random::j_random
//! [`m_log`]: crate::Tex::m_log
//! [`make_frac`]: crate::arith::Arithmetic::make_frac
//! [`make_fraction`]: crate::Tex::make_fraction
//! [`new_randoms`]: crate::arith::random::Random::new_randoms
//! [`norm_rand`]: crate::Tex::norm_rand
//! [`randoms`]: field@crate::arith::random::Random::randoms

use crate::Tex;
use crate::strings::StrNumber;
use crate::arith::{Arithmetic, Scaled};
use crate::errors::{ERROR_STOP_MODE, Exit};
use pascal_rt::{boxed, odd};

/// Random numbers.
pub struct Random {
    /// The last 55 random values generated.
    ///
    /// §116
    pub randoms: Box<[i32]>,
    /// The number of unused [`randoms`].
    ///
    /// §116
    ///
    /// [`randoms`]: field@crate::arith::random::Random::randoms
    pub j_random: i32,
    /// The default random seed.
    ///
    /// §116
    pub random_seed: Scaled,
    /// Powers of two.
    ///
    /// §123
    pub two_to_the: Box<[i32]>,
    /// Special logarithms.
    ///
    /// §123
    pub spec_log: Box<[i32]>,
}

impl Default for Random {
    fn default() -> Self {
        Random {
            randoms: boxed(55),
            j_random: 0,
            random_seed: Scaled(0),
            two_to_the: boxed(31),
            spec_log: boxed(28),
        }
    }
}

impl Arithmetic {
    /// The `make_frac` routine produces the `fraction` equivalent of
    /// `p/q`, given integers `p` and `q`; it computes the integer
    /// `f=⌊2^28p/q+1/2⌋`, when `p` and `q` are
    /// positive. If `p` and `q` are both of the same scaled type `t`,
    /// the “type relation” `make_frac(t,t)=fraction` is valid;
    /// and it’s also possible to use the subroutine “backwards,” using
    /// the relation `make_frac(t,fraction)=t` between scaled types.
    ///
    /// If the result would have magnitude `2^31` or more, `make_frac`
    /// sets `arith_error:=true`. Most of MetaPost’s internal computations have
    /// been designed to avoid this sort of error.
    ///
    /// If this subroutine were programmed in assembly language on a typical
    /// machine, we could simply compute `(*p)div q`, since a
    /// double-precision product can often be input to a fixed-point division
    /// instruction. But when we are restricted to Pascal arithmetic it
    /// is necessary either to resort to multiple-precision maneuvering
    /// or to use a simple but slow iteration. The multiple-precision technique
    /// would be about three times faster than the code adopted here, but it
    /// would be comparatively long and tricky, involving about sixteen
    /// additional multiplications and divisions.
    ///
    /// This operation is part of MetaPost’s “inner loop”; indeed, it will
    /// consume nearly 10% of the running time (exclusive of input and output)
    /// if the code below is left unchanged. A machine-dependent recoding
    /// will therefore make MetaPost run faster. The present implementation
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
    /// §118
    pub fn make_frac(&mut self, mut p: i32, mut q: i32) -> i32 {
        let mut ret: i32 = 0;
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
                ret = -2147483647;
            } else {
                ret = 2147483647;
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
                ret = -(f + n);
            } else {
                ret = f + n;
            };
        };
        ret
    }

    /// §120
    pub fn take_frac(&mut self, mut q: i32, mut f: i32) -> i32 {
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
            n = f / 268435456;
            f = f % 268435456;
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
                if odd(f) {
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
                if odd(f) {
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
}

impl Random {
    /// To consume a random integer, the program below will say ‘`next_random`’
    /// and then it will fetch `randoms[j_random]`.
    ///
    /// §130
    pub fn new_randoms(&mut self) {
        let mut k: i32 = 0;
        let mut x: i32 = 0;
        for i0 in 0..=23 {
            k = i0;
            x = self.randoms[k as usize] - self.randoms[(k + 31) as usize];
            if x < 0 {
                x += 268435456;
            }
            self.randoms[k as usize] = x;
        }
        for i1 in 24..=54 {
            k = i1;
            x = self.randoms[k as usize] - self.randoms[(k - 24) as usize];
            if x < 0 {
                x += 268435456;
            }
            self.randoms[k as usize] = x;
        }
        self.j_random = 54;
    }

    /// To initialize the [`randoms`] table, we call the following routine.
    ///
    /// §131
    ///
    /// [`randoms`]: field@crate::arith::random::Random::randoms
    pub fn init_randoms(&mut self, mut seed: i32) {
        let mut j: i32 = 0;
        let mut jj: i32 = 0;
        let mut k: i32 = 0;
        let mut i: i32 = 0;
        j = (seed).abs();
        while j >= 268435456 {
            j = j / 2;
        }
        k = 1;
        for i0 in 0..=54 {
            i = i0;
            jj = k;
            k = j - k;
            j = jj;
            if k < 0 {
                k += 268435456;
            }
            self.randoms[(i * 21 % 55) as usize] = j;
        }
        self.new_randoms();
        self.new_randoms();
        self.new_randoms();
    }

    /// To produce a uniform random number in the range `0<=u<x` or `0>=u>x`
    /// or `0=u=x`, given a [`scaled`] value `x`, we proceed as shown here.
    ///
    /// Note that the call of [`take_frac`] will produce the values 0 and `x`
    /// with about half the probability that it will produce any other particular
    /// values between 0 and `x`, because it rounds its answers.
    ///
    /// §132
    ///
    /// [`scaled`]: crate::arith::Scaled
    /// [`take_frac`]: crate::arith::Arithmetic::take_frac
    pub fn unif_rand(&mut self, mut x: i32, arith: &mut Arithmetic) -> i32 {
        let mut ret: i32 = 0;
        let mut y: i32 = 0;
        if self.j_random == 0 {
            self.new_randoms();
        } else {
            self.j_random -= 1;
        };
        y = arith.take_frac((x).abs(), self.randoms[self.j_random as usize]);
        if y == (x).abs() {
            ret = 0;
        } else if x > 0 {
            ret = y;
        } else {
            ret = -y;
        };
        ret
    }
}

/// The following somewhat different subroutine tests rigorously if `ab` is
/// greater than, equal to, or less than `cd`,
/// given integers `(a,b,c,d)`. In most cases a quick decision is reached.
/// The result is `+1`, 0, or `-1` in the three respective cases.
///
/// §128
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

/// # Random numbers
///
/// See [`arith::random`](crate::arith::random).
impl Tex {
    /// §125
    pub fn m_log(&mut self, mut x: i32) -> Result<i32, Exit> {
        let mut ret: i32 = 0;
        let mut y: i32 = 0;
        let mut z: i32 = 0;
        let mut k: i32 = 0;
        if x <= 0 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(302, &mut self.equivalents, &mut self.strings);
            self.equivalents
                .print_scaled(Scaled(x), &mut self.printer, &mut self.strings);
            self.printer.print(303, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = StrNumber(304);
            self.errors.help_line[0] = StrNumber(305);
            self.error()?;
            ret = 0;
        } else {
            y = 1302456860;
            z = 6581195;
            while x < 1073741824 {
                x += x;
                y -= 93032639;
                z -= 48782;
            }
            y += z / 65536;
            k = 2;
            while x > 1073741828 {
                z = (x - 1) / self.random.two_to_the[k as usize] + 1;
                while x < 1073741824 + z {
                    z = (z + 1) / 2;
                    k += 1;
                }
                y += self.random.spec_log[(k - 1) as usize];
                x -= z;
            }
            ret = y / 8;
        };
        Ok(ret)
    }

    /// Finally, a normal deviate with mean zero and unit standard deviation
    /// can readily be obtained with the ratio method (Algorithm 3.4.1R in
    /// *The Art of Computer Programming*).
    ///
    /// §133
    pub fn norm_rand(&mut self) -> Result<i32, Exit> {
        let mut ret: i32 = 0;
        let mut x: i32 = 0;
        let mut u: i32 = 0;
        let mut l: i32 = 0;
        loop {
            loop {
                if self.random.j_random == 0 {
                    self.random.new_randoms();
                } else {
                    self.random.j_random -= 1;
                };
                x = self
                    .arith
                    .take_frac(
                        112429,
                        self.random.randoms[self.random.j_random as usize] - 134217728,
                    );
                if self.random.j_random == 0 {
                    self.random.new_randoms();
                } else {
                    self.random.j_random -= 1;
                };
                u = self.random.randoms[self.random.j_random as usize];
                if (x).abs() < u {
                    break;
                }
            };
            x = self.arith.make_frac(x, u);
            l = 139548960 - self.m_log(u)?;
            if ab_vs_cd(1024, l, x, x) >= 0 {
                break;
            }
        };
        ret = x;
        Ok(ret)
    }
}
