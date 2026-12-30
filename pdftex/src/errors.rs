//! Error messages and the dialogue with the user.
//!
//! Methods of [`Tex`]:
//!
//! - [`error`](crate::Tex::error): Completes the job of error reporting.
//! - [`fatal_error`](crate::Tex::fatal_error): Prints `s`, and that’s it.
//! - [`overflow`](crate::Tex::overflow): Stop due to finiteness.
//! - [`confusion`](crate::Tex::confusion): Consistency check violated; `s` tells where.
//! - [`int_error`](crate::Tex::int_error): A dozen or so error messages end with a parenthesized integer, so we save a teeny bit of program space by declaring the following procedure:
//! - [`normalize_selector`](crate::Tex::normalize_selector): In anomalous cases, the print selector might be in an unknown state; the following subroutine is called to fix things just enough to keep running a bit longer.
//! - [`pause_for_instructions`](crate::Tex::pause_for_instructions): When an interrupt has been detected, the program goes into its highest interaction level and lets the user have nearly the full flexibility of the `error` routine.
//!
//! # Reporting errors
//!
//! Part 6 of the book, §78 to §104.
//!
//! ## §78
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
//! so that [`max_print_line`] will not be exceeded.)
//!
//! The `print_err` procedure supplies a ‘`!`’ before the official message,
//! and makes sure that the terminal is awake if a stop is going to occur.
//! The [`error`] procedure supplies a ‘`.`’ after the official message, then it
//! shows the location of the error; and if `interaction=error_stop_mode`,
//! it also enters into a dialog with the user, during which time the help
//! message may be printed.
//!
//! ## §79
//!
//! The global variable [`interaction`] has four settings, representing increasing
//! amounts of user interaction:
//!
//! ## §81
//!
//! TeX is careful not to call [`error`] when the print [`selector`] setting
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
//! ## §82
//!
//! A global variable [`deletions_allowed`] is set `false` if the [`get_next`]
//! routine is active when [`error`] is called; this ensures that [`get_next`]
//! and related routines like [`get_token`] will never be called recursively.
//! A similar interlock is provided by [`set_box_allowed`].
//!
//! The global variable [`history`] records the worst level of error that
//! has been detected. It has four possible values: [`spotless`], [`warning_issued`],
//! [`error_message_issued`], and [`fatal_error_stop`].
//!
//! Another global variable, [`error_count`], is increased by one when an
//! [`error`] occurs without an interactive dialog, and it is reset to zero at
//! the end of every paragraph.  If [`error_count`] reaches 100, TeX decides
//! that there is no point in continuing further.
//!
//! ## §83
//!
//! The value of [`history`] is initially [`fatal_error_stop`], but it will
//! be changed to [`spotless`] if TeX survives the initialization process.
//!
//! ## §84
//!
//! Since errors can be detected almost anywhere in TeX, we want to declare the
//! error procedures near the beginning of the program. But the error procedures
//! in turn use some other procedures, which need to be declared `forward`
//! before we get to [`error`] itself.
//!
//! It is possible for [`error`] to be called recursively if some error arises
//! when [`get_token`] is being used to delete a token, and/or if some fatal error
//! occurs while TeX is trying to fix a non-fatal one. But such recursion
//! is never more than two levels deep.
//!
//! ## §85
//!
//! Individual lines of help are recorded in the array [`help_line`], which
//! contains entries in positions `0..(help_ptr-1)`. They should be printed
//! in reverse order, i.e., with `help_line[0]` appearing last.
//!
//! ## §90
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
//! ## §92
//!
//! Here the author of TeX apologizes for making use of the numerical
//! relation between `"Q"`, `"R"`, `"S"`, and the desired interaction settings
//! [`batch_mode`], [`nonstop_mode`], [`scroll_mode`].
//!
//! ## §93
//!
//! When the following code is executed, `buffer[(first+1)..(last-1)]` may
//! contain the material inserted by the user; otherwise another prompt will
//! be given. In order to understand this part of the program fully, you need
//! to be familiar with TeX’s input stacks.
//!
//! ## §94
//!
//! We allow deletion of up to 99 tokens at a time.
//!
//! ## §102
//!
//! Users occasionally want to interrupt TeX while it’s running.
//! If the Pascal runtime system allows this, one can implement
//! a routine that sets the global variable [`interrupt`] to some nonzero value
//! when such an interrupt is signalled. Otherwise there is probably at least
//! a way to make [`interrupt`] nonzero using the Pascal debugger.
//!
//! [`batch_mode`]: crate::errors::BATCH_MODE
//! [`deletions_allowed`]: field@crate::errors::ErrorState::deletions_allowed
//! [`error`]: crate::Tex::error
//! [`error_count`]: field@crate::errors::ErrorState::error_count
//! [`error_message_issued`]: crate::errors::ERROR_MESSAGE_ISSUED
//! [`fatal_error_stop`]: crate::errors::FATAL_ERROR_STOP
//! [`get_next`]: crate::Tex::get_next
//! [`get_token`]: crate::Tex::get_token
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
//! [`set_box_allowed`]: field@crate::errors::ErrorState::set_box_allowed
//! [`spotless`]: crate::errors::SPOTLESS
//! [`term_and_log`]: crate::print::TERM_AND_LOG
//! [`term_only`]: crate::print::TERM_ONLY
//! [`warning_issued`]: crate::errors::WARNING_ISSUED

use crate::Tex;
use crate::strings::StrNumber;
use crate::print::{LOG_ONLY, NO_PRINT, Selector, TERM_AND_LOG, TERM_ONLY};
use crate::commands::CurCmd;
use pascal_rt::{boxed, code};

/// Omits all stops and omits terminal output.
///
/// §79
pub const BATCH_MODE: Interaction = Interaction(0);

/// [`history`] value when [`error`] has been called.
///
/// §82
///
/// [`error`]: crate::Tex::error
/// [`history`]: field@crate::errors::ErrorState::history
pub const ERROR_MESSAGE_ISSUED: History = History(2);

/// Stops at every opportunity to interact.
///
/// §79
pub const ERROR_STOP_MODE: Interaction = Interaction(3);

/// [`history`] value when termination was premature.
///
/// §82
///
/// [`history`]: field@crate::errors::ErrorState::history
pub const FATAL_ERROR_STOP: History = History(3);

/// Omits all stops.
///
/// §79
pub const NONSTOP_MODE: Interaction = Interaction(1);

/// Omits error stops.
///
/// §79
pub const SCROLL_MODE: Interaction = Interaction(2);

/// [`history`] value when nothing has been amiss yet.
///
/// §82
///
/// [`history`]: field@crate::errors::ErrorState::history
pub const SPOTLESS: History = History(0);

/// [`history`] value when [`begin_diagnostic`] has been called.
///
/// §82
///
/// [`begin_diagnostic`]: crate::equivalents::Equivalents::begin_diagnostic
/// [`history`]: field@crate::errors::ErrorState::history
pub const WARNING_ISSUED: History = History(1);

/// Has the source input been clean so far?
///
/// §82
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct History(pub i32);

code!(History);

/// Current level of interaction.
///
/// §79
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Interaction(pub i32);

code!(Interaction);

/// Where the program goes on when a routine leaves all that called it.
pub enum Exit {
    /// At this label of the main program.
    Label(i32),
    /// With `confusion`, which does not return.
    Confusion(StrNumber),
    /// With `fatal_error`, which does not return.
    FatalError(StrNumber),
    /// With `overflow`, which does not return.
    Overflow(StrNumber, i32),
    /// With `pdf_error`, which does not return.
    PdfError(StrNumber, StrNumber),
    /// With `vf_error`, which does not return.
    VfError(StrNumber, StrNumber),
}

/// Error messages and the dialogue with the user.
pub struct ErrorState {
    /// Has the long `\errmessage` help been used?
    ///
    /// §1466
    pub long_help_seen: bool,
    /// Current level of interaction.
    ///
    /// §79
    pub interaction: Interaction,
    /// Is it safe for [`error`] to call [`get_token`]?
    ///
    /// §82
    ///
    /// [`error`]: crate::Tex::error
    /// [`get_token`]: crate::Tex::get_token
    pub deletions_allowed: bool,
    /// Is it safe to do a `\setbox` assignment?
    ///
    /// §82
    pub set_box_allowed: bool,
    /// Has the source input been clean so far?
    ///
    /// §82
    pub history: History,
    /// The number of scrolled errors since the last paragraph ended.
    ///
    /// §82
    pub error_count: i32,
    /// Helps for the next [`error`].
    ///
    /// §85
    ///
    /// [`error`]: crate::Tex::error
    pub help_line: Box<[StrNumber]>,
    /// The number of help lines present.
    ///
    /// §85
    pub help_ptr: i32,
    /// Should the [`err_help`] list be shown?
    ///
    /// §85
    ///
    /// [`err_help`]: crate::equivalents::Equivalents::err_help
    pub use_err_help: bool,
    /// Should TeX pause for instructions?
    ///
    /// §102
    pub interrupt: i32,
    /// How deep the recursion is now.
    ///
    /// §102
    pub expand_depth_count: i32,
    /// Should interrupts be observed?
    ///
    /// §102
    pub ok_to_interrupt: bool,
}

impl Default for ErrorState {
    fn default() -> Self {
        ErrorState {
            long_help_seen: false,
            interaction: Interaction(0),
            deletions_allowed: false,
            set_box_allowed: false,
            history: History(0),
            error_count: 0,
            help_line: boxed(6),
            help_ptr: 0,
            use_err_help: false,
            interrupt: 0,
            expand_depth_count: 0,
            ok_to_interrupt: false,
        }
    }
}

/// The `jump_out` procedure just cuts across all active procedure levels and
/// goes to `end_of_TEX`. This is the only nontrivial `goto` statement in the
/// whole program. It is used when there is no recovery from a particular error.
///
/// Some Pascal compilers do not implement non-local `goto` statements.
/// In such cases the body of `jump_out` should simply be
/// ‘[`close_files_and_terminate`]; ’ followed by a call on some system
/// procedure that quietly terminates the program.
///
/// §87
///
/// [`close_files_and_terminate`]: crate::Tex::close_files_and_terminate
pub fn jump_out() -> Result<(), Exit> {
    Err(Exit::Label(9998))
}

/// # Error messages and the dialogue with the user
///
/// See [`errors`](crate::errors).
impl Tex {
    /// Completes the job of error reporting.
    ///
    /// Here now is the general `error` routine.
    ///
    /// §88
    pub fn error(&mut self) -> Result<(), Exit> {
        let mut c: i32 = 0;
        let mut s1: i32 = 0;
        let mut s2: i32 = 0;
        let mut s3: i32 = 0;
        let mut s4: i32 = 0;
        if self.errors.history < ERROR_MESSAGE_ISSUED {
            self.errors.history = ERROR_MESSAGE_ISSUED;
        }
        self.printer.print_char(46, &mut self.equivalents, &mut self.strings);
        self.show_context();
        if self.errors.interaction == ERROR_STOP_MODE {
            loop {
                'l22_loop: loop {
                    if self.errors.interaction != ERROR_STOP_MODE {
                        return Ok(());
                    }
                    self.clear_for_error_prompt();
                    self.printer.print(266, &mut self.equivalents, &mut self.strings);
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
                                s1 = self.input.cur_tok;
                                s2 = self.input.cur_cmd.0;
                                s3 = self.input.cur_chr;
                                s4 = self.input.align_state;
                                self.input.align_state = 1000000;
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
                                    self.get_token()?;
                                    c -= 1;
                                }
                                self.input.cur_tok = s1;
                                self.input.cur_cmd = CurCmd(s2);
                                self.input.cur_chr = s3;
                                self.input.align_state = s4;
                                self.errors.ok_to_interrupt = true;
                                self.errors.help_ptr = 2;
                                self.errors.help_line[1] = StrNumber(281);
                                self.errors.help_line[0] = StrNumber(282);
                                self.show_context();
                                continue 'l22_loop;
                            }
                        }
                        69 => {
                            if self.input.base_ptr > 0 {
                                if self
                                    .input
                                    .input_stack[self.input.base_ptr as usize]
                                    .name_field >= 256
                                {
                                    self.printer
                                        .print_nl(
                                            StrNumber(267),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                    self.printer
                                        .slow_print(
                                            self
                                                .input
                                                .input_stack[self.input.base_ptr as usize]
                                                .name_field,
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                    self.printer
                                        .print(268, &mut self.equivalents, &mut self.strings);
                                    self.printer
                                        .print_int(
                                            self.input.line,
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                    self.errors.interaction = SCROLL_MODE;
                                    jump_out()?;
                                }
                            }
                        }
                        72 => {
                            if self.errors.use_err_help {
                                self.give_err_help();
                                self.errors.use_err_help = false;
                            } else {
                                if self.errors.help_ptr == 0 {
                                    self.errors.help_ptr = 2;
                                    self.errors.help_line[1] = StrNumber(283);
                                    self.errors.help_line[0] = StrNumber(284);
                                }
                                loop {
                                    self.errors.help_ptr -= 1;
                                    self.printer
                                        .print(
                                            self.errors.help_line[self.errors.help_ptr as usize].0,
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                    self.printer.print_ln();
                                    if self.errors.help_ptr == 0 {
                                        break;
                                    }
                                };
                            };
                            self.errors.help_ptr = 4;
                            self.errors.help_line[3] = StrNumber(285);
                            self.errors.help_line[2] = StrNumber(284);
                            self.errors.help_line[1] = StrNumber(286);
                            self.errors.help_line[0] = StrNumber(287);
                            continue 'l22_loop;
                        }
                        73 => {
                            self.begin_file_reading()?;
                            if self.input.last > self.input.first + 1 {
                                self.input.set_loc(self.input.first + 1);
                                self.input.buffer[self.input.first as usize] = 32;
                            } else {
                                self.printer
                                    .print(280, &mut self.equivalents, &mut self.strings);
                                self.term_input()?;
                                self.input.set_loc(self.input.first);
                            };
                            self.input.first = self.input.last;
                            self.input.cur_input.limit_field = self.input.last - 1;
                            return Ok(());
                        }
                        81 | 82 | 83 => {
                            self.errors.error_count = 0;
                            self.errors.interaction = Interaction(BATCH_MODE.0 + c - 81);
                            self.printer
                                .print(275, &mut self.equivalents, &mut self.strings);
                            match c {
                                81 => {
                                    self.printer
                                        .print_esc(
                                            StrNumber(276),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                    self.printer.selector = Selector(
                                        self.printer.selector.0 - 1,
                                    );
                                }
                                82 => {
                                    self.printer
                                        .print_esc(
                                            StrNumber(277),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                }
                                83 => {
                                    self.printer
                                        .print_esc(
                                            StrNumber(278),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                }
                                _ => {}
                            };
                            self.printer
                                .print(279, &mut self.equivalents, &mut self.strings);
                            self.printer.print_ln();
                            self.printer.term_out.flush();
                            return Ok(());
                        }
                        88 => {
                            self.errors.interaction = SCROLL_MODE;
                            jump_out()?;
                        }
                        _ => {}
                    };
                    self.printer.print(269, &mut self.equivalents, &mut self.strings);
                    self.printer
                        .print_nl(
                            StrNumber(270),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_nl(
                            StrNumber(271),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    if self.input.base_ptr > 0 {
                        if self
                            .input
                            .input_stack[self.input.base_ptr as usize]
                            .name_field >= 256
                        {
                            self.printer
                                .print(272, &mut self.equivalents, &mut self.strings);
                        }
                    }
                    if self.errors.deletions_allowed {
                        self.printer
                            .print_nl(
                                StrNumber(273),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    self.printer
                        .print_nl(
                            StrNumber(274),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    break 'l22_loop;
                };
            };
        }
        self.errors.error_count += 1;
        if self.errors.error_count == 100 {
            self.printer
                .print_nl(StrNumber(265), &mut self.equivalents, &mut self.strings);
            self.errors.history = FATAL_ERROR_STOP;
            jump_out()?;
        }
        if self.errors.interaction > BATCH_MODE {
            self.printer.selector = Selector(self.printer.selector.0 - 1);
        }
        if self.errors.use_err_help {
            self.printer.print_ln();
            self.give_err_help();
        } else {
            while self.errors.help_ptr > 0 {
                self.errors.help_ptr -= 1;
                self.printer
                    .print_nl(
                        self.errors.help_line[self.errors.help_ptr as usize],
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
        };
        self.printer.print_ln();
        if self.errors.interaction > BATCH_MODE {
            self.printer.selector = Selector(self.printer.selector.0 + 1);
        }
        self.printer.print_ln();
        Ok(())
    }

    /// Prints `s`, and that’s it.
    ///
    /// The following procedure prints TeX’s last words before dying.
    ///
    /// §99
    pub fn fatal_error(&mut self, mut s: StrNumber) -> Result<(), Exit> {
        self.normalize_selector()?;
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.printer.print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
        self.printer.print(289, &mut self.equivalents, &mut self.strings);
        self.errors.help_ptr = 1;
        self.errors.help_line[0] = s;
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
    /// §100
    pub fn overflow(&mut self, mut s: StrNumber, mut n: i32) -> Result<(), Exit> {
        self.normalize_selector()?;
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.printer.print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
        self.printer.print(290, &mut self.equivalents, &mut self.strings);
        self.printer.print(s.0, &mut self.equivalents, &mut self.strings);
        self.printer.print_char(61, &mut self.equivalents, &mut self.strings);
        self.printer.print_int(n, &mut self.equivalents, &mut self.strings);
        self.printer.print_char(93, &mut self.equivalents, &mut self.strings);
        self.errors.help_ptr = 2;
        self.errors.help_line[1] = StrNumber(291);
        self.errors.help_line[0] = StrNumber(292);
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
    /// news; a message is printed that is really intended for the TeX maintenance person instead of the user (unless the user has been
    /// particularly diabolical).  The index entries for ‘this can’t happen’ may
    /// help to pinpoint the problem.
    ///
    /// §101
    pub fn confusion(&mut self, mut s: StrNumber) -> Result<(), Exit> {
        self.normalize_selector()?;
        if self.errors.history < ERROR_MESSAGE_ISSUED {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(293, &mut self.equivalents, &mut self.strings);
            self.printer.print(s.0, &mut self.equivalents, &mut self.strings);
            self.printer.print_char(41, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 1;
            self.errors.help_line[0] = StrNumber(294);
        } else {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(295, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = StrNumber(296);
            self.errors.help_line[0] = StrNumber(297);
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

    /// A dozen or so error messages end with a parenthesized integer, so we
    /// save a teeny bit of program space by declaring the following procedure:
    ///
    /// §97
    pub fn int_error(&mut self, mut n: i32) -> Result<(), Exit> {
        self.printer.print(288, &mut self.equivalents, &mut self.strings);
        self.printer.print_int(n, &mut self.equivalents, &mut self.strings);
        self.printer.print_char(41, &mut self.equivalents, &mut self.strings);
        self.error()?;
        Ok(())
    }

    /// In anomalous cases, the print selector might be in an unknown state;
    /// the following subroutine is called to fix things just enough to keep
    /// running a bit longer.
    ///
    /// §98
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
    /// highest interaction level and lets the user have nearly the full flexibility of
    /// the [`error`] routine.  TeX checks for interrupts only at times when it is
    /// safe to do this.
    ///
    /// §104
    ///
    /// [`error`]: crate::Tex::error
    pub fn pause_for_instructions(&mut self) -> Result<(), Exit> {
        if self.errors.ok_to_interrupt {
            self.errors.interaction = ERROR_STOP_MODE;
            if self.printer.selector == LOG_ONLY || self.printer.selector == NO_PRINT {
                self.printer.selector = Selector(self.printer.selector.0 + 1);
            }
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(298, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 3;
            self.errors.help_line[2] = StrNumber(299);
            self.errors.help_line[1] = StrNumber(300);
            self.errors.help_line[0] = StrNumber(301);
            self.errors.deletions_allowed = false;
            self.error()?;
            self.errors.deletions_allowed = true;
            self.errors.interrupt = 0;
        }
        Ok(())
    }
}
