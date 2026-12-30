//! Subdivision into octants.
//!
//! Methods of [`Mf`]:
//!
//! - [`diag_offset`](crate::Mf::diag_offset)
//! - [`print_spec`](crate::Mf::print_spec): Here’s a routine that prints a cycle spec in symbolic form, so that it is possible to see what subdivision has been made.
//! - [`print_strange`](crate::Mf::print_strange): A much more compact version of a spec is printed to help users identify “strange paths.”
//! - [`split_cubic`](crate::Mf::split_cubic): Splits the cubic after `p`.
//! - [`quadrant_subdivide`](crate::Mf::quadrant_subdivide): The subdivision process proceeds by first swapping `x ↔ -x`, if necessary, to ensure that `x'≥0`; then swapping `y ↔ -y`, if necessary, to ensure that `y'≥0`; and finally swapping `x ↔ y`, if necessary, to ensure that `x'≥y'`.
//! - [`octant_subdivide`](crate::Mf::octant_subdivide): Finally, the process of subdividing to make `x'≥y'` is like the other two subdivisions, with a few new twists.
//! - [`before_and_after`](crate::Mf::before_and_after): New entries go into the tables via the `before_and_after` routine:
//! - [`xy_round`](crate::Mf::xy_round): Here, then, is the procedure that rounds `x` coordinates as described; it does the same for `y` coordinates too, independently.
//! - [`diag_round`](crate::Mf::diag_round): Rounding at diagonal tangents takes place after the subdivision into octants is complete, hence after the coordinates have been skewed.
//! - [`new_boundary`](crate::Mf::new_boundary): The `new_boundary` subroutine comes in handy at this point.
//! - [`make_spec`](crate::Mf::make_spec): Converts a path to a cycle spec.
//!
//! # Subdivision into octants
//!
//! Part 21 of the book, §386 to §459.
//!
//! ## §386
//!
//! When METAFONT digitizes a path, it reduces the problem to the special
//! case of paths that travel in “first octant” directions; i.e.,
//! each cubic `z(t)=(x(t),y(t))` being digitized will have the property
//! that `0≤y'(t)≤x'(t)`. This assumption makes digitizing simpler
//! and faster than if the direction of motion has to be tested repeatedly.
//!
//! When `z(t)` is cubic, `x'(t)` and `y'(t)` are quadratic, hence the four
//! polynomials `x'(t)`, `y'(t)`, `x'(t)-y'(t)`, and `x'(t)+y'(t)` cross
//! through 0 at most twice each. If we subdivide the given cubic at these
//! places, we get at most nine subintervals in each of which
//! `x'(t)`, `y'(t)`, `x'(t)-y'(t)`, and `x'(t)+y'(t)` all have a constant
//! sign. The curve can be transformed in each of these subintervals so that
//! it travels entirely in first octant directions, if we reflect `x ↔ -x`,
//! `y ↔ -y`, and/or `x ↔ y` as necessary. (Incidentally, it can be
//! shown that a cubic such that `x'(t)=16(2t-1)^2+2(2t-1)-1` and
//! `y'(t)=8(2t-1)^2+4(2t-1)` does indeed split into nine subintervals.)
//!
//! ## §392
//!
//! The general bisection method is quite simple when `n=2`, hence
//! [`crossing_point`] does not take much time. At each stage in the
//! recursion we have a subinterval defined by `l` and `j` such that
//! `B(a,b,c;2^(-l)(j+t))=B(x_0,x_1,x_2;t)`, and we want to “zero in” on
//! the subinterval where `x_0≥0` and `min(x_1,x_2)<0`.
//!
//! It is convenient for purposes of calculation to combine the values
//! of `l` and `j` in a single variable `d=2^l+j`, because the operation
//! of bisection then corresponds simply to doubling `d` and possibly
//! adding 1. Furthermore it proves to be convenient to modify
//! our previous conventions for bisection slightly, maintaining the
//! variables `X_0=2^lx_0`, `X_1=2^l(x_0-x_1)`, and `X_2=2^l(x_1-x_2)`.
//! With these variables the conditions `x_0≥0` and `min(x_1,x_2)<0` are
//! equivalent to `max(X_1,X_1+X_2)>X_0≥0`.
//!
//! The following code maintains the invariant relations
//! `0≤x0<max(x1,x1+x2)`,
//! `|x1|<2^30`, `|x2|<2^30`;
//! it has been constructed in such a way that no arithmetic overflow
//! will occur if the inputs satisfy
//! `a<2^30`, `|a-b|<2^30`, and `|b-c|<2^30`.
//!
//! ## §393
//!
//! Octant subdivision is applied only to cycles, i.e., to closed paths.
//! A “cycle spec” is a data structure that contains specifications of
//! cubic curves and octant mappings for the cycle that has been subdivided
//! into segments belonging to single octants. It is composed entirely of
//! knot nodes, similar to those in the representation of paths; but the
//! [`explicit`] type indications have been replaced by positive numbers
//! that give further information. Additional [`endpoint`] data is also
//! inserted at the octant boundaries.
//!
//! Recall that a cubic polynomial is represented by four control points
//! that appear in adjacent nodes `p` and `q` of a knot list. The `x` coordinates
//! are [`x_coord(p)`], [`right_x(p)`], [`left_x(q)`], and [`x_coord(q)`]; the
//! `y` coordinates are similar. We shall call this “the cubic following `p`”
//! or “the cubic between `p` and `q`” or “the cubic preceding `q`.”
//!
//! Cycle specs are circular lists of cubic curves mixed with octant
//! boundaries. Like cubics, the octant boundaries are represented in
//! consecutive knot nodes `p` and `q`. In such cases `right_type(p)= left_type(q)=endpoint`, and the fields [`right_x(p)`], [`right_y(p)`],
//! [`left_x(q)`], and [`left_y(q)`] are replaced by other fields called
//! `right_octant(p)`, `right_transition(p)`, `left_octant(q)`, and
//! `left_transition(q)`, respectively. For example, when the curve direction
//! moves from the third octant to the fourth octant, the boundary nodes say
//! `right_octant(p)=third_octant`, `left_octant(q)=fourth_octant`,
//! and `right_transition(p)=left_transition(q)=diagonal`. A [`diagonal`]
//! transition occurs when moving between octants 1 & 2, 3 & 4, 5 & 6, or
//! 7 & 8; an [`axis`] transition occurs when moving between octants 8 & 1,
//! 2 & 3, 4 & 5, 6 & 7. (Such transition information is redundant
//! but convenient.) Fields [`x_coord(p)`] and [`y_coord(p)`] will contain
//! coordinates of the transition point after rotation from third octant
//! to first octant; i.e., if the true coordinates are `(x,y)`, the
//! coordinates `(y,-x)` will appear in node `p`. Similarly, a fourth-octant
//! transformation will have been applied after the transition, so
//! we will have `x_coord(q)=` and `y_coord(q)=y`.
//!
//! The cubic between `p` and `q` will contain positive numbers in the
//! fields [`right_type(p)`] and [`left_type(q)`]; this makes cubics
//! distinguishable from octant boundaries, because `endpoint=0`.
//! The value of [`right_type(p)`] will be the current octant code,
//! during the time that cycle specs are being constructed; it will
//! refer later to a pen offset position, if the envelope of a cycle is
//! being computed. A cubic that comes from some subinterval of the `k`th
//! step in the original cyclic path will have `left_type(q)=k`.
//!
//! ## §395
//!
//! Symbolic octant direction names are kept in the [`octant_dir`] array.
//!
//! ## §399
//!
//! If the segment numbers on the cycle are `t_1`, `t_2`, …, `t_m`,
//! and if `m<=max_quarterword`,
//! we have `t_(k-1)≤t_k` except for at most one value of `k`. If there are
//! no exceptions, `f` will point to `t_1`; otherwise it will point to the
//! exceptional `t_k`.
//!
//! There is at least one segment number (i.e., we always have `m>0`), because
//! [`print_strange`] is never called upon to display an entirely “dead” cycle.
//!
//! ## §401
//!
//! When two octant boundaries are adjacent, the path is simply changing direction
//! without moving. Such octant directions are shown in parentheses.
//!
//! ## §403
//!
//! The [`make_spec`] routine has an interesting side effect, namely to set
//! the global variable [`turning_number`] to the number of times the tangent
//! vector of the given cyclic path winds around the origin.
//!
//! Another global variable [`cur_spec`] points to the specification as it is
//! being made, since several subroutines must go to work on it.
//!
//! And there are two global variables that affect the rounding
//! decisions, as we’ll see later; they are called [`cur_pen`] and [`cur_path_type`].
//! The latter will be [`double_path_code`] if [`make_spec`] is being
//! applied to a double path.
//!
//! ## §404
//!
//! First we do a simple preprocessing step. The segment numbers inserted
//! here will propagate to all descendants of cubics that are split into
//! subintervals. These numbers must be nonzero, but otherwise they are
//! present merely for diagnostic purposes. The cubic from `p` to `q`
//! that represents “time interval” `(t-1)..t` usually has `left_type(q)=t`,
//! except when `t` is too large to be stored in a quarterword.
//!
//! ## §407
//!
//! ~~~text
//! All three subdivision processes are similar, so it's possible to
//! get the general idea by studying the first one (which is the simplest).
//! The calculation makes use of the fact that the derivatives of
//! Bernshte{\u\i}n polynomials satisfy
//! $B'(z_0,z_1,\ldots,z_n;t)=nB(z_1-z_0,\ldots,z_n-z_{n-1};t)$.
//! ~~~
//!
//! When this routine begins, [`right_type(p)`] is [`explicit`]; we should
//! set `right_type(p):=first_octant`. However, no assignment is made,
//! because `explicit=first_octant`. The author apologizes for using
//! such trickery here; it is really hard to do redundant computations
//! just for the sake of purity.
//!
//! ## §408
//!
//! If `del1=del2=del3=0`, it’s impossible to obey the title of this
//! section. We just set `del=0` in that case.
//!
//! ## §409
//!
//! During the subdivision phases of [`make_spec`], the [`x_coord`] and [`y_coord`]
//! fields of node `q` are not transformed to agree with the octant
//! stated in [`right_type(p)`]; they remain consistent with [`right_type(q)`].
//! But [`left_x(q)`] and [`left_y(q)`] are governed by [`right_type(p)`].
//!
//! ## §411
//!
//! Since `x'(t)` is a quadratic equation, it can cross through zero
//! at most twice. When it does cross zero, we make doubly sure that the
//! derivative is really zero at the splitting point, in case rounding errors
//! have caused the split cubic to have an apparently nonzero derivative.
//! We also make sure that the split cubic is monotonic.
//!
//! ## §413
//!
//! The process of subdivision with respect to `y'` is like that with respect
//! to `x'`, with the slight additional complication that two or three cubics
//! might now appear between `p` and `q`.
//!
//! ## §417
//!
//! If the cubic is constant in `y` and increasing in `x`, we have classified
//! it as traveling in the first octant. If the cubic is constant
//! in `y` and decreasing in `x`, it is desirable to classify it as traveling
//! in the fifth octant (not the fourth), because autorounding will be consistent
//! with respect to doublepaths only if the octant number changes by four when
//! the path is reversed. Therefore we negate the `y` coordinates
//! when they are constant but the curve is decreasing in `x`; this gives
//! the desired result except in pathological paths.
//!
//! If the cubic is “dead,” i.e., constant in both `x` and `y`, we remove
//! it unless it is the only cubic in the entire path. We `goto continue`
//! if it wasn’t the final cubic, so that the test `p=cur_spec` does not
//! falsely imply that all cubics have been processed.
//!
//! ## §418
//!
//! A similar correction to octant codes deserves to be made when `x` is
//! constant and `y` is decreasing.
//!
//! ## §422
//!
//! The swapping here doesn’t simply interchange `x` and `y` values,
//! because the coordinates are skewed. It turns out that this is easier
//! than ordinary swapping, because it can be done in two assignment statements
//! rather than three.
//!
//! ## §424
//!
//! A somewhat tedious case analysis is carried out here to make sure that
//! nasty rounding errors don’t destroy our assumptions of monotonicity.
//!
//! ## §427
//!
//! The global arrays used by [`make_safe`] are accompanied by an array of
//! pointers into the current knot list.
//!
//! ## §430
//!
//! A global variable called [`cur_gran`] is used instead of `internal[ granularity]`, because we want to work with a number that’s guaranteed to
//! be positive.
//!
//! ## §434
//!
//! When `x` has been negated, the [`octant`] codes are even. We allow
//! for an error of up to .01 pixel (i.e., 655 [`scaled`] units) in the
//! derivative calculations at transition nodes.
//!
//! ## §435
//!
//! When we study the data representation for pens, we’ll learn that the
//! `x` coordinate of the current pen’s west edge is
//!
//! ~~~text
//! y_coord(link(cur_pen+seventh_octant)),
//! ~~~
//!
//! and that there are similar ways to address other important offsets.
//!
//! ## §436
//!
//! The monotone transformation computed here with fixed-point arithmetic is
//! guaranteed to take consecutive [`before`] values `(b,b')` into consecutive
//! [`after`] values `(a,a')`, even in the presence of rounding errors,
//! as long as `|b-b'|<2^28`.
//!
//! ## §437
//!
//! When `y` has been negated, the [`octant`] codes are `>negate_y`. Otherwise
//! these routines are essentially identical to the routines for `x` coordinates
//! that we have just seen.
//!
//! ## §441
//!
//! We negate the skewed `x` coordinates in the before-and-after table when
//! the octant code is greater than [`switch_x_and_y`].
//!
//! ## §442
//!
//! In octants whose code number is even, `x` has been
//! negated; we want to round ambiguous cases downward instead of upward,
//! so that the rounding will be consistent with octants whose code
//! number is odd. This downward bias can be achieved by
//! subtracting 1 from the first argument of [`good_val`].
//!
//! ## §443
//!
//! (It seems a shame to compute these compromise offsets repeatedly. The
//! author would have stored them directly in the pen data structure, if the
//! granularity had been constant.)
//!
//! ## §445
//!
//! In node `p`, the coordinates `(b,d)` will be rounded to `(a,c)`;
//! in node `pp`, the coordinates `(bb,dd)` will be rounded to `(aa,cc)`.
//! (We transform the values from node `pp` so that they agree with the
//! conventions of node `p`.)
//!
//! If `aa<>bb`, we know that `abs(right_type(p)-right_type(pp))=switch_x_and_y`.
//!
//! ## §447
//!
//! Here we get rid of “dead” cubics, i.e., polynomials that don’t move at
//! all when `t` changes, since the subdivision process might have introduced
//! such things.  If the cycle reduces to a single point, however, we are left
//! with a single dead cubic that will not be removed until later.
//!
//! ## §448
//!
//! Finally we come to the last steps of [`make_spec`], when boundary nodes
//! are inserted between cubics that move in different octants. The main
//! complication remaining arises from consecutive cubics whose octants
//! are not adjacent; we should insert more than one octant boundary
//! at such sharp turns, so that the envelope-forming routine will work.
//!
//! For this purpose, conversion tables between numeric and Gray codes for
//! octants are desirable.
//!
//! ## §450
//!
//! The main loop for boundary insertion deals with three consecutive
//! nodes `p,q,r`.
//!
//! ## §452
//!
//! The case `q=r` occurs if and only if `p=q=r=cur_spec`, when we want to turn
//! `360^∘` in eight steps and then remove a solitary dead cubic.
//! The program below happens to work in that case, but the reader isn’t
//! expected to understand why.
//!
//! ## §454
//!
//! A tricky question arises when a path jumps four octants. We want the
//! direction of turning to be counterclockwise if the curve has changed
//! direction by `180^∘`, or by something so close to `180^∘` that
//! the difference is probably due to rounding errors; otherwise we want to
//! turn through an angle of less than `180^∘`. This decision needs to
//! be made even when a curve seems to have jumped only three octants, since
//! a curve may approach direction `(-1,0)` from the fourth octant, then
//! it might leave from direction `(+1,0)` into the first.
//!
//! The following code solves the problem by analyzing the incoming
//! direction `(dx1,dy1)` and the outgoing direction `(dx2,dy2)`.
//!
//! ## §455
//!
//! Actually the turnarounds just computed will be clockwise,
//! not counterclockwise, if
//! the global variable [`rev_turns`] is `true`; it is usually `false`.
//!
//! ## §459
//!
//! Now it remains to insert the redundant
//! transition information into the `left_transition`
//! and `right_transition` fields between adjacent octants, in the octant
//! boundary nodes that have just been inserted between [`link(p)`] and `q`.
//! The turning number is easily computed from these transitions.
//!
//! [`after`]: field@crate::paths::octants::Octants::after
//! [`axis`]: crate::paths::octants::AXIS
//! [`before`]: field@crate::paths::octants::Octants::before
//! [`crossing_point`]: crate::paths::octants::crossing_point
//! [`cur_gran`]: field@crate::paths::octants::Octants::cur_gran
//! [`cur_path_type`]: field@crate::paths::octants::Octants::cur_path_type
//! [`cur_pen`]: field@crate::paths::octants::Octants::cur_pen
//! [`cur_spec`]: field@crate::paths::octants::Octants::cur_spec
//! [`diagonal`]: crate::paths::octants::DIAGONAL
//! [`double_path_code`]: crate::paths::octants::DOUBLE_PATH_CODE
//! [`endpoint`]: crate::paths::ENDPOINT
//! [`explicit`]: crate::paths::EXPLICIT
//! [`good_val`]: crate::paths::octants::Octants::good_val
//! [`left_type(q)`]: crate::memory::Memory::left_type
//! [`left_x(q)`]: crate::memory::Memory::left_x
//! [`left_y(q)`]: crate::memory::Memory::left_y
//! [`link(p)`]: crate::memory::Memory::link
//! [`make_safe`]: crate::paths::octants::Octants::make_safe
//! [`make_spec`]: crate::Mf::make_spec
//! [`octant`]: field@crate::edges::Edges::octant
//! [`octant_dir`]: field@crate::paths::octants::Octants::octant_dir
//! [`print_strange`]: crate::Mf::print_strange
//! [`rev_turns`]: field@crate::paths::octants::Octants::rev_turns
//! [`right_type(p)`]: crate::memory::Memory::right_type
//! [`right_type(q)`]: crate::memory::Memory::right_type
//! [`right_x(p)`]: crate::memory::Memory::right_x
//! [`right_y(p)`]: crate::memory::Memory::right_y
//! [`scaled`]: crate::arith::Scaled
//! [`switch_x_and_y`]: crate::arith::functions::SWITCH_X_AND_Y
//! [`turning_number`]: field@crate::paths::octants::Octants::turning_number
//! [`x_coord`]: crate::memory::Memory::x_coord
//! [`x_coord(p)`]: crate::memory::Memory::x_coord
//! [`x_coord(q)`]: crate::memory::Memory::x_coord
//! [`y_coord`]: crate::memory::Memory::y_coord
//! [`y_coord(p)`]: crate::memory::Memory::y_coord

use crate::Mf;
use crate::config::{MAX_WIGGLE, MEM_MIN};
use crate::arith::{Fraction, Scaled};
use crate::arith::functions::{
    EIGHTH_OCTANT, FIFTH_OCTANT, FIRST_OCTANT, FOURTH_OCTANT, NEGATE_X, NEGATE_Y, SECOND_OCTANT,
    SEVENTH_OCTANT, SIXTH_OCTANT, SWITCH_X_AND_Y, THIRD_OCTANT,
};
use crate::errors::ERROR_STOP_MODE;
use crate::memory::{Memory, Pointer};
use crate::memory::word::MAX_QUARTERWORD;
use crate::paths::{ENDPOINT, KNOT_NODE_SIZE, RightType};
use pascal_rt::{boxed, odd};

/// Command modifier for ‘`also`’.
///
/// §403
pub const ALSO_CODE: i32 = 2;

/// A transition across the `x'`- or `y'`-axis.
///
/// §393
pub const AXIS: Scaled = Scaled(0);

/// Command modifier for ‘`contour`’.
///
/// §403
pub const CONTOUR_CODE: i32 = 1;

/// A transition where `y'=±x'`.
///
/// §393
pub const DIAGONAL: Scaled = Scaled(1);

/// Command modifier for ‘`doublepath`’.
///
/// §403
pub const DOUBLE_PATH_CODE: i32 = 0;

/// Subdivision into octants.
pub struct Octants {
    /// Outputs of [`skew`], [`unskew`], and a few other routines.
    ///
    /// §389
    ///
    /// [`skew`]: crate::paths::octants::Octants::skew
    /// [`unskew`]: crate::paths::octants::Octants::unskew
    pub cur_x: Scaled,
    /// Outputs of [`skew`], [`unskew`], and a few other routines.
    ///
    /// §389
    ///
    /// [`skew`]: crate::paths::octants::Octants::skew
    /// [`unskew`]: crate::paths::octants::Octants::unskew
    pub cur_y: Scaled,
    /// §395
    pub octant_dir: Box<[u16]>,
    /// The principal output of [`make_spec`].
    ///
    /// §403
    ///
    /// [`make_spec`]: crate::Mf::make_spec
    pub cur_spec: Pointer,
    /// Another output of [`make_spec`].
    ///
    /// §403
    ///
    /// [`make_spec`]: crate::Mf::make_spec
    pub turning_number: i32,
    /// An implicit input of [`make_spec`], used in autorounding.
    ///
    /// §403
    ///
    /// [`make_spec`]: crate::Mf::make_spec
    pub cur_pen: Pointer,
    /// Likewise.
    ///
    /// §403
    pub cur_path_type: i32,
    /// Coordinates must be at most this big.
    ///
    /// §403
    pub max_allowed: Scaled,
    /// Data for [`make_safe`].
    ///
    /// §427
    ///
    /// [`make_safe`]: crate::paths::octants::Octants::make_safe
    pub before: Box<[Scaled]>,
    /// Data for [`make_safe`].
    ///
    /// §427
    ///
    /// [`make_safe`]: crate::paths::octants::Octants::make_safe
    pub after: Box<[Scaled]>,
    /// Reference back to the path.
    ///
    /// §427
    pub node_to_round: Box<[u16]>,
    /// How many are being used.
    ///
    /// §427
    pub cur_rounding_ptr: i32,
    /// How many have been used.
    ///
    /// §427
    pub max_rounding_ptr: i32,
    /// The current granularity (which normally is `unity`).
    ///
    /// §430
    pub cur_gran: Scaled,
    /// §448
    pub octant_number: Box<[u8]>,
    /// §448
    pub octant_code: Box<[u8]>,
    /// Should we make U-turns in the English manner?
    ///
    /// §455
    pub rev_turns: bool,
}

impl Default for Octants {
    fn default() -> Self {
        Octants {
            cur_x: Scaled(0),
            cur_y: Scaled(0),
            octant_dir: boxed(8),
            cur_spec: Pointer(0),
            turning_number: 0,
            cur_pen: Pointer(0),
            cur_path_type: 0,
            max_allowed: Scaled(0),
            before: boxed(301),
            after: boxed(301),
            node_to_round: boxed(301),
            cur_rounding_ptr: 0,
            max_rounding_ptr: 0,
            cur_gran: Scaled(0),
            octant_number: boxed(8),
            octant_code: boxed(8),
            rev_turns: false,
        }
    }
}

impl Memory {
    /// §435
    pub fn north_edge(&self, p: Pointer) -> Scaled {
        self.y_coord(self.link(p + FOURTH_OCTANT))
    }

    /// §435
    pub fn south_edge(&self, p: Pointer) -> Scaled {
        self.y_coord(self.link(p + FIRST_OCTANT))
    }

    /// §435
    pub fn east_edge(&self, p: Pointer) -> Scaled {
        self.y_coord(self.link(p + SECOND_OCTANT))
    }

    /// §435
    pub fn west_edge(&self, p: Pointer) -> Scaled {
        self.y_coord(self.link(p + SEVENTH_OCTANT))
    }

    /// Removes the cubic following `p`.
    ///
    /// We may need to get rid of constant “dead” cubics that clutter up
    /// the data structure and interfere with autorounding.
    ///
    /// §405
    pub fn remove_cubic(&mut self, mut p: Pointer) {
        let mut q: Pointer = Pointer(0);
        q = self.link(p);
        self.set_right_type(p, self.right_type(q));
        self.set_link(p, self.link(q));
        self.set_x_coord(p, self.x_coord(q));
        self.set_y_coord(p, self.y_coord(q));
        self.set_right_x(p, self.right_x(q));
        self.set_right_y(p, self.right_y(q));
        self.free_node(q, KNOT_NODE_SIZE);
    }
}

impl Octants {
    /// Conversely, the following subroutine sets [`cur_x`] and
    /// [`cur_y`] to the original coordinate values of a point, given an octant
    /// code and the point’s coordinates `(x,y)` after they have been mapped into
    /// the first octant and skewed.
    ///
    /// §388
    ///
    /// [`cur_x`]: field@crate::paths::octants::Octants::cur_x
    /// [`cur_y`]: field@crate::paths::octants::Octants::cur_y
    pub fn unskew(&mut self, mut x: Scaled, mut y: Scaled, mut octant: i32) {
        match octant {
            FIRST_OCTANT => {
                self.cur_x = x + y;
                self.cur_y = y;
            }
            SECOND_OCTANT => {
                self.cur_x = y;
                self.cur_y = x + y;
            }
            THIRD_OCTANT => {
                self.cur_x = -y;
                self.cur_y = x + y;
            }
            FOURTH_OCTANT => {
                self.cur_x = -x - y;
                self.cur_y = y;
            }
            FIFTH_OCTANT => {
                self.cur_x = -x - y;
                self.cur_y = -y;
            }
            SIXTH_OCTANT => {
                self.cur_x = -y;
                self.cur_y = -x - y;
            }
            SEVENTH_OCTANT => {
                self.cur_x = y;
                self.cur_y = -x - y;
            }
            EIGHTH_OCTANT => {
                self.cur_x = x + y;
                self.cur_y = -y;
            }
            _ => {}
        };
    }

    /// The transformation that rotates coordinates, so that first octant motion
    /// can be assumed, is defined by the `skew` subroutine, which sets global
    /// variables [`cur_x`] and [`cur_y`] to the values that are appropriate in a
    /// given octant.  (Octants are encoded as they were in the [`n_arg`] subroutine.)
    ///
    /// This transformation is “skewed” by replacing `(x,y)` by `(x-y,y)`,
    /// once first octant motion has been established. It turns out that
    /// skewed coordinates are somewhat better to work with when curves are
    /// actually digitized.
    ///
    /// §387
    ///
    /// [`cur_x`]: field@crate::paths::octants::Octants::cur_x
    /// [`cur_y`]: field@crate::paths::octants::Octants::cur_y
    /// [`n_arg`]: crate::Mf::n_arg
    pub fn skew(&mut self, mut x: Scaled, mut y: Scaled, mut octant: i32) {
        match octant {
            FIRST_OCTANT => {
                self.cur_x = x - y;
                self.cur_y = y;
            }
            SECOND_OCTANT => {
                self.cur_x = y - x;
                self.cur_y = x;
            }
            THIRD_OCTANT => {
                self.cur_x = y + x;
                self.cur_y = -x;
            }
            FOURTH_OCTANT => {
                self.cur_x = -x - y;
                self.cur_y = y;
            }
            FIFTH_OCTANT => {
                self.cur_x = -x + y;
                self.cur_y = -y;
            }
            SIXTH_OCTANT => {
                self.cur_x = -y + x;
                self.cur_y = -x;
            }
            SEVENTH_OCTANT => {
                self.cur_x = -y - x;
                self.cur_y = x;
            }
            EIGHTH_OCTANT => {
                self.cur_x = x + y;
                self.cur_y = -y;
            }
            _ => {}
        };
    }

    /// The conversion to skewed and rotated coordinates takes place in
    /// stages, and at one point in the transformation we will have negated the
    /// `x` and/or `y` coordinates so as to make curves travel in the first
    /// *quadrant*. At this point the relevant “octant” code will be
    /// either [`first_octant`] (when no transformation has been done),
    /// or `fourth_octant=first_octant+negate_x` (when `x` has been negated),
    /// or `fifth_octant=first_octant+negate_x+negate_y` (when both have been
    /// negated), or `eighth_octant=first_octant+negate_y` (when `y` has been
    /// negated). The `abnegate` routine is sometimes needed to convert
    /// from one of these transformations to another.
    ///
    /// §390
    ///
    /// [`first_octant`]: crate::arith::functions::FIRST_OCTANT
    pub fn abnegate(
        &mut self,
        mut x: Scaled,
        mut y: Scaled,
        mut octant_before: RightType,
        mut octant_after: RightType,
    ) {
        if odd(octant_before.0) == odd(octant_after.0) {
            self.cur_x = x;
        } else {
            self.cur_x = -x;
        };
        if (octant_before > NEGATE_Y) == (octant_after > NEGATE_Y) {
            self.cur_y = y;
        } else {
            self.cur_y = -y;
        };
    }

    /// It’s time now to consider “autorounding,” which tries to make horizontal,
    /// vertical, and diagonal tangents occur at places that will produce appropriate
    /// images after the curve is digitized.
    ///
    /// The first job is to fix things so that `x(t)` plus the horizontal pen offset
    /// is an integer multiple of the
    /// current “granularity” when the derivative `x'(t)` crosses through zero.
    /// The given cyclic path contains regions where `x'(t)≥0` and regions
    /// where `x'(t)≤0`. The [`quadrant_subdivide`] routine is called into action
    /// before any of the path coordinates have been skewed, but some of them
    /// may have been negated. In regions where `x'(t)≥0` we have `right_type= first_octant` or `right_type=eighth_octant`; in regions where `x'(t)≤0`,
    /// we have `right_type=fifth_octant` or `right_type=fourth_octant`.
    ///
    /// Within any such region the transformed `x` values increase monotonically
    /// from, say, `x_0` to `x_1`. We want to modify things by applying a linear
    /// transformation to all `x` coordinates in the region, after which
    /// the `x` values will increase monotonically from round`(x_0)` to round`(x_1)`.
    ///
    /// This rounding scheme sounds quite simple, and it usually is. But several
    /// complications can arise that might make the task more difficult. In the
    /// first place, autorounding is inappropriate at cusps where `x'` jumps
    /// discontinuously past zero without ever being zero. In the second place,
    /// the current pen might be unsymmetric in such a way that `x` coordinates
    /// should round differently in different parts of the curve.
    /// These considerations imply that round`(x_0)` might be greater
    /// than round`(x_1)`, even though `x_0≤x_1`; in such cases we do not want
    /// to carry out the linear transformation. Furthermore, it’s possible to have
    /// round`(x_1)-round (x_0)` positive but much greater than `x_1-x_0`;
    /// then the transformation might distort the curve drastically, and again we
    /// want to avoid it. Finally, the rounded points must be consistent between
    /// adjacent regions, hence we can’t transform one region without knowing
    /// about its neighbors.
    ///
    /// To handle all these complications, we must first look at the whole
    /// cycle and choose rounded `x` values that are “safe.” The following
    /// procedure does this: Given `m` values `(b_0,b_1,…,b_(m-1))` before
    /// rounding and `m` corresponding values `(a_0,a_1,…,a_(m-1))` that would
    /// be desirable after rounding, the `make_safe` routine sets `a`’s to `b`’s
    /// if necessary so that `0≤(a_(k+1)-a_k)/(b_(k+1)-b_k)≤2` afterwards. It is
    /// symmetric under cyclic permutation, reversal, and/or negation of the inputs.
    /// (Instead of `a`, `b`, and `m`, the program uses the names [`after`],
    /// [`before`], and [`cur_rounding_ptr`].)
    ///
    /// §426
    ///
    /// [`after`]: field@crate::paths::octants::Octants::after
    /// [`before`]: field@crate::paths::octants::Octants::before
    /// [`cur_rounding_ptr`]: field@crate::paths::octants::Octants::cur_rounding_ptr
    /// [`quadrant_subdivide`]: crate::Mf::quadrant_subdivide
    pub fn make_safe(&mut self) {
        let mut k: i32 = 0;
        let mut all_safe: bool = false;
        let mut next_a: Scaled = Scaled(0);
        let mut delta_a: Scaled = Scaled(0);
        let mut delta_b: Scaled = Scaled(0);
        self.before[self.cur_rounding_ptr as usize] = self.before[0];
        self.node_to_round[self.cur_rounding_ptr as usize] = Pointer(
                self.node_to_round[0] as i32,
            )
            .0 as u16;
        loop {
            self.after[self.cur_rounding_ptr as usize] = self.after[0];
            all_safe = true;
            next_a = self.after[0];
            for i0 in 0..=self.cur_rounding_ptr - 1 {
                k = i0;
                delta_b = self.before[(k + 1) as usize] - self.before[k as usize];
                if delta_b >= 0 {
                    delta_a = self.after[(k + 1) as usize] - next_a;
                } else {
                    delta_a = next_a - self.after[(k + 1) as usize];
                };
                next_a = self.after[(k + 1) as usize];
                if delta_a < 0 || delta_a > (delta_b + delta_b).abs() {
                    all_safe = false;
                    self.after[k as usize] = self.before[k as usize];
                    if k == self.cur_rounding_ptr - 1 {
                        self.after[0] = self.before[0];
                    } else {
                        self.after[(k + 1) as usize] = self.before[(k + 1) as usize];
                    };
                }
            }
            if all_safe {
                break;
            }
        };
    }

    /// The `good_val` function computes a number `a` that’s as close as
    /// possible to `b`, with the property that `a+o` is a multiple of
    /// [`cur_gran`].
    ///
    /// If we assume that [`cur_gran`] is even (since it will in fact be a multiple
    /// of `unity` in all reasonable applications), we have the identity
    /// `good_val(-b-1,-o)=-good_val(b,o)`.
    ///
    /// §431
    ///
    /// [`cur_gran`]: field@crate::paths::octants::Octants::cur_gran
    pub fn good_val(&mut self, mut b: Scaled, mut o: Scaled) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut a: Scaled = Scaled(0);
        a = b + o;
        if a >= 0 {
            a = a - Scaled(a.0 % self.cur_gran.0) - o;
        } else {
            a = a + Scaled((-(a + 1)).0 % self.cur_gran.0) - self.cur_gran + 1 - o;
        };
        if b - a < a + self.cur_gran - b {
            ret = a;
        } else {
            ret = a + self.cur_gran;
        };
        ret
    }

    /// When we’re rounding a doublepath, we might need to compromise between
    /// two opposing tendencies, if the pen thickness is not a multiple of the
    /// granularity. The following “compromise” adjustment, suggested by
    /// John Hobby, finds the best way out of the dilemma. (Only the value
    /// modulo [`cur_gran`] is relevant in our applications, so the result turns
    /// out to be essentially symmetric in `u` and `v`.)
    ///
    /// §432
    ///
    /// [`cur_gran`]: field@crate::paths::octants::Octants::cur_gran
    pub fn compromise(&mut self, mut u: Scaled, mut v: Scaled) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        ret = self.good_val(u + u, -u - v) / 2;
        ret
    }
}

/// Now here’s a subroutine that’s handy for subdivision: Given a
/// quadratic polynomial `B(a,b,c;t)`, the `crossing_point` function
/// returns the unique [`fraction`] value `t` between 0 and 1 at which
/// `B(a,b,c;t)` changes from positive to negative, or returns
/// `t=fraction_one+1` if no such value exists. If `a<0` (so that `B(a,b,c;t)`
/// is already negative at `t=0`), `crossing_point` returns the value zero.
///
/// §391
///
/// [`fraction`]: crate::arith::Fraction
pub fn crossing_point(mut a: i32, mut b: i32, mut c: i32) -> Fraction {
    let mut ret: Fraction = Fraction(0);
    let mut d: i32 = 0;
    let mut x: i32 = 0;
    let mut xx: i32 = 0;
    let mut x0: i32 = 0;
    let mut x1: i32 = 0;
    let mut x2: i32 = 0;
    if a < 0 {
        ret = Fraction(0);
        return ret;
    }
    if c >= 0 {
        if b >= 0 {
            if c > 0 {
                ret = Fraction(268435457);
                return ret;
            } else if a == 0 && b == 0 {
                ret = Fraction(268435457);
                return ret;
            } else {
                ret = Fraction(268435456);
                return ret;
            };
        }
        if a == 0 {
            ret = Fraction(0);
            return ret;
        }
    } else if a == 0 {
        if b <= 0 {
            ret = Fraction(0);
            return ret;
        }
    }
    d = 1;
    x0 = a;
    x1 = a - b;
    x2 = b - c;
    loop {
        x = (x1 + x2) / 2;
        if x1 - x0 > x0 {
            x2 = x;
            x0 += x0;
            d += d;
        } else {
            xx = x1 + x - x0;
            if xx > x0 {
                x2 = x;
                x0 += x0;
                d += d;
            } else {
                x0 -= xx;
                if x <= x0 {
                    if x + x2 <= x0 {
                        ret = Fraction(268435457);
                        return ret;
                    }
                }
                x1 = x;
                d = d + d + 1;
            };
        };
        if d >= 268435456 {
            break;
        }
    };
    ret = Fraction(d - 268435456);
    ret
}

/// # Subdivision into octants
///
/// See [`paths::octants`](crate::paths::octants).
impl Mf {
    /// §442
    pub fn diag_offset(&self, p: i32) -> Scaled {
        self.memory.x_coord(self.memory.info(self.memory.link(self.octants.cur_pen + p)))
    }

    /// Here’s a routine that prints a cycle spec in symbolic form, so that it
    /// is possible to see what subdivision has been made.  The point coordinates
    /// are converted back from METAFONT’s internal “rotated” form to the external
    /// “true” form. The global variable [`cur_spec`] should point to a knot just
    /// after the beginning of an octant boundary, i.e., such that
    /// `left_type(cur_spec)=endpoint`.
    ///
    /// §394
    ///
    /// [`cur_spec`]: field@crate::paths::octants::Octants::cur_spec
    pub fn print_spec(&mut self, mut s: i32) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut octant: i32 = 0;
        self.print_diagnostic(544, s, true);
        p = self.octants.cur_spec;
        octant = self.memory.left_x(p).0;
        self.print_ln();
        self.octants
            .unskew(
                self.memory.x_coord(self.octants.cur_spec),
                self.memory.y_coord(self.octants.cur_spec),
                octant,
            );
        self.print_two(self.octants.cur_x, self.octants.cur_y);
        self.print(545);
        'l30: loop {
            self.print(self.octants.octant_dir[(octant - 1) as usize] as i32);
            self.print_char(39);
            'l45: loop {
                q = self.memory.link(p);
                if self.memory.right_type(p) == ENDPOINT {
                    break 'l45;
                }
                self.print_nl(556);
                self.octants
                    .unskew(self.memory.right_x(p), self.memory.right_y(p), octant);
                self.print_two(self.octants.cur_x, self.octants.cur_y);
                self.print(523);
                self.octants
                    .unskew(self.memory.left_x(q), self.memory.left_y(q), octant);
                self.print_two(self.octants.cur_x, self.octants.cur_y);
                self.print_nl(520);
                self.octants
                    .unskew(self.memory.x_coord(q), self.memory.y_coord(q), octant);
                self.print_two(self.octants.cur_x, self.octants.cur_y);
                self.print(557);
                self.print_int(self.memory.left_type(q).0 - 1);
                p = q;
            };
            if q == self.octants.cur_spec {
                break 'l30;
            }
            p = q;
            octant = self.memory.left_x(p).0;
            self.print_nl(546);
        };
        self.print_nl(547);
        self.end_diagnostic(true);
    }

    /// A much more compact version of a spec is printed to help users identify
    /// “strange paths.”
    ///
    /// §398
    pub fn print_strange(&mut self, mut s: i32) {
        let mut p: Pointer = Pointer(0);
        let mut f: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut t: i32 = 0;
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.print_nl(62);
        p = self.octants.cur_spec;
        t = 256;
        loop {
            p = self.memory.link(p);
            if self.memory.left_type(p) != ENDPOINT {
                if self.memory.left_type(p).0 < t {
                    f = p;
                }
                t = self.memory.left_type(p).0;
            }
            if p == self.octants.cur_spec {
                break;
            }
        };
        p = self.octants.cur_spec;
        q = p;
        loop {
            p = self.memory.link(p);
            if self.memory.left_type(p) == ENDPOINT {
                q = p;
            }
            if p == f {
                break;
            }
        };
        t = 0;
        loop {
            if self.memory.left_type(p) != ENDPOINT {
                if self.memory.left_type(p).0 != t {
                    t = self.memory.left_type(p).0;
                    self.print_char(32);
                    self.print_int(t - 1);
                }
                if q != MEM_MIN {
                    if self.memory.left_type(self.memory.link(q)) == ENDPOINT {
                        self.print(558);
                        self.print(
                            self
                                .octants
                                .octant_dir[(self.memory.left_x(q).0 - 1) as usize] as i32,
                        );
                        q = self.memory.link(q);
                        while self.memory.left_type(self.memory.link(q)) == ENDPOINT {
                            self.print_char(32);
                            self.print(
                                self
                                    .octants
                                    .octant_dir[(self.memory.left_x(q).0 - 1) as usize] as i32,
                            );
                            q = self.memory.link(q);
                        }
                        self.print_char(41);
                    }
                    self.print_char(32);
                    self.print(
                        self.octants.octant_dir[(self.memory.left_x(q).0 - 1) as usize]
                            as i32,
                    );
                    q = Pointer(MEM_MIN);
                }
            } else if q == MEM_MIN {
                q = p;
            }
            p = self.memory.link(p);
            if p == f {
                break;
            }
        };
        self.print_char(32);
        self.print_int(self.memory.left_type(p).0 - 1);
        if q != MEM_MIN {
            if self.memory.left_type(self.memory.link(q)) == ENDPOINT {
                self.print(558);
                self.print(
                    self.octants.octant_dir[(self.memory.left_x(q).0 - 1) as usize]
                        as i32,
                );
                q = self.memory.link(q);
                while self.memory.left_type(self.memory.link(q)) == ENDPOINT {
                    self.print_char(32);
                    self.print(
                        self.octants.octant_dir[(self.memory.left_x(q).0 - 1) as usize]
                            as i32,
                    );
                    q = self.memory.link(q);
                }
                self.print_char(41);
            }
        }
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.print_nl(261);
        self.print(s);
    }

    /// Splits the cubic after `p`.
    ///
    /// When a cubic is split at a [`fraction`] value `t`, we obtain two cubics
    /// whose Bézier control points are obtained by a generalization of the
    /// bisection process: The formula
    /// ‘`z_k^((j+1))=1/2(z_k^((j))+z_(k+1)^((j)))`’ becomes
    /// ‘`z_k^((j+1))=t[z_k^((j)),z_(k+1)^((j))]`’.
    ///
    /// It is convenient to define a `WEB` macro `t_of_the_way` such that
    /// `t_of_the_way(a)(b)` expands to `a-(a-b)*t`, i.e., to `t[a,b]`.
    ///
    /// If `0<=t<=1`, the quantity `t[a,b]` is always between `a` and `b`, even in
    /// the presence of rounding errors. Our subroutines
    /// also obey the identity `t[a,b]+t[b,a]=a+b`.
    ///
    /// §410
    ///
    /// [`fraction`]: crate::arith::Fraction
    pub fn split_cubic(
        &mut self,
        mut p: Pointer,
        mut t: Fraction,
        mut xq: Scaled,
        mut yq: Scaled,
    ) {
        let mut v: Scaled = Scaled(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        q = self.memory.link(p);
        r = self.get_node(KNOT_NODE_SIZE);
        self.memory.set_link(p, r);
        self.memory.set_link(r, q);
        self.memory.set_left_type(r, self.memory.left_type(q));
        self.memory.set_right_type(r, self.memory.right_type(p));
        v = self.memory.right_x(p)
            - Scaled(
                self
                    .arith
                    .take_fraction((self.memory.right_x(p) - self.memory.left_x(q)).0, t),
            );
        let t0 = self.memory.x_coord(p)
            - Scaled(
                self
                    .arith
                    .take_fraction(
                        (self.memory.x_coord(p) - self.memory.right_x(p)).0,
                        t,
                    ),
            );
        self.memory.set_right_x(p, t0);
        let t1 = self.memory.left_x(q)
            - Scaled(self.arith.take_fraction((self.memory.left_x(q) - xq).0, t));
        self.memory.set_left_x(q, t1);
        let t2 = self.memory.right_x(p)
            - Scaled(self.arith.take_fraction((self.memory.right_x(p) - v).0, t));
        self.memory.set_left_x(r, t2);
        let t3 = v - Scaled(self.arith.take_fraction((v - self.memory.left_x(q)).0, t));
        self.memory.set_right_x(r, t3);
        let t4 = self.memory.left_x(r)
            - Scaled(
                self
                    .arith
                    .take_fraction((self.memory.left_x(r) - self.memory.right_x(r)).0, t),
            );
        self.memory.set_x_coord(r, t4);
        v = self.memory.right_y(p)
            - Scaled(
                self
                    .arith
                    .take_fraction((self.memory.right_y(p) - self.memory.left_y(q)).0, t),
            );
        let t5 = self.memory.y_coord(p)
            - Scaled(
                self
                    .arith
                    .take_fraction(
                        (self.memory.y_coord(p) - self.memory.right_y(p)).0,
                        t,
                    ),
            );
        self.memory.set_right_y(p, t5);
        let t6 = self.memory.left_y(q)
            - Scaled(self.arith.take_fraction((self.memory.left_y(q) - yq).0, t));
        self.memory.set_left_y(q, t6);
        let t7 = self.memory.right_y(p)
            - Scaled(self.arith.take_fraction((self.memory.right_y(p) - v).0, t));
        self.memory.set_left_y(r, t7);
        let t8 = v - Scaled(self.arith.take_fraction((v - self.memory.left_y(q)).0, t));
        self.memory.set_right_y(r, t8);
        let t9 = self.memory.left_y(r)
            - Scaled(
                self
                    .arith
                    .take_fraction((self.memory.left_y(r) - self.memory.right_y(r)).0, t),
            );
        self.memory.set_y_coord(r, t9);
    }

    /// The subdivision process proceeds by first swapping `x ↔ -x`, if
    /// necessary, to ensure that `x'≥0`; then swapping `y ↔ -y`, if necessary,
    /// to ensure that `y'≥0`; and finally swapping `x ↔ y`, if necessary,
    /// to ensure that `x'≥y'`.
    ///
    /// Recall that the octant codes have been defined in such a way that, for
    /// example, `third_octant=first_octant+negate_x+switch_x_and_y`. The program
    /// uses the fact that `negate_x<negate_y<switch_x_and_y` to handle “double
    /// negation”: If `c` is an octant code that possibly involves [`negate_x`]
    /// and/or [`negate_y`], but not [`switch_x_and_y`], then negating `y` changes `c`
    /// either to `c+negate_y` or `c-negate_y`, depending on whether
    /// `c<=negate_y` or `c>negate_y`. Octant codes are always greater than zero.
    ///
    /// The first step is to subdivide on `x` and `y` only, so that horizontal
    /// and vertical autorounding can be done before we compare `x'` to `y'`.
    ///
    /// §406
    ///
    /// [`negate_x`]: crate::arith::functions::NEGATE_X
    /// [`negate_y`]: crate::arith::functions::NEGATE_Y
    /// [`switch_x_and_y`]: crate::arith::functions::SWITCH_X_AND_Y
    pub fn quadrant_subdivide(&mut self) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut pp: Pointer = Pointer(0);
        let mut qq: Pointer = Pointer(0);
        let mut first_x: Scaled = Scaled(0);
        let mut first_y: Scaled = Scaled(0);
        let mut del1: Scaled = Scaled(0);
        let mut del2: Scaled = Scaled(0);
        let mut del3: Scaled = Scaled(0);
        let mut del: Scaled = Scaled(0);
        let mut dmax: Scaled = Scaled(0);
        let mut t: Fraction = Fraction(0);
        let mut dest_x: Scaled = Scaled(0);
        let mut dest_y: Scaled = Scaled(0);
        let mut constant_x: bool = false;
        p = self.octants.cur_spec;
        first_x = self.memory.x_coord(self.octants.cur_spec);
        first_y = self.memory.y_coord(self.octants.cur_spec);
        loop {
            'l22_loop: loop {
                q = self.memory.link(p);
                if q == self.octants.cur_spec {
                    dest_x = first_x;
                    dest_y = first_y;
                } else {
                    dest_x = self.memory.x_coord(q);
                    dest_y = self.memory.y_coord(q);
                };
                del1 = self.memory.right_x(p) - self.memory.x_coord(p);
                del2 = self.memory.left_x(q) - self.memory.right_x(p);
                del3 = dest_x - self.memory.left_x(q);
                if del1 != 0 {
                    del = del1;
                } else if del2 != 0 {
                    del = del2;
                } else {
                    del = del3;
                };
                if del != 0 {
                    dmax = (del1).abs();
                    if (del2).abs() > dmax {
                        dmax = (del2).abs();
                    }
                    if (del3).abs() > dmax {
                        dmax = (del3).abs();
                    }
                    while dmax < 134217728 {
                        dmax += dmax;
                        del1 += del1;
                        del2 += del2;
                        del3 += del3;
                    }
                }
                if del == 0 {
                    constant_x = true;
                } else {
                    constant_x = false;
                    if del < 0 {
                        self.memory.set_x_coord(p, -self.memory.x_coord(p));
                        self.memory.set_right_x(p, -self.memory.right_x(p));
                        self.memory.set_left_x(q, -self.memory.left_x(q));
                        del1 = -del1;
                        del2 = -del2;
                        del3 = -del3;
                        dest_x = -dest_x;
                        self.memory.set_right_type(p, RightType(2));
                    }
                    t = crossing_point(del1.0, del2.0, del3.0);
                    if t < 268435456 {
                        self.split_cubic(p, t, dest_x, dest_y);
                        r = self.memory.link(p);
                        if self.memory.right_type(r) > NEGATE_X {
                            self.memory.set_right_type(r, RightType(FIRST_OCTANT));
                        } else {
                            self.memory.set_right_type(r, RightType(2));
                        };
                        if self.memory.x_coord(r) < self.memory.x_coord(p) {
                            self.memory.set_x_coord(r, self.memory.x_coord(p));
                        }
                        self.memory.set_left_x(r, self.memory.x_coord(r));
                        if self.memory.right_x(p) > self.memory.x_coord(r) {
                            self.memory.set_right_x(p, self.memory.x_coord(r));
                        }
                        self.memory.set_x_coord(r, -self.memory.x_coord(r));
                        self.memory.set_right_x(r, self.memory.x_coord(r));
                        self.memory.set_left_x(q, -self.memory.left_x(q));
                        dest_x = -dest_x;
                        del2 = del2
                            - Scaled(self.arith.take_fraction((del2 - del3).0, t));
                        if del2 > 0 {
                            del2 = Scaled(0);
                        }
                        t = crossing_point(0, (-del2).0, (-del3).0);
                        if t < 268435456 {
                            self.split_cubic(r, t, dest_x, dest_y);
                            s = self.memory.link(r);
                            if self.memory.x_coord(s) < dest_x {
                                self.memory.set_x_coord(s, dest_x);
                            }
                            if self.memory.x_coord(s) < self.memory.x_coord(r) {
                                self.memory.set_x_coord(s, self.memory.x_coord(r));
                            }
                            self.memory.set_right_type(s, self.memory.right_type(p));
                            self.memory.set_left_x(s, self.memory.x_coord(s));
                            if self.memory.left_x(q) < dest_x {
                                self.memory.set_left_x(q, -dest_x);
                            } else if self.memory.left_x(q) > self.memory.x_coord(s) {
                                self.memory.set_left_x(q, -self.memory.x_coord(s));
                            } else {
                                self.memory.set_left_x(q, -self.memory.left_x(q));
                            };
                            self.memory.set_x_coord(s, -self.memory.x_coord(s));
                            self.memory.set_right_x(s, self.memory.x_coord(s));
                        } else {
                            if self.memory.x_coord(r) > dest_x {
                                self.memory.set_x_coord(r, dest_x);
                                self.memory.set_left_x(r, -self.memory.x_coord(r));
                                self.memory.set_right_x(r, self.memory.x_coord(r));
                            }
                            if self.memory.left_x(q) > dest_x {
                                self.memory.set_left_x(q, dest_x);
                            } else if self.memory.left_x(q) < self.memory.x_coord(r) {
                                self.memory.set_left_x(q, self.memory.x_coord(r));
                            }
                        };
                    }
                };
                pp = p;
                loop {
                    qq = self.memory.link(pp);
                    self.octants
                        .abnegate(
                            self.memory.x_coord(qq),
                            self.memory.y_coord(qq),
                            self.memory.right_type(qq),
                            self.memory.right_type(pp),
                        );
                    dest_x = self.octants.cur_x;
                    dest_y = self.octants.cur_y;
                    del1 = self.memory.right_y(pp) - self.memory.y_coord(pp);
                    del2 = self.memory.left_y(qq) - self.memory.right_y(pp);
                    del3 = dest_y - self.memory.left_y(qq);
                    if del1 != 0 {
                        del = del1;
                    } else if del2 != 0 {
                        del = del2;
                    } else {
                        del = del3;
                    };
                    if del != 0 {
                        dmax = (del1).abs();
                        if (del2).abs() > dmax {
                            dmax = (del2).abs();
                        }
                        if (del3).abs() > dmax {
                            dmax = (del3).abs();
                        }
                        while dmax < 134217728 {
                            dmax += dmax;
                            del1 += del1;
                            del2 += del2;
                            del3 += del3;
                        }
                    }
                    if del != 0 {
                        if del < 0 {
                            self.memory.set_y_coord(pp, -self.memory.y_coord(pp));
                            self.memory.set_right_y(pp, -self.memory.right_y(pp));
                            self.memory.set_left_y(qq, -self.memory.left_y(qq));
                            del1 = -del1;
                            del2 = -del2;
                            del3 = -del3;
                            dest_y = -dest_y;
                            self.memory
                                .set_right_type(
                                    pp,
                                    RightType(self.memory.right_type(pp).0 + NEGATE_Y.0),
                                );
                        }
                        t = crossing_point(del1.0, del2.0, del3.0);
                        if t < 268435456 {
                            self.split_cubic(pp, t, dest_x, dest_y);
                            r = self.memory.link(pp);
                            if self.memory.right_type(r) > NEGATE_Y {
                                self.memory
                                    .set_right_type(
                                        r,
                                        RightType(self.memory.right_type(r).0 - NEGATE_Y.0),
                                    );
                            } else {
                                self.memory
                                    .set_right_type(
                                        r,
                                        RightType(self.memory.right_type(r).0 + NEGATE_Y.0),
                                    );
                            };
                            if self.memory.y_coord(r) < self.memory.y_coord(pp) {
                                self.memory.set_y_coord(r, self.memory.y_coord(pp));
                            }
                            self.memory.set_left_y(r, self.memory.y_coord(r));
                            if self.memory.right_y(pp) > self.memory.y_coord(r) {
                                self.memory.set_right_y(pp, self.memory.y_coord(r));
                            }
                            self.memory.set_y_coord(r, -self.memory.y_coord(r));
                            self.memory.set_right_y(r, self.memory.y_coord(r));
                            self.memory.set_left_y(qq, -self.memory.left_y(qq));
                            dest_y = -dest_y;
                            if self.memory.x_coord(r) < self.memory.x_coord(pp) {
                                self.memory.set_x_coord(r, self.memory.x_coord(pp));
                            } else if self.memory.x_coord(r) > dest_x {
                                self.memory.set_x_coord(r, dest_x);
                            }
                            if self.memory.left_x(r) > self.memory.x_coord(r) {
                                self.memory.set_left_x(r, self.memory.x_coord(r));
                                if self.memory.right_x(pp) > self.memory.x_coord(r) {
                                    self.memory.set_right_x(pp, self.memory.x_coord(r));
                                }
                            }
                            if self.memory.right_x(r) < self.memory.x_coord(r) {
                                self.memory.set_right_x(r, self.memory.x_coord(r));
                                if self.memory.left_x(qq) < self.memory.x_coord(r) {
                                    self.memory.set_left_x(qq, self.memory.x_coord(r));
                                }
                            }
                            del2 = del2
                                - Scaled(self.arith.take_fraction((del2 - del3).0, t));
                            if del2 > 0 {
                                del2 = Scaled(0);
                            }
                            t = crossing_point(0, (-del2).0, (-del3).0);
                            if t < 268435456 {
                                self.split_cubic(r, t, dest_x, dest_y);
                                s = self.memory.link(r);
                                if self.memory.y_coord(s) < dest_y {
                                    self.memory.set_y_coord(s, dest_y);
                                }
                                if self.memory.y_coord(s) < self.memory.y_coord(r) {
                                    self.memory.set_y_coord(s, self.memory.y_coord(r));
                                }
                                self.memory.set_right_type(s, self.memory.right_type(pp));
                                self.memory.set_left_y(s, self.memory.y_coord(s));
                                if self.memory.left_y(qq) < dest_y {
                                    self.memory.set_left_y(qq, -dest_y);
                                } else if self.memory.left_y(qq) > self.memory.y_coord(s) {
                                    self.memory.set_left_y(qq, -self.memory.y_coord(s));
                                } else {
                                    self.memory.set_left_y(qq, -self.memory.left_y(qq));
                                };
                                self.memory.set_y_coord(s, -self.memory.y_coord(s));
                                self.memory.set_right_y(s, self.memory.y_coord(s));
                                if self.memory.x_coord(s) < self.memory.x_coord(r) {
                                    self.memory.set_x_coord(s, self.memory.x_coord(r));
                                } else if self.memory.x_coord(s) > dest_x {
                                    self.memory.set_x_coord(s, dest_x);
                                }
                                if self.memory.left_x(s) > self.memory.x_coord(s) {
                                    self.memory.set_left_x(s, self.memory.x_coord(s));
                                    if self.memory.right_x(r) > self.memory.x_coord(s) {
                                        self.memory.set_right_x(r, self.memory.x_coord(s));
                                    }
                                }
                                if self.memory.right_x(s) < self.memory.x_coord(s) {
                                    self.memory.set_right_x(s, self.memory.x_coord(s));
                                    if self.memory.left_x(qq) < self.memory.x_coord(s) {
                                        self.memory.set_left_x(qq, self.memory.x_coord(s));
                                    }
                                }
                            } else {
                                if self.memory.y_coord(r) > dest_y {
                                    self.memory.set_y_coord(r, dest_y);
                                    self.memory.set_left_y(r, -self.memory.y_coord(r));
                                    self.memory.set_right_y(r, self.memory.y_coord(r));
                                }
                                if self.memory.left_y(qq) > dest_y {
                                    self.memory.set_left_y(qq, dest_y);
                                } else if self.memory.left_y(qq) < self.memory.y_coord(r) {
                                    self.memory.set_left_y(qq, self.memory.y_coord(r));
                                }
                            };
                        }
                    } else if constant_x {
                        if q != p {
                            self.memory.remove_cubic(p);
                            if self.octants.cur_spec != q {
                                continue 'l22_loop;
                            } else {
                                self.octants.cur_spec = p;
                                return;
                            };
                        }
                    } else if !odd(self.memory.right_type(pp).0) {
                        self.memory.set_y_coord(pp, -self.memory.y_coord(pp));
                        self.memory.set_right_y(pp, -self.memory.right_y(pp));
                        self.memory.set_left_y(qq, -self.memory.left_y(qq));
                        del1 = -del1;
                        del2 = -del2;
                        del3 = -del3;
                        dest_y = -dest_y;
                        self.memory
                            .set_right_type(
                                pp,
                                RightType(self.memory.right_type(pp).0 + NEGATE_Y.0),
                            );
                    }
                    pp = qq;
                    if pp == q {
                        break;
                    }
                };
                if constant_x {
                    pp = p;
                    loop {
                        qq = self.memory.link(pp);
                        if self.memory.right_type(pp) > NEGATE_Y {
                            self.memory
                                .set_right_type(
                                    pp,
                                    RightType(self.memory.right_type(pp).0 + NEGATE_X.0),
                                );
                            self.memory.set_x_coord(pp, -self.memory.x_coord(pp));
                            self.memory.set_right_x(pp, -self.memory.right_x(pp));
                            self.memory.set_left_x(qq, -self.memory.left_x(qq));
                        }
                        pp = qq;
                        if pp == q {
                            break;
                        }
                    };
                }
                p = q;
                break 'l22_loop;
            };
            if p == self.octants.cur_spec {
                break;
            }
        };
    }

    /// Finally, the process of subdividing to make `x'≥y'` is like the other
    /// two subdivisions, with a few new twists. We skew the coordinates at this time.
    ///
    /// §419
    pub fn octant_subdivide(&mut self) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut del1: Scaled = Scaled(0);
        let mut del2: Scaled = Scaled(0);
        let mut del3: Scaled = Scaled(0);
        let mut del: Scaled = Scaled(0);
        let mut dmax: Scaled = Scaled(0);
        let mut t: Fraction = Fraction(0);
        let mut dest_x: Scaled = Scaled(0);
        let mut dest_y: Scaled = Scaled(0);
        p = self.octants.cur_spec;
        loop {
            q = self.memory.link(p);
            self.memory.set_x_coord(p, self.memory.x_coord(p) - self.memory.y_coord(p));
            self.memory.set_right_x(p, self.memory.right_x(p) - self.memory.right_y(p));
            self.memory.set_left_x(q, self.memory.left_x(q) - self.memory.left_y(q));
            if q == self.octants.cur_spec {
                self.octants
                    .unskew(
                        self.memory.x_coord(q),
                        self.memory.y_coord(q),
                        self.memory.right_type(q).0,
                    );
                self.octants
                    .skew(
                        self.octants.cur_x,
                        self.octants.cur_y,
                        self.memory.right_type(p).0,
                    );
                dest_x = self.octants.cur_x;
                dest_y = self.octants.cur_y;
            } else {
                self.octants
                    .abnegate(
                        self.memory.x_coord(q),
                        self.memory.y_coord(q),
                        self.memory.right_type(q),
                        self.memory.right_type(p),
                    );
                dest_x = self.octants.cur_x - self.octants.cur_y;
                dest_y = self.octants.cur_y;
            };
            del1 = self.memory.right_x(p) - self.memory.x_coord(p);
            del2 = self.memory.left_x(q) - self.memory.right_x(p);
            del3 = dest_x - self.memory.left_x(q);
            if del1 != 0 {
                del = del1;
            } else if del2 != 0 {
                del = del2;
            } else {
                del = del3;
            };
            if del != 0 {
                dmax = (del1).abs();
                if (del2).abs() > dmax {
                    dmax = (del2).abs();
                }
                if (del3).abs() > dmax {
                    dmax = (del3).abs();
                }
                while dmax < 134217728 {
                    dmax += dmax;
                    del1 += del1;
                    del2 += del2;
                    del3 += del3;
                }
            }
            if del != 0 {
                if del < 0 {
                    self.memory
                        .set_y_coord(p, self.memory.x_coord(p) + self.memory.y_coord(p));
                    self.memory.set_x_coord(p, -self.memory.x_coord(p));
                    self.memory
                        .set_right_y(p, self.memory.right_x(p) + self.memory.right_y(p));
                    self.memory.set_right_x(p, -self.memory.right_x(p));
                    self.memory
                        .set_left_y(q, self.memory.left_x(q) + self.memory.left_y(q));
                    self.memory.set_left_x(q, -self.memory.left_x(q));
                    del1 = -del1;
                    del2 = -del2;
                    del3 = -del3;
                    dest_y = dest_x + dest_y;
                    dest_x = -dest_x;
                    self.memory
                        .set_right_type(
                            p,
                            RightType(self.memory.right_type(p).0 + SWITCH_X_AND_Y.0),
                        );
                }
                t = crossing_point(del1.0, del2.0, del3.0);
                if t < 268435456 {
                    self.split_cubic(p, t, dest_x, dest_y);
                    r = self.memory.link(p);
                    if self.memory.right_type(r) > SWITCH_X_AND_Y {
                        self.memory
                            .set_right_type(
                                r,
                                RightType(self.memory.right_type(r).0 - SWITCH_X_AND_Y.0),
                            );
                    } else {
                        self.memory
                            .set_right_type(
                                r,
                                RightType(self.memory.right_type(r).0 + SWITCH_X_AND_Y.0),
                            );
                    };
                    if self.memory.y_coord(r) < self.memory.y_coord(p) {
                        self.memory.set_y_coord(r, self.memory.y_coord(p));
                    } else if self.memory.y_coord(r) > dest_y {
                        self.memory.set_y_coord(r, dest_y);
                    }
                    if self.memory.x_coord(p) + self.memory.y_coord(r) > dest_x + dest_y
                    {
                        self.memory
                            .set_y_coord(r, dest_x + dest_y - self.memory.x_coord(p));
                    }
                    if self.memory.left_y(r) > self.memory.y_coord(r) {
                        self.memory.set_left_y(r, self.memory.y_coord(r));
                        if self.memory.right_y(p) > self.memory.y_coord(r) {
                            self.memory.set_right_y(p, self.memory.y_coord(r));
                        }
                    }
                    if self.memory.right_y(r) < self.memory.y_coord(r) {
                        self.memory.set_right_y(r, self.memory.y_coord(r));
                        if self.memory.left_y(q) < self.memory.y_coord(r) {
                            self.memory.set_left_y(q, self.memory.y_coord(r));
                        }
                    }
                    if self.memory.x_coord(r) < self.memory.x_coord(p) {
                        self.memory.set_x_coord(r, self.memory.x_coord(p));
                    } else if self.memory.x_coord(r) + self.memory.y_coord(r)
                        > dest_x + dest_y
                    {
                        self.memory
                            .set_x_coord(r, dest_x + dest_y - self.memory.y_coord(r));
                    }
                    self.memory.set_left_x(r, self.memory.x_coord(r));
                    if self.memory.right_x(p) > self.memory.x_coord(r) {
                        self.memory.set_right_x(p, self.memory.x_coord(r));
                    }
                    self.memory
                        .set_y_coord(r, self.memory.y_coord(r) + self.memory.x_coord(r));
                    self.memory
                        .set_right_y(r, self.memory.right_y(r) + self.memory.x_coord(r));
                    self.memory.set_x_coord(r, -self.memory.x_coord(r));
                    self.memory.set_right_x(r, self.memory.x_coord(r));
                    self.memory
                        .set_left_y(q, self.memory.left_y(q) + self.memory.left_x(q));
                    self.memory.set_left_x(q, -self.memory.left_x(q));
                    dest_y += dest_x;
                    dest_x = -dest_x;
                    if self.memory.right_y(r) < self.memory.y_coord(r) {
                        self.memory.set_right_y(r, self.memory.y_coord(r));
                        if self.memory.left_y(q) < self.memory.y_coord(r) {
                            self.memory.set_left_y(q, self.memory.y_coord(r));
                        }
                    }
                    del2 = del2 - Scaled(self.arith.take_fraction((del2 - del3).0, t));
                    if del2 > 0 {
                        del2 = Scaled(0);
                    }
                    t = crossing_point(0, (-del2).0, (-del3).0);
                    if t < 268435456 {
                        self.split_cubic(r, t, dest_x, dest_y);
                        s = self.memory.link(r);
                        if self.memory.y_coord(s) < self.memory.y_coord(r) {
                            self.memory.set_y_coord(s, self.memory.y_coord(r));
                        } else if self.memory.y_coord(s) > dest_y {
                            self.memory.set_y_coord(s, dest_y);
                        }
                        if self.memory.x_coord(r) + self.memory.y_coord(s)
                            > dest_x + dest_y
                        {
                            self.memory
                                .set_y_coord(s, dest_x + dest_y - self.memory.x_coord(r));
                        }
                        if self.memory.left_y(s) > self.memory.y_coord(s) {
                            self.memory.set_left_y(s, self.memory.y_coord(s));
                            if self.memory.right_y(r) > self.memory.y_coord(s) {
                                self.memory.set_right_y(r, self.memory.y_coord(s));
                            }
                        }
                        if self.memory.right_y(s) < self.memory.y_coord(s) {
                            self.memory.set_right_y(s, self.memory.y_coord(s));
                            if self.memory.left_y(q) < self.memory.y_coord(s) {
                                self.memory.set_left_y(q, self.memory.y_coord(s));
                            }
                        }
                        if self.memory.x_coord(s) + self.memory.y_coord(s)
                            > dest_x + dest_y
                        {
                            self.memory
                                .set_x_coord(s, dest_x + dest_y - self.memory.y_coord(s));
                        } else {
                            if self.memory.x_coord(s) < dest_x {
                                self.memory.set_x_coord(s, dest_x);
                            }
                            if self.memory.x_coord(s) < self.memory.x_coord(r) {
                                self.memory.set_x_coord(s, self.memory.x_coord(r));
                            }
                        };
                        self.memory.set_right_type(s, self.memory.right_type(p));
                        self.memory.set_left_x(s, self.memory.x_coord(s));
                        if self.memory.left_x(q) < dest_x {
                            self.memory.set_left_y(q, self.memory.left_y(q) + dest_x);
                            self.memory.set_left_x(q, -dest_x);
                        } else if self.memory.left_x(q) > self.memory.x_coord(s) {
                            self.memory
                                .set_left_y(
                                    q,
                                    self.memory.left_y(q) + self.memory.x_coord(s),
                                );
                            self.memory.set_left_x(q, -self.memory.x_coord(s));
                        } else {
                            self.memory
                                .set_left_y(
                                    q,
                                    self.memory.left_y(q) + self.memory.left_x(q),
                                );
                            self.memory.set_left_x(q, -self.memory.left_x(q));
                        };
                        self.memory
                            .set_y_coord(
                                s,
                                self.memory.y_coord(s) + self.memory.x_coord(s),
                            );
                        self.memory
                            .set_right_y(
                                s,
                                self.memory.right_y(s) + self.memory.x_coord(s),
                            );
                        self.memory.set_x_coord(s, -self.memory.x_coord(s));
                        self.memory.set_right_x(s, self.memory.x_coord(s));
                        if self.memory.right_y(s) < self.memory.y_coord(s) {
                            self.memory.set_right_y(s, self.memory.y_coord(s));
                            if self.memory.left_y(q) < self.memory.y_coord(s) {
                                self.memory.set_left_y(q, self.memory.y_coord(s));
                            }
                        }
                    } else {
                        if self.memory.x_coord(r) > dest_x {
                            self.memory.set_x_coord(r, dest_x);
                            self.memory.set_left_x(r, -self.memory.x_coord(r));
                            self.memory.set_right_x(r, self.memory.x_coord(r));
                        }
                        if self.memory.left_x(q) > dest_x {
                            self.memory.set_left_x(q, dest_x);
                        } else if self.memory.left_x(q) < self.memory.x_coord(r) {
                            self.memory.set_left_x(q, self.memory.x_coord(r));
                        }
                    };
                }
            }
            p = q;
            if p == self.octants.cur_spec {
                break;
            }
        };
    }

    /// New entries go into the tables via the `before_and_after` routine:
    ///
    /// §429
    pub fn before_and_after(&mut self, mut b: Scaled, mut a: Scaled, mut p: Pointer) {
        if self.octants.cur_rounding_ptr == self.octants.max_rounding_ptr {
            if self.octants.max_rounding_ptr < MAX_WIGGLE {
                self.octants.max_rounding_ptr += 1;
            } else {
                self.overflow(568, MAX_WIGGLE);
            };
        }
        self.octants.after[self.octants.cur_rounding_ptr as usize] = a;
        self.octants.before[self.octants.cur_rounding_ptr as usize] = b;
        self.octants.node_to_round[self.octants.cur_rounding_ptr as usize] = p.0 as u16;
        self.octants.cur_rounding_ptr += 1;
    }

    /// Here, then, is the procedure that rounds `x` coordinates as described;
    /// it does the same for `y` coordinates too, independently.
    ///
    /// §433
    pub fn xy_round(&mut self) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut b: Scaled = Scaled(0);
        let mut a: Scaled = Scaled(0);
        let mut pen_edge: Scaled = Scaled(0);
        let mut alpha: Fraction = Fraction(0);
        self.octants.cur_gran = (self.internals.internal[36]).abs();
        if self.octants.cur_gran == 0 {
            self.octants.cur_gran = Scaled(65536);
        }
        p = self.octants.cur_spec;
        self.octants.cur_rounding_ptr = 0;
        loop {
            q = self.memory.link(p);
            if odd(self.memory.right_type(p).0) != odd(self.memory.right_type(q).0) {
                if odd(self.memory.right_type(q).0) {
                    b = self.memory.x_coord(q);
                } else {
                    b = -self.memory.x_coord(q);
                };
                if (self.memory.x_coord(q) - self.memory.right_x(q)).abs() < 655
                    || (self.memory.x_coord(q) + self.memory.left_x(q)).abs() < 655
                {
                    if self.octants.cur_pen == 3 {
                        pen_edge = Scaled(0);
                    } else if self.octants.cur_path_type == DOUBLE_PATH_CODE {
                        pen_edge = self
                            .octants
                            .compromise(
                                self.memory.east_edge(self.octants.cur_pen),
                                self.memory.west_edge(self.octants.cur_pen),
                            );
                    } else if odd(self.memory.right_type(q).0) {
                        pen_edge = self.memory.west_edge(self.octants.cur_pen);
                    } else {
                        pen_edge = self.memory.east_edge(self.octants.cur_pen);
                    };
                    a = self.octants.good_val(b, pen_edge);
                } else {
                    a = b;
                };
                if (a).abs() > self.octants.max_allowed {
                    if a > 0 {
                        a = self.octants.max_allowed;
                    } else {
                        a = -self.octants.max_allowed;
                    };
                }
                self.before_and_after(b, a, q);
            }
            p = q;
            if p == self.octants.cur_spec {
                break;
            }
        };
        if self.octants.cur_rounding_ptr > 0 {
            self.octants.make_safe();
            loop {
                self.octants.cur_rounding_ptr -= 1;
                if self.octants.after[self.octants.cur_rounding_ptr as usize]
                    != self.octants.before[self.octants.cur_rounding_ptr as usize]
                    || self.octants.after[(self.octants.cur_rounding_ptr + 1) as usize]
                        != self
                            .octants
                            .before[(self.octants.cur_rounding_ptr + 1) as usize]
                {
                    p = Pointer(
                        self
                            .octants
                            .node_to_round[self.octants.cur_rounding_ptr as usize] as i32,
                    );
                    if odd(self.memory.right_type(p).0) {
                        b = self.octants.before[self.octants.cur_rounding_ptr as usize];
                        a = self.octants.after[self.octants.cur_rounding_ptr as usize];
                    } else {
                        b = -self.octants.before[self.octants.cur_rounding_ptr as usize];
                        a = -self.octants.after[self.octants.cur_rounding_ptr as usize];
                    };
                    if self.octants.before[self.octants.cur_rounding_ptr as usize]
                        == self
                            .octants
                            .before[(self.octants.cur_rounding_ptr + 1) as usize]
                    {
                        alpha = Fraction(268435456);
                    } else {
                        alpha = self
                            .arith
                            .make_fraction(
                                (self
                                    .octants
                                    .after[(self.octants.cur_rounding_ptr + 1) as usize]
                                    - self
                                        .octants
                                        .after[self.octants.cur_rounding_ptr as usize])
                                    .0,
                                (self
                                    .octants
                                    .before[(self.octants.cur_rounding_ptr + 1) as usize]
                                    - self
                                        .octants
                                        .before[self.octants.cur_rounding_ptr as usize])
                                    .0,
                            );
                    };
                    loop {
                        let t0 = Scaled(
                            self
                                .arith
                                .take_fraction(
                                    alpha.0,
                                    Fraction((self.memory.x_coord(p) - b).0),
                                ),
                        ) + a;
                        self.memory.set_x_coord(p, t0);
                        let t1 = Scaled(
                            self
                                .arith
                                .take_fraction(
                                    alpha.0,
                                    Fraction((self.memory.right_x(p) - b).0),
                                ),
                        ) + a;
                        self.memory.set_right_x(p, t1);
                        p = self.memory.link(p);
                        let t2 = Scaled(
                            self
                                .arith
                                .take_fraction(
                                    alpha.0,
                                    Fraction((self.memory.left_x(p) - b).0),
                                ),
                        ) + a;
                        self.memory.set_left_x(p, t2);
                        if p
                            == Pointer(
                                self
                                    .octants
                                    .node_to_round[(self.octants.cur_rounding_ptr + 1) as usize]
                                    as i32,
                            )
                        {
                            break;
                        }
                    };
                }
                if self.octants.cur_rounding_ptr == 0 {
                    break;
                }
            };
        }
        p = self.octants.cur_spec;
        self.octants.cur_rounding_ptr = 0;
        loop {
            q = self.memory.link(p);
            if (self.memory.right_type(p) > NEGATE_Y)
                != (self.memory.right_type(q) > NEGATE_Y)
            {
                if self.memory.right_type(q) <= NEGATE_Y {
                    b = self.memory.y_coord(q);
                } else {
                    b = -self.memory.y_coord(q);
                };
                if (self.memory.y_coord(q) - self.memory.right_y(q)).abs() < 655
                    || (self.memory.y_coord(q) + self.memory.left_y(q)).abs() < 655
                {
                    if self.octants.cur_pen == 3 {
                        pen_edge = Scaled(0);
                    } else if self.octants.cur_path_type == DOUBLE_PATH_CODE {
                        pen_edge = self
                            .octants
                            .compromise(
                                self.memory.north_edge(self.octants.cur_pen),
                                self.memory.south_edge(self.octants.cur_pen),
                            );
                    } else if self.memory.right_type(q) <= NEGATE_Y {
                        pen_edge = self.memory.south_edge(self.octants.cur_pen);
                    } else {
                        pen_edge = self.memory.north_edge(self.octants.cur_pen);
                    };
                    a = self.octants.good_val(b, pen_edge);
                } else {
                    a = b;
                };
                if (a).abs() > self.octants.max_allowed {
                    if a > 0 {
                        a = self.octants.max_allowed;
                    } else {
                        a = -self.octants.max_allowed;
                    };
                }
                self.before_and_after(b, a, q);
            }
            p = q;
            if p == self.octants.cur_spec {
                break;
            }
        };
        if self.octants.cur_rounding_ptr > 0 {
            self.octants.make_safe();
            loop {
                self.octants.cur_rounding_ptr -= 1;
                if self.octants.after[self.octants.cur_rounding_ptr as usize]
                    != self.octants.before[self.octants.cur_rounding_ptr as usize]
                    || self.octants.after[(self.octants.cur_rounding_ptr + 1) as usize]
                        != self
                            .octants
                            .before[(self.octants.cur_rounding_ptr + 1) as usize]
                {
                    p = Pointer(
                        self
                            .octants
                            .node_to_round[self.octants.cur_rounding_ptr as usize] as i32,
                    );
                    if self.memory.right_type(p) <= NEGATE_Y {
                        b = self.octants.before[self.octants.cur_rounding_ptr as usize];
                        a = self.octants.after[self.octants.cur_rounding_ptr as usize];
                    } else {
                        b = -self.octants.before[self.octants.cur_rounding_ptr as usize];
                        a = -self.octants.after[self.octants.cur_rounding_ptr as usize];
                    };
                    if self.octants.before[self.octants.cur_rounding_ptr as usize]
                        == self
                            .octants
                            .before[(self.octants.cur_rounding_ptr + 1) as usize]
                    {
                        alpha = Fraction(268435456);
                    } else {
                        alpha = self
                            .arith
                            .make_fraction(
                                (self
                                    .octants
                                    .after[(self.octants.cur_rounding_ptr + 1) as usize]
                                    - self
                                        .octants
                                        .after[self.octants.cur_rounding_ptr as usize])
                                    .0,
                                (self
                                    .octants
                                    .before[(self.octants.cur_rounding_ptr + 1) as usize]
                                    - self
                                        .octants
                                        .before[self.octants.cur_rounding_ptr as usize])
                                    .0,
                            );
                    };
                    loop {
                        let t3 = Scaled(
                            self
                                .arith
                                .take_fraction(
                                    alpha.0,
                                    Fraction((self.memory.y_coord(p) - b).0),
                                ),
                        ) + a;
                        self.memory.set_y_coord(p, t3);
                        let t4 = Scaled(
                            self
                                .arith
                                .take_fraction(
                                    alpha.0,
                                    Fraction((self.memory.right_y(p) - b).0),
                                ),
                        ) + a;
                        self.memory.set_right_y(p, t4);
                        p = self.memory.link(p);
                        let t5 = Scaled(
                            self
                                .arith
                                .take_fraction(
                                    alpha.0,
                                    Fraction((self.memory.left_y(p) - b).0),
                                ),
                        ) + a;
                        self.memory.set_left_y(p, t5);
                        if p
                            == Pointer(
                                self
                                    .octants
                                    .node_to_round[(self.octants.cur_rounding_ptr + 1) as usize]
                                    as i32,
                            )
                        {
                            break;
                        }
                    };
                }
                if self.octants.cur_rounding_ptr == 0 {
                    break;
                }
            };
        }
    }

    /// Rounding at diagonal tangents takes place after the subdivision into
    /// octants is complete, hence after the coordinates have been skewed.
    /// The details are somewhat tricky, because we want to round to points
    /// whose skewed coordinates are halfway between integer multiples of
    /// the granularity. Furthermore, both coordinates change when they are
    /// rounded; this means we need a generalization of the [`make_safe`] routine,
    /// ensuring safety in both `x` and `y`.
    ///
    /// In spite of these extra complications, we can take comfort in the fact
    /// that the basic structure of the routine is the same as before.
    ///
    /// §440
    ///
    /// [`make_safe`]: crate::paths::octants::Octants::make_safe
    pub fn diag_round(&mut self) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut pp: Pointer = Pointer(0);
        let mut b: Scaled = Scaled(0);
        let mut a: Scaled = Scaled(0);
        let mut bb: Scaled = Scaled(0);
        let mut aa: Scaled = Scaled(0);
        let mut d: Scaled = Scaled(0);
        let mut c: Scaled = Scaled(0);
        let mut dd: Scaled = Scaled(0);
        let mut cc: Scaled = Scaled(0);
        let mut pen_edge: Scaled = Scaled(0);
        let mut alpha: Fraction = Fraction(0);
        let mut beta: Fraction = Fraction(0);
        let mut next_a: Scaled = Scaled(0);
        let mut all_safe: bool = false;
        let mut k: i32 = 0;
        let mut first_x: Scaled = Scaled(0);
        let mut first_y: Scaled = Scaled(0);
        p = self.octants.cur_spec;
        self.octants.cur_rounding_ptr = 0;
        loop {
            q = self.memory.link(p);
            if self.memory.right_type(p) != self.memory.right_type(q) {
                if self.memory.right_type(q) > SWITCH_X_AND_Y {
                    b = -self.memory.x_coord(q);
                } else {
                    b = self.memory.x_coord(q);
                };
                if (self.memory.right_type(q).0 - self.memory.right_type(p).0).abs()
                    == SWITCH_X_AND_Y.0
                {
                    if (self.memory.x_coord(q) - self.memory.right_x(q)).abs() < 655
                        || (self.memory.x_coord(q) + self.memory.left_x(q)).abs() < 655
                    {
                        if self.octants.cur_pen == 3 {
                            pen_edge = Scaled(0);
                        } else if self.octants.cur_path_type == DOUBLE_PATH_CODE {
                            match self.memory.right_type(q) {
                                RightType(FIRST_OCTANT) | RightType(SECOND_OCTANT) => {
                                    pen_edge = self
                                        .octants
                                        .compromise(
                                            self.diag_offset(FIRST_OCTANT),
                                            -self.diag_offset(FIFTH_OCTANT),
                                        );
                                }
                                RightType(FIFTH_OCTANT) | RightType(SIXTH_OCTANT) => {
                                    pen_edge = -self
                                        .octants
                                        .compromise(
                                            self.diag_offset(FIRST_OCTANT),
                                            -self.diag_offset(FIFTH_OCTANT),
                                        );
                                }
                                RightType(THIRD_OCTANT) | RightType(FOURTH_OCTANT) => {
                                    pen_edge = self
                                        .octants
                                        .compromise(
                                            self.diag_offset(FOURTH_OCTANT),
                                            -self.diag_offset(EIGHTH_OCTANT),
                                        );
                                }
                                RightType(SEVENTH_OCTANT) | RightType(EIGHTH_OCTANT) => {
                                    pen_edge = -self
                                        .octants
                                        .compromise(
                                            self.diag_offset(FOURTH_OCTANT),
                                            -self.diag_offset(EIGHTH_OCTANT),
                                        );
                                }
                                _ => {}
                            };
                        } else if self.memory.right_type(q) <= SWITCH_X_AND_Y {
                            pen_edge = self.diag_offset(self.memory.right_type(q).0);
                        } else {
                            pen_edge = -self.diag_offset(self.memory.right_type(q).0);
                        };
                        if odd(self.memory.right_type(q).0) {
                            a = self
                                .octants
                                .good_val(b, pen_edge + self.octants.cur_gran / 2);
                        } else {
                            a = self
                                .octants
                                .good_val(b - 1, pen_edge + self.octants.cur_gran / 2);
                        };
                    } else {
                        a = b;
                    };
                } else {
                    a = b;
                };
                self.before_and_after(b, a, q);
            }
            p = q;
            if p == self.octants.cur_spec {
                break;
            }
        };
        if self.octants.cur_rounding_ptr > 0 {
            p = Pointer(self.octants.node_to_round[0] as i32);
            first_x = self.memory.x_coord(p);
            first_y = self.memory.y_coord(p);
            self.octants.before[self.octants.cur_rounding_ptr as usize] = self
                .octants
                .before[0];
            self.octants.node_to_round[self.octants.cur_rounding_ptr as usize] = Pointer(
                    self.octants.node_to_round[0] as i32,
                )
                .0 as u16;
            loop {
                self.octants.after[self.octants.cur_rounding_ptr as usize] = self
                    .octants
                    .after[0];
                all_safe = true;
                next_a = self.octants.after[0];
                for i0 in 0..=self.octants.cur_rounding_ptr - 1 {
                    k = i0;
                    a = next_a;
                    b = self.octants.before[k as usize];
                    next_a = self.octants.after[(k + 1) as usize];
                    aa = next_a;
                    bb = self.octants.before[(k + 1) as usize];
                    if a != b || aa != bb {
                        p = Pointer(self.octants.node_to_round[k as usize] as i32);
                        pp = Pointer(
                            self.octants.node_to_round[(k + 1) as usize] as i32,
                        );
                        if aa == bb {
                            if pp == Pointer(self.octants.node_to_round[0] as i32) {
                                self.octants
                                    .unskew(first_x, first_y, self.memory.right_type(pp).0);
                            } else {
                                self.octants
                                    .unskew(
                                        self.memory.x_coord(pp),
                                        self.memory.y_coord(pp),
                                        self.memory.right_type(pp).0,
                                    );
                            };
                            self.octants
                                .skew(
                                    self.octants.cur_x,
                                    self.octants.cur_y,
                                    self.memory.right_type(p).0,
                                );
                            bb = self.octants.cur_x;
                            aa = bb;
                            dd = self.octants.cur_y;
                            cc = dd;
                            if self.memory.right_type(p) > SWITCH_X_AND_Y {
                                b = -b;
                                a = -a;
                            }
                        } else {
                            if self.memory.right_type(p) > SWITCH_X_AND_Y {
                                bb = -bb;
                                aa = -aa;
                                b = -b;
                                a = -a;
                            }
                            if pp == Pointer(self.octants.node_to_round[0] as i32) {
                                dd = first_y - bb;
                            } else {
                                dd = self.memory.y_coord(pp) - bb;
                            };
                            if odd((aa - bb).0) {
                                if self.memory.right_type(p) > SWITCH_X_AND_Y {
                                    cc = dd - (aa - bb + 1) / 2;
                                } else {
                                    cc = dd - (aa - bb - 1) / 2;
                                };
                            } else {
                                cc = dd - (aa - bb) / 2;
                            };
                        };
                        d = self.memory.y_coord(p);
                        if odd((a - b).0) {
                            if self.memory.right_type(p) > SWITCH_X_AND_Y {
                                c = d - (a - b - 1) / 2;
                            } else {
                                c = d - (a - b + 1) / 2;
                            };
                        } else {
                            c = d - (a - b) / 2;
                        };
                        if aa < a || cc < c || aa - a > 2 * (bb - b)
                            || cc - c > 2 * (dd - d)
                        {
                            all_safe = false;
                            self.octants.after[k as usize] = self
                                .octants
                                .before[k as usize];
                            if k == self.octants.cur_rounding_ptr - 1 {
                                self.octants.after[0] = self.octants.before[0];
                            } else {
                                self.octants.after[(k + 1) as usize] = self
                                    .octants
                                    .before[(k + 1) as usize];
                            };
                        }
                    }
                }
                if all_safe {
                    break;
                }
            };
            for i1 in 0..=self.octants.cur_rounding_ptr - 1 {
                k = i1;
                a = self.octants.after[k as usize];
                b = self.octants.before[k as usize];
                aa = self.octants.after[(k + 1) as usize];
                bb = self.octants.before[(k + 1) as usize];
                if a != b || aa != bb {
                    p = Pointer(self.octants.node_to_round[k as usize] as i32);
                    pp = Pointer(self.octants.node_to_round[(k + 1) as usize] as i32);
                    if aa == bb {
                        if pp == Pointer(self.octants.node_to_round[0] as i32) {
                            self.octants
                                .unskew(first_x, first_y, self.memory.right_type(pp).0);
                        } else {
                            self.octants
                                .unskew(
                                    self.memory.x_coord(pp),
                                    self.memory.y_coord(pp),
                                    self.memory.right_type(pp).0,
                                );
                        };
                        self.octants
                            .skew(
                                self.octants.cur_x,
                                self.octants.cur_y,
                                self.memory.right_type(p).0,
                            );
                        bb = self.octants.cur_x;
                        aa = bb;
                        dd = self.octants.cur_y;
                        cc = dd;
                        if self.memory.right_type(p) > SWITCH_X_AND_Y {
                            b = -b;
                            a = -a;
                        }
                    } else {
                        if self.memory.right_type(p) > SWITCH_X_AND_Y {
                            bb = -bb;
                            aa = -aa;
                            b = -b;
                            a = -a;
                        }
                        if pp == Pointer(self.octants.node_to_round[0] as i32) {
                            dd = first_y - bb;
                        } else {
                            dd = self.memory.y_coord(pp) - bb;
                        };
                        if odd((aa - bb).0) {
                            if self.memory.right_type(p) > SWITCH_X_AND_Y {
                                cc = dd - (aa - bb + 1) / 2;
                            } else {
                                cc = dd - (aa - bb - 1) / 2;
                            };
                        } else {
                            cc = dd - (aa - bb) / 2;
                        };
                    };
                    d = self.memory.y_coord(p);
                    if odd((a - b).0) {
                        if self.memory.right_type(p) > SWITCH_X_AND_Y {
                            c = d - (a - b - 1) / 2;
                        } else {
                            c = d - (a - b + 1) / 2;
                        };
                    } else {
                        c = d - (a - b) / 2;
                    };
                    if b == bb {
                        alpha = Fraction(268435456);
                    } else {
                        alpha = self.arith.make_fraction((aa - a).0, (bb - b).0);
                    };
                    if d == dd {
                        beta = Fraction(268435456);
                    } else {
                        beta = self.arith.make_fraction((cc - c).0, (dd - d).0);
                    };
                    loop {
                        let t2 = Scaled(
                            self
                                .arith
                                .take_fraction(
                                    alpha.0,
                                    Fraction((self.memory.x_coord(p) - b).0),
                                ),
                        ) + a;
                        self.memory.set_x_coord(p, t2);
                        let t3 = Scaled(
                            self
                                .arith
                                .take_fraction(
                                    beta.0,
                                    Fraction((self.memory.y_coord(p) - d).0),
                                ),
                        ) + c;
                        self.memory.set_y_coord(p, t3);
                        let t4 = Scaled(
                            self
                                .arith
                                .take_fraction(
                                    alpha.0,
                                    Fraction((self.memory.right_x(p) - b).0),
                                ),
                        ) + a;
                        self.memory.set_right_x(p, t4);
                        let t5 = Scaled(
                            self
                                .arith
                                .take_fraction(
                                    beta.0,
                                    Fraction((self.memory.right_y(p) - d).0),
                                ),
                        ) + c;
                        self.memory.set_right_y(p, t5);
                        p = self.memory.link(p);
                        let t6 = Scaled(
                            self
                                .arith
                                .take_fraction(
                                    alpha.0,
                                    Fraction((self.memory.left_x(p) - b).0),
                                ),
                        ) + a;
                        self.memory.set_left_x(p, t6);
                        let t7 = Scaled(
                            self
                                .arith
                                .take_fraction(
                                    beta.0,
                                    Fraction((self.memory.left_y(p) - d).0),
                                ),
                        ) + c;
                        self.memory.set_left_y(p, t7);
                        if p == pp {
                            break;
                        }
                    };
                }
            }
        }
    }

    /// The `new_boundary` subroutine comes in handy at this point. It inserts
    /// a new boundary node just after a given node `p`, using a given octant code
    /// to transform the new node’s coordinates. The “transition” fields are
    /// not computed here.
    ///
    /// §451
    pub fn new_boundary(&mut self, mut p: Pointer, mut octant: i32) {
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        q = self.memory.link(p);
        r = self.get_node(KNOT_NODE_SIZE);
        self.memory.set_link(r, q);
        self.memory.set_link(p, r);
        self.memory.set_left_type(r, self.memory.left_type(q));
        self.memory.set_left_x(r, self.memory.left_x(q));
        self.memory.set_left_y(r, self.memory.left_y(q));
        self.memory.set_right_type(r, ENDPOINT);
        self.memory.set_left_type(q, ENDPOINT);
        self.memory.set_right_x(r, Scaled(octant));
        self.memory.set_left_x(q, Scaled(self.memory.right_type(q).0));
        self.octants
            .unskew(
                self.memory.x_coord(q),
                self.memory.y_coord(q),
                self.memory.right_type(q).0,
            );
        self.octants.skew(self.octants.cur_x, self.octants.cur_y, octant);
        self.memory.set_x_coord(r, self.octants.cur_x);
        self.memory.set_y_coord(r, self.octants.cur_y);
    }

    /// Converts a path to a cycle spec.
    ///
    /// The `make_spec` routine is what subdivides paths into octants:
    /// Given a pointer [`cur_spec`] to a cyclic path, `make_spec` mungs the path data
    /// and returns a pointer to the corresponding cyclic spec.
    /// All “dead” cubics (i.e., cubics that don’t move at all from
    /// their starting points) will have been removed from the result.
    ///
    /// The idea of `make_spec` is fairly simple: Each cubic is first
    /// subdivided, if necessary, into pieces belonging to single octants;
    /// then the octant boundaries are inserted. But some of the details of
    /// this transformation are not quite obvious.
    ///
    /// If `autorounding>0`, the path will be adjusted so that critical tangent
    /// directions occur at “good” points with respect to the pen called [`cur_pen`].
    ///
    /// The resulting spec will have all `x` and `y` coordinates at most
    /// `2^28-half_unit-1-safety_margin` in absolute value.  The pointer
    /// that is returned will start some octant, as required by [`print_spec`].
    ///
    /// §402
    ///
    /// [`cur_pen`]: field@crate::paths::octants::Octants::cur_pen
    /// [`cur_spec`]: field@crate::paths::octants::Octants::cur_spec
    /// [`print_spec`]: crate::Mf::print_spec
    pub fn make_spec(
        &mut self,
        mut h: Pointer,
        mut safety_margin: Scaled,
        mut tracing: i32,
    ) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut k: i32 = 0;
        let mut chopped: i32 = 0;
        let mut o1: i32 = 0;
        let mut o2: i32 = 0;
        let mut clockwise: bool = false;
        let mut dx1: i32 = 0;
        let mut dy1: i32 = 0;
        let mut dx2: i32 = 0;
        let mut dy2: i32 = 0;
        let mut dmax: i32 = 0;
        let mut del: i32 = 0;
        self.octants.cur_spec = h;
        if tracing > 0 {
            self.print_path(self.octants.cur_spec, 559, true);
        }
        self.octants.max_allowed = 268402687 - safety_margin;
        p = self.octants.cur_spec;
        k = 1;
        chopped = 0;
        dmax = (self.octants.max_allowed / 2).0;
        loop {
            if (self.memory.left_x(p)).abs().0 >= dmax {
                if (self.memory.left_x(p)).abs() > self.octants.max_allowed {
                    chopped = 1;
                    if self.memory.left_x(p) > 0 {
                        self.memory.set_left_x(p, self.octants.max_allowed);
                    } else {
                        self.memory.set_left_x(p, -self.octants.max_allowed);
                    };
                } else if chopped == 0 {
                    chopped = -1;
                }
            }
            if (self.memory.left_y(p)).abs().0 >= dmax {
                if (self.memory.left_y(p)).abs() > self.octants.max_allowed {
                    chopped = 1;
                    if self.memory.left_y(p) > 0 {
                        self.memory.set_left_y(p, self.octants.max_allowed);
                    } else {
                        self.memory.set_left_y(p, -self.octants.max_allowed);
                    };
                } else if chopped == 0 {
                    chopped = -1;
                }
            }
            if (self.memory.x_coord(p)).abs().0 >= dmax {
                if (self.memory.x_coord(p)).abs() > self.octants.max_allowed {
                    chopped = 1;
                    if self.memory.x_coord(p) > 0 {
                        self.memory.set_x_coord(p, self.octants.max_allowed);
                    } else {
                        self.memory.set_x_coord(p, -self.octants.max_allowed);
                    };
                } else if chopped == 0 {
                    chopped = -1;
                }
            }
            if (self.memory.y_coord(p)).abs().0 >= dmax {
                if (self.memory.y_coord(p)).abs() > self.octants.max_allowed {
                    chopped = 1;
                    if self.memory.y_coord(p) > 0 {
                        self.memory.set_y_coord(p, self.octants.max_allowed);
                    } else {
                        self.memory.set_y_coord(p, -self.octants.max_allowed);
                    };
                } else if chopped == 0 {
                    chopped = -1;
                }
            }
            if (self.memory.right_x(p)).abs().0 >= dmax {
                if (self.memory.right_x(p)).abs() > self.octants.max_allowed {
                    chopped = 1;
                    if self.memory.right_x(p) > 0 {
                        self.memory.set_right_x(p, self.octants.max_allowed);
                    } else {
                        self.memory.set_right_x(p, -self.octants.max_allowed);
                    };
                } else if chopped == 0 {
                    chopped = -1;
                }
            }
            if (self.memory.right_y(p)).abs().0 >= dmax {
                if (self.memory.right_y(p)).abs() > self.octants.max_allowed {
                    chopped = 1;
                    if self.memory.right_y(p) > 0 {
                        self.memory.set_right_y(p, self.octants.max_allowed);
                    } else {
                        self.memory.set_right_y(p, -self.octants.max_allowed);
                    };
                } else if chopped == 0 {
                    chopped = -1;
                }
            }
            p = self.memory.link(p);
            self.memory.set_left_type(p, RightType(k));
            if k < MAX_QUARTERWORD {
                k += 1;
            } else {
                k = 1;
            };
            if p == self.octants.cur_spec {
                break;
            }
        };
        if chopped > 0 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(563);
            self.errors.help_ptr = 4;
            self.errors.help_line[3] = 564;
            self.errors.help_line[2] = 565;
            self.errors.help_line[1] = 566;
            self.errors.help_line[0] = 567;
            self.put_get_error();
        }
        self.quadrant_subdivide();
        if self.internals.internal[35] > 0 && chopped == 0 {
            self.xy_round();
        }
        self.octant_subdivide();
        if self.internals.internal[35] > 65536 && chopped == 0 {
            self.diag_round();
        }
        p = self.octants.cur_spec;
        loop {
            'l22_loop: loop {
                q = self.memory.link(p);
                if p != q {
                    if self.memory.x_coord(p) == self.memory.right_x(p) {
                        if self.memory.y_coord(p) == self.memory.right_y(p) {
                            if self.memory.x_coord(p) == self.memory.left_x(q) {
                                if self.memory.y_coord(p) == self.memory.left_y(q) {
                                    self.octants
                                        .unskew(
                                            self.memory.x_coord(q),
                                            self.memory.y_coord(q),
                                            self.memory.right_type(q).0,
                                        );
                                    self.octants
                                        .skew(
                                            self.octants.cur_x,
                                            self.octants.cur_y,
                                            self.memory.right_type(p).0,
                                        );
                                    if self.memory.x_coord(p) == self.octants.cur_x {
                                        if self.memory.y_coord(p) == self.octants.cur_y {
                                            self.memory.remove_cubic(p);
                                            if q != self.octants.cur_spec {
                                                continue 'l22_loop;
                                            }
                                            self.octants.cur_spec = p;
                                            q = p;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                p = q;
                break 'l22_loop;
            };
            if p == self.octants.cur_spec {
                break;
            }
        };
        self.octants.turning_number = 0;
        p = self.octants.cur_spec;
        q = self.memory.link(p);
        loop {
            r = self.memory.link(q);
            if self.memory.right_type(p) != self.memory.right_type(q) || q == r {
                'l30: {
                    self.new_boundary(p, self.memory.right_type(p).0);
                    s = self.memory.link(p);
                    o1 = self
                        .octants
                        .octant_number[(self.memory.right_type(p).0 - 1) as usize]
                        as i32;
                    o2 = self
                        .octants
                        .octant_number[(self.memory.right_type(q).0 - 1) as usize]
                        as i32;
                    match o2 - o1 {
                        1 | -7 | 7 | -1 => {
                            break 'l30;
                        }
                        2 | -6 => {
                            clockwise = false;
                        }
                        3 | -5 | 4 | -4 | 5 | -3 => {
                            dx1 = (self.memory.x_coord(s) - self.memory.left_x(s)).0;
                            dy1 = (self.memory.y_coord(s) - self.memory.left_y(s)).0;
                            if dx1 == 0 {
                                if dy1 == 0 {
                                    dx1 = (self.memory.x_coord(s) - self.memory.right_x(p)).0;
                                    dy1 = (self.memory.y_coord(s) - self.memory.right_y(p)).0;
                                    if dx1 == 0 {
                                        if dy1 == 0 {
                                            dx1 = (self.memory.x_coord(s) - self.memory.x_coord(p)).0;
                                            dy1 = (self.memory.y_coord(s) - self.memory.y_coord(p)).0;
                                        }
                                    }
                                }
                            }
                            dmax = (dx1).abs();
                            if (dy1).abs() > dmax {
                                dmax = (dy1).abs();
                            }
                            while dmax < 268435456 {
                                dmax += dmax;
                                dx1 += dx1;
                                dy1 += dy1;
                            }
                            dx2 = (self.memory.right_x(q) - self.memory.x_coord(q)).0;
                            dy2 = (self.memory.right_y(q) - self.memory.y_coord(q)).0;
                            if dx2 == 0 {
                                if dy2 == 0 {
                                    dx2 = (self.memory.left_x(r) - self.memory.x_coord(q)).0;
                                    dy2 = (self.memory.left_y(r) - self.memory.y_coord(q)).0;
                                    if dx2 == 0 {
                                        if dy2 == 0 {
                                            if self.memory.right_type(r) == ENDPOINT {
                                                self.octants.cur_x = self.memory.x_coord(r);
                                                self.octants.cur_y = self.memory.y_coord(r);
                                            } else {
                                                self.octants
                                                    .unskew(
                                                        self.memory.x_coord(r),
                                                        self.memory.y_coord(r),
                                                        self.memory.right_type(r).0,
                                                    );
                                                self.octants
                                                    .skew(
                                                        self.octants.cur_x,
                                                        self.octants.cur_y,
                                                        self.memory.right_type(q).0,
                                                    );
                                            };
                                            dx2 = (self.octants.cur_x - self.memory.x_coord(q)).0;
                                            dy2 = (self.octants.cur_y - self.memory.y_coord(q)).0;
                                        }
                                    }
                                }
                            }
                            dmax = (dx2).abs();
                            if (dy2).abs() > dmax {
                                dmax = (dy2).abs();
                            }
                            while dmax < 268435456 {
                                dmax += dmax;
                                dx2 += dx2;
                                dy2 += dy2;
                            }
                            self.octants
                                .unskew(
                                    Scaled(dx1),
                                    Scaled(dy1),
                                    self.memory.right_type(p).0,
                                );
                            del = self
                                .arith
                                .pyth_add(self.octants.cur_x.0, self.octants.cur_y.0);
                            dx1 = self.arith.make_fraction(self.octants.cur_x.0, del).0;
                            dy1 = self.arith.make_fraction(self.octants.cur_y.0, del).0;
                            self.octants
                                .unskew(
                                    Scaled(dx2),
                                    Scaled(dy2),
                                    self.memory.right_type(q).0,
                                );
                            del = self
                                .arith
                                .pyth_add(self.octants.cur_x.0, self.octants.cur_y.0);
                            dx2 = self.arith.make_fraction(self.octants.cur_x.0, del).0;
                            dy2 = self.arith.make_fraction(self.octants.cur_y.0, del).0;
                            del = self.arith.take_fraction(dx1, Fraction(dy2))
                                - self.arith.take_fraction(dx2, Fraction(dy1));
                            if del > 4684844 {
                                clockwise = false;
                            } else if del < -4684844 {
                                clockwise = true;
                            } else {
                                clockwise = self.octants.rev_turns;
                            };
                        }
                        6 | -2 => {
                            clockwise = true;
                        }
                        0 => {
                            clockwise = self.octants.rev_turns;
                        }
                        _ => {}
                    };
                    loop {
                        if clockwise {
                            if o1 == 1 {
                                o1 = 8;
                            } else {
                                o1 -= 1;
                            };
                        } else if o1 == 8 {
                            o1 = 1;
                        } else {
                            o1 += 1;
                        };
                        if o1 == o2 {
                            break 'l30;
                        }
                        self.new_boundary(
                            s,
                            self.octants.octant_code[(o1 - 1) as usize] as i32,
                        );
                        s = self.memory.link(s);
                        self.memory.set_left_x(s, self.memory.right_x(s));
                    };
                };
                if q == r {
                    q = self.memory.link(q);
                    r = q;
                    p = s;
                    self.memory.set_link(s, q);
                    self.memory.set_left_x(q, self.memory.right_x(q));
                    self.memory.set_left_type(q, ENDPOINT);
                    self.memory.free_node(self.octants.cur_spec, KNOT_NODE_SIZE);
                    self.octants.cur_spec = q;
                }
                p = self.memory.link(p);
                loop {
                    s = self.memory.link(p);
                    o1 = self
                        .octants
                        .octant_number[(self.memory.right_x(p).0 - 1) as usize] as i32;
                    o2 = self
                        .octants
                        .octant_number[(self.memory.left_x(s).0 - 1) as usize] as i32;
                    if (o1 - o2).abs() == 1 {
                        if o2 < o1 {
                            o2 = o1;
                        }
                        if odd(o2) {
                            self.memory.set_right_y(p, AXIS);
                        } else {
                            self.memory.set_right_y(p, DIAGONAL);
                        };
                    } else {
                        if o1 == 8 {
                            self.octants.turning_number += 1;
                        } else {
                            self.octants.turning_number -= 1;
                        };
                        self.memory.set_right_y(p, AXIS);
                    };
                    self.memory.set_left_y(s, self.memory.right_y(p));
                    p = s;
                    if p == q {
                        break;
                    }
                };
            }
            p = q;
            q = r;
            if p == self.octants.cur_spec {
                break;
            }
        };
        while self.memory.left_type(self.octants.cur_spec) != ENDPOINT {
            self.octants.cur_spec = self.memory.link(self.octants.cur_spec);
        }
        if tracing > 0 {
            if self.internals.internal[35] <= 0 || chopped != 0 {
                self.print_spec(560);
            } else if self.internals.internal[35] > 65536 {
                self.print_spec(561);
            } else {
                self.print_spec(562);
            };
        }
        ret = self.octants.cur_spec;
        ret
    }
}
