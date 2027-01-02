//! Writing the PDF file.
//!
//! Methods of [`Tex`]:
//!
//! - [`pdf_error`](crate::Tex::pdf_error): Basic printing procedures for PDF output are very similar to TeX basic printing ones but the output is going to PDF buffer.
//! - [`pdf_warning`](crate::Tex::pdf_warning)
//! - [`pdf_print_octal`](crate::Tex::pdf_print_octal): Prints an integer in octal form to PDF buffer.
//! - [`pdf_print_char`](crate::Tex::pdf_print_char): Print out a character to PDF buffer; the character will be printed in octal form in the following cases: chars \<= 32, backslash (92), left parenthesis (40) and right parenthesis (41).
//! - [`pdf_print`](crate::Tex::pdf_print): Print out a string to PDF buffer.
//! - [`pdf_print_int`](crate::Tex::pdf_print_int): Print out a integer to PDF buffer.
//! - [`pdf_print_two`](crate::Tex::pdf_print_two): Prints two least significant digits in decimal form to PDF buffer.
//! - [`tokens_to_string`](crate::Tex::tokens_to_string): Return a string from tokens list.
//! - [`check_pdfversion`](crate::Tex::check_pdfversion): This ensures that `pdf_major_version` and `pdf_minor_version` are set to reasonable values before any bytes have been written to the generated PDF file.
//! - [`ensure_pdf_open`](crate::Tex::ensure_pdf_open): Checks that we have a name for the generated PDF file and that it’s open.
//! - [`pdf_flush`](crate::Tex::pdf_flush): Flush out the `pdf_buf`.
//! - [`pdf_begin_stream`](crate::Tex::pdf_begin_stream): Begin a stream.
//! - [`pdf_end_stream`](crate::Tex::pdf_end_stream): End a stream.
//! - [`adv_char_width`](crate::Tex::adv_char_width): Update `pdf_delta_h` by character width `w` from font `f`.
//! - [`pdf_print_real`](crate::Tex::pdf_print_real): Print `m/10^d` as real.
//! - [`pdf_print_bp`](crate::Tex::pdf_print_bp): Print scaled as `bp`.
//! - [`pdf_print_mag_bp`](crate::Tex::pdf_print_mag_bp): Take `mag` into account.
//!
//! # pdfTeX output low-level subroutines
//!
//! Part 32b of the book, §686 to §697.
//!
//! ## §686
//!
//! We use the similar subroutines to handle the output buffer for
//! PDF output. When compress is used, the state of writing to buffer
//! is held in [`zip_write_state`]. We must write the header of PDF
//! output file in initialization to ensure that it will be the first
//! written bytes.
//!
//! ## §687
//!
//! The following macros are similar as for `DVI` buffer handling:
//!
//! ## §694
//!
//! To print [`scaled`] value to PDF output we need some subroutines to ensure
//! accuracy.
//!
//! [`scaled`]: crate::arith::Scaled
//! [`zip_write_state`]: field@crate::pdf::output::PdfOutput::zip_write_state

use crate::Tex;
use crate::config::POOL_SIZE;
use crate::system::External;
use crate::strings::{PoolPointer, StrNumber, StringPool};
use crate::arith::{Arithmetic, Scaled};
use crate::print::NEW_STRING;
use crate::errors::{
    ERROR_STOP_MODE, Exit, FATAL_ERROR_STOP, SCROLL_MODE, SPOTLESS, WARNING_ISSUED, jump_out,
};
use crate::memory::Pointer;
use crate::fonts::InternalFontNumber;
use pascal_rt::{PascalFile, boxed, odd, resized, round, take, zero};

/// Size of the PDF output buffer.
///
/// §686
pub const PDF_OP_BUF_SIZE: i32 = 16384;

/// Initial value of [`pdf_os_buf_size`].
///
/// §686
///
/// [`pdf_os_buf_size`]: field@crate::pdf::output::PdfOutput::pdf_os_buf_size
pub const INF_PDF_OS_BUF_SIZE: i32 = 1;

/// Arbitrary upper hard limit of [`pdf_os_buf_size`].
///
/// §686
///
/// [`pdf_os_buf_size`]: field@crate::pdf::output::PdfOutput::pdf_os_buf_size
pub const SUP_PDF_OS_BUF_SIZE: i32 = 5000000;

/// Maximum number of objects in object stream.
///
/// §686
pub const PDF_OS_MAX_OBJS: i32 = 100;

/// Writing the PDF file.
pub struct PdfOutput {
    /// The PDF output file.
    ///
    /// §687
    pub pdf_file: PascalFile<u8>,
    /// Pointer to the PDF output buffer or PDF object stream buffer.
    ///
    /// §687
    pub pdf_buf: usize,
    /// End of PDF output buffer or PDF object stream buffer.
    ///
    /// §687
    pub pdf_buf_size: i32,
    /// Pointer to the first unused byte in the PDF buffer or object stream buffer.
    ///
    /// §687
    pub pdf_ptr: i32,
    /// The PDF output buffer.
    ///
    /// §687
    pub pdf_op_buf: Box<[u8]>,
    /// The PDF object stream buffer.
    ///
    /// §687
    pub pdf_os_buf: Box<[u8]>,
    /// Current size of the PDF object stream buffer, grows dynamically.
    ///
    /// §687
    pub pdf_os_buf_size: i32,
    /// Array of object numbers within object stream.
    ///
    /// §687
    pub pdf_os_objnum: Box<[i32]>,
    /// Array of object offsets within object stream.
    ///
    /// §687
    pub pdf_os_objoff: Box<[i32]>,
    /// Pointer into [`pdf_os_objnum`] and [`pdf_os_objoff`].
    ///
    /// §687
    ///
    /// [`pdf_os_objnum`]: field@crate::pdf::output::PdfOutput::pdf_os_objnum
    /// [`pdf_os_objoff`]: field@crate::pdf::output::PdfOutput::pdf_os_objoff
    pub pdf_os_objidx: Pointer,
    /// Counter for object stream objects.
    ///
    /// §687
    pub pdf_os_cntr: i32,
    /// Store for PDF buffer [`pdf_ptr`] while inside object streams.
    ///
    /// §687
    ///
    /// [`pdf_ptr`]: field@crate::pdf::output::PdfOutput::pdf_ptr
    pub pdf_op_ptr: i32,
    /// Store for object stream [`pdf_ptr`] while outside object streams.
    ///
    /// §687
    ///
    /// [`pdf_ptr`]: field@crate::pdf::output::PdfOutput::pdf_ptr
    pub pdf_os_ptr: i32,
    /// True if producing object stream.
    ///
    /// §687
    pub pdf_os_mode: bool,
    /// True if object streams are globally enabled.
    ///
    /// §687
    pub pdf_os_enable: bool,
    /// Number of current object stream object.
    ///
    /// §687
    pub pdf_os_cur_objnum: i32,
    /// Number of bytes that were flushed to output.
    ///
    /// §687
    pub pdf_gone: i32,
    /// To save [`pdf_offset`].
    ///
    /// §687
    ///
    /// [`pdf_offset`]: crate::pdf::output::PdfOutput::pdf_offset
    pub pdf_save_offset: i32,
    /// Which state of compression we are in.
    ///
    /// §687
    pub zip_write_state: i32,
    /// Fixed major part of the PDF version.
    ///
    /// §687
    pub fixed_pdf_major_version: i32,
    /// Fixed minor part of the PDF version.
    ///
    /// §687
    pub fixed_pdf_minor_version: i32,
    /// Fixed level for activating PDF object streams.
    ///
    /// §687
    pub fixed_pdf_objcompresslevel: i32,
    /// Flag if the PDF version has been written.
    ///
    /// §687
    pub pdf_version_written: bool,
    /// Fixed output format.
    ///
    /// §687
    pub fixed_pdfoutput: i32,
    /// [`fixed_pdfoutput`] has been set?
    ///
    /// §687
    ///
    /// [`fixed_pdfoutput`]: field@crate::pdf::output::PdfOutput::fixed_pdfoutput
    pub fixed_pdfoutput_set: bool,
    /// §687
    pub fixed_gamma: i32,
    /// §687
    pub fixed_image_gamma: i32,
    /// §687
    pub fixed_image_hicolor: bool,
    /// §687
    pub fixed_image_apply_gamma: i32,
    /// §687
    pub epochseconds: i32,
    /// §687
    pub microseconds: i32,
    /// `fixed \\pdfdraftmode`.
    ///
    /// §687
    pub fixed_pdf_draftmode: i32,
    /// [`fixed_pdf_draftmode`] has been set?
    ///
    /// §687
    ///
    /// [`fixed_pdf_draftmode`]: field@crate::pdf::output::PdfOutput::fixed_pdf_draftmode
    pub fixed_pdf_draftmode_set: bool,
    /// §687
    pub pdf_page_group_val: i32,
    /// Scaled value corresponds to 1bp.
    ///
    /// §694
    pub one_bp: Scaled,
    /// Scaled value corresponds to 100bp.
    ///
    /// §694
    pub one_hundred_bp: Scaled,
    /// Scaled value corresponds to 100in.
    ///
    /// §694
    pub one_hundred_inch: Scaled,
    /// (1in in sp)/`maxdimen`.
    ///
    /// §694
    pub one_inch: i32,
    /// `10^0..10^9`.
    ///
    /// §694
    pub ten_pow: Box<[i32]>,
    /// Amount of [`scaled`] that was taken out in [`divide_scaled`].
    ///
    /// §694
    ///
    /// [`divide_scaled`]: crate::pdf::output::PdfOutput::divide_scaled
    /// [`scaled`]: crate::arith::Scaled
    pub scaled_out: i32,
    /// §694
    pub init_pdf_output: bool,
    /// To save result of calculation done in [`adv_char_width`].
    ///
    /// §694
    ///
    /// [`adv_char_width`]: crate::Tex::adv_char_width
    pub adv_char_width_s: i32,
    /// §694
    pub adv_char_width_s_out: Scaled,
}

impl Default for PdfOutput {
    fn default() -> Self {
        PdfOutput {
            pdf_file: zero(),
            pdf_buf: 0,
            pdf_buf_size: 0,
            pdf_ptr: 0,
            pdf_op_buf: zero(),
            pdf_os_buf: zero(),
            pdf_os_buf_size: 0,
            pdf_os_objnum: zero(),
            pdf_os_objoff: zero(),
            pdf_os_objidx: Pointer(0),
            pdf_os_cntr: 0,
            pdf_op_ptr: 0,
            pdf_os_ptr: 0,
            pdf_os_mode: false,
            pdf_os_enable: false,
            pdf_os_cur_objnum: 0,
            pdf_gone: 0,
            pdf_save_offset: 0,
            zip_write_state: 0,
            fixed_pdf_major_version: 0,
            fixed_pdf_minor_version: 0,
            fixed_pdf_objcompresslevel: 0,
            pdf_version_written: false,
            fixed_pdfoutput: 0,
            fixed_pdfoutput_set: false,
            fixed_gamma: 0,
            fixed_image_gamma: 0,
            fixed_image_hicolor: false,
            fixed_image_apply_gamma: 0,
            epochseconds: 0,
            microseconds: 0,
            fixed_pdf_draftmode: 0,
            fixed_pdf_draftmode_set: false,
            pdf_page_group_val: 0,
            one_bp: Scaled(0),
            one_hundred_bp: Scaled(0),
            one_hundred_inch: Scaled(0),
            one_inch: 0,
            ten_pow: boxed(10),
            scaled_out: 0,
            init_pdf_output: false,
            adv_char_width_s: 0,
            adv_char_width_s_out: Scaled(0),
        }
    }
}

impl Arithmetic {
    /// §696
    pub fn round_xn_over_d(&mut self, mut x: Scaled, mut n: i32, mut d: i32) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut positive: bool = false;
        let mut t: i32 = 0;
        let mut u: Scaled = Scaled(0);
        let mut v: i32 = 0;
        if x >= 0 {
            positive = true;
        } else {
            x = -x;
            positive = false;
        };
        t = x.0 % 32768 * n;
        u = x / 32768 * n + Scaled(t / 32768);
        v = u.0 % d * 32768 + t % 32768;
        if u / d >= 32768 {
            self.arith_error = true;
        } else {
            u = 32768 * (u / d) + Scaled(v / d);
        };
        v = v % d;
        if 2 * v >= d {
            u += 1;
        }
        if positive {
            ret = u;
        } else {
            ret = -u;
        };
        ret
    }
}

impl PdfOutput {
    /// The file offset of last byte in PDF buffer that [`pdf_ptr`] points to.
    ///
    /// §687
    ///
    /// [`pdf_ptr`]: field@crate::pdf::output::PdfOutput::pdf_ptr
    pub fn pdf_offset(&self) -> i32 {
        self.pdf_gone + self.pdf_ptr
    }

    /// Check that `s` bytes more fit into [`pdf_os_buf`]; increase it if required.
    ///
    /// §693
    ///
    /// [`pdf_os_buf`]: field@crate::pdf::output::PdfOutput::pdf_os_buf
    pub fn pdf_os_get_os_buf(&mut self, mut s: i32) -> Result<(), Exit> {
        let mut a: i32 = 0;
        if s > SUP_PDF_OS_BUF_SIZE - self.pdf_ptr {
            return Err(Exit::Overflow(StrNumber(1016), self.pdf_os_buf_size));
        }
        if self.pdf_ptr + s > self.pdf_os_buf_size {
            a = self.pdf_os_buf_size / 5;
            if self.pdf_ptr + s > self.pdf_os_buf_size + a {
                self.pdf_os_buf_size = self.pdf_ptr + s;
            } else if self.pdf_os_buf_size < SUP_PDF_OS_BUF_SIZE - a {
                self.pdf_os_buf_size += a;
            } else {
                self.pdf_os_buf_size = SUP_PDF_OS_BUF_SIZE;
            };
            self.pdf_os_buf = resized(
                take(&mut self.pdf_os_buf),
                (self.pdf_os_buf_size + 1) as usize,
            );
            self.pdf_buf = 1;
            self.pdf_buf_size = self.pdf_os_buf_size;
        }
        Ok(())
    }

    /// §693
    pub fn remove_last_space(&mut self) {
        if self.pdf_ptr > 0
            && ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[(self.pdf_ptr - 1) as usize] as i32 == 32
        {
            self.pdf_ptr -= 1;
        }
    }

    /// The following function divides `s` by `m`. `dd` is number of decimal digits.
    /// The result is `r = (s/m) ×10^dd`, and the remainder after
    /// the division is `s - scaled_out`
    ///
    /// §696
    pub fn divide_scaled(
        &mut self,
        mut s: Scaled,
        mut m: Scaled,
        mut dd: i32,
    ) -> Result<Scaled, Exit> {
        let mut ret: Scaled = Scaled(0);
        let mut q: Scaled = Scaled(0);
        let mut r: Scaled = Scaled(0);
        let mut sign: i32 = 0;
        let mut i: i32 = 0;
        sign = 1;
        if s < 0 {
            sign = -sign;
            s = -s;
        }
        if m < 0 {
            sign = -sign;
            m = -m;
        }
        if m == 0 {
            return Err(Exit::PdfError(StrNumber(1019), StrNumber(1020)));
        } else if m.0 >= 2147483647 / 10 {
            return Err(Exit::PdfError(StrNumber(1019), StrNumber(1021)));
        }
        q = Scaled(s / m);
        r = Scaled(s.0 % m.0);
        for i0 in 1..=dd {
            i = i0;
            q = 10 * q + Scaled(10 * r / m);
            r = Scaled((10 * r).0 % m.0);
        }
        if 2 * r >= m {
            q += 1;
            r -= m;
        }
        self.scaled_out = (sign * (s - r / self.ten_pow[dd as usize])).0;
        ret = sign * q;
        Ok(ret)
    }
}

impl StringPool {
    /// Test equality of strings.
    ///
    /// §693
    pub fn str_in_str(
        &mut self,
        mut s: StrNumber,
        mut r: StrNumber,
        mut i: i32,
    ) -> bool {
        let mut ret: bool = false;
        let mut j: PoolPointer = PoolPointer(0);
        let mut k: PoolPointer = PoolPointer(0);
        ret = false;
        if self.length(s) < i + self.length(r) {
            return ret;
        }
        j = i + self.str_start[s.index()];
        k = self.str_start[r.index()];
        while j < self.str_start[(s + 1).index()] && k < self.str_start[(r + 1).index()]
        {
            if self.str_pool[j.index()] as i32 != self.str_pool[k.index()] as i32 {
                return ret;
            }
            j += 1;
            k += 1;
        }
        ret = true;
        ret
    }
}

/// Check if `s`-th bit (one-based) of `n` is set.
///
/// §696
pub fn is_bit_set(mut n: i32, mut s: i32) -> bool {
    let mut ret: bool = false;
    let mut m: i32 = 0;
    let mut i: i32 = 0;
    m = 1;
    for i0 in 1..=s - 1 {
        i = i0;
        m *= 2;
    }
    ret = odd(n / m);
    ret
}

/// §689
pub fn fix_int(mut val: i32, mut min: i32, mut max: i32) -> i32 {
    let mut ret: i32 = 0;
    if val < min {
        ret = min;
    } else if val > max {
        ret = max;
    } else {
        ret = val;
    };
    ret
}

/// # Writing the PDF file
///
/// See [`pdf::output`](crate::pdf::output).
impl Tex {
    /// Basic printing procedures for PDF output are very similar to TeX basic
    /// printing ones but the output is going to PDF buffer. Subroutines with
    /// suffix `_ln` append a new-line character to the PDF output.
    ///
    /// §693
    pub fn pdf_error(&mut self, mut t: StrNumber, mut p: StrNumber) -> Result<(), Exit> {
        self.normalize_selector()?;
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.printer.print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
        self.printer.print(1014, &mut self.equivalents, &mut self.strings);
        if t != 0 {
            self.printer.print(288, &mut self.equivalents, &mut self.strings);
            self.printer.print(t.0, &mut self.equivalents, &mut self.strings);
            self.printer.print(41, &mut self.equivalents, &mut self.strings);
        }
        self.printer.print(642, &mut self.equivalents, &mut self.strings);
        self.printer.print(p.0, &mut self.equivalents, &mut self.strings);
        if self.errors.interaction == ERROR_STOP_MODE {
            self.errors.interaction = SCROLL_MODE;
        }
        if self.files.log_opened {
            self.error()?;
        }
        self.errors.history = FATAL_ERROR_STOP;
        jump_out()?;
        Ok(())
    }

    /// §693
    pub fn pdf_warning(
        &mut self,
        mut t: StrNumber,
        mut p: StrNumber,
        mut prepend_nl: bool,
        mut append_nl: bool,
    ) {
        if self.errors.interaction == ERROR_STOP_MODE {}
        if prepend_nl {
            self.printer.print_ln();
        }
        self.printer.print(1015, &mut self.equivalents, &mut self.strings);
        if t != 0 {
            self.printer.print(288, &mut self.equivalents, &mut self.strings);
            self.printer.print(t.0, &mut self.equivalents, &mut self.strings);
            self.printer.print(41, &mut self.equivalents, &mut self.strings);
        }
        self.printer.print(642, &mut self.equivalents, &mut self.strings);
        self.printer.print(p.0, &mut self.equivalents, &mut self.strings);
        if append_nl {
            self.printer.print_ln();
        }
        if self.errors.history == SPOTLESS {
            self.errors.history = WARNING_ISSUED;
        }
    }

    /// Prints an integer in octal form to PDF buffer.
    ///
    /// §693
    pub fn pdf_print_octal(&mut self, mut n: i32) -> Result<(), Exit> {
        let mut k: i32 = 0;
        k = 0;
        loop {
            self.printer.dig[k as usize] = (n % 8) as u8;
            n = n / 8;
            k += 1;
            if n == 0 {
                break;
            }
        };
        if k == 1 {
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
            })[self.pdf_output.pdf_ptr as usize] = 48;
            self.pdf_output.pdf_ptr += 1;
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
            })[self.pdf_output.pdf_ptr as usize] = 48;
            self.pdf_output.pdf_ptr += 1;
        }
        if k == 2 {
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
            })[self.pdf_output.pdf_ptr as usize] = 48;
            self.pdf_output.pdf_ptr += 1;
        }
        while k > 0 {
            k -= 1;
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
            })[self.pdf_output.pdf_ptr as usize] = (48
                + self.printer.dig[k as usize] as i32) as u8;
            self.pdf_output.pdf_ptr += 1;
        }
        Ok(())
    }

    /// Print out a character to PDF buffer; the character will be printed in octal form in the following cases: chars \<= 32, backslash (92), left parenthesis (40) and right parenthesis (41).
    ///
    /// §693
    pub fn pdf_print_char(
        &mut self,
        mut f: InternalFontNumber,
        mut c: i32,
    ) -> Result<(), Exit> {
        self.pdf_fonts.pdf_mark_char(f, c, &mut self.random);
        if c <= 32 || c == 92 || c == 40 || c == 41 || c > 127 {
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
            })[self.pdf_output.pdf_ptr as usize] = 92;
            self.pdf_output.pdf_ptr += 1;
            self.pdf_print_octal(c)?;
        } else {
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
            })[self.pdf_output.pdf_ptr as usize] = c as u8;
            self.pdf_output.pdf_ptr += 1;
        };
        Ok(())
    }

    /// Print out a string to PDF buffer.
    ///
    /// §693
    pub fn pdf_print(&mut self, mut s: StrNumber) -> Result<(), Exit> {
        let mut j: PoolPointer = PoolPointer(0);
        let mut c: i32 = 0;
        j = self.strings.str_start[s.index()];
        while j < self.strings.str_start[(s + 1).index()] {
            c = self.strings.str_pool[j.index()] as i32;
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
            })[self.pdf_output.pdf_ptr as usize] = c as u8;
            self.pdf_output.pdf_ptr += 1;
            j += 1;
        }
        Ok(())
    }

    /// Print out a integer to PDF buffer.
    ///
    /// §693
    pub fn pdf_print_int(&mut self, mut n: i32) -> Result<(), Exit> {
        let mut k: i32 = 0;
        let mut m: i32 = 0;
        k = 0;
        if n < 0 {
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
            })[self.pdf_output.pdf_ptr as usize] = 45;
            self.pdf_output.pdf_ptr += 1;
            if n > -100000000 {
                n = -n;
            } else {
                m = -1 - n;
                n = m / 10;
                m = m % 10 + 1;
                k = 1;
                if m < 10 {
                    self.printer.dig[0] = m as u8;
                } else {
                    self.printer.dig[0] = 0;
                    n += 1;
                };
            };
        }
        loop {
            self.printer.dig[k as usize] = (n % 10) as u8;
            n = n / 10;
            k += 1;
            if n == 0 {
                break;
            }
        };
        if self.pdf_output.pdf_os_mode
            && k + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(k)?;
        } else if !self.pdf_output.pdf_os_mode && k > self.pdf_output.pdf_buf_size {
            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
        } else if !self.pdf_output.pdf_os_mode
            && k + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_flush()?;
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
        Ok(())
    }

    /// Prints two least significant digits in decimal form to PDF buffer.
    ///
    /// §693
    pub fn pdf_print_two(&mut self, mut n: i32) -> Result<(), Exit> {
        n = (n).abs() % 100;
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
        })[self.pdf_output.pdf_ptr as usize] = (48 + n / 10) as u8;
        self.pdf_output.pdf_ptr += 1;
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
        })[self.pdf_output.pdf_ptr as usize] = (48 + n % 10) as u8;
        self.pdf_output.pdf_ptr += 1;
        Ok(())
    }

    /// Return a string from tokens list.
    ///
    /// §693
    pub fn tokens_to_string(&mut self, mut p: Pointer) -> Result<StrNumber, Exit> {
        let mut ret: StrNumber = StrNumber(0);
        if self.printer.selector == NEW_STRING {
            return Err(Exit::PdfError(StrNumber(1017), StrNumber(1018)));
        }
        self.equivalents.old_setting = self.printer.selector;
        self.printer.selector = NEW_STRING;
        self.show_token_list(
            self.memory.link(p).0,
            0,
            POOL_SIZE - self.strings.pool_ptr.0,
        );
        self.printer.selector = self.equivalents.old_setting;
        self.pdf_fonts.last_tokens_string = self.strings.make_string()?;
        ret = self.pdf_fonts.last_tokens_string;
        Ok(ret)
    }

    /// This ensures that [`pdf_major_version`] and [`pdf_minor_version`] are set
    /// to reasonable values before any bytes have been written to the generated
    /// PDF file. We also save their current values in case the user tries to
    /// change them later, along with [`pdf_objcompresslevel`],
    /// [`pdf_image_hicolor`], and various other parameters that must be fixed
    /// before any PDF output happens.
    ///
    /// Here also the PDF file is opened by [`ensure_pdf_open`] and the PDF header
    /// is written.
    ///
    /// §690
    ///
    /// [`ensure_pdf_open`]: crate::Tex::ensure_pdf_open
    /// [`pdf_image_hicolor`]: crate::equivalents::Equivalents::pdf_image_hicolor
    /// [`pdf_major_version`]: crate::equivalents::Equivalents::pdf_major_version
    /// [`pdf_minor_version`]: crate::equivalents::Equivalents::pdf_minor_version
    /// [`pdf_objcompresslevel`]: crate::equivalents::Equivalents::pdf_objcompresslevel
    pub fn check_pdfversion(&mut self) -> Result<(), Exit> {
        if !self.pdf_output.pdf_version_written {
            self.pdf_output.pdf_version_written = true;
            if self.equivalents.pdf_major_version() < 1 {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(995, &mut self.equivalents, &mut self.strings);
                self.printer.print_ln();
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = StrNumber(996);
                self.errors.help_line[0] = StrNumber(997);
                self.int_error(self.equivalents.pdf_major_version())?;
                self.equivalents.set_pdf_major_version(1);
            }
            if self.equivalents.pdf_minor_version() < 0
                || self.equivalents.pdf_minor_version() > 9
            {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(998, &mut self.equivalents, &mut self.strings);
                self.printer.print_ln();
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = StrNumber(999);
                self.errors.help_line[0] = StrNumber(1000);
                self.int_error(self.equivalents.pdf_minor_version())?;
                self.equivalents.set_pdf_minor_version(4);
            }
            self.pdf_output.fixed_pdf_major_version = self
                .equivalents
                .pdf_major_version();
            self.pdf_output.fixed_pdf_minor_version = self
                .equivalents
                .pdf_minor_version();
            self.pdf_output.fixed_gamma = fix_int(
                self.equivalents.pdf_gamma(),
                0,
                1000000,
            );
            self.pdf_output.fixed_image_gamma = fix_int(
                self.equivalents.pdf_image_gamma(),
                0,
                1000000,
            );
            self.pdf_output.fixed_image_hicolor = (fix_int(
                self.equivalents.pdf_image_hicolor(),
                0,
                1,
            ) != 0);
            self.pdf_output.fixed_image_apply_gamma = fix_int(
                self.equivalents.pdf_image_apply_gamma(),
                0,
                1,
            );
            self.pdf_output.fixed_pdf_objcompresslevel = fix_int(
                self.equivalents.pdf_objcompresslevel(),
                0,
                3,
            );
            self.pdf_output.fixed_pdf_draftmode = fix_int(
                self.equivalents.pdf_draftmode(),
                0,
                1,
            );
            self.pdf_page.fixed_inclusion_copy_font = fix_int(
                self.equivalents.pdf_inclusion_copy_font(),
                0,
                1,
            );
            if (self.pdf_output.fixed_pdf_major_version > 1
                || self.pdf_output.fixed_pdf_minor_version >= 5)
                && self.pdf_output.fixed_pdf_objcompresslevel > 0
            {
                self.pdf_output.pdf_os_enable = true;
            } else {
                if self.pdf_output.fixed_pdf_objcompresslevel > 0 {
                    self.pdf_warning(StrNumber(1001), StrNumber(1002), true, true);
                    self.pdf_output.fixed_pdf_objcompresslevel = 0;
                }
                self.pdf_output.pdf_os_enable = false;
            };
            self.ensure_pdf_open()?;
            self.fix_pdfoutput()?;
            self.pdf_print(StrNumber(1003))?;
            self.pdf_print_int(self.pdf_output.fixed_pdf_major_version)?;
            self.pdf_print(StrNumber(46))?;
            self.pdf_print_int(self.pdf_output.fixed_pdf_minor_version)?;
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
            self.pdf_print(StrNumber(37))?;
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
            })[self.pdf_output.pdf_ptr as usize] = 208;
            self.pdf_output.pdf_ptr += 1;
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
            })[self.pdf_output.pdf_ptr as usize] = 212;
            self.pdf_output.pdf_ptr += 1;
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
            })[self.pdf_output.pdf_ptr as usize] = 197;
            self.pdf_output.pdf_ptr += 1;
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
            })[self.pdf_output.pdf_ptr as usize] = 216;
            self.pdf_output.pdf_ptr += 1;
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
        } else if self.pdf_output.fixed_pdf_minor_version
            != self.equivalents.pdf_minor_version()
            || self.pdf_output.fixed_pdf_major_version
                != self.equivalents.pdf_major_version()
        {
            return Err(Exit::PdfError(StrNumber(1004), StrNumber(1005)));
        }
        Ok(())
    }

    /// Checks that we have a name for the generated PDF file and that it’s open.
    ///
    /// §691
    pub fn ensure_pdf_open(&mut self) -> Result<(), Exit> {
        if self.files.output_file_name != 0 {
            return Ok(());
        }
        if self.files.job_name == 0 {
            self.open_log_file()?;
        }
        self.files.pack_job_name(StrNumber(1006), &mut self.strings);
        if self.pdf_output.fixed_pdf_draftmode == 0 {
            while !{
                let mut t0 = take(&mut self.pdf_output.pdf_file);
                let r1 = self.files.b_open_out(&mut t0);
                self.pdf_output.pdf_file = t0;
                r1
            } {
                self.prompt_file_name(StrNumber(942), StrNumber(1006))?;
            }
        }
        self.files.output_file_name = {
            let mut t2 = take(&mut self.pdf_output.pdf_file);
            let r3 = self.files.b_make_name_string(&mut t2, &mut self.strings);
            self.pdf_output.pdf_file = t2;
            r3?
        };
        Ok(())
    }

    /// Flush out the [`pdf_buf`].
    ///
    /// The PDF buffer is flushed by calling `pdf_flush`, which checks the
    /// variable [`zip_write_state`] and will compress the buffer before flushing if
    /// necessary. We call [`pdf_begin_stream`] to begin a stream  and [`pdf_end_stream`]
    /// to finish it. The stream contents will be compressed if compression is turn on.
    ///
    /// §692
    ///
    /// [`pdf_begin_stream`]: crate::Tex::pdf_begin_stream
    /// [`pdf_buf`]: field@crate::pdf::output::PdfOutput::pdf_buf
    /// [`pdf_end_stream`]: crate::Tex::pdf_end_stream
    /// [`zip_write_state`]: field@crate::pdf::output::PdfOutput::zip_write_state
    pub fn pdf_flush(&mut self) -> Result<(), Exit> {
        let mut saved_pdf_gone: i32 = 0;
        if !self.pdf_output.pdf_os_mode {
            saved_pdf_gone = self.pdf_output.pdf_gone;
            match self.pdf_output.zip_write_state {
                0 => {
                    if self.pdf_output.pdf_ptr > 0 {
                        if self.pdf_output.fixed_pdf_draftmode == 0 {
                            self.write_pdf(0, self.pdf_output.pdf_ptr - 1);
                        }
                        self.pdf_output.pdf_gone += self.pdf_output.pdf_ptr;
                        self.pdf_objects.pdf_last_byte = ({
                            if self.pdf_output.pdf_buf == 0 {
                                &mut self.pdf_output.pdf_op_buf
                            } else {
                                &mut self.pdf_output.pdf_os_buf
                            }
                        })[(self.pdf_output.pdf_ptr - 1) as usize] as i32;
                    }
                }
                1 => {
                    if self.pdf_output.fixed_pdf_draftmode == 0 {
                        self.write_zip(false);
                    }
                }
                2 => {
                    if self.pdf_output.fixed_pdf_draftmode == 0 {
                        self.write_zip(true);
                    }
                    self.pdf_output.zip_write_state = 0;
                }
                _ => {}
            };
            self.pdf_output.pdf_ptr = 0;
            if saved_pdf_gone > self.pdf_output.pdf_gone {
                return Err(Exit::PdfError(StrNumber(1007), StrNumber(1008)));
            }
        }
        Ok(())
    }

    /// Begin a stream.
    ///
    /// §692
    pub fn pdf_begin_stream(&mut self) -> Result<(), Exit> {
        self.pdf_print(StrNumber(1009))?;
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
        self.pdf_objects.pdf_seek_write_length = true;
        self.pdf_objects.pdf_stream_length_offset = self.pdf_output.pdf_offset() - 11;
        self.pdf_objects.pdf_stream_length = 0;
        self.pdf_objects.pdf_last_byte = 0;
        if self.equivalents.pdf_compress_level() > 0 {
            self.pdf_print(StrNumber(1010))?;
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
            self.pdf_print(StrNumber(1012))?;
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
            self.pdf_flush()?;
            self.pdf_output.zip_write_state = 1;
        } else {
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
            self.pdf_print(StrNumber(1012))?;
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
            self.pdf_output.pdf_save_offset = self.pdf_output.pdf_offset();
        };
        Ok(())
    }

    /// End a stream.
    ///
    /// §692
    pub fn pdf_end_stream(&mut self) -> Result<(), Exit> {
        if self.pdf_output.zip_write_state == 1 {
            self.pdf_output.zip_write_state = 2;
        } else {
            self.pdf_objects.pdf_stream_length = self.pdf_output.pdf_offset()
                - self.pdf_output.pdf_save_offset;
        };
        self.pdf_flush()?;
        if self.pdf_objects.pdf_seek_write_length {
            self.write_stream_length(
                self.pdf_objects.pdf_stream_length,
                self.pdf_objects.pdf_stream_length_offset,
            );
        }
        self.pdf_objects.pdf_seek_write_length = false;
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
        self.pdf_print(StrNumber(1013))?;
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
        self.pdf_end_obj()?;
        Ok(())
    }

    /// Update [`pdf_delta_h`] by character width `w` from font `f`.
    ///
    /// Next subroutines are needed for controlling spacing in PDF page description.
    /// For a given character `c` from a font `f`,
    /// the procedure `adv_char_width` advances [`pdf_h`]
    /// by *about* the amount `w`, which is the character width.
    /// But we cannot simply add `w` to [`pdf_h`].
    /// Instead we have to bring the required shift into the same raster,
    /// on which also the `/Widths` array values,
    /// as they appear in the PDF file, are based.
    /// The [`scaled_out`] value is the `w` value moved into this raster.
    /// The `/Widths` values are used by the PDF reader independently
    /// to update its positions.
    /// So one has to be sure, that calculations are properly synchronized.
    /// Currently the `/Widths` array values are output
    /// with one digit after the decimal point,
    /// therefore the raster on which `adv_char_width` is operating
    /// is `1/10000` of the [`pdf_font_size`].
    ///
    /// For PK fonts things are more complicated,
    /// as we have to deal with scaling bitmaps as well.
    ///
    /// §697
    ///
    /// [`pdf_delta_h`]: field@crate::pdf::page::PdfPage::pdf_delta_h
    /// [`pdf_font_size`]: field@crate::pdf::fonts::PdfFonts::pdf_font_size
    /// [`pdf_h`]: field@crate::pdf::page::PdfPage::pdf_h
    /// [`scaled_out`]: field@crate::pdf::output::PdfOutput::scaled_out
    pub fn adv_char_width(
        &mut self,
        mut f: InternalFontNumber,
        mut c: i32,
    ) -> Result<(), Exit> {
        let mut w: Scaled = Scaled(0);
        let mut s_out: Scaled = Scaled(0);
        let mut s: i32 = 0;
        w = Scaled(
            self
                .fonts
                .font_info[(self.fonts.width_base[f.index()]
                    + self
                        .fonts
                        .font_info[(self.fonts.char_base[f.index()] + c) as usize]
                        .qqqq_b0()) as usize]
                .int(),
        );
        if self.isscalable(f.0) {
            if self.pdf_page.pdf_cur_tm_a == 0 {
                s = self
                    .pdf_output
                    .divide_scaled(w, self.pdf_fonts.pdf_font_size[f.index()], 4)?
                    .0;
                s_out = Scaled(self.pdf_output.scaled_out);
                self.pdf_page.pdf_delta_h += s_out;
            } else {
                s = {
                    let t0 = self
                        .arith
                        .round_xn_over_d(w, 1000, 1000 + self.pdf_page.pdf_cur_tm_a);
                    self.pdf_output
                        .divide_scaled(t0, self.pdf_fonts.pdf_font_size[f.index()], 4)?
                }
                    .0;
                s_out = {
                    let t1 = self
                        .arith
                        .round_xn_over_d(
                            self.pdf_fonts.pdf_font_size[f.index()],
                            (s).abs(),
                            10000,
                        );
                    self.arith
                        .round_xn_over_d(t1, 1000 + self.pdf_page.pdf_cur_tm_a, 1000)
                };
                if s < 0 {
                    s_out = -s_out;
                }
                self.pdf_page.pdf_delta_h += s_out;
            };
            self.pdf_output.adv_char_width_s = round(s as f64 / 10.0);
            self.pdf_output.adv_char_width_s_out = s_out;
        } else {
            self.pdf_page.pdf_delta_h = self.pdf_page.pdf_delta_h
                + Scaled(self.get_pk_char_width(f.0, w.0));
        };
        Ok(())
    }

    /// Print `m/10^d` as real.
    ///
    /// §697
    pub fn pdf_print_real(&mut self, mut m: i32, mut d: i32) -> Result<(), Exit> {
        if m < 0 {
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
            })[self.pdf_output.pdf_ptr as usize] = 45;
            self.pdf_output.pdf_ptr += 1;
            m = -m;
        }
        self.pdf_print_int(m / self.pdf_output.ten_pow[d as usize])?;
        m = m % self.pdf_output.ten_pow[d as usize];
        if m > 0 {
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
            })[self.pdf_output.pdf_ptr as usize] = 46;
            self.pdf_output.pdf_ptr += 1;
            d -= 1;
            while m < self.pdf_output.ten_pow[d as usize] {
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
                })[self.pdf_output.pdf_ptr as usize] = 48;
                self.pdf_output.pdf_ptr += 1;
                d -= 1;
            }
            while m % 10 == 0 {
                m = m / 10;
            }
            self.pdf_print_int(m)?;
        }
        Ok(())
    }

    /// Print scaled as `bp`.
    ///
    /// §697
    pub fn pdf_print_bp(&mut self, mut s: Scaled) -> Result<(), Exit> {
        let t0 = self
            .pdf_output
            .divide_scaled(
                s,
                self.pdf_output.one_hundred_bp,
                self.pdf_page.fixed_decimal_digits + 2,
            )?
            .0;
        self.pdf_print_real(t0, self.pdf_page.fixed_decimal_digits)?;
        Ok(())
    }

    /// Take [`mag`] into account.
    ///
    /// §697
    ///
    /// [`mag`]: crate::equivalents::Equivalents::mag
    pub fn pdf_print_mag_bp(&mut self, mut s: Scaled) -> Result<(), Exit> {
        self.prepare_mag()?;
        if self.equivalents.mag() != 1000 {
            s = self.arith.round_xn_over_d(s, self.equivalents.mag(), 1000);
        }
        self.pdf_print_bp(s)?;
        Ok(())
    }
}
