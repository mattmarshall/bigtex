//! Error messages and the dialogue with the user.
//!
//! Methods of [`Mf`]:
//!
//! - [`error`](crate::Mf::error): Completes the job of error reporting.
//! - [`fatal_error`](crate::Mf::fatal_error): Prints `s`, and that’s it.
//! - [`overflow`](crate::Mf::overflow): Stop due to finiteness.
//! - [`confusion`](crate::Mf::confusion): Consistency check violated; `s` tells where.
//! - [`normalize_selector`](crate::Mf::normalize_selector): In anomalous cases, the print selector might be in an unknown state; the following subroutine is called to fix things just enough to keep running a bit longer.
//! - [`pause_for_instructions`](crate::Mf::pause_for_instructions): When an interrupt has been detected, the program goes into its highest interaction level and lets the user have the full flexibility of the `error` routine.
//! - [`missing_err`](crate::Mf::missing_err): Many of METAFONT’s error messages state that a missing token has been inserted behind the scenes.
//!
//! # Reporting errors
//!
//! Part 6 of the book, §67 to §94.
//!
//! ## §67
//!
//! When something anomalous is detected, METAFONT typically does something like this:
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
//! so that [`max_print_line`] will not be exceeded.)
//!
//! The `print_err` procedure supplies a ‘`!`’ before the official message,
//! and makes sure that the terminal is awake if a stop is going to occur.
//! The [`error`] procedure supplies a ‘`.`’ after the official message, then it
//! shows the location of the error; and if `interaction=error_stop_mode`,
//! it also enters into a dialog with the user, during which time the help
//! message may be printed.
//!
//! ## §68
//!
//! The global variable [`interaction`] has four settings, representing increasing
//! amounts of user interaction:
//!
//! ## §70
//!
//! METAFONT is careful not to call [`error`] when the print [`selector`] setting
//! might be unusual. The only possible values of [`selector`] at the time of
//! error messages are
//!
//! - [`no_print`] (when `interaction=batch_mode`
//! and [`log_file`] not yet open);
//!
//! - [`term_only`] (when `interaction>batch_mode` and [`log_file`] not yet open);
//!
//! - [`log_only`] (when `interaction=batch_mode` and [`log_file`] is open);
//!
//! - [`term_and_log`] (when `interaction>batch_mode` and [`log_file`] is open).
//!
//! ## §71
//!
//! A global variable [`deletions_allowed`] is set `false` if the [`get_next`]
//! routine is active when [`error`] is called; this ensures that [`get_next`]
//! will never be called recursively.
//!
//! The global variable [`history`] records the worst level of error that
//! has been detected. It has four possible values: [`spotless`], [`warning_issued`],
//! [`error_message_issued`], and [`fatal_error_stop`].
//!
//! Another global variable, [`error_count`], is increased by one when an
//! [`error`] occurs without an interactive dialog, and it is reset to zero at
//! the end of every statement.  If [`error_count`] reaches 100, METAFONT decides
//! that there is no point in continuing further.
//!
//! ## §72
//!
//! The value of [`history`] is initially [`fatal_error_stop`], but it will
//! be changed to [`spotless`] if METAFONT survives the initialization process.
//!
//! ## §73
//!
//! Since errors can be detected almost anywhere in METAFONT, we want to declare the
//! error procedures near the beginning of the program. But the error procedures
//! in turn use some other procedures, which need to be declared `forward`
//! before we get to [`error`] itself.
//!
//! It is possible for [`error`] to be called recursively if some error arises
//! when [`get_next`] is being used to delete a token, and/or if some fatal error
//! occurs while METAFONT is trying to fix a non-fatal one. But such recursion
//! is never more than two levels deep.
//!
//! ## §74
//!
//! Individual lines of help are recorded in the array [`help_line`], which
//! contains entries in positions `0..(help_ptr-1)`. They should be printed
//! in reverse order, i.e., with `help_line[0]` appearing last.
//!
//! ## §79
//!
//! It is desirable to provide an ‘`E`’ option here that gives the user
//! an easy way to return from METAFONT to the system editor, with the offending
//! line ready to be edited. But such an extension requires some system
//! wizardry, so the present implementation simply types out the name of the
//! file that should be
//! edited and the relevant line number.
//!
//! There is a secret ‘`D`’ option available when the debugging routines haven’t
//! been commented out.
//!
//! ## §81
//!
//! Here the author of METAFONT apologizes for making use of the numerical
//! relation between `"Q"`, `"R"`, `"S"`, and the desired interaction settings
//! [`batch_mode`], [`nonstop_mode`], [`scroll_mode`].
//!
//! ## §82
//!
//! When the following code is executed, `buffer[(first+1)..(last-1)]` may
//! contain the material inserted by the user; otherwise another prompt will
//! be given. In order to understand this part of the program fully, you need
//! to be familiar with METAFONT’s input stacks.
//!
//! ## §83
//!
//! We allow deletion of up to 99 tokens at a time.
//!
//! ## §91
//!
//! Users occasionally want to interrupt METAFONT while it’s running.
//! If the Pascal runtime system allows this, one can implement
//! a routine that sets the global variable [`interrupt`] to some nonzero value
//! when such an interrupt is signalled. Otherwise there is probably at least
//! a way to make [`interrupt`] nonzero using the Pascal debugger.
//!
//! [`batch_mode`]: crate::errors::BATCH_MODE
//! [`deletions_allowed`]: field@crate::errors::ErrorState::deletions_allowed
//! [`error`]: crate::Mf::error
//! [`error_count`]: field@crate::errors::ErrorState::error_count
//! [`error_message_issued`]: crate::errors::ERROR_MESSAGE_ISSUED
//! [`fatal_error_stop`]: crate::errors::FATAL_ERROR_STOP
//! [`get_next`]: crate::Mf::get_next
//! [`help_line`]: field@crate::errors::ErrorState::help_line
//! [`history`]: field@crate::errors::ErrorState::history
//! [`interaction`]: field@crate::errors::ErrorState::interaction
//! [`interrupt`]: field@crate::errors::ErrorState::interrupt
//! [`log_file`]: field@crate::print::Printer::log_file
//! [`log_only`]: crate::print::LOG_ONLY
//! [`max_print_line`]: crate::config::MAX_PRINT_LINE
//! [`no_print`]: crate::print::NO_PRINT
//! [`nonstop_mode`]: crate::errors::NONSTOP_MODE
//! [`scroll_mode`]: crate::errors::SCROLL_MODE
//! [`selector`]: field@crate::print::Printer::selector
//! [`spotless`]: crate::errors::SPOTLESS
//! [`term_and_log`]: crate::print::TERM_AND_LOG
//! [`term_only`]: crate::print::TERM_ONLY
//! [`warning_issued`]: crate::errors::WARNING_ISSUED

use crate::Mf;
use crate::strings::{MAX_STR_REF, PoolPointer};
use crate::print::{LOG_ONLY, NO_PRINT, Selector, TERM_AND_LOG, TERM_ONLY};
use crate::memory::Pointer;
use crate::symbols::commands::STRING_TOKEN;
use crate::input::lexer::CurCmd;
use pascal_rt::{boxed, code};

/// Omits all stops and omits terminal output.
///
/// §68
pub const BATCH_MODE: Interaction = Interaction(0);

/// [`history`] value when [`error`] has been called.
///
/// §71
///
/// [`error`]: crate::Mf::error
/// [`history`]: field@crate::errors::ErrorState::history
pub const ERROR_MESSAGE_ISSUED: History = History(2);

/// Stops at every opportunity to interact.
///
/// §68
pub const ERROR_STOP_MODE: Interaction = Interaction(3);

/// [`history`] value when termination was premature.
///
/// §71
///
/// [`history`]: field@crate::errors::ErrorState::history
pub const FATAL_ERROR_STOP: History = History(3);

/// Omits all stops.
///
/// §68
pub const NONSTOP_MODE: Interaction = Interaction(1);

/// Omits error stops.
///
/// §68
pub const SCROLL_MODE: Interaction = Interaction(2);

/// [`history`] value when nothing has been amiss yet.
///
/// §71
///
/// [`history`]: field@crate::errors::ErrorState::history
pub const SPOTLESS: History = History(0);

/// [`history`] value when [`begin_diagnostic`] has been called.
///
/// §71
///
/// [`begin_diagnostic`]: crate::symbols::commands::Internals::begin_diagnostic
/// [`history`]: field@crate::errors::ErrorState::history
pub const WARNING_ISSUED: History = History(1);

/// Has the source input been clean so far?
///
/// §71
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct History(pub i32);

code!(History);

/// Current level of interaction.
///
/// §68
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Interaction(pub i32);

code!(Interaction);

/// Where the program goes on when a routine leaves all that called it.
pub enum Exit {
    /// At this label of the main program.
    Label(i32),
    /// With `confusion`, which does not return.
    Confusion(i32),
    /// With `fatal_error`, which does not return.
    FatalError(i32),
    /// With `overflow`, which does not return.
    Overflow(i32, i32),
}

/// Error messages and the dialogue with the user.
pub struct ErrorState {
    /// Is some “constant” wrong?
    ///
    /// §13
    pub bad: i32,
    /// Current level of interaction.
    ///
    /// §68
    pub interaction: Interaction,
    /// Is it safe for [`error`] to call [`get_next`]?
    ///
    /// §71
    ///
    /// [`error`]: crate::Mf::error
    /// [`get_next`]: crate::Mf::get_next
    pub deletions_allowed: bool,
    /// Has the source input been clean so far?
    ///
    /// §71
    pub history: History,
    /// The number of scrolled errors since the last statement ended.
    ///
    /// §71
    pub error_count: i32,
    /// Helps for the next [`error`].
    ///
    /// §74
    ///
    /// [`error`]: crate::Mf::error
    pub help_line: Box<[u16]>,
    /// The number of help lines present.
    ///
    /// §74
    pub help_ptr: i32,
    /// Should the [`err_help`] string be shown?
    ///
    /// §74
    ///
    /// [`err_help`]: field@crate::errors::ErrorState::err_help
    pub use_err_help: bool,
    /// A string set up by `errhelp`.
    ///
    /// §74
    pub err_help: i32,
    /// Should METAFONT pause for instructions?
    ///
    /// §91
    pub interrupt: i32,
    /// Should interrupts be observed?
    ///
    /// §91
    pub ok_to_interrupt: bool,
}

impl Default for ErrorState {
    fn default() -> Self {
        ErrorState {
            bad: 0,
            interaction: Interaction(0),
            deletions_allowed: false,
            history: History(0),
            error_count: 0,
            help_line: boxed(6),
            help_ptr: 0,
            use_err_help: false,
            err_help: 0,
            interrupt: 0,
            ok_to_interrupt: false,
        }
    }
}

/// The `jump_out` procedure just cuts across all active procedure levels and
/// goes to `end_of_MF`. This is the only nontrivial `goto` statement in the
/// whole program. It is used when there is no recovery from a particular error.
///
/// Some Pascal compilers do not implement non-local `goto` statements.
/// In such cases the body of `jump_out` should simply be
/// ‘[`close_files_and_terminate`]; ’ followed by a call on some system
/// procedure that quietly terminates the program.
///
/// §76
///
/// [`close_files_and_terminate`]: crate::Mf::close_files_and_terminate
pub fn jump_out() -> Result<(), Exit> {
    Err(Exit::Label(9998))
}

/// # Error messages and the dialogue with the user
///
/// See [`errors`](crate::errors).
impl Mf {
    /// Completes the job of error reporting.
    ///
    /// Here now is the general `error` routine.
    ///
    /// §77
    pub fn error(&mut self) -> Result<(), Exit> {
        let mut c: i32 = 0;
        let mut s1: i32 = 0;
        let mut s2: i32 = 0;
        let mut s3: i32 = 0;
        let mut j: PoolPointer = PoolPointer(0);
        if self.errors.history < ERROR_MESSAGE_ISSUED {
            self.errors.history = ERROR_MESSAGE_ISSUED;
        }
        self.print_char(46);
        self.show_context()?;
        if self.errors.interaction == ERROR_STOP_MODE {
            loop {
                'l22_loop: loop {
                    if self.errors.interaction != ERROR_STOP_MODE {
                        return Ok(());
                    }
                    self.input.clear_for_error_prompt(&mut self.printer)?;
                    self.print(263);
                    self.term_input()?;
                    if self.input.last == self.input.first {
                        return Ok(());
                    }
                    c = self.input.buffer[self.input.first as usize] as i32;
                    if c >= 97 {
                        c -= 32;
                    }
                    match c {
                        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                            if self.errors.deletions_allowed {
                                s1 = self.scanner.cur_cmd.0;
                                s2 = self.scanner.cur_mod;
                                s3 = self.scanner.cur_sym.0;
                                self.errors.ok_to_interrupt = false;
                                if self.input.last > self.input.first + 1
                                    && self.input.buffer[(self.input.first + 1) as usize] as i32
                                        >= 48
                                    && self.input.buffer[(self.input.first + 1) as usize] as i32
                                        <= 57
                                {
                                    c = c * 10
                                        + self.input.buffer[(self.input.first + 1) as usize] as i32
                                        - 528;
                                } else {
                                    c -= 48;
                                };
                                while c > 0 {
                                    self.get_next()?;
                                    if self.scanner.cur_cmd == STRING_TOKEN {
                                        if (self.strings.str_ref[self.scanner.cur_mod as usize]
                                            as i32) < MAX_STR_REF
                                        {
                                            if self.strings.str_ref[self.scanner.cur_mod as usize]
                                                as i32 > 1
                                            {
                                                self.strings.str_ref[self.scanner.cur_mod as usize] = (self
                                                    .strings
                                                    .str_ref[self.scanner.cur_mod as usize] as i32 - 1) as u8;
                                            } else {
                                                self.strings.flush_string(self.scanner.cur_mod);
                                            };
                                        }
                                    }
                                    c -= 1;
                                }
                                self.scanner.cur_cmd = CurCmd(s1);
                                self.scanner.cur_mod = s2;
                                self.scanner.cur_sym = Pointer(s3);
                                self.errors.ok_to_interrupt = true;
                                self.errors.help_ptr = 2;
                                self.errors.help_line[1] = 278;
                                self.errors.help_line[0] = 279;
                                self.show_context()?;
                                continue 'l22_loop;
                            }
                        }
                        69 => {
                            if self.input.file_ptr > 0 {
                                if self
                                    .input
                                    .input_stack[self.input.file_ptr as usize]
                                    .name_field >= 256
                                {
                                    self.print_nl(264);
                                    self.slow_print(
                                        self
                                            .input
                                            .input_stack[self.input.file_ptr as usize]
                                            .name_field,
                                    );
                                    self.print(265);
                                    self.print_int(self.input.line);
                                    self.errors.interaction = SCROLL_MODE;
                                    jump_out()?;
                                }
                            }
                        }
                        72 => {
                            if self.errors.use_err_help {
                                j = PoolPointer(
                                    self.strings.str_start[self.errors.err_help as usize] as i32,
                                );
                                while j
                                    < PoolPointer(
                                        self.strings.str_start[(self.errors.err_help + 1) as usize]
                                            as i32,
                                    )
                                {
                                    if self.strings.str_pool[j.index()] as i32 != 37 {
                                        self.print(self.strings.str_pool[j.index()] as i32);
                                    } else if j + 1
                                        == PoolPointer(
                                            self.strings.str_start[(self.errors.err_help + 1) as usize]
                                                as i32,
                                        )
                                    {
                                        self.printer.print_ln(&mut self.input);
                                    } else if self.strings.str_pool[(j + 1).index()] as i32
                                        != 37
                                    {
                                        self.printer.print_ln(&mut self.input);
                                    } else {
                                        j += 1;
                                        self.print_char(37);
                                    };
                                    j += 1;
                                }
                                self.errors.use_err_help = false;
                            } else {
                                if self.errors.help_ptr == 0 {
                                    self.errors.help_ptr = 2;
                                    self.errors.help_line[1] = 280;
                                    self.errors.help_line[0] = 281;
                                }
                                loop {
                                    self.errors.help_ptr -= 1;
                                    self.print(
                                        self.errors.help_line[self.errors.help_ptr as usize] as i32,
                                    );
                                    self.printer.print_ln(&mut self.input);
                                    if self.errors.help_ptr == 0 {
                                        break;
                                    }
                                };
                            };
                            self.errors.help_ptr = 4;
                            self.errors.help_line[3] = 282;
                            self.errors.help_line[2] = 281;
                            self.errors.help_line[1] = 283;
                            self.errors.help_line[0] = 284;
                            continue 'l22_loop;
                        }
                        73 => {
                            self.input.begin_file_reading()?;
                            if self.input.last > self.input.first + 1 {
                                self.input.set_loc(self.input.first + 1);
                                self.input.buffer[self.input.first as usize] = 32;
                            } else {
                                self.print(277);
                                self.term_input()?;
                                self.input.set_loc(self.input.first);
                            };
                            self.input.first = self.input.last + 1;
                            self.input.cur_input.limit_field = self.input.last;
                            return Ok(());
                        }
                        81 | 82 | 83 => {
                            self.errors.error_count = 0;
                            self.errors.interaction = Interaction(BATCH_MODE.0 + c - 81);
                            self.print(272);
                            match c {
                                81 => {
                                    self.print(273);
                                    self.printer.selector = Selector(
                                        self.printer.selector.0 - 1,
                                    );
                                }
                                82 => {
                                    self.print(274);
                                }
                                83 => {
                                    self.print(275);
                                }
                                _ => {}
                            };
                            self.print(276);
                            self.printer.print_ln(&mut self.input);
                            self.input.term_out.flush();
                            return Ok(());
                        }
                        88 => {
                            self.errors.interaction = SCROLL_MODE;
                            jump_out()?;
                        }
                        _ => {}
                    };
                    self.print(266);
                    self.print_nl(267);
                    self.print_nl(268);
                    if self.input.file_ptr > 0 {
                        if self
                            .input
                            .input_stack[self.input.file_ptr as usize]
                            .name_field >= 256
                        {
                            self.print(269);
                        }
                    }
                    if self.errors.deletions_allowed {
                        self.print_nl(270);
                    }
                    self.print_nl(271);
                    break 'l22_loop;
                };
            };
        }
        self.errors.error_count += 1;
        if self.errors.error_count == 100 {
            self.print_nl(262);
            self.errors.history = FATAL_ERROR_STOP;
            jump_out()?;
        }
        if self.errors.interaction > BATCH_MODE {
            self.printer.selector = Selector(self.printer.selector.0 - 1);
        }
        if self.errors.use_err_help {
            self.print_nl(285);
            j = PoolPointer(
                self.strings.str_start[self.errors.err_help as usize] as i32,
            );
            while j
                < PoolPointer(
                    self.strings.str_start[(self.errors.err_help + 1) as usize] as i32,
                )
            {
                if self.strings.str_pool[j.index()] as i32 != 37 {
                    self.print(self.strings.str_pool[j.index()] as i32);
                } else if j + 1
                    == PoolPointer(
                        self.strings.str_start[(self.errors.err_help + 1) as usize]
                            as i32,
                    )
                {
                    self.printer.print_ln(&mut self.input);
                } else if self.strings.str_pool[(j + 1).index()] as i32 != 37 {
                    self.printer.print_ln(&mut self.input);
                } else {
                    j += 1;
                    self.print_char(37);
                };
                j += 1;
            }
        } else {
            while self.errors.help_ptr > 0 {
                self.errors.help_ptr -= 1;
                self.print_nl(
                    self.errors.help_line[self.errors.help_ptr as usize] as i32,
                );
            }
        };
        self.printer.print_ln(&mut self.input);
        if self.errors.interaction > BATCH_MODE {
            self.printer.selector = Selector(self.printer.selector.0 + 1);
        }
        self.printer.print_ln(&mut self.input);
        Ok(())
    }

    /// Prints `s`, and that’s it.
    ///
    /// The following procedure prints METAFONT’s last words before dying.
    ///
    /// §88
    pub fn fatal_error(&mut self, mut s: i32) -> Result<(), Exit> {
        self.normalize_selector()?;
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.print_nl(261);
        self.print(286);
        self.errors.help_ptr = 1;
        self.errors.help_line[0] = s as u16;
        if self.errors.interaction == ERROR_STOP_MODE {
            self.errors.interaction = SCROLL_MODE;
        }
        if self.files.log_opened {
            self.error()?;
        }
        self.errors.history = FATAL_ERROR_STOP;
        jump_out()?;
        Ok(())
    }

    /// Stop due to finiteness.
    ///
    /// Here is the most dreaded error message.
    ///
    /// §89
    pub fn overflow(&mut self, mut s: i32, mut n: i32) -> Result<(), Exit> {
        self.normalize_selector()?;
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.print_nl(261);
        self.print(287);
        self.print(s);
        self.print_char(61);
        self.print_int(n);
        self.print_char(93);
        self.errors.help_ptr = 2;
        self.errors.help_line[1] = 288;
        self.errors.help_line[0] = 289;
        if self.errors.interaction == ERROR_STOP_MODE {
            self.errors.interaction = SCROLL_MODE;
        }
        if self.files.log_opened {
            self.error()?;
        }
        self.errors.history = FATAL_ERROR_STOP;
        jump_out()?;
        Ok(())
    }

    /// Consistency check violated; `s` tells where.
    ///
    /// The program might sometime run completely amok, at which point there is
    /// no choice but to stop. If no previous error has been detected, that’s bad
    /// news; a message is printed that is really intended for the METAFONT maintenance person instead of the user (unless the user has been
    /// particularly diabolical).  The index entries for ‘this can’t happen’ may
    /// help to pinpoint the problem.
    ///
    /// §90
    pub fn confusion(&mut self, mut s: i32) -> Result<(), Exit> {
        self.normalize_selector()?;
        if self.errors.history < ERROR_MESSAGE_ISSUED {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(290);
            self.print(s);
            self.print_char(41);
            self.errors.help_ptr = 1;
            self.errors.help_line[0] = 291;
        } else {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(292);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = 293;
            self.errors.help_line[0] = 294;
        };
        if self.errors.interaction == ERROR_STOP_MODE {
            self.errors.interaction = SCROLL_MODE;
        }
        if self.files.log_opened {
            self.error()?;
        }
        self.errors.history = FATAL_ERROR_STOP;
        jump_out()?;
        Ok(())
    }

    /// In anomalous cases, the print selector might be in an unknown state;
    /// the following subroutine is called to fix things just enough to keep
    /// running a bit longer.
    ///
    /// §87
    pub fn normalize_selector(&mut self) -> Result<(), Exit> {
        if self.files.log_opened {
            self.printer.selector = TERM_AND_LOG;
        } else {
            self.printer.selector = TERM_ONLY;
        };
        if self.files.job_name == 0 {
            self.open_log_file()?;
        }
        if self.errors.interaction == BATCH_MODE {
            self.printer.selector = Selector(self.printer.selector.0 - 1);
        }
        Ok(())
    }

    /// When an interrupt has been detected, the program goes into its
    /// highest interaction level and lets the user have the full flexibility of
    /// the [`error`] routine.  METAFONT checks for interrupts only at times when it is
    /// safe to do this.
    ///
    /// §93
    ///
    /// [`error`]: crate::Mf::error
    pub fn pause_for_instructions(&mut self) -> Result<(), Exit> {
        if self.errors.ok_to_interrupt {
            self.errors.interaction = ERROR_STOP_MODE;
            if self.printer.selector == LOG_ONLY || self.printer.selector == NO_PRINT {
                self.printer.selector = Selector(self.printer.selector.0 + 1);
            }
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(295);
            self.errors.help_ptr = 3;
            self.errors.help_line[2] = 296;
            self.errors.help_line[1] = 297;
            self.errors.help_line[0] = 298;
            self.errors.deletions_allowed = false;
            self.error()?;
            self.errors.deletions_allowed = true;
            self.errors.interrupt = 0;
        }
        Ok(())
    }

    /// Many of METAFONT’s error messages state that a missing token has been
    /// inserted behind the scenes. We can save string space and program space
    /// by putting this common code into a subroutine.
    ///
    /// §94
    pub fn missing_err(&mut self, mut s: i32) {
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.print_nl(261);
        self.print(299);
        self.print(s);
        self.print(300);
    }
}
