//! Part 1: Introduction
//!
//! # §1
//!
//! This is e-TeX, a program derived from and extending the capabilities of
//! TeX, a document compiler intended to produce typesetting of high
//! quality.
//! The Pascal program that follows is the definition of TeX82, a standard
//! version of TeX that is designed to be highly portable so that identical output
//! will be obtainable on a great variety of computers.
//!
//! The main purpose of the following program is to explain the algorithms of TeX as clearly as possible. As a result, the program will not necessarily be very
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
//! A large piece of software like TeX has inherent complexity that cannot
//! be reduced below a certain level of difficulty, although each individual
//! part is fairly simple by itself. The `WEB` language is intended to make
//! the algorithms as readable as possible, by reflecting the way the
//! individual program pieces fit together and by providing the
//! cross-references that connect different parts. Detailed comments about
//! what is going on, and about why things were done in certain ways, have
//! been liberally sprinkled throughout the program.  These comments explain
//! features of the implementation, but they rarely attempt to explain the
//! TeX language itself, since the reader is supposed to be familiar with
//! *The TeXbook*.
//!
//! # §2
//!
//! The present implementation has a long ancestry, beginning in the summer
//! of 1977, when Michael F. Plass and Frank M. Liang designed and coded
//! a prototype
//! based on some specifications that the author had made in May of that year.
//! This original protoTeX included macro definitions and elementary
//! manipulations on boxes and glue, but it did not have line-breaking,
//! page-breaking, mathematical formulas, alignment routines, error recovery,
//! or the present semantic nest; furthermore,
//! it used character lists instead of token lists, so that a control sequence
//! like `\halign` was represented by a list of seven characters. A
//! complete version of TeX was designed and coded by the author in late
//! 1977 and early 1978; that program, like its prototype, was written in the
//! SAIL language, for which an excellent debugging system was
//! available. Preliminary plans to convert the SAIL code into a form
//! somewhat like the present “web” were developed by Luis Trabb Pardo and
//! the author at the beginning of 1979, and a complete implementation was
//! created by Ignacio A. Zabala in 1979 and 1980. The TeX82 program, which
//! was written by the author during the latter part of 1981 and the early
//! part of 1982, also incorporates ideas from the 1979 implementation of
//! TeX in MESA that was written by Leonidas Guibas, Robert Sedgewick,
//! and Douglas Wyatt at the Xerox Palo Alto Research Center.  Several hundred
//! refinements were introduced into TeX82 based on the experiences gained with
//! the original implementations, so that essentially every part of the system
//! has been substantially improved. After the appearance of “Version 0” in
//! September 1982, this program benefited greatly from the comments of
//! many other people, notably David R. Fuchs and Howard W. Trickey.
//! A final revision in September 1989 extended the input character set to
//! eight-bit codes and introduced the ability to hyphenate words from
//! different languages, based on some ideas of Michael J. Ferguson.
//!
//! No doubt there still is plenty of room for improvement, but the author
//! is firmly committed to keeping TeX82 “frozen” from now on; stability
//! and reliability are to be its main virtues.
//!
//! On the other hand, the `WEB` description can be extended without changing
//! the core of TeX82 itself, and the program has been designed so that such
//! extensions are not extremely difficult to make.
//! The `banner` string defined here should be changed whenever TeX undergoes any modifications, so that it will be clear which version of
//! TeX might be the guilty party when a problem arises.
//!
//! This program contains code for various features extending TeX,
//! therefore this program is called ‘e-TeX’ and not
//! ‘TeX’; the official name ‘TeX’ by itself is reserved
//! for software systems that are fully compatible with each other.
//! A special test suite called the “`TRIP` test” is available for
//! helping to determine whether a particular implementation deserves to be
//! known as ‘TeX’ \[cf. Stanford Computer Science report CS1027,
//! November 1984\].
//!
//! A similar test suite called the “`e-TRIP` test” is available for
//! helping to determine whether a particular implementation deserves to be
//! known as ‘e-TeX’.
//!
//! # §3
//!
//! Different Pascals have slightly different conventions, and the present
//! program expresses TeX in terms of the Pascal that was
//! available to the author in 1982. Constructions that apply to
//! this particular compiler, which we shall call Pascal-H, should help the
//! reader see how to make an appropriate interface for other systems
//! if necessary. (Pascal-H is Charles Hedrick’s modification of a compiler
//! for the DECsystem-10 that was originally developed at the University of
//! Hamburg; cf. *Software—Practice and Experience 6* (1976),
//! 29–42. The TeX program below is intended to be adaptable, without
//! extensive changes, to most other versions of Pascal, so it does not fully
//! use the admirable features of Pascal-H. Indeed, a conscious effort has been
//! made here to avoid using several idiosyncratic features of standard
//! Pascal itself, so that most of the code can be translated mechanically
//! into other high-level languages. For example, the ‘`with`’ and ‘`new`’
//! features are not used, nor are pointer types, set types, or enumerated
//! scalar types; there are no ‘`var`’ parameters, except in the case of files
//! — e-TeX, however, does use ‘`var`’ parameters for the `reverse` function;
//! there are no tag fields on variant records; there are no assignments
//! `real:=integer`; no procedures are declared local to other procedures.)
//!
//! The portions of this program that involve system-dependent code, where
//! changes might be necessary because of differences between Pascal compilers
//! and/or differences between
//! operating systems, can be identified by looking at the sections whose
//! numbers are listed under ‘system dependencies’ in the index. Furthermore,
//! the index entries for ‘dirty Pascal’ list all places where the restrictions
//! of Pascal have not been followed perfectly, for one reason or another.
//!
//! Incidentally, Pascal’s standard `round` function can be problematical,
//! because it disagrees with the IEEE floating-point standard.
//! Many implementors have
//! therefore chosen to substitute their own home-grown rounding procedure.
//!
//! # §5
//!
//! The overall TeX program begins with the heading just shown, after which
//! comes a bunch of procedure declarations and function declarations.
//! Finally we will get to the main program, which begins with the
//! comment ‘`start_here`’. If you want to skip down to the
//! main program now, you can look up ‘`start_here`’ in the index.
//! But the author suggests that the best way to understand this program
//! is to follow pretty much the order of TeX’s components as they appear in the
//! `WEB` description you are now reading, since the present ordering is
//! intended to combine the advantages of the “bottom up” and “top down”
//! approaches to the problem of understanding a somewhat complicated system.
//!
//! # §6
//!
//! Three labels must be declared in the main program, so we give them
//! symbolic names.
//!
//! # §7
//!
//! Some of the code below is intended to be used only when diagnosing the
//! strange behavior that sometimes occurs when TeX is being installed or
//! when system wizards are fooling around with TeX without quite knowing
//! what they are doing. Such code will not normally be compiled; it is
//! delimited by the codewords ‘`debug…gubed`’, with apologies
//! to people who wish to preserve the purity of English.
//!
//! Similarly, there is some conditional code delimited by
//! ‘`stat…tats`’ that is intended for use when statistics are to be
//! kept about TeX’s memory usage.  The `stat` `…` `tats` code also
//! implements diagnostic information for `\tracingparagraphs`,
//! `\tracingpages`, and `\tracingrestores`.
//!
//! # §8
//!
//! This program has two important variations: (1) There is a long and slow
//! version called `INITEX`, which does the extra calculations needed to
//! initialize TeX’s internal tables; and (2) there is a shorter and faster
//! production version, which cuts the initialization to a bare minimum.
//! Parts of the program that are needed in (1) but not in (2) are delimited by
//! the codewords ‘`init…tini`’.
//!
//! # §9
//!
//! If the first character of a Pascal comment is a dollar sign,
//! Pascal-H treats the comment as a list of “compiler directives” that will
//! affect the translation of this program into machine language.  The
//! directives shown below specify full checking and inclusion of the Pascal debugger when TeX is being debugged, but they cause range checking and other
//! redundant code to be eliminated when the production system is being generated.
//! Arithmetic overflow will be detected in all cases.
//!
//! # §10
//!
//! This TeX implementation conforms to the rules of the *Pascal User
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
//! available, the `case` statements of TeX will have to be laboriously
//! extended by listing all remaining cases. People who are stuck with such
//! Pascals have, in fact, done this, successfully but not happily!)
//!
//! # §11
//!
//! The following parameters can be changed at compile time to extend or
//! reduce TeX’s capacity. They may have different values in `INITEX` and
//! in production versions of TeX.
//!
//! # §12
//!
//! Like the preceding parameters, the following quantities can be changed
//! at compile time to extend or reduce TeX’s capacity. But if they are changed,
//! it is necessary to rerun the initialization program `INITEX`
//! to generate new tables for the production TeX program.
//! One can’t simply make helter-skelter changes to the following constants,
//! since certain rather complex initialization
//! numbers are computed from them. They are defined here using
//! `WEB` macros, instead of being put into Pascal’s `const` list, in order to
//! emphasize this distinction.
//!
//! # §13
//!
//! In case somebody has inadvertently made bad settings of the “constants,”
//! TeX checks them using a global variable called `bad`.
//!
//! This is the first of many sections of TeX where global variables are
//! defined.
//!
//! # §14
//!
//! Later on we will say ‘`if mem_max>=max_halfword then bad:=14`’,
//! or something similar. (We can’t do that until `max_halfword` has been defined.)
//!
//! # §15
//!
//! Labels are given symbolic names by the following definitions, so that
//! occasional `goto` statements will be meaningful. We insert the label
//! ‘`exit`’ just before the ‘`end`’ of a procedure in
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
//! # §16
//!
//! Here are some macros for common programming idioms.
//!
//! # §18
//!
//! Strings, files and the clock.
//!
//! # §19
//!
//! The `PDF` file, its fonts and its images.
//!
//! # §20
//!
//! These routines look for a file in the directories where TeX Live would look
//! for it. `name_of_file` is the name to look for; if there is such a file, it
//! becomes the path to it.
//!
//! # §22
//!
//! And this one asks for the time: minutes since midnight, day, month and year.
use super::*;
/// Greatest index in TeX’s internal `mem` array; must be strictly less than `max_halfword`; must be equal to `mem_top` in `INITEX`, otherwise `>=mem_top`.
///
/// §11
pub const MEM_MAX: i32 = 4999999;
/// Smallest index in TeX’s internal `mem` array; must be `min_halfword` or more; must be equal to `mem_bot` in `INITEX`, otherwise `<=mem_bot`.
///
/// §11
pub const MEM_MIN: i32 = 0;
/// Maximum number of characters simultaneously present in current lines of open files and in control sequences between `\csname` and `\endcsname`; must not exceed `max_halfword`.
///
/// §11
pub const BUF_SIZE: i32 = 200000;
/// Width of context lines on terminal error messages.
///
/// §11
pub const ERROR_LINE: i32 = 79;
/// Width of first lines of contexts in terminal error messages; should be between 30 and `error_line-15`.
///
/// §11
pub const HALF_ERROR_LINE: i32 = 50;
/// Width of longest text lines output; should be at least 60.
///
/// §11
pub const MAX_PRINT_LINE: i32 = 79;
/// Maximum number of simultaneous input sources.
///
/// §11
pub const STACK_SIZE: i32 = 10000;
/// Maximum number of input files and error insertions that can be going on simultaneously.
///
/// §11
pub const MAX_IN_OPEN: i32 = 15;
/// Maximum internal font number; must be at most `font_base+max_font_max`.
///
/// §11
pub const FONT_MAX: i32 = 9000;
/// Number of words of `font_info` for all fonts.
///
/// §11
pub const FONT_MEM_SIZE: i32 = 8000000;
/// Maximum number of simultaneous macro parameters.
///
/// §11
pub const PARAM_SIZE: i32 = 20000;
/// Maximum number of semantic levels simultaneously active.
///
/// §11
pub const NEST_SIZE: i32 = 1000;
/// Maximum number of strings; must not exceed `max_halfword`.
///
/// §11
pub const MAX_STRINGS: i32 = 500000;
/// The minimum number of characters that should be available for the user’s control sequences and font names, after TeX’s own error messages are stored.
///
/// §11
pub const STRING_VACANCIES: i32 = 90000;
/// Maximum number of characters in strings, including all error messages and help texts, and the names of all fonts and control sequences; must exceed `string_vacancies` by the total length of TeX’s own strings, which is currently about 23000.
///
/// §11
pub const POOL_SIZE: i32 = 6250000;
/// Space for saving values outside of current group; must be at most `max_halfword`.
///
/// §11
pub const SAVE_SIZE: i32 = 200000;
/// Space for hyphenation patterns; should be larger for `INITEX` than it is in production versions of TeX.
///
/// §11
pub const TRIE_SIZE: i32 = 1100000;
/// Space for “opcodes” in the hyphenation patterns.
///
/// §11
pub const TRIE_OP_SIZE: i32 = 35111;
/// Size of the output buffer; must be a multiple of 8.
///
/// §11
pub const DVI_BUF_SIZE: i32 = 16384;
/// File names shouldn’t be longer than this.
///
/// §11
pub const FILE_NAME_SIZE: i32 = 4096;
/// Limits recursive calls of `expand` and `scan_expr`.
///
/// §11
pub const EXPAND_DEPTH: i32 = 10000;
/// String of length `file_name_size`; tells where the string pool appears.
///
/// §11
pub const POOL_NAME: [u8; 40] = *b"TeXformats:TEX.POOL                     ";
/// Symbolic name for a null constant.
///
/// §16
pub const EMPTY: i32 = 0;
/// `\eTeXversion`.
///
/// §2
pub const ETEX_VERSION: i32 = 2;
/// Smallest internal font number; must not be less than `min_quarterword`.
///
/// §12
pub const FONT_BASE: i32 = 0;
/// A prime number equal to about 85% of `hash_size`.
///
/// §12
pub const HASH_PRIME: i32 = 522757;
/// Maximum number of control sequences; it should be at most about `(mem_max-mem_min)/10`.
///
/// §12
pub const HASH_SIZE: i32 = 615000;
/// Another prime; the number of `\hyphenation` exceptions.
///
/// §12
pub const HYPH_SIZE: i32 = 8191;
/// Smallest index in the `mem` array dumped by `INITEX`; must not be less than `mem_min`.
///
/// §12
pub const MEM_BOT: i32 = 0;
/// The TeX--XeT feature is optional.
///
/// §2
pub const TEXXET_CODE: i32 = 0;
impl Tex {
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
    /// does not mention any `output` file, because Pascal-H would ask the TeX user
    /// to specify a file name if `output` were specified here.
    ///
    /// §4
    pub fn initialize(&mut self) {
        let mut i: i32 = 0;
        let mut k: i32 = 0;
        let mut z: i32 = 0;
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
        for i0 in 0..=31 {
            i = i0;
            self.xchr[i as usize] = (i) as u8;
        }
        for i1 in 127..=255 {
            i = i1;
            self.xchr[i as usize] = (i) as u8;
        }
        for i2 in FIRST_TEXT_CHAR..=LAST_TEXT_CHAR {
            i = i2;
            self.xord[(i) as u8 as usize] = INVALID_CODE as u8;
        }
        for i3 in 128..=255 {
            i = i3;
            self.xord[self.xchr[i as usize] as usize] = i as u8;
        }
        for i4 in 0..=126 {
            i = i4;
            self.xord[self.xchr[i as usize] as usize] = i as u8;
        }
        self.interaction = ERROR_STOP_MODE;
        self.deletions_allowed = true;
        self.set_box_allowed = true;
        self.error_count = 0;
        self.help_ptr = 0;
        self.use_err_help = false;
        self.interrupt = 0;
        self.ok_to_interrupt = true;
        self.expand_depth_count = 0;
        self.two_to_the[0] = 1;
        for i5 in 1..=30 {
            k = i5;
            self.two_to_the[k as usize] = 2 * self.two_to_the[(k - 1) as usize];
        }
        self.spec_log[0] = 93032640;
        self.spec_log[1] = 38612034;
        self.spec_log[2] = 17922280;
        self.spec_log[3] = 8662214;
        self.spec_log[4] = 4261238;
        self.spec_log[5] = 2113709;
        self.spec_log[6] = 1052693;
        self.spec_log[7] = 525315;
        self.spec_log[8] = 262400;
        self.spec_log[9] = 131136;
        self.spec_log[10] = 65552;
        self.spec_log[11] = 32772;
        self.spec_log[12] = 16385;
        for i6 in 14..=27 {
            k = i6;
            self.spec_log[(k - 1) as usize] = self.two_to_the[(27 - k) as usize];
        }
        self.spec_log[27] = 1;
        self.nest_ptr = 0;
        self.max_nest_stack = 0;
        self.set_mode(VMODE);
        self.set_head(4999998);
        self.set_tail(4999998);
        self.set_etex_aux(0);
        self.save_tail = 0;
        self.set_prev_depth(-65536000);
        self.set_mode_line(0);
        self.set_prev_graf(0);
        self.shown_mode = 0;
        self.page_contents = EMPTY;
        self.page_tail = 4999997;
        self.set_link(4999997, 0);
        self.last_glue = 268435455;
        self.last_penalty = 0;
        self.last_kern = 0;
        self.last_node_type = -1;
        self.set_page_depth(0);
        self.page_max_depth = 0;
        for i7 in INT_BASE..=EQTB_SIZE {
            k = i7;
            self.xeq_level[(k - 629018) as usize] = LEVEL_ONE as u16;
        }
        self.no_new_control_sequence = true;
        self.set_prim_next(0, 0);
        self.set_prim_text(0, 0);
        for i8 in 1..=PRIM_SIZE {
            k = i8;
            self.prim[k as usize] = self.prim[0];
        }
        self.set_next(HASH_BASE, 0);
        self.set_text(HASH_BASE, 0);
        for i9 in 515..=626626 {
            k = i9;
            self.hash[(k - 514) as usize] = self.hash[0];
        }
        self.save_ptr = 0;
        self.cur_level = LEVEL_ONE;
        self.cur_group = BOTTOM_LEVEL;
        self.cur_boundary = 0;
        self.max_save_stack = 0;
        self.mag_set = 0;
        self.is_in_csname = false;
        self.set_top_mark(0);
        self.set_first_mark(0);
        self.set_bot_mark(0);
        self.set_split_first_mark(0);
        self.set_split_bot_mark(0);
        self.cur_val = 0;
        self.cur_val_level = INT_VAL;
        self.radix = 0;
        self.cur_order = NORMAL;
        for i10 in 0..=16 {
            k = i10;
            self.read_open[k as usize] = CLOSED as u8;
        }
        self.cond_ptr = 0;
        self.if_limit = NORMAL;
        self.cur_if = 0;
        self.if_line = 0;
        set_text(&mut self.tex_format_default, b"plain.fmt");
        self.stop_at_space = true;
        for i11 in FONT_BASE..=FONT_MAX {
            k = i11;
            self.font_used[k as usize] = false;
        }
        self.null_character.set_b0(MIN_QUARTERWORD);
        self.null_character.set_b1(MIN_QUARTERWORD);
        self.null_character.set_b2(MIN_QUARTERWORD);
        self.null_character.set_b3(MIN_QUARTERWORD);
        self.total_pages = 0;
        self.max_v = 0;
        self.max_h = 0;
        self.max_push = 0;
        self.last_bop = -1;
        self.doing_leaders = false;
        self.dead_cycles = 0;
        self.cur_s = -1;
        self.half_buf = DVI_BUF_SIZE / 2;
        self.dvi_limit = DVI_BUF_SIZE;
        self.dvi_ptr = 0;
        self.dvi_offset = 0;
        self.dvi_gone = 0;
        self.down_ptr = 0;
        self.right_ptr = 0;
        self.pdf_mem_ptr = 1;
        self.pdf_mem_size = INF_PDF_MEM_SIZE;
        self.obj_tab = boxed((INF_OBJ_TAB_SIZE + 1) as usize);
        self.pdf_mem = boxed((INF_PDF_MEM_SIZE + 1) as usize);
        self.dest_names = boxed((INF_DEST_NAMES_SIZE + 1) as usize);
        self.pdf_op_buf = boxed((PDF_OP_BUF_SIZE + 1) as usize);
        self.pdf_os_buf = boxed((INF_PDF_OS_BUF_SIZE + 1) as usize);
        self.pdf_os_objnum = boxed((PDF_OS_MAX_OBJS + 1) as usize);
        self.pdf_os_objoff = boxed((PDF_OS_MAX_OBJS + 1) as usize);
        self.pdf_char_used = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_size = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_num = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_map = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_type = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_attr = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_blink = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_elink = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_has_space_char = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_stretch = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_shrink = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_step = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_expand_ratio = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_auto_expand = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_lp_base = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_rp_base = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_ef_base = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_kn_bs_base = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_st_bs_base = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_sh_bs_base = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_kn_bc_base = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_kn_ac_base = boxed((FONT_MAX + 1) as usize);
        self.vf_packet_base = boxed((FONT_MAX + 1) as usize);
        self.vf_default_font = boxed((FONT_MAX + 1) as usize);
        self.vf_local_font_num = boxed((FONT_MAX + 1) as usize);
        self.vf_e_fnts = boxed((FONT_MAX + 1) as usize);
        self.vf_i_fnts = boxed((FONT_MAX + 1) as usize);
        self.pdf_font_nobuiltin_tounicode = boxed((FONT_MAX + 1) as usize);
        for i12 in FONT_BASE..=FONT_MAX {
            k = i12;
            for i13 in 0..=31 {
                i = i13;
                self.pdf_char_used[k as usize][i as usize] = 0;
            }
            self.pdf_font_size[k as usize] = 0;
            self.pdf_font_num[k as usize] = 0;
            self.pdf_font_map[k as usize] = 0;
            self.pdf_font_type[k as usize] = NEW_FONT_TYPE as u8;
            self.pdf_font_attr[k as usize] = 347;
            self.pdf_font_blink[k as usize] = FONT_BASE as u16;
            self.pdf_font_elink[k as usize] = FONT_BASE as u16;
            self.pdf_font_has_space_char[k as usize] = false;
            self.pdf_font_stretch[k as usize] = FONT_BASE;
            self.pdf_font_shrink[k as usize] = FONT_BASE;
            self.pdf_font_step[k as usize] = 0;
            self.pdf_font_expand_ratio[k as usize] = 0;
            self.pdf_font_auto_expand[k as usize] = false;
            self.pdf_font_lp_base[k as usize] = 0;
            self.pdf_font_rp_base[k as usize] = 0;
            self.pdf_font_ef_base[k as usize] = 0;
            self.pdf_font_kn_bs_base[k as usize] = 0;
            self.pdf_font_st_bs_base[k as usize] = 0;
            self.pdf_font_sh_bs_base[k as usize] = 0;
            self.pdf_font_kn_bc_base[k as usize] = 0;
            self.pdf_font_kn_ac_base[k as usize] = 0;
            self.pdf_font_nobuiltin_tounicode[k as usize] = false;
        }
        self.pdf_gone = 0;
        self.pdf_os_mode = false;
        self.pdf_ptr = 0;
        self.pdf_op_ptr = 0;
        self.pdf_os_ptr = 0;
        self.pdf_os_cur_objnum = 0;
        self.pdf_os_cntr = 0;
        self.pdf_buf_size = PDF_OP_BUF_SIZE;
        self.pdf_os_buf_size = INF_PDF_OS_BUF_SIZE;
        self.pdf_buf = 0;
        self.pdf_seek_write_length = false;
        self.zip_write_state = 0;
        self.pdf_version_written = false;
        self.fixed_pdfoutput_set = false;
        self.fixed_pdf_draftmode_set = false;
        self.one_bp = 65782;
        self.one_hundred_bp = 6578176;
        self.one_hundred_inch = 473628672;
        self.one_inch = 226;
        self.ten_pow[0] = 1;
        for i14 in 1..=9 {
            i = i14;
            self.ten_pow[i as usize] = 10 * self.ten_pow[(i - 1) as usize];
        }
        self.init_pdf_output = false;
        self.obj_ptr = 0;
        self.sys_obj_ptr = 0;
        self.obj_tab_size = INF_OBJ_TAB_SIZE;
        self.dest_names_size = INF_DEST_NAMES_SIZE;
        for i15 in 1..=10 {
            k = i15;
            self.head_tab[(k - 1) as usize] = 0;
        }
        self.pdf_box_spec_media = 1;
        self.pdf_box_spec_crop = 2;
        self.pdf_box_spec_bleed = 3;
        self.pdf_box_spec_trim = 4;
        self.pdf_box_spec_art = 5;
        self.pdf_dummy_font = FONT_BASE;
        self.pdf_resname_prefix = 0;
        self.last_tokens_string = 0;
        self.vf_nf = 0;
        self.vf_cur_s = 0;
        self.vf_stack_ptr = 0;
        self.adjust_tail = 0;
        self.last_badness = 0;
        self.pre_adjust_tail = 0;
        self.pack_begin_line = 0;
        self.empty_field.set_rh(EMPTY);
        self.empty_field.set_lh(0);
        self.null_delimiter.set_b0(0);
        self.null_delimiter.set_b1(MIN_QUARTERWORD);
        self.null_delimiter.set_b2(0);
        self.null_delimiter.set_b3(MIN_QUARTERWORD);
        self.align_ptr = 0;
        self.cur_align = 0;
        self.cur_span = 0;
        self.cur_loop = 0;
        self.cur_head = 0;
        self.cur_tail = 0;
        self.cur_pre_head = 0;
        self.cur_pre_tail = 0;
        for i16 in 0..=HYPH_SIZE {
            z = i16;
            self.hyph_word[z as usize] = 0;
            self.hyph_list[z as usize] = 0;
        }
        self.hyph_count = 0;
        self.output_active = false;
        self.insert_penalties = 0;
        self.ligature_present = false;
        self.cancel_boundary = false;
        self.lft_hit = false;
        self.rt_hit = false;
        self.ins_disc = false;
        self.after_token = 0;
        self.long_help_seen = false;
        self.format_ident = 0;
        for i17 in 0..=17 {
            k = i17;
            self.write_open[k as usize] = false;
        }
        self.alt_rule = 0;
        self.warn_pdfpagebox = true;
        self.count_do_snapy = 0;
        let mut t18 = take(&mut self.epochseconds);
        let mut t19 = take(&mut self.microseconds);
        let r20 = self.seconds_and_micros(&mut t18, &mut t19);
        self.epochseconds = t18;
        self.microseconds = t19;
        r20;
        self.init_start_time();
        self.pdf_first_outline = 0;
        self.pdf_last_outline = 0;
        self.pdf_parent_outline = 0;
        self.pdf_obj_count = 0;
        self.pdf_xform_count = 0;
        self.pdf_ximage_count = 0;
        self.pdf_dest_names_ptr = 0;
        self.pdf_info_toks = 0;
        self.pdf_catalog_toks = 0;
        self.pdf_names_toks = 0;
        self.pdf_catalog_openaction = 0;
        self.pdf_trailer_toks = 0;
        self.pdf_trailer_id_toks = 0;
        self.gen_faked_interword_space = false;
        self.gen_running_link = true;
        self.pdf_space_font_name = 1902;
        self.pdf_link_stack_ptr = 0;
        self.lr_ptr = 0;
        self.lr_problems = 0;
        self.cur_dir = LEFT_TO_RIGHT;
        self.pseudo_files = 0;
        self.set_sa_mark(0);
        self.sa_null.set_hh_lh(0);
        self.sa_null.set_hh_rh(0);
        self.sa_chain = 0;
        self.sa_level = LEVEL_ZERO;
        self.set_page_disc(0);
        self.set_split_disc(0);
        for i21 in 1..=19 {
            k = i21;
            self.mem[k as usize].set_int(0);
        }
        k = MEM_BOT;
        while k <= 19 {
            self.set_glue_ref_count(k, 1);
            self.set_type(k, NORMAL);
            self.set_subtype(k, NORMAL);
            k += GLUE_SPEC_SIZE;
        }
        self.set_stretch(4, 65536);
        self.set_type(4, FIL);
        self.set_stretch(8, 65536);
        self.set_type(8, FILL);
        self.set_stretch(12, 65536);
        self.set_type(12, FIL);
        self.set_shrink(12, 65536);
        self.set_subtype(12, FIL);
        self.set_stretch(16, -65536);
        self.set_type(16, FIL);
        self.rover = 20;
        self.set_link(self.rover, 268435455);
        self.set_info(self.rover, 1000);
        self.set_llink(self.rover, self.rover);
        self.set_rlink(self.rover, self.rover);
        self.lo_mem_max = self.rover + 1000;
        self.set_link(self.lo_mem_max, 0);
        self.set_info(self.lo_mem_max, 0);
        for i22 in 4999985..=4999999 {
            k = i22;
            self.mem[k as usize] = self.mem[self.lo_mem_max as usize];
        }
        self.set_info(4999989, 619614);
        self.set_link(4999990, 256);
        self.set_info(4999990, 0);
        self.set_type(4999992, HYPHENATED);
        self.set_llink(4999992, 268435455);
        self.set_subtype(4999992, 0);
        self.set_subtype(4999999, 255);
        self.set_type(4999999, SPLIT_UP);
        self.set_link(4999999, 4999999);
        self.set_type(4999997, GLUE_NODE);
        self.set_subtype(4999997, NORMAL);
        self.avail = 0;
        self.mem_end = 4999999;
        self.hi_mem_min = 4999985;
        self.var_used = 20;
        self.dyn_used = HI_MEM_STAT_USAGE;
        self.set_eq_type(UNDEFINED_CONTROL_SEQUENCE, UNDEFINED_CS);
        self.set_equiv(UNDEFINED_CONTROL_SEQUENCE, 0);
        self.set_eq_level(UNDEFINED_CONTROL_SEQUENCE, LEVEL_ZERO);
        for i23 in ACTIVE_BASE..=626626 {
            k = i23;
            self.eqtb[(k - 1) as usize] = self.eqtb[626626];
        }
        self.set_equiv(GLUE_BASE, MEM_BOT);
        self.set_eq_level(GLUE_BASE, LEVEL_ONE);
        self.set_eq_type(GLUE_BASE, GLUE_REF);
        for i24 in 626629..=627157 {
            k = i24;
            self.eqtb[(k - 1) as usize] = self.eqtb[626627];
        }
        self.set_glue_ref_count(MEM_BOT, self.glue_ref_count(MEM_BOT) + 530);
        self.set_par_shape_ptr(0);
        self.set_eq_type(PAR_SHAPE_LOC, SHAPE_REF);
        self.set_eq_level(PAR_SHAPE_LOC, LEVEL_ONE);
        for i25 in ETEX_PEN_BASE..=627432 {
            k = i25;
            self.eqtb[(k - 1) as usize] = self.eqtb[627157];
        }
        for i26 in OUTPUT_ROUTINE_LOC..=627428 {
            k = i26;
            self.eqtb[(k - 1) as usize] = self.eqtb[626626];
        }
        self.set_box(0, 0);
        self.set_eq_type(BOX_BASE, BOX_REF);
        self.set_eq_level(BOX_BASE, LEVEL_ONE);
        for i27 in 627434..=627688 {
            k = i27;
            self.eqtb[(k - 1) as usize] = self.eqtb[627432];
        }
        self.set_cur_font(FONT_BASE);
        self.set_eq_type(CUR_FONT_LOC, DATA);
        self.set_eq_level(CUR_FONT_LOC, LEVEL_ONE);
        for i28 in MATH_FONT_BASE..=627737 {
            k = i28;
            self.eqtb[(k - 1) as usize] = self.eqtb[627688];
        }
        self.set_equiv(CAT_CODE_BASE, 0);
        self.set_eq_type(CAT_CODE_BASE, DATA);
        self.set_eq_level(CAT_CODE_BASE, LEVEL_ONE);
        for i29 in 627739..=629017 {
            k = i29;
            self.eqtb[(k - 1) as usize] = self.eqtb[627737];
        }
        for i30 in 0..=255 {
            k = i30;
            self.set_cat_code(k, OTHER_CHAR);
            self.set_math_code(k, k);
            self.set_sf_code(k, 1000);
        }
        self.set_cat_code(CARRIAGE_RETURN, CAR_RET);
        self.set_cat_code(32, SPACER);
        self.set_cat_code(92, ESCAPE);
        self.set_cat_code(37, COMMENT);
        self.set_cat_code(INVALID_CODE, INVALID_CHAR);
        self.set_cat_code(NULL_CODE, IGNORE);
        for i31 in 48..=57 {
            k = i31;
            self.set_math_code(k, k + 28672);
        }
        for i32 in 65..=90 {
            k = i32;
            self.set_cat_code(k, LETTER);
            self.set_cat_code(k + 32, LETTER);
            self.set_math_code(k, k + 28928);
            self.set_math_code(k + 32, k + 28960);
            self.set_lc_code(k, k + 32);
            self.set_lc_code(k + 32, k + 32);
            self.set_uc_code(k, k);
            self.set_uc_code(k + 32, k);
            self.set_sf_code(k, 999);
        }
        for i33 in INT_BASE..=629376 {
            k = i33;
            self.eqtb[(k - 1) as usize].set_int(0);
        }
        self.set_mag(1000);
        self.set_tolerance(10000);
        self.set_hang_after(1);
        self.set_max_dead_cycles(25);
        self.set_escape_char(92);
        self.set_end_line_char(CARRIAGE_RETURN);
        for i34 in 0..=255 {
            k = i34;
            self.set_del_code(k, -1);
        }
        self.set_del_code(46, 0);
        for i35 in DIMEN_BASE..=EQTB_SIZE {
            k = i35;
            self.eqtb[(k - 1) as usize].set_int(0);
        }
        self.prim_used = PRIM_SIZE;
        self.hash_used = FROZEN_CONTROL_SEQUENCE;
        self.cs_count = 0;
        self.set_eq_type(FROZEN_DONT_EXPAND, DONT_EXPAND);
        self.set_text(FROZEN_DONT_EXPAND, 568);
        self.set_eq_type(FROZEN_PRIMITIVE, IGNORE_SPACES);
        self.set_equiv(FROZEN_PRIMITIVE, 1);
        self.set_eq_level(FROZEN_PRIMITIVE, LEVEL_ONE);
        self.set_text(FROZEN_PRIMITIVE, 569);
        self.font_ptr = FONT_BASE;
        self.fmem_ptr = 7;
        self.font_name[0] = 949;
        self.font_area[0] = 347;
        self.hyphen_char[0] = 45;
        self.skew_char[0] = -1;
        self.bchar_label[0] = NON_ADDRESS;
        self.font_bchar[0] = 256;
        self.font_false_bchar[0] = 256;
        self.font_bc[0] = 1;
        self.font_ec[0] = 0;
        self.font_size[0] = 0;
        self.font_dsize[0] = 0;
        self.char_base[0] = 0;
        self.width_base[0] = 0;
        self.height_base[0] = 0;
        self.depth_base[0] = 0;
        self.italic_base[0] = 0;
        self.lig_kern_base[0] = 0;
        self.kern_base[0] = 0;
        self.exten_base[0] = 0;
        self.font_glue[0] = 0;
        self.font_params[0] = 7;
        self.param_base[0] = -1;
        for i36 in 0..=6 {
            k = i36;
            self.font_info[k as usize].set_int(0);
        }
        self.set_pdf_h_origin((self.one_hundred_inch + 50) / 100);
        self.set_pdf_v_origin((self.one_hundred_inch + 50) / 100);
        self.set_pdf_compress_level(9);
        self.set_pdf_objcompresslevel(0);
        self.set_pdf_decimal_digits(3);
        self.set_pdf_image_resolution(72);
        self.set_pdf_major_version(1);
        self.set_pdf_minor_version(4);
        self.set_pdf_gamma(1000);
        self.set_pdf_image_gamma(2200);
        self.set_pdf_image_hicolor(1);
        self.set_pdf_image_apply_gamma(0);
        self.set_pdf_px_dimen(self.one_bp);
        self.set_pdf_draftmode(0);
        self.set_pdf_ignored_dimen(-65536000);
        self.set_pdf_each_line_height(self.pdf_ignored_dimen());
        self.set_pdf_each_line_depth(self.pdf_ignored_dimen());
        self.set_pdf_first_line_height(self.pdf_ignored_dimen());
        self.set_pdf_last_line_depth(self.pdf_ignored_dimen());
        for i37 in -TRIE_OP_SIZE..=TRIE_OP_SIZE {
            k = i37;
            self.trie_op_hash[(k + 35111) as usize] = 0;
        }
        for i38 in 0..=255 {
            k = i38;
            self.trie_used[k as usize] = MIN_QUARTERWORD as u16;
        }
        self.trie_op_ptr = 0;
        self.trie_not_ready = true;
        self.set_trie_root(0);
        self.trie_c[0] = 0;
        self.trie_ptr = 0;
        self.set_text(FROZEN_PROTECTION, 1600);
        self.format_ident = 1674;
        self.set_text(END_WRITE, 1894);
        self.set_eq_level(END_WRITE, LEVEL_ONE);
        self.set_eq_type(END_WRITE, OUTER_CALL);
        self.set_equiv(END_WRITE, 0);
        self.etex_mode = 0;
        self.max_reg_num = 255;
        self.max_reg_help_line = 778;
        for i39 in INT_VAL..=TOK_VAL {
            i = i39;
            self.sa_root[i as usize] = 0;
        }
        self.set_hyph_root(0);
        self.hyph_start = 0;
    }
    /// Eleven things that pdftex.h, the C header of pdfTeX, gives as macros.
    ///
    /// §17
    pub fn get_lp_code(&mut self, mut f: i32, mut c: i32) -> i32 {
        let mut ret: i32 = 0;
        if self.pdf_font_lp_base[f as usize] == 0 {
            ret = 0;
        } else {
            ret = self.pdf_mem[(self.pdf_font_lp_base[f as usize] + c) as usize];
        };
        ret
    }
    /// §17
    pub fn get_rp_code(&mut self, mut f: i32, mut c: i32) -> i32 {
        let mut ret: i32 = 0;
        if self.pdf_font_rp_base[f as usize] == 0 {
            ret = 0;
        } else {
            ret = self.pdf_mem[(self.pdf_font_rp_base[f as usize] + c) as usize];
        };
        ret
    }
    /// §17
    pub fn get_ef_code(&mut self, mut f: i32, mut c: i32) -> i32 {
        let mut ret: i32 = 0;
        if self.pdf_font_ef_base[f as usize] == 0 {
            ret = 1000;
        } else {
            ret = self.pdf_mem[(self.pdf_font_ef_base[f as usize] + c) as usize];
        };
        ret
    }
    /// §17
    pub fn get_kn_bs_code(&mut self, mut f: i32, mut c: i32) -> i32 {
        let mut ret: i32 = 0;
        if self.pdf_font_kn_bs_base[f as usize] == 0 {
            ret = 0;
        } else {
            ret = self.pdf_mem[(self.pdf_font_kn_bs_base[f as usize] + c) as usize];
        };
        ret
    }
    /// §17
    pub fn get_st_bs_code(&mut self, mut f: i32, mut c: i32) -> i32 {
        let mut ret: i32 = 0;
        if self.pdf_font_st_bs_base[f as usize] == 0 {
            ret = 0;
        } else {
            ret = self.pdf_mem[(self.pdf_font_st_bs_base[f as usize] + c) as usize];
        };
        ret
    }
    /// §17
    pub fn get_sh_bs_code(&mut self, mut f: i32, mut c: i32) -> i32 {
        let mut ret: i32 = 0;
        if self.pdf_font_sh_bs_base[f as usize] == 0 {
            ret = 0;
        } else {
            ret = self.pdf_mem[(self.pdf_font_sh_bs_base[f as usize] + c) as usize];
        };
        ret
    }
    /// §17
    pub fn get_kn_bc_code(&mut self, mut f: i32, mut c: i32) -> i32 {
        let mut ret: i32 = 0;
        if self.pdf_font_kn_bc_base[f as usize] == 0 {
            ret = 0;
        } else {
            ret = self.pdf_mem[(self.pdf_font_kn_bc_base[f as usize] + c) as usize];
        };
        ret
    }
    /// §17
    pub fn get_kn_ac_code(&mut self, mut f: i32, mut c: i32) -> i32 {
        let mut ret: i32 = 0;
        if self.pdf_font_kn_ac_base[f as usize] == 0 {
            ret = 0;
        } else {
            ret = self.pdf_mem[(self.pdf_font_kn_ac_base[f as usize] + c) as usize];
        };
        ret
    }
    /// §17
    pub fn pdf_char_marked(&mut self, mut f: i32, mut c: i32) -> bool {
        let mut ret: bool = false;
        ret = odd(
            self.pdf_char_used[f as usize][(c / 8) as usize] as i32
                / self.two_to_the[(c % 8) as usize],
        );
        ret
    }
    /// §17
    pub fn pdf_mark_char(&mut self, mut f: i32, mut c: i32) {
        if !self.pdf_char_marked(f, c) {
            self.pdf_char_used[f as usize][(c / 8) as usize] = (self
                .pdf_char_used[f as usize][(c / 8) as usize] as i32
                + self.two_to_the[(c % 8) as usize]) as u8;
        }
    }
}
