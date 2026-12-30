//! The sizes of METAFONT's arrays, and the check that they agree.
//!
//! Methods of [`Mf`]:
//!
//! - [`initialize`](crate::Mf::initialize): This procedure gets things started properly.
//!
//! # Introduction
//!
//! Part 1 of the book, §1 to §16.
//!
//! ## §1
//!
//! This is METAFONT, a font compiler intended to produce typefaces of high quality.
//! The Pascal program that follows is the definition of METAFONT84, a standard
//! version of METAFONT that is designed to be highly portable so that identical output
//! will be obtainable on a great variety of computers. The conventions
//! of METAFONT84 are the same as those of TeX82.
//!
//! The main purpose of the following program is to explain the algorithms of METAFONT as clearly as possible. As a result, the program will not necessarily be very
//! efficient when a particular Pascal compiler has translated it into a
//! particular machine language. However, the program has been written so that it
//! can be tuned to run efficiently in a wide variety of operating environments
//! by making comparatively few changes. Such flexibility is possible because
//! the documentation that follows is written in the `WEB` language, which is
//! at a higher level than Pascal; the preprocessing step that converts `WEB`
//! to Pascal is able to introduce most of the necessary refinements.
//! Semi-automatic translation to other languages is also feasible, because the
//! program below does not make extensive use of features that are peculiar to
//! Pascal.
//!
//! A large piece of software like METAFONT has inherent complexity that cannot
//! be reduced below a certain level of difficulty, although each individual
//! part is fairly simple by itself. The `WEB` language is intended to make
//! the algorithms as readable as possible, by reflecting the way the
//! individual program pieces fit together and by providing the
//! cross-references that connect different parts. Detailed comments about
//! what is going on, and about why things were done in certain ways, have
//! been liberally sprinkled throughout the program.  These comments explain
//! features of the implementation, but they rarely attempt to explain the
//! METAFONT language itself, since the reader is supposed to be familiar with
//! *The METAFONTbook*.
//!
//! ## §2
//!
//! The present implementation has a long ancestry, beginning in the spring
//! of 1977, when its author wrote a prototype set of subroutines and macros
//! that were used to develop the first Computer Modern fonts.
//! This original proto-METAFONT required the user to recompile a SAIL program
//! whenever any character was changed, because it was not a “language” for
//! font design; the language was SAIL. After several hundred characters
//! had been designed in that way, the author developed an interpretable language
//! called METAFONT, in which it was possible to express the Computer Modern programs
//! less cryptically. A complete METAFONT processor was designed and coded by the
//! author in 1979. This program, written in SAIL, was adapted for use
//! with a variety of typesetting equipment and display terminals by Leo Guibas,
//! Lyle Ramshaw, and David Fuchs.
//! Major improvements to the design of Computer Modern fonts were made in the
//! spring of 1982, after which it became clear that a new language would
//! better express the needs of letterform designers. Therefore an entirely
//! new METAFONT language and system were developed in 1984; the present system
//! retains the name and some of the spirit of METAFONT79, but all of the details
//! have changed.
//!
//! No doubt there still is plenty of room for improvement, but the author
//! is firmly committed to keeping METAFONT84 “frozen” from now on; stability
//! and reliability are to be its main virtues.
//!
//! On the other hand, the `WEB` description can be extended without changing
//! the core of METAFONT84 itself, and the program has been designed so that such
//! extensions are not extremely difficult to make.
//! The `banner` string defined here should be changed whenever METAFONT undergoes any modifications, so that it will be clear which version of
//! METAFONT might be the guilty party when a problem arises.
//!
//! If this program is changed, the resulting system should not be called
//! ‘METAFONT’; the official name ‘METAFONT’ by itself is reserved
//! for software systems that are fully compatible with each other.
//! A special test suite called the “`TRAP` test” is available for
//! helping to determine whether an implementation deserves to be
//! known as ‘METAFONT’ \[cf. Stanford Computer Science report CS1095,
//! January 1986\].
//!
//! ## §3
//!
//! Different Pascals have slightly different conventions, and the present
//! program expresses METAFONT in terms of the Pascal that was
//! available to the author in 1984. Constructions that apply to
//! this particular compiler, which we shall call Pascal-H, should help the
//! reader see how to make an appropriate interface for other systems
//! if necessary. (Pascal-H is Charles Hedrick’s modification of a compiler
//! for the DECsystem-10 that was originally developed at the University of
//! Hamburg; cf. *Software—Practice and Experience 6* (1976),
//! 29–42. The METAFONT program below is intended to be adaptable, without
//! extensive changes, to most other versions of Pascal, so it does not fully
//! use the admirable features of Pascal-H. Indeed, a conscious effort has been
//! made here to avoid using several idiosyncratic features of standard
//! Pascal itself, so that most of the code can be translated mechanically
//! into other high-level languages. For example, the ‘`with`’ and ‘`new`’
//! features are not used, nor are pointer types, set types, or enumerated
//! scalar types; there are no ‘`var`’ parameters, except in the case of files
//! or in the system-dependent [`paint_row`] procedure;
//! there are no tag fields on variant records; there are no `real` variables;
//! no procedures are declared local to other procedures.)
//!
//! The portions of this program that involve system-dependent code, where
//! changes might be necessary because of differences between Pascal compilers
//! and/or differences between
//! operating systems, can be identified by looking at the sections whose
//! numbers are listed under ‘system dependencies’ in the index. Furthermore,
//! the index entries for ‘dirty Pascal’ list all places where the restrictions
//! of Pascal have not been followed perfectly, for one reason or another.
//!
//! ## §5
//!
//! The overall METAFONT program begins with the heading just shown, after which
//! comes a bunch of procedure declarations and function declarations.
//! Finally we will get to the main program, which begins with the
//! comment ‘`start_here`’. If you want to skip down to the
//! main program now, you can look up ‘`start_here`’ in the index.
//! But the author suggests that the best way to understand this program
//! is to follow pretty much the order of METAFONT’s components as they appear in the
//! `WEB` description you are now reading, since the present ordering is
//! intended to combine the advantages of the “bottom up” and “top down”
//! approaches to the problem of understanding a somewhat complicated system.
//!
//! ## §6
//!
//! Three labels must be declared in the main program, so we give them
//! symbolic names.
//!
//! ## §7
//!
//! Some of the code below is intended to be used only when diagnosing the
//! strange behavior that sometimes occurs when METAFONT is being installed or
//! when system wizards are fooling around with METAFONT without quite knowing
//! what they are doing. Such code will not normally be compiled; it is
//! delimited by the codewords ‘`debug…gubed`’, with apologies
//! to people who wish to preserve the purity of English.
//!
//! Similarly, there is some conditional code delimited by
//! ‘`stat…tats`’ that is intended for use when statistics are to be
//! kept about METAFONT’s memory usage.  The `stat` `…` `tats` code also
//! implements special diagnostic information that is printed when
//! `tracingedges>1`.
//!
//! ## §8
//!
//! This program has two important variations: (1) There is a long and slow
//! version called `INIMF`, which does the extra calculations needed to
//! initialize METAFONT’s internal tables; and (2) there is a shorter and faster
//! production version, which cuts the initialization to a bare minimum.
//! Parts of the program that are needed in (1) but not in (2) are delimited by
//! the codewords ‘`init…tini`’.
//!
//! ## §9
//!
//! If the first character of a Pascal comment is a dollar sign,
//! Pascal-H treats the comment as a list of “compiler directives” that will
//! affect the translation of this program into machine language.  The
//! directives shown below specify full checking and inclusion of the Pascal debugger when METAFONT is being debugged, but they cause range checking and other
//! redundant code to be eliminated when the production system is being generated.
//! Arithmetic overflow will be detected in all cases.
//!
//! ## §10
//!
//! This METAFONT implementation conforms to the rules of the *Pascal User
//! Manual* published by Jensen and Wirth in 1975, except where system-dependent
//! code is necessary to make a useful system program, and except in another
//! respect where such conformity would unnecessarily obscure the meaning
//! and clutter up the code: We assume that `case` statements may include a
//! default case that applies if no matching label is found. Thus, we shall use
//! constructions like
//!
//! ~~~text
//! \vbox{\halign{\ignorespaces#\hfil\cr
//! |case x of|\cr
//! 1: $\langle\,$code for $x=1\,\rangle$;\cr
//! 3: $\langle\,$code for $x=3\,\rangle$;\cr
//! |othercases| $\langle\,$code for |x<>1| and |x<>3|$\,\rangle$\cr
//! |endcases|\cr}}
//! ~~~
//!
//! since most Pascal compilers have plugged this hole in the language by
//! incorporating some sort of default mechanism. For example, the Pascal-H compiler allows ‘`others`:’ as a default label, and other Pascals allow
//! syntaxes like ‘`else`’ or ‘`otherwise`’ or ‘`otherwise`:’, etc. The
//! definitions of `othercases` and `endcases` should be changed to agree with
//! local conventions.  Note that no semicolon appears before `endcases` in
//! this program, so the definition of `endcases` should include a semicolon
//! if the compiler wants one. (Of course, if no default mechanism is
//! available, the `case` statements of METAFONT will have to be laboriously
//! extended by listing all remaining cases. People who are stuck with such
//! Pascals have, in fact, done this, successfully but not happily!)
//!
//! ## §11
//!
//! The following parameters can be changed at compile time to extend or
//! reduce METAFONT’s capacity. They may have different values in `INIMF` and
//! in production versions of METAFONT.
//!
//! ## §12
//!
//! Like the preceding parameters, the following quantities can be changed
//! at compile time to extend or reduce METAFONT’s capacity. But if they are changed,
//! it is necessary to rerun the initialization program `INIMF`
//! to generate new tables for the production METAFONT program.
//! One can’t simply make helter-skelter changes to the following constants,
//! since certain rather complex initialization
//! numbers are computed from them. They are defined here using
//! `WEB` macros, instead of being put into Pascal’s `const` list, in order to
//! emphasize this distinction.
//!
//! ## §13
//!
//! In case somebody has inadvertently made bad settings of the “constants,”
//! METAFONT checks them using a global variable called [`bad`].
//!
//! This is the first of many sections of METAFONT where global variables are
//! defined.
//!
//! ## §14
//!
//! Later on we will say ‘`if mem_max>=max_halfword then bad:=10`’,
//! or something similar. (We can’t do that until `max_halfword` has been defined.)
//!
//! ## §15
//!
//! Labels are given symbolic names by the following definitions, so that
//! occasional `goto` statements will be meaningful. We insert the label
//! ‘[`exit`]’ just before the ‘`end`’ of a procedure in
//! which we have used the ‘`return`’ statement defined below; the label
//! ‘`restart`’ is occasionally used at the very beginning of a procedure; and
//! the label ‘`reswitch`’ is occasionally used just prior to a `case`
//! statement in which some cases change the conditions and we wish to branch
//! to the newly applicable case.  Loops that are set up with the `loop`
//! construction defined below are commonly exited by going to ‘`done`’ or to
//! ‘`found`’ or to ‘`not_found`’, and they are sometimes repeated by going to
//! ‘`continue`’.  If two or more parts of a subroutine start differently but
//! end up the same, the shared code may be gathered together at
//! ‘`common_ending`’.
//!
//! Incidentally, this program never declares a label that isn’t actually used,
//! because some fussy Pascal compilers will complain about redundant labels.
//!
//! ## §16
//!
//! Here are some macros for common programming idioms.
//!
//! [`bad`]: field@crate::errors::ErrorState::bad
//! [`exit`]: crate::errors::Exit
//! [`paint_row`]: crate::print::Printer::paint_row

use crate::Mf;
use crate::strings::chars::{FIRST_TEXT_CHAR, LAST_TEXT_CHAR};
use crate::arith::Scaled;
use crate::arith::functions::{
    EIGHTH_OCTANT, FIFTH_OCTANT, FIRST_OCTANT, FOURTH_OCTANT, SECOND_OCTANT, SEVENTH_OCTANT,
    SIXTH_OCTANT, THIRD_OCTANT,
};
use crate::errors::ERROR_STOP_MODE;
use crate::memory::Pointer;
use crate::memory::tokens::NameType;
use crate::symbols::commands::{
    DIGIT_CLASS, INVALID_CLASS, LEFT_BRACKET_CLASS, LETTER_CLASS, MAX_GIVEN_INTERNAL, PERCENT_CLASS,
    PERIOD_CLASS, RIGHT_BRACKET_CLASS, RIGHT_PAREN_CLASS, SPACE_CLASS, STRING_CLASS, TAG_TOKEN,
};
use crate::variables::{PAIR_NODE_SIZE, TRANSFORM_NODE_SIZE};
use crate::input::lexer::{CurCmd, NORMAL};
use crate::output::GfIndex;
use crate::output::metrics::NO_TAG;
use pascal_rt::set_text;

/// Greatest index in METAFONT’s internal [`mem`] array; must be strictly less than `max_halfword`; must be equal to `mem_top` in `INIMF`, otherwise `>=mem_top`.
///
/// §11
///
/// [`mem`]: field@crate::memory::Memory::mem
pub const MEM_MAX: i32 = 30000;

/// Maximum number of internal quantities.
///
/// §11
pub const MAX_INTERNAL: i32 = 100;

/// Maximum number of characters simultaneously present in current lines of open files; must not exceed `max_halfword`.
///
/// §11
pub const BUF_SIZE: i32 = 500;

/// Width of context lines on terminal error messages.
///
/// §11
pub const ERROR_LINE: i32 = 72;

/// Width of first lines of contexts in terminal error messages; should be between 30 and `error_line-15`.
///
/// §11
pub const HALF_ERROR_LINE: i32 = 42;

/// Width of longest text lines output; should be at least 60.
///
/// §11
pub const MAX_PRINT_LINE: i32 = 79;

/// Number of pixels in each row of screen display.
///
/// §11
pub const SCREEN_WIDTH: Scaled = Scaled(768);

/// Number of pixels in each column of screen display.
///
/// §11
pub const SCREEN_DEPTH: Scaled = Scaled(1024);

/// Maximum number of simultaneous input sources.
///
/// §11
pub const STACK_SIZE: i32 = 30;

/// Maximum number of strings; must not exceed `max_halfword`.
///
/// §11
pub const MAX_STRINGS: i32 = 2000;

/// The minimum number of characters that should be available for the user’s identifier names and strings, after METAFONT’s own error messages are stored.
///
/// §11
pub const STRING_VACANCIES: i32 = 8000;

/// Maximum number of characters in strings, including all error messages and help texts, and the names of all identifiers; must exceed [`string_vacancies`] by the total length of METAFONT’s own strings, which is currently about 22000.
///
/// §11
///
/// [`string_vacancies`]: crate::config::STRING_VACANCIES
pub const POOL_SIZE: i32 = 32000;

/// Space for storing moves in a single octant.
///
/// §11
pub const MOVE_SIZE: i32 = 5000;

/// Number of autorounded points per cycle.
///
/// §11
pub const MAX_WIGGLE: i32 = 300;

/// Size of the output buffer, must be a multiple of 8.
///
/// §11
pub const GF_BUF_SIZE: i32 = 800;

/// File names shouldn’t be longer than this.
///
/// §11
pub const FILE_NAME_SIZE: i32 = 40;

/// String of length [`file_name_size`]; tells where the string pool appears.
///
/// §11
///
/// [`file_name_size`]: crate::config::FILE_NAME_SIZE
pub const POOL_NAME: [u8; 40] = *b"MFbases:MF.POOL                         ";

/// Maximum number of knots between breakpoints of a path.
///
/// §11
pub const PATH_SIZE: i32 = 300;

/// Size of stack for bisection algorithms; should probably be left at this value.
///
/// §11
pub const BISTACK_SIZE: i32 = 785;

/// Maximum number of `TFM` header words, times 4.
///
/// §11
pub const HEADER_SIZE: i32 = 100;

/// Maximum number of ligature/kern steps, must be at least 255 and at most 32510.
///
/// §11
pub const LIG_TABLE_SIZE: i32 = 5000;

/// Maximum number of distinct kern amounts.
///
/// §11
pub const MAX_KERNS: i32 = 500;

/// Maximum number of `fontdimen` parameters.
///
/// §11
pub const MAX_FONT_DIMEN: i32 = 50;

/// A prime number equal to about 85% of [`hash_size`].
///
/// §12
///
/// [`hash_size`]: crate::config::HASH_SIZE
pub const HASH_PRIME: i32 = 1777;

/// Maximum number of symbolic tokens, must be less than `max_halfword-3*param_size`.
///
/// §12
pub const HASH_SIZE: i32 = 2100;

/// Maximum number of input files and error insertions that can be going on simultaneously.
///
/// §12
pub const MAX_IN_OPEN: i32 = 6;

/// Smallest index in the [`mem`] array, must not be less than `min_halfword`.
///
/// §12
///
/// [`mem`]: field@crate::memory::Memory::mem
pub const MEM_MIN: i32 = 0;

/// Maximum number of simultaneous macro parameters.
///
/// §12
pub const PARAM_SIZE: i32 = 150;

/// # The sizes of METAFONT's arrays, and the check that they agree
///
/// See [`config`](crate::config).
impl Mf {
    /// This procedure gets things started properly.
    ///
    /// ~~~text
    /// The program begins with a normal \PASCAL\ program heading, whose
    /// components will be filled in later, using the conventions of \.{WEB}.
    /// For example, the portion of the program called `\X\glob:Global
    /// variables\X' below will be replaced by a sequence of variable declarations
    /// that starts in $\section\glob$ of this documentation. In this way, we are able
    /// to define each individual global variable when we are prepared to
    /// understand what it means; we do not have to define all of the globals at
    /// once.  Cross references in $\section\glob$, where it says ``See also
    /// sections \gglob, \dots,'' also make it possible to look at the set of
    /// all global variables, if desired.  Similar remarks apply to the other
    /// portions of the program heading.
    /// ~~~
    ///
    /// Actually the heading shown here is not quite normal: The `program` line
    /// does not mention any [`output`] file, because Pascal-H would ask the METAFONT user
    /// to specify a file name if [`output`] were specified here.
    ///
    /// §4
    ///
    /// [`output`]: field@crate::input::names::FileNames::output
    pub fn initialize(&mut self) {
        let mut i: i32 = 0;
        let mut k: i32 = 0;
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
        for i0 in 0..=31 {
            i = i0;
            self.chars.xchr[i as usize] = b' ';
        }
        for i1 in 127..=255 {
            i = i1;
            self.chars.xchr[i as usize] = b' ';
        }
        for i2 in FIRST_TEXT_CHAR..=LAST_TEXT_CHAR {
            i = i2;
            self.chars.xord[(i) as u8 as usize] = 127;
        }
        for i3 in 128..=255 {
            i = i3;
            self.chars.xord[self.chars.xchr[i as usize] as usize] = i as u8;
        }
        for i4 in 0..=126 {
            i = i4;
            self.chars.xord[self.chars.xchr[i as usize] as usize] = i as u8;
        }
        self.errors.interaction = ERROR_STOP_MODE;
        self.errors.deletions_allowed = true;
        self.errors.error_count = 0;
        self.errors.help_ptr = 0;
        self.errors.use_err_help = false;
        self.errors.err_help = 0;
        self.errors.interrupt = 0;
        self.errors.ok_to_interrupt = true;
        self.arith.arith_error = false;
        self.functions.two_to_the[0] = 1;
        for i5 in 1..=30 {
            k = i5;
            self.functions.two_to_the[k as usize] = 2
                * self.functions.two_to_the[(k - 1) as usize];
        }
        self.functions.spec_log[0] = 93032640;
        self.functions.spec_log[1] = 38612034;
        self.functions.spec_log[2] = 17922280;
        self.functions.spec_log[3] = 8662214;
        self.functions.spec_log[4] = 4261238;
        self.functions.spec_log[5] = 2113709;
        self.functions.spec_log[6] = 1052693;
        self.functions.spec_log[7] = 525315;
        self.functions.spec_log[8] = 262400;
        self.functions.spec_log[9] = 131136;
        self.functions.spec_log[10] = 65552;
        self.functions.spec_log[11] = 32772;
        self.functions.spec_log[12] = 16385;
        for i6 in 14..=27 {
            k = i6;
            self.functions.spec_log[(k - 1) as usize] = self
                .functions
                .two_to_the[(27 - k) as usize];
        }
        self.functions.spec_log[27] = 1;
        self.functions.spec_atan[0] = 27855475;
        self.functions.spec_atan[1] = 14718068;
        self.functions.spec_atan[2] = 7471121;
        self.functions.spec_atan[3] = 3750058;
        self.functions.spec_atan[4] = 1876857;
        self.functions.spec_atan[5] = 938658;
        self.functions.spec_atan[6] = 469357;
        self.functions.spec_atan[7] = 234682;
        self.functions.spec_atan[8] = 117342;
        self.functions.spec_atan[9] = 58671;
        self.functions.spec_atan[10] = 29335;
        self.functions.spec_atan[11] = 14668;
        self.functions.spec_atan[12] = 7334;
        self.functions.spec_atan[13] = 3667;
        self.functions.spec_atan[14] = 1833;
        self.functions.spec_atan[15] = 917;
        self.functions.spec_atan[16] = 458;
        self.functions.spec_atan[17] = 229;
        self.functions.spec_atan[18] = 115;
        self.functions.spec_atan[19] = 57;
        self.functions.spec_atan[20] = 29;
        self.functions.spec_atan[21] = 14;
        self.functions.spec_atan[22] = 7;
        self.functions.spec_atan[23] = 4;
        self.functions.spec_atan[24] = 2;
        self.functions.spec_atan[25] = 1;
        for i7 in 1..=MAX_GIVEN_INTERNAL {
            k = i7;
            self.internals.internal[(k - 1) as usize] = Scaled(0);
        }
        self.internals.int_ptr = MAX_GIVEN_INTERNAL;
        for i8 in 48..=57 {
            k = i8;
            self.internals.char_class[k as usize] = DIGIT_CLASS as u8;
        }
        self.internals.char_class[46] = PERIOD_CLASS as u8;
        self.internals.char_class[32] = SPACE_CLASS as u8;
        self.internals.char_class[37] = PERCENT_CLASS as u8;
        self.internals.char_class[34] = STRING_CLASS as u8;
        self.internals.char_class[44] = 5;
        self.internals.char_class[59] = 6;
        self.internals.char_class[40] = 7;
        self.internals.char_class[41] = RIGHT_PAREN_CLASS as u8;
        for i9 in 65..=90 {
            k = i9;
            self.internals.char_class[k as usize] = LETTER_CLASS as u8;
        }
        for i10 in 97..=122 {
            k = i10;
            self.internals.char_class[k as usize] = LETTER_CLASS as u8;
        }
        self.internals.char_class[95] = LETTER_CLASS as u8;
        self.internals.char_class[60] = 10;
        self.internals.char_class[61] = 10;
        self.internals.char_class[62] = 10;
        self.internals.char_class[58] = 10;
        self.internals.char_class[124] = 10;
        self.internals.char_class[96] = 11;
        self.internals.char_class[39] = 11;
        self.internals.char_class[43] = 12;
        self.internals.char_class[45] = 12;
        self.internals.char_class[47] = 13;
        self.internals.char_class[42] = 13;
        self.internals.char_class[92] = 13;
        self.internals.char_class[33] = 14;
        self.internals.char_class[63] = 14;
        self.internals.char_class[35] = 15;
        self.internals.char_class[38] = 15;
        self.internals.char_class[64] = 15;
        self.internals.char_class[36] = 15;
        self.internals.char_class[94] = 16;
        self.internals.char_class[126] = 16;
        self.internals.char_class[91] = LEFT_BRACKET_CLASS as u8;
        self.internals.char_class[93] = RIGHT_BRACKET_CLASS as u8;
        self.internals.char_class[123] = 19;
        self.internals.char_class[125] = 19;
        for i11 in 0..=31 {
            k = i11;
            self.internals.char_class[k as usize] = INVALID_CLASS as u8;
        }
        for i12 in 127..=255 {
            k = i12;
            self.internals.char_class[k as usize] = INVALID_CLASS as u8;
        }
        self.symbols.set_next(Pointer(1), Pointer(0));
        self.symbols.set_text(Pointer(1), 0);
        self.symbols.set_eq_type(Pointer(1), TAG_TOKEN);
        self.symbols.set_equiv(Pointer(1), Pointer(MEM_MIN));
        for i13 in 2..=2369 {
            k = i13;
            self.symbols.hash[(k - 1) as usize] = self.symbols.hash[0];
            self.symbols.eqtb[(k - 1) as usize] = self.symbols.eqtb[0];
        }
        self.variables.big_node_size[0] = TRANSFORM_NODE_SIZE as u8;
        self.variables.big_node_size[1] = PAIR_NODE_SIZE as u8;
        self.groups.save_ptr = Pointer(MEM_MIN);
        self.octants.octant_dir[0] = 548;
        self.octants.octant_dir[4] = 549;
        self.octants.octant_dir[5] = 550;
        self.octants.octant_dir[1] = 551;
        self.octants.octant_dir[3] = 552;
        self.octants.octant_dir[7] = 553;
        self.octants.octant_dir[6] = 554;
        self.octants.octant_dir[2] = 555;
        self.octants.max_rounding_ptr = 0;
        self.octants.octant_code[0] = FIRST_OCTANT as u8;
        self.octants.octant_code[1] = SECOND_OCTANT as u8;
        self.octants.octant_code[2] = THIRD_OCTANT as u8;
        self.octants.octant_code[3] = FOURTH_OCTANT as u8;
        self.octants.octant_code[4] = FIFTH_OCTANT as u8;
        self.octants.octant_code[5] = SIXTH_OCTANT as u8;
        self.octants.octant_code[6] = SEVENTH_OCTANT as u8;
        self.octants.octant_code[7] = EIGHTH_OCTANT as u8;
        for i14 in 1..=8 {
            k = i14;
            self
                .octants
                .octant_number[(self.octants.octant_code[(k - 1) as usize] as i32 - 1)
                as usize] = k as u8;
        }
        self.octants.rev_turns = false;
        self.fill.x_corr[0] = 0;
        self.fill.y_corr[0] = 0;
        self.fill.xy_corr[0] = 0;
        self.fill.x_corr[4] = 0;
        self.fill.y_corr[4] = 0;
        self.fill.xy_corr[4] = 1;
        self.fill.x_corr[5] = -1 as i16;
        self.fill.y_corr[5] = 1;
        self.fill.xy_corr[5] = 0;
        self.fill.x_corr[1] = 1;
        self.fill.y_corr[1] = 0;
        self.fill.xy_corr[1] = 1;
        self.fill.x_corr[3] = 0;
        self.fill.y_corr[3] = 1;
        self.fill.xy_corr[3] = 1;
        self.fill.x_corr[7] = 0;
        self.fill.y_corr[7] = 1;
        self.fill.xy_corr[7] = 0;
        self.fill.x_corr[6] = 1;
        self.fill.y_corr[6] = 0;
        self.fill.xy_corr[6] = 1;
        self.fill.x_corr[2] = -1 as i16;
        self.fill.y_corr[2] = 1;
        self.fill.xy_corr[2] = 0;
        for i15 in 1..=8 {
            k = i15;
            self.fill.z_corr[(k - 1) as usize] = (self.fill.xy_corr[(k - 1) as usize]
                as i32 - self.fill.x_corr[(k - 1) as usize] as i32) as u8;
        }
        self.display.screen_started = false;
        self.display.screen_ok = false;
        for i16 in 0..=15 {
            k = i16;
            self.display.window_open[k as usize] = false;
            self.display.window_time[k as usize] = 0;
        }
        self.equations.fix_needed = false;
        self.equations.watch_coefs = true;
        self.conditionals.cond_ptr = Pointer(MEM_MIN);
        self.conditionals.if_limit = NORMAL.0;
        self.conditionals.cur_if = NameType(0);
        self.conditionals.if_line = 0;
        self.loops.loop_ptr = Pointer(MEM_MIN);
        set_text(&mut self.files.mf_base_default, b"MFbases:plain.base");
        self.parser.cur_exp = 0;
        self.parser.var_flag = CurCmd(0);
        self.commands.start_sym = Pointer(0);
        self.commands.long_help_seen = false;
        for i17 in 0..=255 {
            k = i17;
            self.metrics.tfm_width[k as usize] = Scaled(0);
            self.metrics.tfm_height[k as usize] = Scaled(0);
            self.metrics.tfm_depth[k as usize] = Scaled(0);
            self.metrics.tfm_ital_corr[k as usize] = Scaled(0);
            self.metrics.char_exists[k as usize] = false;
            self.metrics.char_tag[k as usize] = NO_TAG as u8;
            self.metrics.char_remainder[k as usize] = 0;
            self.metrics.skip_table[k as usize] = LIG_TABLE_SIZE as u16;
        }
        for i18 in 1..=HEADER_SIZE {
            k = i18;
            self.metrics.header_byte[(k - 1) as usize] = -1 as i16;
        }
        self.metrics.bc = 255;
        self.metrics.ec = 0;
        self.metrics.nl = 0;
        self.metrics.nk = 0;
        self.metrics.ne = 0;
        self.metrics.np = 0;
        self.internals.internal[40] = Scaled(-65536);
        self.metrics.bch_label = LIG_TABLE_SIZE;
        self.metrics.label_loc[0] = -1 as i16;
        self.metrics.label_ptr = 0;
        self.gf.gf_prev_ptr = 0;
        self.gf.total_chars = 0;
        self.gf.half_buf = GfIndex(GF_BUF_SIZE / 2);
        self.gf.gf_limit = GfIndex(GF_BUF_SIZE);
        self.gf.gf_ptr = GfIndex(0);
        self.gf.gf_offset = 0;
        self.base.base_ident = 0;
    }
}
