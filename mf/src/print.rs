//! Printing on the terminal and in the transcript.
//!
//! Methods of [`Mf`]:
//!
//! - [`print_char`](crate::Mf::print_char): Prints a single character.
//! - [`print`](crate::Mf::print): Prints string `s`.
//! - [`slow_print`](crate::Mf::slow_print): Prints string `s`.
//! - [`print_nl`](crate::Mf::print_nl): Prints string `s` at beginning of line.
//! - [`print_the_digs`](crate::Mf::print_the_digs): Prints `dig[k-1]``…``dig[0]`.
//! - [`print_int`](crate::Mf::print_int): Prints an integer in decimal form.
//! - [`print_dd`](crate::Mf::print_dd): Prints two least significant digits.
//! - [`term_input`](crate::Mf::term_input): Gets a line from the terminal.
//!
//! # On-line and off-line printing
//!
//! Part 5 of the book, §54 to §66.
//!
//! ## §54
//!
//! Messages that are sent to a user’s terminal and to the transcript-log file
//! are produced by several ‘[`print`]’ procedures. These procedures will
//! direct their output to a variety of places, based on the setting of
//! the global variable [`selector`], which has the following possible
//! values:
//!
//! - [`term_and_log`], the normal setting, prints on the terminal and on the
//! transcript file.
//!
//! - [`log_only`], prints only on the transcript file.
//!
//! - [`term_only`], prints only on the terminal.
//!
//! - [`no_print`], doesn’t print at all. This is used only in rare cases
//! before the transcript file is open.
//!
//! - [`pseudo`], puts output into a cyclic buffer that is used
//! by the [`show_context`] routine; when we get to that routine we shall discuss
//! the reasoning behind this curious mode.
//!
//! - [`new_string`], appends the output to the current string in the
//! string pool.
//!
//! The symbolic names ‘[`term_and_log`]’, etc., have been assigned
//! numeric codes that satisfy the convenient relations `no_print+1=term_only`,
//! `no_print+2=log_only`, `term_only+2=log_only+1=term_and_log`.
//!
//! Three additional global variables, [`tally`] and [`term_offset`] and
//! [`file_offset`], record the number of characters that have been printed
//! since they were most recently cleared to zero. We use [`tally`] to record
//! the length of (possibly very long) stretches of printing; [`term_offset`]
//! and [`file_offset`], on the other hand, keep track of how many characters
//! have appeared so far on the current line that has been output to the
//! terminal or to the transcript file, respectively.
//!
//! ## §56
//!
//! Macro abbreviations for output to the terminal and to the log file are
//! defined here for convenience. Some systems need special conventions
//! for terminal output, and it is possible to adhere to those conventions
//! by changing `wterm`, `wterm_ln`, and `wterm_cr` here.
//!
//! ## §61
//!
//! Here is the very first thing that METAFONT prints: a headline that identifies
//! the version number and base name. The [`term_offset`] variable is temporarily
//! incorrect, but the discrepancy is not serious since we assume that this
//! part of the program is system dependent.
//!
//! [`file_offset`]: field@crate::print::Printer::file_offset
//! [`log_only`]: crate::print::LOG_ONLY
//! [`new_string`]: crate::print::NEW_STRING
//! [`no_print`]: crate::print::NO_PRINT
//! [`print`]: crate::Mf::print
//! [`pseudo`]: crate::print::PSEUDO
//! [`selector`]: field@crate::print::Printer::selector
//! [`show_context`]: crate::Mf::show_context
//! [`tally`]: field@crate::print::Printer::tally
//! [`term_and_log`]: crate::print::TERM_AND_LOG
//! [`term_offset`]: field@crate::print::Printer::term_offset
//! [`term_only`]: crate::print::TERM_ONLY

use crate::Mf;
use crate::config::{ERROR_LINE, MAX_PRINT_LINE, POOL_SIZE};
use crate::strings::PoolPointer;
use crate::errors::Exit;
use crate::input::Input;
use pascal_rt::{TextFile, boxed, code, odd, take, zero};

/// Printing is destined for the transcript file only.
///
/// §54
pub const LOG_ONLY: Selector = Selector(2);

/// Printing is deflected to the string pool.
///
/// §54
pub const NEW_STRING: Selector = Selector(5);

/// [`selector`] setting that makes data disappear.
///
/// §54
///
/// [`selector`]: field@crate::print::Printer::selector
pub const NO_PRINT: Selector = Selector(0);

/// Special [`selector`] setting for [`show_context`].
///
/// §54
///
/// [`selector`]: field@crate::print::Printer::selector
/// [`show_context`]: crate::Mf::show_context
pub const PSEUDO: Selector = Selector(4);

/// Normal [`selector`] setting.
///
/// §54
///
/// [`selector`]: field@crate::print::Printer::selector
pub const TERM_AND_LOG: Selector = Selector(3);

/// Printing is destined for the terminal only.
///
/// §54
pub const TERM_ONLY: Selector = Selector(1);

/// Where to print a message.
///
/// §54
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Selector(pub i32);

code!(Selector);

/// Printing on the terminal and in the transcript.
pub struct Printer {
    /// Transcript of METAFONT session.
    ///
    /// §54
    pub log_file: TextFile,
    /// Where to print a message.
    ///
    /// §54
    pub selector: Selector,
    /// Digits in a number being output.
    ///
    /// §54
    pub dig: Box<[u8]>,
    /// The number of characters recently printed.
    ///
    /// §54
    pub tally: i32,
    /// The number of characters on the current terminal line.
    ///
    /// §54
    pub term_offset: i32,
    /// The number of characters on the current file line.
    ///
    /// §54
    pub file_offset: i32,
    /// Circular buffer for pseudoprinting.
    ///
    /// §54
    pub trick_buf: Box<[u8]>,
    /// Threshold for pseudoprinting, explained later.
    ///
    /// §54
    pub trick_count: i32,
    /// Another variable for pseudoprinting.
    ///
    /// §54
    pub first_count: i32,
}

impl Default for Printer {
    fn default() -> Self {
        Printer {
            log_file: zero(),
            selector: Selector(0),
            dig: boxed(23),
            tally: 0,
            term_offset: 0,
            file_offset: 0,
            trick_buf: boxed(73),
            trick_count: 0,
            first_count: 0,
        }
    }
}

impl Printer {
    /// Prints an end-of-line.
    ///
    /// To end a line of text output, we call `print_ln`.
    ///
    /// §57
    pub fn print_ln(&mut self, input: &mut Input) {
        match self.selector {
            TERM_AND_LOG => {
                input.term_out.write_ln();
                self.log_file.write_ln();
                self.term_offset = 0;
                self.file_offset = 0;
            }
            LOG_ONLY => {
                self.log_file.write_ln();
                self.file_offset = 0;
            }
            TERM_ONLY => {
                input.term_out.write_ln();
                self.term_offset = 0;
            }
            NO_PRINT | PSEUDO | NEW_STRING => {}
            _ => {}
        };
    }
}

/// # Printing on the terminal and in the transcript
///
/// See [`print`](crate::print).
impl Mf {
    /// Prints a single character.
    ///
    /// The `print_char` procedure sends one character to the desired destination,
    /// using the [`xchr`] array to map it into an external character compatible with
    /// [`input_ln`]. All printing comes through [`print_ln`] or `print_char`.
    ///
    /// §58
    ///
    /// [`input_ln`]: crate::input::Input::input_ln
    /// [`print_ln`]: crate::print::Printer::print_ln
    /// [`xchr`]: field@crate::strings::chars::Chars::xchr
    pub fn print_char(&mut self, mut s: i32) {
        match self.printer.selector {
            TERM_AND_LOG => {
                self.input.term_out.write_char(self.chars.xchr[s as usize]);
                self.printer.log_file.write_char(self.chars.xchr[s as usize]);
                self.printer.term_offset += 1;
                self.printer.file_offset += 1;
                if self.printer.term_offset == MAX_PRINT_LINE {
                    self.input.term_out.write_ln();
                    self.printer.term_offset = 0;
                }
                if self.printer.file_offset == MAX_PRINT_LINE {
                    self.printer.log_file.write_ln();
                    self.printer.file_offset = 0;
                }
            }
            LOG_ONLY => {
                self.printer.log_file.write_char(self.chars.xchr[s as usize]);
                self.printer.file_offset += 1;
                if self.printer.file_offset == MAX_PRINT_LINE {
                    self.printer.print_ln(&mut self.input);
                }
            }
            TERM_ONLY => {
                self.input.term_out.write_char(self.chars.xchr[s as usize]);
                self.printer.term_offset += 1;
                if self.printer.term_offset == MAX_PRINT_LINE {
                    self.printer.print_ln(&mut self.input);
                }
            }
            NO_PRINT => {}
            PSEUDO => {
                if self.printer.tally < self.printer.trick_count {
                    self.printer.trick_buf[(self.printer.tally % ERROR_LINE) as usize] = s
                        as u8;
                }
            }
            NEW_STRING => {
                if self.strings.pool_ptr < POOL_SIZE {
                    self.strings.str_pool[self.strings.pool_ptr.index()] = s as u8;
                    self.strings.pool_ptr += 1;
                }
            }
            _ => {}
        };
        self.printer.tally += 1;
    }

    /// Prints string `s`.
    ///
    /// An entire string is output by calling `print`. Note that if we are outputting
    /// the single standard ASCII character `c`, we could call `print("c")`, since
    /// `"c"=99` is the number of a single-character string, as explained above. But
    /// [`print_char("c")`] is quicker, so METAFONT goes directly to the [`print_char`]
    /// routine when it knows that this is safe. (The present implementation
    /// assumes that it is always safe to print a visible ASCII character.)
    ///
    /// §59
    ///
    /// [`print_char`]: crate::Mf::print_char
    /// [`print_char("c")`]: crate::Mf::print_char
    pub fn print(&mut self, mut s: i32) {
        let mut j: PoolPointer = PoolPointer(0);
        if s < 0 || s >= self.strings.str_ptr {
            s = 259;
        }
        if s < 256 && self.printer.selector > PSEUDO {
            self.print_char(s);
        } else {
            j = PoolPointer(self.strings.str_start[s as usize] as i32);
            while j < PoolPointer(self.strings.str_start[(s + 1) as usize] as i32) {
                self.print_char(self.strings.str_pool[j.index()] as i32);
                j += 1;
            }
        };
    }

    /// Prints string `s`.
    ///
    /// Sometimes it’s necessary to print a string whose characters
    /// may not be visible ASCII codes. In that case `slow_print` is used.
    ///
    /// §60
    pub fn slow_print(&mut self, mut s: i32) {
        let mut j: PoolPointer = PoolPointer(0);
        if s < 0 || s >= self.strings.str_ptr {
            s = 259;
        }
        if s < 256 && self.printer.selector > PSEUDO {
            self.print_char(s);
        } else {
            j = PoolPointer(self.strings.str_start[s as usize] as i32);
            while j < PoolPointer(self.strings.str_start[(s + 1) as usize] as i32) {
                self.print(self.strings.str_pool[j.index()] as i32);
                j += 1;
            }
        };
    }

    /// Prints string `s` at beginning of line.
    ///
    /// The procedure `print_nl` is like [`print`], but it makes sure that the
    /// string appears at the beginning of a new line.
    ///
    /// §62
    ///
    /// [`print`]: crate::Mf::print
    pub fn print_nl(&mut self, mut s: i32) {
        if self.printer.term_offset > 0 && odd(self.printer.selector.0)
            || self.printer.file_offset > 0 && self.printer.selector >= LOG_ONLY
        {
            self.printer.print_ln(&mut self.input);
        }
        self.print(s);
    }

    /// Prints `dig[k-1]``…``dig[0]`.
    ///
    /// An array of digits in the range `0..9` is printed by `print_the_digs`.
    ///
    /// §63
    pub fn print_the_digs(&mut self, mut k: i32) {
        while k > 0 {
            k -= 1;
            self.print_char(48 + self.printer.dig[k as usize] as i32);
        }
    }

    /// Prints an integer in decimal form.
    ///
    /// The following procedure, which prints out the decimal representation of a
    /// given integer `n`, has been written carefully so that it works properly
    /// if `n=0` or if `(-n)` would cause overflow. It does not apply `mod` or `div`
    /// to negative arguments, since such operations are not implemented consistently
    /// by all Pascal compilers.
    ///
    /// §64
    pub fn print_int(&mut self, mut n: i32) {
        let mut k: i32 = 0;
        let mut m: i32 = 0;
        k = 0;
        if n < 0 {
            self.print_char(45);
            if n > -100000000 {
                n = -n;
            } else {
                m = -1 - n;
                n = m / 10;
                m = m % 10 + 1;
                k = 1;
                if m < 10 {
                    self.printer.dig[0] = m as u8;
                } else {
                    self.printer.dig[0] = 0;
                    n += 1;
                };
            };
        }
        loop {
            self.printer.dig[k as usize] = (n % 10) as u8;
            n = n / 10;
            k += 1;
            if n == 0 {
                break;
            }
        };
        self.print_the_digs(k);
    }

    /// Prints two least significant digits.
    ///
    /// METAFONT also makes use of a trivial procedure to print two digits. The
    /// following subroutine is usually called with a parameter in the range `0<=n<=99`.
    ///
    /// §65
    pub fn print_dd(&mut self, mut n: i32) {
        n = (n).abs() % 100;
        self.print_char(48 + n / 10);
        self.print_char(48 + n % 10);
    }

    /// Gets a line from the terminal.
    ///
    /// Here is a procedure that asks the user to type a line of input,
    /// assuming that the [`selector`] setting is either [`term_only`] or [`term_and_log`].
    /// The input is placed into locations [`first`] through `last-1` of the
    /// [`buffer`] array, and echoed on the transcript file if appropriate.
    ///
    /// This procedure is never called when `interaction<scroll_mode`.
    ///
    /// §66
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    /// [`first`]: field@crate::input::Input::first
    /// [`selector`]: field@crate::print::Printer::selector
    /// [`term_and_log`]: crate::print::TERM_AND_LOG
    /// [`term_only`]: crate::print::TERM_ONLY
    pub fn term_input(&mut self) -> Result<(), Exit> {
        let mut k: i32 = 0;
        self.input.term_out.flush();
        if !{
            let mut t0 = take(&mut self.input.term_in);
            let r1 = self.input.input_ln(&mut t0, true, &mut self.base, &mut self.chars);
            self.input.term_in = t0;
            r1?
        } {
            return Err(Exit::FatalError(260));
        }
        self.printer.term_offset = 0;
        self.printer.selector = Selector(self.printer.selector.0 - 1);
        if self.input.last != self.input.first {
            for i2 in self.input.first..=self.input.last - 1 {
                k = i2;
                self.print(self.input.buffer[k as usize] as i32);
            }
        }
        self.printer.print_ln(&mut self.input);
        self.input.buffer[self.input.last as usize] = 37;
        self.printer.selector = Selector(self.printer.selector.0 + 1);
        Ok(())
    }
}
