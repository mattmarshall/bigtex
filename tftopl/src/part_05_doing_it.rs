//! Part 5: Doing it
//!
//! # §44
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
//! # §45
//!
//! Just before each character is processed, its code is printed in octal
//! notation. Up to eight such codes appear on a line; so we have a variable
//! to keep track of how many are currently there. We also keep track of
//! whether or not any errors have had to be corrected.
//!
//! # §47
//!
//! Error messages are given with the help of the `bad` and `range_error`
//! and `bad_char` macros:
//!
//! # §48
//!
//! There are a lot of simple things to do, and they have to be done one
//! at a time, so we might as well get down to business.  The first things
//! that `TFtoPL` will put into the `PL` file appear in the header part.
//!
//! # §50
//!
//! Incorrect design sizes are changed to 10 points.
//!
//! # §53
//!
//! The `font_type` starts out `vanilla`; possibly we need to reset it.
//!
//! # §57
//!
//! This program does not check to see if the `seven_bit_safe_flag` has the
//! correct setting, i.e., if it really reflects the seven-bit-safety of
//! the `TFM` file; the stated value is merely put into the `PL` file.
//! The `PLtoTF` program will store a correct value and give a warning
//! message if a file falsely claims to be safe.
//!
//! # §58
//!
//! The next thing to take care of is the list of parameters.
//!
//! # §60
//!
//! All `fix_word` values except the design size and the first parameter
//! will be checked to make sure that they are less than 16.0 in magnitude,
//! using the `check_fix` macro:
//!
//! # §62
//!
//! We need to check the range of all the remaining `fix_word` values,
//! and to make sure that `width[0]=0`, etc.
//!
//! # §63
//!
//! The ligature/kerning program comes next. Before we can put it out in
//! `PL` format, we need to make a table of “labels” that will be inserted
//! into the program. For each character `c` whose `tag` is `lig_tag` and
//! whose starting address is `r`, we will store the pair `(c,r)` in the
//! `label_table` array. If there’s a boundary-char program starting at `r`,
//! we also store the pair `(256,r)`.
//! This array is sorted by its second components, using the
//! simple method of straight insertion.
//!
//! # §65
//!
//! We’ll also identify and remove inaccessible program steps, using the
//! `activity` array.
//!
//! # §67
//!
//! We build the label table even when `nl=0`, because this catches errors
//! that would not otherwise be detected.
//!
//! # §71
//!
//! We ignore `pass_through` items, which don’t need to be mentioned in
//! the `PL` file.
//!
//! # §75
//!
//! The `SKIP` command is a bit tricky, because we will be omitting all
//! inaccessible commands.
//!
//! # §78
//!
//! The last thing on `TFtoPL`’s agenda is to go through the
//! list of `char_info` and spew out the information about each individual
//! character.
//!
//! # §84
//!
//! We want to make sure that there is no cycle of characters linked together
//! by `list_tag` entries, since TeX doesn’t want to risk endless loops.
//! If such a cycle exists, the routine here detects it when processing
//! the largest character code in the cycle.
//!
//! # §87
//!
//! Some of the extensible recipes may not actually be used, but TeX will
//! complain about them anyway if they refer to nonexistent characters.
//! Therefore `TFtoPL` must check them too.
use super::*;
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
impl Tftopl {
    /// Checks a string of length `<l`.
    ///
    /// Since we have to check two different BCPL strings for validity,
    /// we might as well write a subroutine to make the check.
    ///
    /// §52
    pub fn check_bcpl(&mut self, mut k: i32, mut l: i32) {
        let mut j: i32 = 0;
        let mut c: i32 = 0;
        if self.tfm[(k + 1000) as usize] as i32 >= l {
            self.perfect = false;
            if self.chars_on_line > 0 {
                self.output.write_char(b' ');
                self.output.write_ln();
            }
            self.chars_on_line = 0;
            self.output.write_text(b"Bad TFM file: ");
            self.output
                .write_text(b"String is too long; I've shortened it drastically.");
            self.output.write_ln();
            self.tfm[(k + 1000) as usize] = 1;
        }
        for i0 in k + 1..=k + self.tfm[(k + 1000) as usize] as i32 {
            j = i0;
            c = self.tfm[(j + 1000) as usize] as i32;
            if c == 40 || c == 41 {
                self.perfect = false;
                if self.chars_on_line > 0 {
                    self.output.write_char(b' ');
                    self.output.write_ln();
                }
                self.chars_on_line = 0;
                self.output.write_text(b"Bad TFM file: ");
                self.output
                    .write_text(b"Parenthesis in string has been changed to slash.");
                self.output.write_ln();
                self.tfm[(j + 1000) as usize] = 47;
            } else if c < 32 || c > 126 {
                self.perfect = false;
                if self.chars_on_line > 0 {
                    self.output.write_char(b' ');
                    self.output.write_ln();
                }
                self.chars_on_line = 0;
                self.output.write_text(b"Bad TFM file: ");
                self.output
                    .write_text(b"Nonstandard ASCII code has been blotted out.");
                self.output.write_ln();
                self.tfm[(j + 1000) as usize] = 63;
            } else if c >= 97 && c <= 122 {
                self.tfm[(j + 1000) as usize] = (c - 32) as u8;
            }
        }
    }
}
