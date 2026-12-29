//! Part 4: Basic scanning routines
//!
//! # §30
//!
//! The global variable `cur_char` holds the ASCII code corresponding to the
//! character most recently read from the input buffer, or to a character that
//! has been substituted for the real one.
//!
//! # §34
//!
//! Sometimes we merely want to skip past characters in the input until we
//! reach a left or a right parenthesis. For example, we do this whenever we
//! have finished scanning a property value and we hope that a right parenthesis
//! is next (except for possible blank spaces).
use super::*;
impl Pltotf {
    /// Here is a procedure that sets `cur_char` to an ASCII code for the
    /// next character of input, if that character is a letter or digit or slash
    /// or `>`. Otherwise
    /// it sets `cur_char:=" "`, and the input system will be poised to reread the
    /// character that was rejected, whether or not it was a space.
    /// Lower case letters are converted to upper case.
    ///
    /// §31
    pub fn get_keyword_char(&mut self) {
        while self.loc == self.limit && !self.right_ln {
            self.fill_buffer();
        }
        if self.loc == self.limit {
            self.cur_char = 32;
        } else {
            self.cur_char = self
                .xord[self.buffer[(self.loc + 1 - 1) as usize] as usize] as i32;
            if self.cur_char >= 97 {
                self.cur_char -= 32;
            }
            if self.cur_char >= 48 && self.cur_char <= 57 {
                self.loc += 1;
            } else if self.cur_char >= 65 && self.cur_char <= 90 {
                self.loc += 1;
            } else if self.cur_char == 47 {
                self.loc += 1;
            } else if self.cur_char == 62 {
                self.loc += 1;
            } else {
                self.cur_char = 32;
            };
        };
    }
    /// Sets `cur_char` to next, balks at parentheses.
    ///
    /// The following procedure sets `cur_char` to the next character code,
    /// and converts lower case to upper case. If the character is a left or
    /// right parenthesis, it will not be “digested”; the character will
    /// be read again and again, until the calling routine does something
    /// like ‘`incr(loc)`’ to get past it. Such special treatment of parentheses
    /// insures that the structural information they contain won’t be lost in
    /// the midst of other error recovery operations.
    ///
    /// §32
    pub fn get_next(&mut self) {
        while self.loc == self.limit {
            self.fill_buffer();
        }
        self.loc += 1;
        self.cur_char = self.xord[self.buffer[(self.loc - 1) as usize] as usize]
            as i32;
        if self.cur_char >= 97 {
            if self.cur_char <= 122 {
                self.cur_char -= 32;
            } else if self.cur_char == INVALID_CODE {
                if self.chars_on_line > 0 {
                    self.output.write_char(b' ');
                    self.output.write_ln();
                }
                self.output.write_text(b"Illegal character in the file");
                self.show_error_context();
                self.cur_char = 63;
            }
        } else if self.cur_char <= 41 && self.cur_char >= 40 {
            self.loc -= 1;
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
        l = self.level;
        while self.level >= l {
            while self.loc == self.limit {
                self.fill_buffer();
            }
            self.loc += 1;
            if self.buffer[(self.loc - 1) as usize] == b')' {
                self.level -= 1;
            } else if self.buffer[(self.loc - 1) as usize] == b'(' {
                self.level += 1;
            }
        }
        if self.input_has_ended {
            if self.chars_on_line > 0 {
                self.output.write_char(b' ');
                self.output.write_ln();
            }
            self.output.write_text(b"File ended unexpectedly: No closing \")\"");
            self.show_error_context();
        }
        self.cur_char = 32;
    }
    /// Do this when the value has been scanned.
    ///
    /// After a property value has been scanned, we want to move just past the
    /// right parenthesis that should come next in the input (except for possible
    /// blank spaces).
    ///
    /// §35
    pub fn finish_the_property(&mut self) {
        while self.cur_char == 32 {
            self.get_next();
        }
        if self.cur_char != 41 {
            if self.chars_on_line > 0 {
                self.output.write_char(b' ');
                self.output.write_ln();
            }
            self.output.write_text(b"Junk after property value will be ignored");
            self.show_error_context();
        }
        self.skip_to_end_of_item();
    }
}
