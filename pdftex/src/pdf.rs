//! The memory for PDF.
//!
//! Methods of [`Tex`]:
//!
//! - [`is_valid_char`](crate::Tex::is_valid_char)
//! - [`short_display_n`](crate::Tex::short_display_n): Prints highlights of list `p`.
//! - [`pdf_get_mem`](crate::Tex::pdf_get_mem): Allocate `s` words in `pdf_mem`.
//!
//! # pdfTeX basic
//!
//! Part 32a of the book, §678 to §685.
//!
//! ## §678
//!
//! Initialize pdfTeX’s parameters to some useful
//! default value.  Helpful in case one forgets to set them during `INITEX` run.
//!
//! ## §681
//!
//! Sometimes it is necessary to allocate memory for PDF output that cannot
//! be deallocated then, so we use [`pdf_mem`] for this purpose.
//!
//! ## §684
//!
//! pdfTeX declares its tables as pointers and leaves it to tex.ch to give
//! them room. Here they get it once, with the sizes that tex.ch chooses, and the
//! tables that have an entry for every font get the starting values that tex.ch
//! gives them.
//!
//! [`pdf_mem`]: field@crate::pdf::PdfMemory::pdf_mem

use crate::Tex;
use crate::config::{FONT_BASE, FONT_MAX, MEM_BOT, MEM_MIN};
use crate::strings::{StrNumber, StringPool};
use crate::arith::Scaled;
use crate::memory::Pointer;
use crate::memory::word::MIN_QUARTERWORD;
use crate::memory::nodes::*;
use crate::equivalents::{Equivalents, NULL_CS};
use crate::fonts::{Fonts, InternalFontNumber, QUAD_CODE, SLANT_CODE, X_HEIGHT_CODE};
use pascal_rt::{resized, take, zero};

pub mod output;
pub mod page;
pub mod objects;
pub mod fonts;
pub mod ship;

/// Min size of the [`pdf_mem`] array.
///
/// §681
///
/// [`pdf_mem`]: field@crate::pdf::PdfMemory::pdf_mem
pub const INF_PDF_MEM_SIZE: i32 = 10000;

/// Max size of the [`pdf_mem`] array.
///
/// §681
///
/// [`pdf_mem`]: field@crate::pdf::PdfMemory::pdf_mem
pub const SUP_PDF_MEM_SIZE: i32 = 10000000;

/// The memory for PDF.
pub struct PdfMemory {
    /// §682
    pub pdf_mem_size: i32,
    /// §682
    pub pdf_mem: Box<[i32]>,
    /// §682
    pub pdf_mem_ptr: i32,
}

impl Default for PdfMemory {
    fn default() -> Self {
        PdfMemory {
            pdf_mem_size: 0,
            pdf_mem: zero(),
            pdf_mem_ptr: 0,
        }
    }
}

impl Equivalents {
    /// The subroutines define the corresponding macros so we can use them
    /// in C.
    ///
    /// §679
    pub fn get_pdf_compress_level(&mut self) -> i32 {
        let mut ret: i32 = 0;
        ret = self.pdf_compress_level();
        ret
    }

    /// §679
    pub fn get_pdf_suppress_warning_dup_map(&mut self) -> i32 {
        let mut ret: i32 = 0;
        ret = self.pdf_suppress_warning_dup_map();
        ret
    }

    /// §679
    pub fn get_pdf_suppress_warning_page_group(&mut self) -> i32 {
        let mut ret: i32 = 0;
        ret = self.pdf_suppress_warning_page_group();
        ret
    }

    /// §679
    pub fn get_pdf_suppress_ptex_info(&mut self) -> i32 {
        let mut ret: i32 = 0;
        ret = self.pdf_suppress_ptex_info();
        ret
    }

    /// §679
    pub fn get_pdf_omit_charset(&mut self) -> i32 {
        let mut ret: i32 = 0;
        ret = self.pdf_omit_charset();
        ret
    }

    /// §679
    pub fn get_ptex_use_underscore(&mut self) -> bool {
        let mut ret: bool = false;
        ret = self.pdf_ptex_use_underscore() > 0 || self.pdf_major_version() >= 2;
        ret
    }

    /// §679
    pub fn get_tex_int(&mut self, mut code: i32) -> i32 {
        let mut ret: i32 = 0;
        ret = self.int_par(code);
        ret
    }

    /// §679
    pub fn get_tex_dimen(&mut self, mut code: i32) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        ret = self.dimen_par(code);
        ret
    }
}

impl Fonts {
    /// §679
    pub fn get_x_height(&mut self, mut f: InternalFontNumber) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        ret = Scaled(
            self.font_info[(X_HEIGHT_CODE + self.param_base[f.index()]) as usize].int(),
        );
        ret
    }

    /// §679
    pub fn get_charwidth(&mut self, mut f: InternalFontNumber, mut c: i32) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        if self.font_bc[f.index()] as i32 <= c && c <= self.font_ec[f.index()] as i32
            && self.font_info[(self.char_base[f.index()] + c) as usize].qqqq_b0()
                > MIN_QUARTERWORD
        {
            ret = Scaled(
                self
                    .font_info[(self.width_base[f.index()]
                        + self
                            .font_info[(self.char_base[f.index()] + c) as usize]
                            .qqqq_b0()) as usize]
                    .int(),
            );
        } else {
            ret = Scaled(0);
        };
        ret
    }

    /// §679
    pub fn get_charheight(&mut self, mut f: InternalFontNumber, mut c: i32) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        if self.font_bc[f.index()] as i32 <= c && c <= self.font_ec[f.index()] as i32
            && self.font_info[(self.char_base[f.index()] + c) as usize].qqqq_b0()
                > MIN_QUARTERWORD
        {
            ret = Scaled(
                self
                    .font_info[(self.height_base[f.index()]
                        + self
                            .font_info[(self.char_base[f.index()] + c) as usize]
                            .qqqq_b1() / 16) as usize]
                    .int(),
            );
        } else {
            ret = Scaled(0);
        };
        ret
    }

    /// §679
    pub fn get_chardepth(&mut self, mut f: InternalFontNumber, mut c: i32) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        if self.font_bc[f.index()] as i32 <= c && c <= self.font_ec[f.index()] as i32
            && self.font_info[(self.char_base[f.index()] + c) as usize].qqqq_b0()
                > MIN_QUARTERWORD
        {
            ret = Scaled(
                self
                    .font_info[(self.depth_base[f.index()]
                        + self
                            .font_info[(self.char_base[f.index()] + c) as usize]
                            .qqqq_b1() % 16) as usize]
                    .int(),
            );
        } else {
            ret = Scaled(0);
        };
        ret
    }

    /// §679
    pub fn get_quad(&mut self, mut f: InternalFontNumber) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        ret = Scaled(
            self.font_info[(QUAD_CODE + self.param_base[f.index()]) as usize].int(),
        );
        ret
    }

    /// §679
    pub fn get_slant(&mut self, mut f: InternalFontNumber) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        ret = Scaled(
            self.font_info[(SLANT_CODE + self.param_base[f.index()]) as usize].int(),
        );
        ret
    }
}

impl StringPool {
    /// §679
    pub fn flushable(&self, p: StrNumber) -> bool {
        p == self.str_ptr - 1
    }
}

/// §679
pub fn get_nullfont() -> InternalFontNumber {
    let mut ret: InternalFontNumber = InternalFontNumber(0);
    ret = InternalFontNumber(FONT_BASE);
    ret
}

/// §679
pub fn get_fontbase() -> InternalFontNumber {
    let mut ret: InternalFontNumber = InternalFontNumber(0);
    ret = InternalFontNumber(FONT_BASE);
    ret
}

/// §679
pub fn get_nullcs() -> Pointer {
    let mut ret: Pointer = Pointer(0);
    ret = Pointer(NULL_CS);
    ret
}

/// §679
pub fn get_nullptr() -> Pointer {
    let mut ret: Pointer = Pointer(0);
    ret = Pointer(0);
    ret
}

/// # The memory for PDF
///
/// See [`pdf`](crate::pdf).
impl Tex {
    /// §679
    pub fn is_valid_char(&self, p: i32) -> bool {
        self.fonts.font_bc[self.dvi.f.index()] as i32 <= p
            && p <= self.fonts.font_ec[self.dvi.f.index()] as i32
            && self
                .fonts
                .font_info[(self.fonts.char_base[self.dvi.f.index()] + p) as usize]
                .qqqq_b0() > MIN_QUARTERWORD
    }

    /// Prints highlights of list `p`.
    ///
    /// Helper for debugging purposes:
    ///
    /// §680
    pub fn short_display_n(&mut self, mut p: i32, mut m: i32) {
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        i = 0;
        self.display.font_in_short_display = FONT_BASE;
        if p == 0 {
            return;
        }
        while p > MEM_MIN {
            if self.memory.is_char_node(Pointer(p)) {
                if p <= self.memory.mem_end.0 {
                    if self.memory.type_(Pointer(p)).0
                        != self.display.font_in_short_display
                    {
                        if self.memory.type_(Pointer(p)) < FONT_BASE
                            || self.memory.type_(Pointer(p)) > FONT_MAX
                        {
                            self.print_char(42);
                        } else {
                            self.print_font_identifier(
                                InternalFontNumber(self.memory.type_(Pointer(p)).0),
                            );
                        };
                        self.print_char(32);
                        self.display.font_in_short_display = self
                            .memory
                            .type_(Pointer(p))
                            .0;
                    }
                    self.print(self.memory.subtype(Pointer(p)));
                }
            } else {
                if self.memory.type_(Pointer(p)) == GLUE_NODE
                    || self.memory.type_(Pointer(p)) == DISC_NODE
                    || self.memory.type_(Pointer(p)) == PENALTY_NODE
                    || self.memory.type_(Pointer(p)) == KERN_NODE
                        && self.memory.subtype(Pointer(p)) == EXPLICIT
                {
                    i += 1;
                }
                if i >= m {
                    return;
                }
                if self.memory.type_(Pointer(p)) == DISC_NODE {
                    self.print(124);
                    self.short_display(self.memory.llink(Pointer(p)).0);
                    self.print(124);
                    self.short_display(self.memory.rlink(Pointer(p)).0);
                    self.print(124);
                    n = self.memory.subtype(Pointer(p));
                    while n > 0 {
                        if self.memory.link(Pointer(p)) != 0 {
                            p = self.memory.link(Pointer(p)).0;
                        }
                        n -= 1;
                    }
                } else {
                    match self.memory.type_(Pointer(p)) {
                        HLIST_NODE
                        | VLIST_NODE
                        | INS_NODE
                        | WHATSIT_NODE
                        | MARK_NODE
                        | ADJUST_NODE
                        | UNSET_NODE => {
                            self.print(315);
                        }
                        RULE_NODE => {
                            self.print_char(124);
                        }
                        GLUE_NODE => {
                            if self.memory.llink(Pointer(p)) != MEM_BOT {
                                self.print_char(32);
                            }
                        }
                        MATH_NODE => {
                            if self.memory.subtype(Pointer(p)) >= L_CODE {
                                self.print(315);
                            } else {
                                self.print_char(36);
                            };
                        }
                        LIGATURE_NODE => {
                            self.short_display(self.memory.lig_ptr(Pointer(p)).0);
                        }
                        DISC_NODE => {
                            self.short_display(self.memory.llink(Pointer(p)).0);
                            self.short_display(self.memory.rlink(Pointer(p)).0);
                            n = self.memory.subtype(Pointer(p));
                            while n > 0 {
                                if self.memory.link(Pointer(p)) != 0 {
                                    p = self.memory.link(Pointer(p)).0;
                                }
                                n -= 1;
                            }
                        }
                        _ => {}
                    };
                };
            };
            p = self.memory.link(Pointer(p)).0;
            if p == 0 {
                return;
            }
        }
        self.printer.term_out.flush();
    }

    /// Allocate `s` words in [`pdf_mem`].
    ///
    /// We use `pdf_get_mem` to allocate memory in [`pdf_mem`].
    ///
    /// §685
    ///
    /// [`pdf_mem`]: field@crate::pdf::PdfMemory::pdf_mem
    pub fn pdf_get_mem(&mut self, mut s: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut a: i32 = 0;
        if s > SUP_PDF_MEM_SIZE - self.pdf_memory.pdf_mem_ptr {
            self.overflow(StrNumber(993), self.pdf_memory.pdf_mem_size);
        }
        if self.pdf_memory.pdf_mem_ptr + s > self.pdf_memory.pdf_mem_size {
            a = self.pdf_memory.pdf_mem_size / 5;
            if self.pdf_memory.pdf_mem_ptr + s > self.pdf_memory.pdf_mem_size + a {
                self.pdf_memory.pdf_mem_size = self.pdf_memory.pdf_mem_ptr + s;
            } else if self.pdf_memory.pdf_mem_size < SUP_PDF_MEM_SIZE - a {
                self.pdf_memory.pdf_mem_size += a;
            } else {
                self.pdf_memory.pdf_mem_size = SUP_PDF_MEM_SIZE;
            };
            self.pdf_memory.pdf_mem = resized(
                take(&mut self.pdf_memory.pdf_mem),
                (self.pdf_memory.pdf_mem_size + 1) as usize,
            );
        }
        ret = self.pdf_memory.pdf_mem_ptr;
        self.pdf_memory.pdf_mem_ptr += s;
        ret
    }
}
