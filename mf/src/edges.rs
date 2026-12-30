//! Edge structures: the pixels of a picture.
//!
//! Methods of [`Mf`]:
//!
//! - [`print_weight`](crate::Mf::print_weight)
//! - [`print_edges`](crate::Mf::print_edges): The `print_edges` subroutine gives a symbolic rendition of an edge structure, for use in ‘`show`’ commands.
//! - [`fix_offset`](crate::Mf::fix_offset): The `fix_offset` routine goes through all the edge-weight nodes of `cur_edges` and adds a constant to their `info` fields, so that `m_offset(cur_edges)` can be brought back to `zero_field`. (This is necessary only in unusual cases when the offset has gotten too large or too small.)
//! - [`edge_prep`](crate::Mf::edge_prep): The `edge_prep` routine makes the `cur_edges` structure ready to accept new data whose coordinates satisfy `ml<=m<=mr` and `nl<=n<=nr-1`, assuming that `-4096<ml<=mr<4096` and `-4096<nl<=nr<4096`.
//! - [`copy_edges`](crate::Mf::copy_edges): Here’s a trivial subroutine that copies an edge structure. (Let’s hope that the given structure isn’t too gigantic.)
//! - [`y_reflect_edges`](crate::Mf::y_reflect_edges): Another trivial routine flips `cur_edges` about the `x`-axis (i.e., negates all the `y` coordinates), assuming that at least one row is present.
//! - [`x_reflect_edges`](crate::Mf::x_reflect_edges): It’s somewhat more difficult, yet not too hard, to reflect about the `y`-axis.
//! - [`y_scale_edges`](crate::Mf::y_scale_edges): Now let’s multiply all the `y` coordinates of a nonempty edge structure by a small integer `s>1`:
//! - [`x_scale_edges`](crate::Mf::x_scale_edges): Scaling the `x` coordinates is, of course, our next task.
//! - [`cull_edges`](crate::Mf::cull_edges): The `cull_edges` procedure “optimizes” an edge structure by making all the pixel weights either `w_out` or `w_in`.
//! - [`xy_swap_edges`](crate::Mf::xy_swap_edges): Interchange `x` and `y` in `cur_edges`.
//! - [`merge_edges`](crate::Mf::merge_edges): Now let’s look at the subroutine that merges the edges from a given edge structure into `cur_edges`.
//! - [`begin_edge_tracing`](crate::Mf::begin_edge_tracing): Edge tracing is initiated by the `begin_edge_tracing` routine, continued by the `trace_a_corner` routine, and terminated by the `end_edge_tracing` routine.
//! - [`trace_a_corner`](crate::Mf::trace_a_corner)
//! - [`end_edge_tracing`](crate::Mf::end_edge_tracing)
//! - [`trace_new_edge`](crate::Mf::trace_new_edge): Just after a new edge weight has been put into the `info` field of node `r`, in row `n`, the following routine continues an ongoing trace.
//! - [`line_edges`](crate::Mf::line_edges): One way to put new edge weights into an edge structure is to use the following routine, which simply draws a straight line from `(x0,y0)` to `(x1,y1)`.
//! - [`move_to_edges`](crate::Mf::move_to_edges): METAFONT inserts most of its edges into edge structures via the `move_to_edges` subroutine, which uses the data stored in the `move` array to specify a sequence of “rook moves.” The starting point `(m0,n0)` and finishing point `(m1,n1)` of these moves, as seen from the standpoint of the first octant, are supplied as parameters; the moves should, however, be rotated into a given octant.  (We’re going to study octant transformations in great detail later; the reader may wish to come back to this part of the program after mastering the mysteries of octants.)
//!
//! # Edge structures
//!
//! Part 20 of the book, §323 to §385.
//!
//! ## §323
//!
//! ~~~text
//! Now we come to \MF's internal scheme for representing what the user can
//! actually ``see,'' the edges between pixels. Each pixel has an integer
//! weight, obtained by summing the weights on all edges to its left. \MF\
//! represents only the nonzero edge weights, since most of the edges are
//! weightless; in this way, the data storage requirements grow only linearly
//! with respect to the number of pixels per point, even though two-dimensional
//! data is being represented. (Well, the actual dependence on the underlying
//! resolution is order $n\log n$, but the $\log n$ factor is buried in our
//! implicit restriction on the maximum raster size.) The sum of all edge
//! weights in each row should be zero.
//! ~~~
//!
//! The data structure for edge weights must be compact and flexible,
//! yet it should support efficient updating and display operations. We
//! want to be able to have many different edge structures in memory at
//! once, and we want the computer to be able to translate them, reflect them,
//! and/or merge them together with relative ease.
//!
//! METAFONT’s solution to this problem requires one single-word node per
//! nonzero edge weight, plus one two-word node for each row in a contiguous
//! set of rows. There’s also a header node that provides global information
//! about the entire structure.
//!
//! ## §324
//!
//! Let’s consider the edge-weight nodes first. The [`info`] field of such
//! nodes contains both an `m` value and a weight `w`, in the form
//! `8m+w+c`, where `c` is a constant that depends on data found in the header.
//! We shall consider `c` in detail later; for now, it’s best just to think
//! of it as a way to compensate for the fact that `m` and `w` can be negative,
//! together with the fact that an [`info`] field must have a value between
//! `min_halfword` and `max_halfword`. The `m` value is an unscaled `x` coordinate,
//! so it satisfies `|m|< 4096`; the `w` value is always in the range `1≤|w|≤3`. We can
//! unpack the data in the [`info`] field by fetching `ho(info(p))= info(p)-min_halfword` and dividing this nonnegative number by 8;
//! the constant `c` will be chosen so that the remainder of this division
//! is `4+w`. Thus, for example, a remainder of 3 will correspond to
//! the edge weight `w=-1`.
//!
//! Every row of an edge structure contains two lists of such edge-weight
//! nodes, called the [`sorted`] and [`unsorted`] lists, linked together by their
//! [`link`] fields in the normal way. The difference between them is that we
//! always have [`info(p)<=info(link(p))`] in the [`sorted`] list, but there’s no
//! such restriction on the elements of the [`unsorted`] list. The reason for
//! this distinction is that it would take unnecessarily long to maintain
//! edge-weight lists in sorted order while they’re being updated; but when we
//! need to process an entire row from left to right in order of the
//! `m` values, it’s fairly easy and quick to sort a short list of unsorted
//! elements and to merge them into place among their sorted cohorts.
//! Furthermore, the fact that the [`unsorted`] list is empty can sometimes be
//! used to good advantage, because it allows us to conclude that a particular
//! row has not changed since the last time we sorted it.
//!
//! The final [`link`] of the [`sorted`] list will be `sentinel`, which points to
//! a special one-word node whose [`info`] field is essentially infinite; this
//! facilitates the sorting and merging operations. The final [`link`] of the
//! [`unsorted`] list will be either `null` or `void`, where `void=null+1`
//! is used to avoid redisplaying data that has not changed:
//! A `void` value is stored at the head of the
//! unsorted list whenever the corresponding row has been displayed.
//!
//! ## §325
//!
//! The rows themselves are represented by row header nodes that
//! contain four link fields. Two of these four, [`sorted`] and [`unsorted`],
//! point to the first items of the edge-weight lists just mentioned.
//! The other two, [`link`] and `knil`, point to the headers of the two
//! adjacent rows. If `p` points to the header for row number `n`, then
//! [`link(p)`] points up to the header for row `n+1`, and `knil(p)` points
//! down to the header for row `n-1`. This double linking makes it
//! convenient to move through consecutive rows either upward or downward;
//! as usual, we have `link(knil(p))=knil(link(p))=p` for all row headers `p`.
//!
//! The row associated with a given value of `n` contains weights for
//! edges that run between the lattice points `(m,n)` and `(m,n+1)`.
//!
//! ## §327
//!
//! When a lot of work is being done on a particular edge structure, we plant
//! a pointer to its main header in the global variable [`cur_edges`].
//! This saves us from having to pass this pointer as a parameter over and
//! over again between subroutines.
//!
//! Similarly, [`cur_wt`] is a global weight that is being used by several
//! procedures at once.
//!
//! ## §338
//!
//! We want to change the sign of the weight as we change the sign of the
//! `x` coordinate. Fortunately, it’s easier to do this than to negate
//! one without the other.
//!
//! ## §339
//!
//! Reversing the order of a linked list is best thought of as the process of
//! popping nodes off one stack and pushing them on another. In this case we
//! pop from stack `q` and push to stack `r`.
//!
//! ## §343
//!
//! The multiplications cannot overflow because we know that `s<4096`.
//!
//! ## §345
//!
//! METAFONT would work even if the code in this section were omitted, because
//! a list of edge-and-weight data that is sorted only by
//! `m` but not `w` turns out to be good enough for correct operation.
//! However, the author decided not to make the program even trickier than
//! it is already, since [`negate_edges`] isn’t needed very often.
//! The simpler-to-state condition, “keep the [`sorted`] list fully sorted,”
//! is therefore being preserved at the cost of extra computation.
//!
//! ## §347
//!
//! In this step we use the fact that [`sorted(h)=link(sorted_loc(h))`].
//!
//! ## §349
//!
//! The entire [`sorted`] list is returned to available memory in this step;
//! a new list is built starting (temporarily) at `temp_head`.
//! Since several edges can occur at the same column, we need to be looking
//! ahead of where the actual culling takes place. This means that it’s
//! slightly tricky to get the iteration started and stopped.
//!
//! ## §353
//!
//! We get here if the edges have been entirely culled away.
//!
//! ## §355
//!
//! Here we don’t bother to keep the [`link`] entries up to date, since the
//! procedure looks only at the `knil` fields as it destroys the former
//! edge structure.
//!
//! ## §356
//!
//! The new lists will become [`sorted`] lists later, so we initialize
//! empty lists to `sentinel`.
//!
//! ## §358
//!
//! At the point where we test `w<>0`, variable `w` contains
//! the accumulated weight from edges already passed in
//! row `p` minus the accumulated weight from edges already passed in row `q`.
//!
//! ## §361
//!
//! Certain “magic” values are needed to make the following code work,
//! because of the various offsets in our data structure. For now, let’s not
//! worry about their precise values; we shall compute `m_magic` and `n_magic`
//! later, after we see what the code looks like.
//!
//! ## §364
//!
//! At the beginning of this step, `move[m_spread]=sentinel`, because no
//! horizontal edges will extend to the right of column [`m_max(cur_edges)`].
//!
//! ## §365
//!
//! The values of `m_magic` and `n_magic` can be worked out by trying the
//! code above on a small example; if they work correctly in simple cases,
//! they should work in general.
//!
//! ## §368
//!
//! The [`sorted`] and [`unsorted`] lists are merged separately. After this
//! step, row `pp` will have no edges remaining, since they will all have
//! been merged into row `p`.
//!
//! ## §370
//!
//! It’s not necessary to add the offsets to the `x` coordinates, because
//! an entire edge structure can be shifted without affecting its total weight.
//! Similarly, we don’t need to subtract [`zero_field`].
//!
//! ## §371
//!
//! So far we’ve done lots of things to edge structures assuming that
//! edges are actually present, but we haven’t seen how edges get created
//! in the first place. Let’s turn now to the problem of generating new edges.
//!
//! METAFONT will display new edges as they are being computed, if [`tracing_edges`]
//! is positive. In order to keep such data reasonably compact, only the
//! points at which the path makes a `90^∘` or `180^∘` turn are listed.
//!
//! The tracing algorithm must remember some past history in order to suppress
//! unnecessary data. Three variables [`trace_x`], [`trace_y`], and [`trace_yy`]
//! provide this history: The last coordinates printed were `(trace_x,trace_y)`,
//! and the previous edge traced ended at `(trace_x,trace_yy)`. Before anything
//! at all has been traced, `trace_x=-4096`.
//!
//! ## §375
//!
//! Here we are careful to cancel any effect of rounding error.
//!
//! ## §379
//!
//! The current octant code appears in a global variable. If, for example,
//! we have `octant=third_octant`, it means that a curve traveling in a north to
//! north-westerly direction has been rotated for the purposes of internal
//! calculations so that the `move` data travels in an east to north-easterly
//! direction. We want to unrotate as we update the edge structure.
//!
//! [`cur_edges`]: field@crate::edges::Edges::cur_edges
//! [`cur_wt`]: field@crate::edges::Edges::cur_wt
//! [`info`]: crate::memory::Memory::info
//! [`info(p)<=info(link(p))`]: crate::memory::Memory::info
//! [`link`]: crate::memory::Memory::link
//! [`link(p)`]: crate::memory::Memory::link
//! [`m_max(cur_edges)`]: crate::memory::Memory::m_max
//! [`negate_edges`]: crate::memory::Memory::negate_edges
//! [`sorted`]: crate::memory::Memory::sorted
//! [`sorted(h)=link(sorted_loc(h))`]: crate::memory::Memory::sorted
//! [`trace_x`]: field@crate::edges::Edges::trace_x
//! [`trace_y`]: field@crate::edges::Edges::trace_y
//! [`trace_yy`]: field@crate::edges::Edges::trace_yy
//! [`tracing_edges`]: crate::symbols::commands::TRACING_EDGES
//! [`unsorted`]: crate::memory::Memory::unsorted
//! [`zero_field`]: crate::edges::ZERO_FIELD

use crate::Mf;
use crate::config::{MAX_PRINT_LINE, MEM_MIN, MOVE_SIZE};
use crate::arith::{Scaled, ab_vs_cd, round_unscaled};
use crate::arith::functions::{
    EIGHTH_OCTANT, FIFTH_OCTANT, FIRST_OCTANT, FOURTH_OCTANT, SECOND_OCTANT, SEVENTH_OCTANT,
    SIXTH_OCTANT, THIRD_OCTANT,
};
use crate::errors::ERROR_STOP_MODE;
use crate::memory::{Memory, Pointer};

pub mod fill;
pub mod display;

/// Number of words in an edge-structure header.
///
/// §326
pub const EDGE_HEADER_SIZE: i32 = 6;

/// Number of words in a row header node.
///
/// §325
pub const ROW_NODE_SIZE: i32 = 2;

/// Amount added to coordinates to make them positive.
///
/// §326
pub const ZERO_FIELD: i32 = 4096;

/// §324
pub const ZERO_W: i32 = 4;

/// Edge structures: the pixels of a picture.
pub struct Edges {
    /// The edge structure of current interest.
    ///
    /// §327
    pub cur_edges: Pointer,
    /// The edge weight of current interest.
    ///
    /// §327
    pub cur_wt: i32,
    /// `x` coordinate most recently shown in a trace.
    ///
    /// §371
    pub trace_x: i32,
    /// `y` coordinate most recently shown in a trace.
    ///
    /// §371
    pub trace_y: i32,
    /// `y` coordinate most recently encountered.
    ///
    /// §371
    pub trace_yy: i32,
    /// The current octant of interest.
    ///
    /// §379
    pub octant: i32,
}

impl Default for Edges {
    fn default() -> Self {
        Edges {
            cur_edges: Pointer(0),
            cur_wt: 0,
            trace_x: 0,
            trace_y: 0,
            trace_yy: 0,
            octant: 0,
        }
    }
}

impl Memory {
    /// Beginning of the list of sorted edge weights.
    ///
    /// §325
    pub fn sorted(&self, p: Pointer) -> Pointer {
        self.link(p + 1)
    }

    /// Beginning of the list of sorted edge weights.
    ///
    /// §325
    pub fn set_sorted(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 1, v);
    }

    /// Beginning of the list of unsorted edge weights.
    ///
    /// §325
    pub fn unsorted(&self, p: Pointer) -> Pointer {
        self.info(p + 1)
    }

    /// Beginning of the list of unsorted edge weights.
    ///
    /// §325
    pub fn set_unsorted(&mut self, p: Pointer, v: Pointer) {
        self.set_info(p + 1, v);
    }

    /// Minimum row number present, plus [`zero_field`].
    ///
    /// §326
    ///
    /// [`zero_field`]: crate::edges::ZERO_FIELD
    pub fn n_min(&self, p: Pointer) -> i32 {
        self.info(p + 1).0
    }

    /// Minimum row number present, plus [`zero_field`].
    ///
    /// §326
    ///
    /// [`zero_field`]: crate::edges::ZERO_FIELD
    pub fn set_n_min(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 1, Pointer(v));
    }

    /// Maximum row number present, plus [`zero_field`].
    ///
    /// §326
    ///
    /// [`zero_field`]: crate::edges::ZERO_FIELD
    pub fn n_max(&self, p: Pointer) -> i32 {
        self.link(p + 1).0
    }

    /// Maximum row number present, plus [`zero_field`].
    ///
    /// §326
    ///
    /// [`zero_field`]: crate::edges::ZERO_FIELD
    pub fn set_n_max(&mut self, p: Pointer, v: i32) {
        self.set_link(p + 1, Pointer(v));
    }

    /// Minimum column number present, plus [`zero_field`].
    ///
    /// §326
    ///
    /// [`zero_field`]: crate::edges::ZERO_FIELD
    pub fn m_min(&self, p: Pointer) -> i32 {
        self.info(p + 2).0
    }

    /// Minimum column number present, plus [`zero_field`].
    ///
    /// §326
    ///
    /// [`zero_field`]: crate::edges::ZERO_FIELD
    pub fn set_m_min(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 2, Pointer(v));
    }

    /// Maximum column number present, plus [`zero_field`].
    ///
    /// §326
    ///
    /// [`zero_field`]: crate::edges::ZERO_FIELD
    pub fn m_max(&self, p: Pointer) -> i32 {
        self.link(p + 2).0
    }

    /// Maximum column number present, plus [`zero_field`].
    ///
    /// §326
    ///
    /// [`zero_field`]: crate::edges::ZERO_FIELD
    pub fn set_m_max(&mut self, p: Pointer, v: i32) {
        self.set_link(p + 2, Pointer(v));
    }

    /// Translation of `m` data in edge-weight nodes.
    ///
    /// §326
    pub fn m_offset(&self, p: Pointer) -> i32 {
        self.info(p + 3).0
    }

    /// Translation of `m` data in edge-weight nodes.
    ///
    /// §326
    pub fn set_m_offset(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 3, Pointer(v));
    }

    /// The last display went into this window.
    ///
    /// §326
    pub fn last_window(&self, p: Pointer) -> i32 {
        self.link(p + 3).0
    }

    /// The last display went into this window.
    ///
    /// §326
    pub fn set_last_window(&mut self, p: Pointer, v: i32) {
        self.set_link(p + 3, Pointer(v));
    }

    /// After this many window updates.
    ///
    /// §326
    pub fn last_window_time(&self, p: Pointer) -> i32 {
        self.mem[(p + 4).index()].int()
    }

    /// After this many window updates.
    ///
    /// §326
    pub fn set_last_window_time(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 4).index()].set_int(v);
    }

    /// The row currently in [`n_rover`], plus [`zero_field`].
    ///
    /// §326
    ///
    /// [`n_rover`]: crate::memory::Memory::n_rover
    /// [`zero_field`]: crate::edges::ZERO_FIELD
    pub fn n_pos(&self, p: Pointer) -> i32 {
        self.info(p + 5).0
    }

    /// The row currently in [`n_rover`], plus [`zero_field`].
    ///
    /// §326
    ///
    /// [`n_rover`]: crate::memory::Memory::n_rover
    /// [`zero_field`]: crate::edges::ZERO_FIELD
    pub fn set_n_pos(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 5, Pointer(v));
    }

    /// A row recently referenced.
    ///
    /// §326
    pub fn n_rover(&self, p: Pointer) -> Pointer {
        self.link(p + 5)
    }

    /// A row recently referenced.
    ///
    /// §326
    pub fn set_n_rover(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 5, v);
    }

    /// All the hard work of building an edge structure is undone by the following
    /// subroutine.
    ///
    /// §385
    pub fn toss_edges(&mut self, mut h: Pointer) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        q = self.link(h);
        while q != h {
            self.flush_list(self.sorted(q));
            if self.unsorted(q) > 1 {
                self.flush_list(self.unsorted(q));
            }
            p = q;
            q = self.link(q);
            self.free_node(p, ROW_NODE_SIZE);
        }
        self.free_node(h, EDGE_HEADER_SIZE);
    }

    /// Initialize an edge header to null values.
    ///
    /// The main header node `h` for an edge structure has [`link`] and `knil`
    /// fields that link it above the topmost row and below the bottommost row.
    /// It also has fields called [`m_min`], [`m_max`], [`n_min`], and [`n_max`] that
    /// bound the current extent of the edge data: All `m` values in edge-weight
    /// nodes should lie between `m_min(h)-4096` and `m_max(h)-4096`, inclusive.
    /// Furthermore the topmost row header, pointed to by `knil(h)`,
    /// is for row number `n_max(h)-4096`; the bottommost row header, pointed to by
    /// [`link(h)`], is for row number `n_min(h)-4096`.
    ///
    /// The offset constant `c` that’s used in all of the edge-weight data is
    /// represented implicitly in [`m_offset(h)`]; its actual value is
    ///
    /// ~~~text
    /// c=min_halfword+zero_w+8*m_offset(h).
    /// ~~~
    ///
    /// Notice that it’s possible to shift an entire edge structure by an
    /// amount `(Δm,Δn)` by adding `Δn` to [`n_min(h)`] and [`n_max(h)`],
    /// adding `Δm` to [`m_min(h)`] and [`m_max(h)`], and subtracting
    /// `Δm` from [`m_offset(h)`];
    /// none of the other edge data needs to be modified. Initially the [`m_offset`]
    /// field is 4096, but it will change if the user requests such a shift.
    /// The contents of these five fields should always be positive and less than
    /// 8192; [`n_max`] should, in fact, be less than 8191.  Furthermore
    /// `m_min+m_offset-4096` and `m_max+m_offset-4096` must also lie strictly
    /// between 0 and 8192, so that the [`info`] fields of edge-weight nodes will
    /// fit in a halfword.
    ///
    /// The header node of an edge structure also contains two somewhat unusual
    /// fields that are called [`last_window(h)`] and [`last_window_time(h)`]. When this
    /// structure is displayed in window `k` of the user’s screen, after that
    /// window has been updated `t` times, METAFONT sets `last_window(h):=k` and
    /// `last_window_time(h):=t`; it also sets `unsorted(p):=void` for all row
    /// headers `p`, after merging any existing unsorted weights with the sorted
    /// ones.  A subsequent display in the same window will be able to avoid
    /// redisplaying rows whose [`unsorted`] list is still `void`, if the window
    /// hasn’t been used for something else in the meantime.
    ///
    /// A pointer to the row header of row `n_pos(h)-4096` is provided in
    /// [`n_rover(h)`]. Most of the algorithms that update an edge structure
    /// are able to get by without random row references; they usually
    /// access rows that are neighbors of each other or of the current [`n_pos`] row.
    /// Exception: If `link(h)=h` (so that the edge structure contains
    /// no rows), we have `n_rover(h)=h`, and [`n_pos(h)`] is irrelevant.
    ///
    /// §326
    ///
    /// [`info`]: crate::memory::Memory::info
    /// [`last_window(h)`]: crate::memory::Memory::last_window
    /// [`last_window_time(h)`]: crate::memory::Memory::last_window_time
    /// [`link`]: crate::memory::Memory::link
    /// [`link(h)`]: crate::memory::Memory::link
    /// [`m_max`]: crate::memory::Memory::m_max
    /// [`m_max(h)`]: crate::memory::Memory::m_max
    /// [`m_min`]: crate::memory::Memory::m_min
    /// [`m_min(h)`]: crate::memory::Memory::m_min
    /// [`m_offset`]: crate::memory::Memory::m_offset
    /// [`m_offset(h)`]: crate::memory::Memory::m_offset
    /// [`n_max`]: crate::memory::Memory::n_max
    /// [`n_max(h)`]: crate::memory::Memory::n_max
    /// [`n_min`]: crate::memory::Memory::n_min
    /// [`n_min(h)`]: crate::memory::Memory::n_min
    /// [`n_pos`]: crate::memory::Memory::n_pos
    /// [`n_pos(h)`]: crate::memory::Memory::n_pos
    /// [`n_rover(h)`]: crate::memory::Memory::n_rover
    /// [`unsorted`]: crate::memory::Memory::unsorted
    pub fn init_edges(&mut self, mut h: Pointer) {
        self.set_info(h, h);
        self.set_link(h, h);
        self.set_n_min(h, 8191);
        self.set_n_max(h, 1);
        self.set_m_min(h, 8191);
        self.set_m_max(h, 1);
        self.set_m_offset(h, ZERO_FIELD);
        self.set_last_window(h, 0);
        self.set_last_window_time(h, 0);
        self.set_n_rover(h, h);
        self.set_n_pos(h, 0);
    }

    /// Here is a routine that changes the signs of all the weights, without
    /// changing anything else.
    ///
    /// §344
    pub fn negate_edges(&mut self, mut h: Pointer) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut t: Pointer = Pointer(0);
        let mut u: Pointer = Pointer(0);
        p = self.link(h);
        while p != h {
            q = self.unsorted(p);
            while q > 1 {
                self.set_info(q, 8 - 2 * (self.info(q).0 % 8) + self.info(q));
                q = self.link(q);
            }
            q = self.sorted(p);
            if q != 30000 {
                loop {
                    self.set_info(q, 8 - 2 * (self.info(q).0 % 8) + self.info(q));
                    q = self.link(q);
                    if q == 30000 {
                        break;
                    }
                };
                u = p + 1;
                q = self.link(u);
                r = q;
                s = self.link(r);
                'l30: loop {
                    if self.info(s) > self.info(r) {
                        self.set_link(u, q);
                        if s == 30000 {
                            break 'l30;
                        }
                        u = r;
                        q = s;
                        r = q;
                        s = self.link(r);
                    } else {
                        t = s;
                        s = self.link(t);
                        self.set_link(t, q);
                        q = t;
                    };
                };
                self.set_link(r, Pointer(30000));
            }
            p = self.link(p);
        }
        self.set_last_window_time(h, 0);
    }

    /// `h` is a row header.
    ///
    /// The [`unsorted`] edges of a row are merged into the [`sorted`] ones by
    /// a subroutine called `sort_edges`. It uses simple insertion sort,
    /// followed by a merge, because the unsorted list is supposedly quite short.
    /// However, the unsorted list is assumed to be nonempty.
    ///
    /// §346
    ///
    /// [`sorted`]: crate::memory::Memory::sorted
    /// [`unsorted`]: crate::memory::Memory::unsorted
    pub fn sort_edges(&mut self, mut h: Pointer) {
        let mut k: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        r = self.unsorted(h);
        self.set_unsorted(h, Pointer(MEM_MIN));
        p = self.link(r);
        self.set_link(r, Pointer(30000));
        self.set_link(Pointer(29999), r);
        while p > 1 {
            k = self.info(p);
            q = Pointer(29999);
            loop {
                r = q;
                q = self.link(r);
                if k <= self.info(q) {
                    break;
                }
            };
            self.set_link(r, p);
            r = self.link(p);
            self.set_link(p, q);
            p = r;
        }
        r = h + 1;
        q = self.link(r);
        p = self.link(Pointer(29999));
        loop {
            k = self.info(p);
            while k > self.info(q) {
                r = q;
                q = self.link(r);
            }
            self.set_link(r, p);
            s = self.link(p);
            self.set_link(p, q);
            if s == 30000 {
                return;
            }
            r = p;
            p = s;
        };
    }

    /// `h` is an edge header.
    ///
    /// The `total_weight` routine computes the total of all pixel weights
    /// in a given edge structure. It’s not difficult to prove that this is
    /// the sum of `(-w)` times `x` taken over all edges,
    /// where `w` and `x` are the weight and `x` coordinates stored in an edge.
    /// It’s not necessary to worry that this quantity will overflow the
    /// size of an `integer` register, because it will be less than `2^31`
    /// unless the edge structure has more than 174,762 edges. However, we had
    /// better not try to compute it as a [`scaled`] integer, because a total
    /// weight of almost `12×2^12` can be produced by only four edges.
    ///
    /// §369
    ///
    /// [`scaled`]: crate::arith::Scaled
    pub fn total_weight(&mut self, mut h: Pointer) -> i32 {
        let mut ret: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut n: i32 = 0;
        let mut m: Pointer = Pointer(0);
        n = 0;
        p = self.link(h);
        while p != h {
            q = self.sorted(p);
            while q != 30000 {
                m = self.info(q);
                n -= (m.0 % 8 - ZERO_W) * (m.0 / 8);
                q = self.link(q);
            }
            q = self.unsorted(p);
            while q > 1 {
                m = self.info(q);
                n -= (m.0 % 8 - ZERO_W) * (m.0 / 8);
                q = self.link(q);
            }
            p = self.link(p);
        }
        ret = n;
        ret
    }
}

/// # Edge structures: the pixels of a picture
///
/// See [`edges`](crate::edges).
impl Mf {
    /// §333
    pub fn print_weight(&mut self, mut q: Pointer, mut x_off: i32) {
        let mut w: i32 = 0;
        let mut m: i32 = 0;
        let mut d: i32 = 0;
        d = self.memory.info(q).0;
        w = d % 8;
        m = d / 8 - self.memory.m_offset(self.edges.cur_edges);
        if self.printer.file_offset > MAX_PRINT_LINE - 9 {
            self.print_nl(32);
        } else {
            self.print_char(32);
        };
        self.print_int(m + x_off);
        while w > ZERO_W {
            self.print_char(43);
            w -= 1;
        }
        while w < ZERO_W {
            self.print_char(45);
            w += 1;
        }
    }

    /// The `print_edges` subroutine gives a symbolic rendition of an edge
    /// structure, for use in ‘`show`’ commands. A rather terse output
    /// format has been chosen since edge structures can grow quite large.
    ///
    /// §332
    pub fn print_edges(
        &mut self,
        mut s: i32,
        mut nuline: bool,
        mut x_off: i32,
        mut y_off: i32,
    ) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut n: i32 = 0;
        self.print_diagnostic(532, s, nuline);
        p = self.memory.info(self.edges.cur_edges);
        n = self.memory.n_max(self.edges.cur_edges) - ZERO_FIELD;
        while p != self.edges.cur_edges {
            q = self.memory.unsorted(p);
            r = self.memory.sorted(p);
            if q > 1 || r != 30000 {
                self.print_nl(533);
                self.print_int(n + y_off);
                self.print_char(58);
                while q > 1 {
                    self.print_weight(q, x_off);
                    q = self.memory.link(q);
                }
                self.print(534);
                while r != 30000 {
                    self.print_weight(r, x_off);
                    r = self.memory.link(r);
                }
            }
            p = self.memory.info(p);
            n -= 1;
        }
        self.end_diagnostic(true);
    }

    /// The `fix_offset` routine goes through all the edge-weight nodes of
    /// [`cur_edges`] and adds a constant to their [`info`] fields, so that
    /// [`m_offset(cur_edges)`] can be brought back to [`zero_field`]. (This
    /// is necessary only in unusual cases when the offset has gotten too
    /// large or too small.)
    ///
    /// §328
    ///
    /// [`cur_edges`]: field@crate::edges::Edges::cur_edges
    /// [`info`]: crate::memory::Memory::info
    /// [`m_offset(cur_edges)`]: crate::memory::Memory::m_offset
    /// [`zero_field`]: crate::edges::ZERO_FIELD
    pub fn fix_offset(&mut self) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut delta: i32 = 0;
        delta = 8 * (self.memory.m_offset(self.edges.cur_edges) - ZERO_FIELD);
        self.memory.set_m_offset(self.edges.cur_edges, ZERO_FIELD);
        q = self.memory.link(self.edges.cur_edges);
        while q != self.edges.cur_edges {
            p = self.memory.sorted(q);
            while p != 30000 {
                self.memory.set_info(p, self.memory.info(p) - delta);
                p = self.memory.link(p);
            }
            p = self.memory.unsorted(q);
            while p > 1 {
                self.memory.set_info(p, self.memory.info(p) - delta);
                p = self.memory.link(p);
            }
            q = self.memory.link(q);
        }
    }

    /// The `edge_prep` routine makes the [`cur_edges`] structure ready to
    /// accept new data whose coordinates satisfy `ml<=m<=mr` and `nl<=n<=nr-1`,
    /// assuming that `-4096<ml<=mr<4096` and `-4096<nl<=nr<4096`. It makes
    /// appropriate adjustments to [`m_min`], [`m_max`], [`n_min`], and [`n_max`],
    /// adding new empty rows if necessary.
    ///
    /// §329
    ///
    /// [`cur_edges`]: field@crate::edges::Edges::cur_edges
    /// [`m_max`]: crate::memory::Memory::m_max
    /// [`m_min`]: crate::memory::Memory::m_min
    /// [`n_max`]: crate::memory::Memory::n_max
    /// [`n_min`]: crate::memory::Memory::n_min
    pub fn edge_prep(&mut self, mut ml: i32, mut mr: i32, mut nl: i32, mut nr: i32) {
        let mut delta: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        ml += ZERO_FIELD;
        mr += ZERO_FIELD;
        nl += ZERO_FIELD;
        nr += 4095;
        if ml < self.memory.m_min(self.edges.cur_edges) {
            self.memory.set_m_min(self.edges.cur_edges, ml);
        }
        if mr > self.memory.m_max(self.edges.cur_edges) {
            self.memory.set_m_max(self.edges.cur_edges, mr);
        }
        if !((self.memory.m_min(self.edges.cur_edges)
            + self.memory.m_offset(self.edges.cur_edges) - 8192)
            .abs() < 4096)
            || !((self.memory.m_max(self.edges.cur_edges)
                + self.memory.m_offset(self.edges.cur_edges) - 8192)
                .abs() < 4096)
        {
            self.fix_offset();
        }
        if self.memory.link(self.edges.cur_edges) == self.edges.cur_edges {
            self.memory.set_n_min(self.edges.cur_edges, nr + 1);
            self.memory.set_n_max(self.edges.cur_edges, nr);
        }
        if nl < self.memory.n_min(self.edges.cur_edges) {
            delta = self.memory.n_min(self.edges.cur_edges) - nl;
            self.memory.set_n_min(self.edges.cur_edges, nl);
            p = self.memory.link(self.edges.cur_edges);
            loop {
                q = self.get_node(ROW_NODE_SIZE);
                self.memory.set_sorted(q, Pointer(30000));
                self.memory.set_unsorted(q, Pointer(1));
                self.memory.set_info(p, q);
                self.memory.set_link(q, p);
                p = q;
                delta -= 1;
                if delta == 0 {
                    break;
                }
            };
            self.memory.set_info(p, self.edges.cur_edges);
            self.memory.set_link(self.edges.cur_edges, p);
            if self.memory.n_rover(self.edges.cur_edges) == self.edges.cur_edges {
                self.memory.set_n_pos(self.edges.cur_edges, nl - 1);
            }
        }
        if nr > self.memory.n_max(self.edges.cur_edges) {
            delta = nr - self.memory.n_max(self.edges.cur_edges);
            self.memory.set_n_max(self.edges.cur_edges, nr);
            p = self.memory.info(self.edges.cur_edges);
            loop {
                q = self.get_node(ROW_NODE_SIZE);
                self.memory.set_sorted(q, Pointer(30000));
                self.memory.set_unsorted(q, Pointer(1));
                self.memory.set_link(p, q);
                self.memory.set_info(q, p);
                p = q;
                delta -= 1;
                if delta == 0 {
                    break;
                }
            };
            self.memory.set_link(p, self.edges.cur_edges);
            self.memory.set_info(self.edges.cur_edges, p);
            if self.memory.n_rover(self.edges.cur_edges) == self.edges.cur_edges {
                self.memory.set_n_pos(self.edges.cur_edges, nr + 1);
            }
        }
    }

    /// Here’s a trivial subroutine that copies an edge structure. (Let’s hope
    /// that the given structure isn’t too gigantic.)
    ///
    /// §334
    pub fn copy_edges(&mut self, mut h: Pointer) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut hh: Pointer = Pointer(0);
        let mut pp: Pointer = Pointer(0);
        let mut qq: Pointer = Pointer(0);
        let mut rr: Pointer = Pointer(0);
        let mut ss: Pointer = Pointer(0);
        hh = self.get_node(EDGE_HEADER_SIZE);
        self.memory.mem[(hh + 1).index()] = self.memory.mem[(h + 1).index()];
        self.memory.mem[(hh + 2).index()] = self.memory.mem[(h + 2).index()];
        self.memory.mem[(hh + 3).index()] = self.memory.mem[(h + 3).index()];
        self.memory.mem[(hh + 4).index()] = self.memory.mem[(h + 4).index()];
        self.memory.set_n_pos(hh, self.memory.n_max(hh) + 1);
        self.memory.set_n_rover(hh, hh);
        p = self.memory.link(h);
        qq = hh;
        while p != h {
            pp = self.get_node(ROW_NODE_SIZE);
            self.memory.set_link(qq, pp);
            self.memory.set_info(pp, qq);
            r = self.memory.sorted(p);
            rr = pp + 1;
            while r != 30000 {
                ss = self.get_avail();
                self.memory.set_link(rr, ss);
                rr = ss;
                self.memory.set_info(rr, self.memory.info(r));
                r = self.memory.link(r);
            }
            self.memory.set_link(rr, Pointer(30000));
            r = self.memory.unsorted(p);
            rr = Pointer(29999);
            while r > 1 {
                ss = self.get_avail();
                self.memory.set_link(rr, ss);
                rr = ss;
                self.memory.set_info(rr, self.memory.info(r));
                r = self.memory.link(r);
            }
            self.memory.set_link(rr, r);
            self.memory.set_unsorted(pp, self.memory.link(Pointer(29999)));
            p = self.memory.link(p);
            qq = pp;
        }
        self.memory.set_link(qq, hh);
        self.memory.set_info(hh, qq);
        ret = hh;
        ret
    }

    /// Another trivial routine flips [`cur_edges`] about the `x`-axis
    /// (i.e., negates all the `y` coordinates), assuming that at least
    /// one row is present.
    ///
    /// §336
    ///
    /// [`cur_edges`]: field@crate::edges::Edges::cur_edges
    pub fn y_reflect_edges(&mut self) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        p = Pointer(self.memory.n_min(self.edges.cur_edges));
        self.memory
            .set_n_min(
                self.edges.cur_edges,
                8191 - self.memory.n_max(self.edges.cur_edges),
            );
        self.memory.set_n_max(self.edges.cur_edges, 8191 - p.0);
        self.memory
            .set_n_pos(
                self.edges.cur_edges,
                8191 - self.memory.n_pos(self.edges.cur_edges),
            );
        p = self.memory.link(self.edges.cur_edges);
        q = self.edges.cur_edges;
        loop {
            r = self.memory.link(p);
            self.memory.set_link(p, q);
            self.memory.set_info(q, p);
            q = p;
            p = r;
            if q == self.edges.cur_edges {
                break;
            }
        };
        self.memory.set_last_window_time(self.edges.cur_edges, 0);
    }

    /// It’s somewhat more difficult, yet not too hard, to reflect about the `y`-axis.
    ///
    /// §337
    pub fn x_reflect_edges(&mut self) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut m: i32 = 0;
        p = Pointer(self.memory.m_min(self.edges.cur_edges));
        self.memory
            .set_m_min(
                self.edges.cur_edges,
                8192 - self.memory.m_max(self.edges.cur_edges),
            );
        self.memory.set_m_max(self.edges.cur_edges, 8192 - p.0);
        m = (ZERO_FIELD + self.memory.m_offset(self.edges.cur_edges)) * 8 + 8;
        self.memory.set_m_offset(self.edges.cur_edges, ZERO_FIELD);
        p = self.memory.link(self.edges.cur_edges);
        loop {
            q = self.memory.sorted(p);
            r = Pointer(30000);
            while q != 30000 {
                s = self.memory.link(q);
                self.memory.set_link(q, r);
                r = q;
                self.memory.set_info(r, Pointer(m - self.memory.info(q).0));
                q = s;
            }
            self.memory.set_sorted(p, r);
            q = self.memory.unsorted(p);
            while q > 1 {
                self.memory.set_info(q, Pointer(m - self.memory.info(q).0));
                q = self.memory.link(q);
            }
            p = self.memory.link(p);
            if p == self.edges.cur_edges {
                break;
            }
        };
        self.memory.set_last_window_time(self.edges.cur_edges, 0);
    }

    /// Now let’s multiply all the `y` coordinates of a nonempty edge structure
    /// by a small integer `s>1`:
    ///
    /// §340
    pub fn y_scale_edges(&mut self, mut s: i32) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut pp: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut rr: Pointer = Pointer(0);
        let mut ss: Pointer = Pointer(0);
        let mut t: i32 = 0;
        if s * (self.memory.n_max(self.edges.cur_edges) - 4095) >= 4096
            || s * (self.memory.n_min(self.edges.cur_edges) - ZERO_FIELD) <= -4096
        {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(535);
            self.errors.help_ptr = 3;
            self.errors.help_line[2] = 536;
            self.errors.help_line[1] = 537;
            self.errors.help_line[0] = 538;
            self.put_get_error();
        } else {
            self.memory
                .set_n_max(
                    self.edges.cur_edges,
                    s * (self.memory.n_max(self.edges.cur_edges) - 4095) + 4095,
                );
            self.memory
                .set_n_min(
                    self.edges.cur_edges,
                    s * (self.memory.n_min(self.edges.cur_edges) - ZERO_FIELD)
                        + ZERO_FIELD,
                );
            p = self.edges.cur_edges;
            loop {
                q = p;
                p = self.memory.link(p);
                for i0 in 2..=s {
                    t = i0;
                    pp = self.get_node(ROW_NODE_SIZE);
                    self.memory.set_link(q, pp);
                    self.memory.set_info(p, pp);
                    self.memory.set_link(pp, p);
                    self.memory.set_info(pp, q);
                    q = pp;
                    r = self.memory.sorted(p);
                    rr = pp + 1;
                    while r != 30000 {
                        ss = self.get_avail();
                        self.memory.set_link(rr, ss);
                        rr = ss;
                        self.memory.set_info(rr, self.memory.info(r));
                        r = self.memory.link(r);
                    }
                    self.memory.set_link(rr, Pointer(30000));
                    r = self.memory.unsorted(p);
                    rr = Pointer(29999);
                    while r > 1 {
                        ss = self.get_avail();
                        self.memory.set_link(rr, ss);
                        rr = ss;
                        self.memory.set_info(rr, self.memory.info(r));
                        r = self.memory.link(r);
                    }
                    self.memory.set_link(rr, r);
                    self.memory.set_unsorted(pp, self.memory.link(Pointer(29999)));
                }
                if self.memory.link(p) == self.edges.cur_edges {
                    break;
                }
            };
            self.memory.set_last_window_time(self.edges.cur_edges, 0);
        };
    }

    /// Scaling the `x` coordinates is, of course, our next task.
    ///
    /// §342
    pub fn x_scale_edges(&mut self, mut s: i32) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut t: Pointer = Pointer(0);
        let mut w: i32 = 0;
        let mut delta: i32 = 0;
        if s * (self.memory.m_max(self.edges.cur_edges) - ZERO_FIELD) >= 4096
            || s * (self.memory.m_min(self.edges.cur_edges) - ZERO_FIELD) <= -4096
        {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(535);
            self.errors.help_ptr = 3;
            self.errors.help_line[2] = 539;
            self.errors.help_line[1] = 537;
            self.errors.help_line[0] = 538;
            self.put_get_error();
        } else if self.memory.m_max(self.edges.cur_edges) != ZERO_FIELD
            || self.memory.m_min(self.edges.cur_edges) != ZERO_FIELD
        {
            self.memory
                .set_m_max(
                    self.edges.cur_edges,
                    s * (self.memory.m_max(self.edges.cur_edges) - ZERO_FIELD)
                        + ZERO_FIELD,
                );
            self.memory
                .set_m_min(
                    self.edges.cur_edges,
                    s * (self.memory.m_min(self.edges.cur_edges) - ZERO_FIELD)
                        + ZERO_FIELD,
                );
            delta = 8 * (ZERO_FIELD - s * self.memory.m_offset(self.edges.cur_edges));
            self.memory.set_m_offset(self.edges.cur_edges, ZERO_FIELD);
            q = self.memory.link(self.edges.cur_edges);
            loop {
                p = self.memory.sorted(q);
                while p != 30000 {
                    t = self.memory.info(p);
                    w = t.0 % 8;
                    self.memory.set_info(p, Pointer((t - w).0 * s + w + delta));
                    p = self.memory.link(p);
                }
                p = self.memory.unsorted(q);
                while p > 1 {
                    t = self.memory.info(p);
                    w = t.0 % 8;
                    self.memory.set_info(p, Pointer((t - w).0 * s + w + delta));
                    p = self.memory.link(p);
                }
                q = self.memory.link(q);
                if q == self.edges.cur_edges {
                    break;
                }
            };
            self.memory.set_last_window_time(self.edges.cur_edges, 0);
        }
    }

    /// The `cull_edges` procedure “optimizes” an edge structure by making all
    /// the pixel weights either `w_out` or `w_in`. The weight will be `w_in` after the
    /// operation if and only if it was in the closed interval `[w_lo,w_hi]`
    /// before, where `w_lo<=w_hi`. Either `w_out` or `w_in` is zero, while the other is
    /// `±1`, `±2`, or `±3`. The parameters will be such that zero-weight
    /// pixels will remain of weight zero.  (This is fortunate,
    /// because there are infinitely many of them.)
    ///
    /// The procedure also computes the tightest possible bounds on the resulting
    /// data, by updating [`m_min`], [`m_max`], [`n_min`], and [`n_max`].
    ///
    /// §348
    ///
    /// [`m_max`]: crate::memory::Memory::m_max
    /// [`m_min`]: crate::memory::Memory::m_min
    /// [`n_max`]: crate::memory::Memory::n_max
    /// [`n_min`]: crate::memory::Memory::n_min
    pub fn cull_edges(
        &mut self,
        mut w_lo: i32,
        mut w_hi: i32,
        mut w_out: i32,
        mut w_in: i32,
    ) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut w: i32 = 0;
        let mut d: i32 = 0;
        let mut m: i32 = 0;
        let mut mm: i32 = 0;
        let mut ww: i32 = 0;
        let mut prev_w: i32 = 0;
        let mut n: Pointer = Pointer(0);
        let mut min_n: Pointer = Pointer(0);
        let mut max_n: Pointer = Pointer(0);
        let mut min_d: Pointer = Pointer(0);
        let mut max_d: Pointer = Pointer(0);
        min_d = Pointer(65535);
        max_d = Pointer(0);
        min_n = Pointer(65535);
        max_n = Pointer(0);
        p = self.memory.link(self.edges.cur_edges);
        n = Pointer(self.memory.n_min(self.edges.cur_edges));
        while p != self.edges.cur_edges {
            if self.memory.unsorted(p) > 1 {
                self.memory.sort_edges(p);
            }
            if self.memory.sorted(p) != 30000 {
                r = Pointer(29999);
                q = self.memory.sorted(p);
                ww = 0;
                m = 1000000;
                prev_w = 0;
                'l30: loop {
                    if q == 30000 {
                        mm = 1000000;
                    } else {
                        d = self.memory.info(q).0;
                        mm = d / 8;
                        ww = ww + d % 8 - ZERO_W;
                    };
                    if mm > m {
                        if w != prev_w {
                            s = self.get_avail();
                            self.memory.set_link(r, s);
                            self.memory
                                .set_info(s, Pointer(8 * m + ZERO_W + w - prev_w));
                            r = s;
                            prev_w = w;
                        }
                        if q == 30000 {
                            break 'l30;
                        }
                    }
                    m = mm;
                    if ww >= w_lo {
                        if ww <= w_hi {
                            w = w_in;
                        } else {
                            w = w_out;
                        };
                    } else {
                        w = w_out;
                    };
                    s = self.memory.link(q);
                    self.memory.set_link(q, self.memory.avail);
                    self.memory.avail = q;
                    q = s;
                };
                self.memory.set_link(r, Pointer(30000));
                self.memory.set_sorted(p, self.memory.link(Pointer(29999)));
                if r != 29999 {
                    if min_n == 65535 {
                        min_n = n;
                    }
                    max_n = n;
                    if min_d > self.memory.info(self.memory.link(Pointer(29999))) {
                        min_d = self.memory.info(self.memory.link(Pointer(29999)));
                    }
                    if max_d < self.memory.info(r) {
                        max_d = self.memory.info(r);
                    }
                }
            }
            p = self.memory.link(p);
            n += 1;
        }
        if min_n > max_n {
            p = self.memory.link(self.edges.cur_edges);
            while p != self.edges.cur_edges {
                q = self.memory.link(p);
                self.memory.free_node(p, ROW_NODE_SIZE);
                p = q;
            }
            self.memory.init_edges(self.edges.cur_edges);
        } else {
            n = Pointer(self.memory.n_min(self.edges.cur_edges));
            self.memory.set_n_min(self.edges.cur_edges, min_n.0);
            while min_n > n {
                p = self.memory.link(self.edges.cur_edges);
                self.memory.set_link(self.edges.cur_edges, self.memory.link(p));
                self.memory.set_info(self.memory.link(p), self.edges.cur_edges);
                self.memory.free_node(p, ROW_NODE_SIZE);
                n += 1;
            }
            n = Pointer(self.memory.n_max(self.edges.cur_edges));
            self.memory.set_n_max(self.edges.cur_edges, max_n.0);
            self.memory.set_n_pos(self.edges.cur_edges, (max_n + 1).0);
            self.memory.set_n_rover(self.edges.cur_edges, self.edges.cur_edges);
            while max_n < n {
                p = self.memory.info(self.edges.cur_edges);
                self.memory.set_info(self.edges.cur_edges, self.memory.info(p));
                self.memory.set_link(self.memory.info(p), self.edges.cur_edges);
                self.memory.free_node(p, ROW_NODE_SIZE);
                n -= 1;
            }
            self.memory
                .set_m_min(
                    self.edges.cur_edges,
                    min_d.0 / 8 - self.memory.m_offset(self.edges.cur_edges) + ZERO_FIELD,
                );
            self.memory
                .set_m_max(
                    self.edges.cur_edges,
                    max_d.0 / 8 - self.memory.m_offset(self.edges.cur_edges) + ZERO_FIELD,
                );
        };
        self.memory.set_last_window_time(self.edges.cur_edges, 0);
    }

    /// Interchange `x` and `y` in [`cur_edges`].
    ///
    /// ~~~text
    /// The last and most difficult routine for transforming an edge structure---and
    /// the most interesting one!---is |xy_swap_edges|, which interchanges the
    /// r\^^Doles of rows and columns. Its task can be viewed as the job of
    /// creating an edge structure that contains only horizontal edges, linked
    /// together in columns, given an edge structure that contains only
    /// vertical edges linked together in rows; we must do this without changing
    /// the implied pixel weights.
    /// ~~~
    ///
    /// Given any two adjacent rows of an edge structure, it is not difficult to
    /// determine the horizontal edges that lie “between” them: We simply look
    /// for vertically adjacent pixels that have different weight, and insert
    /// a horizontal edge containing the difference in weights. Every horizontal
    /// edge determined in this way should be put into an appropriate linked
    /// list. Since random access to these linked lists is desirable, we use
    /// the `move` array to hold the list heads. If we work through the given
    /// edge structure from top to bottom, the constructed lists will not need
    /// to be sorted, since they will already be in order.
    ///
    /// The following algorithm makes use of some ideas suggested by John Hobby.
    /// It assumes that the edge structure is non-null, i.e., that `link(cur_edges) <>cur_edges`, hence [`m_max(cur_edges)>=m_min(cur_edges)`].
    ///
    /// §354
    ///
    /// [`cur_edges`]: field@crate::edges::Edges::cur_edges
    /// [`m_max(cur_edges)>=m_min(cur_edges)`]: crate::memory::Memory::m_max
    pub fn xy_swap_edges(&mut self) {
        let mut m_magic: i32 = 0;
        let mut n_magic: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut m_spread: i32 = 0;
        let mut j: i32 = 0;
        let mut jj: i32 = 0;
        let mut m: i32 = 0;
        let mut mm: i32 = 0;
        let mut pd: i32 = 0;
        let mut rd: i32 = 0;
        let mut pm: i32 = 0;
        let mut rm: i32 = 0;
        let mut w: i32 = 0;
        let mut ww: i32 = 0;
        let mut dw: i32 = 0;
        let mut extras: i32 = 0;
        let mut xw: Pointer = Pointer(0);
        let mut k: i32 = 0;
        m_spread = self.memory.m_max(self.edges.cur_edges)
            - self.memory.m_min(self.edges.cur_edges);
        if m_spread > MOVE_SIZE {
            self.overflow(540, MOVE_SIZE);
        }
        for i0 in 0..=m_spread {
            j = i0;
            self.moves.move_[j as usize] = 30000;
        }
        p = self.get_node(ROW_NODE_SIZE);
        self.memory.set_sorted(p, Pointer(30000));
        self.memory.set_unsorted(p, Pointer(MEM_MIN));
        self.memory.set_info(p, self.edges.cur_edges);
        self.memory.set_info(self.memory.link(self.edges.cur_edges), p);
        p = self.get_node(ROW_NODE_SIZE);
        self.memory.set_sorted(p, Pointer(30000));
        self.memory.set_info(p, self.memory.info(self.edges.cur_edges));
        m_magic = self.memory.m_min(self.edges.cur_edges)
            + self.memory.m_offset(self.edges.cur_edges) - ZERO_FIELD;
        n_magic = 8 * self.memory.n_max(self.edges.cur_edges) + 12;
        loop {
            q = self.memory.info(p);
            if self.memory.unsorted(q) > 1 {
                self.memory.sort_edges(q);
            }
            r = self.memory.sorted(p);
            self.memory.free_node(p, ROW_NODE_SIZE);
            p = r;
            pd = self.memory.info(p).0;
            pm = pd / 8;
            r = self.memory.sorted(q);
            rd = self.memory.info(r).0;
            rm = rd / 8;
            w = 0;
            'l30: loop {
                if pm < rm {
                    mm = pm;
                } else {
                    mm = rm;
                };
                if w != 0 {
                    if m != mm {
                        if mm - m_magic >= MOVE_SIZE {
                            self.confusion(510);
                        }
                        extras = ((w).abs() - 1) / 3;
                        if extras > 0 {
                            if w > 0 {
                                xw = Pointer(3);
                            } else {
                                xw = Pointer(-3);
                            };
                            ww = w - extras * xw.0;
                        } else {
                            ww = w;
                        };
                        loop {
                            j = m - m_magic;
                            for i1 in 1..=extras {
                                k = i1;
                                s = self.get_avail();
                                self.memory.set_info(s, n_magic + xw);
                                self.memory
                                    .set_link(s, Pointer(self.moves.move_[j as usize]));
                                self.moves.move_[j as usize] = s.0;
                            }
                            s = self.get_avail();
                            self.memory.set_info(s, Pointer(n_magic + ww));
                            self.memory
                                .set_link(s, Pointer(self.moves.move_[j as usize]));
                            self.moves.move_[j as usize] = s.0;
                            m += 1;
                            if m == mm {
                                break;
                            }
                        };
                    }
                }
                if pd < rd {
                    dw = pd % 8 - ZERO_W;
                    s = self.memory.link(p);
                    self.memory.set_link(p, self.memory.avail);
                    self.memory.avail = p;
                    p = s;
                    pd = self.memory.info(p).0;
                    pm = pd / 8;
                } else {
                    if r == 30000 {
                        break 'l30;
                    }
                    dw = -(rd % 8 - ZERO_W);
                    r = self.memory.link(r);
                    rd = self.memory.info(r).0;
                    rm = rd / 8;
                };
                m = mm;
                w += dw;
            };
            p = q;
            n_magic -= 8;
            if self.memory.info(p) == self.edges.cur_edges {
                break;
            }
        };
        self.memory.free_node(p, ROW_NODE_SIZE);
        self.moves.move_[m_spread as usize] = 0;
        j = 0;
        while self.moves.move_[j as usize] == 30000 {
            j += 1;
        }
        if j == m_spread {
            self.memory.init_edges(self.edges.cur_edges);
        } else {
            mm = self.memory.m_min(self.edges.cur_edges);
            self.memory
                .set_m_min(
                    self.edges.cur_edges,
                    self.memory.n_min(self.edges.cur_edges),
                );
            self.memory
                .set_m_max(
                    self.edges.cur_edges,
                    self.memory.n_max(self.edges.cur_edges) + 1,
                );
            self.memory.set_m_offset(self.edges.cur_edges, ZERO_FIELD);
            jj = m_spread - 1;
            while self.moves.move_[jj as usize] == 30000 {
                jj -= 1;
            }
            self.memory.set_n_min(self.edges.cur_edges, j + mm);
            self.memory.set_n_max(self.edges.cur_edges, jj + mm);
            q = self.edges.cur_edges;
            loop {
                p = self.get_node(ROW_NODE_SIZE);
                self.memory.set_link(q, p);
                self.memory.set_info(p, q);
                self.memory.set_sorted(p, Pointer(self.moves.move_[j as usize]));
                self.memory.set_unsorted(p, Pointer(MEM_MIN));
                j += 1;
                q = p;
                if j > jj {
                    break;
                }
            };
            self.memory.set_link(q, self.edges.cur_edges);
            self.memory.set_info(self.edges.cur_edges, q);
            self.memory
                .set_n_pos(
                    self.edges.cur_edges,
                    self.memory.n_max(self.edges.cur_edges) + 1,
                );
            self.memory.set_n_rover(self.edges.cur_edges, self.edges.cur_edges);
            self.memory.set_last_window_time(self.edges.cur_edges, 0);
        };
    }

    /// Now let’s look at the subroutine that merges the edges from a given
    /// edge structure into [`cur_edges`]. The given edge structure loses all its
    /// edges.
    ///
    /// §366
    ///
    /// [`cur_edges`]: field@crate::edges::Edges::cur_edges
    pub fn merge_edges(&mut self, mut h: Pointer) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut pp: Pointer = Pointer(0);
        let mut qq: Pointer = Pointer(0);
        let mut rr: Pointer = Pointer(0);
        let mut n: i32 = 0;
        let mut k: Pointer = Pointer(0);
        let mut delta: i32 = 0;
        if self.memory.link(h) != h {
            if self.memory.m_min(h) < self.memory.m_min(self.edges.cur_edges)
                || self.memory.m_max(h) > self.memory.m_max(self.edges.cur_edges)
                || self.memory.n_min(h) < self.memory.n_min(self.edges.cur_edges)
                || self.memory.n_max(h) > self.memory.n_max(self.edges.cur_edges)
            {
                self.edge_prep(
                    self.memory.m_min(h) - ZERO_FIELD,
                    self.memory.m_max(h) - ZERO_FIELD,
                    self.memory.n_min(h) - ZERO_FIELD,
                    self.memory.n_max(h) - 4095,
                );
            }
            if self.memory.m_offset(h) != self.memory.m_offset(self.edges.cur_edges) {
                pp = self.memory.link(h);
                delta = 8
                    * (self.memory.m_offset(self.edges.cur_edges)
                        - self.memory.m_offset(h));
                loop {
                    qq = self.memory.sorted(pp);
                    while qq != 30000 {
                        self.memory.set_info(qq, self.memory.info(qq) + delta);
                        qq = self.memory.link(qq);
                    }
                    qq = self.memory.unsorted(pp);
                    while qq > 1 {
                        self.memory.set_info(qq, self.memory.info(qq) + delta);
                        qq = self.memory.link(qq);
                    }
                    pp = self.memory.link(pp);
                    if pp == h {
                        break;
                    }
                };
            }
            n = self.memory.n_min(self.edges.cur_edges);
            p = self.memory.link(self.edges.cur_edges);
            pp = self.memory.link(h);
            while n < self.memory.n_min(h) {
                n += 1;
                p = self.memory.link(p);
            }
            loop {
                'l30: {
                    qq = self.memory.unsorted(pp);
                    if qq > 1 {
                        if self.memory.unsorted(p) <= 1 {
                            self.memory.set_unsorted(p, qq);
                        } else {
                            while self.memory.link(qq) > 1 {
                                qq = self.memory.link(qq);
                            }
                            self.memory.set_link(qq, self.memory.unsorted(p));
                            self.memory.set_unsorted(p, self.memory.unsorted(pp));
                        };
                    }
                    self.memory.set_unsorted(pp, Pointer(MEM_MIN));
                    qq = self.memory.sorted(pp);
                    if qq != 30000 {
                        if self.memory.unsorted(p) == 1 {
                            self.memory.set_unsorted(p, Pointer(MEM_MIN));
                        }
                        self.memory.set_sorted(pp, Pointer(30000));
                        r = p + 1;
                        q = self.memory.link(r);
                        if q == 30000 {
                            self.memory.set_sorted(p, qq);
                        } else {
                            loop {
                                k = self.memory.info(qq);
                                while k > self.memory.info(q) {
                                    r = q;
                                    q = self.memory.link(r);
                                }
                                self.memory.set_link(r, qq);
                                rr = self.memory.link(qq);
                                self.memory.set_link(qq, q);
                                if rr == 30000 {
                                    break 'l30;
                                }
                                r = qq;
                                qq = rr;
                            };
                        };
                    }
                };
                pp = self.memory.link(pp);
                p = self.memory.link(p);
                if pp == h {
                    break;
                }
            };
        }
    }

    /// Edge tracing is initiated by the `begin_edge_tracing` routine,
    /// continued by the [`trace_a_corner`] routine, and terminated by the
    /// [`end_edge_tracing`] routine.
    ///
    /// §372
    ///
    /// [`end_edge_tracing`]: crate::Mf::end_edge_tracing
    /// [`trace_a_corner`]: crate::Mf::trace_a_corner
    pub fn begin_edge_tracing(&mut self) {
        self.print_diagnostic(541, 285, true);
        self.print(542);
        self.print_int(self.edges.cur_wt);
        self.print_char(41);
        self.edges.trace_x = -4096;
    }

    /// §372
    pub fn trace_a_corner(&mut self) {
        if self.printer.file_offset > MAX_PRINT_LINE - 13 {
            self.print_nl(285);
        }
        self.print_char(40);
        self.print_int(self.edges.trace_x);
        self.print_char(44);
        self.print_int(self.edges.trace_yy);
        self.print_char(41);
        self.edges.trace_y = self.edges.trace_yy;
    }

    /// §372
    pub fn end_edge_tracing(&mut self) {
        if self.edges.trace_x == -4096 {
            self.print_nl(543);
        } else {
            self.trace_a_corner();
            self.print_char(46);
        };
        self.end_diagnostic(true);
    }

    /// Just after a new edge weight has been put into the [`info`] field of
    /// node `r`, in row `n`, the following routine continues an ongoing trace.
    ///
    /// §373
    ///
    /// [`info`]: crate::memory::Memory::info
    pub fn trace_new_edge(&mut self, mut r: Pointer, mut n: i32) {
        let mut d: i32 = 0;
        let mut w: i32 = 0;
        let mut m: i32 = 0;
        let mut n0: i32 = 0;
        let mut n1: i32 = 0;
        d = self.memory.info(r).0;
        w = d % 8 - ZERO_W;
        m = d / 8 - self.memory.m_offset(self.edges.cur_edges);
        if w == self.edges.cur_wt {
            n0 = n + 1;
            n1 = n;
        } else {
            n0 = n;
            n1 = n + 1;
        };
        if m != self.edges.trace_x {
            if self.edges.trace_x == -4096 {
                self.print_nl(285);
                self.edges.trace_yy = n0;
            } else if self.edges.trace_yy != n0 {
                self.print_char(63);
            } else {
                self.trace_a_corner();
            };
            self.edges.trace_x = m;
            self.trace_a_corner();
        } else {
            if n0 != self.edges.trace_yy {
                self.print_char(33);
            }
            if n0 < n1 && self.edges.trace_y > self.edges.trace_yy
                || n0 > n1 && self.edges.trace_y < self.edges.trace_yy
            {
                self.trace_a_corner();
            }
        };
        self.edges.trace_yy = n1;
    }

    /// One way to put new edge weights into an edge structure is to use the
    /// following routine, which simply draws a straight line from `(x0,y0)` to
    /// `(x1,y1)`. More precisely, it introduces weights for the edges of the
    /// discrete path `(⌊t[x_0,x_1]+1/2+ε⌋, ⌊t[y_0,y_1]+1/2+εδ⌋)`,
    /// as `t` varies from 0 to 1, where `ε` and `δ` are extremely small
    /// positive numbers.
    ///
    /// The structure header is assumed to be [`cur_edges`]; downward edge weights
    /// will be [`cur_wt`], while upward ones will be `-cur_wt`.
    ///
    /// Of course, this subroutine will be called only in connection with others
    /// that eventually draw a complete cycle, so that the sum of the edge weights
    /// in each row will be zero whenever the row is displayed.
    ///
    /// §374
    ///
    /// [`cur_edges`]: field@crate::edges::Edges::cur_edges
    /// [`cur_wt`]: field@crate::edges::Edges::cur_wt
    pub fn line_edges(
        &mut self,
        mut x0: Scaled,
        mut y0: Scaled,
        mut x1: Scaled,
        mut y1: Scaled,
    ) {
        let mut m0: i32 = 0;
        let mut n0: i32 = 0;
        let mut m1: i32 = 0;
        let mut n1: i32 = 0;
        let mut delx: Scaled = Scaled(0);
        let mut dely: Scaled = Scaled(0);
        let mut yt: Scaled = Scaled(0);
        let mut tx: Scaled = Scaled(0);
        let mut p: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut base: i32 = 0;
        let mut n: i32 = 0;
        n0 = round_unscaled(y0);
        n1 = round_unscaled(y1);
        if n0 != n1 {
            m0 = round_unscaled(x0);
            m1 = round_unscaled(x1);
            delx = x1 - x0;
            dely = y1 - y0;
            yt = Scaled(n0 * 65536 - 32768);
            y0 -= yt;
            y1 -= yt;
            if n0 < n1 {
                base = 8 * self.memory.m_offset(self.edges.cur_edges) + ZERO_W
                    - self.edges.cur_wt;
                if m0 <= m1 {
                    self.edge_prep(m0, m1, n0, n1);
                } else {
                    self.edge_prep(m1, m0, n0, n1);
                };
                n = self.memory.n_pos(self.edges.cur_edges) - ZERO_FIELD;
                p = self.memory.n_rover(self.edges.cur_edges);
                if n != n0 {
                    if n < n0 {
                        loop {
                            n += 1;
                            p = self.memory.link(p);
                            if n == n0 {
                                break;
                            }
                        };
                    } else {
                        loop {
                            n -= 1;
                            p = self.memory.info(p);
                            if n == n0 {
                                break;
                            }
                        };
                    };
                }
                y0 = 65536 - y0;
                'l30: loop {
                    r = self.get_avail();
                    self.memory.set_link(r, self.memory.unsorted(p));
                    self.memory.set_unsorted(p, r);
                    tx = Scaled({
                        let t0 = delx.0;
                        let t1 = self.arith.make_fraction(y0.0, dely.0);
                        self.arith.take_fraction(t0, t1)
                    });
                    if ab_vs_cd(delx.0, y0.0, dely.0, tx.0) < 0 {
                        tx -= 1;
                    }
                    let t2 = Pointer(8 * round_unscaled(x0 + tx) + base);
                    self.memory.set_info(r, t2);
                    y1 -= 65536;
                    if self.internals.internal[9] > 0 {
                        self.trace_new_edge(r, n);
                    }
                    if y1 < 65536 {
                        break 'l30;
                    }
                    p = self.memory.link(p);
                    y0 += 65536;
                    n += 1;
                };
            } else {
                base = 8 * self.memory.m_offset(self.edges.cur_edges) + ZERO_W
                    + self.edges.cur_wt;
                if m0 <= m1 {
                    self.edge_prep(m0, m1, n1, n0);
                } else {
                    self.edge_prep(m1, m0, n1, n0);
                };
                n0 -= 1;
                n = self.memory.n_pos(self.edges.cur_edges) - ZERO_FIELD;
                p = self.memory.n_rover(self.edges.cur_edges);
                if n != n0 {
                    if n < n0 {
                        loop {
                            n += 1;
                            p = self.memory.link(p);
                            if n == n0 {
                                break;
                            }
                        };
                    } else {
                        loop {
                            n -= 1;
                            p = self.memory.info(p);
                            if n == n0 {
                                break;
                            }
                        };
                    };
                }
                'l31: loop {
                    r = self.get_avail();
                    self.memory.set_link(r, self.memory.unsorted(p));
                    self.memory.set_unsorted(p, r);
                    tx = Scaled({
                        let t3 = delx.0;
                        let t4 = self.arith.make_fraction(y0.0, dely.0);
                        self.arith.take_fraction(t3, t4)
                    });
                    if ab_vs_cd(delx.0, y0.0, dely.0, tx.0) < 0 {
                        tx += 1;
                    }
                    let t5 = Pointer(8 * round_unscaled(x0 - tx) + base);
                    self.memory.set_info(r, t5);
                    y1 += 65536;
                    if self.internals.internal[9] > 0 {
                        self.trace_new_edge(r, n);
                    }
                    if y1 >= 0 {
                        break 'l31;
                    }
                    p = self.memory.info(p);
                    y0 += 65536;
                    n -= 1;
                };
            };
            self.memory.set_n_rover(self.edges.cur_edges, p);
            self.memory.set_n_pos(self.edges.cur_edges, n + ZERO_FIELD);
        }
    }

    /// METAFONT inserts most of its edges into edge structures via the
    /// `move_to_edges` subroutine, which uses the data stored in the `move` array
    /// to specify a sequence of “rook moves.” The starting point `(m0,n0)`
    /// and finishing point `(m1,n1)` of these moves, as seen from the standpoint
    /// of the first octant, are supplied as parameters; the moves should, however,
    /// be rotated into a given octant.  (We’re going to study octant
    /// transformations in great detail later; the reader may wish to come back to
    /// this part of the program after mastering the mysteries of octants.)
    ///
    /// The rook moves themselves are defined as follows, from a [`first_octant`]
    /// point of view: “Go right `move[k]` steps, then go up one, for `0<=k<n1-n0`;
    /// then go right `move[n1-n0]` steps and stop.” The sum of `move[k]`
    /// for `0<=k<=n1-n0` will be equal to `m1-m0`.
    ///
    /// As in the [`line_edges`] routine, we use `+cur_wt` as the weight of
    /// all downward edges and `-cur_wt` as the weight of all upward edges,
    /// after the moves have been rotated to the proper octant direction.
    ///
    /// There are two main cases to consider: `fast_case` is for moves that
    /// travel in the direction of octants 1, 4, 5, and 8, while `slow_case`
    /// is for moves that travel toward octants 2, 3, 6, and 7. The latter directions
    /// are comparatively cumbersome because they generate more upward or downward
    /// edges; a curve that travels horizontally doesn’t produce any edges at all,
    /// but a curve that travels vertically touches lots of rows.
    ///
    /// §378
    ///
    /// [`first_octant`]: crate::arith::functions::FIRST_OCTANT
    /// [`line_edges`]: crate::Mf::line_edges
    pub fn move_to_edges(&mut self, mut m0: i32, mut n0: i32, mut m1: i32, mut n1: i32) {
        let mut delta: i32 = 0;
        let mut k: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut dx: i32 = 0;
        let mut edge_and_weight: i32 = 0;
        let mut j: i32 = 0;
        let mut n: i32 = 0;
        'l30: {
            'l63: {
                'l62: {
                    'l61: {
                        'l60: {
                            delta = n1 - n0;
                            match self.edges.octant {
                                FIRST_OCTANT => {
                                    dx = 8;
                                    self.edge_prep(m0, m1, n0, n1);
                                    break 'l60;
                                }
                                SECOND_OCTANT => {
                                    dx = 8;
                                    self.edge_prep(n0, n1, m0, m1);
                                    break 'l62;
                                }
                                THIRD_OCTANT => {
                                    dx = -8;
                                    self.edge_prep(-n1, -n0, m0, m1);
                                    n0 = -n0;
                                    break 'l62;
                                }
                                FOURTH_OCTANT => {
                                    dx = -8;
                                    self.edge_prep(-m1, -m0, n0, n1);
                                    m0 = -m0;
                                    break 'l60;
                                }
                                FIFTH_OCTANT => {
                                    dx = -8;
                                    self.edge_prep(-m1, -m0, -n1, -n0);
                                    m0 = -m0;
                                    break 'l61;
                                }
                                SIXTH_OCTANT => {
                                    dx = -8;
                                    self.edge_prep(-n1, -n0, -m1, -m0);
                                    n0 = -n0;
                                    break 'l63;
                                }
                                SEVENTH_OCTANT => {
                                    dx = 8;
                                    self.edge_prep(n0, n1, -m1, -m0);
                                    break 'l63;
                                }
                                EIGHTH_OCTANT => {
                                    dx = 8;
                                    self.edge_prep(m0, m1, -n1, -n0);
                                    break 'l61;
                                }
                                _ => {}
                            };
                        };
                        n = self.memory.n_pos(self.edges.cur_edges) - ZERO_FIELD;
                        p = self.memory.n_rover(self.edges.cur_edges);
                        if n != n0 {
                            if n < n0 {
                                loop {
                                    n += 1;
                                    p = self.memory.link(p);
                                    if n == n0 {
                                        break;
                                    }
                                };
                            } else {
                                loop {
                                    n -= 1;
                                    p = self.memory.info(p);
                                    if n == n0 {
                                        break;
                                    }
                                };
                            };
                        }
                        if delta > 0 {
                            k = 0;
                            edge_and_weight = 8
                                * (m0 + self.memory.m_offset(self.edges.cur_edges)) + ZERO_W
                                - self.edges.cur_wt;
                            loop {
                                edge_and_weight += dx * self.moves.move_[k as usize];
                                r = self.memory.avail;
                                if r == MEM_MIN {
                                    r = self.get_avail();
                                } else {
                                    self.memory.avail = self.memory.link(r);
                                    self.memory.set_link(r, Pointer(MEM_MIN));
                                };
                                self.memory.set_link(r, self.memory.unsorted(p));
                                self.memory.set_info(r, Pointer(edge_and_weight));
                                if self.internals.internal[9] > 0 {
                                    self.trace_new_edge(r, n);
                                }
                                self.memory.set_unsorted(p, r);
                                p = self.memory.link(p);
                                k += 1;
                                n += 1;
                                if k == delta {
                                    break;
                                }
                            };
                        }
                        break 'l30;
                    };
                    n0 = -n0 - 1;
                    n = self.memory.n_pos(self.edges.cur_edges) - ZERO_FIELD;
                    p = self.memory.n_rover(self.edges.cur_edges);
                    if n != n0 {
                        if n < n0 {
                            loop {
                                n += 1;
                                p = self.memory.link(p);
                                if n == n0 {
                                    break;
                                }
                            };
                        } else {
                            loop {
                                n -= 1;
                                p = self.memory.info(p);
                                if n == n0 {
                                    break;
                                }
                            };
                        };
                    }
                    if delta > 0 {
                        k = 0;
                        edge_and_weight = 8
                            * (m0 + self.memory.m_offset(self.edges.cur_edges)) + ZERO_W
                            + self.edges.cur_wt;
                        loop {
                            edge_and_weight += dx * self.moves.move_[k as usize];
                            r = self.memory.avail;
                            if r == MEM_MIN {
                                r = self.get_avail();
                            } else {
                                self.memory.avail = self.memory.link(r);
                                self.memory.set_link(r, Pointer(MEM_MIN));
                            };
                            self.memory.set_link(r, self.memory.unsorted(p));
                            self.memory.set_info(r, Pointer(edge_and_weight));
                            if self.internals.internal[9] > 0 {
                                self.trace_new_edge(r, n);
                            }
                            self.memory.set_unsorted(p, r);
                            p = self.memory.info(p);
                            k += 1;
                            n -= 1;
                            if k == delta {
                                break;
                            }
                        };
                    }
                    break 'l30;
                };
                edge_and_weight = 8 * (n0 + self.memory.m_offset(self.edges.cur_edges))
                    + ZERO_W - self.edges.cur_wt;
                n0 = m0;
                k = 0;
                n = self.memory.n_pos(self.edges.cur_edges) - ZERO_FIELD;
                p = self.memory.n_rover(self.edges.cur_edges);
                if n != n0 {
                    if n < n0 {
                        loop {
                            n += 1;
                            p = self.memory.link(p);
                            if n == n0 {
                                break;
                            }
                        };
                    } else {
                        loop {
                            n -= 1;
                            p = self.memory.info(p);
                            if n == n0 {
                                break;
                            }
                        };
                    };
                }
                loop {
                    j = self.moves.move_[k as usize];
                    while j > 0 {
                        r = self.memory.avail;
                        if r == MEM_MIN {
                            r = self.get_avail();
                        } else {
                            self.memory.avail = self.memory.link(r);
                            self.memory.set_link(r, Pointer(MEM_MIN));
                        };
                        self.memory.set_link(r, self.memory.unsorted(p));
                        self.memory.set_info(r, Pointer(edge_and_weight));
                        if self.internals.internal[9] > 0 {
                            self.trace_new_edge(r, n);
                        }
                        self.memory.set_unsorted(p, r);
                        p = self.memory.link(p);
                        j -= 1;
                        n += 1;
                    }
                    edge_and_weight += dx;
                    k += 1;
                    if k > delta {
                        break;
                    }
                };
                break 'l30;
            };
            edge_and_weight = 8 * (n0 + self.memory.m_offset(self.edges.cur_edges))
                + ZERO_W + self.edges.cur_wt;
            n0 = -m0 - 1;
            k = 0;
            n = self.memory.n_pos(self.edges.cur_edges) - ZERO_FIELD;
            p = self.memory.n_rover(self.edges.cur_edges);
            if n != n0 {
                if n < n0 {
                    loop {
                        n += 1;
                        p = self.memory.link(p);
                        if n == n0 {
                            break;
                        }
                    };
                } else {
                    loop {
                        n -= 1;
                        p = self.memory.info(p);
                        if n == n0 {
                            break;
                        }
                    };
                };
            }
            loop {
                j = self.moves.move_[k as usize];
                while j > 0 {
                    r = self.memory.avail;
                    if r == MEM_MIN {
                        r = self.get_avail();
                    } else {
                        self.memory.avail = self.memory.link(r);
                        self.memory.set_link(r, Pointer(MEM_MIN));
                    };
                    self.memory.set_link(r, self.memory.unsorted(p));
                    self.memory.set_info(r, Pointer(edge_and_weight));
                    if self.internals.internal[9] > 0 {
                        self.trace_new_edge(r, n);
                    }
                    self.memory.set_unsorted(p, r);
                    p = self.memory.info(p);
                    j -= 1;
                    n -= 1;
                }
                edge_and_weight += dx;
                k += 1;
                if k > delta {
                    break;
                }
            };
            break 'l30;
        };
        self.memory.set_n_pos(self.edges.cur_edges, n + ZERO_FIELD);
        self.memory.set_n_rover(self.edges.cur_edges, p);
    }
}
