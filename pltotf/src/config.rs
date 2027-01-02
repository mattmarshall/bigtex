//! The sizes of PLtoTF's arrays.
//!
//! Methods of [`Pltotf`]:
//!
//! - [`initialize`](crate::Pltotf::initialize): This procedure gets things started properly.
//!
//! # Introduction
//!
//! Part 1 of the book, §1 to §4.
//!
//! ## §1
//!
//! The `PLtoTF` utility program converts property-list (“`PL`”)
//! files into equivalent TeX font metric (“`TFM`”) files. It also
//! makes a thorough check of the given `PL` file, so that the `TFM`
//! file should be acceptable to TeX.
//!
//! The first `PLtoTF` program was designed by Leo Guibas in the summer of
//! 1978\. Contributions by Frank Liang, Doug Wyatt, and Lyle Ramshaw
//! also had a significant effect on the evolution of the present code.
//!
//! Extensions for an enhanced ligature mechanism were added by the author in 1989.
//!
//! The `banner` string defined here should be changed whenever `PLtoTF`
//! gets modified.
//!
//! ## §3
//!
//! The following parameters can be changed at compile time to extend or
//! reduce `PLtoTF`’s capacity.
//!
//! ## §4
//!
//! Here are some macros for common programming idioms.

use crate::Pltotf;
use crate::input::{FIRST_ORD, INVALID_CODE, LAST_ORD};
use crate::input::names::ITALIC;
use crate::input::numbers::FixWord;
use crate::properties::{FAMILY_LOC, HeaderIndex, NO_TAG, Pointer};

/// Length of lines displayed in error messages.
///
/// §3
pub const BUF_SIZE: i32 = 60;

/// Four times the maximum number of words allowed in the `TFM` file header block, must be 1024 or less.
///
/// §3
pub const MAX_HEADER_BYTES: i32 = 100;

/// The maximum number of `fontdimen` parameters allowed.
///
/// §3
pub const MAX_PARAM_WORDS: i32 = 30;

/// Maximum length of ligature program, must be at most `32767-257=32510`.
///
/// §3
pub const MAX_LIG_STEPS: i32 = 5000;

/// The maximum number of distinct kern values.
///
/// §3
pub const MAX_KERNS: i32 = 500;

/// Preferably a prime number, a bit larger than the number of character pairs in lig/kern steps.
///
/// §3
pub const HASH_SIZE: i32 = 5003;

/// # The sizes of PLtoTF's arrays
///
/// See [`config`](crate::config).
impl Pltotf {
    /// This procedure gets things started properly.
    ///
    /// This program is written entirely in standard Pascal, except that
    /// it has to do some slightly system-dependent character code conversion
    /// on input. Furthermore, lower case letters are used in error messages;
    /// they could be converted to upper case if necessary. The input is read
    /// from [`pl_file`], and the output is written on [`tfm_file`]; error messages and
    /// other remarks are written on the [`output`] file, which the user may
    /// choose to assign to the terminal if the system permits it.
    ///
    /// The term `print` is used instead of `write` when this program writes on
    /// the [`output`] file, so that all such output can be easily deflected.
    ///
    /// §2
    ///
    /// [`output`]: field@crate::output::Output::output
    /// [`pl_file`]: field@crate::format::Files::pl_file
    /// [`tfm_file`]: field@crate::format::Files::tfm_file
    pub fn initialize(&mut self) {
        let mut k: i32 = 0;
        let mut h: i32 = 0;
        let mut d: HeaderIndex = HeaderIndex(0);
        let mut c: i32 = 0;
        self.output.output.write_text(b"This is PLtoTF, Version 3.6");
        self.output.output.write_ln();
        self.files.pl_file.reset(b"pl_file", false);
        self.files.tfm_file.rewrite(b"tfm_file");
        for i0 in FIRST_ORD..=LAST_ORD {
            k = i0;
            self.input.xord[(k) as u8 as usize] = INVALID_CODE as u8;
        }
        self.input.xord[b' ' as usize] = 32;
        self.input.xord[b'!' as usize] = 33;
        self.input.xord[b'"' as usize] = 34;
        self.input.xord[b'#' as usize] = 35;
        self.input.xord[b'$' as usize] = 36;
        self.input.xord[b'%' as usize] = 37;
        self.input.xord[b'&' as usize] = 38;
        self.input.xord[b'\'' as usize] = 39;
        self.input.xord[b'(' as usize] = 40;
        self.input.xord[b')' as usize] = 41;
        self.input.xord[b'*' as usize] = 42;
        self.input.xord[b'+' as usize] = 43;
        self.input.xord[b',' as usize] = 44;
        self.input.xord[b'-' as usize] = 45;
        self.input.xord[b'.' as usize] = 46;
        self.input.xord[b'/' as usize] = 47;
        self.input.xord[b'0' as usize] = 48;
        self.input.xord[b'1' as usize] = 49;
        self.input.xord[b'2' as usize] = 50;
        self.input.xord[b'3' as usize] = 51;
        self.input.xord[b'4' as usize] = 52;
        self.input.xord[b'5' as usize] = 53;
        self.input.xord[b'6' as usize] = 54;
        self.input.xord[b'7' as usize] = 55;
        self.input.xord[b'8' as usize] = 56;
        self.input.xord[b'9' as usize] = 57;
        self.input.xord[b':' as usize] = 58;
        self.input.xord[b';' as usize] = 59;
        self.input.xord[b'<' as usize] = 60;
        self.input.xord[b'=' as usize] = 61;
        self.input.xord[b'>' as usize] = 62;
        self.input.xord[b'?' as usize] = 63;
        self.input.xord[b'@' as usize] = 64;
        self.input.xord[b'A' as usize] = 65;
        self.input.xord[b'B' as usize] = 66;
        self.input.xord[b'C' as usize] = 67;
        self.input.xord[b'D' as usize] = 68;
        self.input.xord[b'E' as usize] = 69;
        self.input.xord[b'F' as usize] = 70;
        self.input.xord[b'G' as usize] = 71;
        self.input.xord[b'H' as usize] = 72;
        self.input.xord[b'I' as usize] = 73;
        self.input.xord[b'J' as usize] = 74;
        self.input.xord[b'K' as usize] = 75;
        self.input.xord[b'L' as usize] = 76;
        self.input.xord[b'M' as usize] = 77;
        self.input.xord[b'N' as usize] = 78;
        self.input.xord[b'O' as usize] = 79;
        self.input.xord[b'P' as usize] = 80;
        self.input.xord[b'Q' as usize] = 81;
        self.input.xord[b'R' as usize] = 82;
        self.input.xord[b'S' as usize] = 83;
        self.input.xord[b'T' as usize] = 84;
        self.input.xord[b'U' as usize] = 85;
        self.input.xord[b'V' as usize] = 86;
        self.input.xord[b'W' as usize] = 87;
        self.input.xord[b'X' as usize] = 88;
        self.input.xord[b'Y' as usize] = 89;
        self.input.xord[b'Z' as usize] = 90;
        self.input.xord[b'[' as usize] = 91;
        self.input.xord[b'\\' as usize] = 92;
        self.input.xord[b']' as usize] = 93;
        self.input.xord[b'^' as usize] = 94;
        self.input.xord[b'_' as usize] = 95;
        self.input.xord[b'`' as usize] = 96;
        self.input.xord[b'a' as usize] = 97;
        self.input.xord[b'b' as usize] = 98;
        self.input.xord[b'c' as usize] = 99;
        self.input.xord[b'd' as usize] = 100;
        self.input.xord[b'e' as usize] = 101;
        self.input.xord[b'f' as usize] = 102;
        self.input.xord[b'g' as usize] = 103;
        self.input.xord[b'h' as usize] = 104;
        self.input.xord[b'i' as usize] = 105;
        self.input.xord[b'j' as usize] = 106;
        self.input.xord[b'k' as usize] = 107;
        self.input.xord[b'l' as usize] = 108;
        self.input.xord[b'm' as usize] = 109;
        self.input.xord[b'n' as usize] = 110;
        self.input.xord[b'o' as usize] = 111;
        self.input.xord[b'p' as usize] = 112;
        self.input.xord[b'q' as usize] = 113;
        self.input.xord[b'r' as usize] = 114;
        self.input.xord[b's' as usize] = 115;
        self.input.xord[b't' as usize] = 116;
        self.input.xord[b'u' as usize] = 117;
        self.input.xord[b'v' as usize] = 118;
        self.input.xord[b'w' as usize] = 119;
        self.input.xord[b'x' as usize] = 120;
        self.input.xord[b'y' as usize] = 121;
        self.input.xord[b'z' as usize] = 122;
        self.input.xord[b'{' as usize] = 123;
        self.input.xord[b'|' as usize] = 124;
        self.input.xord[b'}' as usize] = 125;
        self.input.xord[b'~' as usize] = 126;
        self.input.line = 0;
        self.input.good_indent = 0;
        self.input.indent = 0;
        self.input.level = 0;
        self.input.limit = 0;
        self.input.loc = 0;
        self.input.left_ln = true;
        self.input.right_ln = true;
        self.input.input_has_ended = false;
        self.input.chars_on_line = 0;
        self.names.start_ptr = 1;
        self.names.start[0] = 0;
        self.names.dict_ptr = 0;
        for i1 in 0..=100 {
            h = i1;
            self.names.nhash[h as usize] = 0;
        }
        for i2 in 0..=71 {
            d = HeaderIndex(i2);
            self.properties.header_bytes[d.index()] = 0;
        }
        self.properties.header_bytes[8] = 11;
        self.properties.header_bytes[9] = 85;
        self.properties.header_bytes[10] = 78;
        self.properties.header_bytes[11] = 83;
        self.properties.header_bytes[12] = 80;
        self.properties.header_bytes[13] = 69;
        self.properties.header_bytes[14] = 67;
        self.properties.header_bytes[15] = 73;
        self.properties.header_bytes[16] = 70;
        self.properties.header_bytes[17] = 73;
        self.properties.header_bytes[18] = 69;
        self.properties.header_bytes[19] = 68;
        for i3 in FAMILY_LOC..=59 {
            d = HeaderIndex(i3);
            self.properties.header_bytes[d.index()] = self
                .properties
                .header_bytes[(d - 40).index()] as i32 as u8;
        }
        self.properties.design_size = FixWord(10485760);
        self.properties.design_units = FixWord(1048576);
        self.properties.seven_bit_safe_flag = false;
        self.properties.header_ptr = HeaderIndex(72);
        self.properties.nl = 0;
        self.properties.min_nl = 0;
        self.properties.nk = 0;
        self.properties.ne = 0;
        self.properties.np = 0;
        self.properties.check_sum_specified = false;
        self.properties.bchar = 256;
        self.properties.set_bchar_label(32767);
        for i4 in 0..=255 {
            c = i4;
            self.properties.char_wd[c as usize] = 0;
            self.properties.char_ht[c as usize] = 0;
            self.properties.char_dp[c as usize] = 0;
            self.properties.char_ic[c as usize] = 0;
            self.properties.char_tag[c as usize] = NO_TAG as u8;
            self.properties.char_remainder[c as usize] = 0;
        }
        self.properties.memory[0] = FixWord(2147483647);
        self.properties.memory[1] = FixWord(0);
        self.properties.link[1] = 0;
        self.properties.memory[2] = FixWord(0);
        self.properties.link[2] = 0;
        self.properties.memory[3] = FixWord(0);
        self.properties.link[3] = 0;
        self.properties.memory[4] = FixWord(0);
        self.properties.link[4] = 0;
        self.properties.mem_ptr = Pointer(ITALIC);
        self.check.hash_ptr = 0;
        self.check.y_lig_cycle = 256;
        for i5 in 0..=HASH_SIZE {
            k = i5;
            self.check.hash[k as usize] = 0;
        }
    }
}
