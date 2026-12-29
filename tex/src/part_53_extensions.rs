//! Part 53: Extensions
//!
//! # §1343
//!
//! The program above includes a bunch of “hooks” that allow further
//! capabilities to be added without upsetting TeX’s basic structure.
//! Most of these hooks are concerned with “whatsit” nodes, which are
//! intended to be used for special purposes; whenever a new extension to
//! TeX involves a new kind of whatsit node, a corresponding change needs
//! to be made to the routines below that deal with such nodes,
//! but it will usually be unnecessary to make many changes to the
//! other parts of this program.
//!
//! In order to demonstrate how extensions can be made, we shall treat
//! ‘`\write`’, ‘`\openout`’, ‘`\closeout`’, ‘`\immediate`’,
//! ‘`\special`’, and ‘`\setlanguage`’ as if they were extensions.
//! These commands are actually primitives of TeX, and they should
//! appear in all implementations of the system; but let’s try to imagine
//! that they aren’t. Then the program below illustrates how a person
//! could add them.
//!
//! Sometimes, of course, an extension will require changes to TeX itself;
//! no system of hooks could be complete enough for all conceivable extensions.
//! The features associated with ‘`\write`’ are almost all confined to the
//! following paragraphs, but there are small parts of the `print_ln` and
//! `print_char` procedures that were introduced specifically to `\write`
//! characters. Furthermore one of the token lists recognized by the scanner
//! is a `write_text`; and there are a few other miscellaneous places where we
//! have already provided for some aspect of `\write`.  The goal of a TeX extender should be to minimize alterations to the standard parts of the
//! program, and to avoid them completely if possible. He or she should also
//! be quite sure that there’s no easy way to accomplish the desired goals
//! with the standard features that TeX already has. “Think thrice before
//! extending,” because that may save a lot of work, and it will also keep
//! incompatible extensions of TeX from proliferating.
//!
//! # §1344
//!
//! First let’s consider the format of whatsit nodes that are used to represent
//! the data associated with `\write` and its relatives. Recall that a whatsit
//! has `type=whatsit_node`, and the `subtype` is supposed to distinguish
//! different kinds of whatsits. Each node occupies two or more words; the
//! exact number is immaterial, as long as it is readily determined from the
//! `subtype` or other data.
//!
//! We shall introduce five `subtype` values here, corresponding to the
//! control sequences `\openout`, `\write`, `\closeout`, `\special`, and
//! `\setlanguage`. The second word of I/O whatsits has a `write_stream` field
//! that identifies the write-stream number (0 to 15, or 16 for out-of-range and
//! positive, or 17 for out-of-range and negative).
//! In the case of `\write` and `\special`, there is also a field that
//! points to the reference count of a token list that should be sent. In the
//! case of `\openout`, we need three words and three auxiliary subfields
//! to hold the string numbers for name, area, and extension.
//!
//! # §1345
//!
//! The sixteen possible `\write` streams are represented by the `write_file`
//! array. The `j`th file is open if and only if `write_open[j]=true`. The last
//! two streams are special; `write_open[16]` represents a stream number
//! greater than 15, while `write_open[17]` represents a negative stream number,
//! and both of these variables are always `false`.
//!
//! # §1347
//!
//! Extensions might introduce new command codes; but it’s best to use
//! `extension` with a modifier, whenever possible, so that `main_control`
//! stays the same.
//!
//! # §1348
//!
//! The variable `write_loc` just introduced is used to provide an
//! appropriate error message in case of “runaway” write texts.
//!
//! # §1350
//!
//! When an `extension` command occurs in `main_control`, in any mode,
//! the `do_extension` routine is called.
//!
//! # §1355
//!
//! When ‘`\write 12{...}`’ appears, we scan the token list ‘`{...}`’
//! without expanding its macros; the macros will be expanded later when this
//! token list is rescanned.
//!
//! # §1357
//!
//! When ‘`\special{...}`’ appears, we expand the macros in the token
//! list as in `\xdef` and `\mark`.
//!
//! # §1372
//!
//! To write a token list, we must run it through TeX’s scanner, expanding
//! macros and `\the` and `\number`, etc. This might cause runaways,
//! if a delimited macro parameter isn’t matched, and runaways would be
//! extremely confusing since we are calling on TeX’s scanner in the middle
//! of a `\shipout` command. Therefore we will put a dummy control sequence as
//! a “stopper,” right after the token list. This control sequence is
//! artificially defined to be `\outer`.
//!
//! # §1374
//!
//! The final line of this routine is slightly subtle; at least, the author
//! didn’t think about it until getting burnt! There is a used-up token list
//! on the stack, namely the one that contained `end_write_token`. (We
//! insert this artificial ‘`\endwrite`’ to prevent runaways, as explained
//! above.) If it were not removed, and if there were numerous writes on a
//! single page, the stack would overflow.
//!
//! # §1377
//!
//! We don’t implement `\write` inside of leaders. (The reason is that
//! the number of times a leader box appears might be different in different
//! implementations, due to machine-dependent rounding in the glue calculations.)
//!
//! # §1378
//!
//! The presence of ‘`\immediate`’ causes the `do_extension` procedure
//! to descend to one level of recursion. Nothing happens unless `\immediate`
//! is followed by ‘`\openout`’, ‘`\write`’, or ‘`\closeout`’.
use super::*;
/// `subtype` in whatsits that represent streams to `\closeout`.
///
/// §1344
pub const CLOSE_NODE: i32 = 2;
/// Command modifier for `\immediate`.
///
/// §1347
pub const IMMEDIATE_CODE: i32 = 4;
/// `subtype` in whatsits that change the current language.
///
/// §1344
pub const LANGUAGE_NODE: i32 = 4;
/// `subtype` in whatsits that represent files to `\openout`.
///
/// §1344
pub const OPEN_NODE: i32 = 0;
/// Number of words in an open/whatsit node.
///
/// §1344
pub const OPEN_NODE_SIZE: i32 = 3;
/// Command modifier for `\setlanguage`.
///
/// §1347
pub const SET_LANGUAGE_CODE: i32 = 5;
/// `subtype` in whatsits that represent `\special` things.
///
/// §1344
pub const SPECIAL_NODE: i32 = 3;
/// `subtype` in whatsits that represent things to `\write`.
///
/// §1344
pub const WRITE_NODE: i32 = 1;
/// Number of words in a write/whatsit node.
///
/// §1344
pub const WRITE_NODE_SIZE: i32 = 2;
impl Tex {
    /// Language number, in the range `0..255`.
    ///
    /// §1344
    pub fn what_lang(&self, p: i32) -> i32 {
        self.link(p + 1)
    }
    /// Language number, in the range `0..255`.
    ///
    /// §1344
    pub fn set_what_lang(&mut self, p: i32, v: i32) {
        self.set_link(p + 1, v);
    }
    /// Minimum left fragment, in the range `1..63`.
    ///
    /// §1344
    pub fn what_lhm(&self, p: i32) -> i32 {
        self.type_(p + 1)
    }
    /// Minimum left fragment, in the range `1..63`.
    ///
    /// §1344
    pub fn set_what_lhm(&mut self, p: i32, v: i32) {
        self.set_type(p + 1, v);
    }
    /// Minimum right fragment, in the range `1..63`.
    ///
    /// §1344
    pub fn what_rhm(&self, p: i32) -> i32 {
        self.subtype(p + 1)
    }
    /// Minimum right fragment, in the range `1..63`.
    ///
    /// §1344
    pub fn set_what_rhm(&mut self, p: i32, v: i32) {
        self.set_subtype(p + 1, v);
    }
    /// Reference count of token list to write.
    ///
    /// §1344
    pub fn write_tokens(&self, p: i32) -> i32 {
        self.link(p + 1)
    }
    /// Reference count of token list to write.
    ///
    /// §1344
    pub fn set_write_tokens(&mut self, p: i32, v: i32) {
        self.set_link(p + 1, v);
    }
    /// Stream number (0 to 17).
    ///
    /// §1344
    pub fn write_stream(&self, p: i32) -> i32 {
        self.info(p + 1)
    }
    /// Stream number (0 to 17).
    ///
    /// §1344
    pub fn set_write_stream(&mut self, p: i32, v: i32) {
        self.set_info(p + 1, v);
    }
    /// String number of file name to open.
    ///
    /// §1344
    pub fn open_name(&self, p: i32) -> i32 {
        self.link(p + 1)
    }
    /// String number of file name to open.
    ///
    /// §1344
    pub fn set_open_name(&mut self, p: i32, v: i32) {
        self.set_link(p + 1, v);
    }
    /// String number of file area for `open_name`.
    ///
    /// §1344
    pub fn open_area(&self, p: i32) -> i32 {
        self.info(p + 2)
    }
    /// String number of file area for `open_name`.
    ///
    /// §1344
    pub fn set_open_area(&mut self, p: i32, v: i32) {
        self.set_info(p + 2, v);
    }
    /// String number of file extension for `open_name`.
    ///
    /// §1344
    pub fn open_ext(&self, p: i32) -> i32 {
        self.link(p + 2)
    }
    /// String number of file extension for `open_name`.
    ///
    /// §1344
    pub fn set_open_ext(&mut self, p: i32, v: i32) {
        self.set_link(p + 2, v);
    }
    /// Each new type of node that appears in our data structure must be capable
    /// of being displayed, copied, destroyed, and so on. The routines that we
    /// need for write-oriented whatsits are somewhat like those for mark nodes;
    /// other extensions might, of course, involve more subtlety here.
    ///
    /// §1358
    pub fn print_write_whatsit(&mut self, mut s: i32, mut p: i32) {
        self.print_esc(s);
        if self.write_stream(p) < 16 {
            self.print_int(self.write_stream(p));
        } else if self.write_stream(p) == 16 {
            self.print_char(42);
        } else {
            self.print_char(45);
        };
    }
    /// After all this preliminary shuffling, we come finally to the routines
    /// that actually send out the requested data. Let’s do `\special` first
    /// (it’s easier).
    ///
    /// §1371
    pub fn special_out(&mut self, mut p: i32) {
        let mut old_setting: i32 = 0;
        let mut k: i32 = 0;
        if self.cur_h != self.dvi_h {
            self.movement(self.cur_h - self.dvi_h, RIGHT1);
            self.dvi_h = self.cur_h;
        }
        if self.cur_v != self.dvi_v {
            self.movement(self.cur_v - self.dvi_v, DOWN1);
            self.dvi_v = self.cur_v;
        }
        old_setting = self.selector;
        self.selector = NEW_STRING;
        self.show_token_list(
            self.link(self.write_tokens(p)),
            0,
            POOL_SIZE - self.pool_ptr,
        );
        self.selector = old_setting;
        if self.pool_ptr + 1 > POOL_SIZE {
            self.overflow(257, POOL_SIZE - self.init_pool_ptr);
        }
        if self.cur_length() < 256 {
            self.dvi_buf[self.dvi_ptr as usize] = XXX1 as u8;
            self.dvi_ptr += 1;
            if self.dvi_ptr == self.dvi_limit {
                self.dvi_swap();
            }
            self.dvi_buf[self.dvi_ptr as usize] = self.cur_length() as u8;
            self.dvi_ptr += 1;
            if self.dvi_ptr == self.dvi_limit {
                self.dvi_swap();
            }
        } else {
            self.dvi_buf[self.dvi_ptr as usize] = XXX4 as u8;
            self.dvi_ptr += 1;
            if self.dvi_ptr == self.dvi_limit {
                self.dvi_swap();
            }
            self.dvi_four(self.cur_length());
        };
        for i0 in self.str_start[self.str_ptr as usize]..=self.pool_ptr - 1 {
            k = i0;
            self.dvi_buf[self.dvi_ptr as usize] = self.str_pool[k as usize] as i32
                as u8;
            self.dvi_ptr += 1;
            if self.dvi_ptr == self.dvi_limit {
                self.dvi_swap();
            }
        }
        self.pool_ptr = self.str_start[self.str_ptr as usize];
    }
    /// §1373
    pub fn write_out(&mut self, mut p: i32) {
        let mut old_setting: i32 = 0;
        let mut old_mode: i32 = 0;
        let mut j: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        q = self.get_avail();
        self.set_info(q, 637);
        r = self.get_avail();
        self.set_link(q, r);
        self.set_info(r, 619617);
        self.begin_token_list(q, INSERTED);
        self.begin_token_list(self.write_tokens(p), WRITE_TEXT);
        q = self.get_avail();
        self.set_info(q, 379);
        self.begin_token_list(q, INSERTED);
        old_mode = self.mode();
        self.set_mode(0);
        self.cur_cs = self.write_loc;
        q = self.scan_toks(false, true);
        self.get_token();
        if self.cur_tok != 619617 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(262);
            self.print(1299);
            self.help_ptr = 2;
            self.help_line[1] = 1300;
            self.help_line[0] = 1014;
            self.error();
            loop {
                self.get_token();
                if self.cur_tok == 619617 {
                    break;
                }
            };
        }
        self.set_mode(old_mode);
        self.end_token_list();
        old_setting = self.selector;
        j = self.write_stream(p);
        if self.write_open[j as usize] {
            self.selector = j;
        } else {
            if j == 17 && self.selector == TERM_AND_LOG {
                self.selector = LOG_ONLY;
            }
            self.print_nl(337);
        };
        self.token_show(self.def_ref);
        self.print_ln();
        self.flush_list(self.def_ref);
        self.selector = old_setting;
    }
    /// The `out_what` procedure takes care of outputting whatsit nodes for
    /// `vlist_out` and `hlist_out`.
    ///
    /// §1376
    pub fn out_what(&mut self, mut p: i32) {
        let mut j: i32 = 0;
        match self.subtype(p) {
            OPEN_NODE | WRITE_NODE | CLOSE_NODE => {
                if !self.doing_leaders {
                    j = self.write_stream(p);
                    if self.subtype(p) == WRITE_NODE {
                        self.write_out(p);
                    } else {
                        if self.write_open[j as usize] {
                            let mut t0 = take(&mut self.write_file[j as usize]);
                            let r1 = self.a_close(&mut t0);
                            self.write_file[j as usize] = t0;
                            r1;
                        }
                        if self.subtype(p) == CLOSE_NODE {
                            self.write_open[j as usize] = false;
                        } else if j < 16 {
                            self.cur_name = self.open_name(p);
                            self.cur_area = self.open_area(p);
                            self.cur_ext = self.open_ext(p);
                            if self.cur_ext == 337 {
                                self.cur_ext = 790;
                            }
                            self.pack_file_name(
                                self.cur_name,
                                self.cur_area,
                                self.cur_ext,
                            );
                            while !{
                                let mut t2 = take(&mut self.write_file[j as usize]);
                                let r3 = self.a_open_out(&mut t2);
                                self.write_file[j as usize] = t2;
                                r3
                            } {
                                self.prompt_file_name(1302, 790);
                            }
                            self.write_open[j as usize] = true;
                        }
                    };
                }
            }
            SPECIAL_NODE => {
                self.special_out(p);
            }
            LANGUAGE_NODE => {}
            _ => {
                self.confusion(1301);
            }
        };
    }
    /// Here is a subroutine that creates a whatsit node having a given `subtype`
    /// and a given number of words. It initializes only the first word of the whatsit,
    /// and appends it to the current list.
    ///
    /// §1352
    pub fn new_whatsit(&mut self, mut s: i32, mut w: i32) {
        let mut p: i32 = 0;
        p = self.get_node(w);
        self.set_type(p, WHATSIT_NODE);
        self.set_subtype(p, s);
        self.set_link(self.tail(), p);
        self.set_tail(p);
    }
    /// The next subroutine uses `cur_chr` to decide what sort of whatsit is
    /// involved, and also inserts a `write_stream` number.
    ///
    /// §1353
    pub fn new_write_whatsit(&mut self, mut w: i32) {
        self.new_whatsit(self.cur_chr, w);
        if w != WRITE_NODE_SIZE {
            self.scan_four_bit_int();
        } else {
            self.scan_int();
            if self.cur_val < 0 {
                self.cur_val = 17;
            } else if self.cur_val > 15 {
                self.cur_val = 16;
            }
        };
        self.set_write_stream(self.tail(), self.cur_val);
    }
    /// §1351
    pub fn do_extension(&mut self) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        match self.cur_chr {
            OPEN_NODE => {
                self.new_write_whatsit(OPEN_NODE_SIZE);
                self.scan_optional_equals();
                self.scan_file_name();
                self.set_open_name(self.tail(), self.cur_name);
                self.set_open_area(self.tail(), self.cur_area);
                self.set_open_ext(self.tail(), self.cur_ext);
            }
            WRITE_NODE => {
                k = self.cur_cs;
                self.new_write_whatsit(WRITE_NODE_SIZE);
                self.cur_cs = k;
                p = self.scan_toks(false, false);
                self.set_write_tokens(self.tail(), self.def_ref);
            }
            CLOSE_NODE => {
                self.new_write_whatsit(WRITE_NODE_SIZE);
                self.set_write_tokens(self.tail(), 0);
            }
            SPECIAL_NODE => {
                self.new_whatsit(SPECIAL_NODE, WRITE_NODE_SIZE);
                self.set_write_stream(self.tail(), 0);
                p = self.scan_toks(false, true);
                self.set_write_tokens(self.tail(), self.def_ref);
            }
            IMMEDIATE_CODE => {
                self.get_x_token();
                if self.cur_cmd == EXTENSION && self.cur_chr <= CLOSE_NODE {
                    p = self.tail();
                    self.do_extension();
                    self.out_what(self.tail());
                    self.flush_node_list(self.tail());
                    self.set_tail(p);
                    self.set_link(p, 0);
                } else {
                    self.back_input();
                };
            }
            SET_LANGUAGE_CODE => {
                if (self.mode()).abs() != HMODE {
                    self.report_illegal_case();
                } else {
                    self.new_whatsit(LANGUAGE_NODE, SMALL_NODE_SIZE);
                    self.scan_int();
                    if self.cur_val <= 0 {
                        self.set_clang(0);
                    } else if self.cur_val > 255 {
                        self.set_clang(0);
                    } else {
                        self.set_clang(self.cur_val);
                    };
                    self.set_what_lang(self.tail(), self.clang());
                    let t0 = self.norm_min(self.left_hyphen_min());
                    self.set_what_lhm(self.tail(), t0);
                    let t1 = self.norm_min(self.right_hyphen_min());
                    self.set_what_rhm(self.tail(), t1);
                };
            }
            _ => {
                self.confusion(1293);
            }
        };
    }
    /// The `\language` extension is somewhat different.
    /// We need a subroutine that comes into play when a character of
    /// a non-`clang` language is being appended to the current paragraph.
    ///
    /// §1379
    pub fn fix_language(&mut self) {
        let mut l: i32 = 0;
        if self.language() <= 0 {
            l = 0;
        } else if self.language() > 255 {
            l = 0;
        } else {
            l = self.language();
        };
        if l != self.clang() {
            self.new_whatsit(LANGUAGE_NODE, SMALL_NODE_SIZE);
            self.set_what_lang(self.tail(), l);
            self.set_clang(l);
            let t0 = self.norm_min(self.left_hyphen_min());
            self.set_what_lhm(self.tail(), t0);
            let t1 = self.norm_min(self.right_hyphen_min());
            self.set_what_rhm(self.tail(), t1);
        }
    }
}
