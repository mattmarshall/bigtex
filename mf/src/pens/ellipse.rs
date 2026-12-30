//! Elliptical pens.
//!
//! Methods of [`Mf`]:
//!
//! - [`make_ellipse`](crate::Mf::make_ellipse): The `make_ellipse` subroutine produces a pointer to a cyclic path whose vertices define a polygon suitable for envelopes.
//!
//! # Elliptical pens
//!
//! Part 25 of the book, §524 to §537.
//!
//! ## §524
//!
//! To get the envelope of a cyclic path with respect to an ellipse, METAFONT calculates the envelope with respect to a polygonal approximation to
//! the ellipse, using an approach due to John Hobby (Ph.D. thesis,
//! Stanford University, 1985).
//! This has two important advantages over trying to obtain the “exact”
//! envelope:
//!
//! - 1)It gives better results, because the polygon has been
//! designed to counteract problems that arise from digitization; the
//! polygon includes sub-pixel corrections to an exact ellipse that make
//! the results essentially independent of where the path falls on the raster.
//! For example, the exact envelope with respect to a pen of diameter 1
//! blackens a pixel if and only if the path intersects a circle of diameter 1
//! inscribed in that pixel; the resulting pattern has “blots” when the path
//! is traveling diagonally in unfortunate raster positions. A much better
//! result is obtained when pixels are blackened only when the path intersects
//! an inscribed *diamond* of diameter 1. Such a diamond is precisely
//! the polygon that METAFONT uses in the special case of a circle whose diameter is 1.
//!
//! - 2)Polygonal envelopes of cubic splines are cubic
//! splines, hence it isn’t necessary to introduce completely different
//! routines. By contrast, exact envelopes of cubic splines with respect
//! to circles are complicated curves, more difficult to plot than cubics.
//!
//! ## §525
//!
//! Hobby’s construction involves some interesting number theory.
//! If `u` and `v` are relatively prime integers, we divide the
//! set of integer points `(m,n)` into equivalence classes by saying
//! that `(m,n)` belongs to class `um+vn`. Then any two integer points
//! that lie on a line of slope `-u/v` belong to the same class, because
//! such points have the form `(m+tv,n-tu)`. Neighboring lines of slope `-u/v`
//! that go through integer points are separated by distance `1/√u^2+v^2`
//! from each other, and these lines are perpendicular to lines of slope `v/u`.
//! If we start at the origin and travel a distance `k/√u^2+v^2` in
//! direction `(u,v)`, we reach the line of slope `-u/v` whose points
//! belong to class `k`.
//!
//! For example, let `u=2` and `v=3`. Then the points `(0,0)`, `(3,-2)`,
//! `…` belong to class 0; the points `(-1,1)`, `(2,-1)`, `…` belong
//! to class 1; and the distance between these two lines is `1/√13`.
//! The point `(2,3)` itself belongs to class 13, hence its distance from
//! the origin is `13/√13=√13` (which we already knew).
//!
//! Suppose we wish to plot envelopes with respect to polygons with
//! integer vertices. Then the best polygon for curves that travel in
//! direction `(v,-u)` will contain the points of class `k` such that
//! `k/√u^2+v^2` is as close as possible to `d`, where `d` is the
//! maximum distance of the given ellipse from the line `ux+vy=0`.
//!
//! ~~~text
//! The |fillin| correction assumes that a diagonal line has an
//! apparent thickness $$2f\cdot\min(\vert u\vert,\vert v\vert)/\psqrt{u^2+v^2}$$
//! greater than would be obtained with truly square pixels. (If a
//! white pixel at an exterior corner is assumed to have apparent
//! darkness $f_1$ and a black pixel at an interior corner is assumed
//! to have apparent darkness $1-f_2$, then $f=f_1-f_2$ is the |fillin|
//! parameter.) Under this assumption we want to choose $k$ so that
//! $\bigl(k+2f\cdot\min(\vert u\vert,\vert v\vert)\bigr)\big/\psqrt{u^2+v^2}$
//! is as close as possible to $d$.
//! ~~~
//!
//! Integer coordinates for the vertices work nicely because the thickness of
//! the envelope at any given slope is independent of the position of the
//! path with respect to the raster. It turns out, in fact, that the same
//! property holds for polygons whose vertices have coordinates that are
//! integer multiples of `1/2`, because ellipses are symmetric about
//! the origin. It’s convenient to double all dimensions and require the
//! resulting polygon to have vertices with integer coordinates. For example,
//! to get a circle of *diameter* `r`, we shall compute integer
//! coordinates for a circle of *radius* `r`. The circle of radius `r`
//! will want to be represented by a polygon that contains the boundary
//! points `(0,±r)` and `(±r,0)`; later we will divide everything
//! by 2 and get a polygon with `(0,±1/2r)` and `(±1/2r,0)`
//! on its boundary.
//!
//! ## §526
//!
//! In practice the important slopes are those having small values of
//! `u` and `v`; these make regular patterns in which our eyes quickly
//! spot irregularities. For example, horizontal and vertical lines
//! (when `u=0` and `|v|=1`, or `|u|=1` and `v=0`)
//! are the most important; diagonal lines (when `|u|=|v|=1`)
//! are next; and then come lines with slope `±2` or `±1/2`.
//!
//! The nicest way to generate all rational directions having small
//! numerators and denominators is to generalize the Stern–Brocot tree
//! \[cf. *Concrete Mathematics*, section 4.5\]
//! to a “Stern–Brocot wreath” as follows: Begin with four nodes
//! arranged in a circle, containing the respective directions
//! `(u,v)=(1,0)`, `(0,1)`, `(-1,0)`, and `(0,-1)`. Then between pairs of
//! consecutive terms `(u,v)` and `(u',v')` of the wreath, insert the
//! direction `(u+u',v+v')`; continue doing this until some stopping
//! criterion is fulfilled.
//!
//! It is not difficult to verify that, regardless of the stopping
//! criterion, consecutive directions `(u,v)` and `(u',v')` of this
//! wreath will always satisfy the relation `uv'-u'v=1`. Such pairs
//! of directions have a nice property with respect to the equivalence
//! classes described above. Let `l` be a line of equivalent integer points
//! `(m+tv,n-tu)` with respect to `(u,v)`, and let `l'` be a line of
//! equivalent integer points `(m'+tv',n'-tu')` with respect to `(u',v')`.
//! Then `l` and `l'` intersect in an integer point `(m'',n'')`, because
//! the determinant of the linear equations for intersection is `uv'-u'v=1`.
//! Notice that the class number of `(m'',n'')` with respect to `(u+u',v+v')`
//! is the sum of its class numbers with respect to `(u,v)` and `(u',v')`.
//! Moreover, consecutive points on `l` and `l'` belong to classes that
//! differ by exactly 1 with respect to `(u+u',v+v')`.
//!
//! This leads to a nice algorithm in which we construct a polygon having
//! “correct” class numbers for as many small-integer directions `(u,v)`
//! as possible: Assuming that lines `l` and `l'` contain points of the
//! correct class for `(u,v)` and `(u',v')`, respectively, we determine
//! the intersection `(m'',n'')` and compute its class with respect to
//! `(u+u',v+v')`. If the class is too large to be the best approximation,
//! we move back the proper number of steps from `(m'',n'')` toward smaller
//! class numbers on both `l` and `l'`, unless this requires moving to points
//! that are no longer in the polygon; in this way we arrive at two points that
//! determine a line `l''` having the appropriate class. The process continues
//! recursively, until it cannot proceed without removing the last remaining
//! point from the class for `(u,v)` or the class for `(u',v')`.
//!
//! ## §528
//!
//! A special data structure is used only with [`make_ellipse`]: The
//! [`right_x`], [`left_x`], [`right_y`], and [`left_y`] fields of knot nodes
//! are renamed `right_u`, `left_v`, `right_class`, and `left_length`,
//! in order to store information that simplifies the necessary computations.
//!
//! If `p` and `q` are consecutive knots in this data structure, the
//! [`x_coord`] and [`y_coord`] fields of `p` and `q` contain current vertices
//! of the polygon; their values are integer multiples
//! of `half_unit`. Both of these vertices belong to equivalence class
//! `right_class(p)` with respect to the direction
//! `(``right_u(p),left_v(q)``)`. The number of points of this class
//! on the line from vertex `p` to vertex `q` is `1+left_length(q)`.
//! In particular, `left_length(q)=0` means that [`x_coord(p)=x_coord(q)`]
//! and [`y_coord(p)=y_coord(q)`]; such duplicate vertices will be
//! discarded during the course of the algorithm.
//!
//! The contents of `right_u(p)` and `left_v(q)` are integer multiples
//! of `half_unit`, just like the coordinate fields. Hence, for example,
//! the point `(`[`x_coord(p)-left_v(q),y_coord(p)+right_u(p)`]`)`
//! also belongs to class number `right_class(p)`. This point is one
//! step closer to the vertex in node `q`; it equals that vertex
//! if and only if `left_length(q)=1`.
//!
//! The [`left_type`] and [`right_type`] fields are not used, but [`link`]
//! has its normal meaning.
//!
//! To start the process, we create four nodes for the three directions
//! `(0,-1)`, `(1,0)`, and `(0,1)`. The corresponding vertices are
//! `(-α,-β)`, `(γ,-β)`, `(γ,β)`, and
//! `(α,β)`, where `(α,β)` is a half-integer approximation
//! to where the ellipse rises highest above the `x`-axis, and where
//! `γ` is a half-integer approximation to the maximum `x` coordinate
//! of the ellipse. The fourth of these nodes is not actually calculated
//! if the ellipse has axis symmetry.
//!
//! ## §529
//!
//! One of the important invariants of the pen data structure is that
//! the points are distinct. We may need to correct the pen specification
//! in order to avoid this. (The result of `pencircle` will always be at
//! least one pixel wide and one pixel tall, although `makepen` is
//! capable of producing smaller pens.)
//!
//! ## §530
//!
//! If `a` and `b` are the semi-major and semi-minor axes,
//! the given ellipse rises highest above the `x`-axis at the point
//! `((a^2-b^2)sin θcos θ/ρ)+iρ`, where
//! `ρ=√(asin θ)^2+(bcos θ)^2`. It reaches
//! furthest to the right of the `y`-axis at the point
//! `σ+i(a^2-b^2)sin θcos θ/σ`, where
//! `σ=√(acos θ)^2+(bsin θ)^2`.
//!
//! ## §531
//!
//! Now `p`, `q`, and `r` march through the list, always representing
//! three consecutive vertices and two consecutive slope directions.
//! When a new slope is interpolated, we back up slightly, until
//! further refinement is impossible; then we march forward again.
//! The somewhat magical operations performed in this part of the
//! algorithm are justified by the theory sketched earlier.
//! Complications arise only from the need to keep zero-length lines
//! out of the final data structure.
//!
//! ## §532
//!
//! The appearance of a zero-length line means that we should advance `p`
//! past it. We must not try to straddle a missing direction, because the
//! algorithm works only on consecutive pairs of directions.
//!
//! ## §533
//!
//! The ‘`div` 8’ near the end of this step comes from
//! the fact that [`delta`] is scaled by `2^15` and `d` by `2^16`,
//! while [`take_fraction`] removes a scale factor of `2^28`.
//! We also make sure that `d≥max(|u|,|v|)`, so that
//! the pen will always include a circular pen of diameter 1 as a subset;
//! then it won’t be possible to get disconnected path envelopes.
//!
//! ## §534
//!
//! At this point there’s a line of length `<=delta` from vertex `p`
//! to vertex `q`, orthogonal to direction `(``right_u(p),left_v(q)``)`;
//! and there’s a line of length `>=delta` from vertex `q`
//! to vertex `r`, orthogonal to direction `(``right_u(q),left_v(r)``)`.
//! The best line to direction `(u,v)` should replace the line from
//! `p` to `q`; this new line will have the same length as the old.
//!
//! ## §535
//!
//! Here is the main case, now that we have dealt with the exception:
//! We insert a new line of length [`delta`] for direction `(u,v)`, decreasing
//! each of the adjacent lines by [`delta`] steps.
//!
//! ## §536
//!
//! Only the coordinates need to be copied, not the class numbers and other stuff.
//! At this point either [`link(p)`] or [`link(link(p))`] is `null`.
//!
//! ## §537
//!
//! Now we use a somewhat tricky fact: The pointer `q` will be null if and
//! only if the line for the final direction `(0,1)` has been removed. If
//! that line still survives, it should be combined with a possibly
//! surviving line in the initial direction `(0,-1)`.
//!
//! [`delta`]: field@crate::paths::controls::ControlPoints::delta
//! [`left_type`]: crate::memory::Memory::left_type
//! [`left_x`]: crate::memory::Memory::left_x
//! [`left_y`]: crate::memory::Memory::left_y
//! [`link`]: crate::memory::Memory::link
//! [`link(link(p))`]: crate::memory::Memory::link
//! [`link(p)`]: crate::memory::Memory::link
//! [`make_ellipse`]: crate::Mf::make_ellipse
//! [`right_type`]: crate::memory::Memory::right_type
//! [`right_x`]: crate::memory::Memory::right_x
//! [`right_y`]: crate::memory::Memory::right_y
//! [`take_fraction`]: crate::arith::Arithmetic::take_fraction
//! [`x_coord`]: crate::memory::Memory::x_coord
//! [`x_coord(p)-left_v(q),y_coord(p)+right_u(p)`]: crate::memory::Memory::x_coord
//! [`x_coord(p)=x_coord(q)`]: crate::memory::Memory::x_coord
//! [`y_coord`]: crate::memory::Memory::y_coord
//! [`y_coord(p)=y_coord(q)`]: crate::memory::Memory::y_coord

use crate::Mf;
use crate::config::MEM_MIN;
use crate::arith::{Fraction, Scaled};
use crate::errors::Exit;
use crate::memory::Pointer;
use crate::paths::KNOT_NODE_SIZE;
use pascal_rt::odd;

/// # Elliptical pens
///
/// See [`pens::ellipse`](crate::pens::ellipse).
impl Mf {
    /// The `make_ellipse` subroutine produces a pointer to a cyclic path
    /// whose vertices define a polygon suitable for envelopes. The control
    /// points on this path will be ignored; in fact, the fields in knot nodes
    /// that are usually reserved for control points are occupied by other
    /// data that helps `make_ellipse` compute the desired polygon.
    ///
    /// Parameters `major_axis` and `minor_axis` define the axes of the ellipse;
    /// and parameter `theta` is an angle by which the ellipse is rotated
    /// counterclockwise. If `theta=0`, the ellipse has the equation
    /// `(x/a)^2+(y/b)^2=1`, where `a=major_axis/2` and `b=minor_axis/2`.
    /// In general, the points of the ellipse are generated in the complex plane
    /// by the formula `e^(iθ)(acos t+ibsin t)`, as `t` ranges over all
    /// angles. Notice that if `major_axis=minor_axis=d`, we obtain a circle
    /// of diameter `d`, regardless of the value of `theta`.
    ///
    /// The method sketched above is used to produce the elliptical polygon,
    /// except that the main work is done only in the halfplane obtained from
    /// the three starting directions `(0,-1)`, `(1,0)`, `(0,1)`. Since the ellipse
    /// has circular symmetry, we use the fact that the last half of the polygon
    /// is simply the negative of the first half. Furthermore, we need to compute only
    /// one quarter of the polygon if the ellipse has axis symmetry.
    ///
    /// §527
    pub fn make_ellipse(
        &mut self,
        mut major_axis: Scaled,
        mut minor_axis: Scaled,
        mut theta: i32,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut h: Pointer = Pointer(0);
        let mut alpha: i32 = 0;
        let mut beta: i32 = 0;
        let mut gamma: i32 = 0;
        let mut delta: i32 = 0;
        let mut c: i32 = 0;
        let mut d: i32 = 0;
        let mut u: i32 = 0;
        let mut v: i32 = 0;
        let mut symmetric: bool = false;
        if major_axis == minor_axis || theta % 94371840 == 0 {
            symmetric = true;
            alpha = 0;
            if odd(theta / 94371840) {
                beta = major_axis.0;
                gamma = minor_axis.0;
                self.functions.n_sin = Fraction(268435456);
                self.functions.n_cos = Fraction(0);
            } else {
                beta = minor_axis.0;
                gamma = major_axis.0;
                theta = 0;
            };
        } else {
            symmetric = false;
            self.functions.n_sin_cos(theta, &mut self.arith);
            gamma = self.arith.take_fraction(major_axis.0, self.functions.n_sin);
            delta = self.arith.take_fraction(minor_axis.0, self.functions.n_cos);
            beta = self.arith.pyth_add(gamma, delta);
            alpha = {
                let t2 = {
                    let t0 = major_axis.0;
                    let t1 = self.arith.make_fraction(gamma, beta);
                    self.arith.take_fraction(t0, t1)
                };
                self.arith.take_fraction(t2, self.functions.n_cos)
            }
                - {
                    let t5 = {
                        let t3 = minor_axis.0;
                        let t4 = self.arith.make_fraction(delta, beta);
                        self.arith.take_fraction(t3, t4)
                    };
                    self.arith.take_fraction(t5, self.functions.n_sin)
                };
            alpha = (alpha + 32768) / 65536;
            gamma = {
                let t6 = self.arith.take_fraction(major_axis.0, self.functions.n_cos);
                let t7 = self.arith.take_fraction(minor_axis.0, self.functions.n_sin);
                self.arith.pyth_add(t6, t7)
            };
        };
        beta = (beta + 32768) / 65536;
        gamma = (gamma + 32768) / 65536;
        p = self.get_node(KNOT_NODE_SIZE)?;
        q = self.get_node(KNOT_NODE_SIZE)?;
        r = self.get_node(KNOT_NODE_SIZE)?;
        if symmetric {
            s = Pointer(MEM_MIN);
        } else {
            s = self.get_node(KNOT_NODE_SIZE)?;
        };
        h = p;
        self.memory.set_link(p, q);
        self.memory.set_link(q, r);
        self.memory.set_link(r, s);
        if beta == 0 {
            beta = 1;
        }
        if gamma == 0 {
            gamma = 1;
        }
        if gamma <= (alpha).abs() {
            if alpha > 0 {
                alpha = gamma - 1;
            } else {
                alpha = 1 - gamma;
            };
        }
        self.memory.set_x_coord(p, Scaled(-(alpha * 32768)));
        self.memory.set_y_coord(p, Scaled(-(beta * 32768)));
        self.memory.set_x_coord(q, Scaled(gamma * 32768));
        self.memory.set_y_coord(q, self.memory.y_coord(p));
        self.memory.set_x_coord(r, self.memory.x_coord(q));
        self.memory.set_right_x(p, Scaled(0));
        self.memory.set_left_x(q, Scaled(-32768));
        self.memory.set_right_x(q, Scaled(32768));
        self.memory.set_left_x(r, Scaled(0));
        self.memory.set_right_x(r, Scaled(0));
        self.memory.set_right_y(p, Scaled(beta));
        self.memory.set_right_y(q, Scaled(gamma));
        self.memory.set_right_y(r, Scaled(beta));
        self.memory.set_left_y(q, Scaled(gamma + alpha));
        if symmetric {
            self.memory.set_y_coord(r, Scaled(0));
            self.memory.set_left_y(r, Scaled(beta));
        } else {
            self.memory.set_y_coord(r, -self.memory.y_coord(p));
            self.memory.set_left_y(r, Scaled(beta + beta));
            self.memory.set_x_coord(s, -self.memory.x_coord(p));
            self.memory.set_y_coord(s, self.memory.y_coord(r));
            self.memory.set_left_x(s, Scaled(32768));
            self.memory.set_left_y(s, Scaled(gamma - alpha));
        };
        'l30: loop {
            u = (self.memory.right_x(p) + self.memory.right_x(q)).0;
            v = (self.memory.left_x(q) + self.memory.left_x(r)).0;
            c = (self.memory.right_y(p) + self.memory.right_y(q)).0;
            delta = self.arith.pyth_add(u, v);
            if major_axis == minor_axis {
                d = major_axis.0;
            } else {
                if theta == 0 {
                    alpha = u;
                    beta = v;
                } else {
                    alpha = self.arith.take_fraction(u, self.functions.n_cos)
                        + self.arith.take_fraction(v, self.functions.n_sin);
                    beta = self.arith.take_fraction(v, self.functions.n_cos)
                        - self.arith.take_fraction(u, self.functions.n_sin);
                };
                alpha = self.arith.make_fraction(alpha, delta).0;
                beta = self.arith.make_fraction(beta, delta).0;
                d = {
                    let t8 = self.arith.take_fraction(major_axis.0, Fraction(alpha));
                    let t9 = self.arith.take_fraction(minor_axis.0, Fraction(beta));
                    self.arith.pyth_add(t8, t9)
                };
            };
            alpha = (u).abs();
            beta = (v).abs();
            if alpha < beta {
                alpha = (v).abs();
                beta = (u).abs();
            }
            if self.internals.internal[37] != 0 {
                d = d
                    - {
                        let t12 = self.internals.internal[37].0;
                        let t13 = self.arith.make_fraction(beta + beta, delta);
                        self.arith.take_fraction(t12, t13)
                    };
            }
            d = self.arith.take_fraction((d + 4) / 8, Fraction(delta));
            alpha = alpha / 32768;
            if d < alpha {
                d = alpha;
            }
            delta = c - d;
            if delta > 0 {
                if delta > self.memory.left_y(r).0 {
                    delta = self.memory.left_y(r).0;
                }
                if delta >= self.memory.left_y(q).0 {
                    delta = self.memory.left_y(q).0;
                    self.memory.set_right_y(p, Scaled(c - delta));
                    self.memory.set_right_x(p, Scaled(u));
                    self.memory.set_left_x(q, Scaled(v));
                    self.memory
                        .set_x_coord(
                            q,
                            self.memory.x_coord(q) - delta * self.memory.left_x(r),
                        );
                    self.memory
                        .set_y_coord(
                            q,
                            self.memory.y_coord(q) + delta * self.memory.right_x(q),
                        );
                    self.memory.set_left_y(r, self.memory.left_y(r) - Scaled(delta));
                } else {
                    s = self.get_node(KNOT_NODE_SIZE)?;
                    self.memory.set_link(p, s);
                    self.memory.set_link(s, q);
                    self.memory
                        .set_x_coord(
                            s,
                            self.memory.x_coord(q) + delta * self.memory.left_x(q),
                        );
                    self.memory
                        .set_y_coord(
                            s,
                            self.memory.y_coord(q) - delta * self.memory.right_x(p),
                        );
                    self.memory
                        .set_x_coord(
                            q,
                            self.memory.x_coord(q) - delta * self.memory.left_x(r),
                        );
                    self.memory
                        .set_y_coord(
                            q,
                            self.memory.y_coord(q) + delta * self.memory.right_x(q),
                        );
                    self.memory.set_left_x(s, self.memory.left_x(q));
                    self.memory.set_right_x(s, Scaled(u));
                    self.memory.set_left_x(q, Scaled(v));
                    self.memory.set_right_y(s, Scaled(c - delta));
                    self.memory.set_left_y(s, self.memory.left_y(q) - Scaled(delta));
                    self.memory.set_left_y(q, Scaled(delta));
                    self.memory.set_left_y(r, self.memory.left_y(r) - Scaled(delta));
                };
            } else {
                p = q;
            };
            'l40: loop {
                q = self.memory.link(p);
                if q == MEM_MIN {
                    break 'l30;
                }
                if self.memory.left_y(q) == 0 {
                    self.memory.set_link(p, self.memory.link(q));
                    self.memory.set_right_y(p, self.memory.right_y(q));
                    self.memory.set_right_x(p, self.memory.right_x(q));
                    self.memory.free_node(q, KNOT_NODE_SIZE);
                } else {
                    r = self.memory.link(q);
                    if r == MEM_MIN {
                        break 'l30;
                    }
                    if self.memory.left_y(r) == 0 {
                        self.memory.set_link(p, r);
                        self.memory.free_node(q, KNOT_NODE_SIZE);
                        p = r;
                    } else {
                        break 'l40;
                    };
                };
            };
        };
        if symmetric {
            s = Pointer(MEM_MIN);
            q = h;
            'l31: loop {
                r = self.get_node(KNOT_NODE_SIZE)?;
                self.memory.set_link(r, s);
                s = r;
                self.memory.set_x_coord(s, self.memory.x_coord(q));
                self.memory.set_y_coord(s, -self.memory.y_coord(q));
                if q == p {
                    break 'l31;
                }
                q = self.memory.link(q);
                if self.memory.y_coord(q) == 0 {
                    break 'l31;
                }
            };
            if self.memory.link(p) != MEM_MIN {
                self.memory.free_node(self.memory.link(p), KNOT_NODE_SIZE);
            }
            self.memory.set_link(p, s);
            beta = (-self.memory.y_coord(h)).0;
            while self.memory.y_coord(p).0 != beta {
                p = self.memory.link(p);
            }
            q = self.memory.link(p);
        }
        if q != MEM_MIN {
            if self.memory.right_x(h) == 0 {
                p = h;
                h = self.memory.link(h);
                self.memory.free_node(p, KNOT_NODE_SIZE);
                self.memory.set_x_coord(q, -self.memory.x_coord(h));
            }
            p = q;
        } else {
            q = p;
        };
        r = self.memory.link(h);
        loop {
            s = self.get_node(KNOT_NODE_SIZE)?;
            self.memory.set_link(p, s);
            p = s;
            self.memory.set_x_coord(p, -self.memory.x_coord(r));
            self.memory.set_y_coord(p, -self.memory.y_coord(r));
            r = self.memory.link(r);
            if r == q {
                break;
            }
        };
        self.memory.set_link(p, h);
        ret = h;
        Ok(ret)
    }
}
