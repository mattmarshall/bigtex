//! Building token lists.
//!
//! Methods of [`Tex`]:
//!
//! - [`str_toks`](crate::Tex::str_toks): Converts `str_pool[b..pool_ptr-1]` to a token list.
//! - [`the_toks`](crate::Tex::the_toks): The main reason for wanting `str_toks` is the next function, `the_toks`, which has similar input/output characteristics.
//! - [`ins_the_toks`](crate::Tex::ins_the_toks): Here’s part of the `expand` subroutine that we are now ready to complete:
//! - [`conv_toks`](crate::Tex::conv_toks): The procedure `conv_toks` uses `str_toks` to insert the token list for `convert` functions into the scanner; ‘`\outer`’ control sequences are allowed to follow ‘`\string`’ and ‘`\meaning`’.
//! - [`scan_toks`](crate::Tex::scan_toks): Now we can’t postpone the difficulties any longer; we must bravely tackle `scan_toks`.
//! - [`read_toks`](crate::Tex::read_toks): The `read_toks` procedure constructs a token list like that for any macro definition, and makes `cur_val` point to it.
//!
//! # Building token lists
//!
//! Part 27 of the book, §467 to §489.
//!
//! ## §471
//!
//! The primitives `\number`, `\romannumeral`, `\string`, `\meaning`,
//! `\fontname`, and `\jobname` are defined as follows.
//!
//! ## §481
//!
//! Here we insert an entire token list created by [`the_toks`] without
//! expanding it further.
//!
//! ## §483
//!
//! Another way to create a token list is via the `\read` command. The
//! sixteen files potentially usable for reading appear in the following
//! global variables. The value of `read_open[n]` will be [`closed`] if
//! stream number `n` has not been opened or if it has been fully read;
//! [`just_open`] if an `\openin` but not a `\read` has been done;
//! and [`normal`] if it is open and ready to read the next line.
//!
//! ## §487
//!
//! Here we input on-line into the [`buffer`] array, prompting the user explicitly
//! if `n>=0`.  The value of `n` is set negative so that additional prompts
//! will not be given in the case of multi-line input.
//!
//! ## §488
//!
//! The first line of a file must be treated specially, since [`input_ln`]
//! must be told not to start with `get`.
//!
//! ## §489
//!
//! An empty line is appended at the end of a [`read_file`].
//!
//! [`buffer`]: field@crate::input::Input::buffer
//! [`closed`]: crate::input::toks::CLOSED
//! [`input_ln`]: crate::Tex::input_ln
//! [`just_open`]: crate::input::toks::JUST_OPEN
//! [`normal`]: crate::memory::nodes::NORMAL
//! [`read_file`]: field@crate::input::Input::read_file
//! [`the_toks`]: crate::Tex::the_toks

use crate::Tex;
use crate::config::POOL_SIZE;
use crate::strings::{PoolPointer, StrNumber};
use crate::arith::Scaled;
use crate::print::{NEW_STRING, Selector};
use crate::errors::{ERROR_STOP_MODE, Exit, NONSTOP_MODE};
use crate::memory::Pointer;
use crate::memory::nodes::NORMAL;
use crate::memory::tokens::{
    END_MATCH_TOKEN, LEFT_BRACE_LIMIT, MATCH_TOKEN, OTHER_TOKEN, RIGHT_BRACE_LIMIT, SPACE_TOKEN,
};
use crate::commands::{MAC_PARAM, MAX_COMMAND, RIGHT_BRACE, THE};
use crate::input::{ABSORBING, DEFINING, INSERTED, NEW_LINE, ScannerStatus};
use crate::input::files::a_close;
use crate::input::scan::{DIMEN_VAL, GLUE_VAL, IDENT_VAL, INT_VAL, MU_VAL, TOK_VAL, ZERO_TOKEN};
use pascal_rt::take;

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

/// # Building token lists
///
/// See [`input::toks`](crate::input::toks).
impl Tex {
    /// Converts `str_pool[b..pool_ptr-1]` to a token list.
    ///
    /// The token lists for macros and for other things like `\mark` and `\output`
    /// and `\write` are produced by a procedure called [`scan_toks`].
    ///
    /// Before we get into the details of [`scan_toks`], let’s consider a much
    /// simpler task, that of converting the current string into a token list.
    /// The `str_toks` function does this; it classifies spaces as type [`spacer`]
    /// and everything else as type [`other_char`].
    ///
    /// The token list created by `str_toks` begins at [`link(temp_head)`] and ends
    /// at the value `p` that is returned. (If `p=temp_head`, the list is empty.)
    ///
    /// §467
    ///
    /// [`link(temp_head)`]: crate::memory::Memory::link
    /// [`other_char`]: crate::commands::OTHER_CHAR
    /// [`scan_toks`]: crate::Tex::scan_toks
    /// [`spacer`]: crate::commands::SPACER
    pub fn str_toks(&mut self, mut b: PoolPointer) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut t: i32 = 0;
        let mut k: PoolPointer = PoolPointer(0);
        if self.strings.pool_ptr + 1 > POOL_SIZE {
            return Err(
                Exit::Overflow(StrNumber(257), POOL_SIZE - self.strings.init_pool_ptr.0),
            );
        }
        p = Pointer(4999996);
        self.memory.set_link(p, Pointer(0));
        k = b;
        while k < self.strings.pool_ptr {
            t = self.strings.str_pool[k.index()] as i32;
            if t == 32 {
                t = SPACE_TOKEN;
            } else {
                t = OTHER_TOKEN + t;
            };
            q = self.memory.avail;
            if q == 0 {
                q = self.get_avail()?;
            } else {
                self.memory.avail = self.memory.link(q);
                self.memory.set_link(q, Pointer(0));
                self.memory.dyn_used += 1;
            };
            self.memory.set_link(p, q);
            self.memory.set_info(q, t);
            p = q;
            k += 1;
        }
        self.strings.pool_ptr = b;
        ret = p;
        Ok(ret)
    }

    /// The main reason for wanting [`str_toks`] is the next function,
    /// `the_toks`, which has similar input/output characteristics.
    ///
    /// This procedure is supposed to scan something like ‘`\skip\count12`’,
    /// i.e., whatever can follow ‘`\the`’, and it constructs a token list
    /// containing something like ‘`-3.0pt minus 0.5fill`’.
    ///
    /// §468
    ///
    /// [`str_toks`]: crate::Tex::str_toks
    pub fn the_toks(&mut self) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut old_setting: Selector = Selector(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut b: PoolPointer = PoolPointer(0);
        self.get_x_token()?;
        self.scan_something_internal(TOK_VAL, false)?;
        if self.scanner.cur_val_level >= IDENT_VAL {
            p = Pointer(4999996);
            self.memory.set_link(p, Pointer(0));
            if self.scanner.cur_val_level == IDENT_VAL {
                q = self.get_avail()?;
                self.memory.set_link(p, q);
                self.memory.set_info(q, 4095 + self.scanner.cur_val);
                p = q;
            } else if self.scanner.cur_val != 0 {
                r = self.memory.link(Pointer(self.scanner.cur_val));
                while r != 0 {
                    q = self.memory.avail;
                    if q == 0 {
                        q = self.get_avail()?;
                    } else {
                        self.memory.avail = self.memory.link(q);
                        self.memory.set_link(q, Pointer(0));
                        self.memory.dyn_used += 1;
                    };
                    self.memory.set_link(p, q);
                    self.memory.set_info(q, self.memory.info(r));
                    p = q;
                    r = self.memory.link(r);
                }
            }
            ret = p;
        } else {
            old_setting = self.printer.selector;
            self.printer.selector = NEW_STRING;
            b = self.strings.pool_ptr;
            match self.scanner.cur_val_level {
                INT_VAL => {
                    self.printer
                        .print_int(
                            self.scanner.cur_val,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                }
                DIMEN_VAL => {
                    self.equivalents
                        .print_scaled(
                            Scaled(self.scanner.cur_val),
                            &mut self.printer,
                            &mut self.strings,
                        );
                    self.printer.print(396, &mut self.equivalents, &mut self.strings);
                }
                GLUE_VAL => {
                    self.print_spec(self.scanner.cur_val, StrNumber(396));
                    self.memory.delete_glue_ref(Pointer(self.scanner.cur_val));
                }
                MU_VAL => {
                    self.print_spec(self.scanner.cur_val, StrNumber(336));
                    self.memory.delete_glue_ref(Pointer(self.scanner.cur_val));
                }
                _ => {}
            };
            self.printer.selector = old_setting;
            ret = self.str_toks(b)?;
        };
        Ok(ret)
    }

    /// Here’s part of the [`expand`] subroutine that we are now ready to complete:
    ///
    /// §470
    ///
    /// [`expand`]: crate::Tex::expand
    pub fn ins_the_toks(&mut self) -> Result<(), Exit> {
        let t0 = self.the_toks()?;
        self.memory.set_link(Pointer(4999987), t0);
        self.begin_token_list(self.memory.link(Pointer(4999996)), INSERTED)?;
        Ok(())
    }

    /// The procedure `conv_toks` uses [`str_toks`] to insert the token list
    /// for [`convert`] functions into the scanner; ‘`\outer`’ control sequences
    /// are allowed to follow ‘`\string`’ and ‘`\meaning`’.
    ///
    /// §473
    ///
    /// [`convert`]: crate::commands::CONVERT
    /// [`str_toks`]: crate::Tex::str_toks
    pub fn conv_toks(&mut self) -> Result<(), Exit> {
        let mut old_setting: Selector = Selector(0);
        let mut c: i32 = 0;
        let mut save_scanner_status: ScannerStatus = ScannerStatus(0);
        let mut b: PoolPointer = PoolPointer(0);
        c = self.input.cur_chr;
        match c {
            NUMBER_CODE | ROMAN_NUMERAL_CODE => {
                self.scan_int()?;
            }
            STRING_CODE | MEANING_CODE => {
                save_scanner_status = self.input.scanner_status;
                self.input.scanner_status = ScannerStatus(NORMAL);
                self.get_token()?;
                self.input.scanner_status = save_scanner_status;
            }
            FONT_NAME_CODE => {
                self.scan_font_ident()?;
            }
            JOB_NAME_CODE => {
                if self.files.job_name == 0 {
                    self.open_log_file()?;
                }
            }
            _ => {}
        };
        old_setting = self.printer.selector;
        self.printer.selector = NEW_STRING;
        b = self.strings.pool_ptr;
        match c {
            NUMBER_CODE => {
                self.printer
                    .print_int(
                        self.scanner.cur_val,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            ROMAN_NUMERAL_CODE => {
                self.printer
                    .print_roman_int(
                        self.scanner.cur_val,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            STRING_CODE => {
                if self.input.cur_cs != 0 {
                    self.equivalents
                        .sprint_cs(
                            self.input.cur_cs,
                            &mut self.printer,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_char(
                            self.input.cur_chr,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            MEANING_CODE => {
                self.print_meaning();
            }
            FONT_NAME_CODE => {
                self.printer
                    .print(
                        self.fonts.font_name[self.scanner.cur_val as usize].0,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                if self.fonts.font_size[self.scanner.cur_val as usize]
                    != self.fonts.font_dsize[self.scanner.cur_val as usize]
                {
                    self.printer.print(740, &mut self.equivalents, &mut self.strings);
                    self.equivalents
                        .print_scaled(
                            self.fonts.font_size[self.scanner.cur_val as usize],
                            &mut self.printer,
                            &mut self.strings,
                        );
                    self.printer.print(396, &mut self.equivalents, &mut self.strings);
                }
            }
            JOB_NAME_CODE => {
                self.printer
                    .print(
                        self.files.job_name.0,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            _ => {}
        };
        self.printer.selector = old_setting;
        let t0 = self.str_toks(b)?;
        self.memory.set_link(Pointer(4999987), t0);
        self.begin_token_list(self.memory.link(Pointer(4999996)), INSERTED)?;
        Ok(())
    }

    /// Now we can’t postpone the difficulties any longer; we must bravely tackle
    /// `scan_toks`. This function returns a pointer to the tail of a new token
    /// list, and it also makes [`def_ref`] point to the reference count at the
    /// head of that list.
    ///
    /// There are two boolean parameters, `macro_def` and `xpand`. If `macro_def`
    /// is true, the goal is to create the token list for a macro definition;
    /// otherwise the goal is to create the token list for some other TeX primitive: `\mark`, `\output`, `\everypar`, `\lowercase`,
    /// `\uppercase`, `\message`, `\errmessage`, `\write`, or
    /// `\special`. In the latter cases a left brace must be scanned next; this
    /// left brace will not be part of the token list, nor will the matching right
    /// brace that comes at the end. If `xpand` is false, the token list will
    /// simply be copied from the input using [`get_token`]. Otherwise all expandable
    /// tokens will be expanded until unexpandable tokens are left, except that
    /// the results of expanding ‘`\the`’ are not expanded further.
    /// If both `macro_def` and `xpand` are true, the expansion applies
    /// only to the macro body (i.e., to the material following the first
    /// [`left_brace`] character).
    ///
    /// The value of [`cur_cs`] when `scan_toks` begins should be the [`eqtb`]
    /// address of the control sequence to display in “runaway” error
    /// messages.
    ///
    /// §476
    ///
    /// [`cur_cs`]: field@crate::input::Input::cur_cs
    /// [`def_ref`]: field@crate::input::Input::def_ref
    /// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
    /// [`get_token`]: crate::Tex::get_token
    /// [`left_brace`]: crate::commands::LEFT_BRACE
    pub fn scan_toks(
        &mut self,
        mut macro_def: bool,
        mut xpand: bool,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut t: i32 = 0;
        let mut s: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut unbalance: i32 = 0;
        let mut hash_brace: i32 = 0;
        'l40: {
            if macro_def {
                self.input.scanner_status = DEFINING;
            } else {
                self.input.scanner_status = ABSORBING;
            };
            self.input.warning_index = self.input.cur_cs;
            self.input.def_ref = self.get_avail()?;
            self.memory.set_token_ref_count(self.input.def_ref.0, 0);
            p = self.input.def_ref;
            hash_brace = 0;
            t = ZERO_TOKEN;
            if macro_def {
                'l30: {
                    'l31: loop {
                        'l22_loop: loop {
                            self.get_token()?;
                            if self.input.cur_tok < RIGHT_BRACE_LIMIT {
                                break 'l31;
                            }
                            if self.input.cur_cmd == MAC_PARAM {
                                s = MATCH_TOKEN + self.input.cur_chr;
                                self.get_token()?;
                                if self.input.cur_tok < LEFT_BRACE_LIMIT {
                                    hash_brace = self.input.cur_tok;
                                    q = self.get_avail()?;
                                    self.memory.set_link(p, q);
                                    self.memory.set_info(q, self.input.cur_tok);
                                    p = q;
                                    q = self.get_avail()?;
                                    self.memory.set_link(p, q);
                                    self.memory.set_info(q, END_MATCH_TOKEN);
                                    p = q;
                                    break 'l30;
                                }
                                if t == 3129 {
                                    if self.errors.interaction == ERROR_STOP_MODE {}
                                    self.printer
                                        .print_nl(
                                            StrNumber(262),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                    self.printer
                                        .print(743, &mut self.equivalents, &mut self.strings);
                                    self.errors.help_ptr = 2;
                                    self.errors.help_line[1] = StrNumber(744);
                                    self.errors.help_line[0] = StrNumber(745);
                                    self.error()?;
                                    continue 'l22_loop;
                                } else {
                                    t += 1;
                                    if self.input.cur_tok != t {
                                        if self.errors.interaction == ERROR_STOP_MODE {}
                                        self.printer
                                            .print_nl(
                                                StrNumber(262),
                                                &mut self.equivalents,
                                                &mut self.strings,
                                            );
                                        self.printer
                                            .print(746, &mut self.equivalents, &mut self.strings);
                                        self.errors.help_ptr = 2;
                                        self.errors.help_line[1] = StrNumber(747);
                                        self.errors.help_line[0] = StrNumber(748);
                                        self.back_error()?;
                                    }
                                    self.input.cur_tok = s;
                                };
                            }
                            q = self.get_avail()?;
                            self.memory.set_link(p, q);
                            self.memory.set_info(q, self.input.cur_tok);
                            p = q;
                            break 'l22_loop;
                        };
                    };
                    q = self.get_avail()?;
                    self.memory.set_link(p, q);
                    self.memory.set_info(q, END_MATCH_TOKEN);
                    p = q;
                    if self.input.cur_cmd == RIGHT_BRACE {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.printer
                            .print_nl(
                                StrNumber(262),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(656, &mut self.equivalents, &mut self.strings);
                        self.input.align_state += 1;
                        self.errors.help_ptr = 2;
                        self.errors.help_line[1] = StrNumber(741);
                        self.errors.help_line[0] = StrNumber(742);
                        self.error()?;
                        break 'l40;
                    }
                };
            } else {
                self.scan_left_brace()?;
            };
            unbalance = 1;
            loop {
                if xpand {
                    'l32: loop {
                        self.get_next()?;
                        if self.input.cur_cmd <= MAX_COMMAND {
                            break 'l32;
                        }
                        if self.input.cur_cmd != THE {
                            self.expand()?;
                        } else {
                            q = self.the_toks()?;
                            if self.memory.link(Pointer(4999996)) != 0 {
                                self.memory.set_link(p, self.memory.link(Pointer(4999996)));
                                p = q;
                            }
                        };
                    };
                    self.x_token()?;
                } else {
                    self.get_token()?;
                };
                if self.input.cur_tok < RIGHT_BRACE_LIMIT {
                    if self.input.cur_cmd < RIGHT_BRACE {
                        unbalance += 1;
                    } else {
                        unbalance -= 1;
                        if unbalance == 0 {
                            break 'l40;
                        }
                    };
                } else if self.input.cur_cmd == MAC_PARAM {
                    if macro_def {
                        s = self.input.cur_tok;
                        if xpand {
                            self.get_x_token()?;
                        } else {
                            self.get_token()?;
                        };
                        if self.input.cur_cmd != MAC_PARAM {
                            if self.input.cur_tok <= ZERO_TOKEN || self.input.cur_tok > t
                            {
                                if self.errors.interaction == ERROR_STOP_MODE {}
                                self.printer
                                    .print_nl(
                                        StrNumber(262),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(749, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .sprint_cs(
                                        self.input.warning_index,
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                                self.errors.help_ptr = 3;
                                self.errors.help_line[2] = StrNumber(750);
                                self.errors.help_line[1] = StrNumber(751);
                                self.errors.help_line[0] = StrNumber(752);
                                self.back_error()?;
                                self.input.cur_tok = s;
                            } else {
                                self.input.cur_tok = 1232 + self.input.cur_chr;
                            };
                        }
                    }
                }
                q = self.get_avail()?;
                self.memory.set_link(p, q);
                self.memory.set_info(q, self.input.cur_tok);
                p = q;
            };
        };
        self.input.scanner_status = ScannerStatus(NORMAL);
        if hash_brace != 0 {
            q = self.get_avail()?;
            self.memory.set_link(p, q);
            self.memory.set_info(q, hash_brace);
            p = q;
        }
        ret = p;
        Ok(ret)
    }

    /// The `read_toks` procedure constructs a token list like that for any
    /// macro definition, and makes [`cur_val`] point to it. Parameter `r` points
    /// to the control sequence that will receive this token list.
    ///
    /// §485
    ///
    /// [`cur_val`]: field@crate::input::scan::Scanner::cur_val
    pub fn read_toks(&mut self, mut n: i32, mut r: Pointer) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut s: i32 = 0;
        let mut m: i32 = 0;
        self.input.scanner_status = DEFINING;
        self.input.warning_index = r;
        self.input.def_ref = self.get_avail()?;
        self.memory.set_token_ref_count(self.input.def_ref.0, 0);
        p = self.input.def_ref;
        q = self.get_avail()?;
        self.memory.set_link(p, q);
        self.memory.set_info(q, END_MATCH_TOKEN);
        p = q;
        if n < 0 || n > 15 {
            m = 16;
        } else {
            m = n;
        };
        s = self.input.align_state;
        self.input.align_state = 1000000;
        loop {
            self.input.begin_file_reading()?;
            self.input.set_name(m + 1);
            if self.input.read_open[m as usize] as i32 == CLOSED {
                if self.errors.interaction > NONSTOP_MODE {
                    if n < 0 {
                        self.printer
                            .print(337, &mut self.equivalents, &mut self.strings);
                        self.term_input()?;
                    } else {
                        self.printer.print_ln();
                        self.equivalents
                            .sprint_cs(r, &mut self.printer, &mut self.strings);
                        self.printer.print(61, &mut self.equivalents, &mut self.strings);
                        self.term_input()?;
                        n = -1;
                    };
                } else {
                    return Err(Exit::FatalError(StrNumber(753)));
                };
            } else if self.input.read_open[m as usize] as i32 == JUST_OPEN {
                if {
                    let mut t0 = take(&mut self.input.read_file[m as usize]);
                    let r1 = self.input_ln(&mut t0, false);
                    self.input.read_file[m as usize] = t0;
                    r1?
                } {
                    self.input.read_open[m as usize] = NORMAL as u8;
                } else {
                    let mut t2 = take(&mut self.input.read_file[m as usize]);
                    let r3 = a_close(&mut t2);
                    self.input.read_file[m as usize] = t2;
                    r3;
                    self.input.read_open[m as usize] = CLOSED as u8;
                };
            } else if !{
                let mut t4 = take(&mut self.input.read_file[m as usize]);
                let r5 = self.input_ln(&mut t4, true);
                self.input.read_file[m as usize] = t4;
                r5?
            } {
                let mut t6 = take(&mut self.input.read_file[m as usize]);
                let r7 = a_close(&mut t6);
                self.input.read_file[m as usize] = t6;
                r7;
                self.input.read_open[m as usize] = CLOSED as u8;
                if self.input.align_state != 1000000 {
                    self.runaway();
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(262),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(754, &mut self.equivalents, &mut self.strings);
                    self.printer
                        .print_esc(
                            StrNumber(533),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = StrNumber(755);
                    self.input.align_state = 1000000;
                    self.input.set_limit(0);
                    self.error()?;
                }
            }
            self.input.set_limit(self.input.last);
            if self.equivalents.end_line_char() < 0
                || self.equivalents.end_line_char() > 255
            {
                self.input.set_limit(self.input.limit() - 1);
            } else {
                self.input.buffer[self.input.limit() as usize] = self
                    .equivalents
                    .end_line_char() as u8;
            };
            self.input.first = self.input.limit() + 1;
            self.input.set_loc(self.input.start());
            self.input.set_state(NEW_LINE);
            'l30: loop {
                self.get_token()?;
                if self.input.cur_tok == 0 {
                    break 'l30;
                }
                if self.input.align_state < 1000000 {
                    loop {
                        self.get_token()?;
                        if self.input.cur_tok == 0 {
                            break;
                        }
                    };
                    self.input.align_state = 1000000;
                    break 'l30;
                }
                q = self.get_avail()?;
                self.memory.set_link(p, q);
                self.memory.set_info(q, self.input.cur_tok);
                p = q;
            };
            self.input.end_file_reading();
            if self.input.align_state == 1000000 {
                break;
            }
        };
        self.scanner.cur_val = self.input.def_ref.0;
        self.input.scanner_status = ScannerStatus(NORMAL);
        self.input.align_state = s;
        Ok(())
    }
}
