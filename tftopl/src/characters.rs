//! The characters and their ligatures and kerns.
//!
//! Methods of [`Tftopl`]:
//!
//! - [`check_bcpl`](crate::Tftopl::check_bcpl): Checks a string of length `<l`.
//!
//! # Doing it
//!
//! Part 5 of the book, §44 to §87.
//!
//! ## §44
//!
//! TeX checks the information of a `TFM` file for validity as the
//! file is being read in, so that no further checks will be needed when
//! typesetting is going on. And when it finds something wrong, it just
//! calls the file “bad,” without identifying the nature of the problem,
//! since `TFM` files are supposed to be good almost all of the time.
//!
//! Of course, a bad file shows up every now and again, and that’s where
//! `TFtoPL` comes in. This program wants to catch at least as many errors as
//! TeX does, and to give informative error messages besides.
//! All of the errors are corrected, so that the `PL` output will
//! be correct (unless, of course, the `TFM` file was so loused up
//! that no attempt is being made to fathom it).
//!
//! ## §45
//!
//! Just before each character is processed, its code is printed in octal
//! notation. Up to eight such codes appear on a line; so we have a variable
//! to keep track of how many are currently there. We also keep track of
//! whether or not any errors have had to be corrected.
//!
//! ## §47
//!
//! Error messages are given with the help of the `bad` and `range_error`
//! and `bad_char` macros:
//!
//! ## §48
//!
//! There are a lot of simple things to do, and they have to be done one
//! at a time, so we might as well get down to business.  The first things
//! that `TFtoPL` will put into the `PL` file appear in the header part.
//!
//! ## §50
//!
//! Incorrect design sizes are changed to 10 points.
//!
//! ## §53
//!
//! The [`font_type`] starts out [`vanilla`]; possibly we need to reset it.
//!
//! ## §57
//!
//! This program does not check to see if the `seven_bit_safe_flag` has the
//! correct setting, i.e., if it really reflects the seven-bit-safety of
//! the `TFM` file; the stated value is merely put into the `PL` file.
//! The `PLtoTF` program will store a correct value and give a warning
//! message if a file falsely claims to be safe.
//!
//! ## §58
//!
//! The next thing to take care of is the list of parameters.
//!
//! ## §60
//!
//! All `fix_word` values except the design size and the first parameter
//! will be checked to make sure that they are less than 16.0 in magnitude,
//! using the `check_fix` macro:
//!
//! ## §62
//!
//! We need to check the range of all the remaining `fix_word` values,
//! and to make sure that `width[0]=0`, etc.
//!
//! ## §63
//!
//! The ligature/kerning program comes next. Before we can put it out in
//! `PL` format, we need to make a table of “labels” that will be inserted
//! into the program. For each character `c` whose [`tag`] is [`lig_tag`] and
//! whose starting address is `r`, we will store the pair `(c,r)` in the
//! [`label_table`] array. If there’s a boundary-char program starting at `r`,
//! we also store the pair `(256,r)`.
//! This array is sorted by its second components, using the
//! simple method of straight insertion.
//!
//! ## §65
//!
//! We’ll also identify and remove inaccessible program steps, using the
//! [`activity`] array.
//!
//! ## §67
//!
//! We build the label table even when `nl=0`, because this catches errors
//! that would not otherwise be detected.
//!
//! ## §71
//!
//! We ignore [`pass_through`] items, which don’t need to be mentioned in
//! the `PL` file.
//!
//! ## §75
//!
//! The `SKIP` command is a bit tricky, because we will be omitting all
//! inaccessible commands.
//!
//! ## §78
//!
//! The last thing on `TFtoPL`’s agenda is to go through the
//! list of `char_info` and spew out the information about each individual
//! character.
//!
//! ## §84
//!
//! We want to make sure that there is no cycle of characters linked together
//! by [`list_tag`] entries, since TeX doesn’t want to risk endless loops.
//! If such a cycle exists, the routine here detects it when processing
//! the largest character code in the cycle.
//!
//! ## §87
//!
//! Some of the extensible recipes may not actually be used, but TeX will
//! complain about them anyway if they refer to nonexistent characters.
//! Therefore `TFtoPL` must check them too.
//!
//! [`activity`]: field@crate::characters::Characters::activity
//! [`font_type`]: field@crate::metrics::Metrics::font_type
//! [`label_table`]: field@crate::characters::Characters::label_table
//! [`lig_tag`]: crate::format::LIG_TAG
//! [`list_tag`]: crate::format::LIST_TAG
//! [`pass_through`]: crate::characters::PASS_THROUGH
//! [`tag`]: crate::metrics::Metrics::tag
//! [`vanilla`]: crate::metrics::VANILLA

use crate::Tftopl;
use crate::metrics::Index;
use pascal_rt::{Zero, boxed};

pub mod loops;

/// A program step that can be relevant.
///
/// §65
pub const ACCESSIBLE: i32 = 2;

/// A program step passed through on initialization.
///
/// §65
pub const PASS_THROUGH: i32 = 1;

/// A program step not known to be reachable.
///
/// §65
pub const UNREACHABLE: i32 = 0;

/// §63
#[derive(Clone, Copy)]
pub struct LabelTable {
    pub cc: i32,
    pub rr: i32,
}

impl Zero for LabelTable {
    fn zero() -> Self {
        LabelTable { cc: 0, rr: 0 }
    }
}

/// The characters and their ligatures and kerns.
pub struct Characters {
    /// The number of characters printed on the current line.
    ///
    /// §45
    pub chars_on_line: i32,
    /// Was the file free of errors?
    ///
    /// §45
    pub perfect: bool,
    /// An index to words of a subfile.
    ///
    /// §47
    pub i: i32,
    /// A random character.
    ///
    /// §47
    pub c: i32,
    /// Byte number in a word.
    ///
    /// §47
    pub d: i32,
    /// A random index.
    ///
    /// §47
    pub k: Index,
    /// A random two-byte value.
    ///
    /// §47
    pub r: i32,
    /// For when we need to enumerate a small set.
    ///
    /// §47
    pub count: i32,
    /// §63
    pub label_table: Box<[LabelTable]>,
    /// The largest entry in [`label_table`].
    ///
    /// §63
    ///
    /// [`label_table`]: field@crate::characters::Characters::label_table
    pub label_ptr: i32,
    /// Index into [`label_table`].
    ///
    /// §63
    ///
    /// [`label_table`]: field@crate::characters::Characters::label_table
    pub sort_ptr: i32,
    /// Boundary character, or 256 if none.
    ///
    /// §63
    pub boundary_char: i32,
    /// Beginning of boundary character program.
    ///
    /// §63
    pub bchar_label: i32,
    /// §65
    pub activity: Box<[u8]>,
    /// Indices into [`activity`].
    ///
    /// §65
    ///
    /// [`activity`]: field@crate::characters::Characters::activity
    pub ai: i32,
    /// Indices into [`activity`].
    ///
    /// §65
    ///
    /// [`activity`]: field@crate::characters::Characters::activity
    pub acti: i32,
}

impl Default for Characters {
    fn default() -> Self {
        Characters {
            chars_on_line: 0,
            perfect: false,
            i: 0,
            c: 0,
            d: 0,
            k: Index(0),
            r: 0,
            count: 0,
            label_table: boxed(259),
            label_ptr: 0,
            sort_ptr: 0,
            boundary_char: 0,
            bchar_label: 0,
            activity: boxed(5001),
            ai: 0,
            acti: 0,
        }
    }
}

/// # The characters and their ligatures and kerns
///
/// See [`characters`](crate::characters).
impl Tftopl {
    /// Checks a string of length `<l`.
    ///
    /// Since we have to check two different BCPL strings for validity,
    /// we might as well write a subroutine to make the check.
    ///
    /// §52
    pub fn check_bcpl(&mut self, mut k: Index, mut l: Index) {
        let mut j: Index = Index(0);
        let mut c: i32 = 0;
        if self.metrics.tfm[(k.0 + 1000) as usize] as i32 >= l.0 {
            self.characters.perfect = false;
            if self.characters.chars_on_line > 0 {
                self.files.output.write_char(b' ');
                self.files.output.write_ln();
            }
            self.characters.chars_on_line = 0;
            self.files.output.write_text(b"Bad TFM file: ");
            self.files
                .output
                .write_text(b"String is too long; I've shortened it drastically.");
            self.files.output.write_ln();
            self.metrics.tfm[(k.0 + 1000) as usize] = 1;
        }
        for i0 in (k + 1).0..=(k + self.metrics.tfm[(k.0 + 1000) as usize] as i32).0 {
            j = Index(i0);
            c = self.metrics.tfm[(j.0 + 1000) as usize] as i32;
            if c == 40 || c == 41 {
                self.characters.perfect = false;
                if self.characters.chars_on_line > 0 {
                    self.files.output.write_char(b' ');
                    self.files.output.write_ln();
                }
                self.characters.chars_on_line = 0;
                self.files.output.write_text(b"Bad TFM file: ");
                self.files
                    .output
                    .write_text(b"Parenthesis in string has been changed to slash.");
                self.files.output.write_ln();
                self.metrics.tfm[(j.0 + 1000) as usize] = 47;
            } else if c < 32 || c > 126 {
                self.characters.perfect = false;
                if self.characters.chars_on_line > 0 {
                    self.files.output.write_char(b' ');
                    self.files.output.write_ln();
                }
                self.characters.chars_on_line = 0;
                self.files.output.write_text(b"Bad TFM file: ");
                self.files
                    .output
                    .write_text(b"Nonstandard ASCII code has been blotted out.");
                self.files.output.write_ln();
                self.metrics.tfm[(j.0 + 1000) as usize] = 63;
            } else if c >= 97 && c <= 122 {
                self.metrics.tfm[(j.0 + 1000) as usize] = (c - 32) as u8;
            }
        }
    }
}
