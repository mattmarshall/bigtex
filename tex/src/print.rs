//! Printing on the terminal and in the transcript.
//!
//! Methods of [`Tex`]:
//!
//! - [`term_input`](crate::Tex::term_input): Gets a line from the terminal.
//!
//! # On-line and off-line printing
//!
//! Part 5 of the book, §57 to §74.
//!
//! ## §57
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
//! - 0 to 15, prints on one of the sixteen files for `\write` output.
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
//! ## §59
//!
//! Macro abbreviations for output to the terminal and to the log file are
//! defined here for convenience. Some systems need special conventions
//! for terminal output, and it is possible to adhere to those conventions
//! by changing `wterm`, `wterm_ln`, and `wterm_cr` in this section.
//!
//! ## §64
//!
//! Here is the very first thing that TeX prints: a headline that identifies
//! the version number and format package. The [`term_offset`] variable is temporarily
//! incorrect, but the discrepancy is not serious since we assume that this
//! part of the program is system dependent.
//!
//! ## §71
//!
//! Old versions of TeX needed a procedure called `print_ASCII` whose function
//! is now subsumed by [`print`]. We retain the old name here as a possible aid to
//! future software archæologists.
//!
//! [`file_offset`]: field@crate::print::Printer::file_offset
//! [`log_only`]: crate::print::LOG_ONLY
//! [`new_string`]: crate::print::NEW_STRING
//! [`no_print`]: crate::print::NO_PRINT
//! [`print`]: crate::print::Printer::print
//! [`pseudo`]: crate::print::PSEUDO
//! [`selector`]: field@crate::print::Printer::selector
//! [`show_context`]: crate::Tex::show_context
//! [`tally`]: field@crate::print::Printer::tally
//! [`term_and_log`]: crate::print::TERM_AND_LOG
//! [`term_offset`]: field@crate::print::Printer::term_offset
//! [`term_only`]: crate::print::TERM_ONLY

use crate::Tex;
use crate::config::{ERROR_LINE, MAX_PRINT_LINE, POOL_SIZE};
use crate::strings::{PoolPointer, StrNumber, StringPool};
use crate::errors::Exit;
use crate::memory::Pointer;
use crate::equivalents::Equivalents;
use pascal_rt::{TextFile, boxed, code, odd, stdout, take, zero};

/// Printing is destined for the transcript file only.
///
/// §57
pub const LOG_ONLY: Selector = Selector(18);

/// Printing is deflected to the string pool.
///
/// §57
pub const NEW_STRING: Selector = Selector(21);

/// [`selector`] setting that makes data disappear.
///
/// §57
///
/// [`selector`]: field@crate::print::Printer::selector
pub const NO_PRINT: Selector = Selector(16);

/// Special [`selector`] setting for [`show_context`].
///
/// §57
///
/// [`selector`]: field@crate::print::Printer::selector
/// [`show_context`]: crate::Tex::show_context
pub const PSEUDO: Selector = Selector(20);

/// Normal [`selector`] setting.
///
/// §57
///
/// [`selector`]: field@crate::print::Printer::selector
pub const TERM_AND_LOG: Selector = Selector(19);

/// Printing is destined for the terminal only.
///
/// §57
pub const TERM_ONLY: Selector = Selector(17);

/// Where to print a message.
///
/// §57
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Selector(pub i32);

code!(Selector);

/// Printing on the terminal and in the transcript.
pub struct Printer {
    pub output: TextFile,
    /// The terminal as an output file.
    ///
    /// §35
    pub term_out: TextFile,
    /// §1345
    pub write_file: Box<[TextFile]>,
    /// §1345
    pub write_open: Box<[bool]>,
    /// [`eqtb`] address of `\write`.
    ///
    /// §1348
    ///
    /// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
    pub write_loc: Pointer,
    /// Transcript of TeX session.
    ///
    /// §57
    pub log_file: TextFile,
    /// Where to print a message.
    ///
    /// §57
    pub selector: Selector,
    /// Digits in a number being output.
    ///
    /// §57
    pub dig: Box<[u8]>,
    /// The number of characters recently printed.
    ///
    /// §57
    pub tally: i32,
    /// The number of characters on the current terminal line.
    ///
    /// §57
    pub term_offset: i32,
    /// The number of characters on the current file line.
    ///
    /// §57
    pub file_offset: i32,
    /// Circular buffer for pseudoprinting.
    ///
    /// §57
    pub trick_buf: Box<[u8]>,
    /// Threshold for pseudoprinting, explained later.
    ///
    /// §57
    pub trick_count: i32,
    /// Another variable for pseudoprinting.
    ///
    /// §57
    pub first_count: i32,
}

impl Default for Printer {
    fn default() -> Self {
        Printer {
            output: stdout(),
            term_out: zero(),
            write_file: boxed(16),
            write_open: boxed(18),
            write_loc: Pointer(0),
            log_file: zero(),
            selector: Selector(0),
            dig: boxed(23),
            tally: 0,
            term_offset: 0,
            file_offset: 0,
            trick_buf: boxed(80),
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
    /// §60
    pub fn print_ln(&mut self) {
        match self.selector {
            TERM_AND_LOG => {
                self.term_out.write_ln();
                self.log_file.write_ln();
                self.term_offset = 0;
                self.file_offset = 0;
            }
            LOG_ONLY => {
                self.log_file.write_ln();
                self.file_offset = 0;
            }
            TERM_ONLY => {
                self.term_out.write_ln();
                self.term_offset = 0;
            }
            NO_PRINT | PSEUDO | NEW_STRING => {}
            _ => {
                self.write_file[self.selector.0 as usize].write_ln();
            }
        };
    }

    /// Prints a single character.
    ///
    /// The `print_char` procedure sends one character to the desired destination,
    /// using the [`xchr`] array to map it into an external character compatible with
    /// [`input_ln`]. All printing comes through [`print_ln`] or `print_char`.
    ///
    /// §61
    ///
    /// [`input_ln`]: crate::Tex::input_ln
    /// [`print_ln`]: crate::print::Printer::print_ln
    /// [`xchr`]: field@crate::strings::StringPool::xchr
    pub fn print_char(
        &mut self,
        mut s: i32,
        equivalents: &mut Equivalents,
        strings: &mut StringPool,
    ) {
        if s == equivalents.new_line_char() {
            if self.selector < PSEUDO {
                self.print_ln();
                return;
            }
        }
        match self.selector {
            TERM_AND_LOG => {
                self.term_out.write_char(strings.xchr[s as usize]);
                self.log_file.write_char(strings.xchr[s as usize]);
                self.term_offset += 1;
                self.file_offset += 1;
                if self.term_offset == MAX_PRINT_LINE {
                    self.term_out.write_ln();
                    self.term_offset = 0;
                }
                if self.file_offset == MAX_PRINT_LINE {
                    self.log_file.write_ln();
                    self.file_offset = 0;
                }
            }
            LOG_ONLY => {
                self.log_file.write_char(strings.xchr[s as usize]);
                self.file_offset += 1;
                if self.file_offset == MAX_PRINT_LINE {
                    self.print_ln();
                }
            }
            TERM_ONLY => {
                self.term_out.write_char(strings.xchr[s as usize]);
                self.term_offset += 1;
                if self.term_offset == MAX_PRINT_LINE {
                    self.print_ln();
                }
            }
            NO_PRINT => {}
            PSEUDO => {
                if self.tally < self.trick_count {
                    self.trick_buf[(self.tally % ERROR_LINE) as usize] = s as u8;
                }
            }
            NEW_STRING => {
                if strings.pool_ptr < POOL_SIZE {
                    strings.str_pool[strings.pool_ptr.index()] = s as u8;
                    strings.pool_ptr += 1;
                }
            }
            _ => {
                self.write_file[self.selector.0 as usize]
                    .write_char(strings.xchr[s as usize]);
            }
        };
        self.tally += 1;
    }

    /// Prints string `s`.
    ///
    /// An entire string is output by calling `print`. Note that if we are outputting
    /// the single standard ASCII character `c`, we could call `print("c")`, since
    /// `"c"=99` is the number of a single-character string, as explained above. But
    /// [`print_char("c")`] is quicker, so TeX goes directly to the [`print_char`]
    /// routine when it knows that this is safe. (The present implementation
    /// assumes that it is always safe to print a visible ASCII character.)
    ///
    /// §62
    ///
    /// [`print_char`]: crate::print::Printer::print_char
    /// [`print_char("c")`]: crate::print::Printer::print_char
    pub fn print(
        &mut self,
        mut s: i32,
        equivalents: &mut Equivalents,
        strings: &mut StringPool,
    ) {
        let mut j: PoolPointer = PoolPointer(0);
        let mut nl: i32 = 0;
        if s >= strings.str_ptr.0 {
            s = 259;
        } else if s < 256 {
            if s < 0 {
                s = 259;
            } else {
                if self.selector > PSEUDO {
                    self.print_char(s, equivalents, strings);
                    return;
                }
                if s == equivalents.new_line_char() {
                    if self.selector < PSEUDO {
                        self.print_ln();
                        return;
                    }
                }
                nl = equivalents.new_line_char();
                equivalents.set_new_line_char(-1);
                j = strings.str_start[s as usize];
                while j < strings.str_start[(s + 1) as usize] {
                    self.print_char(
                        strings.str_pool[j.index()] as i32,
                        equivalents,
                        strings,
                    );
                    j += 1;
                }
                equivalents.set_new_line_char(nl);
                return;
            };
        }
        j = strings.str_start[s as usize];
        while j < strings.str_start[(s + 1) as usize] {
            self.print_char(strings.str_pool[j.index()] as i32, equivalents, strings);
            j += 1;
        }
    }

    /// Prints string `s`.
    ///
    /// Control sequence names, file names, and strings constructed with
    /// `\string` might contain `ASCII_code` values that can’t
    /// be printed using [`print_char`]. Therefore we use `slow_print` for them:
    ///
    /// §63
    ///
    /// [`print_char`]: crate::print::Printer::print_char
    pub fn slow_print(
        &mut self,
        mut s: i32,
        equivalents: &mut Equivalents,
        strings: &mut StringPool,
    ) {
        let mut j: PoolPointer = PoolPointer(0);
        if s >= strings.str_ptr.0 || s < 256 {
            self.print(s, equivalents, strings);
        } else {
            j = strings.str_start[s as usize];
            while j < strings.str_start[(s + 1) as usize] {
                self.print(strings.str_pool[j.index()] as i32, equivalents, strings);
                j += 1;
            }
        };
    }

    /// Prints string `s` at beginning of line.
    ///
    /// The procedure `print_nl` is like [`print`], but it makes sure that the
    /// string appears at the beginning of a new line.
    ///
    /// §65
    ///
    /// [`print`]: crate::print::Printer::print
    pub fn print_nl(
        &mut self,
        mut s: StrNumber,
        equivalents: &mut Equivalents,
        strings: &mut StringPool,
    ) {
        if self.term_offset > 0 && odd(self.selector.0)
            || self.file_offset > 0 && self.selector >= LOG_ONLY
        {
            self.print_ln();
        }
        self.print(s.0, equivalents, strings);
    }

    /// Prints escape character, then `s`.
    ///
    /// The procedure `print_esc` prints a string that is preceded by
    /// the user’s escape character (which is usually a backslash).
    ///
    /// §66
    pub fn print_esc(
        &mut self,
        mut s: StrNumber,
        equivalents: &mut Equivalents,
        strings: &mut StringPool,
    ) {
        let mut c: i32 = 0;
        c = equivalents.escape_char();
        if c >= 0 {
            if c < 256 {
                self.print(c, equivalents, strings);
            }
        }
        self.slow_print(s.0, equivalents, strings);
    }

    /// Prints `dig[k-1]``…``dig[0]`.
    ///
    /// An array of digits in the range `0..15` is printed by `print_the_digs`.
    ///
    /// §67
    pub fn print_the_digs(
        &mut self,
        mut k: i32,
        equivalents: &mut Equivalents,
        strings: &mut StringPool,
    ) {
        while k > 0 {
            k -= 1;
            if (self.dig[k as usize] as i32) < 10 {
                self.print_char(48 + self.dig[k as usize] as i32, equivalents, strings);
            } else {
                self.print_char(55 + self.dig[k as usize] as i32, equivalents, strings);
            };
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
    /// §68
    pub fn print_int(
        &mut self,
        mut n: i32,
        equivalents: &mut Equivalents,
        strings: &mut StringPool,
    ) {
        let mut k: i32 = 0;
        let mut m: i32 = 0;
        k = 0;
        if n < 0 {
            self.print_char(45, equivalents, strings);
            if n > -100000000 {
                n = -n;
            } else {
                m = -1 - n;
                n = m / 10;
                m = m % 10 + 1;
                k = 1;
                if m < 10 {
                    self.dig[0] = m as u8;
                } else {
                    self.dig[0] = 0;
                    n += 1;
                };
            };
        }
        loop {
            self.dig[k as usize] = (n % 10) as u8;
            n = n / 10;
            k += 1;
            if n == 0 {
                break;
            }
        };
        self.print_the_digs(k, equivalents, strings);
    }

    /// Prints two least significant digits.
    ///
    /// Here is a trivial procedure to print two digits; it is usually called with
    /// a parameter in the range `0<=n<=99`.
    ///
    /// §69
    pub fn print_two(
        &mut self,
        mut n: i32,
        equivalents: &mut Equivalents,
        strings: &mut StringPool,
    ) {
        n = (n).abs() % 100;
        self.print_char(48 + n / 10, equivalents, strings);
        self.print_char(48 + n % 10, equivalents, strings);
    }

    /// Prints a positive integer in hexadecimal form.
    ///
    /// Hexadecimal printing of nonnegative integers is accomplished by `print_hex`.
    ///
    /// §70
    pub fn print_hex(
        &mut self,
        mut n: i32,
        equivalents: &mut Equivalents,
        strings: &mut StringPool,
    ) {
        let mut k: i32 = 0;
        k = 0;
        self.print_char(34, equivalents, strings);
        loop {
            self.dig[k as usize] = (n % 16) as u8;
            n = n / 16;
            k += 1;
            if n == 0 {
                break;
            }
        };
        self.print_the_digs(k, equivalents, strings);
    }

    /// Roman numerals are produced by the `print_roman_int` routine.  Readers
    /// who like puzzles might enjoy trying to figure out how this tricky code
    /// works; therefore no explanation will be given. Notice that 1990 yields
    /// `mcmxc`, not `mxm`.
    ///
    /// §72
    pub fn print_roman_int(
        &mut self,
        mut n: i32,
        equivalents: &mut Equivalents,
        strings: &mut StringPool,
    ) {
        let mut j: PoolPointer = PoolPointer(0);
        let mut k: PoolPointer = PoolPointer(0);
        let mut u: i32 = 0;
        let mut v: i32 = 0;
        j = strings.str_start[260];
        v = 1000;
        loop {
            while n >= v {
                self.print_char(
                    strings.str_pool[j.index()] as i32,
                    equivalents,
                    strings,
                );
                n -= v;
            }
            if n <= 0 {
                return;
            }
            k = j + 2;
            u = v / (strings.str_pool[(k - 1).index()] as i32 - 48);
            if strings.str_pool[(k - 1).index()] as i32 == 50 {
                k += 2;
                u = u / (strings.str_pool[(k - 1).index()] as i32 - 48);
            }
            if n + u >= v {
                self.print_char(
                    strings.str_pool[k.index()] as i32,
                    equivalents,
                    strings,
                );
                n += u;
            } else {
                j += 2;
                v = v / (strings.str_pool[(j - 1).index()] as i32 - 48);
            };
        };
    }

    /// Prints a yet-unmade string.
    ///
    /// The [`print`] subroutine will not print a string that is still being
    /// created. The following procedure will.
    ///
    /// §73
    ///
    /// [`print`]: crate::print::Printer::print
    pub fn print_current_string(
        &mut self,
        equivalents: &mut Equivalents,
        strings: &mut StringPool,
    ) {
        let mut j: PoolPointer = PoolPointer(0);
        j = strings.str_start[strings.str_ptr.index()];
        while j < strings.pool_ptr {
            self.print_char(strings.str_pool[j.index()] as i32, equivalents, strings);
            j += 1;
        }
    }
}

/// # Printing on the terminal and in the transcript
///
/// See [`print`](crate::print).
impl Tex {
    /// Gets a line from the terminal.
    ///
    /// Here is a procedure that asks the user to type a line of input,
    /// assuming that the [`selector`] setting is either [`term_only`] or [`term_and_log`].
    /// The input is placed into locations [`first`] through `last-1` of the
    /// [`buffer`] array, and echoed on the transcript file if appropriate.
    ///
    /// This procedure is never called when `interaction<scroll_mode`.
    ///
    /// §74
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    /// [`first`]: field@crate::input::Input::first
    /// [`selector`]: field@crate::print::Printer::selector
    /// [`term_and_log`]: crate::print::TERM_AND_LOG
    /// [`term_only`]: crate::print::TERM_ONLY
    pub fn term_input(&mut self) -> Result<(), Exit> {
        let mut k: i32 = 0;
        self.printer.term_out.flush();
        if !{
            let mut t0 = take(&mut self.input.term_in);
            let r1 = self.input_ln(&mut t0, true);
            self.input.term_in = t0;
            r1?
        } {
            return Err(Exit::FatalError(StrNumber(261)));
        }
        self.printer.term_offset = 0;
        self.printer.selector = Selector(self.printer.selector.0 - 1);
        if self.input.last != self.input.first {
            for i2 in self.input.first..=self.input.last - 1 {
                k = i2;
                self.printer
                    .print(
                        self.input.buffer[k as usize] as i32,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
        }
        self.printer.print_ln();
        self.printer.selector = Selector(self.printer.selector.0 + 1);
        Ok(())
    }
}
