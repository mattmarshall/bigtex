//! Alignment.
//!
//! Methods of [`Tex`]:
//!
//! - [`push_alignment`](crate::Tex::push_alignment): Alignment stack maintenance is handled by a pair of trivial routines called `push_alignment` and `pop_alignment`.
//! - [`get_preamble_token`](crate::Tex::get_preamble_token): The preamble is copied directly, except that `\tabskip` causes a change to the tabskip glue, thereby possibly expanding macros that immediately follow it.
//! - [`init_align`](crate::Tex::init_align): When `\halign` or `\valign` has been scanned in an appropriate mode, TeX calls `init_align`, whose task is to get everything off to a good start.
//! - [`init_span`](crate::Tex::init_span): The parameter to `init_span` is a pointer to the alignrecord where the next column or group of columns will begin.
//! - [`init_row`](crate::Tex::init_row): To start a row (i.e., a ‘row’ that rhymes with ‘dough’ but not with ‘bough’), we enter a new semantic level, copy the first tabskip glue, and change from internal vertical mode to restricted horizontal mode or vice versa.
//! - [`init_col`](crate::Tex::init_col): When a column begins, we assume that `cur_cmd` is either `omit` or else the current token should be put back into the input until the `⟨u_j⟩` template has been scanned.  (Note that `cur_cmd` might be `tab_mark` or `car_ret`.)  We also assume that `align_state` is approximately 1000000 at this time.
//! - [`fin_col`](crate::Tex::fin_col): When the `endv` command at the end of a `⟨v_j⟩` template comes through the scanner, things really start to happen; and it is the `fin_col` routine that makes them happen.
//! - [`fin_row`](crate::Tex::fin_row): At the end of a row, we append an unset box to the current vlist (for `\halign`) or the current hlist (for `\valign`).
//! - [`fin_align`](crate::Tex::fin_align): Finally, we will reach the end of the alignment, and we can breathe a sigh of relief that memory hasn’t overflowed.
//! - [`align_peek`](crate::Tex::align_peek): The tricky part about alignments is getting the templates into the scanner at the right time, and recovering control when a row or column is finished.
//!
//! # Alignment
//!
//! Part 37 of the book, §951 to §995.
//!
//! ## §951
//!
//! It’s sort of a miracle whenever `\halign` and `\valign` work, because
//! they cut across so many of the control structures of TeX.
//!
//! Therefore the
//! present page is probably not the best place for a beginner to start reading
//! this program; it is better to master everything else first.
//!
//! Let us focus our thoughts on an example of what the input might be, in order
//! to get some idea about how the alignment miracle happens. The example doesn’t
//! do anything useful, but it is sufficiently general to indicate all of the
//! special cases that must be dealt with; please do not be disturbed by its
//! apparent complexity and meaninglessness.
//!
//! ~~~text
//! \vbox{\halign{\.{#}\hfil\cr
//! {}\\tabskip 2pt plus 3pt\cr
//! {}\\halign to 300pt\{u1\#v1\&\cr
//! \hskip 50pt\\tabskip 1pt plus 1fil u2\#v2\&\cr
//! \hskip 50pt u3\#v3\\cr\cr
//! \hskip 25pt a1\&\\omit a2\&\\vrule\\cr\cr
//! \hskip 25pt \\noalign\{\\vskip 3pt\}\cr
//! \hskip 25pt b1\\span b2\\cr\cr
//! \hskip 25pt \\omit\&c2\\span\\omit\\cr\}\cr}}
//! ~~~
//!
//! Here’s what happens:
//!
//! (0) When ‘`\halign to 300pt{`’ is scanned, the [`scan_spec`] routine
//! places the 300pt dimension onto the [`save_stack`], and an [`align_group`]
//! code is placed above it. This will make it possible to complete the alignment
//! when the matching ‘`}`’ is found.
//!
//! (1) The preamble is scanned next. Macros in the preamble are not expanded,
//! except as part of a tabskip specification. For example, if `u2` had been
//! a macro in the preamble above, it would have been expanded, since TeX must look for ‘`minus...`’ as part of the tabskip glue. A “preamble list”
//! is constructed based on the user’s preamble; in our case it contains the
//! following seven items:
//!
//! ~~~text
//! \vbox{\halign{\.{#}\hfil\qquad&(#)\hfil\cr
//! {}\\glue 2pt plus 3pt&the tabskip preceding column 1\cr
//! {}\\alignrecord, width $-\infty$&preamble info for column 1\cr
//! {}\\glue 2pt plus 3pt&the tabskip between columns 1 and 2\cr
//! {}\\alignrecord, width $-\infty$&preamble info for column 2\cr
//! {}\\glue 1pt plus 1fil&the tabskip between columns 2 and 3\cr
//! {}\\alignrecord, width $-\infty$&preamble info for column 3\cr
//! {}\\glue 1pt plus 1fil&the tabskip following column 3\cr}}
//! ~~~
//!
//! These “alignrecord” entries have the same size as an [`unset_node`],
//! since they will later be converted into such nodes. However, at the
//! moment they have no [`type`] or [`subtype`] fields; they have [`info`] fields
//! instead, and these [`info`] fields are initially set to the value `end_span`,
//! for reasons explained below. Furthermore, the alignrecord nodes have no
//! [`height`] or [`depth`] fields; these are renamed [`u_part`] and [`v_part`],
//! and they point to token lists for the templates of the alignment.
//! For example, the [`u_part`] field in the first alignrecord points to the
//! token list ‘`u1`’, i.e., the template preceding the ‘`#`’ for column 1.
//!
//! (2) TeX now looks at what follows the `\cr` that ended the preamble.
//! It is not ‘`\noalign`’ or ‘`\omit`’, so this input is put back to
//! be read again, and the template ‘`u1`’ is fed to the scanner. Just
//! before reading ‘`u1`’, TeX goes into restricted horizontal mode.
//! Just after reading ‘`u1`’, TeX will see ‘`a1`’, and then (when the
//! `&` is sensed) TeX will see ‘`v1`’. Then TeX scans an [`endv`]
//! token, indicating the end of a column. At this point an [`unset_node`] is
//! created, containing the contents of the current hlist (i.e., ‘`u1a1v1`’).
//! The natural width of this unset node replaces the [`width`] field of the
//! alignrecord for column 1; in general, the alignrecords will record the
//! maximum natural width that has occurred so far in a given column.
//!
//! (3) Since ‘`\omit`’ follows the ‘`&`’, the templates for column 2
//! are now bypassed. Again TeX goes into restricted horizontal mode and
//! makes an [`unset_node`] from the resulting hlist; but this time the
//! hlist contains simply ‘`a2`’. The natural width of the new unset box
//! is remembered in the [`width`] field of the alignrecord for column 2.
//!
//! (4) A third [`unset_node`] is created for column 3, using essentially the
//! mechanism that worked for column 1; this unset box contains ‘`u3\vrule v3`’. The vertical rule in this case has running dimensions that will later
//! extend to the height and depth of the whole first row, since each [`unset_node`]
//! in a row will eventually inherit the height and depth of its enclosing box.
//!
//! (5) The first row has now ended; it is made into a single unset box
//! comprising the following seven items:
//!
//! ~~~text
//! \vbox{\halign{\hbox to 325pt{\qquad\.{#}\hfil}\cr
//! {}\\glue 2pt plus 3pt\cr
//! {}\\unsetbox for 1 column: u1a1v1\cr
//! {}\\glue 2pt plus 3pt\cr
//! {}\\unsetbox for 1 column: a2\cr
//! {}\\glue 1pt plus 1fil\cr
//! {}\\unsetbox for 1 column: u3\\vrule v3\cr
//! {}\\glue 1pt plus 1fil\cr}}
//! ~~~
//!
//! The width of this unset row is unimportant, but it has the correct height
//! and depth, so the correct baselineskip glue will be computed as the row
//! is inserted into a vertical list.
//!
//! (6) Since ‘`\noalign`’ follows the current `\cr`, TeX appends
//! additional material (in this case `\vskip 3pt`) to the vertical list.
//! While processing this material, TeX will be in internal vertical
//! mode, and [`no_align_group`] will be on [`save_stack`].
//!
//! (7) The next row produces an unset box that looks like this:
//!
//! ~~~text
//! \vbox{\halign{\hbox to 325pt{\qquad\.{#}\hfil}\cr
//! {}\\glue 2pt plus 3pt\cr
//! {}\\unsetbox for 2 columns: u1b1v1u2b2v2\cr
//! {}\\glue 1pt plus 1fil\cr
//! {}\\unsetbox for 1 column: {\rm(empty)}\cr
//! {}\\glue 1pt plus 1fil\cr}}
//! ~~~
//!
//! The natural width of the unset box that spans columns 1 and 2 is stored
//! in a “span node,” which we will explain later; the [`info`] field of the
//! alignrecord for column 1 now points to the new span node, and the [`info`]
//! of the span node points to `end_span`.
//!
//! (8) The final row produces the unset box
//!
//! ~~~text
//! \vbox{\halign{\hbox to 325pt{\qquad\.{#}\hfil}\cr
//! {}\\glue 2pt plus 3pt\cr
//! {}\\unsetbox for 1 column: {\rm(empty)}\cr
//! {}\\glue 2pt plus 3pt\cr
//! {}\\unsetbox for 2 columns: u2c2v2\cr
//! {}\\glue 1pt plus 1fil\cr}}
//! ~~~
//!
//! A new span node is attached to the alignrecord for column 2.
//!
//! (9) The last step is to compute the true column widths and to change all the
//! unset boxes to hboxes, appending the whole works to the vertical list that
//! encloses the `\halign`. The rules for deciding on the final widths of
//! each unset column box will be explained below.
//!
//! Note that as `\halign` is being processed, we fearlessly give up control
//! to the rest of TeX. At critical junctures, an alignment routine is
//! called upon to step in and do some little action, but most of the time
//! these routines just lurk in the background. It’s something like
//! post-hypnotic suggestion.
//!
//! ## §952
//!
//! We have mentioned that alignrecords contain no [`height`] or [`depth`] fields.
//! Their [`glue_sign`] and [`glue_order`] are pre-empted as well, since it
//! is necessary to store information about what to do when a template ends.
//! This information is called the [`extra_info`] field.
//!
//! ## §953
//!
//! Alignments can occur within alignments, so a small stack is used to access
//! the alignrecord information. At each level we have a [`preamble`] pointer,
//! indicating the beginning of the preamble list; a [`cur_align`] pointer,
//! indicating the current position in the preamble list; a [`cur_span`] pointer,
//! indicating the value of [`cur_align`] at the beginning of a sequence of
//! spanned columns; a [`cur_loop`] pointer, indicating the tabskip glue before
//! an alignrecord that should be copied next if the current list is extended;
//! and the [`align_state`] variable, which indicates the nesting of braces so
//! that `\cr` and `\span` and tab marks are properly intercepted.
//! There also are pointers [`cur_head`] and [`cur_tail`] to the head and tail
//! of a list of adjustments being moved out from horizontal mode to
//! vertical mode.
//!
//! The current values of these seven quantities appear in global variables;
//! when they have to be pushed down, they are stored in 5-word nodes, and
//! [`align_ptr`] points to the topmost such node.
//!
//! ## §954
//!
//! The [`align_state`] and [`preamble`] variables are initialized elsewhere.
//!
//! ## §956
//!
//! TeX has eight procedures that govern alignments: [`init_align`] and
//! [`fin_align`] are used at the very beginning and the very end; [`init_row`] and
//! [`fin_row`] are used at the beginning and end of individual rows; [`init_span`]
//! is used at the beginning of a sequence of spanned columns (possibly involving
//! only one column); [`init_col`] and [`fin_col`] are used at the beginning and
//! end of individual columns; and [`align_peek`] is used after `\cr` to see
//! whether the next item is `\noalign`.
//!
//! We shall consider these routines in the order they are first used during
//! the course of a complete `\halign`, namely [`init_align`], [`align_peek`],
//! [`init_row`], [`init_span`], [`init_col`], [`fin_col`], [`fin_row`], [`fin_align`].
//!
//! ## §958
//!
//! In vertical modes, [`prev_depth`] already has the correct value. But
//! if we are in [`mmode`] (displayed formula mode), we reach out to the
//! enclosing vertical mode for the [`prev_depth`] value that produces the
//! correct baseline calculations.
//!
//! ## §959
//!
//! When `\halign` is used as a displayed formula, there should be
//! no other pieces of mlists present.
//!
//! ## §963
//!
//! We enter ‘`\span`’ into [`eqtb`] with [`tab_mark`] as its command code,
//! and with [`span_code`] as the command modifier. This makes TeX interpret it
//! essentially the same as an alignment delimiter like ‘`&`’, yet it is
//! recognizably different when we need to distinguish it from a normal delimiter.
//! It also turns out to be useful to give a special [`cr_code`] to ‘`\cr`’,
//! and an even larger [`cr_cr_code`] to ‘`\crcr`’.
//!
//! The end of a template is represented by two “frozen” control sequences
//! called `\endtemplate`. The first has the command code [`end_template`], which
//! is `>outer_call`, so it will not easily disappear in the presence of errors.
//! The [`get_x_token`] routine converts the first into the second, which has [`endv`]
//! as its command code.
//!
//! ## §966
//!
//! Spaces are eliminated from the beginning of a template.
//!
//! ## §972
//!
//! The scanner sets [`align_state`] to zero when the `⟨u_j⟩` template ends. When
//! a subsequent `\cr` or `\span` or tab mark occurs with `align_state=0`,
//! the scanner activates the following code, which fires up the `⟨v_j⟩` template.
//! We need to remember the [`cur_chr`], which is either [`cr_cr_code`], [`cr_code`],
//! [`span_code`], or a character code, depending on how the column text has ended.
//!
//! This part of the program had better not be activated when the preamble
//! to another alignment is being scanned, or when no alignment preamble is active.
//!
//! ## §973
//!
//! The token list `omit_template` just referred to is a constant token
//! list that contains the special control sequence `\endtemplate` only.
//!
//! ## §980
//!
//! A span node is a 2-word record containing [`width`], [`info`], and [`link`]
//! fields. The [`link`] field is not really a link, it indicates the number of
//! spanned columns; the [`info`] field points to a span node for the same
//! starting column, having a greater extent of spanning, or to `end_span`,
//! which has the largest possible [`link`] field; the [`width`] field holds the
//! largest natural width corresponding to a particular set of spanned columns.
//!
//! A list of the maximum widths so far, for spanned columns starting at a
//! given column, begins with the [`info`] field of the alignrecord for that
//! column.
//!
//! ## §984
//!
//! It’s time now to dismantle the preamble list and to compute the column
//! widths. Let `w_ij` be the maximum of the natural widths of all entries
//! that span columns `i` through `j`, inclusive. The alignrecord for column `i`
//! contains `w_ii` in its [`width`] field, and there is also a linked list of
//! the nonzero `w_ij` for increasing `j`, accessible via the [`info`] field;
//! these span nodes contain the value `j-i+min_quarterword` in their
//! [`link`] fields. The values of `w_ii` were initialized to `null_flag`, which
//! we regard as `-∞`.
//!
//! The final column widths are defined by the formula
//!
//! ~~~text
//! w_j=max_(1≤i≤j)( w_ij-∑_(i≤k<j)(t_k+w_k)),
//! ~~~
//!
//! where `t_k` is the natural width of the tabskip glue between columns
//! `k` and `k+1`. However, if `w_ij=-∞` for all `i` in the range
//! `1<=i<=j` (i.e., if every entry that involved column `j` also involved
//! column `j+1`), we let `w_j=0`, and we zero out the tabskip glue after
//! column `j`.
//!
//! TeX computes these values by using the following scheme: First `w_1=w_11`.
//! Then replace `w_2j` by `max(w_2j,w_1j-t_1-w_1)`, for all `j>1`.
//! Then `w_2=w_22`. Then replace `w_3j` by `max(w_3j,w_2j-t_2-w_2)`
//! for all `j>2`; and so on. If any `w_j` turns out to be `-∞`, its
//! value is changed to zero and so is the next tabskip.
//!
//! ## §986
//!
//! Merging of two span-node lists is a typical exercise in the manipulation of
//! linearly linked data structures. The essential invariant in the following
//! `repeat` loop is that we want to dispense with node `r`, in `q`’s list,
//! and `u` is its successor; all nodes of `p`’s list up to and including `s`
//! have been processed, and the successor of `s` matches `r` or precedes `r`
//! or follows `r`, according as `link(r)=n` or `link(r)>n` or `link(r)<n`.
//!
//! ## §987
//!
//! Now the preamble list has been converted to a list of alternating unset
//! boxes and tabskip glue, where the box widths are equal to the final
//! column sizes. In case of `\valign`, we change the widths to heights,
//! so that a correct error message will be produced if the alignment is
//! overfull or underfull.
//!
//! ## §990
//!
//! The unset box `q` represents a row that contains one or more unset boxes,
//! depending on how soon `\cr` occurred in that row.
//!
//! ## §991
//!
//! A box made from spanned columns will be followed by tabskip glue nodes and
//! by empty boxes as if there were no spanning. This permits perfect alignment
//! of subsequent entries, and it prevents values that depend on floating point
//! arithmetic from entering into the dimensions of any boxes.
//!
//! ## §995
//!
//! We now have a completed alignment, in the list that starts at [`head`]
//! and ends at [`tail`]. This list will be merged with the one that encloses
//! it. (In case the enclosing mode is [`mmode`], for displayed formulas,
//! we will need to insert glue before and after the display; that part of the
//! program will be deferred until we’re more familiar with such operations.)
//!
//! In restricted horizontal mode, the [`clang`] part of `aux` is undefined;
//! an over-cautious Pascal runtime system may complain about this.
//!
//! [`align_group`]: crate::equivalents::groups::ALIGN_GROUP
//! [`align_peek`]: crate::Tex::align_peek
//! [`align_ptr`]: field@crate::build::align::Alignment::align_ptr
//! [`align_state`]: field@crate::input::Input::align_state
//! [`clang`]: crate::modes::SemanticNest::clang
//! [`cr_code`]: crate::build::align::CR_CODE
//! [`cr_cr_code`]: crate::build::align::CR_CR_CODE
//! [`cur_align`]: field@crate::build::align::Alignment::cur_align
//! [`cur_chr`]: field@crate::input::Input::cur_chr
//! [`cur_head`]: field@crate::build::align::Alignment::cur_head
//! [`cur_loop`]: field@crate::build::align::Alignment::cur_loop
//! [`cur_span`]: field@crate::build::align::Alignment::cur_span
//! [`cur_tail`]: field@crate::build::align::Alignment::cur_tail
//! [`depth`]: crate::memory::Memory::depth
//! [`end_template`]: crate::commands::END_TEMPLATE
//! [`endv`]: crate::commands::ENDV
//! [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
//! [`extra_info`]: crate::memory::Memory::extra_info
//! [`fin_align`]: crate::Tex::fin_align
//! [`fin_col`]: crate::Tex::fin_col
//! [`fin_row`]: crate::Tex::fin_row
//! [`get_x_token`]: crate::Tex::get_x_token
//! [`glue_order`]: crate::memory::Memory::glue_order
//! [`glue_sign`]: crate::memory::Memory::glue_sign
//! [`head`]: crate::modes::SemanticNest::head
//! [`height`]: crate::memory::Memory::height
//! [`info`]: crate::memory::Memory::info
//! [`init_align`]: crate::Tex::init_align
//! [`init_col`]: crate::Tex::init_col
//! [`init_row`]: crate::Tex::init_row
//! [`init_span`]: crate::Tex::init_span
//! [`link`]: crate::memory::Memory::link
//! [`mmode`]: crate::modes::MMODE
//! [`no_align_group`]: crate::equivalents::groups::NO_ALIGN_GROUP
//! [`preamble`]: crate::memory::Memory::preamble
//! [`prev_depth`]: crate::modes::SemanticNest::prev_depth
//! [`save_stack`]: field@crate::equivalents::groups::Groups::save_stack
//! [`scan_spec`]: crate::Tex::scan_spec
//! [`span_code`]: crate::build::align::SPAN_CODE
//! [`subtype`]: crate::memory::Memory::subtype
//! [`tab_mark`]: crate::commands::TAB_MARK
//! [`tail`]: crate::modes::SemanticNest::tail
//! [`type`]: crate::memory::Memory::type_
//! [`u_part`]: crate::memory::Memory::u_part
//! [`unset_node`]: crate::memory::nodes::UNSET_NODE
//! [`v_part`]: crate::memory::Memory::v_part
//! [`width`]: crate::memory::Memory::width

use crate::Tex;
use crate::config::MEM_BOT;
use crate::strings::StrNumber;
use crate::arith::Scaled;
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::{Memory, Pointer};
use crate::memory::word::{MAX_QUARTERWORD, MIN_QUARTERWORD, MemoryWord};
use crate::memory::nodes::*;
use crate::commands::{
    ASSIGN_GLUE, CAR_RET, ENDV, GLUE_REF, MAC_PARAM, MATH_SHIFT, MAX_COMMAND, NO_ALIGN, OMIT,
    RIGHT_BRACE, SPACER, TAB_MARK,
};
use crate::modes::{MMODE, VMODE};
use crate::equivalents::{ABOVE_DISPLAY_SKIP_CODE, BELOW_DISPLAY_SKIP_CODE, TAB_SKIP_CODE};
use crate::equivalents::groups::{ALIGN_GROUP, NO_ALIGN_GROUP};
use crate::input::{ALIGNING, EVERY_CR_TEXT, Input, ScannerStatus, U_TEMPLATE};
use crate::input::scan::GLUE_VAL;
use crate::build::pack::ADDITIONAL;
use pascal_rt::{round, zero};

/// Number of [`mem`] words to save alignment states.
///
/// §953
///
/// [`mem`]: field@crate::memory::Memory::mem
pub const ALIGN_STACK_NODE_SIZE: i32 = 6;

/// Distinct from [`span_code`] and from any character.
///
/// §963
///
/// [`span_code`]: crate::build::align::SPAN_CODE
pub const CR_CODE: i32 = 257;

/// This distinguishes `\crcr` from `\cr`.
///
/// §963
pub const CR_CR_CODE: i32 = 258;

/// Distinct from any character.
///
/// §963
pub const SPAN_CODE: i32 = 256;

/// Number of [`mem`] words for a span node.
///
/// §980
///
/// [`mem`]: field@crate::memory::Memory::mem
pub const SPAN_NODE_SIZE: i32 = 2;

/// Alignment.
pub struct Alignment {
    /// Current position in preamble list.
    ///
    /// §953
    pub cur_align: Pointer,
    /// Start of currently spanned columns in preamble list.
    ///
    /// §953
    pub cur_span: Pointer,
    /// Place to copy when extending a periodic preamble.
    ///
    /// §953
    pub cur_loop: Pointer,
    /// Most recently pushed-down alignment stack node.
    ///
    /// §953
    pub align_ptr: Pointer,
    /// Adjustment list pointers.
    ///
    /// §953
    pub cur_head: Pointer,
    /// Adjustment list pointers.
    ///
    /// §953
    pub cur_tail: Pointer,
    /// Pre-adjustment list pointers.
    ///
    /// §953
    pub cur_pre_head: Pointer,
    /// Pre-adjustment list pointers.
    ///
    /// §953
    pub cur_pre_tail: Pointer,
}

impl Default for Alignment {
    fn default() -> Self {
        Alignment {
            cur_align: Pointer(0),
            cur_span: Pointer(0),
            cur_loop: Pointer(0),
            align_ptr: Pointer(0),
            cur_head: Pointer(0),
            cur_tail: Pointer(0),
            cur_pre_head: Pointer(0),
            cur_pre_tail: Pointer(0),
        }
    }
}

impl Alignment {
    /// §955
    pub fn pop_alignment(&mut self, input: &mut Input, memory: &mut Memory) {
        let mut p: Pointer = Pointer(0);
        memory.set_link(self.cur_head, memory.avail);
        memory.avail = self.cur_head;
        memory.dyn_used -= 1;
        memory.set_link(self.cur_pre_head, memory.avail);
        memory.avail = self.cur_pre_head;
        memory.dyn_used -= 1;
        p = self.align_ptr;
        self.cur_tail = memory.link(p + 4);
        self.cur_head = Pointer(memory.info(p + 4));
        self.cur_pre_tail = memory.link(p + 5);
        self.cur_pre_head = Pointer(memory.info(p + 5));
        input.align_state = memory.mem[(p + 3).index()].int();
        self.cur_loop = Pointer(memory.mem[(p + 2).index()].int());
        self.cur_span = memory.rlink(p);
        memory.set_preamble(memory.llink(p));
        self.cur_align = Pointer(memory.info(p));
        self.align_ptr = memory.link(p);
        memory.free_node(p, ALIGN_STACK_NODE_SIZE);
    }
}

impl Memory {
    /// Pointer to `⟨u_j⟩` token list.
    ///
    /// §952
    pub fn u_part(&self, p: Pointer) -> Pointer {
        Pointer(self.mem[(p + HEIGHT_OFFSET).index()].int())
    }

    /// Pointer to `⟨u_j⟩` token list.
    ///
    /// §952
    pub fn set_u_part(&mut self, p: Pointer, v: Pointer) {
        self.mem[(p + HEIGHT_OFFSET).index()].set_int(v.0);
    }

    /// Pointer to `⟨v_j⟩` token list.
    ///
    /// §952
    pub fn v_part(&self, p: Pointer) -> Pointer {
        Pointer(self.mem[(p + DEPTH_OFFSET).index()].int())
    }

    /// Pointer to `⟨v_j⟩` token list.
    ///
    /// §952
    pub fn set_v_part(&mut self, p: Pointer, v: Pointer) {
        self.mem[(p + DEPTH_OFFSET).index()].set_int(v.0);
    }

    /// Info to remember during template.
    ///
    /// §952
    pub fn extra_info(&self, p: Pointer) -> i32 {
        self.info(p + LIST_OFFSET)
    }

    /// Info to remember during template.
    ///
    /// §952
    pub fn set_extra_info(&mut self, p: Pointer, v: i32) {
        self.set_info(p + LIST_OFFSET, v);
    }

    /// The current preamble list.
    ///
    /// §953
    pub fn preamble(&self) -> Pointer {
        self.link(Pointer(4999991))
    }

    /// The current preamble list.
    ///
    /// §953
    pub fn set_preamble(&mut self, v: Pointer) {
        self.set_link(Pointer(4999991), v);
    }
}

/// # Alignment
///
/// See [`build::align`](crate::build::align).
impl Tex {
    /// Alignment stack maintenance is handled by a pair of trivial routines
    /// called `push_alignment` and [`pop_alignment`].
    ///
    /// §955
    ///
    /// [`pop_alignment`]: crate::build::align::Alignment::pop_alignment
    pub fn push_alignment(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        p = self.get_node(ALIGN_STACK_NODE_SIZE)?;
        self.memory.set_link(p, self.alignment.align_ptr);
        self.memory.set_info(p, self.alignment.cur_align.0);
        self.memory.set_llink(p, self.memory.preamble());
        self.memory.set_rlink(p, self.alignment.cur_span);
        self.memory.mem[(p + 2).index()].set_int(self.alignment.cur_loop.0);
        self.memory.mem[(p + 3).index()].set_int(self.input.align_state);
        self.memory.set_info(p + 4, self.alignment.cur_head.0);
        self.memory.set_link(p + 4, self.alignment.cur_tail);
        self.memory.set_info(p + 5, self.alignment.cur_pre_head.0);
        self.memory.set_link(p + 5, self.alignment.cur_pre_tail);
        self.alignment.align_ptr = p;
        self.alignment.cur_head = self.get_avail()?;
        self.alignment.cur_pre_head = self.get_avail()?;
        Ok(())
    }

    /// The preamble is copied directly, except that `\tabskip` causes a change
    /// to the tabskip glue, thereby possibly expanding macros that immediately
    /// follow it. An appearance of `\span` also causes such an expansion.
    ///
    /// Note that if the preamble contains ‘`\global\tabskip`’, the ‘`\global`’
    /// token survives in the preamble and the ‘`\tabskip`’ defines new
    /// tabskip glue (locally).
    ///
    /// §965
    pub fn get_preamble_token(&mut self) -> Result<(), Exit> {
        'l20_loop: loop {
            self.get_token()?;
            while self.input.cur_chr == SPAN_CODE && self.input.cur_cmd == TAB_MARK {
                self.get_token()?;
                if self.input.cur_cmd > MAX_COMMAND {
                    self.expand()?;
                    self.get_token()?;
                }
            }
            if self.input.cur_cmd == ENDV {
                return Err(Exit::FatalError(StrNumber(671)));
            }
            if self.input.cur_cmd == ASSIGN_GLUE && self.input.cur_chr == 626639 {
                self.scan_optional_equals()?;
                self.scan_glue(GLUE_VAL)?;
                if self.equivalents.global_defs() > 0 {
                    self.geq_define(Pointer(626639), GLUE_REF, self.scanner.cur_val)?;
                } else {
                    self.eq_define(Pointer(626639), GLUE_REF, self.scanner.cur_val)?;
                };
                continue 'l20_loop;
            }
            break 'l20_loop;
        };
        Ok(())
    }

    /// When `\halign` or `\valign` has been scanned in an appropriate
    /// mode, TeX calls `init_align`, whose task is to get everything off to a
    /// good start. This mostly involves scanning the preamble and putting its
    /// information into the preamble list.
    ///
    /// §957
    pub fn init_align(&mut self) -> Result<(), Exit> {
        let mut save_cs_ptr: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        save_cs_ptr = self.input.cur_cs;
        self.push_alignment()?;
        self.input.align_state = -1000000;
        if self.modes.mode() == MMODE
            && (self.modes.tail() != self.modes.head()
                || self.modes.incompleat_noad() != 0)
        {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(770, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_esc(StrNumber(590), &mut self.equivalents, &mut self.strings);
            self.printer.print(1293, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 3;
            self.errors.help_line[2] = StrNumber(1294);
            self.errors.help_line[1] = StrNumber(1295);
            self.errors.help_line[0] = StrNumber(1296);
            self.error()?;
            self.memory.flush_math(&mut self.modes)?;
        }
        self.push_nest()?;
        if self.modes.mode() == MMODE {
            self.modes.set_mode(-1);
            self.modes
                .set_prev_depth(
                    self.modes.nest[(self.modes.nest_ptr - 2) as usize].aux_field.int(),
                );
        } else if self.modes.mode() > 0 {
            self.modes.set_mode(-self.modes.mode());
        }
        self.scan_spec(ALIGN_GROUP, false)?;
        self.memory.set_preamble(Pointer(0));
        self.alignment.cur_align = Pointer(4999991);
        self.alignment.cur_loop = Pointer(0);
        self.input.scanner_status = ALIGNING;
        self.input.warning_index = save_cs_ptr;
        self.input.align_state = -1000000;
        'l30: loop {
            'l32: {
                let t3 = self.new_param_glue(TAB_SKIP_CODE)?;
                self.memory.set_link(self.alignment.cur_align, t3);
                self.alignment.cur_align = self.memory.link(self.alignment.cur_align);
                if self.input.cur_cmd == CAR_RET {
                    break 'l30;
                }
                p = Pointer(4999995);
                self.memory.set_link(p, Pointer(0));
                'l31: loop {
                    self.get_preamble_token()?;
                    if self.input.cur_cmd == MAC_PARAM {
                        break 'l31;
                    }
                    if self.input.cur_cmd <= CAR_RET && self.input.cur_cmd >= TAB_MARK
                        && self.input.align_state == -1000000
                    {
                        if p == 4999995 && self.alignment.cur_loop == 0
                            && self.input.cur_cmd == TAB_MARK
                        {
                            self.alignment.cur_loop = self.alignment.cur_align;
                        } else {
                            if self.errors.interaction == ERROR_STOP_MODE {}
                            self.printer
                                .print_nl(
                                    StrNumber(264),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.printer
                                .print(1302, &mut self.equivalents, &mut self.strings);
                            self.errors.help_ptr = 3;
                            self.errors.help_line[2] = StrNumber(1303);
                            self.errors.help_line[1] = StrNumber(1304);
                            self.errors.help_line[0] = StrNumber(1305);
                            self.back_error()?;
                            break 'l31;
                        };
                    } else if self.input.cur_cmd != SPACER || p != 4999995 {
                        let t4 = self.get_avail()?;
                        self.memory.set_link(p, t4);
                        p = self.memory.link(p);
                        self.memory.set_info(p, self.input.cur_tok);
                    }
                };
                let t1 = self.new_null_box()?;
                self.memory.set_link(self.alignment.cur_align, t1);
                self.alignment.cur_align = self.memory.link(self.alignment.cur_align);
                self.memory.set_info(self.alignment.cur_align, 4999990);
                self.memory.set_width(self.alignment.cur_align, Scaled(-1073741824));
                self.memory
                    .set_u_part(
                        self.alignment.cur_align,
                        self.memory.link(Pointer(4999995)),
                    );
                p = Pointer(4999995);
                self.memory.set_link(p, Pointer(0));
                loop {
                    'l22_loop: loop {
                        self.get_preamble_token()?;
                        if self.input.cur_cmd <= CAR_RET
                            && self.input.cur_cmd >= TAB_MARK
                            && self.input.align_state == -1000000
                        {
                            break 'l32;
                        }
                        if self.input.cur_cmd == MAC_PARAM {
                            if self.errors.interaction == ERROR_STOP_MODE {}
                            self.printer
                                .print_nl(
                                    StrNumber(264),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.printer
                                .print(1306, &mut self.equivalents, &mut self.strings);
                            self.errors.help_ptr = 3;
                            self.errors.help_line[2] = StrNumber(1303);
                            self.errors.help_line[1] = StrNumber(1304);
                            self.errors.help_line[0] = StrNumber(1307);
                            self.error()?;
                            continue 'l22_loop;
                        }
                        let t2 = self.get_avail()?;
                        self.memory.set_link(p, t2);
                        p = self.memory.link(p);
                        self.memory.set_info(p, self.input.cur_tok);
                        break 'l22_loop;
                    };
                };
            };
            let t0 = self.get_avail()?;
            self.memory.set_link(p, t0);
            p = self.memory.link(p);
            self.memory.set_info(p, 619614);
            self.memory
                .set_v_part(
                    self.alignment.cur_align,
                    self.memory.link(Pointer(4999995)),
                );
        };
        self.input.scanner_status = ScannerStatus(NORMAL);
        self.new_save_level(ALIGN_GROUP)?;
        if self.equivalents.every_cr() != 0 {
            self.begin_token_list(self.equivalents.every_cr(), EVERY_CR_TEXT)?;
        }
        self.align_peek()?;
        Ok(())
    }

    /// The parameter to `init_span` is a pointer to the alignrecord where the
    /// next column or group of columns will begin. A new semantic level is
    /// entered, so that the columns will generate a list for subsequent packaging.
    ///
    /// §970
    pub fn init_span(&mut self, mut p: Pointer) -> Result<(), Exit> {
        self.push_nest()?;
        if self.modes.mode() == -104 {
            self.modes.set_space_factor(1000);
        } else {
            self.modes.set_prev_depth(self.equivalents.pdf_ignored_dimen());
            self.normal_paragraph()?;
        };
        self.alignment.cur_span = p;
        Ok(())
    }

    /// To start a row (i.e., a ‘row’ that rhymes with ‘dough’ but not with ‘bough’),
    /// we enter a new semantic level, copy the first tabskip glue, and change
    /// from internal vertical mode to restricted horizontal mode or vice versa.
    /// The [`space_factor`] and [`prev_depth`] are not used on this semantic level,
    /// but we clear them to zero just to be tidy.
    ///
    /// §969
    ///
    /// [`prev_depth`]: crate::modes::SemanticNest::prev_depth
    /// [`space_factor`]: crate::modes::SemanticNest::space_factor
    pub fn init_row(&mut self) -> Result<(), Exit> {
        self.push_nest()?;
        self.modes.set_mode(-105 - self.modes.mode());
        if self.modes.mode() == -104 {
            self.modes.set_space_factor(0);
        } else {
            self.modes.set_prev_depth(0);
        };
        self.modes.prev_tail = self.modes.tail();
        let t0 = self.new_glue(self.memory.llink(self.memory.preamble()))?;
        self.memory.set_link(self.modes.tail(), t0);
        self.modes.set_tail(self.memory.link(self.modes.tail()));
        self.memory.set_subtype(self.modes.tail(), 12);
        self.alignment.cur_align = self.memory.link(self.memory.preamble());
        self.alignment.cur_tail = self.alignment.cur_head;
        self.alignment.cur_pre_tail = self.alignment.cur_pre_head;
        self.init_span(self.alignment.cur_align)?;
        Ok(())
    }

    /// When a column begins, we assume that [`cur_cmd`] is either [`omit`] or else
    /// the current token should be put back into the input until the `⟨u_j⟩`
    /// template has been scanned.  (Note that [`cur_cmd`] might be [`tab_mark`] or
    /// [`car_ret`].)  We also assume that [`align_state`] is approximately 1000000 at
    /// this time.  We remain in the same mode, and start the template if it is
    /// called for.
    ///
    /// §971
    ///
    /// [`align_state`]: field@crate::input::Input::align_state
    /// [`car_ret`]: crate::commands::CAR_RET
    /// [`cur_cmd`]: field@crate::input::Input::cur_cmd
    /// [`omit`]: crate::commands::OMIT
    /// [`tab_mark`]: crate::commands::TAB_MARK
    pub fn init_col(&mut self) -> Result<(), Exit> {
        self.memory.set_extra_info(self.alignment.cur_align, self.input.cur_cmd.0);
        if self.input.cur_cmd == OMIT {
            self.input.align_state = 0;
        } else {
            self.back_input()?;
            self.begin_token_list(
                self.memory.u_part(self.alignment.cur_align),
                U_TEMPLATE,
            )?;
        };
        Ok(())
    }

    /// When the [`endv`] command at the end of a `⟨v_j⟩` template comes through the
    /// scanner, things really start to happen; and it is the `fin_col` routine
    /// that makes them happen. This routine returns `true` if a row as well as a
    /// column has been finished.
    ///
    /// §974
    ///
    /// [`endv`]: crate::commands::ENDV
    pub fn fin_col(&mut self) -> Result<bool, Exit> {
        let mut ret: bool = false;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut u: Pointer = Pointer(0);
        let mut w: Scaled = Scaled(0);
        let mut o: i32 = 0;
        let mut n: i32 = 0;
        if self.alignment.cur_align == 0 {
            return Err(Exit::Confusion(StrNumber(1308)));
        }
        q = self.memory.link(self.alignment.cur_align);
        if q == 0 {
            return Err(Exit::Confusion(StrNumber(1308)));
        }
        if self.input.align_state < 500000 {
            return Err(Exit::FatalError(StrNumber(671)));
        }
        p = self.memory.link(q);
        if p == 0 && self.memory.extra_info(self.alignment.cur_align) < CR_CODE {
            if self.alignment.cur_loop != 0 {
                let t0 = self.new_null_box()?;
                self.memory.set_link(q, t0);
                p = self.memory.link(q);
                self.memory.set_info(p, 4999990);
                self.memory.set_width(p, Scaled(-1073741824));
                self.alignment.cur_loop = self.memory.link(self.alignment.cur_loop);
                q = Pointer(4999995);
                r = self.memory.u_part(self.alignment.cur_loop);
                while r != 0 {
                    let t1 = self.get_avail()?;
                    self.memory.set_link(q, t1);
                    q = self.memory.link(q);
                    self.memory.set_info(q, self.memory.info(r));
                    r = self.memory.link(r);
                }
                self.memory.set_link(q, Pointer(0));
                self.memory.set_u_part(p, self.memory.link(Pointer(4999995)));
                q = Pointer(4999995);
                r = self.memory.v_part(self.alignment.cur_loop);
                while r != 0 {
                    let t2 = self.get_avail()?;
                    self.memory.set_link(q, t2);
                    q = self.memory.link(q);
                    self.memory.set_info(q, self.memory.info(r));
                    r = self.memory.link(r);
                }
                self.memory.set_link(q, Pointer(0));
                self.memory.set_v_part(p, self.memory.link(Pointer(4999995)));
                self.alignment.cur_loop = self.memory.link(self.alignment.cur_loop);
                let t3 = self.new_glue(self.memory.llink(self.alignment.cur_loop))?;
                self.memory.set_link(p, t3);
                self.memory.set_subtype(self.memory.link(p), 12);
            } else {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(1309, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_esc(
                        StrNumber(1298),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.errors.help_ptr = 3;
                self.errors.help_line[2] = StrNumber(1310);
                self.errors.help_line[1] = StrNumber(1311);
                self.errors.help_line[0] = StrNumber(1312);
                self.memory.set_extra_info(self.alignment.cur_align, CR_CODE);
                self.error()?;
            };
        }
        if self.memory.extra_info(self.alignment.cur_align) != SPAN_CODE {
            self.unsave()?;
            self.new_save_level(ALIGN_GROUP)?;
            if self.modes.mode() == -104 {
                self.packing.adjust_tail = self.alignment.cur_tail;
                self.packing.pre_adjust_tail = self.alignment.cur_pre_tail;
                u = self
                    .hpack(self.memory.link(self.modes.head()), Scaled(0), ADDITIONAL)?;
                w = self.memory.width(u);
                self.alignment.cur_tail = self.packing.adjust_tail;
                self.packing.adjust_tail = Pointer(0);
                self.alignment.cur_pre_tail = self.packing.pre_adjust_tail;
                self.packing.pre_adjust_tail = Pointer(0);
            } else {
                u = self
                    .vpackage(
                        self.memory.link(self.modes.head()),
                        Scaled(0),
                        ADDITIONAL,
                        Scaled(0),
                    )?;
                w = self.memory.height(u);
            };
            n = MIN_QUARTERWORD;
            if self.alignment.cur_span != self.alignment.cur_align {
                q = self.alignment.cur_span;
                loop {
                    n += 1;
                    q = self.memory.link(self.memory.link(q));
                    if q == self.alignment.cur_align {
                        break;
                    }
                };
                if n > MAX_QUARTERWORD {
                    return Err(Exit::Confusion(StrNumber(1313)));
                }
                q = self.alignment.cur_span;
                while self.memory.link(Pointer(self.memory.info(q))).0 < n {
                    q = Pointer(self.memory.info(q));
                }
                if self.memory.link(Pointer(self.memory.info(q))).0 > n {
                    s = self.get_node(SPAN_NODE_SIZE)?;
                    self.memory.set_info(s, self.memory.info(q));
                    self.memory.set_link(s, Pointer(n));
                    self.memory.set_info(q, s.0);
                    self.memory.set_width(s, w);
                } else if self.memory.width(Pointer(self.memory.info(q))) < w {
                    self.memory.set_width(Pointer(self.memory.info(q)), w);
                }
            } else if w > self.memory.width(self.alignment.cur_align) {
                self.memory.set_width(self.alignment.cur_align, w);
            }
            self.memory.set_type(u, UNSET_NODE);
            self.memory.set_subtype(u, n);
            if self.packing.total_stretch[3] != 0 {
                o = FILLL;
            } else if self.packing.total_stretch[2] != 0 {
                o = FILL;
            } else if self.packing.total_stretch[1] != 0 {
                o = FIL;
            } else {
                o = NORMAL;
            };
            self.memory.set_glue_order(u, o);
            self.memory.set_glue_stretch(u, self.packing.total_stretch[o as usize]);
            if self.packing.total_shrink[3] != 0 {
                o = FILLL;
            } else if self.packing.total_shrink[2] != 0 {
                o = FILL;
            } else if self.packing.total_shrink[1] != 0 {
                o = FIL;
            } else {
                o = NORMAL;
            };
            self.memory.set_glue_sign(u, GlueSign(o));
            self.memory.set_shift_amount(u, self.packing.total_shrink[o as usize]);
            self.modes.pop_nest(&mut self.memory);
            self.memory.set_link(self.modes.tail(), u);
            self.modes.set_tail(u);
            self.modes.prev_tail = self.modes.tail();
            let t4 = self
                .new_glue(
                    self.memory.llink(self.memory.link(self.alignment.cur_align)),
                )?;
            self.memory.set_link(self.modes.tail(), t4);
            self.modes.set_tail(self.memory.link(self.modes.tail()));
            self.memory.set_subtype(self.modes.tail(), 12);
            if self.memory.extra_info(self.alignment.cur_align) >= CR_CODE {
                ret = true;
                return Ok(ret);
            }
            self.init_span(p)?;
        }
        self.input.align_state = 1000000;
        loop {
            self.get_x_or_protected()?;
            if self.input.cur_cmd != SPACER {
                break;
            }
        };
        self.alignment.cur_align = p;
        self.init_col()?;
        ret = false;
        Ok(ret)
    }

    /// At the end of a row, we append an unset box to the current vlist (for
    /// `\halign`) or the current hlist (for `\valign`). This unset box
    /// contains the unset boxes for the columns, separated by the tabskip glue.
    /// Everything will be set later.
    ///
    /// §982
    pub fn fin_row(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        if self.modes.mode() == -104 {
            p = self.hpack(self.memory.link(self.modes.head()), Scaled(0), ADDITIONAL)?;
            self.modes.pop_nest(&mut self.memory);
            if self.alignment.cur_pre_head != self.alignment.cur_pre_tail {
                self.memory
                    .set_link(
                        self.modes.tail(),
                        self.memory.link(self.alignment.cur_pre_head),
                    );
                self.modes.set_tail(self.alignment.cur_pre_tail);
            }
            self.append_to_vlist(p)?;
            if self.alignment.cur_head != self.alignment.cur_tail {
                self.memory
                    .set_link(
                        self.modes.tail(),
                        self.memory.link(self.alignment.cur_head),
                    );
                self.modes.set_tail(self.alignment.cur_tail);
            }
        } else {
            p = self
                .vpackage(
                    self.memory.link(self.modes.head()),
                    Scaled(0),
                    ADDITIONAL,
                    Scaled(1073741823),
                )?;
            self.modes.pop_nest(&mut self.memory);
            self.memory.set_link(self.modes.tail(), p);
            self.modes.set_tail(p);
            self.modes.set_space_factor(1000);
        };
        self.memory.set_type(p, UNSET_NODE);
        self.memory.set_glue_stretch(p, Scaled(0));
        if self.equivalents.every_cr() != 0 {
            self.begin_token_list(self.equivalents.every_cr(), EVERY_CR_TEXT)?;
        }
        self.align_peek()?;
        Ok(())
    }

    /// Finally, we will reach the end of the alignment, and we can breathe a
    /// sigh of relief that memory hasn’t overflowed. All the unset boxes will now be
    /// set so that the columns line up, taking due account of spanned columns.
    ///
    /// §983
    pub fn fin_align(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut u: Pointer = Pointer(0);
        let mut v: Pointer = Pointer(0);
        let mut t: Scaled = Scaled(0);
        let mut w: Scaled = Scaled(0);
        let mut o: Scaled = Scaled(0);
        let mut n: Pointer = Pointer(0);
        let mut rule_save: Scaled = Scaled(0);
        let mut aux_save: MemoryWord = zero();
        if self.groups.cur_group != ALIGN_GROUP {
            return Err(Exit::Confusion(StrNumber(1314)));
        }
        self.unsave()?;
        if self.groups.cur_group != ALIGN_GROUP {
            return Err(Exit::Confusion(StrNumber(1315)));
        }
        self.unsave()?;
        if self.modes.nest[(self.modes.nest_ptr - 1) as usize].mode_field == MMODE {
            o = self.equivalents.display_indent();
        } else {
            o = Scaled(0);
        };
        q = self.memory.link(self.memory.preamble());
        loop {
            self.memory.flush_list(self.memory.u_part(q));
            self.memory.flush_list(self.memory.v_part(q));
            p = self.memory.link(self.memory.link(q));
            if self.memory.width(q) == -1073741824 {
                self.memory.set_width(q, Scaled(0));
                r = self.memory.link(q);
                s = self.memory.llink(r);
                if s != MEM_BOT {
                    self.memory
                        .set_glue_ref_count(
                            Pointer(MEM_BOT),
                            self.memory.glue_ref_count(Pointer(MEM_BOT)) + 1,
                        );
                    self.memory.delete_glue_ref(s);
                    self.memory.set_llink(r, Pointer(MEM_BOT));
                }
            }
            if self.memory.info(q) != 4999990 {
                t = self.memory.width(q)
                    + self.memory.width(self.memory.llink(self.memory.link(q)));
                r = Pointer(self.memory.info(q));
                s = Pointer(4999990);
                self.memory.set_info(s, p.0);
                n = Pointer(1);
                loop {
                    self.memory.set_width(r, self.memory.width(r) - t);
                    u = Pointer(self.memory.info(r));
                    while self.memory.link(r) > n {
                        s = Pointer(self.memory.info(s));
                        n = self.memory.link(Pointer(self.memory.info(s))) + 1;
                    }
                    if self.memory.link(r) < n {
                        self.memory.set_info(r, self.memory.info(s));
                        self.memory.set_info(s, r.0);
                        self.memory.set_link(r, self.memory.link(r) - 1);
                        s = r;
                    } else {
                        if self.memory.width(r)
                            > self.memory.width(Pointer(self.memory.info(s)))
                        {
                            self.memory
                                .set_width(
                                    Pointer(self.memory.info(s)),
                                    self.memory.width(r),
                                );
                        }
                        self.memory.free_node(r, SPAN_NODE_SIZE);
                    };
                    r = u;
                    if r == 4999990 {
                        break;
                    }
                };
            }
            self.memory.set_type(q, UNSET_NODE);
            self.memory.set_subtype(q, MIN_QUARTERWORD);
            self.memory.set_height(q, Scaled(0));
            self.memory.set_depth(q, Scaled(0));
            self.memory.set_glue_order(q, NORMAL);
            self.memory.set_glue_sign(q, GlueSign(NORMAL));
            self.memory.set_glue_stretch(q, Scaled(0));
            self.memory.set_shift_amount(q, Scaled(0));
            q = p;
            if q == 0 {
                break;
            }
        };
        self.groups.save_ptr -= 2;
        self.packing.pack_begin_line = -self.modes.mode_line();
        if self.modes.mode() == -1 {
            rule_save = self.equivalents.overfull_rule();
            self.equivalents.set_overfull_rule(Scaled(0));
            p = self
                .hpack(
                    self.memory.preamble(),
                    Scaled(self.groups.saved(1)),
                    self.groups.saved(0),
                )?;
            self.equivalents.set_overfull_rule(rule_save);
        } else {
            q = self.memory.link(self.memory.preamble());
            loop {
                self.memory.set_height(q, self.memory.width(q));
                self.memory.set_width(q, Scaled(0));
                q = self.memory.link(self.memory.link(q));
                if q == 0 {
                    break;
                }
            };
            p = self
                .vpackage(
                    self.memory.preamble(),
                    Scaled(self.groups.saved(1)),
                    self.groups.saved(0),
                    Scaled(1073741823),
                )?;
            q = self.memory.link(self.memory.preamble());
            loop {
                self.memory.set_width(q, self.memory.height(q));
                self.memory.set_height(q, Scaled(0));
                q = self.memory.link(self.memory.link(q));
                if q == 0 {
                    break;
                }
            };
        };
        self.packing.pack_begin_line = 0;
        q = self.memory.link(self.modes.head());
        s = self.modes.head();
        while q != 0 {
            if !self.memory.is_char_node(q) {
                if self.memory.type_(q) == UNSET_NODE {
                    if self.modes.mode() == -1 {
                        self.memory.set_type(q, HLIST_NODE);
                        self.memory.set_width(q, self.memory.width(p));
                        if self.modes.nest[(self.modes.nest_ptr - 1) as usize].mode_field
                            == MMODE
                        {
                            self.memory.set_subtype(q, 2);
                        }
                    } else {
                        self.memory.set_type(q, VLIST_NODE);
                        self.memory.set_height(q, self.memory.height(p));
                    };
                    self.memory.set_glue_order(q, self.memory.glue_order(p));
                    self.memory.set_glue_sign(q, self.memory.glue_sign(p));
                    self.memory.set_glue_set(q, self.memory.glue_set(p));
                    self.memory.set_shift_amount(q, o);
                    r = self.memory.link(self.memory.list_ptr(q));
                    s = self.memory.link(self.memory.list_ptr(p));
                    loop {
                        n = Pointer(self.memory.subtype(r));
                        t = self.memory.width(s);
                        w = t;
                        u = Pointer(4999995);
                        self.memory.set_subtype(r, 0);
                        while n > MIN_QUARTERWORD {
                            n -= 1;
                            s = self.memory.link(s);
                            v = self.memory.llink(s);
                            let t0 = self.new_glue(v)?;
                            self.memory.set_link(u, t0);
                            u = self.memory.link(u);
                            self.memory.set_subtype(u, 12);
                            t += self.memory.width(v);
                            if self.memory.glue_sign(p) == STRETCHING {
                                if self.memory.type_(v).0 == self.memory.glue_order(p) {
                                    t
                                        += Scaled(
                                            round(
                                                self.memory.glue_set(p) * self.memory.stretch(v).0 as f64,
                                            ),
                                        );
                                }
                            } else if self.memory.glue_sign(p) == SHRINKING {
                                if self.memory.subtype(v) == self.memory.glue_order(p) {
                                    t
                                        -= Scaled(
                                            round(
                                                self.memory.glue_set(p) * self.memory.shrink(v).0 as f64,
                                            ),
                                        );
                                }
                            }
                            s = self.memory.link(s);
                            let t1 = self.new_null_box()?;
                            self.memory.set_link(u, t1);
                            u = self.memory.link(u);
                            t += self.memory.width(s);
                            if self.modes.mode() == -1 {
                                self.memory.set_width(u, self.memory.width(s));
                            } else {
                                self.memory.set_type(u, VLIST_NODE);
                                self.memory.set_height(u, self.memory.width(s));
                            };
                        }
                        if self.modes.mode() == -1 {
                            self.memory.set_height(r, self.memory.height(q));
                            self.memory.set_depth(r, self.memory.depth(q));
                            if t == self.memory.width(r) {
                                self.memory.set_glue_sign(r, GlueSign(NORMAL));
                                self.memory.set_glue_order(r, NORMAL);
                                self.memory.set_glue_set(r, 0.0);
                            } else if t > self.memory.width(r) {
                                self.memory.set_glue_sign(r, STRETCHING);
                                if self.memory.glue_stretch(r) == 0 {
                                    self.memory.set_glue_set(r, 0.0);
                                } else {
                                    self.memory
                                        .set_glue_set(
                                            r,
                                            (t - self.memory.width(r)).0 as f64
                                                / self.memory.glue_stretch(r).0 as f64,
                                        );
                                };
                            } else {
                                self.memory.set_glue_order(r, self.memory.glue_sign(r).0);
                                self.memory.set_glue_sign(r, SHRINKING);
                                if self.memory.shift_amount(r) == 0 {
                                    self.memory.set_glue_set(r, 0.0);
                                } else if self.memory.glue_order(r) == NORMAL
                                    && self.memory.width(r) - t > self.memory.shift_amount(r)
                                {
                                    self.memory.set_glue_set(r, 1.0);
                                } else {
                                    self.memory
                                        .set_glue_set(
                                            r,
                                            (self.memory.width(r) - t).0 as f64
                                                / self.memory.shift_amount(r).0 as f64,
                                        );
                                };
                            };
                            self.memory.set_width(r, w);
                            self.memory.set_type(r, HLIST_NODE);
                        } else {
                            self.memory.set_width(r, self.memory.width(q));
                            if t == self.memory.height(r) {
                                self.memory.set_glue_sign(r, GlueSign(NORMAL));
                                self.memory.set_glue_order(r, NORMAL);
                                self.memory.set_glue_set(r, 0.0);
                            } else if t > self.memory.height(r) {
                                self.memory.set_glue_sign(r, STRETCHING);
                                if self.memory.glue_stretch(r) == 0 {
                                    self.memory.set_glue_set(r, 0.0);
                                } else {
                                    self.memory
                                        .set_glue_set(
                                            r,
                                            (t - self.memory.height(r)).0 as f64
                                                / self.memory.glue_stretch(r).0 as f64,
                                        );
                                };
                            } else {
                                self.memory.set_glue_order(r, self.memory.glue_sign(r).0);
                                self.memory.set_glue_sign(r, SHRINKING);
                                if self.memory.shift_amount(r) == 0 {
                                    self.memory.set_glue_set(r, 0.0);
                                } else if self.memory.glue_order(r) == NORMAL
                                    && self.memory.height(r) - t > self.memory.shift_amount(r)
                                {
                                    self.memory.set_glue_set(r, 1.0);
                                } else {
                                    self.memory
                                        .set_glue_set(
                                            r,
                                            (self.memory.height(r) - t).0 as f64
                                                / self.memory.shift_amount(r).0 as f64,
                                        );
                                };
                            };
                            self.memory.set_height(r, w);
                            self.memory.set_type(r, VLIST_NODE);
                        };
                        self.memory.set_shift_amount(r, Scaled(0));
                        if u != 4999995 {
                            self.memory.set_link(u, self.memory.link(r));
                            self.memory.set_link(r, self.memory.link(Pointer(4999995)));
                            r = u;
                        }
                        r = self.memory.link(self.memory.link(r));
                        s = self.memory.link(self.memory.link(s));
                        if r == 0 {
                            break;
                        }
                    };
                } else if self.memory.type_(q) == RULE_NODE {
                    if self.memory.width(q) == -1073741824 {
                        self.memory.set_width(q, self.memory.width(p));
                    }
                    if self.memory.height(q) == -1073741824 {
                        self.memory.set_height(q, self.memory.height(p));
                    }
                    if self.memory.depth(q) == -1073741824 {
                        self.memory.set_depth(q, self.memory.depth(p));
                    }
                    if o != 0 {
                        r = self.memory.link(q);
                        self.memory.set_link(q, Pointer(0));
                        q = self.hpack(q, Scaled(0), ADDITIONAL)?;
                        self.memory.set_shift_amount(q, o);
                        self.memory.set_link(q, r);
                        self.memory.set_link(s, q);
                    }
                }
            }
            s = q;
            q = self.memory.link(q);
        }
        self.memory.flush_node_list(p)?;
        self.alignment.pop_alignment(&mut self.input, &mut self.memory);
        aux_save = self.modes.cur_list.aux_field;
        p = self.memory.link(self.modes.head());
        q = self.modes.tail();
        self.modes.pop_nest(&mut self.memory);
        if self.modes.mode() == MMODE {
            self.do_assignments()?;
            if self.input.cur_cmd != MATH_SHIFT {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(1577, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = StrNumber(1294);
                self.errors.help_line[0] = StrNumber(1295);
                self.back_error()?;
            } else {
                self.get_x_token()?;
                if self.input.cur_cmd != MATH_SHIFT {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1573, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = StrNumber(1574);
                    self.errors.help_line[0] = StrNumber(1575);
                    self.back_error()?;
                }
            };
            self.memory.flush_node_list(self.modes.lr_box())?;
            self.modes.pop_nest(&mut self.memory);
            self.modes.prev_tail = self.modes.tail();
            let t2 = self.new_penalty(self.equivalents.pre_display_penalty())?;
            self.memory.set_link(self.modes.tail(), t2);
            self.modes.set_tail(self.memory.link(self.modes.tail()));
            self.modes.prev_tail = self.modes.tail();
            let t3 = self.new_param_glue(ABOVE_DISPLAY_SKIP_CODE)?;
            self.memory.set_link(self.modes.tail(), t3);
            self.modes.set_tail(self.memory.link(self.modes.tail()));
            self.memory.set_link(self.modes.tail(), p);
            if p != 0 {
                self.modes.set_tail(q);
            }
            self.modes.prev_tail = self.modes.tail();
            let t4 = self.new_penalty(self.equivalents.post_display_penalty())?;
            self.memory.set_link(self.modes.tail(), t4);
            self.modes.set_tail(self.memory.link(self.modes.tail()));
            self.modes.prev_tail = self.modes.tail();
            let t5 = self.new_param_glue(BELOW_DISPLAY_SKIP_CODE)?;
            self.memory.set_link(self.modes.tail(), t5);
            self.modes.set_tail(self.memory.link(self.modes.tail()));
            self.modes.set_prev_depth(aux_save.int());
            self.resume_after_display()?;
        } else {
            self.modes.cur_list.aux_field = aux_save;
            self.memory.set_link(self.modes.tail(), p);
            if p != 0 {
                self.modes.set_tail(q);
            }
            if self.modes.mode() == VMODE {
                self.build_page()?;
            }
        };
        Ok(())
    }

    /// The tricky part about alignments is getting the templates into the
    /// scanner at the right time, and recovering control when a row or column
    /// is finished.
    ///
    /// We usually begin a row after each `\cr` has been sensed, unless that
    /// `\cr` is followed by `\noalign` or by the right brace that terminates
    /// the alignment. The `align_peek` routine is used to look ahead and do
    /// the right thing; it either gets a new row started, or gets a `\noalign`
    /// started, or finishes off the alignment.
    ///
    /// §968
    pub fn align_peek(&mut self) -> Result<(), Exit> {
        'l20_loop: loop {
            self.input.align_state = 1000000;
            loop {
                self.get_x_or_protected()?;
                if self.input.cur_cmd != SPACER {
                    break;
                }
            };
            if self.input.cur_cmd == NO_ALIGN {
                self.scan_left_brace()?;
                self.new_save_level(NO_ALIGN_GROUP)?;
                if self.modes.mode() == -1 {
                    self.normal_paragraph()?;
                }
            } else if self.input.cur_cmd == RIGHT_BRACE {
                self.fin_align()?;
            } else if self.input.cur_cmd == CAR_RET && self.input.cur_chr == CR_CR_CODE {
                continue 'l20_loop;
            } else {
                self.init_row()?;
                self.init_col()?;
            };
            break 'l20_loop;
        };
        Ok(())
    }
}
