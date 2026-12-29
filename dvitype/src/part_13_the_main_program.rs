//! Part 13: The main program
//!
//! # §108
//!
//! The main program needs a few global variables in order to do its work.
//!
//! # §109
//!
//! A `DVI`-reading program that reads the postamble first need not look at the
//! preamble; but `DVItype` looks at the preamble in order to do error
//! checking, and to display the introductory comment.
//!
//! # §110
//!
//! The conversion factor `conv` is figured as follows: There are exactly
//! `n/d` decimicrons per `DVI` unit, and 254000 decimicrons per inch,
//! and `resolution` pixels per inch. Then we have to adjust this
//! by the stated amount of magnification.
//!
//! # §111
//!
//! The code shown here uses a convention that has proved to be useful:
//! If the starting page was specified as, e.g., ‘`1.*.-5`’, then
//! all page numbers in the file are displayed by showing the values of
//! counts 0, 1, and 2, separated by dots. Such numbers can, for example,
//! be displayed on the console of a printer when it is working on that
//! page.
use super::*;
impl Dvitype {
    /// Now we are ready to put it all together. This is where `DVItype` starts,
    /// and where it ends.
    ///
    /// §107
    pub fn main_program(&mut self, mut state: usize) {
        'machine0: loop {
            match state {
                0 => {
                    self.initialize();
                    self.dialog();
                    self.open_dvi_file();
                    self.p = self.get_byte();
                    if self.p != PRE {
                        self.output.write_char(b' ');
                        self.output.write_text(b"Bad DVI file: ");
                        self.output
                            .write_text(b"First byte isn't start of preamble!");
                        self.output.write_char(b'!');
                        self.jump_out();
                    }
                    self.p = self.get_byte();
                    if self.p != ID_BYTE {
                        self.output
                            .write_text(b"identification in byte 1 should be ");
                        self.output.write_int(ID_BYTE, 1);
                        self.output.write_char(b'!');
                        self.output.write_ln();
                    }
                    self.numerator = self.signed_quad();
                    self.denominator = self.signed_quad();
                    if self.numerator <= 0 {
                        self.output.write_char(b' ');
                        self.output.write_text(b"Bad DVI file: ");
                        self.output.write_text(b"numerator is ");
                        self.output.write_int(self.numerator, 1);
                        self.output.write_char(b'!');
                        self.jump_out();
                    }
                    if self.denominator <= 0 {
                        self.output.write_char(b' ');
                        self.output.write_text(b"Bad DVI file: ");
                        self.output.write_text(b"denominator is ");
                        self.output.write_int(self.denominator, 1);
                        self.output.write_char(b'!');
                        self.jump_out();
                    }
                    self.output.write_text(b"numerator/denominator=");
                    self.output.write_int(self.numerator, 1);
                    self.output.write_char(b'/');
                    self.output.write_int(self.denominator, 1);
                    self.output.write_ln();
                    self.tfm_conv = 25400000.0 / self.numerator as f64
                        * (self.denominator as f64 / 473628672.0) / 16.0;
                    self.conv = self.numerator as f64 / 254000.0
                        * (self.resolution / self.denominator as f64);
                    self.mag = self.signed_quad();
                    if self.new_mag > 0 {
                        self.mag = self.new_mag;
                    } else if self.mag <= 0 {
                        self.output.write_char(b' ');
                        self.output.write_text(b"Bad DVI file: ");
                        self.output.write_text(b"magnification is ");
                        self.output.write_int(self.mag, 1);
                        self.output.write_char(b'!');
                        self.jump_out();
                    }
                    self.true_conv = self.conv;
                    self.conv = self.true_conv * (self.mag as f64 / 1000.0);
                    self.output.write_text(b"magnification=");
                    self.output.write_int(self.mag, 1);
                    self.output.write_text(b"; ");
                    self.output.write_real(self.conv, 16, 8);
                    self.output.write_text(b" pixels per DVI unit");
                    self.output.write_ln();
                    self.p = self.get_byte();
                    self.output.write_char(b'\'');
                    while self.p > 0 {
                        self.p -= 1;
                        let t1 = self.xchr[self.get_byte() as usize];
                        self.output.write_char(t1);
                    }
                    self.output.write_char(b'\'');
                    self.output.write_ln();
                    self.after_pre = self.cur_loc;
                    if self.out_mode == THE_WORKS {
                        self.n = self.dvi_length();
                        if self.n < 53 {
                            self.output.write_char(b' ');
                            self.output.write_text(b"Bad DVI file: ");
                            self.output.write_text(b"only ");
                            self.output.write_int(self.n, 1);
                            self.output.write_text(b" bytes long");
                            self.output.write_char(b'!');
                            self.jump_out();
                        }
                        self.m = self.n - 4;
                        loop {
                            if self.m == 0 {
                                self.output.write_char(b' ');
                                self.output.write_text(b"Bad DVI file: ");
                                self.output.write_text(b"all 223s");
                                self.output.write_char(b'!');
                                self.jump_out();
                            }
                            self.move_to_byte(self.m);
                            self.k = self.get_byte();
                            self.m -= 1;
                            if self.k != 223 {
                                break;
                            }
                        };
                        if self.k != ID_BYTE {
                            self.output.write_char(b' ');
                            self.output.write_text(b"Bad DVI file: ");
                            self.output.write_text(b"ID byte is ");
                            self.output.write_int(self.k, 1);
                            self.output.write_char(b'!');
                            self.jump_out();
                        }
                        self.move_to_byte(self.m - 3);
                        self.q = self.signed_quad();
                        if self.q < 0 || self.q > self.m - 33 {
                            self.output.write_char(b' ');
                            self.output.write_text(b"Bad DVI file: ");
                            self.output.write_text(b"post pointer ");
                            self.output.write_int(self.q, 1);
                            self.output.write_text(b" at byte ");
                            self.output.write_int(self.m - 3, 1);
                            self.output.write_char(b'!');
                            self.jump_out();
                        }
                        self.move_to_byte(self.q);
                        self.k = self.get_byte();
                        if self.k != POST {
                            self.output.write_char(b' ');
                            self.output.write_text(b"Bad DVI file: ");
                            self.output.write_text(b"byte ");
                            self.output.write_int(self.q, 1);
                            self.output.write_text(b" is not post");
                            self.output.write_char(b'!');
                            self.jump_out();
                        }
                        self.post_loc = self.q;
                        self.first_backpointer = self.signed_quad();
                        self.in_postamble = true;
                        self.read_postamble();
                        self.in_postamble = false;
                        self.q = self.post_loc;
                        self.p = self.first_backpointer;
                        self.start_loc = -1;
                        if self.p < 0 {
                            self.in_postamble = true;
                        } else {
                            loop {
                                if self.p > self.q - 46 {
                                    self.output.write_char(b' ');
                                    self.output.write_text(b"Bad DVI file: ");
                                    self.output.write_text(b"page link ");
                                    self.output.write_int(self.p, 1);
                                    self.output.write_text(b" after byte ");
                                    self.output.write_int(self.q, 1);
                                    self.output.write_char(b'!');
                                    self.jump_out();
                                }
                                self.q = self.p;
                                self.move_to_byte(self.q);
                                self.k = self.get_byte();
                                if self.k == BOP {
                                    self.page_count += 1;
                                } else {
                                    self.output.write_char(b' ');
                                    self.output.write_text(b"Bad DVI file: ");
                                    self.output.write_text(b"byte ");
                                    self.output.write_int(self.q, 1);
                                    self.output.write_text(b" is not bop");
                                    self.output.write_char(b'!');
                                    self.jump_out();
                                };
                                for i2 in 0..=9 {
                                    self.k = i2;
                                    self.count[self.k as usize] = self.signed_quad();
                                }
                                self.p = self.signed_quad();
                                if self.start_match() {
                                    self.start_loc = self.q;
                                    self.old_backpointer = self.p;
                                }
                                if self.p < 0 {
                                    break;
                                }
                            };
                            if self.start_loc < 0 {
                                self.output.write_char(b' ');
                                self.output
                                    .write_text(b"starting page number could not be found!");
                                self.jump_out();
                            }
                            if self.old_backpointer < 0 {
                                self.start_loc = self.after_pre;
                            }
                            self.move_to_byte(self.start_loc);
                        };
                        if self.page_count != self.total_pages {
                            self.output.write_text(b"there are really ");
                            self.output.write_int(self.page_count, 1);
                            self.output.write_text(b" pages, not ");
                            self.output.write_int(self.total_pages, 1);
                            self.output.write_char(b'!');
                            self.output.write_ln();
                        }
                    }
                    self.skip_pages(false);
                    if !self.in_postamble {
                        'l30: while self.max_pages > 0 {
                            self.max_pages -= 1;
                            self.output.write_char(b' ');
                            self.output.write_ln();
                            self.output.write_int(self.cur_loc - 45, 1);
                            self.output.write_text(b": beginning of page ");
                            for i3 in 0..=self.start_vals {
                                self.k = i3;
                                self.output.write_int(self.count[self.k as usize], 1);
                                if self.k < self.start_vals {
                                    self.output.write_char(b'.');
                                } else {
                                    self.output.write_char(b' ');
                                    self.output.write_ln();
                                };
                            }
                            if !self.do_page() {
                                self.output.write_char(b' ');
                                self.output.write_text(b"Bad DVI file: ");
                                self.output.write_text(b"page ended unexpectedly");
                                self.output.write_char(b'!');
                                self.jump_out();
                            }
                            self.scan_bop();
                            if self.in_postamble {
                                break 'l30;
                            }
                        }
                    }
                    if self.out_mode < THE_WORKS {
                        if !self.in_postamble {
                            self.skip_pages(true);
                        }
                        if self.signed_quad() != self.old_backpointer {
                            self.output.write_text(b"backpointer in byte ");
                            self.output.write_int(self.cur_loc - 4, 1);
                            self.output.write_text(b" should be ");
                            self.output.write_int(self.old_backpointer, 1);
                            self.output.write_char(b'!');
                            self.output.write_ln();
                        }
                        self.read_postamble();
                    }
                    state = 1;
                }
                _ => {
                    break 'machine0;
                }
            };
        };
    }
}
