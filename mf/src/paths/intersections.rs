//! Direction and intersection times.
//!
//! Methods of [`Mf`]:
//!
//! - [`find_direction_time`](crate::Mf::find_direction_time): Let’s start with the easier task.
//! - [`cubic_intersection`](crate::Mf::cubic_intersection): The given cubics `B(w_0,w_1,w_2,w_3;t)` and `B(z_0,z_1,z_2,z_3;t)` are specified in adjacent knot nodes `(p,link(p))` and `(pp,link(pp))`, respectively.
//! - [`path_intersection`](crate::Mf::path_intersection): The `path_intersection` procedure is much simpler.
//!
//! # Direction and intersection times
//!
//! Part 26 of the book, §538 to §563.
//!
//! ## §538
//!
//! A path of length `n` is defined parametrically by functions `x(t)` and
//! `y(t)`, for `0<=t<=n`; we can regard `t` as the “time” at which the path
//! reaches the point `(x(t),y(t))`.  In this section of the program
//! we shall consider operations that determine special times associated with
//! given paths: the first time that a path travels in a given direction, and
//! a pair of times at which two paths cross each other.
//!
//! ## §541
//!
//! Since we’re interested in the tangent directions, we work with the
//! derivative
//!
//! ~~~text
//! 1/3B'(x_0,x_1,x_2,x_3;t)=
//! B(x_1-x_0,x_2-x_1,x_3-x_2;t)
//! ~~~
//!
//! instead of
//! `B(x_0,x_1,x_2,x_3;t)` itself. The derived coefficients are also scaled up
//! in order to achieve better accuracy.
//!
//! The given path may turn abruptly at a knot, and it might pass the critical
//! tangent direction at such a time. Therefore we remember the direction `phi`
//! in which the previous rotated cubic was traveling. (The value of `phi` will be
//! undefined on the first cubic, i.e., when `n=0`.)
//!
//! ## §545
//!
//! In this step we want to use the [`crossing_point`] routine to find the
//! roots of the quadratic equation `B(y_1,y_2,y_3;t)=0`.
//! Several complications arise: If the quadratic equation has a double root,
//! the curve never crosses zero, and [`crossing_point`] will find nothing;
//! this case occurs iff `y_1y_3=y_2^2` and `y_1y_2<0`. If the quadratic
//! equation has simple roots, or only one root, we may have to negate it
//! so that `B(y_1,y_2,y_3;t)` crosses from positive to negative at its first root.
//! And finally, we need to do special things if `B(y_1,y_2,y_3;t)` is
//! identically zero.
//!
//! ## §547
//!
//! The quadratic polynomial `B(y_1,y_2,y_3;t)` begins `>=0` and has at most
//! two roots, because we know that it isn’t identically zero.
//!
//! It must be admitted that the [`crossing_point`] routine is not perfectly accurate;
//! rounding errors might cause it to find a root when `y_1y_3>y_2^2`, or to
//! miss the roots when `y_1y_3<y_2^2`. The rotation process is itself
//! subject to rounding errors. Yet this code optimistically tries to
//! do the right thing.
//!
//! ## §549
//!
//! At this point we know that the derivative of `y(t)` is identically zero,
//! and that `x1<0`; but either `x2>=0` or `x3>=0`, so there’s some hope of
//! traveling east.
//!
//! ## §550
//!
//! The intersection of two cubics can be found by an interesting variant
//! of the general bisection scheme described in the introduction to [`make_moves`]. Given `w(t)=B(w_0,w_1,w_2,w_3;t)` and `z(t)=B(z_0,z_1,z_2,z_3;t)`,
//! we wish to find a pair of times `(t_1,t_2)` such that `w(t_1)=z(t_2)`,
//! if an intersection exists. First we find the smallest rectangle that
//! encloses the points `{w_0,w_1,w_2,w_3}` and check that it overlaps
//! the smallest rectangle that encloses
//! `{z_0,z_1,z_2,z_3}`; if not, the cubics certainly don’t intersect.
//! But if the rectangles do overlap, we bisect the intervals, getting
//! new cubics `w'` and `w''`, `z'` and `z''`; the intersection routine first
//! tries for an intersection between `w'` and `z'`, then (if unsuccessful)
//! between `w'` and `z''`, then (if still unsuccessful) between `w''` and `z'`,
//! finally (if thrice unsuccessful) between `w''` and `z''`. After `l` successful
//! levels of bisection we will have determined the intersection times `t_1`
//! and `t_2` to `l` bits of accuracy.
//!
//! As before, it is better to work with the numbers `W_k=2^l(w_k-w_(k-1))`
//! and `Z_k=2^l(z_k-z_(k-1))` rather than the coefficients `w_k` and `z_k`
//! themselves. We also need one other quantity, `Δ=2^l(w_0-z_0)`,
//! to determine when the enclosing rectangles overlap. Here’s why:
//! The `x` coordinates of `w(t)` are between `u_min` and `u_max`,
//! and the `x` coordinates of `z(t)` are between `x_min` and `x_max`,
//! if we write `w_k=(u_k,v_k)` and `z_k=(x_k,y_k)` and `u_min= min(u_0,u_1,u_2,u_3)`, etc. These intervals of `x` coordinates
//! overlap if and only if `u_min≤x_max` and
//! `x_min≤u_max`. Letting
//!
//! ~~~text
//! U_min=min(0,U_1,U_1+U_2,U_1+U_2+U_3),
//!   U_max=max(0,U_1,U_1+U_2,U_1+U_2+U_3),
//! ~~~
//!
//! we have `2^lu_min=2^lu_0+U_min`, etc.; the condition for overlap
//! reduces to
//!
//! ~~~text
//! X_min-U_max≤2^l(u_0-x_0)≤X_max-U_min.
//! ~~~
//!
//! Thus we want to maintain the quantity `2^l(u_0-x_0)`; similarly,
//! the quantity `2^l(v_0-y_0)` accounts for the `y` coordinates. The
//! coordinates of `Δ=2^l(w_0-z_0)` must stay bounded as `l` increases,
//! because of the overlap condition; i.e., we know that `X_min`,
//! `X_max`, and their relatives are bounded, hence `X_max- U_min` and `X_min-U_max` are bounded.
//!
//! ## §551
//!
//! Incidentally, if the given cubics intersect more than once, the process
//! just sketched will not necessarily find the lexicographically smallest pair
//! `(t_1,t_2)`. The solution actually obtained will be smallest in “shuffled
//! order”; i.e., if `t_1=(.a_1a_2…a_16)_2` and
//! `t_2=(.b_1b_2…b_16)_2`, then we will minimize
//! `a_1b_1a_2b_2…a_16b_16`, not
//! `a_1a_2…a_16b_1b_2…b_16`.
//! Shuffled order agrees with lexicographic order if all pairs of solutions
//! `(t_1,t_2)` and `(t_1',t_2')` have the property that `t_1<t_1'` iff
//! `t_2<t_2'`; but in general, lexicographic order can be quite different,
//! and the bisection algorithm would be substantially less efficient if it were
//! constrained by lexicographic order.
//!
//! For example, suppose that an overlap has been found for `l=3` and
//! `(t_1,t_2)= (.101,.011)` in binary, but that no overlap is produced by
//! either of the alternatives `(.1010,.0110)`, `(.1010,.0111)` at level 4.
//! Then there is probably an intersection in one of the subintervals
//! `(.1011,.011x)`; but lexicographic order would require us to explore
//! `(.1010,.1xxx)` and `(.1011,.00xx)` and `(.1011,.010x)` first. We wouldn’t
//! want to store all of the subdivision data for the second path, so the
//! subdivisions would have to be regenerated many times. Such inefficiencies
//! would be associated with every ‘1’ in the binary representation of `t_1`.
//!
//! ## §552
//!
//! The subdivision process introduces rounding errors, hence we need to
//! make a more liberal test for overlap. It is not hard to show that the
//! computed values of `U_i` differ from the truth by at most `l`, on
//! level `l`, hence `U_min` and `U_max` will be at most `3l` in error.
//! If `β` is an upper bound on the absolute error in the computed
//! components of `Δ=(delx,dely)` on level `l`, we will replace
//! the test ‘`X_min-U_max≤delx`’ by the more liberal test
//! ‘`X_min-U_max≤delx+tol`’, where `tol=6l+β`.
//!
//! More accuracy is obtained if we try the algorithm first with `tol=0`;
//! the more liberal tolerance is used only if an exact approach fails.
//! It is convenient to do this double-take by letting ‘3’ in the preceding
//! paragraph be a parameter, which is first 0, then 3.
//!
//! ## §553
//!
//! We shall use an explicit stack to implement the recursive bisection
//! method described above. In fact, the [`bisect_stack`] array is available for
//! this purpose. It will contain numerous 5-word packets like
//! `(U_1,U_2,U_3,U_min,U_max)`, as well as 20-word packets comprising
//! the 5-word packets for `U`, `V`, `X`, and `Y`.
//!
//! The following macros define the allocation of stack positions to
//! the quantities needed for bisection-intersection.
//!
//! ## §554
//!
//! Computation of the min and max is a tedious but fairly fast sequence of
//! instructions; exactly four comparisons are made in each branch.
//!
//! ## §555
//!
//! It’s convenient to keep the current values of `l`, `t_1`, and `t_2` in
//! the integer form `2^l+2^lt_1` and `2^l+2^lt_2`. The [`cubic_intersection`]
//! routine uses global variables [`cur_t`] and [`cur_tt`] for this purpose;
//! after successful completion, [`cur_t`] and [`cur_tt`] will contain `unity`
//! plus the [`scaled`] values of `t_1` and `t_2`.
//!
//! The values of [`cur_t`] and [`cur_tt`] will be set to zero if [`cubic_intersection`]
//! finds no intersection. The routine gives up and gives an approximate answer
//! if it has backtracked
//! more than 5000 times (otherwise there are cases where several minutes
//! of fruitless computation would be possible).
//!
//! ## §557
//!
//! The following variables are global, although they are used only by
//! [`cubic_intersection`], because it is necessary on some machines to
//! split [`cubic_intersection`] up into two procedures.
//!
//! ## §558
//!
//! We shall assume that the coordinates are sufficiently non-extreme that
//! integer overflow will not occur.
//!
//! [`bisect_stack`]: field@crate::paths::moves::Moves::bisect_stack
//! [`crossing_point`]: crate::paths::octants::crossing_point
//! [`cubic_intersection`]: crate::Mf::cubic_intersection
//! [`cur_t`]: field@crate::paths::intersections::Intersections::cur_t
//! [`cur_tt`]: field@crate::paths::intersections::Intersections::cur_tt
//! [`make_moves`]: crate::Mf::make_moves
//! [`scaled`]: crate::arith::Scaled

use crate::Mf;
use crate::arith::{Fraction, Scaled, ab_vs_cd};
use crate::memory::Pointer;
use crate::paths::{ENDPOINT, EXPLICIT};
use crate::paths::moves::Moves;
use crate::paths::octants::crossing_point;
use pascal_rt::odd;

/// Number of stack words per level.
///
/// §553
pub const INT_INCREMENT: i32 = 45;

/// Number of words to represent `U_k`, `V_k`, `X_k`, and `Y_k`.
///
/// §553
pub const INT_PACKETS: i32 = 20;

/// §555
pub const MAX_PATIENCE: i32 = 5000;

/// Direction and intersection times.
pub struct Intersections {
    /// Either 0 or 3, usually.
    ///
    /// §552
    pub tol_step: i32,
    /// Controls and results of [`cubic_intersection`].
    ///
    /// §555
    ///
    /// [`cubic_intersection`]: crate::Mf::cubic_intersection
    pub cur_t: i32,
    /// Controls and results of [`cubic_intersection`].
    ///
    /// §555
    ///
    /// [`cubic_intersection`]: crate::Mf::cubic_intersection
    pub cur_tt: i32,
    /// This many backtracks before giving up.
    ///
    /// §555
    pub time_to_go: i32,
    /// Maximum of `2^(l+1)` so far achieved.
    ///
    /// §555
    pub max_t: i32,
    /// The components of `Δ=2^l(w_0-z_0)`.
    ///
    /// §557
    pub delx: i32,
    /// The components of `Δ=2^l(w_0-z_0)`.
    ///
    /// §557
    pub dely: i32,
    /// Bound on the uncertainty in the overlap test.
    ///
    /// §557
    pub tol: i32,
    /// Pointers to the current packets of interest.
    ///
    /// §557
    pub uv: i32,
    /// Pointers to the current packets of interest.
    ///
    /// §557
    pub xy: i32,
    /// [`tol_step`] times the bisection level.
    ///
    /// §557
    ///
    /// [`tol_step`]: field@crate::paths::intersections::Intersections::tol_step
    pub three_l: i32,
    /// Best approximations known to the answers.
    ///
    /// §557
    pub appr_t: i32,
    /// Best approximations known to the answers.
    ///
    /// §557
    pub appr_tt: i32,
}

impl Default for Intersections {
    fn default() -> Self {
        Intersections {
            tol_step: 0,
            cur_t: 0,
            cur_tt: 0,
            time_to_go: 0,
            max_t: 0,
            delx: 0,
            dely: 0,
            tol: 0,
            uv: 0,
            xy: 0,
            three_l: 0,
            appr_t: 0,
            appr_tt: 0,
        }
    }
}

impl Moves {
    /// `U_1`, `V_1`, `X_1`, or `Y_1`.
    ///
    /// §553
    pub fn stack_1(&self, p: i32) -> i32 {
        self.bisect_stack[p as usize]
    }

    /// `U_1`, `V_1`, `X_1`, or `Y_1`.
    ///
    /// §553
    pub fn set_stack_1(&mut self, p: i32, v: i32) {
        self.bisect_stack[p as usize] = v;
    }

    /// `U_2`, `V_2`, `X_2`, or `Y_2`.
    ///
    /// §553
    pub fn stack_2(&self, p: i32) -> i32 {
        self.bisect_stack[(p + 1) as usize]
    }

    /// `U_2`, `V_2`, `X_2`, or `Y_2`.
    ///
    /// §553
    pub fn set_stack_2(&mut self, p: i32, v: i32) {
        self.bisect_stack[(p + 1) as usize] = v;
    }

    /// `U_3`, `V_3`, `X_3`, or `Y_3`.
    ///
    /// §553
    pub fn stack_3(&self, p: i32) -> i32 {
        self.bisect_stack[(p + 2) as usize]
    }

    /// `U_3`, `V_3`, `X_3`, or `Y_3`.
    ///
    /// §553
    pub fn set_stack_3(&mut self, p: i32, v: i32) {
        self.bisect_stack[(p + 2) as usize] = v;
    }

    /// `U_min`, `V_min`, `X_min`, or `Y_min`.
    ///
    /// §553
    pub fn stack_min(&self, p: i32) -> i32 {
        self.bisect_stack[(p + 3) as usize]
    }

    /// `U_min`, `V_min`, `X_min`, or `Y_min`.
    ///
    /// §553
    pub fn set_stack_min(&mut self, p: i32, v: i32) {
        self.bisect_stack[(p + 3) as usize] = v;
    }

    /// `U_max`, `V_max`, `X_max`, or `Y_max`.
    ///
    /// §553
    pub fn stack_max(&self, p: i32) -> i32 {
        self.bisect_stack[(p + 4) as usize]
    }

    /// `U_max`, `V_max`, `X_max`, or `Y_max`.
    ///
    /// §553
    pub fn set_stack_max(&mut self, p: i32, v: i32) {
        self.bisect_stack[(p + 4) as usize] = v;
    }

    /// `U'_1`.
    ///
    /// §553
    pub fn u1l(&self) -> i32 {
        self.stack_1(self.bisect_ptr - 25)
    }

    /// `U'_1`.
    ///
    /// §553
    pub fn set_u1l(&mut self, v: i32) {
        self.set_stack_1(self.bisect_ptr - 25, v);
    }

    /// `U'_2`.
    ///
    /// §553
    pub fn u2l(&self) -> i32 {
        self.stack_2(self.bisect_ptr - 25)
    }

    /// `U'_2`.
    ///
    /// §553
    pub fn set_u2l(&mut self, v: i32) {
        self.set_stack_2(self.bisect_ptr - 25, v);
    }

    /// `U'_3`.
    ///
    /// §553
    pub fn u3l(&self) -> i32 {
        self.stack_3(self.bisect_ptr - 25)
    }

    /// `U'_3`.
    ///
    /// §553
    pub fn set_u3l(&mut self, v: i32) {
        self.set_stack_3(self.bisect_ptr - 25, v);
    }

    /// `V'_1`.
    ///
    /// §553
    pub fn v1l(&self) -> i32 {
        self.stack_1(self.bisect_ptr - 30)
    }

    /// `V'_1`.
    ///
    /// §553
    pub fn set_v1l(&mut self, v: i32) {
        self.set_stack_1(self.bisect_ptr - 30, v);
    }

    /// `V'_2`.
    ///
    /// §553
    pub fn v2l(&self) -> i32 {
        self.stack_2(self.bisect_ptr - 30)
    }

    /// `V'_2`.
    ///
    /// §553
    pub fn set_v2l(&mut self, v: i32) {
        self.set_stack_2(self.bisect_ptr - 30, v);
    }

    /// `V'_3`.
    ///
    /// §553
    pub fn v3l(&self) -> i32 {
        self.stack_3(self.bisect_ptr - 30)
    }

    /// `V'_3`.
    ///
    /// §553
    pub fn set_v3l(&mut self, v: i32) {
        self.set_stack_3(self.bisect_ptr - 30, v);
    }

    /// `X'_1`.
    ///
    /// §553
    pub fn x1l(&self) -> i32 {
        self.stack_1(self.bisect_ptr - 35)
    }

    /// `X'_1`.
    ///
    /// §553
    pub fn set_x1l(&mut self, v: i32) {
        self.set_stack_1(self.bisect_ptr - 35, v);
    }

    /// `X'_2`.
    ///
    /// §553
    pub fn x2l(&self) -> i32 {
        self.stack_2(self.bisect_ptr - 35)
    }

    /// `X'_2`.
    ///
    /// §553
    pub fn set_x2l(&mut self, v: i32) {
        self.set_stack_2(self.bisect_ptr - 35, v);
    }

    /// `X'_3`.
    ///
    /// §553
    pub fn x3l(&self) -> i32 {
        self.stack_3(self.bisect_ptr - 35)
    }

    /// `X'_3`.
    ///
    /// §553
    pub fn set_x3l(&mut self, v: i32) {
        self.set_stack_3(self.bisect_ptr - 35, v);
    }

    /// `Y'_1`.
    ///
    /// §553
    pub fn y1l(&self) -> i32 {
        self.stack_1(self.bisect_ptr - 40)
    }

    /// `Y'_1`.
    ///
    /// §553
    pub fn set_y1l(&mut self, v: i32) {
        self.set_stack_1(self.bisect_ptr - 40, v);
    }

    /// `Y'_2`.
    ///
    /// §553
    pub fn y2l(&self) -> i32 {
        self.stack_2(self.bisect_ptr - 40)
    }

    /// `Y'_2`.
    ///
    /// §553
    pub fn set_y2l(&mut self, v: i32) {
        self.set_stack_2(self.bisect_ptr - 40, v);
    }

    /// `Y'_3`.
    ///
    /// §553
    pub fn y3l(&self) -> i32 {
        self.stack_3(self.bisect_ptr - 40)
    }

    /// `Y'_3`.
    ///
    /// §553
    pub fn set_y3l(&mut self, v: i32) {
        self.set_stack_3(self.bisect_ptr - 40, v);
    }

    /// `U''_1`.
    ///
    /// §553
    pub fn set_u1r(&mut self, v: i32) {
        self.set_stack_1(self.bisect_ptr - 5, v);
    }

    /// `U''_2`.
    ///
    /// §553
    pub fn u2r(&self) -> i32 {
        self.stack_2(self.bisect_ptr - 5)
    }

    /// `U''_2`.
    ///
    /// §553
    pub fn set_u2r(&mut self, v: i32) {
        self.set_stack_2(self.bisect_ptr - 5, v);
    }

    /// `U''_3`.
    ///
    /// §553
    pub fn u3r(&self) -> i32 {
        self.stack_3(self.bisect_ptr - 5)
    }

    /// `U''_3`.
    ///
    /// §553
    pub fn set_u3r(&mut self, v: i32) {
        self.set_stack_3(self.bisect_ptr - 5, v);
    }

    /// `V''_1`.
    ///
    /// §553
    pub fn set_v1r(&mut self, v: i32) {
        self.set_stack_1(self.bisect_ptr - 10, v);
    }

    /// `V''_2`.
    ///
    /// §553
    pub fn v2r(&self) -> i32 {
        self.stack_2(self.bisect_ptr - 10)
    }

    /// `V''_2`.
    ///
    /// §553
    pub fn set_v2r(&mut self, v: i32) {
        self.set_stack_2(self.bisect_ptr - 10, v);
    }

    /// `V''_3`.
    ///
    /// §553
    pub fn v3r(&self) -> i32 {
        self.stack_3(self.bisect_ptr - 10)
    }

    /// `V''_3`.
    ///
    /// §553
    pub fn set_v3r(&mut self, v: i32) {
        self.set_stack_3(self.bisect_ptr - 10, v);
    }

    /// `X''_1`.
    ///
    /// §553
    pub fn set_x1r(&mut self, v: i32) {
        self.set_stack_1(self.bisect_ptr - 15, v);
    }

    /// `X''_2`.
    ///
    /// §553
    pub fn x2r(&self) -> i32 {
        self.stack_2(self.bisect_ptr - 15)
    }

    /// `X''_2`.
    ///
    /// §553
    pub fn set_x2r(&mut self, v: i32) {
        self.set_stack_2(self.bisect_ptr - 15, v);
    }

    /// `X''_3`.
    ///
    /// §553
    pub fn x3r(&self) -> i32 {
        self.stack_3(self.bisect_ptr - 15)
    }

    /// `X''_3`.
    ///
    /// §553
    pub fn set_x3r(&mut self, v: i32) {
        self.set_stack_3(self.bisect_ptr - 15, v);
    }

    /// `Y''_1`.
    ///
    /// §553
    pub fn set_y1r(&mut self, v: i32) {
        self.set_stack_1(self.bisect_ptr - 20, v);
    }

    /// `Y''_2`.
    ///
    /// §553
    pub fn y2r(&self) -> i32 {
        self.stack_2(self.bisect_ptr - 20)
    }

    /// `Y''_2`.
    ///
    /// §553
    pub fn set_y2r(&mut self, v: i32) {
        self.set_stack_2(self.bisect_ptr - 20, v);
    }

    /// `Y''_3`.
    ///
    /// §553
    pub fn y3r(&self) -> i32 {
        self.stack_3(self.bisect_ptr - 20)
    }

    /// `Y''_3`.
    ///
    /// §553
    pub fn set_y3r(&mut self, v: i32) {
        self.set_stack_3(self.bisect_ptr - 20, v);
    }

    /// Stacked value of [`delx`].
    ///
    /// §553
    ///
    /// [`delx`]: field@crate::paths::intersections::Intersections::delx
    pub fn stack_dx(&self) -> i32 {
        self.bisect_stack[self.bisect_ptr as usize]
    }

    /// Stacked value of [`delx`].
    ///
    /// §553
    ///
    /// [`delx`]: field@crate::paths::intersections::Intersections::delx
    pub fn set_stack_dx(&mut self, v: i32) {
        self.bisect_stack[self.bisect_ptr as usize] = v;
    }

    /// Stacked value of [`dely`].
    ///
    /// §553
    ///
    /// [`dely`]: field@crate::paths::intersections::Intersections::dely
    pub fn stack_dy(&self) -> i32 {
        self.bisect_stack[(self.bisect_ptr + 1) as usize]
    }

    /// Stacked value of [`dely`].
    ///
    /// §553
    ///
    /// [`dely`]: field@crate::paths::intersections::Intersections::dely
    pub fn set_stack_dy(&mut self, v: i32) {
        self.bisect_stack[(self.bisect_ptr + 1) as usize] = v;
    }

    /// Stacked value of [`tol`].
    ///
    /// §553
    ///
    /// [`tol`]: field@crate::paths::intersections::Intersections::tol
    pub fn stack_tol(&self) -> i32 {
        self.bisect_stack[(self.bisect_ptr + 2) as usize]
    }

    /// Stacked value of [`tol`].
    ///
    /// §553
    ///
    /// [`tol`]: field@crate::paths::intersections::Intersections::tol
    pub fn set_stack_tol(&mut self, v: i32) {
        self.bisect_stack[(self.bisect_ptr + 2) as usize] = v;
    }

    /// Stacked value of `uv`.
    ///
    /// §553
    pub fn stack_uv(&self) -> i32 {
        self.bisect_stack[(self.bisect_ptr + 3) as usize]
    }

    /// Stacked value of `uv`.
    ///
    /// §553
    pub fn set_stack_uv(&mut self, v: i32) {
        self.bisect_stack[(self.bisect_ptr + 3) as usize] = v;
    }

    /// Stacked value of `xy`.
    ///
    /// §553
    pub fn stack_xy(&self) -> i32 {
        self.bisect_stack[(self.bisect_ptr + 4) as usize]
    }

    /// Stacked value of `xy`.
    ///
    /// §553
    pub fn set_stack_xy(&mut self, v: i32) {
        self.bisect_stack[(self.bisect_ptr + 4) as usize] = v;
    }
}

/// # Direction and intersection times
///
/// See [`paths::intersections`](crate::paths::intersections).
impl Mf {
    /// Let’s start with the easier task. The function `find_direction_time` is
    /// given a direction `(x,y)` and a path starting at `h`. If the path never
    /// travels in direction `(x,y)`, the direction time will be `-1`; otherwise
    /// it will be nonnegative.
    ///
    /// Certain anomalous cases can arise: If `(x,y)=(0,0)`, so that the given
    /// direction is undefined, the direction time will be 0. If `(x'(t), y'(t))=(0,0)`, so that the path direction is undefined, it will be
    /// assumed to match any given direction at time `t`.
    ///
    /// The routine solves this problem in nondegenerate cases by rotating the path
    /// and the given direction so that `(x,y)=(1,0)`; i.e., the main task will be
    /// to find when a given path first travels “due east.”
    ///
    /// §539
    pub fn find_direction_time(
        &mut self,
        mut x: Scaled,
        mut y: Scaled,
        mut h: Pointer,
    ) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut max: Scaled = Scaled(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut n: Scaled = Scaled(0);
        let mut tt: Scaled = Scaled(0);
        let mut x1: Scaled = Scaled(0);
        let mut x2: Scaled = Scaled(0);
        let mut x3: Scaled = Scaled(0);
        let mut y1: Scaled = Scaled(0);
        let mut y2: Scaled = Scaled(0);
        let mut y3: Scaled = Scaled(0);
        let mut theta: i32 = 0;
        let mut phi: i32 = 0;
        let mut t: Fraction = Fraction(0);
        'l40: {
            if (x).abs() < (y).abs() {
                x = Scaled(self.arith.make_fraction(x.0, (y).abs().0).0);
                if y > 0 {
                    y = Scaled(268435456);
                } else {
                    y = Scaled(-268435456);
                };
            } else if x == 0 {
                ret = Scaled(0);
                return ret;
            } else {
                y = Scaled(self.arith.make_fraction(y.0, (x).abs().0).0);
                if x > 0 {
                    x = Scaled(268435456);
                } else {
                    x = Scaled(-268435456);
                };
            };
            n = Scaled(0);
            p = h;
            'l45: loop {
                'l30: {
                    if self.memory.right_type(p) == ENDPOINT {
                        break 'l45;
                    }
                    q = self.memory.link(p);
                    tt = Scaled(0);
                    x1 = self.memory.right_x(p) - self.memory.x_coord(p);
                    x2 = self.memory.left_x(q) - self.memory.right_x(p);
                    x3 = self.memory.x_coord(q) - self.memory.left_x(q);
                    y1 = self.memory.right_y(p) - self.memory.y_coord(p);
                    y2 = self.memory.left_y(q) - self.memory.right_y(p);
                    y3 = self.memory.y_coord(q) - self.memory.left_y(q);
                    max = (x1).abs();
                    if (x2).abs() > max {
                        max = (x2).abs();
                    }
                    if (x3).abs() > max {
                        max = (x3).abs();
                    }
                    if (y1).abs() > max {
                        max = (y1).abs();
                    }
                    if (y2).abs() > max {
                        max = (y2).abs();
                    }
                    if (y3).abs() > max {
                        max = (y3).abs();
                    }
                    if max == 0 {
                        break 'l40;
                    }
                    while max < 134217728 {
                        max += max;
                        x1 += x1;
                        x2 += x2;
                        x3 += x3;
                        y1 += y1;
                        y2 += y2;
                        y3 += y3;
                    }
                    t = Fraction(x1.0);
                    x1 = Scaled(
                        self.arith.take_fraction(x1.0, Fraction(x.0))
                            + self.arith.take_fraction(y1.0, Fraction(y.0)),
                    );
                    y1 = Scaled(
                        self.arith.take_fraction(y1.0, Fraction(x.0))
                            - self.arith.take_fraction(t.0, Fraction(y.0)),
                    );
                    t = Fraction(x2.0);
                    x2 = Scaled(
                        self.arith.take_fraction(x2.0, Fraction(x.0))
                            + self.arith.take_fraction(y2.0, Fraction(y.0)),
                    );
                    y2 = Scaled(
                        self.arith.take_fraction(y2.0, Fraction(x.0))
                            - self.arith.take_fraction(t.0, Fraction(y.0)),
                    );
                    t = Fraction(x3.0);
                    x3 = Scaled(
                        self.arith.take_fraction(x3.0, Fraction(x.0))
                            + self.arith.take_fraction(y3.0, Fraction(y.0)),
                    );
                    y3 = Scaled(
                        self.arith.take_fraction(y3.0, Fraction(x.0))
                            - self.arith.take_fraction(t.0, Fraction(y.0)),
                    );
                    if y1 == 0 {
                        if x1 >= 0 {
                            break 'l40;
                        }
                    }
                    if n > 0 {
                        theta = self.n_arg(x1.0, y1.0);
                        if theta >= 0 {
                            if phi <= 0 {
                                if phi >= theta - 188743680 {
                                    break 'l40;
                                }
                            }
                        }
                        if theta <= 0 {
                            if phi >= 0 {
                                if phi <= theta + 188743680 {
                                    break 'l40;
                                }
                            }
                        }
                        if p == h {
                            break 'l45;
                        }
                    }
                    if x3 != 0 || y3 != 0 {
                        phi = self.n_arg(x3.0, y3.0);
                    }
                    if x1 < 0 {
                        if x2 < 0 {
                            if x3 < 0 {
                                break 'l30;
                            }
                        }
                    }
                    if ab_vs_cd(y1.0, y3.0, y2.0, y2.0) == 0 {
                        if ab_vs_cd(y1.0, y2.0, 0, 0) < 0 {
                            t = self.arith.make_fraction(y1.0, (y1 - y2).0);
                            x1 = x1 - Scaled(self.arith.take_fraction((x1 - x2).0, t));
                            x2 = x2 - Scaled(self.arith.take_fraction((x2 - x3).0, t));
                            if (x1 - Scaled(self.arith.take_fraction((x1 - x2).0, t))).0
                                >= 0
                            {
                                tt = Scaled(((t + 2048) / 4096).0);
                                break 'l40;
                            }
                        } else if y3 == 0 {
                            if y1 == 0 {
                                t = crossing_point((-x1).0, (-x2).0, (-x3).0);
                                if t <= 268435456 {
                                    tt = Scaled(((t + 2048) / 4096).0);
                                    break 'l40;
                                }
                                if ab_vs_cd(x1.0, x3.0, x2.0, x2.0) <= 0 {
                                    t = self.arith.make_fraction(x1.0, (x1 - x2).0);
                                    tt = Scaled(((t + 2048) / 4096).0);
                                    break 'l40;
                                }
                            } else if x3 >= 0 {
                                tt = Scaled(65536);
                                break 'l40;
                            }
                        }
                        break 'l30;
                    }
                    if y1 <= 0 {
                        if y1 < 0 {
                            y1 = -y1;
                            y2 = -y2;
                            y3 = -y3;
                        } else if y2 > 0 {
                            y2 = -y2;
                            y3 = -y3;
                        }
                    }
                    t = crossing_point(y1.0, y2.0, y3.0);
                    if t > 268435456 {
                        break 'l30;
                    }
                    y2 = y2 - Scaled(self.arith.take_fraction((y2 - y3).0, t));
                    x1 = x1 - Scaled(self.arith.take_fraction((x1 - x2).0, t));
                    x2 = x2 - Scaled(self.arith.take_fraction((x2 - x3).0, t));
                    x1 = x1 - Scaled(self.arith.take_fraction((x1 - x2).0, t));
                    if x1 >= 0 {
                        tt = Scaled(((t + 2048) / 4096).0);
                        break 'l40;
                    }
                    if y2 > 0 {
                        y2 = Scaled(0);
                    }
                    tt = Scaled(t.0);
                    t = crossing_point(0, (-y2).0, (-y3).0);
                    if t > 268435456 {
                        break 'l30;
                    }
                    x1 = x1 - Scaled(self.arith.take_fraction((x1 - x2).0, t));
                    x2 = x2 - Scaled(self.arith.take_fraction((x2 - x3).0, t));
                    if (x1 - Scaled(self.arith.take_fraction((x1 - x2).0, t))).0 >= 0 {
                        t = Fraction(
                            (tt
                                - Scaled(self.arith.take_fraction((tt - 268435456).0, t)))
                                .0,
                        );
                        tt = Scaled(((t + 2048) / 4096).0);
                        break 'l40;
                    }
                };
                p = q;
                n += 65536;
            };
            ret = Scaled(-65536);
            return ret;
        };
        ret = n + tt;
        ret
    }

    /// The given cubics `B(w_0,w_1,w_2,w_3;t)` and
    /// `B(z_0,z_1,z_2,z_3;t)` are specified in adjacent knot nodes `(p,link(p))`
    /// and `(pp,link(pp))`, respectively.
    ///
    /// §556
    pub fn cubic_intersection(&mut self, mut p: Pointer, mut pp: Pointer) {
        let mut q: Pointer = Pointer(0);
        let mut qq: Pointer = Pointer(0);
        self.intersections.time_to_go = MAX_PATIENCE;
        self.intersections.max_t = 2;
        q = self.memory.link(p);
        qq = self.memory.link(pp);
        self.moves.bisect_ptr = INT_PACKETS;
        self.moves.set_u1r((self.memory.right_x(p) - self.memory.x_coord(p)).0);
        self.moves.set_u2r((self.memory.left_x(q) - self.memory.right_x(p)).0);
        self.moves.set_u3r((self.memory.x_coord(q) - self.memory.left_x(q)).0);
        if self.moves.stack_1(self.moves.bisect_ptr - 5) < 0 {
            if self.moves.stack_3(self.moves.bisect_ptr - 5) >= 0 {
                if self.moves.stack_2(self.moves.bisect_ptr - 5) < 0 {
                    self.moves
                        .set_stack_min(
                            self.moves.bisect_ptr - 5,
                            self.moves.stack_1(self.moves.bisect_ptr - 5)
                                + self.moves.stack_2(self.moves.bisect_ptr - 5),
                        );
                } else {
                    self.moves
                        .set_stack_min(
                            self.moves.bisect_ptr - 5,
                            self.moves.stack_1(self.moves.bisect_ptr - 5),
                        );
                };
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 5,
                        self.moves.stack_1(self.moves.bisect_ptr - 5)
                            + self.moves.stack_2(self.moves.bisect_ptr - 5)
                            + self.moves.stack_3(self.moves.bisect_ptr - 5),
                    );
                if self.moves.stack_max(self.moves.bisect_ptr - 5) < 0 {
                    self.moves.set_stack_max(self.moves.bisect_ptr - 5, 0);
                }
            } else {
                self.moves
                    .set_stack_min(
                        self.moves.bisect_ptr - 5,
                        self.moves.stack_1(self.moves.bisect_ptr - 5)
                            + self.moves.stack_2(self.moves.bisect_ptr - 5)
                            + self.moves.stack_3(self.moves.bisect_ptr - 5),
                    );
                if self.moves.stack_min(self.moves.bisect_ptr - 5)
                    > self.moves.stack_1(self.moves.bisect_ptr - 5)
                {
                    self.moves
                        .set_stack_min(
                            self.moves.bisect_ptr - 5,
                            self.moves.stack_1(self.moves.bisect_ptr - 5),
                        );
                }
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 5,
                        self.moves.stack_1(self.moves.bisect_ptr - 5)
                            + self.moves.stack_2(self.moves.bisect_ptr - 5),
                    );
                if self.moves.stack_max(self.moves.bisect_ptr - 5) < 0 {
                    self.moves.set_stack_max(self.moves.bisect_ptr - 5, 0);
                }
            };
        } else if self.moves.stack_3(self.moves.bisect_ptr - 5) <= 0 {
            if self.moves.stack_2(self.moves.bisect_ptr - 5) > 0 {
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 5,
                        self.moves.stack_1(self.moves.bisect_ptr - 5)
                            + self.moves.stack_2(self.moves.bisect_ptr - 5),
                    );
            } else {
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 5,
                        self.moves.stack_1(self.moves.bisect_ptr - 5),
                    );
            };
            self.moves
                .set_stack_min(
                    self.moves.bisect_ptr - 5,
                    self.moves.stack_1(self.moves.bisect_ptr - 5)
                        + self.moves.stack_2(self.moves.bisect_ptr - 5)
                        + self.moves.stack_3(self.moves.bisect_ptr - 5),
                );
            if self.moves.stack_min(self.moves.bisect_ptr - 5) > 0 {
                self.moves.set_stack_min(self.moves.bisect_ptr - 5, 0);
            }
        } else {
            self.moves
                .set_stack_max(
                    self.moves.bisect_ptr - 5,
                    self.moves.stack_1(self.moves.bisect_ptr - 5)
                        + self.moves.stack_2(self.moves.bisect_ptr - 5)
                        + self.moves.stack_3(self.moves.bisect_ptr - 5),
                );
            if self.moves.stack_max(self.moves.bisect_ptr - 5)
                < self.moves.stack_1(self.moves.bisect_ptr - 5)
            {
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 5,
                        self.moves.stack_1(self.moves.bisect_ptr - 5),
                    );
            }
            self.moves
                .set_stack_min(
                    self.moves.bisect_ptr - 5,
                    self.moves.stack_1(self.moves.bisect_ptr - 5)
                        + self.moves.stack_2(self.moves.bisect_ptr - 5),
                );
            if self.moves.stack_min(self.moves.bisect_ptr - 5) > 0 {
                self.moves.set_stack_min(self.moves.bisect_ptr - 5, 0);
            }
        };
        self.moves.set_v1r((self.memory.right_y(p) - self.memory.y_coord(p)).0);
        self.moves.set_v2r((self.memory.left_y(q) - self.memory.right_y(p)).0);
        self.moves.set_v3r((self.memory.y_coord(q) - self.memory.left_y(q)).0);
        if self.moves.stack_1(self.moves.bisect_ptr - 10) < 0 {
            if self.moves.stack_3(self.moves.bisect_ptr - 10) >= 0 {
                if self.moves.stack_2(self.moves.bisect_ptr - 10) < 0 {
                    self.moves
                        .set_stack_min(
                            self.moves.bisect_ptr - 10,
                            self.moves.stack_1(self.moves.bisect_ptr - 10)
                                + self.moves.stack_2(self.moves.bisect_ptr - 10),
                        );
                } else {
                    self.moves
                        .set_stack_min(
                            self.moves.bisect_ptr - 10,
                            self.moves.stack_1(self.moves.bisect_ptr - 10),
                        );
                };
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 10,
                        self.moves.stack_1(self.moves.bisect_ptr - 10)
                            + self.moves.stack_2(self.moves.bisect_ptr - 10)
                            + self.moves.stack_3(self.moves.bisect_ptr - 10),
                    );
                if self.moves.stack_max(self.moves.bisect_ptr - 10) < 0 {
                    self.moves.set_stack_max(self.moves.bisect_ptr - 10, 0);
                }
            } else {
                self.moves
                    .set_stack_min(
                        self.moves.bisect_ptr - 10,
                        self.moves.stack_1(self.moves.bisect_ptr - 10)
                            + self.moves.stack_2(self.moves.bisect_ptr - 10)
                            + self.moves.stack_3(self.moves.bisect_ptr - 10),
                    );
                if self.moves.stack_min(self.moves.bisect_ptr - 10)
                    > self.moves.stack_1(self.moves.bisect_ptr - 10)
                {
                    self.moves
                        .set_stack_min(
                            self.moves.bisect_ptr - 10,
                            self.moves.stack_1(self.moves.bisect_ptr - 10),
                        );
                }
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 10,
                        self.moves.stack_1(self.moves.bisect_ptr - 10)
                            + self.moves.stack_2(self.moves.bisect_ptr - 10),
                    );
                if self.moves.stack_max(self.moves.bisect_ptr - 10) < 0 {
                    self.moves.set_stack_max(self.moves.bisect_ptr - 10, 0);
                }
            };
        } else if self.moves.stack_3(self.moves.bisect_ptr - 10) <= 0 {
            if self.moves.stack_2(self.moves.bisect_ptr - 10) > 0 {
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 10,
                        self.moves.stack_1(self.moves.bisect_ptr - 10)
                            + self.moves.stack_2(self.moves.bisect_ptr - 10),
                    );
            } else {
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 10,
                        self.moves.stack_1(self.moves.bisect_ptr - 10),
                    );
            };
            self.moves
                .set_stack_min(
                    self.moves.bisect_ptr - 10,
                    self.moves.stack_1(self.moves.bisect_ptr - 10)
                        + self.moves.stack_2(self.moves.bisect_ptr - 10)
                        + self.moves.stack_3(self.moves.bisect_ptr - 10),
                );
            if self.moves.stack_min(self.moves.bisect_ptr - 10) > 0 {
                self.moves.set_stack_min(self.moves.bisect_ptr - 10, 0);
            }
        } else {
            self.moves
                .set_stack_max(
                    self.moves.bisect_ptr - 10,
                    self.moves.stack_1(self.moves.bisect_ptr - 10)
                        + self.moves.stack_2(self.moves.bisect_ptr - 10)
                        + self.moves.stack_3(self.moves.bisect_ptr - 10),
                );
            if self.moves.stack_max(self.moves.bisect_ptr - 10)
                < self.moves.stack_1(self.moves.bisect_ptr - 10)
            {
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 10,
                        self.moves.stack_1(self.moves.bisect_ptr - 10),
                    );
            }
            self.moves
                .set_stack_min(
                    self.moves.bisect_ptr - 10,
                    self.moves.stack_1(self.moves.bisect_ptr - 10)
                        + self.moves.stack_2(self.moves.bisect_ptr - 10),
                );
            if self.moves.stack_min(self.moves.bisect_ptr - 10) > 0 {
                self.moves.set_stack_min(self.moves.bisect_ptr - 10, 0);
            }
        };
        self.moves.set_x1r((self.memory.right_x(pp) - self.memory.x_coord(pp)).0);
        self.moves.set_x2r((self.memory.left_x(qq) - self.memory.right_x(pp)).0);
        self.moves.set_x3r((self.memory.x_coord(qq) - self.memory.left_x(qq)).0);
        if self.moves.stack_1(self.moves.bisect_ptr - 15) < 0 {
            if self.moves.stack_3(self.moves.bisect_ptr - 15) >= 0 {
                if self.moves.stack_2(self.moves.bisect_ptr - 15) < 0 {
                    self.moves
                        .set_stack_min(
                            self.moves.bisect_ptr - 15,
                            self.moves.stack_1(self.moves.bisect_ptr - 15)
                                + self.moves.stack_2(self.moves.bisect_ptr - 15),
                        );
                } else {
                    self.moves
                        .set_stack_min(
                            self.moves.bisect_ptr - 15,
                            self.moves.stack_1(self.moves.bisect_ptr - 15),
                        );
                };
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 15,
                        self.moves.stack_1(self.moves.bisect_ptr - 15)
                            + self.moves.stack_2(self.moves.bisect_ptr - 15)
                            + self.moves.stack_3(self.moves.bisect_ptr - 15),
                    );
                if self.moves.stack_max(self.moves.bisect_ptr - 15) < 0 {
                    self.moves.set_stack_max(self.moves.bisect_ptr - 15, 0);
                }
            } else {
                self.moves
                    .set_stack_min(
                        self.moves.bisect_ptr - 15,
                        self.moves.stack_1(self.moves.bisect_ptr - 15)
                            + self.moves.stack_2(self.moves.bisect_ptr - 15)
                            + self.moves.stack_3(self.moves.bisect_ptr - 15),
                    );
                if self.moves.stack_min(self.moves.bisect_ptr - 15)
                    > self.moves.stack_1(self.moves.bisect_ptr - 15)
                {
                    self.moves
                        .set_stack_min(
                            self.moves.bisect_ptr - 15,
                            self.moves.stack_1(self.moves.bisect_ptr - 15),
                        );
                }
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 15,
                        self.moves.stack_1(self.moves.bisect_ptr - 15)
                            + self.moves.stack_2(self.moves.bisect_ptr - 15),
                    );
                if self.moves.stack_max(self.moves.bisect_ptr - 15) < 0 {
                    self.moves.set_stack_max(self.moves.bisect_ptr - 15, 0);
                }
            };
        } else if self.moves.stack_3(self.moves.bisect_ptr - 15) <= 0 {
            if self.moves.stack_2(self.moves.bisect_ptr - 15) > 0 {
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 15,
                        self.moves.stack_1(self.moves.bisect_ptr - 15)
                            + self.moves.stack_2(self.moves.bisect_ptr - 15),
                    );
            } else {
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 15,
                        self.moves.stack_1(self.moves.bisect_ptr - 15),
                    );
            };
            self.moves
                .set_stack_min(
                    self.moves.bisect_ptr - 15,
                    self.moves.stack_1(self.moves.bisect_ptr - 15)
                        + self.moves.stack_2(self.moves.bisect_ptr - 15)
                        + self.moves.stack_3(self.moves.bisect_ptr - 15),
                );
            if self.moves.stack_min(self.moves.bisect_ptr - 15) > 0 {
                self.moves.set_stack_min(self.moves.bisect_ptr - 15, 0);
            }
        } else {
            self.moves
                .set_stack_max(
                    self.moves.bisect_ptr - 15,
                    self.moves.stack_1(self.moves.bisect_ptr - 15)
                        + self.moves.stack_2(self.moves.bisect_ptr - 15)
                        + self.moves.stack_3(self.moves.bisect_ptr - 15),
                );
            if self.moves.stack_max(self.moves.bisect_ptr - 15)
                < self.moves.stack_1(self.moves.bisect_ptr - 15)
            {
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 15,
                        self.moves.stack_1(self.moves.bisect_ptr - 15),
                    );
            }
            self.moves
                .set_stack_min(
                    self.moves.bisect_ptr - 15,
                    self.moves.stack_1(self.moves.bisect_ptr - 15)
                        + self.moves.stack_2(self.moves.bisect_ptr - 15),
                );
            if self.moves.stack_min(self.moves.bisect_ptr - 15) > 0 {
                self.moves.set_stack_min(self.moves.bisect_ptr - 15, 0);
            }
        };
        self.moves.set_y1r((self.memory.right_y(pp) - self.memory.y_coord(pp)).0);
        self.moves.set_y2r((self.memory.left_y(qq) - self.memory.right_y(pp)).0);
        self.moves.set_y3r((self.memory.y_coord(qq) - self.memory.left_y(qq)).0);
        if self.moves.stack_1(self.moves.bisect_ptr - 20) < 0 {
            if self.moves.stack_3(self.moves.bisect_ptr - 20) >= 0 {
                if self.moves.stack_2(self.moves.bisect_ptr - 20) < 0 {
                    self.moves
                        .set_stack_min(
                            self.moves.bisect_ptr - 20,
                            self.moves.stack_1(self.moves.bisect_ptr - 20)
                                + self.moves.stack_2(self.moves.bisect_ptr - 20),
                        );
                } else {
                    self.moves
                        .set_stack_min(
                            self.moves.bisect_ptr - 20,
                            self.moves.stack_1(self.moves.bisect_ptr - 20),
                        );
                };
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 20,
                        self.moves.stack_1(self.moves.bisect_ptr - 20)
                            + self.moves.stack_2(self.moves.bisect_ptr - 20)
                            + self.moves.stack_3(self.moves.bisect_ptr - 20),
                    );
                if self.moves.stack_max(self.moves.bisect_ptr - 20) < 0 {
                    self.moves.set_stack_max(self.moves.bisect_ptr - 20, 0);
                }
            } else {
                self.moves
                    .set_stack_min(
                        self.moves.bisect_ptr - 20,
                        self.moves.stack_1(self.moves.bisect_ptr - 20)
                            + self.moves.stack_2(self.moves.bisect_ptr - 20)
                            + self.moves.stack_3(self.moves.bisect_ptr - 20),
                    );
                if self.moves.stack_min(self.moves.bisect_ptr - 20)
                    > self.moves.stack_1(self.moves.bisect_ptr - 20)
                {
                    self.moves
                        .set_stack_min(
                            self.moves.bisect_ptr - 20,
                            self.moves.stack_1(self.moves.bisect_ptr - 20),
                        );
                }
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 20,
                        self.moves.stack_1(self.moves.bisect_ptr - 20)
                            + self.moves.stack_2(self.moves.bisect_ptr - 20),
                    );
                if self.moves.stack_max(self.moves.bisect_ptr - 20) < 0 {
                    self.moves.set_stack_max(self.moves.bisect_ptr - 20, 0);
                }
            };
        } else if self.moves.stack_3(self.moves.bisect_ptr - 20) <= 0 {
            if self.moves.stack_2(self.moves.bisect_ptr - 20) > 0 {
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 20,
                        self.moves.stack_1(self.moves.bisect_ptr - 20)
                            + self.moves.stack_2(self.moves.bisect_ptr - 20),
                    );
            } else {
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 20,
                        self.moves.stack_1(self.moves.bisect_ptr - 20),
                    );
            };
            self.moves
                .set_stack_min(
                    self.moves.bisect_ptr - 20,
                    self.moves.stack_1(self.moves.bisect_ptr - 20)
                        + self.moves.stack_2(self.moves.bisect_ptr - 20)
                        + self.moves.stack_3(self.moves.bisect_ptr - 20),
                );
            if self.moves.stack_min(self.moves.bisect_ptr - 20) > 0 {
                self.moves.set_stack_min(self.moves.bisect_ptr - 20, 0);
            }
        } else {
            self.moves
                .set_stack_max(
                    self.moves.bisect_ptr - 20,
                    self.moves.stack_1(self.moves.bisect_ptr - 20)
                        + self.moves.stack_2(self.moves.bisect_ptr - 20)
                        + self.moves.stack_3(self.moves.bisect_ptr - 20),
                );
            if self.moves.stack_max(self.moves.bisect_ptr - 20)
                < self.moves.stack_1(self.moves.bisect_ptr - 20)
            {
                self.moves
                    .set_stack_max(
                        self.moves.bisect_ptr - 20,
                        self.moves.stack_1(self.moves.bisect_ptr - 20),
                    );
            }
            self.moves
                .set_stack_min(
                    self.moves.bisect_ptr - 20,
                    self.moves.stack_1(self.moves.bisect_ptr - 20)
                        + self.moves.stack_2(self.moves.bisect_ptr - 20),
                );
            if self.moves.stack_min(self.moves.bisect_ptr - 20) > 0 {
                self.moves.set_stack_min(self.moves.bisect_ptr - 20, 0);
            }
        };
        self.intersections.delx = (self.memory.x_coord(p) - self.memory.x_coord(pp)).0;
        self.intersections.dely = (self.memory.y_coord(p) - self.memory.y_coord(pp)).0;
        self.intersections.tol = 0;
        self.intersections.uv = self.moves.bisect_ptr;
        self.intersections.xy = self.moves.bisect_ptr;
        self.intersections.three_l = 0;
        self.intersections.cur_t = 1;
        self.intersections.cur_tt = 1;
        loop {
            'l22_loop: loop {
                if self.intersections.delx - self.intersections.tol
                    <= self.moves.stack_max(self.intersections.xy - 15)
                        - self.moves.stack_min(self.intersections.uv - 5)
                {
                    if self.intersections.delx + self.intersections.tol
                        >= self.moves.stack_min(self.intersections.xy - 15)
                            - self.moves.stack_max(self.intersections.uv - 5)
                    {
                        if self.intersections.dely - self.intersections.tol
                            <= self.moves.stack_max(self.intersections.xy - 20)
                                - self.moves.stack_min(self.intersections.uv - 10)
                        {
                            if self.intersections.dely + self.intersections.tol
                                >= self.moves.stack_min(self.intersections.xy - 20)
                                    - self.moves.stack_max(self.intersections.uv - 10)
                            {
                                if self.intersections.cur_t >= self.intersections.max_t {
                                    if self.intersections.max_t == 131072 {
                                        self.intersections.cur_t = (self.intersections.cur_t + 1)
                                            / 2;
                                        self.intersections.cur_tt = (self.intersections.cur_tt + 1)
                                            / 2;
                                        return;
                                    }
                                    self.intersections.max_t += self.intersections.max_t;
                                    self.intersections.appr_t = self.intersections.cur_t;
                                    self.intersections.appr_tt = self.intersections.cur_tt;
                                }
                                self.moves.set_stack_dx(self.intersections.delx);
                                self.moves.set_stack_dy(self.intersections.dely);
                                self.moves.set_stack_tol(self.intersections.tol);
                                self.moves.set_stack_uv(self.intersections.uv);
                                self.moves.set_stack_xy(self.intersections.xy);
                                self.moves.bisect_ptr += INT_INCREMENT;
                                self.intersections.cur_t += self.intersections.cur_t;
                                self.intersections.cur_tt += self.intersections.cur_tt;
                                self.moves
                                    .set_u1l(self.moves.stack_1(self.intersections.uv - 5));
                                self.moves
                                    .set_u3r(self.moves.stack_3(self.intersections.uv - 5));
                                self.moves
                                    .set_u2l(
                                        (self.moves.u1l()
                                            + self.moves.stack_2(self.intersections.uv - 5)) / 2,
                                    );
                                self.moves
                                    .set_u2r(
                                        (self.moves.u3r()
                                            + self.moves.stack_2(self.intersections.uv - 5)) / 2,
                                    );
                                self.moves
                                    .set_u3l((self.moves.u2l() + self.moves.u2r()) / 2);
                                self.moves.set_u1r(self.moves.u3l());
                                if self.moves.stack_1(self.moves.bisect_ptr - 25) < 0 {
                                    if self.moves.stack_3(self.moves.bisect_ptr - 25) >= 0 {
                                        if self.moves.stack_2(self.moves.bisect_ptr - 25) < 0 {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 25,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 25)
                                                        + self.moves.stack_2(self.moves.bisect_ptr - 25),
                                                );
                                        } else {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 25,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 25),
                                                );
                                        };
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 25,
                                                self.moves.stack_1(self.moves.bisect_ptr - 25)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 25)
                                                    + self.moves.stack_3(self.moves.bisect_ptr - 25),
                                            );
                                        if self.moves.stack_max(self.moves.bisect_ptr - 25) < 0 {
                                            self.moves.set_stack_max(self.moves.bisect_ptr - 25, 0);
                                        }
                                    } else {
                                        self.moves
                                            .set_stack_min(
                                                self.moves.bisect_ptr - 25,
                                                self.moves.stack_1(self.moves.bisect_ptr - 25)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 25)
                                                    + self.moves.stack_3(self.moves.bisect_ptr - 25),
                                            );
                                        if self.moves.stack_min(self.moves.bisect_ptr - 25)
                                            > self.moves.stack_1(self.moves.bisect_ptr - 25)
                                        {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 25,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 25),
                                                );
                                        }
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 25,
                                                self.moves.stack_1(self.moves.bisect_ptr - 25)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 25),
                                            );
                                        if self.moves.stack_max(self.moves.bisect_ptr - 25) < 0 {
                                            self.moves.set_stack_max(self.moves.bisect_ptr - 25, 0);
                                        }
                                    };
                                } else if self.moves.stack_3(self.moves.bisect_ptr - 25)
                                    <= 0
                                {
                                    if self.moves.stack_2(self.moves.bisect_ptr - 25) > 0 {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 25,
                                                self.moves.stack_1(self.moves.bisect_ptr - 25)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 25),
                                            );
                                    } else {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 25,
                                                self.moves.stack_1(self.moves.bisect_ptr - 25),
                                            );
                                    };
                                    self.moves
                                        .set_stack_min(
                                            self.moves.bisect_ptr - 25,
                                            self.moves.stack_1(self.moves.bisect_ptr - 25)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 25)
                                                + self.moves.stack_3(self.moves.bisect_ptr - 25),
                                        );
                                    if self.moves.stack_min(self.moves.bisect_ptr - 25) > 0 {
                                        self.moves.set_stack_min(self.moves.bisect_ptr - 25, 0);
                                    }
                                } else {
                                    self.moves
                                        .set_stack_max(
                                            self.moves.bisect_ptr - 25,
                                            self.moves.stack_1(self.moves.bisect_ptr - 25)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 25)
                                                + self.moves.stack_3(self.moves.bisect_ptr - 25),
                                        );
                                    if self.moves.stack_max(self.moves.bisect_ptr - 25)
                                        < self.moves.stack_1(self.moves.bisect_ptr - 25)
                                    {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 25,
                                                self.moves.stack_1(self.moves.bisect_ptr - 25),
                                            );
                                    }
                                    self.moves
                                        .set_stack_min(
                                            self.moves.bisect_ptr - 25,
                                            self.moves.stack_1(self.moves.bisect_ptr - 25)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 25),
                                        );
                                    if self.moves.stack_min(self.moves.bisect_ptr - 25) > 0 {
                                        self.moves.set_stack_min(self.moves.bisect_ptr - 25, 0);
                                    }
                                };
                                if self.moves.stack_1(self.moves.bisect_ptr - 5) < 0 {
                                    if self.moves.stack_3(self.moves.bisect_ptr - 5) >= 0 {
                                        if self.moves.stack_2(self.moves.bisect_ptr - 5) < 0 {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 5,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 5)
                                                        + self.moves.stack_2(self.moves.bisect_ptr - 5),
                                                );
                                        } else {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 5,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 5),
                                                );
                                        };
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 5,
                                                self.moves.stack_1(self.moves.bisect_ptr - 5)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 5)
                                                    + self.moves.stack_3(self.moves.bisect_ptr - 5),
                                            );
                                        if self.moves.stack_max(self.moves.bisect_ptr - 5) < 0 {
                                            self.moves.set_stack_max(self.moves.bisect_ptr - 5, 0);
                                        }
                                    } else {
                                        self.moves
                                            .set_stack_min(
                                                self.moves.bisect_ptr - 5,
                                                self.moves.stack_1(self.moves.bisect_ptr - 5)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 5)
                                                    + self.moves.stack_3(self.moves.bisect_ptr - 5),
                                            );
                                        if self.moves.stack_min(self.moves.bisect_ptr - 5)
                                            > self.moves.stack_1(self.moves.bisect_ptr - 5)
                                        {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 5,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 5),
                                                );
                                        }
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 5,
                                                self.moves.stack_1(self.moves.bisect_ptr - 5)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 5),
                                            );
                                        if self.moves.stack_max(self.moves.bisect_ptr - 5) < 0 {
                                            self.moves.set_stack_max(self.moves.bisect_ptr - 5, 0);
                                        }
                                    };
                                } else if self.moves.stack_3(self.moves.bisect_ptr - 5) <= 0
                                {
                                    if self.moves.stack_2(self.moves.bisect_ptr - 5) > 0 {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 5,
                                                self.moves.stack_1(self.moves.bisect_ptr - 5)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 5),
                                            );
                                    } else {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 5,
                                                self.moves.stack_1(self.moves.bisect_ptr - 5),
                                            );
                                    };
                                    self.moves
                                        .set_stack_min(
                                            self.moves.bisect_ptr - 5,
                                            self.moves.stack_1(self.moves.bisect_ptr - 5)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 5)
                                                + self.moves.stack_3(self.moves.bisect_ptr - 5),
                                        );
                                    if self.moves.stack_min(self.moves.bisect_ptr - 5) > 0 {
                                        self.moves.set_stack_min(self.moves.bisect_ptr - 5, 0);
                                    }
                                } else {
                                    self.moves
                                        .set_stack_max(
                                            self.moves.bisect_ptr - 5,
                                            self.moves.stack_1(self.moves.bisect_ptr - 5)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 5)
                                                + self.moves.stack_3(self.moves.bisect_ptr - 5),
                                        );
                                    if self.moves.stack_max(self.moves.bisect_ptr - 5)
                                        < self.moves.stack_1(self.moves.bisect_ptr - 5)
                                    {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 5,
                                                self.moves.stack_1(self.moves.bisect_ptr - 5),
                                            );
                                    }
                                    self.moves
                                        .set_stack_min(
                                            self.moves.bisect_ptr - 5,
                                            self.moves.stack_1(self.moves.bisect_ptr - 5)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 5),
                                        );
                                    if self.moves.stack_min(self.moves.bisect_ptr - 5) > 0 {
                                        self.moves.set_stack_min(self.moves.bisect_ptr - 5, 0);
                                    }
                                };
                                self.moves
                                    .set_v1l(self.moves.stack_1(self.intersections.uv - 10));
                                self.moves
                                    .set_v3r(self.moves.stack_3(self.intersections.uv - 10));
                                self.moves
                                    .set_v2l(
                                        (self.moves.v1l()
                                            + self.moves.stack_2(self.intersections.uv - 10)) / 2,
                                    );
                                self.moves
                                    .set_v2r(
                                        (self.moves.v3r()
                                            + self.moves.stack_2(self.intersections.uv - 10)) / 2,
                                    );
                                self.moves
                                    .set_v3l((self.moves.v2l() + self.moves.v2r()) / 2);
                                self.moves.set_v1r(self.moves.v3l());
                                if self.moves.stack_1(self.moves.bisect_ptr - 30) < 0 {
                                    if self.moves.stack_3(self.moves.bisect_ptr - 30) >= 0 {
                                        if self.moves.stack_2(self.moves.bisect_ptr - 30) < 0 {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 30,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 30)
                                                        + self.moves.stack_2(self.moves.bisect_ptr - 30),
                                                );
                                        } else {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 30,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 30),
                                                );
                                        };
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 30,
                                                self.moves.stack_1(self.moves.bisect_ptr - 30)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 30)
                                                    + self.moves.stack_3(self.moves.bisect_ptr - 30),
                                            );
                                        if self.moves.stack_max(self.moves.bisect_ptr - 30) < 0 {
                                            self.moves.set_stack_max(self.moves.bisect_ptr - 30, 0);
                                        }
                                    } else {
                                        self.moves
                                            .set_stack_min(
                                                self.moves.bisect_ptr - 30,
                                                self.moves.stack_1(self.moves.bisect_ptr - 30)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 30)
                                                    + self.moves.stack_3(self.moves.bisect_ptr - 30),
                                            );
                                        if self.moves.stack_min(self.moves.bisect_ptr - 30)
                                            > self.moves.stack_1(self.moves.bisect_ptr - 30)
                                        {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 30,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 30),
                                                );
                                        }
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 30,
                                                self.moves.stack_1(self.moves.bisect_ptr - 30)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 30),
                                            );
                                        if self.moves.stack_max(self.moves.bisect_ptr - 30) < 0 {
                                            self.moves.set_stack_max(self.moves.bisect_ptr - 30, 0);
                                        }
                                    };
                                } else if self.moves.stack_3(self.moves.bisect_ptr - 30)
                                    <= 0
                                {
                                    if self.moves.stack_2(self.moves.bisect_ptr - 30) > 0 {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 30,
                                                self.moves.stack_1(self.moves.bisect_ptr - 30)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 30),
                                            );
                                    } else {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 30,
                                                self.moves.stack_1(self.moves.bisect_ptr - 30),
                                            );
                                    };
                                    self.moves
                                        .set_stack_min(
                                            self.moves.bisect_ptr - 30,
                                            self.moves.stack_1(self.moves.bisect_ptr - 30)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 30)
                                                + self.moves.stack_3(self.moves.bisect_ptr - 30),
                                        );
                                    if self.moves.stack_min(self.moves.bisect_ptr - 30) > 0 {
                                        self.moves.set_stack_min(self.moves.bisect_ptr - 30, 0);
                                    }
                                } else {
                                    self.moves
                                        .set_stack_max(
                                            self.moves.bisect_ptr - 30,
                                            self.moves.stack_1(self.moves.bisect_ptr - 30)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 30)
                                                + self.moves.stack_3(self.moves.bisect_ptr - 30),
                                        );
                                    if self.moves.stack_max(self.moves.bisect_ptr - 30)
                                        < self.moves.stack_1(self.moves.bisect_ptr - 30)
                                    {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 30,
                                                self.moves.stack_1(self.moves.bisect_ptr - 30),
                                            );
                                    }
                                    self.moves
                                        .set_stack_min(
                                            self.moves.bisect_ptr - 30,
                                            self.moves.stack_1(self.moves.bisect_ptr - 30)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 30),
                                        );
                                    if self.moves.stack_min(self.moves.bisect_ptr - 30) > 0 {
                                        self.moves.set_stack_min(self.moves.bisect_ptr - 30, 0);
                                    }
                                };
                                if self.moves.stack_1(self.moves.bisect_ptr - 10) < 0 {
                                    if self.moves.stack_3(self.moves.bisect_ptr - 10) >= 0 {
                                        if self.moves.stack_2(self.moves.bisect_ptr - 10) < 0 {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 10,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 10)
                                                        + self.moves.stack_2(self.moves.bisect_ptr - 10),
                                                );
                                        } else {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 10,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 10),
                                                );
                                        };
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 10,
                                                self.moves.stack_1(self.moves.bisect_ptr - 10)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 10)
                                                    + self.moves.stack_3(self.moves.bisect_ptr - 10),
                                            );
                                        if self.moves.stack_max(self.moves.bisect_ptr - 10) < 0 {
                                            self.moves.set_stack_max(self.moves.bisect_ptr - 10, 0);
                                        }
                                    } else {
                                        self.moves
                                            .set_stack_min(
                                                self.moves.bisect_ptr - 10,
                                                self.moves.stack_1(self.moves.bisect_ptr - 10)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 10)
                                                    + self.moves.stack_3(self.moves.bisect_ptr - 10),
                                            );
                                        if self.moves.stack_min(self.moves.bisect_ptr - 10)
                                            > self.moves.stack_1(self.moves.bisect_ptr - 10)
                                        {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 10,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 10),
                                                );
                                        }
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 10,
                                                self.moves.stack_1(self.moves.bisect_ptr - 10)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 10),
                                            );
                                        if self.moves.stack_max(self.moves.bisect_ptr - 10) < 0 {
                                            self.moves.set_stack_max(self.moves.bisect_ptr - 10, 0);
                                        }
                                    };
                                } else if self.moves.stack_3(self.moves.bisect_ptr - 10)
                                    <= 0
                                {
                                    if self.moves.stack_2(self.moves.bisect_ptr - 10) > 0 {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 10,
                                                self.moves.stack_1(self.moves.bisect_ptr - 10)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 10),
                                            );
                                    } else {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 10,
                                                self.moves.stack_1(self.moves.bisect_ptr - 10),
                                            );
                                    };
                                    self.moves
                                        .set_stack_min(
                                            self.moves.bisect_ptr - 10,
                                            self.moves.stack_1(self.moves.bisect_ptr - 10)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 10)
                                                + self.moves.stack_3(self.moves.bisect_ptr - 10),
                                        );
                                    if self.moves.stack_min(self.moves.bisect_ptr - 10) > 0 {
                                        self.moves.set_stack_min(self.moves.bisect_ptr - 10, 0);
                                    }
                                } else {
                                    self.moves
                                        .set_stack_max(
                                            self.moves.bisect_ptr - 10,
                                            self.moves.stack_1(self.moves.bisect_ptr - 10)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 10)
                                                + self.moves.stack_3(self.moves.bisect_ptr - 10),
                                        );
                                    if self.moves.stack_max(self.moves.bisect_ptr - 10)
                                        < self.moves.stack_1(self.moves.bisect_ptr - 10)
                                    {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 10,
                                                self.moves.stack_1(self.moves.bisect_ptr - 10),
                                            );
                                    }
                                    self.moves
                                        .set_stack_min(
                                            self.moves.bisect_ptr - 10,
                                            self.moves.stack_1(self.moves.bisect_ptr - 10)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 10),
                                        );
                                    if self.moves.stack_min(self.moves.bisect_ptr - 10) > 0 {
                                        self.moves.set_stack_min(self.moves.bisect_ptr - 10, 0);
                                    }
                                };
                                self.moves
                                    .set_x1l(self.moves.stack_1(self.intersections.xy - 15));
                                self.moves
                                    .set_x3r(self.moves.stack_3(self.intersections.xy - 15));
                                self.moves
                                    .set_x2l(
                                        (self.moves.x1l()
                                            + self.moves.stack_2(self.intersections.xy - 15)) / 2,
                                    );
                                self.moves
                                    .set_x2r(
                                        (self.moves.x3r()
                                            + self.moves.stack_2(self.intersections.xy - 15)) / 2,
                                    );
                                self.moves
                                    .set_x3l((self.moves.x2l() + self.moves.x2r()) / 2);
                                self.moves.set_x1r(self.moves.x3l());
                                if self.moves.stack_1(self.moves.bisect_ptr - 35) < 0 {
                                    if self.moves.stack_3(self.moves.bisect_ptr - 35) >= 0 {
                                        if self.moves.stack_2(self.moves.bisect_ptr - 35) < 0 {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 35,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 35)
                                                        + self.moves.stack_2(self.moves.bisect_ptr - 35),
                                                );
                                        } else {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 35,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 35),
                                                );
                                        };
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 35,
                                                self.moves.stack_1(self.moves.bisect_ptr - 35)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 35)
                                                    + self.moves.stack_3(self.moves.bisect_ptr - 35),
                                            );
                                        if self.moves.stack_max(self.moves.bisect_ptr - 35) < 0 {
                                            self.moves.set_stack_max(self.moves.bisect_ptr - 35, 0);
                                        }
                                    } else {
                                        self.moves
                                            .set_stack_min(
                                                self.moves.bisect_ptr - 35,
                                                self.moves.stack_1(self.moves.bisect_ptr - 35)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 35)
                                                    + self.moves.stack_3(self.moves.bisect_ptr - 35),
                                            );
                                        if self.moves.stack_min(self.moves.bisect_ptr - 35)
                                            > self.moves.stack_1(self.moves.bisect_ptr - 35)
                                        {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 35,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 35),
                                                );
                                        }
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 35,
                                                self.moves.stack_1(self.moves.bisect_ptr - 35)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 35),
                                            );
                                        if self.moves.stack_max(self.moves.bisect_ptr - 35) < 0 {
                                            self.moves.set_stack_max(self.moves.bisect_ptr - 35, 0);
                                        }
                                    };
                                } else if self.moves.stack_3(self.moves.bisect_ptr - 35)
                                    <= 0
                                {
                                    if self.moves.stack_2(self.moves.bisect_ptr - 35) > 0 {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 35,
                                                self.moves.stack_1(self.moves.bisect_ptr - 35)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 35),
                                            );
                                    } else {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 35,
                                                self.moves.stack_1(self.moves.bisect_ptr - 35),
                                            );
                                    };
                                    self.moves
                                        .set_stack_min(
                                            self.moves.bisect_ptr - 35,
                                            self.moves.stack_1(self.moves.bisect_ptr - 35)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 35)
                                                + self.moves.stack_3(self.moves.bisect_ptr - 35),
                                        );
                                    if self.moves.stack_min(self.moves.bisect_ptr - 35) > 0 {
                                        self.moves.set_stack_min(self.moves.bisect_ptr - 35, 0);
                                    }
                                } else {
                                    self.moves
                                        .set_stack_max(
                                            self.moves.bisect_ptr - 35,
                                            self.moves.stack_1(self.moves.bisect_ptr - 35)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 35)
                                                + self.moves.stack_3(self.moves.bisect_ptr - 35),
                                        );
                                    if self.moves.stack_max(self.moves.bisect_ptr - 35)
                                        < self.moves.stack_1(self.moves.bisect_ptr - 35)
                                    {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 35,
                                                self.moves.stack_1(self.moves.bisect_ptr - 35),
                                            );
                                    }
                                    self.moves
                                        .set_stack_min(
                                            self.moves.bisect_ptr - 35,
                                            self.moves.stack_1(self.moves.bisect_ptr - 35)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 35),
                                        );
                                    if self.moves.stack_min(self.moves.bisect_ptr - 35) > 0 {
                                        self.moves.set_stack_min(self.moves.bisect_ptr - 35, 0);
                                    }
                                };
                                if self.moves.stack_1(self.moves.bisect_ptr - 15) < 0 {
                                    if self.moves.stack_3(self.moves.bisect_ptr - 15) >= 0 {
                                        if self.moves.stack_2(self.moves.bisect_ptr - 15) < 0 {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 15,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 15)
                                                        + self.moves.stack_2(self.moves.bisect_ptr - 15),
                                                );
                                        } else {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 15,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 15),
                                                );
                                        };
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 15,
                                                self.moves.stack_1(self.moves.bisect_ptr - 15)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 15)
                                                    + self.moves.stack_3(self.moves.bisect_ptr - 15),
                                            );
                                        if self.moves.stack_max(self.moves.bisect_ptr - 15) < 0 {
                                            self.moves.set_stack_max(self.moves.bisect_ptr - 15, 0);
                                        }
                                    } else {
                                        self.moves
                                            .set_stack_min(
                                                self.moves.bisect_ptr - 15,
                                                self.moves.stack_1(self.moves.bisect_ptr - 15)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 15)
                                                    + self.moves.stack_3(self.moves.bisect_ptr - 15),
                                            );
                                        if self.moves.stack_min(self.moves.bisect_ptr - 15)
                                            > self.moves.stack_1(self.moves.bisect_ptr - 15)
                                        {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 15,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 15),
                                                );
                                        }
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 15,
                                                self.moves.stack_1(self.moves.bisect_ptr - 15)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 15),
                                            );
                                        if self.moves.stack_max(self.moves.bisect_ptr - 15) < 0 {
                                            self.moves.set_stack_max(self.moves.bisect_ptr - 15, 0);
                                        }
                                    };
                                } else if self.moves.stack_3(self.moves.bisect_ptr - 15)
                                    <= 0
                                {
                                    if self.moves.stack_2(self.moves.bisect_ptr - 15) > 0 {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 15,
                                                self.moves.stack_1(self.moves.bisect_ptr - 15)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 15),
                                            );
                                    } else {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 15,
                                                self.moves.stack_1(self.moves.bisect_ptr - 15),
                                            );
                                    };
                                    self.moves
                                        .set_stack_min(
                                            self.moves.bisect_ptr - 15,
                                            self.moves.stack_1(self.moves.bisect_ptr - 15)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 15)
                                                + self.moves.stack_3(self.moves.bisect_ptr - 15),
                                        );
                                    if self.moves.stack_min(self.moves.bisect_ptr - 15) > 0 {
                                        self.moves.set_stack_min(self.moves.bisect_ptr - 15, 0);
                                    }
                                } else {
                                    self.moves
                                        .set_stack_max(
                                            self.moves.bisect_ptr - 15,
                                            self.moves.stack_1(self.moves.bisect_ptr - 15)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 15)
                                                + self.moves.stack_3(self.moves.bisect_ptr - 15),
                                        );
                                    if self.moves.stack_max(self.moves.bisect_ptr - 15)
                                        < self.moves.stack_1(self.moves.bisect_ptr - 15)
                                    {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 15,
                                                self.moves.stack_1(self.moves.bisect_ptr - 15),
                                            );
                                    }
                                    self.moves
                                        .set_stack_min(
                                            self.moves.bisect_ptr - 15,
                                            self.moves.stack_1(self.moves.bisect_ptr - 15)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 15),
                                        );
                                    if self.moves.stack_min(self.moves.bisect_ptr - 15) > 0 {
                                        self.moves.set_stack_min(self.moves.bisect_ptr - 15, 0);
                                    }
                                };
                                self.moves
                                    .set_y1l(self.moves.stack_1(self.intersections.xy - 20));
                                self.moves
                                    .set_y3r(self.moves.stack_3(self.intersections.xy - 20));
                                self.moves
                                    .set_y2l(
                                        (self.moves.y1l()
                                            + self.moves.stack_2(self.intersections.xy - 20)) / 2,
                                    );
                                self.moves
                                    .set_y2r(
                                        (self.moves.y3r()
                                            + self.moves.stack_2(self.intersections.xy - 20)) / 2,
                                    );
                                self.moves
                                    .set_y3l((self.moves.y2l() + self.moves.y2r()) / 2);
                                self.moves.set_y1r(self.moves.y3l());
                                if self.moves.stack_1(self.moves.bisect_ptr - 40) < 0 {
                                    if self.moves.stack_3(self.moves.bisect_ptr - 40) >= 0 {
                                        if self.moves.stack_2(self.moves.bisect_ptr - 40) < 0 {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 40,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 40)
                                                        + self.moves.stack_2(self.moves.bisect_ptr - 40),
                                                );
                                        } else {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 40,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 40),
                                                );
                                        };
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 40,
                                                self.moves.stack_1(self.moves.bisect_ptr - 40)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 40)
                                                    + self.moves.stack_3(self.moves.bisect_ptr - 40),
                                            );
                                        if self.moves.stack_max(self.moves.bisect_ptr - 40) < 0 {
                                            self.moves.set_stack_max(self.moves.bisect_ptr - 40, 0);
                                        }
                                    } else {
                                        self.moves
                                            .set_stack_min(
                                                self.moves.bisect_ptr - 40,
                                                self.moves.stack_1(self.moves.bisect_ptr - 40)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 40)
                                                    + self.moves.stack_3(self.moves.bisect_ptr - 40),
                                            );
                                        if self.moves.stack_min(self.moves.bisect_ptr - 40)
                                            > self.moves.stack_1(self.moves.bisect_ptr - 40)
                                        {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 40,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 40),
                                                );
                                        }
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 40,
                                                self.moves.stack_1(self.moves.bisect_ptr - 40)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 40),
                                            );
                                        if self.moves.stack_max(self.moves.bisect_ptr - 40) < 0 {
                                            self.moves.set_stack_max(self.moves.bisect_ptr - 40, 0);
                                        }
                                    };
                                } else if self.moves.stack_3(self.moves.bisect_ptr - 40)
                                    <= 0
                                {
                                    if self.moves.stack_2(self.moves.bisect_ptr - 40) > 0 {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 40,
                                                self.moves.stack_1(self.moves.bisect_ptr - 40)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 40),
                                            );
                                    } else {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 40,
                                                self.moves.stack_1(self.moves.bisect_ptr - 40),
                                            );
                                    };
                                    self.moves
                                        .set_stack_min(
                                            self.moves.bisect_ptr - 40,
                                            self.moves.stack_1(self.moves.bisect_ptr - 40)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 40)
                                                + self.moves.stack_3(self.moves.bisect_ptr - 40),
                                        );
                                    if self.moves.stack_min(self.moves.bisect_ptr - 40) > 0 {
                                        self.moves.set_stack_min(self.moves.bisect_ptr - 40, 0);
                                    }
                                } else {
                                    self.moves
                                        .set_stack_max(
                                            self.moves.bisect_ptr - 40,
                                            self.moves.stack_1(self.moves.bisect_ptr - 40)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 40)
                                                + self.moves.stack_3(self.moves.bisect_ptr - 40),
                                        );
                                    if self.moves.stack_max(self.moves.bisect_ptr - 40)
                                        < self.moves.stack_1(self.moves.bisect_ptr - 40)
                                    {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 40,
                                                self.moves.stack_1(self.moves.bisect_ptr - 40),
                                            );
                                    }
                                    self.moves
                                        .set_stack_min(
                                            self.moves.bisect_ptr - 40,
                                            self.moves.stack_1(self.moves.bisect_ptr - 40)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 40),
                                        );
                                    if self.moves.stack_min(self.moves.bisect_ptr - 40) > 0 {
                                        self.moves.set_stack_min(self.moves.bisect_ptr - 40, 0);
                                    }
                                };
                                if self.moves.stack_1(self.moves.bisect_ptr - 20) < 0 {
                                    if self.moves.stack_3(self.moves.bisect_ptr - 20) >= 0 {
                                        if self.moves.stack_2(self.moves.bisect_ptr - 20) < 0 {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 20,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 20)
                                                        + self.moves.stack_2(self.moves.bisect_ptr - 20),
                                                );
                                        } else {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 20,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 20),
                                                );
                                        };
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 20,
                                                self.moves.stack_1(self.moves.bisect_ptr - 20)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 20)
                                                    + self.moves.stack_3(self.moves.bisect_ptr - 20),
                                            );
                                        if self.moves.stack_max(self.moves.bisect_ptr - 20) < 0 {
                                            self.moves.set_stack_max(self.moves.bisect_ptr - 20, 0);
                                        }
                                    } else {
                                        self.moves
                                            .set_stack_min(
                                                self.moves.bisect_ptr - 20,
                                                self.moves.stack_1(self.moves.bisect_ptr - 20)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 20)
                                                    + self.moves.stack_3(self.moves.bisect_ptr - 20),
                                            );
                                        if self.moves.stack_min(self.moves.bisect_ptr - 20)
                                            > self.moves.stack_1(self.moves.bisect_ptr - 20)
                                        {
                                            self.moves
                                                .set_stack_min(
                                                    self.moves.bisect_ptr - 20,
                                                    self.moves.stack_1(self.moves.bisect_ptr - 20),
                                                );
                                        }
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 20,
                                                self.moves.stack_1(self.moves.bisect_ptr - 20)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 20),
                                            );
                                        if self.moves.stack_max(self.moves.bisect_ptr - 20) < 0 {
                                            self.moves.set_stack_max(self.moves.bisect_ptr - 20, 0);
                                        }
                                    };
                                } else if self.moves.stack_3(self.moves.bisect_ptr - 20)
                                    <= 0
                                {
                                    if self.moves.stack_2(self.moves.bisect_ptr - 20) > 0 {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 20,
                                                self.moves.stack_1(self.moves.bisect_ptr - 20)
                                                    + self.moves.stack_2(self.moves.bisect_ptr - 20),
                                            );
                                    } else {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 20,
                                                self.moves.stack_1(self.moves.bisect_ptr - 20),
                                            );
                                    };
                                    self.moves
                                        .set_stack_min(
                                            self.moves.bisect_ptr - 20,
                                            self.moves.stack_1(self.moves.bisect_ptr - 20)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 20)
                                                + self.moves.stack_3(self.moves.bisect_ptr - 20),
                                        );
                                    if self.moves.stack_min(self.moves.bisect_ptr - 20) > 0 {
                                        self.moves.set_stack_min(self.moves.bisect_ptr - 20, 0);
                                    }
                                } else {
                                    self.moves
                                        .set_stack_max(
                                            self.moves.bisect_ptr - 20,
                                            self.moves.stack_1(self.moves.bisect_ptr - 20)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 20)
                                                + self.moves.stack_3(self.moves.bisect_ptr - 20),
                                        );
                                    if self.moves.stack_max(self.moves.bisect_ptr - 20)
                                        < self.moves.stack_1(self.moves.bisect_ptr - 20)
                                    {
                                        self.moves
                                            .set_stack_max(
                                                self.moves.bisect_ptr - 20,
                                                self.moves.stack_1(self.moves.bisect_ptr - 20),
                                            );
                                    }
                                    self.moves
                                        .set_stack_min(
                                            self.moves.bisect_ptr - 20,
                                            self.moves.stack_1(self.moves.bisect_ptr - 20)
                                                + self.moves.stack_2(self.moves.bisect_ptr - 20),
                                        );
                                    if self.moves.stack_min(self.moves.bisect_ptr - 20) > 0 {
                                        self.moves.set_stack_min(self.moves.bisect_ptr - 20, 0);
                                    }
                                };
                                self.intersections.uv = self.moves.bisect_ptr - INT_PACKETS;
                                self.intersections.xy = self.moves.bisect_ptr - INT_PACKETS;
                                self.intersections.delx += self.intersections.delx;
                                self.intersections.dely += self.intersections.dely;
                                self.intersections.tol = self.intersections.tol
                                    - self.intersections.three_l + self.intersections.tol_step;
                                self.intersections.tol += self.intersections.tol;
                                self.intersections.three_l += self.intersections.tol_step;
                                continue 'l22_loop;
                            }
                        }
                    }
                }
                if self.intersections.time_to_go > 0 {
                    self.intersections.time_to_go -= 1;
                } else {
                    while self.intersections.appr_t < 65536 {
                        self.intersections.appr_t += self.intersections.appr_t;
                        self.intersections.appr_tt += self.intersections.appr_tt;
                    }
                    self.intersections.cur_t = self.intersections.appr_t;
                    self.intersections.cur_tt = self.intersections.appr_tt;
                    return;
                };
                break 'l22_loop;
            };
            'l45_loop: loop {
                if odd(self.intersections.cur_tt) {
                    if odd(self.intersections.cur_t) {
                        self.intersections.cur_t = self.intersections.cur_t / 2;
                        self.intersections.cur_tt = self.intersections.cur_tt / 2;
                        if self.intersections.cur_t == 0 {
                            return;
                        }
                        self.moves.bisect_ptr -= INT_INCREMENT;
                        self.intersections.three_l -= self.intersections.tol_step;
                        self.intersections.delx = self.moves.stack_dx();
                        self.intersections.dely = self.moves.stack_dy();
                        self.intersections.tol = self.moves.stack_tol();
                        self.intersections.uv = self.moves.stack_uv();
                        self.intersections.xy = self.moves.stack_xy();
                        continue 'l45_loop;
                    } else {
                        self.intersections.cur_t += 1;
                        self.intersections.delx = self.intersections.delx
                            + self.moves.stack_1(self.intersections.uv - 5)
                            + self.moves.stack_2(self.intersections.uv - 5)
                            + self.moves.stack_3(self.intersections.uv - 5);
                        self.intersections.dely = self.intersections.dely
                            + self.moves.stack_1(self.intersections.uv - 10)
                            + self.moves.stack_2(self.intersections.uv - 10)
                            + self.moves.stack_3(self.intersections.uv - 10);
                        self.intersections.uv += INT_PACKETS;
                        self.intersections.cur_tt -= 1;
                        self.intersections.xy -= INT_PACKETS;
                        self.intersections.delx = self.intersections.delx
                            + self.moves.stack_1(self.intersections.xy - 15)
                            + self.moves.stack_2(self.intersections.xy - 15)
                            + self.moves.stack_3(self.intersections.xy - 15);
                        self.intersections.dely = self.intersections.dely
                            + self.moves.stack_1(self.intersections.xy - 20)
                            + self.moves.stack_2(self.intersections.xy - 20)
                            + self.moves.stack_3(self.intersections.xy - 20);
                    };
                } else {
                    self.intersections.cur_tt += 1;
                    self.intersections.tol += self.intersections.three_l;
                    self.intersections.delx = self.intersections.delx
                        - self.moves.stack_1(self.intersections.xy - 15)
                        - self.moves.stack_2(self.intersections.xy - 15)
                        - self.moves.stack_3(self.intersections.xy - 15);
                    self.intersections.dely = self.intersections.dely
                        - self.moves.stack_1(self.intersections.xy - 20)
                        - self.moves.stack_2(self.intersections.xy - 20)
                        - self.moves.stack_3(self.intersections.xy - 20);
                    self.intersections.xy += INT_PACKETS;
                };
                break 'l45_loop;
            };
        };
    }

    /// The `path_intersection` procedure is much simpler.
    /// It invokes [`cubic_intersection`] in lexicographic order until finding a
    /// pair of cubics that intersect. The final intersection times are placed in
    /// [`cur_t`] and [`cur_tt`].
    ///
    /// §562
    ///
    /// [`cubic_intersection`]: crate::Mf::cubic_intersection
    /// [`cur_t`]: field@crate::paths::intersections::Intersections::cur_t
    /// [`cur_tt`]: field@crate::paths::intersections::Intersections::cur_tt
    pub fn path_intersection(&mut self, mut h: Pointer, mut hh: Pointer) {
        let mut p: Pointer = Pointer(0);
        let mut pp: Pointer = Pointer(0);
        let mut n: i32 = 0;
        let mut nn: i32 = 0;
        if self.memory.right_type(h) == ENDPOINT {
            self.memory.set_right_x(h, self.memory.x_coord(h));
            self.memory.set_left_x(h, self.memory.x_coord(h));
            self.memory.set_right_y(h, self.memory.y_coord(h));
            self.memory.set_left_y(h, self.memory.y_coord(h));
            self.memory.set_right_type(h, EXPLICIT);
        }
        if self.memory.right_type(hh) == ENDPOINT {
            self.memory.set_right_x(hh, self.memory.x_coord(hh));
            self.memory.set_left_x(hh, self.memory.x_coord(hh));
            self.memory.set_right_y(hh, self.memory.y_coord(hh));
            self.memory.set_left_y(hh, self.memory.y_coord(hh));
            self.memory.set_right_type(hh, EXPLICIT);
        }
        self.intersections.tol_step = 0;
        loop {
            n = -65536;
            p = h;
            loop {
                if self.memory.right_type(p) != ENDPOINT {
                    nn = -65536;
                    pp = hh;
                    loop {
                        if self.memory.right_type(pp) != ENDPOINT {
                            self.cubic_intersection(p, pp);
                            if self.intersections.cur_t > 0 {
                                self.intersections.cur_t += n;
                                self.intersections.cur_tt += nn;
                                return;
                            }
                        }
                        nn += 65536;
                        pp = self.memory.link(pp);
                        if pp == hh {
                            break;
                        }
                    };
                }
                n += 65536;
                p = self.memory.link(p);
                if p == h {
                    break;
                }
            };
            self.intersections.tol_step += 3;
            if self.intersections.tol_step > 3 {
                break;
            }
        };
        self.intersections.cur_t = -65536;
        self.intersections.cur_tt = -65536;
    }
}
