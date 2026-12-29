//! Part 7: Defining fonts
//!
//! # §57
//!
//! When `out_mode=the_works`, `DVItype` reads the postamble first and loads
//! all of the fonts defined there; then it processes the pages. In this
//! case, a `fnt_def` command should match a previous definition if and only
//! if the `fnt_def` being processed is not in the postamble. But if
//! `out_mode<the_works`, `DVItype` reads the pages first and the postamble
//! last, so the conventions are reversed: a `fnt_def` should match a previous
//! `fnt_def` if and only if the current one is a part of the postamble.
//!
//! A global variable `in_postamble` is provided to tell whether we are
//! processing the postamble or not.
//!
//! # §64
//!
//! If `p=0`, i.e., if no font directory has been specified, `DVItype`
//! is supposed to use the default font directory, which is a
//! system-dependent place where the standard fonts are kept.
//! The string variable `default_directory` contains the name of this area.
//!
//! # §66
//!
//! The string `cur_name` is supposed to be set to the external name of the
//! `TFM` file for the current font. This usually means that we need to
//! prepend the name of the default directory, and
//! to append the suffix ‘`.TFM`’. Furthermore, we change lower case letters
//! to upper case, since `cur_name` is a Pascal string.
use super::*;
/// Change this to the correct length.
///
/// §64
pub const DEFAULT_DIRECTORY_NAME_LENGTH: i32 = 9;
impl Dvitype {
    /// `e` is an external font number.
    ///
    /// The following subroutine does the necessary things when a `fnt_def`
    /// command is being processed.
    ///
    /// §59
    pub fn define_font(&mut self, mut e: i32) {
        let mut f: i32 = 0;
        let mut p: i32 = 0;
        let mut n: i32 = 0;
        let mut c: i32 = 0;
        let mut q: i32 = 0;
        let mut d: i32 = 0;
        let mut m: i32 = 0;
        let mut r: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut mismatch: bool = false;
        if self.nf == MAX_FONTS {
            self.output.write_char(b' ');
            self.output.write_text(b"DVItype capacity exceeded (max fonts=");
            self.output.write_int(MAX_FONTS, 1);
            self.output.write_text(b")!");
            self.jump_out();
        }
        self.font_num[self.nf as usize] = e;
        f = 0;
        while self.font_num[f as usize] != e {
            f += 1;
        }
        c = self.signed_quad();
        self.font_check_sum[self.nf as usize] = c;
        q = self.signed_quad();
        self.font_scaled_size[self.nf as usize] = q;
        d = self.signed_quad();
        self.font_design_size[self.nf as usize] = d;
        if q <= 0 || d <= 0 {
            m = 1000;
        } else {
            m = round(1000.0 * self.conv * q as f64 / (self.true_conv * d as f64));
        };
        p = self.get_byte();
        n = self.get_byte();
        if self.font_name[self.nf as usize] as i32 + n + p > NAME_SIZE {
            self.output.write_char(b' ');
            self.output.write_text(b"DVItype capacity exceeded (name size=");
            self.output.write_int(NAME_SIZE, 1);
            self.output.write_text(b")!");
            self.jump_out();
        }
        self.font_name[(self.nf + 1) as usize] = (self.font_name[self.nf as usize]
            as i32 + n + p) as u16;
        if self.showing {
            self.output.write_text(b": ");
        } else {
            self.output.write_text(b"Font ");
            self.output.write_int(e, 1);
            self.output.write_text(b": ");
        };
        if n + p == 0 {
            self.output.write_text(b"null font name!");
        } else {
            for i0 in self.font_name[self.nf as usize]
                as i32..=self.font_name[(self.nf + 1) as usize] as i32 - 1
            {
                k = i0;
                self.names[(k - 1) as usize] = self.get_byte() as u8;
            }
        };
        self.print_font(self.nf);
        if !self.showing {
            if m != 1000 {
                self.output.write_text(b" scaled ");
                self.output.write_int(m, 1);
            }
        }
        if self.out_mode == THE_WORKS && self.in_postamble
            || self.out_mode < THE_WORKS && !self.in_postamble
        {
            if f < self.nf {
                self.output.write_text(b"---this font was already defined!");
                self.output.write_ln();
            }
        } else if f == self.nf {
            self.output.write_text(b"---this font wasn't loaded before!");
            self.output.write_ln();
        }
        if f == self.nf {
            for i1 in 1..=NAME_LENGTH {
                k = i1;
                self.cur_name[(k - 1) as usize] = b' ';
            }
            if p == 0 {
                for i2 in 1..=DEFAULT_DIRECTORY_NAME_LENGTH {
                    k = i2;
                    self.cur_name[(k - 1) as usize] = self
                        .default_directory[(k - 1) as usize];
                }
                r = DEFAULT_DIRECTORY_NAME_LENGTH;
            } else {
                r = 0;
            };
            for i3 in self.font_name[self.nf as usize]
                as i32..=self.font_name[(self.nf + 1) as usize] as i32 - 1
            {
                k = i3;
                r += 1;
                if r + 4 > NAME_LENGTH {
                    self.output.write_char(b' ');
                    self.output
                        .write_text(
                            b"DVItype capacity exceeded (max font name length=",
                        );
                    self.output.write_int(NAME_LENGTH, 1);
                    self.output.write_text(b")!");
                    self.jump_out();
                }
                if self.names[(k - 1) as usize] as i32 >= 97
                    && self.names[(k - 1) as usize] as i32 <= 122
                {
                    self.cur_name[(r - 1) as usize] = self
                        .xchr[(self.names[(k - 1) as usize] as i32 - 32) as usize];
                } else {
                    self.cur_name[(r - 1) as usize] = self
                        .xchr[self.names[(k - 1) as usize] as i32 as usize];
                };
            }
            self.cur_name[(r + 1 - 1) as usize] = b'.';
            self.cur_name[(r + 2 - 1) as usize] = b'T';
            self.cur_name[(r + 3 - 1) as usize] = b'F';
            self.cur_name[(r + 4 - 1) as usize] = b'M';
            self.open_tfm_file();
            if self.tfm_file.eof() {
                self.output.write_text(b"---not loaded, TFM file can't be opened!");
            } else if q <= 0 || q >= 134217728 {
                self.output.write_text(b"---not loaded, bad scale (");
                self.output.write_int(q, 1);
                self.output.write_text(b")!");
            } else if d <= 0 || d >= 134217728 {
                self.output.write_text(b"---not loaded, bad design size (");
                self.output.write_int(d, 1);
                self.output.write_text(b")!");
            } else if self.in_tfm(q) {
                self.font_space[self.nf as usize] = q / 6;
                if c != 0 && self.tfm_check_sum != 0 && c != self.tfm_check_sum {
                    self.output.write_text(b"---beware: check sums do not agree!");
                    self.output.write_ln();
                    self.output.write_text(b"   (");
                    self.output.write_int(c, 1);
                    self.output.write_text(b" vs. ");
                    self.output.write_int(self.tfm_check_sum, 1);
                    self.output.write_char(b')');
                    self.output.write_ln();
                    self.output.write_text(b"   ");
                }
                if (self.tfm_design_size - d).abs() > 2 {
                    self.output.write_text(b"---beware: design sizes do not agree!");
                    self.output.write_ln();
                    self.output.write_text(b"   (");
                    self.output.write_int(d, 1);
                    self.output.write_text(b" vs. ");
                    self.output.write_int(self.tfm_design_size, 1);
                    self.output.write_char(b')');
                    self.output.write_ln();
                    self.output.write_text(b"   ");
                }
                self.output.write_text(b"---loaded at size ");
                self.output.write_int(q, 1);
                self.output.write_text(b" DVI units");
                d = round(
                    100.0 * self.conv * q as f64 / (self.true_conv * d as f64),
                );
                if d != 100 {
                    self.output.write_char(b' ');
                    self.output.write_ln();
                    self.output.write_text(b" (this font is magnified ");
                    self.output.write_int(d, 1);
                    self.output.write_text(b"%)");
                }
                self.nf += 1;
            }
            if self.out_mode == ERRORS_ONLY {
                self.output.write_char(b' ');
                self.output.write_ln();
            }
        } else {
            if self.font_check_sum[f as usize] != c {
                self.output
                    .write_text(b"---check sum doesn't match previous definition!");
                self.output.write_ln();
            }
            if self.font_scaled_size[f as usize] != q {
                self.output
                    .write_text(
                        b"---scaled size doesn't match previous definition!",
                    );
                self.output.write_ln();
            }
            if self.font_design_size[f as usize] != d {
                self.output
                    .write_text(
                        b"---design size doesn't match previous definition!",
                    );
                self.output.write_ln();
            }
            j = self.font_name[f as usize] as i32;
            k = self.font_name[self.nf as usize] as i32;
            if self.font_name[(f + 1) as usize] as i32 - j
                != self.font_name[(self.nf + 1) as usize] as i32 - k
            {
                mismatch = true;
            } else {
                mismatch = false;
                while j < self.font_name[(f + 1) as usize] as i32 {
                    if self.names[(j - 1) as usize] as i32
                        != self.names[(k - 1) as usize] as i32
                    {
                        mismatch = true;
                    }
                    j += 1;
                    k += 1;
                }
            };
            if mismatch {
                self.output
                    .write_text(b"---font name doesn't match previous definition!");
                self.output.write_ln();
            }
        };
    }
}
