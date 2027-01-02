//! From `dispatch`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;

pub(crate) const GET_CHAR_FROM_STREAM: Function = Function(1);
pub(crate) const GET_CHAR_FROM_FILE: Function = Function(2);
pub(crate) const GET_CHAR_FROM_GSTRING: Function = Function(3);
pub(crate) const CHAR_CODE_TO_UNICODE_GET_CHAR_FROM_FILE: Function = Function(4);
pub(crate) const READ_FROM_STREAM: Function = Function(5);
pub(crate) const MAP_UTF8: Function = Function(6);
pub(crate) const MAP_UCS2: Function = Function(7);
pub(crate) const COMPARE_INFO: Function = Function(8);
pub(crate) const COMP_STRING_ENTRY: Function = Function(9);
pub(crate) const COMP_FM_ENTRY_TFM: Function = Function(10);
pub(crate) const COMP_FM_ENTRY_PS: Function = Function(11);
pub(crate) const COMP_FF_ENTRY: Function = Function(12);
pub(crate) const DESTROY_FM_ENTRY_TFM: Function = Function(13);
pub(crate) const DESTROY_FM_ENTRY_PS: Function = Function(14);
pub(crate) const DESTROY_FF_ENTRY: Function = Function(15);
pub(crate) const PKPACKEDNUM: Function = Function(16);
pub(crate) const REST: Function = Function(17);
pub(crate) const DESTROY_SFD_ENTRY: Function = Function(18);
pub(crate) const COMP_SFD_ENTRY: Function = Function(19);
pub(crate) const DESTROY_GLYPH_UNICODE_ENTRY: Function = Function(20);
pub(crate) const COMP_GLYPH_UNICODE_ENTRY: Function = Function(21);
pub(crate) const COMP_FE_ENTRY: Function = Function(22);
pub(crate) const DESTROY_FE_ENTRY: Function = Function(23);
pub(crate) const COMP_FD_ENTRY: Function = Function(24);
pub(crate) const COMP_INT_ENTRY: Function = Function(25);
pub(crate) const COMP_FO_ENTRY: Function = Function(26);
pub(crate) const COMP_PAGE_ENTRY: Function = Function(27);
pub(crate) const COMP_SEGMENT_ENTRY: Function = Function(28);
pub(crate) const COMP_FILE_ENTRY: Function = Function(29);
pub(crate) const WARN: Function = Function(30);
pub(crate) const LONGJMP: Function = Function(31);
pub(crate) const COMP_T1_GLYPHS: Function = Function(32);
pub(crate) const DESTROY_TTF_CMAP_ENTRY: Function = Function(33);
pub(crate) const COMP_TTF_CMAP_ENTRY: Function = Function(34);
pub(crate) const PNG_ZALLOC: Function = Function(35);
pub(crate) const PNG_ZFREE: Function = Function(36);
pub(crate) const PNG_DEFAULT_READ_DATA: Function = Function(37);
pub(crate) const PNG_READ_FILTER_ROW_SUB: Function = Function(38);
pub(crate) const PNG_READ_FILTER_ROW_UP: Function = Function(39);
pub(crate) const PNG_READ_FILTER_ROW_AVG: Function = Function(40);
pub(crate) const PNG_READ_FILTER_ROW_PAETH_1BYTE_PIXEL: Function = Function(41);
pub(crate) const PNG_READ_FILTER_ROW_PAETH_MULTIBYTE_PIXEL: Function = Function(42);
pub(crate) const ZCALLOC: Function = Function(43);
pub(crate) const ZCFREE: Function = Function(44);
pub(crate) const AVL_MALLOC: Function = Function(45);
pub(crate) const AVL_FREE: Function = Function(46);
pub(crate) const AVL_XMALLOC: Function = Function(47);
pub(crate) const AVL_XFREE: Function = Function(48);
pub(crate) const DEFLATE_STORED: Function = Function(49);
pub(crate) const DEFLATE_FAST: Function = Function(50);
pub(crate) const DEFLATE_SLOW: Function = Function(51);

impl Tex {
    /// Call the function that a pointer points to.
    pub(crate) fn call_1(&mut self, function: Function, a1: Ptr<Void>) -> i32 {
        match function {
            GET_CHAR_FROM_STREAM => self.getCharFromStream(a1),
            GET_CHAR_FROM_FILE => self.getCharFromFile(a1),
            GET_CHAR_FROM_GSTRING => self.getCharFromGString(a1),
            CHAR_CODE_TO_UNICODE_GET_CHAR_FROM_FILE => self.CharCodeToUnicode_getCharFromFile(a1),
            READ_FROM_STREAM => self.readFromStream(a1),
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
    /// Call the function that a pointer points to.
    pub(crate) fn call_2(&mut self, function: Function, a1: Ptr<Void>, a2: u32, a3: i32, a4: Ptr<i8>) {
        match function {
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
    /// Call the function that a pointer points to.
    pub(crate) fn call_3(&mut self, function: Function, a1: Ptr<LibavlAllocator>, a2: u64) -> Ptr<Void> {
        match function {
            AVL_MALLOC => self.avl_malloc(a1, a2),
            AVL_XMALLOC => self.avl_xmalloc(a1, a2),
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
    /// Call the function that a pointer points to.
    pub(crate) fn call_4(&mut self, function: Function, a1: Ptr<Void>, a2: Ptr<Void>, a3: Ptr<Void>) -> i32 {
        match function {
            COMPARE_INFO => self.compare_info(a1, a2, a3),
            COMP_STRING_ENTRY => self.comp_string_entry(a1, a2, a3),
            COMP_FM_ENTRY_TFM => self.comp_fm_entry_tfm(a1, a2, a3),
            COMP_FM_ENTRY_PS => self.comp_fm_entry_ps(a1, a2, a3),
            COMP_FF_ENTRY => self.comp_ff_entry(a1, a2, a3),
            COMP_SFD_ENTRY => self.comp_sfd_entry(a1, a2, a3),
            COMP_GLYPH_UNICODE_ENTRY => self.comp_glyph_unicode_entry(a1, a2, a3),
            COMP_FE_ENTRY => self.comp_fe_entry(a1, a2, a3),
            COMP_FD_ENTRY => self.comp_fd_entry(a1, a2, a3),
            COMP_INT_ENTRY => self.comp_int_entry(a1, a2, a3),
            COMP_FO_ENTRY => self.comp_fo_entry(a1, a2, a3),
            COMP_PAGE_ENTRY => self.comp_page_entry(a1, a2, a3),
            COMP_SEGMENT_ENTRY => self.comp_segment_entry(a1, a2, a3),
            COMP_FILE_ENTRY => self.comp_file_entry(a1, a2, a3),
            COMP_T1_GLYPHS => self.comp_t1_glyphs(a1, a2, a3),
            COMP_TTF_CMAP_ENTRY => self.comp_ttf_cmap_entry(a1, a2, a3),
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
    /// Call the function that a pointer points to.
    pub(crate) fn call_5(&mut self, function: Function, a1: Ptr<LibavlAllocator>, a2: Ptr<Void>) {
        match function {
            DESTROY_FM_ENTRY_TFM => self.destroy_fm_entry_tfm(a1.cast(), a2),
            DESTROY_FM_ENTRY_PS => self.destroy_fm_entry_ps(a1.cast(), a2),
            DESTROY_FF_ENTRY => self.destroy_ff_entry(a1.cast(), a2),
            DESTROY_SFD_ENTRY => self.destroy_sfd_entry(a1.cast(), a2),
            DESTROY_GLYPH_UNICODE_ENTRY => self.destroy_glyph_unicode_entry(a1.cast(), a2),
            DESTROY_FE_ENTRY => self.destroy_fe_entry(a1.cast(), a2),
            WARN => self.warn(a1.cast(), a2.cast()),
            DESTROY_TTF_CMAP_ENTRY => self.destroy_ttf_cmap_entry(a1.cast(), a2),
            PNG_ZFREE => self.png_zfree(a1.cast(), a2),
            ZCFREE => self.zcfree(a1.cast(), a2),
            AVL_FREE => self.avl_free(a1, a2),
            AVL_XFREE => self.avl_xfree(a1, a2),
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
    /// Call the function that a pointer points to.
    pub(crate) fn call_6(&mut self, function: Function, a1: Ptr<Void>, a2: Ptr<Void>) -> Ptr<Void> {
        match function {
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
    /// Call the function that a pointer points to.
    pub(crate) fn call_7(&mut self, function: Function, a1: Ptr<Void>, a2: Ptr<Void>) {
        match function {
            DESTROY_FM_ENTRY_TFM => self.destroy_fm_entry_tfm(a1, a2),
            DESTROY_FM_ENTRY_PS => self.destroy_fm_entry_ps(a1, a2),
            DESTROY_FF_ENTRY => self.destroy_ff_entry(a1, a2),
            DESTROY_SFD_ENTRY => self.destroy_sfd_entry(a1, a2),
            DESTROY_GLYPH_UNICODE_ENTRY => self.destroy_glyph_unicode_entry(a1, a2),
            DESTROY_FE_ENTRY => self.destroy_fe_entry(a1, a2),
            WARN => self.warn(a1.cast(), a2.cast()),
            DESTROY_TTF_CMAP_ENTRY => self.destroy_ttf_cmap_entry(a1, a2),
            PNG_ZFREE => self.png_zfree(a1, a2),
            ZCFREE => self.zcfree(a1, a2),
            AVL_FREE => self.avl_free(a1.cast(), a2),
            AVL_XFREE => self.avl_xfree(a1.cast(), a2),
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
    /// Call the function that a pointer points to.
    pub(crate) fn call_8(&mut self, function: Function) -> i32 {
        match function {
            PKPACKEDNUM => self.pkpackednum(),
            REST => self.rest(),
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
    /// Call the function that a pointer points to.
    pub(crate) fn call_9(&mut self, function: Function, a1: Ptr<PngStructDef>, a2: Ptr<i8>) {
        match function {
            DESTROY_FM_ENTRY_TFM => self.destroy_fm_entry_tfm(a1.cast(), a2.cast()),
            DESTROY_FM_ENTRY_PS => self.destroy_fm_entry_ps(a1.cast(), a2.cast()),
            DESTROY_FF_ENTRY => self.destroy_ff_entry(a1.cast(), a2.cast()),
            DESTROY_SFD_ENTRY => self.destroy_sfd_entry(a1.cast(), a2.cast()),
            DESTROY_GLYPH_UNICODE_ENTRY => self.destroy_glyph_unicode_entry(a1.cast(), a2.cast()),
            DESTROY_FE_ENTRY => self.destroy_fe_entry(a1.cast(), a2.cast()),
            WARN => self.warn(a1, a2),
            DESTROY_TTF_CMAP_ENTRY => self.destroy_ttf_cmap_entry(a1.cast(), a2.cast()),
            PNG_ZFREE => self.png_zfree(a1.cast(), a2.cast()),
            ZCFREE => self.zcfree(a1.cast(), a2.cast()),
            AVL_FREE => self.avl_free(a1.cast(), a2.cast()),
            AVL_XFREE => self.avl_xfree(a1.cast(), a2.cast()),
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
    /// Call the function that a pointer points to.
    pub(crate) fn call_10(&mut self, function: Function, a1: Ptr<JmpBufTag>, a2: i32) {
        match function {
            LONGJMP => self.longjmp(a1, a2),
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
    /// Call the function that a pointer points to.
    pub(crate) fn call_11(&mut self, function: Function, a1: Ptr<PngStructDef>, a2: u64) -> Ptr<Void> {
        match function {
            AVL_MALLOC => self.avl_malloc(a1.cast(), a2),
            AVL_XMALLOC => self.avl_xmalloc(a1.cast(), a2),
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
    /// Call the function that a pointer points to.
    pub(crate) fn call_12(&mut self, function: Function, a1: Ptr<PngStructDef>, a2: Ptr<Void>) {
        match function {
            DESTROY_FM_ENTRY_TFM => self.destroy_fm_entry_tfm(a1.cast(), a2),
            DESTROY_FM_ENTRY_PS => self.destroy_fm_entry_ps(a1.cast(), a2),
            DESTROY_FF_ENTRY => self.destroy_ff_entry(a1.cast(), a2),
            DESTROY_SFD_ENTRY => self.destroy_sfd_entry(a1.cast(), a2),
            DESTROY_GLYPH_UNICODE_ENTRY => self.destroy_glyph_unicode_entry(a1.cast(), a2),
            DESTROY_FE_ENTRY => self.destroy_fe_entry(a1.cast(), a2),
            WARN => self.warn(a1, a2.cast()),
            DESTROY_TTF_CMAP_ENTRY => self.destroy_ttf_cmap_entry(a1.cast(), a2),
            PNG_ZFREE => self.png_zfree(a1.cast(), a2),
            ZCFREE => self.zcfree(a1.cast(), a2),
            AVL_FREE => self.avl_free(a1.cast(), a2),
            AVL_XFREE => self.avl_xfree(a1.cast(), a2),
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
    /// Call the function that a pointer points to.
    pub(crate) fn call_13(&mut self, function: Function, a1: Ptr<PngStructDef>, a2: u32, a3: i32) {
        match function {
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
    /// Call the function that a pointer points to.
    pub(crate) fn call_14(&mut self, function: Function, a1: Ptr<PngStructDef>, a2: Ptr<u8>, a3: u64) {
        match function {
            PNG_DEFAULT_READ_DATA => self.png_default_read_data(a1, a2, a3),
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
    /// Call the function that a pointer points to.
    pub(crate) fn call_15(&mut self, function: Function, a1: Ptr<PngStructDef>, a2: Ptr<PngRowInfoStruct>, a3: Ptr<u8>) {
        match function {
            PNG_READ_FILTER_ROW_SUB => self.png_read_filter_row_sub(a1.cast(), a2.cast(), a3),
            PNG_READ_FILTER_ROW_UP => self.png_read_filter_row_up(a1.cast(), a2.cast(), a3),
            PNG_READ_FILTER_ROW_AVG => self.png_read_filter_row_avg(a1.cast(), a2.cast(), a3),
            PNG_READ_FILTER_ROW_PAETH_1BYTE_PIXEL => self.png_read_filter_row_paeth_1byte_pixel(a1.cast(), a2.cast(), a3),
            PNG_READ_FILTER_ROW_PAETH_MULTIBYTE_PIXEL => self.png_read_filter_row_paeth_multibyte_pixel(a1.cast(), a2.cast(), a3),
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
    /// Call the function that a pointer points to.
    pub(crate) fn call_16(&mut self, function: Function, a1: Ptr<PngStructDef>, a2: Ptr<PngUnknownChunkT>) -> i32 {
        match function {
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
    /// Call the function that a pointer points to.
    pub(crate) fn call_17(&mut self, function: Function, a1: Ptr<PngRowInfoStruct>, a2: Ptr<u8>, a3: Ptr<u8>) {
        match function {
            PNG_READ_FILTER_ROW_SUB => self.png_read_filter_row_sub(a1, a2, a3),
            PNG_READ_FILTER_ROW_UP => self.png_read_filter_row_up(a1, a2, a3),
            PNG_READ_FILTER_ROW_AVG => self.png_read_filter_row_avg(a1, a2, a3),
            PNG_READ_FILTER_ROW_PAETH_1BYTE_PIXEL => self.png_read_filter_row_paeth_1byte_pixel(a1, a2, a3),
            PNG_READ_FILTER_ROW_PAETH_MULTIBYTE_PIXEL => self.png_read_filter_row_paeth_multibyte_pixel(a1, a2, a3),
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
    /// Call the function that a pointer points to.
    pub(crate) fn call_18(&mut self, function: Function, a1: Ptr<Void>, a2: u32, a3: u32) -> Ptr<Void> {
        match function {
            PNG_ZALLOC => self.png_zalloc(a1, a2, a3),
            ZCALLOC => self.zcalloc(a1, a2, a3),
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
    /// Call the function that a pointer points to.
    pub(crate) fn call_19(&mut self, function: Function, a1: Ptr<InternalState>, a2: i32) -> u32 {
        match function {
            DEFLATE_STORED => self.deflate_stored(a1, a2),
            DEFLATE_FAST => self.deflate_fast(a1, a2),
            DEFLATE_SLOW => self.deflate_slow(a1, a2),
            _ => panic!("a call through a pointer to no function of this type"),
        }
    }
}
