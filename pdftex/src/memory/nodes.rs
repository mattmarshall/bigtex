//! The nodes of boxes, glue, kerns, penalties and their friends.
//!
//! Methods of [`Tex`]:
//!
//! - [`new_null_box`](crate::Tex::new_null_box): Creates a new box node.
//! - [`new_rule`](crate::Tex::new_rule): A new rule node is delivered by the `new_rule` function.
//! - [`new_ligature`](crate::Tex::new_ligature): The `new_ligature` function creates a ligature node having given contents of the `font`, `character`, and `lig_ptr` fields.
//! - [`new_lig_item`](crate::Tex::new_lig_item)
//! - [`new_disc`](crate::Tex::new_disc): Creates an empty `disc_node`.
//! - [`new_math`](crate::Tex::new_math): A `math_node`, which occurs only in horizontal lists, appears before and after mathematical formulas.
//! - [`new_spec`](crate::Tex::new_spec): Duplicates a glue specification.
//! - [`new_param_glue`](crate::Tex::new_param_glue): And here’s a function that creates a glue node for a given parameter identified by its code number; for example, `new_param_glue(line_skip_code)` returns a pointer to a glue node for the current `\lineskip`.
//! - [`new_glue`](crate::Tex::new_glue): Glue nodes that are more or less anonymous are created by `new_glue`, whose argument points to a glue specification.
//! - [`new_skip_param`](crate::Tex::new_skip_param): Still another subroutine is needed.
//! - [`new_kern`](crate::Tex::new_kern): The `new_kern` function creates a kern node having a given width.
//! - [`new_penalty`](crate::Tex::new_penalty): Anyone who has been reading the last few sections of the program will be able to guess what comes next.
//!
//! # Data structures for boxes and their friends
//!
//! Part 10 of the book, §157 to §185.
//!
//! ## §157
//!
//! From the computer’s standpoint, TeX’s chief mission is to create
//! horizontal and vertical lists. We shall now investigate how the elements
//! of these lists are represented internally as nodes in the dynamic memory.
//!
//! A horizontal or vertical list is linked together by [`link`] fields in
//! the first word of each node. Individual nodes represent boxes, glue,
//! penalties, or special things like discretionary hyphens; because of this
//! variety, some nodes are longer than others, and we must distinguish different
//! kinds of nodes. We do this by putting a ‘[`type`]’ field in the first word,
//! together with the link and an optional ‘[`subtype`]’.
//!
//! ## §158
//!
//! A `char_node`, which represents a single character, is the most important
//! kind of node because it accounts for the vast majority of all boxes.
//! Special precautions are therefore taken to ensure that a `char_node` does
//! not take up much memory space. Every such node is one word long, and in fact
//! it is identifiable by this property, since other kinds of nodes have at least
//! two words, and they appear in [`mem`] locations less than [`hi_mem_min`].
//! This makes it possible to omit the [`type`] field in a `char_node`, leaving
//! us room for two bytes that identify a `font` and a `character` within
//! that font.
//!
//! Note that the format of a `char_node` allows for up to 256 different
//! fonts and up to 256 characters per font; but most implementations will
//! probably limit the total number of fonts to fewer than 75 per job,
//! and most fonts will stick to characters whose codes are
//! less than 128 (since higher codes
//! are more difficult to access on most keyboards).
//!
//! Extensions of TeX intended for oriental languages will need even more
//! than `256×256` possible characters, when we consider different sizes
//! and styles of type.  It is suggested that Chinese and Japanese fonts be
//! handled by representing such characters in two consecutive `char_node`
//! entries: The first of these has `font=font_base`, and its [`link`] points
//! to the second;
//! the second identifies the font and the character dimensions.
//! The saving feature about oriental characters is that most of them have
//! the same box dimensions. The `character` field of the first `char_node`
//! is a “`charext`” that distinguishes between graphic symbols whose
//! dimensions are identical for typesetting purposes. (See the METAFONT manual.)
//! Such an extension of TeX would not be difficult; further details are
//! left to the reader.
//!
//! In order to make sure that the `character` code fits in a quarterword,
//! TeX adds the quantity [`min_quarterword`] to the actual code.
//!
//! Character nodes appear only in horizontal lists, never in vertical lists.
//!
//! ## §159
//!
//! An [`hlist_node`] stands for a box that was made from a horizontal list.
//! Each [`hlist_node`] is seven words long, and contains the following fields
//! (in addition to the mandatory [`type`] and [`link`], which we shall not
//! mention explicitly when discussing the other node types): The [`height`] and
//! [`width`] and [`depth`] are scaled integers denoting the dimensions of the
//! box.  There is also a [`shift_amount`] field, a scaled integer indicating
//! how much this box should be lowered (if it appears in a horizontal list),
//! or how much it should be moved to the right (if it appears in a vertical
//! list). There is a [`list_ptr`] field, which points to the beginning of the
//! list from which this box was fabricated; if [`list_ptr`] is `null`, the box
//! is empty. Finally, there are three fields that represent the setting of
//! the glue:  [`glue_set(p)`] is a word of type `glue_ratio` that represents
//! the proportionality constant for glue setting; [`glue_sign(p)`] is
//! [`stretching`] or [`shrinking`] or [`normal`] depending on whether or not the
//! glue should stretch or shrink or remain rigid; and [`glue_order(p)`]
//! specifies the order of infinity to which glue setting applies ([`normal`],
//! [`fil`], [`fill`], or [`filll`]). The [`subtype`] field is not used in TeX.
//! In e-TeX the [`subtype`] field records the box direction mode [`box_lr`].
//!
//! ## §161
//!
//! A [`vlist_node`] is like an [`hlist_node`] in all respects except that it
//! contains a vertical list.
//!
//! ## §162
//!
//! A [`rule_node`] stands for a solid black rectangle; it has [`width`],
//! [`depth`], and [`height`] fields just as in an [`hlist_node`]. However, if
//! any of these dimensions is `-2^30`, the actual value will be determined
//! by running the rule up to the boundary of the innermost enclosing box.
//! This is called a “running dimension.” The [`width`] is never running in
//! an hlist; the [`height`] and [`depth`] are never running in a vlist.
//!
//! ## §164
//!
//! Insertions are represented by [`ins_node`] records, where the [`subtype`]
//! indicates the corresponding box number. For example, ‘`\insert 250`’
//! leads to an [`ins_node`] whose [`subtype`] is `250+min_quarterword`.
//! The [`height`] field of an [`ins_node`] is slightly misnamed; it actually holds
//! the natural height plus depth of the vertical list being inserted.
//! The [`depth`] field holds the [`split_max_depth`] to be used in case this
//! insertion is split, and the [`split_top_ptr`] points to the corresponding
//! [`split_top_skip`]. The [`float_cost`] field holds the [`floating_penalty`] that
//! will be used if this insertion floats to a subsequent page after a
//! split insertion of the same class.  There is one more field, the
//! [`ins_ptr`], which points to the beginning of the vlist for the insertion.
//!
//! ## §165
//!
//! A [`mark_node`] has a [`mark_ptr`] field that points to the reference count
//! of a token list that contains the user’s `\mark` text.
//! In addition there is a [`mark_class`] field that contains the mark class.
//!
//! ## §166
//!
//! An [`adjust_node`], which occurs only in horizontal lists,
//! specifies material that will be moved out into the surrounding
//! vertical list; i.e., it is used to implement TeX’s ‘`\vadjust`’
//! operation.  The [`adjust_ptr`] field points to the vlist containing this
//! material.
//!
//! ## §167
//!
//! A [`ligature_node`], which occurs only in horizontal lists, specifies
//! a character that was fabricated from the interaction of two or more
//! actual characters.  The second word of the node, which is called the
//! `lig_char` word, contains `font` and `character` fields just as in a
//! `char_node`. The characters that generated the ligature have not been
//! forgotten, since they are needed for diagnostic messages and for
//! hyphenation; the [`lig_ptr`] field points to a linked list of character
//! nodes for all original characters that have been deleted. (This list
//! might be empty if the characters that generated the ligature were
//! retained in other nodes.)
//!
//! The [`subtype`] field is 0, plus 2 and/or 1 if the original source of the
//! ligature included implicit left and/or right boundaries.
//!
//! ## §170
//!
//! A [`whatsit_node`] is a wild card reserved for extensions to TeX. The
//! [`subtype`] field in its first word says what ‘`whatsit`’ it is, and
//! implicitly determines the node size (which must be 2 or more) and the
//! format of the remaining words. When a [`whatsit_node`] is encountered
//! in a list, special actions are invoked; knowledgeable people who are
//! careful not to mess up the rest of TeX are able to make TeX do new
//! things by adding code at the end of the program. For example, there
//! might be a ‘TeXnicolor’ extension to specify different colors of ink,
//! and the whatsit node might contain the desired parameters.
//!
//! The present implementation of TeX treats the features associated with
//! ‘`\write`’ and ‘`\special`’ as if they were extensions, in order to
//! illustrate how such routines might be coded. We shall defer further
//! discussion of extensions until the end of this program.
//!
//! ## §172
//!
//! TeX makes use of the fact that [`hlist_node`], [`vlist_node`],
//! [`rule_node`], [`ins_node`], [`mark_node`], [`adjust_node`], [`ligature_node`],
//! [`disc_node`], [`whatsit_node`], and [`math_node`] are at the low end of the
//! type codes, by permitting a break at glue in a list if and only if the
//! [`type`] of the previous node is less than [`math_node`]. Furthermore, a
//! node is discarded after a break if its type is [`math_node`] or more.
//!
//! ## §173
//!
//! A [`glue_node`] represents glue in a list. However, it is really only
//! a pointer to a separate glue specification, since TeX makes use of the
//! fact that many essentially identical nodes of glue are usually present.
//! If `p` points to a [`glue_node`], `glue_ptr(p)` points to
//! another packet of words that specify the stretch and shrink components, etc.
//!
//! Glue nodes also serve to represent leaders; the [`subtype`] is used to
//! distinguish between ordinary glue (which is called [`normal`]) and the three
//! kinds of leaders (which are called [`a_leaders`], [`c_leaders`], and [`x_leaders`]).
//! The `leader_ptr` field points to a rule node or to a box node containing the
//! leaders; it is set to `null` in ordinary glue nodes.
//!
//! Many kinds of glue are computed from TeX’s “skip” parameters, and
//! it is helpful to know which parameter has led to a particular glue node.
//! Therefore the [`subtype`] is set to indicate the source of glue, whenever
//! it originated as a parameter. We will be defining symbolic names for the
//! parameter numbers later (e.g., `line_skip_code=0`, `baseline_skip_code=1`,
//! etc.); it suffices for now to say that the [`subtype`] of parametric glue
//! will be the same as the parameter number, plus one.
//!
//! In math formulas there are two more possibilities for the [`subtype`] in a
//! glue node: [`mu_glue`] denotes an `\mskip` (where the units are scaled `mu`
//! instead of scaled `pt`); and [`cond_math_glue`] denotes the ‘`\nonscript`’
//! feature that cancels the glue node immediately following if it appears
//! in a subscript.
//!
//! ## §174
//!
//! A glue specification has a halfword reference count in its first word,
//! representing `null` plus the number of glue nodes that point to it (less one).
//! Note that the reference count appears in the same position as
//! the [`link`] field in list nodes; this is the field that is initialized
//! to `null` when a node is allocated, and it is also the field that is flagged
//! by `empty_flag` in empty nodes.
//!
//! Glue specifications also contain three [`scaled`] fields, for the [`width`],
//! [`stretch`], and [`shrink`] dimensions. Finally, there are two one-byte
//! fields called `stretch_order` and `shrink_order`; these contain the
//! orders of infinity ([`normal`], [`fil`], [`fill`], or [`filll`])
//! corresponding to the stretch and shrink values.
//!
//! ## §179
//!
//! A [`kern_node`] has a [`width`] field to specify a (normally negative)
//! amount of spacing. This spacing correction appears in horizontal lists
//! between letters like A and V when the font designer said that it looks
//! better to move them closer together or further apart. A kern node can
//! also appear in a vertical list, when its ‘[`width`]’ denotes additional
//! spacing in the vertical direction. The [`subtype`] is either [`normal`] (for
//! kerns inserted from font information or math mode calculations) or [`explicit`]
//! (for kerns inserted from `\kern` and `\/` commands) or [`acc_kern`]
//! (for kerns inserted from non-math accents) or [`mu_glue`] (for kerns
//! inserted from `\mkern` specifications in math formulas).
//!
//! ## §181
//!
//! A [`penalty_node`] specifies the penalty associated with line or page
//! breaking, in its [`penalty`] field. This field is a fullword integer, but
//! the full range of integer values is not used: Any penalty `>=10000` is
//! treated as infinity, and no break will be allowed for such high values.
//! Similarly, any penalty `<=-10000` is treated as negative infinity, and a
//! break will be forced.
//!
//! ## §183
//!
//! You might think that we have introduced enough node types by now. Well,
//! almost, but there is one more: An [`unset_node`] has nearly the same format
//! as an [`hlist_node`] or [`vlist_node`]; it is used for entries in `\halign`
//! or `\valign` that are not yet in their final form, since the box
//! dimensions are their “natural” sizes before any glue adjustment has been
//! made. The [`glue_set`] word is not present; instead, we have a [`glue_stretch`]
//! field, which contains the total stretch of order [`glue_order`] that is
//! present in the hlist or vlist being boxed.
//! Similarly, the [`shift_amount`] field is replaced by a `glue_shrink` field,
//! containing the total shrink of order [`glue_sign`] that is present.
//! The [`subtype`] field is called `span_count`; an unset box typically
//! contains the data for `qo(span_count)+1` columns.
//! Unset nodes will be changed to box nodes when alignment is completed.
//!
//! ## §184
//!
//! In fact, there are still more types coming. When we get to math formula
//! processing we will see that a [`style_node`] has `type=14`; and a number
//! of larger type codes will also be defined, for use in math mode only.
//!
//! ## §185
//!
//! Warning: If any changes are made to these data structure layouts, such as
//! changing any of the node sizes or even reordering the words of nodes,
//! the [`copy_node_list`] procedure and the memory initialization code
//! below may have to be changed. Such potentially dangerous parts of the
//! program are listed in the index under ‘data structure assumptions’.
//! However, other references to the nodes are made symbolically in terms of
//! the `WEB` macro definitions above, so that format changes will leave
//! TeX’s other algorithms intact.
//!
//! [`a_leaders`]: crate::memory::nodes::A_LEADERS
//! [`acc_kern`]: crate::memory::nodes::ACC_KERN
//! [`adjust_node`]: crate::memory::nodes::ADJUST_NODE
//! [`adjust_ptr`]: crate::memory::Memory::adjust_ptr
//! [`box_lr`]: crate::memory::Memory::box_lr
//! [`c_leaders`]: crate::memory::nodes::C_LEADERS
//! [`cond_math_glue`]: crate::memory::nodes::COND_MATH_GLUE
//! [`copy_node_list`]: crate::Tex::copy_node_list
//! [`depth`]: crate::memory::Memory::depth
//! [`disc_node`]: crate::memory::nodes::DISC_NODE
//! [`explicit`]: crate::memory::nodes::EXPLICIT
//! [`fil`]: crate::memory::nodes::FIL
//! [`fill`]: crate::memory::nodes::FILL
//! [`filll`]: crate::memory::nodes::FILLL
//! [`float_cost`]: crate::memory::Memory::float_cost
//! [`floating_penalty`]: crate::equivalents::Equivalents::floating_penalty
//! [`glue_node`]: crate::memory::nodes::GLUE_NODE
//! [`glue_order`]: crate::memory::Memory::glue_order
//! [`glue_order(p)`]: crate::memory::Memory::glue_order
//! [`glue_set`]: crate::memory::Memory::glue_set
//! [`glue_set(p)`]: crate::memory::Memory::glue_set
//! [`glue_sign`]: crate::memory::Memory::glue_sign
//! [`glue_sign(p)`]: crate::memory::Memory::glue_sign
//! [`glue_stretch`]: crate::memory::Memory::glue_stretch
//! [`height`]: crate::memory::Memory::height
//! [`hi_mem_min`]: field@crate::memory::Memory::hi_mem_min
//! [`hlist_node`]: crate::memory::nodes::HLIST_NODE
//! [`ins_node`]: crate::memory::nodes::INS_NODE
//! [`ins_ptr`]: crate::memory::Memory::ins_ptr
//! [`kern_node`]: crate::memory::nodes::KERN_NODE
//! [`lig_ptr`]: crate::memory::Memory::lig_ptr
//! [`ligature_node`]: crate::memory::nodes::LIGATURE_NODE
//! [`link`]: crate::memory::Memory::link
//! [`list_ptr`]: crate::memory::Memory::list_ptr
//! [`mark_class`]: crate::memory::Memory::mark_class
//! [`mark_node`]: crate::memory::nodes::MARK_NODE
//! [`mark_ptr`]: crate::memory::Memory::mark_ptr
//! [`math_node`]: crate::memory::nodes::MATH_NODE
//! [`mem`]: field@crate::memory::Memory::mem
//! [`min_quarterword`]: crate::memory::word::MIN_QUARTERWORD
//! [`mu_glue`]: crate::memory::nodes::MU_GLUE
//! [`normal`]: crate::memory::nodes::NORMAL
//! [`penalty`]: crate::memory::Memory::penalty
//! [`penalty_node`]: crate::memory::nodes::PENALTY_NODE
//! [`rule_node`]: crate::memory::nodes::RULE_NODE
//! [`scaled`]: crate::arith::Scaled
//! [`shift_amount`]: crate::memory::Memory::shift_amount
//! [`shrink`]: crate::memory::Memory::shrink
//! [`shrinking`]: crate::memory::nodes::SHRINKING
//! [`split_max_depth`]: crate::equivalents::Equivalents::split_max_depth
//! [`split_top_ptr`]: crate::memory::Memory::split_top_ptr
//! [`split_top_skip`]: crate::equivalents::Equivalents::split_top_skip
//! [`stretch`]: crate::memory::Memory::stretch
//! [`stretching`]: crate::memory::nodes::STRETCHING
//! [`style_node`]: crate::math::STYLE_NODE
//! [`subtype`]: crate::memory::Memory::subtype
//! [`type`]: crate::memory::Memory::type_
//! [`unset_node`]: crate::memory::nodes::UNSET_NODE
//! [`vlist_node`]: crate::memory::nodes::VLIST_NODE
//! [`whatsit_node`]: crate::memory::nodes::WHATSIT_NODE
//! [`width`]: crate::memory::Memory::width
//! [`x_leaders`]: crate::memory::nodes::X_LEADERS

use crate::Tex;
use crate::arith::Scaled;
use crate::errors::Exit;
use crate::memory::{Memory, Pointer};
use crate::memory::word::MIN_QUARTERWORD;
use crate::fonts::InternalFontNumber;
use pascal_rt::code;

/// [`subtype`] of kern nodes from accents.
///
/// §179
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const ACC_KERN: i32 = 2;

/// [`type`] of an adjust node.
///
/// §166
///
/// [`type`]: crate::memory::Memory::type_
pub const ADJUST_NODE: Type = Type(5);

/// [`subtype`] for math node that winds up a formula.
///
/// §171
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const AFTER: i32 = 1;

/// [`subtype`] of kern nodes created by [`get_auto_kern`].
///
/// §179
///
/// [`get_auto_kern`]: crate::Tex::get_auto_kern
/// [`subtype`]: crate::memory::Memory::subtype
pub const AUTO_KERN: i32 = 3;

/// [`subtype`] for aligned leaders.
///
/// §173
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const A_LEADERS: i32 = 100;

/// [`subtype`] for math node that introduces a formula.
///
/// §171
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const BEFORE: i32 = 0;

/// [`subtype`] for `\beginL` node.
///
/// §171
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const BEGIN_L_CODE: i32 = 6;

/// [`subtype`] for `\beginM` node.
///
/// §171
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const BEGIN_M_CODE: i32 = 2;

/// [`subtype`] for `\beginR` node.
///
/// §171
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const BEGIN_R_CODE: i32 = 10;

/// Number of words to allocate for a box node.
///
/// §159
pub const BOX_NODE_SIZE: i32 = 7;

/// Special [`subtype`] to suppress glue in the next node.
///
/// §173
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const COND_MATH_GLUE: i32 = 98;

/// [`subtype`] for centered leaders.
///
/// §173
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const C_LEADERS: i32 = 101;

/// Position of [`depth`] field in a box node.
///
/// §159
///
/// [`depth`]: crate::memory::Memory::depth
pub const DEPTH_OFFSET: i32 = 2;

/// [`type`] of a discretionary node.
///
/// §169
///
/// [`type`]: crate::memory::Memory::type_
pub const DISC_NODE: Type = Type(7);

/// “negatively infinite” penalty value.
///
/// §181
pub const EJECT_PENALTY: i32 = -10000;

/// [`subtype`] for `\endL` node.
///
/// §171
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const END_L_CODE: i32 = 7;

/// [`subtype`] for `\endM` node.
///
/// §171
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const END_M_CODE: i32 = 3;

/// [`subtype`] for `\endR` node.
///
/// §171
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const END_R_CODE: i32 = 11;

/// [`subtype`] of kern nodes from `\kern` and `\/`.
///
/// §179
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const EXPLICIT: i32 = 1;

/// First-order infinity.
///
/// §174
pub const FIL: i32 = 1;

/// Second-order infinity.
///
/// §174
pub const FILL: i32 = 2;

/// Third-order infinity.
///
/// §174
pub const FILLL: i32 = 3;

/// [`type`] of node that points to a glue specification.
///
/// §173
///
/// [`type`]: crate::memory::Memory::type_
pub const GLUE_NODE: Type = Type(10);

/// Position of [`glue_set`] in a box node.
///
/// §159
///
/// [`glue_set`]: crate::memory::Memory::glue_set
pub const GLUE_OFFSET: i32 = 6;

/// Number of words to allocate for a glue specification.
///
/// §174
pub const GLUE_SPEC_SIZE: i32 = 4;

/// Position of [`height`] field in a box node.
///
/// §159
///
/// [`height`]: crate::memory::Memory::height
pub const HEIGHT_OFFSET: i32 = 3;

/// [`type`] of hlist nodes.
///
/// §159
///
/// [`type`]: crate::memory::Memory::type_
pub const HLIST_NODE: Type = Type(0);

/// “infinite” penalty value.
///
/// §181
pub const INF_PENALTY: i32 = 10000;

/// [`type`] of insertion nodes.
///
/// §164
///
/// [`type`]: crate::memory::Memory::type_
pub const INS_NODE: Type = Type(3);

/// Number of words to allocate for an insertion.
///
/// §164
pub const INS_NODE_SIZE: i32 = 5;

/// [`type`] of a kern node.
///
/// §179
///
/// [`type`]: crate::memory::Memory::type_
pub const KERN_NODE: Type = Type(11);

/// [`type`] of a ligature node.
///
/// §167
///
/// [`type`]: crate::memory::Memory::type_
pub const LIGATURE_NODE: Type = Type(6);

/// Position of [`list_ptr`] field in a box node.
///
/// §159
///
/// [`list_ptr`]: crate::memory::Memory::list_ptr
pub const LIST_OFFSET: i32 = 5;

/// §171
pub const L_CODE: i32 = 4;

/// §179
pub const MARGIN_KERN_NODE: Type = Type(40);

/// §179
pub const MARGIN_KERN_NODE_SIZE: i32 = 3;

/// [`type`] of a mark node.
///
/// §165
///
/// [`type`]: crate::memory::Memory::type_
pub const MARK_NODE: Type = Type(4);

/// [`type`] of a math node.
///
/// §171
///
/// [`type`]: crate::memory::Memory::type_
pub const MATH_NODE: Type = Type(9);

/// Maximum fill level for [`hlist_stack`].
///
/// §179
///
/// [`hlist_stack`]: field@crate::build::pack::Packing::hlist_stack
pub const MAX_HLIST_STACK: i32 = 512;

/// [`subtype`] for math glue.
///
/// §173
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const MU_GLUE: i32 = 99;

/// The most common case when several cases are named.
///
/// §159
pub const NORMAL: i32 = 0;

/// [`type`] of a penalty node.
///
/// §181
///
/// [`type`]: crate::memory::Memory::type_
pub const PENALTY_NODE: Type = Type(12);

/// [`type`] of rule nodes.
///
/// §162
///
/// [`type`]: crate::memory::Memory::type_
pub const RULE_NODE: Type = Type(2);

/// Number of words to allocate for a rule node.
///
/// §162
pub const RULE_NODE_SIZE: i32 = 4;

/// §171
pub const R_CODE: i32 = 8;

/// Glue setting applies to the shrink components.
///
/// §159
pub const SHRINKING: GlueSign = GlueSign(2);

/// Number of words to allocate for most node types.
///
/// §165
pub const SMALL_NODE_SIZE: i32 = 2;

/// Glue setting applies to the stretch components.
///
/// §159
pub const STRETCHING: GlueSign = GlueSign(1);

/// [`type`] for an unset node.
///
/// §183
///
/// [`type`]: crate::memory::Memory::type_
pub const UNSET_NODE: Type = Type(13);

/// [`type`] of vlist nodes.
///
/// §161
///
/// [`type`]: crate::memory::Memory::type_
pub const VLIST_NODE: Type = Type(1);

/// [`type`] of special extension nodes.
///
/// §170
///
/// [`type`]: crate::memory::Memory::type_
pub const WHATSIT_NODE: Type = Type(8);

/// Position of [`width`] field in a box node.
///
/// §159
///
/// [`width`]: crate::memory::Memory::width
pub const WIDTH_OFFSET: i32 = 1;

/// [`subtype`] for expanded leaders.
///
/// §173
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const X_LEADERS: i32 = 102;

/// Stretching or shrinking.
///
/// §159
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GlueSign(pub i32);

code!(GlueSign);

/// Identifies what kind of node this is.
///
/// §157
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Type(pub i32);

code!(Type);

impl Memory {
    /// Identifies what kind of node this is.
    ///
    /// §157
    pub fn type_(&self, p: Pointer) -> Type {
        Type(self.mem[p.index()].hh.b0())
    }

    /// Identifies what kind of node this is.
    ///
    /// §157
    pub fn set_type(&mut self, p: Pointer, v: Type) {
        self.mem[p.index()].hh.set_b0(v.0);
    }

    /// Secondary identification in some cases.
    ///
    /// §157
    pub fn subtype(&self, p: Pointer) -> i32 {
        self.mem[p.index()].hh.b1()
    }

    /// Secondary identification in some cases.
    ///
    /// §157
    pub fn set_subtype(&mut self, p: Pointer, v: i32) {
        self.mem[p.index()].hh.set_b1(v);
    }

    /// Does the argument point to a `char_node`?
    ///
    /// §158
    pub fn is_char_node(&self, p: Pointer) -> bool {
        p >= self.hi_mem_min
    }

    /// Width of the box, in sp.
    ///
    /// §159
    pub fn width(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + WIDTH_OFFSET).index()].int())
    }

    /// Width of the box, in sp.
    ///
    /// §159
    pub fn set_width(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + WIDTH_OFFSET).index()].set_int(v.0);
    }

    /// Depth of the box, in sp.
    ///
    /// §159
    pub fn depth(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + DEPTH_OFFSET).index()].int())
    }

    /// Depth of the box, in sp.
    ///
    /// §159
    pub fn set_depth(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + DEPTH_OFFSET).index()].set_int(v.0);
    }

    /// Height of the box, in sp.
    ///
    /// §159
    pub fn height(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + HEIGHT_OFFSET).index()].int())
    }

    /// Height of the box, in sp.
    ///
    /// §159
    pub fn set_height(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + HEIGHT_OFFSET).index()].set_int(v.0);
    }

    /// Repositioning distance, in sp.
    ///
    /// §159
    pub fn shift_amount(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 4).index()].int())
    }

    /// Repositioning distance, in sp.
    ///
    /// §159
    pub fn set_shift_amount(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + 4).index()].set_int(v.0);
    }

    /// Beginning of the list inside the box.
    ///
    /// §159
    pub fn list_ptr(&self, p: Pointer) -> Pointer {
        self.link(p + LIST_OFFSET)
    }

    /// Beginning of the list inside the box.
    ///
    /// §159
    pub fn set_list_ptr(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + LIST_OFFSET, v);
    }

    /// Applicable order of infinity.
    ///
    /// §159
    pub fn glue_order(&self, p: Pointer) -> i32 {
        self.subtype(p + LIST_OFFSET)
    }

    /// Applicable order of infinity.
    ///
    /// §159
    pub fn set_glue_order(&mut self, p: Pointer, v: i32) {
        self.set_subtype(p + LIST_OFFSET, v);
    }

    /// Stretching or shrinking.
    ///
    /// §159
    pub fn glue_sign(&self, p: Pointer) -> GlueSign {
        GlueSign(self.type_(p + LIST_OFFSET).0)
    }

    /// Stretching or shrinking.
    ///
    /// §159
    pub fn set_glue_sign(&mut self, p: Pointer, v: GlueSign) {
        self.set_type(p + LIST_OFFSET, Type(v.0));
    }

    /// A word of type `glue_ratio` for glue setting.
    ///
    /// §159
    pub fn glue_set(&self, p: Pointer) -> f64 {
        self.mem[(p + GLUE_OFFSET).index()].gr()
    }

    /// A word of type `glue_ratio` for glue setting.
    ///
    /// §159
    pub fn set_glue_set(&mut self, p: Pointer, v: f64) {
        self.mem[(p + GLUE_OFFSET).index()].set_gr(v);
    }

    /// The [`floating_penalty`] to be used.
    ///
    /// §164
    ///
    /// [`floating_penalty`]: crate::equivalents::Equivalents::floating_penalty
    pub fn float_cost(&self, p: Pointer) -> i32 {
        self.mem[(p + 1).index()].int()
    }

    /// The [`floating_penalty`] to be used.
    ///
    /// §164
    ///
    /// [`floating_penalty`]: crate::equivalents::Equivalents::floating_penalty
    pub fn set_float_cost(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 1).index()].set_int(v);
    }

    /// The vertical list to be inserted.
    ///
    /// §164
    pub fn ins_ptr(&self, p: Pointer) -> Pointer {
        Pointer(self.info(p + 4))
    }

    /// The vertical list to be inserted.
    ///
    /// §164
    pub fn set_ins_ptr(&mut self, p: Pointer, v: Pointer) {
        self.set_info(p + 4, v.0);
    }

    /// The [`split_top_skip`] to be used.
    ///
    /// §164
    ///
    /// [`split_top_skip`]: crate::equivalents::Equivalents::split_top_skip
    pub fn split_top_ptr(&self, p: Pointer) -> Pointer {
        self.link(p + 4)
    }

    /// The [`split_top_skip`] to be used.
    ///
    /// §164
    ///
    /// [`split_top_skip`]: crate::equivalents::Equivalents::split_top_skip
    pub fn set_split_top_ptr(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 4, v);
    }

    /// Head of the token list for a mark.
    ///
    /// §165
    pub fn mark_ptr(&self, p: Pointer) -> i32 {
        self.link(p + 1).0
    }

    /// Head of the token list for a mark.
    ///
    /// §165
    pub fn set_mark_ptr(&mut self, p: Pointer, v: i32) {
        self.set_link(p + 1, Pointer(v));
    }

    /// The mark class.
    ///
    /// §165
    pub fn mark_class(&self, p: Pointer) -> i32 {
        self.info(p + 1)
    }

    /// The mark class.
    ///
    /// §165
    pub fn set_mark_class(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 1, v);
    }

    /// Vertical list to be moved out of horizontal list.
    ///
    /// §166
    pub fn adjust_ptr(&self, p: Pointer) -> Pointer {
        Pointer(self.mem[(p + 1).index()].int())
    }

    /// Vertical list to be moved out of horizontal list.
    ///
    /// §166
    pub fn set_adjust_ptr(&mut self, p: Pointer, v: Pointer) {
        self.mem[(p + 1).index()].set_int(v.0);
    }

    /// The list of characters.
    ///
    /// §167
    pub fn lig_ptr(&self, p: Pointer) -> Pointer {
        self.link(p + 1)
    }

    /// The list of characters.
    ///
    /// §167
    pub fn set_lig_ptr(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 1, v);
    }

    /// §171
    pub fn end_lr_type(&self, p: Pointer) -> i32 {
        L_CODE * (self.subtype(p) / L_CODE) + END_M_CODE
    }

    /// §172
    pub fn precedes_break(&self, p: Pointer) -> bool {
        self.type_(p) < MATH_NODE
    }

    /// §172
    pub fn non_discardable(&self, p: Pointer) -> bool {
        self.type_(p) < MATH_NODE
    }

    /// Reference count of a glue specification.
    ///
    /// §174
    pub fn glue_ref_count(&self, p: Pointer) -> Pointer {
        self.link(p)
    }

    /// Reference count of a glue specification.
    ///
    /// §174
    pub fn set_glue_ref_count(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p, v);
    }

    /// The stretchability of this glob of glue.
    ///
    /// §174
    pub fn stretch(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 2).index()].int())
    }

    /// The stretchability of this glob of glue.
    ///
    /// §174
    pub fn set_stretch(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + 2).index()].set_int(v.0);
    }

    /// The shrinkability of this glob of glue.
    ///
    /// §174
    pub fn shrink(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 3).index()].int())
    }

    /// The shrinkability of this glob of glue.
    ///
    /// §174
    pub fn set_shrink(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + 3).index()].set_int(v.0);
    }

    /// [`subtype`] of marginal kerns.
    ///
    /// §179
    ///
    /// [`subtype`]: crate::memory::Memory::subtype
    pub fn margin_char(&self, p: Pointer) -> Pointer {
        Pointer(self.info(p + 2))
    }

    /// [`subtype`] of marginal kerns.
    ///
    /// §179
    ///
    /// [`subtype`]: crate::memory::Memory::subtype
    pub fn set_margin_char(&mut self, p: Pointer, v: Pointer) {
        self.set_info(p + 2, v.0);
    }

    /// The added cost of breaking a list here.
    ///
    /// §181
    pub fn penalty(&self, p: Pointer) -> i32 {
        self.mem[(p + 1).index()].int()
    }

    /// The added cost of breaking a list here.
    ///
    /// §181
    pub fn set_penalty(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 1).index()].set_int(v);
    }

    /// Total stretch in an unset node.
    ///
    /// §183
    pub fn glue_stretch(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + GLUE_OFFSET).index()].int())
    }

    /// Total stretch in an unset node.
    ///
    /// §183
    pub fn set_glue_stretch(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + GLUE_OFFSET).index()].set_int(v.0);
    }
}

/// # The nodes of boxes, glue, kerns, penalties and their friends
///
/// See [`memory::nodes`](crate::memory::nodes).
impl Tex {
    /// Creates a new box node.
    ///
    /// The `new_null_box` function returns a pointer to an [`hlist_node`] in
    /// which all subfields have the values corresponding to ‘`\hbox{}`’.
    /// (The [`subtype`] field is set to [`min_quarterword`], for historic reasons
    /// that are no longer relevant.)
    ///
    /// §160
    ///
    /// [`hlist_node`]: crate::memory::nodes::HLIST_NODE
    /// [`min_quarterword`]: crate::memory::word::MIN_QUARTERWORD
    /// [`subtype`]: crate::memory::Memory::subtype
    pub fn new_null_box(&mut self) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        p = self.get_node(BOX_NODE_SIZE)?;
        self.memory.set_type(p, HLIST_NODE);
        self.memory.set_subtype(p, MIN_QUARTERWORD);
        self.memory.set_width(p, Scaled(0));
        self.memory.set_depth(p, Scaled(0));
        self.memory.set_height(p, Scaled(0));
        self.memory.set_shift_amount(p, Scaled(0));
        self.memory.set_list_ptr(p, Pointer(0));
        self.memory.set_glue_sign(p, GlueSign(NORMAL));
        self.memory.set_glue_order(p, NORMAL);
        self.memory.set_glue_set(p, 0.0);
        ret = p;
        Ok(ret)
    }

    /// A new rule node is delivered by the `new_rule` function. It
    /// makes all the dimensions “running,” so you have to change the
    /// ones that are not allowed to run.
    ///
    /// §163
    pub fn new_rule(&mut self) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        p = self.get_node(RULE_NODE_SIZE)?;
        self.memory.set_type(p, RULE_NODE);
        self.memory.set_subtype(p, 0);
        self.memory.set_width(p, Scaled(-1073741824));
        self.memory.set_depth(p, Scaled(-1073741824));
        self.memory.set_height(p, Scaled(-1073741824));
        ret = p;
        Ok(ret)
    }

    /// The `new_ligature` function creates a ligature node having given
    /// contents of the `font`, `character`, and [`lig_ptr`] fields. We also have
    /// a [`new_lig_item`] function, which returns a two-word node having a given
    /// `character` field. Such nodes are used for temporary processing as ligatures
    /// are being created.
    ///
    /// §168
    ///
    /// [`lig_ptr`]: crate::memory::Memory::lig_ptr
    /// [`new_lig_item`]: crate::Tex::new_lig_item
    pub fn new_ligature(
        &mut self,
        mut f: InternalFontNumber,
        mut c: i32,
        mut q: Pointer,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        p = self.get_node(SMALL_NODE_SIZE)?;
        self.memory.set_type(p, LIGATURE_NODE);
        self.memory.set_type(p + 1, Type(f.0));
        self.memory.set_subtype(p + 1, c);
        self.memory.set_lig_ptr(p, q);
        self.memory.set_subtype(p, 0);
        ret = p;
        Ok(ret)
    }

    /// §168
    pub fn new_lig_item(&mut self, mut c: i32) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        p = self.get_node(SMALL_NODE_SIZE)?;
        self.memory.set_subtype(p, c);
        self.memory.set_lig_ptr(p, Pointer(0));
        ret = p;
        Ok(ret)
    }

    /// Creates an empty [`disc_node`].
    ///
    /// A [`disc_node`], which occurs only in horizontal lists, specifies a
    /// “discretionary” line break. If such a break occurs at node `p`, the text
    /// that starts at `pre_break(p)` will precede the break, the text that starts at
    /// `post_break(p)` will follow the break, and text that appears in the next
    /// `replace_count(p)` nodes will be ignored. For example, an ordinary
    /// discretionary hyphen, indicated by ‘`\-`’, yields a [`disc_node`] with
    /// `pre_break` pointing to a `char_node` containing a hyphen, `post_break=null`,
    /// and `replace_count=0`. All three of the discretionary texts must be
    /// lists that consist entirely of character, kern, box, rule, and ligature nodes.
    ///
    /// If `pre_break(p)=null`, the [`ex_hyphen_penalty`] will be charged for this
    /// break.  Otherwise the [`hyphen_penalty`] will be charged.  The texts will
    /// actually be substituted into the list by the line-breaking algorithm if it
    /// decides to make the break, and the discretionary node will disappear at
    /// that time; thus, the output routine sees only discretionaries that were
    /// not chosen.
    ///
    /// §169
    ///
    /// [`disc_node`]: crate::memory::nodes::DISC_NODE
    /// [`ex_hyphen_penalty`]: crate::equivalents::Equivalents::ex_hyphen_penalty
    /// [`hyphen_penalty`]: crate::equivalents::Equivalents::hyphen_penalty
    pub fn new_disc(&mut self) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        p = self.get_node(SMALL_NODE_SIZE)?;
        self.memory.set_type(p, DISC_NODE);
        self.memory.set_subtype(p, 0);
        self.memory.set_llink(p, Pointer(0));
        self.memory.set_rlink(p, Pointer(0));
        ret = p;
        Ok(ret)
    }

    /// A [`math_node`], which occurs only in horizontal lists, appears before and
    /// after mathematical formulas. The [`subtype`] field is [`before`] before the
    /// formula and [`after`] after it. There is a [`width`] field, which represents
    /// the amount of surrounding space inserted by `\mathsurround`.
    ///
    /// In addition a [`math_node`] with `subtype>after` and `width=0` will be
    /// (ab)used to record a regular [`math_node`] reinserted after being
    /// discarded at a line break or one of the text direction primitives (
    /// `\beginL`, `\endL`, `\beginR`, and `\endR` ).
    ///
    /// §171
    ///
    /// [`after`]: crate::memory::nodes::AFTER
    /// [`before`]: crate::memory::nodes::BEFORE
    /// [`math_node`]: crate::memory::nodes::MATH_NODE
    /// [`subtype`]: crate::memory::Memory::subtype
    /// [`width`]: crate::memory::Memory::width
    pub fn new_math(&mut self, mut w: Scaled, mut s: i32) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        p = self.get_node(SMALL_NODE_SIZE)?;
        self.memory.set_type(p, MATH_NODE);
        self.memory.set_subtype(p, s);
        self.memory.set_width(p, w);
        ret = p;
        Ok(ret)
    }

    /// Duplicates a glue specification.
    ///
    /// Here is a function that returns a pointer to a copy of a glue spec.
    /// The reference count in the copy is `null`, because there is assumed
    /// to be exactly one reference to the new specification.
    ///
    /// §175
    pub fn new_spec(&mut self, mut p: Pointer) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        q = self.get_node(GLUE_SPEC_SIZE)?;
        self.memory.mem[q.index()] = self.memory.mem[p.index()];
        self.memory.set_glue_ref_count(q, Pointer(0));
        self.memory.set_width(q, self.memory.width(p));
        self.memory.set_stretch(q, self.memory.stretch(p));
        self.memory.set_shrink(q, self.memory.shrink(p));
        ret = q;
        Ok(ret)
    }

    /// And here’s a function that creates a glue node for a given parameter
    /// identified by its code number; for example,
    /// `new_param_glue(line_skip_code)` returns a pointer to a glue node for the
    /// current `\lineskip`.
    ///
    /// §176
    pub fn new_param_glue(&mut self, mut n: i32) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        p = self.get_node(SMALL_NODE_SIZE)?;
        self.memory.set_type(p, GLUE_NODE);
        self.memory.set_subtype(p, n + 1);
        self.memory.set_rlink(p, Pointer(0));
        q = Pointer(self.equivalents.glue_par(n));
        self.memory.set_llink(p, q);
        self.memory.set_glue_ref_count(q, self.memory.glue_ref_count(q) + 1);
        ret = p;
        Ok(ret)
    }

    /// Glue nodes that are more or less anonymous are created by `new_glue`,
    /// whose argument points to a glue specification.
    ///
    /// §177
    pub fn new_glue(&mut self, mut q: Pointer) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        p = self.get_node(SMALL_NODE_SIZE)?;
        self.memory.set_type(p, GLUE_NODE);
        self.memory.set_subtype(p, NORMAL);
        self.memory.set_rlink(p, Pointer(0));
        self.memory.set_llink(p, q);
        self.memory.set_glue_ref_count(q, self.memory.glue_ref_count(q) + 1);
        ret = p;
        Ok(ret)
    }

    /// Still another subroutine is needed: This one is sort of a combination
    /// of [`new_param_glue`] and [`new_glue`]. It creates a glue node for one of
    /// the current glue parameters, but it makes a fresh copy of the glue
    /// specification, since that specification will probably be subject to change,
    /// while the parameter will stay put. The global variable [`temp_ptr`] is
    /// set to the address of the new spec.
    ///
    /// §178
    ///
    /// [`new_glue`]: crate::Tex::new_glue
    /// [`new_param_glue`]: crate::Tex::new_param_glue
    /// [`temp_ptr`]: field@crate::memory::Memory::temp_ptr
    pub fn new_skip_param(&mut self, mut n: i32) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        self.memory.temp_ptr = self.new_spec(Pointer(self.equivalents.glue_par(n)))?;
        p = self.new_glue(self.memory.temp_ptr)?;
        self.memory.set_glue_ref_count(self.memory.temp_ptr, Pointer(0));
        self.memory.set_subtype(p, n + 1);
        ret = p;
        Ok(ret)
    }

    /// The `new_kern` function creates a kern node having a given width.
    ///
    /// §180
    pub fn new_kern(&mut self, mut w: Scaled) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        p = self.get_node(SMALL_NODE_SIZE)?;
        self.memory.set_type(p, KERN_NODE);
        self.memory.set_subtype(p, NORMAL);
        self.memory.set_width(p, w);
        ret = p;
        Ok(ret)
    }

    /// Anyone who has been reading the last few sections of the program will
    /// be able to guess what comes next.
    ///
    /// §182
    pub fn new_penalty(&mut self, mut m: i32) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        p = self.get_node(SMALL_NODE_SIZE)?;
        self.memory.set_type(p, PENALTY_NODE);
        self.memory.set_subtype(p, 0);
        self.memory.set_penalty(p, m);
        ret = p;
        Ok(ret)
    }
}
