//! Basic scanning.
//!
//! Methods of [`Pltotf`]:
//!
//! - [`get_keyword_char`](crate::Pltotf::get_keyword_char): Here is a procedure that sets `cur_char` to an ASCII code for the next character of input, if that character is a letter or digit or slash or `>`.
//! - [`get_next`](crate::Pltotf::get_next): Sets `cur_char` to next, balks at parentheses.
//! - [`skip_to_end_of_item`](crate::Pltotf::skip_to_end_of_item): The next procedure is used to ignore the text of a comment, or to pass over erroneous material.
//! - [`finish_the_property`](crate::Pltotf::finish_the_property): Do this when the value has been scanned.
//!
//! # Basic scanning routines
//!
//! Part 4 of the book, §30 to §35.
//!
//! ## §30
//!
//! The global variable [`cur_char`] holds the ASCII code corresponding to the
//! character most recently read from the input buffer, or to a character that
//! has been substituted for the real one.
//!
//! ## §34
//!
//! Sometimes we merely want to skip past characters in the input until we
//! reach a left or a right parenthesis. For example, we do this whenever we
//! have finished scanning a property value and we hope that a right parenthesis
//! is next (except for possible blank spaces).
//!
//! [`cur_char`]: field@crate::input::scan::Scanner::cur_char

use crate::Pltotf;
use crate::input::INVALID_CODE;

/// Basic scanning.
pub struct Scanner {
    /// We have just read this.
    ///
    /// §30
    pub cur_char: i32,
}

impl Default for Scanner {
    fn default() -> Self {
        Scanner { cur_char: 0 }
    }
}

/// # Basic scanning
///
/// See [`input::scan`](crate::input::scan).
impl Pltotf {
    /// Here is a procedure that sets [`cur_char`] to an ASCII code for the
    /// next character of input, if that character is a letter or digit or slash
    /// or `>`. Otherwise
    /// it sets `cur_char:=" "`, and the input system will be poised to reread the
    /// character that was rejected, whether or not it was a space.
    /// Lower case letters are converted to upper case.
    ///
    /// §31
    ///
    /// [`cur_char`]: field@crate::input::scan::Scanner::cur_char
    pub fn get_keyword_char(&mut self) {
        while self.input.loc == self.input.limit && !self.input.right_ln {
            self.input.fill_buffer(&mut self.files, &mut self.output);
        }
        if self.input.loc == self.input.limit {
            self.scanner.cur_char = 32;
        } else {
            self.scanner.cur_char = self
                .input
                .xord[self.input.buffer[(self.input.loc + 1 - 1) as usize] as usize]
                as i32;
            if self.scanner.cur_char >= 97 {
                self.scanner.cur_char -= 32;
            }
            if self.scanner.cur_char >= 48 && self.scanner.cur_char <= 57 {
                self.input.loc += 1;
            } else if self.scanner.cur_char >= 65 && self.scanner.cur_char <= 90 {
                self.input.loc += 1;
            } else if self.scanner.cur_char == 47 {
                self.input.loc += 1;
            } else if self.scanner.cur_char == 62 {
                self.input.loc += 1;
            } else {
                self.scanner.cur_char = 32;
            };
        };
    }

    /// Sets [`cur_char`] to next, balks at parentheses.
    ///
    /// The following procedure sets [`cur_char`] to the next character code,
    /// and converts lower case to upper case. If the character is a left or
    /// right parenthesis, it will not be “digested”; the character will
    /// be read again and again, until the calling routine does something
    /// like ‘`incr(loc)`’ to get past it. Such special treatment of parentheses
    /// insures that the structural information they contain won’t be lost in
    /// the midst of other error recovery operations.
    ///
    /// §32
    ///
    /// [`cur_char`]: field@crate::input::scan::Scanner::cur_char
    pub fn get_next(&mut self) {
        while self.input.loc == self.input.limit {
            self.input.fill_buffer(&mut self.files, &mut self.output);
        }
        self.input.loc += 1;
        self.scanner.cur_char = self
            .input
            .xord[self.input.buffer[(self.input.loc - 1) as usize] as usize] as i32;
        if self.scanner.cur_char >= 97 {
            if self.scanner.cur_char <= 122 {
                self.scanner.cur_char -= 32;
            } else if self.scanner.cur_char == INVALID_CODE {
                if self.input.chars_on_line > 0 {
                    self.output.output.write_char(b' ');
                    self.output.output.write_ln();
                }
                self.output.output.write_text(b"Illegal character in the file");
                self.input.show_error_context(&mut self.output);
                self.scanner.cur_char = 63;
            }
        } else if self.scanner.cur_char <= 41 && self.scanner.cur_char >= 40 {
            self.input.loc -= 1;
        }
    }

    /// The next procedure is used to ignore the text of a comment, or to pass over
    /// erroneous material. As such, it has the privilege of passing parentheses.
    /// It stops after the first right parenthesis that drops the level below
    /// the level in force when the procedure was called.
    ///
    /// §33
    pub fn skip_to_end_of_item(&mut self) {
        let mut l: i32 = 0;
        l = self.input.level;
        while self.input.level >= l {
            while self.input.loc == self.input.limit {
                self.input.fill_buffer(&mut self.files, &mut self.output);
            }
            self.input.loc += 1;
            if self.input.buffer[(self.input.loc - 1) as usize] == b')' {
                self.input.level -= 1;
            } else if self.input.buffer[(self.input.loc - 1) as usize] == b'(' {
                self.input.level += 1;
            }
        }
        if self.input.input_has_ended {
            if self.input.chars_on_line > 0 {
                self.output.output.write_char(b' ');
                self.output.output.write_ln();
            }
            self.output.output.write_text(b"File ended unexpectedly: No closing \")\"");
            self.input.show_error_context(&mut self.output);
        }
        self.scanner.cur_char = 32;
    }

    /// Do this when the value has been scanned.
    ///
    /// After a property value has been scanned, we want to move just past the
    /// right parenthesis that should come next in the input (except for possible
    /// blank spaces).
    ///
    /// §35
    pub fn finish_the_property(&mut self) {
        while self.scanner.cur_char == 32 {
            self.get_next();
        }
        if self.scanner.cur_char != 41 {
            if self.input.chars_on_line > 0 {
                self.output.output.write_char(b' ');
                self.output.output.write_ln();
            }
            self.output.output.write_text(b"Junk after property value will be ignored");
            self.input.show_error_context(&mut self.output);
        }
        self.skip_to_end_of_item();
    }
}
