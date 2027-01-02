//! Skipping pages.
//!
//! Methods of [`Dvitype`]:
//!
//! - [`scan_bop`](crate::Dvitype::scan_bop): The `scan_bop` procedure reads `DVI` commands following the preamble or following `eop`, until finding either `bop` or the postamble.
//! - [`skip_pages`](crate::Dvitype::skip_pages): A routine that’s much simpler than `do_page` is used to pass over pages that are not being translated.
//!
//! # Skipping pages
//!
//! Part 10 of the book, §95 to §99.
//!
//! ## §97
//!
//! Global variables called [`old_backpointer`] and [`new_backpointer`]
//! are used to check whether the back pointers are properly set up.
//! Another one tells whether we have already found the starting page.
//!
//! [`new_backpointer`]: field@crate::dvi::pages::Pages::new_backpointer
//! [`old_backpointer`]: field@crate::dvi::pages::Pages::old_backpointer

use crate::Dvitype;
use crate::config::{Exit, jump_out};
use crate::dvi::{BOP, EOP, FNT_DEF1, NOP, POST, POST_POST, PRE, PUT_RULE, SET_RULE, XXX1};

/// Skipping pages.
pub struct Pages {
    /// The previous [`bop`] command location.
    ///
    /// §97
    ///
    /// [`bop`]: crate::dvi::BOP
    pub old_backpointer: i32,
    /// The current [`bop`] command location.
    ///
    /// §97
    ///
    /// [`bop`]: crate::dvi::BOP
    pub new_backpointer: i32,
    /// Has the starting page been found?
    ///
    /// §97
    pub started: bool,
}

impl Default for Pages {
    fn default() -> Self {
        Pages {
            old_backpointer: 0,
            new_backpointer: 0,
            started: false,
        }
    }
}

/// # Skipping pages
///
/// See [`dvi::pages`](crate::dvi::pages).
impl Dvitype {
    /// The `scan_bop` procedure reads `DVI` commands following the preamble
    /// or following [`eop`], until finding either [`bop`] or the postamble.
    ///
    /// §99
    ///
    /// [`bop`]: crate::dvi::BOP
    /// [`eop`]: crate::dvi::EOP
    pub fn scan_bop(&mut self) -> Result<(), Exit> {
        let mut k: i32 = 0;
        loop {
            if self.files.dvi_file.eof() {
                self.text.output.write_char(b' ');
                self.text.output.write_text(b"Bad DVI file: ");
                self.text.output.write_text(b"the file ended prematurely");
                self.text.output.write_char(b'!');
                jump_out()?;
            }
            k = self.files.get_byte();
            if k >= FNT_DEF1 && k < 247 {
                let t0 = self.symbolic.first_par(k, &mut self.files);
                self.define_font(t0)?;
                k = NOP;
            }
            if k != NOP {
                break;
            }
        };
        if k == POST {
            self.definitions.in_postamble = true;
        } else {
            if k != BOP {
                self.text.output.write_char(b' ');
                self.text.output.write_text(b"Bad DVI file: ");
                self.text.output.write_text(b"byte ");
                self.text.output.write_int(self.files.cur_loc - 1, 1);
                self.text.output.write_text(b" is not bop");
                self.text.output.write_char(b'!');
                jump_out()?;
            }
            self.pages.new_backpointer = self.files.cur_loc - 1;
            self.symbolic.page_count += 1;
            for i1 in 0..=9 {
                k = i1;
                self.options.count[k as usize] = self.files.signed_quad();
            }
            if self.files.signed_quad() != self.pages.old_backpointer {
                self.text.output.write_text(b"backpointer in byte ");
                self.text.output.write_int(self.files.cur_loc - 4, 1);
                self.text.output.write_text(b" should be ");
                self.text.output.write_int(self.pages.old_backpointer, 1);
                self.text.output.write_char(b'!');
                self.text.output.write_ln();
            }
            self.pages.old_backpointer = self.pages.new_backpointer;
        };
        Ok(())
    }

    /// A routine that’s much simpler than [`do_page`] is used to pass over
    /// pages that are not being translated. The `skip_pages` subroutine
    /// is assumed to begin just after the preamble has been read, or just
    /// after a [`bop`] has been processed. It continues until either finding a
    /// [`bop`] that matches the desired starting page specifications, or until
    /// running into the postamble.
    ///
    /// §95
    ///
    /// [`bop`]: crate::dvi::BOP
    /// [`do_page`]: crate::Dvitype::do_page
    pub fn skip_pages(&mut self, mut bop_seen: bool) -> Result<(), Exit> {
        let mut p: i32 = 0;
        let mut k: i32 = 0;
        let mut down_the_drain: i32 = 0;
        self.symbolic.showing = false;
        loop {
            if !bop_seen {
                self.scan_bop()?;
                if self.definitions.in_postamble {
                    return Ok(());
                }
                if !self.pages.started {
                    if self.options.start_match() {
                        self.pages.started = true;
                        return Ok(());
                    }
                }
            }
            loop {
                if self.files.dvi_file.eof() {
                    self.text.output.write_char(b' ');
                    self.text.output.write_text(b"Bad DVI file: ");
                    self.text.output.write_text(b"the file ended prematurely");
                    self.text.output.write_char(b'!');
                    jump_out()?;
                }
                k = self.files.get_byte();
                p = self.symbolic.first_par(k, &mut self.files);
                match k {
                    SET_RULE | PUT_RULE => {
                        down_the_drain = self.files.signed_quad();
                    }
                    FNT_DEF1 | 244 | 245 | 246 => {
                        self.define_font(p)?;
                        self.text.output.write_char(b' ');
                        self.text.output.write_ln();
                    }
                    XXX1 | 240 | 241 | 242 => {
                        while p > 0 {
                            down_the_drain = self.files.get_byte();
                            p -= 1;
                        }
                    }
                    BOP | PRE | POST | POST_POST | 250 | 251 | 252 | 253 | 254 | 255 => {
                        self.text.output.write_char(b' ');
                        self.text.output.write_text(b"Bad DVI file: ");
                        self.text.output.write_text(b"illegal command at byte ");
                        self.text.output.write_int(self.files.cur_loc - 1, 1);
                        self.text.output.write_char(b'!');
                        jump_out()?;
                    }
                    _ => {}
                };
                if k == EOP {
                    break;
                }
            };
            bop_seen = false;
        };
    }
}
