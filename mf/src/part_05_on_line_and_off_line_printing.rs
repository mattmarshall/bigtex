//! Part 5: On-line and off-line printing
//!
//! # §54
//!
//! Messages that are sent to a user’s terminal and to the transcript-log file
//! are produced by several ‘`print`’ procedures. These procedures will
//! direct their output to a variety of places, based on the setting of
//! the global variable `selector`, which has the following possible
//! values:
//!
//! - `term_and_log`, the normal setting, prints on the terminal and on the
//! transcript file.
//!
//! - `log_only`, prints only on the transcript file.
//!
//! - `term_only`, prints only on the terminal.
//!
//! - `no_print`, doesn’t print at all. This is used only in rare cases
//! before the transcript file is open.
//!
//! - `pseudo`, puts output into a cyclic buffer that is used
//! by the `show_context` routine; when we get to that routine we shall discuss
//! the reasoning behind this curious mode.
//!
//! - `new_string`, appends the output to the current string in the
//! string pool.
//!
//! The symbolic names ‘`term_and_log`’, etc., have been assigned
//! numeric codes that satisfy the convenient relations `no_print+1=term_only`,
//! `no_print+2=log_only`, `term_only+2=log_only+1=term_and_log`.
//!
//! Three additional global variables, `tally` and `term_offset` and
//! `file_offset`, record the number of characters that have been printed
//! since they were most recently cleared to zero. We use `tally` to record
//! the length of (possibly very long) stretches of printing; `term_offset`
//! and `file_offset`, on the other hand, keep track of how many characters
//! have appeared so far on the current line that has been output to the
//! terminal or to the transcript file, respectively.
//!
//! # §56
//!
//! Macro abbreviations for output to the terminal and to the log file are
//! defined here for convenience. Some systems need special conventions
//! for terminal output, and it is possible to adhere to those conventions
//! by changing `wterm`, `wterm_ln`, and `wterm_cr` here.
//!
//! # §61
//!
//! Here is the very first thing that METAFONT prints: a headline that identifies
//! the version number and base name. The `term_offset` variable is temporarily
//! incorrect, but the discrepancy is not serious since we assume that this
//! part of the program is system dependent.
use super::*;
/// Printing is destined for the transcript file only.
///
/// §54
pub const LOG_ONLY: i32 = 2;
/// Printing is deflected to the string pool.
///
/// §54
pub const NEW_STRING: i32 = 5;
/// `selector` setting that makes data disappear.
///
/// §54
pub const NO_PRINT: i32 = 0;
/// Special `selector` setting for `show_context`.
///
/// §54
pub const PSEUDO: i32 = 4;
/// Normal `selector` setting.
///
/// §54
pub const TERM_AND_LOG: i32 = 3;
/// Printing is destined for the terminal only.
///
/// §54
pub const TERM_ONLY: i32 = 1;
impl Mf {
    /// Prints an end-of-line.
    ///
    /// To end a line of text output, we call `print_ln`.
    ///
    /// §57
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
            _ => {}
        };
    }
    /// Prints a single character.
    ///
    /// The `print_char` procedure sends one character to the desired destination,
    /// using the `xchr` array to map it into an external character compatible with
    /// `input_ln`. All printing comes through `print_ln` or `print_char`.
    ///
    /// §58
    pub fn print_char(&mut self, mut s: i32) {
        match self.selector {
            TERM_AND_LOG => {
                self.term_out.write_char(self.xchr[s as usize]);
                self.log_file.write_char(self.xchr[s as usize]);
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
                self.log_file.write_char(self.xchr[s as usize]);
                self.file_offset += 1;
                if self.file_offset == MAX_PRINT_LINE {
                    self.print_ln();
                }
            }
            TERM_ONLY => {
                self.term_out.write_char(self.xchr[s as usize]);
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
                if self.pool_ptr < POOL_SIZE {
                    self.str_pool[self.pool_ptr as usize] = s as u8;
                    self.pool_ptr += 1;
                }
            }
            _ => {}
        };
        self.tally += 1;
    }
    /// Prints string `s`.
    ///
    /// An entire string is output by calling `print`. Note that if we are outputting
    /// the single standard ASCII character `c`, we could call `print("c")`, since
    /// `"c"=99` is the number of a single-character string, as explained above. But
    /// `print_char("c")` is quicker, so METAFONT goes directly to the `print_char`
    /// routine when it knows that this is safe. (The present implementation
    /// assumes that it is always safe to print a visible ASCII character.)
    ///
    /// §59
    pub fn print(&mut self, mut s: i32) {
        let mut j: i32 = 0;
        if s < 0 || s >= self.str_ptr {
            s = 259;
        }
        if s < 256 && self.selector > PSEUDO {
            self.print_char(s);
        } else {
            j = self.str_start[s as usize] as i32;
            while j < self.str_start[(s + 1) as usize] as i32 {
                self.print_char(self.str_pool[j as usize] as i32);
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
        let mut j: i32 = 0;
        if s < 0 || s >= self.str_ptr {
            s = 259;
        }
        if s < 256 && self.selector > PSEUDO {
            self.print_char(s);
        } else {
            j = self.str_start[s as usize] as i32;
            while j < self.str_start[(s + 1) as usize] as i32 {
                self.print(self.str_pool[j as usize] as i32);
                j += 1;
            }
        };
    }
    /// Prints string `s` at beginning of line.
    ///
    /// The procedure `print_nl` is like `print`, but it makes sure that the
    /// string appears at the beginning of a new line.
    ///
    /// §62
    pub fn print_nl(&mut self, mut s: i32) {
        if self.term_offset > 0 && odd(self.selector)
            || self.file_offset > 0 && self.selector >= LOG_ONLY
        {
            self.print_ln();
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
            self.print_char(48 + self.dig[k as usize] as i32);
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
    /// assuming that the `selector` setting is either `term_only` or `term_and_log`.
    /// The input is placed into locations `first` through `last-1` of the
    /// `buffer` array, and echoed on the transcript file if appropriate.
    ///
    /// This procedure is never called when `interaction<scroll_mode`.
    ///
    /// §66
    pub fn term_input(&mut self) {
        let mut k: i32 = 0;
        self.term_out.flush();
        if !{
            let mut t0 = take(&mut self.term_in);
            let r1 = self.input_ln(&mut t0, true);
            self.term_in = t0;
            r1
        } {
            self.fatal_error(260);
        }
        self.term_offset = 0;
        self.selector -= 1;
        if self.last != self.first {
            for i2 in self.first..=self.last - 1 {
                k = i2;
                self.print(self.buffer[k as usize] as i32);
            }
        }
        self.print_ln();
        self.buffer[self.last as usize] = 37;
        self.selector += 1;
    }
}
