//! Part 6: Reporting errors
//!
//! # §75
//!
//! When something anomalous is detected, TeX typically does something like this:
//!
//! ~~~text
//! \vbox{\halign{#\hfil\cr
//! |print_err("Something anomalous has been detected");|\cr
//! |help3("This is the first line of my offer to help.")|\cr
//! |("This is the second line. I'm trying to")|\cr
//! |("explain the best way for you to proceed.");|\cr
//! |error;|\cr}}
//! ~~~
//!
//! A two-line help message would be given using `help2`, etc.; these informal
//! helps should use simple vocabulary that complements the words used in the
//! official error message that was printed. (Outside the U.S.A., the help
//! messages should preferably be translated into the local vernacular. Each
//! line of help is at most 60 characters long, in the present implementation,
//! so that `max_print_line` will not be exceeded.)
//!
//! The `print_err` procedure supplies a ‘`!`’ before the official message,
//! and makes sure that the terminal is awake if a stop is going to occur.
//! The `error` procedure supplies a ‘`.`’ after the official message, then it
//! shows the location of the error; and if `interaction=error_stop_mode`,
//! it also enters into a dialog with the user, during which time the help
//! message may be printed.
//!
//! # §76
//!
//! The global variable `interaction` has four settings, representing increasing
//! amounts of user interaction:
//!
//! # §78
//!
//! TeX is careful not to call `error` when the print `selector` setting
//! might be unusual. The only possible values of `selector` at the time of
//! error messages are
//!
//! - `no_print` (when `interaction=batch_mode`
//! and `log_file` not yet open);
//!
//! - `term_only` (when `interaction>batch_mode` and `log_file` not yet open);
//!
//! - `log_only` (when `interaction=batch_mode` and `log_file` is open);
//!
//! - `term_and_log` (when `interaction>batch_mode` and `log_file` is open).
//!
//! # §79
//!
//! A global variable `deletions_allowed` is set `false` if the `get_next`
//! routine is active when `error` is called; this ensures that `get_next`
//! and related routines like `get_token` will never be called recursively.
//! A similar interlock is provided by `set_box_allowed`.
//!
//! The global variable `history` records the worst level of error that
//! has been detected. It has four possible values: `spotless`, `warning_issued`,
//! `error_message_issued`, and `fatal_error_stop`.
//!
//! Another global variable, `error_count`, is increased by one when an
//! `error` occurs without an interactive dialog, and it is reset to zero at
//! the end of every paragraph.  If `error_count` reaches 100, TeX decides
//! that there is no point in continuing further.
//!
//! # §80
//!
//! The value of `history` is initially `fatal_error_stop`, but it will
//! be changed to `spotless` if TeX survives the initialization process.
//!
//! # §81
//!
//! Since errors can be detected almost anywhere in TeX, we want to declare the
//! error procedures near the beginning of the program. But the error procedures
//! in turn use some other procedures, which need to be declared `forward`
//! before we get to `error` itself.
//!
//! It is possible for `error` to be called recursively if some error arises
//! when `get_token` is being used to delete a token, and/or if some fatal error
//! occurs while TeX is trying to fix a non-fatal one. But such recursion
//! is never more than two levels deep.
//!
//! # §82
//!
//! Individual lines of help are recorded in the array `help_line`, which
//! contains entries in positions `0..(help_ptr-1)`. They should be printed
//! in reverse order, i.e., with `help_line[0]` appearing last.
//!
//! # §87
//!
//! It is desirable to provide an ‘`E`’ option here that gives the user
//! an easy way to return from TeX to the system editor, with the offending
//! line ready to be edited. But such an extension requires some system
//! wizardry, so the present implementation simply types out the name of the
//! file that should be
//! edited and the relevant line number.
//!
//! There is a secret ‘`D`’ option available when the debugging routines haven’t
//! been commented out.
//!
//! # §89
//!
//! Here the author of TeX apologizes for making use of the numerical
//! relation between `"Q"`, `"R"`, `"S"`, and the desired interaction settings
//! `batch_mode`, `nonstop_mode`, `scroll_mode`.
//!
//! # §90
//!
//! When the following code is executed, `buffer[(first+1)..(last-1)]` may
//! contain the material inserted by the user; otherwise another prompt will
//! be given. In order to understand this part of the program fully, you need
//! to be familiar with TeX’s input stacks.
//!
//! # §91
//!
//! We allow deletion of up to 99 tokens at a time.
//!
//! # §99
//!
//! Users occasionally want to interrupt TeX while it’s running.
//! If the Pascal runtime system allows this, one can implement
//! a routine that sets the global variable `interrupt` to some nonzero value
//! when such an interrupt is signalled. Otherwise there is probably at least
//! a way to make `interrupt` nonzero using the Pascal debugger.
use super::*;
/// Omits all stops and omits terminal output.
///
/// §76
pub const BATCH_MODE: i32 = 0;
/// `history` value when `error` has been called.
///
/// §79
pub const ERROR_MESSAGE_ISSUED: i32 = 2;
/// Stops at every opportunity to interact.
///
/// §76
pub const ERROR_STOP_MODE: i32 = 3;
/// `history` value when termination was premature.
///
/// §79
pub const FATAL_ERROR_STOP: i32 = 3;
/// Omits all stops.
///
/// §76
pub const NONSTOP_MODE: i32 = 1;
/// Omits error stops.
///
/// §76
pub const SCROLL_MODE: i32 = 2;
/// `history` value when nothing has been amiss yet.
///
/// §79
pub const SPOTLESS: i32 = 0;
/// `history` value when `begin_diagnostic` has been called.
///
/// §79
pub const WARNING_ISSUED: i32 = 1;
impl Tex {
    /// The `jump_out` procedure just cuts across all active procedure levels and
    /// goes to `end_of_TEX`. This is the only nontrivial `goto` statement in the
    /// whole program. It is used when there is no recovery from a particular error.
    ///
    /// Some Pascal compilers do not implement non-local `goto` statements.
    /// In such cases the body of `jump_out` should simply be
    /// ‘`close_files_and_terminate`; ’ followed by a call on some system
    /// procedure that quietly terminates the program.
    ///
    /// §84
    pub fn jump_out(&mut self) {
        exit_to(9998);
    }
    /// Completes the job of error reporting.
    ///
    /// Here now is the general `error` routine.
    ///
    /// §85
    pub fn error(&mut self) {
        let mut c: i32 = 0;
        let mut s1: i32 = 0;
        let mut s2: i32 = 0;
        let mut s3: i32 = 0;
        let mut s4: i32 = 0;
        if self.history < ERROR_MESSAGE_ISSUED {
            self.history = ERROR_MESSAGE_ISSUED;
        }
        self.print_char(46);
        self.show_context();
        if self.interaction == ERROR_STOP_MODE {
            loop {
                'l22_loop: loop {
                    if self.interaction != ERROR_STOP_MODE {
                        return;
                    }
                    self.clear_for_error_prompt();
                    self.print(264);
                    self.term_input();
                    if self.last == self.first {
                        return;
                    }
                    c = self.buffer[self.first as usize] as i32;
                    if c >= 97 {
                        c -= 32;
                    }
                    match c {
                        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                            if self.deletions_allowed {
                                s1 = self.cur_tok;
                                s2 = self.cur_cmd;
                                s3 = self.cur_chr;
                                s4 = self.align_state;
                                self.align_state = 1000000;
                                self.ok_to_interrupt = false;
                                if self.last > self.first + 1
                                    && self.buffer[(self.first + 1) as usize] as i32 >= 48
                                    && self.buffer[(self.first + 1) as usize] as i32 <= 57
                                {
                                    c = c * 10 + self.buffer[(self.first + 1) as usize] as i32
                                        - 528;
                                } else {
                                    c -= 48;
                                };
                                while c > 0 {
                                    self.get_token();
                                    c -= 1;
                                }
                                self.cur_tok = s1;
                                self.cur_cmd = s2;
                                self.cur_chr = s3;
                                self.align_state = s4;
                                self.ok_to_interrupt = true;
                                self.help_ptr = 2;
                                self.help_line[1] = 279;
                                self.help_line[0] = 280;
                                self.show_context();
                                continue 'l22_loop;
                            }
                        }
                        69 => {
                            if self.base_ptr > 0 {
                                if self.input_stack[self.base_ptr as usize].name_field
                                    >= 256
                                {
                                    self.print_nl(265);
                                    self.slow_print(
                                        self.input_stack[self.base_ptr as usize].name_field,
                                    );
                                    self.print(266);
                                    self.print_int(self.line);
                                    self.interaction = SCROLL_MODE;
                                    self.jump_out();
                                }
                            }
                        }
                        72 => {
                            if self.use_err_help {
                                self.give_err_help();
                                self.use_err_help = false;
                            } else {
                                if self.help_ptr == 0 {
                                    self.help_ptr = 2;
                                    self.help_line[1] = 281;
                                    self.help_line[0] = 282;
                                }
                                loop {
                                    self.help_ptr -= 1;
                                    self.print(self.help_line[self.help_ptr as usize]);
                                    self.print_ln();
                                    if self.help_ptr == 0 {
                                        break;
                                    }
                                };
                            };
                            self.help_ptr = 4;
                            self.help_line[3] = 283;
                            self.help_line[2] = 282;
                            self.help_line[1] = 284;
                            self.help_line[0] = 285;
                            continue 'l22_loop;
                        }
                        73 => {
                            self.begin_file_reading();
                            if self.last > self.first + 1 {
                                self.set_loc(self.first + 1);
                                self.buffer[self.first as usize] = 32;
                            } else {
                                self.print(278);
                                self.term_input();
                                self.set_loc(self.first);
                            };
                            self.first = self.last;
                            self.cur_input.limit_field = self.last - 1;
                            return;
                        }
                        81 | 82 | 83 => {
                            self.error_count = 0;
                            self.interaction = BATCH_MODE + c - 81;
                            self.print(273);
                            match c {
                                81 => {
                                    self.print_esc(274);
                                    self.selector -= 1;
                                }
                                82 => {
                                    self.print_esc(275);
                                }
                                83 => {
                                    self.print_esc(276);
                                }
                                _ => {}
                            };
                            self.print(277);
                            self.print_ln();
                            self.term_out.flush();
                            return;
                        }
                        88 => {
                            self.interaction = SCROLL_MODE;
                            self.jump_out();
                        }
                        _ => {}
                    };
                    self.print(267);
                    self.print_nl(268);
                    self.print_nl(269);
                    if self.base_ptr > 0 {
                        if self.input_stack[self.base_ptr as usize].name_field >= 256
                        {
                            self.print(270);
                        }
                    }
                    if self.deletions_allowed {
                        self.print_nl(271);
                    }
                    self.print_nl(272);
                    break 'l22_loop;
                };
            };
        }
        self.error_count += 1;
        if self.error_count == 100 {
            self.print_nl(263);
            self.history = FATAL_ERROR_STOP;
            self.jump_out();
        }
        if self.interaction > BATCH_MODE {
            self.selector -= 1;
        }
        if self.use_err_help {
            self.print_ln();
            self.give_err_help();
        } else {
            while self.help_ptr > 0 {
                self.help_ptr -= 1;
                self.print_nl(self.help_line[self.help_ptr as usize]);
            }
        };
        self.print_ln();
        if self.interaction > BATCH_MODE {
            self.selector += 1;
        }
        self.print_ln();
    }
    /// Prints `s`, and that’s it.
    ///
    /// The following procedure prints TeX’s last words before dying.
    ///
    /// §96
    pub fn fatal_error(&mut self, mut s: i32) {
        self.normalize_selector();
        if self.interaction == ERROR_STOP_MODE {}
        self.print_nl(262);
        self.print(287);
        self.help_ptr = 1;
        self.help_line[0] = s;
        if self.interaction == ERROR_STOP_MODE {
            self.interaction = SCROLL_MODE;
        }
        if self.log_opened {
            self.error();
        }
        self.history = FATAL_ERROR_STOP;
        self.jump_out();
    }
    /// Stop due to finiteness.
    ///
    /// Here is the most dreaded error message.
    ///
    /// §97
    pub fn overflow(&mut self, mut s: i32, mut n: i32) {
        self.normalize_selector();
        if self.interaction == ERROR_STOP_MODE {}
        self.print_nl(262);
        self.print(288);
        self.print(s);
        self.print_char(61);
        self.print_int(n);
        self.print_char(93);
        self.help_ptr = 2;
        self.help_line[1] = 289;
        self.help_line[0] = 290;
        if self.interaction == ERROR_STOP_MODE {
            self.interaction = SCROLL_MODE;
        }
        if self.log_opened {
            self.error();
        }
        self.history = FATAL_ERROR_STOP;
        self.jump_out();
    }
    /// Consistency check violated; `s` tells where.
    ///
    /// The program might sometime run completely amok, at which point there is
    /// no choice but to stop. If no previous error has been detected, that’s bad
    /// news; a message is printed that is really intended for the TeX maintenance person instead of the user (unless the user has been
    /// particularly diabolical).  The index entries for ‘this can’t happen’ may
    /// help to pinpoint the problem.
    ///
    /// §98
    pub fn confusion(&mut self, mut s: i32) {
        self.normalize_selector();
        if self.history < ERROR_MESSAGE_ISSUED {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(262);
            self.print(291);
            self.print(s);
            self.print_char(41);
            self.help_ptr = 1;
            self.help_line[0] = 292;
        } else {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(262);
            self.print(293);
            self.help_ptr = 2;
            self.help_line[1] = 294;
            self.help_line[0] = 295;
        };
        if self.interaction == ERROR_STOP_MODE {
            self.interaction = SCROLL_MODE;
        }
        if self.log_opened {
            self.error();
        }
        self.history = FATAL_ERROR_STOP;
        self.jump_out();
    }
    /// A dozen or so error messages end with a parenthesized integer, so we
    /// save a teeny bit of program space by declaring the following procedure:
    ///
    /// §94
    pub fn int_error(&mut self, mut n: i32) {
        self.print(286);
        self.print_int(n);
        self.print_char(41);
        self.error();
    }
    /// In anomalous cases, the print selector might be in an unknown state;
    /// the following subroutine is called to fix things just enough to keep
    /// running a bit longer.
    ///
    /// §95
    pub fn normalize_selector(&mut self) {
        if self.log_opened {
            self.selector = TERM_AND_LOG;
        } else {
            self.selector = TERM_ONLY;
        };
        if self.job_name == 0 {
            self.open_log_file();
        }
        if self.interaction == BATCH_MODE {
            self.selector -= 1;
        }
    }
    /// When an interrupt has been detected, the program goes into its
    /// highest interaction level and lets the user have nearly the full flexibility of
    /// the `error` routine.  TeX checks for interrupts only at times when it is
    /// safe to do this.
    ///
    /// §101
    pub fn pause_for_instructions(&mut self) {
        if self.ok_to_interrupt {
            self.interaction = ERROR_STOP_MODE;
            if self.selector == LOG_ONLY || self.selector == NO_PRINT {
                self.selector += 1;
            }
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(262);
            self.print(296);
            self.help_ptr = 3;
            self.help_line[2] = 297;
            self.help_line[1] = 298;
            self.help_line[0] = 299;
            self.deletions_allowed = false;
            self.error();
            self.deletions_allowed = true;
            self.interrupt = 0;
        }
    }
}
