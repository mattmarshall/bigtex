//! The postamble, and the backpointers.
//!
//! Methods of [`Dvitype`]:
//!
//! - [`read_postamble`](crate::Dvitype::read_postamble): Now imagine that we are reading the `DVI` file and positioned just four bytes after the `post` command.
//!
//! # Using the backpointers
//!
//! Part 11 of the book, §100 to §102.
//!
//! ## §100
//!
//! The routines in this section of the program are brought into play only
//! if `random_reading` is `true` (and only if `out_mode=the_works`).
//! First comes a routine that illustrates how to find the postamble quickly.
//!
//! ## §101
//!
//! Note that the last steps of the above code save the locations of the
//! [`post`] byte and the final [`bop`].  We had better declare these global
//! variables, together with two more that we will need shortly.
//!
//! ## §102
//!
//! The next little routine shows how the backpointers can be followed
//! to move through a `DVI` file in reverse order. Ordinarily a `DVI`-reading
//! program would do this only if it wants to print the pages backwards or
//! if it wants to find a specified starting page that is not necessarily the
//! first page in the file; otherwise it would of course be simpler and faster
//! just to read the whole file from the beginning.
//!
//! # Reading the postamble
//!
//! Part 12 of the book, §103 to §106.
//!
//! ## §104
//!
//! No warning is given when [`max_h_so_far`] exceeds [`max_h`] by less than 100,
//! since 100 units is invisibly small; it’s approximately the wavelength of
//! visible light, in the case of TeX output. Rounding errors can be expected
//! to make `h` and `v` slightly more than [`max_h`] and [`max_v`], every once in
//! a while; hence small discrepancies are not cause for alarm.
//!
//! ## §105
//!
//! When we get to the present code, the [`post_post`] command has
//! just been read.
//!
//! [`bop`]: crate::dvi::BOP
//! [`max_h`]: field@crate::symbolic::Symbolic::max_h
//! [`max_h_so_far`]: field@crate::symbolic::Symbolic::max_h_so_far
//! [`max_v`]: field@crate::symbolic::Symbolic::max_v
//! [`post`]: crate::dvi::POST
//! [`post_post`]: crate::dvi::POST_POST

use crate::Dvitype;
use crate::config::{Exit, jump_out};
use crate::dvi::{FNT_DEF1, ID_BYTE, NOP, POST_POST};
use crate::options::THE_WORKS;

/// The postamble, and the backpointers.
pub struct Postamble {
    /// Byte location where the postamble begins.
    ///
    /// §101
    pub post_loc: i32,
    /// The pointer following [`post`].
    ///
    /// §101
    ///
    /// [`post`]: crate::dvi::POST
    pub first_backpointer: i32,
    /// Byte location of the first page to process.
    ///
    /// §101
    pub start_loc: i32,
    /// Byte location immediately following the preamble.
    ///
    /// §101
    pub after_pre: i32,
}

impl Default for Postamble {
    fn default() -> Self {
        Postamble {
            post_loc: 0,
            first_backpointer: 0,
            start_loc: 0,
            after_pre: 0,
        }
    }
}

/// # The postamble, and the backpointers
///
/// See [`dvi::postamble`](crate::dvi::postamble).
impl Dvitype {
    /// Now imagine that we are reading the `DVI` file and positioned just
    /// four bytes after the [`post`] command. That, in fact, is the situation,
    /// when the following part of `DVItype` is called upon to read, translate,
    /// and check the rest of the postamble.
    ///
    /// §103
    ///
    /// [`post`]: crate::dvi::POST
    pub fn read_postamble(&mut self) -> Result<(), Exit> {
        let mut k: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut m: i32 = 0;
        self.symbolic.showing = false;
        self.postamble.post_loc = self.files.cur_loc - 5;
        self.text.output.write_text(b"Postamble starts at byte ");
        self.text.output.write_int(self.postamble.post_loc, 1);
        self.text.output.write_char(b'.');
        self.text.output.write_ln();
        if self.files.signed_quad() != self.fonts.numerator {
            self.text.output.write_text(b"numerator doesn't match the preamble!");
            self.text.output.write_ln();
        }
        if self.files.signed_quad() != self.fonts.denominator {
            self.text.output.write_text(b"denominator doesn't match the preamble!");
            self.text.output.write_ln();
        }
        if self.files.signed_quad() != self.fonts.mag {
            if self.options.new_mag == 0 {
                self.text
                    .output
                    .write_text(b"magnification doesn't match the preamble!");
                self.text.output.write_ln();
            }
        }
        self.symbolic.max_v = self.files.signed_quad();
        self.symbolic.max_h = self.files.signed_quad();
        self.text.output.write_text(b"maxv=");
        self.text.output.write_int(self.symbolic.max_v, 1);
        self.text.output.write_text(b", maxh=");
        self.text.output.write_int(self.symbolic.max_h, 1);
        self.symbolic.max_s = self.files.get_two_bytes();
        self.symbolic.total_pages = self.files.get_two_bytes();
        self.text.output.write_text(b", maxstackdepth=");
        self.text.output.write_int(self.symbolic.max_s, 1);
        self.text.output.write_text(b", totalpages=");
        self.text.output.write_int(self.symbolic.total_pages, 1);
        self.text.output.write_ln();
        if self.options.out_mode < THE_WORKS {
            if self.symbolic.max_v + 99 < self.symbolic.max_v_so_far {
                self.text.output.write_text(b"warning: observed maxv was ");
                self.text.output.write_int(self.symbolic.max_v_so_far, 1);
                self.text.output.write_ln();
            }
            if self.symbolic.max_h + 99 < self.symbolic.max_h_so_far {
                self.text.output.write_text(b"warning: observed maxh was ");
                self.text.output.write_int(self.symbolic.max_h_so_far, 1);
                self.text.output.write_ln();
            }
            if self.symbolic.max_s < self.symbolic.max_s_so_far {
                self.text.output.write_text(b"warning: observed maxstackdepth was ");
                self.text.output.write_int(self.symbolic.max_s_so_far, 1);
                self.text.output.write_ln();
            }
            if self.symbolic.page_count != self.symbolic.total_pages {
                self.text.output.write_text(b"there are really ");
                self.text.output.write_int(self.symbolic.page_count, 1);
                self.text.output.write_text(b" pages, not ");
                self.text.output.write_int(self.symbolic.total_pages, 1);
                self.text.output.write_char(b'!');
                self.text.output.write_ln();
            }
        }
        loop {
            k = self.files.get_byte();
            if k >= FNT_DEF1 && k < 247 {
                p = self.symbolic.first_par(k, &mut self.files);
                self.define_font(p)?;
                self.text.output.write_char(b' ');
                self.text.output.write_ln();
                k = NOP;
            }
            if k != NOP {
                break;
            }
        };
        if k != POST_POST {
            self.text.output.write_text(b"byte ");
            self.text.output.write_int(self.files.cur_loc - 1, 1);
            self.text.output.write_text(b" is not postpost!");
            self.text.output.write_ln();
        }
        q = self.files.signed_quad();
        if q != self.postamble.post_loc {
            self.text.output.write_text(b"bad postamble pointer in byte ");
            self.text.output.write_int(self.files.cur_loc - 4, 1);
            self.text.output.write_char(b'!');
            self.text.output.write_ln();
        }
        m = self.files.get_byte();
        if m != ID_BYTE {
            self.text.output.write_text(b"identification in byte ");
            self.text.output.write_int(self.files.cur_loc - 1, 1);
            self.text.output.write_text(b" should be ");
            self.text.output.write_int(ID_BYTE, 1);
            self.text.output.write_char(b'!');
            self.text.output.write_ln();
        }
        k = self.files.cur_loc;
        m = 223;
        while m == 223 && !self.files.dvi_file.eof() {
            m = self.files.get_byte();
        }
        if !self.files.dvi_file.eof() {
            self.text.output.write_char(b' ');
            self.text.output.write_text(b"Bad DVI file: ");
            self.text.output.write_text(b"signature in byte ");
            self.text.output.write_int(self.files.cur_loc - 1, 1);
            self.text.output.write_text(b" should be 223");
            self.text.output.write_char(b'!');
            jump_out()?;
        } else if self.files.cur_loc < k + 4 {
            self.text.output.write_text(b"not enough signature bytes at end of file (");
            self.text.output.write_int(self.files.cur_loc - k, 1);
            self.text.output.write_char(b')');
            self.text.output.write_ln();
        }
        Ok(())
    }
}
