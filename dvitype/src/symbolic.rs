//! The translation of a DVI file to symbolic form.
//!
//! Methods of [`Dvitype`]:
//!
//! - [`special_cases`](crate::Dvitype::special_cases)
//! - [`do_page`](crate::Dvitype::do_page): Here is the overall setup.
//!
//! # Translation to symbolic form
//!
//! Part 9 of the book, §71 to §94.
//!
//! ## §71
//!
//! The main work of `DVItype` is accomplished by the [`do_page`] procedure,
//! which produces the output for an entire page, assuming that the [`bop`]
//! command for that page has already been processed. This procedure is
//! essentially an interpretive routine that reads and acts on the `DVI`
//! commands.
//!
//! ## §72
//!
//! The definition of `DVI` files refers to six registers,
//! `(h,v,w,x,y,z)`, which hold integer values in `DVI` units.  In practice,
//! we also need registers `hh` and `vv`, the pixel analogs of `h` and `v`,
//! since it is not always true that `hh=pixel_round(h)` or
//! `vv=pixel_round(v)`.
//!
//! The stack of `(h,v,w,x,y,z)` values is represented by eight arrays
//! called [`hstack`], …, [`zstack`], [`hhstack`], and [`vvstack`].
//!
//! ## §73
//!
//! Three characteristics of the pages (their [`max_v`], [`max_h`], and
//! [`max_s`]) are specified in the postamble, and a warning message
//! is printed if these limits are exceeded. Actually [`max_v`] is set to
//! the maximum height plus depth of a page, and [`max_h`] to the maximum width,
//! for purposes of page layout. Since characters can legally be set outside
//! of the page boundaries, it is not an error when [`max_v`] or [`max_h`] is
//! exceeded. But [`max_s`] should not be exceeded.
//!
//! The postamble also specifies the total number of pages; `DVItype`
//! checks to see if this total is accurate.
//!
//! ## §77
//!
//! Strictly speaking, the [`do_page`] procedure is really a function with
//! side effects, not a ‘`procedure`’ ; it returns the value `false`
//! if `DVItype` should be aborted because of some unusual happening. The
//! subroutine is organized as a typical interpreter, with a multiway branch
//! on the command code followed by `goto` statements leading to routines that
//! finish up the activities common to different commands. We will use the
//! following labels:
//!
//! ## §78
//!
//! Some Pascal compilers severely restrict the length of procedure bodies,
//! so we shall split [`do_page`] into two parts, one of which is
//! called [`special_cases`]. The different parts communicate with each other
//! via the global variables mentioned above, together with the following ones:
//!
//! ## §80
//!
//! Commands are broken down into “major” and “minor” categories:
//! A major command is always shown in full, while a minor one is
//! put into the buffer in abbreviated form. Minor commands, which
//! account for the bulk of most `DVI` files, involve horizontal spacing
//! and the typesetting of characters in a line; these are shown in full
//! only if `out_mode>=verbose`.
//!
//! ## §81
//!
//! The multiway switch in [`first_par`], above, was organized by the length
//! of each command; the one in [`do_page`] is organized by the semantics.
//!
//! ## §84
//!
//! Rounding to the nearest pixel is best done in the manner shown here, so as
//! to be inoffensive to the eye: When the horizontal motion is small, like a
//! kern, `hh` changes by rounding the kern; but when the motion is large, `hh`
//! changes by rounding the true position `h` so that accumulated rounding errors
//! disappear. We allow a larger space in the negative direction than in
//! the positive one, because TeX makes comparatively
//! large backspaces when it positions accents.
//!
//! ## §85
//!
//! Vertical motion is done similarly, but with the threshold between
//! “small” and “large” increased by a factor of five. The idea is to make
//! fractions like “`1/2`” round consistently, but to absorb accumulated
//! rounding errors in the baseline-skip moves.
//!
//! ## §91
//!
//! A sequence of consecutive rules, or consecutive characters in a fixed-width
//! font whose width is not an integer number of pixels, can cause `hh` to drift
//! far away from a correctly rounded value. `DVItype` ensures that the
//! amount of drift will never exceed [`max_drift`] pixels.
//!
//! Since `DVItype` is intended to diagnose strange errors, it checks
//! carefully to make sure that `h` and `v` do not get out of range.
//! Normal `DVI`-reading programs need not do this.
//!
//! [`bop`]: crate::dvi::BOP
//! [`do_page`]: crate::Dvitype::do_page
//! [`first_par`]: crate::symbolic::Symbolic::first_par
//! [`hhstack`]: field@crate::symbolic::Symbolic::hhstack
//! [`hstack`]: field@crate::symbolic::Symbolic::hstack
//! [`max_drift`]: crate::symbolic::MAX_DRIFT
//! [`max_h`]: field@crate::symbolic::Symbolic::max_h
//! [`max_s`]: field@crate::symbolic::Symbolic::max_s
//! [`max_v`]: field@crate::symbolic::Symbolic::max_v
//! [`special_cases`]: crate::Dvitype::special_cases
//! [`vvstack`]: field@crate::symbolic::Symbolic::vvstack
//! [`zstack`]: field@crate::symbolic::Symbolic::zstack

use crate::Dvitype;
use crate::config::{Exit, MAX_FONTS, STACK_SIZE, jump_out};
use crate::dvi::*;
use crate::dvi::read::Files;
use crate::fonts::Fonts;
use crate::options::{ERRORS_ONLY, MNEMONICS_ONLY, TERSE};
use pascal_rt::{boxed, round};

/// We insist that abs`(hh-pixel_round(h))<=max_drift`.
///
/// §91
pub const MAX_DRIFT: i32 = 2;

/// The translation of a DVI file to symbolic form.
pub struct Symbolic {
    /// Current state values.
    ///
    /// §72
    pub h: i32,
    /// Current state values.
    ///
    /// §72
    pub v: i32,
    /// Current state values.
    ///
    /// §72
    pub w: i32,
    /// Current state values.
    ///
    /// §72
    pub x: i32,
    /// Current state values.
    ///
    /// §72
    pub y: i32,
    /// Current state values.
    ///
    /// §72
    pub z: i32,
    /// Current state values.
    ///
    /// §72
    pub hh: i32,
    /// Current state values.
    ///
    /// §72
    pub vv: i32,
    /// Pushed down values in `DVI` units.
    ///
    /// §72
    pub hstack: Box<[i32]>,
    /// Pushed down values in `DVI` units.
    ///
    /// §72
    pub vstack: Box<[i32]>,
    /// Pushed down values in `DVI` units.
    ///
    /// §72
    pub wstack: Box<[i32]>,
    /// Pushed down values in `DVI` units.
    ///
    /// §72
    pub xstack: Box<[i32]>,
    /// Pushed down values in `DVI` units.
    ///
    /// §72
    pub ystack: Box<[i32]>,
    /// Pushed down values in `DVI` units.
    ///
    /// §72
    pub zstack: Box<[i32]>,
    /// Pushed down values in pixels.
    ///
    /// §72
    pub hhstack: Box<[i32]>,
    /// Pushed down values in pixels.
    ///
    /// §72
    pub vvstack: Box<[i32]>,
    /// The value of `abs(v)` should probably not exceed this.
    ///
    /// §73
    pub max_v: i32,
    /// The value of `abs(h)` should probably not exceed this.
    ///
    /// §73
    pub max_h: i32,
    /// The stack depth should not exceed this.
    ///
    /// §73
    pub max_s: i32,
    /// The record high levels.
    ///
    /// §73
    pub max_v_so_far: i32,
    /// The record high levels.
    ///
    /// §73
    pub max_h_so_far: i32,
    /// The record high levels.
    ///
    /// §73
    pub max_s_so_far: i32,
    /// The stated total number of pages.
    ///
    /// §73
    pub total_pages: i32,
    /// The total number of pages seen so far.
    ///
    /// §73
    pub page_count: i32,
    /// Current stack size.
    ///
    /// §78
    pub s: i32,
    /// Stack size to print.
    ///
    /// §78
    pub ss: i32,
    /// Current internal font number.
    ///
    /// §78
    pub cur_font: i32,
    /// Is the current command being translated in full?
    ///
    /// §78
    pub showing: bool,
}

impl Default for Symbolic {
    fn default() -> Self {
        Symbolic {
            h: 0,
            v: 0,
            w: 0,
            x: 0,
            y: 0,
            z: 0,
            hh: 0,
            vv: 0,
            hstack: boxed(101),
            vstack: boxed(101),
            wstack: boxed(101),
            xstack: boxed(101),
            ystack: boxed(101),
            zstack: boxed(101),
            hhstack: boxed(101),
            vvstack: boxed(101),
            max_v: 0,
            max_h: 0,
            max_s: 0,
            max_v_so_far: 0,
            max_h_so_far: 0,
            max_s_so_far: 0,
            total_pages: 0,
            page_count: 0,
            s: 0,
            ss: 0,
            cur_font: 0,
            showing: false,
        }
    }
}

impl Fonts {
    /// Computes `⌈conv·x⌉`.
    ///
    /// Here is another subroutine that we need: It computes the number of
    /// pixels in the height or width of a rule. Characters and rules will line up
    /// properly if the sizes are computed precisely as specified here.  (Since
    /// [`conv`] is computed with some floating-point roundoff error, in a
    /// machine-dependent way, format designers who are tailoring something for a
    /// particular resolution should not plan their measurements to come out to an
    /// exact integer number of pixels; they should compute things so that the
    /// rule dimensions are a little less than an integer number of pixels, e.g.,
    /// 4.99 instead of 5.00.)
    ///
    /// §76
    ///
    /// [`conv`]: field@crate::fonts::Fonts::conv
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
}

impl Symbolic {
    /// Before we get into the details of [`do_page`], it is convenient to
    /// consider a simpler routine that computes the first parameter of each
    /// opcode.
    ///
    /// §75
    ///
    /// [`do_page`]: crate::Dvitype::do_page
    pub fn first_par(&mut self, mut o: i32, files: &mut Files) -> i32 {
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
                ret = files.get_byte();
            }
            129 | 134 | 236 | 240 | 244 => {
                ret = files.get_two_bytes();
            }
            130 | 135 | 237 | 241 | 245 => {
                ret = files.get_three_bytes();
            }
            RIGHT1 | W1 | X1 | DOWN1 | Y1 | Z1 => {
                ret = files.signed_byte();
            }
            144 | 149 | 154 | 158 | 163 | 168 => {
                ret = files.signed_pair();
            }
            145 | 150 | 155 | 159 | 164 | 169 => {
                ret = files.signed_trio();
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
                ret = files.signed_quad();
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
}

/// # The translation of a DVI file to symbolic form
///
/// See [`symbolic`](crate::symbolic).
impl Dvitype {
    /// §82
    pub fn special_cases(
        &mut self,
        mut o: i32,
        mut p: i32,
        mut a: i32,
    ) -> Result<bool, Exit> {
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
                                if (p).abs()
                                    >= 5
                                        * self.fonts.font_space[self.symbolic.cur_font as usize]
                                {
                                    self.symbolic.vv = round(
                                        self.fonts.conv * (self.symbolic.v + p) as f64,
                                    );
                                } else {
                                    self.symbolic.vv += round(self.fonts.conv * p as f64);
                                };
                                if self.options.out_mode > ERRORS_ONLY {
                                    self.text.flush_text(&mut self.chars, &mut self.options);
                                    self.symbolic.showing = true;
                                    self.text.output.write_int(a, 1);
                                    self.text.output.write_text(b": ");
                                    self.text.output.write_text(b"down");
                                    self.text.output.write_int(o - 156, 1);
                                    self.text.output.write_char(b' ');
                                    self.text.output.write_int(p, 1);
                                }
                                break 'l44;
                            }
                            Y0 | Y1 | 163 | 164 | 165 => {
                                self.symbolic.y = p;
                                if (p).abs()
                                    >= 5
                                        * self.fonts.font_space[self.symbolic.cur_font as usize]
                                {
                                    self.symbolic.vv = round(
                                        self.fonts.conv * (self.symbolic.v + p) as f64,
                                    );
                                } else {
                                    self.symbolic.vv += round(self.fonts.conv * p as f64);
                                };
                                if self.options.out_mode > ERRORS_ONLY {
                                    self.text.flush_text(&mut self.chars, &mut self.options);
                                    self.symbolic.showing = true;
                                    self.text.output.write_int(a, 1);
                                    self.text.output.write_text(b": ");
                                    self.text.output.write_char(b'y');
                                    self.text.output.write_int(o - Y0, 1);
                                    self.text.output.write_char(b' ');
                                    self.text.output.write_int(p, 1);
                                }
                                break 'l44;
                            }
                            Z0 | Z1 | 168 | 169 | 170 => {
                                self.symbolic.z = p;
                                if (p).abs()
                                    >= 5
                                        * self.fonts.font_space[self.symbolic.cur_font as usize]
                                {
                                    self.symbolic.vv = round(
                                        self.fonts.conv * (self.symbolic.v + p) as f64,
                                    );
                                } else {
                                    self.symbolic.vv += round(self.fonts.conv * p as f64);
                                };
                                if self.options.out_mode > ERRORS_ONLY {
                                    self.text.flush_text(&mut self.chars, &mut self.options);
                                    self.symbolic.showing = true;
                                    self.text.output.write_int(a, 1);
                                    self.text.output.write_text(b": ");
                                    self.text.output.write_char(b'z');
                                    self.text.output.write_int(o - Z0, 1);
                                    self.text.output.write_char(b' ');
                                    self.text.output.write_int(p, 1);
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
                                if self.options.out_mode > ERRORS_ONLY {
                                    self.text.flush_text(&mut self.chars, &mut self.options);
                                    self.symbolic.showing = true;
                                    self.text.output.write_int(a, 1);
                                    self.text.output.write_text(b": ");
                                    self.text.output.write_text(b"fntnum");
                                    self.text.output.write_int(p, 1);
                                }
                                break 'l46;
                            }
                            FNT1 | 236 | 237 | 238 => {
                                if self.options.out_mode > ERRORS_ONLY {
                                    self.text.flush_text(&mut self.chars, &mut self.options);
                                    self.symbolic.showing = true;
                                    self.text.output.write_int(a, 1);
                                    self.text.output.write_text(b": ");
                                    self.text.output.write_text(b"fnt");
                                    self.text.output.write_int(o - 234, 1);
                                    self.text.output.write_char(b' ');
                                    self.text.output.write_int(p, 1);
                                }
                                break 'l46;
                            }
                            FNT_DEF1 | 244 | 245 | 246 => {
                                if self.options.out_mode > ERRORS_ONLY {
                                    self.text.flush_text(&mut self.chars, &mut self.options);
                                    self.symbolic.showing = true;
                                    self.text.output.write_int(a, 1);
                                    self.text.output.write_text(b": ");
                                    self.text.output.write_text(b"fntdef");
                                    self.text.output.write_int(o - 242, 1);
                                    self.text.output.write_char(b' ');
                                    self.text.output.write_int(p, 1);
                                }
                                self.define_font(p)?;
                                break 'l30;
                            }
                            XXX1 | 240 | 241 | 242 => {
                                if self.options.out_mode > ERRORS_ONLY {
                                    self.text.flush_text(&mut self.chars, &mut self.options);
                                    self.symbolic.showing = true;
                                    self.text.output.write_int(a, 1);
                                    self.text.output.write_text(b": ");
                                    self.text.output.write_text(b"xxx '");
                                }
                                bad_char = false;
                                if p < 0 {
                                    if !self.symbolic.showing {
                                        self.text.flush_text(&mut self.chars, &mut self.options);
                                        self.symbolic.showing = true;
                                        self.text.output.write_int(a, 1);
                                        self.text.output.write_text(b": ");
                                        self.text.output.write_text(b"string of negative length!");
                                    } else {
                                        self.text.output.write_char(b' ');
                                        self.text.output.write_text(b"string of negative length!");
                                    };
                                }
                                for i0 in 1..=p {
                                    k = i0;
                                    q = self.files.get_byte();
                                    if q < 32 || q > 126 {
                                        bad_char = true;
                                    }
                                    if self.symbolic.showing {
                                        self.text.output.write_char(self.chars.xchr[q as usize]);
                                    }
                                }
                                if self.symbolic.showing {
                                    self.text.output.write_char(b'\'');
                                }
                                if bad_char {
                                    if !self.symbolic.showing {
                                        self.text.flush_text(&mut self.chars, &mut self.options);
                                        self.symbolic.showing = true;
                                        self.text.output.write_int(a, 1);
                                        self.text.output.write_text(b": ");
                                        self.text
                                            .output
                                            .write_text(b"non-ASCII character in xxx command!");
                                    } else {
                                        self.text.output.write_char(b' ');
                                        self.text
                                            .output
                                            .write_text(b"non-ASCII character in xxx command!");
                                    };
                                }
                                break 'l30;
                            }
                            PRE => {
                                if !self.symbolic.showing {
                                    self.text.flush_text(&mut self.chars, &mut self.options);
                                    self.symbolic.showing = true;
                                    self.text.output.write_int(a, 1);
                                    self.text.output.write_text(b": ");
                                    self.text
                                        .output
                                        .write_text(b"preamble command within a page!");
                                } else {
                                    self.text.output.write_char(b' ');
                                    self.text
                                        .output
                                        .write_text(b"preamble command within a page!");
                                };
                                break 'l9998;
                            }
                            POST | POST_POST => {
                                if !self.symbolic.showing {
                                    self.text.flush_text(&mut self.chars, &mut self.options);
                                    self.symbolic.showing = true;
                                    self.text.output.write_int(a, 1);
                                    self.text.output.write_text(b": ");
                                    self.text
                                        .output
                                        .write_text(b"postamble command within a page!");
                                } else {
                                    self.text.output.write_char(b' ');
                                    self.text
                                        .output
                                        .write_text(b"postamble command within a page!");
                                };
                                break 'l9998;
                            }
                            _ => {
                                if !self.symbolic.showing {
                                    self.text.flush_text(&mut self.chars, &mut self.options);
                                    self.symbolic.showing = true;
                                    self.text.output.write_int(a, 1);
                                    self.text.output.write_text(b": ");
                                    self.text.output.write_text(b"undefined command ");
                                    self.text.output.write_int(o, 1);
                                    self.text.output.write_char(b'!');
                                } else {
                                    self.text.output.write_char(b' ');
                                    self.text.output.write_text(b"undefined command ");
                                    self.text.output.write_int(o, 1);
                                    self.text.output.write_char(b'!');
                                };
                                break 'l30;
                            }
                        };
                    };
                    if self.symbolic.v > 0 && p > 0 {
                        if self.symbolic.v > 2147483647 - p {
                            if !self.symbolic.showing {
                                self.text.flush_text(&mut self.chars, &mut self.options);
                                self.symbolic.showing = true;
                                self.text.output.write_int(a, 1);
                                self.text.output.write_text(b": ");
                                self.text
                                    .output
                                    .write_text(
                                        b"arithmetic overflow! parameter changed from ",
                                    );
                                self.text.output.write_int(p, 1);
                                self.text.output.write_text(b" to ");
                                self.text.output.write_int(2147483647 - self.symbolic.v, 1);
                            } else {
                                self.text.output.write_char(b' ');
                                self.text
                                    .output
                                    .write_text(
                                        b"arithmetic overflow! parameter changed from ",
                                    );
                                self.text.output.write_int(p, 1);
                                self.text.output.write_text(b" to ");
                                self.text.output.write_int(2147483647 - self.symbolic.v, 1);
                            };
                            p = 2147483647 - self.symbolic.v;
                        }
                    }
                    if self.symbolic.v < 0 && p < 0 {
                        if -self.symbolic.v > p + 2147483647 {
                            if !self.symbolic.showing {
                                self.text.flush_text(&mut self.chars, &mut self.options);
                                self.symbolic.showing = true;
                                self.text.output.write_int(a, 1);
                                self.text.output.write_text(b": ");
                                self.text
                                    .output
                                    .write_text(
                                        b"arithmetic overflow! parameter changed from ",
                                    );
                                self.text.output.write_int(p, 1);
                                self.text.output.write_text(b" to ");
                                self.text
                                    .output
                                    .write_int(-self.symbolic.v - 2147483647, 1);
                            } else {
                                self.text.output.write_char(b' ');
                                self.text
                                    .output
                                    .write_text(
                                        b"arithmetic overflow! parameter changed from ",
                                    );
                                self.text.output.write_int(p, 1);
                                self.text.output.write_text(b" to ");
                                self.text
                                    .output
                                    .write_int(-self.symbolic.v - 2147483647, 1);
                            };
                            p = -self.symbolic.v - 2147483647;
                        }
                    }
                    vvv = round(self.fonts.conv * (self.symbolic.v + p) as f64);
                    if (vvv - self.symbolic.vv).abs() > MAX_DRIFT {
                        if vvv > self.symbolic.vv {
                            self.symbolic.vv = vvv - MAX_DRIFT;
                        } else {
                            self.symbolic.vv = vvv + MAX_DRIFT;
                        };
                    }
                    if self.symbolic.showing {
                        if self.options.out_mode > MNEMONICS_ONLY {
                            self.text.output.write_text(b" v:=");
                            self.text.output.write_int(self.symbolic.v, 1);
                            if p >= 0 {
                                self.text.output.write_char(b'+');
                            }
                            self.text.output.write_int(p, 1);
                            self.text.output.write_char(b'=');
                            self.text.output.write_int(self.symbolic.v + p, 1);
                            self.text.output.write_text(b", vv:=");
                            self.text.output.write_int(self.symbolic.vv, 1);
                        }
                    }
                    self.symbolic.v += p;
                    if (self.symbolic.v).abs() > self.symbolic.max_v_so_far {
                        if (self.symbolic.v).abs() > self.symbolic.max_v + 99 {
                            if !self.symbolic.showing {
                                self.text.flush_text(&mut self.chars, &mut self.options);
                                self.symbolic.showing = true;
                                self.text.output.write_int(a, 1);
                                self.text.output.write_text(b": ");
                                self.text.output.write_text(b"warning: |v|>");
                                self.text.output.write_int(self.symbolic.max_v, 1);
                                self.text.output.write_char(b'!');
                            } else {
                                self.text.output.write_char(b' ');
                                self.text.output.write_text(b"warning: |v|>");
                                self.text.output.write_int(self.symbolic.max_v, 1);
                                self.text.output.write_char(b'!');
                            };
                            self.symbolic.max_v = (self.symbolic.v).abs();
                        }
                        self.symbolic.max_v_so_far = (self.symbolic.v).abs();
                    }
                    break 'l30;
                };
                self.fonts.font_num[self.fonts.nf as usize] = p;
                self.symbolic.cur_font = 0;
                while self.fonts.font_num[self.symbolic.cur_font as usize] != p {
                    self.symbolic.cur_font += 1;
                }
                if self.symbolic.cur_font == self.fonts.nf {
                    self.symbolic.cur_font = MAX_FONTS;
                    if !self.symbolic.showing {
                        self.text.flush_text(&mut self.chars, &mut self.options);
                        self.symbolic.showing = true;
                        self.text.output.write_int(a, 1);
                        self.text.output.write_text(b": ");
                        self.text.output.write_text(b"invalid font selection: font ");
                        self.text.output.write_int(p, 1);
                        self.text.output.write_text(b" was never defined!");
                    } else {
                        self.text.output.write_char(b' ');
                        self.text.output.write_text(b"invalid font selection: font ");
                        self.text.output.write_int(p, 1);
                        self.text.output.write_text(b" was never defined!");
                    };
                }
                if self.symbolic.showing {
                    if self.options.out_mode > MNEMONICS_ONLY {
                        self.text.output.write_text(b" current font is ");
                        self.fonts
                            .print_font(
                                self.symbolic.cur_font,
                                &mut self.chars,
                                &mut self.text,
                            );
                    }
                }
                break 'l30;
            };
            pure = false;
        };
        ret = pure;
        Ok(ret)
    }

    /// Here is the overall setup.
    ///
    /// §79
    pub fn do_page(&mut self) -> Result<bool, Exit> {
        let mut ret: bool = false;
        let mut o: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut a: i32 = 0;
        let mut hhh: i32 = 0;
        self.symbolic.cur_font = MAX_FONTS;
        self.symbolic.s = 0;
        self.symbolic.h = 0;
        self.symbolic.v = 0;
        self.symbolic.w = 0;
        self.symbolic.x = 0;
        self.symbolic.y = 0;
        self.symbolic.z = 0;
        self.symbolic.hh = 0;
        self.symbolic.vv = 0;
        'l9998: loop {
            'l30: {
                'l45: {
                    'l43: {
                        'l42: {
                            'l41: {
                                a = self.files.cur_loc;
                                self.symbolic.showing = false;
                                o = self.files.get_byte();
                                p = self.symbolic.first_par(o, &mut self.files);
                                if self.files.dvi_file.eof() {
                                    self.text.output.write_char(b' ');
                                    self.text.output.write_text(b"Bad DVI file: ");
                                    self.text.output.write_text(b"the file ended prematurely");
                                    self.text.output.write_char(b'!');
                                    jump_out()?;
                                }
                                if o < 128 {
                                    if o > 32 && o <= 126 {
                                        self.text.out_text(p, &mut self.chars, &mut self.options);
                                        if self.options.out_mode > TERSE {
                                            self.symbolic.showing = true;
                                            self.text.output.write_int(a, 1);
                                            self.text.output.write_text(b": ");
                                            self.text.output.write_text(b"setchar");
                                            self.text.output.write_int(p, 1);
                                        }
                                    } else if self.options.out_mode > ERRORS_ONLY {
                                        self.text.flush_text(&mut self.chars, &mut self.options);
                                        self.symbolic.showing = true;
                                        self.text.output.write_int(a, 1);
                                        self.text.output.write_text(b": ");
                                        self.text.output.write_text(b"setchar");
                                        self.text.output.write_int(p, 1);
                                    }
                                    break 'l41;
                                } else {
                                    match o {
                                        SET1 | 129 | 130 | 131 => {
                                            if self.options.out_mode > ERRORS_ONLY {
                                                self.text.flush_text(&mut self.chars, &mut self.options);
                                                self.symbolic.showing = true;
                                                self.text.output.write_int(a, 1);
                                                self.text.output.write_text(b": ");
                                                self.text.output.write_text(b"set");
                                                self.text.output.write_int(o - 127, 1);
                                                self.text.output.write_char(b' ');
                                                self.text.output.write_int(p, 1);
                                            }
                                            break 'l41;
                                        }
                                        PUT1 | 134 | 135 | 136 => {
                                            if self.options.out_mode > ERRORS_ONLY {
                                                self.text.flush_text(&mut self.chars, &mut self.options);
                                                self.symbolic.showing = true;
                                                self.text.output.write_int(a, 1);
                                                self.text.output.write_text(b": ");
                                                self.text.output.write_text(b"put");
                                                self.text.output.write_int(o - 132, 1);
                                                self.text.output.write_char(b' ');
                                                self.text.output.write_int(p, 1);
                                            }
                                            break 'l41;
                                        }
                                        SET_RULE => {
                                            if self.options.out_mode > ERRORS_ONLY {
                                                self.text.flush_text(&mut self.chars, &mut self.options);
                                                self.symbolic.showing = true;
                                                self.text.output.write_int(a, 1);
                                                self.text.output.write_text(b": ");
                                                self.text.output.write_text(b"setrule");
                                            }
                                            break 'l42;
                                        }
                                        PUT_RULE => {
                                            if self.options.out_mode > ERRORS_ONLY {
                                                self.text.flush_text(&mut self.chars, &mut self.options);
                                                self.symbolic.showing = true;
                                                self.text.output.write_int(a, 1);
                                                self.text.output.write_text(b": ");
                                                self.text.output.write_text(b"putrule");
                                            }
                                            break 'l42;
                                        }
                                        NOP => {
                                            if self.options.out_mode > TERSE {
                                                self.symbolic.showing = true;
                                                self.text.output.write_int(a, 1);
                                                self.text.output.write_text(b": ");
                                                self.text.output.write_text(b"nop");
                                            }
                                            break 'l30;
                                        }
                                        BOP => {
                                            if !self.symbolic.showing {
                                                self.text.flush_text(&mut self.chars, &mut self.options);
                                                self.symbolic.showing = true;
                                                self.text.output.write_int(a, 1);
                                                self.text.output.write_text(b": ");
                                                self.text.output.write_text(b"bop occurred before eop!");
                                            } else {
                                                self.text.output.write_char(b' ');
                                                self.text.output.write_text(b"bop occurred before eop!");
                                            };
                                            break 'l9998;
                                        }
                                        EOP => {
                                            if self.options.out_mode > ERRORS_ONLY {
                                                self.text.flush_text(&mut self.chars, &mut self.options);
                                                self.symbolic.showing = true;
                                                self.text.output.write_int(a, 1);
                                                self.text.output.write_text(b": ");
                                                self.text.output.write_text(b"eop");
                                            }
                                            if self.symbolic.s != 0 {
                                                if !self.symbolic.showing {
                                                    self.text.flush_text(&mut self.chars, &mut self.options);
                                                    self.symbolic.showing = true;
                                                    self.text.output.write_int(a, 1);
                                                    self.text.output.write_text(b": ");
                                                    self.text
                                                        .output
                                                        .write_text(b"stack not empty at end of page (level ");
                                                    self.text.output.write_int(self.symbolic.s, 1);
                                                    self.text.output.write_text(b")!");
                                                } else {
                                                    self.text.output.write_char(b' ');
                                                    self.text
                                                        .output
                                                        .write_text(b"stack not empty at end of page (level ");
                                                    self.text.output.write_int(self.symbolic.s, 1);
                                                    self.text.output.write_text(b")!");
                                                };
                                            }
                                            ret = true;
                                            self.text.output.write_char(b' ');
                                            self.text.output.write_ln();
                                            return Ok(ret);
                                        }
                                        PUSH => {
                                            if self.options.out_mode > ERRORS_ONLY {
                                                self.text.flush_text(&mut self.chars, &mut self.options);
                                                self.symbolic.showing = true;
                                                self.text.output.write_int(a, 1);
                                                self.text.output.write_text(b": ");
                                                self.text.output.write_text(b"push");
                                            }
                                            if self.symbolic.s == self.symbolic.max_s_so_far {
                                                self.symbolic.max_s_so_far = self.symbolic.s + 1;
                                                if self.symbolic.s == self.symbolic.max_s {
                                                    if !self.symbolic.showing {
                                                        self.text.flush_text(&mut self.chars, &mut self.options);
                                                        self.symbolic.showing = true;
                                                        self.text.output.write_int(a, 1);
                                                        self.text.output.write_text(b": ");
                                                        self.text
                                                            .output
                                                            .write_text(b"deeper than claimed in postamble!");
                                                    } else {
                                                        self.text.output.write_char(b' ');
                                                        self.text
                                                            .output
                                                            .write_text(b"deeper than claimed in postamble!");
                                                    };
                                                }
                                                if self.symbolic.s == STACK_SIZE {
                                                    if !self.symbolic.showing {
                                                        self.text.flush_text(&mut self.chars, &mut self.options);
                                                        self.symbolic.showing = true;
                                                        self.text.output.write_int(a, 1);
                                                        self.text.output.write_text(b": ");
                                                        self.text
                                                            .output
                                                            .write_text(b"DVItype capacity exceeded (stack size=");
                                                        self.text.output.write_int(STACK_SIZE, 1);
                                                        self.text.output.write_char(b')');
                                                    } else {
                                                        self.text.output.write_char(b' ');
                                                        self.text
                                                            .output
                                                            .write_text(b"DVItype capacity exceeded (stack size=");
                                                        self.text.output.write_int(STACK_SIZE, 1);
                                                        self.text.output.write_char(b')');
                                                    };
                                                    break 'l9998;
                                                }
                                            }
                                            self.symbolic.hstack[self.symbolic.s as usize] = self
                                                .symbolic
                                                .h;
                                            self.symbolic.vstack[self.symbolic.s as usize] = self
                                                .symbolic
                                                .v;
                                            self.symbolic.wstack[self.symbolic.s as usize] = self
                                                .symbolic
                                                .w;
                                            self.symbolic.xstack[self.symbolic.s as usize] = self
                                                .symbolic
                                                .x;
                                            self.symbolic.ystack[self.symbolic.s as usize] = self
                                                .symbolic
                                                .y;
                                            self.symbolic.zstack[self.symbolic.s as usize] = self
                                                .symbolic
                                                .z;
                                            self.symbolic.hhstack[self.symbolic.s as usize] = self
                                                .symbolic
                                                .hh;
                                            self.symbolic.vvstack[self.symbolic.s as usize] = self
                                                .symbolic
                                                .vv;
                                            self.symbolic.s += 1;
                                            self.symbolic.ss = self.symbolic.s - 1;
                                            break 'l45;
                                        }
                                        POP => {
                                            if self.options.out_mode > ERRORS_ONLY {
                                                self.text.flush_text(&mut self.chars, &mut self.options);
                                                self.symbolic.showing = true;
                                                self.text.output.write_int(a, 1);
                                                self.text.output.write_text(b": ");
                                                self.text.output.write_text(b"pop");
                                            }
                                            if self.symbolic.s == 0 {
                                                if !self.symbolic.showing {
                                                    self.text.flush_text(&mut self.chars, &mut self.options);
                                                    self.symbolic.showing = true;
                                                    self.text.output.write_int(a, 1);
                                                    self.text.output.write_text(b": ");
                                                    self.text.output.write_text(b"(illegal at level zero)!");
                                                } else {
                                                    self.text.output.write_char(b' ');
                                                    self.text.output.write_text(b"(illegal at level zero)!");
                                                };
                                            } else {
                                                self.symbolic.s -= 1;
                                                self.symbolic.hh = self
                                                    .symbolic
                                                    .hhstack[self.symbolic.s as usize];
                                                self.symbolic.vv = self
                                                    .symbolic
                                                    .vvstack[self.symbolic.s as usize];
                                                self.symbolic.h = self
                                                    .symbolic
                                                    .hstack[self.symbolic.s as usize];
                                                self.symbolic.v = self
                                                    .symbolic
                                                    .vstack[self.symbolic.s as usize];
                                                self.symbolic.w = self
                                                    .symbolic
                                                    .wstack[self.symbolic.s as usize];
                                                self.symbolic.x = self
                                                    .symbolic
                                                    .xstack[self.symbolic.s as usize];
                                                self.symbolic.y = self
                                                    .symbolic
                                                    .ystack[self.symbolic.s as usize];
                                                self.symbolic.z = self
                                                    .symbolic
                                                    .zstack[self.symbolic.s as usize];
                                            };
                                            self.symbolic.ss = self.symbolic.s;
                                            break 'l45;
                                        }
                                        RIGHT1 | 144 | 145 | 146 => {
                                            if p
                                                >= self.fonts.font_space[self.symbolic.cur_font as usize]
                                                || p
                                                    <= -(4
                                                        * self.fonts.font_space[self.symbolic.cur_font as usize])
                                            {
                                                self.text.out_text(32, &mut self.chars, &mut self.options);
                                                self.symbolic.hh = round(
                                                    self.fonts.conv * (self.symbolic.h + p) as f64,
                                                );
                                            } else {
                                                self.symbolic.hh += round(self.fonts.conv * p as f64);
                                            };
                                            if self.options.out_mode > TERSE {
                                                self.symbolic.showing = true;
                                                self.text.output.write_int(a, 1);
                                                self.text.output.write_text(b": ");
                                                self.text.output.write_text(b"right");
                                                self.text.output.write_int(o - 142, 1);
                                                self.text.output.write_char(b' ');
                                                self.text.output.write_int(p, 1);
                                            }
                                            q = p;
                                            break 'l43;
                                        }
                                        W0 | W1 | 149 | 150 | 151 => {
                                            self.symbolic.w = p;
                                            if p
                                                >= self.fonts.font_space[self.symbolic.cur_font as usize]
                                                || p
                                                    <= -(4
                                                        * self.fonts.font_space[self.symbolic.cur_font as usize])
                                            {
                                                self.text.out_text(32, &mut self.chars, &mut self.options);
                                                self.symbolic.hh = round(
                                                    self.fonts.conv * (self.symbolic.h + p) as f64,
                                                );
                                            } else {
                                                self.symbolic.hh += round(self.fonts.conv * p as f64);
                                            };
                                            if self.options.out_mode > TERSE {
                                                self.symbolic.showing = true;
                                                self.text.output.write_int(a, 1);
                                                self.text.output.write_text(b": ");
                                                self.text.output.write_char(b'w');
                                                self.text.output.write_int(o - W0, 1);
                                                self.text.output.write_char(b' ');
                                                self.text.output.write_int(p, 1);
                                            }
                                            q = p;
                                            break 'l43;
                                        }
                                        X0 | X1 | 154 | 155 | 156 => {
                                            self.symbolic.x = p;
                                            if p
                                                >= self.fonts.font_space[self.symbolic.cur_font as usize]
                                                || p
                                                    <= -(4
                                                        * self.fonts.font_space[self.symbolic.cur_font as usize])
                                            {
                                                self.text.out_text(32, &mut self.chars, &mut self.options);
                                                self.symbolic.hh = round(
                                                    self.fonts.conv * (self.symbolic.h + p) as f64,
                                                );
                                            } else {
                                                self.symbolic.hh += round(self.fonts.conv * p as f64);
                                            };
                                            if self.options.out_mode > TERSE {
                                                self.symbolic.showing = true;
                                                self.text.output.write_int(a, 1);
                                                self.text.output.write_text(b": ");
                                                self.text.output.write_char(b'x');
                                                self.text.output.write_int(o - X0, 1);
                                                self.text.output.write_char(b' ');
                                                self.text.output.write_int(p, 1);
                                            }
                                            q = p;
                                            break 'l43;
                                        }
                                        _ => {
                                            if self.special_cases(o, p, a)? {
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
                            if p < self.fonts.font_bc[self.symbolic.cur_font as usize]
                                || p > self.fonts.font_ec[self.symbolic.cur_font as usize]
                            {
                                q = 2147483647;
                            } else {
                                q = self
                                    .fonts
                                    .width[(self
                                    .fonts
                                    .width_base[self.symbolic.cur_font as usize] + p) as usize];
                            };
                            if q == 2147483647 {
                                if !self.symbolic.showing {
                                    self.text.flush_text(&mut self.chars, &mut self.options);
                                    self.symbolic.showing = true;
                                    self.text.output.write_int(a, 1);
                                    self.text.output.write_text(b": ");
                                    self.text.output.write_text(b"character ");
                                    self.text.output.write_int(p, 1);
                                    self.text.output.write_text(b" invalid in font ");
                                } else {
                                    self.text.output.write_char(b' ');
                                    self.text.output.write_text(b"character ");
                                    self.text.output.write_int(p, 1);
                                    self.text.output.write_text(b" invalid in font ");
                                };
                                self.fonts
                                    .print_font(
                                        self.symbolic.cur_font,
                                        &mut self.chars,
                                        &mut self.text,
                                    );
                                if self.symbolic.cur_font != MAX_FONTS {
                                    self.text.output.write_char(b'!');
                                }
                            }
                            if o >= PUT1 {
                                break 'l30;
                            }
                            if q == 2147483647 {
                                q = 0;
                            } else {
                                self.symbolic.hh
                                    += self
                                        .fonts
                                        .pixel_width[(self
                                        .fonts
                                        .width_base[self.symbolic.cur_font as usize] + p) as usize];
                            };
                            break 'l43;
                        };
                        q = self.files.signed_quad();
                        if self.symbolic.showing {
                            self.text.output.write_text(b" height ");
                            self.text.output.write_int(p, 1);
                            self.text.output.write_text(b", width ");
                            self.text.output.write_int(q, 1);
                            if self.options.out_mode > MNEMONICS_ONLY {
                                if p <= 0 || q <= 0 {
                                    self.text.output.write_text(b" (invisible)");
                                } else {
                                    self.text.output.write_text(b" (");
                                    let t0 = self.fonts.rule_pixels(p);
                                    self.text.output.write_int(t0, 1);
                                    self.text.output.write_char(b'x');
                                    let t1 = self.fonts.rule_pixels(q);
                                    self.text.output.write_int(t1, 1);
                                    self.text.output.write_text(b" pixels)");
                                };
                            }
                        }
                        if o == PUT_RULE {
                            break 'l30;
                        }
                        if self.symbolic.showing {
                            if self.options.out_mode > MNEMONICS_ONLY {
                                self.text.output.write_char(b' ');
                                self.text.output.write_ln();
                            }
                        }
                        self.symbolic.hh = self.symbolic.hh + self.fonts.rule_pixels(q);
                        break 'l43;
                    };
                    if self.symbolic.h > 0 && q > 0 {
                        if self.symbolic.h > 2147483647 - q {
                            if !self.symbolic.showing {
                                self.text.flush_text(&mut self.chars, &mut self.options);
                                self.symbolic.showing = true;
                                self.text.output.write_int(a, 1);
                                self.text.output.write_text(b": ");
                                self.text
                                    .output
                                    .write_text(
                                        b"arithmetic overflow! parameter changed from ",
                                    );
                                self.text.output.write_int(q, 1);
                                self.text.output.write_text(b" to ");
                                self.text.output.write_int(2147483647 - self.symbolic.h, 1);
                            } else {
                                self.text.output.write_char(b' ');
                                self.text
                                    .output
                                    .write_text(
                                        b"arithmetic overflow! parameter changed from ",
                                    );
                                self.text.output.write_int(q, 1);
                                self.text.output.write_text(b" to ");
                                self.text.output.write_int(2147483647 - self.symbolic.h, 1);
                            };
                            q = 2147483647 - self.symbolic.h;
                        }
                    }
                    if self.symbolic.h < 0 && q < 0 {
                        if -self.symbolic.h > q + 2147483647 {
                            if !self.symbolic.showing {
                                self.text.flush_text(&mut self.chars, &mut self.options);
                                self.symbolic.showing = true;
                                self.text.output.write_int(a, 1);
                                self.text.output.write_text(b": ");
                                self.text
                                    .output
                                    .write_text(
                                        b"arithmetic overflow! parameter changed from ",
                                    );
                                self.text.output.write_int(q, 1);
                                self.text.output.write_text(b" to ");
                                self.text
                                    .output
                                    .write_int(-self.symbolic.h - 2147483647, 1);
                            } else {
                                self.text.output.write_char(b' ');
                                self.text
                                    .output
                                    .write_text(
                                        b"arithmetic overflow! parameter changed from ",
                                    );
                                self.text.output.write_int(q, 1);
                                self.text.output.write_text(b" to ");
                                self.text
                                    .output
                                    .write_int(-self.symbolic.h - 2147483647, 1);
                            };
                            q = -self.symbolic.h - 2147483647;
                        }
                    }
                    hhh = round(self.fonts.conv * (self.symbolic.h + q) as f64);
                    if (hhh - self.symbolic.hh).abs() > MAX_DRIFT {
                        if hhh > self.symbolic.hh {
                            self.symbolic.hh = hhh - MAX_DRIFT;
                        } else {
                            self.symbolic.hh = hhh + MAX_DRIFT;
                        };
                    }
                    if self.symbolic.showing {
                        if self.options.out_mode > MNEMONICS_ONLY {
                            self.text.output.write_text(b" h:=");
                            self.text.output.write_int(self.symbolic.h, 1);
                            if q >= 0 {
                                self.text.output.write_char(b'+');
                            }
                            self.text.output.write_int(q, 1);
                            self.text.output.write_char(b'=');
                            self.text.output.write_int(self.symbolic.h + q, 1);
                            self.text.output.write_text(b", hh:=");
                            self.text.output.write_int(self.symbolic.hh, 1);
                        }
                    }
                    self.symbolic.h += q;
                    if (self.symbolic.h).abs() > self.symbolic.max_h_so_far {
                        if (self.symbolic.h).abs() > self.symbolic.max_h + 99 {
                            if !self.symbolic.showing {
                                self.text.flush_text(&mut self.chars, &mut self.options);
                                self.symbolic.showing = true;
                                self.text.output.write_int(a, 1);
                                self.text.output.write_text(b": ");
                                self.text.output.write_text(b"warning: |h|>");
                                self.text.output.write_int(self.symbolic.max_h, 1);
                                self.text.output.write_char(b'!');
                            } else {
                                self.text.output.write_char(b' ');
                                self.text.output.write_text(b"warning: |h|>");
                                self.text.output.write_int(self.symbolic.max_h, 1);
                                self.text.output.write_char(b'!');
                            };
                            self.symbolic.max_h = (self.symbolic.h).abs();
                        }
                        self.symbolic.max_h_so_far = (self.symbolic.h).abs();
                    }
                    break 'l30;
                };
                if self.symbolic.showing {
                    if self.options.out_mode > MNEMONICS_ONLY {
                        self.text.output.write_char(b' ');
                        self.text.output.write_ln();
                        self.text.output.write_text(b"level ");
                        self.text.output.write_int(self.symbolic.ss, 1);
                        self.text.output.write_text(b":(h=");
                        self.text.output.write_int(self.symbolic.h, 1);
                        self.text.output.write_text(b",v=");
                        self.text.output.write_int(self.symbolic.v, 1);
                        self.text.output.write_text(b",w=");
                        self.text.output.write_int(self.symbolic.w, 1);
                        self.text.output.write_text(b",x=");
                        self.text.output.write_int(self.symbolic.x, 1);
                        self.text.output.write_text(b",y=");
                        self.text.output.write_int(self.symbolic.y, 1);
                        self.text.output.write_text(b",z=");
                        self.text.output.write_int(self.symbolic.z, 1);
                        self.text.output.write_text(b",hh=");
                        self.text.output.write_int(self.symbolic.hh, 1);
                        self.text.output.write_text(b",vv=");
                        self.text.output.write_int(self.symbolic.vv, 1);
                        self.text.output.write_char(b')');
                    }
                }
                break 'l30;
            };
            if self.symbolic.showing {
                self.text.output.write_char(b' ');
                self.text.output.write_ln();
            }
        };
        self.text.output.write_char(b'!');
        self.text.output.write_ln();
        ret = false;
        Ok(ret)
    }
}
