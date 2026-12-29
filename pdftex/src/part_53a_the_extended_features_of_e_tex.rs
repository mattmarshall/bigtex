//! Part 53a: The extended features of e-TeX
//!
//! # §1655
//!
//! The program has two modes of operation:  (1) In TeX compatibility mode
//! it fully deserves the name TeX and there are neither extended features
//! nor additional primitive commands.  There are, however, a few
//! modifications that would be legitimate in any implementation of TeX such as, e.g., preventing inadequate results of the glue to `DVI`
//! unit conversion during `ship_out`.  (2) In extended mode there are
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
//! # §1656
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
//! # §1664
//!
//! First we implement the additional e-TeX parameters in the table of
//! equivalents.
//!
//! # §1667
//!
//! In order to handle `\everyeof` we need an array `eof_seen` of
//! boolean variables.
//!
//! # §1670
//!
//! The `\currentgrouplevel` and `\currentgrouptype` commands return
//! the current level of grouping and the type of the current group
//! respectively.
//!
//! # §1673
//!
//! The `\currentiflevel`, `\currentiftype`, and
//! `\currentifbranch` commands return the current level of conditionals
//! and the type and branch of the current conditional.
//!
//! # §1676
//!
//! The `\fontcharwd`, `\fontcharht`, `\fontchardp`, and
//! `\fontcharic` commands return information about a character in a
//! font.
//!
//! # §1679
//!
//! The `\parshapedimen`, `\parshapeindent`, and `\parshapelength`
//! commands return the indent and length parameters of the current
//! `\parshape` specification.
//!
//! # §1682
//!
//! The `\showgroups` command displays all currently active grouping
//! levels.
//!
//! # §1689
//!
//! The `scan_general_text` procedure is much like `scan_toks(false,false)`,
//! but will be invoked via `expand`, i.e., recursively.
//!
//! # §1691
//!
//! The `\showtokens` command displays a token list.
//!
//! # §1693
//!
//! The `\unexpanded` primitive prevents expansion of tokens much as
//! the result from `\the` applied to a token variable.  The
//! `\detokenize` primitive converts a token list into a list of
//! character tokens much as if the token list were written to a file.  We
//! use the fact that the command modifiers for `\unexpanded` and
//! `\detokenize` are odd whereas those for `\the` and `\showthe`
//! are even.
//!
//! # §1696
//!
//! The `\showifs` command displays all currently active conditionals.
//!
//! # §1699
//!
//! The `\interactionmode` primitive allows to query and set the
//! interaction mode.
//!
//! # §1704
//!
//! The `middle` feature of e-TeX allows one ore several `\middle`
//! delimiters to appear between `\left` and `\right`.
//!
//! # §1706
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
//! `hlist_out` when each of them is multiplied by a large `glue_set` value.
//!
//! ~~~text
//! Since this ``glue rounding'' depends on state variables |cur_g| and
//! |cur_glue| and \TeXXeT\ is supposed to emulate the behavior of \TeXeT\
//! (plus a suitable postprocessor) as close as possible the glue rounding
//! cannot be postponed until (segments of) an hlist has been reversed.
//! ~~~
//!
//! The code below is invoked after the effective width, `rule_wd`, of a glue
//! node has been computed. The glue node is either converted into a kern node
//! or, for leaders, the glue specification is replaced by an equivalent rigid
//! one; the subtype of the glue node remains unchanged.
//!
//! # §1707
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
//! # §1711
//!
//! An hbox with subtype dlist will never be reversed, even when embedded
//! in right-to-left text.
//!
//! # §1712
//!
//! A number of routines are based on a stack of one-word nodes whose
//! `info` fields contain `end_M_code`, `end_L_code`, or `end_R_code`.  The
//! top of the stack is pointed to by `LR_ptr`.
//!
//! When the stack manipulation macros of this section are used below,
//! variable `LR_ptr` might be the global variable declared here for `hpack`
//! and `ship_out`, or might be local to `post_line_break`.
//!
//! # §1716
//!
//! We use the fact that `q` now points to the node with `\rightskip` glue.
//!
//! # §1724
//!
//! Breaking a paragraph into lines while TeX--XeT is disabled may result
//! in lines with unpaired math nodes.  Such hlists are silently accepted
//! in the absence of text direction directives.
//!
//! # §1728
//!
//! We detach the hlist, start a new one consisting of just one kern node,
//! append the reversed list, and set the width of the kern node.
//!
//! # §1729
//!
//! We detach the remainder of the hlist, replace the math node by
//! an edge node, and append the reversed hlist segment to it; the tail of
//! the reversed segment is another edge node and the remainder of the
//! original list is attached to it.
//!
//! # §1733
//!
//! Here we compute the effective width of a glue node as in `hlist_out`.
//!
//! # §1734
//!
//! A ligature node is replaced by a char node.
//!
//! # §1735
//!
//! Math nodes in an inner reflected segment are modified, those at the
//! outer level are changed into kern nodes.
//!
//! # §1736
//!
//! Finally we have found the end of the hlist segment to be reversed; the
//! final math node is released and the remaining list attached to the
//! edge node terminating the reversed segment.
//!
//! # §1738
//!
//! Some special actions are required for displayed equation in paragraphs
//! with mixed direction texts.  First of all we have to set the text
//! direction preceding the display.
//!
//! # §1741
//!
//! When the final line ends with R-text, the value `w` refers to the line
//! reflected with respect to the left edge of the enclosing vertical list.
//!
//! # §1743
//!
//! In the presence of text direction directives we assume that any LR
//! problems have been fixed by the `hpack` routine.  If the final line
//! contains, however, text direction directives while TeX--XeT is disabled,
//! then we set `w:=max_dimen`.
//!
//! # §1747
//!
//! The prototype box is an hlist node with the width, glue set, and shift
//! amount of `just_box`, i.e., the last line preceding the display.  Its
//! hlist reflects the current `\leftskip` and `\rightskip`.
//!
//! # §1748
//!
//! At the end of a displayed equation we retrieve the prototype box.
//!
//! # §1752
//!
//! Here we construct the hlist for the display, starting with node `p`
//! and ending with node `q`. We also set `d` and `e` to the amount of
//! kerning to be added before and after the hlist (adjusted for the
//! prototype box).
//!
//! # §1753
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
//! # §1754
//!
//! The `scan_tokens` feature of e-TeX defines the `\scantokens`
//! primitive.
//!
//! # §1757
//!
//! The global variable `pseudo_files` is used to maintain a stack of
//! pseudo files.  The `info` field of each pseudo file points to a linked
//! list of variable size nodes representing lines not yet processed: the
//! `info` field of the first word contains the size of this node, all the
//! following words contain ASCII codes.
//!
//! # §1759
//!
//! The `pseudo_start` procedure initiates reading from a pseudo file.
//!
//! # §1769
//!
//! Here we define the additional conditionals of e-TeX as well as the
//! `\unless` prefix.
//!
//! # §1772
//!
//! The result of a boolean condition is reversed when the conditional is
//! preceded by `\unless`.
//!
//! # §1773
//!
//! The conditional `\ifdefined` tests if a control sequence is
//! defined.
//!
//! We need to reset `scanner_status`, since `\outer` control sequences
//! are allowed, but we might be scanning a macro definition or preamble.
//!
//! # §1774
//!
//! The conditional `\ifcsname` is equivalent to `{\expandafter`
//! `}\expandafter` `\ifdefined` `\csname`, except that no new
//! control sequence will be entered into the hash table (once all tokens
//! preceding the mandatory `\endcsname` have been expanded).
//!
//! # §1776
//!
//! The conditional `\iffontchar` tests the existence of a character in
//! a font.
//!
//! # §1777
//!
//! The `protected` feature of e-TeX defines the `\protected` prefix
//! command for macro definitions.  Such macros are protected against
//! expansions when lists of expanded tokens are built, e.g., for `\edef`
//! or during `\write`.
//!
//! # §1780
//!
//! A group entered (or a conditional started) in one file may end in a
//! different file.  Such slight anomalies, although perfectly legitimate,
//! may cause errors that are difficult to locate.  In order to be able to
//! give a warning message when such anomalies occur, e-TeX uses the
//! `grp_stack` and `if_stack` arrays to record the initial `cur_boundary`
//! and `cond_ptr` values for each input file.
//!
//! # §1782
//!
//! This code scans the input stack in order to determine the type of the
//! current input file.
//!
//! # §1785
//!
//! Here are the additional e-TeX primitives for expressions.
//!
//! # §1787
//!
//! This code for reducing `cur_val_level` and/or negating the
//! result is similar to the one for all the other cases of
//! `scan_something_internal`, with the difference that `scan_expr` has
//! already increased the reference count of a glue specification.
//!
//! # §1790
//!
//! Evaluating an expression is a recursive process:  When the left
//! parenthesis of a subexpression is scanned we descend to the next level
//! of recursion; the previous level is resumed with the matching right
//! parenthesis.
//!
//! # §1795
//!
//! Parenthesized subexpressions can be inside expressions, and this
//! nesting has a stack.  Seven local variables represent the top of the
//! expression stack:  `p` points to pushed-down entries, if any; `l`
//! specifies the type of expression currently being evaluated; `e` is the
//! expression so far and `r` is the state of its evaluation; `t` is the
//! term so far and `s` is the state of its evaluation; finally `n` is the
//! numerator for a combined multiplication and division, if any.
//!
//! # §1797
//!
//! We want to make sure that each term and (intermediate) result is in
//! the proper range.  Integer values must not exceed `infinity`
//! (`2^31-1`) in absolute value, dimensions must not exceed `max_dimen`
//! (`2^30-1`).  We avoid the absolute value of an integer, because this
//! might fail for the value `-2^31` using 32-bit arithmetic.
//!
//! # §1798
//!
//! Applying the factor `f` to the partial term `t` (with the operator
//! `s`) is delayed until the next operator `o` has been scanned.  Here we
//! handle the first factor of a partial term.  A glue spec has to be copied
//! unless the next operator is a right parenthesis; this allows us later on
//! to simply modify the glue components.
//!
//! # §1799
//!
//! When a term `t` has been completed it is copied to, added to, or
//! subtracted from the expression `e`.
//!
//! # §1801
//!
//! We know that `stretch_order(e)>normal` implies `stretch(e)<>0` and
//! `shrink_order(e)>normal` implies `shrink(e)<>0`.
//!
//! # §1802
//!
//! If a multiplication is followed by a division, the two operations are
//! combined into a ‘scaling’ operation.  Otherwise the term `t` is
//! multiplied by the factor `f`.
//!
//! # §1803
//!
//! Here we divide the term `t` by the factor `f`.
//!
//! # §1805
//!
//! Here the term `t` is multiplied by the quotient `n/f`.
//!
//! # §1807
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
//! # §1808
//!
//! The `\gluestretch`, `\glueshrink`, `\gluestretchorder`, and
//! `\glueshrinkorder` commands return the stretch and shrink components
//! and their orders of “infinity” of a glue specification.
//!
//! # §1812
//!
//! The `\mutoglue` and `\gluetomu` commands convert “math” glue
//! into normal glue and vice versa; they allow to manipulate math glue with
//! `\gluestretch` etc.
//!
//! # §1816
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
//! the `fire_up` routine) and the `vsplit` routine maintain the current
//! values of `top_mark`, `first_mark`, `bot_mark`, `split_first_mark`, and
//! `split_bot_mark` for each mark class.  They are accessed as
//! `\topmarks``n` etc., and `\topmarks0` is again synonymous to
//! `\topmark`.  As in TeX the five current marks for mark class zero
//! are realized as `cur_mark` array.  The additional current marks are
//! again realized as tree structure with individual mark classes existing
//! only when needed.
//!
//! # §1817
//!
//! The `scan_register_num` procedure scans a register number that must
//! not exceed 255 in compatibility mode resp. 32767 in extended mode.
//!
//! # §1823
//!
//! The roots of the seven trees for the additional registers and mark
//! classes are kept in the `sa_root` array.  The first six locations must
//! be dumped and undumped; the last one is also known as `sa_mark`.
//!
//! # §1827
//!
//! The array elements for registers are subject to grouping and have an
//! `sa_lev` field (quite analogous to `eq_level`) instead of `sa_used`.
//! Since saved values as well as shorthand definitions (created by e.g.,
//! `\countdef`) refer to the location of the respective array element,
//! we need a reference count that is kept in the `sa_ref` field.  An array
//! element can be deleted (together with all references to it) when its
//! `sa_ref` value is `null` and its value is the default value.
//!
//! Skip, muskip, box, and token registers use two word nodes, their values
//! are stored in the `sa_ptr` field.
//! Count and dimen registers use three word nodes, their
//! values are stored in the `sa_int` resp. `sa_dim` field in the third
//! word; the `sa_ptr` field is used under the name `sa_num` to store
//! the register number.  Mark classes use four word nodes.  The last three
//! words contain the five types of current marks
//!
//! # §1831
//!
//! Here we compute the pointer to the current mark of type `t` and mark
//! class `cur_val`.
//!
//! # §1833
//!
//! At the start of the `vsplit` routine the existing `split_fist_mark`
//! and `split_bot_mark` are discarded.
//!
//! # §1834
//!
//! We use again the fact that `split_first_mark=null` if and only if
//! `split_bot_mark=null`.
//!
//! # §1835
//!
//! At the start of the `fire_up` routine the old `top_mark` and
//! `first_mark` are discarded, whereas the old `bot_mark` becomes the new
//! `top_mark`.  An empty new `top_mark` token list is, however, discarded
//! as well in order that mark class nodes can eventually be released.  We
//! use again the fact that `bot_mark<>null` implies `first_mark<>null`; it
//! also knows that `bot_mark=null` implies `top_mark=first_mark=null`.
//!
//! # §1838
//!
//! Here we use the fact that the five current mark pointers in a mark
//! class node occupy the same locations as the the first five pointers of
//! an index node.  For systems using a run-time switch to distinguish
//! between `VIRTEX` and `INITEX`, the codewords ‘`init…tini`’
//! surrounding the following piece of code should be removed.
//!
//! # §1839
//!
//! The command code `register` is used for ‘`\count`’, ‘`\dimen`’,
//! etc., as well as for references to sparse array elements defined by
//! ‘`\countdef`’, etc.
//!
//! # §1840
//!
//! Similarly the command code `toks_register` is used for ‘`\toks`’ as
//! well as for references to sparse array elements defined by
//! ‘`\toksdef`’.
//!
//! # §1841
//!
//! When a shorthand definition for an element of one of the sparse arrays
//! is destroyed, we must reduce the reference count.
//!
//! # §1842
//!
//! The task to maintain (change, save, and restore) register values is
//! essentially the same when the register is realized as sparse array
//! element or entry in `eqtb`.  The global variable `sa_chain` is the head
//! of a linked list of entries saved at the topmost level `sa_level`; the
//! lists for lower levels are kept in special save stack entries.
//!
//! # §1849
//!
//! When the value of `last_line_fit` is positive, the last line of a
//! (partial) paragraph is treated in a special way and we need additional
//! fields in the active nodes.
//!
//! # §1850
//!
//! The new algorithm for the last line requires that the stretchability of
//! `par_fill_skip` is infinite and the stretchability of `left_skip` plus
//! `right_skip` is finite.
//!
//! # §1852
//!
//! Here we initialize the additional fields of the first active node
//! representing the beginning of the paragraph.
//!
//! # §1853
//!
//! Here we compute the adjustment `g` and badness `b` for a line from `r`
//! to the end of the paragraph.  When any of the criteria for adjustment is
//! violated we fall through to the normal algorithm.
//!
//! The last line must be too short, and have infinite stretch entirely due
//! to `par_fill_skip`.
//!
//! # §1854
//!
//! These badness computations are rather similar to those of the standard
//! algorithm, with the adjustment amount `g` replacing the `shortfall`.
//!
//! # §1856
//!
//! Vanishing values of `shortfall` and `g` indicate that the last line is
//! not adjusted.
//!
//! # §1857
//!
//! For each feasible break we record the shortfall and glue stretch or
//! shrink (or adjustment).
//!
//! # §1858
//!
//! Here we save these data in the active node representing a potential
//! line break.
//!
//! # §1860
//!
//! Here we either reset `do_last_line_fit` or adjust the `par_fill_skip`
//! glue.
//!
//! # §1861
//!
//! When reading `\patterns` while `\savinghyphcodes` is positive
//! the current `lc_code` values are stored together with the hyphenation
//! patterns for the current language.  They will later be used instead of
//! the `lc_code` values for hyphenation purposes.
//!
//! The `lc_code` values are stored in the linked trie analogous to patterns
//! `p_1` of length 1, with `hyph_root=trie_r[0]` replacing `trie_root` and
//! `lc_code(p_1)` replacing the `trie_op` code.  This allows to compress
//! and pack them together with the patterns with minimal changes to the
//! existing code.
//!
//! # §1863
//!
//! We store all nonzero `lc_code` values, overwriting any previously
//! stored values (and possibly wasting a few trie nodes that were used
//! previously and are not needed now).  We always store at least one
//! `lc_code` value such that `hyph_index` (defined below) will not be zero.
//!
//! # §1864
//!
//! We must avoid to “take” location 1, in order to distinguish between
//! `lc_code` values and patterns.
//!
//! # §1865
//!
//! The global variable `hyph_index` will point to the hyphenation codes
//! for the current language.
//!
//! # §1866
//!
//! When `saving_vdiscards` is positive then the glue, kern, and penalty
//! nodes removed by the page builder or by `\vsplit` from the top of a
//! vertical list are saved in special lists instead of being discarded.
//!
//! # §1868
//!
//! The `\pagediscards` and `\splitdiscards` commands share the
//! command code `un_vbox` with `\unvbox` and `\unvcopy`, they are
//! distinguished by their `chr_code` values `last_box_code` and
//! `vsplit_code`.  These `chr_code` values are larger than `box_code` and
//! `copy_code`.
//!
//! # §1871
//!
//! The `\interlinepenalties`, `\clubpenalties`, `\widowpenalties`,
//! and `\displaywidowpenalties` commands allow to define arrays of
//! penalty values to be used instead of the corresponding single values.
use super::*;
/// Number of words in extended active nodes.
///
/// §1849
pub const ACTIVE_NODE_SIZE_EXTENDED: i32 = 5;
/// `2^4·(box_val+1)`.
///
/// §1822
pub const BOX_VAL_LIMIT: i32 = 80;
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
pub const DIMEN_VAL_LIMIT: i32 = 32;
/// A `style_node` does not occur in hlists.
///
/// §1726
pub const EDGE_NODE: i32 = 14;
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
pub const MARK_VAL: i32 = 6;
/// Code for `\mutoglue`.
///
/// §1812
pub const MU_TO_GLUE_CODE: i32 = 37;
/// `2^4·(mu_val+1)`.
///
/// §1822
pub const MU_VAL_LIMIT: i32 = 64;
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
pub const TOK_VAL_LIMIT: i32 = 96;
/// Size of an element with a word value.
///
/// §1827
pub const WORD_NODE_SIZE: i32 = 3;
impl Tex {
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
    /// Is this extended mode?
    ///
    /// §1659
    pub fn etex_ex(&self) -> bool {
        self.etex_mode == 1
    }
    /// §1665
    pub fn every_eof(&self) -> i32 {
        self.equiv(EVERY_EOF_LOC)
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
    /// Text direction of a ‘math node’.
    ///
    /// §1724
    pub fn lr_dir(&self, p: i32) -> i32 {
        self.subtype(p) / R_CODE
    }
    /// New `left_edge` position relative to `cur_h` (after `width` has been taken into account).
    ///
    /// §1726
    pub fn edge_dist(&self, p: i32) -> i32 {
        self.depth(p)
    }
    /// New `left_edge` position relative to `cur_h` (after `width` has been taken into account).
    ///
    /// §1726
    pub fn set_edge_dist(&mut self, p: i32, v: i32) {
        self.set_depth(p, v);
    }
    /// Saved expression so far.
    ///
    /// §1795
    pub fn expr_e_field(&self, p: i32) -> i32 {
        self.mem[(p + 1) as usize].int()
    }
    /// Saved expression so far.
    ///
    /// §1795
    pub fn set_expr_e_field(&mut self, p: i32, v: i32) {
        self.mem[(p + 1) as usize].set_int(v);
    }
    /// Saved term so far.
    ///
    /// §1795
    pub fn expr_t_field(&self, p: i32) -> i32 {
        self.mem[(p + 2) as usize].int()
    }
    /// Saved term so far.
    ///
    /// §1795
    pub fn set_expr_t_field(&mut self, p: i32, v: i32) {
        self.mem[(p + 2) as usize].set_int(v);
    }
    /// Saved numerator.
    ///
    /// §1795
    pub fn expr_n_field(&self, p: i32) -> i32 {
        self.mem[(p + 3) as usize].int()
    }
    /// Saved numerator.
    ///
    /// §1795
    pub fn set_expr_n_field(&mut self, p: i32, v: i32) {
        self.mem[(p + 3) as usize].set_int(v);
    }
    /// Root for mark classes.
    ///
    /// §1823
    pub fn sa_mark(&self) -> i32 {
        self.sa_root[6]
    }
    /// Root for mark classes.
    ///
    /// §1823
    pub fn set_sa_mark(&mut self, v: i32) {
        self.sa_root[6] = v;
    }
    /// Type part of combined type/index.
    ///
    /// §1827
    pub fn sa_type(&self, p: i32) -> i32 {
        self.type_(p) / 16
    }
    /// Reference count of a sparse array element.
    ///
    /// §1827
    pub fn sa_ref(&self, p: i32) -> i32 {
        self.info(p + 1)
    }
    /// Reference count of a sparse array element.
    ///
    /// §1827
    pub fn set_sa_ref(&mut self, p: i32, v: i32) {
        self.set_info(p + 1, v);
    }
    /// A pointer value.
    ///
    /// §1827
    pub fn sa_ptr(&self, p: i32) -> i32 {
        self.link(p + 1)
    }
    /// A pointer value.
    ///
    /// §1827
    pub fn set_sa_ptr(&mut self, p: i32, v: i32) {
        self.set_link(p + 1, v);
    }
    /// An integer.
    ///
    /// §1827
    pub fn sa_int(&self, p: i32) -> i32 {
        self.mem[(p + 2) as usize].int()
    }
    /// An integer.
    ///
    /// §1827
    pub fn set_sa_int(&mut self, p: i32, v: i32) {
        self.mem[(p + 2) as usize].set_int(v);
    }
    /// A dimension (a somewhat esoteric distinction).
    ///
    /// §1827
    pub fn sa_dim(&self, p: i32) -> i32 {
        self.mem[(p + 2) as usize].int()
    }
    /// `\topmarks``n`.
    ///
    /// §1832
    pub fn sa_top_mark(&self, p: i32) -> i32 {
        self.info(p + 1)
    }
    /// `\topmarks``n`.
    ///
    /// §1832
    pub fn set_sa_top_mark(&mut self, p: i32, v: i32) {
        self.set_info(p + 1, v);
    }
    /// `\firstmarks``n`.
    ///
    /// §1832
    pub fn sa_first_mark(&self, p: i32) -> i32 {
        self.link(p + 1)
    }
    /// `\firstmarks``n`.
    ///
    /// §1832
    pub fn set_sa_first_mark(&mut self, p: i32, v: i32) {
        self.set_link(p + 1, v);
    }
    /// `\botmarks``n`.
    ///
    /// §1832
    pub fn sa_bot_mark(&self, p: i32) -> i32 {
        self.info(p + 2)
    }
    /// `\botmarks``n`.
    ///
    /// §1832
    pub fn set_sa_bot_mark(&mut self, p: i32, v: i32) {
        self.set_info(p + 2, v);
    }
    /// `\splitfirstmarks``n`.
    ///
    /// §1832
    pub fn sa_split_first_mark(&self, p: i32) -> i32 {
        self.link(p + 2)
    }
    /// `\splitfirstmarks``n`.
    ///
    /// §1832
    pub fn set_sa_split_first_mark(&mut self, p: i32, v: i32) {
        self.set_link(p + 2, v);
    }
    /// `\splitbotmarks``n`.
    ///
    /// §1832
    pub fn sa_split_bot_mark(&self, p: i32) -> i32 {
        self.info(p + 3)
    }
    /// `\splitbotmarks``n`.
    ///
    /// §1832
    pub fn set_sa_split_bot_mark(&mut self, p: i32, v: i32) {
        self.set_info(p + 3, v);
    }
    /// `shortfall` of this line.
    ///
    /// §1849
    pub fn active_short(&self, p: i32) -> i32 {
        self.mem[(p + 3) as usize].int()
    }
    /// `shortfall` of this line.
    ///
    /// §1849
    pub fn set_active_short(&mut self, p: i32, v: i32) {
        self.mem[(p + 3) as usize].set_int(v);
    }
    /// Corresponding glue stretch or shrink.
    ///
    /// §1849
    pub fn active_glue(&self, p: i32) -> i32 {
        self.mem[(p + 4) as usize].int()
    }
    /// Corresponding glue stretch or shrink.
    ///
    /// §1849
    pub fn set_active_glue(&mut self, p: i32, v: i32) {
        self.mem[(p + 4) as usize].set_int(v);
    }
    /// Root of the linked trie for `hyph_codes`.
    ///
    /// §1861
    pub fn hyph_root(&self) -> i32 {
        self.trie_r[0]
    }
    /// Root of the linked trie for `hyph_codes`.
    ///
    /// §1861
    pub fn set_hyph_root(&mut self, v: i32) {
        self.trie_r[0] = v;
    }
    /// Last item removed by page builder.
    ///
    /// §1866
    pub fn tail_page_disc(&self) -> i32 {
        self.disc_ptr[0]
    }
    /// Last item removed by page builder.
    ///
    /// §1866
    pub fn set_tail_page_disc(&mut self, v: i32) {
        self.disc_ptr[0] = v;
    }
    /// First item removed by page builder.
    ///
    /// §1866
    pub fn page_disc(&self) -> i32 {
        self.disc_ptr[1]
    }
    /// First item removed by page builder.
    ///
    /// §1866
    pub fn set_page_disc(&mut self, v: i32) {
        self.disc_ptr[1] = v;
    }
    /// First item removed by `\vsplit`.
    ///
    /// §1866
    pub fn split_disc(&self) -> i32 {
        self.disc_ptr[2]
    }
    /// First item removed by `\vsplit`.
    ///
    /// §1866
    pub fn set_split_disc(&mut self, v: i32) {
        self.disc_ptr[2] = v;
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
    /// Print register number.
    ///
    /// The `print_sa_num` procedure prints the register number corresponding
    /// to an array element.
    ///
    /// §1829
    pub fn print_sa_num(&mut self, mut q: i32) {
        let mut n: i32 = 0;
        if self.type_(q) < DIMEN_VAL_LIMIT {
            n = self.sa_ptr(q);
        } else {
            n = self.type_(q) % 16;
            q = self.link(q);
            n += 16 * self.type_(q);
            q = self.link(q);
            n += 256 * (self.type_(q) + 16 * self.type_(self.link(q)));
        };
        self.print_int(n);
    }
    /// The `print_group` procedure prints the current level of grouping and
    /// the name corresponding to `cur_group`.
    ///
    /// §1668
    pub fn print_group(&mut self, mut e: bool) {
        match self.cur_group {
            BOTTOM_LEVEL => {
                self.print(1961);
                return;
            }
            SIMPLE_GROUP | SEMI_SIMPLE_GROUP => {
                if self.cur_group == SEMI_SIMPLE_GROUP {
                    self.print(1962);
                }
                self.print(1963);
            }
            HBOX_GROUP | ADJUSTED_HBOX_GROUP => {
                if self.cur_group == ADJUSTED_HBOX_GROUP {
                    self.print(1964);
                }
                self.print(1464);
            }
            VBOX_GROUP => {
                self.print(1372);
            }
            VTOP_GROUP => {
                self.print(1463);
            }
            ALIGN_GROUP | NO_ALIGN_GROUP => {
                if self.cur_group == NO_ALIGN_GROUP {
                    self.print(1965);
                }
                self.print(1966);
            }
            OUTPUT_GROUP => {
                self.print(409);
            }
            DISC_GROUP => {
                self.print(1967);
            }
            INSERT_GROUP => {
                self.print(339);
            }
            VCENTER_GROUP => {
                self.print(610);
            }
            MATH_GROUP | MATH_CHOICE_GROUP | MATH_SHIFT_GROUP | MATH_LEFT_GROUP => {
                self.print(354);
                if self.cur_group == MATH_CHOICE_GROUP {
                    self.print(1968);
                } else if self.cur_group == MATH_SHIFT_GROUP {
                    self.print(1969);
                } else if self.cur_group == MATH_LEFT_GROUP {
                    self.print(1970);
                }
            }
            _ => {}
        };
        self.print(1971);
        self.print_int(self.cur_level);
        self.print_char(41);
        if self.saved(-1) != 0 {
            if e {
                self.print(376);
            } else {
                self.print(268);
            };
            self.print_int(self.saved(-1));
        }
    }
    /// The `group_trace` procedure is called when a new level of grouping
    /// begins (`e=false`) or ends (`e=true`) with `saved(-1)` containing the
    /// line number.
    ///
    /// §1669
    pub fn group_trace(&mut self, mut e: bool) {
        self.begin_diagnostic();
        self.print_char(123);
        if e {
            self.print(1972);
        } else {
            self.print(1973);
        };
        self.print_group(e);
        self.print_char(125);
        self.end_diagnostic(false);
    }
    /// Inputs the next line or returns `false`.
    ///
    /// Here we read a line from the current pseudo file into `buffer`.
    ///
    /// §1763
    pub fn pseudo_input(&mut self) -> bool {
        let mut ret: bool = false;
        let mut p: i32 = 0;
        let mut sz: i32 = 0;
        let mut w: FourQuarters = zero();
        let mut r: i32 = 0;
        self.last = self.first;
        p = self.info(self.pseudo_files);
        if p == 0 {
            ret = false;
        } else {
            self.set_info(self.pseudo_files, self.link(p));
            sz = self.info(p);
            if 4 * sz - 3 >= BUF_SIZE - self.last {
                if self.format_ident == 0 {
                    self.term_out.write_text(b"Buffer size exceeded!");
                    self.term_out.write_ln();
                    exit_to(9999);
                } else {
                    self.cur_input.loc_field = self.first;
                    self.cur_input.limit_field = self.last - 1;
                    self.overflow(258, BUF_SIZE);
                };
            }
            self.last = self.first;
            for i0 in p + 1..=p + sz - 1 {
                r = i0;
                w = self.mem[r as usize].qqqq();
                self.buffer[self.last as usize] = w.b0() as u8;
                self.buffer[(self.last + 1) as usize] = w.b1() as u8;
                self.buffer[(self.last + 2) as usize] = w.b2() as u8;
                self.buffer[(self.last + 3) as usize] = w.b3() as u8;
                self.last += 4;
            }
            if self.last >= self.max_buf_stack {
                self.max_buf_stack = self.last + 1;
            }
            while self.last > self.first
                && self.buffer[(self.last - 1) as usize] as i32 == 32
            {
                self.last -= 1;
            }
            self.free_node(p, sz);
            ret = true;
        };
        ret
    }
    /// Close the top level pseudo file.
    ///
    /// When we are done with a pseudo file we ‘close’ it.
    ///
    /// §1764
    pub fn pseudo_close(&mut self) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        p = self.link(self.pseudo_files);
        q = self.info(self.pseudo_files);
        self.set_link(self.pseudo_files, self.avail);
        self.avail = self.pseudo_files;
        self.dyn_used -= 1;
        self.pseudo_files = p;
        while q != 0 {
            p = q;
            q = self.link(p);
            self.free_node(p, self.info(p));
        }
    }
    /// When a group ends that was apparently entered in a different input
    /// file, the `group_warning` procedure is invoked in order to update the
    /// `grp_stack`.  If moreover `\tracingnesting` is positive we want to
    /// give a warning message.  The situation is, however, somewhat complicated
    /// by two facts:  (1) There may be `grp_stack` elements without a
    /// corresponding `\input` file or `\scantokens` pseudo file (e.g.,
    /// error insertions from the terminal); and (2) the relevant information is
    /// recorded in the `name_field` of the `input_stack` only loosely
    /// synchronized with the `in_open` variable indexing `grp_stack`.
    ///
    /// §1781
    pub fn group_warning(&mut self) {
        let mut i: i32 = 0;
        let mut w: bool = false;
        self.base_ptr = self.input_ptr;
        self.input_stack[self.base_ptr as usize] = self.cur_input;
        i = self.in_open;
        w = false;
        while self.grp_stack[i as usize] == self.cur_boundary && i > 0 {
            if self.tracing_nesting() > 0 {
                while self.input_stack[self.base_ptr as usize].state_field
                    == TOKEN_LIST
                    || self.input_stack[self.base_ptr as usize].index_field > i
                {
                    self.base_ptr -= 1;
                }
                if self.input_stack[self.base_ptr as usize].name_field > 17 {
                    w = true;
                }
            }
            self.grp_stack[i as usize] = self.save_index(self.save_ptr);
            i -= 1;
        }
        if w {
            self.print_nl(2022);
            self.print_group(true);
            self.print(2023);
            self.print_ln();
            if self.tracing_nesting() > 1 {
                self.show_context();
            }
            if self.history == SPOTLESS {
                self.history = WARNING_ISSUED;
            }
        }
    }
    /// When a conditional ends that was apparently started in a different
    /// input file, the `if_warning` procedure is invoked in order to update the
    /// `if_stack`.  If moreover `\tracingnesting` is positive we want to
    /// give a warning message (with the same complications as above).
    ///
    /// §1783
    pub fn if_warning(&mut self) {
        let mut i: i32 = 0;
        let mut w: bool = false;
        self.base_ptr = self.input_ptr;
        self.input_stack[self.base_ptr as usize] = self.cur_input;
        i = self.in_open;
        w = false;
        while self.if_stack[i as usize] == self.cond_ptr {
            if self.tracing_nesting() > 0 {
                while self.input_stack[self.base_ptr as usize].state_field
                    == TOKEN_LIST
                    || self.input_stack[self.base_ptr as usize].index_field > i
                {
                    self.base_ptr -= 1;
                }
                if self.input_stack[self.base_ptr as usize].name_field > 17 {
                    w = true;
                }
            }
            self.if_stack[i as usize] = self.link(self.cond_ptr);
            i -= 1;
        }
        if w {
            self.print_nl(2022);
            self.print_cmd_chr(IF_TEST, self.cur_if);
            if self.if_line != 0 {
                self.print(1992);
                self.print_int(self.if_line);
            }
            self.print(2023);
            self.print_ln();
            if self.tracing_nesting() > 1 {
                self.show_context();
            }
            if self.history == SPOTLESS {
                self.history = WARNING_ISSUED;
            }
        }
    }
    /// Conversely, the `file_warning` procedure is invoked when a file ends
    /// and some groups entered or conditionals started while reading from that
    /// file are still incomplete.
    ///
    /// §1784
    pub fn file_warning(&mut self) {
        let mut p: i32 = 0;
        let mut l: i32 = 0;
        let mut c: i32 = 0;
        let mut i: i32 = 0;
        p = self.save_ptr;
        l = self.cur_level;
        c = self.cur_group;
        self.save_ptr = self.cur_boundary;
        while self.grp_stack[self.in_open as usize] != self.save_ptr {
            self.cur_level -= 1;
            self.print_nl(2024);
            self.print_group(true);
            self.print(2025);
            self.cur_group = self.save_level(self.save_ptr);
            self.save_ptr = self.save_index(self.save_ptr);
        }
        self.save_ptr = p;
        self.cur_level = l;
        self.cur_group = c;
        p = self.cond_ptr;
        l = self.if_limit;
        c = self.cur_if;
        i = self.if_line;
        while self.if_stack[self.in_open as usize] != self.cond_ptr {
            self.print_nl(2024);
            self.print_cmd_chr(IF_TEST, self.cur_if);
            if self.if_limit == FI_CODE {
                self.print_esc(921);
            }
            if self.if_line != 0 {
                self.print(1992);
                self.print_int(self.if_line);
            }
            self.print(2025);
            self.if_line = self.if_line_field(self.cond_ptr);
            self.cur_if = self.subtype(self.cond_ptr);
            self.if_limit = self.type_(self.cond_ptr);
            self.cond_ptr = self.link(self.cond_ptr);
        }
        self.cond_ptr = p;
        self.if_limit = l;
        self.cur_if = c;
        self.if_line = i;
        self.print_ln();
        if self.tracing_nesting() > 1 {
            self.show_context();
        }
        if self.history == SPOTLESS {
            self.history = WARNING_ISSUED;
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
    pub fn delete_sa_ref(&mut self, mut q: i32) {
        let mut p: i32 = 0;
        let mut i: i32 = 0;
        let mut s: i32 = 0;
        self.set_sa_ref(q, self.sa_ref(q) - 1);
        if self.sa_ref(q) != 0 {
            return;
        }
        if self.type_(q) < DIMEN_VAL_LIMIT {
            if self.sa_int(q) == 0 {
                s = WORD_NODE_SIZE;
            } else {
                return;
            };
        } else {
            if self.type_(q) < MU_VAL_LIMIT {
                if self.sa_ptr(q) == MEM_BOT {
                    self.delete_glue_ref(MEM_BOT);
                } else {
                    return;
                };
            } else if self.sa_ptr(q) != 0 {
                return;
            }
            s = POINTER_NODE_SIZE;
        };
        loop {
            i = self.type_(q) % 16;
            p = q;
            q = self.link(p);
            self.free_node(p, s);
            if q == 0 {
                self.sa_root[i as usize] = 0;
                return;
            }
            if odd(i) {
                self.set_link(q + i / 2 + 1, 0);
            } else {
                self.set_info(q + i / 2 + 1, 0);
            };
            self.set_subtype(q, self.subtype(q) - 1);
            s = INDEX_NODE_SIZE;
            if self.subtype(q) > 0 {
                break;
            }
        };
    }
    /// Here is a procedure that displays the contents of an array element
    /// symbolically.  It is used under similar circumstances as is
    /// `restore_trace` (together with `show_eqtb`) for the quantities kept in
    /// the `eqtb` array.
    ///
    /// §1830
    pub fn show_sa(&mut self, mut p: i32, mut s: i32) {
        let mut t: i32 = 0;
        self.begin_diagnostic();
        self.print_char(123);
        self.print(s);
        self.print_char(32);
        if p == 0 {
            self.print_char(63);
        } else {
            t = self.sa_type(p);
            if t < 4 {
                self.print_cmd_chr(REGISTER, p);
            } else if t == 4 {
                self.print_esc(424);
                self.print_sa_num(p);
            } else if t == TOK_VAL {
                self.print_cmd_chr(TOKS_REGISTER, p);
            } else {
                self.print_char(63);
            };
            self.print_char(61);
            if t == INT_VAL {
                self.print_int(self.sa_int(p));
            } else if t == DIMEN_VAL {
                self.print_scaled(self.sa_dim(p));
                self.print(314);
            } else {
                p = self.sa_ptr(p);
                if t == GLUE_VAL {
                    self.print_spec(p, 314);
                } else if t == MU_VAL {
                    self.print_spec(p, 346);
                } else if t == 4 {
                    if p == 0 {
                        self.print(425);
                    } else {
                        self.depth_threshold = 0;
                        self.breadth_max = 1;
                        self.show_node_list(p);
                    };
                } else if t == TOK_VAL {
                    if p != 0 {
                        self.show_token_list(self.link(p), 0, 32);
                    }
                } else {
                    self.print_char(63);
                };
            };
        };
        self.print_char(125);
        self.end_diagnostic(false);
    }
    /// Saves value of `p`.
    ///
    /// The individual saved items are kept in pointer or word nodes similar
    /// to those used for the array elements: a word node with value zero is,
    /// however, saved as pointer node with the otherwise impossible `sa_index`
    /// value `tok_val_limit`.
    ///
    /// §1844
    pub fn sa_save(&mut self, mut p: i32) {
        let mut q: i32 = 0;
        let mut i: i32 = 0;
        if self.cur_level != self.sa_level {
            if self.save_ptr > self.max_save_stack {
                self.max_save_stack = self.save_ptr;
                if self.max_save_stack > SAVE_SIZE - 7 {
                    self.overflow(612, SAVE_SIZE);
                }
            }
            self.set_save_type(self.save_ptr, RESTORE_SA);
            self.set_save_level(self.save_ptr, self.sa_level);
            self.set_save_index(self.save_ptr, self.sa_chain);
            self.save_ptr += 1;
            self.sa_chain = 0;
            self.sa_level = self.cur_level;
        }
        i = self.type_(p);
        if i < DIMEN_VAL_LIMIT {
            if self.sa_int(p) == 0 {
                q = self.get_node(POINTER_NODE_SIZE);
                i = TOK_VAL_LIMIT;
            } else {
                q = self.get_node(WORD_NODE_SIZE);
                self.set_sa_int(q, self.sa_int(p));
            };
            self.set_sa_ptr(q, 0);
        } else {
            q = self.get_node(POINTER_NODE_SIZE);
            self.set_sa_ptr(q, self.sa_ptr(p));
        };
        self.set_sa_ref(q, p);
        self.set_type(q, i);
        self.set_subtype(q, self.subtype(p));
        self.set_link(q, self.sa_chain);
        self.sa_chain = q;
        self.set_sa_ref(p, self.sa_ref(p) + 1);
    }
    /// Destroy value of `p`.
    ///
    /// §1845
    pub fn sa_destroy(&mut self, mut p: i32) {
        if self.type_(p) < MU_VAL_LIMIT {
            self.delete_glue_ref(self.sa_ptr(p));
        } else if self.sa_ptr(p) != 0 {
            if self.type_(p) < BOX_VAL_LIMIT {
                self.flush_node_list(self.sa_ptr(p));
            } else {
                self.delete_token_ref(self.sa_ptr(p));
            };
        }
    }
    /// New data for sparse array elements.
    ///
    /// The procedure `sa_def` assigns a new value to sparse array elements,
    /// and saves the former value if appropriate.  This procedure is used only
    /// for skip, muskip, box, and token list registers.  The counterpart of
    /// `sa_def` for count and dimen registers is called `sa_w_def`.
    ///
    /// §1846
    pub fn sa_def(&mut self, mut p: i32, mut e: i32) {
        self.set_sa_ref(p, self.sa_ref(p) + 1);
        if self.sa_ptr(p) == e {
            if self.tracing_assigns() > 0 {
                self.show_sa(p, 614);
            }
            self.sa_destroy(p);
        } else {
            if self.tracing_assigns() > 0 {
                self.show_sa(p, 615);
            }
            if self.subtype(p) == self.cur_level {
                self.sa_destroy(p);
            } else {
                self.sa_save(p);
            };
            self.set_subtype(p, self.cur_level);
            self.set_sa_ptr(p, e);
            if self.tracing_assigns() > 0 {
                self.show_sa(p, 616);
            }
        };
        self.delete_sa_ref(p);
    }
    /// §1846
    pub fn sa_w_def(&mut self, mut p: i32, mut w: i32) {
        self.set_sa_ref(p, self.sa_ref(p) + 1);
        if self.sa_int(p) == w {
            if self.tracing_assigns() > 0 {
                self.show_sa(p, 614);
            }
        } else {
            if self.tracing_assigns() > 0 {
                self.show_sa(p, 615);
            }
            if self.subtype(p) != self.cur_level {
                self.sa_save(p);
            }
            self.set_subtype(p, self.cur_level);
            self.set_sa_int(p, w);
            if self.tracing_assigns() > 0 {
                self.show_sa(p, 616);
            }
        };
        self.delete_sa_ref(p);
    }
    /// Global `sa_def`.
    ///
    /// The `sa_def` and `sa_w_def` routines take care of local definitions.
    /// Global definitions are done in almost the same way, but there is no need
    /// to save old values, and the new value is associated with `level_one`.
    ///
    /// §1847
    pub fn gsa_def(&mut self, mut p: i32, mut e: i32) {
        self.set_sa_ref(p, self.sa_ref(p) + 1);
        if self.tracing_assigns() > 0 {
            self.show_sa(p, 617);
        }
        self.sa_destroy(p);
        self.set_subtype(p, LEVEL_ONE);
        self.set_sa_ptr(p, e);
        if self.tracing_assigns() > 0 {
            self.show_sa(p, 616);
        }
        self.delete_sa_ref(p);
    }
    /// Global `sa_w_def`.
    ///
    /// §1847
    pub fn gsa_w_def(&mut self, mut p: i32, mut w: i32) {
        self.set_sa_ref(p, self.sa_ref(p) + 1);
        if self.tracing_assigns() > 0 {
            self.show_sa(p, 617);
        }
        self.set_subtype(p, LEVEL_ONE);
        self.set_sa_int(p, w);
        if self.tracing_assigns() > 0 {
            self.show_sa(p, 616);
        }
        self.delete_sa_ref(p);
    }
    /// The `sa_restore` procedure restores the sparse array entries pointed
    /// at by `sa_chain`.
    ///
    /// §1848
    pub fn sa_restore(&mut self) {
        let mut p: i32 = 0;
        loop {
            p = self.sa_ref(self.sa_chain);
            if self.subtype(p) == LEVEL_ONE {
                if self.type_(p) >= DIMEN_VAL_LIMIT {
                    self.sa_destroy(self.sa_chain);
                }
                if self.tracing_restores() > 0 {
                    self.show_sa(p, 619);
                }
            } else {
                if self.type_(p) < DIMEN_VAL_LIMIT {
                    if self.type_(self.sa_chain) < DIMEN_VAL_LIMIT {
                        self.set_sa_int(p, self.sa_int(self.sa_chain));
                    } else {
                        self.set_sa_int(p, 0);
                    };
                } else {
                    self.sa_destroy(p);
                    self.set_sa_ptr(p, self.sa_ptr(self.sa_chain));
                };
                self.set_subtype(p, self.subtype(self.sa_chain));
                if self.tracing_restores() > 0 {
                    self.show_sa(p, 620);
                }
            };
            self.delete_sa_ref(p);
            p = self.sa_chain;
            self.sa_chain = self.link(p);
            if self.type_(p) < DIMEN_VAL_LIMIT {
                self.free_node(p, WORD_NODE_SIZE);
            } else {
                self.free_node(p, POINTER_NODE_SIZE);
            };
            if self.sa_chain == 0 {
                break;
            }
        };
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
    /// subtrees or are kept in the `info` and `link` fields of the last eight
    /// words.  (It would be both elegant and efficient to declare them as
    /// array, unfortunately Pascal doesn’t allow this.)
    ///
    /// The fields in the first word of each index node and in the nodes for the
    /// array elements are closely related.  The `link` field points to the next
    /// lower index node and the `sa_index` field contains four bits (one
    /// hexadecimal digit) of the register number or mark class.  For the lowest
    /// index node the `link` field is `null` and the `sa_index` field indicates
    /// the type of quantity (`int_val`, `dimen_val`, `glue_val`, `mu_val`,
    /// `box_val`, `tok_val`, or `mark_val`).  The `sa_used` field in the index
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
    /// The `new_index` procedure creates an index node (returned in `cur_ptr`)
    /// having given contents of the `sa_index` and `link` fields.
    ///
    /// §1822
    pub fn new_index(&mut self, mut i: i32, mut q: i32) {
        let mut k: i32 = 0;
        self.cur_ptr = self.get_node(INDEX_NODE_SIZE);
        self.set_type(self.cur_ptr, i);
        self.set_subtype(self.cur_ptr, 0);
        self.set_link(self.cur_ptr, q);
        for i0 in 1..=8 {
            k = i0;
            self.mem[(self.cur_ptr + k) as usize] = self.sa_null;
        }
    }
    /// Sets `cur_val` to sparse array element location or `null`.
    ///
    /// Given a type `t` and a sixteen-bit number `n`, the `find_sa_element`
    /// procedure returns (in `cur_ptr`) a pointer to the node for the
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
    pub fn find_sa_element(&mut self, mut t: i32, mut n: i32, mut w: bool) {
        let mut q: i32 = 0;
        let mut i: i32 = 0;
        'l49: {
            'l48: {
                'l47: {
                    'l46: {
                        'l45: {
                            self.cur_ptr = self.sa_root[t as usize];
                            if self.cur_ptr == 0 {
                                if w {
                                    break 'l45;
                                } else {
                                    return;
                                };
                            }
                            q = self.cur_ptr;
                            i = n / 4096;
                            if odd(i) {
                                self.cur_ptr = self.link(q + i / 2 + 1);
                            } else {
                                self.cur_ptr = self.info(q + i / 2 + 1);
                            };
                            if self.cur_ptr == 0 {
                                if w {
                                    break 'l46;
                                } else {
                                    return;
                                };
                            }
                            q = self.cur_ptr;
                            i = n / 256 % 16;
                            if odd(i) {
                                self.cur_ptr = self.link(q + i / 2 + 1);
                            } else {
                                self.cur_ptr = self.info(q + i / 2 + 1);
                            };
                            if self.cur_ptr == 0 {
                                if w {
                                    break 'l47;
                                } else {
                                    return;
                                };
                            }
                            q = self.cur_ptr;
                            i = n / 16 % 16;
                            if odd(i) {
                                self.cur_ptr = self.link(q + i / 2 + 1);
                            } else {
                                self.cur_ptr = self.info(q + i / 2 + 1);
                            };
                            if self.cur_ptr == 0 {
                                if w {
                                    break 'l48;
                                } else {
                                    return;
                                };
                            }
                            q = self.cur_ptr;
                            i = n % 16;
                            if odd(i) {
                                self.cur_ptr = self.link(q + i / 2 + 1);
                            } else {
                                self.cur_ptr = self.info(q + i / 2 + 1);
                            };
                            if self.cur_ptr == 0 && w {
                                break 'l49;
                            }
                            return;
                        };
                        self.new_index(t, 0);
                        self.sa_root[t as usize] = self.cur_ptr;
                        q = self.cur_ptr;
                        i = n / 4096;
                    };
                    self.new_index(i, q);
                    if odd(i) {
                        self.set_link(q + i / 2 + 1, self.cur_ptr);
                    } else {
                        self.set_info(q + i / 2 + 1, self.cur_ptr);
                    };
                    self.set_subtype(q, self.subtype(q) + 1);
                    q = self.cur_ptr;
                    i = n / 256 % 16;
                };
                self.new_index(i, q);
                if odd(i) {
                    self.set_link(q + i / 2 + 1, self.cur_ptr);
                } else {
                    self.set_info(q + i / 2 + 1, self.cur_ptr);
                };
                self.set_subtype(q, self.subtype(q) + 1);
                q = self.cur_ptr;
                i = n / 16 % 16;
            };
            self.new_index(i, q);
            if odd(i) {
                self.set_link(q + i / 2 + 1, self.cur_ptr);
            } else {
                self.set_info(q + i / 2 + 1, self.cur_ptr);
            };
            self.set_subtype(q, self.subtype(q) + 1);
            q = self.cur_ptr;
            i = n % 16;
        };
        if t == MARK_VAL {
            self.cur_ptr = self.get_node(MARK_CLASS_NODE_SIZE);
            self.mem[(self.cur_ptr + 1) as usize] = self.sa_null;
            self.mem[(self.cur_ptr + 2) as usize] = self.sa_null;
            self.mem[(self.cur_ptr + 3) as usize] = self.sa_null;
        } else {
            if t <= DIMEN_VAL {
                self.cur_ptr = self.get_node(WORD_NODE_SIZE);
                self.set_sa_int(self.cur_ptr, 0);
                self.set_sa_ptr(self.cur_ptr, n);
            } else {
                self.cur_ptr = self.get_node(POINTER_NODE_SIZE);
                if t <= MU_VAL {
                    self.set_sa_ptr(self.cur_ptr, MEM_BOT);
                    self.set_glue_ref_count(
                        MEM_BOT,
                        self.glue_ref_count(MEM_BOT) + 1,
                    );
                } else {
                    self.set_sa_ptr(self.cur_ptr, 0);
                };
            };
            self.set_sa_ref(self.cur_ptr, 0);
        };
        self.set_type(self.cur_ptr, 16 * t + i);
        self.set_subtype(self.cur_ptr, LEVEL_ONE);
        self.set_link(self.cur_ptr, q);
        if odd(i) {
            self.set_link(q + i / 2 + 1, self.cur_ptr);
        } else {
            self.set_info(q + i / 2 + 1, self.cur_ptr);
        };
        self.set_subtype(q, self.subtype(q) + 1);
    }
    /// §1818
    pub fn scan_register_num(&mut self) {
        self.scan_int();
        if self.cur_val < 0 || self.cur_val > self.max_reg_num {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(777);
            self.help_ptr = 2;
            self.help_line[1] = self.max_reg_help_line;
            self.help_line[0] = 779;
            self.int_error(self.cur_val);
            self.cur_val = 0;
        }
    }
    /// Sets `cur_cmd`, `cur_chr`, `cur_tok`, and expands non-protected macros.
    ///
    /// The `get_x_or_protected` procedure is like `get_x_token` except that
    /// protected macros are not expanded.
    ///
    /// §1779
    pub fn get_x_or_protected(&mut self) {
        loop {
            self.get_token();
            if self.cur_cmd <= MAX_COMMAND {
                return;
            }
            if self.cur_cmd >= CALL && self.cur_cmd < END_TEMPLATE {
                if self.info(self.link(self.cur_chr)) == PROTECTED_TOKEN {
                    return;
                }
            }
            self.expand();
        };
    }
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
    /// analogous to METAFONT’s `make_fraction` and `take_fraction` routines.
    ///
    /// §1806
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
    /// Scans and evaluates an expression.
    ///
    /// The `scan_expr` procedure scans and evaluates an expression.
    ///
    /// §1789
    pub fn scan_expr(&mut self) {
        let mut a: bool = false;
        let mut b: bool = false;
        let mut l: i32 = 0;
        let mut r: i32 = 0;
        let mut s: i32 = 0;
        let mut o: i32 = 0;
        let mut e: i32 = 0;
        let mut t: i32 = 0;
        let mut f: i32 = 0;
        let mut n: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        l = self.cur_val_level;
        a = self.arith_error;
        b = false;
        p = 0;
        self.expand_depth_count += 1;
        if self.expand_depth_count >= EXPAND_DEPTH {
            self.overflow(2030, EXPAND_DEPTH);
        }
        'l20_loop: loop {
            r = EXPR_NONE;
            e = 0;
            s = EXPR_NONE;
            t = 0;
            n = 0;
            'l22_loop: loop {
                if s == EXPR_NONE {
                    o = l;
                } else {
                    o = INT_VAL;
                };
                loop {
                    self.get_x_token();
                    if self.cur_cmd != SPACER {
                        break;
                    }
                };
                if self.cur_tok == 3112 {
                    q = self.get_node(EXPR_NODE_SIZE);
                    self.set_link(q, p);
                    self.set_type(q, l);
                    self.set_subtype(q, 4 * s + r);
                    self.set_expr_e_field(q, e);
                    self.set_expr_t_field(q, t);
                    self.set_expr_n_field(q, n);
                    p = q;
                    l = o;
                    continue 'l20_loop;
                }
                self.back_input();
                if o == INT_VAL {
                    self.scan_int();
                } else if o == DIMEN_VAL {
                    self.scan_dimen(false, false, false);
                } else if o == GLUE_VAL {
                    self.scan_normal_glue();
                } else {
                    self.scan_mu_glue();
                };
                f = self.cur_val;
                'l40_loop: loop {
                    loop {
                        self.get_x_token();
                        if self.cur_cmd != SPACER {
                            break;
                        }
                    };
                    if self.cur_tok == 3115 {
                        o = EXPR_ADD;
                    } else if self.cur_tok == 3117 {
                        o = EXPR_SUB;
                    } else if self.cur_tok == 3114 {
                        o = EXPR_MULT;
                    } else if self.cur_tok == 3119 {
                        o = EXPR_DIV;
                    } else {
                        o = EXPR_NONE;
                        if p == 0 {
                            if self.cur_cmd != RELAX {
                                self.back_input();
                            }
                        } else if self.cur_tok != 3113 {
                            if self.interaction == ERROR_STOP_MODE {}
                            self.print_nl(264);
                            self.print(2032);
                            self.help_ptr = 1;
                            self.help_line[0] = 2033;
                            self.back_error();
                        }
                    };
                    self.arith_error = b;
                    if l == INT_VAL || s > EXPR_SUB {
                        if f > 2147483647 || f < -2147483647 {
                            self.arith_error = true;
                            f = 0;
                        }
                    } else if l == DIMEN_VAL {
                        if (f).abs() > 1073741823 {
                            self.arith_error = true;
                            f = 0;
                        }
                    } else if (self.width(f)).abs() > 1073741823
                        || (self.stretch(f)).abs() > 1073741823
                        || (self.shrink(f)).abs() > 1073741823
                    {
                        self.arith_error = true;
                        self.delete_glue_ref(f);
                        f = self.new_spec(MEM_BOT);
                    }
                    match s {
                        EXPR_NONE => {
                            if l >= GLUE_VAL && o != EXPR_NONE {
                                t = self.new_spec(f);
                                self.delete_glue_ref(f);
                                if self.stretch(t) == 0 {
                                    self.set_type(t, NORMAL);
                                }
                                if self.shrink(t) == 0 {
                                    self.set_subtype(t, NORMAL);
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
                                t = self.mult_and_add(t, f, 0, 2147483647);
                            } else if l == DIMEN_VAL {
                                t = self.mult_and_add(t, f, 0, 1073741823);
                            } else {
                                let t0 = self.mult_and_add(self.width(t), f, 0, 1073741823);
                                self.set_width(t, t0);
                                let t1 = self
                                    .mult_and_add(self.stretch(t), f, 0, 1073741823);
                                self.set_stretch(t, t1);
                                let t2 = self
                                    .mult_and_add(self.shrink(t), f, 0, 1073741823);
                                self.set_shrink(t, t2);
                            };
                        }
                        EXPR_DIV => {
                            if l < GLUE_VAL {
                                t = self.quotient(t, f);
                            } else {
                                let t3 = self.quotient(self.width(t), f);
                                self.set_width(t, t3);
                                let t4 = self.quotient(self.stretch(t), f);
                                self.set_stretch(t, t4);
                                let t5 = self.quotient(self.shrink(t), f);
                                self.set_shrink(t, t5);
                            };
                        }
                        EXPR_SCALE => {
                            if l == INT_VAL {
                                t = self.fract(t, n, f, 2147483647);
                            } else if l == DIMEN_VAL {
                                t = self.fract(t, n, f, 1073741823);
                            } else {
                                let t6 = self.fract(self.width(t), n, f, 1073741823);
                                self.set_width(t, t6);
                                let t7 = self.fract(self.stretch(t), n, f, 1073741823);
                                self.set_stretch(t, t7);
                                let t8 = self.fract(self.shrink(t), n, f, 1073741823);
                                self.set_shrink(t, t8);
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
                            e = self.add_or_sub(e, t, 2147483647, r == EXPR_SUB);
                        } else if l == DIMEN_VAL {
                            e = self.add_or_sub(e, t, 1073741823, r == EXPR_SUB);
                        } else {
                            let t9 = self
                                .add_or_sub(
                                    self.width(e),
                                    self.width(t),
                                    1073741823,
                                    r == EXPR_SUB,
                                );
                            self.set_width(e, t9);
                            if self.type_(e) == self.type_(t) {
                                let t10 = self
                                    .add_or_sub(
                                        self.stretch(e),
                                        self.stretch(t),
                                        1073741823,
                                        r == EXPR_SUB,
                                    );
                                self.set_stretch(e, t10);
                            } else if self.type_(e) < self.type_(t)
                                && self.stretch(t) != 0
                            {
                                self.set_stretch(e, self.stretch(t));
                                self.set_type(e, self.type_(t));
                            }
                            if self.subtype(e) == self.subtype(t) {
                                let t11 = self
                                    .add_or_sub(
                                        self.shrink(e),
                                        self.shrink(t),
                                        1073741823,
                                        r == EXPR_SUB,
                                    );
                                self.set_shrink(e, t11);
                            } else if self.subtype(e) < self.subtype(t)
                                && self.shrink(t) != 0
                            {
                                self.set_shrink(e, self.shrink(t));
                                self.set_subtype(e, self.subtype(t));
                            }
                            self.delete_glue_ref(t);
                            if self.stretch(e) == 0 {
                                self.set_type(e, NORMAL);
                            }
                            if self.shrink(e) == 0 {
                                self.set_subtype(e, NORMAL);
                            }
                        };
                        r = o;
                    };
                    b = self.arith_error;
                    if o != EXPR_NONE {
                        continue 'l22_loop;
                    }
                    if p != 0 {
                        f = e;
                        q = p;
                        e = self.expr_e_field(q);
                        t = self.expr_t_field(q);
                        n = self.expr_n_field(q);
                        s = self.subtype(q) / 4;
                        r = self.subtype(q) % 4;
                        l = self.type_(q);
                        p = self.link(q);
                        self.free_node(q, EXPR_NODE_SIZE);
                        continue 'l40_loop;
                    }
                    self.expand_depth_count -= 1;
                    if b {
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(264);
                        self.print(1617);
                        self.help_ptr = 2;
                        self.help_line[1] = 2031;
                        self.help_line[0] = 1619;
                        self.error();
                        if l >= GLUE_VAL {
                            self.delete_glue_ref(e);
                            e = MEM_BOT;
                            self.set_glue_ref_count(e, self.glue_ref_count(e) + 1);
                        } else {
                            e = 0;
                        };
                    }
                    self.arith_error = a;
                    self.cur_val = e;
                    self.cur_val_level = l;
                    break 'l40_loop;
                };
                break 'l22_loop;
            };
            break 'l20_loop;
        };
    }
    /// Here we declare two trivial procedures in order to avoid mutually
    /// recursive procedures with parameters.
    ///
    /// §1794
    pub fn scan_normal_glue(&mut self) {
        self.scan_glue(GLUE_VAL);
    }
    /// §1794
    pub fn scan_mu_glue(&mut self) {
        self.scan_glue(MU_VAL);
    }
    /// The token list (balanced text) created by `scan_general_text` begins
    /// at `link(temp_head)` and ends at `cur_val`.  (If `cur_val=temp_head`,
    /// the list is empty.)
    ///
    /// §1690
    pub fn scan_general_text(&mut self) {
        let mut s: i32 = 0;
        let mut w: i32 = 0;
        let mut d: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut unbalance: i32 = 0;
        s = self.scanner_status;
        w = self.warning_index;
        d = self.def_ref;
        self.scanner_status = ABSORBING;
        self.warning_index = self.cur_cs;
        self.def_ref = self.get_avail();
        self.set_token_ref_count(self.def_ref, 0);
        p = self.def_ref;
        self.scan_left_brace();
        unbalance = 1;
        'l40: loop {
            self.get_token();
            if self.cur_tok < RIGHT_BRACE_LIMIT {
                if self.cur_cmd < RIGHT_BRACE {
                    unbalance += 1;
                } else {
                    unbalance -= 1;
                    if unbalance == 0 {
                        break 'l40;
                    }
                };
            }
            q = self.get_avail();
            self.set_link(p, q);
            self.set_info(q, self.cur_tok);
            p = q;
        };
        q = self.link(self.def_ref);
        self.set_link(self.def_ref, self.avail);
        self.avail = self.def_ref;
        self.dyn_used -= 1;
        if q == 0 {
            self.cur_val = 4999996;
        } else {
            self.cur_val = p;
        };
        self.set_link(4999996, q);
        self.scanner_status = s;
        self.warning_index = w;
        self.def_ref = d;
    }
    /// §1760
    pub fn pseudo_start(&mut self) {
        let mut old_setting: i32 = 0;
        let mut s: i32 = 0;
        let mut l: i32 = 0;
        let mut m: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut w: FourQuarters = zero();
        let mut nl: i32 = 0;
        let mut sz: i32 = 0;
        self.scan_general_text();
        old_setting = self.selector;
        self.selector = NEW_STRING;
        self.token_show(4999996);
        self.selector = old_setting;
        self.flush_list(self.link(4999996));
        if self.pool_ptr + 1 > POOL_SIZE {
            self.overflow(259, POOL_SIZE - self.init_pool_ptr);
        }
        s = self.make_string();
        self.str_pool[self.pool_ptr as usize] = 32;
        l = self.str_start[s as usize];
        nl = self.new_line_char();
        p = self.get_avail();
        q = p;
        while l < self.pool_ptr {
            m = l;
            while l < self.pool_ptr && self.str_pool[l as usize] as i32 != nl {
                l += 1;
            }
            sz = (l - m + 7) / 4;
            if sz == 1 {
                sz = 2;
            }
            r = self.get_node(sz);
            self.set_link(q, r);
            q = r;
            self.set_info(q, sz);
            while sz > 2 {
                sz -= 1;
                r += 1;
                w.set_b0(self.str_pool[m as usize] as i32);
                w.set_b1(self.str_pool[(m + 1) as usize] as i32);
                w.set_b2(self.str_pool[(m + 2) as usize] as i32);
                w.set_b3(self.str_pool[(m + 3) as usize] as i32);
                self.mem[r as usize].set_qqqq(w);
                m += 4;
            }
            w.set_b0(32);
            w.set_b1(32);
            w.set_b2(32);
            w.set_b3(32);
            if l > m {
                w.set_b0(self.str_pool[m as usize] as i32);
                if l > m + 1 {
                    w.set_b1(self.str_pool[(m + 1) as usize] as i32);
                    if l > m + 2 {
                        w.set_b2(self.str_pool[(m + 2) as usize] as i32);
                        if l > m + 3 {
                            w.set_b3(self.str_pool[(m + 3) as usize] as i32);
                        }
                    }
                }
            }
            self.mem[(r + 1) as usize].set_qqqq(w);
            if self.str_pool[l as usize] as i32 == nl {
                l += 1;
            }
        }
        self.set_info(p, self.link(p));
        self.set_link(p, self.pseudo_files);
        self.pseudo_files = p;
        self.str_ptr -= 1;
        self.pool_ptr = self.str_start[self.str_ptr as usize];
        self.begin_file_reading();
        self.line = 0;
        self.set_limit(self.start());
        self.set_loc(self.limit() + 1);
        if self.tracing_scan_tokens() > 0 {
            if self.term_offset > MAX_PRINT_LINE - 3 {
                self.print_ln();
            } else if self.term_offset > 0 || self.file_offset > 0 {
                self.print_char(32);
            }
            self.set_name(19);
            self.print(2013);
            self.open_parens += 1;
            self.term_out.flush();
        } else {
            self.set_name(18);
        };
    }
    /// Create an edge node.
    ///
    /// §1726
    pub fn new_edge(&mut self, mut s: i32, mut w: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        p = self.get_node(EDGE_NODE_SIZE);
        self.set_type(p, EDGE_NODE);
        self.set_subtype(p, s);
        self.set_width(p, w);
        self.set_edge_dist(p, 0);
        ret = p;
        ret
    }
    /// The `reverse` function defined here is responsible to reverse the
    /// nodes of an hlist (segment). The first parameter `this_box` is the enclosing
    /// hlist node, the second parameter `t` is to become the tail of the reversed
    /// list, and the global variable `temp_ptr` is the head of the list to be
    /// reversed. Finally `cur_g` and `cur_glue` are the current glue rounding state
    /// variables, to be updated by this function. We remove nodes from the original
    /// list and add them to the head of the new one.
    ///
    /// §1730
    pub fn reverse(
        &mut self,
        mut this_box: i32,
        mut t: i32,
        cur_g: &mut i32,
        cur_glue: &mut f64,
    ) -> i32 {
        let mut ret: i32 = 0;
        let mut l: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut g_order: i32 = 0;
        let mut g_sign: i32 = 0;
        let mut glue_temp: f64 = 0.0;
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        g_order = self.glue_order(this_box);
        g_sign = self.glue_sign(this_box);
        l = t;
        p = self.temp_ptr;
        m = 0;
        n = 0;
        'l30: loop {
            while p != 0 {
                'l21_loop: loop {
                    if self.is_char_node(p) {
                        loop {
                            self.f = self.type_(p);
                            self.c = self.subtype(p);
                            self.cur_h
                                += self
                                    .font_info[(self.width_base[self.f as usize]
                                        + self
                                            .font_info[(self.char_base[self.f as usize] + self.c)
                                                as usize]
                                            .qqqq_b0()) as usize]
                                    .int();
                            q = self.link(p);
                            self.set_link(p, l);
                            l = p;
                            p = q;
                            if !self.is_char_node(p) {
                                break;
                            }
                        };
                    } else {
                        'l15: {
                            q = self.link(p);
                            match self.type_(p) {
                                HLIST_NODE | VLIST_NODE | RULE_NODE | KERN_NODE => {
                                    self.rule_wd = self.width(p);
                                }
                                GLUE_NODE => {
                                    self.g = self.llink(p);
                                    self.rule_wd = self.width(self.g) - *cur_g;
                                    if g_sign != NORMAL {
                                        if g_sign == STRETCHING {
                                            if self.type_(self.g) == g_order {
                                                *cur_glue = *cur_glue + self.stretch(self.g) as f64;
                                                glue_temp = self.glue_set(this_box) * *cur_glue;
                                                if glue_temp > 1000000000.0 {
                                                    glue_temp = 1000000000.0;
                                                } else if glue_temp < -1000000000.0 {
                                                    glue_temp = -1000000000.0;
                                                }
                                                *cur_g = round(glue_temp);
                                            }
                                        } else if self.subtype(self.g) == g_order {
                                            *cur_glue = *cur_glue - self.shrink(self.g) as f64;
                                            glue_temp = self.glue_set(this_box) * *cur_glue;
                                            if glue_temp > 1000000000.0 {
                                                glue_temp = 1000000000.0;
                                            } else if glue_temp < -1000000000.0 {
                                                glue_temp = -1000000000.0;
                                            }
                                            *cur_g = round(glue_temp);
                                        }
                                    }
                                    self.rule_wd += *cur_g;
                                    if g_sign == STRETCHING && self.type_(self.g) == g_order
                                        || g_sign == SHRINKING && self.subtype(self.g) == g_order
                                    {
                                        if self.glue_ref_count(self.g) == 0 {
                                            self.free_node(self.g, GLUE_SPEC_SIZE);
                                        } else {
                                            self.set_glue_ref_count(
                                                self.g,
                                                self.glue_ref_count(self.g) - 1,
                                            );
                                        };
                                        if self.subtype(p) < A_LEADERS {
                                            self.set_type(p, KERN_NODE);
                                            self.set_width(p, self.rule_wd);
                                        } else {
                                            self.g = self.get_node(GLUE_SPEC_SIZE);
                                            self.set_type(self.g, 4);
                                            self.set_subtype(self.g, 4);
                                            self.set_width(self.g, self.rule_wd);
                                            self.set_stretch(self.g, 0);
                                            self.set_shrink(self.g, 0);
                                            self.set_llink(p, self.g);
                                        };
                                    }
                                }
                                LIGATURE_NODE => {
                                    self.flush_node_list(self.lig_ptr(p));
                                    self.temp_ptr = p;
                                    p = self.get_avail();
                                    self.mem[p as usize] = self
                                        .mem[(self.temp_ptr + 1) as usize];
                                    self.set_link(p, q);
                                    self.free_node(self.temp_ptr, SMALL_NODE_SIZE);
                                    continue 'l21_loop;
                                }
                                MATH_NODE => {
                                    self.rule_wd = self.width(p);
                                    if odd(self.subtype(p)) {
                                        if self.info(self.lr_ptr) != self.end_lr_type(p) {
                                            self.set_type(p, KERN_NODE);
                                            self.lr_problems += 1;
                                        } else {
                                            self.temp_ptr = self.lr_ptr;
                                            self.lr_ptr = self.link(self.temp_ptr);
                                            self.set_link(self.temp_ptr, self.avail);
                                            self.avail = self.temp_ptr;
                                            self.dyn_used -= 1;
                                            if n > 0 {
                                                n -= 1;
                                                self.set_subtype(p, self.subtype(p) - 1);
                                            } else {
                                                self.set_type(p, KERN_NODE);
                                                if m > 0 {
                                                    m -= 1;
                                                } else {
                                                    self.free_node(p, SMALL_NODE_SIZE);
                                                    self.set_link(t, q);
                                                    self.set_width(t, self.rule_wd);
                                                    self.set_edge_dist(t, -self.cur_h - self.rule_wd);
                                                    break 'l30;
                                                };
                                            };
                                        };
                                    } else {
                                        self.temp_ptr = self.get_avail();
                                        self.set_info(self.temp_ptr, self.end_lr_type(p));
                                        self.set_link(self.temp_ptr, self.lr_ptr);
                                        self.lr_ptr = self.temp_ptr;
                                        if n > 0 || self.lr_dir(p) != self.cur_dir {
                                            n += 1;
                                            self.set_subtype(p, self.subtype(p) + 1);
                                        } else {
                                            self.set_type(p, KERN_NODE);
                                            m += 1;
                                        };
                                    };
                                }
                                EDGE_NODE => {
                                    self.confusion(2009);
                                }
                                _ => {
                                    break 'l15;
                                }
                            };
                            self.cur_h += self.rule_wd;
                        };
                        self.set_link(p, l);
                        if self.type_(p) == KERN_NODE {
                            if self.rule_wd == 0 || l == 0 {
                                self.free_node(p, SMALL_NODE_SIZE);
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
            p = self.new_math(0, self.info(self.lr_ptr));
            self.lr_problems += 10000;
        };
        ret = l;
        ret
    }
    /// The `eTeX_enabled` function simply returns its first argument as
    /// result.  This argument is `true` if an optional e-TeX feature is
    /// currently enabled; otherwise, if the argument is `false`, the function
    /// gives an error message.
    ///
    /// §1663
    pub fn etex_enabled(&mut self, mut b: bool, mut j: i32, mut k: i32) -> bool {
        let mut ret: bool = false;
        if !b {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(770);
            self.print_cmd_chr(j, k);
            self.help_ptr = 1;
            self.help_line[0] = 1949;
            self.error();
        }
        ret = b;
        ret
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
        let mut c: i32 = 0;
        let mut a: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut s: i32 = 0;
        p = self.nest_ptr;
        self.nest[p as usize] = self.cur_list;
        v = self.save_ptr;
        l = self.cur_level;
        c = self.cur_group;
        self.save_ptr = self.cur_boundary;
        self.cur_level -= 1;
        a = 1;
        self.print_nl(347);
        self.print_ln();
        'l30: loop {
            'l40: {
                'l42: {
                    'l41: {
                        self.print_nl(375);
                        self.print_group(true);
                        if self.cur_group == BOTTOM_LEVEL {
                            break 'l30;
                        }
                        loop {
                            m = self.nest[p as usize].mode_field;
                            if p > 0 {
                                p -= 1;
                            } else {
                                m = VMODE;
                            };
                            if m != HMODE {
                                break;
                            }
                        };
                        self.print(288);
                        match self.cur_group {
                            SIMPLE_GROUP => {
                                p += 1;
                                break 'l42;
                            }
                            HBOX_GROUP | ADJUSTED_HBOX_GROUP => {
                                s = 1464;
                            }
                            VBOX_GROUP => {
                                s = 1372;
                            }
                            VTOP_GROUP => {
                                s = 1463;
                            }
                            ALIGN_GROUP => {
                                if a == 0 {
                                    if m == -1 {
                                        s = 590;
                                    } else {
                                        s = 609;
                                    };
                                    a = 1;
                                    break 'l41;
                                } else {
                                    if a == 1 {
                                        self.print(1987);
                                    } else {
                                        self.print_esc(1298);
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
                                self.print_esc(597);
                                break 'l42;
                            }
                            OUTPUT_GROUP => {
                                self.print_esc(409);
                                break 'l40;
                            }
                            MATH_GROUP => {
                                break 'l42;
                            }
                            DISC_GROUP | MATH_CHOICE_GROUP => {
                                if self.cur_group == DISC_GROUP {
                                    self.print_esc(360);
                                } else {
                                    self.print_esc(595);
                                };
                                for i0 in 1..=3 {
                                    i = i0;
                                    if i <= self.saved(-2) {
                                        self.print(1258);
                                    }
                                }
                                break 'l42;
                            }
                            INSERT_GROUP => {
                                if self.saved(-2) == 255 {
                                    self.print_esc(363);
                                } else {
                                    self.print_esc(339);
                                    self.print_int(self.saved(-2));
                                };
                                break 'l42;
                            }
                            VCENTER_GROUP => {
                                s = 610;
                                break 'l41;
                            }
                            SEMI_SIMPLE_GROUP => {
                                p += 1;
                                self.print_esc(580);
                                break 'l40;
                            }
                            MATH_SHIFT_GROUP => {
                                if m == MMODE {
                                    self.print_char(36);
                                } else if self.nest[p as usize].mode_field == MMODE {
                                    self.print_cmd_chr(EQ_NO, self.saved(-2));
                                    break 'l40;
                                }
                                self.print_char(36);
                                break 'l40;
                            }
                            MATH_LEFT_GROUP => {
                                if self.type_(self.nest[(p + 1) as usize].etex_aux_field)
                                    == LEFT_NOAD
                                {
                                    self.print_esc(1274);
                                } else {
                                    self.print_esc(1276);
                                };
                                break 'l40;
                            }
                            _ => {}
                        };
                        i = self.saved(-4);
                        if i != 0 {
                            if i < 1073741824 {
                                if (self.nest[p as usize].mode_field).abs() == VMODE {
                                    j = HMOVE;
                                } else {
                                    j = VMOVE;
                                };
                                if i > 0 {
                                    self.print_cmd_chr(j, 0);
                                } else {
                                    self.print_cmd_chr(j, 1);
                                };
                                self.print_scaled((i).abs());
                                self.print(314);
                            } else if i < 1073807360 {
                                if i >= 1073774592 {
                                    self.print_esc(1580);
                                    i -= 32768;
                                }
                                self.print_esc(607);
                                self.print_int(i - 1073741824);
                                self.print_char(61);
                            } else {
                                self.print_cmd_chr(LEADER_SHIP, i - 1073807261);
                            };
                        }
                    };
                    self.print_esc(s);
                    if self.saved(-2) != 0 {
                        self.print_char(32);
                        if self.saved(-3) == EXACTLY {
                            self.print(1234);
                        } else {
                            self.print(1235);
                        };
                        self.print_scaled(self.saved(-2));
                        self.print(314);
                    }
                };
                self.print_char(123);
            };
            self.print_char(41);
            self.cur_level -= 1;
            self.cur_group = self.save_level(self.save_ptr);
            self.save_ptr = self.save_index(self.save_ptr);
        };
        self.save_ptr = v;
        self.cur_level = l;
        self.cur_group = c;
    }
    /// The current marks for all mark classes are maintained by the `vsplit`
    /// and `fire_up` routines and are finally destroyed (for `INITEX` only)
    /// by the `final_cleanup` routine.  Apart from updating the current marks
    /// when mark nodes are encountered, these routines perform certain actions
    /// on all existing mark classes.  The recursive `do_marks` procedure walks
    /// through the whole tree or a subtree of existing mark class nodes and
    /// preforms certain actions indicted by its first parameter `a`, the action
    /// code.  The second parameter `l` indicates the level of recursion (at
    /// most four); the third parameter points to a nonempty tree or subtree.
    /// The result is `true` if the complete tree or subtree has been deleted.
    ///
    /// §1832
    pub fn do_marks(&mut self, mut a: i32, mut l: i32, mut q: i32) -> bool {
        let mut ret: bool = false;
        let mut i: i32 = 0;
        if l < 4 {
            for i0 in 0..=15 {
                i = i0;
                if odd(i) {
                    self.cur_ptr = self.link(q + i / 2 + 1);
                } else {
                    self.cur_ptr = self.info(q + i / 2 + 1);
                };
                if self.cur_ptr != 0 {
                    if self.do_marks(a, l + 1, self.cur_ptr) {
                        if odd(i) {
                            self.set_link(q + i / 2 + 1, 0);
                        } else {
                            self.set_info(q + i / 2 + 1, 0);
                        };
                        self.set_subtype(q, self.subtype(q) - 1);
                    }
                }
            }
            if self.subtype(q) == 0 {
                self.free_node(q, INDEX_NODE_SIZE);
                q = 0;
            }
        } else {
            match a {
                0 => {
                    if self.sa_split_first_mark(q) != 0 {
                        self.delete_token_ref(self.sa_split_first_mark(q));
                        self.set_sa_split_first_mark(q, 0);
                        self.delete_token_ref(self.sa_split_bot_mark(q));
                        self.set_sa_split_bot_mark(q, 0);
                    }
                }
                1 => {
                    if self.sa_bot_mark(q) != 0 {
                        if self.sa_top_mark(q) != 0 {
                            self.delete_token_ref(self.sa_top_mark(q));
                        }
                        self.delete_token_ref(self.sa_first_mark(q));
                        self.set_sa_first_mark(q, 0);
                        if self.link(self.sa_bot_mark(q)) == 0 {
                            self.delete_token_ref(self.sa_bot_mark(q));
                            self.set_sa_bot_mark(q, 0);
                        } else {
                            self.set_token_ref_count(
                                self.sa_bot_mark(q),
                                self.token_ref_count(self.sa_bot_mark(q)) + 1,
                            );
                        };
                        self.set_sa_top_mark(q, self.sa_bot_mark(q));
                    }
                }
                2 => {
                    if self.sa_top_mark(q) != 0 && self.sa_first_mark(q) == 0 {
                        self.set_sa_first_mark(q, self.sa_top_mark(q));
                        self.set_token_ref_count(
                            self.sa_top_mark(q),
                            self.token_ref_count(self.sa_top_mark(q)) + 1,
                        );
                    }
                }
                3 => {
                    for i1 in TOP_MARK_CODE..=SPLIT_BOT_MARK_CODE {
                        i = i1;
                        if odd(i) {
                            self.cur_ptr = self.link(q + i / 2 + 1);
                        } else {
                            self.cur_ptr = self.info(q + i / 2 + 1);
                        };
                        if self.cur_ptr != 0 {
                            self.delete_token_ref(self.cur_ptr);
                            if odd(i) {
                                self.set_link(q + i / 2 + 1, 0);
                            } else {
                                self.set_info(q + i / 2 + 1, 0);
                            };
                        }
                    }
                }
                _ => {}
            };
            if self.sa_bot_mark(q) == 0 {
                if self.sa_split_bot_mark(q) == 0 {
                    self.free_node(q, MARK_CLASS_NODE_SIZE);
                    q = 0;
                }
            }
        };
        ret = q == 0;
        ret
    }
    /// When calculating the natural width, `w`, of the final line preceding
    /// the display, we may have to copy all or part of its hlist.  We copy,
    /// however, only those parts of the original list that are relevant for the
    /// computation of `pre_display_size`.
    ///
    /// §1740
    pub fn just_copy(&mut self, mut p: i32, mut h: i32, mut t: i32) {
        let mut r: i32 = 0;
        let mut words: i32 = 0;
        while p != 0 {
            'l45: {
                'l40: {
                    words = 1;
                    if self.is_char_node(p) {
                        r = self.get_avail();
                    } else {
                        match self.type_(p) {
                            HLIST_NODE | VLIST_NODE => {
                                r = self.get_node(BOX_NODE_SIZE);
                                self.mem[(r + 6) as usize] = self.mem[(p + 6) as usize];
                                self.mem[(r + 5) as usize] = self.mem[(p + 5) as usize];
                                words = 5;
                                self.set_list_ptr(r, 0);
                            }
                            RULE_NODE => {
                                r = self.get_node(RULE_NODE_SIZE);
                                words = RULE_NODE_SIZE;
                            }
                            LIGATURE_NODE => {
                                r = self.get_avail();
                                self.mem[r as usize] = self.mem[(p + 1) as usize];
                                break 'l40;
                            }
                            KERN_NODE | MATH_NODE => {
                                r = self.get_node(SMALL_NODE_SIZE);
                                words = SMALL_NODE_SIZE;
                            }
                            GLUE_NODE => {
                                r = self.get_node(SMALL_NODE_SIZE);
                                self.set_glue_ref_count(
                                    self.llink(p),
                                    self.glue_ref_count(self.llink(p)) + 1,
                                );
                                self.set_llink(r, self.llink(p));
                                self.set_rlink(r, 0);
                            }
                            WHATSIT_NODE => {
                                match self.subtype(p) {
                                    OPEN_NODE => {
                                        r = self.get_node(OPEN_NODE_SIZE);
                                        words = OPEN_NODE_SIZE;
                                    }
                                    WRITE_NODE | SPECIAL_NODE | 4 => {
                                        r = self.get_node(WRITE_NODE_SIZE);
                                        self.set_token_ref_count(
                                            self.write_tokens(p),
                                            self.token_ref_count(self.write_tokens(p)) + 1,
                                        );
                                        words = WRITE_NODE_SIZE;
                                    }
                                    CLOSE_NODE | LANGUAGE_NODE => {
                                        r = self.get_node(SMALL_NODE_SIZE);
                                        words = SMALL_NODE_SIZE;
                                    }
                                    7 | 8 => {
                                        r = self.get_node(WRITE_NODE_SIZE);
                                        self.set_token_ref_count(
                                            self.pdf_literal_data(p),
                                            self.token_ref_count(self.pdf_literal_data(p)) + 1,
                                        );
                                        words = WRITE_NODE_SIZE;
                                    }
                                    40 => {
                                        if self.pdf_colorstack_cmd(p) <= 1 {
                                            r = self.get_node(3);
                                            self.set_token_ref_count(
                                                self.pdf_colorstack_data(p),
                                                self.token_ref_count(self.pdf_colorstack_data(p)) + 1,
                                            );
                                            words = 3;
                                        } else {
                                            r = self.get_node(2);
                                            words = 2;
                                        };
                                    }
                                    41 => {
                                        r = self.get_node(2);
                                        self.set_token_ref_count(
                                            self.pdf_setmatrix_data(p),
                                            self.token_ref_count(self.pdf_setmatrix_data(p)) + 1,
                                        );
                                        words = 2;
                                    }
                                    42 => {
                                        r = self.get_node(2);
                                        words = 2;
                                    }
                                    43 => {
                                        r = self.get_node(2);
                                        words = 2;
                                    }
                                    10 => {
                                        r = self.get_node(2);
                                        words = 2;
                                    }
                                    12 => {
                                        r = self.get_node(5);
                                        words = 5;
                                    }
                                    14 => {
                                        r = self.get_node(5);
                                        words = 5;
                                    }
                                    15 => {
                                        r = self.get_node(7);
                                        self.set_token_ref_count(
                                            self.pdf_annot_data(p),
                                            self.token_ref_count(self.pdf_annot_data(p)) + 1,
                                        );
                                        words = 7;
                                    }
                                    16 => {
                                        r = self.get_node(7);
                                        self.set_pdf_height(r, self.pdf_height(p));
                                        self.set_pdf_depth(r, self.pdf_depth(p));
                                        self.set_pdf_width(r, self.pdf_width(p));
                                        self.set_pdf_link_attr(r, self.pdf_link_attr(p));
                                        if self.pdf_link_attr(r) != 0 {
                                            self.set_token_ref_count(
                                                self.pdf_link_attr(r),
                                                self.token_ref_count(self.pdf_link_attr(r)) + 1,
                                            );
                                        }
                                        self.set_pdf_link_action(r, self.pdf_link_action(p));
                                        self.set_pdf_action_refcount(
                                            self.pdf_link_action(r),
                                            self.pdf_action_refcount(self.pdf_link_action(r)) + 1,
                                        );
                                        self.set_pdf_link_objnum(r, self.pdf_link_objnum(p));
                                    }
                                    17 => {
                                        r = self.get_node(SMALL_NODE_SIZE);
                                    }
                                    19 => {
                                        r = self.get_node(7);
                                        if self.pdf_dest_named_id(p) > 0 {
                                            self.set_token_ref_count(
                                                self.pdf_dest_id(p),
                                                self.token_ref_count(self.pdf_dest_id(p)) + 1,
                                            );
                                        }
                                        words = 7;
                                    }
                                    20 | 21 => {
                                        r = self.get_node(7);
                                        if self.pdf_thread_named_id(p) > 0 {
                                            self.set_token_ref_count(
                                                self.pdf_thread_id(p),
                                                self.token_ref_count(self.pdf_thread_id(p)) + 1,
                                            );
                                        }
                                        if self.pdf_thread_attr(p) != 0 {
                                            self.set_token_ref_count(
                                                self.pdf_thread_attr(p),
                                                self.token_ref_count(self.pdf_thread_attr(p)) + 1,
                                            );
                                        }
                                        words = 7;
                                    }
                                    22 => {
                                        r = self.get_node(SMALL_NODE_SIZE);
                                    }
                                    23 => {
                                        r = self.get_node(SMALL_NODE_SIZE);
                                    }
                                    36 => {
                                        r = self.get_node(SMALL_NODE_SIZE);
                                    }
                                    37 => {
                                        self.set_glue_ref_count(
                                            self.snap_glue_ptr(p),
                                            self.glue_ref_count(self.snap_glue_ptr(p)) + 1,
                                        );
                                        r = self.get_node(3);
                                        words = 3;
                                    }
                                    38 => {
                                        r = self.get_node(SMALL_NODE_SIZE);
                                    }
                                    45 => {
                                        r = self.get_node(SMALL_NODE_SIZE);
                                    }
                                    46 => {
                                        r = self.get_node(SMALL_NODE_SIZE);
                                    }
                                    47 => {
                                        r = self.get_node(SMALL_NODE_SIZE);
                                    }
                                    48 => {
                                        r = self.get_node(SMALL_NODE_SIZE);
                                    }
                                    49 => {
                                        r = self.get_node(SMALL_NODE_SIZE);
                                    }
                                    _ => {
                                        self.confusion(1892);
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
                        self.mem[(r + words) as usize] = self
                            .mem[(p + words) as usize];
                    }
                };
                self.set_link(h, r);
                h = r;
            };
            p = self.link(p);
        }
        self.set_link(h, t);
    }
    /// §1745
    pub fn just_reverse(&mut self, mut p: i32) {
        let mut l: i32 = 0;
        let mut t: i32 = 0;
        let mut q: i32 = 0;
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        'l30: {
            'l40: {
                m = 0;
                n = 0;
                if self.link(4999996) == 0 {
                    self.just_copy(self.link(p), 4999996, 0);
                    q = self.link(4999996);
                } else {
                    q = self.link(p);
                    self.set_link(p, 0);
                    self.flush_node_list(self.link(4999996));
                };
                t = self.new_edge(self.cur_dir, 0);
                l = t;
                self.cur_dir = 1 - self.cur_dir;
                while q != 0 {
                    if self.is_char_node(q) {
                        loop {
                            p = q;
                            q = self.link(p);
                            self.set_link(p, l);
                            l = p;
                            if !self.is_char_node(q) {
                                break;
                            }
                        };
                    } else {
                        p = q;
                        q = self.link(p);
                        if self.type_(p) == MATH_NODE {
                            if odd(self.subtype(p)) {
                                if self.info(self.lr_ptr) != self.end_lr_type(p) {
                                    self.set_type(p, KERN_NODE);
                                    self.lr_problems += 1;
                                } else {
                                    self.temp_ptr = self.lr_ptr;
                                    self.lr_ptr = self.link(self.temp_ptr);
                                    self.set_link(self.temp_ptr, self.avail);
                                    self.avail = self.temp_ptr;
                                    self.dyn_used -= 1;
                                    if n > 0 {
                                        n -= 1;
                                        self.set_subtype(p, self.subtype(p) - 1);
                                    } else {
                                        if m > 0 {
                                            m -= 1;
                                        } else {
                                            break 'l40;
                                        };
                                        self.set_type(p, KERN_NODE);
                                    };
                                };
                            } else {
                                self.temp_ptr = self.get_avail();
                                self.set_info(self.temp_ptr, self.end_lr_type(p));
                                self.set_link(self.temp_ptr, self.lr_ptr);
                                self.lr_ptr = self.temp_ptr;
                                if n > 0 || self.lr_dir(p) != self.cur_dir {
                                    n += 1;
                                    self.set_subtype(p, self.subtype(p) + 1);
                                } else {
                                    self.set_type(p, KERN_NODE);
                                    m += 1;
                                };
                            };
                        }
                        self.set_link(p, l);
                        l = p;
                    };
                }
                break 'l30;
            };
            self.set_width(t, self.width(p));
            self.set_link(t, q);
            self.free_node(p, SMALL_NODE_SIZE);
        };
        self.set_link(4999996, l);
    }
    /// The `app_display` procedure used to append the displayed equation
    /// and/or equation number to the current vertical list has three
    /// parameters:  the prototype box, the hbox to be appended, and the
    /// displacement of the hbox in the display line.
    ///
    /// §1751
    pub fn app_display(&mut self, mut j: i32, mut b: i32, mut d: i32) {
        let mut z: i32 = 0;
        let mut s: i32 = 0;
        let mut e: i32 = 0;
        let mut x: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut t: i32 = 0;
        let mut u: i32 = 0;
        s = self.display_indent();
        x = self.pre_display_direction();
        if x == 0 {
            self.set_shift_amount(b, s + d);
        } else {
            z = self.display_width();
            p = b;
            if x > 0 {
                e = z - d - self.width(p);
            } else {
                e = d;
                d = z - e - self.width(p);
            };
            if j != 0 {
                b = self.copy_node_list(j);
                self.set_height(b, self.height(p));
                self.set_depth(b, self.depth(p));
                s -= self.shift_amount(b);
                d += s;
                e = e + self.width(b) - z - s;
            }
            if self.box_lr(p) == DLIST {
                q = p;
            } else {
                r = self.list_ptr(p);
                self.free_node(p, BOX_NODE_SIZE);
                if r == 0 {
                    self.confusion(2011);
                }
                if x > 0 {
                    p = r;
                    loop {
                        q = r;
                        r = self.link(r);
                        if r == 0 {
                            break;
                        }
                    };
                } else {
                    p = 0;
                    q = r;
                    loop {
                        t = self.link(r);
                        self.set_link(r, p);
                        p = r;
                        r = t;
                        if r == 0 {
                            break;
                        }
                    };
                };
            };
            if j == 0 {
                r = self.new_kern(0);
                t = self.new_kern(0);
            } else {
                r = self.list_ptr(b);
                t = self.link(r);
            };
            u = self.new_math(0, END_M_CODE);
            if self.type_(t) == GLUE_NODE {
                j = self.new_skip_param(RIGHT_SKIP_CODE);
                self.set_link(q, j);
                self.set_link(j, u);
                j = self.llink(t);
                self.set_type(self.temp_ptr, self.type_(j));
                self.set_subtype(self.temp_ptr, self.subtype(j));
                self.set_width(self.temp_ptr, e - self.width(j));
                self.set_stretch(self.temp_ptr, -self.stretch(j));
                self.set_shrink(self.temp_ptr, -self.shrink(j));
                self.set_link(u, t);
            } else {
                self.set_width(t, e);
                self.set_link(t, u);
                self.set_link(q, t);
            };
            u = self.new_math(0, BEGIN_M_CODE);
            if self.type_(r) == GLUE_NODE {
                j = self.new_skip_param(LEFT_SKIP_CODE);
                self.set_link(u, j);
                self.set_link(j, p);
                j = self.llink(r);
                self.set_type(self.temp_ptr, self.type_(j));
                self.set_subtype(self.temp_ptr, self.subtype(j));
                self.set_width(self.temp_ptr, d - self.width(j));
                self.set_stretch(self.temp_ptr, -self.stretch(j));
                self.set_shrink(self.temp_ptr, -self.shrink(j));
                self.set_link(r, u);
            } else {
                self.set_width(r, d);
                self.set_link(r, p);
                self.set_link(u, r);
                if j == 0 {
                    b = self.hpack(u, 0, ADDITIONAL);
                    self.set_shift_amount(b, s);
                } else {
                    self.set_list_ptr(b, u);
                };
            };
        };
        self.append_to_vlist(b);
    }
}
