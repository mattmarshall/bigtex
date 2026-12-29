//! Part 38: Breaking paragraphs into lines
//!
//! # §996
//!
//! We come now to what is probably the most interesting algorithm of TeX:
//! the mechanism for choosing the “best possible” breakpoints that yield
//! the individual lines of a paragraph. TeX’s line-breaking algorithm takes
//! a given horizontal list and converts it to a sequence of boxes that are
//! appended to the current vertical list. In the course of doing this, it
//! creates a special data structure containing three kinds of records that are
//! not used elsewhere in TeX. Such nodes are created while a paragraph is
//! being processed, and they are destroyed afterwards; thus, the other parts
//! of TeX do not need to know anything about how line-breaking is done.
//!
//! The method used here is based on an approach devised by Michael F. Plass and
//! the author in 1977, subsequently generalized and improved by the same two
//! people in 1980. A detailed discussion appears in *Software—Practice
//! and Experience 11* (1981), 1119–1184, where it is shown that the
//! line-breaking problem can be regarded as a special case of the problem of
//! computing the shortest path in an acyclic network. The cited paper includes
//! numerous examples and describes the history of line breaking as it has been
//! practiced by printers through the ages. The present implementation adds two
//! new ideas to the algorithm of 1980: Memory space requirements are considerably
//! reduced by using smaller records for inactive nodes than for active ones,
//! and arithmetic overflow is avoided by using “delta distances” instead of
//! keeping track of the total distance from the beginning of the paragraph to the
//! current point.
//!
//! # §997
//!
//! The `line_break` procedure should be invoked only in horizontal mode; it
//! leaves that mode and places its output into the current vlist of the
//! enclosing vertical mode (or internal vertical mode).
//! There is one explicit parameter:  `d` is true for partial paragraphs
//! preceding display math mode; in this case the amount of additional
//! penalty inserted before the final line is `display_widow_penalty`
//! instead of `widow_penalty`.
//!
//! There are also a number of implicit parameters: The hlist to be broken
//! starts at `link(head)`, and it is nonempty. The value of `prev_graf` in the
//! enclosing semantic level tells where the paragraph should begin in the
//! sequence of line numbers, in case hanging indentation or `\parshape`
//! is in use; `prev_graf` is zero unless this paragraph is being continued
//! after a displayed formula.  Other implicit parameters, such as the
//! `par_shape_ptr` and various penalties to use for hyphenation, etc., appear
//! in `eqtb`.
//!
//! After `line_break` has acted, it will have updated the current vlist and the
//! value of `prev_graf`. Furthermore, the global variable `just_box` will
//! point to the final box created by `line_break`, so that the width of this
//! line can be ascertained when it is necessary to decide whether to use
//! `above_display_skip` or `above_display_short_skip` before a displayed formula.
//!
//! # §999
//!
//! The first task is to move the list from `head` to `temp_head` and go
//! into the enclosing semantic level. We also append the `\parfillskip`
//! glue to the end of the paragraph, removing a space (or other glue node) if
//! it was there, since spaces usually precede blank lines and instances of
//! ‘`$$`’. The `par_fill_skip` is preceded by an infinite penalty, so
//! it will never be considered as a potential breakpoint.
//!
//! This code assumes that a `glue_node` and a `penalty_node` occupy the
//! same number of `mem` words.
//!
//! # §1000
//!
//! When looking for optimal line breaks, TeX creates a “break node” for
//! each break that is *feasible*, in the sense that there is a way to end
//! a line at the given place without requiring any line to stretch more than
//! a given tolerance. A break node is characterized by three things: the position
//! of the break (which is a pointer to a `glue_node`, `math_node`, `penalty_node`,
//! or `disc_node`); the ordinal number of the line that will follow this
//! breakpoint; and the fitness classification of the line that has just
//! ended, i.e., `tight_fit`, `decent_fit`, `loose_fit`, or `very_loose_fit`.
//!
//! # §1001
//!
//! The algorithm essentially determines the best possible way to achieve
//! each feasible combination of position, line, and fitness. Thus, it answers
//! questions like, “What is the best way to break the opening part of the
//! paragraph so that the fourth line is a tight line ending at such-and-such
//! a place?” However, the fact that all lines are to be the same length
//! after a certain point makes it possible to regard all sufficiently large
//! line numbers as equivalent, when the looseness parameter is zero, and this
//! makes it possible for the algorithm to save space and time.
//!
//! An “active node” and a “passive node” are created in `mem` for each
//! feasible breakpoint that needs to be considered. Active nodes are three
//! words long and passive nodes are two words long. We need active nodes only
//! for breakpoints near the place in the paragraph that is currently being
//! examined, so they are recycled within a comparatively short time after
//! they are created.
//!
//! # §1002
//!
//! An active node for a given breakpoint contains six fields:
//!
//! - `link` points to the next node in the list of active nodes; the
//! last active node has `link=last_active`.
//!
//! - `break_node` points to the passive node associated with this
//! breakpoint.
//!
//! - `line_number` is the number of the line that follows this
//! breakpoint.
//!
//! - `fitness` is the fitness classification of the line ending at this
//! breakpoint.
//!
//! - `type` is either `hyphenated` or `unhyphenated`, depending on
//! whether this breakpoint is a `disc_node`.
//!
//! - `total_demerits` is the minimum possible sum of demerits over all
//! lines leading from the beginning of the paragraph to this breakpoint.
//!
//! The value of `link(active)` points to the first active node on a linked list
//! of all currently active nodes. This list is in order by `line_number`,
//! except that nodes with `line_number>easy_line` may be in any order relative
//! to each other.
//!
//! # §1004
//!
//! The passive node for a given breakpoint contains only four fields:
//!
//! - `link` points to the passive node created just before this one,
//! if any, otherwise it is `null`.
//!
//! - `cur_break` points to the position of this breakpoint in the
//! horizontal list for the paragraph being broken.
//!
//! - `prev_break` points to the passive node that should precede this
//! one in an optimal path to this breakpoint.
//!
//! - `serial` is equal to `n` if this passive node is the `n`th
//! one created during the current pass. (This field is used only when
//! printing out detailed statistics about the line-breaking calculations.)
//!
//! There is a global variable called `passive` that points to the most
//! recently created passive node. Another global variable, `printed_node`,
//! is used to help print out the paragraph when detailed information about
//! the line-breaking computation is being displayed.
//!
//! # §1005
//!
//! The active list also contains “delta” nodes that help the algorithm
//! compute the badness of individual lines. Such nodes appear only between two
//! active nodes, and they have `type=delta_node`. If `p` and `r` are active nodes
//! and if `q` is a delta node between them, so that `link(p)=q` and `link(q)=r`,
//! then `q` tells the space difference between lines in the horizontal list that
//! start after breakpoint `p` and lines that start after breakpoint `r`. In
//! other words, if we know the length of the line that starts after `p` and
//! ends at our current position, then the corresponding length of the line that
//! starts after `r` is obtained by adding the amounts in node `q`. A delta node
//! contains six scaled numbers, since it must record the net change in glue
//! stretchability with respect to all orders of infinity. The natural width
//! difference appears in `mem[q+1].sc`; the stretch differences in units of
//! pt, fil, fill, and filll appear in `mem[q+2..q+5].sc`; and the shrink difference
//! appears in `mem[q+6].sc`. The `subtype` field of a delta node is not used.
//!
//! # §1006
//!
//! As the algorithm runs, it maintains a set of six delta-like registers
//! for the length of the line following the first active breakpoint to the
//! current position in the given hlist. When it makes a pass through the
//! active list, it also maintains a similar set of six registers for the
//! length following the active breakpoint of current interest. A third set
//! holds the length of an empty line (namely, the sum of `\leftskip` and
//! `\rightskip`); and a fourth set is used to create new delta nodes.
//!
//! When we pass a delta node we want to do operations like
//!
//! ~~~text
//! \hbox{\ignorespaces|for
//! k:=1 to 6 do cur_active_width[k]:=cur_active_width[k]+mem[q+k].sc|};
//! ~~~
//!
//! and we
//! want to do this without the overhead of `for` loops. The `do_all_six`
//! macro makes such six-tuples convenient.
//!
//! # §1007
//!
//! Let’s state the principles of the delta nodes more precisely and concisely,
//! so that the following programs will be less obscure. For each legal
//! breakpoint `p` in the paragraph, we define two quantities `α(p)` and
//! `β(p)` such that the length of material in a line from breakpoint `p`
//! to breakpoint `q` is `γ+β(q)-α(p)`, for some fixed `γ`.
//! Intuitively, `α(p)` and `β(q)` are the total length of material from
//! the beginning of the paragraph to a point “after” a break at `p` and to a
//! point “before” a break at `q`; and `γ` is the width of an empty line,
//! namely the length contributed by `\leftskip` and `\rightskip`.
//!
//! Suppose, for example, that the paragraph consists entirely of alternating
//! boxes and glue skips; let the boxes have widths `x_1…x_n` and
//! let the skips have widths `y_1…y_n`, so that the paragraph can be
//! represented by `x_1y_1…x_ny_n`. Let `p_i` be the legal breakpoint
//! at `y_i`; then `α(p_i)=x_1+y_1+⋯+x_i+y_i`, and `β(p_i)= x_1+y_1+⋯+x_i`. To check this, note that the length of material from
//! `p_2` to `p_5`, say, is `γ+x_3+y_3+x_4+y_4+x_5=γ+β(p_5) -α(p_2)`.
//!
//! The quantities `α`, `β`, `γ` involve glue stretchability and
//! shrinkability as well as a natural width. If we were to compute `α(p)`
//! and `β(p)` for each `p`, we would need multiple precision arithmetic, and
//! the multiprecise numbers would have to be kept in the active nodes.
//! TeX avoids this problem by working entirely with relative differences
//! or “deltas.” Suppose, for example, that the active list contains
//! `a_1 δ_1 a_2 δ_2 a_3`, where the `a`’s are active breakpoints
//! and the `δ`’s are delta nodes. Then `δ_1=α(a_1)-α(a_2)`
//! and `δ_2=α(a_2)-α(a_3)`. If the line breaking algorithm is
//! currently positioned at some other breakpoint `p`, the `active_width` array
//! contains the value `γ+β(p)-α(a_1)`. If we are scanning through
//! the list of active nodes and considering a tentative line that runs from
//! `a_2` to `p`, say, the `cur_active_width` array will contain the value
//! `γ+β(p)-α(a_2)`. Thus, when we move from `a_2` to `a_3`,
//! we want to add `α(a_2)-α(a_3)` to `cur_active_width`; and this
//! is just `δ_2`, which appears in the active list between `a_2` and
//! `a_3`. The `background` array contains `γ`. The `break_width` array
//! will be used to calculate values of new delta nodes when the active
//! list is being updated.
//!
//! # §1008
//!
//! Glue nodes in a horizontal list that is being paragraphed are not supposed to
//! include “infinite” shrinkability; that is why the algorithm maintains
//! four registers for stretching but only one for shrinking. If the user tries to
//! introduce infinite shrinkability, the shrinkability will be reset to finite
//! and an error message will be issued. A boolean variable `no_shrink_error_yet`
//! prevents this error message from appearing more than once per paragraph.
//!
//! # §1011
//!
//! A pointer variable `cur_p` runs through the given horizontal list as we look
//! for breakpoints. This variable is global, since it is used both by `line_break`
//! and by its subprocedure `try_break`.
//!
//! Another global variable called `threshold` is used to determine the feasibility
//! of individual lines: Breakpoints are feasible if there is a way to reach
//! them without creating lines whose badness exceeds `threshold`.  (The
//! badness is compared to `threshold` before penalties are added, so that
//! penalty values do not affect the feasibility of breakpoints, except that
//! no break is allowed when the penalty is 10000 or more.) If `threshold`
//! is 10000 or more, all legal breaks are considered feasible, since the
//! `badness` function specified above never returns a value greater than 10000.
//!
//! Up to three passes might be made through the paragraph in an attempt to find at
//! least one set of feasible breakpoints. On the first pass, we have
//! `threshold=pretolerance` and `second_pass=final_pass=false`.
//! If this pass fails to find a
//! feasible solution, `threshold` is set to `tolerance`, `second_pass` is set
//! `true`, and an attempt is made to hyphenate as many words as possible.
//! If that fails too, we add `emergency_stretch` to the background
//! stretchability and set `final_pass=true`.
//!
//! # §1015
//!
//! The following code uses the fact that `type(last_active)<>delta_node`.
//!
//! # §1016
//!
//! As we consider various ways to end a line at `cur_p`, in a given line number
//! class, we keep track of the best total demerits known, in an array with
//! one entry for each of the fitness classifications. For example,
//! `minimal_demerits[tight_fit]` contains the fewest total demerits of feasible
//! line breaks ending at `cur_p` with a `tight_fit` line; `best_place[tight_fit]`
//! points to the passive node for the break before `cur_p` that achieves such
//! an optimum; and `best_pl_line[tight_fit]` is the `line_number` field in the
//! active node corresponding to `best_place[tight_fit]`. When no feasible break
//! sequence is known, the `minimal_demerits` entries will be equal to
//! `awful_bad`, which is `2^30-1`. Another variable, `minimum_demerits`,
//! keeps track of the smallest value in the `minimal_demerits` array.
//!
//! # §1018
//!
//! The first part of the following code is part of TeX’s inner loop, so
//! we don’t want to waste any time. The current active node, namely node `r`,
//! contains the line number that will be considered next. At the end of the
//! list we have arranged the data structure so that `r=last_active` and
//! `line_number(last_active)>old_l`.
//!
//! # §1019
//!
//! It is not necessary to create new active nodes having `minimal_demerits`
//! greater than
//! `minimum_demerits+abs(adj_demerits)`, since such active nodes will never
//! be chosen in the final paragraph breaks. This observation allows us to
//! omit a substantial number of feasible breakpoints from further consideration.
//!
//! # §1020
//!
//! When we insert a new active node for a break at `cur_p`, suppose this
//! new node is to be placed just before active node `a`; then we essentially
//! want to insert ‘`δ cur_p δ^′`’ before `a`, where
//! `δ=α(a)-α(cur_p)` and `δ^′=α(cur_p)-α(a)`
//! in the notation explained above.  The `cur_active_width` array now holds
//! `γ+β(cur_p)-α(a)`; so `δ` can be obtained by
//! subtracting `cur_active_width` from the quantity `γ+β(cur_p)- α(cur_p)`. The latter quantity can be regarded as the length of a
//! line “from `cur_p` to `cur_p`”; we call it the `break_width` at `cur_p`.
//!
//! The `break_width` is usually negative, since it consists of the background
//! (which is normally zero) minus the width of nodes following `cur_p` that are
//! eliminated after a break. If, for example, node `cur_p` is a glue node, the
//! width of this glue is subtracted from the background; and we also look
//! ahead to eliminate all subsequent glue and penalty and kern and math
//! nodes, subtracting their widths as well.
//!
//! Kern nodes do not disappear at a line break unless they are `explicit`.
//!
//! # §1022
//!
//! When `cur_p` is a discretionary break, the length of a line “from `cur_p` to
//! `cur_p`” has to be defined properly so that the other calculations work out.
//! Suppose that the pre-break text at `cur_p` has length `l_0`, the post-break
//! text has length `l_1`, and the replacement text has length `l`. Suppose
//! also that `q` is the node following the replacement text. Then length of a
//! line from `cur_p` to `q` will be computed as `γ+β(q)-α(cur_p)`,
//! where `β(q)=β(cur_p)-l_0+l`. The actual length will be the background
//! plus `l_1`, so the length from `cur_p` to `cur_p` should be `γ+l_0+l_1-l`.
//! If the post-break text of the discretionary is empty, a break may also
//! discard `q`; in that unusual case we subtract the length of `q` and any
//! other nodes that will be discarded after the discretionary break.
//!
//! The value of `l_0` need not be computed, since `line_break` will put
//! it into the global variable `disc_width` before calling `try_break`.
//!
//! # §1024
//!
//! Replacement texts and discretionary texts are supposed to contain
//! only character nodes, kern nodes, ligature nodes, and box or rule nodes.
//!
//! # §1026
//!
//! We use the fact that `type(active)<>delta_node`.
//!
//! # §1027
//!
//! When the following code is performed, we will have just inserted at
//! least one active node before `r`, so `type(prev_r)<>delta_node`.
//!
//! # §1028
//!
//! When we create an active node, we also create the corresponding
//! passive node.
//!
//! # §1030
//!
//! The length of lines depends on whether the user has specified
//! `\parshape` or `\hangindent`. If `par_shape_ptr` is not null, it
//! points to a `(2n+1)`-word record in `mem`, where the `info` in the first
//! word contains the value of `n`, and the other `2n` words contain the left
//! margins and line lengths for the first `n` lines of the paragraph; the
//! specifications for line `n` apply to all subsequent lines. If
//! `par_shape_ptr=null`, the shape of the paragraph depends on the value of
//! `n=hang_after`; if `n>=0`, hanging indentation takes place on lines `n+1`,
//! `n+2`, …, otherwise it takes place on lines 1, …, `|n|`. When hanging indentation is active, the left margin is
//! `hang_indent`, if `hang_indent>=0`, else it is 0; the line length is
//! `hsize-|hang_indent|`. The normal setting is
//! `par_shape_ptr=null`, `hang_after=1`, and `hang_indent=0`.
//! Note that if `hang_indent=0`, the value of `hang_after` is irrelevant.
//!
//! # §1031
//!
//! We compute the values of `easy_line` and the other local variables relating
//! to line length when the `line_break` procedure is initializing itself.
//!
//! # §1033
//!
//! When we come to the following code, we have just encountered the first
//! active node `r` whose `line_number` field contains `l`. Thus we want to
//! compute the length of the `l`th line of the current paragraph. Furthermore,
//! we want to set `old_l` to the last number in the class of line numbers
//! equivalent to `l`.
//!
//! # §1034
//!
//! The remaining part of `try_break` deals with the calculation of
//! demerits for a break from `r` to `cur_p`.
//!
//! The first thing to do is calculate the badness, `b`. This value will always
//! be between zero and `inf_bad+1`; the latter value occurs only in the
//! case of lines from `r` to `cur_p` that cannot shrink enough to fit the necessary
//! width. In such cases, node `r` will be deactivated.
//! We also deactivate node `r` when a break at `cur_p` is forced, since future
//! breaks must go through a forced break.
//!
//! # §1035
//!
//! When a line must stretch, the available stretchability can be found in the
//! subarray `cur_active_width[2..5]`, in units of points, fil, fill, and filll.
//!
//! The present section is part of TeX’s inner loop, and it is most often performed
//! when the badness is infinite; therefore it is worth while to make a quick
//! test for large width excess and small stretchability, before calling the
//! `badness` subroutine.
//!
//! # §1036
//!
//! Shrinkability is never infinite in a paragraph;
//! we can shrink the line from `r` to `cur_p` by at most `cur_active_width[6]`.
//!
//! # §1037
//!
//! During the final pass, we dare not lose all active nodes, lest we lose
//! touch with the line breaks already found. The code shown here makes sure
//! that such a catastrophe does not happen, by permitting overfull boxes as
//! a last resort. This particular part of TeX was a source of several subtle
//! bugs before the correct program logic was finally discovered; readers
//! who seek to “improve” TeX should therefore think thrice before daring
//! to make any changes here.
//!
//! # §1038
//!
//! When we get to this part of the code, the line from `r` to `cur_p` is
//! feasible, its badness is `b`, and its fitness classification is `fit_class`.
//! We don’t want to make an active node for this break yet, but we will
//! compute the total demerits and record them in the `minimal_demerits` array,
//! if such a break is the current champion among all ways to get to `cur_p`
//! in a given line-number class and fitness class.
//!
//! # §1041
//!
//! When the data for a discretionary break is being displayed, we will have
//! printed the `pre_break` and `post_break` lists; we want to skip over the
//! third list, so that the discretionary data will not appear twice.  The
//! following code is performed at the very end of `try_break`.
//!
//! # §1043
//!
//! When an active node disappears, we must delete an adjacent delta node if the
//! active node was at the beginning or the end of the active list, or if it
//! was surrounded by delta nodes. We also must preserve the property that
//! `cur_active_width` represents the length of material from `link(prev_r)`
//! to `cur_p`.
//!
//! # §1044
//!
//! The following code uses the fact that `type(last_active)<>delta_node`. If the
//! active list has just become empty, we do not need to update the
//! `active_width` array, since it will be initialized when an active
//! node is next inserted.
use super::*;
/// Number of words in normal active nodes.
///
/// §1002
pub const ACTIVE_NODE_SIZE_NORMAL: i32 = 3;
/// Fitness classification for all other lines.
///
/// §1000
pub const DECENT_FIT: i32 = 2;
/// `type` field in a delta node.
///
/// §1005
pub const DELTA_NODE: i32 = 2;
/// Number of words in a delta node.
///
/// §1005
pub const DELTA_NODE_SIZE: i32 = 9;
/// The `type` of an active node that breaks at a `disc_node`.
///
/// §1002
pub const HYPHENATED: i32 = 1;
/// Fitness classification for lines stretching 0.5 to 1.0 of their stretchability.
///
/// §1000
pub const LOOSE_FIT: i32 = 1;
/// Number of words in passive nodes.
///
/// §1004
pub const PASSIVE_NODE_SIZE: i32 = 2;
/// Fitness classification for lines shrinking 0.5 to 1.0 of their shrinkability.
///
/// §1000
pub const TIGHT_FIT: i32 = 3;
/// The `type` of a normal active break node.
///
/// §1002
pub const UNHYPHENATED: i32 = 0;
/// Fitness classification for lines stretching more than their stretchability.
///
/// §1000
pub const VERY_LOOSE_FIT: i32 = 0;
impl Tex {
    /// The quantity that TeX minimizes.
    ///
    /// §1002
    pub fn total_demerits(&self, p: i32) -> i32 {
        self.mem[(p + 2) as usize].int()
    }
    /// The quantity that TeX minimizes.
    ///
    /// §1002
    pub fn set_total_demerits(&mut self, p: i32, v: i32) {
        self.mem[(p + 2) as usize].set_int(v);
    }
    /// §1006
    pub fn total_font_stretch(&self) -> i32 {
        self.cur_active_width[6]
    }
    /// §1006
    pub fn total_font_shrink(&self) -> i32 {
        self.cur_active_width[7]
    }
    /// §1012
    pub fn cp_skipable(&self, p: i32) -> bool {
        !self.is_char_node(p)
            && (self.type_(p) == INS_NODE || self.type_(p) == MARK_NODE
                || self.type_(p) == ADJUST_NODE || self.type_(p) == PENALTY_NODE
                || self.type_(p) == WHATSIT_NODE && self.subtype(p) != 14
                    && self.subtype(p) != 12
                || self.type_(p) == DISC_NODE && self.llink(p) == 0
                    && self.rlink(p) == 0 && self.subtype(p) == 0
                || self.type_(p) == MATH_NODE && self.width(p) == 0
                || self.type_(p) == KERN_NODE
                    && (self.width(p) == 0 || self.subtype(p) == NORMAL
                        || self.subtype(p) == AUTO_KERN)
                || self.type_(p) == GLUE_NODE && self.llink(p) == MEM_BOT
                || self.type_(p) == HLIST_NODE && self.width(p) == 0
                    && self.height(p) == 0 && self.depth(p) == 0
                    && self.list_ptr(p) == 0)
    }
    /// Recovers from infinite shrinkage.
    ///
    /// §1009
    pub fn finite_shrink(&mut self, mut p: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut q: i32 = 0;
        if self.no_shrink_error_yet {
            self.no_shrink_error_yet = false;
            if self.tracing_paragraphs() > 0 {
                self.end_diagnostic(true);
            }
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(1316);
            self.help_ptr = 5;
            self.help_line[4] = 1317;
            self.help_line[3] = 1318;
            self.help_line[2] = 1319;
            self.help_line[1] = 1320;
            self.help_line[0] = 1321;
            self.error();
            if self.tracing_paragraphs() > 0 {
                self.begin_diagnostic();
            }
        }
        q = self.new_spec(p);
        self.set_subtype(q, NORMAL);
        self.delete_glue_ref(p);
        ret = q;
        ret
    }
    /// The heart of the line-breaking procedure is ‘`try_break`’, a subroutine
    /// that tests if the current breakpoint `cur_p` is feasible, by running
    /// through the active list to see what lines of text can be made from active
    /// nodes to `cur_p`.  If feasible breaks are possible, new break nodes are
    /// created.  If `cur_p` is too far from an active node, that node is
    /// deactivated.
    ///
    /// The parameter `pi` to `try_break` is the penalty associated
    /// with a break at `cur_p`; we have `pi=eject_penalty` if the break is forced,
    /// and `pi=inf_penalty` if the break is illegal.
    ///
    /// The other parameter, `break_type`, is set to `hyphenated` or `unhyphenated`,
    /// depending on whether or not the current break is at a `disc_node`. The
    /// end of a paragraph is also regarded as ‘`hyphenated`’; this case is
    /// distinguishable by the condition `cur_p=null`.
    ///
    /// §1012
    pub fn push_node(&mut self, mut p: i32) {
        if self.hlist_stack_level > MAX_HLIST_STACK {
            self.pdf_error(1322, 1323);
        }
        self.hlist_stack[self.hlist_stack_level as usize] = p;
        self.hlist_stack_level += 1;
    }
    /// §1012
    pub fn pop_node(&mut self) -> i32 {
        let mut ret: i32 = 0;
        self.hlist_stack_level -= 1;
        if self.hlist_stack_level < 0 {
            self.pdf_error(1324, 1325);
        }
        ret = self.hlist_stack[self.hlist_stack_level as usize];
        ret
    }
    /// Searches left to right from list head `l`, returns 1st non-skipable item.
    ///
    /// §1012
    pub fn find_protchar_left(&mut self, mut l: i32, mut d: bool) -> i32 {
        let mut ret: i32 = 0;
        let mut t: i32 = 0;
        let mut run: bool = false;
        if self.link(l) != 0 && self.type_(l) == HLIST_NODE && self.width(l) == 0
            && self.height(l) == 0 && self.depth(l) == 0 && self.list_ptr(l) == 0
        {
            l = self.link(l);
        } else if d {
            while self.link(l) != 0
                && !(self.is_char_node(l) || self.non_discardable(l))
            {
                l = self.link(l);
            }
        }
        self.hlist_stack_level = 0;
        run = true;
        loop {
            t = l;
            while run && self.type_(l) == HLIST_NODE && self.list_ptr(l) != 0 {
                self.push_node(l);
                l = self.list_ptr(l);
            }
            while run && self.cp_skipable(l) {
                while self.link(l) == 0 && self.hlist_stack_level > 0 {
                    l = self.pop_node();
                }
                if self.link(l) != 0 {
                    l = self.link(l);
                } else if self.hlist_stack_level == 0 {
                    run = false;
                }
            }
            if t == l {
                break;
            }
        };
        ret = l;
        ret
    }
    /// Searches right to left from list tail `r` to head `l`, returns 1st non-skipable item.
    ///
    /// §1012
    pub fn find_protchar_right(&mut self, mut l: i32, mut r: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut t: i32 = 0;
        let mut run: bool = false;
        ret = 0;
        if r == 0 {
            return ret;
        }
        self.hlist_stack_level = 0;
        run = true;
        loop {
            t = r;
            while run && self.type_(r) == HLIST_NODE && self.list_ptr(r) != 0 {
                self.push_node(l);
                self.push_node(r);
                l = self.list_ptr(r);
                r = l;
                while self.link(r) != 0 {
                    r = self.link(r);
                }
            }
            while run && self.cp_skipable(r) {
                while r == l && self.hlist_stack_level > 0 {
                    r = self.pop_node();
                    l = self.pop_node();
                }
                if r != l && r != 0 {
                    r = self.prev_rightmost(l, r);
                } else if r == l && self.hlist_stack_level == 0 {
                    run = false;
                }
            }
            if t == r {
                break;
            }
        };
        ret = r;
        ret
    }
    /// Returns the total width of character protrusion of a line; `cur_break(break_node(q))` and `p` is the leftmost resp. rightmost node in the horizontal list representing the actual line.
    ///
    /// §1012
    pub fn total_pw(&mut self, mut q: i32, mut p: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut l: i32 = 0;
        let mut r: i32 = 0;
        let mut n: i32 = 0;
        'l30: {
            if self.rlink(q) == 0 {
                l = self.first_p;
            } else {
                l = self.rlink(self.rlink(q));
            };
            r = self.prev_rightmost(self.prev_p, p);
            if p != 0 && self.type_(p) == DISC_NODE && self.llink(p) != 0 {
                r = self.llink(p);
                while self.link(r) != 0 {
                    r = self.link(r);
                }
            } else {
                r = self.find_protchar_right(l, r);
            };
            if l != 0 && self.type_(l) == DISC_NODE {
                if self.rlink(l) != 0 {
                    l = self.rlink(l);
                    break 'l30;
                } else {
                    n = self.subtype(l);
                    l = self.link(l);
                    while n > 0 {
                        if self.link(l) != 0 {
                            l = self.link(l);
                        }
                        n -= 1;
                    }
                };
            }
            l = self.find_protchar_left(l, true);
        };
        ret = self.char_pw(l, 0) + self.char_pw(r, 1);
        ret
    }
    /// §1012
    pub fn try_break(&mut self, mut pi: i32, mut break_type: i32) {
        let mut r: i32 = 0;
        let mut margin_kern_stretch: i32 = 0;
        let mut margin_kern_shrink: i32 = 0;
        let mut lp: i32 = 0;
        let mut rp: i32 = 0;
        let mut cp: i32 = 0;
        let mut prev_r: i32 = 0;
        let mut old_l: i32 = 0;
        let mut no_break_yet: bool = false;
        let mut prev_prev_r: i32 = 0;
        let mut s: i32 = 0;
        let mut q: i32 = 0;
        let mut v: i32 = 0;
        let mut t: i32 = 0;
        let mut f: i32 = 0;
        let mut l: i32 = 0;
        let mut node_r_stays_active: bool = false;
        let mut line_width: i32 = 0;
        let mut fit_class: i32 = 0;
        let mut b: i32 = 0;
        let mut d: i32 = 0;
        let mut artificial_demerits: bool = false;
        let mut save_link: i32 = 0;
        let mut shortfall: i32 = 0;
        let mut g: i32 = 0;
        'l10: {
            if (pi).abs() >= INF_PENALTY {
                if pi > 0 {
                    break 'l10;
                } else {
                    pi = EJECT_PENALTY;
                };
            }
            no_break_yet = true;
            prev_r = 4999992;
            old_l = 0;
            self.cur_active_width[0] = self.active_width[0];
            self.cur_active_width[1] = self.active_width[1];
            self.cur_active_width[2] = self.active_width[2];
            self.cur_active_width[3] = self.active_width[3];
            self.cur_active_width[4] = self.active_width[4];
            self.cur_active_width[5] = self.active_width[5];
            if self.pdf_adjust_spacing() > 1 {
                self.cur_active_width[6] = self.active_width[6];
                self.cur_active_width[7] = self.active_width[7];
            }
            loop {
                'l60: {
                    'l22_loop: loop {
                        'l40: {
                            r = self.link(prev_r);
                            if self.type_(r) == DELTA_NODE {
                                self.cur_active_width[0] = self.cur_active_width[0]
                                    + self.mem[(r + 1) as usize].int();
                                self.cur_active_width[1] = self.cur_active_width[1]
                                    + self.mem[(r + 2) as usize].int();
                                self.cur_active_width[2] = self.cur_active_width[2]
                                    + self.mem[(r + 3) as usize].int();
                                self.cur_active_width[3] = self.cur_active_width[3]
                                    + self.mem[(r + 4) as usize].int();
                                self.cur_active_width[4] = self.cur_active_width[4]
                                    + self.mem[(r + 5) as usize].int();
                                self.cur_active_width[5] = self.cur_active_width[5]
                                    + self.mem[(r + 6) as usize].int();
                                if self.pdf_adjust_spacing() > 1 {
                                    self.cur_active_width[6] = self.cur_active_width[6]
                                        + self.mem[(r + 7) as usize].int();
                                    self.cur_active_width[7] = self.cur_active_width[7]
                                        + self.mem[(r + 8) as usize].int();
                                }
                                prev_prev_r = prev_r;
                                prev_r = r;
                                continue 'l22_loop;
                            }
                            l = self.llink(r);
                            if l > old_l {
                                if self.minimum_demerits < 1073741823
                                    && (old_l != self.easy_line || r == 4999992)
                                {
                                    if no_break_yet {
                                        no_break_yet = false;
                                        self.break_width[0] = self.background[0];
                                        self.break_width[1] = self.background[1];
                                        self.break_width[2] = self.background[2];
                                        self.break_width[3] = self.background[3];
                                        self.break_width[4] = self.background[4];
                                        self.break_width[5] = self.background[5];
                                        if self.pdf_adjust_spacing() > 1 {
                                            self.break_width[6] = self.background[6];
                                            self.break_width[7] = self.background[7];
                                        }
                                        s = self.cur_p;
                                        if break_type > UNHYPHENATED {
                                            if self.cur_p != 0 {
                                                t = self.subtype(self.cur_p);
                                                v = self.cur_p;
                                                s = self.rlink(self.cur_p);
                                                while t > 0 {
                                                    t -= 1;
                                                    v = self.link(v);
                                                    if self.is_char_node(v) {
                                                        f = self.type_(v);
                                                        self.break_width[0] = self.break_width[0]
                                                            - self
                                                                .font_info[(self.width_base[f as usize]
                                                                    + self
                                                                        .font_info[(self.char_base[f as usize] + self.subtype(v))
                                                                            as usize]
                                                                        .qqqq_b0()) as usize]
                                                                .int();
                                                        if self.pdf_adjust_spacing() > 1
                                                            && self.check_expand_pars(f)
                                                        {
                                                            self.prev_char_p = v;
                                                            self.break_width[6] = self.break_width[6]
                                                                - self.char_stretch(f, self.subtype(v));
                                                            self.break_width[7] = self.break_width[7]
                                                                - self.char_shrink(f, self.subtype(v));
                                                        }
                                                    } else {
                                                        match self.type_(v) {
                                                            LIGATURE_NODE => {
                                                                f = self.type_(v + 1);
                                                                self.break_width[0] = self.break_width[0]
                                                                    - self
                                                                        .font_info[(self.width_base[f as usize]
                                                                            + self
                                                                                .font_info[(self.char_base[f as usize]
                                                                                    + self.subtype(v + 1)) as usize]
                                                                                .qqqq_b0()) as usize]
                                                                        .int();
                                                                if self.pdf_adjust_spacing() > 1
                                                                    && self.check_expand_pars(f)
                                                                {
                                                                    self.prev_char_p = v;
                                                                    self.break_width[6] = self.break_width[6]
                                                                        - self.char_stretch(f, self.subtype(v + 1));
                                                                    self.break_width[7] = self.break_width[7]
                                                                        - self.char_shrink(f, self.subtype(v + 1));
                                                                }
                                                            }
                                                            HLIST_NODE | VLIST_NODE | RULE_NODE | KERN_NODE => {
                                                                self.break_width[0] = self.break_width[0] - self.width(v);
                                                                if self.type_(v) == KERN_NODE
                                                                    && self.pdf_adjust_spacing() > 1
                                                                    && self.subtype(v) == NORMAL
                                                                {
                                                                    self.break_width[6] = self.break_width[6]
                                                                        - self.kern_stretch(v);
                                                                    self.break_width[7] = self.break_width[7]
                                                                        - self.kern_shrink(v);
                                                                }
                                                            }
                                                            _ => {
                                                                self.confusion(1326);
                                                            }
                                                        };
                                                    };
                                                }
                                                while s != 0 {
                                                    if self.is_char_node(s) {
                                                        f = self.type_(s);
                                                        self.break_width[0] = self.break_width[0]
                                                            + self
                                                                .font_info[(self.width_base[f as usize]
                                                                    + self
                                                                        .font_info[(self.char_base[f as usize] + self.subtype(s))
                                                                            as usize]
                                                                        .qqqq_b0()) as usize]
                                                                .int();
                                                        if self.pdf_adjust_spacing() > 1
                                                            && self.check_expand_pars(f)
                                                        {
                                                            self.prev_char_p = s;
                                                            self.break_width[6] = self.break_width[6]
                                                                + self.char_stretch(f, self.subtype(s));
                                                            self.break_width[7] = self.break_width[7]
                                                                + self.char_shrink(f, self.subtype(s));
                                                        }
                                                    } else {
                                                        match self.type_(s) {
                                                            LIGATURE_NODE => {
                                                                f = self.type_(s + 1);
                                                                self.break_width[0] = self.break_width[0]
                                                                    + self
                                                                        .font_info[(self.width_base[f as usize]
                                                                            + self
                                                                                .font_info[(self.char_base[f as usize]
                                                                                    + self.subtype(s + 1)) as usize]
                                                                                .qqqq_b0()) as usize]
                                                                        .int();
                                                                if self.pdf_adjust_spacing() > 1
                                                                    && self.check_expand_pars(f)
                                                                {
                                                                    self.prev_char_p = s;
                                                                    self.break_width[6] = self.break_width[6]
                                                                        + self.char_stretch(f, self.subtype(s + 1));
                                                                    self.break_width[7] = self.break_width[7]
                                                                        + self.char_shrink(f, self.subtype(s + 1));
                                                                }
                                                            }
                                                            HLIST_NODE | VLIST_NODE | RULE_NODE | KERN_NODE => {
                                                                self.break_width[0] = self.break_width[0] + self.width(s);
                                                                if self.type_(s) == KERN_NODE
                                                                    && self.pdf_adjust_spacing() > 1
                                                                    && self.subtype(s) == NORMAL
                                                                {
                                                                    self.break_width[6] = self.break_width[6]
                                                                        + self.kern_stretch(s);
                                                                    self.break_width[7] = self.break_width[7]
                                                                        + self.kern_shrink(s);
                                                                }
                                                            }
                                                            _ => {
                                                                self.confusion(1327);
                                                            }
                                                        };
                                                    };
                                                    s = self.link(s);
                                                }
                                                self.break_width[0] = self.break_width[0]
                                                    + self.disc_width[0];
                                                if self.pdf_adjust_spacing() > 1 {
                                                    self.break_width[6] = self.break_width[6]
                                                        + self.disc_width[6];
                                                    self.break_width[7] = self.break_width[7]
                                                        + self.disc_width[7];
                                                }
                                                if self.rlink(self.cur_p) == 0 {
                                                    s = self.link(v);
                                                }
                                            }
                                        }
                                        'l30: while s != 0 {
                                            if self.is_char_node(s) {
                                                break 'l30;
                                            }
                                            match self.type_(s) {
                                                GLUE_NODE => {
                                                    v = self.llink(s);
                                                    self.break_width[0] = self.break_width[0] - self.width(v);
                                                    self.break_width[(2 + self.type_(v) - 1) as usize] = self
                                                        .break_width[(2 + self.type_(v) - 1) as usize]
                                                        - self.stretch(v);
                                                    self.break_width[5] = self.break_width[5] - self.shrink(v);
                                                }
                                                PENALTY_NODE => {}
                                                MATH_NODE => {
                                                    self.break_width[0] = self.break_width[0] - self.width(s);
                                                }
                                                KERN_NODE => {
                                                    if self.subtype(s) != EXPLICIT {
                                                        break 'l30;
                                                    } else {
                                                        self.break_width[0] = self.break_width[0] - self.width(s);
                                                    };
                                                }
                                                _ => {
                                                    break 'l30;
                                                }
                                            };
                                            s = self.link(s);
                                        }
                                    }
                                    if self.type_(prev_r) == DELTA_NODE {
                                        self.mem[(prev_r + 1) as usize]
                                            .set_int(
                                                self.mem[(prev_r + 1) as usize].int()
                                                    - self.cur_active_width[0] + self.break_width[0],
                                            );
                                        self.mem[(prev_r + 2) as usize]
                                            .set_int(
                                                self.mem[(prev_r + 2) as usize].int()
                                                    - self.cur_active_width[1] + self.break_width[1],
                                            );
                                        self.mem[(prev_r + 3) as usize]
                                            .set_int(
                                                self.mem[(prev_r + 3) as usize].int()
                                                    - self.cur_active_width[2] + self.break_width[2],
                                            );
                                        self.mem[(prev_r + 4) as usize]
                                            .set_int(
                                                self.mem[(prev_r + 4) as usize].int()
                                                    - self.cur_active_width[3] + self.break_width[3],
                                            );
                                        self.mem[(prev_r + 5) as usize]
                                            .set_int(
                                                self.mem[(prev_r + 5) as usize].int()
                                                    - self.cur_active_width[4] + self.break_width[4],
                                            );
                                        self.mem[(prev_r + 6) as usize]
                                            .set_int(
                                                self.mem[(prev_r + 6) as usize].int()
                                                    - self.cur_active_width[5] + self.break_width[5],
                                            );
                                        if self.pdf_adjust_spacing() > 1 {
                                            self.mem[(prev_r + 7) as usize]
                                                .set_int(
                                                    self.mem[(prev_r + 7) as usize].int()
                                                        - self.cur_active_width[6] + self.break_width[6],
                                                );
                                            self.mem[(prev_r + 8) as usize]
                                                .set_int(
                                                    self.mem[(prev_r + 8) as usize].int()
                                                        - self.cur_active_width[7] + self.break_width[7],
                                                );
                                        }
                                    } else if prev_r == 4999992 {
                                        self.active_width[0] = self.break_width[0];
                                        self.active_width[1] = self.break_width[1];
                                        self.active_width[2] = self.break_width[2];
                                        self.active_width[3] = self.break_width[3];
                                        self.active_width[4] = self.break_width[4];
                                        self.active_width[5] = self.break_width[5];
                                        if self.pdf_adjust_spacing() > 1 {
                                            self.active_width[6] = self.break_width[6];
                                            self.active_width[7] = self.break_width[7];
                                        }
                                    } else {
                                        q = self.get_node(DELTA_NODE_SIZE);
                                        self.set_link(q, r);
                                        self.set_type(q, DELTA_NODE);
                                        self.set_subtype(q, 0);
                                        self.mem[(q + 1) as usize]
                                            .set_int(self.break_width[0] - self.cur_active_width[0]);
                                        self.mem[(q + 2) as usize]
                                            .set_int(self.break_width[1] - self.cur_active_width[1]);
                                        self.mem[(q + 3) as usize]
                                            .set_int(self.break_width[2] - self.cur_active_width[2]);
                                        self.mem[(q + 4) as usize]
                                            .set_int(self.break_width[3] - self.cur_active_width[3]);
                                        self.mem[(q + 5) as usize]
                                            .set_int(self.break_width[4] - self.cur_active_width[4]);
                                        self.mem[(q + 6) as usize]
                                            .set_int(self.break_width[5] - self.cur_active_width[5]);
                                        if self.pdf_adjust_spacing() > 1 {
                                            self.mem[(q + 7) as usize]
                                                .set_int(self.break_width[6] - self.cur_active_width[6]);
                                            self.mem[(q + 8) as usize]
                                                .set_int(self.break_width[7] - self.cur_active_width[7]);
                                        }
                                        self.set_link(prev_r, q);
                                        prev_prev_r = prev_r;
                                        prev_r = q;
                                    };
                                    if (self.adj_demerits()).abs()
                                        >= 1073741823 - self.minimum_demerits
                                    {
                                        self.minimum_demerits = 1073741822;
                                    } else {
                                        self.minimum_demerits += (self.adj_demerits()).abs();
                                    };
                                    for i0 in VERY_LOOSE_FIT..=TIGHT_FIT {
                                        fit_class = i0;
                                        if self.minimal_demerits[fit_class as usize]
                                            <= self.minimum_demerits
                                        {
                                            q = self.get_node(PASSIVE_NODE_SIZE);
                                            self.set_link(q, self.passive);
                                            self.passive = q;
                                            self.set_rlink(q, self.cur_p);
                                            self.pass_number += 1;
                                            self.set_info(q, self.pass_number);
                                            self.set_llink(q, self.best_place[fit_class as usize]);
                                            q = self.get_node(self.active_node_size);
                                            self.set_rlink(q, self.passive);
                                            self.set_llink(
                                                q,
                                                self.best_pl_line[fit_class as usize] + 1,
                                            );
                                            self.set_subtype(q, fit_class);
                                            self.set_type(q, break_type);
                                            self.set_total_demerits(
                                                q,
                                                self.minimal_demerits[fit_class as usize],
                                            );
                                            if self.do_last_line_fit {
                                                self.set_active_short(
                                                    q,
                                                    self.best_pl_short[fit_class as usize],
                                                );
                                                self.set_active_glue(
                                                    q,
                                                    self.best_pl_glue[fit_class as usize],
                                                );
                                            }
                                            self.set_link(q, r);
                                            self.set_link(prev_r, q);
                                            prev_r = q;
                                            if self.tracing_paragraphs() > 0 {
                                                self.print_nl(1328);
                                                self.print_int(self.info(self.passive));
                                                self.print(1329);
                                                self.print_int(self.llink(q) - 1);
                                                self.print_char(46);
                                                self.print_int(fit_class);
                                                if break_type == HYPHENATED {
                                                    self.print_char(45);
                                                }
                                                self.print(1330);
                                                self.print_int(self.total_demerits(q));
                                                if self.do_last_line_fit {
                                                    self.print(2047);
                                                    self.print_scaled(self.active_short(q));
                                                    if self.cur_p == 0 {
                                                        self.print(2048);
                                                    } else {
                                                        self.print(1400);
                                                    };
                                                    self.print_scaled(self.active_glue(q));
                                                }
                                                self.print(1331);
                                                if self.llink(self.passive) == 0 {
                                                    self.print_char(48);
                                                } else {
                                                    self.print_int(self.info(self.llink(self.passive)));
                                                };
                                            }
                                        }
                                        self.minimal_demerits[fit_class as usize] = 1073741823;
                                    }
                                    self.minimum_demerits = 1073741823;
                                    if r != 4999992 {
                                        q = self.get_node(DELTA_NODE_SIZE);
                                        self.set_link(q, r);
                                        self.set_type(q, DELTA_NODE);
                                        self.set_subtype(q, 0);
                                        self.mem[(q + 1) as usize]
                                            .set_int(self.cur_active_width[0] - self.break_width[0]);
                                        self.mem[(q + 2) as usize]
                                            .set_int(self.cur_active_width[1] - self.break_width[1]);
                                        self.mem[(q + 3) as usize]
                                            .set_int(self.cur_active_width[2] - self.break_width[2]);
                                        self.mem[(q + 4) as usize]
                                            .set_int(self.cur_active_width[3] - self.break_width[3]);
                                        self.mem[(q + 5) as usize]
                                            .set_int(self.cur_active_width[4] - self.break_width[4]);
                                        self.mem[(q + 6) as usize]
                                            .set_int(self.cur_active_width[5] - self.break_width[5]);
                                        if self.pdf_adjust_spacing() > 1 {
                                            self.mem[(q + 7) as usize]
                                                .set_int(self.cur_active_width[6] - self.break_width[6]);
                                            self.mem[(q + 8) as usize]
                                                .set_int(self.cur_active_width[7] - self.break_width[7]);
                                        }
                                        self.set_link(prev_r, q);
                                        prev_prev_r = prev_r;
                                        prev_r = q;
                                    }
                                }
                                if r == 4999992 {
                                    break 'l10;
                                }
                                if l > self.easy_line {
                                    line_width = self.second_width;
                                    old_l = 268435454;
                                } else {
                                    old_l = l;
                                    if l > self.last_special_line {
                                        line_width = self.second_width;
                                    } else if self.par_shape_ptr() == 0 {
                                        line_width = self.first_width;
                                    } else {
                                        line_width = self
                                            .mem[(self.par_shape_ptr() + 2 * l) as usize]
                                            .int();
                                    };
                                };
                            }
                            artificial_demerits = false;
                            shortfall = line_width - self.cur_active_width[0];
                            if self.pdf_protrude_chars() > 1 {
                                shortfall = shortfall + self.total_pw(r, self.cur_p);
                            }
                            if self.pdf_adjust_spacing() > 1 && shortfall != 0 {
                                margin_kern_stretch = 0;
                                margin_kern_shrink = 0;
                                if self.pdf_protrude_chars() > 1 {
                                    lp = self.last_leftmost_char;
                                    rp = self.last_rightmost_char;
                                    cp = self.avail;
                                    if cp == 0 {
                                        cp = self.get_avail();
                                    } else {
                                        self.avail = self.link(cp);
                                        self.set_link(cp, 0);
                                        self.dyn_used += 1;
                                    };
                                    if lp != 0 {
                                        self.set_subtype(cp, self.subtype(lp));
                                        self.set_type(cp, self.type_(lp));
                                        self.do_subst_font(cp, 1000);
                                        if self.type_(cp) != self.type_(lp) {
                                            margin_kern_stretch = margin_kern_stretch
                                                + self.char_pw(lp, 0) - self.char_pw(cp, 0);
                                        }
                                        self.set_type(cp, self.type_(lp));
                                        self.do_subst_font(cp, -1000);
                                        if self.type_(cp) != self.type_(lp) {
                                            margin_kern_shrink = margin_kern_shrink
                                                + self.char_pw(cp, 0) - self.char_pw(lp, 0);
                                        }
                                    }
                                    if rp != 0 {
                                        self.set_subtype(cp, self.subtype(rp));
                                        self.set_type(cp, self.type_(rp));
                                        self.do_subst_font(cp, 1000);
                                        if self.type_(cp) != self.type_(rp) {
                                            margin_kern_stretch = margin_kern_stretch
                                                + self.char_pw(rp, 0) - self.char_pw(cp, 0);
                                        }
                                        self.set_type(cp, self.type_(rp));
                                        self.do_subst_font(cp, -1000);
                                        if self.type_(cp) != self.type_(rp) {
                                            margin_kern_shrink = margin_kern_shrink
                                                + self.char_pw(cp, 0) - self.char_pw(rp, 0);
                                        }
                                    }
                                    self.set_link(cp, self.avail);
                                    self.avail = cp;
                                    self.dyn_used -= 1;
                                }
                                if shortfall > 0
                                    && self.total_font_stretch() + margin_kern_stretch > 0
                                {
                                    if self.total_font_stretch() + margin_kern_stretch
                                        > shortfall
                                    {
                                        shortfall = (self.total_font_stretch()
                                            + margin_kern_stretch)
                                            / (self.max_stretch_ratio / self.cur_font_step) / 2;
                                    } else {
                                        shortfall
                                            -= self.total_font_stretch() + margin_kern_stretch;
                                    };
                                } else if shortfall < 0
                                    && self.total_font_shrink() + margin_kern_shrink > 0
                                {
                                    if self.total_font_shrink() + margin_kern_shrink
                                        > -shortfall
                                    {
                                        shortfall = -((self.total_font_shrink()
                                            + margin_kern_shrink)
                                            / (self.max_shrink_ratio / self.cur_font_step) / 2);
                                    } else {
                                        shortfall += self.total_font_shrink() + margin_kern_shrink;
                                    };
                                }
                            }
                            if shortfall > 0 {
                                if self.cur_active_width[2] != 0
                                    || self.cur_active_width[3] != 0
                                    || self.cur_active_width[4] != 0
                                {
                                    if self.do_last_line_fit {
                                        if self.cur_p == 0 {
                                            'l45: {
                                                if self.active_short(r) == 0 || self.active_glue(r) <= 0 {
                                                    break 'l45;
                                                }
                                                if self.cur_active_width[2] != self.fill_width[0]
                                                    || self.cur_active_width[3] != self.fill_width[1]
                                                    || self.cur_active_width[4] != self.fill_width[2]
                                                {
                                                    break 'l45;
                                                }
                                                if self.active_short(r) > 0 {
                                                    g = self.cur_active_width[1];
                                                } else {
                                                    g = self.cur_active_width[5];
                                                };
                                                if g <= 0 {
                                                    break 'l45;
                                                }
                                                self.arith_error = false;
                                                g = self
                                                    .fract(
                                                        g,
                                                        self.active_short(r),
                                                        self.active_glue(r),
                                                        1073741823,
                                                    );
                                                if self.last_line_fit() < 1000 {
                                                    g = self.fract(g, self.last_line_fit(), 1000, 1073741823);
                                                }
                                                if self.arith_error {
                                                    if self.active_short(r) > 0 {
                                                        g = 1073741823;
                                                    } else {
                                                        g = -1073741823;
                                                    };
                                                }
                                                if g > 0 {
                                                    if g > shortfall {
                                                        g = shortfall;
                                                    }
                                                    if g > 7230584 {
                                                        if self.cur_active_width[1] < 1663497 {
                                                            b = INF_BAD;
                                                            fit_class = VERY_LOOSE_FIT;
                                                            break 'l40;
                                                        }
                                                    }
                                                    b = self.badness(g, self.cur_active_width[1]);
                                                    if b > 12 {
                                                        if b > 99 {
                                                            fit_class = VERY_LOOSE_FIT;
                                                        } else {
                                                            fit_class = LOOSE_FIT;
                                                        };
                                                    } else {
                                                        fit_class = DECENT_FIT;
                                                    };
                                                    break 'l40;
                                                } else if g < 0 {
                                                    if -g > self.cur_active_width[5] {
                                                        g = -self.cur_active_width[5];
                                                    }
                                                    b = self.badness(-g, self.cur_active_width[5]);
                                                    if b > 12 {
                                                        fit_class = TIGHT_FIT;
                                                    } else {
                                                        fit_class = DECENT_FIT;
                                                    };
                                                    break 'l40;
                                                }
                                            };
                                        }
                                        shortfall = 0;
                                    }
                                    b = 0;
                                    fit_class = DECENT_FIT;
                                } else {
                                    'l31: {
                                        if shortfall > 7230584 {
                                            if self.cur_active_width[1] < 1663497 {
                                                b = INF_BAD;
                                                fit_class = VERY_LOOSE_FIT;
                                                break 'l31;
                                            }
                                        }
                                        b = self.badness(shortfall, self.cur_active_width[1]);
                                        if b > 12 {
                                            if b > 99 {
                                                fit_class = VERY_LOOSE_FIT;
                                            } else {
                                                fit_class = LOOSE_FIT;
                                            };
                                        } else {
                                            fit_class = DECENT_FIT;
                                        };
                                    };
                                };
                            } else {
                                if -shortfall > self.cur_active_width[5] {
                                    b = 10001;
                                } else {
                                    b = self.badness(-shortfall, self.cur_active_width[5]);
                                };
                                if b > 12 {
                                    fit_class = TIGHT_FIT;
                                } else {
                                    fit_class = DECENT_FIT;
                                };
                            };
                            if self.do_last_line_fit {
                                if self.cur_p == 0 {
                                    shortfall = 0;
                                }
                                if shortfall > 0 {
                                    g = self.cur_active_width[1];
                                } else if shortfall < 0 {
                                    g = self.cur_active_width[5];
                                } else {
                                    g = 0;
                                };
                            }
                        };
                        if b > INF_BAD || pi == EJECT_PENALTY {
                            if self.final_pass && self.minimum_demerits == 1073741823
                                && self.link(r) == 4999992 && prev_r == 4999992
                            {
                                artificial_demerits = true;
                            } else if b > self.threshold {
                                break 'l60;
                            }
                            node_r_stays_active = false;
                        } else {
                            prev_r = r;
                            if b > self.threshold {
                                continue 'l22_loop;
                            }
                            node_r_stays_active = true;
                        };
                        if artificial_demerits {
                            d = 0;
                        } else {
                            d = self.line_penalty() + b;
                            if (d).abs() >= 10000 {
                                d = 100000000;
                            } else {
                                d *= d;
                            };
                            if pi != 0 {
                                if pi > 0 {
                                    d += pi * pi;
                                } else if pi > EJECT_PENALTY {
                                    d -= pi * pi;
                                }
                            }
                            if break_type == HYPHENATED && self.type_(r) == HYPHENATED {
                                if self.cur_p != 0 {
                                    d += self.double_hyphen_demerits();
                                } else {
                                    d += self.final_hyphen_demerits();
                                };
                            }
                            if (fit_class - self.subtype(r)).abs() > 1 {
                                d += self.adj_demerits();
                            }
                        };
                        if self.tracing_paragraphs() > 0 {
                            if self.printed_node != self.cur_p {
                                self.print_nl(347);
                                if self.cur_p == 0 {
                                    self.short_display(self.link(self.printed_node));
                                } else {
                                    save_link = self.link(self.cur_p);
                                    self.set_link(self.cur_p, 0);
                                    self.print_nl(347);
                                    self.short_display(self.link(self.printed_node));
                                    self.set_link(self.cur_p, save_link);
                                };
                                self.printed_node = self.cur_p;
                            }
                            self.print_nl(64);
                            if self.cur_p == 0 {
                                self.print_esc(673);
                            } else if self.type_(self.cur_p) != GLUE_NODE {
                                if self.type_(self.cur_p) == PENALTY_NODE {
                                    self.print_esc(602);
                                } else if self.type_(self.cur_p) == DISC_NODE {
                                    self.print_esc(360);
                                } else if self.type_(self.cur_p) == KERN_NODE {
                                    self.print_esc(324);
                                } else {
                                    self.print_esc(354);
                                };
                            }
                            self.print(1332);
                            if self.rlink(r) == 0 {
                                self.print_char(48);
                            } else {
                                self.print_int(self.info(self.rlink(r)));
                            };
                            self.print(1333);
                            if b > INF_BAD {
                                self.print_char(42);
                            } else {
                                self.print_int(b);
                            };
                            self.print(1334);
                            self.print_int(pi);
                            self.print(1335);
                            if artificial_demerits {
                                self.print_char(42);
                            } else {
                                self.print_int(d);
                            };
                        }
                        d += self.total_demerits(r);
                        if d <= self.minimal_demerits[fit_class as usize] {
                            self.minimal_demerits[fit_class as usize] = d;
                            self.best_place[fit_class as usize] = self.rlink(r);
                            self.best_pl_line[fit_class as usize] = l;
                            if self.do_last_line_fit {
                                self.best_pl_short[fit_class as usize] = shortfall;
                                self.best_pl_glue[fit_class as usize] = g;
                            }
                            if d < self.minimum_demerits {
                                self.minimum_demerits = d;
                            }
                        }
                        if node_r_stays_active {
                            continue 'l22_loop;
                        }
                        break 'l22_loop;
                    };
                };
                self.set_link(prev_r, self.link(r));
                self.free_node(r, self.active_node_size);
                if prev_r == 4999992 {
                    r = self.link(4999992);
                    if self.type_(r) == DELTA_NODE {
                        self.active_width[0] = self.active_width[0]
                            + self.mem[(r + 1) as usize].int();
                        self.active_width[1] = self.active_width[1]
                            + self.mem[(r + 2) as usize].int();
                        self.active_width[2] = self.active_width[2]
                            + self.mem[(r + 3) as usize].int();
                        self.active_width[3] = self.active_width[3]
                            + self.mem[(r + 4) as usize].int();
                        self.active_width[4] = self.active_width[4]
                            + self.mem[(r + 5) as usize].int();
                        self.active_width[5] = self.active_width[5]
                            + self.mem[(r + 6) as usize].int();
                        if self.pdf_adjust_spacing() > 1 {
                            self.active_width[6] = self.active_width[6]
                                + self.mem[(r + 7) as usize].int();
                            self.active_width[7] = self.active_width[7]
                                + self.mem[(r + 8) as usize].int();
                        }
                        self.cur_active_width[0] = self.active_width[0];
                        self.cur_active_width[1] = self.active_width[1];
                        self.cur_active_width[2] = self.active_width[2];
                        self.cur_active_width[3] = self.active_width[3];
                        self.cur_active_width[4] = self.active_width[4];
                        self.cur_active_width[5] = self.active_width[5];
                        if self.pdf_adjust_spacing() > 1 {
                            self.cur_active_width[6] = self.active_width[6];
                            self.cur_active_width[7] = self.active_width[7];
                        }
                        self.set_link(4999992, self.link(r));
                        self.free_node(r, DELTA_NODE_SIZE);
                    }
                } else if self.type_(prev_r) == DELTA_NODE {
                    r = self.link(prev_r);
                    if r == 4999992 {
                        self.cur_active_width[0] = self.cur_active_width[0]
                            - self.mem[(prev_r + 1) as usize].int();
                        self.cur_active_width[1] = self.cur_active_width[1]
                            - self.mem[(prev_r + 2) as usize].int();
                        self.cur_active_width[2] = self.cur_active_width[2]
                            - self.mem[(prev_r + 3) as usize].int();
                        self.cur_active_width[3] = self.cur_active_width[3]
                            - self.mem[(prev_r + 4) as usize].int();
                        self.cur_active_width[4] = self.cur_active_width[4]
                            - self.mem[(prev_r + 5) as usize].int();
                        self.cur_active_width[5] = self.cur_active_width[5]
                            - self.mem[(prev_r + 6) as usize].int();
                        if self.pdf_adjust_spacing() > 1 {
                            self.cur_active_width[6] = self.cur_active_width[6]
                                - self.mem[(prev_r + 7) as usize].int();
                            self.cur_active_width[7] = self.cur_active_width[7]
                                - self.mem[(prev_r + 8) as usize].int();
                        }
                        self.set_link(prev_prev_r, 4999992);
                        self.free_node(prev_r, DELTA_NODE_SIZE);
                        prev_r = prev_prev_r;
                    } else if self.type_(r) == DELTA_NODE {
                        self.cur_active_width[0] = self.cur_active_width[0]
                            + self.mem[(r + 1) as usize].int();
                        self.cur_active_width[1] = self.cur_active_width[1]
                            + self.mem[(r + 2) as usize].int();
                        self.cur_active_width[2] = self.cur_active_width[2]
                            + self.mem[(r + 3) as usize].int();
                        self.cur_active_width[3] = self.cur_active_width[3]
                            + self.mem[(r + 4) as usize].int();
                        self.cur_active_width[4] = self.cur_active_width[4]
                            + self.mem[(r + 5) as usize].int();
                        self.cur_active_width[5] = self.cur_active_width[5]
                            + self.mem[(r + 6) as usize].int();
                        if self.pdf_adjust_spacing() > 1 {
                            self.cur_active_width[6] = self.cur_active_width[6]
                                + self.mem[(r + 7) as usize].int();
                            self.cur_active_width[7] = self.cur_active_width[7]
                                + self.mem[(r + 8) as usize].int();
                        }
                        self.mem[(prev_r + 1) as usize]
                            .set_int(
                                self.mem[(prev_r + 1) as usize].int()
                                    + self.mem[(r + 1) as usize].int(),
                            );
                        self.mem[(prev_r + 2) as usize]
                            .set_int(
                                self.mem[(prev_r + 2) as usize].int()
                                    + self.mem[(r + 2) as usize].int(),
                            );
                        self.mem[(prev_r + 3) as usize]
                            .set_int(
                                self.mem[(prev_r + 3) as usize].int()
                                    + self.mem[(r + 3) as usize].int(),
                            );
                        self.mem[(prev_r + 4) as usize]
                            .set_int(
                                self.mem[(prev_r + 4) as usize].int()
                                    + self.mem[(r + 4) as usize].int(),
                            );
                        self.mem[(prev_r + 5) as usize]
                            .set_int(
                                self.mem[(prev_r + 5) as usize].int()
                                    + self.mem[(r + 5) as usize].int(),
                            );
                        self.mem[(prev_r + 6) as usize]
                            .set_int(
                                self.mem[(prev_r + 6) as usize].int()
                                    + self.mem[(r + 6) as usize].int(),
                            );
                        if self.pdf_adjust_spacing() > 1 {
                            self.mem[(prev_r + 7) as usize]
                                .set_int(
                                    self.mem[(prev_r + 7) as usize].int()
                                        + self.mem[(r + 7) as usize].int(),
                                );
                            self.mem[(prev_r + 8) as usize]
                                .set_int(
                                    self.mem[(prev_r + 8) as usize].int()
                                        + self.mem[(r + 8) as usize].int(),
                                );
                        }
                        self.set_link(prev_r, self.link(r));
                        self.free_node(r, DELTA_NODE_SIZE);
                    }
                }
            };
        };
        if self.cur_p == self.printed_node {
            if self.cur_p != 0 {
                if self.type_(self.cur_p) == DISC_NODE {
                    t = self.subtype(self.cur_p);
                    while t > 0 {
                        t -= 1;
                        self.printed_node = self.link(self.printed_node);
                    }
                }
            }
        }
    }
    /// Since `line_break` is a rather lengthy procedure—sort of a small world unto
    /// itself—we must build it up little by little, somewhat more cautiously
    /// than we have done with the simpler procedures of TeX. Here is the
    /// general outline.
    ///
    /// §998
    pub fn line_break(&mut self, mut d: bool) {
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut s: i32 = 0;
        let mut prev_s: i32 = 0;
        let mut f: i32 = 0;
        let mut j: i32 = 0;
        let mut c: i32 = 0;
        self.pack_begin_line = self.mode_line();
        self.set_link(4999996, self.link(self.head()));
        if self.is_char_node(self.tail()) {
            self.prev_tail = self.tail();
            let t0 = self.new_penalty(INF_PENALTY);
            self.set_link(self.tail(), t0);
            self.set_tail(self.link(self.tail()));
        } else if self.type_(self.tail()) != GLUE_NODE {
            self.prev_tail = self.tail();
            let t1 = self.new_penalty(INF_PENALTY);
            self.set_link(self.tail(), t1);
            self.set_tail(self.link(self.tail()));
        } else {
            self.set_type(self.tail(), PENALTY_NODE);
            self.delete_glue_ref(self.llink(self.tail()));
            self.flush_node_list(self.rlink(self.tail()));
            self.set_penalty(self.tail(), INF_PENALTY);
        };
        let t2 = self.new_param_glue(PAR_FILL_SKIP_CODE);
        self.set_link(self.tail(), t2);
        self.last_line_fill = self.link(self.tail());
        self.init_cur_lang = self.prev_graf() % 65536;
        self.init_l_hyf = self.prev_graf() / 4194304;
        self.init_r_hyf = self.prev_graf() / 65536 % 64;
        self.pop_nest();
        self.no_shrink_error_yet = true;
        if self.subtype(self.left_skip()) != NORMAL
            && self.shrink(self.left_skip()) != 0
        {
            let t3 = self.finite_shrink(self.left_skip());
            self.set_left_skip(t3);
        }
        if self.subtype(self.right_skip()) != NORMAL
            && self.shrink(self.right_skip()) != 0
        {
            let t4 = self.finite_shrink(self.right_skip());
            self.set_right_skip(t4);
        }
        q = self.left_skip();
        r = self.right_skip();
        self.background[0] = self.width(q) + self.width(r);
        self.background[1] = 0;
        self.background[2] = 0;
        self.background[3] = 0;
        self.background[4] = 0;
        self.background[(2 + self.type_(q) - 1) as usize] = self.stretch(q);
        self.background[(2 + self.type_(r) - 1) as usize] = self
            .background[(2 + self.type_(r) - 1) as usize] + self.stretch(r);
        self.background[5] = self.shrink(q) + self.shrink(r);
        if self.pdf_adjust_spacing() > 1 {
            self.background[6] = 0;
            self.background[7] = 0;
            self.max_stretch_ratio = -1;
            self.max_shrink_ratio = -1;
            self.cur_font_step = -1;
            self.prev_char_p = 0;
        }
        self.do_last_line_fit = false;
        self.active_node_size = ACTIVE_NODE_SIZE_NORMAL;
        if self.last_line_fit() > 0 {
            q = self.llink(self.last_line_fill);
            if self.stretch(q) > 0 && self.type_(q) > NORMAL {
                if self.background[2] == 0 && self.background[3] == 0
                    && self.background[4] == 0
                {
                    self.do_last_line_fit = true;
                    self.active_node_size = ACTIVE_NODE_SIZE_EXTENDED;
                    self.fill_width[0] = 0;
                    self.fill_width[1] = 0;
                    self.fill_width[2] = 0;
                    self.fill_width[(self.type_(q) - 1) as usize] = self.stretch(q);
                }
            }
        }
        self.minimum_demerits = 1073741823;
        self.minimal_demerits[3] = 1073741823;
        self.minimal_demerits[2] = 1073741823;
        self.minimal_demerits[1] = 1073741823;
        self.minimal_demerits[0] = 1073741823;
        if self.par_shape_ptr() == 0 {
            if self.hang_indent() == 0 {
                self.last_special_line = 0;
                self.second_width = self.hsize();
                self.second_indent = 0;
            } else {
                self.last_special_line = (self.hang_after()).abs();
                if self.hang_after() < 0 {
                    self.first_width = self.hsize() - (self.hang_indent()).abs();
                    if self.hang_indent() >= 0 {
                        self.first_indent = self.hang_indent();
                    } else {
                        self.first_indent = 0;
                    };
                    self.second_width = self.hsize();
                    self.second_indent = 0;
                } else {
                    self.first_width = self.hsize();
                    self.first_indent = 0;
                    self.second_width = self.hsize() - (self.hang_indent()).abs();
                    if self.hang_indent() >= 0 {
                        self.second_indent = self.hang_indent();
                    } else {
                        self.second_indent = 0;
                    };
                };
            };
        } else {
            self.last_special_line = self.info(self.par_shape_ptr()) - 1;
            self.second_width = self
                .mem[(self.par_shape_ptr() + 2 * (self.last_special_line + 1))
                    as usize]
                .int();
            self.second_indent = self
                .mem[(self.par_shape_ptr() + 2 * self.last_special_line + 1)
                    as usize]
                .int();
        };
        if self.looseness() == 0 {
            self.easy_line = self.last_special_line;
        } else {
            self.easy_line = 268435455;
        };
        self.threshold = self.pretolerance();
        if self.threshold >= 0 {
            if self.tracing_paragraphs() > 0 {
                self.begin_diagnostic();
                self.print_nl(1336);
            }
            self.second_pass = false;
            self.final_pass = false;
        } else {
            self.threshold = self.tolerance();
            self.second_pass = true;
            self.final_pass = self.emergency_stretch() <= 0;
            if self.tracing_paragraphs() > 0 {
                self.begin_diagnostic();
            }
        };
        'l30: loop {
            if self.threshold > INF_BAD {
                self.threshold = INF_BAD;
            }
            if self.second_pass {
                if self.trie_not_ready {
                    self.init_trie();
                }
                self.cur_lang = self.init_cur_lang;
                self.l_hyf = self.init_l_hyf;
                self.r_hyf = self.init_r_hyf;
                if self.trie_char(self.hyph_start + self.cur_lang) != self.cur_lang {
                    self.hyph_index = 0;
                } else {
                    self.hyph_index = self
                        .trie_link(self.hyph_start + self.cur_lang);
                };
            }
            q = self.get_node(self.active_node_size);
            self.set_type(q, UNHYPHENATED);
            self.set_subtype(q, DECENT_FIT);
            self.set_link(q, 4999992);
            self.set_rlink(q, 0);
            self.set_llink(q, self.prev_graf() + 1);
            self.set_total_demerits(q, 0);
            self.set_link(4999992, q);
            if self.do_last_line_fit {
                self.set_active_short(q, 0);
                self.set_active_glue(q, 0);
            }
            self.active_width[0] = self.background[0];
            self.active_width[1] = self.background[1];
            self.active_width[2] = self.background[2];
            self.active_width[3] = self.background[3];
            self.active_width[4] = self.background[4];
            self.active_width[5] = self.background[5];
            if self.pdf_adjust_spacing() > 1 {
                self.active_width[6] = self.background[6];
                self.active_width[7] = self.background[7];
            }
            self.passive = 0;
            self.printed_node = 4999996;
            self.pass_number = 0;
            self.font_in_short_display = FONT_BASE;
            self.cur_p = self.link(4999996);
            self.auto_breaking = true;
            self.prev_p = self.cur_p;
            self.prev_char_p = 0;
            self.prev_legal = 0;
            self.rejected_cur_p = 0;
            self.try_prev_break = false;
            self.before_rejected_cur_p = false;
            self.first_p = self.cur_p;
            while self.cur_p != 0 && self.link(4999992) != 4999992 {
                'l35: {
                    if self.is_char_node(self.cur_p) {
                        self.prev_p = self.cur_p;
                        loop {
                            f = self.type_(self.cur_p);
                            self.set_act_width(
                                self.act_width()
                                    + self
                                        .font_info[(self.width_base[f as usize]
                                            + self
                                                .font_info[(self.char_base[f as usize]
                                                    + self.subtype(self.cur_p)) as usize]
                                                .qqqq_b0()) as usize]
                                        .int(),
                            );
                            if self.pdf_adjust_spacing() > 1
                                && self.check_expand_pars(f)
                            {
                                self.prev_char_p = self.cur_p;
                                self.active_width[6] = self.active_width[6]
                                    + self.char_stretch(f, self.subtype(self.cur_p));
                                self.active_width[7] = self.active_width[7]
                                    + self.char_shrink(f, self.subtype(self.cur_p));
                            }
                            self.cur_p = self.link(self.cur_p);
                            if !self.is_char_node(self.cur_p) {
                                break;
                            }
                        };
                    }
                    match self.type_(self.cur_p) {
                        HLIST_NODE | VLIST_NODE | RULE_NODE => {
                            self.set_act_width(
                                self.act_width() + self.width(self.cur_p),
                            );
                        }
                        WHATSIT_NODE => {
                            if self.subtype(self.cur_p) == LANGUAGE_NODE {
                                self.cur_lang = self.what_lang(self.cur_p);
                                self.l_hyf = self.what_lhm(self.cur_p);
                                self.r_hyf = self.what_rhm(self.cur_p);
                            }
                            if self.subtype(self.cur_p) == 12
                                || self.subtype(self.cur_p) == 14
                            {
                                self.set_act_width(
                                    self.act_width() + self.pdf_width(self.cur_p),
                                );
                            }
                        }
                        GLUE_NODE => {
                            if self.auto_breaking {
                                if self.is_char_node(self.prev_p) {
                                    self.try_break(0, UNHYPHENATED);
                                } else if self.precedes_break(self.prev_p) {
                                    self.try_break(0, UNHYPHENATED);
                                } else if self.type_(self.prev_p) == KERN_NODE
                                    && self.subtype(self.prev_p) != EXPLICIT
                                {
                                    self.try_break(0, UNHYPHENATED);
                                }
                            }
                            if self.subtype(self.llink(self.cur_p)) != NORMAL
                                && self.shrink(self.llink(self.cur_p)) != 0
                            {
                                let t5 = self.finite_shrink(self.llink(self.cur_p));
                                self.set_llink(self.cur_p, t5);
                            }
                            q = self.llink(self.cur_p);
                            self.set_act_width(self.act_width() + self.width(q));
                            self.active_width[(2 + self.type_(q) - 1) as usize] = self
                                .active_width[(2 + self.type_(q) - 1) as usize]
                                + self.stretch(q);
                            self.active_width[5] = self.active_width[5]
                                + self.shrink(q);
                            if self.second_pass && self.auto_breaking {
                                'l31: {
                                    prev_s = self.cur_p;
                                    s = self.link(prev_s);
                                    if s != 0 {
                                        'l34: {
                                            'l33: {
                                                'l32: loop {
                                                    'l22: {
                                                        if self.is_char_node(s) {
                                                            c = self.subtype(s);
                                                            self.hf = self.type_(s);
                                                        } else if self.type_(s) == LIGATURE_NODE {
                                                            if self.lig_ptr(s) == 0 {
                                                                break 'l22;
                                                            } else {
                                                                q = self.lig_ptr(s);
                                                                c = self.subtype(q);
                                                                self.hf = self.type_(q);
                                                            };
                                                        } else if self.type_(s) == KERN_NODE
                                                            && self.subtype(s) == NORMAL
                                                        {
                                                            break 'l22;
                                                        } else if self.type_(s) == MATH_NODE
                                                            && self.subtype(s) >= L_CODE
                                                        {
                                                            break 'l22;
                                                        } else if self.type_(s) == WHATSIT_NODE {
                                                            if self.subtype(s) == LANGUAGE_NODE {
                                                                self.cur_lang = self.what_lang(s);
                                                                self.l_hyf = self.what_lhm(s);
                                                                self.r_hyf = self.what_rhm(s);
                                                                if self.trie_char(self.hyph_start + self.cur_lang)
                                                                    != self.cur_lang
                                                                {
                                                                    self.hyph_index = 0;
                                                                } else {
                                                                    self.hyph_index = self
                                                                        .trie_link(self.hyph_start + self.cur_lang);
                                                                };
                                                            }
                                                            break 'l22;
                                                        } else {
                                                            break 'l31;
                                                        };
                                                        if self.hyph_index == 0 {
                                                            self.hc[0] = self.lc_code(c) as u16;
                                                        } else if self.trie_char(self.hyph_index + c) != c {
                                                            self.hc[0] = 0;
                                                        } else {
                                                            self.hc[0] = self.trie_op(self.hyph_index + c) as u16;
                                                        };
                                                        if self.hc[0] as i32 != 0 {
                                                            if self.hc[0] as i32 == c || self.uc_hyph() > 0 {
                                                                break 'l32;
                                                            } else {
                                                                break 'l31;
                                                            };
                                                        }
                                                    };
                                                    prev_s = s;
                                                    s = self.link(prev_s);
                                                };
                                                self.hyf_char = self.hyphen_char[self.hf as usize];
                                                if self.hyf_char < 0 {
                                                    break 'l31;
                                                }
                                                if self.hyf_char > 255 {
                                                    break 'l31;
                                                }
                                                self.ha = prev_s;
                                                if self.l_hyf + self.r_hyf > 63 {
                                                    break 'l31;
                                                }
                                                self.hn = 0;
                                                loop {
                                                    if self.is_char_node(s) {
                                                        if self.type_(s) != self.hf {
                                                            break 'l33;
                                                        }
                                                        self.hyf_bchar = self.subtype(s);
                                                        c = self.hyf_bchar;
                                                        if self.hyph_index == 0 {
                                                            self.hc[0] = self.lc_code(c) as u16;
                                                        } else if self.trie_char(self.hyph_index + c) != c {
                                                            self.hc[0] = 0;
                                                        } else {
                                                            self.hc[0] = self.trie_op(self.hyph_index + c) as u16;
                                                        };
                                                        if self.hc[0] as i32 == 0 {
                                                            break 'l33;
                                                        }
                                                        if self.hn == 63 {
                                                            break 'l33;
                                                        }
                                                        self.hb = s;
                                                        self.hn += 1;
                                                        self.hu[self.hn as usize] = c as u16;
                                                        self.hc[self.hn as usize] = self.hc[0] as i32 as u16;
                                                        self.hyf_bchar = 256;
                                                    } else if self.type_(s) == LIGATURE_NODE {
                                                        if self.type_(s + 1) != self.hf {
                                                            break 'l33;
                                                        }
                                                        j = self.hn;
                                                        q = self.lig_ptr(s);
                                                        if q > 0 {
                                                            self.hyf_bchar = self.subtype(q);
                                                        }
                                                        while q > 0 {
                                                            c = self.subtype(q);
                                                            if self.hyph_index == 0 {
                                                                self.hc[0] = self.lc_code(c) as u16;
                                                            } else if self.trie_char(self.hyph_index + c) != c {
                                                                self.hc[0] = 0;
                                                            } else {
                                                                self.hc[0] = self.trie_op(self.hyph_index + c) as u16;
                                                            };
                                                            if self.hc[0] as i32 == 0 {
                                                                break 'l33;
                                                            }
                                                            if j == 63 {
                                                                break 'l33;
                                                            }
                                                            j += 1;
                                                            self.hu[j as usize] = c as u16;
                                                            self.hc[j as usize] = self.hc[0] as i32 as u16;
                                                            q = self.link(q);
                                                        }
                                                        self.hb = s;
                                                        self.hn = j;
                                                        if odd(self.subtype(s)) {
                                                            self.hyf_bchar = self.font_bchar[self.hf as usize] as i32;
                                                        } else {
                                                            self.hyf_bchar = 256;
                                                        };
                                                    } else if self.type_(s) == KERN_NODE
                                                        && self.subtype(s) == NORMAL
                                                    {
                                                        self.hb = s;
                                                        self.hyf_bchar = self.font_bchar[self.hf as usize] as i32;
                                                    } else {
                                                        break 'l33;
                                                    };
                                                    s = self.link(s);
                                                };
                                            };
                                            if self.hn < self.l_hyf + self.r_hyf {
                                                break 'l31;
                                            }
                                            loop {
                                                if !self.is_char_node(s) {
                                                    match self.type_(s) {
                                                        LIGATURE_NODE => {}
                                                        KERN_NODE => {
                                                            if self.subtype(s) != NORMAL {
                                                                break 'l34;
                                                            }
                                                        }
                                                        WHATSIT_NODE
                                                        | GLUE_NODE
                                                        | PENALTY_NODE
                                                        | INS_NODE
                                                        | ADJUST_NODE
                                                        | MARK_NODE => {
                                                            break 'l34;
                                                        }
                                                        MATH_NODE => {
                                                            if self.subtype(s) >= L_CODE {
                                                                break 'l34;
                                                            } else {
                                                                break 'l31;
                                                            };
                                                        }
                                                        _ => {
                                                            break 'l31;
                                                        }
                                                    };
                                                }
                                                s = self.link(s);
                                            };
                                        };
                                        self.hyphenate();
                                    }
                                };
                            }
                        }
                        KERN_NODE => {
                            if self.subtype(self.cur_p) == EXPLICIT {
                                if !self.is_char_node(self.link(self.cur_p))
                                    && self.auto_breaking
                                {
                                    if self.type_(self.link(self.cur_p)) == GLUE_NODE {
                                        self.try_break(0, UNHYPHENATED);
                                    }
                                }
                                self.set_act_width(
                                    self.act_width() + self.width(self.cur_p),
                                );
                            } else {
                                self.set_act_width(
                                    self.act_width() + self.width(self.cur_p),
                                );
                                if self.pdf_adjust_spacing() > 1
                                    && self.subtype(self.cur_p) == NORMAL
                                {
                                    self.active_width[6] = self.active_width[6]
                                        + self.kern_stretch(self.cur_p);
                                    self.active_width[7] = self.active_width[7]
                                        + self.kern_shrink(self.cur_p);
                                }
                            };
                        }
                        LIGATURE_NODE => {
                            f = self.type_(self.cur_p + 1);
                            self.set_act_width(
                                self.act_width()
                                    + self
                                        .font_info[(self.width_base[f as usize]
                                            + self
                                                .font_info[(self.char_base[f as usize]
                                                    + self.subtype(self.cur_p + 1)) as usize]
                                                .qqqq_b0()) as usize]
                                        .int(),
                            );
                            if self.pdf_adjust_spacing() > 1
                                && self.check_expand_pars(f)
                            {
                                self.prev_char_p = self.cur_p;
                                self.active_width[6] = self.active_width[6]
                                    + self.char_stretch(f, self.subtype(self.cur_p + 1));
                                self.active_width[7] = self.active_width[7]
                                    + self.char_shrink(f, self.subtype(self.cur_p + 1));
                            }
                        }
                        DISC_NODE => {
                            s = self.llink(self.cur_p);
                            self.disc_width[0] = 0;
                            if self.pdf_adjust_spacing() > 1 {
                                self.disc_width[6] = 0;
                                self.disc_width[7] = 0;
                            }
                            if s == 0 {
                                self.try_break(self.ex_hyphen_penalty(), HYPHENATED);
                            } else {
                                loop {
                                    if self.is_char_node(s) {
                                        f = self.type_(s);
                                        self.disc_width[0] = self.disc_width[0]
                                            + self
                                                .font_info[(self.width_base[f as usize]
                                                    + self
                                                        .font_info[(self.char_base[f as usize] + self.subtype(s))
                                                            as usize]
                                                        .qqqq_b0()) as usize]
                                                .int();
                                        if self.pdf_adjust_spacing() > 1
                                            && self.check_expand_pars(f)
                                        {
                                            self.prev_char_p = s;
                                            self.disc_width[6] = self.disc_width[6]
                                                + self.char_stretch(f, self.subtype(s));
                                            self.disc_width[7] = self.disc_width[7]
                                                + self.char_shrink(f, self.subtype(s));
                                        }
                                    } else {
                                        match self.type_(s) {
                                            LIGATURE_NODE => {
                                                f = self.type_(s + 1);
                                                self.disc_width[0] = self.disc_width[0]
                                                    + self
                                                        .font_info[(self.width_base[f as usize]
                                                            + self
                                                                .font_info[(self.char_base[f as usize]
                                                                    + self.subtype(s + 1)) as usize]
                                                                .qqqq_b0()) as usize]
                                                        .int();
                                                if self.pdf_adjust_spacing() > 1
                                                    && self.check_expand_pars(f)
                                                {
                                                    self.prev_char_p = s;
                                                    self.disc_width[6] = self.disc_width[6]
                                                        + self.char_stretch(f, self.subtype(s + 1));
                                                    self.disc_width[7] = self.disc_width[7]
                                                        + self.char_shrink(f, self.subtype(s + 1));
                                                }
                                            }
                                            HLIST_NODE | VLIST_NODE | RULE_NODE | KERN_NODE => {
                                                self.disc_width[0] = self.disc_width[0] + self.width(s);
                                                if self.type_(s) == KERN_NODE
                                                    && self.pdf_adjust_spacing() > 1
                                                    && self.subtype(s) == NORMAL
                                                {
                                                    self.disc_width[6] = self.disc_width[6]
                                                        + self.kern_stretch(s);
                                                    self.disc_width[7] = self.disc_width[7]
                                                        + self.kern_shrink(s);
                                                }
                                            }
                                            _ => {
                                                self.confusion(1340);
                                            }
                                        };
                                    };
                                    s = self.link(s);
                                    if s == 0 {
                                        break;
                                    }
                                };
                                self.active_width[0] = self.active_width[0]
                                    + self.disc_width[0];
                                if self.pdf_adjust_spacing() > 1 {
                                    self.active_width[6] = self.active_width[6]
                                        + self.disc_width[6];
                                    self.active_width[7] = self.active_width[7]
                                        + self.disc_width[7];
                                }
                                self.try_break(self.hyphen_penalty(), HYPHENATED);
                                self.active_width[0] = self.active_width[0]
                                    - self.disc_width[0];
                                if self.pdf_adjust_spacing() > 1 {
                                    self.active_width[6] = self.active_width[6]
                                        - self.disc_width[6];
                                    self.active_width[7] = self.active_width[7]
                                        - self.disc_width[7];
                                }
                            };
                            r = self.subtype(self.cur_p);
                            s = self.link(self.cur_p);
                            while r > 0 {
                                if self.is_char_node(s) {
                                    f = self.type_(s);
                                    self.set_act_width(
                                        self.act_width()
                                            + self
                                                .font_info[(self.width_base[f as usize]
                                                    + self
                                                        .font_info[(self.char_base[f as usize] + self.subtype(s))
                                                            as usize]
                                                        .qqqq_b0()) as usize]
                                                .int(),
                                    );
                                    if self.pdf_adjust_spacing() > 1
                                        && self.check_expand_pars(f)
                                    {
                                        self.prev_char_p = s;
                                        self.active_width[6] = self.active_width[6]
                                            + self.char_stretch(f, self.subtype(s));
                                        self.active_width[7] = self.active_width[7]
                                            + self.char_shrink(f, self.subtype(s));
                                    }
                                } else {
                                    match self.type_(s) {
                                        LIGATURE_NODE => {
                                            f = self.type_(s + 1);
                                            self.set_act_width(
                                                self.act_width()
                                                    + self
                                                        .font_info[(self.width_base[f as usize]
                                                            + self
                                                                .font_info[(self.char_base[f as usize]
                                                                    + self.subtype(s + 1)) as usize]
                                                                .qqqq_b0()) as usize]
                                                        .int(),
                                            );
                                            if self.pdf_adjust_spacing() > 1
                                                && self.check_expand_pars(f)
                                            {
                                                self.prev_char_p = s;
                                                self.active_width[6] = self.active_width[6]
                                                    + self.char_stretch(f, self.subtype(s + 1));
                                                self.active_width[7] = self.active_width[7]
                                                    + self.char_shrink(f, self.subtype(s + 1));
                                            }
                                        }
                                        HLIST_NODE | VLIST_NODE | RULE_NODE | KERN_NODE => {
                                            self.set_act_width(self.act_width() + self.width(s));
                                            if self.type_(s) == KERN_NODE
                                                && self.pdf_adjust_spacing() > 1
                                                && self.subtype(s) == NORMAL
                                            {
                                                self.active_width[6] = self.active_width[6]
                                                    + self.kern_stretch(s);
                                                self.active_width[7] = self.active_width[7]
                                                    + self.kern_shrink(s);
                                            }
                                        }
                                        _ => {
                                            self.confusion(1341);
                                        }
                                    };
                                };
                                r -= 1;
                                s = self.link(s);
                            }
                            self.prev_p = self.cur_p;
                            self.cur_p = s;
                            break 'l35;
                        }
                        MATH_NODE => {
                            if self.subtype(self.cur_p) < L_CODE {
                                self.auto_breaking = odd(self.subtype(self.cur_p));
                            }
                            if !self.is_char_node(self.link(self.cur_p))
                                && self.auto_breaking
                            {
                                if self.type_(self.link(self.cur_p)) == GLUE_NODE {
                                    self.try_break(0, UNHYPHENATED);
                                }
                            }
                            self.set_act_width(
                                self.act_width() + self.width(self.cur_p),
                            );
                        }
                        PENALTY_NODE => {
                            self.try_break(self.penalty(self.cur_p), UNHYPHENATED);
                        }
                        MARK_NODE | INS_NODE | ADJUST_NODE => {}
                        _ => {
                            self.confusion(1339);
                        }
                    };
                    self.prev_p = self.cur_p;
                    self.cur_p = self.link(self.cur_p);
                };
            }
            if self.cur_p == 0 {
                self.try_break(EJECT_PENALTY, HYPHENATED);
                if self.link(4999992) != 4999992 {
                    r = self.link(4999992);
                    self.fewest_demerits = 1073741823;
                    loop {
                        if self.type_(r) != DELTA_NODE {
                            if self.total_demerits(r) < self.fewest_demerits {
                                self.fewest_demerits = self.total_demerits(r);
                                self.best_bet = r;
                            }
                        }
                        r = self.link(r);
                        if r == 4999992 {
                            break;
                        }
                    };
                    self.best_line = self.llink(self.best_bet);
                    if self.looseness() == 0 {
                        break 'l30;
                    }
                    r = self.link(4999992);
                    self.actual_looseness = 0;
                    loop {
                        if self.type_(r) != DELTA_NODE {
                            self.line_diff = self.llink(r) - self.best_line;
                            if self.line_diff < self.actual_looseness
                                && self.looseness() <= self.line_diff
                                || self.line_diff > self.actual_looseness
                                    && self.looseness() >= self.line_diff
                            {
                                self.best_bet = r;
                                self.actual_looseness = self.line_diff;
                                self.fewest_demerits = self.total_demerits(r);
                            } else if self.line_diff == self.actual_looseness
                                && self.total_demerits(r) < self.fewest_demerits
                            {
                                self.best_bet = r;
                                self.fewest_demerits = self.total_demerits(r);
                            }
                        }
                        r = self.link(r);
                        if r == 4999992 {
                            break;
                        }
                    };
                    self.best_line = self.llink(self.best_bet);
                    if self.actual_looseness == self.looseness() || self.final_pass {
                        break 'l30;
                    }
                }
            }
            q = self.link(4999992);
            while q != 4999992 {
                self.cur_p = self.link(q);
                if self.type_(q) == DELTA_NODE {
                    self.free_node(q, DELTA_NODE_SIZE);
                } else {
                    self.free_node(q, self.active_node_size);
                };
                q = self.cur_p;
            }
            q = self.passive;
            while q != 0 {
                self.cur_p = self.link(q);
                self.free_node(q, PASSIVE_NODE_SIZE);
                q = self.cur_p;
            }
            if !self.second_pass {
                if self.tracing_paragraphs() > 0 {
                    self.print_nl(1337);
                }
                self.threshold = self.tolerance();
                self.second_pass = true;
                self.final_pass = self.emergency_stretch() <= 0;
            } else {
                if self.tracing_paragraphs() > 0 {
                    self.print_nl(1338);
                }
                self.background[1] = self.background[1] + self.emergency_stretch();
                self.final_pass = true;
            };
        };
        if self.tracing_paragraphs() > 0 {
            self.end_diagnostic(true);
            self.normalize_selector();
        }
        if self.do_last_line_fit {
            if self.active_short(self.best_bet) == 0 {
                self.do_last_line_fit = false;
            } else {
                q = self.new_spec(self.llink(self.last_line_fill));
                self.delete_glue_ref(self.llink(self.last_line_fill));
                self.set_width(
                    q,
                    self.width(q) + self.active_short(self.best_bet)
                        - self.active_glue(self.best_bet),
                );
                self.set_stretch(q, 0);
                self.set_llink(self.last_line_fill, q);
            };
        }
        self.post_line_break(d);
        q = self.link(4999992);
        while q != 4999992 {
            self.cur_p = self.link(q);
            if self.type_(q) == DELTA_NODE {
                self.free_node(q, DELTA_NODE_SIZE);
            } else {
                self.free_node(q, self.active_node_size);
            };
            q = self.cur_p;
        }
        q = self.passive;
        while q != 0 {
            self.cur_p = self.link(q);
            self.free_node(q, PASSIVE_NODE_SIZE);
            q = self.cur_p;
        }
        self.pack_begin_line = 0;
    }
}
