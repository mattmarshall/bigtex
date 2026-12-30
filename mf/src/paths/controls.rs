//! Choosing control points.
//!
//! Methods of [`Mf`]:
//!
//! - [`set_controls`](crate::Mf::set_controls)
//! - [`solve_choices`](crate::Mf::solve_choices): Our immediate problem is to get the ball rolling by setting up the first equation or by realizing that no equations are needed, and to fit this initialization into a framework suitable for the overall computation.
//! - [`make_choices`](crate::Mf::make_choices): Now we must actually delve into one of METAFONT’s more difficult routines, the `make_choices` procedure that chooses angles and control points for the splines of a curve when the user has not specified them explicitly.
//!
//! # Choosing control points
//!
//! Part 18 of the book, §269 to §302.
//!
//! ## §271
//!
//! Two knots in a row with the same coordinates will always be joined
//! by an explicit “curve” whose control points are identical with the
//! knots.
//!
//! ## §272
//!
//! If there are no breakpoints, it is necessary to compute the direction
//! angles around an entire cycle. In this case the [`left_type`] of the first
//! node is temporarily changed to [`end_cycle`].
//!
//! ## §273
//!
//! If `right_type(p)<given` and `q=link(p)`, we must have
//! `right_type(p)=left_type(q)=explicit` or [`endpoint`].
//!
//! ## §274
//!
//! Before we can go further into the way choices are made, we need to
//! consider the underlying theory. The basic ideas implemented in [`make_choices`]
//! are due to John Hobby, who introduced the notion of “mock curvature”
//! at a knot. Angles are chosen so that they preserve mock curvature when
//! a knot is passed, and this has been found to produce excellent results.
//!
//! It is convenient to introduce some notations that simplify the necessary
//! formulas. Let `d_(k,k+1)=|z_(k+1)-z_k|` be the (nonzero) distance
//! between knots `k` and `k+1`; and let
//!
//! ~~~text
//! (z_(k+1)-z_k)/(z_k-z_(k-1))=(d_(k,k+1))/(d_(k-1,k))e^(iψ_k)
//! ~~~
//!
//! so that a polygonal line from `z_(k-1)` to `z_k` to `z_(k+1)` turns left
//! through an angle of `ψ_k`. We assume that `|ψ_k|≤180^∘`.
//! The control points for the spline from `z_k` to `z_(k+1)` will be denoted by
//!
//! ~~~text
//! \eqalign{z_k^+&=z_k+
//!   \textstyle{1\over3}\rho_k e^{i\theta_k}(z\k-z_k),\cr
//!  z\k^-&=z\k-
//!   \textstyle{1\over3}\sigma\k e^{-i\phi\k}(z\k-z_k),\cr}
//! ~~~
//!
//! where `ρ_k` and `σ_(k+1)` are nonnegative “velocity ratios” at the
//! beginning and end of the curve, while `θ_k` and `φ_(k+1)` are the
//! corresponding “offset angles.” These angles satisfy the condition
//!
//! ~~~text
//! \theta_k+\phi_k+\psi_k=0,\eqno(*)
//! ~~~
//!
//! whenever the curve leaves an intermediate knot `k` in the direction that
//! it enters.
//!
//! ## §275
//!
//! ~~~text
//! Let $\alpha_k$ and $\beta\k$ be the reciprocals of the ``tension'' of
//! the curve at its beginning and ending points. This means that
//! $\rho_k=\alpha_k f(\theta_k,\phi\k)$ and $\sigma\k=\beta\k f(\phi\k,\theta_k)$,
//! where $f(\theta,\phi)$ is \MF's standard velocity function defined in
//! the |velocity| subroutine. The cubic spline $B(z_k^{\phantom+},z_k^+,
//! z\k^-,z\k^{\phantom+};t)$
//! has curvature
//! $${2\sigma\k\sin(\theta_k+\phi\k)-6\sin\theta_k\over\rho_k^2d_{k,k+1}}
//! \qquad{\rm and}\qquad
//! {2\rho_k\sin(\theta_k+\phi\k)-6\sin\phi\k\over\sigma\k^2d_{k,k+1}}$$
//! at |t=0| and |t=1|, respectively. The mock curvature is the linear
//! approximation to this true curvature that arises in the limit for
//! small $\theta_k$ and~$\phi\k$, if second-order terms are discarded.
//! The standard velocity function satisfies
//! $$f(\theta,\phi)=1+O(\theta^2+\theta\phi+\phi^2);$$
//! hence the mock curvatures are respectively
//! $${2\beta\k(\theta_k+\phi\k)-6\theta_k\over\alpha_k^2d_{k,k+1}}
//! \qquad{\rm and}\qquad
//! {2\alpha_k(\theta_k+\phi\k)-6\phi\k\over\beta\k^2d_{k,k+1}}.\eqno(**)$$
//! ~~~
//!
//! ## §276
//!
//! The turning angles `ψ_k` are given, and equation `(*)` above
//! determines `φ_k` when `θ_k` is known, so the task of
//! angle selection is essentially to choose appropriate values for each
//! `θ_k`. When equation `(*)` is used to eliminate `φ` variables
//! from `(**)`, we obtain a system of linear equations of the form
//!
//! ~~~text
//! A_kθ_(k-1)+(B_k+C_k)θ_k+D_kθ_(k+1)=-B_kψ_k-D_kψ_(k+1),
//! ~~~
//!
//! where
//!
//! ~~~text
//! A_k=(α_(k-1))/(β_k^2d_(k-1,k)),
//!     B_k=(3-α_(k-1))/(β_k^2d_(k-1,k)),
//!     C_k=(3-β_(k+1))/(α_k^2d_(k,k+1)),
//!     D_k=(β_(k+1))/(α_k^2d_(k,k+1)).
//! ~~~
//!
//! The tensions are always `3/4` or more, hence each `α` and `β`
//! will be at most `4/3`. It follows that `B_k≥5/4A_k` and
//! `C_k≥5/4D_k`; hence the equations are diagonally dominant;
//! hence they have a unique solution. Moreover, in most cases the tensions
//! are equal to 1, so that `B_k=2A_k` and `C_k=2D_k`. This makes the
//! solution numerically stable, and there is an exponential damping
//! effect: The data at knot `k±j` affects the angle at knot `k` by
//! a factor of `O(2^(-j))`.
//!
//! ## §277
//!
//! However, we still must consider the angles at the starting and ending
//! knots of a non-cyclic path. These angles might be given explicitly, or
//! they might be specified implicitly in terms of an amount of “curl.”
//!
//! Let’s assume that angles need to be determined for a non-cyclic path
//! starting at `z_0` and ending at `z_n`. Then equations of the form
//!
//! ~~~text
//! A_kθ_(k-1)+(B_k+C_k)θ_k+D_kθ_(k+1)=R_k
//! ~~~
//!
//! have been given for `0<k<n`, and it will be convenient to introduce
//! equations of the same form for `k=0` and `k=n`, where
//!
//! ~~~text
//! A_0=B_0=C_n=D_n=0.
//! ~~~
//!
//! If `θ_0` is supposed to have a given value `E_0`, we simply
//! define `C_0=1`, `D_0=0`, and `R_0=E_0`. Otherwise a curl
//! parameter, `γ_0`, has been specified at `z_0`; this means
//! that the mock curvature at `z_0` should be `γ_0` times the
//! mock curvature at `z_1`; i.e.,
//!
//! ~~~text
//! (2β_1(θ_0+φ_1)-6θ_0)/(α_0^2d_01)
//! =γ_0(2α_0(θ_0+φ_1)-6φ_1)/(β_1^2d_01).
//! ~~~
//!
//! This equation simplifies to
//!
//! ~~~text
//! (α_0χ_0+3-β_1)θ_0+
//!  ((3-α_0)χ_0+β_1)θ_1=
//!  -((3-α_0)χ_0+β_1)ψ_1,
//! ~~~
//!
//! where `χ_0=α_0^2γ_0/β_1^2`; so we can set `C_0= χ_0α_0+3-β_1`, `D_0=(3-α_0)χ_0+β_1`, `R_0=-D_0ψ_1`.
//! It can be shown that `C_0>0` and `C_0B_1-A_1D_0>0` when `γ_0≥0`,
//! hence the linear equations remain nonsingular.
//!
//! Similar considerations apply at the right end, when the final angle `φ_n`
//! may or may not need to be determined. It is convenient to let `ψ_n=0`,
//! hence `θ_n=-φ_n`. We either have an explicit equation `θ_n=E_n`,
//! or we have
//!
//! ~~~text
//! ((3-β_n)χ_n+α_(n-1))θ_(n-1)+
//! (β_nχ_n+3-α_(n-1))θ_n=0,    χ_n=(β_n^2γ_n)/(α_(n-1)^2).
//! ~~~
//!
//! When [`make_choices`] chooses angles, it must compute the coefficients of
//! these linear equations, then solve the equations. To compute the coefficients,
//! it is necessary to compute arctangents of the given turning angles `ψ_k`.
//! When the equations are solved, the chosen directions `θ_k` are put
//! back into the form of control points by essentially computing sines and
//! cosines.
//!
//! ## §278
//!
//! OK, we are ready to make the hard choices of [`make_choices`].
//! Most of the work is relegated to an auxiliary procedure
//! called [`solve_choices`], which has been introduced to keep
//! [`make_choices`] from being extremely long.
//!
//! ## §279
//!
//! It’s convenient to precompute quantities that will be needed several
//! times later. The values of `delta_x[k]` and `delta_y[k]` will be the
//! coordinates of `z_(k+1)-z_k`, and the magnitude of this vector will be
//! `delta[k]=`. The path angle `ψ_k` between `z_k-z_(k-1)`
//! and `z_(k+1)-z_k` will be stored in `psi[k]`.
//!
//! ## §282
//!
//! When we get to this point of the code, [`right_type(p)`] is either
//! [`given`] or [`curl`] or [`open`]. If it is [`open`], we must have
//! `left_type(p)=end_cycle` or `left_type(p)=explicit`. In the latter
//! case, the [`open`] type is converted to [`given`]; however, if the
//! velocity coming into this knot is zero, the [`open`] type is
//! converted to a [`curl`], since we don’t know the incoming direction.
//!
//! Similarly, [`left_type(q)`] is either [`given`] or [`curl`] or [`open`] or
//! [`end_cycle`]. The [`open`] possibility is reduced either to [`given`] or to [`curl`].
//!
//! ## §283
//!
//! Linear equations need to be solved whenever `n>1`; and also when `n=1`
//! and exactly one of the breakpoints involves a curl. The simplest case occurs
//! when `n=1` and there is a curl at both breakpoints; then we simply draw
//! a straight line.
//!
//! But before coding up the simple cases, we might as well face the general case,
//! since we must deal with it sooner or later, and since the general case
//! is likely to give some insight into the way simple cases can be handled best.
//!
//! When there is no cycle, the linear equations to be solved form a tri-diagonal
//! system, and we can apply the standard technique of Gaussian elimination
//! to convert that system to a sequence of equations of the form
//!
//! ~~~text
//! θ_0+u_0θ_1=v_0,  θ_1+u_1θ_2=v_1,  …,  θ_(n-1)+u_(n-1)θ_n=v_(n-1),  θ_n=v_n.
//! ~~~
//!
//! It is possible to do this diagonalization while generating the equations.
//! Once `θ_n` is known, it is easy to determine `θ_(n-1)`, …,
//! `θ_1`, `θ_0`; thus, the equations will be solved.
//!
//! The procedure is slightly more complex when there is a cycle, but the
//! basic idea will be nearly the same. In the cyclic case the right-hand
//! sides will be `v_k+w_kθ_0` instead of simply `v_k`, and we will start
//! the process off with `u_0=v_0=0`, `w_0=1`. The final equation will be not
//! `θ_n=v_n` but `θ_n+u_nθ_1=v_n+w_nθ_0`; an appropriate
//! ending routine will take account of the fact that `θ_n=θ_0` and
//! eliminate the `w`’s from the system, after which the solution can be
//! obtained as before.
//!
//! When `u_k`, `v_k`, and `w_k` are being computed, the three pointer
//! variables `r`, `s`, `t` will point respectively to knots `k-1`, `k`,
//! and `k+1`. The `u`’s and `w`’s are scaled by `2^28`, i.e., they are
//! of type [`fraction`]; the `θ`’s and `v`’s are of type `angle`.
//!
//! ## §285
//!
//! On the first time through the loop, we have `k=0` and `r` is not yet
//! defined. The first linear equation, if any, will have `A_0=B_0=0`.
//!
//! ## §286
//!
//! The general equation that specifies equality of mock curvature at `z_k` is
//!
//! ~~~text
//! A_kθ_(k-1)+(B_k+C_k)θ_k+D_kθ_(k+1)=-B_kψ_k-D_kψ_(k+1),
//! ~~~
//!
//! as derived above. We want to combine this with the already-derived equation
//! `θ_(k-1)+u_(k-1)θ_k=v_(k-1)+w_(k-1)θ_0` in order to obtain
//! a new equation
//! `θ_k+u_kθ_(k+1)=v_k+w_kθ_0`. This can be done by dividing the
//! equation
//!
//! ~~~text
//! (B_k-u_(k-1)A_k+C_k)θ_k+D_kθ_(k+1)=-B_kψ_k-D_kψ_(k+1)-A_kv_(k-1)
//!     -A_kw_(k-1)θ_0
//! ~~~
//!
//! by `B_k-u_(k-1)A_k+C_k`. The trick is to do this carefully with
//! fixed-point arithmetic, avoiding the chance of overflow while retaining
//! suitable precision.
//!
//! The calculations will be performed in several registers that
//! provide temporary storage for intermediate quantities.
//!
//! ## §288
//!
//! Since tension values are never less than 3/4, the values `aa` and
//! `bb` computed here are never more than 4/5.
//!
//! ## §289
//!
//! The ratio to be calculated in this step can be written in the form
//!
//! ~~~text
//! (β_k^2·ee)/(β_k^2·ee+α_k^2·cc·dd,)
//! ~~~
//!
//! because of the quantities just calculated. The values of `dd` and `ee`
//! will not be needed after this step has been performed.
//!
//! ## §290
//!
//! The value of `u_(k-1)` will be `<=1` except when `k=1` and the previous
//! equation was specified by a curl. In that case we must use a special
//! method of computation to prevent overflow.
//!
//! Fortunately, the calculations turn out to be even simpler in this “hard”
//! case. The curl equation makes `w_0=0` and `v_0=-u_0ψ_1`, hence
//! `-B_1ψ_1-A_1v_0=-(B_1-u_0A_1)ψ_1=-cc·B_1ψ_1`.
//!
//! ## §291
//!
//! When a complete cycle has been traversed, we have `θ_k+u_kθ_(k+1)= v_k+w_kθ_0`, for `1<=k<=n`. We would like to determine the value of
//! `θ_n` and reduce the system to the form `θ_k+u_kθ_(k+1)=v_k`
//! for `0<=k<n`, so that the cyclic case can be finished up just as if there
//! were no cycle.
//!
//! The idea in the following code is to observe that
//!
//! ~~~text
//! \eqalign{\theta_n&=v_n+w_n\theta_0-u_n\theta_1=\cdots\cr
//! &=v_n+w_n\theta_0-u_n\bigl(v_1+w_1\theta_0-u_1(v_2+\cdots
//!   -u_{n-2}(v_{n-1}+w_{n-1}\theta_0-u_{n-1}\theta_0)\ldots{})\bigr),\cr}
//! ~~~
//!
//! so we can solve for `θ_n=θ_0`.
//!
//! ## §297
//!
//! We’re in the home stretch now.
//!
//! ## §298
//!
//! The [`set_controls`] routine actually puts the control points into
//! a pair of consecutive nodes `p` and `q`. Global variables are used to
//! record the values of `sin θ`, `cos θ`, `sin φ`, and
//! `cos φ` needed in this calculation.
//!
//! ## §300
//!
//! The boundedness conditions `rr≤sin φ /sin (θ+φ)` and
//! `ss≤sin θ /sin (θ+φ)` are to be enforced if `sin θ`,
//! `sin φ`, and `sin (θ+φ)` all have the same sign. Otherwise
//! there is no “bounding triangle.”
//!
//! ## §301
//!
//! Only the simple cases remain to be handled.
//!
//! [`curl`]: crate::paths::CURL
//! [`end_cycle`]: crate::paths::controls::END_CYCLE
//! [`endpoint`]: crate::paths::ENDPOINT
//! [`fraction`]: crate::arith::Fraction
//! [`given`]: crate::paths::GIVEN
//! [`left_type`]: crate::memory::Memory::left_type
//! [`left_type(q)`]: crate::memory::Memory::left_type
//! [`make_choices`]: crate::Mf::make_choices
//! [`open`]: crate::paths::OPEN
//! [`right_type(p)`]: crate::memory::Memory::right_type
//! [`set_controls`]: crate::Mf::set_controls
//! [`solve_choices`]: crate::Mf::solve_choices

use crate::Mf;
use crate::config::PATH_SIZE;
use crate::arith::{Arithmetic, Fraction, Scaled, ab_vs_cd};
use crate::errors::ERROR_STOP_MODE;
use crate::memory::Pointer;
use crate::paths::{CURL, EXPLICIT, GIVEN, OPEN, RightType};
use pascal_rt::boxed;

/// §272
pub const END_CYCLE: RightType = RightType(5);

/// Choosing control points.
pub struct ControlPoints {
    /// Knot differences.
    ///
    /// §279
    pub delta_x: Box<[Scaled]>,
    /// Knot differences.
    ///
    /// §279
    pub delta_y: Box<[Scaled]>,
    /// Knot differences.
    ///
    /// §279
    pub delta: Box<[Scaled]>,
    /// Turning angles.
    ///
    /// §279
    pub psi: Box<[i32]>,
    /// Values of `θ_k`.
    ///
    /// §283
    pub theta: Box<[i32]>,
    /// Values of `u_k`.
    ///
    /// §283
    pub uu: Box<[Fraction]>,
    /// Values of `v_k`.
    ///
    /// §283
    pub vv: Box<[i32]>,
    /// Values of `w_k`.
    ///
    /// §283
    pub ww: Box<[Fraction]>,
    /// Sines and cosines.
    ///
    /// §298
    pub st: Fraction,
    /// Sines and cosines.
    ///
    /// §298
    pub ct: Fraction,
    /// Sines and cosines.
    ///
    /// §298
    pub sf: Fraction,
    /// Sines and cosines.
    ///
    /// §298
    pub cf: Fraction,
}

impl Default for ControlPoints {
    fn default() -> Self {
        ControlPoints {
            delta_x: boxed(301),
            delta_y: boxed(301),
            delta: boxed(301),
            psi: boxed(300),
            theta: boxed(301),
            uu: boxed(301),
            vv: boxed(301),
            ww: boxed(301),
            st: Fraction(0),
            ct: Fraction(0),
            sf: Fraction(0),
            cf: Fraction(0),
        }
    }
}

impl Arithmetic {
    /// The `curl_ratio` subroutine has three arguments, which our previous notation
    /// encourages us to call `γ`, `α^(-1)`, and `β^(-1)`. It is
    /// a somewhat tedious program to calculate
    ///
    /// ~~~text
    /// ((3-α)α^2γ+β^3)/(α^3γ+(3-β)β^2),
    /// ~~~
    ///
    /// with the result reduced to 4 if it exceeds 4. (This reduction of curl
    /// is necessary only if the curl and tension are both large.)
    /// The values of `α` and `β` will be at most 4/3.
    ///
    /// §296
    pub fn curl_ratio(
        &mut self,
        mut gamma: Scaled,
        mut a_tension: Scaled,
        mut b_tension: Scaled,
    ) -> Fraction {
        let mut ret: Fraction = Fraction(0);
        let mut alpha: Fraction = Fraction(0);
        let mut beta: Fraction = Fraction(0);
        let mut num: Fraction = Fraction(0);
        let mut denom: Fraction = Fraction(0);
        let mut ff: Fraction = Fraction(0);
        alpha = self.make_fraction(65536, a_tension.0);
        beta = self.make_fraction(65536, b_tension.0);
        if alpha <= beta {
            ff = self.make_fraction(alpha.0, beta.0);
            ff = Fraction(self.take_fraction(ff.0, ff));
            gamma = Scaled(self.take_fraction(gamma.0, ff));
            beta = beta / 4096;
            denom = Fraction(self.take_fraction(gamma.0, alpha) + 196608) - beta;
            num = Fraction(self.take_fraction(gamma.0, 805306368 - alpha)) + beta;
        } else {
            ff = self.make_fraction(beta.0, alpha.0);
            ff = Fraction(self.take_fraction(ff.0, ff));
            beta = Fraction(self.take_fraction(beta.0, ff) / 4096);
            denom = Fraction(self.take_fraction(gamma.0, alpha)) + ff / 1365 - beta;
            num = Fraction(self.take_fraction(gamma.0, 805306368 - alpha)) + beta;
        };
        if num >= denom + denom + denom + denom {
            ret = Fraction(1073741824);
        } else {
            ret = self.make_fraction(num.0, denom.0);
        };
        ret
    }
}

/// # Choosing control points
///
/// See [`paths::controls`](crate::paths::controls).
impl Mf {
    /// §299
    pub fn set_controls(&mut self, mut p: Pointer, mut q: Pointer, mut k: i32) {
        let mut rr: Fraction = Fraction(0);
        let mut ss: Fraction = Fraction(0);
        let mut lt: Scaled = Scaled(0);
        let mut rt: Scaled = Scaled(0);
        let mut sine: Fraction = Fraction(0);
        lt = (self.memory.left_y(q)).abs();
        rt = (self.memory.right_y(p)).abs();
        rr = self
            .arith
            .velocity(
                self.controls.st,
                self.controls.ct,
                self.controls.sf,
                self.controls.cf,
                rt,
            );
        ss = self
            .arith
            .velocity(
                self.controls.sf,
                self.controls.cf,
                self.controls.st,
                self.controls.ct,
                lt,
            );
        if self.memory.right_y(p) < 0 || self.memory.left_y(q) < 0 {
            if self.controls.st >= 0 && self.controls.sf >= 0
                || self.controls.st <= 0 && self.controls.sf <= 0
            {
                sine = Fraction(
                    self
                        .arith
                        .take_fraction((self.controls.st).abs().0, self.controls.cf)
                        + self
                            .arith
                            .take_fraction((self.controls.sf).abs().0, self.controls.ct),
                );
                if sine > 0 {
                    sine = Fraction(
                        self.arith.take_fraction(sine.0, Fraction(268500992)),
                    );
                    if self.memory.right_y(p) < 0 {
                        if ab_vs_cd((self.controls.sf).abs().0, 268435456, rr.0, sine.0)
                            < 0
                        {
                            rr = self
                                .arith
                                .make_fraction((self.controls.sf).abs().0, sine.0);
                        }
                    }
                    if self.memory.left_y(q) < 0 {
                        if ab_vs_cd((self.controls.st).abs().0, 268435456, ss.0, sine.0)
                            < 0
                        {
                            ss = self
                                .arith
                                .make_fraction((self.controls.st).abs().0, sine.0);
                        }
                    }
                }
            }
        }
        let t1 = self.memory.x_coord(p)
            + Scaled({
                let t0 = self
                    .arith
                    .take_fraction(self.controls.delta_x[k as usize].0, self.controls.ct)
                    - self
                        .arith
                        .take_fraction(
                            self.controls.delta_y[k as usize].0,
                            self.controls.st,
                        );
                self.arith.take_fraction(t0, rr)
            });
        self.memory.set_right_x(p, t1);
        let t3 = self.memory.y_coord(p)
            + Scaled({
                let t2 = self
                    .arith
                    .take_fraction(self.controls.delta_y[k as usize].0, self.controls.ct)
                    + self
                        .arith
                        .take_fraction(
                            self.controls.delta_x[k as usize].0,
                            self.controls.st,
                        );
                self.arith.take_fraction(t2, rr)
            });
        self.memory.set_right_y(p, t3);
        let t5 = self.memory.x_coord(q)
            - Scaled({
                let t4 = self
                    .arith
                    .take_fraction(self.controls.delta_x[k as usize].0, self.controls.cf)
                    + self
                        .arith
                        .take_fraction(
                            self.controls.delta_y[k as usize].0,
                            self.controls.sf,
                        );
                self.arith.take_fraction(t4, ss)
            });
        self.memory.set_left_x(q, t5);
        let t7 = self.memory.y_coord(q)
            - Scaled({
                let t6 = self
                    .arith
                    .take_fraction(self.controls.delta_y[k as usize].0, self.controls.cf)
                    - self
                        .arith
                        .take_fraction(
                            self.controls.delta_x[k as usize].0,
                            self.controls.sf,
                        );
                self.arith.take_fraction(t6, ss)
            });
        self.memory.set_left_y(q, t7);
        self.memory.set_right_type(p, EXPLICIT);
        self.memory.set_left_type(q, EXPLICIT);
    }

    /// Our immediate problem is to get the ball rolling by setting up the
    /// first equation or by realizing that no equations are needed, and to fit
    /// this initialization into a framework suitable for the overall computation.
    ///
    /// §284
    pub fn solve_choices(&mut self, mut p: Pointer, mut q: Pointer, mut n: i32) {
        let mut k: i32 = 0;
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut t: Pointer = Pointer(0);
        let mut aa: Fraction = Fraction(0);
        let mut bb: Fraction = Fraction(0);
        let mut cc: Fraction = Fraction(0);
        let mut ff: Fraction = Fraction(0);
        let mut acc: Fraction = Fraction(0);
        let mut dd: Scaled = Scaled(0);
        let mut ee: Scaled = Scaled(0);
        let mut lt: Scaled = Scaled(0);
        let mut rt: Scaled = Scaled(0);
        k = 0;
        s = p;
        'l40: loop {
            t = self.memory.link(s);
            if k == 0 {
                match self.memory.right_type(s) {
                    GIVEN => {
                        if self.memory.left_type(t) == GIVEN {
                            aa = Fraction(
                                self
                                    .n_arg(
                                        self.controls.delta_x[0].0,
                                        self.controls.delta_y[0].0,
                                    ),
                            );
                            self.n_sin_cos((self.memory.right_x(p) - Scaled(aa.0)).0);
                            self.controls.ct = self.functions.n_cos;
                            self.controls.st = self.functions.n_sin;
                            self.n_sin_cos((self.memory.left_x(q) - Scaled(aa.0)).0);
                            self.controls.cf = self.functions.n_cos;
                            self.controls.sf = -self.functions.n_sin;
                            self.set_controls(p, q, 0);
                            return;
                        } else {
                            self.controls.vv[0] = (self.memory.right_x(s)
                                - Scaled(
                                    self
                                        .n_arg(
                                            self.controls.delta_x[0].0,
                                            self.controls.delta_y[0].0,
                                        ),
                                ))
                                .0;
                            if (self.controls.vv[0]).abs() > 188743680 {
                                if self.controls.vv[0] > 0 {
                                    self.controls.vv[0] = self.controls.vv[0] - 377487360;
                                } else {
                                    self.controls.vv[0] = self.controls.vv[0] + 377487360;
                                };
                            }
                            self.controls.uu[0] = Fraction(0);
                            self.controls.ww[0] = Fraction(0);
                        };
                    }
                    CURL => {
                        if self.memory.left_type(t) == CURL {
                            self.memory.set_right_type(p, EXPLICIT);
                            self.memory.set_left_type(q, EXPLICIT);
                            lt = (self.memory.left_y(q)).abs();
                            rt = (self.memory.right_y(p)).abs();
                            if rt == 65536 {
                                if self.controls.delta_x[0] >= 0 {
                                    self.memory
                                        .set_right_x(
                                            p,
                                            self.memory.x_coord(p) + (self.controls.delta_x[0] + 1) / 3,
                                        );
                                } else {
                                    self.memory
                                        .set_right_x(
                                            p,
                                            self.memory.x_coord(p) + (self.controls.delta_x[0] - 1) / 3,
                                        );
                                };
                                if self.controls.delta_y[0] >= 0 {
                                    self.memory
                                        .set_right_y(
                                            p,
                                            self.memory.y_coord(p) + (self.controls.delta_y[0] + 1) / 3,
                                        );
                                } else {
                                    self.memory
                                        .set_right_y(
                                            p,
                                            self.memory.y_coord(p) + (self.controls.delta_y[0] - 1) / 3,
                                        );
                                };
                            } else {
                                ff = self.arith.make_fraction(65536, (3 * rt).0);
                                let t1 = self.memory.x_coord(p)
                                    + Scaled(
                                        self.arith.take_fraction(self.controls.delta_x[0].0, ff),
                                    );
                                self.memory.set_right_x(p, t1);
                                let t2 = self.memory.y_coord(p)
                                    + Scaled(
                                        self.arith.take_fraction(self.controls.delta_y[0].0, ff),
                                    );
                                self.memory.set_right_y(p, t2);
                            };
                            if lt == 65536 {
                                if self.controls.delta_x[0] >= 0 {
                                    self.memory
                                        .set_left_x(
                                            q,
                                            self.memory.x_coord(q) - (self.controls.delta_x[0] + 1) / 3,
                                        );
                                } else {
                                    self.memory
                                        .set_left_x(
                                            q,
                                            self.memory.x_coord(q) - (self.controls.delta_x[0] - 1) / 3,
                                        );
                                };
                                if self.controls.delta_y[0] >= 0 {
                                    self.memory
                                        .set_left_y(
                                            q,
                                            self.memory.y_coord(q) - (self.controls.delta_y[0] + 1) / 3,
                                        );
                                } else {
                                    self.memory
                                        .set_left_y(
                                            q,
                                            self.memory.y_coord(q) - (self.controls.delta_y[0] - 1) / 3,
                                        );
                                };
                            } else {
                                ff = self.arith.make_fraction(65536, (3 * lt).0);
                                let t3 = self.memory.x_coord(q)
                                    - Scaled(
                                        self.arith.take_fraction(self.controls.delta_x[0].0, ff),
                                    );
                                self.memory.set_left_x(q, t3);
                                let t4 = self.memory.y_coord(q)
                                    - Scaled(
                                        self.arith.take_fraction(self.controls.delta_y[0].0, ff),
                                    );
                                self.memory.set_left_y(q, t4);
                            };
                            return;
                        } else {
                            cc = Fraction(self.memory.right_x(s).0);
                            lt = (self.memory.left_y(t)).abs();
                            rt = (self.memory.right_y(s)).abs();
                            if rt == 65536 && lt == 65536 {
                                self.controls.uu[0] = self
                                    .arith
                                    .make_fraction((cc + cc + 65536).0, (cc + 131072).0);
                            } else {
                                self.controls.uu[0] = self
                                    .arith
                                    .curl_ratio(Scaled(cc.0), rt, lt);
                            };
                            self.controls.vv[0] = -self
                                .arith
                                .take_fraction(self.controls.psi[0], self.controls.uu[0]);
                            self.controls.ww[0] = Fraction(0);
                        };
                    }
                    OPEN => {
                        self.controls.uu[0] = Fraction(0);
                        self.controls.vv[0] = 0;
                        self.controls.ww[0] = Fraction(268435456);
                    }
                    _ => {}
                };
            } else {
                match self.memory.left_type(s) {
                    END_CYCLE | OPEN => {
                        if (self.memory.right_y(r)).abs() == 65536 {
                            aa = Fraction(134217728);
                            dd = 2 * self.controls.delta[k as usize];
                        } else {
                            aa = self
                                .arith
                                .make_fraction(
                                    65536,
                                    (3 * (self.memory.right_y(r)).abs() - 65536).0,
                                );
                            dd = Scaled({
                                let t5 = self.controls.delta[k as usize].0;
                                let t6 = 805306368
                                    - self
                                        .arith
                                        .make_fraction(65536, (self.memory.right_y(r)).abs().0);
                                self.arith.take_fraction(t5, t6)
                            });
                        };
                        if (self.memory.left_y(t)).abs() == 65536 {
                            bb = Fraction(134217728);
                            ee = 2 * self.controls.delta[(k - 1) as usize];
                        } else {
                            bb = self
                                .arith
                                .make_fraction(
                                    65536,
                                    (3 * (self.memory.left_y(t)).abs() - 65536).0,
                                );
                            ee = Scaled({
                                let t7 = self.controls.delta[(k - 1) as usize].0;
                                let t8 = 805306368
                                    - self
                                        .arith
                                        .make_fraction(65536, (self.memory.left_y(t)).abs().0);
                                self.arith.take_fraction(t7, t8)
                            });
                        };
                        cc = Fraction(
                            268435456
                                - self
                                    .arith
                                    .take_fraction(self.controls.uu[(k - 1) as usize].0, aa),
                        );
                        dd = Scaled(self.arith.take_fraction(dd.0, cc));
                        lt = (self.memory.left_y(s)).abs();
                        rt = (self.memory.right_y(s)).abs();
                        if lt != rt {
                            if lt < rt {
                                ff = self.arith.make_fraction(lt.0, rt.0);
                                ff = Fraction(self.arith.take_fraction(ff.0, ff));
                                dd = Scaled(self.arith.take_fraction(dd.0, ff));
                            } else {
                                ff = self.arith.make_fraction(rt.0, lt.0);
                                ff = Fraction(self.arith.take_fraction(ff.0, ff));
                                ee = Scaled(self.arith.take_fraction(ee.0, ff));
                            };
                        }
                        ff = self.arith.make_fraction(ee.0, (ee + dd).0);
                        self.controls.uu[k as usize] = Fraction(
                            self.arith.take_fraction(ff.0, bb),
                        );
                        acc = Fraction(
                            -self
                                .arith
                                .take_fraction(
                                    self.controls.psi[(k + 1 - 1) as usize],
                                    self.controls.uu[k as usize],
                                ),
                        );
                        if self.memory.right_type(r) == CURL {
                            self.controls.ww[k as usize] = Fraction(0);
                            self.controls.vv[k as usize] = (acc
                                - Fraction(
                                    self
                                        .arith
                                        .take_fraction(self.controls.psi[0], 268435456 - ff),
                                ))
                                .0;
                        } else {
                            ff = self.arith.make_fraction((268435456 - ff).0, cc.0);
                            acc = acc
                                - Fraction(
                                    self
                                        .arith
                                        .take_fraction(self.controls.psi[(k - 1) as usize], ff),
                                );
                            ff = Fraction(self.arith.take_fraction(ff.0, aa));
                            self.controls.vv[k as usize] = (acc
                                - Fraction(
                                    self
                                        .arith
                                        .take_fraction(self.controls.vv[(k - 1) as usize], ff),
                                ))
                                .0;
                            if self.controls.ww[(k - 1) as usize] == 0 {
                                self.controls.ww[k as usize] = Fraction(0);
                            } else {
                                self.controls.ww[k as usize] = Fraction(
                                    -self
                                        .arith
                                        .take_fraction(self.controls.ww[(k - 1) as usize].0, ff),
                                );
                            };
                        };
                        if self.memory.left_type(s) == END_CYCLE {
                            aa = Fraction(0);
                            bb = Fraction(268435456);
                            loop {
                                k -= 1;
                                if k == 0 {
                                    k = n;
                                }
                                aa = Fraction(
                                    self.controls.vv[k as usize]
                                        - self
                                            .arith
                                            .take_fraction(aa.0, self.controls.uu[k as usize]),
                                );
                                bb = self.controls.ww[k as usize]
                                    - Fraction(
                                        self.arith.take_fraction(bb.0, self.controls.uu[k as usize]),
                                    );
                                if k == n {
                                    break;
                                }
                            };
                            aa = self.arith.make_fraction(aa.0, (268435456 - bb).0);
                            self.controls.theta[n as usize] = aa.0;
                            self.controls.vv[0] = aa.0;
                            for i9 in 1..=n - 1 {
                                k = i9;
                                self.controls.vv[k as usize] = self.controls.vv[k as usize]
                                    + self
                                        .arith
                                        .take_fraction(aa.0, self.controls.ww[k as usize]);
                            }
                            break 'l40;
                        }
                    }
                    CURL => {
                        cc = Fraction(self.memory.left_x(s).0);
                        lt = (self.memory.left_y(s)).abs();
                        rt = (self.memory.right_y(r)).abs();
                        if rt == 65536 && lt == 65536 {
                            ff = self
                                .arith
                                .make_fraction((cc + cc + 65536).0, (cc + 131072).0);
                        } else {
                            ff = self.arith.curl_ratio(Scaled(cc.0), lt, rt);
                        };
                        self.controls.theta[n as usize] = (-{
                            let t10 = self
                                .arith
                                .take_fraction(self.controls.vv[(n - 1) as usize], ff);
                            let t11 = 268435456
                                - self
                                    .arith
                                    .take_fraction(ff.0, self.controls.uu[(n - 1) as usize]);
                            self.arith.make_fraction(t10, t11)
                        })
                            .0;
                        break 'l40;
                    }
                    GIVEN => {
                        self.controls.theta[n as usize] = (self.memory.left_x(s)
                            - Scaled(
                                self
                                    .n_arg(
                                        self.controls.delta_x[(n - 1) as usize].0,
                                        self.controls.delta_y[(n - 1) as usize].0,
                                    ),
                            ))
                            .0;
                        if (self.controls.theta[n as usize]).abs() > 188743680 {
                            if self.controls.theta[n as usize] > 0 {
                                self.controls.theta[n as usize] = self
                                    .controls
                                    .theta[n as usize] - 377487360;
                            } else {
                                self.controls.theta[n as usize] = self
                                    .controls
                                    .theta[n as usize] + 377487360;
                            };
                        }
                        break 'l40;
                    }
                    _ => {}
                };
            };
            r = s;
            s = t;
            k += 1;
        };
        for i0 in (0..=n - 1).rev() {
            k = i0;
            self.controls.theta[k as usize] = self.controls.vv[k as usize]
                - self
                    .arith
                    .take_fraction(
                        self.controls.theta[(k + 1) as usize],
                        self.controls.uu[k as usize],
                    );
        }
        s = p;
        k = 0;
        loop {
            t = self.memory.link(s);
            self.n_sin_cos(self.controls.theta[k as usize]);
            self.controls.st = self.functions.n_sin;
            self.controls.ct = self.functions.n_cos;
            self.n_sin_cos(
                -self.controls.psi[(k + 1 - 1) as usize]
                    - self.controls.theta[(k + 1) as usize],
            );
            self.controls.sf = self.functions.n_sin;
            self.controls.cf = self.functions.n_cos;
            self.set_controls(s, t, k);
            k += 1;
            s = t;
            if k == n {
                break;
            }
        };
    }

    /// Now we must actually delve into one of METAFONT’s more difficult routines,
    /// the `make_choices` procedure that chooses angles and control points for
    /// the splines of a curve when the user has not specified them explicitly.
    /// The parameter to `make_choices` points to a list of knots and
    /// path information, as described above.
    ///
    /// A path decomposes into independent segments at “breakpoint” knots,
    /// which are knots whose left and right angles are both prespecified in
    /// some way (i.e., their [`left_type`] and [`right_type`] aren’t both open).
    ///
    /// §269
    ///
    /// [`left_type`]: crate::memory::Memory::left_type
    /// [`right_type`]: crate::memory::Memory::right_type
    pub fn make_choices(&mut self, mut knots: Pointer) {
        let mut h: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut k: i32 = 0;
        let mut n: i32 = 0;
        let mut s: Pointer = Pointer(0);
        let mut t: Pointer = Pointer(0);
        let mut delx: Scaled = Scaled(0);
        let mut dely: Scaled = Scaled(0);
        let mut sine: Fraction = Fraction(0);
        let mut cosine: Fraction = Fraction(0);
        if self.arith.arith_error {
            self.clear_arith();
        }
        if self.internals.internal[3] > 0 {
            self.print_path(knots, 526, true);
        }
        p = knots;
        loop {
            q = self.memory.link(p);
            if self.memory.x_coord(p) == self.memory.x_coord(q) {
                if self.memory.y_coord(p) == self.memory.y_coord(q) {
                    if self.memory.right_type(p) > EXPLICIT {
                        self.memory.set_right_type(p, EXPLICIT);
                        if self.memory.left_type(p) == OPEN {
                            self.memory.set_left_type(p, CURL);
                            self.memory.set_left_x(p, Scaled(65536));
                        }
                        self.memory.set_left_type(q, EXPLICIT);
                        if self.memory.right_type(q) == OPEN {
                            self.memory.set_right_type(q, CURL);
                            self.memory.set_right_x(q, Scaled(65536));
                        }
                        self.memory.set_right_x(p, self.memory.x_coord(p));
                        self.memory.set_left_x(q, self.memory.x_coord(p));
                        self.memory.set_right_y(p, self.memory.y_coord(p));
                        self.memory.set_left_y(q, self.memory.y_coord(p));
                    }
                }
            }
            p = q;
            if p == knots {
                break;
            }
        };
        h = knots;
        'l30: loop {
            if self.memory.left_type(h) != OPEN {
                break 'l30;
            }
            if self.memory.right_type(h) != OPEN {
                break 'l30;
            }
            h = self.memory.link(h);
            if h == knots {
                self.memory.set_left_type(h, END_CYCLE);
                break 'l30;
            }
        };
        p = h;
        loop {
            q = self.memory.link(p);
            if self.memory.right_type(p) >= GIVEN {
                while self.memory.left_type(q) == OPEN
                    && self.memory.right_type(q) == OPEN
                {
                    q = self.memory.link(q);
                }
                k = 0;
                s = p;
                n = PATH_SIZE;
                loop {
                    t = self.memory.link(s);
                    self.controls.delta_x[k as usize] = self.memory.x_coord(t)
                        - self.memory.x_coord(s);
                    self.controls.delta_y[k as usize] = self.memory.y_coord(t)
                        - self.memory.y_coord(s);
                    self.controls.delta[k as usize] = Scaled(
                        self
                            .arith
                            .pyth_add(
                                self.controls.delta_x[k as usize].0,
                                self.controls.delta_y[k as usize].0,
                            ),
                    );
                    if k > 0 {
                        sine = self
                            .arith
                            .make_fraction(
                                self.controls.delta_y[(k - 1) as usize].0,
                                self.controls.delta[(k - 1) as usize].0,
                            );
                        cosine = self
                            .arith
                            .make_fraction(
                                self.controls.delta_x[(k - 1) as usize].0,
                                self.controls.delta[(k - 1) as usize].0,
                            );
                        self.controls.psi[(k - 1) as usize] = {
                            let t0 = self
                                .arith
                                .take_fraction(self.controls.delta_x[k as usize].0, cosine)
                                + self
                                    .arith
                                    .take_fraction(self.controls.delta_y[k as usize].0, sine);
                            let t1 = self
                                .arith
                                .take_fraction(self.controls.delta_y[k as usize].0, cosine)
                                - self
                                    .arith
                                    .take_fraction(self.controls.delta_x[k as usize].0, sine);
                            self.n_arg(t0, t1)
                        };
                    }
                    k += 1;
                    s = t;
                    if k == PATH_SIZE {
                        self.overflow(531, PATH_SIZE);
                    }
                    if s == q {
                        n = k;
                    }
                    if k >= n && self.memory.left_type(s) != END_CYCLE {
                        break;
                    }
                };
                if k == n {
                    self.controls.psi[(n - 1) as usize] = 0;
                } else {
                    self.controls.psi[(k - 1) as usize] = self.controls.psi[0];
                };
                if self.memory.left_type(q) == OPEN {
                    delx = self.memory.right_x(q) - self.memory.x_coord(q);
                    dely = self.memory.right_y(q) - self.memory.y_coord(q);
                    if delx == 0 && dely == 0 {
                        self.memory.set_left_type(q, CURL);
                        self.memory.set_left_x(q, Scaled(65536));
                    } else {
                        self.memory.set_left_type(q, GIVEN);
                        let t2 = Scaled(self.n_arg(delx.0, dely.0));
                        self.memory.set_left_x(q, t2);
                    };
                }
                if self.memory.right_type(p) == OPEN
                    && self.memory.left_type(p) == EXPLICIT
                {
                    delx = self.memory.x_coord(p) - self.memory.left_x(p);
                    dely = self.memory.y_coord(p) - self.memory.left_y(p);
                    if delx == 0 && dely == 0 {
                        self.memory.set_right_type(p, CURL);
                        self.memory.set_right_x(p, Scaled(65536));
                    } else {
                        self.memory.set_right_type(p, GIVEN);
                        let t3 = Scaled(self.n_arg(delx.0, dely.0));
                        self.memory.set_right_x(p, t3);
                    };
                }
                self.solve_choices(p, q, n);
            }
            p = q;
            if p == h {
                break;
            }
        };
        if self.internals.internal[3] > 0 {
            self.print_path(knots, 527, true);
        }
        if self.arith.arith_error {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(528);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = 529;
            self.errors.help_line[0] = 530;
            self.put_get_error();
            self.arith.arith_error = false;
        }
    }
}
