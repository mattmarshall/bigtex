//! Part 10: Skipping pages
//!
//! # §97
//!
//! Global variables called `old_backpointer` and `new_backpointer`
//! are used to check whether the back pointers are properly set up.
//! Another one tells whether we have already found the starting page.
use super::*;
impl Dvitype {
    /// The `scan_bop` procedure reads `DVI` commands following the preamble
    /// or following `eop`, until finding either `bop` or the postamble.
    ///
    /// §99
    pub fn scan_bop(&mut self) {
        let mut k: i32 = 0;
        loop {
            if self.dvi_file.eof() {
                self.output.write_char(b' ');
                self.output.write_text(b"Bad DVI file: ");
                self.output.write_text(b"the file ended prematurely");
                self.output.write_char(b'!');
                self.jump_out();
            }
            k = self.get_byte();
            if k >= FNT_DEF1 && k < 247 {
                let t0 = self.first_par(k);
                self.define_font(t0);
                k = NOP;
            }
            if k != NOP {
                break;
            }
        };
        if k == POST {
            self.in_postamble = true;
        } else {
            if k != BOP {
                self.output.write_char(b' ');
                self.output.write_text(b"Bad DVI file: ");
                self.output.write_text(b"byte ");
                self.output.write_int(self.cur_loc - 1, 1);
                self.output.write_text(b" is not bop");
                self.output.write_char(b'!');
                self.jump_out();
            }
            self.new_backpointer = self.cur_loc - 1;
            self.page_count += 1;
            for i1 in 0..=9 {
                k = i1;
                self.count[k as usize] = self.signed_quad();
            }
            if self.signed_quad() != self.old_backpointer {
                self.output.write_text(b"backpointer in byte ");
                self.output.write_int(self.cur_loc - 4, 1);
                self.output.write_text(b" should be ");
                self.output.write_int(self.old_backpointer, 1);
                self.output.write_char(b'!');
                self.output.write_ln();
            }
            self.old_backpointer = self.new_backpointer;
        };
    }
    /// A routine that’s much simpler than `do_page` is used to pass over
    /// pages that are not being translated. The `skip_pages` subroutine
    /// is assumed to begin just after the preamble has been read, or just
    /// after a `bop` has been processed. It continues until either finding a
    /// `bop` that matches the desired starting page specifications, or until
    /// running into the postamble.
    ///
    /// §95
    pub fn skip_pages(&mut self, mut bop_seen: bool) {
        let mut p: i32 = 0;
        let mut k: i32 = 0;
        let mut down_the_drain: i32 = 0;
        self.showing = false;
        loop {
            if !bop_seen {
                self.scan_bop();
                if self.in_postamble {
                    return;
                }
                if !self.started {
                    if self.start_match() {
                        self.started = true;
                        return;
                    }
                }
            }
            loop {
                if self.dvi_file.eof() {
                    self.output.write_char(b' ');
                    self.output.write_text(b"Bad DVI file: ");
                    self.output.write_text(b"the file ended prematurely");
                    self.output.write_char(b'!');
                    self.jump_out();
                }
                k = self.get_byte();
                p = self.first_par(k);
                match k {
                    SET_RULE | PUT_RULE => {
                        down_the_drain = self.signed_quad();
                    }
                    FNT_DEF1 | 244 | 245 | 246 => {
                        self.define_font(p);
                        self.output.write_char(b' ');
                        self.output.write_ln();
                    }
                    XXX1 | 240 | 241 | 242 => {
                        while p > 0 {
                            down_the_drain = self.get_byte();
                            p -= 1;
                        }
                    }
                    BOP
                    | PRE
                    | POST
                    | POST_POST
                    | 250
                    | 251
                    | 252
                    | 253
                    | 254
                    | 255 => {
                        self.output.write_char(b' ');
                        self.output.write_text(b"Bad DVI file: ");
                        self.output.write_text(b"illegal command at byte ");
                        self.output.write_int(self.cur_loc - 1, 1);
                        self.output.write_char(b'!');
                        self.jump_out();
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
