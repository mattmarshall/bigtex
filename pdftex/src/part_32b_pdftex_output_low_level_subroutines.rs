//! Part 32b: pdfTeX output low-level subroutines
//!
//! # §686
//!
//! We use the similar subroutines to handle the output buffer for
//! PDF output. When compress is used, the state of writing to buffer
//! is held in `zip_write_state`. We must write the header of PDF
//! output file in initialization to ensure that it will be the first
//! written bytes.
//!
//! # §687
//!
//! The following macros are similar as for `DVI` buffer handling:
//!
//! # §694
//!
//! To print `scaled` value to PDF output we need some subroutines to ensure
//! accuracy.
use super::*;
/// Size of the PDF output buffer.
///
/// §686
pub const PDF_OP_BUF_SIZE: i32 = 16384;
/// Initial value of `pdf_os_buf_size`.
///
/// §686
pub const INF_PDF_OS_BUF_SIZE: i32 = 1;
/// Arbitrary upper hard limit of `pdf_os_buf_size`.
///
/// §686
pub const SUP_PDF_OS_BUF_SIZE: i32 = 5000000;
/// Maximum number of objects in object stream.
///
/// §686
pub const PDF_OS_MAX_OBJS: i32 = 100;
impl Tex {
    /// The file offset of last byte in PDF buffer that `pdf_ptr` points to.
    ///
    /// §687
    pub fn pdf_offset(&self) -> i32 {
        self.pdf_gone + self.pdf_ptr
    }
    /// Basic printing procedures for PDF output are very similar to TeX basic
    /// printing ones but the output is going to PDF buffer. Subroutines with
    /// suffix `_ln` append a new-line character to the PDF output.
    ///
    /// §693
    pub fn pdf_error(&mut self, mut t: i32, mut p: i32) {
        self.normalize_selector();
        if self.interaction == ERROR_STOP_MODE {}
        self.print_nl(264);
        self.print(1014);
        if t != 0 {
            self.print(288);
            self.print(t);
            self.print(41);
        }
        self.print(642);
        self.print(p);
        if self.interaction == ERROR_STOP_MODE {
            self.interaction = SCROLL_MODE;
        }
        if self.log_opened {
            self.error();
        }
        self.history = FATAL_ERROR_STOP;
        self.jump_out();
    }
    /// §693
    pub fn pdf_warning(
        &mut self,
        mut t: i32,
        mut p: i32,
        mut prepend_nl: bool,
        mut append_nl: bool,
    ) {
        if self.interaction == ERROR_STOP_MODE {}
        if prepend_nl {
            self.print_ln();
        }
        self.print(1015);
        if t != 0 {
            self.print(288);
            self.print(t);
            self.print(41);
        }
        self.print(642);
        self.print(p);
        if append_nl {
            self.print_ln();
        }
        if self.history == SPOTLESS {
            self.history = WARNING_ISSUED;
        }
    }
    /// Check that `s` bytes more fit into `pdf_os_buf`; increase it if required.
    ///
    /// §693
    pub fn pdf_os_get_os_buf(&mut self, mut s: i32) {
        let mut a: i32 = 0;
        if s > SUP_PDF_OS_BUF_SIZE - self.pdf_ptr {
            self.overflow(1016, self.pdf_os_buf_size);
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
    /// Prints an integer in octal form to PDF buffer.
    ///
    /// §693
    pub fn pdf_print_octal(&mut self, mut n: i32) {
        let mut k: i32 = 0;
        k = 0;
        loop {
            self.dig[k as usize] = (n % 8) as u8;
            n = n / 8;
            k += 1;
            if n == 0 {
                break;
            }
        };
        if k == 1 {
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
            })[self.pdf_ptr as usize] = 48;
            self.pdf_ptr += 1;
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
            })[self.pdf_ptr as usize] = 48;
            self.pdf_ptr += 1;
        }
        if k == 2 {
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
            })[self.pdf_ptr as usize] = 48;
            self.pdf_ptr += 1;
        }
        while k > 0 {
            k -= 1;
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
            })[self.pdf_ptr as usize] = (48 + self.dig[k as usize] as i32) as u8;
            self.pdf_ptr += 1;
        }
    }
    /// Print out a character to PDF buffer; the character will be printed in octal form in the following cases: chars \<= 32, backslash (92), left parenthesis (40) and right parenthesis (41).
    ///
    /// §693
    pub fn pdf_print_char(&mut self, mut f: i32, mut c: i32) {
        self.pdf_mark_char(f, c);
        if c <= 32 || c == 92 || c == 40 || c == 41 || c > 127 {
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
            })[self.pdf_ptr as usize] = 92;
            self.pdf_ptr += 1;
            self.pdf_print_octal(c);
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
            })[self.pdf_ptr as usize] = c as u8;
            self.pdf_ptr += 1;
        };
    }
    /// Print out a string to PDF buffer.
    ///
    /// §693
    pub fn pdf_print(&mut self, mut s: i32) {
        let mut j: i32 = 0;
        let mut c: i32 = 0;
        j = self.str_start[s as usize];
        while j < self.str_start[(s + 1) as usize] {
            c = self.str_pool[j as usize] as i32;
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
            })[self.pdf_ptr as usize] = c as u8;
            self.pdf_ptr += 1;
            j += 1;
        }
    }
    /// Test equality of strings.
    ///
    /// §693
    pub fn str_in_str(&mut self, mut s: i32, mut r: i32, mut i: i32) -> bool {
        let mut ret: bool = false;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        ret = false;
        if self.length(s) < i + self.length(r) {
            return ret;
        }
        j = i + self.str_start[s as usize];
        k = self.str_start[r as usize];
        while j < self.str_start[(s + 1) as usize]
            && k < self.str_start[(r + 1) as usize]
        {
            if self.str_pool[j as usize] as i32 != self.str_pool[k as usize] as i32 {
                return ret;
            }
            j += 1;
            k += 1;
        }
        ret = true;
        ret
    }
    /// Print out a integer to PDF buffer.
    ///
    /// §693
    pub fn pdf_print_int(&mut self, mut n: i32) {
        let mut k: i32 = 0;
        let mut m: i32 = 0;
        k = 0;
        if n < 0 {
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
            })[self.pdf_ptr as usize] = 45;
            self.pdf_ptr += 1;
            if n > -100000000 {
                n = -n;
            } else {
                m = -1 - n;
                n = m / 10;
                m = m % 10 + 1;
                k = 1;
                if m < 10 {
                    self.dig[0] = m as u8;
                } else {
                    self.dig[0] = 0;
                    n += 1;
                };
            };
        }
        loop {
            self.dig[k as usize] = (n % 10) as u8;
            n = n / 10;
            k += 1;
            if n == 0 {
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
    /// Prints two least significant digits in decimal form to PDF buffer.
    ///
    /// §693
    pub fn pdf_print_two(&mut self, mut n: i32) {
        n = (n).abs() % 100;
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
        })[self.pdf_ptr as usize] = (48 + n / 10) as u8;
        self.pdf_ptr += 1;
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
        })[self.pdf_ptr as usize] = (48 + n % 10) as u8;
        self.pdf_ptr += 1;
    }
    /// Return a string from tokens list.
    ///
    /// §693
    pub fn tokens_to_string(&mut self, mut p: i32) -> i32 {
        let mut ret: i32 = 0;
        if self.selector == NEW_STRING {
            self.pdf_error(1017, 1018);
        }
        self.old_setting = self.selector;
        self.selector = NEW_STRING;
        self.show_token_list(self.link(p), 0, POOL_SIZE - self.pool_ptr);
        self.selector = self.old_setting;
        self.last_tokens_string = self.make_string();
        ret = self.last_tokens_string;
        ret
    }
    /// The following function divides `s` by `m`. `dd` is number of decimal digits.
    /// The result is `r = (s/m) ×10^dd`, and the remainder after
    /// the division is `s - scaled_out`
    ///
    /// §696
    pub fn divide_scaled(&mut self, mut s: i32, mut m: i32, mut dd: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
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
            self.pdf_error(1019, 1020);
        } else if m >= 2147483647 / 10 {
            self.pdf_error(1019, 1021);
        }
        q = s / m;
        r = s % m;
        for i0 in 1..=dd {
            i = i0;
            q = 10 * q + 10 * r / m;
            r = 10 * r % m;
        }
        if 2 * r >= m {
            q += 1;
            r -= m;
        }
        self.scaled_out = sign * (s - r / self.ten_pow[dd as usize]);
        ret = sign * q;
        ret
    }
    /// §696
    pub fn round_xn_over_d(&mut self, mut x: i32, mut n: i32, mut d: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut positive: bool = false;
        let mut t: i32 = 0;
        let mut u: i32 = 0;
        let mut v: i32 = 0;
        if x >= 0 {
            positive = true;
        } else {
            x = -x;
            positive = false;
        };
        t = x % 32768 * n;
        u = x / 32768 * n + t / 32768;
        v = u % d * 32768 + t % 32768;
        if u / d >= 32768 {
            self.arith_error = true;
        } else {
            u = 32768 * (u / d) + v / d;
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
    /// Check if `s`-th bit (one-based) of `n` is set.
    ///
    /// §696
    pub fn is_bit_set(&mut self, mut n: i32, mut s: i32) -> bool {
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
    pub fn fix_int(&mut self, mut val: i32, mut min: i32, mut max: i32) -> i32 {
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
    /// This ensures that `pdf_major_version` and `pdf_minor_version` are set
    /// to reasonable values before any bytes have been written to the generated
    /// PDF file. We also save their current values in case the user tries to
    /// change them later, along with `pdf_objcompresslevel`,
    /// `pdf_image_hicolor`, and various other parameters that must be fixed
    /// before any PDF output happens.
    ///
    /// Here also the PDF file is opened by `ensure_pdf_open` and the PDF header
    /// is written.
    ///
    /// §690
    pub fn check_pdfversion(&mut self) {
        if !self.pdf_version_written {
            self.pdf_version_written = true;
            if self.pdf_major_version() < 1 {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(995);
                self.print_ln();
                self.help_ptr = 2;
                self.help_line[1] = 996;
                self.help_line[0] = 997;
                self.int_error(self.pdf_major_version());
                self.set_pdf_major_version(1);
            }
            if self.pdf_minor_version() < 0 || self.pdf_minor_version() > 9 {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(998);
                self.print_ln();
                self.help_ptr = 2;
                self.help_line[1] = 999;
                self.help_line[0] = 1000;
                self.int_error(self.pdf_minor_version());
                self.set_pdf_minor_version(4);
            }
            self.fixed_pdf_major_version = self.pdf_major_version();
            self.fixed_pdf_minor_version = self.pdf_minor_version();
            self.fixed_gamma = self.fix_int(self.pdf_gamma(), 0, 1000000);
            self.fixed_image_gamma = self
                .fix_int(self.pdf_image_gamma(), 0, 1000000);
            self.fixed_image_hicolor = (self.fix_int(self.pdf_image_hicolor(), 0, 1)
                != 0);
            self.fixed_image_apply_gamma = self
                .fix_int(self.pdf_image_apply_gamma(), 0, 1);
            self.fixed_pdf_objcompresslevel = self
                .fix_int(self.pdf_objcompresslevel(), 0, 3);
            self.fixed_pdf_draftmode = self.fix_int(self.pdf_draftmode(), 0, 1);
            self.fixed_inclusion_copy_font = self
                .fix_int(self.pdf_inclusion_copy_font(), 0, 1);
            if (self.fixed_pdf_major_version > 1
                || self.fixed_pdf_minor_version >= 5)
                && self.fixed_pdf_objcompresslevel > 0
            {
                self.pdf_os_enable = true;
            } else {
                if self.fixed_pdf_objcompresslevel > 0 {
                    self.pdf_warning(1001, 1002, true, true);
                    self.fixed_pdf_objcompresslevel = 0;
                }
                self.pdf_os_enable = false;
            };
            self.ensure_pdf_open();
            self.fix_pdfoutput();
            self.pdf_print(1003);
            self.pdf_print_int(self.fixed_pdf_major_version);
            self.pdf_print(46);
            self.pdf_print_int(self.fixed_pdf_minor_version);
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
            self.pdf_print(37);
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
            })[self.pdf_ptr as usize] = 208;
            self.pdf_ptr += 1;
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
            })[self.pdf_ptr as usize] = 212;
            self.pdf_ptr += 1;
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
            })[self.pdf_ptr as usize] = 197;
            self.pdf_ptr += 1;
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
            })[self.pdf_ptr as usize] = 216;
            self.pdf_ptr += 1;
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
        } else if self.fixed_pdf_minor_version != self.pdf_minor_version()
            || self.fixed_pdf_major_version != self.pdf_major_version()
        {
            self.pdf_error(1004, 1005);
        }
    }
    /// Checks that we have a name for the generated PDF file and that it’s open.
    ///
    /// §691
    pub fn ensure_pdf_open(&mut self) {
        if self.output_file_name != 0 {
            return;
        }
        if self.job_name == 0 {
            self.open_log_file();
        }
        self.pack_job_name(1006);
        if self.fixed_pdf_draftmode == 0 {
            while !{
                let mut t0 = take(&mut self.pdf_file);
                let r1 = self.b_open_out(&mut t0);
                self.pdf_file = t0;
                r1
            } {
                self.prompt_file_name(942, 1006);
            }
        }
        self.output_file_name = {
            let mut t2 = take(&mut self.pdf_file);
            let r3 = self.b_make_name_string(&mut t2);
            self.pdf_file = t2;
            r3
        };
    }
    /// Flush out the `pdf_buf`.
    ///
    /// The PDF buffer is flushed by calling `pdf_flush`, which checks the
    /// variable `zip_write_state` and will compress the buffer before flushing if
    /// necessary. We call `pdf_begin_stream` to begin a stream  and `pdf_end_stream`
    /// to finish it. The stream contents will be compressed if compression is turn on.
    ///
    /// §692
    pub fn pdf_flush(&mut self) {
        let mut saved_pdf_gone: i32 = 0;
        if !self.pdf_os_mode {
            saved_pdf_gone = self.pdf_gone;
            match self.zip_write_state {
                0 => {
                    if self.pdf_ptr > 0 {
                        if self.fixed_pdf_draftmode == 0 {
                            self.write_pdf(0, self.pdf_ptr - 1);
                        }
                        self.pdf_gone += self.pdf_ptr;
                        self.pdf_last_byte = ({
                            if self.pdf_buf == 0 {
                                &mut self.pdf_op_buf
                            } else {
                                &mut self.pdf_os_buf
                            }
                        })[(self.pdf_ptr - 1) as usize] as i32;
                    }
                }
                1 => {
                    if self.fixed_pdf_draftmode == 0 {
                        self.write_zip(false);
                    }
                }
                2 => {
                    if self.fixed_pdf_draftmode == 0 {
                        self.write_zip(true);
                    }
                    self.zip_write_state = 0;
                }
                _ => {}
            };
            self.pdf_ptr = 0;
            if saved_pdf_gone > self.pdf_gone {
                self.pdf_error(1007, 1008);
            }
        }
    }
    /// Begin a stream.
    ///
    /// §692
    pub fn pdf_begin_stream(&mut self) {
        self.pdf_print(1009);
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
        self.pdf_seek_write_length = true;
        self.pdf_stream_length_offset = self.pdf_offset() - 11;
        self.pdf_stream_length = 0;
        self.pdf_last_byte = 0;
        if self.pdf_compress_level() > 0 {
            self.pdf_print(1010);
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
            self.pdf_print(1012);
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
            self.pdf_flush();
            self.zip_write_state = 1;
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
            self.pdf_print(1012);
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
            self.pdf_save_offset = self.pdf_offset();
        };
    }
    /// End a stream.
    ///
    /// §692
    pub fn pdf_end_stream(&mut self) {
        if self.zip_write_state == 1 {
            self.zip_write_state = 2;
        } else {
            self.pdf_stream_length = self.pdf_offset() - self.pdf_save_offset;
        };
        self.pdf_flush();
        if self.pdf_seek_write_length {
            self.write_stream_length(
                self.pdf_stream_length,
                self.pdf_stream_length_offset,
            );
        }
        self.pdf_seek_write_length = false;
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
        self.pdf_print(1013);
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
        self.pdf_end_obj();
    }
    /// Update `pdf_delta_h` by character width `w` from font `f`.
    ///
    /// Next subroutines are needed for controlling spacing in PDF page description.
    /// For a given character `c` from a font `f`,
    /// the procedure `adv_char_width` advances `pdf_h`
    /// by *about* the amount `w`, which is the character width.
    /// But we cannot simply add `w` to `pdf_h`.
    /// Instead we have to bring the required shift into the same raster,
    /// on which also the `/Widths` array values,
    /// as they appear in the PDF file, are based.
    /// The `scaled_out` value is the `w` value moved into this raster.
    /// The `/Widths` values are used by the PDF reader independently
    /// to update its positions.
    /// So one has to be sure, that calculations are properly synchronized.
    /// Currently the `/Widths` array values are output
    /// with one digit after the decimal point,
    /// therefore the raster on which `adv_char_width` is operating
    /// is `1/10000` of the `pdf_font_size`.
    ///
    /// For PK fonts things are more complicated,
    /// as we have to deal with scaling bitmaps as well.
    ///
    /// §697
    pub fn adv_char_width(&mut self, mut f: i32, mut c: i32) {
        let mut w: i32 = 0;
        let mut s_out: i32 = 0;
        let mut s: i32 = 0;
        w = self
            .font_info[(self.width_base[f as usize]
                + self
                    .font_info[(self.char_base[f as usize] + c) as usize]
                    .qqqq_b0()) as usize]
            .int();
        if self.isscalable(f) {
            if self.pdf_cur_tm_a == 0 {
                s = self.divide_scaled(w, self.pdf_font_size[f as usize], 4);
                s_out = self.scaled_out;
                self.pdf_delta_h += s_out;
            } else {
                s = {
                    let t0 = self.round_xn_over_d(w, 1000, 1000 + self.pdf_cur_tm_a);
                    self.divide_scaled(t0, self.pdf_font_size[f as usize], 4)
                };
                s_out = {
                    let t1 = self
                        .round_xn_over_d(
                            self.pdf_font_size[f as usize],
                            (s).abs(),
                            10000,
                        );
                    self.round_xn_over_d(t1, 1000 + self.pdf_cur_tm_a, 1000)
                };
                if s < 0 {
                    s_out = -s_out;
                }
                self.pdf_delta_h += s_out;
            };
            self.adv_char_width_s = round(s as f64 / 10.0);
            self.adv_char_width_s_out = s_out;
        } else {
            self.pdf_delta_h = self.pdf_delta_h + self.get_pk_char_width(f, w);
        };
    }
    /// Print `m/10^d` as real.
    ///
    /// §697
    pub fn pdf_print_real(&mut self, mut m: i32, mut d: i32) {
        if m < 0 {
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
            })[self.pdf_ptr as usize] = 45;
            self.pdf_ptr += 1;
            m = -m;
        }
        self.pdf_print_int(m / self.ten_pow[d as usize]);
        m = m % self.ten_pow[d as usize];
        if m > 0 {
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
            })[self.pdf_ptr as usize] = 46;
            self.pdf_ptr += 1;
            d -= 1;
            while m < self.ten_pow[d as usize] {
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
                })[self.pdf_ptr as usize] = 48;
                self.pdf_ptr += 1;
                d -= 1;
            }
            while m % 10 == 0 {
                m = m / 10;
            }
            self.pdf_print_int(m);
        }
    }
    /// Print scaled as `bp`.
    ///
    /// §697
    pub fn pdf_print_bp(&mut self, mut s: i32) {
        let t0 = self
            .divide_scaled(s, self.one_hundred_bp, self.fixed_decimal_digits + 2);
        self.pdf_print_real(t0, self.fixed_decimal_digits);
    }
    /// Take `mag` into account.
    ///
    /// §697
    pub fn pdf_print_mag_bp(&mut self, mut s: i32) {
        self.prepare_mag();
        if self.mag() != 1000 {
            s = self.round_xn_over_d(s, self.mag(), 1000);
        }
        self.pdf_print_bp(s);
    }
}
