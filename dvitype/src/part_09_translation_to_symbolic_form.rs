//! Part 9: Translation to symbolic form
//!
//! # §71
//!
//! The main work of `DVItype` is accomplished by the `do_page` procedure,
//! which produces the output for an entire page, assuming that the `bop`
//! command for that page has already been processed. This procedure is
//! essentially an interpretive routine that reads and acts on the `DVI`
//! commands.
//!
//! # §72
//!
//! The definition of `DVI` files refers to six registers,
//! `(h,v,w,x,y,z)`, which hold integer values in `DVI` units.  In practice,
//! we also need registers `hh` and `vv`, the pixel analogs of `h` and `v`,
//! since it is not always true that `hh=pixel_round(h)` or
//! `vv=pixel_round(v)`.
//!
//! The stack of `(h,v,w,x,y,z)` values is represented by eight arrays
//! called `hstack`, …, `zstack`, `hhstack`, and `vvstack`.
//!
//! # §73
//!
//! Three characteristics of the pages (their `max_v`, `max_h`, and
//! `max_s`) are specified in the postamble, and a warning message
//! is printed if these limits are exceeded. Actually `max_v` is set to
//! the maximum height plus depth of a page, and `max_h` to the maximum width,
//! for purposes of page layout. Since characters can legally be set outside
//! of the page boundaries, it is not an error when `max_v` or `max_h` is
//! exceeded. But `max_s` should not be exceeded.
//!
//! The postamble also specifies the total number of pages; `DVItype`
//! checks to see if this total is accurate.
//!
//! # §77
//!
//! Strictly speaking, the `do_page` procedure is really a function with
//! side effects, not a ‘`procedure`’ ; it returns the value `false`
//! if `DVItype` should be aborted because of some unusual happening. The
//! subroutine is organized as a typical interpreter, with a multiway branch
//! on the command code followed by `goto` statements leading to routines that
//! finish up the activities common to different commands. We will use the
//! following labels:
//!
//! # §78
//!
//! Some Pascal compilers severely restrict the length of procedure bodies,
//! so we shall split `do_page` into two parts, one of which is
//! called `special_cases`. The different parts communicate with each other
//! via the global variables mentioned above, together with the following ones:
//!
//! # §80
//!
//! Commands are broken down into “major” and “minor” categories:
//! A major command is always shown in full, while a minor one is
//! put into the buffer in abbreviated form. Minor commands, which
//! account for the bulk of most `DVI` files, involve horizontal spacing
//! and the typesetting of characters in a line; these are shown in full
//! only if `out_mode>=verbose`.
//!
//! # §81
//!
//! The multiway switch in `first_par`, above, was organized by the length
//! of each command; the one in `do_page` is organized by the semantics.
//!
//! # §84
//!
//! Rounding to the nearest pixel is best done in the manner shown here, so as
//! to be inoffensive to the eye: When the horizontal motion is small, like a
//! kern, `hh` changes by rounding the kern; but when the motion is large, `hh`
//! changes by rounding the true position `h` so that accumulated rounding errors
//! disappear. We allow a larger space in the negative direction than in
//! the positive one, because TeX makes comparatively
//! large backspaces when it positions accents.
//!
//! # §85
//!
//! Vertical motion is done similarly, but with the threshold between
//! “small” and “large” increased by a factor of five. The idea is to make
//! fractions like “`1/2`” round consistently, but to absorb accumulated
//! rounding errors in the baseline-skip moves.
//!
//! # §91
//!
//! A sequence of consecutive rules, or consecutive characters in a fixed-width
//! font whose width is not an integer number of pixels, can cause `hh` to drift
//! far away from a correctly rounded value. `DVItype` ensures that the
//! amount of drift will never exceed `max_drift` pixels.
//!
//! Since `DVItype` is intended to diagnose strange errors, it checks
//! carefully to make sure that `h` and `v` do not get out of range.
//! Normal `DVI`-reading programs need not do this.
use super::*;
/// We insist that abs`(hh-pixel_round(h))<=max_drift`.
///
/// §91
pub const MAX_DRIFT: i32 = 2;
impl Dvitype {
    /// Before we get into the details of `do_page`, it is convenient to
    /// consider a simpler routine that computes the first parameter of each
    /// opcode.
    ///
    /// §75
    pub fn first_par(&mut self, mut o: i32) -> i32 {
        let mut ret: i32 = 0;
        match o {
            SET_CHAR_0
            | 1
            | 2
            | 3
            | 4
            | 5
            | 6
            | 7
            | 8
            | 9
            | 10
            | 11
            | 12
            | 13
            | 14
            | 15
            | 16
            | 17
            | 18
            | 19
            | 20
            | 21
            | 22
            | 23
            | 24
            | 25
            | 26
            | 27
            | 28
            | 29
            | 30
            | 31
            | 32
            | 33
            | 34
            | 35
            | 36
            | 37
            | 38
            | 39
            | 40
            | 41
            | 42
            | 43
            | 44
            | 45
            | 46
            | 47
            | 48
            | 49
            | 50
            | 51
            | 52
            | 53
            | 54
            | 55
            | 56
            | 57
            | 58
            | 59
            | 60
            | 61
            | 62
            | 63
            | 64
            | 65
            | 66
            | 67
            | 68
            | 69
            | 70
            | 71
            | 72
            | 73
            | 74
            | 75
            | 76
            | 77
            | 78
            | 79
            | 80
            | 81
            | 82
            | 83
            | 84
            | 85
            | 86
            | 87
            | 88
            | 89
            | 90
            | 91
            | 92
            | 93
            | 94
            | 95
            | 96
            | 97
            | 98
            | 99
            | 100
            | 101
            | 102
            | 103
            | 104
            | 105
            | 106
            | 107
            | 108
            | 109
            | 110
            | 111
            | 112
            | 113
            | 114
            | 115
            | 116
            | 117
            | 118
            | 119
            | 120
            | 121
            | 122
            | 123
            | 124
            | 125
            | 126
            | 127 => {
                ret = o;
            }
            SET1 | PUT1 | FNT1 | XXX1 | FNT_DEF1 => {
                ret = self.get_byte();
            }
            129 | 134 | 236 | 240 | 244 => {
                ret = self.get_two_bytes();
            }
            130 | 135 | 237 | 241 | 245 => {
                ret = self.get_three_bytes();
            }
            RIGHT1 | W1 | X1 | DOWN1 | Y1 | Z1 => {
                ret = self.signed_byte();
            }
            144 | 149 | 154 | 158 | 163 | 168 => {
                ret = self.signed_pair();
            }
            145 | 150 | 155 | 159 | 164 | 169 => {
                ret = self.signed_trio();
            }
            131
            | SET_RULE
            | 136
            | PUT_RULE
            | 146
            | 151
            | 156
            | 160
            | 165
            | 170
            | 238
            | 242
            | 246 => {
                ret = self.signed_quad();
            }
            NOP
            | BOP
            | EOP
            | PUSH
            | POP
            | PRE
            | POST
            | POST_POST
            | 250
            | 251
            | 252
            | 253
            | 254
            | 255 => {
                ret = 0;
            }
            W0 => {
                ret = self.w;
            }
            X0 => {
                ret = self.x;
            }
            Y0 => {
                ret = self.y;
            }
            Z0 => {
                ret = self.z;
            }
            FNT_NUM_0
            | 172
            | 173
            | 174
            | 175
            | 176
            | 177
            | 178
            | 179
            | 180
            | 181
            | 182
            | 183
            | 184
            | 185
            | 186
            | 187
            | 188
            | 189
            | 190
            | 191
            | 192
            | 193
            | 194
            | 195
            | 196
            | 197
            | 198
            | 199
            | 200
            | 201
            | 202
            | 203
            | 204
            | 205
            | 206
            | 207
            | 208
            | 209
            | 210
            | 211
            | 212
            | 213
            | 214
            | 215
            | 216
            | 217
            | 218
            | 219
            | 220
            | 221
            | 222
            | 223
            | 224
            | 225
            | 226
            | 227
            | 228
            | 229
            | 230
            | 231
            | 232
            | 233
            | 234 => {
                ret = o - FNT_NUM_0;
            }
            _ => {}
        };
        ret
    }
    /// Computes `⌈conv·x⌉`.
    ///
    /// Here is another subroutine that we need: It computes the number of
    /// pixels in the height or width of a rule. Characters and rules will line up
    /// properly if the sizes are computed precisely as specified here.  (Since
    /// `conv` is computed with some floating-point roundoff error, in a
    /// machine-dependent way, format designers who are tailoring something for a
    /// particular resolution should not plan their measurements to come out to an
    /// exact integer number of pixels; they should compute things so that the
    /// rule dimensions are a little less than an integer number of pixels, e.g.,
    /// 4.99 instead of 5.00.)
    ///
    /// §76
    pub fn rule_pixels(&mut self, mut x: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut n: i32 = 0;
        n = (self.conv * x as f64) as i32;
        if (n as f64) < self.conv * x as f64 {
            ret = n + 1;
        } else {
            ret = n;
        };
        ret
    }
    /// §82
    pub fn special_cases(&mut self, mut o: i32, mut p: i32, mut a: i32) -> bool {
        let mut ret: bool = false;
        let mut q: i32 = 0;
        let mut k: i32 = 0;
        let mut bad_char: bool = false;
        let mut pure: bool = false;
        let mut vvv: i32 = 0;
        'l30: {
            'l9998: {
                'l46: {
                    'l44: {
                        pure = true;
                        match o {
                            DOWN1 | 158 | 159 | 160 => {
                                if (p).abs() >= 5 * self.font_space[self.cur_font as usize]
                                {
                                    self.vv = round(self.conv * (self.v + p) as f64);
                                } else {
                                    self.vv += round(self.conv * p as f64);
                                };
                                if self.out_mode > ERRORS_ONLY {
                                    self.flush_text();
                                    self.showing = true;
                                    self.output.write_int(a, 1);
                                    self.output.write_text(b": ");
                                    self.output.write_text(b"down");
                                    self.output.write_int(o - 156, 1);
                                    self.output.write_char(b' ');
                                    self.output.write_int(p, 1);
                                }
                                break 'l44;
                            }
                            Y0 | Y1 | 163 | 164 | 165 => {
                                self.y = p;
                                if (p).abs() >= 5 * self.font_space[self.cur_font as usize]
                                {
                                    self.vv = round(self.conv * (self.v + p) as f64);
                                } else {
                                    self.vv += round(self.conv * p as f64);
                                };
                                if self.out_mode > ERRORS_ONLY {
                                    self.flush_text();
                                    self.showing = true;
                                    self.output.write_int(a, 1);
                                    self.output.write_text(b": ");
                                    self.output.write_char(b'y');
                                    self.output.write_int(o - Y0, 1);
                                    self.output.write_char(b' ');
                                    self.output.write_int(p, 1);
                                }
                                break 'l44;
                            }
                            Z0 | Z1 | 168 | 169 | 170 => {
                                self.z = p;
                                if (p).abs() >= 5 * self.font_space[self.cur_font as usize]
                                {
                                    self.vv = round(self.conv * (self.v + p) as f64);
                                } else {
                                    self.vv += round(self.conv * p as f64);
                                };
                                if self.out_mode > ERRORS_ONLY {
                                    self.flush_text();
                                    self.showing = true;
                                    self.output.write_int(a, 1);
                                    self.output.write_text(b": ");
                                    self.output.write_char(b'z');
                                    self.output.write_int(o - Z0, 1);
                                    self.output.write_char(b' ');
                                    self.output.write_int(p, 1);
                                }
                                break 'l44;
                            }
                            FNT_NUM_0
                            | 172
                            | 173
                            | 174
                            | 175
                            | 176
                            | 177
                            | 178
                            | 179
                            | 180
                            | 181
                            | 182
                            | 183
                            | 184
                            | 185
                            | 186
                            | 187
                            | 188
                            | 189
                            | 190
                            | 191
                            | 192
                            | 193
                            | 194
                            | 195
                            | 196
                            | 197
                            | 198
                            | 199
                            | 200
                            | 201
                            | 202
                            | 203
                            | 204
                            | 205
                            | 206
                            | 207
                            | 208
                            | 209
                            | 210
                            | 211
                            | 212
                            | 213
                            | 214
                            | 215
                            | 216
                            | 217
                            | 218
                            | 219
                            | 220
                            | 221
                            | 222
                            | 223
                            | 224
                            | 225
                            | 226
                            | 227
                            | 228
                            | 229
                            | 230
                            | 231
                            | 232
                            | 233
                            | 234 => {
                                if self.out_mode > ERRORS_ONLY {
                                    self.flush_text();
                                    self.showing = true;
                                    self.output.write_int(a, 1);
                                    self.output.write_text(b": ");
                                    self.output.write_text(b"fntnum");
                                    self.output.write_int(p, 1);
                                }
                                break 'l46;
                            }
                            FNT1 | 236 | 237 | 238 => {
                                if self.out_mode > ERRORS_ONLY {
                                    self.flush_text();
                                    self.showing = true;
                                    self.output.write_int(a, 1);
                                    self.output.write_text(b": ");
                                    self.output.write_text(b"fnt");
                                    self.output.write_int(o - 234, 1);
                                    self.output.write_char(b' ');
                                    self.output.write_int(p, 1);
                                }
                                break 'l46;
                            }
                            FNT_DEF1 | 244 | 245 | 246 => {
                                if self.out_mode > ERRORS_ONLY {
                                    self.flush_text();
                                    self.showing = true;
                                    self.output.write_int(a, 1);
                                    self.output.write_text(b": ");
                                    self.output.write_text(b"fntdef");
                                    self.output.write_int(o - 242, 1);
                                    self.output.write_char(b' ');
                                    self.output.write_int(p, 1);
                                }
                                self.define_font(p);
                                break 'l30;
                            }
                            XXX1 | 240 | 241 | 242 => {
                                if self.out_mode > ERRORS_ONLY {
                                    self.flush_text();
                                    self.showing = true;
                                    self.output.write_int(a, 1);
                                    self.output.write_text(b": ");
                                    self.output.write_text(b"xxx '");
                                }
                                bad_char = false;
                                if p < 0 {
                                    if !self.showing {
                                        self.flush_text();
                                        self.showing = true;
                                        self.output.write_int(a, 1);
                                        self.output.write_text(b": ");
                                        self.output.write_text(b"string of negative length!");
                                    } else {
                                        self.output.write_char(b' ');
                                        self.output.write_text(b"string of negative length!");
                                    };
                                }
                                for i0 in 1..=p {
                                    k = i0;
                                    q = self.get_byte();
                                    if q < 32 || q > 126 {
                                        bad_char = true;
                                    }
                                    if self.showing {
                                        self.output.write_char(self.xchr[q as usize]);
                                    }
                                }
                                if self.showing {
                                    self.output.write_char(b'\'');
                                }
                                if bad_char {
                                    if !self.showing {
                                        self.flush_text();
                                        self.showing = true;
                                        self.output.write_int(a, 1);
                                        self.output.write_text(b": ");
                                        self.output
                                            .write_text(b"non-ASCII character in xxx command!");
                                    } else {
                                        self.output.write_char(b' ');
                                        self.output
                                            .write_text(b"non-ASCII character in xxx command!");
                                    };
                                }
                                break 'l30;
                            }
                            PRE => {
                                if !self.showing {
                                    self.flush_text();
                                    self.showing = true;
                                    self.output.write_int(a, 1);
                                    self.output.write_text(b": ");
                                    self.output.write_text(b"preamble command within a page!");
                                } else {
                                    self.output.write_char(b' ');
                                    self.output.write_text(b"preamble command within a page!");
                                };
                                break 'l9998;
                            }
                            POST | POST_POST => {
                                if !self.showing {
                                    self.flush_text();
                                    self.showing = true;
                                    self.output.write_int(a, 1);
                                    self.output.write_text(b": ");
                                    self.output.write_text(b"postamble command within a page!");
                                } else {
                                    self.output.write_char(b' ');
                                    self.output.write_text(b"postamble command within a page!");
                                };
                                break 'l9998;
                            }
                            _ => {
                                if !self.showing {
                                    self.flush_text();
                                    self.showing = true;
                                    self.output.write_int(a, 1);
                                    self.output.write_text(b": ");
                                    self.output.write_text(b"undefined command ");
                                    self.output.write_int(o, 1);
                                    self.output.write_char(b'!');
                                } else {
                                    self.output.write_char(b' ');
                                    self.output.write_text(b"undefined command ");
                                    self.output.write_int(o, 1);
                                    self.output.write_char(b'!');
                                };
                                break 'l30;
                            }
                        };
                    };
                    if self.v > 0 && p > 0 {
                        if self.v > 2147483647 - p {
                            if !self.showing {
                                self.flush_text();
                                self.showing = true;
                                self.output.write_int(a, 1);
                                self.output.write_text(b": ");
                                self.output
                                    .write_text(
                                        b"arithmetic overflow! parameter changed from ",
                                    );
                                self.output.write_int(p, 1);
                                self.output.write_text(b" to ");
                                self.output.write_int(2147483647 - self.v, 1);
                            } else {
                                self.output.write_char(b' ');
                                self.output
                                    .write_text(
                                        b"arithmetic overflow! parameter changed from ",
                                    );
                                self.output.write_int(p, 1);
                                self.output.write_text(b" to ");
                                self.output.write_int(2147483647 - self.v, 1);
                            };
                            p = 2147483647 - self.v;
                        }
                    }
                    if self.v < 0 && p < 0 {
                        if -self.v > p + 2147483647 {
                            if !self.showing {
                                self.flush_text();
                                self.showing = true;
                                self.output.write_int(a, 1);
                                self.output.write_text(b": ");
                                self.output
                                    .write_text(
                                        b"arithmetic overflow! parameter changed from ",
                                    );
                                self.output.write_int(p, 1);
                                self.output.write_text(b" to ");
                                self.output.write_int(-self.v - 2147483647, 1);
                            } else {
                                self.output.write_char(b' ');
                                self.output
                                    .write_text(
                                        b"arithmetic overflow! parameter changed from ",
                                    );
                                self.output.write_int(p, 1);
                                self.output.write_text(b" to ");
                                self.output.write_int(-self.v - 2147483647, 1);
                            };
                            p = -self.v - 2147483647;
                        }
                    }
                    vvv = round(self.conv * (self.v + p) as f64);
                    if (vvv - self.vv).abs() > MAX_DRIFT {
                        if vvv > self.vv {
                            self.vv = vvv - MAX_DRIFT;
                        } else {
                            self.vv = vvv + MAX_DRIFT;
                        };
                    }
                    if self.showing {
                        if self.out_mode > MNEMONICS_ONLY {
                            self.output.write_text(b" v:=");
                            self.output.write_int(self.v, 1);
                            if p >= 0 {
                                self.output.write_char(b'+');
                            }
                            self.output.write_int(p, 1);
                            self.output.write_char(b'=');
                            self.output.write_int(self.v + p, 1);
                            self.output.write_text(b", vv:=");
                            self.output.write_int(self.vv, 1);
                        }
                    }
                    self.v += p;
                    if (self.v).abs() > self.max_v_so_far {
                        if (self.v).abs() > self.max_v + 99 {
                            if !self.showing {
                                self.flush_text();
                                self.showing = true;
                                self.output.write_int(a, 1);
                                self.output.write_text(b": ");
                                self.output.write_text(b"warning: |v|>");
                                self.output.write_int(self.max_v, 1);
                                self.output.write_char(b'!');
                            } else {
                                self.output.write_char(b' ');
                                self.output.write_text(b"warning: |v|>");
                                self.output.write_int(self.max_v, 1);
                                self.output.write_char(b'!');
                            };
                            self.max_v = (self.v).abs();
                        }
                        self.max_v_so_far = (self.v).abs();
                    }
                    break 'l30;
                };
                self.font_num[self.nf as usize] = p;
                self.cur_font = 0;
                while self.font_num[self.cur_font as usize] != p {
                    self.cur_font += 1;
                }
                if self.cur_font == self.nf {
                    self.cur_font = MAX_FONTS;
                    if !self.showing {
                        self.flush_text();
                        self.showing = true;
                        self.output.write_int(a, 1);
                        self.output.write_text(b": ");
                        self.output.write_text(b"invalid font selection: font ");
                        self.output.write_int(p, 1);
                        self.output.write_text(b" was never defined!");
                    } else {
                        self.output.write_char(b' ');
                        self.output.write_text(b"invalid font selection: font ");
                        self.output.write_int(p, 1);
                        self.output.write_text(b" was never defined!");
                    };
                }
                if self.showing {
                    if self.out_mode > MNEMONICS_ONLY {
                        self.output.write_text(b" current font is ");
                        self.print_font(self.cur_font);
                    }
                }
                break 'l30;
            };
            pure = false;
        };
        ret = pure;
        ret
    }
    /// Here is the overall setup.
    ///
    /// §79
    pub fn do_page(&mut self) -> bool {
        let mut ret: bool = false;
        let mut o: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut a: i32 = 0;
        let mut hhh: i32 = 0;
        self.cur_font = MAX_FONTS;
        self.s = 0;
        self.h = 0;
        self.v = 0;
        self.w = 0;
        self.x = 0;
        self.y = 0;
        self.z = 0;
        self.hh = 0;
        self.vv = 0;
        'l9998: loop {
            'l30: {
                'l45: {
                    'l43: {
                        'l42: {
                            'l41: {
                                a = self.cur_loc;
                                self.showing = false;
                                o = self.get_byte();
                                p = self.first_par(o);
                                if self.dvi_file.eof() {
                                    self.output.write_char(b' ');
                                    self.output.write_text(b"Bad DVI file: ");
                                    self.output.write_text(b"the file ended prematurely");
                                    self.output.write_char(b'!');
                                    self.jump_out();
                                }
                                if o < 128 {
                                    if o > 32 && o <= 126 {
                                        self.out_text(p);
                                        if self.out_mode > TERSE {
                                            self.showing = true;
                                            self.output.write_int(a, 1);
                                            self.output.write_text(b": ");
                                            self.output.write_text(b"setchar");
                                            self.output.write_int(p, 1);
                                        }
                                    } else if self.out_mode > ERRORS_ONLY {
                                        self.flush_text();
                                        self.showing = true;
                                        self.output.write_int(a, 1);
                                        self.output.write_text(b": ");
                                        self.output.write_text(b"setchar");
                                        self.output.write_int(p, 1);
                                    }
                                    break 'l41;
                                } else {
                                    match o {
                                        SET1 | 129 | 130 | 131 => {
                                            if self.out_mode > ERRORS_ONLY {
                                                self.flush_text();
                                                self.showing = true;
                                                self.output.write_int(a, 1);
                                                self.output.write_text(b": ");
                                                self.output.write_text(b"set");
                                                self.output.write_int(o - 127, 1);
                                                self.output.write_char(b' ');
                                                self.output.write_int(p, 1);
                                            }
                                            break 'l41;
                                        }
                                        PUT1 | 134 | 135 | 136 => {
                                            if self.out_mode > ERRORS_ONLY {
                                                self.flush_text();
                                                self.showing = true;
                                                self.output.write_int(a, 1);
                                                self.output.write_text(b": ");
                                                self.output.write_text(b"put");
                                                self.output.write_int(o - 132, 1);
                                                self.output.write_char(b' ');
                                                self.output.write_int(p, 1);
                                            }
                                            break 'l41;
                                        }
                                        SET_RULE => {
                                            if self.out_mode > ERRORS_ONLY {
                                                self.flush_text();
                                                self.showing = true;
                                                self.output.write_int(a, 1);
                                                self.output.write_text(b": ");
                                                self.output.write_text(b"setrule");
                                            }
                                            break 'l42;
                                        }
                                        PUT_RULE => {
                                            if self.out_mode > ERRORS_ONLY {
                                                self.flush_text();
                                                self.showing = true;
                                                self.output.write_int(a, 1);
                                                self.output.write_text(b": ");
                                                self.output.write_text(b"putrule");
                                            }
                                            break 'l42;
                                        }
                                        NOP => {
                                            if self.out_mode > TERSE {
                                                self.showing = true;
                                                self.output.write_int(a, 1);
                                                self.output.write_text(b": ");
                                                self.output.write_text(b"nop");
                                            }
                                            break 'l30;
                                        }
                                        BOP => {
                                            if !self.showing {
                                                self.flush_text();
                                                self.showing = true;
                                                self.output.write_int(a, 1);
                                                self.output.write_text(b": ");
                                                self.output.write_text(b"bop occurred before eop!");
                                            } else {
                                                self.output.write_char(b' ');
                                                self.output.write_text(b"bop occurred before eop!");
                                            };
                                            break 'l9998;
                                        }
                                        EOP => {
                                            if self.out_mode > ERRORS_ONLY {
                                                self.flush_text();
                                                self.showing = true;
                                                self.output.write_int(a, 1);
                                                self.output.write_text(b": ");
                                                self.output.write_text(b"eop");
                                            }
                                            if self.s != 0 {
                                                if !self.showing {
                                                    self.flush_text();
                                                    self.showing = true;
                                                    self.output.write_int(a, 1);
                                                    self.output.write_text(b": ");
                                                    self.output
                                                        .write_text(b"stack not empty at end of page (level ");
                                                    self.output.write_int(self.s, 1);
                                                    self.output.write_text(b")!");
                                                } else {
                                                    self.output.write_char(b' ');
                                                    self.output
                                                        .write_text(b"stack not empty at end of page (level ");
                                                    self.output.write_int(self.s, 1);
                                                    self.output.write_text(b")!");
                                                };
                                            }
                                            ret = true;
                                            self.output.write_char(b' ');
                                            self.output.write_ln();
                                            return ret;
                                        }
                                        PUSH => {
                                            if self.out_mode > ERRORS_ONLY {
                                                self.flush_text();
                                                self.showing = true;
                                                self.output.write_int(a, 1);
                                                self.output.write_text(b": ");
                                                self.output.write_text(b"push");
                                            }
                                            if self.s == self.max_s_so_far {
                                                self.max_s_so_far = self.s + 1;
                                                if self.s == self.max_s {
                                                    if !self.showing {
                                                        self.flush_text();
                                                        self.showing = true;
                                                        self.output.write_int(a, 1);
                                                        self.output.write_text(b": ");
                                                        self.output
                                                            .write_text(b"deeper than claimed in postamble!");
                                                    } else {
                                                        self.output.write_char(b' ');
                                                        self.output
                                                            .write_text(b"deeper than claimed in postamble!");
                                                    };
                                                }
                                                if self.s == STACK_SIZE {
                                                    if !self.showing {
                                                        self.flush_text();
                                                        self.showing = true;
                                                        self.output.write_int(a, 1);
                                                        self.output.write_text(b": ");
                                                        self.output
                                                            .write_text(b"DVItype capacity exceeded (stack size=");
                                                        self.output.write_int(STACK_SIZE, 1);
                                                        self.output.write_char(b')');
                                                    } else {
                                                        self.output.write_char(b' ');
                                                        self.output
                                                            .write_text(b"DVItype capacity exceeded (stack size=");
                                                        self.output.write_int(STACK_SIZE, 1);
                                                        self.output.write_char(b')');
                                                    };
                                                    break 'l9998;
                                                }
                                            }
                                            self.hstack[self.s as usize] = self.h;
                                            self.vstack[self.s as usize] = self.v;
                                            self.wstack[self.s as usize] = self.w;
                                            self.xstack[self.s as usize] = self.x;
                                            self.ystack[self.s as usize] = self.y;
                                            self.zstack[self.s as usize] = self.z;
                                            self.hhstack[self.s as usize] = self.hh;
                                            self.vvstack[self.s as usize] = self.vv;
                                            self.s += 1;
                                            self.ss = self.s - 1;
                                            break 'l45;
                                        }
                                        POP => {
                                            if self.out_mode > ERRORS_ONLY {
                                                self.flush_text();
                                                self.showing = true;
                                                self.output.write_int(a, 1);
                                                self.output.write_text(b": ");
                                                self.output.write_text(b"pop");
                                            }
                                            if self.s == 0 {
                                                if !self.showing {
                                                    self.flush_text();
                                                    self.showing = true;
                                                    self.output.write_int(a, 1);
                                                    self.output.write_text(b": ");
                                                    self.output.write_text(b"(illegal at level zero)!");
                                                } else {
                                                    self.output.write_char(b' ');
                                                    self.output.write_text(b"(illegal at level zero)!");
                                                };
                                            } else {
                                                self.s -= 1;
                                                self.hh = self.hhstack[self.s as usize];
                                                self.vv = self.vvstack[self.s as usize];
                                                self.h = self.hstack[self.s as usize];
                                                self.v = self.vstack[self.s as usize];
                                                self.w = self.wstack[self.s as usize];
                                                self.x = self.xstack[self.s as usize];
                                                self.y = self.ystack[self.s as usize];
                                                self.z = self.zstack[self.s as usize];
                                            };
                                            self.ss = self.s;
                                            break 'l45;
                                        }
                                        RIGHT1 | 144 | 145 | 146 => {
                                            if p >= self.font_space[self.cur_font as usize]
                                                || p <= -(4 * self.font_space[self.cur_font as usize])
                                            {
                                                self.out_text(32);
                                                self.hh = round(self.conv * (self.h + p) as f64);
                                            } else {
                                                self.hh += round(self.conv * p as f64);
                                            };
                                            if self.out_mode > TERSE {
                                                self.showing = true;
                                                self.output.write_int(a, 1);
                                                self.output.write_text(b": ");
                                                self.output.write_text(b"right");
                                                self.output.write_int(o - 142, 1);
                                                self.output.write_char(b' ');
                                                self.output.write_int(p, 1);
                                            }
                                            q = p;
                                            break 'l43;
                                        }
                                        W0 | W1 | 149 | 150 | 151 => {
                                            self.w = p;
                                            if p >= self.font_space[self.cur_font as usize]
                                                || p <= -(4 * self.font_space[self.cur_font as usize])
                                            {
                                                self.out_text(32);
                                                self.hh = round(self.conv * (self.h + p) as f64);
                                            } else {
                                                self.hh += round(self.conv * p as f64);
                                            };
                                            if self.out_mode > TERSE {
                                                self.showing = true;
                                                self.output.write_int(a, 1);
                                                self.output.write_text(b": ");
                                                self.output.write_char(b'w');
                                                self.output.write_int(o - W0, 1);
                                                self.output.write_char(b' ');
                                                self.output.write_int(p, 1);
                                            }
                                            q = p;
                                            break 'l43;
                                        }
                                        X0 | X1 | 154 | 155 | 156 => {
                                            self.x = p;
                                            if p >= self.font_space[self.cur_font as usize]
                                                || p <= -(4 * self.font_space[self.cur_font as usize])
                                            {
                                                self.out_text(32);
                                                self.hh = round(self.conv * (self.h + p) as f64);
                                            } else {
                                                self.hh += round(self.conv * p as f64);
                                            };
                                            if self.out_mode > TERSE {
                                                self.showing = true;
                                                self.output.write_int(a, 1);
                                                self.output.write_text(b": ");
                                                self.output.write_char(b'x');
                                                self.output.write_int(o - X0, 1);
                                                self.output.write_char(b' ');
                                                self.output.write_int(p, 1);
                                            }
                                            q = p;
                                            break 'l43;
                                        }
                                        _ => {
                                            if self.special_cases(o, p, a) {
                                                break 'l30;
                                            } else {
                                                break 'l9998;
                                            };
                                        }
                                    };
                                };
                            };
                            if p < 0 {
                                p = 255 - (-1 - p) % 256;
                            } else if p >= 256 {
                                p = p % 256;
                            }
                            if p < self.font_bc[self.cur_font as usize]
                                || p > self.font_ec[self.cur_font as usize]
                            {
                                q = 2147483647;
                            } else {
                                q = self
                                    .width[(self.width_base[self.cur_font as usize] + p)
                                    as usize];
                            };
                            if q == 2147483647 {
                                if !self.showing {
                                    self.flush_text();
                                    self.showing = true;
                                    self.output.write_int(a, 1);
                                    self.output.write_text(b": ");
                                    self.output.write_text(b"character ");
                                    self.output.write_int(p, 1);
                                    self.output.write_text(b" invalid in font ");
                                } else {
                                    self.output.write_char(b' ');
                                    self.output.write_text(b"character ");
                                    self.output.write_int(p, 1);
                                    self.output.write_text(b" invalid in font ");
                                };
                                self.print_font(self.cur_font);
                                if self.cur_font != MAX_FONTS {
                                    self.output.write_char(b'!');
                                }
                            }
                            if o >= PUT1 {
                                break 'l30;
                            }
                            if q == 2147483647 {
                                q = 0;
                            } else {
                                self.hh
                                    += self
                                        .pixel_width[(self.width_base[self.cur_font as usize] + p)
                                        as usize];
                            };
                            break 'l43;
                        };
                        q = self.signed_quad();
                        if self.showing {
                            self.output.write_text(b" height ");
                            self.output.write_int(p, 1);
                            self.output.write_text(b", width ");
                            self.output.write_int(q, 1);
                            if self.out_mode > MNEMONICS_ONLY {
                                if p <= 0 || q <= 0 {
                                    self.output.write_text(b" (invisible)");
                                } else {
                                    self.output.write_text(b" (");
                                    let t0 = self.rule_pixels(p);
                                    self.output.write_int(t0, 1);
                                    self.output.write_char(b'x');
                                    let t1 = self.rule_pixels(q);
                                    self.output.write_int(t1, 1);
                                    self.output.write_text(b" pixels)");
                                };
                            }
                        }
                        if o == PUT_RULE {
                            break 'l30;
                        }
                        if self.showing {
                            if self.out_mode > MNEMONICS_ONLY {
                                self.output.write_char(b' ');
                                self.output.write_ln();
                            }
                        }
                        self.hh = self.hh + self.rule_pixels(q);
                        break 'l43;
                    };
                    if self.h > 0 && q > 0 {
                        if self.h > 2147483647 - q {
                            if !self.showing {
                                self.flush_text();
                                self.showing = true;
                                self.output.write_int(a, 1);
                                self.output.write_text(b": ");
                                self.output
                                    .write_text(
                                        b"arithmetic overflow! parameter changed from ",
                                    );
                                self.output.write_int(q, 1);
                                self.output.write_text(b" to ");
                                self.output.write_int(2147483647 - self.h, 1);
                            } else {
                                self.output.write_char(b' ');
                                self.output
                                    .write_text(
                                        b"arithmetic overflow! parameter changed from ",
                                    );
                                self.output.write_int(q, 1);
                                self.output.write_text(b" to ");
                                self.output.write_int(2147483647 - self.h, 1);
                            };
                            q = 2147483647 - self.h;
                        }
                    }
                    if self.h < 0 && q < 0 {
                        if -self.h > q + 2147483647 {
                            if !self.showing {
                                self.flush_text();
                                self.showing = true;
                                self.output.write_int(a, 1);
                                self.output.write_text(b": ");
                                self.output
                                    .write_text(
                                        b"arithmetic overflow! parameter changed from ",
                                    );
                                self.output.write_int(q, 1);
                                self.output.write_text(b" to ");
                                self.output.write_int(-self.h - 2147483647, 1);
                            } else {
                                self.output.write_char(b' ');
                                self.output
                                    .write_text(
                                        b"arithmetic overflow! parameter changed from ",
                                    );
                                self.output.write_int(q, 1);
                                self.output.write_text(b" to ");
                                self.output.write_int(-self.h - 2147483647, 1);
                            };
                            q = -self.h - 2147483647;
                        }
                    }
                    hhh = round(self.conv * (self.h + q) as f64);
                    if (hhh - self.hh).abs() > MAX_DRIFT {
                        if hhh > self.hh {
                            self.hh = hhh - MAX_DRIFT;
                        } else {
                            self.hh = hhh + MAX_DRIFT;
                        };
                    }
                    if self.showing {
                        if self.out_mode > MNEMONICS_ONLY {
                            self.output.write_text(b" h:=");
                            self.output.write_int(self.h, 1);
                            if q >= 0 {
                                self.output.write_char(b'+');
                            }
                            self.output.write_int(q, 1);
                            self.output.write_char(b'=');
                            self.output.write_int(self.h + q, 1);
                            self.output.write_text(b", hh:=");
                            self.output.write_int(self.hh, 1);
                        }
                    }
                    self.h += q;
                    if (self.h).abs() > self.max_h_so_far {
                        if (self.h).abs() > self.max_h + 99 {
                            if !self.showing {
                                self.flush_text();
                                self.showing = true;
                                self.output.write_int(a, 1);
                                self.output.write_text(b": ");
                                self.output.write_text(b"warning: |h|>");
                                self.output.write_int(self.max_h, 1);
                                self.output.write_char(b'!');
                            } else {
                                self.output.write_char(b' ');
                                self.output.write_text(b"warning: |h|>");
                                self.output.write_int(self.max_h, 1);
                                self.output.write_char(b'!');
                            };
                            self.max_h = (self.h).abs();
                        }
                        self.max_h_so_far = (self.h).abs();
                    }
                    break 'l30;
                };
                if self.showing {
                    if self.out_mode > MNEMONICS_ONLY {
                        self.output.write_char(b' ');
                        self.output.write_ln();
                        self.output.write_text(b"level ");
                        self.output.write_int(self.ss, 1);
                        self.output.write_text(b":(h=");
                        self.output.write_int(self.h, 1);
                        self.output.write_text(b",v=");
                        self.output.write_int(self.v, 1);
                        self.output.write_text(b",w=");
                        self.output.write_int(self.w, 1);
                        self.output.write_text(b",x=");
                        self.output.write_int(self.x, 1);
                        self.output.write_text(b",y=");
                        self.output.write_int(self.y, 1);
                        self.output.write_text(b",z=");
                        self.output.write_int(self.z, 1);
                        self.output.write_text(b",hh=");
                        self.output.write_int(self.hh, 1);
                        self.output.write_text(b",vv=");
                        self.output.write_int(self.vv, 1);
                        self.output.write_char(b')');
                    }
                }
                break 'l30;
            };
            if self.showing {
                self.output.write_char(b' ');
                self.output.write_ln();
            }
        };
        self.output.write_char(b'!');
        self.output.write_ln();
        ret = false;
        ret
    }
}
