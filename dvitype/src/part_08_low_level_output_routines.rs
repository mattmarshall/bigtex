//! Part 8: Low level output routines
//!
//! # §67
//!
//! Simple text in the `DVI` file is saved in a buffer until `line_length-2`
//! characters have accumulated, or until some non-simple `DVI` operation
//! occurs. Then the accumulated text is printed on a line, surrounded by
//! brackets. The global variable `text_ptr` keeps track of the number of
//! characters currently in the buffer.
use super::*;
impl Dvitype {
    /// The `flush_text` procedure will empty the buffer if there is something in it.
    ///
    /// §69
    pub fn flush_text(&mut self) {
        let mut k: i32 = 0;
        if self.text_ptr > 0 {
            if self.out_mode > ERRORS_ONLY {
                self.output.write_char(b'[');
                for i0 in 1..=self.text_ptr {
                    k = i0;
                    self.output
                        .write_char(
                            self.xchr[self.text_buf[(k - 1) as usize] as i32 as usize],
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
    pub fn out_text(&mut self, mut c: i32) {
        if self.text_ptr == LINE_LENGTH - 2 {
            self.flush_text();
        }
        self.text_ptr += 1;
        self.text_buf[(self.text_ptr - 1) as usize] = c as u8;
    }
}
