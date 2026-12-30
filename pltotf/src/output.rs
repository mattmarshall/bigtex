//! Writing the TFM file.
//!
//! Methods of [`Pltotf`]:
//!
//! - [`out_scaled`](crate::Pltotf::out_scaled): Outputs a scaled `fix_word`.
//!
//! # The output phase
//!
//! Part 10 of the book, §127 to §145.
//!
//! ## §127
//!
//! Now that we know how to get all of the font data correctly stored in
//! `PLtoTF`’s memory, it only remains to write the answers out.
//!
//! First of all, it is convenient to have an abbreviation for output to the
//! `TFM` file:
//!
//! ## §128
//!
//! The general plan for producing `TFM` files is long but simple:
//!
//! ## §129
//!
//! A `TFM` file begins with 12 numbers that tell how big its subfiles are.
//! We already know most of these numbers; for example, the number of distinct
//! widths is `memory[width]+1`, where the `+1` accounts for the zero width that
//! is always supposed to be present. But we still should compute the beginning
//! and ending character codes (`bc` and `ec`), the number of header words (`lh`),
//! and the total number of words in the `TFM` file (`lf`).
//!
//! ## §130
//!
//! It might turn out that no characters exist at all. But `PLtoTF` keeps
//! going and writes the `TFM` anyway. In this case `ec` will be 0 and `bc`
//! will be 1.
//!
//! ## §132
//!
//! The routines that follow need a few temporary variables of different types.
//!
//! ## §133
//!
//! The header block follows the subfile sizes. The necessary information all
//! appears in [`header_bytes`], except that the design size and the seven-bit-safe
//! flag must still be set.
//!
//! ## §135
//!
//! The next block contains packed `char_info`.
//!
//! ## §137
//!
//! We have output the packed indices for individual characters.
//! The scaled widths, heights, depths, and italic corrections are next.
//!
//! ## §138
//!
//! One embarrassing problem remains: The ligature/kern program might be very
//! long, but the starting addresses in [`char_remainder`] can be at most 255.
//! Therefore we need to output some indirect address information; we want to
//! compute [`lk_offset`] so that addition of [`lk_offset`] to all remainders makes
//! all but [`lk_offset`] distinct remainders less than 256.
//!
//! For this we need a sorted table of all relevant remainders.
//!
//! ## §144
//!
//! For our grand finale, we wind everything up by outputting the parameters.
//!
//! [`char_remainder`]: field@crate::properties::Properties::char_remainder
//! [`header_bytes`]: field@crate::properties::Properties::header_bytes
//! [`lk_offset`]: field@crate::output::Output::lk_offset

use crate::Pltotf;
use crate::input::numbers::FixWord;
use crate::properties::{HeaderIndex, Pointer};
use pascal_rt::{TextFile, Zero, boxed, round, stdout};

/// §138
#[derive(Clone, Copy)]
pub struct LabelTable {
    pub rr: i32,
    pub cc: i32,
}

impl Zero for LabelTable {
    fn zero() -> Self {
        LabelTable { rr: 0, cc: 0 }
    }
}

/// Writing the TFM file.
pub struct Output {
    pub output: TextFile,
    /// The smallest character code in the font.
    ///
    /// §129
    pub bc: i32,
    /// The largest character code in the font.
    ///
    /// §129
    pub ec: i32,
    /// The number of words in the header block.
    ///
    /// §129
    pub lh: HeaderIndex,
    /// The number of words in the entire `TFM` file.
    ///
    /// §129
    pub lf: i32,
    /// Has a font character been found?
    ///
    /// §129
    pub not_found: bool,
    /// Width being used to compute a check sum.
    ///
    /// §129
    pub temp_width: FixWord,
    /// Index into [`header_bytes`].
    ///
    /// §132
    ///
    /// [`header_bytes`]: field@crate::properties::Properties::header_bytes
    pub j: HeaderIndex,
    /// Index into [`memory`].
    ///
    /// §132
    ///
    /// [`memory`]: field@crate::properties::Properties::memory
    pub p: Pointer,
    /// Runs through the list heads for dimensions.
    ///
    /// §132
    pub q: Pointer,
    /// Runs through the parameters.
    ///
    /// §132
    pub par_ptr: i32,
    /// §138
    pub label_table: Box<[LabelTable]>,
    /// Index of highest entry in [`label_table`].
    ///
    /// §138
    ///
    /// [`label_table`]: field@crate::output::Output::label_table
    pub label_ptr: i32,
    /// Index into [`label_table`].
    ///
    /// §138
    ///
    /// [`label_table`]: field@crate::output::Output::label_table
    pub sort_ptr: i32,
    /// Smallest offset value that might work.
    ///
    /// §138
    pub lk_offset: i32,
    /// Label value that is being redirected.
    ///
    /// §138
    pub t: i32,
    /// Do we need a special word for [`bchar`]?
    ///
    /// §138
    ///
    /// [`bchar`]: field@crate::properties::Properties::bchar
    pub extra_loc_needed: bool,
}

impl Default for Output {
    fn default() -> Self {
        Output {
            output: stdout(),
            bc: 0,
            ec: 0,
            lh: HeaderIndex(0),
            lf: 0,
            not_found: false,
            temp_width: FixWord(0),
            j: HeaderIndex(0),
            p: Pointer(0),
            q: Pointer(0),
            par_ptr: 0,
            label_table: boxed(257),
            label_ptr: 0,
            sort_ptr: 0,
            lk_offset: 0,
            t: 0,
            extra_loc_needed: false,
        }
    }
}

/// # Writing the TFM file
///
/// See [`output`](crate::output).
impl Pltotf {
    /// Outputs a scaled `fix_word`.
    ///
    /// When a scaled quantity is output, we may need to divide it by [`design_units`].
    /// The following subroutine takes care of this, using floating point arithmetic
    /// only if `design_units<>1.0`.
    ///
    /// §136
    ///
    /// [`design_units`]: field@crate::properties::Properties::design_units
    pub fn out_scaled(&mut self, mut x: FixWord) {
        let mut n: FixWord = FixWord(0);
        let mut m: i32 = 0;
        if (x.0 as f64 / self.properties.design_units.0 as f64).abs() >= 16.0 {
            self.output.output.write_text(b"The relative dimension ");
            self.output.output.write_real(x.0 as f64 / 1048576.0, 1, 3);
            self.output.output.write_text(b" is too large.");
            self.output.output.write_ln();
            self.output.output.write_text(b"  (Must be less than 16*designsize");
            if self.properties.design_units != 1048576 {
                self.output.output.write_text(b" =");
                self.output
                    .output
                    .write_real(self.properties.design_units.0 as f64 / 65536.0, 1, 3);
                self.output.output.write_text(b" designunits");
            }
            self.output.output.write_char(b')');
            self.output.output.write_ln();
            x = FixWord(0);
        }
        if self.properties.design_units != 1048576 {
            x = FixWord(
                round(x.0 as f64 / self.properties.design_units.0 as f64 * 1048576.0),
            );
        }
        if x < 0 {
            self.files.tfm_file.write_item(255);
            x += 16777216;
            if x <= 0 {
                x = FixWord(1);
            }
        } else {
            self.files.tfm_file.write_item(0);
            if x >= 16777216 {
                x = FixWord(16777215);
            }
        };
        n = x / 65536;
        m = x.0 % 65536;
        self.files.tfm_file.write_item(n.0 as u8);
        self.files.tfm_file.write_item((m / 256) as u8);
        self.files.tfm_file.write_item((m % 256) as u8);
    }
}
