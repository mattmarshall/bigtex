//! From [`state`].
//!
//! [`state`]: crate::input::Input::state

use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::dispatch::*;

/// What the C keeps from one call to the next.
pub struct CState {
    pub memory: Memory,
    /// From `pdftoepdf`.
    pub inObjList: Ptr<InObj>,
    /// From `pdftoepdf`.
    pub encodingList: Ptr<UsedEncoding>,
    /// From `pdftoepdf`.
    pub isInit: i32,
    /// From `pdftoepdf`.
    pub pdfDocuments: Ptr<Ptr<PdfDocument>>,
    /// From `pdftoepdf`.
    pub xref: Ptr<XRef>,
    /// From `FoFiEncodings`.
    pub fofiType1StandardEncoding: Ptr<Ptr<i8>>,
    /// From `FoFiEncodings`.
    pub fofiType1ExpertEncoding: Ptr<Ptr<i8>>,
    /// From `FoFiEncodings`.
    pub fofiType1CStdStrings: Ptr<Ptr<i8>>,
    /// From `FoFiEncodings`.
    pub fofiType1CISOAdobeCharset: Ptr<u16>,
    /// From `FoFiEncodings`.
    pub fofiType1CExpertCharset: Ptr<u16>,
    /// From `FoFiEncodings`.
    pub fofiType1CExpertSubsetCharset: Ptr<u16>,
    /// From `FoFiTrueType`.
    pub macGlyphNames: Ptr<Ptr<i8>>,
    /// From `GString`.
    pub formatStrings: Ptr<Ptr<i8>>,
    /// From `BuiltinFontTables`.
    pub builtinFonts: Ptr<BuiltinFont>,
    /// From `BuiltinFontTables`.
    pub builtinFontSubst: Ptr<Ptr<BuiltinFont>>,
    /// From `BuiltinFontTables`.
    pub courierWidthsTab: Ptr<BuiltinFontWidth>,
    /// From `BuiltinFontTables`.
    pub courierBoldWidthsTab: Ptr<BuiltinFontWidth>,
    /// From `BuiltinFontTables`.
    pub courierBoldObliqueWidthsTab: Ptr<BuiltinFontWidth>,
    /// From `BuiltinFontTables`.
    pub courierObliqueWidthsTab: Ptr<BuiltinFontWidth>,
    /// From `BuiltinFontTables`.
    pub helveticaWidthsTab: Ptr<BuiltinFontWidth>,
    /// From `BuiltinFontTables`.
    pub helveticaBoldWidthsTab: Ptr<BuiltinFontWidth>,
    /// From `BuiltinFontTables`.
    pub helveticaBoldObliqueWidthsTab: Ptr<BuiltinFontWidth>,
    /// From `BuiltinFontTables`.
    pub helveticaObliqueWidthsTab: Ptr<BuiltinFontWidth>,
    /// From `BuiltinFontTables`.
    pub symbolWidthsTab: Ptr<BuiltinFontWidth>,
    /// From `BuiltinFontTables`.
    pub timesBoldWidthsTab: Ptr<BuiltinFontWidth>,
    /// From `BuiltinFontTables`.
    pub timesBoldItalicWidthsTab: Ptr<BuiltinFontWidth>,
    /// From `BuiltinFontTables`.
    pub timesItalicWidthsTab: Ptr<BuiltinFontWidth>,
    /// From `BuiltinFontTables`.
    pub timesRomanWidthsTab: Ptr<BuiltinFontWidth>,
    /// From `BuiltinFontTables`.
    pub zapfDingbatsWidthsTab: Ptr<BuiltinFontWidth>,
    /// From `CharCodeToUnicode`.
    pub hexCharVals: Ptr<i32>,
    /// From `Decrypt`.
    pub passwordPad: Ptr<u8>,
    /// From `Decrypt`.
    pub sbox: Ptr<u8>,
    /// From `Decrypt`.
    pub invSbox: Ptr<u8>,
    /// From `Decrypt`.
    pub rcon: Ptr<u32>,
    /// From `Decrypt`.
    pub sha256K: Ptr<u32>,
    /// From `Decrypt`.
    pub sha512K: Ptr<u64>,
    /// From `Error`.
    pub errorCategoryNames: Ptr<Ptr<i8>>,
    /// From `Error`.
    pub errorCbk: Function,
    /// From `Error`.
    pub errorCbkData: Ptr<Void>,
    /// From `FontEncodingTables`.
    pub macRomanEncoding: Ptr<Ptr<i8>>,
    /// From `FontEncodingTables`.
    pub macExpertEncoding: Ptr<Ptr<i8>>,
    /// From `FontEncodingTables`.
    pub winAnsiEncoding: Ptr<Ptr<i8>>,
    /// From `FontEncodingTables`.
    pub standardEncoding: Ptr<Ptr<i8>>,
    /// From `FontEncodingTables`.
    pub symbolEncoding: Ptr<Ptr<i8>>,
    /// From `FontEncodingTables`.
    pub zapfDingbatsEncoding: Ptr<Ptr<i8>>,
    /// From `GfxFont`.
    pub base14FontMap: Ptr<Base14FontMapEntry>,
    /// From `GlobalParams`.
    pub globalParams: Ptr<GlobalParams>,
    /// From `GlobalParams`.
    pub GlobalParams_defaultTextEncoding: Ptr<i8>,
    /// From `GlobalParams`.
    pub nameToUnicodeTab: Ptr<NameToUnicodeTab>,
    /// From `GlobalParams`.
    pub latin1UnicodeMapRanges: Ptr<UnicodeMapRange>,
    /// From `GlobalParams`.
    pub ascii7UnicodeMapRanges: Ptr<UnicodeMapRange>,
    /// From `GlobalParams`.
    pub symbolUnicodeMapRanges: Ptr<UnicodeMapRange>,
    /// From `GlobalParams`.
    pub zapfDingbatsUnicodeMapRanges: Ptr<UnicodeMapRange>,
    /// From `JArithmeticDecoder`.
    pub JArithmeticDecoder_qeTab: Ptr<u32>,
    /// From `JArithmeticDecoder`.
    pub JArithmeticDecoder_nmpsTab: Ptr<i32>,
    /// From `JArithmeticDecoder`.
    pub JArithmeticDecoder_nlpsTab: Ptr<i32>,
    /// From `JArithmeticDecoder`.
    pub JArithmeticDecoder_switchTab: Ptr<i32>,
    /// From `JBIG2Stream`.
    pub twoDimTab1: Ptr<CCITTCode>,
    /// From `JBIG2Stream`.
    pub whiteTab1: Ptr<CCITTCode>,
    /// From `JBIG2Stream`.
    pub whiteTab2: Ptr<CCITTCode>,
    /// From `JBIG2Stream`.
    pub blackTab1: Ptr<CCITTCode>,
    /// From `JBIG2Stream`.
    pub blackTab2: Ptr<CCITTCode>,
    /// From `JBIG2Stream`.
    pub blackTab3: Ptr<CCITTCode>,
    /// From `JBIG2Stream`.
    pub contextSize: Ptr<i32>,
    /// From `JBIG2Stream`.
    pub refContextSize: Ptr<i32>,
    /// From `JBIG2Stream`.
    pub huffTableA: Ptr<JBIG2HuffmanTable>,
    /// From `JBIG2Stream`.
    pub huffTableB: Ptr<JBIG2HuffmanTable>,
    /// From `JBIG2Stream`.
    pub huffTableC: Ptr<JBIG2HuffmanTable>,
    /// From `JBIG2Stream`.
    pub huffTableD: Ptr<JBIG2HuffmanTable>,
    /// From `JBIG2Stream`.
    pub huffTableE: Ptr<JBIG2HuffmanTable>,
    /// From `JBIG2Stream`.
    pub huffTableF: Ptr<JBIG2HuffmanTable>,
    /// From `JBIG2Stream`.
    pub huffTableG: Ptr<JBIG2HuffmanTable>,
    /// From `JBIG2Stream`.
    pub huffTableH: Ptr<JBIG2HuffmanTable>,
    /// From `JBIG2Stream`.
    pub huffTableI: Ptr<JBIG2HuffmanTable>,
    /// From `JBIG2Stream`.
    pub huffTableJ: Ptr<JBIG2HuffmanTable>,
    /// From `JBIG2Stream`.
    pub huffTableK: Ptr<JBIG2HuffmanTable>,
    /// From `JBIG2Stream`.
    pub huffTableL: Ptr<JBIG2HuffmanTable>,
    /// From `JBIG2Stream`.
    pub huffTableM: Ptr<JBIG2HuffmanTable>,
    /// From `JBIG2Stream`.
    pub huffTableN: Ptr<JBIG2HuffmanTable>,
    /// From `JBIG2Stream`.
    pub huffTableO: Ptr<JBIG2HuffmanTable>,
    /// From `JPXStream`.
    pub sigPropContext: Ptr<[[[u32; 3]; 5]; 3]>,
    /// From `JPXStream`.
    pub signContext: Ptr<[[u32; 2]; 5]>,
    /// From `Lexer`.
    pub specialChars: Ptr<i8>,
    /// From `Object`.
    pub objTypeNames: Ptr<Ptr<i8>>,
    /// From `PDFDocEncoding`.
    pub pdfDocEncoding: Ptr<u32>,
    /// From `PSTokenizer`.
    pub PSTokenizer_specialChars: Ptr<i8>,
    /// From `Stream`.
    pub FlateStream_codeLenCodeMap: Ptr<i32>,
    /// From `Stream`.
    pub FlateStream_lengthDecode: Ptr<FlateDecode>,
    /// From `Stream`.
    pub FlateStream_distDecode: Ptr<FlateDecode>,
    /// From `Stream`.
    pub FlateStream_fixedLitCodeTab: Ptr<FlateHuffmanTab>,
    /// From `Stream`.
    pub FlateStream_fixedDistCodeTab: Ptr<FlateHuffmanTab>,
    /// From `Stream`.
    pub Stream_twoDimTab1: Ptr<CCITTCode>,
    /// From `Stream`.
    pub Stream_whiteTab1: Ptr<CCITTCode>,
    /// From `Stream`.
    pub Stream_whiteTab2: Ptr<CCITTCode>,
    /// From `Stream`.
    pub Stream_blackTab1: Ptr<CCITTCode>,
    /// From `Stream`.
    pub Stream_blackTab2: Ptr<CCITTCode>,
    /// From `Stream`.
    pub Stream_blackTab3: Ptr<CCITTCode>,
    /// From `Stream`.
    pub idctScaleMat: Ptr<i32>,
    /// From `Stream`.
    pub dctClipData: Ptr<u8>,
    /// From `Stream`.
    pub dctZigZag: Ptr<i32>,
    /// From `Stream`.
    pub flateFixedLitCodeTabCodes: Ptr<FlateCode>,
    /// From `Stream`.
    pub flateFixedDistCodeTabCodes: Ptr<FlateCode>,
    /// From `Zoox`.
    pub nameStartChar: Ptr<i8>,
    /// From `Zoox`.
    pub nameChar: Ptr<i8>,
    /// From `avl`.
    pub avl_allocator_default: Ptr<LibavlAllocator>,
    /// From `avlstuff`.
    pub PdfObjTree: Ptr<Ptr<AvlTable>>,
    /// From `avlstuff`.
    pub avl_xallocator: Ptr<LibavlAllocator>,
    /// From `mapfile`.
    pub fm_file: Ptr<Ptr<IoFile>>,
    /// From `mapfile`.
    pub mitem: Ptr<Mitem>,
    /// From `mapfile`.
    pub nontfm: Ptr<i8>,
    /// From `mapfile`.
    pub tfm_tree: Ptr<AvlTable>,
    /// From `mapfile`.
    pub ps_tree: Ptr<AvlTable>,
    /// From `mapfile`.
    pub ff_tree: Ptr<AvlTable>,
    /// From `mapfile`.
    pub encname_tree: Ptr<AvlTable>,
    /// From `pkin`.
    pub inputbyte: i32,
    /// From `pkin`.
    pub flagbyte: i32,
    /// From `pkin`.
    pub bitweight: i32,
    /// From `pkin`.
    pub dynf: i32,
    /// From `pkin`.
    pub repeatcount: i32,
    /// From `pkin`.
    pub realfunc: Function,
    /// From `pkin`.
    pub pk_remainder: i64,
    /// From `pkin`.
    pub gpower: Ptr<i32>,
    /// From `subfont`.
    pub sfd_tree: Ptr<AvlTable>,
    /// From `subfont`.
    pub sfd_file: Ptr<Ptr<IoFile>>,
    /// From `subfont`.
    pub sfd_line: Ptr<i8>,
    /// From `tounicode`.
    pub glyph_unicode_tree: Ptr<AvlTable>,
    /// From `utils`.
    pub cur_file_name: Ptr<i8>,
    /// From `utils`.
    pub last_tex_string: i32,
    /// From `utils`.
    pub print_buf: Ptr<i8>,
    /// From `utils`.
    pub job_id_string: Ptr<i8>,
    /// From `utils`.
    pub last_ptr_index: u64,
    /// From `utils`.
    pub fb_ptr: Ptr<i8>,
    /// From `utils`.
    pub fb_array: Ptr<i8>,
    /// From `utils`.
    pub fb_limit: u64,
    /// From `utils`.
    pub char_array: Ptr<i8>,
    /// From `utils`.
    pub sub_match_count: i32,
    /// From `utils`.
    pub pmatch: Ptr<RegmatchT>,
    /// From `utils`.
    pub match_string: Ptr<i8>,
    /// From `utils`.
    pub last_match_succeeded: i32,
    /// From `utils`.
    pub page_mode: i32,
    /// From `utils`.
    pub colstacks: Ptr<ColstackType>,
    /// From `utils`.
    pub colstacks_size: i32,
    /// From `utils`.
    pub colstacks_used: i32,
    /// From `utils`.
    pub matrix_stack: Ptr<MatrixEntry>,
    /// From `utils`.
    pub matrix_stack_size: i32,
    /// From `utils`.
    pub matrix_stack_used: i32,
    /// From `utils`.
    pub pos_stack: Ptr<PosEntry>,
    /// From `utils`.
    pub pos_stack_size: i32,
    /// From `utils`.
    pub pos_stack_used: i32,
    /// From `utils`.
    pub ret_llx: Ptr<i32>,
    /// From `utils`.
    pub ret_lly: Ptr<i32>,
    /// From `utils`.
    pub ret_urx: i32,
    /// From `utils`.
    pub ret_ury: i32,
    /// From `utils`.
    pub last_llx: i32,
    /// From `utils`.
    pub last_lly: i32,
    /// From `utils`.
    pub last_urx: i32,
    /// From `utils`.
    pub last_ury: i32,
    /// From `vfpacket`.
    pub packet_ptr: Ptr<PacketEntry>,
    /// From `vfpacket`.
    pub packet_array: Ptr<PacketEntry>,
    /// From `vfpacket`.
    pub packet_limit: u64,
    /// From `vfpacket`.
    pub vf_ptr: Ptr<VfEntry>,
    /// From `vfpacket`.
    pub vf_array: Ptr<VfEntry>,
    /// From `vfpacket`.
    pub vf_limit: u64,
    /// From `vfpacket`.
    pub packet_data_ptr: Ptr<i8>,
    /// From `writeenc`.
    pub fe_tree: Ptr<AvlTable>,
    /// From `writefont`.
    pub writefont_font_key: Ptr<KeyEntry>,
    /// From `writefont`.
    pub fo_tree: Ptr<AvlTable>,
    /// From `writefont`.
    pub fd_tree: Ptr<AvlTable>,
    /// From `writeimg`.
    pub image_ptr: Ptr<ImageEntry>,
    /// From `writeimg`.
    pub image_array: Ptr<ImageEntry>,
    /// From `writeimg`.
    pub image_limit: Ptr<i32>,
    /// From `writeimg`.
    pub epdf_width: f32,
    /// From `writeimg`.
    pub epdf_height: f32,
    /// From `writeimg`.
    pub epdf_orig_x: f32,
    /// From `writeimg`.
    pub epdf_orig_y: f32,
    /// From `writeimg`.
    pub epdf_rotate: f32,
    /// From `writeimg`.
    pub epdf_selected_page: i32,
    /// From `writeimg`.
    pub epdf_num_pages: i32,
    /// From `writeimg`.
    pub epdf_page_box: i32,
    /// From `writeimg`.
    pub epdf_doc: Ptr<Void>,
    /// From `writeimg`.
    pub epdf_has_page_group: i32,
    /// From `writejbig2`.
    pub file_tree: Ptr<AvlTable>,
    /// From `writepng`.
    pub transparent_page_group: i32,
    /// From `writepng`.
    pub last_png_needs_page_group: i32,
    /// From `writepng`.
    pub transparent_page_group_was_written: i32,
    /// From `writet1`.
    pub writet1_font_key: Ptr<KeyEntry>,
    /// From `writet1`.
    pub standard_glyph_names: Ptr<Ptr<i8>>,
    /// From `writet1`.
    pub t1_length1: i32,
    /// From `writet1`.
    pub t1_length2: i32,
    /// From `writet1`.
    pub t1_length3: i32,
    /// From `writet1`.
    pub t1_save_offset: i32,
    /// From `writet1`.
    pub t1_fontname_offset: i32,
    /// From `writet1`.
    pub fd_cur: Ptr<FdEntry>,
    /// From `writet1`.
    pub charstringname: Ptr<i8>,
    /// From `writet1`.
    pub t1_encoding: u32,
    /// From `writet1`.
    pub t1_dr: u16,
    /// From `writet1`.
    pub t1_er: u16,
    /// From `writet1`.
    pub t1_c1: u16,
    /// From `writet1`.
    pub t1_c2: u16,
    /// From `writet1`.
    pub t1_cslen: u16,
    /// From `writet1`.
    pub t1_lenIV: i16,
    /// From `writet1`.
    pub enc_line: Ptr<i8>,
    /// From `writet1`.
    pub t1_line_ptr: Ptr<i8>,
    /// From `writet1`.
    pub t1_line_array: Ptr<i8>,
    /// From `writet1`.
    pub t1_line_limit: u64,
    /// From `writet1`.
    pub t1_buf_ptr: Ptr<i8>,
    /// From `writet1`.
    pub t1_buf_array: Ptr<i8>,
    /// From `writet1`.
    pub t1_buf_limit: u64,
    /// From `writet1`.
    pub cs_start: i32,
    /// From `writet1`.
    pub cs_tab: Ptr<CsEntry>,
    /// From `writet1`.
    pub cs_ptr: Ptr<CsEntry>,
    /// From `writet1`.
    pub cs_notdef: Ptr<CsEntry>,
    /// From `writet1`.
    pub cs_dict_start: Ptr<i8>,
    /// From `writet1`.
    pub cs_dict_end: Ptr<i8>,
    /// From `writet1`.
    pub cs_count: i32,
    /// From `writet1`.
    pub cs_size: i32,
    /// From `writet1`.
    pub cs_size_pos: i32,
    /// From `writet1`.
    pub subr_tab: Ptr<CsEntry>,
    /// From `writet1`.
    pub subr_array_start: Ptr<i8>,
    /// From `writet1`.
    pub subr_array_end: Ptr<i8>,
    /// From `writet1`.
    pub subr_max: i32,
    /// From `writet1`.
    pub subr_size: i32,
    /// From `writet1`.
    pub subr_size_pos: i32,
    /// From `writet1`.
    pub cs_token_pairs_list: Ptr<[Ptr<i8>; 2]>,
    /// From `writet1`.
    pub cs_token_pair: Ptr<Ptr<i8>>,
    /// From `writet1`.
    pub t1_pfa: i32,
    /// From `writet1`.
    pub t1_cs: i32,
    /// From `writet1`.
    pub t1_scan: i32,
    /// From `writet1`.
    pub t1_eexec_encrypt: i32,
    /// From `writet1`.
    pub t1_synthetic: i32,
    /// From `writet1`.
    pub t1_in_eexec: i32,
    /// From `writet1`.
    pub t1_block_length: i64,
    /// From `writet1`.
    pub last_hexbyte: i32,
    /// From `writet1`.
    pub t1_file: Ptr<IoFile>,
    /// From `writet1`.
    pub enc_file: Ptr<Ptr<IoFile>>,
    /// From `writet1`.
    pub cc_stack: Ptr<i32>,
    /// From `writet1`.
    pub stack_ptr: Ptr<i32>,
    /// From `writet1`.
    pub cc_tab: Ptr<CcEntry>,
    /// From `writet1`.
    pub is_cc_init: i32,
    /// From `writet3`.
    pub writet3_font_key: Ptr<KeyEntry>,
    /// From `writet3`.
    pub t3_line_ptr: Ptr<i8>,
    /// From `writet3`.
    pub t3_line_array: Ptr<i8>,
    /// From `writet3`.
    pub t3_line_limit: u64,
    /// From `writet3`.
    pub t3_file: Ptr<Ptr<IoFile>>,
    /// From `writet3`.
    pub t3_image_used: i32,
    /// From `writet3`.
    pub t3_char_procs: Ptr<i32>,
    /// From `writet3`.
    pub t3_char_widths: Ptr<f32>,
    /// From `writet3`.
    pub t3_glyph_num: i32,
    /// From `writet3`.
    pub t3_font_scale: Ptr<f32>,
    /// From `writet3`.
    pub t3_b0: i32,
    /// From `writet3`.
    pub t3_b1: i32,
    /// From `writet3`.
    pub t3_b2: i32,
    /// From `writet3`.
    pub t3_b3: i32,
    /// From `writet3`.
    pub is_pk_font: i32,
    /// From `writettf`.
    pub ntabs: u16,
    /// From `writettf`.
    pub upem: u16,
    /// From `writettf`.
    pub post_format: u32,
    /// From `writettf`.
    pub loca_format: i16,
    /// From `writettf`.
    pub last_glyf_offset: u32,
    /// From `writettf`.
    pub glyphs_count: u16,
    /// From `writettf`.
    pub new_glyphs_count: u16,
    /// From `writettf`.
    pub nhmtxs: u16,
    /// From `writettf`.
    pub new_ntabs: u16,
    /// From `writettf`.
    pub glyph_tab: Ptr<GlyphEntry>,
    /// From `writettf`.
    pub glyph_index: Ptr<i64>,
    /// From `writettf`.
    pub cmap_tab: Ptr<CmapEntry>,
    /// From `writettf`.
    pub new_cmap_tab: Ptr<CmapEntry>,
    /// From `writettf`.
    pub name_tab: Ptr<NameRecord>,
    /// From `writettf`.
    pub name_record_num: i32,
    /// From `writettf`.
    pub name_buf: Ptr<i8>,
    /// From `writettf`.
    pub name_buf_size: i32,
    /// From `writettf`.
    pub dir_tab: Ptr<DirtabEntry>,
    /// From `writettf`.
    pub glyph_name_buf: Ptr<i8>,
    /// From `writettf`.
    pub checksum: u32,
    /// From `writettf`.
    pub tab_length: u32,
    /// From `writettf`.
    pub tmp_ulong: u32,
    /// From `writettf`.
    pub checkSumAdjustment_offset: u32,
    /// From `writettf`.
    pub ttf_file: Ptr<Ptr<IoFile>>,
    /// From `writettf`.
    pub ttfenc_tab: Ptr<TtfencEntry>,
    /// From `writettf`.
    pub writettf_fd_cur: Ptr<FdEntry>,
    /// From `writettf`.
    pub ttf_cmap_tree: Ptr<AvlTable>,
    /// From `writettf`.
    pub ttf_length: i32,
    /// From `writettf`.
    pub notdef: Ptr<i8>,
    /// From `writettf`.
    pub mac_glyph_names: Ptr<Ptr<i8>>,
    /// From `writettf`.
    pub ambiguous_names: Ptr<Ptr<i8>>,
    /// From `writettf`.
    pub newtabnames: Ptr<Ptr<i8>>,
    /// From `writezip`.
    pub zipbuf: Ptr<i8>,
    /// From `writezip`.
    pub c_stream: Ptr<ZStreamS>,
    /// From `png`.
    pub sRGB_xy: Ptr<PngXy>,
    /// From `png`.
    pub D50_nCIEXYZ: Ptr<u8>,
    /// From `png`.
    pub png_sRGB_checks: Ptr<PngSRGBChecks>,
    /// From `pngerror`.
    pub png_digit: Ptr<i8>,
    /// From `pngtrans`.
    pub onebppswaptable: Ptr<u8>,
    /// From `pngtrans`.
    pub twobppswaptable: Ptr<u8>,
    /// From `pngtrans`.
    pub fourbppswaptable: Ptr<u8>,
    /// From `crc32`.
    pub crc_table: Ptr<u32>,
    /// From `crc32`.
    pub crc_big_table: Ptr<u64>,
    /// From `crc32`.
    pub crc_braid_table: Ptr<[u32; 256]>,
    /// From `crc32`.
    pub crc_braid_big_table: Ptr<[u64; 256]>,
    /// From `deflate`.
    pub configuration_table: Ptr<ConfigS>,
    /// From `trees`.
    pub extra_lbits: Ptr<i32>,
    /// From `trees`.
    pub extra_dbits: Ptr<i32>,
    /// From `trees`.
    pub bl_order: Ptr<u8>,
    /// From `trees`.
    pub static_ltree: Ptr<CtDataS>,
    /// From `trees`.
    pub static_dtree: Ptr<CtDataS>,
    /// From `trees`.
    pub _dist_code: Ptr<u8>,
    /// From `trees`.
    pub _length_code: Ptr<u8>,
    /// From `trees`.
    pub base_length: Ptr<i32>,
    /// From `trees`.
    pub base_dist: Ptr<i32>,
    /// From `trees`.
    pub static_l_desc: Ptr<StaticTreeDescS>,
    /// From `trees`.
    pub static_d_desc: Ptr<StaticTreeDescS>,
    /// From `trees`.
    pub static_bl_desc: Ptr<StaticTreeDescS>,
    /// From `trees`.
    pub extra_blbits: Ptr<i32>,
    /// From `zutil`.
    pub z_errmsg: Ptr<Ptr<i8>>,
    /// From `pdftoepdf`.
    pub write_epdf_pageDictKeys: Ptr<Ptr<i8>>,
    /// From `pdftoepdf`.
    pub convertNumToPDF_precision: i32,
    /// From `pdftoepdf`.
    pub convertNumToPDF_fact: i32,
    /// From `pdftoepdf`.
    pub convertNumToPDF_epsilon: f64,
    /// From `pdftoepdf`.
    pub convertNumToPDF_buf: Ptr<i8>,
    /// From `FoFiType1C`.
    pub FoFiType1C_getOp_nybChars: Ptr<i8>,
    /// From `GString`.
    pub GString_formatInt_vals: Ptr<i8>,
    /// From `GString`.
    pub GString_formatUInt_vals: Ptr<i8>,
    /// From `Stream`.
    pub dctClipInit_initDone: i32,
    /// From `avlstuff`.
    pub avlputobj_pp: Ptr<Ptr<Void>>,
    /// From `avlstuff`.
    pub avlputobj_oe: Ptr<Oentry>,
    /// From `avlstuff`.
    pub avlfindobj_p: Ptr<Oentry>,
    /// From `avlstuff`.
    pub avlfindobj_tmp: Ptr<Oentry>,
    /// From `mapfile`.
    pub dummy_fm_entry_const_fm_entry: Ptr<FmEntry>,
    /// From `mapfile`.
    pub check_std_t1font_std_t1font_names: Ptr<Ptr<i8>>,
    /// From `mapfile`.
    pub check_std_t1font_index: Ptr<i32>,
    /// From `tounicode`.
    pub utf16be_str_buf: Ptr<i8>,
    /// From `tounicode`.
    pub write_tounicode_builtin_suffix: Ptr<i8>,
    /// From `utils`.
    pub make_subset_tag_st_tree: Ptr<AvlTable>,
    /// From `utils`.
    pub makepdftexbanner_pdftexbanner_init: i32,
    /// From `utils`.
    pub getresnameprefix_name_str: Ptr<i8>,
    /// From `utils`.
    pub convertStringToPDFString_pstrbuf: Ptr<i8>,
    /// From `writefont`.
    pub write_fontdescriptor_std_flags: Ptr<i32>,
    /// From `writet1`.
    pub t1_getline_eexec_str: Ptr<i8>,
    /// From `writet1`.
    pub t1_getline_eexec_len: i32,
    /// From `writet1`.
    pub t1_scan_param_lenIV: Ptr<i8>,
    /// From `writet1`.
    pub cs_mark_lastargOtherSubr3: i32,
    /// From `writet1`.
    pub create_t1_glyph_tree_gl_tree: Ptr<AvlTable>,
    /// From `writet3`.
    pub t3_write_glyph_t3_begin_glyph_str: Ptr<i8>,
    /// From `writet3`.
    pub t3_write_glyph_t3_end_glyph_str: Ptr<i8>,
    /// From `writet3`.
    pub writet3_t3_font_scale_str: Ptr<i8>,
    /// From `writettf`.
    pub ttf_copy_encoding_buf: Ptr<i8>,
    /// From `writettf`.
    pub strip_spaces_and_delims_buf: Ptr<i8>,
    /// From `writezip`.
    pub writezip_level_old: i32,
    /// From `png`.
    pub png_colorspace_set_sRGB_sRGB_XYZ: Ptr<PngXyz>,
    /// From `pngerror`.
    pub png_format_number_digits: Ptr<i8>,
    /// From `pngrutil`.
    pub png_combine_row_row_mask: Ptr<[[u32; 6]; 3]>,
    /// From `pngrutil`.
    pub png_combine_row_display_mask: Ptr<[[u32; 3]; 3]>,
    /// From `pngrutil`.
    pub png_do_read_interlace_png_pass_inc: Ptr<u32>,
    /// From `pngrutil`.
    pub png_read_finish_row_png_pass_start: Ptr<u8>,
    /// From `pngrutil`.
    pub png_read_finish_row_png_pass_inc: Ptr<u8>,
    /// From `pngrutil`.
    pub png_read_finish_row_png_pass_ystart: Ptr<u8>,
    /// From `pngrutil`.
    pub png_read_finish_row_png_pass_yinc: Ptr<u8>,
    /// From `pngrutil`.
    pub png_read_start_row_png_pass_start: Ptr<u8>,
    /// From `pngrutil`.
    pub png_read_start_row_png_pass_inc: Ptr<u8>,
    /// From `pngrutil`.
    pub png_read_start_row_png_pass_ystart: Ptr<u8>,
    /// From `pngrutil`.
    pub png_read_start_row_png_pass_yinc: Ptr<u8>,
    /// From `deflate`.
    pub deflateInit2__my_version: Ptr<i8>,
    /// From `inflate`.
    pub fixedtables_lenfix: Ptr<Code>,
    /// From `inflate`.
    pub fixedtables_distfix: Ptr<Code>,
    /// From `inflate`.
    pub inflate_order: Ptr<u16>,
    /// From `inftrees`.
    pub inflate_table_lbase: Ptr<u16>,
    /// From `inftrees`.
    pub inflate_table_lext: Ptr<u16>,
    /// From `inftrees`.
    pub inflate_table_dbase: Ptr<u16>,
    /// From `inftrees`.
    pub inflate_table_dext: Ptr<u16>,
    /// From `md5`.
    pub md5_process_w: Ptr<i32>,
    /// From `md5`.
    pub md5_finish_pad: Ptr<u8>,
}

impl Default for CState {
    fn default() -> Self {
        let mut state = CState {
            memory: Memory::new(TEXTS),
            inObjList: Ptr::null(),
            encodingList: Ptr::null(),
            isInit: 0,
            pdfDocuments: Ptr::null(),
            xref: Ptr::null(),
            fofiType1StandardEncoding: Ptr::null(),
            fofiType1ExpertEncoding: Ptr::null(),
            fofiType1CStdStrings: Ptr::null(),
            fofiType1CISOAdobeCharset: Ptr::null(),
            fofiType1CExpertCharset: Ptr::null(),
            fofiType1CExpertSubsetCharset: Ptr::null(),
            macGlyphNames: Ptr::null(),
            formatStrings: Ptr::null(),
            builtinFonts: Ptr::null(),
            builtinFontSubst: Ptr::null(),
            courierWidthsTab: Ptr::null(),
            courierBoldWidthsTab: Ptr::null(),
            courierBoldObliqueWidthsTab: Ptr::null(),
            courierObliqueWidthsTab: Ptr::null(),
            helveticaWidthsTab: Ptr::null(),
            helveticaBoldWidthsTab: Ptr::null(),
            helveticaBoldObliqueWidthsTab: Ptr::null(),
            helveticaObliqueWidthsTab: Ptr::null(),
            symbolWidthsTab: Ptr::null(),
            timesBoldWidthsTab: Ptr::null(),
            timesBoldItalicWidthsTab: Ptr::null(),
            timesItalicWidthsTab: Ptr::null(),
            timesRomanWidthsTab: Ptr::null(),
            zapfDingbatsWidthsTab: Ptr::null(),
            hexCharVals: Ptr::null(),
            passwordPad: Ptr::null(),
            sbox: Ptr::null(),
            invSbox: Ptr::null(),
            rcon: Ptr::null(),
            sha256K: Ptr::null(),
            sha512K: Ptr::null(),
            errorCategoryNames: Ptr::null(),
            errorCbk: Function::NULL,
            errorCbkData: Ptr::null(),
            macRomanEncoding: Ptr::null(),
            macExpertEncoding: Ptr::null(),
            winAnsiEncoding: Ptr::null(),
            standardEncoding: Ptr::null(),
            symbolEncoding: Ptr::null(),
            zapfDingbatsEncoding: Ptr::null(),
            base14FontMap: Ptr::null(),
            globalParams: Ptr::null(),
            GlobalParams_defaultTextEncoding: Ptr::null(),
            nameToUnicodeTab: Ptr::null(),
            latin1UnicodeMapRanges: Ptr::null(),
            ascii7UnicodeMapRanges: Ptr::null(),
            symbolUnicodeMapRanges: Ptr::null(),
            zapfDingbatsUnicodeMapRanges: Ptr::null(),
            JArithmeticDecoder_qeTab: Ptr::null(),
            JArithmeticDecoder_nmpsTab: Ptr::null(),
            JArithmeticDecoder_nlpsTab: Ptr::null(),
            JArithmeticDecoder_switchTab: Ptr::null(),
            twoDimTab1: Ptr::null(),
            whiteTab1: Ptr::null(),
            whiteTab2: Ptr::null(),
            blackTab1: Ptr::null(),
            blackTab2: Ptr::null(),
            blackTab3: Ptr::null(),
            contextSize: Ptr::null(),
            refContextSize: Ptr::null(),
            huffTableA: Ptr::null(),
            huffTableB: Ptr::null(),
            huffTableC: Ptr::null(),
            huffTableD: Ptr::null(),
            huffTableE: Ptr::null(),
            huffTableF: Ptr::null(),
            huffTableG: Ptr::null(),
            huffTableH: Ptr::null(),
            huffTableI: Ptr::null(),
            huffTableJ: Ptr::null(),
            huffTableK: Ptr::null(),
            huffTableL: Ptr::null(),
            huffTableM: Ptr::null(),
            huffTableN: Ptr::null(),
            huffTableO: Ptr::null(),
            sigPropContext: Ptr::null(),
            signContext: Ptr::null(),
            specialChars: Ptr::null(),
            objTypeNames: Ptr::null(),
            pdfDocEncoding: Ptr::null(),
            PSTokenizer_specialChars: Ptr::null(),
            FlateStream_codeLenCodeMap: Ptr::null(),
            FlateStream_lengthDecode: Ptr::null(),
            FlateStream_distDecode: Ptr::null(),
            FlateStream_fixedLitCodeTab: Ptr::null(),
            FlateStream_fixedDistCodeTab: Ptr::null(),
            Stream_twoDimTab1: Ptr::null(),
            Stream_whiteTab1: Ptr::null(),
            Stream_whiteTab2: Ptr::null(),
            Stream_blackTab1: Ptr::null(),
            Stream_blackTab2: Ptr::null(),
            Stream_blackTab3: Ptr::null(),
            idctScaleMat: Ptr::null(),
            dctClipData: Ptr::null(),
            dctZigZag: Ptr::null(),
            flateFixedLitCodeTabCodes: Ptr::null(),
            flateFixedDistCodeTabCodes: Ptr::null(),
            nameStartChar: Ptr::null(),
            nameChar: Ptr::null(),
            avl_allocator_default: Ptr::null(),
            PdfObjTree: Ptr::null(),
            avl_xallocator: Ptr::null(),
            fm_file: Ptr::null(),
            mitem: Ptr::null(),
            nontfm: Ptr::null(),
            tfm_tree: Ptr::null(),
            ps_tree: Ptr::null(),
            ff_tree: Ptr::null(),
            encname_tree: Ptr::null(),
            inputbyte: 0,
            flagbyte: 0,
            bitweight: 0,
            dynf: 0,
            repeatcount: 0,
            realfunc: Function::NULL,
            pk_remainder: 0,
            gpower: Ptr::null(),
            sfd_tree: Ptr::null(),
            sfd_file: Ptr::null(),
            sfd_line: Ptr::null(),
            glyph_unicode_tree: Ptr::null(),
            cur_file_name: Ptr::null(),
            last_tex_string: 0,
            print_buf: Ptr::null(),
            job_id_string: Ptr::null(),
            last_ptr_index: 0,
            fb_ptr: Ptr::null(),
            fb_array: Ptr::null(),
            fb_limit: 0,
            char_array: Ptr::null(),
            sub_match_count: 0,
            pmatch: Ptr::null(),
            match_string: Ptr::null(),
            last_match_succeeded: 0,
            page_mode: 0,
            colstacks: Ptr::null(),
            colstacks_size: 0,
            colstacks_used: 0,
            matrix_stack: Ptr::null(),
            matrix_stack_size: 0,
            matrix_stack_used: 0,
            pos_stack: Ptr::null(),
            pos_stack_size: 0,
            pos_stack_used: 0,
            ret_llx: Ptr::null(),
            ret_lly: Ptr::null(),
            ret_urx: 0,
            ret_ury: 0,
            last_llx: 0,
            last_lly: 0,
            last_urx: 0,
            last_ury: 0,
            packet_ptr: Ptr::null(),
            packet_array: Ptr::null(),
            packet_limit: 0,
            vf_ptr: Ptr::null(),
            vf_array: Ptr::null(),
            vf_limit: 0,
            packet_data_ptr: Ptr::null(),
            fe_tree: Ptr::null(),
            writefont_font_key: Ptr::null(),
            fo_tree: Ptr::null(),
            fd_tree: Ptr::null(),
            image_ptr: Ptr::null(),
            image_array: Ptr::null(),
            image_limit: Ptr::null(),
            epdf_width: 0.0,
            epdf_height: 0.0,
            epdf_orig_x: 0.0,
            epdf_orig_y: 0.0,
            epdf_rotate: 0.0,
            epdf_selected_page: 0,
            epdf_num_pages: 0,
            epdf_page_box: 0,
            epdf_doc: Ptr::null(),
            epdf_has_page_group: 0,
            file_tree: Ptr::null(),
            transparent_page_group: 0,
            last_png_needs_page_group: 0,
            transparent_page_group_was_written: 0,
            writet1_font_key: Ptr::null(),
            standard_glyph_names: Ptr::null(),
            t1_length1: 0,
            t1_length2: 0,
            t1_length3: 0,
            t1_save_offset: 0,
            t1_fontname_offset: 0,
            fd_cur: Ptr::null(),
            charstringname: Ptr::null(),
            t1_encoding: 0,
            t1_dr: 0,
            t1_er: 0,
            t1_c1: 0,
            t1_c2: 0,
            t1_cslen: 0,
            t1_lenIV: 0,
            enc_line: Ptr::null(),
            t1_line_ptr: Ptr::null(),
            t1_line_array: Ptr::null(),
            t1_line_limit: 0,
            t1_buf_ptr: Ptr::null(),
            t1_buf_array: Ptr::null(),
            t1_buf_limit: 0,
            cs_start: 0,
            cs_tab: Ptr::null(),
            cs_ptr: Ptr::null(),
            cs_notdef: Ptr::null(),
            cs_dict_start: Ptr::null(),
            cs_dict_end: Ptr::null(),
            cs_count: 0,
            cs_size: 0,
            cs_size_pos: 0,
            subr_tab: Ptr::null(),
            subr_array_start: Ptr::null(),
            subr_array_end: Ptr::null(),
            subr_max: 0,
            subr_size: 0,
            subr_size_pos: 0,
            cs_token_pairs_list: Ptr::null(),
            cs_token_pair: Ptr::null(),
            t1_pfa: 0,
            t1_cs: 0,
            t1_scan: 0,
            t1_eexec_encrypt: 0,
            t1_synthetic: 0,
            t1_in_eexec: 0,
            t1_block_length: 0,
            last_hexbyte: 0,
            t1_file: Ptr::null(),
            enc_file: Ptr::null(),
            cc_stack: Ptr::null(),
            stack_ptr: Ptr::null(),
            cc_tab: Ptr::null(),
            is_cc_init: 0,
            writet3_font_key: Ptr::null(),
            t3_line_ptr: Ptr::null(),
            t3_line_array: Ptr::null(),
            t3_line_limit: 0,
            t3_file: Ptr::null(),
            t3_image_used: 0,
            t3_char_procs: Ptr::null(),
            t3_char_widths: Ptr::null(),
            t3_glyph_num: 0,
            t3_font_scale: Ptr::null(),
            t3_b0: 0,
            t3_b1: 0,
            t3_b2: 0,
            t3_b3: 0,
            is_pk_font: 0,
            ntabs: 0,
            upem: 0,
            post_format: 0,
            loca_format: 0,
            last_glyf_offset: 0,
            glyphs_count: 0,
            new_glyphs_count: 0,
            nhmtxs: 0,
            new_ntabs: 0,
            glyph_tab: Ptr::null(),
            glyph_index: Ptr::null(),
            cmap_tab: Ptr::null(),
            new_cmap_tab: Ptr::null(),
            name_tab: Ptr::null(),
            name_record_num: 0,
            name_buf: Ptr::null(),
            name_buf_size: 0,
            dir_tab: Ptr::null(),
            glyph_name_buf: Ptr::null(),
            checksum: 0,
            tab_length: 0,
            tmp_ulong: 0,
            checkSumAdjustment_offset: 0,
            ttf_file: Ptr::null(),
            ttfenc_tab: Ptr::null(),
            writettf_fd_cur: Ptr::null(),
            ttf_cmap_tree: Ptr::null(),
            ttf_length: 0,
            notdef: Ptr::null(),
            mac_glyph_names: Ptr::null(),
            ambiguous_names: Ptr::null(),
            newtabnames: Ptr::null(),
            zipbuf: Ptr::null(),
            c_stream: Ptr::null(),
            sRGB_xy: Ptr::null(),
            D50_nCIEXYZ: Ptr::null(),
            png_sRGB_checks: Ptr::null(),
            png_digit: Ptr::null(),
            onebppswaptable: Ptr::null(),
            twobppswaptable: Ptr::null(),
            fourbppswaptable: Ptr::null(),
            crc_table: Ptr::null(),
            crc_big_table: Ptr::null(),
            crc_braid_table: Ptr::null(),
            crc_braid_big_table: Ptr::null(),
            configuration_table: Ptr::null(),
            extra_lbits: Ptr::null(),
            extra_dbits: Ptr::null(),
            bl_order: Ptr::null(),
            static_ltree: Ptr::null(),
            static_dtree: Ptr::null(),
            _dist_code: Ptr::null(),
            _length_code: Ptr::null(),
            base_length: Ptr::null(),
            base_dist: Ptr::null(),
            static_l_desc: Ptr::null(),
            static_d_desc: Ptr::null(),
            static_bl_desc: Ptr::null(),
            extra_blbits: Ptr::null(),
            z_errmsg: Ptr::null(),
            write_epdf_pageDictKeys: Ptr::null(),
            convertNumToPDF_precision: 0,
            convertNumToPDF_fact: 0,
            convertNumToPDF_epsilon: 0.0,
            convertNumToPDF_buf: Ptr::null(),
            FoFiType1C_getOp_nybChars: Ptr::null(),
            GString_formatInt_vals: Ptr::null(),
            GString_formatUInt_vals: Ptr::null(),
            dctClipInit_initDone: 0,
            avlputobj_pp: Ptr::null(),
            avlputobj_oe: Ptr::null(),
            avlfindobj_p: Ptr::null(),
            avlfindobj_tmp: Ptr::null(),
            dummy_fm_entry_const_fm_entry: Ptr::null(),
            check_std_t1font_std_t1font_names: Ptr::null(),
            check_std_t1font_index: Ptr::null(),
            utf16be_str_buf: Ptr::null(),
            write_tounicode_builtin_suffix: Ptr::null(),
            make_subset_tag_st_tree: Ptr::null(),
            makepdftexbanner_pdftexbanner_init: 0,
            getresnameprefix_name_str: Ptr::null(),
            convertStringToPDFString_pstrbuf: Ptr::null(),
            write_fontdescriptor_std_flags: Ptr::null(),
            t1_getline_eexec_str: Ptr::null(),
            t1_getline_eexec_len: 0,
            t1_scan_param_lenIV: Ptr::null(),
            cs_mark_lastargOtherSubr3: 0,
            create_t1_glyph_tree_gl_tree: Ptr::null(),
            t3_write_glyph_t3_begin_glyph_str: Ptr::null(),
            t3_write_glyph_t3_end_glyph_str: Ptr::null(),
            writet3_t3_font_scale_str: Ptr::null(),
            ttf_copy_encoding_buf: Ptr::null(),
            strip_spaces_and_delims_buf: Ptr::null(),
            writezip_level_old: 0,
            png_colorspace_set_sRGB_sRGB_XYZ: Ptr::null(),
            png_format_number_digits: Ptr::null(),
            png_combine_row_row_mask: Ptr::null(),
            png_combine_row_display_mask: Ptr::null(),
            png_do_read_interlace_png_pass_inc: Ptr::null(),
            png_read_finish_row_png_pass_start: Ptr::null(),
            png_read_finish_row_png_pass_inc: Ptr::null(),
            png_read_finish_row_png_pass_ystart: Ptr::null(),
            png_read_finish_row_png_pass_yinc: Ptr::null(),
            png_read_start_row_png_pass_start: Ptr::null(),
            png_read_start_row_png_pass_inc: Ptr::null(),
            png_read_start_row_png_pass_ystart: Ptr::null(),
            png_read_start_row_png_pass_yinc: Ptr::null(),
            deflateInit2__my_version: Ptr::null(),
            fixedtables_lenfix: Ptr::null(),
            fixedtables_distfix: Ptr::null(),
            inflate_order: Ptr::null(),
            inflate_table_lbase: Ptr::null(),
            inflate_table_lext: Ptr::null(),
            inflate_table_dbase: Ptr::null(),
            inflate_table_dext: Ptr::null(),
            md5_process_w: Ptr::null(),
            md5_finish_pad: Ptr::null(),
        };
        state.start();
        state
    }
}

impl CState {
    /// Give the C globals their first values.
    pub(crate) fn start(&mut self) {
        self.pdfDocuments = self.memory.fixed::<Ptr<PdfDocument>>(1);
        self.fofiType1StandardEncoding = self.memory.fixed::<Ptr<i8>>(256);
        self.fofiType1ExpertEncoding = self.memory.fixed::<Ptr<i8>>(256);
        self.fofiType1CStdStrings = self.memory.fixed::<Ptr<i8>>(391);
        self.fofiType1CISOAdobeCharset = self.memory.fixed::<u16>(229);
        self.fofiType1CExpertCharset = self.memory.fixed::<u16>(166);
        self.fofiType1CExpertSubsetCharset = self.memory.fixed::<u16>(87);
        self.macGlyphNames = self.memory.fixed::<Ptr<i8>>(258);
        self.formatStrings = self.memory.fixed::<Ptr<i8>>(31);
        self.builtinFonts = self.memory.fixed::<BuiltinFont>(14);
        self.builtinFontSubst = self.memory.fixed::<Ptr<BuiltinFont>>(12);
        self.courierWidthsTab = self.memory.fixed::<BuiltinFontWidth>(315);
        self.courierBoldWidthsTab = self.memory.fixed::<BuiltinFontWidth>(315);
        self.courierBoldObliqueWidthsTab = self.memory.fixed::<BuiltinFontWidth>(315);
        self.courierObliqueWidthsTab = self.memory.fixed::<BuiltinFontWidth>(315);
        self.helveticaWidthsTab = self.memory.fixed::<BuiltinFontWidth>(315);
        self.helveticaBoldWidthsTab = self.memory.fixed::<BuiltinFontWidth>(316);
        self.helveticaBoldObliqueWidthsTab = self.memory.fixed::<BuiltinFontWidth>(315);
        self.helveticaObliqueWidthsTab = self.memory.fixed::<BuiltinFontWidth>(315);
        self.symbolWidthsTab = self.memory.fixed::<BuiltinFontWidth>(190);
        self.timesBoldWidthsTab = self.memory.fixed::<BuiltinFontWidth>(315);
        self.timesBoldItalicWidthsTab = self.memory.fixed::<BuiltinFontWidth>(315);
        self.timesItalicWidthsTab = self.memory.fixed::<BuiltinFontWidth>(315);
        self.timesRomanWidthsTab = self.memory.fixed::<BuiltinFontWidth>(315);
        self.zapfDingbatsWidthsTab = self.memory.fixed::<BuiltinFontWidth>(202);
        self.hexCharVals = self.memory.fixed::<i32>(256);
        self.passwordPad = self.memory.fixed::<u8>(32);
        self.sbox = self.memory.fixed::<u8>(256);
        self.invSbox = self.memory.fixed::<u8>(256);
        self.rcon = self.memory.fixed::<u32>(11);
        self.sha256K = self.memory.fixed::<u32>(64);
        self.sha512K = self.memory.fixed::<u64>(80);
        self.errorCategoryNames = self.memory.fixed::<Ptr<i8>>(8);
        self.macRomanEncoding = self.memory.fixed::<Ptr<i8>>(256);
        self.macExpertEncoding = self.memory.fixed::<Ptr<i8>>(256);
        self.winAnsiEncoding = self.memory.fixed::<Ptr<i8>>(256);
        self.standardEncoding = self.memory.fixed::<Ptr<i8>>(256);
        self.symbolEncoding = self.memory.fixed::<Ptr<i8>>(256);
        self.zapfDingbatsEncoding = self.memory.fixed::<Ptr<i8>>(256);
        self.base14FontMap = self.memory.fixed::<Base14FontMapEntry>(65);
        self.nameToUnicodeTab = self.memory.fixed::<NameToUnicodeTab>(4244);
        self.latin1UnicodeMapRanges = self.memory.fixed::<UnicodeMapRange>(60);
        self.ascii7UnicodeMapRanges = self.memory.fixed::<UnicodeMapRange>(132);
        self.symbolUnicodeMapRanges = self.memory.fixed::<UnicodeMapRange>(121);
        self.zapfDingbatsUnicodeMapRanges = self.memory.fixed::<UnicodeMapRange>(30);
        self.JArithmeticDecoder_qeTab = self.memory.fixed::<u32>(47);
        self.JArithmeticDecoder_nmpsTab = self.memory.fixed::<i32>(47);
        self.JArithmeticDecoder_nlpsTab = self.memory.fixed::<i32>(47);
        self.JArithmeticDecoder_switchTab = self.memory.fixed::<i32>(47);
        self.twoDimTab1 = self.memory.fixed::<CCITTCode>(128);
        self.whiteTab1 = self.memory.fixed::<CCITTCode>(32);
        self.whiteTab2 = self.memory.fixed::<CCITTCode>(512);
        self.blackTab1 = self.memory.fixed::<CCITTCode>(128);
        self.blackTab2 = self.memory.fixed::<CCITTCode>(192);
        self.blackTab3 = self.memory.fixed::<CCITTCode>(64);
        self.contextSize = self.memory.fixed::<i32>(4);
        self.refContextSize = self.memory.fixed::<i32>(2);
        self.huffTableA = self.memory.fixed::<JBIG2HuffmanTable>(5);
        self.huffTableB = self.memory.fixed::<JBIG2HuffmanTable>(8);
        self.huffTableC = self.memory.fixed::<JBIG2HuffmanTable>(10);
        self.huffTableD = self.memory.fixed::<JBIG2HuffmanTable>(7);
        self.huffTableE = self.memory.fixed::<JBIG2HuffmanTable>(9);
        self.huffTableF = self.memory.fixed::<JBIG2HuffmanTable>(15);
        self.huffTableG = self.memory.fixed::<JBIG2HuffmanTable>(16);
        self.huffTableH = self.memory.fixed::<JBIG2HuffmanTable>(22);
        self.huffTableI = self.memory.fixed::<JBIG2HuffmanTable>(23);
        self.huffTableJ = self.memory.fixed::<JBIG2HuffmanTable>(22);
        self.huffTableK = self.memory.fixed::<JBIG2HuffmanTable>(14);
        self.huffTableL = self.memory.fixed::<JBIG2HuffmanTable>(14);
        self.huffTableM = self.memory.fixed::<JBIG2HuffmanTable>(14);
        self.huffTableN = self.memory.fixed::<JBIG2HuffmanTable>(6);
        self.huffTableO = self.memory.fixed::<JBIG2HuffmanTable>(14);
        self.sigPropContext = self.memory.fixed::<[[[u32; 3]; 5]; 3]>(3);
        self.signContext = self.memory.fixed::<[[u32; 2]; 5]>(5);
        self.specialChars = self.memory.fixed::<i8>(256);
        self.objTypeNames = self.memory.fixed::<Ptr<i8>>(14);
        self.pdfDocEncoding = self.memory.fixed::<u32>(256);
        self.PSTokenizer_specialChars = self.memory.fixed::<i8>(256);
        self.FlateStream_codeLenCodeMap = self.memory.fixed::<i32>(19);
        self.FlateStream_lengthDecode = self.memory.fixed::<FlateDecode>(31);
        self.FlateStream_distDecode = self.memory.fixed::<FlateDecode>(30);
        self.FlateStream_fixedLitCodeTab = self.memory.fixed::<FlateHuffmanTab>(1);
        self.FlateStream_fixedDistCodeTab = self.memory.fixed::<FlateHuffmanTab>(1);
        self.Stream_twoDimTab1 = self.memory.fixed::<CCITTCode>(128);
        self.Stream_whiteTab1 = self.memory.fixed::<CCITTCode>(32);
        self.Stream_whiteTab2 = self.memory.fixed::<CCITTCode>(512);
        self.Stream_blackTab1 = self.memory.fixed::<CCITTCode>(128);
        self.Stream_blackTab2 = self.memory.fixed::<CCITTCode>(192);
        self.Stream_blackTab3 = self.memory.fixed::<CCITTCode>(64);
        self.idctScaleMat = self.memory.fixed::<i32>(64);
        self.dctClipData = self.memory.fixed::<u8>(1024);
        self.dctZigZag = self.memory.fixed::<i32>(64);
        self.flateFixedLitCodeTabCodes = self.memory.fixed::<FlateCode>(512);
        self.flateFixedDistCodeTabCodes = self.memory.fixed::<FlateCode>(32);
        self.nameStartChar = self.memory.fixed::<i8>(256);
        self.nameChar = self.memory.fixed::<i8>(256);
        self.avl_allocator_default = self.memory.fixed::<LibavlAllocator>(1);
        self.PdfObjTree = self.memory.fixed::<Ptr<AvlTable>>(11);
        self.avl_xallocator = self.memory.fixed::<LibavlAllocator>(1);
        self.fm_file = self.memory.fixed::<Ptr<IoFile>>(1);
        self.nontfm = self.memory.fixed::<i8>(9);
        self.gpower = self.memory.fixed::<i32>(17);
        self.sfd_file = self.memory.fixed::<Ptr<IoFile>>(1);
        self.sfd_line = self.memory.fixed::<i8>(256);
        self.print_buf = self.memory.fixed::<i8>(1024);
        self.ret_llx = self.memory.fixed::<i32>(1);
        self.ret_lly = self.memory.fixed::<i32>(1);
        self.writefont_font_key = self.memory.fixed::<KeyEntry>(11);
        self.image_limit = self.memory.fixed::<i32>(1);
        self.writet1_font_key = self.memory.fixed::<KeyEntry>(11);
        self.standard_glyph_names = self.memory.fixed::<Ptr<i8>>(256);
        self.charstringname = self.memory.fixed::<i8>(13);
        self.enc_line = self.memory.fixed::<i8>(4096);
        self.cs_token_pairs_list = self.memory.fixed::<[Ptr<i8>; 2]>(5);
        self.enc_file = self.memory.fixed::<Ptr<IoFile>>(1);
        self.cc_stack = self.memory.fixed::<i32>(24);
        self.cc_tab = self.memory.fixed::<CcEntry>(66);
        self.writet3_font_key = self.memory.fixed::<KeyEntry>(11);
        self.t3_file = self.memory.fixed::<Ptr<IoFile>>(1);
        self.t3_char_procs = self.memory.fixed::<i32>(256);
        self.t3_char_widths = self.memory.fixed::<f32>(256);
        self.t3_font_scale = self.memory.fixed::<f32>(1);
        self.new_cmap_tab = self.memory.fixed::<CmapEntry>(2);
        self.ttf_file = self.memory.fixed::<Ptr<IoFile>>(1);
        self.ttfenc_tab = self.memory.fixed::<TtfencEntry>(256);
        self.notdef = self.memory.fixed::<i8>(8);
        self.mac_glyph_names = self.memory.fixed::<Ptr<i8>>(258);
        self.ambiguous_names = self.memory.fixed::<Ptr<i8>>(8);
        self.newtabnames = self.memory.fixed::<Ptr<i8>>(14);
        self.c_stream = self.memory.fixed::<ZStreamS>(1);
        self.sRGB_xy = self.memory.fixed::<PngXy>(1);
        self.D50_nCIEXYZ = self.memory.fixed::<u8>(12);
        self.png_sRGB_checks = self.memory.fixed::<PngSRGBChecks>(7);
        self.png_digit = self.memory.fixed::<i8>(16);
        self.onebppswaptable = self.memory.fixed::<u8>(256);
        self.twobppswaptable = self.memory.fixed::<u8>(256);
        self.fourbppswaptable = self.memory.fixed::<u8>(256);
        self.crc_table = self.memory.fixed::<u32>(256);
        self.crc_big_table = self.memory.fixed::<u64>(256);
        self.crc_braid_table = self.memory.fixed::<[u32; 256]>(8);
        self.crc_braid_big_table = self.memory.fixed::<[u64; 256]>(8);
        self.configuration_table = self.memory.fixed::<ConfigS>(10);
        self.extra_lbits = self.memory.fixed::<i32>(29);
        self.extra_dbits = self.memory.fixed::<i32>(30);
        self.bl_order = self.memory.fixed::<u8>(19);
        self.static_ltree = self.memory.fixed::<CtDataS>(288);
        self.static_dtree = self.memory.fixed::<CtDataS>(30);
        self._dist_code = self.memory.fixed::<u8>(512);
        self._length_code = self.memory.fixed::<u8>(256);
        self.base_length = self.memory.fixed::<i32>(29);
        self.base_dist = self.memory.fixed::<i32>(30);
        self.static_l_desc = self.memory.fixed::<StaticTreeDescS>(1);
        self.static_d_desc = self.memory.fixed::<StaticTreeDescS>(1);
        self.static_bl_desc = self.memory.fixed::<StaticTreeDescS>(1);
        self.extra_blbits = self.memory.fixed::<i32>(19);
        self.z_errmsg = self.memory.fixed::<Ptr<i8>>(10);
        self.write_epdf_pageDictKeys = self.memory.fixed::<Ptr<i8>>(5);
        self.convertNumToPDF_buf = self.memory.fixed::<i8>(64);
        self.FoFiType1C_getOp_nybChars = self.memory.fixed::<i8>(16);
        self.GString_formatInt_vals = self.memory.fixed::<i8>(17);
        self.GString_formatUInt_vals = self.memory.fixed::<i8>(17);
        self.avlfindobj_tmp = self.memory.fixed::<Oentry>(1);
        self.dummy_fm_entry_const_fm_entry = self.memory.fixed::<FmEntry>(1);
        self.check_std_t1font_std_t1font_names = self.memory.fixed::<Ptr<i8>>(14);
        self.check_std_t1font_index = self.memory.fixed::<i32>(22);
        self.utf16be_str_buf = self.memory.fixed::<i8>(256);
        self.write_tounicode_builtin_suffix = self.memory.fixed::<i8>(8);
        self.getresnameprefix_name_str = self.memory.fixed::<i8>(63);
        self.convertStringToPDFString_pstrbuf = self.memory.fixed::<i8>(1024);
        self.write_fontdescriptor_std_flags = self.memory.fixed::<i32>(14);
        self.t1_getline_eexec_str = self.memory.fixed::<i8>(18);
        self.t3_write_glyph_t3_begin_glyph_str = self.memory.fixed::<i8>(10);
        self.t3_write_glyph_t3_end_glyph_str = self.memory.fixed::<i8>(10);
        self.writet3_t3_font_scale_str = self.memory.fixed::<i8>(14);
        self.ttf_copy_encoding_buf = self.memory.fixed::<i8>(256);
        self.strip_spaces_and_delims_buf = self.memory.fixed::<i8>(256);
        self.png_colorspace_set_sRGB_sRGB_XYZ = self.memory.fixed::<PngXyz>(1);
        self.png_format_number_digits = self.memory.fixed::<i8>(17);
        self.png_combine_row_row_mask = self.memory.fixed::<[[u32; 6]; 3]>(2);
        self.png_combine_row_display_mask = self.memory.fixed::<[[u32; 3]; 3]>(2);
        self.png_do_read_interlace_png_pass_inc = self.memory.fixed::<u32>(7);
        self.png_read_finish_row_png_pass_start = self.memory.fixed::<u8>(7);
        self.png_read_finish_row_png_pass_inc = self.memory.fixed::<u8>(7);
        self.png_read_finish_row_png_pass_ystart = self.memory.fixed::<u8>(7);
        self.png_read_finish_row_png_pass_yinc = self.memory.fixed::<u8>(7);
        self.png_read_start_row_png_pass_start = self.memory.fixed::<u8>(7);
        self.png_read_start_row_png_pass_inc = self.memory.fixed::<u8>(7);
        self.png_read_start_row_png_pass_ystart = self.memory.fixed::<u8>(7);
        self.png_read_start_row_png_pass_yinc = self.memory.fixed::<u8>(7);
        self.deflateInit2__my_version = self.memory.fixed::<i8>(7);
        self.fixedtables_lenfix = self.memory.fixed::<Code>(512);
        self.fixedtables_distfix = self.memory.fixed::<Code>(32);
        self.inflate_order = self.memory.fixed::<u16>(19);
        self.inflate_table_lbase = self.memory.fixed::<u16>(31);
        self.inflate_table_lext = self.memory.fixed::<u16>(31);
        self.inflate_table_dbase = self.memory.fixed::<u16>(32);
        self.inflate_table_dext = self.memory.fixed::<u16>(32);
        self.md5_process_w = self.memory.fixed::<i32>(1);
        self.md5_finish_pad = self.memory.fixed::<u8>(64);
        {
            static ROWS: [Ptr<i8>; 252] = [
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"space"), c!(b"exclam"), c!(b"quotedbl"),
                c!(b"numbersign"), c!(b"dollar"), c!(b"percent"), c!(b"ampersand"), c!(b"quoteright"),
                c!(b"parenleft"), c!(b"parenright"), c!(b"asterisk"), c!(b"plus"), c!(b"comma"), c!(b"hyphen"),
                c!(b"period"), c!(b"slash"), c!(b"zero"), c!(b"one"), c!(b"two"), c!(b"three"), c!(b"four"),
                c!(b"five"), c!(b"six"), c!(b"seven"), c!(b"eight"), c!(b"nine"), c!(b"colon"), c!(b"semicolon"),
                c!(b"less"), c!(b"equal"), c!(b"greater"), c!(b"question"), c!(b"at"), c!(b"A"), c!(b"B"), c!(b"C"),
                c!(b"D"), c!(b"E"), c!(b"F"), c!(b"G"), c!(b"H"), c!(b"I"), c!(b"J"), c!(b"K"), c!(b"L"), c!(b"M"),
                c!(b"N"), c!(b"O"), c!(b"P"), c!(b"Q"), c!(b"R"), c!(b"S"), c!(b"T"), c!(b"U"), c!(b"V"), c!(b"W"),
                c!(b"X"), c!(b"Y"), c!(b"Z"), c!(b"bracketleft"), c!(b"backslash"), c!(b"bracketright"),
                c!(b"asciicircum"), c!(b"underscore"), c!(b"quoteleft"), c!(b"a"), c!(b"b"), c!(b"c"), c!(b"d"),
                c!(b"e"), c!(b"f"), c!(b"g"), c!(b"h"), c!(b"i"), c!(b"j"), c!(b"k"), c!(b"l"), c!(b"m"), c!(b"n"),
                c!(b"o"), c!(b"p"), c!(b"q"), c!(b"r"), c!(b"s"), c!(b"t"), c!(b"u"), c!(b"v"), c!(b"w"), c!(b"x"),
                c!(b"y"), c!(b"z"), c!(b"braceleft"), c!(b"bar"), c!(b"braceright"), c!(b"asciitilde"), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"exclamdown"), c!(b"cent"),
                c!(b"sterling"), c!(b"fraction"), c!(b"yen"), c!(b"florin"), c!(b"section"), c!(b"currency"),
                c!(b"quotesingle"), c!(b"quotedblleft"), c!(b"guillemotleft"), c!(b"guilsinglleft"),
                c!(b"guilsinglright"), c!(b"fi"), c!(b"fl"), Ptr::null(), c!(b"endash"), c!(b"dagger"),
                c!(b"daggerdbl"), c!(b"periodcentered"), Ptr::null(), c!(b"paragraph"), c!(b"bullet"),
                c!(b"quotesinglbase"), c!(b"quotedblbase"), c!(b"quotedblright"), c!(b"guillemotright"),
                c!(b"ellipsis"), c!(b"perthousand"), Ptr::null(), c!(b"questiondown"), Ptr::null(), c!(b"grave"),
                c!(b"acute"), c!(b"circumflex"), c!(b"tilde"), c!(b"macron"), c!(b"breve"), c!(b"dotaccent"),
                c!(b"dieresis"), Ptr::null(), c!(b"ring"), c!(b"cedilla"), Ptr::null(), c!(b"hungarumlaut"),
                c!(b"ogonek"), c!(b"caron"), c!(b"emdash"), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"AE"), Ptr::null(),
                c!(b"ordfeminine"), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"Lslash"), c!(b"Oslash"),
                c!(b"OE"), c!(b"ordmasculine"), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                c!(b"ae"), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"dotlessi"), Ptr::null(), Ptr::null(),
                c!(b"lslash"), c!(b"oslash"), c!(b"oe"), c!(b"germandbls"),
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.fofiType1StandardEncoding.at(i), value);
            }
        }
        {
            static ROWS: [Ptr<i8>; 256] = [
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"space"), c!(b"exclamsmall"),
                c!(b"Hungarumlautsmall"), Ptr::null(), c!(b"dollaroldstyle"), c!(b"dollarsuperior"),
                c!(b"ampersandsmall"), c!(b"Acutesmall"), c!(b"parenleftsuperior"), c!(b"parenrightsuperior"),
                c!(b"twodotenleader"), c!(b"onedotenleader"), c!(b"comma"), c!(b"hyphen"), c!(b"period"),
                c!(b"fraction"), c!(b"zerooldstyle"), c!(b"oneoldstyle"), c!(b"twooldstyle"), c!(b"threeoldstyle"),
                c!(b"fouroldstyle"), c!(b"fiveoldstyle"), c!(b"sixoldstyle"), c!(b"sevenoldstyle"),
                c!(b"eightoldstyle"), c!(b"nineoldstyle"), c!(b"colon"), c!(b"semicolon"), c!(b"commasuperior"),
                c!(b"threequartersemdash"), c!(b"periodsuperior"), c!(b"questionsmall"), Ptr::null(),
                c!(b"asuperior"), c!(b"bsuperior"), c!(b"centsuperior"), c!(b"dsuperior"), c!(b"esuperior"),
                Ptr::null(), Ptr::null(), Ptr::null(), c!(b"isuperior"), Ptr::null(), Ptr::null(), c!(b"lsuperior"),
                c!(b"msuperior"), c!(b"nsuperior"), c!(b"osuperior"), Ptr::null(), Ptr::null(), c!(b"rsuperior"),
                c!(b"ssuperior"), c!(b"tsuperior"), Ptr::null(), c!(b"ff"), c!(b"fi"), c!(b"fl"), c!(b"ffi"),
                c!(b"ffl"), c!(b"parenleftinferior"), Ptr::null(), c!(b"parenrightinferior"), c!(b"Circumflexsmall"),
                c!(b"hyphensuperior"), c!(b"Gravesmall"), c!(b"Asmall"), c!(b"Bsmall"), c!(b"Csmall"), c!(b"Dsmall"),
                c!(b"Esmall"), c!(b"Fsmall"), c!(b"Gsmall"), c!(b"Hsmall"), c!(b"Ismall"), c!(b"Jsmall"),
                c!(b"Ksmall"), c!(b"Lsmall"), c!(b"Msmall"), c!(b"Nsmall"), c!(b"Osmall"), c!(b"Psmall"),
                c!(b"Qsmall"), c!(b"Rsmall"), c!(b"Ssmall"), c!(b"Tsmall"), c!(b"Usmall"), c!(b"Vsmall"),
                c!(b"Wsmall"), c!(b"Xsmall"), c!(b"Ysmall"), c!(b"Zsmall"), c!(b"colonmonetary"), c!(b"onefitted"),
                c!(b"rupiah"), c!(b"Tildesmall"), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), c!(b"exclamdownsmall"), c!(b"centoldstyle"), c!(b"Lslashsmall"), Ptr::null(),
                Ptr::null(), c!(b"Scaronsmall"), c!(b"Zcaronsmall"), c!(b"Dieresissmall"), c!(b"Brevesmall"),
                c!(b"Caronsmall"), Ptr::null(), c!(b"Dotaccentsmall"), Ptr::null(), Ptr::null(), c!(b"Macronsmall"),
                Ptr::null(), Ptr::null(), c!(b"figuredash"), c!(b"hypheninferior"), Ptr::null(), Ptr::null(),
                c!(b"Ogoneksmall"), c!(b"Ringsmall"), c!(b"Cedillasmall"), Ptr::null(), Ptr::null(), Ptr::null(),
                c!(b"onequarter"), c!(b"onehalf"), c!(b"threequarters"), c!(b"questiondownsmall"), c!(b"oneeighth"),
                c!(b"threeeighths"), c!(b"fiveeighths"), c!(b"seveneighths"), c!(b"onethird"), c!(b"twothirds"),
                Ptr::null(), Ptr::null(), c!(b"zerosuperior"), c!(b"onesuperior"), c!(b"twosuperior"),
                c!(b"threesuperior"), c!(b"foursuperior"), c!(b"fivesuperior"), c!(b"sixsuperior"),
                c!(b"sevensuperior"), c!(b"eightsuperior"), c!(b"ninesuperior"), c!(b"zeroinferior"),
                c!(b"oneinferior"), c!(b"twoinferior"), c!(b"threeinferior"), c!(b"fourinferior"),
                c!(b"fiveinferior"), c!(b"sixinferior"), c!(b"seveninferior"), c!(b"eightinferior"),
                c!(b"nineinferior"), c!(b"centinferior"), c!(b"dollarinferior"), c!(b"periodinferior"),
                c!(b"commainferior"), c!(b"Agravesmall"), c!(b"Aacutesmall"), c!(b"Acircumflexsmall"),
                c!(b"Atildesmall"), c!(b"Adieresissmall"), c!(b"Aringsmall"), c!(b"AEsmall"), c!(b"Ccedillasmall"),
                c!(b"Egravesmall"), c!(b"Eacutesmall"), c!(b"Ecircumflexsmall"), c!(b"Edieresissmall"),
                c!(b"Igravesmall"), c!(b"Iacutesmall"), c!(b"Icircumflexsmall"), c!(b"Idieresissmall"),
                c!(b"Ethsmall"), c!(b"Ntildesmall"), c!(b"Ogravesmall"), c!(b"Oacutesmall"), c!(b"Ocircumflexsmall"),
                c!(b"Otildesmall"), c!(b"Odieresissmall"), c!(b"OEsmall"), c!(b"Oslashsmall"), c!(b"Ugravesmall"),
                c!(b"Uacutesmall"), c!(b"Ucircumflexsmall"), c!(b"Udieresissmall"), c!(b"Yacutesmall"),
                c!(b"Thornsmall"), c!(b"Ydieresissmall"),
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.fofiType1ExpertEncoding.at(i), value);
            }
        }
        {
            static ROWS: [Ptr<i8>; 391] = [
                c!(b".notdef"), c!(b"space"), c!(b"exclam"), c!(b"quotedbl"), c!(b"numbersign"), c!(b"dollar"),
                c!(b"percent"), c!(b"ampersand"), c!(b"quoteright"), c!(b"parenleft"), c!(b"parenright"),
                c!(b"asterisk"), c!(b"plus"), c!(b"comma"), c!(b"hyphen"), c!(b"period"), c!(b"slash"), c!(b"zero"),
                c!(b"one"), c!(b"two"), c!(b"three"), c!(b"four"), c!(b"five"), c!(b"six"), c!(b"seven"),
                c!(b"eight"), c!(b"nine"), c!(b"colon"), c!(b"semicolon"), c!(b"less"), c!(b"equal"), c!(b"greater"),
                c!(b"question"), c!(b"at"), c!(b"A"), c!(b"B"), c!(b"C"), c!(b"D"), c!(b"E"), c!(b"F"), c!(b"G"),
                c!(b"H"), c!(b"I"), c!(b"J"), c!(b"K"), c!(b"L"), c!(b"M"), c!(b"N"), c!(b"O"), c!(b"P"), c!(b"Q"),
                c!(b"R"), c!(b"S"), c!(b"T"), c!(b"U"), c!(b"V"), c!(b"W"), c!(b"X"), c!(b"Y"), c!(b"Z"),
                c!(b"bracketleft"), c!(b"backslash"), c!(b"bracketright"), c!(b"asciicircum"), c!(b"underscore"),
                c!(b"quoteleft"), c!(b"a"), c!(b"b"), c!(b"c"), c!(b"d"), c!(b"e"), c!(b"f"), c!(b"g"), c!(b"h"),
                c!(b"i"), c!(b"j"), c!(b"k"), c!(b"l"), c!(b"m"), c!(b"n"), c!(b"o"), c!(b"p"), c!(b"q"), c!(b"r"),
                c!(b"s"), c!(b"t"), c!(b"u"), c!(b"v"), c!(b"w"), c!(b"x"), c!(b"y"), c!(b"z"), c!(b"braceleft"),
                c!(b"bar"), c!(b"braceright"), c!(b"asciitilde"), c!(b"exclamdown"), c!(b"cent"), c!(b"sterling"),
                c!(b"fraction"), c!(b"yen"), c!(b"florin"), c!(b"section"), c!(b"currency"), c!(b"quotesingle"),
                c!(b"quotedblleft"), c!(b"guillemotleft"), c!(b"guilsinglleft"), c!(b"guilsinglright"), c!(b"fi"),
                c!(b"fl"), c!(b"endash"), c!(b"dagger"), c!(b"daggerdbl"), c!(b"periodcentered"), c!(b"paragraph"),
                c!(b"bullet"), c!(b"quotesinglbase"), c!(b"quotedblbase"), c!(b"quotedblright"),
                c!(b"guillemotright"), c!(b"ellipsis"), c!(b"perthousand"), c!(b"questiondown"), c!(b"grave"),
                c!(b"acute"), c!(b"circumflex"), c!(b"tilde"), c!(b"macron"), c!(b"breve"), c!(b"dotaccent"),
                c!(b"dieresis"), c!(b"ring"), c!(b"cedilla"), c!(b"hungarumlaut"), c!(b"ogonek"), c!(b"caron"),
                c!(b"emdash"), c!(b"AE"), c!(b"ordfeminine"), c!(b"Lslash"), c!(b"Oslash"), c!(b"OE"),
                c!(b"ordmasculine"), c!(b"ae"), c!(b"dotlessi"), c!(b"lslash"), c!(b"oslash"), c!(b"oe"),
                c!(b"germandbls"), c!(b"onesuperior"), c!(b"logicalnot"), c!(b"mu"), c!(b"trademark"), c!(b"Eth"),
                c!(b"onehalf"), c!(b"plusminus"), c!(b"Thorn"), c!(b"onequarter"), c!(b"divide"), c!(b"brokenbar"),
                c!(b"degree"), c!(b"thorn"), c!(b"threequarters"), c!(b"twosuperior"), c!(b"registered"),
                c!(b"minus"), c!(b"eth"), c!(b"multiply"), c!(b"threesuperior"), c!(b"copyright"), c!(b"Aacute"),
                c!(b"Acircumflex"), c!(b"Adieresis"), c!(b"Agrave"), c!(b"Aring"), c!(b"Atilde"), c!(b"Ccedilla"),
                c!(b"Eacute"), c!(b"Ecircumflex"), c!(b"Edieresis"), c!(b"Egrave"), c!(b"Iacute"),
                c!(b"Icircumflex"), c!(b"Idieresis"), c!(b"Igrave"), c!(b"Ntilde"), c!(b"Oacute"),
                c!(b"Ocircumflex"), c!(b"Odieresis"), c!(b"Ograve"), c!(b"Otilde"), c!(b"Scaron"), c!(b"Uacute"),
                c!(b"Ucircumflex"), c!(b"Udieresis"), c!(b"Ugrave"), c!(b"Yacute"), c!(b"Ydieresis"), c!(b"Zcaron"),
                c!(b"aacute"), c!(b"acircumflex"), c!(b"adieresis"), c!(b"agrave"), c!(b"aring"), c!(b"atilde"),
                c!(b"ccedilla"), c!(b"eacute"), c!(b"ecircumflex"), c!(b"edieresis"), c!(b"egrave"), c!(b"iacute"),
                c!(b"icircumflex"), c!(b"idieresis"), c!(b"igrave"), c!(b"ntilde"), c!(b"oacute"),
                c!(b"ocircumflex"), c!(b"odieresis"), c!(b"ograve"), c!(b"otilde"), c!(b"scaron"), c!(b"uacute"),
                c!(b"ucircumflex"), c!(b"udieresis"), c!(b"ugrave"), c!(b"yacute"), c!(b"ydieresis"), c!(b"zcaron"),
                c!(b"exclamsmall"), c!(b"Hungarumlautsmall"), c!(b"dollaroldstyle"), c!(b"dollarsuperior"),
                c!(b"ampersandsmall"), c!(b"Acutesmall"), c!(b"parenleftsuperior"), c!(b"parenrightsuperior"),
                c!(b"twodotenleader"), c!(b"onedotenleader"), c!(b"zerooldstyle"), c!(b"oneoldstyle"),
                c!(b"twooldstyle"), c!(b"threeoldstyle"), c!(b"fouroldstyle"), c!(b"fiveoldstyle"),
                c!(b"sixoldstyle"), c!(b"sevenoldstyle"), c!(b"eightoldstyle"), c!(b"nineoldstyle"),
                c!(b"commasuperior"), c!(b"threequartersemdash"), c!(b"periodsuperior"), c!(b"questionsmall"),
                c!(b"asuperior"), c!(b"bsuperior"), c!(b"centsuperior"), c!(b"dsuperior"), c!(b"esuperior"),
                c!(b"isuperior"), c!(b"lsuperior"), c!(b"msuperior"), c!(b"nsuperior"), c!(b"osuperior"),
                c!(b"rsuperior"), c!(b"ssuperior"), c!(b"tsuperior"), c!(b"ff"), c!(b"ffi"), c!(b"ffl"),
                c!(b"parenleftinferior"), c!(b"parenrightinferior"), c!(b"Circumflexsmall"), c!(b"hyphensuperior"),
                c!(b"Gravesmall"), c!(b"Asmall"), c!(b"Bsmall"), c!(b"Csmall"), c!(b"Dsmall"), c!(b"Esmall"),
                c!(b"Fsmall"), c!(b"Gsmall"), c!(b"Hsmall"), c!(b"Ismall"), c!(b"Jsmall"), c!(b"Ksmall"),
                c!(b"Lsmall"), c!(b"Msmall"), c!(b"Nsmall"), c!(b"Osmall"), c!(b"Psmall"), c!(b"Qsmall"),
                c!(b"Rsmall"), c!(b"Ssmall"), c!(b"Tsmall"), c!(b"Usmall"), c!(b"Vsmall"), c!(b"Wsmall"),
                c!(b"Xsmall"), c!(b"Ysmall"), c!(b"Zsmall"), c!(b"colonmonetary"), c!(b"onefitted"), c!(b"rupiah"),
                c!(b"Tildesmall"), c!(b"exclamdownsmall"), c!(b"centoldstyle"), c!(b"Lslashsmall"),
                c!(b"Scaronsmall"), c!(b"Zcaronsmall"), c!(b"Dieresissmall"), c!(b"Brevesmall"), c!(b"Caronsmall"),
                c!(b"Dotaccentsmall"), c!(b"Macronsmall"), c!(b"figuredash"), c!(b"hypheninferior"),
                c!(b"Ogoneksmall"), c!(b"Ringsmall"), c!(b"Cedillasmall"), c!(b"questiondownsmall"),
                c!(b"oneeighth"), c!(b"threeeighths"), c!(b"fiveeighths"), c!(b"seveneighths"), c!(b"onethird"),
                c!(b"twothirds"), c!(b"zerosuperior"), c!(b"foursuperior"), c!(b"fivesuperior"), c!(b"sixsuperior"),
                c!(b"sevensuperior"), c!(b"eightsuperior"), c!(b"ninesuperior"), c!(b"zeroinferior"),
                c!(b"oneinferior"), c!(b"twoinferior"), c!(b"threeinferior"), c!(b"fourinferior"),
                c!(b"fiveinferior"), c!(b"sixinferior"), c!(b"seveninferior"), c!(b"eightinferior"),
                c!(b"nineinferior"), c!(b"centinferior"), c!(b"dollarinferior"), c!(b"periodinferior"),
                c!(b"commainferior"), c!(b"Agravesmall"), c!(b"Aacutesmall"), c!(b"Acircumflexsmall"),
                c!(b"Atildesmall"), c!(b"Adieresissmall"), c!(b"Aringsmall"), c!(b"AEsmall"), c!(b"Ccedillasmall"),
                c!(b"Egravesmall"), c!(b"Eacutesmall"), c!(b"Ecircumflexsmall"), c!(b"Edieresissmall"),
                c!(b"Igravesmall"), c!(b"Iacutesmall"), c!(b"Icircumflexsmall"), c!(b"Idieresissmall"),
                c!(b"Ethsmall"), c!(b"Ntildesmall"), c!(b"Ogravesmall"), c!(b"Oacutesmall"), c!(b"Ocircumflexsmall"),
                c!(b"Otildesmall"), c!(b"Odieresissmall"), c!(b"OEsmall"), c!(b"Oslashsmall"), c!(b"Ugravesmall"),
                c!(b"Uacutesmall"), c!(b"Ucircumflexsmall"), c!(b"Udieresissmall"), c!(b"Yacutesmall"),
                c!(b"Thornsmall"), c!(b"Ydieresissmall"), c!(b"001.000"), c!(b"001.001"), c!(b"001.002"),
                c!(b"001.003"), c!(b"Black"), c!(b"Bold"), c!(b"Book"), c!(b"Light"), c!(b"Medium"), c!(b"Regular"),
                c!(b"Roman"), c!(b"Semibold"),
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.fofiType1CStdStrings.at(i), value);
            }
        }
        {
            static ROWS: [u16; 229] = [
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
                28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52,
                53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77,
                78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101,
                102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121,
                122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141,
                142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161,
                162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181,
                182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201,
                202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221,
                222, 223, 224, 225, 226, 227, 228,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.fofiType1CISOAdobeCharset.at(i), value);
            }
        }
        {
            static ROWS: [u16; 166] = [
                0, 1, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 13, 14, 15, 99, 239, 240, 241, 242, 243, 244,
                245, 246, 247, 248, 27, 28, 249, 250, 251, 252, 253, 254, 255, 256, 257, 258, 259, 260, 261, 262,
                263, 264, 265, 266, 109, 110, 267, 268, 269, 270, 271, 272, 273, 274, 275, 276, 277, 278, 279, 280,
                281, 282, 283, 284, 285, 286, 287, 288, 289, 290, 291, 292, 293, 294, 295, 296, 297, 298, 299, 300,
                301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 311, 312, 313, 314, 315, 316, 317, 318, 158, 155,
                163, 319, 320, 321, 322, 323, 324, 325, 326, 150, 164, 169, 327, 328, 329, 330, 331, 332, 333, 334,
                335, 336, 337, 338, 339, 340, 341, 342, 343, 344, 345, 346, 347, 348, 349, 350, 351, 352, 353, 354,
                355, 356, 357, 358, 359, 360, 361, 362, 363, 364, 365, 366, 367, 368, 369, 370, 371, 372, 373, 374,
                375, 376, 377, 378,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.fofiType1CExpertCharset.at(i), value);
            }
        }
        {
            static ROWS: [u16; 87] = [
                0, 1, 231, 232, 235, 236, 237, 238, 13, 14, 15, 99, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248,
                27, 28, 249, 250, 251, 253, 254, 255, 256, 257, 258, 259, 260, 261, 262, 263, 264, 265, 266, 109,
                110, 267, 268, 269, 270, 272, 300, 301, 302, 305, 314, 315, 158, 155, 163, 320, 321, 322, 323, 324,
                325, 326, 150, 164, 169, 327, 328, 329, 330, 331, 332, 333, 334, 335, 336, 337, 338, 339, 340, 341,
                342, 343, 344, 345, 346,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.fofiType1CExpertSubsetCharset.at(i), value);
            }
        }
        {
            static ROWS: [Ptr<i8>; 258] = [
                c!(b".notdef"), c!(b"null"), c!(b"CR"), c!(b"space"), c!(b"exclam"), c!(b"quotedbl"),
                c!(b"numbersign"), c!(b"dollar"), c!(b"percent"), c!(b"ampersand"), c!(b"quotesingle"),
                c!(b"parenleft"), c!(b"parenright"), c!(b"asterisk"), c!(b"plus"), c!(b"comma"), c!(b"hyphen"),
                c!(b"period"), c!(b"slash"), c!(b"zero"), c!(b"one"), c!(b"two"), c!(b"three"), c!(b"four"),
                c!(b"five"), c!(b"six"), c!(b"seven"), c!(b"eight"), c!(b"nine"), c!(b"colon"), c!(b"semicolon"),
                c!(b"less"), c!(b"equal"), c!(b"greater"), c!(b"question"), c!(b"at"), c!(b"A"), c!(b"B"), c!(b"C"),
                c!(b"D"), c!(b"E"), c!(b"F"), c!(b"G"), c!(b"H"), c!(b"I"), c!(b"J"), c!(b"K"), c!(b"L"), c!(b"M"),
                c!(b"N"), c!(b"O"), c!(b"P"), c!(b"Q"), c!(b"R"), c!(b"S"), c!(b"T"), c!(b"U"), c!(b"V"), c!(b"W"),
                c!(b"X"), c!(b"Y"), c!(b"Z"), c!(b"bracketleft"), c!(b"backslash"), c!(b"bracketright"),
                c!(b"asciicircum"), c!(b"underscore"), c!(b"grave"), c!(b"a"), c!(b"b"), c!(b"c"), c!(b"d"),
                c!(b"e"), c!(b"f"), c!(b"g"), c!(b"h"), c!(b"i"), c!(b"j"), c!(b"k"), c!(b"l"), c!(b"m"), c!(b"n"),
                c!(b"o"), c!(b"p"), c!(b"q"), c!(b"r"), c!(b"s"), c!(b"t"), c!(b"u"), c!(b"v"), c!(b"w"), c!(b"x"),
                c!(b"y"), c!(b"z"), c!(b"braceleft"), c!(b"bar"), c!(b"braceright"), c!(b"asciitilde"),
                c!(b"Adieresis"), c!(b"Aring"), c!(b"Ccedilla"), c!(b"Eacute"), c!(b"Ntilde"), c!(b"Odieresis"),
                c!(b"Udieresis"), c!(b"aacute"), c!(b"agrave"), c!(b"acircumflex"), c!(b"adieresis"), c!(b"atilde"),
                c!(b"aring"), c!(b"ccedilla"), c!(b"eacute"), c!(b"egrave"), c!(b"ecircumflex"), c!(b"edieresis"),
                c!(b"iacute"), c!(b"igrave"), c!(b"icircumflex"), c!(b"idieresis"), c!(b"ntilde"), c!(b"oacute"),
                c!(b"ograve"), c!(b"ocircumflex"), c!(b"odieresis"), c!(b"otilde"), c!(b"uacute"), c!(b"ugrave"),
                c!(b"ucircumflex"), c!(b"udieresis"), c!(b"dagger"), c!(b"degree"), c!(b"cent"), c!(b"sterling"),
                c!(b"section"), c!(b"bullet"), c!(b"paragraph"), c!(b"germandbls"), c!(b"registered"),
                c!(b"copyright"), c!(b"trademark"), c!(b"acute"), c!(b"dieresis"), c!(b"notequal"), c!(b"AE"),
                c!(b"Oslash"), c!(b"infinity"), c!(b"plusminus"), c!(b"lessequal"), c!(b"greaterequal"), c!(b"yen"),
                c!(b"mu1"), c!(b"partialdiff"), c!(b"summation"), c!(b"product"), c!(b"pi"), c!(b"integral"),
                c!(b"ordfeminine"), c!(b"ordmasculine"), c!(b"Ohm"), c!(b"ae"), c!(b"oslash"), c!(b"questiondown"),
                c!(b"exclamdown"), c!(b"logicalnot"), c!(b"radical"), c!(b"florin"), c!(b"approxequal"),
                c!(b"increment"), c!(b"guillemotleft"), c!(b"guillemotright"), c!(b"ellipsis"), c!(b"nbspace"),
                c!(b"Agrave"), c!(b"Atilde"), c!(b"Otilde"), c!(b"OE"), c!(b"oe"), c!(b"endash"), c!(b"emdash"),
                c!(b"quotedblleft"), c!(b"quotedblright"), c!(b"quoteleft"), c!(b"quoteright"), c!(b"divide"),
                c!(b"lozenge"), c!(b"ydieresis"), c!(b"Ydieresis"), c!(b"fraction"), c!(b"currency"),
                c!(b"guilsinglleft"), c!(b"guilsinglright"), c!(b"fi"), c!(b"fl"), c!(b"daggerdbl"),
                c!(b"periodcentered"), c!(b"quotesinglbase"), c!(b"quotedblbase"), c!(b"perthousand"),
                c!(b"Acircumflex"), c!(b"Ecircumflex"), c!(b"Aacute"), c!(b"Edieresis"), c!(b"Egrave"),
                c!(b"Iacute"), c!(b"Icircumflex"), c!(b"Idieresis"), c!(b"Igrave"), c!(b"Oacute"),
                c!(b"Ocircumflex"), c!(b"applelogo"), c!(b"Ograve"), c!(b"Uacute"), c!(b"Ucircumflex"),
                c!(b"Ugrave"), c!(b"dotlessi"), c!(b"circumflex"), c!(b"tilde"), c!(b"overscore"), c!(b"breve"),
                c!(b"dotaccent"), c!(b"ring"), c!(b"cedilla"), c!(b"hungarumlaut"), c!(b"ogonek"), c!(b"caron"),
                c!(b"Lslash"), c!(b"lslash"), c!(b"Scaron"), c!(b"scaron"), c!(b"Zcaron"), c!(b"zcaron"),
                c!(b"brokenbar"), c!(b"Eth"), c!(b"eth"), c!(b"Yacute"), c!(b"yacute"), c!(b"Thorn"), c!(b"thorn"),
                c!(b"minus"), c!(b"multiply"), c!(b"onesuperior"), c!(b"twosuperior"), c!(b"threesuperior"),
                c!(b"onehalf"), c!(b"onequarter"), c!(b"threequarters"), c!(b"franc"), c!(b"Gbreve"), c!(b"gbreve"),
                c!(b"Idot"), c!(b"Scedilla"), c!(b"scedilla"), c!(b"Cacute"), c!(b"cacute"), c!(b"Ccaron"),
                c!(b"ccaron"), c!(b"dmacron"),
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.macGlyphNames.at(i), value);
            }
        }
        {
            static ROWS: [Ptr<i8>; 30] = [
                c!(b"d"), c!(b"x"), c!(b"o"), c!(b"b"), c!(b"ud"), c!(b"ux"), c!(b"uo"), c!(b"ub"), c!(b"ld"),
                c!(b"lx"), c!(b"lo"), c!(b"lb"), c!(b"uld"), c!(b"ulx"), c!(b"ulo"), c!(b"ulb"), c!(b"lld"),
                c!(b"llx"), c!(b"llo"), c!(b"llb"), c!(b"ulld"), c!(b"ullx"), c!(b"ullo"), c!(b"ullb"), c!(b"f"),
                c!(b"g"), c!(b"c"), c!(b"s"), c!(b"t"), c!(b"w"),
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.formatStrings.at(i), value);
            }
        }
        self.memory.set(self.builtinFonts.at(0).name(), c!(b"Courier"));
        self.memory.set(self.builtinFonts.at(0).defaultBaseEnc(), self.standardEncoding);
        self.memory.set(self.builtinFonts.at(0).missingWidth(), 600);
        self.memory.set(self.builtinFonts.at(0).ascent(), 629);
        self.memory.set(self.builtinFonts.at(0).descent(), -157);
        self.memory.set(self.builtinFonts.at(0).bbox().at(0), -23);
        self.memory.set(self.builtinFonts.at(0).bbox().at(1), -250);
        self.memory.set(self.builtinFonts.at(0).bbox().at(2), 715);
        self.memory.set(self.builtinFonts.at(0).bbox().at(3), 805);
        self.memory.set(self.builtinFonts.at(1).name(), c!(b"Courier-Bold"));
        self.memory.set(self.builtinFonts.at(1).defaultBaseEnc(), self.standardEncoding);
        self.memory.set(self.builtinFonts.at(1).missingWidth(), 600);
        self.memory.set(self.builtinFonts.at(1).ascent(), 629);
        self.memory.set(self.builtinFonts.at(1).descent(), -157);
        self.memory.set(self.builtinFonts.at(1).bbox().at(0), -113);
        self.memory.set(self.builtinFonts.at(1).bbox().at(1), -250);
        self.memory.set(self.builtinFonts.at(1).bbox().at(2), 749);
        self.memory.set(self.builtinFonts.at(1).bbox().at(3), 801);
        self.memory.set(self.builtinFonts.at(2).name(), c!(b"Courier-BoldOblique"));
        self.memory.set(self.builtinFonts.at(2).defaultBaseEnc(), self.standardEncoding);
        self.memory.set(self.builtinFonts.at(2).missingWidth(), 600);
        self.memory.set(self.builtinFonts.at(2).ascent(), 629);
        self.memory.set(self.builtinFonts.at(2).descent(), -157);
        self.memory.set(self.builtinFonts.at(2).bbox().at(0), -57);
        self.memory.set(self.builtinFonts.at(2).bbox().at(1), -250);
        self.memory.set(self.builtinFonts.at(2).bbox().at(2), 869);
        self.memory.set(self.builtinFonts.at(2).bbox().at(3), 801);
        self.memory.set(self.builtinFonts.at(3).name(), c!(b"Courier-Oblique"));
        self.memory.set(self.builtinFonts.at(3).defaultBaseEnc(), self.standardEncoding);
        self.memory.set(self.builtinFonts.at(3).missingWidth(), 600);
        self.memory.set(self.builtinFonts.at(3).ascent(), 629);
        self.memory.set(self.builtinFonts.at(3).descent(), -157);
        self.memory.set(self.builtinFonts.at(3).bbox().at(0), -27);
        self.memory.set(self.builtinFonts.at(3).bbox().at(1), -250);
        self.memory.set(self.builtinFonts.at(3).bbox().at(2), 849);
        self.memory.set(self.builtinFonts.at(3).bbox().at(3), 805);
        self.memory.set(self.builtinFonts.at(4).name(), c!(b"Helvetica"));
        self.memory.set(self.builtinFonts.at(4).defaultBaseEnc(), self.standardEncoding);
        self.memory.set(self.builtinFonts.at(4).ascent(), 718);
        self.memory.set(self.builtinFonts.at(4).descent(), -207);
        self.memory.set(self.builtinFonts.at(4).bbox().at(0), -166);
        self.memory.set(self.builtinFonts.at(4).bbox().at(1), -225);
        self.memory.set(self.builtinFonts.at(4).bbox().at(2), 1000);
        self.memory.set(self.builtinFonts.at(4).bbox().at(3), 931);
        self.memory.set(self.builtinFonts.at(5).name(), c!(b"Helvetica-Bold"));
        self.memory.set(self.builtinFonts.at(5).defaultBaseEnc(), self.standardEncoding);
        self.memory.set(self.builtinFonts.at(5).ascent(), 718);
        self.memory.set(self.builtinFonts.at(5).descent(), -207);
        self.memory.set(self.builtinFonts.at(5).bbox().at(0), -170);
        self.memory.set(self.builtinFonts.at(5).bbox().at(1), -228);
        self.memory.set(self.builtinFonts.at(5).bbox().at(2), 1003);
        self.memory.set(self.builtinFonts.at(5).bbox().at(3), 962);
        self.memory.set(self.builtinFonts.at(6).name(), c!(b"Helvetica-BoldOblique"));
        self.memory.set(self.builtinFonts.at(6).defaultBaseEnc(), self.standardEncoding);
        self.memory.set(self.builtinFonts.at(6).ascent(), 718);
        self.memory.set(self.builtinFonts.at(6).descent(), -207);
        self.memory.set(self.builtinFonts.at(6).bbox().at(0), -174);
        self.memory.set(self.builtinFonts.at(6).bbox().at(1), -228);
        self.memory.set(self.builtinFonts.at(6).bbox().at(2), 1114);
        self.memory.set(self.builtinFonts.at(6).bbox().at(3), 962);
        self.memory.set(self.builtinFonts.at(7).name(), c!(b"Helvetica-Oblique"));
        self.memory.set(self.builtinFonts.at(7).defaultBaseEnc(), self.standardEncoding);
        self.memory.set(self.builtinFonts.at(7).ascent(), 718);
        self.memory.set(self.builtinFonts.at(7).descent(), -207);
        self.memory.set(self.builtinFonts.at(7).bbox().at(0), -170);
        self.memory.set(self.builtinFonts.at(7).bbox().at(1), -225);
        self.memory.set(self.builtinFonts.at(7).bbox().at(2), 1116);
        self.memory.set(self.builtinFonts.at(7).bbox().at(3), 931);
        self.memory.set(self.builtinFonts.at(8).name(), c!(b"Symbol"));
        self.memory.set(self.builtinFonts.at(8).defaultBaseEnc(), self.symbolEncoding);
        self.memory.set(self.builtinFonts.at(8).ascent(), 1010);
        self.memory.set(self.builtinFonts.at(8).descent(), -293);
        self.memory.set(self.builtinFonts.at(8).bbox().at(0), -180);
        self.memory.set(self.builtinFonts.at(8).bbox().at(1), -293);
        self.memory.set(self.builtinFonts.at(8).bbox().at(2), 1090);
        self.memory.set(self.builtinFonts.at(8).bbox().at(3), 1010);
        self.memory.set(self.builtinFonts.at(9).name(), c!(b"Times-Bold"));
        self.memory.set(self.builtinFonts.at(9).defaultBaseEnc(), self.standardEncoding);
        self.memory.set(self.builtinFonts.at(9).ascent(), 683);
        self.memory.set(self.builtinFonts.at(9).descent(), -217);
        self.memory.set(self.builtinFonts.at(9).bbox().at(0), -168);
        self.memory.set(self.builtinFonts.at(9).bbox().at(1), -218);
        self.memory.set(self.builtinFonts.at(9).bbox().at(2), 1000);
        self.memory.set(self.builtinFonts.at(9).bbox().at(3), 935);
        self.memory.set(self.builtinFonts.at(10).name(), c!(b"Times-BoldItalic"));
        self.memory.set(self.builtinFonts.at(10).defaultBaseEnc(), self.standardEncoding);
        self.memory.set(self.builtinFonts.at(10).ascent(), 683);
        self.memory.set(self.builtinFonts.at(10).descent(), -217);
        self.memory.set(self.builtinFonts.at(10).bbox().at(0), -200);
        self.memory.set(self.builtinFonts.at(10).bbox().at(1), -218);
        self.memory.set(self.builtinFonts.at(10).bbox().at(2), 996);
        self.memory.set(self.builtinFonts.at(10).bbox().at(3), 921);
        self.memory.set(self.builtinFonts.at(11).name(), c!(b"Times-Italic"));
        self.memory.set(self.builtinFonts.at(11).defaultBaseEnc(), self.standardEncoding);
        self.memory.set(self.builtinFonts.at(11).ascent(), 683);
        self.memory.set(self.builtinFonts.at(11).descent(), -217);
        self.memory.set(self.builtinFonts.at(11).bbox().at(0), -169);
        self.memory.set(self.builtinFonts.at(11).bbox().at(1), -217);
        self.memory.set(self.builtinFonts.at(11).bbox().at(2), 1010);
        self.memory.set(self.builtinFonts.at(11).bbox().at(3), 883);
        self.memory.set(self.builtinFonts.at(12).name(), c!(b"Times-Roman"));
        self.memory.set(self.builtinFonts.at(12).defaultBaseEnc(), self.standardEncoding);
        self.memory.set(self.builtinFonts.at(12).ascent(), 683);
        self.memory.set(self.builtinFonts.at(12).descent(), -217);
        self.memory.set(self.builtinFonts.at(12).bbox().at(0), -168);
        self.memory.set(self.builtinFonts.at(12).bbox().at(1), -218);
        self.memory.set(self.builtinFonts.at(12).bbox().at(2), 1000);
        self.memory.set(self.builtinFonts.at(12).bbox().at(3), 898);
        self.memory.set(self.builtinFonts.at(13).name(), c!(b"ZapfDingbats"));
        self.memory.set(self.builtinFonts.at(13).defaultBaseEnc(), self.zapfDingbatsEncoding);
        self.memory.set(self.builtinFonts.at(13).ascent(), 820);
        self.memory.set(self.builtinFonts.at(13).descent(), -143);
        self.memory.set(self.builtinFonts.at(13).bbox().at(0), -1);
        self.memory.set(self.builtinFonts.at(13).bbox().at(1), -143);
        self.memory.set(self.builtinFonts.at(13).bbox().at(2), 981);
        self.memory.set(self.builtinFonts.at(13).bbox().at(3), 820);
        self.memory.set(self.builtinFontSubst.at(0), self.builtinFonts);
        self.memory.set(self.builtinFontSubst.at(1), self.builtinFonts.at(3));
        self.memory.set(self.builtinFontSubst.at(2), self.builtinFonts.at(1));
        self.memory.set(self.builtinFontSubst.at(3), self.builtinFonts.at(2));
        self.memory.set(self.builtinFontSubst.at(4), self.builtinFonts.at(4));
        self.memory.set(self.builtinFontSubst.at(5), self.builtinFonts.at(7));
        self.memory.set(self.builtinFontSubst.at(6), self.builtinFonts.at(5));
        self.memory.set(self.builtinFontSubst.at(7), self.builtinFonts.at(6));
        self.memory.set(self.builtinFontSubst.at(8), self.builtinFonts.at(12));
        self.memory.set(self.builtinFontSubst.at(9), self.builtinFonts.at(11));
        self.memory.set(self.builtinFontSubst.at(10), self.builtinFonts.at(9));
        self.memory.set(self.builtinFontSubst.at(11), self.builtinFonts.at(10));
        {
            static ROWS: [(Ptr<i8>, u16); 315] = [
                (c!(b"odieresis"), 600), (c!(b"M"), 600), (c!(b"Ograve"), 600), (c!(b"T"), 600),
                (c!(b"amacron"), 600), (c!(b"Ncommaaccent"), 600), (c!(b"numbersign"), 600), (c!(b"emacron"), 600),
                (c!(b"divide"), 600), (c!(b"fl"), 600), (c!(b"E"), 600), (c!(b"quotedblbase"), 600),
                (c!(b"guillemotleft"), 600), (c!(b"endash"), 600), (c!(b"w"), 600), (c!(b"twosuperior"), 600),
                (c!(b"eth"), 600), (c!(b"space"), 600), (c!(b"Thorn"), 600), (c!(b"ecaron"), 600),
                (c!(b"brokenbar"), 600), (c!(b"Aogonek"), 600), (c!(b"commaaccent"), 600), (c!(b"W"), 600),
                (c!(b"bracketright"), 600), (c!(b"germandbls"), 600), (c!(b"Ugrave"), 600), (c!(b"thorn"), 600),
                (c!(b"zero"), 600), (c!(b"udieresis"), 600), (c!(b"period"), 600), (c!(b"scedilla"), 600),
                (c!(b"Ccedilla"), 600), (c!(b"Igrave"), 600), (c!(b"Ocircumflex"), 600), (c!(b"F"), 600),
                (c!(b"Uring"), 600), (c!(b"perthousand"), 600), (c!(b"Edotaccent"), 600), (c!(b"acircumflex"), 600),
                (c!(b"G"), 600), (c!(b"circumflex"), 600), (c!(b"Zcaron"), 600), (c!(b"ogonek"), 600),
                (c!(b"idieresis"), 600), (c!(b"cent"), 600), (c!(b"ae"), 600), (c!(b"less"), 600),
                (c!(b"ocircumflex"), 600), (c!(b"minus"), 600), (c!(b"four"), 600), (c!(b"dollar"), 600),
                (c!(b"Tcommaaccent"), 600), (c!(b"dotaccent"), 600), (c!(b"Nacute"), 600), (c!(b"v"), 600),
                (c!(b"Kcommaaccent"), 600), (c!(b"imacron"), 600), (c!(b"rcommaaccent"), 600), (c!(b"tilde"), 600),
                (c!(b"underscore"), 600), (c!(b"racute"), 600), (c!(b"mu"), 600), (c!(b"D"), 600),
                (c!(b"Ccaron"), 600), (c!(b"j"), 600), (c!(b"hungarumlaut"), 600), (c!(b"Y"), 600),
                (c!(b"yen"), 600), (c!(b"ccaron"), 600), (c!(b"lessequal"), 600), (c!(b"Ucircumflex"), 600),
                (c!(b"Omacron"), 600), (c!(b"quotesinglbase"), 600), (c!(b"Scedilla"), 600), (c!(b"grave"), 600),
                (c!(b"parenleft"), 600), (c!(b"nine"), 600), (c!(b"currency"), 600), (c!(b"radical"), 600),
                (c!(b"Ntilde"), 600), (c!(b"p"), 600), (c!(b"dotlessi"), 600), (c!(b"cedilla"), 600),
                (c!(b"Idotaccent"), 600), (c!(b"plusminus"), 600), (c!(b"Eth"), 600), (c!(b"quotedblright"), 600),
                (c!(b"ccedilla"), 600), (c!(b"colon"), 600), (c!(b"g"), 600), (c!(b"oe"), 600),
                (c!(b"Odieresis"), 600), (c!(b"five"), 600), (c!(b"asciicircum"), 600), (c!(b"X"), 600),
                (c!(b"emdash"), 600), (c!(b"Egrave"), 600), (c!(b"aogonek"), 600), (c!(b"ring"), 600),
                (c!(b"Dcaron"), 600), (c!(b"ecircumflex"), 600), (c!(b"Z"), 600), (c!(b"breve"), 600),
                (c!(b"Amacron"), 600), (c!(b"zcaron"), 600), (c!(b"paragraph"), 600), (c!(b"lcaron"), 600),
                (c!(b"Ydieresis"), 600), (c!(b"aring"), 600), (c!(b"iogonek"), 600), (c!(b"florin"), 600),
                (c!(b"Euro"), 600), (c!(b"Scaron"), 600), (c!(b"degree"), 600), (c!(b"section"), 600),
                (c!(b"K"), 600), (c!(b"Aacute"), 600), (c!(b"Scommaaccent"), 600), (c!(b"b"), 600),
                (c!(b"greater"), 600), (c!(b"asterisk"), 600), (c!(b"scommaaccent"), 600), (c!(b"Emacron"), 600),
                (c!(b"onesuperior"), 600), (c!(b"percent"), 600), (c!(b"o"), 600), (c!(b"icircumflex"), 600),
                (c!(b"iacute"), 600), (c!(b"e"), 600), (c!(b"Imacron"), 600), (c!(b"abreve"), 600), (c!(b"N"), 600),
                (c!(b"equal"), 600), (c!(b"dagger"), 600), (c!(b"u"), 600), (c!(b"C"), 600), (c!(b"l"), 600),
                (c!(b"q"), 600), (c!(b"quoteleft"), 600), (c!(b"registered"), 600), (c!(b"Gcommaaccent"), 600),
                (c!(b"Racute"), 600), (c!(b"k"), 600), (c!(b"copyright"), 600), (c!(b"onehalf"), 600),
                (c!(b"lcommaaccent"), 600), (c!(b"uhungarumlaut"), 600), (c!(b"gbreve"), 600), (c!(b"n"), 600),
                (c!(b"Ecaron"), 600), (c!(b"zdotaccent"), 600), (c!(b"threesuperior"), 600), (c!(b"Uacute"), 600),
                (c!(b"Zacute"), 600), (c!(b"atilde"), 600), (c!(b"fraction"), 600), (c!(b"Adieresis"), 600),
                (c!(b"Sacute"), 600), (c!(b"asciitilde"), 600), (c!(b"lacute"), 600), (c!(b"Uogonek"), 600),
                (c!(b"caron"), 600), (c!(b"Lslash"), 600), (c!(b"sterling"), 600), (c!(b"H"), 600), (c!(b"at"), 600),
                (c!(b"greaterequal"), 600), (c!(b"J"), 600), (c!(b"threequarters"), 600),
                (c!(b"ohungarumlaut"), 600), (c!(b"Ecircumflex"), 600), (c!(b"L"), 600), (c!(b"Agrave"), 600),
                (c!(b"exclam"), 600), (c!(b"AE"), 600), (c!(b"notequal"), 600), (c!(b"oslash"), 600),
                (c!(b"Acircumflex"), 600), (c!(b"ograve"), 600), (c!(b"Rcommaaccent"), 600), (c!(b"Lacute"), 600),
                (c!(b"Idieresis"), 600), (c!(b"sacute"), 600), (c!(b"f"), 600), (c!(b"gcommaaccent"), 600),
                (c!(b"bracketleft"), 600), (c!(b"Ohungarumlaut"), 600), (c!(b"otilde"), 600),
                (c!(b"parenright"), 600), (c!(b"questiondown"), 600), (c!(b"Lcaron"), 600),
                (c!(b"ordmasculine"), 600), (c!(b"backslash"), 600), (c!(b"Eogonek"), 600), (c!(b"macron"), 600),
                (c!(b"three"), 600), (c!(b"slash"), 600), (c!(b"r"), 600), (c!(b"ucircumflex"), 600),
                (c!(b"zacute"), 600), (c!(b"Umacron"), 600), (c!(b"adieresis"), 600), (c!(b"ncaron"), 600),
                (c!(b"V"), 600), (c!(b"lozenge"), 600), (c!(b"exclamdown"), 600), (c!(b"Q"), 600),
                (c!(b"uogonek"), 600), (c!(b"quoteright"), 600), (c!(b"guilsinglright"), 600),
                (c!(b"semicolon"), 600), (c!(b"egrave"), 600), (c!(b"s"), 600), (c!(b"uring"), 600), (c!(b"z"), 600),
                (c!(b"Uhungarumlaut"), 600), (c!(b"I"), 600), (c!(b"one"), 600), (c!(b"eight"), 600),
                (c!(b"periodcentered"), 600), (c!(b"d"), 600), (c!(b"c"), 600), (c!(b"agrave"), 600),
                (c!(b"ellipsis"), 600), (c!(b"Aring"), 600), (c!(b"t"), 600), (c!(b"quotedbl"), 600),
                (c!(b"Oacute"), 600), (c!(b"edotaccent"), 600), (c!(b"six"), 600), (c!(b"lslash"), 600),
                (c!(b"P"), 600), (c!(b"i"), 600), (c!(b"multiply"), 600), (c!(b"bar"), 600),
                (c!(b"quotesingle"), 600), (c!(b"acute"), 600), (c!(b"braceright"), 600), (c!(b"braceleft"), 600),
                (c!(b"onequarter"), 600), (c!(b"Atilde"), 600), (c!(b"Edieresis"), 600), (c!(b"oacute"), 600),
                (c!(b"Yacute"), 600), (c!(b"daggerdbl"), 600), (c!(b"ncommaaccent"), 600), (c!(b"logicalnot"), 600),
                (c!(b"tcommaaccent"), 600), (c!(b"Dcroat"), 600), (c!(b"cacute"), 600), (c!(b"tcaron"), 600),
                (c!(b"rcaron"), 600), (c!(b"Iogonek"), 600), (c!(b"y"), 600), (c!(b"edieresis"), 600),
                (c!(b"x"), 600), (c!(b"Ncaron"), 600), (c!(b"OE"), 600), (c!(b"m"), 600), (c!(b"U"), 600),
                (c!(b"partialdiff"), 600), (c!(b"dcroat"), 600), (c!(b"igrave"), 600), (c!(b"summation"), 600),
                (c!(b"question"), 600), (c!(b"A"), 600), (c!(b"Cacute"), 600), (c!(b"h"), 600),
                (c!(b"guilsinglleft"), 600), (c!(b"plus"), 600), (c!(b"Otilde"), 600), (c!(b"umacron"), 600),
                (c!(b"Tcaron"), 600), (c!(b"aacute"), 600), (c!(b"B"), 600), (c!(b"R"), 600),
                (c!(b"ydieresis"), 600), (c!(b"Rcaron"), 600), (c!(b"kcommaaccent"), 600), (c!(b"yacute"), 600),
                (c!(b"dcaron"), 600), (c!(b"ugrave"), 600), (c!(b"a"), 600), (c!(b"hyphen"), 600),
                (c!(b"Oslash"), 600), (c!(b"comma"), 600), (c!(b"Delta"), 600), (c!(b"omacron"), 600),
                (c!(b"Gbreve"), 600), (c!(b"S"), 600), (c!(b"quotedblleft"), 600), (c!(b"ordfeminine"), 600),
                (c!(b"ampersand"), 600), (c!(b"trademark"), 600), (c!(b"Lcommaaccent"), 600), (c!(b"ntilde"), 600),
                (c!(b"fi"), 600), (c!(b"dieresis"), 600), (c!(b"Eacute"), 600), (c!(b"nacute"), 600),
                (c!(b"O"), 600), (c!(b"Icircumflex"), 600), (c!(b"Udieresis"), 600), (c!(b"Abreve"), 600),
                (c!(b"Iacute"), 600), (c!(b"uacute"), 600), (c!(b"two"), 600), (c!(b"seven"), 600),
                (c!(b"scaron"), 600), (c!(b"guillemotright"), 600), (c!(b"bullet"), 600), (c!(b"eogonek"), 600),
                (c!(b"eacute"), 600), (c!(b"Zdotaccent"), 600),
            ];
            for (i, &(name, width)) in (0..).zip(&ROWS) {
                self.memory.set(self.courierWidthsTab.at(i).name(), name);
                self.memory.set(self.courierWidthsTab.at(i).width(), width);
            }
        }
        {
            static ROWS: [(Ptr<i8>, u16); 315] = [
                (c!(b"t"), 600), (c!(b"quotedbl"), 600), (c!(b"Oacute"), 600), (c!(b"agrave"), 600),
                (c!(b"ellipsis"), 600), (c!(b"Aring"), 600), (c!(b"eight"), 600), (c!(b"I"), 600), (c!(b"one"), 600),
                (c!(b"periodcentered"), 600), (c!(b"c"), 600), (c!(b"d"), 600), (c!(b"egrave"), 600),
                (c!(b"uring"), 600), (c!(b"s"), 600), (c!(b"z"), 600), (c!(b"Uhungarumlaut"), 600),
                (c!(b"uogonek"), 600), (c!(b"quoteright"), 600), (c!(b"semicolon"), 600),
                (c!(b"guilsinglright"), 600), (c!(b"Umacron"), 600), (c!(b"zacute"), 600), (c!(b"ncaron"), 600),
                (c!(b"adieresis"), 600), (c!(b"lozenge"), 600), (c!(b"V"), 600), (c!(b"Q"), 600),
                (c!(b"exclamdown"), 600), (c!(b"three"), 600), (c!(b"slash"), 600), (c!(b"r"), 600),
                (c!(b"ucircumflex"), 600), (c!(b"macron"), 600), (c!(b"Eogonek"), 600), (c!(b"Lcaron"), 600),
                (c!(b"ordmasculine"), 600), (c!(b"questiondown"), 600), (c!(b"backslash"), 600),
                (c!(b"gcommaaccent"), 600), (c!(b"Ohungarumlaut"), 600), (c!(b"bracketleft"), 600),
                (c!(b"otilde"), 600), (c!(b"parenright"), 600), (c!(b"f"), 600), (c!(b"Lacute"), 600),
                (c!(b"Idieresis"), 600), (c!(b"sacute"), 600), (c!(b"Rcommaaccent"), 600), (c!(b"ograve"), 600),
                (c!(b"threequarters"), 600), (c!(b"J"), 600), (c!(b"ohungarumlaut"), 600), (c!(b"Ecircumflex"), 600),
                (c!(b"L"), 600), (c!(b"notequal"), 600), (c!(b"exclam"), 600), (c!(b"Agrave"), 600),
                (c!(b"AE"), 600), (c!(b"Acircumflex"), 600), (c!(b"oslash"), 600), (c!(b"Uogonek"), 600),
                (c!(b"caron"), 600), (c!(b"Lslash"), 600), (c!(b"lacute"), 600), (c!(b"sterling"), 600),
                (c!(b"H"), 600), (c!(b"at"), 600), (c!(b"greaterequal"), 600), (c!(b"asciitilde"), 600),
                (c!(b"Uacute"), 600), (c!(b"atilde"), 600), (c!(b"Zacute"), 600), (c!(b"fraction"), 600),
                (c!(b"Adieresis"), 600), (c!(b"Sacute"), 600), (c!(b"scaron"), 600), (c!(b"guillemotright"), 600),
                (c!(b"bullet"), 600), (c!(b"eogonek"), 600), (c!(b"eacute"), 600), (c!(b"Zdotaccent"), 600),
                (c!(b"Abreve"), 600), (c!(b"Udieresis"), 600), (c!(b"Iacute"), 600), (c!(b"two"), 600),
                (c!(b"uacute"), 600), (c!(b"seven"), 600), (c!(b"dieresis"), 600), (c!(b"Eacute"), 600),
                (c!(b"O"), 600), (c!(b"Icircumflex"), 600), (c!(b"nacute"), 600), (c!(b"trademark"), 600),
                (c!(b"ampersand"), 600), (c!(b"Lcommaaccent"), 600), (c!(b"ntilde"), 600), (c!(b"fi"), 600),
                (c!(b"quotedblleft"), 600), (c!(b"ordfeminine"), 600), (c!(b"omacron"), 600), (c!(b"comma"), 600),
                (c!(b"Delta"), 600), (c!(b"Gbreve"), 600), (c!(b"S"), 600), (c!(b"B"), 600),
                (c!(b"kcommaaccent"), 600), (c!(b"Rcaron"), 600), (c!(b"yacute"), 600), (c!(b"ydieresis"), 600),
                (c!(b"R"), 600), (c!(b"ugrave"), 600), (c!(b"dcaron"), 600), (c!(b"Oslash"), 600),
                (c!(b"hyphen"), 600), (c!(b"a"), 600), (c!(b"Otilde"), 600), (c!(b"umacron"), 600),
                (c!(b"Tcaron"), 600), (c!(b"aacute"), 600), (c!(b"guilsinglleft"), 600), (c!(b"Cacute"), 600),
                (c!(b"h"), 600), (c!(b"plus"), 600), (c!(b"igrave"), 600), (c!(b"dcroat"), 600),
                (c!(b"question"), 600), (c!(b"summation"), 600), (c!(b"A"), 600), (c!(b"x"), 600),
                (c!(b"edieresis"), 600), (c!(b"Iogonek"), 600), (c!(b"y"), 600), (c!(b"Ncaron"), 600),
                (c!(b"m"), 600), (c!(b"OE"), 600), (c!(b"partialdiff"), 600), (c!(b"U"), 600),
                (c!(b"ncommaaccent"), 600), (c!(b"tcommaaccent"), 600), (c!(b"logicalnot"), 600),
                (c!(b"cacute"), 600), (c!(b"Dcroat"), 600), (c!(b"tcaron"), 600), (c!(b"rcaron"), 600),
                (c!(b"Atilde"), 600), (c!(b"Edieresis"), 600), (c!(b"Yacute"), 600), (c!(b"oacute"), 600),
                (c!(b"daggerdbl"), 600), (c!(b"braceleft"), 600), (c!(b"braceright"), 600), (c!(b"acute"), 600),
                (c!(b"onequarter"), 600), (c!(b"i"), 600), (c!(b"multiply"), 600), (c!(b"quotesingle"), 600),
                (c!(b"bar"), 600), (c!(b"six"), 600), (c!(b"edotaccent"), 600), (c!(b"lslash"), 600),
                (c!(b"P"), 600), (c!(b"parenleft"), 600), (c!(b"currency"), 600), (c!(b"nine"), 600),
                (c!(b"quotesinglbase"), 600), (c!(b"grave"), 600), (c!(b"Scedilla"), 600), (c!(b"ccaron"), 600),
                (c!(b"Ucircumflex"), 600), (c!(b"lessequal"), 600), (c!(b"Omacron"), 600),
                (c!(b"hungarumlaut"), 600), (c!(b"Ccaron"), 600), (c!(b"j"), 600), (c!(b"Y"), 600),
                (c!(b"yen"), 600), (c!(b"rcommaaccent"), 600), (c!(b"Kcommaaccent"), 600), (c!(b"imacron"), 600),
                (c!(b"tilde"), 600), (c!(b"underscore"), 600), (c!(b"mu"), 600), (c!(b"D"), 600),
                (c!(b"racute"), 600), (c!(b"Tcommaaccent"), 600), (c!(b"dollar"), 600), (c!(b"Nacute"), 600),
                (c!(b"v"), 600), (c!(b"dotaccent"), 600), (c!(b"cent"), 600), (c!(b"ae"), 600),
                (c!(b"ocircumflex"), 600), (c!(b"less"), 600), (c!(b"minus"), 600), (c!(b"four"), 600),
                (c!(b"circumflex"), 600), (c!(b"Zcaron"), 600), (c!(b"ogonek"), 600), (c!(b"idieresis"), 600),
                (c!(b"G"), 600), (c!(b"F"), 600), (c!(b"Ocircumflex"), 600), (c!(b"Uring"), 600),
                (c!(b"perthousand"), 600), (c!(b"Edotaccent"), 600), (c!(b"acircumflex"), 600), (c!(b"zero"), 600),
                (c!(b"period"), 600), (c!(b"scedilla"), 600), (c!(b"udieresis"), 600), (c!(b"Ccedilla"), 600),
                (c!(b"Igrave"), 600), (c!(b"commaaccent"), 600), (c!(b"W"), 600), (c!(b"bracketright"), 600),
                (c!(b"Ugrave"), 600), (c!(b"germandbls"), 600), (c!(b"thorn"), 600), (c!(b"w"), 600),
                (c!(b"Thorn"), 600), (c!(b"space"), 600), (c!(b"eth"), 600), (c!(b"twosuperior"), 600),
                (c!(b"ecaron"), 600), (c!(b"Aogonek"), 600), (c!(b"brokenbar"), 600), (c!(b"fl"), 600),
                (c!(b"E"), 600), (c!(b"quotedblbase"), 600), (c!(b"guillemotleft"), 600), (c!(b"endash"), 600),
                (c!(b"amacron"), 600), (c!(b"Ncommaaccent"), 600), (c!(b"numbersign"), 600), (c!(b"divide"), 600),
                (c!(b"emacron"), 600), (c!(b"M"), 600), (c!(b"odieresis"), 600), (c!(b"Ograve"), 600),
                (c!(b"T"), 600), (c!(b"n"), 600), (c!(b"Ecaron"), 600), (c!(b"threesuperior"), 600),
                (c!(b"zdotaccent"), 600), (c!(b"lcommaaccent"), 600), (c!(b"onehalf"), 600), (c!(b"gbreve"), 600),
                (c!(b"uhungarumlaut"), 600), (c!(b"Racute"), 600), (c!(b"k"), 600), (c!(b"copyright"), 600),
                (c!(b"quoteleft"), 600), (c!(b"registered"), 600), (c!(b"Gcommaaccent"), 600), (c!(b"equal"), 600),
                (c!(b"dagger"), 600), (c!(b"N"), 600), (c!(b"C"), 600), (c!(b"u"), 600), (c!(b"q"), 600),
                (c!(b"l"), 600), (c!(b"icircumflex"), 600), (c!(b"Imacron"), 600), (c!(b"abreve"), 600),
                (c!(b"e"), 600), (c!(b"iacute"), 600), (c!(b"percent"), 600), (c!(b"o"), 600), (c!(b"greater"), 600),
                (c!(b"Emacron"), 600), (c!(b"asterisk"), 600), (c!(b"scommaaccent"), 600), (c!(b"onesuperior"), 600),
                (c!(b"K"), 600), (c!(b"Scommaaccent"), 600), (c!(b"Aacute"), 600), (c!(b"b"), 600),
                (c!(b"Euro"), 600), (c!(b"florin"), 600), (c!(b"iogonek"), 600), (c!(b"section"), 600),
                (c!(b"Scaron"), 600), (c!(b"degree"), 600), (c!(b"lcaron"), 600), (c!(b"paragraph"), 600),
                (c!(b"zcaron"), 600), (c!(b"aring"), 600), (c!(b"Ydieresis"), 600), (c!(b"Dcaron"), 600),
                (c!(b"Z"), 600), (c!(b"ecircumflex"), 600), (c!(b"Amacron"), 600), (c!(b"breve"), 600),
                (c!(b"emdash"), 600), (c!(b"Egrave"), 600), (c!(b"aogonek"), 600), (c!(b"ring"), 600),
                (c!(b"Odieresis"), 600), (c!(b"oe"), 600), (c!(b"five"), 600), (c!(b"X"), 600),
                (c!(b"asciicircum"), 600), (c!(b"plusminus"), 600), (c!(b"Idotaccent"), 600), (c!(b"cedilla"), 600),
                (c!(b"quotedblright"), 600), (c!(b"Eth"), 600), (c!(b"colon"), 600), (c!(b"g"), 600),
                (c!(b"ccedilla"), 600), (c!(b"radical"), 600), (c!(b"Ntilde"), 600), (c!(b"dotlessi"), 600),
                (c!(b"p"), 600),
            ];
            for (i, &(name, width)) in (0..).zip(&ROWS) {
                self.memory.set(self.courierBoldWidthsTab.at(i).name(), name);
                self.memory.set(self.courierBoldWidthsTab.at(i).width(), width);
            }
        }
        {
            static ROWS: [(Ptr<i8>, u16); 315] = [
                (c!(b"greater"), 600), (c!(b"asterisk"), 600), (c!(b"Emacron"), 600), (c!(b"scommaaccent"), 600),
                (c!(b"onesuperior"), 600), (c!(b"percent"), 600), (c!(b"o"), 600), (c!(b"icircumflex"), 600),
                (c!(b"iacute"), 600), (c!(b"e"), 600), (c!(b"Imacron"), 600), (c!(b"abreve"), 600), (c!(b"N"), 600),
                (c!(b"equal"), 600), (c!(b"dagger"), 600), (c!(b"u"), 600), (c!(b"C"), 600), (c!(b"l"), 600),
                (c!(b"q"), 600), (c!(b"quoteleft"), 600), (c!(b"registered"), 600), (c!(b"Gcommaaccent"), 600),
                (c!(b"Racute"), 600), (c!(b"k"), 600), (c!(b"copyright"), 600), (c!(b"onehalf"), 600),
                (c!(b"lcommaaccent"), 600), (c!(b"uhungarumlaut"), 600), (c!(b"gbreve"), 600), (c!(b"n"), 600),
                (c!(b"Ecaron"), 600), (c!(b"zdotaccent"), 600), (c!(b"threesuperior"), 600), (c!(b"radical"), 600),
                (c!(b"Ntilde"), 600), (c!(b"p"), 600), (c!(b"dotlessi"), 600), (c!(b"cedilla"), 600),
                (c!(b"Idotaccent"), 600), (c!(b"plusminus"), 600), (c!(b"Eth"), 600), (c!(b"quotedblright"), 600),
                (c!(b"ccedilla"), 600), (c!(b"g"), 600), (c!(b"colon"), 600), (c!(b"oe"), 600),
                (c!(b"Odieresis"), 600), (c!(b"five"), 600), (c!(b"asciicircum"), 600), (c!(b"X"), 600),
                (c!(b"emdash"), 600), (c!(b"aogonek"), 600), (c!(b"Egrave"), 600), (c!(b"ring"), 600),
                (c!(b"Dcaron"), 600), (c!(b"ecircumflex"), 600), (c!(b"Z"), 600), (c!(b"breve"), 600),
                (c!(b"Amacron"), 600), (c!(b"paragraph"), 600), (c!(b"zcaron"), 600), (c!(b"lcaron"), 600),
                (c!(b"Ydieresis"), 600), (c!(b"aring"), 600), (c!(b"iogonek"), 600), (c!(b"florin"), 600),
                (c!(b"Euro"), 600), (c!(b"Scaron"), 600), (c!(b"degree"), 600), (c!(b"section"), 600),
                (c!(b"K"), 600), (c!(b"Aacute"), 600), (c!(b"Scommaaccent"), 600), (c!(b"b"), 600),
                (c!(b"circumflex"), 600), (c!(b"Zcaron"), 600), (c!(b"ogonek"), 600), (c!(b"idieresis"), 600),
                (c!(b"ae"), 600), (c!(b"cent"), 600), (c!(b"less"), 600), (c!(b"ocircumflex"), 600),
                (c!(b"minus"), 600), (c!(b"four"), 600), (c!(b"Tcommaaccent"), 600), (c!(b"dollar"), 600),
                (c!(b"dotaccent"), 600), (c!(b"v"), 600), (c!(b"Nacute"), 600), (c!(b"Kcommaaccent"), 600),
                (c!(b"imacron"), 600), (c!(b"rcommaaccent"), 600), (c!(b"tilde"), 600), (c!(b"underscore"), 600),
                (c!(b"racute"), 600), (c!(b"mu"), 600), (c!(b"D"), 600), (c!(b"Ccaron"), 600), (c!(b"j"), 600),
                (c!(b"hungarumlaut"), 600), (c!(b"Y"), 600), (c!(b"yen"), 600), (c!(b"ccaron"), 600),
                (c!(b"Ucircumflex"), 600), (c!(b"lessequal"), 600), (c!(b"Omacron"), 600),
                (c!(b"quotesinglbase"), 600), (c!(b"Scedilla"), 600), (c!(b"grave"), 600), (c!(b"parenleft"), 600),
                (c!(b"nine"), 600), (c!(b"currency"), 600), (c!(b"odieresis"), 600), (c!(b"M"), 600),
                (c!(b"Ograve"), 600), (c!(b"T"), 600), (c!(b"amacron"), 600), (c!(b"Ncommaaccent"), 600),
                (c!(b"numbersign"), 600), (c!(b"emacron"), 600), (c!(b"divide"), 600), (c!(b"fl"), 600),
                (c!(b"quotedblbase"), 600), (c!(b"E"), 600), (c!(b"guillemotleft"), 600), (c!(b"endash"), 600),
                (c!(b"w"), 600), (c!(b"eth"), 600), (c!(b"twosuperior"), 600), (c!(b"space"), 600),
                (c!(b"Thorn"), 600), (c!(b"ecaron"), 600), (c!(b"brokenbar"), 600), (c!(b"Aogonek"), 600),
                (c!(b"commaaccent"), 600), (c!(b"bracketright"), 600), (c!(b"W"), 600), (c!(b"germandbls"), 600),
                (c!(b"Ugrave"), 600), (c!(b"thorn"), 600), (c!(b"zero"), 600), (c!(b"udieresis"), 600),
                (c!(b"scedilla"), 600), (c!(b"period"), 600), (c!(b"Ccedilla"), 600), (c!(b"Igrave"), 600),
                (c!(b"F"), 600), (c!(b"Ocircumflex"), 600), (c!(b"Uring"), 600), (c!(b"perthousand"), 600),
                (c!(b"Edotaccent"), 600), (c!(b"acircumflex"), 600), (c!(b"G"), 600), (c!(b"Otilde"), 600),
                (c!(b"umacron"), 600), (c!(b"Tcaron"), 600), (c!(b"aacute"), 600), (c!(b"B"), 600),
                (c!(b"ydieresis"), 600), (c!(b"R"), 600), (c!(b"kcommaaccent"), 600), (c!(b"yacute"), 600),
                (c!(b"Rcaron"), 600), (c!(b"dcaron"), 600), (c!(b"ugrave"), 600), (c!(b"a"), 600),
                (c!(b"hyphen"), 600), (c!(b"Oslash"), 600), (c!(b"comma"), 600), (c!(b"Delta"), 600),
                (c!(b"omacron"), 600), (c!(b"Gbreve"), 600), (c!(b"S"), 600), (c!(b"quotedblleft"), 600),
                (c!(b"ordfeminine"), 600), (c!(b"ampersand"), 600), (c!(b"trademark"), 600),
                (c!(b"Lcommaaccent"), 600), (c!(b"ntilde"), 600), (c!(b"fi"), 600), (c!(b"dieresis"), 600),
                (c!(b"Eacute"), 600), (c!(b"nacute"), 600), (c!(b"O"), 600), (c!(b"Icircumflex"), 600),
                (c!(b"Udieresis"), 600), (c!(b"Abreve"), 600), (c!(b"Iacute"), 600), (c!(b"uacute"), 600),
                (c!(b"two"), 600), (c!(b"seven"), 600), (c!(b"scaron"), 600), (c!(b"guillemotright"), 600),
                (c!(b"eogonek"), 600), (c!(b"eacute"), 600), (c!(b"bullet"), 600), (c!(b"Zdotaccent"), 600),
                (c!(b"edotaccent"), 600), (c!(b"six"), 600), (c!(b"lslash"), 600), (c!(b"P"), 600),
                (c!(b"multiply"), 600), (c!(b"i"), 600), (c!(b"bar"), 600), (c!(b"quotesingle"), 600),
                (c!(b"acute"), 600), (c!(b"braceright"), 600), (c!(b"braceleft"), 600), (c!(b"onequarter"), 600),
                (c!(b"Atilde"), 600), (c!(b"Edieresis"), 600), (c!(b"Yacute"), 600), (c!(b"oacute"), 600),
                (c!(b"daggerdbl"), 600), (c!(b"ncommaaccent"), 600), (c!(b"logicalnot"), 600),
                (c!(b"tcommaaccent"), 600), (c!(b"Dcroat"), 600), (c!(b"cacute"), 600), (c!(b"rcaron"), 600),
                (c!(b"tcaron"), 600), (c!(b"y"), 600), (c!(b"Iogonek"), 600), (c!(b"edieresis"), 600),
                (c!(b"x"), 600), (c!(b"Ncaron"), 600), (c!(b"OE"), 600), (c!(b"m"), 600), (c!(b"U"), 600),
                (c!(b"partialdiff"), 600), (c!(b"dcroat"), 600), (c!(b"igrave"), 600), (c!(b"summation"), 600),
                (c!(b"question"), 600), (c!(b"A"), 600), (c!(b"h"), 600), (c!(b"Cacute"), 600),
                (c!(b"guilsinglleft"), 600), (c!(b"plus"), 600), (c!(b"ordmasculine"), 600), (c!(b"Lcaron"), 600),
                (c!(b"backslash"), 600), (c!(b"questiondown"), 600), (c!(b"macron"), 600), (c!(b"Eogonek"), 600),
                (c!(b"three"), 600), (c!(b"slash"), 600), (c!(b"ucircumflex"), 600), (c!(b"r"), 600),
                (c!(b"zacute"), 600), (c!(b"Umacron"), 600), (c!(b"adieresis"), 600), (c!(b"ncaron"), 600),
                (c!(b"V"), 600), (c!(b"lozenge"), 600), (c!(b"exclamdown"), 600), (c!(b"Q"), 600),
                (c!(b"quoteright"), 600), (c!(b"uogonek"), 600), (c!(b"guilsinglright"), 600),
                (c!(b"semicolon"), 600), (c!(b"egrave"), 600), (c!(b"s"), 600), (c!(b"uring"), 600),
                (c!(b"Uhungarumlaut"), 600), (c!(b"z"), 600), (c!(b"I"), 600), (c!(b"one"), 600),
                (c!(b"eight"), 600), (c!(b"periodcentered"), 600), (c!(b"d"), 600), (c!(b"c"), 600),
                (c!(b"agrave"), 600), (c!(b"ellipsis"), 600), (c!(b"Aring"), 600), (c!(b"t"), 600),
                (c!(b"quotedbl"), 600), (c!(b"Oacute"), 600), (c!(b"Uacute"), 600), (c!(b"Zacute"), 600),
                (c!(b"atilde"), 600), (c!(b"fraction"), 600), (c!(b"Adieresis"), 600), (c!(b"Sacute"), 600),
                (c!(b"asciitilde"), 600), (c!(b"lacute"), 600), (c!(b"Uogonek"), 600), (c!(b"Lslash"), 600),
                (c!(b"caron"), 600), (c!(b"sterling"), 600), (c!(b"H"), 600), (c!(b"greaterequal"), 600),
                (c!(b"at"), 600), (c!(b"J"), 600), (c!(b"threequarters"), 600), (c!(b"ohungarumlaut"), 600),
                (c!(b"Ecircumflex"), 600), (c!(b"L"), 600), (c!(b"AE"), 600), (c!(b"Agrave"), 600),
                (c!(b"exclam"), 600), (c!(b"notequal"), 600), (c!(b"oslash"), 600), (c!(b"Acircumflex"), 600),
                (c!(b"Rcommaaccent"), 600), (c!(b"ograve"), 600), (c!(b"Lacute"), 600), (c!(b"Idieresis"), 600),
                (c!(b"sacute"), 600), (c!(b"f"), 600), (c!(b"gcommaaccent"), 600), (c!(b"bracketleft"), 600),
                (c!(b"Ohungarumlaut"), 600), (c!(b"otilde"), 600), (c!(b"parenright"), 600),
            ];
            for (i, &(name, width)) in (0..).zip(&ROWS) {
                self.memory.set(self.courierBoldObliqueWidthsTab.at(i).name(), name);
                self.memory.set(self.courierBoldObliqueWidthsTab.at(i).width(), width);
            }
        }
        {
            static ROWS: [(Ptr<i8>, u16); 315] = [
                (c!(b"ecaron"), 600), (c!(b"brokenbar"), 600), (c!(b"Aogonek"), 600), (c!(b"w"), 600),
                (c!(b"Thorn"), 600), (c!(b"space"), 600), (c!(b"eth"), 600), (c!(b"twosuperior"), 600),
                (c!(b"guillemotleft"), 600), (c!(b"endash"), 600), (c!(b"fl"), 600), (c!(b"E"), 600),
                (c!(b"quotedblbase"), 600), (c!(b"numbersign"), 600), (c!(b"divide"), 600), (c!(b"emacron"), 600),
                (c!(b"amacron"), 600), (c!(b"Ncommaaccent"), 600), (c!(b"T"), 600), (c!(b"M"), 600),
                (c!(b"odieresis"), 600), (c!(b"Ograve"), 600), (c!(b"G"), 600), (c!(b"perthousand"), 600),
                (c!(b"Edotaccent"), 600), (c!(b"acircumflex"), 600), (c!(b"Ocircumflex"), 600), (c!(b"F"), 600),
                (c!(b"Uring"), 600), (c!(b"Ccedilla"), 600), (c!(b"Igrave"), 600), (c!(b"zero"), 600),
                (c!(b"scedilla"), 600), (c!(b"period"), 600), (c!(b"udieresis"), 600), (c!(b"Ugrave"), 600),
                (c!(b"germandbls"), 600), (c!(b"thorn"), 600), (c!(b"commaaccent"), 600), (c!(b"W"), 600),
                (c!(b"bracketright"), 600), (c!(b"underscore"), 600), (c!(b"D"), 600), (c!(b"mu"), 600),
                (c!(b"racute"), 600), (c!(b"rcommaaccent"), 600), (c!(b"imacron"), 600), (c!(b"Kcommaaccent"), 600),
                (c!(b"tilde"), 600), (c!(b"Tcommaaccent"), 600), (c!(b"dollar"), 600), (c!(b"v"), 600),
                (c!(b"Nacute"), 600), (c!(b"dotaccent"), 600), (c!(b"ocircumflex"), 600), (c!(b"less"), 600),
                (c!(b"minus"), 600), (c!(b"four"), 600), (c!(b"ae"), 600), (c!(b"cent"), 600), (c!(b"ogonek"), 600),
                (c!(b"idieresis"), 600), (c!(b"circumflex"), 600), (c!(b"Zcaron"), 600), (c!(b"currency"), 600),
                (c!(b"nine"), 600), (c!(b"parenleft"), 600), (c!(b"grave"), 600), (c!(b"Scedilla"), 600),
                (c!(b"quotesinglbase"), 600), (c!(b"lessequal"), 600), (c!(b"Omacron"), 600),
                (c!(b"Ucircumflex"), 600), (c!(b"ccaron"), 600), (c!(b"yen"), 600), (c!(b"Y"), 600),
                (c!(b"hungarumlaut"), 600), (c!(b"Ccaron"), 600), (c!(b"j"), 600), (c!(b"aogonek"), 600),
                (c!(b"Egrave"), 600), (c!(b"ring"), 600), (c!(b"emdash"), 600), (c!(b"five"), 600), (c!(b"X"), 600),
                (c!(b"asciicircum"), 600), (c!(b"Odieresis"), 600), (c!(b"oe"), 600), (c!(b"colon"), 600),
                (c!(b"g"), 600), (c!(b"ccedilla"), 600), (c!(b"plusminus"), 600), (c!(b"cedilla"), 600),
                (c!(b"Idotaccent"), 600), (c!(b"quotedblright"), 600), (c!(b"Eth"), 600), (c!(b"dotlessi"), 600),
                (c!(b"p"), 600), (c!(b"radical"), 600), (c!(b"Ntilde"), 600), (c!(b"Scommaaccent"), 600),
                (c!(b"Aacute"), 600), (c!(b"b"), 600), (c!(b"K"), 600), (c!(b"section"), 600), (c!(b"degree"), 600),
                (c!(b"Scaron"), 600), (c!(b"Euro"), 600), (c!(b"florin"), 600), (c!(b"iogonek"), 600),
                (c!(b"lcaron"), 600), (c!(b"paragraph"), 600), (c!(b"zcaron"), 600), (c!(b"aring"), 600),
                (c!(b"Ydieresis"), 600), (c!(b"Amacron"), 600), (c!(b"breve"), 600), (c!(b"Dcaron"), 600),
                (c!(b"Z"), 600), (c!(b"ecircumflex"), 600), (c!(b"q"), 600), (c!(b"l"), 600), (c!(b"dagger"), 600),
                (c!(b"equal"), 600), (c!(b"N"), 600), (c!(b"C"), 600), (c!(b"u"), 600), (c!(b"abreve"), 600),
                (c!(b"Imacron"), 600), (c!(b"iacute"), 600), (c!(b"e"), 600), (c!(b"icircumflex"), 600),
                (c!(b"percent"), 600), (c!(b"o"), 600), (c!(b"asterisk"), 600), (c!(b"Emacron"), 600),
                (c!(b"scommaaccent"), 600), (c!(b"onesuperior"), 600), (c!(b"greater"), 600), (c!(b"Ecaron"), 600),
                (c!(b"threesuperior"), 600), (c!(b"zdotaccent"), 600), (c!(b"n"), 600), (c!(b"lcommaaccent"), 600),
                (c!(b"onehalf"), 600), (c!(b"gbreve"), 600), (c!(b"uhungarumlaut"), 600), (c!(b"k"), 600),
                (c!(b"copyright"), 600), (c!(b"Racute"), 600), (c!(b"Gcommaaccent"), 600), (c!(b"quoteleft"), 600),
                (c!(b"registered"), 600), (c!(b"notequal"), 600), (c!(b"Agrave"), 600), (c!(b"AE"), 600),
                (c!(b"exclam"), 600), (c!(b"Acircumflex"), 600), (c!(b"oslash"), 600), (c!(b"threequarters"), 600),
                (c!(b"J"), 600), (c!(b"Ecircumflex"), 600), (c!(b"ohungarumlaut"), 600), (c!(b"L"), 600),
                (c!(b"H"), 600), (c!(b"sterling"), 600), (c!(b"greaterequal"), 600), (c!(b"at"), 600),
                (c!(b"caron"), 600), (c!(b"Uogonek"), 600), (c!(b"Lslash"), 600), (c!(b"lacute"), 600),
                (c!(b"asciitilde"), 600), (c!(b"fraction"), 600), (c!(b"Sacute"), 600), (c!(b"Adieresis"), 600),
                (c!(b"Uacute"), 600), (c!(b"atilde"), 600), (c!(b"Zacute"), 600), (c!(b"otilde"), 600),
                (c!(b"parenright"), 600), (c!(b"gcommaaccent"), 600), (c!(b"Ohungarumlaut"), 600),
                (c!(b"bracketleft"), 600), (c!(b"f"), 600), (c!(b"Lacute"), 600), (c!(b"Idieresis"), 600),
                (c!(b"sacute"), 600), (c!(b"Rcommaaccent"), 600), (c!(b"ograve"), 600), (c!(b"quoteright"), 600),
                (c!(b"uogonek"), 600), (c!(b"semicolon"), 600), (c!(b"guilsinglright"), 600), (c!(b"lozenge"), 600),
                (c!(b"V"), 600), (c!(b"Q"), 600), (c!(b"exclamdown"), 600), (c!(b"Umacron"), 600),
                (c!(b"zacute"), 600), (c!(b"ncaron"), 600), (c!(b"adieresis"), 600), (c!(b"slash"), 600),
                (c!(b"ucircumflex"), 600), (c!(b"r"), 600), (c!(b"three"), 600), (c!(b"Eogonek"), 600),
                (c!(b"macron"), 600), (c!(b"Lcaron"), 600), (c!(b"ordmasculine"), 600), (c!(b"backslash"), 600),
                (c!(b"questiondown"), 600), (c!(b"Oacute"), 600), (c!(b"t"), 600), (c!(b"quotedbl"), 600),
                (c!(b"ellipsis"), 600), (c!(b"Aring"), 600), (c!(b"agrave"), 600), (c!(b"c"), 600), (c!(b"d"), 600),
                (c!(b"one"), 600), (c!(b"I"), 600), (c!(b"eight"), 600), (c!(b"periodcentered"), 600),
                (c!(b"z"), 600), (c!(b"Uhungarumlaut"), 600), (c!(b"egrave"), 600), (c!(b"uring"), 600),
                (c!(b"s"), 600), (c!(b"oacute"), 600), (c!(b"Yacute"), 600), (c!(b"daggerdbl"), 600),
                (c!(b"Atilde"), 600), (c!(b"Edieresis"), 600), (c!(b"onequarter"), 600), (c!(b"braceleft"), 600),
                (c!(b"braceright"), 600), (c!(b"acute"), 600), (c!(b"quotesingle"), 600), (c!(b"bar"), 600),
                (c!(b"i"), 600), (c!(b"multiply"), 600), (c!(b"lslash"), 600), (c!(b"P"), 600), (c!(b"six"), 600),
                (c!(b"edotaccent"), 600), (c!(b"guilsinglleft"), 600), (c!(b"h"), 600), (c!(b"Cacute"), 600),
                (c!(b"plus"), 600), (c!(b"question"), 600), (c!(b"summation"), 600), (c!(b"A"), 600),
                (c!(b"igrave"), 600), (c!(b"dcroat"), 600), (c!(b"m"), 600), (c!(b"OE"), 600),
                (c!(b"partialdiff"), 600), (c!(b"U"), 600), (c!(b"x"), 600), (c!(b"y"), 600), (c!(b"Iogonek"), 600),
                (c!(b"edieresis"), 600), (c!(b"Ncaron"), 600), (c!(b"cacute"), 600), (c!(b"Dcroat"), 600),
                (c!(b"rcaron"), 600), (c!(b"tcaron"), 600), (c!(b"ncommaaccent"), 600), (c!(b"tcommaaccent"), 600),
                (c!(b"logicalnot"), 600), (c!(b"ordfeminine"), 600), (c!(b"quotedblleft"), 600), (c!(b"S"), 600),
                (c!(b"omacron"), 600), (c!(b"Delta"), 600), (c!(b"comma"), 600), (c!(b"Gbreve"), 600),
                (c!(b"ugrave"), 600), (c!(b"dcaron"), 600), (c!(b"hyphen"), 600), (c!(b"Oslash"), 600),
                (c!(b"a"), 600), (c!(b"B"), 600), (c!(b"Rcaron"), 600), (c!(b"kcommaaccent"), 600),
                (c!(b"yacute"), 600), (c!(b"ydieresis"), 600), (c!(b"R"), 600), (c!(b"aacute"), 600),
                (c!(b"umacron"), 600), (c!(b"Otilde"), 600), (c!(b"Tcaron"), 600), (c!(b"eogonek"), 600),
                (c!(b"bullet"), 600), (c!(b"eacute"), 600), (c!(b"Zdotaccent"), 600), (c!(b"scaron"), 600),
                (c!(b"guillemotright"), 600), (c!(b"two"), 600), (c!(b"uacute"), 600), (c!(b"seven"), 600),
                (c!(b"Abreve"), 600), (c!(b"Udieresis"), 600), (c!(b"Iacute"), 600), (c!(b"Icircumflex"), 600),
                (c!(b"O"), 600), (c!(b"nacute"), 600), (c!(b"dieresis"), 600), (c!(b"Eacute"), 600),
                (c!(b"ntilde"), 600), (c!(b"fi"), 600), (c!(b"trademark"), 600), (c!(b"ampersand"), 600),
                (c!(b"Lcommaaccent"), 600),
            ];
            for (i, &(name, width)) in (0..).zip(&ROWS) {
                self.memory.set(self.courierObliqueWidthsTab.at(i).name(), name);
                self.memory.set(self.courierObliqueWidthsTab.at(i).width(), width);
            }
        }
        {
            static ROWS: [(Ptr<i8>, u16); 315] = [
                (c!(b"lcommaaccent"), 222), (c!(b"onehalf"), 834), (c!(b"uhungarumlaut"), 556), (c!(b"gbreve"), 556),
                (c!(b"n"), 556), (c!(b"Ecaron"), 667), (c!(b"threesuperior"), 333), (c!(b"zdotaccent"), 500),
                (c!(b"quoteleft"), 222), (c!(b"registered"), 737), (c!(b"Gcommaaccent"), 778), (c!(b"Racute"), 722),
                (c!(b"k"), 500), (c!(b"copyright"), 737), (c!(b"icircumflex"), 278), (c!(b"abreve"), 556),
                (c!(b"Imacron"), 278), (c!(b"iacute"), 278), (c!(b"e"), 556), (c!(b"equal"), 584),
                (c!(b"dagger"), 556), (c!(b"N"), 722), (c!(b"C"), 722), (c!(b"u"), 556), (c!(b"q"), 556),
                (c!(b"l"), 222), (c!(b"greater"), 584), (c!(b"asterisk"), 389), (c!(b"Emacron"), 667),
                (c!(b"scommaaccent"), 500), (c!(b"onesuperior"), 333), (c!(b"percent"), 889), (c!(b"o"), 556),
                (c!(b"Euro"), 556), (c!(b"florin"), 556), (c!(b"iogonek"), 222), (c!(b"section"), 556),
                (c!(b"Scaron"), 667), (c!(b"degree"), 400), (c!(b"K"), 667), (c!(b"Scommaaccent"), 667),
                (c!(b"Aacute"), 667), (c!(b"b"), 556), (c!(b"Dcaron"), 722), (c!(b"Z"), 611),
                (c!(b"ecircumflex"), 556), (c!(b"Amacron"), 667), (c!(b"breve"), 333), (c!(b"lcaron"), 299),
                (c!(b"paragraph"), 537), (c!(b"zcaron"), 500), (c!(b"aring"), 556), (c!(b"Ydieresis"), 667),
                (c!(b"Odieresis"), 778), (c!(b"oe"), 944), (c!(b"five"), 556), (c!(b"X"), 667),
                (c!(b"asciicircum"), 469), (c!(b"emdash"), 1000), (c!(b"Egrave"), 667), (c!(b"aogonek"), 556),
                (c!(b"ring"), 333), (c!(b"Ntilde"), 722), (c!(b"radical"), 453), (c!(b"dotlessi"), 278),
                (c!(b"p"), 556), (c!(b"plusminus"), 584), (c!(b"cedilla"), 333), (c!(b"Idotaccent"), 278),
                (c!(b"quotedblright"), 333), (c!(b"Eth"), 722), (c!(b"g"), 556), (c!(b"colon"), 278),
                (c!(b"ccedilla"), 500), (c!(b"quotesinglbase"), 222), (c!(b"grave"), 333), (c!(b"Scedilla"), 667),
                (c!(b"parenleft"), 333), (c!(b"currency"), 556), (c!(b"nine"), 556), (c!(b"hungarumlaut"), 333),
                (c!(b"Ccaron"), 722), (c!(b"j"), 222), (c!(b"yen"), 556), (c!(b"Y"), 667), (c!(b"ccaron"), 500),
                (c!(b"Omacron"), 778), (c!(b"lessequal"), 549), (c!(b"Ucircumflex"), 722), (c!(b"dollar"), 556),
                (c!(b"Tcommaaccent"), 611), (c!(b"Nacute"), 722), (c!(b"v"), 500), (c!(b"dotaccent"), 333),
                (c!(b"rcommaaccent"), 333), (c!(b"Kcommaaccent"), 667), (c!(b"imacron"), 278), (c!(b"tilde"), 333),
                (c!(b"underscore"), 556), (c!(b"mu"), 556), (c!(b"D"), 722), (c!(b"racute"), 333),
                (c!(b"circumflex"), 333), (c!(b"Zcaron"), 611), (c!(b"ogonek"), 333), (c!(b"idieresis"), 278),
                (c!(b"cent"), 556), (c!(b"ae"), 889), (c!(b"ocircumflex"), 556), (c!(b"less"), 584),
                (c!(b"minus"), 584), (c!(b"four"), 556), (c!(b"F"), 611), (c!(b"Ocircumflex"), 778),
                (c!(b"Uring"), 722), (c!(b"Edotaccent"), 667), (c!(b"perthousand"), 1000), (c!(b"acircumflex"), 556),
                (c!(b"G"), 778), (c!(b"commaaccent"), 250), (c!(b"W"), 944), (c!(b"bracketright"), 278),
                (c!(b"Ugrave"), 722), (c!(b"germandbls"), 611), (c!(b"thorn"), 556), (c!(b"zero"), 556),
                (c!(b"period"), 278), (c!(b"scedilla"), 500), (c!(b"udieresis"), 556), (c!(b"Ccedilla"), 722),
                (c!(b"Igrave"), 278), (c!(b"fl"), 500), (c!(b"quotedblbase"), 333), (c!(b"E"), 667),
                (c!(b"endash"), 556), (c!(b"guillemotleft"), 556), (c!(b"w"), 722), (c!(b"space"), 278),
                (c!(b"Thorn"), 667), (c!(b"eth"), 556), (c!(b"twosuperior"), 333), (c!(b"ecaron"), 556),
                (c!(b"brokenbar"), 260), (c!(b"Aogonek"), 667), (c!(b"M"), 833), (c!(b"odieresis"), 556),
                (c!(b"Ograve"), 778), (c!(b"T"), 611), (c!(b"amacron"), 556), (c!(b"Ncommaaccent"), 722),
                (c!(b"numbersign"), 556), (c!(b"divide"), 584), (c!(b"emacron"), 556), (c!(b"Abreve"), 667),
                (c!(b"Udieresis"), 722), (c!(b"Iacute"), 278), (c!(b"two"), 556), (c!(b"uacute"), 556),
                (c!(b"seven"), 556), (c!(b"scaron"), 500), (c!(b"guillemotright"), 556), (c!(b"bullet"), 350),
                (c!(b"eogonek"), 556), (c!(b"eacute"), 556), (c!(b"Zdotaccent"), 611), (c!(b"trademark"), 1000),
                (c!(b"ampersand"), 667), (c!(b"Lcommaaccent"), 556), (c!(b"ntilde"), 556), (c!(b"fi"), 500),
                (c!(b"dieresis"), 333), (c!(b"Eacute"), 667), (c!(b"O"), 778), (c!(b"Icircumflex"), 278),
                (c!(b"nacute"), 556), (c!(b"omacron"), 556), (c!(b"comma"), 278), (c!(b"Delta"), 612),
                (c!(b"Gbreve"), 778), (c!(b"S"), 667), (c!(b"quotedblleft"), 333), (c!(b"ordfeminine"), 370),
                (c!(b"Otilde"), 778), (c!(b"umacron"), 556), (c!(b"Tcaron"), 611), (c!(b"aacute"), 556),
                (c!(b"B"), 667), (c!(b"kcommaaccent"), 500), (c!(b"Rcaron"), 722), (c!(b"yacute"), 500),
                (c!(b"ydieresis"), 500), (c!(b"R"), 722), (c!(b"ugrave"), 556), (c!(b"dcaron"), 643),
                (c!(b"hyphen"), 333), (c!(b"Oslash"), 778), (c!(b"a"), 556), (c!(b"igrave"), 278),
                (c!(b"dcroat"), 556), (c!(b"question"), 556), (c!(b"summation"), 600), (c!(b"A"), 667),
                (c!(b"guilsinglleft"), 333), (c!(b"h"), 556), (c!(b"Cacute"), 722), (c!(b"plus"), 584),
                (c!(b"ncommaaccent"), 556), (c!(b"tcommaaccent"), 278), (c!(b"logicalnot"), 584),
                (c!(b"cacute"), 500), (c!(b"Dcroat"), 722), (c!(b"tcaron"), 317), (c!(b"rcaron"), 333),
                (c!(b"x"), 500), (c!(b"Iogonek"), 278), (c!(b"y"), 500), (c!(b"edieresis"), 556),
                (c!(b"Ncaron"), 722), (c!(b"m"), 833), (c!(b"OE"), 1000), (c!(b"U"), 722), (c!(b"partialdiff"), 476),
                (c!(b"braceright"), 334), (c!(b"braceleft"), 334), (c!(b"acute"), 333), (c!(b"onequarter"), 834),
                (c!(b"Atilde"), 667), (c!(b"Edieresis"), 667), (c!(b"Yacute"), 667), (c!(b"oacute"), 556),
                (c!(b"daggerdbl"), 556), (c!(b"six"), 556), (c!(b"edotaccent"), 556), (c!(b"P"), 667),
                (c!(b"lslash"), 222), (c!(b"multiply"), 584), (c!(b"i"), 222), (c!(b"quotesingle"), 191),
                (c!(b"bar"), 260), (c!(b"agrave"), 556), (c!(b"ellipsis"), 1000), (c!(b"Aring"), 667),
                (c!(b"t"), 278), (c!(b"quotedbl"), 355), (c!(b"Oacute"), 778), (c!(b"egrave"), 556),
                (c!(b"uring"), 556), (c!(b"s"), 500), (c!(b"Uhungarumlaut"), 722), (c!(b"z"), 500),
                (c!(b"eight"), 556), (c!(b"I"), 278), (c!(b"one"), 556), (c!(b"periodcentered"), 278),
                (c!(b"c"), 500), (c!(b"d"), 556), (c!(b"zacute"), 500), (c!(b"Umacron"), 722), (c!(b"ncaron"), 556),
                (c!(b"adieresis"), 556), (c!(b"lozenge"), 471), (c!(b"V"), 667), (c!(b"Q"), 778),
                (c!(b"exclamdown"), 333), (c!(b"quoteright"), 222), (c!(b"uogonek"), 556), (c!(b"semicolon"), 278),
                (c!(b"guilsinglright"), 333), (c!(b"Eogonek"), 667), (c!(b"macron"), 333),
                (c!(b"ordmasculine"), 365), (c!(b"Lcaron"), 556), (c!(b"backslash"), 278),
                (c!(b"questiondown"), 611), (c!(b"three"), 556), (c!(b"slash"), 278), (c!(b"ucircumflex"), 556),
                (c!(b"r"), 333), (c!(b"f"), 278), (c!(b"gcommaaccent"), 556), (c!(b"Ohungarumlaut"), 778),
                (c!(b"bracketleft"), 278), (c!(b"otilde"), 556), (c!(b"parenright"), 333),
                (c!(b"Rcommaaccent"), 722), (c!(b"ograve"), 556), (c!(b"Lacute"), 556), (c!(b"sacute"), 500),
                (c!(b"Idieresis"), 278), (c!(b"Uogonek"), 722), (c!(b"Lslash"), 556), (c!(b"caron"), 333),
                (c!(b"lacute"), 222), (c!(b"sterling"), 556), (c!(b"H"), 722), (c!(b"at"), 1015),
                (c!(b"greaterequal"), 549), (c!(b"threequarters"), 834), (c!(b"J"), 500), (c!(b"L"), 556),
                (c!(b"ohungarumlaut"), 556), (c!(b"Ecircumflex"), 667), (c!(b"notequal"), 549), (c!(b"exclam"), 278),
                (c!(b"Agrave"), 667), (c!(b"AE"), 1000), (c!(b"Acircumflex"), 667), (c!(b"oslash"), 611),
                (c!(b"Uacute"), 722), (c!(b"atilde"), 556), (c!(b"Zacute"), 611), (c!(b"fraction"), 167),
                (c!(b"Sacute"), 667), (c!(b"Adieresis"), 667), (c!(b"asciitilde"), 584),
            ];
            for (i, &(name, width)) in (0..).zip(&ROWS) {
                self.memory.set(self.helveticaWidthsTab.at(i).name(), name);
                self.memory.set(self.helveticaWidthsTab.at(i).width(), width);
            }
        }
        {
            static ROWS: [(Ptr<i8>, u16); 316] = [
                (c!(b"uogonek"), 611), (c!(b"quoteright"), 278), (c!(b"guilsinglright"), 333),
                (c!(b"semicolon"), 333), (c!(b"V"), 667), (c!(b"lozenge"), 494), (c!(b"exclamdown"), 333),
                (c!(b"Q"), 778), (c!(b"zacute"), 500), (c!(b"Umacron"), 722), (c!(b"adieresis"), 556),
                (c!(b"ncaron"), 611), (c!(b"slash"), 278), (c!(b"r"), 389), (c!(b"ucircumflex"), 611),
                (c!(b"three"), 556), (c!(b"ordmasculine"), 365), (c!(b"Lcaron"), 611), (c!(b"backslash"), 278),
                (c!(b"questiondown"), 611), (c!(b"macron"), 333), (c!(b"Eogonek"), 667), (c!(b"Oacute"), 778),
                (c!(b"t"), 333), (c!(b"quotedbl"), 474), (c!(b"ellipsis"), 1000), (c!(b"Aring"), 722),
                (c!(b"agrave"), 556), (c!(b"d"), 611), (c!(b"c"), 556), (c!(b"I"), 278), (c!(b"one"), 556),
                (c!(b"eight"), 556), (c!(b"periodcentered"), 278), (c!(b"z"), 500), (c!(b"Uhungarumlaut"), 722),
                (c!(b"egrave"), 556), (c!(b"s"), 556), (c!(b"uring"), 611), (c!(b"Agrave"), 722), (c!(b"AE"), 1000),
                (c!(b"exclam"), 333), (c!(b"notequal"), 549), (c!(b"oslash"), 611), (c!(b"Acircumflex"), 722),
                (c!(b"J"), 556), (c!(b"threequarters"), 834), (c!(b"ohungarumlaut"), 611), (c!(b"L"), 611),
                (c!(b"Ecircumflex"), 667), (c!(b"H"), 722), (c!(b"sterling"), 556), (c!(b"greaterequal"), 549),
                (c!(b"at"), 975), (c!(b"lacute"), 278), (c!(b"Uogonek"), 722), (c!(b"caron"), 333),
                (c!(b"Lslash"), 611), (c!(b"asciitilde"), 584), (c!(b"fraction"), 167), (c!(b"Adieresis"), 722),
                (c!(b"Sacute"), 667), (c!(b"Uacute"), 722), (c!(b"Zacute"), 611), (c!(b"atilde"), 556),
                (c!(b"otilde"), 611), (c!(b"parenright"), 333), (c!(b"gcommaaccent"), 611),
                (c!(b"bracketleft"), 333), (c!(b"Ohungarumlaut"), 778), (c!(b"f"), 333), (c!(b"Lacute"), 611),
                (c!(b"sacute"), 556), (c!(b"Idieresis"), 278), (c!(b"ograve"), 611), (c!(b"Rcommaaccent"), 722),
                (c!(b"ordfeminine"), 370), (c!(b"quotedblleft"), 500), (c!(b"S"), 667), (c!(b"comma"), 278),
                (c!(b"Delta"), 612), (c!(b"omacron"), 611), (c!(b"Gbreve"), 778), (c!(b"dcaron"), 743),
                (c!(b"ugrave"), 611), (c!(b"a"), 556), (c!(b"hyphen"), 333), (c!(b"Oslash"), 778), (c!(b"B"), 722),
                (c!(b"R"), 722), (c!(b"ydieresis"), 556), (c!(b"yacute"), 556), (c!(b"kcommaaccent"), 556),
                (c!(b"Rcaron"), 722), (c!(b"aacute"), 556), (c!(b"Otilde"), 778), (c!(b"umacron"), 611),
                (c!(b"Tcaron"), 611), (c!(b"bullet"), 350), (c!(b"eogonek"), 556), (c!(b"eacute"), 556),
                (c!(b"Zdotaccent"), 611), (c!(b"scaron"), 556), (c!(b"guillemotright"), 556), (c!(b"uacute"), 611),
                (c!(b"two"), 556), (c!(b"seven"), 556), (c!(b"Abreve"), 722), (c!(b"Udieresis"), 722),
                (c!(b"Iacute"), 278), (c!(b"nacute"), 611), (c!(b"O"), 778), (c!(b"Icircumflex"), 278),
                (c!(b"dieresis"), 333), (c!(b"Eacute"), 667), (c!(b"ntilde"), 611), (c!(b"fi"), 611),
                (c!(b"ampersand"), 722), (c!(b"trademark"), 1000), (c!(b"Lcommaaccent"), 611), (c!(b"Yacute"), 667),
                (c!(b"oacute"), 611), (c!(b"daggerdbl"), 556), (c!(b"Atilde"), 722), (c!(b"Edieresis"), 667),
                (c!(b"onequarter"), 834), (c!(b"acute"), 333), (c!(b"braceright"), 389), (c!(b"braceleft"), 389),
                (c!(b"quotesingle"), 238), (c!(b"bar"), 280), (c!(b"i"), 278), (c!(b"multiply"), 584),
                (c!(b"lslash"), 278), (c!(b"P"), 667), (c!(b"edotaccent"), 556), (c!(b"six"), 556),
                (c!(b"Cacute"), 722), (c!(b"h"), 611), (c!(b"guilsinglleft"), 333), (c!(b"plus"), 584),
                (c!(b"summation"), 600), (c!(b"question"), 611), (c!(b"A"), 722), (c!(b"dcroat"), 611),
                (c!(b"igrave"), 278), (c!(b"OE"), 1000), (c!(b"m"), 889), (c!(b"U"), 722), (c!(b"partialdiff"), 494),
                (c!(b"y"), 556), (c!(b"Iogonek"), 278), (c!(b"edieresis"), 556), (c!(b"x"), 556),
                (c!(b"Ncaron"), 722), (c!(b"Dcroat"), 722), (c!(b"cacute"), 556), (c!(b"tcaron"), 389),
                (c!(b"rcaron"), 389), (c!(b"ncommaaccent"), 611), (c!(b"logicalnot"), 584),
                (c!(b"tcommaaccent"), 333), (c!(b"underscore"), 556), (c!(b"racute"), 389), (c!(b"D"), 722),
                (c!(b"mu"), 611), (c!(b"Kcommaaccent"), 722), (c!(b"imacron"), 278), (c!(b"rcommaaccent"), 389),
                (c!(b"tilde"), 333), (c!(b"dollar"), 556), (c!(b"Tcommaaccent"), 611), (c!(b"dotaccent"), 333),
                (c!(b"Nacute"), 722), (c!(b"v"), 556), (c!(b"less"), 584), (c!(b"ocircumflex"), 611),
                (c!(b"four"), 556), (c!(b"minus"), 584), (c!(b"ae"), 889), (c!(b"cent"), 556), (c!(b"ogonek"), 333),
                (c!(b"idieresis"), 278), (c!(b"circumflex"), 333), (c!(b"Zcaron"), 611), (c!(b"nine"), 556),
                (c!(b"currency"), 556), (c!(b"parenleft"), 333), (c!(b"Scedilla"), 667), (c!(b"grave"), 333),
                (c!(b"quotesinglbase"), 278), (c!(b"Ucircumflex"), 722), (c!(b"lessequal"), 549),
                (c!(b"Omacron"), 778), (c!(b"ccaron"), 556), (c!(b"Y"), 667), (c!(b"yen"), 556),
                (c!(b"Ccaron"), 722), (c!(b"j"), 278), (c!(b"hungarumlaut"), 333), (c!(b"ecaron"), 556),
                (c!(b"brokenbar"), 280), (c!(b"Aogonek"), 722), (c!(b"w"), 778), (c!(b"twosuperior"), 333),
                (c!(b"eth"), 611), (c!(b"Thorn"), 667), (c!(b"space"), 278), (c!(b"guillemotleft"), 556),
                (c!(b"endash"), 556), (c!(b"fl"), 611), (c!(b"E"), 667), (c!(b"quotedblbase"), 500),
                (c!(b"numbersign"), 556), (c!(b"emacron"), 556), (c!(b"divide"), 584), (c!(b"amacron"), 556),
                (c!(b"Ncommaaccent"), 722), (c!(b"T"), 611), (c!(b"odieresis"), 611), (c!(b"M"), 833),
                (c!(b"Ograve"), 778), (c!(b"G"), 778), (c!(b"perthousand"), 1000), (c!(b"Edotaccent"), 667),
                (c!(b"acircumflex"), 556), (c!(b"F"), 611), (c!(b"Ocircumflex"), 778), (c!(b"Uring"), 722),
                (c!(b"Ccedilla"), 722), (c!(b"Igrave"), 278), (c!(b"zero"), 556), (c!(b"udieresis"), 611),
                (c!(b"period"), 278), (c!(b"scedilla"), 556), (c!(b"germandbls"), 611), (c!(b"Ugrave"), 722),
                (c!(b"thorn"), 611), (c!(b"commaaccent"), 250), (c!(b"W"), 944), (c!(b"bracketright"), 333),
                (c!(b"l"), 278), (c!(b"q"), 611), (c!(b"N"), 722), (c!(b"dagger"), 556), (c!(b"equal"), 584),
                (c!(b"u"), 611), (c!(b"C"), 722), (c!(b"iacute"), 278), (c!(b"e"), 556), (c!(b"Imacron"), 278),
                (c!(b"abreve"), 556), (c!(b"icircumflex"), 278), (c!(b"percent"), 889), (c!(b"o"), 611),
                (c!(b"asterisk"), 389), (c!(b"Emacron"), 667), (c!(b"scommaaccent"), 556), (c!(b"onesuperior"), 333),
                (c!(b"greater"), 584), (c!(b"Ecaron"), 667), (c!(b"zdotaccent"), 500), (c!(b"threesuperior"), 333),
                (c!(b"n"), 611), (c!(b"dbldaggerumlaut"), 556), (c!(b"onehalf"), 834), (c!(b"lcommaaccent"), 278),
                (c!(b"uhungarumlaut"), 611), (c!(b"gbreve"), 611), (c!(b"k"), 556), (c!(b"copyright"), 737),
                (c!(b"Racute"), 722), (c!(b"Gcommaaccent"), 778), (c!(b"quoteleft"), 278), (c!(b"registered"), 737),
                (c!(b"aogonek"), 556), (c!(b"Egrave"), 667), (c!(b"ring"), 333), (c!(b"emdash"), 1000),
                (c!(b"five"), 556), (c!(b"asciicircum"), 584), (c!(b"X"), 667), (c!(b"oe"), 944),
                (c!(b"Odieresis"), 778), (c!(b"ccedilla"), 556), (c!(b"g"), 611), (c!(b"colon"), 333),
                (c!(b"Idotaccent"), 278), (c!(b"cedilla"), 333), (c!(b"plusminus"), 584), (c!(b"Eth"), 722),
                (c!(b"quotedblright"), 500), (c!(b"p"), 611), (c!(b"dotlessi"), 278), (c!(b"radical"), 549),
                (c!(b"Ntilde"), 722), (c!(b"Aacute"), 722), (c!(b"Scommaaccent"), 667), (c!(b"b"), 611),
                (c!(b"K"), 722), (c!(b"Scaron"), 667), (c!(b"degree"), 400), (c!(b"section"), 556),
                (c!(b"florin"), 556), (c!(b"iogonek"), 278), (c!(b"Euro"), 556), (c!(b"paragraph"), 556),
                (c!(b"zcaron"), 500), (c!(b"lcaron"), 400), (c!(b"Ydieresis"), 667), (c!(b"aring"), 556),
                (c!(b"breve"), 333), (c!(b"Amacron"), 722), (c!(b"Dcaron"), 722), (c!(b"ecircumflex"), 556),
                (c!(b"Z"), 611),
            ];
            for (i, &(name, width)) in (0..).zip(&ROWS) {
                self.memory.set(self.helveticaBoldWidthsTab.at(i).name(), name);
                self.memory.set(self.helveticaBoldWidthsTab.at(i).width(), width);
            }
        }
        {
            static ROWS: [(Ptr<i8>, u16); 315] = [
                (c!(b"divide"), 584), (c!(b"emacron"), 556), (c!(b"numbersign"), 556), (c!(b"Ncommaaccent"), 722),
                (c!(b"amacron"), 556), (c!(b"T"), 611), (c!(b"Ograve"), 778), (c!(b"M"), 833),
                (c!(b"odieresis"), 611), (c!(b"Aogonek"), 722), (c!(b"brokenbar"), 280), (c!(b"ecaron"), 556),
                (c!(b"Thorn"), 667), (c!(b"space"), 278), (c!(b"twosuperior"), 333), (c!(b"eth"), 611),
                (c!(b"w"), 778), (c!(b"endash"), 556), (c!(b"guillemotleft"), 556), (c!(b"E"), 667),
                (c!(b"quotedblbase"), 500), (c!(b"fl"), 611), (c!(b"Igrave"), 278), (c!(b"Ccedilla"), 722),
                (c!(b"period"), 278), (c!(b"scedilla"), 556), (c!(b"udieresis"), 611), (c!(b"zero"), 556),
                (c!(b"thorn"), 611), (c!(b"Ugrave"), 722), (c!(b"germandbls"), 611), (c!(b"bracketright"), 333),
                (c!(b"W"), 944), (c!(b"commaaccent"), 250), (c!(b"G"), 778), (c!(b"acircumflex"), 556),
                (c!(b"Edotaccent"), 667), (c!(b"perthousand"), 1000), (c!(b"Uring"), 722), (c!(b"F"), 611),
                (c!(b"Ocircumflex"), 778), (c!(b"minus"), 584), (c!(b"four"), 556), (c!(b"ocircumflex"), 611),
                (c!(b"less"), 584), (c!(b"ae"), 889), (c!(b"cent"), 556), (c!(b"idieresis"), 278),
                (c!(b"ogonek"), 333), (c!(b"Zcaron"), 611), (c!(b"circumflex"), 333), (c!(b"D"), 722),
                (c!(b"mu"), 611), (c!(b"racute"), 389), (c!(b"underscore"), 556), (c!(b"tilde"), 333),
                (c!(b"rcommaaccent"), 389), (c!(b"Kcommaaccent"), 722), (c!(b"imacron"), 278), (c!(b"Nacute"), 722),
                (c!(b"v"), 556), (c!(b"dotaccent"), 333), (c!(b"Tcommaaccent"), 611), (c!(b"dollar"), 556),
                (c!(b"lessequal"), 549), (c!(b"Ucircumflex"), 722), (c!(b"Omacron"), 778), (c!(b"ccaron"), 556),
                (c!(b"yen"), 556), (c!(b"Y"), 667), (c!(b"hungarumlaut"), 333), (c!(b"Ccaron"), 722),
                (c!(b"j"), 278), (c!(b"currency"), 556), (c!(b"nine"), 556), (c!(b"parenleft"), 333),
                (c!(b"grave"), 333), (c!(b"Scedilla"), 667), (c!(b"quotesinglbase"), 278), (c!(b"g"), 611),
                (c!(b"colon"), 333), (c!(b"ccedilla"), 556), (c!(b"quotedblright"), 500), (c!(b"Eth"), 722),
                (c!(b"plusminus"), 584), (c!(b"cedilla"), 333), (c!(b"Idotaccent"), 278), (c!(b"dotlessi"), 278),
                (c!(b"p"), 611), (c!(b"Ntilde"), 722), (c!(b"radical"), 549), (c!(b"ring"), 333),
                (c!(b"Egrave"), 667), (c!(b"aogonek"), 556), (c!(b"emdash"), 1000), (c!(b"X"), 667),
                (c!(b"asciicircum"), 584), (c!(b"five"), 556), (c!(b"Odieresis"), 778), (c!(b"oe"), 944),
                (c!(b"aring"), 556), (c!(b"Ydieresis"), 667), (c!(b"lcaron"), 400), (c!(b"zcaron"), 500),
                (c!(b"paragraph"), 556), (c!(b"Amacron"), 722), (c!(b"breve"), 333), (c!(b"Z"), 611),
                (c!(b"ecircumflex"), 556), (c!(b"Dcaron"), 722), (c!(b"b"), 611), (c!(b"Scommaaccent"), 667),
                (c!(b"Aacute"), 722), (c!(b"K"), 722), (c!(b"section"), 556), (c!(b"Scaron"), 667),
                (c!(b"degree"), 400), (c!(b"Euro"), 556), (c!(b"florin"), 556), (c!(b"iogonek"), 278),
                (c!(b"o"), 611), (c!(b"percent"), 889), (c!(b"onesuperior"), 333), (c!(b"scommaaccent"), 556),
                (c!(b"Emacron"), 667), (c!(b"asterisk"), 389), (c!(b"greater"), 584), (c!(b"q"), 611),
                (c!(b"l"), 278), (c!(b"C"), 722), (c!(b"u"), 611), (c!(b"dagger"), 556), (c!(b"equal"), 584),
                (c!(b"N"), 722), (c!(b"Imacron"), 278), (c!(b"abreve"), 556), (c!(b"iacute"), 278), (c!(b"e"), 556),
                (c!(b"icircumflex"), 278), (c!(b"copyright"), 737), (c!(b"k"), 556), (c!(b"Racute"), 722),
                (c!(b"Gcommaaccent"), 778), (c!(b"registered"), 737), (c!(b"quoteleft"), 278),
                (c!(b"threesuperior"), 333), (c!(b"zdotaccent"), 500), (c!(b"Ecaron"), 667), (c!(b"n"), 611),
                (c!(b"gbreve"), 611), (c!(b"uhungarumlaut"), 611), (c!(b"lcommaaccent"), 278), (c!(b"onehalf"), 834),
                (c!(b"asciitilde"), 584), (c!(b"Adieresis"), 722), (c!(b"Sacute"), 667), (c!(b"fraction"), 167),
                (c!(b"atilde"), 556), (c!(b"Zacute"), 611), (c!(b"Uacute"), 722), (c!(b"Acircumflex"), 722),
                (c!(b"oslash"), 611), (c!(b"notequal"), 549), (c!(b"AE"), 1000), (c!(b"Agrave"), 722),
                (c!(b"exclam"), 333), (c!(b"L"), 611), (c!(b"ohungarumlaut"), 611), (c!(b"Ecircumflex"), 667),
                (c!(b"threequarters"), 834), (c!(b"J"), 556), (c!(b"greaterequal"), 549), (c!(b"at"), 975),
                (c!(b"sterling"), 556), (c!(b"H"), 722), (c!(b"Lslash"), 611), (c!(b"Uogonek"), 722),
                (c!(b"caron"), 333), (c!(b"lacute"), 278), (c!(b"sacute"), 556), (c!(b"Idieresis"), 278),
                (c!(b"Lacute"), 611), (c!(b"Rcommaaccent"), 722), (c!(b"ograve"), 611), (c!(b"parenright"), 333),
                (c!(b"otilde"), 611), (c!(b"Ohungarumlaut"), 778), (c!(b"bracketleft"), 333),
                (c!(b"gcommaaccent"), 611), (c!(b"f"), 333), (c!(b"r"), 389), (c!(b"ucircumflex"), 611),
                (c!(b"slash"), 278), (c!(b"three"), 556), (c!(b"Eogonek"), 667), (c!(b"macron"), 333),
                (c!(b"Lcaron"), 611), (c!(b"ordmasculine"), 365), (c!(b"backslash"), 278),
                (c!(b"questiondown"), 611), (c!(b"semicolon"), 333), (c!(b"guilsinglright"), 333),
                (c!(b"uogonek"), 611), (c!(b"quoteright"), 278), (c!(b"Q"), 778), (c!(b"exclamdown"), 333),
                (c!(b"lozenge"), 494), (c!(b"V"), 667), (c!(b"ncaron"), 611), (c!(b"adieresis"), 556),
                (c!(b"zacute"), 500), (c!(b"Umacron"), 722), (c!(b"c"), 556), (c!(b"d"), 611),
                (c!(b"periodcentered"), 278), (c!(b"eight"), 556), (c!(b"I"), 278), (c!(b"one"), 556),
                (c!(b"Uhungarumlaut"), 722), (c!(b"z"), 500), (c!(b"uring"), 611), (c!(b"s"), 556),
                (c!(b"egrave"), 556), (c!(b"Oacute"), 778), (c!(b"quotedbl"), 474), (c!(b"t"), 333),
                (c!(b"Aring"), 722), (c!(b"ellipsis"), 1000), (c!(b"agrave"), 556), (c!(b"bar"), 280),
                (c!(b"quotesingle"), 238), (c!(b"multiply"), 584), (c!(b"i"), 278), (c!(b"P"), 667),
                (c!(b"lslash"), 278), (c!(b"six"), 556), (c!(b"edotaccent"), 556), (c!(b"daggerdbl"), 556),
                (c!(b"Yacute"), 667), (c!(b"oacute"), 611), (c!(b"Edieresis"), 667), (c!(b"Atilde"), 722),
                (c!(b"onequarter"), 834), (c!(b"braceright"), 389), (c!(b"braceleft"), 389), (c!(b"acute"), 333),
                (c!(b"partialdiff"), 494), (c!(b"U"), 722), (c!(b"m"), 889), (c!(b"OE"), 1000), (c!(b"Ncaron"), 722),
                (c!(b"x"), 556), (c!(b"edieresis"), 556), (c!(b"Iogonek"), 278), (c!(b"y"), 556),
                (c!(b"tcaron"), 389), (c!(b"rcaron"), 389), (c!(b"cacute"), 556), (c!(b"Dcroat"), 722),
                (c!(b"tcommaaccent"), 333), (c!(b"logicalnot"), 584), (c!(b"ncommaaccent"), 611), (c!(b"plus"), 584),
                (c!(b"guilsinglleft"), 333), (c!(b"h"), 611), (c!(b"Cacute"), 722), (c!(b"A"), 722),
                (c!(b"question"), 611), (c!(b"summation"), 600), (c!(b"igrave"), 278), (c!(b"dcroat"), 611),
                (c!(b"Oslash"), 778), (c!(b"hyphen"), 333), (c!(b"a"), 556), (c!(b"ugrave"), 611),
                (c!(b"dcaron"), 743), (c!(b"Rcaron"), 722), (c!(b"kcommaaccent"), 556), (c!(b"yacute"), 556),
                (c!(b"ydieresis"), 556), (c!(b"R"), 722), (c!(b"B"), 722), (c!(b"aacute"), 556),
                (c!(b"Tcaron"), 611), (c!(b"Otilde"), 778), (c!(b"umacron"), 611), (c!(b"ordfeminine"), 370),
                (c!(b"quotedblleft"), 500), (c!(b"S"), 667), (c!(b"Gbreve"), 778), (c!(b"omacron"), 611),
                (c!(b"Delta"), 612), (c!(b"comma"), 278), (c!(b"O"), 778), (c!(b"Icircumflex"), 278),
                (c!(b"nacute"), 611), (c!(b"Eacute"), 667), (c!(b"dieresis"), 333), (c!(b"fi"), 611),
                (c!(b"ntilde"), 611), (c!(b"Lcommaaccent"), 611), (c!(b"trademark"), 1000), (c!(b"ampersand"), 722),
                (c!(b"Zdotaccent"), 611), (c!(b"bullet"), 350), (c!(b"eogonek"), 556), (c!(b"eacute"), 556),
                (c!(b"guillemotright"), 556), (c!(b"scaron"), 556), (c!(b"seven"), 556), (c!(b"two"), 556),
                (c!(b"uacute"), 611), (c!(b"Iacute"), 278), (c!(b"Udieresis"), 722), (c!(b"Abreve"), 722),
            ];
            for (i, &(name, width)) in (0..).zip(&ROWS) {
                self.memory.set(self.helveticaBoldObliqueWidthsTab.at(i).name(), name);
                self.memory.set(self.helveticaBoldObliqueWidthsTab.at(i).width(), width);
            }
        }
        {
            static ROWS: [(Ptr<i8>, u16); 315] = [
                (c!(b"dieresis"), 333), (c!(b"Eacute"), 667), (c!(b"Icircumflex"), 278), (c!(b"O"), 778),
                (c!(b"nacute"), 556), (c!(b"trademark"), 1000), (c!(b"ampersand"), 667), (c!(b"Lcommaaccent"), 556),
                (c!(b"ntilde"), 556), (c!(b"fi"), 500), (c!(b"scaron"), 500), (c!(b"guillemotright"), 556),
                (c!(b"eacute"), 556), (c!(b"eogonek"), 556), (c!(b"bullet"), 350), (c!(b"Zdotaccent"), 611),
                (c!(b"Abreve"), 667), (c!(b"Udieresis"), 722), (c!(b"Iacute"), 278), (c!(b"two"), 556),
                (c!(b"uacute"), 556), (c!(b"seven"), 556), (c!(b"B"), 667), (c!(b"Rcaron"), 722),
                (c!(b"kcommaaccent"), 500), (c!(b"yacute"), 500), (c!(b"R"), 722), (c!(b"ydieresis"), 500),
                (c!(b"ugrave"), 556), (c!(b"dcaron"), 643), (c!(b"Oslash"), 778), (c!(b"hyphen"), 333),
                (c!(b"a"), 556), (c!(b"umacron"), 556), (c!(b"Otilde"), 778), (c!(b"Tcaron"), 611),
                (c!(b"aacute"), 556), (c!(b"quotedblleft"), 333), (c!(b"ordfeminine"), 370), (c!(b"omacron"), 556),
                (c!(b"Delta"), 612), (c!(b"comma"), 278), (c!(b"Gbreve"), 778), (c!(b"S"), 667), (c!(b"x"), 500),
                (c!(b"y"), 500), (c!(b"Iogonek"), 278), (c!(b"edieresis"), 556), (c!(b"Ncaron"), 722),
                (c!(b"m"), 833), (c!(b"OE"), 1000), (c!(b"partialdiff"), 476), (c!(b"U"), 722),
                (c!(b"ncommaaccent"), 556), (c!(b"tcommaaccent"), 278), (c!(b"logicalnot"), 584),
                (c!(b"cacute"), 500), (c!(b"Dcroat"), 722), (c!(b"tcaron"), 317), (c!(b"rcaron"), 333),
                (c!(b"guilsinglleft"), 333), (c!(b"Cacute"), 722), (c!(b"h"), 556), (c!(b"plus"), 584),
                (c!(b"igrave"), 278), (c!(b"dcroat"), 556), (c!(b"question"), 556), (c!(b"summation"), 600),
                (c!(b"A"), 667), (c!(b"multiply"), 584), (c!(b"i"), 222), (c!(b"quotesingle"), 191),
                (c!(b"bar"), 260), (c!(b"six"), 556), (c!(b"edotaccent"), 556), (c!(b"lslash"), 222),
                (c!(b"P"), 667), (c!(b"Atilde"), 667), (c!(b"Edieresis"), 667), (c!(b"oacute"), 556),
                (c!(b"Yacute"), 667), (c!(b"daggerdbl"), 556), (c!(b"braceleft"), 334), (c!(b"braceright"), 334),
                (c!(b"acute"), 333), (c!(b"onequarter"), 834), (c!(b"one"), 556), (c!(b"I"), 278),
                (c!(b"eight"), 556), (c!(b"periodcentered"), 278), (c!(b"c"), 500), (c!(b"d"), 556),
                (c!(b"egrave"), 556), (c!(b"uring"), 556), (c!(b"s"), 500), (c!(b"Uhungarumlaut"), 722),
                (c!(b"z"), 500), (c!(b"t"), 278), (c!(b"quotedbl"), 355), (c!(b"Oacute"), 778), (c!(b"agrave"), 556),
                (c!(b"ellipsis"), 1000), (c!(b"Aring"), 667), (c!(b"three"), 556), (c!(b"slash"), 278),
                (c!(b"ucircumflex"), 556), (c!(b"r"), 333), (c!(b"macron"), 333), (c!(b"Eogonek"), 667),
                (c!(b"Lcaron"), 556), (c!(b"questiondown"), 611), (c!(b"ordmasculine"), 365),
                (c!(b"backslash"), 278), (c!(b"uogonek"), 556), (c!(b"quoteright"), 222), (c!(b"semicolon"), 278),
                (c!(b"guilsinglright"), 333), (c!(b"Umacron"), 722), (c!(b"zacute"), 500), (c!(b"ncaron"), 556),
                (c!(b"adieresis"), 556), (c!(b"lozenge"), 471), (c!(b"V"), 667), (c!(b"Q"), 778),
                (c!(b"exclamdown"), 333), (c!(b"Lacute"), 556), (c!(b"sacute"), 500), (c!(b"Idieresis"), 278),
                (c!(b"ograve"), 556), (c!(b"Rcommaaccent"), 722), (c!(b"gcommaaccent"), 556),
                (c!(b"Ohungarumlaut"), 778), (c!(b"bracketleft"), 278), (c!(b"otilde"), 556),
                (c!(b"parenright"), 333), (c!(b"f"), 278), (c!(b"asciitilde"), 584), (c!(b"Uacute"), 722),
                (c!(b"atilde"), 556), (c!(b"Zacute"), 611), (c!(b"fraction"), 167), (c!(b"Sacute"), 667),
                (c!(b"Adieresis"), 667), (c!(b"threequarters"), 834), (c!(b"J"), 500), (c!(b"ohungarumlaut"), 556),
                (c!(b"Ecircumflex"), 667), (c!(b"L"), 556), (c!(b"notequal"), 549), (c!(b"exclam"), 278),
                (c!(b"Agrave"), 667), (c!(b"AE"), 1000), (c!(b"Acircumflex"), 667), (c!(b"oslash"), 611),
                (c!(b"Uogonek"), 722), (c!(b"caron"), 333), (c!(b"Lslash"), 556), (c!(b"lacute"), 222),
                (c!(b"sterling"), 556), (c!(b"H"), 722), (c!(b"at"), 1015), (c!(b"greaterequal"), 549),
                (c!(b"Racute"), 722), (c!(b"k"), 500), (c!(b"copyright"), 737), (c!(b"quoteleft"), 222),
                (c!(b"registered"), 737), (c!(b"Gcommaaccent"), 778), (c!(b"n"), 556), (c!(b"Ecaron"), 667),
                (c!(b"threesuperior"), 333), (c!(b"zdotaccent"), 500), (c!(b"lcommaaccent"), 222),
                (c!(b"onehalf"), 834), (c!(b"gbreve"), 556), (c!(b"uhungarumlaut"), 556), (c!(b"percent"), 889),
                (c!(b"o"), 556), (c!(b"greater"), 584), (c!(b"asterisk"), 389), (c!(b"Emacron"), 667),
                (c!(b"scommaaccent"), 500), (c!(b"onesuperior"), 333), (c!(b"dagger"), 556), (c!(b"equal"), 584),
                (c!(b"N"), 722), (c!(b"C"), 722), (c!(b"u"), 556), (c!(b"q"), 556), (c!(b"l"), 222),
                (c!(b"icircumflex"), 278), (c!(b"Imacron"), 278), (c!(b"abreve"), 556), (c!(b"iacute"), 278),
                (c!(b"e"), 556), (c!(b"lcaron"), 299), (c!(b"paragraph"), 537), (c!(b"zcaron"), 500),
                (c!(b"aring"), 556), (c!(b"Ydieresis"), 667), (c!(b"Dcaron"), 722), (c!(b"Z"), 611),
                (c!(b"ecircumflex"), 556), (c!(b"Amacron"), 667), (c!(b"breve"), 333), (c!(b"K"), 667),
                (c!(b"Scommaaccent"), 667), (c!(b"Aacute"), 667), (c!(b"b"), 556), (c!(b"Euro"), 556),
                (c!(b"iogonek"), 222), (c!(b"florin"), 556), (c!(b"section"), 556), (c!(b"Scaron"), 667),
                (c!(b"degree"), 400), (c!(b"plusminus"), 584), (c!(b"cedilla"), 333), (c!(b"Idotaccent"), 278),
                (c!(b"quotedblright"), 333), (c!(b"Eth"), 722), (c!(b"colon"), 278), (c!(b"g"), 556),
                (c!(b"ccedilla"), 500), (c!(b"Ntilde"), 722), (c!(b"radical"), 453), (c!(b"dotlessi"), 278),
                (c!(b"p"), 556), (c!(b"emdash"), 1000), (c!(b"aogonek"), 556), (c!(b"Egrave"), 667),
                (c!(b"ring"), 333), (c!(b"Odieresis"), 778), (c!(b"oe"), 944), (c!(b"five"), 556), (c!(b"X"), 667),
                (c!(b"asciicircum"), 469), (c!(b"ccaron"), 500), (c!(b"Omacron"), 778), (c!(b"lessequal"), 549),
                (c!(b"Ucircumflex"), 722), (c!(b"hungarumlaut"), 333), (c!(b"j"), 222), (c!(b"Ccaron"), 722),
                (c!(b"yen"), 556), (c!(b"Y"), 667), (c!(b"parenleft"), 333), (c!(b"currency"), 556),
                (c!(b"nine"), 556), (c!(b"quotesinglbase"), 222), (c!(b"grave"), 333), (c!(b"Scedilla"), 667),
                (c!(b"ae"), 889), (c!(b"cent"), 556), (c!(b"ocircumflex"), 556), (c!(b"less"), 584),
                (c!(b"minus"), 584), (c!(b"four"), 556), (c!(b"circumflex"), 333), (c!(b"Zcaron"), 611),
                (c!(b"ogonek"), 333), (c!(b"idieresis"), 278), (c!(b"rcommaaccent"), 333),
                (c!(b"Kcommaaccent"), 667), (c!(b"imacron"), 278), (c!(b"tilde"), 333), (c!(b"underscore"), 556),
                (c!(b"D"), 722), (c!(b"mu"), 556), (c!(b"racute"), 333), (c!(b"Tcommaaccent"), 611),
                (c!(b"dollar"), 556), (c!(b"v"), 500), (c!(b"Nacute"), 722), (c!(b"dotaccent"), 333),
                (c!(b"zero"), 556), (c!(b"scedilla"), 500), (c!(b"period"), 278), (c!(b"udieresis"), 556),
                (c!(b"Ccedilla"), 722), (c!(b"Igrave"), 278), (c!(b"commaaccent"), 250), (c!(b"W"), 944),
                (c!(b"bracketright"), 278), (c!(b"Ugrave"), 722), (c!(b"germandbls"), 611), (c!(b"thorn"), 556),
                (c!(b"G"), 778), (c!(b"Ocircumflex"), 778), (c!(b"F"), 611), (c!(b"Uring"), 722),
                (c!(b"perthousand"), 1000), (c!(b"Edotaccent"), 667), (c!(b"acircumflex"), 556),
                (c!(b"amacron"), 556), (c!(b"Ncommaaccent"), 722), (c!(b"numbersign"), 556), (c!(b"divide"), 584),
                (c!(b"emacron"), 556), (c!(b"M"), 833), (c!(b"odieresis"), 556), (c!(b"Ograve"), 778),
                (c!(b"T"), 611), (c!(b"w"), 722), (c!(b"Thorn"), 667), (c!(b"space"), 278),
                (c!(b"twosuperior"), 333), (c!(b"eth"), 556), (c!(b"ecaron"), 556), (c!(b"brokenbar"), 260),
                (c!(b"Aogonek"), 667), (c!(b"fl"), 500), (c!(b"E"), 667), (c!(b"quotedblbase"), 333),
                (c!(b"guillemotleft"), 556), (c!(b"endash"), 556),
            ];
            for (i, &(name, width)) in (0..).zip(&ROWS) {
                self.memory.set(self.helveticaObliqueWidthsTab.at(i).name(), name);
                self.memory.set(self.helveticaObliqueWidthsTab.at(i).width(), width);
            }
        }
        {
            static ROWS: [(Ptr<i8>, u16); 190] = [
                (c!(b"copyrightsans"), 790), (c!(b"Upsilon"), 690), (c!(b"sigma"), 603), (c!(b"kappa"), 549),
                (c!(b"circleplus"), 768), (c!(b"degree"), 400), (c!(b"florin"), 500), (c!(b"Euro"), 750),
                (c!(b"phi1"), 603), (c!(b"club"), 753), (c!(b"radicalex"), 500), (c!(b"theta"), 521),
                (c!(b"Upsilon1"), 620), (c!(b"radical"), 549), (c!(b"angle"), 768), (c!(b"colon"), 278),
                (c!(b"plusminus"), 549), (c!(b"five"), 500), (c!(b"weierstrass"), 987), (c!(b"gamma"), 411),
                (c!(b"theta1"), 631), (c!(b"Zeta"), 611), (c!(b"angleleft"), 329), (c!(b"copyrightserif"), 790),
                (c!(b"logicaland"), 603), (c!(b"arrowvertex"), 603), (c!(b"arrowleft"), 987), (c!(b"Omicron"), 722),
                (c!(b"propersubset"), 713), (c!(b"equivalence"), 549), (c!(b"circlemultiply"), 768),
                (c!(b"greater"), 549), (c!(b"minute"), 247), (c!(b"integral"), 274), (c!(b"percent"), 833),
                (c!(b"omega"), 686), (c!(b"Beta"), 667), (c!(b"equal"), 549), (c!(b"therefore"), 863),
                (c!(b"braceleftmid"), 494), (c!(b"parenrighttp"), 384), (c!(b"bracketright"), 333),
                (c!(b"omicron"), 549), (c!(b"Epsilon"), 611), (c!(b"Nu"), 722), (c!(b"zero"), 500),
                (c!(b"period"), 250), (c!(b"Gamma"), 603), (c!(b"product"), 823), (c!(b"arrowboth"), 1042),
                (c!(b"Ifraktur"), 686), (c!(b"infinity"), 713), (c!(b"heart"), 753), (c!(b"parenrightex"), 384),
                (c!(b"arrowdown"), 603), (c!(b"bracketleftbt"), 384), (c!(b"logicalor"), 603),
                (c!(b"numbersign"), 500), (c!(b"divide"), 549), (c!(b"nu"), 521), (c!(b"spade"), 753),
                (c!(b"rho"), 549), (c!(b"Sigma"), 592), (c!(b"integralex"), 686), (c!(b"space"), 250),
                (c!(b"reflexsuperset"), 713), (c!(b"alpha"), 631), (c!(b"parenleftex"), 384),
                (c!(b"lessequal"), 549), (c!(b"second"), 411), (c!(b"integraltp"), 686), (c!(b"approxequal"), 549),
                (c!(b"existential"), 549), (c!(b"diamond"), 753), (c!(b"phi"), 521), (c!(b"nine"), 500),
                (c!(b"Iota"), 333), (c!(b"parenleft"), 333), (c!(b"tau"), 439), (c!(b"Tau"), 611),
                (c!(b"less"), 549), (c!(b"Eta"), 722), (c!(b"minus"), 549), (c!(b"four"), 500),
                (c!(b"bracketleftex"), 384), (c!(b"arrowdblboth"), 1042), (c!(b"arrowup"), 603),
                (c!(b"arrowright"), 987), (c!(b"integralbt"), 686), (c!(b"similar"), 549), (c!(b"underscore"), 500),
                (c!(b"dotmath"), 250), (c!(b"mu"), 576), (c!(b"trademarkserif"), 890), (c!(b"Chi"), 722),
                (c!(b"angleright"), 329), (c!(b"logicalnot"), 713), (c!(b"parenlefttp"), 384),
                (c!(b"partialdiff"), 494), (c!(b"arrowdblright"), 987), (c!(b"summation"), 713),
                (c!(b"question"), 444), (c!(b"apple"), 790), (c!(b"plus"), 549), (c!(b"epsilon"), 439),
                (c!(b"reflexsubset"), 713), (c!(b"six"), 500), (c!(b"arrowdbldown"), 603), (c!(b"Omega"), 768),
                (c!(b"bar"), 200), (c!(b"multiply"), 549), (c!(b"braceright"), 480), (c!(b"braceleft"), 480),
                (c!(b"braceleftbt"), 494), (c!(b"delta"), 494), (c!(b"arrowdblleft"), 987), (c!(b"ampersand"), 778),
                (c!(b"arrowdblup"), 603), (c!(b"aleph"), 823), (c!(b"two"), 500), (c!(b"bracerighttp"), 494),
                (c!(b"seven"), 500), (c!(b"propersuperset"), 713), (c!(b"bullet"), 460), (c!(b"perpendicular"), 658),
                (c!(b"Lambda"), 686), (c!(b"parenrightbt"), 384), (c!(b"bracerightmid"), 494), (c!(b"comma"), 250),
                (c!(b"Delta"), 612), (c!(b"bracerightbt"), 494), (c!(b"union"), 768), (c!(b"arrowhorizex"), 1000),
                (c!(b"omega1"), 713), (c!(b"proportional"), 713), (c!(b"sigma1"), 439), (c!(b"carriagereturn"), 658),
                (c!(b"suchthat"), 439), (c!(b"notelement"), 713), (c!(b"beta"), 549), (c!(b"parenright"), 333),
                (c!(b"bracketleft"), 333), (c!(b"fraction"), 167), (c!(b"Xi"), 645), (c!(b"pi"), 549),
                (c!(b"braceex"), 494), (c!(b"bracketlefttp"), 384), (c!(b"notsubset"), 713),
                (c!(b"asteriskmath"), 500), (c!(b"greaterequal"), 549), (c!(b"emptyset"), 823),
                (c!(b"bracketrightex"), 384), (c!(b"gradient"), 713), (c!(b"exclam"), 333), (c!(b"notequal"), 549),
                (c!(b"congruent"), 549), (c!(b"Pi"), 768), (c!(b"Theta"), 741), (c!(b"Rfraktur"), 795),
                (c!(b"bracketrighttp"), 384), (c!(b"parenleftbt"), 384), (c!(b"universal"), 713),
                (c!(b"upsilon"), 576), (c!(b"psi"), 686), (c!(b"eight"), 500), (c!(b"one"), 500),
                (c!(b"Kappa"), 722), (c!(b"ellipsis"), 1000), (c!(b"chi"), 549), (c!(b"trademarksans"), 786),
                (c!(b"Rho"), 556), (c!(b"Alpha"), 722), (c!(b"bracketrightbt"), 384), (c!(b"intersection"), 768),
                (c!(b"xi"), 493), (c!(b"slash"), 278), (c!(b"registerserif"), 790), (c!(b"iota"), 329),
                (c!(b"Psi"), 795), (c!(b"three"), 500), (c!(b"lozenge"), 494), (c!(b"Phi"), 763), (c!(b"zeta"), 494),
                (c!(b"lambda"), 549), (c!(b"Mu"), 889), (c!(b"bracelefttp"), 494), (c!(b"eta"), 603),
                (c!(b"registersans"), 790), (c!(b"element"), 713), (c!(b"semicolon"), 278),
            ];
            for (i, &(name, width)) in (0..).zip(&ROWS) {
                self.memory.set(self.symbolWidthsTab.at(i).name(), name);
                self.memory.set(self.symbolWidthsTab.at(i).width(), width);
            }
        }
        {
            static ROWS: [(Ptr<i8>, u16); 315] = [
                (c!(b"cacute"), 444), (c!(b"Dcroat"), 722), (c!(b"tcaron"), 416), (c!(b"rcaron"), 444),
                (c!(b"ncommaaccent"), 556), (c!(b"tcommaaccent"), 333), (c!(b"logicalnot"), 570), (c!(b"m"), 833),
                (c!(b"OE"), 1000), (c!(b"partialdiff"), 494), (c!(b"U"), 722), (c!(b"x"), 500), (c!(b"y"), 500),
                (c!(b"Iogonek"), 389), (c!(b"edieresis"), 444), (c!(b"Ncaron"), 722), (c!(b"question"), 500),
                (c!(b"summation"), 600), (c!(b"A"), 722), (c!(b"igrave"), 278), (c!(b"dcroat"), 556),
                (c!(b"guilsinglleft"), 333), (c!(b"h"), 556), (c!(b"Cacute"), 722), (c!(b"plus"), 570),
                (c!(b"P"), 611), (c!(b"lslash"), 278), (c!(b"six"), 500), (c!(b"edotaccent"), 444),
                (c!(b"bar"), 220), (c!(b"quotesingle"), 278), (c!(b"multiply"), 570), (c!(b"i"), 278),
                (c!(b"onequarter"), 750), (c!(b"braceright"), 394), (c!(b"braceleft"), 394), (c!(b"acute"), 333),
                (c!(b"oacute"), 500), (c!(b"Yacute"), 722), (c!(b"daggerdbl"), 500), (c!(b"Atilde"), 722),
                (c!(b"Edieresis"), 667), (c!(b"ntilde"), 556), (c!(b"fi"), 556), (c!(b"trademark"), 1000),
                (c!(b"ampersand"), 833), (c!(b"Lcommaaccent"), 667), (c!(b"O"), 778), (c!(b"Icircumflex"), 389),
                (c!(b"nacute"), 556), (c!(b"dieresis"), 333), (c!(b"Eacute"), 667), (c!(b"two"), 500),
                (c!(b"uacute"), 556), (c!(b"seven"), 500), (c!(b"Udieresis"), 722), (c!(b"Abreve"), 722),
                (c!(b"Iacute"), 389), (c!(b"bullet"), 350), (c!(b"eogonek"), 444), (c!(b"eacute"), 444),
                (c!(b"Zdotaccent"), 667), (c!(b"scaron"), 389), (c!(b"guillemotright"), 500), (c!(b"aacute"), 500),
                (c!(b"Otilde"), 778), (c!(b"umacron"), 556), (c!(b"Tcaron"), 667), (c!(b"ugrave"), 556),
                (c!(b"dcaron"), 672), (c!(b"hyphen"), 333), (c!(b"Oslash"), 778), (c!(b"a"), 500), (c!(b"B"), 667),
                (c!(b"yacute"), 500), (c!(b"kcommaaccent"), 556), (c!(b"Rcaron"), 722), (c!(b"R"), 722),
                (c!(b"ydieresis"), 500), (c!(b"S"), 556), (c!(b"omacron"), 500), (c!(b"comma"), 250),
                (c!(b"Delta"), 612), (c!(b"Gbreve"), 778), (c!(b"ordfeminine"), 300), (c!(b"quotedblleft"), 500),
                (c!(b"Rcommaaccent"), 722), (c!(b"ograve"), 500), (c!(b"Lacute"), 667), (c!(b"Idieresis"), 389),
                (c!(b"sacute"), 389), (c!(b"f"), 333), (c!(b"otilde"), 500), (c!(b"parenright"), 333),
                (c!(b"gcommaaccent"), 500), (c!(b"Ohungarumlaut"), 778), (c!(b"bracketleft"), 333),
                (c!(b"fraction"), 167), (c!(b"Sacute"), 556), (c!(b"Adieresis"), 722), (c!(b"Uacute"), 722),
                (c!(b"atilde"), 500), (c!(b"Zacute"), 667), (c!(b"asciitilde"), 520), (c!(b"H"), 778),
                (c!(b"sterling"), 500), (c!(b"greaterequal"), 549), (c!(b"at"), 930), (c!(b"Lslash"), 667),
                (c!(b"Uogonek"), 722), (c!(b"caron"), 333), (c!(b"lacute"), 278), (c!(b"notequal"), 549),
                (c!(b"Agrave"), 722), (c!(b"AE"), 1000), (c!(b"exclam"), 333), (c!(b"Acircumflex"), 722),
                (c!(b"oslash"), 500), (c!(b"threequarters"), 750), (c!(b"J"), 500), (c!(b"ohungarumlaut"), 500),
                (c!(b"Ecircumflex"), 667), (c!(b"L"), 667), (c!(b"z"), 444), (c!(b"Uhungarumlaut"), 722),
                (c!(b"egrave"), 444), (c!(b"uring"), 556), (c!(b"s"), 389), (c!(b"c"), 444), (c!(b"d"), 556),
                (c!(b"eight"), 500), (c!(b"I"), 389), (c!(b"one"), 500), (c!(b"periodcentered"), 250),
                (c!(b"ellipsis"), 1000), (c!(b"Aring"), 722), (c!(b"agrave"), 500), (c!(b"Oacute"), 778),
                (c!(b"t"), 333), (c!(b"quotedbl"), 555), (c!(b"Eogonek"), 667), (c!(b"macron"), 333),
                (c!(b"Lcaron"), 667), (c!(b"ordmasculine"), 330), (c!(b"questiondown"), 500),
                (c!(b"backslash"), 278), (c!(b"slash"), 278), (c!(b"r"), 444), (c!(b"ucircumflex"), 556),
                (c!(b"three"), 500), (c!(b"lozenge"), 494), (c!(b"V"), 722), (c!(b"Q"), 778),
                (c!(b"exclamdown"), 333), (c!(b"Umacron"), 722), (c!(b"zacute"), 444), (c!(b"ncaron"), 556),
                (c!(b"adieresis"), 500), (c!(b"quoteright"), 333), (c!(b"uogonek"), 556), (c!(b"semicolon"), 333),
                (c!(b"guilsinglright"), 333), (c!(b"Amacron"), 722), (c!(b"breve"), 333), (c!(b"Dcaron"), 722),
                (c!(b"Z"), 667), (c!(b"ecircumflex"), 444), (c!(b"lcaron"), 394), (c!(b"paragraph"), 540),
                (c!(b"zcaron"), 444), (c!(b"aring"), 500), (c!(b"Ydieresis"), 722), (c!(b"section"), 500),
                (c!(b"Scaron"), 556), (c!(b"degree"), 400), (c!(b"Euro"), 500), (c!(b"florin"), 500),
                (c!(b"iogonek"), 278), (c!(b"Scommaaccent"), 556), (c!(b"Aacute"), 722), (c!(b"b"), 556),
                (c!(b"K"), 778), (c!(b"dotlessi"), 278), (c!(b"p"), 556), (c!(b"Ntilde"), 722),
                (c!(b"radical"), 549), (c!(b"g"), 500), (c!(b"colon"), 333), (c!(b"ccedilla"), 444),
                (c!(b"plusminus"), 570), (c!(b"cedilla"), 333), (c!(b"Idotaccent"), 389),
                (c!(b"quotedblright"), 500), (c!(b"Eth"), 722), (c!(b"five"), 500), (c!(b"X"), 722),
                (c!(b"asciicircum"), 581), (c!(b"Odieresis"), 778), (c!(b"oe"), 722), (c!(b"aogonek"), 500),
                (c!(b"Egrave"), 667), (c!(b"ring"), 333), (c!(b"emdash"), 1000), (c!(b"Gcommaaccent"), 778),
                (c!(b"quoteleft"), 333), (c!(b"registered"), 747), (c!(b"k"), 556), (c!(b"copyright"), 747),
                (c!(b"Racute"), 722), (c!(b"lcommaaccent"), 278), (c!(b"onehalf"), 750), (c!(b"uhungarumlaut"), 556),
                (c!(b"gbreve"), 500), (c!(b"Ecaron"), 667), (c!(b"threesuperior"), 300), (c!(b"zdotaccent"), 444),
                (c!(b"n"), 556), (c!(b"Emacron"), 667), (c!(b"asterisk"), 500), (c!(b"scommaaccent"), 389),
                (c!(b"onesuperior"), 300), (c!(b"greater"), 570), (c!(b"percent"), 1000), (c!(b"o"), 500),
                (c!(b"abreve"), 500), (c!(b"Imacron"), 389), (c!(b"iacute"), 278), (c!(b"e"), 444),
                (c!(b"icircumflex"), 278), (c!(b"q"), 556), (c!(b"l"), 278), (c!(b"dagger"), 500),
                (c!(b"equal"), 570), (c!(b"N"), 722), (c!(b"C"), 722), (c!(b"u"), 556), (c!(b"Ugrave"), 722),
                (c!(b"germandbls"), 556), (c!(b"thorn"), 556), (c!(b"commaaccent"), 250), (c!(b"bracketright"), 333),
                (c!(b"W"), 1000), (c!(b"Ccedilla"), 722), (c!(b"Igrave"), 389), (c!(b"zero"), 500),
                (c!(b"period"), 250), (c!(b"scedilla"), 389), (c!(b"udieresis"), 556), (c!(b"perthousand"), 1000),
                (c!(b"Edotaccent"), 667), (c!(b"acircumflex"), 500), (c!(b"Ocircumflex"), 778), (c!(b"F"), 611),
                (c!(b"Uring"), 722), (c!(b"G"), 778), (c!(b"T"), 667), (c!(b"M"), 944), (c!(b"odieresis"), 500),
                (c!(b"Ograve"), 778), (c!(b"numbersign"), 500), (c!(b"divide"), 570), (c!(b"emacron"), 444),
                (c!(b"amacron"), 500), (c!(b"Ncommaaccent"), 722), (c!(b"endash"), 500), (c!(b"guillemotleft"), 500),
                (c!(b"fl"), 556), (c!(b"E"), 667), (c!(b"quotedblbase"), 500), (c!(b"ecaron"), 444),
                (c!(b"Aogonek"), 722), (c!(b"brokenbar"), 220), (c!(b"w"), 722), (c!(b"Thorn"), 611),
                (c!(b"space"), 250), (c!(b"eth"), 500), (c!(b"twosuperior"), 300), (c!(b"Y"), 722),
                (c!(b"yen"), 500), (c!(b"hungarumlaut"), 333), (c!(b"Ccaron"), 722), (c!(b"j"), 333),
                (c!(b"Omacron"), 778), (c!(b"lessequal"), 549), (c!(b"Ucircumflex"), 722), (c!(b"ccaron"), 444),
                (c!(b"grave"), 333), (c!(b"Scedilla"), 556), (c!(b"quotesinglbase"), 333), (c!(b"currency"), 500),
                (c!(b"nine"), 500), (c!(b"parenleft"), 333), (c!(b"ogonek"), 333), (c!(b"idieresis"), 278),
                (c!(b"circumflex"), 333), (c!(b"Zcaron"), 667), (c!(b"ocircumflex"), 500), (c!(b"less"), 570),
                (c!(b"minus"), 570), (c!(b"four"), 500), (c!(b"ae"), 722), (c!(b"cent"), 500),
                (c!(b"Tcommaaccent"), 667), (c!(b"dollar"), 500), (c!(b"v"), 500), (c!(b"Nacute"), 722),
                (c!(b"dotaccent"), 333), (c!(b"underscore"), 500), (c!(b"D"), 722), (c!(b"mu"), 556),
                (c!(b"racute"), 444), (c!(b"rcommaaccent"), 444), (c!(b"imacron"), 278), (c!(b"Kcommaaccent"), 778),
                (c!(b"tilde"), 333),
            ];
            for (i, &(name, width)) in (0..).zip(&ROWS) {
                self.memory.set(self.timesBoldWidthsTab.at(i).name(), name);
                self.memory.set(self.timesBoldWidthsTab.at(i).width(), width);
            }
        }
        {
            static ROWS: [(Ptr<i8>, u16); 315] = [
                (c!(b"M"), 889), (c!(b"odieresis"), 500), (c!(b"Ograve"), 722), (c!(b"T"), 611),
                (c!(b"amacron"), 500), (c!(b"Ncommaaccent"), 722), (c!(b"numbersign"), 500), (c!(b"divide"), 570),
                (c!(b"emacron"), 444), (c!(b"fl"), 556), (c!(b"E"), 667), (c!(b"quotedblbase"), 500),
                (c!(b"endash"), 500), (c!(b"guillemotleft"), 500), (c!(b"w"), 667), (c!(b"Thorn"), 611),
                (c!(b"space"), 250), (c!(b"eth"), 500), (c!(b"twosuperior"), 300), (c!(b"ecaron"), 444),
                (c!(b"Aogonek"), 667), (c!(b"brokenbar"), 220), (c!(b"commaaccent"), 250),
                (c!(b"bracketright"), 333), (c!(b"W"), 889), (c!(b"Ugrave"), 722), (c!(b"germandbls"), 500),
                (c!(b"thorn"), 500), (c!(b"zero"), 500), (c!(b"period"), 250), (c!(b"scedilla"), 389),
                (c!(b"udieresis"), 556), (c!(b"Ccedilla"), 667), (c!(b"Igrave"), 389), (c!(b"Ocircumflex"), 722),
                (c!(b"F"), 667), (c!(b"Uring"), 722), (c!(b"Edotaccent"), 667), (c!(b"perthousand"), 1000),
                (c!(b"acircumflex"), 500), (c!(b"G"), 722), (c!(b"circumflex"), 333), (c!(b"Zcaron"), 611),
                (c!(b"ogonek"), 333), (c!(b"idieresis"), 278), (c!(b"ae"), 722), (c!(b"cent"), 500),
                (c!(b"ocircumflex"), 500), (c!(b"less"), 570), (c!(b"minus"), 606), (c!(b"four"), 500),
                (c!(b"dollar"), 500), (c!(b"Tcommaaccent"), 611), (c!(b"v"), 444), (c!(b"Nacute"), 722),
                (c!(b"dotaccent"), 333), (c!(b"rcommaaccent"), 389), (c!(b"Kcommaaccent"), 667),
                (c!(b"imacron"), 278), (c!(b"tilde"), 333), (c!(b"underscore"), 500), (c!(b"mu"), 576),
                (c!(b"D"), 722), (c!(b"racute"), 389), (c!(b"hungarumlaut"), 333), (c!(b"j"), 278),
                (c!(b"Ccaron"), 667), (c!(b"yen"), 500), (c!(b"Y"), 611), (c!(b"ccaron"), 444),
                (c!(b"lessequal"), 549), (c!(b"Ucircumflex"), 722), (c!(b"Omacron"), 722),
                (c!(b"quotesinglbase"), 333), (c!(b"grave"), 333), (c!(b"Scedilla"), 556), (c!(b"parenleft"), 333),
                (c!(b"currency"), 500), (c!(b"nine"), 500), (c!(b"Ntilde"), 722), (c!(b"radical"), 549),
                (c!(b"dotlessi"), 278), (c!(b"p"), 500), (c!(b"plusminus"), 570), (c!(b"Idotaccent"), 389),
                (c!(b"cedilla"), 333), (c!(b"quotedblright"), 500), (c!(b"Eth"), 722), (c!(b"colon"), 333),
                (c!(b"g"), 500), (c!(b"ccedilla"), 444), (c!(b"Odieresis"), 722), (c!(b"oe"), 722),
                (c!(b"five"), 500), (c!(b"X"), 667), (c!(b"asciicircum"), 570), (c!(b"emdash"), 1000),
                (c!(b"aogonek"), 500), (c!(b"Egrave"), 667), (c!(b"ring"), 333), (c!(b"Dcaron"), 722),
                (c!(b"Z"), 611), (c!(b"ecircumflex"), 444), (c!(b"Amacron"), 667), (c!(b"breve"), 333),
                (c!(b"lcaron"), 382), (c!(b"paragraph"), 500), (c!(b"zcaron"), 389), (c!(b"aring"), 500),
                (c!(b"Ydieresis"), 611), (c!(b"Euro"), 500), (c!(b"iogonek"), 278), (c!(b"florin"), 500),
                (c!(b"section"), 500), (c!(b"Scaron"), 556), (c!(b"degree"), 400), (c!(b"K"), 667),
                (c!(b"Scommaaccent"), 556), (c!(b"Aacute"), 667), (c!(b"b"), 500), (c!(b"greater"), 570),
                (c!(b"asterisk"), 500), (c!(b"Emacron"), 667), (c!(b"scommaaccent"), 389), (c!(b"onesuperior"), 300),
                (c!(b"percent"), 833), (c!(b"o"), 500), (c!(b"icircumflex"), 278), (c!(b"abreve"), 500),
                (c!(b"Imacron"), 389), (c!(b"e"), 444), (c!(b"iacute"), 278), (c!(b"dagger"), 500),
                (c!(b"equal"), 570), (c!(b"N"), 722), (c!(b"C"), 667), (c!(b"u"), 556), (c!(b"q"), 500),
                (c!(b"l"), 278), (c!(b"quoteleft"), 333), (c!(b"registered"), 747), (c!(b"Gcommaaccent"), 722),
                (c!(b"Racute"), 667), (c!(b"k"), 500), (c!(b"copyright"), 747), (c!(b"lcommaaccent"), 278),
                (c!(b"onehalf"), 750), (c!(b"gbreve"), 500), (c!(b"uhungarumlaut"), 556), (c!(b"n"), 556),
                (c!(b"Ecaron"), 667), (c!(b"threesuperior"), 300), (c!(b"zdotaccent"), 389), (c!(b"Uacute"), 722),
                (c!(b"atilde"), 500), (c!(b"Zacute"), 611), (c!(b"fraction"), 167), (c!(b"Sacute"), 556),
                (c!(b"Adieresis"), 667), (c!(b"asciitilde"), 570), (c!(b"Uogonek"), 722), (c!(b"Lslash"), 611),
                (c!(b"caron"), 333), (c!(b"lacute"), 278), (c!(b"H"), 778), (c!(b"sterling"), 500),
                (c!(b"greaterequal"), 549), (c!(b"at"), 832), (c!(b"threequarters"), 750), (c!(b"J"), 500),
                (c!(b"ohungarumlaut"), 500), (c!(b"Ecircumflex"), 667), (c!(b"L"), 611), (c!(b"notequal"), 549),
                (c!(b"Agrave"), 667), (c!(b"exclam"), 389), (c!(b"AE"), 944), (c!(b"Acircumflex"), 667),
                (c!(b"oslash"), 500), (c!(b"ograve"), 500), (c!(b"Rcommaaccent"), 667), (c!(b"Lacute"), 611),
                (c!(b"sacute"), 389), (c!(b"Idieresis"), 389), (c!(b"f"), 333), (c!(b"gcommaaccent"), 500),
                (c!(b"Ohungarumlaut"), 722), (c!(b"bracketleft"), 333), (c!(b"otilde"), 500),
                (c!(b"parenright"), 333), (c!(b"Eogonek"), 667), (c!(b"macron"), 333), (c!(b"backslash"), 278),
                (c!(b"Lcaron"), 611), (c!(b"ordmasculine"), 300), (c!(b"questiondown"), 500), (c!(b"three"), 500),
                (c!(b"slash"), 278), (c!(b"r"), 389), (c!(b"ucircumflex"), 556), (c!(b"zacute"), 389),
                (c!(b"Umacron"), 722), (c!(b"ncaron"), 556), (c!(b"adieresis"), 500), (c!(b"lozenge"), 494),
                (c!(b"V"), 667), (c!(b"Q"), 722), (c!(b"exclamdown"), 389), (c!(b"quoteright"), 333),
                (c!(b"uogonek"), 556), (c!(b"semicolon"), 333), (c!(b"guilsinglright"), 333), (c!(b"egrave"), 444),
                (c!(b"uring"), 556), (c!(b"s"), 389), (c!(b"z"), 389), (c!(b"Uhungarumlaut"), 722),
                (c!(b"one"), 500), (c!(b"I"), 389), (c!(b"eight"), 500), (c!(b"periodcentered"), 250),
                (c!(b"c"), 444), (c!(b"d"), 500), (c!(b"agrave"), 500), (c!(b"ellipsis"), 1000), (c!(b"Aring"), 667),
                (c!(b"t"), 278), (c!(b"quotedbl"), 555), (c!(b"Oacute"), 722), (c!(b"six"), 500),
                (c!(b"edotaccent"), 444), (c!(b"lslash"), 278), (c!(b"P"), 611), (c!(b"i"), 278),
                (c!(b"multiply"), 570), (c!(b"bar"), 220), (c!(b"quotesingle"), 278), (c!(b"braceleft"), 348),
                (c!(b"braceright"), 348), (c!(b"acute"), 333), (c!(b"onequarter"), 750), (c!(b"Atilde"), 667),
                (c!(b"Edieresis"), 667), (c!(b"oacute"), 500), (c!(b"Yacute"), 611), (c!(b"daggerdbl"), 500),
                (c!(b"ncommaaccent"), 556), (c!(b"tcommaaccent"), 278), (c!(b"logicalnot"), 606),
                (c!(b"cacute"), 444), (c!(b"Dcroat"), 722), (c!(b"tcaron"), 366), (c!(b"rcaron"), 389),
                (c!(b"x"), 500), (c!(b"Iogonek"), 389), (c!(b"edieresis"), 444), (c!(b"y"), 444),
                (c!(b"Ncaron"), 722), (c!(b"m"), 778), (c!(b"OE"), 944), (c!(b"U"), 722), (c!(b"partialdiff"), 494),
                (c!(b"igrave"), 278), (c!(b"dcroat"), 500), (c!(b"question"), 500), (c!(b"summation"), 600),
                (c!(b"A"), 667), (c!(b"guilsinglleft"), 333), (c!(b"Cacute"), 667), (c!(b"h"), 556),
                (c!(b"plus"), 570), (c!(b"Otilde"), 722), (c!(b"umacron"), 556), (c!(b"Tcaron"), 611),
                (c!(b"aacute"), 500), (c!(b"B"), 667), (c!(b"kcommaaccent"), 500), (c!(b"Rcaron"), 667),
                (c!(b"yacute"), 444), (c!(b"ydieresis"), 444), (c!(b"R"), 667), (c!(b"ugrave"), 556),
                (c!(b"dcaron"), 608), (c!(b"Oslash"), 722), (c!(b"hyphen"), 333), (c!(b"a"), 500),
                (c!(b"omacron"), 500), (c!(b"Delta"), 612), (c!(b"comma"), 250), (c!(b"Gbreve"), 722),
                (c!(b"S"), 556), (c!(b"quotedblleft"), 500), (c!(b"ordfeminine"), 266), (c!(b"trademark"), 1000),
                (c!(b"ampersand"), 778), (c!(b"Lcommaaccent"), 611), (c!(b"ntilde"), 556), (c!(b"fi"), 556),
                (c!(b"dieresis"), 333), (c!(b"Eacute"), 667), (c!(b"O"), 722), (c!(b"Icircumflex"), 389),
                (c!(b"nacute"), 556), (c!(b"Abreve"), 667), (c!(b"Udieresis"), 722), (c!(b"Iacute"), 389),
                (c!(b"two"), 500), (c!(b"uacute"), 556), (c!(b"seven"), 500), (c!(b"scaron"), 389),
                (c!(b"guillemotright"), 500), (c!(b"bullet"), 350), (c!(b"eogonek"), 444), (c!(b"eacute"), 444),
                (c!(b"Zdotaccent"), 611),
            ];
            for (i, &(name, width)) in (0..).zip(&ROWS) {
                self.memory.set(self.timesBoldItalicWidthsTab.at(i).name(), name);
                self.memory.set(self.timesBoldItalicWidthsTab.at(i).width(), width);
            }
        }
        {
            static ROWS: [(Ptr<i8>, u16); 315] = [
                (c!(b"quoteright"), 333), (c!(b"uogonek"), 500), (c!(b"semicolon"), 333),
                (c!(b"guilsinglright"), 333), (c!(b"Umacron"), 722), (c!(b"zacute"), 389), (c!(b"ncaron"), 500),
                (c!(b"adieresis"), 500), (c!(b"lozenge"), 471), (c!(b"V"), 611), (c!(b"Q"), 722),
                (c!(b"exclamdown"), 389), (c!(b"three"), 500), (c!(b"slash"), 278), (c!(b"r"), 389),
                (c!(b"ucircumflex"), 500), (c!(b"Eogonek"), 611), (c!(b"macron"), 333), (c!(b"ordmasculine"), 310),
                (c!(b"Lcaron"), 611), (c!(b"questiondown"), 500), (c!(b"backslash"), 278), (c!(b"t"), 278),
                (c!(b"quotedbl"), 420), (c!(b"Oacute"), 722), (c!(b"agrave"), 500), (c!(b"ellipsis"), 889),
                (c!(b"Aring"), 611), (c!(b"I"), 333), (c!(b"one"), 500), (c!(b"eight"), 500),
                (c!(b"periodcentered"), 250), (c!(b"c"), 444), (c!(b"d"), 500), (c!(b"egrave"), 444),
                (c!(b"uring"), 500), (c!(b"s"), 389), (c!(b"Uhungarumlaut"), 722), (c!(b"z"), 389),
                (c!(b"threequarters"), 750), (c!(b"J"), 444), (c!(b"ohungarumlaut"), 500), (c!(b"Ecircumflex"), 611),
                (c!(b"L"), 556), (c!(b"notequal"), 549), (c!(b"Agrave"), 611), (c!(b"AE"), 889),
                (c!(b"exclam"), 333), (c!(b"Acircumflex"), 611), (c!(b"oslash"), 500), (c!(b"caron"), 333),
                (c!(b"Uogonek"), 722), (c!(b"Lslash"), 556), (c!(b"lacute"), 278), (c!(b"H"), 722),
                (c!(b"sterling"), 500), (c!(b"at"), 920), (c!(b"greaterequal"), 549), (c!(b"asciitilde"), 541),
                (c!(b"Uacute"), 722), (c!(b"atilde"), 500), (c!(b"Zacute"), 556), (c!(b"fraction"), 167),
                (c!(b"Adieresis"), 611), (c!(b"Sacute"), 500), (c!(b"gcommaaccent"), 500),
                (c!(b"Ohungarumlaut"), 722), (c!(b"bracketleft"), 389), (c!(b"otilde"), 500),
                (c!(b"parenright"), 333), (c!(b"f"), 278), (c!(b"Lacute"), 556), (c!(b"sacute"), 389),
                (c!(b"Idieresis"), 333), (c!(b"ograve"), 500), (c!(b"Rcommaaccent"), 611),
                (c!(b"quotedblleft"), 556), (c!(b"ordfeminine"), 276), (c!(b"omacron"), 500), (c!(b"Delta"), 612),
                (c!(b"comma"), 250), (c!(b"Gbreve"), 722), (c!(b"S"), 500), (c!(b"B"), 611),
                (c!(b"kcommaaccent"), 444), (c!(b"yacute"), 444), (c!(b"Rcaron"), 611), (c!(b"R"), 611),
                (c!(b"ydieresis"), 444), (c!(b"ugrave"), 500), (c!(b"dcaron"), 544), (c!(b"Oslash"), 722),
                (c!(b"hyphen"), 333), (c!(b"a"), 500), (c!(b"umacron"), 500), (c!(b"Otilde"), 722),
                (c!(b"Tcaron"), 556), (c!(b"aacute"), 500), (c!(b"scaron"), 389), (c!(b"guillemotright"), 500),
                (c!(b"eogonek"), 444), (c!(b"bullet"), 350), (c!(b"eacute"), 444), (c!(b"Zdotaccent"), 556),
                (c!(b"Udieresis"), 722), (c!(b"Abreve"), 611), (c!(b"Iacute"), 333), (c!(b"two"), 500),
                (c!(b"uacute"), 500), (c!(b"seven"), 500), (c!(b"dieresis"), 333), (c!(b"Eacute"), 611),
                (c!(b"O"), 722), (c!(b"Icircumflex"), 333), (c!(b"nacute"), 500), (c!(b"trademark"), 980),
                (c!(b"ampersand"), 778), (c!(b"Lcommaaccent"), 556), (c!(b"ntilde"), 500), (c!(b"fi"), 500),
                (c!(b"Atilde"), 611), (c!(b"Edieresis"), 611), (c!(b"Yacute"), 556), (c!(b"oacute"), 500),
                (c!(b"daggerdbl"), 500), (c!(b"braceleft"), 400), (c!(b"braceright"), 400), (c!(b"acute"), 333),
                (c!(b"onequarter"), 750), (c!(b"multiply"), 675), (c!(b"i"), 278), (c!(b"bar"), 275),
                (c!(b"quotesingle"), 214), (c!(b"six"), 500), (c!(b"edotaccent"), 444), (c!(b"P"), 611),
                (c!(b"lslash"), 278), (c!(b"guilsinglleft"), 333), (c!(b"h"), 500), (c!(b"Cacute"), 667),
                (c!(b"plus"), 675), (c!(b"igrave"), 278), (c!(b"dcroat"), 500), (c!(b"question"), 500),
                (c!(b"summation"), 600), (c!(b"A"), 611), (c!(b"x"), 444), (c!(b"Iogonek"), 333), (c!(b"y"), 444),
                (c!(b"edieresis"), 444), (c!(b"Ncaron"), 667), (c!(b"m"), 722), (c!(b"OE"), 944), (c!(b"U"), 722),
                (c!(b"partialdiff"), 476), (c!(b"ncommaaccent"), 500), (c!(b"tcommaaccent"), 278),
                (c!(b"logicalnot"), 675), (c!(b"cacute"), 444), (c!(b"Dcroat"), 722), (c!(b"tcaron"), 300),
                (c!(b"rcaron"), 389), (c!(b"rcommaaccent"), 389), (c!(b"Kcommaaccent"), 667), (c!(b"imacron"), 278),
                (c!(b"tilde"), 333), (c!(b"underscore"), 500), (c!(b"mu"), 500), (c!(b"D"), 722),
                (c!(b"racute"), 389), (c!(b"Tcommaaccent"), 556), (c!(b"dollar"), 500), (c!(b"v"), 444),
                (c!(b"Nacute"), 667), (c!(b"dotaccent"), 333), (c!(b"ae"), 667), (c!(b"cent"), 500),
                (c!(b"ocircumflex"), 500), (c!(b"less"), 675), (c!(b"four"), 500), (c!(b"minus"), 675),
                (c!(b"circumflex"), 333), (c!(b"Zcaron"), 556), (c!(b"ogonek"), 333), (c!(b"idieresis"), 278),
                (c!(b"parenleft"), 333), (c!(b"currency"), 500), (c!(b"nine"), 500), (c!(b"quotesinglbase"), 333),
                (c!(b"grave"), 333), (c!(b"Scedilla"), 500), (c!(b"ccaron"), 444), (c!(b"lessequal"), 549),
                (c!(b"Omacron"), 722), (c!(b"Ucircumflex"), 722), (c!(b"hungarumlaut"), 333), (c!(b"j"), 278),
                (c!(b"Ccaron"), 667), (c!(b"Y"), 556), (c!(b"yen"), 500), (c!(b"w"), 667), (c!(b"space"), 250),
                (c!(b"Thorn"), 611), (c!(b"eth"), 500), (c!(b"twosuperior"), 300), (c!(b"ecaron"), 444),
                (c!(b"brokenbar"), 275), (c!(b"Aogonek"), 611), (c!(b"fl"), 500), (c!(b"quotedblbase"), 556),
                (c!(b"E"), 611), (c!(b"endash"), 500), (c!(b"guillemotleft"), 500), (c!(b"amacron"), 500),
                (c!(b"Ncommaaccent"), 667), (c!(b"numbersign"), 500), (c!(b"divide"), 675), (c!(b"emacron"), 444),
                (c!(b"M"), 833), (c!(b"odieresis"), 500), (c!(b"Ograve"), 722), (c!(b"T"), 556), (c!(b"G"), 722),
                (c!(b"F"), 611), (c!(b"Ocircumflex"), 722), (c!(b"Uring"), 722), (c!(b"Edotaccent"), 611),
                (c!(b"perthousand"), 1000), (c!(b"acircumflex"), 500), (c!(b"zero"), 500), (c!(b"period"), 250),
                (c!(b"scedilla"), 389), (c!(b"udieresis"), 500), (c!(b"Ccedilla"), 667), (c!(b"Igrave"), 333),
                (c!(b"commaaccent"), 250), (c!(b"bracketright"), 389), (c!(b"W"), 833), (c!(b"Ugrave"), 722),
                (c!(b"germandbls"), 500), (c!(b"thorn"), 500), (c!(b"dagger"), 500), (c!(b"equal"), 675),
                (c!(b"N"), 667), (c!(b"C"), 667), (c!(b"u"), 500), (c!(b"q"), 500), (c!(b"l"), 278),
                (c!(b"icircumflex"), 278), (c!(b"abreve"), 500), (c!(b"Imacron"), 333), (c!(b"iacute"), 278),
                (c!(b"e"), 444), (c!(b"percent"), 833), (c!(b"o"), 500), (c!(b"greater"), 675),
                (c!(b"Emacron"), 611), (c!(b"scommaaccent"), 389), (c!(b"asterisk"), 500), (c!(b"onesuperior"), 300),
                (c!(b"n"), 500), (c!(b"Ecaron"), 611), (c!(b"threesuperior"), 300), (c!(b"zdotaccent"), 389),
                (c!(b"lcommaaccent"), 278), (c!(b"onehalf"), 750), (c!(b"gbreve"), 500), (c!(b"uhungarumlaut"), 500),
                (c!(b"Racute"), 611), (c!(b"k"), 444), (c!(b"copyright"), 760), (c!(b"quoteleft"), 333),
                (c!(b"registered"), 760), (c!(b"Gcommaaccent"), 722), (c!(b"emdash"), 889), (c!(b"aogonek"), 500),
                (c!(b"Egrave"), 611), (c!(b"ring"), 333), (c!(b"Odieresis"), 722), (c!(b"oe"), 667),
                (c!(b"five"), 500), (c!(b"X"), 611), (c!(b"asciicircum"), 422), (c!(b"plusminus"), 675),
                (c!(b"Idotaccent"), 333), (c!(b"cedilla"), 333), (c!(b"quotedblright"), 556), (c!(b"Eth"), 722),
                (c!(b"g"), 500), (c!(b"colon"), 333), (c!(b"ccedilla"), 444), (c!(b"Ntilde"), 667),
                (c!(b"radical"), 453), (c!(b"dotlessi"), 278), (c!(b"p"), 500), (c!(b"K"), 667),
                (c!(b"Scommaaccent"), 500), (c!(b"Aacute"), 611), (c!(b"b"), 500), (c!(b"Euro"), 500),
                (c!(b"iogonek"), 278), (c!(b"florin"), 500), (c!(b"section"), 500), (c!(b"Scaron"), 500),
                (c!(b"degree"), 400), (c!(b"lcaron"), 300), (c!(b"paragraph"), 523), (c!(b"zcaron"), 389),
                (c!(b"aring"), 500), (c!(b"Ydieresis"), 556), (c!(b"Dcaron"), 722), (c!(b"Z"), 556),
                (c!(b"ecircumflex"), 444), (c!(b"Amacron"), 611), (c!(b"breve"), 333),
            ];
            for (i, &(name, width)) in (0..).zip(&ROWS) {
                self.memory.set(self.timesItalicWidthsTab.at(i).name(), name);
                self.memory.set(self.timesItalicWidthsTab.at(i).width(), width);
            }
        }
        {
            static ROWS: [(Ptr<i8>, u16); 315] = [
                (c!(b"greaterequal"), 549), (c!(b"at"), 921), (c!(b"sterling"), 500), (c!(b"H"), 722),
                (c!(b"caron"), 333), (c!(b"Uogonek"), 722), (c!(b"Lslash"), 611), (c!(b"lacute"), 278),
                (c!(b"Acircumflex"), 722), (c!(b"oslash"), 500), (c!(b"notequal"), 549), (c!(b"Agrave"), 722),
                (c!(b"AE"), 889), (c!(b"exclam"), 333), (c!(b"ohungarumlaut"), 500), (c!(b"L"), 611),
                (c!(b"Ecircumflex"), 611), (c!(b"threequarters"), 750), (c!(b"J"), 389), (c!(b"Sacute"), 556),
                (c!(b"Adieresis"), 722), (c!(b"fraction"), 167), (c!(b"atilde"), 444), (c!(b"Zacute"), 611),
                (c!(b"Uacute"), 722), (c!(b"asciitilde"), 541), (c!(b"f"), 333), (c!(b"parenright"), 333),
                (c!(b"otilde"), 500), (c!(b"Ohungarumlaut"), 722), (c!(b"bracketleft"), 333),
                (c!(b"gcommaaccent"), 500), (c!(b"Rcommaaccent"), 667), (c!(b"ograve"), 500), (c!(b"sacute"), 389),
                (c!(b"Idieresis"), 333), (c!(b"Lacute"), 611), (c!(b"Q"), 722), (c!(b"exclamdown"), 333),
                (c!(b"lozenge"), 471), (c!(b"V"), 722), (c!(b"ncaron"), 500), (c!(b"adieresis"), 444),
                (c!(b"zacute"), 444), (c!(b"Umacron"), 722), (c!(b"semicolon"), 278), (c!(b"guilsinglright"), 333),
                (c!(b"quoteright"), 333), (c!(b"uogonek"), 500), (c!(b"Eogonek"), 611), (c!(b"macron"), 333),
                (c!(b"ordmasculine"), 310), (c!(b"Lcaron"), 611), (c!(b"backslash"), 278),
                (c!(b"questiondown"), 444), (c!(b"ucircumflex"), 500), (c!(b"r"), 333), (c!(b"slash"), 278),
                (c!(b"three"), 500), (c!(b"Aring"), 722), (c!(b"ellipsis"), 1000), (c!(b"agrave"), 444),
                (c!(b"Oacute"), 722), (c!(b"quotedbl"), 408), (c!(b"t"), 278), (c!(b"Uhungarumlaut"), 722),
                (c!(b"z"), 444), (c!(b"uring"), 500), (c!(b"s"), 389), (c!(b"egrave"), 444), (c!(b"c"), 444),
                (c!(b"d"), 500), (c!(b"periodcentered"), 250), (c!(b"I"), 333), (c!(b"eight"), 500),
                (c!(b"one"), 500), (c!(b"onequarter"), 750), (c!(b"braceright"), 480), (c!(b"braceleft"), 480),
                (c!(b"acute"), 333), (c!(b"daggerdbl"), 500), (c!(b"oacute"), 500), (c!(b"Yacute"), 722),
                (c!(b"Edieresis"), 611), (c!(b"Atilde"), 722), (c!(b"P"), 556), (c!(b"lslash"), 278),
                (c!(b"six"), 500), (c!(b"edotaccent"), 444), (c!(b"quotesingle"), 180), (c!(b"bar"), 200),
                (c!(b"i"), 278), (c!(b"multiply"), 564), (c!(b"A"), 722), (c!(b"question"), 444),
                (c!(b"summation"), 600), (c!(b"igrave"), 278), (c!(b"dcroat"), 500), (c!(b"plus"), 564),
                (c!(b"guilsinglleft"), 333), (c!(b"h"), 500), (c!(b"Cacute"), 667), (c!(b"rcaron"), 333),
                (c!(b"tcaron"), 326), (c!(b"cacute"), 444), (c!(b"Dcroat"), 722), (c!(b"tcommaaccent"), 278),
                (c!(b"logicalnot"), 564), (c!(b"ncommaaccent"), 500), (c!(b"partialdiff"), 476), (c!(b"U"), 722),
                (c!(b"m"), 778), (c!(b"OE"), 889), (c!(b"Ncaron"), 722), (c!(b"x"), 500), (c!(b"edieresis"), 444),
                (c!(b"Iogonek"), 333), (c!(b"y"), 500), (c!(b"S"), 556), (c!(b"Gbreve"), 722), (c!(b"omacron"), 500),
                (c!(b"comma"), 250), (c!(b"Delta"), 612), (c!(b"ordfeminine"), 276), (c!(b"quotedblleft"), 444),
                (c!(b"aacute"), 444), (c!(b"Tcaron"), 611), (c!(b"Otilde"), 722), (c!(b"umacron"), 500),
                (c!(b"Oslash"), 722), (c!(b"hyphen"), 333), (c!(b"a"), 444), (c!(b"ugrave"), 500),
                (c!(b"dcaron"), 588), (c!(b"yacute"), 500), (c!(b"kcommaaccent"), 500), (c!(b"Rcaron"), 667),
                (c!(b"R"), 667), (c!(b"ydieresis"), 500), (c!(b"B"), 667), (c!(b"seven"), 500), (c!(b"two"), 500),
                (c!(b"uacute"), 500), (c!(b"Iacute"), 333), (c!(b"Abreve"), 722), (c!(b"Udieresis"), 722),
                (c!(b"Zdotaccent"), 611), (c!(b"eacute"), 444), (c!(b"eogonek"), 444), (c!(b"bullet"), 350),
                (c!(b"guillemotright"), 500), (c!(b"scaron"), 389), (c!(b"fi"), 556), (c!(b"ntilde"), 500),
                (c!(b"Lcommaaccent"), 611), (c!(b"trademark"), 980), (c!(b"ampersand"), 778), (c!(b"O"), 722),
                (c!(b"Icircumflex"), 333), (c!(b"nacute"), 500), (c!(b"Eacute"), 611), (c!(b"dieresis"), 333),
                (c!(b"endash"), 500), (c!(b"guillemotleft"), 500), (c!(b"E"), 611), (c!(b"quotedblbase"), 444),
                (c!(b"fl"), 556), (c!(b"brokenbar"), 200), (c!(b"Aogonek"), 722), (c!(b"ecaron"), 444),
                (c!(b"Thorn"), 556), (c!(b"space"), 250), (c!(b"twosuperior"), 300), (c!(b"eth"), 500),
                (c!(b"w"), 722), (c!(b"T"), 611), (c!(b"Ograve"), 722), (c!(b"M"), 889), (c!(b"odieresis"), 500),
                (c!(b"divide"), 564), (c!(b"emacron"), 444), (c!(b"numbersign"), 500), (c!(b"Ncommaaccent"), 722),
                (c!(b"amacron"), 444), (c!(b"acircumflex"), 444), (c!(b"Edotaccent"), 611),
                (c!(b"perthousand"), 1000), (c!(b"Uring"), 722), (c!(b"Ocircumflex"), 722), (c!(b"F"), 556),
                (c!(b"G"), 722), (c!(b"thorn"), 500), (c!(b"Ugrave"), 722), (c!(b"germandbls"), 500),
                (c!(b"bracketright"), 333), (c!(b"W"), 944), (c!(b"commaaccent"), 250), (c!(b"Igrave"), 333),
                (c!(b"Ccedilla"), 667), (c!(b"period"), 250), (c!(b"scedilla"), 389), (c!(b"udieresis"), 500),
                (c!(b"zero"), 500), (c!(b"v"), 500), (c!(b"Nacute"), 722), (c!(b"dotaccent"), 333),
                (c!(b"Tcommaaccent"), 611), (c!(b"dollar"), 500), (c!(b"mu"), 500), (c!(b"D"), 722),
                (c!(b"racute"), 333), (c!(b"underscore"), 500), (c!(b"tilde"), 333), (c!(b"rcommaaccent"), 333),
                (c!(b"Kcommaaccent"), 722), (c!(b"imacron"), 278), (c!(b"idieresis"), 278), (c!(b"ogonek"), 333),
                (c!(b"Zcaron"), 611), (c!(b"circumflex"), 333), (c!(b"four"), 500), (c!(b"minus"), 564),
                (c!(b"ocircumflex"), 500), (c!(b"less"), 564), (c!(b"cent"), 500), (c!(b"ae"), 667),
                (c!(b"grave"), 333), (c!(b"Scedilla"), 556), (c!(b"quotesinglbase"), 333), (c!(b"currency"), 500),
                (c!(b"nine"), 500), (c!(b"parenleft"), 333), (c!(b"yen"), 500), (c!(b"Y"), 722),
                (c!(b"hungarumlaut"), 333), (c!(b"Ccaron"), 667), (c!(b"j"), 278), (c!(b"lessequal"), 549),
                (c!(b"Ucircumflex"), 722), (c!(b"Omacron"), 722), (c!(b"ccaron"), 444), (c!(b"X"), 722),
                (c!(b"asciicircum"), 469), (c!(b"five"), 500), (c!(b"Odieresis"), 722), (c!(b"oe"), 722),
                (c!(b"ring"), 333), (c!(b"Egrave"), 611), (c!(b"aogonek"), 444), (c!(b"emdash"), 1000),
                (c!(b"dotlessi"), 278), (c!(b"p"), 500), (c!(b"radical"), 453), (c!(b"Ntilde"), 722),
                (c!(b"g"), 500), (c!(b"colon"), 278), (c!(b"ccedilla"), 444), (c!(b"quotedblright"), 444),
                (c!(b"Eth"), 722), (c!(b"plusminus"), 564), (c!(b"Idotaccent"), 333), (c!(b"cedilla"), 333),
                (c!(b"section"), 500), (c!(b"Scaron"), 556), (c!(b"degree"), 400), (c!(b"Euro"), 500),
                (c!(b"florin"), 500), (c!(b"iogonek"), 278), (c!(b"b"), 500), (c!(b"Scommaaccent"), 556),
                (c!(b"Aacute"), 722), (c!(b"K"), 722), (c!(b"Amacron"), 722), (c!(b"breve"), 333), (c!(b"Z"), 611),
                (c!(b"ecircumflex"), 444), (c!(b"Dcaron"), 722), (c!(b"aring"), 444), (c!(b"Ydieresis"), 722),
                (c!(b"lcaron"), 344), (c!(b"paragraph"), 453), (c!(b"zcaron"), 444), (c!(b"Imacron"), 333),
                (c!(b"abreve"), 444), (c!(b"e"), 444), (c!(b"iacute"), 278), (c!(b"icircumflex"), 278),
                (c!(b"q"), 500), (c!(b"l"), 278), (c!(b"C"), 667), (c!(b"u"), 500), (c!(b"dagger"), 500),
                (c!(b"equal"), 564), (c!(b"N"), 722), (c!(b"onesuperior"), 300), (c!(b"asterisk"), 500),
                (c!(b"Emacron"), 611), (c!(b"scommaaccent"), 389), (c!(b"greater"), 564), (c!(b"o"), 500),
                (c!(b"percent"), 833), (c!(b"gbreve"), 500), (c!(b"uhungarumlaut"), 500), (c!(b"lcommaaccent"), 278),
                (c!(b"onehalf"), 750), (c!(b"threesuperior"), 300), (c!(b"zdotaccent"), 444), (c!(b"Ecaron"), 611),
                (c!(b"n"), 500), (c!(b"Gcommaaccent"), 722), (c!(b"registered"), 760), (c!(b"quoteleft"), 333),
                (c!(b"copyright"), 760), (c!(b"k"), 500), (c!(b"Racute"), 667),
            ];
            for (i, &(name, width)) in (0..).zip(&ROWS) {
                self.memory.set(self.timesRomanWidthsTab.at(i).name(), name);
                self.memory.set(self.timesRomanWidthsTab.at(i).width(), width);
            }
        }
        {
            static ROWS: [(Ptr<i8>, u16); 202] = [
                (c!(b"a198"), 888), (c!(b"a107"), 760), (c!(b"a167"), 927), (c!(b"a97"), 392), (c!(b"a137"), 788),
                (c!(b"a175"), 930), (c!(b"a55"), 708), (c!(b"a206"), 410), (c!(b"a146"), 788), (c!(b"a27"), 759),
                (c!(b"a71"), 791), (c!(b"a79"), 784), (c!(b"a136"), 788), (c!(b"a43"), 923), (c!(b"a131"), 788),
                (c!(b"a154"), 788), (c!(b"a123"), 788), (c!(b"a8"), 537), (c!(b"a87"), 234), (c!(b"a72"), 873),
                (c!(b"a199"), 867), (c!(b"a151"), 788), (c!(b"a99"), 668), (c!(b"a126"), 788), (c!(b"a46"), 749),
                (c!(b"a34"), 794), (c!(b"a186"), 967), (c!(b"a102"), 544), (c!(b"a205"), 509), (c!(b"a62"), 707),
                (c!(b"a140"), 788), (c!(b"a90"), 390), (c!(b"a98"), 392), (c!(b"a9"), 577), (c!(b"a178"), 883),
                (c!(b"a26"), 760), (c!(b"a40"), 833), (c!(b"a125"), 788), (c!(b"a101"), 732), (c!(b"a103"), 544),
                (c!(b"a150"), 788), (c!(b"a57"), 701), (c!(b"a18"), 974), (c!(b"a184"), 946), (c!(b"space"), 278),
                (c!(b"a74"), 762), (c!(b"a168"), 928), (c!(b"a147"), 788), (c!(b"a187"), 831), (c!(b"a110"), 694),
                (c!(b"a143"), 788), (c!(b"a36"), 823), (c!(b"a41"), 816), (c!(b"a86"), 410), (c!(b"a164"), 458),
                (c!(b"a152"), 788), (c!(b"a163"), 1016), (c!(b"a3"), 980), (c!(b"a160"), 894), (c!(b"a166"), 918),
                (c!(b"a117"), 690), (c!(b"a83"), 277), (c!(b"a29"), 786), (c!(b"a22"), 761), (c!(b"a112"), 776),
                (c!(b"a133"), 788), (c!(b"a156"), 788), (c!(b"a200"), 696), (c!(b"a81"), 438), (c!(b"a106"), 667),
                (c!(b"a100"), 668), (c!(b"a132"), 788), (c!(b"a95"), 334), (c!(b"a37"), 789), (c!(b"a58"), 826),
                (c!(b"a191"), 918), (c!(b"a56"), 682), (c!(b"a70"), 785), (c!(b"a157"), 788), (c!(b"a171"), 873),
                (c!(b"a188"), 873), (c!(b"a47"), 790), (c!(b"a14"), 855), (c!(b"a23"), 571), (c!(b"a2"), 961),
                (c!(b"a77"), 892), (c!(b"a105"), 911), (c!(b"a25"), 763), (c!(b"a202"), 974), (c!(b"a61"), 789),
                (c!(b"a10"), 692), (c!(b"a44"), 744), (c!(b"a159"), 788), (c!(b"a48"), 792), (c!(b"a124"), 788),
                (c!(b"a190"), 970), (c!(b"a20"), 846), (c!(b"a185"), 865), (c!(b"a16"), 933), (c!(b"a11"), 960),
                (c!(b"a134"), 788), (c!(b"a108"), 760), (c!(b"a28"), 754), (c!(b"a149"), 788), (c!(b"a172"), 828),
                (c!(b"a1"), 974), (c!(b"a144"), 788), (c!(b"a92"), 276), (c!(b"a66"), 786), (c!(b"a189"), 927),
                (c!(b"a54"), 707), (c!(b"a59"), 815), (c!(b"a13"), 549), (c!(b"a4"), 719), (c!(b"a82"), 138),
                (c!(b"a109"), 626), (c!(b"a170"), 834), (c!(b"a201"), 874), (c!(b"a204"), 759), (c!(b"a39"), 823),
                (c!(b"a197"), 771), (c!(b"a49"), 695), (c!(b"a139"), 788), (c!(b"a96"), 334), (c!(b"a7"), 552),
                (c!(b"a183"), 760), (c!(b"a118"), 791), (c!(b"a155"), 788), (c!(b"a148"), 788), (c!(b"a73"), 761),
                (c!(b"a75"), 759), (c!(b"a76"), 892), (c!(b"a135"), 788), (c!(b"a177"), 463), (c!(b"a104"), 910),
                (c!(b"a88"), 234), (c!(b"a142"), 788), (c!(b"a179"), 836), (c!(b"a17"), 945), (c!(b"a203"), 762),
                (c!(b"a141"), 788), (c!(b"a31"), 788), (c!(b"a129"), 788), (c!(b"a35"), 816), (c!(b"a182"), 874),
                (c!(b"a15"), 911), (c!(b"a38"), 841), (c!(b"a169"), 928), (c!(b"a67"), 787), (c!(b"a45"), 723),
                (c!(b"a93"), 317), (c!(b"a195"), 888), (c!(b"a68"), 713), (c!(b"a6"), 494), (c!(b"a24"), 677),
                (c!(b"a21"), 762), (c!(b"a192"), 748), (c!(b"a138"), 788), (c!(b"a65"), 689), (c!(b"a84"), 415),
                (c!(b"a52"), 792), (c!(b"a32"), 790), (c!(b"a33"), 793), (c!(b"a60"), 789), (c!(b"a130"), 788),
                (c!(b"a180"), 867), (c!(b"a78"), 788), (c!(b"a42"), 831), (c!(b"a196"), 748), (c!(b"a111"), 595),
                (c!(b"a53"), 759), (c!(b"a161"), 838), (c!(b"a94"), 317), (c!(b"a85"), 509), (c!(b"a51"), 768),
                (c!(b"a181"), 696), (c!(b"a176"), 931), (c!(b"a50"), 776), (c!(b"a173"), 924), (c!(b"a153"), 788),
                (c!(b"a120"), 788), (c!(b"a122"), 788), (c!(b"a193"), 836), (c!(b"a165"), 924), (c!(b"a19"), 755),
                (c!(b"a30"), 788), (c!(b"a89"), 390), (c!(b"a158"), 788), (c!(b"a145"), 788), (c!(b"a121"), 788),
                (c!(b"a194"), 771), (c!(b"a64"), 696), (c!(b"a127"), 788), (c!(b"a174"), 917), (c!(b"a69"), 791),
                (c!(b"a128"), 788), (c!(b"a91"), 276), (c!(b"a63"), 687), (c!(b"a5"), 789), (c!(b"a119"), 790),
                (c!(b"a12"), 939), (c!(b"a162"), 924),
            ];
            for (i, &(name, width)) in (0..).zip(&ROWS) {
                self.memory.set(self.zapfDingbatsWidthsTab.at(i).name(), name);
                self.memory.set(self.zapfDingbatsWidthsTab.at(i).width(), width);
            }
        }
        {
            static ROWS: [i32; 256] = [
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 0, 1, 2,
                3, 4, 5, 6, 7, 8, 9, -1, -1, -1, -1, -1, -1, -1, 10, 11, 12, 13, 14, 15, -1, -1, -1, -1, -1, -1, -1,
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 10, 11, 12, 13, 14, 15,
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
                -1, -1, -1,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.hexCharVals.at(i), value);
            }
        }
        {
            static ROWS: [u8; 32] = [
                40, 191, 78, 94, 78, 117, 138, 65, 100, 0, 78, 86, 255, 250, 1, 8, 46, 46, 0, 182, 208, 104, 62, 128,
                47, 12, 169, 254, 100, 83, 105, 122,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.passwordPad.at(i), value);
            }
        }
        {
            static ROWS: [u8; 256] = [
                99, 124, 119, 123, 242, 107, 111, 197, 48, 1, 103, 43, 254, 215, 171, 118, 202, 130, 201, 125, 250,
                89, 71, 240, 173, 212, 162, 175, 156, 164, 114, 192, 183, 253, 147, 38, 54, 63, 247, 204, 52, 165,
                229, 241, 113, 216, 49, 21, 4, 199, 35, 195, 24, 150, 5, 154, 7, 18, 128, 226, 235, 39, 178, 117, 9,
                131, 44, 26, 27, 110, 90, 160, 82, 59, 214, 179, 41, 227, 47, 132, 83, 209, 0, 237, 32, 252, 177, 91,
                106, 203, 190, 57, 74, 76, 88, 207, 208, 239, 170, 251, 67, 77, 51, 133, 69, 249, 2, 127, 80, 60,
                159, 168, 81, 163, 64, 143, 146, 157, 56, 245, 188, 182, 218, 33, 16, 255, 243, 210, 205, 12, 19,
                236, 95, 151, 68, 23, 196, 167, 126, 61, 100, 93, 25, 115, 96, 129, 79, 220, 34, 42, 144, 136, 70,
                238, 184, 20, 222, 94, 11, 219, 224, 50, 58, 10, 73, 6, 36, 92, 194, 211, 172, 98, 145, 149, 228,
                121, 231, 200, 55, 109, 141, 213, 78, 169, 108, 86, 244, 234, 101, 122, 174, 8, 186, 120, 37, 46, 28,
                166, 180, 198, 232, 221, 116, 31, 75, 189, 139, 138, 112, 62, 181, 102, 72, 3, 246, 14, 97, 53, 87,
                185, 134, 193, 29, 158, 225, 248, 152, 17, 105, 217, 142, 148, 155, 30, 135, 233, 206, 85, 40, 223,
                140, 161, 137, 13, 191, 230, 66, 104, 65, 153, 45, 15, 176, 84, 187, 22,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.sbox.at(i), value);
            }
        }
        {
            static ROWS: [u8; 256] = [
                82, 9, 106, 213, 48, 54, 165, 56, 191, 64, 163, 158, 129, 243, 215, 251, 124, 227, 57, 130, 155, 47,
                255, 135, 52, 142, 67, 68, 196, 222, 233, 203, 84, 123, 148, 50, 166, 194, 35, 61, 238, 76, 149, 11,
                66, 250, 195, 78, 8, 46, 161, 102, 40, 217, 36, 178, 118, 91, 162, 73, 109, 139, 209, 37, 114, 248,
                246, 100, 134, 104, 152, 22, 212, 164, 92, 204, 93, 101, 182, 146, 108, 112, 72, 80, 253, 237, 185,
                218, 94, 21, 70, 87, 167, 141, 157, 132, 144, 216, 171, 0, 140, 188, 211, 10, 247, 228, 88, 5, 184,
                179, 69, 6, 208, 44, 30, 143, 202, 63, 15, 2, 193, 175, 189, 3, 1, 19, 138, 107, 58, 145, 17, 65, 79,
                103, 220, 234, 151, 242, 207, 206, 240, 180, 230, 115, 150, 172, 116, 34, 231, 173, 53, 133, 226,
                249, 55, 232, 28, 117, 223, 110, 71, 241, 26, 113, 29, 41, 197, 137, 111, 183, 98, 14, 170, 24, 190,
                27, 252, 86, 62, 75, 198, 210, 121, 32, 154, 219, 192, 254, 120, 205, 90, 244, 31, 221, 168, 51, 136,
                7, 199, 49, 177, 18, 16, 89, 39, 128, 236, 95, 96, 81, 127, 169, 25, 181, 74, 13, 45, 229, 122, 159,
                147, 201, 156, 239, 160, 224, 59, 77, 174, 42, 245, 176, 200, 235, 187, 60, 131, 83, 153, 97, 23, 43,
                4, 126, 186, 119, 214, 38, 225, 105, 20, 99, 85, 33, 12, 125,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.invSbox.at(i), value);
            }
        }
        self.memory.set(self.rcon.at(1), 16777216);
        self.memory.set(self.rcon.at(2), 33554432);
        self.memory.set(self.rcon.at(3), 67108864);
        self.memory.set(self.rcon.at(4), 134217728);
        self.memory.set(self.rcon.at(5), 268435456);
        self.memory.set(self.rcon.at(6), 536870912);
        self.memory.set(self.rcon.at(7), 1073741824);
        self.memory.set(self.rcon.at(8), 2147483648);
        self.memory.set(self.rcon.at(9), 452984832);
        self.memory.set(self.rcon.at(10), 905969664);
        {
            static ROWS: [u32; 64] = [
                1116352408, 1899447441, 3049323471, 3921009573, 961987163, 1508970993, 2453635748, 2870763221,
                3624381080, 310598401, 607225278, 1426881987, 1925078388, 2162078206, 2614888103, 3248222580,
                3835390401, 4022224774, 264347078, 604807628, 770255983, 1249150122, 1555081692, 1996064986,
                2554220882, 2821834349, 2952996808, 3210313671, 3336571891, 3584528711, 113926993, 338241895,
                666307205, 773529912, 1294757372, 1396182291, 1695183700, 1986661051, 2177026350, 2456956037,
                2730485921, 2820302411, 3259730800, 3345764771, 3516065817, 3600352804, 4094571909, 275423344,
                430227734, 506948616, 659060556, 883997877, 958139571, 1322822218, 1537002063, 1747873779,
                1955562222, 2024104815, 2227730452, 2361852424, 2428436474, 2756734187, 3204031479, 3329325298,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.sha256K.at(i), value);
            }
        }
        {
            static ROWS: [u64; 80] = [
                4794697086780616226, 8158064640168781261, 13096744586834688815, 16840607885511220156,
                4131703408338449720, 6480981068601479193, 10538285296894168987, 12329834152419229976,
                15566598209576043074, 1334009975649890238, 2608012711638119052, 6128411473006802146,
                8268148722764581231, 9286055187155687089, 11230858885718282805, 13951009754708518548,
                16472876342353939154, 17275323862435702243, 1135362057144423861, 2597628984639134821,
                3308224258029322869, 5365058923640841347, 6679025012923562964, 8573033837759648693,
                10970295158949994411, 12119686244451234320, 12683024718118986047, 13788192230050041572,
                14330467153632333762, 15395433587784984357, 489312712824947311, 1452737877330783856,
                2861767655752347644, 3322285676063803686, 5560940570517711597, 5996557281743188959,
                7280758554555802590, 8532644243296465576, 9350256976987008742, 10552545826968843579,
                11727347734174303076, 12113106623233404929, 14000437183269869457, 14369950271660146224,
                15101387698204529176, 15463397548674623760, 17586052441742319658, 1182934255886127544,
                1847814050463011016, 2177327727835720531, 2830643537854262169, 3796741975233480872,
                4115178125766777443, 5681478168544905931, 6601373596472566643, 7507060721942968483,
                8399075790359081724, 8693463985226723168, 9568029438360202098, 10144078919501101548,
                10430055236837252648, 11840083180663258601, 13761210420658862357, 14299343276471374635,
                14566680578165727644, 15097957966210449927, 16922976911328602910, 17689382322260857208,
                500013540394364858, 748580250866718886, 1242879168328830382, 1977374033974150939,
                2944078676154940804, 3659926193048069267, 4368137639120453308, 4836135668995329356,
                5532061633213252278, 6448918945643986474, 6902733635092675308, 7801388544844847127,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.sha512K.at(i), value);
            }
        }
        self.memory.set(self.errorCategoryNames.at(0), c!(b"Syntax Warning"));
        self.memory.set(self.errorCategoryNames.at(1), c!(b"Syntax Error"));
        self.memory.set(self.errorCategoryNames.at(2), c!(b"Config Error"));
        self.memory.set(self.errorCategoryNames.at(3), c!(b"Command Line Error"));
        self.memory.set(self.errorCategoryNames.at(4), c!(b"I/O Error"));
        self.memory.set(self.errorCategoryNames.at(5), c!(b"Permission Error"));
        self.memory.set(self.errorCategoryNames.at(6), c!(b"Unimplemented Feature"));
        self.memory.set(self.errorCategoryNames.at(7), c!(b"Internal Error"));
        {
            static ROWS: [Ptr<i8>; 256] = [
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"space"), c!(b"exclam"), c!(b"quotedbl"),
                c!(b"numbersign"), c!(b"dollar"), c!(b"percent"), c!(b"ampersand"), c!(b"quotesingle"),
                c!(b"parenleft"), c!(b"parenright"), c!(b"asterisk"), c!(b"plus"), c!(b"comma"), c!(b"hyphen"),
                c!(b"period"), c!(b"slash"), c!(b"zero"), c!(b"one"), c!(b"two"), c!(b"three"), c!(b"four"),
                c!(b"five"), c!(b"six"), c!(b"seven"), c!(b"eight"), c!(b"nine"), c!(b"colon"), c!(b"semicolon"),
                c!(b"less"), c!(b"equal"), c!(b"greater"), c!(b"question"), c!(b"at"), c!(b"A"), c!(b"B"), c!(b"C"),
                c!(b"D"), c!(b"E"), c!(b"F"), c!(b"G"), c!(b"H"), c!(b"I"), c!(b"J"), c!(b"K"), c!(b"L"), c!(b"M"),
                c!(b"N"), c!(b"O"), c!(b"P"), c!(b"Q"), c!(b"R"), c!(b"S"), c!(b"T"), c!(b"U"), c!(b"V"), c!(b"W"),
                c!(b"X"), c!(b"Y"), c!(b"Z"), c!(b"bracketleft"), c!(b"backslash"), c!(b"bracketright"),
                c!(b"asciicircum"), c!(b"underscore"), c!(b"grave"), c!(b"a"), c!(b"b"), c!(b"c"), c!(b"d"),
                c!(b"e"), c!(b"f"), c!(b"g"), c!(b"h"), c!(b"i"), c!(b"j"), c!(b"k"), c!(b"l"), c!(b"m"), c!(b"n"),
                c!(b"o"), c!(b"p"), c!(b"q"), c!(b"r"), c!(b"s"), c!(b"t"), c!(b"u"), c!(b"v"), c!(b"w"), c!(b"x"),
                c!(b"y"), c!(b"z"), c!(b"braceleft"), c!(b"bar"), c!(b"braceright"), c!(b"asciitilde"), Ptr::null(),
                c!(b"Adieresis"), c!(b"Aring"), c!(b"Ccedilla"), c!(b"Eacute"), c!(b"Ntilde"), c!(b"Odieresis"),
                c!(b"Udieresis"), c!(b"aacute"), c!(b"agrave"), c!(b"acircumflex"), c!(b"adieresis"), c!(b"atilde"),
                c!(b"aring"), c!(b"ccedilla"), c!(b"eacute"), c!(b"egrave"), c!(b"ecircumflex"), c!(b"edieresis"),
                c!(b"iacute"), c!(b"igrave"), c!(b"icircumflex"), c!(b"idieresis"), c!(b"ntilde"), c!(b"oacute"),
                c!(b"ograve"), c!(b"ocircumflex"), c!(b"odieresis"), c!(b"otilde"), c!(b"uacute"), c!(b"ugrave"),
                c!(b"ucircumflex"), c!(b"udieresis"), c!(b"dagger"), c!(b"degree"), c!(b"cent"), c!(b"sterling"),
                c!(b"section"), c!(b"bullet"), c!(b"paragraph"), c!(b"germandbls"), c!(b"registered"),
                c!(b"copyright"), c!(b"trademark"), c!(b"acute"), c!(b"dieresis"), c!(b"notequal"), c!(b"AE"),
                c!(b"Oslash"), c!(b"infinity"), c!(b"plusminus"), c!(b"lessequal"), c!(b"greaterequal"), c!(b"yen"),
                c!(b"mu"), c!(b"partialdiff"), c!(b"summation"), c!(b"product"), c!(b"pi"), c!(b"integral"),
                c!(b"ordfeminine"), c!(b"ordmasculine"), c!(b"Omega"), c!(b"ae"), c!(b"oslash"), c!(b"questiondown"),
                c!(b"exclamdown"), c!(b"logicalnot"), c!(b"radical"), c!(b"florin"), c!(b"approxequal"),
                c!(b"Delta"), c!(b"guillemotleft"), c!(b"guillemotright"), c!(b"ellipsis"), c!(b"space"),
                c!(b"Agrave"), c!(b"Atilde"), c!(b"Otilde"), c!(b"OE"), c!(b"oe"), c!(b"endash"), c!(b"emdash"),
                c!(b"quotedblleft"), c!(b"quotedblright"), c!(b"quoteleft"), c!(b"quoteright"), c!(b"divide"),
                c!(b"lozenge"), c!(b"ydieresis"), c!(b"Ydieresis"), c!(b"fraction"), c!(b"currency"),
                c!(b"guilsinglleft"), c!(b"guilsinglright"), c!(b"fi"), c!(b"fl"), c!(b"daggerdbl"),
                c!(b"periodcentered"), c!(b"quotesinglbase"), c!(b"quotedblbase"), c!(b"perthousand"),
                c!(b"Acircumflex"), c!(b"Ecircumflex"), c!(b"Aacute"), c!(b"Edieresis"), c!(b"Egrave"),
                c!(b"Iacute"), c!(b"Icircumflex"), c!(b"Idieresis"), c!(b"Igrave"), c!(b"Oacute"),
                c!(b"Ocircumflex"), c!(b"apple"), c!(b"Ograve"), c!(b"Uacute"), c!(b"Ucircumflex"), c!(b"Ugrave"),
                c!(b"dotlessi"), c!(b"circumflex"), c!(b"tilde"), c!(b"macron"), c!(b"breve"), c!(b"dotaccent"),
                c!(b"ring"), c!(b"cedilla"), c!(b"hungarumlaut"), c!(b"ogonek"), c!(b"caron"),
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.macRomanEncoding.at(i), value);
            }
        }
        {
            static ROWS: [Ptr<i8>; 252] = [
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"space"), c!(b"exclamsmall"),
                c!(b"Hungarumlautsmall"), c!(b"centoldstyle"), c!(b"dollaroldstyle"), c!(b"dollarsuperior"),
                c!(b"ampersandsmall"), c!(b"Acutesmall"), c!(b"parenleftsuperior"), c!(b"parenrightsuperior"),
                c!(b"twodotenleader"), c!(b"onedotenleader"), c!(b"comma"), c!(b"hyphen"), c!(b"period"),
                c!(b"fraction"), c!(b"zerooldstyle"), c!(b"oneoldstyle"), c!(b"twooldstyle"), c!(b"threeoldstyle"),
                c!(b"fouroldstyle"), c!(b"fiveoldstyle"), c!(b"sixoldstyle"), c!(b"sevenoldstyle"),
                c!(b"eightoldstyle"), c!(b"nineoldstyle"), c!(b"colon"), c!(b"semicolon"), Ptr::null(),
                c!(b"threequartersemdash"), Ptr::null(), c!(b"questionsmall"), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), c!(b"Ethsmall"), Ptr::null(), Ptr::null(), c!(b"onequarter"), c!(b"onehalf"),
                c!(b"threequarters"), c!(b"oneeighth"), c!(b"threeeighths"), c!(b"fiveeighths"), c!(b"seveneighths"),
                c!(b"onethird"), c!(b"twothirds"), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), c!(b"ff"), c!(b"fi"), c!(b"fl"), c!(b"ffi"), c!(b"ffl"), c!(b"parenleftinferior"),
                Ptr::null(), c!(b"parenrightinferior"), c!(b"Circumflexsmall"), c!(b"hypheninferior"),
                c!(b"Gravesmall"), c!(b"Asmall"), c!(b"Bsmall"), c!(b"Csmall"), c!(b"Dsmall"), c!(b"Esmall"),
                c!(b"Fsmall"), c!(b"Gsmall"), c!(b"Hsmall"), c!(b"Ismall"), c!(b"Jsmall"), c!(b"Ksmall"),
                c!(b"Lsmall"), c!(b"Msmall"), c!(b"Nsmall"), c!(b"Osmall"), c!(b"Psmall"), c!(b"Qsmall"),
                c!(b"Rsmall"), c!(b"Ssmall"), c!(b"Tsmall"), c!(b"Usmall"), c!(b"Vsmall"), c!(b"Wsmall"),
                c!(b"Xsmall"), c!(b"Ysmall"), c!(b"Zsmall"), c!(b"colonmonetary"), c!(b"onefitted"), c!(b"rupiah"),
                c!(b"Tildesmall"), Ptr::null(), Ptr::null(), c!(b"asuperior"), c!(b"centsuperior"), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), c!(b"Aacutesmall"), c!(b"Agravesmall"),
                c!(b"Acircumflexsmall"), c!(b"Adieresissmall"), c!(b"Atildesmall"), c!(b"Aringsmall"),
                c!(b"Ccedillasmall"), c!(b"Eacutesmall"), c!(b"Egravesmall"), c!(b"Ecircumflexsmall"),
                c!(b"Edieresissmall"), c!(b"Iacutesmall"), c!(b"Igravesmall"), c!(b"Icircumflexsmall"),
                c!(b"Idieresissmall"), c!(b"Ntildesmall"), c!(b"Oacutesmall"), c!(b"Ogravesmall"),
                c!(b"Ocircumflexsmall"), c!(b"Odieresissmall"), c!(b"Otildesmall"), c!(b"Uacutesmall"),
                c!(b"Ugravesmall"), c!(b"Ucircumflexsmall"), c!(b"Udieresissmall"), Ptr::null(),
                c!(b"eightsuperior"), c!(b"fourinferior"), c!(b"threeinferior"), c!(b"sixinferior"),
                c!(b"eightinferior"), c!(b"seveninferior"), c!(b"Scaronsmall"), Ptr::null(), c!(b"centinferior"),
                c!(b"twoinferior"), Ptr::null(), c!(b"Dieresissmall"), Ptr::null(), c!(b"Caronsmall"),
                c!(b"osuperior"), c!(b"fiveinferior"), Ptr::null(), c!(b"commainferior"), c!(b"periodinferior"),
                c!(b"Yacutesmall"), Ptr::null(), c!(b"dollarinferior"), Ptr::null(), Ptr::null(), c!(b"Thornsmall"),
                Ptr::null(), c!(b"nineinferior"), c!(b"zeroinferior"), c!(b"Zcaronsmall"), c!(b"AEsmall"),
                c!(b"Oslashsmall"), c!(b"questiondownsmall"), c!(b"oneinferior"), c!(b"Lslashsmall"), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"Cedillasmall"), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"OEsmall"), c!(b"figuredash"),
                c!(b"hyphensuperior"), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"exclamdownsmall"),
                Ptr::null(), c!(b"Ydieresissmall"), Ptr::null(), c!(b"onesuperior"), c!(b"twosuperior"),
                c!(b"threesuperior"), c!(b"foursuperior"), c!(b"fivesuperior"), c!(b"sixsuperior"),
                c!(b"sevensuperior"), c!(b"ninesuperior"), c!(b"zerosuperior"), Ptr::null(), c!(b"esuperior"),
                c!(b"rsuperior"), c!(b"tsuperior"), Ptr::null(), Ptr::null(), c!(b"isuperior"), c!(b"ssuperior"),
                c!(b"dsuperior"), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"lsuperior"),
                c!(b"Ogoneksmall"), c!(b"Brevesmall"), c!(b"Macronsmall"), c!(b"bsuperior"), c!(b"nsuperior"),
                c!(b"msuperior"), c!(b"commasuperior"), c!(b"periodsuperior"), c!(b"Dotaccentsmall"),
                c!(b"Ringsmall"),
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.macExpertEncoding.at(i), value);
            }
        }
        {
            static ROWS: [Ptr<i8>; 256] = [
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"space"), c!(b"exclam"), c!(b"quotedbl"),
                c!(b"numbersign"), c!(b"dollar"), c!(b"percent"), c!(b"ampersand"), c!(b"quotesingle"),
                c!(b"parenleft"), c!(b"parenright"), c!(b"asterisk"), c!(b"plus"), c!(b"comma"), c!(b"hyphen"),
                c!(b"period"), c!(b"slash"), c!(b"zero"), c!(b"one"), c!(b"two"), c!(b"three"), c!(b"four"),
                c!(b"five"), c!(b"six"), c!(b"seven"), c!(b"eight"), c!(b"nine"), c!(b"colon"), c!(b"semicolon"),
                c!(b"less"), c!(b"equal"), c!(b"greater"), c!(b"question"), c!(b"at"), c!(b"A"), c!(b"B"), c!(b"C"),
                c!(b"D"), c!(b"E"), c!(b"F"), c!(b"G"), c!(b"H"), c!(b"I"), c!(b"J"), c!(b"K"), c!(b"L"), c!(b"M"),
                c!(b"N"), c!(b"O"), c!(b"P"), c!(b"Q"), c!(b"R"), c!(b"S"), c!(b"T"), c!(b"U"), c!(b"V"), c!(b"W"),
                c!(b"X"), c!(b"Y"), c!(b"Z"), c!(b"bracketleft"), c!(b"backslash"), c!(b"bracketright"),
                c!(b"asciicircum"), c!(b"underscore"), c!(b"grave"), c!(b"a"), c!(b"b"), c!(b"c"), c!(b"d"),
                c!(b"e"), c!(b"f"), c!(b"g"), c!(b"h"), c!(b"i"), c!(b"j"), c!(b"k"), c!(b"l"), c!(b"m"), c!(b"n"),
                c!(b"o"), c!(b"p"), c!(b"q"), c!(b"r"), c!(b"s"), c!(b"t"), c!(b"u"), c!(b"v"), c!(b"w"), c!(b"x"),
                c!(b"y"), c!(b"z"), c!(b"braceleft"), c!(b"bar"), c!(b"braceright"), c!(b"asciitilde"),
                c!(b"bullet"), c!(b"Euro"), c!(b"bullet"), c!(b"quotesinglbase"), c!(b"florin"), c!(b"quotedblbase"),
                c!(b"ellipsis"), c!(b"dagger"), c!(b"daggerdbl"), c!(b"circumflex"), c!(b"perthousand"),
                c!(b"Scaron"), c!(b"guilsinglleft"), c!(b"OE"), c!(b"bullet"), c!(b"Zcaron"), c!(b"bullet"),
                c!(b"bullet"), c!(b"quoteleft"), c!(b"quoteright"), c!(b"quotedblleft"), c!(b"quotedblright"),
                c!(b"bullet"), c!(b"endash"), c!(b"emdash"), c!(b"tilde"), c!(b"trademark"), c!(b"scaron"),
                c!(b"guilsinglright"), c!(b"oe"), c!(b"bullet"), c!(b"zcaron"), c!(b"Ydieresis"), c!(b"space"),
                c!(b"exclamdown"), c!(b"cent"), c!(b"sterling"), c!(b"currency"), c!(b"yen"), c!(b"brokenbar"),
                c!(b"section"), c!(b"dieresis"), c!(b"copyright"), c!(b"ordfeminine"), c!(b"guillemotleft"),
                c!(b"logicalnot"), c!(b"hyphen"), c!(b"registered"), c!(b"macron"), c!(b"degree"), c!(b"plusminus"),
                c!(b"twosuperior"), c!(b"threesuperior"), c!(b"acute"), c!(b"mu"), c!(b"paragraph"),
                c!(b"periodcentered"), c!(b"cedilla"), c!(b"onesuperior"), c!(b"ordmasculine"),
                c!(b"guillemotright"), c!(b"onequarter"), c!(b"onehalf"), c!(b"threequarters"), c!(b"questiondown"),
                c!(b"Agrave"), c!(b"Aacute"), c!(b"Acircumflex"), c!(b"Atilde"), c!(b"Adieresis"), c!(b"Aring"),
                c!(b"AE"), c!(b"Ccedilla"), c!(b"Egrave"), c!(b"Eacute"), c!(b"Ecircumflex"), c!(b"Edieresis"),
                c!(b"Igrave"), c!(b"Iacute"), c!(b"Icircumflex"), c!(b"Idieresis"), c!(b"Eth"), c!(b"Ntilde"),
                c!(b"Ograve"), c!(b"Oacute"), c!(b"Ocircumflex"), c!(b"Otilde"), c!(b"Odieresis"), c!(b"multiply"),
                c!(b"Oslash"), c!(b"Ugrave"), c!(b"Uacute"), c!(b"Ucircumflex"), c!(b"Udieresis"), c!(b"Yacute"),
                c!(b"Thorn"), c!(b"germandbls"), c!(b"agrave"), c!(b"aacute"), c!(b"acircumflex"), c!(b"atilde"),
                c!(b"adieresis"), c!(b"aring"), c!(b"ae"), c!(b"ccedilla"), c!(b"egrave"), c!(b"eacute"),
                c!(b"ecircumflex"), c!(b"edieresis"), c!(b"igrave"), c!(b"iacute"), c!(b"icircumflex"),
                c!(b"idieresis"), c!(b"eth"), c!(b"ntilde"), c!(b"ograve"), c!(b"oacute"), c!(b"ocircumflex"),
                c!(b"otilde"), c!(b"odieresis"), c!(b"divide"), c!(b"oslash"), c!(b"ugrave"), c!(b"uacute"),
                c!(b"ucircumflex"), c!(b"udieresis"), c!(b"yacute"), c!(b"thorn"), c!(b"ydieresis"),
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.winAnsiEncoding.at(i), value);
            }
        }
        {
            static ROWS: [Ptr<i8>; 252] = [
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"space"), c!(b"exclam"), c!(b"quotedbl"),
                c!(b"numbersign"), c!(b"dollar"), c!(b"percent"), c!(b"ampersand"), c!(b"quoteright"),
                c!(b"parenleft"), c!(b"parenright"), c!(b"asterisk"), c!(b"plus"), c!(b"comma"), c!(b"hyphen"),
                c!(b"period"), c!(b"slash"), c!(b"zero"), c!(b"one"), c!(b"two"), c!(b"three"), c!(b"four"),
                c!(b"five"), c!(b"six"), c!(b"seven"), c!(b"eight"), c!(b"nine"), c!(b"colon"), c!(b"semicolon"),
                c!(b"less"), c!(b"equal"), c!(b"greater"), c!(b"question"), c!(b"at"), c!(b"A"), c!(b"B"), c!(b"C"),
                c!(b"D"), c!(b"E"), c!(b"F"), c!(b"G"), c!(b"H"), c!(b"I"), c!(b"J"), c!(b"K"), c!(b"L"), c!(b"M"),
                c!(b"N"), c!(b"O"), c!(b"P"), c!(b"Q"), c!(b"R"), c!(b"S"), c!(b"T"), c!(b"U"), c!(b"V"), c!(b"W"),
                c!(b"X"), c!(b"Y"), c!(b"Z"), c!(b"bracketleft"), c!(b"backslash"), c!(b"bracketright"),
                c!(b"asciicircum"), c!(b"underscore"), c!(b"quoteleft"), c!(b"a"), c!(b"b"), c!(b"c"), c!(b"d"),
                c!(b"e"), c!(b"f"), c!(b"g"), c!(b"h"), c!(b"i"), c!(b"j"), c!(b"k"), c!(b"l"), c!(b"m"), c!(b"n"),
                c!(b"o"), c!(b"p"), c!(b"q"), c!(b"r"), c!(b"s"), c!(b"t"), c!(b"u"), c!(b"v"), c!(b"w"), c!(b"x"),
                c!(b"y"), c!(b"z"), c!(b"braceleft"), c!(b"bar"), c!(b"braceright"), c!(b"asciitilde"), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"exclamdown"), c!(b"cent"),
                c!(b"sterling"), c!(b"fraction"), c!(b"yen"), c!(b"florin"), c!(b"section"), c!(b"currency"),
                c!(b"quotesingle"), c!(b"quotedblleft"), c!(b"guillemotleft"), c!(b"guilsinglleft"),
                c!(b"guilsinglright"), c!(b"fi"), c!(b"fl"), Ptr::null(), c!(b"endash"), c!(b"dagger"),
                c!(b"daggerdbl"), c!(b"periodcentered"), Ptr::null(), c!(b"paragraph"), c!(b"bullet"),
                c!(b"quotesinglbase"), c!(b"quotedblbase"), c!(b"quotedblright"), c!(b"guillemotright"),
                c!(b"ellipsis"), c!(b"perthousand"), Ptr::null(), c!(b"questiondown"), Ptr::null(), c!(b"grave"),
                c!(b"acute"), c!(b"circumflex"), c!(b"tilde"), c!(b"macron"), c!(b"breve"), c!(b"dotaccent"),
                c!(b"dieresis"), Ptr::null(), c!(b"ring"), c!(b"cedilla"), Ptr::null(), c!(b"hungarumlaut"),
                c!(b"ogonek"), c!(b"caron"), c!(b"emdash"), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"AE"), Ptr::null(),
                c!(b"ordfeminine"), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"Lslash"), c!(b"Oslash"),
                c!(b"OE"), c!(b"ordmasculine"), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                c!(b"ae"), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"dotlessi"), Ptr::null(), Ptr::null(),
                c!(b"lslash"), c!(b"oslash"), c!(b"oe"), c!(b"germandbls"),
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.standardEncoding.at(i), value);
            }
        }
        {
            static ROWS: [Ptr<i8>; 255] = [
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"space"), c!(b"exclam"), c!(b"universal"),
                c!(b"numbersign"), c!(b"existential"), c!(b"percent"), c!(b"ampersand"), c!(b"suchthat"),
                c!(b"parenleft"), c!(b"parenright"), c!(b"asteriskmath"), c!(b"plus"), c!(b"comma"), c!(b"minus"),
                c!(b"period"), c!(b"slash"), c!(b"zero"), c!(b"one"), c!(b"two"), c!(b"three"), c!(b"four"),
                c!(b"five"), c!(b"six"), c!(b"seven"), c!(b"eight"), c!(b"nine"), c!(b"colon"), c!(b"semicolon"),
                c!(b"less"), c!(b"equal"), c!(b"greater"), c!(b"question"), c!(b"congruent"), c!(b"Alpha"),
                c!(b"Beta"), c!(b"Chi"), c!(b"Delta"), c!(b"Epsilon"), c!(b"Phi"), c!(b"Gamma"), c!(b"Eta"),
                c!(b"Iota"), c!(b"theta1"), c!(b"Kappa"), c!(b"Lambda"), c!(b"Mu"), c!(b"Nu"), c!(b"Omicron"),
                c!(b"Pi"), c!(b"Theta"), c!(b"Rho"), c!(b"Sigma"), c!(b"Tau"), c!(b"Upsilon"), c!(b"sigma1"),
                c!(b"Omega"), c!(b"Xi"), c!(b"Psi"), c!(b"Zeta"), c!(b"bracketleft"), c!(b"therefore"),
                c!(b"bracketright"), c!(b"perpendicular"), c!(b"underscore"), c!(b"radicalex"), c!(b"alpha"),
                c!(b"beta"), c!(b"chi"), c!(b"delta"), c!(b"epsilon"), c!(b"phi"), c!(b"gamma"), c!(b"eta"),
                c!(b"iota"), c!(b"phi1"), c!(b"kappa"), c!(b"lambda"), c!(b"mu"), c!(b"nu"), c!(b"omicron"),
                c!(b"pi"), c!(b"theta"), c!(b"rho"), c!(b"sigma"), c!(b"tau"), c!(b"upsilon"), c!(b"omega1"),
                c!(b"omega"), c!(b"xi"), c!(b"psi"), c!(b"zeta"), c!(b"braceleft"), c!(b"bar"), c!(b"braceright"),
                c!(b"similar"), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                c!(b"Upsilon1"), c!(b"minute"), c!(b"lessequal"), c!(b"fraction"), c!(b"infinity"), c!(b"florin"),
                c!(b"club"), c!(b"diamond"), c!(b"heart"), c!(b"spade"), c!(b"arrowboth"), c!(b"arrowleft"),
                c!(b"arrowup"), c!(b"arrowright"), c!(b"arrowdown"), c!(b"degree"), c!(b"plusminus"), c!(b"second"),
                c!(b"greaterequal"), c!(b"multiply"), c!(b"proportional"), c!(b"partialdiff"), c!(b"bullet"),
                c!(b"divide"), c!(b"notequal"), c!(b"equivalence"), c!(b"approxequal"), c!(b"ellipsis"),
                c!(b"arrowvertex"), c!(b"arrowhorizex"), c!(b"carriagereturn"), c!(b"aleph"), c!(b"Ifraktur"),
                c!(b"Rfraktur"), c!(b"weierstrass"), c!(b"circlemultiply"), c!(b"circleplus"), c!(b"emptyset"),
                c!(b"intersection"), c!(b"union"), c!(b"propersuperset"), c!(b"reflexsuperset"), c!(b"notsubset"),
                c!(b"propersubset"), c!(b"reflexsubset"), c!(b"element"), c!(b"notelement"), c!(b"angle"),
                c!(b"gradient"), c!(b"registerserif"), c!(b"copyrightserif"), c!(b"trademarkserif"), c!(b"product"),
                c!(b"radical"), c!(b"dotmath"), c!(b"logicalnot"), c!(b"logicaland"), c!(b"logicalor"),
                c!(b"arrowdblboth"), c!(b"arrowdblleft"), c!(b"arrowdblup"), c!(b"arrowdblright"),
                c!(b"arrowdbldown"), c!(b"lozenge"), c!(b"angleleft"), c!(b"registersans"), c!(b"copyrightsans"),
                c!(b"trademarksans"), c!(b"summation"), c!(b"parenlefttp"), c!(b"parenleftex"), c!(b"parenleftbt"),
                c!(b"bracketlefttp"), c!(b"bracketleftex"), c!(b"bracketleftbt"), c!(b"bracelefttp"),
                c!(b"braceleftmid"), c!(b"braceleftbt"), c!(b"braceex"), Ptr::null(), c!(b"angleright"),
                c!(b"integral"), c!(b"integraltp"), c!(b"integralex"), c!(b"integralbt"), c!(b"parenrighttp"),
                c!(b"parenrightex"), c!(b"parenrightbt"), c!(b"bracketrighttp"), c!(b"bracketrightex"),
                c!(b"bracketrightbt"), c!(b"bracerighttp"), c!(b"bracerightmid"), c!(b"bracerightbt"),
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.symbolEncoding.at(i), value);
            }
        }
        {
            static ROWS: [Ptr<i8>; 255] = [
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), c!(b"space"), c!(b"a1"), c!(b"a2"), c!(b"a202"),
                c!(b"a3"), c!(b"a4"), c!(b"a5"), c!(b"a119"), c!(b"a118"), c!(b"a117"), c!(b"a11"), c!(b"a12"),
                c!(b"a13"), c!(b"a14"), c!(b"a15"), c!(b"a16"), c!(b"a105"), c!(b"a17"), c!(b"a18"), c!(b"a19"),
                c!(b"a20"), c!(b"a21"), c!(b"a22"), c!(b"a23"), c!(b"a24"), c!(b"a25"), c!(b"a26"), c!(b"a27"),
                c!(b"a28"), c!(b"a6"), c!(b"a7"), c!(b"a8"), c!(b"a9"), c!(b"a10"), c!(b"a29"), c!(b"a30"),
                c!(b"a31"), c!(b"a32"), c!(b"a33"), c!(b"a34"), c!(b"a35"), c!(b"a36"), c!(b"a37"), c!(b"a38"),
                c!(b"a39"), c!(b"a40"), c!(b"a41"), c!(b"a42"), c!(b"a43"), c!(b"a44"), c!(b"a45"), c!(b"a46"),
                c!(b"a47"), c!(b"a48"), c!(b"a49"), c!(b"a50"), c!(b"a51"), c!(b"a52"), c!(b"a53"), c!(b"a54"),
                c!(b"a55"), c!(b"a56"), c!(b"a57"), c!(b"a58"), c!(b"a59"), c!(b"a60"), c!(b"a61"), c!(b"a62"),
                c!(b"a63"), c!(b"a64"), c!(b"a65"), c!(b"a66"), c!(b"a67"), c!(b"a68"), c!(b"a69"), c!(b"a70"),
                c!(b"a71"), c!(b"a72"), c!(b"a73"), c!(b"a74"), c!(b"a203"), c!(b"a75"), c!(b"a204"), c!(b"a76"),
                c!(b"a77"), c!(b"a78"), c!(b"a79"), c!(b"a81"), c!(b"a82"), c!(b"a83"), c!(b"a84"), c!(b"a97"),
                c!(b"a98"), c!(b"a99"), c!(b"a100"), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(),
                Ptr::null(), c!(b"a101"), c!(b"a102"), c!(b"a103"), c!(b"a104"), c!(b"a106"), c!(b"a107"),
                c!(b"a108"), c!(b"a112"), c!(b"a111"), c!(b"a110"), c!(b"a109"), c!(b"a120"), c!(b"a121"),
                c!(b"a122"), c!(b"a123"), c!(b"a124"), c!(b"a125"), c!(b"a126"), c!(b"a127"), c!(b"a128"),
                c!(b"a129"), c!(b"a130"), c!(b"a131"), c!(b"a132"), c!(b"a133"), c!(b"a134"), c!(b"a135"),
                c!(b"a136"), c!(b"a137"), c!(b"a138"), c!(b"a139"), c!(b"a140"), c!(b"a141"), c!(b"a142"),
                c!(b"a143"), c!(b"a144"), c!(b"a145"), c!(b"a146"), c!(b"a147"), c!(b"a148"), c!(b"a149"),
                c!(b"a150"), c!(b"a151"), c!(b"a152"), c!(b"a153"), c!(b"a154"), c!(b"a155"), c!(b"a156"),
                c!(b"a157"), c!(b"a158"), c!(b"a159"), c!(b"a160"), c!(b"a161"), c!(b"a163"), c!(b"a164"),
                c!(b"a196"), c!(b"a165"), c!(b"a192"), c!(b"a166"), c!(b"a167"), c!(b"a168"), c!(b"a169"),
                c!(b"a170"), c!(b"a171"), c!(b"a172"), c!(b"a173"), c!(b"a162"), c!(b"a174"), c!(b"a175"),
                c!(b"a176"), c!(b"a177"), c!(b"a178"), c!(b"a179"), c!(b"a193"), c!(b"a180"), c!(b"a199"),
                c!(b"a181"), c!(b"a200"), c!(b"a182"), Ptr::null(), c!(b"a201"), c!(b"a183"), c!(b"a184"),
                c!(b"a197"), c!(b"a185"), c!(b"a194"), c!(b"a198"), c!(b"a186"), c!(b"a195"), c!(b"a187"),
                c!(b"a188"), c!(b"a189"), c!(b"a190"), c!(b"a191"),
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.zapfDingbatsEncoding.at(i), value);
            }
        }
        {
            static ROWS: [(Ptr<i8>, Ptr<i8>); 65] = [
                (c!(b"Arial"), c!(b"Helvetica")), (c!(b"Arial,Bold"), c!(b"Helvetica-Bold")),
                (c!(b"Arial,BoldItalic"), c!(b"Helvetica-BoldOblique")),
                (c!(b"Arial,Italic"), c!(b"Helvetica-Oblique")), (c!(b"Arial-Bold"), c!(b"Helvetica-Bold")),
                (c!(b"Arial-BoldItalic"), c!(b"Helvetica-BoldOblique")),
                (c!(b"Arial-BoldItalicMT"), c!(b"Helvetica-BoldOblique")),
                (c!(b"Arial-BoldMT"), c!(b"Helvetica-Bold")), (c!(b"Arial-Italic"), c!(b"Helvetica-Oblique")),
                (c!(b"Arial-ItalicMT"), c!(b"Helvetica-Oblique")), (c!(b"ArialMT"), c!(b"Helvetica")),
                (c!(b"Courier"), c!(b"Courier")), (c!(b"Courier,Bold"), c!(b"Courier-Bold")),
                (c!(b"Courier,BoldItalic"), c!(b"Courier-BoldOblique")),
                (c!(b"Courier,Italic"), c!(b"Courier-Oblique")), (c!(b"Courier-Bold"), c!(b"Courier-Bold")),
                (c!(b"Courier-BoldOblique"), c!(b"Courier-BoldOblique")),
                (c!(b"Courier-Oblique"), c!(b"Courier-Oblique")), (c!(b"CourierNew"), c!(b"Courier")),
                (c!(b"CourierNew,Bold"), c!(b"Courier-Bold")),
                (c!(b"CourierNew,BoldItalic"), c!(b"Courier-BoldOblique")),
                (c!(b"CourierNew,Italic"), c!(b"Courier-Oblique")), (c!(b"CourierNew-Bold"), c!(b"Courier-Bold")),
                (c!(b"CourierNew-BoldItalic"), c!(b"Courier-BoldOblique")),
                (c!(b"CourierNew-Italic"), c!(b"Courier-Oblique")),
                (c!(b"CourierNewPS-BoldItalicMT"), c!(b"Courier-BoldOblique")),
                (c!(b"CourierNewPS-BoldMT"), c!(b"Courier-Bold")),
                (c!(b"CourierNewPS-ItalicMT"), c!(b"Courier-Oblique")), (c!(b"CourierNewPSMT"), c!(b"Courier")),
                (c!(b"Helvetica"), c!(b"Helvetica")), (c!(b"Helvetica,Bold"), c!(b"Helvetica-Bold")),
                (c!(b"Helvetica,BoldItalic"), c!(b"Helvetica-BoldOblique")),
                (c!(b"Helvetica,Italic"), c!(b"Helvetica-Oblique")), (c!(b"Helvetica-Bold"), c!(b"Helvetica-Bold")),
                (c!(b"Helvetica-BoldItalic"), c!(b"Helvetica-BoldOblique")),
                (c!(b"Helvetica-BoldOblique"), c!(b"Helvetica-BoldOblique")),
                (c!(b"Helvetica-Italic"), c!(b"Helvetica-Oblique")),
                (c!(b"Helvetica-Oblique"), c!(b"Helvetica-Oblique")), (c!(b"Symbol"), c!(b"Symbol")),
                (c!(b"Symbol,Bold"), c!(b"Symbol")), (c!(b"Symbol,BoldItalic"), c!(b"Symbol")),
                (c!(b"Symbol,Italic"), c!(b"Symbol")), (c!(b"Times-Bold"), c!(b"Times-Bold")),
                (c!(b"Times-BoldItalic"), c!(b"Times-BoldItalic")), (c!(b"Times-Italic"), c!(b"Times-Italic")),
                (c!(b"Times-Roman"), c!(b"Times-Roman")), (c!(b"TimesNewRoman"), c!(b"Times-Roman")),
                (c!(b"TimesNewRoman,Bold"), c!(b"Times-Bold")),
                (c!(b"TimesNewRoman,BoldItalic"), c!(b"Times-BoldItalic")),
                (c!(b"TimesNewRoman,Italic"), c!(b"Times-Italic")), (c!(b"TimesNewRoman-Bold"), c!(b"Times-Bold")),
                (c!(b"TimesNewRoman-BoldItalic"), c!(b"Times-BoldItalic")),
                (c!(b"TimesNewRoman-Italic"), c!(b"Times-Italic")), (c!(b"TimesNewRomanPS"), c!(b"Times-Roman")),
                (c!(b"TimesNewRomanPS-Bold"), c!(b"Times-Bold")),
                (c!(b"TimesNewRomanPS-BoldItalic"), c!(b"Times-BoldItalic")),
                (c!(b"TimesNewRomanPS-BoldItalicMT"), c!(b"Times-BoldItalic")),
                (c!(b"TimesNewRomanPS-BoldMT"), c!(b"Times-Bold")),
                (c!(b"TimesNewRomanPS-Italic"), c!(b"Times-Italic")),
                (c!(b"TimesNewRomanPS-ItalicMT"), c!(b"Times-Italic")),
                (c!(b"TimesNewRomanPSMT"), c!(b"Times-Roman")), (c!(b"TimesNewRomanPSMT,Bold"), c!(b"Times-Bold")),
                (c!(b"TimesNewRomanPSMT,BoldItalic"), c!(b"Times-BoldItalic")),
                (c!(b"TimesNewRomanPSMT,Italic"), c!(b"Times-Italic")), (c!(b"ZapfDingbats"), c!(b"ZapfDingbats")),
            ];
            for (i, &(altName, base14Name)) in (0..).zip(&ROWS) {
                self.memory.set(self.base14FontMap.at(i).altName(), altName);
                self.memory.set(self.base14FontMap.at(i).base14Name(), base14Name);
            }
        }
        self.GlobalParams_defaultTextEncoding = c!(b"Latin1");
        {
            static ROWS: [(u32, Ptr<i8>); 4243] = [
                (33, c!(b"!")), (35, c!(b"#")), (36, c!(b"$")), (37, c!(b"%")), (38, c!(b"&")), (39, c!(b"'")),
                (40, c!(b"(")), (41, c!(b")")), (42, c!(b"*")), (43, c!(b"+")), (44, c!(b",")), (45, c!(b"-")),
                (46, c!(b".")), (47, c!(b"/")), (48, c!(b"0")), (49, c!(b"1")), (50, c!(b"2")), (51, c!(b"3")),
                (52, c!(b"4")), (53, c!(b"5")), (54, c!(b"6")), (55, c!(b"7")), (56, c!(b"8")), (57, c!(b"9")),
                (58, c!(b":")), (59, c!(b";")), (60, c!(b"<")), (61, c!(b"=")), (62, c!(b">")), (63, c!(b"?")),
                (64, c!(b"@")), (65, c!(b"A")), (198, c!(b"AE")), (508, c!(b"AEacute")), (482, c!(b"AEmacron")),
                (63462, c!(b"AEsmall")), (193, c!(b"Aacute")), (63457, c!(b"Aacutesmall")), (258, c!(b"Abreve")),
                (7854, c!(b"Abreveacute")), (1232, c!(b"Abrevecyrillic")), (7862, c!(b"Abrevedotbelow")),
                (7856, c!(b"Abrevegrave")), (7858, c!(b"Abrevehookabove")), (7860, c!(b"Abrevetilde")),
                (461, c!(b"Acaron")), (9398, c!(b"Acircle")), (194, c!(b"Acircumflex")),
                (7844, c!(b"Acircumflexacute")), (7852, c!(b"Acircumflexdotbelow")), (7846, c!(b"Acircumflexgrave")),
                (7848, c!(b"Acircumflexhookabove")), (63458, c!(b"Acircumflexsmall")),
                (7850, c!(b"Acircumflextilde")), (63177, c!(b"Acute")), (63412, c!(b"Acutesmall")),
                (1040, c!(b"Acyrillic")), (512, c!(b"Adblgrave")), (196, c!(b"Adieresis")),
                (1234, c!(b"Adieresiscyrillic")), (478, c!(b"Adieresismacron")), (63460, c!(b"Adieresissmall")),
                (7840, c!(b"Adotbelow")), (480, c!(b"Adotmacron")), (192, c!(b"Agrave")),
                (63456, c!(b"Agravesmall")), (7842, c!(b"Ahookabove")), (1236, c!(b"Aiecyrillic")),
                (514, c!(b"Ainvertedbreve")), (913, c!(b"Alpha")), (902, c!(b"Alphatonos")), (256, c!(b"Amacron")),
                (65313, c!(b"Amonospace")), (260, c!(b"Aogonek")), (197, c!(b"Aring")), (506, c!(b"Aringacute")),
                (7680, c!(b"Aringbelow")), (63461, c!(b"Aringsmall")), (63329, c!(b"Asmall")), (195, c!(b"Atilde")),
                (63459, c!(b"Atildesmall")), (1329, c!(b"Aybarmenian")), (66, c!(b"B")), (9399, c!(b"Bcircle")),
                (7682, c!(b"Bdotaccent")), (7684, c!(b"Bdotbelow")), (1041, c!(b"Becyrillic")),
                (1330, c!(b"Benarmenian")), (914, c!(b"Beta")), (385, c!(b"Bhook")), (7686, c!(b"Blinebelow")),
                (65314, c!(b"Bmonospace")), (63220, c!(b"Brevesmall")), (63330, c!(b"Bsmall")),
                (386, c!(b"Btopbar")), (67, c!(b"C")), (1342, c!(b"Caarmenian")), (262, c!(b"Cacute")),
                (63178, c!(b"Caron")), (63221, c!(b"Caronsmall")), (268, c!(b"Ccaron")), (199, c!(b"Ccedilla")),
                (7688, c!(b"Ccedillaacute")), (63463, c!(b"Ccedillasmall")), (9400, c!(b"Ccircle")),
                (264, c!(b"Ccircumflex")), (266, c!(b"Cdot")), (266, c!(b"Cdotaccent")),
                (63416, c!(b"Cedillasmall")), (1353, c!(b"Chaarmenian")), (1212, c!(b"Cheabkhasiancyrillic")),
                (1063, c!(b"Checyrillic")), (1214, c!(b"Chedescenderabkhasiancyrillic")),
                (1206, c!(b"Chedescendercyrillic")), (1268, c!(b"Chedieresiscyrillic")), (1347, c!(b"Cheharmenian")),
                (1227, c!(b"Chekhakassiancyrillic")), (1208, c!(b"Cheverticalstrokecyrillic")), (935, c!(b"Chi")),
                (391, c!(b"Chook")), (63222, c!(b"Circumflexsmall")), (65315, c!(b"Cmonospace")),
                (1361, c!(b"Coarmenian")), (63331, c!(b"Csmall")), (68, c!(b"D")), (497, c!(b"DZ")),
                (452, c!(b"DZcaron")), (1332, c!(b"Daarmenian")), (393, c!(b"Dafrican")), (270, c!(b"Dcaron")),
                (7696, c!(b"Dcedilla")), (9401, c!(b"Dcircle")), (7698, c!(b"Dcircumflexbelow")),
                (272, c!(b"Dcroat")), (7690, c!(b"Ddotaccent")), (7692, c!(b"Ddotbelow")), (1044, c!(b"Decyrillic")),
                (1006, c!(b"Deicoptic")), (8710, c!(b"Delta")), (916, c!(b"Deltagreek")), (394, c!(b"Dhook")),
                (63179, c!(b"Dieresis")), (63180, c!(b"DieresisAcute")), (63181, c!(b"DieresisGrave")),
                (63400, c!(b"Dieresissmall")), (988, c!(b"Digammagreek")), (1026, c!(b"Djecyrillic")),
                (7694, c!(b"Dlinebelow")), (65316, c!(b"Dmonospace")), (63223, c!(b"Dotaccentsmall")),
                (272, c!(b"Dslash")), (63332, c!(b"Dsmall")), (395, c!(b"Dtopbar")), (498, c!(b"Dz")),
                (453, c!(b"Dzcaron")), (1248, c!(b"Dzeabkhasiancyrillic")), (1029, c!(b"Dzecyrillic")),
                (1039, c!(b"Dzhecyrillic")), (69, c!(b"E")), (201, c!(b"Eacute")), (63465, c!(b"Eacutesmall")),
                (276, c!(b"Ebreve")), (282, c!(b"Ecaron")), (7708, c!(b"Ecedillabreve")), (1333, c!(b"Echarmenian")),
                (9402, c!(b"Ecircle")), (202, c!(b"Ecircumflex")), (7870, c!(b"Ecircumflexacute")),
                (7704, c!(b"Ecircumflexbelow")), (7878, c!(b"Ecircumflexdotbelow")), (7872, c!(b"Ecircumflexgrave")),
                (7874, c!(b"Ecircumflexhookabove")), (63466, c!(b"Ecircumflexsmall")),
                (7876, c!(b"Ecircumflextilde")), (1028, c!(b"Ecyrillic")), (516, c!(b"Edblgrave")),
                (203, c!(b"Edieresis")), (63467, c!(b"Edieresissmall")), (278, c!(b"Edot")),
                (278, c!(b"Edotaccent")), (7864, c!(b"Edotbelow")), (1060, c!(b"Efcyrillic")), (200, c!(b"Egrave")),
                (63464, c!(b"Egravesmall")), (1335, c!(b"Eharmenian")), (7866, c!(b"Ehookabove")),
                (8551, c!(b"Eightroman")), (518, c!(b"Einvertedbreve")), (1124, c!(b"Eiotifiedcyrillic")),
                (1051, c!(b"Elcyrillic")), (8554, c!(b"Elevenroman")), (274, c!(b"Emacron")),
                (7702, c!(b"Emacronacute")), (7700, c!(b"Emacrongrave")), (1052, c!(b"Emcyrillic")),
                (65317, c!(b"Emonospace")), (1053, c!(b"Encyrillic")), (1186, c!(b"Endescendercyrillic")),
                (330, c!(b"Eng")), (1188, c!(b"Enghecyrillic")), (1223, c!(b"Enhookcyrillic")),
                (280, c!(b"Eogonek")), (400, c!(b"Eopen")), (917, c!(b"Epsilon")), (904, c!(b"Epsilontonos")),
                (1056, c!(b"Ercyrillic")), (398, c!(b"Ereversed")), (1069, c!(b"Ereversedcyrillic")),
                (1057, c!(b"Escyrillic")), (1194, c!(b"Esdescendercyrillic")), (425, c!(b"Esh")),
                (63333, c!(b"Esmall")), (919, c!(b"Eta")), (1336, c!(b"Etarmenian")), (905, c!(b"Etatonos")),
                (208, c!(b"Eth")), (63472, c!(b"Ethsmall")), (7868, c!(b"Etilde")), (7706, c!(b"Etildebelow")),
                (8364, c!(b"Euro")), (439, c!(b"Ezh")), (494, c!(b"Ezhcaron")), (440, c!(b"Ezhreversed")),
                (70, c!(b"F")), (9403, c!(b"Fcircle")), (7710, c!(b"Fdotaccent")), (1366, c!(b"Feharmenian")),
                (996, c!(b"Feicoptic")), (401, c!(b"Fhook")), (1138, c!(b"Fitacyrillic")), (8548, c!(b"Fiveroman")),
                (65318, c!(b"Fmonospace")), (8547, c!(b"Fourroman")), (63334, c!(b"Fsmall")), (71, c!(b"G")),
                (13191, c!(b"GBsquare")), (500, c!(b"Gacute")), (915, c!(b"Gamma")), (404, c!(b"Gammaafrican")),
                (1002, c!(b"Gangiacoptic")), (286, c!(b"Gbreve")), (486, c!(b"Gcaron")), (290, c!(b"Gcedilla")),
                (9404, c!(b"Gcircle")), (284, c!(b"Gcircumflex")), (290, c!(b"Gcommaaccent")), (288, c!(b"Gdot")),
                (288, c!(b"Gdotaccent")), (1043, c!(b"Gecyrillic")), (1346, c!(b"Ghadarmenian")),
                (1172, c!(b"Ghemiddlehookcyrillic")), (1170, c!(b"Ghestrokecyrillic")),
                (1168, c!(b"Gheupturncyrillic")), (403, c!(b"Ghook")), (1331, c!(b"Gimarmenian")),
                (1027, c!(b"Gjecyrillic")), (7712, c!(b"Gmacron")), (65319, c!(b"Gmonospace")),
                (63182, c!(b"Grave")), (63328, c!(b"Gravesmall")), (63335, c!(b"Gsmall")), (667, c!(b"Gsmallhook")),
                (484, c!(b"Gstroke")), (72, c!(b"H")), (9679, c!(b"H18533")), (9642, c!(b"H18543")),
                (9643, c!(b"H18551")), (9633, c!(b"H22073")), (13259, c!(b"HPsquare")),
                (1192, c!(b"Haabkhasiancyrillic")), (1202, c!(b"Hadescendercyrillic")),
                (1066, c!(b"Hardsigncyrillic")), (294, c!(b"Hbar")), (7722, c!(b"Hbrevebelow")),
                (7720, c!(b"Hcedilla")), (9405, c!(b"Hcircle")), (292, c!(b"Hcircumflex")), (7718, c!(b"Hdieresis")),
                (7714, c!(b"Hdotaccent")), (7716, c!(b"Hdotbelow")), (65320, c!(b"Hmonospace")),
                (1344, c!(b"Hoarmenian")), (1000, c!(b"Horicoptic")), (63336, c!(b"Hsmall")),
                (63183, c!(b"Hungarumlaut")), (63224, c!(b"Hungarumlautsmall")), (13200, c!(b"Hzsquare")),
                (73, c!(b"I")), (1071, c!(b"IAcyrillic")), (306, c!(b"IJ")), (1070, c!(b"IUcyrillic")),
                (205, c!(b"Iacute")), (63469, c!(b"Iacutesmall")), (300, c!(b"Ibreve")), (463, c!(b"Icaron")),
                (9406, c!(b"Icircle")), (206, c!(b"Icircumflex")), (63470, c!(b"Icircumflexsmall")),
                (1030, c!(b"Icyrillic")), (520, c!(b"Idblgrave")), (207, c!(b"Idieresis")),
                (7726, c!(b"Idieresisacute")), (1252, c!(b"Idieresiscyrillic")), (63471, c!(b"Idieresissmall")),
                (304, c!(b"Idot")), (304, c!(b"Idotaccent")), (7882, c!(b"Idotbelow")),
                (1238, c!(b"Iebrevecyrillic")), (1045, c!(b"Iecyrillic")), (8465, c!(b"Ifraktur")),
                (204, c!(b"Igrave")), (63468, c!(b"Igravesmall")), (7880, c!(b"Ihookabove")),
                (1048, c!(b"Iicyrillic")), (522, c!(b"Iinvertedbreve")), (1049, c!(b"Iishortcyrillic")),
                (298, c!(b"Imacron")), (1250, c!(b"Imacroncyrillic")), (65321, c!(b"Imonospace")),
                (1339, c!(b"Iniarmenian")), (1025, c!(b"Iocyrillic")), (302, c!(b"Iogonek")), (921, c!(b"Iota")),
                (406, c!(b"Iotaafrican")), (938, c!(b"Iotadieresis")), (906, c!(b"Iotatonos")),
                (63337, c!(b"Ismall")), (407, c!(b"Istroke")), (296, c!(b"Itilde")), (7724, c!(b"Itildebelow")),
                (1140, c!(b"Izhitsacyrillic")), (1142, c!(b"Izhitsadblgravecyrillic")), (74, c!(b"J")),
                (1345, c!(b"Jaarmenian")), (9407, c!(b"Jcircle")), (308, c!(b"Jcircumflex")),
                (1032, c!(b"Jecyrillic")), (1355, c!(b"Jheharmenian")), (65322, c!(b"Jmonospace")),
                (63338, c!(b"Jsmall")), (75, c!(b"K")), (13189, c!(b"KBsquare")), (13261, c!(b"KKsquare")),
                (1184, c!(b"Kabashkircyrillic")), (7728, c!(b"Kacute")), (1050, c!(b"Kacyrillic")),
                (1178, c!(b"Kadescendercyrillic")), (1219, c!(b"Kahookcyrillic")), (922, c!(b"Kappa")),
                (1182, c!(b"Kastrokecyrillic")), (1180, c!(b"Kaverticalstrokecyrillic")), (488, c!(b"Kcaron")),
                (310, c!(b"Kcedilla")), (9408, c!(b"Kcircle")), (310, c!(b"Kcommaaccent")), (7730, c!(b"Kdotbelow")),
                (1364, c!(b"Keharmenian")), (1343, c!(b"Kenarmenian")), (1061, c!(b"Khacyrillic")),
                (998, c!(b"Kheicoptic")), (408, c!(b"Khook")), (1036, c!(b"Kjecyrillic")), (7732, c!(b"Klinebelow")),
                (65323, c!(b"Kmonospace")), (1152, c!(b"Koppacyrillic")), (990, c!(b"Koppagreek")),
                (1134, c!(b"Ksicyrillic")), (63339, c!(b"Ksmall")), (76, c!(b"L")), (455, c!(b"LJ")),
                (63167, c!(b"LL")), (313, c!(b"Lacute")), (923, c!(b"Lambda")), (317, c!(b"Lcaron")),
                (315, c!(b"Lcedilla")), (9409, c!(b"Lcircle")), (7740, c!(b"Lcircumflexbelow")),
                (315, c!(b"Lcommaaccent")), (319, c!(b"Ldot")), (319, c!(b"Ldotaccent")), (7734, c!(b"Ldotbelow")),
                (7736, c!(b"Ldotbelowmacron")), (1340, c!(b"Liwnarmenian")), (456, c!(b"Lj")),
                (1033, c!(b"Ljecyrillic")), (7738, c!(b"Llinebelow")), (65324, c!(b"Lmonospace")),
                (321, c!(b"Lslash")), (63225, c!(b"Lslashsmall")), (63340, c!(b"Lsmall")), (77, c!(b"M")),
                (13190, c!(b"MBsquare")), (63184, c!(b"Macron")), (63407, c!(b"Macronsmall")), (7742, c!(b"Macute")),
                (9410, c!(b"Mcircle")), (7744, c!(b"Mdotaccent")), (7746, c!(b"Mdotbelow")),
                (1348, c!(b"Menarmenian")), (65325, c!(b"Mmonospace")), (63341, c!(b"Msmall")),
                (412, c!(b"Mturned")), (924, c!(b"Mu")), (78, c!(b"N")), (458, c!(b"NJ")), (323, c!(b"Nacute")),
                (327, c!(b"Ncaron")), (325, c!(b"Ncedilla")), (9411, c!(b"Ncircle")),
                (7754, c!(b"Ncircumflexbelow")), (325, c!(b"Ncommaaccent")), (7748, c!(b"Ndotaccent")),
                (7750, c!(b"Ndotbelow")), (413, c!(b"Nhookleft")), (8552, c!(b"Nineroman")), (459, c!(b"Nj")),
                (1034, c!(b"Njecyrillic")), (7752, c!(b"Nlinebelow")), (65326, c!(b"Nmonospace")),
                (1350, c!(b"Nowarmenian")), (63342, c!(b"Nsmall")), (209, c!(b"Ntilde")),
                (63473, c!(b"Ntildesmall")), (925, c!(b"Nu")), (79, c!(b"O")), (338, c!(b"OE")),
                (63226, c!(b"OEsmall")), (211, c!(b"Oacute")), (63475, c!(b"Oacutesmall")),
                (1256, c!(b"Obarredcyrillic")), (1258, c!(b"Obarreddieresiscyrillic")), (334, c!(b"Obreve")),
                (465, c!(b"Ocaron")), (415, c!(b"Ocenteredtilde")), (9412, c!(b"Ocircle")),
                (212, c!(b"Ocircumflex")), (7888, c!(b"Ocircumflexacute")), (7896, c!(b"Ocircumflexdotbelow")),
                (7890, c!(b"Ocircumflexgrave")), (7892, c!(b"Ocircumflexhookabove")),
                (63476, c!(b"Ocircumflexsmall")), (7894, c!(b"Ocircumflextilde")), (1054, c!(b"Ocyrillic")),
                (336, c!(b"Odblacute")), (524, c!(b"Odblgrave")), (214, c!(b"Odieresis")),
                (1254, c!(b"Odieresiscyrillic")), (63478, c!(b"Odieresissmall")), (7884, c!(b"Odotbelow")),
                (63227, c!(b"Ogoneksmall")), (210, c!(b"Ograve")), (63474, c!(b"Ogravesmall")),
                (1365, c!(b"Oharmenian")), (8486, c!(b"Ohm")), (7886, c!(b"Ohookabove")), (416, c!(b"Ohorn")),
                (7898, c!(b"Ohornacute")), (7906, c!(b"Ohorndotbelow")), (7900, c!(b"Ohorngrave")),
                (7902, c!(b"Ohornhookabove")), (7904, c!(b"Ohorntilde")), (336, c!(b"Ohungarumlaut")),
                (418, c!(b"Oi")), (526, c!(b"Oinvertedbreve")), (332, c!(b"Omacron")), (7762, c!(b"Omacronacute")),
                (7760, c!(b"Omacrongrave")), (8486, c!(b"Omega")), (1120, c!(b"Omegacyrillic")),
                (937, c!(b"Omegagreek")), (1146, c!(b"Omegaroundcyrillic")), (1148, c!(b"Omegatitlocyrillic")),
                (911, c!(b"Omegatonos")), (927, c!(b"Omicron")), (908, c!(b"Omicrontonos")),
                (65327, c!(b"Omonospace")), (8544, c!(b"Oneroman")), (490, c!(b"Oogonek")),
                (492, c!(b"Oogonekmacron")), (390, c!(b"Oopen")), (216, c!(b"Oslash")), (510, c!(b"Oslashacute")),
                (63480, c!(b"Oslashsmall")), (63343, c!(b"Osmall")), (510, c!(b"Ostrokeacute")),
                (1150, c!(b"Otcyrillic")), (213, c!(b"Otilde")), (7756, c!(b"Otildeacute")),
                (7758, c!(b"Otildedieresis")), (63477, c!(b"Otildesmall")), (80, c!(b"P")), (7764, c!(b"Pacute")),
                (9413, c!(b"Pcircle")), (7766, c!(b"Pdotaccent")), (1055, c!(b"Pecyrillic")),
                (1354, c!(b"Peharmenian")), (1190, c!(b"Pemiddlehookcyrillic")), (934, c!(b"Phi")),
                (420, c!(b"Phook")), (928, c!(b"Pi")), (1363, c!(b"Piwrarmenian")), (65328, c!(b"Pmonospace")),
                (936, c!(b"Psi")), (1136, c!(b"Psicyrillic")), (63344, c!(b"Psmall")), (81, c!(b"Q")),
                (9414, c!(b"Qcircle")), (65329, c!(b"Qmonospace")), (63345, c!(b"Qsmall")), (82, c!(b"R")),
                (1356, c!(b"Raarmenian")), (340, c!(b"Racute")), (344, c!(b"Rcaron")), (342, c!(b"Rcedilla")),
                (9415, c!(b"Rcircle")), (342, c!(b"Rcommaaccent")), (528, c!(b"Rdblgrave")),
                (7768, c!(b"Rdotaccent")), (7770, c!(b"Rdotbelow")), (7772, c!(b"Rdotbelowmacron")),
                (1360, c!(b"Reharmenian")), (8476, c!(b"Rfraktur")), (929, c!(b"Rho")), (63228, c!(b"Ringsmall")),
                (530, c!(b"Rinvertedbreve")), (7774, c!(b"Rlinebelow")), (65330, c!(b"Rmonospace")),
                (63346, c!(b"Rsmall")), (641, c!(b"Rsmallinverted")), (694, c!(b"Rsmallinvertedsuperior")),
                (83, c!(b"S")), (9484, c!(b"SF010000")), (9492, c!(b"SF020000")), (9488, c!(b"SF030000")),
                (9496, c!(b"SF040000")), (9532, c!(b"SF050000")), (9516, c!(b"SF060000")), (9524, c!(b"SF070000")),
                (9500, c!(b"SF080000")), (9508, c!(b"SF090000")), (9472, c!(b"SF100000")), (9474, c!(b"SF110000")),
                (9569, c!(b"SF190000")), (9570, c!(b"SF200000")), (9558, c!(b"SF210000")), (9557, c!(b"SF220000")),
                (9571, c!(b"SF230000")), (9553, c!(b"SF240000")), (9559, c!(b"SF250000")), (9565, c!(b"SF260000")),
                (9564, c!(b"SF270000")), (9563, c!(b"SF280000")), (9566, c!(b"SF360000")), (9567, c!(b"SF370000")),
                (9562, c!(b"SF380000")), (9556, c!(b"SF390000")), (9577, c!(b"SF400000")), (9574, c!(b"SF410000")),
                (9568, c!(b"SF420000")), (9552, c!(b"SF430000")), (9580, c!(b"SF440000")), (9575, c!(b"SF450000")),
                (9576, c!(b"SF460000")), (9572, c!(b"SF470000")), (9573, c!(b"SF480000")), (9561, c!(b"SF490000")),
                (9560, c!(b"SF500000")), (9554, c!(b"SF510000")), (9555, c!(b"SF520000")), (9579, c!(b"SF530000")),
                (9578, c!(b"SF540000")), (346, c!(b"Sacute")), (7780, c!(b"Sacutedotaccent")),
                (992, c!(b"Sampigreek")), (352, c!(b"Scaron")), (7782, c!(b"Scarondotaccent")),
                (63229, c!(b"Scaronsmall")), (350, c!(b"Scedilla")), (399, c!(b"Schwa")),
                (1240, c!(b"Schwacyrillic")), (1242, c!(b"Schwadieresiscyrillic")), (9416, c!(b"Scircle")),
                (348, c!(b"Scircumflex")), (536, c!(b"Scommaaccent")), (7776, c!(b"Sdotaccent")),
                (7778, c!(b"Sdotbelow")), (7784, c!(b"Sdotbelowdotaccent")), (1357, c!(b"Seharmenian")),
                (8550, c!(b"Sevenroman")), (1351, c!(b"Shaarmenian")), (1064, c!(b"Shacyrillic")),
                (1065, c!(b"Shchacyrillic")), (994, c!(b"Sheicoptic")), (1210, c!(b"Shhacyrillic")),
                (1004, c!(b"Shimacoptic")), (931, c!(b"Sigma")), (8549, c!(b"Sixroman")), (65331, c!(b"Smonospace")),
                (1068, c!(b"Softsigncyrillic")), (63347, c!(b"Ssmall")), (986, c!(b"Stigmagreek")), (84, c!(b"T")),
                (932, c!(b"Tau")), (358, c!(b"Tbar")), (356, c!(b"Tcaron")), (354, c!(b"Tcedilla")),
                (9417, c!(b"Tcircle")), (7792, c!(b"Tcircumflexbelow")), (354, c!(b"Tcommaaccent")),
                (7786, c!(b"Tdotaccent")), (7788, c!(b"Tdotbelow")), (1058, c!(b"Tecyrillic")),
                (1196, c!(b"Tedescendercyrillic")), (8553, c!(b"Tenroman")), (1204, c!(b"Tetsecyrillic")),
                (920, c!(b"Theta")), (428, c!(b"Thook")), (222, c!(b"Thorn")), (63486, c!(b"Thornsmall")),
                (8546, c!(b"Threeroman")), (63230, c!(b"Tildesmall")), (1359, c!(b"Tiwnarmenian")),
                (7790, c!(b"Tlinebelow")), (65332, c!(b"Tmonospace")), (1337, c!(b"Toarmenian")),
                (444, c!(b"Tonefive")), (388, c!(b"Tonesix")), (423, c!(b"Tonetwo")), (430, c!(b"Tretroflexhook")),
                (1062, c!(b"Tsecyrillic")), (1035, c!(b"Tshecyrillic")), (63348, c!(b"Tsmall")),
                (8555, c!(b"Twelveroman")), (8545, c!(b"Tworoman")), (85, c!(b"U")), (218, c!(b"Uacute")),
                (63482, c!(b"Uacutesmall")), (364, c!(b"Ubreve")), (467, c!(b"Ucaron")), (9418, c!(b"Ucircle")),
                (219, c!(b"Ucircumflex")), (7798, c!(b"Ucircumflexbelow")), (63483, c!(b"Ucircumflexsmall")),
                (1059, c!(b"Ucyrillic")), (368, c!(b"Udblacute")), (532, c!(b"Udblgrave")), (220, c!(b"Udieresis")),
                (471, c!(b"Udieresisacute")), (7794, c!(b"Udieresisbelow")), (473, c!(b"Udieresiscaron")),
                (1264, c!(b"Udieresiscyrillic")), (475, c!(b"Udieresisgrave")), (469, c!(b"Udieresismacron")),
                (63484, c!(b"Udieresissmall")), (7908, c!(b"Udotbelow")), (217, c!(b"Ugrave")),
                (63481, c!(b"Ugravesmall")), (7910, c!(b"Uhookabove")), (431, c!(b"Uhorn")),
                (7912, c!(b"Uhornacute")), (7920, c!(b"Uhorndotbelow")), (7914, c!(b"Uhorngrave")),
                (7916, c!(b"Uhornhookabove")), (7918, c!(b"Uhorntilde")), (368, c!(b"Uhungarumlaut")),
                (1266, c!(b"Uhungarumlautcyrillic")), (534, c!(b"Uinvertedbreve")), (1144, c!(b"Ukcyrillic")),
                (362, c!(b"Umacron")), (1262, c!(b"Umacroncyrillic")), (7802, c!(b"Umacrondieresis")),
                (65333, c!(b"Umonospace")), (370, c!(b"Uogonek")), (933, c!(b"Upsilon")), (978, c!(b"Upsilon1")),
                (979, c!(b"Upsilonacutehooksymbolgreek")), (433, c!(b"Upsilonafrican")),
                (939, c!(b"Upsilondieresis")), (980, c!(b"Upsilondieresishooksymbolgreek")),
                (978, c!(b"Upsilonhooksymbol")), (910, c!(b"Upsilontonos")), (366, c!(b"Uring")),
                (1038, c!(b"Ushortcyrillic")), (63349, c!(b"Usmall")), (1198, c!(b"Ustraightcyrillic")),
                (1200, c!(b"Ustraightstrokecyrillic")), (360, c!(b"Utilde")), (7800, c!(b"Utildeacute")),
                (7796, c!(b"Utildebelow")), (86, c!(b"V")), (9419, c!(b"Vcircle")), (7806, c!(b"Vdotbelow")),
                (1042, c!(b"Vecyrillic")), (1358, c!(b"Vewarmenian")), (434, c!(b"Vhook")),
                (65334, c!(b"Vmonospace")), (1352, c!(b"Voarmenian")), (63350, c!(b"Vsmall")), (7804, c!(b"Vtilde")),
                (87, c!(b"W")), (7810, c!(b"Wacute")), (9420, c!(b"Wcircle")), (372, c!(b"Wcircumflex")),
                (7812, c!(b"Wdieresis")), (7814, c!(b"Wdotaccent")), (7816, c!(b"Wdotbelow")), (7808, c!(b"Wgrave")),
                (65335, c!(b"Wmonospace")), (63351, c!(b"Wsmall")), (88, c!(b"X")), (9421, c!(b"Xcircle")),
                (7820, c!(b"Xdieresis")), (7818, c!(b"Xdotaccent")), (1341, c!(b"Xeharmenian")), (926, c!(b"Xi")),
                (65336, c!(b"Xmonospace")), (63352, c!(b"Xsmall")), (89, c!(b"Y")), (221, c!(b"Yacute")),
                (63485, c!(b"Yacutesmall")), (1122, c!(b"Yatcyrillic")), (9422, c!(b"Ycircle")),
                (374, c!(b"Ycircumflex")), (376, c!(b"Ydieresis")), (63487, c!(b"Ydieresissmall")),
                (7822, c!(b"Ydotaccent")), (7924, c!(b"Ydotbelow")), (1067, c!(b"Yericyrillic")),
                (1272, c!(b"Yerudieresiscyrillic")), (7922, c!(b"Ygrave")), (435, c!(b"Yhook")),
                (7926, c!(b"Yhookabove")), (1349, c!(b"Yiarmenian")), (1031, c!(b"Yicyrillic")),
                (1362, c!(b"Yiwnarmenian")), (65337, c!(b"Ymonospace")), (63353, c!(b"Ysmall")),
                (7928, c!(b"Ytilde")), (1130, c!(b"Yusbigcyrillic")), (1132, c!(b"Yusbigiotifiedcyrillic")),
                (1126, c!(b"Yuslittlecyrillic")), (1128, c!(b"Yuslittleiotifiedcyrillic")), (90, c!(b"Z")),
                (1334, c!(b"Zaarmenian")), (377, c!(b"Zacute")), (381, c!(b"Zcaron")), (63231, c!(b"Zcaronsmall")),
                (9423, c!(b"Zcircle")), (7824, c!(b"Zcircumflex")), (379, c!(b"Zdot")), (379, c!(b"Zdotaccent")),
                (7826, c!(b"Zdotbelow")), (1047, c!(b"Zecyrillic")), (1176, c!(b"Zedescendercyrillic")),
                (1246, c!(b"Zedieresiscyrillic")), (918, c!(b"Zeta")), (1338, c!(b"Zhearmenian")),
                (1217, c!(b"Zhebrevecyrillic")), (1046, c!(b"Zhecyrillic")), (1174, c!(b"Zhedescendercyrillic")),
                (1244, c!(b"Zhedieresiscyrillic")), (7828, c!(b"Zlinebelow")), (65338, c!(b"Zmonospace")),
                (63354, c!(b"Zsmall")), (437, c!(b"Zstroke")), (34, c!(b"\"")), (92, c!(b"\\")), (93, c!(b"]")),
                (94, c!(b"^")), (95, c!(b"_")), (96, c!(b"`")), (97, c!(b"a")), (2438, c!(b"aabengali")),
                (225, c!(b"aacute")), (2310, c!(b"aadeva")), (2694, c!(b"aagujarati")), (2566, c!(b"aagurmukhi")),
                (2622, c!(b"aamatragurmukhi")), (13059, c!(b"aarusquare")), (2494, c!(b"aavowelsignbengali")),
                (2366, c!(b"aavowelsigndeva")), (2750, c!(b"aavowelsigngujarati")),
                (1375, c!(b"abbreviationmarkarmenian")), (2416, c!(b"abbreviationsigndeva")),
                (2437, c!(b"abengali")), (12570, c!(b"abopomofo")), (259, c!(b"abreve")), (7855, c!(b"abreveacute")),
                (1233, c!(b"abrevecyrillic")), (7863, c!(b"abrevedotbelow")), (7857, c!(b"abrevegrave")),
                (7859, c!(b"abrevehookabove")), (7861, c!(b"abrevetilde")), (462, c!(b"acaron")),
                (9424, c!(b"acircle")), (226, c!(b"acircumflex")), (7845, c!(b"acircumflexacute")),
                (7853, c!(b"acircumflexdotbelow")), (7847, c!(b"acircumflexgrave")),
                (7849, c!(b"acircumflexhookabove")), (7851, c!(b"acircumflextilde")), (180, c!(b"acute")),
                (791, c!(b"acutebelowcmb")), (769, c!(b"acutecmb")), (769, c!(b"acutecomb")),
                (2388, c!(b"acutedeva")), (719, c!(b"acutelowmod")), (833, c!(b"acutetonecmb")),
                (1072, c!(b"acyrillic")), (513, c!(b"adblgrave")), (2673, c!(b"addakgurmukhi")),
                (2309, c!(b"adeva")), (228, c!(b"adieresis")), (1235, c!(b"adieresiscyrillic")),
                (479, c!(b"adieresismacron")), (7841, c!(b"adotbelow")), (481, c!(b"adotmacron")), (230, c!(b"ae")),
                (509, c!(b"aeacute")), (12624, c!(b"aekorean")), (483, c!(b"aemacron")), (8213, c!(b"afii00208")),
                (8356, c!(b"afii08941")), (1040, c!(b"afii10017")), (1041, c!(b"afii10018")),
                (1042, c!(b"afii10019")), (1043, c!(b"afii10020")), (1044, c!(b"afii10021")),
                (1045, c!(b"afii10022")), (1025, c!(b"afii10023")), (1046, c!(b"afii10024")),
                (1047, c!(b"afii10025")), (1048, c!(b"afii10026")), (1049, c!(b"afii10027")),
                (1050, c!(b"afii10028")), (1051, c!(b"afii10029")), (1052, c!(b"afii10030")),
                (1053, c!(b"afii10031")), (1054, c!(b"afii10032")), (1055, c!(b"afii10033")),
                (1056, c!(b"afii10034")), (1057, c!(b"afii10035")), (1058, c!(b"afii10036")),
                (1059, c!(b"afii10037")), (1060, c!(b"afii10038")), (1061, c!(b"afii10039")),
                (1062, c!(b"afii10040")), (1063, c!(b"afii10041")), (1064, c!(b"afii10042")),
                (1065, c!(b"afii10043")), (1066, c!(b"afii10044")), (1067, c!(b"afii10045")),
                (1068, c!(b"afii10046")), (1069, c!(b"afii10047")), (1070, c!(b"afii10048")),
                (1071, c!(b"afii10049")), (1168, c!(b"afii10050")), (1026, c!(b"afii10051")),
                (1027, c!(b"afii10052")), (1028, c!(b"afii10053")), (1029, c!(b"afii10054")),
                (1030, c!(b"afii10055")), (1031, c!(b"afii10056")), (1032, c!(b"afii10057")),
                (1033, c!(b"afii10058")), (1034, c!(b"afii10059")), (1035, c!(b"afii10060")),
                (1036, c!(b"afii10061")), (1038, c!(b"afii10062")), (63172, c!(b"afii10063")),
                (63173, c!(b"afii10064")), (1072, c!(b"afii10065")), (1073, c!(b"afii10066")),
                (1074, c!(b"afii10067")), (1075, c!(b"afii10068")), (1076, c!(b"afii10069")),
                (1077, c!(b"afii10070")), (1105, c!(b"afii10071")), (1078, c!(b"afii10072")),
                (1079, c!(b"afii10073")), (1080, c!(b"afii10074")), (1081, c!(b"afii10075")),
                (1082, c!(b"afii10076")), (1083, c!(b"afii10077")), (1084, c!(b"afii10078")),
                (1085, c!(b"afii10079")), (1086, c!(b"afii10080")), (1087, c!(b"afii10081")),
                (1088, c!(b"afii10082")), (1089, c!(b"afii10083")), (1090, c!(b"afii10084")),
                (1091, c!(b"afii10085")), (1092, c!(b"afii10086")), (1093, c!(b"afii10087")),
                (1094, c!(b"afii10088")), (1095, c!(b"afii10089")), (1096, c!(b"afii10090")),
                (1097, c!(b"afii10091")), (1098, c!(b"afii10092")), (1099, c!(b"afii10093")),
                (1100, c!(b"afii10094")), (1101, c!(b"afii10095")), (1102, c!(b"afii10096")),
                (1103, c!(b"afii10097")), (1169, c!(b"afii10098")), (1106, c!(b"afii10099")),
                (1107, c!(b"afii10100")), (1108, c!(b"afii10101")), (1109, c!(b"afii10102")),
                (1110, c!(b"afii10103")), (1111, c!(b"afii10104")), (1112, c!(b"afii10105")),
                (1113, c!(b"afii10106")), (1114, c!(b"afii10107")), (1115, c!(b"afii10108")),
                (1116, c!(b"afii10109")), (1118, c!(b"afii10110")), (1039, c!(b"afii10145")),
                (1122, c!(b"afii10146")), (1138, c!(b"afii10147")), (1140, c!(b"afii10148")),
                (63174, c!(b"afii10192")), (1119, c!(b"afii10193")), (1123, c!(b"afii10194")),
                (1139, c!(b"afii10195")), (1141, c!(b"afii10196")), (63175, c!(b"afii10831")),
                (63176, c!(b"afii10832")), (1241, c!(b"afii10846")), (8206, c!(b"afii299")), (8207, c!(b"afii300")),
                (8205, c!(b"afii301")), (1642, c!(b"afii57381")), (1548, c!(b"afii57388")), (1632, c!(b"afii57392")),
                (1633, c!(b"afii57393")), (1634, c!(b"afii57394")), (1635, c!(b"afii57395")),
                (1636, c!(b"afii57396")), (1637, c!(b"afii57397")), (1638, c!(b"afii57398")),
                (1639, c!(b"afii57399")), (1640, c!(b"afii57400")), (1641, c!(b"afii57401")),
                (1563, c!(b"afii57403")), (1567, c!(b"afii57407")), (1569, c!(b"afii57409")),
                (1570, c!(b"afii57410")), (1571, c!(b"afii57411")), (1572, c!(b"afii57412")),
                (1573, c!(b"afii57413")), (1574, c!(b"afii57414")), (1575, c!(b"afii57415")),
                (1576, c!(b"afii57416")), (1577, c!(b"afii57417")), (1578, c!(b"afii57418")),
                (1579, c!(b"afii57419")), (1580, c!(b"afii57420")), (1581, c!(b"afii57421")),
                (1582, c!(b"afii57422")), (1583, c!(b"afii57423")), (1584, c!(b"afii57424")),
                (1585, c!(b"afii57425")), (1586, c!(b"afii57426")), (1587, c!(b"afii57427")),
                (1588, c!(b"afii57428")), (1589, c!(b"afii57429")), (1590, c!(b"afii57430")),
                (1591, c!(b"afii57431")), (1592, c!(b"afii57432")), (1593, c!(b"afii57433")),
                (1594, c!(b"afii57434")), (1600, c!(b"afii57440")), (1601, c!(b"afii57441")),
                (1602, c!(b"afii57442")), (1603, c!(b"afii57443")), (1604, c!(b"afii57444")),
                (1605, c!(b"afii57445")), (1606, c!(b"afii57446")), (1608, c!(b"afii57448")),
                (1609, c!(b"afii57449")), (1610, c!(b"afii57450")), (1611, c!(b"afii57451")),
                (1612, c!(b"afii57452")), (1613, c!(b"afii57453")), (1614, c!(b"afii57454")),
                (1615, c!(b"afii57455")), (1616, c!(b"afii57456")), (1617, c!(b"afii57457")),
                (1618, c!(b"afii57458")), (1607, c!(b"afii57470")), (1700, c!(b"afii57505")),
                (1662, c!(b"afii57506")), (1670, c!(b"afii57507")), (1688, c!(b"afii57508")),
                (1711, c!(b"afii57509")), (1657, c!(b"afii57511")), (1672, c!(b"afii57512")),
                (1681, c!(b"afii57513")), (1722, c!(b"afii57514")), (1746, c!(b"afii57519")),
                (1749, c!(b"afii57534")), (8362, c!(b"afii57636")), (1470, c!(b"afii57645")),
                (1475, c!(b"afii57658")), (1488, c!(b"afii57664")), (1489, c!(b"afii57665")),
                (1490, c!(b"afii57666")), (1491, c!(b"afii57667")), (1492, c!(b"afii57668")),
                (1493, c!(b"afii57669")), (1494, c!(b"afii57670")), (1495, c!(b"afii57671")),
                (1496, c!(b"afii57672")), (1497, c!(b"afii57673")), (1498, c!(b"afii57674")),
                (1499, c!(b"afii57675")), (1500, c!(b"afii57676")), (1501, c!(b"afii57677")),
                (1502, c!(b"afii57678")), (1503, c!(b"afii57679")), (1504, c!(b"afii57680")),
                (1505, c!(b"afii57681")), (1506, c!(b"afii57682")), (1507, c!(b"afii57683")),
                (1508, c!(b"afii57684")), (1509, c!(b"afii57685")), (1510, c!(b"afii57686")),
                (1511, c!(b"afii57687")), (1512, c!(b"afii57688")), (1513, c!(b"afii57689")),
                (1514, c!(b"afii57690")), (64298, c!(b"afii57694")), (64299, c!(b"afii57695")),
                (64331, c!(b"afii57700")), (64287, c!(b"afii57705")), (1520, c!(b"afii57716")),
                (1521, c!(b"afii57717")), (1522, c!(b"afii57718")), (64309, c!(b"afii57723")),
                (1460, c!(b"afii57793")), (1461, c!(b"afii57794")), (1462, c!(b"afii57795")),
                (1467, c!(b"afii57796")), (1464, c!(b"afii57797")), (1463, c!(b"afii57798")),
                (1456, c!(b"afii57799")), (1458, c!(b"afii57800")), (1457, c!(b"afii57801")),
                (1459, c!(b"afii57802")), (1474, c!(b"afii57803")), (1473, c!(b"afii57804")),
                (1465, c!(b"afii57806")), (1468, c!(b"afii57807")), (1469, c!(b"afii57839")),
                (1471, c!(b"afii57841")), (1472, c!(b"afii57842")), (700, c!(b"afii57929")),
                (8453, c!(b"afii61248")), (8467, c!(b"afii61289")), (8470, c!(b"afii61352")),
                (8236, c!(b"afii61573")), (8237, c!(b"afii61574")), (8238, c!(b"afii61575")),
                (8204, c!(b"afii61664")), (1645, c!(b"afii63167")), (701, c!(b"afii64937")), (224, c!(b"agrave")),
                (2693, c!(b"agujarati")), (2565, c!(b"agurmukhi")), (12354, c!(b"ahiragana")),
                (7843, c!(b"ahookabove")), (2448, c!(b"aibengali")), (12574, c!(b"aibopomofo")),
                (2320, c!(b"aideva")), (1237, c!(b"aiecyrillic")), (2704, c!(b"aigujarati")),
                (2576, c!(b"aigurmukhi")), (2632, c!(b"aimatragurmukhi")), (1593, c!(b"ainarabic")),
                (65226, c!(b"ainfinalarabic")), (65227, c!(b"aininitialarabic")), (65228, c!(b"ainmedialarabic")),
                (515, c!(b"ainvertedbreve")), (2504, c!(b"aivowelsignbengali")), (2376, c!(b"aivowelsigndeva")),
                (2760, c!(b"aivowelsigngujarati")), (12450, c!(b"akatakana")), (65393, c!(b"akatakanahalfwidth")),
                (12623, c!(b"akorean")), (1488, c!(b"alef")), (1575, c!(b"alefarabic")),
                (64304, c!(b"alefdageshhebrew")), (65166, c!(b"aleffinalarabic")),
                (1571, c!(b"alefhamzaabovearabic")), (65156, c!(b"alefhamzaabovefinalarabic")),
                (1573, c!(b"alefhamzabelowarabic")), (65160, c!(b"alefhamzabelowfinalarabic")),
                (1488, c!(b"alefhebrew")), (64335, c!(b"aleflamedhebrew")), (1570, c!(b"alefmaddaabovearabic")),
                (65154, c!(b"alefmaddaabovefinalarabic")), (1609, c!(b"alefmaksuraarabic")),
                (65264, c!(b"alefmaksurafinalarabic")), (65267, c!(b"alefmaksurainitialarabic")),
                (65268, c!(b"alefmaksuramedialarabic")), (64302, c!(b"alefpatahhebrew")),
                (64303, c!(b"alefqamatshebrew")), (8501, c!(b"aleph")), (8780, c!(b"allequal")), (945, c!(b"alpha")),
                (940, c!(b"alphatonos")), (257, c!(b"amacron")), (65345, c!(b"amonospace")), (38, c!(b"ampersand")),
                (65286, c!(b"ampersandmonospace")), (63270, c!(b"ampersandsmall")), (13250, c!(b"amsquare")),
                (12578, c!(b"anbopomofo")), (12580, c!(b"angbopomofo")), (3674, c!(b"angkhankhuthai")),
                (8736, c!(b"angle")), (12296, c!(b"anglebracketleft")), (65087, c!(b"anglebracketleftvertical")),
                (12297, c!(b"anglebracketright")), (65088, c!(b"anglebracketrightvertical")),
                (9001, c!(b"angleleft")), (9002, c!(b"angleright")), (8491, c!(b"angstrom")),
                (903, c!(b"anoteleia")), (2386, c!(b"anudattadeva")), (2434, c!(b"anusvarabengali")),
                (2306, c!(b"anusvaradeva")), (2690, c!(b"anusvaragujarati")), (261, c!(b"aogonek")),
                (13056, c!(b"apaatosquare")), (9372, c!(b"aparen")), (1370, c!(b"apostrophearmenian")),
                (700, c!(b"apostrophemod")), (63743, c!(b"apple")), (8784, c!(b"approaches")),
                (8776, c!(b"approxequal")), (8786, c!(b"approxequalorimage")), (8773, c!(b"approximatelyequal")),
                (12686, c!(b"araeaekorean")), (12685, c!(b"araeakorean")), (8978, c!(b"arc")),
                (7834, c!(b"arighthalfring")), (229, c!(b"aring")), (507, c!(b"aringacute")),
                (7681, c!(b"aringbelow")), (8596, c!(b"arrowboth")), (8675, c!(b"arrowdashdown")),
                (8672, c!(b"arrowdashleft")), (8674, c!(b"arrowdashright")), (8673, c!(b"arrowdashup")),
                (8660, c!(b"arrowdblboth")), (8659, c!(b"arrowdbldown")), (8656, c!(b"arrowdblleft")),
                (8658, c!(b"arrowdblright")), (8657, c!(b"arrowdblup")), (8595, c!(b"arrowdown")),
                (8601, c!(b"arrowdownleft")), (8600, c!(b"arrowdownright")), (8681, c!(b"arrowdownwhite")),
                (709, c!(b"arrowheaddownmod")), (706, c!(b"arrowheadleftmod")), (707, c!(b"arrowheadrightmod")),
                (708, c!(b"arrowheadupmod")), (63719, c!(b"arrowhorizex")), (8592, c!(b"arrowleft")),
                (8656, c!(b"arrowleftdbl")), (8653, c!(b"arrowleftdblstroke")), (8646, c!(b"arrowleftoverright")),
                (8678, c!(b"arrowleftwhite")), (8594, c!(b"arrowright")), (8655, c!(b"arrowrightdblstroke")),
                (10142, c!(b"arrowrightheavy")), (8644, c!(b"arrowrightoverleft")), (8680, c!(b"arrowrightwhite")),
                (8676, c!(b"arrowtableft")), (8677, c!(b"arrowtabright")), (8593, c!(b"arrowup")),
                (8597, c!(b"arrowupdn")), (8616, c!(b"arrowupdnbse")), (8616, c!(b"arrowupdownbase")),
                (8598, c!(b"arrowupleft")), (8645, c!(b"arrowupleftofdown")), (8599, c!(b"arrowupright")),
                (8679, c!(b"arrowupwhite")), (63718, c!(b"arrowvertex")), (94, c!(b"asciicircum")),
                (65342, c!(b"asciicircummonospace")), (126, c!(b"asciitilde")), (65374, c!(b"asciitildemonospace")),
                (593, c!(b"ascript")), (594, c!(b"ascriptturned")), (12353, c!(b"asmallhiragana")),
                (12449, c!(b"asmallkatakana")), (65383, c!(b"asmallkatakanahalfwidth")), (42, c!(b"asterisk")),
                (1645, c!(b"asteriskaltonearabic")), (1645, c!(b"asteriskarabic")), (8727, c!(b"asteriskmath")),
                (65290, c!(b"asteriskmonospace")), (65121, c!(b"asterisksmall")), (8258, c!(b"asterism")),
                (63209, c!(b"asuperior")), (8771, c!(b"asymptoticallyequal")), (64, c!(b"at")), (227, c!(b"atilde")),
                (65312, c!(b"atmonospace")), (65131, c!(b"atsmall")), (592, c!(b"aturned")),
                (2452, c!(b"aubengali")), (12576, c!(b"aubopomofo")), (2324, c!(b"audeva")),
                (2708, c!(b"augujarati")), (2580, c!(b"augurmukhi")), (2519, c!(b"aulengthmarkbengali")),
                (2636, c!(b"aumatragurmukhi")), (2508, c!(b"auvowelsignbengali")), (2380, c!(b"auvowelsigndeva")),
                (2764, c!(b"auvowelsigngujarati")), (2365, c!(b"avagrahadeva")), (1377, c!(b"aybarmenian")),
                (1506, c!(b"ayin")), (64288, c!(b"ayinaltonehebrew")), (1506, c!(b"ayinhebrew")), (98, c!(b"b")),
                (2476, c!(b"babengali")), (92, c!(b"backslash")), (65340, c!(b"backslashmonospace")),
                (2348, c!(b"badeva")), (2732, c!(b"bagujarati")), (2604, c!(b"bagurmukhi")),
                (12400, c!(b"bahiragana")), (3647, c!(b"bahtthai")), (12496, c!(b"bakatakana")), (124, c!(b"bar")),
                (65372, c!(b"barmonospace")), (12549, c!(b"bbopomofo")), (9425, c!(b"bcircle")),
                (7683, c!(b"bdotaccent")), (7685, c!(b"bdotbelow")), (9836, c!(b"beamedsixteenthnotes")),
                (8757, c!(b"because")), (1073, c!(b"becyrillic")), (1576, c!(b"beharabic")),
                (65168, c!(b"behfinalarabic")), (65169, c!(b"behinitialarabic")), (12409, c!(b"behiragana")),
                (65170, c!(b"behmedialarabic")), (64671, c!(b"behmeeminitialarabic")),
                (64520, c!(b"behmeemisolatedarabic")), (64621, c!(b"behnoonfinalarabic")),
                (12505, c!(b"bekatakana")), (1378, c!(b"benarmenian")), (1489, c!(b"bet")), (946, c!(b"beta")),
                (976, c!(b"betasymbolgreek")), (64305, c!(b"betdagesh")), (64305, c!(b"betdageshhebrew")),
                (1489, c!(b"bethebrew")), (64332, c!(b"betrafehebrew")), (2477, c!(b"bhabengali")),
                (2349, c!(b"bhadeva")), (2733, c!(b"bhagujarati")), (2605, c!(b"bhagurmukhi")), (595, c!(b"bhook")),
                (12403, c!(b"bihiragana")), (12499, c!(b"bikatakana")), (664, c!(b"bilabialclick")),
                (2562, c!(b"bindigurmukhi")), (13105, c!(b"birusquare")), (9679, c!(b"blackcircle")),
                (9670, c!(b"blackdiamond")), (9660, c!(b"blackdownpointingtriangle")),
                (9668, c!(b"blackleftpointingpointer")), (9664, c!(b"blackleftpointingtriangle")),
                (12304, c!(b"blacklenticularbracketleft")), (65083, c!(b"blacklenticularbracketleftvertical")),
                (12305, c!(b"blacklenticularbracketright")), (65084, c!(b"blacklenticularbracketrightvertical")),
                (9699, c!(b"blacklowerlefttriangle")), (9698, c!(b"blacklowerrighttriangle")),
                (9644, c!(b"blackrectangle")), (9658, c!(b"blackrightpointingpointer")),
                (9654, c!(b"blackrightpointingtriangle")), (9642, c!(b"blacksmallsquare")),
                (9787, c!(b"blacksmilingface")), (9632, c!(b"blacksquare")), (9733, c!(b"blackstar")),
                (9700, c!(b"blackupperlefttriangle")), (9701, c!(b"blackupperrighttriangle")),
                (9652, c!(b"blackuppointingsmalltriangle")), (9650, c!(b"blackuppointingtriangle")),
                (9251, c!(b"blank")), (7687, c!(b"blinebelow")), (9608, c!(b"block")), (65346, c!(b"bmonospace")),
                (3610, c!(b"bobaimaithai")), (12412, c!(b"bohiragana")), (12508, c!(b"bokatakana")),
                (9373, c!(b"bparen")), (13251, c!(b"bqsquare")), (63732, c!(b"braceex")), (123, c!(b"braceleft")),
                (63731, c!(b"braceleftbt")), (63730, c!(b"braceleftmid")), (65371, c!(b"braceleftmonospace")),
                (65115, c!(b"braceleftsmall")), (63729, c!(b"bracelefttp")), (65079, c!(b"braceleftvertical")),
                (125, c!(b"braceright")), (63742, c!(b"bracerightbt")), (63741, c!(b"bracerightmid")),
                (65373, c!(b"bracerightmonospace")), (65116, c!(b"bracerightsmall")), (63740, c!(b"bracerighttp")),
                (65080, c!(b"bracerightvertical")), (91, c!(b"bracketleft")), (63728, c!(b"bracketleftbt")),
                (63727, c!(b"bracketleftex")), (65339, c!(b"bracketleftmonospace")), (63726, c!(b"bracketlefttp")),
                (93, c!(b"bracketright")), (63739, c!(b"bracketrightbt")), (63738, c!(b"bracketrightex")),
                (65341, c!(b"bracketrightmonospace")), (63737, c!(b"bracketrighttp")), (728, c!(b"breve")),
                (814, c!(b"brevebelowcmb")), (774, c!(b"brevecmb")), (815, c!(b"breveinvertedbelowcmb")),
                (785, c!(b"breveinvertedcmb")), (865, c!(b"breveinverteddoublecmb")), (810, c!(b"bridgebelowcmb")),
                (826, c!(b"bridgeinvertedbelowcmb")), (166, c!(b"brokenbar")), (384, c!(b"bstroke")),
                (63210, c!(b"bsuperior")), (387, c!(b"btopbar")), (12406, c!(b"buhiragana")),
                (12502, c!(b"bukatakana")), (8226, c!(b"bullet")), (9688, c!(b"bulletinverse")),
                (8729, c!(b"bulletoperator")), (9678, c!(b"bullseye")), (99, c!(b"c")), (1390, c!(b"caarmenian")),
                (2458, c!(b"cabengali")), (263, c!(b"cacute")), (2330, c!(b"cadeva")), (2714, c!(b"cagujarati")),
                (2586, c!(b"cagurmukhi")), (13192, c!(b"calsquare")), (2433, c!(b"candrabindubengali")),
                (784, c!(b"candrabinducmb")), (2305, c!(b"candrabindudeva")), (2689, c!(b"candrabindugujarati")),
                (8682, c!(b"capslock")), (8453, c!(b"careof")), (711, c!(b"caron")), (812, c!(b"caronbelowcmb")),
                (780, c!(b"caroncmb")), (8629, c!(b"carriagereturn")), (12568, c!(b"cbopomofo")),
                (269, c!(b"ccaron")), (231, c!(b"ccedilla")), (7689, c!(b"ccedillaacute")), (9426, c!(b"ccircle")),
                (265, c!(b"ccircumflex")), (597, c!(b"ccurl")), (267, c!(b"cdot")), (267, c!(b"cdotaccent")),
                (13253, c!(b"cdsquare")), (184, c!(b"cedilla")), (807, c!(b"cedillacmb")), (162, c!(b"cent")),
                (8451, c!(b"centigrade")), (63199, c!(b"centinferior")), (65504, c!(b"centmonospace")),
                (63394, c!(b"centoldstyle")), (63200, c!(b"centsuperior")), (1401, c!(b"chaarmenian")),
                (2459, c!(b"chabengali")), (2331, c!(b"chadeva")), (2715, c!(b"chagujarati")),
                (2587, c!(b"chagurmukhi")), (12564, c!(b"chbopomofo")), (1213, c!(b"cheabkhasiancyrillic")),
                (10003, c!(b"checkmark")), (1095, c!(b"checyrillic")), (1215, c!(b"chedescenderabkhasiancyrillic")),
                (1207, c!(b"chedescendercyrillic")), (1269, c!(b"chedieresiscyrillic")), (1395, c!(b"cheharmenian")),
                (1228, c!(b"chekhakassiancyrillic")), (1209, c!(b"cheverticalstrokecyrillic")), (967, c!(b"chi")),
                (12919, c!(b"chieuchacirclekorean")), (12823, c!(b"chieuchaparenkorean")),
                (12905, c!(b"chieuchcirclekorean")), (12618, c!(b"chieuchkorean")),
                (12809, c!(b"chieuchparenkorean")), (3594, c!(b"chochangthai")), (3592, c!(b"chochanthai")),
                (3593, c!(b"chochingthai")), (3596, c!(b"chochoethai")), (392, c!(b"chook")),
                (12918, c!(b"cieucacirclekorean")), (12822, c!(b"cieucaparenkorean")),
                (12904, c!(b"cieuccirclekorean")), (12616, c!(b"cieuckorean")), (12808, c!(b"cieucparenkorean")),
                (12828, c!(b"cieucuparenkorean")), (9675, c!(b"circle")), (8855, c!(b"circlemultiply")),
                (8857, c!(b"circleot")), (8853, c!(b"circleplus")), (12342, c!(b"circlepostalmark")),
                (9680, c!(b"circlewithlefthalfblack")), (9681, c!(b"circlewithrighthalfblack")),
                (710, c!(b"circumflex")), (813, c!(b"circumflexbelowcmb")), (770, c!(b"circumflexcmb")),
                (8999, c!(b"clear")), (450, c!(b"clickalveolar")), (448, c!(b"clickdental")),
                (449, c!(b"clicklateral")), (451, c!(b"clickretroflex")), (9827, c!(b"club")),
                (9827, c!(b"clubsuitblack")), (9831, c!(b"clubsuitwhite")), (13220, c!(b"cmcubedsquare")),
                (65347, c!(b"cmonospace")), (13216, c!(b"cmsquaredsquare")), (1409, c!(b"coarmenian")),
                (58, c!(b"colon")), (8353, c!(b"colonmonetary")), (65306, c!(b"colonmonospace")),
                (8353, c!(b"colonsign")), (65109, c!(b"colonsmall")), (721, c!(b"colontriangularhalfmod")),
                (720, c!(b"colontriangularmod")), (44, c!(b"comma")), (787, c!(b"commaabovecmb")),
                (789, c!(b"commaaboverightcmb")), (63171, c!(b"commaaccent")), (1548, c!(b"commaarabic")),
                (1373, c!(b"commaarmenian")), (63201, c!(b"commainferior")), (65292, c!(b"commamonospace")),
                (788, c!(b"commareversedabovecmb")), (701, c!(b"commareversedmod")), (65104, c!(b"commasmall")),
                (63202, c!(b"commasuperior")), (786, c!(b"commaturnedabovecmb")), (699, c!(b"commaturnedmod")),
                (9788, c!(b"compass")), (8773, c!(b"congruent")), (8750, c!(b"contourintegral")),
                (8963, c!(b"control")), (6, c!(b"controlACK")), (7, c!(b"controlBEL")), (8, c!(b"controlBS")),
                (24, c!(b"controlCAN")), (13, c!(b"controlCR")), (17, c!(b"controlDC1")), (18, c!(b"controlDC2")),
                (19, c!(b"controlDC3")), (20, c!(b"controlDC4")), (127, c!(b"controlDEL")), (16, c!(b"controlDLE")),
                (25, c!(b"controlEM")), (5, c!(b"controlENQ")), (4, c!(b"controlEOT")), (27, c!(b"controlESC")),
                (23, c!(b"controlETB")), (3, c!(b"controlETX")), (12, c!(b"controlFF")), (28, c!(b"controlFS")),
                (29, c!(b"controlGS")), (9, c!(b"controlHT")), (10, c!(b"controlLF")), (21, c!(b"controlNAK")),
                (30, c!(b"controlRS")), (15, c!(b"controlSI")), (14, c!(b"controlSO")), (2, c!(b"controlSOT")),
                (1, c!(b"controlSTX")), (26, c!(b"controlSUB")), (22, c!(b"controlSYN")), (31, c!(b"controlUS")),
                (11, c!(b"controlVT")), (169, c!(b"copyright")), (169, c!(b"copyrightsans")),
                (169, c!(b"copyrightserif")), (12300, c!(b"cornerbracketleft")),
                (65378, c!(b"cornerbracketlefthalfwidth")), (65089, c!(b"cornerbracketleftvertical")),
                (12301, c!(b"cornerbracketright")), (65379, c!(b"cornerbracketrighthalfwidth")),
                (65090, c!(b"cornerbracketrightvertical")), (13183, c!(b"corporationsquare")),
                (13255, c!(b"cosquare")), (13254, c!(b"coverkgsquare")), (9374, c!(b"cparen")),
                (8354, c!(b"cruzeiro")), (663, c!(b"cstretched")), (8911, c!(b"curlyand")), (8910, c!(b"curlyor")),
                (164, c!(b"currency")), (63185, c!(b"cyrBreve")), (63186, c!(b"cyrFlex")), (63188, c!(b"cyrbreve")),
                (63189, c!(b"cyrflex")), (100, c!(b"d")), (1380, c!(b"daarmenian")), (2470, c!(b"dabengali")),
                (1590, c!(b"dadarabic")), (2342, c!(b"dadeva")), (65214, c!(b"dadfinalarabic")),
                (65215, c!(b"dadinitialarabic")), (65216, c!(b"dadmedialarabic")), (1468, c!(b"dagesh")),
                (1468, c!(b"dageshhebrew")), (8224, c!(b"dagger")), (8225, c!(b"daggerdbl")),
                (2726, c!(b"dagujarati")), (2598, c!(b"dagurmukhi")), (12384, c!(b"dahiragana")),
                (12480, c!(b"dakatakana")), (1583, c!(b"dalarabic")), (1491, c!(b"dalet")),
                (64307, c!(b"daletdagesh")), (64307, c!(b"daletdageshhebrew")), (1491, c!(b"dalethebrew")),
                (65194, c!(b"dalfinalarabic")), (1615, c!(b"dammaarabic")), (1615, c!(b"dammalowarabic")),
                (1612, c!(b"dammatanaltonearabic")), (1612, c!(b"dammatanarabic")), (2404, c!(b"danda")),
                (1447, c!(b"dargahebrew")), (1447, c!(b"dargalefthebrew")), (1157, c!(b"dasiapneumatacyrilliccmb")),
                (63187, c!(b"dblGrave")), (12298, c!(b"dblanglebracketleft")),
                (65085, c!(b"dblanglebracketleftvertical")), (12299, c!(b"dblanglebracketright")),
                (65086, c!(b"dblanglebracketrightvertical")), (811, c!(b"dblarchinvertedbelowcmb")),
                (8660, c!(b"dblarrowleft")), (8658, c!(b"dblarrowright")), (2405, c!(b"dbldanda")),
                (63190, c!(b"dblgrave")), (783, c!(b"dblgravecmb")), (8748, c!(b"dblintegral")),
                (8215, c!(b"dbllowline")), (819, c!(b"dbllowlinecmb")), (831, c!(b"dbloverlinecmb")),
                (698, c!(b"dblprimemod")), (8214, c!(b"dblverticalbar")), (782, c!(b"dblverticallineabovecmb")),
                (12553, c!(b"dbopomofo")), (13256, c!(b"dbsquare")), (271, c!(b"dcaron")), (7697, c!(b"dcedilla")),
                (9427, c!(b"dcircle")), (7699, c!(b"dcircumflexbelow")), (273, c!(b"dcroat")),
                (2465, c!(b"ddabengali")), (2337, c!(b"ddadeva")), (2721, c!(b"ddagujarati")),
                (2593, c!(b"ddagurmukhi")), (1672, c!(b"ddalarabic")), (64393, c!(b"ddalfinalarabic")),
                (2396, c!(b"dddhadeva")), (2466, c!(b"ddhabengali")), (2338, c!(b"ddhadeva")),
                (2722, c!(b"ddhagujarati")), (2594, c!(b"ddhagurmukhi")), (7691, c!(b"ddotaccent")),
                (7693, c!(b"ddotbelow")), (1643, c!(b"decimalseparatorarabic")),
                (1643, c!(b"decimalseparatorpersian")), (1076, c!(b"decyrillic")), (176, c!(b"degree")),
                (1453, c!(b"dehihebrew")), (12391, c!(b"dehiragana")), (1007, c!(b"deicoptic")),
                (12487, c!(b"dekatakana")), (9003, c!(b"deleteleft")), (8998, c!(b"deleteright")),
                (948, c!(b"delta")), (397, c!(b"deltaturned")), (2552, c!(b"denominatorminusonenumeratorbengali")),
                (676, c!(b"dezh")), (2471, c!(b"dhabengali")), (2343, c!(b"dhadeva")), (2727, c!(b"dhagujarati")),
                (2599, c!(b"dhagurmukhi")), (599, c!(b"dhook")), (901, c!(b"dialytikatonos")),
                (836, c!(b"dialytikatonoscmb")), (9830, c!(b"diamond")), (9826, c!(b"diamondsuitwhite")),
                (168, c!(b"dieresis")), (63191, c!(b"dieresisacute")), (804, c!(b"dieresisbelowcmb")),
                (776, c!(b"dieresiscmb")), (63192, c!(b"dieresisgrave")), (901, c!(b"dieresistonos")),
                (12386, c!(b"dihiragana")), (12482, c!(b"dikatakana")), (12291, c!(b"dittomark")),
                (247, c!(b"divide")), (8739, c!(b"divides")), (8725, c!(b"divisionslash")),
                (1106, c!(b"djecyrillic")), (9619, c!(b"dkshade")), (7695, c!(b"dlinebelow")),
                (13207, c!(b"dlsquare")), (273, c!(b"dmacron")), (65348, c!(b"dmonospace")), (9604, c!(b"dnblock")),
                (3598, c!(b"dochadathai")), (3604, c!(b"dodekthai")), (12393, c!(b"dohiragana")),
                (12489, c!(b"dokatakana")), (36, c!(b"dollar")), (63203, c!(b"dollarinferior")),
                (65284, c!(b"dollarmonospace")), (63268, c!(b"dollaroldstyle")), (65129, c!(b"dollarsmall")),
                (63204, c!(b"dollarsuperior")), (8363, c!(b"dong")), (13094, c!(b"dorusquare")),
                (729, c!(b"dotaccent")), (775, c!(b"dotaccentcmb")), (803, c!(b"dotbelowcmb")),
                (803, c!(b"dotbelowcomb")), (12539, c!(b"dotkatakana")), (305, c!(b"dotlessi")),
                (63166, c!(b"dotlessj")), (644, c!(b"dotlessjstrokehook")), (8901, c!(b"dotmath")),
                (9676, c!(b"dottedcircle")), (64287, c!(b"doubleyodpatah")), (64287, c!(b"doubleyodpatahhebrew")),
                (798, c!(b"downtackbelowcmb")), (725, c!(b"downtackmod")), (9375, c!(b"dparen")),
                (63211, c!(b"dsuperior")), (598, c!(b"dtail")), (396, c!(b"dtopbar")), (12389, c!(b"duhiragana")),
                (12485, c!(b"dukatakana")), (499, c!(b"dz")), (675, c!(b"dzaltone")), (454, c!(b"dzcaron")),
                (677, c!(b"dzcurl")), (1249, c!(b"dzeabkhasiancyrillic")), (1109, c!(b"dzecyrillic")),
                (1119, c!(b"dzhecyrillic")), (101, c!(b"e")), (233, c!(b"eacute")), (9793, c!(b"earth")),
                (2447, c!(b"ebengali")), (12572, c!(b"ebopomofo")), (277, c!(b"ebreve")), (2317, c!(b"ecandradeva")),
                (2701, c!(b"ecandragujarati")), (2373, c!(b"ecandravowelsigndeva")),
                (2757, c!(b"ecandravowelsigngujarati")), (283, c!(b"ecaron")), (7709, c!(b"ecedillabreve")),
                (1381, c!(b"echarmenian")), (1415, c!(b"echyiwnarmenian")), (9428, c!(b"ecircle")),
                (234, c!(b"ecircumflex")), (7871, c!(b"ecircumflexacute")), (7705, c!(b"ecircumflexbelow")),
                (7879, c!(b"ecircumflexdotbelow")), (7873, c!(b"ecircumflexgrave")),
                (7875, c!(b"ecircumflexhookabove")), (7877, c!(b"ecircumflextilde")), (1108, c!(b"ecyrillic")),
                (517, c!(b"edblgrave")), (2319, c!(b"edeva")), (235, c!(b"edieresis")), (279, c!(b"edot")),
                (279, c!(b"edotaccent")), (7865, c!(b"edotbelow")), (2575, c!(b"eegurmukhi")),
                (2631, c!(b"eematragurmukhi")), (1092, c!(b"efcyrillic")), (232, c!(b"egrave")),
                (2703, c!(b"egujarati")), (1383, c!(b"eharmenian")), (12573, c!(b"ehbopomofo")),
                (12360, c!(b"ehiragana")), (7867, c!(b"ehookabove")), (12575, c!(b"eibopomofo")), (56, c!(b"eight")),
                (1640, c!(b"eightarabic")), (2542, c!(b"eightbengali")), (9319, c!(b"eightcircle")),
                (10129, c!(b"eightcircleinversesansserif")), (2414, c!(b"eightdeva")), (9329, c!(b"eighteencircle")),
                (9349, c!(b"eighteenparen")), (9369, c!(b"eighteenperiod")), (2798, c!(b"eightgujarati")),
                (2670, c!(b"eightgurmukhi")), (1640, c!(b"eighthackarabic")), (12328, c!(b"eighthangzhou")),
                (9835, c!(b"eighthnotebeamed")), (12839, c!(b"eightideographicparen")), (8328, c!(b"eightinferior")),
                (65304, c!(b"eightmonospace")), (63288, c!(b"eightoldstyle")), (9339, c!(b"eightparen")),
                (9359, c!(b"eightperiod")), (1784, c!(b"eightpersian")), (8567, c!(b"eightroman")),
                (8312, c!(b"eightsuperior")), (3672, c!(b"eightthai")), (519, c!(b"einvertedbreve")),
                (1125, c!(b"eiotifiedcyrillic")), (12456, c!(b"ekatakana")), (65396, c!(b"ekatakanahalfwidth")),
                (2676, c!(b"ekonkargurmukhi")), (12628, c!(b"ekorean")), (1083, c!(b"elcyrillic")),
                (8712, c!(b"element")), (9322, c!(b"elevencircle")), (9342, c!(b"elevenparen")),
                (9362, c!(b"elevenperiod")), (8570, c!(b"elevenroman")), (8230, c!(b"ellipsis")),
                (8942, c!(b"ellipsisvertical")), (275, c!(b"emacron")), (7703, c!(b"emacronacute")),
                (7701, c!(b"emacrongrave")), (1084, c!(b"emcyrillic")), (8212, c!(b"emdash")),
                (65073, c!(b"emdashvertical")), (65349, c!(b"emonospace")), (1371, c!(b"emphasismarkarmenian")),
                (8709, c!(b"emptyset")), (12579, c!(b"enbopomofo")), (1085, c!(b"encyrillic")),
                (8211, c!(b"endash")), (65074, c!(b"endashvertical")), (1187, c!(b"endescendercyrillic")),
                (331, c!(b"eng")), (12581, c!(b"engbopomofo")), (1189, c!(b"enghecyrillic")),
                (1224, c!(b"enhookcyrillic")), (8194, c!(b"enspace")), (281, c!(b"eogonek")),
                (12627, c!(b"eokorean")), (603, c!(b"eopen")), (666, c!(b"eopenclosed")),
                (604, c!(b"eopenreversed")), (606, c!(b"eopenreversedclosed")), (605, c!(b"eopenreversedhook")),
                (9376, c!(b"eparen")), (949, c!(b"epsilon")), (941, c!(b"epsilontonos")), (61, c!(b"equal")),
                (65309, c!(b"equalmonospace")), (65126, c!(b"equalsmall")), (8316, c!(b"equalsuperior")),
                (8801, c!(b"equivalence")), (12582, c!(b"erbopomofo")), (1088, c!(b"ercyrillic")),
                (600, c!(b"ereversed")), (1101, c!(b"ereversedcyrillic")), (1089, c!(b"escyrillic")),
                (1195, c!(b"esdescendercyrillic")), (643, c!(b"esh")), (646, c!(b"eshcurl")),
                (2318, c!(b"eshortdeva")), (2374, c!(b"eshortvowelsigndeva")), (426, c!(b"eshreversedloop")),
                (645, c!(b"eshsquatreversed")), (12359, c!(b"esmallhiragana")), (12455, c!(b"esmallkatakana")),
                (65386, c!(b"esmallkatakanahalfwidth")), (8494, c!(b"estimated")), (63212, c!(b"esuperior")),
                (951, c!(b"eta")), (1384, c!(b"etarmenian")), (942, c!(b"etatonos")), (240, c!(b"eth")),
                (7869, c!(b"etilde")), (7707, c!(b"etildebelow")), (1425, c!(b"etnahtafoukhhebrew")),
                (1425, c!(b"etnahtafoukhlefthebrew")), (1425, c!(b"etnahtahebrew")),
                (1425, c!(b"etnahtalefthebrew")), (477, c!(b"eturned")), (12641, c!(b"eukorean")),
                (8364, c!(b"euro")), (2503, c!(b"evowelsignbengali")), (2375, c!(b"evowelsigndeva")),
                (2759, c!(b"evowelsigngujarati")), (33, c!(b"exclam")), (1372, c!(b"exclamarmenian")),
                (8252, c!(b"exclamdbl")), (161, c!(b"exclamdown")), (63393, c!(b"exclamdownsmall")),
                (33, c!(b"exclamleft")), (65281, c!(b"exclammonospace")), (63265, c!(b"exclamsmall")),
                (8707, c!(b"existential")), (658, c!(b"ezh")), (495, c!(b"ezhcaron")), (659, c!(b"ezhcurl")),
                (441, c!(b"ezhreversed")), (442, c!(b"ezhtail")), (102, c!(b"f")), (2398, c!(b"fadeva")),
                (2654, c!(b"fagurmukhi")), (8457, c!(b"fahrenheit")), (1614, c!(b"fathaarabic")),
                (1614, c!(b"fathalowarabic")), (1611, c!(b"fathatanarabic")), (12552, c!(b"fbopomofo")),
                (9429, c!(b"fcircle")), (7711, c!(b"fdotaccent")), (1601, c!(b"feharabic")),
                (1414, c!(b"feharmenian")), (65234, c!(b"fehfinalarabic")), (65235, c!(b"fehinitialarabic")),
                (65236, c!(b"fehmedialarabic")), (997, c!(b"feicoptic")), (9792, c!(b"female")), (64256, c!(b"ff")),
                (64259, c!(b"ffi")), (64260, c!(b"ffl")), (64257, c!(b"fi")), (9326, c!(b"fifteencircle")),
                (9346, c!(b"fifteenparen")), (9366, c!(b"fifteenperiod")), (8210, c!(b"figuredash")),
                (9632, c!(b"filledbox")), (9644, c!(b"filledrect")), (1498, c!(b"finalkaf")),
                (64314, c!(b"finalkafdagesh")), (64314, c!(b"finalkafdageshhebrew")), (1498, c!(b"finalkafhebrew")),
                (1501, c!(b"finalmem")), (1501, c!(b"finalmemhebrew")), (1503, c!(b"finalnun")),
                (1503, c!(b"finalnunhebrew")), (1507, c!(b"finalpe")), (1507, c!(b"finalpehebrew")),
                (1509, c!(b"finaltsadi")), (1509, c!(b"finaltsadihebrew")), (713, c!(b"firsttonechinese")),
                (9673, c!(b"fisheye")), (1139, c!(b"fitacyrillic")), (53, c!(b"five")), (1637, c!(b"fivearabic")),
                (2539, c!(b"fivebengali")), (9316, c!(b"fivecircle")), (10126, c!(b"fivecircleinversesansserif")),
                (2411, c!(b"fivedeva")), (8541, c!(b"fiveeighths")), (2795, c!(b"fivegujarati")),
                (2667, c!(b"fivegurmukhi")), (1637, c!(b"fivehackarabic")), (12325, c!(b"fivehangzhou")),
                (12836, c!(b"fiveideographicparen")), (8325, c!(b"fiveinferior")), (65301, c!(b"fivemonospace")),
                (63285, c!(b"fiveoldstyle")), (9336, c!(b"fiveparen")), (9356, c!(b"fiveperiod")),
                (1781, c!(b"fivepersian")), (8564, c!(b"fiveroman")), (8309, c!(b"fivesuperior")),
                (3669, c!(b"fivethai")), (64258, c!(b"fl")), (402, c!(b"florin")), (65350, c!(b"fmonospace")),
                (13209, c!(b"fmsquare")), (3615, c!(b"fofanthai")), (3613, c!(b"fofathai")),
                (3663, c!(b"fongmanthai")), (8704, c!(b"forall")), (52, c!(b"four")), (1636, c!(b"fourarabic")),
                (2538, c!(b"fourbengali")), (9315, c!(b"fourcircle")), (10125, c!(b"fourcircleinversesansserif")),
                (2410, c!(b"fourdeva")), (2794, c!(b"fourgujarati")), (2666, c!(b"fourgurmukhi")),
                (1636, c!(b"fourhackarabic")), (12324, c!(b"fourhangzhou")), (12835, c!(b"fourideographicparen")),
                (8324, c!(b"fourinferior")), (65300, c!(b"fourmonospace")), (2551, c!(b"fournumeratorbengali")),
                (63284, c!(b"fouroldstyle")), (9335, c!(b"fourparen")), (9355, c!(b"fourperiod")),
                (1780, c!(b"fourpersian")), (8563, c!(b"fourroman")), (8308, c!(b"foursuperior")),
                (9325, c!(b"fourteencircle")), (9345, c!(b"fourteenparen")), (9365, c!(b"fourteenperiod")),
                (3668, c!(b"fourthai")), (715, c!(b"fourthtonechinese")), (9377, c!(b"fparen")),
                (8260, c!(b"fraction")), (8355, c!(b"franc")), (103, c!(b"g")), (2455, c!(b"gabengali")),
                (501, c!(b"gacute")), (2327, c!(b"gadeva")), (1711, c!(b"gafarabic")),
                (64403, c!(b"gaffinalarabic")), (64404, c!(b"gafinitialarabic")), (64405, c!(b"gafmedialarabic")),
                (2711, c!(b"gagujarati")), (2583, c!(b"gagurmukhi")), (12364, c!(b"gahiragana")),
                (12460, c!(b"gakatakana")), (947, c!(b"gamma")), (611, c!(b"gammalatinsmall")),
                (736, c!(b"gammasuperior")), (1003, c!(b"gangiacoptic")), (12557, c!(b"gbopomofo")),
                (287, c!(b"gbreve")), (487, c!(b"gcaron")), (291, c!(b"gcedilla")), (9430, c!(b"gcircle")),
                (285, c!(b"gcircumflex")), (291, c!(b"gcommaaccent")), (289, c!(b"gdot")), (289, c!(b"gdotaccent")),
                (1075, c!(b"gecyrillic")), (12370, c!(b"gehiragana")), (12466, c!(b"gekatakana")),
                (8785, c!(b"geometricallyequal")), (1436, c!(b"gereshaccenthebrew")), (1523, c!(b"gereshhebrew")),
                (1437, c!(b"gereshmuqdamhebrew")), (223, c!(b"germandbls")), (1438, c!(b"gershayimaccenthebrew")),
                (1524, c!(b"gershayimhebrew")), (12307, c!(b"getamark")), (2456, c!(b"ghabengali")),
                (1394, c!(b"ghadarmenian")), (2328, c!(b"ghadeva")), (2712, c!(b"ghagujarati")),
                (2584, c!(b"ghagurmukhi")), (1594, c!(b"ghainarabic")), (65230, c!(b"ghainfinalarabic")),
                (65231, c!(b"ghaininitialarabic")), (65232, c!(b"ghainmedialarabic")),
                (1173, c!(b"ghemiddlehookcyrillic")), (1171, c!(b"ghestrokecyrillic")),
                (1169, c!(b"gheupturncyrillic")), (2394, c!(b"ghhadeva")), (2650, c!(b"ghhagurmukhi")),
                (608, c!(b"ghook")), (13203, c!(b"ghzsquare")), (12366, c!(b"gihiragana")),
                (12462, c!(b"gikatakana")), (1379, c!(b"gimarmenian")), (1490, c!(b"gimel")),
                (64306, c!(b"gimeldagesh")), (64306, c!(b"gimeldageshhebrew")), (1490, c!(b"gimelhebrew")),
                (1107, c!(b"gjecyrillic")), (446, c!(b"glottalinvertedstroke")), (660, c!(b"glottalstop")),
                (662, c!(b"glottalstopinverted")), (704, c!(b"glottalstopmod")), (661, c!(b"glottalstopreversed")),
                (705, c!(b"glottalstopreversedmod")), (740, c!(b"glottalstopreversedsuperior")),
                (673, c!(b"glottalstopstroke")), (674, c!(b"glottalstopstrokereversed")), (7713, c!(b"gmacron")),
                (65351, c!(b"gmonospace")), (12372, c!(b"gohiragana")), (12468, c!(b"gokatakana")),
                (9378, c!(b"gparen")), (13228, c!(b"gpasquare")), (8711, c!(b"gradient")), (96, c!(b"grave")),
                (790, c!(b"gravebelowcmb")), (768, c!(b"gravecmb")), (768, c!(b"gravecomb")),
                (2387, c!(b"gravedeva")), (718, c!(b"gravelowmod")), (65344, c!(b"gravemonospace")),
                (832, c!(b"gravetonecmb")), (62, c!(b"greater")), (8805, c!(b"greaterequal")),
                (8923, c!(b"greaterequalorless")), (65310, c!(b"greatermonospace")),
                (8819, c!(b"greaterorequivalent")), (8823, c!(b"greaterorless")), (8807, c!(b"greateroverequal")),
                (65125, c!(b"greatersmall")), (609, c!(b"gscript")), (485, c!(b"gstroke")),
                (12368, c!(b"guhiragana")), (171, c!(b"guillemotleft")), (187, c!(b"guillemotright")),
                (8249, c!(b"guilsinglleft")), (8250, c!(b"guilsinglright")), (12464, c!(b"gukatakana")),
                (13080, c!(b"guramusquare")), (13257, c!(b"gysquare")), (104, c!(b"h")),
                (1193, c!(b"haabkhasiancyrillic")), (1729, c!(b"haaltonearabic")), (2489, c!(b"habengali")),
                (1203, c!(b"hadescendercyrillic")), (2361, c!(b"hadeva")), (2745, c!(b"hagujarati")),
                (2617, c!(b"hagurmukhi")), (1581, c!(b"haharabic")), (65186, c!(b"hahfinalarabic")),
                (65187, c!(b"hahinitialarabic")), (12399, c!(b"hahiragana")), (65188, c!(b"hahmedialarabic")),
                (13098, c!(b"haitusquare")), (12495, c!(b"hakatakana")), (65418, c!(b"hakatakanahalfwidth")),
                (2637, c!(b"halantgurmukhi")), (1569, c!(b"hamzaarabic")), (1569, c!(b"hamzalowarabic")),
                (12644, c!(b"hangulfiller")), (1098, c!(b"hardsigncyrillic")), (8636, c!(b"harpoonleftbarbup")),
                (8640, c!(b"harpoonrightbarbup")), (13258, c!(b"hasquare")), (1458, c!(b"hatafpatah")),
                (1458, c!(b"hatafpatah16")), (1458, c!(b"hatafpatah23")), (1458, c!(b"hatafpatah2f")),
                (1458, c!(b"hatafpatahhebrew")), (1458, c!(b"hatafpatahnarrowhebrew")),
                (1458, c!(b"hatafpatahquarterhebrew")), (1458, c!(b"hatafpatahwidehebrew")),
                (1459, c!(b"hatafqamats")), (1459, c!(b"hatafqamats1b")), (1459, c!(b"hatafqamats28")),
                (1459, c!(b"hatafqamats34")), (1459, c!(b"hatafqamatshebrew")),
                (1459, c!(b"hatafqamatsnarrowhebrew")), (1459, c!(b"hatafqamatsquarterhebrew")),
                (1459, c!(b"hatafqamatswidehebrew")), (1457, c!(b"hatafsegol")), (1457, c!(b"hatafsegol17")),
                (1457, c!(b"hatafsegol24")), (1457, c!(b"hatafsegol30")), (1457, c!(b"hatafsegolhebrew")),
                (1457, c!(b"hatafsegolnarrowhebrew")), (1457, c!(b"hatafsegolquarterhebrew")),
                (1457, c!(b"hatafsegolwidehebrew")), (295, c!(b"hbar")), (12559, c!(b"hbopomofo")),
                (7723, c!(b"hbrevebelow")), (7721, c!(b"hcedilla")), (9431, c!(b"hcircle")),
                (293, c!(b"hcircumflex")), (7719, c!(b"hdieresis")), (7715, c!(b"hdotaccent")),
                (7717, c!(b"hdotbelow")), (1492, c!(b"he")), (9829, c!(b"heart")), (9829, c!(b"heartsuitblack")),
                (9825, c!(b"heartsuitwhite")), (64308, c!(b"hedagesh")), (64308, c!(b"hedageshhebrew")),
                (1729, c!(b"hehaltonearabic")), (1607, c!(b"heharabic")), (1492, c!(b"hehebrew")),
                (64423, c!(b"hehfinalaltonearabic")), (65258, c!(b"hehfinalalttwoarabic")),
                (65258, c!(b"hehfinalarabic")), (64421, c!(b"hehhamzaabovefinalarabic")),
                (64420, c!(b"hehhamzaaboveisolatedarabic")), (64424, c!(b"hehinitialaltonearabic")),
                (65259, c!(b"hehinitialarabic")), (12408, c!(b"hehiragana")), (64425, c!(b"hehmedialaltonearabic")),
                (65260, c!(b"hehmedialarabic")), (13179, c!(b"heiseierasquare")), (12504, c!(b"hekatakana")),
                (65421, c!(b"hekatakanahalfwidth")), (13110, c!(b"hekutaarusquare")), (615, c!(b"henghook")),
                (13113, c!(b"herutusquare")), (1495, c!(b"het")), (1495, c!(b"hethebrew")), (614, c!(b"hhook")),
                (689, c!(b"hhooksuperior")), (12923, c!(b"hieuhacirclekorean")), (12827, c!(b"hieuhaparenkorean")),
                (12909, c!(b"hieuhcirclekorean")), (12622, c!(b"hieuhkorean")), (12813, c!(b"hieuhparenkorean")),
                (12402, c!(b"hihiragana")), (12498, c!(b"hikatakana")), (65419, c!(b"hikatakanahalfwidth")),
                (1460, c!(b"hiriq")), (1460, c!(b"hiriq14")), (1460, c!(b"hiriq21")), (1460, c!(b"hiriq2d")),
                (1460, c!(b"hiriqhebrew")), (1460, c!(b"hiriqnarrowhebrew")), (1460, c!(b"hiriqquarterhebrew")),
                (1460, c!(b"hiriqwidehebrew")), (7830, c!(b"hlinebelow")), (65352, c!(b"hmonospace")),
                (1392, c!(b"hoarmenian")), (3627, c!(b"hohipthai")), (12411, c!(b"hohiragana")),
                (12507, c!(b"hokatakana")), (65422, c!(b"hokatakanahalfwidth")), (1465, c!(b"holam")),
                (1465, c!(b"holam19")), (1465, c!(b"holam26")), (1465, c!(b"holam32")), (1465, c!(b"holamhebrew")),
                (1465, c!(b"holamnarrowhebrew")), (1465, c!(b"holamquarterhebrew")), (1465, c!(b"holamwidehebrew")),
                (3630, c!(b"honokhukthai")), (777, c!(b"hookabovecomb")), (777, c!(b"hookcmb")),
                (801, c!(b"hookpalatalizedbelowcmb")), (802, c!(b"hookretroflexbelowcmb")),
                (13122, c!(b"hoonsquare")), (1001, c!(b"horicoptic")), (8213, c!(b"horizontalbar")),
                (795, c!(b"horncmb")), (9832, c!(b"hotsprings")), (8962, c!(b"house")), (9379, c!(b"hparen")),
                (688, c!(b"hsuperior")), (613, c!(b"hturned")), (12405, c!(b"huhiragana")),
                (13107, c!(b"huiitosquare")), (12501, c!(b"hukatakana")), (65420, c!(b"hukatakanahalfwidth")),
                (733, c!(b"hungarumlaut")), (779, c!(b"hungarumlautcmb")), (405, c!(b"hv")), (45, c!(b"hyphen")),
                (63205, c!(b"hypheninferior")), (65293, c!(b"hyphenmonospace")), (65123, c!(b"hyphensmall")),
                (63206, c!(b"hyphensuperior")), (8208, c!(b"hyphentwo")), (105, c!(b"i")), (237, c!(b"iacute")),
                (1103, c!(b"iacyrillic")), (2439, c!(b"ibengali")), (12583, c!(b"ibopomofo")), (301, c!(b"ibreve")),
                (464, c!(b"icaron")), (9432, c!(b"icircle")), (238, c!(b"icircumflex")), (1110, c!(b"icyrillic")),
                (521, c!(b"idblgrave")), (12943, c!(b"ideographearthcircle")), (12939, c!(b"ideographfirecircle")),
                (12863, c!(b"ideographicallianceparen")), (12858, c!(b"ideographiccallparen")),
                (12965, c!(b"ideographiccentrecircle")), (12294, c!(b"ideographicclose")),
                (12289, c!(b"ideographiccomma")), (65380, c!(b"ideographiccommaleft")),
                (12855, c!(b"ideographiccongratulationparen")), (12963, c!(b"ideographiccorrectcircle")),
                (12847, c!(b"ideographicearthparen")), (12861, c!(b"ideographicenterpriseparen")),
                (12957, c!(b"ideographicexcellentcircle")), (12864, c!(b"ideographicfestivalparen")),
                (12950, c!(b"ideographicfinancialcircle")), (12854, c!(b"ideographicfinancialparen")),
                (12843, c!(b"ideographicfireparen")), (12850, c!(b"ideographichaveparen")),
                (12964, c!(b"ideographichighcircle")), (12293, c!(b"ideographiciterationmark")),
                (12952, c!(b"ideographiclaborcircle")), (12856, c!(b"ideographiclaborparen")),
                (12967, c!(b"ideographicleftcircle")), (12966, c!(b"ideographiclowcircle")),
                (12969, c!(b"ideographicmedicinecircle")), (12846, c!(b"ideographicmetalparen")),
                (12842, c!(b"ideographicmoonparen")), (12852, c!(b"ideographicnameparen")),
                (12290, c!(b"ideographicperiod")), (12958, c!(b"ideographicprintcircle")),
                (12867, c!(b"ideographicreachparen")), (12857, c!(b"ideographicrepresentparen")),
                (12862, c!(b"ideographicresourceparen")), (12968, c!(b"ideographicrightcircle")),
                (12953, c!(b"ideographicsecretcircle")), (12866, c!(b"ideographicselfparen")),
                (12851, c!(b"ideographicsocietyparen")), (12288, c!(b"ideographicspace")),
                (12853, c!(b"ideographicspecialparen")), (12849, c!(b"ideographicstockparen")),
                (12859, c!(b"ideographicstudyparen")), (12848, c!(b"ideographicsunparen")),
                (12860, c!(b"ideographicsuperviseparen")), (12844, c!(b"ideographicwaterparen")),
                (12845, c!(b"ideographicwoodparen")), (12295, c!(b"ideographiczero")),
                (12942, c!(b"ideographmetalcircle")), (12938, c!(b"ideographmooncircle")),
                (12948, c!(b"ideographnamecircle")), (12944, c!(b"ideographsuncircle")),
                (12940, c!(b"ideographwatercircle")), (12941, c!(b"ideographwoodcircle")), (2311, c!(b"ideva")),
                (239, c!(b"idieresis")), (7727, c!(b"idieresisacute")), (1253, c!(b"idieresiscyrillic")),
                (7883, c!(b"idotbelow")), (1239, c!(b"iebrevecyrillic")), (1077, c!(b"iecyrillic")),
                (12917, c!(b"ieungacirclekorean")), (12821, c!(b"ieungaparenkorean")),
                (12903, c!(b"ieungcirclekorean")), (12615, c!(b"ieungkorean")), (12807, c!(b"ieungparenkorean")),
                (236, c!(b"igrave")), (2695, c!(b"igujarati")), (2567, c!(b"igurmukhi")), (12356, c!(b"ihiragana")),
                (7881, c!(b"ihookabove")), (2440, c!(b"iibengali")), (1080, c!(b"iicyrillic")),
                (2312, c!(b"iideva")), (2696, c!(b"iigujarati")), (2568, c!(b"iigurmukhi")),
                (2624, c!(b"iimatragurmukhi")), (523, c!(b"iinvertedbreve")), (1081, c!(b"iishortcyrillic")),
                (2496, c!(b"iivowelsignbengali")), (2368, c!(b"iivowelsigndeva")),
                (2752, c!(b"iivowelsigngujarati")), (307, c!(b"ij")), (12452, c!(b"ikatakana")),
                (65394, c!(b"ikatakanahalfwidth")), (12643, c!(b"ikorean")), (732, c!(b"ilde")),
                (1452, c!(b"iluyhebrew")), (299, c!(b"imacron")), (1251, c!(b"imacroncyrillic")),
                (8787, c!(b"imageorapproximatelyequal")), (2623, c!(b"imatragurmukhi")), (65353, c!(b"imonospace")),
                (8710, c!(b"increment")), (8734, c!(b"infinity")), (1387, c!(b"iniarmenian")),
                (8747, c!(b"integral")), (8993, c!(b"integralbottom")), (8993, c!(b"integralbt")),
                (63733, c!(b"integralex")), (8992, c!(b"integraltop")), (8992, c!(b"integraltp")),
                (8745, c!(b"intersection")), (13061, c!(b"intisquare")), (9688, c!(b"invbullet")),
                (9689, c!(b"invcircle")), (9787, c!(b"invsmileface")), (1105, c!(b"iocyrillic")),
                (303, c!(b"iogonek")), (953, c!(b"iota")), (970, c!(b"iotadieresis")),
                (912, c!(b"iotadieresistonos")), (617, c!(b"iotalatin")), (943, c!(b"iotatonos")),
                (9380, c!(b"iparen")), (2674, c!(b"irigurmukhi")), (12355, c!(b"ismallhiragana")),
                (12451, c!(b"ismallkatakana")), (65384, c!(b"ismallkatakanahalfwidth")),
                (2554, c!(b"issharbengali")), (616, c!(b"istroke")), (63213, c!(b"isuperior")),
                (12445, c!(b"iterationhiragana")), (12541, c!(b"iterationkatakana")), (297, c!(b"itilde")),
                (7725, c!(b"itildebelow")), (12585, c!(b"iubopomofo")), (1102, c!(b"iucyrillic")),
                (2495, c!(b"ivowelsignbengali")), (2367, c!(b"ivowelsigndeva")), (2751, c!(b"ivowelsigngujarati")),
                (1141, c!(b"izhitsacyrillic")), (1143, c!(b"izhitsadblgravecyrillic")), (106, c!(b"j")),
                (1393, c!(b"jaarmenian")), (2460, c!(b"jabengali")), (2332, c!(b"jadeva")),
                (2716, c!(b"jagujarati")), (2588, c!(b"jagurmukhi")), (12560, c!(b"jbopomofo")),
                (496, c!(b"jcaron")), (9433, c!(b"jcircle")), (309, c!(b"jcircumflex")), (669, c!(b"jcrossedtail")),
                (607, c!(b"jdotlessstroke")), (1112, c!(b"jecyrillic")), (1580, c!(b"jeemarabic")),
                (65182, c!(b"jeemfinalarabic")), (65183, c!(b"jeeminitialarabic")), (65184, c!(b"jeemmedialarabic")),
                (1688, c!(b"jeharabic")), (64395, c!(b"jehfinalarabic")), (2461, c!(b"jhabengali")),
                (2333, c!(b"jhadeva")), (2717, c!(b"jhagujarati")), (2589, c!(b"jhagurmukhi")),
                (1403, c!(b"jheharmenian")), (12292, c!(b"jis")), (65354, c!(b"jmonospace")), (9381, c!(b"jparen")),
                (690, c!(b"jsuperior")), (107, c!(b"k")), (1185, c!(b"kabashkircyrillic")), (2453, c!(b"kabengali")),
                (7729, c!(b"kacute")), (1082, c!(b"kacyrillic")), (1179, c!(b"kadescendercyrillic")),
                (2325, c!(b"kadeva")), (1499, c!(b"kaf")), (1603, c!(b"kafarabic")), (64315, c!(b"kafdagesh")),
                (64315, c!(b"kafdageshhebrew")), (65242, c!(b"kaffinalarabic")), (1499, c!(b"kafhebrew")),
                (65243, c!(b"kafinitialarabic")), (65244, c!(b"kafmedialarabic")), (64333, c!(b"kafrafehebrew")),
                (2709, c!(b"kagujarati")), (2581, c!(b"kagurmukhi")), (12363, c!(b"kahiragana")),
                (1220, c!(b"kahookcyrillic")), (12459, c!(b"kakatakana")), (65398, c!(b"kakatakanahalfwidth")),
                (954, c!(b"kappa")), (1008, c!(b"kappasymbolgreek")), (12657, c!(b"kapyeounmieumkorean")),
                (12676, c!(b"kapyeounphieuphkorean")), (12664, c!(b"kapyeounpieupkorean")),
                (12665, c!(b"kapyeounssangpieupkorean")), (13069, c!(b"karoriisquare")),
                (1600, c!(b"kashidaautoarabic")), (1600, c!(b"kashidaautonosidebearingarabic")),
                (12533, c!(b"kasmallkatakana")), (13188, c!(b"kasquare")), (1616, c!(b"kasraarabic")),
                (1613, c!(b"kasratanarabic")), (1183, c!(b"kastrokecyrillic")),
                (65392, c!(b"katahiraprolongmarkhalfwidth")), (1181, c!(b"kaverticalstrokecyrillic")),
                (12558, c!(b"kbopomofo")), (13193, c!(b"kcalsquare")), (489, c!(b"kcaron")), (311, c!(b"kcedilla")),
                (9434, c!(b"kcircle")), (311, c!(b"kcommaaccent")), (7731, c!(b"kdotbelow")),
                (1412, c!(b"keharmenian")), (12369, c!(b"kehiragana")), (12465, c!(b"kekatakana")),
                (65401, c!(b"kekatakanahalfwidth")), (1391, c!(b"kenarmenian")), (12534, c!(b"kesmallkatakana")),
                (312, c!(b"kgreenlandic")), (2454, c!(b"khabengali")), (1093, c!(b"khacyrillic")),
                (2326, c!(b"khadeva")), (2710, c!(b"khagujarati")), (2582, c!(b"khagurmukhi")),
                (1582, c!(b"khaharabic")), (65190, c!(b"khahfinalarabic")), (65191, c!(b"khahinitialarabic")),
                (65192, c!(b"khahmedialarabic")), (999, c!(b"kheicoptic")), (2393, c!(b"khhadeva")),
                (2649, c!(b"khhagurmukhi")), (12920, c!(b"khieukhacirclekorean")),
                (12824, c!(b"khieukhaparenkorean")), (12906, c!(b"khieukhcirclekorean")),
                (12619, c!(b"khieukhkorean")), (12810, c!(b"khieukhparenkorean")), (3586, c!(b"khokhaithai")),
                (3589, c!(b"khokhonthai")), (3587, c!(b"khokhuatthai")), (3588, c!(b"khokhwaithai")),
                (3675, c!(b"khomutthai")), (409, c!(b"khook")), (3590, c!(b"khorakhangthai")),
                (13201, c!(b"khzsquare")), (12365, c!(b"kihiragana")), (12461, c!(b"kikatakana")),
                (65399, c!(b"kikatakanahalfwidth")), (13077, c!(b"kiroguramusquare")),
                (13078, c!(b"kiromeetorusquare")), (13076, c!(b"kirosquare")), (12910, c!(b"kiyeokacirclekorean")),
                (12814, c!(b"kiyeokaparenkorean")), (12896, c!(b"kiyeokcirclekorean")), (12593, c!(b"kiyeokkorean")),
                (12800, c!(b"kiyeokparenkorean")), (12595, c!(b"kiyeoksioskorean")), (1116, c!(b"kjecyrillic")),
                (7733, c!(b"klinebelow")), (13208, c!(b"klsquare")), (13222, c!(b"kmcubedsquare")),
                (65355, c!(b"kmonospace")), (13218, c!(b"kmsquaredsquare")), (12371, c!(b"kohiragana")),
                (13248, c!(b"kohmsquare")), (3585, c!(b"kokaithai")), (12467, c!(b"kokatakana")),
                (65402, c!(b"kokatakanahalfwidth")), (13086, c!(b"kooposquare")), (1153, c!(b"koppacyrillic")),
                (12927, c!(b"koreanstandardsymbol")), (835, c!(b"koroniscmb")), (9382, c!(b"kparen")),
                (13226, c!(b"kpasquare")), (1135, c!(b"ksicyrillic")), (13263, c!(b"ktsquare")),
                (670, c!(b"kturned")), (12367, c!(b"kuhiragana")), (12463, c!(b"kukatakana")),
                (65400, c!(b"kukatakanahalfwidth")), (13240, c!(b"kvsquare")), (13246, c!(b"kwsquare")),
                (108, c!(b"l")), (2482, c!(b"labengali")), (314, c!(b"lacute")), (2354, c!(b"ladeva")),
                (2738, c!(b"lagujarati")), (2610, c!(b"lagurmukhi")), (3653, c!(b"lakkhangyaothai")),
                (65276, c!(b"lamaleffinalarabic")), (65272, c!(b"lamalefhamzaabovefinalarabic")),
                (65271, c!(b"lamalefhamzaaboveisolatedarabic")), (65274, c!(b"lamalefhamzabelowfinalarabic")),
                (65273, c!(b"lamalefhamzabelowisolatedarabic")), (65275, c!(b"lamalefisolatedarabic")),
                (65270, c!(b"lamalefmaddaabovefinalarabic")), (65269, c!(b"lamalefmaddaaboveisolatedarabic")),
                (1604, c!(b"lamarabic")), (955, c!(b"lambda")), (411, c!(b"lambdastroke")), (1500, c!(b"lamed")),
                (64316, c!(b"lameddagesh")), (64316, c!(b"lameddageshhebrew")), (1500, c!(b"lamedhebrew")),
                (65246, c!(b"lamfinalarabic")), (64714, c!(b"lamhahinitialarabic")),
                (65247, c!(b"laminitialarabic")), (64713, c!(b"lamjeeminitialarabic")),
                (64715, c!(b"lamkhahinitialarabic")), (65010, c!(b"lamlamhehisolatedarabic")),
                (65248, c!(b"lammedialarabic")), (64904, c!(b"lammeemhahinitialarabic")),
                (64716, c!(b"lammeeminitialarabic")), (9711, c!(b"largecircle")), (410, c!(b"lbar")),
                (620, c!(b"lbelt")), (12556, c!(b"lbopomofo")), (318, c!(b"lcaron")), (316, c!(b"lcedilla")),
                (9435, c!(b"lcircle")), (7741, c!(b"lcircumflexbelow")), (316, c!(b"lcommaaccent")),
                (320, c!(b"ldot")), (320, c!(b"ldotaccent")), (7735, c!(b"ldotbelow")),
                (7737, c!(b"ldotbelowmacron")), (794, c!(b"leftangleabovecmb")), (792, c!(b"lefttackbelowcmb")),
                (60, c!(b"less")), (8804, c!(b"lessequal")), (8922, c!(b"lessequalorgreater")),
                (65308, c!(b"lessmonospace")), (8818, c!(b"lessorequivalent")), (8822, c!(b"lessorgreater")),
                (8806, c!(b"lessoverequal")), (65124, c!(b"lesssmall")), (622, c!(b"lezh")), (9612, c!(b"lfblock")),
                (621, c!(b"lhookretroflex")), (8356, c!(b"lira")), (1388, c!(b"liwnarmenian")), (457, c!(b"lj")),
                (1113, c!(b"ljecyrillic")), (63168, c!(b"ll")), (2355, c!(b"lladeva")), (2739, c!(b"llagujarati")),
                (7739, c!(b"llinebelow")), (2356, c!(b"llladeva")), (2529, c!(b"llvocalicbengali")),
                (2401, c!(b"llvocalicdeva")), (2531, c!(b"llvocalicvowelsignbengali")),
                (2403, c!(b"llvocalicvowelsigndeva")), (619, c!(b"lmiddletilde")), (65356, c!(b"lmonospace")),
                (13264, c!(b"lmsquare")), (3628, c!(b"lochulathai")), (8743, c!(b"logicaland")),
                (172, c!(b"logicalnot")), (8976, c!(b"logicalnotreversed")), (8744, c!(b"logicalor")),
                (3621, c!(b"lolingthai")), (383, c!(b"longs")), (65102, c!(b"lowlinecenterline")),
                (818, c!(b"lowlinecmb")), (65101, c!(b"lowlinedashed")), (9674, c!(b"lozenge")),
                (9383, c!(b"lparen")), (322, c!(b"lslash")), (8467, c!(b"lsquare")), (63214, c!(b"lsuperior")),
                (9617, c!(b"ltshade")), (3622, c!(b"luthai")), (2444, c!(b"lvocalicbengali")),
                (2316, c!(b"lvocalicdeva")), (2530, c!(b"lvocalicvowelsignbengali")),
                (2402, c!(b"lvocalicvowelsigndeva")), (13267, c!(b"lxsquare")), (109, c!(b"m")),
                (2478, c!(b"mabengali")), (175, c!(b"macron")), (817, c!(b"macronbelowcmb")),
                (772, c!(b"macroncmb")), (717, c!(b"macronlowmod")), (65507, c!(b"macronmonospace")),
                (7743, c!(b"macute")), (2350, c!(b"madeva")), (2734, c!(b"magujarati")), (2606, c!(b"magurmukhi")),
                (1444, c!(b"mahapakhhebrew")), (1444, c!(b"mahapakhlefthebrew")), (12414, c!(b"mahiragana")),
                (63637, c!(b"maichattawalowleftthai")), (63636, c!(b"maichattawalowrightthai")),
                (3659, c!(b"maichattawathai")), (63635, c!(b"maichattawaupperleftthai")),
                (63628, c!(b"maieklowleftthai")), (63627, c!(b"maieklowrightthai")), (3656, c!(b"maiekthai")),
                (63626, c!(b"maiekupperleftthai")), (63620, c!(b"maihanakatleftthai")),
                (3633, c!(b"maihanakatthai")), (63625, c!(b"maitaikhuleftthai")), (3655, c!(b"maitaikhuthai")),
                (63631, c!(b"maitholowleftthai")), (63630, c!(b"maitholowrightthai")), (3657, c!(b"maithothai")),
                (63629, c!(b"maithoupperleftthai")), (63634, c!(b"maitrilowleftthai")),
                (63633, c!(b"maitrilowrightthai")), (3658, c!(b"maitrithai")), (63632, c!(b"maitriupperleftthai")),
                (3654, c!(b"maiyamokthai")), (12510, c!(b"makatakana")), (65423, c!(b"makatakanahalfwidth")),
                (9794, c!(b"male")), (13127, c!(b"mansyonsquare")), (1470, c!(b"maqafhebrew")), (9794, c!(b"mars")),
                (1455, c!(b"masoracirclehebrew")), (13187, c!(b"masquare")), (12551, c!(b"mbopomofo")),
                (13268, c!(b"mbsquare")), (9436, c!(b"mcircle")), (13221, c!(b"mcubedsquare")),
                (7745, c!(b"mdotaccent")), (7747, c!(b"mdotbelow")), (1605, c!(b"meemarabic")),
                (65250, c!(b"meemfinalarabic")), (65251, c!(b"meeminitialarabic")), (65252, c!(b"meemmedialarabic")),
                (64721, c!(b"meemmeeminitialarabic")), (64584, c!(b"meemmeemisolatedarabic")),
                (13133, c!(b"meetorusquare")), (12417, c!(b"mehiragana")), (13182, c!(b"meizierasquare")),
                (12513, c!(b"mekatakana")), (65426, c!(b"mekatakanahalfwidth")), (1502, c!(b"mem")),
                (64318, c!(b"memdagesh")), (64318, c!(b"memdageshhebrew")), (1502, c!(b"memhebrew")),
                (1396, c!(b"menarmenian")), (1445, c!(b"merkhahebrew")), (1446, c!(b"merkhakefulahebrew")),
                (1446, c!(b"merkhakefulalefthebrew")), (1445, c!(b"merkhalefthebrew")), (625, c!(b"mhook")),
                (13202, c!(b"mhzsquare")), (65381, c!(b"middledotkatakanahalfwidth")), (183, c!(b"middot")),
                (12914, c!(b"mieumacirclekorean")), (12818, c!(b"mieumaparenkorean")),
                (12900, c!(b"mieumcirclekorean")), (12609, c!(b"mieumkorean")), (12656, c!(b"mieumpansioskorean")),
                (12804, c!(b"mieumparenkorean")), (12654, c!(b"mieumpieupkorean")), (12655, c!(b"mieumsioskorean")),
                (12415, c!(b"mihiragana")), (12511, c!(b"mikatakana")), (65424, c!(b"mikatakanahalfwidth")),
                (8722, c!(b"minus")), (800, c!(b"minusbelowcmb")), (8854, c!(b"minuscircle")),
                (727, c!(b"minusmod")), (8723, c!(b"minusplus")), (8242, c!(b"minute")),
                (13130, c!(b"miribaarusquare")), (13129, c!(b"mirisquare")), (624, c!(b"mlonglegturned")),
                (13206, c!(b"mlsquare")), (13219, c!(b"mmcubedsquare")), (65357, c!(b"mmonospace")),
                (13215, c!(b"mmsquaredsquare")), (12418, c!(b"mohiragana")), (13249, c!(b"mohmsquare")),
                (12514, c!(b"mokatakana")), (65427, c!(b"mokatakanahalfwidth")), (13270, c!(b"molsquare")),
                (3617, c!(b"momathai")), (13223, c!(b"moverssquare")), (13224, c!(b"moverssquaredsquare")),
                (9384, c!(b"mparen")), (13227, c!(b"mpasquare")), (13235, c!(b"mssquare")),
                (63215, c!(b"msuperior")), (623, c!(b"mturned")), (181, c!(b"mu")), (181, c!(b"mu1")),
                (13186, c!(b"muasquare")), (8811, c!(b"muchgreater")), (8810, c!(b"muchless")),
                (13196, c!(b"mufsquare")), (956, c!(b"mugreek")), (13197, c!(b"mugsquare")),
                (12416, c!(b"muhiragana")), (12512, c!(b"mukatakana")), (65425, c!(b"mukatakanahalfwidth")),
                (13205, c!(b"mulsquare")), (215, c!(b"multiply")), (13211, c!(b"mumsquare")),
                (1443, c!(b"munahhebrew")), (1443, c!(b"munahlefthebrew")), (9834, c!(b"musicalnote")),
                (9835, c!(b"musicalnotedbl")), (9837, c!(b"musicflatsign")), (9839, c!(b"musicsharpsign")),
                (13234, c!(b"mussquare")), (13238, c!(b"muvsquare")), (13244, c!(b"muwsquare")),
                (13241, c!(b"mvmegasquare")), (13239, c!(b"mvsquare")), (13247, c!(b"mwmegasquare")),
                (13245, c!(b"mwsquare")), (110, c!(b"n")), (2472, c!(b"nabengali")), (8711, c!(b"nabla")),
                (324, c!(b"nacute")), (2344, c!(b"nadeva")), (2728, c!(b"nagujarati")), (2600, c!(b"nagurmukhi")),
                (12394, c!(b"nahiragana")), (12490, c!(b"nakatakana")), (65413, c!(b"nakatakanahalfwidth")),
                (329, c!(b"napostrophe")), (13185, c!(b"nasquare")), (12555, c!(b"nbopomofo")),
                (160, c!(b"nbspace")), (328, c!(b"ncaron")), (326, c!(b"ncedilla")), (9437, c!(b"ncircle")),
                (7755, c!(b"ncircumflexbelow")), (326, c!(b"ncommaaccent")), (7749, c!(b"ndotaccent")),
                (7751, c!(b"ndotbelow")), (12397, c!(b"nehiragana")), (12493, c!(b"nekatakana")),
                (65416, c!(b"nekatakanahalfwidth")), (8362, c!(b"newsheqelsign")), (13195, c!(b"nfsquare")),
                (2457, c!(b"ngabengali")), (2329, c!(b"ngadeva")), (2713, c!(b"ngagujarati")),
                (2585, c!(b"ngagurmukhi")), (3591, c!(b"ngonguthai")), (12435, c!(b"nhiragana")),
                (626, c!(b"nhookleft")), (627, c!(b"nhookretroflex")), (12911, c!(b"nieunacirclekorean")),
                (12815, c!(b"nieunaparenkorean")), (12597, c!(b"nieuncieuckorean")),
                (12897, c!(b"nieuncirclekorean")), (12598, c!(b"nieunhieuhkorean")), (12596, c!(b"nieunkorean")),
                (12648, c!(b"nieunpansioskorean")), (12801, c!(b"nieunparenkorean")),
                (12647, c!(b"nieunsioskorean")), (12646, c!(b"nieuntikeutkorean")), (12395, c!(b"nihiragana")),
                (12491, c!(b"nikatakana")), (65414, c!(b"nikatakanahalfwidth")), (63641, c!(b"nikhahitleftthai")),
                (3661, c!(b"nikhahitthai")), (57, c!(b"nine")), (1641, c!(b"ninearabic")),
                (2543, c!(b"ninebengali")), (9320, c!(b"ninecircle")), (10130, c!(b"ninecircleinversesansserif")),
                (2415, c!(b"ninedeva")), (2799, c!(b"ninegujarati")), (2671, c!(b"ninegurmukhi")),
                (1641, c!(b"ninehackarabic")), (12329, c!(b"ninehangzhou")), (12840, c!(b"nineideographicparen")),
                (8329, c!(b"nineinferior")), (65305, c!(b"ninemonospace")), (63289, c!(b"nineoldstyle")),
                (9340, c!(b"nineparen")), (9360, c!(b"nineperiod")), (1785, c!(b"ninepersian")),
                (8568, c!(b"nineroman")), (8313, c!(b"ninesuperior")), (9330, c!(b"nineteencircle")),
                (9350, c!(b"nineteenparen")), (9370, c!(b"nineteenperiod")), (3673, c!(b"ninethai")),
                (460, c!(b"nj")), (1114, c!(b"njecyrillic")), (12531, c!(b"nkatakana")),
                (65437, c!(b"nkatakanahalfwidth")), (414, c!(b"nlegrightlong")), (7753, c!(b"nlinebelow")),
                (65358, c!(b"nmonospace")), (13210, c!(b"nmsquare")), (2467, c!(b"nnabengali")),
                (2339, c!(b"nnadeva")), (2723, c!(b"nnagujarati")), (2595, c!(b"nnagurmukhi")),
                (2345, c!(b"nnnadeva")), (12398, c!(b"nohiragana")), (12494, c!(b"nokatakana")),
                (65417, c!(b"nokatakanahalfwidth")), (160, c!(b"nonbreakingspace")), (160, c!(b"nobreakspace")),
                (3603, c!(b"nonenthai")), (3609, c!(b"nonuthai")), (1606, c!(b"noonarabic")),
                (65254, c!(b"noonfinalarabic")), (1722, c!(b"noonghunnaarabic")),
                (64415, c!(b"noonghunnafinalarabic")), (65255, c!(b"nooninitialarabic")),
                (64722, c!(b"noonjeeminitialarabic")), (64587, c!(b"noonjeemisolatedarabic")),
                (65256, c!(b"noonmedialarabic")), (64725, c!(b"noonmeeminitialarabic")),
                (64590, c!(b"noonmeemisolatedarabic")), (64653, c!(b"noonnoonfinalarabic")),
                (8716, c!(b"notcontains")), (8713, c!(b"notelement")), (8713, c!(b"notelementof")),
                (8800, c!(b"notequal")), (8815, c!(b"notgreater")), (8817, c!(b"notgreaternorequal")),
                (8825, c!(b"notgreaternorless")), (8802, c!(b"notidentical")), (8814, c!(b"notless")),
                (8816, c!(b"notlessnorequal")), (8742, c!(b"notparallel")), (8832, c!(b"notprecedes")),
                (8836, c!(b"notsubset")), (8833, c!(b"notsucceeds")), (8837, c!(b"notsuperset")),
                (1398, c!(b"nowarmenian")), (9385, c!(b"nparen")), (13233, c!(b"nssquare")),
                (8319, c!(b"nsuperior")), (241, c!(b"ntilde")), (957, c!(b"nu")), (12396, c!(b"nuhiragana")),
                (12492, c!(b"nukatakana")), (65415, c!(b"nukatakanahalfwidth")), (2492, c!(b"nuktabengali")),
                (2364, c!(b"nuktadeva")), (2748, c!(b"nuktagujarati")), (2620, c!(b"nuktagurmukhi")),
                (35, c!(b"numbersign")), (65283, c!(b"numbersignmonospace")), (65119, c!(b"numbersignsmall")),
                (884, c!(b"numeralsigngreek")), (885, c!(b"numeralsignlowergreek")), (8470, c!(b"numero")),
                (1504, c!(b"nun")), (64320, c!(b"nundagesh")), (64320, c!(b"nundageshhebrew")),
                (1504, c!(b"nunhebrew")), (13237, c!(b"nvsquare")), (13243, c!(b"nwsquare")),
                (2462, c!(b"nyabengali")), (2334, c!(b"nyadeva")), (2718, c!(b"nyagujarati")),
                (2590, c!(b"nyagurmukhi")), (111, c!(b"o")), (243, c!(b"oacute")), (3629, c!(b"oangthai")),
                (629, c!(b"obarred")), (1257, c!(b"obarredcyrillic")), (1259, c!(b"obarreddieresiscyrillic")),
                (2451, c!(b"obengali")), (12571, c!(b"obopomofo")), (335, c!(b"obreve")), (2321, c!(b"ocandradeva")),
                (2705, c!(b"ocandragujarati")), (2377, c!(b"ocandravowelsigndeva")),
                (2761, c!(b"ocandravowelsigngujarati")), (466, c!(b"ocaron")), (9438, c!(b"ocircle")),
                (244, c!(b"ocircumflex")), (7889, c!(b"ocircumflexacute")), (7897, c!(b"ocircumflexdotbelow")),
                (7891, c!(b"ocircumflexgrave")), (7893, c!(b"ocircumflexhookabove")),
                (7895, c!(b"ocircumflextilde")), (1086, c!(b"ocyrillic")), (337, c!(b"odblacute")),
                (525, c!(b"odblgrave")), (2323, c!(b"odeva")), (246, c!(b"odieresis")),
                (1255, c!(b"odieresiscyrillic")), (7885, c!(b"odotbelow")), (339, c!(b"oe")),
                (12634, c!(b"oekorean")), (731, c!(b"ogonek")), (808, c!(b"ogonekcmb")), (242, c!(b"ograve")),
                (2707, c!(b"ogujarati")), (1413, c!(b"oharmenian")), (12362, c!(b"ohiragana")),
                (7887, c!(b"ohookabove")), (417, c!(b"ohorn")), (7899, c!(b"ohornacute")),
                (7907, c!(b"ohorndotbelow")), (7901, c!(b"ohorngrave")), (7903, c!(b"ohornhookabove")),
                (7905, c!(b"ohorntilde")), (337, c!(b"ohungarumlaut")), (419, c!(b"oi")),
                (527, c!(b"oinvertedbreve")), (12458, c!(b"okatakana")), (65397, c!(b"okatakanahalfwidth")),
                (12631, c!(b"okorean")), (1451, c!(b"olehebrew")), (333, c!(b"omacron")),
                (7763, c!(b"omacronacute")), (7761, c!(b"omacrongrave")), (2384, c!(b"omdeva")), (969, c!(b"omega")),
                (982, c!(b"omega1")), (1121, c!(b"omegacyrillic")), (631, c!(b"omegalatinclosed")),
                (1147, c!(b"omegaroundcyrillic")), (1149, c!(b"omegatitlocyrillic")), (974, c!(b"omegatonos")),
                (2768, c!(b"omgujarati")), (959, c!(b"omicron")), (972, c!(b"omicrontonos")),
                (65359, c!(b"omonospace")), (49, c!(b"one")), (1633, c!(b"onearabic")), (2535, c!(b"onebengali")),
                (9312, c!(b"onecircle")), (10122, c!(b"onecircleinversesansserif")), (2407, c!(b"onedeva")),
                (8228, c!(b"onedotenleader")), (8539, c!(b"oneeighth")), (63196, c!(b"onefitted")),
                (2791, c!(b"onegujarati")), (2663, c!(b"onegurmukhi")), (1633, c!(b"onehackarabic")),
                (189, c!(b"onehalf")), (12321, c!(b"onehangzhou")), (12832, c!(b"oneideographicparen")),
                (8321, c!(b"oneinferior")), (65297, c!(b"onemonospace")), (2548, c!(b"onenumeratorbengali")),
                (63281, c!(b"oneoldstyle")), (9332, c!(b"oneparen")), (9352, c!(b"oneperiod")),
                (1777, c!(b"onepersian")), (188, c!(b"onequarter")), (8560, c!(b"oneroman")),
                (185, c!(b"onesuperior")), (3665, c!(b"onethai")), (8531, c!(b"onethird")), (491, c!(b"oogonek")),
                (493, c!(b"oogonekmacron")), (2579, c!(b"oogurmukhi")), (2635, c!(b"oomatragurmukhi")),
                (596, c!(b"oopen")), (9386, c!(b"oparen")), (9702, c!(b"openbullet")), (8997, c!(b"option")),
                (170, c!(b"ordfeminine")), (186, c!(b"ordmasculine")), (8735, c!(b"orthogonal")),
                (2322, c!(b"oshortdeva")), (2378, c!(b"oshortvowelsigndeva")), (248, c!(b"oslash")),
                (511, c!(b"oslashacute")), (12361, c!(b"osmallhiragana")), (12457, c!(b"osmallkatakana")),
                (65387, c!(b"osmallkatakanahalfwidth")), (511, c!(b"ostrokeacute")), (63216, c!(b"osuperior")),
                (1151, c!(b"otcyrillic")), (245, c!(b"otilde")), (7757, c!(b"otildeacute")),
                (7759, c!(b"otildedieresis")), (12577, c!(b"oubopomofo")), (8254, c!(b"overline")),
                (65098, c!(b"overlinecenterline")), (773, c!(b"overlinecmb")), (65097, c!(b"overlinedashed")),
                (65100, c!(b"overlinedblwavy")), (65099, c!(b"overlinewavy")), (175, c!(b"overscore")),
                (2507, c!(b"ovowelsignbengali")), (2379, c!(b"ovowelsigndeva")), (2763, c!(b"ovowelsigngujarati")),
                (112, c!(b"p")), (13184, c!(b"paampssquare")), (13099, c!(b"paasentosquare")),
                (2474, c!(b"pabengali")), (7765, c!(b"pacute")), (2346, c!(b"padeva")), (8671, c!(b"pagedown")),
                (8670, c!(b"pageup")), (2730, c!(b"pagujarati")), (2602, c!(b"pagurmukhi")),
                (12401, c!(b"pahiragana")), (3631, c!(b"paiyannoithai")), (12497, c!(b"pakatakana")),
                (1156, c!(b"palatalizationcyrilliccmb")), (1216, c!(b"palochkacyrillic")),
                (12671, c!(b"pansioskorean")), (182, c!(b"paragraph")), (8741, c!(b"parallel")),
                (40, c!(b"parenleft")), (64830, c!(b"parenleftaltonearabic")), (63725, c!(b"parenleftbt")),
                (63724, c!(b"parenleftex")), (8333, c!(b"parenleftinferior")), (65288, c!(b"parenleftmonospace")),
                (65113, c!(b"parenleftsmall")), (8317, c!(b"parenleftsuperior")), (63723, c!(b"parenlefttp")),
                (65077, c!(b"parenleftvertical")), (41, c!(b"parenright")), (64831, c!(b"parenrightaltonearabic")),
                (63736, c!(b"parenrightbt")), (63735, c!(b"parenrightex")), (8334, c!(b"parenrightinferior")),
                (65289, c!(b"parenrightmonospace")), (65114, c!(b"parenrightsmall")),
                (8318, c!(b"parenrightsuperior")), (63734, c!(b"parenrighttp")), (65078, c!(b"parenrightvertical")),
                (8706, c!(b"partialdiff")), (1472, c!(b"paseqhebrew")), (1433, c!(b"pashtahebrew")),
                (13225, c!(b"pasquare")), (1463, c!(b"patah")), (1463, c!(b"patah11")), (1463, c!(b"patah1d")),
                (1463, c!(b"patah2a")), (1463, c!(b"patahhebrew")), (1463, c!(b"patahnarrowhebrew")),
                (1463, c!(b"patahquarterhebrew")), (1463, c!(b"patahwidehebrew")), (1441, c!(b"pazerhebrew")),
                (12550, c!(b"pbopomofo")), (9439, c!(b"pcircle")), (7767, c!(b"pdotaccent")), (1508, c!(b"pe")),
                (1087, c!(b"pecyrillic")), (64324, c!(b"pedagesh")), (64324, c!(b"pedageshhebrew")),
                (13115, c!(b"peezisquare")), (64323, c!(b"pefinaldageshhebrew")), (1662, c!(b"peharabic")),
                (1402, c!(b"peharmenian")), (1508, c!(b"pehebrew")), (64343, c!(b"pehfinalarabic")),
                (64344, c!(b"pehinitialarabic")), (12410, c!(b"pehiragana")), (64345, c!(b"pehmedialarabic")),
                (12506, c!(b"pekatakana")), (1191, c!(b"pemiddlehookcyrillic")), (64334, c!(b"perafehebrew")),
                (37, c!(b"percent")), (1642, c!(b"percentarabic")), (65285, c!(b"percentmonospace")),
                (65130, c!(b"percentsmall")), (46, c!(b"period")), (1417, c!(b"periodarmenian")),
                (183, c!(b"periodcentered")), (65377, c!(b"periodhalfwidth")), (63207, c!(b"periodinferior")),
                (65294, c!(b"periodmonospace")), (65106, c!(b"periodsmall")), (63208, c!(b"periodsuperior")),
                (834, c!(b"perispomenigreekcmb")), (8869, c!(b"perpendicular")), (8240, c!(b"perthousand")),
                (8359, c!(b"peseta")), (13194, c!(b"pfsquare")), (2475, c!(b"phabengali")), (2347, c!(b"phadeva")),
                (2731, c!(b"phagujarati")), (2603, c!(b"phagurmukhi")), (966, c!(b"phi")), (981, c!(b"phi1")),
                (12922, c!(b"phieuphacirclekorean")), (12826, c!(b"phieuphaparenkorean")),
                (12908, c!(b"phieuphcirclekorean")), (12621, c!(b"phieuphkorean")),
                (12812, c!(b"phieuphparenkorean")), (632, c!(b"philatin")), (3642, c!(b"phinthuthai")),
                (981, c!(b"phisymbolgreek")), (421, c!(b"phook")), (3614, c!(b"phophanthai")),
                (3612, c!(b"phophungthai")), (3616, c!(b"phosamphaothai")), (960, c!(b"pi")),
                (12915, c!(b"pieupacirclekorean")), (12819, c!(b"pieupaparenkorean")),
                (12662, c!(b"pieupcieuckorean")), (12901, c!(b"pieupcirclekorean")),
                (12658, c!(b"pieupkiyeokkorean")), (12610, c!(b"pieupkorean")), (12805, c!(b"pieupparenkorean")),
                (12660, c!(b"pieupsioskiyeokkorean")), (12612, c!(b"pieupsioskorean")),
                (12661, c!(b"pieupsiostikeutkorean")), (12663, c!(b"pieupthieuthkorean")),
                (12659, c!(b"pieuptikeutkorean")), (12404, c!(b"pihiragana")), (12500, c!(b"pikatakana")),
                (982, c!(b"pisymbolgreek")), (1411, c!(b"piwrarmenian")), (43, c!(b"plus")),
                (799, c!(b"plusbelowcmb")), (8853, c!(b"pluscircle")), (177, c!(b"plusminus")),
                (726, c!(b"plusmod")), (65291, c!(b"plusmonospace")), (65122, c!(b"plussmall")),
                (8314, c!(b"plussuperior")), (65360, c!(b"pmonospace")), (13272, c!(b"pmsquare")),
                (12413, c!(b"pohiragana")), (9759, c!(b"pointingindexdownwhite")),
                (9756, c!(b"pointingindexleftwhite")), (9758, c!(b"pointingindexrightwhite")),
                (9757, c!(b"pointingindexupwhite")), (12509, c!(b"pokatakana")), (3611, c!(b"poplathai")),
                (12306, c!(b"postalmark")), (12320, c!(b"postalmarkface")), (9387, c!(b"pparen")),
                (8826, c!(b"precedes")), (8478, c!(b"prescription")), (697, c!(b"primemod")),
                (8245, c!(b"primereversed")), (8719, c!(b"product")), (8965, c!(b"projective")),
                (12540, c!(b"prolongedkana")), (8984, c!(b"propellor")), (8834, c!(b"propersubset")),
                (8835, c!(b"propersuperset")), (8759, c!(b"proportion")), (8733, c!(b"proportional")),
                (968, c!(b"psi")), (1137, c!(b"psicyrillic")), (1158, c!(b"psilipneumatacyrilliccmb")),
                (13232, c!(b"pssquare")), (12407, c!(b"puhiragana")), (12503, c!(b"pukatakana")),
                (13236, c!(b"pvsquare")), (13242, c!(b"pwsquare")), (113, c!(b"q")), (2392, c!(b"qadeva")),
                (1448, c!(b"qadmahebrew")), (1602, c!(b"qafarabic")), (65238, c!(b"qaffinalarabic")),
                (65239, c!(b"qafinitialarabic")), (65240, c!(b"qafmedialarabic")), (1464, c!(b"qamats")),
                (1464, c!(b"qamats10")), (1464, c!(b"qamats1a")), (1464, c!(b"qamats1c")), (1464, c!(b"qamats27")),
                (1464, c!(b"qamats29")), (1464, c!(b"qamats33")), (1464, c!(b"qamatsde")),
                (1464, c!(b"qamatshebrew")), (1464, c!(b"qamatsnarrowhebrew")), (1464, c!(b"qamatsqatanhebrew")),
                (1464, c!(b"qamatsqatannarrowhebrew")), (1464, c!(b"qamatsqatanquarterhebrew")),
                (1464, c!(b"qamatsqatanwidehebrew")), (1464, c!(b"qamatsquarterhebrew")),
                (1464, c!(b"qamatswidehebrew")), (1439, c!(b"qarneyparahebrew")), (12561, c!(b"qbopomofo")),
                (9440, c!(b"qcircle")), (672, c!(b"qhook")), (65361, c!(b"qmonospace")), (1511, c!(b"qof")),
                (64327, c!(b"qofdagesh")), (64327, c!(b"qofdageshhebrew")), (1511, c!(b"qofhebrew")),
                (9388, c!(b"qparen")), (9833, c!(b"quarternote")), (1467, c!(b"qubuts")), (1467, c!(b"qubuts18")),
                (1467, c!(b"qubuts25")), (1467, c!(b"qubuts31")), (1467, c!(b"qubutshebrew")),
                (1467, c!(b"qubutsnarrowhebrew")), (1467, c!(b"qubutsquarterhebrew")),
                (1467, c!(b"qubutswidehebrew")), (63, c!(b"question")), (1567, c!(b"questionarabic")),
                (1374, c!(b"questionarmenian")), (191, c!(b"questiondown")), (63423, c!(b"questiondownsmall")),
                (894, c!(b"questiongreek")), (65311, c!(b"questionmonospace")), (63295, c!(b"questionsmall")),
                (34, c!(b"quotedbl")), (8222, c!(b"quotedblbase")), (8220, c!(b"quotedblleft")),
                (65282, c!(b"quotedblmonospace")), (12318, c!(b"quotedblprime")),
                (12317, c!(b"quotedblprimereversed")), (8221, c!(b"quotedblright")), (8216, c!(b"quoteleft")),
                (8219, c!(b"quoteleftreversed")), (8219, c!(b"quotereversed")), (8217, c!(b"quoteright")),
                (329, c!(b"quoterightn")), (8218, c!(b"quotesinglbase")), (39, c!(b"quotesingle")),
                (65287, c!(b"quotesinglemonospace")), (114, c!(b"r")), (1404, c!(b"raarmenian")),
                (2480, c!(b"rabengali")), (341, c!(b"racute")), (2352, c!(b"radeva")), (8730, c!(b"radical")),
                (63717, c!(b"radicalex")), (13230, c!(b"radoverssquare")), (13231, c!(b"radoverssquaredsquare")),
                (13229, c!(b"radsquare")), (1471, c!(b"rafe")), (1471, c!(b"rafehebrew")), (2736, c!(b"ragujarati")),
                (2608, c!(b"ragurmukhi")), (12425, c!(b"rahiragana")), (12521, c!(b"rakatakana")),
                (65431, c!(b"rakatakanahalfwidth")), (2545, c!(b"ralowerdiagonalbengali")),
                (2544, c!(b"ramiddlediagonalbengali")), (612, c!(b"ramshorn")), (8758, c!(b"ratio")),
                (12566, c!(b"rbopomofo")), (345, c!(b"rcaron")), (343, c!(b"rcedilla")), (9441, c!(b"rcircle")),
                (343, c!(b"rcommaaccent")), (529, c!(b"rdblgrave")), (7769, c!(b"rdotaccent")),
                (7771, c!(b"rdotbelow")), (7773, c!(b"rdotbelowmacron")), (8251, c!(b"referencemark")),
                (8838, c!(b"reflexsubset")), (8839, c!(b"reflexsuperset")), (174, c!(b"registered")),
                (174, c!(b"registersans")), (174, c!(b"registerserif")), (1585, c!(b"reharabic")),
                (1408, c!(b"reharmenian")), (65198, c!(b"rehfinalarabic")), (12428, c!(b"rehiragana")),
                (12524, c!(b"rekatakana")), (65434, c!(b"rekatakanahalfwidth")), (1512, c!(b"resh")),
                (64328, c!(b"reshdageshhebrew")), (1512, c!(b"reshhebrew")), (8765, c!(b"reversedtilde")),
                (1431, c!(b"reviahebrew")), (1431, c!(b"reviamugrashhebrew")), (8976, c!(b"revlogicalnot")),
                (638, c!(b"rfishhook")), (639, c!(b"rfishhookreversed")), (2525, c!(b"rhabengali")),
                (2397, c!(b"rhadeva")), (961, c!(b"rho")), (637, c!(b"rhook")), (635, c!(b"rhookturned")),
                (693, c!(b"rhookturnedsuperior")), (1009, c!(b"rhosymbolgreek")), (734, c!(b"rhotichookmod")),
                (12913, c!(b"rieulacirclekorean")), (12817, c!(b"rieulaparenkorean")),
                (12899, c!(b"rieulcirclekorean")), (12608, c!(b"rieulhieuhkorean")),
                (12602, c!(b"rieulkiyeokkorean")), (12649, c!(b"rieulkiyeoksioskorean")),
                (12601, c!(b"rieulkorean")), (12603, c!(b"rieulmieumkorean")), (12652, c!(b"rieulpansioskorean")),
                (12803, c!(b"rieulparenkorean")), (12607, c!(b"rieulphieuphkorean")),
                (12604, c!(b"rieulpieupkorean")), (12651, c!(b"rieulpieupsioskorean")),
                (12605, c!(b"rieulsioskorean")), (12606, c!(b"rieulthieuthkorean")),
                (12650, c!(b"rieultikeutkorean")), (12653, c!(b"rieulyeorinhieuhkorean")), (8735, c!(b"rightangle")),
                (793, c!(b"righttackbelowcmb")), (8895, c!(b"righttriangle")), (12426, c!(b"rihiragana")),
                (12522, c!(b"rikatakana")), (65432, c!(b"rikatakanahalfwidth")), (730, c!(b"ring")),
                (805, c!(b"ringbelowcmb")), (778, c!(b"ringcmb")), (703, c!(b"ringhalfleft")),
                (1369, c!(b"ringhalfleftarmenian")), (796, c!(b"ringhalfleftbelowcmb")),
                (723, c!(b"ringhalfleftcentered")), (702, c!(b"ringhalfright")), (825, c!(b"ringhalfrightbelowcmb")),
                (722, c!(b"ringhalfrightcentered")), (531, c!(b"rinvertedbreve")), (13137, c!(b"rittorusquare")),
                (7775, c!(b"rlinebelow")), (636, c!(b"rlongleg")), (634, c!(b"rlonglegturned")),
                (65362, c!(b"rmonospace")), (12429, c!(b"rohiragana")), (12525, c!(b"rokatakana")),
                (65435, c!(b"rokatakanahalfwidth")), (3619, c!(b"roruathai")), (9389, c!(b"rparen")),
                (2524, c!(b"rrabengali")), (2353, c!(b"rradeva")), (2652, c!(b"rragurmukhi")),
                (1681, c!(b"rreharabic")), (64397, c!(b"rrehfinalarabic")), (2528, c!(b"rrvocalicbengali")),
                (2400, c!(b"rrvocalicdeva")), (2784, c!(b"rrvocalicgujarati")),
                (2500, c!(b"rrvocalicvowelsignbengali")), (2372, c!(b"rrvocalicvowelsigndeva")),
                (2756, c!(b"rrvocalicvowelsigngujarati")), (63217, c!(b"rsuperior")), (9616, c!(b"rtblock")),
                (633, c!(b"rturned")), (692, c!(b"rturnedsuperior")), (12427, c!(b"ruhiragana")),
                (12523, c!(b"rukatakana")), (65433, c!(b"rukatakanahalfwidth")), (2546, c!(b"rupeemarkbengali")),
                (2547, c!(b"rupeesignbengali")), (63197, c!(b"rupiah")), (3620, c!(b"ruthai")),
                (2443, c!(b"rvocalicbengali")), (2315, c!(b"rvocalicdeva")), (2699, c!(b"rvocalicgujarati")),
                (2499, c!(b"rvocalicvowelsignbengali")), (2371, c!(b"rvocalicvowelsigndeva")),
                (2755, c!(b"rvocalicvowelsigngujarati")), (115, c!(b"s")), (2488, c!(b"sabengali")),
                (347, c!(b"sacute")), (7781, c!(b"sacutedotaccent")), (1589, c!(b"sadarabic")),
                (2360, c!(b"sadeva")), (65210, c!(b"sadfinalarabic")), (65211, c!(b"sadinitialarabic")),
                (65212, c!(b"sadmedialarabic")), (2744, c!(b"sagujarati")), (2616, c!(b"sagurmukhi")),
                (12373, c!(b"sahiragana")), (12469, c!(b"sakatakana")), (65403, c!(b"sakatakanahalfwidth")),
                (65018, c!(b"sallallahoualayhewasallamarabic")), (1505, c!(b"samekh")), (64321, c!(b"samekhdagesh")),
                (64321, c!(b"samekhdageshhebrew")), (1505, c!(b"samekhhebrew")), (3634, c!(b"saraaathai")),
                (3649, c!(b"saraaethai")), (3652, c!(b"saraaimaimalaithai")), (3651, c!(b"saraaimaimuanthai")),
                (3635, c!(b"saraamthai")), (3632, c!(b"saraathai")), (3648, c!(b"saraethai")),
                (63622, c!(b"saraiileftthai")), (3637, c!(b"saraiithai")), (63621, c!(b"saraileftthai")),
                (3636, c!(b"saraithai")), (3650, c!(b"saraothai")), (63624, c!(b"saraueeleftthai")),
                (3639, c!(b"saraueethai")), (63623, c!(b"saraueleftthai")), (3638, c!(b"sarauethai")),
                (3640, c!(b"sarauthai")), (3641, c!(b"sarauuthai")), (12569, c!(b"sbopomofo")), (353, c!(b"scaron")),
                (7783, c!(b"scarondotaccent")), (351, c!(b"scedilla")), (601, c!(b"schwa")),
                (1241, c!(b"schwacyrillic")), (1243, c!(b"schwadieresiscyrillic")), (602, c!(b"schwahook")),
                (9442, c!(b"scircle")), (349, c!(b"scircumflex")), (537, c!(b"scommaaccent")),
                (7777, c!(b"sdotaccent")), (7779, c!(b"sdotbelow")), (7785, c!(b"sdotbelowdotaccent")),
                (828, c!(b"seagullbelowcmb")), (8243, c!(b"second")), (714, c!(b"secondtonechinese")),
                (167, c!(b"section")), (1587, c!(b"seenarabic")), (65202, c!(b"seenfinalarabic")),
                (65203, c!(b"seeninitialarabic")), (65204, c!(b"seenmedialarabic")), (1462, c!(b"segol")),
                (1462, c!(b"segol13")), (1462, c!(b"segol1f")), (1462, c!(b"segol2c")), (1462, c!(b"segolhebrew")),
                (1462, c!(b"segolnarrowhebrew")), (1462, c!(b"segolquarterhebrew")), (1426, c!(b"segoltahebrew")),
                (1462, c!(b"segolwidehebrew")), (1405, c!(b"seharmenian")), (12379, c!(b"sehiragana")),
                (12475, c!(b"sekatakana")), (65406, c!(b"sekatakanahalfwidth")), (59, c!(b"semicolon")),
                (1563, c!(b"semicolonarabic")), (65307, c!(b"semicolonmonospace")), (65108, c!(b"semicolonsmall")),
                (12444, c!(b"semivoicedmarkkana")), (65439, c!(b"semivoicedmarkkanahalfwidth")),
                (13090, c!(b"sentisquare")), (13091, c!(b"sentosquare")), (55, c!(b"seven")),
                (1639, c!(b"sevenarabic")), (2541, c!(b"sevenbengali")), (9318, c!(b"sevencircle")),
                (10128, c!(b"sevencircleinversesansserif")), (2413, c!(b"sevendeva")), (8542, c!(b"seveneighths")),
                (2797, c!(b"sevengujarati")), (2669, c!(b"sevengurmukhi")), (1639, c!(b"sevenhackarabic")),
                (12327, c!(b"sevenhangzhou")), (12838, c!(b"sevenideographicparen")), (8327, c!(b"seveninferior")),
                (65303, c!(b"sevenmonospace")), (63287, c!(b"sevenoldstyle")), (9338, c!(b"sevenparen")),
                (9358, c!(b"sevenperiod")), (1783, c!(b"sevenpersian")), (8566, c!(b"sevenroman")),
                (8311, c!(b"sevensuperior")), (9328, c!(b"seventeencircle")), (9348, c!(b"seventeenparen")),
                (9368, c!(b"seventeenperiod")), (3671, c!(b"seventhai")), (173, c!(b"sfthyphen")),
                (1399, c!(b"shaarmenian")), (2486, c!(b"shabengali")), (1096, c!(b"shacyrillic")),
                (1617, c!(b"shaddaarabic")), (64609, c!(b"shaddadammaarabic")), (64606, c!(b"shaddadammatanarabic")),
                (64608, c!(b"shaddafathaarabic")), (64610, c!(b"shaddakasraarabic")),
                (64607, c!(b"shaddakasratanarabic")), (9618, c!(b"shade")), (9619, c!(b"shadedark")),
                (9617, c!(b"shadelight")), (9618, c!(b"shademedium")), (2358, c!(b"shadeva")),
                (2742, c!(b"shagujarati")), (2614, c!(b"shagurmukhi")), (1427, c!(b"shalshelethebrew")),
                (12565, c!(b"shbopomofo")), (1097, c!(b"shchacyrillic")), (1588, c!(b"sheenarabic")),
                (65206, c!(b"sheenfinalarabic")), (65207, c!(b"sheeninitialarabic")),
                (65208, c!(b"sheenmedialarabic")), (995, c!(b"sheicoptic")), (8362, c!(b"sheqel")),
                (8362, c!(b"sheqelhebrew")), (1456, c!(b"sheva")), (1456, c!(b"sheva115")), (1456, c!(b"sheva15")),
                (1456, c!(b"sheva22")), (1456, c!(b"sheva2e")), (1456, c!(b"shevahebrew")),
                (1456, c!(b"shevanarrowhebrew")), (1456, c!(b"shevaquarterhebrew")), (1456, c!(b"shevawidehebrew")),
                (1211, c!(b"shhacyrillic")), (1005, c!(b"shimacoptic")), (1513, c!(b"shin")),
                (64329, c!(b"shindagesh")), (64329, c!(b"shindageshhebrew")), (64300, c!(b"shindageshshindot")),
                (64300, c!(b"shindageshshindothebrew")), (64301, c!(b"shindageshsindot")),
                (64301, c!(b"shindageshsindothebrew")), (1473, c!(b"shindothebrew")), (1513, c!(b"shinhebrew")),
                (64298, c!(b"shinshindot")), (64298, c!(b"shinshindothebrew")), (64299, c!(b"shinsindot")),
                (64299, c!(b"shinsindothebrew")), (642, c!(b"shook")), (963, c!(b"sigma")), (962, c!(b"sigma1")),
                (962, c!(b"sigmafinal")), (1010, c!(b"sigmalunatesymbolgreek")), (12375, c!(b"sihiragana")),
                (12471, c!(b"sikatakana")), (65404, c!(b"sikatakanahalfwidth")), (1469, c!(b"siluqhebrew")),
                (1469, c!(b"siluqlefthebrew")), (8764, c!(b"similar")), (1474, c!(b"sindothebrew")),
                (12916, c!(b"siosacirclekorean")), (12820, c!(b"siosaparenkorean")), (12670, c!(b"sioscieuckorean")),
                (12902, c!(b"sioscirclekorean")), (12666, c!(b"sioskiyeokkorean")), (12613, c!(b"sioskorean")),
                (12667, c!(b"siosnieunkorean")), (12806, c!(b"siosparenkorean")), (12669, c!(b"siospieupkorean")),
                (12668, c!(b"siostikeutkorean")), (54, c!(b"six")), (1638, c!(b"sixarabic")),
                (2540, c!(b"sixbengali")), (9317, c!(b"sixcircle")), (10127, c!(b"sixcircleinversesansserif")),
                (2412, c!(b"sixdeva")), (2796, c!(b"sixgujarati")), (2668, c!(b"sixgurmukhi")),
                (1638, c!(b"sixhackarabic")), (12326, c!(b"sixhangzhou")), (12837, c!(b"sixideographicparen")),
                (8326, c!(b"sixinferior")), (65302, c!(b"sixmonospace")), (63286, c!(b"sixoldstyle")),
                (9337, c!(b"sixparen")), (9357, c!(b"sixperiod")), (1782, c!(b"sixpersian")),
                (8565, c!(b"sixroman")), (8310, c!(b"sixsuperior")), (9327, c!(b"sixteencircle")),
                (2553, c!(b"sixteencurrencydenominatorbengali")), (9347, c!(b"sixteenparen")),
                (9367, c!(b"sixteenperiod")), (3670, c!(b"sixthai")), (47, c!(b"slash")),
                (65295, c!(b"slashmonospace")), (383, c!(b"slong")), (7835, c!(b"slongdotaccent")),
                (9786, c!(b"smileface")), (65363, c!(b"smonospace")), (1475, c!(b"sofpasuqhebrew")),
                (173, c!(b"softhyphen")), (1100, c!(b"softsigncyrillic")), (12381, c!(b"sohiragana")),
                (12477, c!(b"sokatakana")), (65407, c!(b"sokatakanahalfwidth")), (824, c!(b"soliduslongoverlaycmb")),
                (823, c!(b"solidusshortoverlaycmb")), (3625, c!(b"sorusithai")), (3624, c!(b"sosalathai")),
                (3595, c!(b"sosothai")), (3626, c!(b"sosuathai")), (32, c!(b"space")), (32, c!(b"spacehackarabic")),
                (9824, c!(b"spade")), (9824, c!(b"spadesuitblack")), (9828, c!(b"spadesuitwhite")),
                (9390, c!(b"sparen")), (827, c!(b"squarebelowcmb")), (13252, c!(b"squarecc")),
                (13213, c!(b"squarecm")), (9641, c!(b"squarediagonalcrosshatchfill")),
                (9636, c!(b"squarehorizontalfill")), (13199, c!(b"squarekg")), (13214, c!(b"squarekm")),
                (13262, c!(b"squarekmcapital")), (13265, c!(b"squareln")), (13266, c!(b"squarelog")),
                (13198, c!(b"squaremg")), (13269, c!(b"squaremil")), (13212, c!(b"squaremm")),
                (13217, c!(b"squaremsquared")), (9638, c!(b"squareorthogonalcrosshatchfill")),
                (9639, c!(b"squareupperlefttolowerrightfill")), (9640, c!(b"squareupperrighttolowerleftfill")),
                (9637, c!(b"squareverticalfill")), (9635, c!(b"squarewhitewithsmallblack")),
                (13275, c!(b"srsquare")), (2487, c!(b"ssabengali")), (2359, c!(b"ssadeva")),
                (2743, c!(b"ssagujarati")), (12617, c!(b"ssangcieuckorean")), (12677, c!(b"ssanghieuhkorean")),
                (12672, c!(b"ssangieungkorean")), (12594, c!(b"ssangkiyeokkorean")),
                (12645, c!(b"ssangnieunkorean")), (12611, c!(b"ssangpieupkorean")), (12614, c!(b"ssangsioskorean")),
                (12600, c!(b"ssangtikeutkorean")), (63218, c!(b"ssuperior")), (163, c!(b"sterling")),
                (65505, c!(b"sterlingmonospace")), (822, c!(b"strokelongoverlaycmb")),
                (821, c!(b"strokeshortoverlaycmb")), (8834, c!(b"subset")), (8842, c!(b"subsetnotequal")),
                (8838, c!(b"subsetorequal")), (8827, c!(b"succeeds")), (8715, c!(b"suchthat")),
                (12377, c!(b"suhiragana")), (12473, c!(b"sukatakana")), (65405, c!(b"sukatakanahalfwidth")),
                (1618, c!(b"sukunarabic")), (8721, c!(b"summation")), (9788, c!(b"sun")), (8835, c!(b"superset")),
                (8843, c!(b"supersetnotequal")), (8839, c!(b"supersetorequal")), (13276, c!(b"svsquare")),
                (13180, c!(b"syouwaerasquare")), (116, c!(b"t")), (2468, c!(b"tabengali")), (8868, c!(b"tackdown")),
                (8867, c!(b"tackleft")), (2340, c!(b"tadeva")), (2724, c!(b"tagujarati")), (2596, c!(b"tagurmukhi")),
                (1591, c!(b"taharabic")), (65218, c!(b"tahfinalarabic")), (65219, c!(b"tahinitialarabic")),
                (12383, c!(b"tahiragana")), (65220, c!(b"tahmedialarabic")), (13181, c!(b"taisyouerasquare")),
                (12479, c!(b"takatakana")), (65408, c!(b"takatakanahalfwidth")), (1600, c!(b"tatweelarabic")),
                (964, c!(b"tau")), (1514, c!(b"tav")), (64330, c!(b"tavdages")), (64330, c!(b"tavdagesh")),
                (64330, c!(b"tavdageshhebrew")), (1514, c!(b"tavhebrew")), (359, c!(b"tbar")),
                (12554, c!(b"tbopomofo")), (357, c!(b"tcaron")), (680, c!(b"tccurl")), (355, c!(b"tcedilla")),
                (1670, c!(b"tcheharabic")), (64379, c!(b"tchehfinalarabic")), (64380, c!(b"tchehinitialarabic")),
                (64381, c!(b"tchehmedialarabic")), (9443, c!(b"tcircle")), (7793, c!(b"tcircumflexbelow")),
                (355, c!(b"tcommaaccent")), (7831, c!(b"tdieresis")), (7787, c!(b"tdotaccent")),
                (7789, c!(b"tdotbelow")), (1090, c!(b"tecyrillic")), (1197, c!(b"tedescendercyrillic")),
                (1578, c!(b"teharabic")), (65174, c!(b"tehfinalarabic")), (64674, c!(b"tehhahinitialarabic")),
                (64524, c!(b"tehhahisolatedarabic")), (65175, c!(b"tehinitialarabic")), (12390, c!(b"tehiragana")),
                (64673, c!(b"tehjeeminitialarabic")), (64523, c!(b"tehjeemisolatedarabic")),
                (1577, c!(b"tehmarbutaarabic")), (65172, c!(b"tehmarbutafinalarabic")),
                (65176, c!(b"tehmedialarabic")), (64676, c!(b"tehmeeminitialarabic")),
                (64526, c!(b"tehmeemisolatedarabic")), (64627, c!(b"tehnoonfinalarabic")),
                (12486, c!(b"tekatakana")), (65411, c!(b"tekatakanahalfwidth")), (8481, c!(b"telephone")),
                (9742, c!(b"telephoneblack")), (1440, c!(b"telishagedolahebrew")),
                (1449, c!(b"telishaqetanahebrew")), (9321, c!(b"tencircle")), (12841, c!(b"tenideographicparen")),
                (9341, c!(b"tenparen")), (9361, c!(b"tenperiod")), (8569, c!(b"tenroman")), (679, c!(b"tesh")),
                (1496, c!(b"tet")), (64312, c!(b"tetdagesh")), (64312, c!(b"tetdageshhebrew")),
                (1496, c!(b"tethebrew")), (1205, c!(b"tetsecyrillic")), (1435, c!(b"tevirhebrew")),
                (1435, c!(b"tevirlefthebrew")), (2469, c!(b"thabengali")), (2341, c!(b"thadeva")),
                (2725, c!(b"thagujarati")), (2597, c!(b"thagurmukhi")), (1584, c!(b"thalarabic")),
                (65196, c!(b"thalfinalarabic")), (63640, c!(b"thanthakhatlowleftthai")),
                (63639, c!(b"thanthakhatlowrightthai")), (3660, c!(b"thanthakhatthai")),
                (63638, c!(b"thanthakhatupperleftthai")), (1579, c!(b"theharabic")), (65178, c!(b"thehfinalarabic")),
                (65179, c!(b"thehinitialarabic")), (65180, c!(b"thehmedialarabic")), (8707, c!(b"thereexists")),
                (8756, c!(b"therefore")), (952, c!(b"theta")), (977, c!(b"theta1")), (977, c!(b"thetasymbolgreek")),
                (12921, c!(b"thieuthacirclekorean")), (12825, c!(b"thieuthaparenkorean")),
                (12907, c!(b"thieuthcirclekorean")), (12620, c!(b"thieuthkorean")),
                (12811, c!(b"thieuthparenkorean")), (9324, c!(b"thirteencircle")), (9344, c!(b"thirteenparen")),
                (9364, c!(b"thirteenperiod")), (3601, c!(b"thonangmonthothai")), (429, c!(b"thook")),
                (3602, c!(b"thophuthaothai")), (254, c!(b"thorn")), (3607, c!(b"thothahanthai")),
                (3600, c!(b"thothanthai")), (3608, c!(b"thothongthai")), (3606, c!(b"thothungthai")),
                (1154, c!(b"thousandcyrillic")), (1644, c!(b"thousandsseparatorarabic")),
                (1644, c!(b"thousandsseparatorpersian")), (51, c!(b"three")), (1635, c!(b"threearabic")),
                (2537, c!(b"threebengali")), (9314, c!(b"threecircle")), (10124, c!(b"threecircleinversesansserif")),
                (2409, c!(b"threedeva")), (8540, c!(b"threeeighths")), (2793, c!(b"threegujarati")),
                (2665, c!(b"threegurmukhi")), (1635, c!(b"threehackarabic")), (12323, c!(b"threehangzhou")),
                (12834, c!(b"threeideographicparen")), (8323, c!(b"threeinferior")), (65299, c!(b"threemonospace")),
                (2550, c!(b"threenumeratorbengali")), (63283, c!(b"threeoldstyle")), (9334, c!(b"threeparen")),
                (9354, c!(b"threeperiod")), (1779, c!(b"threepersian")), (190, c!(b"threequarters")),
                (63198, c!(b"threequartersemdash")), (8562, c!(b"threeroman")), (179, c!(b"threesuperior")),
                (3667, c!(b"threethai")), (13204, c!(b"thzsquare")), (12385, c!(b"tihiragana")),
                (12481, c!(b"tikatakana")), (65409, c!(b"tikatakanahalfwidth")), (12912, c!(b"tikeutacirclekorean")),
                (12816, c!(b"tikeutaparenkorean")), (12898, c!(b"tikeutcirclekorean")), (12599, c!(b"tikeutkorean")),
                (12802, c!(b"tikeutparenkorean")), (732, c!(b"tilde")), (816, c!(b"tildebelowcmb")),
                (771, c!(b"tildecmb")), (771, c!(b"tildecomb")), (864, c!(b"tildedoublecmb")),
                (8764, c!(b"tildeoperator")), (820, c!(b"tildeoverlaycmb")), (830, c!(b"tildeverticalcmb")),
                (8855, c!(b"timescircle")), (1430, c!(b"tipehahebrew")), (1430, c!(b"tipehalefthebrew")),
                (2672, c!(b"tippigurmukhi")), (1155, c!(b"titlocyrilliccmb")), (1407, c!(b"tiwnarmenian")),
                (7791, c!(b"tlinebelow")), (65364, c!(b"tmonospace")), (1385, c!(b"toarmenian")),
                (12392, c!(b"tohiragana")), (12488, c!(b"tokatakana")), (65412, c!(b"tokatakanahalfwidth")),
                (741, c!(b"tonebarextrahighmod")), (745, c!(b"tonebarextralowmod")), (742, c!(b"tonebarhighmod")),
                (744, c!(b"tonebarlowmod")), (743, c!(b"tonebarmidmod")), (445, c!(b"tonefive")),
                (389, c!(b"tonesix")), (424, c!(b"tonetwo")), (900, c!(b"tonos")), (13095, c!(b"tonsquare")),
                (3599, c!(b"topatakthai")), (12308, c!(b"tortoiseshellbracketleft")),
                (65117, c!(b"tortoiseshellbracketleftsmall")), (65081, c!(b"tortoiseshellbracketleftvertical")),
                (12309, c!(b"tortoiseshellbracketright")), (65118, c!(b"tortoiseshellbracketrightsmall")),
                (65082, c!(b"tortoiseshellbracketrightvertical")), (3605, c!(b"totaothai")),
                (427, c!(b"tpalatalhook")), (9391, c!(b"tparen")), (8482, c!(b"trademark")),
                (8482, c!(b"trademarksans")), (8482, c!(b"trademarkserif")), (648, c!(b"tretroflexhook")),
                (9660, c!(b"triagdn")), (9668, c!(b"triaglf")), (9658, c!(b"triagrt")), (9650, c!(b"triagup")),
                (678, c!(b"ts")), (1510, c!(b"tsadi")), (64326, c!(b"tsadidagesh")),
                (64326, c!(b"tsadidageshhebrew")), (1510, c!(b"tsadihebrew")), (1094, c!(b"tsecyrillic")),
                (1461, c!(b"tsere")), (1461, c!(b"tsere12")), (1461, c!(b"tsere1e")), (1461, c!(b"tsere2b")),
                (1461, c!(b"tserehebrew")), (1461, c!(b"tserenarrowhebrew")), (1461, c!(b"tserequarterhebrew")),
                (1461, c!(b"tserewidehebrew")), (1115, c!(b"tshecyrillic")), (63219, c!(b"tsuperior")),
                (2463, c!(b"ttabengali")), (2335, c!(b"ttadeva")), (2719, c!(b"ttagujarati")),
                (2591, c!(b"ttagurmukhi")), (1657, c!(b"tteharabic")), (64359, c!(b"ttehfinalarabic")),
                (64360, c!(b"ttehinitialarabic")), (64361, c!(b"ttehmedialarabic")), (2464, c!(b"tthabengali")),
                (2336, c!(b"tthadeva")), (2720, c!(b"tthagujarati")), (2592, c!(b"tthagurmukhi")),
                (647, c!(b"tturned")), (12388, c!(b"tuhiragana")), (12484, c!(b"tukatakana")),
                (65410, c!(b"tukatakanahalfwidth")), (12387, c!(b"tusmallhiragana")),
                (12483, c!(b"tusmallkatakana")), (65391, c!(b"tusmallkatakanahalfwidth")),
                (9323, c!(b"twelvecircle")), (9343, c!(b"twelveparen")), (9363, c!(b"twelveperiod")),
                (8571, c!(b"twelveroman")), (9331, c!(b"twentycircle")), (21316, c!(b"twentyhangzhou")),
                (9351, c!(b"twentyparen")), (9371, c!(b"twentyperiod")), (50, c!(b"two")), (1634, c!(b"twoarabic")),
                (2536, c!(b"twobengali")), (9313, c!(b"twocircle")), (10123, c!(b"twocircleinversesansserif")),
                (2408, c!(b"twodeva")), (8229, c!(b"twodotenleader")), (8229, c!(b"twodotleader")),
                (65072, c!(b"twodotleadervertical")), (2792, c!(b"twogujarati")), (2664, c!(b"twogurmukhi")),
                (1634, c!(b"twohackarabic")), (12322, c!(b"twohangzhou")), (12833, c!(b"twoideographicparen")),
                (8322, c!(b"twoinferior")), (65298, c!(b"twomonospace")), (2549, c!(b"twonumeratorbengali")),
                (63282, c!(b"twooldstyle")), (9333, c!(b"twoparen")), (9353, c!(b"twoperiod")),
                (1778, c!(b"twopersian")), (8561, c!(b"tworoman")), (443, c!(b"twostroke")),
                (178, c!(b"twosuperior")), (3666, c!(b"twothai")), (8532, c!(b"twothirds")), (117, c!(b"u")),
                (250, c!(b"uacute")), (649, c!(b"ubar")), (2441, c!(b"ubengali")), (12584, c!(b"ubopomofo")),
                (365, c!(b"ubreve")), (468, c!(b"ucaron")), (9444, c!(b"ucircle")), (251, c!(b"ucircumflex")),
                (7799, c!(b"ucircumflexbelow")), (1091, c!(b"ucyrillic")), (2385, c!(b"udattadeva")),
                (369, c!(b"udblacute")), (533, c!(b"udblgrave")), (2313, c!(b"udeva")), (252, c!(b"udieresis")),
                (472, c!(b"udieresisacute")), (7795, c!(b"udieresisbelow")), (474, c!(b"udieresiscaron")),
                (1265, c!(b"udieresiscyrillic")), (476, c!(b"udieresisgrave")), (470, c!(b"udieresismacron")),
                (7909, c!(b"udotbelow")), (249, c!(b"ugrave")), (2697, c!(b"ugujarati")), (2569, c!(b"ugurmukhi")),
                (12358, c!(b"uhiragana")), (7911, c!(b"uhookabove")), (432, c!(b"uhorn")), (7913, c!(b"uhornacute")),
                (7921, c!(b"uhorndotbelow")), (7915, c!(b"uhorngrave")), (7917, c!(b"uhornhookabove")),
                (7919, c!(b"uhorntilde")), (369, c!(b"uhungarumlaut")), (1267, c!(b"uhungarumlautcyrillic")),
                (535, c!(b"uinvertedbreve")), (12454, c!(b"ukatakana")), (65395, c!(b"ukatakanahalfwidth")),
                (1145, c!(b"ukcyrillic")), (12636, c!(b"ukorean")), (363, c!(b"umacron")),
                (1263, c!(b"umacroncyrillic")), (7803, c!(b"umacrondieresis")), (2625, c!(b"umatragurmukhi")),
                (65365, c!(b"umonospace")), (95, c!(b"underscore")), (8215, c!(b"underscoredbl")),
                (65343, c!(b"underscoremonospace")), (65075, c!(b"underscorevertical")),
                (65103, c!(b"underscorewavy")), (8746, c!(b"union")), (8704, c!(b"universal")),
                (371, c!(b"uogonek")), (9392, c!(b"uparen")), (9600, c!(b"upblock")), (1476, c!(b"upperdothebrew")),
                (965, c!(b"upsilon")), (971, c!(b"upsilondieresis")), (944, c!(b"upsilondieresistonos")),
                (650, c!(b"upsilonlatin")), (973, c!(b"upsilontonos")), (797, c!(b"uptackbelowcmb")),
                (724, c!(b"uptackmod")), (2675, c!(b"uragurmukhi")), (367, c!(b"uring")),
                (1118, c!(b"ushortcyrillic")), (12357, c!(b"usmallhiragana")), (12453, c!(b"usmallkatakana")),
                (65385, c!(b"usmallkatakanahalfwidth")), (1199, c!(b"ustraightcyrillic")),
                (1201, c!(b"ustraightstrokecyrillic")), (361, c!(b"utilde")), (7801, c!(b"utildeacute")),
                (7797, c!(b"utildebelow")), (2442, c!(b"uubengali")), (2314, c!(b"uudeva")),
                (2698, c!(b"uugujarati")), (2570, c!(b"uugurmukhi")), (2626, c!(b"uumatragurmukhi")),
                (2498, c!(b"uuvowelsignbengali")), (2370, c!(b"uuvowelsigndeva")),
                (2754, c!(b"uuvowelsigngujarati")), (2497, c!(b"uvowelsignbengali")), (2369, c!(b"uvowelsigndeva")),
                (2753, c!(b"uvowelsigngujarati")), (118, c!(b"v")), (2357, c!(b"vadeva")), (2741, c!(b"vagujarati")),
                (2613, c!(b"vagurmukhi")), (12535, c!(b"vakatakana")), (1493, c!(b"vav")), (64309, c!(b"vavdagesh")),
                (64309, c!(b"vavdagesh65")), (64309, c!(b"vavdageshhebrew")), (1493, c!(b"vavhebrew")),
                (64331, c!(b"vavholam")), (64331, c!(b"vavholamhebrew")), (1520, c!(b"vavvavhebrew")),
                (1521, c!(b"vavyodhebrew")), (9445, c!(b"vcircle")), (7807, c!(b"vdotbelow")),
                (1074, c!(b"vecyrillic")), (1700, c!(b"veharabic")), (64363, c!(b"vehfinalarabic")),
                (64364, c!(b"vehinitialarabic")), (64365, c!(b"vehmedialarabic")), (12537, c!(b"vekatakana")),
                (9792, c!(b"venus")), (124, c!(b"verticalbar")), (781, c!(b"verticallineabovecmb")),
                (809, c!(b"verticallinebelowcmb")), (716, c!(b"verticallinelowmod")), (712, c!(b"verticallinemod")),
                (1406, c!(b"vewarmenian")), (651, c!(b"vhook")), (12536, c!(b"vikatakana")),
                (2509, c!(b"viramabengali")), (2381, c!(b"viramadeva")), (2765, c!(b"viramagujarati")),
                (2435, c!(b"visargabengali")), (2307, c!(b"visargadeva")), (2691, c!(b"visargagujarati")),
                (65366, c!(b"vmonospace")), (1400, c!(b"voarmenian")), (12446, c!(b"voicediterationhiragana")),
                (12542, c!(b"voicediterationkatakana")), (12443, c!(b"voicedmarkkana")),
                (65438, c!(b"voicedmarkkanahalfwidth")), (12538, c!(b"vokatakana")), (9393, c!(b"vparen")),
                (7805, c!(b"vtilde")), (652, c!(b"vturned")), (12436, c!(b"vuhiragana")), (12532, c!(b"vukatakana")),
                (119, c!(b"w")), (7811, c!(b"wacute")), (12633, c!(b"waekorean")), (12431, c!(b"wahiragana")),
                (12527, c!(b"wakatakana")), (65436, c!(b"wakatakanahalfwidth")), (12632, c!(b"wakorean")),
                (12430, c!(b"wasmallhiragana")), (12526, c!(b"wasmallkatakana")), (13143, c!(b"wattosquare")),
                (12316, c!(b"wavedash")), (65076, c!(b"wavyunderscorevertical")), (1608, c!(b"wawarabic")),
                (65262, c!(b"wawfinalarabic")), (1572, c!(b"wawhamzaabovearabic")),
                (65158, c!(b"wawhamzaabovefinalarabic")), (13277, c!(b"wbsquare")), (9446, c!(b"wcircle")),
                (373, c!(b"wcircumflex")), (7813, c!(b"wdieresis")), (7815, c!(b"wdotaccent")),
                (7817, c!(b"wdotbelow")), (12433, c!(b"wehiragana")), (8472, c!(b"weierstrass")),
                (12529, c!(b"wekatakana")), (12638, c!(b"wekorean")), (12637, c!(b"weokorean")),
                (7809, c!(b"wgrave")), (9702, c!(b"whitebullet")), (9675, c!(b"whitecircle")),
                (9689, c!(b"whitecircleinverse")), (12302, c!(b"whitecornerbracketleft")),
                (65091, c!(b"whitecornerbracketleftvertical")), (12303, c!(b"whitecornerbracketright")),
                (65092, c!(b"whitecornerbracketrightvertical")), (9671, c!(b"whitediamond")),
                (9672, c!(b"whitediamondcontainingblacksmalldiamond")),
                (9663, c!(b"whitedownpointingsmalltriangle")), (9661, c!(b"whitedownpointingtriangle")),
                (9667, c!(b"whiteleftpointingsmalltriangle")), (9665, c!(b"whiteleftpointingtriangle")),
                (12310, c!(b"whitelenticularbracketleft")), (12311, c!(b"whitelenticularbracketright")),
                (9657, c!(b"whiterightpointingsmalltriangle")), (9655, c!(b"whiterightpointingtriangle")),
                (9643, c!(b"whitesmallsquare")), (9786, c!(b"whitesmilingface")), (9633, c!(b"whitesquare")),
                (9734, c!(b"whitestar")), (9743, c!(b"whitetelephone")),
                (12312, c!(b"whitetortoiseshellbracketleft")), (12313, c!(b"whitetortoiseshellbracketright")),
                (9653, c!(b"whiteuppointingsmalltriangle")), (9651, c!(b"whiteuppointingtriangle")),
                (12432, c!(b"wihiragana")), (12528, c!(b"wikatakana")), (12639, c!(b"wikorean")),
                (65367, c!(b"wmonospace")), (12434, c!(b"wohiragana")), (12530, c!(b"wokatakana")),
                (65382, c!(b"wokatakanahalfwidth")), (8361, c!(b"won")), (65510, c!(b"wonmonospace")),
                (3623, c!(b"wowaenthai")), (9394, c!(b"wparen")), (7832, c!(b"wring")), (695, c!(b"wsuperior")),
                (653, c!(b"wturned")), (447, c!(b"wynn")), (120, c!(b"x")), (829, c!(b"xabovecmb")),
                (12562, c!(b"xbopomofo")), (9447, c!(b"xcircle")), (7821, c!(b"xdieresis")),
                (7819, c!(b"xdotaccent")), (1389, c!(b"xeharmenian")), (958, c!(b"xi")), (65368, c!(b"xmonospace")),
                (9395, c!(b"xparen")), (739, c!(b"xsuperior")), (121, c!(b"y")), (13134, c!(b"yaadosquare")),
                (2479, c!(b"yabengali")), (253, c!(b"yacute")), (2351, c!(b"yadeva")), (12626, c!(b"yaekorean")),
                (2735, c!(b"yagujarati")), (2607, c!(b"yagurmukhi")), (12420, c!(b"yahiragana")),
                (12516, c!(b"yakatakana")), (65428, c!(b"yakatakanahalfwidth")), (12625, c!(b"yakorean")),
                (3662, c!(b"yamakkanthai")), (12419, c!(b"yasmallhiragana")), (12515, c!(b"yasmallkatakana")),
                (65388, c!(b"yasmallkatakanahalfwidth")), (1123, c!(b"yatcyrillic")), (9448, c!(b"ycircle")),
                (375, c!(b"ycircumflex")), (255, c!(b"ydieresis")), (7823, c!(b"ydotaccent")),
                (7925, c!(b"ydotbelow")), (1610, c!(b"yeharabic")), (1746, c!(b"yehbarreearabic")),
                (64431, c!(b"yehbarreefinalarabic")), (65266, c!(b"yehfinalarabic")),
                (1574, c!(b"yehhamzaabovearabic")), (65162, c!(b"yehhamzaabovefinalarabic")),
                (65163, c!(b"yehhamzaaboveinitialarabic")), (65164, c!(b"yehhamzaabovemedialarabic")),
                (65267, c!(b"yehinitialarabic")), (65268, c!(b"yehmedialarabic")),
                (64733, c!(b"yehmeeminitialarabic")), (64600, c!(b"yehmeemisolatedarabic")),
                (64660, c!(b"yehnoonfinalarabic")), (1745, c!(b"yehthreedotsbelowarabic")), (12630, c!(b"yekorean")),
                (165, c!(b"yen")), (65509, c!(b"yenmonospace")), (12629, c!(b"yeokorean")),
                (12678, c!(b"yeorinhieuhkorean")), (1450, c!(b"yerahbenyomohebrew")),
                (1450, c!(b"yerahbenyomolefthebrew")), (1099, c!(b"yericyrillic")),
                (1273, c!(b"yerudieresiscyrillic")), (12673, c!(b"yesieungkorean")),
                (12675, c!(b"yesieungpansioskorean")), (12674, c!(b"yesieungsioskorean")),
                (1434, c!(b"yetivhebrew")), (7923, c!(b"ygrave")), (436, c!(b"yhook")), (7927, c!(b"yhookabove")),
                (1397, c!(b"yiarmenian")), (1111, c!(b"yicyrillic")), (12642, c!(b"yikorean")),
                (9775, c!(b"yinyang")), (1410, c!(b"yiwnarmenian")), (65369, c!(b"ymonospace")), (1497, c!(b"yod")),
                (64313, c!(b"yoddagesh")), (64313, c!(b"yoddageshhebrew")), (1497, c!(b"yodhebrew")),
                (1522, c!(b"yodyodhebrew")), (64287, c!(b"yodyodpatahhebrew")), (12424, c!(b"yohiragana")),
                (12681, c!(b"yoikorean")), (12520, c!(b"yokatakana")), (65430, c!(b"yokatakanahalfwidth")),
                (12635, c!(b"yokorean")), (12423, c!(b"yosmallhiragana")), (12519, c!(b"yosmallkatakana")),
                (65390, c!(b"yosmallkatakanahalfwidth")), (1011, c!(b"yotgreek")), (12680, c!(b"yoyaekorean")),
                (12679, c!(b"yoyakorean")), (3618, c!(b"yoyakthai")), (3597, c!(b"yoyingthai")),
                (9396, c!(b"yparen")), (890, c!(b"ypogegrammeni")), (837, c!(b"ypogegrammenigreekcmb")),
                (422, c!(b"yr")), (7833, c!(b"yring")), (696, c!(b"ysuperior")), (7929, c!(b"ytilde")),
                (654, c!(b"yturned")), (12422, c!(b"yuhiragana")), (12684, c!(b"yuikorean")),
                (12518, c!(b"yukatakana")), (65429, c!(b"yukatakanahalfwidth")), (12640, c!(b"yukorean")),
                (1131, c!(b"yusbigcyrillic")), (1133, c!(b"yusbigiotifiedcyrillic")),
                (1127, c!(b"yuslittlecyrillic")), (1129, c!(b"yuslittleiotifiedcyrillic")),
                (12421, c!(b"yusmallhiragana")), (12517, c!(b"yusmallkatakana")),
                (65389, c!(b"yusmallkatakanahalfwidth")), (12683, c!(b"yuyekorean")), (12682, c!(b"yuyeokorean")),
                (2527, c!(b"yyabengali")), (2399, c!(b"yyadeva")), (122, c!(b"z")), (1382, c!(b"zaarmenian")),
                (378, c!(b"zacute")), (2395, c!(b"zadeva")), (2651, c!(b"zagurmukhi")), (1592, c!(b"zaharabic")),
                (65222, c!(b"zahfinalarabic")), (65223, c!(b"zahinitialarabic")), (12374, c!(b"zahiragana")),
                (65224, c!(b"zahmedialarabic")), (1586, c!(b"zainarabic")), (65200, c!(b"zainfinalarabic")),
                (12470, c!(b"zakatakana")), (1429, c!(b"zaqefgadolhebrew")), (1428, c!(b"zaqefqatanhebrew")),
                (1432, c!(b"zarqahebrew")), (1494, c!(b"zayin")), (64310, c!(b"zayindagesh")),
                (64310, c!(b"zayindageshhebrew")), (1494, c!(b"zayinhebrew")), (12567, c!(b"zbopomofo")),
                (382, c!(b"zcaron")), (9449, c!(b"zcircle")), (7825, c!(b"zcircumflex")), (657, c!(b"zcurl")),
                (380, c!(b"zdot")), (380, c!(b"zdotaccent")), (7827, c!(b"zdotbelow")), (1079, c!(b"zecyrillic")),
                (1177, c!(b"zedescendercyrillic")), (1247, c!(b"zedieresiscyrillic")), (12380, c!(b"zehiragana")),
                (12476, c!(b"zekatakana")), (48, c!(b"zero")), (1632, c!(b"zeroarabic")), (2534, c!(b"zerobengali")),
                (2406, c!(b"zerodeva")), (2790, c!(b"zerogujarati")), (2662, c!(b"zerogurmukhi")),
                (1632, c!(b"zerohackarabic")), (8320, c!(b"zeroinferior")), (65296, c!(b"zeromonospace")),
                (63280, c!(b"zerooldstyle")), (1776, c!(b"zeropersian")), (8304, c!(b"zerosuperior")),
                (3664, c!(b"zerothai")), (65279, c!(b"zerowidthjoiner")), (8204, c!(b"zerowidthnonjoiner")),
                (8203, c!(b"zerowidthspace")), (950, c!(b"zeta")), (12563, c!(b"zhbopomofo")),
                (1386, c!(b"zhearmenian")), (1218, c!(b"zhebrevecyrillic")), (1078, c!(b"zhecyrillic")),
                (1175, c!(b"zhedescendercyrillic")), (1245, c!(b"zhedieresiscyrillic")), (12376, c!(b"zihiragana")),
                (12472, c!(b"zikatakana")), (1454, c!(b"zinorhebrew")), (7829, c!(b"zlinebelow")),
                (65370, c!(b"zmonospace")), (12382, c!(b"zohiragana")), (12478, c!(b"zokatakana")),
                (9397, c!(b"zparen")), (656, c!(b"zretroflexhook")), (438, c!(b"zstroke")),
                (12378, c!(b"zuhiragana")), (12474, c!(b"zukatakana")), (123, c!(b"{")), (124, c!(b"|")),
                (125, c!(b"}")), (126, c!(b"~")),
            ];
            for (i, &(u, name)) in (0..).zip(&ROWS) {
                self.memory.set(self.nameToUnicodeTab.at(i).u(), u);
                self.memory.set(self.nameToUnicodeTab.at(i).name(), name);
            }
        }
        {
            static ROWS: [(u32, u32, u32, u32); 60] = [
                (10, 10, 10, 1), (12, 13, 12, 1), (32, 126, 32, 1), (160, 160, 32, 1), (161, 255, 161, 1),
                (268, 268, 67, 1), (269, 269, 99, 1), (305, 305, 105, 1), (321, 321, 76, 1), (322, 322, 108, 1),
                (338, 338, 20293, 2), (339, 339, 28517, 2), (352, 352, 83, 1), (353, 353, 115, 1), (376, 376, 89, 1),
                (381, 381, 90, 1), (382, 382, 122, 1), (710, 710, 94, 1), (730, 730, 176, 1), (732, 732, 126, 1),
                (8208, 8208, 45, 1), (8211, 8211, 45, 1), (8212, 8212, 11565, 2), (8216, 8216, 96, 1),
                (8217, 8217, 39, 1), (8218, 8218, 44, 1), (8220, 8220, 34, 1), (8221, 8221, 34, 1),
                (8222, 8222, 11308, 2), (8226, 8226, 183, 1), (8230, 8230, 3026478, 3), (8249, 8249, 60, 1),
                (8250, 8250, 62, 1), (8260, 8260, 47, 1), (8482, 8482, 21581, 2), (8722, 8722, 45, 1),
                (63225, 63225, 76, 1), (63226, 63226, 20293, 2), (63228, 63228, 176, 1), (63229, 63229, 83, 1),
                (63230, 63230, 126, 1), (63231, 63231, 90, 1), (63265, 63265, 33, 1), (63268, 63268, 36, 1),
                (63270, 63270, 38, 1), (63280, 63289, 48, 1), (63295, 63295, 63, 1), (63329, 63354, 65, 1),
                (63393, 63394, 161, 1), (63423, 63423, 191, 1), (63456, 63478, 192, 1), (63480, 63486, 216, 1),
                (63487, 63487, 89, 1), (64256, 64256, 26214, 2), (64257, 64257, 26217, 2), (64258, 64258, 26220, 2),
                (64259, 64259, 6710889, 3), (64260, 64260, 6710892, 3), (64261, 64261, 29556, 2),
                (64262, 64262, 29556, 2),
            ];
            for (i, &(start, end, code, nBytes)) in (0..).zip(&ROWS) {
                self.memory.set(self.latin1UnicodeMapRanges.at(i).start(), start);
                self.memory.set(self.latin1UnicodeMapRanges.at(i).end(), end);
                self.memory.set(self.latin1UnicodeMapRanges.at(i).code(), code);
                self.memory.set(self.latin1UnicodeMapRanges.at(i).nBytes(), nBytes);
            }
        }
        {
            static ROWS: [(u32, u32, u32, u32); 132] = [
                (10, 10, 10, 1), (12, 13, 12, 1), (32, 95, 32, 1), (97, 126, 97, 1), (160, 160, 32, 1),
                (166, 166, 124, 1), (169, 169, 2646825, 3), (174, 174, 2642473, 3), (183, 183, 42, 1),
                (188, 188, 3223348, 3), (189, 189, 3223346, 3), (190, 190, 3354420, 3), (192, 192, 65, 1),
                (193, 193, 65, 1), (194, 194, 65, 1), (195, 195, 65, 1), (196, 196, 65, 1), (197, 197, 65, 1),
                (198, 198, 16709, 2), (199, 199, 67, 1), (200, 200, 69, 1), (201, 201, 69, 1), (202, 202, 69, 1),
                (203, 203, 69, 1), (204, 204, 73, 1), (205, 205, 73, 1), (206, 206, 73, 1), (207, 207, 73, 1),
                (209, 210, 78, 1), (211, 211, 79, 1), (212, 212, 79, 1), (213, 213, 79, 1), (214, 214, 79, 1),
                (215, 215, 120, 1), (216, 216, 79, 1), (217, 217, 85, 1), (218, 218, 85, 1), (219, 219, 85, 1),
                (220, 220, 85, 1), (221, 221, 89, 1), (224, 224, 97, 1), (225, 225, 97, 1), (226, 226, 97, 1),
                (227, 227, 97, 1), (228, 228, 97, 1), (229, 229, 97, 1), (230, 230, 24933, 2), (231, 231, 99, 1),
                (232, 232, 101, 1), (233, 233, 101, 1), (234, 234, 101, 1), (235, 235, 101, 1), (236, 236, 105, 1),
                (237, 237, 105, 1), (238, 238, 105, 1), (239, 239, 105, 1), (241, 242, 110, 1), (243, 243, 111, 1),
                (244, 244, 111, 1), (245, 245, 111, 1), (246, 246, 111, 1), (247, 247, 47, 1), (248, 248, 111, 1),
                (249, 249, 117, 1), (250, 250, 117, 1), (251, 251, 117, 1), (252, 252, 117, 1), (253, 253, 121, 1),
                (255, 255, 121, 1), (305, 305, 105, 1), (321, 321, 76, 1), (338, 338, 20293, 2),
                (339, 339, 28517, 2), (352, 352, 83, 1), (376, 376, 89, 1), (381, 381, 90, 1), (8211, 8211, 45, 1),
                (8212, 8212, 11565, 2), (8216, 8216, 96, 1), (8217, 8217, 39, 1), (8220, 8220, 34, 1),
                (8221, 8221, 34, 1), (8226, 8226, 42, 1), (8230, 8230, 3026478, 3), (8482, 8482, 21581, 2),
                (8722, 8722, 45, 1), (63225, 63225, 76, 1), (63226, 63226, 20293, 2), (63229, 63229, 83, 1),
                (63230, 63230, 126, 1), (63231, 63231, 90, 1), (63265, 63265, 33, 1), (63268, 63268, 36, 1),
                (63270, 63270, 38, 1), (63280, 63289, 48, 1), (63295, 63295, 63, 1), (63329, 63354, 65, 1),
                (63456, 63456, 65, 1), (63457, 63457, 65, 1), (63458, 63458, 65, 1), (63459, 63459, 65, 1),
                (63460, 63460, 65, 1), (63461, 63461, 65, 1), (63462, 63462, 16709, 2), (63463, 63463, 67, 1),
                (63464, 63464, 69, 1), (63465, 63465, 69, 1), (63466, 63466, 69, 1), (63467, 63467, 69, 1),
                (63468, 63468, 73, 1), (63469, 63469, 73, 1), (63470, 63470, 73, 1), (63471, 63471, 73, 1),
                (63473, 63474, 78, 1), (63475, 63475, 79, 1), (63476, 63476, 79, 1), (63477, 63477, 79, 1),
                (63478, 63478, 79, 1), (63480, 63480, 79, 1), (63481, 63481, 85, 1), (63482, 63482, 85, 1),
                (63483, 63483, 85, 1), (63484, 63484, 85, 1), (63485, 63485, 89, 1), (63487, 63487, 89, 1),
                (64256, 64256, 26214, 2), (64257, 64257, 26217, 2), (64258, 64258, 26220, 2),
                (64259, 64259, 6710889, 3), (64260, 64260, 6710892, 3), (64261, 64261, 29556, 2),
                (64262, 64262, 29556, 2),
            ];
            for (i, &(start, end, code, nBytes)) in (0..).zip(&ROWS) {
                self.memory.set(self.ascii7UnicodeMapRanges.at(i).start(), start);
                self.memory.set(self.ascii7UnicodeMapRanges.at(i).end(), end);
                self.memory.set(self.ascii7UnicodeMapRanges.at(i).code(), code);
                self.memory.set(self.ascii7UnicodeMapRanges.at(i).nBytes(), nBytes);
            }
        }
        {
            static ROWS: [(u32, u32, u32, u32); 121] = [
                (32, 33, 32, 1), (35, 35, 35, 1), (37, 38, 37, 1), (40, 41, 40, 1), (43, 44, 43, 1), (46, 63, 46, 1),
                (91, 91, 91, 1), (93, 93, 93, 1), (95, 95, 95, 1), (123, 125, 123, 1), (172, 172, 216, 1),
                (176, 177, 176, 1), (181, 181, 109, 1), (215, 215, 180, 1), (247, 247, 184, 1), (402, 402, 166, 1),
                (913, 914, 65, 1), (915, 915, 71, 1), (917, 917, 69, 1), (918, 918, 90, 1), (919, 919, 72, 1),
                (920, 920, 81, 1), (921, 921, 73, 1), (922, 925, 75, 1), (926, 926, 88, 1), (927, 928, 79, 1),
                (929, 929, 82, 1), (931, 933, 83, 1), (934, 934, 70, 1), (935, 935, 67, 1), (936, 936, 89, 1),
                (945, 946, 97, 1), (947, 947, 103, 1), (948, 949, 100, 1), (950, 950, 122, 1), (951, 951, 104, 1),
                (952, 952, 113, 1), (953, 953, 105, 1), (954, 955, 107, 1), (957, 957, 110, 1), (958, 958, 120, 1),
                (959, 960, 111, 1), (961, 961, 114, 1), (962, 962, 86, 1), (963, 965, 115, 1), (966, 966, 102, 1),
                (967, 967, 99, 1), (968, 968, 121, 1), (969, 969, 119, 1), (977, 977, 74, 1), (978, 978, 161, 1),
                (981, 981, 106, 1), (982, 982, 118, 1), (8226, 8226, 183, 1), (8230, 8230, 188, 1),
                (8242, 8242, 162, 1), (8243, 8243, 178, 1), (8260, 8260, 164, 1), (8465, 8465, 193, 1),
                (8472, 8472, 195, 1), (8476, 8476, 194, 1), (8486, 8486, 87, 1), (8501, 8501, 192, 1),
                (8592, 8595, 172, 1), (8596, 8596, 171, 1), (8629, 8629, 191, 1), (8656, 8659, 220, 1),
                (8660, 8660, 219, 1), (8704, 8704, 34, 1), (8706, 8706, 182, 1), (8707, 8707, 36, 1),
                (8709, 8709, 198, 1), (8710, 8710, 68, 1), (8711, 8711, 209, 1), (8712, 8713, 206, 1),
                (8715, 8715, 39, 1), (8719, 8719, 213, 1), (8721, 8721, 229, 1), (8722, 8722, 45, 1),
                (8727, 8727, 42, 1), (8730, 8730, 214, 1), (8733, 8733, 181, 1), (8734, 8734, 165, 1),
                (8736, 8736, 208, 1), (8743, 8744, 217, 1), (8745, 8746, 199, 1), (8747, 8747, 242, 1),
                (8756, 8756, 92, 1), (8764, 8764, 126, 1), (8773, 8773, 64, 1), (8776, 8776, 187, 1),
                (8800, 8801, 185, 1), (8804, 8804, 163, 1), (8805, 8805, 179, 1), (8834, 8834, 204, 1),
                (8835, 8835, 201, 1), (8836, 8836, 203, 1), (8838, 8838, 205, 1), (8839, 8839, 202, 1),
                (8853, 8853, 197, 1), (8855, 8855, 196, 1), (8869, 8869, 94, 1), (8901, 8901, 215, 1),
                (8992, 8992, 243, 1), (8993, 8993, 245, 1), (9001, 9001, 225, 1), (9002, 9002, 241, 1),
                (9674, 9674, 224, 1), (9824, 9824, 170, 1), (9827, 9827, 167, 1), (9829, 9829, 169, 1),
                (9830, 9830, 168, 1), (63193, 63193, 211, 1), (63194, 63194, 210, 1), (63195, 63195, 212, 1),
                (63717, 63717, 96, 1), (63718, 63719, 189, 1), (63720, 63722, 226, 1), (63723, 63732, 230, 1),
                (63733, 63733, 244, 1), (63734, 63742, 246, 1),
            ];
            for (i, &(start, end, code, nBytes)) in (0..).zip(&ROWS) {
                self.memory.set(self.symbolUnicodeMapRanges.at(i).start(), start);
                self.memory.set(self.symbolUnicodeMapRanges.at(i).end(), end);
                self.memory.set(self.symbolUnicodeMapRanges.at(i).code(), code);
                self.memory.set(self.symbolUnicodeMapRanges.at(i).nBytes(), nBytes);
            }
        }
        {
            static ROWS: [(u32, u32, u32, u32); 30] = [
                (32, 32, 32, 1), (8594, 8594, 213, 1), (8596, 8597, 214, 1), (9312, 9321, 172, 1),
                (9632, 9632, 110, 1), (9650, 9650, 115, 1), (9660, 9660, 116, 1), (9670, 9670, 117, 1),
                (9679, 9679, 108, 1), (9687, 9687, 119, 1), (9733, 9733, 72, 1), (9742, 9742, 37, 1),
                (9755, 9755, 42, 1), (9758, 9758, 43, 1), (9824, 9824, 171, 1), (9827, 9827, 168, 1),
                (9829, 9829, 170, 1), (9830, 9830, 169, 1), (9985, 9988, 33, 1), (9990, 9993, 38, 1),
                (9996, 10023, 44, 1), (10025, 10059, 73, 1), (10061, 10061, 109, 1), (10063, 10066, 111, 1),
                (10070, 10070, 118, 1), (10072, 10078, 120, 1), (10081, 10087, 161, 1), (10102, 10132, 182, 1),
                (10136, 10159, 216, 1), (10161, 10174, 241, 1),
            ];
            for (i, &(start, end, code, nBytes)) in (0..).zip(&ROWS) {
                self.memory.set(self.zapfDingbatsUnicodeMapRanges.at(i).start(), start);
                self.memory.set(self.zapfDingbatsUnicodeMapRanges.at(i).end(), end);
                self.memory.set(self.zapfDingbatsUnicodeMapRanges.at(i).code(), code);
                self.memory.set(self.zapfDingbatsUnicodeMapRanges.at(i).nBytes(), nBytes);
            }
        }
        {
            static ROWS: [u32; 47] = [
                1442906112, 872480768, 402718720, 180420608, 86048768, 35717120, 1442906112, 1409351680, 1208025088,
                939589632, 805371904, 604045312, 469827584, 369164288, 1442906112, 1409351680, 1359020032,
                1208025088, 939589632, 872480768, 805371904, 671154176, 604045312, 570490880, 469827584, 402718720,
                369164288, 335609856, 302055424, 285278208, 180420608, 163643392, 144769024, 86048768, 71368704,
                44105728, 35717120, 21037056, 17891328, 8716288, 4784128, 2424832, 1376256, 589824, 327680, 65536,
                1442906112,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.JArithmeticDecoder_qeTab.at(i), value);
            }
        }
        {
            static ROWS: [i32; 47] = [
                1, 2, 3, 4, 5, 38, 7, 8, 9, 10, 11, 12, 13, 29, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
                28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 45, 46,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.JArithmeticDecoder_nmpsTab.at(i), value);
            }
        }
        {
            static ROWS: [i32; 47] = [
                1, 6, 9, 12, 29, 33, 6, 14, 14, 14, 17, 18, 20, 21, 14, 14, 15, 16, 17, 18, 19, 19, 20, 21, 22, 23,
                24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 46,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.JArithmeticDecoder_nlpsTab.at(i), value);
            }
        }
        self.memory.set(self.JArithmeticDecoder_switchTab.at(0), 1);
        self.memory.set(self.JArithmeticDecoder_switchTab.at(6), 1);
        self.memory.set(self.JArithmeticDecoder_switchTab.at(14), 1);
        {
            static ROWS: [(i16, i16); 128] = [
                (-1, -1), (-1, -1), (7, 8), (7, 7), (6, 6), (6, 6), (6, 5), (6, 5), (4, 0), (4, 0), (4, 0), (4, 0),
                (4, 0), (4, 0), (4, 0), (4, 0), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1),
                (3, 1), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1), (3, 4), (3, 4), (3, 4), (3, 4),
                (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4),
                (3, 3), (3, 3), (3, 3), (3, 3), (3, 3), (3, 3), (3, 3), (3, 3), (3, 3), (3, 3), (3, 3), (3, 3),
                (3, 3), (3, 3), (3, 3), (3, 3), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2),
                (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2),
                (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2),
                (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2),
                (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2),
                (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2),
            ];
            for (i, &(bits, n)) in (0..).zip(&ROWS) {
                self.memory.set(self.twoDimTab1.at(i).bits(), bits);
                self.memory.set(self.twoDimTab1.at(i).n(), n);
            }
        }
        {
            static ROWS: [(i16, i16); 32] = [
                (-1, -1), (12, -2), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1),
                (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (11, 1792), (11, 1792), (12, 1984),
                (12, 2048), (12, 2112), (12, 2176), (12, 2240), (12, 2304), (11, 1856), (11, 1856), (11, 1920),
                (11, 1920), (12, 2368), (12, 2432), (12, 2496), (12, 2560),
            ];
            for (i, &(bits, n)) in (0..).zip(&ROWS) {
                self.memory.set(self.whiteTab1.at(i).bits(), bits);
                self.memory.set(self.whiteTab1.at(i).n(), n);
            }
        }
        {
            static ROWS: [(i16, i16); 512] = [
                (-1, -1), (-1, -1), (-1, -1), (-1, -1), (8, 29), (8, 29), (8, 30), (8, 30), (8, 45), (8, 45),
                (8, 46), (8, 46), (7, 22), (7, 22), (7, 22), (7, 22), (7, 23), (7, 23), (7, 23), (7, 23), (8, 47),
                (8, 47), (8, 48), (8, 48), (6, 13), (6, 13), (6, 13), (6, 13), (6, 13), (6, 13), (6, 13), (6, 13),
                (7, 20), (7, 20), (7, 20), (7, 20), (8, 33), (8, 33), (8, 34), (8, 34), (8, 35), (8, 35), (8, 36),
                (8, 36), (8, 37), (8, 37), (8, 38), (8, 38), (7, 19), (7, 19), (7, 19), (7, 19), (8, 31), (8, 31),
                (8, 32), (8, 32), (6, 1), (6, 1), (6, 1), (6, 1), (6, 1), (6, 1), (6, 1), (6, 1), (6, 12), (6, 12),
                (6, 12), (6, 12), (6, 12), (6, 12), (6, 12), (6, 12), (8, 53), (8, 53), (8, 54), (8, 54), (7, 26),
                (7, 26), (7, 26), (7, 26), (8, 39), (8, 39), (8, 40), (8, 40), (8, 41), (8, 41), (8, 42), (8, 42),
                (8, 43), (8, 43), (8, 44), (8, 44), (7, 21), (7, 21), (7, 21), (7, 21), (7, 28), (7, 28), (7, 28),
                (7, 28), (8, 61), (8, 61), (8, 62), (8, 62), (8, 63), (8, 63), (8, 0), (8, 0), (8, 320), (8, 320),
                (8, 384), (8, 384), (5, 10), (5, 10), (5, 10), (5, 10), (5, 10), (5, 10), (5, 10), (5, 10), (5, 10),
                (5, 10), (5, 10), (5, 10), (5, 10), (5, 10), (5, 10), (5, 10), (5, 11), (5, 11), (5, 11), (5, 11),
                (5, 11), (5, 11), (5, 11), (5, 11), (5, 11), (5, 11), (5, 11), (5, 11), (5, 11), (5, 11), (5, 11),
                (5, 11), (7, 27), (7, 27), (7, 27), (7, 27), (8, 59), (8, 59), (8, 60), (8, 60), (9, 1472),
                (9, 1536), (9, 1600), (9, 1728), (7, 18), (7, 18), (7, 18), (7, 18), (7, 24), (7, 24), (7, 24),
                (7, 24), (8, 49), (8, 49), (8, 50), (8, 50), (8, 51), (8, 51), (8, 52), (8, 52), (7, 25), (7, 25),
                (7, 25), (7, 25), (8, 55), (8, 55), (8, 56), (8, 56), (8, 57), (8, 57), (8, 58), (8, 58), (6, 192),
                (6, 192), (6, 192), (6, 192), (6, 192), (6, 192), (6, 192), (6, 192), (6, 1664), (6, 1664),
                (6, 1664), (6, 1664), (6, 1664), (6, 1664), (6, 1664), (6, 1664), (8, 448), (8, 448), (8, 512),
                (8, 512), (9, 704), (9, 768), (8, 640), (8, 640), (8, 576), (8, 576), (9, 832), (9, 896), (9, 960),
                (9, 1024), (9, 1088), (9, 1152), (9, 1216), (9, 1280), (9, 1344), (9, 1408), (7, 256), (7, 256),
                (7, 256), (7, 256), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2),
                (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2),
                (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 3), (4, 3),
                (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3),
                (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3),
                (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (5, 128), (5, 128), (5, 128), (5, 128), (5, 128),
                (5, 128), (5, 128), (5, 128), (5, 128), (5, 128), (5, 128), (5, 128), (5, 128), (5, 128), (5, 128),
                (5, 128), (5, 8), (5, 8), (5, 8), (5, 8), (5, 8), (5, 8), (5, 8), (5, 8), (5, 8), (5, 8), (5, 8),
                (5, 8), (5, 8), (5, 8), (5, 8), (5, 8), (5, 9), (5, 9), (5, 9), (5, 9), (5, 9), (5, 9), (5, 9),
                (5, 9), (5, 9), (5, 9), (5, 9), (5, 9), (5, 9), (5, 9), (5, 9), (5, 9), (6, 16), (6, 16), (6, 16),
                (6, 16), (6, 16), (6, 16), (6, 16), (6, 16), (6, 17), (6, 17), (6, 17), (6, 17), (6, 17), (6, 17),
                (6, 17), (6, 17), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4),
                (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4),
                (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 5), (4, 5),
                (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5),
                (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5),
                (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (6, 14), (6, 14), (6, 14), (6, 14), (6, 14), (6, 14),
                (6, 14), (6, 14), (6, 15), (6, 15), (6, 15), (6, 15), (6, 15), (6, 15), (6, 15), (6, 15), (5, 64),
                (5, 64), (5, 64), (5, 64), (5, 64), (5, 64), (5, 64), (5, 64), (5, 64), (5, 64), (5, 64), (5, 64),
                (5, 64), (5, 64), (5, 64), (5, 64), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6),
                (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6),
                (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6),
                (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7),
                (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7),
                (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7),
            ];
            for (i, &(bits, n)) in (0..).zip(&ROWS) {
                self.memory.set(self.whiteTab2.at(i).bits(), bits);
                self.memory.set(self.whiteTab2.at(i).n(), n);
            }
        }
        {
            static ROWS: [(i16, i16); 128] = [
                (-1, -1), (-1, -1), (12, -2), (12, -2), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1),
                (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1),
                (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1),
                (-1, -1), (-1, -1), (11, 1792), (11, 1792), (11, 1792), (11, 1792), (12, 1984), (12, 1984),
                (12, 2048), (12, 2048), (12, 2112), (12, 2112), (12, 2176), (12, 2176), (12, 2240), (12, 2240),
                (12, 2304), (12, 2304), (11, 1856), (11, 1856), (11, 1856), (11, 1856), (11, 1920), (11, 1920),
                (11, 1920), (11, 1920), (12, 2368), (12, 2368), (12, 2432), (12, 2432), (12, 2496), (12, 2496),
                (12, 2560), (12, 2560), (10, 18), (10, 18), (10, 18), (10, 18), (10, 18), (10, 18), (10, 18),
                (10, 18), (12, 52), (12, 52), (13, 640), (13, 704), (13, 768), (13, 832), (12, 55), (12, 55),
                (12, 56), (12, 56), (13, 1280), (13, 1344), (13, 1408), (13, 1472), (12, 59), (12, 59), (12, 60),
                (12, 60), (13, 1536), (13, 1600), (11, 24), (11, 24), (11, 24), (11, 24), (11, 25), (11, 25),
                (11, 25), (11, 25), (13, 1664), (13, 1728), (12, 320), (12, 320), (12, 384), (12, 384), (12, 448),
                (12, 448), (13, 512), (13, 576), (12, 53), (12, 53), (12, 54), (12, 54), (13, 896), (13, 960),
                (13, 1024), (13, 1088), (13, 1152), (13, 1216), (10, 64), (10, 64), (10, 64), (10, 64), (10, 64),
                (10, 64), (10, 64), (10, 64),
            ];
            for (i, &(bits, n)) in (0..).zip(&ROWS) {
                self.memory.set(self.blackTab1.at(i).bits(), bits);
                self.memory.set(self.blackTab1.at(i).n(), n);
            }
        }
        {
            static ROWS: [(i16, i16); 192] = [
                (8, 13), (8, 13), (8, 13), (8, 13), (8, 13), (8, 13), (8, 13), (8, 13), (8, 13), (8, 13), (8, 13),
                (8, 13), (8, 13), (8, 13), (8, 13), (8, 13), (11, 23), (11, 23), (12, 50), (12, 51), (12, 44),
                (12, 45), (12, 46), (12, 47), (12, 57), (12, 58), (12, 61), (12, 256), (10, 16), (10, 16), (10, 16),
                (10, 16), (10, 17), (10, 17), (10, 17), (10, 17), (12, 48), (12, 49), (12, 62), (12, 63), (12, 30),
                (12, 31), (12, 32), (12, 33), (12, 40), (12, 41), (11, 22), (11, 22), (8, 14), (8, 14), (8, 14),
                (8, 14), (8, 14), (8, 14), (8, 14), (8, 14), (8, 14), (8, 14), (8, 14), (8, 14), (8, 14), (8, 14),
                (8, 14), (8, 14), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10),
                (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10),
                (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10),
                (7, 10), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11),
                (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11),
                (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11),
                (9, 15), (9, 15), (9, 15), (9, 15), (9, 15), (9, 15), (9, 15), (9, 15), (12, 128), (12, 192),
                (12, 26), (12, 27), (12, 28), (12, 29), (11, 19), (11, 19), (11, 20), (11, 20), (12, 34), (12, 35),
                (12, 36), (12, 37), (12, 38), (12, 39), (11, 21), (11, 21), (12, 42), (12, 43), (10, 0), (10, 0),
                (10, 0), (10, 0), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12),
                (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12),
                (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12),
                (7, 12),
            ];
            for (i, &(bits, n)) in (0..).zip(&ROWS) {
                self.memory.set(self.blackTab2.at(i).bits(), bits);
                self.memory.set(self.blackTab2.at(i).n(), n);
            }
        }
        {
            static ROWS: [(i16, i16); 64] = [
                (-1, -1), (-1, -1), (-1, -1), (-1, -1), (6, 9), (6, 8), (5, 7), (5, 7), (4, 6), (4, 6), (4, 6),
                (4, 6), (4, 5), (4, 5), (4, 5), (4, 5), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1),
                (3, 1), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (2, 3), (2, 3), (2, 3),
                (2, 3), (2, 3), (2, 3), (2, 3), (2, 3), (2, 3), (2, 3), (2, 3), (2, 3), (2, 3), (2, 3), (2, 3),
                (2, 3), (2, 2), (2, 2), (2, 2), (2, 2), (2, 2), (2, 2), (2, 2), (2, 2), (2, 2), (2, 2), (2, 2),
                (2, 2), (2, 2), (2, 2), (2, 2), (2, 2),
            ];
            for (i, &(bits, n)) in (0..).zip(&ROWS) {
                self.memory.set(self.blackTab3.at(i).bits(), bits);
                self.memory.set(self.blackTab3.at(i).n(), n);
            }
        }
        self.memory.set(self.contextSize.at(0), 16);
        self.memory.set(self.contextSize.at(1), 13);
        self.memory.set(self.contextSize.at(2), 10);
        self.memory.set(self.contextSize.at(3), 10);
        self.memory.set(self.refContextSize.at(0), 13);
        self.memory.set(self.refContextSize.at(1), 10);
        self.memory.set(self.huffTableA.at(0).prefixLen(), 1);
        self.memory.set(self.huffTableA.at(0).rangeLen(), 4);
        self.memory.set(self.huffTableA.at(1).val(), 16);
        self.memory.set(self.huffTableA.at(1).prefixLen(), 2);
        self.memory.set(self.huffTableA.at(1).rangeLen(), 8);
        self.memory.set(self.huffTableA.at(1).prefix(), 2);
        self.memory.set(self.huffTableA.at(2).val(), 272);
        self.memory.set(self.huffTableA.at(2).prefixLen(), 3);
        self.memory.set(self.huffTableA.at(2).rangeLen(), 16);
        self.memory.set(self.huffTableA.at(2).prefix(), 6);
        self.memory.set(self.huffTableA.at(3).val(), 65808);
        self.memory.set(self.huffTableA.at(3).prefixLen(), 3);
        self.memory.set(self.huffTableA.at(3).rangeLen(), 32);
        self.memory.set(self.huffTableA.at(3).prefix(), 7);
        self.memory.set(self.huffTableA.at(4).rangeLen(), 4294967295);
        self.memory.set(self.huffTableB.at(0).prefixLen(), 1);
        self.memory.set(self.huffTableB.at(1).val(), 1);
        self.memory.set(self.huffTableB.at(1).prefixLen(), 2);
        self.memory.set(self.huffTableB.at(1).prefix(), 2);
        self.memory.set(self.huffTableB.at(2).val(), 2);
        self.memory.set(self.huffTableB.at(2).prefixLen(), 3);
        self.memory.set(self.huffTableB.at(2).prefix(), 6);
        self.memory.set(self.huffTableB.at(3).val(), 3);
        self.memory.set(self.huffTableB.at(3).prefixLen(), 4);
        self.memory.set(self.huffTableB.at(3).rangeLen(), 3);
        self.memory.set(self.huffTableB.at(3).prefix(), 14);
        self.memory.set(self.huffTableB.at(4).val(), 11);
        self.memory.set(self.huffTableB.at(4).prefixLen(), 5);
        self.memory.set(self.huffTableB.at(4).rangeLen(), 6);
        self.memory.set(self.huffTableB.at(4).prefix(), 30);
        self.memory.set(self.huffTableB.at(5).val(), 75);
        self.memory.set(self.huffTableB.at(5).prefixLen(), 6);
        self.memory.set(self.huffTableB.at(5).rangeLen(), 32);
        self.memory.set(self.huffTableB.at(5).prefix(), 62);
        self.memory.set(self.huffTableB.at(6).prefixLen(), 6);
        self.memory.set(self.huffTableB.at(6).rangeLen(), 4294967294);
        self.memory.set(self.huffTableB.at(6).prefix(), 63);
        self.memory.set(self.huffTableB.at(7).rangeLen(), 4294967295);
        self.memory.set(self.huffTableC.at(0).prefixLen(), 1);
        self.memory.set(self.huffTableC.at(1).val(), 1);
        self.memory.set(self.huffTableC.at(1).prefixLen(), 2);
        self.memory.set(self.huffTableC.at(1).prefix(), 2);
        self.memory.set(self.huffTableC.at(2).val(), 2);
        self.memory.set(self.huffTableC.at(2).prefixLen(), 3);
        self.memory.set(self.huffTableC.at(2).prefix(), 6);
        self.memory.set(self.huffTableC.at(3).val(), 3);
        self.memory.set(self.huffTableC.at(3).prefixLen(), 4);
        self.memory.set(self.huffTableC.at(3).rangeLen(), 3);
        self.memory.set(self.huffTableC.at(3).prefix(), 14);
        self.memory.set(self.huffTableC.at(4).val(), 11);
        self.memory.set(self.huffTableC.at(4).prefixLen(), 5);
        self.memory.set(self.huffTableC.at(4).rangeLen(), 6);
        self.memory.set(self.huffTableC.at(4).prefix(), 30);
        self.memory.set(self.huffTableC.at(5).prefixLen(), 6);
        self.memory.set(self.huffTableC.at(5).rangeLen(), 4294967294);
        self.memory.set(self.huffTableC.at(5).prefix(), 62);
        self.memory.set(self.huffTableC.at(6).val(), 75);
        self.memory.set(self.huffTableC.at(6).prefixLen(), 7);
        self.memory.set(self.huffTableC.at(6).rangeLen(), 32);
        self.memory.set(self.huffTableC.at(6).prefix(), 254);
        self.memory.set(self.huffTableC.at(7).val(), -256);
        self.memory.set(self.huffTableC.at(7).prefixLen(), 8);
        self.memory.set(self.huffTableC.at(7).rangeLen(), 8);
        self.memory.set(self.huffTableC.at(7).prefix(), 254);
        self.memory.set(self.huffTableC.at(8).val(), -257);
        self.memory.set(self.huffTableC.at(8).prefixLen(), 8);
        self.memory.set(self.huffTableC.at(8).rangeLen(), 4294967293);
        self.memory.set(self.huffTableC.at(8).prefix(), 255);
        self.memory.set(self.huffTableC.at(9).rangeLen(), 4294967295);
        self.memory.set(self.huffTableD.at(0).val(), 1);
        self.memory.set(self.huffTableD.at(0).prefixLen(), 1);
        self.memory.set(self.huffTableD.at(1).val(), 2);
        self.memory.set(self.huffTableD.at(1).prefixLen(), 2);
        self.memory.set(self.huffTableD.at(1).prefix(), 2);
        self.memory.set(self.huffTableD.at(2).val(), 3);
        self.memory.set(self.huffTableD.at(2).prefixLen(), 3);
        self.memory.set(self.huffTableD.at(2).prefix(), 6);
        self.memory.set(self.huffTableD.at(3).val(), 4);
        self.memory.set(self.huffTableD.at(3).prefixLen(), 4);
        self.memory.set(self.huffTableD.at(3).rangeLen(), 3);
        self.memory.set(self.huffTableD.at(3).prefix(), 14);
        self.memory.set(self.huffTableD.at(4).val(), 12);
        self.memory.set(self.huffTableD.at(4).prefixLen(), 5);
        self.memory.set(self.huffTableD.at(4).rangeLen(), 6);
        self.memory.set(self.huffTableD.at(4).prefix(), 30);
        self.memory.set(self.huffTableD.at(5).val(), 76);
        self.memory.set(self.huffTableD.at(5).prefixLen(), 5);
        self.memory.set(self.huffTableD.at(5).rangeLen(), 32);
        self.memory.set(self.huffTableD.at(5).prefix(), 31);
        self.memory.set(self.huffTableD.at(6).rangeLen(), 4294967295);
        self.memory.set(self.huffTableE.at(0).val(), 1);
        self.memory.set(self.huffTableE.at(0).prefixLen(), 1);
        self.memory.set(self.huffTableE.at(1).val(), 2);
        self.memory.set(self.huffTableE.at(1).prefixLen(), 2);
        self.memory.set(self.huffTableE.at(1).prefix(), 2);
        self.memory.set(self.huffTableE.at(2).val(), 3);
        self.memory.set(self.huffTableE.at(2).prefixLen(), 3);
        self.memory.set(self.huffTableE.at(2).prefix(), 6);
        self.memory.set(self.huffTableE.at(3).val(), 4);
        self.memory.set(self.huffTableE.at(3).prefixLen(), 4);
        self.memory.set(self.huffTableE.at(3).rangeLen(), 3);
        self.memory.set(self.huffTableE.at(3).prefix(), 14);
        self.memory.set(self.huffTableE.at(4).val(), 12);
        self.memory.set(self.huffTableE.at(4).prefixLen(), 5);
        self.memory.set(self.huffTableE.at(4).rangeLen(), 6);
        self.memory.set(self.huffTableE.at(4).prefix(), 30);
        self.memory.set(self.huffTableE.at(5).val(), 76);
        self.memory.set(self.huffTableE.at(5).prefixLen(), 6);
        self.memory.set(self.huffTableE.at(5).rangeLen(), 32);
        self.memory.set(self.huffTableE.at(5).prefix(), 62);
        self.memory.set(self.huffTableE.at(6).val(), -255);
        self.memory.set(self.huffTableE.at(6).prefixLen(), 7);
        self.memory.set(self.huffTableE.at(6).rangeLen(), 8);
        self.memory.set(self.huffTableE.at(6).prefix(), 126);
        self.memory.set(self.huffTableE.at(7).val(), -256);
        self.memory.set(self.huffTableE.at(7).prefixLen(), 7);
        self.memory.set(self.huffTableE.at(7).rangeLen(), 4294967293);
        self.memory.set(self.huffTableE.at(7).prefix(), 127);
        self.memory.set(self.huffTableE.at(8).rangeLen(), 4294967295);
        self.memory.set(self.huffTableF.at(0).prefixLen(), 2);
        self.memory.set(self.huffTableF.at(0).rangeLen(), 7);
        self.memory.set(self.huffTableF.at(1).val(), 128);
        self.memory.set(self.huffTableF.at(1).prefixLen(), 3);
        self.memory.set(self.huffTableF.at(1).rangeLen(), 7);
        self.memory.set(self.huffTableF.at(1).prefix(), 2);
        self.memory.set(self.huffTableF.at(2).val(), 256);
        self.memory.set(self.huffTableF.at(2).prefixLen(), 3);
        self.memory.set(self.huffTableF.at(2).rangeLen(), 8);
        self.memory.set(self.huffTableF.at(2).prefix(), 3);
        self.memory.set(self.huffTableF.at(3).val(), -1024);
        self.memory.set(self.huffTableF.at(3).prefixLen(), 4);
        self.memory.set(self.huffTableF.at(3).rangeLen(), 9);
        self.memory.set(self.huffTableF.at(3).prefix(), 8);
        self.memory.set(self.huffTableF.at(4).val(), -512);
        self.memory.set(self.huffTableF.at(4).prefixLen(), 4);
        self.memory.set(self.huffTableF.at(4).rangeLen(), 8);
        self.memory.set(self.huffTableF.at(4).prefix(), 9);
        self.memory.set(self.huffTableF.at(5).val(), -256);
        self.memory.set(self.huffTableF.at(5).prefixLen(), 4);
        self.memory.set(self.huffTableF.at(5).rangeLen(), 7);
        self.memory.set(self.huffTableF.at(5).prefix(), 10);
        self.memory.set(self.huffTableF.at(6).val(), -32);
        self.memory.set(self.huffTableF.at(6).prefixLen(), 4);
        self.memory.set(self.huffTableF.at(6).rangeLen(), 5);
        self.memory.set(self.huffTableF.at(6).prefix(), 11);
        self.memory.set(self.huffTableF.at(7).val(), 512);
        self.memory.set(self.huffTableF.at(7).prefixLen(), 4);
        self.memory.set(self.huffTableF.at(7).rangeLen(), 9);
        self.memory.set(self.huffTableF.at(7).prefix(), 12);
        self.memory.set(self.huffTableF.at(8).val(), 1024);
        self.memory.set(self.huffTableF.at(8).prefixLen(), 4);
        self.memory.set(self.huffTableF.at(8).rangeLen(), 10);
        self.memory.set(self.huffTableF.at(8).prefix(), 13);
        self.memory.set(self.huffTableF.at(9).val(), -2048);
        self.memory.set(self.huffTableF.at(9).prefixLen(), 5);
        self.memory.set(self.huffTableF.at(9).rangeLen(), 10);
        self.memory.set(self.huffTableF.at(9).prefix(), 28);
        self.memory.set(self.huffTableF.at(10).val(), -128);
        self.memory.set(self.huffTableF.at(10).prefixLen(), 5);
        self.memory.set(self.huffTableF.at(10).rangeLen(), 6);
        self.memory.set(self.huffTableF.at(10).prefix(), 29);
        self.memory.set(self.huffTableF.at(11).val(), -64);
        self.memory.set(self.huffTableF.at(11).prefixLen(), 5);
        self.memory.set(self.huffTableF.at(11).rangeLen(), 5);
        self.memory.set(self.huffTableF.at(11).prefix(), 30);
        self.memory.set(self.huffTableF.at(12).val(), -2049);
        self.memory.set(self.huffTableF.at(12).prefixLen(), 6);
        self.memory.set(self.huffTableF.at(12).rangeLen(), 4294967293);
        self.memory.set(self.huffTableF.at(12).prefix(), 62);
        self.memory.set(self.huffTableF.at(13).val(), 2048);
        self.memory.set(self.huffTableF.at(13).prefixLen(), 6);
        self.memory.set(self.huffTableF.at(13).rangeLen(), 32);
        self.memory.set(self.huffTableF.at(13).prefix(), 63);
        self.memory.set(self.huffTableF.at(14).rangeLen(), 4294967295);
        {
            static ROWS: [(i32, u32, u32, u32); 16] = [
                (-512, 3, 8, 0), (256, 3, 8, 1), (512, 3, 9, 2), (1024, 3, 10, 3), (-1024, 4, 9, 8), (-256, 4, 7, 9),
                (-32, 4, 5, 10), (0, 4, 5, 11), (128, 4, 7, 12), (-128, 5, 6, 26), (-64, 5, 5, 27), (32, 5, 5, 28),
                (64, 5, 6, 29), (-1025, 5, 4294967293, 30), (2048, 5, 32, 31), (0, 0, 4294967295, 0),
            ];
            for (i, &(val, prefixLen, rangeLen, prefix)) in (0..).zip(&ROWS) {
                self.memory.set(self.huffTableG.at(i).val(), val);
                self.memory.set(self.huffTableG.at(i).prefixLen(), prefixLen);
                self.memory.set(self.huffTableG.at(i).rangeLen(), rangeLen);
                self.memory.set(self.huffTableG.at(i).prefix(), prefix);
            }
        }
        {
            static ROWS: [(u32, u32, u32, i32); 22] = [
                (2, 1, 0, 0), (2, 4294967294, 1, 0), (3, 4, 4, 4), (4, 0, 10, -1), (4, 4, 11, 22), (4, 5, 12, 38),
                (5, 0, 26, 2), (5, 6, 27, 70), (5, 7, 28, 134), (6, 0, 58, 3), (6, 1, 59, 20), (6, 7, 60, 262),
                (6, 10, 61, 646), (7, 0, 124, -2), (7, 8, 125, 390), (8, 3, 252, -15), (8, 1, 253, -5),
                (9, 1, 508, -7), (9, 0, 509, -3), (9, 4294967293, 510, -16), (9, 32, 511, 1670),
                (0, 4294967295, 0, 0),
            ];
            for (i, &(prefixLen, rangeLen, prefix, val)) in (0..).zip(&ROWS) {
                self.memory.set(self.huffTableH.at(i).prefixLen(), prefixLen);
                self.memory.set(self.huffTableH.at(i).rangeLen(), rangeLen);
                self.memory.set(self.huffTableH.at(i).prefix(), prefix);
                self.memory.set(self.huffTableH.at(i).val(), val);
            }
        }
        {
            static ROWS: [(u32, u32, i32, u32); 23] = [
                (2, 4294967294, 0, 0), (3, 1, -1, 2), (3, 1, 1, 3), (3, 5, 7, 4), (4, 1, -3, 10), (4, 5, 43, 11),
                (4, 6, 75, 12), (5, 1, 3, 26), (5, 7, 139, 27), (5, 8, 267, 28), (6, 1, 5, 58), (6, 2, 39, 59),
                (6, 8, 523, 60), (6, 11, 1291, 61), (7, 1, -5, 124), (7, 9, 779, 125), (8, 4, -31, 252),
                (8, 2, -11, 253), (9, 2, -15, 508), (9, 1, -7, 509), (9, 4294967293, -32, 510), (9, 32, 3339, 511),
                (0, 4294967295, 0, 0),
            ];
            for (i, &(prefixLen, rangeLen, val, prefix)) in (0..).zip(&ROWS) {
                self.memory.set(self.huffTableI.at(i).prefixLen(), prefixLen);
                self.memory.set(self.huffTableI.at(i).rangeLen(), rangeLen);
                self.memory.set(self.huffTableI.at(i).val(), val);
                self.memory.set(self.huffTableI.at(i).prefix(), prefix);
            }
        }
        {
            static ROWS: [(i32, u32, u32, u32); 22] = [
                (-2, 2, 2, 0), (6, 2, 6, 1), (0, 2, 4294967294, 2), (-3, 5, 0, 24), (2, 5, 0, 25), (70, 5, 5, 26),
                (3, 6, 0, 54), (102, 6, 5, 55), (134, 6, 6, 56), (198, 6, 7, 57), (326, 6, 8, 58), (582, 6, 9, 59),
                (1094, 6, 10, 60), (-21, 7, 4, 122), (-4, 7, 0, 123), (4, 7, 0, 124), (2118, 7, 11, 125),
                (-5, 8, 0, 252), (5, 8, 0, 253), (-22, 8, 4294967293, 254), (4166, 8, 32, 255),
                (0, 0, 4294967295, 0),
            ];
            for (i, &(val, prefixLen, rangeLen, prefix)) in (0..).zip(&ROWS) {
                self.memory.set(self.huffTableJ.at(i).val(), val);
                self.memory.set(self.huffTableJ.at(i).prefixLen(), prefixLen);
                self.memory.set(self.huffTableJ.at(i).rangeLen(), rangeLen);
                self.memory.set(self.huffTableJ.at(i).prefix(), prefix);
            }
        }
        self.memory.set(self.huffTableK.at(0).val(), 1);
        self.memory.set(self.huffTableK.at(0).prefixLen(), 1);
        self.memory.set(self.huffTableK.at(1).val(), 2);
        self.memory.set(self.huffTableK.at(1).prefixLen(), 2);
        self.memory.set(self.huffTableK.at(1).rangeLen(), 1);
        self.memory.set(self.huffTableK.at(1).prefix(), 2);
        self.memory.set(self.huffTableK.at(2).val(), 4);
        self.memory.set(self.huffTableK.at(2).prefixLen(), 4);
        self.memory.set(self.huffTableK.at(2).prefix(), 12);
        self.memory.set(self.huffTableK.at(3).val(), 5);
        self.memory.set(self.huffTableK.at(3).prefixLen(), 4);
        self.memory.set(self.huffTableK.at(3).rangeLen(), 1);
        self.memory.set(self.huffTableK.at(3).prefix(), 13);
        self.memory.set(self.huffTableK.at(4).val(), 7);
        self.memory.set(self.huffTableK.at(4).prefixLen(), 5);
        self.memory.set(self.huffTableK.at(4).rangeLen(), 1);
        self.memory.set(self.huffTableK.at(4).prefix(), 28);
        self.memory.set(self.huffTableK.at(5).val(), 9);
        self.memory.set(self.huffTableK.at(5).prefixLen(), 5);
        self.memory.set(self.huffTableK.at(5).rangeLen(), 2);
        self.memory.set(self.huffTableK.at(5).prefix(), 29);
        self.memory.set(self.huffTableK.at(6).val(), 13);
        self.memory.set(self.huffTableK.at(6).prefixLen(), 6);
        self.memory.set(self.huffTableK.at(6).rangeLen(), 2);
        self.memory.set(self.huffTableK.at(6).prefix(), 60);
        self.memory.set(self.huffTableK.at(7).val(), 17);
        self.memory.set(self.huffTableK.at(7).prefixLen(), 7);
        self.memory.set(self.huffTableK.at(7).rangeLen(), 2);
        self.memory.set(self.huffTableK.at(7).prefix(), 122);
        self.memory.set(self.huffTableK.at(8).val(), 21);
        self.memory.set(self.huffTableK.at(8).prefixLen(), 7);
        self.memory.set(self.huffTableK.at(8).rangeLen(), 3);
        self.memory.set(self.huffTableK.at(8).prefix(), 123);
        self.memory.set(self.huffTableK.at(9).val(), 29);
        self.memory.set(self.huffTableK.at(9).prefixLen(), 7);
        self.memory.set(self.huffTableK.at(9).rangeLen(), 4);
        self.memory.set(self.huffTableK.at(9).prefix(), 124);
        self.memory.set(self.huffTableK.at(10).val(), 45);
        self.memory.set(self.huffTableK.at(10).prefixLen(), 7);
        self.memory.set(self.huffTableK.at(10).rangeLen(), 5);
        self.memory.set(self.huffTableK.at(10).prefix(), 125);
        self.memory.set(self.huffTableK.at(11).val(), 77);
        self.memory.set(self.huffTableK.at(11).prefixLen(), 7);
        self.memory.set(self.huffTableK.at(11).rangeLen(), 6);
        self.memory.set(self.huffTableK.at(11).prefix(), 126);
        self.memory.set(self.huffTableK.at(12).val(), 141);
        self.memory.set(self.huffTableK.at(12).prefixLen(), 7);
        self.memory.set(self.huffTableK.at(12).rangeLen(), 32);
        self.memory.set(self.huffTableK.at(12).prefix(), 127);
        self.memory.set(self.huffTableK.at(13).rangeLen(), 4294967295);
        self.memory.set(self.huffTableL.at(0).val(), 1);
        self.memory.set(self.huffTableL.at(0).prefixLen(), 1);
        self.memory.set(self.huffTableL.at(1).val(), 2);
        self.memory.set(self.huffTableL.at(1).prefixLen(), 2);
        self.memory.set(self.huffTableL.at(1).prefix(), 2);
        self.memory.set(self.huffTableL.at(2).val(), 3);
        self.memory.set(self.huffTableL.at(2).prefixLen(), 3);
        self.memory.set(self.huffTableL.at(2).rangeLen(), 1);
        self.memory.set(self.huffTableL.at(2).prefix(), 6);
        self.memory.set(self.huffTableL.at(3).val(), 5);
        self.memory.set(self.huffTableL.at(3).prefixLen(), 5);
        self.memory.set(self.huffTableL.at(3).prefix(), 28);
        self.memory.set(self.huffTableL.at(4).val(), 6);
        self.memory.set(self.huffTableL.at(4).prefixLen(), 5);
        self.memory.set(self.huffTableL.at(4).rangeLen(), 1);
        self.memory.set(self.huffTableL.at(4).prefix(), 29);
        self.memory.set(self.huffTableL.at(5).val(), 8);
        self.memory.set(self.huffTableL.at(5).prefixLen(), 6);
        self.memory.set(self.huffTableL.at(5).rangeLen(), 1);
        self.memory.set(self.huffTableL.at(5).prefix(), 60);
        self.memory.set(self.huffTableL.at(6).val(), 10);
        self.memory.set(self.huffTableL.at(6).prefixLen(), 7);
        self.memory.set(self.huffTableL.at(6).prefix(), 122);
        self.memory.set(self.huffTableL.at(7).val(), 11);
        self.memory.set(self.huffTableL.at(7).prefixLen(), 7);
        self.memory.set(self.huffTableL.at(7).rangeLen(), 1);
        self.memory.set(self.huffTableL.at(7).prefix(), 123);
        self.memory.set(self.huffTableL.at(8).val(), 13);
        self.memory.set(self.huffTableL.at(8).prefixLen(), 7);
        self.memory.set(self.huffTableL.at(8).rangeLen(), 2);
        self.memory.set(self.huffTableL.at(8).prefix(), 124);
        self.memory.set(self.huffTableL.at(9).val(), 17);
        self.memory.set(self.huffTableL.at(9).prefixLen(), 7);
        self.memory.set(self.huffTableL.at(9).rangeLen(), 3);
        self.memory.set(self.huffTableL.at(9).prefix(), 125);
        self.memory.set(self.huffTableL.at(10).val(), 25);
        self.memory.set(self.huffTableL.at(10).prefixLen(), 7);
        self.memory.set(self.huffTableL.at(10).rangeLen(), 4);
        self.memory.set(self.huffTableL.at(10).prefix(), 126);
        self.memory.set(self.huffTableL.at(11).val(), 41);
        self.memory.set(self.huffTableL.at(11).prefixLen(), 8);
        self.memory.set(self.huffTableL.at(11).rangeLen(), 5);
        self.memory.set(self.huffTableL.at(11).prefix(), 254);
        self.memory.set(self.huffTableL.at(12).val(), 73);
        self.memory.set(self.huffTableL.at(12).prefixLen(), 8);
        self.memory.set(self.huffTableL.at(12).rangeLen(), 32);
        self.memory.set(self.huffTableL.at(12).prefix(), 255);
        self.memory.set(self.huffTableL.at(13).rangeLen(), 4294967295);
        self.memory.set(self.huffTableM.at(0).val(), 1);
        self.memory.set(self.huffTableM.at(0).prefixLen(), 1);
        self.memory.set(self.huffTableM.at(1).val(), 2);
        self.memory.set(self.huffTableM.at(1).prefixLen(), 3);
        self.memory.set(self.huffTableM.at(1).prefix(), 4);
        self.memory.set(self.huffTableM.at(2).val(), 7);
        self.memory.set(self.huffTableM.at(2).prefixLen(), 3);
        self.memory.set(self.huffTableM.at(2).rangeLen(), 3);
        self.memory.set(self.huffTableM.at(2).prefix(), 5);
        self.memory.set(self.huffTableM.at(3).val(), 3);
        self.memory.set(self.huffTableM.at(3).prefixLen(), 4);
        self.memory.set(self.huffTableM.at(3).prefix(), 12);
        self.memory.set(self.huffTableM.at(4).val(), 5);
        self.memory.set(self.huffTableM.at(4).prefixLen(), 4);
        self.memory.set(self.huffTableM.at(4).rangeLen(), 1);
        self.memory.set(self.huffTableM.at(4).prefix(), 13);
        self.memory.set(self.huffTableM.at(5).val(), 4);
        self.memory.set(self.huffTableM.at(5).prefixLen(), 5);
        self.memory.set(self.huffTableM.at(5).prefix(), 28);
        self.memory.set(self.huffTableM.at(6).val(), 15);
        self.memory.set(self.huffTableM.at(6).prefixLen(), 6);
        self.memory.set(self.huffTableM.at(6).rangeLen(), 1);
        self.memory.set(self.huffTableM.at(6).prefix(), 58);
        self.memory.set(self.huffTableM.at(7).val(), 17);
        self.memory.set(self.huffTableM.at(7).prefixLen(), 6);
        self.memory.set(self.huffTableM.at(7).rangeLen(), 2);
        self.memory.set(self.huffTableM.at(7).prefix(), 59);
        self.memory.set(self.huffTableM.at(8).val(), 21);
        self.memory.set(self.huffTableM.at(8).prefixLen(), 6);
        self.memory.set(self.huffTableM.at(8).rangeLen(), 3);
        self.memory.set(self.huffTableM.at(8).prefix(), 60);
        self.memory.set(self.huffTableM.at(9).val(), 29);
        self.memory.set(self.huffTableM.at(9).prefixLen(), 6);
        self.memory.set(self.huffTableM.at(9).rangeLen(), 4);
        self.memory.set(self.huffTableM.at(9).prefix(), 61);
        self.memory.set(self.huffTableM.at(10).val(), 45);
        self.memory.set(self.huffTableM.at(10).prefixLen(), 6);
        self.memory.set(self.huffTableM.at(10).rangeLen(), 5);
        self.memory.set(self.huffTableM.at(10).prefix(), 62);
        self.memory.set(self.huffTableM.at(11).val(), 77);
        self.memory.set(self.huffTableM.at(11).prefixLen(), 7);
        self.memory.set(self.huffTableM.at(11).rangeLen(), 6);
        self.memory.set(self.huffTableM.at(11).prefix(), 126);
        self.memory.set(self.huffTableM.at(12).val(), 141);
        self.memory.set(self.huffTableM.at(12).prefixLen(), 7);
        self.memory.set(self.huffTableM.at(12).rangeLen(), 32);
        self.memory.set(self.huffTableM.at(12).prefix(), 127);
        self.memory.set(self.huffTableM.at(13).rangeLen(), 4294967295);
        self.memory.set(self.huffTableN.at(0).prefixLen(), 1);
        self.memory.set(self.huffTableN.at(1).val(), -2);
        self.memory.set(self.huffTableN.at(1).prefixLen(), 3);
        self.memory.set(self.huffTableN.at(1).prefix(), 4);
        self.memory.set(self.huffTableN.at(2).val(), -1);
        self.memory.set(self.huffTableN.at(2).prefixLen(), 3);
        self.memory.set(self.huffTableN.at(2).prefix(), 5);
        self.memory.set(self.huffTableN.at(3).val(), 1);
        self.memory.set(self.huffTableN.at(3).prefixLen(), 3);
        self.memory.set(self.huffTableN.at(3).prefix(), 6);
        self.memory.set(self.huffTableN.at(4).val(), 2);
        self.memory.set(self.huffTableN.at(4).prefixLen(), 3);
        self.memory.set(self.huffTableN.at(4).prefix(), 7);
        self.memory.set(self.huffTableN.at(5).rangeLen(), 4294967295);
        self.memory.set(self.huffTableO.at(0).prefixLen(), 1);
        self.memory.set(self.huffTableO.at(1).val(), -1);
        self.memory.set(self.huffTableO.at(1).prefixLen(), 3);
        self.memory.set(self.huffTableO.at(1).prefix(), 4);
        self.memory.set(self.huffTableO.at(2).val(), 1);
        self.memory.set(self.huffTableO.at(2).prefixLen(), 3);
        self.memory.set(self.huffTableO.at(2).prefix(), 5);
        self.memory.set(self.huffTableO.at(3).val(), -2);
        self.memory.set(self.huffTableO.at(3).prefixLen(), 4);
        self.memory.set(self.huffTableO.at(3).prefix(), 12);
        self.memory.set(self.huffTableO.at(4).val(), 2);
        self.memory.set(self.huffTableO.at(4).prefixLen(), 4);
        self.memory.set(self.huffTableO.at(4).prefix(), 13);
        self.memory.set(self.huffTableO.at(5).val(), -4);
        self.memory.set(self.huffTableO.at(5).prefixLen(), 5);
        self.memory.set(self.huffTableO.at(5).rangeLen(), 1);
        self.memory.set(self.huffTableO.at(5).prefix(), 28);
        self.memory.set(self.huffTableO.at(6).val(), 3);
        self.memory.set(self.huffTableO.at(6).prefixLen(), 5);
        self.memory.set(self.huffTableO.at(6).rangeLen(), 1);
        self.memory.set(self.huffTableO.at(6).prefix(), 29);
        self.memory.set(self.huffTableO.at(7).val(), -8);
        self.memory.set(self.huffTableO.at(7).prefixLen(), 6);
        self.memory.set(self.huffTableO.at(7).rangeLen(), 2);
        self.memory.set(self.huffTableO.at(7).prefix(), 60);
        self.memory.set(self.huffTableO.at(8).val(), 5);
        self.memory.set(self.huffTableO.at(8).prefixLen(), 6);
        self.memory.set(self.huffTableO.at(8).rangeLen(), 2);
        self.memory.set(self.huffTableO.at(8).prefix(), 61);
        self.memory.set(self.huffTableO.at(9).val(), -24);
        self.memory.set(self.huffTableO.at(9).prefixLen(), 7);
        self.memory.set(self.huffTableO.at(9).rangeLen(), 4);
        self.memory.set(self.huffTableO.at(9).prefix(), 124);
        self.memory.set(self.huffTableO.at(10).val(), 9);
        self.memory.set(self.huffTableO.at(10).prefixLen(), 7);
        self.memory.set(self.huffTableO.at(10).rangeLen(), 4);
        self.memory.set(self.huffTableO.at(10).prefix(), 125);
        self.memory.set(self.huffTableO.at(11).val(), -25);
        self.memory.set(self.huffTableO.at(11).prefixLen(), 7);
        self.memory.set(self.huffTableO.at(11).rangeLen(), 4294967293);
        self.memory.set(self.huffTableO.at(11).prefix(), 126);
        self.memory.set(self.huffTableO.at(12).val(), 25);
        self.memory.set(self.huffTableO.at(12).prefixLen(), 7);
        self.memory.set(self.huffTableO.at(12).rangeLen(), 32);
        self.memory.set(self.huffTableO.at(12).prefix(), 127);
        self.memory.set(self.huffTableO.at(13).rangeLen(), 4294967295);
        self.memory.set(self.sigPropContext.at(0).elements().at(0).elements().at(1).elements().at(0), 1);
        self.memory.set(self.sigPropContext.at(0).elements().at(0).elements().at(1).elements().at(1), 1);
        self.memory.set(self.sigPropContext.at(0).elements().at(0).elements().at(1).elements().at(2), 3);
        self.memory.set(self.sigPropContext.at(0).elements().at(0).elements().at(2).elements().at(0), 2);
        self.memory.set(self.sigPropContext.at(0).elements().at(0).elements().at(2).elements().at(1), 2);
        self.memory.set(self.sigPropContext.at(0).elements().at(0).elements().at(2).elements().at(2), 6);
        self.memory.set(self.sigPropContext.at(0).elements().at(0).elements().at(3).elements().at(0), 2);
        self.memory.set(self.sigPropContext.at(0).elements().at(0).elements().at(3).elements().at(1), 2);
        self.memory.set(self.sigPropContext.at(0).elements().at(0).elements().at(3).elements().at(2), 8);
        self.memory.set(self.sigPropContext.at(0).elements().at(0).elements().at(4).elements().at(0), 2);
        self.memory.set(self.sigPropContext.at(0).elements().at(0).elements().at(4).elements().at(1), 2);
        self.memory.set(self.sigPropContext.at(0).elements().at(0).elements().at(4).elements().at(2), 8);
        self.memory.set(self.sigPropContext.at(0).elements().at(1).elements().at(0).elements().at(0), 5);
        self.memory.set(self.sigPropContext.at(0).elements().at(1).elements().at(0).elements().at(1), 3);
        self.memory.set(self.sigPropContext.at(0).elements().at(1).elements().at(0).elements().at(2), 1);
        self.memory.set(self.sigPropContext.at(0).elements().at(1).elements().at(1).elements().at(0), 6);
        self.memory.set(self.sigPropContext.at(0).elements().at(1).elements().at(1).elements().at(1), 3);
        self.memory.set(self.sigPropContext.at(0).elements().at(1).elements().at(1).elements().at(2), 4);
        self.memory.set(self.sigPropContext.at(0).elements().at(1).elements().at(2).elements().at(0), 6);
        self.memory.set(self.sigPropContext.at(0).elements().at(1).elements().at(2).elements().at(1), 3);
        self.memory.set(self.sigPropContext.at(0).elements().at(1).elements().at(2).elements().at(2), 7);
        self.memory.set(self.sigPropContext.at(0).elements().at(1).elements().at(3).elements().at(0), 6);
        self.memory.set(self.sigPropContext.at(0).elements().at(1).elements().at(3).elements().at(1), 3);
        self.memory.set(self.sigPropContext.at(0).elements().at(1).elements().at(3).elements().at(2), 8);
        self.memory.set(self.sigPropContext.at(0).elements().at(1).elements().at(4).elements().at(0), 6);
        self.memory.set(self.sigPropContext.at(0).elements().at(1).elements().at(4).elements().at(1), 3);
        self.memory.set(self.sigPropContext.at(0).elements().at(1).elements().at(4).elements().at(2), 8);
        self.memory.set(self.sigPropContext.at(0).elements().at(2).elements().at(0).elements().at(0), 8);
        self.memory.set(self.sigPropContext.at(0).elements().at(2).elements().at(0).elements().at(1), 4);
        self.memory.set(self.sigPropContext.at(0).elements().at(2).elements().at(0).elements().at(2), 2);
        self.memory.set(self.sigPropContext.at(0).elements().at(2).elements().at(1).elements().at(0), 8);
        self.memory.set(self.sigPropContext.at(0).elements().at(2).elements().at(1).elements().at(1), 4);
        self.memory.set(self.sigPropContext.at(0).elements().at(2).elements().at(1).elements().at(2), 5);
        self.memory.set(self.sigPropContext.at(0).elements().at(2).elements().at(2).elements().at(0), 8);
        self.memory.set(self.sigPropContext.at(0).elements().at(2).elements().at(2).elements().at(1), 4);
        self.memory.set(self.sigPropContext.at(0).elements().at(2).elements().at(2).elements().at(2), 7);
        self.memory.set(self.sigPropContext.at(0).elements().at(2).elements().at(3).elements().at(0), 8);
        self.memory.set(self.sigPropContext.at(0).elements().at(2).elements().at(3).elements().at(1), 4);
        self.memory.set(self.sigPropContext.at(0).elements().at(2).elements().at(3).elements().at(2), 8);
        self.memory.set(self.sigPropContext.at(0).elements().at(2).elements().at(4).elements().at(0), 8);
        self.memory.set(self.sigPropContext.at(0).elements().at(2).elements().at(4).elements().at(1), 4);
        self.memory.set(self.sigPropContext.at(0).elements().at(2).elements().at(4).elements().at(2), 8);
        self.memory.set(self.sigPropContext.at(1).elements().at(0).elements().at(0).elements().at(0), 3);
        self.memory.set(self.sigPropContext.at(1).elements().at(0).elements().at(0).elements().at(1), 5);
        self.memory.set(self.sigPropContext.at(1).elements().at(0).elements().at(0).elements().at(2), 1);
        self.memory.set(self.sigPropContext.at(1).elements().at(0).elements().at(1).elements().at(0), 3);
        self.memory.set(self.sigPropContext.at(1).elements().at(0).elements().at(1).elements().at(1), 6);
        self.memory.set(self.sigPropContext.at(1).elements().at(0).elements().at(1).elements().at(2), 4);
        self.memory.set(self.sigPropContext.at(1).elements().at(0).elements().at(2).elements().at(0), 3);
        self.memory.set(self.sigPropContext.at(1).elements().at(0).elements().at(2).elements().at(1), 6);
        self.memory.set(self.sigPropContext.at(1).elements().at(0).elements().at(2).elements().at(2), 7);
        self.memory.set(self.sigPropContext.at(1).elements().at(0).elements().at(3).elements().at(0), 3);
        self.memory.set(self.sigPropContext.at(1).elements().at(0).elements().at(3).elements().at(1), 6);
        self.memory.set(self.sigPropContext.at(1).elements().at(0).elements().at(3).elements().at(2), 8);
        self.memory.set(self.sigPropContext.at(1).elements().at(0).elements().at(4).elements().at(0), 3);
        self.memory.set(self.sigPropContext.at(1).elements().at(0).elements().at(4).elements().at(1), 6);
        self.memory.set(self.sigPropContext.at(1).elements().at(0).elements().at(4).elements().at(2), 8);
        self.memory.set(self.sigPropContext.at(1).elements().at(1).elements().at(0).elements().at(0), 7);
        self.memory.set(self.sigPropContext.at(1).elements().at(1).elements().at(0).elements().at(1), 7);
        self.memory.set(self.sigPropContext.at(1).elements().at(1).elements().at(0).elements().at(2), 2);
        self.memory.set(self.sigPropContext.at(1).elements().at(1).elements().at(1).elements().at(0), 7);
        self.memory.set(self.sigPropContext.at(1).elements().at(1).elements().at(1).elements().at(1), 7);
        self.memory.set(self.sigPropContext.at(1).elements().at(1).elements().at(1).elements().at(2), 5);
        self.memory.set(self.sigPropContext.at(1).elements().at(1).elements().at(2).elements().at(0), 7);
        self.memory.set(self.sigPropContext.at(1).elements().at(1).elements().at(2).elements().at(1), 7);
        self.memory.set(self.sigPropContext.at(1).elements().at(1).elements().at(2).elements().at(2), 7);
        self.memory.set(self.sigPropContext.at(1).elements().at(1).elements().at(3).elements().at(0), 7);
        self.memory.set(self.sigPropContext.at(1).elements().at(1).elements().at(3).elements().at(1), 7);
        self.memory.set(self.sigPropContext.at(1).elements().at(1).elements().at(3).elements().at(2), 8);
        self.memory.set(self.sigPropContext.at(1).elements().at(1).elements().at(4).elements().at(0), 7);
        self.memory.set(self.sigPropContext.at(1).elements().at(1).elements().at(4).elements().at(1), 7);
        self.memory.set(self.sigPropContext.at(1).elements().at(1).elements().at(4).elements().at(2), 8);
        self.memory.set(self.sigPropContext.at(1).elements().at(2).elements().at(0).elements().at(0), 8);
        self.memory.set(self.sigPropContext.at(1).elements().at(2).elements().at(0).elements().at(1), 7);
        self.memory.set(self.sigPropContext.at(1).elements().at(2).elements().at(0).elements().at(2), 2);
        self.memory.set(self.sigPropContext.at(1).elements().at(2).elements().at(1).elements().at(0), 8);
        self.memory.set(self.sigPropContext.at(1).elements().at(2).elements().at(1).elements().at(1), 7);
        self.memory.set(self.sigPropContext.at(1).elements().at(2).elements().at(1).elements().at(2), 5);
        self.memory.set(self.sigPropContext.at(1).elements().at(2).elements().at(2).elements().at(0), 8);
        self.memory.set(self.sigPropContext.at(1).elements().at(2).elements().at(2).elements().at(1), 7);
        self.memory.set(self.sigPropContext.at(1).elements().at(2).elements().at(2).elements().at(2), 7);
        self.memory.set(self.sigPropContext.at(1).elements().at(2).elements().at(3).elements().at(0), 8);
        self.memory.set(self.sigPropContext.at(1).elements().at(2).elements().at(3).elements().at(1), 7);
        self.memory.set(self.sigPropContext.at(1).elements().at(2).elements().at(3).elements().at(2), 8);
        self.memory.set(self.sigPropContext.at(1).elements().at(2).elements().at(4).elements().at(0), 8);
        self.memory.set(self.sigPropContext.at(1).elements().at(2).elements().at(4).elements().at(1), 7);
        self.memory.set(self.sigPropContext.at(1).elements().at(2).elements().at(4).elements().at(2), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(0).elements().at(0).elements().at(0), 4);
        self.memory.set(self.sigPropContext.at(2).elements().at(0).elements().at(0).elements().at(1), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(0).elements().at(0).elements().at(2), 2);
        self.memory.set(self.sigPropContext.at(2).elements().at(0).elements().at(1).elements().at(0), 4);
        self.memory.set(self.sigPropContext.at(2).elements().at(0).elements().at(1).elements().at(1), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(0).elements().at(1).elements().at(2), 5);
        self.memory.set(self.sigPropContext.at(2).elements().at(0).elements().at(2).elements().at(0), 4);
        self.memory.set(self.sigPropContext.at(2).elements().at(0).elements().at(2).elements().at(1), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(0).elements().at(2).elements().at(2), 7);
        self.memory.set(self.sigPropContext.at(2).elements().at(0).elements().at(3).elements().at(0), 4);
        self.memory.set(self.sigPropContext.at(2).elements().at(0).elements().at(3).elements().at(1), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(0).elements().at(3).elements().at(2), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(0).elements().at(4).elements().at(0), 4);
        self.memory.set(self.sigPropContext.at(2).elements().at(0).elements().at(4).elements().at(1), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(0).elements().at(4).elements().at(2), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(1).elements().at(0).elements().at(0), 7);
        self.memory.set(self.sigPropContext.at(2).elements().at(1).elements().at(0).elements().at(1), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(1).elements().at(0).elements().at(2), 2);
        self.memory.set(self.sigPropContext.at(2).elements().at(1).elements().at(1).elements().at(0), 7);
        self.memory.set(self.sigPropContext.at(2).elements().at(1).elements().at(1).elements().at(1), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(1).elements().at(1).elements().at(2), 5);
        self.memory.set(self.sigPropContext.at(2).elements().at(1).elements().at(2).elements().at(0), 7);
        self.memory.set(self.sigPropContext.at(2).elements().at(1).elements().at(2).elements().at(1), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(1).elements().at(2).elements().at(2), 7);
        self.memory.set(self.sigPropContext.at(2).elements().at(1).elements().at(3).elements().at(0), 7);
        self.memory.set(self.sigPropContext.at(2).elements().at(1).elements().at(3).elements().at(1), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(1).elements().at(3).elements().at(2), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(1).elements().at(4).elements().at(0), 7);
        self.memory.set(self.sigPropContext.at(2).elements().at(1).elements().at(4).elements().at(1), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(1).elements().at(4).elements().at(2), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(2).elements().at(0).elements().at(0), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(2).elements().at(0).elements().at(1), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(2).elements().at(0).elements().at(2), 2);
        self.memory.set(self.sigPropContext.at(2).elements().at(2).elements().at(1).elements().at(0), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(2).elements().at(1).elements().at(1), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(2).elements().at(1).elements().at(2), 5);
        self.memory.set(self.sigPropContext.at(2).elements().at(2).elements().at(2).elements().at(0), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(2).elements().at(2).elements().at(1), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(2).elements().at(2).elements().at(2), 7);
        self.memory.set(self.sigPropContext.at(2).elements().at(2).elements().at(3).elements().at(0), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(2).elements().at(3).elements().at(1), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(2).elements().at(3).elements().at(2), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(2).elements().at(4).elements().at(0), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(2).elements().at(4).elements().at(1), 8);
        self.memory.set(self.sigPropContext.at(2).elements().at(2).elements().at(4).elements().at(2), 8);
        self.memory.set(self.signContext.at(0).elements().at(0).elements().at(0), 13);
        self.memory.set(self.signContext.at(0).elements().at(0).elements().at(1), 1);
        self.memory.set(self.signContext.at(0).elements().at(1).elements().at(0), 13);
        self.memory.set(self.signContext.at(0).elements().at(1).elements().at(1), 1);
        self.memory.set(self.signContext.at(0).elements().at(2).elements().at(0), 12);
        self.memory.set(self.signContext.at(0).elements().at(2).elements().at(1), 1);
        self.memory.set(self.signContext.at(0).elements().at(3).elements().at(0), 11);
        self.memory.set(self.signContext.at(0).elements().at(3).elements().at(1), 1);
        self.memory.set(self.signContext.at(0).elements().at(4).elements().at(0), 11);
        self.memory.set(self.signContext.at(0).elements().at(4).elements().at(1), 1);
        self.memory.set(self.signContext.at(1).elements().at(0).elements().at(0), 13);
        self.memory.set(self.signContext.at(1).elements().at(0).elements().at(1), 1);
        self.memory.set(self.signContext.at(1).elements().at(1).elements().at(0), 13);
        self.memory.set(self.signContext.at(1).elements().at(1).elements().at(1), 1);
        self.memory.set(self.signContext.at(1).elements().at(2).elements().at(0), 12);
        self.memory.set(self.signContext.at(1).elements().at(2).elements().at(1), 1);
        self.memory.set(self.signContext.at(1).elements().at(3).elements().at(0), 11);
        self.memory.set(self.signContext.at(1).elements().at(3).elements().at(1), 1);
        self.memory.set(self.signContext.at(1).elements().at(4).elements().at(0), 11);
        self.memory.set(self.signContext.at(1).elements().at(4).elements().at(1), 1);
        self.memory.set(self.signContext.at(2).elements().at(0).elements().at(0), 10);
        self.memory.set(self.signContext.at(2).elements().at(0).elements().at(1), 1);
        self.memory.set(self.signContext.at(2).elements().at(1).elements().at(0), 10);
        self.memory.set(self.signContext.at(2).elements().at(1).elements().at(1), 1);
        self.memory.set(self.signContext.at(2).elements().at(2).elements().at(0), 9);
        self.memory.set(self.signContext.at(2).elements().at(3).elements().at(0), 10);
        self.memory.set(self.signContext.at(2).elements().at(4).elements().at(0), 10);
        self.memory.set(self.signContext.at(3).elements().at(0).elements().at(0), 11);
        self.memory.set(self.signContext.at(3).elements().at(1).elements().at(0), 11);
        self.memory.set(self.signContext.at(3).elements().at(2).elements().at(0), 12);
        self.memory.set(self.signContext.at(3).elements().at(3).elements().at(0), 13);
        self.memory.set(self.signContext.at(3).elements().at(4).elements().at(0), 13);
        self.memory.set(self.signContext.at(4).elements().at(0).elements().at(0), 11);
        self.memory.set(self.signContext.at(4).elements().at(1).elements().at(0), 11);
        self.memory.set(self.signContext.at(4).elements().at(2).elements().at(0), 12);
        self.memory.set(self.signContext.at(4).elements().at(3).elements().at(0), 13);
        self.memory.set(self.signContext.at(4).elements().at(4).elements().at(0), 13);
        {
            static ROWS: [i8; 126] = [
                1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0,
                0, 0, 0, 2, 0, 0, 2, 2, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 2, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 2,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.specialChars.at(i), value);
            }
        }
        self.memory.set(self.objTypeNames.at(0), c!(b"boolean"));
        self.memory.set(self.objTypeNames.at(1), c!(b"integer"));
        self.memory.set(self.objTypeNames.at(2), c!(b"real"));
        self.memory.set(self.objTypeNames.at(3), c!(b"string"));
        self.memory.set(self.objTypeNames.at(4), c!(b"name"));
        self.memory.set(self.objTypeNames.at(5), c!(b"null"));
        self.memory.set(self.objTypeNames.at(6), c!(b"array"));
        self.memory.set(self.objTypeNames.at(7), c!(b"dictionary"));
        self.memory.set(self.objTypeNames.at(8), c!(b"stream"));
        self.memory.set(self.objTypeNames.at(9), c!(b"ref"));
        self.memory.set(self.objTypeNames.at(10), c!(b"cmd"));
        self.memory.set(self.objTypeNames.at(11), c!(b"error"));
        self.memory.set(self.objTypeNames.at(12), c!(b"eof"));
        self.memory.set(self.objTypeNames.at(13), c!(b"none"));
        {
            static ROWS: [u32; 256] = [
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 728, 711, 710,
                729, 733, 731, 730, 732, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50,
                51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75,
                76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100,
                101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120,
                121, 122, 123, 124, 125, 126, 0, 8226, 8224, 8225, 8230, 8212, 8211, 402, 8260, 8249, 8250, 8722,
                8240, 8222, 8220, 8221, 8216, 8217, 8218, 8482, 64257, 64258, 321, 338, 352, 376, 381, 305, 322, 339,
                353, 382, 0, 8364, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 0, 174, 175, 176, 177,
                178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197,
                198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217,
                218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237,
                238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.pdfDocEncoding.at(i), value);
            }
        }
        {
            static ROWS: [i8; 126] = [
                1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0,
                0, 0, 0, 2, 0, 0, 2, 2, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 2, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 2,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.PSTokenizer_specialChars.at(i), value);
            }
        }
        {
            static ROWS: [i32; 19] = [
                16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.FlateStream_codeLenCodeMap.at(i), value);
            }
        }
        {
            static ROWS: [(i32, i32); 31] = [
                (3, 0), (4, 0), (5, 0), (6, 0), (7, 0), (8, 0), (9, 0), (10, 0), (11, 1), (13, 1), (15, 1), (17, 1),
                (19, 2), (23, 2), (27, 2), (31, 2), (35, 3), (43, 3), (51, 3), (59, 3), (67, 4), (83, 4), (99, 4),
                (115, 4), (131, 5), (163, 5), (195, 5), (227, 5), (258, 0), (258, 0), (258, 0),
            ];
            for (i, &(first, bits)) in (0..).zip(&ROWS) {
                self.memory.set(self.FlateStream_lengthDecode.at(i).first(), first);
                self.memory.set(self.FlateStream_lengthDecode.at(i).bits(), bits);
            }
        }
        {
            static ROWS: [(i32, i32); 30] = [
                (1, 0), (2, 0), (3, 0), (4, 0), (5, 1), (7, 1), (9, 2), (13, 2), (17, 3), (25, 3), (33, 4), (49, 4),
                (65, 5), (97, 5), (129, 6), (193, 6), (257, 7), (385, 7), (513, 8), (769, 8), (1025, 9), (1537, 9),
                (2049, 10), (3073, 10), (4097, 11), (6145, 11), (8193, 12), (12289, 12), (16385, 13), (24577, 13),
            ];
            for (i, &(first, bits)) in (0..).zip(&ROWS) {
                self.memory.set(self.FlateStream_distDecode.at(i).first(), first);
                self.memory.set(self.FlateStream_distDecode.at(i).bits(), bits);
            }
        }
        self.memory.set(self.FlateStream_fixedLitCodeTab.codes(), self.flateFixedLitCodeTabCodes);
        self.memory.set(self.FlateStream_fixedLitCodeTab.maxLen(), 9);
        self.memory.set(self.FlateStream_fixedDistCodeTab.codes(), self.flateFixedDistCodeTabCodes);
        self.memory.set(self.FlateStream_fixedDistCodeTab.maxLen(), 5);
        {
            static ROWS: [(i16, i16); 128] = [
                (-1, -1), (-1, -1), (7, 8), (7, 7), (6, 6), (6, 6), (6, 5), (6, 5), (4, 0), (4, 0), (4, 0), (4, 0),
                (4, 0), (4, 0), (4, 0), (4, 0), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1),
                (3, 1), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1), (3, 4), (3, 4), (3, 4), (3, 4),
                (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4),
                (3, 3), (3, 3), (3, 3), (3, 3), (3, 3), (3, 3), (3, 3), (3, 3), (3, 3), (3, 3), (3, 3), (3, 3),
                (3, 3), (3, 3), (3, 3), (3, 3), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2),
                (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2),
                (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2),
                (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2),
                (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2),
                (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2), (1, 2),
            ];
            for (i, &(bits, n)) in (0..).zip(&ROWS) {
                self.memory.set(self.Stream_twoDimTab1.at(i).bits(), bits);
                self.memory.set(self.Stream_twoDimTab1.at(i).n(), n);
            }
        }
        {
            static ROWS: [(i16, i16); 32] = [
                (-1, -1), (12, -2), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1),
                (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (11, 1792), (11, 1792), (12, 1984),
                (12, 2048), (12, 2112), (12, 2176), (12, 2240), (12, 2304), (11, 1856), (11, 1856), (11, 1920),
                (11, 1920), (12, 2368), (12, 2432), (12, 2496), (12, 2560),
            ];
            for (i, &(bits, n)) in (0..).zip(&ROWS) {
                self.memory.set(self.Stream_whiteTab1.at(i).bits(), bits);
                self.memory.set(self.Stream_whiteTab1.at(i).n(), n);
            }
        }
        {
            static ROWS: [(i16, i16); 512] = [
                (-1, -1), (-1, -1), (-1, -1), (-1, -1), (8, 29), (8, 29), (8, 30), (8, 30), (8, 45), (8, 45),
                (8, 46), (8, 46), (7, 22), (7, 22), (7, 22), (7, 22), (7, 23), (7, 23), (7, 23), (7, 23), (8, 47),
                (8, 47), (8, 48), (8, 48), (6, 13), (6, 13), (6, 13), (6, 13), (6, 13), (6, 13), (6, 13), (6, 13),
                (7, 20), (7, 20), (7, 20), (7, 20), (8, 33), (8, 33), (8, 34), (8, 34), (8, 35), (8, 35), (8, 36),
                (8, 36), (8, 37), (8, 37), (8, 38), (8, 38), (7, 19), (7, 19), (7, 19), (7, 19), (8, 31), (8, 31),
                (8, 32), (8, 32), (6, 1), (6, 1), (6, 1), (6, 1), (6, 1), (6, 1), (6, 1), (6, 1), (6, 12), (6, 12),
                (6, 12), (6, 12), (6, 12), (6, 12), (6, 12), (6, 12), (8, 53), (8, 53), (8, 54), (8, 54), (7, 26),
                (7, 26), (7, 26), (7, 26), (8, 39), (8, 39), (8, 40), (8, 40), (8, 41), (8, 41), (8, 42), (8, 42),
                (8, 43), (8, 43), (8, 44), (8, 44), (7, 21), (7, 21), (7, 21), (7, 21), (7, 28), (7, 28), (7, 28),
                (7, 28), (8, 61), (8, 61), (8, 62), (8, 62), (8, 63), (8, 63), (8, 0), (8, 0), (8, 320), (8, 320),
                (8, 384), (8, 384), (5, 10), (5, 10), (5, 10), (5, 10), (5, 10), (5, 10), (5, 10), (5, 10), (5, 10),
                (5, 10), (5, 10), (5, 10), (5, 10), (5, 10), (5, 10), (5, 10), (5, 11), (5, 11), (5, 11), (5, 11),
                (5, 11), (5, 11), (5, 11), (5, 11), (5, 11), (5, 11), (5, 11), (5, 11), (5, 11), (5, 11), (5, 11),
                (5, 11), (7, 27), (7, 27), (7, 27), (7, 27), (8, 59), (8, 59), (8, 60), (8, 60), (9, 1472),
                (9, 1536), (9, 1600), (9, 1728), (7, 18), (7, 18), (7, 18), (7, 18), (7, 24), (7, 24), (7, 24),
                (7, 24), (8, 49), (8, 49), (8, 50), (8, 50), (8, 51), (8, 51), (8, 52), (8, 52), (7, 25), (7, 25),
                (7, 25), (7, 25), (8, 55), (8, 55), (8, 56), (8, 56), (8, 57), (8, 57), (8, 58), (8, 58), (6, 192),
                (6, 192), (6, 192), (6, 192), (6, 192), (6, 192), (6, 192), (6, 192), (6, 1664), (6, 1664),
                (6, 1664), (6, 1664), (6, 1664), (6, 1664), (6, 1664), (6, 1664), (8, 448), (8, 448), (8, 512),
                (8, 512), (9, 704), (9, 768), (8, 640), (8, 640), (8, 576), (8, 576), (9, 832), (9, 896), (9, 960),
                (9, 1024), (9, 1088), (9, 1152), (9, 1216), (9, 1280), (9, 1344), (9, 1408), (7, 256), (7, 256),
                (7, 256), (7, 256), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2),
                (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2),
                (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 2), (4, 3), (4, 3),
                (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3),
                (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3),
                (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (4, 3), (5, 128), (5, 128), (5, 128), (5, 128), (5, 128),
                (5, 128), (5, 128), (5, 128), (5, 128), (5, 128), (5, 128), (5, 128), (5, 128), (5, 128), (5, 128),
                (5, 128), (5, 8), (5, 8), (5, 8), (5, 8), (5, 8), (5, 8), (5, 8), (5, 8), (5, 8), (5, 8), (5, 8),
                (5, 8), (5, 8), (5, 8), (5, 8), (5, 8), (5, 9), (5, 9), (5, 9), (5, 9), (5, 9), (5, 9), (5, 9),
                (5, 9), (5, 9), (5, 9), (5, 9), (5, 9), (5, 9), (5, 9), (5, 9), (5, 9), (6, 16), (6, 16), (6, 16),
                (6, 16), (6, 16), (6, 16), (6, 16), (6, 16), (6, 17), (6, 17), (6, 17), (6, 17), (6, 17), (6, 17),
                (6, 17), (6, 17), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4),
                (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4),
                (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 4), (4, 5), (4, 5),
                (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5),
                (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5),
                (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (4, 5), (6, 14), (6, 14), (6, 14), (6, 14), (6, 14), (6, 14),
                (6, 14), (6, 14), (6, 15), (6, 15), (6, 15), (6, 15), (6, 15), (6, 15), (6, 15), (6, 15), (5, 64),
                (5, 64), (5, 64), (5, 64), (5, 64), (5, 64), (5, 64), (5, 64), (5, 64), (5, 64), (5, 64), (5, 64),
                (5, 64), (5, 64), (5, 64), (5, 64), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6),
                (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6),
                (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6), (4, 6),
                (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7),
                (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7),
                (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7), (4, 7),
            ];
            for (i, &(bits, n)) in (0..).zip(&ROWS) {
                self.memory.set(self.Stream_whiteTab2.at(i).bits(), bits);
                self.memory.set(self.Stream_whiteTab2.at(i).n(), n);
            }
        }
        {
            static ROWS: [(i16, i16); 128] = [
                (-1, -1), (-1, -1), (12, -2), (12, -2), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1),
                (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1),
                (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1), (-1, -1),
                (-1, -1), (-1, -1), (11, 1792), (11, 1792), (11, 1792), (11, 1792), (12, 1984), (12, 1984),
                (12, 2048), (12, 2048), (12, 2112), (12, 2112), (12, 2176), (12, 2176), (12, 2240), (12, 2240),
                (12, 2304), (12, 2304), (11, 1856), (11, 1856), (11, 1856), (11, 1856), (11, 1920), (11, 1920),
                (11, 1920), (11, 1920), (12, 2368), (12, 2368), (12, 2432), (12, 2432), (12, 2496), (12, 2496),
                (12, 2560), (12, 2560), (10, 18), (10, 18), (10, 18), (10, 18), (10, 18), (10, 18), (10, 18),
                (10, 18), (12, 52), (12, 52), (13, 640), (13, 704), (13, 768), (13, 832), (12, 55), (12, 55),
                (12, 56), (12, 56), (13, 1280), (13, 1344), (13, 1408), (13, 1472), (12, 59), (12, 59), (12, 60),
                (12, 60), (13, 1536), (13, 1600), (11, 24), (11, 24), (11, 24), (11, 24), (11, 25), (11, 25),
                (11, 25), (11, 25), (13, 1664), (13, 1728), (12, 320), (12, 320), (12, 384), (12, 384), (12, 448),
                (12, 448), (13, 512), (13, 576), (12, 53), (12, 53), (12, 54), (12, 54), (13, 896), (13, 960),
                (13, 1024), (13, 1088), (13, 1152), (13, 1216), (10, 64), (10, 64), (10, 64), (10, 64), (10, 64),
                (10, 64), (10, 64), (10, 64),
            ];
            for (i, &(bits, n)) in (0..).zip(&ROWS) {
                self.memory.set(self.Stream_blackTab1.at(i).bits(), bits);
                self.memory.set(self.Stream_blackTab1.at(i).n(), n);
            }
        }
        {
            static ROWS: [(i16, i16); 192] = [
                (8, 13), (8, 13), (8, 13), (8, 13), (8, 13), (8, 13), (8, 13), (8, 13), (8, 13), (8, 13), (8, 13),
                (8, 13), (8, 13), (8, 13), (8, 13), (8, 13), (11, 23), (11, 23), (12, 50), (12, 51), (12, 44),
                (12, 45), (12, 46), (12, 47), (12, 57), (12, 58), (12, 61), (12, 256), (10, 16), (10, 16), (10, 16),
                (10, 16), (10, 17), (10, 17), (10, 17), (10, 17), (12, 48), (12, 49), (12, 62), (12, 63), (12, 30),
                (12, 31), (12, 32), (12, 33), (12, 40), (12, 41), (11, 22), (11, 22), (8, 14), (8, 14), (8, 14),
                (8, 14), (8, 14), (8, 14), (8, 14), (8, 14), (8, 14), (8, 14), (8, 14), (8, 14), (8, 14), (8, 14),
                (8, 14), (8, 14), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10),
                (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10),
                (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10), (7, 10),
                (7, 10), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11),
                (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11),
                (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11), (7, 11),
                (9, 15), (9, 15), (9, 15), (9, 15), (9, 15), (9, 15), (9, 15), (9, 15), (12, 128), (12, 192),
                (12, 26), (12, 27), (12, 28), (12, 29), (11, 19), (11, 19), (11, 20), (11, 20), (12, 34), (12, 35),
                (12, 36), (12, 37), (12, 38), (12, 39), (11, 21), (11, 21), (12, 42), (12, 43), (10, 0), (10, 0),
                (10, 0), (10, 0), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12),
                (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12),
                (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12), (7, 12),
                (7, 12),
            ];
            for (i, &(bits, n)) in (0..).zip(&ROWS) {
                self.memory.set(self.Stream_blackTab2.at(i).bits(), bits);
                self.memory.set(self.Stream_blackTab2.at(i).n(), n);
            }
        }
        {
            static ROWS: [(i16, i16); 64] = [
                (-1, -1), (-1, -1), (-1, -1), (-1, -1), (6, 9), (6, 8), (5, 7), (5, 7), (4, 6), (4, 6), (4, 6),
                (4, 6), (4, 5), (4, 5), (4, 5), (4, 5), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1), (3, 1),
                (3, 1), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (3, 4), (2, 3), (2, 3), (2, 3),
                (2, 3), (2, 3), (2, 3), (2, 3), (2, 3), (2, 3), (2, 3), (2, 3), (2, 3), (2, 3), (2, 3), (2, 3),
                (2, 3), (2, 2), (2, 2), (2, 2), (2, 2), (2, 2), (2, 2), (2, 2), (2, 2), (2, 2), (2, 2), (2, 2),
                (2, 2), (2, 2), (2, 2), (2, 2), (2, 2),
            ];
            for (i, &(bits, n)) in (0..).zip(&ROWS) {
                self.memory.set(self.Stream_blackTab3.at(i).bits(), bits);
                self.memory.set(self.Stream_blackTab3.at(i).n(), n);
            }
        }
        {
            static ROWS: [i32; 64] = [
                1024, 1138, 1730, 1609, 1024, 1609, 1730, 1138, 1138, 1264, 1922, 1788, 1138, 1788, 1922, 1264, 1730,
                1922, 2923, 2718, 1730, 2718, 2923, 1922, 1609, 1788, 2718, 2528, 1609, 2528, 2718, 1788, 1024, 1138,
                1730, 1609, 1024, 1609, 1730, 1138, 1609, 1788, 2718, 2528, 1609, 2528, 2718, 1788, 1730, 1922, 2923,
                2718, 1730, 2718, 2923, 1922, 1138, 1264, 1922, 1788, 1138, 1788, 1922, 1264,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.idctScaleMat.at(i), value);
            }
        }
        {
            static ROWS: [i32; 64] = [
                0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13,
                6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45, 38,
                31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.dctZigZag.at(i), value);
            }
        }
        {
            static ROWS: [(u16, u16); 512] = [
                (7, 256), (8, 80), (8, 16), (8, 280), (7, 272), (8, 112), (8, 48), (9, 192), (7, 264), (8, 96),
                (8, 32), (9, 160), (8, 0), (8, 128), (8, 64), (9, 224), (7, 260), (8, 88), (8, 24), (9, 144),
                (7, 276), (8, 120), (8, 56), (9, 208), (7, 268), (8, 104), (8, 40), (9, 176), (8, 8), (8, 136),
                (8, 72), (9, 240), (7, 258), (8, 84), (8, 20), (8, 284), (7, 274), (8, 116), (8, 52), (9, 200),
                (7, 266), (8, 100), (8, 36), (9, 168), (8, 4), (8, 132), (8, 68), (9, 232), (7, 262), (8, 92),
                (8, 28), (9, 152), (7, 278), (8, 124), (8, 60), (9, 216), (7, 270), (8, 108), (8, 44), (9, 184),
                (8, 12), (8, 140), (8, 76), (9, 248), (7, 257), (8, 82), (8, 18), (8, 282), (7, 273), (8, 114),
                (8, 50), (9, 196), (7, 265), (8, 98), (8, 34), (9, 164), (8, 2), (8, 130), (8, 66), (9, 228),
                (7, 261), (8, 90), (8, 26), (9, 148), (7, 277), (8, 122), (8, 58), (9, 212), (7, 269), (8, 106),
                (8, 42), (9, 180), (8, 10), (8, 138), (8, 74), (9, 244), (7, 259), (8, 86), (8, 22), (8, 286),
                (7, 275), (8, 118), (8, 54), (9, 204), (7, 267), (8, 102), (8, 38), (9, 172), (8, 6), (8, 134),
                (8, 70), (9, 236), (7, 263), (8, 94), (8, 30), (9, 156), (7, 279), (8, 126), (8, 62), (9, 220),
                (7, 271), (8, 110), (8, 46), (9, 188), (8, 14), (8, 142), (8, 78), (9, 252), (7, 256), (8, 81),
                (8, 17), (8, 281), (7, 272), (8, 113), (8, 49), (9, 194), (7, 264), (8, 97), (8, 33), (9, 162),
                (8, 1), (8, 129), (8, 65), (9, 226), (7, 260), (8, 89), (8, 25), (9, 146), (7, 276), (8, 121),
                (8, 57), (9, 210), (7, 268), (8, 105), (8, 41), (9, 178), (8, 9), (8, 137), (8, 73), (9, 242),
                (7, 258), (8, 85), (8, 21), (8, 285), (7, 274), (8, 117), (8, 53), (9, 202), (7, 266), (8, 101),
                (8, 37), (9, 170), (8, 5), (8, 133), (8, 69), (9, 234), (7, 262), (8, 93), (8, 29), (9, 154),
                (7, 278), (8, 125), (8, 61), (9, 218), (7, 270), (8, 109), (8, 45), (9, 186), (8, 13), (8, 141),
                (8, 77), (9, 250), (7, 257), (8, 83), (8, 19), (8, 283), (7, 273), (8, 115), (8, 51), (9, 198),
                (7, 265), (8, 99), (8, 35), (9, 166), (8, 3), (8, 131), (8, 67), (9, 230), (7, 261), (8, 91),
                (8, 27), (9, 150), (7, 277), (8, 123), (8, 59), (9, 214), (7, 269), (8, 107), (8, 43), (9, 182),
                (8, 11), (8, 139), (8, 75), (9, 246), (7, 259), (8, 87), (8, 23), (8, 287), (7, 275), (8, 119),
                (8, 55), (9, 206), (7, 267), (8, 103), (8, 39), (9, 174), (8, 7), (8, 135), (8, 71), (9, 238),
                (7, 263), (8, 95), (8, 31), (9, 158), (7, 279), (8, 127), (8, 63), (9, 222), (7, 271), (8, 111),
                (8, 47), (9, 190), (8, 15), (8, 143), (8, 79), (9, 254), (7, 256), (8, 80), (8, 16), (8, 280),
                (7, 272), (8, 112), (8, 48), (9, 193), (7, 264), (8, 96), (8, 32), (9, 161), (8, 0), (8, 128),
                (8, 64), (9, 225), (7, 260), (8, 88), (8, 24), (9, 145), (7, 276), (8, 120), (8, 56), (9, 209),
                (7, 268), (8, 104), (8, 40), (9, 177), (8, 8), (8, 136), (8, 72), (9, 241), (7, 258), (8, 84),
                (8, 20), (8, 284), (7, 274), (8, 116), (8, 52), (9, 201), (7, 266), (8, 100), (8, 36), (9, 169),
                (8, 4), (8, 132), (8, 68), (9, 233), (7, 262), (8, 92), (8, 28), (9, 153), (7, 278), (8, 124),
                (8, 60), (9, 217), (7, 270), (8, 108), (8, 44), (9, 185), (8, 12), (8, 140), (8, 76), (9, 249),
                (7, 257), (8, 82), (8, 18), (8, 282), (7, 273), (8, 114), (8, 50), (9, 197), (7, 265), (8, 98),
                (8, 34), (9, 165), (8, 2), (8, 130), (8, 66), (9, 229), (7, 261), (8, 90), (8, 26), (9, 149),
                (7, 277), (8, 122), (8, 58), (9, 213), (7, 269), (8, 106), (8, 42), (9, 181), (8, 10), (8, 138),
                (8, 74), (9, 245), (7, 259), (8, 86), (8, 22), (8, 286), (7, 275), (8, 118), (8, 54), (9, 205),
                (7, 267), (8, 102), (8, 38), (9, 173), (8, 6), (8, 134), (8, 70), (9, 237), (7, 263), (8, 94),
                (8, 30), (9, 157), (7, 279), (8, 126), (8, 62), (9, 221), (7, 271), (8, 110), (8, 46), (9, 189),
                (8, 14), (8, 142), (8, 78), (9, 253), (7, 256), (8, 81), (8, 17), (8, 281), (7, 272), (8, 113),
                (8, 49), (9, 195), (7, 264), (8, 97), (8, 33), (9, 163), (8, 1), (8, 129), (8, 65), (9, 227),
                (7, 260), (8, 89), (8, 25), (9, 147), (7, 276), (8, 121), (8, 57), (9, 211), (7, 268), (8, 105),
                (8, 41), (9, 179), (8, 9), (8, 137), (8, 73), (9, 243), (7, 258), (8, 85), (8, 21), (8, 285),
                (7, 274), (8, 117), (8, 53), (9, 203), (7, 266), (8, 101), (8, 37), (9, 171), (8, 5), (8, 133),
                (8, 69), (9, 235), (7, 262), (8, 93), (8, 29), (9, 155), (7, 278), (8, 125), (8, 61), (9, 219),
                (7, 270), (8, 109), (8, 45), (9, 187), (8, 13), (8, 141), (8, 77), (9, 251), (7, 257), (8, 83),
                (8, 19), (8, 283), (7, 273), (8, 115), (8, 51), (9, 199), (7, 265), (8, 99), (8, 35), (9, 167),
                (8, 3), (8, 131), (8, 67), (9, 231), (7, 261), (8, 91), (8, 27), (9, 151), (7, 277), (8, 123),
                (8, 59), (9, 215), (7, 269), (8, 107), (8, 43), (9, 183), (8, 11), (8, 139), (8, 75), (9, 247),
                (7, 259), (8, 87), (8, 23), (8, 287), (7, 275), (8, 119), (8, 55), (9, 207), (7, 267), (8, 103),
                (8, 39), (9, 175), (8, 7), (8, 135), (8, 71), (9, 239), (7, 263), (8, 95), (8, 31), (9, 159),
                (7, 279), (8, 127), (8, 63), (9, 223), (7, 271), (8, 111), (8, 47), (9, 191), (8, 15), (8, 143),
                (8, 79), (9, 255),
            ];
            for (i, &(len, val)) in (0..).zip(&ROWS) {
                self.memory.set(self.flateFixedLitCodeTabCodes.at(i).len(), len);
                self.memory.set(self.flateFixedLitCodeTabCodes.at(i).val(), val);
            }
        }
        {
            static ROWS: [(u16, u16); 31] = [
                (5, 0), (5, 16), (5, 8), (5, 24), (5, 4), (5, 20), (5, 12), (5, 28), (5, 2), (5, 18), (5, 10),
                (5, 26), (5, 6), (5, 22), (5, 14), (0, 0), (5, 1), (5, 17), (5, 9), (5, 25), (5, 5), (5, 21),
                (5, 13), (5, 29), (5, 3), (5, 19), (5, 11), (5, 27), (5, 7), (5, 23), (5, 15),
            ];
            for (i, &(len, val)) in (0..).zip(&ROWS) {
                self.memory.set(self.flateFixedDistCodeTabCodes.at(i).len(), len);
                self.memory.set(self.flateFixedDistCodeTabCodes.at(i).val(), val);
            }
        }
        {
            static ROWS: [i8; 256] = [
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, 0, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.nameStartChar.at(i), value);
            }
        }
        {
            static ROWS: [i8; 256] = [
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, 0, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.nameChar.at(i), value);
            }
        }
        self.memory.set(self.avl_allocator_default.libavl_malloc(), AVL_MALLOC);
        self.memory.set(self.avl_allocator_default.libavl_free(), AVL_FREE);
        self.memory.set(self.avl_xallocator.libavl_malloc(), AVL_XMALLOC);
        self.memory.set(self.avl_xallocator.libavl_free(), AVL_XFREE);
        self.memory.strncpy(self.nontfm, c!(b"<nontfm>"), 9);
        {
            static ROWS: [i32; 17] = [
                0, 1, 3, 7, 15, 31, 63, 127, 255, 511, 1023, 2047, 4095, 8191, 16383, 32767, 65535,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.gpower.at(i), value);
            }
        }
        self.sub_match_count = 10;
        self.memory.set(self.writefont_font_key.at(0).pdfname(), c!(b"Ascent"));
        self.memory.set(self.writefont_font_key.at(0).t1name(), c!(b"Ascender"));
        self.memory.set(self.writefont_font_key.at(1).pdfname(), c!(b"CapHeight"));
        self.memory.set(self.writefont_font_key.at(1).t1name(), c!(b"CapHeight"));
        self.memory.set(self.writefont_font_key.at(2).pdfname(), c!(b"Descent"));
        self.memory.set(self.writefont_font_key.at(2).t1name(), c!(b"Descender"));
        self.memory.set(self.writefont_font_key.at(3).pdfname(), c!(b"ItalicAngle"));
        self.memory.set(self.writefont_font_key.at(3).t1name(), c!(b"ItalicAngle"));
        self.memory.set(self.writefont_font_key.at(4).pdfname(), c!(b"StemV"));
        self.memory.set(self.writefont_font_key.at(4).t1name(), c!(b"StdVW"));
        self.memory.set(self.writefont_font_key.at(5).pdfname(), c!(b"XHeight"));
        self.memory.set(self.writefont_font_key.at(5).t1name(), c!(b"XHeight"));
        self.memory.set(self.writefont_font_key.at(6).pdfname(), c!(b"FontBBox"));
        self.memory.set(self.writefont_font_key.at(6).t1name(), c!(b"FontBBox"));
        self.memory.set(self.writefont_font_key.at(7).pdfname(), c!(b""));
        self.memory.set(self.writefont_font_key.at(7).t1name(), c!(b""));
        self.memory.set(self.writefont_font_key.at(7).value(), 0.0);
        self.memory.set(self.writefont_font_key.at(8).pdfname(), c!(b""));
        self.memory.set(self.writefont_font_key.at(8).t1name(), c!(b""));
        self.memory.set(self.writefont_font_key.at(8).value(), 0.0);
        self.memory.set(self.writefont_font_key.at(9).pdfname(), c!(b""));
        self.memory.set(self.writefont_font_key.at(9).t1name(), c!(b""));
        self.memory.set(self.writefont_font_key.at(9).value(), 0.0);
        self.memory.set(self.writefont_font_key.at(10).pdfname(), c!(b"FontName"));
        self.memory.set(self.writefont_font_key.at(10).t1name(), c!(b"FontName"));
        self.memory.set(self.writet1_font_key.at(0).pdfname(), c!(b"Ascent"));
        self.memory.set(self.writet1_font_key.at(0).t1name(), c!(b"Ascender"));
        self.memory.set(self.writet1_font_key.at(1).pdfname(), c!(b"CapHeight"));
        self.memory.set(self.writet1_font_key.at(1).t1name(), c!(b"CapHeight"));
        self.memory.set(self.writet1_font_key.at(2).pdfname(), c!(b"Descent"));
        self.memory.set(self.writet1_font_key.at(2).t1name(), c!(b"Descender"));
        self.memory.set(self.writet1_font_key.at(3).pdfname(), c!(b"ItalicAngle"));
        self.memory.set(self.writet1_font_key.at(3).t1name(), c!(b"ItalicAngle"));
        self.memory.set(self.writet1_font_key.at(4).pdfname(), c!(b"StemV"));
        self.memory.set(self.writet1_font_key.at(4).t1name(), c!(b"StdVW"));
        self.memory.set(self.writet1_font_key.at(5).pdfname(), c!(b"XHeight"));
        self.memory.set(self.writet1_font_key.at(5).t1name(), c!(b"XHeight"));
        self.memory.set(self.writet1_font_key.at(6).pdfname(), c!(b"FontBBox"));
        self.memory.set(self.writet1_font_key.at(6).t1name(), c!(b"FontBBox"));
        self.memory.set(self.writet1_font_key.at(7).pdfname(), c!(b""));
        self.memory.set(self.writet1_font_key.at(7).t1name(), c!(b""));
        self.memory.set(self.writet1_font_key.at(7).value(), 0.0);
        self.memory.set(self.writet1_font_key.at(8).pdfname(), c!(b""));
        self.memory.set(self.writet1_font_key.at(8).t1name(), c!(b""));
        self.memory.set(self.writet1_font_key.at(8).value(), 0.0);
        self.memory.set(self.writet1_font_key.at(9).pdfname(), c!(b""));
        self.memory.set(self.writet1_font_key.at(9).t1name(), c!(b""));
        self.memory.set(self.writet1_font_key.at(9).value(), 0.0);
        self.memory.set(self.writet1_font_key.at(10).pdfname(), c!(b"FontName"));
        self.memory.set(self.writet1_font_key.at(10).t1name(), c!(b"FontName"));
        self.memory.set(self.standard_glyph_names.at(0), self.notdef);
        self.memory.set(self.standard_glyph_names.at(1), self.notdef);
        self.memory.set(self.standard_glyph_names.at(2), self.notdef);
        self.memory.set(self.standard_glyph_names.at(3), self.notdef);
        self.memory.set(self.standard_glyph_names.at(4), self.notdef);
        self.memory.set(self.standard_glyph_names.at(5), self.notdef);
        self.memory.set(self.standard_glyph_names.at(6), self.notdef);
        self.memory.set(self.standard_glyph_names.at(7), self.notdef);
        self.memory.set(self.standard_glyph_names.at(8), self.notdef);
        self.memory.set(self.standard_glyph_names.at(9), self.notdef);
        self.memory.set(self.standard_glyph_names.at(10), self.notdef);
        self.memory.set(self.standard_glyph_names.at(11), self.notdef);
        self.memory.set(self.standard_glyph_names.at(12), self.notdef);
        self.memory.set(self.standard_glyph_names.at(13), self.notdef);
        self.memory.set(self.standard_glyph_names.at(14), self.notdef);
        self.memory.set(self.standard_glyph_names.at(15), self.notdef);
        self.memory.set(self.standard_glyph_names.at(16), self.notdef);
        self.memory.set(self.standard_glyph_names.at(17), self.notdef);
        self.memory.set(self.standard_glyph_names.at(18), self.notdef);
        self.memory.set(self.standard_glyph_names.at(19), self.notdef);
        self.memory.set(self.standard_glyph_names.at(20), self.notdef);
        self.memory.set(self.standard_glyph_names.at(21), self.notdef);
        self.memory.set(self.standard_glyph_names.at(22), self.notdef);
        self.memory.set(self.standard_glyph_names.at(23), self.notdef);
        self.memory.set(self.standard_glyph_names.at(24), self.notdef);
        self.memory.set(self.standard_glyph_names.at(25), self.notdef);
        self.memory.set(self.standard_glyph_names.at(26), self.notdef);
        self.memory.set(self.standard_glyph_names.at(27), self.notdef);
        self.memory.set(self.standard_glyph_names.at(28), self.notdef);
        self.memory.set(self.standard_glyph_names.at(29), self.notdef);
        self.memory.set(self.standard_glyph_names.at(30), self.notdef);
        self.memory.set(self.standard_glyph_names.at(31), self.notdef);
        self.memory.set(self.standard_glyph_names.at(32), c!(b"space"));
        self.memory.set(self.standard_glyph_names.at(33), c!(b"exclam"));
        self.memory.set(self.standard_glyph_names.at(34), c!(b"quotedbl"));
        self.memory.set(self.standard_glyph_names.at(35), c!(b"numbersign"));
        self.memory.set(self.standard_glyph_names.at(36), c!(b"dollar"));
        self.memory.set(self.standard_glyph_names.at(37), c!(b"percent"));
        self.memory.set(self.standard_glyph_names.at(38), c!(b"ampersand"));
        self.memory.set(self.standard_glyph_names.at(39), c!(b"quoteright"));
        self.memory.set(self.standard_glyph_names.at(40), c!(b"parenleft"));
        self.memory.set(self.standard_glyph_names.at(41), c!(b"parenright"));
        self.memory.set(self.standard_glyph_names.at(42), c!(b"asterisk"));
        self.memory.set(self.standard_glyph_names.at(43), c!(b"plus"));
        self.memory.set(self.standard_glyph_names.at(44), c!(b"comma"));
        self.memory.set(self.standard_glyph_names.at(45), c!(b"hyphen"));
        self.memory.set(self.standard_glyph_names.at(46), c!(b"period"));
        self.memory.set(self.standard_glyph_names.at(47), c!(b"slash"));
        self.memory.set(self.standard_glyph_names.at(48), c!(b"zero"));
        self.memory.set(self.standard_glyph_names.at(49), c!(b"one"));
        self.memory.set(self.standard_glyph_names.at(50), c!(b"two"));
        self.memory.set(self.standard_glyph_names.at(51), c!(b"three"));
        self.memory.set(self.standard_glyph_names.at(52), c!(b"four"));
        self.memory.set(self.standard_glyph_names.at(53), c!(b"five"));
        self.memory.set(self.standard_glyph_names.at(54), c!(b"six"));
        self.memory.set(self.standard_glyph_names.at(55), c!(b"seven"));
        self.memory.set(self.standard_glyph_names.at(56), c!(b"eight"));
        self.memory.set(self.standard_glyph_names.at(57), c!(b"nine"));
        self.memory.set(self.standard_glyph_names.at(58), c!(b"colon"));
        self.memory.set(self.standard_glyph_names.at(59), c!(b"semicolon"));
        self.memory.set(self.standard_glyph_names.at(60), c!(b"less"));
        self.memory.set(self.standard_glyph_names.at(61), c!(b"equal"));
        self.memory.set(self.standard_glyph_names.at(62), c!(b"greater"));
        self.memory.set(self.standard_glyph_names.at(63), c!(b"question"));
        self.memory.set(self.standard_glyph_names.at(64), c!(b"at"));
        self.memory.set(self.standard_glyph_names.at(65), c!(b"A"));
        self.memory.set(self.standard_glyph_names.at(66), c!(b"B"));
        self.memory.set(self.standard_glyph_names.at(67), c!(b"C"));
        self.memory.set(self.standard_glyph_names.at(68), c!(b"D"));
        self.memory.set(self.standard_glyph_names.at(69), c!(b"E"));
        self.memory.set(self.standard_glyph_names.at(70), c!(b"F"));
        self.memory.set(self.standard_glyph_names.at(71), c!(b"G"));
        self.memory.set(self.standard_glyph_names.at(72), c!(b"H"));
        self.memory.set(self.standard_glyph_names.at(73), c!(b"I"));
        self.memory.set(self.standard_glyph_names.at(74), c!(b"J"));
        self.memory.set(self.standard_glyph_names.at(75), c!(b"K"));
        self.memory.set(self.standard_glyph_names.at(76), c!(b"L"));
        self.memory.set(self.standard_glyph_names.at(77), c!(b"M"));
        self.memory.set(self.standard_glyph_names.at(78), c!(b"N"));
        self.memory.set(self.standard_glyph_names.at(79), c!(b"O"));
        self.memory.set(self.standard_glyph_names.at(80), c!(b"P"));
        self.memory.set(self.standard_glyph_names.at(81), c!(b"Q"));
        self.memory.set(self.standard_glyph_names.at(82), c!(b"R"));
        self.memory.set(self.standard_glyph_names.at(83), c!(b"S"));
        self.memory.set(self.standard_glyph_names.at(84), c!(b"T"));
        self.memory.set(self.standard_glyph_names.at(85), c!(b"U"));
        self.memory.set(self.standard_glyph_names.at(86), c!(b"V"));
        self.memory.set(self.standard_glyph_names.at(87), c!(b"W"));
        self.memory.set(self.standard_glyph_names.at(88), c!(b"X"));
        self.memory.set(self.standard_glyph_names.at(89), c!(b"Y"));
        self.memory.set(self.standard_glyph_names.at(90), c!(b"Z"));
        self.memory.set(self.standard_glyph_names.at(91), c!(b"bracketleft"));
        self.memory.set(self.standard_glyph_names.at(92), c!(b"backslash"));
        self.memory.set(self.standard_glyph_names.at(93), c!(b"bracketright"));
        self.memory.set(self.standard_glyph_names.at(94), c!(b"asciicircum"));
        self.memory.set(self.standard_glyph_names.at(95), c!(b"underscore"));
        self.memory.set(self.standard_glyph_names.at(96), c!(b"quoteleft"));
        self.memory.set(self.standard_glyph_names.at(97), c!(b"a"));
        self.memory.set(self.standard_glyph_names.at(98), c!(b"b"));
        self.memory.set(self.standard_glyph_names.at(99), c!(b"c"));
        self.memory.set(self.standard_glyph_names.at(100), c!(b"d"));
        self.memory.set(self.standard_glyph_names.at(101), c!(b"e"));
        self.memory.set(self.standard_glyph_names.at(102), c!(b"f"));
        self.memory.set(self.standard_glyph_names.at(103), c!(b"g"));
        self.memory.set(self.standard_glyph_names.at(104), c!(b"h"));
        self.memory.set(self.standard_glyph_names.at(105), c!(b"i"));
        self.memory.set(self.standard_glyph_names.at(106), c!(b"j"));
        self.memory.set(self.standard_glyph_names.at(107), c!(b"k"));
        self.memory.set(self.standard_glyph_names.at(108), c!(b"l"));
        self.memory.set(self.standard_glyph_names.at(109), c!(b"m"));
        self.memory.set(self.standard_glyph_names.at(110), c!(b"n"));
        self.memory.set(self.standard_glyph_names.at(111), c!(b"o"));
        self.memory.set(self.standard_glyph_names.at(112), c!(b"p"));
        self.memory.set(self.standard_glyph_names.at(113), c!(b"q"));
        self.memory.set(self.standard_glyph_names.at(114), c!(b"r"));
        self.memory.set(self.standard_glyph_names.at(115), c!(b"s"));
        self.memory.set(self.standard_glyph_names.at(116), c!(b"t"));
        self.memory.set(self.standard_glyph_names.at(117), c!(b"u"));
        self.memory.set(self.standard_glyph_names.at(118), c!(b"v"));
        self.memory.set(self.standard_glyph_names.at(119), c!(b"w"));
        self.memory.set(self.standard_glyph_names.at(120), c!(b"x"));
        self.memory.set(self.standard_glyph_names.at(121), c!(b"y"));
        self.memory.set(self.standard_glyph_names.at(122), c!(b"z"));
        self.memory.set(self.standard_glyph_names.at(123), c!(b"braceleft"));
        self.memory.set(self.standard_glyph_names.at(124), c!(b"bar"));
        self.memory.set(self.standard_glyph_names.at(125), c!(b"braceright"));
        self.memory.set(self.standard_glyph_names.at(126), c!(b"asciitilde"));
        self.memory.set(self.standard_glyph_names.at(127), self.notdef);
        self.memory.set(self.standard_glyph_names.at(128), self.notdef);
        self.memory.set(self.standard_glyph_names.at(129), self.notdef);
        self.memory.set(self.standard_glyph_names.at(130), self.notdef);
        self.memory.set(self.standard_glyph_names.at(131), self.notdef);
        self.memory.set(self.standard_glyph_names.at(132), self.notdef);
        self.memory.set(self.standard_glyph_names.at(133), self.notdef);
        self.memory.set(self.standard_glyph_names.at(134), self.notdef);
        self.memory.set(self.standard_glyph_names.at(135), self.notdef);
        self.memory.set(self.standard_glyph_names.at(136), self.notdef);
        self.memory.set(self.standard_glyph_names.at(137), self.notdef);
        self.memory.set(self.standard_glyph_names.at(138), self.notdef);
        self.memory.set(self.standard_glyph_names.at(139), self.notdef);
        self.memory.set(self.standard_glyph_names.at(140), self.notdef);
        self.memory.set(self.standard_glyph_names.at(141), self.notdef);
        self.memory.set(self.standard_glyph_names.at(142), self.notdef);
        self.memory.set(self.standard_glyph_names.at(143), self.notdef);
        self.memory.set(self.standard_glyph_names.at(144), self.notdef);
        self.memory.set(self.standard_glyph_names.at(145), self.notdef);
        self.memory.set(self.standard_glyph_names.at(146), self.notdef);
        self.memory.set(self.standard_glyph_names.at(147), self.notdef);
        self.memory.set(self.standard_glyph_names.at(148), self.notdef);
        self.memory.set(self.standard_glyph_names.at(149), self.notdef);
        self.memory.set(self.standard_glyph_names.at(150), self.notdef);
        self.memory.set(self.standard_glyph_names.at(151), self.notdef);
        self.memory.set(self.standard_glyph_names.at(152), self.notdef);
        self.memory.set(self.standard_glyph_names.at(153), self.notdef);
        self.memory.set(self.standard_glyph_names.at(154), self.notdef);
        self.memory.set(self.standard_glyph_names.at(155), self.notdef);
        self.memory.set(self.standard_glyph_names.at(156), self.notdef);
        self.memory.set(self.standard_glyph_names.at(157), self.notdef);
        self.memory.set(self.standard_glyph_names.at(158), self.notdef);
        self.memory.set(self.standard_glyph_names.at(159), self.notdef);
        self.memory.set(self.standard_glyph_names.at(160), self.notdef);
        self.memory.set(self.standard_glyph_names.at(161), c!(b"exclamdown"));
        self.memory.set(self.standard_glyph_names.at(162), c!(b"cent"));
        self.memory.set(self.standard_glyph_names.at(163), c!(b"sterling"));
        self.memory.set(self.standard_glyph_names.at(164), c!(b"fraction"));
        self.memory.set(self.standard_glyph_names.at(165), c!(b"yen"));
        self.memory.set(self.standard_glyph_names.at(166), c!(b"florin"));
        self.memory.set(self.standard_glyph_names.at(167), c!(b"section"));
        self.memory.set(self.standard_glyph_names.at(168), c!(b"currency"));
        self.memory.set(self.standard_glyph_names.at(169), c!(b"quotesingle"));
        self.memory.set(self.standard_glyph_names.at(170), c!(b"quotedblleft"));
        self.memory.set(self.standard_glyph_names.at(171), c!(b"guillemotleft"));
        self.memory.set(self.standard_glyph_names.at(172), c!(b"guilsinglleft"));
        self.memory.set(self.standard_glyph_names.at(173), c!(b"guilsinglright"));
        self.memory.set(self.standard_glyph_names.at(174), c!(b"fi"));
        self.memory.set(self.standard_glyph_names.at(175), c!(b"fl"));
        self.memory.set(self.standard_glyph_names.at(176), self.notdef);
        self.memory.set(self.standard_glyph_names.at(177), c!(b"endash"));
        self.memory.set(self.standard_glyph_names.at(178), c!(b"dagger"));
        self.memory.set(self.standard_glyph_names.at(179), c!(b"daggerdbl"));
        self.memory.set(self.standard_glyph_names.at(180), c!(b"periodcentered"));
        self.memory.set(self.standard_glyph_names.at(181), self.notdef);
        self.memory.set(self.standard_glyph_names.at(182), c!(b"paragraph"));
        self.memory.set(self.standard_glyph_names.at(183), c!(b"bullet"));
        self.memory.set(self.standard_glyph_names.at(184), c!(b"quotesinglbase"));
        self.memory.set(self.standard_glyph_names.at(185), c!(b"quotedblbase"));
        self.memory.set(self.standard_glyph_names.at(186), c!(b"quotedblright"));
        self.memory.set(self.standard_glyph_names.at(187), c!(b"guillemotright"));
        self.memory.set(self.standard_glyph_names.at(188), c!(b"ellipsis"));
        self.memory.set(self.standard_glyph_names.at(189), c!(b"perthousand"));
        self.memory.set(self.standard_glyph_names.at(190), self.notdef);
        self.memory.set(self.standard_glyph_names.at(191), c!(b"questiondown"));
        self.memory.set(self.standard_glyph_names.at(192), self.notdef);
        self.memory.set(self.standard_glyph_names.at(193), c!(b"grave"));
        self.memory.set(self.standard_glyph_names.at(194), c!(b"acute"));
        self.memory.set(self.standard_glyph_names.at(195), c!(b"circumflex"));
        self.memory.set(self.standard_glyph_names.at(196), c!(b"tilde"));
        self.memory.set(self.standard_glyph_names.at(197), c!(b"macron"));
        self.memory.set(self.standard_glyph_names.at(198), c!(b"breve"));
        self.memory.set(self.standard_glyph_names.at(199), c!(b"dotaccent"));
        self.memory.set(self.standard_glyph_names.at(200), c!(b"dieresis"));
        self.memory.set(self.standard_glyph_names.at(201), self.notdef);
        self.memory.set(self.standard_glyph_names.at(202), c!(b"ring"));
        self.memory.set(self.standard_glyph_names.at(203), c!(b"cedilla"));
        self.memory.set(self.standard_glyph_names.at(204), self.notdef);
        self.memory.set(self.standard_glyph_names.at(205), c!(b"hungarumlaut"));
        self.memory.set(self.standard_glyph_names.at(206), c!(b"ogonek"));
        self.memory.set(self.standard_glyph_names.at(207), c!(b"caron"));
        self.memory.set(self.standard_glyph_names.at(208), c!(b"emdash"));
        self.memory.set(self.standard_glyph_names.at(209), self.notdef);
        self.memory.set(self.standard_glyph_names.at(210), self.notdef);
        self.memory.set(self.standard_glyph_names.at(211), self.notdef);
        self.memory.set(self.standard_glyph_names.at(212), self.notdef);
        self.memory.set(self.standard_glyph_names.at(213), self.notdef);
        self.memory.set(self.standard_glyph_names.at(214), self.notdef);
        self.memory.set(self.standard_glyph_names.at(215), self.notdef);
        self.memory.set(self.standard_glyph_names.at(216), self.notdef);
        self.memory.set(self.standard_glyph_names.at(217), self.notdef);
        self.memory.set(self.standard_glyph_names.at(218), self.notdef);
        self.memory.set(self.standard_glyph_names.at(219), self.notdef);
        self.memory.set(self.standard_glyph_names.at(220), self.notdef);
        self.memory.set(self.standard_glyph_names.at(221), self.notdef);
        self.memory.set(self.standard_glyph_names.at(222), self.notdef);
        self.memory.set(self.standard_glyph_names.at(223), self.notdef);
        self.memory.set(self.standard_glyph_names.at(224), self.notdef);
        self.memory.set(self.standard_glyph_names.at(225), c!(b"AE"));
        self.memory.set(self.standard_glyph_names.at(226), self.notdef);
        self.memory.set(self.standard_glyph_names.at(227), c!(b"ordfeminine"));
        self.memory.set(self.standard_glyph_names.at(228), self.notdef);
        self.memory.set(self.standard_glyph_names.at(229), self.notdef);
        self.memory.set(self.standard_glyph_names.at(230), self.notdef);
        self.memory.set(self.standard_glyph_names.at(231), self.notdef);
        self.memory.set(self.standard_glyph_names.at(232), c!(b"Lslash"));
        self.memory.set(self.standard_glyph_names.at(233), c!(b"Oslash"));
        self.memory.set(self.standard_glyph_names.at(234), c!(b"OE"));
        self.memory.set(self.standard_glyph_names.at(235), c!(b"ordmasculine"));
        self.memory.set(self.standard_glyph_names.at(236), self.notdef);
        self.memory.set(self.standard_glyph_names.at(237), self.notdef);
        self.memory.set(self.standard_glyph_names.at(238), self.notdef);
        self.memory.set(self.standard_glyph_names.at(239), self.notdef);
        self.memory.set(self.standard_glyph_names.at(240), self.notdef);
        self.memory.set(self.standard_glyph_names.at(241), c!(b"ae"));
        self.memory.set(self.standard_glyph_names.at(242), self.notdef);
        self.memory.set(self.standard_glyph_names.at(243), self.notdef);
        self.memory.set(self.standard_glyph_names.at(244), self.notdef);
        self.memory.set(self.standard_glyph_names.at(245), c!(b"dotlessi"));
        self.memory.set(self.standard_glyph_names.at(246), self.notdef);
        self.memory.set(self.standard_glyph_names.at(247), self.notdef);
        self.memory.set(self.standard_glyph_names.at(248), c!(b"lslash"));
        self.memory.set(self.standard_glyph_names.at(249), c!(b"oslash"));
        self.memory.set(self.standard_glyph_names.at(250), c!(b"oe"));
        self.memory.set(self.standard_glyph_names.at(251), c!(b"germandbls"));
        self.memory.set(self.standard_glyph_names.at(252), self.notdef);
        self.memory.set(self.standard_glyph_names.at(253), self.notdef);
        self.memory.set(self.standard_glyph_names.at(254), self.notdef);
        self.memory.set(self.standard_glyph_names.at(255), self.notdef);
        self.memory.strncpy(self.charstringname, c!(b"/CharStrings"), 13);
        self.t1_c1 = 52845;
        self.t1_c2 = 22719;
        self.memory.set(self.cs_token_pairs_list.at(0).elements().at(0), c!(b" RD"));
        self.memory.set(self.cs_token_pairs_list.at(0).elements().at(1), c!(b"NP"));
        self.memory.set(self.cs_token_pairs_list.at(1).elements().at(0), c!(b" -|"));
        self.memory.set(self.cs_token_pairs_list.at(1).elements().at(1), c!(b"|"));
        self.memory.set(self.cs_token_pairs_list.at(2).elements().at(0), c!(b" RD"));
        self.memory.set(self.cs_token_pairs_list.at(2).elements().at(1), c!(b"noaccess put"));
        self.memory.set(self.cs_token_pairs_list.at(3).elements().at(0), c!(b" -|"));
        self.memory.set(self.cs_token_pairs_list.at(3).elements().at(1), c!(b"noaccess put"));
        self.stack_ptr = self.cc_stack;
        self.memory.set(self.writet3_font_key.at(0).pdfname(), c!(b"Ascent"));
        self.memory.set(self.writet3_font_key.at(0).t1name(), c!(b"Ascender"));
        self.memory.set(self.writet3_font_key.at(1).pdfname(), c!(b"CapHeight"));
        self.memory.set(self.writet3_font_key.at(1).t1name(), c!(b"CapHeight"));
        self.memory.set(self.writet3_font_key.at(2).pdfname(), c!(b"Descent"));
        self.memory.set(self.writet3_font_key.at(2).t1name(), c!(b"Descender"));
        self.memory.set(self.writet3_font_key.at(3).pdfname(), c!(b"ItalicAngle"));
        self.memory.set(self.writet3_font_key.at(3).t1name(), c!(b"ItalicAngle"));
        self.memory.set(self.writet3_font_key.at(4).pdfname(), c!(b"StemV"));
        self.memory.set(self.writet3_font_key.at(4).t1name(), c!(b"StdVW"));
        self.memory.set(self.writet3_font_key.at(5).pdfname(), c!(b"XHeight"));
        self.memory.set(self.writet3_font_key.at(5).t1name(), c!(b"XHeight"));
        self.memory.set(self.writet3_font_key.at(6).pdfname(), c!(b"FontBBox"));
        self.memory.set(self.writet3_font_key.at(6).t1name(), c!(b"FontBBox"));
        self.memory.set(self.writet3_font_key.at(7).pdfname(), c!(b""));
        self.memory.set(self.writet3_font_key.at(7).t1name(), c!(b""));
        self.memory.set(self.writet3_font_key.at(7).value(), 0.0);
        self.memory.set(self.writet3_font_key.at(8).pdfname(), c!(b""));
        self.memory.set(self.writet3_font_key.at(8).t1name(), c!(b""));
        self.memory.set(self.writet3_font_key.at(8).value(), 0.0);
        self.memory.set(self.writet3_font_key.at(9).pdfname(), c!(b""));
        self.memory.set(self.writet3_font_key.at(9).t1name(), c!(b""));
        self.memory.set(self.writet3_font_key.at(9).value(), 0.0);
        self.memory.set(self.writet3_font_key.at(10).pdfname(), c!(b"FontName"));
        self.memory.set(self.writet3_font_key.at(10).t1name(), c!(b"FontName"));
        self.memory.strncpy(self.notdef, c!(b".notdef"), 8);
        self.memory.set(self.mac_glyph_names.at(0), self.notdef);
        self.memory.set(self.mac_glyph_names.at(1), c!(b".null"));
        self.memory.set(self.mac_glyph_names.at(2), c!(b"CR"));
        self.memory.set(self.mac_glyph_names.at(3), c!(b"space"));
        self.memory.set(self.mac_glyph_names.at(4), c!(b"exclam"));
        self.memory.set(self.mac_glyph_names.at(5), c!(b"quotedbl"));
        self.memory.set(self.mac_glyph_names.at(6), c!(b"numbersign"));
        self.memory.set(self.mac_glyph_names.at(7), c!(b"dollar"));
        self.memory.set(self.mac_glyph_names.at(8), c!(b"percent"));
        self.memory.set(self.mac_glyph_names.at(9), c!(b"ampersand"));
        self.memory.set(self.mac_glyph_names.at(10), c!(b"quotesingle"));
        self.memory.set(self.mac_glyph_names.at(11), c!(b"parenleft"));
        self.memory.set(self.mac_glyph_names.at(12), c!(b"parenright"));
        self.memory.set(self.mac_glyph_names.at(13), c!(b"asterisk"));
        self.memory.set(self.mac_glyph_names.at(14), c!(b"plus"));
        self.memory.set(self.mac_glyph_names.at(15), c!(b"comma"));
        self.memory.set(self.mac_glyph_names.at(16), c!(b"hyphen"));
        self.memory.set(self.mac_glyph_names.at(17), c!(b"period"));
        self.memory.set(self.mac_glyph_names.at(18), c!(b"slash"));
        self.memory.set(self.mac_glyph_names.at(19), c!(b"zero"));
        self.memory.set(self.mac_glyph_names.at(20), c!(b"one"));
        self.memory.set(self.mac_glyph_names.at(21), c!(b"two"));
        self.memory.set(self.mac_glyph_names.at(22), c!(b"three"));
        self.memory.set(self.mac_glyph_names.at(23), c!(b"four"));
        self.memory.set(self.mac_glyph_names.at(24), c!(b"five"));
        self.memory.set(self.mac_glyph_names.at(25), c!(b"six"));
        self.memory.set(self.mac_glyph_names.at(26), c!(b"seven"));
        self.memory.set(self.mac_glyph_names.at(27), c!(b"eight"));
        self.memory.set(self.mac_glyph_names.at(28), c!(b"nine"));
        self.memory.set(self.mac_glyph_names.at(29), c!(b"colon"));
        self.memory.set(self.mac_glyph_names.at(30), c!(b"semicolon"));
        self.memory.set(self.mac_glyph_names.at(31), c!(b"less"));
        self.memory.set(self.mac_glyph_names.at(32), c!(b"equal"));
        self.memory.set(self.mac_glyph_names.at(33), c!(b"greater"));
        self.memory.set(self.mac_glyph_names.at(34), c!(b"question"));
        self.memory.set(self.mac_glyph_names.at(35), c!(b"at"));
        self.memory.set(self.mac_glyph_names.at(36), c!(b"A"));
        self.memory.set(self.mac_glyph_names.at(37), c!(b"B"));
        self.memory.set(self.mac_glyph_names.at(38), c!(b"C"));
        self.memory.set(self.mac_glyph_names.at(39), c!(b"D"));
        self.memory.set(self.mac_glyph_names.at(40), c!(b"E"));
        self.memory.set(self.mac_glyph_names.at(41), c!(b"F"));
        self.memory.set(self.mac_glyph_names.at(42), c!(b"G"));
        self.memory.set(self.mac_glyph_names.at(43), c!(b"H"));
        self.memory.set(self.mac_glyph_names.at(44), c!(b"I"));
        self.memory.set(self.mac_glyph_names.at(45), c!(b"J"));
        self.memory.set(self.mac_glyph_names.at(46), c!(b"K"));
        self.memory.set(self.mac_glyph_names.at(47), c!(b"L"));
        self.memory.set(self.mac_glyph_names.at(48), c!(b"M"));
        self.memory.set(self.mac_glyph_names.at(49), c!(b"N"));
        self.memory.set(self.mac_glyph_names.at(50), c!(b"O"));
        self.memory.set(self.mac_glyph_names.at(51), c!(b"P"));
        self.memory.set(self.mac_glyph_names.at(52), c!(b"Q"));
        self.memory.set(self.mac_glyph_names.at(53), c!(b"R"));
        self.memory.set(self.mac_glyph_names.at(54), c!(b"S"));
        self.memory.set(self.mac_glyph_names.at(55), c!(b"T"));
        self.memory.set(self.mac_glyph_names.at(56), c!(b"U"));
        self.memory.set(self.mac_glyph_names.at(57), c!(b"V"));
        self.memory.set(self.mac_glyph_names.at(58), c!(b"W"));
        self.memory.set(self.mac_glyph_names.at(59), c!(b"X"));
        self.memory.set(self.mac_glyph_names.at(60), c!(b"Y"));
        self.memory.set(self.mac_glyph_names.at(61), c!(b"Z"));
        self.memory.set(self.mac_glyph_names.at(62), c!(b"bracketleft"));
        self.memory.set(self.mac_glyph_names.at(63), c!(b"backslash"));
        self.memory.set(self.mac_glyph_names.at(64), c!(b"bracketright"));
        self.memory.set(self.mac_glyph_names.at(65), c!(b"asciicircum"));
        self.memory.set(self.mac_glyph_names.at(66), c!(b"underscore"));
        self.memory.set(self.mac_glyph_names.at(67), c!(b"grave"));
        self.memory.set(self.mac_glyph_names.at(68), c!(b"a"));
        self.memory.set(self.mac_glyph_names.at(69), c!(b"b"));
        self.memory.set(self.mac_glyph_names.at(70), c!(b"c"));
        self.memory.set(self.mac_glyph_names.at(71), c!(b"d"));
        self.memory.set(self.mac_glyph_names.at(72), c!(b"e"));
        self.memory.set(self.mac_glyph_names.at(73), c!(b"f"));
        self.memory.set(self.mac_glyph_names.at(74), c!(b"g"));
        self.memory.set(self.mac_glyph_names.at(75), c!(b"h"));
        self.memory.set(self.mac_glyph_names.at(76), c!(b"i"));
        self.memory.set(self.mac_glyph_names.at(77), c!(b"j"));
        self.memory.set(self.mac_glyph_names.at(78), c!(b"k"));
        self.memory.set(self.mac_glyph_names.at(79), c!(b"l"));
        self.memory.set(self.mac_glyph_names.at(80), c!(b"m"));
        self.memory.set(self.mac_glyph_names.at(81), c!(b"n"));
        self.memory.set(self.mac_glyph_names.at(82), c!(b"o"));
        self.memory.set(self.mac_glyph_names.at(83), c!(b"p"));
        self.memory.set(self.mac_glyph_names.at(84), c!(b"q"));
        self.memory.set(self.mac_glyph_names.at(85), c!(b"r"));
        self.memory.set(self.mac_glyph_names.at(86), c!(b"s"));
        self.memory.set(self.mac_glyph_names.at(87), c!(b"t"));
        self.memory.set(self.mac_glyph_names.at(88), c!(b"u"));
        self.memory.set(self.mac_glyph_names.at(89), c!(b"v"));
        self.memory.set(self.mac_glyph_names.at(90), c!(b"w"));
        self.memory.set(self.mac_glyph_names.at(91), c!(b"x"));
        self.memory.set(self.mac_glyph_names.at(92), c!(b"y"));
        self.memory.set(self.mac_glyph_names.at(93), c!(b"z"));
        self.memory.set(self.mac_glyph_names.at(94), c!(b"braceleft"));
        self.memory.set(self.mac_glyph_names.at(95), c!(b"bar"));
        self.memory.set(self.mac_glyph_names.at(96), c!(b"braceright"));
        self.memory.set(self.mac_glyph_names.at(97), c!(b"asciitilde"));
        self.memory.set(self.mac_glyph_names.at(98), c!(b"Adieresis"));
        self.memory.set(self.mac_glyph_names.at(99), c!(b"Aring"));
        self.memory.set(self.mac_glyph_names.at(100), c!(b"Ccedilla"));
        self.memory.set(self.mac_glyph_names.at(101), c!(b"Eacute"));
        self.memory.set(self.mac_glyph_names.at(102), c!(b"Ntilde"));
        self.memory.set(self.mac_glyph_names.at(103), c!(b"Odieresis"));
        self.memory.set(self.mac_glyph_names.at(104), c!(b"Udieresis"));
        self.memory.set(self.mac_glyph_names.at(105), c!(b"aacute"));
        self.memory.set(self.mac_glyph_names.at(106), c!(b"agrave"));
        self.memory.set(self.mac_glyph_names.at(107), c!(b"acircumflex"));
        self.memory.set(self.mac_glyph_names.at(108), c!(b"adieresis"));
        self.memory.set(self.mac_glyph_names.at(109), c!(b"atilde"));
        self.memory.set(self.mac_glyph_names.at(110), c!(b"aring"));
        self.memory.set(self.mac_glyph_names.at(111), c!(b"ccedilla"));
        self.memory.set(self.mac_glyph_names.at(112), c!(b"eacute"));
        self.memory.set(self.mac_glyph_names.at(113), c!(b"egrave"));
        self.memory.set(self.mac_glyph_names.at(114), c!(b"ecircumflex"));
        self.memory.set(self.mac_glyph_names.at(115), c!(b"edieresis"));
        self.memory.set(self.mac_glyph_names.at(116), c!(b"iacute"));
        self.memory.set(self.mac_glyph_names.at(117), c!(b"igrave"));
        self.memory.set(self.mac_glyph_names.at(118), c!(b"icircumflex"));
        self.memory.set(self.mac_glyph_names.at(119), c!(b"idieresis"));
        self.memory.set(self.mac_glyph_names.at(120), c!(b"ntilde"));
        self.memory.set(self.mac_glyph_names.at(121), c!(b"oacute"));
        self.memory.set(self.mac_glyph_names.at(122), c!(b"ograve"));
        self.memory.set(self.mac_glyph_names.at(123), c!(b"ocircumflex"));
        self.memory.set(self.mac_glyph_names.at(124), c!(b"odieresis"));
        self.memory.set(self.mac_glyph_names.at(125), c!(b"otilde"));
        self.memory.set(self.mac_glyph_names.at(126), c!(b"uacute"));
        self.memory.set(self.mac_glyph_names.at(127), c!(b"ugrave"));
        self.memory.set(self.mac_glyph_names.at(128), c!(b"ucircumflex"));
        self.memory.set(self.mac_glyph_names.at(129), c!(b"udieresis"));
        self.memory.set(self.mac_glyph_names.at(130), c!(b"dagger"));
        self.memory.set(self.mac_glyph_names.at(131), c!(b"degree"));
        self.memory.set(self.mac_glyph_names.at(132), c!(b"cent"));
        self.memory.set(self.mac_glyph_names.at(133), c!(b"sterling"));
        self.memory.set(self.mac_glyph_names.at(134), c!(b"section"));
        self.memory.set(self.mac_glyph_names.at(135), c!(b"bullet"));
        self.memory.set(self.mac_glyph_names.at(136), c!(b"paragraph"));
        self.memory.set(self.mac_glyph_names.at(137), c!(b"germandbls"));
        self.memory.set(self.mac_glyph_names.at(138), c!(b"registered"));
        self.memory.set(self.mac_glyph_names.at(139), c!(b"copyright"));
        self.memory.set(self.mac_glyph_names.at(140), c!(b"trademark"));
        self.memory.set(self.mac_glyph_names.at(141), c!(b"acute"));
        self.memory.set(self.mac_glyph_names.at(142), c!(b"dieresis"));
        self.memory.set(self.mac_glyph_names.at(143), c!(b"notequal"));
        self.memory.set(self.mac_glyph_names.at(144), c!(b"AE"));
        self.memory.set(self.mac_glyph_names.at(145), c!(b"Oslash"));
        self.memory.set(self.mac_glyph_names.at(146), c!(b"infinity"));
        self.memory.set(self.mac_glyph_names.at(147), c!(b"plusminus"));
        self.memory.set(self.mac_glyph_names.at(148), c!(b"lessequal"));
        self.memory.set(self.mac_glyph_names.at(149), c!(b"greaterequal"));
        self.memory.set(self.mac_glyph_names.at(150), c!(b"yen"));
        self.memory.set(self.mac_glyph_names.at(151), c!(b"mu"));
        self.memory.set(self.mac_glyph_names.at(152), c!(b"partialdiff"));
        self.memory.set(self.mac_glyph_names.at(153), c!(b"Sigma"));
        self.memory.set(self.mac_glyph_names.at(154), c!(b"Pi"));
        self.memory.set(self.mac_glyph_names.at(155), c!(b"pi"));
        self.memory.set(self.mac_glyph_names.at(156), c!(b"integral"));
        self.memory.set(self.mac_glyph_names.at(157), c!(b"ordfeminine"));
        self.memory.set(self.mac_glyph_names.at(158), c!(b"ordmasculine"));
        self.memory.set(self.mac_glyph_names.at(159), c!(b"Omega"));
        self.memory.set(self.mac_glyph_names.at(160), c!(b"ae"));
        self.memory.set(self.mac_glyph_names.at(161), c!(b"oslash"));
        self.memory.set(self.mac_glyph_names.at(162), c!(b"questiondown"));
        self.memory.set(self.mac_glyph_names.at(163), c!(b"exclamdown"));
        self.memory.set(self.mac_glyph_names.at(164), c!(b"logicalnot"));
        self.memory.set(self.mac_glyph_names.at(165), c!(b"radical"));
        self.memory.set(self.mac_glyph_names.at(166), c!(b"florin"));
        self.memory.set(self.mac_glyph_names.at(167), c!(b"approxequal"));
        self.memory.set(self.mac_glyph_names.at(168), c!(b"Delta"));
        self.memory.set(self.mac_glyph_names.at(169), c!(b"guillemotleft"));
        self.memory.set(self.mac_glyph_names.at(170), c!(b"guillemotright"));
        self.memory.set(self.mac_glyph_names.at(171), c!(b"ellipsis"));
        self.memory.set(self.mac_glyph_names.at(172), c!(b"nbspace"));
        self.memory.set(self.mac_glyph_names.at(173), c!(b"Agrave"));
        self.memory.set(self.mac_glyph_names.at(174), c!(b"Atilde"));
        self.memory.set(self.mac_glyph_names.at(175), c!(b"Otilde"));
        self.memory.set(self.mac_glyph_names.at(176), c!(b"OE"));
        self.memory.set(self.mac_glyph_names.at(177), c!(b"oe"));
        self.memory.set(self.mac_glyph_names.at(178), c!(b"endash"));
        self.memory.set(self.mac_glyph_names.at(179), c!(b"emdash"));
        self.memory.set(self.mac_glyph_names.at(180), c!(b"quotedblleft"));
        self.memory.set(self.mac_glyph_names.at(181), c!(b"quotedblright"));
        self.memory.set(self.mac_glyph_names.at(182), c!(b"quoteleft"));
        self.memory.set(self.mac_glyph_names.at(183), c!(b"quoteright"));
        self.memory.set(self.mac_glyph_names.at(184), c!(b"divide"));
        self.memory.set(self.mac_glyph_names.at(185), c!(b"lozenge"));
        self.memory.set(self.mac_glyph_names.at(186), c!(b"ydieresis"));
        self.memory.set(self.mac_glyph_names.at(187), c!(b"Ydieresis"));
        self.memory.set(self.mac_glyph_names.at(188), c!(b"fraction"));
        self.memory.set(self.mac_glyph_names.at(189), c!(b"currency"));
        self.memory.set(self.mac_glyph_names.at(190), c!(b"guilsinglleft"));
        self.memory.set(self.mac_glyph_names.at(191), c!(b"guilsinglright"));
        self.memory.set(self.mac_glyph_names.at(192), c!(b"fi"));
        self.memory.set(self.mac_glyph_names.at(193), c!(b"fl"));
        self.memory.set(self.mac_glyph_names.at(194), c!(b"daggerdbl"));
        self.memory.set(self.mac_glyph_names.at(195), c!(b"periodcentered"));
        self.memory.set(self.mac_glyph_names.at(196), c!(b"quotesinglbase"));
        self.memory.set(self.mac_glyph_names.at(197), c!(b"quotedblbase"));
        self.memory.set(self.mac_glyph_names.at(198), c!(b"perthousand"));
        self.memory.set(self.mac_glyph_names.at(199), c!(b"Acircumflex"));
        self.memory.set(self.mac_glyph_names.at(200), c!(b"Ecircumflex"));
        self.memory.set(self.mac_glyph_names.at(201), c!(b"Aacute"));
        self.memory.set(self.mac_glyph_names.at(202), c!(b"Edieresis"));
        self.memory.set(self.mac_glyph_names.at(203), c!(b"Egrave"));
        self.memory.set(self.mac_glyph_names.at(204), c!(b"Iacute"));
        self.memory.set(self.mac_glyph_names.at(205), c!(b"Icircumflex"));
        self.memory.set(self.mac_glyph_names.at(206), c!(b"Idieresis"));
        self.memory.set(self.mac_glyph_names.at(207), c!(b"Igrave"));
        self.memory.set(self.mac_glyph_names.at(208), c!(b"Oacute"));
        self.memory.set(self.mac_glyph_names.at(209), c!(b"Ocircumflex"));
        self.memory.set(self.mac_glyph_names.at(210), c!(b"applelogo"));
        self.memory.set(self.mac_glyph_names.at(211), c!(b"Ograve"));
        self.memory.set(self.mac_glyph_names.at(212), c!(b"Uacute"));
        self.memory.set(self.mac_glyph_names.at(213), c!(b"Ucircumflex"));
        self.memory.set(self.mac_glyph_names.at(214), c!(b"Ugrave"));
        self.memory.set(self.mac_glyph_names.at(215), c!(b"dotlessi"));
        self.memory.set(self.mac_glyph_names.at(216), c!(b"circumflex"));
        self.memory.set(self.mac_glyph_names.at(217), c!(b"tilde"));
        self.memory.set(self.mac_glyph_names.at(218), c!(b"macron"));
        self.memory.set(self.mac_glyph_names.at(219), c!(b"breve"));
        self.memory.set(self.mac_glyph_names.at(220), c!(b"dotaccent"));
        self.memory.set(self.mac_glyph_names.at(221), c!(b"ring"));
        self.memory.set(self.mac_glyph_names.at(222), c!(b"cedilla"));
        self.memory.set(self.mac_glyph_names.at(223), c!(b"hungarumlaut"));
        self.memory.set(self.mac_glyph_names.at(224), c!(b"ogonek"));
        self.memory.set(self.mac_glyph_names.at(225), c!(b"caron"));
        self.memory.set(self.mac_glyph_names.at(226), c!(b"Lslash"));
        self.memory.set(self.mac_glyph_names.at(227), c!(b"lslash"));
        self.memory.set(self.mac_glyph_names.at(228), c!(b"Scaron"));
        self.memory.set(self.mac_glyph_names.at(229), c!(b"scaron"));
        self.memory.set(self.mac_glyph_names.at(230), c!(b"Zcaron"));
        self.memory.set(self.mac_glyph_names.at(231), c!(b"zcaron"));
        self.memory.set(self.mac_glyph_names.at(232), c!(b"brokenbar"));
        self.memory.set(self.mac_glyph_names.at(233), c!(b"Eth"));
        self.memory.set(self.mac_glyph_names.at(234), c!(b"eth"));
        self.memory.set(self.mac_glyph_names.at(235), c!(b"Yacute"));
        self.memory.set(self.mac_glyph_names.at(236), c!(b"yacute"));
        self.memory.set(self.mac_glyph_names.at(237), c!(b"Thorn"));
        self.memory.set(self.mac_glyph_names.at(238), c!(b"thorn"));
        self.memory.set(self.mac_glyph_names.at(239), c!(b"minus"));
        self.memory.set(self.mac_glyph_names.at(240), c!(b"multiply"));
        self.memory.set(self.mac_glyph_names.at(241), c!(b"onesuperior"));
        self.memory.set(self.mac_glyph_names.at(242), c!(b"twosuperior"));
        self.memory.set(self.mac_glyph_names.at(243), c!(b"threesuperior"));
        self.memory.set(self.mac_glyph_names.at(244), c!(b"onehalf"));
        self.memory.set(self.mac_glyph_names.at(245), c!(b"onequarter"));
        self.memory.set(self.mac_glyph_names.at(246), c!(b"threequarters"));
        self.memory.set(self.mac_glyph_names.at(247), c!(b"franc"));
        self.memory.set(self.mac_glyph_names.at(248), c!(b"Gbreve"));
        self.memory.set(self.mac_glyph_names.at(249), c!(b"gbreve"));
        self.memory.set(self.mac_glyph_names.at(250), c!(b"Idot"));
        self.memory.set(self.mac_glyph_names.at(251), c!(b"Scedilla"));
        self.memory.set(self.mac_glyph_names.at(252), c!(b"scedilla"));
        self.memory.set(self.mac_glyph_names.at(253), c!(b"Cacute"));
        self.memory.set(self.mac_glyph_names.at(254), c!(b"cacute"));
        self.memory.set(self.mac_glyph_names.at(255), c!(b"Ccaron"));
        self.memory.set(self.mac_glyph_names.at(256), c!(b"ccaron"));
        self.memory.set(self.mac_glyph_names.at(257), c!(b"dmacron"));
        self.memory.set(self.ambiguous_names.at(0), c!(b"Delta"));
        self.memory.set(self.ambiguous_names.at(1), c!(b"Omega"));
        self.memory.set(self.ambiguous_names.at(2), c!(b"Pi"));
        self.memory.set(self.ambiguous_names.at(3), c!(b"Sigma"));
        self.memory.set(self.ambiguous_names.at(4), c!(b"dmacron"));
        self.memory.set(self.ambiguous_names.at(5), c!(b"macron"));
        self.memory.set(self.ambiguous_names.at(6), c!(b"periodcentered"));
        self.memory.set(self.newtabnames.at(0), c!(b"OS/2"));
        self.memory.set(self.newtabnames.at(1), c!(b"PCLT"));
        self.memory.set(self.newtabnames.at(2), c!(b"cmap"));
        self.memory.set(self.newtabnames.at(3), c!(b"cvt "));
        self.memory.set(self.newtabnames.at(4), c!(b"fpgm"));
        self.memory.set(self.newtabnames.at(5), c!(b"glyf"));
        self.memory.set(self.newtabnames.at(6), c!(b"head"));
        self.memory.set(self.newtabnames.at(7), c!(b"hhea"));
        self.memory.set(self.newtabnames.at(8), c!(b"hmtx"));
        self.memory.set(self.newtabnames.at(9), c!(b"loca"));
        self.memory.set(self.newtabnames.at(10), c!(b"maxp"));
        self.memory.set(self.newtabnames.at(11), c!(b"name"));
        self.memory.set(self.newtabnames.at(12), c!(b"post"));
        self.memory.set(self.newtabnames.at(13), c!(b"prep"));
        self.memory.set(self.sRGB_xy.redx(), 64000);
        self.memory.set(self.sRGB_xy.redy(), 33000);
        self.memory.set(self.sRGB_xy.greenx(), 30000);
        self.memory.set(self.sRGB_xy.greeny(), 60000);
        self.memory.set(self.sRGB_xy.bluex(), 15000);
        self.memory.set(self.sRGB_xy.bluey(), 6000);
        self.memory.set(self.sRGB_xy.whitex(), 31270);
        self.memory.set(self.sRGB_xy.whitey(), 32900);
        self.memory.set(self.D50_nCIEXYZ.at(2), 246);
        self.memory.set(self.D50_nCIEXYZ.at(3), 214);
        self.memory.set(self.D50_nCIEXYZ.at(5), 1);
        self.memory.set(self.D50_nCIEXYZ.at(10), 211);
        self.memory.set(self.D50_nCIEXYZ.at(11), 45);
        self.memory.set(self.png_sRGB_checks.at(0).adler(), 171956726);
        self.memory.set(self.png_sRGB_checks.at(0).crc(), 998732473);
        self.memory.set(self.png_sRGB_checks.at(0).length(), 3048);
        self.memory.set(self.png_sRGB_checks.at(0).md5().at(0), 704134622);
        self.memory.set(self.png_sRGB_checks.at(0).md5().at(1), 2951894446);
        self.memory.set(self.png_sRGB_checks.at(0).md5().at(2), 2017655524);
        self.memory.set(self.png_sRGB_checks.at(0).md5().at(3), 3397597453);
        self.memory.set(self.png_sRGB_checks.at(0).have_md5(), 1);
        self.memory.set(self.png_sRGB_checks.at(1).adler(), 1225385441);
        self.memory.set(self.png_sRGB_checks.at(1).crc(), 1115601697);
        self.memory.set(self.png_sRGB_checks.at(1).length(), 3052);
        self.memory.set(self.png_sRGB_checks.at(1).md5().at(0), 3378239031);
        self.memory.set(self.png_sRGB_checks.at(1).md5().at(1), 3915221563);
        self.memory.set(self.png_sRGB_checks.at(1).md5().at(2), 234065817);
        self.memory.set(self.png_sRGB_checks.at(1).md5().at(3), 3241280393);
        self.memory.set(self.png_sRGB_checks.at(1).have_md5(), 1);
        self.memory.set(self.png_sRGB_checks.at(1).intent(), 1);
        self.memory.set(self.png_sRGB_checks.at(2).adler(), 4246815905);
        self.memory.set(self.png_sRGB_checks.at(2).crc(), 812636334);
        self.memory.set(self.png_sRGB_checks.at(2).length(), 60988);
        self.memory.set(self.png_sRGB_checks.at(2).md5().at(0), 4234556280);
        self.memory.set(self.png_sRGB_checks.at(2).md5().at(1), 937592939);
        self.memory.set(self.png_sRGB_checks.at(2).md5().at(2), 4252166531);
        self.memory.set(self.png_sRGB_checks.at(2).md5().at(3), 2183721400);
        self.memory.set(self.png_sRGB_checks.at(2).have_md5(), 1);
        self.memory.set(self.png_sRGB_checks.at(3).adler(), 547108306);
        self.memory.set(self.png_sRGB_checks.at(3).crc(), 3153033234);
        self.memory.set(self.png_sRGB_checks.at(3).length(), 60960);
        self.memory.set(self.png_sRGB_checks.at(3).md5().at(0), 878062271);
        self.memory.set(self.png_sRGB_checks.at(3).md5().at(1), 2571947270);
        self.memory.set(self.png_sRGB_checks.at(3).md5().at(2), 1831622433);
        self.memory.set(self.png_sRGB_checks.at(3).md5().at(3), 3503721565);
        self.memory.set(self.png_sRGB_checks.at(3).have_md5(), 1);
        self.memory.set(self.png_sRGB_checks.at(4).adler(), 2689914722);
        self.memory.set(self.png_sRGB_checks.at(4).crc(), 1565600206);
        self.memory.set(self.png_sRGB_checks.at(4).length(), 3024);
        self.memory.set(self.png_sRGB_checks.at(4).intent(), 1);
        self.memory.set(self.png_sRGB_checks.at(5).adler(), 4152685563);
        self.memory.set(self.png_sRGB_checks.at(5).crc(), 405710162);
        self.memory.set(self.png_sRGB_checks.at(5).length(), 3144);
        self.memory.set(self.png_sRGB_checks.at(5).is_broken(), 1);
        self.memory.set(self.png_sRGB_checks.at(6).adler(), 60355580);
        self.memory.set(self.png_sRGB_checks.at(6).crc(), 4070462061);
        self.memory.set(self.png_sRGB_checks.at(6).length(), 3144);
        self.memory.set(self.png_sRGB_checks.at(6).is_broken(), 1);
        self.memory.set(self.png_sRGB_checks.at(6).intent(), 1);
        self.memory.set(self.png_digit.at(0), b'0' as i8);
        self.memory.set(self.png_digit.at(1), b'1' as i8);
        self.memory.set(self.png_digit.at(2), b'2' as i8);
        self.memory.set(self.png_digit.at(3), b'3' as i8);
        self.memory.set(self.png_digit.at(4), b'4' as i8);
        self.memory.set(self.png_digit.at(5), b'5' as i8);
        self.memory.set(self.png_digit.at(6), b'6' as i8);
        self.memory.set(self.png_digit.at(7), b'7' as i8);
        self.memory.set(self.png_digit.at(8), b'8' as i8);
        self.memory.set(self.png_digit.at(9), b'9' as i8);
        self.memory.set(self.png_digit.at(10), b'A' as i8);
        self.memory.set(self.png_digit.at(11), b'B' as i8);
        self.memory.set(self.png_digit.at(12), b'C' as i8);
        self.memory.set(self.png_digit.at(13), b'D' as i8);
        self.memory.set(self.png_digit.at(14), b'E' as i8);
        self.memory.set(self.png_digit.at(15), b'F' as i8);
        {
            static ROWS: [u8; 256] = [
                0, 128, 64, 192, 32, 160, 96, 224, 16, 144, 80, 208, 48, 176, 112, 240, 8, 136, 72, 200, 40, 168,
                104, 232, 24, 152, 88, 216, 56, 184, 120, 248, 4, 132, 68, 196, 36, 164, 100, 228, 20, 148, 84, 212,
                52, 180, 116, 244, 12, 140, 76, 204, 44, 172, 108, 236, 28, 156, 92, 220, 60, 188, 124, 252, 2, 130,
                66, 194, 34, 162, 98, 226, 18, 146, 82, 210, 50, 178, 114, 242, 10, 138, 74, 202, 42, 170, 106, 234,
                26, 154, 90, 218, 58, 186, 122, 250, 6, 134, 70, 198, 38, 166, 102, 230, 22, 150, 86, 214, 54, 182,
                118, 246, 14, 142, 78, 206, 46, 174, 110, 238, 30, 158, 94, 222, 62, 190, 126, 254, 1, 129, 65, 193,
                33, 161, 97, 225, 17, 145, 81, 209, 49, 177, 113, 241, 9, 137, 73, 201, 41, 169, 105, 233, 25, 153,
                89, 217, 57, 185, 121, 249, 5, 133, 69, 197, 37, 165, 101, 229, 21, 149, 85, 213, 53, 181, 117, 245,
                13, 141, 77, 205, 45, 173, 109, 237, 29, 157, 93, 221, 61, 189, 125, 253, 3, 131, 67, 195, 35, 163,
                99, 227, 19, 147, 83, 211, 51, 179, 115, 243, 11, 139, 75, 203, 43, 171, 107, 235, 27, 155, 91, 219,
                59, 187, 123, 251, 7, 135, 71, 199, 39, 167, 103, 231, 23, 151, 87, 215, 55, 183, 119, 247, 15, 143,
                79, 207, 47, 175, 111, 239, 31, 159, 95, 223, 63, 191, 127, 255,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.onebppswaptable.at(i), value);
            }
        }
        {
            static ROWS: [u8; 256] = [
                0, 64, 128, 192, 16, 80, 144, 208, 32, 96, 160, 224, 48, 112, 176, 240, 4, 68, 132, 196, 20, 84, 148,
                212, 36, 100, 164, 228, 52, 116, 180, 244, 8, 72, 136, 200, 24, 88, 152, 216, 40, 104, 168, 232, 56,
                120, 184, 248, 12, 76, 140, 204, 28, 92, 156, 220, 44, 108, 172, 236, 60, 124, 188, 252, 1, 65, 129,
                193, 17, 81, 145, 209, 33, 97, 161, 225, 49, 113, 177, 241, 5, 69, 133, 197, 21, 85, 149, 213, 37,
                101, 165, 229, 53, 117, 181, 245, 9, 73, 137, 201, 25, 89, 153, 217, 41, 105, 169, 233, 57, 121, 185,
                249, 13, 77, 141, 205, 29, 93, 157, 221, 45, 109, 173, 237, 61, 125, 189, 253, 2, 66, 130, 194, 18,
                82, 146, 210, 34, 98, 162, 226, 50, 114, 178, 242, 6, 70, 134, 198, 22, 86, 150, 214, 38, 102, 166,
                230, 54, 118, 182, 246, 10, 74, 138, 202, 26, 90, 154, 218, 42, 106, 170, 234, 58, 122, 186, 250, 14,
                78, 142, 206, 30, 94, 158, 222, 46, 110, 174, 238, 62, 126, 190, 254, 3, 67, 131, 195, 19, 83, 147,
                211, 35, 99, 163, 227, 51, 115, 179, 243, 7, 71, 135, 199, 23, 87, 151, 215, 39, 103, 167, 231, 55,
                119, 183, 247, 11, 75, 139, 203, 27, 91, 155, 219, 43, 107, 171, 235, 59, 123, 187, 251, 15, 79, 143,
                207, 31, 95, 159, 223, 47, 111, 175, 239, 63, 127, 191, 255,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.twobppswaptable.at(i), value);
            }
        }
        {
            static ROWS: [u8; 256] = [
                0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240, 1, 17, 33, 49, 65, 81, 97,
                113, 129, 145, 161, 177, 193, 209, 225, 241, 2, 18, 34, 50, 66, 82, 98, 114, 130, 146, 162, 178, 194,
                210, 226, 242, 3, 19, 35, 51, 67, 83, 99, 115, 131, 147, 163, 179, 195, 211, 227, 243, 4, 20, 36, 52,
                68, 84, 100, 116, 132, 148, 164, 180, 196, 212, 228, 244, 5, 21, 37, 53, 69, 85, 101, 117, 133, 149,
                165, 181, 197, 213, 229, 245, 6, 22, 38, 54, 70, 86, 102, 118, 134, 150, 166, 182, 198, 214, 230,
                246, 7, 23, 39, 55, 71, 87, 103, 119, 135, 151, 167, 183, 199, 215, 231, 247, 8, 24, 40, 56, 72, 88,
                104, 120, 136, 152, 168, 184, 200, 216, 232, 248, 9, 25, 41, 57, 73, 89, 105, 121, 137, 153, 169,
                185, 201, 217, 233, 249, 10, 26, 42, 58, 74, 90, 106, 122, 138, 154, 170, 186, 202, 218, 234, 250,
                11, 27, 43, 59, 75, 91, 107, 123, 139, 155, 171, 187, 203, 219, 235, 251, 12, 28, 44, 60, 76, 92,
                108, 124, 140, 156, 172, 188, 204, 220, 236, 252, 13, 29, 45, 61, 77, 93, 109, 125, 141, 157, 173,
                189, 205, 221, 237, 253, 14, 30, 46, 62, 78, 94, 110, 126, 142, 158, 174, 190, 206, 222, 238, 254,
                15, 31, 47, 63, 79, 95, 111, 127, 143, 159, 175, 191, 207, 223, 239, 255,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.fourbppswaptable.at(i), value);
            }
        }
        {
            static ROWS: [u32; 256] = [
                0, 1996959894, 3993919788, 2567524794, 124634137, 1886057615, 3915621685, 2657392035, 249268274,
                2044508324, 3772115230, 2547177864, 162941995, 2125561021, 3887607047, 2428444049, 498536548,
                1789927666, 4089016648, 2227061214, 450548861, 1843258603, 4107580753, 2211677639, 325883990,
                1684777152, 4251122042, 2321926636, 335633487, 1661365465, 4195302755, 2366115317, 997073096,
                1281953886, 3579855332, 2724688242, 1006888145, 1258607687, 3524101629, 2768942443, 901097722,
                1119000684, 3686517206, 2898065728, 853044451, 1172266101, 3705015759, 2882616665, 651767980,
                1373503546, 3369554304, 3218104598, 565507253, 1454621731, 3485111705, 3099436303, 671266974,
                1594198024, 3322730930, 2970347812, 795835527, 1483230225, 3244367275, 3060149565, 1994146192,
                31158534, 2563907772, 4023717930, 1907459465, 112637215, 2680153253, 3904427059, 2013776290,
                251722036, 2517215374, 3775830040, 2137656763, 141376813, 2439277719, 3865271297, 1802195444,
                476864866, 2238001368, 4066508878, 1812370925, 453092731, 2181625025, 4111451223, 1706088902,
                314042704, 2344532202, 4240017532, 1658658271, 366619977, 2362670323, 4224994405, 1303535960,
                984961486, 2747007092, 3569037538, 1256170817, 1037604311, 2765210733, 3554079995, 1131014506,
                879679996, 2909243462, 3663771856, 1141124467, 855842277, 2852801631, 3708648649, 1342533948,
                654459306, 3188396048, 3373015174, 1466479909, 544179635, 3110523913, 3462522015, 1591671054,
                702138776, 2966460450, 3352799412, 1504918807, 783551873, 3082640443, 3233442989, 3988292384,
                2596254646, 62317068, 1957810842, 3939845945, 2647816111, 81470997, 1943803523, 3814918930,
                2489596804, 225274430, 2053790376, 3826175755, 2466906013, 167816743, 2097651377, 4027552580,
                2265490386, 503444072, 1762050814, 4150417245, 2154129355, 426522225, 1852507879, 4275313526,
                2312317920, 282753626, 1742555852, 4189708143, 2394877945, 397917763, 1622183637, 3604390888,
                2714866558, 953729732, 1340076626, 3518719985, 2797360999, 1068828381, 1219638859, 3624741850,
                2936675148, 906185462, 1090812512, 3747672003, 2825379669, 829329135, 1181335161, 3412177804,
                3160834842, 628085408, 1382605366, 3423369109, 3138078467, 570562233, 1426400815, 3317316542,
                2998733608, 733239954, 1555261956, 3268935591, 3050360625, 752459403, 1541320221, 2607071920,
                3965973030, 1969922972, 40735498, 2617837225, 3943577151, 1913087877, 83908371, 2512341634,
                3803740692, 2075208622, 213261112, 2463272603, 3855990285, 2094854071, 198958881, 2262029012,
                4057260610, 1759359992, 534414190, 2176718541, 4139329115, 1873836001, 414664567, 2282248934,
                4279200368, 1711684554, 285281116, 2405801727, 4167216745, 1634467795, 376229701, 2685067896,
                3608007406, 1308918612, 956543938, 2808555105, 3495958263, 1231636301, 1047427035, 2932959818,
                3654703836, 1088359270, 936918000, 2847714899, 3736837829, 1202900863, 817233897, 3183342108,
                3401237130, 1404277552, 615818150, 3134207493, 3453421203, 1423857449, 601450431, 3009837614,
                3294710456, 1567103746, 711928724, 3020668471, 3272380065, 1510334235, 755167117,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.crc_table.at(i), value);
            }
        }
        {
            static ROWS: [u64; 256] = [
                0, 10822158112253804544, 3197853625774768128, 13425522516902805504, 1856728823215685632,
                10373032871009976320, 3865605707545968640, 11787438229479751680, 3641401151905071104,
                11869479230184095744, 2227546648760811520, 9861144405086306304, 3120068791631872000,
                13653983325004496896, 517272834494431232, 10456724535020355584, 7210464338602098688,
                17447138925746323456, 5220157896427307008, 16015291224051154944, 9067111755007655936,
                16997954353824268288, 5887846232293900288, 14377129945044353024, 6239856112582000640,
                13882463928610455552, 8861222580594409472, 17062280306649726976, 5718446812264660992,
                15666904225986641920, 7150889349750456320, 17657779115672993792, 14420647206522454016,
                6778033214331027456, 16447533782078062592, 8246486338174451712, 15124217004849889280,
                5175766591924600832, 18268022659092578304, 7761121236628799488, 18061885544807268352,
                7825200349093822464, 15477108143707652096, 4681980734548738048, 16387710853354356736,
                8456879687740686336, 14919817380929470464, 6430526375324549120, 12407655730637701120,
                4179584893673537536, 9246408763961769984, 1612799660332679168, 13111302469009276928,
                2577382068711325696, 11066957057553858560, 1127515879697809408, 11436893624529321984,
                614747254716104704, 12887345853240442880, 2659669909776105472, 9762800339886538752,
                1246485924041195520, 12330118836366868480, 4408292542135664640, 10394831814312067072,
                464393033937321984, 13556066428662054912, 3031157771694243840, 9909521653988065280,
                2284932522846453760, 11953890000568844288, 3734813297568907264, 11729914916440637440,
                3817082223597715456, 10279476689322901504, 1772182812900720640, 13478546353483153408,
                3259881586413273088, 10911206571144904704, 98063131388936192, 17604970525673652224,
                7089066155972755456, 15578062732979601408, 5620601126479986688, 17119596619445043200,
                8909528653298139136, 13975804898076262400, 6324197321676423168, 14328677637294129152,
                5830392480545112064, 16913477904799629312, 8973626749518610432, 16077249657759072256,
                5273110522449887232, 17545130846577491968, 7299443270562611200, 6368567391860817920,
                14866863105639448576, 8358888316665331712, 16298733570661285888, 4730432492543148032,
                15534560246188998656, 7909677347874275328, 18155372199563755520, 7703804374077669376,
                18219714937121406976, 5082426172214607872, 15039877445022908416, 8299294378417979392,
                16509355326588321792, 6866875257093881856, 14518494541574569984, 4355268155799502848,
                12268089226460921856, 1157438014905909248, 9664738857765044224, 2717192673059405824,
                12935867687921254400, 708303986158993408, 11521441284111728640, 1079138081040236544,
                11009569534200774656, 2492971848082391040, 13017891972612882432, 1674691831285153792,
                9299286915251437568, 4277502339771793408, 12496568399842770944, 2342919559209549824,
                13165076803879960576, 928504597192900608, 11156174338724462592, 4127502784507412480,
                12643806050617655296, 1524146334137843712, 9445979654935543808, 1300242744035246080,
                9528320023450353664, 4497527080484864000, 12131125618494406656, 850915227011645440,
                11384828909980745728, 2859222856376516608, 12798675424485834752, 4941310739622133760,
                15177984545082310656, 7562107952669130752, 18357242079156895744, 6725953381497569280,
                14656795112730787840, 8157826629658214400, 16647111192812191744, 8510630108233465856,
                16153237073858396160, 6519763172826546176, 14720821766465257472, 8061366337114472448,
                18009822951972536320, 4881540355528327168, 15388430903134912512, 16763478452614463488,
                9120864159775326208, 14178132311945510912, 5977085185869479936, 17395078592064389120,
                7446627930030997504, 15926616414429904896, 5419715223894360064, 15720674145630945280,
                5483988717989265408, 17747000812069978112, 6951873652019167232, 14118609867723767808,
                6187778384282517504, 17261855578490142720, 8772564873532932096, 10138554710647373824,
                1910483624575107072, 11588446995882180608, 3954838124181323776, 10770091104192692224,
                236170403247030272, 13336849691556446208, 3397408831527976960, 13707755246103560192,
                2885608558462763008, 10545939574218031104, 318263931401404416, 12105631551618809856,
                3589316903845232640, 10060717400594055168, 2138891355470954496, 12736853313039892480,
                2806415383068672000, 11286982141864312832, 762072617313107968, 12179432807889633280,
                4554844475611938816, 9612660115853279232, 1393582631169294336, 9388527019878252544,
                1475695108719378432, 12550319928437112832, 4043025253151014912, 11209128047078801408,
                990464147592314880, 13254054653508714496, 2440910363349221376, 15335552253629038592,
                4819648682792058880, 17920910780983672832, 7963448392800010240, 14778208688522919936,
                6568141572779540480, 16246648171550212096, 8595039727566979072, 16598588756835958784,
                8100304467670335488, 14572248054443802624, 6632396048759259136, 18419271190846636032,
                7615132837221498880, 15276046525420011520, 5030358150541213696, 8710536311599005696,
                17208832343205216256, 6089715854189002752, 14029560807537246208, 7000396637751214080,
                17804524623325298688, 5568535226520436736, 15814229829101813760, 5362328851592511488,
                15878239663744352256, 7353216282583367680, 17310667323463434240, 6029964385131167744,
                14240025633949220864, 9209775781008375808, 16861394747661484032, 2085938196872429568,
                9998759499462082560, 3500338504460664832, 12007639098211696640, 375717116214509568,
                10594392448903938048, 2979094130887491584, 13792231128192516096, 3349102191888564224,
                13279533945696813056, 151829761088290816, 10676749567791202304, 4016660785383079936,
                11641256118457466880, 2008329842935726080, 10227395671078469632,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.crc_big_table.at(i), value);
            }
        }
        {
            static ROWS: [u32; 256] = [
                0, 2940506695, 2247631567, 717009032, 3498132447, 2143670680, 1434018064, 4198363991, 2054390271,
                3577156536, 4287341360, 1355755895, 2868036128, 95834215, 789242095, 2152624808, 4108780542,
                1537446329, 1897865521, 3730551670, 610680865, 2334315110, 2711511790, 249229481, 2392097281,
                567283782, 191668430, 2754097801, 1578484190, 4048638873, 3689800465, 1957261654, 851378621,
                2650510330, 3074892658, 402895157, 3795731042, 1299894309, 1741054125, 3364025066, 1221361730,
                3884454405, 3442778765, 1651519690, 2555233181, 923357658, 498458962, 3002168085, 3327656515,
                1763479556, 1134567564, 3974410955, 383336860, 3114128347, 2468438867, 1013313812, 3156968380,
                326046203, 970170739, 2526491444, 1823129699, 3287175716, 3914523308, 1175875819, 1702757242,
                3392835901, 3766886837, 1338160114, 3053404325, 448516834, 805790314, 2672029741, 520979077,
                2957578434, 2599788618, 900805133, 3482108250, 1623741213, 1249174421, 3845157330, 2442723460,
                1054708419, 341910091, 3139809292, 1092109147, 3999060252, 3303039380, 1805972435, 3958014331,
                1152258876, 1846715316, 3243651571, 996917924, 2486128867, 3197362283, 299332140, 1472266951,
                4169502848, 3526959112, 2105389647, 2269135128, 671404895, 45638615, 2919035280, 766673720,
                2197164415, 2823463415, 118371248, 4248027367, 1383551648, 2026627624, 3616501871, 2737176889,
                207786878, 652092406, 2308616625, 1940341478, 3705917601, 4133445673, 1495003758, 3646259398,
                1980830337, 1554883081, 4092145742, 164938521, 2794475870, 2351751638, 594047889, 3405514484,
                1706595507, 1325671483, 3762337404, 444417323, 3040466796, 2676320228, 818017699, 2962196235,
                533402956, 897033668, 2587047811, 1611580628, 3477755539, 3858163227, 1253209180, 1041958154,
                2438960973, 3152226245, 346535298, 4003088085, 1105122450, 1801610266, 3290887773, 1147700469,
                3945535154, 3247482426, 1859400829, 2498348842, 1001215341, 286385637, 3193272226, 4165142345,
                1460114702, 2109416838, 3539974081, 683820182, 2273760977, 2906285657, 41874462, 2184218294,
                762582257, 130589817, 2827761214, 1387382121, 4260714286, 3611944870, 2014148065, 212075703,
                2749404912, 2304517752, 639153215, 3693430632, 1935791407, 1507681703, 4137285600, 1993835848,
                3650295567, 4079986567, 1550529984, 2790704791, 152196304, 598664280, 2364175903, 2944533902,
                13014985, 712648513, 2235479302, 2130921041, 3494368278, 4210779294, 1438643929, 3589375089,
                2058688054, 1342809790, 4283249913, 91277230, 2855556585, 2156455265, 801928998, 1533347440,
                4095841335, 3734840511, 1910093560, 2346993071, 614520808, 236742496, 2706961703, 555124623,
                2387744200, 2767103296, 195704583, 4053255248, 1590908439, 1953490591, 3677058264, 2638021683,
                846829172, 415573756, 3078730939, 1304184812, 3807958443, 3359925539, 1728116580, 3880682956,
                1208620939, 1656137475, 3455202628, 936363539, 2559267924, 2990007516, 494106267, 1775896525,
                3332281738, 3961660674, 1130805061, 3109766162, 371185237, 1017341661, 2481452186, 329877042,
                3169653877, 2521933053, 957691578, 3274229229, 1819039658, 1188095778, 3918820709,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.crc_braid_table.at(0).elements().at(i), value);
            }
        }
        {
            static ROWS: [u32; 256] = [
                0, 1317604265, 2635208530, 3550158075, 3780454629, 2950439756, 2085044151, 852374558, 433805195,
                1465015330, 2227781849, 3393211248, 4170088302, 3053941959, 1704749116, 722822037, 867610390,
                2101322943, 2930030660, 3761091565, 3538126835, 2624228442, 1341231265, 24681224, 711850141,
                1692726068, 3078614991, 4193707110, 3409498232, 2243025873, 1445644074, 413387907, 1735220780,
                702829957, 4202645886, 3036037847, 2251847369, 3367075168, 455762331, 1436772914, 2125859239,
                809435662, 3819183861, 2905412956, 2682462530, 3513395947, 49362448, 1282948537, 1423700282,
                441645715, 3385452136, 2269179329, 3046037983, 4211593846, 681365133, 1712702756, 1291888305,
                59354392, 3490886115, 2661005898, 2891288148, 3806103037, 826775814, 2144244399, 3470441560,
                2152970225, 1405659914, 490840227, 797938877, 1627823892, 2996667375, 4229204038, 3607227347,
                2575884410, 1242823809, 77264680, 911524662, 2027800735, 2873545828, 3855605709, 4251718478,
                3018135783, 1618871324, 787943349, 473512875, 1387278338, 2167090425, 3483510608, 3837215941,
                2856210284, 2040877975, 925653054, 98724896, 1265330057, 2565897074, 3598282971, 2847400564,
                3879659997, 883291430, 2049769103, 1222822545, 107725112, 3589332419, 2608453226, 2959914495,
                4276469334, 763273901, 1677175044, 1362730266, 531666611, 3425405512, 2191688161, 2583776610,
                3565700811, 118708784, 1234850201, 2069128583, 903704110, 3863376597, 2832169340, 2212109033,
                3444773184, 516427195, 1346438674, 1653551628, 738605477, 4288488798, 2970889975, 1187282673,
                139294040, 3688262051, 2506056202, 2811319828, 3910688189, 981680454, 1946831599, 1595877754,
                295051987, 3255647784, 2357474689, 3192521119, 4039313974, 592975565, 1842421092, 1970459111,
                1006361166, 3898656437, 2800340252, 2485647618, 3668898475, 154529360, 1203561977, 1823049324,
                572558789, 4055601470, 3207764631, 2382147209, 3279267104, 284080603, 1583854194, 564732125,
                1864379252, 3166386063, 4063378470, 3237742648, 2390033297, 1575886698, 325522627, 947025750,
                1996193023, 2774556676, 3957943213, 3643236275, 2544784410, 1144342753, 180110152, 304058315,
                1553368162, 2400032921, 3246691120, 4081755950, 3183717511, 1851306108, 550616021, 197449792,
                1162728425, 2530660114, 3630154939, 3935432869, 2753100556, 2005133303, 957017182, 2283717289,
                3331836160, 353162747, 1535499858, 1766582860, 667083237, 4099538206, 3134256823, 2445645090,
                3746340491, 215450224, 1113491929, 1888533959, 1041872494, 3984763541, 2735448380, 3148377535,
                4112606742, 649755373, 1748201796, 1526547802, 343166707, 3354350088, 2305186209, 2725460532,
                3975819677, 1063333222, 1911039695, 1126568657, 229579128, 3727951235, 2428309034, 4017331333,
                2717554476, 1918995415, 1021870206, 237417568, 1085259721, 2469700402, 3720194203, 4138257166,
                3089219751, 1807408220, 624154613, 402514923, 1500833858, 2330981561, 3295084304, 3703911315,
                2454468666, 1104618689, 257830760, 1032854390, 1931022559, 2692877348, 3993700237, 3307103256,
                2341957553, 1477210954, 377845987, 608914685, 1791117140, 3109641135, 4157624326,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.crc_braid_table.at(1).elements().at(i), value);
            }
        }
        {
            static ROWS: [u32; 256] = [
                0, 2374565346, 3227581829, 1307050087, 1538325835, 3593994409, 2614100174, 374930732, 3076651670,
                988350324, 1996556051, 4203346673, 3973122013, 1633286719, 749861464, 2704869306, 3048403821,
                943328911, 1976700648, 4166710026, 3993112102, 1670050756, 778236835, 2750025281, 47385083,
                2405168153, 3266573438, 1329269148, 1499722928, 3572173138, 2567113013, 344716503, 2954158235,
                1033641337, 1886657822, 4261208316, 3953401296, 1714217010, 734322773, 2790006199, 125114893,
                2331895791, 3340101512, 1251809898, 1556473670, 3511491236, 2628065987, 288220961, 94770166,
                2284776980, 3318148723, 1213076369, 1578561213, 3550352223, 2658538296, 335474394, 2999445856,
                1062147202, 1923552485, 4281329927, 3916895275, 1694493129, 689433006, 2761888844, 3143157623,
                919616149, 2067282674, 4138780432, 3773315644, 1835059166, 545834937, 2902473307, 205077985,
                2175909891, 3428434020, 1104231814, 1468645546, 3657514312, 2548645167, 442613965, 250229786,
                2204289528, 3465202079, 1124217981, 1432013137, 3637654707, 2503619796, 414370102, 3112947340,
                872625006, 2045457161, 4100181739, 3795530695, 1874054693, 576441922, 2949854112, 189540332,
                2261047822, 3408714345, 1185163147, 1358748327, 3715376965, 2426152738, 487905984, 3157122426,
                832905368, 2085429503, 4056276253, 3885834289, 1779817939, 670948788, 2859802710, 3204371585,
                863381859, 2124294404, 4078359782, 3847104970, 1757860904, 623825999, 2829461933, 161426967,
                2216154101, 3388986258, 1148661360, 1378866012, 3752275646, 2454662873, 533189435, 2915076271,
                541619533, 1839232298, 3760752840, 4134565348, 2079885318, 907053153, 3147330947, 446788153,
                2536083419, 3670118332, 1464431198, 1091669874, 3432608400, 2171695863, 217681685, 410155970,
                2516223520, 3625092679, 1436187557, 1136821897, 3460987755, 2208463628, 237668078, 2937291092,
                580615350, 1869839569, 3808133427, 4104354847, 2032894461, 885227930, 3108732024, 500459572,
                2421986774, 3719599537, 1346136147, 1180996991, 3421268125, 2248435962, 193762584, 2864026274,
                658337600, 1792372519, 3881669317, 4043665385, 2089652747, 828740204, 3169677198, 2825296729,
                636380859, 1745250012, 3851328318, 4090914322, 2120129520, 867605399, 3191760501, 520577487,
                2458885165, 3748109386, 1391419816, 1152883844, 3376374118, 2228707585, 157261027, 379080664,
                2601562682, 3606622813, 1534087103, 1294512787, 3231731569, 2370326294, 12628724, 2717496654,
                745621676, 1637435595, 3960583465, 4199106565, 2009183719, 975811968, 3080800354, 2737487029,
                782385495, 1665810736, 4005739730, 4170859006, 1964162076, 955956347, 3044163993, 340477475,
                2579741633, 3559635878, 1503872580, 1341897576, 3262334602, 2409318125, 34847503, 2794237763,
                721703585, 1726763718, 3949244196, 4248588808, 1890889706, 1029484429, 2966704751, 300766677,
                2623907895, 3515721808, 1543853490, 1247651998, 3352647036, 2319275291, 129345785, 322853934,
                2662769100, 3546194347, 1591106633, 1217306981, 3305528455, 2297322720, 90611970, 2757732024,
                701979482, 1681873725, 3921127135, 4293876723, 1919395345, 1066378870, 2986826644,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.crc_braid_table.at(2).elements().at(i), value);
            }
        }
        {
            static ROWS: [u32; 256] = [
                0, 2163218207, 3666946175, 1516322656, 1850955455, 4003676576, 3032645312, 875719135, 3701910910,
                1549187681, 104301825, 2261226014, 3002465217, 839249118, 1751438270, 3902063777, 1648123069,
                3805039522, 3098375362, 945644509, 208603650, 2359237917, 3606979197, 1443771746, 3197825475,
                1047193308, 1678498236, 3841707683, 3502876540, 1345957987, 173575939, 2326304796, 3296246138,
                1149808229, 518623493, 2652472858, 2855006149, 719059162, 1891289018, 4031434917, 417207300,
                2553152283, 3259972731, 1119824740, 1988969147, 4135409060, 2887543492, 753696219, 2789533127,
                649392856, 2094386616, 4230339239, 3356996472, 1223140455, 310811399, 2457242648, 2061650105,
                4195508134, 2691915974, 545486809, 347151878, 2487290137, 3458217593, 1322262886, 1400927413,
                3547358122, 2299616458, 165759957, 1037246986, 3173201173, 3879864949, 1739726186, 2401688011,
                265735892, 1438118324, 3578259115, 3782578036, 1636145259, 1004840715, 3138695188, 834414600,
                2974564119, 3945594999, 1809651560, 1609531063, 3743377832, 2239649480, 93209047, 3977938294,
                1844089449, 931900681, 3078339094, 2202653641, 62506198, 1507392438, 3643337897, 2549665231,
                386456272, 1298785712, 3449418415, 4188773232, 2036042863, 591049487, 2747966480, 1264476337,
                3417208750, 2446280910, 289365969, 621622798, 2784829713, 4288421489, 2137786734, 4123300210,
                1966376557, 794147085, 2946870802, 2610415565, 459788498, 1090973618, 3254188205, 694303756,
                2844928787, 4092793971, 1929577324, 1194420915, 3351346604, 2644525772, 491804115, 2801854826,
                670105205, 2106704149, 4251047434, 3377709013, 1235462346, 331519914, 2469560501, 2074493972,
                4216738571, 2704764011, 566721396, 368382635, 2500134324, 3479452372, 1335111115, 3309090263,
                1171038920, 531471784, 2673707703, 2876236648, 731903095, 1912523543, 4044282888, 429529257,
                2573864886, 3272290518, 1140533193, 2009681430, 4147730697, 2908251753, 766013814, 1668829200,
                3817359119, 3119085679, 957968240, 220923567, 2379944368, 3619303120, 1464482255, 3219062126,
                1060039281, 1699730705, 3854549518, 3515722705, 1367194830, 186418094, 2347537585, 21236909,
                2176064434, 3688178898, 1529164749, 1863801362, 4024913165, 3045487213, 896951666, 3722617299,
                1561507532, 125012396, 2273550003, 3014784876, 859955315, 1763761939, 3922774028, 4102069727,
                1953532608, 772912544, 2934022847, 2597571424, 438557823, 1078125343, 3232953344, 673591457,
                2832607166, 4072085726, 1917259713, 1182098974, 3330633985, 2632207969, 471095678, 2528952674,
                374134397, 1278077213, 3437100546, 4176451549, 2015330498, 578731938, 2727258301, 1243245596,
                3404364547, 2425046115, 276517756, 608778915, 2763599292, 4275573468, 2116552131, 821568677,
                2953327546, 3932753114, 1788419013, 1588294170, 3730531589, 2218416741, 80366970, 3965618651,
                1823383236, 919576996, 3057628859, 2181947236, 50186363, 1486681883, 3631013892, 1388607512,
                3526651655, 2287292519, 145049464, 1016540839, 3160881592, 3859154648, 1727402439, 2388841830,
                244499065, 1425276185, 3557026310, 3761341401, 1623299270, 983608230, 3125853369,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.crc_braid_table.at(3).elements().at(i), value);
            }
        }
        {
            static ROWS: [u32; 256] = [
                0, 2507199637, 4052791147, 1692433406, 944789655, 2904591362, 3384866812, 1555047273, 1889579310,
                3855639995, 2167414341, 339790544, 1223748025, 3716169004, 3110094546, 739283527, 3779158620,
                1949415113, 282185015, 2241927586, 3641785035, 1281486430, 679581088, 3186704693, 2447496050,
                76613607, 1618050073, 4110526604, 2846985189, 1019305840, 1478567054, 3444699163, 435405561,
                2357401196, 3898830226, 2098444551, 564370030, 3033747195, 3493016837, 1162076560, 1767076823,
                4230195010, 2562972860, 229836841, 1359162176, 3295936469, 2694022187, 904089790, 4172456101,
                1841460272, 153227214, 2622675803, 3236100146, 1435643047, 829577049, 2751628236, 2282885515,
                493012254, 2038611680, 3975309941, 2957134108, 624074121, 1104340599, 3567399650, 870811122,
                2794934631, 3262589593, 1460141580, 196599141, 2663844336, 4196889102, 1868015259, 1128740060,
                3593986121, 3000474551, 665276194, 2065132619, 3999774942, 2324153120, 536287157, 3534153646,
                1205220155, 590760133, 3058080848, 3942039353, 2139515820, 459673682, 2383856839, 2718324352,
                930513429, 1402403307, 3336973694, 2589330967, 254204546, 1808179580, 4273370601, 705971979,
                3211039646, 3682920544, 1324629237, 306454428, 2268384009, 3822366967, 1990485090, 1521808933,
                3485737648, 2871286094, 1045728731, 1659154098, 4153702951, 2473853401, 100980044, 3411354967,
                1579545026, 986024508, 2947899049, 4077223360, 1718987093, 43373227, 2548368958, 3153433721,
                780484844, 1248148242, 3742756743, 2208681198, 383064187, 1916101509, 3880105744, 1741622244,
                4072660849, 2522850447, 53440538, 1604277107, 3404695526, 2920283160, 998189197, 393198282,
                2183097951, 3875476897, 1938800948, 792715869, 3125753544, 3736030518, 1272945059, 2257480120,
                335461677, 1998505683, 3798864454, 3202232623, 732882362, 1330552388, 3661515473, 4130265238,
                1667107843, 129923069, 2463015784, 3464396801, 1527665812, 1072574314, 2862545919, 2117912861,
                3947634056, 2410440310, 450671331, 1181520266, 3541845279, 3086761697, 579660404, 245135411,
                2615979174, 4279031640, 1786512333, 919347364, 2747069489, 3344732111, 1378638682, 2675813185,
                168656852, 1861026858, 4221423807, 2804806614, 844965699, 1455250621, 3285026856, 4024244847,
                2058211066, 508409092, 2336055697, 3616359160, 1123915373, 639495571, 3010279686, 1411943958,
                3243793027, 2780307837, 818476520, 1819858561, 4178051604, 2649258474, 144223615, 612908856,
                2985880493, 3575156819, 1080575174, 483944367, 2309534522, 3980970180, 2016943185, 3043617866,
                538523871, 1157186337, 3515455412, 2369369309, 407461960, 2091457462, 3923365667, 3318308196,
                1354336753, 878309903, 2703828634, 4254664179, 1760153958, 201960088, 2574876173, 1306217711,
                3635124346, 3159090052, 691746577, 1972049016, 3774595309, 2216409875, 292253574, 1031536065,
                2819303764, 3437974186, 1503364671, 86746454, 2421912003, 4105898557, 1640750760, 2895785651,
                971700774, 1560969688, 3363460429, 2496296484, 29008561, 1700452687, 4029287898, 3694829469,
                1229605640, 766128374, 3101353059, 3832203018, 1897534367, 368732257, 2156575988,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.crc_braid_table.at(4).elements().at(i), value);
            }
        }
        {
            static ROWS: [u32; 256] = [
                0, 3483244488, 1145907665, 2345877017, 2291815330, 1191461994, 3436673651, 55143867, 3393560837,
                98285261, 2382923988, 1100390172, 1121972903, 2369906031, 110287734, 3373059262, 1341801547,
                2154058627, 196570522, 3291052626, 3344963561, 150863905, 2200780344, 1286810096, 2243945806,
                1243738758, 3253914783, 242015063, 220575468, 3267076388, 1231593277, 2264303861, 2683603094,
                1349164894, 3686375751, 338146959, 393141044, 3639659772, 1394864869, 2629690669, 1437673875,
                2586787419, 301727810, 3730970506, 3710614065, 313880057, 2573620192, 1459110952, 3490630877,
                529586965, 2487477516, 1541272260, 1486135167, 2534049975, 484030126, 3544686950, 441150936,
                3587537424, 1577468937, 2442679233, 2463186554, 1565469106, 3600553899, 419561571, 3835172717,
                721813669, 2698329788, 1867196788, 1812088015, 2744931079, 676293918, 3889265366, 786282088,
                3779305888, 1787862969, 2769193073, 2789729738, 1775890946, 3792358427, 764730323, 2875347750,
                1694254318, 4012866295, 548498751, 603455620, 3966113612, 1739925845, 2821406365, 1630007843,
                2931418603, 627760114, 3941911610, 3921518977, 639874633, 2918221904, 1651416984, 2070716411,
                3035793459, 1059173930, 4039090658, 4093037657, 1013504913, 3082544520, 2015752768, 2972270334,
                2125932854, 4116977455, 989462759, 968060252, 4130175636, 2113815693, 2992657221, 882301872,
                4211657848, 1893462625, 3209029033, 3154937874, 1938989018, 4165050819, 937408011, 4275272373,
                827157885, 3130938212, 1962951852, 1984506135, 3117891295, 839123142, 4254734094, 306260123,
                3722395475, 1443627338, 2576488066, 2598075193, 1430613233, 3734393576, 285754656, 3624176030,
                396009046, 2622070863, 1406646151, 1352587836, 2667630068, 349434861, 3679314981, 1572564176,
                2451929880, 435569921, 3597161161, 3575725938, 448735418, 2439780003, 1592918379, 2550058453,
                1482742301, 3551781892, 472773580, 526687863, 3506080191, 1529460646, 2495062126, 2377490445,
                1110161349, 3388508636, 107388436, 87028655, 3400655975, 1096997502, 2398932406, 1206911240,
                2288916160, 62728409, 3424861969, 3479851690, 16008546, 2334620539, 1153002675, 3260015686,
                231863182, 2248330647, 1235016287, 1255520228, 2236325932, 244882997, 3238431229, 134890819,
                3348386443, 1279749266, 2212068186, 2156926689, 1326317865, 3302833968, 188950776, 4141432822,
                960964670, 2996049447, 2097807855, 2118347860, 2984082332, 974013829, 4119876173, 1016897267,
                4077029691, 2027009826, 3075449066, 3020344657, 2073615001, 4031505536, 1070986056, 3106110397,
                1992125557, 4251865708, 854607268, 834218015, 4263985111, 1978925518, 3127514630, 1936120504,
                3170422128, 925627241, 4172670113, 4227631386, 878878418, 3216089291, 1882175235, 1764603744,
                2796789928, 761306801, 3808332153, 3786925250, 774501130, 2784677139, 1784994523, 2741507685,
                1828061613, 3877978036, 683354236, 737297863, 3832304143, 1874816022, 2686548958, 651686699,
                3913934051, 1654315770, 2902773042, 2924322953, 1641264961, 3925903704, 631152272, 3969012270,
                588006886, 2833218559, 1732340791, 1678246284, 2878740036, 541403229, 4024123285,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.crc_braid_table.at(5).elements().at(i), value);
            }
        }
        {
            static ROWS: [u32; 256] = [
                0, 612520246, 1225040492, 1837560666, 2450080984, 3062568430, 3675121332, 4287608706, 4284714993,
                3689012935, 3060215197, 2464513195, 1835715369, 1239980575, 611215685, 15480947, 632691107, 20203669,
                1823652815, 1211165433, 3082771835, 2470251597, 4273733399, 3661213217, 3671430738, 4267165540,
                2479961150, 3075695880, 1222431370, 1818133436, 30961894, 626663888, 1265382214, 1877893744,
                40407338, 652918812, 3647305630, 4259784360, 2422330866, 3034809540, 3020930231, 2425220481,
                4245364443, 3649654765, 637991023, 42248537, 1862425091, 1266682677, 1859791589, 1247312851,
                668895369, 56416703, 4241714749, 3629203211, 3050818641, 2438307175, 2444862740, 3040605218,
                3636266872, 4232009294, 61923788, 657633530, 1253327776, 1849037462, 2530764428, 2992256954,
                3755787488, 4217279958, 80814676, 542339938, 1305837624, 1767362830, 1773922685, 1295628363,
                549407505, 71113255, 4222791077, 3744529555, 2998276041, 2520014591, 3010363183, 2548837913,
                4201307459, 3739782261, 560413687, 98921153, 1751357851, 1289865389, 1275982046, 1754243560,
                84497074, 562758532, 3724850182, 4203144496, 2533365354, 3011659612, 3719583178, 4181067004,
                2494625702, 2956109456, 1337790738, 1799307300, 112833406, 574349896, 584571451, 106269453,
                1809021015, 1330719073, 2967379683, 2489110485, 4191829135, 3713559993, 4160900201, 3699383647,
                2970021381, 2508504883, 1779108017, 1317624199, 588229341, 126745579, 123847576, 602116782,
                1315267060, 1793536194, 2506655552, 2984957558, 3698074924, 4176376858, 4139895641, 3527645807,
                3217385781, 2605135875, 1690865537, 1078648503, 768355821, 156138715, 161629352, 757077406,
                1084679876, 1680127986, 2611675248, 3207156038, 3534725660, 4130206506, 3547845370, 4160062412,
                2591256726, 3203473824, 1098815010, 1711064852, 142226510, 754476408, 739532043, 144051261,
                1695612775, 1100131921, 3189578195, 2594130149, 4145658815, 3550210697, 3182295071, 2570037545,
                4104739443, 3492481861, 799325383, 187100657, 1721769643, 1109544861, 1120827374, 1716266712,
                197842306, 793281716, 3502715702, 4098187776, 2579730778, 3175202924, 2551964092, 3164188810,
                3508487120, 4120711910, 168994148, 781251666, 1125517064, 1737774654, 1735945805, 1140473723,
                779930657, 184458519, 4117834389, 3522395043, 3161819385, 2566379983, 1612295637, 1151073507,
                689770425, 228548239, 4061194509, 3599939643, 3138669409, 2677414487, 2675581476, 3153621778,
                3598614600, 4076654974, 225666812, 703674314, 1148699792, 1626707366, 1169142902, 1630397760,
                212538906, 673793836, 3618042030, 4079264152, 2661438146, 3122660340, 3133946759, 2655939249,
                4090010091, 3612002525, 684031839, 205991529, 1640095027, 1162054661, 729128595, 267898789,
                1651588351, 1190358473, 3111967307, 2650704765, 4034426919, 3573164305, 3558216034, 4036247636,
                2635248398, 3113280056, 1176458682, 1654457484, 253491158, 731490016, 247695152, 708957702,
                1204233564, 1665496170, 2630534120, 3091763934, 3587072388, 4048302258, 4053797057, 3575798263,
                3097799341, 2619800475, 1672039449, 1194007855, 716041845, 238010179,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.crc_braid_table.at(6).elements().at(i), value);
            }
        }
        {
            static ROWS: [u32; 256] = [
                0, 921866483, 1843732966, 1528279317, 3687465932, 3979924287, 3056558634, 2162029273, 1826980313,
                1511461162, 16818239, 938619084, 3073360405, 2178765542, 3670729715, 3963122432, 3653960626,
                4013527873, 3022922324, 2195501735, 33636478, 888393869, 1877238168, 1494675819, 3039724139,
                2212237976, 3637224333, 3996726142, 1860485543, 1477857620, 50454593, 905146546, 1759969573,
                1578471894, 84025539, 871411760, 3006087913, 2246038042, 3737674511, 3896177660, 67272956, 854593551,
                1776787738, 1595224553, 3754476336, 3912913859, 2989351638, 2229236261, 2972451479, 2279510628,
                3704169329, 3929781122, 1793474907, 1544868264, 117661885, 837939278, 3720971086, 3946517437,
                2955715240, 2262708827, 100909186, 821121137, 1810293092, 1561620887, 3519939146, 3879506617,
                3156943788, 2329523039, 168051078, 1022808437, 1742823520, 1360261267, 3173745555, 2346259296,
                3503202933, 3862704774, 1726070879, 1343443116, 184869305, 1039561034, 134545912, 1056411915,
                1709187102, 1393733869, 3553575476, 3846034119, 3190449106, 2295919393, 1692434465, 1376915666,
                151364039, 1073164596, 3207250925, 2312655646, 3536839179, 3829232376, 3106472815, 2413532060,
                3570147977, 3795759738, 1659060387, 1410453584, 252076357, 972353974, 3586949814, 3812495941,
                3089736528, 2396730275, 235323770, 955535753, 1675878556, 1427206255, 1625424093, 1443926062,
                218571067, 1005957576, 3139978001, 2379928546, 3603784439, 3762287108, 201818372, 989139447,
                1642242274, 1460678673, 3620586184, 3779023419, 3123241774, 2363126749, 2028798677, 1310691878,
                352854835, 603632576, 2737258777, 2513818090, 3468845311, 4163956748, 336102156, 586814463,
                2045616874, 1327444505, 3485647040, 4180693043, 2720522534, 2497016277, 2703622503, 2547290516,
                3435339905, 4197560434, 2062303915, 1277088344, 386491213, 570160062, 3452141758, 4214296653,
                2686886232, 2530488747, 369738610, 553341825, 2079122068, 1293840999, 269091824, 653824771,
                2112823830, 1260237541, 3418374204, 4247965903, 2787467738, 2430071081, 2096071209, 1243419354,
                285909967, 670577468, 2804269541, 2446807318, 3401637891, 4231164144, 3384868930, 4281569457,
                2753831332, 2463543639, 302728078, 620352381, 2146329192, 1226633883, 2770633115, 2480279912,
                3368132733, 4264767630, 2129576535, 1209815716, 319546289, 637104962, 2837643423, 2681311340,
                3301319033, 4063539594, 1927889747, 1142674336, 520905397, 704574022, 3318120774, 4080275893,
                2820907168, 2664509523, 504152714, 687755897, 1944707948, 1159426975, 1894253357, 1176146910,
                487400139, 738177592, 2871148769, 2647707666, 3334955271, 4030067188, 470647540, 721359367,
                1911071506, 1192899553, 3351757112, 4046803403, 2854412510, 2630905901, 3250848186, 4147548489,
                2887852124, 2597564591, 437142134, 754766469, 2011915152, 1092219747, 2904653923, 2614300816,
                3234111877, 4130746742, 1995162543, 1075401564, 453960265, 771519162, 403636744, 788370171,
                1978278894, 1125692189, 3284484548, 4114075959, 2921357346, 2563961041, 1961526225, 1108874018,
                420454967, 805122756, 2938159133, 2580697326, 3267748347, 4097274120,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.crc_braid_table.at(7).elements().at(i), value);
            }
        }
        {
            static ROWS: [u64; 256] = [
                0, 17550794061604978688, 16582787559269072896, 1563056225283735552, 14718831049123561472,
                4599082235033812992, 3054055956041170944, 15704858392419893248, 15673060430245265408,
                3031229699511549952, 4584664424958132224, 14713526300656533504, 1567868083303874560,
                16596571122934218752, 17574113208581488640, 32432208585162752, 12827320296549646336,
                4725184132701749248, 6062459399023099904, 12083963201092321280, 9097272355389964288,
                10218934959167504384, 10980308531898482688, 7778022602953457664, 7746805663954632704,
                10958063298544664576, 10206225309125050368, 9093675766956163072, 12088194035936657408,
                6075661939512442880, 4746795119645032448, 12858044345101582336, 2666666888242659328,
                15461162489210732544, 14060240257148780544, 3508568211555614720, 16808047006122508288,
                1932852952419008512, 1108950789071568896, 18226976885005352960, 18194544710779928576,
                1085631607735320576, 1919069354394124288, 16803235182462107648, 3513872994382381056,
                14074658032864722944, 15483988711380615168, 2698464884777025536, 10881308788401373184,
                7247099421794500608, 8152581697200717824, 9417937121970225152, 6575790273878556672,
                12164526453873967104, 13645910199532257280, 5688311522124627968, 5657587507932430336,
                13624299178229235712, 12151323879024885760, 6571559473393958912, 9421533744763764736,
                8165291312883433472, 7269344620788580352, 10912525761759936512, 5333052305803575296,
                13371817206451535872, 12403805885162323968, 6896094641163075584, 9674017915564720128,
                8489837510128566272, 6944798457903185920, 10660041556599242752, 10629387636273315840,
                6923116243222265856, 8476564841413214208, 9669858308458020864, 6899762457334513664,
                12416445406978768896, 13393991212067717120, 5364339373028409344, 17870570328300716032,
                833719251700285440, 2170981744788897792, 17127209530581581824, 3765800743580205056,
                14398639012413702144, 15160007766191374336, 2446537101219463168, 2414176120371937280,
                15136618490988855296, 14384784221010919424, 3761059013786075136, 17132584407274618880,
                2185328327126941696, 856475380003897344, 17902439518212980736, 7999283237685821440,
                11282602898720030720, 9881685743309422592, 8841198158865235968, 11763652236738035712,
                5823173370664976384, 4999283722852237312, 13182586109940465664, 13151299077075369984,
                4977109682876317696, 5810533814488793088, 11759984454926336000, 8845357800331673600,
                9894958377665036288, 11304285079041212416, 8029937192371486720, 15924977184326811648,
                3355199683944251392, 4260694474885169152, 14461609512215248896, 1243882705708384256,
                16344647771782905856, 17826036594092539904, 356417551820914688, 324548396268388352,
                17803280431429189632, 16330301155085123584, 1238507863375085568, 14466351276369117184,
                4274549231928213504, 3378588924787032064, 15957338199534075904, 15349091579683930112,
                2779318339908927488, 3684797806406533120, 13885717104344170496, 1819779305467543552,
                16920540110934507520, 18401922267454898176, 932298964575715328, 901573232396599296,
                18380309528164958208, 16907337055049089024, 1815548023946608640, 13889315445124628480,
                3697509140076167168, 2801564019939344384, 15380309034078830592, 7422256133814878208,
                10705571534241529856, 9304652111088189440, 8264160266036445184, 12340685937678745600,
                6400211332213243904, 5576310758003703808, 13759617405699489792, 13727186949460983808,
                5552993294654373888, 6386428215224696832, 12335874595054682112, 8269463330876293120,
                9319068168817213440, 10728397275375075328, 7454053649312907264, 17294678057868591104,
                257822445782695936, 1595100538192527360, 16551323788499746816, 4341682018896052224,
                14974524823215013888, 15735899967904022528, 3022433838417575936, 2991216418382413824,
                15713654253513867264, 14961813455185641472, 4338083712475332608, 16555555104380420096,
                1608303559718207488, 279435150712897536, 17325403824407445504, 4756014275535831040,
                12794783711669256192, 11826774383244869632, 6319067674731085824, 10251049348762697728,
                9066864407841079296, 7521836556890406912, 11237075120100999168, 11205277638962708480,
                7499010781397123072, 9052448315752316928, 10245746318282588160, 6323879051714887680,
                11840557465873678336, 12818101140658847744, 4788444766134075392, 11457196660786987008,
                7822983033572556800, 8728476097936621568, 9993827262098571264, 5999895804423176192,
                11588636245026144256, 13070022395866120192, 5112427979066048512, 5080560404061487104,
                13047267813750734848, 11574290246803652608, 5994521580565168128, 9998567445704474624,
                8742329274431700992, 7846371655940046848, 11489557057518960640, 3243691724370870272,
                16038191585946501120, 14637276157112745984, 4085608372127137792, 16231011174878019584,
                1355812860566962176, 531925884223881216, 17649947719550107648, 17618659106137047040,
                509750263699996672, 1343172685915488256, 16227342774591029248, 4089769594141540352,
                14650550372016324608, 16059874384742973440, 3274346297531826176, 13403210299239038976,
                5301078670876606464, 6638342873362202624, 12659851210916888576, 8521388949770338304,
                9643047018062413824, 10404418460489613312, 7202127996059123712, 7169767633686888448,
                10381029803762384896, 9629193807207596032, 8516648800524173312, 12665225469134635008,
                6652688837224955904, 5323833218632253440, 13435077908603338752, 577040298010476544,
                18127829824129990656, 17159816793443794944, 2140080923972993024, 14141801746229362688,
                4022057467625078784, 2477015726750171136, 15127822698614358016, 15097168159813140480,
                2455332893593960448, 4008783218361761792, 14137640558574698496, 2143749358619721728,
                17172456933735530496, 18150005410294136832, 608328945783275520,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.crc_braid_big_table.at(0).elements().at(i), value);
            }
        }
        {
            static ROWS: [u64; 256] = [
                0, 3914052642292105216, 7827823813902467072, 6553729685463760896, 15583591133278633984,
                17155771969338081280, 13035121405719478272, 9419155471048114176, 17406241031678066688,
                14402196989091512320, 11325822669288374272, 12357003892825784320, 3011617792211288064,
                2277387961819463680, 5001649962069524480, 8302645397801664512, 11752624972630065152,
                10756904888874041344, 14968753963422187520, 18008259145790128128, 8889472032199147520,
                5551880142210465792, 1729307481529647104, 2426940857664929792, 5951179089896275968,
                7261869672591523840, 4482437958430883840, 604981770395320320, 10003299924139048960,
                13583804719029026816, 16605009324921585664, 14997367349080752128, 5058505875845545984,
                8098297240474353664, 3067347179015241728, 2071913277520084992, 11418707362903490560,
                12116626921299640320, 17497999198321115136, 14160693490593300480, 13239474270330945536,
                9362294849987936256, 15789070524862169088, 17100037875249971200, 8068205492712767488,
                6460840284564488192, 241508205782368256, 3822289768364900352, 16513251149688602624,
                15238870838989029376, 9910415239113867264, 13824181699145105408, 4426708563036995584,
                810456446104764416, 5894323184710189056, 7466217838508769280, 1487799284337213440,
                2518703740182069248, 8649090344798912512, 5644769534519803904, 14763274580428587008,
                18063993248468172800, 11548272099428663296, 10813765501344284672, 10117011751691091968,
                13418293335324360704, 16196313010266963968, 15462369327776268288, 6062637863504183296,
                7094105234942722048, 4071488589832126464, 1067730695146700800, 9072988983960535040,
                5456173951434620928, 1246299866057932800, 2817631604262830080, 11938394978335588352,
                10663451752042332160, 14487999401894608896, 18401202946332164096, 3422575956903067648,
                1814647833161105408, 4890182392368594944, 8470401039357444096, 17814946142425710592,
                13937203806489018368, 11212102045643309056, 12522506480437428224, 16064354490899234816,
                16762836964889067520, 12849342603920932864, 9512599811786801152, 483016411564736512,
                3523370691787227136, 7644298066048057344, 6649427080146583552, 14579758229962620928,
                18159700040539439104, 12031279079245217792, 10423074119091224576, 1302029914286850048,
                2612157512668938240, 9129844305031069696, 5251825132682346496, 4312996134189531136,
                975967228514009088, 6303020135019970560, 7001216495468412928, 16401791740425535488,
                15406634640982671360, 10321365209008046080, 13361433375689146368, 7587442736387588096,
                6853775890308923392, 427286371925753856, 3728844791971053568, 12756458494421368832,
                9752977436147974144, 15972595671421157376, 17004339879271727104, 11007748596916289536,
                12579366448662577152, 17609467403677204480, 13992938484692680704, 4649800129442742272,
                8563289787421687808, 3181068403955728384, 1906411291203862528, 6470478551953965056,
                8041814653845635072, 3848824780694224896, 232014111855083520, 9335900884384612352,
                13249108792508940288, 17090540654586494976, 15815601791980011520, 12124994256326623232,
                11391046210149154816, 14188210469885444096, 17489487689831940096, 8070639214456209408,
                5066876956084011008, 2063404895767101440, 3094867903518867456, 18073640002713026560,
                14736892846892122112, 10840291408342941696, 11538769518646001664, 2492318261434122240,
                1497442911845875712, 5635263208525660160, 8675613125061378048, 818832886462414848,
                4399055897138036736, 7493726330945536000, 5885802570890346496, 15211221918301552640,
                16521630716782444544, 13815664830536744960, 9937926858286825472, 2303782236660432896,
                3001982960795648000, 8312142927702786048, 4975118385714036736, 14392559030939680768,
                17432631561307553792, 12330469189734105088, 11335316453978013696, 17183429686118580224,
                15575220362277814272, 9427663543563452416, 13007600990453497856, 3905684998027476992,
                27661461991981056, 6526212396933971968, 7836335631629287424, 13610189888539328512,
                9993656605868032000, 15006873365837250560, 16578486853896765440, 7252222609109024768,
                5977561132670386176, 578455554159017984, 4491940848451190784, 5579529372135587840,
                8881092155867660288, 2435458035510935552, 1701795553119043584, 10748528757754036224,
                11780277329291378688, 17980750962591006720, 14977274268004384768, 15396990601157148672,
                16428176257100808192, 13334909083598192640, 10330869473417887744, 1002351023634776064,
                4303350891773165568, 7010720038323748864, 6276494640338173952, 2603778357891956736,
                1329679797047001088, 5224315025337876480, 9138363235223732224, 18187350644854095872,
                14571380277776482304, 10431593770838392832, 12003770174491590656, 8553654303171018752,
                4676193682729205760, 1879877962501718016, 3190564112790716416, 12605758799358197760,
                10998112391111114752, 14002432990936825856, 17582933353420554240, 9744607317982183424,
                12784116932756373504, 16976821216352403456, 15981105565002629120, 6881435531234770944,
                7579073339776303104, 3737355888143368192, 399768430560935936, 10637068197439733760,
                11948039980233785344, 18391699643994996736, 14514524656058236928, 5465818231778312192,
                9046604226767093760, 2844156136871952384, 1236795361129922560, 7066454390109896704,
                6071016056208490496, 1059210802881363968, 4098997735103922176, 13426672249583173632,
                10089362109449109504, 15489879194602569728, 16187794320592470016, 3496978100573437952,
                492652857888079872, 6639932333384269824, 7670832356822876160, 16772472208621568000,
                16037961178130939904, 9539132899970777088, 12839847135604113408, 13909544406081339392,
                17823315298518827008, 12513995624783282176, 11239619746489958400, 1823018191845064704,
                3394917278049894400, 8497919942794936320, 4881672258268954624,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.crc_braid_big_table.at(1).elements().at(i), value);
            }
        }
        {
            static ROWS: [u64; 256] = [
                0, 14418167343945351168, 15071662582425190400, 1819123893458173952, 11696862566117539840,
                7657249969425874944, 8321200532693712896, 13505531134787715072, 405682175325765632,
                14823276038057885696, 15314499938851749888, 2062532360276017152, 12101980623258779648,
                8062922781722935296, 8564599670842589184, 13748377819883241472, 5423735068470280192,
                9463017742954135552, 11127751512174886912, 5943108580059119616, 16795999743116312576,
                2378179913564815360, 4052726755343990784, 17305560182146727936, 5685160682576674816,
                9723871147157618688, 11514845258022125568, 6330772508584706048, 17056861376477134848,
                2639597298513870848, 4440382420352499712, 17692662191511044096, 10847188666258817024,
                6818285252692148224, 5161610998192275456, 10355507360037863424, 3808758954935189504,
                18216199403310415872, 16569344818438733824, 3307257979086045184, 10604201776250880000,
                6574744844478971904, 4756078356447887360, 9950530607320662016, 3565210283204935680,
                17973220776819556352, 16164376294878871552, 2901717108184317952, 15982165464147034112,
                1575010957514506240, 929223201056096256, 14191648758709616640, 9196232069791875072,
                13224831949429800960, 12589488522643111936, 7395271034682736640, 15595203659695128576,
                1187496562570297344, 667665645554368512, 13930645820924755968, 8808708346178699264,
                12837879473646862336, 12328494947886956544, 7133704116152303616, 7860919779618455552,
                11889509798011469824, 13564514010857996288, 8370304322558230528, 14935064927147130880,
                527937805226082304, 2192495626816585728, 15454895861342928896, 7545461415344078848,
                11574607150965587968, 13375568203254595584, 8180804824950898688, 14620170543618326528,
                212471177434628096, 2002987900051914752, 15265958282896867328, 2761659483087175680,
                17169125185870102528, 17832618378070589440, 4570503947847991296, 9511875242214031360,
                5482964235145183232, 6136635421255270400, 11330541713065246720, 2590176033256767488,
                16998196525555253248, 17499697484224528384, 4237030635308318720, 9340955910568148992,
                5311471456645808128, 5803152745686892544, 10997630182247890944, 18131329900353683456,
                3713484747675009024, 3077683949820968960, 16330544761335185408, 6470818288162045952,
                10510108762306510848, 9864496953478348800, 4679844160117669888, 18320126174375706624,
                3902852303887007744, 3393291847676723200, 16645579349776400384, 6660176481345339392,
                10698914399357239296, 10179540870588530688, 4995442729304457216, 12743944720657416192,
                8704342053930139648, 7057944840125808640, 12242267848717631488, 1335331291108737024,
                15753471044184178688, 14096620842054057984, 844107407494742016, 13076997555898810368,
                9037964900051189760, 7229296348560883712, 12413046975451103232, 1668945908072448000,
                16086532108582912000, 14267408232304607232, 1015450652412739584, 11180257620512473088,
                5998759368961556480, 5332556997290098688, 9373840860245917696, 4142145736768749568,
                17396355691999920128, 16740608645116461056, 2325273651714195456, 11423667255561420800,
                6241595557157011456, 5737666859633737728, 9779521867340578816, 4384991253633171456,
                17639755998379900928, 17146280289182416896, 2730392877086539776, 15018584865480114176,
                1764044988041134080, 91749954665578496, 14506772618046078976, 8232335842568306688,
                13414181608513077248, 11751699647695945728, 7710710522575847424, 15406249824797851648,
                2151137703096221696, 352604389661212672, 14768197201360322560, 8619436821140471808,
                13801838304313737216, 12013116001852850176, 7971573186728820736, 981984335961784320,
                14246903508677689344, 15891506302325620736, 1485737103034679296, 12678529074499420160,
                7486303961738117120, 9140726425014239232, 13172462171944124416, 577006415013478400,
                13841372035164405760, 15647964725881339904, 1242751381257846784, 12272989371828797440,
                7081334269947150336, 8897748966754484224, 12928912331982766080, 5108295571987234816,
                10300806626491236352, 10938401844501676032, 6907004815872622592, 16480875875189915648,
                3215653168545267712, 3863692716227428352, 18269140789403582464, 4847291603410223104,
                10039250101781659648, 10550886418765316096, 6520044042212868096, 16219309987451633664,
                2954658562996961280, 3476741271236640768, 17881616034998255616, 17744140707448225792,
                4478908139558666240, 2816602109191913472, 17222057982028677120, 6083311405115637760,
                11275849844331118592, 9603097422708342784, 5571675070952112128, 17554640179048742912,
                4289963362747416576, 2501698431353880576, 16906600648546451456, 5894374857461727232,
                11086341086774296576, 9287631825709039616, 5256779656631156736, 13653545972779712512,
                8461346114426109952, 7805423137092272128, 11837131293152247808, 2245248034348728320,
                15510159613562454016, 14844414630138216448, 438655360811663360, 13320071492008935424,
                8128426388811153408, 7634493308546318336, 11665649011552944128, 1912337671762477056,
                15176675769762971648, 14672923019869945856, 267734860934676480, 6969088877373947904,
                12150909320191541248, 12798772937423323136, 8757811197014704128, 14043551715043573760,
                789019637265203200, 1427072243522863104, 15842085045658451968, 7284124496607313920,
                12466516187255144448, 12988141524427472896, 8946606440244576256, 14359149253438210048,
                1104064585167536128, 1615876849781440512, 16031444269633896448, 3167111521180319744,
                16421331406375878656, 18075929800102379520, 3660587213197934592, 9917011789189480448,
                4735485946768654336, 6379631352169365504, 10420940469532884992, 3337891816144896000,
                16592681746579849216, 18409553814454534144, 3993638880208224256, 10088353865876373504,
                4906274505250308096, 6712691248336994304, 10754556254727700480,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.crc_braid_big_table.at(2).elements().at(i), value);
            }
        }
        {
            static ROWS: [u64; 256] = [
                0, 10796377991966359552, 7759580047744172032, 18337497027870457856, 10905554699126046720,
                183557612216778752, 18228249986326331392, 7576092907350786048, 3364646799519252480,
                13503428739706388480, 4980471568527261696, 15044907959828086784, 13396502758618562560,
                3187845797924306944, 15151904344019828736, 5157202304457244672, 6656955633830461440,
                14534859221670821888, 4021099908961402880, 11680544701164814336, 14644036762054164480,
                6840511863067770880, 11571296826397032448, 3837614151547486208, 8274204953296240640,
                16647433993964224512, 1836467405191118848, 10135353113175916544, 16540509395855867904,
                8097403118477639680, 10242348114388189184, 2013198974344757248, 17997214349625655296,
                7788557242902511616, 10551199350082502656, 556497456548806656, 7969861852714762240,
                18108643921750917120, 375263112401518592, 10439699374853324800, 15524844050912903168,
                4802847092852654080, 13608967231609241600, 2956810023784677376, 4623793088853180416,
                15420170934790651904, 3135793555960758272, 13713710682115932160, 11934735790753447936,
                3491629384526200832, 14848123918513864704, 6618974907319451648, 3672934810382237696,
                12046163997079109632, 6437739747128377344, 14736625309084286976, 10020811021200916480,
                2217286268243410944, 16194524766273536000, 8460841945395101696, 2038233630043537408,
                9916137089034878976, 8639824111771582464, 16299269032824012800, 17475628135310426112,
                7444898398240505856, 11036765511932182528, 936193842783191040, 7340224225556299776,
                17296575325311860736, 1040938418571313152, 11215748056265785344, 15867385740221480960,
                5323316151814455296, 13230405489835114496, 2472378506395254784, 5434744667377762304,
                16048691544034639872, 2360879656447508480, 13049170157845348352, 12603225503092965376,
                4265988872481013760, 14215671747746725888, 5808595366899089408, 4161316065596407808,
                12424171877050613760, 5913338576887611392, 14394655108124114944, 9247586177706360832,
                1549931200364150784, 17003787151340470272, 9092176960808812544, 1661360531971244032,
                9428890615719919616, 8980677294817280000, 16822553185150304256, 812640428384845824,
                11426587451070611456, 6982977298370658304, 17671267653739610112, 11249785238294888448,
                705715521038843904, 17847999394691940352, 7089972540101099520, 2735572122314211328,
                12691923093220753408, 5645583924743634944, 15820393691287126016, 12875479494256754688,
                2844749903215722496, 15636907555916087296, 5536335740738207744, 6279519585804746752,
                14047049798402441216, 4362516041960521728, 12204391803444527104, 13870248968606187520,
                6172593845235089408, 12381122161417388032, 4469512116914618368, 8760897358650146816,
                17023753024075464704, 1313755084810616832, 9795071762076008448, 17207310258335121408,
                8870073756572188672, 9611584793481314304, 1204508283784658944, 16432455706679967744,
                8205488092195323904, 10350502941453975552, 1905074332309127168, 8310160967799406592,
                16611509401441796096, 1800331191040081920, 10171519649796063232, 14608110485904556032,
                6876468324247535616, 11607464977924882432, 3801477284561420288, 6765039061359919104,
                14426806116610473984, 3912977019272429568, 11788699012834525184, 13288308881710120960,
                3296069859862904832, 15259917883841445888, 5049220049177411584, 3400744101266587648,
                13467361760428163072, 4944475542108766208, 15080935408227319808, 10869489334755524608,
                219654261129084928, 18264275751098384384, 7540097327608889344, 108225814285254656,
                10688183599661842432, 7651596246276112384, 18445511151807627264, 2146313209282297856,
                9808080135683833856, 8531696274280284160, 16407418396691398656, 9984880896760610816,
                2253238881132478464, 16230687969999060992, 8424700130606710784, 3708885877083078656,
                12010234456754356224, 6401599684686643200, 14772787997413736448, 11826677153775222784,
                3599709410441560064, 14956274897288953856, 6510846416993124352, 4732013955336110080,
                15311971594683809792, 3027805906202001408, 13821720957762404352, 15488773738740056064,
                4838938793962635264, 13644989148090597376, 2920810595752083456, 8005955306171400192,
                18072573094181994496, 339262138180698112, 10475721875450232832, 17889016624426516480,
                7896777456550412288, 10659207942101794816, 448510253466648576, 1625280856769691648,
                9464975152824451072, 9016690947781558272, 16786543294577377280, 9355797681160585216,
                1441724696251858944, 16895791238064635904, 9200176773914951680, 4053107877856935936,
                12532383827181436928, 6021340004901453824, 14286658542013251584, 12639308494009270272,
                4229909781395013632, 14179663609520455680, 5844608504467292160, 5398806279420379136,
                16084633694383374336, 2397033497144328192, 13013021179051507712, 15975457055943163904,
                5215248735923077120, 13122268289315110912, 2580520706257190912, 7232158424572624896,
                17404645988198514688, 1149078934806069248, 11107611302422380544, 17511572038005817344,
                7408959494887047168, 11000614986950115328, 972348267595563008, 17243398197053751296,
                8833999613288513536, 9575580503545741312, 1240525269643558912, 8652694118712999936,
                17131969922008612864, 1421760361115156480, 9687079044255842304, 13978464320351109120,
                6064391189413494784, 12273131195943878656, 4577516877823082496, 6243443758893891584,
                14083138183797669888, 4398534642727124992, 12168386860673925120, 12911427245242843136,
                2808814848152961024, 15600761978736345088, 5572495113352904704, 2627510169621233664,
                12799997604398104576, 5753729388780716032, 15712261885246046208, 11357861501818896384,
                597653052949790720, 17739866042462633984, 7198118588253732864, 776706988229787648,
                11462534549221670912, 7019134987358175232, 17635122523236466688,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.crc_braid_big_table.at(3).elements().at(i), value);
            }
        }
        {
            static ROWS: [u64; 256] = [
                0, 2240523772186591232, 9162733807374172160, 6935368990348804096, 13787299041152860160,
                11547691162152206336, 13870737980697608192, 16098453541932236800, 9128135483572879360,
                7042035920484171776, 109554264849776640, 2203042546077138944, 13978036013327450112,
                16063219683230220288, 13750444485131632640, 11656605459695009792, 13644847362630221824,
                11694666128432300032, 14012015346442043392, 15952696800175980544, 147052035173253120,
                2098008425068756992, 9017049599025610752, 7076578152012578816, 14119236447617679360,
                15917526747508113408, 13607920273201299456, 11803648630055763968, 8982369877004124160,
                7183304421416108032, 256520503756324864, 2060582140180955136, 8843232126527602688,
                7326943469417529344, 401358156870975488, 1911243258260881408, 14262666554050084864,
                15778602267927642112, 13458931001619120128, 11948132206066532352, 294104070346506240,
                1946450694324092928, 8880060259910025216, 7218073117980098560, 13493502971501084672,
                11841509290756014080, 14153156304025157632, 15816057140117766144, 14403994462969659392,
                15632755331858169856, 13316534401757085696, 12095021513518874624, 8697321453143457792,
                7468348378510786560, 548179191523180544, 1768919123087065088, 13351170108953722880,
                11988321598034673664, 14294552348305915904, 15670137601921122304, 440984512986349568,
                1804045229649559552, 8734204596467007488, 7359392299526127616, 13075216712134033408,
                12277781060682514432, 14581548973627015168, 15369625582102904832, 730378348533907456,
                1528166943217942528, 8433626812109553664, 7646463897796345856, 14688814055267762176,
                15334429141155971072, 13038403971914399744, 12386666805282734080, 8399061439297355776,
                7753093410176630784, 839890797582090240, 1490714270051074048, 587926670011269120,
                1675141909498036224, 8574904177853988864, 7500707156040089600, 13222268747307286528,
                12135265713564680192, 14435864765278453760, 15510834743766679552, 8540261873587585024,
                7607400474454523904, 697366585651757056, 1637757440411828224, 14543048448699006976,
                15475697642087907328, 13185370210820947968, 12244206399386550272, 14973897663500517376,
                15049349999689203712, 12746710099775455232, 12678365006748712960, 8114268239573286912,
                8037900010198663168, 1131311853398392832, 1199306202215874560, 12781319418693025792,
                12571709071729623040, 14864358791813529600, 15086846618961444864, 1024020417838317568,
                1234546657987657728, 8151124994617769984, 7928987911679115264, 8255596148492861440,
                7892053074129190912, 988915253536358400, 1346195509668216832, 14827986990116372480,
                15190754908782460928, 12893531134427660288, 12536040871574896640, 881687555290955776,
                1381358965266317312, 8292521038898528256, 7783068373482471424, 12928199861332869120,
                12429303607055089664, 14718503128370511872, 15228165800507473920, 7703689354853482496,
                8502497196816465920, 1567694111358582784, 780919324649979904, 15402121373383917568,
                14603101325676773376, 12292507094791225344, 13078508924825501696, 1460475226386071552,
                816091593520971776, 7740623024172302336, 8393521275082899456, 12327184600609587200,
                12971780439218847744, 15292646324910948352, 14640521030674677760, 15543396505745358848,
                14457342350537523200, 12150057718371057664, 13225486193208066048, 7558007379887915008,
                8643708591863234560, 1714743844429365248, 638401675429675008, 12184658224015736832,
                13118821444916084736, 15433848855145218048, 14494830190896611328, 1607443629956136960,
                673633352288305152, 7594855321659506688, 8534787680070795264, 1175571869340794880,
                1100999142454329344, 8032426916193501184, 8101721987266641920, 12611815141332221952,
                12687163023916269568, 15001132841398435840, 14932047777046200320, 7997793425199988736,
                8208424118953967616, 1285020563894435840, 1063623452281274368, 15108325303732142080,
                14896919454280581120, 12574925418118774784, 12796112523011031040, 12469416239367716864,
                12834050029266141184, 15142462983701004288, 14786203074359721984, 1322395206095470592,
                958677309382983680, 7886514009426362368, 8243124662976905216, 15249719252068859904,
                14750997820139896832, 12432594720234930176, 12942926994953207808, 7851939857701011456,
                8349745396444037120, 1431898841870761984, 921215822943223808, 16113176827261878272,
                13874025245586751488, 11580180906119266304, 13808847544911921152, 6974901106291769344,
                9213277532269314048, 2297753077534425088, 68876432020865024, 11614825392229056512,
                13702156408340873216, 16003743525871026176, 13911416328922595328, 2190567212270485504,
                104011351856250880, 7011793028528472064, 9104330232197808128, 7116176238653210624,
                9067518557130063872, 2155303701114257408, 215853700403429376, 15967494852296310784,
                14015236640633520128, 11727230639190048768, 13666329895691616256, 2048040835676635136,
                251052357553487872, 7152995558762741760, 8958639392419741696, 11761793795799121920,
                13559698167108206592, 15857975823358230528, 14052682733910491136, 11899909000461811712,
                13417077266874105856, 15712049653732081664, 14203114530388574208, 1905774012546416640,
                388817951878283264, 7303214084344774656, 8812922164362608640, 15819279533820870656,
                14167953256633860096, 11862990724305780736, 13526068581770461184, 7268543175596179456,
                8919657247039029248, 2015251260042641408, 351400445903634432, 1763375110581911552,
                535704957228154880, 7444544226647343104, 8667077461676130304, 12046732337216487424,
                13274755433802760192, 15566136746964942848, 14344517206098837504, 7409937123932897280,
                8773735612898344960, 1872920562158796800, 498214917845811200, 15673425966321893376,
                14309274534123929600, 12009869002282106880, 13383660952432410624,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.crc_braid_big_table.at(4).elements().at(i), value);
            }
        }
        {
            static ROWS: [u64; 256] = [
                0, 16356379560851275776, 9654979553902198784, 7422187603316703232, 5475726626840903680,
                12177795884183977984, 14844093735951663104, 3241844158289149952, 10879115288473763840,
                8360907668553990144, 1371066222170341376, 17436400614153125888, 15926929418761535488,
                4610095441713823744, 6411631822051999744, 13404746179544088576, 7922872659933659136,
                10308240609290223616, 16721533866426236928, 789074380918358016, 2742132444340682752,
                14191839008580960256, 11813894197230960640, 4687942247939833856, 18089221383853703168,
                1870220415004049408, 9148134388901347328, 11243583155195609088, 12750925678895955968,
                5911515281666080768, 3821589714465456128, 15561215530487513088, 11232000216808816640,
                8727303438720827392, 2170018619847606272, 18221842255897952256, 14996323663437889536,
                3665978913277870080, 6188161576969699328, 13194786759113703424, 944195744812761088,
                17287064463832252416, 9864877453221036032, 7645596258567979008, 5109269301202780160,
                11824849331658162176, 14058731276223905792, 2442970873909477376, 17731698698292822016,
                1508194086866124800, 8353832908229705728, 10453785231201665024, 13685900910608252928,
                6850994087235944448, 4040703711658377216, 15775825902283259904, 6983332264532770816,
                9373203856466378752, 16507002642287820800, 570039600102244352, 3104237885776199680,
                14549440876158910464, 12603630497034141696, 5482182173140189184, 8630964771060973568,
                10753135990647291904, 17454325406759911424, 1209129595580710912, 4340037239695212544,
                16052905418053124096, 13386818088402419712, 6573567349130002432, 16230191355815526400,
                270411145251127296, 7259901332029440000, 9673117651764772864, 12303985188731355136,
                5205318780124659712, 3404133728111296512, 14825956737600716800, 1888391489625522176,
                17926968106505207808, 11513886539717279744, 9021838440316010496, 5893340908509724672,
                12913177856732823552, 15290911046454214656, 3947882364515909632, 10146200637197516800,
                7940694089857499136, 663132475077165056, 16991628343738630144, 14353882279208550400,
                2724312113928470528, 4813885253292654592, 11543803018453450752, 17016653327171059712,
                1070383941258575872, 7627458169295339520, 10027163715918364672, 12095257169784471552,
                4983080005245337600, 2461107863670489088, 13896441714991693824, 8853282727957364736,
                10961943122891767808, 18383778873897648128, 2152093835830755328, 3540002922576216064,
                15266381856866566144, 13032851240625635328, 6206089659521433600, 9355382417952604160,
                7145372245215412224, 299945114199916544, 16632944556718948352, 14567261215161057280,
                2942194606558674944, 5752273360507633664, 12477687483091386368, 1670447372804554752,
                17713527615081414656, 10580081188376936448, 8083529515118100480, 6688741900809142272,
                13704075292354543616, 15649533243642871808, 4311008204281610240, 12648571402731913216,
                5581446615471751168, 3059527911879999488, 14449844346956021760, 16462188214786981888,
                470899368224882688, 7027885042625937408, 9472645320170012672, 4139548140548128768,
                15820909744492642304, 13587291742847107072, 6805582624921223168, 8254835612863954944,
                10408550790259015680, 17830438673577934848, 1553734226401034240, 14013920112898211840,
                2343836173949992960, 5153827542494347264, 11924294128256417792, 9909821623093952512,
                7744866232817418240, 899491234114961408, 17187471267523985408, 6089169813521825792,
                13149555582346199040, 15095066971617624064, 3711524516011180032, 2268868580655235072,
                18266929362282479616, 11133394381942292480, 8681897439604506624, 3776501508569300992,
                15462366669191512064, 12796332777523904512, 6010120017020977152, 9193364466157223936,
                11342576018155110400, 18043676880632020992, 1771476007312687104, 11714625322493149184,
                4642996978555289600, 2841724541137321984, 14236544618790387712, 16820669665897349120,
                833884444732424192, 7823426763823775744, 10263683467510284288, 6456867362506276864,
                13503742375398211584, 15881388179714998272, 4511356565940338688, 1325983479472586752,
                17337555085751746560, 10924525651276857344, 8459517935826763776, 14943232868317396992,
                3286659685301616640, 5376286262648897536, 12133242006579183616, 9555714012059009024,
                7377247797130559488, 99597628714516480, 16401088435235848192, 15586844055609278464,
                4229461257960292352, 6751732389388484608, 13785360520548712448, 10642613180607496192,
                8164921395940163584, 1607583362422145024, 17632366597341446144, 5671713775628058624,
                12414296806639271936, 14648126429913415680, 3005328031649628160, 380635506603458560,
                16696463910391250944, 9274364336724246528, 7082088221391192064, 13095388696054595584,
                6287484873238118400, 3477142176368951296, 15185226371044474880, 18321095149062455296,
                2070550222404059136, 8916276480711852032, 11043233883003813888, 2541801588968652800,
                13959966531862396928, 12014244620473991168, 4919799245596262400, 7546901917310386176,
                9963778502664650752, 17097524073841295360, 1133520630524674048, 4877271566057996288,
                11624358170926776320, 14290744490430824448, 2643442466769862656, 599608757718089728,
                16910933518928838656, 10209480297334964224, 8021707738679607296, 15372453560369283072,
                4010567188862730240, 5812051247909306368, 12850183004466708480, 11432490226488967168,
                8959302084398678016, 1969548074959241216, 17989827753200844800, 3340613274927366144,
                14745267444708802560, 12367270312067203072, 5286335761841389568, 7323290908969926656,
                9753678336155975680, 16167059030236200960, 189544830987141120, 13305427307091984384,
                6511034257387814912, 4421197157923553280, 16115770527947161600, 17535873452592857088,
                1271817684102676480, 8549678443355176960, 10690146601579577344,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.crc_braid_big_table.at(5).elements().at(i), value);
            }
        }
        {
            static ROWS: [u64; 256] = [
                0, 12180980585254092800, 5915217101093601280, 18094508733408215040, 16512542458609926144,
                5486471415244783616, 13204351230375100416, 2176591234070478848, 10040734794666475520,
                2475944428762562560, 15654733873512710144, 8091632391828799488, 7962239862017359872,
                14372120789111537664, 4352900997459214336, 10764470808773394432, 1634725519918366720,
                13809232163528245248, 4951888857525125120, 17128084247916052480, 17548244964155064320,
                6524707178400448512, 11642070358357442560, 620221319383875584, 11382968085334982656,
                3815644427460804608, 14983334909240672256, 7414322435865968640, 8705520524236685312,
                15121875358615339008, 3082479018813947904, 9497145037692076032, 3197113074628689920,
                9607836244809613312, 9099945233797349376, 15511231319571955712, 14516852597052145664,
                6952908872281489408, 11196276444072247296, 3632895634895273984, 12036352131406495744,
                1009438741875392512, 17662736083458195456, 6635259847052886016, 4765340152774000640,
                16945473993815621632, 1168386144241451008, 13347957138408865792, 4247417077410824192,
                10662925339375697920, 7558950889713565696, 13973896167365279744, 16130080448444366848,
                8561914616202919936, 10218276300162859008, 2649547483608252416, 12800919321559695360,
                1778228073859121152, 16406915602049925120, 5384787407381987328, 6092901543101595648,
                18268250326719004672, 475489511443267584, 12651401348093313024, 6394226149257379840,
                17417481893099601920, 768928420204642304, 11790495417265815552, 13660701001747791872,
                1485913415737147392, 17258811584843612160, 5082335252051918848, 15270300984459395072,
                8854227058121768960, 9366382533572296704, 2951997422735196160, 3946090289411653632,
                11513695954838487040, 7265509799108804608, 14834804280036163584, 5625960193398407168,
                16652312179164315648, 2018877483750785024, 13046918422456172544, 12338518396533473280,
                157819853191774208, 17954773647470100480, 5775764057067880448, 14214688513768554496,
                7804525579121721344, 10904241061903728640, 4492389243036893184, 2336490817801158656,
                9901000275664044032, 8249451678084890624, 15812272251727773696, 8422496189613604864,
                15990381113814024192, 2807331585492254720, 10375779494005833728, 10505457879660625920,
                4089667610143096832, 14113701604867702784, 7698474319663333376, 18425752953626296320,
                6250686211921281024, 12511701446527287296, 336071651789635584, 1917752036384833536,
                12940724226486173696, 5227038472690204672, 16249447609758908416, 7083319549860249600,
                14647545282183561216, 3484118182510198784, 11047780999239827456, 9756297055025758208,
                3345854792885862400, 15380433631080087552, 8969428453346508800, 16796978016407257088,
                4616563232964870144, 13478649290964336640, 1298797354396155904, 878922528360235008,
                11905553875978944512, 6784002132245741568, 17811196326738657280, 17401561815132930048,
                6374085544367882240, 11775178936823054336, 748265581651689472, 1465518875201241088,
                13645089835008917504, 5062471741272489984, 17242605616673849344, 8802601439554699264,
                15213887490969567232, 2899770336947994624, 9310493541488656384, 11457521106911494144,
                3894140263374782464, 14778096134609960960, 7214152444199043072, 16704258339730620416,
                5682130110702944256, 13098263115802345472, 2075571902461509632, 214245973885452288,
                12390157776175759360, 5831656880262348800, 18007005698239496192, 7820124084297007104,
                14235069327588982784, 4508591345736089600, 10924099642060701696, 9921144711664369664,
                2352415860750024704, 15832947717484576768, 8264781919602868224, 15933921440835829760,
                8370819993511657472, 10319923487271026688, 2755133087007375360, 4037754967501570048,
                10449324813175488512, 7647092775497760768, 14056973668232200192, 6230574194334105600,
                18409865861008457728, 315358235701805056, 12496338786596159488, 12925093268537999360,
                1897333306593116160, 16233283423031001088, 5207212345306120192, 14667976673538867200,
                7098964234523901952, 11067610992094478336, 3500287299860561920, 3361738054392872960,
                9776404107630739456, 8984778486073786368, 15401133286092701696, 4672700164920573952,
                16848895589671239680, 1355537952595247104, 13530044561845387264, 11957217444877041664,
                935368440263213056, 17863390994112708608, 6839853173998354432, 12232373107356073984,
                56743346978160640, 18146423557893128192, 5971356781828374528, 5542325205776465920,
                16564734377204908032, 2233039894752526336, 13256012050494128128, 2492115195380367360,
                10060563138253684736, 8107278725759893504, 15675163615600574464, 14392818794856710144,
                7977591544012079104, 10784576212110934016, 4368785908233666560, 13793866754818048000,
                1614014852609605632, 17112194406519144448, 4931779588717019136, 6504883799795433472,
                17532078028648087552, 599805338371227648, 11626436651630198784, 3763447578243366912,
                11327110429332733952, 7362647889031462912, 14926873586995036160, 15065145772712394752,
                8654140629338554368, 9441010321939496960, 3030568025439862784, 9627697573745655808,
                3213312428548816896, 15531614882171453440, 9115540990193565696, 6968236365020397568,
                14537530811588018176, 3648817929065070592, 11216423628851642368, 1066131511318675456,
                12087698474020110336, 6691428115089981440, 17714683893291941888, 16997707693852459008,
                4821231326701027328, 13399598167318593536, 1224810615667687424, 10607039096071127040,
                4195187242844553216, 13917485422654521344, 7507322522367426560, 8510554512514088960,
                16073375051797233664, 2597594708792311808, 10162104201014935552, 1757563586038726656,
                12785604490384375808, 5364645153225048064, 16390997173350694912, 18252046007816683520,
                6073036383054725120, 12635791830621880320, 455093321639919616,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.crc_braid_big_table.at(6).elements().at(i), value);
            }
        }
        {
            static ROWS: [u64; 256] = [
                0, 5157260041702604800, 14925765365173583872, 9849579273633923072, 16087845024250724352,
                11011799713149091840, 1180357983326961664, 6337477244591538176, 18411123719490502656,
                13264006715503804416, 3504798862357299200, 8588873906876579840, 2360715966653923328,
                7444650316634521600, 17284826566827704320, 12137850257379688448, 18303728345721864192,
                13371648379877064704, 3540145352281686016, 8553281126347571200, 2396027306565959680,
                7409022317373685760, 17177466343071416320, 12245527140484775936, 108812678616580096,
                5048764022434824192, 14889019162587299840, 9886008816871407616, 16051134040396267520,
                11048264406398926848, 1289135443211714560, 6228946075311407104, 13619376969614360576,
                18056051982786887680, 8224496195813244928, 3868876956502065152, 7080290704563372032,
                2724812245690220544, 12493203512009687040, 16929737744744185856, 4792054613131919360,
                365505045489254400, 10205777760647905280, 14569268360752660480, 11368015199643631616,
                15731365105209704448, 5972253717028667392, 1545844843924684800, 4828519357921361920,
                328794010095190016, 10097246574187905024, 14678045837817282560, 11259519231915458560,
                15840177732286676992, 6008683243086282752, 1509098658518269952, 13583748987533393920,
                18091363305519054848, 8332173027378724864, 3761516784285384704, 7187932386116501504,
                2617416854741712896, 12457610679941070848, 16965084286208180224, 8792009869814136832,
                4436391747194454016, 13051861491727204352, 17488535422567972864, 11907798567621754880,
                16344331718024495104, 7665697418477830144, 3310220076296175616, 9620266180811948032,
                13983757863248461824, 5377567996854140928, 951017312519979008, 6539662954604789760,
                2113252964809310208, 10800604192540983296, 15163955180438814720, 9511771261055795200,
                14092569442353414144, 5413996440579997696, 914272209445322752, 6576126548342996992,
                2076543080466481152, 10692074122772480000, 15272731540811939840, 8899652633699024896,
                4328995273914187776, 13016267611686567936, 17523883012003987456, 11872169468849291264,
                16379644157448159232, 7773375401094545408, 3202858753028259840, 14340236742907396096,
                9264051733699493888, 585531525664079872, 5742790450675187712, 1747749078961225728,
                6904867223534305280, 15520451059578306560, 10444406830808432640, 4072294394416332800,
                9156370555627110400, 17843625284033576960, 12696507197715120128, 16699404580009541632,
                11552427188229767168, 2946140822510239744, 8030076289182334976, 4107606816660127744,
                9120741474034515968, 17736264012305268736, 12804185128792227840, 16592008089549406208,
                11660069969294524416, 2981488463485861888, 7994482357602091008, 14303526807024959488,
                9300515378977308672, 694307903217074176, 5634260363726815232, 1856560606526570496,
                6796372355317760000, 15483705973683519488, 10480835257354420224, 17584019739628273664,
                12940170373273485312, 4261535884748259328, 8986441437281255424, 3118035867646558208,
                7842800725640871936, 16458270281195061248, 11814561609378955264, 830790642350161920,
                5482511455397871616, 14169862872108105728, 9455082679205625856, 15331394836955660288,
                10616755424491208704, 2010565747075448832, 6662145779685130240, 722013268364754944,
                5591042538778656768, 14206573941861908480, 9418617900056444928, 15368141125441290240,
                10580325795354378240, 1901753154358214656, 6770641713053564928, 17691379877485215744,
                12832493576067743744, 4226224458936877056, 9022069522441437184, 3082689291822825472,
                7878393592069226496, 16565665569064353792, 11706920030905040896, 5262249422036664320,
                1050754158304428032, 9666338320765943808, 13958906847466356736, 10827992881159995392,
                15120420713321725952, 6441900831703826432, 2230546262510272512, 13152253096685993984,
                17371637399297196032, 8765350707160154112, 4482925132276301824, 7621692910139867136,
                3339408115694043136, 12026662517682995200, 16245906039856168960, 13187845980294217728,
                17336290806293594112, 8657709077146632192, 4590320471685201920, 7514016130113994752,
                3446768236371116032, 12062290551303569408, 16210594665584394240, 5225819844439441408,
                1087500395250450432, 9774834236954509312, 13850094271928991744, 10936524016080388096,
                15011643287796711424, 6405436035374776320, 2267257349443944448, 10233729416400207872,
                14526296826409123840, 4694855457364246528, 483361275963768832, 5856372209437638656,
                1645018722575843328, 11413524406824075264, 15705951122294308864, 8179928720341991424,
                3897502063126380544, 13737677952542310400, 17957063371845009408, 12594158049742028800,
                16813402688606699520, 7054194474682941440, 2771908597905358848, 8072250823624622080,
                4004863300494950400, 13773307137214119936, 17921750846521999360, 12629752015682011136,
                16778055013271339008, 6946551796697399296, 2879304985286279168, 10342259400269365248,
                14417520551935344640, 4658391777726693376, 520071246205943808, 5819943679812435968,
                1681763911549845504, 11522019240680882176, 15597139629088702464, 3676130940360327168,
                8401035410561564672, 18169426453542731776, 13525578203879440384, 17025783955195953152,
                12382076400071344128, 2550520389759401984, 7275284165421957120, 14737272109684228096,
                10022490800090251264, 263379635247513600, 4915101530626981888, 1425054167239491584,
                6076635282180931584, 15916908220677881856, 11202267691521933312, 14774017247118622720,
                9986062322004656128, 154568159221776384, 5023596347303919616, 1316277841226104832,
                6185165317589696512, 15953618208099926016, 11165803994704510976, 3640783247845097472,
                8436629393681416192, 18276822892463259648, 13417935474354290688, 17133145175384653824,
                12274398520533843968, 2515207915975999488, 7310913298554159104,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.crc_braid_big_table.at(7).elements().at(i), value);
            }
        }
        self.memory.set(self.configuration_table.at(0).func(), DEFLATE_STORED);
        self.memory.set(self.configuration_table.at(1).good_length(), 4);
        self.memory.set(self.configuration_table.at(1).max_lazy(), 4);
        self.memory.set(self.configuration_table.at(1).nice_length(), 8);
        self.memory.set(self.configuration_table.at(1).max_chain(), 4);
        self.memory.set(self.configuration_table.at(1).func(), DEFLATE_FAST);
        self.memory.set(self.configuration_table.at(2).good_length(), 4);
        self.memory.set(self.configuration_table.at(2).max_lazy(), 5);
        self.memory.set(self.configuration_table.at(2).nice_length(), 16);
        self.memory.set(self.configuration_table.at(2).max_chain(), 8);
        self.memory.set(self.configuration_table.at(2).func(), DEFLATE_FAST);
        self.memory.set(self.configuration_table.at(3).good_length(), 4);
        self.memory.set(self.configuration_table.at(3).max_lazy(), 6);
        self.memory.set(self.configuration_table.at(3).nice_length(), 32);
        self.memory.set(self.configuration_table.at(3).max_chain(), 32);
        self.memory.set(self.configuration_table.at(3).func(), DEFLATE_FAST);
        self.memory.set(self.configuration_table.at(4).good_length(), 4);
        self.memory.set(self.configuration_table.at(4).max_lazy(), 4);
        self.memory.set(self.configuration_table.at(4).nice_length(), 16);
        self.memory.set(self.configuration_table.at(4).max_chain(), 16);
        self.memory.set(self.configuration_table.at(4).func(), DEFLATE_SLOW);
        self.memory.set(self.configuration_table.at(5).good_length(), 8);
        self.memory.set(self.configuration_table.at(5).max_lazy(), 16);
        self.memory.set(self.configuration_table.at(5).nice_length(), 32);
        self.memory.set(self.configuration_table.at(5).max_chain(), 32);
        self.memory.set(self.configuration_table.at(5).func(), DEFLATE_SLOW);
        self.memory.set(self.configuration_table.at(6).good_length(), 8);
        self.memory.set(self.configuration_table.at(6).max_lazy(), 16);
        self.memory.set(self.configuration_table.at(6).nice_length(), 128);
        self.memory.set(self.configuration_table.at(6).max_chain(), 128);
        self.memory.set(self.configuration_table.at(6).func(), DEFLATE_SLOW);
        self.memory.set(self.configuration_table.at(7).good_length(), 8);
        self.memory.set(self.configuration_table.at(7).max_lazy(), 32);
        self.memory.set(self.configuration_table.at(7).nice_length(), 128);
        self.memory.set(self.configuration_table.at(7).max_chain(), 256);
        self.memory.set(self.configuration_table.at(7).func(), DEFLATE_SLOW);
        self.memory.set(self.configuration_table.at(8).good_length(), 32);
        self.memory.set(self.configuration_table.at(8).max_lazy(), 128);
        self.memory.set(self.configuration_table.at(8).nice_length(), 258);
        self.memory.set(self.configuration_table.at(8).max_chain(), 1024);
        self.memory.set(self.configuration_table.at(8).func(), DEFLATE_SLOW);
        self.memory.set(self.configuration_table.at(9).good_length(), 32);
        self.memory.set(self.configuration_table.at(9).max_lazy(), 258);
        self.memory.set(self.configuration_table.at(9).nice_length(), 258);
        self.memory.set(self.configuration_table.at(9).max_chain(), 4096);
        self.memory.set(self.configuration_table.at(9).func(), DEFLATE_SLOW);
        {
            static ROWS: [i32; 28] = [
                0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.extra_lbits.at(i), value);
            }
        }
        {
            static ROWS: [i32; 30] = [
                0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.extra_dbits.at(i), value);
            }
        }
        {
            static ROWS: [u8; 19] = [
                16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.bl_order.at(i), value);
            }
        }
        {
            static ROWS: [(u16, u16); 288] = [
                (12, 8), (140, 8), (76, 8), (204, 8), (44, 8), (172, 8), (108, 8), (236, 8), (28, 8), (156, 8),
                (92, 8), (220, 8), (60, 8), (188, 8), (124, 8), (252, 8), (2, 8), (130, 8), (66, 8), (194, 8),
                (34, 8), (162, 8), (98, 8), (226, 8), (18, 8), (146, 8), (82, 8), (210, 8), (50, 8), (178, 8),
                (114, 8), (242, 8), (10, 8), (138, 8), (74, 8), (202, 8), (42, 8), (170, 8), (106, 8), (234, 8),
                (26, 8), (154, 8), (90, 8), (218, 8), (58, 8), (186, 8), (122, 8), (250, 8), (6, 8), (134, 8),
                (70, 8), (198, 8), (38, 8), (166, 8), (102, 8), (230, 8), (22, 8), (150, 8), (86, 8), (214, 8),
                (54, 8), (182, 8), (118, 8), (246, 8), (14, 8), (142, 8), (78, 8), (206, 8), (46, 8), (174, 8),
                (110, 8), (238, 8), (30, 8), (158, 8), (94, 8), (222, 8), (62, 8), (190, 8), (126, 8), (254, 8),
                (1, 8), (129, 8), (65, 8), (193, 8), (33, 8), (161, 8), (97, 8), (225, 8), (17, 8), (145, 8),
                (81, 8), (209, 8), (49, 8), (177, 8), (113, 8), (241, 8), (9, 8), (137, 8), (73, 8), (201, 8),
                (41, 8), (169, 8), (105, 8), (233, 8), (25, 8), (153, 8), (89, 8), (217, 8), (57, 8), (185, 8),
                (121, 8), (249, 8), (5, 8), (133, 8), (69, 8), (197, 8), (37, 8), (165, 8), (101, 8), (229, 8),
                (21, 8), (149, 8), (85, 8), (213, 8), (53, 8), (181, 8), (117, 8), (245, 8), (13, 8), (141, 8),
                (77, 8), (205, 8), (45, 8), (173, 8), (109, 8), (237, 8), (29, 8), (157, 8), (93, 8), (221, 8),
                (61, 8), (189, 8), (125, 8), (253, 8), (19, 9), (275, 9), (147, 9), (403, 9), (83, 9), (339, 9),
                (211, 9), (467, 9), (51, 9), (307, 9), (179, 9), (435, 9), (115, 9), (371, 9), (243, 9), (499, 9),
                (11, 9), (267, 9), (139, 9), (395, 9), (75, 9), (331, 9), (203, 9), (459, 9), (43, 9), (299, 9),
                (171, 9), (427, 9), (107, 9), (363, 9), (235, 9), (491, 9), (27, 9), (283, 9), (155, 9), (411, 9),
                (91, 9), (347, 9), (219, 9), (475, 9), (59, 9), (315, 9), (187, 9), (443, 9), (123, 9), (379, 9),
                (251, 9), (507, 9), (7, 9), (263, 9), (135, 9), (391, 9), (71, 9), (327, 9), (199, 9), (455, 9),
                (39, 9), (295, 9), (167, 9), (423, 9), (103, 9), (359, 9), (231, 9), (487, 9), (23, 9), (279, 9),
                (151, 9), (407, 9), (87, 9), (343, 9), (215, 9), (471, 9), (55, 9), (311, 9), (183, 9), (439, 9),
                (119, 9), (375, 9), (247, 9), (503, 9), (15, 9), (271, 9), (143, 9), (399, 9), (79, 9), (335, 9),
                (207, 9), (463, 9), (47, 9), (303, 9), (175, 9), (431, 9), (111, 9), (367, 9), (239, 9), (495, 9),
                (31, 9), (287, 9), (159, 9), (415, 9), (95, 9), (351, 9), (223, 9), (479, 9), (63, 9), (319, 9),
                (191, 9), (447, 9), (127, 9), (383, 9), (255, 9), (511, 9), (0, 7), (64, 7), (32, 7), (96, 7),
                (16, 7), (80, 7), (48, 7), (112, 7), (8, 7), (72, 7), (40, 7), (104, 7), (24, 7), (88, 7), (56, 7),
                (120, 7), (4, 7), (68, 7), (36, 7), (100, 7), (20, 7), (84, 7), (52, 7), (116, 7), (3, 8), (131, 8),
                (67, 8), (195, 8), (35, 8), (163, 8), (99, 8), (227, 8),
            ];
            for (i, &(fc_freq, dl_dad)) in (0..).zip(&ROWS) {
                self.memory.set(self.static_ltree.at(i).fc().freq(), fc_freq);
                self.memory.set(self.static_ltree.at(i).dl().dad(), dl_dad);
            }
        }
        {
            static ROWS: [(u16, u16); 30] = [
                (5, 0), (5, 16), (5, 8), (5, 24), (5, 4), (5, 20), (5, 12), (5, 28), (5, 2), (5, 18), (5, 10),
                (5, 26), (5, 6), (5, 22), (5, 14), (5, 30), (5, 1), (5, 17), (5, 9), (5, 25), (5, 5), (5, 21),
                (5, 13), (5, 29), (5, 3), (5, 19), (5, 11), (5, 27), (5, 7), (5, 23),
            ];
            for (i, &(dl_dad, fc_freq)) in (0..).zip(&ROWS) {
                self.memory.set(self.static_dtree.at(i).dl().dad(), dl_dad);
                self.memory.set(self.static_dtree.at(i).fc().freq(), fc_freq);
            }
        }
        {
            static ROWS: [u8; 512] = [
                0, 1, 2, 3, 4, 4, 5, 5, 6, 6, 6, 6, 7, 7, 7, 7, 8, 8, 8, 8, 8, 8, 8, 8, 9, 9, 9, 9, 9, 9, 9, 9, 10,
                10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11,
                11, 11, 11, 11, 11, 11, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12,
                12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13,
                13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 14, 14, 14, 14, 14,
                14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14,
                14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14,
                14, 14, 14, 14, 14, 14, 14, 14, 14, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15,
                15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15,
                15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 0, 0, 16,
                17, 18, 18, 19, 19, 20, 20, 20, 20, 21, 21, 21, 21, 22, 22, 22, 22, 22, 22, 22, 22, 23, 23, 23, 23,
                23, 23, 23, 23, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 25, 25, 25, 25, 25,
                25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26,
                26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 27, 27, 27, 27, 27, 27, 27,
                27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27,
                28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28,
                28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28,
                28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29,
                29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29,
                29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29,
                29, 29, 29,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self._dist_code.at(i), value);
            }
        }
        {
            static ROWS: [u8; 256] = [
                0, 1, 2, 3, 4, 5, 6, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 12, 12, 13, 13, 13, 13, 14, 14, 14, 14,
                15, 15, 15, 15, 16, 16, 16, 16, 16, 16, 16, 16, 17, 17, 17, 17, 17, 17, 17, 17, 18, 18, 18, 18, 18,
                18, 18, 18, 19, 19, 19, 19, 19, 19, 19, 19, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20,
                20, 20, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 22, 22, 22, 22, 22, 22, 22,
                22, 22, 22, 22, 22, 22, 22, 22, 22, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23,
                24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24,
                24, 24, 24, 24, 24, 24, 24, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25,
                25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26,
                26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 27, 27, 27, 27,
                27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27,
                27, 27, 28,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self._length_code.at(i), value);
            }
        }
        {
            static ROWS: [i32; 28] = [
                0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 12, 14, 16, 20, 24, 28, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160,
                192, 224,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.base_length.at(i), value);
            }
        }
        {
            static ROWS: [i32; 30] = [
                0, 1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64, 96, 128, 192, 256, 384, 512, 768, 1024, 1536, 2048,
                3072, 4096, 6144, 8192, 12288, 16384, 24576,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.base_dist.at(i), value);
            }
        }
        self.memory.set(self.static_l_desc.static_tree(), self.static_ltree);
        self.memory.set(self.static_l_desc.extra_bits(), self.extra_lbits);
        self.memory.set(self.static_l_desc.extra_base(), 257);
        self.memory.set(self.static_l_desc.elems(), 286);
        self.memory.set(self.static_l_desc.max_length(), 15);
        self.memory.set(self.static_d_desc.static_tree(), self.static_dtree);
        self.memory.set(self.static_d_desc.extra_bits(), self.extra_dbits);
        self.memory.set(self.static_d_desc.elems(), 30);
        self.memory.set(self.static_d_desc.max_length(), 15);
        self.memory.set(self.static_bl_desc.extra_bits(), self.extra_blbits);
        self.memory.set(self.static_bl_desc.elems(), 19);
        self.memory.set(self.static_bl_desc.max_length(), 7);
        {
            static ROWS: [i32; 19] = [
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 3, 7,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.extra_blbits.at(i), value);
            }
        }
        self.memory.set(self.z_errmsg.at(0), c!(b"need dictionary"));
        self.memory.set(self.z_errmsg.at(1), c!(b"stream end"));
        self.memory.set(self.z_errmsg.at(2), c!(b""));
        self.memory.set(self.z_errmsg.at(3), c!(b"file error"));
        self.memory.set(self.z_errmsg.at(4), c!(b"stream error"));
        self.memory.set(self.z_errmsg.at(5), c!(b"data error"));
        self.memory.set(self.z_errmsg.at(6), c!(b"insufficient memory"));
        self.memory.set(self.z_errmsg.at(7), c!(b"buffer error"));
        self.memory.set(self.z_errmsg.at(8), c!(b"incompatible version"));
        self.memory.set(self.z_errmsg.at(9), c!(b""));
        self.memory.set(self.write_epdf_pageDictKeys.at(0), c!(b"LastModified"));
        self.memory.set(self.write_epdf_pageDictKeys.at(1), c!(b"Metadata"));
        self.memory.set(self.write_epdf_pageDictKeys.at(2), c!(b"PieceInfo"));
        self.memory.set(self.write_epdf_pageDictKeys.at(3), c!(b"SeparationInfo"));
        self.convertNumToPDF_precision = 6;
        self.convertNumToPDF_fact = 1.0E+6 as i32;
        self.convertNumToPDF_epsilon = 4.9999999999999998E-7;
        self.memory.strncpy(self.FoFiType1C_getOp_nybChars, c!(b"0123456789.ee -"), 16);
        self.memory.strncpy(self.GString_formatInt_vals, c!(b"0123456789abcdef"), 17);
        self.memory.strncpy(self.GString_formatUInt_vals, c!(b"0123456789abcdef"), 17);
        self.memory.set(self.check_std_t1font_std_t1font_names.at(0), c!(b"Courier"));
        self.memory.set(self.check_std_t1font_std_t1font_names.at(1), c!(b"Courier-Bold"));
        self.memory.set(self.check_std_t1font_std_t1font_names.at(2), c!(b"Courier-Oblique"));
        self.memory.set(self.check_std_t1font_std_t1font_names.at(3), c!(b"Courier-BoldOblique"));
        self.memory.set(self.check_std_t1font_std_t1font_names.at(4), c!(b"Helvetica"));
        self.memory.set(self.check_std_t1font_std_t1font_names.at(5), c!(b"Helvetica-Bold"));
        self.memory.set(self.check_std_t1font_std_t1font_names.at(6), c!(b"Helvetica-Oblique"));
        self.memory.set(self.check_std_t1font_std_t1font_names.at(7), c!(b"Helvetica-BoldOblique"));
        self.memory.set(self.check_std_t1font_std_t1font_names.at(8), c!(b"Symbol"));
        self.memory.set(self.check_std_t1font_std_t1font_names.at(9), c!(b"Times-Roman"));
        self.memory.set(self.check_std_t1font_std_t1font_names.at(10), c!(b"Times-Bold"));
        self.memory.set(self.check_std_t1font_std_t1font_names.at(11), c!(b"Times-Italic"));
        self.memory.set(self.check_std_t1font_std_t1font_names.at(12), c!(b"Times-BoldItalic"));
        self.memory.set(self.check_std_t1font_std_t1font_names.at(13), c!(b"ZapfDingbats"));
        {
            static ROWS: [i32; 22] = [
                -1, -1, -1, -1, -1, -1, 8, 0, -1, 4, 10, 9, -1, -1, 5, 2, 12, 6, -1, 3, -1, 7,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.check_std_t1font_index.at(i), value);
            }
        }
        self.memory.strncpy(self.write_tounicode_builtin_suffix, c!(b"builtin"), 8);
        self.memory.strncpy(self.getresnameprefix_name_str, c!(b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"), 63);
        self.memory.set(self.write_fontdescriptor_std_flags.at(0), 35);
        self.memory.set(self.write_fontdescriptor_std_flags.at(1), 262179);
        self.memory.set(self.write_fontdescriptor_std_flags.at(2), 99);
        self.memory.set(self.write_fontdescriptor_std_flags.at(3), 262243);
        self.memory.set(self.write_fontdescriptor_std_flags.at(4), 32);
        self.memory.set(self.write_fontdescriptor_std_flags.at(5), 262176);
        self.memory.set(self.write_fontdescriptor_std_flags.at(6), 96);
        self.memory.set(self.write_fontdescriptor_std_flags.at(7), 262240);
        self.memory.set(self.write_fontdescriptor_std_flags.at(8), 4);
        self.memory.set(self.write_fontdescriptor_std_flags.at(9), 34);
        self.memory.set(self.write_fontdescriptor_std_flags.at(10), 262178);
        self.memory.set(self.write_fontdescriptor_std_flags.at(11), 98);
        self.memory.set(self.write_fontdescriptor_std_flags.at(12), 262242);
        self.memory.set(self.write_fontdescriptor_std_flags.at(13), 4);
        self.memory.strncpy(self.t1_getline_eexec_str, c!(b"currentfile eexec"), 18);
        self.t1_getline_eexec_len = 17;
        self.t1_scan_param_lenIV = c!(b"/lenIV");
        self.cs_mark_lastargOtherSubr3 = 3;
        self.memory.strncpy(self.t3_write_glyph_t3_begin_glyph_str, c!(b"\\pdfglyph"), 10);
        self.memory.strncpy(self.t3_write_glyph_t3_end_glyph_str, c!(b"\\endglyph"), 10);
        self.memory.strncpy(self.writet3_t3_font_scale_str, c!(b"\\pdffontscale"), 14);
        self.memory.set(self.png_colorspace_set_sRGB_sRGB_XYZ.red_X(), 41239);
        self.memory.set(self.png_colorspace_set_sRGB_sRGB_XYZ.red_Y(), 21264);
        self.memory.set(self.png_colorspace_set_sRGB_sRGB_XYZ.red_Z(), 1933);
        self.memory.set(self.png_colorspace_set_sRGB_sRGB_XYZ.green_X(), 35758);
        self.memory.set(self.png_colorspace_set_sRGB_sRGB_XYZ.green_Y(), 71517);
        self.memory.set(self.png_colorspace_set_sRGB_sRGB_XYZ.green_Z(), 11919);
        self.memory.set(self.png_colorspace_set_sRGB_sRGB_XYZ.blue_X(), 18048);
        self.memory.set(self.png_colorspace_set_sRGB_sRGB_XYZ.blue_Y(), 7219);
        self.memory.set(self.png_colorspace_set_sRGB_sRGB_XYZ.blue_Z(), 95053);
        self.memory.strncpy(self.png_format_number_digits, c!(b"0123456789ABCDEF"), 17);
        self.memory.set(self.png_combine_row_row_mask.at(0).elements().at(0).elements().at(0), 16843009);
        self.memory.set(self.png_combine_row_row_mask.at(0).elements().at(0).elements().at(1), 269488144);
        self.memory.set(self.png_combine_row_row_mask.at(0).elements().at(0).elements().at(2), 286331153);
        self.memory.set(self.png_combine_row_row_mask.at(0).elements().at(0).elements().at(3), 1145324612);
        self.memory.set(self.png_combine_row_row_mask.at(0).elements().at(0).elements().at(4), 1431655765);
        self.memory.set(self.png_combine_row_row_mask.at(0).elements().at(0).elements().at(5), 2863311530);
        self.memory.set(self.png_combine_row_row_mask.at(0).elements().at(1).elements().at(0), 196611);
        self.memory.set(self.png_combine_row_row_mask.at(0).elements().at(1).elements().at(1), 50332416);
        self.memory.set(self.png_combine_row_row_mask.at(0).elements().at(1).elements().at(2), 50529027);
        self.memory.set(self.png_combine_row_row_mask.at(0).elements().at(1).elements().at(3), 808464432);
        self.memory.set(self.png_combine_row_row_mask.at(0).elements().at(1).elements().at(4), 858993459);
        self.memory.set(self.png_combine_row_row_mask.at(0).elements().at(1).elements().at(5), 3435973836);
        self.memory.set(self.png_combine_row_row_mask.at(0).elements().at(2).elements().at(0), 15);
        self.memory.set(self.png_combine_row_row_mask.at(0).elements().at(2).elements().at(1), 983040);
        self.memory.set(self.png_combine_row_row_mask.at(0).elements().at(2).elements().at(2), 983055);
        self.memory.set(self.png_combine_row_row_mask.at(0).elements().at(2).elements().at(3), 251662080);
        self.memory.set(self.png_combine_row_row_mask.at(0).elements().at(2).elements().at(4), 252645135);
        self.memory.set(self.png_combine_row_row_mask.at(0).elements().at(2).elements().at(5), 4042322160);
        self.memory.set(self.png_combine_row_row_mask.at(1).elements().at(0).elements().at(0), 2155905152);
        self.memory.set(self.png_combine_row_row_mask.at(1).elements().at(0).elements().at(1), 134744072);
        self.memory.set(self.png_combine_row_row_mask.at(1).elements().at(0).elements().at(2), 2290649224);
        self.memory.set(self.png_combine_row_row_mask.at(1).elements().at(0).elements().at(3), 572662306);
        self.memory.set(self.png_combine_row_row_mask.at(1).elements().at(0).elements().at(4), 2863311530);
        self.memory.set(self.png_combine_row_row_mask.at(1).elements().at(0).elements().at(5), 1431655765);
        self.memory.set(self.png_combine_row_row_mask.at(1).elements().at(1).elements().at(0), 12583104);
        self.memory.set(self.png_combine_row_row_mask.at(1).elements().at(1).elements().at(1), 3221274624);
        self.memory.set(self.png_combine_row_row_mask.at(1).elements().at(1).elements().at(2), 3233857728);
        self.memory.set(self.png_combine_row_row_mask.at(1).elements().at(1).elements().at(3), 202116108);
        self.memory.set(self.png_combine_row_row_mask.at(1).elements().at(1).elements().at(4), 3435973836);
        self.memory.set(self.png_combine_row_row_mask.at(1).elements().at(1).elements().at(5), 858993459);
        self.memory.set(self.png_combine_row_row_mask.at(1).elements().at(2).elements().at(0), 240);
        self.memory.set(self.png_combine_row_row_mask.at(1).elements().at(2).elements().at(1), 15728640);
        self.memory.set(self.png_combine_row_row_mask.at(1).elements().at(2).elements().at(2), 15728880);
        self.memory.set(self.png_combine_row_row_mask.at(1).elements().at(2).elements().at(3), 4026593280);
        self.memory.set(self.png_combine_row_row_mask.at(1).elements().at(2).elements().at(4), 4042322160);
        self.memory.set(self.png_combine_row_row_mask.at(1).elements().at(2).elements().at(5), 252645135);
        self.memory.set(self.png_combine_row_display_mask.at(0).elements().at(0).elements().at(0), 4042322160);
        self.memory.set(self.png_combine_row_display_mask.at(0).elements().at(0).elements().at(1), 3435973836);
        self.memory.set(self.png_combine_row_display_mask.at(0).elements().at(0).elements().at(2), 2863311530);
        self.memory.set(self.png_combine_row_display_mask.at(0).elements().at(1).elements().at(0), 4278255360);
        self.memory.set(self.png_combine_row_display_mask.at(0).elements().at(1).elements().at(1), 4042322160);
        self.memory.set(self.png_combine_row_display_mask.at(0).elements().at(1).elements().at(2), 3435973836);
        self.memory.set(self.png_combine_row_display_mask.at(0).elements().at(2).elements().at(0), 4294901760);
        self.memory.set(self.png_combine_row_display_mask.at(0).elements().at(2).elements().at(1), 4278255360);
        self.memory.set(self.png_combine_row_display_mask.at(0).elements().at(2).elements().at(2), 4042322160);
        self.memory.set(self.png_combine_row_display_mask.at(1).elements().at(0).elements().at(0), 252645135);
        self.memory.set(self.png_combine_row_display_mask.at(1).elements().at(0).elements().at(1), 858993459);
        self.memory.set(self.png_combine_row_display_mask.at(1).elements().at(0).elements().at(2), 1431655765);
        self.memory.set(self.png_combine_row_display_mask.at(1).elements().at(1).elements().at(0), 4278255360);
        self.memory.set(self.png_combine_row_display_mask.at(1).elements().at(1).elements().at(1), 252645135);
        self.memory.set(self.png_combine_row_display_mask.at(1).elements().at(1).elements().at(2), 858993459);
        self.memory.set(self.png_combine_row_display_mask.at(1).elements().at(2).elements().at(0), 4294901760);
        self.memory.set(self.png_combine_row_display_mask.at(1).elements().at(2).elements().at(1), 4278255360);
        self.memory.set(self.png_combine_row_display_mask.at(1).elements().at(2).elements().at(2), 252645135);
        self.memory.set(self.png_do_read_interlace_png_pass_inc.at(0), 8);
        self.memory.set(self.png_do_read_interlace_png_pass_inc.at(1), 8);
        self.memory.set(self.png_do_read_interlace_png_pass_inc.at(2), 4);
        self.memory.set(self.png_do_read_interlace_png_pass_inc.at(3), 4);
        self.memory.set(self.png_do_read_interlace_png_pass_inc.at(4), 2);
        self.memory.set(self.png_do_read_interlace_png_pass_inc.at(5), 2);
        self.memory.set(self.png_do_read_interlace_png_pass_inc.at(6), 1);
        self.memory.set(self.png_read_finish_row_png_pass_start.at(1), 4);
        self.memory.set(self.png_read_finish_row_png_pass_start.at(3), 2);
        self.memory.set(self.png_read_finish_row_png_pass_start.at(5), 1);
        self.memory.set(self.png_read_finish_row_png_pass_inc.at(0), 8);
        self.memory.set(self.png_read_finish_row_png_pass_inc.at(1), 8);
        self.memory.set(self.png_read_finish_row_png_pass_inc.at(2), 4);
        self.memory.set(self.png_read_finish_row_png_pass_inc.at(3), 4);
        self.memory.set(self.png_read_finish_row_png_pass_inc.at(4), 2);
        self.memory.set(self.png_read_finish_row_png_pass_inc.at(5), 2);
        self.memory.set(self.png_read_finish_row_png_pass_inc.at(6), 1);
        self.memory.set(self.png_read_finish_row_png_pass_ystart.at(2), 4);
        self.memory.set(self.png_read_finish_row_png_pass_ystart.at(4), 2);
        self.memory.set(self.png_read_finish_row_png_pass_ystart.at(6), 1);
        self.memory.set(self.png_read_finish_row_png_pass_yinc.at(0), 8);
        self.memory.set(self.png_read_finish_row_png_pass_yinc.at(1), 8);
        self.memory.set(self.png_read_finish_row_png_pass_yinc.at(2), 8);
        self.memory.set(self.png_read_finish_row_png_pass_yinc.at(3), 4);
        self.memory.set(self.png_read_finish_row_png_pass_yinc.at(4), 4);
        self.memory.set(self.png_read_finish_row_png_pass_yinc.at(5), 2);
        self.memory.set(self.png_read_finish_row_png_pass_yinc.at(6), 2);
        self.memory.set(self.png_read_start_row_png_pass_start.at(1), 4);
        self.memory.set(self.png_read_start_row_png_pass_start.at(3), 2);
        self.memory.set(self.png_read_start_row_png_pass_start.at(5), 1);
        self.memory.set(self.png_read_start_row_png_pass_inc.at(0), 8);
        self.memory.set(self.png_read_start_row_png_pass_inc.at(1), 8);
        self.memory.set(self.png_read_start_row_png_pass_inc.at(2), 4);
        self.memory.set(self.png_read_start_row_png_pass_inc.at(3), 4);
        self.memory.set(self.png_read_start_row_png_pass_inc.at(4), 2);
        self.memory.set(self.png_read_start_row_png_pass_inc.at(5), 2);
        self.memory.set(self.png_read_start_row_png_pass_inc.at(6), 1);
        self.memory.set(self.png_read_start_row_png_pass_ystart.at(2), 4);
        self.memory.set(self.png_read_start_row_png_pass_ystart.at(4), 2);
        self.memory.set(self.png_read_start_row_png_pass_ystart.at(6), 1);
        self.memory.set(self.png_read_start_row_png_pass_yinc.at(0), 8);
        self.memory.set(self.png_read_start_row_png_pass_yinc.at(1), 8);
        self.memory.set(self.png_read_start_row_png_pass_yinc.at(2), 8);
        self.memory.set(self.png_read_start_row_png_pass_yinc.at(3), 4);
        self.memory.set(self.png_read_start_row_png_pass_yinc.at(4), 4);
        self.memory.set(self.png_read_start_row_png_pass_yinc.at(5), 2);
        self.memory.set(self.png_read_start_row_png_pass_yinc.at(6), 2);
        self.memory.strncpy(self.deflateInit2__my_version, c!(b"1.2.13"), 7);
        {
            static ROWS: [(u8, u8, u16); 512] = [
                (96, 7, 0), (0, 8, 80), (0, 8, 16), (20, 8, 115), (18, 7, 31), (0, 8, 112), (0, 8, 48), (0, 9, 192),
                (16, 7, 10), (0, 8, 96), (0, 8, 32), (0, 9, 160), (0, 8, 0), (0, 8, 128), (0, 8, 64), (0, 9, 224),
                (16, 7, 6), (0, 8, 88), (0, 8, 24), (0, 9, 144), (19, 7, 59), (0, 8, 120), (0, 8, 56), (0, 9, 208),
                (17, 7, 17), (0, 8, 104), (0, 8, 40), (0, 9, 176), (0, 8, 8), (0, 8, 136), (0, 8, 72), (0, 9, 240),
                (16, 7, 4), (0, 8, 84), (0, 8, 20), (21, 8, 227), (19, 7, 43), (0, 8, 116), (0, 8, 52), (0, 9, 200),
                (17, 7, 13), (0, 8, 100), (0, 8, 36), (0, 9, 168), (0, 8, 4), (0, 8, 132), (0, 8, 68), (0, 9, 232),
                (16, 7, 8), (0, 8, 92), (0, 8, 28), (0, 9, 152), (20, 7, 83), (0, 8, 124), (0, 8, 60), (0, 9, 216),
                (18, 7, 23), (0, 8, 108), (0, 8, 44), (0, 9, 184), (0, 8, 12), (0, 8, 140), (0, 8, 76), (0, 9, 248),
                (16, 7, 3), (0, 8, 82), (0, 8, 18), (21, 8, 163), (19, 7, 35), (0, 8, 114), (0, 8, 50), (0, 9, 196),
                (17, 7, 11), (0, 8, 98), (0, 8, 34), (0, 9, 164), (0, 8, 2), (0, 8, 130), (0, 8, 66), (0, 9, 228),
                (16, 7, 7), (0, 8, 90), (0, 8, 26), (0, 9, 148), (20, 7, 67), (0, 8, 122), (0, 8, 58), (0, 9, 212),
                (18, 7, 19), (0, 8, 106), (0, 8, 42), (0, 9, 180), (0, 8, 10), (0, 8, 138), (0, 8, 74), (0, 9, 244),
                (16, 7, 5), (0, 8, 86), (0, 8, 22), (64, 8, 0), (19, 7, 51), (0, 8, 118), (0, 8, 54), (0, 9, 204),
                (17, 7, 15), (0, 8, 102), (0, 8, 38), (0, 9, 172), (0, 8, 6), (0, 8, 134), (0, 8, 70), (0, 9, 236),
                (16, 7, 9), (0, 8, 94), (0, 8, 30), (0, 9, 156), (20, 7, 99), (0, 8, 126), (0, 8, 62), (0, 9, 220),
                (18, 7, 27), (0, 8, 110), (0, 8, 46), (0, 9, 188), (0, 8, 14), (0, 8, 142), (0, 8, 78), (0, 9, 252),
                (96, 7, 0), (0, 8, 81), (0, 8, 17), (21, 8, 131), (18, 7, 31), (0, 8, 113), (0, 8, 49), (0, 9, 194),
                (16, 7, 10), (0, 8, 97), (0, 8, 33), (0, 9, 162), (0, 8, 1), (0, 8, 129), (0, 8, 65), (0, 9, 226),
                (16, 7, 6), (0, 8, 89), (0, 8, 25), (0, 9, 146), (19, 7, 59), (0, 8, 121), (0, 8, 57), (0, 9, 210),
                (17, 7, 17), (0, 8, 105), (0, 8, 41), (0, 9, 178), (0, 8, 9), (0, 8, 137), (0, 8, 73), (0, 9, 242),
                (16, 7, 4), (0, 8, 85), (0, 8, 21), (16, 8, 258), (19, 7, 43), (0, 8, 117), (0, 8, 53), (0, 9, 202),
                (17, 7, 13), (0, 8, 101), (0, 8, 37), (0, 9, 170), (0, 8, 5), (0, 8, 133), (0, 8, 69), (0, 9, 234),
                (16, 7, 8), (0, 8, 93), (0, 8, 29), (0, 9, 154), (20, 7, 83), (0, 8, 125), (0, 8, 61), (0, 9, 218),
                (18, 7, 23), (0, 8, 109), (0, 8, 45), (0, 9, 186), (0, 8, 13), (0, 8, 141), (0, 8, 77), (0, 9, 250),
                (16, 7, 3), (0, 8, 83), (0, 8, 19), (21, 8, 195), (19, 7, 35), (0, 8, 115), (0, 8, 51), (0, 9, 198),
                (17, 7, 11), (0, 8, 99), (0, 8, 35), (0, 9, 166), (0, 8, 3), (0, 8, 131), (0, 8, 67), (0, 9, 230),
                (16, 7, 7), (0, 8, 91), (0, 8, 27), (0, 9, 150), (20, 7, 67), (0, 8, 123), (0, 8, 59), (0, 9, 214),
                (18, 7, 19), (0, 8, 107), (0, 8, 43), (0, 9, 182), (0, 8, 11), (0, 8, 139), (0, 8, 75), (0, 9, 246),
                (16, 7, 5), (0, 8, 87), (0, 8, 23), (64, 8, 0), (19, 7, 51), (0, 8, 119), (0, 8, 55), (0, 9, 206),
                (17, 7, 15), (0, 8, 103), (0, 8, 39), (0, 9, 174), (0, 8, 7), (0, 8, 135), (0, 8, 71), (0, 9, 238),
                (16, 7, 9), (0, 8, 95), (0, 8, 31), (0, 9, 158), (20, 7, 99), (0, 8, 127), (0, 8, 63), (0, 9, 222),
                (18, 7, 27), (0, 8, 111), (0, 8, 47), (0, 9, 190), (0, 8, 15), (0, 8, 143), (0, 8, 79), (0, 9, 254),
                (96, 7, 0), (0, 8, 80), (0, 8, 16), (20, 8, 115), (18, 7, 31), (0, 8, 112), (0, 8, 48), (0, 9, 193),
                (16, 7, 10), (0, 8, 96), (0, 8, 32), (0, 9, 161), (0, 8, 0), (0, 8, 128), (0, 8, 64), (0, 9, 225),
                (16, 7, 6), (0, 8, 88), (0, 8, 24), (0, 9, 145), (19, 7, 59), (0, 8, 120), (0, 8, 56), (0, 9, 209),
                (17, 7, 17), (0, 8, 104), (0, 8, 40), (0, 9, 177), (0, 8, 8), (0, 8, 136), (0, 8, 72), (0, 9, 241),
                (16, 7, 4), (0, 8, 84), (0, 8, 20), (21, 8, 227), (19, 7, 43), (0, 8, 116), (0, 8, 52), (0, 9, 201),
                (17, 7, 13), (0, 8, 100), (0, 8, 36), (0, 9, 169), (0, 8, 4), (0, 8, 132), (0, 8, 68), (0, 9, 233),
                (16, 7, 8), (0, 8, 92), (0, 8, 28), (0, 9, 153), (20, 7, 83), (0, 8, 124), (0, 8, 60), (0, 9, 217),
                (18, 7, 23), (0, 8, 108), (0, 8, 44), (0, 9, 185), (0, 8, 12), (0, 8, 140), (0, 8, 76), (0, 9, 249),
                (16, 7, 3), (0, 8, 82), (0, 8, 18), (21, 8, 163), (19, 7, 35), (0, 8, 114), (0, 8, 50), (0, 9, 197),
                (17, 7, 11), (0, 8, 98), (0, 8, 34), (0, 9, 165), (0, 8, 2), (0, 8, 130), (0, 8, 66), (0, 9, 229),
                (16, 7, 7), (0, 8, 90), (0, 8, 26), (0, 9, 149), (20, 7, 67), (0, 8, 122), (0, 8, 58), (0, 9, 213),
                (18, 7, 19), (0, 8, 106), (0, 8, 42), (0, 9, 181), (0, 8, 10), (0, 8, 138), (0, 8, 74), (0, 9, 245),
                (16, 7, 5), (0, 8, 86), (0, 8, 22), (64, 8, 0), (19, 7, 51), (0, 8, 118), (0, 8, 54), (0, 9, 205),
                (17, 7, 15), (0, 8, 102), (0, 8, 38), (0, 9, 173), (0, 8, 6), (0, 8, 134), (0, 8, 70), (0, 9, 237),
                (16, 7, 9), (0, 8, 94), (0, 8, 30), (0, 9, 157), (20, 7, 99), (0, 8, 126), (0, 8, 62), (0, 9, 221),
                (18, 7, 27), (0, 8, 110), (0, 8, 46), (0, 9, 189), (0, 8, 14), (0, 8, 142), (0, 8, 78), (0, 9, 253),
                (96, 7, 0), (0, 8, 81), (0, 8, 17), (21, 8, 131), (18, 7, 31), (0, 8, 113), (0, 8, 49), (0, 9, 195),
                (16, 7, 10), (0, 8, 97), (0, 8, 33), (0, 9, 163), (0, 8, 1), (0, 8, 129), (0, 8, 65), (0, 9, 227),
                (16, 7, 6), (0, 8, 89), (0, 8, 25), (0, 9, 147), (19, 7, 59), (0, 8, 121), (0, 8, 57), (0, 9, 211),
                (17, 7, 17), (0, 8, 105), (0, 8, 41), (0, 9, 179), (0, 8, 9), (0, 8, 137), (0, 8, 73), (0, 9, 243),
                (16, 7, 4), (0, 8, 85), (0, 8, 21), (16, 8, 258), (19, 7, 43), (0, 8, 117), (0, 8, 53), (0, 9, 203),
                (17, 7, 13), (0, 8, 101), (0, 8, 37), (0, 9, 171), (0, 8, 5), (0, 8, 133), (0, 8, 69), (0, 9, 235),
                (16, 7, 8), (0, 8, 93), (0, 8, 29), (0, 9, 155), (20, 7, 83), (0, 8, 125), (0, 8, 61), (0, 9, 219),
                (18, 7, 23), (0, 8, 109), (0, 8, 45), (0, 9, 187), (0, 8, 13), (0, 8, 141), (0, 8, 77), (0, 9, 251),
                (16, 7, 3), (0, 8, 83), (0, 8, 19), (21, 8, 195), (19, 7, 35), (0, 8, 115), (0, 8, 51), (0, 9, 199),
                (17, 7, 11), (0, 8, 99), (0, 8, 35), (0, 9, 167), (0, 8, 3), (0, 8, 131), (0, 8, 67), (0, 9, 231),
                (16, 7, 7), (0, 8, 91), (0, 8, 27), (0, 9, 151), (20, 7, 67), (0, 8, 123), (0, 8, 59), (0, 9, 215),
                (18, 7, 19), (0, 8, 107), (0, 8, 43), (0, 9, 183), (0, 8, 11), (0, 8, 139), (0, 8, 75), (0, 9, 247),
                (16, 7, 5), (0, 8, 87), (0, 8, 23), (64, 8, 0), (19, 7, 51), (0, 8, 119), (0, 8, 55), (0, 9, 207),
                (17, 7, 15), (0, 8, 103), (0, 8, 39), (0, 9, 175), (0, 8, 7), (0, 8, 135), (0, 8, 71), (0, 9, 239),
                (16, 7, 9), (0, 8, 95), (0, 8, 31), (0, 9, 159), (20, 7, 99), (0, 8, 127), (0, 8, 63), (0, 9, 223),
                (18, 7, 27), (0, 8, 111), (0, 8, 47), (0, 9, 191), (0, 8, 15), (0, 8, 143), (0, 8, 79), (0, 9, 255),
            ];
            for (i, &(op, bits, val)) in (0..).zip(&ROWS) {
                self.memory.set(self.fixedtables_lenfix.at(i).op(), op);
                self.memory.set(self.fixedtables_lenfix.at(i).bits(), bits);
                self.memory.set(self.fixedtables_lenfix.at(i).val(), val);
            }
        }
        {
            static ROWS: [(u8, u8, u16); 32] = [
                (16, 5, 1), (23, 5, 257), (19, 5, 17), (27, 5, 4097), (17, 5, 5), (25, 5, 1025), (21, 5, 65),
                (29, 5, 16385), (16, 5, 3), (24, 5, 513), (20, 5, 33), (28, 5, 8193), (18, 5, 9), (26, 5, 2049),
                (22, 5, 129), (64, 5, 0), (16, 5, 2), (23, 5, 385), (19, 5, 25), (27, 5, 6145), (17, 5, 7),
                (25, 5, 1537), (21, 5, 97), (29, 5, 24577), (16, 5, 4), (24, 5, 769), (20, 5, 49), (28, 5, 12289),
                (18, 5, 13), (26, 5, 3073), (22, 5, 193), (64, 5, 0),
            ];
            for (i, &(op, bits, val)) in (0..).zip(&ROWS) {
                self.memory.set(self.fixedtables_distfix.at(i).op(), op);
                self.memory.set(self.fixedtables_distfix.at(i).bits(), bits);
                self.memory.set(self.fixedtables_distfix.at(i).val(), val);
            }
        }
        {
            static ROWS: [u16; 19] = [
                16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.inflate_order.at(i), value);
            }
        }
        {
            static ROWS: [u16; 29] = [
                3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163,
                195, 227, 258,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.inflate_table_lbase.at(i), value);
            }
        }
        {
            static ROWS: [u16; 31] = [
                16, 16, 16, 16, 16, 16, 16, 16, 17, 17, 17, 17, 18, 18, 18, 18, 19, 19, 19, 19, 20, 20, 20, 20, 21,
                21, 21, 21, 16, 194, 65,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.inflate_table_lext.at(i), value);
            }
        }
        {
            static ROWS: [u16; 30] = [
                1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049,
                3073, 4097, 6145, 8193, 12289, 16385, 24577,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.inflate_table_dbase.at(i), value);
            }
        }
        {
            static ROWS: [u16; 32] = [
                16, 16, 16, 16, 17, 17, 18, 18, 19, 19, 20, 20, 21, 21, 22, 22, 23, 23, 24, 24, 25, 25, 26, 26, 27,
                27, 28, 28, 29, 29, 64, 64,
            ];
            for (i, &value) in (0..).zip(&ROWS) {
                self.memory.set(self.inflate_table_dext.at(i), value);
            }
        }
        self.memory.set(self.md5_process_w, 1);
        self.memory.set(self.md5_finish_pad.at(0), 128);
    }
}
