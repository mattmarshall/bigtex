//! Part 17: Data structures for paths
//!
//! # §255
//!
//! When a METAFONT user specifies a path, METAFONT will create a list of knots
//! and control points for the associated cubic spline curves. If the
//! knots are `z_0`, `z_1`, …, `z_n`, there are control points
//! `z_k^+` and `z_(k+1)^-` such that the cubic splines between knots
//! `z_k` and `z_(k+1)` are defined by Bézier’s formula
//!
//! ~~~text
//! \eqalign{z(t)&=B(z_k,z_k^+,z_{k+1}^-,z_{k+1};t)\cr
//! &=(1-t)^3z_k+3(1-t)^2tz_k^++3(1-t)t^2z_{k+1}^-+t^3z_{k+1}\cr}
//! ~~~
//!
//! for `0<=t<=1`.
//!
//! There is a 7-word node for each knot `z_k`, containing one word of
//! control information and six words for the `x` and `y` coordinates
//! of `z_k^-` and `z_k` and `z_k^+`. The control information appears
//! in the `left_type` and `right_type` fields, which each occupy
//! a quarter of the first word in the node; they specify properties
//! of the curve as it enters and leaves the knot. There’s also a
//! halfword `link` field, which points to the following knot.
//!
//! If the path is a closed contour, knots 0 and `n` are identical;
//! i.e., the `link` in knot `n-1` points to knot 0. But if the path
//! is not closed, the `left_type` of knot 0 and the `right_type` of knot `n`
//! are equal to `endpoint`. In the latter case the `link` in knot `n` points
//! to knot 0, and the control points `z_0^-` and `z_n^+` are not used.
//!
//! # §256
//!
//! Before the Bézier control points have been calculated, the memory
//! space they will ultimately occupy is taken up by information that can be
//! used to compute them. There are four cases:
//!
//! - If `right_type=open`, the curve should leave
//! the knot in the same direction it entered; METAFONT will figure out a
//! suitable direction.
//!
//! - If `right_type=curl`, the curve should leave the
//! knot in a direction depending on the angle at which it enters the next
//! knot and on the curl parameter stored in `right_curl`.
//!
//! - If `right_type=given`, the curve should leave the
//! knot in a nonzero direction stored as an `angle` in `right_given`.
//!
//! - If `right_type=explicit`, the Bézier control
//! point for leaving this knot has already been computed; it is in the
//! `right_x` and `right_y` fields.
//!
//! The rules for `left_type` are similar, but they refer to the curve entering
//! the knot, and to `left` fields instead of `right` fields.
//!
//! Non-`explicit` control points will be chosen based on “tension” parameters
//! in the `left_tension` and `right_tension` fields. The
//! ‘`atleast`’ option is represented by negative tension values.
//!
//! ~~~text
//! For example, the \MF\ path specification
//! $$\.{z0..z1..tension atleast 1..\{curl 2\}z2..z3\{-1,-2\}..tension
//!   3 and 4..p},$$
//! where \.p is the path `\.{z4..controls z45 and z54..z5}', will be represented
//! by the six knots
//! \def\lodash{\hbox to 1.1em{\thinspace\hrulefill\thinspace}}
//! $$\vbox{\halign{#\hfil&&\qquad#\hfil\cr
//! |left_type|&\\{left} info&|x_coord,y_coord|&|right_type|&\\{right} info\cr
//! \noalign{\yskip}
//! |endpoint|&\lodash$,\,$\lodash&$x_0,y_0$&|curl|&$1.0,1.0$\cr
//! |open|&\lodash$,1.0$&$x_1,y_1$&|open|&\lodash$,-1.0$\cr
//! |curl|&$2.0,-1.0$&$x_2,y_2$&|curl|&$2.0,1.0$\cr
//! |given|&$d,1.0$&$x_3,y_3$&|given|&$d,3.0$\cr
//! |open|&\lodash$,4.0$&$x_4,y_4$&|explicit|&$x_{45},y_{45}$\cr
//! |explicit|&$x_{54},y_{54}$&$x_5,y_5$&|endpoint|&\lodash$,\,$\lodash\cr}}$$
//! Here |d| is the |angle| obtained by calling |n_arg(-unity,-two)|.
//! Of course, this example is more complicated than anything a normal user
//! would ever write.
//! ~~~
//!
//! These types must satisfy certain restrictions because of the form of METAFONT’s
//! path syntax:
//! (i) `open` type never appears in the same node together with `endpoint`,
//! `given`, or `curl`.
//! (ii) The `right_type` of a node is `explicit` if and only if the
//! `left_type` of the following node is `explicit`.
//! (iii) `endpoint` types occur only at the ends, as mentioned above.
//!
//! # §259
//!
//! Since `n_sin_cos` produces `fraction` results, which we will print as if they
//! were `scaled`, the magnitude of a `given` direction vector will be 4096.
//!
//! # §263
//!
//! A curl of 1 is shown explicitly, so that the user sees clearly that
//! METAFONT’s default curl is present.
use super::*;
/// `left_type` or `right_type` when a curl is desired.
///
/// §256
pub const CURL: i32 = 3;
/// `left_type` at path beginning and `right_type` at path end.
///
/// §255
pub const ENDPOINT: i32 = 0;
/// `left_type` or `right_type` when control points are known.
///
/// §256
pub const EXPLICIT: i32 = 1;
/// `left_type` or `right_type` when a direction is given.
///
/// §256
pub const GIVEN: i32 = 2;
/// Number of words in a knot node.
///
/// §255
pub const KNOT_NODE_SIZE: i32 = 7;
/// `left_type` or `right_type` when METAFONT should choose the direction.
///
/// §256
pub const OPEN: i32 = 4;
impl Mf {
    /// Characterizes the path entering this knot.
    ///
    /// §255
    pub fn left_type(&self, p: i32) -> i32 {
        self.mem[p as usize].hh_b0()
    }
    /// Characterizes the path entering this knot.
    ///
    /// §255
    pub fn set_left_type(&mut self, p: i32, v: i32) {
        self.mem[p as usize].set_hh_b0(v);
    }
    /// Characterizes the path leaving this knot.
    ///
    /// §255
    pub fn right_type(&self, p: i32) -> i32 {
        self.mem[p as usize].hh_b1()
    }
    /// Characterizes the path leaving this knot.
    ///
    /// §255
    pub fn set_right_type(&mut self, p: i32, v: i32) {
        self.mem[p as usize].set_hh_b1(v);
    }
    /// The `x` coordinate of this knot.
    ///
    /// §255
    pub fn x_coord(&self, p: i32) -> i32 {
        self.mem[(p + 1) as usize].int()
    }
    /// The `x` coordinate of this knot.
    ///
    /// §255
    pub fn set_x_coord(&mut self, p: i32, v: i32) {
        self.mem[(p + 1) as usize].set_int(v);
    }
    /// The `y` coordinate of this knot.
    ///
    /// §255
    pub fn y_coord(&self, p: i32) -> i32 {
        self.mem[(p + 2) as usize].int()
    }
    /// The `y` coordinate of this knot.
    ///
    /// §255
    pub fn set_y_coord(&mut self, p: i32, v: i32) {
        self.mem[(p + 2) as usize].set_int(v);
    }
    /// The `x` coordinate of previous control point.
    ///
    /// §255
    pub fn left_x(&self, p: i32) -> i32 {
        self.mem[(p + 3) as usize].int()
    }
    /// The `x` coordinate of previous control point.
    ///
    /// §255
    pub fn set_left_x(&mut self, p: i32, v: i32) {
        self.mem[(p + 3) as usize].set_int(v);
    }
    /// The `y` coordinate of previous control point.
    ///
    /// §255
    pub fn left_y(&self, p: i32) -> i32 {
        self.mem[(p + 4) as usize].int()
    }
    /// The `y` coordinate of previous control point.
    ///
    /// §255
    pub fn set_left_y(&mut self, p: i32, v: i32) {
        self.mem[(p + 4) as usize].set_int(v);
    }
    /// The `x` coordinate of next control point.
    ///
    /// §255
    pub fn right_x(&self, p: i32) -> i32 {
        self.mem[(p + 5) as usize].int()
    }
    /// The `x` coordinate of next control point.
    ///
    /// §255
    pub fn set_right_x(&mut self, p: i32, v: i32) {
        self.mem[(p + 5) as usize].set_int(v);
    }
    /// The `y` coordinate of next control point.
    ///
    /// §255
    pub fn right_y(&self, p: i32) -> i32 {
        self.mem[(p + 6) as usize].int()
    }
    /// The `y` coordinate of next control point.
    ///
    /// §255
    pub fn set_right_y(&mut self, p: i32, v: i32) {
        self.mem[(p + 6) as usize].set_int(v);
    }
    /// Here is a diagnostic routine that prints a given knot list
    /// in symbolic form. It illustrates the conventions discussed above,
    /// and checks for anomalies that might arise while METAFONT is being debugged.
    ///
    /// §257
    pub fn print_path(&mut self, mut h: i32, mut s: i32, mut nuline: bool) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        'l30: {
            self.print_diagnostic(517, s, nuline);
            self.print_ln();
            p = h;
            loop {
                'l31: {
                    q = self.link(p);
                    if p == MEM_MIN || q == MEM_MIN {
                        self.print_nl(259);
                        break 'l30;
                    }
                    self.print_two(self.x_coord(p), self.y_coord(p));
                    match self.right_type(p) {
                        ENDPOINT => {
                            if self.left_type(p) == OPEN {
                                self.print(518);
                            }
                            if self.left_type(q) != ENDPOINT || q != h {
                                q = MEM_MIN;
                            }
                            break 'l31;
                        }
                        EXPLICIT => {
                            self.print(524);
                            self.print_two(self.right_x(p), self.right_y(p));
                            self.print(523);
                            if self.left_type(q) != EXPLICIT {
                                self.print(525);
                            } else {
                                self.print_two(self.left_x(q), self.left_y(q));
                            };
                            break 'l31;
                        }
                        OPEN => {
                            if self.left_type(p) != EXPLICIT
                                && self.left_type(p) != OPEN
                            {
                                self.print(518);
                            }
                        }
                        CURL | GIVEN => {
                            if self.left_type(p) == OPEN {
                                self.print(525);
                            }
                            if self.right_type(p) == CURL {
                                self.print(521);
                                self.print_scaled(self.right_x(p));
                            } else {
                                self.n_sin_cos(self.right_x(p));
                                self.print_char(123);
                                self.print_scaled(self.n_cos);
                                self.print_char(44);
                                self.print_scaled(self.n_sin);
                            };
                            self.print_char(125);
                        }
                        _ => {
                            self.print(259);
                        }
                    };
                    if self.left_type(q) <= EXPLICIT {
                        self.print(519);
                    } else if self.right_y(p) != 65536 || self.left_y(q) != 65536 {
                        self.print(522);
                        if self.right_y(p) < 0 {
                            self.print(464);
                        }
                        self.print_scaled((self.right_y(p)).abs());
                        if self.right_y(p) != self.left_y(q) {
                            self.print(523);
                            if self.left_y(q) < 0 {
                                self.print(464);
                            }
                            self.print_scaled((self.left_y(q)).abs());
                        }
                    }
                };
                p = q;
                if p != h || self.left_type(h) != ENDPOINT {
                    self.print_nl(520);
                    if self.left_type(p) == GIVEN {
                        self.n_sin_cos(self.left_x(p));
                        self.print_char(123);
                        self.print_scaled(self.n_cos);
                        self.print_char(44);
                        self.print_scaled(self.n_sin);
                        self.print_char(125);
                    } else if self.left_type(p) == CURL {
                        self.print(521);
                        self.print_scaled(self.left_x(p));
                        self.print_char(125);
                    }
                }
                if p == h {
                    break;
                }
            };
            if self.left_type(h) != ENDPOINT {
                self.print(386);
            }
        };
        self.end_diagnostic(true);
    }
    /// When a cyclic list of knot nodes is no longer needed, it can be recycled by
    /// calling the following subroutine.
    ///
    /// §268
    pub fn toss_knot_list(&mut self, mut p: i32) {
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        q = p;
        loop {
            r = self.link(q);
            self.free_node(q, KNOT_NODE_SIZE);
            q = r;
            if q == p {
                break;
            }
        };
    }
    /// If we want to duplicate a knot node, we can say `copy_knot`:
    ///
    /// §264
    pub fn copy_knot(&mut self, mut p: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut q: i32 = 0;
        let mut k: i32 = 0;
        q = self.get_node(KNOT_NODE_SIZE);
        for i0 in 0..=6 {
            k = i0;
            self.mem[(q + k) as usize] = self.mem[(p + k) as usize];
        }
        ret = q;
        ret
    }
    /// The `copy_path` routine makes a clone of a given path.
    ///
    /// §265
    pub fn copy_path(&mut self, mut p: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut q: i32 = 0;
        let mut pp: i32 = 0;
        let mut qq: i32 = 0;
        q = self.get_node(KNOT_NODE_SIZE);
        qq = q;
        pp = p;
        loop {
            self.set_left_type(qq, self.left_type(pp));
            self.set_right_type(qq, self.right_type(pp));
            self.set_x_coord(qq, self.x_coord(pp));
            self.set_y_coord(qq, self.y_coord(pp));
            self.set_left_x(qq, self.left_x(pp));
            self.set_left_y(qq, self.left_y(pp));
            self.set_right_x(qq, self.right_x(pp));
            self.set_right_y(qq, self.right_y(pp));
            if self.link(pp) == p {
                self.set_link(qq, q);
                ret = q;
                return ret;
            }
            let t0 = self.get_node(KNOT_NODE_SIZE);
            self.set_link(qq, t0);
            qq = self.link(qq);
            pp = self.link(pp);
        };
        ret
    }
    /// Similarly, there’s a way to copy the *reverse* of a path. This procedure
    /// returns a pointer to the first node of the copy, if the path is a cycle,
    /// but to the final node of a non-cyclic copy. The global
    /// variable `path_tail` will point to the final node of the original path;
    /// this trick makes it easier to implement ‘`doublepath`’.
    ///
    /// All node types are assumed to be `endpoint` or `explicit` only.
    ///
    /// §266
    pub fn htap_ypoc(&mut self, mut p: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut q: i32 = 0;
        let mut pp: i32 = 0;
        let mut qq: i32 = 0;
        let mut rr: i32 = 0;
        q = self.get_node(KNOT_NODE_SIZE);
        qq = q;
        pp = p;
        loop {
            self.set_right_type(qq, self.left_type(pp));
            self.set_left_type(qq, self.right_type(pp));
            self.set_x_coord(qq, self.x_coord(pp));
            self.set_y_coord(qq, self.y_coord(pp));
            self.set_right_x(qq, self.left_x(pp));
            self.set_right_y(qq, self.left_y(pp));
            self.set_left_x(qq, self.right_x(pp));
            self.set_left_y(qq, self.right_y(pp));
            if self.link(pp) == p {
                self.set_link(q, qq);
                self.path_tail = pp;
                ret = q;
                return ret;
            }
            rr = self.get_node(KNOT_NODE_SIZE);
            self.set_link(rr, qq);
            qq = rr;
            pp = self.link(pp);
        };
        ret
    }
}
