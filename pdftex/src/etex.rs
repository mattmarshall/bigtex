//! The extended features of e-TeX.
//!
//! Methods of [`Tex`]:
//!
//! - [`print_sa_num`](crate::Tex::print_sa_num): Print register number.
//! - [`print_group`](crate::Tex::print_group): The `print_group` procedure prints the current level of grouping and the name corresponding to `cur_group`.
//! - [`group_trace`](crate::Tex::group_trace): The `group_trace` procedure is called when a new level of grouping begins (`e=false`) or ends (`e=true`) with `saved(-1)` containing the line number.
//! - [`pseudo_input`](crate::Tex::pseudo_input): Inputs the next line or returns `false`.
//! - [`group_warning`](crate::Tex::group_warning): When a group ends that was apparently entered in a different input file, the `group_warning` procedure is invoked in order to update the `grp_stack`.
//! - [`if_warning`](crate::Tex::if_warning): When a conditional ends that was apparently started in a different input file, the `if_warning` procedure is invoked in order to update the `if_stack`.
//! - [`file_warning`](crate::Tex::file_warning): Conversely, the `file_warning` procedure is invoked when a file ends and some groups entered or conditionals started while reading from that file are still incomplete.
//! - [`show_sa`](crate::Tex::show_sa): Here is a procedure that displays the contents of an array element symbolically.
//! - [`sa_save`](crate::Tex::sa_save): Saves value of `p`.
//! - [`sa_def`](crate::Tex::sa_def): New data for sparse array elements.
//! - [`sa_w_def`](crate::Tex::sa_w_def)
//! - [`gsa_def`](crate::Tex::gsa_def): Global `sa_def`.
//! - [`gsa_w_def`](crate::Tex::gsa_w_def): Global `sa_w_def`.
//! - [`sa_restore`](crate::Tex::sa_restore): The `sa_restore` procedure restores the sparse array entries pointed at by `sa_chain`.
//! - [`new_index`](crate::Tex::new_index): There are seven almost identical doubly linked trees, one for the sparse array of the up to 32512 additional registers of each kind and one for the sparse array of the up to 32767 additional mark classes.
//! - [`find_sa_element`](crate::Tex::find_sa_element): Sets `cur_val` to sparse array element location or `null`.
//! - [`scan_register_num`](crate::Tex::scan_register_num)
//! - [`get_x_or_protected`](crate::Tex::get_x_or_protected): Sets `cur_cmd`, `cur_chr`, `cur_tok`, and expands non-protected macros.
//! - [`scan_expr`](crate::Tex::scan_expr): Scans and evaluates an expression.
//! - [`scan_normal_glue`](crate::Tex::scan_normal_glue): Here we declare two trivial procedures in order to avoid mutually recursive procedures with parameters.
//! - [`scan_mu_glue`](crate::Tex::scan_mu_glue)
//! - [`scan_general_text`](crate::Tex::scan_general_text): The token list (balanced text) created by `scan_general_text` begins at `link(temp_head)` and ends at `cur_val`.  (If `cur_val=temp_head`, the list is empty.)
//! - [`pseudo_start`](crate::Tex::pseudo_start)
//! - [`new_edge`](crate::Tex::new_edge): Create an edge node.
//! - [`reverse`](crate::Tex::reverse): The `reverse` function defined here is responsible to reverse the nodes of an hlist (segment).
//! - [`etex_enabled`](crate::Tex::etex_enabled): The `eTeX_enabled` function simply returns its first argument as result.
//! - [`show_save_groups`](crate::Tex::show_save_groups): The modifications of TeX required for the display produced by the `show_save_groups` procedure were first discussed by Donald E.
//! - [`just_copy`](crate::Tex::just_copy): When calculating the natural width, `w`, of the final line preceding the display, we may have to copy all or part of its hlist.
//! - [`just_reverse`](crate::Tex::just_reverse)
//! - [`app_display`](crate::Tex::app_display): The `app_display` procedure used to append the displayed equation and/or equation number to the current vertical list has three parameters:  the prototype box, the hbox to be appended, and the displacement of the hbox in the display line.
//!
//! # The extended features of e-TeX
//!
//! Part 53a of the book, §1655 to §1873.
//!
//! ## §1655
//!
//! The program has two modes of operation:  (1) In TeX compatibility mode
//! it fully deserves the name TeX and there are neither extended features
//! nor additional primitive commands.  There are, however, a few
//! modifications that would be legitimate in any implementation of TeX such as, e.g., preventing inadequate results of the glue to `DVI`
//! unit conversion during [`ship_out`].  (2) In extended mode there are
//! additional primitive commands and the extended features of e-TeX are
//! available.
//!
//! The distinction between these two modes of operation initially takes
//! place when a ‘virgin’ `eINITEX` starts without reading a format file.
//! Later on the values of all e-TeX state variables are inherited when
//! `eVIRTEX` (or `eINITEX`) reads a format file.
//!
//! The code below is designed to work for cases where ‘`init…tini`’
//! is a run-time switch.
//!
//! ## §1656
//!
//! The e-TeX features available in extended mode are grouped into two
//! categories:  (1) Some of them are permanently enabled and have no
//! semantic effect as long as none of the additional primitives are
//! executed.  (2) The remaining e-TeX features are optional and can be
//! individually enabled and disabled.  For each optional feature there is
//! an e-TeX state variable named `\...state`; the feature is enabled,
//! resp. disabled by assigning a positive, resp. non-positive value to
//! that integer.
//!
//! ## §1664
//!
//! First we implement the additional e-TeX parameters in the table of
//! equivalents.
//!
//! ## §1667
//!
//! In order to handle `\everyeof` we need an array [`eof_seen`] of
//! boolean variables.
//!
//! ## §1670
//!
//! The `\currentgrouplevel` and `\currentgrouptype` commands return
//! the current level of grouping and the type of the current group
//! respectively.
//!
//! ## §1673
//!
//! The `\currentiflevel`, `\currentiftype`, and
//! `\currentifbranch` commands return the current level of conditionals
//! and the type and branch of the current conditional.
//!
//! ## §1676
//!
//! The `\fontcharwd`, `\fontcharht`, `\fontchardp`, and
//! `\fontcharic` commands return information about a character in a
//! font.
//!
//! ## §1679
//!
//! The `\parshapedimen`, `\parshapeindent`, and `\parshapelength`
//! commands return the indent and length parameters of the current
//! `\parshape` specification.
//!
//! ## §1682
//!
//! The `\showgroups` command displays all currently active grouping
//! levels.
//!
//! ## §1689
//!
//! The [`scan_general_text`] procedure is much like [`scan_toks(false,false)`],
//! but will be invoked via [`expand`], i.e., recursively.
//!
//! ## §1691
//!
//! The `\showtokens` command displays a token list.
//!
//! ## §1693
//!
//! The `\unexpanded` primitive prevents expansion of tokens much as
//! the result from `\the` applied to a token variable.  The
//! `\detokenize` primitive converts a token list into a list of
//! character tokens much as if the token list were written to a file.  We
//! use the fact that the command modifiers for `\unexpanded` and
//! `\detokenize` are odd whereas those for `\the` and `\showthe`
//! are even.
//!
//! ## §1696
//!
//! The `\showifs` command displays all currently active conditionals.
//!
//! ## §1699
//!
//! The `\interactionmode` primitive allows to query and set the
//! interaction mode.
//!
//! ## §1704
//!
//! The `middle` feature of e-TeX allows one ore several `\middle`
//! delimiters to appear between `\left` and `\right`.
//!
//! ## §1706
//!
//! In constructions such as
//!
//! ~~~text
//! \vbox{\halign{\.{#}\hfil\cr
//! {}\\hbox to \\hsize\{\cr
//! \hskip 25pt \\hskip 0pt plus 0.0001fil\cr
//! \hskip 25pt ...\cr
//! \hskip 25pt \\hfil\\penalty-200\\hfilneg\cr
//! \hskip 25pt ...\}\cr}}
//! ~~~
//!
//! the stretch components of `\hfil` and `\hfilneg` compensate; they may,
//! however, get modified in order to prevent arithmetic overflow during
//! [`hlist_out`] when each of them is multiplied by a large [`glue_set`] value.
//!
//! ~~~text
//! Since this ``glue rounding'' depends on state variables |cur_g| and
//! |cur_glue| and \TeXXeT\ is supposed to emulate the behavior of \TeXeT\
//! (plus a suitable postprocessor) as close as possible the glue rounding
//! cannot be postponed until (segments of) an hlist has been reversed.
//! ~~~
//!
//! The code below is invoked after the effective width, [`rule_wd`], of a glue
//! node has been computed. The glue node is either converted into a kern node
//! or, for leaders, the glue specification is replaced by an equivalent rigid
//! one; the subtype of the glue node remains unchanged.
//!
//! ## §1707
//!
//! ~~~text
//! The optional |TeXXeT| feature of \eTeX\ contains the code for mixed
//! left-to-right and right-to-left typesetting.  This code is inspired by
//! but different from \TeXeT\ as presented by Donald~E. Knuth and Pierre
//! MacKay in {\sl TUGboat\/} {\bf 8}, 14--25, 1987.
//! ~~~
//!
//! ~~~text
//! In order to avoid confusion with \TeXeT\ the present implementation of
//! mixed direction typesetting is called \TeXXeT.  It differs from \TeXeT\
//! in several important aspects:  (1)~Right-to-left text is reversed
//! explicitly by the |ship_out| routine and is written to a normal \.{DVI}
//! file without any |begin_reflect| or |end_reflect| commands; (2)~a
//! |math_node| is (ab)used instead of a |whatsit_node| to record the
//! \.{\\beginL}, \.{\\endL}, \.{\\beginR}, and \.{\\endR} text direction
//! primitives in order to keep the influence on the line breaking algorithm
//! for pure left-to-right text as small as possible; (3)~right-to-left text
//! interrupted by a displayed equation is automatically resumed after that
//! equation; and (4)~the |valign| command code with a non-zero command
//! modifier is (ab)used for the text direction primitives.
//! ~~~
//!
//! Nevertheless there is a subtle difference between TeX and TeX--XeT that may influence the line breaking algorithm for pure left-to-right
//! text.  When a paragraph containing math mode material is broken into
//! lines TeX may generate lines where math mode material is not enclosed
//! by properly nested `\mathon` and `\mathoff` nodes.  Unboxing such
//! lines as part of a new paragraph may have the effect that hyphenation is
//! attempted for ‘words’ originating from math mode or that hyphenation is
//! inhibited for words originating from horizontal mode.
//!
//! In TeX--XeT additional `\beginM`, resp. `\endM` math nodes are
//! supplied at the start, resp. end of lines such that math mode material
//! inside a horizontal list always starts with either `\mathon` or
//! `\beginM` and ends with `\mathoff` or `\endM`.  These
//! additional nodes are transparent to operations such as `\unskip`,
//! `\lastpenalty`, or `\lastbox` but they do have the effect that
//! hyphenation is never attempted for ‘words’ originating from math mode
//! and is never inhibited for words originating from horizontal mode.
//!
//! ## §1711
//!
//! An hbox with subtype dlist will never be reversed, even when embedded
//! in right-to-left text.
//!
//! ## §1712
//!
//! A number of routines are based on a stack of one-word nodes whose
//! [`info`] fields contain `end_M_code`, `end_L_code`, or `end_R_code`.  The
//! top of the stack is pointed to by `LR_ptr`.
//!
//! When the stack manipulation macros of this section are used below,
//! variable `LR_ptr` might be the global variable declared here for [`hpack`]
//! and [`ship_out`], or might be local to [`post_line_break`].
//!
//! ## §1716
//!
//! We use the fact that `q` now points to the node with `\rightskip` glue.
//!
//! ## §1724
//!
//! Breaking a paragraph into lines while TeX--XeT is disabled may result
//! in lines with unpaired math nodes.  Such hlists are silently accepted
//! in the absence of text direction directives.
//!
//! ## §1728
//!
//! We detach the hlist, start a new one consisting of just one kern node,
//! append the reversed list, and set the width of the kern node.
//!
//! ## §1729
//!
//! We detach the remainder of the hlist, replace the math node by
//! an edge node, and append the reversed hlist segment to it; the tail of
//! the reversed segment is another edge node and the remainder of the
//! original list is attached to it.
//!
//! ## §1733
//!
//! Here we compute the effective width of a glue node as in [`hlist_out`].
//!
//! ## §1734
//!
//! A ligature node is replaced by a char node.
//!
//! ## §1735
//!
//! Math nodes in an inner reflected segment are modified, those at the
//! outer level are changed into kern nodes.
//!
//! ## §1736
//!
//! Finally we have found the end of the hlist segment to be reversed; the
//! final math node is released and the remaining list attached to the
//! edge node terminating the reversed segment.
//!
//! ## §1738
//!
//! Some special actions are required for displayed equation in paragraphs
//! with mixed direction texts.  First of all we have to set the text
//! direction preceding the display.
//!
//! ## §1741
//!
//! When the final line ends with R-text, the value `w` refers to the line
//! reflected with respect to the left edge of the enclosing vertical list.
//!
//! ## §1743
//!
//! In the presence of text direction directives we assume that any LR
//! problems have been fixed by the [`hpack`] routine.  If the final line
//! contains, however, text direction directives while TeX--XeT is disabled,
//! then we set `w:=max_dimen`.
//!
//! ## §1747
//!
//! The prototype box is an hlist node with the width, glue set, and shift
//! amount of [`just_box`], i.e., the last line preceding the display.  Its
//! hlist reflects the current `\leftskip` and `\rightskip`.
//!
//! ## §1748
//!
//! At the end of a displayed equation we retrieve the prototype box.
//!
//! ## §1752
//!
//! Here we construct the hlist for the display, starting with node `p`
//! and ending with node `q`. We also set `d` and `e` to the amount of
//! kerning to be added before and after the hlist (adjusted for the
//! prototype box).
//!
//! ## §1753
//!
//! In the presence of a prototype box we use its shift amount and width
//! to adjust the values of kerning and add these values to the glue nodes
//! inserted to cancel the `\leftskip` and `\rightskip`.  If there is
//! no prototype box (because the display is preceded by an empty
//! paragraph), or if the skip parameters are zero, we just add kerns.
//!
//! The `cancel_glue` macro creates and links a glue node that is, together
//! with another glue node, equivalent to a given amount of kerning.  We can
//! use `j` as temporary pointer, since all we need is `j<>null`.
//!
//! ## §1754
//!
//! The `scan_tokens` feature of e-TeX defines the `\scantokens`
//! primitive.
//!
//! ## §1757
//!
//! The global variable [`pseudo_files`] is used to maintain a stack of
//! pseudo files.  The [`info`] field of each pseudo file points to a linked
//! list of variable size nodes representing lines not yet processed: the
//! [`info`] field of the first word contains the size of this node, all the
//! following words contain ASCII codes.
//!
//! ## §1759
//!
//! The [`pseudo_start`] procedure initiates reading from a pseudo file.
//!
//! ## §1769
//!
//! Here we define the additional conditionals of e-TeX as well as the
//! `\unless` prefix.
//!
//! ## §1772
//!
//! The result of a boolean condition is reversed when the conditional is
//! preceded by `\unless`.
//!
//! ## §1773
//!
//! The conditional `\ifdefined` tests if a control sequence is
//! defined.
//!
//! We need to reset [`scanner_status`], since `\outer` control sequences
//! are allowed, but we might be scanning a macro definition or preamble.
//!
//! ## §1774
//!
//! The conditional `\ifcsname` is equivalent to `{\expandafter`
//! `}\expandafter` `\ifdefined` `\csname`, except that no new
//! control sequence will be entered into the hash table (once all tokens
//! preceding the mandatory `\endcsname` have been expanded).
//!
//! ## §1776
//!
//! The conditional `\iffontchar` tests the existence of a character in
//! a font.
//!
//! ## §1777
//!
//! The `protected` feature of e-TeX defines the `\protected` prefix
//! command for macro definitions.  Such macros are protected against
//! expansions when lists of expanded tokens are built, e.g., for `\edef`
//! or during `\write`.
//!
//! ## §1780
//!
//! A group entered (or a conditional started) in one file may end in a
//! different file.  Such slight anomalies, although perfectly legitimate,
//! may cause errors that are difficult to locate.  In order to be able to
//! give a warning message when such anomalies occur, e-TeX uses the
//! [`grp_stack`] and [`if_stack`] arrays to record the initial [`cur_boundary`]
//! and [`cond_ptr`] values for each input file.
//!
//! ## §1782
//!
//! This code scans the input stack in order to determine the type of the
//! current input file.
//!
//! ## §1785
//!
//! Here are the additional e-TeX primitives for expressions.
//!
//! ## §1787
//!
//! This code for reducing [`cur_val_level`] and/or negating the
//! result is similar to the one for all the other cases of
//! [`scan_something_internal`], with the difference that [`scan_expr`] has
//! already increased the reference count of a glue specification.
//!
//! ## §1790
//!
//! Evaluating an expression is a recursive process:  When the left
//! parenthesis of a subexpression is scanned we descend to the next level
//! of recursion; the previous level is resumed with the matching right
//! parenthesis.
//!
//! ## §1795
//!
//! Parenthesized subexpressions can be inside expressions, and this
//! nesting has a stack.  Seven local variables represent the top of the
//! expression stack:  `p` points to pushed-down entries, if any; `l`
//! specifies the type of expression currently being evaluated; `e` is the
//! expression so far and `r` is the state of its evaluation; `t` is the
//! term so far and `s` is the state of its evaluation; finally `n` is the
//! numerator for a combined multiplication and division, if any.
//!
//! ## §1797
//!
//! We want to make sure that each term and (intermediate) result is in
//! the proper range.  Integer values must not exceed `infinity`
//! (`2^31-1`) in absolute value, dimensions must not exceed `max_dimen`
//! (`2^30-1`).  We avoid the absolute value of an integer, because this
//! might fail for the value `-2^31` using 32-bit arithmetic.
//!
//! ## §1798
//!
//! Applying the factor `f` to the partial term `t` (with the operator
//! `s`) is delayed until the next operator `o` has been scanned.  Here we
//! handle the first factor of a partial term.  A glue spec has to be copied
//! unless the next operator is a right parenthesis; this allows us later on
//! to simply modify the glue components.
//!
//! ## §1799
//!
//! When a term `t` has been completed it is copied to, added to, or
//! subtracted from the expression `e`.
//!
//! ## §1801
//!
//! We know that `stretch_order(e)>normal` implies `stretch(e)<>0` and
//! `shrink_order(e)>normal` implies `shrink(e)<>0`.
//!
//! ## §1802
//!
//! If a multiplication is followed by a division, the two operations are
//! combined into a ‘scaling’ operation.  Otherwise the term `t` is
//! multiplied by the factor `f`.
//!
//! ## §1803
//!
//! Here we divide the term `t` by the factor `f`.
//!
//! ## §1805
//!
//! Here the term `t` is multiplied by the quotient `n/f`.
//!
//! ## §1807
//!
//! The loop here preserves the following invariant relations
//! between `f`, `x`, `n`, and `r`:
//! (i) `f+⌊(xn+(r+d))/d⌋=⌊x_0n_0/d+1/2⌋`;
//! (ii) `-d<=r<0<n<=x<d`, where `x_0`, `n_0` are the original values of `x`
//! and `n`.
//!
//! Notice that the computation specifies `(x-d)+x` instead of `(x+x)-d`,
//! because the latter could overflow.
//!
//! ## §1808
//!
//! The `\gluestretch`, `\glueshrink`, `\gluestretchorder`, and
//! `\glueshrinkorder` commands return the stretch and shrink components
//! and their orders of “infinity” of a glue specification.
//!
//! ## §1812
//!
//! The `\mutoglue` and `\gluetomu` commands convert “math” glue
//! into normal glue and vice versa; they allow to manipulate math glue with
//! `\gluestretch` etc.
//!
//! ## §1816
//!
//! e-TeX (in extended mode) supports 32768 (i.e., `2^15`) count,
//! dimen, skip, muskip, box, and token registers.  As in TeX the first
//! 256 registers of each kind are realized as arrays in the table of
//! equivalents; the additional registers are realized as tree structures
//! built from variable-size nodes with individual registers existing only
//! when needed.  Default values are used for nonexistent registers:  zero
//! for count and dimen values, `zero_glue` for glue (skip and muskip)
//! values, void for boxes, and `null` for token lists (and current marks
//! discussed below).
//!
//! Similarly there are 32768 mark classes; the command `\marks``n`
//! creates a mark node for a given mark class `0<=n<=32767` (where
//! `\marks0` is synonymous to `\mark`).  The page builder (actually
//! the [`fire_up`] routine) and the [`vsplit`] routine maintain the current
//! values of [`top_mark`], [`first_mark`], [`bot_mark`], [`split_first_mark`], and
//! [`split_bot_mark`] for each mark class.  They are accessed as
//! `\topmarks``n` etc., and `\topmarks0` is again synonymous to
//! `\topmark`.  As in TeX the five current marks for mark class zero
//! are realized as [`cur_mark`] array.  The additional current marks are
//! again realized as tree structure with individual mark classes existing
//! only when needed.
//!
//! ## §1817
//!
//! The [`scan_register_num`] procedure scans a register number that must
//! not exceed 255 in compatibility mode resp. 32767 in extended mode.
//!
//! ## §1823
//!
//! The roots of the seven trees for the additional registers and mark
//! classes are kept in the [`sa_root`] array.  The first six locations must
//! be dumped and undumped; the last one is also known as [`sa_mark`].
//!
//! ## §1827
//!
//! The array elements for registers are subject to grouping and have an
//! `sa_lev` field (quite analogous to [`eq_level`]) instead of `sa_used`.
//! Since saved values as well as shorthand definitions (created by e.g.,
//! `\countdef`) refer to the location of the respective array element,
//! we need a reference count that is kept in the [`sa_ref`] field.  An array
//! element can be deleted (together with all references to it) when its
//! [`sa_ref`] value is `null` and its value is the default value.
//!
//! Skip, muskip, box, and token registers use two word nodes, their values
//! are stored in the [`sa_ptr`] field.
//! Count and dimen registers use three word nodes, their
//! values are stored in the [`sa_int`] resp. [`sa_dim`] field in the third
//! word; the [`sa_ptr`] field is used under the name `sa_num` to store
//! the register number.  Mark classes use four word nodes.  The last three
//! words contain the five types of current marks
//!
//! ## §1831
//!
//! Here we compute the pointer to the current mark of type `t` and mark
//! class [`cur_val`].
//!
//! ## §1833
//!
//! At the start of the [`vsplit`] routine the existing `split_fist_mark`
//! and [`split_bot_mark`] are discarded.
//!
//! ## §1834
//!
//! We use again the fact that `split_first_mark=null` if and only if
//! `split_bot_mark=null`.
//!
//! ## §1835
//!
//! At the start of the [`fire_up`] routine the old [`top_mark`] and
//! [`first_mark`] are discarded, whereas the old [`bot_mark`] becomes the new
//! [`top_mark`].  An empty new [`top_mark`] token list is, however, discarded
//! as well in order that mark class nodes can eventually be released.  We
//! use again the fact that `bot_mark<>null` implies `first_mark<>null`; it
//! also knows that `bot_mark=null` implies `top_mark=first_mark=null`.
//!
//! ## §1838
//!
//! Here we use the fact that the five current mark pointers in a mark
//! class node occupy the same locations as the the first five pointers of
//! an index node.  For systems using a run-time switch to distinguish
//! between `VIRTEX` and `INITEX`, the codewords ‘`init…tini`’
//! surrounding the following piece of code should be removed.
//!
//! ## §1839
//!
//! The command code [`register`] is used for ‘`\count`’, ‘`\dimen`’,
//! etc., as well as for references to sparse array elements defined by
//! ‘`\countdef`’, etc.
//!
//! ## §1840
//!
//! Similarly the command code [`toks_register`] is used for ‘`\toks`’ as
//! well as for references to sparse array elements defined by
//! ‘`\toksdef`’.
//!
//! ## §1841
//!
//! When a shorthand definition for an element of one of the sparse arrays
//! is destroyed, we must reduce the reference count.
//!
//! ## §1842
//!
//! The task to maintain (change, save, and restore) register values is
//! essentially the same when the register is realized as sparse array
//! element or entry in [`eqtb`].  The global variable [`sa_chain`] is the head
//! of a linked list of entries saved at the topmost level [`sa_level`]; the
//! lists for lower levels are kept in special save stack entries.
//!
//! ## §1849
//!
//! When the value of [`last_line_fit`] is positive, the last line of a
//! (partial) paragraph is treated in a special way and we need additional
//! fields in the active nodes.
//!
//! ## §1850
//!
//! The new algorithm for the last line requires that the stretchability of
//! `par_fill_skip` is infinite and the stretchability of [`left_skip`] plus
//! [`right_skip`] is finite.
//!
//! ## §1852
//!
//! Here we initialize the additional fields of the first active node
//! representing the beginning of the paragraph.
//!
//! ## §1853
//!
//! Here we compute the adjustment `g` and badness `b` for a line from `r`
//! to the end of the paragraph.  When any of the criteria for adjustment is
//! violated we fall through to the normal algorithm.
//!
//! The last line must be too short, and have infinite stretch entirely due
//! to `par_fill_skip`.
//!
//! ## §1854
//!
//! These badness computations are rather similar to those of the standard
//! algorithm, with the adjustment amount `g` replacing the `shortfall`.
//!
//! ## §1856
//!
//! Vanishing values of `shortfall` and `g` indicate that the last line is
//! not adjusted.
//!
//! ## §1857
//!
//! For each feasible break we record the shortfall and glue stretch or
//! shrink (or adjustment).
//!
//! ## §1858
//!
//! Here we save these data in the active node representing a potential
//! line break.
//!
//! ## §1860
//!
//! Here we either reset [`do_last_line_fit`] or adjust the `par_fill_skip`
//! glue.
//!
//! ## §1861
//!
//! When reading `\patterns` while `\savinghyphcodes` is positive
//! the current [`lc_code`] values are stored together with the hyphenation
//! patterns for the current language.  They will later be used instead of
//! the [`lc_code`] values for hyphenation purposes.
//!
//! The [`lc_code`] values are stored in the linked trie analogous to patterns
//! `p_1` of length 1, with `hyph_root=trie_r[0]` replacing [`trie_root`] and
//! [`lc_code(p_1)`] replacing the [`trie_op`] code.  This allows to compress
//! and pack them together with the patterns with minimal changes to the
//! existing code.
//!
//! ## §1863
//!
//! We store all nonzero [`lc_code`] values, overwriting any previously
//! stored values (and possibly wasting a few trie nodes that were used
//! previously and are not needed now).  We always store at least one
//! [`lc_code`] value such that [`hyph_index`] (defined below) will not be zero.
//!
//! ## §1864
//!
//! We must avoid to “take” location 1, in order to distinguish between
//! [`lc_code`] values and patterns.
//!
//! ## §1865
//!
//! The global variable [`hyph_index`] will point to the hyphenation codes
//! for the current language.
//!
//! ## §1866
//!
//! When [`saving_vdiscards`] is positive then the glue, kern, and penalty
//! nodes removed by the page builder or by `\vsplit` from the top of a
//! vertical list are saved in special lists instead of being discarded.
//!
//! ## §1868
//!
//! The `\pagediscards` and `\splitdiscards` commands share the
//! command code [`un_vbox`] with `\unvbox` and `\unvcopy`, they are
//! distinguished by their `chr_code` values [`last_box_code`] and
//! [`vsplit_code`].  These `chr_code` values are larger than [`box_code`] and
//! [`copy_code`].
//!
//! ## §1871
//!
//! The `\interlinepenalties`, `\clubpenalties`, `\widowpenalties`,
//! and `\displaywidowpenalties` commands allow to define arrays of
//! penalty values to be used instead of the corresponding single values.
//!
//! [`bot_mark`]: crate::input::expand::Expansion::bot_mark
//! [`box_code`]: crate::build::BOX_CODE
//! [`cond_ptr`]: field@crate::input::conditionals::Conditionals::cond_ptr
//! [`copy_code`]: crate::build::COPY_CODE
//! [`cur_boundary`]: field@crate::equivalents::groups::Groups::cur_boundary
//! [`cur_mark`]: field@crate::input::expand::Expansion::cur_mark
//! [`cur_val`]: field@crate::input::scan::Scanner::cur_val
//! [`cur_val_level`]: field@crate::input::scan::Scanner::cur_val_level
//! [`do_last_line_fit`]: field@crate::etex::Etex::do_last_line_fit
//! [`eof_seen`]: field@crate::etex::Etex::eof_seen
//! [`eq_level`]: crate::equivalents::Equivalents::eq_level
//! [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
//! [`expand`]: crate::Tex::expand
//! [`fire_up`]: crate::Tex::fire_up
//! [`first_mark`]: crate::input::expand::Expansion::first_mark
//! [`glue_set`]: crate::memory::Memory::glue_set
//! [`grp_stack`]: field@crate::etex::Etex::grp_stack
//! [`hlist_out`]: crate::Tex::hlist_out
//! [`hpack`]: crate::Tex::hpack
//! [`hyph_index`]: field@crate::etex::Etex::hyph_index
//! [`if_stack`]: field@crate::etex::Etex::if_stack
//! [`info`]: crate::memory::Memory::info
//! [`just_box`]: field@crate::paragraph::LineBreaker::just_box
//! [`last_box_code`]: crate::build::LAST_BOX_CODE
//! [`last_line_fit`]: crate::equivalents::Equivalents::last_line_fit
//! [`lc_code`]: crate::equivalents::Equivalents::lc_code
//! [`lc_code(p_1)`]: crate::equivalents::Equivalents::lc_code
//! [`left_skip`]: crate::equivalents::Equivalents::left_skip
//! [`post_line_break`]: crate::Tex::post_line_break
//! [`pseudo_files`]: field@crate::etex::Etex::pseudo_files
//! [`pseudo_start`]: crate::Tex::pseudo_start
//! [`register`]: crate::commands::REGISTER
//! [`right_skip`]: crate::equivalents::Equivalents::right_skip
//! [`rule_wd`]: field@crate::dvi::ship::DviWriter::rule_wd
//! [`sa_chain`]: field@crate::etex::Etex::sa_chain
//! [`sa_dim`]: crate::memory::Memory::sa_dim
//! [`sa_int`]: crate::memory::Memory::sa_int
//! [`sa_level`]: field@crate::etex::Etex::sa_level
//! [`sa_mark`]: crate::etex::Etex::sa_mark
//! [`sa_ptr`]: crate::memory::Memory::sa_ptr
//! [`sa_ref`]: crate::memory::Memory::sa_ref
//! [`sa_root`]: field@crate::etex::Etex::sa_root
//! [`saving_vdiscards`]: crate::equivalents::Equivalents::saving_vdiscards
//! [`scan_expr`]: crate::Tex::scan_expr
//! [`scan_general_text`]: crate::Tex::scan_general_text
//! [`scan_register_num`]: crate::Tex::scan_register_num
//! [`scan_something_internal`]: crate::Tex::scan_something_internal
//! [`scan_toks(false,false)`]: crate::Tex::scan_toks
//! [`scanner_status`]: field@crate::input::Input::scanner_status
//! [`ship_out`]: crate::Tex::ship_out
//! [`split_bot_mark`]: crate::input::expand::Expansion::split_bot_mark
//! [`split_first_mark`]: crate::input::expand::Expansion::split_first_mark
//! [`toks_register`]: crate::commands::TOKS_REGISTER
//! [`top_mark`]: crate::input::expand::Expansion::top_mark
//! [`trie_op`]: crate::paragraph::patterns::Patterns::trie_op
//! [`trie_root`]: crate::paragraph::patterns::Patterns::trie_root
//! [`un_vbox`]: crate::commands::UN_VBOX
//! [`vsplit`]: crate::Tex::vsplit
//! [`vsplit_code`]: crate::build::VSPLIT_CODE

use crate::Tex;
use crate::config::{
    BUF_SIZE, EXPAND_DEPTH, MAX_PRINT_LINE, MEM_BOT, POOL_SIZE, SAVE_SIZE, TEXXET_CODE,
};
use crate::strings::{PoolPointer, StrNumber};
use crate::arith::{Arithmetic, Scaled};
use crate::print::{NEW_STRING, Selector};
use crate::errors::{ERROR_STOP_MODE, Exit, SPOTLESS, WARNING_ISSUED};
use crate::memory::{Memory, Pointer};
use crate::memory::word::{FourQuarters, MemoryWord};
use crate::memory::nodes::*;
use crate::memory::tokens::{PROTECTED_TOKEN, RIGHT_BRACE_LIMIT};
use crate::commands::*;
use crate::modes::{HMODE, MMODE, VMODE};
use crate::equivalents::{
    CLUB_PENALTIES_LOC, DISPLAY_WIDOW_PENALTIES_LOC, EVERY_EOF_LOC, Equivalents,
    INTER_LINE_PENALTIES_LOC, LEFT_SKIP_CODE, LEVEL_ONE, RIGHT_SKIP_CODE, WIDOW_PENALTIES_LOC,
};
use crate::equivalents::groups::*;
use crate::input::{ABSORBING, ScannerStatus, TOKEN_LIST};
use crate::input::expand::{SPLIT_BOT_MARK_CODE, TOP_MARK_CODE};
use crate::input::conditionals::FI_CODE;
use crate::input::scan::{CurValLevel, DIMEN_VAL, GLUE_VAL, INT_VAL, MU_VAL, TOK_VAL};
use crate::fonts::InternalFontNumber;
use crate::dvi::ship::DLIST;
use crate::build::pack::{ADDITIONAL, EXACTLY};
use crate::math::LEFT_NOAD;
use crate::paragraph::patterns::{Patterns, TriePointer};
use crate::extensions::{
    CLOSE_NODE, LANGUAGE_NODE, OPEN_NODE, OPEN_NODE_SIZE, SPECIAL_NODE, WRITE_NODE, WRITE_NODE_SIZE,
};
use pascal_rt::{boxed, odd, round, zero};

/// Number of words in extended active nodes.
///
/// §1849
pub const ACTIVE_NODE_SIZE_EXTENDED: i32 = 5;

/// `2^4·(box_val+1)`.
///
/// §1822
pub const BOX_VAL_LIMIT: Type = Type(80);

/// Code for `\currentgrouplevel`.
///
/// §1670
pub const CURRENT_GROUP_LEVEL_CODE: i32 = 21;

/// Code for `\currentgrouptype`.
///
/// §1670
pub const CURRENT_GROUP_TYPE_CODE: i32 = 22;

/// Code for `\currentifbranch`.
///
/// §1673
pub const CURRENT_IF_BRANCH_CODE: i32 = 25;

/// Code for `\currentiflevel`.
///
/// §1673
pub const CURRENT_IF_LEVEL_CODE: i32 = 23;

/// Code for `\currentiftype`.
///
/// §1673
pub const CURRENT_IF_TYPE_CODE: i32 = 24;

/// `2^4·(dimen_val+1)`.
///
/// §1822
pub const DIMEN_VAL_LIMIT: Type = Type(32);

/// A [`style_node`] does not occur in hlists.
///
/// §1726
///
/// [`style_node`]: crate::math::STYLE_NODE
pub const EDGE_NODE: Type = Type(14);

/// Number of words in an edge node.
///
/// §1726
pub const EDGE_NODE_SIZE: i32 = 3;

/// §1656
pub const ETEX_STATE_BASE: i32 = 629120;

/// Code for `\eTeXversion`.
///
/// §1656
pub const ETEX_VERSION_CODE: i32 = 20;

/// `(` `⟨expr⟩` `+` seen.
///
/// §1790
pub const EXPR_ADD: i32 = 1;

/// `⟨term⟩` `/` seen.
///
/// §1790
pub const EXPR_DIV: i32 = 4;

/// `⟨term⟩` `*` seen.
///
/// §1790
pub const EXPR_MULT: i32 = 3;

/// Number of words in stack entry for subexpressions.
///
/// §1795
pub const EXPR_NODE_SIZE: i32 = 4;

/// `(` seen, or `(` `⟨expr⟩` `)` seen.
///
/// §1790
pub const EXPR_NONE: i32 = 0;

/// `⟨term⟩` `*` `⟨factor⟩` `/` seen.
///
/// §1790
pub const EXPR_SCALE: i32 = 5;

/// `(` `⟨expr⟩` `-` seen.
///
/// §1790
pub const EXPR_SUB: i32 = 2;

/// Code for `\fontchardp`.
///
/// §1676
pub const FONT_CHAR_DP_CODE: i32 = 30;

/// Code for `\fontcharht`.
///
/// §1676
pub const FONT_CHAR_HT_CODE: i32 = 29;

/// Code for `\fontcharic`.
///
/// §1676
pub const FONT_CHAR_IC_CODE: i32 = 31;

/// Code for `\fontcharwd`.
///
/// §1676
pub const FONT_CHAR_WD_CODE: i32 = 28;

/// Code for `\glueshrink`.
///
/// §1808
pub const GLUE_SHRINK_CODE: i32 = 36;

/// Code for `\glueshrinkorder`.
///
/// §1808
pub const GLUE_SHRINK_ORDER_CODE: i32 = 27;

/// Code for `\gluestretch`.
///
/// §1808
pub const GLUE_STRETCH_CODE: i32 = 35;

/// Code for `\gluestretchorder`.
///
/// §1808
pub const GLUE_STRETCH_ORDER_CODE: i32 = 26;

/// Code for `\gluetomu`.
///
/// §1812
pub const GLUE_TO_MU_CODE: i32 = 38;

/// ‘`\ifcsname`’.
///
/// §1769
pub const IF_CS_CODE: i32 = 18;

/// ‘`\ifdefined`’.
///
/// §1769
pub const IF_DEF_CODE: i32 = 17;

/// ‘`\iffontchar`’.
///
/// §1769
pub const IF_FONT_CHAR_CODE: i32 = 19;

/// ‘`\ifincsname`’.
///
/// §1769
pub const IF_IN_CSNAME_CODE: i32 = 20;

/// ‘`\ifpdfabsdim`’.
///
/// §1769
pub const IF_PDFABS_DIM_CODE: i32 = 23;

/// ‘`\ifpdfabsnum`’.
///
/// §1769
pub const IF_PDFABS_NUM_CODE: i32 = 22;

/// Size of an index node.
///
/// §1822
pub const INDEX_NODE_SIZE: i32 = 9;

/// Size of an element for a mark class.
///
/// §1827
pub const MARK_CLASS_NODE_SIZE: i32 = 4;

/// The additional mark classes.
///
/// §1822
pub const MARK_VAL: CurValLevel = CurValLevel(6);

/// Code for `\mutoglue`.
///
/// §1812
pub const MU_TO_GLUE_CODE: i32 = 37;

/// `2^4·(mu_val+1)`.
///
/// §1822
pub const MU_VAL_LIMIT: Type = Type(64);

/// Code for `\parshapedimen`.
///
/// §1679
pub const PAR_SHAPE_DIMEN_CODE: i32 = 34;

/// Code for `\parshapeindent`.
///
/// §1679
pub const PAR_SHAPE_INDENT_CODE: i32 = 33;

/// Code for `\parshapelength`.
///
/// §1679
pub const PAR_SHAPE_LENGTH_CODE: i32 = 32;

/// Size of an element with a pointer value.
///
/// §1827
pub const POINTER_NODE_SIZE: i32 = 2;

/// `\showgroups`.
///
/// §1682
pub const SHOW_GROUPS: i32 = 4;

/// `\showifs`.
///
/// §1696
pub const SHOW_IFS: i32 = 6;

/// `\showtokens` , must be odd!
///
/// §1691
pub const SHOW_TOKENS: i32 = 5;

/// `2^4·(tok_val+1)`.
///
/// §1822
pub const TOK_VAL_LIMIT: Type = Type(96);

/// Size of an element with a word value.
///
/// §1827
pub const WORD_NODE_SIZE: i32 = 3;

/// The extended features of e-TeX.
pub struct Etex {
    /// Identifies compatibility and extended mode.
    ///
    /// §1659
    pub etex_mode: i32,
    /// Has eof been seen?
    ///
    /// §1667
    pub eof_seen: Box<[bool]>,
    /// Stack of LR codes for [`hpack`], [`ship_out`], and [`init_math`].
    ///
    /// §1712
    ///
    /// [`hpack`]: crate::Tex::hpack
    /// [`init_math`]: crate::Tex::init_math
    /// [`ship_out`]: crate::Tex::ship_out
    pub lr_ptr: Pointer,
    /// Counts missing begins and ends.
    ///
    /// §1712
    pub lr_problems: i32,
    /// Current text direction.
    ///
    /// §1712
    pub cur_dir: i32,
    /// Stack of pseudo files.
    ///
    /// §1757
    pub pseudo_files: Pointer,
    /// Initial [`cur_boundary`].
    ///
    /// §1780
    ///
    /// [`cur_boundary`]: field@crate::equivalents::groups::Groups::cur_boundary
    pub grp_stack: Box<[i32]>,
    /// Initial [`cond_ptr`].
    ///
    /// §1780
    ///
    /// [`cond_ptr`]: field@crate::input::conditionals::Conditionals::cond_ptr
    pub if_stack: Box<[Pointer]>,
    /// Largest allowed register number.
    ///
    /// §1821
    pub max_reg_num: i32,
    /// First line of help message.
    ///
    /// §1821
    pub max_reg_help_line: StrNumber,
    /// Roots of sparse arrays.
    ///
    /// §1823
    pub sa_root: Box<[Pointer]>,
    /// Value returned by [`new_index`] and [`find_sa_element`].
    ///
    /// §1823
    ///
    /// [`find_sa_element`]: crate::Tex::find_sa_element
    /// [`new_index`]: crate::Tex::new_index
    pub cur_ptr: Pointer,
    /// Two `null` pointers.
    ///
    /// §1823
    pub sa_null: MemoryWord,
    /// Chain of saved sparse array entries.
    ///
    /// §1842
    pub sa_chain: Pointer,
    /// Group level for [`sa_chain`].
    ///
    /// §1842
    ///
    /// [`sa_chain`]: field@crate::etex::Etex::sa_chain
    pub sa_level: i32,
    /// The `par_fill_skip` glue node of the new paragraph.
    ///
    /// §1849
    pub last_line_fill: Pointer,
    /// Special algorithm for last line of paragraph?
    ///
    /// §1849
    pub do_last_line_fit: bool,
    /// Number of words in active nodes.
    ///
    /// §1849
    pub active_node_size: i32,
    /// Infinite stretch components of `par_fill_skip`.
    ///
    /// §1849
    pub fill_width: Box<[Scaled]>,
    /// `shortfall` corresponding to [`minimal_demerits`].
    ///
    /// §1849
    ///
    /// [`minimal_demerits`]: field@crate::paragraph::LineBreaker::minimal_demerits
    pub best_pl_short: Box<[Scaled]>,
    /// Corresponding glue stretch or shrink.
    ///
    /// §1849
    pub best_pl_glue: Box<[Scaled]>,
    /// Root of the packed trie for `hyph_codes`.
    ///
    /// §1865
    pub hyph_start: TriePointer,
    /// Pointer to hyphenation codes for [`cur_lang`].
    ///
    /// §1865
    ///
    /// [`cur_lang`]: field@crate::paragraph::hyphenate::Hyphenator::cur_lang
    pub hyph_index: TriePointer,
    /// List pointers.
    ///
    /// §1866
    pub disc_ptr: Box<[Pointer]>,
}

impl Default for Etex {
    fn default() -> Self {
        Etex {
            etex_mode: 0,
            eof_seen: boxed(15),
            lr_ptr: Pointer(0),
            lr_problems: 0,
            cur_dir: 0,
            pseudo_files: Pointer(0),
            grp_stack: boxed(16),
            if_stack: boxed(16),
            max_reg_num: 0,
            max_reg_help_line: StrNumber(0),
            sa_root: boxed(7),
            cur_ptr: Pointer(0),
            sa_null: zero(),
            sa_chain: Pointer(0),
            sa_level: 0,
            last_line_fill: Pointer(0),
            do_last_line_fit: false,
            active_node_size: 0,
            fill_width: boxed(3),
            best_pl_short: boxed(4),
            best_pl_glue: boxed(4),
            hyph_start: TriePointer(0),
            hyph_index: TriePointer(0),
            disc_ptr: boxed(3),
        }
    }
}

impl Arithmetic {
    /// The function `add_or_sub(x,y,max_answer,negative)` computes the sum
    /// (for `negative=false`) or difference (for `negative=true`) of `x` and
    /// `y`, provided the absolute value of the result does not exceed
    /// `max_answer`.
    ///
    /// §1800
    pub fn add_or_sub(
        &mut self,
        mut x: i32,
        mut y: i32,
        mut max_answer: i32,
        mut negative: bool,
    ) -> i32 {
        let mut ret: i32 = 0;
        let mut a: i32 = 0;
        if negative {
            y = -y;
        }
        if x >= 0 {
            if y <= max_answer - x {
                a = x + y;
            } else {
                self.arith_error = true;
                a = 0;
            };
        } else if y >= -max_answer - x {
            a = x + y;
        } else {
            self.arith_error = true;
            a = 0;
        };
        ret = a;
        ret
    }

    /// The function `quotient(n,d)` computes the rounded quotient
    /// `q=⌊n/d+1/2⌋`, when `n` and `d` are positive.
    ///
    /// §1804
    pub fn quotient(&mut self, mut n: i32, mut d: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut negative: bool = false;
        let mut a: i32 = 0;
        if d == 0 {
            self.arith_error = true;
            a = 0;
        } else {
            if d > 0 {
                negative = false;
            } else {
                d = -d;
                negative = true;
            };
            if n < 0 {
                n = -n;
                negative = !negative;
            }
            a = n / d;
            n -= a * d;
            d = n - d;
            if d + n >= 0 {
                a += 1;
            }
            if negative {
                a = -a;
            }
        };
        ret = a;
        ret
    }

    /// Finally, the function `fract(x,n,d,max_answer)` computes the integer
    /// `q=⌊xn/d+1/2⌋`, when `x`, `n`, and `d` are positive
    /// and the result does not exceed `max_answer`.  We can’t use floating
    /// point arithmetic since the routine must produce identical results in all
    /// cases; and it would be too dangerous to multiply by `n` and then divide
    /// by `d`, in separate operations, since overflow might well occur.  Hence
    /// this subroutine simulates double precision arithmetic, somewhat
    /// analogous to METAFONT’s [`make_fraction`] and `take_fraction` routines.
    ///
    /// §1806
    ///
    /// [`make_fraction`]: crate::Tex::make_fraction
    pub fn fract(
        &mut self,
        mut x: i32,
        mut n: i32,
        mut d: i32,
        mut max_answer: i32,
    ) -> i32 {
        let mut ret: i32 = 0;
        let mut negative: bool = false;
        let mut a: i32 = 0;
        let mut f: i32 = 0;
        let mut h: i32 = 0;
        let mut r: i32 = 0;
        let mut t: i32 = 0;
        'l30: {
            'l88: {
                'l40: {
                    if d == 0 {
                        break 'l88;
                    }
                    a = 0;
                    if d > 0 {
                        negative = false;
                    } else {
                        d = -d;
                        negative = true;
                    };
                    if x < 0 {
                        x = -x;
                        negative = !negative;
                    } else if x == 0 {
                        break 'l30;
                    }
                    if n < 0 {
                        n = -n;
                        negative = !negative;
                    }
                    t = n / d;
                    if t > max_answer / x {
                        break 'l88;
                    }
                    a = t * x;
                    n -= t * d;
                    if n == 0 {
                        break 'l40;
                    }
                    t = x / d;
                    if t > (max_answer - a) / n {
                        break 'l88;
                    }
                    a += t * n;
                    x -= t * d;
                    if x == 0 {
                        break 'l40;
                    }
                    if x < n {
                        t = x;
                        x = n;
                        n = t;
                    }
                    f = 0;
                    r = d / 2 - d;
                    h = -r;
                    'l41: loop {
                        if odd(n) {
                            r += x;
                            if r >= 0 {
                                r -= d;
                                f += 1;
                            }
                        }
                        n = n / 2;
                        if n == 0 {
                            break 'l41;
                        }
                        if x < h {
                            x += x;
                        } else {
                            t = x - d;
                            x = t + x;
                            f += n;
                            if x < n {
                                if x == 0 {
                                    break 'l41;
                                }
                                t = x;
                                x = n;
                                n = t;
                            }
                        };
                    };
                    if f > max_answer - a {
                        break 'l88;
                    }
                    a += f;
                };
                if negative {
                    a = -a;
                }
                break 'l30;
            };
            self.arith_error = true;
            a = 0;
        };
        ret = a;
        ret
    }
}

impl Equivalents {
    /// An e-TeX state variable.
    ///
    /// §1656
    pub fn etex_state(&self, p: i32) -> i32 {
        self.eqtb[(ETEX_STATE_BASE + p - 1) as usize].int()
    }

    /// An e-TeX state variable.
    ///
    /// §1656
    pub fn set_etex_state(&mut self, p: i32, v: i32) {
        self.eqtb[(ETEX_STATE_BASE + p - 1) as usize].set_int(v);
    }

    /// §1665
    pub fn every_eof(&self) -> Pointer {
        Pointer(self.equiv(EVERY_EOF_LOC))
    }

    /// §1707
    pub fn texxet_state(&self) -> i32 {
        self.etex_state(TEXXET_CODE)
    }

    /// Is TeX--XeT enabled?
    ///
    /// §1707
    pub fn texxet_en(&self) -> bool {
        self.texxet_state() > 0
    }

    /// §1871
    pub fn inter_line_penalties_ptr(&self) -> i32 {
        self.equiv(INTER_LINE_PENALTIES_LOC)
    }

    /// §1871
    pub fn club_penalties_ptr(&self) -> i32 {
        self.equiv(CLUB_PENALTIES_LOC)
    }

    /// §1871
    pub fn widow_penalties_ptr(&self) -> i32 {
        self.equiv(WIDOW_PENALTIES_LOC)
    }

    /// §1871
    pub fn display_widow_penalties_ptr(&self) -> i32 {
        self.equiv(DISPLAY_WIDOW_PENALTIES_LOC)
    }
}

impl Etex {
    /// Is this extended mode?
    ///
    /// §1659
    pub fn etex_ex(&self) -> bool {
        self.etex_mode == 1
    }

    /// Root for mark classes.
    ///
    /// §1823
    pub fn sa_mark(&self) -> Pointer {
        self.sa_root[6]
    }

    /// Root for mark classes.
    ///
    /// §1823
    pub fn set_sa_mark(&mut self, v: Pointer) {
        self.sa_root[6] = v;
    }

    /// Last item removed by page builder.
    ///
    /// §1866
    pub fn tail_page_disc(&self) -> Pointer {
        self.disc_ptr[0]
    }

    /// Last item removed by page builder.
    ///
    /// §1866
    pub fn set_tail_page_disc(&mut self, v: Pointer) {
        self.disc_ptr[0] = v;
    }

    /// First item removed by page builder.
    ///
    /// §1866
    pub fn page_disc(&self) -> Pointer {
        self.disc_ptr[1]
    }

    /// First item removed by page builder.
    ///
    /// §1866
    pub fn set_page_disc(&mut self, v: Pointer) {
        self.disc_ptr[1] = v;
    }

    /// First item removed by `\vsplit`.
    ///
    /// §1866
    pub fn split_disc(&self) -> Pointer {
        self.disc_ptr[2]
    }

    /// First item removed by `\vsplit`.
    ///
    /// §1866
    pub fn set_split_disc(&mut self, v: Pointer) {
        self.disc_ptr[2] = v;
    }

    /// Close the top level pseudo file.
    ///
    /// When we are done with a pseudo file we ‘close’ it.
    ///
    /// §1764
    pub fn pseudo_close(&mut self, memory: &mut Memory) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        p = memory.link(self.pseudo_files);
        q = Pointer(memory.info(self.pseudo_files));
        memory.set_link(self.pseudo_files, memory.avail);
        memory.avail = self.pseudo_files;
        memory.dyn_used -= 1;
        self.pseudo_files = p;
        while q != 0 {
            p = q;
            q = memory.link(p);
            memory.free_node(p, memory.info(p));
        }
    }

    /// Reduce reference count.
    ///
    /// The `delete_sa_ref` procedure is called when a pointer to an array
    /// element representing a register is being removed; this means that the
    /// reference count should be decreased by one.  If the reduced reference
    /// count is `null` and the register has been (globally) assigned its
    /// default value the array element should disappear, possibly together with
    /// some index nodes.  This procedure will never be used for mark class
    /// nodes.
    ///
    /// §1828
    pub fn delete_sa_ref(&mut self, mut q: Pointer, memory: &mut Memory) {
        let mut p: Pointer = Pointer(0);
        let mut i: i32 = 0;
        let mut s: i32 = 0;
        memory.set_sa_ref(q, memory.sa_ref(q) - 1);
        if memory.sa_ref(q) != 0 {
            return;
        }
        if memory.type_(q) < DIMEN_VAL_LIMIT {
            if memory.sa_int(q) == 0 {
                s = WORD_NODE_SIZE;
            } else {
                return;
            };
        } else {
            if memory.type_(q) < MU_VAL_LIMIT {
                if memory.sa_ptr(q) == MEM_BOT {
                    memory.delete_glue_ref(Pointer(MEM_BOT));
                } else {
                    return;
                };
            } else if memory.sa_ptr(q) != 0 {
                return;
            }
            s = POINTER_NODE_SIZE;
        };
        loop {
            i = memory.type_(q).0 % 16;
            p = q;
            q = memory.link(p);
            memory.free_node(p, s);
            if q == 0 {
                self.sa_root[i as usize] = Pointer(0);
                return;
            }
            if odd(i) {
                memory.set_link(q + i / 2 + 1, Pointer(0));
            } else {
                memory.set_info(q + i / 2 + 1, 0);
            };
            memory.set_subtype(q, memory.subtype(q) - 1);
            s = INDEX_NODE_SIZE;
            if memory.subtype(q) > 0 {
                break;
            }
        };
    }

    /// The current marks for all mark classes are maintained by the [`vsplit`]
    /// and [`fire_up`] routines and are finally destroyed (for `INITEX` only)
    /// by the [`final_cleanup`] routine.  Apart from updating the current marks
    /// when mark nodes are encountered, these routines perform certain actions
    /// on all existing mark classes.  The recursive `do_marks` procedure walks
    /// through the whole tree or a subtree of existing mark class nodes and
    /// preforms certain actions indicted by its first parameter `a`, the action
    /// code.  The second parameter `l` indicates the level of recursion (at
    /// most four); the third parameter points to a nonempty tree or subtree.
    /// The result is `true` if the complete tree or subtree has been deleted.
    ///
    /// §1832
    ///
    /// [`final_cleanup`]: crate::Tex::final_cleanup
    /// [`fire_up`]: crate::Tex::fire_up
    /// [`vsplit`]: crate::Tex::vsplit
    pub fn do_marks(
        &mut self,
        mut a: i32,
        mut l: i32,
        mut q: Pointer,
        memory: &mut Memory,
    ) -> bool {
        let mut ret: bool = false;
        let mut i: i32 = 0;
        if l < 4 {
            for i0 in 0..=15 {
                i = i0;
                if odd(i) {
                    self.cur_ptr = memory.link(q + i / 2 + 1);
                } else {
                    self.cur_ptr = Pointer(memory.info(q + i / 2 + 1));
                };
                if self.cur_ptr != 0 {
                    if self.do_marks(a, l + 1, self.cur_ptr, memory) {
                        if odd(i) {
                            memory.set_link(q + i / 2 + 1, Pointer(0));
                        } else {
                            memory.set_info(q + i / 2 + 1, 0);
                        };
                        memory.set_subtype(q, memory.subtype(q) - 1);
                    }
                }
            }
            if memory.subtype(q) == 0 {
                memory.free_node(q, INDEX_NODE_SIZE);
                q = Pointer(0);
            }
        } else {
            match a {
                0 => {
                    if memory.sa_split_first_mark(q) != 0 {
                        memory.delete_token_ref(memory.sa_split_first_mark(q));
                        memory.set_sa_split_first_mark(q, Pointer(0));
                        memory.delete_token_ref(Pointer(memory.sa_split_bot_mark(q)));
                        memory.set_sa_split_bot_mark(q, 0);
                    }
                }
                1 => {
                    if memory.sa_bot_mark(q) != 0 {
                        if memory.sa_top_mark(q) != 0 {
                            memory.delete_token_ref(Pointer(memory.sa_top_mark(q)));
                        }
                        memory.delete_token_ref(Pointer(memory.sa_first_mark(q)));
                        memory.set_sa_first_mark(q, 0);
                        if memory.link(Pointer(memory.sa_bot_mark(q))) == 0 {
                            memory.delete_token_ref(Pointer(memory.sa_bot_mark(q)));
                            memory.set_sa_bot_mark(q, 0);
                        } else {
                            memory
                                .set_token_ref_count(
                                    memory.sa_bot_mark(q),
                                    memory.token_ref_count(memory.sa_bot_mark(q)) + 1,
                                );
                        };
                        memory.set_sa_top_mark(q, memory.sa_bot_mark(q));
                    }
                }
                2 => {
                    if memory.sa_top_mark(q) != 0 && memory.sa_first_mark(q) == 0 {
                        memory.set_sa_first_mark(q, memory.sa_top_mark(q));
                        memory
                            .set_token_ref_count(
                                memory.sa_top_mark(q),
                                memory.token_ref_count(memory.sa_top_mark(q)) + 1,
                            );
                    }
                }
                3 => {
                    for i1 in TOP_MARK_CODE..=SPLIT_BOT_MARK_CODE {
                        i = i1;
                        if odd(i) {
                            self.cur_ptr = memory.link(q + i / 2 + 1);
                        } else {
                            self.cur_ptr = Pointer(memory.info(q + i / 2 + 1));
                        };
                        if self.cur_ptr != 0 {
                            memory.delete_token_ref(self.cur_ptr);
                            if odd(i) {
                                memory.set_link(q + i / 2 + 1, Pointer(0));
                            } else {
                                memory.set_info(q + i / 2 + 1, 0);
                            };
                        }
                    }
                }
                _ => {}
            };
            if memory.sa_bot_mark(q) == 0 {
                if memory.sa_split_bot_mark(q) == 0 {
                    memory.free_node(q, MARK_CLASS_NODE_SIZE);
                    q = Pointer(0);
                }
            }
        };
        ret = q == 0;
        ret
    }
}

impl Memory {
    /// Text direction of a ‘math node’.
    ///
    /// §1724
    pub fn lr_dir(&self, p: Pointer) -> i32 {
        self.subtype(p) / R_CODE
    }

    /// New `left_edge` position relative to [`cur_h`] (after [`width`] has been taken into account).
    ///
    /// §1726
    ///
    /// [`cur_h`]: field@crate::dvi::ship::DviWriter::cur_h
    /// [`width`]: crate::memory::Memory::width
    pub fn edge_dist(&self, p: Pointer) -> Scaled {
        self.depth(p)
    }

    /// New `left_edge` position relative to [`cur_h`] (after [`width`] has been taken into account).
    ///
    /// §1726
    ///
    /// [`cur_h`]: field@crate::dvi::ship::DviWriter::cur_h
    /// [`width`]: crate::memory::Memory::width
    pub fn set_edge_dist(&mut self, p: Pointer, v: Scaled) {
        self.set_depth(p, v);
    }

    /// Saved expression so far.
    ///
    /// §1795
    pub fn expr_e_field(&self, p: Pointer) -> i32 {
        self.mem[(p + 1).index()].int()
    }

    /// Saved expression so far.
    ///
    /// §1795
    pub fn set_expr_e_field(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 1).index()].set_int(v);
    }

    /// Saved term so far.
    ///
    /// §1795
    pub fn expr_t_field(&self, p: Pointer) -> i32 {
        self.mem[(p + 2).index()].int()
    }

    /// Saved term so far.
    ///
    /// §1795
    pub fn set_expr_t_field(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 2).index()].set_int(v);
    }

    /// Saved numerator.
    ///
    /// §1795
    pub fn expr_n_field(&self, p: Pointer) -> i32 {
        self.mem[(p + 3).index()].int()
    }

    /// Saved numerator.
    ///
    /// §1795
    pub fn set_expr_n_field(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 3).index()].set_int(v);
    }

    /// Type part of combined type/index.
    ///
    /// §1827
    pub fn sa_type(&self, p: Pointer) -> CurValLevel {
        CurValLevel(self.type_(p).0 / 16)
    }

    /// Reference count of a sparse array element.
    ///
    /// §1827
    pub fn sa_ref(&self, p: Pointer) -> Pointer {
        Pointer(self.info(p + 1))
    }

    /// Reference count of a sparse array element.
    ///
    /// §1827
    pub fn set_sa_ref(&mut self, p: Pointer, v: Pointer) {
        self.set_info(p + 1, v.0);
    }

    /// A pointer value.
    ///
    /// §1827
    pub fn sa_ptr(&self, p: Pointer) -> Pointer {
        self.link(p + 1)
    }

    /// A pointer value.
    ///
    /// §1827
    pub fn set_sa_ptr(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 1, v);
    }

    /// An integer.
    ///
    /// §1827
    pub fn sa_int(&self, p: Pointer) -> i32 {
        self.mem[(p + 2).index()].int()
    }

    /// An integer.
    ///
    /// §1827
    pub fn set_sa_int(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 2).index()].set_int(v);
    }

    /// A dimension (a somewhat esoteric distinction).
    ///
    /// §1827
    pub fn sa_dim(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 2).index()].int())
    }

    /// `\topmarks``n`.
    ///
    /// §1832
    pub fn sa_top_mark(&self, p: Pointer) -> i32 {
        self.info(p + 1)
    }

    /// `\topmarks``n`.
    ///
    /// §1832
    pub fn set_sa_top_mark(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 1, v);
    }

    /// `\firstmarks``n`.
    ///
    /// §1832
    pub fn sa_first_mark(&self, p: Pointer) -> i32 {
        self.link(p + 1).0
    }

    /// `\firstmarks``n`.
    ///
    /// §1832
    pub fn set_sa_first_mark(&mut self, p: Pointer, v: i32) {
        self.set_link(p + 1, Pointer(v));
    }

    /// `\botmarks``n`.
    ///
    /// §1832
    pub fn sa_bot_mark(&self, p: Pointer) -> i32 {
        self.info(p + 2)
    }

    /// `\botmarks``n`.
    ///
    /// §1832
    pub fn set_sa_bot_mark(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 2, v);
    }

    /// `\splitfirstmarks``n`.
    ///
    /// §1832
    pub fn sa_split_first_mark(&self, p: Pointer) -> Pointer {
        self.link(p + 2)
    }

    /// `\splitfirstmarks``n`.
    ///
    /// §1832
    pub fn set_sa_split_first_mark(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 2, v);
    }

    /// `\splitbotmarks``n`.
    ///
    /// §1832
    pub fn sa_split_bot_mark(&self, p: Pointer) -> i32 {
        self.info(p + 3)
    }

    /// `\splitbotmarks``n`.
    ///
    /// §1832
    pub fn set_sa_split_bot_mark(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 3, v);
    }

    /// `shortfall` of this line.
    ///
    /// §1849
    pub fn active_short(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 3).index()].int())
    }

    /// `shortfall` of this line.
    ///
    /// §1849
    pub fn set_active_short(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + 3).index()].set_int(v.0);
    }

    /// Corresponding glue stretch or shrink.
    ///
    /// §1849
    pub fn active_glue(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 4).index()].int())
    }

    /// Corresponding glue stretch or shrink.
    ///
    /// §1849
    pub fn set_active_glue(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + 4).index()].set_int(v.0);
    }

    /// Destroy value of `p`.
    ///
    /// §1845
    pub fn sa_destroy(&mut self, mut p: Pointer) -> Result<(), Exit> {
        if self.type_(p) < MU_VAL_LIMIT {
            self.delete_glue_ref(self.sa_ptr(p));
        } else if self.sa_ptr(p) != 0 {
            if self.type_(p) < BOX_VAL_LIMIT {
                self.flush_node_list(self.sa_ptr(p))?;
            } else {
                self.delete_token_ref(self.sa_ptr(p));
            };
        }
        Ok(())
    }
}

impl Patterns {
    /// Root of the linked trie for `hyph_codes`.
    ///
    /// §1861
    pub fn hyph_root(&self) -> TriePointer {
        self.trie_r[0]
    }

    /// Root of the linked trie for `hyph_codes`.
    ///
    /// §1861
    pub fn set_hyph_root(&mut self, v: TriePointer) {
        self.trie_r[0] = v;
    }
}

/// # The extended features of e-TeX
///
/// See [`etex`](crate::etex).
impl Tex {
    /// Print register number.
    ///
    /// The `print_sa_num` procedure prints the register number corresponding
    /// to an array element.
    ///
    /// §1829
    pub fn print_sa_num(&mut self, mut q: Pointer) {
        let mut n: i32 = 0;
        if self.memory.type_(q) < DIMEN_VAL_LIMIT {
            n = self.memory.sa_ptr(q).0;
        } else {
            n = self.memory.type_(q).0 % 16;
            q = self.memory.link(q);
            n += 16 * self.memory.type_(q).0;
            q = self.memory.link(q);
            n
                += 256
                    * (self.memory.type_(q).0
                        + 16 * self.memory.type_(self.memory.link(q)).0);
        };
        self.printer.print_int(n, &mut self.equivalents, &mut self.strings);
    }

    /// The `print_group` procedure prints the current level of grouping and
    /// the name corresponding to [`cur_group`].
    ///
    /// §1668
    ///
    /// [`cur_group`]: field@crate::equivalents::groups::Groups::cur_group
    pub fn print_group(&mut self, mut e: bool) {
        match self.groups.cur_group {
            BOTTOM_LEVEL => {
                self.printer.print(1961, &mut self.equivalents, &mut self.strings);
                return;
            }
            SIMPLE_GROUP | SEMI_SIMPLE_GROUP => {
                if self.groups.cur_group == SEMI_SIMPLE_GROUP {
                    self.printer.print(1962, &mut self.equivalents, &mut self.strings);
                }
                self.printer.print(1963, &mut self.equivalents, &mut self.strings);
            }
            HBOX_GROUP | ADJUSTED_HBOX_GROUP => {
                if self.groups.cur_group == ADJUSTED_HBOX_GROUP {
                    self.printer.print(1964, &mut self.equivalents, &mut self.strings);
                }
                self.printer.print(1464, &mut self.equivalents, &mut self.strings);
            }
            VBOX_GROUP => {
                self.printer.print(1372, &mut self.equivalents, &mut self.strings);
            }
            VTOP_GROUP => {
                self.printer.print(1463, &mut self.equivalents, &mut self.strings);
            }
            ALIGN_GROUP | NO_ALIGN_GROUP => {
                if self.groups.cur_group == NO_ALIGN_GROUP {
                    self.printer.print(1965, &mut self.equivalents, &mut self.strings);
                }
                self.printer.print(1966, &mut self.equivalents, &mut self.strings);
            }
            OUTPUT_GROUP => {
                self.printer.print(409, &mut self.equivalents, &mut self.strings);
            }
            DISC_GROUP => {
                self.printer.print(1967, &mut self.equivalents, &mut self.strings);
            }
            INSERT_GROUP => {
                self.printer.print(339, &mut self.equivalents, &mut self.strings);
            }
            VCENTER_GROUP => {
                self.printer.print(610, &mut self.equivalents, &mut self.strings);
            }
            MATH_GROUP | MATH_CHOICE_GROUP | MATH_SHIFT_GROUP | MATH_LEFT_GROUP => {
                self.printer.print(354, &mut self.equivalents, &mut self.strings);
                if self.groups.cur_group == MATH_CHOICE_GROUP {
                    self.printer.print(1968, &mut self.equivalents, &mut self.strings);
                } else if self.groups.cur_group == MATH_SHIFT_GROUP {
                    self.printer.print(1969, &mut self.equivalents, &mut self.strings);
                } else if self.groups.cur_group == MATH_LEFT_GROUP {
                    self.printer.print(1970, &mut self.equivalents, &mut self.strings);
                }
            }
            _ => {}
        };
        self.printer.print(1971, &mut self.equivalents, &mut self.strings);
        self.printer
            .print_int(self.groups.cur_level, &mut self.equivalents, &mut self.strings);
        self.printer.print_char(41, &mut self.equivalents, &mut self.strings);
        if self.groups.saved(-1) != 0 {
            if e {
                self.printer.print(376, &mut self.equivalents, &mut self.strings);
            } else {
                self.printer.print(268, &mut self.equivalents, &mut self.strings);
            };
            self.printer
                .print_int(
                    self.groups.saved(-1),
                    &mut self.equivalents,
                    &mut self.strings,
                );
        }
    }

    /// The `group_trace` procedure is called when a new level of grouping
    /// begins (`e=false`) or ends (`e=true`) with [`saved(-1)`] containing the
    /// line number.
    ///
    /// §1669
    ///
    /// [`saved(-1)`]: crate::equivalents::groups::Groups::saved
    pub fn group_trace(&mut self, mut e: bool) {
        self.equivalents.begin_diagnostic(&mut self.errors, &mut self.printer);
        self.printer.print_char(123, &mut self.equivalents, &mut self.strings);
        if e {
            self.printer.print(1972, &mut self.equivalents, &mut self.strings);
        } else {
            self.printer.print(1973, &mut self.equivalents, &mut self.strings);
        };
        self.print_group(e);
        self.printer.print_char(125, &mut self.equivalents, &mut self.strings);
        self.equivalents.end_diagnostic(false, &mut self.printer, &mut self.strings);
    }

    /// Inputs the next line or returns `false`.
    ///
    /// Here we read a line from the current pseudo file into [`buffer`].
    ///
    /// §1763
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub fn pseudo_input(&mut self) -> Result<bool, Exit> {
        let mut ret: bool = false;
        let mut p: Pointer = Pointer(0);
        let mut sz: i32 = 0;
        let mut w: FourQuarters = zero();
        let mut r: Pointer = Pointer(0);
        self.input.last = self.input.first;
        p = Pointer(self.memory.info(self.etex.pseudo_files));
        if p == 0 {
            ret = false;
        } else {
            self.memory.set_info(self.etex.pseudo_files, self.memory.link(p).0);
            sz = self.memory.info(p);
            if 4 * sz - 3 >= BUF_SIZE - self.input.last {
                if self.job.format_ident == 0 {
                    self.printer.term_out.write_text(b"Buffer size exceeded!");
                    self.printer.term_out.write_ln();
                    return Err(Exit::Label(9999));
                } else {
                    self.input.cur_input.loc_field = self.input.first;
                    self.input.cur_input.limit_field = self.input.last - 1;
                    return Err(Exit::Overflow(StrNumber(258), BUF_SIZE));
                };
            }
            self.input.last = self.input.first;
            for i0 in (p + 1).0..=(p + sz - 1).0 {
                r = Pointer(i0);
                w = self.memory.mem[r.index()].qqqq();
                self.input.buffer[self.input.last as usize] = w.b0 as i32 as u8;
                self.input.buffer[(self.input.last + 1) as usize] = w.b1 as i32 as u8;
                self.input.buffer[(self.input.last + 2) as usize] = w.b2 as i32 as u8;
                self.input.buffer[(self.input.last + 3) as usize] = w.b3 as i32 as u8;
                self.input.last += 4;
            }
            if self.input.last >= self.input.max_buf_stack {
                self.input.max_buf_stack = self.input.last + 1;
            }
            while self.input.last > self.input.first
                && self.input.buffer[(self.input.last - 1) as usize] as i32 == 32
            {
                self.input.last -= 1;
            }
            self.memory.free_node(p, sz);
            ret = true;
        };
        Ok(ret)
    }

    /// When a group ends that was apparently entered in a different input
    /// file, the `group_warning` procedure is invoked in order to update the
    /// [`grp_stack`].  If moreover `\tracingnesting` is positive we want to
    /// give a warning message.  The situation is, however, somewhat complicated
    /// by two facts:  (1) There may be [`grp_stack`] elements without a
    /// corresponding `\input` file or `\scantokens` pseudo file (e.g.,
    /// error insertions from the terminal); and (2) the relevant information is
    /// recorded in the `name_field` of the [`input_stack`] only loosely
    /// synchronized with the [`in_open`] variable indexing [`grp_stack`].
    ///
    /// §1781
    ///
    /// [`grp_stack`]: field@crate::etex::Etex::grp_stack
    /// [`in_open`]: field@crate::input::Input::in_open
    /// [`input_stack`]: field@crate::input::Input::input_stack
    pub fn group_warning(&mut self) {
        let mut i: i32 = 0;
        let mut w: bool = false;
        self.input.base_ptr = self.input.input_ptr;
        self.input.input_stack[self.input.base_ptr as usize] = self.input.cur_input;
        i = self.input.in_open;
        w = false;
        while self.etex.grp_stack[i as usize] == self.groups.cur_boundary && i > 0 {
            if self.equivalents.tracing_nesting() > 0 {
                while self.input.input_stack[self.input.base_ptr as usize].state_field
                    == TOKEN_LIST
                    || self.input.input_stack[self.input.base_ptr as usize].index_field
                        > i
                {
                    self.input.base_ptr -= 1;
                }
                if self.input.input_stack[self.input.base_ptr as usize].name_field > 17 {
                    w = true;
                }
            }
            self.etex.grp_stack[i as usize] = self
                .groups
                .save_index(self.groups.save_ptr);
            i -= 1;
        }
        if w {
            self.printer
                .print_nl(StrNumber(2022), &mut self.equivalents, &mut self.strings);
            self.print_group(true);
            self.printer.print(2023, &mut self.equivalents, &mut self.strings);
            self.printer.print_ln();
            if self.equivalents.tracing_nesting() > 1 {
                self.show_context();
            }
            if self.errors.history == SPOTLESS {
                self.errors.history = WARNING_ISSUED;
            }
        }
    }

    /// When a conditional ends that was apparently started in a different
    /// input file, the `if_warning` procedure is invoked in order to update the
    /// [`if_stack`].  If moreover `\tracingnesting` is positive we want to
    /// give a warning message (with the same complications as above).
    ///
    /// §1783
    ///
    /// [`if_stack`]: field@crate::etex::Etex::if_stack
    pub fn if_warning(&mut self) {
        let mut i: i32 = 0;
        let mut w: bool = false;
        self.input.base_ptr = self.input.input_ptr;
        self.input.input_stack[self.input.base_ptr as usize] = self.input.cur_input;
        i = self.input.in_open;
        w = false;
        while self.etex.if_stack[i as usize] == self.conditionals.cond_ptr {
            if self.equivalents.tracing_nesting() > 0 {
                while self.input.input_stack[self.input.base_ptr as usize].state_field
                    == TOKEN_LIST
                    || self.input.input_stack[self.input.base_ptr as usize].index_field
                        > i
                {
                    self.input.base_ptr -= 1;
                }
                if self.input.input_stack[self.input.base_ptr as usize].name_field > 17 {
                    w = true;
                }
            }
            self.etex.if_stack[i as usize] = self
                .memory
                .link(self.conditionals.cond_ptr);
            i -= 1;
        }
        if w {
            self.printer
                .print_nl(StrNumber(2022), &mut self.equivalents, &mut self.strings);
            self.print_cmd_chr(IF_TEST, self.conditionals.cur_if);
            if self.conditionals.if_line != 0 {
                self.printer.print(1992, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        self.conditionals.if_line,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            self.printer.print(2023, &mut self.equivalents, &mut self.strings);
            self.printer.print_ln();
            if self.equivalents.tracing_nesting() > 1 {
                self.show_context();
            }
            if self.errors.history == SPOTLESS {
                self.errors.history = WARNING_ISSUED;
            }
        }
    }

    /// Conversely, the `file_warning` procedure is invoked when a file ends
    /// and some groups entered or conditionals started while reading from that
    /// file are still incomplete.
    ///
    /// §1784
    pub fn file_warning(&mut self) {
        let mut p: Pointer = Pointer(0);
        let mut l: i32 = 0;
        let mut c: i32 = 0;
        let mut i: i32 = 0;
        p = Pointer(self.groups.save_ptr);
        l = self.groups.cur_level;
        c = self.groups.cur_group.0;
        self.groups.save_ptr = self.groups.cur_boundary;
        while self.etex.grp_stack[self.input.in_open as usize] != self.groups.save_ptr {
            self.groups.cur_level -= 1;
            self.printer
                .print_nl(StrNumber(2024), &mut self.equivalents, &mut self.strings);
            self.print_group(true);
            self.printer.print(2025, &mut self.equivalents, &mut self.strings);
            self.groups.cur_group = GroupCode(
                self.groups.save_level(self.groups.save_ptr),
            );
            self.groups.save_ptr = self.groups.save_index(self.groups.save_ptr);
        }
        self.groups.save_ptr = p.0;
        self.groups.cur_level = l;
        self.groups.cur_group = GroupCode(c);
        p = self.conditionals.cond_ptr;
        l = self.conditionals.if_limit;
        c = self.conditionals.cur_if;
        i = self.conditionals.if_line;
        while self.etex.if_stack[self.input.in_open as usize]
            != self.conditionals.cond_ptr
        {
            self.printer
                .print_nl(StrNumber(2024), &mut self.equivalents, &mut self.strings);
            self.print_cmd_chr(IF_TEST, self.conditionals.cur_if);
            if self.conditionals.if_limit == FI_CODE {
                self.printer
                    .print_esc(StrNumber(921), &mut self.equivalents, &mut self.strings);
            }
            if self.conditionals.if_line != 0 {
                self.printer.print(1992, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        self.conditionals.if_line,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            self.printer.print(2025, &mut self.equivalents, &mut self.strings);
            self.conditionals.if_line = self
                .memory
                .if_line_field(self.conditionals.cond_ptr);
            self.conditionals.cur_if = self.memory.subtype(self.conditionals.cond_ptr);
            self.conditionals.if_limit = self.memory.type_(self.conditionals.cond_ptr).0;
            self.conditionals.cond_ptr = self.memory.link(self.conditionals.cond_ptr);
        }
        self.conditionals.cond_ptr = p;
        self.conditionals.if_limit = l;
        self.conditionals.cur_if = c;
        self.conditionals.if_line = i;
        self.printer.print_ln();
        if self.equivalents.tracing_nesting() > 1 {
            self.show_context();
        }
        if self.errors.history == SPOTLESS {
            self.errors.history = WARNING_ISSUED;
        }
    }

    /// Here is a procedure that displays the contents of an array element
    /// symbolically.  It is used under similar circumstances as is
    /// [`restore_trace`] (together with [`show_eqtb`]) for the quantities kept in
    /// the [`eqtb`] array.
    ///
    /// §1830
    ///
    /// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
    /// [`restore_trace`]: crate::Tex::restore_trace
    /// [`show_eqtb`]: crate::Tex::show_eqtb
    pub fn show_sa(&mut self, mut p: Pointer, mut s: StrNumber) -> Result<(), Exit> {
        let mut t: CurValLevel = CurValLevel(0);
        self.equivalents.begin_diagnostic(&mut self.errors, &mut self.printer);
        self.printer.print_char(123, &mut self.equivalents, &mut self.strings);
        self.printer.print(s.0, &mut self.equivalents, &mut self.strings);
        self.printer.print_char(32, &mut self.equivalents, &mut self.strings);
        if p == 0 {
            self.printer.print_char(63, &mut self.equivalents, &mut self.strings);
        } else {
            t = self.memory.sa_type(p);
            if t < 4 {
                self.print_cmd_chr(REGISTER, p.0);
            } else if t == 4 {
                self.printer
                    .print_esc(StrNumber(424), &mut self.equivalents, &mut self.strings);
                self.print_sa_num(p);
            } else if t == TOK_VAL {
                self.print_cmd_chr(TOKS_REGISTER, p.0);
            } else {
                self.printer.print_char(63, &mut self.equivalents, &mut self.strings);
            };
            self.printer.print_char(61, &mut self.equivalents, &mut self.strings);
            if t == INT_VAL {
                self.printer
                    .print_int(
                        self.memory.sa_int(p),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            } else if t == DIMEN_VAL {
                self.equivalents
                    .print_scaled(
                        self.memory.sa_dim(p),
                        &mut self.printer,
                        &mut self.strings,
                    );
                self.printer.print(314, &mut self.equivalents, &mut self.strings);
            } else {
                p = self.memory.sa_ptr(p);
                if t == GLUE_VAL {
                    self.print_spec(p.0, StrNumber(314));
                } else if t == MU_VAL {
                    self.print_spec(p.0, StrNumber(346));
                } else if t == 4 {
                    if p == 0 {
                        self.printer
                            .print(425, &mut self.equivalents, &mut self.strings);
                    } else {
                        self.display.depth_threshold = 0;
                        self.display.breadth_max = 1;
                        self.show_node_list(p.0)?;
                    };
                } else if t == TOK_VAL {
                    if p != 0 {
                        self.show_token_list(self.memory.link(p).0, 0, 32);
                    }
                } else {
                    self.printer
                        .print_char(63, &mut self.equivalents, &mut self.strings);
                };
            };
        };
        self.printer.print_char(125, &mut self.equivalents, &mut self.strings);
        self.equivalents.end_diagnostic(false, &mut self.printer, &mut self.strings);
        Ok(())
    }

    /// Saves value of `p`.
    ///
    /// The individual saved items are kept in pointer or word nodes similar
    /// to those used for the array elements: a word node with value zero is,
    /// however, saved as pointer node with the otherwise impossible `sa_index`
    /// value [`tok_val_limit`].
    ///
    /// §1844
    ///
    /// [`tok_val_limit`]: crate::etex::TOK_VAL_LIMIT
    pub fn sa_save(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut i: Type = Type(0);
        if self.groups.cur_level != self.etex.sa_level {
            if self.groups.save_ptr > self.groups.max_save_stack {
                self.groups.max_save_stack = self.groups.save_ptr;
                if self.groups.max_save_stack > SAVE_SIZE - 7 {
                    return Err(Exit::Overflow(StrNumber(612), SAVE_SIZE));
                }
            }
            self.groups.set_save_type(self.groups.save_ptr, RESTORE_SA);
            self.groups.set_save_level(self.groups.save_ptr, self.etex.sa_level);
            self.groups.set_save_index(self.groups.save_ptr, self.etex.sa_chain.0);
            self.groups.save_ptr += 1;
            self.etex.sa_chain = Pointer(0);
            self.etex.sa_level = self.groups.cur_level;
        }
        i = self.memory.type_(p);
        if i < DIMEN_VAL_LIMIT {
            if self.memory.sa_int(p) == 0 {
                q = self.get_node(POINTER_NODE_SIZE)?;
                i = TOK_VAL_LIMIT;
            } else {
                q = self.get_node(WORD_NODE_SIZE)?;
                self.memory.set_sa_int(q, self.memory.sa_int(p));
            };
            self.memory.set_sa_ptr(q, Pointer(0));
        } else {
            q = self.get_node(POINTER_NODE_SIZE)?;
            self.memory.set_sa_ptr(q, self.memory.sa_ptr(p));
        };
        self.memory.set_sa_ref(q, p);
        self.memory.set_type(q, i);
        self.memory.set_subtype(q, self.memory.subtype(p));
        self.memory.set_link(q, self.etex.sa_chain);
        self.etex.sa_chain = q;
        self.memory.set_sa_ref(p, self.memory.sa_ref(p) + 1);
        Ok(())
    }

    /// New data for sparse array elements.
    ///
    /// The procedure `sa_def` assigns a new value to sparse array elements,
    /// and saves the former value if appropriate.  This procedure is used only
    /// for skip, muskip, box, and token list registers.  The counterpart of
    /// `sa_def` for count and dimen registers is called [`sa_w_def`].
    ///
    /// §1846
    ///
    /// [`sa_w_def`]: crate::Tex::sa_w_def
    pub fn sa_def(&mut self, mut p: Pointer, mut e: Pointer) -> Result<(), Exit> {
        self.memory.set_sa_ref(p, self.memory.sa_ref(p) + 1);
        if self.memory.sa_ptr(p) == e {
            if self.equivalents.tracing_assigns() > 0 {
                self.show_sa(p, StrNumber(614))?;
            }
            self.memory.sa_destroy(p)?;
        } else {
            if self.equivalents.tracing_assigns() > 0 {
                self.show_sa(p, StrNumber(615))?;
            }
            if self.memory.subtype(p) == self.groups.cur_level {
                self.memory.sa_destroy(p)?;
            } else {
                self.sa_save(p)?;
            };
            self.memory.set_subtype(p, self.groups.cur_level);
            self.memory.set_sa_ptr(p, e);
            if self.equivalents.tracing_assigns() > 0 {
                self.show_sa(p, StrNumber(616))?;
            }
        };
        self.etex.delete_sa_ref(p, &mut self.memory);
        Ok(())
    }

    /// §1846
    pub fn sa_w_def(&mut self, mut p: Pointer, mut w: i32) -> Result<(), Exit> {
        self.memory.set_sa_ref(p, self.memory.sa_ref(p) + 1);
        if self.memory.sa_int(p) == w {
            if self.equivalents.tracing_assigns() > 0 {
                self.show_sa(p, StrNumber(614))?;
            }
        } else {
            if self.equivalents.tracing_assigns() > 0 {
                self.show_sa(p, StrNumber(615))?;
            }
            if self.memory.subtype(p) != self.groups.cur_level {
                self.sa_save(p)?;
            }
            self.memory.set_subtype(p, self.groups.cur_level);
            self.memory.set_sa_int(p, w);
            if self.equivalents.tracing_assigns() > 0 {
                self.show_sa(p, StrNumber(616))?;
            }
        };
        self.etex.delete_sa_ref(p, &mut self.memory);
        Ok(())
    }

    /// Global [`sa_def`].
    ///
    /// The [`sa_def`] and [`sa_w_def`] routines take care of local definitions.
    /// Global definitions are done in almost the same way, but there is no need
    /// to save old values, and the new value is associated with [`level_one`].
    ///
    /// §1847
    ///
    /// [`level_one`]: crate::equivalents::LEVEL_ONE
    /// [`sa_def`]: crate::Tex::sa_def
    /// [`sa_w_def`]: crate::Tex::sa_w_def
    pub fn gsa_def(&mut self, mut p: Pointer, mut e: Pointer) -> Result<(), Exit> {
        self.memory.set_sa_ref(p, self.memory.sa_ref(p) + 1);
        if self.equivalents.tracing_assigns() > 0 {
            self.show_sa(p, StrNumber(617))?;
        }
        self.memory.sa_destroy(p)?;
        self.memory.set_subtype(p, LEVEL_ONE);
        self.memory.set_sa_ptr(p, e);
        if self.equivalents.tracing_assigns() > 0 {
            self.show_sa(p, StrNumber(616))?;
        }
        self.etex.delete_sa_ref(p, &mut self.memory);
        Ok(())
    }

    /// Global [`sa_w_def`].
    ///
    /// §1847
    ///
    /// [`sa_w_def`]: crate::Tex::sa_w_def
    pub fn gsa_w_def(&mut self, mut p: Pointer, mut w: i32) -> Result<(), Exit> {
        self.memory.set_sa_ref(p, self.memory.sa_ref(p) + 1);
        if self.equivalents.tracing_assigns() > 0 {
            self.show_sa(p, StrNumber(617))?;
        }
        self.memory.set_subtype(p, LEVEL_ONE);
        self.memory.set_sa_int(p, w);
        if self.equivalents.tracing_assigns() > 0 {
            self.show_sa(p, StrNumber(616))?;
        }
        self.etex.delete_sa_ref(p, &mut self.memory);
        Ok(())
    }

    /// The `sa_restore` procedure restores the sparse array entries pointed
    /// at by [`sa_chain`].
    ///
    /// §1848
    ///
    /// [`sa_chain`]: field@crate::etex::Etex::sa_chain
    pub fn sa_restore(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        loop {
            p = self.memory.sa_ref(self.etex.sa_chain);
            if self.memory.subtype(p) == LEVEL_ONE {
                if self.memory.type_(p) >= DIMEN_VAL_LIMIT {
                    self.memory.sa_destroy(self.etex.sa_chain)?;
                }
                if self.equivalents.tracing_restores() > 0 {
                    self.show_sa(p, StrNumber(619))?;
                }
            } else {
                if self.memory.type_(p) < DIMEN_VAL_LIMIT {
                    if self.memory.type_(self.etex.sa_chain) < DIMEN_VAL_LIMIT {
                        self.memory
                            .set_sa_int(p, self.memory.sa_int(self.etex.sa_chain));
                    } else {
                        self.memory.set_sa_int(p, 0);
                    };
                } else {
                    self.memory.sa_destroy(p)?;
                    self.memory.set_sa_ptr(p, self.memory.sa_ptr(self.etex.sa_chain));
                };
                self.memory.set_subtype(p, self.memory.subtype(self.etex.sa_chain));
                if self.equivalents.tracing_restores() > 0 {
                    self.show_sa(p, StrNumber(620))?;
                }
            };
            self.etex.delete_sa_ref(p, &mut self.memory);
            p = self.etex.sa_chain;
            self.etex.sa_chain = self.memory.link(p);
            if self.memory.type_(p) < DIMEN_VAL_LIMIT {
                self.memory.free_node(p, WORD_NODE_SIZE);
            } else {
                self.memory.free_node(p, POINTER_NODE_SIZE);
            };
            if self.etex.sa_chain == 0 {
                break;
            }
        };
        Ok(())
    }

    /// There are seven almost identical doubly linked trees, one for the
    /// sparse array of the up to 32512 additional registers of each kind and
    /// one for the sparse array of the up to 32767 additional mark classes.
    /// The root of each such tree, if it exists, is an index node containing 16
    /// pointers to subtrees for 4096 consecutive array elements.  Similar index
    /// nodes are the starting points for all nonempty subtrees for 4096, 256,
    /// and 16 consecutive array elements.  These four levels of index nodes are
    /// followed by a fifth level with nodes for the individual array elements.
    ///
    /// Each index node is nine words long.  The pointers to the 16 possible
    /// subtrees or are kept in the [`info`] and [`link`] fields of the last eight
    /// words.  (It would be both elegant and efficient to declare them as
    /// array, unfortunately Pascal doesn’t allow this.)
    ///
    /// The fields in the first word of each index node and in the nodes for the
    /// array elements are closely related.  The [`link`] field points to the next
    /// lower index node and the `sa_index` field contains four bits (one
    /// hexadecimal digit) of the register number or mark class.  For the lowest
    /// index node the [`link`] field is `null` and the `sa_index` field indicates
    /// the type of quantity ([`int_val`], [`dimen_val`], [`glue_val`], [`mu_val`],
    /// `box_val`, [`tok_val`], or [`mark_val`]).  The `sa_used` field in the index
    /// nodes counts how many of the 16 pointers are non-null.
    ///
    /// The `sa_index` field in the nodes for array elements contains the four
    /// bits plus 16 times the type.  Therefore such a node represents a count
    /// or dimen register if and only if `sa_index<dimen_val_limit`; it
    /// represents a skip or muskip register if and only if
    /// `dimen_val_limit<=sa_index<mu_val_limit`; it represents a box register
    /// if and only if `mu_val_limit<=sa_index<box_val_limit`; it represents a
    /// token list register if and only if
    /// `box_val_limit<=sa_index<tok_val_limit`; finally it represents a mark
    /// class if and only if `tok_val_limit<=sa_index`.
    ///
    /// The `new_index` procedure creates an index node (returned in [`cur_ptr`])
    /// having given contents of the `sa_index` and [`link`] fields.
    ///
    /// §1822
    ///
    /// [`cur_ptr`]: field@crate::etex::Etex::cur_ptr
    /// [`dimen_val`]: crate::input::scan::DIMEN_VAL
    /// [`glue_val`]: crate::input::scan::GLUE_VAL
    /// [`info`]: crate::memory::Memory::info
    /// [`int_val`]: crate::input::scan::INT_VAL
    /// [`link`]: crate::memory::Memory::link
    /// [`mark_val`]: crate::etex::MARK_VAL
    /// [`mu_val`]: crate::input::scan::MU_VAL
    /// [`tok_val`]: crate::input::scan::TOK_VAL
    pub fn new_index(&mut self, mut i: i32, mut q: Pointer) -> Result<(), Exit> {
        let mut k: i32 = 0;
        self.etex.cur_ptr = self.get_node(INDEX_NODE_SIZE)?;
        self.memory.set_type(self.etex.cur_ptr, Type(i));
        self.memory.set_subtype(self.etex.cur_ptr, 0);
        self.memory.set_link(self.etex.cur_ptr, q);
        for i0 in 1..=8 {
            k = i0;
            self.memory.mem[(self.etex.cur_ptr + k).index()] = self.etex.sa_null;
        }
        Ok(())
    }

    /// Sets [`cur_val`] to sparse array element location or `null`.
    ///
    /// Given a type `t` and a sixteen-bit number `n`, the `find_sa_element`
    /// procedure returns (in [`cur_ptr`]) a pointer to the node for the
    /// corresponding array element, or `null` when no such element exists.  The
    /// third parameter `w` is set `true` if the element must exist, e.g.,
    /// because it is about to be modified.  The procedure has two main
    /// branches:  one follows the existing tree structure, the other (only used
    /// when `w` is `true`) creates the missing nodes.
    ///
    /// We use macros to extract the four-bit pieces from a sixteen-bit register
    /// number or mark class and to fetch or store one of the 16 pointers from
    /// an index node.
    ///
    /// §1826
    ///
    /// [`cur_ptr`]: field@crate::etex::Etex::cur_ptr
    /// [`cur_val`]: field@crate::input::scan::Scanner::cur_val
    pub fn find_sa_element(
        &mut self,
        mut t: CurValLevel,
        mut n: i32,
        mut w: bool,
    ) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut i: i32 = 0;
        'l49: {
            'l48: {
                'l47: {
                    'l46: {
                        'l45: {
                            self.etex.cur_ptr = self.etex.sa_root[t.0 as usize];
                            if self.etex.cur_ptr == 0 {
                                if w {
                                    break 'l45;
                                } else {
                                    return Ok(());
                                };
                            }
                            q = self.etex.cur_ptr;
                            i = n / 4096;
                            if odd(i) {
                                self.etex.cur_ptr = self.memory.link(q + i / 2 + 1);
                            } else {
                                self.etex.cur_ptr = Pointer(
                                    self.memory.info(q + i / 2 + 1),
                                );
                            };
                            if self.etex.cur_ptr == 0 {
                                if w {
                                    break 'l46;
                                } else {
                                    return Ok(());
                                };
                            }
                            q = self.etex.cur_ptr;
                            i = n / 256 % 16;
                            if odd(i) {
                                self.etex.cur_ptr = self.memory.link(q + i / 2 + 1);
                            } else {
                                self.etex.cur_ptr = Pointer(
                                    self.memory.info(q + i / 2 + 1),
                                );
                            };
                            if self.etex.cur_ptr == 0 {
                                if w {
                                    break 'l47;
                                } else {
                                    return Ok(());
                                };
                            }
                            q = self.etex.cur_ptr;
                            i = n / 16 % 16;
                            if odd(i) {
                                self.etex.cur_ptr = self.memory.link(q + i / 2 + 1);
                            } else {
                                self.etex.cur_ptr = Pointer(
                                    self.memory.info(q + i / 2 + 1),
                                );
                            };
                            if self.etex.cur_ptr == 0 {
                                if w {
                                    break 'l48;
                                } else {
                                    return Ok(());
                                };
                            }
                            q = self.etex.cur_ptr;
                            i = n % 16;
                            if odd(i) {
                                self.etex.cur_ptr = self.memory.link(q + i / 2 + 1);
                            } else {
                                self.etex.cur_ptr = Pointer(
                                    self.memory.info(q + i / 2 + 1),
                                );
                            };
                            if self.etex.cur_ptr == 0 && w {
                                break 'l49;
                            }
                            return Ok(());
                        };
                        self.new_index(t.0, Pointer(0))?;
                        self.etex.sa_root[t.0 as usize] = self.etex.cur_ptr;
                        q = self.etex.cur_ptr;
                        i = n / 4096;
                    };
                    self.new_index(i, q)?;
                    if odd(i) {
                        self.memory.set_link(q + i / 2 + 1, self.etex.cur_ptr);
                    } else {
                        self.memory.set_info(q + i / 2 + 1, self.etex.cur_ptr.0);
                    };
                    self.memory.set_subtype(q, self.memory.subtype(q) + 1);
                    q = self.etex.cur_ptr;
                    i = n / 256 % 16;
                };
                self.new_index(i, q)?;
                if odd(i) {
                    self.memory.set_link(q + i / 2 + 1, self.etex.cur_ptr);
                } else {
                    self.memory.set_info(q + i / 2 + 1, self.etex.cur_ptr.0);
                };
                self.memory.set_subtype(q, self.memory.subtype(q) + 1);
                q = self.etex.cur_ptr;
                i = n / 16 % 16;
            };
            self.new_index(i, q)?;
            if odd(i) {
                self.memory.set_link(q + i / 2 + 1, self.etex.cur_ptr);
            } else {
                self.memory.set_info(q + i / 2 + 1, self.etex.cur_ptr.0);
            };
            self.memory.set_subtype(q, self.memory.subtype(q) + 1);
            q = self.etex.cur_ptr;
            i = n % 16;
        };
        if t == MARK_VAL {
            self.etex.cur_ptr = self.get_node(MARK_CLASS_NODE_SIZE)?;
            self.memory.mem[(self.etex.cur_ptr + 1).index()] = self.etex.sa_null;
            self.memory.mem[(self.etex.cur_ptr + 2).index()] = self.etex.sa_null;
            self.memory.mem[(self.etex.cur_ptr + 3).index()] = self.etex.sa_null;
        } else {
            if t <= DIMEN_VAL {
                self.etex.cur_ptr = self.get_node(WORD_NODE_SIZE)?;
                self.memory.set_sa_int(self.etex.cur_ptr, 0);
                self.memory.set_sa_ptr(self.etex.cur_ptr, Pointer(n));
            } else {
                self.etex.cur_ptr = self.get_node(POINTER_NODE_SIZE)?;
                if t <= MU_VAL {
                    self.memory.set_sa_ptr(self.etex.cur_ptr, Pointer(MEM_BOT));
                    self.memory
                        .set_glue_ref_count(
                            Pointer(MEM_BOT),
                            self.memory.glue_ref_count(Pointer(MEM_BOT)) + 1,
                        );
                } else {
                    self.memory.set_sa_ptr(self.etex.cur_ptr, Pointer(0));
                };
            };
            self.memory.set_sa_ref(self.etex.cur_ptr, Pointer(0));
        };
        self.memory.set_type(self.etex.cur_ptr, Type(16 * t.0 + i));
        self.memory.set_subtype(self.etex.cur_ptr, LEVEL_ONE);
        self.memory.set_link(self.etex.cur_ptr, q);
        if odd(i) {
            self.memory.set_link(q + i / 2 + 1, self.etex.cur_ptr);
        } else {
            self.memory.set_info(q + i / 2 + 1, self.etex.cur_ptr.0);
        };
        self.memory.set_subtype(q, self.memory.subtype(q) + 1);
        Ok(())
    }

    /// §1818
    pub fn scan_register_num(&mut self) -> Result<(), Exit> {
        self.scan_int()?;
        if self.scanner.cur_val < 0 || self.scanner.cur_val > self.etex.max_reg_num {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(777, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = self.etex.max_reg_help_line;
            self.errors.help_line[0] = StrNumber(779);
            self.int_error(self.scanner.cur_val)?;
            self.scanner.cur_val = 0;
        }
        Ok(())
    }

    /// Sets [`cur_cmd`], [`cur_chr`], [`cur_tok`], and expands non-protected macros.
    ///
    /// The `get_x_or_protected` procedure is like [`get_x_token`] except that
    /// protected macros are not expanded.
    ///
    /// §1779
    ///
    /// [`cur_chr`]: field@crate::input::Input::cur_chr
    /// [`cur_cmd`]: field@crate::input::Input::cur_cmd
    /// [`cur_tok`]: field@crate::input::Input::cur_tok
    /// [`get_x_token`]: crate::Tex::get_x_token
    pub fn get_x_or_protected(&mut self) -> Result<(), Exit> {
        loop {
            self.get_token()?;
            if self.input.cur_cmd <= MAX_COMMAND {
                return Ok(());
            }
            if self.input.cur_cmd >= CALL && self.input.cur_cmd < END_TEMPLATE {
                if self.memory.info(self.memory.link(Pointer(self.input.cur_chr)))
                    == PROTECTED_TOKEN
                {
                    return Ok(());
                }
            }
            self.expand()?;
        };
    }

    /// Scans and evaluates an expression.
    ///
    /// The `scan_expr` procedure scans and evaluates an expression.
    ///
    /// §1789
    pub fn scan_expr(&mut self) -> Result<(), Exit> {
        let mut a: bool = false;
        let mut b: bool = false;
        let mut l: CurValLevel = CurValLevel(0);
        let mut r: i32 = 0;
        let mut s: i32 = 0;
        let mut o: i32 = 0;
        let mut e: i32 = 0;
        let mut t: i32 = 0;
        let mut f: i32 = 0;
        let mut n: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        l = self.scanner.cur_val_level;
        a = self.arith.arith_error;
        b = false;
        p = Pointer(0);
        self.errors.expand_depth_count += 1;
        if self.errors.expand_depth_count >= EXPAND_DEPTH {
            return Err(Exit::Overflow(StrNumber(2030), EXPAND_DEPTH));
        }
        'l20_loop: loop {
            r = EXPR_NONE;
            e = 0;
            s = EXPR_NONE;
            t = 0;
            n = 0;
            'l22_loop: loop {
                if s == EXPR_NONE {
                    o = l.0;
                } else {
                    o = INT_VAL.0;
                };
                loop {
                    self.get_x_token()?;
                    if self.input.cur_cmd != SPACER {
                        break;
                    }
                };
                if self.input.cur_tok == 3112 {
                    q = self.get_node(EXPR_NODE_SIZE)?;
                    self.memory.set_link(q, p);
                    self.memory.set_type(q, Type(l.0));
                    self.memory.set_subtype(q, 4 * s + r);
                    self.memory.set_expr_e_field(q, e);
                    self.memory.set_expr_t_field(q, t);
                    self.memory.set_expr_n_field(q, n);
                    p = q;
                    l = CurValLevel(o);
                    continue 'l20_loop;
                }
                self.back_input()?;
                if o == INT_VAL.0 {
                    self.scan_int()?;
                } else if o == DIMEN_VAL.0 {
                    self.scan_dimen(false, false, false)?;
                } else if o == GLUE_VAL.0 {
                    self.scan_normal_glue()?;
                } else {
                    self.scan_mu_glue()?;
                };
                f = self.scanner.cur_val;
                'l40_loop: loop {
                    loop {
                        self.get_x_token()?;
                        if self.input.cur_cmd != SPACER {
                            break;
                        }
                    };
                    if self.input.cur_tok == 3115 {
                        o = EXPR_ADD;
                    } else if self.input.cur_tok == 3117 {
                        o = EXPR_SUB;
                    } else if self.input.cur_tok == 3114 {
                        o = EXPR_MULT;
                    } else if self.input.cur_tok == 3119 {
                        o = EXPR_DIV;
                    } else {
                        o = EXPR_NONE;
                        if p == 0 {
                            if self.input.cur_cmd != RELAX {
                                self.back_input()?;
                            }
                        } else if self.input.cur_tok != 3113 {
                            if self.errors.interaction == ERROR_STOP_MODE {}
                            self.printer
                                .print_nl(
                                    StrNumber(264),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.printer
                                .print(2032, &mut self.equivalents, &mut self.strings);
                            self.errors.help_ptr = 1;
                            self.errors.help_line[0] = StrNumber(2033);
                            self.back_error()?;
                        }
                    };
                    self.arith.arith_error = b;
                    if l == INT_VAL || s > EXPR_SUB {
                        if f > 2147483647 || f < -2147483647 {
                            self.arith.arith_error = true;
                            f = 0;
                        }
                    } else if l == DIMEN_VAL {
                        if (f).abs() > 1073741823 {
                            self.arith.arith_error = true;
                            f = 0;
                        }
                    } else if (self.memory.width(Pointer(f))).abs() > 1073741823
                        || (self.memory.stretch(Pointer(f))).abs() > 1073741823
                        || (self.memory.shrink(Pointer(f))).abs() > 1073741823
                    {
                        self.arith.arith_error = true;
                        self.memory.delete_glue_ref(Pointer(f));
                        f = self.new_spec(Pointer(MEM_BOT))?.0;
                    }
                    match s {
                        EXPR_NONE => {
                            if l >= GLUE_VAL && o != EXPR_NONE {
                                t = self.new_spec(Pointer(f))?.0;
                                self.memory.delete_glue_ref(Pointer(f));
                                if self.memory.stretch(Pointer(t)) == 0 {
                                    self.memory.set_type(Pointer(t), Type(NORMAL));
                                }
                                if self.memory.shrink(Pointer(t)) == 0 {
                                    self.memory.set_subtype(Pointer(t), NORMAL);
                                }
                            } else {
                                t = f;
                            };
                        }
                        EXPR_MULT => {
                            if o == EXPR_DIV {
                                n = f;
                                o = EXPR_SCALE;
                            } else if l == INT_VAL {
                                t = self
                                    .arith
                                    .mult_and_add(t, Scaled(f), Scaled(0), Scaled(2147483647))
                                    .0;
                            } else if l == DIMEN_VAL {
                                t = self
                                    .arith
                                    .mult_and_add(t, Scaled(f), Scaled(0), Scaled(1073741823))
                                    .0;
                            } else {
                                let t0 = self
                                    .arith
                                    .mult_and_add(
                                        self.memory.width(Pointer(t)).0,
                                        Scaled(f),
                                        Scaled(0),
                                        Scaled(1073741823),
                                    );
                                self.memory.set_width(Pointer(t), t0);
                                let t1 = self
                                    .arith
                                    .mult_and_add(
                                        self.memory.stretch(Pointer(t)).0,
                                        Scaled(f),
                                        Scaled(0),
                                        Scaled(1073741823),
                                    );
                                self.memory.set_stretch(Pointer(t), t1);
                                let t2 = self
                                    .arith
                                    .mult_and_add(
                                        self.memory.shrink(Pointer(t)).0,
                                        Scaled(f),
                                        Scaled(0),
                                        Scaled(1073741823),
                                    );
                                self.memory.set_shrink(Pointer(t), t2);
                            };
                        }
                        EXPR_DIV => {
                            if l < GLUE_VAL {
                                t = self.arith.quotient(t, f);
                            } else {
                                let t3 = Scaled(
                                    self.arith.quotient(self.memory.width(Pointer(t)).0, f),
                                );
                                self.memory.set_width(Pointer(t), t3);
                                let t4 = Scaled(
                                    self.arith.quotient(self.memory.stretch(Pointer(t)).0, f),
                                );
                                self.memory.set_stretch(Pointer(t), t4);
                                let t5 = Scaled(
                                    self.arith.quotient(self.memory.shrink(Pointer(t)).0, f),
                                );
                                self.memory.set_shrink(Pointer(t), t5);
                            };
                        }
                        EXPR_SCALE => {
                            if l == INT_VAL {
                                t = self.arith.fract(t, n, f, 2147483647);
                            } else if l == DIMEN_VAL {
                                t = self.arith.fract(t, n, f, 1073741823);
                            } else {
                                let t6 = Scaled(
                                    self
                                        .arith
                                        .fract(self.memory.width(Pointer(t)).0, n, f, 1073741823),
                                );
                                self.memory.set_width(Pointer(t), t6);
                                let t7 = Scaled(
                                    self
                                        .arith
                                        .fract(self.memory.stretch(Pointer(t)).0, n, f, 1073741823),
                                );
                                self.memory.set_stretch(Pointer(t), t7);
                                let t8 = Scaled(
                                    self
                                        .arith
                                        .fract(self.memory.shrink(Pointer(t)).0, n, f, 1073741823),
                                );
                                self.memory.set_shrink(Pointer(t), t8);
                            };
                        }
                        _ => {}
                    };
                    if o > EXPR_SUB {
                        s = o;
                    } else {
                        s = EXPR_NONE;
                        if r == EXPR_NONE {
                            e = t;
                        } else if l == INT_VAL {
                            e = self.arith.add_or_sub(e, t, 2147483647, r == EXPR_SUB);
                        } else if l == DIMEN_VAL {
                            e = self.arith.add_or_sub(e, t, 1073741823, r == EXPR_SUB);
                        } else {
                            let t9 = Scaled(
                                self
                                    .arith
                                    .add_or_sub(
                                        self.memory.width(Pointer(e)).0,
                                        self.memory.width(Pointer(t)).0,
                                        1073741823,
                                        r == EXPR_SUB,
                                    ),
                            );
                            self.memory.set_width(Pointer(e), t9);
                            if self.memory.type_(Pointer(e))
                                == self.memory.type_(Pointer(t))
                            {
                                let t10 = Scaled(
                                    self
                                        .arith
                                        .add_or_sub(
                                            self.memory.stretch(Pointer(e)).0,
                                            self.memory.stretch(Pointer(t)).0,
                                            1073741823,
                                            r == EXPR_SUB,
                                        ),
                                );
                                self.memory.set_stretch(Pointer(e), t10);
                            } else if self.memory.type_(Pointer(e))
                                < self.memory.type_(Pointer(t))
                                && self.memory.stretch(Pointer(t)) != 0
                            {
                                self.memory
                                    .set_stretch(Pointer(e), self.memory.stretch(Pointer(t)));
                                self.memory
                                    .set_type(Pointer(e), self.memory.type_(Pointer(t)));
                            }
                            if self.memory.subtype(Pointer(e))
                                == self.memory.subtype(Pointer(t))
                            {
                                let t11 = Scaled(
                                    self
                                        .arith
                                        .add_or_sub(
                                            self.memory.shrink(Pointer(e)).0,
                                            self.memory.shrink(Pointer(t)).0,
                                            1073741823,
                                            r == EXPR_SUB,
                                        ),
                                );
                                self.memory.set_shrink(Pointer(e), t11);
                            } else if self.memory.subtype(Pointer(e))
                                < self.memory.subtype(Pointer(t))
                                && self.memory.shrink(Pointer(t)) != 0
                            {
                                self.memory
                                    .set_shrink(Pointer(e), self.memory.shrink(Pointer(t)));
                                self.memory
                                    .set_subtype(Pointer(e), self.memory.subtype(Pointer(t)));
                            }
                            self.memory.delete_glue_ref(Pointer(t));
                            if self.memory.stretch(Pointer(e)) == 0 {
                                self.memory.set_type(Pointer(e), Type(NORMAL));
                            }
                            if self.memory.shrink(Pointer(e)) == 0 {
                                self.memory.set_subtype(Pointer(e), NORMAL);
                            }
                        };
                        r = o;
                    };
                    b = self.arith.arith_error;
                    if o != EXPR_NONE {
                        continue 'l22_loop;
                    }
                    if p != 0 {
                        f = e;
                        q = p;
                        e = self.memory.expr_e_field(q);
                        t = self.memory.expr_t_field(q);
                        n = self.memory.expr_n_field(q);
                        s = self.memory.subtype(q) / 4;
                        r = self.memory.subtype(q) % 4;
                        l = CurValLevel(self.memory.type_(q).0);
                        p = self.memory.link(q);
                        self.memory.free_node(q, EXPR_NODE_SIZE);
                        continue 'l40_loop;
                    }
                    self.errors.expand_depth_count -= 1;
                    if b {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.printer
                            .print_nl(
                                StrNumber(264),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(1617, &mut self.equivalents, &mut self.strings);
                        self.errors.help_ptr = 2;
                        self.errors.help_line[1] = StrNumber(2031);
                        self.errors.help_line[0] = StrNumber(1619);
                        self.error()?;
                        if l >= GLUE_VAL {
                            self.memory.delete_glue_ref(Pointer(e));
                            e = MEM_BOT;
                            self.memory
                                .set_glue_ref_count(
                                    Pointer(e),
                                    self.memory.glue_ref_count(Pointer(e)) + 1,
                                );
                        } else {
                            e = 0;
                        };
                    }
                    self.arith.arith_error = a;
                    self.scanner.cur_val = e;
                    self.scanner.cur_val_level = l;
                    break 'l40_loop;
                };
                break 'l22_loop;
            };
            break 'l20_loop;
        };
        Ok(())
    }

    /// Here we declare two trivial procedures in order to avoid mutually
    /// recursive procedures with parameters.
    ///
    /// §1794
    pub fn scan_normal_glue(&mut self) -> Result<(), Exit> {
        self.scan_glue(GLUE_VAL)?;
        Ok(())
    }

    /// §1794
    pub fn scan_mu_glue(&mut self) -> Result<(), Exit> {
        self.scan_glue(MU_VAL)?;
        Ok(())
    }

    /// The token list (balanced text) created by `scan_general_text` begins
    /// at [`link(temp_head)`] and ends at [`cur_val`].  (If `cur_val=temp_head`,
    /// the list is empty.)
    ///
    /// §1690
    ///
    /// [`cur_val`]: field@crate::input::scan::Scanner::cur_val
    /// [`link(temp_head)`]: crate::memory::Memory::link
    pub fn scan_general_text(&mut self) -> Result<(), Exit> {
        let mut s: ScannerStatus = ScannerStatus(0);
        let mut w: Pointer = Pointer(0);
        let mut d: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut unbalance: i32 = 0;
        s = self.input.scanner_status;
        w = self.input.warning_index;
        d = self.input.def_ref;
        self.input.scanner_status = ABSORBING;
        self.input.warning_index = self.input.cur_cs;
        self.input.def_ref = self.get_avail()?;
        self.memory.set_token_ref_count(self.input.def_ref.0, 0);
        p = self.input.def_ref;
        self.scan_left_brace()?;
        unbalance = 1;
        'l40: loop {
            self.get_token()?;
            if self.input.cur_tok < RIGHT_BRACE_LIMIT {
                if self.input.cur_cmd < RIGHT_BRACE {
                    unbalance += 1;
                } else {
                    unbalance -= 1;
                    if unbalance == 0 {
                        break 'l40;
                    }
                };
            }
            q = self.get_avail()?;
            self.memory.set_link(p, q);
            self.memory.set_info(q, self.input.cur_tok);
            p = q;
        };
        q = self.memory.link(self.input.def_ref);
        self.memory.set_link(self.input.def_ref, self.memory.avail);
        self.memory.avail = self.input.def_ref;
        self.memory.dyn_used -= 1;
        if q == 0 {
            self.scanner.cur_val = 4999996;
        } else {
            self.scanner.cur_val = p.0;
        };
        self.memory.set_link(Pointer(4999996), q);
        self.input.scanner_status = s;
        self.input.warning_index = w;
        self.input.def_ref = d;
        Ok(())
    }

    /// §1760
    pub fn pseudo_start(&mut self) -> Result<(), Exit> {
        let mut old_setting: Selector = Selector(0);
        let mut s: StrNumber = StrNumber(0);
        let mut l: PoolPointer = PoolPointer(0);
        let mut m: PoolPointer = PoolPointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut w: FourQuarters = zero();
        let mut nl: i32 = 0;
        let mut sz: i32 = 0;
        self.scan_general_text()?;
        old_setting = self.printer.selector;
        self.printer.selector = NEW_STRING;
        self.token_show(Pointer(4999996));
        self.printer.selector = old_setting;
        self.memory.flush_list(self.memory.link(Pointer(4999996)));
        if self.strings.pool_ptr + 1 > POOL_SIZE {
            return Err(
                Exit::Overflow(StrNumber(259), POOL_SIZE - self.strings.init_pool_ptr.0),
            );
        }
        s = self.strings.make_string()?;
        self.strings.str_pool[self.strings.pool_ptr.index()] = 32;
        l = self.strings.str_start[s.index()];
        nl = self.equivalents.new_line_char();
        p = self.get_avail()?;
        q = p;
        while l < self.strings.pool_ptr {
            m = l;
            while l < self.strings.pool_ptr
                && self.strings.str_pool[l.index()] as i32 != nl
            {
                l += 1;
            }
            sz = (l - m + 7) / 4;
            if sz == 1 {
                sz = 2;
            }
            r = self.get_node(sz)?;
            self.memory.set_link(q, r);
            q = r;
            self.memory.set_info(q, sz);
            while sz > 2 {
                sz -= 1;
                r += 1;
                w.b0 = self.strings.str_pool[m.index()] as i32 as u16;
                w.b1 = self.strings.str_pool[(m + 1).index()] as i32 as u16;
                w.b2 = self.strings.str_pool[(m + 2).index()] as i32 as u16;
                w.b3 = self.strings.str_pool[(m + 3).index()] as i32 as u16;
                self.memory.mem[r.index()].set_qqqq(w);
                m += 4;
            }
            w.b0 = 32;
            w.b1 = 32;
            w.b2 = 32;
            w.b3 = 32;
            if l > m {
                w.b0 = self.strings.str_pool[m.index()] as i32 as u16;
                if l > m + 1 {
                    w.b1 = self.strings.str_pool[(m + 1).index()] as i32 as u16;
                    if l > m + 2 {
                        w.b2 = self.strings.str_pool[(m + 2).index()] as i32 as u16;
                        if l > m + 3 {
                            w.b3 = self.strings.str_pool[(m + 3).index()] as i32 as u16;
                        }
                    }
                }
            }
            self.memory.mem[(r + 1).index()].set_qqqq(w);
            if self.strings.str_pool[l.index()] as i32 == nl {
                l += 1;
            }
        }
        self.memory.set_info(p, self.memory.link(p).0);
        self.memory.set_link(p, self.etex.pseudo_files);
        self.etex.pseudo_files = p;
        self.strings.str_ptr -= 1;
        self.strings.pool_ptr = self.strings.str_start[self.strings.str_ptr.index()];
        self.begin_file_reading()?;
        self.input.line = 0;
        self.input.set_limit(self.input.start());
        self.input.set_loc(self.input.limit() + 1);
        if self.equivalents.tracing_scan_tokens() > 0 {
            if self.printer.term_offset > MAX_PRINT_LINE - 3 {
                self.printer.print_ln();
            } else if self.printer.term_offset > 0 || self.printer.file_offset > 0 {
                self.printer.print_char(32, &mut self.equivalents, &mut self.strings);
            }
            self.input.set_name(19);
            self.printer.print(2013, &mut self.equivalents, &mut self.strings);
            self.input.open_parens += 1;
            self.printer.term_out.flush();
        } else {
            self.input.set_name(18);
        };
        Ok(())
    }

    /// Create an edge node.
    ///
    /// §1726
    pub fn new_edge(&mut self, mut s: i32, mut w: Scaled) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        p = self.get_node(EDGE_NODE_SIZE)?;
        self.memory.set_type(p, EDGE_NODE);
        self.memory.set_subtype(p, s);
        self.memory.set_width(p, w);
        self.memory.set_edge_dist(p, Scaled(0));
        ret = p;
        Ok(ret)
    }

    /// The `reverse` function defined here is responsible to reverse the
    /// nodes of an hlist (segment). The first parameter `this_box` is the enclosing
    /// hlist node, the second parameter `t` is to become the tail of the reversed
    /// list, and the global variable [`temp_ptr`] is the head of the list to be
    /// reversed. Finally `cur_g` and `cur_glue` are the current glue rounding state
    /// variables, to be updated by this function. We remove nodes from the original
    /// list and add them to the head of the new one.
    ///
    /// §1730
    ///
    /// [`temp_ptr`]: field@crate::memory::Memory::temp_ptr
    pub fn reverse(
        &mut self,
        mut this_box: Pointer,
        mut t: Pointer,
        cur_g: &mut Scaled,
        cur_glue: &mut f64,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut l: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut g_order: i32 = 0;
        let mut g_sign: GlueSign = GlueSign(0);
        let mut glue_temp: f64 = 0.0;
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        g_order = self.memory.glue_order(this_box);
        g_sign = self.memory.glue_sign(this_box);
        l = t;
        p = self.memory.temp_ptr;
        m = 0;
        n = 0;
        'l30: loop {
            while p != 0 {
                'l21_loop: loop {
                    if self.memory.is_char_node(p) {
                        loop {
                            self.dvi.f = InternalFontNumber(self.memory.type_(p).0);
                            self.dvi.c = self.memory.subtype(p);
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
                            q = self.memory.link(p);
                            self.memory.set_link(p, l);
                            l = p;
                            p = q;
                            if !self.memory.is_char_node(p) {
                                break;
                            }
                        };
                    } else {
                        'l15: {
                            q = self.memory.link(p);
                            match self.memory.type_(p) {
                                HLIST_NODE | VLIST_NODE | RULE_NODE | KERN_NODE => {
                                    self.dvi.rule_wd = self.memory.width(p);
                                }
                                GLUE_NODE => {
                                    self.dvi.g = self.memory.llink(p);
                                    self.dvi.rule_wd = self.memory.width(self.dvi.g) - *cur_g;
                                    if g_sign != NORMAL {
                                        if g_sign == STRETCHING {
                                            if self.memory.type_(self.dvi.g).0 == g_order {
                                                *cur_glue = *cur_glue
                                                    + self.memory.stretch(self.dvi.g).0 as f64;
                                                glue_temp = self.memory.glue_set(this_box) * *cur_glue;
                                                if glue_temp > 1000000000.0 {
                                                    glue_temp = 1000000000.0;
                                                } else if glue_temp < -1000000000.0 {
                                                    glue_temp = -1000000000.0;
                                                }
                                                *cur_g = Scaled(round(glue_temp));
                                            }
                                        } else if self.memory.subtype(self.dvi.g) == g_order {
                                            *cur_glue = *cur_glue
                                                - self.memory.shrink(self.dvi.g).0 as f64;
                                            glue_temp = self.memory.glue_set(this_box) * *cur_glue;
                                            if glue_temp > 1000000000.0 {
                                                glue_temp = 1000000000.0;
                                            } else if glue_temp < -1000000000.0 {
                                                glue_temp = -1000000000.0;
                                            }
                                            *cur_g = Scaled(round(glue_temp));
                                        }
                                    }
                                    self.dvi.rule_wd += *cur_g;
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
                                LIGATURE_NODE => {
                                    self.memory.flush_node_list(self.memory.lig_ptr(p))?;
                                    self.memory.temp_ptr = p;
                                    p = self.get_avail()?;
                                    self.memory.mem[p.index()] = self
                                        .memory
                                        .mem[(self.memory.temp_ptr + 1).index()];
                                    self.memory.set_link(p, q);
                                    self.memory
                                        .free_node(self.memory.temp_ptr, SMALL_NODE_SIZE);
                                    continue 'l21_loop;
                                }
                                MATH_NODE => {
                                    self.dvi.rule_wd = self.memory.width(p);
                                    if odd(self.memory.subtype(p)) {
                                        if self.memory.info(self.etex.lr_ptr)
                                            != self.memory.end_lr_type(p)
                                        {
                                            self.memory.set_type(p, KERN_NODE);
                                            self.etex.lr_problems += 1;
                                        } else {
                                            self.memory.temp_ptr = self.etex.lr_ptr;
                                            self.etex.lr_ptr = self.memory.link(self.memory.temp_ptr);
                                            self.memory
                                                .set_link(self.memory.temp_ptr, self.memory.avail);
                                            self.memory.avail = self.memory.temp_ptr;
                                            self.memory.dyn_used -= 1;
                                            if n > 0 {
                                                n -= 1;
                                                self.memory.set_subtype(p, self.memory.subtype(p) - 1);
                                            } else {
                                                self.memory.set_type(p, KERN_NODE);
                                                if m > 0 {
                                                    m -= 1;
                                                } else {
                                                    self.memory.free_node(p, SMALL_NODE_SIZE);
                                                    self.memory.set_link(t, q);
                                                    self.memory.set_width(t, self.dvi.rule_wd);
                                                    self.memory
                                                        .set_edge_dist(t, -self.dvi.cur_h - self.dvi.rule_wd);
                                                    break 'l30;
                                                };
                                            };
                                        };
                                    } else {
                                        self.memory.temp_ptr = self.get_avail()?;
                                        self.memory
                                            .set_info(self.memory.temp_ptr, self.memory.end_lr_type(p));
                                        self.memory
                                            .set_link(self.memory.temp_ptr, self.etex.lr_ptr);
                                        self.etex.lr_ptr = self.memory.temp_ptr;
                                        if n > 0 || self.memory.lr_dir(p) != self.etex.cur_dir {
                                            n += 1;
                                            self.memory.set_subtype(p, self.memory.subtype(p) + 1);
                                        } else {
                                            self.memory.set_type(p, KERN_NODE);
                                            m += 1;
                                        };
                                    };
                                }
                                EDGE_NODE => {
                                    return Err(Exit::Confusion(StrNumber(2009)));
                                }
                                _ => {
                                    break 'l15;
                                }
                            };
                            self.dvi.cur_h += self.dvi.rule_wd;
                        };
                        self.memory.set_link(p, l);
                        if self.memory.type_(p) == KERN_NODE {
                            if self.dvi.rule_wd == 0 || l == 0 {
                                self.memory.free_node(p, SMALL_NODE_SIZE);
                                p = l;
                            }
                        }
                        l = p;
                        p = q;
                    };
                    break 'l21_loop;
                };
            }
            if t == 0 && m == 0 && n == 0 {
                break 'l30;
            }
            p = self.new_math(Scaled(0), self.memory.info(self.etex.lr_ptr))?;
            self.etex.lr_problems += 10000;
        };
        ret = l;
        Ok(ret)
    }

    /// The `eTeX_enabled` function simply returns its first argument as
    /// result.  This argument is `true` if an optional e-TeX feature is
    /// currently enabled; otherwise, if the argument is `false`, the function
    /// gives an error message.
    ///
    /// §1663
    pub fn etex_enabled(
        &mut self,
        mut b: bool,
        mut j: CurCmd,
        mut k: i32,
    ) -> Result<bool, Exit> {
        let mut ret: bool = false;
        if !b {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(770, &mut self.equivalents, &mut self.strings);
            self.print_cmd_chr(j, k);
            self.errors.help_ptr = 1;
            self.errors.help_line[0] = StrNumber(1949);
            self.error()?;
        }
        ret = b;
        Ok(ret)
    }

    /// The modifications of TeX required for the display produced by the
    /// `show_save_groups` procedure were first discussed by Donald E. Knuth in
    /// *TUGboat* **11**, 165–170 and 499–511, 1990.
    ///
    /// In order to understand a group type we also have to know its mode.
    /// Since unrestricted horizontal modes are not associated with grouping,
    /// they are skipped when traversing the semantic nest.
    ///
    /// §1686
    pub fn show_save_groups(&mut self) {
        let mut p: i32 = 0;
        let mut m: i32 = 0;
        let mut v: i32 = 0;
        let mut l: i32 = 0;
        let mut c: GroupCode = GroupCode(0);
        let mut a: i32 = 0;
        let mut i: i32 = 0;
        let mut j: CurCmd = CurCmd(0);
        let mut s: StrNumber = StrNumber(0);
        p = self.modes.nest_ptr;
        self.modes.nest[p as usize] = self.modes.cur_list;
        v = self.groups.save_ptr;
        l = self.groups.cur_level;
        c = self.groups.cur_group;
        self.groups.save_ptr = self.groups.cur_boundary;
        self.groups.cur_level -= 1;
        a = 1;
        self.printer.print_nl(StrNumber(347), &mut self.equivalents, &mut self.strings);
        self.printer.print_ln();
        'l30: loop {
            'l40: {
                'l42: {
                    'l41: {
                        self.printer
                            .print_nl(
                                StrNumber(375),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.print_group(true);
                        if self.groups.cur_group == BOTTOM_LEVEL {
                            break 'l30;
                        }
                        loop {
                            m = self.modes.nest[p as usize].mode_field;
                            if p > 0 {
                                p -= 1;
                            } else {
                                m = VMODE;
                            };
                            if m != HMODE {
                                break;
                            }
                        };
                        self.printer
                            .print(288, &mut self.equivalents, &mut self.strings);
                        match self.groups.cur_group {
                            SIMPLE_GROUP => {
                                p += 1;
                                break 'l42;
                            }
                            HBOX_GROUP | ADJUSTED_HBOX_GROUP => {
                                s = StrNumber(1464);
                            }
                            VBOX_GROUP => {
                                s = StrNumber(1372);
                            }
                            VTOP_GROUP => {
                                s = StrNumber(1463);
                            }
                            ALIGN_GROUP => {
                                if a == 0 {
                                    if m == -1 {
                                        s = StrNumber(590);
                                    } else {
                                        s = StrNumber(609);
                                    };
                                    a = 1;
                                    break 'l41;
                                } else {
                                    if a == 1 {
                                        self.printer
                                            .print(1987, &mut self.equivalents, &mut self.strings);
                                    } else {
                                        self.printer
                                            .print_esc(
                                                StrNumber(1298),
                                                &mut self.equivalents,
                                                &mut self.strings,
                                            );
                                    };
                                    if p >= a {
                                        p -= a;
                                    }
                                    a = 0;
                                    break 'l40;
                                };
                            }
                            NO_ALIGN_GROUP => {
                                p += 1;
                                a = -1;
                                self.printer
                                    .print_esc(
                                        StrNumber(597),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                break 'l42;
                            }
                            OUTPUT_GROUP => {
                                self.printer
                                    .print_esc(
                                        StrNumber(409),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                break 'l40;
                            }
                            MATH_GROUP => {
                                break 'l42;
                            }
                            DISC_GROUP | MATH_CHOICE_GROUP => {
                                if self.groups.cur_group == DISC_GROUP {
                                    self.printer
                                        .print_esc(
                                            StrNumber(360),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                } else {
                                    self.printer
                                        .print_esc(
                                            StrNumber(595),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                };
                                for i0 in 1..=3 {
                                    i = i0;
                                    if i <= self.groups.saved(-2) {
                                        self.printer
                                            .print(1258, &mut self.equivalents, &mut self.strings);
                                    }
                                }
                                break 'l42;
                            }
                            INSERT_GROUP => {
                                if self.groups.saved(-2) == 255 {
                                    self.printer
                                        .print_esc(
                                            StrNumber(363),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                } else {
                                    self.printer
                                        .print_esc(
                                            StrNumber(339),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                    self.printer
                                        .print_int(
                                            self.groups.saved(-2),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                };
                                break 'l42;
                            }
                            VCENTER_GROUP => {
                                s = StrNumber(610);
                                break 'l41;
                            }
                            SEMI_SIMPLE_GROUP => {
                                p += 1;
                                self.printer
                                    .print_esc(
                                        StrNumber(580),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                break 'l40;
                            }
                            MATH_SHIFT_GROUP => {
                                if m == MMODE {
                                    self.printer
                                        .print_char(36, &mut self.equivalents, &mut self.strings);
                                } else if self.modes.nest[p as usize].mode_field == MMODE {
                                    self.print_cmd_chr(EQ_NO, self.groups.saved(-2));
                                    break 'l40;
                                }
                                self.printer
                                    .print_char(36, &mut self.equivalents, &mut self.strings);
                                break 'l40;
                            }
                            MATH_LEFT_GROUP => {
                                if self
                                    .memory
                                    .type_(self.modes.nest[(p + 1) as usize].etex_aux_field)
                                    == LEFT_NOAD
                                {
                                    self.printer
                                        .print_esc(
                                            StrNumber(1274),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                } else {
                                    self.printer
                                        .print_esc(
                                            StrNumber(1276),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                };
                                break 'l40;
                            }
                            _ => {}
                        };
                        i = self.groups.saved(-4);
                        if i != 0 {
                            if i < 1073741824 {
                                if (self.modes.nest[p as usize].mode_field).abs() == VMODE {
                                    j = HMOVE;
                                } else {
                                    j = VMOVE;
                                };
                                if i > 0 {
                                    self.print_cmd_chr(j, 0);
                                } else {
                                    self.print_cmd_chr(j, 1);
                                };
                                self.equivalents
                                    .print_scaled(
                                        Scaled((i).abs()),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(314, &mut self.equivalents, &mut self.strings);
                            } else if i < 1073807360 {
                                if i >= 1073774592 {
                                    self.printer
                                        .print_esc(
                                            StrNumber(1580),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                    i -= 32768;
                                }
                                self.printer
                                    .print_esc(
                                        StrNumber(607),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print_int(
                                        i - 1073741824,
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print_char(61, &mut self.equivalents, &mut self.strings);
                            } else {
                                self.print_cmd_chr(LEADER_SHIP, i - 1073807261);
                            };
                        }
                    };
                    self.printer.print_esc(s, &mut self.equivalents, &mut self.strings);
                    if self.groups.saved(-2) != 0 {
                        self.printer
                            .print_char(32, &mut self.equivalents, &mut self.strings);
                        if self.groups.saved(-3) == EXACTLY {
                            self.printer
                                .print(1234, &mut self.equivalents, &mut self.strings);
                        } else {
                            self.printer
                                .print(1235, &mut self.equivalents, &mut self.strings);
                        };
                        self.equivalents
                            .print_scaled(
                                Scaled(self.groups.saved(-2)),
                                &mut self.printer,
                                &mut self.strings,
                            );
                        self.printer
                            .print(314, &mut self.equivalents, &mut self.strings);
                    }
                };
                self.printer.print_char(123, &mut self.equivalents, &mut self.strings);
            };
            self.printer.print_char(41, &mut self.equivalents, &mut self.strings);
            self.groups.cur_level -= 1;
            self.groups.cur_group = GroupCode(
                self.groups.save_level(self.groups.save_ptr),
            );
            self.groups.save_ptr = self.groups.save_index(self.groups.save_ptr);
        };
        self.groups.save_ptr = v;
        self.groups.cur_level = l;
        self.groups.cur_group = c;
    }

    /// When calculating the natural width, `w`, of the final line preceding
    /// the display, we may have to copy all or part of its hlist.  We copy,
    /// however, only those parts of the original list that are relevant for the
    /// computation of [`pre_display_size`].
    ///
    /// §1740
    ///
    /// [`pre_display_size`]: crate::equivalents::Equivalents::pre_display_size
    pub fn just_copy(
        &mut self,
        mut p: Pointer,
        mut h: Pointer,
        mut t: Pointer,
    ) -> Result<(), Exit> {
        let mut r: Pointer = Pointer(0);
        let mut words: i32 = 0;
        while p != 0 {
            'l45: {
                'l40: {
                    words = 1;
                    if self.memory.is_char_node(p) {
                        r = self.get_avail()?;
                    } else {
                        match self.memory.type_(p) {
                            HLIST_NODE | VLIST_NODE => {
                                r = self.get_node(BOX_NODE_SIZE)?;
                                self.memory.mem[(r + 6).index()] = self
                                    .memory
                                    .mem[(p + 6).index()];
                                self.memory.mem[(r + 5).index()] = self
                                    .memory
                                    .mem[(p + 5).index()];
                                words = 5;
                                self.memory.set_list_ptr(r, Pointer(0));
                            }
                            RULE_NODE => {
                                r = self.get_node(RULE_NODE_SIZE)?;
                                words = RULE_NODE_SIZE;
                            }
                            LIGATURE_NODE => {
                                r = self.get_avail()?;
                                self.memory.mem[r.index()] = self
                                    .memory
                                    .mem[(p + 1).index()];
                                break 'l40;
                            }
                            KERN_NODE | MATH_NODE => {
                                r = self.get_node(SMALL_NODE_SIZE)?;
                                words = SMALL_NODE_SIZE;
                            }
                            GLUE_NODE => {
                                r = self.get_node(SMALL_NODE_SIZE)?;
                                self.memory
                                    .set_glue_ref_count(
                                        self.memory.llink(p),
                                        self.memory.glue_ref_count(self.memory.llink(p)) + 1,
                                    );
                                self.memory.set_llink(r, self.memory.llink(p));
                                self.memory.set_rlink(r, Pointer(0));
                            }
                            WHATSIT_NODE => {
                                match self.memory.subtype(p) {
                                    OPEN_NODE => {
                                        r = self.get_node(OPEN_NODE_SIZE)?;
                                        words = OPEN_NODE_SIZE;
                                    }
                                    WRITE_NODE | SPECIAL_NODE | 4 => {
                                        r = self.get_node(WRITE_NODE_SIZE)?;
                                        self.memory
                                            .set_token_ref_count(
                                                self.memory.write_tokens(p).0,
                                                self.memory.token_ref_count(self.memory.write_tokens(p).0)
                                                    + 1,
                                            );
                                        words = WRITE_NODE_SIZE;
                                    }
                                    CLOSE_NODE | LANGUAGE_NODE => {
                                        r = self.get_node(SMALL_NODE_SIZE)?;
                                        words = SMALL_NODE_SIZE;
                                    }
                                    7 | 8 => {
                                        r = self.get_node(WRITE_NODE_SIZE)?;
                                        self.memory
                                            .set_token_ref_count(
                                                self.memory.pdf_literal_data(p),
                                                self.memory.token_ref_count(self.memory.pdf_literal_data(p))
                                                    + 1,
                                            );
                                        words = WRITE_NODE_SIZE;
                                    }
                                    40 => {
                                        if self.memory.pdf_colorstack_cmd(p) <= 1 {
                                            r = self.get_node(3)?;
                                            self.memory
                                                .set_token_ref_count(
                                                    self.memory.pdf_colorstack_data(p),
                                                    self
                                                        .memory
                                                        .token_ref_count(self.memory.pdf_colorstack_data(p)) + 1,
                                                );
                                            words = 3;
                                        } else {
                                            r = self.get_node(2)?;
                                            words = 2;
                                        };
                                    }
                                    41 => {
                                        r = self.get_node(2)?;
                                        self.memory
                                            .set_token_ref_count(
                                                self.memory.pdf_setmatrix_data(p),
                                                self
                                                    .memory
                                                    .token_ref_count(self.memory.pdf_setmatrix_data(p)) + 1,
                                            );
                                        words = 2;
                                    }
                                    42 => {
                                        r = self.get_node(2)?;
                                        words = 2;
                                    }
                                    43 => {
                                        r = self.get_node(2)?;
                                        words = 2;
                                    }
                                    10 => {
                                        r = self.get_node(2)?;
                                        words = 2;
                                    }
                                    12 => {
                                        r = self.get_node(5)?;
                                        words = 5;
                                    }
                                    14 => {
                                        r = self.get_node(5)?;
                                        words = 5;
                                    }
                                    15 => {
                                        r = self.get_node(7)?;
                                        self.memory
                                            .set_token_ref_count(
                                                self.memory.pdf_annot_data(p),
                                                self.memory.token_ref_count(self.memory.pdf_annot_data(p))
                                                    + 1,
                                            );
                                        words = 7;
                                    }
                                    16 => {
                                        r = self.get_node(7)?;
                                        self.memory.set_pdf_height(r, self.memory.pdf_height(p));
                                        self.memory.set_pdf_depth(r, self.memory.pdf_depth(p));
                                        self.memory.set_pdf_width(r, self.memory.pdf_width(p));
                                        self.memory
                                            .set_pdf_link_attr(r, self.memory.pdf_link_attr(p));
                                        if self.memory.pdf_link_attr(r) != 0 {
                                            self.memory
                                                .set_token_ref_count(
                                                    self.memory.pdf_link_attr(r),
                                                    self.memory.token_ref_count(self.memory.pdf_link_attr(r))
                                                        + 1,
                                                );
                                        }
                                        self.memory
                                            .set_pdf_link_action(r, self.memory.pdf_link_action(p));
                                        self.memory
                                            .set_pdf_action_refcount(
                                                self.memory.pdf_link_action(r),
                                                self
                                                    .memory
                                                    .pdf_action_refcount(self.memory.pdf_link_action(r)) + 1,
                                            );
                                        self.memory
                                            .set_pdf_link_objnum(r, self.memory.pdf_link_objnum(p));
                                    }
                                    17 => {
                                        r = self.get_node(SMALL_NODE_SIZE)?;
                                    }
                                    19 => {
                                        r = self.get_node(7)?;
                                        if self.memory.pdf_dest_named_id(p) > 0 {
                                            self.memory
                                                .set_token_ref_count(
                                                    self.memory.pdf_dest_id(p),
                                                    self.memory.token_ref_count(self.memory.pdf_dest_id(p)) + 1,
                                                );
                                        }
                                        words = 7;
                                    }
                                    20 | 21 => {
                                        r = self.get_node(7)?;
                                        if self.memory.pdf_thread_named_id(p) > 0 {
                                            self.memory
                                                .set_token_ref_count(
                                                    self.memory.pdf_thread_id(p),
                                                    self.memory.token_ref_count(self.memory.pdf_thread_id(p))
                                                        + 1,
                                                );
                                        }
                                        if self.memory.pdf_thread_attr(p) != 0 {
                                            self.memory
                                                .set_token_ref_count(
                                                    self.memory.pdf_thread_attr(p),
                                                    self.memory.token_ref_count(self.memory.pdf_thread_attr(p))
                                                        + 1,
                                                );
                                        }
                                        words = 7;
                                    }
                                    22 => {
                                        r = self.get_node(SMALL_NODE_SIZE)?;
                                    }
                                    23 => {
                                        r = self.get_node(SMALL_NODE_SIZE)?;
                                    }
                                    36 => {
                                        r = self.get_node(SMALL_NODE_SIZE)?;
                                    }
                                    37 => {
                                        self.memory
                                            .set_glue_ref_count(
                                                self.memory.snap_glue_ptr(p),
                                                self.memory.glue_ref_count(self.memory.snap_glue_ptr(p)) + 1,
                                            );
                                        r = self.get_node(3)?;
                                        words = 3;
                                    }
                                    38 => {
                                        r = self.get_node(SMALL_NODE_SIZE)?;
                                    }
                                    45 => {
                                        r = self.get_node(SMALL_NODE_SIZE)?;
                                    }
                                    46 => {
                                        r = self.get_node(SMALL_NODE_SIZE)?;
                                    }
                                    47 => {
                                        r = self.get_node(SMALL_NODE_SIZE)?;
                                    }
                                    48 => {
                                        r = self.get_node(SMALL_NODE_SIZE)?;
                                    }
                                    49 => {
                                        r = self.get_node(SMALL_NODE_SIZE)?;
                                    }
                                    _ => {
                                        return Err(Exit::Confusion(StrNumber(1892)));
                                    }
                                };
                            }
                            _ => {
                                break 'l45;
                            }
                        };
                    };
                    while words > 0 {
                        words -= 1;
                        self.memory.mem[(r + words).index()] = self
                            .memory
                            .mem[(p + words).index()];
                    }
                };
                self.memory.set_link(h, r);
                h = r;
            };
            p = self.memory.link(p);
        }
        self.memory.set_link(h, t);
        Ok(())
    }

    /// §1745
    pub fn just_reverse(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut l: Pointer = Pointer(0);
        let mut t: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        'l30: {
            'l40: {
                m = 0;
                n = 0;
                if self.memory.link(Pointer(4999996)) == 0 {
                    self.just_copy(self.memory.link(p), Pointer(4999996), Pointer(0))?;
                    q = self.memory.link(Pointer(4999996));
                } else {
                    q = self.memory.link(p);
                    self.memory.set_link(p, Pointer(0));
                    self.memory.flush_node_list(self.memory.link(Pointer(4999996)))?;
                };
                t = self.new_edge(self.etex.cur_dir, Scaled(0))?;
                l = t;
                self.etex.cur_dir = 1 - self.etex.cur_dir;
                while q != 0 {
                    if self.memory.is_char_node(q) {
                        loop {
                            p = q;
                            q = self.memory.link(p);
                            self.memory.set_link(p, l);
                            l = p;
                            if !self.memory.is_char_node(q) {
                                break;
                            }
                        };
                    } else {
                        p = q;
                        q = self.memory.link(p);
                        if self.memory.type_(p) == MATH_NODE {
                            if odd(self.memory.subtype(p)) {
                                if self.memory.info(self.etex.lr_ptr)
                                    != self.memory.end_lr_type(p)
                                {
                                    self.memory.set_type(p, KERN_NODE);
                                    self.etex.lr_problems += 1;
                                } else {
                                    self.memory.temp_ptr = self.etex.lr_ptr;
                                    self.etex.lr_ptr = self.memory.link(self.memory.temp_ptr);
                                    self.memory
                                        .set_link(self.memory.temp_ptr, self.memory.avail);
                                    self.memory.avail = self.memory.temp_ptr;
                                    self.memory.dyn_used -= 1;
                                    if n > 0 {
                                        n -= 1;
                                        self.memory.set_subtype(p, self.memory.subtype(p) - 1);
                                    } else {
                                        if m > 0 {
                                            m -= 1;
                                        } else {
                                            break 'l40;
                                        };
                                        self.memory.set_type(p, KERN_NODE);
                                    };
                                };
                            } else {
                                self.memory.temp_ptr = self.get_avail()?;
                                self.memory
                                    .set_info(self.memory.temp_ptr, self.memory.end_lr_type(p));
                                self.memory
                                    .set_link(self.memory.temp_ptr, self.etex.lr_ptr);
                                self.etex.lr_ptr = self.memory.temp_ptr;
                                if n > 0 || self.memory.lr_dir(p) != self.etex.cur_dir {
                                    n += 1;
                                    self.memory.set_subtype(p, self.memory.subtype(p) + 1);
                                } else {
                                    self.memory.set_type(p, KERN_NODE);
                                    m += 1;
                                };
                            };
                        }
                        self.memory.set_link(p, l);
                        l = p;
                    };
                }
                break 'l30;
            };
            self.memory.set_width(t, self.memory.width(p));
            self.memory.set_link(t, q);
            self.memory.free_node(p, SMALL_NODE_SIZE);
        };
        self.memory.set_link(Pointer(4999996), l);
        Ok(())
    }

    /// The `app_display` procedure used to append the displayed equation
    /// and/or equation number to the current vertical list has three
    /// parameters:  the prototype box, the hbox to be appended, and the
    /// displacement of the hbox in the display line.
    ///
    /// §1751
    pub fn app_display(
        &mut self,
        mut j: Pointer,
        mut b: Pointer,
        mut d: Scaled,
    ) -> Result<(), Exit> {
        let mut z: Scaled = Scaled(0);
        let mut s: Scaled = Scaled(0);
        let mut e: Scaled = Scaled(0);
        let mut x: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut t: Pointer = Pointer(0);
        let mut u: Pointer = Pointer(0);
        s = self.equivalents.display_indent();
        x = self.equivalents.pre_display_direction();
        if x == 0 {
            self.memory.set_shift_amount(b, s + d);
        } else {
            z = self.equivalents.display_width();
            p = b;
            if x > 0 {
                e = z - d - self.memory.width(p);
            } else {
                e = d;
                d = z - e - self.memory.width(p);
            };
            if j != 0 {
                b = self.copy_node_list(j)?;
                self.memory.set_height(b, self.memory.height(p));
                self.memory.set_depth(b, self.memory.depth(p));
                s -= self.memory.shift_amount(b);
                d += s;
                e = e + self.memory.width(b) - z - s;
            }
            if self.memory.box_lr(p) == DLIST {
                q = p;
            } else {
                r = self.memory.list_ptr(p);
                self.memory.free_node(p, BOX_NODE_SIZE);
                if r == 0 {
                    return Err(Exit::Confusion(StrNumber(2011)));
                }
                if x > 0 {
                    p = r;
                    loop {
                        q = r;
                        r = self.memory.link(r);
                        if r == 0 {
                            break;
                        }
                    };
                } else {
                    p = Pointer(0);
                    q = r;
                    loop {
                        t = self.memory.link(r);
                        self.memory.set_link(r, p);
                        p = r;
                        r = t;
                        if r == 0 {
                            break;
                        }
                    };
                };
            };
            if j == 0 {
                r = self.new_kern(Scaled(0))?;
                t = self.new_kern(Scaled(0))?;
            } else {
                r = self.memory.list_ptr(b);
                t = self.memory.link(r);
            };
            u = self.new_math(Scaled(0), END_M_CODE)?;
            if self.memory.type_(t) == GLUE_NODE {
                j = self.new_skip_param(RIGHT_SKIP_CODE)?;
                self.memory.set_link(q, j);
                self.memory.set_link(j, u);
                j = self.memory.llink(t);
                self.memory.set_type(self.memory.temp_ptr, self.memory.type_(j));
                self.memory.set_subtype(self.memory.temp_ptr, self.memory.subtype(j));
                self.memory.set_width(self.memory.temp_ptr, e - self.memory.width(j));
                self.memory.set_stretch(self.memory.temp_ptr, -self.memory.stretch(j));
                self.memory.set_shrink(self.memory.temp_ptr, -self.memory.shrink(j));
                self.memory.set_link(u, t);
            } else {
                self.memory.set_width(t, e);
                self.memory.set_link(t, u);
                self.memory.set_link(q, t);
            };
            u = self.new_math(Scaled(0), BEGIN_M_CODE)?;
            if self.memory.type_(r) == GLUE_NODE {
                j = self.new_skip_param(LEFT_SKIP_CODE)?;
                self.memory.set_link(u, j);
                self.memory.set_link(j, p);
                j = self.memory.llink(r);
                self.memory.set_type(self.memory.temp_ptr, self.memory.type_(j));
                self.memory.set_subtype(self.memory.temp_ptr, self.memory.subtype(j));
                self.memory.set_width(self.memory.temp_ptr, d - self.memory.width(j));
                self.memory.set_stretch(self.memory.temp_ptr, -self.memory.stretch(j));
                self.memory.set_shrink(self.memory.temp_ptr, -self.memory.shrink(j));
                self.memory.set_link(r, u);
            } else {
                self.memory.set_width(r, d);
                self.memory.set_link(r, p);
                self.memory.set_link(u, r);
                if j == 0 {
                    b = self.hpack(u, Scaled(0), ADDITIONAL)?;
                    self.memory.set_shift_amount(b, s);
                } else {
                    self.memory.set_list_ptr(b, u);
                };
            };
        };
        self.append_to_vlist(b)?;
        Ok(())
    }
}
