//! Part 27: Building token lists
//!
//! # §471
//!
//! The primitives `\number`, `\romannumeral`, `\string`, `\meaning`,
//! `\fontname`, and `\jobname` are defined as follows.
//!
//! # §481
//!
//! Here we insert an entire token list created by `the_toks` without
//! expanding it further.
//!
//! # §483
//!
//! Another way to create a token list is via the `\read` command. The
//! sixteen files potentially usable for reading appear in the following
//! global variables. The value of `read_open[n]` will be `closed` if
//! stream number `n` has not been opened or if it has been fully read;
//! `just_open` if an `\openin` but not a `\read` has been done;
//! and `normal` if it is open and ready to read the next line.
//!
//! # §487
//!
//! Here we input on-line into the `buffer` array, prompting the user explicitly
//! if `n>=0`.  The value of `n` is set negative so that additional prompts
//! will not be given in the case of multi-line input.
//!
//! # §488
//!
//! The first line of a file must be treated specially, since `input_ln`
//! must be told not to start with `get`.
//!
//! # §489
//!
//! An empty line is appended at the end of a `read_file`.
use super::*;
/// Not open, or at end of file.
///
/// §483
pub const CLOSED: i32 = 2;
/// Command code for `\fontname`.
///
/// §471
pub const FONT_NAME_CODE: i32 = 4;
/// Command code for `\jobname`.
///
/// §471
pub const JOB_NAME_CODE: i32 = 5;
/// Newly opened, first line not yet read.
///
/// §483
pub const JUST_OPEN: i32 = 1;
/// Command code for `\meaning`.
///
/// §471
pub const MEANING_CODE: i32 = 3;
/// Command code for `\number`.
///
/// §471
pub const NUMBER_CODE: i32 = 0;
/// Command code for `\romannumeral`.
///
/// §471
pub const ROMAN_NUMERAL_CODE: i32 = 1;
/// Command code for `\string`.
///
/// §471
pub const STRING_CODE: i32 = 2;
impl Tex {
    /// Converts `str_pool[b..pool_ptr-1]` to a token list.
    ///
    /// The token lists for macros and for other things like `\mark` and `\output`
    /// and `\write` are produced by a procedure called `scan_toks`.
    ///
    /// Before we get into the details of `scan_toks`, let’s consider a much
    /// simpler task, that of converting the current string into a token list.
    /// The `str_toks` function does this; it classifies spaces as type `spacer`
    /// and everything else as type `other_char`.
    ///
    /// The token list created by `str_toks` begins at `link(temp_head)` and ends
    /// at the value `p` that is returned. (If `p=temp_head`, the list is empty.)
    ///
    /// §467
    pub fn str_toks(&mut self, mut b: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut t: i32 = 0;
        let mut k: i32 = 0;
        if self.pool_ptr + 1 > POOL_SIZE {
            self.overflow(257, POOL_SIZE - self.init_pool_ptr);
        }
        p = 4999996;
        self.set_link(p, 0);
        k = b;
        while k < self.pool_ptr {
            t = self.str_pool[k as usize] as i32;
            if t == 32 {
                t = SPACE_TOKEN;
            } else {
                t = OTHER_TOKEN + t;
            };
            q = self.avail;
            if q == 0 {
                q = self.get_avail();
            } else {
                self.avail = self.link(q);
                self.set_link(q, 0);
                self.dyn_used += 1;
            };
            self.set_link(p, q);
            self.set_info(q, t);
            p = q;
            k += 1;
        }
        self.pool_ptr = b;
        ret = p;
        ret
    }
    /// The main reason for wanting `str_toks` is the next function,
    /// `the_toks`, which has similar input/output characteristics.
    ///
    /// This procedure is supposed to scan something like ‘`\skip\count12`’,
    /// i.e., whatever can follow ‘`\the`’, and it constructs a token list
    /// containing something like ‘`-3.0pt minus 0.5fill`’.
    ///
    /// §468
    pub fn the_toks(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut old_setting: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut b: i32 = 0;
        self.get_x_token();
        self.scan_something_internal(TOK_VAL, false);
        if self.cur_val_level >= IDENT_VAL {
            p = 4999996;
            self.set_link(p, 0);
            if self.cur_val_level == IDENT_VAL {
                q = self.get_avail();
                self.set_link(p, q);
                self.set_info(q, 4095 + self.cur_val);
                p = q;
            } else if self.cur_val != 0 {
                r = self.link(self.cur_val);
                while r != 0 {
                    q = self.avail;
                    if q == 0 {
                        q = self.get_avail();
                    } else {
                        self.avail = self.link(q);
                        self.set_link(q, 0);
                        self.dyn_used += 1;
                    };
                    self.set_link(p, q);
                    self.set_info(q, self.info(r));
                    p = q;
                    r = self.link(r);
                }
            }
            ret = p;
        } else {
            old_setting = self.selector;
            self.selector = NEW_STRING;
            b = self.pool_ptr;
            match self.cur_val_level {
                INT_VAL => {
                    self.print_int(self.cur_val);
                }
                DIMEN_VAL => {
                    self.print_scaled(self.cur_val);
                    self.print(396);
                }
                GLUE_VAL => {
                    self.print_spec(self.cur_val, 396);
                    self.delete_glue_ref(self.cur_val);
                }
                MU_VAL => {
                    self.print_spec(self.cur_val, 336);
                    self.delete_glue_ref(self.cur_val);
                }
                _ => {}
            };
            self.selector = old_setting;
            ret = self.str_toks(b);
        };
        ret
    }
    /// Here’s part of the `expand` subroutine that we are now ready to complete:
    ///
    /// §470
    pub fn ins_the_toks(&mut self) {
        let t0 = self.the_toks();
        self.set_link(4999987, t0);
        self.begin_token_list(self.link(4999996), INSERTED);
    }
    /// The procedure `conv_toks` uses `str_toks` to insert the token list
    /// for `convert` functions into the scanner; ‘`\outer`’ control sequences
    /// are allowed to follow ‘`\string`’ and ‘`\meaning`’.
    ///
    /// §473
    pub fn conv_toks(&mut self) {
        let mut old_setting: i32 = 0;
        let mut c: i32 = 0;
        let mut save_scanner_status: i32 = 0;
        let mut b: i32 = 0;
        c = self.cur_chr;
        match c {
            NUMBER_CODE | ROMAN_NUMERAL_CODE => {
                self.scan_int();
            }
            STRING_CODE | MEANING_CODE => {
                save_scanner_status = self.scanner_status;
                self.scanner_status = NORMAL;
                self.get_token();
                self.scanner_status = save_scanner_status;
            }
            FONT_NAME_CODE => {
                self.scan_font_ident();
            }
            JOB_NAME_CODE => {
                if self.job_name == 0 {
                    self.open_log_file();
                }
            }
            _ => {}
        };
        old_setting = self.selector;
        self.selector = NEW_STRING;
        b = self.pool_ptr;
        match c {
            NUMBER_CODE => {
                self.print_int(self.cur_val);
            }
            ROMAN_NUMERAL_CODE => {
                self.print_roman_int(self.cur_val);
            }
            STRING_CODE => {
                if self.cur_cs != 0 {
                    self.sprint_cs(self.cur_cs);
                } else {
                    self.print_char(self.cur_chr);
                };
            }
            MEANING_CODE => {
                self.print_meaning();
            }
            FONT_NAME_CODE => {
                self.print(self.font_name[self.cur_val as usize]);
                if self.font_size[self.cur_val as usize]
                    != self.font_dsize[self.cur_val as usize]
                {
                    self.print(740);
                    self.print_scaled(self.font_size[self.cur_val as usize]);
                    self.print(396);
                }
            }
            JOB_NAME_CODE => {
                self.print(self.job_name);
            }
            _ => {}
        };
        self.selector = old_setting;
        let t0 = self.str_toks(b);
        self.set_link(4999987, t0);
        self.begin_token_list(self.link(4999996), INSERTED);
    }
    /// Now we can’t postpone the difficulties any longer; we must bravely tackle
    /// `scan_toks`. This function returns a pointer to the tail of a new token
    /// list, and it also makes `def_ref` point to the reference count at the
    /// head of that list.
    ///
    /// There are two boolean parameters, `macro_def` and `xpand`. If `macro_def`
    /// is true, the goal is to create the token list for a macro definition;
    /// otherwise the goal is to create the token list for some other TeX primitive: `\mark`, `\output`, `\everypar`, `\lowercase`,
    /// `\uppercase`, `\message`, `\errmessage`, `\write`, or
    /// `\special`. In the latter cases a left brace must be scanned next; this
    /// left brace will not be part of the token list, nor will the matching right
    /// brace that comes at the end. If `xpand` is false, the token list will
    /// simply be copied from the input using `get_token`. Otherwise all expandable
    /// tokens will be expanded until unexpandable tokens are left, except that
    /// the results of expanding ‘`\the`’ are not expanded further.
    /// If both `macro_def` and `xpand` are true, the expansion applies
    /// only to the macro body (i.e., to the material following the first
    /// `left_brace` character).
    ///
    /// The value of `cur_cs` when `scan_toks` begins should be the `eqtb`
    /// address of the control sequence to display in “runaway” error
    /// messages.
    ///
    /// §476
    pub fn scan_toks(&mut self, mut macro_def: bool, mut xpand: bool) -> i32 {
        let mut ret: i32 = 0;
        let mut t: i32 = 0;
        let mut s: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut unbalance: i32 = 0;
        let mut hash_brace: i32 = 0;
        'l40: {
            if macro_def {
                self.scanner_status = DEFINING;
            } else {
                self.scanner_status = ABSORBING;
            };
            self.warning_index = self.cur_cs;
            self.def_ref = self.get_avail();
            self.set_token_ref_count(self.def_ref, 0);
            p = self.def_ref;
            hash_brace = 0;
            t = ZERO_TOKEN;
            if macro_def {
                'l30: {
                    'l31: loop {
                        'l22_loop: loop {
                            self.get_token();
                            if self.cur_tok < RIGHT_BRACE_LIMIT {
                                break 'l31;
                            }
                            if self.cur_cmd == MAC_PARAM {
                                s = MATCH_TOKEN + self.cur_chr;
                                self.get_token();
                                if self.cur_tok < LEFT_BRACE_LIMIT {
                                    hash_brace = self.cur_tok;
                                    q = self.get_avail();
                                    self.set_link(p, q);
                                    self.set_info(q, self.cur_tok);
                                    p = q;
                                    q = self.get_avail();
                                    self.set_link(p, q);
                                    self.set_info(q, END_MATCH_TOKEN);
                                    p = q;
                                    break 'l30;
                                }
                                if t == 3129 {
                                    if self.interaction == ERROR_STOP_MODE {}
                                    self.print_nl(262);
                                    self.print(743);
                                    self.help_ptr = 2;
                                    self.help_line[1] = 744;
                                    self.help_line[0] = 745;
                                    self.error();
                                    continue 'l22_loop;
                                } else {
                                    t += 1;
                                    if self.cur_tok != t {
                                        if self.interaction == ERROR_STOP_MODE {}
                                        self.print_nl(262);
                                        self.print(746);
                                        self.help_ptr = 2;
                                        self.help_line[1] = 747;
                                        self.help_line[0] = 748;
                                        self.back_error();
                                    }
                                    self.cur_tok = s;
                                };
                            }
                            q = self.get_avail();
                            self.set_link(p, q);
                            self.set_info(q, self.cur_tok);
                            p = q;
                            break 'l22_loop;
                        };
                    };
                    q = self.get_avail();
                    self.set_link(p, q);
                    self.set_info(q, END_MATCH_TOKEN);
                    p = q;
                    if self.cur_cmd == RIGHT_BRACE {
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(262);
                        self.print(656);
                        self.align_state += 1;
                        self.help_ptr = 2;
                        self.help_line[1] = 741;
                        self.help_line[0] = 742;
                        self.error();
                        break 'l40;
                    }
                };
            } else {
                self.scan_left_brace();
            };
            unbalance = 1;
            loop {
                if xpand {
                    'l32: loop {
                        self.get_next();
                        if self.cur_cmd <= MAX_COMMAND {
                            break 'l32;
                        }
                        if self.cur_cmd != THE {
                            self.expand();
                        } else {
                            q = self.the_toks();
                            if self.link(4999996) != 0 {
                                self.set_link(p, self.link(4999996));
                                p = q;
                            }
                        };
                    };
                    self.x_token();
                } else {
                    self.get_token();
                };
                if self.cur_tok < RIGHT_BRACE_LIMIT {
                    if self.cur_cmd < RIGHT_BRACE {
                        unbalance += 1;
                    } else {
                        unbalance -= 1;
                        if unbalance == 0 {
                            break 'l40;
                        }
                    };
                } else if self.cur_cmd == MAC_PARAM {
                    if macro_def {
                        s = self.cur_tok;
                        if xpand {
                            self.get_x_token();
                        } else {
                            self.get_token();
                        };
                        if self.cur_cmd != MAC_PARAM {
                            if self.cur_tok <= ZERO_TOKEN || self.cur_tok > t {
                                if self.interaction == ERROR_STOP_MODE {}
                                self.print_nl(262);
                                self.print(749);
                                self.sprint_cs(self.warning_index);
                                self.help_ptr = 3;
                                self.help_line[2] = 750;
                                self.help_line[1] = 751;
                                self.help_line[0] = 752;
                                self.back_error();
                                self.cur_tok = s;
                            } else {
                                self.cur_tok = 1232 + self.cur_chr;
                            };
                        }
                    }
                }
                q = self.get_avail();
                self.set_link(p, q);
                self.set_info(q, self.cur_tok);
                p = q;
            };
        };
        self.scanner_status = NORMAL;
        if hash_brace != 0 {
            q = self.get_avail();
            self.set_link(p, q);
            self.set_info(q, hash_brace);
            p = q;
        }
        ret = p;
        ret
    }
    /// The `read_toks` procedure constructs a token list like that for any
    /// macro definition, and makes `cur_val` point to it. Parameter `r` points
    /// to the control sequence that will receive this token list.
    ///
    /// §485
    pub fn read_toks(&mut self, mut n: i32, mut r: i32) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut s: i32 = 0;
        let mut m: i32 = 0;
        self.scanner_status = DEFINING;
        self.warning_index = r;
        self.def_ref = self.get_avail();
        self.set_token_ref_count(self.def_ref, 0);
        p = self.def_ref;
        q = self.get_avail();
        self.set_link(p, q);
        self.set_info(q, END_MATCH_TOKEN);
        p = q;
        if n < 0 || n > 15 {
            m = 16;
        } else {
            m = n;
        };
        s = self.align_state;
        self.align_state = 1000000;
        loop {
            self.begin_file_reading();
            self.set_name(m + 1);
            if self.read_open[m as usize] as i32 == CLOSED {
                if self.interaction > NONSTOP_MODE {
                    if n < 0 {
                        self.print(337);
                        self.term_input();
                    } else {
                        self.print_ln();
                        self.sprint_cs(r);
                        self.print(61);
                        self.term_input();
                        n = -1;
                    };
                } else {
                    self.fatal_error(753);
                };
            } else if self.read_open[m as usize] as i32 == JUST_OPEN {
                if {
                    let mut t0 = take(&mut self.read_file[m as usize]);
                    let r1 = self.input_ln(&mut t0, false);
                    self.read_file[m as usize] = t0;
                    r1
                } {
                    self.read_open[m as usize] = NORMAL as u8;
                } else {
                    let mut t2 = take(&mut self.read_file[m as usize]);
                    let r3 = self.a_close(&mut t2);
                    self.read_file[m as usize] = t2;
                    r3;
                    self.read_open[m as usize] = CLOSED as u8;
                };
            } else if !{
                let mut t4 = take(&mut self.read_file[m as usize]);
                let r5 = self.input_ln(&mut t4, true);
                self.read_file[m as usize] = t4;
                r5
            } {
                let mut t6 = take(&mut self.read_file[m as usize]);
                let r7 = self.a_close(&mut t6);
                self.read_file[m as usize] = t6;
                r7;
                self.read_open[m as usize] = CLOSED as u8;
                if self.align_state != 1000000 {
                    self.runaway();
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(262);
                    self.print(754);
                    self.print_esc(533);
                    self.help_ptr = 1;
                    self.help_line[0] = 755;
                    self.align_state = 1000000;
                    self.set_limit(0);
                    self.error();
                }
            }
            self.set_limit(self.last);
            if self.end_line_char() < 0 || self.end_line_char() > 255 {
                self.set_limit(self.limit() - 1);
            } else {
                self.buffer[self.limit() as usize] = self.end_line_char() as u8;
            };
            self.first = self.limit() + 1;
            self.set_loc(self.start());
            self.set_state(NEW_LINE);
            'l30: loop {
                self.get_token();
                if self.cur_tok == 0 {
                    break 'l30;
                }
                if self.align_state < 1000000 {
                    loop {
                        self.get_token();
                        if self.cur_tok == 0 {
                            break;
                        }
                    };
                    self.align_state = 1000000;
                    break 'l30;
                }
                q = self.get_avail();
                self.set_link(p, q);
                self.set_info(q, self.cur_tok);
                p = q;
            };
            self.end_file_reading();
            if self.align_state == 1000000 {
                break;
            }
        };
        self.cur_val = self.def_ref;
        self.scanner_status = NORMAL;
        self.align_state = s;
    }
}
