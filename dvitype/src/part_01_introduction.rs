//! Part 1: Introduction
//!
//! # §1
//!
//! The `DVItype` utility program reads binary device-independent (“`DVI`”)
//! files that are produced by document compilers such as TeX, and converts them
//! into symbolic form. This program has two chief purposes: (1) It can be used to
//! determine whether a `DVI` file is valid or invalid, when diagnosing
//! compiler errors; and (2) it serves as an example of a program that reads
//! `DVI` files correctly, for system programmers who are developing
//! `DVI`-related software.
//!
//! Goal number (2) needs perhaps a bit more explanation. Programs for
//! typesetting need to be especially careful about how they do arithmetic; if
//! rounding errors accumulate, margins won’t be straight, vertical rules
//! won’t line up, and so on. But if rounding is done everywhere, even in the
//! midst of words, there will be uneven spacing between the letters, and that
//! looks bad. Human eyes notice differences of a thousandth of an inch in the
//! positioning of lines that are close together; on low resolution devices,
//! where rounding produces effects four times as great as this, the problem
//! is especially critical. Experience has shown that unusual care is needed
//! even on high-resolution equipment; for example, a mistake in the sixth
//! significant hexadecimal place of a constant once led to a difficult-to-find
//! bug in some software for the Alphatype CRS, which has a resolution of 5333
//! pixels per inch (make that 5333.33333333 pixels per inch).  The document
//! compilers that generate `DVI` files make certain assumptions about the
//! arithmetic that will be used by `DVI`-reading software, and if these
//! assumptions are violated the results will be of inferior quality.
//! Therefore the present program is intended as a guide to proper procedure
//! in the critical places where a bit of subtlety is involved.
//!
//! The first `DVItype` program was designed by David Fuchs in 1979, and it
//! went through several versions on different computers as the format of
//! `DVI` files was evolving to its present form. Peter Breitenlohner
//! helped with the latest revisions.
//!
//! The `banner` string defined here should be changed whenever `DVItype`
//! gets modified.
//!
//! # §2
//!
//! This program is written in standard Pascal, except where it is necessary
//! to use extensions; for example, `DVItype` must read files whose names
//! are dynamically specified, and that would be impossible in pure Pascal.
//! All places where nonstandard constructions are used have been listed in
//! the index under “system dependencies.”
//!
//! ~~~text
//! One of the extensions to standard \PASCAL\ that we shall deal with is the
//! ability to move to a random place in a binary file; another is to
//! determine the length of a binary file. Such extensions are not necessary
//! for reading \.{DVI} files, and they are not important for efficiency
//! reasons either---an infrequently used program like \.{DVItype} does not
//! have to be efficient. But they are included there because of \.{DVItype}'s
//! r\^^Dole as a model of a \.{DVI} reading routine, since other \.{DVI}
//! processors ought to be highly efficient. If \.{DVItype} is being used with
//! \PASCAL s for which random file positioning is not efficiently available,
//! the following definition should be changed from |true| to |false|; in such
//! cases, \.{DVItype} will not include the optional feature that reads the
//! postamble first.
//! ~~~
//!
//! Another extension is to use a default `case` as in `TANGLE`, `WEAVE`,
//! etc.
//!
//! # §4
//!
//! If the program has to stop prematurely, it goes to the
//! ‘`final_end`’. Another label, `done`, is used when stopping normally.
//!
//! # §5
//!
//! The following parameters can be changed at compile time to extend or
//! reduce `DVItype`’s capacity.
//!
//! # §6
//!
//! Here are some macros for common programming idioms.
use super::*;
/// Maximum number of distinct fonts per `DVI` file.
///
/// §5
pub const MAX_FONTS: i32 = 100;
/// Maximum number of different characters among all fonts.
///
/// §5
pub const MAX_WIDTHS: i32 = 10000;
/// Bracketed lines of output will be at most this long.
///
/// §5
pub const LINE_LENGTH: i32 = 79;
/// Maximum number of characters input in a single line of input from the terminal.
///
/// §5
pub const TERMINAL_LINE_LENGTH: i32 = 150;
/// `DVI` files shouldn’t `push` beyond this depth.
///
/// §5
pub const STACK_SIZE: i32 = 100;
/// Total length of all font file names.
///
/// §5
pub const NAME_SIZE: i32 = 1000;
/// A file name shouldn’t be longer than this.
///
/// §5
pub const NAME_LENGTH: i32 = 50;
impl Dvitype {
    /// This procedure gets things started properly.
    ///
    /// The binary input comes from `dvi_file`, and the symbolic output is written
    /// on Pascal’s standard `output` file. The term `print` is used instead of
    /// `write` when this program writes on `output`, so that all such output
    /// could easily be redirected if desired.
    ///
    /// §3
    pub fn initialize(&mut self) {
        let mut i: i32 = 0;
        self.output.write_text(b"This is DVItype, Version 3.6");
        self.output.write_ln();
        for i0 in 0..=31 {
            i = i0;
            self.xchr[i as usize] = b'?';
        }
        self.xchr[32] = b' ';
        self.xchr[33] = b'!';
        self.xchr[34] = b'"';
        self.xchr[35] = b'#';
        self.xchr[36] = b'$';
        self.xchr[37] = b'%';
        self.xchr[38] = b'&';
        self.xchr[39] = b'\'';
        self.xchr[40] = b'(';
        self.xchr[41] = b')';
        self.xchr[42] = b'*';
        self.xchr[43] = b'+';
        self.xchr[44] = b',';
        self.xchr[45] = b'-';
        self.xchr[46] = b'.';
        self.xchr[47] = b'/';
        self.xchr[48] = b'0';
        self.xchr[49] = b'1';
        self.xchr[50] = b'2';
        self.xchr[51] = b'3';
        self.xchr[52] = b'4';
        self.xchr[53] = b'5';
        self.xchr[54] = b'6';
        self.xchr[55] = b'7';
        self.xchr[56] = b'8';
        self.xchr[57] = b'9';
        self.xchr[58] = b':';
        self.xchr[59] = b';';
        self.xchr[60] = b'<';
        self.xchr[61] = b'=';
        self.xchr[62] = b'>';
        self.xchr[63] = b'?';
        self.xchr[64] = b'@';
        self.xchr[65] = b'A';
        self.xchr[66] = b'B';
        self.xchr[67] = b'C';
        self.xchr[68] = b'D';
        self.xchr[69] = b'E';
        self.xchr[70] = b'F';
        self.xchr[71] = b'G';
        self.xchr[72] = b'H';
        self.xchr[73] = b'I';
        self.xchr[74] = b'J';
        self.xchr[75] = b'K';
        self.xchr[76] = b'L';
        self.xchr[77] = b'M';
        self.xchr[78] = b'N';
        self.xchr[79] = b'O';
        self.xchr[80] = b'P';
        self.xchr[81] = b'Q';
        self.xchr[82] = b'R';
        self.xchr[83] = b'S';
        self.xchr[84] = b'T';
        self.xchr[85] = b'U';
        self.xchr[86] = b'V';
        self.xchr[87] = b'W';
        self.xchr[88] = b'X';
        self.xchr[89] = b'Y';
        self.xchr[90] = b'Z';
        self.xchr[91] = b'[';
        self.xchr[92] = b'\\';
        self.xchr[93] = b']';
        self.xchr[94] = b'^';
        self.xchr[95] = b'_';
        self.xchr[96] = b'`';
        self.xchr[97] = b'a';
        self.xchr[98] = b'b';
        self.xchr[99] = b'c';
        self.xchr[100] = b'd';
        self.xchr[101] = b'e';
        self.xchr[102] = b'f';
        self.xchr[103] = b'g';
        self.xchr[104] = b'h';
        self.xchr[105] = b'i';
        self.xchr[106] = b'j';
        self.xchr[107] = b'k';
        self.xchr[108] = b'l';
        self.xchr[109] = b'm';
        self.xchr[110] = b'n';
        self.xchr[111] = b'o';
        self.xchr[112] = b'p';
        self.xchr[113] = b'q';
        self.xchr[114] = b'r';
        self.xchr[115] = b's';
        self.xchr[116] = b't';
        self.xchr[117] = b'u';
        self.xchr[118] = b'v';
        self.xchr[119] = b'w';
        self.xchr[120] = b'x';
        self.xchr[121] = b'y';
        self.xchr[122] = b'z';
        self.xchr[123] = b'{';
        self.xchr[124] = b'|';
        self.xchr[125] = b'}';
        self.xchr[126] = b'~';
        for i1 in 127..=255 {
            i = i1;
            self.xchr[i as usize] = b'?';
        }
        for i2 in FIRST_TEXT_CHAR..=LAST_TEXT_CHAR {
            i = i2;
            self.xord[(i) as u8 as usize] = 32;
        }
        for i3 in 32..=126 {
            i = i3;
            self.xord[self.xchr[i as usize] as usize] = i as u8;
        }
        self.nf = 0;
        self.width_ptr = 0;
        self.font_name[0] = 1;
        self.font_space[100] = 0;
        self.font_bc[100] = 1;
        self.font_ec[100] = 0;
        self.out_mode = THE_WORKS;
        self.max_pages = 1000000;
        self.start_vals = 0;
        self.start_there[0] = false;
        self.in_postamble = false;
        set_text(&mut self.default_directory, b"TeXfonts:");
        self.text_ptr = 0;
        self.max_v = 2147483548;
        self.max_h = 2147483548;
        self.max_s = STACK_SIZE + 1;
        self.max_v_so_far = 0;
        self.max_h_so_far = 0;
        self.max_s_so_far = 0;
        self.page_count = 0;
        self.old_backpointer = -1;
        self.started = false;
    }
    /// If the `DVI` file is badly malformed, the whole process must be aborted;
    /// `DVItype` will give up, after issuing an error message about the symptoms
    /// that were noticed.
    ///
    /// Such errors might be discovered inside of subroutines inside of subroutines,
    /// so a procedure called `jump_out` has been introduced. This procedure, which
    /// simply transfers control to the label `final_end` at the end of the program,
    /// contains the only non-local `goto` statement in `DVItype`.
    ///
    /// §7
    pub fn jump_out(&mut self) {
        exit_to(9999);
    }
}
