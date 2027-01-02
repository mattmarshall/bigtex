//! Filling an envelope.
//!
//! Methods of [`Mf`]:
//!
//! - [`split_for_offset`](crate::Mf::split_for_offset): The splitting process uses a subroutine like `split_cubic`, but (for “bulletproof” operation) we check to make sure that the resulting (skewed) coordinates satisfy `Δx≥0` and `Δy≥0` after splitting; `make_spec` has made sure that these relations hold before splitting. (This precaution is surely unnecessary, now that `make_spec` is so much more careful than it used to be.
//! - [`fin_offset_prep`](crate::Mf::fin_offset_prep): Let us first solve a special case of the problem.
//! - [`offset_prep`](crate::Mf::offset_prep): Given a pointer `c` to a nonempty list of cubics, and a pointer `h` to the header information of a pen polygon segment, the `offset_prep` routine changes the list into cubics that are associated with particular pen offsets.
//! - [`skew_line_edges`](crate::Mf::skew_line_edges): A slight variation of the `line_edges` procedure comes in handy when we must draw the retrograde lines for nonstandard entry and exit conditions.
//! - [`dual_moves`](crate::Mf::dual_moves): We’ve done it all in the odd-octant case; the only thing remaining is to repeat the same ideas, upside down and/or backwards.
//! - [`fill_envelope`](crate::Mf::fill_envelope): OK, it’s time now for the biggie.
//!
//! # Filling an envelope
//!
//! Part 24 of the book, §490 to §523.
//!
//! ## §490
//!
//! We are about to reach the culmination of METAFONT’s digital plotting routines:
//! Almost all of the previous algorithms will be brought to bear on METAFONT’s
//! most difficult task, which is to fill the envelope of a given cyclic path
//! with respect to a given pen polygon.
//!
//! But we still must complete some of the preparatory work before taking such
//! a big plunge.
//!
//! ## §494
//!
//! If the pen polygon has `n` offsets, and if `w_k=(u_k,v_k)` is the `k`th
//! of these, the `k`th pen slope is defined by the formula
//!
//! ~~~text
//! s_k=(v_(k+1)-v_k)/(u_(k+1)-u_k),    for 0<k<n.
//! ~~~
//!
//! In odd-numbered octants, the numerator and denominator of this fraction
//! will be nonnegative; in even-numbered octants they will both be nonpositive.
//! Furthermore we always have `0=s_0≤s_1≤⋯≤s_n=∞`. The goal of
//! [`offset_prep`] is to find an offset index `k` to associate with
//! each cubic, such that the slope `s(t)` of the cubic satisfies
//!
//! ~~~text
//! s_{k-1}\le s(t)\le s_k\qquad\hbox{for $0\le t\le 1$.}\eqno(*)
//! ~~~
//!
//! We may have to split a cubic into as many as `2n-1` pieces before each
//! piece corresponds to a unique offset.
//!
//! ## §495
//!
//! The slope of a cubic `B(z_0,z_1,z_2,z_3;t)=(x(t),y(t))` can be
//! calculated from the quadratic polynomials
//! `1/3x'(t)=B(x_1-x_0,x_2-x_1,x_3-x_2;t)` and
//! `1/3y'(t)=B(y_1-y_0,y_2-y_1,y_3-y_2;t)`.
//! Since we may be calculating slopes from several cubics
//! split from the current one, it is desirable to do these calculations
//! without losing too much precision. “Scaled up” values of the
//! derivatives, which will be less tainted by accumulated errors than
//! derivatives found from the cubics themselves, are maintained in
//! local variables `x0`, `x1`, and `x2`, representing `X_0=2^l(x_1-x_0)`,
//! `X_1=2^l(x_2-x_1)`, and `X_2=2^l(x_3-x_2)`; similarly `y0`, `y1`, and `y2`
//! represent `Y_0=2^l(y_1-y_0)`, `Y_1=2^l(y_2-y_1)`, and `Y_2=2^l(y_3-y_2)`.
//! To test whether the slope of the cubic is `≥s` or `≤s`, we will test
//! the sign of the quadratic `1/32^l(y'(t)-sx'(t))` if `s≤1`,
//! or `1/32^l(y'(t)/s-x'(t))` if `s>1`.
//!
//! ## §499
//!
//! The curve has crossed `s_k` or `s_(k-1)`; its initial segment satisfies
//! `(*)`, and it might cross again and return towards `s_(k-1)` or `s_k`,
//! respectively, yielding another solution of `(*)`.
//!
//! ## §500
//!
//! Now we must consider the general problem of [`offset_prep`], when
//! nothing is known about a given cubic. We start by finding its
//! slope `s(0)` in the vicinity of `t=0`.
//!
//! If `z'(t)=0`, the given cubic is numerically unstable, since the
//! slope direction is probably being influenced primarily by rounding
//! errors. A user who specifies such cuspy curves should expect to generate
//! rather wild results. The present code tries its best to believe the
//! existing data, as if no rounding errors were present.
//!
//! ## §502
//!
//! The next step is to bracket the initial slope between consecutive
//! slopes of the pen polygon. The most important invariant relation in the
//! following loop is that `dy/dx>=`.
//!
//! ## §503
//!
//! Finally we want to reduce the general problem to situations that
//! [`fin_offset_prep`] can handle. If `k=1`, we already are in the desired
//! situation. Otherwise we can split the cubic into at most three parts
//! with respect to `s_(k-1)`, and apply [`fin_offset_prep`] to each part.
//!
//! ## §507
//!
//! In even-numbered octants we have reflected the coordinates an odd number
//! of times, hence clockwise and counterclockwise are reversed; this means that
//! the envelope is being formed in a “dual” manner. For the time being, let’s
//! concentrate on odd-numbered octants, since they’re easier to understand.
//! After we have coded the program for odd-numbered octants, the changes needed
//! to dualize it will not be so mysterious.
//!
//! It is convenient to assume that we enter an odd-numbered octant with
//! an [`axis`] transition (where the skewed slope is zero) and leave at a
//! [`diagonal`] one (where the skewed slope is infinite). Then all of the
//! offset points `z(t)+w(t)` will lie in a rectangle whose lower left and
//! upper right corners are the initial and final offset points. If this
//! assumption doesn’t hold we can implicitly change the curve so that it does.
//! For example, if the entering transition is diagonal, we can draw a
//! straight line from `z_0+w_(n+1)` to `z_0+w_0` and continue as if the
//! curve were moving rightward. The effect of this on the envelope is simply
//! to “doubly color” the region enveloped by a section of the pen that
//! goes from `w_0` to `w_1` to `⋯` to `w_(n+1)` to `w_0`. The additional
//! straight line at the beginning (and a similar one at the end, where it
//! may be necessary to go from `z_1+w_(n+1)` to `z_1+w_0`) can be drawn by
//! the [`line_edges`] routine; we are thereby saved from the embarrassment that
//! these lines travel backwards from the current octant direction.
//!
//! Once we have established the assumption that the curve goes from
//! `z_0+w_0` to `z_1+w_(n+1)`, any further retrograde moves that might
//! occur within the octant can be essentially ignored; we merely need to
//! keep track of the rightmost edge in each row, in order to compute
//! the envelope.
//!
//! Envelope moves consist of offset cubics intermixed with straight line
//! segments. We record them in a separate [`env_move`] array, which is
//! something like `move` but it keeps track of the rightmost position of the
//! envelope in each row.
//!
//! ## §511
//!
//! The envelope calculations require more local variables than we needed
//! in the simpler case of [`fill_spec`]. At critical points in the computation,
//! `w` will point to offset `w_k`; `m` and `n` will record the current
//! lattice positions.  The values of [`move_ptr`] after the initial and before
//! the final offset adjustments are stored in `smooth_bot` and `smooth_top`,
//! respectively.
//!
//! ## §514
//!
//! At this point `n` holds the value of [`move_ptr`] that was current
//! when [`make_moves`] began to record its moves.
//!
//! ## §515
//!
//! Retrograde lines (when `k` decreases) do not need to be recorded in
//! [`env_move`] because their edges are not the furthest right in any row.
//!
//! ## §516
//!
//! In this step we have `xp>=xx` and `yp>=yy`.
//!
//! ## §519
//!
//! In the dual case the normal situation is to arrive with a [`diagonal`]
//! transition and to leave at the [`axis`]. The leftmost edge in each row
//! is relevant instead of the rightmost one.
//!
//! ## §521
//!
//! Dual retrograde lines occur when `k` increases; the edges of such lines
//! are not the furthest left in any row.
//!
//! ## §522
//!
//! Again, `xp>=xx` and `yp>=yy`; but this time we are interested in the *smallest* `m` that belongs to a given [`move_ptr`] position, instead of
//! the largest `m`.
//!
//! ## §523
//!
//! Since [`env_move`] contains minimum values instead of maximum values, the
//! finishing-up process is slightly different in the dual case.
//!
//! [`axis`]: crate::paths::octants::AXIS
//! [`diagonal`]: crate::paths::octants::DIAGONAL
//! [`env_move`]: field@crate::pens::envelope::Envelope::env_move
//! [`fill_spec`]: crate::Mf::fill_spec
//! [`fin_offset_prep`]: crate::Mf::fin_offset_prep
//! [`line_edges`]: crate::Mf::line_edges
//! [`make_moves`]: crate::paths::moves::Moves::make_moves
//! [`move_ptr`]: field@crate::paths::moves::Moves::move_ptr
//! [`offset_prep`]: crate::Mf::offset_prep

use crate::Mf;
use crate::config::MOVE_SIZE;
use crate::arith::{Fraction, Scaled, ab_vs_cd, floor_scaled, floor_unscaled};
use crate::errors::Exit;
use crate::memory::Pointer;
use crate::paths::{ENDPOINT, RightType};
use crate::paths::octants::{AXIS, DIAGONAL, crossing_point};
use pascal_rt::{boxed, odd};

/// Filling an envelope.
pub struct Envelope {
    /// §507
    pub env_move: Box<[i32]>,
}

impl Default for Envelope {
    fn default() -> Self {
        Envelope { env_move: boxed(5001) }
    }
}

/// # Filling an envelope
///
/// See [`pens::envelope`](crate::pens::envelope).
impl Mf {
    /// The splitting process uses a subroutine like [`split_cubic`], but
    /// (for “bulletproof” operation) we check to make sure that the
    /// resulting (skewed) coordinates satisfy `Δx≥0` and `Δy≥0`
    /// after splitting; [`make_spec`] has made sure that these relations hold
    /// before splitting. (This precaution is surely unnecessary, now that
    /// [`make_spec`] is so much more careful than it used to be. But who
    /// wants to take a chance? Maybe the hardware will fail or something.)
    ///
    /// §493
    ///
    /// [`make_spec`]: crate::Mf::make_spec
    /// [`split_cubic`]: crate::Mf::split_cubic
    pub fn split_for_offset(
        &mut self,
        mut p: Pointer,
        mut t: Fraction,
    ) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        q = self.memory.link(p);
        self.split_cubic(p, t, self.memory.x_coord(q), self.memory.y_coord(q))?;
        r = self.memory.link(p);
        if self.memory.y_coord(r) < self.memory.y_coord(p) {
            self.memory.set_y_coord(r, self.memory.y_coord(p));
        } else if self.memory.y_coord(r) > self.memory.y_coord(q) {
            self.memory.set_y_coord(r, self.memory.y_coord(q));
        }
        if self.memory.x_coord(r) < self.memory.x_coord(p) {
            self.memory.set_x_coord(r, self.memory.x_coord(p));
        } else if self.memory.x_coord(r) > self.memory.x_coord(q) {
            self.memory.set_x_coord(r, self.memory.x_coord(q));
        }
        Ok(())
    }

    /// Let us first solve a special case of the problem: Suppose we
    /// know an index `k` such that either (i) `s(t)≥s_(k-1)` for all `t`
    /// and `s(0)<s_k`, or (ii) `s(t)≤s_k` for all `t` and `s(0)>s_(k-1)`.
    /// Then, in a sense, we’re halfway done, since one of the two inequalities
    /// in `(*)` is satisfied, and the other couldn’t be satisfied for
    /// any other value of `k`.
    ///
    /// The `fin_offset_prep` subroutine solves the stated subproblem.
    /// It has a boolean parameter called `rising` that is `true` in
    /// case (i), `false` in case (ii). When `rising=false`, parameters
    /// `x0` through `y2` represent the negative of the derivative of
    /// the cubic following `p`; otherwise they represent the actual derivative.
    /// The `w` parameter should point to offset `w_k`.
    ///
    /// §497
    pub fn fin_offset_prep(
        &mut self,
        mut p: Pointer,
        mut k: i32,
        mut w: Pointer,
        mut x0: i32,
        mut x1: i32,
        mut x2: i32,
        mut y0: i32,
        mut y1: i32,
        mut y2: i32,
        mut rising: bool,
        mut n: i32,
    ) -> Result<(), Exit> {
        let mut ww: Pointer = Pointer(0);
        let mut du: Scaled = Scaled(0);
        let mut dv: Scaled = Scaled(0);
        let mut t0: i32 = 0;
        let mut t1: i32 = 0;
        let mut t2: i32 = 0;
        let mut t: Fraction = Fraction(0);
        let mut s: Fraction = Fraction(0);
        let mut v: i32 = 0;
        loop {
            self.memory.set_right_type(p, RightType(k));
            if rising {
                if k == n {
                    return Ok(());
                } else {
                    ww = self.memory.link(w);
                };
            } else if k == 1 {
                return Ok(());
            } else {
                ww = self.memory.info(w);
            };
            du = self.memory.x_coord(ww) - self.memory.x_coord(w);
            dv = self.memory.y_coord(ww) - self.memory.y_coord(w);
            if (du).abs() >= (dv).abs() {
                s = self.arith.make_fraction(dv.0, du.0);
                t0 = self.arith.take_fraction(x0, s) - y0;
                t1 = self.arith.take_fraction(x1, s) - y1;
                t2 = self.arith.take_fraction(x2, s) - y2;
            } else {
                s = self.arith.make_fraction(du.0, dv.0);
                t0 = x0 - self.arith.take_fraction(y0, s);
                t1 = x1 - self.arith.take_fraction(y1, s);
                t2 = x2 - self.arith.take_fraction(y2, s);
            };
            t = crossing_point(t0, t1, t2);
            if t >= 268435456 {
                return Ok(());
            }
            self.split_for_offset(p, t)?;
            self.memory.set_right_type(p, RightType(k));
            p = self.memory.link(p);
            v = x0 - self.arith.take_fraction(x0 - x1, t);
            x1 = x1 - self.arith.take_fraction(x1 - x2, t);
            x0 = v - self.arith.take_fraction(v - x1, t);
            v = y0 - self.arith.take_fraction(y0 - y1, t);
            y1 = y1 - self.arith.take_fraction(y1 - y2, t);
            y0 = v - self.arith.take_fraction(v - y1, t);
            t1 = t1 - self.arith.take_fraction(t1 - t2, t);
            if t1 > 0 {
                t1 = 0;
            }
            t = crossing_point(0, -t1, -t2);
            if t < 268435456 {
                self.split_for_offset(p, t)?;
                self.memory.set_right_type(self.memory.link(p), RightType(k));
                v = x1 - self.arith.take_fraction(x1 - x2, t);
                x1 = x0 - self.arith.take_fraction(x0 - x1, t);
                x2 = x1 - self.arith.take_fraction(x1 - v, t);
                v = y1 - self.arith.take_fraction(y1 - y2, t);
                y1 = y0 - self.arith.take_fraction(y0 - y1, t);
                y2 = y1 - self.arith.take_fraction(y1 - v, t);
            }
            if rising {
                k += 1;
            } else {
                k -= 1;
            };
            w = ww;
        };
    }

    /// Given a pointer `c` to a nonempty list of cubics,
    /// and a pointer `h` to the header information of a pen polygon segment,
    /// the `offset_prep` routine changes the list into cubics that are
    /// associated with particular pen offsets. Namely, the cubic between `p`
    /// and `q` should be associated with the `k`th offset when `right_type(p)=k`.
    ///
    /// List `c` is actually part of a cycle spec, so it terminates at the
    /// first node whose [`right_type`] is [`endpoint`]. The cubics all have
    /// monotone-nondecreasing `x(t)` and `y(t)`.
    ///
    /// §491
    ///
    /// [`endpoint`]: crate::paths::ENDPOINT
    /// [`right_type`]: crate::memory::Memory::right_type
    pub fn offset_prep(&mut self, mut c: Pointer, mut h: Pointer) -> Result<(), Exit> {
        let mut n: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut lh: Pointer = Pointer(0);
        let mut ww: Pointer = Pointer(0);
        let mut k: i32 = 0;
        let mut w: Pointer = Pointer(0);
        let mut x0: i32 = 0;
        let mut x1: i32 = 0;
        let mut x2: i32 = 0;
        let mut y0: i32 = 0;
        let mut y1: i32 = 0;
        let mut y2: i32 = 0;
        let mut t0: i32 = 0;
        let mut t1: i32 = 0;
        let mut t2: i32 = 0;
        let mut du: i32 = 0;
        let mut dv: i32 = 0;
        let mut dx: i32 = 0;
        let mut dy: i32 = 0;
        let mut max_coef: i32 = 0;
        let mut x0a: i32 = 0;
        let mut x1a: i32 = 0;
        let mut x2a: i32 = 0;
        let mut y0a: i32 = 0;
        let mut y1a: i32 = 0;
        let mut y2a: i32 = 0;
        let mut t: Fraction = Fraction(0);
        let mut s: Fraction = Fraction(0);
        p = c;
        n = self.memory.info(h).0;
        lh = self.memory.link(h);
        while self.memory.right_type(p) != ENDPOINT {
            q = self.memory.link(p);
            if n <= 1 {
                self.memory.set_right_type(p, RightType(1));
            } else {
                'l45: {
                    x0 = (self.memory.right_x(p) - self.memory.x_coord(p)).0;
                    x2 = (self.memory.x_coord(q) - self.memory.left_x(q)).0;
                    x1 = (self.memory.left_x(q) - self.memory.right_x(p)).0;
                    y0 = (self.memory.right_y(p) - self.memory.y_coord(p)).0;
                    y2 = (self.memory.y_coord(q) - self.memory.left_y(q)).0;
                    y1 = (self.memory.left_y(q) - self.memory.right_y(p)).0;
                    max_coef = (x0).abs();
                    if (x1).abs() > max_coef {
                        max_coef = (x1).abs();
                    }
                    if (x2).abs() > max_coef {
                        max_coef = (x2).abs();
                    }
                    if (y0).abs() > max_coef {
                        max_coef = (y0).abs();
                    }
                    if (y1).abs() > max_coef {
                        max_coef = (y1).abs();
                    }
                    if (y2).abs() > max_coef {
                        max_coef = (y2).abs();
                    }
                    if max_coef == 0 {
                        break 'l45;
                    }
                    while max_coef < 134217728 {
                        max_coef += max_coef;
                        x0 += x0;
                        x1 += x1;
                        x2 += x2;
                        y0 += y0;
                        y1 += y1;
                        y2 += y2;
                    }
                    dx = x0;
                    dy = y0;
                    if dx == 0 {
                        if dy == 0 {
                            dx = x1;
                            dy = y1;
                            if dx == 0 {
                                if dy == 0 {
                                    dx = x2;
                                    dy = y2;
                                }
                            }
                        }
                    }
                    if dx == 0 {
                        self.fin_offset_prep(
                            p,
                            n,
                            self.memory.info(self.memory.info(lh)),
                            -x0,
                            -x1,
                            -x2,
                            -y0,
                            -y1,
                            -y2,
                            false,
                            n,
                        )?;
                    } else {
                        k = 1;
                        w = self.memory.link(lh);
                        'l30: loop {
                            if k == n {
                                break 'l30;
                            }
                            ww = self.memory.link(w);
                            if ab_vs_cd(
                                dy,
                                (self.memory.x_coord(ww) - self.memory.x_coord(w)).abs().0,
                                dx,
                                (self.memory.y_coord(ww) - self.memory.y_coord(w)).abs().0,
                            ) >= 0
                            {
                                k += 1;
                                w = ww;
                            } else {
                                break 'l30;
                            };
                        };
                        if k == 1 {
                            t = Fraction(268435457);
                        } else {
                            ww = self.memory.info(w);
                            du = (self.memory.x_coord(ww) - self.memory.x_coord(w)).0;
                            dv = (self.memory.y_coord(ww) - self.memory.y_coord(w)).0;
                            if (du).abs() >= (dv).abs() {
                                s = self.arith.make_fraction(dv, du);
                                t0 = self.arith.take_fraction(x0, s) - y0;
                                t1 = self.arith.take_fraction(x1, s) - y1;
                                t2 = self.arith.take_fraction(x2, s) - y2;
                            } else {
                                s = self.arith.make_fraction(du, dv);
                                t0 = x0 - self.arith.take_fraction(y0, s);
                                t1 = x1 - self.arith.take_fraction(y1, s);
                                t2 = x2 - self.arith.take_fraction(y2, s);
                            };
                            t = crossing_point(-t0, -t1, -t2);
                        };
                        if t >= 268435456 {
                            self.fin_offset_prep(
                                p,
                                k,
                                w,
                                x0,
                                x1,
                                x2,
                                y0,
                                y1,
                                y2,
                                true,
                                n,
                            )?;
                        } else {
                            self.split_for_offset(p, t)?;
                            r = self.memory.link(p);
                            x1a = x0 - self.arith.take_fraction(x0 - x1, t);
                            x1 = x1 - self.arith.take_fraction(x1 - x2, t);
                            x2a = x1a - self.arith.take_fraction(x1a - x1, t);
                            y1a = y0 - self.arith.take_fraction(y0 - y1, t);
                            y1 = y1 - self.arith.take_fraction(y1 - y2, t);
                            y2a = y1a - self.arith.take_fraction(y1a - y1, t);
                            self.fin_offset_prep(
                                p,
                                k,
                                w,
                                x0,
                                x1a,
                                x2a,
                                y0,
                                y1a,
                                y2a,
                                true,
                                n,
                            )?;
                            x0 = x2a;
                            y0 = y2a;
                            t1 = t1 - self.arith.take_fraction(t1 - t2, t);
                            if t1 < 0 {
                                t1 = 0;
                            }
                            t = crossing_point(0, t1, t2);
                            if t < 268435456 {
                                self.split_for_offset(r, t)?;
                                x1a = x1 - self.arith.take_fraction(x1 - x2, t);
                                x1 = x0 - self.arith.take_fraction(x0 - x1, t);
                                x0a = x1 - self.arith.take_fraction(x1 - x1a, t);
                                y1a = y1 - self.arith.take_fraction(y1 - y2, t);
                                y1 = y0 - self.arith.take_fraction(y0 - y1, t);
                                y0a = y1 - self.arith.take_fraction(y1 - y1a, t);
                                self.fin_offset_prep(
                                    self.memory.link(r),
                                    k,
                                    w,
                                    x0a,
                                    x1a,
                                    x2,
                                    y0a,
                                    y1a,
                                    y2,
                                    true,
                                    n,
                                )?;
                                x2 = x0a;
                                y2 = y0a;
                            }
                            self.fin_offset_prep(
                                r,
                                k - 1,
                                ww,
                                -x0,
                                -x1,
                                -x2,
                                -y0,
                                -y1,
                                -y2,
                                false,
                                n,
                            )?;
                        };
                    };
                };
            };
            loop {
                r = self.memory.link(p);
                if self.memory.x_coord(p) == self.memory.right_x(p) {
                    if self.memory.y_coord(p) == self.memory.right_y(p) {
                        if self.memory.x_coord(p) == self.memory.left_x(r) {
                            if self.memory.y_coord(p) == self.memory.left_y(r) {
                                if self.memory.x_coord(p) == self.memory.x_coord(r) {
                                    if self.memory.y_coord(p) == self.memory.y_coord(r) {
                                        self.memory.remove_cubic(p);
                                        if r == q {
                                            q = p;
                                        }
                                        r = p;
                                    }
                                }
                            }
                        }
                    }
                }
                p = r;
                if p == q {
                    break;
                }
            };
        }
        Ok(())
    }

    /// A slight variation of the [`line_edges`] procedure comes in handy
    /// when we must draw the retrograde lines for nonstandard entry and exit
    /// conditions.
    ///
    /// §510
    ///
    /// [`line_edges`]: crate::Mf::line_edges
    pub fn skew_line_edges(
        &mut self,
        mut p: Pointer,
        mut w: Pointer,
        mut ww: Pointer,
    ) -> Result<(), Exit> {
        let mut x0: Scaled = Scaled(0);
        let mut y0: Scaled = Scaled(0);
        let mut x1: Scaled = Scaled(0);
        let mut y1: Scaled = Scaled(0);
        if self.memory.x_coord(w) != self.memory.x_coord(ww)
            || self.memory.y_coord(w) != self.memory.y_coord(ww)
        {
            x0 = self.memory.x_coord(p) + self.memory.x_coord(w);
            y0 = self.memory.y_coord(p) + self.memory.y_coord(w);
            x1 = self.memory.x_coord(p) + self.memory.x_coord(ww);
            y1 = self.memory.y_coord(p) + self.memory.y_coord(ww);
            self.octants.unskew(x0, y0, self.edges.octant);
            x0 = self.octants.cur_x;
            y0 = self.octants.cur_y;
            self.octants.unskew(x1, y1, self.edges.octant);
            self.line_edges(x0, y0, self.octants.cur_x, self.octants.cur_y)?;
        }
        Ok(())
    }

    /// We’ve done it all in the odd-octant case; the only thing remaining
    /// is to repeat the same ideas, upside down and/or backwards.
    ///
    /// The following code has been split off as a subprocedure of [`fill_envelope`],
    /// because some Pascal compilers cannot handle procedures as large as
    /// [`fill_envelope`] would otherwise be.
    ///
    /// §518
    ///
    /// [`fill_envelope`]: crate::Mf::fill_envelope
    pub fn dual_moves(
        &mut self,
        mut h: Pointer,
        mut p: Pointer,
        mut q: Pointer,
    ) -> Result<(), Exit> {
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        let mut mm0: i32 = 0;
        let mut mm1: i32 = 0;
        let mut k: i32 = 0;
        let mut w: Pointer = Pointer(0);
        let mut ww: Pointer = Pointer(0);
        let mut smooth_bot: i32 = 0;
        let mut smooth_top: i32 = 0;
        let mut xx: Scaled = Scaled(0);
        let mut yy: Scaled = Scaled(0);
        let mut xp: Scaled = Scaled(0);
        let mut yp: Scaled = Scaled(0);
        let mut delx: Scaled = Scaled(0);
        let mut dely: Scaled = Scaled(0);
        let mut tx: Scaled = Scaled(0);
        let mut ty: Scaled = Scaled(0);
        k = (self.memory.info(h) + 1).0;
        ww = self.memory.link(h);
        w = self.memory.info(ww);
        mm0 = floor_unscaled(
            self.memory.x_coord(p) + self.memory.x_coord(w)
                - Scaled(self.fill.xy_corr[(self.edges.octant - 1) as usize] as i32),
        );
        mm1 = floor_unscaled(
            self.memory.x_coord(q) + self.memory.x_coord(ww)
                - Scaled(self.fill.xy_corr[(self.edges.octant - 1) as usize] as i32),
        );
        for i1 in 1..=self.fill.n1 - self.fill.n0 + 1 {
            n = i1;
            self.envelope.env_move[n as usize] = mm1;
        }
        self.envelope.env_move[0] = mm0;
        self.moves.move_ptr = 0;
        m = mm0;
        r = p;
        'l30: loop {
            if r == q {
                smooth_top = self.moves.move_ptr;
            }
            while self.memory.right_type(r).0 != k {
                xx = self.memory.x_coord(r) + self.memory.x_coord(w);
                yy = self.memory.y_coord(r) + self.memory.y_coord(w) + 32768;
                if self.memory.right_type(r).0 < k {
                    k -= 1;
                    w = self.memory.info(w);
                    xp = self.memory.x_coord(r) + self.memory.x_coord(w);
                    yp = self.memory.y_coord(r) + self.memory.y_coord(w) + 32768;
                    if yp != yy {
                        ty = floor_scaled(
                            yy
                                - Scaled(
                                    self.fill.y_corr[(self.edges.octant - 1) as usize] as i32,
                                ),
                        );
                        dely = yp - yy;
                        yy -= ty;
                        ty = yp
                            - Scaled(
                                self.fill.y_corr[(self.edges.octant - 1) as usize] as i32,
                            ) - ty;
                        if ty >= 65536 {
                            delx = xp - xx;
                            yy = 65536 - yy;
                            'l31: loop {
                                if m < self.envelope.env_move[self.moves.move_ptr as usize]
                                {
                                    self.envelope.env_move[self.moves.move_ptr as usize] = m;
                                }
                                tx = Scaled({
                                    let t2 = delx.0;
                                    let t3 = self.arith.make_fraction(yy.0, dely.0);
                                    self.arith.take_fraction(t2, t3)
                                });
                                if ab_vs_cd(tx.0, dely.0, delx.0, yy.0)
                                    + self.fill.xy_corr[(self.edges.octant - 1) as usize] as i32
                                    > 0
                                {
                                    tx -= 1;
                                }
                                m = floor_unscaled(xx + tx);
                                ty -= 65536;
                                self.moves.move_ptr += 1;
                                if ty < 65536 {
                                    break 'l31;
                                }
                                yy += 65536;
                            };
                            if m < self.envelope.env_move[self.moves.move_ptr as usize] {
                                self.envelope.env_move[self.moves.move_ptr as usize] = m;
                            }
                        }
                    }
                } else {
                    k += 1;
                    w = self.memory.link(w);
                    xp = self.memory.x_coord(r) + self.memory.x_coord(w);
                    yp = self.memory.y_coord(r) + self.memory.y_coord(w) + 32768;
                };
                m = floor_unscaled(
                    xp
                        - Scaled(
                            self.fill.xy_corr[(self.edges.octant - 1) as usize] as i32,
                        ),
                );
                self.moves.move_ptr = floor_unscaled(
                    yp
                        - Scaled(
                            self.fill.y_corr[(self.edges.octant - 1) as usize] as i32,
                        ),
                ) - self.fill.n0;
                if m < self.envelope.env_move[self.moves.move_ptr as usize] {
                    self.envelope.env_move[self.moves.move_ptr as usize] = m;
                }
            }
            if r == p {
                smooth_bot = self.moves.move_ptr;
            }
            if r == q {
                break 'l30;
            }
            self.moves.move_[self.moves.move_ptr as usize] = 1;
            n = self.moves.move_ptr;
            s = self.memory.link(r);
            self.moves
                .make_moves(
                    self.memory.x_coord(r) + self.memory.x_coord(w),
                    self.memory.right_x(r) + self.memory.x_coord(w),
                    self.memory.left_x(s) + self.memory.x_coord(w),
                    self.memory.x_coord(s) + self.memory.x_coord(w),
                    self.memory.y_coord(r) + self.memory.y_coord(w) + 32768,
                    self.memory.right_y(r) + self.memory.y_coord(w) + 32768,
                    self.memory.left_y(s) + self.memory.y_coord(w) + 32768,
                    self.memory.y_coord(s) + self.memory.y_coord(w) + 32768,
                    self.fill.xy_corr[(self.edges.octant - 1) as usize] as i32,
                    self.fill.y_corr[(self.edges.octant - 1) as usize] as i32,
                    &mut self.functions,
                )?;
            loop {
                if m < self.envelope.env_move[n as usize] {
                    self.envelope.env_move[n as usize] = m;
                }
                m = m + self.moves.move_[n as usize] - 1;
                n += 1;
                if n > self.moves.move_ptr {
                    break;
                }
            };
            r = s;
        };
        self.moves.move_[0] = self.fill.d0 + self.envelope.env_move[1] - mm0;
        for i0 in 1..=self.moves.move_ptr {
            n = i0;
            self.moves.move_[n as usize] = self.envelope.env_move[(n + 1) as usize]
                - self.envelope.env_move[n as usize] + 1;
        }
        self.moves.move_[self.moves.move_ptr as usize] = self
            .moves
            .move_[self.moves.move_ptr as usize] - self.fill.d1;
        if self.internals.internal[34] > 0 {
            self.moves.smooth_moves(smooth_bot, smooth_top);
        }
        self.move_to_edges(self.fill.m0, self.fill.n0, self.fill.m1, self.fill.n1)?;
        if self.memory.right_y(q) == DIAGONAL {
            w = self.memory.link(h);
            self.skew_line_edges(q, w, self.memory.info(w))?;
        }
        Ok(())
    }

    /// OK, it’s time now for the biggie. The `fill_envelope` routine generalizes
    /// [`fill_spec`] to polygonal envelopes. Its outer structure is essentially the
    /// same as before, except that octants with no cubics do contribute to
    /// the envelope.
    ///
    /// §506
    ///
    /// [`fill_spec`]: crate::Mf::fill_spec
    pub fn fill_envelope(&mut self, mut spec_head: Pointer) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut h: Pointer = Pointer(0);
        let mut www: Pointer = Pointer(0);
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        let mut mm0: i32 = 0;
        let mut mm1: i32 = 0;
        let mut k: i32 = 0;
        let mut w: Pointer = Pointer(0);
        let mut ww: Pointer = Pointer(0);
        let mut smooth_bot: i32 = 0;
        let mut smooth_top: i32 = 0;
        let mut xx: Scaled = Scaled(0);
        let mut yy: Scaled = Scaled(0);
        let mut xp: Scaled = Scaled(0);
        let mut yp: Scaled = Scaled(0);
        let mut delx: Scaled = Scaled(0);
        let mut dely: Scaled = Scaled(0);
        let mut tx: Scaled = Scaled(0);
        let mut ty: Scaled = Scaled(0);
        if self.internals.internal[9] > 0 {
            self.begin_edge_tracing();
        }
        p = spec_head;
        loop {
            self.edges.octant = self.memory.left_x(p).0;
            h = self.octants.cur_pen + self.edges.octant;
            q = p;
            while self.memory.right_type(q) != ENDPOINT {
                q = self.memory.link(q);
            }
            w = self.memory.link(h);
            if self.memory.left_y(p) == DIAGONAL {
                w = self.memory.info(w);
            }
            ww = self.memory.link(h);
            www = ww;
            if odd(self.octants.octant_number[(self.edges.octant - 1) as usize] as i32) {
                www = self.memory.info(www);
            } else {
                ww = self.memory.info(ww);
            };
            if w != ww {
                self.skew_line_edges(p, w, ww)?;
            }
            self.fill
                .end_round(
                    self.memory.x_coord(p) + self.memory.x_coord(ww),
                    self.memory.y_coord(p) + self.memory.y_coord(ww),
                    &mut self.edges,
                );
            self.fill.m0 = self.fill.m1;
            self.fill.n0 = self.fill.n1;
            self.fill.d0 = self.fill.d1;
            self.fill
                .end_round(
                    self.memory.x_coord(q) + self.memory.x_coord(www),
                    self.memory.y_coord(q) + self.memory.y_coord(www),
                    &mut self.edges,
                );
            if self.fill.n1 - self.fill.n0 >= MOVE_SIZE {
                return Err(Exit::Overflow(540, MOVE_SIZE));
            }
            self.offset_prep(p, h)?;
            q = p;
            while self.memory.right_type(q) != ENDPOINT {
                q = self.memory.link(q);
            }
            if odd(self.octants.octant_number[(self.edges.octant - 1) as usize] as i32) {
                k = 0;
                w = self.memory.link(h);
                ww = self.memory.info(w);
                mm0 = floor_unscaled(
                    self.memory.x_coord(p) + self.memory.x_coord(w)
                        - Scaled(
                            self.fill.xy_corr[(self.edges.octant - 1) as usize] as i32,
                        ),
                );
                mm1 = floor_unscaled(
                    self.memory.x_coord(q) + self.memory.x_coord(ww)
                        - Scaled(
                            self.fill.xy_corr[(self.edges.octant - 1) as usize] as i32,
                        ),
                );
                for i1 in 0..=self.fill.n1 - self.fill.n0 - 1 {
                    n = i1;
                    self.envelope.env_move[n as usize] = mm0;
                }
                self.envelope.env_move[(self.fill.n1 - self.fill.n0) as usize] = mm1;
                self.moves.move_ptr = 0;
                m = mm0;
                r = p;
                self.memory.set_right_type(q, RightType((self.memory.info(h) + 1).0));
                'l30: loop {
                    if r == q {
                        smooth_top = self.moves.move_ptr;
                    }
                    while self.memory.right_type(r).0 != k {
                        xx = self.memory.x_coord(r) + self.memory.x_coord(w);
                        yy = self.memory.y_coord(r) + self.memory.y_coord(w) + 32768;
                        if self.memory.right_type(r).0 > k {
                            k += 1;
                            w = self.memory.link(w);
                            xp = self.memory.x_coord(r) + self.memory.x_coord(w);
                            yp = self.memory.y_coord(r) + self.memory.y_coord(w) + 32768;
                            if yp != yy {
                                ty = floor_scaled(
                                    yy
                                        - Scaled(
                                            self.fill.y_corr[(self.edges.octant - 1) as usize] as i32,
                                        ),
                                );
                                dely = yp - yy;
                                yy -= ty;
                                ty = yp
                                    - Scaled(
                                        self.fill.y_corr[(self.edges.octant - 1) as usize] as i32,
                                    ) - ty;
                                if ty >= 65536 {
                                    delx = xp - xx;
                                    yy = 65536 - yy;
                                    'l31: loop {
                                        tx = Scaled({
                                            let t2 = delx.0;
                                            let t3 = self.arith.make_fraction(yy.0, dely.0);
                                            self.arith.take_fraction(t2, t3)
                                        });
                                        if ab_vs_cd(tx.0, dely.0, delx.0, yy.0)
                                            + self.fill.xy_corr[(self.edges.octant - 1) as usize] as i32
                                            > 0
                                        {
                                            tx -= 1;
                                        }
                                        m = floor_unscaled(xx + tx);
                                        if m > self.envelope.env_move[self.moves.move_ptr as usize]
                                        {
                                            self.envelope.env_move[self.moves.move_ptr as usize] = m;
                                        }
                                        ty -= 65536;
                                        if ty < 65536 {
                                            break 'l31;
                                        }
                                        yy += 65536;
                                        self.moves.move_ptr += 1;
                                    };
                                }
                            }
                        } else {
                            k -= 1;
                            w = self.memory.info(w);
                            xp = self.memory.x_coord(r) + self.memory.x_coord(w);
                            yp = self.memory.y_coord(r) + self.memory.y_coord(w) + 32768;
                        };
                        m = floor_unscaled(
                            xp
                                - Scaled(
                                    self.fill.xy_corr[(self.edges.octant - 1) as usize] as i32,
                                ),
                        );
                        self.moves.move_ptr = floor_unscaled(
                            yp
                                - Scaled(
                                    self.fill.y_corr[(self.edges.octant - 1) as usize] as i32,
                                ),
                        ) - self.fill.n0;
                        if m > self.envelope.env_move[self.moves.move_ptr as usize] {
                            self.envelope.env_move[self.moves.move_ptr as usize] = m;
                        }
                    }
                    if r == p {
                        smooth_bot = self.moves.move_ptr;
                    }
                    if r == q {
                        break 'l30;
                    }
                    self.moves.move_[self.moves.move_ptr as usize] = 1;
                    n = self.moves.move_ptr;
                    s = self.memory.link(r);
                    self.moves
                        .make_moves(
                            self.memory.x_coord(r) + self.memory.x_coord(w),
                            self.memory.right_x(r) + self.memory.x_coord(w),
                            self.memory.left_x(s) + self.memory.x_coord(w),
                            self.memory.x_coord(s) + self.memory.x_coord(w),
                            self.memory.y_coord(r) + self.memory.y_coord(w) + 32768,
                            self.memory.right_y(r) + self.memory.y_coord(w) + 32768,
                            self.memory.left_y(s) + self.memory.y_coord(w) + 32768,
                            self.memory.y_coord(s) + self.memory.y_coord(w) + 32768,
                            self.fill.xy_corr[(self.edges.octant - 1) as usize] as i32,
                            self.fill.y_corr[(self.edges.octant - 1) as usize] as i32,
                            &mut self.functions,
                        )?;
                    loop {
                        m = m + self.moves.move_[n as usize] - 1;
                        if m > self.envelope.env_move[n as usize] {
                            self.envelope.env_move[n as usize] = m;
                        }
                        n += 1;
                        if n > self.moves.move_ptr {
                            break;
                        }
                    };
                    r = s;
                };
                self.moves.move_[0] = self.fill.d0 + self.envelope.env_move[0] - mm0;
                for i0 in 1..=self.moves.move_ptr {
                    n = i0;
                    self.moves.move_[n as usize] = self.envelope.env_move[n as usize]
                        - self.envelope.env_move[(n - 1) as usize] + 1;
                }
                self.moves.move_[self.moves.move_ptr as usize] = self
                    .moves
                    .move_[self.moves.move_ptr as usize] - self.fill.d1;
                if self.internals.internal[34] > 0 {
                    self.moves.smooth_moves(smooth_bot, smooth_top);
                }
                self.move_to_edges(
                    self.fill.m0,
                    self.fill.n0,
                    self.fill.m1,
                    self.fill.n1,
                )?;
                if self.memory.right_y(q) == AXIS {
                    w = self.memory.link(h);
                    self.skew_line_edges(q, self.memory.info(w), w)?;
                }
            } else {
                self.dual_moves(h, p, q)?;
            };
            self.memory.set_right_type(q, ENDPOINT);
            p = self.memory.link(q);
            if p == spec_head {
                break;
            }
        };
        if self.internals.internal[9] > 0 {
            self.end_edge_tracing();
        }
        self.memory.toss_knot_list(spec_head);
        Ok(())
    }
}
