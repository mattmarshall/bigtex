//! Low-level output.
//!
//! # Low level output routines
//!
//! Part 8 of the book, §67 to §70.
//!
//! ## §67
//!
//! Simple text in the `DVI` file is saved in a buffer until `line_length-2`
//! characters have accumulated, or until some non-simple `DVI` operation
//! occurs. Then the accumulated text is printed on a line, surrounded by
//! brackets. The global variable [`text_ptr`] keeps track of the number of
//! characters currently in the buffer.
//!
//! [`text_ptr`]: field@crate::output::TextBuffer::text_ptr

use crate::config::LINE_LENGTH;
use crate::chars::Chars;
use crate::options::{ERRORS_ONLY, Options};
use pascal_rt::{TextFile, boxed, stdout};

/// Low-level output.
pub struct TextBuffer {
    pub output: TextFile,
    /// The number of characters in [`text_buf`].
    ///
    /// §67
    ///
    /// [`text_buf`]: field@crate::output::TextBuffer::text_buf
    pub text_ptr: i32,
    /// Saved characters.
    ///
    /// §67
    pub text_buf: Box<[u8]>,
}

impl Default for TextBuffer {
    fn default() -> Self {
        TextBuffer {
            output: stdout(),
            text_ptr: 0,
            text_buf: boxed(79),
        }
    }
}

impl TextBuffer {
    /// The `flush_text` procedure will empty the buffer if there is something in it.
    ///
    /// §69
    pub fn flush_text(&mut self, chars: &mut Chars, options: &mut Options) {
        let mut k: i32 = 0;
        if self.text_ptr > 0 {
            if options.out_mode > ERRORS_ONLY {
                self.output.write_char(b'[');
                for i0 in 1..=self.text_ptr {
                    k = i0;
                    self.output
                        .write_char(
                            chars.xchr[self.text_buf[(k - 1) as usize] as i32 as usize],
                        );
                }
                self.output.write_char(b']');
                self.output.write_ln();
            }
            self.text_ptr = 0;
        }
    }

    /// And the `out_text` procedure puts something in it.
    ///
    /// §70
    pub fn out_text(&mut self, mut c: i32, chars: &mut Chars, options: &mut Options) {
        if self.text_ptr == LINE_LENGTH - 2 {
            self.flush_text(chars, options);
        }
        self.text_ptr += 1;
        self.text_buf[(self.text_ptr - 1) as usize] = c as u8;
    }
}
