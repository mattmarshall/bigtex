//! Reading the property list by lines.
//!
//! # Basic input routines
//!
//! Part 3 of the book, §17 to §29.
//!
//! ## §17
//!
//! For the purposes of this program, a `byte` is an unsigned eight-bit quantity,
//! and an `ASCII_code` is an integer between 0o40 and 0o177. Such ASCII codes
//! correspond to one-character constants like `"A"` in `WEB` language.
//!
//! ## §18
//!
//! One of the things `PLtoTF` has to do is convert characters of strings
//! to ASCII form, since that is the code used for the family name and the
//! coding scheme in a `TFM` file. An array [`xord`] is used to do the
//! conversion from `char`; the method below should work with little or no change
//! on most Pascal systems.
//!
//! ## §20
//!
//! Characters that should not appear in `PL` files (except in comments)
//! are mapped into 0o177.
//!
//! ## §21
//!
//! In order to help catch errors of badly nested parentheses, `PLtoTF`
//! assumes that the user will begin each line with a number of blank spaces equal
//! to some constant times the number of open parentheses at the beginning of
//! that line. However, the program doesn’t know in advance what the constant
//! is, nor does it want to print an error message on every line for a user
//! who has followed no consistent pattern of indentation.
//!
//! Therefore the following strategy is adopted: If the user has been consistent
//! with indentation for ten or more lines, an indentation error will be
//! reported. The constant of indentation is reset on every line that should
//! have nonzero indentation.
//!
//! ## §23
//!
//! The input need not really be broken into lines of any maximum length, and
//! we could read it character by character without any buffering. But we shall
//! place it into a small buffer so that offending lines can be displayed in error
//! messages.
//!
//! ## §25
//!
//! Just before each  `CHARACTER` property list is evaluated, the character
//! code is printed in octal notation. Up to eight such codes appear on a line;
//! so we have a variable to keep track of how many are currently there.
//!
//! ## §29
//!
//! The interesting part about [`fill_buffer`] is the part that learns what
//! indentation conventions the user is following, if any.
//!
//! [`fill_buffer`]: crate::input::Input::fill_buffer
//! [`xord`]: field@crate::input::Input::xord

use crate::config::BUF_SIZE;
use crate::format::Files;
use crate::output::Output;
use pascal_rt::boxed;

pub mod scan;
pub mod names;
pub mod numbers;

/// Ordinal number of the smallest element of `char`.
///
/// §18
pub const FIRST_ORD: i32 = 0;

/// Code deserving an error message.
///
/// §20
pub const INVALID_CODE: i32 = 127;

/// Ordinal number of the largest element of `char`.
///
/// §18
pub const LAST_ORD: i32 = 127;

/// Reading the property list by lines.
pub struct Input {
    /// Conversion table.
    ///
    /// §18
    pub xord: Box<[u8]>,
    /// The number of the current line.
    ///
    /// §21
    pub line: i32,
    /// The number of lines since the last bad indentation.
    ///
    /// §21
    pub good_indent: i32,
    /// The number of spaces per open parenthesis, zero if unknown.
    ///
    /// §21
    pub indent: i32,
    /// The current number of open parentheses.
    ///
    /// §21
    pub level: i32,
    /// Are the left and right ends of the buffer at end-of-line marks?
    ///
    /// §23
    pub left_ln: bool,
    /// Are the left and right ends of the buffer at end-of-line marks?
    ///
    /// §23
    pub right_ln: bool,
    /// Position of the last character present in the buffer.
    ///
    /// §23
    pub limit: i32,
    /// Position of the last character read in the buffer.
    ///
    /// §23
    pub loc: i32,
    /// §23
    pub buffer: Box<[u8]>,
    /// There is no more input to read.
    ///
    /// §23
    pub input_has_ended: bool,
    /// The number of characters printed on the current line.
    ///
    /// §25
    pub chars_on_line: i32,
}

impl Default for Input {
    fn default() -> Self {
        Input {
            xord: boxed(256),
            line: 0,
            good_indent: 0,
            indent: 0,
            level: 0,
            left_ln: false,
            right_ln: false,
            limit: 0,
            loc: 0,
            buffer: boxed(60),
            input_has_ended: false,
            chars_on_line: 0,
        }
    }
}

impl Input {
    /// Prints the current scanner location.
    ///
    /// The following routine prints an error message and an indication of
    /// where the error was detected. The error message should not include any
    /// final punctuation, since this procedure supplies its own.
    ///
    /// §27
    pub fn show_error_context(&mut self, output: &mut Output) {
        let mut k: i32 = 0;
        output.output.write_text(b" (line ");
        output.output.write_int(self.line, 1);
        output.output.write_text(b").");
        output.output.write_ln();
        if !self.left_ln {
            output.output.write_text(b"...");
        }
        for i0 in 1..=self.loc {
            k = i0;
            output.output.write_char(self.buffer[(k - 1) as usize]);
        }
        output.output.write_char(b' ');
        output.output.write_ln();
        if !self.left_ln {
            output.output.write_text(b"   ");
        }
        for i1 in 1..=self.loc {
            k = i1;
            output.output.write_char(b' ');
        }
        for i2 in self.loc + 1..=self.limit {
            k = i2;
            output.output.write_char(self.buffer[(k - 1) as usize]);
        }
        if self.right_ln {
            output.output.write_char(b' ');
            output.output.write_ln();
        } else {
            output.output.write_text(b"...");
            output.output.write_ln();
        };
        self.chars_on_line = 0;
    }

    /// Here is a procedure that does the right thing when we are done
    /// reading the present contents of the buffer. It keeps `buffer[buf_size]`
    /// empty, in order to avoid range errors on certain Pascal compilers.
    ///
    /// An infinite sequence of right parentheses is placed at the end of the
    /// file, so that the program is sure to get out of whatever level of nesting
    /// it is in.
    ///
    /// On some systems it is desirable to modify this code so that tab marks
    /// in the buffer are replaced by blank spaces. (Simply setting
    /// `xord[chr(0o11)]:=" "` would not work; for example, two-line
    /// error messages would not come out properly aligned.)
    ///
    /// §28
    pub fn fill_buffer(&mut self, files: &mut Files, output: &mut Output) {
        self.left_ln = self.right_ln;
        self.limit = 0;
        self.loc = 0;
        if self.left_ln {
            if self.line > 0 {
                files.pl_file.read_ln();
            }
            self.line += 1;
        }
        if files.pl_file.eof() {
            self.limit = 1;
            self.buffer[0] = b')';
            self.right_ln = false;
            self.input_has_ended = true;
        } else {
            while self.limit < BUF_SIZE - 2 && !files.pl_file.eoln() {
                self.limit += 1;
                self.buffer[(self.limit - 1) as usize] = files.pl_file.cur;
                files.pl_file.get();
            }
            self.buffer[(self.limit + 1 - 1) as usize] = b' ';
            self.right_ln = files.pl_file.eoln();
            if self.right_ln {
                self.limit += 1;
                self.buffer[(self.limit + 1 - 1) as usize] = b' ';
            }
            if self.left_ln {
                while self.loc < self.limit
                    && self.buffer[(self.loc + 1 - 1) as usize] == b' '
                {
                    self.loc += 1;
                }
                if self.loc < self.limit {
                    if self.level == 0 {
                        if self.loc == 0 {
                            self.good_indent += 1;
                        } else {
                            if self.good_indent >= 10 {
                                if self.chars_on_line > 0 {
                                    output.output.write_char(b' ');
                                    output.output.write_ln();
                                }
                                output
                                    .output
                                    .write_text(
                                        b"Warning: Indented line occurred at level zero",
                                    );
                                self.show_error_context(output);
                            }
                            self.good_indent = 0;
                            self.indent = 0;
                        };
                    } else if self.indent == 0 {
                        if self.loc % self.level == 0 {
                            self.indent = self.loc / self.level;
                            self.good_indent = 1;
                        } else {
                            self.good_indent = 0;
                        };
                    } else if self.indent * self.level == self.loc {
                        self.good_indent += 1;
                    } else {
                        if self.good_indent >= 10 {
                            if self.chars_on_line > 0 {
                                output.output.write_char(b' ');
                                output.output.write_ln();
                            }
                            output
                                .output
                                .write_text(b"Warning: Inconsistent indentation; ");
                            output.output.write_text(b"you are at parenthesis level ");
                            output.output.write_int(self.level, 1);
                            self.show_error_context(output);
                        }
                        self.good_indent = 0;
                        self.indent = 0;
                    };
                }
            }
        };
    }
}
