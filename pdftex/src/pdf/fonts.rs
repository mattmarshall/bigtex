//! Fonts in PDF, and virtual fonts.
//!
//! Methods of [`Tex`]:
//!
//! - [`adjust_interword_glue`](crate::Tex::adjust_interword_glue): Adjust the interword glue `g` after a character `p`.
//! - [`get_auto_kern`](crate::Tex::get_auto_kern): Return a pointer to an auto kern node, or `null`.
//! - [`expand_font_name`](crate::Tex::expand_font_name)
//! - [`auto_expand_font`](crate::Tex::auto_expand_font): Creates an expanded font from the base font; doesn’t load expanded tfm at all.
//! - [`load_expand_font`](crate::Tex::load_expand_font): Loads font `f` expanded by `e` thousandths into font memory; `e` is nonzero and is a multiple of `pdf_font_step[f]`.
//! - [`get_expand_font`](crate::Tex::get_expand_font): Look up and create if not found an expanded version of `f`; `f` is an expandable font; `e` is nonzero and is a multiple of `pdf_font_step[f]`.
//! - [`expand_font`](crate::Tex::expand_font): Looks up for font `f` expanded by `e` thousandths, `e` is an arbitrary value between max stretch and max shrink of `f`; if not found then creates it.
//! - [`set_expand_params`](crate::Tex::set_expand_params): Expand a font with given parameters.
//! - [`vf_expand_local_fonts`](crate::Tex::vf_expand_local_fonts)
//! - [`read_expand_font`](crate::Tex::read_expand_font): Read font expansion spec and load expanded font.
//! - [`letter_space_font`](crate::Tex::letter_space_font): We implement robust letter spacing using virtual font.
//! - [`new_letterspaced_font`](crate::Tex::new_letterspaced_font): Letter-space a font by creating a virtual font.
//! - [`make_font_copy`](crate::Tex::make_font_copy): Make a font copy for further use with font expansion.
//! - [`vf_read_signed`](crate::Tex::vf_read_signed): Read `k` bytes as an signed integer from `VF` file.
//! - [`vf_read_unsigned`](crate::Tex::vf_read_unsigned): Read `k` bytes as an unsigned integer from `VF` file.
//! - [`vf_local_font_warning`](crate::Tex::vf_local_font_warning): Print a warning message if an error occurs during processing local fonts in `VF` file.
//! - [`vf_def_font`](crate::Tex::vf_def_font): Process a local font in `VF` file.
//! - [`do_vf`](crate::Tex::do_vf): Process `VF` file with font internal number `f`.
//! - [`pdf_check_vf_cur_val`](crate::Tex::pdf_check_vf_cur_val)
//! - [`auto_expand_vf`](crate::Tex::auto_expand_vf): Check for a virtual auto-expanded font.
//! - [`packet_read_signed`](crate::Tex::packet_read_signed): Read `k` bytes as a signed integer from character packet.
//! - [`packet_read_unsigned`](crate::Tex::packet_read_unsigned): Read `k` bytes as an unsigned integer from character packet.
//! - [`packet_scaled`](crate::Tex::packet_scaled): Get `k` bytes from packet as scaled.
//! - [`do_vf_packet`](crate::Tex::do_vf_packet): Typeset the `DVI` commands in the character packet for character `c` in current font `f`.
//!
//! # Font processing
//!
//! Part 32e of the book, §710 to §733.
//!
//! ## §710
//!
//! As pdfTeX should also act as a back-end driver,
//! it needs to support virtual fonts too. Information about virtual fonts can be
//! found in the source of some `DVI`-related programs.
//!
//! Whenever we want to write out a character in a font to PDF output, we
//! should check whether the used font is a new (has not been used yet),
//! virtual or real font. The array [`pdf_font_type`] holds a flag of each used
//! font. After initialization the flag of each font is set to [`new_font_type`].
//! The first time a character of a font is written out, pdfTeX looks for
//! the corresponding virtual font. If the corresponding virtual font exists, then
//! the font type is set to [`virtual_font_type`]; otherwise it will be set to
//! [`real_font_type`]. `subst_font_type` indicates fonts that have been substituted
//! during adjusting spacing. Such fonts are linked via the [`pdf_font_elink`] array.
//!
//! ## §714
//!
//! We need to hold information about used characters in each font for partial
//! downloading.
//!
//! ## §717
//!
//! Here we implement reading information from `VF` file.
//!
//! ## §728
//!
//! The [`do_vf_packet`] procedure is called in order to interpret the
//! character packet for a virtual character. Such a packet may contain the
//! instruction to typeset a character from the same or an other virtual
//! font; in such cases [`do_vf_packet`] calls itself recursively. The
//! recursion level, i.e., the number of times this has happened, is kept
//! in the global variable [`vf_cur_s`] and should not exceed [`vf_max_recursion`].
//!
//! ## §733
//!
//! The following code typesets a character to PDF output.
//!
//! [`do_vf_packet`]: crate::Tex::do_vf_packet
//! [`new_font_type`]: crate::pdf::fonts::NEW_FONT_TYPE
//! [`pdf_font_elink`]: field@crate::pdf::fonts::PdfFonts::pdf_font_elink
//! [`pdf_font_type`]: field@crate::pdf::fonts::PdfFonts::pdf_font_type
//! [`real_font_type`]: crate::pdf::fonts::REAL_FONT_TYPE
//! [`vf_cur_s`]: field@crate::pdf::fonts::PdfFonts::vf_cur_s
//! [`vf_max_recursion`]: crate::pdf::fonts::VF_MAX_RECURSION
//! [`virtual_font_type`]: crate::pdf::fonts::VIRTUAL_FONT_TYPE

use crate::Tex;
use crate::config::{FONT_BASE, FONT_MAX, FONT_MEM_SIZE, POOL_SIZE};
use crate::system::External;
use crate::strings::{PoolPointer, StrNumber, StringPool};
use crate::arith::{Arithmetic, Scaled};
use crate::print::{NEW_STRING, Printer, Selector};
use crate::errors::Exit;
use crate::memory::Pointer;
use crate::memory::word::{FourQuarters, MIN_QUARTERWORD, MemoryWord};
use crate::memory::nodes::{AUTO_KERN, GLUE_NODE, KERN_NODE, LIGATURE_NODE};
use crate::commands::{SET_FONT, SPACER};
use crate::equivalents::{ACTIVE_BASE, Equivalents, FONT_ID_BASE, HASH_BASE, NULL_CS, SINGLE_BASE};
use crate::input::files::b_close;
use crate::fonts::{
    EXT_TAG, Fonts, InternalFontNumber, LIG_TAG, LIST_TAG, QUAD_CODE, store_scaled_f,
};
use crate::dvi::*;
use crate::pdf::PdfMemory;
use crate::pdf::output::fix_int;
use pascal_rt::{PascalFile, Zero, boxed, index, take, zero};

/// `VF` files shouldn’t recurse beyond this level.
///
/// §728
pub const VF_MAX_RECURSION: i32 = 10;

/// `DVI` files shouldn’t [`push`] beyond this depth.
///
/// §728
///
/// [`push`]: crate::dvi::PUSH
pub const VF_STACK_SIZE: i32 = 100;

/// `VF` command for general character packet.
///
/// §717
pub const LONG_CHAR: i32 = 242;

/// New font (has not been used yet).
///
/// §710
pub const NEW_FONT_TYPE: i32 = 0;

/// Typeset a character.
///
/// §717
pub const PUT1: i32 = 133;

/// Real font.
///
/// §710
pub const REAL_FONT_TYPE: i32 = 2;

/// Identifies `VF` files.
///
/// §717
pub const VF_ID: i32 = 202;

/// Max length of character packet in `VF` file.
///
/// §717
pub const VF_MAX_PACKET_LENGTH: i32 = 10000;

/// Virtual font.
///
/// §710
pub const VIRTUAL_FONT_TYPE: i32 = 1;

/// An index into the stack.
///
/// §729
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VfStackIndex(pub i32);

index!(VfStackIndex);

/// §729
#[derive(Clone, Copy)]
pub struct VfStackRecord {
    pub stack_h: Scaled,
    pub stack_v: Scaled,
    pub stack_w: Scaled,
    pub stack_x: Scaled,
    pub stack_y: Scaled,
    pub stack_z: Scaled,
}

impl Zero for VfStackRecord {
    fn zero() -> Self {
        VfStackRecord {
            stack_h: Scaled(0),
            stack_v: Scaled(0),
            stack_w: Scaled(0),
            stack_x: Scaled(0),
            stack_y: Scaled(0),
            stack_z: Scaled(0),
        }
    }
}

/// Fonts in PDF, and virtual fonts.
pub struct PdfFonts {
    /// Link to base font (used for expanded fonts only).
    ///
    /// §828
    pub pdf_font_blink: Box<[u16]>,
    /// Link to expanded fonts (used for base fonts only).
    ///
    /// §828
    pub pdf_font_elink: Box<[u16]>,
    /// Has font a real space char?
    ///
    /// §828
    pub pdf_font_has_space_char: Box<[bool]>,
    /// Link to font expanded by stretch limi.
    ///
    /// §828
    pub pdf_font_stretch: Box<[i32]>,
    /// Link to font expanded by shrink limit.
    ///
    /// §828
    pub pdf_font_shrink: Box<[i32]>,
    /// Amount of one step of expansion.
    ///
    /// §828
    pub pdf_font_step: Box<[i32]>,
    /// Expansion ratio of a particular font.
    ///
    /// §828
    pub pdf_font_expand_ratio: Box<[i32]>,
    /// This font is auto-expanded?
    ///
    /// §828
    pub pdf_font_auto_expand: Box<[bool]>,
    /// Base of left-protruding factor.
    ///
    /// §828
    pub pdf_font_lp_base: Box<[i32]>,
    /// Base of right-protruding factor.
    ///
    /// §828
    pub pdf_font_rp_base: Box<[i32]>,
    /// Base of font expansion factor.
    ///
    /// §828
    pub pdf_font_ef_base: Box<[i32]>,
    /// Base of kern before space.
    ///
    /// §828
    pub pdf_font_kn_bs_base: Box<[i32]>,
    /// Base of stretch before space.
    ///
    /// §828
    pub pdf_font_st_bs_base: Box<[i32]>,
    /// Base of shrink before space.
    ///
    /// §828
    pub pdf_font_sh_bs_base: Box<[i32]>,
    /// Base of kern before character.
    ///
    /// §828
    pub pdf_font_kn_bc_base: Box<[i32]>,
    /// Base of kern after character.
    ///
    /// §828
    pub pdf_font_kn_ac_base: Box<[i32]>,
    /// The type of font.
    ///
    /// §711
    pub pdf_font_type: Box<[u8]>,
    /// Pointer to additional attributes.
    ///
    /// §711
    pub pdf_font_attr: Box<[StrNumber]>,
    /// Disable generating ToUnicode for this font?
    ///
    /// §711
    pub pdf_font_nobuiltin_tounicode: Box<[bool]>,
    /// To mark used chars.
    ///
    /// §715
    pub pdf_char_used: Box<[[u8; 32]]>,
    /// Used size of font in PDF file.
    ///
    /// §715
    pub pdf_font_size: Box<[Scaled]>,
    /// Mapping between internal font number in TeX and font name defined in resources in PDF file.
    ///
    /// §715
    pub pdf_font_num: Box<[i32]>,
    /// Pointer into AVL tree of font mappings.
    ///
    /// §715
    pub pdf_font_map: Box<[i32]>,
    /// List of used fonts in current page.
    ///
    /// §715
    pub pdf_font_list: Pointer,
    /// Global prefix of resources name.
    ///
    /// §715
    pub pdf_resname_prefix: StrNumber,
    /// The number of the most recently string created by [`tokens_to_string`].
    ///
    /// §715
    ///
    /// [`tokens_to_string`]: crate::Tex::tokens_to_string
    pub last_tokens_string: StrNumber,
    /// Base addresses of character packets from virtual fonts.
    ///
    /// §717
    pub vf_packet_base: Box<[i32]>,
    /// Default font in a `VF` file.
    ///
    /// §717
    pub vf_default_font: Box<[u16]>,
    /// Number of local fonts in a `VF` file.
    ///
    /// §717
    pub vf_local_font_num: Box<[u16]>,
    /// Length of the current packet.
    ///
    /// §717
    pub vf_packet_length: i32,
    /// §717
    pub vf_file: PascalFile<u8>,
    /// The local fonts counter.
    ///
    /// §717
    pub vf_nf: InternalFontNumber,
    /// External font numbers.
    ///
    /// §717
    pub vf_e_fnts: Box<[i32]>,
    /// Corresponding internal font numbers.
    ///
    /// §717
    pub vf_i_fnts: Box<[u16]>,
    /// Accumulator.
    ///
    /// §717
    pub tmp_w: MemoryWord,
    /// Current recursion level.
    ///
    /// §730
    pub vf_cur_s: i32,
    /// §730
    pub vf_stack: Box<[VfStackRecord]>,
    /// Pointer into [`vf_stack`].
    ///
    /// §730
    ///
    /// [`vf_stack`]: field@crate::pdf::fonts::PdfFonts::vf_stack
    pub vf_stack_ptr: VfStackIndex,
}

impl Default for PdfFonts {
    fn default() -> Self {
        PdfFonts {
            pdf_font_blink: zero(),
            pdf_font_elink: zero(),
            pdf_font_has_space_char: zero(),
            pdf_font_stretch: zero(),
            pdf_font_shrink: zero(),
            pdf_font_step: zero(),
            pdf_font_expand_ratio: zero(),
            pdf_font_auto_expand: zero(),
            pdf_font_lp_base: zero(),
            pdf_font_rp_base: zero(),
            pdf_font_ef_base: zero(),
            pdf_font_kn_bs_base: zero(),
            pdf_font_st_bs_base: zero(),
            pdf_font_sh_bs_base: zero(),
            pdf_font_kn_bc_base: zero(),
            pdf_font_kn_ac_base: zero(),
            pdf_font_type: zero(),
            pdf_font_attr: zero(),
            pdf_font_nobuiltin_tounicode: zero(),
            pdf_char_used: zero(),
            pdf_font_size: zero(),
            pdf_font_num: zero(),
            pdf_font_map: zero(),
            pdf_font_list: Pointer(0),
            pdf_resname_prefix: StrNumber(0),
            last_tokens_string: StrNumber(0),
            vf_packet_base: zero(),
            vf_default_font: zero(),
            vf_local_font_num: zero(),
            vf_packet_length: 0,
            vf_file: zero(),
            vf_nf: InternalFontNumber(0),
            vf_e_fnts: zero(),
            vf_i_fnts: zero(),
            tmp_w: zero(),
            vf_cur_s: 0,
            vf_stack: boxed(101),
            vf_stack_ptr: VfStackIndex(0),
        }
    }
}

impl Fonts {
    /// Here come some subroutines to deal with expanded fonts for HZ-algorithm.
    ///
    /// §712
    pub fn set_tag_code(&mut self, mut f: InternalFontNumber, mut c: i32, mut i: i32) {
        let mut fixedi: i32 = 0;
        if self.font_bc[f.index()] as i32 <= c && c <= self.font_ec[f.index()] as i32
            && self.font_info[(self.char_base[f.index()] + c) as usize].qqqq_b0()
                > MIN_QUARTERWORD
        {
            fixedi = (fix_int(i, -7, 0)).abs();
            if fixedi >= 4 {
                if self.font_info[(self.char_base[f.index()] + c) as usize].qqqq_b2() % 4
                    == EXT_TAG
                {
                    self.font_info[(self.char_base[f.index()] + c) as usize]
                        .set_qqqq_b2(
                            self
                                .font_info[(self.char_base[f.index()] + c) as usize]
                                .qqqq_b2() - EXT_TAG,
                        );
                }
                fixedi -= 4;
            }
            if fixedi >= 2 {
                if self.font_info[(self.char_base[f.index()] + c) as usize].qqqq_b2() % 4
                    == LIST_TAG
                {
                    self.font_info[(self.char_base[f.index()] + c) as usize]
                        .set_qqqq_b2(
                            self
                                .font_info[(self.char_base[f.index()] + c) as usize]
                                .qqqq_b2() - LIST_TAG,
                        );
                }
                fixedi -= 2;
            }
            if fixedi >= 1 {
                if self.font_info[(self.char_base[f.index()] + c) as usize].qqqq_b2() % 4
                    == LIG_TAG
                {
                    self.font_info[(self.char_base[f.index()] + c) as usize]
                        .set_qqqq_b2(
                            self
                                .font_info[(self.char_base[f.index()] + c) as usize]
                                .qqqq_b2() - LIG_TAG,
                        );
                }
            }
        }
    }

    /// §712
    pub fn set_no_ligatures(&mut self, mut f: InternalFontNumber) {
        let mut c: i32 = 0;
        for i0 in self.font_bc[f.index()] as i32..=self.font_ec[f.index()] as i32 {
            c = i0;
            if self.font_info[(self.char_base[f.index()] + c) as usize].qqqq_b0()
                > MIN_QUARTERWORD
            {
                if self.font_info[(self.char_base[f.index()] + c) as usize].qqqq_b2() % 4
                    == LIG_TAG
                {
                    self.font_info[(self.char_base[f.index()] + c) as usize]
                        .set_qqqq_b2(
                            self
                                .font_info[(self.char_base[f.index()] + c) as usize]
                                .qqqq_b2() - LIG_TAG,
                        );
                }
            }
        }
    }

    /// Looks up for a TFM with name `s` loaded at `fs` size; if found then flushes `s`.
    ///
    /// §712
    pub fn tfm_lookup(
        &mut self,
        mut s: StrNumber,
        mut fs: Scaled,
        strings: &mut StringPool,
    ) -> InternalFontNumber {
        let mut ret: InternalFontNumber = InternalFontNumber(0);
        let mut k: InternalFontNumber = InternalFontNumber(0);
        if fs != 0 {
            for i0 in 1..=self.font_ptr.0 {
                k = InternalFontNumber(i0);
                if self.font_area[k.index()] != 1065
                    && strings.str_eq_str(self.font_name[k.index()], s)
                    && self.font_size[k.index()] == fs
                {
                    strings.flush_str(s);
                    ret = k;
                    return ret;
                }
            }
        } else {
            for i1 in 1..=self.font_ptr.0 {
                k = InternalFontNumber(i1);
                if self.font_area[k.index()] != 1065
                    && strings.str_eq_str(self.font_name[k.index()], s)
                {
                    strings.flush_str(s);
                    ret = k;
                    return ret;
                }
            }
        };
        ret = InternalFontNumber(FONT_BASE);
        ret
    }
}

impl PdfFonts {
    /// §717
    pub fn tmp_b0(&self) -> i32 {
        self.tmp_w.qqqq_b0()
    }

    /// §717
    pub fn set_tmp_b0(&mut self, v: i32) {
        self.tmp_w.set_qqqq_b0(v);
    }

    /// §717
    pub fn tmp_b1(&self) -> i32 {
        self.tmp_w.qqqq_b1()
    }

    /// §717
    pub fn set_tmp_b1(&mut self, v: i32) {
        self.tmp_w.set_qqqq_b1(v);
    }

    /// §717
    pub fn tmp_b2(&self) -> i32 {
        self.tmp_w.qqqq_b2()
    }

    /// §717
    pub fn set_tmp_b2(&mut self, v: i32) {
        self.tmp_w.set_qqqq_b2(v);
    }

    /// §717
    pub fn tmp_b3(&self) -> i32 {
        self.tmp_w.qqqq_b3()
    }

    /// §717
    pub fn set_tmp_b3(&mut self, v: i32) {
        self.tmp_w.set_qqqq_b3(v);
    }

    /// §717
    pub fn tmp_int(&self) -> i32 {
        self.tmp_w.int()
    }

    /// §717
    pub fn set_tmp_int(&mut self, v: i32) {
        self.tmp_w.set_int(v);
    }

    /// §712
    pub fn set_lp_code(
        &mut self,
        mut f: InternalFontNumber,
        mut c: Pointer,
        mut i: i32,
        pdf_memory: &mut PdfMemory,
    ) -> Result<(), Exit> {
        if self.pdf_font_lp_base[f.index()] == 0 {
            self.pdf_font_lp_base[f.index()] = pdf_memory.init_font_base(0)?;
        }
        pdf_memory.pdf_mem[(self.pdf_font_lp_base[f.index()] + c).index()] = fix_int(
            i,
            -1000,
            1000,
        );
        Ok(())
    }

    /// §712
    pub fn set_rp_code(
        &mut self,
        mut f: InternalFontNumber,
        mut c: Pointer,
        mut i: i32,
        pdf_memory: &mut PdfMemory,
    ) -> Result<(), Exit> {
        if self.pdf_font_rp_base[f.index()] == 0 {
            self.pdf_font_rp_base[f.index()] = pdf_memory.init_font_base(0)?;
        }
        pdf_memory.pdf_mem[(self.pdf_font_rp_base[f.index()] + c).index()] = fix_int(
            i,
            -1000,
            1000,
        );
        Ok(())
    }

    /// §712
    pub fn set_ef_code(
        &mut self,
        mut f: InternalFontNumber,
        mut c: Pointer,
        mut i: i32,
        pdf_memory: &mut PdfMemory,
    ) -> Result<(), Exit> {
        if self.pdf_font_ef_base[f.index()] == 0 {
            self.pdf_font_ef_base[f.index()] = pdf_memory.init_font_base(1000)?;
        }
        pdf_memory.pdf_mem[(self.pdf_font_ef_base[f.index()] + c).index()] = fix_int(
            i,
            0,
            1000,
        );
        Ok(())
    }

    /// §712
    pub fn set_kn_bs_code(
        &mut self,
        mut f: InternalFontNumber,
        mut c: Pointer,
        mut i: i32,
        pdf_memory: &mut PdfMemory,
    ) -> Result<(), Exit> {
        if self.pdf_font_kn_bs_base[f.index()] == 0 {
            self.pdf_font_kn_bs_base[f.index()] = pdf_memory.init_font_base(0)?;
        }
        pdf_memory.pdf_mem[(self.pdf_font_kn_bs_base[f.index()] + c).index()] = fix_int(
            i,
            -1000,
            1000,
        );
        Ok(())
    }

    /// §712
    pub fn set_st_bs_code(
        &mut self,
        mut f: InternalFontNumber,
        mut c: Pointer,
        mut i: i32,
        pdf_memory: &mut PdfMemory,
    ) -> Result<(), Exit> {
        if self.pdf_font_st_bs_base[f.index()] == 0 {
            self.pdf_font_st_bs_base[f.index()] = pdf_memory.init_font_base(0)?;
        }
        pdf_memory.pdf_mem[(self.pdf_font_st_bs_base[f.index()] + c).index()] = fix_int(
            i,
            -1000,
            1000,
        );
        Ok(())
    }

    /// §712
    pub fn set_sh_bs_code(
        &mut self,
        mut f: InternalFontNumber,
        mut c: Pointer,
        mut i: i32,
        pdf_memory: &mut PdfMemory,
    ) -> Result<(), Exit> {
        if self.pdf_font_sh_bs_base[f.index()] == 0 {
            self.pdf_font_sh_bs_base[f.index()] = pdf_memory.init_font_base(0)?;
        }
        pdf_memory.pdf_mem[(self.pdf_font_sh_bs_base[f.index()] + c).index()] = fix_int(
            i,
            -1000,
            1000,
        );
        Ok(())
    }

    /// §712
    pub fn set_kn_bc_code(
        &mut self,
        mut f: InternalFontNumber,
        mut c: Pointer,
        mut i: i32,
        pdf_memory: &mut PdfMemory,
    ) -> Result<(), Exit> {
        if self.pdf_font_kn_bc_base[f.index()] == 0 {
            self.pdf_font_kn_bc_base[f.index()] = pdf_memory.init_font_base(0)?;
        }
        pdf_memory.pdf_mem[(self.pdf_font_kn_bc_base[f.index()] + c).index()] = fix_int(
            i,
            -1000,
            1000,
        );
        Ok(())
    }

    /// §712
    pub fn set_kn_ac_code(
        &mut self,
        mut f: InternalFontNumber,
        mut c: Pointer,
        mut i: i32,
        pdf_memory: &mut PdfMemory,
    ) -> Result<(), Exit> {
        if self.pdf_font_kn_ac_base[f.index()] == 0 {
            self.pdf_font_kn_ac_base[f.index()] = pdf_memory.init_font_base(0)?;
        }
        pdf_memory.pdf_mem[(self.pdf_font_kn_ac_base[f.index()] + c).index()] = fix_int(
            i,
            -1000,
            1000,
        );
        Ok(())
    }

    /// Set expansion-related parameters for an expanded font `k`, based on the base font `f` and the expansion amount `e`.
    ///
    /// §712
    pub fn copy_expand_params(
        &mut self,
        mut k: InternalFontNumber,
        mut f: InternalFontNumber,
        mut e: i32,
        pdf_memory: &mut PdfMemory,
    ) -> Result<(), Exit> {
        if self.pdf_font_rp_base[f.index()] == 0 {
            self.pdf_font_rp_base[f.index()] = pdf_memory.init_font_base(0)?;
        }
        if self.pdf_font_lp_base[f.index()] == 0 {
            self.pdf_font_lp_base[f.index()] = pdf_memory.init_font_base(0)?;
        }
        if self.pdf_font_ef_base[f.index()] == 0 {
            self.pdf_font_ef_base[f.index()] = pdf_memory.init_font_base(1000)?;
        }
        self.pdf_font_expand_ratio[k.index()] = e;
        self.pdf_font_step[k.index()] = self.pdf_font_step[f.index()];
        self.pdf_font_auto_expand[k.index()] = self.pdf_font_auto_expand[f.index()];
        self.pdf_font_blink[k.index()] = f.0 as u16;
        self.pdf_font_lp_base[k.index()] = self.pdf_font_lp_base[f.index()];
        self.pdf_font_rp_base[k.index()] = self.pdf_font_rp_base[f.index()];
        self.pdf_font_ef_base[k.index()] = self.pdf_font_ef_base[f.index()];
        if self.pdf_font_kn_bs_base[f.index()] == 0 {
            self.pdf_font_kn_bs_base[f.index()] = pdf_memory.init_font_base(0)?;
        }
        if self.pdf_font_st_bs_base[f.index()] == 0 {
            self.pdf_font_st_bs_base[f.index()] = pdf_memory.init_font_base(0)?;
        }
        if self.pdf_font_sh_bs_base[f.index()] == 0 {
            self.pdf_font_sh_bs_base[f.index()] = pdf_memory.init_font_base(0)?;
        }
        if self.pdf_font_kn_bc_base[f.index()] == 0 {
            self.pdf_font_kn_bc_base[f.index()] = pdf_memory.init_font_base(0)?;
        }
        if self.pdf_font_kn_ac_base[f.index()] == 0 {
            self.pdf_font_kn_ac_base[f.index()] = pdf_memory.init_font_base(0)?;
        }
        self.pdf_font_kn_bs_base[k.index()] = self.pdf_font_kn_bs_base[f.index()];
        self.pdf_font_st_bs_base[k.index()] = self.pdf_font_st_bs_base[f.index()];
        self.pdf_font_sh_bs_base[k.index()] = self.pdf_font_sh_bs_base[f.index()];
        self.pdf_font_kn_bc_base[k.index()] = self.pdf_font_kn_bc_base[f.index()];
        self.pdf_font_kn_ac_base[k.index()] = self.pdf_font_kn_ac_base[f.index()];
        Ok(())
    }

    /// Return the multiple of `pdf_font_step[f]` that is nearest to `e`.
    ///
    /// §712
    pub fn fix_expand_value(
        &mut self,
        mut f: InternalFontNumber,
        mut e: i32,
        arith: &mut Arithmetic,
    ) -> i32 {
        let mut ret: i32 = 0;
        let mut step: i32 = 0;
        let mut max_expand: i32 = 0;
        let mut neg: bool = false;
        ret = 0;
        if e == 0 {
            return ret;
        }
        if e < 0 {
            e = -e;
            neg = true;
            max_expand = -self
                .pdf_font_expand_ratio[self.pdf_font_shrink[f.index()] as usize];
        } else {
            neg = false;
            max_expand = self
                .pdf_font_expand_ratio[self.pdf_font_stretch[f.index()] as usize];
        };
        if e > max_expand {
            e = max_expand;
        } else {
            step = self.pdf_font_step[f.index()];
            if e % step > 0 {
                e = (step * arith.round_xn_over_d(Scaled(e), 1, step)).0;
            }
        };
        if neg {
            e = -e;
        }
        ret = e;
        ret
    }

    /// §713
    pub fn is_letterspaced_font(
        &mut self,
        mut f: InternalFontNumber,
        fonts: &mut Fonts,
        strings: &mut StringPool,
    ) -> bool {
        let mut ret: bool = false;
        let mut i: PoolPointer = PoolPointer(0);
        let mut j: PoolPointer = PoolPointer(0);
        ret = false;
        if self.pdf_font_type[f.index()] as i32 != VIRTUAL_FONT_TYPE {
            return ret;
        }
        i = strings.str_start[(fonts.font_name[f.index()] + 1).index()] - 1;
        j = strings.str_start[fonts.font_name[f.index()].index()];
        if strings.str_pool[(i - 1).index()] as i32 != (b'l') as i32
            || strings.str_pool[i.index()] as i32 != (b's') as i32
        {
            return ret;
        }
        i -= 2;
        'l30: while i >= j {
            if (strings.str_pool[i.index()] as i32) < (b'0') as i32
                || strings.str_pool[i.index()] as i32 > (b'9') as i32
            {
                break 'l30;
            }
            i -= 1;
        }
        if i < j {
            return ret;
        }
        if strings.str_pool[i.index()] as i32 != (b'+') as i32
            && strings.str_pool[i.index()] as i32 != (b'-') as i32
        {
            return ret;
        }
        ret = true;
        ret
    }

    /// Create a copy of `f` in the font mem.
    ///
    /// §713
    pub fn copy_font_info(
        &mut self,
        mut f: InternalFontNumber,
        fonts: &mut Fonts,
        strings: &mut StringPool,
    ) -> Result<InternalFontNumber, Exit> {
        let mut ret: InternalFontNumber = InternalFontNumber(0);
        let mut lf: i32 = 0;
        let mut bc: i32 = 0;
        let mut ec: i32 = 0;
        let mut i: i32 = 0;
        let mut k: InternalFontNumber = InternalFontNumber(0);
        if self.pdf_font_expand_ratio[f.index()] != 0
            || self.pdf_font_step[f.index()] != 0
        {
            return Err(Exit::PdfError(StrNumber(1086), StrNumber(1087)));
        }
        if self.is_letterspaced_font(f, fonts, strings) {
            return Err(Exit::PdfError(StrNumber(1086), StrNumber(1088)));
        }
        k = fonts.font_ptr + 1;
        fonts.font_ptr += 1;
        if fonts.font_ptr >= FONT_MAX {
            return Err(Exit::Overflow(StrNumber(1068), FONT_MAX));
        }
        fonts.font_name[k.index()] = fonts.font_name[f.index()];
        fonts.font_area[k.index()] = StrNumber(1065);
        fonts.hyphen_char[k.index()] = fonts.hyphen_char[f.index()];
        fonts.skew_char[k.index()] = fonts.skew_char[f.index()];
        fonts.font_bchar[k.index()] = fonts.font_bchar[f.index()] as i32 as u16;
        fonts.font_false_bchar[k.index()] = fonts.font_false_bchar[f.index()] as i32
            as u16;
        fonts.font_bc[k.index()] = fonts.font_bc[f.index()] as i32 as u8;
        fonts.font_ec[k.index()] = fonts.font_ec[f.index()] as i32 as u8;
        fonts.font_size[k.index()] = fonts.font_size[f.index()];
        fonts.font_dsize[k.index()] = fonts.font_dsize[f.index()];
        fonts.font_params[k.index()] = fonts.font_params[f.index()];
        fonts.font_glue[k.index()] = fonts.font_glue[f.index()];
        fonts.bchar_label[k.index()] = fonts.bchar_label[f.index()];
        bc = fonts.font_bc[f.index()] as i32;
        ec = fonts.font_ec[f.index()] as i32;
        fonts.char_base[k.index()] = fonts.fmem_ptr - bc;
        fonts.width_base[k.index()] = fonts.char_base[k.index()] + ec + 1;
        fonts.height_base[k.index()] = fonts.width_base[k.index()]
            + (fonts.height_base[f.index()] - fonts.width_base[f.index()]);
        fonts.depth_base[k.index()] = fonts.height_base[k.index()]
            + (fonts.depth_base[f.index()] - fonts.height_base[f.index()]);
        fonts.italic_base[k.index()] = fonts.depth_base[k.index()]
            + (fonts.italic_base[f.index()] - fonts.depth_base[f.index()]);
        fonts.lig_kern_base[k.index()] = fonts.italic_base[k.index()]
            + (fonts.lig_kern_base[f.index()] - fonts.italic_base[f.index()]);
        fonts.kern_base[k.index()] = fonts.lig_kern_base[k.index()]
            + (fonts.kern_base[f.index()] - fonts.lig_kern_base[f.index()]);
        fonts.exten_base[k.index()] = fonts.kern_base[k.index()]
            + (fonts.exten_base[f.index()] - fonts.kern_base[f.index()]);
        fonts.param_base[k.index()] = fonts.exten_base[k.index()]
            + (fonts.param_base[f.index()] - fonts.exten_base[f.index()]);
        lf = fonts.param_base[f.index()] - fonts.char_base[f.index()]
            + fonts.font_params[f.index()] + 1;
        if fonts.fmem_ptr + lf >= FONT_MEM_SIZE {
            return Err(Exit::Overflow(StrNumber(1069), FONT_MEM_SIZE));
        }
        for i0 in 0..=lf - 1 {
            i = i0;
            fonts.font_info[(fonts.char_base[k.index()] + bc + i) as usize] = fonts
                .font_info[(fonts.char_base[f.index()] + bc + i) as usize];
        }
        fonts.fmem_ptr += lf;
        ret = k;
        Ok(ret)
    }

    /// Read a byte from [`vf_file`].
    ///
    /// §719
    ///
    /// [`vf_file`]: field@crate::pdf::fonts::PdfFonts::vf_file
    pub fn vf_byte(&mut self) -> Result<i32, Exit> {
        let mut ret: i32 = 0;
        let mut i: i32 = 0;
        if self.vf_file.eof() {
            return Err(Exit::PdfError(StrNumber(1090), StrNumber(1091)));
        }
        i = self.vf_file.cur as i32;
        self.vf_file.get();
        ret = i;
        Ok(ret)
    }
}

impl PdfMemory {
    /// §712
    pub fn init_font_base(&mut self, mut v: i32) -> Result<i32, Exit> {
        let mut ret: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        i = self.pdf_get_mem(256)?;
        for i0 in 0..=255 {
            j = i0;
            self.pdf_mem[(i + j) as usize] = v;
        }
        ret = i;
        Ok(ret)
    }
}

impl StringPool {
    /// The [`do_vf`] procedure attempts to read the `VF` file for a font, and sets
    /// [`pdf_font_type`] to [`real_font_type`] if the `VF` file could not be found
    /// or loaded, otherwise sets [`pdf_font_type`] to [`virtual_font_type`]. To
    /// process font definitions in virtual font we call [`vf_def_font`].
    ///
    /// §719
    ///
    /// [`do_vf`]: crate::Tex::do_vf
    /// [`pdf_font_type`]: field@crate::pdf::fonts::PdfFonts::pdf_font_type
    /// [`real_font_type`]: crate::pdf::fonts::REAL_FONT_TYPE
    /// [`vf_def_font`]: crate::Tex::vf_def_font
    /// [`virtual_font_type`]: crate::pdf::fonts::VIRTUAL_FONT_TYPE
    pub fn vf_error(
        &mut self,
        mut filename: StrNumber,
        mut msg: StrNumber,
        equivalents: &mut Equivalents,
        printer: &mut Printer,
    ) -> Result<(), Exit> {
        let mut old_setting: Selector = Selector(0);
        let mut s: StrNumber = StrNumber(0);
        if self.pool_ptr + self.length(filename) + 3 > POOL_SIZE {
            return Err(Exit::Overflow(StrNumber(259), POOL_SIZE - self.init_pool_ptr.0));
        }
        old_setting = printer.selector;
        printer.selector = NEW_STRING;
        printer.print(filename.0, equivalents, self);
        printer.print(1089, equivalents, self);
        s = self.make_string()?;
        printer.selector = old_setting;
        Err(Exit::PdfError(s, msg))
    }
}

/// # Fonts in PDF, and virtual fonts
///
/// See [`pdf::fonts`](crate::pdf::fonts).
impl Tex {
    /// Adjust the interword glue `g` after a character `p`.
    ///
    /// §712
    pub fn adjust_interword_glue(
        &mut self,
        mut p: Pointer,
        mut g: Pointer,
    ) -> Result<(), Exit> {
        let mut kn: Scaled = Scaled(0);
        let mut st: Scaled = Scaled(0);
        let mut sh: Scaled = Scaled(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut c: i32 = 0;
        let mut f: InternalFontNumber = InternalFontNumber(0);
        if !(!self.memory.is_char_node(g) && self.memory.type_(g) == GLUE_NODE) {
            self.pdf_warning(StrNumber(1066), StrNumber(1067), true, true);
            return Ok(());
        }
        c = 256;
        if self.memory.is_char_node(p) {
            c = self.memory.subtype(p);
            f = InternalFontNumber(self.memory.type_(p).0);
        } else if self.memory.type_(p) == LIGATURE_NODE {
            c = self.memory.subtype(p + 1);
            f = InternalFontNumber(self.memory.type_(p + 1).0);
        } else if self.memory.type_(p) == KERN_NODE
            && self.memory.subtype(p) == AUTO_KERN && self.modes.save_tail != 0
        {
            r = self.modes.save_tail;
            while self.memory.link(r) != 0 && self.memory.link(r) != p {
                r = self.memory.link(r);
            }
            if self.memory.link(r) == p {
                if self.memory.is_char_node(r) {
                    c = self.memory.subtype(r);
                    f = InternalFontNumber(self.memory.type_(r).0);
                } else if self.memory.type_(r) == LIGATURE_NODE {
                    c = self.memory.subtype(r + 1);
                    f = InternalFontNumber(self.memory.type_(r + 1).0);
                }
            }
        }
        if c == 256 {
            return Ok(());
        }
        kn = Scaled(self.pdf_fonts.get_kn_bs_code(f, c, &mut self.pdf_memory));
        st = Scaled(self.pdf_fonts.get_st_bs_code(f, c, &mut self.pdf_memory));
        sh = Scaled(self.pdf_fonts.get_sh_bs_code(f, c, &mut self.pdf_memory));
        if kn != 0 || st != 0 || sh != 0 {
            q = self.new_spec(self.memory.llink(g))?;
            self.memory.delete_glue_ref(self.memory.llink(g));
            let t0 = self.memory.width(q)
                + self
                    .arith
                    .round_xn_over_d(
                        Scaled(
                            self
                                .fonts
                                .font_info[(QUAD_CODE + self.fonts.param_base[f.index()])
                                    as usize]
                                .int(),
                        ),
                        kn.0,
                        1000,
                    );
            self.memory.set_width(q, t0);
            let t1 = self.memory.stretch(q)
                + self
                    .arith
                    .round_xn_over_d(
                        Scaled(
                            self
                                .fonts
                                .font_info[(QUAD_CODE + self.fonts.param_base[f.index()])
                                    as usize]
                                .int(),
                        ),
                        st.0,
                        1000,
                    );
            self.memory.set_stretch(q, t1);
            let t2 = self.memory.shrink(q)
                + self
                    .arith
                    .round_xn_over_d(
                        Scaled(
                            self
                                .fonts
                                .font_info[(QUAD_CODE + self.fonts.param_base[f.index()])
                                    as usize]
                                .int(),
                        ),
                        sh.0,
                        1000,
                    );
            self.memory.set_shrink(q, t2);
            self.memory.set_llink(g, q);
        }
        Ok(())
    }

    /// Return a pointer to an auto kern node, or `null`.
    ///
    /// §712
    pub fn get_auto_kern(
        &mut self,
        mut f: InternalFontNumber,
        mut l: i32,
        mut r: i32,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut tmp_w: Scaled = Scaled(0);
        let mut k: i32 = 0;
        let mut p: Pointer = Pointer(0);
        self.pdfassert(l >= 0 && r >= 0);
        ret = Pointer(0);
        if self.equivalents.pdf_append_kern() <= 0
            && self.equivalents.pdf_prepend_kern() <= 0
        {
            return Ok(ret);
        }
        tmp_w = Scaled(0);
        if self.equivalents.pdf_append_kern() > 0 && l < 256 {
            k = self.pdf_fonts.get_kn_ac_code(f, l, &mut self.pdf_memory);
            if k != 0 {
                tmp_w = self
                    .arith
                    .round_xn_over_d(
                        Scaled(
                            self
                                .fonts
                                .font_info[(QUAD_CODE + self.fonts.param_base[f.index()])
                                    as usize]
                                .int(),
                        ),
                        k,
                        1000,
                    );
            }
        }
        if self.equivalents.pdf_prepend_kern() > 0 && r < 256 {
            k = self.pdf_fonts.get_kn_bc_code(f, r, &mut self.pdf_memory);
            if k != 0 {
                tmp_w = tmp_w
                    + self
                        .arith
                        .round_xn_over_d(
                            Scaled(
                                self
                                    .fonts
                                    .font_info[(QUAD_CODE + self.fonts.param_base[f.index()])
                                        as usize]
                                    .int(),
                            ),
                            k,
                            1000,
                        );
            }
        }
        if tmp_w != 0 {
            p = self.new_kern(tmp_w)?;
            self.memory.set_subtype(p, AUTO_KERN);
            ret = p;
        }
        Ok(ret)
    }

    /// §712
    pub fn expand_font_name(
        &mut self,
        mut f: InternalFontNumber,
        mut e: i32,
    ) -> Result<StrNumber, Exit> {
        let mut ret: StrNumber = StrNumber(0);
        let mut old_setting: Selector = Selector(0);
        old_setting = self.printer.selector;
        self.printer.selector = NEW_STRING;
        self.printer
            .print(
                self.fonts.font_name[f.index()].0,
                &mut self.equivalents,
                &mut self.strings,
            );
        if e > 0 {
            self.printer.print(43, &mut self.equivalents, &mut self.strings);
        }
        self.printer.print_int(e, &mut self.equivalents, &mut self.strings);
        self.printer.selector = old_setting;
        ret = self.strings.make_string()?;
        Ok(ret)
    }

    /// Creates an expanded font from the base font; doesn’t load expanded tfm at all.
    ///
    /// §712
    pub fn auto_expand_font(
        &mut self,
        mut f: InternalFontNumber,
        mut e: i32,
    ) -> Result<InternalFontNumber, Exit> {
        let mut ret: InternalFontNumber = InternalFontNumber(0);
        let mut k: InternalFontNumber = InternalFontNumber(0);
        let mut nw: i32 = 0;
        let mut nk: i32 = 0;
        let mut ni: i32 = 0;
        let mut i: i32 = 0;
        k = self.fonts.font_ptr + 1;
        self.fonts.font_ptr += 1;
        if self.fonts.font_ptr >= FONT_MAX {
            return Err(Exit::Overflow(StrNumber(1068), FONT_MAX));
        }
        self.fonts.font_name[k.index()] = self.expand_font_name(f, e)?;
        self.fonts.font_area[k.index()] = self.fonts.font_area[f.index()];
        self.equivalents.set_font_id_text(k, self.equivalents.font_id_text(f));
        self.fonts.hyphen_char[k.index()] = self.fonts.hyphen_char[f.index()];
        self.fonts.skew_char[k.index()] = self.fonts.skew_char[f.index()];
        self.fonts.font_bchar[k.index()] = self.fonts.font_bchar[f.index()] as i32
            as u16;
        self.fonts.font_false_bchar[k.index()] = self.fonts.font_false_bchar[f.index()]
            as i32 as u16;
        self.fonts.font_bc[k.index()] = self.fonts.font_bc[f.index()] as i32 as u8;
        self.fonts.font_ec[k.index()] = self.fonts.font_ec[f.index()] as i32 as u8;
        self.fonts.font_size[k.index()] = self.fonts.font_size[f.index()];
        self.fonts.font_dsize[k.index()] = self.fonts.font_dsize[f.index()];
        self.fonts.font_params[k.index()] = self.fonts.font_params[f.index()];
        self.fonts.font_glue[k.index()] = self.fonts.font_glue[f.index()];
        self.fonts.bchar_label[k.index()] = self.fonts.bchar_label[f.index()];
        self.fonts.char_base[k.index()] = self.fonts.char_base[f.index()];
        self.fonts.height_base[k.index()] = self.fonts.height_base[f.index()];
        self.fonts.depth_base[k.index()] = self.fonts.depth_base[f.index()];
        self.fonts.lig_kern_base[k.index()] = self.fonts.lig_kern_base[f.index()];
        self.fonts.exten_base[k.index()] = self.fonts.exten_base[f.index()];
        self.fonts.param_base[k.index()] = self.fonts.param_base[f.index()];
        nw = self.fonts.height_base[f.index()] - self.fonts.width_base[f.index()];
        ni = self.fonts.lig_kern_base[f.index()] - self.fonts.italic_base[f.index()];
        nk = self.fonts.exten_base[f.index()]
            - (self.fonts.kern_base[f.index()] + 32768);
        if self.fonts.fmem_ptr + nw + ni + nk >= FONT_MEM_SIZE {
            return Err(Exit::Overflow(StrNumber(1069), FONT_MEM_SIZE));
        }
        self.fonts.width_base[k.index()] = self.fonts.fmem_ptr;
        self.fonts.italic_base[k.index()] = self.fonts.width_base[k.index()] + nw;
        self.fonts.kern_base[k.index()] = self.fonts.italic_base[k.index()] + ni - 32768;
        self.fonts.fmem_ptr = self.fonts.fmem_ptr + nw + ni + nk;
        for i0 in 0..=nw - 1 {
            i = i0;
            let t1 = self
                .arith
                .round_xn_over_d(
                    Scaled(
                        self
                            .fonts
                            .font_info[(self.fonts.width_base[f.index()] + i) as usize]
                            .int(),
                    ),
                    1000 + e,
                    1000,
                )
                .0;
            self.fonts
                .font_info[(self.fonts.width_base[k.index()] + i) as usize]
                .set_int(t1);
        }
        for i2 in 0..=ni - 1 {
            i = i2;
            let t3 = self
                .arith
                .round_xn_over_d(
                    Scaled(
                        self
                            .fonts
                            .font_info[(self.fonts.italic_base[f.index()] + i) as usize]
                            .int(),
                    ),
                    1000 + e,
                    1000,
                )
                .0;
            self.fonts
                .font_info[(self.fonts.italic_base[k.index()] + i) as usize]
                .set_int(t3);
        }
        for i4 in 0..=nk - 1 {
            i = i4;
            let t5 = self
                .arith
                .round_xn_over_d(
                    Scaled(
                        self
                            .fonts
                            .font_info[(self.fonts.kern_base[f.index()] + 32768 + i)
                                as usize]
                            .int(),
                    ),
                    1000 + e,
                    1000,
                )
                .0;
            self.fonts
                .font_info[(self.fonts.kern_base[k.index()] + 32768 + i) as usize]
                .set_int(t5);
        }
        ret = k;
        Ok(ret)
    }

    /// Loads font `f` expanded by `e` thousandths into font memory; `e` is nonzero and is a multiple of `pdf_font_step[f]`.
    ///
    /// §712
    pub fn load_expand_font(
        &mut self,
        mut f: InternalFontNumber,
        mut e: i32,
    ) -> Result<InternalFontNumber, Exit> {
        let mut ret: InternalFontNumber = InternalFontNumber(0);
        let mut s: StrNumber = StrNumber(0);
        let mut k: InternalFontNumber = InternalFontNumber(0);
        s = self.expand_font_name(f, e)?;
        k = self.fonts.tfm_lookup(s, self.fonts.font_size[f.index()], &mut self.strings);
        if k == FONT_BASE {
            if self.pdf_fonts.pdf_font_auto_expand[f.index()] {
                k = self.auto_expand_font(f, e)?;
            } else {
                k = self
                    .read_font_info(
                        Pointer(NULL_CS),
                        s,
                        StrNumber(347),
                        self.fonts.font_size[f.index()],
                    )?;
            };
        }
        if k != FONT_BASE {
            self.pdf_fonts.copy_expand_params(k, f, e, &mut self.pdf_memory)?;
        }
        ret = k;
        Ok(ret)
    }

    /// Look up and create if not found an expanded version of `f`; `f` is an expandable font; `e` is nonzero and is a multiple of `pdf_font_step[f]`.
    ///
    /// §712
    pub fn get_expand_font(
        &mut self,
        mut f: InternalFontNumber,
        mut e: i32,
    ) -> Result<InternalFontNumber, Exit> {
        let mut ret: InternalFontNumber = InternalFontNumber(0);
        let mut k: InternalFontNumber = InternalFontNumber(0);
        k = InternalFontNumber(self.pdf_fonts.pdf_font_elink[f.index()] as i32);
        while k != FONT_BASE {
            if self.pdf_fonts.pdf_font_expand_ratio[k.index()] == e {
                ret = k;
                return Ok(ret);
            }
            k = InternalFontNumber(self.pdf_fonts.pdf_font_elink[k.index()] as i32);
        }
        k = self.load_expand_font(f, e)?;
        self.pdf_fonts.pdf_font_elink[k.index()] = InternalFontNumber(
                self.pdf_fonts.pdf_font_elink[f.index()] as i32,
            )
            .0 as u16;
        self.pdf_fonts.pdf_font_elink[f.index()] = k.0 as u16;
        ret = k;
        Ok(ret)
    }

    /// Looks up for font `f` expanded by `e` thousandths, `e` is an arbitrary value between max stretch and max shrink of `f`; if not found then creates it.
    ///
    /// §712
    pub fn expand_font(
        &mut self,
        mut f: InternalFontNumber,
        mut e: i32,
    ) -> Result<InternalFontNumber, Exit> {
        let mut ret: InternalFontNumber = InternalFontNumber(0);
        ret = f;
        if e == 0 {
            return Ok(ret);
        }
        e = self.pdf_fonts.fix_expand_value(f, e, &mut self.arith);
        if e == 0 {
            return Ok(ret);
        }
        if InternalFontNumber(self.pdf_fonts.pdf_font_elink[f.index()] as i32)
            == FONT_BASE
        {
            return Err(Exit::PdfError(StrNumber(1029), StrNumber(1070)));
        }
        ret = self.get_expand_font(f, e)?;
        Ok(ret)
    }

    /// Expand a font with given parameters.
    ///
    /// §712
    pub fn set_expand_params(
        &mut self,
        mut f: InternalFontNumber,
        mut auto_expand: bool,
        mut stretch_limit: i32,
        mut shrink_limit: i32,
        mut font_step: i32,
        mut expand_ratio: i32,
    ) -> Result<(), Exit> {
        self.pdf_fonts.pdf_font_step[f.index()] = font_step;
        self.pdf_fonts.pdf_font_auto_expand[f.index()] = auto_expand;
        if stretch_limit > 0 {
            self.pdf_fonts.pdf_font_stretch[f.index()] = self
                .get_expand_font(f, stretch_limit)?
                .0;
        }
        if shrink_limit > 0 {
            self.pdf_fonts.pdf_font_shrink[f.index()] = self
                .get_expand_font(f, -shrink_limit)?
                .0;
        }
        if expand_ratio != 0 {
            self.pdf_fonts.pdf_font_expand_ratio[f.index()] = expand_ratio;
        }
        Ok(())
    }

    /// §712
    pub fn vf_expand_local_fonts(
        &mut self,
        mut f: InternalFontNumber,
    ) -> Result<(), Exit> {
        let mut lf: InternalFontNumber = InternalFontNumber(0);
        let mut k: i32 = 0;
        self.pdfassert(
            self.pdf_fonts.pdf_font_type[f.index()] as i32 == VIRTUAL_FONT_TYPE,
        );
        for i0 in 0..=(InternalFontNumber(
            self.pdf_fonts.vf_local_font_num[f.index()] as i32,
        ) - 1)
            .0
        {
            k = i0;
            lf = InternalFontNumber(
                self
                    .pdf_fonts
                    .vf_i_fnts[(InternalFontNumber(
                    self.pdf_fonts.vf_default_font[f.index()] as i32,
                ) + k)
                    .index()] as i32,
            );
            self.set_expand_params(
                lf,
                self.pdf_fonts.pdf_font_auto_expand[f.index()],
                self
                    .pdf_fonts
                    .pdf_font_expand_ratio[self.pdf_fonts.pdf_font_stretch[f.index()]
                    as usize],
                -self
                    .pdf_fonts
                    .pdf_font_expand_ratio[self.pdf_fonts.pdf_font_shrink[f.index()]
                    as usize],
                self.pdf_fonts.pdf_font_step[f.index()],
                self.pdf_fonts.pdf_font_expand_ratio[f.index()],
            )?;
            if self.pdf_fonts.pdf_font_type[lf.index()] as i32 == VIRTUAL_FONT_TYPE {
                self.vf_expand_local_fonts(lf)?;
            }
        }
        Ok(())
    }

    /// Read font expansion spec and load expanded font.
    ///
    /// §712
    pub fn read_expand_font(&mut self) -> Result<(), Exit> {
        let mut shrink_limit: i32 = 0;
        let mut stretch_limit: i32 = 0;
        let mut font_step: i32 = 0;
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut auto_expand: bool = false;
        self.scan_font_ident()?;
        f = InternalFontNumber(self.scanner.cur_val);
        if f == FONT_BASE {
            return Err(Exit::PdfError(StrNumber(1029), StrNumber(862)));
        }
        if InternalFontNumber(self.pdf_fonts.pdf_font_blink[f.index()] as i32)
            != FONT_BASE
        {
            return Err(Exit::PdfError(StrNumber(1029), StrNumber(1071)));
        }
        self.scan_optional_equals()?;
        self.scan_int()?;
        stretch_limit = fix_int(self.scanner.cur_val, 0, 1000);
        self.scan_int()?;
        shrink_limit = fix_int(self.scanner.cur_val, 0, 500);
        self.scan_int()?;
        font_step = fix_int(self.scanner.cur_val, 0, 100);
        if font_step == 0 {
            return Err(Exit::PdfError(StrNumber(1029), StrNumber(1072)));
        }
        stretch_limit -= stretch_limit % font_step;
        if stretch_limit < 0 {
            stretch_limit = 0;
        }
        shrink_limit -= shrink_limit % font_step;
        if shrink_limit < 0 {
            shrink_limit = 0;
        }
        if stretch_limit == 0 && shrink_limit == 0 {
            return Err(Exit::PdfError(StrNumber(1029), StrNumber(1073)));
        }
        auto_expand = false;
        if self.scan_keyword(StrNumber(1074))? {
            auto_expand = true;
            self.get_x_token()?;
            if self.input.cur_cmd != SPACER {
                self.back_input()?;
            }
        }
        if self.pdf_fonts.pdf_font_expand_ratio[f.index()] != 0 {
            return Err(Exit::PdfError(StrNumber(1029), StrNumber(1075)));
        }
        if self.pdf_fonts.pdf_font_step[f.index()] != 0 {
            if self.pdf_fonts.pdf_font_step[f.index()] != font_step {
                return Err(Exit::PdfError(StrNumber(1029), StrNumber(1076)));
            }
            if self.pdf_fonts.pdf_font_stretch[f.index()] == FONT_BASE
                && stretch_limit != 0
                || self.pdf_fonts.pdf_font_stretch[f.index()] != FONT_BASE
                    && self
                        .pdf_fonts
                        .pdf_font_expand_ratio[self.pdf_fonts.pdf_font_stretch[f.index()]
                        as usize] != stretch_limit
            {
                return Err(Exit::PdfError(StrNumber(1029), StrNumber(1077)));
            }
            if self.pdf_fonts.pdf_font_shrink[f.index()] == FONT_BASE
                && shrink_limit != 0
                || self.pdf_fonts.pdf_font_shrink[f.index()] != FONT_BASE
                    && -self
                        .pdf_fonts
                        .pdf_font_expand_ratio[self.pdf_fonts.pdf_font_shrink[f.index()]
                        as usize] != shrink_limit
            {
                return Err(Exit::PdfError(StrNumber(1029), StrNumber(1078)));
            }
            if self.pdf_fonts.pdf_font_auto_expand[f.index()] != auto_expand {
                return Err(Exit::PdfError(StrNumber(1029), StrNumber(1079)));
            }
        } else {
            if self.pdf_fonts.pdf_font_type[f.index()] as i32 != NEW_FONT_TYPE
                && self.pdf_fonts.pdf_font_type[f.index()] as i32 != VIRTUAL_FONT_TYPE
            {
                self.pdf_warning(StrNumber(1029), StrNumber(1080), true, true);
            }
            self.set_expand_params(
                f,
                auto_expand,
                stretch_limit,
                shrink_limit,
                font_step,
                0,
            )?;
            if self.pdf_fonts.pdf_font_type[f.index()] as i32 == VIRTUAL_FONT_TYPE {
                self.vf_expand_local_fonts(f)?;
            }
        };
        Ok(())
    }

    /// We implement robust letter spacing using virtual font.
    ///
    /// §713
    pub fn letter_space_font(
        &mut self,
        mut u: Pointer,
        mut f: InternalFontNumber,
        mut e: i32,
    ) -> Result<InternalFontNumber, Exit> {
        let mut ret: InternalFontNumber = InternalFontNumber(0);
        let mut k: InternalFontNumber = InternalFontNumber(0);
        let mut w: Scaled = Scaled(0);
        let mut r: Scaled = Scaled(0);
        let mut s: StrNumber = StrNumber(0);
        let mut i: i32 = 0;
        let mut nw: i32 = 0;
        let mut old_setting: Selector = Selector(0);
        let mut vf_z: i32 = 0;
        let mut vf_alpha: i32 = 0;
        let mut vf_beta: i32 = 0;
        k = self
            .read_font_info(
                u,
                self.fonts.font_name[f.index()],
                StrNumber(347),
                self.fonts.font_size[f.index()],
            )?;
        if self.scan_keyword(StrNumber(1081))? {
            self.fonts.set_no_ligatures(k);
        }
        nw = self.fonts.height_base[k.index()] - self.fonts.width_base[k.index()];
        if self
            .fonts
            .font_info[(QUAD_CODE + self.fonts.param_base[k.index()]) as usize]
            .int() == 0
            && self
                .fonts
                .font_info[(QUAD_CODE + self.fonts.param_base[f.index()]) as usize]
                .int() > 0
        {
            self.fonts
                .font_info[(QUAD_CODE + self.fonts.param_base[k.index()]) as usize]
                .set_int(
                    self
                        .fonts
                        .font_info[(QUAD_CODE + self.fonts.param_base[f.index()])
                            as usize]
                        .int(),
                );
        }
        if self
            .fonts
            .font_info[(QUAD_CODE + self.fonts.param_base[k.index()]) as usize]
            .int() == 0
        {
            self.pdf_warning(StrNumber(1082), StrNumber(1083), true, true);
        }
        for i0 in 0..=nw - 1 {
            i = i0;
            let t1 = (Scaled(
                self
                    .fonts
                    .font_info[(self.fonts.width_base[k.index()] + i) as usize]
                    .int(),
            )
                + self
                    .arith
                    .round_xn_over_d(
                        Scaled(
                            self
                                .fonts
                                .font_info[(QUAD_CODE + self.fonts.param_base[k.index()])
                                    as usize]
                                .int(),
                        ),
                        e,
                        1000,
                    ))
                .0;
            self.fonts
                .font_info[(self.fonts.width_base[k.index()] + i) as usize]
                .set_int(t1);
        }
        if self.strings.pool_ptr + self.strings.length(self.fonts.font_name[k.index()])
            + 7 > POOL_SIZE
        {
            return Err(
                Exit::Overflow(StrNumber(259), POOL_SIZE - self.strings.init_pool_ptr.0),
            );
        }
        old_setting = self.printer.selector;
        self.printer.selector = NEW_STRING;
        self.printer
            .print(
                self.fonts.font_name[k.index()].0,
                &mut self.equivalents,
                &mut self.strings,
            );
        if e > 0 {
            self.printer.print(43, &mut self.equivalents, &mut self.strings);
        }
        self.printer.print_int(e, &mut self.equivalents, &mut self.strings);
        self.printer.print(1084, &mut self.equivalents, &mut self.strings);
        self.printer.selector = old_setting;
        self.fonts.font_name[k.index()] = self.strings.make_string()?;
        self.allocvffnts();
        self.pdf_fonts.vf_e_fnts[self.pdf_fonts.vf_nf.index()] = 0;
        self.pdf_fonts.vf_i_fnts[self.pdf_fonts.vf_nf.index()] = f.0 as u16;
        self.pdf_fonts.vf_nf += 1;
        self.pdf_fonts.vf_local_font_num[k.index()] = 1;
        self.pdf_fonts.vf_default_font[k.index()] = (self.pdf_fonts.vf_nf - 1).0 as u16;
        self.pdf_fonts.pdf_font_type[k.index()] = VIRTUAL_FONT_TYPE as u8;
        vf_z = self.fonts.font_size[f.index()].0;
        vf_alpha = 16;
        while vf_z >= 8388608 {
            vf_z = vf_z / 2;
            vf_alpha += vf_alpha;
        }
        vf_beta = 256 / vf_alpha;
        vf_alpha *= vf_z;
        w = self
            .arith
            .round_xn_over_d(
                Scaled(
                    self
                        .fonts
                        .font_info[(QUAD_CODE + self.fonts.param_base[f.index()])
                            as usize]
                        .int(),
                ),
                e,
                2000,
            );
        if w >= 0 {
            self.pdf_fonts.set_tmp_b0(0);
        } else {
            self.pdf_fonts.set_tmp_b0(255);
            w = Scaled(vf_alpha) + w;
        };
        r = w * vf_beta;
        self.pdf_fonts.set_tmp_b1((r / vf_z).0);
        r = Scaled(r.0 % vf_z);
        if r == 0 {
            self.pdf_fonts.set_tmp_b2(0);
        } else {
            r *= 256;
            self.pdf_fonts.set_tmp_b2((r / vf_z).0);
            r = Scaled(r.0 % vf_z);
        };
        if r == 0 {
            self.pdf_fonts.set_tmp_b3(0);
        } else {
            r *= 256;
            self.pdf_fonts.set_tmp_b3((r / vf_z).0);
        };
        self.pdf_fonts.vf_packet_base[k.index()] = self.new_vf_packet(k.0);
        for i2 in self.fonts.font_bc[k.index()]
            as i32..=self.fonts.font_ec[k.index()] as i32
        {
            self.dvi.c = i2;
            if self.strings.pool_ptr + 12 > POOL_SIZE {
                return Err(
                    Exit::Overflow(
                        StrNumber(259),
                        POOL_SIZE - self.strings.init_pool_ptr.0,
                    ),
                );
            }
            self.strings.str_pool[self.strings.pool_ptr.index()] = 146;
            self.strings.pool_ptr += 1;
            self.strings.str_pool[self.strings.pool_ptr.index()] = self
                .pdf_fonts
                .tmp_b0() as u8;
            self.strings.pool_ptr += 1;
            self.strings.str_pool[self.strings.pool_ptr.index()] = self
                .pdf_fonts
                .tmp_b1() as u8;
            self.strings.pool_ptr += 1;
            self.strings.str_pool[self.strings.pool_ptr.index()] = self
                .pdf_fonts
                .tmp_b2() as u8;
            self.strings.pool_ptr += 1;
            self.strings.str_pool[self.strings.pool_ptr.index()] = self
                .pdf_fonts
                .tmp_b3() as u8;
            self.strings.pool_ptr += 1;
            if self.dvi.c < SET1 {
                self.strings.str_pool[self.strings.pool_ptr.index()] = self.dvi.c as u8;
                self.strings.pool_ptr += 1;
            } else {
                self.strings.str_pool[self.strings.pool_ptr.index()] = SET1 as u8;
                self.strings.pool_ptr += 1;
                self.strings.str_pool[self.strings.pool_ptr.index()] = self.dvi.c as u8;
                self.strings.pool_ptr += 1;
            };
            self.strings.str_pool[self.strings.pool_ptr.index()] = 146;
            self.strings.pool_ptr += 1;
            self.strings.str_pool[self.strings.pool_ptr.index()] = self
                .pdf_fonts
                .tmp_b0() as u8;
            self.strings.pool_ptr += 1;
            self.strings.str_pool[self.strings.pool_ptr.index()] = self
                .pdf_fonts
                .tmp_b1() as u8;
            self.strings.pool_ptr += 1;
            self.strings.str_pool[self.strings.pool_ptr.index()] = self
                .pdf_fonts
                .tmp_b2() as u8;
            self.strings.pool_ptr += 1;
            self.strings.str_pool[self.strings.pool_ptr.index()] = self
                .pdf_fonts
                .tmp_b3() as u8;
            self.strings.pool_ptr += 1;
            s = self.strings.make_string()?;
            self.storepacket(k.0, self.dvi.c, s.0);
            self.strings.flush_str(s);
        }
        ret = k;
        Ok(ret)
    }

    /// Letter-space a font by creating a virtual font.
    ///
    /// §713
    pub fn new_letterspaced_font(&mut self, mut a: i32) -> Result<(), Exit> {
        let mut u: Pointer = Pointer(0);
        let mut t: StrNumber = StrNumber(0);
        let mut old_setting: Selector = Selector(0);
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut k: InternalFontNumber = InternalFontNumber(0);
        self.get_r_token()?;
        u = self.input.cur_cs;
        if u >= HASH_BASE {
            t = self.equivalents.text(u);
        } else if u >= SINGLE_BASE {
            if u == NULL_CS {
                t = StrNumber(1085);
            } else {
                t = StrNumber((u - SINGLE_BASE).0);
            };
        } else {
            old_setting = self.printer.selector;
            self.printer.selector = NEW_STRING;
            self.printer.print(1085, &mut self.equivalents, &mut self.strings);
            self.printer
                .print((u - ACTIVE_BASE).0, &mut self.equivalents, &mut self.strings);
            self.printer.selector = old_setting;
            if self.strings.pool_ptr + 1 > POOL_SIZE {
                return Err(
                    Exit::Overflow(
                        StrNumber(259),
                        POOL_SIZE - self.strings.init_pool_ptr.0,
                    ),
                );
            }
            t = self.strings.make_string()?;
        };
        if a >= 4 {
            self.geq_define(u, SET_FONT, FONT_BASE)?;
        } else {
            self.eq_define(u, SET_FONT, FONT_BASE)?;
        };
        self.scan_optional_equals()?;
        self.scan_font_ident()?;
        k = InternalFontNumber(self.scanner.cur_val);
        self.scan_int()?;
        f = {
            let t0 = u;
            let t1 = k;
            let t2 = fix_int(self.scanner.cur_val, -1000, 1000);
            self.letter_space_font(t0, t1, t2)?
        };
        self.equivalents.set_equiv(u.0, f.0);
        self.equivalents.eqtb[((FONT_ID_BASE + f).0 - 1) as usize] = self
            .equivalents
            .eqtb[(u.0 - 1) as usize];
        self.equivalents.set_font_id_text(f, t);
        Ok(())
    }

    /// Make a font copy for further use with font expansion.
    ///
    /// §713
    pub fn make_font_copy(&mut self, mut a: i32) -> Result<(), Exit> {
        let mut u: Pointer = Pointer(0);
        let mut t: StrNumber = StrNumber(0);
        let mut old_setting: Selector = Selector(0);
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut k: InternalFontNumber = InternalFontNumber(0);
        self.get_r_token()?;
        u = self.input.cur_cs;
        if u >= HASH_BASE {
            t = self.equivalents.text(u);
        } else if u >= SINGLE_BASE {
            if u == NULL_CS {
                t = StrNumber(1085);
            } else {
                t = StrNumber((u - SINGLE_BASE).0);
            };
        } else {
            old_setting = self.printer.selector;
            self.printer.selector = NEW_STRING;
            self.printer.print(1085, &mut self.equivalents, &mut self.strings);
            self.printer
                .print((u - ACTIVE_BASE).0, &mut self.equivalents, &mut self.strings);
            self.printer.selector = old_setting;
            if self.strings.pool_ptr + 1 > POOL_SIZE {
                return Err(
                    Exit::Overflow(
                        StrNumber(259),
                        POOL_SIZE - self.strings.init_pool_ptr.0,
                    ),
                );
            }
            t = self.strings.make_string()?;
        };
        if a >= 4 {
            self.geq_define(u, SET_FONT, FONT_BASE)?;
        } else {
            self.eq_define(u, SET_FONT, FONT_BASE)?;
        };
        self.scan_optional_equals()?;
        self.scan_font_ident()?;
        k = InternalFontNumber(self.scanner.cur_val);
        f = self.pdf_fonts.copy_font_info(k, &mut self.fonts, &mut self.strings)?;
        self.equivalents.set_equiv(u.0, f.0);
        self.equivalents.eqtb[((FONT_ID_BASE + f).0 - 1) as usize] = self
            .equivalents
            .eqtb[(u.0 - 1) as usize];
        self.equivalents.set_font_id_text(f, t);
        Ok(())
    }

    /// Read `k` bytes as an signed integer from `VF` file.
    ///
    /// §719
    pub fn vf_read_signed(&mut self, mut k: i32) -> Result<i32, Exit> {
        let mut ret: i32 = 0;
        let mut i: i32 = 0;
        self.pdfassert(k > 0 && k <= 4);
        i = self.pdf_fonts.vf_byte()?;
        if i >= 128 {
            i -= 256;
        }
        k -= 1;
        while k > 0 {
            i = i * 256 + self.pdf_fonts.vf_byte()?;
            k -= 1;
        }
        ret = i;
        Ok(ret)
    }

    /// Read `k` bytes as an unsigned integer from `VF` file.
    ///
    /// §719
    pub fn vf_read_unsigned(&mut self, mut k: i32) -> Result<i32, Exit> {
        let mut ret: i32 = 0;
        let mut i: i32 = 0;
        self.pdfassert(k > 0 && k <= 4);
        i = self.pdf_fonts.vf_byte()?;
        if k == 4 && i >= 128 {
            return Err(
                Exit::VfError(self.fonts.font_name[self.dvi.f.index()], StrNumber(1021)),
            );
        }
        k -= 1;
        while k > 0 {
            i = i * 256 + self.pdf_fonts.vf_byte()?;
            k -= 1;
        }
        ret = i;
        Ok(ret)
    }

    /// Print a warning message if an error occurs during processing local fonts in `VF` file.
    ///
    /// §719
    pub fn vf_local_font_warning(
        &mut self,
        mut f: InternalFontNumber,
        mut k: InternalFontNumber,
        mut s: StrNumber,
    ) {
        self.printer.print_nl(s, &mut self.equivalents, &mut self.strings);
        self.printer.print(1092, &mut self.equivalents, &mut self.strings);
        self.printer
            .print(
                self.fonts.font_name[k.index()].0,
                &mut self.equivalents,
                &mut self.strings,
            );
        self.printer.print(1093, &mut self.equivalents, &mut self.strings);
        self.printer
            .print(
                self.fonts.font_name[f.index()].0,
                &mut self.equivalents,
                &mut self.strings,
            );
        self.printer.print(1094, &mut self.equivalents, &mut self.strings);
    }

    /// Process a local font in `VF` file.
    ///
    /// §719
    pub fn vf_def_font(
        &mut self,
        mut f: InternalFontNumber,
    ) -> Result<InternalFontNumber, Exit> {
        let mut ret: InternalFontNumber = InternalFontNumber(0);
        let mut k: InternalFontNumber = InternalFontNumber(0);
        let mut s: StrNumber = StrNumber(0);
        let mut ds: Scaled = Scaled(0);
        let mut fs: Scaled = Scaled(0);
        let mut cs: FourQuarters = zero();
        cs.b0 = self.pdf_fonts.vf_byte()? as u16;
        cs.b1 = self.pdf_fonts.vf_byte()? as u16;
        cs.b2 = self.pdf_fonts.vf_byte()? as u16;
        cs.b3 = self.pdf_fonts.vf_byte()? as u16;
        fs = {
            let t0 = Scaled(self.vf_read_signed(4)?);
            store_scaled_f(t0, self.fonts.font_size[f.index()])?
        };
        ds = Scaled(self.vf_read_signed(4)? / 16);
        let t1 = self.pdf_fonts.vf_byte()?;
        self.pdf_fonts.set_tmp_b0(t1);
        let t2 = self.pdf_fonts.vf_byte()?;
        self.pdf_fonts.set_tmp_b1(t2);
        while self.pdf_fonts.tmp_b0() > 0 {
            self.pdf_fonts.set_tmp_b0(self.pdf_fonts.tmp_b0() - 1);
            if self.pdf_fonts.vf_byte()? != 0 {}
        }
        if self.strings.pool_ptr + self.pdf_fonts.tmp_b1() > POOL_SIZE {
            return Err(
                Exit::Overflow(StrNumber(259), POOL_SIZE - self.strings.init_pool_ptr.0),
            );
        }
        while self.pdf_fonts.tmp_b1() > 0 {
            self.pdf_fonts.set_tmp_b1(self.pdf_fonts.tmp_b1() - 1);
            self.strings.str_pool[self.strings.pool_ptr.index()] = self
                .pdf_fonts
                .vf_byte()? as u8;
            self.strings.pool_ptr += 1;
        }
        s = self.strings.make_string()?;
        k = self.fonts.tfm_lookup(s, fs, &mut self.strings);
        if k == FONT_BASE {
            k = self.read_font_info(Pointer(NULL_CS), s, StrNumber(347), fs)?;
        }
        if k != FONT_BASE {
            if (cs.b0 as i32 != 0 || cs.b1 as i32 != 0 || cs.b2 as i32 != 0
                || cs.b3 as i32 != 0)
                && (self.fonts.font_check[k.index()].b0 as i32 != 0
                    || self.fonts.font_check[k.index()].b1 as i32 != 0
                    || self.fonts.font_check[k.index()].b2 as i32 != 0
                    || self.fonts.font_check[k.index()].b3 as i32 != 0)
                && (cs.b0 as i32 != self.fonts.font_check[k.index()].b0 as i32
                    || cs.b1 as i32 != self.fonts.font_check[k.index()].b1 as i32
                    || cs.b2 as i32 != self.fonts.font_check[k.index()].b2 as i32
                    || cs.b3 as i32 != self.fonts.font_check[k.index()].b3 as i32)
            {
                self.vf_local_font_warning(f, k, StrNumber(1095));
            }
            if ds != self.fonts.font_dsize[k.index()] {
                self.vf_local_font_warning(f, k, StrNumber(1096));
            }
            if self.pdf_fonts.pdf_font_step[f.index()] != 0 {
                self.set_expand_params(
                    k,
                    self.pdf_fonts.pdf_font_auto_expand[f.index()],
                    self
                        .pdf_fonts
                        .pdf_font_expand_ratio[self.pdf_fonts.pdf_font_stretch[f.index()]
                        as usize],
                    -self
                        .pdf_fonts
                        .pdf_font_expand_ratio[self.pdf_fonts.pdf_font_shrink[f.index()]
                        as usize],
                    self.pdf_fonts.pdf_font_step[f.index()],
                    self.pdf_fonts.pdf_font_expand_ratio[f.index()],
                )?;
            }
        }
        ret = k;
        Ok(ret)
    }

    /// Process `VF` file with font internal number `f`.
    ///
    /// §719
    pub fn do_vf(&mut self, mut f: InternalFontNumber) -> Result<(), Exit> {
        let mut cmd: i32 = 0;
        let mut k: i32 = 0;
        let mut n: i32 = 0;
        let mut cc: i32 = 0;
        let mut cmd_length: i32 = 0;
        let mut packet_length: i32 = 0;
        let mut tfm_width: Scaled = Scaled(0);
        let mut s: StrNumber = StrNumber(0);
        let mut stack_level: VfStackIndex = VfStackIndex(0);
        let mut save_vf_nf: InternalFontNumber = InternalFontNumber(0);
        self.pdf_fonts.pdf_font_type[f.index()] = REAL_FONT_TYPE as u8;
        if self.auto_expand_vf(f)? {
            return Ok(());
        }
        stack_level = VfStackIndex(0);
        self.files
            .pack_file_name(
                self.fonts.font_name[f.index()],
                StrNumber(347),
                StrNumber(1089),
                &mut self.strings,
            );
        if !(self.find_font()
            && {
                let mut t0 = take(&mut self.pdf_fonts.vf_file);
                let r1 = self.files.b_open_in(&mut t0);
                self.pdf_fonts.vf_file = t0;
                r1
            })
        {
            return Ok(());
        }
        if self.pdf_fonts.vf_byte()? != PRE {
            return Err(Exit::VfError(self.fonts.font_name[f.index()], StrNumber(1098)));
        }
        if self.pdf_fonts.vf_byte()? != VF_ID {
            return Err(Exit::VfError(self.fonts.font_name[f.index()], StrNumber(1099)));
        }
        cmd_length = self.pdf_fonts.vf_byte()?;
        for i2 in 1..=cmd_length {
            k = i2;
            if self.pdf_fonts.vf_byte()? != 0 {}
        }
        let t3 = self.pdf_fonts.vf_byte()?;
        self.pdf_fonts.set_tmp_b0(t3);
        let t4 = self.pdf_fonts.vf_byte()?;
        self.pdf_fonts.set_tmp_b1(t4);
        let t5 = self.pdf_fonts.vf_byte()?;
        self.pdf_fonts.set_tmp_b2(t5);
        let t6 = self.pdf_fonts.vf_byte()?;
        self.pdf_fonts.set_tmp_b3(t6);
        if (self.pdf_fonts.tmp_b0() != 0 || self.pdf_fonts.tmp_b1() != 0
            || self.pdf_fonts.tmp_b2() != 0 || self.pdf_fonts.tmp_b3() != 0)
            && (self.fonts.font_check[f.index()].b0 as i32 != 0
                || self.fonts.font_check[f.index()].b1 as i32 != 0
                || self.fonts.font_check[f.index()].b2 as i32 != 0
                || self.fonts.font_check[f.index()].b3 as i32 != 0)
            && (self.pdf_fonts.tmp_b0() != self.fonts.font_check[f.index()].b0 as i32
                || self.pdf_fonts.tmp_b1() != self.fonts.font_check[f.index()].b1 as i32
                || self.pdf_fonts.tmp_b2() != self.fonts.font_check[f.index()].b2 as i32
                || self.pdf_fonts.tmp_b3() != self.fonts.font_check[f.index()].b3 as i32)
        {
            self.printer
                .print_nl(StrNumber(1100), &mut self.equivalents, &mut self.strings);
            self.printer
                .print(
                    self.fonts.font_name[f.index()].0,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print(1101, &mut self.equivalents, &mut self.strings);
        }
        if self.vf_read_signed(4)? / 16 != self.fonts.font_dsize[f.index()].0 {
            self.printer
                .print_nl(StrNumber(1102), &mut self.equivalents, &mut self.strings);
            self.printer
                .print(
                    self.fonts.font_name[f.index()].0,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print(1101, &mut self.equivalents, &mut self.strings);
        }
        self.printer.term_out.flush();
        cmd = self.pdf_fonts.vf_byte()?;
        save_vf_nf = self.pdf_fonts.vf_nf;
        while cmd >= FNT_DEF1 && cmd <= 246 {
            self.allocvffnts();
            self.pdf_fonts.vf_e_fnts[self.pdf_fonts.vf_nf.index()] = self
                .vf_read_unsigned(cmd - 242)?;
            self.pdf_fonts.vf_i_fnts[self.pdf_fonts.vf_nf.index()] = self
                .vf_def_font(f)?
                .0 as u16;
            self.pdf_fonts.vf_nf += 1;
            cmd = self.pdf_fonts.vf_byte()?;
        }
        self.pdf_fonts.vf_default_font[f.index()] = save_vf_nf.0 as u16;
        self.pdf_fonts.vf_local_font_num[f.index()] = (self.pdf_fonts.vf_nf - save_vf_nf)
            as u16;
        self.pdf_fonts.vf_packet_base[f.index()] = self.new_vf_packet(f.0);
        while cmd <= LONG_CHAR {
            if cmd == LONG_CHAR {
                packet_length = self.vf_read_unsigned(4)?;
                cc = self.vf_read_unsigned(4)?;
                if !(self.fonts.font_bc[f.index()] as i32 <= cc
                    && cc <= self.fonts.font_ec[f.index()] as i32
                    && self
                        .fonts
                        .font_info[(self.fonts.char_base[f.index()] + cc) as usize]
                        .qqqq_b0() > MIN_QUARTERWORD)
                {
                    return Err(
                        Exit::VfError(self.fonts.font_name[f.index()], StrNumber(1103)),
                    );
                }
                tfm_width = {
                    let t7 = Scaled(self.vf_read_signed(4)?);
                    store_scaled_f(t7, self.fonts.font_size[f.index()])?
                };
            } else {
                packet_length = cmd;
                cc = self.pdf_fonts.vf_byte()?;
                if !(self.fonts.font_bc[f.index()] as i32 <= cc
                    && cc <= self.fonts.font_ec[f.index()] as i32
                    && self
                        .fonts
                        .font_info[(self.fonts.char_base[f.index()] + cc) as usize]
                        .qqqq_b0() > MIN_QUARTERWORD)
                {
                    return Err(
                        Exit::VfError(self.fonts.font_name[f.index()], StrNumber(1103)),
                    );
                }
                tfm_width = {
                    let t8 = Scaled(self.vf_read_unsigned(3)?);
                    store_scaled_f(t8, self.fonts.font_size[f.index()])?
                };
            };
            if packet_length < 0 {
                return Err(
                    Exit::VfError(self.fonts.font_name[f.index()], StrNumber(1104)),
                );
            }
            if packet_length > VF_MAX_PACKET_LENGTH {
                return Err(
                    Exit::VfError(self.fonts.font_name[f.index()], StrNumber(1105)),
                );
            }
            if tfm_width.0
                != self
                    .fonts
                    .font_info[(self.fonts.width_base[f.index()]
                        + self
                            .fonts
                            .font_info[(self.fonts.char_base[f.index()] + cc) as usize]
                            .qqqq_b0()) as usize]
                    .int()
            {
                self.printer
                    .print_nl(StrNumber(1106), &mut self.equivalents, &mut self.strings);
                self.printer
                    .print(
                        self.fonts.font_name[f.index()].0,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print(1101, &mut self.equivalents, &mut self.strings);
            }
            if self.strings.pool_ptr + packet_length > POOL_SIZE {
                return Err(
                    Exit::Overflow(
                        StrNumber(259),
                        POOL_SIZE - self.strings.init_pool_ptr.0,
                    ),
                );
            }
            while packet_length > 0 {
                cmd = self.pdf_fonts.vf_byte()?;
                packet_length -= 1;
                if cmd >= SET_CHAR_0 && cmd <= 127 {
                    cmd_length = 0;
                } else if FNT_NUM_0 <= cmd && cmd <= 234 || FNT1 <= cmd && cmd <= 238 {
                    if cmd >= FNT1 {
                        k = self.vf_read_unsigned(cmd - 234)?;
                        packet_length -= cmd - 234;
                    } else {
                        k = cmd - FNT_NUM_0;
                    };
                    if k >= 256 {
                        return Err(
                            Exit::VfError(
                                self.fonts.font_name[f.index()],
                                StrNumber(1109),
                            ),
                        );
                    }
                    n = 0;
                    while n
                        < InternalFontNumber(
                                self.pdf_fonts.vf_local_font_num[f.index()] as i32,
                            )
                            .0
                        && self
                            .pdf_fonts
                            .vf_e_fnts[(InternalFontNumber(
                            self.pdf_fonts.vf_default_font[f.index()] as i32,
                        ) + n)
                            .index()] != k
                    {
                        n += 1;
                    }
                    if n
                        == InternalFontNumber(
                                self.pdf_fonts.vf_local_font_num[f.index()] as i32,
                            )
                            .0
                    {
                        return Err(
                            Exit::VfError(
                                self.fonts.font_name[f.index()],
                                StrNumber(1110),
                            ),
                        );
                    }
                    if k <= 63 {
                        self.strings.str_pool[self.strings.pool_ptr.index()] = (FNT_NUM_0
                            + k) as u8;
                        self.strings.pool_ptr += 1;
                    } else {
                        self.strings.str_pool[self.strings.pool_ptr.index()] = FNT1
                            as u8;
                        self.strings.pool_ptr += 1;
                        self.strings.str_pool[self.strings.pool_ptr.index()] = k as u8;
                        self.strings.pool_ptr += 1;
                    };
                    cmd_length = 0;
                    cmd = NOP;
                } else {
                    match cmd {
                        SET_RULE | PUT_RULE => {
                            cmd_length = 8;
                        }
                        SET1 | 129 | 130 | 131 => {
                            cmd_length = cmd - 127;
                        }
                        PUT1 | 134 | 135 | 136 => {
                            cmd_length = cmd - 132;
                        }
                        RIGHT1 | 144 | 145 | 146 => {
                            cmd_length = cmd - 142;
                        }
                        W1 | 149 | 150 | 151 => {
                            cmd_length = cmd - 147;
                        }
                        X1 | 154 | 155 | 156 => {
                            cmd_length = cmd - 152;
                        }
                        DOWN1 | 158 | 159 | 160 => {
                            cmd_length = cmd - 156;
                        }
                        Y1 | 163 | 164 | 165 => {
                            cmd_length = cmd - 161;
                        }
                        Z1 | 168 | 169 | 170 => {
                            cmd_length = cmd - 166;
                        }
                        XXX1 | 240 | 241 | 242 => {
                            cmd_length = self.vf_read_unsigned(cmd - 238)?;
                            packet_length -= cmd - 238;
                            if cmd_length > VF_MAX_PACKET_LENGTH {
                                return Err(
                                    Exit::VfError(
                                        self.fonts.font_name[f.index()],
                                        StrNumber(1105),
                                    ),
                                );
                            }
                            if cmd_length < 0 {
                                return Err(
                                    Exit::VfError(
                                        self.fonts.font_name[f.index()],
                                        StrNumber(1111),
                                    ),
                                );
                            }
                            self.strings.str_pool[self.strings.pool_ptr.index()] = XXX1
                                as u8;
                            self.strings.pool_ptr += 1;
                            self.strings.str_pool[self.strings.pool_ptr.index()] = cmd_length
                                as u8;
                            self.strings.pool_ptr += 1;
                            cmd = NOP;
                        }
                        W0 | X0 | Y0 | Z0 | NOP => {
                            cmd_length = 0;
                        }
                        PUSH | POP => {
                            cmd_length = 0;
                            if cmd == PUSH {
                                if stack_level == VF_STACK_SIZE {
                                    return Err(Exit::Overflow(StrNumber(1112), VF_STACK_SIZE));
                                } else {
                                    stack_level += 1;
                                };
                            } else if stack_level == 0 {
                                return Err(
                                    Exit::VfError(
                                        self.fonts.font_name[f.index()],
                                        StrNumber(1113),
                                    ),
                                );
                            } else {
                                stack_level -= 1;
                            };
                        }
                        _ => {
                            return Err(
                                Exit::VfError(
                                    self.fonts.font_name[f.index()],
                                    StrNumber(1114),
                                ),
                            );
                        }
                    };
                };
                if cmd != NOP {
                    self.strings.str_pool[self.strings.pool_ptr.index()] = cmd as u8;
                    self.strings.pool_ptr += 1;
                }
                packet_length -= cmd_length;
                while cmd_length > 0 {
                    cmd_length -= 1;
                    self.strings.str_pool[self.strings.pool_ptr.index()] = self
                        .pdf_fonts
                        .vf_byte()? as u8;
                    self.strings.pool_ptr += 1;
                }
            }
            if stack_level != 0 {
                return Err(
                    Exit::VfError(self.fonts.font_name[f.index()], StrNumber(1107)),
                );
            }
            if packet_length != 0 {
                return Err(
                    Exit::VfError(self.fonts.font_name[f.index()], StrNumber(1108)),
                );
            }
            s = self.strings.make_string()?;
            self.storepacket(f.0, cc, s.0);
            self.strings.flush_str(s);
            cmd = self.pdf_fonts.vf_byte()?;
        }
        if cmd != POST {
            return Err(Exit::VfError(self.fonts.font_name[f.index()], StrNumber(1097)));
        }
        let mut t9 = take(&mut self.pdf_fonts.vf_file);
        let r10 = b_close(&mut t9);
        self.pdf_fonts.vf_file = t9;
        r10;
        self.pdf_fonts.pdf_font_type[f.index()] = VIRTUAL_FONT_TYPE as u8;
        Ok(())
    }

    /// §727
    pub fn pdf_check_vf_cur_val(&mut self) -> Result<(), Exit> {
        let mut f: InternalFontNumber = InternalFontNumber(0);
        f = InternalFontNumber(self.scanner.cur_val);
        self.do_vf(f)?;
        if self.pdf_fonts.pdf_font_type[f.index()] as i32 == VIRTUAL_FONT_TYPE {
            return Err(Exit::PdfError(StrNumber(586), StrNumber(1115)));
        }
        Ok(())
    }

    /// Check for a virtual auto-expanded font.
    ///
    /// §727
    pub fn auto_expand_vf(&mut self, mut f: InternalFontNumber) -> Result<bool, Exit> {
        let mut ret: bool = false;
        let mut bf: InternalFontNumber = InternalFontNumber(0);
        let mut lf: InternalFontNumber = InternalFontNumber(0);
        let mut e: i32 = 0;
        let mut k: i32 = 0;
        ret = false;
        if !self.pdf_fonts.pdf_font_auto_expand[f.index()]
            || InternalFontNumber(self.pdf_fonts.pdf_font_blink[f.index()] as i32)
                == FONT_BASE
        {
            return Ok(ret);
        }
        bf = InternalFontNumber(self.pdf_fonts.pdf_font_blink[f.index()] as i32);
        if self.pdf_fonts.pdf_font_type[bf.index()] as i32 == NEW_FONT_TYPE {
            self.do_vf(bf)?;
        }
        if self.pdf_fonts.pdf_font_type[bf.index()] as i32 != VIRTUAL_FONT_TYPE {
            return Ok(ret);
        }
        e = self.pdf_fonts.pdf_font_expand_ratio[f.index()];
        for i0 in 0..=(InternalFontNumber(
            self.pdf_fonts.vf_local_font_num[bf.index()] as i32,
        ) - 1)
            .0
        {
            k = i0;
            lf = InternalFontNumber(self.pdf_fonts.vf_default_font[bf.index()] as i32)
                + k;
            self.allocvffnts();
            self.pdf_fonts.vf_e_fnts[self.pdf_fonts.vf_nf.index()] = self
                .pdf_fonts
                .vf_e_fnts[lf.index()];
            self.pdf_fonts.vf_i_fnts[self.pdf_fonts.vf_nf.index()] = self
                .auto_expand_font(
                    InternalFontNumber(self.pdf_fonts.vf_i_fnts[lf.index()] as i32),
                    e,
                )?
                .0 as u16;
            self.pdf_fonts
                .copy_expand_params(
                    InternalFontNumber(
                        self.pdf_fonts.vf_i_fnts[self.pdf_fonts.vf_nf.index()] as i32,
                    ),
                    InternalFontNumber(self.pdf_fonts.vf_i_fnts[lf.index()] as i32),
                    e,
                    &mut self.pdf_memory,
                )?;
            self.pdf_fonts.vf_nf += 1;
        }
        self.pdf_fonts.vf_packet_base[f.index()] = self
            .pdf_fonts
            .vf_packet_base[bf.index()];
        self.pdf_fonts.vf_local_font_num[f.index()] = InternalFontNumber(
                self.pdf_fonts.vf_local_font_num[bf.index()] as i32,
            )
            .0 as u16;
        self.pdf_fonts.vf_default_font[f.index()] = (self.pdf_fonts.vf_nf
            - InternalFontNumber(self.pdf_fonts.vf_local_font_num[f.index()] as i32))
            as u16;
        self.pdf_fonts.pdf_font_type[f.index()] = VIRTUAL_FONT_TYPE as u8;
        ret = true;
        Ok(ret)
    }

    /// Read `k` bytes as a signed integer from character packet.
    ///
    /// Some functions for processing character packets.
    ///
    /// §732
    pub fn packet_read_signed(&mut self, mut k: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut i: i32 = 0;
        self.pdfassert(k > 0 && k <= 4);
        i = self.packet_byte();
        if i >= 128 {
            i -= 256;
        }
        k -= 1;
        while k > 0 {
            i = i * 256 + self.packet_byte();
            k -= 1;
        }
        ret = i;
        ret
    }

    /// Read `k` bytes as an unsigned integer from character packet.
    ///
    /// §732
    pub fn packet_read_unsigned(&mut self, mut k: i32) -> Result<i32, Exit> {
        let mut ret: i32 = 0;
        let mut i: i32 = 0;
        self.pdfassert(k > 0 && k <= 4);
        i = self.packet_byte();
        if k == 4 && i >= 128 {
            return Err(
                Exit::VfError(self.fonts.font_name[self.dvi.f.index()], StrNumber(1021)),
            );
        }
        k -= 1;
        while k > 0 {
            i = i * 256 + self.packet_byte();
            k -= 1;
        }
        ret = i;
        Ok(ret)
    }

    /// Get `k` bytes from packet as scaled.
    ///
    /// §732
    pub fn packet_scaled(&mut self, mut k: i32, mut fs: Scaled) -> Result<Scaled, Exit> {
        let mut ret: Scaled = Scaled(0);
        ret = {
            let t0 = Scaled(self.packet_read_signed(k));
            store_scaled_f(t0, fs)?
        };
        Ok(ret)
    }

    /// Typeset the `DVI` commands in the character packet for character `c` in current font `f`.
    ///
    /// §732
    pub fn do_vf_packet(
        &mut self,
        mut vf_f: InternalFontNumber,
        mut c: i32,
    ) -> Result<(), Exit> {
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut k: InternalFontNumber = InternalFontNumber(0);
        let mut n: InternalFontNumber = InternalFontNumber(0);
        let mut save_cur_h: Scaled = Scaled(0);
        let mut save_cur_v: Scaled = Scaled(0);
        let mut cmd: i32 = 0;
        let mut char_move: bool = false;
        let mut w: Scaled = Scaled(0);
        let mut x: Scaled = Scaled(0);
        let mut y: Scaled = Scaled(0);
        let mut z: Scaled = Scaled(0);
        let mut s: StrNumber = StrNumber(0);
        self.pdf_fonts.vf_cur_s += 1;
        if self.pdf_fonts.vf_cur_s > VF_MAX_RECURSION {
            return Err(Exit::Overflow(StrNumber(1116), VF_MAX_RECURSION));
        }
        save_cur_v = self.dvi.cur_v;
        save_cur_h = self.dvi.cur_h;
        self.push_packet_state();
        self.start_packet(vf_f.0, c);
        f = InternalFontNumber(
            self
                .pdf_fonts
                .vf_i_fnts[InternalFontNumber(
                    self.pdf_fonts.vf_default_font[vf_f.index()] as i32,
                )
                .index()] as i32,
        );
        w = Scaled(0);
        x = Scaled(0);
        y = Scaled(0);
        z = Scaled(0);
        while self.pdf_fonts.vf_packet_length > 0 {
            'l22: {
                'l70: {
                    cmd = self.packet_byte();
                    if cmd >= SET_CHAR_0 && cmd <= 127 {
                        if !(self.fonts.font_bc[f.index()] as i32 <= cmd
                            && cmd <= self.fonts.font_ec[f.index()] as i32
                            && self
                                .fonts
                                .font_info[(self.fonts.char_base[f.index()] + cmd) as usize]
                                .qqqq_b0() > MIN_QUARTERWORD)
                        {
                            self.char_warning(f, cmd);
                            break 'l22;
                        }
                        c = cmd;
                        char_move = true;
                        break 'l70;
                    } else if FNT_NUM_0 <= cmd && cmd <= 234 || cmd == FNT1 {
                        if cmd == FNT1 {
                            k = InternalFontNumber(self.packet_byte());
                        } else {
                            k = InternalFontNumber(cmd - FNT_NUM_0);
                        };
                        n = InternalFontNumber(0);
                        while n
                            < InternalFontNumber(
                                self.pdf_fonts.vf_local_font_num[vf_f.index()] as i32,
                            )
                            && self
                                .pdf_fonts
                                .vf_e_fnts[(InternalFontNumber(
                                    self.pdf_fonts.vf_default_font[vf_f.index()] as i32,
                                )
                                .0 + n.0) as usize] != k.0
                        {
                            n += 1;
                        }
                        if n
                            == InternalFontNumber(
                                self.pdf_fonts.vf_local_font_num[vf_f.index()] as i32,
                            )
                        {
                            return Err(Exit::PdfError(StrNumber(1090), StrNumber(1117)));
                        } else {
                            f = InternalFontNumber(
                                self
                                    .pdf_fonts
                                    .vf_i_fnts[(InternalFontNumber(
                                        self.pdf_fonts.vf_default_font[vf_f.index()] as i32,
                                    )
                                    .0 + n.0) as usize] as i32,
                            );
                        };
                    } else {
                        match cmd {
                            PUSH => {
                                self
                                    .pdf_fonts
                                    .vf_stack[self.pdf_fonts.vf_stack_ptr.index()]
                                    .stack_h = self.dvi.cur_h;
                                self
                                    .pdf_fonts
                                    .vf_stack[self.pdf_fonts.vf_stack_ptr.index()]
                                    .stack_v = self.dvi.cur_v;
                                self
                                    .pdf_fonts
                                    .vf_stack[self.pdf_fonts.vf_stack_ptr.index()]
                                    .stack_w = w;
                                self
                                    .pdf_fonts
                                    .vf_stack[self.pdf_fonts.vf_stack_ptr.index()]
                                    .stack_x = x;
                                self
                                    .pdf_fonts
                                    .vf_stack[self.pdf_fonts.vf_stack_ptr.index()]
                                    .stack_y = y;
                                self
                                    .pdf_fonts
                                    .vf_stack[self.pdf_fonts.vf_stack_ptr.index()]
                                    .stack_z = z;
                                self.pdf_fonts.vf_stack_ptr += 1;
                            }
                            POP => {
                                self.pdf_fonts.vf_stack_ptr -= 1;
                                self.dvi.cur_h = self
                                    .pdf_fonts
                                    .vf_stack[self.pdf_fonts.vf_stack_ptr.index()]
                                    .stack_h;
                                self.dvi.cur_v = self
                                    .pdf_fonts
                                    .vf_stack[self.pdf_fonts.vf_stack_ptr.index()]
                                    .stack_v;
                                w = self
                                    .pdf_fonts
                                    .vf_stack[self.pdf_fonts.vf_stack_ptr.index()]
                                    .stack_w;
                                x = self
                                    .pdf_fonts
                                    .vf_stack[self.pdf_fonts.vf_stack_ptr.index()]
                                    .stack_x;
                                y = self
                                    .pdf_fonts
                                    .vf_stack[self.pdf_fonts.vf_stack_ptr.index()]
                                    .stack_y;
                                z = self
                                    .pdf_fonts
                                    .vf_stack[self.pdf_fonts.vf_stack_ptr.index()]
                                    .stack_z;
                            }
                            SET1 | 129 | 130 | 131 | PUT1 | 134 | 135 | 136 => {
                                if SET1 <= cmd && cmd <= 131 {
                                    let t0 = self.packet_read_unsigned(cmd - 127)?;
                                    self.pdf_fonts.set_tmp_int(t0);
                                    char_move = true;
                                } else {
                                    let t1 = self.packet_read_unsigned(cmd - 132)?;
                                    self.pdf_fonts.set_tmp_int(t1);
                                    char_move = false;
                                };
                                if !(self.fonts.font_bc[f.index()] as i32
                                    <= self.pdf_fonts.tmp_int()
                                    && self.pdf_fonts.tmp_int()
                                        <= self.fonts.font_ec[f.index()] as i32
                                    && self
                                        .fonts
                                        .font_info[(self.fonts.char_base[f.index()]
                                            + self.pdf_fonts.tmp_int()) as usize]
                                        .qqqq_b0() > MIN_QUARTERWORD)
                                {
                                    self.char_warning(f, self.pdf_fonts.tmp_int());
                                    break 'l22;
                                }
                                c = self.pdf_fonts.tmp_int();
                                break 'l70;
                            }
                            SET_RULE | PUT_RULE => {
                                self.dvi.rule_ht = self
                                    .packet_scaled(4, self.fonts.font_size[vf_f.index()])?;
                                self.dvi.rule_wd = self
                                    .packet_scaled(4, self.fonts.font_size[vf_f.index()])?;
                                if self.dvi.rule_wd > 0 && self.dvi.rule_ht > 0 {
                                    self.pdf_set_rule(
                                        self.dvi.cur_h,
                                        self.dvi.cur_v,
                                        self.dvi.rule_wd,
                                        self.dvi.rule_ht,
                                    )?;
                                    if cmd == SET_RULE {
                                        self.dvi.cur_h += self.dvi.rule_wd;
                                    }
                                }
                            }
                            RIGHT1 | 144 | 145 | 146 => {
                                self.dvi.cur_h = self.dvi.cur_h
                                    + self
                                        .packet_scaled(
                                            cmd - 142,
                                            self.fonts.font_size[vf_f.index()],
                                        )?;
                            }
                            W0 | W1 | 149 | 150 | 151 => {
                                if cmd > W0 {
                                    w = self
                                        .packet_scaled(
                                            cmd - W0,
                                            self.fonts.font_size[vf_f.index()],
                                        )?;
                                }
                                self.dvi.cur_h += w;
                            }
                            X0 | X1 | 154 | 155 | 156 => {
                                if cmd > X0 {
                                    x = self
                                        .packet_scaled(
                                            cmd - X0,
                                            self.fonts.font_size[vf_f.index()],
                                        )?;
                                }
                                self.dvi.cur_h += x;
                            }
                            DOWN1 | 158 | 159 | 160 => {
                                self.dvi.cur_v = self.dvi.cur_v
                                    + self
                                        .packet_scaled(
                                            cmd - 156,
                                            self.fonts.font_size[vf_f.index()],
                                        )?;
                            }
                            Y0 | Y1 | 163 | 164 | 165 => {
                                if cmd > Y0 {
                                    y = self
                                        .packet_scaled(
                                            cmd - Y0,
                                            self.fonts.font_size[vf_f.index()],
                                        )?;
                                }
                                self.dvi.cur_v += y;
                            }
                            Z0 | Z1 | 168 | 169 | 170 => {
                                if cmd > Z0 {
                                    z = self
                                        .packet_scaled(
                                            cmd - Z0,
                                            self.fonts.font_size[vf_f.index()],
                                        )?;
                                }
                                self.dvi.cur_v += z;
                            }
                            XXX1 | 240 | 241 | 242 => {
                                let t2 = self.packet_read_unsigned(cmd - 238)?;
                                self.pdf_fonts.set_tmp_int(t2);
                                if self.strings.pool_ptr + self.pdf_fonts.tmp_int()
                                    > POOL_SIZE
                                {
                                    return Err(
                                        Exit::Overflow(
                                            StrNumber(259),
                                            POOL_SIZE - self.strings.init_pool_ptr.0,
                                        ),
                                    );
                                }
                                while self.pdf_fonts.tmp_int() > 0 {
                                    self.pdf_fonts.set_tmp_int(self.pdf_fonts.tmp_int() - 1);
                                    self.strings.str_pool[self.strings.pool_ptr.index()] = self
                                        .packet_byte() as u8;
                                    self.strings.pool_ptr += 1;
                                }
                                s = self.strings.make_string()?;
                                self.literal(s, 3, false)?;
                                self.strings.flush_str(s);
                            }
                            _ => {
                                return Err(
                                    Exit::PdfError(StrNumber(1090), StrNumber(1118)),
                                );
                            }
                        };
                    };
                    break 'l22;
                };
                if self.fonts.font_bc[f.index()] as i32 <= c
                    && c <= self.fonts.font_ec[f.index()] as i32
                    && self
                        .fonts
                        .font_info[(self.fonts.char_base[f.index()] + c) as usize]
                        .qqqq_b0() > MIN_QUARTERWORD
                {
                    if self.pdf_fonts.pdf_font_type[f.index()] as i32 == NEW_FONT_TYPE {
                        self.do_vf(f)?;
                    }
                    if self.pdf_fonts.pdf_font_type[f.index()] as i32
                        == VIRTUAL_FONT_TYPE
                    {
                        self.do_vf_packet(f, c)?;
                    } else {
                        self.pdf_begin_string(f)?;
                        self.pdf_print_char(f, c)?;
                        self.adv_char_width(f, c)?;
                    };
                } else {
                    self.char_warning(f, c);
                };
                if char_move {
                    self.dvi.cur_h
                        += Scaled(
                            self
                                .fonts
                                .font_info[(self.fonts.width_base[f.index()]
                                    + self
                                        .fonts
                                        .font_info[(self.fonts.char_base[f.index()] + c) as usize]
                                        .qqqq_b0()) as usize]
                                .int(),
                        );
                }
            };
        }
        self.pop_packet_state();
        self.dvi.cur_v = save_cur_v;
        self.dvi.cur_h = save_cur_h;
        self.pdf_fonts.vf_cur_s -= 1;
        Ok(())
    }
}
