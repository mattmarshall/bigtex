//! Part 23: Polygonal pens
//!
//! # §469
//!
//! The next few parts of the program deal with the additional complications
//! associated with “envelopes,” leading up to an algorithm that fills a
//! contour with respect to a pen whose boundary is a convex polygon. The
//! mathematics underlying this algorithm is based on simple aspects of the
//! theory of tracings developed by Leo Guibas, Lyle Ramshaw, and Jorge
//! Stolfi \[“A kinetic framework for computational geometry,”
//! *Proc. IEEE Symp. Foundations of Computer Science 24* (1983),
//! 100–111\].
//!
//! If the vertices of the polygon are `w_0`, `w_1`, …, `w_(n-1)`, `w_n=w_0`,
//! in counterclockwise order, the convexity condition requires that “left
//! turns” are made at each vertex when a person proceeds from `w_0` to
//! `w_1` to `⋯` to `w_n`. The envelope is obtained if we offset a given
//! curve `z(t)` by `w_k` when that curve is traveling in a direction
//! `z'(t)` lying between the directions `w_k-w_(k-1)` and `w_(k+1)-w_k`.
//! At times `t` when the curve direction `z'(t)` increases past
//! `w_(k+1)-w_k`, we temporarily stop plotting the offset curve and we insert
//! a straight line from `z(t)+w_k` to `z(t)+w_(k+1)`; notice that this straight
//! line is tangent to the offset curve. Similarly, when the curve direction
//! decreases past `w_k-w_(k-1)`, we stop plotting and insert a straight
//! line from `z(t)+w_k` to `z(t)+w_(k-1)`; the latter line is actually a
//! “retrograde” step, which won’t be part of the final envelope under
//! METAFONT’s assumptions. The result of this construction is a continuous path
//! that consists of alternating curves and straight line segments. The
//! segments are usually so short, in practice, that they blend with the
//! curves; after all, it’s possible to represent any digitized path as
//! a sequence of digitized straight lines.
//!
//! The nicest feature of this approach to envelopes is that it blends
//! perfectly with the octant subdivision process we have already developed.
//! The envelope travels in the same direction as the curve itself, as we
//! plot it, and we need merely be careful what offset is being added.
//! Retrograde motion presents a problem, but we will see that there is
//! a decent way to handle it.
//!
//! # §470
//!
//! We shall represent pens by maintaining eight lists of offsets,
//! one for each octant direction. The offsets at the boundary points
//! where a curve turns into a new octant will appear in the lists for
//! both octants. This means that we can restrict consideration to
//! segments of the original polygon whose directions aim in the first
//! octant, as we have done in the simpler case when envelopes were not
//! required.
//!
//! An example should help to clarify this situation: Consider the
//! quadrilateral whose vertices are `w_0=(0,-1)`, `w_1=(3,-1)`,
//! `w_2=(6,1)`, and `w_3=(1,2)`. A curve that travels in the first octant
//! will be offset by `w_1` or `w_2`, unless its slope drops to zero
//! en route to the eighth octant; in the latter case we should switch to `w_0` as
//! we cross the octant boundary. Our list for the first octant will
//! contain the three offsets `w_0`, `w_1`, `w_2`. By convention we will
//! duplicate a boundary offset if the angle between octants doesn’t
//! explicitly appear; in this case there is no explicit line of slope 1
//! at the end of the list, so the full list is
//!
//! ~~~text
//! w_0 w_1 w_2 w_2 = (0,-1) (3,-1) (6,1) (6,1).
//! ~~~
//!
//! With skewed coordinates `(u-v,v)` instead of `(u,v)` we obtain the list
//!
//! ~~~text
//! w_0 w_1 w_2 w_2 ↦ (1,-1) (4,-1) (5,1) (5,1),
//! ~~~
//!
//! which is what actually appears in the data structure. In the second
//! octant there’s only one offset; we list it twice (with coordinates
//! interchanged, so as to make the second octant look like the first),
//! and skew those coordinates, obtaining
//!
//! ~~~text
//! \tabskip\centering
//! \halign to\hsize{$\hfil#\;\mapsto\;{}$\tabskip=0pt&
//!   $#\hfil$&\quad in the #\hfil\tabskip\centering\cr
//! w_2\;w_2&(-5,6)\;(-5,6)\cr
//! \noalign{\vskip\belowdisplayskip
//! \vbox{\noindent\strut as the list of transformed and skewed offsets to use
//! when curves travel in the second octant. Similarly, we will have\strut}
//! \vskip\abovedisplayskip}
//! w_2\;w_2&(7,-6)\;(7,-6)&third;\cr
//! w_2\;w_2\;w_3\;w_3&(-7,1)\;(-7,1)\;(-3,2)\;(-3,2)&fourth;\cr
//! w_3\;w_3&(1,-2)\;(1,-2)&fifth;\cr
//! w_3\;w_3\;w_0\;w_0&(-1,1)\;(-1,1)\;(1,0)\;(1,0)&sixth;\cr
//! w_0\;w_0&(1,0)\;(1,0)&seventh;\cr
//! w_0\;w_0&(-1,1)\;(-1,1)&eighth.\cr}
//! ~~~
//!
//! Notice that `w_1` is considered here to be internal to the first octant;
//! it’s not part of the eighth. We could equally well have taken `w_0` out
//! of the first octant list and put it into the eighth; then the first octant
//! list would have been
//!
//! ~~~text
//! w_1 w_1 w_2 w_2 ↦ (4,-1) (4,-1) (5,1) (5,1)
//! ~~~
//!
//! and the eighth octant list would have been
//!
//! ~~~text
//! w_0 w_0 w_1 ↦ (-1,1) (-1,1) (2,1).
//! ~~~
//!
//! Actually, there’s one more complication: The order of offsets is reversed
//! in even-numbered octants, because the transformation of coordinates has
//! reversed counterclockwise and clockwise orientations in those octants.
//! The offsets in the fourth octant, for example, are really `w_3`, `w_3`,
//! `w_2`, `w_2`, not `w_2`, `w_2`, `w_3`, `w_3`.
//!
//! # §471
//!
//! In general, the list of offsets for an octant will have the form
//!
//! ~~~text
//! w_0  w_1  …  w_n  w_(n+1)
//! ~~~
//!
//! (if we renumber the subscripts in each list), where `w_0` and `w_(n+1)`
//! are offsets common to the neighboring lists. We’ll often have `w_0=w_1`
//! and/or `w_n=w_(n+1)`, but the other `w`’s will be distinct. Curves
//! that travel between slope 0 and direction `w_2-w_1` will use offset `w_1`;
//! curves that travel between directions `w_k-w_(k-1)` and `w_(k+1)-w_k` will
//! use offset `w_k`, for `1<k<n`; curves between direction `w_n-w_(n-1)`
//! and slope 1 (actually slope `∞` after skewing) will use offset `w_n`.
//! In even-numbered octants, the directions are actually `w_k-w_(k+1)` instead
//! of `w_(k+1)-w_k`, because the offsets have been listed in reverse order.
//!
//! Each offset `w_k` is represented by skewed coordinates `(u_k-v_k,v_k)`,
//! where `(u_k,v_k)` is the representation of `w_k` after it has been rotated
//! into a first-octant disguise.
//!
//! # §472
//!
//! The top-level data structure of a pen polygon is a 10-word node containing
//! a reference count followed by pointers to the eight offset lists, followed
//! by an indication of the pen’s range of values.
//!
//! If `p` points to such a node, and if the
//! offset list for, say, the fourth octant has entries `w_0`, `w_1`, …,
//! `w_n`, `w_(n+1)`, then `info(p+fourth_octant)` will equal `n`, and
//! `link(p+fourth_octant)` will point to the offset node containing `w_0`.
//! Memory location `p+fourth_octant` is said to be the *header* of
//! the pen-offset list for the fourth octant. Since this is an even-numbered
//! octant, `w_0` is the offset that goes with the fifth octant, and
//! `w_(n+1)` goes with the third.
//!
//! The elements of the offset list themselves are doubly linked 3-word nodes,
//! containing coordinates in their `x_coord` and `y_coord` fields.
//! The two link fields are called `link` and `knil`; if `w` points to
//! the node for `w_k`, then `link(w)` and `knil(w)` point respectively
//! to the nodes for `w_(k+1)` and `w_(k-1)`. If `h` is the list header,
//! `link(h)` points to the node for `w_0` and `knil(link(h))` to the
//! node for `w_(n+1)`.
//!
//! The tenth word of a pen header node contains the maximum absolute value of
//! an `x` or `y` coordinate among all of the unskewed pen offsets.
//!
//! The `link` field of a pen header node should be `null` if and only if
//! the pen is a single point.
//!
//! # §475
//!
//! A null pen polygon, which has just one vertex `(0,0)`, is
//! predeclared for error recovery. It doesn’t need a proper
//! reference count, because the `toss_pen` procedure below
//! will never delete it from memory.
//!
//! # §479
//!
//! There should be exactly one node whose octant number is less than its
//! predecessor in the cycle; that is node `hh`.
//!
//! The loop here will terminate in all cases, but the proof is somewhat tricky:
//! If there are at least two distinct `y` coordinates in the cycle, we will have
//! `o>4` and `o<=4` at different points of the cycle. Otherwise there are
//! at least two distinct `x` coordinates, and we will have `o>2` somewhere,
//! `o<=2` somewhere.
//!
//! # §480
//!
//! We want the octant for `(-dx,-dy)` to be
//! exactly opposite the octant for `(dx,dy)`.
//!
//! # §481
//!
//! Now `q` points to the node that the present octant shares with the previous
//! octant, and `right_type(q)` is the octant code during which `q` should advance.
//! We have set `right_type(q)=0` in the special case that `q` should never advance
//! (because the pen is degenerate).
//!
//! The number of offsets `n` must be smaller than `max_quarterword`, because
//! the `fill_envelope` routine stores `n+1` in the `right_type` field
//! of a knot node.
//!
//! # §482
//!
//! Now `w` points to the node that was inserted most recently, and
//! `k` is the current octant number.
//!
//! # §483
//!
//! We have inserted `n+1` nodes; it remains to duplicate the nodes at the
//! ends, if slopes 0 and `∞` aren’t already represented. At the end of
//! this section the total number of offset nodes should be `n+2`
//! (since we call them `w_0`, `w_1`, …, `w_(n+1)`).
use super::*;
/// §472
pub const COORD_NODE_SIZE: i32 = 3;
/// §472
pub const PEN_NODE_SIZE: i32 = 10;
impl Mf {
    /// §472
    pub fn max_offset(&self, p: i32) -> i32 {
        self.mem[(p + 9) as usize].int()
    }
    /// §472
    pub fn set_max_offset(&mut self, p: i32, v: i32) {
        self.mem[(p + 9) as usize].set_int(v);
    }
    /// The `print_pen` subroutine illustrates these conventions by
    /// reconstructing the vertices of a polygon from METAFONT’s complicated
    /// internal offset representation.
    ///
    /// §473
    pub fn print_pen(&mut self, mut p: i32, mut s: i32, mut nuline: bool) {
        let mut nothing_printed: bool = false;
        let mut k: i32 = 0;
        let mut h: i32 = 0;
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        let mut w: i32 = 0;
        let mut ww: i32 = 0;
        self.print_diagnostic(569, s, nuline);
        nothing_printed = true;
        self.print_ln();
        for i0 in 1..=8 {
            k = i0;
            self.octant = self.octant_code[(k - 1) as usize] as i32;
            h = p + self.octant;
            n = self.info(h);
            w = self.link(h);
            if !odd(k) {
                w = self.info(w);
            }
            for i1 in 1..=n + 1 {
                m = i1;
                if odd(k) {
                    ww = self.link(w);
                } else {
                    ww = self.info(w);
                };
                if self.x_coord(ww) != self.x_coord(w)
                    || self.y_coord(ww) != self.y_coord(w)
                {
                    if nothing_printed {
                        nothing_printed = false;
                    } else {
                        self.print_nl(571);
                    };
                    self.unskew(self.x_coord(ww), self.y_coord(ww), self.octant);
                    self.print_two(self.cur_x, self.cur_y);
                }
                w = ww;
            }
        }
        if nothing_printed {
            w = self.link(p + FIRST_OCTANT);
            self.print_two(self.x_coord(w) + self.y_coord(w), self.y_coord(w));
        }
        self.print_nl(570);
        self.end_diagnostic(true);
    }
    /// That which can be created can be destroyed.
    ///
    /// §487
    pub fn toss_pen(&mut self, mut p: i32) {
        let mut k: i32 = 0;
        let mut w: i32 = 0;
        let mut ww: i32 = 0;
        if p != 3 {
            for i0 in 1..=8 {
                k = i0;
                w = self.link(p + k);
                loop {
                    ww = self.link(w);
                    self.free_node(w, COORD_NODE_SIZE);
                    w = ww;
                    if w == self.link(p + k) {
                        break;
                    }
                };
            }
            self.free_node(p, PEN_NODE_SIZE);
        }
    }
    /// Here’s a trivial subroutine that inserts a copy of an offset
    /// on the `link` side of its clone in the doubly linked list.
    ///
    /// §476
    pub fn dup_offset(&mut self, mut w: i32) {
        let mut r: i32 = 0;
        r = self.get_node(COORD_NODE_SIZE);
        self.set_x_coord(r, self.x_coord(w));
        self.set_y_coord(r, self.y_coord(w));
        self.set_link(r, self.link(w));
        self.set_info(self.link(w), r);
        self.set_info(r, w);
        self.set_link(w, r);
    }
    /// The following algorithm is somewhat more interesting: It converts a
    /// knot list for a cyclic path into a pen polygon, ignoring everything
    /// but the `x_coord`, `y_coord`, and `link` fields. If the given path
    /// vertices do not define a convex polygon, an error message is issued
    /// and the null pen is returned.
    ///
    /// §477
    pub fn make_pen(&mut self, mut h: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut o: i32 = 0;
        let mut oo: i32 = 0;
        let mut k: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut s: i32 = 0;
        let mut w: i32 = 0;
        let mut hh: i32 = 0;
        let mut n: i32 = 0;
        let mut dx: i32 = 0;
        let mut dy: i32 = 0;
        let mut mc: i32 = 0;
        'l40: {
            'l45: {
                q = h;
                r = self.link(q);
                mc = (self.x_coord(h)).abs();
                if q == r {
                    hh = h;
                    self.set_right_type(h, 0);
                    if mc < (self.y_coord(h)).abs() {
                        mc = (self.y_coord(h)).abs();
                    }
                } else {
                    o = 0;
                    hh = MEM_MIN;
                    'l30: loop {
                        s = self.link(r);
                        if mc < (self.x_coord(r)).abs() {
                            mc = (self.x_coord(r)).abs();
                        }
                        if mc < (self.y_coord(r)).abs() {
                            mc = (self.y_coord(r)).abs();
                        }
                        dx = self.x_coord(r) - self.x_coord(q);
                        dy = self.y_coord(r) - self.y_coord(q);
                        if dx == 0 {
                            if dy == 0 {
                                break 'l45;
                            }
                        }
                        if self
                            .ab_vs_cd(
                                dx,
                                self.y_coord(s) - self.y_coord(r),
                                dy,
                                self.x_coord(s) - self.x_coord(r),
                            ) < 0
                        {
                            break 'l45;
                        }
                        if dx > 0 {
                            self.octant = FIRST_OCTANT;
                        } else if dx == 0 {
                            if dy > 0 {
                                self.octant = FIRST_OCTANT;
                            } else {
                                self.octant = 2;
                            };
                        } else {
                            dx = -dx;
                            self.octant = 2;
                        };
                        if dy < 0 {
                            dy = -dy;
                            self.octant += NEGATE_Y;
                        } else if dy == 0 {
                            if self.octant > FIRST_OCTANT {
                                self.octant = 4;
                            }
                        }
                        if dx < dy {
                            self.octant += SWITCH_X_AND_Y;
                        }
                        self.set_right_type(q, self.octant);
                        oo = self.octant_number[(self.octant - 1) as usize] as i32;
                        if o > oo {
                            if hh != MEM_MIN {
                                break 'l45;
                            }
                            hh = q;
                        }
                        o = oo;
                        if q == h && hh != MEM_MIN {
                            break 'l30;
                        }
                        q = r;
                        r = s;
                    };
                };
                if mc >= 268402688 {
                    break 'l45;
                }
                p = self.get_node(PEN_NODE_SIZE);
                q = hh;
                self.set_max_offset(p, mc);
                self.set_info(p, MEM_MIN);
                if self.link(q) != q {
                    self.set_link(p, 1);
                }
                for i0 in 1..=8 {
                    k = i0;
                    self.octant = self.octant_code[(k - 1) as usize] as i32;
                    n = 0;
                    h = p + self.octant;
                    'l31: loop {
                        r = self.get_node(COORD_NODE_SIZE);
                        self.skew(self.x_coord(q), self.y_coord(q), self.octant);
                        self.set_x_coord(r, self.cur_x);
                        self.set_y_coord(r, self.cur_y);
                        if n == 0 {
                            self.set_link(h, r);
                        } else if odd(k) {
                            self.set_link(w, r);
                            self.set_info(r, w);
                        } else {
                            self.set_info(w, r);
                            self.set_link(r, w);
                        };
                        w = r;
                        if self.right_type(q) != self.octant {
                            break 'l31;
                        }
                        q = self.link(q);
                        n += 1;
                    };
                    r = self.link(h);
                    if odd(k) {
                        self.set_link(w, r);
                        self.set_info(r, w);
                    } else {
                        self.set_info(w, r);
                        self.set_link(r, w);
                        self.set_link(h, w);
                        r = w;
                    };
                    if self.y_coord(r) != self.y_coord(self.link(r)) || n == 0 {
                        self.dup_offset(r);
                        n += 1;
                    }
                    r = self.info(r);
                    if self.x_coord(r) != self.x_coord(self.info(r)) {
                        self.dup_offset(r);
                    } else {
                        n -= 1;
                    };
                    if n >= MAX_QUARTERWORD {
                        self.overflow(579, MAX_QUARTERWORD);
                    }
                    self.set_info(h, n);
                }
                break 'l40;
            };
            p = 3;
            if mc >= 268402688 {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(573);
                self.help_ptr = 2;
                self.help_line[1] = 574;
                self.help_line[0] = 575;
            } else {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(576);
                self.help_ptr = 3;
                self.help_line[2] = 577;
                self.help_line[1] = 578;
                self.help_line[0] = 575;
            };
            self.put_get_error();
        };
        if self.internal[5] > 0 {
            self.print_pen(p, 572, true);
        }
        ret = p;
        ret
    }
    /// §486
    pub fn trivial_knot(&mut self, mut x: i32, mut y: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        p = self.get_node(KNOT_NODE_SIZE);
        self.set_left_type(p, EXPLICIT);
        self.set_right_type(p, EXPLICIT);
        self.set_x_coord(p, x);
        self.set_left_x(p, x);
        self.set_right_x(p, x);
        self.set_y_coord(p, y);
        self.set_left_y(p, y);
        self.set_right_y(p, y);
        ret = p;
        ret
    }
    /// Conversely, `make_path` goes back from a pen to a cyclic path that
    /// might have generated it. The structure of this subroutine is essentially
    /// the same as `print_pen`.
    ///
    /// §484
    pub fn make_path(&mut self, mut pen_head: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        let mut k: i32 = 0;
        let mut h: i32 = 0;
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        let mut w: i32 = 0;
        let mut ww: i32 = 0;
        p = 29999;
        for i0 in 1..=8 {
            k = i0;
            self.octant = self.octant_code[(k - 1) as usize] as i32;
            h = pen_head + self.octant;
            n = self.info(h);
            w = self.link(h);
            if !odd(k) {
                w = self.info(w);
            }
            for i1 in 1..=n + 1 {
                m = i1;
                if odd(k) {
                    ww = self.link(w);
                } else {
                    ww = self.info(w);
                };
                if self.x_coord(ww) != self.x_coord(w)
                    || self.y_coord(ww) != self.y_coord(w)
                {
                    self.unskew(self.x_coord(ww), self.y_coord(ww), self.octant);
                    let t2 = self.trivial_knot(self.cur_x, self.cur_y);
                    self.set_link(p, t2);
                    p = self.link(p);
                }
                w = ww;
            }
        }
        if p == 29999 {
            w = self.link(pen_head + FIRST_OCTANT);
            p = self
                .trivial_knot(self.x_coord(w) + self.y_coord(w), self.y_coord(w));
            self.set_link(29999, p);
        }
        self.set_link(p, self.link(29999));
        ret = self.link(29999);
        ret
    }
    /// The `find_offset` procedure sets `(cur_x,cur_y)` to the offset associated
    /// with a given direction `(x,y)` and a given pen `p`. If `x=y=0`, the
    /// result is `(0,0)`. If two different offsets apply, one of them is
    /// chosen arbitrarily.
    ///
    /// §488
    pub fn find_offset(&mut self, mut x: i32, mut y: i32, mut p: i32) {
        let mut octant: i32 = 0;
        let mut s: i32 = 0;
        let mut n: i32 = 0;
        let mut h: i32 = 0;
        let mut w: i32 = 0;
        let mut ww: i32 = 0;
        if x > 0 {
            octant = FIRST_OCTANT;
        } else if x == 0 {
            if y <= 0 {
                if y == 0 {
                    self.cur_x = 0;
                    self.cur_y = 0;
                    return;
                } else {
                    octant = 2;
                };
            } else {
                octant = FIRST_OCTANT;
            };
        } else {
            x = -x;
            if y == 0 {
                octant = 4;
            } else {
                octant = 2;
            };
        };
        if y < 0 {
            octant += NEGATE_Y;
            y = -y;
        }
        if x >= y {
            x -= y;
        } else {
            octant += SWITCH_X_AND_Y;
            x = y - x;
            y -= x;
        };
        if odd(self.octant_number[(octant - 1) as usize] as i32) {
            s = -1;
        } else {
            s = 1;
        };
        h = p + octant;
        w = self.link(self.link(h));
        ww = self.link(w);
        n = self.info(h);
        'l30: while n > 1 {
            if self
                .ab_vs_cd(
                    x,
                    self.y_coord(ww) - self.y_coord(w),
                    y,
                    self.x_coord(ww) - self.x_coord(w),
                ) != s
            {
                break 'l30;
            }
            w = ww;
            ww = self.link(w);
            n -= 1;
        }
        self.unskew(self.x_coord(w), self.y_coord(w), octant);
    }
}
