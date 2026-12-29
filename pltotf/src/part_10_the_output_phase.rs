//! Part 10: The output phase
//!
//! # §127
//!
//! Now that we know how to get all of the font data correctly stored in
//! `PLtoTF`’s memory, it only remains to write the answers out.
//!
//! First of all, it is convenient to have an abbreviation for output to the
//! `TFM` file:
//!
//! # §128
//!
//! The general plan for producing `TFM` files is long but simple:
//!
//! # §129
//!
//! A `TFM` file begins with 12 numbers that tell how big its subfiles are.
//! We already know most of these numbers; for example, the number of distinct
//! widths is `memory[width]+1`, where the `+1` accounts for the zero width that
//! is always supposed to be present. But we still should compute the beginning
//! and ending character codes (`bc` and `ec`), the number of header words (`lh`),
//! and the total number of words in the `TFM` file (`lf`).
//!
//! # §130
//!
//! It might turn out that no characters exist at all. But `PLtoTF` keeps
//! going and writes the `TFM` anyway. In this case `ec` will be 0 and `bc`
//! will be 1.
//!
//! # §132
//!
//! The routines that follow need a few temporary variables of different types.
//!
//! # §133
//!
//! The header block follows the subfile sizes. The necessary information all
//! appears in `header_bytes`, except that the design size and the seven-bit-safe
//! flag must still be set.
//!
//! # §135
//!
//! The next block contains packed `char_info`.
//!
//! # §137
//!
//! We have output the packed indices for individual characters.
//! The scaled widths, heights, depths, and italic corrections are next.
//!
//! # §138
//!
//! One embarrassing problem remains: The ligature/kern program might be very
//! long, but the starting addresses in `char_remainder` can be at most 255.
//! Therefore we need to output some indirect address information; we want to
//! compute `lk_offset` so that addition of `lk_offset` to all remainders makes
//! all but `lk_offset` distinct remainders less than 256.
//!
//! For this we need a sorted table of all relevant remainders.
//!
//! # §144
//!
//! For our grand finale, we wind everything up by outputting the parameters.
use super::*;
impl Pltotf {
    /// Outputs a scaled `fix_word`.
    ///
    /// When a scaled quantity is output, we may need to divide it by `design_units`.
    /// The following subroutine takes care of this, using floating point arithmetic
    /// only if `design_units<>1.0`.
    ///
    /// §136
    pub fn out_scaled(&mut self, mut x: i32) {
        let mut n: i32 = 0;
        let mut m: i32 = 0;
        if (x as f64 / self.design_units as f64).abs() >= 16.0 {
            self.output.write_text(b"The relative dimension ");
            self.output.write_real(x as f64 / 1048576.0, 1, 3);
            self.output.write_text(b" is too large.");
            self.output.write_ln();
            self.output.write_text(b"  (Must be less than 16*designsize");
            if self.design_units != 1048576 {
                self.output.write_text(b" =");
                self.output.write_real(self.design_units as f64 / 65536.0, 1, 3);
                self.output.write_text(b" designunits");
            }
            self.output.write_char(b')');
            self.output.write_ln();
            x = 0;
        }
        if self.design_units != 1048576 {
            x = round(x as f64 / self.design_units as f64 * 1048576.0);
        }
        if x < 0 {
            self.tfm_file.write_item(255);
            x += 16777216;
            if x <= 0 {
                x = 1;
            }
        } else {
            self.tfm_file.write_item(0);
            if x >= 16777216 {
                x = 16777215;
            }
        };
        n = x / 65536;
        m = x % 65536;
        self.tfm_file.write_item(n as u8);
        self.tfm_file.write_item((m / 256) as u8);
        self.tfm_file.write_item((m % 256) as u8);
    }
}
