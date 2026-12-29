//! Part 32a: pdfTeX basic
//!
//! # §678
//!
//! Initialize pdfTeX’s parameters to some useful
//! default value.  Helpful in case one forgets to set them during `INITEX` run.
//!
//! # §681
//!
//! Sometimes it is necessary to allocate memory for PDF output that cannot
//! be deallocated then, so we use `pdf_mem` for this purpose.
//!
//! # §684
//!
//! pdfTeX declares its tables as pointers and leaves it to tex.ch to give
//! them room. Here they get it once, with the sizes that tex.ch chooses, and the
//! tables that have an entry for every font get the starting values that tex.ch
//! gives them.
use super::*;
/// Min size of the `pdf_mem` array.
///
/// §681
pub const INF_PDF_MEM_SIZE: i32 = 10000;
/// Max size of the `pdf_mem` array.
///
/// §681
pub const SUP_PDF_MEM_SIZE: i32 = 10000000;
impl Tex {
    /// §679
    pub fn flushable(&self, p: i32) -> bool {
        p == self.str_ptr - 1
    }
    /// §679
    pub fn is_valid_char(&self, p: i32) -> bool {
        self.font_bc[self.f as usize] as i32 <= p
            && p <= self.font_ec[self.f as usize] as i32
            && self
                .font_info[(self.char_base[self.f as usize] + p) as usize]
                .qqqq_b0() > MIN_QUARTERWORD
    }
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
    pub fn get_nullfont(&mut self) -> i32 {
        let mut ret: i32 = 0;
        ret = FONT_BASE;
        ret
    }
    /// §679
    pub fn get_fontbase(&mut self) -> i32 {
        let mut ret: i32 = 0;
        ret = FONT_BASE;
        ret
    }
    /// §679
    pub fn get_nullcs(&mut self) -> i32 {
        let mut ret: i32 = 0;
        ret = NULL_CS;
        ret
    }
    /// §679
    pub fn get_nullptr(&mut self) -> i32 {
        let mut ret: i32 = 0;
        ret = 0;
        ret
    }
    /// §679
    pub fn get_tex_int(&mut self, mut code: i32) -> i32 {
        let mut ret: i32 = 0;
        ret = self.int_par(code);
        ret
    }
    /// §679
    pub fn get_tex_dimen(&mut self, mut code: i32) -> i32 {
        let mut ret: i32 = 0;
        ret = self.dimen_par(code);
        ret
    }
    /// §679
    pub fn get_x_height(&mut self, mut f: i32) -> i32 {
        let mut ret: i32 = 0;
        ret = self
            .font_info[(X_HEIGHT_CODE + self.param_base[f as usize]) as usize]
            .int();
        ret
    }
    /// §679
    pub fn get_charwidth(&mut self, mut f: i32, mut c: i32) -> i32 {
        let mut ret: i32 = 0;
        if self.font_bc[f as usize] as i32 <= c
            && c <= self.font_ec[f as usize] as i32
            && self.font_info[(self.char_base[f as usize] + c) as usize].qqqq_b0()
                > MIN_QUARTERWORD
        {
            ret = self
                .font_info[(self.width_base[f as usize]
                    + self
                        .font_info[(self.char_base[f as usize] + c) as usize]
                        .qqqq_b0()) as usize]
                .int();
        } else {
            ret = 0;
        };
        ret
    }
    /// §679
    pub fn get_charheight(&mut self, mut f: i32, mut c: i32) -> i32 {
        let mut ret: i32 = 0;
        if self.font_bc[f as usize] as i32 <= c
            && c <= self.font_ec[f as usize] as i32
            && self.font_info[(self.char_base[f as usize] + c) as usize].qqqq_b0()
                > MIN_QUARTERWORD
        {
            ret = self
                .font_info[(self.height_base[f as usize]
                    + self
                        .font_info[(self.char_base[f as usize] + c) as usize]
                        .qqqq_b1() / 16) as usize]
                .int();
        } else {
            ret = 0;
        };
        ret
    }
    /// §679
    pub fn get_chardepth(&mut self, mut f: i32, mut c: i32) -> i32 {
        let mut ret: i32 = 0;
        if self.font_bc[f as usize] as i32 <= c
            && c <= self.font_ec[f as usize] as i32
            && self.font_info[(self.char_base[f as usize] + c) as usize].qqqq_b0()
                > MIN_QUARTERWORD
        {
            ret = self
                .font_info[(self.depth_base[f as usize]
                    + self
                        .font_info[(self.char_base[f as usize] + c) as usize]
                        .qqqq_b1() % 16) as usize]
                .int();
        } else {
            ret = 0;
        };
        ret
    }
    /// §679
    pub fn get_quad(&mut self, mut f: i32) -> i32 {
        let mut ret: i32 = 0;
        ret = self
            .font_info[(QUAD_CODE + self.param_base[f as usize]) as usize]
            .int();
        ret
    }
    /// §679
    pub fn get_slant(&mut self, mut f: i32) -> i32 {
        let mut ret: i32 = 0;
        ret = self
            .font_info[(SLANT_CODE + self.param_base[f as usize]) as usize]
            .int();
        ret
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
        self.font_in_short_display = FONT_BASE;
        if p == 0 {
            return;
        }
        while p > MEM_MIN {
            if self.is_char_node(p) {
                if p <= self.mem_end {
                    if self.type_(p) != self.font_in_short_display {
                        if self.type_(p) < FONT_BASE || self.type_(p) > FONT_MAX {
                            self.print_char(42);
                        } else {
                            self.print_font_identifier(self.type_(p));
                        };
                        self.print_char(32);
                        self.font_in_short_display = self.type_(p);
                    }
                    self.print(self.subtype(p));
                }
            } else {
                if self.type_(p) == GLUE_NODE || self.type_(p) == DISC_NODE
                    || self.type_(p) == PENALTY_NODE
                    || self.type_(p) == KERN_NODE && self.subtype(p) == EXPLICIT
                {
                    i += 1;
                }
                if i >= m {
                    return;
                }
                if self.type_(p) == DISC_NODE {
                    self.print(124);
                    self.short_display(self.llink(p));
                    self.print(124);
                    self.short_display(self.rlink(p));
                    self.print(124);
                    n = self.subtype(p);
                    while n > 0 {
                        if self.link(p) != 0 {
                            p = self.link(p);
                        }
                        n -= 1;
                    }
                } else {
                    match self.type_(p) {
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
                            if self.llink(p) != MEM_BOT {
                                self.print_char(32);
                            }
                        }
                        MATH_NODE => {
                            if self.subtype(p) >= L_CODE {
                                self.print(315);
                            } else {
                                self.print_char(36);
                            };
                        }
                        LIGATURE_NODE => {
                            self.short_display(self.lig_ptr(p));
                        }
                        DISC_NODE => {
                            self.short_display(self.llink(p));
                            self.short_display(self.rlink(p));
                            n = self.subtype(p);
                            while n > 0 {
                                if self.link(p) != 0 {
                                    p = self.link(p);
                                }
                                n -= 1;
                            }
                        }
                        _ => {}
                    };
                };
            };
            p = self.link(p);
            if p == 0 {
                return;
            }
        }
        self.term_out.flush();
    }
    /// Allocate `s` words in `pdf_mem`.
    ///
    /// We use `pdf_get_mem` to allocate memory in `pdf_mem`.
    ///
    /// §685
    pub fn pdf_get_mem(&mut self, mut s: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut a: i32 = 0;
        if s > SUP_PDF_MEM_SIZE - self.pdf_mem_ptr {
            self.overflow(993, self.pdf_mem_size);
        }
        if self.pdf_mem_ptr + s > self.pdf_mem_size {
            a = self.pdf_mem_size / 5;
            if self.pdf_mem_ptr + s > self.pdf_mem_size + a {
                self.pdf_mem_size = self.pdf_mem_ptr + s;
            } else if self.pdf_mem_size < SUP_PDF_MEM_SIZE - a {
                self.pdf_mem_size += a;
            } else {
                self.pdf_mem_size = SUP_PDF_MEM_SIZE;
            };
            self.pdf_mem = resized(
                take(&mut self.pdf_mem),
                (self.pdf_mem_size + 1) as usize,
            );
        }
        ret = self.pdf_mem_ptr;
        self.pdf_mem_ptr += s;
        ret
    }
}
