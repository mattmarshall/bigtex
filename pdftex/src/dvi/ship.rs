//! Shipping pages out.
//!
//! Methods of [`Tex`]:
//!
//! - [`movement`](crate::Tex::movement): Here is a subroutine that produces a `DVI` command for some specified downward or rightward motion.
//! - [`hlist_out`](crate::Tex::hlist_out): Output an `hlist_node` box.
//! - [`vlist_out`](crate::Tex::vlist_out): Output a `vlist_node` box.
//! - [`dvi_ship_out`](crate::Tex::dvi_ship_out): Output the box `p`.
//!
//! # Shipping pages out
//!
//! Part 32 of the book, §625 to §677.
//!
//! ## §625
//!
//! After considering TeX’s eyes and stomach, we come now to the bowels.
//!
//! The [`ship_out`] procedure is given a pointer to a box; its mission is
//! to describe that box in `DVI` form, outputting a “page” to [`dvi_file`].
//! The `DVI` coordinates `(h,v)=(0,0)` should correspond to the upper left
//! corner of the box being shipped.
//!
//! Since boxes can be inside of boxes inside of boxes, the main work of
//! [`ship_out`] is done by two mutually recursive routines, [`hlist_out`]
//! and [`vlist_out`], which traverse the hlists and vlists inside of horizontal
//! and vertical boxes.
//!
//! As individual pages are being processed, we need to accumulate
//! information about the entire set of pages, since such statistics must be
//! reported in the postamble. The global variables [`total_pages`], [`max_v`],
//! [`max_h`], [`max_push`], and [`last_bop`] are used to record this information.
//!
//! The variable [`doing_leaders`] is `true` while leaders are being output.
//! The variable [`dead_cycles`] contains the number of times an output routine
//! has been initiated since the last [`ship_out`].
//!
//! A few additional global variables are also defined here for use in
//! [`vlist_out`] and [`hlist_out`]. They could have been local variables, but
//! that would waste stack space when boxes are deeply nested, since the
//! values of these variables are not needed during recursive calls.
//!
//! ## §627
//!
//! The `DVI` bytes are output to a buffer instead of being written directly
//! to the output file. This makes it possible to reduce the overhead of
//! subroutine calls, thereby measurably speeding up the computation, since
//! output of `DVI` bytes is part of TeX’s inner loop. And it has another
//! advantage as well, since we can change instructions in the buffer in order to
//! make the output more compact. For example, a ‘`down2`’ command can be
//! changed to a ‘`y2`’, thereby making a subsequent ‘`y0`’ command possible,
//! saving two bytes.
//!
//! The output buffer is divided into two parts of equal size; the bytes found
//! in `dvi_buf[0..half_buf-1]` constitute the first half, and those in
//! `dvi_buf[half_buf..dvi_buf_size-1]` constitute the second. The global
//! variable [`dvi_ptr`] points to the position that will receive the next
//! output byte. When [`dvi_ptr`] reaches [`dvi_limit`], which is always equal
//! to one of the two values [`half_buf`] or [`dvi_buf_size`], the half buffer that
//! is about to be invaded next is sent to the output and [`dvi_limit`] is
//! changed to its other value. Thus, there is always at least a half buffer’s
//! worth of information present, except at the very beginning of the job.
//!
//! Bytes of the `DVI` file are numbered sequentially starting with 0;
//! the next byte to be generated will be number `dvi_offset+dvi_ptr`.
//! A byte is present in the buffer only if its number is `>=dvi_gone`.
//!
//! ## §628
//!
//! Some systems may find it more efficient to make [`dvi_buf`] a `packed`
//! array, since output of four bytes at once may be facilitated.
//!
//! ## §629
//!
//! Initially the buffer is all in one piece; we will output half of it only
//! after it first fills up.
//!
//! ## §632
//!
//! Here is how we clean out the buffer when TeX is all through; [`dvi_ptr`]
//! will be a multiple of 4.
//!
//! ## §637
//!
//! Versions of TeX intended for small computers might well choose to omit
//! the ideas in the next few parts of this program, since it is not really
//! necessary to optimize the `DVI` code by making use of the `w0`, `x0`,
//! `y0`, and `z0` commands. Furthermore, the algorithm that we are about to
//! describe does not pretend to give an optimum reduction in the length
//! of the `DVI` code; after all, speed is more important than compactness.
//! But the method is surprisingly effective, and it takes comparatively little
//! time.
//!
//! We can best understand the basic idea by first considering a simpler problem
//! that has the same essential characteristics. Given a sequence of digits,
//! say `3 1 4 1 5 9 2 6 5 3 5 8 9`, we want to assign subscripts
//! `d`, `y`, or `z` to each digit so as to maximize the number of “`y`-hits”
//! and “`z`-hits”; a `y`-hit is an instance of two appearances of the same
//! digit with the subscript `y`, where no `y`’s intervene between the two
//! appearances, and a `z`-hit is defined similarly. For example, the sequence
//! above could be decorated with subscripts as follows:
//!
//! ~~~text
//! 3_z 1_y 4_d 1_y 5_y 9_d 2_d 6_d 5_y 3_z 5_y 8_d 9_d.
//! ~~~
//!
//! There are three `y`-hits (`1_y…1_y` and `5_y…5_y…5_y`) and
//! one `z`-hit (`3_z…3_z`); there are no `d`-hits, since the two appearances
//! of `9_d` have `d`’s between them, but we don’t count `d`-hits so it doesn’t
//! matter how many there are. These subscripts are analogous to the `DVI`
//! commands called `down`, `y`, and `z`, and the digits are analogous to
//! different amounts of vertical motion; a `y`-hit or `z`-hit corresponds to
//! the opportunity to use the one-byte commands `y0` or `z0` in a `DVI` file.
//!
//! TeX’s method of assigning subscripts works like this: Append a new digit,
//! say `δ`, to the right of the sequence. Now look back through the
//! sequence until one of the following things happens: (a) You see
//! `δ_y` or `δ_z`, and this was the first time you encountered a
//! `y` or `z` subscript, respectively.  Then assign `y` or `z` to the new
//! `δ`; you have scored a hit. (b) You see `δ_d`, and no `y`
//! subscripts have been encountered so far during this search.  Then change
//! the previous `δ_d` to `δ_y` (this corresponds to changing a
//! command in the output buffer), and assign `y` to the new `δ`; it’s
//! another hit.  (c) You see `δ_d`, and a `y` subscript has been seen
//! but not a `z`.  Change the previous `δ_d` to `δ_z` and assign
//! `z` to the new `δ`. (d) You encounter both `y` and `z` subscripts
//! before encountering a suitable `δ`, or you scan all the way to the
//! front of the sequence. Assign `d` to the new `δ`; this assignment may
//! be changed later.
//!
//! The subscripts `3_z 1_y 4_d…` in the example above were, in fact,
//! produced by this procedure, as the reader can verify. (Go ahead and try it.)
//!
//! ## §638
//!
//! In order to implement such an idea, TeX maintains a stack of pointers
//! to the `down`, `y`, and `z` commands that have been generated for the
//! current page. And there is a similar stack for `right`, `w`, and `x`
//! commands. These stacks are called the down stack and right stack, and their
//! top elements are maintained in the variables [`down_ptr`] and [`right_ptr`].
//!
//! Each entry in these stacks contains four fields: The [`width`] field is
//! the amount of motion down or to the right; the [`location`] field is the
//! byte number of the `DVI` command in question (including the appropriate
//! [`dvi_offset`]); the [`link`] field points to the next item below this one
//! on the stack; and the [`info`] field encodes the options for possible change
//! in the `DVI` command.
//!
//! ## §641
//!
//! The [`info`] fields in the entries of the down stack or the right stack
//! have six possible settings: [`y_here`] or [`z_here`] mean that the `DVI`
//! command refers to `y` or `z`, respectively (or to `w` or `x`, in the
//! case of horizontal motion); `yz_OK` means that the `DVI` command is
//! `down` (or `right`) but can be changed to either `y` or `z` (or
//! to either `w` or `x`); `y_OK` means that it is `down` and can be changed
//! to `y` but not `z`; `z_OK` is similar; and [`d_fixed`] means it must stay
//! `down`.
//!
//! The four settings `yz_OK`, `y_OK`, `z_OK`, [`d_fixed`] would not need to
//! be distinguished from each other if we were simply solving the
//! digit-subscripting problem mentioned above. But in TeX’s case there is
//! a complication because of the nested structure of [`push`] and [`pop`]
//! commands. Suppose we add parentheses to the digit-subscripting problem,
//! redefining hits so that `δ_y…δ_y` is a hit if all `y`’s between
//! the `δ`’s are enclosed in properly nested parentheses, and if the
//! parenthesis level of the right-hand `δ_y` is deeper than or equal to
//! that of the left-hand one. Thus, ‘(’ and ‘)’ correspond to ‘[`push`]’
//! and ‘[`pop`]’. Now if we want to assign a subscript to the final 1 in the
//! sequence
//!
//! ~~~text
//! 2_y 7_d 1_d ( 8_z 2_y 8_z ) 1
//! ~~~
//!
//! we cannot change the previous `1_d` to `1_y`, since that would invalidate
//! the `2_y…2_y` hit. But we can change it to `1_z`, scoring a hit
//! since the intervening `8_z`’s are enclosed in parentheses.
//!
//! The program below removes movement nodes that are introduced after a [`push`],
//! before it outputs the corresponding [`pop`].
//!
//! ## §642
//!
//! When the [`movement`] procedure gets to the label `found`, the value of
//! [`info(p)`] will be either [`y_here`] or [`z_here`]. If it is, say, [`y_here`],
//! the procedure generates a `y0` command (or a `w0` command), and marks
//! all [`info`] fields between `q` and `p` so that `y` is not OK in that range.
//!
//! ## §644
//!
//! As we search through the stack, we are in one of three states,
//! [`y_seen`], [`z_seen`], or [`none_seen`], depending on whether we have
//! encountered [`y_here`] or [`z_here`] nodes. These states are encoded as
//! multiples of 6, so that they can be added to the [`info`] fields for quick
//! decision-making.
//!
//! ## §645
//!
//! We might find a valid hit in a `y` or `z` byte that is already gone
//! from the buffer. But we can’t change bytes that are gone forever; “the
//! moving finger writes, `…`.”
//!
//! ## §649
//!
//! The actual distances by which we want to move might be computed as the
//! sum of several separate movements. For example, there might be several
//! glue nodes in succession, or we might want to move right by the width of
//! some box plus some amount of glue. More importantly, the baselineskip
//! distances are computed in terms of glue together with the depth and
//! height of adjacent boxes, and we want the `DVI` file to lump these
//! three quantities together into a single motion.
//!
//! Therefore, TeX maintains two pairs of global variables: [`dvi_h`] and [`dvi_v`]
//! are the `h` and `v` coordinates corresponding to the commands actually
//! output to the `DVI` file, while [`cur_h`] and [`cur_v`] are the coordinates
//! corresponding to the current state of the output routines. Coordinate
//! changes will accumulate in [`cur_h`] and [`cur_v`] without being reflected
//! in the output, until such a change becomes necessary or desirable; we
//! can call the [`movement`] procedure whenever we want to make `dvi_h=cur_h`
//! or `dvi_v=cur_v`.
//!
//! The current font reflected in the `DVI` output is called [`dvi_f`];
//! there is no need for a ‘[`cur_f`]’ variable.
//!
//! The depth of nesting of [`hlist_out`] and [`vlist_out`] is called [`cur_s`];
//! this is essentially the depth of [`push`] commands in the `DVI` output.
//!
//! For mixed direction text (TeX--XeT) the current text direction is called
//! [`cur_dir`]. As the box being shipped out will never be used again and
//! soon be recycled, we can simply reverse any R-text (i.e., right-to-left)
//! segments of hlist nodes as well as complete hlist nodes embedded in such
//! segments. Moreover this can be done iteratively rather than recursively.
//! There are, however, two complications related to leaders that require
//! some additional bookkeeping: (1) One and the same hlist node might be
//! used more than once (but never inside both L- and R-text); and
//! (2) leader boxes inside hlists must be aligned with respect to the left
//! edge of the original hlist.
//!
//! A math node is changed into a kern node whenever the text direction
//! remains the same, it is replaced by an [`edge_node`] if the text direction
//! changes; the subtype of an an [`hlist_node`] inside R-text is changed to
//! [`reversed`] once its hlist has been reversed.
//!
//! ## §652
//!
//! When [`hlist_out`] is called, its duty is to output the box represented
//! by the [`hlist_node`] pointed to by [`temp_ptr`]. The reference point of that
//! box has coordinates `(cur_h,cur_v)`.
//!
//! Similarly, when [`vlist_out`] is called, its duty is to output the box represented
//! by the [`vlist_node`] pointed to by [`temp_ptr`]. The reference point of that
//! box has coordinates `(cur_h,cur_v)`.
//!
//! ## §654
//!
//! We ought to give special care to the efficiency of one part of [`hlist_out`],
//! since it belongs to TeX’s inner loop. When a `char_node` is encountered,
//! we save a little time by processing several nodes in succession until
//! reaching a non-`char_node`. The program uses the fact that `set_char_0=0`.
//!
//! ## §661
//!
//! The calculations related to leaders require a bit of care. First, in the
//! case of [`a_leaders`] (aligned leaders), we want to move [`cur_h`] to
//! `left_edge` plus the smallest multiple of `leader_wd` for which the result
//! is not less than the current value of [`cur_h`]; i.e., [`cur_h`] should become
//! `left_edge+leader_wd×⌈(cur_h-left_edge)/leader_wd⌉`.  The program here should work in
//! all cases even though some implementations of Pascal give nonstandard
//! results for the `div` operation when [`cur_h`] is less than `left_edge`.
//!
//! In the case of [`c_leaders`] (centered leaders), we want to increase [`cur_h`]
//! by half of the excess space not occupied by the leaders; and in the
//! case of [`x_leaders`] (expanded leaders) we increase [`cur_h`]
//! by `1/(q+1)` of this excess space, where `q` is the number of times the
//! leader box will be replicated. Slight inaccuracies in the division might
//! accumulate; half of this rounding error is placed at each end of the leaders.
//!
//! ## §662
//!
//! The ‘`synch`’ operations here are intended to decrease the number of
//! bytes needed to specify horizontal and vertical motion in the `DVI` output.
//!
//! ## §666
//!
//! The `synch_v` here allows the `DVI` output to use one-byte commands
//! for adjusting `v` in most cases, since the baselineskip distance will
//! usually be constant.
//!
//! ## §671
//!
//! When we reach this part of the program, [`cur_v`] indicates the top of a
//! leader box, not its baseline.
//!
//! ## §675
//!
//! Sometimes the user will generate a huge page because other error messages
//! are being ignored. Such pages are not output to the `dvi` file, since they
//! may confuse the printing software.
//!
//! ## §676
//!
//! At the end of the program, we must finish things off by writing the
//! postamble. If `total_pages=0`, the `DVI` file was never opened.
//! If `total_pages>=65536`, the `DVI` file will lie. And if
//! `max_push>=65536`, the user deserves whatever chaos might ensue.
//!
//! An integer variable `k` will be declared for use by this routine.
//!
//! [`a_leaders`]: crate::memory::nodes::A_LEADERS
//! [`c_leaders`]: crate::memory::nodes::C_LEADERS
//! [`cur_dir`]: field@crate::etex::Etex::cur_dir
//! [`cur_f`]: field@crate::math::typeset::MathStyle::cur_f
//! [`cur_h`]: field@crate::dvi::ship::DviWriter::cur_h
//! [`cur_s`]: field@crate::dvi::ship::DviWriter::cur_s
//! [`cur_v`]: field@crate::dvi::ship::DviWriter::cur_v
//! [`d_fixed`]: crate::dvi::ship::D_FIXED
//! [`dead_cycles`]: field@crate::dvi::ship::DviWriter::dead_cycles
//! [`doing_leaders`]: field@crate::dvi::ship::DviWriter::doing_leaders
//! [`down_ptr`]: field@crate::dvi::ship::DviWriter::down_ptr
//! [`dvi_buf`]: field@crate::dvi::ship::DviWriter::dvi_buf
//! [`dvi_buf_size`]: crate::config::DVI_BUF_SIZE
//! [`dvi_f`]: field@crate::dvi::ship::DviWriter::dvi_f
//! [`dvi_file`]: field@crate::dvi::ship::DviWriter::dvi_file
//! [`dvi_h`]: field@crate::dvi::ship::DviWriter::dvi_h
//! [`dvi_limit`]: field@crate::dvi::ship::DviWriter::dvi_limit
//! [`dvi_offset`]: field@crate::dvi::ship::DviWriter::dvi_offset
//! [`dvi_ptr`]: field@crate::dvi::ship::DviWriter::dvi_ptr
//! [`dvi_v`]: field@crate::dvi::ship::DviWriter::dvi_v
//! [`edge_node`]: crate::etex::EDGE_NODE
//! [`half_buf`]: field@crate::dvi::ship::DviWriter::half_buf
//! [`hlist_node`]: crate::memory::nodes::HLIST_NODE
//! [`hlist_out`]: crate::Tex::hlist_out
//! [`info`]: crate::memory::Memory::info
//! [`info(p)`]: crate::memory::Memory::info
//! [`last_bop`]: field@crate::dvi::ship::DviWriter::last_bop
//! [`link`]: crate::memory::Memory::link
//! [`location`]: crate::memory::Memory::location
//! [`max_h`]: field@crate::dvi::ship::DviWriter::max_h
//! [`max_push`]: field@crate::dvi::ship::DviWriter::max_push
//! [`max_v`]: field@crate::dvi::ship::DviWriter::max_v
//! [`movement`]: crate::Tex::movement
//! [`none_seen`]: crate::dvi::ship::NONE_SEEN
//! [`pop`]: crate::dvi::POP
//! [`push`]: crate::dvi::PUSH
//! [`reversed`]: crate::dvi::ship::REVERSED
//! [`right_ptr`]: field@crate::dvi::ship::DviWriter::right_ptr
//! [`ship_out`]: crate::Tex::ship_out
//! [`temp_ptr`]: field@crate::memory::Memory::temp_ptr
//! [`total_pages`]: field@crate::dvi::ship::DviWriter::total_pages
//! [`vlist_node`]: crate::memory::nodes::VLIST_NODE
//! [`vlist_out`]: crate::Tex::vlist_out
//! [`width`]: crate::memory::Memory::width
//! [`x_leaders`]: crate::memory::nodes::X_LEADERS
//! [`y_here`]: crate::dvi::ship::Y_HERE
//! [`y_seen`]: crate::dvi::ship::Y_SEEN
//! [`z_here`]: crate::dvi::ship::Z_HERE
//! [`z_seen`]: crate::dvi::ship::Z_SEEN

use crate::Tex;
use crate::config::{DVI_BUF_SIZE, FONT_BASE, MAX_PRINT_LINE};
use crate::strings::{PoolPointer, StrNumber, StringPool};
use crate::arith::Scaled;
use crate::print::{NEW_STRING, Selector};
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::{Memory, Pointer};
use crate::memory::nodes::*;
use crate::fonts::{Fonts, InternalFontNumber};
use crate::dvi::*;
use crate::etex::EDGE_NODE;
use pascal_rt::{PascalFile, boxed, index, odd, round, take, zero};

/// Subtype for an [`hlist_node`] from display math mode.
///
/// §649
///
/// [`hlist_node`]: crate::memory::nodes::HLIST_NODE
pub const DLIST: i32 = 2;

/// [`info`] corresponding to a `down` that can’t change.
///
/// §641
///
/// [`info`]: crate::memory::Memory::info
pub const D_FIXED: i32 = 6;

/// §649
pub const LEFT_TO_RIGHT: i32 = 0;

/// Number of words per entry in the down and right stacks.
///
/// §638
pub const MOVEMENT_NODE_SIZE: i32 = 3;

/// No [`y_here`] or [`z_here`] nodes have been encountered yet.
///
/// §644
///
/// [`y_here`]: crate::dvi::ship::Y_HERE
/// [`z_here`]: crate::dvi::ship::Z_HERE
pub const NONE_SEEN: i32 = 0;

/// Subtype for an [`hlist_node`] whose hlist has been reversed.
///
/// §649
///
/// [`hlist_node`]: crate::memory::nodes::HLIST_NODE
pub const REVERSED: i32 = 1;

/// §649
pub const RIGHT_TO_LEFT: i32 = 1;

/// [`info`] corresponding to an unconstrained `down` command.
///
/// §641
///
/// [`info`]: crate::memory::Memory::info
pub const YZ_OK: i32 = 3;

/// [`info`] when the movement entry points to a `y` command.
///
/// §641
///
/// [`info`]: crate::memory::Memory::info
pub const Y_HERE: i32 = 1;

/// [`info`] corresponding to a `down` that can’t become a `z`.
///
/// §641
///
/// [`info`]: crate::memory::Memory::info
pub const Y_OK: i32 = 4;

/// We have seen [`y_here`] but not [`z_here`].
///
/// §644
///
/// [`y_here`]: crate::dvi::ship::Y_HERE
/// [`z_here`]: crate::dvi::ship::Z_HERE
pub const Y_SEEN: i32 = 6;

/// [`info`] when the movement entry points to a `z` command.
///
/// §641
///
/// [`info`]: crate::memory::Memory::info
pub const Z_HERE: i32 = 2;

/// [`info`] corresponding to a `down` that can’t become a `y`.
///
/// §641
///
/// [`info`]: crate::memory::Memory::info
pub const Z_OK: i32 = 5;

/// We have seen [`z_here`] but not [`y_here`].
///
/// §644
///
/// [`y_here`]: crate::dvi::ship::Y_HERE
/// [`z_here`]: crate::dvi::ship::Z_HERE
pub const Z_SEEN: i32 = 12;

/// An index into the output buffer.
///
/// §627
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DviIndex(pub i32);

index!(DviIndex);

/// Shipping pages out.
pub struct DviWriter {
    /// The device-independent output goes here.
    ///
    /// §564
    pub dvi_file: PascalFile<u8>,
    /// The number of pages that have been shipped out.
    ///
    /// §625
    pub total_pages: i32,
    /// Maximum height-plus-depth of pages shipped so far.
    ///
    /// §625
    pub max_v: Scaled,
    /// Maximum width of pages shipped so far.
    ///
    /// §625
    pub max_h: Scaled,
    /// Deepest nesting of [`push`] commands encountered so far.
    ///
    /// §625
    ///
    /// [`push`]: crate::dvi::PUSH
    pub max_push: i32,
    /// Location of previous [`bop`] in the `DVI` output.
    ///
    /// §625
    ///
    /// [`bop`]: crate::dvi::BOP
    pub last_bop: i32,
    /// Recent outputs that didn’t ship anything out.
    ///
    /// §625
    pub dead_cycles: i32,
    /// Are we inside a leader box?
    ///
    /// §625
    pub doing_leaders: bool,
    /// Character and font in current `char_node`.
    ///
    /// §625
    pub c: i32,
    /// Character and font in current `char_node`.
    ///
    /// §625
    pub f: InternalFontNumber,
    /// Size of current rule being output.
    ///
    /// §625
    pub rule_ht: Scaled,
    /// Size of current rule being output.
    ///
    /// §625
    pub rule_dp: Scaled,
    /// Size of current rule being output.
    ///
    /// §625
    pub rule_wd: Scaled,
    /// Current glue specification.
    ///
    /// §625
    pub g: Pointer,
    /// Quantities used in calculations for leaders.
    ///
    /// §625
    pub lq: i32,
    /// Quantities used in calculations for leaders.
    ///
    /// §625
    pub lr: i32,
    /// Buffer for `DVI` output.
    ///
    /// §628
    pub dvi_buf: Box<[u8]>,
    /// Half of [`dvi_buf_size`].
    ///
    /// §628
    ///
    /// [`dvi_buf_size`]: crate::config::DVI_BUF_SIZE
    pub half_buf: DviIndex,
    /// End of the current half buffer.
    ///
    /// §628
    pub dvi_limit: DviIndex,
    /// The next available buffer address.
    ///
    /// §628
    pub dvi_ptr: DviIndex,
    /// [`dvi_buf_size`] times the number of times the output buffer has been fully emptied.
    ///
    /// §628
    ///
    /// [`dvi_buf_size`]: crate::config::DVI_BUF_SIZE
    pub dvi_offset: i32,
    /// The number of bytes already output to [`dvi_file`].
    ///
    /// §628
    ///
    /// [`dvi_file`]: field@crate::dvi::ship::DviWriter::dvi_file
    pub dvi_gone: i32,
    /// Heads of the down and right stacks.
    ///
    /// §638
    pub down_ptr: Pointer,
    /// Heads of the down and right stacks.
    ///
    /// §638
    pub right_ptr: Pointer,
    /// A `DVI` reader program thinks we are here.
    ///
    /// §649
    pub dvi_h: Scaled,
    /// A `DVI` reader program thinks we are here.
    ///
    /// §649
    pub dvi_v: Scaled,
    /// TeX thinks we are here.
    ///
    /// §649
    pub cur_h: Scaled,
    /// TeX thinks we are here.
    ///
    /// §649
    pub cur_v: Scaled,
    /// The current font.
    ///
    /// §649
    pub dvi_f: InternalFontNumber,
    /// Current depth of output box nesting, initially `-1`.
    ///
    /// §649
    pub cur_s: i32,
}

impl Default for DviWriter {
    fn default() -> Self {
        DviWriter {
            dvi_file: zero(),
            total_pages: 0,
            max_v: Scaled(0),
            max_h: Scaled(0),
            max_push: 0,
            last_bop: 0,
            dead_cycles: 0,
            doing_leaders: false,
            c: 0,
            f: InternalFontNumber(0),
            rule_ht: Scaled(0),
            rule_dp: Scaled(0),
            rule_wd: Scaled(0),
            g: Pointer(0),
            lq: 0,
            lr: 0,
            dvi_buf: boxed(16385),
            half_buf: DviIndex(0),
            dvi_limit: DviIndex(0),
            dvi_ptr: DviIndex(0),
            dvi_offset: 0,
            dvi_gone: 0,
            down_ptr: Pointer(0),
            right_ptr: Pointer(0),
            dvi_h: Scaled(0),
            dvi_v: Scaled(0),
            cur_h: Scaled(0),
            cur_v: Scaled(0),
            dvi_f: InternalFontNumber(0),
            cur_s: 0,
        }
    }
}

impl DviWriter {
    /// The actual output of `dvi_buf[a..b]` to [`dvi_file`] is performed by calling
    /// `write_dvi(a,b)`. For best results, this procedure should be optimized to
    /// run as fast as possible on each particular system, since it is part of
    /// TeX’s inner loop. It is safe to assume that `a` and `b+1` will both be
    /// multiples of 4 when `write_dvi(a,b)` is called; therefore it is possible on
    /// many machines to use efficient methods to pack four bytes per word and to
    /// output an array of words with one system call.
    ///
    /// §630
    ///
    /// [`dvi_file`]: field@crate::dvi::ship::DviWriter::dvi_file
    pub fn write_dvi(&mut self, mut a: DviIndex, mut b: DviIndex) {
        let mut k: DviIndex = DviIndex(0);
        for i0 in a.0..=b.0 {
            k = DviIndex(i0);
            self.dvi_file.write_item(self.dvi_buf[k.index()] as i32 as u8);
        }
    }

    /// Outputs half of the buffer.
    ///
    /// To put a byte in the buffer without paying the cost of invoking a procedure
    /// each time, we use the macro `dvi_out`.
    ///
    /// §631
    pub fn dvi_swap(&mut self) {
        if self.dvi_limit == DVI_BUF_SIZE {
            self.write_dvi(DviIndex(0), self.half_buf - 1);
            self.dvi_limit = self.half_buf;
            self.dvi_offset += DVI_BUF_SIZE;
            self.dvi_ptr = DviIndex(0);
        } else {
            self.write_dvi(self.half_buf, DviIndex(DVI_BUF_SIZE - 1));
            self.dvi_limit = DviIndex(DVI_BUF_SIZE);
        };
        self.dvi_gone = (self.dvi_gone + self.half_buf).0;
    }

    /// The `dvi_four` procedure outputs four bytes in two’s complement notation,
    /// without risking arithmetic overflow.
    ///
    /// §633
    pub fn dvi_four(&mut self, mut x: i32) {
        if x >= 0 {
            self.dvi_buf[self.dvi_ptr.index()] = (x / 16777216) as u8;
            self.dvi_ptr += 1;
            if self.dvi_ptr == self.dvi_limit {
                self.dvi_swap();
            }
        } else {
            x += 1073741824;
            x += 1073741824;
            self.dvi_buf[self.dvi_ptr.index()] = (x / 16777216 + 128) as u8;
            self.dvi_ptr += 1;
            if self.dvi_ptr == self.dvi_limit {
                self.dvi_swap();
            }
        };
        x = x % 16777216;
        self.dvi_buf[self.dvi_ptr.index()] = (x / 65536) as u8;
        self.dvi_ptr += 1;
        if self.dvi_ptr == self.dvi_limit {
            self.dvi_swap();
        }
        x = x % 65536;
        self.dvi_buf[self.dvi_ptr.index()] = (x / 256) as u8;
        self.dvi_ptr += 1;
        if self.dvi_ptr == self.dvi_limit {
            self.dvi_swap();
        }
        self.dvi_buf[self.dvi_ptr.index()] = (x % 256) as u8;
        self.dvi_ptr += 1;
        if self.dvi_ptr == self.dvi_limit {
            self.dvi_swap();
        }
    }

    /// A mild optimization of the output is performed by the `dvi_pop`
    /// routine, which issues a [`pop`] unless it is possible to cancel a
    /// ‘[`push`] [`pop`]’ pair. The parameter to `dvi_pop` is the byte address
    /// following the old [`push`] that matches the new [`pop`].
    ///
    /// §634
    ///
    /// [`pop`]: crate::dvi::POP
    /// [`push`]: crate::dvi::PUSH
    pub fn dvi_pop(&mut self, mut l: i32) {
        if l == (self.dvi_offset + self.dvi_ptr).0 && self.dvi_ptr > 0 {
            self.dvi_ptr -= 1;
        } else {
            self.dvi_buf[self.dvi_ptr.index()] = POP as u8;
            self.dvi_ptr += 1;
            if self.dvi_ptr == self.dvi_limit {
                self.dvi_swap();
            }
        };
    }

    /// Here’s a procedure that outputs a font definition. Since TeX82 uses at
    /// most 256 different fonts per job, [`fnt_def1`] is always used as the command code.
    ///
    /// §635
    ///
    /// [`fnt_def1`]: crate::dvi::FNT_DEF1
    pub fn dvi_font_def(
        &mut self,
        mut f: InternalFontNumber,
        fonts: &mut Fonts,
        strings: &mut StringPool,
    ) {
        let mut k: PoolPointer = PoolPointer(0);
        if f <= 256 {
            self.dvi_buf[self.dvi_ptr.index()] = FNT_DEF1 as u8;
            self.dvi_ptr += 1;
            if self.dvi_ptr == self.dvi_limit {
                self.dvi_swap();
            }
            self.dvi_buf[self.dvi_ptr.index()] = (f - 1).0 as u8;
            self.dvi_ptr += 1;
            if self.dvi_ptr == self.dvi_limit {
                self.dvi_swap();
            }
        } else {
            self.dvi_buf[self.dvi_ptr.index()] = 244;
            self.dvi_ptr += 1;
            if self.dvi_ptr == self.dvi_limit {
                self.dvi_swap();
            }
            self.dvi_buf[self.dvi_ptr.index()] = ((f - 1).0 / 256) as u8;
            self.dvi_ptr += 1;
            if self.dvi_ptr == self.dvi_limit {
                self.dvi_swap();
            }
            self.dvi_buf[self.dvi_ptr.index()] = ((f - 1).0 % 256) as u8;
            self.dvi_ptr += 1;
            if self.dvi_ptr == self.dvi_limit {
                self.dvi_swap();
            }
        };
        self.dvi_buf[self.dvi_ptr.index()] = fonts.font_check[f.index()].b0 as i32 as u8;
        self.dvi_ptr += 1;
        if self.dvi_ptr == self.dvi_limit {
            self.dvi_swap();
        }
        self.dvi_buf[self.dvi_ptr.index()] = fonts.font_check[f.index()].b1 as i32 as u8;
        self.dvi_ptr += 1;
        if self.dvi_ptr == self.dvi_limit {
            self.dvi_swap();
        }
        self.dvi_buf[self.dvi_ptr.index()] = fonts.font_check[f.index()].b2 as i32 as u8;
        self.dvi_ptr += 1;
        if self.dvi_ptr == self.dvi_limit {
            self.dvi_swap();
        }
        self.dvi_buf[self.dvi_ptr.index()] = fonts.font_check[f.index()].b3 as i32 as u8;
        self.dvi_ptr += 1;
        if self.dvi_ptr == self.dvi_limit {
            self.dvi_swap();
        }
        self.dvi_four(fonts.font_size[f.index()].0);
        self.dvi_four(fonts.font_dsize[f.index()].0);
        self.dvi_buf[self.dvi_ptr.index()] = strings.length(fonts.font_area[f.index()])
            as u8;
        self.dvi_ptr += 1;
        if self.dvi_ptr == self.dvi_limit {
            self.dvi_swap();
        }
        self.dvi_buf[self.dvi_ptr.index()] = strings.length(fonts.font_name[f.index()])
            as u8;
        self.dvi_ptr += 1;
        if self.dvi_ptr == self.dvi_limit {
            self.dvi_swap();
        }
        for i0 in strings
            .str_start[fonts.font_area[f.index()].index()]
            .0..=(strings.str_start[(fonts.font_area[f.index()] + 1).index()] - 1).0
        {
            k = PoolPointer(i0);
            self.dvi_buf[self.dvi_ptr.index()] = strings.str_pool[k.index()] as i32
                as u8;
            self.dvi_ptr += 1;
            if self.dvi_ptr == self.dvi_limit {
                self.dvi_swap();
            }
        }
        for i1 in strings
            .str_start[fonts.font_name[f.index()].index()]
            .0..=(strings.str_start[(fonts.font_name[f.index()] + 1).index()] - 1).0
        {
            k = PoolPointer(i1);
            self.dvi_buf[self.dvi_ptr.index()] = strings.str_pool[k.index()] as i32
                as u8;
            self.dvi_ptr += 1;
            if self.dvi_ptr == self.dvi_limit {
                self.dvi_swap();
            }
        }
    }

    /// Delete movement nodes with `location>=l`.
    ///
    /// In case you are wondering when all the movement nodes are removed from
    /// TeX’s memory, the answer is that they are recycled just before
    /// [`hlist_out`] and [`vlist_out`] finish outputting a box. This restores the
    /// down and right stacks to the state they were in before the box was output,
    /// except that some [`info`]’s may have become more restrictive.
    ///
    /// §648
    ///
    /// [`hlist_out`]: crate::Tex::hlist_out
    /// [`info`]: crate::memory::Memory::info
    /// [`vlist_out`]: crate::Tex::vlist_out
    pub fn prune_movements(&mut self, mut l: i32, memory: &mut Memory) {
        let mut p: Pointer = Pointer(0);
        'l30: while self.down_ptr != 0 {
            if memory.location(self.down_ptr) < l {
                break 'l30;
            }
            p = self.down_ptr;
            self.down_ptr = memory.link(p);
            memory.free_node(p, MOVEMENT_NODE_SIZE);
        }
        while self.right_ptr != 0 {
            if memory.location(self.right_ptr) < l {
                return;
            }
            p = self.right_ptr;
            self.right_ptr = memory.link(p);
            memory.free_node(p, MOVEMENT_NODE_SIZE);
        }
    }
}

impl Memory {
    /// `DVI` byte number for a movement command.
    ///
    /// §638
    pub fn location(&self, p: Pointer) -> i32 {
        self.mem[(p + 2).index()].int()
    }

    /// `DVI` byte number for a movement command.
    ///
    /// §638
    pub fn set_location(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 2).index()].set_int(v);
    }

    /// Direction mode of a box.
    ///
    /// §649
    pub fn box_lr(&self, p: Pointer) -> i32 {
        self.subtype(p)
    }
}

/// # Shipping pages out
///
/// See [`dvi::ship`](crate::dvi::ship).
impl Tex {
    /// Here is a subroutine that produces a `DVI` command for some specified
    /// downward or rightward motion. It has two parameters: `w` is the amount
    /// of motion, and `o` is either [`down1`] or [`right1`]. We use the fact that
    /// the command codes have convenient arithmetic properties: `y1-down1=w1-right1`
    /// and `z1-down1=x1-right1`.
    ///
    /// §640
    ///
    /// [`down1`]: crate::dvi::DOWN1
    /// [`right1`]: crate::dvi::RIGHT1
    pub fn movement(&mut self, mut w: Scaled, mut o: i32) -> Result<(), Exit> {
        let mut mstate: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut k: i32 = 0;
        'l40: {
            'l1: {
                'l2: {
                    q = self.get_node(MOVEMENT_NODE_SIZE)?;
                    self.memory.set_width(q, w);
                    self.memory
                        .set_location(q, (self.dvi.dvi_offset + self.dvi.dvi_ptr).0);
                    if o == DOWN1 {
                        self.memory.set_link(q, self.dvi.down_ptr);
                        self.dvi.down_ptr = q;
                    } else {
                        self.memory.set_link(q, self.dvi.right_ptr);
                        self.dvi.right_ptr = q;
                    };
                    p = self.memory.link(q);
                    mstate = NONE_SEEN;
                    'l45: while p != 0 {
                        if self.memory.width(p) == w {
                            match mstate + self.memory.info(p) {
                                3 | 4 | 15 | 16 => {
                                    if self.memory.location(p) < self.dvi.dvi_gone {
                                        break 'l45;
                                    } else {
                                        k = self.memory.location(p) - self.dvi.dvi_offset;
                                        if k < 0 {
                                            k += DVI_BUF_SIZE;
                                        }
                                        self.dvi.dvi_buf[k as usize] = (self.dvi.dvi_buf[k as usize]
                                            as i32 + 5) as u8;
                                        self.memory.set_info(p, Y_HERE);
                                        break 'l40;
                                    };
                                }
                                5 | 9 | 11 => {
                                    if self.memory.location(p) < self.dvi.dvi_gone {
                                        break 'l45;
                                    } else {
                                        k = self.memory.location(p) - self.dvi.dvi_offset;
                                        if k < 0 {
                                            k += DVI_BUF_SIZE;
                                        }
                                        self.dvi.dvi_buf[k as usize] = (self.dvi.dvi_buf[k as usize]
                                            as i32 + 10) as u8;
                                        self.memory.set_info(p, Z_HERE);
                                        break 'l40;
                                    };
                                }
                                1 | 2 | 8 | 13 => {
                                    break 'l40;
                                }
                                _ => {}
                            };
                        } else {
                            match mstate + self.memory.info(p) {
                                1 => {
                                    mstate = Y_SEEN;
                                }
                                2 => {
                                    mstate = Z_SEEN;
                                }
                                8 | 13 => {
                                    break 'l45;
                                }
                                _ => {}
                            };
                        };
                        p = self.memory.link(p);
                    }
                    self.memory.set_info(q, YZ_OK);
                    if (w).abs() >= 8388608 {
                        self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = (o + 3) as u8;
                        self.dvi.dvi_ptr += 1;
                        if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                            self.dvi.dvi_swap();
                        }
                        self.dvi.dvi_four(w.0);
                        return Ok(());
                    }
                    if (w).abs() >= 32768 {
                        self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = (o + 2) as u8;
                        self.dvi.dvi_ptr += 1;
                        if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                            self.dvi.dvi_swap();
                        }
                        if w < 0 {
                            w += 16777216;
                        }
                        self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = (w / 65536).0 as u8;
                        self.dvi.dvi_ptr += 1;
                        if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                            self.dvi.dvi_swap();
                        }
                        w = Scaled(w.0 % 65536);
                        break 'l2;
                    }
                    if (w).abs() >= 128 {
                        self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = (o + 1) as u8;
                        self.dvi.dvi_ptr += 1;
                        if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                            self.dvi.dvi_swap();
                        }
                        if w < 0 {
                            w += 65536;
                        }
                        break 'l2;
                    }
                    self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = o as u8;
                    self.dvi.dvi_ptr += 1;
                    if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                        self.dvi.dvi_swap();
                    }
                    if w < 0 {
                        w += 256;
                    }
                    break 'l1;
                };
                self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = (w / 256).0 as u8;
                self.dvi.dvi_ptr += 1;
                if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                    self.dvi.dvi_swap();
                }
            };
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = (w.0 % 256) as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
            return Ok(());
        };
        self.memory.set_info(q, self.memory.info(p));
        if self.memory.info(q) == Y_HERE {
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = (o + 4) as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
            while self.memory.link(q) != p {
                q = self.memory.link(q);
                match self.memory.info(q) {
                    YZ_OK => {
                        self.memory.set_info(q, Z_OK);
                    }
                    Y_OK => {
                        self.memory.set_info(q, D_FIXED);
                    }
                    _ => {}
                };
            }
        } else {
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = (o + 9) as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
            while self.memory.link(q) != p {
                q = self.memory.link(q);
                match self.memory.info(q) {
                    YZ_OK => {
                        self.memory.set_info(q, Y_OK);
                    }
                    Z_OK => {
                        self.memory.set_info(q, D_FIXED);
                    }
                    _ => {}
                };
            }
        };
        Ok(())
    }

    /// Output an [`hlist_node`] box.
    ///
    /// The recursive procedures `hlist_out` and [`vlist_out`] each have local variables
    /// `save_h` and `save_v` to hold the values of [`dvi_h`] and [`dvi_v`] just before
    /// entering a new level of recursion.  In effect, the values of `save_h` and
    /// `save_v` on TeX’s run-time stack correspond to the values of `h` and `v`
    /// that a `DVI`-reading program will push onto its coordinate stack.
    ///
    /// §653
    ///
    /// [`dvi_h`]: field@crate::dvi::ship::DviWriter::dvi_h
    /// [`dvi_v`]: field@crate::dvi::ship::DviWriter::dvi_v
    /// [`hlist_node`]: crate::memory::nodes::HLIST_NODE
    /// [`vlist_out`]: crate::Tex::vlist_out
    pub fn hlist_out(&mut self) -> Result<(), Exit> {
        let mut base_line: Scaled = Scaled(0);
        let mut left_edge: Scaled = Scaled(0);
        let mut save_h: Scaled = Scaled(0);
        let mut save_v: Scaled = Scaled(0);
        let mut this_box: Pointer = Pointer(0);
        let mut g_order: i32 = 0;
        let mut g_sign: GlueSign = GlueSign(0);
        let mut p: Pointer = Pointer(0);
        let mut save_loc: i32 = 0;
        let mut leader_box: Pointer = Pointer(0);
        let mut leader_wd: Scaled = Scaled(0);
        let mut lx: Scaled = Scaled(0);
        let mut outer_doing_leaders: bool = false;
        let mut edge: Scaled = Scaled(0);
        let mut prev_p: Pointer = Pointer(0);
        let mut glue_temp: f64 = 0.0;
        let mut cur_glue: f64 = 0.0;
        let mut cur_g: Scaled = Scaled(0);
        cur_g = Scaled(0);
        cur_glue = 0.0;
        this_box = self.memory.temp_ptr;
        g_order = self.memory.glue_order(this_box);
        g_sign = self.memory.glue_sign(this_box);
        p = self.memory.list_ptr(this_box);
        self.dvi.cur_s += 1;
        if self.dvi.cur_s > 0 {
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = PUSH as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
        }
        if self.dvi.cur_s > self.dvi.max_push {
            self.dvi.max_push = self.dvi.cur_s;
        }
        save_loc = (self.dvi.dvi_offset + self.dvi.dvi_ptr).0;
        base_line = self.dvi.cur_v;
        prev_p = this_box + LIST_OFFSET;
        if self.etex.etex_ex() {
            self.memory.temp_ptr = self.get_avail()?;
            self.memory.set_info(self.memory.temp_ptr, BEFORE);
            self.memory.set_link(self.memory.temp_ptr, self.etex.lr_ptr);
            self.etex.lr_ptr = self.memory.temp_ptr;
            if self.memory.box_lr(this_box) == DLIST {
                if self.etex.cur_dir == RIGHT_TO_LEFT {
                    self.etex.cur_dir = LEFT_TO_RIGHT;
                    self.dvi.cur_h -= self.memory.width(this_box);
                } else {
                    self.memory.set_subtype(this_box, 0);
                };
            }
            if self.etex.cur_dir == RIGHT_TO_LEFT
                && self.memory.box_lr(this_box) != REVERSED
            {
                save_h = self.dvi.cur_h;
                self.memory.temp_ptr = p;
                p = self.new_kern(Scaled(0))?;
                self.memory.set_link(prev_p, p);
                self.dvi.cur_h = Scaled(0);
                let t0 = self.reverse(this_box, Pointer(0), &mut cur_g, &mut cur_glue)?;
                self.memory.set_link(p, t0);
                self.memory.set_width(p, -self.dvi.cur_h);
                self.dvi.cur_h = save_h;
                self.memory.set_subtype(this_box, 1);
            }
        }
        left_edge = self.dvi.cur_h;
        while p != 0 {
            'l21_loop: loop {
                if self.memory.is_char_node(p) {
                    if self.dvi.cur_h != self.dvi.dvi_h {
                        self.movement(self.dvi.cur_h - self.dvi.dvi_h, RIGHT1)?;
                        self.dvi.dvi_h = self.dvi.cur_h;
                    }
                    if self.dvi.cur_v != self.dvi.dvi_v {
                        self.movement(self.dvi.cur_v - self.dvi.dvi_v, DOWN1)?;
                        self.dvi.dvi_v = self.dvi.cur_v;
                    }
                    loop {
                        self.dvi.f = InternalFontNumber(self.memory.type_(p).0);
                        self.dvi.c = self.memory.subtype(p);
                        if self.dvi.f != self.dvi.dvi_f {
                            if !self.fonts.font_used[self.dvi.f.index()] {
                                self.dvi
                                    .dvi_font_def(
                                        self.dvi.f,
                                        &mut self.fonts,
                                        &mut self.strings,
                                    );
                                self.fonts.font_used[self.dvi.f.index()] = true;
                            }
                            if self.dvi.f <= 64 {
                                self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = (self.dvi.f
                                    + 170)
                                    .0 as u8;
                                self.dvi.dvi_ptr += 1;
                                if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                                    self.dvi.dvi_swap();
                                }
                            } else if self.dvi.f <= 256 {
                                self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = FNT1 as u8;
                                self.dvi.dvi_ptr += 1;
                                if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                                    self.dvi.dvi_swap();
                                }
                                self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = (self.dvi.f
                                    - 1)
                                    .0 as u8;
                                self.dvi.dvi_ptr += 1;
                                if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                                    self.dvi.dvi_swap();
                                }
                            } else {
                                self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = 236;
                                self.dvi.dvi_ptr += 1;
                                if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                                    self.dvi.dvi_swap();
                                }
                                self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = ((self.dvi.f
                                    - 1)
                                    .0 / 256) as u8;
                                self.dvi.dvi_ptr += 1;
                                if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                                    self.dvi.dvi_swap();
                                }
                                self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = ((self.dvi.f
                                    - 1)
                                    .0 % 256) as u8;
                                self.dvi.dvi_ptr += 1;
                                if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                                    self.dvi.dvi_swap();
                                }
                            };
                            self.dvi.dvi_f = self.dvi.f;
                        }
                        if self.dvi.c >= 128 {
                            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = SET1 as u8;
                            self.dvi.dvi_ptr += 1;
                            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                                self.dvi.dvi_swap();
                            }
                        }
                        self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = self.dvi.c as u8;
                        self.dvi.dvi_ptr += 1;
                        if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                            self.dvi.dvi_swap();
                        }
                        self.dvi.cur_h
                            += Scaled(
                                self
                                    .fonts
                                    .font_info[(self.fonts.width_base[self.dvi.f.index()]
                                        + self
                                            .fonts
                                            .font_info[(self.fonts.char_base[self.dvi.f.index()]
                                                + self.dvi.c) as usize]
                                            .qqqq_b0()) as usize]
                                    .int(),
                            );
                        prev_p = self.memory.link(prev_p);
                        p = self.memory.link(p);
                        if !self.memory.is_char_node(p) {
                            break;
                        }
                    };
                    self.dvi.dvi_h = self.dvi.cur_h;
                } else {
                    'l15: {
                        'l13: {
                            'l14: {
                                match self.memory.type_(p) {
                                    HLIST_NODE | VLIST_NODE => {
                                        if self.memory.list_ptr(p) == 0 {
                                            self.dvi.cur_h += self.memory.width(p);
                                        } else {
                                            save_h = self.dvi.dvi_h;
                                            save_v = self.dvi.dvi_v;
                                            self.dvi.cur_v = base_line + self.memory.shift_amount(p);
                                            self.memory.temp_ptr = p;
                                            edge = self.dvi.cur_h + self.memory.width(p);
                                            if self.etex.cur_dir == RIGHT_TO_LEFT {
                                                self.dvi.cur_h = edge;
                                            }
                                            if self.memory.type_(p) == VLIST_NODE {
                                                self.vlist_out()?;
                                            } else {
                                                self.hlist_out()?;
                                            };
                                            self.dvi.dvi_h = save_h;
                                            self.dvi.dvi_v = save_v;
                                            self.dvi.cur_h = edge;
                                            self.dvi.cur_v = base_line;
                                        };
                                    }
                                    RULE_NODE => {
                                        self.dvi.rule_ht = self.memory.height(p);
                                        self.dvi.rule_dp = self.memory.depth(p);
                                        self.dvi.rule_wd = self.memory.width(p);
                                        break 'l14;
                                    }
                                    WHATSIT_NODE => {
                                        self.out_what(p)?;
                                    }
                                    GLUE_NODE => {
                                        self.dvi.g = self.memory.llink(p);
                                        self.dvi.rule_wd = self.memory.width(self.dvi.g) - cur_g;
                                        if g_sign != NORMAL {
                                            if g_sign == STRETCHING {
                                                if self.memory.type_(self.dvi.g).0 == g_order {
                                                    cur_glue = cur_glue
                                                        + self.memory.stretch(self.dvi.g).0 as f64;
                                                    glue_temp = self.memory.glue_set(this_box) * cur_glue;
                                                    if glue_temp > 1000000000.0 {
                                                        glue_temp = 1000000000.0;
                                                    } else if glue_temp < -1000000000.0 {
                                                        glue_temp = -1000000000.0;
                                                    }
                                                    cur_g = Scaled(round(glue_temp));
                                                }
                                            } else if self.memory.subtype(self.dvi.g) == g_order {
                                                cur_glue = cur_glue
                                                    - self.memory.shrink(self.dvi.g).0 as f64;
                                                glue_temp = self.memory.glue_set(this_box) * cur_glue;
                                                if glue_temp > 1000000000.0 {
                                                    glue_temp = 1000000000.0;
                                                } else if glue_temp < -1000000000.0 {
                                                    glue_temp = -1000000000.0;
                                                }
                                                cur_g = Scaled(round(glue_temp));
                                            }
                                        }
                                        self.dvi.rule_wd += cur_g;
                                        if self.etex.etex_ex() {
                                            if g_sign == STRETCHING
                                                && self.memory.type_(self.dvi.g).0 == g_order
                                                || g_sign == SHRINKING
                                                    && self.memory.subtype(self.dvi.g) == g_order
                                            {
                                                if self.memory.glue_ref_count(self.dvi.g) == 0 {
                                                    self.memory.free_node(self.dvi.g, GLUE_SPEC_SIZE);
                                                } else {
                                                    self.memory
                                                        .set_glue_ref_count(
                                                            self.dvi.g,
                                                            self.memory.glue_ref_count(self.dvi.g) - 1,
                                                        );
                                                };
                                                if self.memory.subtype(p) < A_LEADERS {
                                                    self.memory.set_type(p, KERN_NODE);
                                                    self.memory.set_width(p, self.dvi.rule_wd);
                                                } else {
                                                    self.dvi.g = self.get_node(GLUE_SPEC_SIZE)?;
                                                    self.memory.set_type(self.dvi.g, Type(4));
                                                    self.memory.set_subtype(self.dvi.g, 4);
                                                    self.memory.set_width(self.dvi.g, self.dvi.rule_wd);
                                                    self.memory.set_stretch(self.dvi.g, Scaled(0));
                                                    self.memory.set_shrink(self.dvi.g, Scaled(0));
                                                    self.memory.set_llink(p, self.dvi.g);
                                                };
                                            }
                                        }
                                        if self.memory.subtype(p) >= A_LEADERS {
                                            leader_box = self.memory.rlink(p);
                                            if self.memory.type_(leader_box) == RULE_NODE {
                                                self.dvi.rule_ht = self.memory.height(leader_box);
                                                self.dvi.rule_dp = self.memory.depth(leader_box);
                                                break 'l14;
                                            }
                                            leader_wd = self.memory.width(leader_box);
                                            if leader_wd > 0 && self.dvi.rule_wd > 0 {
                                                self.dvi.rule_wd += 10;
                                                if self.etex.cur_dir == RIGHT_TO_LEFT {
                                                    self.dvi.cur_h -= 10;
                                                }
                                                edge = self.dvi.cur_h + self.dvi.rule_wd;
                                                lx = Scaled(0);
                                                if self.memory.subtype(p) == A_LEADERS {
                                                    save_h = self.dvi.cur_h;
                                                    self.dvi.cur_h = left_edge
                                                        + leader_wd * ((self.dvi.cur_h - left_edge) / leader_wd);
                                                    if self.dvi.cur_h < save_h {
                                                        self.dvi.cur_h += leader_wd;
                                                    }
                                                } else {
                                                    self.dvi.lq = self.dvi.rule_wd / leader_wd;
                                                    self.dvi.lr = self.dvi.rule_wd.0 % leader_wd.0;
                                                    if self.memory.subtype(p) == C_LEADERS {
                                                        self.dvi.cur_h += Scaled(self.dvi.lr / 2);
                                                    } else {
                                                        lx = Scaled(self.dvi.lr / (self.dvi.lq + 1));
                                                        self.dvi.cur_h
                                                            += (Scaled(self.dvi.lr) - (self.dvi.lq - 1) * lx) / 2;
                                                    };
                                                };
                                                while self.dvi.cur_h + leader_wd <= edge {
                                                    self.dvi.cur_v = base_line
                                                        + self.memory.shift_amount(leader_box);
                                                    if self.dvi.cur_v != self.dvi.dvi_v {
                                                        self.movement(self.dvi.cur_v - self.dvi.dvi_v, DOWN1)?;
                                                        self.dvi.dvi_v = self.dvi.cur_v;
                                                    }
                                                    save_v = self.dvi.dvi_v;
                                                    if self.dvi.cur_h != self.dvi.dvi_h {
                                                        self.movement(self.dvi.cur_h - self.dvi.dvi_h, RIGHT1)?;
                                                        self.dvi.dvi_h = self.dvi.cur_h;
                                                    }
                                                    save_h = self.dvi.dvi_h;
                                                    self.memory.temp_ptr = leader_box;
                                                    if self.etex.cur_dir == RIGHT_TO_LEFT {
                                                        self.dvi.cur_h += leader_wd;
                                                    }
                                                    outer_doing_leaders = self.dvi.doing_leaders;
                                                    self.dvi.doing_leaders = true;
                                                    if self.memory.type_(leader_box) == VLIST_NODE {
                                                        self.vlist_out()?;
                                                    } else {
                                                        self.hlist_out()?;
                                                    };
                                                    self.dvi.doing_leaders = outer_doing_leaders;
                                                    self.dvi.dvi_v = save_v;
                                                    self.dvi.dvi_h = save_h;
                                                    self.dvi.cur_v = base_line;
                                                    self.dvi.cur_h = save_h + leader_wd + lx;
                                                }
                                                if self.etex.cur_dir == RIGHT_TO_LEFT {
                                                    self.dvi.cur_h = edge;
                                                } else {
                                                    self.dvi.cur_h = edge - 10;
                                                };
                                                break 'l15;
                                            }
                                        }
                                        break 'l13;
                                    }
                                    MARGIN_KERN_NODE | KERN_NODE => {
                                        self.dvi.cur_h += self.memory.width(p);
                                    }
                                    MATH_NODE => {
                                        if self.etex.etex_ex() {
                                            if odd(self.memory.subtype(p)) {
                                                if self.memory.info(self.etex.lr_ptr)
                                                    == self.memory.end_lr_type(p)
                                                {
                                                    self.memory.temp_ptr = self.etex.lr_ptr;
                                                    self.etex.lr_ptr = self.memory.link(self.memory.temp_ptr);
                                                    self.memory
                                                        .set_link(self.memory.temp_ptr, self.memory.avail);
                                                    self.memory.avail = self.memory.temp_ptr;
                                                    self.memory.dyn_used -= 1;
                                                } else if self.memory.subtype(p) > L_CODE {
                                                    self.etex.lr_problems += 1;
                                                }
                                            } else {
                                                self.memory.temp_ptr = self.get_avail()?;
                                                self.memory
                                                    .set_info(self.memory.temp_ptr, self.memory.end_lr_type(p));
                                                self.memory
                                                    .set_link(self.memory.temp_ptr, self.etex.lr_ptr);
                                                self.etex.lr_ptr = self.memory.temp_ptr;
                                                if self.memory.lr_dir(p) != self.etex.cur_dir {
                                                    save_h = self.dvi.cur_h;
                                                    self.memory.temp_ptr = self.memory.link(p);
                                                    self.dvi.rule_wd = self.memory.width(p);
                                                    self.memory.free_node(p, SMALL_NODE_SIZE);
                                                    self.etex.cur_dir = 1 - self.etex.cur_dir;
                                                    p = self.new_edge(self.etex.cur_dir, self.dvi.rule_wd)?;
                                                    self.memory.set_link(prev_p, p);
                                                    self.dvi.cur_h = self.dvi.cur_h - left_edge
                                                        + self.dvi.rule_wd;
                                                    let t3 = {
                                                        let t1 = self.new_edge(1 - self.etex.cur_dir, Scaled(0))?;
                                                        let r2 = self
                                                            .reverse(this_box, t1, &mut cur_g, &mut cur_glue);
                                                        r2?
                                                    };
                                                    self.memory.set_link(p, t3);
                                                    self.memory.set_edge_dist(p, self.dvi.cur_h);
                                                    self.etex.cur_dir = 1 - self.etex.cur_dir;
                                                    self.dvi.cur_h = save_h;
                                                    continue 'l21_loop;
                                                }
                                            };
                                            self.memory.set_type(p, KERN_NODE);
                                        }
                                        self.dvi.cur_h += self.memory.width(p);
                                    }
                                    LIGATURE_NODE => {
                                        self.memory.mem[4999987] = self.memory.mem[(p + 1).index()];
                                        self.memory.set_link(Pointer(4999987), self.memory.link(p));
                                        p = Pointer(4999987);
                                        continue 'l21_loop;
                                    }
                                    EDGE_NODE => {
                                        self.dvi.cur_h += self.memory.width(p);
                                        left_edge = self.dvi.cur_h + self.memory.edge_dist(p);
                                        self.etex.cur_dir = self.memory.subtype(p);
                                    }
                                    _ => {}
                                };
                                break 'l15;
                            };
                            if self.dvi.rule_ht == -1073741824 {
                                self.dvi.rule_ht = self.memory.height(this_box);
                            }
                            if self.dvi.rule_dp == -1073741824 {
                                self.dvi.rule_dp = self.memory.depth(this_box);
                            }
                            self.dvi.rule_ht += self.dvi.rule_dp;
                            if self.dvi.rule_ht > 0 && self.dvi.rule_wd > 0 {
                                if self.dvi.cur_h != self.dvi.dvi_h {
                                    self.movement(self.dvi.cur_h - self.dvi.dvi_h, RIGHT1)?;
                                    self.dvi.dvi_h = self.dvi.cur_h;
                                }
                                self.dvi.cur_v = base_line + self.dvi.rule_dp;
                                if self.dvi.cur_v != self.dvi.dvi_v {
                                    self.movement(self.dvi.cur_v - self.dvi.dvi_v, DOWN1)?;
                                    self.dvi.dvi_v = self.dvi.cur_v;
                                }
                                self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = SET_RULE as u8;
                                self.dvi.dvi_ptr += 1;
                                if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                                    self.dvi.dvi_swap();
                                }
                                self.dvi.dvi_four(self.dvi.rule_ht.0);
                                self.dvi.dvi_four(self.dvi.rule_wd.0);
                                self.dvi.cur_v = base_line;
                                self.dvi.dvi_h += self.dvi.rule_wd;
                            }
                        };
                        self.dvi.cur_h += self.dvi.rule_wd;
                    };
                    prev_p = p;
                    p = self.memory.link(p);
                };
                break 'l21_loop;
            };
        }
        if self.etex.etex_ex() {
            while self.memory.info(self.etex.lr_ptr) != BEFORE {
                if self.memory.info(self.etex.lr_ptr) > L_CODE {
                    self.etex.lr_problems += 10000;
                }
                self.memory.temp_ptr = self.etex.lr_ptr;
                self.etex.lr_ptr = self.memory.link(self.memory.temp_ptr);
                self.memory.set_link(self.memory.temp_ptr, self.memory.avail);
                self.memory.avail = self.memory.temp_ptr;
                self.memory.dyn_used -= 1;
            }
            self.memory.temp_ptr = self.etex.lr_ptr;
            self.etex.lr_ptr = self.memory.link(self.memory.temp_ptr);
            self.memory.set_link(self.memory.temp_ptr, self.memory.avail);
            self.memory.avail = self.memory.temp_ptr;
            self.memory.dyn_used -= 1;
            if self.memory.box_lr(this_box) == DLIST {
                self.etex.cur_dir = RIGHT_TO_LEFT;
            }
        }
        self.dvi.prune_movements(save_loc, &mut self.memory);
        if self.dvi.cur_s > 0 {
            self.dvi.dvi_pop(save_loc);
        }
        self.dvi.cur_s -= 1;
        Ok(())
    }

    /// Output a [`vlist_node`] box.
    ///
    /// The `vlist_out` routine is similar to [`hlist_out`], but a bit simpler.
    ///
    /// §663
    ///
    /// [`hlist_out`]: crate::Tex::hlist_out
    /// [`vlist_node`]: crate::memory::nodes::VLIST_NODE
    pub fn vlist_out(&mut self) -> Result<(), Exit> {
        let mut left_edge: Scaled = Scaled(0);
        let mut top_edge: Scaled = Scaled(0);
        let mut save_h: Scaled = Scaled(0);
        let mut save_v: Scaled = Scaled(0);
        let mut this_box: Pointer = Pointer(0);
        let mut g_order: i32 = 0;
        let mut g_sign: GlueSign = GlueSign(0);
        let mut p: Pointer = Pointer(0);
        let mut save_loc: i32 = 0;
        let mut leader_box: Pointer = Pointer(0);
        let mut leader_ht: Scaled = Scaled(0);
        let mut lx: Scaled = Scaled(0);
        let mut outer_doing_leaders: bool = false;
        let mut edge: Scaled = Scaled(0);
        let mut glue_temp: f64 = 0.0;
        let mut cur_glue: f64 = 0.0;
        let mut cur_g: Scaled = Scaled(0);
        cur_g = Scaled(0);
        cur_glue = 0.0;
        this_box = self.memory.temp_ptr;
        g_order = self.memory.glue_order(this_box);
        g_sign = self.memory.glue_sign(this_box);
        p = self.memory.list_ptr(this_box);
        self.dvi.cur_s += 1;
        if self.dvi.cur_s > 0 {
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = PUSH as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
        }
        if self.dvi.cur_s > self.dvi.max_push {
            self.dvi.max_push = self.dvi.cur_s;
        }
        save_loc = (self.dvi.dvi_offset + self.dvi.dvi_ptr).0;
        left_edge = self.dvi.cur_h;
        self.dvi.cur_v -= self.memory.height(this_box);
        top_edge = self.dvi.cur_v;
        while p != 0 {
            'l15: {
                if self.memory.is_char_node(p) {
                    return Err(Exit::Confusion(StrNumber(979)));
                } else {
                    'l13: {
                        'l14: {
                            match self.memory.type_(p) {
                                HLIST_NODE | VLIST_NODE => {
                                    if self.memory.list_ptr(p) == 0 {
                                        self.dvi.cur_v = self.dvi.cur_v + self.memory.height(p)
                                            + self.memory.depth(p);
                                    } else {
                                        self.dvi.cur_v += self.memory.height(p);
                                        if self.dvi.cur_v != self.dvi.dvi_v {
                                            self.movement(self.dvi.cur_v - self.dvi.dvi_v, DOWN1)?;
                                            self.dvi.dvi_v = self.dvi.cur_v;
                                        }
                                        save_h = self.dvi.dvi_h;
                                        save_v = self.dvi.dvi_v;
                                        if self.etex.cur_dir == RIGHT_TO_LEFT {
                                            self.dvi.cur_h = left_edge - self.memory.shift_amount(p);
                                        } else {
                                            self.dvi.cur_h = left_edge + self.memory.shift_amount(p);
                                        };
                                        self.memory.temp_ptr = p;
                                        if self.memory.type_(p) == VLIST_NODE {
                                            self.vlist_out()?;
                                        } else {
                                            self.hlist_out()?;
                                        };
                                        self.dvi.dvi_h = save_h;
                                        self.dvi.dvi_v = save_v;
                                        self.dvi.cur_v = save_v + self.memory.depth(p);
                                        self.dvi.cur_h = left_edge;
                                    };
                                }
                                RULE_NODE => {
                                    self.dvi.rule_ht = self.memory.height(p);
                                    self.dvi.rule_dp = self.memory.depth(p);
                                    self.dvi.rule_wd = self.memory.width(p);
                                    break 'l14;
                                }
                                WHATSIT_NODE => {
                                    self.out_what(p)?;
                                }
                                GLUE_NODE => {
                                    self.dvi.g = self.memory.llink(p);
                                    self.dvi.rule_ht = self.memory.width(self.dvi.g) - cur_g;
                                    if g_sign != NORMAL {
                                        if g_sign == STRETCHING {
                                            if self.memory.type_(self.dvi.g).0 == g_order {
                                                cur_glue = cur_glue
                                                    + self.memory.stretch(self.dvi.g).0 as f64;
                                                glue_temp = self.memory.glue_set(this_box) * cur_glue;
                                                if glue_temp > 1000000000.0 {
                                                    glue_temp = 1000000000.0;
                                                } else if glue_temp < -1000000000.0 {
                                                    glue_temp = -1000000000.0;
                                                }
                                                cur_g = Scaled(round(glue_temp));
                                            }
                                        } else if self.memory.subtype(self.dvi.g) == g_order {
                                            cur_glue = cur_glue
                                                - self.memory.shrink(self.dvi.g).0 as f64;
                                            glue_temp = self.memory.glue_set(this_box) * cur_glue;
                                            if glue_temp > 1000000000.0 {
                                                glue_temp = 1000000000.0;
                                            } else if glue_temp < -1000000000.0 {
                                                glue_temp = -1000000000.0;
                                            }
                                            cur_g = Scaled(round(glue_temp));
                                        }
                                    }
                                    self.dvi.rule_ht += cur_g;
                                    if self.memory.subtype(p) >= A_LEADERS {
                                        leader_box = self.memory.rlink(p);
                                        if self.memory.type_(leader_box) == RULE_NODE {
                                            self.dvi.rule_wd = self.memory.width(leader_box);
                                            self.dvi.rule_dp = Scaled(0);
                                            break 'l14;
                                        }
                                        leader_ht = self.memory.height(leader_box)
                                            + self.memory.depth(leader_box);
                                        if leader_ht > 0 && self.dvi.rule_ht > 0 {
                                            self.dvi.rule_ht += 10;
                                            edge = self.dvi.cur_v + self.dvi.rule_ht;
                                            lx = Scaled(0);
                                            if self.memory.subtype(p) == A_LEADERS {
                                                save_v = self.dvi.cur_v;
                                                self.dvi.cur_v = top_edge
                                                    + leader_ht * ((self.dvi.cur_v - top_edge) / leader_ht);
                                                if self.dvi.cur_v < save_v {
                                                    self.dvi.cur_v += leader_ht;
                                                }
                                            } else {
                                                self.dvi.lq = self.dvi.rule_ht / leader_ht;
                                                self.dvi.lr = self.dvi.rule_ht.0 % leader_ht.0;
                                                if self.memory.subtype(p) == C_LEADERS {
                                                    self.dvi.cur_v += Scaled(self.dvi.lr / 2);
                                                } else {
                                                    lx = Scaled(self.dvi.lr / (self.dvi.lq + 1));
                                                    self.dvi.cur_v
                                                        += (Scaled(self.dvi.lr) - (self.dvi.lq - 1) * lx) / 2;
                                                };
                                            };
                                            while self.dvi.cur_v + leader_ht <= edge {
                                                if self.etex.cur_dir == RIGHT_TO_LEFT {
                                                    self.dvi.cur_h = left_edge
                                                        - self.memory.shift_amount(leader_box);
                                                } else {
                                                    self.dvi.cur_h = left_edge
                                                        + self.memory.shift_amount(leader_box);
                                                };
                                                if self.dvi.cur_h != self.dvi.dvi_h {
                                                    self.movement(self.dvi.cur_h - self.dvi.dvi_h, RIGHT1)?;
                                                    self.dvi.dvi_h = self.dvi.cur_h;
                                                }
                                                save_h = self.dvi.dvi_h;
                                                self.dvi.cur_v += self.memory.height(leader_box);
                                                if self.dvi.cur_v != self.dvi.dvi_v {
                                                    self.movement(self.dvi.cur_v - self.dvi.dvi_v, DOWN1)?;
                                                    self.dvi.dvi_v = self.dvi.cur_v;
                                                }
                                                save_v = self.dvi.dvi_v;
                                                self.memory.temp_ptr = leader_box;
                                                outer_doing_leaders = self.dvi.doing_leaders;
                                                self.dvi.doing_leaders = true;
                                                if self.memory.type_(leader_box) == VLIST_NODE {
                                                    self.vlist_out()?;
                                                } else {
                                                    self.hlist_out()?;
                                                };
                                                self.dvi.doing_leaders = outer_doing_leaders;
                                                self.dvi.dvi_v = save_v;
                                                self.dvi.dvi_h = save_h;
                                                self.dvi.cur_h = left_edge;
                                                self.dvi.cur_v = save_v - self.memory.height(leader_box)
                                                    + leader_ht + lx;
                                            }
                                            self.dvi.cur_v = edge - 10;
                                            break 'l15;
                                        }
                                    }
                                    break 'l13;
                                }
                                KERN_NODE => {
                                    self.dvi.cur_v += self.memory.width(p);
                                }
                                _ => {}
                            };
                            break 'l15;
                        };
                        if self.dvi.rule_wd == -1073741824 {
                            self.dvi.rule_wd = self.memory.width(this_box);
                        }
                        self.dvi.rule_ht += self.dvi.rule_dp;
                        self.dvi.cur_v += self.dvi.rule_ht;
                        if self.dvi.rule_ht > 0 && self.dvi.rule_wd > 0 {
                            if self.etex.cur_dir == RIGHT_TO_LEFT {
                                self.dvi.cur_h -= self.dvi.rule_wd;
                            }
                            if self.dvi.cur_h != self.dvi.dvi_h {
                                self.movement(self.dvi.cur_h - self.dvi.dvi_h, RIGHT1)?;
                                self.dvi.dvi_h = self.dvi.cur_h;
                            }
                            if self.dvi.cur_v != self.dvi.dvi_v {
                                self.movement(self.dvi.cur_v - self.dvi.dvi_v, DOWN1)?;
                                self.dvi.dvi_v = self.dvi.cur_v;
                            }
                            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = PUT_RULE as u8;
                            self.dvi.dvi_ptr += 1;
                            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                                self.dvi.dvi_swap();
                            }
                            self.dvi.dvi_four(self.dvi.rule_ht.0);
                            self.dvi.dvi_four(self.dvi.rule_wd.0);
                            self.dvi.cur_h = left_edge;
                        }
                        break 'l15;
                    };
                    self.dvi.cur_v += self.dvi.rule_ht;
                };
            };
            p = self.memory.link(p);
        }
        self.dvi.prune_movements(save_loc, &mut self.memory);
        if self.dvi.cur_s > 0 {
            self.dvi.dvi_pop(save_loc);
        }
        self.dvi.cur_s -= 1;
        Ok(())
    }

    /// Output the box `p`.
    ///
    /// The [`hlist_out`] and [`vlist_out`] procedures are now complete, so we are
    /// ready for the `dvi_ship_out` routine that gets them started in the first place.
    ///
    /// §672
    ///
    /// [`hlist_out`]: crate::Tex::hlist_out
    /// [`vlist_out`]: crate::Tex::vlist_out
    pub fn dvi_ship_out(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut page_loc: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut s: PoolPointer = PoolPointer(0);
        let mut old_setting: Selector = Selector(0);
        'l30: {
            if self.equivalents.tracing_output() > 0 {
                self.printer
                    .print_nl(StrNumber(347), &mut self.equivalents, &mut self.strings);
                self.printer.print_ln();
                self.printer.print(980, &mut self.equivalents, &mut self.strings);
            }
            if self.printer.term_offset > MAX_PRINT_LINE - 9 {
                self.printer.print_ln();
            } else if self.printer.term_offset > 0 || self.printer.file_offset > 0 {
                self.printer.print_char(32, &mut self.equivalents, &mut self.strings);
            }
            self.printer.print_char(91, &mut self.equivalents, &mut self.strings);
            j = 9;
            while self.equivalents.count(j) == 0 && j > 0 {
                j -= 1;
            }
            for i0 in 0..=j {
                k = i0;
                self.printer
                    .print_int(
                        self.equivalents.count(k),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                if k < j {
                    self.printer
                        .print_char(46, &mut self.equivalents, &mut self.strings);
                }
            }
            self.printer.term_out.flush();
            if self.equivalents.tracing_output() > 0 {
                self.printer.print_char(93, &mut self.equivalents, &mut self.strings);
                self.equivalents.begin_diagnostic(&mut self.errors, &mut self.printer);
                self.show_box(p)?;
                self.equivalents
                    .end_diagnostic(true, &mut self.printer, &mut self.strings);
            }
            if self.memory.height(p) > 1073741823 || self.memory.depth(p) > 1073741823
                || self.memory.height(p) + self.memory.depth(p)
                    + self.equivalents.v_offset() > 1073741823
                || self.memory.width(p) + self.equivalents.h_offset() > 1073741823
            {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(984, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = StrNumber(985);
                self.errors.help_line[0] = StrNumber(986);
                self.error()?;
                if self.equivalents.tracing_output() <= 0 {
                    self.equivalents
                        .begin_diagnostic(&mut self.errors, &mut self.printer);
                    self.printer
                        .print_nl(
                            StrNumber(987),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.show_box(p)?;
                    self.equivalents
                        .end_diagnostic(true, &mut self.printer, &mut self.strings);
                }
                break 'l30;
            }
            if self.memory.height(p) + self.memory.depth(p) + self.equivalents.v_offset()
                > self.dvi.max_v
            {
                self.dvi.max_v = self.memory.height(p) + self.memory.depth(p)
                    + self.equivalents.v_offset();
            }
            if self.memory.width(p) + self.equivalents.h_offset() > self.dvi.max_h {
                self.dvi.max_h = self.memory.width(p) + self.equivalents.h_offset();
            }
            self.dvi.dvi_h = Scaled(0);
            self.dvi.dvi_v = Scaled(0);
            self.dvi.cur_h = self.equivalents.h_offset();
            self.dvi.dvi_f = InternalFontNumber(FONT_BASE);
            self.extensions.cur_h_offset = self.equivalents.h_offset();
            self.extensions.cur_v_offset = self.equivalents.v_offset();
            if self.equivalents.pdf_page_width() != 0 {
                self.extensions.cur_page_width = self.equivalents.pdf_page_width();
            } else {
                self.extensions.cur_page_width = self.memory.width(p)
                    + 2 * self.extensions.cur_h_offset + 9472572;
            };
            if self.equivalents.pdf_page_height() != 0 {
                self.extensions.cur_page_height = self.equivalents.pdf_page_height();
            } else {
                self.extensions.cur_page_height = self.memory.height(p)
                    + self.memory.depth(p) + 2 * self.extensions.cur_v_offset + 9472572;
            };
            if self.files.output_file_name == 0 {
                if self.files.job_name == 0 {
                    self.open_log_file()?;
                }
                self.files.pack_job_name(StrNumber(941), &mut self.strings);
                while !{
                    let mut t1 = take(&mut self.dvi.dvi_file);
                    let r2 = self.files.b_open_out(&mut t1);
                    self.dvi.dvi_file = t1;
                    r2
                } {
                    self.prompt_file_name(StrNumber(942), StrNumber(941))?;
                }
                self.files.output_file_name = {
                    let mut t3 = take(&mut self.dvi.dvi_file);
                    let r4 = self.files.b_make_name_string(&mut t3, &mut self.strings);
                    self.dvi.dvi_file = t3;
                    r4?
                };
            }
            if self.dvi.total_pages == 0 {
                self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = PRE as u8;
                self.dvi.dvi_ptr += 1;
                if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                    self.dvi.dvi_swap();
                }
                self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = ID_BYTE as u8;
                self.dvi.dvi_ptr += 1;
                if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                    self.dvi.dvi_swap();
                }
                self.dvi.dvi_four(25400000);
                self.dvi.dvi_four(473628672);
                self.prepare_mag()?;
                self.dvi.dvi_four(self.equivalents.mag());
                old_setting = self.printer.selector;
                self.printer.selector = NEW_STRING;
                self.printer.print(978, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        self.equivalents.year(),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print_char(46, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_two(
                        self.equivalents.month(),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print_char(46, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_two(
                        self.equivalents.day(),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print_char(58, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_two(
                        self.equivalents.time() / 60,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer
                    .print_two(
                        self.equivalents.time() % 60,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.selector = old_setting;
                self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = self.strings.cur_length()
                    as u8;
                self.dvi.dvi_ptr += 1;
                if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                    self.dvi.dvi_swap();
                }
                for i5 in self
                    .strings
                    .str_start[self.strings.str_ptr.index()]
                    .0..=(self.strings.pool_ptr - 1).0
                {
                    s = PoolPointer(i5);
                    self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = self
                        .strings
                        .str_pool[s.index()] as i32 as u8;
                    self.dvi.dvi_ptr += 1;
                    if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                        self.dvi.dvi_swap();
                    }
                }
                self.strings.pool_ptr = self
                    .strings
                    .str_start[self.strings.str_ptr.index()];
            }
            page_loc = (self.dvi.dvi_offset + self.dvi.dvi_ptr).0;
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = BOP as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
            for i6 in 0..=9 {
                k = i6;
                self.dvi.dvi_four(self.equivalents.count(k));
            }
            self.dvi.dvi_four(self.dvi.last_bop);
            self.dvi.last_bop = page_loc;
            self.dvi.cur_v = self.memory.height(p) + self.equivalents.v_offset();
            self.memory.temp_ptr = p;
            if self.memory.type_(p) == VLIST_NODE {
                self.vlist_out()?;
            } else {
                self.hlist_out()?;
            };
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = EOP as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
            self.dvi.total_pages += 1;
            self.dvi.cur_s = -1;
        };
        if self.etex.etex_ex() {
            if self.etex.lr_problems > 0 {
                self.printer.print_ln();
                self.printer
                    .print_nl(StrNumber(2006), &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        self.etex.lr_problems / 10000,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print(2007, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        self.etex.lr_problems % 10000,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print(2008, &mut self.equivalents, &mut self.strings);
                self.etex.lr_problems = 0;
                self.printer.print_char(41, &mut self.equivalents, &mut self.strings);
                self.printer.print_ln();
            }
            if self.etex.lr_ptr != 0 || self.etex.cur_dir != LEFT_TO_RIGHT {
                return Err(Exit::Confusion(StrNumber(2010)));
            }
        }
        if self.equivalents.tracing_output() <= 0 {
            self.printer.print_char(93, &mut self.equivalents, &mut self.strings);
        }
        self.dvi.dead_cycles = 0;
        self.printer.term_out.flush();
        if self.equivalents.tracing_stats() > 1 {
            self.printer
                .print_nl(StrNumber(981), &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.memory.var_used,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print_char(38, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.memory.dyn_used,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print_char(59, &mut self.equivalents, &mut self.strings);
        }
        self.memory.flush_node_list(p)?;
        if self.equivalents.tracing_stats() > 1 {
            self.printer.print(982, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.memory.var_used,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print_char(38, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.memory.dyn_used,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print(983, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.memory.hi_mem_min - self.memory.lo_mem_max - 1,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print_ln();
        }
        Ok(())
    }
}
