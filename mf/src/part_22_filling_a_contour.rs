//! Part 22: Filling a contour
//!
//! # §460
//!
//! Given the low-level machinery for making moves and for transforming a
//! cyclic path into a cycle spec, we’re almost able to fill a digitized path.
//! All we need is a high-level routine that walks through the cycle spec and
//! controls the overall process.
//!
//! Our overall goal is to plot the integer points `(round(x(t)), round(y(t)))` and to connect them by rook moves, assuming that
//! `round(x(t))` and `round(y(t))` don’t both jump simultaneously from
//! one integer to another as `t` varies; these rook moves will be the edge
//! of the contour that will be filled. We have reduced this problem to the
//! case of curves that travel in first octant directions, i.e., curves
//! such that `0≤y'(t)≤x'(t)`, by transforming the original coordinates.
//!
//! Another transformation makes the problem still simpler. We shall say that
//! we are working with *biased coordinates* when `(x,y)` has been
//! replaced by `(x̃,ỹ)=(x-y,y+1/2)`. When a curve travels
//! in first octant directions, the corresponding curve with biased
//! coordinates travels in first *quadrant* directions; the latter
//! condition is symmetric in `x` and `y`, so it has advantages for the
//! design of algorithms. The `make_spec` routine gives us skewed coordinates
//! `(x-y,y)`, hence we obtain biased coordinates by simply adding `1/2`
//! to the second component.
//!
//! The most important fact about biased coordinates is that we can determine the
//! rounded unbiased path `(round(x(t)),round(y(t)))` from the
//! truncated biased path `(⌊x̃(t)⌋,⌊ỹ(t)⌋)` and information about the initial and final endpoints. If the
//! unrounded and unbiased
//! path begins at `(x_0,y_0)` and ends at `(x_1,y_1)`, it’s possible to
//! prove (by induction on the length of the truncated biased path) that the
//! rounded unbiased path is obtained by the following construction:
//!
//! - 1\) Start at `(round(x_0),round(y_0))`.
//!
//! - 2\) If `(x_0+1/2) mod 1≥(y_0+1/2) mod 1`,
//! move one step right.
//!
//! - 3\) Whenever the path
//! `(⌊x̃(t)⌋,⌊ỹ(t)⌋)`
//! takes an upward step (i.e., when
//! `⌊x̃(t+ε)⌋=⌊x̃(t)⌋` and
//! `⌊ỹ(t+ε)⌋=⌊ỹ(t)⌋+1`),
//! move one step up and then one step right.
//!
//! - 4\) Whenever the path
//! `(⌊x̃(t)⌋,⌊ỹ(t)⌋)`
//! takes a rightward step (i.e., when
//! `⌊x̃(t+ε)⌋=⌊x̃(t)⌋+1` and
//! `⌊ỹ(t+ε)⌋=⌊ỹ(t)⌋`),
//! move one step right.
//!
//! - 5\) Finally, if
//! `(x_1+1/2) mod 1≥(y_1+1/2) mod 1`, move one step left (thereby
//! cancelling the previous move, which was one step right). You will now be
//! at the point `(round(x_1),round(y_1))`.
//!
//! # §461
//!
//! In order to validate the assumption that `round(x(t))` and `round(y(t))`
//! don’t both jump simultaneously, we shall consider that a coordinate pair
//! `(x,y)` actually represents `(x+ε,y+εδ)`, where
//! `ε` and `δ` are extremely small positive numbers—so small
//! that their precise values never matter.  This convention makes rounding
//! unambiguous, since there is always a unique integer point nearest to any
//! given scaled numbers `(x,y)`.
//!
//! When coordinates are transformed so that METAFONT needs to work only in “first
//! octant” directions, the transformations involve negating `x`, negating `y`,
//! and/or interchanging `x` with `y`. Corresponding adjustments to the
//! rounding conventions must be made so that consistent values will be
//! obtained. For example, suppose that we’re working with coordinates that
//! have been transformed so that a third-octant curve travels in first-octant
//! directions. The skewed coordinates `(x,y)` in our data structure represent
//! unskewed coordinates `(-y,x+y)`, which are actually `(-y+ε, x+y+εδ)`. We should therefore round as if our skewed coordinates
//! were `(x+ε+εδ,y-ε)` instead of `(x,y)`. The following
//! table shows how the skewed coordinates should be perturbed when rounding
//! decisions are made:
//!
//! ~~~text
//! \vcenter{\halign{#\hfil&&\quad$#$\hfil&\hskip4em#\hfil\cr
//! |first_octant|&(x+\epsilon-\epsilon\delta,y+\epsilon\delta)&
//!  |fifth_octant|&(x-\epsilon+\epsilon\delta,y-\epsilon\delta)\cr
//! |second_octant|&(x-\epsilon+\epsilon\delta,y+\epsilon)&
//!  |sixth_octant|&(x+\epsilon-\epsilon\delta,y-\epsilon)\cr
//! |third_octant|&(x+\epsilon+\epsilon\delta,y-\epsilon)&
//!  |seventh_octant|&(x-\epsilon-\epsilon\delta,y+\epsilon)\cr
//! |fourth_octant|&(x-\epsilon-\epsilon\delta,y+\epsilon\delta)&
//!  |eighth_octant|&(x+\epsilon+\epsilon\delta,y-\epsilon\delta)\cr}}
//! ~~~
//!
//! Four small arrays are set up so that the rounding operations will be
//! fairly easy in any given octant.
//!
//! # §462
//!
//! Here `xy_corr` is 1 if and only if the `x` component of a skewed coordinate
//! is to be decreased by an infinitesimal amount; `y_corr` is similar, but for
//! the `y` components. The other tables are set up so that the condition
//!
//! ~~~text
//! (x+y+half_unit) mod unity≥(y+half_unit) mod unity
//! ~~~
//!
//! is properly perturbed to the condition
//!
//! ~~~text
//! (x+y+half_unit-x_corr-y_corr) mod unity≥(y+half_unit-y_corr) mod unity+z_corr.
//! ~~~
//!
//! # §464
//!
//! The outputs `(m1,n1,d1)` of `end_round` will sometimes be moved
//! to `(m0,n0,d0)`.
//!
//! # §468
//!
//! Finally we perform the five-step process that was explained at
//! the very beginning of this part of the program.
use super::*;
impl Mf {
    /// Here’s a procedure that handles the details of rounding at the
    /// endpoints: Given skewed coordinates `(x,y)`, it sets `(m1,n1)`
    /// to the corresponding rounded lattice points, taking the current
    /// `octant` into account. Global variable `d1` is also set to 1 if
    /// `(x+y+1/2) mod 1≥(y+1/2) mod 1`.
    ///
    /// §463
    pub fn end_round(&mut self, mut x: i32, mut y: i32) {
        y = y + 32768 - self.y_corr[(self.octant - 1) as usize] as i32;
        x = x + y - self.x_corr[(self.octant - 1) as usize] as i32;
        self.m1 = self.floor_unscaled(x);
        self.n1 = self.floor_unscaled(y);
        if x - 65536 * self.m1
            >= y - 65536 * self.n1 + self.z_corr[(self.octant - 1) as usize] as i32
        {
            self.d1 = 1;
        } else {
            self.d1 = 0;
        };
    }
    /// We’re ready now to fill the pixels enclosed by a given cycle spec `h`;
    /// the knot list that represents the cycle is destroyed in the process.
    /// The edge structure that gets all the resulting data is `cur_edges`,
    /// and the edges are weighted by `cur_wt`.
    ///
    /// §465
    pub fn fill_spec(&mut self, mut h: i32) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut s: i32 = 0;
        if self.internal[9] > 0 {
            self.begin_edge_tracing();
        }
        p = h;
        loop {
            self.octant = self.left_x(p);
            q = p;
            while self.right_type(q) != ENDPOINT {
                q = self.link(q);
            }
            if q != p {
                self.end_round(self.x_coord(p), self.y_coord(p));
                self.m0 = self.m1;
                self.n0 = self.n1;
                self.d0 = self.d1;
                self.end_round(self.x_coord(q), self.y_coord(q));
                if self.n1 - self.n0 >= MOVE_SIZE {
                    self.overflow(540, MOVE_SIZE);
                }
                self.move_[0] = self.d0;
                self.move_ptr = 0;
                r = p;
                loop {
                    s = self.link(r);
                    self.make_moves(
                        self.x_coord(r),
                        self.right_x(r),
                        self.left_x(s),
                        self.x_coord(s),
                        self.y_coord(r) + 32768,
                        self.right_y(r) + 32768,
                        self.left_y(s) + 32768,
                        self.y_coord(s) + 32768,
                        self.xy_corr[(self.octant - 1) as usize] as i32,
                        self.y_corr[(self.octant - 1) as usize] as i32,
                    );
                    r = s;
                    if r == q {
                        break;
                    }
                };
                self.move_[self.move_ptr as usize] = self
                    .move_[self.move_ptr as usize] - self.d1;
                if self.internal[34] > 0 {
                    self.smooth_moves(0, self.move_ptr);
                }
                self.move_to_edges(self.m0, self.n0, self.m1, self.n1);
            }
            p = self.link(q);
            if p == h {
                break;
            }
        };
        self.toss_knot_list(h);
        if self.internal[9] > 0 {
            self.end_edge_tracing();
        }
    }
}
