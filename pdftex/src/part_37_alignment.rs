//! Part 37: Alignment
//!
//! # §951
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
//! (0) When ‘`\halign to 300pt{`’ is scanned, the `scan_spec` routine
//! places the 300pt dimension onto the `save_stack`, and an `align_group`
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
//! These “alignrecord” entries have the same size as an `unset_node`,
//! since they will later be converted into such nodes. However, at the
//! moment they have no `type` or `subtype` fields; they have `info` fields
//! instead, and these `info` fields are initially set to the value `end_span`,
//! for reasons explained below. Furthermore, the alignrecord nodes have no
//! `height` or `depth` fields; these are renamed `u_part` and `v_part`,
//! and they point to token lists for the templates of the alignment.
//! For example, the `u_part` field in the first alignrecord points to the
//! token list ‘`u1`’, i.e., the template preceding the ‘`#`’ for column 1.
//!
//! (2) TeX now looks at what follows the `\cr` that ended the preamble.
//! It is not ‘`\noalign`’ or ‘`\omit`’, so this input is put back to
//! be read again, and the template ‘`u1`’ is fed to the scanner. Just
//! before reading ‘`u1`’, TeX goes into restricted horizontal mode.
//! Just after reading ‘`u1`’, TeX will see ‘`a1`’, and then (when the
//! `&` is sensed) TeX will see ‘`v1`’. Then TeX scans an `endv`
//! token, indicating the end of a column. At this point an `unset_node` is
//! created, containing the contents of the current hlist (i.e., ‘`u1a1v1`’).
//! The natural width of this unset node replaces the `width` field of the
//! alignrecord for column 1; in general, the alignrecords will record the
//! maximum natural width that has occurred so far in a given column.
//!
//! (3) Since ‘`\omit`’ follows the ‘`&`’, the templates for column 2
//! are now bypassed. Again TeX goes into restricted horizontal mode and
//! makes an `unset_node` from the resulting hlist; but this time the
//! hlist contains simply ‘`a2`’. The natural width of the new unset box
//! is remembered in the `width` field of the alignrecord for column 2.
//!
//! (4) A third `unset_node` is created for column 3, using essentially the
//! mechanism that worked for column 1; this unset box contains ‘`u3\vrule v3`’. The vertical rule in this case has running dimensions that will later
//! extend to the height and depth of the whole first row, since each `unset_node`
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
//! mode, and `no_align_group` will be on `save_stack`.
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
//! in a “span node,” which we will explain later; the `info` field of the
//! alignrecord for column 1 now points to the new span node, and the `info`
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
//! # §952
//!
//! We have mentioned that alignrecords contain no `height` or `depth` fields.
//! Their `glue_sign` and `glue_order` are pre-empted as well, since it
//! is necessary to store information about what to do when a template ends.
//! This information is called the `extra_info` field.
//!
//! # §953
//!
//! Alignments can occur within alignments, so a small stack is used to access
//! the alignrecord information. At each level we have a `preamble` pointer,
//! indicating the beginning of the preamble list; a `cur_align` pointer,
//! indicating the current position in the preamble list; a `cur_span` pointer,
//! indicating the value of `cur_align` at the beginning of a sequence of
//! spanned columns; a `cur_loop` pointer, indicating the tabskip glue before
//! an alignrecord that should be copied next if the current list is extended;
//! and the `align_state` variable, which indicates the nesting of braces so
//! that `\cr` and `\span` and tab marks are properly intercepted.
//! There also are pointers `cur_head` and `cur_tail` to the head and tail
//! of a list of adjustments being moved out from horizontal mode to
//! vertical mode.
//!
//! The current values of these seven quantities appear in global variables;
//! when they have to be pushed down, they are stored in 5-word nodes, and
//! `align_ptr` points to the topmost such node.
//!
//! # §954
//!
//! The `align_state` and `preamble` variables are initialized elsewhere.
//!
//! # §956
//!
//! TeX has eight procedures that govern alignments: `init_align` and
//! `fin_align` are used at the very beginning and the very end; `init_row` and
//! `fin_row` are used at the beginning and end of individual rows; `init_span`
//! is used at the beginning of a sequence of spanned columns (possibly involving
//! only one column); `init_col` and `fin_col` are used at the beginning and
//! end of individual columns; and `align_peek` is used after `\cr` to see
//! whether the next item is `\noalign`.
//!
//! We shall consider these routines in the order they are first used during
//! the course of a complete `\halign`, namely `init_align`, `align_peek`,
//! `init_row`, `init_span`, `init_col`, `fin_col`, `fin_row`, `fin_align`.
//!
//! # §958
//!
//! In vertical modes, `prev_depth` already has the correct value. But
//! if we are in `mmode` (displayed formula mode), we reach out to the
//! enclosing vertical mode for the `prev_depth` value that produces the
//! correct baseline calculations.
//!
//! # §959
//!
//! When `\halign` is used as a displayed formula, there should be
//! no other pieces of mlists present.
//!
//! # §963
//!
//! We enter ‘`\span`’ into `eqtb` with `tab_mark` as its command code,
//! and with `span_code` as the command modifier. This makes TeX interpret it
//! essentially the same as an alignment delimiter like ‘`&`’, yet it is
//! recognizably different when we need to distinguish it from a normal delimiter.
//! It also turns out to be useful to give a special `cr_code` to ‘`\cr`’,
//! and an even larger `cr_cr_code` to ‘`\crcr`’.
//!
//! The end of a template is represented by two “frozen” control sequences
//! called `\endtemplate`. The first has the command code `end_template`, which
//! is `>outer_call`, so it will not easily disappear in the presence of errors.
//! The `get_x_token` routine converts the first into the second, which has `endv`
//! as its command code.
//!
//! # §966
//!
//! Spaces are eliminated from the beginning of a template.
//!
//! # §972
//!
//! The scanner sets `align_state` to zero when the `⟨u_j⟩` template ends. When
//! a subsequent `\cr` or `\span` or tab mark occurs with `align_state=0`,
//! the scanner activates the following code, which fires up the `⟨v_j⟩` template.
//! We need to remember the `cur_chr`, which is either `cr_cr_code`, `cr_code`,
//! `span_code`, or a character code, depending on how the column text has ended.
//!
//! This part of the program had better not be activated when the preamble
//! to another alignment is being scanned, or when no alignment preamble is active.
//!
//! # §973
//!
//! The token list `omit_template` just referred to is a constant token
//! list that contains the special control sequence `\endtemplate` only.
//!
//! # §980
//!
//! A span node is a 2-word record containing `width`, `info`, and `link`
//! fields. The `link` field is not really a link, it indicates the number of
//! spanned columns; the `info` field points to a span node for the same
//! starting column, having a greater extent of spanning, or to `end_span`,
//! which has the largest possible `link` field; the `width` field holds the
//! largest natural width corresponding to a particular set of spanned columns.
//!
//! A list of the maximum widths so far, for spanned columns starting at a
//! given column, begins with the `info` field of the alignrecord for that
//! column.
//!
//! # §984
//!
//! It’s time now to dismantle the preamble list and to compute the column
//! widths. Let `w_ij` be the maximum of the natural widths of all entries
//! that span columns `i` through `j`, inclusive. The alignrecord for column `i`
//! contains `w_ii` in its `width` field, and there is also a linked list of
//! the nonzero `w_ij` for increasing `j`, accessible via the `info` field;
//! these span nodes contain the value `j-i+min_quarterword` in their
//! `link` fields. The values of `w_ii` were initialized to `null_flag`, which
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
//! # §986
//!
//! Merging of two span-node lists is a typical exercise in the manipulation of
//! linearly linked data structures. The essential invariant in the following
//! `repeat` loop is that we want to dispense with node `r`, in `q`’s list,
//! and `u` is its successor; all nodes of `p`’s list up to and including `s`
//! have been processed, and the successor of `s` matches `r` or precedes `r`
//! or follows `r`, according as `link(r)=n` or `link(r)>n` or `link(r)<n`.
//!
//! # §987
//!
//! Now the preamble list has been converted to a list of alternating unset
//! boxes and tabskip glue, where the box widths are equal to the final
//! column sizes. In case of `\valign`, we change the widths to heights,
//! so that a correct error message will be produced if the alignment is
//! overfull or underfull.
//!
//! # §990
//!
//! The unset box `q` represents a row that contains one or more unset boxes,
//! depending on how soon `\cr` occurred in that row.
//!
//! # §991
//!
//! A box made from spanned columns will be followed by tabskip glue nodes and
//! by empty boxes as if there were no spanning. This permits perfect alignment
//! of subsequent entries, and it prevents values that depend on floating point
//! arithmetic from entering into the dimensions of any boxes.
//!
//! # §995
//!
//! We now have a completed alignment, in the list that starts at `head`
//! and ends at `tail`. This list will be merged with the one that encloses
//! it. (In case the enclosing mode is `mmode`, for displayed formulas,
//! we will need to insert glue before and after the display; that part of the
//! program will be deferred until we’re more familiar with such operations.)
//!
//! In restricted horizontal mode, the `clang` part of `aux` is undefined;
//! an over-cautious Pascal runtime system may complain about this.
use super::*;
/// Number of `mem` words to save alignment states.
///
/// §953
pub const ALIGN_STACK_NODE_SIZE: i32 = 6;
/// Distinct from `span_code` and from any character.
///
/// §963
pub const CR_CODE: i32 = 257;
/// This distinguishes `\crcr` from `\cr`.
///
/// §963
pub const CR_CR_CODE: i32 = 258;
/// Distinct from any character.
///
/// §963
pub const SPAN_CODE: i32 = 256;
/// Number of `mem` words for a span node.
///
/// §980
pub const SPAN_NODE_SIZE: i32 = 2;
impl Tex {
    /// Pointer to `⟨u_j⟩` token list.
    ///
    /// §952
    pub fn u_part(&self, p: i32) -> i32 {
        self.mem[(p + HEIGHT_OFFSET) as usize].int()
    }
    /// Pointer to `⟨u_j⟩` token list.
    ///
    /// §952
    pub fn set_u_part(&mut self, p: i32, v: i32) {
        self.mem[(p + HEIGHT_OFFSET) as usize].set_int(v);
    }
    /// Pointer to `⟨v_j⟩` token list.
    ///
    /// §952
    pub fn v_part(&self, p: i32) -> i32 {
        self.mem[(p + DEPTH_OFFSET) as usize].int()
    }
    /// Pointer to `⟨v_j⟩` token list.
    ///
    /// §952
    pub fn set_v_part(&mut self, p: i32, v: i32) {
        self.mem[(p + DEPTH_OFFSET) as usize].set_int(v);
    }
    /// Info to remember during template.
    ///
    /// §952
    pub fn extra_info(&self, p: i32) -> i32 {
        self.info(p + LIST_OFFSET)
    }
    /// Info to remember during template.
    ///
    /// §952
    pub fn set_extra_info(&mut self, p: i32, v: i32) {
        self.set_info(p + LIST_OFFSET, v);
    }
    /// The current preamble list.
    ///
    /// §953
    pub fn preamble(&self) -> i32 {
        self.link(4999991)
    }
    /// The current preamble list.
    ///
    /// §953
    pub fn set_preamble(&mut self, v: i32) {
        self.set_link(4999991, v);
    }
    /// Alignment stack maintenance is handled by a pair of trivial routines
    /// called `push_alignment` and `pop_alignment`.
    ///
    /// §955
    pub fn push_alignment(&mut self) {
        let mut p: i32 = 0;
        p = self.get_node(ALIGN_STACK_NODE_SIZE);
        self.set_link(p, self.align_ptr);
        self.set_info(p, self.cur_align);
        self.set_llink(p, self.preamble());
        self.set_rlink(p, self.cur_span);
        self.mem[(p + 2) as usize].set_int(self.cur_loop);
        self.mem[(p + 3) as usize].set_int(self.align_state);
        self.set_info(p + 4, self.cur_head);
        self.set_link(p + 4, self.cur_tail);
        self.set_info(p + 5, self.cur_pre_head);
        self.set_link(p + 5, self.cur_pre_tail);
        self.align_ptr = p;
        self.cur_head = self.get_avail();
        self.cur_pre_head = self.get_avail();
    }
    /// §955
    pub fn pop_alignment(&mut self) {
        let mut p: i32 = 0;
        self.set_link(self.cur_head, self.avail);
        self.avail = self.cur_head;
        self.dyn_used -= 1;
        self.set_link(self.cur_pre_head, self.avail);
        self.avail = self.cur_pre_head;
        self.dyn_used -= 1;
        p = self.align_ptr;
        self.cur_tail = self.link(p + 4);
        self.cur_head = self.info(p + 4);
        self.cur_pre_tail = self.link(p + 5);
        self.cur_pre_head = self.info(p + 5);
        self.align_state = self.mem[(p + 3) as usize].int();
        self.cur_loop = self.mem[(p + 2) as usize].int();
        self.cur_span = self.rlink(p);
        self.set_preamble(self.llink(p));
        self.cur_align = self.info(p);
        self.align_ptr = self.link(p);
        self.free_node(p, ALIGN_STACK_NODE_SIZE);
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
    pub fn get_preamble_token(&mut self) {
        'l20_loop: loop {
            self.get_token();
            while self.cur_chr == SPAN_CODE && self.cur_cmd == TAB_MARK {
                self.get_token();
                if self.cur_cmd > MAX_COMMAND {
                    self.expand();
                    self.get_token();
                }
            }
            if self.cur_cmd == ENDV {
                self.fatal_error(671);
            }
            if self.cur_cmd == ASSIGN_GLUE && self.cur_chr == 626639 {
                self.scan_optional_equals();
                self.scan_glue(GLUE_VAL);
                if self.global_defs() > 0 {
                    self.geq_define(626639, GLUE_REF, self.cur_val);
                } else {
                    self.eq_define(626639, GLUE_REF, self.cur_val);
                };
                continue 'l20_loop;
            }
            break 'l20_loop;
        };
    }
    /// When `\halign` or `\valign` has been scanned in an appropriate
    /// mode, TeX calls `init_align`, whose task is to get everything off to a
    /// good start. This mostly involves scanning the preamble and putting its
    /// information into the preamble list.
    ///
    /// §957
    pub fn init_align(&mut self) {
        let mut save_cs_ptr: i32 = 0;
        let mut p: i32 = 0;
        save_cs_ptr = self.cur_cs;
        self.push_alignment();
        self.align_state = -1000000;
        if self.mode() == MMODE
            && (self.tail() != self.head() || self.incompleat_noad() != 0)
        {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(770);
            self.print_esc(590);
            self.print(1293);
            self.help_ptr = 3;
            self.help_line[2] = 1294;
            self.help_line[1] = 1295;
            self.help_line[0] = 1296;
            self.error();
            self.flush_math();
        }
        self.push_nest();
        if self.mode() == MMODE {
            self.set_mode(-1);
            self.set_prev_depth(
                self.nest[(self.nest_ptr - 2) as usize].aux_field.int(),
            );
        } else if self.mode() > 0 {
            self.set_mode(-self.mode());
        }
        self.scan_spec(ALIGN_GROUP, false);
        self.set_preamble(0);
        self.cur_align = 4999991;
        self.cur_loop = 0;
        self.scanner_status = ALIGNING;
        self.warning_index = save_cs_ptr;
        self.align_state = -1000000;
        'l30: loop {
            'l32: {
                let t3 = self.new_param_glue(TAB_SKIP_CODE);
                self.set_link(self.cur_align, t3);
                self.cur_align = self.link(self.cur_align);
                if self.cur_cmd == CAR_RET {
                    break 'l30;
                }
                p = 4999995;
                self.set_link(p, 0);
                'l31: loop {
                    self.get_preamble_token();
                    if self.cur_cmd == MAC_PARAM {
                        break 'l31;
                    }
                    if self.cur_cmd <= CAR_RET && self.cur_cmd >= TAB_MARK
                        && self.align_state == -1000000
                    {
                        if p == 4999995 && self.cur_loop == 0
                            && self.cur_cmd == TAB_MARK
                        {
                            self.cur_loop = self.cur_align;
                        } else {
                            if self.interaction == ERROR_STOP_MODE {}
                            self.print_nl(264);
                            self.print(1302);
                            self.help_ptr = 3;
                            self.help_line[2] = 1303;
                            self.help_line[1] = 1304;
                            self.help_line[0] = 1305;
                            self.back_error();
                            break 'l31;
                        };
                    } else if self.cur_cmd != SPACER || p != 4999995 {
                        let t4 = self.get_avail();
                        self.set_link(p, t4);
                        p = self.link(p);
                        self.set_info(p, self.cur_tok);
                    }
                };
                let t1 = self.new_null_box();
                self.set_link(self.cur_align, t1);
                self.cur_align = self.link(self.cur_align);
                self.set_info(self.cur_align, 4999990);
                self.set_width(self.cur_align, -1073741824);
                self.set_u_part(self.cur_align, self.link(4999995));
                p = 4999995;
                self.set_link(p, 0);
                loop {
                    'l22_loop: loop {
                        self.get_preamble_token();
                        if self.cur_cmd <= CAR_RET && self.cur_cmd >= TAB_MARK
                            && self.align_state == -1000000
                        {
                            break 'l32;
                        }
                        if self.cur_cmd == MAC_PARAM {
                            if self.interaction == ERROR_STOP_MODE {}
                            self.print_nl(264);
                            self.print(1306);
                            self.help_ptr = 3;
                            self.help_line[2] = 1303;
                            self.help_line[1] = 1304;
                            self.help_line[0] = 1307;
                            self.error();
                            continue 'l22_loop;
                        }
                        let t2 = self.get_avail();
                        self.set_link(p, t2);
                        p = self.link(p);
                        self.set_info(p, self.cur_tok);
                        break 'l22_loop;
                    };
                };
            };
            let t0 = self.get_avail();
            self.set_link(p, t0);
            p = self.link(p);
            self.set_info(p, 619614);
            self.set_v_part(self.cur_align, self.link(4999995));
        };
        self.scanner_status = NORMAL;
        self.new_save_level(ALIGN_GROUP);
        if self.every_cr() != 0 {
            self.begin_token_list(self.every_cr(), EVERY_CR_TEXT);
        }
        self.align_peek();
    }
    /// The parameter to `init_span` is a pointer to the alignrecord where the
    /// next column or group of columns will begin. A new semantic level is
    /// entered, so that the columns will generate a list for subsequent packaging.
    ///
    /// §970
    pub fn init_span(&mut self, mut p: i32) {
        self.push_nest();
        if self.mode() == -104 {
            self.set_space_factor(1000);
        } else {
            self.set_prev_depth(self.pdf_ignored_dimen());
            self.normal_paragraph();
        };
        self.cur_span = p;
    }
    /// To start a row (i.e., a ‘row’ that rhymes with ‘dough’ but not with ‘bough’),
    /// we enter a new semantic level, copy the first tabskip glue, and change
    /// from internal vertical mode to restricted horizontal mode or vice versa.
    /// The `space_factor` and `prev_depth` are not used on this semantic level,
    /// but we clear them to zero just to be tidy.
    ///
    /// §969
    pub fn init_row(&mut self) {
        self.push_nest();
        self.set_mode(-105 - self.mode());
        if self.mode() == -104 {
            self.set_space_factor(0);
        } else {
            self.set_prev_depth(0);
        };
        self.prev_tail = self.tail();
        let t0 = self.new_glue(self.llink(self.preamble()));
        self.set_link(self.tail(), t0);
        self.set_tail(self.link(self.tail()));
        self.set_subtype(self.tail(), 12);
        self.cur_align = self.link(self.preamble());
        self.cur_tail = self.cur_head;
        self.cur_pre_tail = self.cur_pre_head;
        self.init_span(self.cur_align);
    }
    /// When a column begins, we assume that `cur_cmd` is either `omit` or else
    /// the current token should be put back into the input until the `⟨u_j⟩`
    /// template has been scanned.  (Note that `cur_cmd` might be `tab_mark` or
    /// `car_ret`.)  We also assume that `align_state` is approximately 1000000 at
    /// this time.  We remain in the same mode, and start the template if it is
    /// called for.
    ///
    /// §971
    pub fn init_col(&mut self) {
        self.set_extra_info(self.cur_align, self.cur_cmd);
        if self.cur_cmd == OMIT {
            self.align_state = 0;
        } else {
            self.back_input();
            self.begin_token_list(self.u_part(self.cur_align), U_TEMPLATE);
        };
    }
    /// When the `endv` command at the end of a `⟨v_j⟩` template comes through the
    /// scanner, things really start to happen; and it is the `fin_col` routine
    /// that makes them happen. This routine returns `true` if a row as well as a
    /// column has been finished.
    ///
    /// §974
    pub fn fin_col(&mut self) -> bool {
        let mut ret: bool = false;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut s: i32 = 0;
        let mut u: i32 = 0;
        let mut w: i32 = 0;
        let mut o: i32 = 0;
        let mut n: i32 = 0;
        if self.cur_align == 0 {
            self.confusion(1308);
        }
        q = self.link(self.cur_align);
        if q == 0 {
            self.confusion(1308);
        }
        if self.align_state < 500000 {
            self.fatal_error(671);
        }
        p = self.link(q);
        if p == 0 && self.extra_info(self.cur_align) < CR_CODE {
            if self.cur_loop != 0 {
                let t0 = self.new_null_box();
                self.set_link(q, t0);
                p = self.link(q);
                self.set_info(p, 4999990);
                self.set_width(p, -1073741824);
                self.cur_loop = self.link(self.cur_loop);
                q = 4999995;
                r = self.u_part(self.cur_loop);
                while r != 0 {
                    let t1 = self.get_avail();
                    self.set_link(q, t1);
                    q = self.link(q);
                    self.set_info(q, self.info(r));
                    r = self.link(r);
                }
                self.set_link(q, 0);
                self.set_u_part(p, self.link(4999995));
                q = 4999995;
                r = self.v_part(self.cur_loop);
                while r != 0 {
                    let t2 = self.get_avail();
                    self.set_link(q, t2);
                    q = self.link(q);
                    self.set_info(q, self.info(r));
                    r = self.link(r);
                }
                self.set_link(q, 0);
                self.set_v_part(p, self.link(4999995));
                self.cur_loop = self.link(self.cur_loop);
                let t3 = self.new_glue(self.llink(self.cur_loop));
                self.set_link(p, t3);
                self.set_subtype(self.link(p), 12);
            } else {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(1309);
                self.print_esc(1298);
                self.help_ptr = 3;
                self.help_line[2] = 1310;
                self.help_line[1] = 1311;
                self.help_line[0] = 1312;
                self.set_extra_info(self.cur_align, CR_CODE);
                self.error();
            };
        }
        if self.extra_info(self.cur_align) != SPAN_CODE {
            self.unsave();
            self.new_save_level(ALIGN_GROUP);
            if self.mode() == -104 {
                self.adjust_tail = self.cur_tail;
                self.pre_adjust_tail = self.cur_pre_tail;
                u = self.hpack(self.link(self.head()), 0, ADDITIONAL);
                w = self.width(u);
                self.cur_tail = self.adjust_tail;
                self.adjust_tail = 0;
                self.cur_pre_tail = self.pre_adjust_tail;
                self.pre_adjust_tail = 0;
            } else {
                u = self.vpackage(self.link(self.head()), 0, ADDITIONAL, 0);
                w = self.height(u);
            };
            n = MIN_QUARTERWORD;
            if self.cur_span != self.cur_align {
                q = self.cur_span;
                loop {
                    n += 1;
                    q = self.link(self.link(q));
                    if q == self.cur_align {
                        break;
                    }
                };
                if n > MAX_QUARTERWORD {
                    self.confusion(1313);
                }
                q = self.cur_span;
                while self.link(self.info(q)) < n {
                    q = self.info(q);
                }
                if self.link(self.info(q)) > n {
                    s = self.get_node(SPAN_NODE_SIZE);
                    self.set_info(s, self.info(q));
                    self.set_link(s, n);
                    self.set_info(q, s);
                    self.set_width(s, w);
                } else if self.width(self.info(q)) < w {
                    self.set_width(self.info(q), w);
                }
            } else if w > self.width(self.cur_align) {
                self.set_width(self.cur_align, w);
            }
            self.set_type(u, UNSET_NODE);
            self.set_subtype(u, n);
            if self.total_stretch[3] != 0 {
                o = FILLL;
            } else if self.total_stretch[2] != 0 {
                o = FILL;
            } else if self.total_stretch[1] != 0 {
                o = FIL;
            } else {
                o = NORMAL;
            };
            self.set_glue_order(u, o);
            self.set_glue_stretch(u, self.total_stretch[o as usize]);
            if self.total_shrink[3] != 0 {
                o = FILLL;
            } else if self.total_shrink[2] != 0 {
                o = FILL;
            } else if self.total_shrink[1] != 0 {
                o = FIL;
            } else {
                o = NORMAL;
            };
            self.set_glue_sign(u, o);
            self.set_shift_amount(u, self.total_shrink[o as usize]);
            self.pop_nest();
            self.set_link(self.tail(), u);
            self.set_tail(u);
            self.prev_tail = self.tail();
            let t4 = self.new_glue(self.llink(self.link(self.cur_align)));
            self.set_link(self.tail(), t4);
            self.set_tail(self.link(self.tail()));
            self.set_subtype(self.tail(), 12);
            if self.extra_info(self.cur_align) >= CR_CODE {
                ret = true;
                return ret;
            }
            self.init_span(p);
        }
        self.align_state = 1000000;
        loop {
            self.get_x_or_protected();
            if self.cur_cmd != SPACER {
                break;
            }
        };
        self.cur_align = p;
        self.init_col();
        ret = false;
        ret
    }
    /// At the end of a row, we append an unset box to the current vlist (for
    /// `\halign`) or the current hlist (for `\valign`). This unset box
    /// contains the unset boxes for the columns, separated by the tabskip glue.
    /// Everything will be set later.
    ///
    /// §982
    pub fn fin_row(&mut self) {
        let mut p: i32 = 0;
        if self.mode() == -104 {
            p = self.hpack(self.link(self.head()), 0, ADDITIONAL);
            self.pop_nest();
            if self.cur_pre_head != self.cur_pre_tail {
                self.set_link(self.tail(), self.link(self.cur_pre_head));
                self.set_tail(self.cur_pre_tail);
            }
            self.append_to_vlist(p);
            if self.cur_head != self.cur_tail {
                self.set_link(self.tail(), self.link(self.cur_head));
                self.set_tail(self.cur_tail);
            }
        } else {
            p = self.vpackage(self.link(self.head()), 0, ADDITIONAL, 1073741823);
            self.pop_nest();
            self.set_link(self.tail(), p);
            self.set_tail(p);
            self.set_space_factor(1000);
        };
        self.set_type(p, UNSET_NODE);
        self.set_glue_stretch(p, 0);
        if self.every_cr() != 0 {
            self.begin_token_list(self.every_cr(), EVERY_CR_TEXT);
        }
        self.align_peek();
    }
    /// Finally, we will reach the end of the alignment, and we can breathe a
    /// sigh of relief that memory hasn’t overflowed. All the unset boxes will now be
    /// set so that the columns line up, taking due account of spanned columns.
    ///
    /// §983
    pub fn fin_align(&mut self) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut s: i32 = 0;
        let mut u: i32 = 0;
        let mut v: i32 = 0;
        let mut t: i32 = 0;
        let mut w: i32 = 0;
        let mut o: i32 = 0;
        let mut n: i32 = 0;
        let mut rule_save: i32 = 0;
        let mut aux_save: MemoryWord = zero();
        if self.cur_group != ALIGN_GROUP {
            self.confusion(1314);
        }
        self.unsave();
        if self.cur_group != ALIGN_GROUP {
            self.confusion(1315);
        }
        self.unsave();
        if self.nest[(self.nest_ptr - 1) as usize].mode_field == MMODE {
            o = self.display_indent();
        } else {
            o = 0;
        };
        q = self.link(self.preamble());
        loop {
            self.flush_list(self.u_part(q));
            self.flush_list(self.v_part(q));
            p = self.link(self.link(q));
            if self.width(q) == -1073741824 {
                self.set_width(q, 0);
                r = self.link(q);
                s = self.llink(r);
                if s != MEM_BOT {
                    self.set_glue_ref_count(
                        MEM_BOT,
                        self.glue_ref_count(MEM_BOT) + 1,
                    );
                    self.delete_glue_ref(s);
                    self.set_llink(r, MEM_BOT);
                }
            }
            if self.info(q) != 4999990 {
                t = self.width(q) + self.width(self.llink(self.link(q)));
                r = self.info(q);
                s = 4999990;
                self.set_info(s, p);
                n = 1;
                loop {
                    self.set_width(r, self.width(r) - t);
                    u = self.info(r);
                    while self.link(r) > n {
                        s = self.info(s);
                        n = self.link(self.info(s)) + 1;
                    }
                    if self.link(r) < n {
                        self.set_info(r, self.info(s));
                        self.set_info(s, r);
                        self.set_link(r, self.link(r) - 1);
                        s = r;
                    } else {
                        if self.width(r) > self.width(self.info(s)) {
                            self.set_width(self.info(s), self.width(r));
                        }
                        self.free_node(r, SPAN_NODE_SIZE);
                    };
                    r = u;
                    if r == 4999990 {
                        break;
                    }
                };
            }
            self.set_type(q, UNSET_NODE);
            self.set_subtype(q, MIN_QUARTERWORD);
            self.set_height(q, 0);
            self.set_depth(q, 0);
            self.set_glue_order(q, NORMAL);
            self.set_glue_sign(q, NORMAL);
            self.set_glue_stretch(q, 0);
            self.set_shift_amount(q, 0);
            q = p;
            if q == 0 {
                break;
            }
        };
        self.save_ptr -= 2;
        self.pack_begin_line = -self.mode_line();
        if self.mode() == -1 {
            rule_save = self.overfull_rule();
            self.set_overfull_rule(0);
            p = self.hpack(self.preamble(), self.saved(1), self.saved(0));
            self.set_overfull_rule(rule_save);
        } else {
            q = self.link(self.preamble());
            loop {
                self.set_height(q, self.width(q));
                self.set_width(q, 0);
                q = self.link(self.link(q));
                if q == 0 {
                    break;
                }
            };
            p = self
                .vpackage(self.preamble(), self.saved(1), self.saved(0), 1073741823);
            q = self.link(self.preamble());
            loop {
                self.set_width(q, self.height(q));
                self.set_height(q, 0);
                q = self.link(self.link(q));
                if q == 0 {
                    break;
                }
            };
        };
        self.pack_begin_line = 0;
        q = self.link(self.head());
        s = self.head();
        while q != 0 {
            if !self.is_char_node(q) {
                if self.type_(q) == UNSET_NODE {
                    if self.mode() == -1 {
                        self.set_type(q, HLIST_NODE);
                        self.set_width(q, self.width(p));
                        if self.nest[(self.nest_ptr - 1) as usize].mode_field
                            == MMODE
                        {
                            self.set_subtype(q, 2);
                        }
                    } else {
                        self.set_type(q, VLIST_NODE);
                        self.set_height(q, self.height(p));
                    };
                    self.set_glue_order(q, self.glue_order(p));
                    self.set_glue_sign(q, self.glue_sign(p));
                    self.set_glue_set(q, self.glue_set(p));
                    self.set_shift_amount(q, o);
                    r = self.link(self.list_ptr(q));
                    s = self.link(self.list_ptr(p));
                    loop {
                        n = self.subtype(r);
                        t = self.width(s);
                        w = t;
                        u = 4999995;
                        self.set_subtype(r, 0);
                        while n > MIN_QUARTERWORD {
                            n -= 1;
                            s = self.link(s);
                            v = self.llink(s);
                            let t0 = self.new_glue(v);
                            self.set_link(u, t0);
                            u = self.link(u);
                            self.set_subtype(u, 12);
                            t += self.width(v);
                            if self.glue_sign(p) == STRETCHING {
                                if self.type_(v) == self.glue_order(p) {
                                    t += round(self.glue_set(p) * self.stretch(v) as f64);
                                }
                            } else if self.glue_sign(p) == SHRINKING {
                                if self.subtype(v) == self.glue_order(p) {
                                    t -= round(self.glue_set(p) * self.shrink(v) as f64);
                                }
                            }
                            s = self.link(s);
                            let t1 = self.new_null_box();
                            self.set_link(u, t1);
                            u = self.link(u);
                            t += self.width(s);
                            if self.mode() == -1 {
                                self.set_width(u, self.width(s));
                            } else {
                                self.set_type(u, VLIST_NODE);
                                self.set_height(u, self.width(s));
                            };
                        }
                        if self.mode() == -1 {
                            self.set_height(r, self.height(q));
                            self.set_depth(r, self.depth(q));
                            if t == self.width(r) {
                                self.set_glue_sign(r, NORMAL);
                                self.set_glue_order(r, NORMAL);
                                self.set_glue_set(r, 0.0);
                            } else if t > self.width(r) {
                                self.set_glue_sign(r, STRETCHING);
                                if self.glue_stretch(r) == 0 {
                                    self.set_glue_set(r, 0.0);
                                } else {
                                    self.set_glue_set(
                                        r,
                                        (t - self.width(r)) as f64 / self.glue_stretch(r) as f64,
                                    );
                                };
                            } else {
                                self.set_glue_order(r, self.glue_sign(r));
                                self.set_glue_sign(r, SHRINKING);
                                if self.shift_amount(r) == 0 {
                                    self.set_glue_set(r, 0.0);
                                } else if self.glue_order(r) == NORMAL
                                    && self.width(r) - t > self.shift_amount(r)
                                {
                                    self.set_glue_set(r, 1.0);
                                } else {
                                    self.set_glue_set(
                                        r,
                                        (self.width(r) - t) as f64 / self.shift_amount(r) as f64,
                                    );
                                };
                            };
                            self.set_width(r, w);
                            self.set_type(r, HLIST_NODE);
                        } else {
                            self.set_width(r, self.width(q));
                            if t == self.height(r) {
                                self.set_glue_sign(r, NORMAL);
                                self.set_glue_order(r, NORMAL);
                                self.set_glue_set(r, 0.0);
                            } else if t > self.height(r) {
                                self.set_glue_sign(r, STRETCHING);
                                if self.glue_stretch(r) == 0 {
                                    self.set_glue_set(r, 0.0);
                                } else {
                                    self.set_glue_set(
                                        r,
                                        (t - self.height(r)) as f64 / self.glue_stretch(r) as f64,
                                    );
                                };
                            } else {
                                self.set_glue_order(r, self.glue_sign(r));
                                self.set_glue_sign(r, SHRINKING);
                                if self.shift_amount(r) == 0 {
                                    self.set_glue_set(r, 0.0);
                                } else if self.glue_order(r) == NORMAL
                                    && self.height(r) - t > self.shift_amount(r)
                                {
                                    self.set_glue_set(r, 1.0);
                                } else {
                                    self.set_glue_set(
                                        r,
                                        (self.height(r) - t) as f64 / self.shift_amount(r) as f64,
                                    );
                                };
                            };
                            self.set_height(r, w);
                            self.set_type(r, VLIST_NODE);
                        };
                        self.set_shift_amount(r, 0);
                        if u != 4999995 {
                            self.set_link(u, self.link(r));
                            self.set_link(r, self.link(4999995));
                            r = u;
                        }
                        r = self.link(self.link(r));
                        s = self.link(self.link(s));
                        if r == 0 {
                            break;
                        }
                    };
                } else if self.type_(q) == RULE_NODE {
                    if self.width(q) == -1073741824 {
                        self.set_width(q, self.width(p));
                    }
                    if self.height(q) == -1073741824 {
                        self.set_height(q, self.height(p));
                    }
                    if self.depth(q) == -1073741824 {
                        self.set_depth(q, self.depth(p));
                    }
                    if o != 0 {
                        r = self.link(q);
                        self.set_link(q, 0);
                        q = self.hpack(q, 0, ADDITIONAL);
                        self.set_shift_amount(q, o);
                        self.set_link(q, r);
                        self.set_link(s, q);
                    }
                }
            }
            s = q;
            q = self.link(q);
        }
        self.flush_node_list(p);
        self.pop_alignment();
        aux_save = self.cur_list.aux_field;
        p = self.link(self.head());
        q = self.tail();
        self.pop_nest();
        if self.mode() == MMODE {
            self.do_assignments();
            if self.cur_cmd != MATH_SHIFT {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(1577);
                self.help_ptr = 2;
                self.help_line[1] = 1294;
                self.help_line[0] = 1295;
                self.back_error();
            } else {
                self.get_x_token();
                if self.cur_cmd != MATH_SHIFT {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(264);
                    self.print(1573);
                    self.help_ptr = 2;
                    self.help_line[1] = 1574;
                    self.help_line[0] = 1575;
                    self.back_error();
                }
            };
            self.flush_node_list(self.lr_box());
            self.pop_nest();
            self.prev_tail = self.tail();
            let t2 = self.new_penalty(self.pre_display_penalty());
            self.set_link(self.tail(), t2);
            self.set_tail(self.link(self.tail()));
            self.prev_tail = self.tail();
            let t3 = self.new_param_glue(ABOVE_DISPLAY_SKIP_CODE);
            self.set_link(self.tail(), t3);
            self.set_tail(self.link(self.tail()));
            self.set_link(self.tail(), p);
            if p != 0 {
                self.set_tail(q);
            }
            self.prev_tail = self.tail();
            let t4 = self.new_penalty(self.post_display_penalty());
            self.set_link(self.tail(), t4);
            self.set_tail(self.link(self.tail()));
            self.prev_tail = self.tail();
            let t5 = self.new_param_glue(BELOW_DISPLAY_SKIP_CODE);
            self.set_link(self.tail(), t5);
            self.set_tail(self.link(self.tail()));
            self.set_prev_depth(aux_save.int());
            self.resume_after_display();
        } else {
            self.cur_list.aux_field = aux_save;
            self.set_link(self.tail(), p);
            if p != 0 {
                self.set_tail(q);
            }
            if self.mode() == VMODE {
                self.build_page();
            }
        };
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
    pub fn align_peek(&mut self) {
        'l20_loop: loop {
            self.align_state = 1000000;
            loop {
                self.get_x_or_protected();
                if self.cur_cmd != SPACER {
                    break;
                }
            };
            if self.cur_cmd == NO_ALIGN {
                self.scan_left_brace();
                self.new_save_level(NO_ALIGN_GROUP);
                if self.mode() == -1 {
                    self.normal_paragraph();
                }
            } else if self.cur_cmd == RIGHT_BRACE {
                self.fin_align();
            } else if self.cur_cmd == CAR_RET && self.cur_chr == CR_CR_CODE {
                continue 'l20_loop;
            } else {
                self.init_row();
                self.init_col();
            };
            break 'l20_loop;
        };
    }
}
