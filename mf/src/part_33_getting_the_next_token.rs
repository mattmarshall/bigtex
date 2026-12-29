//! Part 33: Getting the next token
//!
//! # §658
//!
//! The heart of METAFONT’s input mechanism is the `get_next` procedure, which
//! we shall develop in the next few sections of the program. Perhaps we
//! shouldn’t actually call it the “heart,” however; it really acts as METAFONT’s
//! eyes and mouth, reading the source files and gobbling them up. And it also
//! helps METAFONT to regurgitate stored token lists that are to be processed again.
//!
//! The main duty of `get_next` is to input one token and to set `cur_cmd`
//! and `cur_mod` to that token’s command code and modifier. Furthermore, if
//! the input token is a symbolic token, that token’s `hash` address
//! is stored in `cur_sym`; otherwise `cur_sym` is set to zero.
//!
//! Underlying this simple description is a certain amount of complexity
//! because of all the cases that need to be handled.
//! However, the inner loop of `get_next` is reasonably short and fast.
//!
//! # §659
//!
//! Before getting into `get_next`, we need to consider a mechanism by which
//! METAFONT helps keep errors from propagating too far. Whenever the program goes
//! into a mode where it keeps calling `get_next` repeatedly until a certain
//! condition is met, it sets `scanner_status` to some value other than `normal`.
//! Then if an input file ends, or if an ‘`outer`’ symbol appears,
//! an appropriate error recovery will be possible.
//!
//! The global variable `warning_info` helps in this error recovery by providing
//! additional information. For example, `warning_info` might indicate the
//! name of a macro whose replacement text is being scanned.
//!
//! # §664
//!
//! As we consider various kinds of errors, it is also appropriate to
//! change the first line of the help message just given; `help_line[3]`
//! points to the string that might be changed.
//!
//! # §666
//!
//! We need to mention a procedure that may be called by `get_next`.
//!
//! # §668
//!
//! When a symbolic token is declared to be ‘`outer`’, its command code
//! is increased by `outer_tag`.
//!
//! # §669
//!
//! A percent sign appears in `buffer[limit]`; this makes it unnecessary
//! to have a special test for end-of-line.
//!
//! # §670
//!
//! We go to `restart` instead of to `switch`, because we might enter
//! `token_state` after the error has been dealt with
//! (cf. `clear_for_error_prompt`).
//!
//! # §672
//!
//! We go to `restart` after this error message, not to `switch`,
//! because the `clear_for_error_prompt` routine might have reinstated
//! `token_state` after `error` has finished.
//!
//! # §676
//!
//! Let’s consider now what happens when `get_next` is looking at a token list.
//!
//! # §679
//!
//! All of the easy branches of `get_next` have now been taken care of.
//! There is one more branch.
//!
//! # §680
//!
//! The global variable `force_eof` is normally `false`; it is set `true`
//! by an `endinput` command.
use super::*;
/// `scanner_status` when a `text` parameter is being scanned.
///
/// §659
pub const ABSORBING: i32 = 3;
/// `scanner_status` when junk after a statement is being ignored.
///
/// §659
pub const FLUSHING: i32 = 2;
/// `scanner_status` when a `for` loop is being scanned.
///
/// §659
pub const LOOP_DEFINING: i32 = 6;
/// `scanner_status` at “quiet times”.
///
/// §659
pub const NORMAL: i32 = 0;
/// `scanner_status` when a macro `def` is being scanned.
///
/// §659
pub const OP_DEFINING: i32 = 5;
/// `scanner_status` when false conditional text is being skipped.
///
/// §659
pub const SKIPPING: i32 = 1;
/// `scanner_status` when a `vardef` is being scanned.
///
/// §659
pub const VAR_DEFINING: i32 = 4;
impl Mf {
    /// The `runaway` procedure displays the first part of the text that occurred
    /// when METAFONT began its special `scanner_status`, if that text has been saved.
    ///
    /// §665
    pub fn runaway(&mut self) {
        if self.scanner_status > FLUSHING {
            self.print_nl(637);
            match self.scanner_status {
                ABSORBING => {
                    self.print(638);
                }
                VAR_DEFINING | OP_DEFINING => {
                    self.print(639);
                }
                LOOP_DEFINING => {
                    self.print(640);
                }
                _ => {}
            };
            self.print_ln();
            self.show_token_list(self.link(29998), MEM_MIN, ERROR_LINE - 10, 0);
        }
    }
    /// The following subroutine
    /// is called when an ‘`outer`’ symbolic token has been scanned or
    /// when the end of a file has been reached. These two cases are distinguished
    /// by `cur_sym`, which is zero at the end of a file.
    ///
    /// §661
    pub fn check_outer_validity(&mut self) -> bool {
        let mut ret: bool = false;
        let mut p: i32 = 0;
        if self.scanner_status == NORMAL {
            ret = true;
        } else {
            self.deletions_allowed = false;
            if self.cur_sym != 0 {
                p = self.get_avail();
                self.set_info(p, self.cur_sym);
                self.begin_token_list(p, BACKED_UP);
            }
            if self.scanner_status > SKIPPING {
                self.runaway();
                if self.cur_sym == 0 {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(261);
                    self.print(622);
                } else {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(261);
                    self.print(623);
                };
                self.print(624);
                self.help_ptr = 4;
                self.help_line[3] = 625;
                self.help_line[2] = 626;
                self.help_line[1] = 627;
                self.help_line[0] = 628;
                match self.scanner_status {
                    FLUSHING => {
                        self.print(629);
                        self.help_line[3] = 630;
                        self.cur_sym = 2363;
                    }
                    ABSORBING => {
                        self.print(631);
                        self.help_line[3] = 632;
                        if self.warning_info == 0 {
                            self.cur_sym = 2367;
                        } else {
                            self.cur_sym = 2359;
                            self.set_equiv(2359, self.warning_info);
                        };
                    }
                    VAR_DEFINING | OP_DEFINING => {
                        self.print(633);
                        if self.scanner_status == OP_DEFINING {
                            self.slow_print(self.text(self.warning_info));
                        } else {
                            self.print_variable_name(self.warning_info);
                        };
                        self.cur_sym = 2365;
                    }
                    LOOP_DEFINING => {
                        self.print(634);
                        self.slow_print(self.text(self.warning_info));
                        self.print(635);
                        self.help_line[3] = 636;
                        self.cur_sym = 2364;
                    }
                    _ => {}
                };
                self.ins_error();
            } else {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(617);
                self.print_int(self.warning_info);
                self.help_ptr = 3;
                self.help_line[2] = 618;
                self.help_line[1] = 619;
                self.help_line[0] = 620;
                if self.cur_sym == 0 {
                    self.help_line[2] = 621;
                }
                self.cur_sym = 2366;
                self.ins_error();
            };
            self.deletions_allowed = true;
            ret = false;
        };
        ret
    }
    /// Sets `cur_cmd`, `cur_mod`, `cur_sym` to next token.
    ///
    /// And now we’re ready to take the plunge into `get_next` itself.
    ///
    /// §667
    pub fn get_next(&mut self) {
        let mut k: i32 = 0;
        let mut c: i32 = 0;
        let mut class: i32 = 0;
        let mut n: i32 = 0;
        let mut f: i32 = 0;
        'l20_loop: loop {
            self.cur_sym = 0;
            if self.file_state() {
                'l40: {
                    'l87: {
                        'l86: {
                            'l30: {
                                'l85: {
                                    'l25_loop: loop {
                                        c = self.buffer[self.loc() as usize] as i32;
                                        self.set_loc(self.loc() + 1);
                                        class = self.char_class[c as usize] as i32;
                                        match class {
                                            DIGIT_CLASS => {
                                                break 'l85;
                                            }
                                            PERIOD_CLASS => {
                                                class = self
                                                    .char_class[self.buffer[self.loc() as usize] as i32
                                                    as usize] as i32;
                                                if class > PERIOD_CLASS {
                                                    continue 'l25_loop;
                                                } else if class < PERIOD_CLASS {
                                                    n = 0;
                                                    break 'l86;
                                                }
                                            }
                                            SPACE_CLASS => {
                                                continue 'l25_loop;
                                            }
                                            PERCENT_CLASS => {
                                                if self.name() > 2 {
                                                    self.line += 1;
                                                    self.first = self.start();
                                                    if !self.force_eof {
                                                        if {
                                                            let mut t0 = take(
                                                                &mut self.input_file[(self.index() - 1) as usize],
                                                            );
                                                            let r1 = self.input_ln(&mut t0, true);
                                                            self.input_file[(self.index() - 1) as usize] = t0;
                                                            r1
                                                        } {
                                                            self.firm_up_the_line();
                                                        } else {
                                                            self.force_eof = true;
                                                        };
                                                    }
                                                    if self.force_eof {
                                                        self.print_char(41);
                                                        self.open_parens -= 1;
                                                        self.term_out.flush();
                                                        self.force_eof = false;
                                                        self.end_file_reading();
                                                        if self.check_outer_validity() {
                                                            continue 'l20_loop;
                                                        } else {
                                                            continue 'l20_loop;
                                                        };
                                                    }
                                                    self.buffer[self.limit() as usize] = 37;
                                                    self.first = self.limit() + 1;
                                                    self.set_loc(self.start());
                                                } else {
                                                    if self.input_ptr > 0 {
                                                        self.end_file_reading();
                                                        continue 'l20_loop;
                                                    }
                                                    if self.selector < LOG_ONLY {
                                                        self.open_log_file();
                                                    }
                                                    if self.interaction > NONSTOP_MODE {
                                                        if self.limit() == self.start() {
                                                            self.print_nl(651);
                                                        }
                                                        self.print_ln();
                                                        self.first = self.start();
                                                        self.print(42);
                                                        self.term_input();
                                                        self.set_limit(self.last);
                                                        self.buffer[self.limit() as usize] = 37;
                                                        self.first = self.limit() + 1;
                                                        self.set_loc(self.start());
                                                    } else {
                                                        self.fatal_error(652);
                                                    };
                                                };
                                                if self.interrupt != 0 {
                                                    self.pause_for_instructions();
                                                }
                                                continue 'l25_loop;
                                            }
                                            STRING_CLASS => {
                                                if self.buffer[self.loc() as usize] as i32 == 34 {
                                                    self.cur_mod = 285;
                                                } else {
                                                    k = self.loc();
                                                    self.buffer[(self.limit() + 1) as usize] = 34;
                                                    loop {
                                                        self.set_loc(self.loc() + 1);
                                                        if self.buffer[self.loc() as usize] as i32 == 34 {
                                                            break;
                                                        }
                                                    };
                                                    if self.loc() > self.limit() {
                                                        self.set_loc(self.limit());
                                                        if self.interaction == ERROR_STOP_MODE {}
                                                        self.print_nl(261);
                                                        self.print(644);
                                                        self.help_ptr = 3;
                                                        self.help_line[2] = 645;
                                                        self.help_line[1] = 646;
                                                        self.help_line[0] = 647;
                                                        self.deletions_allowed = false;
                                                        self.error();
                                                        self.deletions_allowed = true;
                                                        continue 'l20_loop;
                                                    }
                                                    if self.loc() == k + 1
                                                        && self.length(self.buffer[k as usize] as i32) == 1
                                                    {
                                                        self.cur_mod = self.buffer[k as usize] as i32;
                                                    } else {
                                                        if self.pool_ptr + self.loc() - k > self.max_pool_ptr {
                                                            if self.pool_ptr + self.loc() - k > POOL_SIZE {
                                                                self.overflow(257, POOL_SIZE - self.init_pool_ptr);
                                                            }
                                                            self.max_pool_ptr = self.pool_ptr + self.loc() - k;
                                                        }
                                                        loop {
                                                            self.str_pool[self.pool_ptr as usize] = self
                                                                .buffer[k as usize] as i32 as u8;
                                                            self.pool_ptr += 1;
                                                            k += 1;
                                                            if k == self.loc() {
                                                                break;
                                                            }
                                                        };
                                                        self.cur_mod = self.make_string();
                                                    };
                                                };
                                                self.set_loc(self.loc() + 1);
                                                self.cur_cmd = STRING_TOKEN;
                                                return;
                                            }
                                            5 | 6 | 7 | 8 => {
                                                k = self.loc() - 1;
                                                break 'l40;
                                            }
                                            INVALID_CLASS => {
                                                if self.interaction == ERROR_STOP_MODE {}
                                                self.print_nl(261);
                                                self.print(641);
                                                self.help_ptr = 2;
                                                self.help_line[1] = 642;
                                                self.help_line[0] = 643;
                                                self.deletions_allowed = false;
                                                self.error();
                                                self.deletions_allowed = true;
                                                continue 'l20_loop;
                                            }
                                            _ => {}
                                        };
                                        k = self.loc() - 1;
                                        while self
                                            .char_class[self.buffer[self.loc() as usize] as i32
                                            as usize] as i32 == class
                                        {
                                            self.set_loc(self.loc() + 1);
                                        }
                                        break 'l40;
                                    };
                                };
                                n = c - 48;
                                while self
                                    .char_class[self.buffer[self.loc() as usize] as i32
                                    as usize] as i32 == DIGIT_CLASS
                                {
                                    if n < 4096 {
                                        n = 10 * n + self.buffer[self.loc() as usize] as i32 - 48;
                                    }
                                    self.set_loc(self.loc() + 1);
                                }
                                if self.buffer[self.loc() as usize] as i32 == 46 {
                                    if self
                                        .char_class[self.buffer[(self.loc() + 1) as usize] as i32
                                        as usize] as i32 == DIGIT_CLASS
                                    {
                                        break 'l30;
                                    }
                                }
                                f = 0;
                                break 'l87;
                            };
                            self.set_loc(self.loc() + 1);
                        };
                        k = 0;
                        loop {
                            if k < 17 {
                                self.dig[k as usize] = (self.buffer[self.loc() as usize]
                                    as i32 - 48) as u8;
                                k += 1;
                            }
                            self.set_loc(self.loc() + 1);
                            if self
                                .char_class[self.buffer[self.loc() as usize] as i32
                                as usize] as i32 != DIGIT_CLASS
                            {
                                break;
                            }
                        };
                        f = self.round_decimals(k);
                        if f == 65536 {
                            n += 1;
                            f = 0;
                        }
                    };
                    if n < 4096 {
                        self.cur_mod = n * 65536 + f;
                    } else {
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(261);
                        self.print(648);
                        self.help_ptr = 2;
                        self.help_line[1] = 649;
                        self.help_line[0] = 650;
                        self.deletions_allowed = false;
                        self.error();
                        self.deletions_allowed = true;
                        self.cur_mod = 268435455;
                    };
                    self.cur_cmd = NUMERIC_TOKEN;
                    return;
                };
                self.cur_sym = self.id_lookup(k, self.loc() - k);
            } else if self.loc() >= self.hi_mem_min {
                self.cur_sym = self.info(self.loc());
                self.set_loc(self.link(self.loc()));
                if self.cur_sym >= 2370 {
                    if self.cur_sym >= 2520 {
                        if self.cur_sym >= 2670 {
                            self.cur_sym -= PARAM_SIZE;
                        }
                        self.begin_token_list(
                            self
                                .param_stack[(self.param_start() + self.cur_sym - 2520)
                                as usize] as i32,
                            PARAMETER,
                        );
                        continue 'l20_loop;
                    } else {
                        self.cur_cmd = CAPSULE_TOKEN;
                        self.cur_mod = self
                            .param_stack[(self.param_start() + self.cur_sym - 2370)
                            as usize] as i32;
                        self.cur_sym = 0;
                        return;
                    };
                }
            } else if self.loc() > MEM_MIN {
                if self.name_type(self.loc()) == TOKEN {
                    self.cur_mod = self.value(self.loc());
                    if self.type_(self.loc()) == KNOWN {
                        self.cur_cmd = NUMERIC_TOKEN;
                    } else {
                        self.cur_cmd = STRING_TOKEN;
                        if (self.str_ref[self.cur_mod as usize] as i32) < MAX_STR_REF
                        {
                            self.str_ref[self.cur_mod as usize] = (self
                                .str_ref[self.cur_mod as usize] as i32 + 1) as u8;
                        }
                    };
                } else {
                    self.cur_mod = self.loc();
                    self.cur_cmd = CAPSULE_TOKEN;
                };
                self.set_loc(self.link(self.loc()));
                return;
            } else {
                self.end_token_list();
                continue 'l20_loop;
            };
            self.cur_cmd = self.eq_type(self.cur_sym);
            self.cur_mod = self.equiv(self.cur_sym);
            if self.cur_cmd >= OUTER_TAG {
                if self.check_outer_validity() {
                    self.cur_cmd -= OUTER_TAG;
                } else {
                    continue 'l20_loop;
                };
            }
            break 'l20_loop;
        };
    }
    /// If the user has set the `pausing` parameter to some positive value,
    /// and if nonstop mode has not been selected, each line of input is displayed
    /// on the terminal and the transcript file, followed by ‘`=>`’.
    /// METAFONT waits for a response. If the response is null (i.e., if nothing is
    /// typed except perhaps a few blank spaces), the original
    /// line is accepted as it stands; otherwise the line typed is
    /// used instead of the line in the file.
    ///
    /// §682
    pub fn firm_up_the_line(&mut self) {
        let mut k: i32 = 0;
        self.set_limit(self.last);
        if self.internal[30] > 0 {
            if self.interaction > NONSTOP_MODE {
                self.print_ln();
                if self.start() < self.limit() {
                    for i0 in self.start()..=self.limit() - 1 {
                        k = i0;
                        self.print(self.buffer[k as usize] as i32);
                    }
                }
                self.first = self.limit();
                self.print(653);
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
}
