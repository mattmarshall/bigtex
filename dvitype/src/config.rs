//! The sizes of DVItype's arrays.
//!
//! Methods of [`Dvitype`]:
//!
//! - [`initialize`](crate::Dvitype::initialize): This procedure gets things started properly.
//!
//! # Introduction
//!
//! Part 1 of the book, §1 to §7.
//!
//! ## §1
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
//! ## §2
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
//! ## §4
//!
//! If the program has to stop prematurely, it goes to the
//! ‘`final_end`’. Another label, `done`, is used when stopping normally.
//!
//! ## §5
//!
//! The following parameters can be changed at compile time to extend or
//! reduce `DVItype`’s capacity.
//!
//! ## §6
//!
//! Here are some macros for common programming idioms.

use crate::Dvitype;
use crate::chars::{FIRST_TEXT_CHAR, LAST_TEXT_CHAR};
use crate::options::THE_WORKS;
use pascal_rt::set_text;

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

/// `DVI` files shouldn’t [`push`] beyond this depth.
///
/// §5
///
/// [`push`]: crate::dvi::PUSH
pub const STACK_SIZE: i32 = 100;

/// Total length of all font file names.
///
/// §5
pub const NAME_SIZE: i32 = 1000;

/// A file name shouldn’t be longer than this.
///
/// §5
pub const NAME_LENGTH: i32 = 50;

/// Where the program goes on when a routine leaves all that called it.
pub enum Exit {
    /// At this label of the main program.
    Label(i32),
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
pub fn jump_out() -> Result<(), Exit> {
    Err(Exit::Label(9999))
}

/// # The sizes of DVItype's arrays
///
/// See [`config`](crate::config).
impl Dvitype {
    /// This procedure gets things started properly.
    ///
    /// The binary input comes from [`dvi_file`], and the symbolic output is written
    /// on Pascal’s standard [`output`] file. The term `print` is used instead of
    /// `write` when this program writes on [`output`], so that all such output
    /// could easily be redirected if desired.
    ///
    /// §3
    ///
    /// [`dvi_file`]: field@crate::dvi::read::Files::dvi_file
    /// [`output`]: field@crate::output::TextBuffer::output
    pub fn initialize(&mut self) {
        let mut i: i32 = 0;
        self.text.output.write_text(b"This is DVItype, Version 3.6");
        self.text.output.write_ln();
        for i0 in 0..=31 {
            i = i0;
            self.chars.xchr[i as usize] = b'?';
        }
        self.chars.xchr[32] = b' ';
        self.chars.xchr[33] = b'!';
        self.chars.xchr[34] = b'"';
        self.chars.xchr[35] = b'#';
        self.chars.xchr[36] = b'$';
        self.chars.xchr[37] = b'%';
        self.chars.xchr[38] = b'&';
        self.chars.xchr[39] = b'\'';
        self.chars.xchr[40] = b'(';
        self.chars.xchr[41] = b')';
        self.chars.xchr[42] = b'*';
        self.chars.xchr[43] = b'+';
        self.chars.xchr[44] = b',';
        self.chars.xchr[45] = b'-';
        self.chars.xchr[46] = b'.';
        self.chars.xchr[47] = b'/';
        self.chars.xchr[48] = b'0';
        self.chars.xchr[49] = b'1';
        self.chars.xchr[50] = b'2';
        self.chars.xchr[51] = b'3';
        self.chars.xchr[52] = b'4';
        self.chars.xchr[53] = b'5';
        self.chars.xchr[54] = b'6';
        self.chars.xchr[55] = b'7';
        self.chars.xchr[56] = b'8';
        self.chars.xchr[57] = b'9';
        self.chars.xchr[58] = b':';
        self.chars.xchr[59] = b';';
        self.chars.xchr[60] = b'<';
        self.chars.xchr[61] = b'=';
        self.chars.xchr[62] = b'>';
        self.chars.xchr[63] = b'?';
        self.chars.xchr[64] = b'@';
        self.chars.xchr[65] = b'A';
        self.chars.xchr[66] = b'B';
        self.chars.xchr[67] = b'C';
        self.chars.xchr[68] = b'D';
        self.chars.xchr[69] = b'E';
        self.chars.xchr[70] = b'F';
        self.chars.xchr[71] = b'G';
        self.chars.xchr[72] = b'H';
        self.chars.xchr[73] = b'I';
        self.chars.xchr[74] = b'J';
        self.chars.xchr[75] = b'K';
        self.chars.xchr[76] = b'L';
        self.chars.xchr[77] = b'M';
        self.chars.xchr[78] = b'N';
        self.chars.xchr[79] = b'O';
        self.chars.xchr[80] = b'P';
        self.chars.xchr[81] = b'Q';
        self.chars.xchr[82] = b'R';
        self.chars.xchr[83] = b'S';
        self.chars.xchr[84] = b'T';
        self.chars.xchr[85] = b'U';
        self.chars.xchr[86] = b'V';
        self.chars.xchr[87] = b'W';
        self.chars.xchr[88] = b'X';
        self.chars.xchr[89] = b'Y';
        self.chars.xchr[90] = b'Z';
        self.chars.xchr[91] = b'[';
        self.chars.xchr[92] = b'\\';
        self.chars.xchr[93] = b']';
        self.chars.xchr[94] = b'^';
        self.chars.xchr[95] = b'_';
        self.chars.xchr[96] = b'`';
        self.chars.xchr[97] = b'a';
        self.chars.xchr[98] = b'b';
        self.chars.xchr[99] = b'c';
        self.chars.xchr[100] = b'd';
        self.chars.xchr[101] = b'e';
        self.chars.xchr[102] = b'f';
        self.chars.xchr[103] = b'g';
        self.chars.xchr[104] = b'h';
        self.chars.xchr[105] = b'i';
        self.chars.xchr[106] = b'j';
        self.chars.xchr[107] = b'k';
        self.chars.xchr[108] = b'l';
        self.chars.xchr[109] = b'm';
        self.chars.xchr[110] = b'n';
        self.chars.xchr[111] = b'o';
        self.chars.xchr[112] = b'p';
        self.chars.xchr[113] = b'q';
        self.chars.xchr[114] = b'r';
        self.chars.xchr[115] = b's';
        self.chars.xchr[116] = b't';
        self.chars.xchr[117] = b'u';
        self.chars.xchr[118] = b'v';
        self.chars.xchr[119] = b'w';
        self.chars.xchr[120] = b'x';
        self.chars.xchr[121] = b'y';
        self.chars.xchr[122] = b'z';
        self.chars.xchr[123] = b'{';
        self.chars.xchr[124] = b'|';
        self.chars.xchr[125] = b'}';
        self.chars.xchr[126] = b'~';
        for i1 in 127..=255 {
            i = i1;
            self.chars.xchr[i as usize] = b'?';
        }
        for i2 in FIRST_TEXT_CHAR..=LAST_TEXT_CHAR {
            i = i2;
            self.chars.xord[(i) as u8 as usize] = 32;
        }
        for i3 in 32..=126 {
            i = i3;
            self.chars.xord[self.chars.xchr[i as usize] as usize] = i as u8;
        }
        self.fonts.nf = 0;
        self.fonts.width_ptr = 0;
        self.fonts.font_name[0] = 1;
        self.fonts.font_space[100] = 0;
        self.fonts.font_bc[100] = 1;
        self.fonts.font_ec[100] = 0;
        self.options.out_mode = THE_WORKS;
        self.options.max_pages = 1000000;
        self.options.start_vals = 0;
        self.options.start_there[0] = false;
        self.definitions.in_postamble = false;
        set_text(&mut self.definitions.default_directory, b"TeXfonts:");
        self.text.text_ptr = 0;
        self.symbolic.max_v = 2147483548;
        self.symbolic.max_h = 2147483548;
        self.symbolic.max_s = STACK_SIZE + 1;
        self.symbolic.max_v_so_far = 0;
        self.symbolic.max_h_so_far = 0;
        self.symbolic.max_s_so_far = 0;
        self.symbolic.page_count = 0;
        self.pages.old_backpointer = -1;
        self.pages.started = false;
    }
}
