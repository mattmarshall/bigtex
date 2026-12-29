//! Part 1: Introduction
//!
//! # §1
//!
//! The `TFtoPL` utility program converts TeX font metric (“`TFM`”)
//! files into equivalent property-list (“`PL`”) files. It also
//! makes a thorough check of the given `TFM` file, using essentially the
//! same algorithm as TeX. Thus if TeX complains that a `TFM`
//! file is “bad,” this program will pinpoint the source or sources of
//! badness. A `PL` file output by this program can be edited with
//! a normal text editor, and the result can be converted back to `TFM`
//! format using the companion program `PLtoTF`.
//!
//! The first `TFtoPL` program was designed by Leo Guibas in the summer of
//! 1978\. Contributions by Frank Liang, Doug Wyatt, and Lyle Ramshaw
//! also had a significant effect on the evolution of the present code.
//!
//! Extensions for an enhanced ligature mechanism were added by the author in 1989.
//!
//! The `banner` string defined here should be changed whenever `TFtoPL`
//! gets modified.
//!
//! # §3
//!
//! If the program has to stop prematurely, it goes to the
//! ‘`final_end`’.
//!
//! # §4
//!
//! The following parameters can be changed at compile time to extend or
//! reduce `TFtoPL`’s capacity.
//!
//! # §5
//!
//! Here are some macros for common programming idioms.
use super::*;
/// Maximum length of `tfm` data, in bytes.
///
/// §4
pub const TFM_SIZE: i32 = 30000;
/// Maximum length of `lig_kern` program, in words.
///
/// §4
pub const LIG_SIZE: i32 = 5000;
/// Preferably a prime number, a bit larger than the number of character pairs in lig/kern steps.
///
/// §4
pub const HASH_SIZE: i32 = 5003;
impl Tftopl {
    /// This procedure gets things started properly.
    ///
    /// This program is written entirely in standard Pascal, except that
    /// it occasionally has lower case letters in strings that are output.
    /// Such letters can be converted to upper case if necessary. The input is read
    /// from `tfm_file`, and the output is written on `pl_file`; error messages and
    /// other remarks are written on the `output` file, which the user may
    /// choose to assign to the terminal if the system permits it.
    ///
    /// The term `print` is used instead of `write` when this program writes on
    /// the `output` file, so that all such output can be easily deflected.
    ///
    /// §2
    pub fn initialize(&mut self) {
        self.output.write_text(b"This is TFtoPL, Version 3.3");
        self.output.write_ln();
        self.tfm_file.reset(b"tfm_file", false);
        self.pl_file.rewrite(b"pl_file");
        set_text(&mut self.ascii_04, b" !\"#$%&'()*+,-./0123456789:;<=>?");
        set_text(&mut self.ascii_10, b"@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_");
        set_text(&mut self.ascii_14, b"`abcdefghijklmnopqrstuvwxyz{|}~ ");
        set_text(&mut self.mbl_string, b"MBL");
        set_text(&mut self.ri_string, b"RI ");
        set_text(&mut self.rce_string, b"RCE");
        self.level = 0;
        self.chars_on_line = 0;
        self.perfect = true;
        self.boundary_char = 256;
        self.bchar_label = 32767;
        self.label_ptr = 0;
        self.label_table[0].rr = 0;
    }
}
