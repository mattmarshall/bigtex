//! `\write`, `\special` and the other extensions, with those of pdfTeX.
//!
//! Methods of [`Tex`]:
//!
//! - [`print_write_whatsit`](crate::Tex::print_write_whatsit): Each new type of node that appears in our data structure must be capable of being displayed, copied, destroyed, and so on.
//! - [`find_obj`](crate::Tex::find_obj): The following function finds object with identifier `i` and type `t`.
//! - [`get_obj`](crate::Tex::get_obj)
//! - [`get_microinterval`](crate::Tex::get_microinterval)
//! - [`special_out`](crate::Tex::special_out): After all this preliminary shuffling, we come finally to the routines that actually send out the requested data.
//! - [`write_out`](crate::Tex::write_out)
//! - [`out_what`](crate::Tex::out_what): The `out_what` procedure takes care of outputting whatsit nodes for `vlist_out` and `hlist_out`.
//! - [`warn_dest_dup`](crate::Tex::warn_dest_dup): When a destination is created we need to check whether another destination with the same identifier already exists and give a warning if needed.
//! - [`write_action`](crate::Tex::write_action): Write an action specification.
//! - [`set_rect_dimens`](crate::Tex::set_rect_dimens)
//! - [`do_annot`](crate::Tex::do_annot)
//! - [`push_link_level`](crate::Tex::push_link_level)
//! - [`pop_link_level`](crate::Tex::pop_link_level)
//! - [`do_link`](crate::Tex::do_link)
//! - [`end_link`](crate::Tex::end_link)
//! - [`append_link`](crate::Tex::append_link): Append a new pdf annot to `pdf_link_list`.
//! - [`append_bead`](crate::Tex::append_bead): Threads are handled in similar way as link annotations.
//! - [`do_thread`](crate::Tex::do_thread)
//! - [`append_thread`](crate::Tex::append_thread)
//! - [`end_thread`](crate::Tex::end_thread)
//! - [`do_dest`](crate::Tex::do_dest)
//! - [`out_form`](crate::Tex::out_form)
//! - [`out_image`](crate::Tex::out_image)
//! - [`do_snapy_comp`](crate::Tex::do_snapy_comp): Do snapping compensation in vertical direction; search for the next snap node and do the compensation if found.
//! - [`new_whatsit`](crate::Tex::new_whatsit): Here is a subroutine that creates a whatsit node having a given `subtype` and a given number of words.
//! - [`new_write_whatsit`](crate::Tex::new_write_whatsit): The next subroutine uses `cur_chr` to decide what sort of whatsit is involved, and also inserts a `write_stream` number.
//! - [`check_pdfoutput`](crate::Tex::check_pdfoutput): We have to check whether `\pdfoutput` is set for using pdfTeX extensions.
//! - [`scan_pdf_ext_toks`](crate::Tex::scan_pdf_ext_toks)
//! - [`scan_pdf_ext_late_toks`](crate::Tex::scan_pdf_ext_late_toks)
//! - [`compare_strings`](crate::Tex::compare_strings): To implement `\pdfstrcmp`.
//! - [`scale_image`](crate::Tex::scale_image)
//! - [`scan_pdf_box_spec`](crate::Tex::scan_pdf_box_spec): Scans PDF pagebox specification.
//! - [`scan_alt_rule`](crate::Tex::scan_alt_rule): Scans rule spec to `alt_rule`.
//! - [`scan_image`](crate::Tex::scan_image)
//! - [`scan_action`](crate::Tex::scan_action): Read an action specification.
//! - [`new_annot_whatsit`](crate::Tex::new_annot_whatsit): Create a new whatsit node for annotation.
//! - [`scan_thread_id`](crate::Tex::scan_thread_id)
//! - [`new_snap_node`](crate::Tex::new_snap_node)
//! - [`pdf_include_chars`](crate::Tex::pdf_include_chars): The following subroutines are about PDF-specific font issues.
//! - [`glyph_to_unicode`](crate::Tex::glyph_to_unicode)
//! - [`thread_title`](crate::Tex::thread_title): The following function are needed for outputting article thread.
//! - [`pdf_fix_thread`](crate::Tex::pdf_fix_thread)
//! - [`out_thread`](crate::Tex::out_thread)
//! - [`do_extension`](crate::Tex::do_extension)
//! - [`fix_language`](crate::Tex::fix_language): The `\language` extension is somewhat different.
//!
//! # Extensions
//!
//! Part 53 of the book, §1527 to §1654.
//!
//! ## §1527
//!
//! The program above includes a bunch of “hooks” that allow further
//! capabilities to be added without upsetting TeX’s basic structure.
//! Most of these hooks are concerned with “whatsit” nodes, which are
//! intended to be used for special purposes; whenever a new extension to
//! TeX involves a new kind of whatsit node, a corresponding change needs
//! to be made to the routines below that deal with such nodes,
//! but it will usually be unnecessary to make many changes to the
//! other parts of this program.
//!
//! In order to demonstrate how extensions can be made, we shall treat
//! ‘`\write`’, ‘`\openout`’, ‘`\closeout`’, ‘`\immediate`’,
//! ‘`\special`’, and ‘`\setlanguage`’ as if they were extensions.
//! These commands are actually primitives of TeX, and they should
//! appear in all implementations of the system; but let’s try to imagine
//! that they aren’t. Then the program below illustrates how a person
//! could add them.
//!
//! Sometimes, of course, an extension will require changes to TeX itself;
//! no system of hooks could be complete enough for all conceivable extensions.
//! The features associated with ‘`\write`’ are almost all confined to the
//! following paragraphs, but there are small parts of the [`print_ln`] and
//! [`print_char`] procedures that were introduced specifically to `\write`
//! characters. Furthermore one of the token lists recognized by the scanner
//! is a [`write_text`]; and there are a few other miscellaneous places where we
//! have already provided for some aspect of `\write`.  The goal of a TeX extender should be to minimize alterations to the standard parts of the
//! program, and to avoid them completely if possible. He or she should also
//! be quite sure that there’s no easy way to accomplish the desired goals
//! with the standard features that TeX already has. “Think thrice before
//! extending,” because that may save a lot of work, and it will also keep
//! incompatible extensions of TeX from proliferating.
//!
//! ## §1528
//!
//! First let’s consider the format of whatsit nodes that are used to represent
//! the data associated with `\write` and its relatives. Recall that a whatsit
//! has `type=whatsit_node`, and the [`subtype`] is supposed to distinguish
//! different kinds of whatsits. Each node occupies two or more words; the
//! exact number is immaterial, as long as it is readily determined from the
//! [`subtype`] or other data.
//!
//! We shall introduce five [`subtype`] values here, corresponding to the
//! control sequences `\openout`, `\write`, `\closeout`, `\special`, and
//! `\setlanguage`. The second word of I/O whatsits has a [`write_stream`] field
//! that identifies the write-stream number (0 to 15, or 16 for out-of-range and
//! positive, or 17 for out-of-range and negative).
//! In the case of `\write` and `\special`, there is also a field that
//! points to the reference count of a token list that should be sent. In the
//! case of `\openout`, we need three words and three auxiliary subfields
//! to hold the string numbers for name, area, and extension.
//!
//! ## §1529
//!
//! The sixteen possible `\write` streams are represented by the [`write_file`]
//! array. The `j`th file is open if and only if `write_open[j]=true`. The last
//! two streams are special; `write_open[16]` represents a stream number
//! greater than 15, while `write_open[17]` represents a negative stream number,
//! and both of these variables are always `false`.
//!
//! ## §1531
//!
//! Extensions might introduce new command codes; but it’s best to use
//! [`extension`] with a modifier, whenever possible, so that [`main_control`]
//! stays the same.
//!
//! ## §1532
//!
//! The variable [`write_loc`] just introduced is used to provide an
//! appropriate error message in case of “runaway” write texts.
//!
//! ## §1534
//!
//! When an [`extension`] command occurs in [`main_control`], in any mode,
//! the [`do_extension`] routine is called.
//!
//! ## §1539
//!
//! When ‘`\write 12{...}`’ appears, we scan the token list ‘`{...}`’
//! without expanding its macros; the macros will be expanded later when this
//! token list is rescanned.
//!
//! ## §1541
//!
//! When ‘`\special{...}`’ appears, we expand the macros in the token
//! list as in `\xdef` and `\mark`.  When marked with `shipout`, we keep
//! tokens unexpanded for now.
//!
//! Unfortunately, the `write_stream(tail):=null` done here is not a valid
//! assignment in Web2C, because `null` (a.k.a. `min_halfword`) is a large
//! negative number (`-268435455 = -0xFFFFFFF`, set in `tex.ch`); too
//! large to fit in the **short** structure element that’s being assigned.
//! The warning from gcc 8.5.0 was:
//!
//! ~~~text
//! \.{pdftex0.c: In function 'doextension':}
//! \.{pdftex0.c:37849:40: warning: overflow in conversion from 'long int' to 'short int'}
//! \.{changes value from '-268435455' to '1' [-Woverflow]}\hfil\break
//! \.{  mem [curlist .tailfield + 1 ].hh.b0 = -268435455L ;}
//! ~~~
//!
//! The correct thing to do is not immediately evident. However, for Web2C,
//! it does not matter, because these lines are changed for encTeX, in
//! `enctex2.ch`, and now zero is assigned, instead of `null`.
//!
//! ## §1543
//!
//! The following macros are needed for further manipulation with whatsit nodes
//! for pdfTeX extensions (copying, destroying, etc.).
//!
//! ## §1550
//!
//! The `\pdfobj` primitive is used to create a “raw” object in the PDF
//! output file. The object contents will be hold in memory and will be written
//! out only when the object is referenced by `\pdfrefobj`. When `\pdfobj`
//! is used with `\immediate`, the object contents will be written out
//! immediately. Objects referenced in the current page are appended into
//! [`pdf_obj_list`].
//!
//! ## §1554
//!
//! `\pdfxform` and `\pdfrefxform` are similar to `\pdfobj` and
//! `\pdfrefobj`.
//!
//! ## §1557
//!
//! `\pdfximage` and `\pdfrefximage` are similar to `\pdfxform` and
//! `\pdfrefxform`. As we have to scan `<rule spec>` quite often, it is better
//! have a [`rule_node`] that holds the most recently scanned `<rule spec>`.
//!
//! ## §1566
//!
//! `\pdflastlink` needs an extra global variable.
//!
//! ## §1572
//!
//! Notice that [`scan_keyword`] doesn’t care if two words have same prefix; so
//! we should be careful when scan keywords with same prefix. The main rule: if
//! there are two or more keywords with the same prefix, then always test in
//! order from the longest one to the shortest one.
//!
//! ## §1592
//!
//! Negative random seed values are silently converted to positive ones.
//!
//! ## §1623
//!
//! To write a token list, we must run it through TeX’s scanner, expanding
//! macros and `\the` and `\number`, etc. This might cause runaways,
//! if a delimited macro parameter isn’t matched, and runaways would be
//! extremely confusing since we are calling on TeX’s scanner in the middle
//! of a `\shipout` command. Therefore we will put a dummy control sequence as
//! a “stopper,” right after the token list. This control sequence is
//! artificially defined to be `\outer`.
//!
//! ## §1625
//!
//! The final line of this routine is slightly subtle; at least, the author
//! didn’t think about it until getting burnt! There is a used-up token list
//! on the stack, namely the one that contained `end_write_token`. (We
//! insert this artificial ‘`\endwrite`’ to prevent runaways, as explained
//! above.) If it were not removed, and if there were numerous writes on a
//! single page, the stack would overflow.
//!
//! ## §1629
//!
//! We don’t implement `\write` inside of leaders. (The reason is that
//! the number of times a leader box appears might be different in different
//! implementations, due to machine-dependent rounding in the glue calculations.)
//!
//! ## §1630
//!
//! The presence of ‘`\immediate`’ causes the [`do_extension`] procedure
//! to descend to one level of recursion. Nothing happens unless `\immediate`
//! is followed by ‘`\openout`’, ‘`\write`’, or ‘`\closeout`’.
//!
//! ## §1634
//!
//! Shipping out PDF marks.
//!
//! ## §1638
//!
//! To implement nested link annotations, we need a stack to hold copy of
//! `pdf_start_link_node`’s that are being written out, together with their box
//! nesting level.
//!
//! # System-dependent changes
//!
//! Part 54 of the book, §1874 to §1874.
//!
//! ## §1874
//!
//! This section should be replaced, if necessary, by any special
//! modifications of the program
//! that are necessary to make TeX work at a particular installation.
//! It is usually best to design your change file so that all changes to
//! previous sections preserve the section numbering; then everybody’s version
//! will be consistent with the published program. More extensive changes,
//! which introduce new sections, can be inserted here; then only the index
//! itself will get a new section number.
//!
//! [`do_extension`]: crate::Tex::do_extension
//! [`extension`]: crate::commands::EXTENSION
//! [`main_control`]: crate::Tex::main_control
//! [`pdf_obj_list`]: field@crate::extensions::Extensions::pdf_obj_list
//! [`print_char`]: crate::print::Printer::print_char
//! [`print_ln`]: crate::print::Printer::print_ln
//! [`rule_node`]: crate::memory::nodes::RULE_NODE
//! [`scan_keyword`]: crate::Tex::scan_keyword
//! [`subtype`]: crate::memory::Memory::subtype
//! [`write_file`]: field@crate::print::Printer::write_file
//! [`write_loc`]: field@crate::print::Printer::write_loc
//! [`write_stream`]: crate::memory::Memory::write_stream
//! [`write_text`]: crate::input::WRITE_TEXT

use crate::Tex;
use crate::config::{FONT_BASE, POOL_SIZE};
use crate::system::External;
use crate::strings::{PoolPointer, StrNumber, StringPool};
use crate::arith::Scaled;
use crate::print::{LOG_ONLY, NEW_STRING, Selector, TERM_AND_LOG};
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::{Memory, Pointer};
use crate::memory::nodes::{
    GLUE_NODE, GlueSign, HLIST_NODE, KERN_NODE, NORMAL, RULE_NODE, SMALL_NODE_SIZE, STRETCHING,
    Type, VLIST_NODE, WHATSIT_NODE,
};
use crate::commands::{EXTENSION, SPACER};
use crate::modes::{HMODE, VMODE};
use crate::input::{INSERTED, WRITE_TEXT};
use crate::input::files::a_close;
use crate::input::scan::{CurValLevel, GLUE_VAL, INT_VAL};
use crate::fonts::InternalFontNumber;
use crate::dvi::{DOWN1, RIGHT1, XXX1, XXX4};
use crate::dvi::ship::DviWriter;
use crate::pdf::PdfMemory;
use crate::pdf::output::{PDF_OP_BUF_SIZE, fix_int};
use crate::pdf::objects::PdfObjects;
use crate::build::norm_min;
use pascal_rt::{Zero, boxed, round, take, zero};

/// Maximum depth of link nesting.
///
/// §1638
pub const PDF_MAX_LINK_LEVEL: i32 = 10;

/// [`subtype`] in whatsits that represent streams to `\closeout`.
///
/// §1528
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const CLOSE_NODE: i32 = 2;

/// Command modifier for `\immediate`.
///
/// §1531
pub const IMMEDIATE_CODE: i32 = 5;

/// [`subtype`] in whatsits that change the current language.
///
/// §1528
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const LANGUAGE_NODE: i32 = 5;

/// [`subtype`] in whatsits that represent files to `\openout`.
///
/// §1528
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const OPEN_NODE: i32 = 0;

/// Number of words in an open/whatsit node.
///
/// §1528
pub const OPEN_NODE_SIZE: i32 = 3;

/// §1531
pub const PDFTEX_FIRST_EXTENSION_CODE: i32 = 7;

/// Command modifier for `\setlanguage`.
///
/// §1531
pub const SET_LANGUAGE_CODE: i32 = 6;

/// [`subtype`] in whatsits that represent `\special` things.
///
/// §1528
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const SPECIAL_NODE: i32 = 3;

/// [`subtype`] in whatsits that represent things to `\write`.
///
/// §1528
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const WRITE_NODE: i32 = 1;

/// Number of words in a write/whatsit node.
///
/// §1528
pub const WRITE_NODE_SIZE: i32 = 2;

/// §1634
#[derive(Clone, Copy)]
pub struct DestNameEntry {
    pub objname: StrNumber,
    pub objnum: i32,
}

impl Zero for DestNameEntry {
    fn zero() -> Self {
        DestNameEntry {
            objname: StrNumber(0),
            objnum: 0,
        }
    }
}

/// §1639
#[derive(Clone, Copy)]
pub struct PdfLinkStackRecord {
    pub nesting_level: i32,
    pub link_node: Pointer,
    pub ref_link_node: Pointer,
}

impl Zero for PdfLinkStackRecord {
    fn zero() -> Self {
        PdfLinkStackRecord {
            nesting_level: 0,
            link_node: Pointer(0),
            ref_link_node: Pointer(0),
        }
    }
}

/// `\write`, `\special` and the other extensions, with those of pdfTeX.
pub struct Extensions {
    /// §1550
    pub pdf_last_obj: i32,
    /// §1554
    pub pdf_last_xform: i32,
    /// §1557
    pub pdf_last_ximage: i32,
    /// §1557
    pub pdf_last_ximage_pages: i32,
    /// §1557
    pub pdf_last_ximage_colordepth: i32,
    /// §1557
    pub alt_rule: Pointer,
    /// §1557
    pub warn_pdfpagebox: bool,
    /// §1564
    pub pdf_last_annot: i32,
    /// §1566
    pub pdf_last_link: i32,
    /// §1577
    pub pdf_last_x_pos: i32,
    /// §1577
    pub pdf_last_y_pos: i32,
    /// §1577
    pub pdf_snapx_refpos: i32,
    /// §1577
    pub pdf_snapy_refpos: i32,
    /// §1577
    pub count_do_snapy: i32,
    /// Global multi-purpose return value.
    ///
    /// §1590
    pub pdf_retval: i32,
    /// Width of page being shipped.
    ///
    /// §1635
    pub cur_page_width: Scaled,
    /// Height of page being shipped.
    ///
    /// §1635
    pub cur_page_height: Scaled,
    /// Horizontal offset of page being shipped.
    ///
    /// §1635
    pub cur_h_offset: Scaled,
    /// Vertical offset of page being shipped.
    ///
    /// §1635
    pub cur_v_offset: Scaled,
    /// List of objects in the current page.
    ///
    /// §1635
    pub pdf_obj_list: Pointer,
    /// List of forms in the current page.
    ///
    /// §1635
    pub pdf_xform_list: Pointer,
    /// List of images in the current page.
    ///
    /// §1635
    pub pdf_ximage_list: Pointer,
    /// Pointer to the last thread.
    ///
    /// §1635
    pub last_thread: Pointer,
    /// Dimensions of the last thread.
    ///
    /// §1635
    pub pdf_thread_ht: Scaled,
    /// Dimensions of the last thread.
    ///
    /// §1635
    pub pdf_thread_dp: Scaled,
    /// Dimensions of the last thread.
    ///
    /// §1635
    pub pdf_thread_wd: Scaled,
    /// Identifier of the last thread.
    ///
    /// §1635
    pub pdf_last_thread_id: i32,
    /// Is identifier of the last thread named.
    ///
    /// §1635
    pub pdf_last_thread_named_id: bool,
    /// Depth of nesting of box containing the last thread.
    ///
    /// §1635
    pub pdf_thread_level: i32,
    /// List of annotations in the current page.
    ///
    /// §1635
    pub pdf_annot_list: Pointer,
    /// List of link annotations in the current page.
    ///
    /// §1635
    pub pdf_link_list: Pointer,
    /// List of destinations in the current page.
    ///
    /// §1635
    pub pdf_dest_list: Pointer,
    /// List of thread beads in the current page.
    ///
    /// §1635
    pub pdf_bead_list: Pointer,
    /// Counter of objects.
    ///
    /// §1635
    pub pdf_obj_count: i32,
    /// Counter of forms.
    ///
    /// §1635
    pub pdf_xform_count: i32,
    /// Counter of images.
    ///
    /// §1635
    pub pdf_ximage_count: i32,
    /// The form being output.
    ///
    /// §1635
    pub pdf_cur_form: i32,
    /// §1635
    pub pdf_first_outline: i32,
    /// §1635
    pub pdf_last_outline: i32,
    /// §1635
    pub pdf_parent_outline: i32,
    /// Dimension of the current form.
    ///
    /// §1635
    pub pdf_xform_width: Scaled,
    /// Dimension of the current form.
    ///
    /// §1635
    pub pdf_xform_height: Scaled,
    /// Dimension of the current form.
    ///
    /// §1635
    pub pdf_xform_depth: Scaled,
    /// Additional keys of Info dictionary.
    ///
    /// §1635
    pub pdf_info_toks: Pointer,
    /// Additional keys of Catalog dictionary.
    ///
    /// §1635
    pub pdf_catalog_toks: Pointer,
    /// §1635
    pub pdf_catalog_openaction: i32,
    /// Additional keys of Names dictionary.
    ///
    /// §1635
    pub pdf_names_toks: Pointer,
    /// First unused position in [`dest_names`].
    ///
    /// §1635
    ///
    /// [`dest_names`]: field@crate::extensions::Extensions::dest_names
    pub pdf_dest_names_ptr: i32,
    /// Maximum number of names in name tree of PDF output file.
    ///
    /// §1635
    pub dest_names_size: i32,
    /// §1635
    pub dest_names: Box<[DestNameEntry]>,
    /// PK pixel density value from `texmf.cnf`.
    ///
    /// §1635
    pub pk_dpi: i32,
    /// Origin of cropped PDF images.
    ///
    /// §1635
    pub image_orig_x: i32,
    /// Origin of cropped PDF images.
    ///
    /// §1635
    pub image_orig_y: i32,
    /// Additional keys of Trailer dictionary.
    ///
    /// §1635
    pub pdf_trailer_toks: Pointer,
    /// Custom Trailer ID.
    ///
    /// §1635
    pub pdf_trailer_id_toks: Pointer,
    /// Flag to turn on/off faked interword spaces.
    ///
    /// §1635
    pub gen_faked_interword_space: bool,
    /// Flag to turn on/off running link.
    ///
    /// §1635
    pub gen_running_link: bool,
    /// Name of font used for inter-word space in PDF output.
    ///
    /// §1635
    pub pdf_space_font_name: StrNumber,
    /// §1640
    pub pdf_link_stack: Box<[PdfLinkStackRecord]>,
    /// §1640
    pub pdf_link_stack_ptr: i32,
    /// Set to `shipping_page` when [`pdf_ship_out`] starts.
    ///
    /// §1647
    ///
    /// [`pdf_ship_out`]: crate::Tex::pdf_ship_out
    pub is_shipping_page: bool,
}

impl Default for Extensions {
    fn default() -> Self {
        Extensions {
            pdf_last_obj: 0,
            pdf_last_xform: 0,
            pdf_last_ximage: 0,
            pdf_last_ximage_pages: 0,
            pdf_last_ximage_colordepth: 0,
            alt_rule: Pointer(0),
            warn_pdfpagebox: false,
            pdf_last_annot: 0,
            pdf_last_link: 0,
            pdf_last_x_pos: 0,
            pdf_last_y_pos: 0,
            pdf_snapx_refpos: 0,
            pdf_snapy_refpos: 0,
            count_do_snapy: 0,
            pdf_retval: 0,
            cur_page_width: Scaled(0),
            cur_page_height: Scaled(0),
            cur_h_offset: Scaled(0),
            cur_v_offset: Scaled(0),
            pdf_obj_list: Pointer(0),
            pdf_xform_list: Pointer(0),
            pdf_ximage_list: Pointer(0),
            last_thread: Pointer(0),
            pdf_thread_ht: Scaled(0),
            pdf_thread_dp: Scaled(0),
            pdf_thread_wd: Scaled(0),
            pdf_last_thread_id: 0,
            pdf_last_thread_named_id: false,
            pdf_thread_level: 0,
            pdf_annot_list: Pointer(0),
            pdf_link_list: Pointer(0),
            pdf_dest_list: Pointer(0),
            pdf_bead_list: Pointer(0),
            pdf_obj_count: 0,
            pdf_xform_count: 0,
            pdf_ximage_count: 0,
            pdf_cur_form: 0,
            pdf_first_outline: 0,
            pdf_last_outline: 0,
            pdf_parent_outline: 0,
            pdf_xform_width: Scaled(0),
            pdf_xform_height: Scaled(0),
            pdf_xform_depth: Scaled(0),
            pdf_info_toks: Pointer(0),
            pdf_catalog_toks: Pointer(0),
            pdf_catalog_openaction: 0,
            pdf_names_toks: Pointer(0),
            pdf_dest_names_ptr: 0,
            dest_names_size: 0,
            dest_names: zero(),
            pk_dpi: 0,
            image_orig_x: 0,
            image_orig_y: 0,
            pdf_trailer_toks: Pointer(0),
            pdf_trailer_id_toks: Pointer(0),
            gen_faked_interword_space: false,
            gen_running_link: false,
            pdf_space_font_name: StrNumber(0),
            pdf_link_stack: boxed(10),
            pdf_link_stack_ptr: 0,
            is_shipping_page: false,
        }
    }
}

impl DviWriter {
    /// Find the vertical position of node `q` in the output PDF page; this functions is called when the current node is `p` and current position is [`cur_v`] (global variable); `b` is the parent box;.
    ///
    /// §1644
    ///
    /// [`cur_v`]: field@crate::dvi::ship::DviWriter::cur_v
    pub fn get_vpos(
        &mut self,
        mut p: Pointer,
        mut q: Pointer,
        mut b: Pointer,
        memory: &mut Memory,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut tmp_v: Scaled = Scaled(0);
        let mut g_order: i32 = 0;
        let mut g_sign: GlueSign = GlueSign(0);
        let mut glue_temp: f64 = 0.0;
        let mut cur_glue: f64 = 0.0;
        let mut cur_g: Scaled = Scaled(0);
        let mut this_box: Pointer = Pointer(0);
        tmp_v = self.cur_v;
        this_box = b;
        cur_g = Scaled(0);
        cur_glue = 0.0;
        g_order = memory.glue_order(this_box);
        g_sign = memory.glue_sign(this_box);
        while p != q && p != 0 {
            if memory.is_char_node(p) {
                return Err(Exit::Confusion(StrNumber(1933)));
            } else {
                match memory.type_(p) {
                    HLIST_NODE | VLIST_NODE | RULE_NODE => {
                        tmp_v = tmp_v + memory.height(p) + memory.depth(p);
                    }
                    WHATSIT_NODE => {
                        if memory.subtype(p) == 12 || memory.subtype(p) == 14 {
                            tmp_v = tmp_v + memory.pdf_height(p) + memory.pdf_depth(p);
                        }
                    }
                    GLUE_NODE => {
                        self.g = memory.llink(p);
                        self.rule_ht = memory.width(self.g) - cur_g;
                        if g_sign != NORMAL {
                            if g_sign == STRETCHING {
                                if memory.type_(self.g).0 == g_order {
                                    cur_glue = cur_glue + memory.stretch(self.g).0 as f64;
                                    glue_temp = memory.glue_set(this_box) * cur_glue;
                                    if glue_temp > 1000000000.0 {
                                        glue_temp = 1000000000.0;
                                    } else if glue_temp < -1000000000.0 {
                                        glue_temp = -1000000000.0;
                                    }
                                    cur_g = Scaled(round(glue_temp));
                                }
                            } else if memory.subtype(self.g) == g_order {
                                cur_glue = cur_glue - memory.shrink(self.g).0 as f64;
                                glue_temp = memory.glue_set(this_box) * cur_glue;
                                if glue_temp > 1000000000.0 {
                                    glue_temp = 1000000000.0;
                                } else if glue_temp < -1000000000.0 {
                                    glue_temp = -1000000000.0;
                                }
                                cur_g = Scaled(round(glue_temp));
                            }
                        }
                        self.rule_ht += cur_g;
                        tmp_v += self.rule_ht;
                    }
                    KERN_NODE => {
                        tmp_v += memory.width(p);
                    }
                    _ => {}
                };
            };
            p = memory.link(p);
        }
        ret = Pointer(tmp_v.0);
        Ok(ret)
    }
}

impl Extensions {
    /// Find the gap between the position of the current snap node `p` and the nearest point on the grid.
    ///
    /// §1644
    pub fn gap_amount(
        &mut self,
        mut p: Pointer,
        mut cur_pos: Scaled,
        memory: &mut Memory,
    ) -> Result<Scaled, Exit> {
        let mut ret: Scaled = Scaled(0);
        let mut snap_unit: Scaled = Scaled(0);
        let mut stretch_amount: Scaled = Scaled(0);
        let mut shrink_amount: Scaled = Scaled(0);
        let mut last_pos: Scaled = Scaled(0);
        let mut next_pos: Scaled = Scaled(0);
        let mut g: Scaled = Scaled(0);
        let mut g2: Scaled = Scaled(0);
        snap_unit = memory.width(memory.snap_glue_ptr(p));
        if memory.type_(memory.snap_glue_ptr(p)) > NORMAL {
            stretch_amount = Scaled(1073741823);
        } else {
            stretch_amount = memory.stretch(memory.snap_glue_ptr(p));
        };
        if memory.subtype(memory.snap_glue_ptr(p)) > NORMAL {
            shrink_amount = Scaled(1073741823);
        } else {
            shrink_amount = memory.shrink(memory.snap_glue_ptr(p));
        };
        if memory.subtype(p) == 37 {
            last_pos = Scaled(self.pdf_snapy_refpos)
                + snap_unit * ((cur_pos - Scaled(self.pdf_snapy_refpos)) / snap_unit);
        } else {
            return Err(Exit::PdfError(StrNumber(1923), StrNumber(1924)));
        };
        next_pos = last_pos + snap_unit;
        g = Scaled(1073741823);
        g2 = Scaled(1073741823);
        ret = Scaled(0);
        if cur_pos - last_pos < shrink_amount {
            g = cur_pos - last_pos;
        }
        if next_pos - cur_pos < stretch_amount {
            g2 = next_pos - cur_pos;
        }
        if g == 1073741823 && g2 == 1073741823 {
            return Ok(ret);
        }
        if g2 <= g {
            ret = g2;
        } else {
            ret = -g;
        };
        Ok(ret)
    }

    /// §1644
    pub fn do_snapy(
        &mut self,
        mut p: Pointer,
        dvi: &mut DviWriter,
        memory: &mut Memory,
    ) -> Result<(), Exit> {
        self.count_do_snapy += 1;
        if memory.final_skip(p) != 0 {
            dvi.cur_v += Scaled(memory.final_skip(p));
        } else {
            dvi.cur_v = dvi.cur_v + self.gap_amount(p, dvi.cur_v, memory)?;
        };
        Ok(())
    }
}

impl Memory {
    /// Language number, in the range `0..255`.
    ///
    /// §1528
    pub fn what_lang(&self, p: Pointer) -> i32 {
        self.link(p + 1).0
    }

    /// Language number, in the range `0..255`.
    ///
    /// §1528
    pub fn set_what_lang(&mut self, p: Pointer, v: i32) {
        self.set_link(p + 1, Pointer(v));
    }

    /// Minimum left fragment, in the range `1..63`.
    ///
    /// §1528
    pub fn what_lhm(&self, p: Pointer) -> i32 {
        self.type_(p + 1).0
    }

    /// Minimum left fragment, in the range `1..63`.
    ///
    /// §1528
    pub fn set_what_lhm(&mut self, p: Pointer, v: i32) {
        self.set_type(p + 1, Type(v));
    }

    /// Minimum right fragment, in the range `1..63`.
    ///
    /// §1528
    pub fn what_rhm(&self, p: Pointer) -> i32 {
        self.subtype(p + 1)
    }

    /// Minimum right fragment, in the range `1..63`.
    ///
    /// §1528
    pub fn set_what_rhm(&mut self, p: Pointer, v: i32) {
        self.set_subtype(p + 1, v);
    }

    /// Reference count of token list to write.
    ///
    /// §1528
    pub fn write_tokens(&self, p: Pointer) -> Pointer {
        self.link(p + 1)
    }

    /// Reference count of token list to write.
    ///
    /// §1528
    pub fn set_write_tokens(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 1, v);
    }

    /// Stream number (0 to 17).
    ///
    /// §1528
    pub fn write_stream(&self, p: Pointer) -> i32 {
        self.info(p + 1)
    }

    /// Stream number (0 to 17).
    ///
    /// §1528
    pub fn set_write_stream(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 1, v);
    }

    /// String number of file name to open.
    ///
    /// §1528
    pub fn open_name(&self, p: Pointer) -> i32 {
        self.link(p + 1).0
    }

    /// String number of file name to open.
    ///
    /// §1528
    pub fn set_open_name(&mut self, p: Pointer, v: i32) {
        self.set_link(p + 1, Pointer(v));
    }

    /// String number of file area for [`open_name`].
    ///
    /// §1528
    ///
    /// [`open_name`]: crate::memory::Memory::open_name
    pub fn open_area(&self, p: Pointer) -> i32 {
        self.info(p + 2)
    }

    /// String number of file area for [`open_name`].
    ///
    /// §1528
    ///
    /// [`open_name`]: crate::memory::Memory::open_name
    pub fn set_open_area(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 2, v);
    }

    /// String number of file extension for [`open_name`].
    ///
    /// §1528
    ///
    /// [`open_name`]: crate::memory::Memory::open_name
    pub fn open_ext(&self, p: Pointer) -> i32 {
        self.link(p + 2).0
    }

    /// String number of file extension for [`open_name`].
    ///
    /// §1528
    ///
    /// [`open_name`]: crate::memory::Memory::open_name
    pub fn set_open_ext(&mut self, p: Pointer, v: i32) {
        self.set_link(p + 2, Pointer(v));
    }

    /// Finds the node preceding the rightmost node `e`; `s` is some node before `e`.
    ///
    /// We need to check whether the referenced object exists.
    ///
    /// §1552
    pub fn prev_rightmost(&mut self, mut s: Pointer, mut e: Pointer) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        ret = Pointer(0);
        p = s;
        if p == 0 {
            return ret;
        }
        while self.link(p) != e {
            p = self.link(p);
            if p == 0 {
                return ret;
            }
        }
        ret = p;
        ret
    }

    /// Concat `q` and `r` and returns the result tokens list.
    ///
    /// To implement primitives as `\pdfinfo`, `\pdfcatalog` or
    /// `\pdfnames` we need to concatenate tokens lists.
    ///
    /// §1584
    pub fn concat_tokens(&mut self, mut q: Pointer, mut r: Pointer) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        if q == 0 {
            ret = r;
            return ret;
        }
        p = q;
        while self.link(p) != 0 {
            p = self.link(p);
        }
        self.set_link(p, self.link(r));
        self.set_link(r, self.avail);
        self.avail = r;
        self.dyn_used -= 1;
        ret = q;
        ret
    }
}

impl PdfMemory {
    /// §1644
    pub fn open_subentries(
        &mut self,
        mut p: Pointer,
        pdf_objects: &mut PdfObjects,
    ) -> i32 {
        let mut ret: i32 = 0;
        let mut k: i32 = 0;
        let mut c: i32 = 0;
        let mut l: i32 = 0;
        let mut r: i32 = 0;
        k = 0;
        if pdf_objects.obj_outline_first(p.0, self) != 0 {
            l = pdf_objects.obj_outline_first(p.0, self);
            loop {
                k += 1;
                c = self.open_subentries(Pointer(l), pdf_objects);
                if pdf_objects.obj_info(l) > 0 {
                    k += c;
                }
                pdf_objects.set_obj_outline_parent(l, p.0, self);
                r = pdf_objects.obj_outline_next(l, self);
                if r == 0 {
                    pdf_objects.set_obj_outline_last(p.0, l, self);
                }
                l = r;
                if l == 0 {
                    break;
                }
            };
        }
        if pdf_objects.obj_info(p.0) > 0 {
            pdf_objects.set_obj_info(p.0, k);
        } else {
            pdf_objects.set_obj_info(p.0, -k);
        };
        ret = k;
        ret
    }

    /// Return number of outline entries in the same level with `p`.
    ///
    /// §1569
    pub fn outline_list_count(
        &mut self,
        mut p: Pointer,
        pdf_objects: &mut PdfObjects,
    ) -> i32 {
        let mut ret: i32 = 0;
        let mut k: i32 = 0;
        k = 1;
        while pdf_objects.obj_outline_prev(p.0, self) != 0 {
            k += 1;
            p = Pointer(pdf_objects.obj_outline_prev(p.0, self));
        }
        ret = k;
        ret
    }
}

impl PdfObjects {
    /// §1552
    pub fn pdf_check_obj(&mut self, mut t: i32, mut n: i32) -> Result<(), Exit> {
        let mut k: i32 = 0;
        k = self.head_tab[(t - 1) as usize];
        while k != 0 && k != n {
            k = self.obj_link(k);
        }
        if k == 0 {
            return Err(Exit::PdfError(StrNumber(1753), StrNumber(1778)));
        }
        Ok(())
    }
}

impl StringPool {
    /// Flush a string if possible.
    ///
    /// §1562
    pub fn flush_str(&mut self, mut s: StrNumber) {
        if self.flushable(s) {
            self.str_ptr -= 1;
            self.pool_ptr = self.str_start[self.str_ptr.index()];
        }
    }
}

/// # `\write`, `\special` and the other extensions, with those of pdfTeX
///
/// See [`extensions`](crate::extensions).
impl Tex {
    /// Each new type of node that appears in our data structure must be capable
    /// of being displayed, copied, destroyed, and so on. The routines that we
    /// need for write-oriented whatsits are somewhat like those for mark nodes;
    /// other extensions might, of course, involve more subtlety here.
    ///
    /// §1609
    pub fn print_write_whatsit(&mut self, mut s: StrNumber, mut p: Pointer) {
        self.printer.print_esc(s, &mut self.equivalents, &mut self.strings);
        if self.memory.write_stream(p) < 16 {
            self.printer
                .print_int(
                    self.memory.write_stream(p),
                    &mut self.equivalents,
                    &mut self.strings,
                );
        } else if self.memory.write_stream(p) == 16 {
            self.printer.print_char(42, &mut self.equivalents, &mut self.strings);
        } else {
            self.printer.print_char(45, &mut self.equivalents, &mut self.strings);
        };
    }

    /// The following function finds object with identifier `i` and type `t`.
    /// `i < 0` indicates that `-i` should be treated as a string number. If no
    /// such object exists then it will be created. This function is used mainly to
    /// find destination for link annotations and outlines; however it is also used
    /// in [`pdf_ship_out`] (to check whether a Page object already exists) so we need
    /// to declare it together with subroutines needed in [`pdf_hlist_out`] and
    /// [`pdf_vlist_out`].
    ///
    /// §1562
    ///
    /// [`pdf_hlist_out`]: crate::Tex::pdf_hlist_out
    /// [`pdf_ship_out`]: crate::Tex::pdf_ship_out
    /// [`pdf_vlist_out`]: crate::Tex::pdf_vlist_out
    pub fn find_obj(&mut self, mut t: i32, mut i: i32, mut byname: bool) -> i32 {
        let mut ret: i32 = 0;
        ret = self.avl_find_obj(t, i, byname);
        ret
    }

    /// §1562
    pub fn get_obj(
        &mut self,
        mut t: i32,
        mut i: i32,
        mut byname: bool,
    ) -> Result<i32, Exit> {
        let mut ret: i32 = 0;
        let mut r: i32 = 0;
        let mut s: StrNumber = StrNumber(0);
        if (byname) as i32 > 0 {
            s = self.tokens_to_string(Pointer(i))?;
            r = self.find_obj(t, s.0, true);
        } else {
            s = StrNumber(0);
            r = self.find_obj(t, i, false);
        };
        if r == 0 {
            if (byname) as i32 > 0 {
                self.pdf_create_obj(t, -s.0)?;
                s = StrNumber(0);
            } else {
                self.pdf_create_obj(t, i)?;
            };
            r = self.pdf_objects.obj_ptr;
            if t == 5 || t == 6 {
                self.pdf_objects.set_obj_aux(r, 0);
            }
        }
        if s != 0 {
            self.strings.flush_str(s);
        }
        ret = r;
        Ok(ret)
    }

    /// §1562
    pub fn get_microinterval(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut s: i32 = 0;
        let mut m: i32 = 0;
        self.seconds_and_micros(&mut s, &mut m);
        if s - self.pdf_output.epochseconds > 32767 {
            ret = 2147483647;
        } else if self.pdf_output.microseconds > m {
            ret = (((s - 1 - self.pdf_output.epochseconds) * 65536) as f64
                + (m + 1000000 - self.pdf_output.microseconds) as f64 / 100.0 * 65536.0
                    / 10000.0) as i32;
        } else {
            ret = (((s - self.pdf_output.epochseconds) * 65536) as f64
                + (m - self.pdf_output.microseconds) as f64 / 100.0 * 65536.0 / 10000.0)
                as i32;
        };
        ret
    }

    /// After all this preliminary shuffling, we come finally to the routines
    /// that actually send out the requested data. Let’s do `\special` first
    /// (it’s easier).
    ///
    /// §1622
    pub fn special_out(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut old_setting: Selector = Selector(0);
        let mut k: PoolPointer = PoolPointer(0);
        let mut h: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut old_mode: i32 = 0;
        if self.dvi.cur_h != self.dvi.dvi_h {
            self.movement(self.dvi.cur_h - self.dvi.dvi_h, RIGHT1)?;
            self.dvi.dvi_h = self.dvi.cur_h;
        }
        if self.dvi.cur_v != self.dvi.dvi_v {
            self.movement(self.dvi.cur_v - self.dvi.dvi_v, DOWN1)?;
            self.dvi.dvi_v = self.dvi.cur_v;
        }
        old_setting = self.printer.selector;
        self.printer.selector = NEW_STRING;
        self.printer.selector = old_setting;
        if self.memory.subtype(p) == 4 {
            q = self.get_avail()?;
            self.memory.set_info(q, 637);
            r = self.get_avail()?;
            self.memory.set_link(q, r);
            self.memory.set_info(r, 619617);
            self.begin_token_list(q, INSERTED)?;
            self.begin_token_list(self.memory.write_tokens(p), WRITE_TEXT)?;
            q = self.get_avail()?;
            self.memory.set_info(q, 379);
            self.begin_token_list(q, INSERTED)?;
            old_mode = self.modes.mode();
            self.modes.set_mode(0);
            self.input.cur_cs = self.printer.write_loc;
            q = self.scan_toks(false, true)?;
            self.get_token()?;
            if self.input.cur_tok != 619617 {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(1895, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = StrNumber(1896);
                self.errors.help_line[0] = StrNumber(1416);
                self.error()?;
                loop {
                    self.get_token()?;
                    if self.input.cur_tok == 619617 {
                        break;
                    }
                };
            }
            self.modes.set_mode(old_mode);
            self.end_token_list()?;
            h = self.input.def_ref;
        } else {
            h = self.memory.write_tokens(p);
        };
        self.printer.selector = NEW_STRING;
        self.show_token_list(
            self.memory.link(h).0,
            0,
            POOL_SIZE - self.strings.pool_ptr.0,
        );
        self.printer.selector = old_setting;
        if self.strings.pool_ptr + 1 > POOL_SIZE {
            return Err(
                Exit::Overflow(StrNumber(259), POOL_SIZE - self.strings.init_pool_ptr.0),
            );
        }
        if self.strings.cur_length() < 256 {
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = XXX1 as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = self.strings.cur_length() as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
        } else {
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = XXX4 as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
            self.dvi.dvi_four(self.strings.cur_length());
        };
        for i0 in self
            .strings
            .str_start[self.strings.str_ptr.index()]
            .0..=(self.strings.pool_ptr - 1).0
        {
            k = PoolPointer(i0);
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = self.strings.str_pool[k.index()]
                as i32 as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
        }
        self.strings.pool_ptr = self.strings.str_start[self.strings.str_ptr.index()];
        if self.memory.subtype(p) == 4 {
            self.memory.flush_list(self.input.def_ref);
        }
        Ok(())
    }

    /// §1624
    pub fn write_out(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut old_setting: Selector = Selector(0);
        let mut old_mode: i32 = 0;
        let mut j: i32 = 0;
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        q = self.get_avail()?;
        self.memory.set_info(q, 637);
        r = self.get_avail()?;
        self.memory.set_link(q, r);
        self.memory.set_info(r, 619617);
        self.begin_token_list(q, INSERTED)?;
        self.begin_token_list(self.memory.write_tokens(p), WRITE_TEXT)?;
        q = self.get_avail()?;
        self.memory.set_info(q, 379);
        self.begin_token_list(q, INSERTED)?;
        old_mode = self.modes.mode();
        self.modes.set_mode(0);
        self.input.cur_cs = self.printer.write_loc;
        q = self.scan_toks(false, true)?;
        self.get_token()?;
        if self.input.cur_tok != 619617 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(1895, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = StrNumber(1896);
            self.errors.help_line[0] = StrNumber(1416);
            self.error()?;
            loop {
                self.get_token()?;
                if self.input.cur_tok == 619617 {
                    break;
                }
            };
        }
        self.modes.set_mode(old_mode);
        self.end_token_list()?;
        old_setting = self.printer.selector;
        j = self.memory.write_stream(p);
        if self.printer.write_open[j as usize] {
            self.printer.selector = Selector(j);
        } else {
            if j == 17 && self.printer.selector == TERM_AND_LOG {
                self.printer.selector = LOG_ONLY;
            }
            self.printer
                .print_nl(StrNumber(347), &mut self.equivalents, &mut self.strings);
        };
        self.token_show(self.input.def_ref);
        self.printer.print_ln();
        self.memory.flush_list(self.input.def_ref);
        self.printer.selector = old_setting;
        Ok(())
    }

    /// The `out_what` procedure takes care of outputting whatsit nodes for
    /// [`vlist_out`] and [`hlist_out`].
    ///
    /// §1627
    ///
    /// [`hlist_out`]: crate::Tex::hlist_out
    /// [`vlist_out`]: crate::Tex::vlist_out
    pub fn out_what(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut j: i32 = 0;
        let mut old_setting: Selector = Selector(0);
        match self.memory.subtype(p) {
            OPEN_NODE | WRITE_NODE | CLOSE_NODE => {
                if !self.dvi.doing_leaders {
                    j = self.memory.write_stream(p);
                    if self.memory.subtype(p) == WRITE_NODE {
                        self.write_out(p)?;
                    } else {
                        if self.printer.write_open[j as usize] {
                            let mut t0 = take(&mut self.printer.write_file[j as usize]);
                            let r1 = a_close(&mut t0);
                            self.printer.write_file[j as usize] = t0;
                            r1;
                        }
                        if self.memory.subtype(p) == CLOSE_NODE {
                            self.printer.write_open[j as usize] = false;
                        } else if j < 16 {
                            self.files.cur_name = StrNumber(self.memory.open_name(p));
                            self.files.cur_area = StrNumber(self.memory.open_area(p));
                            self.files.cur_ext = StrNumber(self.memory.open_ext(p));
                            if self.files.cur_ext == 347 {
                                self.files.cur_ext = StrNumber(936);
                            }
                            self.files
                                .pack_file_name(
                                    self.files.cur_name,
                                    self.files.cur_area,
                                    self.files.cur_ext,
                                    &mut self.strings,
                                );
                            while !{
                                let mut t2 = take(&mut self.printer.write_file[j as usize]);
                                let r3 = self.files.a_open_out(&mut t2);
                                self.printer.write_file[j as usize] = t2;
                                r3
                            } {
                                self.prompt_file_name(StrNumber(1898), StrNumber(936))?;
                            }
                            self.printer.write_open[j as usize] = true;
                            if self.files.log_opened {
                                old_setting = self.printer.selector;
                                if self.equivalents.tracing_online() <= 0 {
                                    self.printer.selector = LOG_ONLY;
                                } else {
                                    self.printer.selector = TERM_AND_LOG;
                                };
                                self.printer
                                    .print_nl(
                                        StrNumber(1899),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print_int(j, &mut self.equivalents, &mut self.strings);
                                self.printer
                                    .print(1900, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_file_name(
                                        self.files.cur_name.0,
                                        self.files.cur_area.0,
                                        self.files.cur_ext.0,
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(935, &mut self.equivalents, &mut self.strings);
                                self.printer
                                    .print_nl(
                                        StrNumber(347),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer.print_ln();
                                self.printer.selector = old_setting;
                            }
                        }
                    };
                }
            }
            SPECIAL_NODE | 4 => {
                self.special_out(p)?;
            }
            LANGUAGE_NODE => {}
            23 => {
                self.extensions.pdf_last_x_pos = (self.dvi.cur_h + 4736286).0;
                self.extensions.pdf_last_y_pos = (self.extensions.cur_page_height
                    - self.dvi.cur_v - 4736286)
                    .0;
            }
            _ => {
                if PDFTEX_FIRST_EXTENSION_CODE <= self.memory.subtype(p)
                    && self.memory.subtype(p) <= 50
                {
                    return Err(Exit::PdfError(StrNumber(1836), StrNumber(1897)));
                } else {
                    return Err(Exit::Confusion(StrNumber(1836)));
                };
            }
        };
        Ok(())
    }

    /// When a destination is created we need to check whether another destination
    /// with the same identifier already exists and give a warning if needed.
    ///
    /// §1571
    pub fn warn_dest_dup(
        &mut self,
        mut id: i32,
        mut byname: i32,
        mut s1: StrNumber,
        mut s2: StrNumber,
    ) {
        if self.equivalents.pdf_suppress_warning_dup_dest() > 0 {
            return;
        }
        self.pdf_warning(s1, StrNumber(1822), true, false);
        if byname > 0 {
            self.printer.print(1806, &mut self.equivalents, &mut self.strings);
            self.print_mark(id);
        } else {
            self.printer.print(1184, &mut self.equivalents, &mut self.strings);
            self.printer.print_int(id, &mut self.equivalents, &mut self.strings);
        };
        self.printer.print(1823, &mut self.equivalents, &mut self.strings);
        self.printer.print(s2.0, &mut self.equivalents, &mut self.strings);
        self.printer.print_ln();
        self.show_context();
    }

    /// Write an action specification.
    ///
    /// The following procedures are needed for outputting whatsit nodes for
    /// pdfTeX.
    ///
    /// §1637
    pub fn write_action(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut s: StrNumber = StrNumber(0);
        let mut d: i32 = 0;
        if self.memory.type_(p) == 3 {
            self.pdf_print_toks_ln(self.memory.pdf_action_user_tokens(p))?;
            return Ok(());
        }
        self.pdf_print(StrNumber(1230))?;
        if self.memory.pdf_action_file(p) != 0 {
            self.pdf_print(StrNumber(1903))?;
            s = self.tokens_to_string(self.memory.pdf_action_file(p))?;
            if self.strings.str_pool[self.strings.str_start[s.index()].index()] as i32
                == 40
                && self
                    .strings
                    .str_pool[(self.strings.str_start[s.index()] + self.strings.length(s)
                    - 1)
                    .index()] as i32 == 41
            {
                self.pdf_print(s)?;
            } else {
                self.pdf_print_str(s)?;
            };
            self.strings.flush_str(s);
            self.pdf_print(StrNumber(32))?;
            if self.memory.pdf_action_new_window(p.0) > 0 {
                self.pdf_print(StrNumber(1904))?;
                if self.memory.pdf_action_new_window(p.0) == 1 {
                    self.pdf_print(StrNumber(1905))?;
                } else {
                    self.pdf_print(StrNumber(1906))?;
                };
            }
        }
        match self.memory.type_(p) {
            Type(0) => {
                if self.memory.pdf_action_file(p) == 0 {
                    self.pdf_print(StrNumber(1907))?;
                    let t0 = self.get_obj(1, self.memory.link(p).0, false)?;
                    self.pdf_print_int(t0)?;
                    self.pdf_print(StrNumber(1063))?;
                } else {
                    self.pdf_print(StrNumber(1908))?;
                    self.pdf_print_int((self.memory.link(p) - 1).0)?;
                };
                if self.pdf_output.pdf_os_mode
                    && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
                {
                    self.pdf_output.pdf_os_get_os_buf(1)?;
                } else if !self.pdf_output.pdf_os_mode
                    && 1 > self.pdf_output.pdf_buf_size
                {
                    return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                } else if !self.pdf_output.pdf_os_mode
                    && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
                {
                    self.pdf_flush()?;
                }
                ({
                    if self.pdf_output.pdf_buf == 0 {
                        &mut self.pdf_output.pdf_op_buf
                    } else {
                        &mut self.pdf_output.pdf_os_buf
                    }
                })[self.pdf_output.pdf_ptr as usize] = 32;
                self.pdf_output.pdf_ptr += 1;
                let t1 = self.tokens_to_string(self.memory.pdf_action_page_tokens(p))?;
                self.pdf_print(t1)?;
                self.strings.flush_str(self.pdf_fonts.last_tokens_string);
                if self.pdf_output.pdf_os_mode
                    && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
                {
                    self.pdf_output.pdf_os_get_os_buf(1)?;
                } else if !self.pdf_output.pdf_os_mode
                    && 1 > self.pdf_output.pdf_buf_size
                {
                    return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                } else if !self.pdf_output.pdf_os_mode
                    && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
                {
                    self.pdf_flush()?;
                }
                ({
                    if self.pdf_output.pdf_buf == 0 {
                        &mut self.pdf_output.pdf_op_buf
                    } else {
                        &mut self.pdf_output.pdf_os_buf
                    }
                })[self.pdf_output.pdf_ptr as usize] = 93;
                self.pdf_output.pdf_ptr += 1;
            }
            Type(1) => {
                if self.memory.pdf_action_file(p) == 0 {
                    self.pdf_print(StrNumber(1909))?;
                    d = self
                        .get_obj(
                            5,
                            self.memory.link(p).0,
                            (self.memory.subtype(p) % 2 != 0),
                        )?;
                } else {
                    self.pdf_print(StrNumber(1910))?;
                };
                if self.memory.subtype(p) % 2 == 1 {
                    let t2 = self.tokens_to_string(self.memory.link(p))?;
                    self.pdf_str_entry(StrNumber(68), t2)?;
                    self.strings.flush_str(self.pdf_fonts.last_tokens_string);
                } else if self.memory.pdf_action_file(p) == 0 {
                    self.pdf_indirect(StrNumber(68), d)?;
                } else {
                    return Err(Exit::PdfError(StrNumber(1836), StrNumber(1811)));
                };
            }
            Type(2) => {
                self.pdf_print(StrNumber(1911))?;
                if self.memory.pdf_action_file(p) == 0 {
                    d = self
                        .get_obj(
                            10,
                            self.memory.link(p).0,
                            (self.memory.subtype(p) % 2 != 0),
                        )?;
                }
                if self.memory.subtype(p) % 2 == 1 {
                    let t3 = self.tokens_to_string(self.memory.link(p))?;
                    self.pdf_str_entry(StrNumber(68), t3)?;
                    self.strings.flush_str(self.pdf_fonts.last_tokens_string);
                } else if self.memory.pdf_action_file(p) == 0 {
                    self.pdf_indirect(StrNumber(68), d)?;
                } else {
                    self.pdf_int_entry(StrNumber(68), self.memory.link(p).0)?;
                };
            }
            _ => {}
        };
        if self.memory.pdf_action_struct_id(p) != 0 {
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_output.pdf_os_get_os_buf(1)?;
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
            } else if !self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush()?;
            }
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = 32;
            self.pdf_output.pdf_ptr += 1;
            if self.memory.pdf_action_file(p) == 0 {
                let t4 = self
                    .get_obj(
                        6,
                        self.memory.pdf_action_struct_id(p).0,
                        (self.memory.subtype(p) / 2 % 2 != 0),
                    )?;
                self.pdf_indirect(StrNumber(1912), t4)?;
            } else {
                self.pdf_print(StrNumber(1913))?;
                let t5 = self.tokens_to_string(self.memory.pdf_action_struct_id(p))?;
                self.pdf_print(t5)?;
                self.strings.flush_str(self.pdf_fonts.last_tokens_string);
            };
        }
        self.pdf_print(StrNumber(1231))?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush()?;
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
        Ok(())
    }

    /// §1637
    pub fn set_rect_dimens(
        &mut self,
        mut p: Pointer,
        mut parent_box: Pointer,
        mut x: Scaled,
        mut y: Scaled,
        mut w: Scaled,
        mut h: Scaled,
        mut d: Scaled,
        mut margin: Scaled,
    ) {
        self.memory.set_pdf_left(p, self.dvi.cur_h);
        if w == -1073741824 {
            self.memory.set_pdf_right(p, x + self.memory.width(parent_box));
        } else {
            self.memory.set_pdf_right(p, self.dvi.cur_h + w);
        };
        if h == -1073741824 {
            self.memory.set_pdf_top(p, y - self.memory.height(parent_box));
        } else {
            self.memory.set_pdf_top(p, self.dvi.cur_v - h);
        };
        if d == -1073741824 {
            self.memory.set_pdf_bottom(p, y + self.memory.depth(parent_box));
        } else {
            self.memory.set_pdf_bottom(p, self.dvi.cur_v + d);
        };
        if self.extensions.is_shipping_page && self.matrixused() {
            self.matrixtransformrect(
                self.memory.pdf_left(p).0,
                (self.extensions.cur_page_height - self.memory.pdf_bottom(p)).0,
                self.memory.pdf_right(p).0,
                (self.extensions.cur_page_height - self.memory.pdf_top(p)).0,
            );
            let t0 = Scaled(self.getllx());
            self.memory.set_pdf_left(p, t0);
            let t1 = self.extensions.cur_page_height - Scaled(self.getlly());
            self.memory.set_pdf_bottom(p, t1);
            let t2 = Scaled(self.geturx());
            self.memory.set_pdf_right(p, t2);
            let t3 = self.extensions.cur_page_height - Scaled(self.getury());
            self.memory.set_pdf_top(p, t3);
        }
        self.memory.set_pdf_left(p, self.memory.pdf_left(p) - margin);
        self.memory.set_pdf_top(p, self.memory.pdf_top(p) - margin);
        self.memory.set_pdf_right(p, self.memory.pdf_right(p) + margin);
        self.memory.set_pdf_bottom(p, self.memory.pdf_bottom(p) + margin);
    }

    /// §1637
    pub fn do_annot(
        &mut self,
        mut p: Pointer,
        mut parent_box: Pointer,
        mut x: Scaled,
        mut y: Scaled,
    ) -> Result<(), Exit> {
        if !self.extensions.is_shipping_page {
            return Err(Exit::PdfError(StrNumber(1836), StrNumber(1914)));
        }
        if self.dvi.doing_leaders {
            return Ok(());
        }
        if self.pdf_objects.is_obj_scheduled(self.memory.pdf_annot_objnum(p)) {
            let t0 = self.pdf_new_objnum()?;
            self.memory.set_pdf_annot_objnum(p, t0);
        }
        self.set_rect_dimens(
            p,
            parent_box,
            x,
            y,
            self.memory.pdf_width(p),
            self.memory.pdf_height(p),
            self.memory.pdf_depth(p),
            Scaled(0),
        );
        self.pdf_objects.set_obj_aux(self.memory.pdf_annot_objnum(p), p.0);
        self.pdf_objects.pdf_append_list_arg = self.memory.pdf_annot_objnum(p);
        self.extensions.pdf_annot_list = self
            .append_ptr(
                self.extensions.pdf_annot_list,
                self.pdf_objects.pdf_append_list_arg,
            )?;
        if self.pdf_objects.obj_offset(self.memory.pdf_annot_objnum(p)) == -2 {
            self.pdf_objects.set_obj_offset(self.memory.pdf_annot_objnum(p), -1);
        }
        Ok(())
    }

    /// §1642
    pub fn push_link_level(&mut self, mut p: Pointer) -> Result<(), Exit> {
        if self.extensions.pdf_link_stack_ptr >= PDF_MAX_LINK_LEVEL {
            return Err(Exit::Overflow(StrNumber(1915), PDF_MAX_LINK_LEVEL));
        }
        self.pdfassert(
            self.memory.type_(p) == WHATSIT_NODE && self.memory.subtype(p) == 16,
        );
        self.extensions.pdf_link_stack_ptr += 1;
        self
            .extensions
            .pdf_link_stack[(self.extensions.pdf_link_stack_ptr - 1) as usize]
            .nesting_level = self.dvi.cur_s;
        self
            .extensions
            .pdf_link_stack[(self.extensions.pdf_link_stack_ptr - 1) as usize]
            .link_node = self.copy_node_list(p)?;
        self
            .extensions
            .pdf_link_stack[(self.extensions.pdf_link_stack_ptr - 1) as usize]
            .ref_link_node = p;
        Ok(())
    }

    /// §1642
    pub fn pop_link_level(&mut self) -> Result<(), Exit> {
        self.pdfassert(self.extensions.pdf_link_stack_ptr > 0);
        self.memory
            .flush_node_list(
                self
                    .extensions
                    .pdf_link_stack[(self.extensions.pdf_link_stack_ptr - 1) as usize]
                    .link_node,
            )?;
        self.extensions.pdf_link_stack_ptr -= 1;
        Ok(())
    }

    /// §1642
    pub fn do_link(
        &mut self,
        mut p: Pointer,
        mut parent_box: Pointer,
        mut x: Scaled,
        mut y: Scaled,
    ) -> Result<(), Exit> {
        if !self.extensions.is_shipping_page {
            return Err(Exit::PdfError(StrNumber(1836), StrNumber(1916)));
        }
        self.pdfassert(self.memory.type_(parent_box) == HLIST_NODE);
        if self.pdf_objects.is_obj_scheduled(self.memory.pdf_link_objnum(p)) {
            let t0 = self.pdf_new_objnum()?;
            self.memory.set_pdf_link_objnum(p, t0);
        }
        self.push_link_level(p)?;
        self.set_rect_dimens(
            p,
            parent_box,
            x,
            y,
            self.memory.pdf_width(p),
            self.memory.pdf_height(p),
            self.memory.pdf_depth(p),
            self.equivalents.pdf_link_margin(),
        );
        self.pdf_objects.set_obj_aux(self.memory.pdf_link_objnum(p), p.0);
        self.pdf_objects.pdf_append_list_arg = self.memory.pdf_link_objnum(p);
        self.extensions.pdf_link_list = self
            .append_ptr(
                self.extensions.pdf_link_list,
                self.pdf_objects.pdf_append_list_arg,
            )?;
        if self.pdf_objects.obj_offset(self.memory.pdf_link_objnum(p)) == -2 {
            self.pdf_objects.set_obj_offset(self.memory.pdf_link_objnum(p), -1);
        }
        Ok(())
    }

    /// §1642
    pub fn end_link(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        if self.extensions.pdf_link_stack_ptr < 1 {
            return Err(Exit::PdfError(StrNumber(1836), StrNumber(1917)));
        }
        if self
            .extensions
            .pdf_link_stack[(self.extensions.pdf_link_stack_ptr - 1) as usize]
            .nesting_level != self.dvi.cur_s
        {
            self.pdf_warning(StrNumber(0), StrNumber(1918), true, true);
        }
        if self
            .memory
            .pdf_width(
                self
                    .extensions
                    .pdf_link_stack[(self.extensions.pdf_link_stack_ptr - 1) as usize]
                    .link_node,
            ) == -1073741824
        {
            p = self
                .extensions
                .pdf_link_stack[(self.extensions.pdf_link_stack_ptr - 1) as usize]
                .ref_link_node;
            if self.extensions.is_shipping_page && self.matrixused() {
                self.matrixrecalculate(
                    (self.dvi.cur_h + self.equivalents.pdf_link_margin()).0,
                );
                let t0 = Scaled(self.getllx()) - self.equivalents.pdf_link_margin();
                self.memory.set_pdf_left(p, t0);
                let t1 = self.extensions.cur_page_height - Scaled(self.getury())
                    - self.equivalents.pdf_link_margin();
                self.memory.set_pdf_top(p, t1);
                let t2 = Scaled(self.geturx()) + self.equivalents.pdf_link_margin();
                self.memory.set_pdf_right(p, t2);
                let t3 = self.extensions.cur_page_height - Scaled(self.getlly())
                    + self.equivalents.pdf_link_margin();
                self.memory.set_pdf_bottom(p, t3);
            } else {
                self.memory
                    .set_pdf_right(
                        p,
                        self.dvi.cur_h + self.equivalents.pdf_link_margin(),
                    );
            };
        }
        self.pop_link_level()?;
        Ok(())
    }

    /// Append a new pdf annot to [`pdf_link_list`].
    ///
    /// For “running” annotations we must append a new node when the end of
    /// annotation is in other box than its start. The new created node is identical to
    /// corresponding whatsit node representing the start of annotation,  but its
    /// [`info`] field is `max_halfword`. We set [`info`] field just before destroying the
    /// node, in order to use [`flush_node_list`] to do the job.
    ///
    /// §1643
    ///
    /// [`flush_node_list`]: crate::memory::Memory::flush_node_list
    /// [`info`]: crate::memory::Memory::info
    /// [`pdf_link_list`]: field@crate::extensions::Extensions::pdf_link_list
    pub fn append_link(
        &mut self,
        mut parent_box: Pointer,
        mut x: Scaled,
        mut y: Scaled,
        mut i: i32,
    ) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        self.pdfassert(self.memory.type_(parent_box) == HLIST_NODE);
        p = self
            .copy_node_list(self.extensions.pdf_link_stack[(i - 1) as usize].link_node)?;
        self.extensions.pdf_link_stack[(i - 1) as usize].ref_link_node = p;
        self.memory.set_info(p, 268435455);
        self.memory.set_link(p, Pointer(0));
        self.set_rect_dimens(
            p,
            parent_box,
            x,
            y,
            self.memory.pdf_width(p),
            self.memory.pdf_height(p),
            self.memory.pdf_depth(p),
            self.equivalents.pdf_link_margin(),
        );
        self.pdf_create_obj(0, 0)?;
        self.pdf_objects.set_obj_aux(self.pdf_objects.obj_ptr, p.0);
        self.pdf_objects.pdf_append_list_arg = self.pdf_objects.obj_ptr;
        self.extensions.pdf_link_list = self
            .append_ptr(
                self.extensions.pdf_link_list,
                self.pdf_objects.pdf_append_list_arg,
            )?;
        Ok(())
    }

    /// Threads are handled in similar way as link annotations.
    ///
    /// §1644
    pub fn append_bead(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut c: i32 = 0;
        let mut t: i32 = 0;
        if !self.extensions.is_shipping_page {
            return Err(Exit::PdfError(StrNumber(1836), StrNumber(1919)));
        }
        t = self
            .get_obj(
                10,
                self.memory.pdf_thread_id(p),
                (self.memory.pdf_thread_named_id(p) != 0),
            )?;
        b = self.pdf_new_objnum()?;
        let t0 = self.pdf_memory.pdf_get_mem(5)?;
        self.pdf_objects.set_obj_aux(b, t0);
        self.pdf_objects
            .set_obj_bead_page(b, self.pdf_objects.pdf_last_page, &mut self.pdf_memory);
        self.pdf_objects.set_obj_bead_rect(b, p.0, &mut self.pdf_memory);
        if self.memory.pdf_thread_attr(p) != 0 {
            let t1 = self.tokens_to_string(Pointer(self.memory.pdf_thread_attr(p)))?.0;
            self.pdf_objects.set_obj_bead_attr(b, t1, &mut self.pdf_memory);
        } else {
            self.pdf_objects.set_obj_bead_attr(b, 0, &mut self.pdf_memory);
        };
        if self.pdf_objects.obj_aux(t) == 0 {
            self.pdf_objects.set_obj_aux(t, b);
            self.pdf_objects.set_obj_bead_next(b, b, &mut self.pdf_memory);
            self.pdf_objects.set_obj_bead_prev(b, b, &mut self.pdf_memory);
        } else {
            a = self.pdf_objects.obj_aux(t);
            c = self.pdf_objects.obj_bead_prev(a, &self.pdf_memory);
            self.pdf_objects.set_obj_bead_prev(b, c, &mut self.pdf_memory);
            self.pdf_objects.set_obj_bead_next(b, a, &mut self.pdf_memory);
            self.pdf_objects.set_obj_bead_prev(a, b, &mut self.pdf_memory);
            self.pdf_objects.set_obj_bead_next(c, b, &mut self.pdf_memory);
        };
        self.pdf_objects.pdf_append_list_arg = b;
        self.extensions.pdf_bead_list = self
            .append_ptr(
                self.extensions.pdf_bead_list,
                self.pdf_objects.pdf_append_list_arg,
            )?;
        Ok(())
    }

    /// §1644
    pub fn do_thread(
        &mut self,
        mut p: Pointer,
        mut parent_box: Pointer,
        mut x: Scaled,
        mut y: Scaled,
    ) -> Result<(), Exit> {
        if self.dvi.doing_leaders {
            return Ok(());
        }
        if self.memory.subtype(p) == 21 {
            self.extensions.pdf_thread_wd = self.memory.pdf_width(p);
            self.extensions.pdf_thread_ht = self.memory.pdf_height(p);
            self.extensions.pdf_thread_dp = self.memory.pdf_depth(p);
            self.extensions.pdf_last_thread_id = self.memory.pdf_thread_id(p);
            self.extensions.pdf_last_thread_named_id = self.memory.pdf_thread_named_id(p)
                > 0;
            if self.extensions.pdf_last_thread_named_id {
                self.memory
                    .set_token_ref_count(
                        self.memory.pdf_thread_id(p),
                        self.memory.token_ref_count(self.memory.pdf_thread_id(p)) + 1,
                    );
            }
            self.extensions.pdf_thread_level = self.dvi.cur_s;
        }
        self.set_rect_dimens(
            p,
            parent_box,
            x,
            y,
            self.memory.pdf_width(p),
            self.memory.pdf_height(p),
            self.memory.pdf_depth(p),
            self.equivalents.pdf_thread_margin(),
        );
        self.append_bead(p)?;
        self.extensions.last_thread = p;
        Ok(())
    }

    /// §1644
    pub fn append_thread(
        &mut self,
        mut parent_box: Pointer,
        mut x: Scaled,
        mut y: Scaled,
    ) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        p = self.get_node(7)?;
        self.memory.set_info(p, 268435455);
        self.memory.set_link(p, Pointer(0));
        self.memory.set_pdf_width(p, self.extensions.pdf_thread_wd);
        self.memory.set_pdf_height(p, self.extensions.pdf_thread_ht);
        self.memory.set_pdf_depth(p, self.extensions.pdf_thread_dp);
        self.memory.set_pdf_thread_attr(p, 0);
        self.memory.set_pdf_thread_id(p, self.extensions.pdf_last_thread_id);
        if self.extensions.pdf_last_thread_named_id {
            self.memory
                .set_token_ref_count(
                    self.memory.pdf_thread_id(p),
                    self.memory.token_ref_count(self.memory.pdf_thread_id(p)) + 1,
                );
            self.memory.set_pdf_thread_named_id(p, 1);
        } else {
            self.memory.set_pdf_thread_named_id(p, 0);
        };
        self.set_rect_dimens(
            p,
            parent_box,
            x,
            y,
            self.memory.pdf_width(p),
            self.memory.pdf_height(p),
            self.memory.pdf_depth(p),
            self.equivalents.pdf_thread_margin(),
        );
        self.append_bead(p)?;
        self.extensions.last_thread = p;
        Ok(())
    }

    /// §1644
    pub fn end_thread(&mut self) -> Result<(), Exit> {
        if self.extensions.pdf_thread_level != self.dvi.cur_s {
            return Err(Exit::PdfError(StrNumber(1836), StrNumber(1920)));
        }
        if self.extensions.pdf_thread_dp == -1073741824
            && self.extensions.last_thread != 0
        {
            self.memory
                .set_pdf_bottom(
                    self.extensions.last_thread,
                    self.dvi.cur_v + self.equivalents.pdf_thread_margin(),
                );
        }
        if self.extensions.pdf_last_thread_named_id {
            self.memory.delete_token_ref(Pointer(self.extensions.pdf_last_thread_id));
        }
        self.extensions.last_thread = Pointer(0);
        Ok(())
    }

    /// §1644
    pub fn do_dest(
        &mut self,
        mut p: Pointer,
        mut parent_box: Pointer,
        mut x: Scaled,
        mut y: Scaled,
    ) -> Result<(), Exit> {
        let mut k: i32 = 0;
        if !self.extensions.is_shipping_page {
            return Err(Exit::PdfError(StrNumber(1836), StrNumber(1921)));
        }
        if self.dvi.doing_leaders {
            return Ok(());
        }
        if self.memory.pdf_dest_objnum(p.0) == 0 {
            k = self
                .get_obj(
                    5,
                    self.memory.pdf_dest_id(p),
                    (self.memory.pdf_dest_named_id(p) != 0),
                )?;
        } else {
            k = self
                .get_obj(
                    6,
                    self.memory.pdf_dest_id(p),
                    (self.memory.pdf_dest_named_id(p) != 0),
                )?;
        };
        if self.pdf_objects.obj_aux(k) != 0 {
            self.warn_dest_dup(
                self.memory.pdf_dest_id(p),
                self.memory.pdf_dest_named_id(p),
                StrNumber(1836),
                StrNumber(1837),
            );
            return Ok(());
        }
        self.pdf_objects.set_obj_aux(k, p.0);
        self.pdf_objects.pdf_append_list_arg = k;
        self.extensions.pdf_dest_list = self
            .append_ptr(
                self.extensions.pdf_dest_list,
                self.pdf_objects.pdf_append_list_arg,
            )?;
        match self.memory.pdf_dest_type(p) {
            Type(0) => {
                if self.matrixused() {
                    self.set_rect_dimens(
                        p,
                        parent_box,
                        x,
                        y,
                        self.memory.pdf_width(p),
                        self.memory.pdf_height(p),
                        self.memory.pdf_depth(p),
                        self.equivalents.pdf_dest_margin(),
                    );
                } else {
                    self.memory.set_pdf_left(p, self.dvi.cur_h);
                    self.memory.set_pdf_top(p, self.dvi.cur_v);
                };
            }
            Type(2) | Type(5) => {
                if self.matrixused() {
                    self.set_rect_dimens(
                        p,
                        parent_box,
                        x,
                        y,
                        self.memory.pdf_width(p),
                        self.memory.pdf_height(p),
                        self.memory.pdf_depth(p),
                        self.equivalents.pdf_dest_margin(),
                    );
                } else {
                    self.memory.set_pdf_top(p, self.dvi.cur_v);
                };
            }
            Type(3) | Type(6) => {
                if self.matrixused() {
                    self.set_rect_dimens(
                        p,
                        parent_box,
                        x,
                        y,
                        self.memory.pdf_width(p),
                        self.memory.pdf_height(p),
                        self.memory.pdf_depth(p),
                        self.equivalents.pdf_dest_margin(),
                    );
                } else {
                    self.memory.set_pdf_left(p, self.dvi.cur_h);
                };
            }
            Type(1) | Type(4) => {}
            Type(7) => {
                self.set_rect_dimens(
                    p,
                    parent_box,
                    x,
                    y,
                    self.memory.pdf_width(p),
                    self.memory.pdf_height(p),
                    self.memory.pdf_depth(p),
                    self.equivalents.pdf_dest_margin(),
                );
            }
            _ => {}
        };
        Ok(())
    }

    /// §1644
    pub fn out_form(&mut self, mut p: Pointer) -> Result<(), Exit> {
        self.pdf_end_text()?;
        self.pdf_print(StrNumber(113))?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush()?;
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
        if self
            .memory
            .pdf_lookup_list(
                self.extensions.pdf_xform_list,
                self.memory.pdf_xform_objnum(p),
            )
            .0 == 0
        {
            self.pdf_objects.pdf_append_list_arg = self.memory.pdf_xform_objnum(p);
            self.extensions.pdf_xform_list = self
                .append_ptr(
                    self.extensions.pdf_xform_list,
                    self.pdf_objects.pdf_append_list_arg,
                )?;
        }
        self.dvi.cur_v
            += self
                .pdf_objects
                .obj_xform_depth(self.memory.pdf_xform_objnum(p), &self.pdf_memory);
        self.pdf_print(StrNumber(1022))?;
        self.pdf_print_bp(self.pdf_page.pdf_x(self.dvi.cur_h))?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush()?;
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 32;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_print_bp(self.pdf_page.pdf_origin_v - self.dvi.cur_v)?;
        self.pdf_print(StrNumber(1023))?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush()?;
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_print(StrNumber(1138))?;
        self.pdf_print_int(self.pdf_objects.obj_info(self.memory.pdf_xform_objnum(p)))?;
        if self.pdf_fonts.pdf_resname_prefix != 0 {
            self.pdf_print(self.pdf_fonts.pdf_resname_prefix)?;
        }
        self.pdf_print(StrNumber(1922))?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush()?;
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_print(StrNumber(81))?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush()?;
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
        Ok(())
    }

    /// §1644
    pub fn out_image(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut image: i32 = 0;
        let mut groupref: i32 = 0;
        let mut img_w: i32 = 0;
        let mut img_h: i32 = 0;
        image = self
            .pdf_objects
            .obj_ximage_data(self.memory.pdf_ximage_objnum(p), &self.pdf_memory);
        if self.image_rotate(image) == 90 || self.image_rotate(image) == 270 {
            img_h = self.image_width(image);
            img_w = self.image_height(image);
        } else {
            img_w = self.image_width(image);
            img_h = self.image_height(image);
        };
        self.pdf_end_text()?;
        self.pdf_print(StrNumber(113))?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush()?;
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
        if self
            .memory
            .pdf_lookup_list(
                self.extensions.pdf_ximage_list,
                self.memory.pdf_ximage_objnum(p),
            )
            .0 == 0
        {
            self.pdf_objects.pdf_append_list_arg = self.memory.pdf_ximage_objnum(p);
            self.extensions.pdf_ximage_list = self
                .append_ptr(
                    self.extensions.pdf_ximage_list,
                    self.pdf_objects.pdf_append_list_arg,
                )?;
        }
        if !self.is_pdf_image(image) {
            if self.is_png_image(image) {
                groupref = self.get_image_group_ref(image);
                if groupref > 0 && self.pdf_output.pdf_page_group_val == 0 {
                    self.pdf_output.pdf_page_group_val = groupref;
                }
            }
            let t0 = self
                .ext_xn_over_d(
                    self.memory.pdf_width(p).0,
                    self.pdf_output.ten_pow[6],
                    self.pdf_output.one_hundred_bp.0,
                );
            self.pdf_print_real(t0, 4)?;
            self.pdf_print(StrNumber(1133))?;
            let t1 = self
                .ext_xn_over_d(
                    (self.memory.pdf_height(p) + self.memory.pdf_depth(p)).0,
                    self.pdf_output.ten_pow[6],
                    self.pdf_output.one_hundred_bp.0,
                );
            self.pdf_print_real(t1, 4)?;
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_output.pdf_os_get_os_buf(1)?;
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
            } else if !self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush()?;
            }
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = 32;
            self.pdf_output.pdf_ptr += 1;
            self.pdf_print_bp(self.pdf_page.pdf_x(self.dvi.cur_h))?;
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_output.pdf_os_get_os_buf(1)?;
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
            } else if !self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush()?;
            }
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = 32;
            self.pdf_output.pdf_ptr += 1;
            self.pdf_print_bp(self.pdf_page.pdf_origin_v - self.dvi.cur_v)?;
        } else {
            groupref = self.get_image_group_ref(image);
            if groupref != 0 && self.pdf_output.pdf_page_group_val == 0 {
                if groupref == -1 {
                    self.pdf_output.pdf_page_group_val = self.pdf_new_objnum()?;
                    self.set_image_group_ref(image, self.pdf_output.pdf_page_group_val);
                } else {
                    self.pdf_output.pdf_page_group_val = groupref;
                };
            }
            let t2 = self
                .ext_xn_over_d(
                    self.memory.pdf_width(p).0,
                    self.pdf_output.ten_pow[6],
                    img_w,
                );
            self.pdf_print_real(t2, 6)?;
            self.pdf_print(StrNumber(1133))?;
            let t3 = self
                .ext_xn_over_d(
                    (self.memory.pdf_height(p) + self.memory.pdf_depth(p)).0,
                    self.pdf_output.ten_pow[6],
                    img_h,
                );
            self.pdf_print_real(t3, 6)?;
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_output.pdf_os_get_os_buf(1)?;
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
            } else if !self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush()?;
            }
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = 32;
            self.pdf_output.pdf_ptr += 1;
            let t6 = self.pdf_page.pdf_x(self.dvi.cur_h)
                - Scaled({
                    let t4 = self.memory.pdf_width(p).0;
                    let t5 = self.epdf_orig_x(image);
                    self.ext_xn_over_d(t4, t5, img_w)
                });
            self.pdf_print_bp(t6)?;
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_output.pdf_os_get_os_buf(1)?;
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
            } else if !self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush()?;
            }
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = 32;
            self.pdf_output.pdf_ptr += 1;
            let t9 = self.pdf_page.pdf_origin_v - self.dvi.cur_v
                - Scaled({
                    let t7 = (self.memory.pdf_height(p) + self.memory.pdf_depth(p)).0;
                    let t8 = self.epdf_orig_y(image);
                    self.ext_xn_over_d(t7, t8, img_h)
                });
            self.pdf_print_bp(t9)?;
        };
        self.pdf_print(StrNumber(1023))?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush()?;
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_print(StrNumber(1139))?;
        self.pdf_print_int(self.pdf_objects.obj_info(self.memory.pdf_ximage_objnum(p)))?;
        if self.pdf_fonts.pdf_resname_prefix != 0 {
            self.pdf_print(self.pdf_fonts.pdf_resname_prefix)?;
        }
        self.pdf_print(StrNumber(1922))?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush()?;
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_print(StrNumber(81))?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush()?;
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
        Ok(())
    }

    /// Do snapping compensation in vertical direction; search for the next snap node and do the compensation if found.
    ///
    /// §1644
    pub fn do_snapy_comp(&mut self, mut p: Pointer, mut b: Pointer) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut tmp_v: Scaled = Scaled(0);
        let mut g: Scaled = Scaled(0);
        let mut g2: Scaled = Scaled(0);
        if !(!self.memory.is_char_node(p) && self.memory.type_(p) == WHATSIT_NODE
            && self.memory.subtype(p) == 38)
        {
            return Err(Exit::PdfError(StrNumber(1923), StrNumber(1934)));
        }
        q = p;
        while q != 0 {
            if !self.memory.is_char_node(q) && self.memory.type_(q) == WHATSIT_NODE
                && self.memory.subtype(q) == 37
            {
                tmp_v = Scaled(self.dvi.get_vpos(p, q, b, &mut self.memory)?.0);
                g = self.extensions.gap_amount(q, tmp_v, &mut self.memory)?;
                g2 = self
                    .arith
                    .round_xn_over_d(g, self.memory.snapy_comp_ratio(p), 1000);
                self.dvi.cur_v += g2;
                self.memory.set_final_skip(q, (g - g2).0);
                if self.memory.final_skip(q) == 0 {
                    self.memory.set_final_skip(q, 1);
                }
                return Ok(());
            }
            q = self.memory.link(q);
        }
        Ok(())
    }

    /// Here is a subroutine that creates a whatsit node having a given [`subtype`]
    /// and a given number of words. It initializes only the first word of the whatsit,
    /// and appends it to the current list.
    ///
    /// §1536
    ///
    /// [`subtype`]: crate::memory::Memory::subtype
    pub fn new_whatsit(&mut self, mut s: i32, mut w: i32) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        p = self.get_node(w)?;
        self.memory.set_type(p, WHATSIT_NODE);
        self.memory.set_subtype(p, s);
        self.memory.set_link(self.modes.tail(), p);
        self.modes.set_tail(p);
        Ok(())
    }

    /// The next subroutine uses [`cur_chr`] to decide what sort of whatsit is
    /// involved, and also inserts a [`write_stream`] number.
    ///
    /// §1537
    ///
    /// [`cur_chr`]: field@crate::input::Input::cur_chr
    /// [`write_stream`]: crate::memory::Memory::write_stream
    pub fn new_write_whatsit(&mut self, mut w: i32) -> Result<(), Exit> {
        self.new_whatsit(self.input.cur_chr, w)?;
        if w != WRITE_NODE_SIZE {
            self.scan_four_bit_int()?;
        } else {
            self.scan_int()?;
            if self.scanner.cur_val < 0 {
                self.scanner.cur_val = 17;
            } else if self.scanner.cur_val > 15 {
                self.scanner.cur_val = 16;
            }
        };
        self.memory.set_write_stream(self.modes.tail(), self.scanner.cur_val);
        Ok(())
    }

    /// We have to check whether `\pdfoutput` is set for using pdfTeX
    /// extensions.
    ///
    /// §1544
    pub fn check_pdfoutput(
        &mut self,
        mut s: StrNumber,
        mut is_error: bool,
    ) -> Result<(), Exit> {
        if self.equivalents.pdf_output() <= 0 {
            if is_error {
                return Err(Exit::PdfError(s, StrNumber(1754)));
            } else {
                self.pdf_warning(s, StrNumber(1755), true, true);
            };
        }
        Ok(())
    }

    /// §1544
    pub fn scan_pdf_ext_toks(&mut self) -> Result<(), Exit> {
        if self.scan_toks(false, true)?.0 != 0 {}
        Ok(())
    }

    /// §1544
    pub fn scan_pdf_ext_late_toks(&mut self) -> Result<(), Exit> {
        if self.scan_toks(false, false)?.0 != 0 {}
        Ok(())
    }

    /// To implement `\pdfstrcmp`.
    ///
    /// §1544
    pub fn compare_strings(&mut self) -> Result<(), Exit> {
        let mut s1: StrNumber = StrNumber(0);
        let mut s2: StrNumber = StrNumber(0);
        let mut i1: PoolPointer = PoolPointer(0);
        let mut i2: PoolPointer = PoolPointer(0);
        let mut j1: PoolPointer = PoolPointer(0);
        let mut j2: PoolPointer = PoolPointer(0);
        let mut save_cur_cs: Pointer = Pointer(0);
        'l30: {
            save_cur_cs = self.input.cur_cs;
            if self.scan_toks(false, true)?.0 != 0 {}
            s1 = self.tokens_to_string(self.input.def_ref)?;
            self.memory.delete_token_ref(self.input.def_ref);
            self.input.cur_cs = save_cur_cs;
            if self.scan_toks(false, true)?.0 != 0 {}
            s2 = self.tokens_to_string(self.input.def_ref)?;
            self.memory.delete_token_ref(self.input.def_ref);
            i1 = self.strings.str_start[s1.index()];
            j1 = self.strings.str_start[(s1 + 1).index()];
            i2 = self.strings.str_start[s2.index()];
            j2 = self.strings.str_start[(s2 + 1).index()];
            while i1 < j1 && i2 < j2 {
                if (self.strings.str_pool[i1.index()] as i32)
                    < self.strings.str_pool[i2.index()] as i32
                {
                    self.scanner.cur_val = -1;
                    break 'l30;
                }
                if self.strings.str_pool[i1.index()] as i32
                    > self.strings.str_pool[i2.index()] as i32
                {
                    self.scanner.cur_val = 1;
                    break 'l30;
                }
                i1 += 1;
                i2 += 1;
            }
            if i1 == j1 && i2 == j2 {
                self.scanner.cur_val = 0;
            } else if i1 < j1 {
                self.scanner.cur_val = 1;
            } else {
                self.scanner.cur_val = -1;
            };
        };
        self.strings.flush_str(s2);
        self.strings.flush_str(s1);
        self.scanner.cur_val_level = INT_VAL;
        Ok(())
    }

    /// §1559
    pub fn scale_image(&mut self, mut n: i32) -> Result<(), Exit> {
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut xr: i32 = 0;
        let mut yr: i32 = 0;
        let mut w: Scaled = Scaled(0);
        let mut h: Scaled = Scaled(0);
        let mut default_res: i32 = 0;
        let mut image: i32 = 0;
        image = self.pdf_objects.obj_ximage_data(n, &self.pdf_memory);
        if self.image_rotate(image) == 90 || self.image_rotate(image) == 270 {
            y = self.image_width(image);
            x = self.image_height(image);
            yr = self.image_x_res(image);
            xr = self.image_y_res(image);
        } else {
            x = self.image_width(image);
            y = self.image_height(image);
            xr = self.image_x_res(image);
            yr = self.image_y_res(image);
        };
        if xr > 65535 || yr > 65535 {
            xr = 0;
            yr = 0;
            self.pdf_warning(StrNumber(1753), StrNumber(1784), true, true);
        }
        if x <= 0 || y <= 0 || xr < 0 || yr < 0 {
            return Err(Exit::PdfError(StrNumber(1753), StrNumber(1785)));
        }
        if !(xr == 0 && yr == 0) {
            if x as f64 / self.pdf_output.one_inch as f64 >= xr as f64
                || y as f64 / self.pdf_output.one_inch as f64 >= yr as f64
            {
                xr = 0;
                yr = 0;
                self.pdf_warning(StrNumber(1753), StrNumber(1786), true, true);
            }
        }
        if self.is_pdf_image(image) {
            w = Scaled(x);
            h = Scaled(y);
        } else {
            default_res = fix_int(self.equivalents.pdf_image_resolution(), 0, 65535);
            if default_res > 0 && (xr == 0 || yr == 0) {
                xr = default_res;
                yr = default_res;
            }
            if self.pdf_objects.obj_ximage_width(n, &self.pdf_memory) == -1073741824
                && self.pdf_objects.obj_ximage_height(n, &self.pdf_memory) == -1073741824
            {
                if xr > 0 && yr > 0 {
                    w = Scaled(
                        self
                            .ext_xn_over_d(
                                self.pdf_output.one_hundred_inch.0,
                                x,
                                100 * xr,
                            ),
                    );
                    h = Scaled(
                        self
                            .ext_xn_over_d(
                                self.pdf_output.one_hundred_inch.0,
                                y,
                                100 * yr,
                            ),
                    );
                } else {
                    w = Scaled(
                        self.ext_xn_over_d(self.pdf_output.one_hundred_inch.0, x, 7200),
                    );
                    h = Scaled(
                        self.ext_xn_over_d(self.pdf_output.one_hundred_inch.0, y, 7200),
                    );
                };
            }
        };
        if self.pdf_objects.obj_ximage_width(n, &self.pdf_memory) == -1073741824
            && self.pdf_objects.obj_ximage_height(n, &self.pdf_memory) == -1073741824
            && self.pdf_objects.obj_ximage_depth(n, &self.pdf_memory) == -1073741824
        {
            self.pdf_objects.set_obj_ximage_width(n, w, &mut self.pdf_memory);
            self.pdf_objects.set_obj_ximage_height(n, h, &mut self.pdf_memory);
            self.pdf_objects.set_obj_ximage_depth(n, Scaled(0), &mut self.pdf_memory);
        } else if self.pdf_objects.obj_ximage_width(n, &self.pdf_memory) == -1073741824 {
            if self.pdf_objects.obj_ximage_height(n, &self.pdf_memory) == -1073741824 {
                let t0 = Scaled(self.ext_xn_over_d(h.0, x, y));
                self.pdf_objects.set_obj_ximage_width(n, t0, &mut self.pdf_memory);
                self.pdf_objects
                    .set_obj_ximage_height(
                        n,
                        h - self.pdf_objects.obj_ximage_depth(n, &self.pdf_memory),
                        &mut self.pdf_memory,
                    );
            } else if self.pdf_objects.obj_ximage_depth(n, &self.pdf_memory)
                == -1073741824
            {
                let t1 = Scaled(
                    self
                        .ext_xn_over_d(
                            self.pdf_objects.obj_ximage_height(n, &self.pdf_memory).0,
                            x,
                            y,
                        ),
                );
                self.pdf_objects.set_obj_ximage_width(n, t1, &mut self.pdf_memory);
                self.pdf_objects
                    .set_obj_ximage_depth(n, Scaled(0), &mut self.pdf_memory);
            } else {
                let t2 = Scaled(
                    self
                        .ext_xn_over_d(
                            (self.pdf_objects.obj_ximage_height(n, &self.pdf_memory)
                                + self.pdf_objects.obj_ximage_depth(n, &self.pdf_memory))
                                .0,
                            x,
                            y,
                        ),
                );
                self.pdf_objects.set_obj_ximage_width(n, t2, &mut self.pdf_memory);
            };
        } else if self.pdf_objects.obj_ximage_height(n, &self.pdf_memory) == -1073741824
            && self.pdf_objects.obj_ximage_depth(n, &self.pdf_memory) == -1073741824
        {
            let t3 = Scaled(
                self
                    .ext_xn_over_d(
                        self.pdf_objects.obj_ximage_width(n, &self.pdf_memory).0,
                        y,
                        x,
                    ),
            );
            self.pdf_objects.set_obj_ximage_height(n, t3, &mut self.pdf_memory);
            self.pdf_objects.set_obj_ximage_depth(n, Scaled(0), &mut self.pdf_memory);
        } else if self.pdf_objects.obj_ximage_height(n, &self.pdf_memory) == -1073741824
        {
            let t4 = Scaled(
                self
                    .ext_xn_over_d(
                        self.pdf_objects.obj_ximage_width(n, &self.pdf_memory).0,
                        y,
                        x,
                    ),
            ) - self.pdf_objects.obj_ximage_depth(n, &self.pdf_memory);
            self.pdf_objects.set_obj_ximage_height(n, t4, &mut self.pdf_memory);
        } else if self.pdf_objects.obj_ximage_depth(n, &self.pdf_memory) == -1073741824 {
            self.pdf_objects.set_obj_ximage_depth(n, Scaled(0), &mut self.pdf_memory);
        }
        Ok(())
    }

    /// Scans PDF pagebox specification.
    ///
    /// §1559
    pub fn scan_pdf_box_spec(&mut self) -> Result<i32, Exit> {
        let mut ret: i32 = 0;
        ret = 0;
        if self.scan_keyword(StrNumber(1787))? {
            ret = self.pdf_objects.pdf_box_spec_media;
        } else if self.scan_keyword(StrNumber(1788))? {
            ret = self.pdf_objects.pdf_box_spec_crop;
        } else if self.scan_keyword(StrNumber(1789))? {
            ret = self.pdf_objects.pdf_box_spec_bleed;
        } else if self.scan_keyword(StrNumber(1790))? {
            ret = self.pdf_objects.pdf_box_spec_trim;
        } else if self.scan_keyword(StrNumber(1791))? {
            ret = self.pdf_objects.pdf_box_spec_art;
        }
        Ok(ret)
    }

    /// Scans rule spec to [`alt_rule`].
    ///
    /// §1559
    ///
    /// [`alt_rule`]: field@crate::extensions::Extensions::alt_rule
    pub fn scan_alt_rule(&mut self) -> Result<(), Exit> {
        if self.extensions.alt_rule == 0 {
            self.extensions.alt_rule = self.new_rule()?;
        }
        self.memory.set_width(self.extensions.alt_rule, Scaled(-1073741824));
        self.memory.set_height(self.extensions.alt_rule, Scaled(-1073741824));
        self.memory.set_depth(self.extensions.alt_rule, Scaled(-1073741824));
        'l21_loop: loop {
            if self.scan_keyword(StrNumber(825))? {
                self.scan_dimen(false, false, false)?;
                self.memory
                    .set_width(self.extensions.alt_rule, Scaled(self.scanner.cur_val));
                continue 'l21_loop;
            }
            if self.scan_keyword(StrNumber(826))? {
                self.scan_dimen(false, false, false)?;
                self.memory
                    .set_height(self.extensions.alt_rule, Scaled(self.scanner.cur_val));
                continue 'l21_loop;
            }
            if self.scan_keyword(StrNumber(827))? {
                self.scan_dimen(false, false, false)?;
                self.memory
                    .set_depth(self.extensions.alt_rule, Scaled(self.scanner.cur_val));
                continue 'l21_loop;
            }
            break 'l21_loop;
        };
        Ok(())
    }

    /// §1559
    pub fn scan_image(&mut self) -> Result<(), Exit> {
        let mut k: i32 = 0;
        let mut named: StrNumber = StrNumber(0);
        let mut s: StrNumber = StrNumber(0);
        let mut page: i32 = 0;
        let mut pagebox: i32 = 0;
        let mut colorspace: i32 = 0;
        self.extensions.pdf_ximage_count += 1;
        self.pdf_create_obj(9, self.extensions.pdf_ximage_count)?;
        k = self.pdf_objects.obj_ptr;
        let t0 = self.pdf_memory.pdf_get_mem(5)?;
        self.pdf_objects.set_obj_aux(k, t0);
        self.scan_alt_rule()?;
        self.pdf_objects
            .set_obj_ximage_width(
                k,
                self.memory.width(self.extensions.alt_rule),
                &mut self.pdf_memory,
            );
        self.pdf_objects
            .set_obj_ximage_height(
                k,
                self.memory.height(self.extensions.alt_rule),
                &mut self.pdf_memory,
            );
        self.pdf_objects
            .set_obj_ximage_depth(
                k,
                self.memory.depth(self.extensions.alt_rule),
                &mut self.pdf_memory,
            );
        if self.scan_keyword(StrNumber(1777))? {
            self.scan_pdf_ext_toks()?;
            self.pdf_objects
                .set_obj_ximage_attr(k, self.input.def_ref, &mut self.pdf_memory);
        } else {
            self.pdf_objects.set_obj_ximage_attr(k, Pointer(0), &mut self.pdf_memory);
        };
        named = StrNumber(0);
        if self.scan_keyword(StrNumber(1792))? {
            self.scan_pdf_ext_toks()?;
            named = self.tokens_to_string(self.input.def_ref)?;
            self.memory.delete_token_ref(self.input.def_ref);
        } else if self.scan_keyword(StrNumber(878))? {
            self.scan_int()?;
            page = self.scanner.cur_val;
        } else {
            page = 1;
        };
        if self.scan_keyword(StrNumber(1793))? {
            self.scan_int()?;
            colorspace = self.scanner.cur_val;
        } else {
            colorspace = 0;
        };
        pagebox = self.scan_pdf_box_spec()?;
        if pagebox == 0 {
            pagebox = self.equivalents.pdf_pagebox();
        }
        self.scan_pdf_ext_toks()?;
        s = self.tokens_to_string(self.input.def_ref)?;
        self.memory.delete_token_ref(self.input.def_ref);
        if self.equivalents.pdf_option_always_use_pdfpagebox() != 0 {
            self.pdf_warning(StrNumber(1794), StrNumber(1795), true, true);
            self.equivalents
                .set_pdf_force_pagebox(
                    self.equivalents.pdf_option_always_use_pdfpagebox(),
                );
            self.equivalents.set_pdf_option_always_use_pdfpagebox(0);
            self.extensions.warn_pdfpagebox = false;
        }
        if self.equivalents.pdf_option_pdf_inclusion_errorlevel() != 0 {
            self.pdf_warning(StrNumber(1794), StrNumber(1796), true, true);
            self.equivalents
                .set_pdf_inclusion_errorlevel(
                    self.equivalents.pdf_option_pdf_inclusion_errorlevel(),
                );
            self.equivalents.set_pdf_option_pdf_inclusion_errorlevel(0);
        }
        if self.equivalents.pdf_force_pagebox() > 0 {
            if self.extensions.warn_pdfpagebox {
                self.pdf_warning(StrNumber(1794), StrNumber(1797), true, true);
                self.extensions.warn_pdfpagebox = false;
            }
            pagebox = self.equivalents.pdf_force_pagebox();
        }
        if pagebox == 0 {
            pagebox = self.pdf_objects.pdf_box_spec_crop;
        }
        let t1 = self
            .read_image(
                s.0,
                page,
                named.0,
                colorspace,
                pagebox,
                self.equivalents.pdf_major_version(),
                self.equivalents.pdf_minor_version(),
                self.equivalents.pdf_inclusion_errorlevel(),
            );
        self.pdf_objects.set_obj_ximage_data(k, t1, &mut self.pdf_memory);
        if named != 0 {
            self.strings.flush_str(named);
        }
        self.strings.flush_str(s);
        self.scale_image(k)?;
        self.extensions.pdf_last_ximage = k;
        self.extensions.pdf_last_ximage_pages = self
            .image_pages(self.pdf_objects.obj_ximage_data(k, &self.pdf_memory));
        self.extensions.pdf_last_ximage_colordepth = self
            .image_colordepth(self.pdf_objects.obj_ximage_data(k, &self.pdf_memory));
        Ok(())
    }

    /// Read an action specification.
    ///
    /// §1563
    pub fn scan_action(&mut self) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: i32 = 0;
        p = self.get_node(4)?.0;
        ret = Pointer(p);
        self.memory.set_pdf_action_file(Pointer(p), Pointer(0));
        self.memory.set_pdf_action_refcount(Pointer(p), Pointer(0));
        if self.scan_keyword(StrNumber(1800))? {
            self.memory.set_type(Pointer(p), Type(3));
        } else if self.scan_keyword(StrNumber(1801))? {
            self.memory.set_type(Pointer(p), Type(1));
        } else if self.scan_keyword(StrNumber(1802))? {
            self.memory.set_type(Pointer(p), Type(2));
        } else {
            return Err(Exit::PdfError(StrNumber(1753), StrNumber(1803)));
        };
        if self.memory.type_(Pointer(p)) == 3 {
            self.scan_pdf_ext_toks()?;
            self.memory.set_pdf_action_user_tokens(Pointer(p), self.input.def_ref);
            return Ok(ret);
        }
        self.memory.set_subtype(Pointer(p), 0);
        if self.scan_keyword(StrNumber(867))? {
            self.scan_pdf_ext_toks()?;
            self.memory.set_pdf_action_file(Pointer(p), self.input.def_ref);
        }
        if self.scan_keyword(StrNumber(1804))? {
            if self.memory.type_(Pointer(p)) != 1 {
                return Err(Exit::PdfError(StrNumber(1753), StrNumber(1805)));
            }
            if self.memory.pdf_action_file(Pointer(p)) != 0 {
                self.scan_pdf_ext_toks()?;
                self.memory.set_subtype(Pointer(p), self.memory.subtype(Pointer(p)) + 2);
                self.memory.set_pdf_action_struct_id(Pointer(p), self.input.def_ref);
            } else if self.scan_keyword(StrNumber(1806))? {
                self.scan_pdf_ext_toks()?;
                self.memory.set_subtype(Pointer(p), self.memory.subtype(Pointer(p)) + 2);
                self.memory.set_pdf_action_struct_id(Pointer(p), self.input.def_ref);
            } else if self.scan_keyword(StrNumber(1184))? {
                self.scan_int()?;
                if self.scanner.cur_val <= 0 {
                    return Err(Exit::PdfError(StrNumber(1753), StrNumber(1807)));
                }
                self.memory
                    .set_pdf_action_struct_id(Pointer(p), Pointer(self.scanner.cur_val));
            } else {
                return Err(Exit::PdfError(StrNumber(1753), StrNumber(1808)));
            };
        } else {
            self.memory.set_pdf_action_struct_id(Pointer(p), Pointer(0));
        };
        if self.scan_keyword(StrNumber(878))? {
            if self.memory.type_(Pointer(p)) != 1 {
                return Err(Exit::PdfError(StrNumber(1753), StrNumber(1809)));
            }
            self.memory.set_type(Pointer(p), Type(0));
            self.scan_int()?;
            if self.scanner.cur_val <= 0 {
                return Err(Exit::PdfError(StrNumber(1753), StrNumber(1810)));
            }
            self.memory.set_link(Pointer(p), Pointer(self.scanner.cur_val));
            self.scan_pdf_ext_toks()?;
            self.memory.set_pdf_action_page_tokens(Pointer(p), self.input.def_ref);
        } else if self.scan_keyword(StrNumber(1806))? {
            self.scan_pdf_ext_toks()?;
            self.memory.set_subtype(Pointer(p), self.memory.subtype(Pointer(p)) + 1);
            self.memory.set_link(Pointer(p), self.input.def_ref);
        } else if self.scan_keyword(StrNumber(1184))? {
            if self.memory.type_(Pointer(p)) == 1
                && self.memory.pdf_action_file(Pointer(p)) != 0
            {
                return Err(Exit::PdfError(StrNumber(1753), StrNumber(1811)));
            }
            self.scan_int()?;
            if self.scanner.cur_val <= 0 {
                return Err(Exit::PdfError(StrNumber(1753), StrNumber(1807)));
            }
            self.memory.set_link(Pointer(p), Pointer(self.scanner.cur_val));
        } else {
            return Err(Exit::PdfError(StrNumber(1753), StrNumber(1808)));
        };
        if self.scan_keyword(StrNumber(1812))? {
            self.memory.set_pdf_action_new_window(p, Pointer(1));
            self.get_x_token()?;
            if self.input.cur_cmd != SPACER {
                self.back_input()?;
            }
        } else if self.scan_keyword(StrNumber(1813))? {
            self.memory.set_pdf_action_new_window(p, Pointer(2));
            self.get_x_token()?;
            if self.input.cur_cmd != SPACER {
                self.back_input()?;
            }
        } else {
            self.memory.set_pdf_action_new_window(p, Pointer(0));
        };
        if self.memory.pdf_action_new_window(p) > 0
            && (self.memory.type_(Pointer(p)) != 1 && self.memory.type_(Pointer(p)) != 0
                || self.memory.pdf_action_file(Pointer(p)) == 0)
        {
            return Err(Exit::PdfError(StrNumber(1753), StrNumber(1814)));
        }
        Ok(ret)
    }

    /// Create a new whatsit node for annotation.
    ///
    /// §1563
    pub fn new_annot_whatsit(&mut self, mut w: i32, mut s: i32) -> Result<(), Exit> {
        self.new_whatsit(w, s)?;
        self.scan_alt_rule()?;
        self.memory
            .set_pdf_width(
                self.modes.tail(),
                self.memory.width(self.extensions.alt_rule),
            );
        self.memory
            .set_pdf_height(
                self.modes.tail(),
                self.memory.height(self.extensions.alt_rule),
            );
        self.memory
            .set_pdf_depth(
                self.modes.tail(),
                self.memory.depth(self.extensions.alt_rule),
            );
        if w == 16 {
            if self.scan_keyword(StrNumber(1777))? {
                self.scan_pdf_ext_toks()?;
                self.memory.set_pdf_link_attr(self.modes.tail(), self.input.def_ref.0);
            } else {
                self.memory.set_pdf_link_attr(self.modes.tail(), 0);
            };
        }
        if w == 20 || w == 21 {
            if self.scan_keyword(StrNumber(1777))? {
                self.scan_pdf_ext_toks()?;
                self.memory.set_pdf_thread_attr(self.modes.tail(), self.input.def_ref.0);
            } else {
                self.memory.set_pdf_thread_attr(self.modes.tail(), 0);
            };
        }
        Ok(())
    }

    /// §1573
    pub fn scan_thread_id(&mut self) -> Result<(), Exit> {
        if self.scan_keyword(StrNumber(1184))? {
            self.scan_int()?;
            if self.scanner.cur_val <= 0 {
                return Err(Exit::PdfError(StrNumber(1753), StrNumber(1807)));
            }
            if self.scanner.cur_val > 268435455 {
                return Err(Exit::PdfError(StrNumber(1753), StrNumber(1021)));
            }
            self.memory.set_pdf_thread_id(self.modes.tail(), self.scanner.cur_val);
            self.memory.set_pdf_thread_named_id(self.modes.tail(), 0);
        } else if self.scan_keyword(StrNumber(1806))? {
            self.scan_pdf_ext_toks()?;
            self.memory.set_pdf_thread_id(self.modes.tail(), self.input.def_ref.0);
            self.memory.set_pdf_thread_named_id(self.modes.tail(), 1);
        } else {
            return Err(Exit::PdfError(StrNumber(1753), StrNumber(1808)));
        };
        Ok(())
    }

    /// §1580
    pub fn new_snap_node(&mut self, mut s: i32) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        self.scan_glue(GLUE_VAL)?;
        if self.memory.width(Pointer(self.scanner.cur_val)) < 0 {
            return Err(Exit::PdfError(StrNumber(1753), StrNumber(1842)));
        }
        p = self.get_node(3)?;
        self.memory.set_type(p, WHATSIT_NODE);
        self.memory.set_subtype(p, s);
        self.memory.set_link(p, Pointer(0));
        self.memory.set_snap_glue_ptr(p, Pointer(self.scanner.cur_val));
        self.memory.set_final_skip(p, 0);
        ret = p;
        Ok(ret)
    }

    /// The following subroutines are about PDF-specific font issues.
    ///
    /// §1594
    pub fn pdf_include_chars(&mut self) -> Result<(), Exit> {
        let mut s: StrNumber = StrNumber(0);
        let mut k: PoolPointer = PoolPointer(0);
        let mut f: InternalFontNumber = InternalFontNumber(0);
        self.scan_font_ident()?;
        f = InternalFontNumber(self.scanner.cur_val);
        if f == FONT_BASE {
            return Err(Exit::PdfError(StrNumber(586), StrNumber(862)));
        }
        self.pdf_check_vf_cur_val()?;
        if !self.fonts.font_used[f.index()] {
            self.pdf_init_font(f)?;
        }
        self.scan_pdf_ext_toks()?;
        s = self.tokens_to_string(self.input.def_ref)?;
        self.memory.delete_token_ref(self.input.def_ref);
        k = self.strings.str_start[s.index()];
        while k < self.strings.str_start[(s + 1).index()] {
            self.pdf_fonts
                .pdf_mark_char(
                    f,
                    self.strings.str_pool[k.index()] as i32,
                    &mut self.random,
                );
            k += 1;
        }
        self.strings.flush_str(s);
        Ok(())
    }

    /// §1594
    pub fn glyph_to_unicode(&mut self) -> Result<(), Exit> {
        let mut s1: StrNumber = StrNumber(0);
        let mut s2: StrNumber = StrNumber(0);
        self.scan_pdf_ext_toks()?;
        s1 = self.tokens_to_string(self.input.def_ref)?;
        self.memory.delete_token_ref(self.input.def_ref);
        self.scan_pdf_ext_toks()?;
        s2 = self.tokens_to_string(self.input.def_ref)?;
        self.memory.delete_token_ref(self.input.def_ref);
        self.def_tounicode(s1.0, s2.0);
        self.strings.flush_str(s2);
        self.strings.flush_str(s1);
        Ok(())
    }

    /// The following function are needed for outputting article thread.
    ///
    /// §1607
    pub fn thread_title(&mut self, mut thread: i32) -> Result<(), Exit> {
        self.pdf_print(StrNumber(1862))?;
        if self.pdf_objects.obj_info(thread) < 0 {
            self.pdf_print(StrNumber(-self.pdf_objects.obj_info(thread)))?;
        } else {
            self.pdf_print_int(self.pdf_objects.obj_info(thread))?;
        };
        self.pdf_print(StrNumber(41))?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush()?;
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
        Ok(())
    }

    /// §1607
    pub fn pdf_fix_thread(&mut self, mut thread: i32) -> Result<(), Exit> {
        let mut a: Pointer = Pointer(0);
        self.pdf_warning(StrNumber(1802), StrNumber(1863), true, false);
        if self.pdf_objects.obj_info(thread) < 0 {
            self.printer.print(1183, &mut self.equivalents, &mut self.strings);
            self.printer
                .print(
                    -self.pdf_objects.obj_info(thread),
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print(125, &mut self.equivalents, &mut self.strings);
        } else {
            self.printer.print(1184, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.pdf_objects.obj_info(thread),
                    &mut self.equivalents,
                    &mut self.strings,
                );
        };
        self.printer.print(1185, &mut self.equivalents, &mut self.strings);
        self.printer.print_ln();
        self.printer.print_ln();
        self.pdf_new_dict(0, 0, 0)?;
        a = Pointer(self.pdf_objects.obj_ptr);
        self.pdf_indirect_ln(StrNumber(84), thread)?;
        self.pdf_indirect_ln(StrNumber(86), a.0)?;
        self.pdf_indirect_ln(StrNumber(78), a.0)?;
        self.pdf_indirect_ln(StrNumber(80), self.pdf_objects.head_tab[0])?;
        self.pdf_print(StrNumber(1864))?;
        self.pdf_print_bp(self.equivalents.pdf_page_width())?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush()?;
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 32;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_print_bp(self.equivalents.pdf_page_height())?;
        self.pdf_print(StrNumber(93))?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush()?;
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_end_dict()?;
        self.pdf_begin_dict(thread, 1)?;
        self.pdf_print(StrNumber(1865))?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush()?;
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
        self.thread_title(thread)?;
        self.pdf_print(StrNumber(1011))?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush()?;
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_indirect_ln(StrNumber(70), a.0)?;
        self.pdf_end_dict()?;
        Ok(())
    }

    /// §1607
    pub fn out_thread(&mut self, mut thread: i32) -> Result<(), Exit> {
        let mut a: Pointer = Pointer(0);
        let mut b: Pointer = Pointer(0);
        let mut last_attr: i32 = 0;
        if self.pdf_objects.obj_aux(thread) == 0 {
            self.pdf_fix_thread(thread)?;
            return Ok(());
        }
        self.pdf_begin_dict(thread, 1)?;
        a = Pointer(self.pdf_objects.obj_aux(thread));
        b = a;
        last_attr = 0;
        loop {
            if self.pdf_objects.obj_bead_attr(a.0, &self.pdf_memory) != 0 {
                last_attr = self.pdf_objects.obj_bead_attr(a.0, &self.pdf_memory);
            }
            a = Pointer(self.pdf_objects.obj_bead_next(a.0, &self.pdf_memory));
            if a == b {
                break;
            }
        };
        if last_attr != 0 {
            self.pdf_print(StrNumber(last_attr))?;
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_output.pdf_os_get_os_buf(1)?;
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
            } else if !self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush()?;
            }
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = 10;
            self.pdf_output.pdf_ptr += 1;
        } else {
            self.pdf_print(StrNumber(1865))?;
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_output.pdf_os_get_os_buf(1)?;
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
            } else if !self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush()?;
            }
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = 10;
            self.pdf_output.pdf_ptr += 1;
            self.thread_title(thread)?;
            self.pdf_print(StrNumber(1011))?;
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_output.pdf_os_get_os_buf(1)?;
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
            } else if !self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush()?;
            }
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = 10;
            self.pdf_output.pdf_ptr += 1;
        };
        self.pdf_indirect_ln(StrNumber(70), a.0)?;
        self.pdf_end_dict()?;
        loop {
            self.pdf_begin_dict(a.0, 1)?;
            if a == b {
                self.pdf_indirect_ln(StrNumber(84), thread)?;
            }
            self.pdf_indirect_ln(
                StrNumber(86),
                self.pdf_objects.obj_bead_prev(a.0, &self.pdf_memory),
            )?;
            self.pdf_indirect_ln(
                StrNumber(78),
                self.pdf_objects.obj_bead_next(a.0, &self.pdf_memory),
            )?;
            self.pdf_indirect_ln(
                StrNumber(80),
                self.pdf_objects.obj_bead_page(a.0, &self.pdf_memory),
            )?;
            self.pdf_indirect_ln(
                StrNumber(82),
                self.pdf_objects.obj_bead_rect(a.0, &self.pdf_memory),
            )?;
            self.pdf_end_dict()?;
            a = Pointer(self.pdf_objects.obj_bead_next(a.0, &self.pdf_memory));
            if a == b {
                break;
            }
        };
        Ok(())
    }

    /// §1535
    pub fn do_extension(&mut self) -> Result<(), Exit> {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        match self.input.cur_chr {
            OPEN_NODE => {
                self.new_write_whatsit(OPEN_NODE_SIZE)?;
                self.scan_optional_equals()?;
                self.scan_file_name()?;
                self.memory.set_open_name(self.modes.tail(), self.files.cur_name.0);
                self.memory.set_open_area(self.modes.tail(), self.files.cur_area.0);
                self.memory.set_open_ext(self.modes.tail(), self.files.cur_ext.0);
            }
            WRITE_NODE => {
                k = self.input.cur_cs.0;
                self.new_write_whatsit(WRITE_NODE_SIZE)?;
                self.input.cur_cs = Pointer(k);
                p = self.scan_toks(false, false)?;
                self.memory.set_write_tokens(self.modes.tail(), self.input.def_ref);
            }
            CLOSE_NODE => {
                self.new_write_whatsit(WRITE_NODE_SIZE)?;
                self.memory.set_write_tokens(self.modes.tail(), Pointer(0));
            }
            SPECIAL_NODE => {
                if self.scan_keyword(StrNumber(1465))? {
                    self.new_whatsit(4, WRITE_NODE_SIZE)?;
                    self.memory.set_write_stream(self.modes.tail(), 0);
                    p = self.scan_toks(false, false)?;
                    self.memory.set_write_tokens(self.modes.tail(), self.input.def_ref);
                } else {
                    self.new_whatsit(SPECIAL_NODE, WRITE_NODE_SIZE)?;
                    self.memory.set_write_stream(self.modes.tail(), 0);
                    p = self.scan_toks(false, true)?;
                    self.memory.set_write_tokens(self.modes.tail(), self.input.def_ref);
                };
            }
            IMMEDIATE_CODE => {
                self.get_x_token()?;
                if self.input.cur_cmd == EXTENSION {
                    if self.input.cur_chr <= CLOSE_NODE {
                        p = self.modes.tail();
                        self.do_extension()?;
                        self.out_what(self.modes.tail())?;
                        self.memory.flush_node_list(self.modes.tail())?;
                        self.modes.set_tail(p);
                        self.memory.set_link(p, Pointer(0));
                    } else {
                        match self.input.cur_chr {
                            9 => {
                                self.do_extension()?;
                                if self.pdf_objects.obj_aux(self.extensions.pdf_last_obj)
                                    == 0
                                {
                                    return Err(
                                        Exit::PdfError(StrNumber(1753), StrNumber(1901)),
                                    );
                                }
                                self.pdf_write_obj(self.extensions.pdf_last_obj)?;
                            }
                            11 => {
                                self.do_extension()?;
                                self.extensions.pdf_cur_form = self
                                    .extensions
                                    .pdf_last_xform;
                                self.pdf_ship_out(
                                    self
                                        .pdf_objects
                                        .obj_xform_box(
                                            self.extensions.pdf_last_xform,
                                            &self.pdf_memory,
                                        ),
                                    false,
                                )?;
                            }
                            13 => {
                                self.do_extension()?;
                                self.pdf_write_image(self.extensions.pdf_last_ximage)?;
                            }
                            _ => {
                                self.back_input()?;
                            }
                        };
                    };
                } else {
                    self.back_input()?;
                };
            }
            SET_LANGUAGE_CODE => {
                if (self.modes.mode()).abs() != HMODE {
                    self.report_illegal_case()?;
                } else {
                    self.new_whatsit(LANGUAGE_NODE, SMALL_NODE_SIZE)?;
                    self.scan_int()?;
                    if self.scanner.cur_val <= 0 {
                        self.modes.set_clang(0);
                    } else if self.scanner.cur_val > 255 {
                        self.modes.set_clang(0);
                    } else {
                        self.modes.set_clang(self.scanner.cur_val);
                    };
                    self.memory.set_what_lang(self.modes.tail(), self.modes.clang());
                    let t0 = norm_min(self.equivalents.left_hyphen_min());
                    self.memory.set_what_lhm(self.modes.tail(), t0);
                    let t1 = norm_min(self.equivalents.right_hyphen_min());
                    self.memory.set_what_rhm(self.modes.tail(), t1);
                };
            }
            15 => {
                self.check_pdfoutput(StrNumber(1815), true)?;
                if self.scan_keyword(StrNumber(1774))? {
                    self.extensions.pdf_last_annot = self.pdf_new_objnum()?;
                    self.get_x_token()?;
                    if self.input.cur_cmd != SPACER {
                        self.back_input()?;
                    }
                } else {
                    if self.scan_keyword(StrNumber(1775))? {
                        self.scan_int()?;
                        k = self.scanner.cur_val;
                        if k <= 0 || k > self.pdf_objects.obj_ptr
                            || self.pdf_objects.obj_aux(k) != 0
                        {
                            return Err(Exit::PdfError(StrNumber(1753), StrNumber(1816)));
                        }
                    } else {
                        k = self.pdf_new_objnum()?;
                    };
                    self.new_annot_whatsit(15, 7)?;
                    self.memory.set_pdf_annot_objnum(self.modes.tail(), k);
                    self.scan_pdf_ext_toks()?;
                    self.memory
                        .set_pdf_annot_data(self.modes.tail(), self.input.def_ref.0);
                    self.extensions.pdf_last_annot = k;
                };
            }
            25 => {
                self.check_pdfoutput(StrNumber(1846), false)?;
                self.scan_pdf_ext_toks()?;
                if self.equivalents.pdf_output() > 0 {
                    self.extensions.pdf_catalog_toks = self
                        .memory
                        .concat_tokens(
                            self.extensions.pdf_catalog_toks,
                            self.input.def_ref,
                        );
                }
                if self.scan_keyword(StrNumber(1847))? {
                    if self.extensions.pdf_catalog_openaction != 0 {
                        return Err(Exit::PdfError(StrNumber(1753), StrNumber(1848)));
                    } else {
                        p = self.scan_action()?;
                        self.pdf_new_obj(0, 0, 1)?;
                        if self.equivalents.pdf_output() > 0 {
                            self.extensions.pdf_catalog_openaction = self
                                .pdf_objects
                                .obj_ptr;
                        }
                        self.write_action(p)?;
                        self.pdf_end_obj()?;
                        if self.memory.pdf_action_refcount(p) == 0 {
                            if self.memory.type_(p) == 3 {
                                self.memory
                                    .delete_token_ref(self.memory.pdf_action_user_tokens(p));
                            } else {
                                if self.memory.pdf_action_file(p) != 0 {
                                    self.memory
                                        .delete_token_ref(self.memory.pdf_action_file(p));
                                }
                                if self.memory.type_(p) == 0 {
                                    self.memory
                                        .delete_token_ref(self.memory.pdf_action_page_tokens(p));
                                } else if ((self.memory.subtype(p) != 0) && (1 != 0)) as i32
                                    == 1
                                {
                                    self.memory.delete_token_ref(self.memory.link(p));
                                }
                                if ((self.memory.subtype(p) != 0) && (2 != 0)) as i32 == 2 {
                                    self.memory
                                        .delete_token_ref(self.memory.pdf_action_struct_id(p));
                                }
                            };
                            self.memory.free_node(p, 4);
                        } else {
                            self.memory
                                .set_pdf_action_refcount(
                                    p,
                                    self.memory.pdf_action_refcount(p) - 1,
                                );
                        };
                    };
                }
            }
            19 => {
                self.check_pdfoutput(StrNumber(1824), true)?;
                q = self.modes.tail();
                self.new_whatsit(19, 7)?;
                if self.scan_keyword(StrNumber(1804))? {
                    self.scan_int()?;
                    if self.scanner.cur_val <= 0 {
                        return Err(Exit::PdfError(StrNumber(1753), StrNumber(1825)));
                    }
                    self.memory
                        .set_pdf_dest_objnum(self.modes.tail().0, self.scanner.cur_val);
                    j = 6;
                } else {
                    self.memory.set_pdf_dest_objnum(self.modes.tail().0, 0);
                    j = 5;
                };
                if self.scan_keyword(StrNumber(1184))? {
                    self.scan_int()?;
                    if self.scanner.cur_val <= 0 {
                        return Err(Exit::PdfError(StrNumber(1753), StrNumber(1807)));
                    }
                    if self.scanner.cur_val > 268435455 {
                        return Err(Exit::PdfError(StrNumber(1753), StrNumber(1021)));
                    }
                    self.memory.set_pdf_dest_id(self.modes.tail(), self.scanner.cur_val);
                    self.memory.set_pdf_dest_named_id(self.modes.tail(), 0);
                } else if self.scan_keyword(StrNumber(1806))? {
                    self.scan_pdf_ext_toks()?;
                    self.memory.set_pdf_dest_id(self.modes.tail(), self.input.def_ref.0);
                    self.memory.set_pdf_dest_named_id(self.modes.tail(), 1);
                } else {
                    return Err(Exit::PdfError(StrNumber(1753), StrNumber(1808)));
                };
                if self.scan_keyword(StrNumber(1826))? {
                    self.memory.set_pdf_dest_type(self.modes.tail(), Type(0));
                    if self.scan_keyword(StrNumber(1827))? {
                        self.scan_int()?;
                        if self.scanner.cur_val > 268435455 {
                            return Err(Exit::PdfError(StrNumber(1753), StrNumber(1021)));
                        }
                        self.memory
                            .set_pdf_dest_xyz_zoom(
                                self.modes.tail().0,
                                self.scanner.cur_val,
                            );
                    } else {
                        self.memory.set_pdf_dest_xyz_zoom(self.modes.tail().0, 0);
                    };
                } else if self.scan_keyword(StrNumber(1828))? {
                    self.memory.set_pdf_dest_type(self.modes.tail(), Type(5));
                } else if self.scan_keyword(StrNumber(1829))? {
                    self.memory.set_pdf_dest_type(self.modes.tail(), Type(6));
                } else if self.scan_keyword(StrNumber(1830))? {
                    self.memory.set_pdf_dest_type(self.modes.tail(), Type(4));
                } else if self.scan_keyword(StrNumber(1831))? {
                    self.memory.set_pdf_dest_type(self.modes.tail(), Type(2));
                } else if self.scan_keyword(StrNumber(1832))? {
                    self.memory.set_pdf_dest_type(self.modes.tail(), Type(3));
                } else if self.scan_keyword(StrNumber(1833))? {
                    self.memory.set_pdf_dest_type(self.modes.tail(), Type(7));
                } else if self.scan_keyword(StrNumber(1834))? {
                    self.memory.set_pdf_dest_type(self.modes.tail(), Type(1));
                } else {
                    return Err(Exit::PdfError(StrNumber(1753), StrNumber(1835)));
                };
                self.get_x_token()?;
                if self.input.cur_cmd != SPACER {
                    self.back_input()?;
                }
                if self.memory.pdf_dest_type(self.modes.tail()) == 7 {
                    self.scan_alt_rule()?;
                    self.memory
                        .set_pdf_width(
                            self.modes.tail(),
                            self.memory.width(self.extensions.alt_rule),
                        );
                    self.memory
                        .set_pdf_height(
                            self.modes.tail(),
                            self.memory.height(self.extensions.alt_rule),
                        );
                    self.memory
                        .set_pdf_depth(
                            self.modes.tail(),
                            self.memory.depth(self.extensions.alt_rule),
                        );
                }
                if self.memory.pdf_dest_named_id(self.modes.tail()) != 0 {
                    i = self
                        .tokens_to_string(
                            Pointer(self.memory.pdf_dest_id(self.modes.tail())),
                        )?
                        .0;
                    k = self.find_obj(j, i, true);
                    self.strings.flush_str(StrNumber(i));
                } else {
                    k = self
                        .find_obj(j, self.memory.pdf_dest_id(self.modes.tail()), false);
                };
                if k != 0 && self.pdf_objects.obj_aux(k) != 0 {
                    self.warn_dest_dup(
                        self.memory.pdf_dest_id(self.modes.tail()),
                        self.memory.pdf_dest_named_id(self.modes.tail()),
                        StrNumber(1836),
                        StrNumber(1837),
                    );
                    self.memory.flush_node_list(self.modes.tail())?;
                    self.modes.set_tail(q);
                    self.memory.set_link(q, Pointer(0));
                }
            }
            17 => {
                self.check_pdfoutput(StrNumber(1819), true)?;
                if (self.modes.mode()).abs() == VMODE {
                    return Err(Exit::PdfError(StrNumber(1753), StrNumber(1820)));
                }
                self.new_whatsit(17, SMALL_NODE_SIZE)?;
            }
            22 => {
                self.check_pdfoutput(StrNumber(1840), true)?;
                self.new_whatsit(22, SMALL_NODE_SIZE)?;
            }
            27 => {
                self.check_pdfoutput(StrNumber(1191), true)?;
                self.scan_font_ident()?;
                k = self.scanner.cur_val;
                if k == FONT_BASE {
                    return Err(Exit::PdfError(StrNumber(586), StrNumber(862)));
                }
                self.scan_pdf_ext_toks()?;
                self.pdf_fonts.pdf_font_attr[k as usize] = self
                    .tokens_to_string(self.input.def_ref)?;
            }
            34 => {
                self.read_expand_font()?;
            }
            28 => {
                self.check_pdfoutput(StrNumber(1852), true)?;
                self.pdf_include_chars()?;
            }
            24 => {
                self.check_pdfoutput(StrNumber(1845), false)?;
                self.scan_pdf_ext_toks()?;
                if self.equivalents.pdf_output() > 0 {
                    self.extensions.pdf_info_toks = self
                        .memory
                        .concat_tokens(
                            self.extensions.pdf_info_toks,
                            self.input.def_ref,
                        );
                }
            }
            7 => {
                self.check_pdfoutput(StrNumber(1756), true)?;
                if self.scan_keyword(StrNumber(1465))? {
                    k = 8;
                } else {
                    k = 7;
                };
                self.new_whatsit(k, WRITE_NODE_SIZE)?;
                if self.scan_keyword(StrNumber(879))? {
                    self.memory.set_pdf_literal_mode(self.modes.tail(), 2);
                } else if self.scan_keyword(StrNumber(878))? {
                    self.memory.set_pdf_literal_mode(self.modes.tail(), 1);
                } else {
                    self.memory.set_pdf_literal_mode(self.modes.tail(), 0);
                };
                if k == 7 {
                    self.scan_pdf_ext_toks()?;
                } else {
                    self.scan_pdf_ext_late_toks()?;
                };
                self.memory
                    .set_pdf_literal_data(self.modes.tail(), self.input.def_ref.0);
            }
            40 => {
                self.check_pdfoutput(StrNumber(1757), true)?;
                self.scan_int()?;
                if self.scanner.cur_val >= self.colorstackused() {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1758, &mut self.equivalents, &mut self.strings);
                    self.printer
                        .print_int(
                            self.scanner.cur_val,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.errors.help_ptr = 3;
                    self.errors.help_line[2] = StrNumber(1759);
                    self.errors.help_line[1] = StrNumber(1760);
                    self.errors.help_line[0] = StrNumber(1761);
                    self.error()?;
                    self.scanner.cur_val = 0;
                }
                if self.scanner.cur_val < 0 {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1762, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = StrNumber(1760);
                    self.errors.help_line[0] = StrNumber(1761);
                    self.error()?;
                    self.scanner.cur_val = 0;
                }
                if self.scan_keyword(StrNumber(1763))? {
                    i = 0;
                    j = 3;
                } else if self.scan_keyword(StrNumber(1764))? {
                    i = 1;
                    j = 3;
                } else if self.scan_keyword(StrNumber(1765))? {
                    i = 2;
                    j = 2;
                } else if self.scan_keyword(StrNumber(1766))? {
                    i = 3;
                    j = 2;
                } else {
                    i = -1;
                };
                if i >= 0 {
                    self.new_whatsit(40, j)?;
                    self.memory
                        .set_pdf_colorstack_stack(
                            self.modes.tail(),
                            self.scanner.cur_val,
                        );
                    self.memory.set_pdf_colorstack_cmd(self.modes.tail(), i);
                    if i <= 1 {
                        self.scan_pdf_ext_toks()?;
                        self.memory
                            .set_pdf_colorstack_data(
                                self.modes.tail(),
                                self.input.def_ref.0,
                            );
                    }
                } else {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1767, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 3;
                    self.errors.help_line[2] = StrNumber(1768);
                    self.errors.help_line[1] = StrNumber(1769);
                    self.errors.help_line[0] = StrNumber(1770);
                    self.error()?;
                };
            }
            41 => {
                self.check_pdfoutput(StrNumber(1122), true)?;
                self.new_whatsit(41, 2)?;
                self.scan_pdf_ext_toks()?;
                self.memory
                    .set_pdf_setmatrix_data(self.modes.tail(), self.input.def_ref.0);
            }
            42 => {
                self.check_pdfoutput(StrNumber(1771), true)?;
                self.new_whatsit(42, 2)?;
            }
            43 => {
                self.check_pdfoutput(StrNumber(1772), true)?;
                self.new_whatsit(43, 2)?;
            }
            29 => {
                self.check_pdfoutput(StrNumber(1853), true)?;
                self.scan_pdf_ext_toks()?;
                self.pdfmapfile(self.input.def_ref.0);
                self.memory.delete_token_ref(self.input.def_ref);
            }
            30 => {
                self.check_pdfoutput(StrNumber(1854), true)?;
                self.scan_pdf_ext_toks()?;
                self.pdfmapline(self.input.def_ref.0);
                self.memory.delete_token_ref(self.input.def_ref);
            }
            26 => {
                self.check_pdfoutput(StrNumber(1849), true)?;
                self.scan_pdf_ext_toks()?;
                self.extensions.pdf_names_toks = self
                    .memory
                    .concat_tokens(self.extensions.pdf_names_toks, self.input.def_ref);
            }
            9 => {
                self.check_pdfoutput(StrNumber(1773), true)?;
                if self.scan_keyword(StrNumber(1774))? {
                    self.get_x_token()?;
                    if self.input.cur_cmd != SPACER {
                        self.back_input()?;
                    }
                    self.extensions.pdf_obj_count += 1;
                    self.pdf_create_obj(7, self.extensions.pdf_obj_count)?;
                    self.extensions.pdf_last_obj = self.pdf_objects.obj_ptr;
                } else {
                    k = -1;
                    if self.scan_keyword(StrNumber(1775))? {
                        self.scan_int()?;
                        k = self.scanner.cur_val;
                        if k <= 0 || k > self.pdf_objects.obj_ptr
                            || self.pdf_objects.obj_aux(k) != 0
                        {
                            self.pdf_warning(
                                StrNumber(1773),
                                StrNumber(1776),
                                true,
                                true,
                            );
                            self.extensions.pdf_retval = -1;
                            k = -1;
                        }
                    }
                    if k < 0 {
                        self.extensions.pdf_obj_count += 1;
                        self.pdf_create_obj(7, self.extensions.pdf_obj_count)?;
                        k = self.pdf_objects.obj_ptr;
                    }
                    let t2 = self.pdf_memory.pdf_get_mem(4)?;
                    self.pdf_objects.set_obj_aux(k, t2);
                    if self.scan_keyword(StrNumber(1012))? {
                        self.pdf_objects
                            .set_obj_obj_is_stream(k, 1, &mut self.pdf_memory);
                        if self.scan_keyword(StrNumber(1777))? {
                            self.scan_pdf_ext_toks()?;
                            self.pdf_objects
                                .set_obj_obj_stream_attr(
                                    k,
                                    self.input.def_ref,
                                    &mut self.pdf_memory,
                                );
                        } else {
                            self.pdf_objects
                                .set_obj_obj_stream_attr(
                                    k,
                                    Pointer(0),
                                    &mut self.pdf_memory,
                                );
                        };
                    } else {
                        self.pdf_objects
                            .set_obj_obj_is_stream(k, 0, &mut self.pdf_memory);
                    };
                    if self.scan_keyword(StrNumber(867))? {
                        self.pdf_objects.set_obj_obj_is_file(k, 1, &mut self.pdf_memory);
                    } else {
                        self.pdf_objects.set_obj_obj_is_file(k, 0, &mut self.pdf_memory);
                    };
                    self.scan_pdf_ext_toks()?;
                    self.pdf_objects
                        .set_obj_obj_data(k, self.input.def_ref, &mut self.pdf_memory);
                    self.extensions.pdf_last_obj = k;
                };
            }
            18 => {
                self.check_pdfoutput(StrNumber(1821), true)?;
                if self.scan_keyword(StrNumber(1777))? {
                    self.scan_pdf_ext_toks()?;
                    r = self.input.def_ref;
                } else {
                    r = Pointer(0);
                };
                p = self.scan_action()?;
                if self.scan_keyword(StrNumber(529))? {
                    self.scan_int()?;
                    i = self.scanner.cur_val;
                } else {
                    i = 0;
                };
                self.scan_pdf_ext_toks()?;
                q = self.input.def_ref;
                self.pdf_new_obj(0, 0, 1)?;
                j = self.pdf_objects.obj_ptr;
                self.write_action(p)?;
                self.pdf_end_obj()?;
                if self.memory.pdf_action_refcount(p) == 0 {
                    if self.memory.type_(p) == 3 {
                        self.memory
                            .delete_token_ref(self.memory.pdf_action_user_tokens(p));
                    } else {
                        if self.memory.pdf_action_file(p) != 0 {
                            self.memory.delete_token_ref(self.memory.pdf_action_file(p));
                        }
                        if self.memory.type_(p) == 0 {
                            self.memory
                                .delete_token_ref(self.memory.pdf_action_page_tokens(p));
                        } else if ((self.memory.subtype(p) != 0) && (1 != 0)) as i32 == 1
                        {
                            self.memory.delete_token_ref(self.memory.link(p));
                        }
                        if ((self.memory.subtype(p) != 0) && (2 != 0)) as i32 == 2 {
                            self.memory
                                .delete_token_ref(self.memory.pdf_action_struct_id(p));
                        }
                    };
                    self.memory.free_node(p, 4);
                } else {
                    self.memory
                        .set_pdf_action_refcount(
                            p,
                            self.memory.pdf_action_refcount(p) - 1,
                        );
                };
                self.pdf_create_obj(4, 0)?;
                k = self.pdf_objects.obj_ptr;
                let t3 = self.pdf_memory.pdf_get_mem(8)?;
                self.pdf_objects.set_obj_aux(k, t3);
                self.pdf_objects
                    .set_obj_outline_action_objnum(k, j, &mut self.pdf_memory);
                self.pdf_objects.set_obj_info(k, i);
                self.pdf_new_obj(0, 0, 1)?;
                let t4 = self.tokens_to_string(q)?;
                self.pdf_print_str_ln(t4)?;
                self.strings.flush_str(self.pdf_fonts.last_tokens_string);
                self.memory.delete_token_ref(q);
                self.pdf_end_obj()?;
                self.pdf_objects
                    .set_obj_outline_title(
                        k,
                        self.pdf_objects.obj_ptr,
                        &mut self.pdf_memory,
                    );
                self.pdf_objects.set_obj_outline_prev(k, 0, &mut self.pdf_memory);
                self.pdf_objects.set_obj_outline_next(k, 0, &mut self.pdf_memory);
                self.pdf_objects.set_obj_outline_first(k, 0, &mut self.pdf_memory);
                self.pdf_objects.set_obj_outline_last(k, 0, &mut self.pdf_memory);
                self.pdf_objects
                    .set_obj_outline_parent(
                        k,
                        self.extensions.pdf_parent_outline,
                        &mut self.pdf_memory,
                    );
                self.pdf_objects.set_obj_outline_attr(k, r, &mut self.pdf_memory);
                if self.extensions.pdf_first_outline == 0 {
                    self.extensions.pdf_first_outline = k;
                }
                if self.extensions.pdf_last_outline == 0 {
                    if self.extensions.pdf_parent_outline != 0 {
                        self.pdf_objects
                            .set_obj_outline_first(
                                self.extensions.pdf_parent_outline,
                                k,
                                &mut self.pdf_memory,
                            );
                    }
                } else {
                    self.pdf_objects
                        .set_obj_outline_next(
                            self.extensions.pdf_last_outline,
                            k,
                            &mut self.pdf_memory,
                        );
                    self.pdf_objects
                        .set_obj_outline_prev(
                            k,
                            self.extensions.pdf_last_outline,
                            &mut self.pdf_memory,
                        );
                };
                self.extensions.pdf_last_outline = k;
                if self.pdf_objects.obj_info(k) != 0 {
                    self.extensions.pdf_parent_outline = k;
                    self.extensions.pdf_last_outline = 0;
                } else if self.extensions.pdf_parent_outline != 0
                    && self
                        .pdf_memory
                        .outline_list_count(Pointer(k), &mut self.pdf_objects)
                        == (self
                            .pdf_objects
                            .obj_info(self.extensions.pdf_parent_outline))
                            .abs()
                {
                    j = self.extensions.pdf_last_outline;
                    loop {
                        self.pdf_objects
                            .set_obj_outline_last(
                                self.extensions.pdf_parent_outline,
                                j,
                                &mut self.pdf_memory,
                            );
                        j = self.extensions.pdf_parent_outline;
                        self.extensions.pdf_parent_outline = self
                            .pdf_objects
                            .obj_outline_parent(
                                self.extensions.pdf_parent_outline,
                                &self.pdf_memory,
                            );
                        if self.extensions.pdf_parent_outline == 0
                            || self
                                .pdf_memory
                                .outline_list_count(Pointer(j), &mut self.pdf_objects)
                                < (self
                                    .pdf_objects
                                    .obj_info(self.extensions.pdf_parent_outline))
                                    .abs()
                        {
                            break;
                        }
                    };
                    if self.extensions.pdf_parent_outline == 0 {
                        self.extensions.pdf_last_outline = self
                            .extensions
                            .pdf_first_outline;
                    } else {
                        self.extensions.pdf_last_outline = self
                            .pdf_objects
                            .obj_outline_first(
                                self.extensions.pdf_parent_outline,
                                &self.pdf_memory,
                            );
                    };
                    while self
                        .pdf_objects
                        .obj_outline_next(
                            self.extensions.pdf_last_outline,
                            &self.pdf_memory,
                        ) != 0
                    {
                        self.extensions.pdf_last_outline = self
                            .pdf_objects
                            .obj_outline_next(
                                self.extensions.pdf_last_outline,
                                &self.pdf_memory,
                            );
                    }
                }
            }
            10 => {
                self.check_pdfoutput(StrNumber(1779), true)?;
                self.scan_int()?;
                self.pdf_objects.pdf_check_obj(7, self.scanner.cur_val)?;
                self.new_whatsit(10, 2)?;
                self.memory
                    .set_pdf_obj_objnum(self.modes.tail().0, self.scanner.cur_val);
            }
            12 => {
                self.check_pdfoutput(StrNumber(1783), true)?;
                self.scan_int()?;
                self.pdf_objects.pdf_check_obj(8, self.scanner.cur_val)?;
                self.new_whatsit(12, 5)?;
                self.memory
                    .set_pdf_xform_objnum(self.modes.tail(), self.scanner.cur_val);
                self.memory
                    .set_pdf_width(
                        self.modes.tail(),
                        self
                            .pdf_objects
                            .obj_xform_width(self.scanner.cur_val, &self.pdf_memory),
                    );
                self.memory
                    .set_pdf_height(
                        self.modes.tail(),
                        self
                            .pdf_objects
                            .obj_xform_height(self.scanner.cur_val, &self.pdf_memory),
                    );
                self.memory
                    .set_pdf_depth(
                        self.modes.tail(),
                        self
                            .pdf_objects
                            .obj_xform_depth(self.scanner.cur_val, &self.pdf_memory),
                    );
            }
            14 => {
                self.check_pdfoutput(StrNumber(1799), true)?;
                self.scan_int()?;
                self.pdf_objects.pdf_check_obj(9, self.scanner.cur_val)?;
                self.new_whatsit(14, 5)?;
                self.memory
                    .set_pdf_ximage_objnum(self.modes.tail(), self.scanner.cur_val);
                self.memory
                    .set_pdf_width(
                        self.modes.tail(),
                        self
                            .pdf_objects
                            .obj_ximage_width(self.scanner.cur_val, &self.pdf_memory),
                    );
                self.memory
                    .set_pdf_height(
                        self.modes.tail(),
                        self
                            .pdf_objects
                            .obj_ximage_height(self.scanner.cur_val, &self.pdf_memory),
                    );
                self.memory
                    .set_pdf_depth(
                        self.modes.tail(),
                        self
                            .pdf_objects
                            .obj_ximage_depth(self.scanner.cur_val, &self.pdf_memory),
                    );
            }
            23 => {
                self.new_whatsit(23, SMALL_NODE_SIZE)?;
            }
            36 => {
                self.check_pdfoutput(StrNumber(1841), true)?;
                self.new_whatsit(36, SMALL_NODE_SIZE)?;
            }
            38 => {
                self.check_pdfoutput(StrNumber(1844), true)?;
                self.new_whatsit(38, SMALL_NODE_SIZE)?;
                self.scan_int()?;
                let t5 = fix_int(self.scanner.cur_val, 0, 1000);
                self.memory.set_snapy_comp_ratio(self.modes.tail(), t5);
            }
            37 => {
                self.check_pdfoutput(StrNumber(1843), true)?;
                self.modes.prev_tail = self.modes.tail();
                let t6 = self.new_snap_node(37)?;
                self.memory.set_link(self.modes.tail(), t6);
                self.modes.set_tail(self.memory.link(self.modes.tail()));
            }
            16 => {
                self.check_pdfoutput(StrNumber(1817), true)?;
                if (self.modes.mode()).abs() == VMODE {
                    return Err(Exit::PdfError(StrNumber(1753), StrNumber(1818)));
                }
                k = self.pdf_new_objnum()?;
                self.new_annot_whatsit(16, 7)?;
                let t7 = self.scan_action()?;
                self.memory.set_pdf_link_action(self.modes.tail(), t7);
                self.memory.set_pdf_link_objnum(self.modes.tail(), k);
                self.extensions.pdf_last_link = k;
            }
            21 => {
                self.check_pdfoutput(StrNumber(1839), true)?;
                self.new_annot_whatsit(21, 7)?;
                self.scan_thread_id()?;
            }
            20 => {
                self.check_pdfoutput(StrNumber(1838), true)?;
                self.new_annot_whatsit(20, 7)?;
                self.scan_thread_id()?;
            }
            31 => {
                self.check_pdfoutput(StrNumber(1850), false)?;
                self.scan_pdf_ext_toks()?;
                if self.equivalents.pdf_output() > 0 {
                    self.extensions.pdf_trailer_toks = self
                        .memory
                        .concat_tokens(
                            self.extensions.pdf_trailer_toks,
                            self.input.def_ref,
                        );
                }
            }
            32 => {
                self.check_pdfoutput(StrNumber(1851), false)?;
                self.scan_pdf_ext_toks()?;
                if self.equivalents.pdf_output() > 0 {
                    self.extensions.pdf_trailer_id_toks = self
                        .memory
                        .concat_tokens(
                            self.extensions.pdf_trailer_id_toks,
                            self.input.def_ref,
                        );
                }
            }
            11 => {
                self.check_pdfoutput(StrNumber(1780), true)?;
                self.extensions.pdf_xform_count += 1;
                self.pdf_create_obj(8, self.extensions.pdf_xform_count)?;
                k = self.pdf_objects.obj_ptr;
                let t8 = self.pdf_memory.pdf_get_mem(6)?;
                self.pdf_objects.set_obj_aux(k, t8);
                if self.scan_keyword(StrNumber(1777))? {
                    self.scan_pdf_ext_toks()?;
                    self.pdf_objects
                        .set_obj_xform_attr(k, self.input.def_ref, &mut self.pdf_memory);
                } else {
                    self.pdf_objects
                        .set_obj_xform_attr(k, Pointer(0), &mut self.pdf_memory);
                };
                if self.scan_keyword(StrNumber(1781))? {
                    self.scan_pdf_ext_toks()?;
                    self.pdf_objects
                        .set_obj_xform_resources(
                            k,
                            self.input.def_ref,
                            &mut self.pdf_memory,
                        );
                } else {
                    self.pdf_objects
                        .set_obj_xform_resources(k, Pointer(0), &mut self.pdf_memory);
                };
                self.scan_register_num()?;
                if self.scanner.cur_val < 256 {
                    p = self.equivalents.box_(self.scanner.cur_val);
                } else {
                    self.find_sa_element(CurValLevel(4), self.scanner.cur_val, false)?;
                    if self.etex.cur_ptr == 0 {
                        p = Pointer(0);
                    } else {
                        p = self.memory.sa_ptr(self.etex.cur_ptr);
                    };
                };
                if p == 0 {
                    return Err(Exit::PdfError(StrNumber(1753), StrNumber(1782)));
                }
                self.pdf_objects
                    .set_obj_xform_width(k, self.memory.width(p), &mut self.pdf_memory);
                self.pdf_objects
                    .set_obj_xform_height(
                        k,
                        self.memory.height(p),
                        &mut self.pdf_memory,
                    );
                self.pdf_objects
                    .set_obj_xform_depth(k, self.memory.depth(p), &mut self.pdf_memory);
                self.pdf_objects.set_obj_xform_box(k, p, &mut self.pdf_memory);
                if self.scanner.cur_val < 256 {
                    self.equivalents.set_box(self.scanner.cur_val, Pointer(0));
                } else {
                    self.find_sa_element(CurValLevel(4), self.scanner.cur_val, false)?;
                    if self.etex.cur_ptr != 0 {
                        self.memory.set_sa_ptr(self.etex.cur_ptr, Pointer(0));
                        self.memory
                            .set_sa_ref(
                                self.etex.cur_ptr,
                                self.memory.sa_ref(self.etex.cur_ptr) + 1,
                            );
                        self.etex.delete_sa_ref(self.etex.cur_ptr, &mut self.memory);
                    }
                };
                self.extensions.pdf_last_xform = k;
            }
            13 => {
                self.check_pdfoutput(StrNumber(1798), true)?;
                self.check_pdfversion()?;
                self.scan_image()?;
            }
            33 => {
                let mut t9 = take(&mut self.pdf_output.epochseconds);
                let mut t10 = take(&mut self.pdf_output.microseconds);
                let r11 = self.seconds_and_micros(&mut t9, &mut t10);
                self.pdf_output.epochseconds = t9;
                self.pdf_output.microseconds = t10;
                r11;
            }
            35 => {
                self.scan_int()?;
                if self.scanner.cur_val < 0 {
                    self.scanner.cur_val = -self.scanner.cur_val;
                }
                self.random.random_seed = Scaled(self.scanner.cur_val);
                self.random.init_randoms(self.random.random_seed.0);
            }
            39 => {
                self.glyph_to_unicode()?;
            }
            44 => {
                self.check_pdfoutput(StrNumber(1855), true)?;
                self.scan_font_ident()?;
                k = self.scanner.cur_val;
                if k == FONT_BASE {
                    return Err(Exit::PdfError(StrNumber(586), StrNumber(862)));
                }
                self.pdf_fonts.pdf_font_nobuiltin_tounicode[k as usize] = true;
            }
            45 => {
                self.check_pdfoutput(StrNumber(1856), true)?;
                self.new_whatsit(45, SMALL_NODE_SIZE)?;
            }
            46 => {
                self.check_pdfoutput(StrNumber(1857), true)?;
                self.new_whatsit(46, SMALL_NODE_SIZE)?;
            }
            47 => {
                self.check_pdfoutput(StrNumber(1858), true)?;
                self.new_whatsit(47, SMALL_NODE_SIZE)?;
            }
            48 => {
                self.check_pdfoutput(StrNumber(1859), true)?;
                self.new_whatsit(48, SMALL_NODE_SIZE)?;
            }
            49 => {
                self.check_pdfoutput(StrNumber(1860), true)?;
                self.new_whatsit(49, SMALL_NODE_SIZE)?;
            }
            50 => {
                self.check_pdfoutput(StrNumber(1861), true)?;
                self.scan_pdf_ext_toks()?;
                self.extensions.pdf_space_font_name = self
                    .tokens_to_string(self.input.def_ref)?;
                self.memory.delete_token_ref(self.input.def_ref);
            }
            _ => {
                return Err(Exit::Confusion(StrNumber(1753)));
            }
        };
        Ok(())
    }

    /// The `\language` extension is somewhat different.
    /// We need a subroutine that comes into play when a character of
    /// a non-[`clang`] language is being appended to the current paragraph.
    ///
    /// §1631
    ///
    /// [`clang`]: crate::modes::SemanticNest::clang
    pub fn fix_language(&mut self) -> Result<(), Exit> {
        let mut l: i32 = 0;
        if self.equivalents.language() <= 0 {
            l = 0;
        } else if self.equivalents.language() > 255 {
            l = 0;
        } else {
            l = self.equivalents.language();
        };
        if l != self.modes.clang() {
            self.new_whatsit(LANGUAGE_NODE, SMALL_NODE_SIZE)?;
            self.memory.set_what_lang(self.modes.tail(), l);
            self.modes.set_clang(l);
            let t0 = norm_min(self.equivalents.left_hyphen_min());
            self.memory.set_what_lhm(self.modes.tail(), t0);
            let t1 = norm_min(self.equivalents.right_hyphen_min());
            self.memory.set_what_rhm(self.modes.tail(), t1);
        }
        Ok(())
    }
}
