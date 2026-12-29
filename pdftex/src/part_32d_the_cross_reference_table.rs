//! Part 32d: The cross-reference table
//!
//! # §701
//!
//! The cross-reference table `obj_tab` is an
//! array of `obj_tab_size` of `obj_entry`. Each entry contains five integer fields
//! and represents an object in PDF file whose object number is the index of this
//! entry in `obj_tab`.  Objects in `obj_tab` maybe linked into list; objects in
//! such a linked list have the same type.
//!
//! # §702
//!
//! The first field contains information representing identifier of this object.
//! It is usually a number for most of object types, but it may be a string number
//! for named destination or named thread.
//!
//! The second field of `obj_entry` contains link to the next
//! object in `obj_tab` if this object is linked in a list.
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
use super::*;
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
impl Tex {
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
    /// §702
    pub fn pdf_left(&self, p: i32) -> i32 {
        self.mem[(p + 1) as usize].int()
    }
    /// §702
    pub fn set_pdf_left(&mut self, p: i32, v: i32) {
        self.mem[(p + 1) as usize].set_int(v);
    }
    /// §702
    pub fn pdf_top(&self, p: i32) -> i32 {
        self.mem[(p + 2) as usize].int()
    }
    /// §702
    pub fn set_pdf_top(&mut self, p: i32, v: i32) {
        self.mem[(p + 2) as usize].set_int(v);
    }
    /// §702
    pub fn pdf_right(&self, p: i32) -> i32 {
        self.mem[(p + 3) as usize].int()
    }
    /// §702
    pub fn set_pdf_right(&mut self, p: i32, v: i32) {
        self.mem[(p + 3) as usize].set_int(v);
    }
    /// Dimension of destinations/threads/annotations (in whatsit node).
    ///
    /// §702
    pub fn pdf_bottom(&self, p: i32) -> i32 {
        self.mem[(p + 4) as usize].int()
    }
    /// Dimension of destinations/threads/annotations (in whatsit node).
    ///
    /// §702
    pub fn set_pdf_bottom(&mut self, p: i32, v: i32) {
        self.mem[(p + 4) as usize].set_int(v);
    }
    /// §702
    pub fn pdf_width(&self, p: i32) -> i32 {
        self.mem[(p + 1) as usize].int()
    }
    /// §702
    pub fn set_pdf_width(&mut self, p: i32, v: i32) {
        self.mem[(p + 1) as usize].set_int(v);
    }
    /// §702
    pub fn pdf_height(&self, p: i32) -> i32 {
        self.mem[(p + 2) as usize].int()
    }
    /// §702
    pub fn set_pdf_height(&mut self, p: i32, v: i32) {
        self.mem[(p + 2) as usize].set_int(v);
    }
    /// Data structure for `\pdfliteral`.
    ///
    /// §702
    pub fn pdf_depth(&self, p: i32) -> i32 {
        self.mem[(p + 3) as usize].int()
    }
    /// Data structure for `\pdfliteral`.
    ///
    /// §702
    pub fn set_pdf_depth(&mut self, p: i32, v: i32) {
        self.mem[(p + 3) as usize].set_int(v);
    }
    /// Data.
    ///
    /// §702
    pub fn pdf_literal_data(&self, p: i32) -> i32 {
        self.link(p + 1)
    }
    /// Data.
    ///
    /// §702
    pub fn set_pdf_literal_data(&mut self, p: i32, v: i32) {
        self.set_link(p + 1, v);
    }
    /// Mode of resetting the text matrix while writing data to the page stream.
    ///
    /// §702
    pub fn pdf_literal_mode(&self, p: i32) -> i32 {
        self.info(p + 1)
    }
    /// Mode of resetting the text matrix while writing data to the page stream.
    ///
    /// §702
    pub fn set_pdf_literal_mode(&mut self, p: i32, v: i32) {
        self.set_info(p + 1, v);
    }
    /// Stack number.
    ///
    /// §702
    pub fn pdf_colorstack_stack(&self, p: i32) -> i32 {
        self.link(p + 1)
    }
    /// Stack number.
    ///
    /// §702
    pub fn set_pdf_colorstack_stack(&mut self, p: i32, v: i32) {
        self.set_link(p + 1, v);
    }
    /// Command: set, push, pop, current.
    ///
    /// §702
    pub fn pdf_colorstack_cmd(&self, p: i32) -> i32 {
        self.info(p + 1)
    }
    /// Command: set, push, pop, current.
    ///
    /// §702
    pub fn set_pdf_colorstack_cmd(&mut self, p: i32, v: i32) {
        self.set_info(p + 1, v);
    }
    /// Data.
    ///
    /// §702
    pub fn pdf_colorstack_data(&self, p: i32) -> i32 {
        self.link(p + 2)
    }
    /// Data.
    ///
    /// §702
    pub fn set_pdf_colorstack_data(&mut self, p: i32, v: i32) {
        self.set_link(p + 2, v);
    }
    /// Data.
    ///
    /// §702
    pub fn pdf_setmatrix_data(&self, p: i32) -> i32 {
        self.link(p + 1)
    }
    /// Data.
    ///
    /// §702
    pub fn set_pdf_setmatrix_data(&mut self, p: i32, v: i32) {
        self.set_link(p + 1, v);
    }
    /// Number of the raw object.
    ///
    /// §702
    pub fn pdf_obj_objnum(&self, p: i32) -> i32 {
        self.info(p + 1)
    }
    /// Number of the raw object.
    ///
    /// §702
    pub fn set_pdf_obj_objnum(&mut self, p: i32, v: i32) {
        self.set_info(p + 1, v);
    }
    /// Object data.
    ///
    /// §702
    pub fn obj_obj_data(&self, p: i32) -> i32 {
        self.pdf_mem[self.obj_aux(p) as usize]
    }
    /// Object data.
    ///
    /// §702
    pub fn set_obj_obj_data(&mut self, p: i32, v: i32) {
        self.pdf_mem[self.obj_aux(p) as usize] = v;
    }
    /// Will this object be written as a stream instead of a dictionary?
    ///
    /// §702
    pub fn obj_obj_is_stream(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 1) as usize]
    }
    /// Will this object be written as a stream instead of a dictionary?
    ///
    /// §702
    pub fn set_obj_obj_is_stream(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 1) as usize] = v;
    }
    /// Additional object attributes for streams.
    ///
    /// §702
    pub fn obj_obj_stream_attr(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 2) as usize]
    }
    /// Additional object attributes for streams.
    ///
    /// §702
    pub fn set_obj_obj_stream_attr(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 2) as usize] = v;
    }
    /// Data should be read from an external file?
    ///
    /// §702
    pub fn obj_obj_is_file(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 3) as usize]
    }
    /// Data should be read from an external file?
    ///
    /// §702
    pub fn set_obj_obj_is_file(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 3) as usize] = v;
    }
    /// Object number.
    ///
    /// §702
    pub fn pdf_xform_objnum(&self, p: i32) -> i32 {
        self.info(p + 4)
    }
    /// Object number.
    ///
    /// §702
    pub fn set_pdf_xform_objnum(&mut self, p: i32, v: i32) {
        self.set_info(p + 4, v);
    }
    /// §702
    pub fn obj_xform_width(&self, p: i32) -> i32 {
        self.pdf_mem[self.obj_aux(p) as usize]
    }
    /// §702
    pub fn set_obj_xform_width(&mut self, p: i32, v: i32) {
        self.pdf_mem[self.obj_aux(p) as usize] = v;
    }
    /// §702
    pub fn obj_xform_height(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 1) as usize]
    }
    /// §702
    pub fn set_obj_xform_height(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 1) as usize] = v;
    }
    /// §702
    pub fn obj_xform_depth(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 2) as usize]
    }
    /// §702
    pub fn set_obj_xform_depth(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 2) as usize] = v;
    }
    /// This field holds pointer to the corresponding box.
    ///
    /// §702
    pub fn obj_xform_box(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 3) as usize]
    }
    /// This field holds pointer to the corresponding box.
    ///
    /// §702
    pub fn set_obj_xform_box(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 3) as usize] = v;
    }
    /// Additional xform attributes.
    ///
    /// §702
    pub fn obj_xform_attr(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 4) as usize]
    }
    /// Additional xform attributes.
    ///
    /// §702
    pub fn set_obj_xform_attr(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 4) as usize] = v;
    }
    /// Additional xform Resources.
    ///
    /// §702
    pub fn obj_xform_resources(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 5) as usize]
    }
    /// Additional xform Resources.
    ///
    /// §702
    pub fn set_obj_xform_resources(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 5) as usize] = v;
    }
    /// Object number.
    ///
    /// §702
    pub fn pdf_ximage_objnum(&self, p: i32) -> i32 {
        self.info(p + 4)
    }
    /// Object number.
    ///
    /// §702
    pub fn set_pdf_ximage_objnum(&mut self, p: i32, v: i32) {
        self.set_info(p + 4, v);
    }
    /// §702
    pub fn obj_ximage_width(&self, p: i32) -> i32 {
        self.pdf_mem[self.obj_aux(p) as usize]
    }
    /// §702
    pub fn set_obj_ximage_width(&mut self, p: i32, v: i32) {
        self.pdf_mem[self.obj_aux(p) as usize] = v;
    }
    /// §702
    pub fn obj_ximage_height(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 1) as usize]
    }
    /// §702
    pub fn set_obj_ximage_height(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 1) as usize] = v;
    }
    /// §702
    pub fn obj_ximage_depth(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 2) as usize]
    }
    /// §702
    pub fn set_obj_ximage_depth(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 2) as usize] = v;
    }
    /// Additional ximage attributes.
    ///
    /// §702
    pub fn obj_ximage_attr(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 3) as usize]
    }
    /// Additional ximage attributes.
    ///
    /// §702
    pub fn set_obj_ximage_attr(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 3) as usize] = v;
    }
    /// Pointer to image data.
    ///
    /// §702
    pub fn obj_ximage_data(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 4) as usize]
    }
    /// Pointer to image data.
    ///
    /// §702
    pub fn set_obj_ximage_data(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 4) as usize] = v;
    }
    /// Raw data of general annotations.
    ///
    /// §702
    pub fn pdf_annot_data(&self, p: i32) -> i32 {
        self.info(p + 5)
    }
    /// Raw data of general annotations.
    ///
    /// §702
    pub fn set_pdf_annot_data(&mut self, p: i32, v: i32) {
        self.set_info(p + 5, v);
    }
    /// Attributes of link annotations.
    ///
    /// §702
    pub fn pdf_link_attr(&self, p: i32) -> i32 {
        self.info(p + 5)
    }
    /// Attributes of link annotations.
    ///
    /// §702
    pub fn set_pdf_link_attr(&mut self, p: i32, v: i32) {
        self.set_info(p + 5, v);
    }
    /// Pointer to action structure.
    ///
    /// §702
    pub fn pdf_link_action(&self, p: i32) -> i32 {
        self.link(p + 5)
    }
    /// Pointer to action structure.
    ///
    /// §702
    pub fn set_pdf_link_action(&mut self, p: i32, v: i32) {
        self.set_link(p + 5, v);
    }
    /// Object number of corresponding object.
    ///
    /// §702
    pub fn pdf_annot_objnum(&self, p: i32) -> i32 {
        self.mem[(p + 6) as usize].int()
    }
    /// Object number of corresponding object.
    ///
    /// §702
    pub fn set_pdf_annot_objnum(&mut self, p: i32, v: i32) {
        self.mem[(p + 6) as usize].set_int(v);
    }
    /// Object number of corresponding object.
    ///
    /// §702
    pub fn pdf_link_objnum(&self, p: i32) -> i32 {
        self.mem[(p + 6) as usize].int()
    }
    /// Object number of corresponding object.
    ///
    /// §702
    pub fn set_pdf_link_objnum(&mut self, p: i32, v: i32) {
        self.mem[(p + 6) as usize].set_int(v);
    }
    /// File name for external action.
    ///
    /// §702
    pub fn pdf_action_file(&self, p: i32) -> i32 {
        self.info(p + 1)
    }
    /// File name for external action.
    ///
    /// §702
    pub fn set_pdf_action_file(&mut self, p: i32, v: i32) {
        self.set_info(p + 1, v);
    }
    /// Open a new window?
    ///
    /// §702
    pub fn pdf_action_new_window(&self, p: i32) -> i32 {
        self.link(p + 1)
    }
    /// Open a new window?
    ///
    /// §702
    pub fn set_pdf_action_new_window(&mut self, p: i32, v: i32) {
        self.set_link(p + 1, v);
    }
    /// Specification of GoTo page action.
    ///
    /// §702
    pub fn pdf_action_page_tokens(&self, p: i32) -> i32 {
        self.info(p + 2)
    }
    /// Specification of GoTo page action.
    ///
    /// §702
    pub fn set_pdf_action_page_tokens(&mut self, p: i32, v: i32) {
        self.set_info(p + 2, v);
    }
    /// User-defined action string.
    ///
    /// §702
    pub fn pdf_action_user_tokens(&self, p: i32) -> i32 {
        self.info(p + 2)
    }
    /// User-defined action string.
    ///
    /// §702
    pub fn set_pdf_action_user_tokens(&mut self, p: i32, v: i32) {
        self.set_info(p + 2, v);
    }
    /// Counter of references to this action.
    ///
    /// §702
    pub fn pdf_action_refcount(&self, p: i32) -> i32 {
        self.link(p + 2)
    }
    /// Counter of references to this action.
    ///
    /// §702
    pub fn set_pdf_action_refcount(&mut self, p: i32, v: i32) {
        self.set_link(p + 2, v);
    }
    /// Structure destination identifier.
    ///
    /// §702
    pub fn pdf_action_struct_id(&self, p: i32) -> i32 {
        self.link(p + 3)
    }
    /// Structure destination identifier.
    ///
    /// §702
    pub fn set_pdf_action_struct_id(&mut self, p: i32, v: i32) {
        self.set_link(p + 3, v);
    }
    /// §702
    pub fn obj_outline_title(&self, p: i32) -> i32 {
        self.pdf_mem[self.obj_aux(p) as usize]
    }
    /// §702
    pub fn set_obj_outline_title(&mut self, p: i32, v: i32) {
        self.pdf_mem[self.obj_aux(p) as usize] = v;
    }
    /// §702
    pub fn obj_outline_parent(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 1) as usize]
    }
    /// §702
    pub fn set_obj_outline_parent(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 1) as usize] = v;
    }
    /// §702
    pub fn obj_outline_prev(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 2) as usize]
    }
    /// §702
    pub fn set_obj_outline_prev(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 2) as usize] = v;
    }
    /// §702
    pub fn obj_outline_next(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 3) as usize]
    }
    /// §702
    pub fn set_obj_outline_next(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 3) as usize] = v;
    }
    /// §702
    pub fn obj_outline_first(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 4) as usize]
    }
    /// §702
    pub fn set_obj_outline_first(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 4) as usize] = v;
    }
    /// §702
    pub fn obj_outline_last(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 5) as usize]
    }
    /// §702
    pub fn set_obj_outline_last(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 5) as usize] = v;
    }
    /// Object number of action.
    ///
    /// §702
    pub fn obj_outline_action_objnum(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 6) as usize]
    }
    /// Object number of action.
    ///
    /// §702
    pub fn set_obj_outline_action_objnum(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 6) as usize] = v;
    }
    /// Types of destinations.
    ///
    /// §702
    pub fn obj_outline_attr(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 7) as usize]
    }
    /// Types of destinations.
    ///
    /// §702
    pub fn set_obj_outline_attr(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 7) as usize] = v;
    }
    /// Type of destination.
    ///
    /// §702
    pub fn pdf_dest_type(&self, p: i32) -> i32 {
        self.type_(p + 5)
    }
    /// Type of destination.
    ///
    /// §702
    pub fn set_pdf_dest_type(&mut self, p: i32, v: i32) {
        self.set_type(p + 5, v);
    }
    /// Is named identifier?
    ///
    /// §702
    pub fn pdf_dest_named_id(&self, p: i32) -> i32 {
        self.subtype(p + 5)
    }
    /// Is named identifier?
    ///
    /// §702
    pub fn set_pdf_dest_named_id(&mut self, p: i32, v: i32) {
        self.set_subtype(p + 5, v);
    }
    /// Destination identifier.
    ///
    /// §702
    pub fn pdf_dest_id(&self, p: i32) -> i32 {
        self.link(p + 5)
    }
    /// Destination identifier.
    ///
    /// §702
    pub fn set_pdf_dest_id(&mut self, p: i32, v: i32) {
        self.set_link(p + 5, v);
    }
    /// Zoom factor for `destxyz` destination.
    ///
    /// §702
    pub fn pdf_dest_xyz_zoom(&self, p: i32) -> i32 {
        self.info(p + 6)
    }
    /// Zoom factor for `destxyz` destination.
    ///
    /// §702
    pub fn set_pdf_dest_xyz_zoom(&mut self, p: i32, v: i32) {
        self.set_info(p + 6, v);
    }
    /// Object number of corresponding object.
    ///
    /// §702
    pub fn pdf_dest_objnum(&self, p: i32) -> i32 {
        self.link(p + 6)
    }
    /// Object number of corresponding object.
    ///
    /// §702
    pub fn set_pdf_dest_objnum(&mut self, p: i32, v: i32) {
        self.set_link(p + 6, v);
    }
    /// Is a named identifier.
    ///
    /// §702
    pub fn pdf_thread_named_id(&self, p: i32) -> i32 {
        self.subtype(p + 5)
    }
    /// Is a named identifier.
    ///
    /// §702
    pub fn set_pdf_thread_named_id(&mut self, p: i32, v: i32) {
        self.set_subtype(p + 5, v);
    }
    /// Thread identifier.
    ///
    /// §702
    pub fn pdf_thread_id(&self, p: i32) -> i32 {
        self.link(p + 5)
    }
    /// Thread identifier.
    ///
    /// §702
    pub fn set_pdf_thread_id(&mut self, p: i32, v: i32) {
        self.set_link(p + 5, v);
    }
    /// Attributes of thread.
    ///
    /// §702
    pub fn pdf_thread_attr(&self, p: i32) -> i32 {
        self.info(p + 6)
    }
    /// Attributes of thread.
    ///
    /// §702
    pub fn set_pdf_thread_attr(&mut self, p: i32, v: i32) {
        self.set_info(p + 6, v);
    }
    /// §702
    pub fn obj_bead_rect(&self, p: i32) -> i32 {
        self.pdf_mem[self.obj_aux(p) as usize]
    }
    /// §702
    pub fn set_obj_bead_rect(&mut self, p: i32, v: i32) {
        self.pdf_mem[self.obj_aux(p) as usize] = v;
    }
    /// §702
    pub fn obj_bead_page(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 1) as usize]
    }
    /// §702
    pub fn set_obj_bead_page(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 1) as usize] = v;
    }
    /// §702
    pub fn obj_bead_next(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 2) as usize]
    }
    /// §702
    pub fn set_obj_bead_next(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 2) as usize] = v;
    }
    /// §702
    pub fn obj_bead_prev(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 3) as usize]
    }
    /// §702
    pub fn set_obj_bead_prev(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 3) as usize] = v;
    }
    /// §702
    pub fn obj_bead_attr(&self, p: i32) -> i32 {
        self.pdf_mem[(self.obj_aux(p) + 4) as usize]
    }
    /// §702
    pub fn set_obj_bead_attr(&mut self, p: i32, v: i32) {
        self.pdf_mem[(self.obj_aux(p) + 4) as usize] = v;
    }
    /// §702
    pub fn snap_glue_ptr(&self, p: i32) -> i32 {
        self.info(p + 1)
    }
    /// §702
    pub fn set_snap_glue_ptr(&mut self, p: i32, v: i32) {
        self.set_info(p + 1, v);
    }
    /// The amount to skip.
    ///
    /// §702
    pub fn final_skip(&self, p: i32) -> i32 {
        self.mem[(p + 2) as usize].int()
    }
    /// The amount to skip.
    ///
    /// §702
    pub fn set_final_skip(&mut self, p: i32, v: i32) {
        self.mem[(p + 2) as usize].set_int(v);
    }
    /// §702
    pub fn snapy_comp_ratio(&self, p: i32) -> i32 {
        self.mem[(p + 1) as usize].int()
    }
    /// §702
    pub fn set_snapy_comp_ratio(&mut self, p: i32, v: i32) {
        self.mem[(p + 1) as usize].set_int(v);
    }
    /// Here we implement subroutines for work with objects and related things.
    /// Some of them are used in former parts too, so we need to declare them
    /// forward.
    ///
    /// §705
    pub fn append_dest_name(&mut self, mut s: i32, mut n: i32) {
        let mut a: i32 = 0;
        if self.pdf_dest_names_ptr == SUP_DEST_NAMES_SIZE {
            self.overflow(1054, self.dest_names_size);
        }
        if self.pdf_dest_names_ptr == self.dest_names_size {
            a = self.dest_names_size / 5;
            if self.dest_names_size < SUP_DEST_NAMES_SIZE - a {
                self.dest_names_size += a;
            } else {
                self.dest_names_size = SUP_DEST_NAMES_SIZE;
            };
            self.dest_names = resized(
                take(&mut self.dest_names),
                (self.dest_names_size + 1) as usize,
            );
        }
        self.dest_names[self.pdf_dest_names_ptr as usize].objname = s;
        self.dest_names[self.pdf_dest_names_ptr as usize].objnum = n;
        self.pdf_dest_names_ptr += 1;
    }
    /// Create an object with type `t` and identifier `i`.
    ///
    /// §705
    pub fn pdf_create_obj(&mut self, mut t: i32, mut i: i32) {
        let mut a: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        if self.sys_obj_ptr == SUP_OBJ_TAB_SIZE {
            self.overflow(1055, self.obj_tab_size);
        }
        if self.sys_obj_ptr == self.obj_tab_size {
            a = self.obj_tab_size / 5;
            if self.obj_tab_size < SUP_OBJ_TAB_SIZE - a {
                self.obj_tab_size += a;
            } else {
                self.obj_tab_size = SUP_OBJ_TAB_SIZE;
            };
            self.obj_tab = resized(
                take(&mut self.obj_tab),
                (self.obj_tab_size + 1) as usize,
            );
        }
        self.sys_obj_ptr += 1;
        self.obj_ptr = self.sys_obj_ptr;
        self.set_obj_info(self.obj_ptr, i);
        self.set_obj_offset(self.obj_ptr, -2);
        self.set_obj_aux(self.obj_ptr, 0);
        self.avl_put_obj(self.obj_ptr, t);
        if t == 1 {
            p = self.head_tab[(t - 1) as usize];
            if p == 0 || self.obj_info(p) < i {
                self.set_obj_link(self.obj_ptr, p);
                self.head_tab[(t - 1) as usize] = self.obj_ptr;
            } else {
                'l30: while p != 0 {
                    if self.obj_info(p) < i {
                        break 'l30;
                    }
                    q = p;
                    p = self.obj_link(p);
                }
                self.set_obj_link(q, self.obj_ptr);
                self.set_obj_link(self.obj_ptr, p);
            };
        } else if t != 0 {
            self.set_obj_link(self.obj_ptr, self.head_tab[(t - 1) as usize]);
            self.head_tab[(t - 1) as usize] = self.obj_ptr;
            if t == 5 && i < 0 {
                self.append_dest_name(-self.obj_info(self.obj_ptr), self.obj_ptr);
            }
        }
    }
    /// Create a new object and return its number.
    ///
    /// §705
    pub fn pdf_new_objnum(&mut self) -> i32 {
        let mut ret: i32 = 0;
        self.pdf_create_obj(0, 0);
        ret = self.obj_ptr;
        ret
    }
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
    /// Create new `/ObjStm` object if required, and set up cross reference info.
    ///
    /// §705
    pub fn pdf_os_prepare_obj(&mut self, mut i: i32, mut pdf_os_level: i32) {
        self.pdf_os_switch(
            pdf_os_level > 0 && self.fixed_pdf_objcompresslevel >= pdf_os_level,
        );
        if self.pdf_os_mode {
            if self.pdf_os_cur_objnum == 0 {
                self.pdf_os_cur_objnum = self.pdf_new_objnum();
                self.obj_ptr -= 1;
                self.pdf_os_cntr += 1;
                self.pdf_os_objidx = 0;
                self.pdf_ptr = 0;
            } else {
                self.pdf_os_objidx += 1;
            };
            self.set_obj_os_idx(i, self.pdf_os_objidx);
            self.set_obj_offset(i, self.pdf_os_cur_objnum);
            self.pdf_os_objnum[self.pdf_os_objidx as usize] = i;
            self.pdf_os_objoff[self.pdf_os_objidx as usize] = self.pdf_ptr;
        } else {
            self.set_obj_offset(i, self.pdf_offset());
            self.set_obj_os_idx(i, -1);
        };
    }
    /// Begin a PDF object.
    ///
    /// §705
    pub fn pdf_begin_obj(&mut self, mut i: i32, mut pdf_os_level: i32) {
        self.check_pdfversion();
        self.pdf_os_prepare_obj(i, pdf_os_level);
        if !self.pdf_os_mode {
            self.pdf_print_int(i);
            self.pdf_print(1056);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 10;
            self.pdf_ptr += 1;
        } else if self.pdf_compress_level() == 0 {
            self.pdf_print(1057);
            self.pdf_print_int(i);
            self.pdf_print(1056);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 10;
            self.pdf_ptr += 1;
        }
    }
    /// Begin a new PDF object.
    ///
    /// §705
    pub fn pdf_new_obj(&mut self, mut t: i32, mut i: i32, mut pdf_os: i32) {
        self.pdf_create_obj(t, i);
        self.pdf_begin_obj(self.obj_ptr, pdf_os);
    }
    /// End a PDF object.
    ///
    /// §705
    pub fn pdf_end_obj(&mut self) {
        if self.pdf_os_mode {
            if self.pdf_os_objidx == PDF_OS_MAX_OBJS - 1 {
                self.pdf_os_write_objstream();
            }
        } else {
            self.pdf_print(1058);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 10;
            self.pdf_ptr += 1;
        };
    }
    /// Begin a PDF dictionary object.
    ///
    /// §705
    pub fn pdf_begin_dict(&mut self, mut i: i32, mut pdf_os_level: i32) {
        self.check_pdfversion();
        self.pdf_os_prepare_obj(i, pdf_os_level);
        if !self.pdf_os_mode {
            self.pdf_print_int(i);
            self.pdf_print(1056);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 10;
            self.pdf_ptr += 1;
        } else if self.pdf_compress_level() == 0 {
            self.pdf_print(1057);
            self.pdf_print_int(i);
            self.pdf_print(1056);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 10;
            self.pdf_ptr += 1;
        }
        self.pdf_print(1059);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
    }
    /// Begin a new PDF dictionary object.
    ///
    /// §705
    pub fn pdf_new_dict(&mut self, mut t: i32, mut i: i32, mut pdf_os: i32) {
        self.pdf_create_obj(t, i);
        self.pdf_begin_dict(self.obj_ptr, pdf_os);
    }
    /// End a PDF dictionary object.
    ///
    /// §705
    pub fn pdf_end_dict(&mut self) {
        if self.pdf_os_mode {
            self.pdf_print(1011);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 10;
            self.pdf_ptr += 1;
            if self.pdf_os_objidx == PDF_OS_MAX_OBJS - 1 {
                self.pdf_os_write_objstream();
            }
        } else {
            self.pdf_print(1011);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 10;
            self.pdf_ptr += 1;
            self.pdf_print(1058);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 10;
            self.pdf_ptr += 1;
        };
    }
    /// Write out an accumulated object stream.
    /// First the object number and byte offset pairs are generated
    /// and appended to the ready buffered object stream.
    /// By this the value of `/First` can be calculated.
    /// Then a new `/ObjStm` object is generated, and everything is
    /// copied to the PDF output buffer, where also compression is done.
    /// When calling this procedure, `pdf_os_mode` must be `true`.
    ///
    /// §706
    pub fn pdf_os_write_objstream(&mut self) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        if self.pdf_os_cur_objnum == 0 {
            return;
        }
        p = self.pdf_ptr;
        i = 0;
        j = 0;
        while i <= self.pdf_os_objidx {
            self.pdf_print_int(self.pdf_os_objnum[i as usize]);
            self.pdf_print(32);
            self.pdf_print_int(self.pdf_os_objoff[i as usize]);
            if j == 9 {
                if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_os_get_os_buf(1);
                } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                    self.overflow(994, PDF_OP_BUF_SIZE);
                } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_flush();
                }
                ({
                    if self.pdf_buf == 0 {
                        &mut self.pdf_op_buf
                    } else {
                        &mut self.pdf_os_buf
                    }
                })[self.pdf_ptr as usize] = 10;
                self.pdf_ptr += 1;
                j = 0;
            } else {
                self.pdf_print(32);
                j += 1;
            };
            i += 1;
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[(self.pdf_ptr - 1) as usize] = 10;
        q = self.pdf_ptr;
        self.pdf_begin_dict(self.pdf_os_cur_objnum, 0);
        self.pdf_print(1060);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
        self.pdf_print(1061);
        self.pdf_print_int(self.pdf_os_objidx + 1);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
        self.pdf_print(1062);
        self.pdf_print_int(q - p);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
        self.pdf_begin_stream();
        if self.pdf_os_mode && q - p + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(q - p);
        } else if !self.pdf_os_mode && q - p > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && q - p + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        i = p;
        while i < q {
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = self.pdf_os_buf[i as usize] as i32 as u8;
            self.pdf_ptr += 1;
            i += 1;
        }
        i = 0;
        while i < p {
            q = i + self.pdf_buf_size;
            if q > p {
                q = p;
            }
            if self.pdf_os_mode && q - i + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(q - i);
            } else if !self.pdf_os_mode && q - i > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && q - i + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            while i < q {
                ({
                    if self.pdf_buf == 0 {
                        &mut self.pdf_op_buf
                    } else {
                        &mut self.pdf_os_buf
                    }
                })[self.pdf_ptr as usize] = self.pdf_os_buf[i as usize] as i32 as u8;
                self.pdf_ptr += 1;
                i += 1;
            }
        }
        self.pdf_end_stream();
        self.pdf_os_cur_objnum = 0;
    }
    /// Appends a pointer with info `i` to the end of linked list with head `p`.
    ///
    /// §707
    pub fn append_ptr(&mut self, mut p: i32, mut i: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut q: i32 = 0;
        ret = p;
        q = self.avail;
        if q == 0 {
            q = self.get_avail();
        } else {
            self.avail = self.link(q);
            self.set_link(q, 0);
            self.dyn_used += 1;
        };
        self.set_info(q, i);
        self.set_link(q, 0);
        if p == 0 {
            ret = q;
            return ret;
        }
        while self.link(p) != 0 {
            p = self.link(p);
        }
        self.set_link(p, q);
        ret
    }
    /// Looks up for pointer with info `i` in list `p`.
    ///
    /// §707
    pub fn pdf_lookup_list(&mut self, mut p: i32, mut i: i32) -> i32 {
        let mut ret: i32 = 0;
        ret = 0;
        while p != 0 {
            if self.info(p) == i {
                ret = p;
                return ret;
            }
            p = self.link(p);
        }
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
            self.dig[k as usize] = (n % 10) as u8;
            n = n / 10;
            k += 1;
            if k == w {
                break;
            }
        };
        if self.pdf_os_mode && k + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(k);
        } else if !self.pdf_os_mode && k > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && k + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        while k > 0 {
            k -= 1;
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = (48 + self.dig[k as usize] as i32) as u8;
            self.pdf_ptr += 1;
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
        if self.pdf_os_mode && k + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(k);
        } else if !self.pdf_os_mode && k > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && k + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        while k > 0 {
            k -= 1;
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = byte[k as usize] as u8;
            self.pdf_ptr += 1;
        }
    }
    /// Print out an entry in dictionary with integer value to PDF buffer.
    ///
    /// §709
    pub fn pdf_int_entry(&mut self, mut s: i32, mut v: i32) {
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 47;
        self.pdf_ptr += 1;
        self.pdf_print(s);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 32;
        self.pdf_ptr += 1;
        self.pdf_print_int(v);
    }
    /// §709
    pub fn pdf_int_entry_ln(&mut self, mut s: i32, mut v: i32) {
        self.pdf_int_entry(s, v);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
    }
    /// Print out an indirect entry in dictionary.
    ///
    /// §709
    pub fn pdf_indirect(&mut self, mut s: i32, mut o: i32) {
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 47;
        self.pdf_ptr += 1;
        self.pdf_print(s);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 32;
        self.pdf_ptr += 1;
        self.pdf_print_int(o);
        self.pdf_print(1063);
    }
    /// §709
    pub fn pdf_indirect_ln(&mut self, mut s: i32, mut o: i32) {
        self.pdf_indirect(s, o);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
    }
    /// Print out `s` as string in PDF output.
    ///
    /// §709
    pub fn pdf_print_str(&mut self, mut s: i32) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut is_hex_string: bool = false;
        'l30: {
            i = self.str_start[s as usize];
            j = i + self.length(s) - 1;
            if i > j {
                self.pdf_print(1064);
                return;
            }
            if self.str_pool[i as usize] as i32 == (b'(') as i32
                && self.str_pool[j as usize] as i32 == (b')') as i32
            {
                self.pdf_print(s);
                return;
            }
            is_hex_string = false;
            if self.str_pool[i as usize] as i32 != (b'<') as i32
                || self.str_pool[j as usize] as i32 != (b'>') as i32
                || odd(self.length(s))
            {
                break 'l30;
            }
            i += 1;
            j -= 1;
            while i < j {
                if (self.str_pool[i as usize] as i32 >= (b'0') as i32
                    && self.str_pool[i as usize] as i32 <= (b'9') as i32
                    || self.str_pool[i as usize] as i32 >= (b'A') as i32
                        && self.str_pool[i as usize] as i32 <= (b'F') as i32
                    || self.str_pool[i as usize] as i32 >= (b'a') as i32
                        && self.str_pool[i as usize] as i32 <= (b'f') as i32)
                    && (self.str_pool[(i + 1) as usize] as i32 >= (b'0') as i32
                        && self.str_pool[(i + 1) as usize] as i32 <= (b'9') as i32
                        || self.str_pool[(i + 1) as usize] as i32 >= (b'A') as i32
                            && self.str_pool[(i + 1) as usize] as i32 <= (b'F') as i32
                        || self.str_pool[(i + 1) as usize] as i32 >= (b'a') as i32
                            && self.str_pool[(i + 1) as usize] as i32 <= (b'f') as i32)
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
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 40;
            self.pdf_ptr += 1;
            self.pdf_print(s);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 41;
            self.pdf_ptr += 1;
        };
    }
    /// Print out `s` as string in PDF output.
    ///
    /// §709
    pub fn pdf_print_str_ln(&mut self, mut s: i32) {
        self.pdf_print_str(s);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
    }
    /// Print out an entry in dictionary with string value to PDF buffer.
    ///
    /// §709
    pub fn pdf_str_entry(&mut self, mut s: i32, mut v: i32) {
        if v == 0 {
            return;
        }
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 47;
        self.pdf_ptr += 1;
        self.pdf_print(s);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 32;
        self.pdf_ptr += 1;
        self.pdf_print_str(v);
    }
    /// §709
    pub fn pdf_str_entry_ln(&mut self, mut s: i32, mut v: i32) {
        if v == 0 {
            return;
        }
        self.pdf_str_entry(s, v);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
    }
}
