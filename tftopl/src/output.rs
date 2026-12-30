//! Writing the property list.
//!
//! Methods of [`Tftopl`]:
//!
//! - [`out_digs`](crate::Tftopl::out_digs): Outputs `j` digits.
//! - [`print_digs`](crate::Tftopl::print_digs): Prints `j` digits.
//! - [`print_octal`](crate::Tftopl::print_octal): Prints octal value of `c`.
//! - [`out_ln`](crate::Tftopl::out_ln): Finishes one line, indents the next.
//! - [`left`](crate::Tftopl::left): Outputs a left parenthesis.
//! - [`right`](crate::Tftopl::right): Outputs a right parenthesis and finishes a line.
//! - [`out_bcpl`](crate::Tftopl::out_bcpl): Outputs a string, preceded by a blank space.
//! - [`out_octal`](crate::Tftopl::out_octal): Outputs `l` bytes in octal.
//! - [`out_char`](crate::Tftopl::out_char): Outputs a character.
//! - [`out_face`](crate::Tftopl::out_face): Outputs a `face`.
//! - [`out_fix`](crate::Tftopl::out_fix): Outputs a `fix_word`.
//!
//! # Basic output subroutines
//!
//! Part 4 of the book, §26 to §43.
//!
//! ## §26
//!
//! Let us now define some procedures that will reduce the rest of `TFtoPL`’s
//! work to a triviality.
//!
//! First of all, it is convenient to have an abbreviation for output to the
//! `PL` file:
//!
//! ## §27
//!
//! In order to stick to standard Pascal, we use three strings called
//! `ASCII_04`, `ASCII_10`, and `ASCII_14`, in terms of which we can do the
//! appropriate conversion of ASCII codes. Three other little strings are
//! used to produce `face` codes like `MIE`.
//!
//! ## §29
//!
//! The array [`dig`] will hold a sequence of digits to be output.
//!
//! ## §32
//!
//! A `PL` file has nested parentheses, and we want to format the output
//! so that its structure is clear. The [`level`] variable keeps track of the
//! depth of nesting.
//!
//! ## §41
//!
//! The following code outputs at least one digit even if `a=0`.
//!
//! ## §42
//!
//! And the following code outputs at least one digit to the right
//! of the decimal point.
//!
//! [`dig`]: field@crate::output::Writer::dig
//! [`level`]: field@crate::output::Writer::level

use crate::Tftopl;
use crate::metrics::{Index, VANILLA};
use pascal_rt::boxed;

/// Writing the property list.
pub struct Writer {
    /// Strings for output in the user’s external character set.
    ///
    /// §27
    pub ascii_04: Box<[u8]>,
    /// Strings for output in the user’s external character set.
    ///
    /// §27
    pub ascii_10: Box<[u8]>,
    /// Strings for output in the user’s external character set.
    ///
    /// §27
    pub ascii_14: Box<[u8]>,
    /// Handy string constants for `face` codes.
    ///
    /// §27
    pub mbl_string: Box<[u8]>,
    /// Handy string constants for `face` codes.
    ///
    /// §27
    pub ri_string: Box<[u8]>,
    /// Handy string constants for `face` codes.
    ///
    /// §27
    pub rce_string: Box<[u8]>,
    /// §29
    pub dig: Box<[u8]>,
    /// §32
    pub level: i32,
}

impl Default for Writer {
    fn default() -> Self {
        Writer {
            ascii_04: boxed(32),
            ascii_10: boxed(32),
            ascii_14: boxed(32),
            mbl_string: boxed(3),
            ri_string: boxed(3),
            rce_string: boxed(3),
            dig: boxed(12),
            level: 0,
        }
    }
}

/// # Writing the property list
///
/// See [`output`](crate::output).
impl Tftopl {
    /// Outputs `j` digits.
    ///
    /// Here, in fact, are two procedures that output `dig[j-1]``…``dig[0]`,
    /// given `j>0`.
    ///
    /// §30
    pub fn out_digs(&mut self, mut j: i32) {
        loop {
            j -= 1;
            self.files.pl_file.write_int(self.writer.dig[j as usize] as i32, 1);
            if j == 0 {
                break;
            }
        };
    }

    /// Prints `j` digits.
    ///
    /// §30
    pub fn print_digs(&mut self, mut j: i32) {
        loop {
            j -= 1;
            self.files.output.write_int(self.writer.dig[j as usize] as i32, 1);
            if j == 0 {
                break;
            }
        };
    }

    /// Prints octal value of `c`.
    ///
    /// The `print_octal` procedure indicates how [`print_digs`] can be used.
    /// Since this procedure is used only to print character codes, it always
    /// produces three digits.
    ///
    /// §31
    ///
    /// [`print_digs`]: crate::Tftopl::print_digs
    pub fn print_octal(&mut self, mut c: i32) {
        let mut j: i32 = 0;
        self.files.output.write_char(b'\'');
        for i0 in 0..=2 {
            j = i0;
            self.writer.dig[j as usize] = (c % 8) as u8;
            c = c / 8;
        }
        self.print_digs(3);
    }

    /// Finishes one line, indents the next.
    ///
    /// Three simple procedures suffice to produce the desired structure in the
    /// output.
    ///
    /// §34
    pub fn out_ln(&mut self) {
        let mut l: i32 = 0;
        self.files.pl_file.write_ln();
        for i0 in 1..=self.writer.level {
            l = i0;
            self.files.pl_file.write_text(b"   ");
        }
    }

    /// Outputs a left parenthesis.
    ///
    /// §34
    pub fn left(&mut self) {
        self.writer.level += 1;
        self.files.pl_file.write_char(b'(');
    }

    /// Outputs a right parenthesis and finishes a line.
    ///
    /// §34
    pub fn right(&mut self) {
        self.writer.level -= 1;
        self.files.pl_file.write_char(b')');
        self.out_ln();
    }

    /// Outputs a string, preceded by a blank space.
    ///
    /// The value associated with a property can be output in a variety of
    /// ways. For example, we might want to output a BCPL string that
    /// begins in `tfm[k]`:
    ///
    /// §35
    pub fn out_bcpl(&mut self, mut k: Index) {
        let mut l: i32 = 0;
        self.files.pl_file.write_char(b' ');
        l = self.metrics.tfm[(k.0 + 1000) as usize] as i32;
        while l > 0 {
            k += 1;
            l -= 1;
            match self.metrics.tfm[(k.0 + 1000) as usize] as i32 / 32 {
                1 => {
                    self.files
                        .pl_file
                        .write_char(
                            self
                                .writer
                                .ascii_04[(1
                                + self.metrics.tfm[(k.0 + 1000) as usize] as i32 % 32 - 1)
                                as usize],
                        );
                }
                2 => {
                    self.files
                        .pl_file
                        .write_char(
                            self
                                .writer
                                .ascii_10[(1
                                + self.metrics.tfm[(k.0 + 1000) as usize] as i32 % 32 - 1)
                                as usize],
                        );
                }
                3 => {
                    self.files
                        .pl_file
                        .write_char(
                            self
                                .writer
                                .ascii_14[(1
                                + self.metrics.tfm[(k.0 + 1000) as usize] as i32 % 32 - 1)
                                as usize],
                        );
                }
                _ => {}
            };
        }
    }

    /// Outputs `l` bytes in octal.
    ///
    /// The property value might also be a sequence of `l` bytes, beginning
    /// in `tfm[k]`, that we would like to output in octal notation.
    /// The following procedure assumes that `l<=4`, but larger values of `l`
    /// could be handled easily by enlarging the [`dig`] array and increasing
    /// the upper bounds on `b` and `j`.
    ///
    /// §36
    ///
    /// [`dig`]: field@crate::output::Writer::dig
    pub fn out_octal(&mut self, mut k: Index, mut l: Index) {
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut j: i32 = 0;
        self.files.pl_file.write_text(b" O ");
        a = 0;
        b = 0;
        j = 0;
        while l > 0 {
            l -= 1;
            if self.metrics.tfm[(k.0 + l.0 + 1000) as usize] as i32 != 0 {
                while b > 2 {
                    self.writer.dig[j as usize] = (a % 8) as u8;
                    a = a / 8;
                    b -= 3;
                    j += 1;
                }
                match b {
                    0 => {
                        a = self.metrics.tfm[(k.0 + l.0 + 1000) as usize] as i32;
                    }
                    1 => {
                        a += 2 * self.metrics.tfm[(k.0 + l.0 + 1000) as usize] as i32;
                    }
                    2 => {
                        a += 4 * self.metrics.tfm[(k.0 + l.0 + 1000) as usize] as i32;
                    }
                    _ => {}
                };
            }
            b += 8;
        }
        while a > 0 || j == 0 {
            self.writer.dig[j as usize] = (a % 8) as u8;
            a = a / 8;
            j += 1;
        }
        self.out_digs(j);
    }

    /// Outputs a character.
    ///
    /// The property value may be a character, which is output in octal
    /// unless it is a letter or a digit. This procedure is the only place
    /// where a lowercase letter will be output to the `PL` file.
    ///
    /// §38
    pub fn out_char(&mut self, mut c: i32) {
        if self.metrics.font_type > VANILLA {
            self.metrics.tfm[1000] = c as u8;
            self.out_octal(Index(0), Index(1));
        } else if c >= 48 && c <= 57 {
            self.files.pl_file.write_text(b" C ");
            self.files.pl_file.write_int(c - 48, 1);
        } else if c >= 65 && c <= 90 {
            self.files.pl_file.write_text(b" C ");
            self.files.pl_file.write_char(self.writer.ascii_10[(c - 63 - 1) as usize]);
        } else if c >= 97 && c <= 122 {
            self.files.pl_file.write_text(b" C ");
            self.files.pl_file.write_char(self.writer.ascii_14[(c - 95 - 1) as usize]);
        } else {
            self.metrics.tfm[1000] = c as u8;
            self.out_octal(Index(0), Index(1));
        };
    }

    /// Outputs a `face`.
    ///
    /// The property value might be a “face” byte, which is output in the
    /// curious code mentioned earlier, provided that it is less than 18.
    ///
    /// §39
    pub fn out_face(&mut self, mut k: Index) {
        let mut s: i32 = 0;
        let mut b: i32 = 0;
        if self.metrics.tfm[(k.0 + 1000) as usize] as i32 >= 18 {
            self.out_octal(k, Index(1));
        } else {
            self.files.pl_file.write_text(b" F ");
            s = self.metrics.tfm[(k.0 + 1000) as usize] as i32 % 2;
            b = self.metrics.tfm[(k.0 + 1000) as usize] as i32 / 2;
            self.files
                .pl_file
                .write_char(self.writer.mbl_string[(1 + b % 3 - 1) as usize]);
            self.files.pl_file.write_char(self.writer.ri_string[(1 + s - 1) as usize]);
            self.files
                .pl_file
                .write_char(self.writer.rce_string[(1 + b / 3 - 1) as usize]);
        };
    }

    /// Outputs a `fix_word`.
    ///
    /// And finally, the value might be a `fix_word`, which is output in
    /// decimal notation with just enough decimal places for `PLtoTF`
    /// to recover every bit of the given `fix_word`.
    ///
    /// All of the numbers involved in the intermediate calculations of
    /// this procedure will be nonnegative and less than `10·2^24`.
    ///
    /// §40
    pub fn out_fix(&mut self, mut k: Index) {
        let mut a: i32 = 0;
        let mut f: i32 = 0;
        let mut j: i32 = 0;
        let mut delta: i32 = 0;
        self.files.pl_file.write_text(b" R ");
        a = self.metrics.tfm[(k.0 + 1000) as usize] as i32 * 16
            + self.metrics.tfm[((k + 1).0 + 1000) as usize] as i32 / 16;
        f = (self.metrics.tfm[((k + 1).0 + 1000) as usize] as i32 % 16 * 256
            + self.metrics.tfm[((k + 2).0 + 1000) as usize] as i32) * 256
            + self.metrics.tfm[((k + 3).0 + 1000) as usize] as i32;
        if a > 2047 {
            self.files.pl_file.write_char(b'-');
            a = 4096 - a;
            if f > 0 {
                f = 1048576 - f;
                a -= 1;
            }
        }
        j = 0;
        loop {
            self.writer.dig[j as usize] = (a % 10) as u8;
            a = a / 10;
            j += 1;
            if a == 0 {
                break;
            }
        };
        self.out_digs(j);
        self.files.pl_file.write_char(b'.');
        f = 10 * f + 5;
        delta = 10;
        loop {
            if delta > 1048576 {
                f = f + 524288 - delta / 2;
            }
            self.files.pl_file.write_int(f / 1048576, 1);
            f = 10 * (f % 1048576);
            delta *= 10;
            if f <= delta {
                break;
            }
        };
    }
}
