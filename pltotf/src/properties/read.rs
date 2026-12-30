//! Reading the property list.
//!
//! Methods of [`Pltotf`]:
//!
//! - [`junk_error`](crate::Pltotf::junk_error): Gets past no man’s land.
//! - [`read_four_bytes`](crate::Pltotf::read_four_bytes): The `case` statement just given makes use of two subroutines that we haven’t defined yet.
//! - [`read_bcpl`](crate::Pltotf::read_bcpl): The second little procedure is used to scan a string and to store it in the “BCPL format” required by `TFM` files.
//!
//! # The input phase
//!
//! Part 8 of the book, §81 to §108.
//!
//! ## §81
//!
//! We’re ready now to read and parse the `PL` file, storing property
//! values as we go.
//!
//! ## §84
//!
//! For each font property, we are supposed to read the data from the
//! left parenthesis that is the current value of [`cur_char`] to the right
//! parenthesis that matches it in the input. The main complication is
//! to recover with reasonable grace from various error conditions that might arise.
//!
//! ## §92
//!
//! The remaining kinds of font property values that need to be read are
//! those that involve property lists on higher levels. Each of these has a
//! loop similar to the one that was used at level zero. Then we put the
//! right parenthesis back so that ‘[`finish_the_property`]’ will be happy;
//! there is probably a more elegant way to do this.
//!
//! ## §103
//!
//! Finally we come to the part of `PLtoTF`’s input mechanism
//! that is used most, the processing of individual character data.
//!
//! [`cur_char`]: field@crate::input::scan::Scanner::cur_char
//! [`finish_the_property`]: crate::Pltotf::finish_the_property

use crate::Pltotf;
use crate::input::Input;
use crate::properties::{EXT_TAG, HeaderIndex, LIG_TAG, LIST_TAG, NO_TAG, Properties};
use crate::output::Output;

/// Op code for a kern step.
///
/// §98
pub const KERN_FLAG: i32 = 128;

/// Value indicating ‘`STOP`’ in a lig/kern program.
///
/// §98
pub const STOP_FLAG: i32 = 128;

/// Reading the property list.
pub struct Reader {
    /// The current character or byte being processed.
    ///
    /// §81
    pub c: i32,
    /// Was the last `LIGTABLE` property `LIG` or `KRN`?
    ///
    /// §98
    pub lk_step_ended: bool,
    /// An index into [`kern`].
    ///
    /// §98
    ///
    /// [`kern`]: field@crate::properties::Properties::kern
    pub krn_ptr: i32,
}

impl Default for Reader {
    fn default() -> Self {
        Reader {
            c: 0,
            lk_step_ended: false,
            krn_ptr: 0,
        }
    }
}

impl Input {
    /// Print error if `c` already tagged.
    ///
    /// When a character is about to be tagged, we call the following
    /// procedure so that an error message is given in case of multiple tags.
    ///
    /// §96
    pub fn check_tag(
        &mut self,
        mut c: i32,
        output: &mut Output,
        properties: &mut Properties,
    ) {
        match properties.char_tag[c as usize] as i32 {
            NO_TAG => {}
            LIG_TAG => {
                if self.chars_on_line > 0 {
                    output.output.write_char(b' ');
                    output.output.write_ln();
                }
                output
                    .output
                    .write_text(b"This character already appeared in a LIGTABLE LABEL");
                self.show_error_context(output);
            }
            LIST_TAG => {
                if self.chars_on_line > 0 {
                    output.output.write_char(b' ');
                    output.output.write_ln();
                }
                output
                    .output
                    .write_text(b"This character already has a NEXTLARGER spec");
                self.show_error_context(output);
            }
            EXT_TAG => {
                if self.chars_on_line > 0 {
                    output.output.write_char(b' ');
                    output.output.write_ln();
                }
                output.output.write_text(b"This character already has a VARCHAR spec");
                self.show_error_context(output);
            }
            _ => {}
        };
    }
}

impl Output {
    /// Prints three octal digits.
    ///
    /// The input routine is now complete except for the following code,
    /// which prints a progress report as the file is being read.
    ///
    /// §107
    pub fn print_octal(&mut self, mut c: i32) {
        self.output.write_char(b'\'');
        self.output.write_int(c / 64, 1);
        self.output.write_int(c / 8 % 8, 1);
        self.output.write_int(c % 8, 1);
    }
}

/// # Reading the property list
///
/// See [`properties::read`](crate::properties::read).
impl Pltotf {
    /// Gets past no man’s land.
    ///
    /// The `junk_error` routine just referred to is called when something
    /// appears in the forbidden area between properties of a property list.
    ///
    /// §83
    pub fn junk_error(&mut self) {
        if self.input.chars_on_line > 0 {
            self.output.output.write_char(b' ');
            self.output.output.write_ln();
        }
        self.output.output.write_text(b"There's junk here that is not in parentheses");
        self.input.show_error_context(&mut self.output);
        loop {
            self.get_next();
            if self.scanner.cur_char == 40 || self.scanner.cur_char == 41 {
                break;
            }
        };
    }

    /// The `case` statement just given makes use of two subroutines that we
    /// haven’t defined yet. The first of these puts a 32-bit octal quantity
    /// into four specified bytes of the header block.
    ///
    /// §86
    pub fn read_four_bytes(&mut self, mut l: HeaderIndex) {
        self.get_four_bytes();
        self.properties.header_bytes[l.index()] = self.numbers.c0() as u8;
        self.properties.header_bytes[(l + 1).index()] = self.numbers.c1() as u8;
        self.properties.header_bytes[(l + 2).index()] = self.numbers.c2() as u8;
        self.properties.header_bytes[(l + 3).index()] = self.numbers.c3() as u8;
    }

    /// The second little procedure is used to scan a string and to store it in
    /// the “BCPL format” required by `TFM` files. The string is supposed
    /// to contain at most `n` bytes, including the first byte (which holds the
    /// length of the rest of the string).
    ///
    /// §87
    pub fn read_bcpl(&mut self, mut l: HeaderIndex, mut n: i32) {
        let mut k: HeaderIndex = HeaderIndex(0);
        k = l;
        while self.scanner.cur_char == 32 {
            self.get_next();
        }
        while self.scanner.cur_char != 40 && self.scanner.cur_char != 41 {
            if k < l + n {
                k += 1;
            }
            if k < l + n {
                self.properties.header_bytes[k.index()] = self.scanner.cur_char as u8;
            }
            self.get_next();
        }
        if k == l + n {
            if self.input.chars_on_line > 0 {
                self.output.output.write_char(b' ');
                self.output.output.write_ln();
            }
            self.output.output.write_text(b"String is too long; its first ");
            self.output.output.write_int(n - 1, 1);
            self.output.output.write_text(b" characters will be kept");
            self.input.show_error_context(&mut self.output);
            k -= 1;
        }
        self.properties.header_bytes[l.index()] = (k - l) as u8;
        while k < l + n - 1 {
            k += 1;
            self.properties.header_bytes[k.index()] = 0;
        }
    }
}
