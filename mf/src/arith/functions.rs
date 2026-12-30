//! Square roots, logarithms, sines and random numbers.
//!
//! Methods of [`Mf`]:
//!
//! - [`square_rt`](crate::Mf::square_rt): To get the square root of a `scaled` number `x`, we want to calculate `s=⌊2^8√x +1/2⌋`.
//! - [`pyth_sub`](crate::Mf::pyth_sub): Here is a similar algorithm for `√a^2-b^2`.
//! - [`m_log`](crate::Mf::m_log): Here is the routine that calculates `2^8` times the natural logarithm of a `scaled` quantity; it is an integer approximation to `2^24ln (x/2^16)`, when `x` is a given positive integer.
//! - [`m_exp`](crate::Mf::m_exp): Conversely, the exponential routine calculates `exp (x/2^8)`, when `x` is `scaled`.
//! - [`n_arg`](crate::Mf::n_arg): Given integers `x` and `y`, not both zero, the `n_arg` function returns the `angle` whose tangent points in the direction `(x,y)`.
//! - [`n_sin_cos`](crate::Mf::n_sin_cos): Computes a multiple of the sine and cosine.
//! - [`unif_rand`](crate::Mf::unif_rand): To produce a uniform random number in the range `0<=u<x` or `0>=u>x` or `0=u=x`, given a `scaled` value `x`, we proceed as shown here.
//! - [`norm_rand`](crate::Mf::norm_rand): Finally, a normal deviate with mean zero and unit standard deviation can readily be obtained with the ratio method (Algorithm 3.4.1R in *The Art of Computer Programming*).
//!
//! # Algebraic and transcendental functions
//!
//! Part 8 of the book, §120 to §152.
//!
//! ## §120
//!
//! METAFONT computes all of the necessary special functions from scratch, without
//! relying on `real` arithmetic or system subroutines for sines, cosines, etc.
//!
//! ## §125
//!
//! The key idea here is to reflect the vector `(a,b)` about the
//! line through `(a,b/2)`.
//!
//! ## §129
//!
//! The subroutines for logarithm and exponential involve two tables.
//! The first is simple: `two_to_the[k]` equals `2^k`. The second involves
//! a bit more calculation, which the author claims to have done correctly:
//! `spec_log[k]` is `2^27` times `ln (1/(1-2^(-k)))= 2^(-k)+1/22^(-2k)+1/32^(-3k)+⋯`, rounded to the
//! nearest integer.
//!
//! ## §136
//!
//! The idea here is that subtracting `spec_log[k]` from `z` corresponds
//! to multiplying `y` by `1-2^(-k)`.
//!
//! A subtle point (which had to be checked) was that if `x=127919879`, the
//! value of `y` will decrease so that `y+8` doesn’t overflow. In fact,
//! `z` will be 5 in this case, and `y` will decrease by 64 when `k=25`
//! and by 16 when `k=27`.
//!
//! ## §137
//!
//! The trigonometric subroutines use an auxiliary table such that
//! `spec_atan[k]` contains an approximation to the `angle` whose tangent
//! is `1/2^k`.
//!
//! ## §142
//!
//! At this point we have `x>=y>=0`, and `x>0`. The numbers are scaled up
//! or down until `2^28≤x<2^29`, so that accurate fixed-point calculations
//! will be made.
//!
//! ## §143
//!
//! During the calculations of this section, variables `x` and `y`
//! represent actual coordinates `(x,2^(-k)y)`. We will maintain the
//! condition `x>=y`, so that the tangent will be at most `2^(-k)`.
//! If `x<2y`, the tangent is greater than `2^(-k-1)`. The transformation
//! `(a,b)↦(a+btan φ,b-atan φ)` replaces `(a,b)` by
//! coordinates whose angle has decreased by `φ`; in the special case
//! `a=x`, `b=2^(-k)y`, and `tan φ=2^(-k-1)`, this operation reduces
//! to the particularly simple iteration shown here. \[Cf. John E. Meggitt,
//! *IBM Journal of Research and Development 6* (1962), 210–226.\]
//!
//! The initial value of `x` will be multiplied by at most
//! `(1+1/2)(1+1/8)(1+1/32)⋯≈1.7584`; hence
//! there is no chance of integer overflow.
//!
//! ## §144
//!
//! Conversely, the [`n_sin_cos`] routine takes an `angle` and produces the sine
//! and cosine of that angle. The results of this routine are
//! stored in global integer variables [`n_sin`] and [`n_cos`].
//!
//! ## §146
//!
//! In this case the octants are numbered sequentially.
//!
//! ## §147
//!
//! The main iteration of [`n_sin_cos`] is similar to that of [`n_arg`] but
//! applied in reverse. The values of `spec_atan[k]` decrease slowly enough
//! that this loop is guaranteed to terminate before the (nonexistent) value
//! `spec_atan[27]` would be required.
//!
//! ## §148
//!
//! And now let’s complete our collection of numeric utility routines
//! by considering random number generation.
//! METAFONT generates pseudo-random numbers with the additive scheme recommended
//! in Section 3.6 of *The Art of Computer Programming*; however, the
//! results are random fractions between 0 and `fraction_one-1`, inclusive.
//!
//! There’s an auxiliary array [`randoms`] that contains 55 pseudo-random
//! fractions. Using the recurrence `x_n=(x_(n-55)-x_(n-24)) mod 2^28`,
//! we generate batches of 55 new `x_n`’s at a time by calling [`new_randoms`].
//! The global variable [`j_random`] tells which element has most recently
//! been consumed.
//!
//! [`j_random`]: field@crate::arith::functions::Functions::j_random
//! [`n_arg`]: crate::Mf::n_arg
//! [`n_cos`]: field@crate::arith::functions::Functions::n_cos
//! [`n_sin`]: field@crate::arith::functions::Functions::n_sin
//! [`n_sin_cos`]: crate::Mf::n_sin_cos
//! [`new_randoms`]: crate::arith::functions::Functions::new_randoms
//! [`randoms`]: field@crate::arith::functions::Functions::randoms

use crate::Mf;
use crate::arith::{Arithmetic, Fraction, Scaled, ab_vs_cd};
use crate::errors::ERROR_STOP_MODE;
use crate::paths::RightType;
use pascal_rt::{boxed, odd};

/// §139
pub const EIGHTH_OCTANT: i32 = 3;

/// §139
pub const FIFTH_OCTANT: i32 = 4;

/// §139
pub const FIRST_OCTANT: i32 = 1;

/// §139
pub const FOURTH_OCTANT: i32 = 2;

/// §139
pub const NEGATE_X: RightType = RightType(1);

/// §139
pub const NEGATE_Y: RightType = RightType(2);

/// §139
pub const SECOND_OCTANT: i32 = 5;

/// §139
pub const SEVENTH_OCTANT: i32 = 7;

/// §139
pub const SIXTH_OCTANT: i32 = 8;

/// §139
pub const SWITCH_X_AND_Y: RightType = RightType(4);

/// §139
pub const THIRD_OCTANT: i32 = 6;

/// Square roots, logarithms, sines and random numbers.
pub struct Functions {
    /// Powers of two.
    ///
    /// §129
    pub two_to_the: Box<[i32]>,
    /// Special logarithms.
    ///
    /// §129
    pub spec_log: Box<[i32]>,
    /// `$\arctan2^{-k}$ times $2^{20}\cdot180/\pi$`.
    ///
    /// §137
    pub spec_atan: Box<[i32]>,
    /// Results computed by [`n_sin_cos`].
    ///
    /// §144
    ///
    /// [`n_sin_cos`]: crate::Mf::n_sin_cos
    pub n_sin: Fraction,
    /// Results computed by [`n_sin_cos`].
    ///
    /// §144
    ///
    /// [`n_sin_cos`]: crate::Mf::n_sin_cos
    pub n_cos: Fraction,
    /// The last 55 random values generated.
    ///
    /// §148
    pub randoms: Box<[Fraction]>,
    /// The number of unused [`randoms`].
    ///
    /// §148
    ///
    /// [`randoms`]: field@crate::arith::functions::Functions::randoms
    pub j_random: i32,
}

impl Default for Functions {
    fn default() -> Self {
        Functions {
            two_to_the: boxed(31),
            spec_log: boxed(28),
            spec_atan: boxed(26),
            n_sin: Fraction(0),
            n_cos: Fraction(0),
            randoms: boxed(55),
            j_random: 0,
        }
    }
}

impl Arithmetic {
    /// Pythagorean addition `√a^2+b^2` is implemented by an elegant
    /// iterative scheme due to Cleve Moler and Donald Morrison \[*IBM Journal
    /// of Research and Development 27* (1983), 577–581\]. It modifies `a` and `b`
    /// in such a way that their Pythagorean sum remains invariant, while the
    /// smaller argument decreases.
    ///
    /// §124
    pub fn pyth_add(&mut self, mut a: i32, mut b: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut r: Fraction = Fraction(0);
        let mut big: bool = false;
        a = (a).abs();
        b = (b).abs();
        if a < b {
            r = Fraction(b);
            b = a;
            a = r.0;
        }
        if b > 0 {
            if a < 536870912 {
                big = false;
            } else {
                a = a / 4;
                b = b / 4;
                big = true;
            };
            'l30: loop {
                r = self.make_fraction(b, a);
                r = Fraction(self.take_fraction(r.0, r));
                if r == 0 {
                    break 'l30;
                }
                r = self.make_fraction(r.0, (1073741824 + r).0);
                a = a + self.take_fraction(a + a, r);
                b = self.take_fraction(b, r);
            };
            if big {
                if a < 536870912 {
                    a = a + a + a + a;
                } else {
                    self.arith_error = true;
                    a = 2147483647;
                };
            }
        }
        ret = a;
        ret
    }
}

impl Functions {
    /// To consume a random fraction, the program below will say ‘`next_random`’
    /// and then it will fetch `randoms[j_random]`. The `next_random` macro
    /// actually accesses the numbers backwards; blocks of 55 `x`’s are
    /// essentially being “flipped.” But that doesn’t make them less random.
    ///
    /// §149
    pub fn new_randoms(&mut self) {
        let mut k: i32 = 0;
        let mut x: Fraction = Fraction(0);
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
    /// §150
    ///
    /// [`randoms`]: field@crate::arith::functions::Functions::randoms
    pub fn init_randoms(&mut self, mut seed: Scaled) {
        let mut j: Fraction = Fraction(0);
        let mut jj: Fraction = Fraction(0);
        let mut k: Fraction = Fraction(0);
        let mut i: i32 = 0;
        j = Fraction((seed).abs().0);
        while j >= 268435456 {
            j = j / 2;
        }
        k = Fraction(1);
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
}

/// # Square roots, logarithms, sines and random numbers
///
/// See [`arith::functions`](crate::arith::functions).
impl Mf {
    /// To get the square root of a [`scaled`] number `x`, we want to calculate
    /// `s=⌊2^8√x +1/2⌋`. If `x>0`, this is the unique
    /// integer such that `2^16x-s≤s^2<2^16x+s`. The following subroutine
    /// determines `s` by an iterative method that maintains the invariant
    /// relations `x=2^(46-2k)x_0 mod 2^30`, `0<y=⌊2^(16-2k)x_0⌋-s^2+s≤q=2s`, where `x_0` is the initial value of `x`. The value of `y`
    /// might, however, be zero at the start of the first iteration.
    ///
    /// §121
    ///
    /// [`scaled`]: crate::arith::Scaled
    pub fn square_rt(&mut self, mut x: Scaled) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut k: i32 = 0;
        let mut y: i32 = 0;
        let mut q: i32 = 0;
        if x <= 0 {
            if x < 0 {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(306);
                self.print_scaled(x);
                self.print(307);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = 308;
                self.errors.help_line[0] = 309;
                self.error();
            }
            ret = Scaled(0);
        } else {
            k = 23;
            q = 2;
            while x < 536870912 {
                k -= 1;
                x = x + x + x + x;
            }
            if x < 1073741824 {
                y = 0;
            } else {
                x -= 1073741824;
                y = 1;
            };
            loop {
                x += x;
                y += y;
                if x >= 1073741824 {
                    x -= 1073741824;
                    y += 1;
                }
                x += x;
                y = y + y - q;
                q += q;
                if x >= 1073741824 {
                    x -= 1073741824;
                    y += 1;
                }
                if y > q {
                    y -= q;
                    q += 2;
                } else if y <= 0 {
                    q -= 2;
                    y += q;
                }
                k -= 1;
                if k == 0 {
                    break;
                }
            };
            ret = Scaled(q / 2);
        };
        ret
    }

    /// Here is a similar algorithm for `√a^2-b^2`.
    /// It converges slowly when `b` is near `a`, but otherwise it works fine.
    ///
    /// §126
    pub fn pyth_sub(&mut self, mut a: i32, mut b: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut r: Fraction = Fraction(0);
        let mut big: bool = false;
        a = (a).abs();
        b = (b).abs();
        if a <= b {
            if a < b {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(310);
                self.print_scaled(Scaled(a));
                self.print(311);
                self.print_scaled(Scaled(b));
                self.print(307);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = 308;
                self.errors.help_line[0] = 309;
                self.error();
            }
            a = 0;
        } else {
            if a < 1073741824 {
                big = false;
            } else {
                a = a / 2;
                b = b / 2;
                big = true;
            };
            'l30: loop {
                r = self.arith.make_fraction(b, a);
                r = Fraction(self.arith.take_fraction(r.0, r));
                if r == 0 {
                    break 'l30;
                }
                r = self.arith.make_fraction(r.0, (1073741824 - r).0);
                a = a - self.arith.take_fraction(a + a, r);
                b = self.arith.take_fraction(b, r);
            };
            if big {
                a += a;
            }
        };
        ret = a;
        ret
    }

    /// Here is the routine that calculates `2^8` times the natural logarithm
    /// of a [`scaled`] quantity; it is an integer approximation to `2^24ln (x/2^16)`,
    /// when `x` is a given positive integer.
    ///
    /// The method is based on exercise 1.2.2–25 in *The Art of Computer
    /// Programming*: During the main iteration we have `1≤2^(-30)x<1/(1-2^(1-k))`,
    /// and the logarithm of `2^30x` remains to be added to an accumulator
    /// register called `y`. Three auxiliary bits of accuracy are retained in `y`
    /// during the calculation, and sixteen auxiliary bits to extend `y` are
    /// kept in `z` during the initial argument reduction. (We add
    /// `100·2^16=6553600` to `z` and subtract 100 from `y` so that `z` will
    /// not become negative; also, the actual amount subtracted from `y` is 96,
    /// not 100, because we want to add 4 for rounding before the final division by 8.)
    ///
    /// §132
    ///
    /// [`scaled`]: crate::arith::Scaled
    pub fn m_log(&mut self, mut x: Scaled) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut y: i32 = 0;
        let mut z: i32 = 0;
        let mut k: i32 = 0;
        if x <= 0 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(312);
            self.print_scaled(x);
            self.print(307);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = 313;
            self.errors.help_line[0] = 309;
            self.error();
            ret = Scaled(0);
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
                z = ((x - 1) / self.functions.two_to_the[k as usize] + 1).0;
                while x.0 < 1073741824 + z {
                    z = (z + 1) / 2;
                    k += 1;
                }
                y += self.functions.spec_log[(k - 1) as usize];
                x -= Scaled(z);
            }
            ret = Scaled(y / 8);
        };
        ret
    }

    /// Conversely, the exponential routine calculates `exp (x/2^8)`,
    /// when `x` is [`scaled`]. The result is an integer approximation to
    /// `2^16exp (x/2^24)`, when `x` is regarded as an integer.
    ///
    /// §135
    ///
    /// [`scaled`]: crate::arith::Scaled
    pub fn m_exp(&mut self, mut x: Scaled) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut k: i32 = 0;
        let mut y: i32 = 0;
        let mut z: i32 = 0;
        if x > 174436200 {
            self.arith.arith_error = true;
            ret = Scaled(2147483647);
        } else if x < -197694359 {
            ret = Scaled(0);
        } else {
            if x <= 0 {
                z = (-(8 * x)).0;
                y = 1048576;
            } else {
                if x <= 127919879 {
                    z = (1023359037 - 8 * x).0;
                } else {
                    z = (8 * (174436200 - x)).0;
                };
                y = 2147483647;
            };
            k = 1;
            while z > 0 {
                while z >= self.functions.spec_log[(k - 1) as usize] {
                    z -= self.functions.spec_log[(k - 1) as usize];
                    y = y - 1
                        - (y - self.functions.two_to_the[(k - 1) as usize])
                            / self.functions.two_to_the[k as usize];
                }
                k += 1;
            }
            if x <= 127919879 {
                ret = Scaled((y + 8) / 16);
            } else {
                ret = Scaled(y);
            };
        };
        ret
    }

    /// Given integers `x` and `y`, not both zero, the `n_arg` function
    /// returns the `angle` whose tangent points in the direction `(x,y)`.
    /// This subroutine first determines the correct octant, then solves the
    /// problem for `0<=y<=x`, then converts the result appropriately to
    /// return an answer in the range `-one_eighty_deg<=<=one_eighty_deg`.
    /// (The answer is `+one_eighty_deg` if `y=0` and `x<0`, but an answer of
    /// `-one_eighty_deg` is possible if, for example, `y=-1` and `x=-2^30`.)
    ///
    /// The octants are represented in a “Gray code,” since that turns out
    /// to be computationally simplest.
    ///
    /// §139
    pub fn n_arg(&mut self, mut x: i32, mut y: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut z: i32 = 0;
        let mut t: i32 = 0;
        let mut k: i32 = 0;
        let mut octant: RightType = RightType(0);
        if x >= 0 {
            octant = RightType(FIRST_OCTANT);
        } else {
            x = -x;
            octant = RightType(2);
        };
        if y < 0 {
            y = -y;
            octant = RightType(octant.0 + NEGATE_Y.0);
        }
        if x < y {
            t = y;
            y = x;
            x = t;
            octant = RightType(octant.0 + SWITCH_X_AND_Y.0);
        }
        if x == 0 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(314);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = 315;
            self.errors.help_line[0] = 309;
            self.error();
            ret = 0;
        } else {
            while x >= 536870912 {
                x = x / 2;
                y = y / 2;
            }
            z = 0;
            if y > 0 {
                while x < 268435456 {
                    x += x;
                    y += y;
                }
                k = 0;
                loop {
                    y += y;
                    k += 1;
                    if y > x {
                        z += self.functions.spec_atan[(k - 1) as usize];
                        t = x;
                        x += y / self.functions.two_to_the[(k + k) as usize];
                        y -= t;
                    }
                    if k == 15 {
                        break;
                    }
                };
                loop {
                    y += y;
                    k += 1;
                    if y > x {
                        z += self.functions.spec_atan[(k - 1) as usize];
                        y -= x;
                    }
                    if k == 26 {
                        break;
                    }
                };
            }
            match octant {
                RightType(FIRST_OCTANT) => {
                    ret = z;
                }
                RightType(SECOND_OCTANT) => {
                    ret = 94371840 - z;
                }
                RightType(THIRD_OCTANT) => {
                    ret = 94371840 + z;
                }
                RightType(FOURTH_OCTANT) => {
                    ret = 188743680 - z;
                }
                RightType(FIFTH_OCTANT) => {
                    ret = z - 188743680;
                }
                RightType(SIXTH_OCTANT) => {
                    ret = -z - 94371840;
                }
                RightType(SEVENTH_OCTANT) => {
                    ret = z - 94371840;
                }
                RightType(EIGHTH_OCTANT) => {
                    ret = -z;
                }
                _ => {}
            };
        };
        ret
    }

    /// Computes a multiple of the sine and cosine.
    ///
    /// Given an integer `z` that is `2^20` times an angle `θ` in degrees,
    /// the purpose of `n_sin_cos(z)` is to set
    /// `x=` and `y=` (approximately),
    /// for some rather large number `r`. The maximum of `x` and `y`
    /// will be between `2^28` and `2^30`, so that there will be hardly
    /// any loss of accuracy. Then `x` and `y` are divided by `r`.
    ///
    /// §145
    pub fn n_sin_cos(&mut self, mut z: i32) {
        let mut k: i32 = 0;
        let mut q: i32 = 0;
        let mut r: Fraction = Fraction(0);
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut t: i32 = 0;
        while z < 0 {
            z += 377487360;
        }
        z = z % 377487360;
        q = z / 47185920;
        z = z % 47185920;
        x = 268435456;
        y = x;
        if !odd(q) {
            z = 47185920 - z;
        }
        k = 1;
        while z > 0 {
            if z >= self.functions.spec_atan[(k - 1) as usize] {
                z -= self.functions.spec_atan[(k - 1) as usize];
                t = x;
                x = t + y / self.functions.two_to_the[k as usize];
                y -= t / self.functions.two_to_the[k as usize];
            }
            k += 1;
        }
        if y < 0 {
            y = 0;
        }
        match q {
            0 => {}
            1 => {
                t = x;
                x = y;
                y = t;
            }
            2 => {
                t = x;
                x = -y;
                y = t;
            }
            3 => {
                x = -x;
            }
            4 => {
                x = -x;
                y = -y;
            }
            5 => {
                t = x;
                x = -y;
                y = -t;
            }
            6 => {
                t = x;
                x = y;
                y = -t;
            }
            7 => {
                y = -y;
            }
            _ => {}
        };
        r = Fraction(self.arith.pyth_add(x, y));
        self.functions.n_cos = self.arith.make_fraction(x, r.0);
        self.functions.n_sin = self.arith.make_fraction(y, r.0);
    }

    /// To produce a uniform random number in the range `0<=u<x` or `0>=u>x`
    /// or `0=u=x`, given a [`scaled`] value `x`, we proceed as shown here.
    ///
    /// Note that the call of [`take_fraction`] will produce the values 0 and `x`
    /// with about half the probability that it will produce any other particular
    /// values between 0 and `x`, because it rounds its answers.
    ///
    /// §151
    ///
    /// [`scaled`]: crate::arith::Scaled
    /// [`take_fraction`]: crate::arith::Arithmetic::take_fraction
    pub fn unif_rand(&mut self, mut x: Scaled) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut y: Scaled = Scaled(0);
        if self.functions.j_random == 0 {
            self.functions.new_randoms();
        } else {
            self.functions.j_random -= 1;
        };
        y = Scaled(
            self
                .arith
                .take_fraction(
                    (x).abs().0,
                    self.functions.randoms[self.functions.j_random as usize],
                ),
        );
        if y == (x).abs() {
            ret = Scaled(0);
        } else if x > 0 {
            ret = y;
        } else {
            ret = -y;
        };
        ret
    }

    /// Finally, a normal deviate with mean zero and unit standard deviation
    /// can readily be obtained with the ratio method (Algorithm 3.4.1R in
    /// *The Art of Computer Programming*).
    ///
    /// §152
    pub fn norm_rand(&mut self) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut x: i32 = 0;
        let mut u: i32 = 0;
        let mut l: i32 = 0;
        loop {
            loop {
                if self.functions.j_random == 0 {
                    self.functions.new_randoms();
                } else {
                    self.functions.j_random -= 1;
                };
                x = self
                    .arith
                    .take_fraction(
                        112429,
                        self.functions.randoms[self.functions.j_random as usize]
                            - 134217728,
                    );
                if self.functions.j_random == 0 {
                    self.functions.new_randoms();
                } else {
                    self.functions.j_random -= 1;
                };
                u = self.functions.randoms[self.functions.j_random as usize].0;
                if (x).abs() < u {
                    break;
                }
            };
            x = self.arith.make_fraction(x, u).0;
            l = (139548960 - self.m_log(Scaled(u))).0;
            if ab_vs_cd(1024, l, x, x) >= 0 {
                break;
            }
        };
        ret = Scaled(x);
        ret
    }
}
