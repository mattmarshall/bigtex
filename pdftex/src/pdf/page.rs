//! The description of a page.
//!
//! Methods of [`Tex`]:
//!
//! - [`pdf_set_origin`](crate::Tex::pdf_set_origin): Set the origin to `h`, `v`.
//! - [`pdf_set_origin_temp`](crate::Tex::pdf_set_origin_temp): Set the origin to `h`, `v` inside group.
//! - [`pdf_end_string`](crate::Tex::pdf_end_string): End the current string.
//! - [`pdf_end_string_nl`](crate::Tex::pdf_end_string_nl): End the current string, with new-line.
//! - [`pdf_set_text_pos`](crate::Tex::pdf_set_text_pos): Set the next starting point for text to `cur_h`, `cur_v`.
//! - [`pdf_use_font`](crate::Tex::pdf_use_font): Mark `f` as a used font; set `font_used[f]`, `pdf_font_size[f]` and `pdf_font_num[f]`.
//! - [`pdf_init_font`](crate::Tex::pdf_init_font): Create a font object.
//! - [`pdf_init_font_cur_val`](crate::Tex::pdf_init_font_cur_val)
//! - [`pdf_set_font`](crate::Tex::pdf_set_font): Set the actual font on PDF page.
//! - [`pdf_begin_text`](crate::Tex::pdf_begin_text): Begin a text section.
//! - [`pdf_read_dummy_font`](crate::Tex::pdf_read_dummy_font)
//! - [`pdf_insert_interword_space`](crate::Tex::pdf_insert_interword_space): Insert an artificial interword space.
//! - [`pdf_begin_string`](crate::Tex::pdf_begin_string): Begin to draw a string.
//! - [`pdf_insert_fake_space`](crate::Tex::pdf_insert_fake_space)
//! - [`pdf_end_text`](crate::Tex::pdf_end_text): End a text section.
//! - [`pdf_set_rule`](crate::Tex::pdf_set_rule): Draw a rule.
//! - [`pdf_rectangle`](crate::Tex::pdf_rectangle): Output a rectangle specification to PDF file.
//! - [`literal`](crate::Tex::literal)
//!
//! # PDF page description
//!
//! Part 32c of the book, §698 to §700.

use crate::Tex;
use crate::config::FONT_BASE;
use crate::system::External;
use crate::strings::{PoolPointer, StrNumber, StringPool};
use crate::arith::Scaled;
use crate::print::Printer;
use crate::errors::Exit;
use crate::memory::Pointer;
use crate::equivalents::{Equivalents, NULL_CS};
use crate::fonts::{InternalFontNumber, SPACE_CODE, SPACE_SHRINK_CODE};
use crate::pdf::output::PDF_OP_BUF_SIZE;
use crate::pdf::fonts::PdfFonts;

/// The description of a page.
pub struct PdfPage {
    /// The current font in PDF output page.
    ///
    /// §698
    pub pdf_f: InternalFontNumber,
    /// Current horizontal coordinate in PDF output page.
    ///
    /// §698
    pub pdf_h: Scaled,
    /// Current vertical coordinate in PDF output page.
    ///
    /// §698
    pub pdf_v: Scaled,
    /// Horizontal coordinate in PDF output page just before `TJ` array start.
    ///
    /// §698
    pub pdf_tj_start_h: Scaled,
    /// Horizontal [`cur_h`] offset from [`pdf_tj_start_h`].
    ///
    /// §698
    ///
    /// [`cur_h`]: field@crate::dvi::ship::DviWriter::cur_h
    /// [`pdf_tj_start_h`]: field@crate::pdf::page::PdfPage::pdf_tj_start_h
    pub cur_delta_h: Scaled,
    /// Horizontal offset from [`pdf_tj_start_h`].
    ///
    /// §698
    ///
    /// [`pdf_tj_start_h`]: field@crate::pdf::page::PdfPage::pdf_tj_start_h
    pub pdf_delta_h: Scaled,
    /// Current horizontal origin in PDF output page.
    ///
    /// §698
    pub pdf_origin_h: Scaled,
    /// Current vertical origin in PDF output page.
    ///
    /// §698
    pub pdf_origin_v: Scaled,
    /// We are writing string to PDF file?
    ///
    /// §698
    pub pdf_doing_string: bool,
    /// We are writing text section to PDF file?
    ///
    /// §698
    pub pdf_doing_text: bool,
    /// §698
    pub min_bp_val: Scaled,
    /// (TJ array system).
    ///
    /// §698
    pub min_font_val: Scaled,
    /// §698
    pub fixed_pk_resolution: i32,
    /// §698
    pub fixed_decimal_digits: i32,
    /// §698
    pub fixed_gen_tounicode: i32,
    /// §698
    pub fixed_inclusion_copy_font: i32,
    /// §698
    pub pk_scale_factor: i32,
    /// §698
    pub pdf_output_option: i32,
    /// §698
    pub pdf_output_value: i32,
    /// §698
    pub pdf_draftmode_option: i32,
    /// §698
    pub pdf_draftmode_value: i32,
    /// `a` value of the current text matrix, i.e., the current horizontal scaling factor.
    ///
    /// §698
    pub pdf_cur_tm_a: i32,
    /// Last font in PDF output page; this can differ from [`pdf_f`].
    ///
    /// §698
    ///
    /// [`pdf_f`]: field@crate::pdf::page::PdfPage::pdf_f
    pub pdf_last_f: InternalFontNumber,
    /// Last font size in PDF output page.
    ///
    /// §698
    pub pdf_last_fs: InternalFontNumber,
    /// Font used to insert artificial interword spaces.
    ///
    /// §698
    pub pdf_dummy_font: InternalFontNumber,
}

impl Default for PdfPage {
    fn default() -> Self {
        PdfPage {
            pdf_f: InternalFontNumber(0),
            pdf_h: Scaled(0),
            pdf_v: Scaled(0),
            pdf_tj_start_h: Scaled(0),
            cur_delta_h: Scaled(0),
            pdf_delta_h: Scaled(0),
            pdf_origin_h: Scaled(0),
            pdf_origin_v: Scaled(0),
            pdf_doing_string: false,
            pdf_doing_text: false,
            min_bp_val: Scaled(0),
            min_font_val: Scaled(0),
            fixed_pk_resolution: 0,
            fixed_decimal_digits: 0,
            fixed_gen_tounicode: 0,
            fixed_inclusion_copy_font: 0,
            pk_scale_factor: 0,
            pdf_output_option: 0,
            pdf_output_value: 0,
            pdf_draftmode_option: 0,
            pdf_draftmode_value: 0,
            pdf_cur_tm_a: 0,
            pdf_last_f: InternalFontNumber(0),
            pdf_last_fs: InternalFontNumber(0),
            pdf_dummy_font: InternalFontNumber(0),
        }
    }
}

impl PdfFonts {
    /// Return `pdf_font_expand_ratio[f]` if f is auto-expanded, 0 otherwise.
    ///
    /// §699
    pub fn get_font_auto_expand_ratio(&mut self, mut f: InternalFontNumber) -> i32 {
        let mut ret: i32 = 0;
        if self.pdf_font_auto_expand[f.index()] {
            ret = self.pdf_font_expand_ratio[f.index()];
        } else {
            ret = 0;
        };
        ret
    }
}

impl PdfPage {
    /// Convert `x`-coordinate from `DVI` to PDF.
    ///
    /// §698
    pub fn pdf_x(&self, p: Scaled) -> Scaled {
        p - self.pdf_origin_h
    }
}

impl StringPool {
    /// §700
    pub fn slow_print_substr(
        &mut self,
        mut s: i32,
        mut max_len: i32,
        equivalents: &mut Equivalents,
        printer: &mut Printer,
    ) {
        let mut j: PoolPointer = PoolPointer(0);
        if s >= self.str_ptr.0 || s < 256 {
            printer.print(s, equivalents, self);
        } else {
            j = self.str_start[s as usize];
            while j < self.str_start[(s + 1) as usize]
                && j <= self.str_start[s as usize] + max_len
            {
                printer.print(self.str_pool[j.index()] as i32, equivalents, self);
                j += 1;
            }
        };
        if j < self.str_start[(s + 1) as usize] {
            printer.print(279, equivalents, self);
        }
    }
}

/// # The description of a page
///
/// See [`pdf::page`](crate::pdf::page).
impl Tex {
    /// Set the origin to `h`, `v`.
    ///
    /// Following procedures implement low-level subroutines to convert TeX
    /// internal structures to PDF page description.
    ///
    /// §699
    pub fn pdf_set_origin(&mut self, mut h: Scaled, mut v: Scaled) -> Result<(), Exit> {
        if (h - self.pdf_page.pdf_origin_h).abs() >= self.pdf_page.min_bp_val
            || (v - self.pdf_page.pdf_origin_v).abs() >= self.pdf_page.min_bp_val
        {
            self.pdf_print(StrNumber(1022))?;
            self.pdf_print_bp(h - self.pdf_page.pdf_origin_h)?;
            self.pdf_page.pdf_origin_h += Scaled(self.pdf_output.scaled_out);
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
            self.pdf_print_bp(self.pdf_page.pdf_origin_v - v)?;
            self.pdf_page.pdf_origin_v -= Scaled(self.pdf_output.scaled_out);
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
        }
        self.pdf_page.pdf_h = self.pdf_page.pdf_origin_h;
        self.pdf_page.pdf_tj_start_h = self.pdf_page.pdf_h;
        self.pdf_page.pdf_v = self.pdf_page.pdf_origin_v;
        Ok(())
    }

    /// Set the origin to `h`, `v` inside group.
    ///
    /// §699
    pub fn pdf_set_origin_temp(
        &mut self,
        mut h: Scaled,
        mut v: Scaled,
    ) -> Result<(), Exit> {
        if (h - self.pdf_page.pdf_origin_h).abs() >= self.pdf_page.min_bp_val
            || (v - self.pdf_page.pdf_origin_v).abs() >= self.pdf_page.min_bp_val
        {
            self.pdf_print(StrNumber(1022))?;
            self.pdf_print_bp(h - self.pdf_page.pdf_origin_h)?;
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
            self.pdf_print_bp(self.pdf_page.pdf_origin_v - v)?;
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
        }
        Ok(())
    }

    /// End the current string.
    ///
    /// §699
    pub fn pdf_end_string(&mut self) -> Result<(), Exit> {
        if self.pdf_page.pdf_doing_string {
            self.pdf_print(StrNumber(1024))?;
            self.pdf_page.pdf_doing_string = false;
        }
        Ok(())
    }

    /// End the current string, with new-line.
    ///
    /// §699
    pub fn pdf_end_string_nl(&mut self) -> Result<(), Exit> {
        if self.pdf_page.pdf_doing_string {
            self.pdf_print(StrNumber(1024))?;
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
            self.pdf_page.pdf_doing_string = false;
        }
        Ok(())
    }

    /// Set the next starting point for text to [`cur_h`], [`cur_v`].
    ///
    /// §699
    ///
    /// [`cur_h`]: field@crate::dvi::ship::DviWriter::cur_h
    /// [`cur_v`]: field@crate::dvi::ship::DviWriter::cur_v
    pub fn pdf_set_text_pos(
        &mut self,
        mut v: Scaled,
        mut v_out: Scaled,
        mut f: InternalFontNumber,
    ) -> Result<(), Exit> {
        let mut pdf_new_tm_a: i32 = 0;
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
        pdf_new_tm_a = self.pdf_fonts.get_font_auto_expand_ratio(f);
        if pdf_new_tm_a != 0 || pdf_new_tm_a == 0 && self.pdf_page.pdf_cur_tm_a != 0 {
            self.pdf_print_real(1000 + pdf_new_tm_a, 3)?;
            self.pdf_print(StrNumber(1025))?;
            self.pdf_print_bp(self.dvi.cur_h - self.pdf_page.pdf_origin_h)?;
            self.pdf_page.pdf_h = self.pdf_page.pdf_origin_h
                + Scaled(self.pdf_output.scaled_out);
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
            self.pdf_page.pdf_v = self.pdf_page.pdf_origin_v
                - Scaled(self.pdf_output.scaled_out);
            self.pdf_print(StrNumber(1026))?;
            self.pdf_page.pdf_cur_tm_a = pdf_new_tm_a;
            self.pdfassert(self.pdf_page.pdf_cur_tm_a > -1000);
        } else {
            self.pdf_print_bp(self.dvi.cur_h - self.pdf_page.pdf_tj_start_h)?;
            self.pdf_page.pdf_h = self.pdf_page.pdf_tj_start_h
                + Scaled(self.pdf_output.scaled_out);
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
            self.pdf_print_real(v.0, self.pdf_page.fixed_decimal_digits)?;
            self.pdf_page.pdf_v -= v_out;
            self.pdf_print(StrNumber(1027))?;
        };
        self.pdf_page.pdf_tj_start_h = self.pdf_page.pdf_h;
        self.pdf_page.pdf_delta_h = Scaled(0);
        Ok(())
    }

    /// Mark `f` as a used font; set `font_used[f]`, `pdf_font_size[f]` and `pdf_font_num[f]`.
    ///
    /// §699
    pub fn pdf_use_font(
        &mut self,
        mut f: InternalFontNumber,
        mut fontnum: i32,
    ) -> Result<(), Exit> {
        if self
            .pdf_output
            .divide_scaled(
                self.fonts.font_size[f.index()],
                self.pdf_output.one_hundred_bp,
                6,
            )?
            .0 != 0
        {}
        self.pdf_fonts.pdf_font_size[f.index()] = Scaled(self.pdf_output.scaled_out);
        self.fonts.font_used[f.index()] = true;
        self.pdfassert(
            fontnum > 0
                || fontnum < 0 && self.pdf_fonts.pdf_font_num[-fontnum as usize] > 0,
        );
        self.pdf_fonts.pdf_font_num[f.index()] = fontnum;
        if self.equivalents.pdf_move_chars() > 0 {
            self.pdf_warning(StrNumber(0), StrNumber(1028), true, true);
            self.equivalents.set_pdf_move_chars(0);
        }
        Ok(())
    }

    /// Create a font object.
    ///
    /// To set PDF font we need to find out fonts with the same name, because TeX can load the same font several times for various sizes. For such fonts we
    /// define only one font resource. The array [`pdf_font_num`] holds the object
    /// number of font resource. A negative value of an entry of [`pdf_font_num`]
    /// indicates that the corresponding font shares the font resource with the font.
    ///
    /// §700
    ///
    /// [`pdf_font_num`]: field@crate::pdf::fonts::PdfFonts::pdf_font_num
    pub fn pdf_init_font(&mut self, mut f: InternalFontNumber) -> Result<(), Exit> {
        let mut k: InternalFontNumber = InternalFontNumber(0);
        let mut b: InternalFontNumber = InternalFontNumber(0);
        let mut i: i32 = 0;
        self.pdfassert(!self.fonts.font_used[f.index()]);
        if self.pdf_fonts.pdf_font_auto_expand[f.index()]
            && InternalFontNumber(self.pdf_fonts.pdf_font_blink[f.index()] as i32)
                != FONT_BASE
        {
            b = InternalFontNumber(self.pdf_fonts.pdf_font_blink[f.index()] as i32);
            if !self.isscalable(b.0) {
                return Err(Exit::PdfError(StrNumber(1029), StrNumber(1030)));
            }
            if !self.fonts.font_used[b.index()] {
                self.pdf_init_font(b)?;
            }
            self.pdf_fonts.pdf_font_map[f.index()] = self
                .pdf_fonts
                .pdf_font_map[b.index()];
        }
        if self.isscalable(f.0) {
            i = self.pdf_objects.head_tab[2];
            while i != 0 {
                k = InternalFontNumber(self.pdf_objects.obj_info(i));
                if self.isscalable(k.0)
                    && self.pdf_fonts.pdf_font_map[k.index()]
                        == self.pdf_fonts.pdf_font_map[f.index()]
                    && (self
                        .strings
                        .str_eq_str(
                            self.fonts.font_name[k.index()],
                            self.fonts.font_name[f.index()],
                        )
                        || self.pdf_fonts.pdf_font_auto_expand[f.index()]
                            && InternalFontNumber(
                                self.pdf_fonts.pdf_font_blink[f.index()] as i32,
                            ) != FONT_BASE
                            && self
                                .strings
                                .str_eq_str(
                                    self.fonts.font_name[k.index()],
                                    self
                                        .fonts
                                        .font_name[InternalFontNumber(
                                            self.pdf_fonts.pdf_font_blink[f.index()] as i32,
                                        )
                                        .index()],
                                ))
                {
                    self.pdfassert(self.pdf_fonts.pdf_font_num[k.index()] != 0);
                    if self.pdf_fonts.pdf_font_num[k.index()] < 0 {
                        self.pdf_use_font(f, self.pdf_fonts.pdf_font_num[k.index()])?;
                    } else {
                        self.pdf_use_font(f, -k.0)?;
                    };
                    return Ok(());
                }
                i = self.pdf_objects.obj_link(i);
            }
        }
        self.pdf_create_obj(3, f.0)?;
        self.pdf_fonts.pdf_font_has_space_char[f.index()] = self.hasspacechar(f.0)
            && self
                .fonts
                .font_info[(self.fonts.width_base[f.index()]
                    + self
                        .fonts
                        .font_info[(self.fonts.char_base[f.index()] + 32) as usize]
                        .qqqq_b0()) as usize]
                .int() > self.pdf_output.one_bp.0;
        self.pdf_use_font(f, self.pdf_objects.obj_ptr)?;
        Ok(())
    }

    /// §700
    pub fn pdf_init_font_cur_val(&mut self) -> Result<(), Exit> {
        self.pdf_init_font(InternalFontNumber(self.scanner.cur_val))?;
        Ok(())
    }

    /// Set the actual font on PDF page.
    ///
    /// §700
    pub fn pdf_set_font(&mut self, mut f: InternalFontNumber) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut k: InternalFontNumber = InternalFontNumber(0);
        'l40: {
            self.pdf_page.pdf_f = f;
            if !self.fonts.font_used[f.index()] {
                self.pdf_init_font(f)?;
            }
            if self.pdf_fonts.pdf_font_num[f.index()] < 0 {
                self.pdf_objects.ff = -self.pdf_fonts.pdf_font_num[f.index()];
            } else {
                self.pdf_objects.ff = f.0;
            };
            k = InternalFontNumber(self.pdf_objects.ff);
            p = self.pdf_fonts.pdf_font_list;
            while p != 0 {
                if self.pdf_fonts.pdf_font_num[self.memory.info(p) as usize] < 0 {
                    self.pdf_objects.ff = -self
                        .pdf_fonts
                        .pdf_font_num[self.memory.info(p) as usize];
                } else {
                    self.pdf_objects.ff = self.memory.info(p);
                };
                if self.pdf_objects.ff == k.0 {
                    break 'l40;
                }
                p = self.memory.link(p);
            }
            self.pdf_objects.pdf_append_list_arg = f.0;
            self.pdf_fonts.pdf_font_list = self
                .append_ptr(
                    self.pdf_fonts.pdf_font_list,
                    self.pdf_objects.pdf_append_list_arg,
                )?;
        };
        if k == self.pdf_page.pdf_last_f
            && self.fonts.font_size[f.index()].0 == self.pdf_page.pdf_last_fs.0
        {
            return Ok(());
        }
        self.pdf_print(StrNumber(1031))?;
        self.pdf_print_int(k.0)?;
        if self.pdf_fonts.pdf_resname_prefix != 0 {
            self.pdf_print(self.pdf_fonts.pdf_resname_prefix)?;
        }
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
        let t0 = self
            .pdf_output
            .divide_scaled(
                self.fonts.font_size[f.index()],
                self.pdf_output.one_hundred_bp,
                6,
            )?
            .0;
        self.pdf_print_real(t0, 4)?;
        self.pdf_print(StrNumber(1032))?;
        self.pdf_page.pdf_last_f = k;
        self.pdf_page.pdf_last_fs = InternalFontNumber(
            self.fonts.font_size[f.index()].0,
        );
        Ok(())
    }

    /// Begin a text section.
    ///
    /// §700
    pub fn pdf_begin_text(&mut self) -> Result<(), Exit> {
        self.pdf_set_origin(Scaled(0), self.extensions.cur_page_height)?;
        self.pdf_print(StrNumber(1033))?;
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
        self.pdf_page.pdf_doing_text = true;
        self.pdf_page.pdf_f = InternalFontNumber(FONT_BASE);
        self.pdf_page.pdf_last_f = InternalFontNumber(FONT_BASE);
        self.pdf_page.pdf_last_fs = InternalFontNumber(0);
        self.pdf_page.pdf_doing_string = false;
        self.pdf_page.pdf_cur_tm_a = 0;
        Ok(())
    }

    /// §700
    pub fn pdf_read_dummy_font(&mut self) -> Result<(), Exit> {
        if self.pdf_page.pdf_dummy_font == FONT_BASE {
            self.pdf_page.pdf_dummy_font = self
                .read_font_info(
                    Pointer(NULL_CS),
                    self.extensions.pdf_space_font_name,
                    StrNumber(347),
                    Scaled(-1000),
                )?;
            self.pdfmaplinesp();
            self.pdf_fonts
                .pdf_mark_char(self.pdf_page.pdf_dummy_font, 32, &mut self.random);
        }
        Ok(())
    }

    /// Insert an artificial interword space.
    ///
    /// §700
    pub fn pdf_insert_interword_space(&mut self) -> Result<(), Exit> {
        self.pdf_read_dummy_font()?;
        self.pdf_set_font(self.pdf_page.pdf_dummy_font)?;
        self.pdf_print(StrNumber(1034))?;
        Ok(())
    }

    /// Begin to draw a string.
    ///
    /// §700
    pub fn pdf_begin_string(&mut self, mut f: InternalFontNumber) -> Result<(), Exit> {
        let mut s_out: Scaled = Scaled(0);
        let mut v: Scaled = Scaled(0);
        let mut v_out: Scaled = Scaled(0);
        let mut s: i32 = 0;
        let mut must_end_string: bool = false;
        let mut must_insert_space: bool = false;
        let mut must_set_text_pos: bool = false;
        let mut move_looks_like_interword_space: bool = false;
        must_end_string = false;
        must_insert_space = false;
        must_set_text_pos = false;
        if !self.pdf_page.pdf_doing_text {
            self.pdf_begin_text()?;
            must_set_text_pos = true;
        }
        if !self.extensions.gen_faked_interword_space && self.pdf_page.pdf_f != f
            || self.extensions.gen_faked_interword_space
                && !(self.fonts.font_used[f.index()]
                    && self.fonts.font_used[self.pdf_page.pdf_f.index()])
        {
            self.pdf_end_string()?;
            self.pdf_set_font(f)?;
        }
        if self.pdf_page.pdf_cur_tm_a == 0 {
            s = self
                .pdf_output
                .divide_scaled(
                    self.dvi.cur_h
                        - (self.pdf_page.pdf_tj_start_h + self.pdf_page.pdf_delta_h),
                    self.pdf_fonts.pdf_font_size[f.index()],
                    3,
                )?
                .0;
            s_out = Scaled(self.pdf_output.scaled_out);
        } else {
            s = {
                let t0 = self
                    .arith
                    .round_xn_over_d(
                        self.dvi.cur_h
                            - (self.pdf_page.pdf_tj_start_h + self.pdf_page.pdf_delta_h),
                        1000,
                        1000 + self.pdf_page.pdf_cur_tm_a,
                    );
                self.pdf_output
                    .divide_scaled(t0, self.pdf_fonts.pdf_font_size[f.index()], 3)?
            }
                .0;
            if (s).abs() < 32768 {
                s_out = {
                    let t1 = self
                        .arith
                        .round_xn_over_d(
                            self.pdf_fonts.pdf_font_size[f.index()],
                            (s).abs(),
                            1000,
                        );
                    self.arith
                        .round_xn_over_d(t1, 1000 + self.pdf_page.pdf_cur_tm_a, 1000)
                };
                if s < 0 {
                    s_out = -s_out;
                }
            }
        };
        if (self.dvi.cur_v - self.pdf_page.pdf_v).abs() >= self.pdf_page.min_bp_val {
            v = self
                .pdf_output
                .divide_scaled(
                    self.pdf_page.pdf_v - self.dvi.cur_v,
                    self.pdf_output.one_hundred_bp,
                    self.pdf_page.fixed_decimal_digits + 2,
                )?;
            v_out = Scaled(self.pdf_output.scaled_out);
        } else {
            v = Scaled(0);
            v_out = Scaled(0);
        };
        if !must_set_text_pos {
            must_set_text_pos = v != 0 || (s).abs() >= 32768
                || self.pdf_fonts.get_font_auto_expand_ratio(f)
                    != self.pdf_page.pdf_cur_tm_a
                || self.pdf_fonts.get_font_auto_expand_ratio(f)
                    != self.pdf_fonts.get_font_auto_expand_ratio(self.pdf_page.pdf_f);
        }
        if must_set_text_pos {
            must_end_string = true;
        }
        move_looks_like_interword_space = self
            .fonts
            .font_info[(SPACE_CODE + self.fonts.param_base[f.index()]) as usize]
            .int() > self.pdf_output.one_bp.0
            && s_out
                > Scaled(
                    self
                        .fonts
                        .font_info[(SPACE_CODE + self.fonts.param_base[f.index()])
                            as usize]
                        .int()
                        - self
                            .fonts
                            .font_info[(SPACE_SHRINK_CODE
                                + self.fonts.param_base[f.index()]) as usize]
                            .int(),
                ) - self.pdf_output.one_bp / 10 && v == 0;
        if self.extensions.gen_faked_interword_space && move_looks_like_interword_space {
            must_insert_space = true;
        }
        if must_insert_space {
            if self.pdf_fonts.pdf_font_has_space_char[f.index()]
                && self.pdf_page.pdf_doing_string
            {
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
                self.adv_char_width(f, 32)?;
                s -= self.pdf_output.adv_char_width_s;
                s_out -= self.pdf_output.adv_char_width_s_out;
                self.pdf_fonts.pdf_mark_char(f, 32, &mut self.random);
            } else {
                must_end_string = true;
            };
        }
        if must_end_string {
            self.pdf_end_string()?;
            if must_insert_space && !self.pdf_fonts.pdf_font_has_space_char[f.index()] {
                self.pdf_insert_interword_space()?;
            }
            self.pdf_set_font(f)?;
            self.pdf_set_text_pos(v, v_out, f)?;
            s = 0;
        }
        if self.extensions.gen_faked_interword_space && self.pdf_page.pdf_f != f {
            self.pdf_end_string()?;
            self.pdf_set_font(f)?;
        }
        if !self.pdf_page.pdf_doing_string {
            self.pdf_print(StrNumber(1035))?;
            if s == 0 {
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
                })[self.pdf_output.pdf_ptr as usize] = 40;
                self.pdf_output.pdf_ptr += 1;
            }
        }
        if s != 0 {
            if self.pdf_page.pdf_doing_string {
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
                })[self.pdf_output.pdf_ptr as usize] = 41;
                self.pdf_output.pdf_ptr += 1;
            }
            self.pdf_print_int(-s)?;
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
            })[self.pdf_output.pdf_ptr as usize] = 40;
            self.pdf_output.pdf_ptr += 1;
            self.pdf_page.pdf_delta_h += s_out;
        }
        self.pdf_page.pdf_doing_string = true;
        Ok(())
    }

    /// §700
    pub fn pdf_insert_fake_space(&mut self) -> Result<(), Exit> {
        let mut s: i32 = 0;
        s = (self.extensions.gen_faked_interword_space) as i32;
        self.extensions.gen_faked_interword_space = (0 != 0);
        self.pdf_read_dummy_font()?;
        self.pdf_begin_string(self.pdf_page.pdf_dummy_font)?;
        self.pdf_print(StrNumber(32))?;
        self.adv_char_width(self.pdf_page.pdf_dummy_font, 32)?;
        self.pdf_end_string_nl()?;
        self.extensions.gen_faked_interword_space = (s != 0);
        Ok(())
    }

    /// End a text section.
    ///
    /// §700
    pub fn pdf_end_text(&mut self) -> Result<(), Exit> {
        if self.pdf_page.pdf_doing_text {
            self.pdf_end_string_nl()?;
            self.pdf_print(StrNumber(1036))?;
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
            self.pdf_page.pdf_doing_text = false;
        }
        Ok(())
    }

    /// Draw a rule.
    ///
    /// §700
    pub fn pdf_set_rule(
        &mut self,
        mut x: Scaled,
        mut y: Scaled,
        mut w: Scaled,
        mut h: Scaled,
    ) -> Result<(), Exit> {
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
        if h <= self.pdf_output.one_bp {
            self.pdf_set_origin_temp(
                x,
                Scaled((y.0 as f64 - (h + 1).0 as f64 / 2.0) as i32),
            )?;
            self.pdf_print(StrNumber(1037))?;
            self.pdf_print_bp(h)?;
            self.pdf_print(StrNumber(1038))?;
            self.pdf_print_bp(w)?;
            self.pdf_print(StrNumber(1039))?;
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
        } else if w <= self.pdf_output.one_bp {
            self.pdf_set_origin_temp(
                Scaled((x.0 as f64 + (w + 1).0 as f64 / 2.0) as i32),
                y,
            )?;
            self.pdf_print(StrNumber(1037))?;
            self.pdf_print_bp(w)?;
            self.pdf_print(StrNumber(1040))?;
            self.pdf_print_bp(h)?;
            self.pdf_print(StrNumber(1041))?;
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
            self.pdf_set_origin_temp(x, y)?;
            self.pdf_print(StrNumber(1042))?;
            self.pdf_print_bp(w)?;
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
            self.pdf_print_bp(h)?;
            self.pdf_print(StrNumber(1043))?;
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

    /// Output a rectangle specification to PDF file.
    ///
    /// §700
    pub fn pdf_rectangle(
        &mut self,
        mut left: Scaled,
        mut top: Scaled,
        mut right: Scaled,
        mut bottom: Scaled,
    ) -> Result<(), Exit> {
        self.prepare_mag()?;
        self.pdf_print(StrNumber(1044))?;
        self.pdf_print_mag_bp(self.pdf_page.pdf_x(left))?;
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
        self.pdf_print_mag_bp(self.pdf_page.pdf_origin_v - bottom)?;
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
        self.pdf_print_mag_bp(self.pdf_page.pdf_x(right))?;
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
        self.pdf_print_mag_bp(self.pdf_page.pdf_origin_v - top)?;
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
        Ok(())
    }

    /// §700
    pub fn literal(
        &mut self,
        mut s: StrNumber,
        mut literal_mode: i32,
        mut warn: bool,
    ) -> Result<(), Exit> {
        let mut j: PoolPointer = PoolPointer(0);
        j = self.strings.str_start[s.index()];
        if literal_mode == 3 {
            if !(self.strings.str_in_str(s, StrNumber(1045), 0)
                || self.strings.str_in_str(s, StrNumber(1046), 0))
            {
                if warn
                    && !(self.strings.str_in_str(s, StrNumber(1047), 0)
                        || self.strings.str_in_str(s, StrNumber(1048), 0)
                        || self.strings.length(s) == 0)
                {
                    self.printer
                        .print_nl(
                            StrNumber(1049),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_nl(
                            StrNumber(1050),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.strings
                        .slow_print_substr(
                            s.0,
                            64,
                            &mut self.equivalents,
                            &mut self.printer,
                        );
                    self.printer.print_ln();
                }
                return Ok(());
            }
            j += self.strings.length(StrNumber(1045));
            if self
                .strings
                .str_in_str(s, StrNumber(1051), self.strings.length(StrNumber(1045)))
            {
                j += self.strings.length(StrNumber(1051));
                literal_mode = 2;
            } else if self
                .strings
                .str_in_str(s, StrNumber(1052), self.strings.length(StrNumber(1045)))
            {
                j += self.strings.length(StrNumber(1052));
                literal_mode = 1;
            } else {
                literal_mode = 0;
            };
        }
        match literal_mode {
            0 => {
                self.pdf_end_text()?;
                self.pdf_set_origin(self.dvi.cur_h, self.dvi.cur_v)?;
            }
            1 => {
                self.pdf_end_text()?;
            }
            2 => {
                self.pdf_end_string_nl()?;
            }
            _ => {
                return Err(Exit::Confusion(StrNumber(1053)));
            }
        };
        while j < self.strings.str_start[(s + 1).index()] {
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
            })[self.pdf_output.pdf_ptr as usize] = self.strings.str_pool[j.index()]
                as i32 as u8;
            self.pdf_output.pdf_ptr += 1;
            j += 1;
        }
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
}
