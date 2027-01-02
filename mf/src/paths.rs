//! Data structures for paths.
//!
//! Methods of [`Mf`]:
//!
//! - [`print_path`](crate::Mf::print_path): Here is a diagnostic routine that prints a given knot list in symbolic form.
//! - [`copy_knot`](crate::Mf::copy_knot): If we want to duplicate a knot node, we can say `copy_knot`:
//! - [`copy_path`](crate::Mf::copy_path): The `copy_path` routine makes a clone of a given path.
//! - [`htap_ypoc`](crate::Mf::htap_ypoc): Similarly, there’s a way to copy the *reverse* of a path.
//!
//! # Data structures for paths
//!
//! Part 17 of the book, §255 to §268.
//!
//! ## §255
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
//! in the [`left_type`] and [`right_type`] fields, which each occupy
//! a quarter of the first word in the node; they specify properties
//! of the curve as it enters and leaves the knot. There’s also a
//! halfword [`link`] field, which points to the following knot.
//!
//! If the path is a closed contour, knots 0 and `n` are identical;
//! i.e., the [`link`] in knot `n-1` points to knot 0. But if the path
//! is not closed, the [`left_type`] of knot 0 and the [`right_type`] of knot `n`
//! are equal to [`endpoint`]. In the latter case the [`link`] in knot `n` points
//! to knot 0, and the control points `z_0^-` and `z_n^+` are not used.
//!
//! ## §256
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
//! [`right_x`] and [`right_y`] fields.
//!
//! The rules for [`left_type`] are similar, but they refer to the curve entering
//! the knot, and to `left` fields instead of `right` fields.
//!
//! Non-[`explicit`] control points will be chosen based on “tension” parameters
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
//! (i) [`open`] type never appears in the same node together with [`endpoint`],
//! [`given`], or [`curl`].
//! (ii) The [`right_type`] of a node is [`explicit`] if and only if the
//! [`left_type`] of the following node is [`explicit`].
//! (iii) [`endpoint`] types occur only at the ends, as mentioned above.
//!
//! ## §259
//!
//! Since [`n_sin_cos`] produces [`fraction`] results, which we will print as if they
//! were [`scaled`], the magnitude of a [`given`] direction vector will be 4096.
//!
//! ## §263
//!
//! A curl of 1 is shown explicitly, so that the user sees clearly that
//! METAFONT’s default curl is present.
//!
//! [`curl`]: crate::paths::CURL
//! [`endpoint`]: crate::paths::ENDPOINT
//! [`explicit`]: crate::paths::EXPLICIT
//! [`fraction`]: crate::arith::Fraction
//! [`given`]: crate::paths::GIVEN
//! [`left_type`]: crate::memory::Memory::left_type
//! [`link`]: crate::memory::Memory::link
//! [`n_sin_cos`]: crate::arith::functions::Functions::n_sin_cos
//! [`open`]: crate::paths::OPEN
//! [`right_type`]: crate::memory::Memory::right_type
//! [`right_x`]: crate::memory::Memory::right_x
//! [`right_y`]: crate::memory::Memory::right_y
//! [`scaled`]: crate::arith::Scaled

use crate::Mf;
use crate::config::MEM_MIN;
use crate::arith::Scaled;
use crate::errors::Exit;
use crate::memory::{Memory, Pointer};
use pascal_rt::code;

pub mod controls;
pub mod moves;
pub mod octants;
pub mod intersections;

/// [`left_type`] or [`right_type`] when a curl is desired.
///
/// §256
///
/// [`left_type`]: crate::memory::Memory::left_type
/// [`right_type`]: crate::memory::Memory::right_type
pub const CURL: RightType = RightType(3);

/// [`left_type`] at path beginning and [`right_type`] at path end.
///
/// §255
///
/// [`left_type`]: crate::memory::Memory::left_type
/// [`right_type`]: crate::memory::Memory::right_type
pub const ENDPOINT: RightType = RightType(0);

/// [`left_type`] or [`right_type`] when control points are known.
///
/// §256
///
/// [`left_type`]: crate::memory::Memory::left_type
/// [`right_type`]: crate::memory::Memory::right_type
pub const EXPLICIT: RightType = RightType(1);

/// [`left_type`] or [`right_type`] when a direction is given.
///
/// §256
///
/// [`left_type`]: crate::memory::Memory::left_type
/// [`right_type`]: crate::memory::Memory::right_type
pub const GIVEN: RightType = RightType(2);

/// Number of words in a knot node.
///
/// §255
pub const KNOT_NODE_SIZE: i32 = 7;

/// [`left_type`] or [`right_type`] when METAFONT should choose the direction.
///
/// §256
///
/// [`left_type`]: crate::memory::Memory::left_type
/// [`right_type`]: crate::memory::Memory::right_type
pub const OPEN: RightType = RightType(4);

/// Characterizes the path leaving this knot.
///
/// §255
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RightType(pub i32);

code!(RightType);

/// Data structures for paths.
pub struct Paths {
    /// The node that links to the beginning of a path.
    ///
    /// §267
    pub path_tail: Pointer,
}

impl Default for Paths {
    fn default() -> Self {
        Paths { path_tail: Pointer(0) }
    }
}

impl Memory {
    /// Characterizes the path entering this knot.
    ///
    /// §255
    pub fn left_type(&self, p: Pointer) -> RightType {
        RightType(self.mem[p.index()].hh.b0())
    }

    /// Characterizes the path entering this knot.
    ///
    /// §255
    pub fn set_left_type(&mut self, p: Pointer, v: RightType) {
        self.mem[p.index()].hh.set_b0(v.0);
    }

    /// Characterizes the path leaving this knot.
    ///
    /// §255
    pub fn right_type(&self, p: Pointer) -> RightType {
        RightType(self.mem[p.index()].hh.b1())
    }

    /// Characterizes the path leaving this knot.
    ///
    /// §255
    pub fn set_right_type(&mut self, p: Pointer, v: RightType) {
        self.mem[p.index()].hh.set_b1(v.0);
    }

    /// The `x` coordinate of this knot.
    ///
    /// §255
    pub fn x_coord(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 1).index()].int())
    }

    /// The `x` coordinate of this knot.
    ///
    /// §255
    pub fn set_x_coord(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + 1).index()].set_int(v.0);
    }

    /// The `y` coordinate of this knot.
    ///
    /// §255
    pub fn y_coord(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 2).index()].int())
    }

    /// The `y` coordinate of this knot.
    ///
    /// §255
    pub fn set_y_coord(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + 2).index()].set_int(v.0);
    }

    /// The `x` coordinate of previous control point.
    ///
    /// §255
    pub fn left_x(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 3).index()].int())
    }

    /// The `x` coordinate of previous control point.
    ///
    /// §255
    pub fn set_left_x(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + 3).index()].set_int(v.0);
    }

    /// The `y` coordinate of previous control point.
    ///
    /// §255
    pub fn left_y(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 4).index()].int())
    }

    /// The `y` coordinate of previous control point.
    ///
    /// §255
    pub fn set_left_y(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + 4).index()].set_int(v.0);
    }

    /// The `x` coordinate of next control point.
    ///
    /// §255
    pub fn right_x(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 5).index()].int())
    }

    /// The `x` coordinate of next control point.
    ///
    /// §255
    pub fn set_right_x(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + 5).index()].set_int(v.0);
    }

    /// The `y` coordinate of next control point.
    ///
    /// §255
    pub fn right_y(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 6).index()].int())
    }

    /// The `y` coordinate of next control point.
    ///
    /// §255
    pub fn set_right_y(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + 6).index()].set_int(v.0);
    }

    /// When a cyclic list of knot nodes is no longer needed, it can be recycled by
    /// calling the following subroutine.
    ///
    /// §268
    pub fn toss_knot_list(&mut self, mut p: Pointer) {
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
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
}

/// # Data structures for paths
///
/// See [`paths`](crate::paths).
impl Mf {
    /// Here is a diagnostic routine that prints a given knot list
    /// in symbolic form. It illustrates the conventions discussed above,
    /// and checks for anomalies that might arise while METAFONT is being debugged.
    ///
    /// §257
    pub fn print_path(&mut self, mut h: Pointer, mut s: i32, mut nuline: bool) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        'l30: {
            self.print_diagnostic(517, s, nuline);
            self.printer.print_ln(&mut self.input);
            p = h;
            loop {
                'l31: {
                    q = self.memory.link(p);
                    if p == MEM_MIN || q == MEM_MIN {
                        self.print_nl(259);
                        break 'l30;
                    }
                    self.print_two(self.memory.x_coord(p), self.memory.y_coord(p));
                    match self.memory.right_type(p) {
                        ENDPOINT => {
                            if self.memory.left_type(p) == OPEN {
                                self.print(518);
                            }
                            if self.memory.left_type(q) != ENDPOINT || q != h {
                                q = Pointer(MEM_MIN);
                            }
                            break 'l31;
                        }
                        EXPLICIT => {
                            self.print(524);
                            self.print_two(
                                self.memory.right_x(p),
                                self.memory.right_y(p),
                            );
                            self.print(523);
                            if self.memory.left_type(q) != EXPLICIT {
                                self.print(525);
                            } else {
                                self.print_two(
                                    self.memory.left_x(q),
                                    self.memory.left_y(q),
                                );
                            };
                            break 'l31;
                        }
                        OPEN => {
                            if self.memory.left_type(p) != EXPLICIT
                                && self.memory.left_type(p) != OPEN
                            {
                                self.print(518);
                            }
                        }
                        CURL | GIVEN => {
                            if self.memory.left_type(p) == OPEN {
                                self.print(525);
                            }
                            if self.memory.right_type(p) == CURL {
                                self.print(521);
                                self.print_scaled(self.memory.right_x(p));
                            } else {
                                self.functions
                                    .n_sin_cos(self.memory.right_x(p).0, &mut self.arith);
                                self.print_char(123);
                                self.print_scaled(Scaled(self.functions.n_cos.0));
                                self.print_char(44);
                                self.print_scaled(Scaled(self.functions.n_sin.0));
                            };
                            self.print_char(125);
                        }
                        _ => {
                            self.print(259);
                        }
                    };
                    if self.memory.left_type(q) <= EXPLICIT {
                        self.print(519);
                    } else if self.memory.right_y(p) != 65536
                        || self.memory.left_y(q) != 65536
                    {
                        self.print(522);
                        if self.memory.right_y(p) < 0 {
                            self.print(464);
                        }
                        self.print_scaled((self.memory.right_y(p)).abs());
                        if self.memory.right_y(p) != self.memory.left_y(q) {
                            self.print(523);
                            if self.memory.left_y(q) < 0 {
                                self.print(464);
                            }
                            self.print_scaled((self.memory.left_y(q)).abs());
                        }
                    }
                };
                p = q;
                if p != h || self.memory.left_type(h) != ENDPOINT {
                    self.print_nl(520);
                    if self.memory.left_type(p) == GIVEN {
                        self.functions
                            .n_sin_cos(self.memory.left_x(p).0, &mut self.arith);
                        self.print_char(123);
                        self.print_scaled(Scaled(self.functions.n_cos.0));
                        self.print_char(44);
                        self.print_scaled(Scaled(self.functions.n_sin.0));
                        self.print_char(125);
                    } else if self.memory.left_type(p) == CURL {
                        self.print(521);
                        self.print_scaled(self.memory.left_x(p));
                        self.print_char(125);
                    }
                }
                if p == h {
                    break;
                }
            };
            if self.memory.left_type(h) != ENDPOINT {
                self.print(386);
            }
        };
        self.end_diagnostic(true);
    }

    /// If we want to duplicate a knot node, we can say `copy_knot`:
    ///
    /// §264
    pub fn copy_knot(&mut self, mut p: Pointer) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut k: i32 = 0;
        q = self.get_node(KNOT_NODE_SIZE)?;
        for i0 in 0..=6 {
            k = i0;
            self.memory.mem[(q + k).index()] = self.memory.mem[(p + k).index()];
        }
        ret = q;
        Ok(ret)
    }

    /// The `copy_path` routine makes a clone of a given path.
    ///
    /// §265
    pub fn copy_path(&mut self, mut p: Pointer) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut pp: Pointer = Pointer(0);
        let mut qq: Pointer = Pointer(0);
        q = self.get_node(KNOT_NODE_SIZE)?;
        qq = q;
        pp = p;
        loop {
            self.memory.set_left_type(qq, self.memory.left_type(pp));
            self.memory.set_right_type(qq, self.memory.right_type(pp));
            self.memory.set_x_coord(qq, self.memory.x_coord(pp));
            self.memory.set_y_coord(qq, self.memory.y_coord(pp));
            self.memory.set_left_x(qq, self.memory.left_x(pp));
            self.memory.set_left_y(qq, self.memory.left_y(pp));
            self.memory.set_right_x(qq, self.memory.right_x(pp));
            self.memory.set_right_y(qq, self.memory.right_y(pp));
            if self.memory.link(pp) == p {
                self.memory.set_link(qq, q);
                ret = q;
                return Ok(ret);
            }
            let t0 = self.get_node(KNOT_NODE_SIZE)?;
            self.memory.set_link(qq, t0);
            qq = self.memory.link(qq);
            pp = self.memory.link(pp);
        };
        Ok(ret)
    }

    /// Similarly, there’s a way to copy the *reverse* of a path. This procedure
    /// returns a pointer to the first node of the copy, if the path is a cycle,
    /// but to the final node of a non-cyclic copy. The global
    /// variable [`path_tail`] will point to the final node of the original path;
    /// this trick makes it easier to implement ‘`doublepath`’.
    ///
    /// All node types are assumed to be [`endpoint`] or [`explicit`] only.
    ///
    /// §266
    ///
    /// [`endpoint`]: crate::paths::ENDPOINT
    /// [`explicit`]: crate::paths::EXPLICIT
    /// [`path_tail`]: field@crate::paths::Paths::path_tail
    pub fn htap_ypoc(&mut self, mut p: Pointer) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut pp: Pointer = Pointer(0);
        let mut qq: Pointer = Pointer(0);
        let mut rr: Pointer = Pointer(0);
        q = self.get_node(KNOT_NODE_SIZE)?;
        qq = q;
        pp = p;
        loop {
            self.memory.set_right_type(qq, self.memory.left_type(pp));
            self.memory.set_left_type(qq, self.memory.right_type(pp));
            self.memory.set_x_coord(qq, self.memory.x_coord(pp));
            self.memory.set_y_coord(qq, self.memory.y_coord(pp));
            self.memory.set_right_x(qq, self.memory.left_x(pp));
            self.memory.set_right_y(qq, self.memory.left_y(pp));
            self.memory.set_left_x(qq, self.memory.right_x(pp));
            self.memory.set_left_y(qq, self.memory.right_y(pp));
            if self.memory.link(pp) == p {
                self.memory.set_link(q, qq);
                self.paths.path_tail = pp;
                ret = q;
                return Ok(ret);
            }
            rr = self.get_node(KNOT_NODE_SIZE)?;
            self.memory.set_link(rr, qq);
            qq = rr;
            pp = self.memory.link(pp);
        };
        Ok(ret)
    }
}
