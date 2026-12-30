//! The main program.
//!
//! Methods of [`Dvitype`]:
//!
//! - [`main_program`](crate::Dvitype::main_program): Now we are ready to put it all together.
//!
//! # The main program
//!
//! Part 13 of the book, §107 to §111.
//!
//! ## §108
//!
//! The main program needs a few global variables in order to do its work.
//!
//! ## §109
//!
//! A `DVI`-reading program that reads the postamble first need not look at the
//! preamble; but `DVItype` looks at the preamble in order to do error
//! checking, and to display the introductory comment.
//!
//! ## §110
//!
//! The conversion factor [`conv`] is figured as follows: There are exactly
//! `n/d` decimicrons per `DVI` unit, and 254000 decimicrons per inch,
//! and [`resolution`] pixels per inch. Then we have to adjust this
//! by the stated amount of magnification.
//!
//! ## §111
//!
//! The code shown here uses a convention that has proved to be useful:
//! If the starting page was specified as, e.g., ‘`1.*.-5`’, then
//! all page numbers in the file are displayed by showing the values of
//! counts 0, 1, and 2, separated by dots. Such numbers can, for example,
//! be displayed on the console of a printer when it is working on that
//! page.
//!
//! # System-dependent changes
//!
//! Part 14 of the book, §112 to §112.
//!
//! ## §112
//!
//! This section should be replaced, if necessary, by changes to the program
//! that are necessary to make `DVItype` work at a particular installation.
//! It is usually best to design your change file so that all changes to
//! previous sections preserve the section numbering; then everybody’s version
//! will be consistent with the printed program. More extensive changes,
//! which introduce new sections, can be inserted here; then only the index
//! itself will get a new section number.
//!
//! # Index
//!
//! Part 15 of the book, §113.
//!
//! ## §113
//!
//! Pointers to error messages appear here together with the section numbers
//! where each identifier is used.
//!
//! [`conv`]: field@crate::fonts::Fonts::conv
//! [`resolution`]: field@crate::options::Options::resolution

use crate::Dvitype;
use crate::config::{Exit, jump_out};
use crate::dvi::{BOP, ID_BYTE, POST, PRE};
use crate::options::THE_WORKS;

/// The main program.
pub struct Job {
    /// General purpose registers.
    ///
    /// §108
    pub k: i32,
    /// General purpose registers.
    ///
    /// §108
    pub m: i32,
    /// General purpose registers.
    ///
    /// §108
    pub n: i32,
    /// General purpose registers.
    ///
    /// §108
    pub p: i32,
    /// General purpose registers.
    ///
    /// §108
    pub q: i32,
}

impl Default for Job {
    fn default() -> Self {
        Job {
            k: 0,
            m: 0,
            n: 0,
            p: 0,
            q: 0,
        }
    }
}

/// # The main program
///
/// See [`job`](crate::job).
impl Dvitype {
    /// Now we are ready to put it all together. This is where `DVItype` starts,
    /// and where it ends.
    ///
    /// §107
    pub fn main_program(&mut self, mut state: usize) -> Result<(), Exit> {
        'machine0: loop {
            match state {
                0 => {
                    self.initialize();
                    self.options.dialog(&mut self.chars, &mut self.text);
                    self.files.open_dvi_file();
                    self.job.p = self.files.get_byte();
                    if self.job.p != PRE {
                        self.text.output.write_char(b' ');
                        self.text.output.write_text(b"Bad DVI file: ");
                        self.text
                            .output
                            .write_text(b"First byte isn't start of preamble!");
                        self.text.output.write_char(b'!');
                        jump_out()?;
                    }
                    self.job.p = self.files.get_byte();
                    if self.job.p != ID_BYTE {
                        self.text
                            .output
                            .write_text(b"identification in byte 1 should be ");
                        self.text.output.write_int(ID_BYTE, 1);
                        self.text.output.write_char(b'!');
                        self.text.output.write_ln();
                    }
                    self.fonts.numerator = self.files.signed_quad();
                    self.fonts.denominator = self.files.signed_quad();
                    if self.fonts.numerator <= 0 {
                        self.text.output.write_char(b' ');
                        self.text.output.write_text(b"Bad DVI file: ");
                        self.text.output.write_text(b"numerator is ");
                        self.text.output.write_int(self.fonts.numerator, 1);
                        self.text.output.write_char(b'!');
                        jump_out()?;
                    }
                    if self.fonts.denominator <= 0 {
                        self.text.output.write_char(b' ');
                        self.text.output.write_text(b"Bad DVI file: ");
                        self.text.output.write_text(b"denominator is ");
                        self.text.output.write_int(self.fonts.denominator, 1);
                        self.text.output.write_char(b'!');
                        jump_out()?;
                    }
                    self.text.output.write_text(b"numerator/denominator=");
                    self.text.output.write_int(self.fonts.numerator, 1);
                    self.text.output.write_char(b'/');
                    self.text.output.write_int(self.fonts.denominator, 1);
                    self.text.output.write_ln();
                    self.fonts.tfm_conv = 25400000.0 / self.fonts.numerator as f64
                        * (self.fonts.denominator as f64 / 473628672.0) / 16.0;
                    self.fonts.conv = self.fonts.numerator as f64 / 254000.0
                        * (self.options.resolution / self.fonts.denominator as f64);
                    self.fonts.mag = self.files.signed_quad();
                    if self.options.new_mag > 0 {
                        self.fonts.mag = self.options.new_mag;
                    } else if self.fonts.mag <= 0 {
                        self.text.output.write_char(b' ');
                        self.text.output.write_text(b"Bad DVI file: ");
                        self.text.output.write_text(b"magnification is ");
                        self.text.output.write_int(self.fonts.mag, 1);
                        self.text.output.write_char(b'!');
                        jump_out()?;
                    }
                    self.fonts.true_conv = self.fonts.conv;
                    self.fonts.conv = self.fonts.true_conv
                        * (self.fonts.mag as f64 / 1000.0);
                    self.text.output.write_text(b"magnification=");
                    self.text.output.write_int(self.fonts.mag, 1);
                    self.text.output.write_text(b"; ");
                    self.text.output.write_real(self.fonts.conv, 16, 8);
                    self.text.output.write_text(b" pixels per DVI unit");
                    self.text.output.write_ln();
                    self.job.p = self.files.get_byte();
                    self.text.output.write_char(b'\'');
                    while self.job.p > 0 {
                        self.job.p -= 1;
                        let t1 = self.chars.xchr[self.files.get_byte() as usize];
                        self.text.output.write_char(t1);
                    }
                    self.text.output.write_char(b'\'');
                    self.text.output.write_ln();
                    self.postamble.after_pre = self.files.cur_loc;
                    if self.options.out_mode == THE_WORKS {
                        self.job.n = self.files.dvi_length();
                        if self.job.n < 53 {
                            self.text.output.write_char(b' ');
                            self.text.output.write_text(b"Bad DVI file: ");
                            self.text.output.write_text(b"only ");
                            self.text.output.write_int(self.job.n, 1);
                            self.text.output.write_text(b" bytes long");
                            self.text.output.write_char(b'!');
                            jump_out()?;
                        }
                        self.job.m = self.job.n - 4;
                        loop {
                            if self.job.m == 0 {
                                self.text.output.write_char(b' ');
                                self.text.output.write_text(b"Bad DVI file: ");
                                self.text.output.write_text(b"all 223s");
                                self.text.output.write_char(b'!');
                                jump_out()?;
                            }
                            self.files.move_to_byte(self.job.m);
                            self.job.k = self.files.get_byte();
                            self.job.m -= 1;
                            if self.job.k != 223 {
                                break;
                            }
                        };
                        if self.job.k != ID_BYTE {
                            self.text.output.write_char(b' ');
                            self.text.output.write_text(b"Bad DVI file: ");
                            self.text.output.write_text(b"ID byte is ");
                            self.text.output.write_int(self.job.k, 1);
                            self.text.output.write_char(b'!');
                            jump_out()?;
                        }
                        self.files.move_to_byte(self.job.m - 3);
                        self.job.q = self.files.signed_quad();
                        if self.job.q < 0 || self.job.q > self.job.m - 33 {
                            self.text.output.write_char(b' ');
                            self.text.output.write_text(b"Bad DVI file: ");
                            self.text.output.write_text(b"post pointer ");
                            self.text.output.write_int(self.job.q, 1);
                            self.text.output.write_text(b" at byte ");
                            self.text.output.write_int(self.job.m - 3, 1);
                            self.text.output.write_char(b'!');
                            jump_out()?;
                        }
                        self.files.move_to_byte(self.job.q);
                        self.job.k = self.files.get_byte();
                        if self.job.k != POST {
                            self.text.output.write_char(b' ');
                            self.text.output.write_text(b"Bad DVI file: ");
                            self.text.output.write_text(b"byte ");
                            self.text.output.write_int(self.job.q, 1);
                            self.text.output.write_text(b" is not post");
                            self.text.output.write_char(b'!');
                            jump_out()?;
                        }
                        self.postamble.post_loc = self.job.q;
                        self.postamble.first_backpointer = self.files.signed_quad();
                        self.definitions.in_postamble = true;
                        self.read_postamble()?;
                        self.definitions.in_postamble = false;
                        self.job.q = self.postamble.post_loc;
                        self.job.p = self.postamble.first_backpointer;
                        self.postamble.start_loc = -1;
                        if self.job.p < 0 {
                            self.definitions.in_postamble = true;
                        } else {
                            loop {
                                if self.job.p > self.job.q - 46 {
                                    self.text.output.write_char(b' ');
                                    self.text.output.write_text(b"Bad DVI file: ");
                                    self.text.output.write_text(b"page link ");
                                    self.text.output.write_int(self.job.p, 1);
                                    self.text.output.write_text(b" after byte ");
                                    self.text.output.write_int(self.job.q, 1);
                                    self.text.output.write_char(b'!');
                                    jump_out()?;
                                }
                                self.job.q = self.job.p;
                                self.files.move_to_byte(self.job.q);
                                self.job.k = self.files.get_byte();
                                if self.job.k == BOP {
                                    self.symbolic.page_count += 1;
                                } else {
                                    self.text.output.write_char(b' ');
                                    self.text.output.write_text(b"Bad DVI file: ");
                                    self.text.output.write_text(b"byte ");
                                    self.text.output.write_int(self.job.q, 1);
                                    self.text.output.write_text(b" is not bop");
                                    self.text.output.write_char(b'!');
                                    jump_out()?;
                                };
                                for i2 in 0..=9 {
                                    self.job.k = i2;
                                    self.options.count[self.job.k as usize] = self
                                        .files
                                        .signed_quad();
                                }
                                self.job.p = self.files.signed_quad();
                                if self.options.start_match() {
                                    self.postamble.start_loc = self.job.q;
                                    self.pages.old_backpointer = self.job.p;
                                }
                                if self.job.p < 0 {
                                    break;
                                }
                            };
                            if self.postamble.start_loc < 0 {
                                self.text.output.write_char(b' ');
                                self.text
                                    .output
                                    .write_text(b"starting page number could not be found!");
                                jump_out()?;
                            }
                            if self.pages.old_backpointer < 0 {
                                self.postamble.start_loc = self.postamble.after_pre;
                            }
                            self.files.move_to_byte(self.postamble.start_loc);
                        };
                        if self.symbolic.page_count != self.symbolic.total_pages {
                            self.text.output.write_text(b"there are really ");
                            self.text.output.write_int(self.symbolic.page_count, 1);
                            self.text.output.write_text(b" pages, not ");
                            self.text.output.write_int(self.symbolic.total_pages, 1);
                            self.text.output.write_char(b'!');
                            self.text.output.write_ln();
                        }
                    }
                    self.skip_pages(false)?;
                    if !self.definitions.in_postamble {
                        'l30: while self.options.max_pages > 0 {
                            self.options.max_pages -= 1;
                            self.text.output.write_char(b' ');
                            self.text.output.write_ln();
                            self.text.output.write_int(self.files.cur_loc - 45, 1);
                            self.text.output.write_text(b": beginning of page ");
                            for i3 in 0..=self.options.start_vals {
                                self.job.k = i3;
                                self.text
                                    .output
                                    .write_int(self.options.count[self.job.k as usize], 1);
                                if self.job.k < self.options.start_vals {
                                    self.text.output.write_char(b'.');
                                } else {
                                    self.text.output.write_char(b' ');
                                    self.text.output.write_ln();
                                };
                            }
                            if !self.do_page()? {
                                self.text.output.write_char(b' ');
                                self.text.output.write_text(b"Bad DVI file: ");
                                self.text.output.write_text(b"page ended unexpectedly");
                                self.text.output.write_char(b'!');
                                jump_out()?;
                            }
                            self.scan_bop()?;
                            if self.definitions.in_postamble {
                                break 'l30;
                            }
                        }
                    }
                    if self.options.out_mode < THE_WORKS {
                        if !self.definitions.in_postamble {
                            self.skip_pages(true)?;
                        }
                        if self.files.signed_quad() != self.pages.old_backpointer {
                            self.text.output.write_text(b"backpointer in byte ");
                            self.text.output.write_int(self.files.cur_loc - 4, 1);
                            self.text.output.write_text(b" should be ");
                            self.text.output.write_int(self.pages.old_backpointer, 1);
                            self.text.output.write_char(b'!');
                            self.text.output.write_ln();
                        }
                        self.read_postamble()?;
                    }
                    state = 1;
                }
                _ => {
                    break 'machine0;
                }
            };
        };
        Ok(())
    }
}
