//! Part 12: Introduction to the input phase
//!
//! # §123
//!
//! We have now seen that `TANGLE` will be able to output the full
//! Pascal program, if we can only get that program into the byte memory in
//! the proper format. The input process is something like the output process
//! in reverse, since we compress the text as we read it in and we expand it
//! as we write it out.
//!
//! There are three main input routines. The most interesting is the one that gets
//! the next token of a Pascal text; the other two are used to scan rapidly past
//! TeX text in the `WEB` source code. One of the latter routines will jump to
//! the next token that starts with ‘`@`’, and the other skips to the end
//! of a Pascal comment.
//!
//! # §124
//!
//! But first we need to consider the low-level routine `get_line`
//! that takes care of merging `change_file` into `web_file`. The `get_line`
//! procedure also updates the line numbers for error messages.
//!
//! # §125
//!
//! As we change `changing` from `true` to `false` and back again, we must
//! remember to swap the values of `line` and `other_line` so that the `err_print`
//! routine will be sure to report the correct line number.
//!
//! # §126
//!
//! When `changing` is `false`, the next line of `change_file` is kept in
//! `change_buffer[0..change_limit]`, for purposes of comparison with the next
//! line of `web_file`. After the change file has been completely input, we
//! set `change_limit:=0`, so that no further matches will be made.
//!
//! # §129
//!
//! While looking for a line that begins with `@x` in the change file,
//! we allow lines that begin with `@`, as long as they don’t begin with
//! `@y` or `@z` (which would probably indicate that the change file is
//! fouled up).
//!
//! # §130
//!
//! Here we are looking at lines following the `@x`.
//!
//! # §138
//!
//! At the end of the program, we will tell the user if the change file
//! had a line that didn’t match any relevant line in `web_file`.
use super::*;
/// Control code for ‘`@p`’.
///
/// §139
pub const BEGIN_PASCAL: i32 = 134;
/// Control code for ‘`@t`’, ‘`@^`’, etc.
///
/// §139
pub const CONTROL_TEXT: i32 = 131;
/// Control code for ‘`@d`’.
///
/// §139
pub const DEFINITION: i32 = 133;
/// Control code for ‘`@f`’.
///
/// §139
pub const FORMAT: i32 = 132;
/// Control code of no interest to `TANGLE`.
///
/// §139
pub const IGNORE: i32 = 0;
/// Control code for ‘`@<`’.
///
/// §139
pub const MODULE_NAME: i32 = 135;
/// Control code for ‘`@`’ and ‘`@*`’.
///
/// §139
pub const NEW_MODULE: i32 = 136;
impl Tangle {
    /// Here’s a simple function that checks if the two buffers are different.
    ///
    /// §127
    pub fn lines_dont_match(&mut self) -> bool {
        let mut ret: bool = false;
        let mut k: i32 = 0;
        ret = true;
        if self.change_limit != self.limit {
            return ret;
        }
        if self.limit > 0 {
            for i0 in 0..=self.limit - 1 {
                k = i0;
                if self.change_buffer[k as usize] as i32
                    != self.buffer[k as usize] as i32
                {
                    return ret;
                }
            }
        }
        ret = false;
        ret
    }
    /// Procedure `prime_the_change_buffer` sets `change_buffer` in preparation
    /// for the next matching operation. Since blank lines in the change file are
    /// not used for matching, we have `(change_limit=0)and not changing` if and
    /// only if the change file is exhausted. This procedure is called only
    /// when `changing` is true; hence error messages will be reported correctly.
    ///
    /// §128
    pub fn prime_the_change_buffer(&mut self) {
        let mut k: i32 = 0;
        self.change_limit = 0;
        'l30: loop {
            'l22: {
                self.line += 1;
                if !{
                    let mut t3 = take(&mut self.change_file);
                    let r4 = self.input_ln(&mut t3);
                    self.change_file = t3;
                    r4
                } {
                    return;
                }
                if self.limit < 2 {
                    break 'l22;
                }
                if self.buffer[0] as i32 != 64 {
                    break 'l22;
                }
                if self.buffer[1] as i32 >= 88 && self.buffer[1] as i32 <= 90 {
                    self.buffer[1] = (self.buffer[1] as i32 + 32) as u8;
                }
                if self.buffer[1] as i32 == 120 {
                    break 'l30;
                }
                if self.buffer[1] as i32 == 121 || self.buffer[1] as i32 == 122 {
                    self.loc = 2;
                    self.term_out.write_ln();
                    self.term_out.write_text(b"! Where is the matching @x?");
                    self.error();
                }
            };
        };
        loop {
            self.line += 1;
            if !{
                let mut t0 = take(&mut self.change_file);
                let r1 = self.input_ln(&mut t0);
                self.change_file = t0;
                r1
            } {
                self.term_out.write_ln();
                self.term_out.write_text(b"! Change file ended after @x");
                self.error();
                return;
            }
            if self.limit > 0 {
                break;
            }
        };
        self.change_limit = self.limit;
        if self.limit > 0 {
            for i2 in 0..=self.limit - 1 {
                k = i2;
                self.change_buffer[k as usize] = self.buffer[k as usize] as i32
                    as u8;
            }
        }
    }
    /// Switches to `change_file` if the buffers match.
    ///
    /// The following procedure is used to see if the next change entry should
    /// go into effect; it is called only when `changing` is false.
    /// The idea is to test whether or not the current
    /// contents of `buffer` matches the current contents of `change_buffer`.
    /// If not, there’s nothing more to do; but if so, a change is called for:
    /// All of the text down to the `@y` is supposed to match. An error
    /// message is issued if any discrepancy is found. Then the procedure
    /// prepares to read the next line from `change_file`.
    ///
    /// §132
    pub fn check_change(&mut self) {
        let mut n: i32 = 0;
        let mut k: i32 = 0;
        if self.lines_dont_match() {
            return;
        }
        n = 0;
        loop {
            self.changing = !self.changing;
            self.temp_line = self.other_line;
            self.other_line = self.line;
            self.line = self.temp_line;
            self.line += 1;
            if !{
                let mut t0 = take(&mut self.change_file);
                let r1 = self.input_ln(&mut t0);
                self.change_file = t0;
                r1
            } {
                self.term_out.write_ln();
                self.term_out.write_text(b"! Change file ended before @y");
                self.error();
                self.change_limit = 0;
                self.changing = !self.changing;
                self.temp_line = self.other_line;
                self.other_line = self.line;
                self.line = self.temp_line;
                return;
            }
            if self.limit > 1 {
                if self.buffer[0] as i32 == 64 {
                    if self.buffer[1] as i32 >= 88 && self.buffer[1] as i32 <= 90 {
                        self.buffer[1] = (self.buffer[1] as i32 + 32) as u8;
                    }
                    if self.buffer[1] as i32 == 120 || self.buffer[1] as i32 == 122 {
                        self.loc = 2;
                        self.term_out.write_ln();
                        self.term_out.write_text(b"! Where is the matching @y?");
                        self.error();
                    } else if self.buffer[1] as i32 == 121 {
                        if n > 0 {
                            self.loc = 2;
                            self.term_out.write_ln();
                            self.term_out.write_text(b"! Hmm... ");
                            self.term_out.write_int(n, 1);
                            self.term_out
                                .write_text(b" of the preceding lines failed to match");
                            self.error();
                        }
                        return;
                    }
                }
            }
            self.change_limit = self.limit;
            if self.limit > 0 {
                for i2 in 0..=self.limit - 1 {
                    k = i2;
                    self.change_buffer[k as usize] = self.buffer[k as usize] as i32
                        as u8;
                }
            }
            self.changing = !self.changing;
            self.temp_line = self.other_line;
            self.other_line = self.line;
            self.line = self.temp_line;
            self.line += 1;
            if !{
                let mut t3 = take(&mut self.web_file);
                let r4 = self.input_ln(&mut t3);
                self.web_file = t3;
                r4
            } {
                self.term_out.write_ln();
                self.term_out.write_text(b"! WEB file ended during a change");
                self.error();
                self.input_has_ended = true;
                return;
            }
            if self.lines_dont_match() {
                n += 1;
            }
        };
    }
    /// Inputs the next line.
    ///
    /// The `get_line` procedure is called when `loc>limit`; it puts the next
    /// line of merged input into the buffer and updates the other variables
    /// appropriately. A space is placed at the right end of the line.
    ///
    /// §135
    pub fn get_line(&mut self) {
        'l20_loop: loop {
            if self.changing {
                self.line += 1;
                if !{
                    let mut t0 = take(&mut self.change_file);
                    let r1 = self.input_ln(&mut t0);
                    self.change_file = t0;
                    r1
                } {
                    self.term_out.write_ln();
                    self.term_out.write_text(b"! Change file ended without @z");
                    self.error();
                    self.buffer[0] = 64;
                    self.buffer[1] = 122;
                    self.limit = 2;
                }
                if self.limit > 1 {
                    if self.buffer[0] as i32 == 64 {
                        if self.buffer[1] as i32 >= 88 && self.buffer[1] as i32 <= 90
                        {
                            self.buffer[1] = (self.buffer[1] as i32 + 32) as u8;
                        }
                        if self.buffer[1] as i32 == 120
                            || self.buffer[1] as i32 == 121
                        {
                            self.loc = 2;
                            self.term_out.write_ln();
                            self.term_out.write_text(b"! Where is the matching @z?");
                            self.error();
                        } else if self.buffer[1] as i32 == 122 {
                            self.prime_the_change_buffer();
                            self.changing = !self.changing;
                            self.temp_line = self.other_line;
                            self.other_line = self.line;
                            self.line = self.temp_line;
                        }
                    }
                }
            }
            if !self.changing {
                self.line += 1;
                if !{
                    let mut t2 = take(&mut self.web_file);
                    let r3 = self.input_ln(&mut t2);
                    self.web_file = t2;
                    r3
                } {
                    self.input_has_ended = true;
                } else if self.change_limit > 0 {
                    self.check_change();
                }
                if self.changing {
                    continue 'l20_loop;
                }
            }
            self.loc = 0;
            self.buffer[self.limit as usize] = 32;
            break 'l20_loop;
        };
    }
    /// Convert `c` after `@`.
    ///
    /// Important milestones are reached during the input phase when certain
    /// control codes are sensed.
    ///
    /// Control codes in `WEB` begin with ‘`@`’, and the next character
    /// identifies the code. Some of these are of interest only to `WEAVE`,
    /// so `TANGLE` ignores them; the others are converted by `TANGLE` into
    /// internal code numbers by the `control_code` function below. The ordering
    /// of these internal code numbers has been chosen to simplify the program logic;
    /// larger numbers are given to the control codes that denote more significant
    /// milestones.
    ///
    /// §139
    pub fn control_code(&mut self, mut c: i32) -> i32 {
        let mut ret: i32 = 0;
        match c {
            64 => {
                ret = 64;
            }
            39 => {
                ret = OCTAL;
            }
            34 => {
                ret = HEX;
            }
            36 => {
                ret = CHECK_SUM;
            }
            32 | TAB_MARK => {
                ret = NEW_MODULE;
            }
            42 => {
                self.term_out.write_char(b'*');
                self.term_out.write_int(self.module_count + 1, 1);
                self.term_out.flush();
                ret = NEW_MODULE;
            }
            68 | 100 => {
                ret = DEFINITION;
            }
            70 | 102 => {
                ret = FORMAT;
            }
            123 => {
                ret = BEGIN_COMMENT;
            }
            125 => {
                ret = END_COMMENT;
            }
            80 | 112 => {
                ret = BEGIN_PASCAL;
            }
            84 | 116 | 94 | 46 | 58 => {
                ret = CONTROL_TEXT;
            }
            38 => {
                ret = JOIN;
            }
            60 => {
                ret = MODULE_NAME;
            }
            61 => {
                ret = VERBATIM;
            }
            92 => {
                ret = FORCE_LINE;
            }
            _ => {
                ret = IGNORE;
            }
        };
        ret
    }
    /// Skip to next control code.
    ///
    /// The `skip_ahead` procedure reads through the input at fairly high speed
    /// until finding the next non-ignorable control code, which it returns.
    ///
    /// §140
    pub fn skip_ahead(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut c: i32 = 0;
        'l30: loop {
            if self.loc > self.limit {
                self.get_line();
                if self.input_has_ended {
                    c = NEW_MODULE;
                    break 'l30;
                }
            }
            self.buffer[(self.limit + 1) as usize] = 64;
            while self.buffer[self.loc as usize] as i32 != 64 {
                self.loc += 1;
            }
            if self.loc <= self.limit {
                self.loc += 2;
                c = self.control_code(self.buffer[(self.loc - 1) as usize] as i32);
                if c != IGNORE || self.buffer[(self.loc - 1) as usize] as i32 == 62 {
                    break 'l30;
                }
            }
        };
        ret = c;
        ret
    }
    /// Skips to next unmatched ‘`}`’.
    ///
    /// The `skip_comment` procedure reads through the input at somewhat high speed
    /// until finding the first unmatched right brace or until coming to the end
    /// of the file. It ignores characters following ‘`\`’ characters, since all
    /// braces that aren’t nested are supposed to be hidden in that way. For
    /// example, consider the process of skipping the first comment below,
    /// where the string containing the right brace has been typed as `` `\.\}' ``
    /// in the `WEB` file.
    ///
    /// §141
    pub fn skip_comment(&mut self) {
        let mut bal: i32 = 0;
        let mut c: i32 = 0;
        bal = 0;
        loop {
            if self.loc > self.limit {
                self.get_line();
                if self.input_has_ended {
                    self.term_out.write_ln();
                    self.term_out.write_text(b"! Input ended in mid-comment");
                    self.error();
                    return;
                }
            }
            c = self.buffer[self.loc as usize] as i32;
            self.loc += 1;
            if c == 64 {
                c = self.buffer[self.loc as usize] as i32;
                if c != 32 && c != TAB_MARK && c != 42 {
                    self.loc += 1;
                } else {
                    self.term_out.write_ln();
                    self.term_out.write_text(b"! Section ended in mid-comment");
                    self.error();
                    self.loc -= 1;
                    return;
                };
            } else if c == 92 && self.buffer[self.loc as usize] as i32 != 64 {
                self.loc += 1;
            } else if c == 123 {
                bal += 1;
            } else if c == 125 {
                if bal == 0 {
                    return;
                }
                bal -= 1;
            }
        };
    }
}
