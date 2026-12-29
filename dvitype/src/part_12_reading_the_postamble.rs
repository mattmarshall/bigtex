//! Part 12: Reading the postamble
//!
//! # §104
//!
//! No warning is given when `max_h_so_far` exceeds `max_h` by less than 100,
//! since 100 units is invisibly small; it’s approximately the wavelength of
//! visible light, in the case of TeX output. Rounding errors can be expected
//! to make `h` and `v` slightly more than `max_h` and `max_v`, every once in
//! a while; hence small discrepancies are not cause for alarm.
//!
//! # §105
//!
//! When we get to the present code, the `post_post` command has
//! just been read.
use super::*;
impl Dvitype {
    /// Now imagine that we are reading the `DVI` file and positioned just
    /// four bytes after the `post` command. That, in fact, is the situation,
    /// when the following part of `DVItype` is called upon to read, translate,
    /// and check the rest of the postamble.
    ///
    /// §103
    pub fn read_postamble(&mut self) {
        let mut k: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut m: i32 = 0;
        self.showing = false;
        self.post_loc = self.cur_loc - 5;
        self.output.write_text(b"Postamble starts at byte ");
        self.output.write_int(self.post_loc, 1);
        self.output.write_char(b'.');
        self.output.write_ln();
        if self.signed_quad() != self.numerator {
            self.output.write_text(b"numerator doesn't match the preamble!");
            self.output.write_ln();
        }
        if self.signed_quad() != self.denominator {
            self.output.write_text(b"denominator doesn't match the preamble!");
            self.output.write_ln();
        }
        if self.signed_quad() != self.mag {
            if self.new_mag == 0 {
                self.output.write_text(b"magnification doesn't match the preamble!");
                self.output.write_ln();
            }
        }
        self.max_v = self.signed_quad();
        self.max_h = self.signed_quad();
        self.output.write_text(b"maxv=");
        self.output.write_int(self.max_v, 1);
        self.output.write_text(b", maxh=");
        self.output.write_int(self.max_h, 1);
        self.max_s = self.get_two_bytes();
        self.total_pages = self.get_two_bytes();
        self.output.write_text(b", maxstackdepth=");
        self.output.write_int(self.max_s, 1);
        self.output.write_text(b", totalpages=");
        self.output.write_int(self.total_pages, 1);
        self.output.write_ln();
        if self.out_mode < THE_WORKS {
            if self.max_v + 99 < self.max_v_so_far {
                self.output.write_text(b"warning: observed maxv was ");
                self.output.write_int(self.max_v_so_far, 1);
                self.output.write_ln();
            }
            if self.max_h + 99 < self.max_h_so_far {
                self.output.write_text(b"warning: observed maxh was ");
                self.output.write_int(self.max_h_so_far, 1);
                self.output.write_ln();
            }
            if self.max_s < self.max_s_so_far {
                self.output.write_text(b"warning: observed maxstackdepth was ");
                self.output.write_int(self.max_s_so_far, 1);
                self.output.write_ln();
            }
            if self.page_count != self.total_pages {
                self.output.write_text(b"there are really ");
                self.output.write_int(self.page_count, 1);
                self.output.write_text(b" pages, not ");
                self.output.write_int(self.total_pages, 1);
                self.output.write_char(b'!');
                self.output.write_ln();
            }
        }
        loop {
            k = self.get_byte();
            if k >= FNT_DEF1 && k < 247 {
                p = self.first_par(k);
                self.define_font(p);
                self.output.write_char(b' ');
                self.output.write_ln();
                k = NOP;
            }
            if k != NOP {
                break;
            }
        };
        if k != POST_POST {
            self.output.write_text(b"byte ");
            self.output.write_int(self.cur_loc - 1, 1);
            self.output.write_text(b" is not postpost!");
            self.output.write_ln();
        }
        q = self.signed_quad();
        if q != self.post_loc {
            self.output.write_text(b"bad postamble pointer in byte ");
            self.output.write_int(self.cur_loc - 4, 1);
            self.output.write_char(b'!');
            self.output.write_ln();
        }
        m = self.get_byte();
        if m != ID_BYTE {
            self.output.write_text(b"identification in byte ");
            self.output.write_int(self.cur_loc - 1, 1);
            self.output.write_text(b" should be ");
            self.output.write_int(ID_BYTE, 1);
            self.output.write_char(b'!');
            self.output.write_ln();
        }
        k = self.cur_loc;
        m = 223;
        while m == 223 && !self.dvi_file.eof() {
            m = self.get_byte();
        }
        if !self.dvi_file.eof() {
            self.output.write_char(b' ');
            self.output.write_text(b"Bad DVI file: ");
            self.output.write_text(b"signature in byte ");
            self.output.write_int(self.cur_loc - 1, 1);
            self.output.write_text(b" should be 223");
            self.output.write_char(b'!');
            self.jump_out();
        } else if self.cur_loc < k + 4 {
            self.output.write_text(b"not enough signature bytes at end of file (");
            self.output.write_int(self.cur_loc - k, 1);
            self.output.write_char(b')');
            self.output.write_ln();
        }
    }
}
