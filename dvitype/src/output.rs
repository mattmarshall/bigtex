//! Low-level output.
//!
//! Methods of [`Dvitype`]:
//!
//! - [`flush_text`](crate::Dvitype::flush_text): The `flush_text` procedure will empty the buffer if there is something in it.
//! - [`out_text`](crate::Dvitype::out_text): And the `out_text` procedure puts something in it.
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

use crate::Dvitype;
use crate::config::LINE_LENGTH;
use crate::options::ERRORS_ONLY;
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

/// # Low-level output
///
/// See [`output`](crate::output).
impl Dvitype {
    /// The `flush_text` procedure will empty the buffer if there is something in it.
    ///
    /// §69
    pub fn flush_text(&mut self) {
        let mut k: i32 = 0;
        if self.text.text_ptr > 0 {
            if self.options.out_mode > ERRORS_ONLY {
                self.text.output.write_char(b'[');
                for i0 in 1..=self.text.text_ptr {
                    k = i0;
                    self.text
                        .output
                        .write_char(
                            self
                                .chars
                                .xchr[self.text.text_buf[(k - 1) as usize] as i32 as usize],
                        );
                }
                self.text.output.write_char(b']');
                self.text.output.write_ln();
            }
            self.text.text_ptr = 0;
        }
    }

    /// And the `out_text` procedure puts something in it.
    ///
    /// §70
    pub fn out_text(&mut self, mut c: i32) {
        if self.text.text_ptr == LINE_LENGTH - 2 {
            self.flush_text();
        }
        self.text.text_ptr += 1;
        self.text.text_buf[(self.text.text_ptr - 1) as usize] = c as u8;
    }
}
