//! The page builder.
//!
//! Methods of [`Tex`]:
//!
//! - [`print_totals`](crate::Tex::print_totals)
//! - [`freeze_page_specs`](crate::Tex::freeze_page_specs): Here is a procedure that is called when the `page_contents` is changing from `empty` to `inserts_only` or `box_there`.
//! - [`box_error`](crate::Tex::box_error): At certain times box 255 is supposed to be void (i.e., `null`), or an insertion box is supposed to be ready to accept a vertical list.
//! - [`ensure_vbox`](crate::Tex::ensure_vbox): The following procedure guarantees that a given box register does not contain an `\hbox`.
//! - [`fire_up`](crate::Tex::fire_up): When the page builder has looked at as much material as could appear before the next page break, it makes its decision.
//! - [`build_page`](crate::Tex::build_page): Append contributions to the current page.
//!
//! # The page builder
//!
//! Part 45 of the book, §1164 to §1212.
//!
//! ## §1164
//!
//! When TeX appends new material to its main vlist in vertical mode, it uses
//! a method something like [`vsplit`] to decide where a page ends, except that
//! the calculations are done “on line” as new items come in.
//! The main complication in this process is that insertions must be put
//! into their boxes and removed from the vlist, in a more-or-less optimum manner.
//!
//! We shall use the term “current page” for that part of the main vlist that
//! is being considered as a candidate for being broken off and sent to the
//! user’s output routine. The current page starts at [`link(page_head)`], and
//! it ends at [`page_tail`].  We have `page_head=page_tail` if this list is empty.
//!
//! Utter chaos would reign if the user kept changing page specifications
//! while a page is being constructed, so the page builder keeps the pertinent
//! specifications frozen as soon as the page receives its first box or
//! insertion.  The global variable [`page_contents`] is [`empty`] when the
//! current page contains only mark nodes and content-less whatsit nodes; it
//! is [`inserts_only`] if the page contains only insertion nodes in addition to
//! marks and whatsits.  Glue nodes, kern nodes, and penalty nodes are
//! discarded until a box or rule node appears, at which time [`page_contents`]
//! changes to [`box_there`].  As soon as [`page_contents`] becomes non-[`empty`],
//! the current [`vsize`] and [`max_depth`] are squirreled away into [`page_goal`]
//! and [`page_max_depth`]; the latter values will be used until the page has
//! been forwarded to the user’s output routine. The `\topskip` adjustment
//! is made when [`page_contents`] changes to [`box_there`].
//!
//! Although [`page_goal`] starts out equal to [`vsize`], it is decreased by the
//! scaled natural height-plus-depth of the insertions considered so far, and by
//! the `\skip` corrections for those insertions. Therefore it represents
//! the size into which the non-inserted material should fit, assuming that
//! all insertions in the current page have been made.
//!
//! The global variables [`best_page_break`] and [`least_page_cost`] correspond
//! respectively to the local variables [`best_place`] and `least_cost` in the
//! [`vert_break`] routine that we have already studied; i.e., they record the
//! location and value of the best place currently known for breaking the
//! current page. The value of [`page_goal`] at the time of the best break is
//! stored in [`best_size`].
//!
//! ## §1165
//!
//! The page builder has another data structure to keep track of insertions.
//! This is a list of four-word nodes, starting and ending at `page_ins_head`.
//! That is, the first element of the list is node `r=link(page_ins_head)`;
//! node `r_j` is followed by `r=link(r)`; and if there are
//! `n` items we have `r=page_ins_head`. The [`subtype`] field of
//! each node in this list refers to an insertion number; for example, ‘`\insert 250`’ would correspond to a node whose [`subtype`] is `qi(250)`
//! (the same as the [`subtype`] field of the relevant [`ins_node`]). These [`subtype`]
//! fields are in increasing order, and [`subtype(page_ins_head)= qi(255)`], so `page_ins_head` serves as a convenient sentinel
//! at the end of the list. A record is present for each insertion number that
//! appears in the current page.
//!
//! The [`type`] field in these nodes distinguishes two possibilities that
//! might occur as we look ahead before deciding on the optimum page break.
//! If `type(r)=inserting`, then [`height(r)`] contains the total of the
//! height-plus-depth dimensions of the box and all its inserts seen so far.
//! If `type(r)=split_up`, then no more insertions will be made into this box,
//! because at least one previous insertion was too big to fit on the current
//! page; [`broken_ptr(r)`] points to the node where that insertion will be
//! split, if TeX decides to split it, [`broken_ins(r)`] points to the
//! insertion node that was tentatively split, and [`height(r)`] includes also the
//! natural height plus depth of the part that would be split off.
//!
//! In both cases, [`last_ins_ptr(r)`] points to the last [`ins_node`]
//! encountered for box `qo(subtype(r))` that would be at least partially
//! inserted on the next page; and [`best_ins_ptr(r)`] points to the last
//! such [`ins_node`] that should actually be inserted, to get the page with
//! minimum badness among all page breaks considered so far. We have
//! `best_ins_ptr(r)=null` if and only if no insertion for this box should
//! be made to produce this optimum page.
//!
//! The data structure definitions here use the fact that the [`height`] field
//! appears in the fourth word of a box node.
//!
//! ## §1166
//!
//! An array [`page_so_far`] records the heights and depths of everything
//! on the current page. This array contains six [`scaled`] numbers, like the
//! similar arrays already considered in [`line_break`] and [`vert_break`]; and it
//! also contains [`page_goal`] and [`page_depth`], since these values are
//! all accessible to the user via [`set_page_dimen`] commands. The
//! value of `page_so_far[1]` is also called [`page_total`].  The stretch
//! and shrink components of the `\skip` corrections for each insertion are
//! included in [`page_so_far`], but the natural space components of these
//! corrections are not, since they have been subtracted from [`page_goal`].
//!
//! The variable [`page_depth`] records the depth of the current page; it has been
//! adjusted so that it is at most [`page_max_depth`]. The variable
//! [`last_glue`] points to the glue specification of the most recent node
//! contributed from the contribution list, if this was a glue node; otherwise
//! `last_glue=max_halfword`. (If the contribution list is nonempty,
//! however, the value of [`last_glue`] is not necessarily accurate.)
//! The variables [`last_penalty`], [`last_kern`], and [`last_node_type`]
//! are similar.  And
//! finally, [`insert_penalties`] holds the sum of the penalties associated with
//! all split and floating insertions.
//!
//! ## §1172
//!
//! Pages are built by appending nodes to the current list in TeX’s
//! vertical mode, which is at the outermost level of the semantic nest. This
//! vlist is split into two parts; the “current page” that we have been
//! talking so much about already, and the “contribution list” that receives
//! new nodes as they are created.  The current page contains everything that
//! the page builder has accounted for in its data structures, as described
//! above, while the contribution list contains other things that have been
//! generated by other parts of TeX but have not yet been
//! seen by the page builder.
//! The contribution list starts at [`link(contrib_head)`], and it ends at the
//! current node in TeX’s vertical mode.
//!
//! When TeX has appended new material in vertical mode, it calls the procedure
//! [`build_page`], which tries to catch up by moving nodes from the contribution
//! list to the current page. This procedure will succeed in its goal of
//! emptying the contribution list, unless a page break is discovered, i.e.,
//! unless the current page has grown to the point where the optimum next
//! page break has been determined. In the latter case, the nodes after the
//! optimum break will go back onto the contribution list, and control will
//! effectively pass to the user’s output routine.
//!
//! We make `type(page_head)=glue_node`, so that an initial glue node on
//! the current page will not be considered a valid breakpoint.
//!
//! ## §1173
//!
//! The global variable [`output_active`] is true during the time the
//! user’s output routine is driving TeX.
//!
//! ## §1175
//!
//! The page builder is ready to start a fresh page if we initialize
//! the following state variables. (However, the page insertion list is initialized
//! elsewhere.)
//!
//! ## §1181
//!
//! The code here is an example of a many-way switch into routines that
//! merge together in different places. Some people call this unstructured
//! programming, but the author doesn’t see much wrong with it, as long as
//! the various labels have a well-understood meaning.
//!
//! ## §1184
//!
//! The title of this section is already so long, it seems best to avoid
//! making it more accurate but still longer, by mentioning the fact that a
//! kern node at the end of the contribution list will not be contributed until
//! we know its successor.
//!
//! ## §1193
//!
//! We take note of the value of `\skip` `n` and the height plus depth
//! of `\box` `n` only when the first `\insert` `n` node is
//! encountered for a new page. A user who changes the contents of `\box` `n`
//! after that first `\insert` `n` had better be either extremely careful
//! or extremely lucky, or both.
//!
//! ## §1194
//!
//! Here is the code that will split a long footnote between pages, in an
//! emergency. The current situation deserves to be recapitulated: Node `p`
//! is an insertion into box `n`; the insertion will not fit, in its entirety,
//! either because it would make the total contents of box `n` greater than
//! `\dimen` `n`, or because it would make the incremental amount of growth
//! `h` greater than the available space `delta`, or both. (This amount `h` has
//! been weighted by the insertion scaling factor, i.e., by `\count` `n`
//! over 1000.) Now we will choose the best way to break the vlist of the
//! insertion, using the same criteria as in the `\vsplit` operation.
//!
//! ## §1198
//!
//! As the page is finally being prepared for output,
//! pointer `p` runs through the vlist, with [`prev_p`] trailing behind;
//! pointer `q` is the tail of a list of insertions that
//! are being held over for a subsequent page.
//!
//! ## §1201
//!
//! When the following code is executed, the current page runs from node
//! [`link(page_head)`] to node [`prev_p`], and the nodes from `p` to [`page_tail`]
//! are to be placed back at the front of the contribution list. Furthermore
//! the heldover insertions appear in a list from [`link(hold_head)`] to `q`; we
//! will put them into the current page list for safekeeping while the user’s
//! output routine is active.  We might have `q=hold_head`; and `p=null` if
//! and only if `prev_p=page_tail`. Error messages are suppressed within
//! [`vpackage`], since the box might appear to be overfull or underfull simply
//! because the stretch and shrink from the `\skip` registers for inserts
//! are not actually present in the box.
//!
//! ## §1202
//!
//! If many insertions are supposed to go into the same box, we want to know
//! the position of the last node in that box, so that we don’t need to waste time
//! when linking further information into it. The [`last_ins_ptr`] fields of the
//! page insertion nodes are therefore used for this purpose during the
//! packaging phase.
//!
//! ## §1204
//!
//! We will set `best_ins_ptr:=null` and package the box corresponding to
//! insertion node `r`, just after making the final insertion into that box.
//! If this final insertion is ‘[`split_up`]’, the remainder after splitting
//! and pruning (if any) will be carried over to the next page.
//!
//! ## §1207
//!
//! The list of heldover insertions, running from [`link(page_head)`] to
//! [`page_tail`], must be moved to the contribution list when the user has
//! specified no output routine.
//!
//! ## §1210
//!
//! When the user’s output routine finishes, it has constructed a vlist
//! in internal vertical mode, and TeX will do the following:
//!
//! [`best_ins_ptr(r)`]: crate::memory::Memory::best_ins_ptr
//! [`best_page_break`]: field@crate::page::PageBuilder::best_page_break
//! [`best_place`]: field@crate::paragraph::LineBreaker::best_place
//! [`best_size`]: field@crate::page::PageBuilder::best_size
//! [`box_there`]: crate::page::BOX_THERE
//! [`broken_ins(r)`]: crate::memory::Memory::broken_ins
//! [`broken_ptr(r)`]: crate::memory::Memory::broken_ptr
//! [`build_page`]: crate::Tex::build_page
//! [`empty`]: crate::config::EMPTY
//! [`height`]: crate::memory::Memory::height
//! [`height(r)`]: crate::memory::Memory::height
//! [`ins_node`]: crate::memory::nodes::INS_NODE
//! [`insert_penalties`]: field@crate::page::PageBuilder::insert_penalties
//! [`inserts_only`]: crate::page::INSERTS_ONLY
//! [`last_glue`]: field@crate::page::PageBuilder::last_glue
//! [`last_ins_ptr`]: crate::memory::Memory::last_ins_ptr
//! [`last_ins_ptr(r)`]: crate::memory::Memory::last_ins_ptr
//! [`last_kern`]: field@crate::page::PageBuilder::last_kern
//! [`last_node_type`]: field@crate::page::PageBuilder::last_node_type
//! [`last_penalty`]: field@crate::page::PageBuilder::last_penalty
//! [`least_page_cost`]: field@crate::page::PageBuilder::least_page_cost
//! [`line_break`]: crate::Tex::line_break
//! [`link(contrib_head)`]: crate::memory::Memory::link
//! [`link(hold_head)`]: crate::memory::Memory::link
//! [`link(page_head)`]: crate::memory::Memory::link
//! [`max_depth`]: crate::equivalents::Equivalents::max_depth
//! [`output_active`]: field@crate::page::PageBuilder::output_active
//! [`page_contents`]: field@crate::page::PageBuilder::page_contents
//! [`page_depth`]: crate::page::PageBuilder::page_depth
//! [`page_goal`]: crate::page::PageBuilder::page_goal
//! [`page_max_depth`]: field@crate::page::PageBuilder::page_max_depth
//! [`page_so_far`]: field@crate::page::PageBuilder::page_so_far
//! [`page_tail`]: field@crate::page::PageBuilder::page_tail
//! [`page_total`]: crate::page::PageBuilder::page_total
//! [`prev_p`]: field@crate::paragraph::LineBreaker::prev_p
//! [`scaled`]: crate::arith::Scaled
//! [`set_page_dimen`]: crate::commands::SET_PAGE_DIMEN
//! [`split_up`]: crate::page::SPLIT_UP
//! [`subtype`]: crate::memory::Memory::subtype
//! [`subtype(page_ins_head)= qi(255)`]: crate::memory::Memory::subtype
//! [`type`]: crate::memory::Memory::type_
//! [`vert_break`]: crate::Tex::vert_break
//! [`vpackage`]: crate::Tex::vpackage
//! [`vsize`]: crate::equivalents::Equivalents::vsize
//! [`vsplit`]: crate::Tex::vsplit

use crate::Tex;
use crate::config::EMPTY;
use crate::strings::StrNumber;
use crate::arith::{INF_BAD, Scaled, badness};
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::{Memory, Pointer};
use crate::memory::nodes::*;
use crate::modes::SemanticNest;
use crate::equivalents::TOP_SKIP_CODE;
use crate::equivalents::groups::OUTPUT_GROUP;
use crate::input::OUTPUT_TEXT;
use crate::build::pack::{ADDITIONAL, EXACTLY};
use crate::etex::MARK_VAL;
use pascal_rt::boxed;

pub mod split;

/// [`page_contents`] when a box or rule has been contributed.
///
/// §1164
///
/// [`page_contents`]: field@crate::page::PageBuilder::page_contents
pub const BOX_THERE: i32 = 2;

/// An insertion class that has not yet overflowed.
///
/// §1165
pub const INSERTING: Type = Type(0);

/// [`page_contents`] when an insert node has been contributed, but no boxes.
///
/// §1164
///
/// [`page_contents`]: field@crate::page::PageBuilder::page_contents
pub const INSERTS_ONLY: i32 = 1;

/// Number of words for a page insertion node.
///
/// §1165
pub const PAGE_INS_NODE_SIZE: i32 = 4;

/// An overflowed insertion class.
///
/// §1165
pub const SPLIT_UP: Type = Type(1);

/// The page builder.
pub struct PageBuilder {
    /// Height of the best box, without stretching or shrinking.
    ///
    /// §1155
    pub best_height_plus_depth: Scaled,
    /// The final node on the current page.
    ///
    /// §1164
    pub page_tail: Pointer,
    /// What is on the current page so far?
    ///
    /// §1164
    pub page_contents: i32,
    /// Maximum box depth on page being built.
    ///
    /// §1164
    pub page_max_depth: Scaled,
    /// Break here to get the best page known so far.
    ///
    /// §1164
    pub best_page_break: Pointer,
    /// The score for this currently best page.
    ///
    /// §1164
    pub least_page_cost: i32,
    /// Its [`page_goal`].
    ///
    /// §1164
    ///
    /// [`page_goal`]: crate::page::PageBuilder::page_goal
    pub best_size: Scaled,
    /// Height and glue of the current page.
    ///
    /// §1166
    pub page_so_far: Box<[Scaled]>,
    /// Used to implement `\lastskip`.
    ///
    /// §1166
    pub last_glue: Pointer,
    /// Used to implement `\lastpenalty`.
    ///
    /// §1166
    pub last_penalty: i32,
    /// Used to implement `\lastkern`.
    ///
    /// §1166
    pub last_kern: Scaled,
    /// Used to implement `\lastnodetype`.
    ///
    /// §1166
    pub last_node_type: i32,
    /// Sum of the penalties for insertions that were held over.
    ///
    /// §1166
    pub insert_penalties: i32,
    /// Are we in the midst of an output routine?
    ///
    /// §1173
    pub output_active: bool,
}

impl Default for PageBuilder {
    fn default() -> Self {
        PageBuilder {
            best_height_plus_depth: Scaled(0),
            page_tail: Pointer(0),
            page_contents: 0,
            page_max_depth: Scaled(0),
            best_page_break: Pointer(0),
            least_page_cost: 0,
            best_size: Scaled(0),
            page_so_far: boxed(8),
            last_glue: Pointer(0),
            last_penalty: 0,
            last_kern: Scaled(0),
            last_node_type: 0,
            insert_penalties: 0,
            output_active: false,
        }
    }
}

impl Memory {
    /// An insertion for this class will break here if anywhere.
    ///
    /// §1165
    pub fn broken_ptr(&self, p: Pointer) -> Pointer {
        self.link(p + 1)
    }

    /// An insertion for this class will break here if anywhere.
    ///
    /// §1165
    pub fn set_broken_ptr(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 1, v);
    }

    /// This insertion might break at [`broken_ptr`].
    ///
    /// §1165
    ///
    /// [`broken_ptr`]: crate::memory::Memory::broken_ptr
    pub fn broken_ins(&self, p: Pointer) -> Pointer {
        Pointer(self.info(p + 1))
    }

    /// This insertion might break at [`broken_ptr`].
    ///
    /// §1165
    ///
    /// [`broken_ptr`]: crate::memory::Memory::broken_ptr
    pub fn set_broken_ins(&mut self, p: Pointer, v: Pointer) {
        self.set_info(p + 1, v.0);
    }

    /// The most recent insertion for this [`subtype`].
    ///
    /// §1165
    ///
    /// [`subtype`]: crate::memory::Memory::subtype
    pub fn last_ins_ptr(&self, p: Pointer) -> Pointer {
        self.link(p + 2)
    }

    /// The most recent insertion for this [`subtype`].
    ///
    /// §1165
    ///
    /// [`subtype`]: crate::memory::Memory::subtype
    pub fn set_last_ins_ptr(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 2, v);
    }

    /// The optimum most recent insertion.
    ///
    /// §1165
    pub fn best_ins_ptr(&self, p: Pointer) -> Pointer {
        Pointer(self.info(p + 2))
    }

    /// The optimum most recent insertion.
    ///
    /// §1165
    pub fn set_best_ins_ptr(&mut self, p: Pointer, v: Pointer) {
        self.set_info(p + 2, v.0);
    }
}

impl SemanticNest {
    /// Tail of the contribution list.
    ///
    /// §1179
    pub fn set_contrib_tail(&mut self, v: Pointer) {
        self.nest[0].tail_field = v;
    }
}

impl PageBuilder {
    /// Desired height of information on page being built.
    ///
    /// §1166
    pub fn page_goal(&self) -> Scaled {
        self.page_so_far[0]
    }

    /// Desired height of information on page being built.
    ///
    /// §1166
    pub fn set_page_goal(&mut self, v: Scaled) {
        self.page_so_far[0] = v;
    }

    /// Height of the current page.
    ///
    /// §1166
    pub fn page_total(&self) -> Scaled {
        self.page_so_far[1]
    }

    /// Height of the current page.
    ///
    /// §1166
    pub fn set_page_total(&mut self, v: Scaled) {
        self.page_so_far[1] = v;
    }

    /// Shrinkability of the current page.
    ///
    /// §1166
    pub fn page_shrink(&self) -> Scaled {
        self.page_so_far[6]
    }

    /// Shrinkability of the current page.
    ///
    /// §1166
    pub fn set_page_shrink(&mut self, v: Scaled) {
        self.page_so_far[6] = v;
    }

    /// Depth of the current page.
    ///
    /// §1166
    pub fn page_depth(&self) -> Scaled {
        self.page_so_far[7]
    }

    /// Depth of the current page.
    ///
    /// §1166
    pub fn set_page_depth(&mut self, v: Scaled) {
        self.page_so_far[7] = v;
    }
}

/// # The page builder
///
/// See [`page`](crate::page).
impl Tex {
    /// §1169
    pub fn print_totals(&mut self) {
        self.equivalents
            .print_scaled(self.page.page_total(), &mut self.printer, &mut self.strings);
        if self.page.page_so_far[2] != 0 {
            self.printer.print(319, &mut self.equivalents, &mut self.strings);
            self.equivalents
                .print_scaled(
                    self.page.page_so_far[2],
                    &mut self.printer,
                    &mut self.strings,
                );
            self.printer.print(347, &mut self.equivalents, &mut self.strings);
        }
        if self.page.page_so_far[3] != 0 {
            self.printer.print(319, &mut self.equivalents, &mut self.strings);
            self.equivalents
                .print_scaled(
                    self.page.page_so_far[3],
                    &mut self.printer,
                    &mut self.strings,
                );
            self.printer.print(318, &mut self.equivalents, &mut self.strings);
        }
        if self.page.page_so_far[4] != 0 {
            self.printer.print(319, &mut self.equivalents, &mut self.strings);
            self.equivalents
                .print_scaled(
                    self.page.page_so_far[4],
                    &mut self.printer,
                    &mut self.strings,
                );
            self.printer.print(1383, &mut self.equivalents, &mut self.strings);
        }
        if self.page.page_so_far[5] != 0 {
            self.printer.print(319, &mut self.equivalents, &mut self.strings);
            self.equivalents
                .print_scaled(
                    self.page.page_so_far[5],
                    &mut self.printer,
                    &mut self.strings,
                );
            self.printer.print(1384, &mut self.equivalents, &mut self.strings);
        }
        if self.page.page_shrink() != 0 {
            self.printer.print(320, &mut self.equivalents, &mut self.strings);
            self.equivalents
                .print_scaled(
                    self.page.page_shrink(),
                    &mut self.printer,
                    &mut self.strings,
                );
        }
    }

    /// Here is a procedure that is called when the [`page_contents`] is changing
    /// from [`empty`] to [`inserts_only`] or [`box_there`].
    ///
    /// §1171
    ///
    /// [`box_there`]: crate::page::BOX_THERE
    /// [`empty`]: crate::config::EMPTY
    /// [`inserts_only`]: crate::page::INSERTS_ONLY
    /// [`page_contents`]: field@crate::page::PageBuilder::page_contents
    pub fn freeze_page_specs(&mut self, mut s: i32) {
        self.page.page_contents = s;
        self.page.set_page_goal(self.equivalents.vsize());
        self.page.page_max_depth = self.equivalents.max_depth();
        self.page.set_page_depth(Scaled(0));
        self.page.page_so_far[1] = Scaled(0);
        self.page.page_so_far[2] = Scaled(0);
        self.page.page_so_far[3] = Scaled(0);
        self.page.page_so_far[4] = Scaled(0);
        self.page.page_so_far[5] = Scaled(0);
        self.page.page_so_far[6] = Scaled(0);
        self.page.least_page_cost = 1073741823;
        if self.equivalents.tracing_pages() > 0 {
            self.equivalents.begin_diagnostic(&mut self.errors, &mut self.printer);
            self.printer
                .print_nl(StrNumber(1392), &mut self.equivalents, &mut self.strings);
            self.equivalents
                .print_scaled(
                    self.page.page_goal(),
                    &mut self.printer,
                    &mut self.strings,
                );
            self.printer.print(1393, &mut self.equivalents, &mut self.strings);
            self.equivalents
                .print_scaled(
                    self.page.page_max_depth,
                    &mut self.printer,
                    &mut self.strings,
                );
            self.equivalents.end_diagnostic(false, &mut self.printer, &mut self.strings);
        }
    }

    /// At certain times box 255 is supposed to be void (i.e., `null`),
    /// or an insertion box is supposed to be ready to accept a vertical list.
    /// If not, an error message is printed, and the following subroutine
    /// flushes the unwanted contents, reporting them to the user.
    ///
    /// §1176
    pub fn box_error(&mut self, mut n: i32) -> Result<(), Exit> {
        self.error()?;
        self.equivalents.begin_diagnostic(&mut self.errors, &mut self.printer);
        self.printer.print_nl(StrNumber(987), &mut self.equivalents, &mut self.strings);
        self.show_box(self.equivalents.box_(n))?;
        self.equivalents.end_diagnostic(true, &mut self.printer, &mut self.strings);
        self.memory.flush_node_list(self.equivalents.box_(n))?;
        self.equivalents.set_box(n, Pointer(0));
        Ok(())
    }

    /// The following procedure guarantees that a given box register
    /// does not contain an `\hbox`.
    ///
    /// §1177
    pub fn ensure_vbox(&mut self, mut n: i32) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        p = self.equivalents.box_(n);
        if p != 0 {
            if self.memory.type_(p) == HLIST_NODE {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(1394, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 3;
                self.errors.help_line[2] = StrNumber(1395);
                self.errors.help_line[1] = StrNumber(1396);
                self.errors.help_line[0] = StrNumber(1397);
                self.box_error(n)?;
            }
        }
        Ok(())
    }

    /// When the page builder has looked at as much material as could appear before
    /// the next page break, it makes its decision. The break that gave minimum
    /// badness will be used to put a completed “page” into box 255, with insertions
    /// appended to their other boxes.
    ///
    /// We also set the values of [`top_mark`], [`first_mark`], and [`bot_mark`]. The
    /// program uses the fact that `bot_mark<>null` implies `first_mark<>null`;
    /// it also knows that `bot_mark=null` implies `top_mark=first_mark=null`.
    ///
    /// The `fire_up` subroutine prepares to output the current page at the best
    /// place; then it fires up the user’s output routine, if there is one,
    /// or it simply ships out the page. There is one parameter, `c`, which represents
    /// the node that was being contributed to the page when the decision to
    /// force an output was made.
    ///
    /// §1196
    ///
    /// [`bot_mark`]: crate::input::expand::Expansion::bot_mark
    /// [`first_mark`]: crate::input::expand::Expansion::first_mark
    /// [`top_mark`]: crate::input::expand::Expansion::top_mark
    pub fn fire_up(&mut self, mut c: Pointer) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut prev_p: Pointer = Pointer(0);
        let mut n: i32 = 0;
        let mut wait: bool = false;
        let mut save_vbadness: i32 = 0;
        let mut save_vfuzz: Scaled = Scaled(0);
        let mut save_split_top_skip: Pointer = Pointer(0);
        if self.memory.type_(self.page.best_page_break) == PENALTY_NODE {
            self.geq_word_define(
                Pointer(629057),
                self.memory.penalty(self.page.best_page_break),
            )?;
            self.memory.set_penalty(self.page.best_page_break, INF_PENALTY);
        } else {
            self.geq_word_define(Pointer(629057), INF_PENALTY)?;
        };
        if self.etex.sa_mark() != 0 {
            if self.etex.do_marks(1, 0, self.etex.sa_mark(), &mut self.memory) {
                self.etex.set_sa_mark(Pointer(0));
            }
        }
        if self.expansion.bot_mark() != 0 {
            if self.expansion.top_mark() != 0 {
                self.memory.delete_token_ref(Pointer(self.expansion.top_mark()));
            }
            self.expansion.set_top_mark(self.expansion.bot_mark());
            self.memory
                .set_token_ref_count(
                    self.expansion.top_mark(),
                    self.memory.token_ref_count(self.expansion.top_mark()) + 1,
                );
            self.memory.delete_token_ref(Pointer(self.expansion.first_mark()));
            self.expansion.set_first_mark(0);
        }
        if c == self.page.best_page_break {
            self.page.best_page_break = Pointer(0);
        }
        if self.equivalents.box_(255) != 0 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(347, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_esc(StrNumber(424), &mut self.equivalents, &mut self.strings);
            self.printer.print(1407, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = StrNumber(1408);
            self.errors.help_line[0] = StrNumber(1397);
            self.box_error(255)?;
        }
        self.page.insert_penalties = 0;
        save_split_top_skip = self.equivalents.split_top_skip();
        if self.equivalents.holding_inserts() <= 0 {
            r = self.memory.link(Pointer(4999999));
            while r != 4999999 {
                if self.memory.best_ins_ptr(r) != 0 {
                    n = self.memory.subtype(r);
                    self.ensure_vbox(n)?;
                    if self.equivalents.box_(n) == 0 {
                        let t0 = self.new_null_box()?;
                        self.equivalents.set_box(n, t0);
                    }
                    p = self.equivalents.box_(n) + LIST_OFFSET;
                    while self.memory.link(p) != 0 {
                        p = self.memory.link(p);
                    }
                    self.memory.set_last_ins_ptr(r, p);
                }
                r = self.memory.link(r);
            }
        }
        q = Pointer(4999995);
        self.memory.set_link(q, Pointer(0));
        prev_p = Pointer(4999997);
        p = self.memory.link(prev_p);
        while p != self.page.best_page_break {
            if self.memory.type_(p) == INS_NODE {
                if self.equivalents.holding_inserts() <= 0 {
                    r = self.memory.link(Pointer(4999999));
                    while self.memory.subtype(r) != self.memory.subtype(p) {
                        r = self.memory.link(r);
                    }
                    if self.memory.best_ins_ptr(r) == 0 {
                        wait = true;
                    } else {
                        wait = false;
                        s = self.memory.last_ins_ptr(r);
                        self.memory.set_link(s, self.memory.ins_ptr(p));
                        if self.memory.best_ins_ptr(r) == p {
                            if self.memory.type_(r) == SPLIT_UP {
                                if self.memory.broken_ins(r) == p
                                    && self.memory.broken_ptr(r) != 0
                                {
                                    while self.memory.link(s) != self.memory.broken_ptr(r) {
                                        s = self.memory.link(s);
                                    }
                                    self.memory.set_link(s, Pointer(0));
                                    self.equivalents
                                        .set_split_top_skip(self.memory.split_top_ptr(p));
                                    let t1 = self
                                        .prune_page_top(self.memory.broken_ptr(r), false)?;
                                    self.memory.set_ins_ptr(p, t1);
                                    if self.memory.ins_ptr(p) != 0 {
                                        self.memory.temp_ptr = self
                                            .vpackage(
                                                self.memory.ins_ptr(p),
                                                Scaled(0),
                                                ADDITIONAL,
                                                Scaled(1073741823),
                                            )?;
                                        self.memory
                                            .set_height(
                                                p,
                                                self.memory.height(self.memory.temp_ptr)
                                                    + self.memory.depth(self.memory.temp_ptr),
                                            );
                                        self.memory.free_node(self.memory.temp_ptr, BOX_NODE_SIZE);
                                        wait = true;
                                    }
                                }
                            }
                            self.memory.set_best_ins_ptr(r, Pointer(0));
                            n = self.memory.subtype(r);
                            self.memory.temp_ptr = self
                                .memory
                                .list_ptr(self.equivalents.box_(n));
                            self.memory
                                .free_node(self.equivalents.box_(n), BOX_NODE_SIZE);
                            let t2 = self
                                .vpackage(
                                    self.memory.temp_ptr,
                                    Scaled(0),
                                    ADDITIONAL,
                                    Scaled(1073741823),
                                )?;
                            self.equivalents.set_box(n, t2);
                        } else {
                            while self.memory.link(s) != 0 {
                                s = self.memory.link(s);
                            }
                            self.memory.set_last_ins_ptr(r, s);
                        };
                    };
                    self.memory.set_link(prev_p, self.memory.link(p));
                    self.memory.set_link(p, Pointer(0));
                    if wait {
                        self.memory.set_link(q, p);
                        q = p;
                        self.page.insert_penalties += 1;
                    } else {
                        self.memory.delete_glue_ref(self.memory.split_top_ptr(p));
                        self.memory.free_node(p, INS_NODE_SIZE);
                    };
                    p = prev_p;
                }
            } else if self.memory.type_(p) == MARK_NODE {
                if self.memory.mark_class(p) != 0 {
                    self.find_sa_element(MARK_VAL, self.memory.mark_class(p), true)?;
                    if self.memory.sa_first_mark(self.etex.cur_ptr) == 0 {
                        self.memory
                            .set_sa_first_mark(
                                self.etex.cur_ptr,
                                self.memory.mark_ptr(p),
                            );
                        self.memory
                            .set_token_ref_count(
                                self.memory.mark_ptr(p),
                                self.memory.token_ref_count(self.memory.mark_ptr(p)) + 1,
                            );
                    }
                    if self.memory.sa_bot_mark(self.etex.cur_ptr) != 0 {
                        self.memory
                            .delete_token_ref(
                                Pointer(self.memory.sa_bot_mark(self.etex.cur_ptr)),
                            );
                    }
                    self.memory
                        .set_sa_bot_mark(self.etex.cur_ptr, self.memory.mark_ptr(p));
                    self.memory
                        .set_token_ref_count(
                            self.memory.mark_ptr(p),
                            self.memory.token_ref_count(self.memory.mark_ptr(p)) + 1,
                        );
                } else {
                    if self.expansion.first_mark() == 0 {
                        self.expansion.set_first_mark(self.memory.mark_ptr(p));
                        self.memory
                            .set_token_ref_count(
                                self.expansion.first_mark(),
                                self.memory.token_ref_count(self.expansion.first_mark()) + 1,
                            );
                    }
                    if self.expansion.bot_mark() != 0 {
                        self.memory.delete_token_ref(Pointer(self.expansion.bot_mark()));
                    }
                    self.expansion.set_bot_mark(self.memory.mark_ptr(p));
                    self.memory
                        .set_token_ref_count(
                            self.expansion.bot_mark(),
                            self.memory.token_ref_count(self.expansion.bot_mark()) + 1,
                        );
                };
            }
            prev_p = p;
            p = self.memory.link(prev_p);
        }
        self.equivalents.set_split_top_skip(save_split_top_skip);
        if p != 0 {
            if self.memory.link(Pointer(4999998)) == 0 {
                if self.modes.nest_ptr == 0 {
                    self.modes.set_tail(self.page.page_tail);
                } else {
                    self.modes.set_contrib_tail(self.page.page_tail);
                };
            }
            self.memory
                .set_link(self.page.page_tail, self.memory.link(Pointer(4999998)));
            self.memory.set_link(Pointer(4999998), p);
            self.memory.set_link(prev_p, Pointer(0));
        }
        save_vbadness = self.equivalents.vbadness();
        self.equivalents.set_vbadness(INF_BAD);
        save_vfuzz = self.equivalents.vfuzz();
        self.equivalents.set_vfuzz(Scaled(1073741823));
        let t3 = self
            .vpackage(
                self.memory.link(Pointer(4999997)),
                self.page.best_size,
                EXACTLY,
                self.page.page_max_depth,
            )?;
        self.equivalents.set_box(255, t3);
        self.equivalents.set_vbadness(save_vbadness);
        self.equivalents.set_vfuzz(save_vfuzz);
        if self.page.last_glue != 268435455 {
            self.memory.delete_glue_ref(self.page.last_glue);
        }
        self.page.page_contents = EMPTY;
        self.page.page_tail = Pointer(4999997);
        self.memory.set_link(Pointer(4999997), Pointer(0));
        self.page.last_glue = Pointer(268435455);
        self.page.last_penalty = 0;
        self.page.last_kern = Scaled(0);
        self.page.last_node_type = -1;
        self.page.set_page_depth(Scaled(0));
        self.page.page_max_depth = Scaled(0);
        if q != 4999995 {
            self.memory.set_link(Pointer(4999997), self.memory.link(Pointer(4999995)));
            self.page.page_tail = q;
        }
        r = self.memory.link(Pointer(4999999));
        while r != 4999999 {
            q = self.memory.link(r);
            self.memory.free_node(r, PAGE_INS_NODE_SIZE);
            r = q;
        }
        self.memory.set_link(Pointer(4999999), Pointer(4999999));
        if self.etex.sa_mark() != 0 {
            if self.etex.do_marks(2, 0, self.etex.sa_mark(), &mut self.memory) {
                self.etex.set_sa_mark(Pointer(0));
            }
        }
        if self.expansion.top_mark() != 0 && self.expansion.first_mark() == 0 {
            self.expansion.set_first_mark(self.expansion.top_mark());
            self.memory
                .set_token_ref_count(
                    self.expansion.top_mark(),
                    self.memory.token_ref_count(self.expansion.top_mark()) + 1,
                );
        }
        if self.equivalents.output_routine() != 0 {
            if self.dvi.dead_cycles >= self.equivalents.max_dead_cycles() {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(1409, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        self.dvi.dead_cycles,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print(1410, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 3;
                self.errors.help_line[2] = StrNumber(1411);
                self.errors.help_line[1] = StrNumber(1412);
                self.errors.help_line[0] = StrNumber(1413);
                self.error()?;
            } else {
                self.page.output_active = true;
                self.dvi.dead_cycles += 1;
                self.push_nest()?;
                self.modes.set_mode(-1);
                self.modes.set_prev_depth(self.equivalents.pdf_ignored_dimen());
                self.modes.set_mode_line(-self.input.line);
                self.begin_token_list(
                    Pointer(self.equivalents.output_routine()),
                    OUTPUT_TEXT,
                )?;
                self.new_save_level(OUTPUT_GROUP)?;
                self.normal_paragraph()?;
                self.scan_left_brace()?;
                return Ok(());
            };
        }
        if self.memory.link(Pointer(4999997)) != 0 {
            if self.memory.link(Pointer(4999998)) == 0 {
                if self.modes.nest_ptr == 0 {
                    self.modes.set_tail(self.page.page_tail);
                } else {
                    self.modes.set_contrib_tail(self.page.page_tail);
                };
            } else {
                self.memory
                    .set_link(self.page.page_tail, self.memory.link(Pointer(4999998)));
            };
            self.memory.set_link(Pointer(4999998), self.memory.link(Pointer(4999997)));
            self.memory.set_link(Pointer(4999997), Pointer(0));
            self.page.page_tail = Pointer(4999997);
        }
        self.memory.flush_node_list(self.etex.page_disc())?;
        self.etex.set_page_disc(Pointer(0));
        self.ship_out(self.equivalents.box_(255))?;
        self.equivalents.set_box(255, Pointer(0));
        Ok(())
    }

    /// Append contributions to the current page.
    ///
    /// TeX is not always in vertical mode at the time `build_page`
    /// is called; the current mode reflects what TeX should return to, after
    /// the contribution list has been emptied. A call on `build_page` should
    /// be immediately followed by ‘`goto big_switch`’, which is TeX’s central
    /// control point.
    ///
    /// §1178
    pub fn build_page(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut b: i32 = 0;
        let mut c: i32 = 0;
        let mut pi: i32 = 0;
        let mut n: i32 = 0;
        let mut delta: Scaled = Scaled(0);
        let mut h: Scaled = Scaled(0);
        let mut w: Scaled = Scaled(0);
        if self.memory.link(Pointer(4999998)) == 0 || self.page.output_active {
            return Ok(());
        }
        loop {
            'l30: {
                'l31: {
                    'l80: {
                        'l90: {
                            'l22_loop: loop {
                                p = self.memory.link(Pointer(4999998));
                                if self.page.last_glue != 268435455 {
                                    self.memory.delete_glue_ref(self.page.last_glue);
                                }
                                self.page.last_penalty = 0;
                                self.page.last_kern = Scaled(0);
                                self.page.last_node_type = self.memory.type_(p).0 + 1;
                                if self.memory.type_(p) == GLUE_NODE {
                                    self.page.last_glue = self.memory.llink(p);
                                    self.memory
                                        .set_glue_ref_count(
                                            self.page.last_glue,
                                            self.memory.glue_ref_count(self.page.last_glue) + 1,
                                        );
                                } else {
                                    self.page.last_glue = Pointer(268435455);
                                    if self.memory.type_(p) == PENALTY_NODE {
                                        self.page.last_penalty = self.memory.penalty(p);
                                    } else if self.memory.type_(p) == KERN_NODE {
                                        self.page.last_kern = self.memory.width(p);
                                    }
                                };
                                match self.memory.type_(p) {
                                    HLIST_NODE | VLIST_NODE | RULE_NODE => {
                                        if self.page.page_contents < BOX_THERE {
                                            if self.page.page_contents == EMPTY {
                                                self.freeze_page_specs(BOX_THERE);
                                            } else {
                                                self.page.page_contents = BOX_THERE;
                                            };
                                            q = self.new_skip_param(TOP_SKIP_CODE)?;
                                            if self.memory.width(self.memory.temp_ptr)
                                                > self.memory.height(p)
                                            {
                                                self.memory
                                                    .set_width(
                                                        self.memory.temp_ptr,
                                                        self.memory.width(self.memory.temp_ptr)
                                                            - self.memory.height(p),
                                                    );
                                            } else {
                                                self.memory.set_width(self.memory.temp_ptr, Scaled(0));
                                            };
                                            self.memory.set_link(q, p);
                                            self.memory.set_link(Pointer(4999998), q);
                                            continue 'l22_loop;
                                        } else {
                                            self.page
                                                .set_page_total(
                                                    self.page.page_total() + self.page.page_depth()
                                                        + self.memory.height(p),
                                                );
                                            self.page.set_page_depth(self.memory.depth(p));
                                            break 'l80;
                                        };
                                    }
                                    WHATSIT_NODE => {
                                        if self.page.page_contents < BOX_THERE
                                            && (self.memory.subtype(p) == 37
                                                || self.memory.subtype(p) == 38)
                                        {
                                            self.printer
                                                .print(1362, &mut self.equivalents, &mut self.strings);
                                            break 'l31;
                                        } else {
                                            if self.memory.subtype(p) == 12
                                                || self.memory.subtype(p) == 14
                                            {
                                                self.page
                                                    .set_page_total(
                                                        self.page.page_total() + self.page.page_depth()
                                                            + self.memory.pdf_height(p),
                                                    );
                                                self.page.set_page_depth(self.memory.pdf_depth(p));
                                            }
                                            break 'l80;
                                        };
                                    }
                                    GLUE_NODE => {
                                        if self.page.page_contents < BOX_THERE {
                                            break 'l31;
                                        } else if self.memory.precedes_break(self.page.page_tail) {
                                            pi = 0;
                                        } else {
                                            break 'l90;
                                        };
                                    }
                                    KERN_NODE => {
                                        if self.page.page_contents < BOX_THERE {
                                            break 'l31;
                                        } else if self.memory.link(p) == 0 {
                                            return Ok(());
                                        } else if self.memory.type_(self.memory.link(p))
                                            == GLUE_NODE
                                        {
                                            pi = 0;
                                        } else {
                                            break 'l90;
                                        };
                                    }
                                    PENALTY_NODE => {
                                        if self.page.page_contents < BOX_THERE {
                                            break 'l31;
                                        } else {
                                            pi = self.memory.penalty(p);
                                        };
                                    }
                                    MARK_NODE => {
                                        break 'l80;
                                    }
                                    INS_NODE => {
                                        if self.page.page_contents == EMPTY {
                                            self.freeze_page_specs(INSERTS_ONLY);
                                        }
                                        n = self.memory.subtype(p);
                                        r = Pointer(4999999);
                                        while n >= self.memory.subtype(self.memory.link(r)) {
                                            r = self.memory.link(r);
                                        }
                                        n = n;
                                        if self.memory.subtype(r) != n {
                                            q = self.get_node(PAGE_INS_NODE_SIZE)?;
                                            self.memory.set_link(q, self.memory.link(r));
                                            self.memory.set_link(r, q);
                                            r = q;
                                            self.memory.set_subtype(r, n);
                                            self.memory.set_type(r, INSERTING);
                                            self.ensure_vbox(n)?;
                                            if self.equivalents.box_(n) == 0 {
                                                self.memory.set_height(r, Scaled(0));
                                            } else {
                                                self.memory
                                                    .set_height(
                                                        r,
                                                        self.memory.height(self.equivalents.box_(n))
                                                            + self.memory.depth(self.equivalents.box_(n)),
                                                    );
                                            };
                                            self.memory.set_best_ins_ptr(r, Pointer(0));
                                            q = Pointer(self.equivalents.skip(n));
                                            if self.equivalents.count(n) == 1000 {
                                                h = self.memory.height(r);
                                            } else {
                                                h = self.arith.x_over_n(self.memory.height(r), 1000)
                                                    * self.equivalents.count(n);
                                            };
                                            self.page
                                                .set_page_goal(
                                                    self.page.page_goal() - h - self.memory.width(q),
                                                );
                                            self
                                                .page
                                                .page_so_far[(2 + self.memory.type_(q).0) as usize] = self
                                                .page
                                                .page_so_far[(2 + self.memory.type_(q).0) as usize]
                                                + self.memory.stretch(q);
                                            self.page
                                                .set_page_shrink(
                                                    self.page.page_shrink() + self.memory.shrink(q),
                                                );
                                            if self.memory.subtype(q) != NORMAL
                                                && self.memory.shrink(q) != 0
                                            {
                                                if self.errors.interaction == ERROR_STOP_MODE {}
                                                self.printer
                                                    .print_nl(
                                                        StrNumber(264),
                                                        &mut self.equivalents,
                                                        &mut self.strings,
                                                    );
                                                self.printer
                                                    .print(1402, &mut self.equivalents, &mut self.strings);
                                                self.printer
                                                    .print_esc(
                                                        StrNumber(407),
                                                        &mut self.equivalents,
                                                        &mut self.strings,
                                                    );
                                                self.printer
                                                    .print_int(n, &mut self.equivalents, &mut self.strings);
                                                self.errors.help_ptr = 3;
                                                self.errors.help_line[2] = StrNumber(1403);
                                                self.errors.help_line[1] = StrNumber(1404);
                                                self.errors.help_line[0] = StrNumber(1321);
                                                self.error()?;
                                            }
                                        }
                                        if self.memory.type_(r) == SPLIT_UP {
                                            self.page.insert_penalties += self.memory.float_cost(p);
                                        } else {
                                            self.memory.set_last_ins_ptr(r, p);
                                            delta = self.page.page_goal() - self.page.page_total()
                                                - self.page.page_depth() + self.page.page_shrink();
                                            if self.equivalents.count(n) == 1000 {
                                                h = self.memory.height(p);
                                            } else {
                                                h = self.arith.x_over_n(self.memory.height(p), 1000)
                                                    * self.equivalents.count(n);
                                            };
                                            if (h <= 0 || h <= delta)
                                                && (self.memory.height(p) + self.memory.height(r)).0
                                                    <= self.equivalents.dimen(n)
                                            {
                                                self.page.set_page_goal(self.page.page_goal() - h);
                                                self.memory
                                                    .set_height(
                                                        r,
                                                        self.memory.height(r) + self.memory.height(p),
                                                    );
                                            } else {
                                                if self.equivalents.count(n) <= 0 {
                                                    w = Scaled(1073741823);
                                                } else {
                                                    w = self.page.page_goal() - self.page.page_total()
                                                        - self.page.page_depth();
                                                    if self.equivalents.count(n) != 1000 {
                                                        w = self.arith.x_over_n(w, self.equivalents.count(n))
                                                            * 1000;
                                                    }
                                                };
                                                if w
                                                    > Scaled(self.equivalents.dimen(n)) - self.memory.height(r)
                                                {
                                                    w = Scaled(self.equivalents.dimen(n))
                                                        - self.memory.height(r);
                                                }
                                                q = self
                                                    .vert_break(
                                                        self.memory.ins_ptr(p),
                                                        w,
                                                        self.memory.depth(p),
                                                    )?;
                                                self.memory
                                                    .set_height(
                                                        r,
                                                        self.memory.height(r) + self.page.best_height_plus_depth,
                                                    );
                                                if self.equivalents.tracing_pages() > 0 {
                                                    self.equivalents
                                                        .begin_diagnostic(&mut self.errors, &mut self.printer);
                                                    self.printer
                                                        .print_nl(
                                                            StrNumber(1405),
                                                            &mut self.equivalents,
                                                            &mut self.strings,
                                                        );
                                                    self.printer
                                                        .print_int(n, &mut self.equivalents, &mut self.strings);
                                                    self.printer
                                                        .print(1406, &mut self.equivalents, &mut self.strings);
                                                    self.equivalents
                                                        .print_scaled(w, &mut self.printer, &mut self.strings);
                                                    self.printer
                                                        .print_char(44, &mut self.equivalents, &mut self.strings);
                                                    self.equivalents
                                                        .print_scaled(
                                                            self.page.best_height_plus_depth,
                                                            &mut self.printer,
                                                            &mut self.strings,
                                                        );
                                                    self.printer
                                                        .print(1334, &mut self.equivalents, &mut self.strings);
                                                    if q == 0 {
                                                        self.printer
                                                            .print_int(
                                                                EJECT_PENALTY,
                                                                &mut self.equivalents,
                                                                &mut self.strings,
                                                            );
                                                    } else if self.memory.type_(q) == PENALTY_NODE {
                                                        self.printer
                                                            .print_int(
                                                                self.memory.penalty(q),
                                                                &mut self.equivalents,
                                                                &mut self.strings,
                                                            );
                                                    } else {
                                                        self.printer
                                                            .print_char(48, &mut self.equivalents, &mut self.strings);
                                                    };
                                                    self.equivalents
                                                        .end_diagnostic(
                                                            false,
                                                            &mut self.printer,
                                                            &mut self.strings,
                                                        );
                                                }
                                                if self.equivalents.count(n) != 1000 {
                                                    self.page.best_height_plus_depth = self
                                                        .arith
                                                        .x_over_n(self.page.best_height_plus_depth, 1000)
                                                        * self.equivalents.count(n);
                                                }
                                                self.page
                                                    .set_page_goal(
                                                        self.page.page_goal() - self.page.best_height_plus_depth,
                                                    );
                                                self.memory.set_type(r, SPLIT_UP);
                                                self.memory.set_broken_ptr(r, q);
                                                self.memory.set_broken_ins(r, p);
                                                if q == 0 {
                                                    self.page.insert_penalties -= 10000;
                                                } else if self.memory.type_(q) == PENALTY_NODE {
                                                    self.page.insert_penalties += self.memory.penalty(q);
                                                }
                                            };
                                        };
                                        break 'l80;
                                    }
                                    _ => {
                                        return Err(Exit::Confusion(StrNumber(878)));
                                    }
                                };
                                if pi < INF_PENALTY {
                                    if self.page.page_total() < self.page.page_goal() {
                                        if self.page.page_so_far[3] != 0
                                            || self.page.page_so_far[4] != 0
                                            || self.page.page_so_far[5] != 0
                                        {
                                            b = 0;
                                        } else {
                                            b = badness(
                                                self.page.page_goal() - self.page.page_total(),
                                                self.page.page_so_far[2],
                                            );
                                        };
                                    } else if self.page.page_total() - self.page.page_goal()
                                        > self.page.page_shrink()
                                    {
                                        b = 1073741823;
                                    } else {
                                        b = badness(
                                            self.page.page_total() - self.page.page_goal(),
                                            self.page.page_shrink(),
                                        );
                                    };
                                    if b < 1073741823 {
                                        if pi <= EJECT_PENALTY {
                                            c = pi;
                                        } else if b < INF_BAD {
                                            c = b + pi + self.page.insert_penalties;
                                        } else {
                                            c = 100000;
                                        };
                                    } else {
                                        c = b;
                                    };
                                    if self.page.insert_penalties >= 10000 {
                                        c = 1073741823;
                                    }
                                    if self.equivalents.tracing_pages() > 0 {
                                        self.equivalents
                                            .begin_diagnostic(&mut self.errors, &mut self.printer);
                                        self.printer
                                            .print_nl(
                                                StrNumber(37),
                                                &mut self.equivalents,
                                                &mut self.strings,
                                            );
                                        self.printer
                                            .print(1330, &mut self.equivalents, &mut self.strings);
                                        self.print_totals();
                                        self.printer
                                            .print(1400, &mut self.equivalents, &mut self.strings);
                                        self.equivalents
                                            .print_scaled(
                                                self.page.page_goal(),
                                                &mut self.printer,
                                                &mut self.strings,
                                            );
                                        self.printer
                                            .print(1333, &mut self.equivalents, &mut self.strings);
                                        if b == 1073741823 {
                                            self.printer
                                                .print_char(42, &mut self.equivalents, &mut self.strings);
                                        } else {
                                            self.printer
                                                .print_int(b, &mut self.equivalents, &mut self.strings);
                                        };
                                        self.printer
                                            .print(1334, &mut self.equivalents, &mut self.strings);
                                        self.printer
                                            .print_int(pi, &mut self.equivalents, &mut self.strings);
                                        self.printer
                                            .print(1401, &mut self.equivalents, &mut self.strings);
                                        if c == 1073741823 {
                                            self.printer
                                                .print_char(42, &mut self.equivalents, &mut self.strings);
                                        } else {
                                            self.printer
                                                .print_int(c, &mut self.equivalents, &mut self.strings);
                                        };
                                        if c <= self.page.least_page_cost {
                                            self.printer
                                                .print_char(35, &mut self.equivalents, &mut self.strings);
                                        }
                                        self.equivalents
                                            .end_diagnostic(
                                                false,
                                                &mut self.printer,
                                                &mut self.strings,
                                            );
                                    }
                                    if c <= self.page.least_page_cost {
                                        self.page.best_page_break = p;
                                        self.page.best_size = self.page.page_goal();
                                        self.page.least_page_cost = c;
                                        r = self.memory.link(Pointer(4999999));
                                        while r != 4999999 {
                                            self.memory
                                                .set_best_ins_ptr(r, self.memory.last_ins_ptr(r));
                                            r = self.memory.link(r);
                                        }
                                    }
                                    if c == 1073741823 || pi <= EJECT_PENALTY {
                                        self.fire_up(p)?;
                                        if self.page.output_active {
                                            return Ok(());
                                        }
                                        break 'l30;
                                    }
                                }
                                if self.memory.type_(p) < GLUE_NODE
                                    || self.memory.type_(p) > KERN_NODE
                                {
                                    break 'l80;
                                }
                                break 'l22_loop;
                            };
                        };
                        if self.memory.type_(p) == KERN_NODE {
                            q = p;
                        } else {
                            q = self.memory.llink(p);
                            self
                                .page
                                .page_so_far[(2 + self.memory.type_(q).0) as usize] = self
                                .page
                                .page_so_far[(2 + self.memory.type_(q).0) as usize]
                                + self.memory.stretch(q);
                            self.page
                                .set_page_shrink(
                                    self.page.page_shrink() + self.memory.shrink(q),
                                );
                            if self.memory.subtype(q) != NORMAL
                                && self.memory.shrink(q) != 0
                            {
                                if self.errors.interaction == ERROR_STOP_MODE {}
                                self.printer
                                    .print_nl(
                                        StrNumber(264),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(1398, &mut self.equivalents, &mut self.strings);
                                self.errors.help_ptr = 4;
                                self.errors.help_line[3] = StrNumber(1399);
                                self.errors.help_line[2] = StrNumber(1368);
                                self.errors.help_line[1] = StrNumber(1369);
                                self.errors.help_line[0] = StrNumber(1321);
                                self.error()?;
                                r = self.new_spec(q)?;
                                self.memory.set_subtype(r, NORMAL);
                                self.memory.delete_glue_ref(q);
                                self.memory.set_llink(p, r);
                                q = r;
                            }
                        };
                        self.page
                            .set_page_total(
                                self.page.page_total() + self.page.page_depth()
                                    + self.memory.width(q),
                            );
                        self.page.set_page_depth(Scaled(0));
                    };
                    if self.page.page_depth() > self.page.page_max_depth {
                        self.page
                            .set_page_total(
                                self.page.page_total() + self.page.page_depth()
                                    - self.page.page_max_depth,
                            );
                        self.page.set_page_depth(self.page.page_max_depth);
                    }
                    self.memory.set_link(self.page.page_tail, p);
                    self.page.page_tail = p;
                    self.memory.set_link(Pointer(4999998), self.memory.link(p));
                    self.memory.set_link(p, Pointer(0));
                    break 'l30;
                };
                self.memory.set_link(Pointer(4999998), self.memory.link(p));
                self.memory.set_link(p, Pointer(0));
                if self.equivalents.saving_vdiscards() > 0 {
                    if self.etex.page_disc() == 0 {
                        self.etex.set_page_disc(p);
                    } else {
                        self.memory.set_link(self.etex.tail_page_disc(), p);
                    };
                    self.etex.set_tail_page_disc(p);
                } else {
                    self.memory.flush_node_list(p)?;
                };
            };
            if self.memory.link(Pointer(4999998)) == 0 {
                break;
            }
        };
        if self.modes.nest_ptr == 0 {
            self.modes.set_tail(Pointer(4999998));
        } else {
            self.modes.set_contrib_tail(Pointer(4999998));
        };
        Ok(())
    }
}
