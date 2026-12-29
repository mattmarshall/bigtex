//! Part 24: Getting the next token
//!
//! # §360
//!
//! The heart of TeX’s input mechanism is the `get_next` procedure, which
//! we shall develop in the next few sections of the program. Perhaps we
//! shouldn’t actually call it the “heart,” however, because it really acts
//! as TeX’s eyes and mouth, reading the source files and gobbling them up.
//! And it also helps TeX to regurgitate stored token lists that are to be
//! processed again.
//!
//! The main duty of `get_next` is to input one token and to set `cur_cmd`
//! and `cur_chr` to that token’s command code and modifier. Furthermore, if
//! the input token is a control sequence, the `eqtb` location of that control
//! sequence is stored in `cur_cs`; otherwise `cur_cs` is set to zero.
//!
//! Underlying this simple description is a certain amount of complexity
//! because of all the cases that need to be handled.
//! However, the inner loop of `get_next` is reasonably short and fast.
//!
//! When `get_next` is asked to get the next token of a `\read` line,
//! it sets `cur_cmd=cur_chr=cur_cs=0` in the case that no more tokens
//! appear on that line. (There might not be any tokens at all, if the
//! `end_line_char` has `ignore` as its catcode.)
//!
//! # §361
//!
//! The value of `par_loc` is the `eqtb` address of ‘`\par`’. This quantity
//! is needed because a blank line of input is supposed to be exactly equivalent
//! to the appearance of `\par`; we must set `cur_cs:=par_loc`
//! when detecting a blank line.
//!
//! # §365
//!
//! An outer control sequence that occurs in a `\read` will not be reread,
//! since the error recovery for `\read` is not very powerful.
//!
//! # §367
//!
//! The recovery procedure can’t be fully understood without knowing more
//! about the TeX routines that should be aborted, but we can sketch the
//! ideas here:  For a runaway definition or a runaway balanced text
//! we will insert a right brace; for a
//! runaway preamble, we will insert a special `\cr` token and a right
//! brace; and for a runaway argument, we will set `long_state` to
//! `outer_call` and insert `\par`.
//!
//! # §368
//!
//! We need to mention a procedure here that may be called by `get_next`.
//!
//! # §370
//!
//! An alignment entry ends when a tab or `\cr` occurs, provided that the
//! current level of braces is the same as the level that was present at the
//! beginning of that alignment entry; i.e., provided that `align_state` has
//! returned to the value it had after the `⟨u_j⟩` template for that entry.
//!
//! # §372
//!
//! The following 48-way switch accomplishes the scanning quickly, assuming
//! that a decent Pascal compiler has translated the code. Note that the numeric
//! values for `mid_line`, `skip_blanks`, and `new_line` are spaced
//! apart from each other by `max_char_code+1`, so we can add a character’s
//! command code to the state to get a single number that characterizes both.
//!
//! # §374
//!
//! We go to `restart` instead of to `switch`, because `state` might equal
//! `token_list` after the error has been dealt with
//! (cf. `clear_for_error_prompt`).
//!
//! # §376
//!
//! When a character of type `spacer` gets through, its character code is
//! changed to `" "=0o40`. This means that the ASCII codes for tab and space,
//! and for the space inserted at the end of a line, will
//! be treated alike when macro parameters are being matched. We do this
//! since such characters are indistinguishable on most computer terminal displays.
//!
//! # §377
//!
//! The following code is performed only when `cur_cmd=spacer`.
//!
//! # §380
//!
//! Notice that a code like `^^8` becomes `x` if not followed by a hex digit.
//!
//! # §382
//!
//! Control sequence names are scanned only when they appear in some line of
//! a file; once they have been scanned the first time, their `eqtb` location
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
//! # §383
//!
//! Whenever we reach the following piece of code, we will have
//! `cur_chr=buffer[k-1]` and `k<=limit+1` and `cat=cat_code(cur_chr)`. If an
//! expanded code like `^^A` or `^^df` appears in `buffer[(k-1)..(k+1)]`
//! or `buffer[(k-1)..(k+2)]`, we
//! will store the corresponding code in `buffer[k-1]` and shift the rest of
//! the buffer left two or three places.
//!
//! # §385
//!
//! Let’s consider now what happens when `get_next` is looking at a token list.
//!
//! # §386
//!
//! The present point in the program is reached only when the `expand`
//! routine has inserted a special marker into the input. In this special
//! case, `info(loc)` is known to be a control sequence token, and `link(loc)=null`.
//!
//! # §388
//!
//! All of the easy branches of `get_next` have now been taken care of.
//! There is one more branch.
//!
//! # §389
//!
//! The global variable `force_eof` is normally `false`; it is set `true`
//! by an `\endinput` command.
//!
//! # §392
//!
//! Since `get_next` is used so frequently in TeX, it is convenient
//! to define three related procedures that do a little more:
//!
//! - `get_token` not only sets `cur_cmd` and `cur_chr`, it
//! also sets `cur_tok`, a packed halfword version of the current token.
//!
//! - `get_x_token`, meaning “get an expanded token,” is like
//! `get_token`, but if the current token turns out to be a user-defined
//! control sequence (i.e., a macro call), or a conditional,
//! or something like `\topmark` or `\expandafter` or `\csname`,
//! it is eliminated from the input by beginning the expansion of the macro
//! or the evaluation of the conditional.
//!
//! - `x_token` is like `get_x_token` except that it assumes that
//! `get_next` has already been called.
//!
//! In fact, these three procedures account for almost every use of `get_next`.
use super::*;
/// This characterizes a special variant of `relax`.
///
/// §386
pub const NO_EXPAND_FLAG: i32 = 257;
impl Tex {
    /// Before getting into `get_next`, let’s consider the subroutine that
    /// is called when an ‘`\outer`’ control sequence has been scanned or
    /// when the end of a file has been reached. These two cases are distinguished
    /// by `cur_cs`, which is zero at the end of a file.
    ///
    /// §364
    pub fn check_outer_validity(&mut self) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        if self.scanner_status != NORMAL {
            self.deletions_allowed = false;
            if self.cur_cs != 0 {
                if self.state() == TOKEN_LIST || self.name() < 1 || self.name() > 17
                {
                    p = self.get_avail();
                    self.set_info(p, 4095 + self.cur_cs);
                    self.begin_token_list(p, BACKED_UP);
                }
                self.cur_cmd = SPACER;
                self.cur_chr = 32;
            }
            if self.scanner_status > SKIPPING {
                self.runaway();
                if self.cur_cs == 0 {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(264);
                    self.print(680);
                } else {
                    self.cur_cs = 0;
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(264);
                    self.print(681);
                };
                self.print(682);
                p = self.get_avail();
                match self.scanner_status {
                    DEFINING => {
                        self.print(645);
                        self.set_info(p, 637);
                    }
                    MATCHING => {
                        self.print(688);
                        self.set_info(p, self.par_token);
                        self.long_state = OUTER_CALL;
                    }
                    ALIGNING => {
                        self.print(647);
                        self.set_info(p, 637);
                        q = p;
                        p = self.get_avail();
                        self.set_link(p, q);
                        self.set_info(p, 619610);
                        self.align_state = -1000000;
                    }
                    ABSORBING => {
                        self.print(648);
                        self.set_info(p, 637);
                    }
                    _ => {}
                };
                self.begin_token_list(p, INSERTED);
                self.print(683);
                self.sprint_cs(self.warning_index);
                self.help_ptr = 4;
                self.help_line[3] = 684;
                self.help_line[2] = 685;
                self.help_line[1] = 686;
                self.help_line[0] = 687;
                self.error();
            } else {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(674);
                self.print_cmd_chr(IF_TEST, self.cur_if);
                self.print(675);
                self.print_int(self.skip_line);
                self.help_ptr = 3;
                self.help_line[2] = 676;
                self.help_line[1] = 677;
                self.help_line[0] = 678;
                if self.cur_cs != 0 {
                    self.cur_cs = 0;
                } else {
                    self.help_line[2] = 679;
                };
                self.cur_tok = 619613;
                self.ins_error();
            };
            self.deletions_allowed = true;
        }
    }
    /// Sets `cur_cmd`, `cur_chr`, `cur_cs` to next token.
    ///
    /// Now we’re ready to take the plunge into `get_next` itself. Parts of
    /// this routine are executed more often than any other instructions of TeX.
    ///
    /// §369
    pub fn get_next(&mut self) {
        let mut k: i32 = 0;
        let mut t: i32 = 0;
        let mut cat: i32 = 0;
        let mut c: i32 = 0;
        let mut cc: i32 = 0;
        let mut d: i32 = 0;
        'l20_loop: loop {
            self.cur_cs = 0;
            if self.state() != TOKEN_LIST {
                'l25_loop: loop {
                    if self.loc() <= self.limit() {
                        self.cur_chr = self.buffer[self.loc() as usize] as i32;
                        self.set_loc(self.loc() + 1);
                        'l21_loop: loop {
                            self.cur_cmd = self.cat_code(self.cur_chr);
                            match self.state() + self.cur_cmd {
                                10 | 26 | 42 | 27 | 43 => {
                                    continue 'l25_loop;
                                }
                                1 | 17 | 33 => {
                                    'l40: {
                                        if self.loc() > self.limit() {
                                            self.cur_cs = NULL_CS;
                                        } else {
                                            'l26_loop: loop {
                                                k = self.loc();
                                                self.cur_chr = self.buffer[k as usize] as i32;
                                                cat = self.cat_code(self.cur_chr);
                                                k += 1;
                                                if cat == LETTER {
                                                    self.set_state(SKIP_BLANKS);
                                                } else if cat == SPACER {
                                                    self.set_state(SKIP_BLANKS);
                                                } else {
                                                    self.set_state(MID_LINE);
                                                };
                                                if cat == LETTER && k <= self.limit() {
                                                    loop {
                                                        self.cur_chr = self.buffer[k as usize] as i32;
                                                        cat = self.cat_code(self.cur_chr);
                                                        k += 1;
                                                        if cat != LETTER || k > self.limit() {
                                                            break;
                                                        }
                                                    };
                                                    if self.buffer[k as usize] as i32 == self.cur_chr {
                                                        if cat == SUP_MARK {
                                                            if k < self.limit() {
                                                                c = self.buffer[(k + 1) as usize] as i32;
                                                                if c < 128 {
                                                                    d = 2;
                                                                    if c >= 48 && c <= 57 || c >= 97 && c <= 102 {
                                                                        if k + 2 <= self.limit() {
                                                                            cc = self.buffer[(k + 2) as usize] as i32;
                                                                            if cc >= 48 && cc <= 57 || cc >= 97 && cc <= 102 {
                                                                                d += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    if d > 2 {
                                                                        if c <= 57 {
                                                                            self.cur_chr = c - 48;
                                                                        } else {
                                                                            self.cur_chr = c - 87;
                                                                        };
                                                                        if cc <= 57 {
                                                                            self.cur_chr = 16 * self.cur_chr + cc - 48;
                                                                        } else {
                                                                            self.cur_chr = 16 * self.cur_chr + cc - 87;
                                                                        };
                                                                        self.buffer[(k - 1) as usize] = self.cur_chr as u8;
                                                                    } else if c < 64 {
                                                                        self.buffer[(k - 1) as usize] = (c + 64) as u8;
                                                                    } else {
                                                                        self.buffer[(k - 1) as usize] = (c - 64) as u8;
                                                                    };
                                                                    self.set_limit(self.limit() - d);
                                                                    self.first -= d;
                                                                    while k <= self.limit() {
                                                                        self.buffer[k as usize] = self.buffer[(k + d) as usize]
                                                                            as i32 as u8;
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
                                                    if k > self.loc() + 1 {
                                                        self.cur_cs = self.id_lookup(self.loc(), k - self.loc());
                                                        self.set_loc(k);
                                                        break 'l40;
                                                    }
                                                } else if self.buffer[k as usize] as i32 == self.cur_chr {
                                                    if cat == SUP_MARK {
                                                        if k < self.limit() {
                                                            c = self.buffer[(k + 1) as usize] as i32;
                                                            if c < 128 {
                                                                d = 2;
                                                                if c >= 48 && c <= 57 || c >= 97 && c <= 102 {
                                                                    if k + 2 <= self.limit() {
                                                                        cc = self.buffer[(k + 2) as usize] as i32;
                                                                        if cc >= 48 && cc <= 57 || cc >= 97 && cc <= 102 {
                                                                            d += 1;
                                                                        }
                                                                    }
                                                                }
                                                                if d > 2 {
                                                                    if c <= 57 {
                                                                        self.cur_chr = c - 48;
                                                                    } else {
                                                                        self.cur_chr = c - 87;
                                                                    };
                                                                    if cc <= 57 {
                                                                        self.cur_chr = 16 * self.cur_chr + cc - 48;
                                                                    } else {
                                                                        self.cur_chr = 16 * self.cur_chr + cc - 87;
                                                                    };
                                                                    self.buffer[(k - 1) as usize] = self.cur_chr as u8;
                                                                } else if c < 64 {
                                                                    self.buffer[(k - 1) as usize] = (c + 64) as u8;
                                                                } else {
                                                                    self.buffer[(k - 1) as usize] = (c - 64) as u8;
                                                                };
                                                                self.set_limit(self.limit() - d);
                                                                self.first -= d;
                                                                while k <= self.limit() {
                                                                    self.buffer[k as usize] = self.buffer[(k + d) as usize]
                                                                        as i32 as u8;
                                                                    k += 1;
                                                                }
                                                                continue 'l26_loop;
                                                            }
                                                        }
                                                    }
                                                }
                                                self.cur_cs = SINGLE_BASE
                                                    + self.buffer[self.loc() as usize] as i32;
                                                self.set_loc(self.loc() + 1);
                                                break 'l26_loop;
                                            };
                                        };
                                    };
                                    self.cur_cmd = self.eq_type(self.cur_cs);
                                    self.cur_chr = self.equiv(self.cur_cs);
                                    if self.cur_cmd >= OUTER_CALL {
                                        self.check_outer_validity();
                                    }
                                }
                                14 | 30 | 46 => {
                                    self.cur_cs = self.cur_chr + ACTIVE_BASE;
                                    self.cur_cmd = self.eq_type(self.cur_cs);
                                    self.cur_chr = self.equiv(self.cur_cs);
                                    self.set_state(MID_LINE);
                                    if self.cur_cmd >= OUTER_CALL {
                                        self.check_outer_validity();
                                    }
                                }
                                8 | 24 | 40 => {
                                    if self.cur_chr == self.buffer[self.loc() as usize] as i32 {
                                        if self.loc() < self.limit() {
                                            c = self.buffer[(self.loc() + 1) as usize] as i32;
                                            if c < 128 {
                                                self.set_loc(self.loc() + 2);
                                                if c >= 48 && c <= 57 || c >= 97 && c <= 102 {
                                                    if self.loc() <= self.limit() {
                                                        cc = self.buffer[self.loc() as usize] as i32;
                                                        if cc >= 48 && cc <= 57 || cc >= 97 && cc <= 102 {
                                                            self.set_loc(self.loc() + 1);
                                                            if c <= 57 {
                                                                self.cur_chr = c - 48;
                                                            } else {
                                                                self.cur_chr = c - 87;
                                                            };
                                                            if cc <= 57 {
                                                                self.cur_chr = 16 * self.cur_chr + cc - 48;
                                                            } else {
                                                                self.cur_chr = 16 * self.cur_chr + cc - 87;
                                                            };
                                                            continue 'l21_loop;
                                                        }
                                                    }
                                                }
                                                if c < 64 {
                                                    self.cur_chr = c + 64;
                                                } else {
                                                    self.cur_chr = c - 64;
                                                };
                                                continue 'l21_loop;
                                            }
                                        }
                                    }
                                    self.set_state(MID_LINE);
                                }
                                16 | 32 | 48 => {
                                    if self.interaction == ERROR_STOP_MODE {}
                                    self.print_nl(264);
                                    self.print(689);
                                    self.help_ptr = 2;
                                    self.help_line[1] = 690;
                                    self.help_line[0] = 691;
                                    self.deletions_allowed = false;
                                    self.error();
                                    self.deletions_allowed = true;
                                    continue 'l20_loop;
                                }
                                11 => {
                                    self.set_state(SKIP_BLANKS);
                                    self.cur_chr = 32;
                                }
                                6 => {
                                    self.set_loc(self.limit() + 1);
                                    self.cur_cmd = SPACER;
                                    self.cur_chr = 32;
                                }
                                22 | 15 | 31 | 47 => {
                                    self.set_loc(self.limit() + 1);
                                    continue 'l25_loop;
                                }
                                38 => {
                                    self.set_loc(self.limit() + 1);
                                    self.cur_cs = self.par_loc;
                                    self.cur_cmd = self.eq_type(self.cur_cs);
                                    self.cur_chr = self.equiv(self.cur_cs);
                                    if self.cur_cmd >= OUTER_CALL {
                                        self.check_outer_validity();
                                    }
                                }
                                2 => {
                                    self.align_state += 1;
                                }
                                18 | 34 => {
                                    self.set_state(MID_LINE);
                                    self.align_state += 1;
                                }
                                3 => {
                                    self.align_state -= 1;
                                }
                                19 | 35 => {
                                    self.set_state(MID_LINE);
                                    self.align_state -= 1;
                                }
                                20 | 21 | 23 | 25 | 28 | 29 | 36 | 37 | 39 | 41 | 44
                                | 45 => {
                                    self.set_state(MID_LINE);
                                }
                                _ => {}
                            };
                            break 'l21_loop;
                        };
                    } else {
                        self.set_state(NEW_LINE);
                        if self.name() > 17 {
                            self.line += 1;
                            self.first = self.start();
                            if !self.force_eof {
                                if self.name() <= 19 {
                                    if self.pseudo_input() {
                                        self.firm_up_the_line();
                                    } else if self.every_eof() != 0
                                        && !self.eof_seen[(self.index() - 1) as usize]
                                    {
                                        self.set_limit(self.first - 1);
                                        self.eof_seen[(self.index() - 1) as usize] = true;
                                        self.begin_token_list(self.every_eof(), EVERY_EOF_TEXT);
                                        continue 'l20_loop;
                                    } else {
                                        self.force_eof = true;
                                    };
                                } else if {
                                    let mut t0 = take(
                                        &mut self.input_file[(self.index() - 1) as usize],
                                    );
                                    let r1 = self.input_ln(&mut t0, true);
                                    self.input_file[(self.index() - 1) as usize] = t0;
                                    r1
                                } {
                                    self.firm_up_the_line();
                                } else if self.every_eof() != 0
                                    && !self.eof_seen[(self.index() - 1) as usize]
                                {
                                    self.set_limit(self.first - 1);
                                    self.eof_seen[(self.index() - 1) as usize] = true;
                                    self.begin_token_list(self.every_eof(), EVERY_EOF_TEXT);
                                    continue 'l20_loop;
                                } else {
                                    self.force_eof = true;
                                };
                            }
                            if self.force_eof {
                                if self.tracing_nesting() > 0 {
                                    if self.grp_stack[self.in_open as usize]
                                        != self.cur_boundary
                                        || self.if_stack[self.in_open as usize] != self.cond_ptr
                                    {
                                        self.file_warning();
                                    }
                                }
                                if self.name() >= 19 {
                                    self.print_char(41);
                                    self.open_parens -= 1;
                                    self.term_out.flush();
                                }
                                self.force_eof = false;
                                self.end_file_reading();
                                self.check_outer_validity();
                                continue 'l20_loop;
                            }
                            if self.end_line_char() < 0 || self.end_line_char() > 255 {
                                self.set_limit(self.limit() - 1);
                            } else {
                                self.buffer[self.limit() as usize] = self.end_line_char()
                                    as u8;
                            };
                            self.first = self.limit() + 1;
                            self.set_loc(self.start());
                        } else {
                            if !self.terminal_input() {
                                self.cur_cmd = 0;
                                self.cur_chr = 0;
                                return;
                            }
                            if self.input_ptr > 0 {
                                self.end_file_reading();
                                continue 'l20_loop;
                            }
                            if self.selector < LOG_ONLY {
                                self.open_log_file();
                            }
                            if self.interaction > NONSTOP_MODE {
                                if self.end_line_char() < 0 || self.end_line_char() > 255 {
                                    self.set_limit(self.limit() + 1);
                                }
                                if self.limit() == self.start() {
                                    self.print_nl(692);
                                }
                                self.print_ln();
                                self.first = self.start();
                                self.print(42);
                                self.term_input();
                                self.set_limit(self.last);
                                if self.end_line_char() < 0 || self.end_line_char() > 255 {
                                    self.set_limit(self.limit() - 1);
                                } else {
                                    self.buffer[self.limit() as usize] = self.end_line_char()
                                        as u8;
                                };
                                self.first = self.limit() + 1;
                                self.set_loc(self.start());
                            } else {
                                self.fatal_error(693);
                            };
                        };
                        if self.interrupt != 0 {
                            self.pause_for_instructions();
                        }
                        continue 'l25_loop;
                    };
                    break 'l25_loop;
                };
            } else if self.loc() != 0 {
                t = self.info(self.loc());
                self.set_loc(self.link(self.loc()));
                if t >= 4095 {
                    self.cur_cs = t - 4095;
                    self.cur_cmd = self.eq_type(self.cur_cs);
                    self.cur_chr = self.equiv(self.cur_cs);
                    if self.cur_cmd >= OUTER_CALL {
                        if self.cur_cmd == DONT_EXPAND {
                            self.cur_cs = self.info(self.loc()) - 4095;
                            self.set_loc(0);
                            self.cur_cmd = self.eq_type(self.cur_cs);
                            self.cur_chr = self.equiv(self.cur_cs);
                            if self.cur_cmd > MAX_COMMAND {
                                self.cur_cmd = RELAX;
                                self.cur_chr = NO_EXPAND_FLAG;
                            }
                        } else {
                            self.check_outer_validity();
                        };
                    }
                } else {
                    self.cur_cmd = t / 256;
                    self.cur_chr = t % 256;
                    match self.cur_cmd {
                        LEFT_BRACE => {
                            self.align_state += 1;
                        }
                        RIGHT_BRACE => {
                            self.align_state -= 1;
                        }
                        OUT_PARAM => {
                            self.begin_token_list(
                                self
                                    .param_stack[(self.param_start() + self.cur_chr - 1)
                                    as usize],
                                PARAMETER,
                            );
                            continue 'l20_loop;
                        }
                        _ => {}
                    };
                };
            } else {
                self.end_token_list();
                continue 'l20_loop;
            };
            if self.cur_cmd <= CAR_RET {
                if self.cur_cmd >= TAB_MARK {
                    if self.align_state == 0 {
                        if self.scanner_status == ALIGNING || self.cur_align == 0 {
                            self.fatal_error(671);
                        }
                        self.cur_cmd = self.extra_info(self.cur_align);
                        self.set_extra_info(self.cur_align, self.cur_chr);
                        if self.cur_cmd == OMIT {
                            self.begin_token_list(4999989, V_TEMPLATE);
                        } else {
                            self.begin_token_list(
                                self.v_part(self.cur_align),
                                V_TEMPLATE,
                            );
                        };
                        self.align_state = 1000000;
                        continue 'l20_loop;
                    }
                }
            }
            break 'l20_loop;
        };
    }
    /// If the user has set the `pausing` parameter to some positive value,
    /// and if nonstop mode has not been selected, each line of input is displayed
    /// on the terminal and the transcript file, followed by ‘`=>`’.
    /// TeX waits for a response. If the response is simply `carriage_return`, the
    /// line is accepted as it stands, otherwise the line typed is
    /// used instead of the line in the file.
    ///
    /// §391
    pub fn firm_up_the_line(&mut self) {
        let mut k: i32 = 0;
        self.set_limit(self.last);
        if self.pausing() > 0 {
            if self.interaction > NONSTOP_MODE {
                self.print_ln();
                if self.start() < self.limit() {
                    for i0 in self.start()..=self.limit() - 1 {
                        k = i0;
                        self.print(self.buffer[k as usize] as i32);
                    }
                }
                self.first = self.limit();
                self.print(694);
                self.term_input();
                if self.last > self.first {
                    for i1 in self.first..=self.last - 1 {
                        k = i1;
                        self.buffer[(k + self.start() - self.first) as usize] = self
                            .buffer[k as usize] as i32 as u8;
                    }
                    self.set_limit(self.start() + self.last - self.first);
                }
            }
        }
    }
    /// Sets `cur_cmd`, `cur_chr`, `cur_tok`.
    ///
    /// No new control sequences will be defined except during a call of
    /// `get_token`, or when `\csname` compresses a token list, because
    /// `no_new_control_sequence` is always `true` at other times.
    ///
    /// §393
    pub fn get_token(&mut self) {
        self.no_new_control_sequence = false;
        self.get_next();
        self.no_new_control_sequence = true;
        if self.cur_cs == 0 {
            self.cur_tok = self.cur_cmd * 256 + self.cur_chr;
        } else {
            self.cur_tok = 4095 + self.cur_cs;
        };
    }
}
