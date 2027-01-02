//! Breaking paragraphs into lines.
//!
//! Methods of [`Tex`]:
//!
//! - [`finite_shrink`](crate::Tex::finite_shrink): Recovers from infinite shrinkage.
//! - [`total_pw`](crate::Tex::total_pw): Returns the total width of character protrusion of a line; `cur_break(break_node(q))` and `p` is the leftmost resp. rightmost node in the horizontal list representing the actual line.
//! - [`try_break`](crate::Tex::try_break)
//! - [`line_break`](crate::Tex::line_break): Since `line_break` is a rather lengthy procedure—sort of a small world unto itself—we must build it up little by little, somewhat more cautiously than we have done with the simpler procedures of TeX.
//! - [`post_line_break`](crate::Tex::post_line_break): The total number of lines that will be set by `post_line_break` is `best_line-prev_graf-1`.
//!
//! # Breaking paragraphs into lines
//!
//! Part 38 of the book, §996 to §1044.
//!
//! ## §996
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
//! ## §997
//!
//! The [`line_break`] procedure should be invoked only in horizontal mode; it
//! leaves that mode and places its output into the current vlist of the
//! enclosing vertical mode (or internal vertical mode).
//! There is one explicit parameter:  `d` is true for partial paragraphs
//! preceding display math mode; in this case the amount of additional
//! penalty inserted before the final line is [`display_widow_penalty`]
//! instead of [`widow_penalty`].
//!
//! There are also a number of implicit parameters: The hlist to be broken
//! starts at [`link(head)`], and it is nonempty. The value of [`prev_graf`] in the
//! enclosing semantic level tells where the paragraph should begin in the
//! sequence of line numbers, in case hanging indentation or `\parshape`
//! is in use; [`prev_graf`] is zero unless this paragraph is being continued
//! after a displayed formula.  Other implicit parameters, such as the
//! [`par_shape_ptr`] and various penalties to use for hyphenation, etc., appear
//! in [`eqtb`].
//!
//! After [`line_break`] has acted, it will have updated the current vlist and the
//! value of [`prev_graf`]. Furthermore, the global variable [`just_box`] will
//! point to the final box created by [`line_break`], so that the width of this
//! line can be ascertained when it is necessary to decide whether to use
//! `above_display_skip` or `above_display_short_skip` before a displayed formula.
//!
//! ## §999
//!
//! The first task is to move the list from [`head`] to `temp_head` and go
//! into the enclosing semantic level. We also append the `\parfillskip`
//! glue to the end of the paragraph, removing a space (or other glue node) if
//! it was there, since spaces usually precede blank lines and instances of
//! ‘`$$`’. The `par_fill_skip` is preceded by an infinite penalty, so
//! it will never be considered as a potential breakpoint.
//!
//! This code assumes that a [`glue_node`] and a [`penalty_node`] occupy the
//! same number of [`mem`] words.
//!
//! ## §1000
//!
//! When looking for optimal line breaks, TeX creates a “break node” for
//! each break that is *feasible*, in the sense that there is a way to end
//! a line at the given place without requiring any line to stretch more than
//! a given tolerance. A break node is characterized by three things: the position
//! of the break (which is a pointer to a [`glue_node`], [`math_node`], [`penalty_node`],
//! or [`disc_node`]); the ordinal number of the line that will follow this
//! breakpoint; and the fitness classification of the line that has just
//! ended, i.e., [`tight_fit`], [`decent_fit`], [`loose_fit`], or [`very_loose_fit`].
//!
//! ## §1001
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
//! An “active node” and a “passive node” are created in [`mem`] for each
//! feasible breakpoint that needs to be considered. Active nodes are three
//! words long and passive nodes are two words long. We need active nodes only
//! for breakpoints near the place in the paragraph that is currently being
//! examined, so they are recycled within a comparatively short time after
//! they are created.
//!
//! ## §1002
//!
//! An active node for a given breakpoint contains six fields:
//!
//! - [`link`] points to the next node in the list of active nodes; the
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
//! - [`type`] is either [`hyphenated`] or [`unhyphenated`], depending on
//! whether this breakpoint is a [`disc_node`].
//!
//! - [`total_demerits`] is the minimum possible sum of demerits over all
//! lines leading from the beginning of the paragraph to this breakpoint.
//!
//! The value of [`link(active)`] points to the first active node on a linked list
//! of all currently active nodes. This list is in order by `line_number`,
//! except that nodes with `line_number>easy_line` may be in any order relative
//! to each other.
//!
//! ## §1004
//!
//! The passive node for a given breakpoint contains only four fields:
//!
//! - [`link`] points to the passive node created just before this one,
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
//! There is a global variable called [`passive`] that points to the most
//! recently created passive node. Another global variable, [`printed_node`],
//! is used to help print out the paragraph when detailed information about
//! the line-breaking computation is being displayed.
//!
//! ## §1005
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
//! appears in `mem[q+6].sc`. The [`subtype`] field of a delta node is not used.
//!
//! ## §1006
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
//! ## §1007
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
//! currently positioned at some other breakpoint `p`, the [`active_width`] array
//! contains the value `γ+β(p)-α(a_1)`. If we are scanning through
//! the list of active nodes and considering a tentative line that runs from
//! `a_2` to `p`, say, the [`cur_active_width`] array will contain the value
//! `γ+β(p)-α(a_2)`. Thus, when we move from `a_2` to `a_3`,
//! we want to add `α(a_2)-α(a_3)` to [`cur_active_width`]; and this
//! is just `δ_2`, which appears in the active list between `a_2` and
//! `a_3`. The [`background`] array contains `γ`. The [`break_width`] array
//! will be used to calculate values of new delta nodes when the active
//! list is being updated.
//!
//! ## §1008
//!
//! Glue nodes in a horizontal list that is being paragraphed are not supposed to
//! include “infinite” shrinkability; that is why the algorithm maintains
//! four registers for stretching but only one for shrinking. If the user tries to
//! introduce infinite shrinkability, the shrinkability will be reset to finite
//! and an error message will be issued. A boolean variable [`no_shrink_error_yet`]
//! prevents this error message from appearing more than once per paragraph.
//!
//! ## §1011
//!
//! A pointer variable [`cur_p`] runs through the given horizontal list as we look
//! for breakpoints. This variable is global, since it is used both by [`line_break`]
//! and by its subprocedure [`try_break`].
//!
//! Another global variable called [`threshold`] is used to determine the feasibility
//! of individual lines: Breakpoints are feasible if there is a way to reach
//! them without creating lines whose badness exceeds [`threshold`].  (The
//! badness is compared to [`threshold`] before penalties are added, so that
//! penalty values do not affect the feasibility of breakpoints, except that
//! no break is allowed when the penalty is 10000 or more.) If [`threshold`]
//! is 10000 or more, all legal breaks are considered feasible, since the
//! [`badness`] function specified above never returns a value greater than 10000.
//!
//! Up to three passes might be made through the paragraph in an attempt to find at
//! least one set of feasible breakpoints. On the first pass, we have
//! `threshold=pretolerance` and `second_pass=final_pass=false`.
//! If this pass fails to find a
//! feasible solution, [`threshold`] is set to [`tolerance`], [`second_pass`] is set
//! `true`, and an attempt is made to hyphenate as many words as possible.
//! If that fails too, we add [`emergency_stretch`] to the background
//! stretchability and set `final_pass=true`.
//!
//! ## §1015
//!
//! The following code uses the fact that `type(last_active)<>delta_node`.
//!
//! ## §1016
//!
//! As we consider various ways to end a line at [`cur_p`], in a given line number
//! class, we keep track of the best total demerits known, in an array with
//! one entry for each of the fitness classifications. For example,
//! `minimal_demerits[tight_fit]` contains the fewest total demerits of feasible
//! line breaks ending at [`cur_p`] with a [`tight_fit`] line; `best_place[tight_fit]`
//! points to the passive node for the break before [`cur_p`] that achieves such
//! an optimum; and `best_pl_line[tight_fit]` is the `line_number` field in the
//! active node corresponding to `best_place[tight_fit]`. When no feasible break
//! sequence is known, the [`minimal_demerits`] entries will be equal to
//! `awful_bad`, which is `2^30-1`. Another variable, [`minimum_demerits`],
//! keeps track of the smallest value in the [`minimal_demerits`] array.
//!
//! ## §1018
//!
//! The first part of the following code is part of TeX’s inner loop, so
//! we don’t want to waste any time. The current active node, namely node `r`,
//! contains the line number that will be considered next. At the end of the
//! list we have arranged the data structure so that `r=last_active` and
//! `line_number(last_active)>old_l`.
//!
//! ## §1019
//!
//! It is not necessary to create new active nodes having [`minimal_demerits`]
//! greater than
//! `minimum_demerits+abs(adj_demerits)`, since such active nodes will never
//! be chosen in the final paragraph breaks. This observation allows us to
//! omit a substantial number of feasible breakpoints from further consideration.
//!
//! ## §1020
//!
//! When we insert a new active node for a break at [`cur_p`], suppose this
//! new node is to be placed just before active node `a`; then we essentially
//! want to insert ‘`δ cur_p δ^′`’ before `a`, where
//! `δ=α(a)-α(cur_p)` and `δ^′=α(cur_p)-α(a)`
//! in the notation explained above.  The [`cur_active_width`] array now holds
//! `γ+β(cur_p)-α(a)`; so `δ` can be obtained by
//! subtracting [`cur_active_width`] from the quantity `γ+β(cur_p)- α(cur_p)`. The latter quantity can be regarded as the length of a
//! line “from [`cur_p`] to [`cur_p`]”; we call it the [`break_width`] at [`cur_p`].
//!
//! The [`break_width`] is usually negative, since it consists of the background
//! (which is normally zero) minus the width of nodes following [`cur_p`] that are
//! eliminated after a break. If, for example, node [`cur_p`] is a glue node, the
//! width of this glue is subtracted from the background; and we also look
//! ahead to eliminate all subsequent glue and penalty and kern and math
//! nodes, subtracting their widths as well.
//!
//! Kern nodes do not disappear at a line break unless they are [`explicit`].
//!
//! ## §1022
//!
//! When [`cur_p`] is a discretionary break, the length of a line “from [`cur_p`] to
//! [`cur_p`]” has to be defined properly so that the other calculations work out.
//! Suppose that the pre-break text at [`cur_p`] has length `l_0`, the post-break
//! text has length `l_1`, and the replacement text has length `l`. Suppose
//! also that `q` is the node following the replacement text. Then length of a
//! line from [`cur_p`] to `q` will be computed as `γ+β(q)-α(cur_p)`,
//! where `β(q)=β(cur_p)-l_0+l`. The actual length will be the background
//! plus `l_1`, so the length from [`cur_p`] to [`cur_p`] should be `γ+l_0+l_1-l`.
//! If the post-break text of the discretionary is empty, a break may also
//! discard `q`; in that unusual case we subtract the length of `q` and any
//! other nodes that will be discarded after the discretionary break.
//!
//! The value of `l_0` need not be computed, since [`line_break`] will put
//! it into the global variable [`disc_width`] before calling [`try_break`].
//!
//! ## §1024
//!
//! Replacement texts and discretionary texts are supposed to contain
//! only character nodes, kern nodes, ligature nodes, and box or rule nodes.
//!
//! ## §1026
//!
//! We use the fact that `type(active)<>delta_node`.
//!
//! ## §1027
//!
//! When the following code is performed, we will have just inserted at
//! least one active node before `r`, so `type(prev_r)<>delta_node`.
//!
//! ## §1028
//!
//! When we create an active node, we also create the corresponding
//! passive node.
//!
//! ## §1030
//!
//! The length of lines depends on whether the user has specified
//! `\parshape` or `\hangindent`. If [`par_shape_ptr`] is not null, it
//! points to a `(2n+1)`-word record in [`mem`], where the [`info`] in the first
//! word contains the value of `n`, and the other `2n` words contain the left
//! margins and line lengths for the first `n` lines of the paragraph; the
//! specifications for line `n` apply to all subsequent lines. If
//! `par_shape_ptr=null`, the shape of the paragraph depends on the value of
//! `n=hang_after`; if `n>=0`, hanging indentation takes place on lines `n+1`,
//! `n+2`, …, otherwise it takes place on lines 1, …, `|n|`. When hanging indentation is active, the left margin is
//! [`hang_indent`], if `hang_indent>=0`, else it is 0; the line length is
//! `hsize-|hang_indent|`. The normal setting is
//! `par_shape_ptr=null`, `hang_after=1`, and `hang_indent=0`.
//! Note that if `hang_indent=0`, the value of [`hang_after`] is irrelevant.
//!
//! ## §1031
//!
//! We compute the values of [`easy_line`] and the other local variables relating
//! to line length when the [`line_break`] procedure is initializing itself.
//!
//! ## §1033
//!
//! When we come to the following code, we have just encountered the first
//! active node `r` whose `line_number` field contains `l`. Thus we want to
//! compute the length of the `l`th line of the current paragraph. Furthermore,
//! we want to set `old_l` to the last number in the class of line numbers
//! equivalent to `l`.
//!
//! ## §1034
//!
//! The remaining part of [`try_break`] deals with the calculation of
//! demerits for a break from `r` to [`cur_p`].
//!
//! The first thing to do is calculate the badness, `b`. This value will always
//! be between zero and `inf_bad+1`; the latter value occurs only in the
//! case of lines from `r` to [`cur_p`] that cannot shrink enough to fit the necessary
//! width. In such cases, node `r` will be deactivated.
//! We also deactivate node `r` when a break at [`cur_p`] is forced, since future
//! breaks must go through a forced break.
//!
//! ## §1035
//!
//! When a line must stretch, the available stretchability can be found in the
//! subarray `cur_active_width[2..5]`, in units of points, fil, fill, and filll.
//!
//! The present section is part of TeX’s inner loop, and it is most often performed
//! when the badness is infinite; therefore it is worth while to make a quick
//! test for large width excess and small stretchability, before calling the
//! [`badness`] subroutine.
//!
//! ## §1036
//!
//! Shrinkability is never infinite in a paragraph;
//! we can shrink the line from `r` to [`cur_p`] by at most `cur_active_width[6]`.
//!
//! ## §1037
//!
//! During the final pass, we dare not lose all active nodes, lest we lose
//! touch with the line breaks already found. The code shown here makes sure
//! that such a catastrophe does not happen, by permitting overfull boxes as
//! a last resort. This particular part of TeX was a source of several subtle
//! bugs before the correct program logic was finally discovered; readers
//! who seek to “improve” TeX should therefore think thrice before daring
//! to make any changes here.
//!
//! ## §1038
//!
//! When we get to this part of the code, the line from `r` to [`cur_p`] is
//! feasible, its badness is `b`, and its fitness classification is `fit_class`.
//! We don’t want to make an active node for this break yet, but we will
//! compute the total demerits and record them in the [`minimal_demerits`] array,
//! if such a break is the current champion among all ways to get to [`cur_p`]
//! in a given line-number class and fitness class.
//!
//! ## §1041
//!
//! When the data for a discretionary break is being displayed, we will have
//! printed the `pre_break` and `post_break` lists; we want to skip over the
//! third list, so that the discretionary data will not appear twice.  The
//! following code is performed at the very end of [`try_break`].
//!
//! ## §1043
//!
//! When an active node disappears, we must delete an adjacent delta node if the
//! active node was at the beginning or the end of the active list, or if it
//! was surrounded by delta nodes. We also must preserve the property that
//! [`cur_active_width`] represents the length of material from [`link(prev_r)`]
//! to [`cur_p`].
//!
//! ## §1044
//!
//! The following code uses the fact that `type(last_active)<>delta_node`. If the
//! active list has just become empty, we do not need to update the
//! [`active_width`] array, since it will be initialized when an active
//! node is next inserted.
//!
//! # Breaking paragraphs into lines, continued
//!
//! Part 39 of the book, §1045 to §1074.
//!
//! ## §1045
//!
//! So far we have gotten a little way into the [`line_break`] routine, having
//! covered its important [`try_break`] subroutine. Now let’s consider the
//! rest of the process.
//!
//! The main loop of [`line_break`] traverses the given hlist,
//! starting at [`link(temp_head)`], and calls [`try_break`] at each legal
//! breakpoint. A variable called [`auto_breaking`] is set to true except
//! within math formulas, since glue nodes are not legal breakpoints when
//! they appear in formulas.
//!
//! The current node of interest in the hlist is pointed to by [`cur_p`]. Another
//! variable, [`prev_p`], is usually one step behind [`cur_p`], but the real
//! meaning of [`prev_p`] is this: If `type(cur_p)=glue_node` then [`cur_p`] is a legal
//! breakpoint if and only if [`auto_breaking`] is true and [`prev_p`] does not
//! point to a glue node, penalty node, explicit kern node, or math node.
//!
//! The following declarations provide for a few other local variables that are
//! used in special calculations.
//!
//! ## §1046
//!
//! The ‘`loop`’ in the following code is performed at most
//! thrice per call of [`line_break`], since it is actually a pass over the
//! entire paragraph.
//!
//! ## §1047
//!
//! The active node that represents the starting point does not need a
//! corresponding passive node.
//!
//! ## §1049
//!
//! Here is the main switch in the [`line_break`] routine, where legal breaks
//! are determined. As we move through the hlist, we need to keep the [`active_width`]
//! array up to date, so that the badness of individual lines is readily calculated
//! by [`try_break`]. It is convenient to use the short name [`act_width`] for
//! the component of active width that represents real width as opposed to glue.
//!
//! ## §1050
//!
//! The code that passes over the characters of words in a paragraph is
//! part of TeX’s inner loop, so it has been streamlined for speed. We use
//! the fact that ‘`\parfillskip`’ glue appears at the end of each paragraph;
//! it is therefore unnecessary to check if `link(cur_p)=null` when [`cur_p`] is a
//! character node.
//!
//! ## §1051
//!
//! When node [`cur_p`] is a glue node, we look at [`prev_p`] to see whether or not
//! a breakpoint is legal at [`cur_p`], as explained above.
//!
//! ## §1052
//!
//! The following code knows that discretionary texts contain
//! only character nodes, kern nodes, box nodes, rule nodes, and ligature nodes.
//!
//! ## §1055
//!
//! The forced line break at the paragraph’s end will reduce the list of
//! breakpoints so that all active nodes represent breaks at `cur_p=null`.
//! On the first pass, we insist on finding an active node that has the
//! correct “looseness.” On the final pass, there will be at least one active
//! node, and we will match the desired looseness as well as we can.
//!
//! The global variable [`best_bet`] will be set to the active node for the best
//! way to break the paragraph, and a few other variables are used to
//! help determine what is best.
//!
//! ## §1058
//!
//! The adjustment for a desired looseness is a slightly more complicated
//! version of the loop just considered. Note that if a paragraph is broken
//! into segments by displayed equations, each segment will be subject to the
//! looseness calculation, independently of the other segments.
//!
//! ## §1059
//!
//! Once the best sequence of breakpoints has been found (hurray), we call on the
//! procedure [`post_line_break`] to finish the remainder of the work.
//! (By introducing this subprocedure, we are able to keep [`line_break`]
//! from getting extremely long.)
//!
//! ## §1061
//!
//! The job of reversing links in a list is conveniently regarded as the job
//! of taking items off one stack and putting them on another. In this case we
//! take them off a stack pointed to by `q` and having `prev_break` fields;
//! we put them on a stack pointed to by [`cur_p`] and having `next_break` fields.
//! Node `r` is the passive node being moved from stack to stack.
//!
//! ## §1062
//!
//! Glue and penalty and kern and math nodes are deleted at the beginning of
//! a line, except in the anomalous case that the node to be deleted is actually
//! one of the chosen breakpoints. Otherwise
//! the pruning done here is designed to match
//! the lookahead computation in [`try_break`], where the [`break_width`] values
//! are computed for non-discretionary breakpoints.
//!
//! ## §1063
//!
//! The current line to be justified appears in a horizontal list starting
//! at [`link(temp_head)`] and ending at `cur_break(cur_p)`. If `cur_break(cur_p)` is
//! a glue node, we reset the glue to equal the [`right_skip`] glue; otherwise
//! we append the [`right_skip`] glue at the right. If `cur_break(cur_p)` is a
//! discretionary node, we modify the list so that the discretionary break
//! is compulsory, and we set `disc_break` to `true`. We also append
//! the [`left_skip`] glue at the left of the line, unless it is zero.
//!
//! ## §1064
//!
//! At the end of the following code, `q` will point to the final node on the
//! list about to be justified.
//!
//! ## §1067
//!
//! We move the post-break list from inside node `q` to the main list by
//! reattaching it just before the present node `r`, then resetting `r`.
//!
//! ## §1068
//!
//! We move the pre-break list from inside node `q` to the main list by
//! reattaching it just after the present node `q`, then resetting `q`.
//!
//! ## §1070
//!
//! The following code begins with `q` at the end of the list to be
//! justified. It ends with `q` at the beginning of that list, and with
//! [`link(temp_head)`] pointing to the remainder of the paragraph, if any.
//!
//! ## §1073
//!
//! Now `q` points to the hlist that represents the current line of the
//! paragraph. We need to compute the appropriate line width, pack the
//! line into a box of this size, and shift the box by the appropriate
//! amount of indentation.
//!
//! ## §1074
//!
//! Penalties between the lines of a paragraph come from club and widow lines,
//! from the [`inter_line_penalty`] parameter, and from lines that end at
//! discretionary breaks.  Breaking between lines of a two-line paragraph gets
//! both club-line and widow-line penalties. The local variable `pen` will
//! be set to the sum of all relevant penalties for the current line, except
//! that the final line is never penalized.
//!
//! [`act_width`]: crate::paragraph::LineBreaker::act_width
//! [`active_width`]: field@crate::paragraph::LineBreaker::active_width
//! [`auto_breaking`]: field@crate::paragraph::LineBreaker::auto_breaking
//! [`background`]: field@crate::paragraph::LineBreaker::background
//! [`badness`]: crate::arith::badness
//! [`best_bet`]: field@crate::paragraph::LineBreaker::best_bet
//! [`break_width`]: field@crate::paragraph::LineBreaker::break_width
//! [`cur_active_width`]: field@crate::paragraph::LineBreaker::cur_active_width
//! [`cur_p`]: field@crate::paragraph::LineBreaker::cur_p
//! [`decent_fit`]: crate::paragraph::DECENT_FIT
//! [`disc_node`]: crate::memory::nodes::DISC_NODE
//! [`disc_width`]: field@crate::paragraph::LineBreaker::disc_width
//! [`display_widow_penalty`]: crate::equivalents::Equivalents::display_widow_penalty
//! [`easy_line`]: field@crate::paragraph::LineBreaker::easy_line
//! [`emergency_stretch`]: crate::equivalents::Equivalents::emergency_stretch
//! [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
//! [`explicit`]: crate::memory::nodes::EXPLICIT
//! [`glue_node`]: crate::memory::nodes::GLUE_NODE
//! [`hang_after`]: crate::equivalents::Equivalents::hang_after
//! [`hang_indent`]: crate::equivalents::Equivalents::hang_indent
//! [`head`]: crate::modes::SemanticNest::head
//! [`hyphenated`]: crate::paragraph::HYPHENATED
//! [`info`]: crate::memory::Memory::info
//! [`inter_line_penalty`]: crate::equivalents::Equivalents::inter_line_penalty
//! [`just_box`]: field@crate::paragraph::LineBreaker::just_box
//! [`left_skip`]: crate::equivalents::Equivalents::left_skip
//! [`line_break`]: crate::Tex::line_break
//! [`link`]: crate::memory::Memory::link
//! [`link(active)`]: crate::memory::Memory::link
//! [`link(head)`]: crate::memory::Memory::link
//! [`link(prev_r)`]: crate::memory::Memory::link
//! [`link(temp_head)`]: crate::memory::Memory::link
//! [`loose_fit`]: crate::paragraph::LOOSE_FIT
//! [`math_node`]: crate::memory::nodes::MATH_NODE
//! [`mem`]: field@crate::memory::Memory::mem
//! [`minimal_demerits`]: field@crate::paragraph::LineBreaker::minimal_demerits
//! [`minimum_demerits`]: field@crate::paragraph::LineBreaker::minimum_demerits
//! [`no_shrink_error_yet`]: field@crate::paragraph::LineBreaker::no_shrink_error_yet
//! [`par_shape_ptr`]: crate::equivalents::Equivalents::par_shape_ptr
//! [`passive`]: field@crate::paragraph::LineBreaker::passive
//! [`penalty_node`]: crate::memory::nodes::PENALTY_NODE
//! [`post_line_break`]: crate::Tex::post_line_break
//! [`prev_graf`]: crate::modes::SemanticNest::prev_graf
//! [`prev_p`]: field@crate::paragraph::LineBreaker::prev_p
//! [`printed_node`]: field@crate::paragraph::LineBreaker::printed_node
//! [`right_skip`]: crate::equivalents::Equivalents::right_skip
//! [`second_pass`]: field@crate::paragraph::LineBreaker::second_pass
//! [`subtype`]: crate::memory::Memory::subtype
//! [`threshold`]: field@crate::paragraph::LineBreaker::threshold
//! [`tight_fit`]: crate::paragraph::TIGHT_FIT
//! [`tolerance`]: crate::equivalents::Equivalents::tolerance
//! [`total_demerits`]: crate::memory::Memory::total_demerits
//! [`try_break`]: crate::Tex::try_break
//! [`type`]: crate::memory::Memory::type_
//! [`unhyphenated`]: crate::paragraph::UNHYPHENATED
//! [`very_loose_fit`]: crate::paragraph::VERY_LOOSE_FIT
//! [`widow_penalty`]: crate::equivalents::Equivalents::widow_penalty

use crate::Tex;
use crate::config::{FONT_BASE, MEM_BOT};
use crate::strings::StrNumber;
use crate::arith::{INF_BAD, Scaled, badness};
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::{Memory, Pointer};
use crate::memory::nodes::*;
use crate::equivalents::{LEFT_SKIP_CODE, PAR_FILL_SKIP_CODE, RIGHT_SKIP_CODE};
use crate::fonts::InternalFontNumber;
use crate::build::pack::{EXACTLY, Packing};
use crate::paragraph::patterns::TriePointer;
use crate::extensions::LANGUAGE_NODE;
use crate::etex::ACTIVE_NODE_SIZE_EXTENDED;
use pascal_rt::{boxed, odd};

pub mod hyphenate;
pub mod patterns;

/// Number of words in normal active nodes.
///
/// §1002
pub const ACTIVE_NODE_SIZE_NORMAL: i32 = 3;

/// Fitness classification for all other lines.
///
/// §1000
pub const DECENT_FIT: i32 = 2;

/// [`type`] field in a delta node.
///
/// §1005
///
/// [`type`]: crate::memory::Memory::type_
pub const DELTA_NODE: Type = Type(2);

/// Number of words in a delta node.
///
/// §1005
pub const DELTA_NODE_SIZE: i32 = 9;

/// The [`type`] of an active node that breaks at a [`disc_node`].
///
/// §1002
///
/// [`disc_node`]: crate::memory::nodes::DISC_NODE
/// [`type`]: crate::memory::Memory::type_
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

/// The [`type`] of a normal active break node.
///
/// §1002
///
/// [`type`]: crate::memory::Memory::type_
pub const UNHYPHENATED: i32 = 0;

/// Fitness classification for lines stretching more than their stretchability.
///
/// §1000
pub const VERY_LOOSE_FIT: i32 = 0;

/// Breaking paragraphs into lines.
pub struct LineBreaker {
    /// The [`hlist_node`] for the last line of the new paragraph.
    ///
    /// §997
    ///
    /// [`hlist_node`]: crate::memory::nodes::HLIST_NODE
    pub just_box: Pointer,
    /// Most recent node on passive list.
    ///
    /// §1004
    pub passive: Pointer,
    /// Most recent node that has been printed.
    ///
    /// §1004
    pub printed_node: Pointer,
    /// The number of passive nodes allocated on this pass.
    ///
    /// §1004
    pub pass_number: i32,
    /// Distance from first active node to [`cur_p`].
    ///
    /// §1006
    ///
    /// [`cur_p`]: field@crate::paragraph::LineBreaker::cur_p
    pub active_width: Box<[Scaled]>,
    /// Distance from current active node.
    ///
    /// §1006
    pub cur_active_width: Box<[Scaled]>,
    /// Length of an “empty” line.
    ///
    /// §1006
    pub background: Box<[Scaled]>,
    /// Length being computed after current break.
    ///
    /// §1006
    pub break_width: Box<[Scaled]>,
    /// Make `auto_breaking` accessible out of [`line_break`].
    ///
    /// §1006
    ///
    /// [`line_break`]: crate::Tex::line_break
    pub auto_breaking: bool,
    /// Make `prev_p` accessible out of [`line_break`].
    ///
    /// §1006
    ///
    /// [`line_break`]: crate::Tex::line_break
    pub prev_p: Pointer,
    /// To access the first node of the paragraph.
    ///
    /// §1006
    pub first_p: Pointer,
    /// Pointer to the previous char of an implicit kern.
    ///
    /// §1006
    pub prev_char_p: Pointer,
    /// Pointer to the next char of an implicit kern.
    ///
    /// §1006
    pub next_char_p: Pointer,
    /// Force break at the previous legal breakpoint?
    ///
    /// §1006
    pub try_prev_break: bool,
    /// The previous legal breakpoint.
    ///
    /// §1006
    pub prev_legal: Pointer,
    /// To save [`prev_p`] corresponding to [`prev_legal`].
    ///
    /// §1006
    ///
    /// [`prev_legal`]: field@crate::paragraph::LineBreaker::prev_legal
    /// [`prev_p`]: field@crate::paragraph::LineBreaker::prev_p
    pub prev_prev_legal: Pointer,
    /// To save [`auto_breaking`] corresponding to [`prev_legal`].
    ///
    /// §1006
    ///
    /// [`auto_breaking`]: field@crate::paragraph::LineBreaker::auto_breaking
    /// [`prev_legal`]: field@crate::paragraph::LineBreaker::prev_legal
    pub prev_auto_breaking: bool,
    /// To save [`active_width`] corresponding to [`prev_legal`].
    ///
    /// §1006
    ///
    /// [`active_width`]: field@crate::paragraph::LineBreaker::active_width
    /// [`prev_legal`]: field@crate::paragraph::LineBreaker::prev_legal
    pub prev_active_width: Box<[Scaled]>,
    /// The last [`cur_p`] that has been rejected.
    ///
    /// §1006
    ///
    /// [`cur_p`]: field@crate::paragraph::LineBreaker::cur_p
    pub rejected_cur_p: Pointer,
    /// [`cur_p`] is still before [`rejected_cur_p`]?
    ///
    /// §1006
    ///
    /// [`cur_p`]: field@crate::paragraph::LineBreaker::cur_p
    /// [`rejected_cur_p`]: field@crate::paragraph::LineBreaker::rejected_cur_p
    pub before_rejected_cur_p: bool,
    /// Maximal stretch ratio of expanded fonts.
    ///
    /// §1006
    pub max_stretch_ratio: i32,
    /// Maximal shrink ratio of expanded fonts.
    ///
    /// §1006
    pub max_shrink_ratio: i32,
    /// The current step of expanded fonts.
    ///
    /// §1006
    pub cur_font_step: i32,
    /// Have we complained about infinite shrinkage?
    ///
    /// §1008
    pub no_shrink_error_yet: bool,
    /// The current breakpoint under consideration.
    ///
    /// §1011
    pub cur_p: Pointer,
    /// Is this our second attempt to break this paragraph?
    ///
    /// §1011
    pub second_pass: bool,
    /// Is this our final attempt to break this paragraph?
    ///
    /// §1011
    pub final_pass: bool,
    /// Maximum badness on feasible lines.
    ///
    /// §1011
    pub threshold: i32,
    /// Best total demerits known for current line class and position, given the fitness.
    ///
    /// §1016
    pub minimal_demerits: Box<[i32]>,
    /// Best total demerits known for current line class and position.
    ///
    /// §1016
    pub minimum_demerits: i32,
    /// How to achieve [`minimal_demerits`].
    ///
    /// §1016
    ///
    /// [`minimal_demerits`]: field@crate::paragraph::LineBreaker::minimal_demerits
    pub best_place: Box<[Pointer]>,
    /// Corresponding line number.
    ///
    /// §1016
    pub best_pl_line: Box<[i32]>,
    /// The length of discretionary material preceding a break.
    ///
    /// §1022
    pub disc_width: Box<[Scaled]>,
    /// Line numbers `>easy_line` are equivalent in break nodes.
    ///
    /// §1030
    pub easy_line: i32,
    /// Line numbers `>last_special_line` all have the same width.
    ///
    /// §1030
    pub last_special_line: i32,
    /// The width of all lines `<=last_special_line`, if no `\parshape` has been specified.
    ///
    /// §1030
    pub first_width: Scaled,
    /// The width of all lines `>last_special_line`.
    ///
    /// §1030
    pub second_width: Scaled,
    /// Left margin to go with [`first_width`].
    ///
    /// §1030
    ///
    /// [`first_width`]: field@crate::paragraph::LineBreaker::first_width
    pub first_indent: Scaled,
    /// Left margin to go with [`second_width`].
    ///
    /// §1030
    ///
    /// [`second_width`]: field@crate::paragraph::LineBreaker::second_width
    pub second_indent: Scaled,
    /// Use this passive node and its predecessors.
    ///
    /// §1055
    pub best_bet: Pointer,
    /// The demerits associated with [`best_bet`].
    ///
    /// §1055
    ///
    /// [`best_bet`]: field@crate::paragraph::LineBreaker::best_bet
    pub fewest_demerits: i32,
    /// Line number following the last line of the new paragraph.
    ///
    /// §1055
    pub best_line: i32,
    /// The difference between `line_number(best_bet)` and the optimum [`best_line`].
    ///
    /// §1055
    ///
    /// [`best_line`]: field@crate::paragraph::LineBreaker::best_line
    pub actual_looseness: i32,
    /// The difference between the current line number and the optimum [`best_line`].
    ///
    /// §1055
    ///
    /// [`best_line`]: field@crate::paragraph::LineBreaker::best_line
    pub line_diff: i32,
}

impl Default for LineBreaker {
    fn default() -> Self {
        LineBreaker {
            just_box: Pointer(0),
            passive: Pointer(0),
            printed_node: Pointer(0),
            pass_number: 0,
            active_width: boxed(8),
            cur_active_width: boxed(8),
            background: boxed(8),
            break_width: boxed(8),
            auto_breaking: false,
            prev_p: Pointer(0),
            first_p: Pointer(0),
            prev_char_p: Pointer(0),
            next_char_p: Pointer(0),
            try_prev_break: false,
            prev_legal: Pointer(0),
            prev_prev_legal: Pointer(0),
            prev_auto_breaking: false,
            prev_active_width: boxed(8),
            rejected_cur_p: Pointer(0),
            before_rejected_cur_p: false,
            max_stretch_ratio: 0,
            max_shrink_ratio: 0,
            cur_font_step: 0,
            no_shrink_error_yet: false,
            cur_p: Pointer(0),
            second_pass: false,
            final_pass: false,
            threshold: 0,
            minimal_demerits: boxed(4),
            minimum_demerits: 0,
            best_place: boxed(4),
            best_pl_line: boxed(4),
            disc_width: boxed(8),
            easy_line: 0,
            last_special_line: 0,
            first_width: Scaled(0),
            second_width: Scaled(0),
            first_indent: Scaled(0),
            second_indent: Scaled(0),
            best_bet: Pointer(0),
            fewest_demerits: 0,
            best_line: 0,
            actual_looseness: 0,
            line_diff: 0,
        }
    }
}

impl LineBreaker {
    /// §1006
    pub fn total_font_stretch(&self) -> Scaled {
        self.cur_active_width[6]
    }

    /// §1006
    pub fn total_font_shrink(&self) -> Scaled {
        self.cur_active_width[7]
    }

    /// Length from first active node to current node.
    ///
    /// §1049
    pub fn act_width(&self) -> Scaled {
        self.active_width[0]
    }

    /// Length from first active node to current node.
    ///
    /// §1049
    pub fn set_act_width(&mut self, v: Scaled) {
        self.active_width[0] = v;
    }
}

impl Memory {
    /// The quantity that TeX minimizes.
    ///
    /// §1002
    pub fn total_demerits(&self, p: Pointer) -> i32 {
        self.mem[(p + 2).index()].int()
    }

    /// The quantity that TeX minimizes.
    ///
    /// §1002
    pub fn set_total_demerits(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 2).index()].set_int(v);
    }

    /// §1012
    pub fn cp_skipable(&self, p: Pointer) -> bool {
        !self.is_char_node(p)
            && (self.type_(p) == INS_NODE || self.type_(p) == MARK_NODE
                || self.type_(p) == ADJUST_NODE || self.type_(p) == PENALTY_NODE
                || self.type_(p) == WHATSIT_NODE && self.subtype(p) != 14
                    && self.subtype(p) != 12
                || self.type_(p) == DISC_NODE && self.llink(p) == 0 && self.rlink(p) == 0
                    && self.subtype(p) == 0
                || self.type_(p) == MATH_NODE && self.width(p) == 0
                || self.type_(p) == KERN_NODE
                    && (self.width(p) == 0 || self.subtype(p) == NORMAL
                        || self.subtype(p) == AUTO_KERN)
                || self.type_(p) == GLUE_NODE && self.llink(p) == MEM_BOT
                || self.type_(p) == HLIST_NODE && self.width(p) == 0
                    && self.height(p) == 0 && self.depth(p) == 0
                    && self.list_ptr(p) == 0)
    }
}

impl Packing {
    /// The heart of the line-breaking procedure is ‘[`try_break`]’, a subroutine
    /// that tests if the current breakpoint [`cur_p`] is feasible, by running
    /// through the active list to see what lines of text can be made from active
    /// nodes to [`cur_p`].  If feasible breaks are possible, new break nodes are
    /// created.  If [`cur_p`] is too far from an active node, that node is
    /// deactivated.
    ///
    /// The parameter `pi` to [`try_break`] is the penalty associated
    /// with a break at [`cur_p`]; we have `pi=eject_penalty` if the break is forced,
    /// and `pi=inf_penalty` if the break is illegal.
    ///
    /// The other parameter, `break_type`, is set to [`hyphenated`] or [`unhyphenated`],
    /// depending on whether or not the current break is at a [`disc_node`]. The
    /// end of a paragraph is also regarded as ‘[`hyphenated`]’; this case is
    /// distinguishable by the condition `cur_p=null`.
    ///
    /// §1012
    ///
    /// [`cur_p`]: field@crate::paragraph::LineBreaker::cur_p
    /// [`disc_node`]: crate::memory::nodes::DISC_NODE
    /// [`hyphenated`]: crate::paragraph::HYPHENATED
    /// [`try_break`]: crate::Tex::try_break
    /// [`unhyphenated`]: crate::paragraph::UNHYPHENATED
    pub fn push_node(&mut self, mut p: Pointer) -> Result<(), Exit> {
        if self.hlist_stack_level > MAX_HLIST_STACK {
            return Err(Exit::PdfError(StrNumber(1322), StrNumber(1323)));
        }
        self.hlist_stack[self.hlist_stack_level as usize] = p;
        self.hlist_stack_level += 1;
        Ok(())
    }

    /// §1012
    pub fn pop_node(&mut self) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        self.hlist_stack_level -= 1;
        if self.hlist_stack_level < 0 {
            return Err(Exit::PdfError(StrNumber(1324), StrNumber(1325)));
        }
        ret = self.hlist_stack[self.hlist_stack_level as usize];
        Ok(ret)
    }

    /// Searches left to right from list head `l`, returns 1st non-skipable item.
    ///
    /// §1012
    pub fn find_protchar_left(
        &mut self,
        mut l: Pointer,
        mut d: bool,
        memory: &mut Memory,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut t: Pointer = Pointer(0);
        let mut run: bool = false;
        if memory.link(l) != 0 && memory.type_(l) == HLIST_NODE && memory.width(l) == 0
            && memory.height(l) == 0 && memory.depth(l) == 0 && memory.list_ptr(l) == 0
        {
            l = memory.link(l);
        } else if d {
            while memory.link(l) != 0
                && !(memory.is_char_node(l) || memory.non_discardable(l))
            {
                l = memory.link(l);
            }
        }
        self.hlist_stack_level = 0;
        run = true;
        loop {
            t = l;
            while run && memory.type_(l) == HLIST_NODE && memory.list_ptr(l) != 0 {
                self.push_node(l)?;
                l = memory.list_ptr(l);
            }
            while run && memory.cp_skipable(l) {
                while memory.link(l) == 0 && self.hlist_stack_level > 0 {
                    l = self.pop_node()?;
                }
                if memory.link(l) != 0 {
                    l = memory.link(l);
                } else if self.hlist_stack_level == 0 {
                    run = false;
                }
            }
            if t == l {
                break;
            }
        };
        ret = l;
        Ok(ret)
    }

    /// Searches right to left from list tail `r` to head `l`, returns 1st non-skipable item.
    ///
    /// §1012
    pub fn find_protchar_right(
        &mut self,
        mut l: Pointer,
        mut r: Pointer,
        memory: &mut Memory,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut t: Pointer = Pointer(0);
        let mut run: bool = false;
        ret = Pointer(0);
        if r == 0 {
            return Ok(ret);
        }
        self.hlist_stack_level = 0;
        run = true;
        loop {
            t = r;
            while run && memory.type_(r) == HLIST_NODE && memory.list_ptr(r) != 0 {
                self.push_node(l)?;
                self.push_node(r)?;
                l = memory.list_ptr(r);
                r = l;
                while memory.link(r) != 0 {
                    r = memory.link(r);
                }
            }
            while run && memory.cp_skipable(r) {
                while r == l && self.hlist_stack_level > 0 {
                    r = self.pop_node()?;
                    l = self.pop_node()?;
                }
                if r != l && r != 0 {
                    r = memory.prev_rightmost(l, r);
                } else if r == l && self.hlist_stack_level == 0 {
                    run = false;
                }
            }
            if t == r {
                break;
            }
        };
        ret = r;
        Ok(ret)
    }
}

/// # Breaking paragraphs into lines
///
/// See [`paragraph`](crate::paragraph).
impl Tex {
    /// Recovers from infinite shrinkage.
    ///
    /// §1009
    pub fn finite_shrink(&mut self, mut p: Pointer) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        if self.line_breaker.no_shrink_error_yet {
            self.line_breaker.no_shrink_error_yet = false;
            if self.equivalents.tracing_paragraphs() > 0 {
                self.equivalents
                    .end_diagnostic(true, &mut self.printer, &mut self.strings);
            }
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(1316, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 5;
            self.errors.help_line[4] = StrNumber(1317);
            self.errors.help_line[3] = StrNumber(1318);
            self.errors.help_line[2] = StrNumber(1319);
            self.errors.help_line[1] = StrNumber(1320);
            self.errors.help_line[0] = StrNumber(1321);
            self.error()?;
            if self.equivalents.tracing_paragraphs() > 0 {
                self.equivalents.begin_diagnostic(&mut self.errors, &mut self.printer);
            }
        }
        q = self.new_spec(p)?;
        self.memory.set_subtype(q, NORMAL);
        self.memory.delete_glue_ref(p);
        ret = q;
        Ok(ret)
    }

    /// Returns the total width of character protrusion of a line; `cur_break(break_node(q))` and `p` is the leftmost resp. rightmost node in the horizontal list representing the actual line.
    ///
    /// §1012
    pub fn total_pw(&mut self, mut q: Pointer, mut p: Pointer) -> Result<Scaled, Exit> {
        let mut ret: Scaled = Scaled(0);
        let mut l: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut n: i32 = 0;
        'l30: {
            if self.memory.rlink(q) == 0 {
                l = self.line_breaker.first_p;
            } else {
                l = self.memory.rlink(self.memory.rlink(q));
            };
            r = self.memory.prev_rightmost(self.line_breaker.prev_p, p);
            if p != 0 && self.memory.type_(p) == DISC_NODE && self.memory.llink(p) != 0 {
                r = self.memory.llink(p);
                while self.memory.link(r) != 0 {
                    r = self.memory.link(r);
                }
            } else {
                r = self.packing.find_protchar_right(l, r, &mut self.memory)?;
            };
            if l != 0 && self.memory.type_(l) == DISC_NODE {
                if self.memory.rlink(l) != 0 {
                    l = self.memory.rlink(l);
                    break 'l30;
                } else {
                    n = self.memory.subtype(l);
                    l = self.memory.link(l);
                    while n > 0 {
                        if self.memory.link(l) != 0 {
                            l = self.memory.link(l);
                        }
                        n -= 1;
                    }
                };
            }
            l = self.packing.find_protchar_left(l, true, &mut self.memory)?;
        };
        ret = self.char_pw(l, 0) + self.char_pw(r, 1);
        Ok(ret)
    }

    /// §1012
    pub fn try_break(&mut self, mut pi: i32, mut break_type: i32) -> Result<(), Exit> {
        let mut r: Pointer = Pointer(0);
        let mut margin_kern_stretch: Scaled = Scaled(0);
        let mut margin_kern_shrink: Scaled = Scaled(0);
        let mut lp: Pointer = Pointer(0);
        let mut rp: Pointer = Pointer(0);
        let mut cp: Pointer = Pointer(0);
        let mut prev_r: Pointer = Pointer(0);
        let mut old_l: i32 = 0;
        let mut no_break_yet: bool = false;
        let mut prev_prev_r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut v: Pointer = Pointer(0);
        let mut t: i32 = 0;
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut l: i32 = 0;
        let mut node_r_stays_active: bool = false;
        let mut line_width: Scaled = Scaled(0);
        let mut fit_class: i32 = 0;
        let mut b: i32 = 0;
        let mut d: i32 = 0;
        let mut artificial_demerits: bool = false;
        let mut save_link: Pointer = Pointer(0);
        let mut shortfall: Scaled = Scaled(0);
        let mut g: Scaled = Scaled(0);
        'l10: {
            if (pi).abs() >= INF_PENALTY {
                if pi > 0 {
                    break 'l10;
                } else {
                    pi = EJECT_PENALTY;
                };
            }
            no_break_yet = true;
            prev_r = Pointer(4999992);
            old_l = 0;
            self.line_breaker.cur_active_width[0] = self.line_breaker.active_width[0];
            self.line_breaker.cur_active_width[1] = self.line_breaker.active_width[1];
            self.line_breaker.cur_active_width[2] = self.line_breaker.active_width[2];
            self.line_breaker.cur_active_width[3] = self.line_breaker.active_width[3];
            self.line_breaker.cur_active_width[4] = self.line_breaker.active_width[4];
            self.line_breaker.cur_active_width[5] = self.line_breaker.active_width[5];
            if self.equivalents.pdf_adjust_spacing() > 1 {
                self.line_breaker.cur_active_width[6] = self
                    .line_breaker
                    .active_width[6];
                self.line_breaker.cur_active_width[7] = self
                    .line_breaker
                    .active_width[7];
            }
            loop {
                'l60: {
                    'l22_loop: loop {
                        'l40: {
                            r = self.memory.link(prev_r);
                            if self.memory.type_(r) == DELTA_NODE {
                                self.line_breaker.cur_active_width[0] = self
                                    .line_breaker
                                    .cur_active_width[0]
                                    + Scaled(self.memory.mem[(r + 1).index()].int());
                                self.line_breaker.cur_active_width[1] = self
                                    .line_breaker
                                    .cur_active_width[1]
                                    + Scaled(self.memory.mem[(r + 2).index()].int());
                                self.line_breaker.cur_active_width[2] = self
                                    .line_breaker
                                    .cur_active_width[2]
                                    + Scaled(self.memory.mem[(r + 3).index()].int());
                                self.line_breaker.cur_active_width[3] = self
                                    .line_breaker
                                    .cur_active_width[3]
                                    + Scaled(self.memory.mem[(r + 4).index()].int());
                                self.line_breaker.cur_active_width[4] = self
                                    .line_breaker
                                    .cur_active_width[4]
                                    + Scaled(self.memory.mem[(r + 5).index()].int());
                                self.line_breaker.cur_active_width[5] = self
                                    .line_breaker
                                    .cur_active_width[5]
                                    + Scaled(self.memory.mem[(r + 6).index()].int());
                                if self.equivalents.pdf_adjust_spacing() > 1 {
                                    self.line_breaker.cur_active_width[6] = self
                                        .line_breaker
                                        .cur_active_width[6]
                                        + Scaled(self.memory.mem[(r + 7).index()].int());
                                    self.line_breaker.cur_active_width[7] = self
                                        .line_breaker
                                        .cur_active_width[7]
                                        + Scaled(self.memory.mem[(r + 8).index()].int());
                                }
                                prev_prev_r = prev_r;
                                prev_r = r;
                                continue 'l22_loop;
                            }
                            l = self.memory.llink(r).0;
                            if l > old_l {
                                if self.line_breaker.minimum_demerits < 1073741823
                                    && (old_l != self.line_breaker.easy_line || r == 4999992)
                                {
                                    if no_break_yet {
                                        no_break_yet = false;
                                        self.line_breaker.break_width[0] = self
                                            .line_breaker
                                            .background[0];
                                        self.line_breaker.break_width[1] = self
                                            .line_breaker
                                            .background[1];
                                        self.line_breaker.break_width[2] = self
                                            .line_breaker
                                            .background[2];
                                        self.line_breaker.break_width[3] = self
                                            .line_breaker
                                            .background[3];
                                        self.line_breaker.break_width[4] = self
                                            .line_breaker
                                            .background[4];
                                        self.line_breaker.break_width[5] = self
                                            .line_breaker
                                            .background[5];
                                        if self.equivalents.pdf_adjust_spacing() > 1 {
                                            self.line_breaker.break_width[6] = self
                                                .line_breaker
                                                .background[6];
                                            self.line_breaker.break_width[7] = self
                                                .line_breaker
                                                .background[7];
                                        }
                                        s = self.line_breaker.cur_p;
                                        if break_type > UNHYPHENATED {
                                            if self.line_breaker.cur_p != 0 {
                                                t = self.memory.subtype(self.line_breaker.cur_p);
                                                v = self.line_breaker.cur_p;
                                                s = self.memory.rlink(self.line_breaker.cur_p);
                                                while t > 0 {
                                                    t -= 1;
                                                    v = self.memory.link(v);
                                                    if self.memory.is_char_node(v) {
                                                        f = InternalFontNumber(self.memory.type_(v).0);
                                                        self.line_breaker.break_width[0] = self
                                                            .line_breaker
                                                            .break_width[0]
                                                            - Scaled(
                                                                self
                                                                    .fonts
                                                                    .font_info[(self.fonts.width_base[f.index()]
                                                                        + self
                                                                            .fonts
                                                                            .font_info[(self.fonts.char_base[f.index()]
                                                                                + self.memory.subtype(v)) as usize]
                                                                            .qqqq_b0()) as usize]
                                                                    .int(),
                                                            );
                                                        if self.equivalents.pdf_adjust_spacing() > 1
                                                            && self
                                                                .pdf_fonts
                                                                .check_expand_pars(f, &mut self.line_breaker)?
                                                        {
                                                            self.line_breaker.prev_char_p = v;
                                                            self.line_breaker.break_width[6] = self
                                                                .line_breaker
                                                                .break_width[6]
                                                                - self.char_stretch(f, self.memory.subtype(v));
                                                            self.line_breaker.break_width[7] = self
                                                                .line_breaker
                                                                .break_width[7]
                                                                - self.char_shrink(f, self.memory.subtype(v));
                                                        }
                                                    } else {
                                                        match self.memory.type_(v) {
                                                            LIGATURE_NODE => {
                                                                f = InternalFontNumber(self.memory.type_(v + 1).0);
                                                                self.line_breaker.break_width[0] = self
                                                                    .line_breaker
                                                                    .break_width[0]
                                                                    - Scaled(
                                                                        self
                                                                            .fonts
                                                                            .font_info[(self.fonts.width_base[f.index()]
                                                                                + self
                                                                                    .fonts
                                                                                    .font_info[(self.fonts.char_base[f.index()]
                                                                                        + self.memory.subtype(v + 1)) as usize]
                                                                                    .qqqq_b0()) as usize]
                                                                            .int(),
                                                                    );
                                                                if self.equivalents.pdf_adjust_spacing() > 1
                                                                    && self
                                                                        .pdf_fonts
                                                                        .check_expand_pars(f, &mut self.line_breaker)?
                                                                {
                                                                    self.line_breaker.prev_char_p = v;
                                                                    self.line_breaker.break_width[6] = self
                                                                        .line_breaker
                                                                        .break_width[6]
                                                                        - self.char_stretch(f, self.memory.subtype(v + 1));
                                                                    self.line_breaker.break_width[7] = self
                                                                        .line_breaker
                                                                        .break_width[7]
                                                                        - self.char_shrink(f, self.memory.subtype(v + 1));
                                                                }
                                                            }
                                                            HLIST_NODE | VLIST_NODE | RULE_NODE | KERN_NODE => {
                                                                self.line_breaker.break_width[0] = self
                                                                    .line_breaker
                                                                    .break_width[0] - self.memory.width(v);
                                                                if self.memory.type_(v) == KERN_NODE
                                                                    && self.equivalents.pdf_adjust_spacing() > 1
                                                                    && self.memory.subtype(v) == NORMAL
                                                                {
                                                                    self.line_breaker.break_width[6] = self
                                                                        .line_breaker
                                                                        .break_width[6] - self.kern_stretch(v);
                                                                    self.line_breaker.break_width[7] = self
                                                                        .line_breaker
                                                                        .break_width[7] - self.kern_shrink(v);
                                                                }
                                                            }
                                                            _ => {
                                                                return Err(Exit::Confusion(StrNumber(1326)));
                                                            }
                                                        };
                                                    };
                                                }
                                                while s != 0 {
                                                    if self.memory.is_char_node(s) {
                                                        f = InternalFontNumber(self.memory.type_(s).0);
                                                        self.line_breaker.break_width[0] = self
                                                            .line_breaker
                                                            .break_width[0]
                                                            + Scaled(
                                                                self
                                                                    .fonts
                                                                    .font_info[(self.fonts.width_base[f.index()]
                                                                        + self
                                                                            .fonts
                                                                            .font_info[(self.fonts.char_base[f.index()]
                                                                                + self.memory.subtype(s)) as usize]
                                                                            .qqqq_b0()) as usize]
                                                                    .int(),
                                                            );
                                                        if self.equivalents.pdf_adjust_spacing() > 1
                                                            && self
                                                                .pdf_fonts
                                                                .check_expand_pars(f, &mut self.line_breaker)?
                                                        {
                                                            self.line_breaker.prev_char_p = s;
                                                            self.line_breaker.break_width[6] = self
                                                                .line_breaker
                                                                .break_width[6]
                                                                + self.char_stretch(f, self.memory.subtype(s));
                                                            self.line_breaker.break_width[7] = self
                                                                .line_breaker
                                                                .break_width[7]
                                                                + self.char_shrink(f, self.memory.subtype(s));
                                                        }
                                                    } else {
                                                        match self.memory.type_(s) {
                                                            LIGATURE_NODE => {
                                                                f = InternalFontNumber(self.memory.type_(s + 1).0);
                                                                self.line_breaker.break_width[0] = self
                                                                    .line_breaker
                                                                    .break_width[0]
                                                                    + Scaled(
                                                                        self
                                                                            .fonts
                                                                            .font_info[(self.fonts.width_base[f.index()]
                                                                                + self
                                                                                    .fonts
                                                                                    .font_info[(self.fonts.char_base[f.index()]
                                                                                        + self.memory.subtype(s + 1)) as usize]
                                                                                    .qqqq_b0()) as usize]
                                                                            .int(),
                                                                    );
                                                                if self.equivalents.pdf_adjust_spacing() > 1
                                                                    && self
                                                                        .pdf_fonts
                                                                        .check_expand_pars(f, &mut self.line_breaker)?
                                                                {
                                                                    self.line_breaker.prev_char_p = s;
                                                                    self.line_breaker.break_width[6] = self
                                                                        .line_breaker
                                                                        .break_width[6]
                                                                        + self.char_stretch(f, self.memory.subtype(s + 1));
                                                                    self.line_breaker.break_width[7] = self
                                                                        .line_breaker
                                                                        .break_width[7]
                                                                        + self.char_shrink(f, self.memory.subtype(s + 1));
                                                                }
                                                            }
                                                            HLIST_NODE | VLIST_NODE | RULE_NODE | KERN_NODE => {
                                                                self.line_breaker.break_width[0] = self
                                                                    .line_breaker
                                                                    .break_width[0] + self.memory.width(s);
                                                                if self.memory.type_(s) == KERN_NODE
                                                                    && self.equivalents.pdf_adjust_spacing() > 1
                                                                    && self.memory.subtype(s) == NORMAL
                                                                {
                                                                    self.line_breaker.break_width[6] = self
                                                                        .line_breaker
                                                                        .break_width[6] + self.kern_stretch(s);
                                                                    self.line_breaker.break_width[7] = self
                                                                        .line_breaker
                                                                        .break_width[7] + self.kern_shrink(s);
                                                                }
                                                            }
                                                            _ => {
                                                                return Err(Exit::Confusion(StrNumber(1327)));
                                                            }
                                                        };
                                                    };
                                                    s = self.memory.link(s);
                                                }
                                                self.line_breaker.break_width[0] = self
                                                    .line_breaker
                                                    .break_width[0] + self.line_breaker.disc_width[0];
                                                if self.equivalents.pdf_adjust_spacing() > 1 {
                                                    self.line_breaker.break_width[6] = self
                                                        .line_breaker
                                                        .break_width[6] + self.line_breaker.disc_width[6];
                                                    self.line_breaker.break_width[7] = self
                                                        .line_breaker
                                                        .break_width[7] + self.line_breaker.disc_width[7];
                                                }
                                                if self.memory.rlink(self.line_breaker.cur_p) == 0 {
                                                    s = self.memory.link(v);
                                                }
                                            }
                                        }
                                        'l30: while s != 0 {
                                            if self.memory.is_char_node(s) {
                                                break 'l30;
                                            }
                                            match self.memory.type_(s) {
                                                GLUE_NODE => {
                                                    v = self.memory.llink(s);
                                                    self.line_breaker.break_width[0] = self
                                                        .line_breaker
                                                        .break_width[0] - self.memory.width(v);
                                                    self
                                                        .line_breaker
                                                        .break_width[(2 + self.memory.type_(v).0 - 1) as usize] = self
                                                        .line_breaker
                                                        .break_width[(2 + self.memory.type_(v).0 - 1) as usize]
                                                        - self.memory.stretch(v);
                                                    self.line_breaker.break_width[5] = self
                                                        .line_breaker
                                                        .break_width[5] - self.memory.shrink(v);
                                                }
                                                PENALTY_NODE => {}
                                                MATH_NODE => {
                                                    self.line_breaker.break_width[0] = self
                                                        .line_breaker
                                                        .break_width[0] - self.memory.width(s);
                                                }
                                                KERN_NODE => {
                                                    if self.memory.subtype(s) != EXPLICIT {
                                                        break 'l30;
                                                    } else {
                                                        self.line_breaker.break_width[0] = self
                                                            .line_breaker
                                                            .break_width[0] - self.memory.width(s);
                                                    };
                                                }
                                                _ => {
                                                    break 'l30;
                                                }
                                            };
                                            s = self.memory.link(s);
                                        }
                                    }
                                    if self.memory.type_(prev_r) == DELTA_NODE {
                                        self.memory
                                            .mem[(prev_r + 1).index()]
                                            .set_int(
                                                (Scaled(self.memory.mem[(prev_r + 1).index()].int())
                                                    - self.line_breaker.cur_active_width[0]
                                                    + self.line_breaker.break_width[0])
                                                    .0,
                                            );
                                        self.memory
                                            .mem[(prev_r + 2).index()]
                                            .set_int(
                                                (Scaled(self.memory.mem[(prev_r + 2).index()].int())
                                                    - self.line_breaker.cur_active_width[1]
                                                    + self.line_breaker.break_width[1])
                                                    .0,
                                            );
                                        self.memory
                                            .mem[(prev_r + 3).index()]
                                            .set_int(
                                                (Scaled(self.memory.mem[(prev_r + 3).index()].int())
                                                    - self.line_breaker.cur_active_width[2]
                                                    + self.line_breaker.break_width[2])
                                                    .0,
                                            );
                                        self.memory
                                            .mem[(prev_r + 4).index()]
                                            .set_int(
                                                (Scaled(self.memory.mem[(prev_r + 4).index()].int())
                                                    - self.line_breaker.cur_active_width[3]
                                                    + self.line_breaker.break_width[3])
                                                    .0,
                                            );
                                        self.memory
                                            .mem[(prev_r + 5).index()]
                                            .set_int(
                                                (Scaled(self.memory.mem[(prev_r + 5).index()].int())
                                                    - self.line_breaker.cur_active_width[4]
                                                    + self.line_breaker.break_width[4])
                                                    .0,
                                            );
                                        self.memory
                                            .mem[(prev_r + 6).index()]
                                            .set_int(
                                                (Scaled(self.memory.mem[(prev_r + 6).index()].int())
                                                    - self.line_breaker.cur_active_width[5]
                                                    + self.line_breaker.break_width[5])
                                                    .0,
                                            );
                                        if self.equivalents.pdf_adjust_spacing() > 1 {
                                            self.memory
                                                .mem[(prev_r + 7).index()]
                                                .set_int(
                                                    (Scaled(self.memory.mem[(prev_r + 7).index()].int())
                                                        - self.line_breaker.cur_active_width[6]
                                                        + self.line_breaker.break_width[6])
                                                        .0,
                                                );
                                            self.memory
                                                .mem[(prev_r + 8).index()]
                                                .set_int(
                                                    (Scaled(self.memory.mem[(prev_r + 8).index()].int())
                                                        - self.line_breaker.cur_active_width[7]
                                                        + self.line_breaker.break_width[7])
                                                        .0,
                                                );
                                        }
                                    } else if prev_r == 4999992 {
                                        self.line_breaker.active_width[0] = self
                                            .line_breaker
                                            .break_width[0];
                                        self.line_breaker.active_width[1] = self
                                            .line_breaker
                                            .break_width[1];
                                        self.line_breaker.active_width[2] = self
                                            .line_breaker
                                            .break_width[2];
                                        self.line_breaker.active_width[3] = self
                                            .line_breaker
                                            .break_width[3];
                                        self.line_breaker.active_width[4] = self
                                            .line_breaker
                                            .break_width[4];
                                        self.line_breaker.active_width[5] = self
                                            .line_breaker
                                            .break_width[5];
                                        if self.equivalents.pdf_adjust_spacing() > 1 {
                                            self.line_breaker.active_width[6] = self
                                                .line_breaker
                                                .break_width[6];
                                            self.line_breaker.active_width[7] = self
                                                .line_breaker
                                                .break_width[7];
                                        }
                                    } else {
                                        q = self.get_node(DELTA_NODE_SIZE)?;
                                        self.memory.set_link(q, r);
                                        self.memory.set_type(q, DELTA_NODE);
                                        self.memory.set_subtype(q, 0);
                                        self.memory
                                            .mem[(q + 1).index()]
                                            .set_int(
                                                (self.line_breaker.break_width[0]
                                                    - self.line_breaker.cur_active_width[0])
                                                    .0,
                                            );
                                        self.memory
                                            .mem[(q + 2).index()]
                                            .set_int(
                                                (self.line_breaker.break_width[1]
                                                    - self.line_breaker.cur_active_width[1])
                                                    .0,
                                            );
                                        self.memory
                                            .mem[(q + 3).index()]
                                            .set_int(
                                                (self.line_breaker.break_width[2]
                                                    - self.line_breaker.cur_active_width[2])
                                                    .0,
                                            );
                                        self.memory
                                            .mem[(q + 4).index()]
                                            .set_int(
                                                (self.line_breaker.break_width[3]
                                                    - self.line_breaker.cur_active_width[3])
                                                    .0,
                                            );
                                        self.memory
                                            .mem[(q + 5).index()]
                                            .set_int(
                                                (self.line_breaker.break_width[4]
                                                    - self.line_breaker.cur_active_width[4])
                                                    .0,
                                            );
                                        self.memory
                                            .mem[(q + 6).index()]
                                            .set_int(
                                                (self.line_breaker.break_width[5]
                                                    - self.line_breaker.cur_active_width[5])
                                                    .0,
                                            );
                                        if self.equivalents.pdf_adjust_spacing() > 1 {
                                            self.memory
                                                .mem[(q + 7).index()]
                                                .set_int(
                                                    (self.line_breaker.break_width[6]
                                                        - self.line_breaker.cur_active_width[6])
                                                        .0,
                                                );
                                            self.memory
                                                .mem[(q + 8).index()]
                                                .set_int(
                                                    (self.line_breaker.break_width[7]
                                                        - self.line_breaker.cur_active_width[7])
                                                        .0,
                                                );
                                        }
                                        self.memory.set_link(prev_r, q);
                                        prev_prev_r = prev_r;
                                        prev_r = q;
                                    };
                                    if (self.equivalents.adj_demerits()).abs()
                                        >= 1073741823 - self.line_breaker.minimum_demerits
                                    {
                                        self.line_breaker.minimum_demerits = 1073741822;
                                    } else {
                                        self.line_breaker.minimum_demerits
                                            += (self.equivalents.adj_demerits()).abs();
                                    };
                                    for i0 in VERY_LOOSE_FIT..=TIGHT_FIT {
                                        fit_class = i0;
                                        if self.line_breaker.minimal_demerits[fit_class as usize]
                                            <= self.line_breaker.minimum_demerits
                                        {
                                            q = self.get_node(PASSIVE_NODE_SIZE)?;
                                            self.memory.set_link(q, self.line_breaker.passive);
                                            self.line_breaker.passive = q;
                                            self.memory.set_rlink(q, self.line_breaker.cur_p);
                                            self.line_breaker.pass_number += 1;
                                            self.memory.set_info(q, self.line_breaker.pass_number);
                                            self.memory
                                                .set_llink(
                                                    q,
                                                    self.line_breaker.best_place[fit_class as usize],
                                                );
                                            q = self.get_node(self.etex.active_node_size)?;
                                            self.memory.set_rlink(q, self.line_breaker.passive);
                                            self.memory
                                                .set_llink(
                                                    q,
                                                    Pointer(
                                                        self.line_breaker.best_pl_line[fit_class as usize] + 1,
                                                    ),
                                                );
                                            self.memory.set_subtype(q, fit_class);
                                            self.memory.set_type(q, Type(break_type));
                                            self.memory
                                                .set_total_demerits(
                                                    q,
                                                    self.line_breaker.minimal_demerits[fit_class as usize],
                                                );
                                            if self.etex.do_last_line_fit {
                                                self.memory
                                                    .set_active_short(
                                                        q,
                                                        self.etex.best_pl_short[fit_class as usize],
                                                    );
                                                self.memory
                                                    .set_active_glue(
                                                        q,
                                                        self.etex.best_pl_glue[fit_class as usize],
                                                    );
                                            }
                                            self.memory.set_link(q, r);
                                            self.memory.set_link(prev_r, q);
                                            prev_r = q;
                                            if self.equivalents.tracing_paragraphs() > 0 {
                                                self.printer
                                                    .print_nl(
                                                        StrNumber(1328),
                                                        &mut self.equivalents,
                                                        &mut self.strings,
                                                    );
                                                self.printer
                                                    .print_int(
                                                        self.memory.info(self.line_breaker.passive),
                                                        &mut self.equivalents,
                                                        &mut self.strings,
                                                    );
                                                self.printer
                                                    .print(1329, &mut self.equivalents, &mut self.strings);
                                                self.printer
                                                    .print_int(
                                                        (self.memory.llink(q) - 1).0,
                                                        &mut self.equivalents,
                                                        &mut self.strings,
                                                    );
                                                self.printer
                                                    .print_char(46, &mut self.equivalents, &mut self.strings);
                                                self.printer
                                                    .print_int(
                                                        fit_class,
                                                        &mut self.equivalents,
                                                        &mut self.strings,
                                                    );
                                                if break_type == HYPHENATED {
                                                    self.printer
                                                        .print_char(45, &mut self.equivalents, &mut self.strings);
                                                }
                                                self.printer
                                                    .print(1330, &mut self.equivalents, &mut self.strings);
                                                self.printer
                                                    .print_int(
                                                        self.memory.total_demerits(q),
                                                        &mut self.equivalents,
                                                        &mut self.strings,
                                                    );
                                                if self.etex.do_last_line_fit {
                                                    self.printer
                                                        .print(2047, &mut self.equivalents, &mut self.strings);
                                                    self.equivalents
                                                        .print_scaled(
                                                            self.memory.active_short(q),
                                                            &mut self.printer,
                                                            &mut self.strings,
                                                        );
                                                    if self.line_breaker.cur_p == 0 {
                                                        self.printer
                                                            .print(2048, &mut self.equivalents, &mut self.strings);
                                                    } else {
                                                        self.printer
                                                            .print(1400, &mut self.equivalents, &mut self.strings);
                                                    };
                                                    self.equivalents
                                                        .print_scaled(
                                                            self.memory.active_glue(q),
                                                            &mut self.printer,
                                                            &mut self.strings,
                                                        );
                                                }
                                                self.printer
                                                    .print(1331, &mut self.equivalents, &mut self.strings);
                                                if self.memory.llink(self.line_breaker.passive) == 0 {
                                                    self.printer
                                                        .print_char(48, &mut self.equivalents, &mut self.strings);
                                                } else {
                                                    self.printer
                                                        .print_int(
                                                            self
                                                                .memory
                                                                .info(self.memory.llink(self.line_breaker.passive)),
                                                            &mut self.equivalents,
                                                            &mut self.strings,
                                                        );
                                                };
                                            }
                                        }
                                        self.line_breaker.minimal_demerits[fit_class as usize] = 1073741823;
                                    }
                                    self.line_breaker.minimum_demerits = 1073741823;
                                    if r != 4999992 {
                                        q = self.get_node(DELTA_NODE_SIZE)?;
                                        self.memory.set_link(q, r);
                                        self.memory.set_type(q, DELTA_NODE);
                                        self.memory.set_subtype(q, 0);
                                        self.memory
                                            .mem[(q + 1).index()]
                                            .set_int(
                                                (self.line_breaker.cur_active_width[0]
                                                    - self.line_breaker.break_width[0])
                                                    .0,
                                            );
                                        self.memory
                                            .mem[(q + 2).index()]
                                            .set_int(
                                                (self.line_breaker.cur_active_width[1]
                                                    - self.line_breaker.break_width[1])
                                                    .0,
                                            );
                                        self.memory
                                            .mem[(q + 3).index()]
                                            .set_int(
                                                (self.line_breaker.cur_active_width[2]
                                                    - self.line_breaker.break_width[2])
                                                    .0,
                                            );
                                        self.memory
                                            .mem[(q + 4).index()]
                                            .set_int(
                                                (self.line_breaker.cur_active_width[3]
                                                    - self.line_breaker.break_width[3])
                                                    .0,
                                            );
                                        self.memory
                                            .mem[(q + 5).index()]
                                            .set_int(
                                                (self.line_breaker.cur_active_width[4]
                                                    - self.line_breaker.break_width[4])
                                                    .0,
                                            );
                                        self.memory
                                            .mem[(q + 6).index()]
                                            .set_int(
                                                (self.line_breaker.cur_active_width[5]
                                                    - self.line_breaker.break_width[5])
                                                    .0,
                                            );
                                        if self.equivalents.pdf_adjust_spacing() > 1 {
                                            self.memory
                                                .mem[(q + 7).index()]
                                                .set_int(
                                                    (self.line_breaker.cur_active_width[6]
                                                        - self.line_breaker.break_width[6])
                                                        .0,
                                                );
                                            self.memory
                                                .mem[(q + 8).index()]
                                                .set_int(
                                                    (self.line_breaker.cur_active_width[7]
                                                        - self.line_breaker.break_width[7])
                                                        .0,
                                                );
                                        }
                                        self.memory.set_link(prev_r, q);
                                        prev_prev_r = prev_r;
                                        prev_r = q;
                                    }
                                }
                                if r == 4999992 {
                                    break 'l10;
                                }
                                if l > self.line_breaker.easy_line {
                                    line_width = self.line_breaker.second_width;
                                    old_l = 268435454;
                                } else {
                                    old_l = l;
                                    if l > self.line_breaker.last_special_line {
                                        line_width = self.line_breaker.second_width;
                                    } else if self.equivalents.par_shape_ptr() == 0 {
                                        line_width = self.line_breaker.first_width;
                                    } else {
                                        line_width = Scaled(
                                            self
                                                .memory
                                                .mem[(self.equivalents.par_shape_ptr() + 2 * l).index()]
                                                .int(),
                                        );
                                    };
                                };
                            }
                            artificial_demerits = false;
                            shortfall = line_width
                                - self.line_breaker.cur_active_width[0];
                            if self.equivalents.pdf_protrude_chars() > 1 {
                                shortfall = shortfall
                                    + self.total_pw(r, self.line_breaker.cur_p)?;
                            }
                            if self.equivalents.pdf_adjust_spacing() > 1
                                && shortfall != 0
                            {
                                margin_kern_stretch = Scaled(0);
                                margin_kern_shrink = Scaled(0);
                                if self.equivalents.pdf_protrude_chars() > 1 {
                                    lp = self.packing.last_leftmost_char;
                                    rp = self.packing.last_rightmost_char;
                                    cp = self.memory.avail;
                                    if cp == 0 {
                                        cp = self.get_avail()?;
                                    } else {
                                        self.memory.avail = self.memory.link(cp);
                                        self.memory.set_link(cp, Pointer(0));
                                        self.memory.dyn_used += 1;
                                    };
                                    if lp != 0 {
                                        self.memory.set_subtype(cp, self.memory.subtype(lp));
                                        self.memory.set_type(cp, self.memory.type_(lp));
                                        self.do_subst_font(cp, 1000)?;
                                        if self.memory.type_(cp) != self.memory.type_(lp) {
                                            margin_kern_stretch = margin_kern_stretch
                                                + self.char_pw(lp, 0) - self.char_pw(cp, 0);
                                        }
                                        self.memory.set_type(cp, self.memory.type_(lp));
                                        self.do_subst_font(cp, -1000)?;
                                        if self.memory.type_(cp) != self.memory.type_(lp) {
                                            margin_kern_shrink = margin_kern_shrink
                                                + self.char_pw(cp, 0) - self.char_pw(lp, 0);
                                        }
                                    }
                                    if rp != 0 {
                                        self.memory.set_subtype(cp, self.memory.subtype(rp));
                                        self.memory.set_type(cp, self.memory.type_(rp));
                                        self.do_subst_font(cp, 1000)?;
                                        if self.memory.type_(cp) != self.memory.type_(rp) {
                                            margin_kern_stretch = margin_kern_stretch
                                                + self.char_pw(rp, 0) - self.char_pw(cp, 0);
                                        }
                                        self.memory.set_type(cp, self.memory.type_(rp));
                                        self.do_subst_font(cp, -1000)?;
                                        if self.memory.type_(cp) != self.memory.type_(rp) {
                                            margin_kern_shrink = margin_kern_shrink
                                                + self.char_pw(cp, 0) - self.char_pw(rp, 0);
                                        }
                                    }
                                    self.memory.set_link(cp, self.memory.avail);
                                    self.memory.avail = cp;
                                    self.memory.dyn_used -= 1;
                                }
                                if shortfall > 0
                                    && self.line_breaker.total_font_stretch()
                                        + margin_kern_stretch > 0
                                {
                                    if self.line_breaker.total_font_stretch()
                                        + margin_kern_stretch > shortfall
                                    {
                                        shortfall = (self.line_breaker.total_font_stretch()
                                            + margin_kern_stretch)
                                            / (self.line_breaker.max_stretch_ratio
                                                / self.line_breaker.cur_font_step) / 2;
                                    } else {
                                        shortfall
                                            -= self.line_breaker.total_font_stretch()
                                                + margin_kern_stretch;
                                    };
                                } else if shortfall < 0
                                    && self.line_breaker.total_font_shrink()
                                        + margin_kern_shrink > 0
                                {
                                    if self.line_breaker.total_font_shrink()
                                        + margin_kern_shrink > -shortfall
                                    {
                                        shortfall = -((self.line_breaker.total_font_shrink()
                                            + margin_kern_shrink)
                                            / (self.line_breaker.max_shrink_ratio
                                                / self.line_breaker.cur_font_step) / 2);
                                    } else {
                                        shortfall
                                            += self.line_breaker.total_font_shrink()
                                                + margin_kern_shrink;
                                    };
                                }
                            }
                            if shortfall > 0 {
                                if self.line_breaker.cur_active_width[2] != 0
                                    || self.line_breaker.cur_active_width[3] != 0
                                    || self.line_breaker.cur_active_width[4] != 0
                                {
                                    if self.etex.do_last_line_fit {
                                        if self.line_breaker.cur_p == 0 {
                                            'l45: {
                                                if self.memory.active_short(r) == 0
                                                    || self.memory.active_glue(r) <= 0
                                                {
                                                    break 'l45;
                                                }
                                                if self.line_breaker.cur_active_width[2]
                                                    != self.etex.fill_width[0]
                                                    || self.line_breaker.cur_active_width[3]
                                                        != self.etex.fill_width[1]
                                                    || self.line_breaker.cur_active_width[4]
                                                        != self.etex.fill_width[2]
                                                {
                                                    break 'l45;
                                                }
                                                if self.memory.active_short(r) > 0 {
                                                    g = self.line_breaker.cur_active_width[1];
                                                } else {
                                                    g = self.line_breaker.cur_active_width[5];
                                                };
                                                if g <= 0 {
                                                    break 'l45;
                                                }
                                                self.arith.arith_error = false;
                                                g = Scaled(
                                                    self
                                                        .arith
                                                        .fract(
                                                            g.0,
                                                            self.memory.active_short(r).0,
                                                            self.memory.active_glue(r).0,
                                                            1073741823,
                                                        ),
                                                );
                                                if self.equivalents.last_line_fit() < 1000 {
                                                    g = Scaled(
                                                        self
                                                            .arith
                                                            .fract(
                                                                g.0,
                                                                self.equivalents.last_line_fit(),
                                                                1000,
                                                                1073741823,
                                                            ),
                                                    );
                                                }
                                                if self.arith.arith_error {
                                                    if self.memory.active_short(r) > 0 {
                                                        g = Scaled(1073741823);
                                                    } else {
                                                        g = Scaled(-1073741823);
                                                    };
                                                }
                                                if g > 0 {
                                                    if g > shortfall {
                                                        g = shortfall;
                                                    }
                                                    if g > 7230584 {
                                                        if self.line_breaker.cur_active_width[1] < 1663497 {
                                                            b = INF_BAD;
                                                            fit_class = VERY_LOOSE_FIT;
                                                            break 'l40;
                                                        }
                                                    }
                                                    b = badness(g, self.line_breaker.cur_active_width[1]);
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
                                                    if -g > self.line_breaker.cur_active_width[5] {
                                                        g = -self.line_breaker.cur_active_width[5];
                                                    }
                                                    b = badness(-g, self.line_breaker.cur_active_width[5]);
                                                    if b > 12 {
                                                        fit_class = TIGHT_FIT;
                                                    } else {
                                                        fit_class = DECENT_FIT;
                                                    };
                                                    break 'l40;
                                                }
                                            };
                                        }
                                        shortfall = Scaled(0);
                                    }
                                    b = 0;
                                    fit_class = DECENT_FIT;
                                } else {
                                    'l31: {
                                        if shortfall > 7230584 {
                                            if self.line_breaker.cur_active_width[1] < 1663497 {
                                                b = INF_BAD;
                                                fit_class = VERY_LOOSE_FIT;
                                                break 'l31;
                                            }
                                        }
                                        b = badness(
                                            shortfall,
                                            self.line_breaker.cur_active_width[1],
                                        );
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
                                if -shortfall > self.line_breaker.cur_active_width[5] {
                                    b = 10001;
                                } else {
                                    b = badness(
                                        -shortfall,
                                        self.line_breaker.cur_active_width[5],
                                    );
                                };
                                if b > 12 {
                                    fit_class = TIGHT_FIT;
                                } else {
                                    fit_class = DECENT_FIT;
                                };
                            };
                            if self.etex.do_last_line_fit {
                                if self.line_breaker.cur_p == 0 {
                                    shortfall = Scaled(0);
                                }
                                if shortfall > 0 {
                                    g = self.line_breaker.cur_active_width[1];
                                } else if shortfall < 0 {
                                    g = self.line_breaker.cur_active_width[5];
                                } else {
                                    g = Scaled(0);
                                };
                            }
                        };
                        if b > INF_BAD || pi == EJECT_PENALTY {
                            if self.line_breaker.final_pass
                                && self.line_breaker.minimum_demerits == 1073741823
                                && self.memory.link(r) == 4999992 && prev_r == 4999992
                            {
                                artificial_demerits = true;
                            } else if b > self.line_breaker.threshold {
                                break 'l60;
                            }
                            node_r_stays_active = false;
                        } else {
                            prev_r = r;
                            if b > self.line_breaker.threshold {
                                continue 'l22_loop;
                            }
                            node_r_stays_active = true;
                        };
                        if artificial_demerits {
                            d = 0;
                        } else {
                            d = self.equivalents.line_penalty() + b;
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
                            if break_type == HYPHENATED
                                && self.memory.type_(r) == HYPHENATED
                            {
                                if self.line_breaker.cur_p != 0 {
                                    d += self.equivalents.double_hyphen_demerits();
                                } else {
                                    d += self.equivalents.final_hyphen_demerits();
                                };
                            }
                            if (fit_class - self.memory.subtype(r)).abs() > 1 {
                                d += self.equivalents.adj_demerits();
                            }
                        };
                        if self.equivalents.tracing_paragraphs() > 0 {
                            if self.line_breaker.printed_node != self.line_breaker.cur_p
                            {
                                self.printer
                                    .print_nl(
                                        StrNumber(347),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                if self.line_breaker.cur_p == 0 {
                                    self.short_display(
                                        self.memory.link(self.line_breaker.printed_node).0,
                                    );
                                } else {
                                    save_link = self.memory.link(self.line_breaker.cur_p);
                                    self.memory.set_link(self.line_breaker.cur_p, Pointer(0));
                                    self.printer
                                        .print_nl(
                                            StrNumber(347),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                    self.short_display(
                                        self.memory.link(self.line_breaker.printed_node).0,
                                    );
                                    self.memory.set_link(self.line_breaker.cur_p, save_link);
                                };
                                self.line_breaker.printed_node = self.line_breaker.cur_p;
                            }
                            self.printer
                                .print_nl(
                                    StrNumber(64),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            if self.line_breaker.cur_p == 0 {
                                self.printer
                                    .print_esc(
                                        StrNumber(673),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            } else if self.memory.type_(self.line_breaker.cur_p)
                                != GLUE_NODE
                            {
                                if self.memory.type_(self.line_breaker.cur_p)
                                    == PENALTY_NODE
                                {
                                    self.printer
                                        .print_esc(
                                            StrNumber(602),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                } else if self.memory.type_(self.line_breaker.cur_p)
                                    == DISC_NODE
                                {
                                    self.printer
                                        .print_esc(
                                            StrNumber(360),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                } else if self.memory.type_(self.line_breaker.cur_p)
                                    == KERN_NODE
                                {
                                    self.printer
                                        .print_esc(
                                            StrNumber(324),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                } else {
                                    self.printer
                                        .print_esc(
                                            StrNumber(354),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                };
                            }
                            self.printer
                                .print(1332, &mut self.equivalents, &mut self.strings);
                            if self.memory.rlink(r) == 0 {
                                self.printer
                                    .print_char(48, &mut self.equivalents, &mut self.strings);
                            } else {
                                self.printer
                                    .print_int(
                                        self.memory.info(self.memory.rlink(r)),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            };
                            self.printer
                                .print(1333, &mut self.equivalents, &mut self.strings);
                            if b > INF_BAD {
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
                                .print(1335, &mut self.equivalents, &mut self.strings);
                            if artificial_demerits {
                                self.printer
                                    .print_char(42, &mut self.equivalents, &mut self.strings);
                            } else {
                                self.printer
                                    .print_int(d, &mut self.equivalents, &mut self.strings);
                            };
                        }
                        d += self.memory.total_demerits(r);
                        if d <= self.line_breaker.minimal_demerits[fit_class as usize] {
                            self.line_breaker.minimal_demerits[fit_class as usize] = d;
                            self.line_breaker.best_place[fit_class as usize] = self
                                .memory
                                .rlink(r);
                            self.line_breaker.best_pl_line[fit_class as usize] = l;
                            if self.etex.do_last_line_fit {
                                self.etex.best_pl_short[fit_class as usize] = shortfall;
                                self.etex.best_pl_glue[fit_class as usize] = g;
                            }
                            if d < self.line_breaker.minimum_demerits {
                                self.line_breaker.minimum_demerits = d;
                            }
                        }
                        if node_r_stays_active {
                            continue 'l22_loop;
                        }
                        break 'l22_loop;
                    };
                };
                self.memory.set_link(prev_r, self.memory.link(r));
                self.memory.free_node(r, self.etex.active_node_size);
                if prev_r == 4999992 {
                    r = self.memory.link(Pointer(4999992));
                    if self.memory.type_(r) == DELTA_NODE {
                        self.line_breaker.active_width[0] = self
                            .line_breaker
                            .active_width[0]
                            + Scaled(self.memory.mem[(r + 1).index()].int());
                        self.line_breaker.active_width[1] = self
                            .line_breaker
                            .active_width[1]
                            + Scaled(self.memory.mem[(r + 2).index()].int());
                        self.line_breaker.active_width[2] = self
                            .line_breaker
                            .active_width[2]
                            + Scaled(self.memory.mem[(r + 3).index()].int());
                        self.line_breaker.active_width[3] = self
                            .line_breaker
                            .active_width[3]
                            + Scaled(self.memory.mem[(r + 4).index()].int());
                        self.line_breaker.active_width[4] = self
                            .line_breaker
                            .active_width[4]
                            + Scaled(self.memory.mem[(r + 5).index()].int());
                        self.line_breaker.active_width[5] = self
                            .line_breaker
                            .active_width[5]
                            + Scaled(self.memory.mem[(r + 6).index()].int());
                        if self.equivalents.pdf_adjust_spacing() > 1 {
                            self.line_breaker.active_width[6] = self
                                .line_breaker
                                .active_width[6]
                                + Scaled(self.memory.mem[(r + 7).index()].int());
                            self.line_breaker.active_width[7] = self
                                .line_breaker
                                .active_width[7]
                                + Scaled(self.memory.mem[(r + 8).index()].int());
                        }
                        self.line_breaker.cur_active_width[0] = self
                            .line_breaker
                            .active_width[0];
                        self.line_breaker.cur_active_width[1] = self
                            .line_breaker
                            .active_width[1];
                        self.line_breaker.cur_active_width[2] = self
                            .line_breaker
                            .active_width[2];
                        self.line_breaker.cur_active_width[3] = self
                            .line_breaker
                            .active_width[3];
                        self.line_breaker.cur_active_width[4] = self
                            .line_breaker
                            .active_width[4];
                        self.line_breaker.cur_active_width[5] = self
                            .line_breaker
                            .active_width[5];
                        if self.equivalents.pdf_adjust_spacing() > 1 {
                            self.line_breaker.cur_active_width[6] = self
                                .line_breaker
                                .active_width[6];
                            self.line_breaker.cur_active_width[7] = self
                                .line_breaker
                                .active_width[7];
                        }
                        self.memory.set_link(Pointer(4999992), self.memory.link(r));
                        self.memory.free_node(r, DELTA_NODE_SIZE);
                    }
                } else if self.memory.type_(prev_r) == DELTA_NODE {
                    r = self.memory.link(prev_r);
                    if r == 4999992 {
                        self.line_breaker.cur_active_width[0] = self
                            .line_breaker
                            .cur_active_width[0]
                            - Scaled(self.memory.mem[(prev_r + 1).index()].int());
                        self.line_breaker.cur_active_width[1] = self
                            .line_breaker
                            .cur_active_width[1]
                            - Scaled(self.memory.mem[(prev_r + 2).index()].int());
                        self.line_breaker.cur_active_width[2] = self
                            .line_breaker
                            .cur_active_width[2]
                            - Scaled(self.memory.mem[(prev_r + 3).index()].int());
                        self.line_breaker.cur_active_width[3] = self
                            .line_breaker
                            .cur_active_width[3]
                            - Scaled(self.memory.mem[(prev_r + 4).index()].int());
                        self.line_breaker.cur_active_width[4] = self
                            .line_breaker
                            .cur_active_width[4]
                            - Scaled(self.memory.mem[(prev_r + 5).index()].int());
                        self.line_breaker.cur_active_width[5] = self
                            .line_breaker
                            .cur_active_width[5]
                            - Scaled(self.memory.mem[(prev_r + 6).index()].int());
                        if self.equivalents.pdf_adjust_spacing() > 1 {
                            self.line_breaker.cur_active_width[6] = self
                                .line_breaker
                                .cur_active_width[6]
                                - Scaled(self.memory.mem[(prev_r + 7).index()].int());
                            self.line_breaker.cur_active_width[7] = self
                                .line_breaker
                                .cur_active_width[7]
                                - Scaled(self.memory.mem[(prev_r + 8).index()].int());
                        }
                        self.memory.set_link(prev_prev_r, Pointer(4999992));
                        self.memory.free_node(prev_r, DELTA_NODE_SIZE);
                        prev_r = prev_prev_r;
                    } else if self.memory.type_(r) == DELTA_NODE {
                        self.line_breaker.cur_active_width[0] = self
                            .line_breaker
                            .cur_active_width[0]
                            + Scaled(self.memory.mem[(r + 1).index()].int());
                        self.line_breaker.cur_active_width[1] = self
                            .line_breaker
                            .cur_active_width[1]
                            + Scaled(self.memory.mem[(r + 2).index()].int());
                        self.line_breaker.cur_active_width[2] = self
                            .line_breaker
                            .cur_active_width[2]
                            + Scaled(self.memory.mem[(r + 3).index()].int());
                        self.line_breaker.cur_active_width[3] = self
                            .line_breaker
                            .cur_active_width[3]
                            + Scaled(self.memory.mem[(r + 4).index()].int());
                        self.line_breaker.cur_active_width[4] = self
                            .line_breaker
                            .cur_active_width[4]
                            + Scaled(self.memory.mem[(r + 5).index()].int());
                        self.line_breaker.cur_active_width[5] = self
                            .line_breaker
                            .cur_active_width[5]
                            + Scaled(self.memory.mem[(r + 6).index()].int());
                        if self.equivalents.pdf_adjust_spacing() > 1 {
                            self.line_breaker.cur_active_width[6] = self
                                .line_breaker
                                .cur_active_width[6]
                                + Scaled(self.memory.mem[(r + 7).index()].int());
                            self.line_breaker.cur_active_width[7] = self
                                .line_breaker
                                .cur_active_width[7]
                                + Scaled(self.memory.mem[(r + 8).index()].int());
                        }
                        self.memory
                            .mem[(prev_r + 1).index()]
                            .set_int(
                                self.memory.mem[(prev_r + 1).index()].int()
                                    + self.memory.mem[(r + 1).index()].int(),
                            );
                        self.memory
                            .mem[(prev_r + 2).index()]
                            .set_int(
                                self.memory.mem[(prev_r + 2).index()].int()
                                    + self.memory.mem[(r + 2).index()].int(),
                            );
                        self.memory
                            .mem[(prev_r + 3).index()]
                            .set_int(
                                self.memory.mem[(prev_r + 3).index()].int()
                                    + self.memory.mem[(r + 3).index()].int(),
                            );
                        self.memory
                            .mem[(prev_r + 4).index()]
                            .set_int(
                                self.memory.mem[(prev_r + 4).index()].int()
                                    + self.memory.mem[(r + 4).index()].int(),
                            );
                        self.memory
                            .mem[(prev_r + 5).index()]
                            .set_int(
                                self.memory.mem[(prev_r + 5).index()].int()
                                    + self.memory.mem[(r + 5).index()].int(),
                            );
                        self.memory
                            .mem[(prev_r + 6).index()]
                            .set_int(
                                self.memory.mem[(prev_r + 6).index()].int()
                                    + self.memory.mem[(r + 6).index()].int(),
                            );
                        if self.equivalents.pdf_adjust_spacing() > 1 {
                            self.memory
                                .mem[(prev_r + 7).index()]
                                .set_int(
                                    self.memory.mem[(prev_r + 7).index()].int()
                                        + self.memory.mem[(r + 7).index()].int(),
                                );
                            self.memory
                                .mem[(prev_r + 8).index()]
                                .set_int(
                                    self.memory.mem[(prev_r + 8).index()].int()
                                        + self.memory.mem[(r + 8).index()].int(),
                                );
                        }
                        self.memory.set_link(prev_r, self.memory.link(r));
                        self.memory.free_node(r, DELTA_NODE_SIZE);
                    }
                }
            };
        };
        if self.line_breaker.cur_p == self.line_breaker.printed_node {
            if self.line_breaker.cur_p != 0 {
                if self.memory.type_(self.line_breaker.cur_p) == DISC_NODE {
                    t = self.memory.subtype(self.line_breaker.cur_p);
                    while t > 0 {
                        t -= 1;
                        self.line_breaker.printed_node = self
                            .memory
                            .link(self.line_breaker.printed_node);
                    }
                }
            }
        }
        Ok(())
    }

    /// Since `line_break` is a rather lengthy procedure—sort of a small world unto
    /// itself—we must build it up little by little, somewhat more cautiously
    /// than we have done with the simpler procedures of TeX. Here is the
    /// general outline.
    ///
    /// §998
    pub fn line_break(&mut self, mut d: bool) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut prev_s: Pointer = Pointer(0);
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut j: i32 = 0;
        let mut c: i32 = 0;
        self.packing.pack_begin_line = self.modes.mode_line();
        self.memory.set_link(Pointer(4999996), self.memory.link(self.modes.head()));
        if self.memory.is_char_node(self.modes.tail()) {
            self.modes.prev_tail = self.modes.tail();
            let t0 = self.new_penalty(INF_PENALTY)?;
            self.memory.set_link(self.modes.tail(), t0);
            self.modes.set_tail(self.memory.link(self.modes.tail()));
        } else if self.memory.type_(self.modes.tail()) != GLUE_NODE {
            self.modes.prev_tail = self.modes.tail();
            let t1 = self.new_penalty(INF_PENALTY)?;
            self.memory.set_link(self.modes.tail(), t1);
            self.modes.set_tail(self.memory.link(self.modes.tail()));
        } else {
            self.memory.set_type(self.modes.tail(), PENALTY_NODE);
            self.memory.delete_glue_ref(self.memory.llink(self.modes.tail()));
            self.memory.flush_node_list(self.memory.rlink(self.modes.tail()))?;
            self.memory.set_penalty(self.modes.tail(), INF_PENALTY);
        };
        let t2 = self.new_param_glue(PAR_FILL_SKIP_CODE)?;
        self.memory.set_link(self.modes.tail(), t2);
        self.etex.last_line_fill = self.memory.link(self.modes.tail());
        self.hyphenator.init_cur_lang = self.modes.prev_graf() % 65536;
        self.hyphenator.init_l_hyf = self.modes.prev_graf() / 4194304;
        self.hyphenator.init_r_hyf = self.modes.prev_graf() / 65536 % 64;
        self.modes.pop_nest(&mut self.memory);
        self.line_breaker.no_shrink_error_yet = true;
        if self.memory.subtype(self.equivalents.left_skip()) != NORMAL
            && self.memory.shrink(self.equivalents.left_skip()) != 0
        {
            let t3 = self.finite_shrink(self.equivalents.left_skip())?;
            self.equivalents.set_left_skip(t3);
        }
        if self.memory.subtype(self.equivalents.right_skip()) != NORMAL
            && self.memory.shrink(self.equivalents.right_skip()) != 0
        {
            let t4 = self.finite_shrink(self.equivalents.right_skip())?;
            self.equivalents.set_right_skip(t4);
        }
        q = self.equivalents.left_skip();
        r = self.equivalents.right_skip();
        self.line_breaker.background[0] = self.memory.width(q) + self.memory.width(r);
        self.line_breaker.background[1] = Scaled(0);
        self.line_breaker.background[2] = Scaled(0);
        self.line_breaker.background[3] = Scaled(0);
        self.line_breaker.background[4] = Scaled(0);
        self.line_breaker.background[(2 + self.memory.type_(q).0 - 1) as usize] = self
            .memory
            .stretch(q);
        self.line_breaker.background[(2 + self.memory.type_(r).0 - 1) as usize] = self
            .line_breaker
            .background[(2 + self.memory.type_(r).0 - 1) as usize]
            + self.memory.stretch(r);
        self.line_breaker.background[5] = self.memory.shrink(q) + self.memory.shrink(r);
        if self.equivalents.pdf_adjust_spacing() > 1 {
            self.line_breaker.background[6] = Scaled(0);
            self.line_breaker.background[7] = Scaled(0);
            self.line_breaker.max_stretch_ratio = -1;
            self.line_breaker.max_shrink_ratio = -1;
            self.line_breaker.cur_font_step = -1;
            self.line_breaker.prev_char_p = Pointer(0);
        }
        self.etex.do_last_line_fit = false;
        self.etex.active_node_size = ACTIVE_NODE_SIZE_NORMAL;
        if self.equivalents.last_line_fit() > 0 {
            q = self.memory.llink(self.etex.last_line_fill);
            if self.memory.stretch(q) > 0 && self.memory.type_(q) > NORMAL {
                if self.line_breaker.background[2] == 0
                    && self.line_breaker.background[3] == 0
                    && self.line_breaker.background[4] == 0
                {
                    self.etex.do_last_line_fit = true;
                    self.etex.active_node_size = ACTIVE_NODE_SIZE_EXTENDED;
                    self.etex.fill_width[0] = Scaled(0);
                    self.etex.fill_width[1] = Scaled(0);
                    self.etex.fill_width[2] = Scaled(0);
                    self.etex.fill_width[(self.memory.type_(q).0 - 1) as usize] = self
                        .memory
                        .stretch(q);
                }
            }
        }
        self.line_breaker.minimum_demerits = 1073741823;
        self.line_breaker.minimal_demerits[3] = 1073741823;
        self.line_breaker.minimal_demerits[2] = 1073741823;
        self.line_breaker.minimal_demerits[1] = 1073741823;
        self.line_breaker.minimal_demerits[0] = 1073741823;
        if self.equivalents.par_shape_ptr() == 0 {
            if self.equivalents.hang_indent() == 0 {
                self.line_breaker.last_special_line = 0;
                self.line_breaker.second_width = self.equivalents.hsize();
                self.line_breaker.second_indent = Scaled(0);
            } else {
                self.line_breaker.last_special_line = (self.equivalents.hang_after())
                    .abs();
                if self.equivalents.hang_after() < 0 {
                    self.line_breaker.first_width = self.equivalents.hsize()
                        - (self.equivalents.hang_indent()).abs();
                    if self.equivalents.hang_indent() >= 0 {
                        self.line_breaker.first_indent = self.equivalents.hang_indent();
                    } else {
                        self.line_breaker.first_indent = Scaled(0);
                    };
                    self.line_breaker.second_width = self.equivalents.hsize();
                    self.line_breaker.second_indent = Scaled(0);
                } else {
                    self.line_breaker.first_width = self.equivalents.hsize();
                    self.line_breaker.first_indent = Scaled(0);
                    self.line_breaker.second_width = self.equivalents.hsize()
                        - (self.equivalents.hang_indent()).abs();
                    if self.equivalents.hang_indent() >= 0 {
                        self.line_breaker.second_indent = self.equivalents.hang_indent();
                    } else {
                        self.line_breaker.second_indent = Scaled(0);
                    };
                };
            };
        } else {
            self.line_breaker.last_special_line = self
                .memory
                .info(self.equivalents.par_shape_ptr()) - 1;
            self.line_breaker.second_width = Scaled(
                self
                    .memory
                    .mem[(self.equivalents.par_shape_ptr()
                        + 2 * (self.line_breaker.last_special_line + 1))
                        .index()]
                    .int(),
            );
            self.line_breaker.second_indent = Scaled(
                self
                    .memory
                    .mem[(self.equivalents.par_shape_ptr()
                        + 2 * self.line_breaker.last_special_line + 1)
                        .index()]
                    .int(),
            );
        };
        if self.equivalents.looseness() == 0 {
            self.line_breaker.easy_line = self.line_breaker.last_special_line;
        } else {
            self.line_breaker.easy_line = 268435455;
        };
        self.line_breaker.threshold = self.equivalents.pretolerance();
        if self.line_breaker.threshold >= 0 {
            if self.equivalents.tracing_paragraphs() > 0 {
                self.equivalents.begin_diagnostic(&mut self.errors, &mut self.printer);
                self.printer
                    .print_nl(StrNumber(1336), &mut self.equivalents, &mut self.strings);
            }
            self.line_breaker.second_pass = false;
            self.line_breaker.final_pass = false;
        } else {
            self.line_breaker.threshold = self.equivalents.tolerance();
            self.line_breaker.second_pass = true;
            self.line_breaker.final_pass = self.equivalents.emergency_stretch() <= 0;
            if self.equivalents.tracing_paragraphs() > 0 {
                self.equivalents.begin_diagnostic(&mut self.errors, &mut self.printer);
            }
        };
        'l30: loop {
            if self.line_breaker.threshold > INF_BAD {
                self.line_breaker.threshold = INF_BAD;
            }
            if self.line_breaker.second_pass {
                if self.patterns.trie_not_ready {
                    self.patterns.init_trie(&mut self.etex)?;
                }
                self.hyphenator.cur_lang = self.hyphenator.init_cur_lang;
                self.hyphenator.l_hyf = self.hyphenator.init_l_hyf;
                self.hyphenator.r_hyf = self.hyphenator.init_r_hyf;
                if self
                    .patterns
                    .trie_char(self.etex.hyph_start + self.hyphenator.cur_lang)
                    != self.hyphenator.cur_lang
                {
                    self.etex.hyph_index = TriePointer(0);
                } else {
                    self.etex.hyph_index = self
                        .patterns
                        .trie_link(self.etex.hyph_start + self.hyphenator.cur_lang);
                };
            }
            q = self.get_node(self.etex.active_node_size)?;
            self.memory.set_type(q, Type(UNHYPHENATED));
            self.memory.set_subtype(q, DECENT_FIT);
            self.memory.set_link(q, Pointer(4999992));
            self.memory.set_rlink(q, Pointer(0));
            self.memory.set_llink(q, Pointer(self.modes.prev_graf() + 1));
            self.memory.set_total_demerits(q, 0);
            self.memory.set_link(Pointer(4999992), q);
            if self.etex.do_last_line_fit {
                self.memory.set_active_short(q, Scaled(0));
                self.memory.set_active_glue(q, Scaled(0));
            }
            self.line_breaker.active_width[0] = self.line_breaker.background[0];
            self.line_breaker.active_width[1] = self.line_breaker.background[1];
            self.line_breaker.active_width[2] = self.line_breaker.background[2];
            self.line_breaker.active_width[3] = self.line_breaker.background[3];
            self.line_breaker.active_width[4] = self.line_breaker.background[4];
            self.line_breaker.active_width[5] = self.line_breaker.background[5];
            if self.equivalents.pdf_adjust_spacing() > 1 {
                self.line_breaker.active_width[6] = self.line_breaker.background[6];
                self.line_breaker.active_width[7] = self.line_breaker.background[7];
            }
            self.line_breaker.passive = Pointer(0);
            self.line_breaker.printed_node = Pointer(4999996);
            self.line_breaker.pass_number = 0;
            self.display.font_in_short_display = FONT_BASE;
            self.line_breaker.cur_p = self.memory.link(Pointer(4999996));
            self.line_breaker.auto_breaking = true;
            self.line_breaker.prev_p = self.line_breaker.cur_p;
            self.line_breaker.prev_char_p = Pointer(0);
            self.line_breaker.prev_legal = Pointer(0);
            self.line_breaker.rejected_cur_p = Pointer(0);
            self.line_breaker.try_prev_break = false;
            self.line_breaker.before_rejected_cur_p = false;
            self.line_breaker.first_p = self.line_breaker.cur_p;
            while self.line_breaker.cur_p != 0
                && self.memory.link(Pointer(4999992)) != 4999992
            {
                'l35: {
                    if self.memory.is_char_node(self.line_breaker.cur_p) {
                        self.line_breaker.prev_p = self.line_breaker.cur_p;
                        loop {
                            f = InternalFontNumber(
                                self.memory.type_(self.line_breaker.cur_p).0,
                            );
                            self.line_breaker
                                .set_act_width(
                                    self.line_breaker.act_width()
                                        + Scaled(
                                            self
                                                .fonts
                                                .font_info[(self.fonts.width_base[f.index()]
                                                    + self
                                                        .fonts
                                                        .font_info[(self.fonts.char_base[f.index()]
                                                            + self.memory.subtype(self.line_breaker.cur_p)) as usize]
                                                        .qqqq_b0()) as usize]
                                                .int(),
                                        ),
                                );
                            if self.equivalents.pdf_adjust_spacing() > 1
                                && self
                                    .pdf_fonts
                                    .check_expand_pars(f, &mut self.line_breaker)?
                            {
                                self.line_breaker.prev_char_p = self.line_breaker.cur_p;
                                self.line_breaker.active_width[6] = self
                                    .line_breaker
                                    .active_width[6]
                                    + self
                                        .char_stretch(
                                            f,
                                            self.memory.subtype(self.line_breaker.cur_p),
                                        );
                                self.line_breaker.active_width[7] = self
                                    .line_breaker
                                    .active_width[7]
                                    + self
                                        .char_shrink(
                                            f,
                                            self.memory.subtype(self.line_breaker.cur_p),
                                        );
                            }
                            self.line_breaker.cur_p = self
                                .memory
                                .link(self.line_breaker.cur_p);
                            if !self.memory.is_char_node(self.line_breaker.cur_p) {
                                break;
                            }
                        };
                    }
                    match self.memory.type_(self.line_breaker.cur_p) {
                        HLIST_NODE | VLIST_NODE | RULE_NODE => {
                            self.line_breaker
                                .set_act_width(
                                    self.line_breaker.act_width()
                                        + self.memory.width(self.line_breaker.cur_p),
                                );
                        }
                        WHATSIT_NODE => {
                            if self.memory.subtype(self.line_breaker.cur_p)
                                == LANGUAGE_NODE
                            {
                                self.hyphenator.cur_lang = self
                                    .memory
                                    .what_lang(self.line_breaker.cur_p);
                                self.hyphenator.l_hyf = self
                                    .memory
                                    .what_lhm(self.line_breaker.cur_p);
                                self.hyphenator.r_hyf = self
                                    .memory
                                    .what_rhm(self.line_breaker.cur_p);
                            }
                            if self.memory.subtype(self.line_breaker.cur_p) == 12
                                || self.memory.subtype(self.line_breaker.cur_p) == 14
                            {
                                self.line_breaker
                                    .set_act_width(
                                        self.line_breaker.act_width()
                                            + self.memory.pdf_width(self.line_breaker.cur_p),
                                    );
                            }
                        }
                        GLUE_NODE => {
                            if self.line_breaker.auto_breaking {
                                if self.memory.is_char_node(self.line_breaker.prev_p) {
                                    self.try_break(0, UNHYPHENATED)?;
                                } else if self
                                    .memory
                                    .precedes_break(self.line_breaker.prev_p)
                                {
                                    self.try_break(0, UNHYPHENATED)?;
                                } else if self.memory.type_(self.line_breaker.prev_p)
                                    == KERN_NODE
                                    && self.memory.subtype(self.line_breaker.prev_p) != EXPLICIT
                                {
                                    self.try_break(0, UNHYPHENATED)?;
                                }
                            }
                            if self
                                .memory
                                .subtype(self.memory.llink(self.line_breaker.cur_p))
                                != NORMAL
                                && self
                                    .memory
                                    .shrink(self.memory.llink(self.line_breaker.cur_p)) != 0
                            {
                                let t5 = self
                                    .finite_shrink(self.memory.llink(self.line_breaker.cur_p))?;
                                self.memory.set_llink(self.line_breaker.cur_p, t5);
                            }
                            q = self.memory.llink(self.line_breaker.cur_p);
                            self.line_breaker
                                .set_act_width(
                                    self.line_breaker.act_width() + self.memory.width(q),
                                );
                            self
                                .line_breaker
                                .active_width[(2 + self.memory.type_(q).0 - 1) as usize] = self
                                .line_breaker
                                .active_width[(2 + self.memory.type_(q).0 - 1) as usize]
                                + self.memory.stretch(q);
                            self.line_breaker.active_width[5] = self
                                .line_breaker
                                .active_width[5] + self.memory.shrink(q);
                            if self.line_breaker.second_pass
                                && self.line_breaker.auto_breaking
                            {
                                'l31: {
                                    prev_s = self.line_breaker.cur_p;
                                    s = self.memory.link(prev_s);
                                    if s != 0 {
                                        'l34: {
                                            'l33: {
                                                'l32: loop {
                                                    'l22: {
                                                        if self.memory.is_char_node(s) {
                                                            c = self.memory.subtype(s);
                                                            self.hyphenator.hf = InternalFontNumber(
                                                                self.memory.type_(s).0,
                                                            );
                                                        } else if self.memory.type_(s) == LIGATURE_NODE {
                                                            if self.memory.lig_ptr(s) == 0 {
                                                                break 'l22;
                                                            } else {
                                                                q = self.memory.lig_ptr(s);
                                                                c = self.memory.subtype(q);
                                                                self.hyphenator.hf = InternalFontNumber(
                                                                    self.memory.type_(q).0,
                                                                );
                                                            };
                                                        } else if self.memory.type_(s) == KERN_NODE
                                                            && self.memory.subtype(s) == NORMAL
                                                        {
                                                            break 'l22;
                                                        } else if self.memory.type_(s) == MATH_NODE
                                                            && self.memory.subtype(s) >= L_CODE
                                                        {
                                                            break 'l22;
                                                        } else if self.memory.type_(s) == WHATSIT_NODE {
                                                            if self.memory.subtype(s) == LANGUAGE_NODE {
                                                                self.hyphenator.cur_lang = self.memory.what_lang(s);
                                                                self.hyphenator.l_hyf = self.memory.what_lhm(s);
                                                                self.hyphenator.r_hyf = self.memory.what_rhm(s);
                                                                if self
                                                                    .patterns
                                                                    .trie_char(self.etex.hyph_start + self.hyphenator.cur_lang)
                                                                    != self.hyphenator.cur_lang
                                                                {
                                                                    self.etex.hyph_index = TriePointer(0);
                                                                } else {
                                                                    self.etex.hyph_index = self
                                                                        .patterns
                                                                        .trie_link(self.etex.hyph_start + self.hyphenator.cur_lang);
                                                                };
                                                            }
                                                            break 'l22;
                                                        } else {
                                                            break 'l31;
                                                        };
                                                        if self.etex.hyph_index == 0 {
                                                            self.hyphenator.hc[0] = self.equivalents.lc_code(c) as u16;
                                                        } else if self.patterns.trie_char(self.etex.hyph_index + c)
                                                            != c
                                                        {
                                                            self.hyphenator.hc[0] = 0;
                                                        } else {
                                                            self.hyphenator.hc[0] = self
                                                                .patterns
                                                                .trie_op(self.etex.hyph_index + c) as u16;
                                                        };
                                                        if self.hyphenator.hc[0] as i32 != 0 {
                                                            if self.hyphenator.hc[0] as i32 == c
                                                                || self.equivalents.uc_hyph() > 0
                                                            {
                                                                break 'l32;
                                                            } else {
                                                                break 'l31;
                                                            };
                                                        }
                                                    };
                                                    prev_s = s;
                                                    s = self.memory.link(prev_s);
                                                };
                                                self.hyphenator.hyf_char = self
                                                    .fonts
                                                    .hyphen_char[self.hyphenator.hf.index()];
                                                if self.hyphenator.hyf_char < 0 {
                                                    break 'l31;
                                                }
                                                if self.hyphenator.hyf_char > 255 {
                                                    break 'l31;
                                                }
                                                self.hyphenator.ha = prev_s;
                                                if self.hyphenator.l_hyf + self.hyphenator.r_hyf > 63 {
                                                    break 'l31;
                                                }
                                                self.hyphenator.hn = 0;
                                                loop {
                                                    if self.memory.is_char_node(s) {
                                                        if self.memory.type_(s).0 != self.hyphenator.hf.0 {
                                                            break 'l33;
                                                        }
                                                        self.hyphenator.hyf_bchar = self.memory.subtype(s);
                                                        c = self.hyphenator.hyf_bchar;
                                                        if self.etex.hyph_index == 0 {
                                                            self.hyphenator.hc[0] = self.equivalents.lc_code(c) as u16;
                                                        } else if self.patterns.trie_char(self.etex.hyph_index + c)
                                                            != c
                                                        {
                                                            self.hyphenator.hc[0] = 0;
                                                        } else {
                                                            self.hyphenator.hc[0] = self
                                                                .patterns
                                                                .trie_op(self.etex.hyph_index + c) as u16;
                                                        };
                                                        if self.hyphenator.hc[0] as i32 == 0 {
                                                            break 'l33;
                                                        }
                                                        if self.hyphenator.hn == 63 {
                                                            break 'l33;
                                                        }
                                                        self.hyphenator.hb = s;
                                                        self.hyphenator.hn += 1;
                                                        self.hyphenator.hu[self.hyphenator.hn as usize] = c as u16;
                                                        self.hyphenator.hc[self.hyphenator.hn as usize] = self
                                                            .hyphenator
                                                            .hc[0] as i32 as u16;
                                                        self.hyphenator.hyf_bchar = 256;
                                                    } else if self.memory.type_(s) == LIGATURE_NODE {
                                                        if self.memory.type_(s + 1).0 != self.hyphenator.hf.0 {
                                                            break 'l33;
                                                        }
                                                        j = self.hyphenator.hn;
                                                        q = self.memory.lig_ptr(s);
                                                        if q > 0 {
                                                            self.hyphenator.hyf_bchar = self.memory.subtype(q);
                                                        }
                                                        while q > 0 {
                                                            c = self.memory.subtype(q);
                                                            if self.etex.hyph_index == 0 {
                                                                self.hyphenator.hc[0] = self.equivalents.lc_code(c) as u16;
                                                            } else if self.patterns.trie_char(self.etex.hyph_index + c)
                                                                != c
                                                            {
                                                                self.hyphenator.hc[0] = 0;
                                                            } else {
                                                                self.hyphenator.hc[0] = self
                                                                    .patterns
                                                                    .trie_op(self.etex.hyph_index + c) as u16;
                                                            };
                                                            if self.hyphenator.hc[0] as i32 == 0 {
                                                                break 'l33;
                                                            }
                                                            if j == 63 {
                                                                break 'l33;
                                                            }
                                                            j += 1;
                                                            self.hyphenator.hu[j as usize] = c as u16;
                                                            self.hyphenator.hc[j as usize] = self.hyphenator.hc[0]
                                                                as i32 as u16;
                                                            q = self.memory.link(q);
                                                        }
                                                        self.hyphenator.hb = s;
                                                        self.hyphenator.hn = j;
                                                        if odd(self.memory.subtype(s)) {
                                                            self.hyphenator.hyf_bchar = self
                                                                .fonts
                                                                .font_bchar[self.hyphenator.hf.index()] as i32;
                                                        } else {
                                                            self.hyphenator.hyf_bchar = 256;
                                                        };
                                                    } else if self.memory.type_(s) == KERN_NODE
                                                        && self.memory.subtype(s) == NORMAL
                                                    {
                                                        self.hyphenator.hb = s;
                                                        self.hyphenator.hyf_bchar = self
                                                            .fonts
                                                            .font_bchar[self.hyphenator.hf.index()] as i32;
                                                    } else {
                                                        break 'l33;
                                                    };
                                                    s = self.memory.link(s);
                                                };
                                            };
                                            if self.hyphenator.hn
                                                < self.hyphenator.l_hyf + self.hyphenator.r_hyf
                                            {
                                                break 'l31;
                                            }
                                            loop {
                                                if !self.memory.is_char_node(s) {
                                                    match self.memory.type_(s) {
                                                        LIGATURE_NODE => {}
                                                        KERN_NODE => {
                                                            if self.memory.subtype(s) != NORMAL {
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
                                                            if self.memory.subtype(s) >= L_CODE {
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
                                                s = self.memory.link(s);
                                            };
                                        };
                                        self.hyphenate()?;
                                    }
                                };
                            }
                        }
                        KERN_NODE => {
                            if self.memory.subtype(self.line_breaker.cur_p) == EXPLICIT {
                                if !self
                                    .memory
                                    .is_char_node(self.memory.link(self.line_breaker.cur_p))
                                    && self.line_breaker.auto_breaking
                                {
                                    if self
                                        .memory
                                        .type_(self.memory.link(self.line_breaker.cur_p))
                                        == GLUE_NODE
                                    {
                                        self.try_break(0, UNHYPHENATED)?;
                                    }
                                }
                                self.line_breaker
                                    .set_act_width(
                                        self.line_breaker.act_width()
                                            + self.memory.width(self.line_breaker.cur_p),
                                    );
                            } else {
                                self.line_breaker
                                    .set_act_width(
                                        self.line_breaker.act_width()
                                            + self.memory.width(self.line_breaker.cur_p),
                                    );
                                if self.equivalents.pdf_adjust_spacing() > 1
                                    && self.memory.subtype(self.line_breaker.cur_p) == NORMAL
                                {
                                    self.line_breaker.active_width[6] = self
                                        .line_breaker
                                        .active_width[6]
                                        + self.kern_stretch(self.line_breaker.cur_p);
                                    self.line_breaker.active_width[7] = self
                                        .line_breaker
                                        .active_width[7]
                                        + self.kern_shrink(self.line_breaker.cur_p);
                                }
                            };
                        }
                        LIGATURE_NODE => {
                            f = InternalFontNumber(
                                self.memory.type_(self.line_breaker.cur_p + 1).0,
                            );
                            self.line_breaker
                                .set_act_width(
                                    self.line_breaker.act_width()
                                        + Scaled(
                                            self
                                                .fonts
                                                .font_info[(self.fonts.width_base[f.index()]
                                                    + self
                                                        .fonts
                                                        .font_info[(self.fonts.char_base[f.index()]
                                                            + self.memory.subtype(self.line_breaker.cur_p + 1))
                                                            as usize]
                                                        .qqqq_b0()) as usize]
                                                .int(),
                                        ),
                                );
                            if self.equivalents.pdf_adjust_spacing() > 1
                                && self
                                    .pdf_fonts
                                    .check_expand_pars(f, &mut self.line_breaker)?
                            {
                                self.line_breaker.prev_char_p = self.line_breaker.cur_p;
                                self.line_breaker.active_width[6] = self
                                    .line_breaker
                                    .active_width[6]
                                    + self
                                        .char_stretch(
                                            f,
                                            self.memory.subtype(self.line_breaker.cur_p + 1),
                                        );
                                self.line_breaker.active_width[7] = self
                                    .line_breaker
                                    .active_width[7]
                                    + self
                                        .char_shrink(
                                            f,
                                            self.memory.subtype(self.line_breaker.cur_p + 1),
                                        );
                            }
                        }
                        DISC_NODE => {
                            s = self.memory.llink(self.line_breaker.cur_p);
                            self.line_breaker.disc_width[0] = Scaled(0);
                            if self.equivalents.pdf_adjust_spacing() > 1 {
                                self.line_breaker.disc_width[6] = Scaled(0);
                                self.line_breaker.disc_width[7] = Scaled(0);
                            }
                            if s == 0 {
                                self.try_break(
                                    self.equivalents.ex_hyphen_penalty(),
                                    HYPHENATED,
                                )?;
                            } else {
                                loop {
                                    if self.memory.is_char_node(s) {
                                        f = InternalFontNumber(self.memory.type_(s).0);
                                        self.line_breaker.disc_width[0] = self
                                            .line_breaker
                                            .disc_width[0]
                                            + Scaled(
                                                self
                                                    .fonts
                                                    .font_info[(self.fonts.width_base[f.index()]
                                                        + self
                                                            .fonts
                                                            .font_info[(self.fonts.char_base[f.index()]
                                                                + self.memory.subtype(s)) as usize]
                                                            .qqqq_b0()) as usize]
                                                    .int(),
                                            );
                                        if self.equivalents.pdf_adjust_spacing() > 1
                                            && self
                                                .pdf_fonts
                                                .check_expand_pars(f, &mut self.line_breaker)?
                                        {
                                            self.line_breaker.prev_char_p = s;
                                            self.line_breaker.disc_width[6] = self
                                                .line_breaker
                                                .disc_width[6]
                                                + self.char_stretch(f, self.memory.subtype(s));
                                            self.line_breaker.disc_width[7] = self
                                                .line_breaker
                                                .disc_width[7]
                                                + self.char_shrink(f, self.memory.subtype(s));
                                        }
                                    } else {
                                        match self.memory.type_(s) {
                                            LIGATURE_NODE => {
                                                f = InternalFontNumber(self.memory.type_(s + 1).0);
                                                self.line_breaker.disc_width[0] = self
                                                    .line_breaker
                                                    .disc_width[0]
                                                    + Scaled(
                                                        self
                                                            .fonts
                                                            .font_info[(self.fonts.width_base[f.index()]
                                                                + self
                                                                    .fonts
                                                                    .font_info[(self.fonts.char_base[f.index()]
                                                                        + self.memory.subtype(s + 1)) as usize]
                                                                    .qqqq_b0()) as usize]
                                                            .int(),
                                                    );
                                                if self.equivalents.pdf_adjust_spacing() > 1
                                                    && self
                                                        .pdf_fonts
                                                        .check_expand_pars(f, &mut self.line_breaker)?
                                                {
                                                    self.line_breaker.prev_char_p = s;
                                                    self.line_breaker.disc_width[6] = self
                                                        .line_breaker
                                                        .disc_width[6]
                                                        + self.char_stretch(f, self.memory.subtype(s + 1));
                                                    self.line_breaker.disc_width[7] = self
                                                        .line_breaker
                                                        .disc_width[7]
                                                        + self.char_shrink(f, self.memory.subtype(s + 1));
                                                }
                                            }
                                            HLIST_NODE | VLIST_NODE | RULE_NODE | KERN_NODE => {
                                                self.line_breaker.disc_width[0] = self
                                                    .line_breaker
                                                    .disc_width[0] + self.memory.width(s);
                                                if self.memory.type_(s) == KERN_NODE
                                                    && self.equivalents.pdf_adjust_spacing() > 1
                                                    && self.memory.subtype(s) == NORMAL
                                                {
                                                    self.line_breaker.disc_width[6] = self
                                                        .line_breaker
                                                        .disc_width[6] + self.kern_stretch(s);
                                                    self.line_breaker.disc_width[7] = self
                                                        .line_breaker
                                                        .disc_width[7] + self.kern_shrink(s);
                                                }
                                            }
                                            _ => {
                                                return Err(Exit::Confusion(StrNumber(1340)));
                                            }
                                        };
                                    };
                                    s = self.memory.link(s);
                                    if s == 0 {
                                        break;
                                    }
                                };
                                self.line_breaker.active_width[0] = self
                                    .line_breaker
                                    .active_width[0] + self.line_breaker.disc_width[0];
                                if self.equivalents.pdf_adjust_spacing() > 1 {
                                    self.line_breaker.active_width[6] = self
                                        .line_breaker
                                        .active_width[6] + self.line_breaker.disc_width[6];
                                    self.line_breaker.active_width[7] = self
                                        .line_breaker
                                        .active_width[7] + self.line_breaker.disc_width[7];
                                }
                                self.try_break(
                                    self.equivalents.hyphen_penalty(),
                                    HYPHENATED,
                                )?;
                                self.line_breaker.active_width[0] = self
                                    .line_breaker
                                    .active_width[0] - self.line_breaker.disc_width[0];
                                if self.equivalents.pdf_adjust_spacing() > 1 {
                                    self.line_breaker.active_width[6] = self
                                        .line_breaker
                                        .active_width[6] - self.line_breaker.disc_width[6];
                                    self.line_breaker.active_width[7] = self
                                        .line_breaker
                                        .active_width[7] - self.line_breaker.disc_width[7];
                                }
                            };
                            r = Pointer(self.memory.subtype(self.line_breaker.cur_p));
                            s = self.memory.link(self.line_breaker.cur_p);
                            while r > 0 {
                                if self.memory.is_char_node(s) {
                                    f = InternalFontNumber(self.memory.type_(s).0);
                                    self.line_breaker
                                        .set_act_width(
                                            self.line_breaker.act_width()
                                                + Scaled(
                                                    self
                                                        .fonts
                                                        .font_info[(self.fonts.width_base[f.index()]
                                                            + self
                                                                .fonts
                                                                .font_info[(self.fonts.char_base[f.index()]
                                                                    + self.memory.subtype(s)) as usize]
                                                                .qqqq_b0()) as usize]
                                                        .int(),
                                                ),
                                        );
                                    if self.equivalents.pdf_adjust_spacing() > 1
                                        && self
                                            .pdf_fonts
                                            .check_expand_pars(f, &mut self.line_breaker)?
                                    {
                                        self.line_breaker.prev_char_p = s;
                                        self.line_breaker.active_width[6] = self
                                            .line_breaker
                                            .active_width[6]
                                            + self.char_stretch(f, self.memory.subtype(s));
                                        self.line_breaker.active_width[7] = self
                                            .line_breaker
                                            .active_width[7]
                                            + self.char_shrink(f, self.memory.subtype(s));
                                    }
                                } else {
                                    match self.memory.type_(s) {
                                        LIGATURE_NODE => {
                                            f = InternalFontNumber(self.memory.type_(s + 1).0);
                                            self.line_breaker
                                                .set_act_width(
                                                    self.line_breaker.act_width()
                                                        + Scaled(
                                                            self
                                                                .fonts
                                                                .font_info[(self.fonts.width_base[f.index()]
                                                                    + self
                                                                        .fonts
                                                                        .font_info[(self.fonts.char_base[f.index()]
                                                                            + self.memory.subtype(s + 1)) as usize]
                                                                        .qqqq_b0()) as usize]
                                                                .int(),
                                                        ),
                                                );
                                            if self.equivalents.pdf_adjust_spacing() > 1
                                                && self
                                                    .pdf_fonts
                                                    .check_expand_pars(f, &mut self.line_breaker)?
                                            {
                                                self.line_breaker.prev_char_p = s;
                                                self.line_breaker.active_width[6] = self
                                                    .line_breaker
                                                    .active_width[6]
                                                    + self.char_stretch(f, self.memory.subtype(s + 1));
                                                self.line_breaker.active_width[7] = self
                                                    .line_breaker
                                                    .active_width[7]
                                                    + self.char_shrink(f, self.memory.subtype(s + 1));
                                            }
                                        }
                                        HLIST_NODE | VLIST_NODE | RULE_NODE | KERN_NODE => {
                                            self.line_breaker
                                                .set_act_width(
                                                    self.line_breaker.act_width() + self.memory.width(s),
                                                );
                                            if self.memory.type_(s) == KERN_NODE
                                                && self.equivalents.pdf_adjust_spacing() > 1
                                                && self.memory.subtype(s) == NORMAL
                                            {
                                                self.line_breaker.active_width[6] = self
                                                    .line_breaker
                                                    .active_width[6] + self.kern_stretch(s);
                                                self.line_breaker.active_width[7] = self
                                                    .line_breaker
                                                    .active_width[7] + self.kern_shrink(s);
                                            }
                                        }
                                        _ => {
                                            return Err(Exit::Confusion(StrNumber(1341)));
                                        }
                                    };
                                };
                                r -= 1;
                                s = self.memory.link(s);
                            }
                            self.line_breaker.prev_p = self.line_breaker.cur_p;
                            self.line_breaker.cur_p = s;
                            break 'l35;
                        }
                        MATH_NODE => {
                            if self.memory.subtype(self.line_breaker.cur_p) < L_CODE {
                                self.line_breaker.auto_breaking = odd(
                                    self.memory.subtype(self.line_breaker.cur_p),
                                );
                            }
                            if !self
                                .memory
                                .is_char_node(self.memory.link(self.line_breaker.cur_p))
                                && self.line_breaker.auto_breaking
                            {
                                if self
                                    .memory
                                    .type_(self.memory.link(self.line_breaker.cur_p))
                                    == GLUE_NODE
                                {
                                    self.try_break(0, UNHYPHENATED)?;
                                }
                            }
                            self.line_breaker
                                .set_act_width(
                                    self.line_breaker.act_width()
                                        + self.memory.width(self.line_breaker.cur_p),
                                );
                        }
                        PENALTY_NODE => {
                            self.try_break(
                                self.memory.penalty(self.line_breaker.cur_p),
                                UNHYPHENATED,
                            )?;
                        }
                        MARK_NODE | INS_NODE | ADJUST_NODE => {}
                        _ => {
                            return Err(Exit::Confusion(StrNumber(1339)));
                        }
                    };
                    self.line_breaker.prev_p = self.line_breaker.cur_p;
                    self.line_breaker.cur_p = self.memory.link(self.line_breaker.cur_p);
                };
            }
            if self.line_breaker.cur_p == 0 {
                self.try_break(EJECT_PENALTY, HYPHENATED)?;
                if self.memory.link(Pointer(4999992)) != 4999992 {
                    r = self.memory.link(Pointer(4999992));
                    self.line_breaker.fewest_demerits = 1073741823;
                    loop {
                        if self.memory.type_(r) != DELTA_NODE {
                            if self.memory.total_demerits(r)
                                < self.line_breaker.fewest_demerits
                            {
                                self.line_breaker.fewest_demerits = self
                                    .memory
                                    .total_demerits(r);
                                self.line_breaker.best_bet = r;
                            }
                        }
                        r = self.memory.link(r);
                        if r == 4999992 {
                            break;
                        }
                    };
                    self.line_breaker.best_line = self
                        .memory
                        .llink(self.line_breaker.best_bet)
                        .0;
                    if self.equivalents.looseness() == 0 {
                        break 'l30;
                    }
                    r = self.memory.link(Pointer(4999992));
                    self.line_breaker.actual_looseness = 0;
                    loop {
                        if self.memory.type_(r) != DELTA_NODE {
                            self.line_breaker.line_diff = (self.memory.llink(r)
                                - self.line_breaker.best_line)
                                .0;
                            if self.line_breaker.line_diff
                                < self.line_breaker.actual_looseness
                                && self.equivalents.looseness()
                                    <= self.line_breaker.line_diff
                                || self.line_breaker.line_diff
                                    > self.line_breaker.actual_looseness
                                    && self.equivalents.looseness()
                                        >= self.line_breaker.line_diff
                            {
                                self.line_breaker.best_bet = r;
                                self.line_breaker.actual_looseness = self
                                    .line_breaker
                                    .line_diff;
                                self.line_breaker.fewest_demerits = self
                                    .memory
                                    .total_demerits(r);
                            } else if self.line_breaker.line_diff
                                == self.line_breaker.actual_looseness
                                && self.memory.total_demerits(r)
                                    < self.line_breaker.fewest_demerits
                            {
                                self.line_breaker.best_bet = r;
                                self.line_breaker.fewest_demerits = self
                                    .memory
                                    .total_demerits(r);
                            }
                        }
                        r = self.memory.link(r);
                        if r == 4999992 {
                            break;
                        }
                    };
                    self.line_breaker.best_line = self
                        .memory
                        .llink(self.line_breaker.best_bet)
                        .0;
                    if self.line_breaker.actual_looseness == self.equivalents.looseness()
                        || self.line_breaker.final_pass
                    {
                        break 'l30;
                    }
                }
            }
            q = self.memory.link(Pointer(4999992));
            while q != 4999992 {
                self.line_breaker.cur_p = self.memory.link(q);
                if self.memory.type_(q) == DELTA_NODE {
                    self.memory.free_node(q, DELTA_NODE_SIZE);
                } else {
                    self.memory.free_node(q, self.etex.active_node_size);
                };
                q = self.line_breaker.cur_p;
            }
            q = self.line_breaker.passive;
            while q != 0 {
                self.line_breaker.cur_p = self.memory.link(q);
                self.memory.free_node(q, PASSIVE_NODE_SIZE);
                q = self.line_breaker.cur_p;
            }
            if !self.line_breaker.second_pass {
                if self.equivalents.tracing_paragraphs() > 0 {
                    self.printer
                        .print_nl(
                            StrNumber(1337),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                }
                self.line_breaker.threshold = self.equivalents.tolerance();
                self.line_breaker.second_pass = true;
                self.line_breaker.final_pass = self.equivalents.emergency_stretch() <= 0;
            } else {
                if self.equivalents.tracing_paragraphs() > 0 {
                    self.printer
                        .print_nl(
                            StrNumber(1338),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                }
                self.line_breaker.background[1] = self.line_breaker.background[1]
                    + self.equivalents.emergency_stretch();
                self.line_breaker.final_pass = true;
            };
        };
        if self.equivalents.tracing_paragraphs() > 0 {
            self.equivalents.end_diagnostic(true, &mut self.printer, &mut self.strings);
            self.normalize_selector()?;
        }
        if self.etex.do_last_line_fit {
            if self.memory.active_short(self.line_breaker.best_bet) == 0 {
                self.etex.do_last_line_fit = false;
            } else {
                q = self.new_spec(self.memory.llink(self.etex.last_line_fill))?;
                self.memory.delete_glue_ref(self.memory.llink(self.etex.last_line_fill));
                self.memory
                    .set_width(
                        q,
                        self.memory.width(q)
                            + self.memory.active_short(self.line_breaker.best_bet)
                            - self.memory.active_glue(self.line_breaker.best_bet),
                    );
                self.memory.set_stretch(q, Scaled(0));
                self.memory.set_llink(self.etex.last_line_fill, q);
            };
        }
        self.post_line_break(d)?;
        q = self.memory.link(Pointer(4999992));
        while q != 4999992 {
            self.line_breaker.cur_p = self.memory.link(q);
            if self.memory.type_(q) == DELTA_NODE {
                self.memory.free_node(q, DELTA_NODE_SIZE);
            } else {
                self.memory.free_node(q, self.etex.active_node_size);
            };
            q = self.line_breaker.cur_p;
        }
        q = self.line_breaker.passive;
        while q != 0 {
            self.line_breaker.cur_p = self.memory.link(q);
            self.memory.free_node(q, PASSIVE_NODE_SIZE);
            q = self.line_breaker.cur_p;
        }
        self.packing.pack_begin_line = 0;
        Ok(())
    }

    /// The total number of lines that will be set by `post_line_break`
    /// is `best_line-prev_graf-1`. The last breakpoint is specified by
    /// `break_node(best_bet)`, and this passive node points to the other breakpoints
    /// via the `prev_break` links. The finishing-up phase starts by linking the
    /// relevant passive nodes in forward order, changing `prev_break` to
    /// `next_break`. (The `next_break` fields actually reside in the same memory
    /// space as the `prev_break` fields did, but we give them a new name because
    /// of their new significance.) Then the lines are justified, one by one.
    ///
    /// §1060
    pub fn post_line_break(&mut self, mut d: bool) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut k: Pointer = Pointer(0);
        let mut w: Scaled = Scaled(0);
        let mut glue_break: bool = false;
        let mut ptmp: Pointer = Pointer(0);
        let mut disc_break: bool = false;
        let mut post_disc_break: bool = false;
        let mut cur_width: Scaled = Scaled(0);
        let mut cur_indent: Scaled = Scaled(0);
        let mut t: i32 = 0;
        let mut pen: i32 = 0;
        let mut cur_line: i32 = 0;
        let mut lr_ptr: Pointer = Pointer(0);
        lr_ptr = self.modes.lr_save();
        q = self.memory.rlink(self.line_breaker.best_bet);
        self.line_breaker.cur_p = Pointer(0);
        loop {
            r = q;
            q = self.memory.llink(q);
            self.memory.set_llink(r, self.line_breaker.cur_p);
            self.line_breaker.cur_p = r;
            if q == 0 {
                break;
            }
        };
        cur_line = self.modes.prev_graf() + 1;
        loop {
            'l30: {
                if self.equivalents.texxet_en() {
                    q = self.memory.link(Pointer(4999996));
                    if lr_ptr != 0 {
                        self.memory.temp_ptr = lr_ptr;
                        r = q;
                        loop {
                            s = self
                                .new_math(
                                    Scaled(0),
                                    self.memory.info(self.memory.temp_ptr) - 1,
                                )?;
                            self.memory.set_link(s, r);
                            r = s;
                            self.memory.temp_ptr = self
                                .memory
                                .link(self.memory.temp_ptr);
                            if self.memory.temp_ptr == 0 {
                                break;
                            }
                        };
                        self.memory.set_link(Pointer(4999996), r);
                    }
                    while q != self.memory.rlink(self.line_breaker.cur_p) {
                        if !self.memory.is_char_node(q) {
                            if self.memory.type_(q) == MATH_NODE {
                                if odd(self.memory.subtype(q)) {
                                    if lr_ptr != 0 {
                                        if self.memory.info(lr_ptr) == self.memory.end_lr_type(q) {
                                            self.memory.temp_ptr = lr_ptr;
                                            lr_ptr = self.memory.link(self.memory.temp_ptr);
                                            self.memory
                                                .set_link(self.memory.temp_ptr, self.memory.avail);
                                            self.memory.avail = self.memory.temp_ptr;
                                            self.memory.dyn_used -= 1;
                                        }
                                    }
                                } else {
                                    self.memory.temp_ptr = self.get_avail()?;
                                    self.memory
                                        .set_info(self.memory.temp_ptr, self.memory.end_lr_type(q));
                                    self.memory.set_link(self.memory.temp_ptr, lr_ptr);
                                    lr_ptr = self.memory.temp_ptr;
                                };
                            }
                        }
                        q = self.memory.link(q);
                    }
                }
                q = self.memory.rlink(self.line_breaker.cur_p);
                disc_break = false;
                post_disc_break = false;
                glue_break = false;
                if q != 0 {
                    if self.memory.type_(q) == GLUE_NODE {
                        self.memory.delete_glue_ref(self.memory.llink(q));
                        self.memory.set_llink(q, self.equivalents.right_skip());
                        self.memory.set_subtype(q, 9);
                        self.memory
                            .set_glue_ref_count(
                                self.equivalents.right_skip(),
                                self.memory.glue_ref_count(self.equivalents.right_skip())
                                    + 1,
                            );
                        glue_break = true;
                        break 'l30;
                    } else if self.memory.type_(q) == DISC_NODE {
                        t = self.memory.subtype(q);
                        if t == 0 {
                            r = self.memory.link(q);
                        } else {
                            r = q;
                            while t > 1 {
                                r = self.memory.link(r);
                                t -= 1;
                            }
                            s = self.memory.link(r);
                            r = self.memory.link(s);
                            self.memory.set_link(s, Pointer(0));
                            self.memory.flush_node_list(self.memory.link(q))?;
                            self.memory.set_subtype(q, 0);
                        };
                        if self.memory.rlink(q) != 0 {
                            s = self.memory.rlink(q);
                            while self.memory.link(s) != 0 {
                                s = self.memory.link(s);
                            }
                            self.memory.set_link(s, r);
                            r = self.memory.rlink(q);
                            self.memory.set_rlink(q, Pointer(0));
                            post_disc_break = true;
                        }
                        if self.memory.llink(q) != 0 {
                            s = self.memory.llink(q);
                            self.memory.set_link(q, s);
                            while self.memory.link(s) != 0 {
                                s = self.memory.link(s);
                            }
                            self.memory.set_llink(q, Pointer(0));
                            q = s;
                        }
                        self.memory.set_link(q, r);
                        disc_break = true;
                    } else if self.memory.type_(q) == KERN_NODE {
                        self.memory.set_width(q, Scaled(0));
                    } else if self.memory.type_(q) == MATH_NODE {
                        self.memory.set_width(q, Scaled(0));
                        if self.equivalents.texxet_en() {
                            if odd(self.memory.subtype(q)) {
                                if lr_ptr != 0 {
                                    if self.memory.info(lr_ptr) == self.memory.end_lr_type(q) {
                                        self.memory.temp_ptr = lr_ptr;
                                        lr_ptr = self.memory.link(self.memory.temp_ptr);
                                        self.memory
                                            .set_link(self.memory.temp_ptr, self.memory.avail);
                                        self.memory.avail = self.memory.temp_ptr;
                                        self.memory.dyn_used -= 1;
                                    }
                                }
                            } else {
                                self.memory.temp_ptr = self.get_avail()?;
                                self.memory
                                    .set_info(self.memory.temp_ptr, self.memory.end_lr_type(q));
                                self.memory.set_link(self.memory.temp_ptr, lr_ptr);
                                lr_ptr = self.memory.temp_ptr;
                            };
                        }
                    }
                } else {
                    q = Pointer(4999996);
                    while self.memory.link(q) != 0 {
                        q = self.memory.link(q);
                    }
                };
            };
            if self.equivalents.pdf_protrude_chars() > 0 {
                if disc_break
                    && (self.memory.is_char_node(q) || self.memory.type_(q) != DISC_NODE)
                {
                    p = q;
                    ptmp = p;
                } else {
                    p = self
                        .memory
                        .prev_rightmost(self.memory.link(Pointer(4999996)), q);
                    ptmp = p;
                    p = self
                        .packing
                        .find_protchar_right(
                            self.memory.link(Pointer(4999996)),
                            p,
                            &mut self.memory,
                        )?;
                };
                w = self.char_pw(p, 1);
                if w != 0 {
                    k = self.new_margin_kern(-w, self.packing.last_rightmost_char, 1)?;
                    self.memory.set_link(k, self.memory.link(ptmp));
                    self.memory.set_link(ptmp, k);
                    if ptmp == q {
                        q = self.memory.link(q);
                    }
                }
            }
            if !glue_break {
                r = self.new_param_glue(RIGHT_SKIP_CODE)?;
                self.memory.set_link(r, self.memory.link(q));
                self.memory.set_link(q, r);
                q = r;
            }
            if self.equivalents.texxet_en() {
                if lr_ptr != 0 {
                    s = Pointer(4999996);
                    r = self.memory.link(s);
                    while r != q {
                        s = r;
                        r = self.memory.link(s);
                    }
                    r = lr_ptr;
                    while r != 0 {
                        self.memory.temp_ptr = self
                            .new_math(Scaled(0), self.memory.info(r))?;
                        self.memory.set_link(s, self.memory.temp_ptr);
                        s = self.memory.temp_ptr;
                        r = self.memory.link(r);
                    }
                    self.memory.set_link(s, q);
                }
            }
            r = self.memory.link(q);
            self.memory.set_link(q, Pointer(0));
            q = self.memory.link(Pointer(4999996));
            self.memory.set_link(Pointer(4999996), r);
            if self.equivalents.pdf_protrude_chars() > 0 {
                p = q;
                p = self.packing.find_protchar_left(p, false, &mut self.memory)?;
                w = self.char_pw(p, 0);
                if w != 0 {
                    k = self.new_margin_kern(-w, self.packing.last_leftmost_char, 0)?;
                    self.memory.set_link(k, q);
                    q = k;
                }
            }
            if self.equivalents.left_skip() != MEM_BOT {
                r = self.new_param_glue(LEFT_SKIP_CODE)?;
                self.memory.set_link(r, q);
                q = r;
            }
            if cur_line > self.line_breaker.last_special_line {
                cur_width = self.line_breaker.second_width;
                cur_indent = self.line_breaker.second_indent;
            } else if self.equivalents.par_shape_ptr() == 0 {
                cur_width = self.line_breaker.first_width;
                cur_indent = self.line_breaker.first_indent;
            } else {
                cur_width = Scaled(
                    self
                        .memory
                        .mem[(self.equivalents.par_shape_ptr() + 2 * cur_line).index()]
                        .int(),
                );
                cur_indent = Scaled(
                    self
                        .memory
                        .mem[(self.equivalents.par_shape_ptr() + 2 * cur_line - 1)
                            .index()]
                        .int(),
                );
            };
            self.packing.adjust_tail = Pointer(4999994);
            self.packing.pre_adjust_tail = Pointer(4999985);
            if self.equivalents.pdf_adjust_spacing() > 0 {
                self.line_breaker.just_box = self.hpack(q, cur_width, 2)?;
            } else {
                self.line_breaker.just_box = self.hpack(q, cur_width, EXACTLY)?;
            };
            self.memory.set_shift_amount(self.line_breaker.just_box, cur_indent);
            if self.equivalents.pdf_each_line_height()
                != self.equivalents.pdf_ignored_dimen()
            {
                self.memory
                    .set_height(
                        self.line_breaker.just_box,
                        Scaled(self.equivalents.pdf_each_line_height()),
                    );
            }
            if self.equivalents.pdf_each_line_depth()
                != self.equivalents.pdf_ignored_dimen()
            {
                self.memory
                    .set_depth(
                        self.line_breaker.just_box,
                        Scaled(self.equivalents.pdf_each_line_depth()),
                    );
            }
            if self.equivalents.pdf_first_line_height()
                != self.equivalents.pdf_ignored_dimen()
                && cur_line == self.modes.prev_graf() + 1
            {
                self.memory
                    .set_height(
                        self.line_breaker.just_box,
                        Scaled(self.equivalents.pdf_first_line_height()),
                    );
            }
            if self.equivalents.pdf_last_line_depth()
                != self.equivalents.pdf_ignored_dimen()
                && cur_line + 1 == self.line_breaker.best_line
            {
                self.memory
                    .set_depth(
                        self.line_breaker.just_box,
                        Scaled(self.equivalents.pdf_last_line_depth()),
                    );
            }
            if 4999985 != self.packing.pre_adjust_tail {
                self.memory
                    .set_link(self.modes.tail(), self.memory.link(Pointer(4999985)));
                self.modes.set_tail(self.packing.pre_adjust_tail);
            }
            self.packing.pre_adjust_tail = Pointer(0);
            self.append_to_vlist(self.line_breaker.just_box)?;
            if 4999994 != self.packing.adjust_tail {
                self.memory
                    .set_link(self.modes.tail(), self.memory.link(Pointer(4999994)));
                self.modes.set_tail(self.packing.adjust_tail);
            }
            self.packing.adjust_tail = Pointer(0);
            if cur_line + 1 != self.line_breaker.best_line {
                q = Pointer(self.equivalents.inter_line_penalties_ptr());
                if q != 0 {
                    r = Pointer(cur_line);
                    if r.0 > self.memory.penalty(q) {
                        r = Pointer(self.memory.penalty(q));
                    }
                    pen = self.memory.penalty(Pointer(q.0 + r.0));
                } else {
                    pen = self.equivalents.inter_line_penalty();
                };
                q = Pointer(self.equivalents.club_penalties_ptr());
                if q != 0 {
                    r = Pointer(cur_line - self.modes.prev_graf());
                    if r.0 > self.memory.penalty(q) {
                        r = Pointer(self.memory.penalty(q));
                    }
                    pen += self.memory.penalty(Pointer(q.0 + r.0));
                } else if cur_line == self.modes.prev_graf() + 1 {
                    pen += self.equivalents.club_penalty();
                }
                if d {
                    q = Pointer(self.equivalents.display_widow_penalties_ptr());
                } else {
                    q = Pointer(self.equivalents.widow_penalties_ptr());
                };
                if q != 0 {
                    r = Pointer(self.line_breaker.best_line - cur_line - 1);
                    if r.0 > self.memory.penalty(q) {
                        r = Pointer(self.memory.penalty(q));
                    }
                    pen += self.memory.penalty(Pointer(q.0 + r.0));
                } else if cur_line + 2 == self.line_breaker.best_line {
                    if d {
                        pen += self.equivalents.display_widow_penalty();
                    } else {
                        pen += self.equivalents.widow_penalty();
                    };
                }
                if disc_break {
                    pen += self.equivalents.broken_penalty();
                }
                if pen != 0 {
                    r = self.new_penalty(pen)?;
                    self.memory.set_link(self.modes.tail(), r);
                    self.modes.set_tail(r);
                }
            }
            cur_line += 1;
            self.line_breaker.cur_p = self.memory.llink(self.line_breaker.cur_p);
            if self.line_breaker.cur_p != 0 {
                if !post_disc_break {
                    r = Pointer(4999996);
                    'l31: loop {
                        q = self.memory.link(r);
                        if q == self.memory.rlink(self.line_breaker.cur_p) {
                            break 'l31;
                        }
                        if self.memory.is_char_node(q) {
                            break 'l31;
                        }
                        if self.memory.non_discardable(q) {
                            break 'l31;
                        }
                        if self.memory.type_(q) == KERN_NODE {
                            if self.memory.subtype(q) != EXPLICIT {
                                break 'l31;
                            }
                        }
                        r = q;
                        if self.memory.type_(q) == MATH_NODE {
                            if self.equivalents.texxet_en() {
                                if odd(self.memory.subtype(q)) {
                                    if lr_ptr != 0 {
                                        if self.memory.info(lr_ptr) == self.memory.end_lr_type(q) {
                                            self.memory.temp_ptr = lr_ptr;
                                            lr_ptr = self.memory.link(self.memory.temp_ptr);
                                            self.memory
                                                .set_link(self.memory.temp_ptr, self.memory.avail);
                                            self.memory.avail = self.memory.temp_ptr;
                                            self.memory.dyn_used -= 1;
                                        }
                                    }
                                } else {
                                    self.memory.temp_ptr = self.get_avail()?;
                                    self.memory
                                        .set_info(self.memory.temp_ptr, self.memory.end_lr_type(q));
                                    self.memory.set_link(self.memory.temp_ptr, lr_ptr);
                                    lr_ptr = self.memory.temp_ptr;
                                };
                            }
                        }
                    };
                    if r != 4999996 {
                        self.memory.set_link(r, Pointer(0));
                        self.memory.flush_node_list(self.memory.link(Pointer(4999996)))?;
                        self.memory.set_link(Pointer(4999996), q);
                    }
                }
            }
            if self.line_breaker.cur_p == 0 {
                break;
            }
        };
        if cur_line != self.line_breaker.best_line
            || self.memory.link(Pointer(4999996)) != 0
        {
            return Err(Exit::Confusion(StrNumber(1342)));
        }
        self.modes.set_prev_graf(self.line_breaker.best_line - 1);
        self.modes.set_lr_save(lr_ptr);
        Ok(())
    }
}
