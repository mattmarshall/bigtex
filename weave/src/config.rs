//! The sizes of WEAVE's arrays.
//!
//! Methods of [`Weave`]:
//!
//! - [`initialize`](crate::Weave::initialize): The program begins with a fairly normal header, made up of pieces that will mostly be filled in later.
//!
//! # Introduction
//!
//! Part 1 of the book, §1 to §10.
//!
//! ## §1
//!
//! This program converts a `WEB` file to a TeX file. It was written
//! by D. E. Knuth in October, 1981; a somewhat similar SAIL program had
//! been developed in March, 1979, although the earlier program used a top-down
//! parsing method that is quite different from the present scheme.
//!
//! The code uses a few features of the local Pascal compiler that may need
//! to be changed in other installations:
//!
//! ~~~text
//! \yskip\item{1)} Case statements have a default.
//! \item{2)} Input-output routines may need to be adapted for use with a particular
//! character set and/or for printing messages on the user's terminal.
//! ~~~
//!
//! These features are also present in the Pascal version of TeX, where they
//! are used in a similar (but more complex) way. System-dependent portions
//! of `WEAVE` can be identified by looking at the entries for ‘system
//! dependencies’ in the index below.
//!
//! The “banner line” defined here should be changed whenever `WEAVE`
//! is modified.
//!
//! ## §3
//!
//! Some of this code is optional for use when debugging only;
//! such material is enclosed between the delimiters `debug` and `gubed`.
//! Other parts, delimited by `stat` and `tats`, are optionally included
//! if statistics about `WEAVE`’s memory usage are desired.
//!
//! ## §4
//!
//! The Pascal compiler used to develop this system has “compiler
//! directives” that can appear in comments whose first character is a dollar sign.
//! In production versions of `WEAVE` these directives tell the compiler that
//! it is safe to avoid range checks and to leave out the extra code it inserts
//! for the Pascal debugger’s benefit, although interrupts will occur if
//! there is arithmetic overflow.
//!
//! ## §5
//!
//! Labels are given symbolic names by the following definitions. We insert
//! the label ‘[`exit`]:’ just before the ‘`end`’ of a
//! procedure in which we have used the ‘`return`’ statement defined below;
//! the label ‘`restart`’ is occasionally used at the very beginning of a
//! procedure; and the label ‘`reswitch`’ is occasionally used just prior to
//! a `case` statement in which some cases change the conditions and we wish to
//! branch to the newly applicable case.
//! Loops that are set up with the `loop` construction defined below are
//! commonly exited by going to ‘`done`’ or to ‘`found`’ or to ‘`not_found`’,
//! and they are sometimes repeated by going to ‘`continue`’.
//!
//! ## §6
//!
//! Here are some macros for common programming idioms.
//!
//! ## §7
//!
//! We assume that `case` statements may include a default case that applies
//! if no matching label is found. Thus, we shall use constructions like
//!
//! ~~~text
//! \vbox{\halign{#\hfil\cr
//! |case x of|\cr
//! 1: $\langle\,$code for $x=1\,\rangle$;\cr
//! 3: $\langle\,$code for $x=3\,\rangle$;\cr
//! |othercases| $\langle\,$code for |x<>1| and |x<>3|$\,\rangle$\cr
//! |endcases|\cr}}
//! ~~~
//!
//! since most Pascal compilers have plugged this hole in the language by
//! incorporating some sort of default mechanism. For example, the compiler
//! used to develop `WEB` and TeX allows ‘`others`:’ as a default label,
//! and other Pascals allow syntaxes like ‘`else`’ or
//! ‘`otherwise`’ or ‘`otherwise`:’, etc. The definitions of `othercases`
//! and `endcases` should be changed to agree with local conventions.
//! (Of course, if no default mechanism is available, the `case` statements of
//! this program must be extended by listing all remaining cases.)
//!
//! ## §8
//!
//! The following parameters are set big enough to handle TeX, so they
//! should be sufficient for most applications of `WEAVE`.
//!
//! ## §9
//!
//! A global variable called [`history`] will contain one of four values
//! at the end of every run: [`spotless`] means that no unusual messages were
//! printed; [`harmless_message`] means that a message of possible interest
//! was printed but no serious errors were detected; [`error_message`] means that
//! at least one error was found; [`fatal_message`] means that the program
//! terminated abnormally. The value of [`history`] does not influence the
//! behavior of the program; it is simply computed for the convenience
//! of systems that might want to use such information.
//!
//! [`error_message`]: crate::config::ERROR_MESSAGE
//! [`exit`]: crate::parser::scraps::Exit
//! [`fatal_message`]: crate::config::FATAL_MESSAGE
//! [`harmless_message`]: crate::config::HARMLESS_MESSAGE
//! [`history`]: field@crate::errors::ErrorState::history
//! [`spotless`]: crate::config::SPOTLESS

use crate::Weave;
use crate::chars::{FIRST_TEXT_CHAR, LAST_TEXT_CHAR};
use crate::names::{NamePointer, TextPointer, XrefNumber};
use pascal_rt::code;

/// `1/ww` times the number of bytes in identifiers, index entries, and module names; must be less than 65536.
///
/// §8
pub const MAX_BYTES: i32 = 65535;

/// Number of identifiers, index entries, and module names; must be less than 10240.
///
/// §8
pub const MAX_NAMES: i32 = 10239;

/// Greater than the total number of modules.
///
/// §8
pub const MAX_MODULES: i32 = 4000;

/// Should be prime.
///
/// §8
pub const HASH_SIZE: i32 = 8501;

/// Maximum length of input line.
///
/// §8
pub const BUF_SIZE: i32 = 1000;

/// Module names shouldn’t be longer than this.
///
/// §8
pub const LONGEST_NAME: i32 = 10000;

/// `buf_size+longest_name`.
///
/// §8
pub const LONG_BUF_SIZE: i32 = 11000;

/// Lines of TeX output have at most this many characters, should be less than 256.
///
/// §8
pub const LINE_LENGTH: i32 = 80;

/// Number of cross references; must be less than 65536.
///
/// §8
pub const MAX_REFS: i32 = 65535;

/// Number of symbols in Pascal texts being parsed; must be less than 65536.
///
/// §8
pub const MAX_TOKS: i32 = 65535;

/// Number of phrases in Pascal texts being parsed; must be less than 10240.
///
/// §8
pub const MAX_TEXTS: i32 = 10239;

/// Number of tokens in Pascal texts being parsed.
///
/// §8
pub const MAX_SCRAPS: i32 = 10000;

/// Number of simultaneous output levels.
///
/// §8
pub const STACK_SIZE: i32 = 2000;

/// [`history`] value when an error was noted.
///
/// §9
///
/// [`history`]: field@crate::errors::ErrorState::history
pub const ERROR_MESSAGE: History = History(2);

/// [`history`] value when we had to stop prematurely.
///
/// §9
///
/// [`history`]: field@crate::errors::ErrorState::history
pub const FATAL_MESSAGE: History = History(3);

/// [`history`] value when non-serious info was printed.
///
/// §9
///
/// [`history`]: field@crate::errors::ErrorState::history
pub const HARMLESS_MESSAGE: History = History(1);

/// [`history`] value for normal jobs.
///
/// §9
///
/// [`history`]: field@crate::errors::ErrorState::history
pub const SPOTLESS: History = History(0);

/// How bad was this run?
///
/// §9
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct History(pub i32);

code!(History);

/// # The sizes of WEAVE's arrays
///
/// See [`config`](crate::config).
impl Weave {
    /// The program begins with a fairly normal header, made up of pieces that
    /// will mostly be filled in later. The `WEB` input comes from files [`web_file`]
    /// and [`change_file`], and the TeX output goes to file [`tex_file`].
    ///
    /// If it is necessary to abort the job because of a fatal error, the program
    /// calls the ‘[`jump_out`]’ procedure, which goes to the label `end_of_WEAVE`.
    ///
    /// §2
    ///
    /// [`change_file`]: field@crate::files::Files::change_file
    /// [`jump_out`]: crate::errors::jump_out
    /// [`tex_file`]: field@crate::files::Files::tex_file
    /// [`web_file`]: field@crate::files::Files::web_file
    pub fn initialize(&mut self) {
        let mut i: i32 = 0;
        let mut wi: i32 = 0;
        let mut h: i32 = 0;
        let mut c: i32 = 0;
        self.errors.history = SPOTLESS;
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
        self.chars.xchr[0] = b' ';
        self.chars.xchr[127] = b' ';
        for i0 in 1..=31 {
            i = i0;
            self.chars.xchr[i as usize] = b' ';
        }
        for i1 in 128..=255 {
            i = i1;
            self.chars.xchr[i as usize] = b' ';
        }
        for i2 in FIRST_TEXT_CHAR..=LAST_TEXT_CHAR {
            i = i2;
            self.chars.xord[(i) as u8 as usize] = 32;
        }
        for i3 in 1..=255 {
            i = i3;
            self.chars.xord[self.chars.xchr[i as usize] as usize] = i as u8;
        }
        self.chars.xord[b' ' as usize] = 32;
        self.files.term_out.rewrite(b"TTY:");
        self.files.tex_file.rewrite(b"tex_file");
        for i4 in 0..=1 {
            wi = i4;
            self.names.byte_start[wi as usize] = 0;
            self.names.byte_ptr[wi as usize] = 0;
        }
        self.names.byte_start[2] = 0;
        self.names.name_ptr = NamePointer(1);
        self.names.set_root(NamePointer(0));
        self.names.xref_ptr = XrefNumber(0);
        self.names.xref_switch = 0;
        self.names.mod_xref_switch = 0;
        self.names.set_num(XrefNumber(0), 0);
        self.names.xref[0] = 0;
        self.names.tok_ptr = 1;
        self.names.text_ptr = TextPointer(1);
        self.names.tok_start[0] = 1;
        self.names.tok_start[1] = 1;
        for i5 in 0..=HASH_SIZE - 1 {
            h = i5;
            self.identifiers.hash[h as usize] = 0;
        }
        self.lexer.scanning_hex = false;
        self.module_names.mod_text[0] = 32;
        self.output.out_ptr = 1;
        self.output.out_line = 1;
        self.output.out_buf[1] = 99;
        self.files.tex_file.write_text(b"\\input webma");
        self.output.out_buf[0] = 92;
        self.scraps.scrap_base = 1;
        self.scraps.scrap_ptr = 0;
        self.phase_three.collate[0] = 0;
        self.phase_three.collate[1] = 32;
        for i6 in 1..=31 {
            c = i6;
            self.phase_three.collate[(c + 1) as usize] = c as u8;
        }
        for i7 in 33..=47 {
            c = i7;
            self.phase_three.collate[c as usize] = c as u8;
        }
        for i8 in 58..=64 {
            c = i8;
            self.phase_three.collate[(c - 10) as usize] = c as u8;
        }
        for i9 in 91..=94 {
            c = i9;
            self.phase_three.collate[(c - 36) as usize] = c as u8;
        }
        self.phase_three.collate[59] = 96;
        for i10 in 123..=255 {
            c = i10;
            self.phase_three.collate[(c - 63) as usize] = c as u8;
        }
        self.phase_three.collate[193] = 95;
        for i11 in 97..=122 {
            c = i11;
            self.phase_three.collate[(c + 97) as usize] = c as u8;
        }
        for i12 in 48..=57 {
            c = i12;
            self.phase_three.collate[(c + 172) as usize] = c as u8;
        }
    }
}
