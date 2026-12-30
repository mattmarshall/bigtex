//! Generating discrete moves.
//!
//! Methods of [`Mf`]:
//!
//! - [`make_moves`](crate::Mf::make_moves): The `make_moves` subroutine is given `scaled` values `(x_0,x_1,x_2,x_3)` and `(y_0,y_1,y_2,y_3)` that represent monotone-nondecreasing polynomials; it makes `⌊x_3+ξ⌋-⌊x_0+ξ⌋` rightward moves and `⌊y_3+η⌋-⌊y_0+η⌋` upward moves, as explained earlier.  (Here `⌊x+ξ⌋` actually stands for `⌊x/2^16-xi_corr⌋`, if `x` is regarded as an integer without scaling.) The unscaled integers `x_k` and `y_k` should be less than `2^28` in magnitude.
//!
//! # Generating discrete moves
//!
//! Part 19 of the book, §303 to §322.
//!
//! ## §303
//!
//! The purpose of the next part of METAFONT is to compute discrete approximations
//! to curves described as parametric polynomial functions `z(t)`.
//! We shall start with the low level first, because an efficient “engine”
//! is needed to support the high-level constructions.
//!
//! ~~~text
//! Most of the subroutines are based on variations of a single theme,
//! namely the idea of {\sl bisection}. Given a Bernshte{\u\i}n polynomial
//! $$B(z_0,z_1,\ldots,z_n;t)=\sum_k{n\choose k}t^k(1-t)^{n-k}z_k,$$
//! we can conveniently bisect its range as follows:
//! ~~~
//!
//! - 1\) Let `z_k^((0))=z_k`, for `0<=k<=n`.
//!
//! - 2\) Let `z_k^((j+1))=1/2(z_k^((j))+z_(k+1)^((j)))`, for
//! `0<=k<n-j`, for `0<=j<n`.
//!
//! Then
//!
//! ~~~text
//! B(z_0,z_1,…,z_n;t)=B(z_0^((0)),z_0^((1)),…,z_0^((n));2t)
//!  =B(z_0^((n)),z_1^((n-1)),…,z_n^((0));2t-1).
//! ~~~
//!
//! This formula gives us the coefficients of polynomials to use over the ranges
//! `0≤t≤1/2` and `1/2≤t≤1`.
//!
//! In our applications it will usually be possible to work indirectly with
//! numbers that allow us to deduce relevant properties of the polynomials
//! without actually computing the polynomial values. We will deal with
//! coefficients `Z_k=2^l(z_k-z_(k-1))` for `1<=k<=n`, instead of
//! the actual numbers `z_0`, `z_1`, …, `z_n`, and the value of `l` will
//! increase by 1 at each bisection step. This technique reduces the
//! amount of calculation needed for bisection and also increases the
//! accuracy of evaluation (since one bit of precision is gained at each
//! bisection). Indeed, the bisection process now becomes one level shorter:
//!
//! - `1'`) Let `Z_k^((1))=Z_k`, for `1<=k<=n`.
//!
//! - `2'`) Let `Z_k^((j+1))=1/2(Z_k^((j))+Z_(k+1)^((j)))`, for
//! `1<=k<=n-j`, for `1<=j<n`.
//!
//! The relevant coefficients `(Z'_1,…,Z'_n)` and `(Z''_1,…,Z''_n)`
//! for the two subintervals after bisection are respectively
//! `(Z_1^((1)),Z_1^((2)),…,Z_1^((n)))` and
//! `(Z_1^((n)),Z_2^((n-1)),…,Z_n^((1)))`.
//! And the values of `z_0` appropriate for the bisected interval are `z'_0=z_0`
//! and `z''_0=z_0+(Z'_1+Z'_2+⋯+Z'_n)/2^(l+1)`.
//!
//! Step `2'` involves division by 2, which introduces computational errors
//! of at most `1/2` at each step; thus after `l` levels of bisection the
//! integers `Z_k` will differ from their true values by at most `(n-1)l/2`.
//! This error rate is quite acceptable, considering that we have `l` more
//! bits of precision in the `Z`’s by comparison with the `z`’s.  Note also
//! that the `Z`’s remain bounded; there’s no danger of integer overflow, even
//! though we have the identity `Z_k=2^l(z_k-z_(k-1))` for arbitrarily large `l`.
//!
//! In fact, we can show not only that the `Z`’s remain bounded, but also that
//! they become nearly equal, since they are control points for a polynomial
//! of one less degree. If `|Z_(k+1)-Z_k|≤M` initially, it is possible
//! to prove that `|Z_(k+1)-Z_k|≤⌈M/2^l⌉` after `l` levels
//! of bisection, even in the presence of rounding errors. Here’s the
//! proof \[cf. Lane and Riesenfeld, *IEEE Trans. on Pattern Analysis
//! and Machine Intelligence PAMI-2* (1980), 35–46\]: Assuming that
//! `|Z_(k+1)-Z_k|≤M` before bisection, we want to prove that
//! `|Z_(k+1)-Z_k|≤⌈M/2⌉` afterward. First we show that
//! `|Z_(k+1)^((j))-Z_k^((j))|≤M` for all `j` and `k`, by induction
//! on `j`; this follows from the fact that
//!
//! ~~~text
//! |half(a+b)-half(b+c)|≤max(|a-b|,|b-c|)
//! ~~~
//!
//! holds for both of the rounding rules `half(x)=⌊x/2⌋`
//! and `half(x)=sign(x)⌊|x/2|⌋`.
//! (If `|a-b|` and `|b-c|` are equal, then
//! `a+b` and `b+c` are both even or both odd. The rounding errors either
//! cancel or round the numbers toward each other; hence
//!
//! ~~~text
//! \eqalign{\bigl\vert\\{half}(a+b)-\\{half}(b+c)\bigr\vert
//! &\L\textstyle\bigl\vert{1\over2}(a+b)-{1\over2}(b+c)\bigr\vert\cr
//! &=\textstyle\bigl\vert{1\over2}(a-b)+{1\over2}(b-c)\bigr\vert
//! \L\max\bigl(\vert a-b\vert,\vert b-c\vert\bigr),\cr}
//! ~~~
//!
//! as required. A simpler argument applies if `|a-b|` and
//! `|b-c|` are unequal.)  Now it is easy to see that
//! `|Z_1^((j+1))-Z_1^((j))|≤⌊1/2 |Z_2^((j))-Z_1^((j))|+1/2⌋≤⌊1/2(M+1)⌋=⌈M/2⌉`.
//!
//! Another interesting fact about bisection is the identity
//!
//! ~~~text
//! Z_1'+⋯+Z_n'+Z_1''+⋯+Z_n''=2(Z_1+⋯+Z_n+E),
//! ~~~
//!
//! where `E` is the sum of the rounding errors in all of the halving
//! operations (`|E|≤n(n-1)/4`).
//!
//! ## §304
//!
//! We will later reduce the problem of digitizing a complex cubic
//! `z(t)=B(z_0,z_1,z_2,z_3;t)` to the following simpler problem:
//! Given two real cubics
//! `x(t)=B(x_0,x_1,x_2,x_3;t)`
//! and `y(t)=B(y_0,y_1,y_2,y_3;t)` that are monotone nondecreasing,
//! determine the set of integer points
//!
//! ~~~text
//! P={(⌊x(t)⌋,⌊y(t)⌋)
//! |0≤t≤1}.
//! ~~~
//!
//! Well, the problem isn’t actually quite so clean as this; when the path
//! goes very near an integer point `(a,b)`, computational errors may
//! make us think that `P` contains `(a-1,b)` while in reality it should
//! contain `(a,b-1)`. Furthermore, if the path goes *exactly*
//! through the integer points `(a-1,b-1)` and
//! `(a,b)`, we will want `P` to contain one
//! of the two points `(a-1,b)` or `(a,b-1)`, so that `P` can be described
//! entirely by “rook moves” upwards or to the right; no diagonal
//! moves from `(a-1,b-1)` to `(a,b)` will be allowed.
//!
//! Thus, the set `P` we wish to compute will merely be an approximation
//! to the set described in the formula above. It will consist of
//! `⌊x(1)⌋-⌊x(0)⌋` rightward moves and
//! `⌊y(1)⌋-⌊y(0)⌋` upward moves, intermixed
//! in some order. Our job will be to figure out a suitable order.
//!
//! The following recursive strategy suggests itself, when we recall that
//! `x(0)=x_0`, `x(1)=x_3`, `y(0)=y_0`, and `y(1)=y_3`:
//!
//! If `⌊x_0⌋=⌊x_3⌋` then take
//! `⌊y_3⌋-⌊y_0⌋` steps up.
//!
//! Otherwise if `⌊y_0⌋=⌊y_3⌋` then take
//! `⌊x_3⌋-⌊x_0⌋` steps to the right.
//!
//! Otherwise bisect the current cubics and repeat the process on both halves.
//!
//! This intuitively appealing formulation does not quite solve the problem,
//! because it may never terminate. For example, it’s not hard to see that
//! no steps will *ever* be taken if `(x_0,x_1,x_2,x_3)=(y_0,y_1,y_2,y_3)`!
//! However, we can surmount this difficulty with a bit of care; so let’s
//! proceed to flesh out the algorithm as stated, before worrying about
//! such details.
//!
//! The bisect-and-double strategy discussed above suggests that we represent
//! `(x_0,x_1,x_2,x_3)` by `(X_1,X_2,X_3)`, where `X_k=2^l(x_k-x_(k-1))`
//! for some `l`. Initially `l=16`, since the `x`’s are [`scaled`].
//! In order to deal with other aspects of the algorithm we will want to
//! maintain also the quantities `m=⌊x_3⌋-⌊x_0⌋`
//! and `R=2^l(x_0 mod 1)`. Similarly,
//! `(y_0,y_1,y_2,y_3)` will be represented by `(Y_1,Y_2,Y_3)`,
//! `n=⌊y_3⌋-⌊y_0⌋`,
//! and `S=2^l(y_0 mod 1)`. The algorithm now takes the following form:
//!
//! If `m=0` then take `n` steps up.
//!
//! Otherwise if `n=0` then take `m` steps to the right.
//!
//! Otherwise bisect the current cubics and repeat the process on both halves.
//!
//! The bisection process for `(X_1,X_2,X_3,m,R,l)` reduces, in essence,
//! to the following formulas:
//!
//! ~~~text
//! \vbox{\halign{$#\hfil$\cr
//! X_2'=\\{half}(X_1+X_2),\quad
//! X_2''=\\{half}(X_2+X_3),\quad
//! X_3'=\\{half}(X_2'+X_2''),\cr
//! X_1'=X_1,\quad
//! X_1''=X_3',\quad
//! X_3''=X_3,\cr
//! R'=2R,\quad
//! T=X_1'+X_2'+X_3'+R',\quad
//! R''=T\bmod 2^{l+1},\cr
//! m'=\lfloor T/2^{l+1}\rfloor,\quad
//! m''=m-m'.\cr}}
//! ~~~
//!
//! ## §305
//!
//! When `m=n=1`, the computation can be speeded up because we simply
//! need to decide between two alternatives, (up, right)
//! versus (right, up). There appears to be no simple, direct
//! way to make the correct decision by looking at the values of
//! `(X_1,X_2,X_3,R)` and
//! `(Y_1,Y_2,Y_3,S)`; but we can streamline the bisection process, and
//! we can use the fact that only one of the two descendants needs to
//! be examined after each bisection. Furthermore, we observed earlier
//! that after several levels of bisection the `X`’s and `Y`’s will be nearly
//! equal; so we will be justified in assuming that the curve is essentially a
//! straight line. (This, incidentally, solves the problem of infinite
//! recursion mentioned earlier.)
//!
//! It is possible to show that
//!
//! ~~~text
//! m=⌊(X_1+X_2+X_3+R+E) / 2^l⌋,
//! ~~~
//!
//! where `E` is an accumulated rounding error that is at most
//! `3·(2^(l-16)-1)` in absolute value. We will make sure that
//! the `X`’s are less than `2^28`; hence when `l=30` we must
//! have `m<=1`. This proves that the special case `m=n=1` is
//! bound to be reached by the time `l=30`. Furthermore `l=30` is
//! a suitable time to make the straight line approximation,
//! if the recursion hasn’t already died out, because the maximum
//! difference between `X`’s will then be `<2^14`; this corresponds
//! to an error of `<1` with respect to the original scaling.
//! (Stating this another way, each bisection makes the curve two bits
//! closer to a straight line, hence 14 bisections are sufficient for
//! 28-bit accuracy.)
//!
//! In the case of a straight line, the curve goes first right, then up,
//! if and only if `(T-2^l)(2^l-S)>(U-2^l)(2^l-R)`, where
//! `T=X_1+X_2+X_3+R` and `U=Y_1+Y_2+Y_3+S`. For the actual curve
//! essentially runs from `(R/2^l,S/2^l)` to `(T/2^l,U/2^l)`, and
//! we are testing whether or not `(1,1)` is above the straight
//! line connecting these two points. (This formula assumes that `(1,1)`
//! is not exactly on the line.)
//!
//! ## §306
//!
//! We have glossed over the problem of tie-breaking in ambiguous
//! cases when the cubic curve passes exactly through integer points.
//! METAFONT finesses this problem by assuming that coordinates
//! `(x,y)` actually stand for slightly perturbed values `(x+ξ,y+η)`,
//! where `ξ` and `η` are infinitesimals whose signs will determine
//! what to do when `x` and/or `y` are exact integers. The quantities
//! `⌊x⌋` and `⌊y⌋` in the formulas above
//! should actually read `⌊x+ξ⌋` and `⌊y+η⌋`.
//!
//! If `x` is a [`scaled`] value, we have `⌊x+ξ⌋=⌊x⌋`
//! if `ξ>0`, and `⌊x+ξ⌋=⌊x-2^(-16)⌋` if
//! `ξ<0`. It is convenient to represent `ξ` by the integer `xi_corr`,
//! defined to be 0 if `ξ>0` and 1 if `ξ<0`; then, for example, the
//! integer `⌊x+ξ⌋` can be computed as
//! [`floor_unscaled(x-xi_corr)`]. Similarly, `η` is conveniently
//! represented by `eta_corr`.
//!
//! In our applications the sign of `ξ-η` will always be the same as
//! the sign of `ξ`. Therefore it turns out that the rule for straight
//! lines, as stated above, should be modified as follows in the case of
//! ties: The line goes first right, then up, if and only if
//! `(T-2^l)(2^l-S)+ξ>(U-2^l)(2^l-R)`. And this relation holds iff
//! `ab_vs_cd(T-2^l,2^l-S,U-2^l,2^l-R)-xi_corr≥0`.
//!
//! These conventions for rounding are symmetrical, in the sense that the
//! digitized moves obtained from `(x_0,x_1,x_2,x_3,y_0,y_1,y_2,y_3,ξ,η)`
//! will be exactly complementary to the moves that would be obtained from
//! `(-x_3,-x_2,-x_1,-x_0,-y_3,-y_2,-y_1,-y_0,-ξ,-η)`, if arithmetic
//! is exact. However, truncation errors in the bisection process might
//! upset the symmetry. We can restore much of the lost symmetry by adding
//! `xi_corr` or `eta_corr` when halving the data.
//!
//! ## §307
//!
//! One further possibility needs to be mentioned: The algorithm
//! will be applied only to cubic polynomials `B(x_0,x_1,x_2,x_3;t)` that
//! are nondecreasing as `t` varies from 0 to 1; this condition turns
//! out to hold if and only if `x_0≤x_1` and `x_2≤x_3`, and either
//! `x_1≤x_2` or `(x_1-x_2)^2≤(x_1-x_0)(x_3-x_2)`. If bisection were
//! carried out with perfect accuracy, these relations would remain
//! invariant. But rounding errors can creep in, hence the bisection
//! algorithm can produce non-monotonic subproblems from monotonic
//! initial conditions. This leads to the potential danger that `m` or `n`
//! could become negative in the algorithm described above.
//!
//! For example, if we start with `(x_1-x_0,x_2-x_1,x_3-x_2)= (X_1,X_2,X_3)=(7,-16,39)`, the corresponding polynomial is
//! monotonic, because `16^2<7·39`. But the bisection algorithm
//! produces the left descendant `(7,-5,3)`, which is nonmonotonic;
//! its right descendant is `(0,-1,3)`.
//!
//! ~~~text
//! \def\xt{{\tilde x}}
//! Fortunately we can prove that such rounding errors will never cause
//! the algorithm to make a tragic mistake. At every stage we are working
//! with numbers corresponding to a cubic polynomial $B(\xt_0,
//! \xt_1,\xt_2,\xt_3)$ that approximates some
//! monotonic polynomial $B(x_0,x_1,x_2,x_3)$. The accumulated errors are
//! controlled so that $\vert x_k-\xt_k\vert<\epsilon=3\cdot2^{-16}$.
//! If bisection is done at some stage of the recursion, we have
//! $m=\lfloor\xt_3\rfloor-\lfloor\xt_0\rfloor>0$, and the algorithm
//! computes a bisection value $\bar x$ such that $m'=\lfloor\bar x\rfloor-
//! \lfloor\xt_0\rfloor$
//! and $m''=\lfloor\xt_3\rfloor-\lfloor\bar x\rfloor$. We want to prove
//! that neither $m'$ nor $m''$ can be negative. Since $\bar x$ is an
//! approximation to a value in the interval $[x_0,x_3]$, we have
//! $\bar x>x_0-\epsilon$ and $\bar x<x_3+\epsilon$, hence $\bar x>
//! \xt_0-2\epsilon$ and $\bar x<\xt_3+2\epsilon$.
//! If $m'$ is negative we must have $\xt_0\bmod 1<2\epsilon$;
//! if $m''$ is negative we must have $\xt_3\bmod 1>1-2\epsilon$.
//! In either case the condition $\lfloor\xt_3\rfloor-\lfloor\xt_0\rfloor>0$
//! implies that $\xt_3-\xt_0>1-2\epsilon$, hence $x_3-x_0>1-4\epsilon$.
//! But it can be shown that if $B(x_0,x_1,x_2,x_3;t)$ is a monotonic
//! cubic, then $B(x_0,x_1,x_2,x_3;{1\over2})$ is always between
//! $.06[x_0,x_3]$ and $.94[x_0,x_3]$; and it is impossible for $\bar x$
//! to be within~$\epsilon$ of such a number. Contradiction!
//! (The constant .06 is actually $(2-\sqrt3\,)/4$; the worst case
//! occurs for polynomials like $B(0,2-\sqrt3,1-\sqrt3,3;t)$.)
//! ~~~
//!
//! ## §308
//!
//! OK, now that a long theoretical preamble has justified the
//! bisection-and-doubling algorithm, we are ready to proceed with
//! its actual coding. But we still haven’t discussed the
//! form of the output.
//!
//! For reasons to be discussed later, we shall find it convenient to
//! record the output as follows: Moving one step up is represented by
//! appending a ‘1’ to a list; moving one step right is represented by
//! adding unity to the element at the end of the list. Thus, for example,
//! the net effect of “(up, right, right, up, right)” is to append
//! `(3,2)`.
//!
//! The list is kept in a global array called `move`. Before starting the
//! algorithm, METAFONT should check that `move_ptr+⌊y_3⌋-⌊y_0⌋≤move_size`, so that the list won’t exceed
//! the bounds of this array.
//!
//! ## §309
//!
//! When bisection occurs, we “push” the subproblem corresponding
//! to the right-hand subinterval onto the [`bisect_stack`] while
//! we continue to work on the left-hand subinterval. Thus, the [`bisect_stack`]
//! will hold `(X_1,X_2,X_3,R,m,Y_1,Y_2,Y_3,S,n,l)` values for
//! subproblems yet to be tackled.
//!
//! At most 15 subproblems will be on the stack at once (namely, for
//! `l=15`, 16, …, 29); but the stack is bigger than this, because
//! it is used also for more complicated bisection algorithms.
//!
//! ## §313
//!
//! Our variables `(x1,x2,x3)` correspond to `(X_1,X_2,X_3)` in the notation
//! of the theory developed above. We need to keep them less than `2^28`
//! in order to avoid integer overflow in weird circumstances.
//! For example, data like `x_0=-2^28+2^16-1` and `x_1=x_2=x_3=2^28-1`
//! would otherwise be problematical. Hence this part of the code is
//! needed, if only to thwart malicious users.
//!
//! [`bisect_stack`]: field@crate::paths::moves::Moves::bisect_stack
//! [`floor_unscaled(x-xi_corr)`]: crate::arith::floor_unscaled
//! [`scaled`]: crate::arith::Scaled

use crate::Mf;
use crate::arith::{Scaled, ab_vs_cd};
use pascal_rt::boxed;

/// Number of items pushed by [`make_moves`].
///
/// §309
///
/// [`make_moves`]: crate::Mf::make_moves
pub const MOVE_INCREMENT: i32 = 11;

/// Generating discrete moves.
pub struct Moves {
    /// The recorded moves.
    ///
    /// §308
    pub move_: Box<[i32]>,
    /// The number of items in the `move` list.
    ///
    /// §308
    pub move_ptr: i32,
    /// §309
    pub bisect_stack: Box<[i32]>,
    /// §309
    pub bisect_ptr: i32,
}

impl Default for Moves {
    fn default() -> Self {
        Moves {
            move_: boxed(5001),
            move_ptr: 0,
            bisect_stack: boxed(786),
            bisect_ptr: 0,
        }
    }
}

impl Moves {
    /// Stacked value of `X_1`.
    ///
    /// §309
    pub fn stack_x1(&self) -> i32 {
        self.bisect_stack[self.bisect_ptr as usize]
    }

    /// Stacked value of `X_1`.
    ///
    /// §309
    pub fn set_stack_x1(&mut self, v: i32) {
        self.bisect_stack[self.bisect_ptr as usize] = v;
    }

    /// Stacked value of `X_2`.
    ///
    /// §309
    pub fn stack_x2(&self) -> i32 {
        self.bisect_stack[(self.bisect_ptr + 1) as usize]
    }

    /// Stacked value of `X_2`.
    ///
    /// §309
    pub fn set_stack_x2(&mut self, v: i32) {
        self.bisect_stack[(self.bisect_ptr + 1) as usize] = v;
    }

    /// Stacked value of `X_3`.
    ///
    /// §309
    pub fn stack_x3(&self) -> i32 {
        self.bisect_stack[(self.bisect_ptr + 2) as usize]
    }

    /// Stacked value of `X_3`.
    ///
    /// §309
    pub fn set_stack_x3(&mut self, v: i32) {
        self.bisect_stack[(self.bisect_ptr + 2) as usize] = v;
    }

    /// Stacked value of `R`.
    ///
    /// §309
    pub fn stack_r(&self) -> i32 {
        self.bisect_stack[(self.bisect_ptr + 3) as usize]
    }

    /// Stacked value of `R`.
    ///
    /// §309
    pub fn set_stack_r(&mut self, v: i32) {
        self.bisect_stack[(self.bisect_ptr + 3) as usize] = v;
    }

    /// Stacked value of `m`.
    ///
    /// §309
    pub fn stack_m(&self) -> i32 {
        self.bisect_stack[(self.bisect_ptr + 4) as usize]
    }

    /// Stacked value of `m`.
    ///
    /// §309
    pub fn set_stack_m(&mut self, v: i32) {
        self.bisect_stack[(self.bisect_ptr + 4) as usize] = v;
    }

    /// Stacked value of `Y_1`.
    ///
    /// §309
    pub fn stack_y1(&self) -> i32 {
        self.bisect_stack[(self.bisect_ptr + 5) as usize]
    }

    /// Stacked value of `Y_1`.
    ///
    /// §309
    pub fn set_stack_y1(&mut self, v: i32) {
        self.bisect_stack[(self.bisect_ptr + 5) as usize] = v;
    }

    /// Stacked value of `Y_2`.
    ///
    /// §309
    pub fn stack_y2(&self) -> i32 {
        self.bisect_stack[(self.bisect_ptr + 6) as usize]
    }

    /// Stacked value of `Y_2`.
    ///
    /// §309
    pub fn set_stack_y2(&mut self, v: i32) {
        self.bisect_stack[(self.bisect_ptr + 6) as usize] = v;
    }

    /// Stacked value of `Y_3`.
    ///
    /// §309
    pub fn stack_y3(&self) -> i32 {
        self.bisect_stack[(self.bisect_ptr + 7) as usize]
    }

    /// Stacked value of `Y_3`.
    ///
    /// §309
    pub fn set_stack_y3(&mut self, v: i32) {
        self.bisect_stack[(self.bisect_ptr + 7) as usize] = v;
    }

    /// Stacked value of `S`.
    ///
    /// §309
    pub fn stack_s(&self) -> i32 {
        self.bisect_stack[(self.bisect_ptr + 8) as usize]
    }

    /// Stacked value of `S`.
    ///
    /// §309
    pub fn set_stack_s(&mut self, v: i32) {
        self.bisect_stack[(self.bisect_ptr + 8) as usize] = v;
    }

    /// Stacked value of `n`.
    ///
    /// §309
    pub fn stack_n(&self) -> i32 {
        self.bisect_stack[(self.bisect_ptr + 9) as usize]
    }

    /// Stacked value of `n`.
    ///
    /// §309
    pub fn set_stack_n(&mut self, v: i32) {
        self.bisect_stack[(self.bisect_ptr + 9) as usize] = v;
    }

    /// Stacked value of `l`.
    ///
    /// §309
    pub fn stack_l(&self) -> i32 {
        self.bisect_stack[(self.bisect_ptr + 10) as usize]
    }

    /// Stacked value of `l`.
    ///
    /// §309
    pub fn set_stack_l(&mut self, v: i32) {
        self.bisect_stack[(self.bisect_ptr + 10) as usize] = v;
    }

    /// After [`make_moves`] has acted, possibly for several curves that move toward
    /// the same octant, a “smoothing” operation might be done on the `move` array.
    /// This removes optical glitches that can arise even when the curve has been
    /// digitized without rounding errors.
    ///
    /// ~~~text
    /// The smoothing process replaces the integers $a_0\ldots a_n$ in
    /// |move[b..t]| by ``smoothed'' integers $a_0'\ldots a_n'$ defined as
    /// follows:
    /// $$a_k'=a_k+\delta\k-\delta_k;\qquad
    /// \delta_k=\cases{+1,&if $1<k<n$ and $a_{k-2}\G a_{k-1}\ll a_k\G a\k$;\cr
    /// -1,&if $1<k<n$ and $a_{k-2}\L a_{k-1}\gg a_k\L a\k$;\cr
    /// 0,&otherwise.\cr}$$
    /// Here $a\ll b$ means that $a\L b-2$, and $a\gg b$ means that $a\G b+2$.
    /// ~~~
    ///
    /// The smoothing operation is symmetric in the sense that, if `a_0…a_n`
    /// smooths to `a_0'…a_n'`, then the reverse sequence `a_n…a_0`
    /// smooths to `a_n'…a_0'`; also the complementary sequence
    /// `(m-a_0)…(m-a_n)` smooths to `(m-a_0')…(m-a_n')`.
    /// We have `a_0'+⋯+a_n'=a_0+⋯+a_n` because `δ_0=δ_(n+1)=0`.
    ///
    /// §321
    ///
    /// [`make_moves`]: crate::Mf::make_moves
    pub fn smooth_moves(&mut self, mut b: i32, mut t: i32) {
        let mut k: i32 = 0;
        let mut a: i32 = 0;
        let mut aa: i32 = 0;
        let mut aaa: i32 = 0;
        if t - b >= 3 {
            k = b + 2;
            aa = self.move_[(k - 1) as usize];
            aaa = self.move_[(k - 2) as usize];
            loop {
                a = self.move_[k as usize];
                if (a - aa).abs() > 1 {
                    if a > aa {
                        if aaa >= aa {
                            if a >= self.move_[(k + 1) as usize] {
                                self.move_[(k - 1) as usize] = self.move_[(k - 1) as usize]
                                    + 1;
                                self.move_[k as usize] = a - 1;
                            }
                        }
                    } else if aaa <= aa {
                        if a <= self.move_[(k + 1) as usize] {
                            self.move_[(k - 1) as usize] = self.move_[(k - 1) as usize]
                                - 1;
                            self.move_[k as usize] = a + 1;
                        }
                    }
                }
                k += 1;
                aaa = aa;
                aa = a;
                if k == t {
                    break;
                }
            };
        }
    }
}

/// # Generating discrete moves
///
/// See [`paths::moves`](crate::paths::moves).
impl Mf {
    /// The `make_moves` subroutine is given [`scaled`] values `(x_0,x_1,x_2,x_3)`
    /// and `(y_0,y_1,y_2,y_3)` that represent monotone-nondecreasing polynomials;
    /// it makes `⌊x_3+ξ⌋-⌊x_0+ξ⌋` rightward moves
    /// and `⌊y_3+η⌋-⌊y_0+η⌋` upward moves, as
    /// explained earlier.  (Here `⌊x+ξ⌋` actually stands for
    /// `⌊x/2^16-xi_corr⌋`, if `x` is regarded as an integer
    /// without scaling.) The unscaled integers `x_k` and `y_k` should be less
    /// than `2^28` in magnitude.
    ///
    /// It is assumed that `move_ptr + ⌊y_3+η⌋- ⌊y_0+η⌋< move_size` when this procedure is called,
    /// so that the capacity of the `move` array will not be exceeded.
    ///
    /// The variables `r` and `s` in this procedure stand respectively for
    /// `R-xi_corr` and `S-eta_corr` in the theory discussed above.
    ///
    /// §311
    ///
    /// [`scaled`]: crate::arith::Scaled
    pub fn make_moves(
        &mut self,
        mut xx0: Scaled,
        mut xx1: Scaled,
        mut xx2: Scaled,
        mut xx3: Scaled,
        mut yy0: Scaled,
        mut yy1: Scaled,
        mut yy2: Scaled,
        mut yy3: Scaled,
        mut xi_corr: i32,
        mut eta_corr: i32,
    ) {
        let mut x1: i32 = 0;
        let mut x2: i32 = 0;
        let mut x3: i32 = 0;
        let mut m: i32 = 0;
        let mut r: i32 = 0;
        let mut y1: i32 = 0;
        let mut y2: i32 = 0;
        let mut y3: i32 = 0;
        let mut n: i32 = 0;
        let mut s: i32 = 0;
        let mut l: i32 = 0;
        let mut q: i32 = 0;
        let mut t: i32 = 0;
        let mut u: i32 = 0;
        let mut x2a: i32 = 0;
        let mut x3a: i32 = 0;
        let mut y2a: i32 = 0;
        let mut y3a: i32 = 0;
        if xx3 < xx0 || yy3 < yy0 {
            self.confusion(109);
        }
        l = 16;
        self.moves.bisect_ptr = 0;
        x1 = (xx1 - xx0).0;
        x2 = (xx2 - xx1).0;
        x3 = (xx3 - xx2).0;
        if xx0.0 >= xi_corr {
            r = (xx0 - Scaled(xi_corr)).0 % 65536;
        } else {
            r = 65535 - (-xx0 + Scaled(xi_corr) - 1).0 % 65536;
        };
        m = ((xx3 - xx0 + Scaled(r)) / 65536).0;
        y1 = (yy1 - yy0).0;
        y2 = (yy2 - yy1).0;
        y3 = (yy3 - yy2).0;
        if yy0.0 >= eta_corr {
            s = (yy0 - Scaled(eta_corr)).0 % 65536;
        } else {
            s = 65535 - (-yy0 + Scaled(eta_corr) - 1).0 % 65536;
        };
        n = ((yy3 - yy0 + Scaled(s)) / 65536).0;
        if xx3 - xx0 >= 268435456 || yy3 - yy0 >= 268435456 {
            x1 = (x1 + xi_corr) / 2;
            x2 = (x2 + xi_corr) / 2;
            x3 = (x3 + xi_corr) / 2;
            r = (r + xi_corr) / 2;
            y1 = (y1 + eta_corr) / 2;
            y2 = (y2 + eta_corr) / 2;
            y3 = (y3 + eta_corr) / 2;
            s = (s + eta_corr) / 2;
            l = 15;
        }
        loop {
            'l22_loop: loop {
                if m == 0 {
                    while n > 0 {
                        self.moves.move_ptr += 1;
                        self.moves.move_[self.moves.move_ptr as usize] = 1;
                        n -= 1;
                    }
                } else if n == 0 {
                    self.moves.move_[self.moves.move_ptr as usize] = self
                        .moves
                        .move_[self.moves.move_ptr as usize] + m;
                } else if m + n == 2 {
                    'l30: {
                        r = self.functions.two_to_the[l as usize] - r;
                        s = self.functions.two_to_the[l as usize] - s;
                        while l < 30 {
                            x3a = x3;
                            x2a = (x2 + x3 + xi_corr) / 2;
                            x2 = (x1 + x2 + xi_corr) / 2;
                            x3 = (x2 + x2a + xi_corr) / 2;
                            t = x1 + x2 + x3;
                            r = r + r - xi_corr;
                            y3a = y3;
                            y2a = (y2 + y3 + eta_corr) / 2;
                            y2 = (y1 + y2 + eta_corr) / 2;
                            y3 = (y2 + y2a + eta_corr) / 2;
                            u = y1 + y2 + y3;
                            s = s + s - eta_corr;
                            if t < r {
                                if u < s {
                                    x1 = x3;
                                    x2 = x2a;
                                    x3 = x3a;
                                    r -= t;
                                    y1 = y3;
                                    y2 = y2a;
                                    y3 = y3a;
                                    s -= u;
                                } else {
                                    self.moves.move_ptr += 1;
                                    self.moves.move_[self.moves.move_ptr as usize] = 2;
                                    break 'l30;
                                };
                            } else if u < s {
                                self.moves.move_[self.moves.move_ptr as usize] = self
                                    .moves
                                    .move_[self.moves.move_ptr as usize] + 1;
                                self.moves.move_ptr += 1;
                                self.moves.move_[self.moves.move_ptr as usize] = 1;
                                break 'l30;
                            }
                            l += 1;
                        }
                        r -= xi_corr;
                        s -= eta_corr;
                        if ab_vs_cd(x1 + x2 + x3, s, y1 + y2 + y3, r) - xi_corr >= 0 {
                            self.moves.move_[self.moves.move_ptr as usize] = self
                                .moves
                                .move_[self.moves.move_ptr as usize] + 1;
                            self.moves.move_ptr += 1;
                            self.moves.move_[self.moves.move_ptr as usize] = 1;
                        } else {
                            self.moves.move_ptr += 1;
                            self.moves.move_[self.moves.move_ptr as usize] = 2;
                        };
                    };
                } else {
                    l += 1;
                    self.moves.set_stack_l(l);
                    self.moves.set_stack_x3(x3);
                    self.moves.set_stack_x2((x2 + x3 + xi_corr) / 2);
                    x2 = (x1 + x2 + xi_corr) / 2;
                    x3 = (x2 + self.moves.stack_x2() + xi_corr) / 2;
                    self.moves.set_stack_x1(x3);
                    r = r + r + xi_corr;
                    t = x1 + x2 + x3 + r;
                    q = t / self.functions.two_to_the[l as usize];
                    self.moves.set_stack_r(t % self.functions.two_to_the[l as usize]);
                    self.moves.set_stack_m(m - q);
                    m = q;
                    self.moves.set_stack_y3(y3);
                    self.moves.set_stack_y2((y2 + y3 + eta_corr) / 2);
                    y2 = (y1 + y2 + eta_corr) / 2;
                    y3 = (y2 + self.moves.stack_y2() + eta_corr) / 2;
                    self.moves.set_stack_y1(y3);
                    s = s + s + eta_corr;
                    u = y1 + y2 + y3 + s;
                    q = u / self.functions.two_to_the[l as usize];
                    self.moves.set_stack_s(u % self.functions.two_to_the[l as usize]);
                    self.moves.set_stack_n(n - q);
                    n = q;
                    self.moves.bisect_ptr += MOVE_INCREMENT;
                    continue 'l22_loop;
                };
                if self.moves.bisect_ptr == 0 {
                    return;
                }
                self.moves.bisect_ptr -= MOVE_INCREMENT;
                x1 = self.moves.stack_x1();
                x2 = self.moves.stack_x2();
                x3 = self.moves.stack_x3();
                r = self.moves.stack_r();
                m = self.moves.stack_m();
                y1 = self.moves.stack_y1();
                y2 = self.moves.stack_y2();
                y3 = self.moves.stack_y3();
                s = self.moves.stack_s();
                n = self.moves.stack_n();
                l = self.moves.stack_l();
                break 'l22_loop;
            };
        };
    }
}
