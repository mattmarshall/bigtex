//! Defining fonts.
//!
//! Methods of [`Dvitype`]:
//!
//! - [`define_font`](crate::Dvitype::define_font): `e` is an external font number.
//!
//! # Defining fonts
//!
//! Part 7 of the book, §57 to §66.
//!
//! ## §57
//!
//! When `out_mode=the_works`, `DVItype` reads the postamble first and loads
//! all of the fonts defined there; then it processes the pages. In this
//! case, a `fnt_def` command should match a previous definition if and only
//! if the `fnt_def` being processed is not in the postamble. But if
//! `out_mode<the_works`, `DVItype` reads the pages first and the postamble
//! last, so the conventions are reversed: a `fnt_def` should match a previous
//! `fnt_def` if and only if the current one is a part of the postamble.
//!
//! A global variable [`in_postamble`] is provided to tell whether we are
//! processing the postamble or not.
//!
//! ## §64
//!
//! If `p=0`, i.e., if no font directory has been specified, `DVItype`
//! is supposed to use the default font directory, which is a
//! system-dependent place where the standard fonts are kept.
//! The string variable [`default_directory`] contains the name of this area.
//!
//! ## §66
//!
//! The string [`cur_name`] is supposed to be set to the external name of the
//! `TFM` file for the current font. This usually means that we need to
//! prepend the name of the default directory, and
//! to append the suffix ‘`.TFM`’. Furthermore, we change lower case letters
//! to upper case, since [`cur_name`] is a Pascal string.
//!
//! [`cur_name`]: field@crate::dvi::read::Files::cur_name
//! [`default_directory`]: field@crate::fonts::define::FontDefinitions::default_directory
//! [`in_postamble`]: field@crate::fonts::define::FontDefinitions::in_postamble

use crate::Dvitype;
use crate::config::{Exit, MAX_FONTS, NAME_LENGTH, NAME_SIZE, jump_out};
use crate::options::{ERRORS_ONLY, THE_WORKS};
use pascal_rt::{boxed, round};

/// Change this to the correct length.
///
/// §64
pub const DEFAULT_DIRECTORY_NAME_LENGTH: i32 = 9;

/// Defining fonts.
pub struct FontDefinitions {
    /// Are we reading the postamble?
    ///
    /// §57
    pub in_postamble: bool,
    /// §64
    pub default_directory: Box<[u8]>,
}

impl Default for FontDefinitions {
    fn default() -> Self {
        FontDefinitions {
            in_postamble: false,
            default_directory: boxed(9),
        }
    }
}

/// # Defining fonts
///
/// See [`fonts::define`](crate::fonts::define).
impl Dvitype {
    /// `e` is an external font number.
    ///
    /// The following subroutine does the necessary things when a `fnt_def`
    /// command is being processed.
    ///
    /// §59
    pub fn define_font(&mut self, mut e: i32) -> Result<(), Exit> {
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
        if self.fonts.nf == MAX_FONTS {
            self.text.output.write_char(b' ');
            self.text.output.write_text(b"DVItype capacity exceeded (max fonts=");
            self.text.output.write_int(MAX_FONTS, 1);
            self.text.output.write_text(b")!");
            jump_out()?;
        }
        self.fonts.font_num[self.fonts.nf as usize] = e;
        f = 0;
        while self.fonts.font_num[f as usize] != e {
            f += 1;
        }
        c = self.files.signed_quad();
        self.fonts.font_check_sum[self.fonts.nf as usize] = c;
        q = self.files.signed_quad();
        self.fonts.font_scaled_size[self.fonts.nf as usize] = q;
        d = self.files.signed_quad();
        self.fonts.font_design_size[self.fonts.nf as usize] = d;
        if q <= 0 || d <= 0 {
            m = 1000;
        } else {
            m = round(
                1000.0 * self.fonts.conv * q as f64 / (self.fonts.true_conv * d as f64),
            );
        };
        p = self.files.get_byte();
        n = self.files.get_byte();
        if self.fonts.font_name[self.fonts.nf as usize] as i32 + n + p > NAME_SIZE {
            self.text.output.write_char(b' ');
            self.text.output.write_text(b"DVItype capacity exceeded (name size=");
            self.text.output.write_int(NAME_SIZE, 1);
            self.text.output.write_text(b")!");
            jump_out()?;
        }
        self.fonts.font_name[(self.fonts.nf + 1) as usize] = (self
            .fonts
            .font_name[self.fonts.nf as usize] as i32 + n + p) as u16;
        if self.symbolic.showing {
            self.text.output.write_text(b": ");
        } else {
            self.text.output.write_text(b"Font ");
            self.text.output.write_int(e, 1);
            self.text.output.write_text(b": ");
        };
        if n + p == 0 {
            self.text.output.write_text(b"null font name!");
        } else {
            for i0 in self.fonts.font_name[self.fonts.nf as usize]
                as i32..=self.fonts.font_name[(self.fonts.nf + 1) as usize] as i32 - 1
            {
                k = i0;
                self.fonts.names[(k - 1) as usize] = self.files.get_byte() as u8;
            }
        };
        self.fonts.print_font(self.fonts.nf, &mut self.chars, &mut self.text);
        if !self.symbolic.showing {
            if m != 1000 {
                self.text.output.write_text(b" scaled ");
                self.text.output.write_int(m, 1);
            }
        }
        if self.options.out_mode == THE_WORKS && self.definitions.in_postamble
            || self.options.out_mode < THE_WORKS && !self.definitions.in_postamble
        {
            if f < self.fonts.nf {
                self.text.output.write_text(b"---this font was already defined!");
                self.text.output.write_ln();
            }
        } else if f == self.fonts.nf {
            self.text.output.write_text(b"---this font wasn't loaded before!");
            self.text.output.write_ln();
        }
        if f == self.fonts.nf {
            for i1 in 1..=NAME_LENGTH {
                k = i1;
                self.files.cur_name[(k - 1) as usize] = b' ';
            }
            if p == 0 {
                for i2 in 1..=DEFAULT_DIRECTORY_NAME_LENGTH {
                    k = i2;
                    self.files.cur_name[(k - 1) as usize] = self
                        .definitions
                        .default_directory[(k - 1) as usize];
                }
                r = DEFAULT_DIRECTORY_NAME_LENGTH;
            } else {
                r = 0;
            };
            for i3 in self.fonts.font_name[self.fonts.nf as usize]
                as i32..=self.fonts.font_name[(self.fonts.nf + 1) as usize] as i32 - 1
            {
                k = i3;
                r += 1;
                if r + 4 > NAME_LENGTH {
                    self.text.output.write_char(b' ');
                    self.text
                        .output
                        .write_text(b"DVItype capacity exceeded (max font name length=");
                    self.text.output.write_int(NAME_LENGTH, 1);
                    self.text.output.write_text(b")!");
                    jump_out()?;
                }
                if self.fonts.names[(k - 1) as usize] as i32 >= 97
                    && self.fonts.names[(k - 1) as usize] as i32 <= 122
                {
                    self.files.cur_name[(r - 1) as usize] = self
                        .chars
                        .xchr[(self.fonts.names[(k - 1) as usize] as i32 - 32) as usize];
                } else {
                    self.files.cur_name[(r - 1) as usize] = self
                        .chars
                        .xchr[self.fonts.names[(k - 1) as usize] as i32 as usize];
                };
            }
            self.files.cur_name[(r + 1 - 1) as usize] = b'.';
            self.files.cur_name[(r + 2 - 1) as usize] = b'T';
            self.files.cur_name[(r + 3 - 1) as usize] = b'F';
            self.files.cur_name[(r + 4 - 1) as usize] = b'M';
            self.files.open_tfm_file();
            if self.files.tfm_file.eof() {
                self.text.output.write_text(b"---not loaded, TFM file can't be opened!");
            } else if q <= 0 || q >= 134217728 {
                self.text.output.write_text(b"---not loaded, bad scale (");
                self.text.output.write_int(q, 1);
                self.text.output.write_text(b")!");
            } else if d <= 0 || d >= 134217728 {
                self.text.output.write_text(b"---not loaded, bad design size (");
                self.text.output.write_int(d, 1);
                self.text.output.write_text(b")!");
            } else if self.fonts.in_tfm(q, &mut self.files, &mut self.text) {
                self.fonts.font_space[self.fonts.nf as usize] = q / 6;
                if c != 0 && self.fonts.tfm_check_sum != 0
                    && c != self.fonts.tfm_check_sum
                {
                    self.text.output.write_text(b"---beware: check sums do not agree!");
                    self.text.output.write_ln();
                    self.text.output.write_text(b"   (");
                    self.text.output.write_int(c, 1);
                    self.text.output.write_text(b" vs. ");
                    self.text.output.write_int(self.fonts.tfm_check_sum, 1);
                    self.text.output.write_char(b')');
                    self.text.output.write_ln();
                    self.text.output.write_text(b"   ");
                }
                if (self.fonts.tfm_design_size - d).abs() > 2 {
                    self.text
                        .output
                        .write_text(b"---beware: design sizes do not agree!");
                    self.text.output.write_ln();
                    self.text.output.write_text(b"   (");
                    self.text.output.write_int(d, 1);
                    self.text.output.write_text(b" vs. ");
                    self.text.output.write_int(self.fonts.tfm_design_size, 1);
                    self.text.output.write_char(b')');
                    self.text.output.write_ln();
                    self.text.output.write_text(b"   ");
                }
                self.text.output.write_text(b"---loaded at size ");
                self.text.output.write_int(q, 1);
                self.text.output.write_text(b" DVI units");
                d = round(
                    100.0 * self.fonts.conv * q as f64
                        / (self.fonts.true_conv * d as f64),
                );
                if d != 100 {
                    self.text.output.write_char(b' ');
                    self.text.output.write_ln();
                    self.text.output.write_text(b" (this font is magnified ");
                    self.text.output.write_int(d, 1);
                    self.text.output.write_text(b"%)");
                }
                self.fonts.nf += 1;
            }
            if self.options.out_mode == ERRORS_ONLY {
                self.text.output.write_char(b' ');
                self.text.output.write_ln();
            }
        } else {
            if self.fonts.font_check_sum[f as usize] != c {
                self.text
                    .output
                    .write_text(b"---check sum doesn't match previous definition!");
                self.text.output.write_ln();
            }
            if self.fonts.font_scaled_size[f as usize] != q {
                self.text
                    .output
                    .write_text(b"---scaled size doesn't match previous definition!");
                self.text.output.write_ln();
            }
            if self.fonts.font_design_size[f as usize] != d {
                self.text
                    .output
                    .write_text(b"---design size doesn't match previous definition!");
                self.text.output.write_ln();
            }
            j = self.fonts.font_name[f as usize] as i32;
            k = self.fonts.font_name[self.fonts.nf as usize] as i32;
            if self.fonts.font_name[(f + 1) as usize] as i32 - j
                != self.fonts.font_name[(self.fonts.nf + 1) as usize] as i32 - k
            {
                mismatch = true;
            } else {
                mismatch = false;
                while j < self.fonts.font_name[(f + 1) as usize] as i32 {
                    if self.fonts.names[(j - 1) as usize] as i32
                        != self.fonts.names[(k - 1) as usize] as i32
                    {
                        mismatch = true;
                    }
                    j += 1;
                    k += 1;
                }
            };
            if mismatch {
                self.text
                    .output
                    .write_text(b"---font name doesn't match previous definition!");
                self.text.output.write_ln();
            }
        };
        Ok(())
    }
}
