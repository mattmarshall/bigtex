//! Getting the next token.
//!
//! Methods of [`Tex`]:
//!
//! - [`check_outer_validity`](crate::Tex::check_outer_validity): Before getting into `get_next`, let’s consider the subroutine that is called when an ‘`\outer`’ control sequence has been scanned or when the end of a file has been reached.
//! - [`get_next`](crate::Tex::get_next): Sets `cur_cmd`, `cur_chr`, `cur_cs` to next token.
//! - [`firm_up_the_line`](crate::Tex::firm_up_the_line): If the user has set the `pausing` parameter to some positive value, and if nonstop mode has not been selected, each line of input is displayed on the terminal and the transcript file, followed by ‘`=>`’.
//! - [`get_token`](crate::Tex::get_token): Sets `cur_cmd`, `cur_chr`, `cur_tok`.
//!
//! # Getting the next token
//!
//! Part 24 of the book, §360 to §393.
//!
//! ## §360
//!
//! The heart of TeX’s input mechanism is the [`get_next`] procedure, which
//! we shall develop in the next few sections of the program. Perhaps we
//! shouldn’t actually call it the “heart,” however, because it really acts
//! as TeX’s eyes and mouth, reading the source files and gobbling them up.
//! And it also helps TeX to regurgitate stored token lists that are to be
//! processed again.
//!
//! The main duty of [`get_next`] is to input one token and to set [`cur_cmd`]
//! and [`cur_chr`] to that token’s command code and modifier. Furthermore, if
//! the input token is a control sequence, the [`eqtb`] location of that control
//! sequence is stored in [`cur_cs`]; otherwise [`cur_cs`] is set to zero.
//!
//! Underlying this simple description is a certain amount of complexity
//! because of all the cases that need to be handled.
//! However, the inner loop of [`get_next`] is reasonably short and fast.
//!
//! When [`get_next`] is asked to get the next token of a `\read` line,
//! it sets `cur_cmd=cur_chr=cur_cs=0` in the case that no more tokens
//! appear on that line. (There might not be any tokens at all, if the
//! [`end_line_char`] has [`ignore`] as its catcode.)
//!
//! ## §361
//!
//! The value of [`par_loc`] is the [`eqtb`] address of ‘`\par`’. This quantity
//! is needed because a blank line of input is supposed to be exactly equivalent
//! to the appearance of `\par`; we must set `cur_cs:=par_loc`
//! when detecting a blank line.
//!
//! ## §365
//!
//! An outer control sequence that occurs in a `\read` will not be reread,
//! since the error recovery for `\read` is not very powerful.
//!
//! ## §367
//!
//! The recovery procedure can’t be fully understood without knowing more
//! about the TeX routines that should be aborted, but we can sketch the
//! ideas here:  For a runaway definition or a runaway balanced text
//! we will insert a right brace; for a
//! runaway preamble, we will insert a special `\cr` token and a right
//! brace; and for a runaway argument, we will set [`long_state`] to
//! [`outer_call`] and insert `\par`.
//!
//! ## §368
//!
//! We need to mention a procedure here that may be called by [`get_next`].
//!
//! ## §370
//!
//! An alignment entry ends when a tab or `\cr` occurs, provided that the
//! current level of braces is the same as the level that was present at the
//! beginning of that alignment entry; i.e., provided that [`align_state`] has
//! returned to the value it had after the `⟨u_j⟩` template for that entry.
//!
//! ## §372
//!
//! The following 48-way switch accomplishes the scanning quickly, assuming
//! that a decent Pascal compiler has translated the code. Note that the numeric
//! values for [`mid_line`], [`skip_blanks`], and [`new_line`] are spaced
//! apart from each other by `max_char_code+1`, so we can add a character’s
//! command code to the state to get a single number that characterizes both.
//!
//! ## §374
//!
//! We go to `restart` instead of to `switch`, because [`state`] might equal
//! [`token_list`] after the error has been dealt with
//! (cf. [`clear_for_error_prompt`]).
//!
//! ## §376
//!
//! When a character of type [`spacer`] gets through, its character code is
//! changed to `" "=0o40`. This means that the ASCII codes for tab and space,
//! and for the space inserted at the end of a line, will
//! be treated alike when macro parameters are being matched. We do this
//! since such characters are indistinguishable on most computer terminal displays.
//!
//! ## §377
//!
//! The following code is performed only when `cur_cmd=spacer`.
//!
//! ## §380
//!
//! Notice that a code like `^^8` becomes `x` if not followed by a hex digit.
//!
//! ## §382
//!
//! Control sequence names are scanned only when they appear in some line of
//! a file; once they have been scanned the first time, their [`eqtb`] location
//! serves as a unique identification, so TeX doesn’t need to refer to the
//! original name any more except when it prints the equivalent in symbolic form.
//!
//! The program that scans a control sequence has been written carefully
//! in order to avoid the blowups that might otherwise occur if a malicious
//! user tried something like ‘`\catcode'15=0`’. The algorithm might
//! look at `buffer[limit+1]`, but it never looks at `buffer[limit+2]`.
//!
//! If expanded characters like ‘`^^A`’ or ‘`^^df`’
//! appear in or just following
//! a control sequence name, they are converted to single characters in the
//! buffer and the process is repeated, slowly but surely.
//!
//! ## §383
//!
//! Whenever we reach the following piece of code, we will have
//! `cur_chr=buffer[k-1]` and `k<=limit+1` and `cat=cat_code(cur_chr)`. If an
//! expanded code like `^^A` or `^^df` appears in `buffer[(k-1)..(k+1)]`
//! or `buffer[(k-1)..(k+2)]`, we
//! will store the corresponding code in `buffer[k-1]` and shift the rest of
//! the buffer left two or three places.
//!
//! ## §385
//!
//! Let’s consider now what happens when [`get_next`] is looking at a token list.
//!
//! ## §386
//!
//! The present point in the program is reached only when the [`expand`]
//! routine has inserted a special marker into the input. In this special
//! case, [`info(loc)`] is known to be a control sequence token, and `link(loc)=null`.
//!
//! ## §388
//!
//! All of the easy branches of [`get_next`] have now been taken care of.
//! There is one more branch.
//!
//! ## §389
//!
//! The global variable [`force_eof`] is normally `false`; it is set `true`
//! by an `\endinput` command.
//!
//! ## §392
//!
//! Since [`get_next`] is used so frequently in TeX, it is convenient
//! to define three related procedures that do a little more:
//!
//! - [`get_token`] not only sets [`cur_cmd`] and [`cur_chr`], it
//! also sets [`cur_tok`], a packed halfword version of the current token.
//!
//! - [`get_x_token`], meaning “get an expanded token,” is like
//! [`get_token`], but if the current token turns out to be a user-defined
//! control sequence (i.e., a macro call), or a conditional,
//! or something like `\topmark` or `\expandafter` or `\csname`,
//! it is eliminated from the input by beginning the expansion of the macro
//! or the evaluation of the conditional.
//!
//! - [`x_token`] is like [`get_x_token`] except that it assumes that
//! [`get_next`] has already been called.
//!
//! In fact, these three procedures account for almost every use of [`get_next`].
//!
//! [`align_state`]: field@crate::input::Input::align_state
//! [`clear_for_error_prompt`]: crate::Tex::clear_for_error_prompt
//! [`cur_chr`]: field@crate::input::Input::cur_chr
//! [`cur_cmd`]: field@crate::input::Input::cur_cmd
//! [`cur_cs`]: field@crate::input::Input::cur_cs
//! [`cur_tok`]: field@crate::input::Input::cur_tok
//! [`end_line_char`]: crate::equivalents::Equivalents::end_line_char
//! [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
//! [`expand`]: crate::Tex::expand
//! [`force_eof`]: field@crate::input::Input::force_eof
//! [`get_next`]: crate::Tex::get_next
//! [`get_token`]: crate::Tex::get_token
//! [`get_x_token`]: crate::Tex::get_x_token
//! [`ignore`]: crate::commands::IGNORE
//! [`info(loc)`]: crate::memory::Memory::info
//! [`long_state`]: field@crate::input::expand::Expansion::long_state
//! [`mid_line`]: crate::input::MID_LINE
//! [`new_line`]: crate::input::NEW_LINE
//! [`outer_call`]: crate::commands::OUTER_CALL
//! [`par_loc`]: field@crate::input::Input::par_loc
//! [`skip_blanks`]: crate::input::SKIP_BLANKS
//! [`spacer`]: crate::commands::SPACER
//! [`state`]: crate::input::Input::state
//! [`token_list`]: crate::input::TOKEN_LIST
//! [`x_token`]: crate::Tex::x_token

use crate::Tex;
use crate::strings::StrNumber;
use crate::print::LOG_ONLY;
use crate::errors::{ERROR_STOP_MODE, Exit, NONSTOP_MODE};
use crate::memory::Pointer;
use crate::memory::nodes::NORMAL;
use crate::commands::*;
use crate::equivalents::{ACTIVE_BASE, NULL_CS, SINGLE_BASE};
use crate::input::*;
use pascal_rt::take;

/// This characterizes a special variant of [`relax`].
///
/// §386
///
/// [`relax`]: crate::commands::RELAX
pub const NO_EXPAND_FLAG: i32 = 257;

/// # Getting the next token
///
/// See [`input::lexer`](crate::input::lexer).
impl Tex {
    /// Before getting into [`get_next`], let’s consider the subroutine that
    /// is called when an ‘`\outer`’ control sequence has been scanned or
    /// when the end of a file has been reached. These two cases are distinguished
    /// by [`cur_cs`], which is zero at the end of a file.
    ///
    /// §364
    ///
    /// [`cur_cs`]: field@crate::input::Input::cur_cs
    /// [`get_next`]: crate::Tex::get_next
    pub fn check_outer_validity(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        if self.input.scanner_status != NORMAL {
            self.errors.deletions_allowed = false;
            if self.input.cur_cs != 0 {
                if self.input.state() == TOKEN_LIST || self.input.name() < 1
                    || self.input.name() > 17
                {
                    p = self.get_avail()?;
                    self.memory.set_info(p, (4095 + self.input.cur_cs).0);
                    self.begin_token_list(p, BACKED_UP)?;
                }
                self.input.cur_cmd = SPACER;
                self.input.cur_chr = 32;
            }
            if self.input.scanner_status > SKIPPING {
                self.runaway();
                if self.input.cur_cs == 0 {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(680, &mut self.equivalents, &mut self.strings);
                } else {
                    self.input.cur_cs = Pointer(0);
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(681, &mut self.equivalents, &mut self.strings);
                };
                self.printer.print(682, &mut self.equivalents, &mut self.strings);
                p = self.get_avail()?;
                match self.input.scanner_status {
                    DEFINING => {
                        self.printer
                            .print(645, &mut self.equivalents, &mut self.strings);
                        self.memory.set_info(p, 637);
                    }
                    MATCHING => {
                        self.printer
                            .print(688, &mut self.equivalents, &mut self.strings);
                        self.memory.set_info(p, self.input.par_token);
                        self.expansion.long_state = OUTER_CALL;
                    }
                    ALIGNING => {
                        self.printer
                            .print(647, &mut self.equivalents, &mut self.strings);
                        self.memory.set_info(p, 637);
                        q = p;
                        p = self.get_avail()?;
                        self.memory.set_link(p, q);
                        self.memory.set_info(p, 619610);
                        self.input.align_state = -1000000;
                    }
                    ABSORBING => {
                        self.printer
                            .print(648, &mut self.equivalents, &mut self.strings);
                        self.memory.set_info(p, 637);
                    }
                    _ => {}
                };
                self.begin_token_list(p, INSERTED)?;
                self.printer.print(683, &mut self.equivalents, &mut self.strings);
                self.equivalents
                    .sprint_cs(
                        self.input.warning_index,
                        &mut self.printer,
                        &mut self.strings,
                    );
                self.errors.help_ptr = 4;
                self.errors.help_line[3] = StrNumber(684);
                self.errors.help_line[2] = StrNumber(685);
                self.errors.help_line[1] = StrNumber(686);
                self.errors.help_line[0] = StrNumber(687);
                self.error()?;
            } else {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(674, &mut self.equivalents, &mut self.strings);
                self.print_cmd_chr(IF_TEST, self.conditionals.cur_if);
                self.printer.print(675, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        self.conditionals.skip_line,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.errors.help_ptr = 3;
                self.errors.help_line[2] = StrNumber(676);
                self.errors.help_line[1] = StrNumber(677);
                self.errors.help_line[0] = StrNumber(678);
                if self.input.cur_cs != 0 {
                    self.input.cur_cs = Pointer(0);
                } else {
                    self.errors.help_line[2] = StrNumber(679);
                };
                self.input.cur_tok = 619613;
                self.ins_error()?;
            };
            self.errors.deletions_allowed = true;
        }
        Ok(())
    }

    /// Sets [`cur_cmd`], [`cur_chr`], [`cur_cs`] to next token.
    ///
    /// Now we’re ready to take the plunge into `get_next` itself. Parts of
    /// this routine are executed more often than any other instructions of TeX.
    ///
    /// §369
    ///
    /// [`cur_chr`]: field@crate::input::Input::cur_chr
    /// [`cur_cmd`]: field@crate::input::Input::cur_cmd
    /// [`cur_cs`]: field@crate::input::Input::cur_cs
    pub fn get_next(&mut self) -> Result<(), Exit> {
        let mut k: i32 = 0;
        let mut t: i32 = 0;
        let mut cat: CurCmd = CurCmd(0);
        let mut c: i32 = 0;
        let mut cc: i32 = 0;
        let mut d: i32 = 0;
        'l20_loop: loop {
            self.input.cur_cs = Pointer(0);
            if self.input.state() != TOKEN_LIST {
                'l25_loop: loop {
                    if self.input.loc() <= self.input.limit() {
                        self.input.cur_chr = self.input.buffer[self.input.loc() as usize]
                            as i32;
                        self.input.set_loc(self.input.loc() + 1);
                        'l21_loop: loop {
                            self.input.cur_cmd = self
                                .equivalents
                                .cat_code(self.input.cur_chr);
                            match self.input.state().0 + self.input.cur_cmd.0 {
                                10 | 26 | 42 | 27 | 43 => {
                                    continue 'l25_loop;
                                }
                                1 | 17 | 33 => {
                                    'l40: {
                                        if self.input.loc() > self.input.limit() {
                                            self.input.cur_cs = Pointer(NULL_CS);
                                        } else {
                                            'l26_loop: loop {
                                                k = self.input.loc();
                                                self.input.cur_chr = self.input.buffer[k as usize] as i32;
                                                cat = self.equivalents.cat_code(self.input.cur_chr);
                                                k += 1;
                                                if cat == LETTER {
                                                    self.input.set_state(SKIP_BLANKS);
                                                } else if cat == SPACER {
                                                    self.input.set_state(SKIP_BLANKS);
                                                } else {
                                                    self.input.set_state(MID_LINE);
                                                };
                                                if cat == LETTER && k <= self.input.limit() {
                                                    loop {
                                                        self.input.cur_chr = self.input.buffer[k as usize] as i32;
                                                        cat = self.equivalents.cat_code(self.input.cur_chr);
                                                        k += 1;
                                                        if cat != LETTER || k > self.input.limit() {
                                                            break;
                                                        }
                                                    };
                                                    if self.input.buffer[k as usize] as i32
                                                        == self.input.cur_chr
                                                    {
                                                        if cat == SUP_MARK {
                                                            if k < self.input.limit() {
                                                                c = self.input.buffer[(k + 1) as usize] as i32;
                                                                if c < 128 {
                                                                    d = 2;
                                                                    if c >= 48 && c <= 57 || c >= 97 && c <= 102 {
                                                                        if k + 2 <= self.input.limit() {
                                                                            cc = self.input.buffer[(k + 2) as usize] as i32;
                                                                            if cc >= 48 && cc <= 57 || cc >= 97 && cc <= 102 {
                                                                                d += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    if d > 2 {
                                                                        if c <= 57 {
                                                                            self.input.cur_chr = c - 48;
                                                                        } else {
                                                                            self.input.cur_chr = c - 87;
                                                                        };
                                                                        if cc <= 57 {
                                                                            self.input.cur_chr = 16 * self.input.cur_chr + cc - 48;
                                                                        } else {
                                                                            self.input.cur_chr = 16 * self.input.cur_chr + cc - 87;
                                                                        };
                                                                        self.input.buffer[(k - 1) as usize] = self.input.cur_chr
                                                                            as u8;
                                                                    } else if c < 64 {
                                                                        self.input.buffer[(k - 1) as usize] = (c + 64) as u8;
                                                                    } else {
                                                                        self.input.buffer[(k - 1) as usize] = (c - 64) as u8;
                                                                    };
                                                                    self.input.set_limit(self.input.limit() - d);
                                                                    self.input.first -= d;
                                                                    while k <= self.input.limit() {
                                                                        self.input.buffer[k as usize] = self
                                                                            .input
                                                                            .buffer[(k + d) as usize] as i32 as u8;
                                                                        k += 1;
                                                                    }
                                                                    continue 'l26_loop;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    if cat != LETTER {
                                                        k -= 1;
                                                    }
                                                    if k > self.input.loc() + 1 {
                                                        self.input.cur_cs = self
                                                            .strings
                                                            .id_lookup(
                                                                self.input.loc(),
                                                                k - self.input.loc(),
                                                                &mut self.equivalents,
                                                                &mut self.input,
                                                            )?;
                                                        self.input.set_loc(k);
                                                        break 'l40;
                                                    }
                                                } else if self.input.buffer[k as usize] as i32
                                                    == self.input.cur_chr
                                                {
                                                    if cat == SUP_MARK {
                                                        if k < self.input.limit() {
                                                            c = self.input.buffer[(k + 1) as usize] as i32;
                                                            if c < 128 {
                                                                d = 2;
                                                                if c >= 48 && c <= 57 || c >= 97 && c <= 102 {
                                                                    if k + 2 <= self.input.limit() {
                                                                        cc = self.input.buffer[(k + 2) as usize] as i32;
                                                                        if cc >= 48 && cc <= 57 || cc >= 97 && cc <= 102 {
                                                                            d += 1;
                                                                        }
                                                                    }
                                                                }
                                                                if d > 2 {
                                                                    if c <= 57 {
                                                                        self.input.cur_chr = c - 48;
                                                                    } else {
                                                                        self.input.cur_chr = c - 87;
                                                                    };
                                                                    if cc <= 57 {
                                                                        self.input.cur_chr = 16 * self.input.cur_chr + cc - 48;
                                                                    } else {
                                                                        self.input.cur_chr = 16 * self.input.cur_chr + cc - 87;
                                                                    };
                                                                    self.input.buffer[(k - 1) as usize] = self.input.cur_chr
                                                                        as u8;
                                                                } else if c < 64 {
                                                                    self.input.buffer[(k - 1) as usize] = (c + 64) as u8;
                                                                } else {
                                                                    self.input.buffer[(k - 1) as usize] = (c - 64) as u8;
                                                                };
                                                                self.input.set_limit(self.input.limit() - d);
                                                                self.input.first -= d;
                                                                while k <= self.input.limit() {
                                                                    self.input.buffer[k as usize] = self
                                                                        .input
                                                                        .buffer[(k + d) as usize] as i32 as u8;
                                                                    k += 1;
                                                                }
                                                                continue 'l26_loop;
                                                            }
                                                        }
                                                    }
                                                }
                                                self.input.cur_cs = Pointer(
                                                    SINGLE_BASE
                                                        + self.input.buffer[self.input.loc() as usize] as i32,
                                                );
                                                self.input.set_loc(self.input.loc() + 1);
                                                break 'l26_loop;
                                            };
                                        };
                                    };
                                    self.input.cur_cmd = self
                                        .equivalents
                                        .eq_type(self.input.cur_cs.0);
                                    self.input.cur_chr = self
                                        .equivalents
                                        .equiv(self.input.cur_cs.0);
                                    if self.input.cur_cmd >= OUTER_CALL {
                                        self.check_outer_validity()?;
                                    }
                                }
                                14 | 30 | 46 => {
                                    self.input.cur_cs = Pointer(
                                        self.input.cur_chr + ACTIVE_BASE,
                                    );
                                    self.input.cur_cmd = self
                                        .equivalents
                                        .eq_type(self.input.cur_cs.0);
                                    self.input.cur_chr = self
                                        .equivalents
                                        .equiv(self.input.cur_cs.0);
                                    self.input.set_state(MID_LINE);
                                    if self.input.cur_cmd >= OUTER_CALL {
                                        self.check_outer_validity()?;
                                    }
                                }
                                8 | 24 | 40 => {
                                    if self.input.cur_chr
                                        == self.input.buffer[self.input.loc() as usize] as i32
                                    {
                                        if self.input.loc() < self.input.limit() {
                                            c = self.input.buffer[(self.input.loc() + 1) as usize]
                                                as i32;
                                            if c < 128 {
                                                self.input.set_loc(self.input.loc() + 2);
                                                if c >= 48 && c <= 57 || c >= 97 && c <= 102 {
                                                    if self.input.loc() <= self.input.limit() {
                                                        cc = self.input.buffer[self.input.loc() as usize] as i32;
                                                        if cc >= 48 && cc <= 57 || cc >= 97 && cc <= 102 {
                                                            self.input.set_loc(self.input.loc() + 1);
                                                            if c <= 57 {
                                                                self.input.cur_chr = c - 48;
                                                            } else {
                                                                self.input.cur_chr = c - 87;
                                                            };
                                                            if cc <= 57 {
                                                                self.input.cur_chr = 16 * self.input.cur_chr + cc - 48;
                                                            } else {
                                                                self.input.cur_chr = 16 * self.input.cur_chr + cc - 87;
                                                            };
                                                            continue 'l21_loop;
                                                        }
                                                    }
                                                }
                                                if c < 64 {
                                                    self.input.cur_chr = c + 64;
                                                } else {
                                                    self.input.cur_chr = c - 64;
                                                };
                                                continue 'l21_loop;
                                            }
                                        }
                                    }
                                    self.input.set_state(MID_LINE);
                                }
                                16 | 32 | 48 => {
                                    if self.errors.interaction == ERROR_STOP_MODE {}
                                    self.printer
                                        .print_nl(
                                            StrNumber(264),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                    self.printer
                                        .print(689, &mut self.equivalents, &mut self.strings);
                                    self.errors.help_ptr = 2;
                                    self.errors.help_line[1] = StrNumber(690);
                                    self.errors.help_line[0] = StrNumber(691);
                                    self.errors.deletions_allowed = false;
                                    self.error()?;
                                    self.errors.deletions_allowed = true;
                                    continue 'l20_loop;
                                }
                                11 => {
                                    self.input.set_state(SKIP_BLANKS);
                                    self.input.cur_chr = 32;
                                }
                                6 => {
                                    self.input.set_loc(self.input.limit() + 1);
                                    self.input.cur_cmd = SPACER;
                                    self.input.cur_chr = 32;
                                }
                                22 | 15 | 31 | 47 => {
                                    self.input.set_loc(self.input.limit() + 1);
                                    continue 'l25_loop;
                                }
                                38 => {
                                    self.input.set_loc(self.input.limit() + 1);
                                    self.input.cur_cs = self.input.par_loc;
                                    self.input.cur_cmd = self
                                        .equivalents
                                        .eq_type(self.input.cur_cs.0);
                                    self.input.cur_chr = self
                                        .equivalents
                                        .equiv(self.input.cur_cs.0);
                                    if self.input.cur_cmd >= OUTER_CALL {
                                        self.check_outer_validity()?;
                                    }
                                }
                                2 => {
                                    self.input.align_state += 1;
                                }
                                18 | 34 => {
                                    self.input.set_state(MID_LINE);
                                    self.input.align_state += 1;
                                }
                                3 => {
                                    self.input.align_state -= 1;
                                }
                                19 | 35 => {
                                    self.input.set_state(MID_LINE);
                                    self.input.align_state -= 1;
                                }
                                20 | 21 | 23 | 25 | 28 | 29 | 36 | 37 | 39 | 41 | 44
                                | 45 => {
                                    self.input.set_state(MID_LINE);
                                }
                                _ => {}
                            };
                            break 'l21_loop;
                        };
                    } else {
                        self.input.set_state(NEW_LINE);
                        if self.input.name() > 17 {
                            self.input.line += 1;
                            self.input.first = self.input.start();
                            if !self.input.force_eof {
                                if self.input.name() <= 19 {
                                    if self.pseudo_input()? {
                                        self.firm_up_the_line()?;
                                    } else if self.equivalents.every_eof() != 0
                                        && !self.etex.eof_seen[(self.input.index() - 1) as usize]
                                    {
                                        self.input.set_limit(self.input.first - 1);
                                        self.etex.eof_seen[(self.input.index() - 1) as usize] = true;
                                        self.begin_token_list(
                                            self.equivalents.every_eof(),
                                            EVERY_EOF_TEXT,
                                        )?;
                                        continue 'l20_loop;
                                    } else {
                                        self.input.force_eof = true;
                                    };
                                } else if {
                                    let mut t0 = take(
                                        &mut self
                                            .input
                                            .input_file[(self.input.index() - 1) as usize],
                                    );
                                    let r1 = self.input_ln(&mut t0, true);
                                    self.input.input_file[(self.input.index() - 1) as usize] = t0;
                                    r1?
                                } {
                                    self.firm_up_the_line()?;
                                } else if self.equivalents.every_eof() != 0
                                    && !self.etex.eof_seen[(self.input.index() - 1) as usize]
                                {
                                    self.input.set_limit(self.input.first - 1);
                                    self.etex.eof_seen[(self.input.index() - 1) as usize] = true;
                                    self.begin_token_list(
                                        self.equivalents.every_eof(),
                                        EVERY_EOF_TEXT,
                                    )?;
                                    continue 'l20_loop;
                                } else {
                                    self.input.force_eof = true;
                                };
                            }
                            if self.input.force_eof {
                                if self.equivalents.tracing_nesting() > 0 {
                                    if self.etex.grp_stack[self.input.in_open as usize]
                                        != self.groups.cur_boundary
                                        || self.etex.if_stack[self.input.in_open as usize]
                                            != self.conditionals.cond_ptr
                                    {
                                        self.file_warning();
                                    }
                                }
                                if self.input.name() >= 19 {
                                    self.printer
                                        .print_char(41, &mut self.equivalents, &mut self.strings);
                                    self.input.open_parens -= 1;
                                    self.printer.term_out.flush();
                                }
                                self.input.force_eof = false;
                                self.input
                                    .end_file_reading(&mut self.etex, &mut self.memory);
                                self.check_outer_validity()?;
                                continue 'l20_loop;
                            }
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
                        } else {
                            if !self.input.terminal_input() {
                                self.input.cur_cmd = CurCmd(0);
                                self.input.cur_chr = 0;
                                return Ok(());
                            }
                            if self.input.input_ptr > 0 {
                                self.input
                                    .end_file_reading(&mut self.etex, &mut self.memory);
                                continue 'l20_loop;
                            }
                            if self.printer.selector < LOG_ONLY {
                                self.open_log_file()?;
                            }
                            if self.errors.interaction > NONSTOP_MODE {
                                if self.equivalents.end_line_char() < 0
                                    || self.equivalents.end_line_char() > 255
                                {
                                    self.input.set_limit(self.input.limit() + 1);
                                }
                                if self.input.limit() == self.input.start() {
                                    self.printer
                                        .print_nl(
                                            StrNumber(692),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                }
                                self.printer.print_ln();
                                self.input.first = self.input.start();
                                self.printer
                                    .print(42, &mut self.equivalents, &mut self.strings);
                                self.term_input()?;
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
                            } else {
                                return Err(Exit::FatalError(StrNumber(693)));
                            };
                        };
                        if self.errors.interrupt != 0 {
                            self.pause_for_instructions()?;
                        }
                        continue 'l25_loop;
                    };
                    break 'l25_loop;
                };
            } else if self.input.loc() != 0 {
                t = self.memory.info(Pointer(self.input.loc()));
                self.input.set_loc(self.memory.link(Pointer(self.input.loc())).0);
                if t >= 4095 {
                    self.input.cur_cs = Pointer(t - 4095);
                    self.input.cur_cmd = self.equivalents.eq_type(self.input.cur_cs.0);
                    self.input.cur_chr = self.equivalents.equiv(self.input.cur_cs.0);
                    if self.input.cur_cmd >= OUTER_CALL {
                        if self.input.cur_cmd == DONT_EXPAND {
                            self.input.cur_cs = Pointer(
                                self.memory.info(Pointer(self.input.loc())) - 4095,
                            );
                            self.input.set_loc(0);
                            self.input.cur_cmd = self
                                .equivalents
                                .eq_type(self.input.cur_cs.0);
                            self.input.cur_chr = self
                                .equivalents
                                .equiv(self.input.cur_cs.0);
                            if self.input.cur_cmd > MAX_COMMAND {
                                self.input.cur_cmd = RELAX;
                                self.input.cur_chr = NO_EXPAND_FLAG;
                            }
                        } else {
                            self.check_outer_validity()?;
                        };
                    }
                } else {
                    self.input.cur_cmd = CurCmd(t / 256);
                    self.input.cur_chr = t % 256;
                    match self.input.cur_cmd {
                        LEFT_BRACE => {
                            self.input.align_state += 1;
                        }
                        RIGHT_BRACE => {
                            self.input.align_state -= 1;
                        }
                        CurCmd(OUT_PARAM) => {
                            self.begin_token_list(
                                self
                                    .input
                                    .param_stack[(self.input.param_start() + self.input.cur_chr
                                    - 1) as usize],
                                PARAMETER,
                            )?;
                            continue 'l20_loop;
                        }
                        _ => {}
                    };
                };
            } else {
                self.end_token_list()?;
                continue 'l20_loop;
            };
            if self.input.cur_cmd <= CAR_RET {
                if self.input.cur_cmd >= TAB_MARK {
                    if self.input.align_state == 0 {
                        if self.input.scanner_status == ALIGNING
                            || self.alignment.cur_align == 0
                        {
                            return Err(Exit::FatalError(StrNumber(671)));
                        }
                        self.input.cur_cmd = CurCmd(
                            self.memory.extra_info(self.alignment.cur_align),
                        );
                        self.memory
                            .set_extra_info(
                                self.alignment.cur_align,
                                self.input.cur_chr,
                            );
                        if self.input.cur_cmd == OMIT {
                            self.begin_token_list(Pointer(4999989), V_TEMPLATE)?;
                        } else {
                            self.begin_token_list(
                                self.memory.v_part(self.alignment.cur_align),
                                V_TEMPLATE,
                            )?;
                        };
                        self.input.align_state = 1000000;
                        continue 'l20_loop;
                    }
                }
            }
            break 'l20_loop;
        };
        Ok(())
    }

    /// If the user has set the [`pausing`] parameter to some positive value,
    /// and if nonstop mode has not been selected, each line of input is displayed
    /// on the terminal and the transcript file, followed by ‘`=>`’.
    /// TeX waits for a response. If the response is simply [`carriage_return`], the
    /// line is accepted as it stands, otherwise the line typed is
    /// used instead of the line in the file.
    ///
    /// §391
    ///
    /// [`carriage_return`]: crate::strings::chars::CARRIAGE_RETURN
    /// [`pausing`]: crate::equivalents::Equivalents::pausing
    pub fn firm_up_the_line(&mut self) -> Result<(), Exit> {
        let mut k: i32 = 0;
        self.input.set_limit(self.input.last);
        if self.equivalents.pausing() > 0 {
            if self.errors.interaction > NONSTOP_MODE {
                self.printer.print_ln();
                if self.input.start() < self.input.limit() {
                    for i0 in self.input.start()..=self.input.limit() - 1 {
                        k = i0;
                        self.printer
                            .print(
                                self.input.buffer[k as usize] as i32,
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                }
                self.input.first = self.input.limit();
                self.printer.print(694, &mut self.equivalents, &mut self.strings);
                self.term_input()?;
                if self.input.last > self.input.first {
                    for i1 in self.input.first..=self.input.last - 1 {
                        k = i1;
                        self
                            .input
                            .buffer[(k + self.input.start() - self.input.first)
                            as usize] = self.input.buffer[k as usize] as i32 as u8;
                    }
                    self.input
                        .set_limit(
                            self.input.start() + self.input.last - self.input.first,
                        );
                }
            }
        }
        Ok(())
    }

    /// Sets [`cur_cmd`], [`cur_chr`], [`cur_tok`].
    ///
    /// No new control sequences will be defined except during a call of
    /// `get_token`, or when `\csname` compresses a token list, because
    /// [`no_new_control_sequence`] is always `true` at other times.
    ///
    /// §393
    ///
    /// [`cur_chr`]: field@crate::input::Input::cur_chr
    /// [`cur_cmd`]: field@crate::input::Input::cur_cmd
    /// [`cur_tok`]: field@crate::input::Input::cur_tok
    /// [`no_new_control_sequence`]: field@crate::equivalents::Equivalents::no_new_control_sequence
    pub fn get_token(&mut self) -> Result<(), Exit> {
        self.equivalents.no_new_control_sequence = false;
        self.get_next()?;
        self.equivalents.no_new_control_sequence = true;
        if self.input.cur_cs == 0 {
            self.input.cur_tok = self.input.cur_cmd.0 * 256 + self.input.cur_chr;
        } else {
            self.input.cur_tok = (4095 + self.input.cur_cs).0;
        };
        Ok(())
    }
}
