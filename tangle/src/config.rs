//! The sizes of TANGLE's arrays.
//!
//! Methods of [`Tangle`]:
//!
//! - [`initialize`](crate::Tangle::initialize): The program begins with a fairly normal header, made up of pieces that will mostly be filled in later.
//!
//! # Introduction
//!
//! Part 1 of the book, §1 to §10.
//!
//! ## §1
//!
//! This program converts a `WEB` file to a Pascal file. It was written
//! by D. E. Knuth in September, 1981; a somewhat similar SAIL program had
//! been developed in March, 1979. Since this program describes itself, a
//! bootstrapping process involving hand-translation had to be used to get started.
//!
//! For large `WEB` files one should have a large memory, since `TANGLE` keeps
//! all the Pascal text in memory (in an abbreviated form). The program uses
//! a few features of the local Pascal compiler that may need to be changed in
//! other installations:
//!
//! ~~~text
//! \yskip\item{1)} Case statements have a default.
//! \item{2)} Input-output routines may need to be adapted for use with a particular
//! character set and/or for printing messages on the user's terminal.
//! ~~~
//!
//! These features are also present in the Pascal version of TeX, where they
//! are used in a similar (but more complex) way. System-dependent portions
//! of `TANGLE` can be identified by looking at the entries for ‘system
//! dependencies’ in the index below.
//!
//! The “banner line” defined here should be changed whenever `TANGLE`
//! is modified.
//!
//! ## §3
//!
//! Some of this code is optional for use when debugging only;
//! such material is enclosed between the delimiters `debug` and `gubed`.
//! Other parts, delimited by `stat` and `tats`, are optionally included if
//! statistics about `TANGLE`’s memory usage are desired.
//!
//! ## §4
//!
//! The Pascal compiler used to develop this system has “compiler
//! directives” that can appear in comments whose first character is a dollar sign.
//! In production versions of `TANGLE` these directives tell the compiler that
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
//! and `endcases` should be changed to agree with local conventions. (Of
//! course, if no default mechanism is available, the `case` statements of
//! this program must be extended by listing all remaining cases. The author
//! would have taken the trouble to modify `TANGLE` so that such extensions
//! were done automatically, if he had not wanted to encourage Pascal compiler writers to make this important change in Pascal, where it belongs.)
//!
//! ## §8
//!
//! The following parameters are set big enough to handle TeX, so they
//! should be sufficient for most applications of `TANGLE`.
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
//! [`exit`]: crate::errors::Exit
//! [`fatal_message`]: crate::config::FATAL_MESSAGE
//! [`harmless_message`]: crate::config::HARMLESS_MESSAGE
//! [`history`]: field@crate::errors::ErrorState::history
//! [`spotless`]: crate::config::SPOTLESS

use crate::Tangle;
use crate::chars::{FIRST_TEXT_CHAR, LAST_TEXT_CHAR};
use crate::names::{NamePointer, ZZ};
use pascal_rt::code;

/// Maximum length of input line.
///
/// §8
pub const BUF_SIZE: i32 = 100;

/// `1/ww` times the number of bytes in identifiers, strings, and module names; must be less than 65536.
///
/// §8
pub const MAX_BYTES: i32 = 45000;

/// `1/zz` times the number of bytes in compressed Pascal code; must be less than 65536.
///
/// §8
pub const MAX_TOKS: i32 = 65000;

/// Number of identifiers, strings, module names; must be less than 10240.
///
/// §8
pub const MAX_NAMES: i32 = 4000;

/// Number of replacement texts, must be less than 10240.
///
/// §8
pub const MAX_TEXTS: i32 = 2000;

/// Should be prime.
///
/// §8
pub const HASH_SIZE: i32 = 353;

/// Module names shouldn’t be longer than this.
///
/// §8
pub const LONGEST_NAME: i32 = 400;

/// Lines of Pascal output have at most this many characters.
///
/// §8
pub const LINE_LENGTH: i32 = 72;

/// Length of output buffer, should be twice [`line_length`].
///
/// §8
///
/// [`line_length`]: crate::config::LINE_LENGTH
pub const OUT_BUF_SIZE: i32 = 144;

/// Number of simultaneous levels of macro expansion.
///
/// §8
pub const STACK_SIZE: i32 = 50;

/// Long identifiers are chopped to this length, which must not exceed [`line_length`].
///
/// §8
///
/// [`line_length`]: crate::config::LINE_LENGTH
pub const MAX_ID_LENGTH: i32 = 12;

/// Identifiers must be unique if chopped to this length.
///
/// §8
pub const UNAMBIG_LENGTH: i32 = 7;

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

/// # The sizes of TANGLE's arrays
///
/// See [`config`](crate::config).
impl Tangle {
    /// The program begins with a fairly normal header, made up of pieces that
    /// will mostly be filled in later. The `WEB` input comes from files [`web_file`]
    /// and [`change_file`], the Pascal output goes to file `Pascal_file`,
    /// and the string pool output goes to file [`pool`].
    ///
    /// If it is necessary to abort the job because of a fatal error, the program
    /// calls the ‘[`jump_out`]’ procedure, which goes to the label `end_of_TANGLE`.
    ///
    /// §2
    ///
    /// [`change_file`]: field@crate::files::Files::change_file
    /// [`jump_out`]: crate::errors::jump_out
    /// [`pool`]: field@crate::files::Files::pool
    /// [`web_file`]: field@crate::files::Files::web_file
    pub fn initialize(&mut self) {
        let mut i: i32 = 0;
        let mut wi: i32 = 0;
        let mut zi: i32 = 0;
        let mut h: i32 = 0;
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
        self.files.pascal_file.rewrite(b"Pascal_file");
        self.files.pool.rewrite(b"pool");
        for i4 in 0..=1 {
            wi = i4;
            self.names.byte_start[wi as usize] = 0;
            self.names.byte_ptr[wi as usize] = 0;
        }
        self.names.byte_start[2] = 0;
        self.names.name_ptr = NamePointer(1);
        self.names.string_ptr = NamePointer(256);
        self.names.pool_check_sum = 271828;
        for i5 in 0..=2 {
            zi = i5;
            self.tokens.tok_start[zi as usize] = 0;
            self.tokens.tok_ptr[zi as usize] = 0;
        }
        self.tokens.tok_start[3] = 0;
        self.tokens.text_ptr = 1;
        self.tokens.z = 1 % ZZ;
        self.names.ilk[0] = 0;
        self.names.equiv[0] = 0;
        for i6 in 0..=HASH_SIZE - 1 {
            h = i6;
            self.identifiers.hash[h as usize] = 0;
            self.identifiers.chop_hash[h as usize] = 0;
        }
        self.tokens.last_unnamed = 0;
        self.tokens.text_link[0] = 0;
        self.lexer.scanning_hex = false;
        self.module_names.mod_text[0] = 32;
    }
}
