//! Writing the TeX file.
//!
//! Methods of [`Weave`]:
//!
//! - [`finish_line`](crate::Weave::finish_line): Do this at the end of a line.
//! - [`break_out`](crate::Weave::break_out): Finds a way to break the output line.
//! - [`out_mod`](crate::Weave::out_mod): Output a module number.
//! - [`out_name`](crate::Weave::out_name): Outputs a name.
//!
//! # Low-level output routines
//!
//! Part 12 of the book, §121 to §131.
//!
//! ## §121
//!
//! The TeX output is supposed to appear in lines at most [`line_length`]
//! characters long, so we place it into an output buffer. During the output
//! process, [`out_line`] will hold the current line number of the line about to
//! be output.
//!
//! ## §124
//!
//! In particular, the [`finish_line`] procedure is called near the very
//! beginning of phase two. We initialize the output variables in a slightly
//! tricky way so that the first line of the output file will be
//! ‘`\input webmac`’.
//!
//! ## §125
//!
//! When we wish to append the character `c` to the output buffer, we write
//! ‘`out(c)`’; this will cause the buffer to be emptied if it was already
//! full. Similarly, ‘`out2(c_1)(c_2)`’ appends a pair of characters.
//! A line break will occur at a space or after a single-nonletter
//! TeX control sequence.
//!
//! ## §126
//!
//! The [`break_out`] routine is called just before the output buffer is about
//! to overflow. To make this routine a little faster, we initialize position
//! 0 of the output buffer to ‘`\`’; this character isn’t really output.
//!
//! ## §128
//!
//! We get to this module only in unusual cases that the entire output line
//! consists of a string of backslashes followed by a string of nonblank
//! non-backslashes. In such cases it is almost always safe to break the
//! line by putting a `"%"` just before the last character.
//!
//! ## §129
//!
//! Here is a procedure that outputs a module number in decimal notation.
//!
//! [`break_out`]: crate::Weave::break_out
//! [`finish_line`]: crate::Weave::finish_line
//! [`line_length`]: crate::config::LINE_LENGTH
//! [`out_line`]: field@crate::output::Output::out_line

use crate::Weave;
use crate::config::{HARMLESS_MESSAGE, LINE_LENGTH, SPOTLESS};
use crate::chars::{Chars, TAB_MARK};
use crate::files::Files;
use crate::names::{NamePointer, WW};
use pascal_rt::boxed;

pub mod copy;
pub mod tokens;

/// Writing the TeX file.
pub struct Output {
    /// Assembled characters.
    ///
    /// §121
    pub out_buf: Box<[u8]>,
    /// Number of characters in [`out_buf`].
    ///
    /// §121
    ///
    /// [`out_buf`]: field@crate::output::Output::out_buf
    pub out_ptr: i32,
    /// Coordinates of next line to be output.
    ///
    /// §121
    pub out_line: i32,
    /// Digits to output.
    ///
    /// §129
    pub dig: Box<[u8]>,
}

impl Default for Output {
    fn default() -> Self {
        Output {
            out_buf: boxed(81),
            out_ptr: 0,
            out_line: 0,
            dig: boxed(5),
        }
    }
}

impl Output {
    /// Outputs `out_buf[1..b]`, where `b<=out_ptr`.
    ///
    /// The `flush_buffer` routine empties the buffer up to a given breakpoint,
    /// and moves any remaining characters to the beginning of the next line.
    /// If the `per_cent` parameter is `true`, a `"%"` is appended to the line
    /// that is being output; in this case the breakpoint `b` should be strictly
    /// less than [`line_length`]. If the `per_cent` parameter is `false`,
    /// trailing blanks are suppressed.
    /// The characters emptied from the buffer form a new line of output;
    /// if the `carryover` parameter is true, a `"%"` in that line will be
    /// carried over to the next line (so that TeX will ignore the completion
    /// of commented-out text).
    ///
    /// §122
    ///
    /// [`line_length`]: crate::config::LINE_LENGTH
    pub fn flush_buffer(
        &mut self,
        mut b: i32,
        mut per_cent: bool,
        mut carryover: bool,
        chars: &mut Chars,
        files: &mut Files,
    ) {
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        'l31: {
            'l30: {
                j = b;
                if !per_cent {
                    loop {
                        if j == 0 {
                            break 'l30;
                        }
                        if self.out_buf[j as usize] as i32 != 32 {
                            break 'l30;
                        }
                        j -= 1;
                    };
                }
            };
            for i1 in 1..=j {
                k = i1;
                files
                    .tex_file
                    .write_char(chars.xchr[self.out_buf[k as usize] as i32 as usize]);
            }
            if per_cent {
                files.tex_file.write_char(chars.xchr[37]);
            }
            files.tex_file.write_ln();
            self.out_line += 1;
            if carryover {
                for i2 in 1..=j {
                    k = i2;
                    if self.out_buf[k as usize] as i32 == 37 {
                        if k == 1 || self.out_buf[(k - 1) as usize] as i32 != 92 {
                            self.out_buf[b as usize] = 37;
                            b -= 1;
                            break 'l31;
                        }
                    }
                }
            }
        };
        if b < self.out_ptr {
            for i0 in b + 1..=self.out_ptr {
                k = i0;
                self.out_buf[(k - b) as usize] = self.out_buf[k as usize] as i32 as u8;
            }
        }
        self.out_ptr -= b;
    }
}

/// # Writing the TeX file
///
/// See [`output`](crate::output).
impl Weave {
    /// Do this at the end of a line.
    ///
    /// When we are copying TeX source material, we retain line breaks
    /// that occur in the input, except that an empty line is not
    /// output when the TeX source line was nonempty. For example, a line
    /// of the TeX file that contains only an index cross-reference entry
    /// will not be copied. The `finish_line` routine is called just before
    /// [`get_line`] inputs a new line, and just after a line break token has
    /// been emitted during the output of translated Pascal text.
    ///
    /// §123
    ///
    /// [`get_line`]: crate::Weave::get_line
    pub fn finish_line(&mut self) {
        let mut k: i32 = 0;
        if self.output.out_ptr > 0 {
            self.output
                .flush_buffer(
                    self.output.out_ptr,
                    false,
                    false,
                    &mut self.chars,
                    &mut self.files,
                );
        } else {
            for i0 in 0..=self.input.limit {
                k = i0;
                if self.files.buffer[k as usize] as i32 != 32
                    && self.files.buffer[k as usize] as i32 != TAB_MARK
                {
                    return;
                }
            }
            self.output.flush_buffer(0, false, false, &mut self.chars, &mut self.files);
        };
    }

    /// Finds a way to break the output line.
    ///
    /// A long line is broken at a blank space or just before a backslash that isn’t
    /// preceded by another backslash. In the latter case, a `"%"` is output at
    /// the break.
    ///
    /// §127
    pub fn break_out(&mut self) {
        let mut k: i32 = 0;
        let mut d: i32 = 0;
        k = self.output.out_ptr;
        loop {
            if k == 0 {
                self.files.term_out.write_ln();
                self.files.term_out.write_text(b"! Line had to be broken (output l.");
                self.files.term_out.write_int(self.output.out_line, 1);
                self.files.term_out.write_text(b"):");
                self.files.term_out.write_ln();
                for i0 in 1..=self.output.out_ptr - 1 {
                    k = i0;
                    self.files
                        .term_out
                        .write_char(
                            self
                                .chars
                                .xchr[self.output.out_buf[k as usize] as i32 as usize],
                        );
                }
                self.files.term_out.write_ln();
                if self.errors.history == SPOTLESS {
                    self.errors.history = HARMLESS_MESSAGE;
                }
                self.output
                    .flush_buffer(
                        self.output.out_ptr - 1,
                        true,
                        true,
                        &mut self.chars,
                        &mut self.files,
                    );
                return;
            }
            d = self.output.out_buf[k as usize] as i32;
            if d == 32 {
                self.output
                    .flush_buffer(k, false, true, &mut self.chars, &mut self.files);
                return;
            }
            if d == 92 && self.output.out_buf[(k - 1) as usize] as i32 != 92 {
                self.output
                    .flush_buffer(k - 1, true, true, &mut self.chars, &mut self.files);
                return;
            }
            k -= 1;
        };
    }

    /// Output a module number.
    ///
    /// The number to be converted by `out_mod` is known to be less than
    /// [`def_flag`], so it cannot have more than five decimal digits.  If
    /// the module is changed, we output ‘`\*`’ just after the number.
    ///
    /// §130
    ///
    /// [`def_flag`]: crate::names::DEF_FLAG
    pub fn out_mod(&mut self, mut m: i32) {
        let mut k: i32 = 0;
        let mut a: i32 = 0;
        k = 0;
        a = m;
        loop {
            self.output.dig[k as usize] = (a % 10) as u8;
            a = a / 10;
            k += 1;
            if a == 0 {
                break;
            }
        };
        loop {
            k -= 1;
            if self.output.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.output.out_ptr += 1;
            self.output.out_buf[self.output.out_ptr as usize] = (self
                .output
                .dig[k as usize] as i32 + 48) as u8;
            if k == 0 {
                break;
            }
        };
        if self.names.changed_module[m as usize] {
            if self.output.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.output.out_ptr += 1;
            self.output.out_buf[self.output.out_ptr as usize] = 92;
            if self.output.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.output.out_ptr += 1;
            self.output.out_buf[self.output.out_ptr as usize] = 42;
        }
    }

    /// Outputs a name.
    ///
    /// The `out_name` subroutine is used to output an identifier or index
    /// entry, enclosing it in braces.
    ///
    /// §131
    pub fn out_name(&mut self, mut p: NamePointer) {
        let mut k: i32 = 0;
        let mut w: i32 = 0;
        if self.output.out_ptr == LINE_LENGTH {
            self.break_out();
        }
        self.output.out_ptr += 1;
        self.output.out_buf[self.output.out_ptr as usize] = 123;
        w = p.0 % WW;
        for i0 in self.names.byte_start[p.index()]
            as i32..=self.names.byte_start[(p + WW).index()] as i32 - 1
        {
            k = i0;
            if self.names.byte_mem[w as usize][k as usize] as i32 == 95 {
                if self.output.out_ptr == LINE_LENGTH {
                    self.break_out();
                }
                self.output.out_ptr += 1;
                self.output.out_buf[self.output.out_ptr as usize] = 92;
            }
            if self.output.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.output.out_ptr += 1;
            self.output.out_buf[self.output.out_ptr as usize] = self
                .names
                .byte_mem[w as usize][k as usize] as i32 as u8;
        }
        if self.output.out_ptr == LINE_LENGTH {
            self.break_out();
        }
        self.output.out_ptr += 1;
        self.output.out_buf[self.output.out_ptr as usize] = 125;
    }
}
