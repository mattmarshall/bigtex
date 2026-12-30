//! The cross-reference table and the objects.
//!
//! Methods of [`Tex`]:
//!
//! - [`obj_obj_data`](crate::Tex::obj_obj_data): Object data.
//! - [`set_obj_obj_data`](crate::Tex::set_obj_obj_data): Object data.
//! - [`obj_obj_is_stream`](crate::Tex::obj_obj_is_stream): Will this object be written as a stream instead of a dictionary?
//! - [`set_obj_obj_is_stream`](crate::Tex::set_obj_obj_is_stream): Will this object be written as a stream instead of a dictionary?
//! - [`obj_obj_stream_attr`](crate::Tex::obj_obj_stream_attr): Additional object attributes for streams.
//! - [`set_obj_obj_stream_attr`](crate::Tex::set_obj_obj_stream_attr): Additional object attributes for streams.
//! - [`obj_obj_is_file`](crate::Tex::obj_obj_is_file): Data should be read from an external file?
//! - [`set_obj_obj_is_file`](crate::Tex::set_obj_obj_is_file): Data should be read from an external file?
//! - [`obj_xform_width`](crate::Tex::obj_xform_width)
//! - [`set_obj_xform_width`](crate::Tex::set_obj_xform_width)
//! - [`obj_xform_height`](crate::Tex::obj_xform_height)
//! - [`set_obj_xform_height`](crate::Tex::set_obj_xform_height)
//! - [`obj_xform_depth`](crate::Tex::obj_xform_depth)
//! - [`set_obj_xform_depth`](crate::Tex::set_obj_xform_depth)
//! - [`obj_xform_box`](crate::Tex::obj_xform_box): This field holds pointer to the corresponding box.
//! - [`set_obj_xform_box`](crate::Tex::set_obj_xform_box): This field holds pointer to the corresponding box.
//! - [`obj_xform_attr`](crate::Tex::obj_xform_attr): Additional xform attributes.
//! - [`set_obj_xform_attr`](crate::Tex::set_obj_xform_attr): Additional xform attributes.
//! - [`obj_xform_resources`](crate::Tex::obj_xform_resources): Additional xform Resources.
//! - [`set_obj_xform_resources`](crate::Tex::set_obj_xform_resources): Additional xform Resources.
//! - [`obj_ximage_width`](crate::Tex::obj_ximage_width)
//! - [`set_obj_ximage_width`](crate::Tex::set_obj_ximage_width)
//! - [`obj_ximage_height`](crate::Tex::obj_ximage_height)
//! - [`set_obj_ximage_height`](crate::Tex::set_obj_ximage_height)
//! - [`obj_ximage_depth`](crate::Tex::obj_ximage_depth)
//! - [`set_obj_ximage_depth`](crate::Tex::set_obj_ximage_depth)
//! - [`obj_ximage_attr`](crate::Tex::obj_ximage_attr): Additional ximage attributes.
//! - [`set_obj_ximage_attr`](crate::Tex::set_obj_ximage_attr): Additional ximage attributes.
//! - [`obj_ximage_data`](crate::Tex::obj_ximage_data): Pointer to image data.
//! - [`set_obj_ximage_data`](crate::Tex::set_obj_ximage_data): Pointer to image data.
//! - [`obj_outline_title`](crate::Tex::obj_outline_title)
//! - [`set_obj_outline_title`](crate::Tex::set_obj_outline_title)
//! - [`obj_outline_parent`](crate::Tex::obj_outline_parent)
//! - [`set_obj_outline_parent`](crate::Tex::set_obj_outline_parent)
//! - [`obj_outline_prev`](crate::Tex::obj_outline_prev)
//! - [`set_obj_outline_prev`](crate::Tex::set_obj_outline_prev)
//! - [`obj_outline_next`](crate::Tex::obj_outline_next)
//! - [`set_obj_outline_next`](crate::Tex::set_obj_outline_next)
//! - [`obj_outline_first`](crate::Tex::obj_outline_first)
//! - [`set_obj_outline_first`](crate::Tex::set_obj_outline_first)
//! - [`obj_outline_last`](crate::Tex::obj_outline_last)
//! - [`set_obj_outline_last`](crate::Tex::set_obj_outline_last)
//! - [`obj_outline_action_objnum`](crate::Tex::obj_outline_action_objnum): Object number of action.
//! - [`set_obj_outline_action_objnum`](crate::Tex::set_obj_outline_action_objnum): Object number of action.
//! - [`obj_outline_attr`](crate::Tex::obj_outline_attr): Types of destinations.
//! - [`set_obj_outline_attr`](crate::Tex::set_obj_outline_attr): Types of destinations.
//! - [`obj_bead_rect`](crate::Tex::obj_bead_rect)
//! - [`set_obj_bead_rect`](crate::Tex::set_obj_bead_rect)
//! - [`obj_bead_page`](crate::Tex::obj_bead_page)
//! - [`set_obj_bead_page`](crate::Tex::set_obj_bead_page)
//! - [`obj_bead_next`](crate::Tex::obj_bead_next)
//! - [`set_obj_bead_next`](crate::Tex::set_obj_bead_next)
//! - [`obj_bead_prev`](crate::Tex::obj_bead_prev)
//! - [`set_obj_bead_prev`](crate::Tex::set_obj_bead_prev)
//! - [`obj_bead_attr`](crate::Tex::obj_bead_attr)
//! - [`set_obj_bead_attr`](crate::Tex::set_obj_bead_attr)
//! - [`append_dest_name`](crate::Tex::append_dest_name): Here we implement subroutines for work with objects and related things.
//! - [`pdf_create_obj`](crate::Tex::pdf_create_obj): Create an object with type `t` and identifier `i`.
//! - [`pdf_new_objnum`](crate::Tex::pdf_new_objnum): Create a new object and return its number.
//! - [`pdf_os_prepare_obj`](crate::Tex::pdf_os_prepare_obj): Create new `/ObjStm` object if required, and set up cross reference info.
//! - [`pdf_begin_obj`](crate::Tex::pdf_begin_obj): Begin a PDF object.
//! - [`pdf_new_obj`](crate::Tex::pdf_new_obj): Begin a new PDF object.
//! - [`pdf_end_obj`](crate::Tex::pdf_end_obj): End a PDF object.
//! - [`pdf_begin_dict`](crate::Tex::pdf_begin_dict): Begin a PDF dictionary object.
//! - [`pdf_new_dict`](crate::Tex::pdf_new_dict): Begin a new PDF dictionary object.
//! - [`pdf_end_dict`](crate::Tex::pdf_end_dict): End a PDF dictionary object.
//! - [`pdf_os_write_objstream`](crate::Tex::pdf_os_write_objstream): Write out an accumulated object stream.
//! - [`append_ptr`](crate::Tex::append_ptr): Appends a pointer with info `i` to the end of linked list with head `p`.
//! - [`pdf_print_fw_int`](crate::Tex::pdf_print_fw_int): Print out an integer with fixed width; used for outputting cross-reference table.
//! - [`pdf_out_bytes`](crate::Tex::pdf_out_bytes): Print out an integer as a number of bytes; used for outputting `/XRef` cross-reference stream.
//! - [`pdf_int_entry`](crate::Tex::pdf_int_entry): Print out an entry in dictionary with integer value to PDF buffer.
//! - [`pdf_int_entry_ln`](crate::Tex::pdf_int_entry_ln)
//! - [`pdf_indirect`](crate::Tex::pdf_indirect): Print out an indirect entry in dictionary.
//! - [`pdf_indirect_ln`](crate::Tex::pdf_indirect_ln)
//! - [`pdf_print_str`](crate::Tex::pdf_print_str): Print out `s` as string in PDF output.
//! - [`pdf_print_str_ln`](crate::Tex::pdf_print_str_ln): Print out `s` as string in PDF output.
//! - [`pdf_str_entry`](crate::Tex::pdf_str_entry): Print out an entry in dictionary with string value to PDF buffer.
//! - [`pdf_str_entry_ln`](crate::Tex::pdf_str_entry_ln)
//!
//! # The cross-reference table
//!
//! Part 32d of the book, §701 to §709.
//!
//! ## §701
//!
//! The cross-reference table [`obj_tab`] is an
//! array of [`obj_tab_size`] of `obj_entry`. Each entry contains five integer fields
//! and represents an object in PDF file whose object number is the index of this
//! entry in [`obj_tab`].  Objects in [`obj_tab`] maybe linked into list; objects in
//! such a linked list have the same type.
//!
//! ## §702
//!
//! The first field contains information representing identifier of this object.
//! It is usually a number for most of object types, but it may be a string number
//! for named destination or named thread.
//!
//! The second field of `obj_entry` contains link to the next
//! object in [`obj_tab`] if this object is linked in a list.
//!
//! The third field holds the byte offset of the object in the output PDF file,
//! or its byte offset within an object stream. As long as the object is not
//! written, this field is used for flags about the write status of the object;
//! then it has a negative value.
//!
//! The fourth field holds the object number of the object stream, into which
//! the object is included.
//!
//! The last field usually represents the pointer to some auxiliary data
//! structure depending on the object type; however it may be used as a counter as
//! well.
//!
//! [`obj_tab`]: field@crate::pdf::objects::PdfObjects::obj_tab
//! [`obj_tab_size`]: field@crate::pdf::objects::PdfObjects::obj_tab_size

use crate::Tex;
use crate::system::External;
use crate::strings::{PoolPointer, StrNumber};
use crate::arith::Scaled;
use crate::memory::{Memory, Pointer};
use crate::memory::nodes::Type;
use crate::pdf::output::{PDF_OP_BUF_SIZE, PDF_OS_MAX_OBJS, PdfOutput};
use pascal_rt::{Zero, boxed, odd, resized, take, zero};

/// Min size of the cross-reference table for PDF output.
///
/// §702
pub const INF_OBJ_TAB_SIZE: i32 = 1000;

/// Max size of the cross-reference table for PDF output.
///
/// §702
pub const SUP_OBJ_TAB_SIZE: i32 = 8388607;

/// Min size of the destination names table for PDF output.
///
/// §702
pub const INF_DEST_NAMES_SIZE: i32 = 1000;

/// Max size of the destination names table for PDF output.
///
/// §702
pub const SUP_DEST_NAMES_SIZE: i32 = 500000;

/// Min PK pixel density value from `texmf.cnf`.
///
/// §702
pub const INF_PK_DPI: i32 = 72;

/// Max PK pixel density value from `texmf.cnf`.
///
/// §702
pub const SUP_PK_DPI: i32 = 8000;

/// §702
pub const PDF_OBJTYPE_MAX: i32 = 10;

/// §701
#[derive(Clone, Copy)]
pub struct ObjEntry {
    pub int0: i32,
    pub int1: i32,
    pub int2: i32,
    pub int3: i32,
    pub int4: i32,
}

impl Zero for ObjEntry {
    fn zero() -> Self {
        ObjEntry {
            int0: 0,
            int1: 0,
            int2: 0,
            int3: 0,
            int4: 0,
        }
    }
}

/// The cross-reference table and the objects.
pub struct PdfObjects {
    /// §703
    pub obj_tab_size: i32,
    /// §703
    pub obj_tab: Box<[ObjEntry]>,
    /// §703
    pub head_tab: Box<[i32]>,
    /// §703
    pub pages_tail: i32,
    /// User objects counter.
    ///
    /// §703
    pub obj_ptr: i32,
    /// System objects counter, including object streams.
    ///
    /// §703
    pub sys_obj_ptr: i32,
    /// Pointer to most recently generated pages object.
    ///
    /// §703
    pub pdf_last_pages: i32,
    /// Pointer to most recently generated page object.
    ///
    /// §703
    pub pdf_last_page: i32,
    /// Pointer to most recently generated stream.
    ///
    /// §703
    pub pdf_last_stream: i32,
    /// Length of most recently generated stream.
    ///
    /// §703
    pub pdf_stream_length: i32,
    /// File offset of the last stream length.
    ///
    /// §703
    pub pdf_stream_length_offset: i32,
    /// Flag whether to seek back and write `/Length`.
    ///
    /// §703
    pub pdf_seek_write_length: bool,
    /// Byte most recently written to PDF file; for `endstream` in new line.
    ///
    /// §703
    pub pdf_last_byte: i32,
    /// For use with `pdf_append_list`.
    ///
    /// §703
    pub pdf_append_list_arg: i32,
    /// For use with `set_ff`.
    ///
    /// §703
    pub ff: i32,
    /// §703
    pub pdf_box_spec_media: i32,
    /// §703
    pub pdf_box_spec_crop: i32,
    /// §703
    pub pdf_box_spec_bleed: i32,
    /// §703
    pub pdf_box_spec_trim: i32,
    /// §703
    pub pdf_box_spec_art: i32,
    /// Collection of image types used in current page/form.
    ///
    /// §708
    pub pdf_image_procset: i32,
    /// Mask of used ProcSet’s in the current page/form.
    ///
    /// §708
    pub pdf_text_procset: bool,
}

impl Default for PdfObjects {
    fn default() -> Self {
        PdfObjects {
            obj_tab_size: 0,
            obj_tab: zero(),
            head_tab: boxed(10),
            pages_tail: 0,
            obj_ptr: 0,
            sys_obj_ptr: 0,
            pdf_last_pages: 0,
            pdf_last_page: 0,
            pdf_last_stream: 0,
            pdf_stream_length: 0,
            pdf_stream_length_offset: 0,
            pdf_seek_write_length: false,
            pdf_last_byte: 0,
            pdf_append_list_arg: 0,
            ff: 0,
            pdf_box_spec_media: 0,
            pdf_box_spec_crop: 0,
            pdf_box_spec_bleed: 0,
            pdf_box_spec_trim: 0,
            pdf_box_spec_art: 0,
            pdf_image_procset: 0,
            pdf_text_procset: false,
        }
    }
}

impl Memory {
    /// §702
    pub fn pdf_left(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 1).index()].int())
    }

    /// §702
    pub fn set_pdf_left(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + 1).index()].set_int(v.0);
    }

    /// §702
    pub fn pdf_top(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 2).index()].int())
    }

    /// §702
    pub fn set_pdf_top(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + 2).index()].set_int(v.0);
    }

    /// §702
    pub fn pdf_right(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 3).index()].int())
    }

    /// §702
    pub fn set_pdf_right(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + 3).index()].set_int(v.0);
    }

    /// Dimension of destinations/threads/annotations (in whatsit node).
    ///
    /// §702
    pub fn pdf_bottom(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 4).index()].int())
    }

    /// Dimension of destinations/threads/annotations (in whatsit node).
    ///
    /// §702
    pub fn set_pdf_bottom(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + 4).index()].set_int(v.0);
    }

    /// §702
    pub fn pdf_width(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 1).index()].int())
    }

    /// §702
    pub fn set_pdf_width(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + 1).index()].set_int(v.0);
    }

    /// §702
    pub fn pdf_height(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 2).index()].int())
    }

    /// §702
    pub fn set_pdf_height(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + 2).index()].set_int(v.0);
    }

    /// Data structure for `\pdfliteral`.
    ///
    /// §702
    pub fn pdf_depth(&self, p: Pointer) -> Scaled {
        Scaled(self.mem[(p + 3).index()].int())
    }

    /// Data structure for `\pdfliteral`.
    ///
    /// §702
    pub fn set_pdf_depth(&mut self, p: Pointer, v: Scaled) {
        self.mem[(p + 3).index()].set_int(v.0);
    }

    /// Data.
    ///
    /// §702
    pub fn pdf_literal_data(&self, p: Pointer) -> i32 {
        self.link(p + 1).0
    }

    /// Data.
    ///
    /// §702
    pub fn set_pdf_literal_data(&mut self, p: Pointer, v: i32) {
        self.set_link(p + 1, Pointer(v));
    }

    /// Mode of resetting the text matrix while writing data to the page stream.
    ///
    /// §702
    pub fn pdf_literal_mode(&self, p: Pointer) -> i32 {
        self.info(p + 1)
    }

    /// Mode of resetting the text matrix while writing data to the page stream.
    ///
    /// §702
    pub fn set_pdf_literal_mode(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 1, v);
    }

    /// Stack number.
    ///
    /// §702
    pub fn pdf_colorstack_stack(&self, p: Pointer) -> i32 {
        self.link(p + 1).0
    }

    /// Stack number.
    ///
    /// §702
    pub fn set_pdf_colorstack_stack(&mut self, p: Pointer, v: i32) {
        self.set_link(p + 1, Pointer(v));
    }

    /// Command: set, push, pop, current.
    ///
    /// §702
    pub fn pdf_colorstack_cmd(&self, p: Pointer) -> i32 {
        self.info(p + 1)
    }

    /// Command: set, push, pop, current.
    ///
    /// §702
    pub fn set_pdf_colorstack_cmd(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 1, v);
    }

    /// Data.
    ///
    /// §702
    pub fn pdf_colorstack_data(&self, p: Pointer) -> i32 {
        self.link(p + 2).0
    }

    /// Data.
    ///
    /// §702
    pub fn set_pdf_colorstack_data(&mut self, p: Pointer, v: i32) {
        self.set_link(p + 2, Pointer(v));
    }

    /// Data.
    ///
    /// §702
    pub fn pdf_setmatrix_data(&self, p: Pointer) -> i32 {
        self.link(p + 1).0
    }

    /// Data.
    ///
    /// §702
    pub fn set_pdf_setmatrix_data(&mut self, p: Pointer, v: i32) {
        self.set_link(p + 1, Pointer(v));
    }

    /// Number of the raw object.
    ///
    /// §702
    pub fn pdf_obj_objnum(&self, p: i32) -> i32 {
        self.info(Pointer(p + 1))
    }

    /// Number of the raw object.
    ///
    /// §702
    pub fn set_pdf_obj_objnum(&mut self, p: i32, v: i32) {
        self.set_info(Pointer(p + 1), v);
    }

    /// Object number.
    ///
    /// §702
    pub fn pdf_xform_objnum(&self, p: Pointer) -> i32 {
        self.info(p + 4)
    }

    /// Object number.
    ///
    /// §702
    pub fn set_pdf_xform_objnum(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 4, v);
    }

    /// Object number.
    ///
    /// §702
    pub fn pdf_ximage_objnum(&self, p: Pointer) -> i32 {
        self.info(p + 4)
    }

    /// Object number.
    ///
    /// §702
    pub fn set_pdf_ximage_objnum(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 4, v);
    }

    /// Raw data of general annotations.
    ///
    /// §702
    pub fn pdf_annot_data(&self, p: Pointer) -> i32 {
        self.info(p + 5)
    }

    /// Raw data of general annotations.
    ///
    /// §702
    pub fn set_pdf_annot_data(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 5, v);
    }

    /// Attributes of link annotations.
    ///
    /// §702
    pub fn pdf_link_attr(&self, p: Pointer) -> i32 {
        self.info(p + 5)
    }

    /// Attributes of link annotations.
    ///
    /// §702
    pub fn set_pdf_link_attr(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 5, v);
    }

    /// Pointer to action structure.
    ///
    /// §702
    pub fn pdf_link_action(&self, p: Pointer) -> Pointer {
        self.link(p + 5)
    }

    /// Pointer to action structure.
    ///
    /// §702
    pub fn set_pdf_link_action(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 5, v);
    }

    /// Object number of corresponding object.
    ///
    /// §702
    pub fn pdf_annot_objnum(&self, p: Pointer) -> i32 {
        self.mem[(p + 6).index()].int()
    }

    /// Object number of corresponding object.
    ///
    /// §702
    pub fn set_pdf_annot_objnum(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 6).index()].set_int(v);
    }

    /// Object number of corresponding object.
    ///
    /// §702
    pub fn pdf_link_objnum(&self, p: Pointer) -> i32 {
        self.mem[(p + 6).index()].int()
    }

    /// Object number of corresponding object.
    ///
    /// §702
    pub fn set_pdf_link_objnum(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 6).index()].set_int(v);
    }

    /// File name for external action.
    ///
    /// §702
    pub fn pdf_action_file(&self, p: Pointer) -> Pointer {
        Pointer(self.info(p + 1))
    }

    /// File name for external action.
    ///
    /// §702
    pub fn set_pdf_action_file(&mut self, p: Pointer, v: Pointer) {
        self.set_info(p + 1, v.0);
    }

    /// Open a new window?
    ///
    /// §702
    pub fn pdf_action_new_window(&self, p: i32) -> Pointer {
        self.link(Pointer(p + 1))
    }

    /// Open a new window?
    ///
    /// §702
    pub fn set_pdf_action_new_window(&mut self, p: i32, v: Pointer) {
        self.set_link(Pointer(p + 1), v);
    }

    /// Specification of GoTo page action.
    ///
    /// §702
    pub fn pdf_action_page_tokens(&self, p: Pointer) -> Pointer {
        Pointer(self.info(p + 2))
    }

    /// Specification of GoTo page action.
    ///
    /// §702
    pub fn set_pdf_action_page_tokens(&mut self, p: Pointer, v: Pointer) {
        self.set_info(p + 2, v.0);
    }

    /// User-defined action string.
    ///
    /// §702
    pub fn pdf_action_user_tokens(&self, p: Pointer) -> Pointer {
        Pointer(self.info(p + 2))
    }

    /// User-defined action string.
    ///
    /// §702
    pub fn set_pdf_action_user_tokens(&mut self, p: Pointer, v: Pointer) {
        self.set_info(p + 2, v.0);
    }

    /// Counter of references to this action.
    ///
    /// §702
    pub fn pdf_action_refcount(&self, p: Pointer) -> Pointer {
        self.link(p + 2)
    }

    /// Counter of references to this action.
    ///
    /// §702
    pub fn set_pdf_action_refcount(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 2, v);
    }

    /// Structure destination identifier.
    ///
    /// §702
    pub fn pdf_action_struct_id(&self, p: Pointer) -> Pointer {
        self.link(p + 3)
    }

    /// Structure destination identifier.
    ///
    /// §702
    pub fn set_pdf_action_struct_id(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 3, v);
    }

    /// Type of destination.
    ///
    /// §702
    pub fn pdf_dest_type(&self, p: Pointer) -> Type {
        self.type_(p + 5)
    }

    /// Type of destination.
    ///
    /// §702
    pub fn set_pdf_dest_type(&mut self, p: Pointer, v: Type) {
        self.set_type(p + 5, v);
    }

    /// Is named identifier?
    ///
    /// §702
    pub fn pdf_dest_named_id(&self, p: Pointer) -> i32 {
        self.subtype(p + 5)
    }

    /// Is named identifier?
    ///
    /// §702
    pub fn set_pdf_dest_named_id(&mut self, p: Pointer, v: i32) {
        self.set_subtype(p + 5, v);
    }

    /// Destination identifier.
    ///
    /// §702
    pub fn pdf_dest_id(&self, p: Pointer) -> i32 {
        self.link(p + 5).0
    }

    /// Destination identifier.
    ///
    /// §702
    pub fn set_pdf_dest_id(&mut self, p: Pointer, v: i32) {
        self.set_link(p + 5, Pointer(v));
    }

    /// Zoom factor for `destxyz` destination.
    ///
    /// §702
    pub fn pdf_dest_xyz_zoom(&self, p: i32) -> i32 {
        self.info(Pointer(p + 6))
    }

    /// Zoom factor for `destxyz` destination.
    ///
    /// §702
    pub fn set_pdf_dest_xyz_zoom(&mut self, p: i32, v: i32) {
        self.set_info(Pointer(p + 6), v);
    }

    /// Object number of corresponding object.
    ///
    /// §702
    pub fn pdf_dest_objnum(&self, p: i32) -> i32 {
        self.link(Pointer(p + 6)).0
    }

    /// Object number of corresponding object.
    ///
    /// §702
    pub fn set_pdf_dest_objnum(&mut self, p: i32, v: i32) {
        self.set_link(Pointer(p + 6), Pointer(v));
    }

    /// Is a named identifier.
    ///
    /// §702
    pub fn pdf_thread_named_id(&self, p: Pointer) -> i32 {
        self.subtype(p + 5)
    }

    /// Is a named identifier.
    ///
    /// §702
    pub fn set_pdf_thread_named_id(&mut self, p: Pointer, v: i32) {
        self.set_subtype(p + 5, v);
    }

    /// Thread identifier.
    ///
    /// §702
    pub fn pdf_thread_id(&self, p: Pointer) -> i32 {
        self.link(p + 5).0
    }

    /// Thread identifier.
    ///
    /// §702
    pub fn set_pdf_thread_id(&mut self, p: Pointer, v: i32) {
        self.set_link(p + 5, Pointer(v));
    }

    /// Attributes of thread.
    ///
    /// §702
    pub fn pdf_thread_attr(&self, p: Pointer) -> i32 {
        self.info(p + 6)
    }

    /// Attributes of thread.
    ///
    /// §702
    pub fn set_pdf_thread_attr(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 6, v);
    }

    /// §702
    pub fn snap_glue_ptr(&self, p: Pointer) -> Pointer {
        Pointer(self.info(p + 1))
    }

    /// §702
    pub fn set_snap_glue_ptr(&mut self, p: Pointer, v: Pointer) {
        self.set_info(p + 1, v.0);
    }

    /// The amount to skip.
    ///
    /// §702
    pub fn final_skip(&self, p: Pointer) -> i32 {
        self.mem[(p + 2).index()].int()
    }

    /// The amount to skip.
    ///
    /// §702
    pub fn set_final_skip(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 2).index()].set_int(v);
    }

    /// §702
    pub fn snapy_comp_ratio(&self, p: Pointer) -> i32 {
        self.mem[(p + 1).index()].int()
    }

    /// §702
    pub fn set_snapy_comp_ratio(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 1).index()].set_int(v);
    }

    /// Looks up for pointer with info `i` in list `p`.
    ///
    /// §707
    pub fn pdf_lookup_list(&mut self, mut p: Pointer, mut i: i32) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        ret = Pointer(0);
        while p != 0 {
            if self.info(p) == i {
                ret = p;
                return ret;
            }
            p = self.link(p);
        }
        ret
    }
}

impl PdfObjects {
    /// Information representing identifier of this object.
    ///
    /// §702
    pub fn obj_info(&self, p: i32) -> i32 {
        self.obj_tab[p as usize].int0
    }

    /// Information representing identifier of this object.
    ///
    /// §702
    pub fn set_obj_info(&mut self, p: i32, v: i32) {
        self.obj_tab[p as usize].int0 = v;
    }

    /// Link to the next entry in linked list.
    ///
    /// §702
    pub fn obj_link(&self, p: i32) -> i32 {
        self.obj_tab[p as usize].int1
    }

    /// Link to the next entry in linked list.
    ///
    /// §702
    pub fn set_obj_link(&mut self, p: i32, v: i32) {
        self.obj_tab[p as usize].int1 = v;
    }

    /// Negative (flags), or byte offset for this object in PDF output file, or object stream number for this object.
    ///
    /// §702
    pub fn obj_offset(&self, p: i32) -> i32 {
        self.obj_tab[p as usize].int2
    }

    /// Negative (flags), or byte offset for this object in PDF output file, or object stream number for this object.
    ///
    /// §702
    pub fn set_obj_offset(&mut self, p: i32, v: i32) {
        self.obj_tab[p as usize].int2 = v;
    }

    /// Index of this object in object stream.
    ///
    /// §702
    pub fn obj_os_idx(&self, p: i32) -> i32 {
        self.obj_tab[p as usize].int3
    }

    /// Index of this object in object stream.
    ///
    /// §702
    pub fn set_obj_os_idx(&mut self, p: i32, v: i32) {
        self.obj_tab[p as usize].int3 = v;
    }

    /// Auxiliary pointer.
    ///
    /// §702
    pub fn obj_aux(&self, p: i32) -> i32 {
        self.obj_tab[p as usize].int4
    }

    /// Auxiliary pointer.
    ///
    /// §702
    pub fn set_obj_aux(&mut self, p: i32, v: i32) {
        self.obj_tab[p as usize].int4 = v;
    }

    /// §702
    pub fn is_obj_scheduled(&self, p: i32) -> bool {
        self.obj_offset(p) > -2
    }

    /// Types of objects.
    ///
    /// §702
    pub fn is_obj_written(&self, p: i32) -> bool {
        self.obj_offset(p) > -1
    }
}

impl PdfOutput {
    /// Switch between PDF stream and object stream mode.
    ///
    /// §705
    pub fn pdf_os_switch(&mut self, mut pdf_os: bool) {
        if pdf_os && self.pdf_os_enable {
            if !self.pdf_os_mode {
                self.pdf_op_ptr = self.pdf_ptr;
                self.pdf_ptr = self.pdf_os_ptr;
                self.pdf_buf = 1;
                self.pdf_buf_size = self.pdf_os_buf_size;
                self.pdf_os_mode = true;
            }
        } else if self.pdf_os_mode {
            self.pdf_os_ptr = self.pdf_ptr;
            self.pdf_ptr = self.pdf_op_ptr;
            self.pdf_buf = 0;
            self.pdf_buf_size = PDF_OP_BUF_SIZE;
            self.pdf_os_mode = false;
        }
    }
}

/// # The cross-reference table and the objects
///
/// See [`pdf::objects`](crate::pdf::objects).
impl Tex {
    /// Object data.
    ///
    /// §702
    pub fn obj_obj_data(&self, p: i32) -> Pointer {
        Pointer(self.pdf_memory.pdf_mem[self.pdf_objects.obj_aux(p) as usize])
    }

    /// Object data.
    ///
    /// §702
    pub fn set_obj_obj_data(&mut self, p: i32, v: Pointer) {
        self.pdf_memory.pdf_mem[self.pdf_objects.obj_aux(p) as usize] = v.0;
    }

    /// Will this object be written as a stream instead of a dictionary?
    ///
    /// §702
    pub fn obj_obj_is_stream(&self, p: i32) -> i32 {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 1) as usize]
    }

    /// Will this object be written as a stream instead of a dictionary?
    ///
    /// §702
    pub fn set_obj_obj_is_stream(&mut self, p: i32, v: i32) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 1) as usize] = v;
    }

    /// Additional object attributes for streams.
    ///
    /// §702
    pub fn obj_obj_stream_attr(&self, p: i32) -> Pointer {
        Pointer(self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 2) as usize])
    }

    /// Additional object attributes for streams.
    ///
    /// §702
    pub fn set_obj_obj_stream_attr(&mut self, p: i32, v: Pointer) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 2) as usize] = v.0;
    }

    /// Data should be read from an external file?
    ///
    /// §702
    pub fn obj_obj_is_file(&self, p: i32) -> i32 {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 3) as usize]
    }

    /// Data should be read from an external file?
    ///
    /// §702
    pub fn set_obj_obj_is_file(&mut self, p: i32, v: i32) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 3) as usize] = v;
    }

    /// §702
    pub fn obj_xform_width(&self, p: i32) -> Scaled {
        Scaled(self.pdf_memory.pdf_mem[self.pdf_objects.obj_aux(p) as usize])
    }

    /// §702
    pub fn set_obj_xform_width(&mut self, p: i32, v: Scaled) {
        self.pdf_memory.pdf_mem[self.pdf_objects.obj_aux(p) as usize] = v.0;
    }

    /// §702
    pub fn obj_xform_height(&self, p: i32) -> Scaled {
        Scaled(self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 1) as usize])
    }

    /// §702
    pub fn set_obj_xform_height(&mut self, p: i32, v: Scaled) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 1) as usize] = v.0;
    }

    /// §702
    pub fn obj_xform_depth(&self, p: i32) -> Scaled {
        Scaled(self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 2) as usize])
    }

    /// §702
    pub fn set_obj_xform_depth(&mut self, p: i32, v: Scaled) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 2) as usize] = v.0;
    }

    /// This field holds pointer to the corresponding box.
    ///
    /// §702
    pub fn obj_xform_box(&self, p: i32) -> Pointer {
        Pointer(self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 3) as usize])
    }

    /// This field holds pointer to the corresponding box.
    ///
    /// §702
    pub fn set_obj_xform_box(&mut self, p: i32, v: Pointer) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 3) as usize] = v.0;
    }

    /// Additional xform attributes.
    ///
    /// §702
    pub fn obj_xform_attr(&self, p: i32) -> Pointer {
        Pointer(self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 4) as usize])
    }

    /// Additional xform attributes.
    ///
    /// §702
    pub fn set_obj_xform_attr(&mut self, p: i32, v: Pointer) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 4) as usize] = v.0;
    }

    /// Additional xform Resources.
    ///
    /// §702
    pub fn obj_xform_resources(&self, p: i32) -> Pointer {
        Pointer(self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 5) as usize])
    }

    /// Additional xform Resources.
    ///
    /// §702
    pub fn set_obj_xform_resources(&mut self, p: i32, v: Pointer) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 5) as usize] = v.0;
    }

    /// §702
    pub fn obj_ximage_width(&self, p: i32) -> Scaled {
        Scaled(self.pdf_memory.pdf_mem[self.pdf_objects.obj_aux(p) as usize])
    }

    /// §702
    pub fn set_obj_ximage_width(&mut self, p: i32, v: Scaled) {
        self.pdf_memory.pdf_mem[self.pdf_objects.obj_aux(p) as usize] = v.0;
    }

    /// §702
    pub fn obj_ximage_height(&self, p: i32) -> Scaled {
        Scaled(self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 1) as usize])
    }

    /// §702
    pub fn set_obj_ximage_height(&mut self, p: i32, v: Scaled) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 1) as usize] = v.0;
    }

    /// §702
    pub fn obj_ximage_depth(&self, p: i32) -> Scaled {
        Scaled(self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 2) as usize])
    }

    /// §702
    pub fn set_obj_ximage_depth(&mut self, p: i32, v: Scaled) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 2) as usize] = v.0;
    }

    /// Additional ximage attributes.
    ///
    /// §702
    pub fn obj_ximage_attr(&self, p: i32) -> Pointer {
        Pointer(self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 3) as usize])
    }

    /// Additional ximage attributes.
    ///
    /// §702
    pub fn set_obj_ximage_attr(&mut self, p: i32, v: Pointer) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 3) as usize] = v.0;
    }

    /// Pointer to image data.
    ///
    /// §702
    pub fn obj_ximage_data(&self, p: i32) -> i32 {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 4) as usize]
    }

    /// Pointer to image data.
    ///
    /// §702
    pub fn set_obj_ximage_data(&mut self, p: i32, v: i32) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 4) as usize] = v;
    }

    /// §702
    pub fn obj_outline_title(&self, p: i32) -> i32 {
        self.pdf_memory.pdf_mem[self.pdf_objects.obj_aux(p) as usize]
    }

    /// §702
    pub fn set_obj_outline_title(&mut self, p: i32, v: i32) {
        self.pdf_memory.pdf_mem[self.pdf_objects.obj_aux(p) as usize] = v;
    }

    /// §702
    pub fn obj_outline_parent(&self, p: i32) -> i32 {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 1) as usize]
    }

    /// §702
    pub fn set_obj_outline_parent(&mut self, p: i32, v: i32) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 1) as usize] = v;
    }

    /// §702
    pub fn obj_outline_prev(&self, p: i32) -> i32 {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 2) as usize]
    }

    /// §702
    pub fn set_obj_outline_prev(&mut self, p: i32, v: i32) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 2) as usize] = v;
    }

    /// §702
    pub fn obj_outline_next(&self, p: i32) -> i32 {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 3) as usize]
    }

    /// §702
    pub fn set_obj_outline_next(&mut self, p: i32, v: i32) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 3) as usize] = v;
    }

    /// §702
    pub fn obj_outline_first(&self, p: i32) -> i32 {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 4) as usize]
    }

    /// §702
    pub fn set_obj_outline_first(&mut self, p: i32, v: i32) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 4) as usize] = v;
    }

    /// §702
    pub fn obj_outline_last(&self, p: i32) -> i32 {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 5) as usize]
    }

    /// §702
    pub fn set_obj_outline_last(&mut self, p: i32, v: i32) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 5) as usize] = v;
    }

    /// Object number of action.
    ///
    /// §702
    pub fn obj_outline_action_objnum(&self, p: i32) -> i32 {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 6) as usize]
    }

    /// Object number of action.
    ///
    /// §702
    pub fn set_obj_outline_action_objnum(&mut self, p: i32, v: i32) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 6) as usize] = v;
    }

    /// Types of destinations.
    ///
    /// §702
    pub fn obj_outline_attr(&self, p: i32) -> Pointer {
        Pointer(self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 7) as usize])
    }

    /// Types of destinations.
    ///
    /// §702
    pub fn set_obj_outline_attr(&mut self, p: i32, v: Pointer) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 7) as usize] = v.0;
    }

    /// §702
    pub fn obj_bead_rect(&self, p: i32) -> i32 {
        self.pdf_memory.pdf_mem[self.pdf_objects.obj_aux(p) as usize]
    }

    /// §702
    pub fn set_obj_bead_rect(&mut self, p: i32, v: i32) {
        self.pdf_memory.pdf_mem[self.pdf_objects.obj_aux(p) as usize] = v;
    }

    /// §702
    pub fn obj_bead_page(&self, p: i32) -> i32 {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 1) as usize]
    }

    /// §702
    pub fn set_obj_bead_page(&mut self, p: i32, v: i32) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 1) as usize] = v;
    }

    /// §702
    pub fn obj_bead_next(&self, p: i32) -> i32 {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 2) as usize]
    }

    /// §702
    pub fn set_obj_bead_next(&mut self, p: i32, v: i32) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 2) as usize] = v;
    }

    /// §702
    pub fn obj_bead_prev(&self, p: i32) -> i32 {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 3) as usize]
    }

    /// §702
    pub fn set_obj_bead_prev(&mut self, p: i32, v: i32) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 3) as usize] = v;
    }

    /// §702
    pub fn obj_bead_attr(&self, p: i32) -> i32 {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 4) as usize]
    }

    /// §702
    pub fn set_obj_bead_attr(&mut self, p: i32, v: i32) {
        self.pdf_memory.pdf_mem[(self.pdf_objects.obj_aux(p) + 4) as usize] = v;
    }

    /// Here we implement subroutines for work with objects and related things.
    /// Some of them are used in former parts too, so we need to declare them
    /// forward.
    ///
    /// §705
    pub fn append_dest_name(&mut self, mut s: StrNumber, mut n: i32) {
        let mut a: i32 = 0;
        if self.extensions.pdf_dest_names_ptr == SUP_DEST_NAMES_SIZE {
            self.overflow(StrNumber(1054), self.extensions.dest_names_size);
        }
        if self.extensions.pdf_dest_names_ptr == self.extensions.dest_names_size {
            a = self.extensions.dest_names_size / 5;
            if self.extensions.dest_names_size < SUP_DEST_NAMES_SIZE - a {
                self.extensions.dest_names_size += a;
            } else {
                self.extensions.dest_names_size = SUP_DEST_NAMES_SIZE;
            };
            self.extensions.dest_names = resized(
                take(&mut self.extensions.dest_names),
                (self.extensions.dest_names_size + 1) as usize,
            );
        }
        self
            .extensions
            .dest_names[self.extensions.pdf_dest_names_ptr as usize]
            .objname = s;
        self.extensions.dest_names[self.extensions.pdf_dest_names_ptr as usize].objnum = n;
        self.extensions.pdf_dest_names_ptr += 1;
    }

    /// Create an object with type `t` and identifier `i`.
    ///
    /// §705
    pub fn pdf_create_obj(&mut self, mut t: i32, mut i: i32) {
        let mut a: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        if self.pdf_objects.sys_obj_ptr == SUP_OBJ_TAB_SIZE {
            self.overflow(StrNumber(1055), self.pdf_objects.obj_tab_size);
        }
        if self.pdf_objects.sys_obj_ptr == self.pdf_objects.obj_tab_size {
            a = self.pdf_objects.obj_tab_size / 5;
            if self.pdf_objects.obj_tab_size < SUP_OBJ_TAB_SIZE - a {
                self.pdf_objects.obj_tab_size += a;
            } else {
                self.pdf_objects.obj_tab_size = SUP_OBJ_TAB_SIZE;
            };
            self.pdf_objects.obj_tab = resized(
                take(&mut self.pdf_objects.obj_tab),
                (self.pdf_objects.obj_tab_size + 1) as usize,
            );
        }
        self.pdf_objects.sys_obj_ptr += 1;
        self.pdf_objects.obj_ptr = self.pdf_objects.sys_obj_ptr;
        self.pdf_objects.set_obj_info(self.pdf_objects.obj_ptr, i);
        self.pdf_objects.set_obj_offset(self.pdf_objects.obj_ptr, -2);
        self.pdf_objects.set_obj_aux(self.pdf_objects.obj_ptr, 0);
        self.avl_put_obj(self.pdf_objects.obj_ptr, t);
        if t == 1 {
            p = self.pdf_objects.head_tab[(t - 1) as usize];
            if p == 0 || self.pdf_objects.obj_info(p) < i {
                self.pdf_objects.set_obj_link(self.pdf_objects.obj_ptr, p);
                self.pdf_objects.head_tab[(t - 1) as usize] = self.pdf_objects.obj_ptr;
            } else {
                'l30: while p != 0 {
                    if self.pdf_objects.obj_info(p) < i {
                        break 'l30;
                    }
                    q = p;
                    p = self.pdf_objects.obj_link(p);
                }
                self.pdf_objects.set_obj_link(q, self.pdf_objects.obj_ptr);
                self.pdf_objects.set_obj_link(self.pdf_objects.obj_ptr, p);
            };
        } else if t != 0 {
            self.pdf_objects
                .set_obj_link(
                    self.pdf_objects.obj_ptr,
                    self.pdf_objects.head_tab[(t - 1) as usize],
                );
            self.pdf_objects.head_tab[(t - 1) as usize] = self.pdf_objects.obj_ptr;
            if t == 5 && i < 0 {
                self.append_dest_name(
                    StrNumber(-self.pdf_objects.obj_info(self.pdf_objects.obj_ptr)),
                    self.pdf_objects.obj_ptr,
                );
            }
        }
    }

    /// Create a new object and return its number.
    ///
    /// §705
    pub fn pdf_new_objnum(&mut self) -> i32 {
        let mut ret: i32 = 0;
        self.pdf_create_obj(0, 0);
        ret = self.pdf_objects.obj_ptr;
        ret
    }

    /// Create new `/ObjStm` object if required, and set up cross reference info.
    ///
    /// §705
    pub fn pdf_os_prepare_obj(&mut self, mut i: i32, mut pdf_os_level: i32) {
        self.pdf_output
            .pdf_os_switch(
                pdf_os_level > 0
                    && self.pdf_output.fixed_pdf_objcompresslevel >= pdf_os_level,
            );
        if self.pdf_output.pdf_os_mode {
            if self.pdf_output.pdf_os_cur_objnum == 0 {
                self.pdf_output.pdf_os_cur_objnum = self.pdf_new_objnum();
                self.pdf_objects.obj_ptr -= 1;
                self.pdf_output.pdf_os_cntr += 1;
                self.pdf_output.pdf_os_objidx = Pointer(0);
                self.pdf_output.pdf_ptr = 0;
            } else {
                self.pdf_output.pdf_os_objidx += 1;
            };
            self.pdf_objects.set_obj_os_idx(i, self.pdf_output.pdf_os_objidx.0);
            self.pdf_objects.set_obj_offset(i, self.pdf_output.pdf_os_cur_objnum);
            self.pdf_output.pdf_os_objnum[self.pdf_output.pdf_os_objidx.index()] = i;
            self.pdf_output.pdf_os_objoff[self.pdf_output.pdf_os_objidx.index()] = self
                .pdf_output
                .pdf_ptr;
        } else {
            self.pdf_objects.set_obj_offset(i, self.pdf_output.pdf_offset());
            self.pdf_objects.set_obj_os_idx(i, -1);
        };
    }

    /// Begin a PDF object.
    ///
    /// §705
    pub fn pdf_begin_obj(&mut self, mut i: i32, mut pdf_os_level: i32) {
        self.check_pdfversion();
        self.pdf_os_prepare_obj(i, pdf_os_level);
        if !self.pdf_output.pdf_os_mode {
            self.pdf_print_int(i);
            self.pdf_print(StrNumber(1056));
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
                self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
            } else if !self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush();
            }
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = 10;
            self.pdf_output.pdf_ptr += 1;
        } else if self.equivalents.pdf_compress_level() == 0 {
            self.pdf_print(StrNumber(1057));
            self.pdf_print_int(i);
            self.pdf_print(StrNumber(1056));
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
                self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
            } else if !self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush();
            }
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = 10;
            self.pdf_output.pdf_ptr += 1;
        }
    }

    /// Begin a new PDF object.
    ///
    /// §705
    pub fn pdf_new_obj(&mut self, mut t: i32, mut i: i32, mut pdf_os: i32) {
        self.pdf_create_obj(t, i);
        self.pdf_begin_obj(self.pdf_objects.obj_ptr, pdf_os);
    }

    /// End a PDF object.
    ///
    /// §705
    pub fn pdf_end_obj(&mut self) {
        if self.pdf_output.pdf_os_mode {
            if self.pdf_output.pdf_os_objidx.0 == PDF_OS_MAX_OBJS - 1 {
                self.pdf_os_write_objstream();
            }
        } else {
            self.pdf_print(StrNumber(1058));
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
                self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
            } else if !self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush();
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
    }

    /// Begin a PDF dictionary object.
    ///
    /// §705
    pub fn pdf_begin_dict(&mut self, mut i: i32, mut pdf_os_level: i32) {
        self.check_pdfversion();
        self.pdf_os_prepare_obj(i, pdf_os_level);
        if !self.pdf_output.pdf_os_mode {
            self.pdf_print_int(i);
            self.pdf_print(StrNumber(1056));
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
                self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
            } else if !self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush();
            }
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = 10;
            self.pdf_output.pdf_ptr += 1;
        } else if self.equivalents.pdf_compress_level() == 0 {
            self.pdf_print(StrNumber(1057));
            self.pdf_print_int(i);
            self.pdf_print(StrNumber(1056));
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
                self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
            } else if !self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush();
            }
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = 10;
            self.pdf_output.pdf_ptr += 1;
        }
        self.pdf_print(StrNumber(1059));
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush();
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
    }

    /// Begin a new PDF dictionary object.
    ///
    /// §705
    pub fn pdf_new_dict(&mut self, mut t: i32, mut i: i32, mut pdf_os: i32) {
        self.pdf_create_obj(t, i);
        self.pdf_begin_dict(self.pdf_objects.obj_ptr, pdf_os);
    }

    /// End a PDF dictionary object.
    ///
    /// §705
    pub fn pdf_end_dict(&mut self) {
        if self.pdf_output.pdf_os_mode {
            self.pdf_print(StrNumber(1011));
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
                self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
            } else if !self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush();
            }
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = 10;
            self.pdf_output.pdf_ptr += 1;
            if self.pdf_output.pdf_os_objidx.0 == PDF_OS_MAX_OBJS - 1 {
                self.pdf_os_write_objstream();
            }
        } else {
            self.pdf_print(StrNumber(1011));
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
                self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
            } else if !self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush();
            }
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = 10;
            self.pdf_output.pdf_ptr += 1;
            self.pdf_print(StrNumber(1058));
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
                self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
            } else if !self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush();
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
    }

    /// Write out an accumulated object stream.
    /// First the object number and byte offset pairs are generated
    /// and appended to the ready buffered object stream.
    /// By this the value of `/First` can be calculated.
    /// Then a new `/ObjStm` object is generated, and everything is
    /// copied to the PDF output buffer, where also compression is done.
    /// When calling this procedure, [`pdf_os_mode`] must be `true`.
    ///
    /// §706
    ///
    /// [`pdf_os_mode`]: field@crate::pdf::output::PdfOutput::pdf_os_mode
    pub fn pdf_os_write_objstream(&mut self) {
        let mut i: Pointer = Pointer(0);
        let mut j: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        if self.pdf_output.pdf_os_cur_objnum == 0 {
            return;
        }
        p = Pointer(self.pdf_output.pdf_ptr);
        i = Pointer(0);
        j = Pointer(0);
        while i <= self.pdf_output.pdf_os_objidx {
            self.pdf_print_int(self.pdf_output.pdf_os_objnum[i.index()]);
            self.pdf_print(StrNumber(32));
            self.pdf_print_int(self.pdf_output.pdf_os_objoff[i.index()]);
            if j == 9 {
                if self.pdf_output.pdf_os_mode
                    && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
                {
                    self.pdf_os_get_os_buf(1);
                } else if !self.pdf_output.pdf_os_mode
                    && 1 > self.pdf_output.pdf_buf_size
                {
                    self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
                } else if !self.pdf_output.pdf_os_mode
                    && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
                {
                    self.pdf_flush();
                }
                ({
                    if self.pdf_output.pdf_buf == 0 {
                        &mut self.pdf_output.pdf_op_buf
                    } else {
                        &mut self.pdf_output.pdf_os_buf
                    }
                })[self.pdf_output.pdf_ptr as usize] = 10;
                self.pdf_output.pdf_ptr += 1;
                j = Pointer(0);
            } else {
                self.pdf_print(StrNumber(32));
                j += 1;
            };
            i += 1;
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[(self.pdf_output.pdf_ptr - 1) as usize] = 10;
        q = Pointer(self.pdf_output.pdf_ptr);
        self.pdf_begin_dict(self.pdf_output.pdf_os_cur_objnum, 0);
        self.pdf_print(StrNumber(1060));
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush();
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_print(StrNumber(1061));
        self.pdf_print_int((self.pdf_output.pdf_os_objidx + 1).0);
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush();
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_print(StrNumber(1062));
        self.pdf_print_int(q - p);
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush();
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_begin_stream();
        if self.pdf_output.pdf_os_mode
            && q - p + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_os_get_os_buf(q - p);
        } else if !self.pdf_output.pdf_os_mode && q - p > self.pdf_output.pdf_buf_size {
            self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
        } else if !self.pdf_output.pdf_os_mode
            && q - p + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush();
        }
        i = p;
        while i < q {
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = self.pdf_output.pdf_os_buf[i.index()]
                as i32 as u8;
            self.pdf_output.pdf_ptr += 1;
            i += 1;
        }
        i = Pointer(0);
        while i < p {
            q = i + self.pdf_output.pdf_buf_size;
            if q > p {
                q = p;
            }
            if self.pdf_output.pdf_os_mode
                && q - i + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_os_get_os_buf(q - i);
            } else if !self.pdf_output.pdf_os_mode
                && q - i > self.pdf_output.pdf_buf_size
            {
                self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
            } else if !self.pdf_output.pdf_os_mode
                && q - i + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush();
            }
            while i < q {
                ({
                    if self.pdf_output.pdf_buf == 0 {
                        &mut self.pdf_output.pdf_op_buf
                    } else {
                        &mut self.pdf_output.pdf_os_buf
                    }
                })[self.pdf_output.pdf_ptr as usize] = self
                    .pdf_output
                    .pdf_os_buf[i.index()] as i32 as u8;
                self.pdf_output.pdf_ptr += 1;
                i += 1;
            }
        }
        self.pdf_end_stream();
        self.pdf_output.pdf_os_cur_objnum = 0;
    }

    /// Appends a pointer with info `i` to the end of linked list with head `p`.
    ///
    /// §707
    pub fn append_ptr(&mut self, mut p: Pointer, mut i: i32) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        ret = p;
        q = self.memory.avail;
        if q == 0 {
            q = self.get_avail();
        } else {
            self.memory.avail = self.memory.link(q);
            self.memory.set_link(q, Pointer(0));
            self.memory.dyn_used += 1;
        };
        self.memory.set_info(q, i);
        self.memory.set_link(q, Pointer(0));
        if p == 0 {
            ret = q;
            return ret;
        }
        while self.memory.link(p) != 0 {
            p = self.memory.link(p);
        }
        self.memory.set_link(p, q);
        ret
    }

    /// Print out an integer with fixed width; used for outputting cross-reference table.
    ///
    /// Subroutines to print out various PDF objects:
    ///
    /// §709
    pub fn pdf_print_fw_int(&mut self, mut n: i32, mut w: i32) {
        let mut k: i32 = 0;
        k = 0;
        loop {
            self.printer.dig[k as usize] = (n % 10) as u8;
            n = n / 10;
            k += 1;
            if k == w {
                break;
            }
        };
        if self.pdf_output.pdf_os_mode
            && k + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_os_get_os_buf(k);
        } else if !self.pdf_output.pdf_os_mode && k > self.pdf_output.pdf_buf_size {
            self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
        } else if !self.pdf_output.pdf_os_mode
            && k + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush();
        }
        while k > 0 {
            k -= 1;
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = (48
                + self.printer.dig[k as usize] as i32) as u8;
            self.pdf_output.pdf_ptr += 1;
        }
    }

    /// Print out an integer as a number of bytes; used for outputting `/XRef` cross-reference stream.
    ///
    /// §709
    pub fn pdf_out_bytes(&mut self, mut n: i32, mut w: i32) {
        let mut k: i32 = 0;
        let mut byte: [i32; 8] = zero();
        k = 0;
        loop {
            byte[k as usize] = n % 256;
            n = n / 256;
            k += 1;
            if k == w {
                break;
            }
        };
        if self.pdf_output.pdf_os_mode
            && k + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_os_get_os_buf(k);
        } else if !self.pdf_output.pdf_os_mode && k > self.pdf_output.pdf_buf_size {
            self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
        } else if !self.pdf_output.pdf_os_mode
            && k + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush();
        }
        while k > 0 {
            k -= 1;
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = byte[k as usize] as u8;
            self.pdf_output.pdf_ptr += 1;
        }
    }

    /// Print out an entry in dictionary with integer value to PDF buffer.
    ///
    /// §709
    pub fn pdf_int_entry(&mut self, mut s: StrNumber, mut v: i32) {
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush();
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 47;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_print(s);
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush();
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 32;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_print_int(v);
    }

    /// §709
    pub fn pdf_int_entry_ln(&mut self, mut s: StrNumber, mut v: i32) {
        self.pdf_int_entry(s, v);
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush();
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
    }

    /// Print out an indirect entry in dictionary.
    ///
    /// §709
    pub fn pdf_indirect(&mut self, mut s: StrNumber, mut o: i32) {
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush();
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 47;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_print(s);
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush();
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 32;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_print_int(o);
        self.pdf_print(StrNumber(1063));
    }

    /// §709
    pub fn pdf_indirect_ln(&mut self, mut s: StrNumber, mut o: i32) {
        self.pdf_indirect(s, o);
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush();
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
    }

    /// Print out `s` as string in PDF output.
    ///
    /// §709
    pub fn pdf_print_str(&mut self, mut s: StrNumber) {
        let mut i: PoolPointer = PoolPointer(0);
        let mut j: PoolPointer = PoolPointer(0);
        let mut is_hex_string: bool = false;
        'l30: {
            i = self.strings.str_start[s.index()];
            j = i + self.strings.length(s) - 1;
            if i > j {
                self.pdf_print(StrNumber(1064));
                return;
            }
            if self.strings.str_pool[i.index()] as i32 == (b'(') as i32
                && self.strings.str_pool[j.index()] as i32 == (b')') as i32
            {
                self.pdf_print(s);
                return;
            }
            is_hex_string = false;
            if self.strings.str_pool[i.index()] as i32 != (b'<') as i32
                || self.strings.str_pool[j.index()] as i32 != (b'>') as i32
                || odd(self.strings.length(s))
            {
                break 'l30;
            }
            i += 1;
            j -= 1;
            while i < j {
                if (self.strings.str_pool[i.index()] as i32 >= (b'0') as i32
                    && self.strings.str_pool[i.index()] as i32 <= (b'9') as i32
                    || self.strings.str_pool[i.index()] as i32 >= (b'A') as i32
                        && self.strings.str_pool[i.index()] as i32 <= (b'F') as i32
                    || self.strings.str_pool[i.index()] as i32 >= (b'a') as i32
                        && self.strings.str_pool[i.index()] as i32 <= (b'f') as i32)
                    && (self.strings.str_pool[(i + 1).index()] as i32 >= (b'0') as i32
                        && self.strings.str_pool[(i + 1).index()] as i32 <= (b'9') as i32
                        || self.strings.str_pool[(i + 1).index()] as i32 >= (b'A') as i32
                            && self.strings.str_pool[(i + 1).index()] as i32
                                <= (b'F') as i32
                        || self.strings.str_pool[(i + 1).index()] as i32 >= (b'a') as i32
                            && self.strings.str_pool[(i + 1).index()] as i32
                                <= (b'f') as i32)
                {
                    i += 2;
                } else {
                    break 'l30;
                };
            }
            is_hex_string = true;
        };
        if is_hex_string {
            self.pdf_print(s);
        } else {
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
                self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
            } else if !self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush();
            }
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = 40;
            self.pdf_output.pdf_ptr += 1;
            self.pdf_print(s);
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
                self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
            } else if !self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_flush();
            }
            ({
                if self.pdf_output.pdf_buf == 0 {
                    &mut self.pdf_output.pdf_op_buf
                } else {
                    &mut self.pdf_output.pdf_os_buf
                }
            })[self.pdf_output.pdf_ptr as usize] = 41;
            self.pdf_output.pdf_ptr += 1;
        };
    }

    /// Print out `s` as string in PDF output.
    ///
    /// §709
    pub fn pdf_print_str_ln(&mut self, mut s: StrNumber) {
        self.pdf_print_str(s);
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush();
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
    }

    /// Print out an entry in dictionary with string value to PDF buffer.
    ///
    /// §709
    pub fn pdf_str_entry(&mut self, mut s: StrNumber, mut v: StrNumber) {
        if v == 0 {
            return;
        }
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush();
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 47;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_print(s);
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush();
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 32;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_print_str(v);
    }

    /// §709
    pub fn pdf_str_entry_ln(&mut self, mut s: StrNumber, mut v: StrNumber) {
        if v == 0 {
            return;
        }
        self.pdf_str_entry(s, v);
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
            self.overflow(StrNumber(994), PDF_OP_BUF_SIZE);
        } else if !self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush();
        }
        ({
            if self.pdf_output.pdf_buf == 0 {
                &mut self.pdf_output.pdf_op_buf
            } else {
                &mut self.pdf_output.pdf_os_buf
            }
        })[self.pdf_output.pdf_ptr as usize] = 10;
        self.pdf_output.pdf_ptr += 1;
    }
}
