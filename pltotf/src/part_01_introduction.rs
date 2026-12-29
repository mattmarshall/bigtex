//! Part 1: Introduction
//!
//! # §1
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
//! # §3
//!
//! The following parameters can be changed at compile time to extend or
//! reduce `PLtoTF`’s capacity.
//!
//! # §4
//!
//! Here are some macros for common programming idioms.
use super::*;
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
impl Pltotf {
    /// This procedure gets things started properly.
    ///
    /// This program is written entirely in standard Pascal, except that
    /// it has to do some slightly system-dependent character code conversion
    /// on input. Furthermore, lower case letters are used in error messages;
    /// they could be converted to upper case if necessary. The input is read
    /// from `pl_file`, and the output is written on `tfm_file`; error messages and
    /// other remarks are written on the `output` file, which the user may
    /// choose to assign to the terminal if the system permits it.
    ///
    /// The term `print` is used instead of `write` when this program writes on
    /// the `output` file, so that all such output can be easily deflected.
    ///
    /// §2
    pub fn initialize(&mut self) {
        let mut k: i32 = 0;
        let mut h: i32 = 0;
        let mut d: i32 = 0;
        let mut c: i32 = 0;
        self.output.write_text(b"This is PLtoTF, Version 3.6");
        self.output.write_ln();
        self.pl_file.reset(b"pl_file", false);
        self.tfm_file.rewrite(b"tfm_file");
        for i0 in FIRST_ORD..=LAST_ORD {
            k = i0;
            self.xord[(k) as u8 as usize] = INVALID_CODE as u8;
        }
        self.xord[b' ' as usize] = 32;
        self.xord[b'!' as usize] = 33;
        self.xord[b'"' as usize] = 34;
        self.xord[b'#' as usize] = 35;
        self.xord[b'$' as usize] = 36;
        self.xord[b'%' as usize] = 37;
        self.xord[b'&' as usize] = 38;
        self.xord[b'\'' as usize] = 39;
        self.xord[b'(' as usize] = 40;
        self.xord[b')' as usize] = 41;
        self.xord[b'*' as usize] = 42;
        self.xord[b'+' as usize] = 43;
        self.xord[b',' as usize] = 44;
        self.xord[b'-' as usize] = 45;
        self.xord[b'.' as usize] = 46;
        self.xord[b'/' as usize] = 47;
        self.xord[b'0' as usize] = 48;
        self.xord[b'1' as usize] = 49;
        self.xord[b'2' as usize] = 50;
        self.xord[b'3' as usize] = 51;
        self.xord[b'4' as usize] = 52;
        self.xord[b'5' as usize] = 53;
        self.xord[b'6' as usize] = 54;
        self.xord[b'7' as usize] = 55;
        self.xord[b'8' as usize] = 56;
        self.xord[b'9' as usize] = 57;
        self.xord[b':' as usize] = 58;
        self.xord[b';' as usize] = 59;
        self.xord[b'<' as usize] = 60;
        self.xord[b'=' as usize] = 61;
        self.xord[b'>' as usize] = 62;
        self.xord[b'?' as usize] = 63;
        self.xord[b'@' as usize] = 64;
        self.xord[b'A' as usize] = 65;
        self.xord[b'B' as usize] = 66;
        self.xord[b'C' as usize] = 67;
        self.xord[b'D' as usize] = 68;
        self.xord[b'E' as usize] = 69;
        self.xord[b'F' as usize] = 70;
        self.xord[b'G' as usize] = 71;
        self.xord[b'H' as usize] = 72;
        self.xord[b'I' as usize] = 73;
        self.xord[b'J' as usize] = 74;
        self.xord[b'K' as usize] = 75;
        self.xord[b'L' as usize] = 76;
        self.xord[b'M' as usize] = 77;
        self.xord[b'N' as usize] = 78;
        self.xord[b'O' as usize] = 79;
        self.xord[b'P' as usize] = 80;
        self.xord[b'Q' as usize] = 81;
        self.xord[b'R' as usize] = 82;
        self.xord[b'S' as usize] = 83;
        self.xord[b'T' as usize] = 84;
        self.xord[b'U' as usize] = 85;
        self.xord[b'V' as usize] = 86;
        self.xord[b'W' as usize] = 87;
        self.xord[b'X' as usize] = 88;
        self.xord[b'Y' as usize] = 89;
        self.xord[b'Z' as usize] = 90;
        self.xord[b'[' as usize] = 91;
        self.xord[b'\\' as usize] = 92;
        self.xord[b']' as usize] = 93;
        self.xord[b'^' as usize] = 94;
        self.xord[b'_' as usize] = 95;
        self.xord[b'`' as usize] = 96;
        self.xord[b'a' as usize] = 97;
        self.xord[b'b' as usize] = 98;
        self.xord[b'c' as usize] = 99;
        self.xord[b'd' as usize] = 100;
        self.xord[b'e' as usize] = 101;
        self.xord[b'f' as usize] = 102;
        self.xord[b'g' as usize] = 103;
        self.xord[b'h' as usize] = 104;
        self.xord[b'i' as usize] = 105;
        self.xord[b'j' as usize] = 106;
        self.xord[b'k' as usize] = 107;
        self.xord[b'l' as usize] = 108;
        self.xord[b'm' as usize] = 109;
        self.xord[b'n' as usize] = 110;
        self.xord[b'o' as usize] = 111;
        self.xord[b'p' as usize] = 112;
        self.xord[b'q' as usize] = 113;
        self.xord[b'r' as usize] = 114;
        self.xord[b's' as usize] = 115;
        self.xord[b't' as usize] = 116;
        self.xord[b'u' as usize] = 117;
        self.xord[b'v' as usize] = 118;
        self.xord[b'w' as usize] = 119;
        self.xord[b'x' as usize] = 120;
        self.xord[b'y' as usize] = 121;
        self.xord[b'z' as usize] = 122;
        self.xord[b'{' as usize] = 123;
        self.xord[b'|' as usize] = 124;
        self.xord[b'}' as usize] = 125;
        self.xord[b'~' as usize] = 126;
        self.line = 0;
        self.good_indent = 0;
        self.indent = 0;
        self.level = 0;
        self.limit = 0;
        self.loc = 0;
        self.left_ln = true;
        self.right_ln = true;
        self.input_has_ended = false;
        self.chars_on_line = 0;
        self.start_ptr = 1;
        self.start[0] = 0;
        self.dict_ptr = 0;
        for i1 in 0..=100 {
            h = i1;
            self.nhash[h as usize] = 0;
        }
        for i2 in 0..=71 {
            d = i2;
            self.header_bytes[d as usize] = 0;
        }
        self.header_bytes[8] = 11;
        self.header_bytes[9] = 85;
        self.header_bytes[10] = 78;
        self.header_bytes[11] = 83;
        self.header_bytes[12] = 80;
        self.header_bytes[13] = 69;
        self.header_bytes[14] = 67;
        self.header_bytes[15] = 73;
        self.header_bytes[16] = 70;
        self.header_bytes[17] = 73;
        self.header_bytes[18] = 69;
        self.header_bytes[19] = 68;
        for i3 in FAMILY_LOC..=59 {
            d = i3;
            self.header_bytes[d as usize] = self.header_bytes[(d - 40) as usize]
                as i32 as u8;
        }
        self.design_size = 10485760;
        self.design_units = 1048576;
        self.seven_bit_safe_flag = false;
        self.header_ptr = 72;
        self.nl = 0;
        self.min_nl = 0;
        self.nk = 0;
        self.ne = 0;
        self.np = 0;
        self.check_sum_specified = false;
        self.bchar = 256;
        self.set_bchar_label(32767);
        for i4 in 0..=255 {
            c = i4;
            self.char_wd[c as usize] = 0;
            self.char_ht[c as usize] = 0;
            self.char_dp[c as usize] = 0;
            self.char_ic[c as usize] = 0;
            self.char_tag[c as usize] = NO_TAG as u8;
            self.char_remainder[c as usize] = 0;
        }
        self.memory[0] = 2147483647;
        self.memory[1] = 0;
        self.link[1] = 0;
        self.memory[2] = 0;
        self.link[2] = 0;
        self.memory[3] = 0;
        self.link[3] = 0;
        self.memory[4] = 0;
        self.link[4] = 0;
        self.mem_ptr = ITALIC;
        self.hash_ptr = 0;
        self.y_lig_cycle = 256;
        for i5 in 0..=HASH_SIZE {
            k = i5;
            self.hash[k as usize] = 0;
        }
    }
}
