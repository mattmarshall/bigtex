//! Filling a contour.
//!
//! Methods of [`Mf`]:
//!
//! - [`fill_spec`](crate::Mf::fill_spec): We’re ready now to fill the pixels enclosed by a given cycle spec `h`; the knot list that represents the cycle is destroyed in the process.
//!
//! # Filling a contour
//!
//! Part 22 of the book, §460 to §468.
//!
//! ## §460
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
//! design of algorithms. The [`make_spec`] routine gives us skewed coordinates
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
//! ## §461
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
//! ## §462
//!
//! Here [`xy_corr`] is 1 if and only if the `x` component of a skewed coordinate
//! is to be decreased by an infinitesimal amount; [`y_corr`] is similar, but for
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
//! ## §464
//!
//! The outputs `(m1,n1,d1)` of [`end_round`] will sometimes be moved
//! to `(m0,n0,d0)`.
//!
//! ## §468
//!
//! Finally we perform the five-step process that was explained at
//! the very beginning of this part of the program.
//!
//! [`end_round`]: crate::edges::fill::Fill::end_round
//! [`make_spec`]: crate::Mf::make_spec
//! [`xy_corr`]: field@crate::edges::fill::Fill::xy_corr
//! [`y_corr`]: field@crate::edges::fill::Fill::y_corr

use crate::Mf;
use crate::config::MOVE_SIZE;
use crate::arith::{Scaled, floor_unscaled};
use crate::errors::Exit;
use crate::memory::Pointer;
use crate::paths::ENDPOINT;
use crate::edges::Edges;
use pascal_rt::boxed;

/// Filling a contour.
pub struct Fill {
    /// §461
    pub y_corr: Box<[u8]>,
    /// §461
    pub xy_corr: Box<[u8]>,
    /// §461
    pub z_corr: Box<[u8]>,
    /// §461
    pub x_corr: Box<[i16]>,
    /// Lattice point coordinates.
    ///
    /// §464
    pub m0: i32,
    /// Lattice point coordinates.
    ///
    /// §464
    pub n0: i32,
    /// Lattice point coordinates.
    ///
    /// §464
    pub m1: i32,
    /// Lattice point coordinates.
    ///
    /// §464
    pub n1: i32,
    /// Displacement corrections.
    ///
    /// §464
    pub d0: i32,
    /// Displacement corrections.
    ///
    /// §464
    pub d1: i32,
}

impl Default for Fill {
    fn default() -> Self {
        Fill {
            y_corr: boxed(8),
            xy_corr: boxed(8),
            z_corr: boxed(8),
            x_corr: boxed(8),
            m0: 0,
            n0: 0,
            m1: 0,
            n1: 0,
            d0: 0,
            d1: 0,
        }
    }
}

impl Fill {
    /// Here’s a procedure that handles the details of rounding at the
    /// endpoints: Given skewed coordinates `(x,y)`, it sets `(m1,n1)`
    /// to the corresponding rounded lattice points, taking the current
    /// [`octant`] into account. Global variable `d1` is also set to 1 if
    /// `(x+y+1/2) mod 1≥(y+1/2) mod 1`.
    ///
    /// §463
    ///
    /// [`octant`]: field@crate::edges::Edges::octant
    pub fn end_round(&mut self, mut x: Scaled, mut y: Scaled, edges: &mut Edges) {
        y = y + 32768 - Scaled(self.y_corr[(edges.octant - 1) as usize] as i32);
        x = x + y - Scaled(self.x_corr[(edges.octant - 1) as usize] as i32);
        self.m1 = floor_unscaled(x);
        self.n1 = floor_unscaled(y);
        if x - Scaled(65536 * self.m1)
            >= y - Scaled(65536 * self.n1)
                + Scaled(self.z_corr[(edges.octant - 1) as usize] as i32)
        {
            self.d1 = 1;
        } else {
            self.d1 = 0;
        };
    }
}

/// # Filling a contour
///
/// See [`edges::fill`](crate::edges::fill).
impl Mf {
    /// We’re ready now to fill the pixels enclosed by a given cycle spec `h`;
    /// the knot list that represents the cycle is destroyed in the process.
    /// The edge structure that gets all the resulting data is [`cur_edges`],
    /// and the edges are weighted by [`cur_wt`].
    ///
    /// §465
    ///
    /// [`cur_edges`]: field@crate::edges::Edges::cur_edges
    /// [`cur_wt`]: field@crate::edges::Edges::cur_wt
    pub fn fill_spec(&mut self, mut h: Pointer) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        if self.internals.internal[9] > 0 {
            self.begin_edge_tracing();
        }
        p = h;
        loop {
            self.edges.octant = self.memory.left_x(p).0;
            q = p;
            while self.memory.right_type(q) != ENDPOINT {
                q = self.memory.link(q);
            }
            if q != p {
                self.fill
                    .end_round(
                        self.memory.x_coord(p),
                        self.memory.y_coord(p),
                        &mut self.edges,
                    );
                self.fill.m0 = self.fill.m1;
                self.fill.n0 = self.fill.n1;
                self.fill.d0 = self.fill.d1;
                self.fill
                    .end_round(
                        self.memory.x_coord(q),
                        self.memory.y_coord(q),
                        &mut self.edges,
                    );
                if self.fill.n1 - self.fill.n0 >= MOVE_SIZE {
                    return Err(Exit::Overflow(540, MOVE_SIZE));
                }
                self.moves.move_[0] = self.fill.d0;
                self.moves.move_ptr = 0;
                r = p;
                loop {
                    s = self.memory.link(r);
                    self.moves
                        .make_moves(
                            self.memory.x_coord(r),
                            self.memory.right_x(r),
                            self.memory.left_x(s),
                            self.memory.x_coord(s),
                            self.memory.y_coord(r) + 32768,
                            self.memory.right_y(r) + 32768,
                            self.memory.left_y(s) + 32768,
                            self.memory.y_coord(s) + 32768,
                            self.fill.xy_corr[(self.edges.octant - 1) as usize] as i32,
                            self.fill.y_corr[(self.edges.octant - 1) as usize] as i32,
                            &mut self.functions,
                        )?;
                    r = s;
                    if r == q {
                        break;
                    }
                };
                self.moves.move_[self.moves.move_ptr as usize] = self
                    .moves
                    .move_[self.moves.move_ptr as usize] - self.fill.d1;
                if self.internals.internal[34] > 0 {
                    self.moves.smooth_moves(0, self.moves.move_ptr);
                }
                self.move_to_edges(
                    self.fill.m0,
                    self.fill.n0,
                    self.fill.m1,
                    self.fill.n1,
                )?;
            }
            p = self.memory.link(q);
            if p == h {
                break;
            }
        };
        self.memory.toss_knot_list(h);
        if self.internals.internal[9] > 0 {
            self.end_edge_tracing();
        }
        Ok(())
    }
}
