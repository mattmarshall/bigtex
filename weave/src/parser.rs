//! Parsing Pascal.
//!
//! # Parsing
//!
//! Part 14 of the book, §139 to §143.
//!
//! ## §139
//!
//! The most intricate part of `WEAVE` is its mechanism for converting
//! Pascal-like code into TeX code, and we might as well plunge into this
//! aspect of the program now. A “bottom up” approach is used to parse the
//! Pascal-like material, since `WEAVE` must deal with fragmentary
//! constructions whose overall “part of speech” is not known.
//!
//! At the lowest level, the input is represented as a sequence of entities
//! that we shall call *scraps*, where each scrap of information consists
//! of two parts, its *category* and its *translation*. The category
//! is essentially a syntactic class, and the translation is a token list that
//! represents TeX code. Rules of syntax and semantics tell us how to
//! combine adjacent scraps into larger ones, and if we are lucky an entire
//! Pascal text that starts out as hundreds of small scraps will join
//! together into one gigantic scrap whose translation is the desired TeX code. If we are unlucky, we will be left with several scraps that don’t
//! combine; their translations will simply be output, one by one.
//!
//! The combination rules are given as context-sensitive productions that are
//! applied from left to right. Suppose that we are currently working on the
//! sequence of scraps `s_1 s_2…s_n`. We try first to find the longest
//! production that applies to an initial substring `s_1 s_2…`; but if
//! no such productions exist, we try to find the longest production
//! applicable to the next substring `s_2 s_3…`; and if that fails, we
//! try to match `s_3 s_4…`, etc.
//!
//! A production applies if the category codes have a given pattern. For
//! example, one of the productions is
//!
//! ~~~text
//! open math semi ⇒ open math
//! ~~~
//!
//! and it means that three consecutive scraps whose respective categories are
//! [`open`], [`math`], and [`semi`] are converted to two scraps whose categories
//! are [`open`] and [`math`]. This production also has an associated rule that
//! tells how to combine the translation parts:
//!
//! ~~~text
//! \eqalign{O_2&=O_1\cr
//! M_2&=M_1\,S\,\.{\\,}\,\hbox{|opt|\thinspace\tt5}\cr}
//! ~~~
//!
//! This means that the [`open`] scrap has not changed, while the new [`math`] scrap
//! has a translation `M_2` composed of the translation `M_1` of the original
//! [`math`] scrap followed by the translation `S` of the [`semi`] scrap followed
//! by ‘`\,`’ followed by ‘[`opt`]’ followed by ‘`5`’. (In the TeX file,
//! this will specify an additional thin space after the semicolon, followed
//! by an optional line break with penalty 50.) Translation rules use subscripts
//! to distinguish between translations of scraps whose categories have the
//! same initial letter; these subscripts are assigned from left to right.
//!
//! `WEAVE` also has the production rule
//!
//! ~~~text
//! semi ⇒ terminator
//! ~~~
//!
//! (meaning that a semicolon can terminate a Pascal statement). Since
//! productions are applied from left to right, this rule will be activated
//! only if the [`semi`] is not preceded by scraps that match other productions;
//! in particular, a [`semi`] that is preceded by ‘[`open`] [`math`]’ will have
//! disappeared because of the production above, and such semicolons do not
//! act as statement terminators.  This incidentally is how `WEAVE` is able
//! to treat semicolons in two distinctly different ways, the first of which
//! is intended for semicolons in the parameter list of a procedure
//! declaration.
//!
//! The translation rule corresponding to `semi ⇒ terminator` is
//!
//! ~~~text
//! T=S
//! ~~~
//!
//! but we shall not mention translation rules in the common case that the
//! translation of the new scrap on the right-hand side is simply the
//! concatenation of the disappearing scraps on the left-hand side.
//!
//! ## §140
//!
//! Here is a list of the category codes that scraps can have.
//!
//! ## §141
//!
//! The token lists for translated TeX output contain some special control
//! symbols as well as ordinary characters. These control symbols are
//! interpreted by `WEAVE` before they are written to the output file.
//!
//! - [`break_space`] denotes an optional line break or an en space;
//!
//! - [`force`] denotes a line break;
//!
//! - [`big_force`] denotes a line break with additional vertical space;
//!
//! - [`opt`] denotes an optional line break (with the continuation
//! line indented two ems with respect to the normal starting position)—this
//! code is followed by an integer `n`, and the break will occur with penalty
//! `10n`;
//!
//! - [`backup`] denotes a backspace of one em;
//!
//! - [`cancel`] obliterates any [`break_space`] or [`force`] or [`big_force`]
//! tokens that immediately precede or follow it and also cancels any
//! [`backup`] tokens that follow it;
//!
//! - [`indent`] causes future lines to be indented one more em;
//!
//! - [`outdent`] causes future lines to be indented one less em.
//!
//! All of these tokens are removed from the TeX output that
//! comes from Pascal text between `|…|` signs; [`break_space`] and [`force`] and
//! [`big_force`] become single spaces in this mode. The translation of other
//! Pascal texts results in TeX control sequences `\1`, `\2`,
//! `\3`, `\4`, `\5`, `\6`, `\7` corresponding respectively to
//! [`indent`], [`outdent`], [`opt`], [`backup`], [`break_space`], [`force`], and
//! [`big_force`]. However, a sequence of consecutive ‘’, [`break_space`],
//! [`force`], and/or [`big_force`] tokens is first replaced by a single token
//! (the maximum of the given ones).
//!
//! The tokens [`math_rel`], [`math_bin`], [`math_op`] will be translated into
//! `\mathrel{`, `\mathbin{`, and `\mathop{`, respectively.
//! Other control sequences in the TeX output will be ‘`\\{``…``}`’
//! surrounding identifiers, ‘`\&{``…``}`’ surrounding
//! reserved words, ‘`\.{``…``}`’ surrounding strings,
//! ‘`\C{``…``}`[`force`]’ surrounding comments, and
//! ‘`\X$n$:``…``\X`’ surrounding module names, where
//! `n` is the module number.
//!
//! ## §142
//!
//! ~~~text
//! The raw input is converted into scraps according to the following table,
//! which gives category codes followed by the translations. Sometimes a single
//! item of input produces more than one scrap.
//! \def\stars {\.{**}}%
//! (The symbol `\stars' stands for `\.{\\\&\{{\rm identifier}\}}',
//! i.e., the identifier itself treated as a reserved word. In a few cases the
//! category is given as `|comment|'; this is not an actual category code, it
//! means that the translation will be treated as a comment, as explained
//! below.)
//! ~~~
//!
//! ~~~text
//! \yskip\halign{\quad#\hfil&\quad#\hfil\cr
//! \.{<>}&|math:|\.{\\I}\cr
//! \.{<=}&|math:|\.{\\L}\cr
//! \.{>=}&|math:|\.{\\G}\cr
//! \.{:=}&|math:|\.{\\K}\cr
//! \.{==}&|math:|\.{\\S}\cr
//! \.{(*}&|math:|\.{\\B}\cr
//! \.{*)}&|math:|\.{\\T}\cr
//! \.{(.}&|open:|\.[\cr
//! \.{.)}&|close:|\.]\cr
//! \."$\,$string$\,$\."&|simp:|\.{\\.\{"{\rm$\,$modified string$\,$}"\}}\cr
//! \.\'$\,$string$\,$\.\'&|simp:|\.{\\.\{\\\'{\rm$\,$modified
//!   string$\,$}\\\'\}}\cr
//! \.{@=}$\,$string$\,$\.{@>}&|simp:|\.{\\=\{{\rm$\,$modified string$\,$}\}}\cr
//! \#&|math:|\.{\\\#}\cr
//! \.\$&|math:|\.{\\\$}\cr
//! \.\_&|math:|\.{\\\_}\cr
//! \.\%&|math:|\.{\\\%}\cr
//! \.\^&|math:|\.{\\\^}\cr
//! \.(&|open:|\.(\cr
//! \.)&|close:|\.)\cr
//! \.[&|open:|\.[\cr
//! \.]&|close:|\.]\cr
//! \.*&|math:|\.{\\ast}\cr
//! \.,&|math:|\.,|opt|\.9\cr
//! \.{..}&|math:|\.{\\to}\cr
//! \..&|simp:|\..\cr
//! \.:&|colon:|\.:\cr
//! \.;&|semi:|\.;\cr
//! identifier&|simp:|\.{\\\\\{{\rm$\,$identifier$\,$}\}}\cr
//! \.E in constant&|exp:|\.{\\E\{}\cr
//! digit $d$&|simp:|$d$\cr
//! other character $c$&|math:|$c$\cr
//! \.{and}&|math:|\.{\\W}\cr
//! \.{array}&|alpha:|\stars\cr
//! \.{begin}&|beginning:|$|force|\,\stars\,|cancel|$\qquad|intro:|\cr
//! \.{case}&|casey:|\qquad|alpha:|$|force|\,\stars$\cr
//! \.{const}&|intro:|$|force|\,|backup|\,\stars$\cr
//! \.{div}&|math:|$|math_bin|\,\stars\,\.\}$\cr
//! \.{do}&|omega:|\stars\cr
//! \.{downto}&|math:|$|math_rel|\,\stars\,\.\}$\cr
//! \.{else}&|terminator:|\qquad|elsie:|$|force|\,|backup|\,\stars$\cr
//! \.{end}&|terminator:|\qquad|close:|$|force|\,\stars$\cr
//! \.{file}&|alpha:|\stars\cr
//! \.{for}&|alpha:|$|force|\,\stars$\cr
//! \.{function}&|proc:|$|force|\,|backup|\,\stars\,|cancel|$\qquad
//!   |intro:|$|indent|\,\.{\\\ }$\cr
//! \.{goto}&|intro:|\stars\cr
//! \.{if}&|cond:|\qquad|alpha:|$|force|\,\stars$\cr
//! \.{in}&|math:|\.{\\in}\cr
//! \.{label}&|intro:|$|force|\,|backup|\,\stars$\cr
//! \.{mod}&|math:|$|math_bin|\,\stars\,\.\}$\cr
//! \.{nil}&|simp:|\stars\cr
//! \.{not}&|math:|\.{\\R}\cr
//! \.{of}&|omega:|\stars\cr
//! \.{or}&|math:|\.{\\V}\cr
//! \.{packed}&|intro:|\stars\cr
//! \.{procedure}&|proc:|$|force|\,|backup|\,\stars\,|cancel|$\qquad
//!   |intro:|$|indent|\,\.{\\\ }$\cr
//! \.{program}&|proc:|$|force|\,|backup|\,\stars\,|cancel|$\qquad
//!   |intro:|$|indent|\,\.{\\\ }$\cr
//! \.{record}&|record_head:|\stars\qquad|intro:|\cr
//! \.{repeat}&|beginning:|$|force|\,|indent|\,\stars\,|cancel|$\qquad|intro:|\cr
//! \.{set}&|alpha:|\stars\cr
//! \.{then}&|omega:|\stars\cr
//! \.{to}&|math:|$|math_rel|\,\stars\,\.\}$\cr
//! \.{type}&|intro:|$|force|\,|backup|\,\stars$\cr
//! \.{until}&|terminator:|\qquad|close:|$|force|\,|backup|\,\stars$\qquad
//!   |clause:|\cr
//! \.{var}&|var_head:|$|force|\,|backup|\,\stars\,|cancel|$\qquad|intro:|\cr
//! \.{while}&|alpha:|$|force|\,\stars$\cr
//! \.{with}&|alpha:|$|force|\,\stars$\cr
//! \.{xclause}&|alpha:|$|force|\,\.{\\\~}$\qquad|omega:|\stars\cr
//! \.{@\'}$\,$const&|simp:|\.{\\O\{}\hbox{const}\.\}\cr
//! \.{@"}$\,$const&|simp:|\.{\\H\{}\hbox{const}\.\}\cr
//! \.{@\$}&|simp:|\.{\\)}\cr
//! \.{@\\}&|simp:|\.{\\]}\cr
//! \.{@,}&|math:|\.{\\,}\cr
//! \.{@t}$\,$stuff$\,$\.{@>}&|simp:|\.{\\hbox\{{\rm$\,$stuff$\,$}\}}\cr
//! \.{@<}$\,$module$\,$\.{@>}&|mod_scrap:|\.{\\X$n$:{\rm$\,$module$\,$}\\X}\cr
//! \.{@\#}&|comment:||big_force|\cr
//! \.{@/}&|comment:||force|\cr
//! \.{@\char'174}&|simp:|$|opt|\,\.0$\cr
//! \.{@+}&|comment:|$|big_cancel|\,\.{\\\ }\,|big_cancel|$\cr
//! \.{@;}&|semi:|\cr
//! \.{@\&}&|math:|\.{\\J}\cr
//! \.{@\{}&|math:|\.{\\B}\cr
//! \.{@\}}&|math:|\.{\\T}\cr}
//! \yskip\noindent When a string is output, certain characters are preceded by
//! `\.\\' signs so that they will print properly.
//! ~~~
//!
//! A comment in the input will be combined with the preceding
//! [`omega`] or [`semi`] scrap, or with the following [`terminator`] scrap, if
//! possible; otherwise it will be inserted as a separate [`terminator`] scrap.
//! An additional “comment” is effectively appended at the end of the
//! Pascal text, just before translation begins; this consists of a [`cancel`]
//! token in the case of Pascal text in `|…|`, otherwise it consists of a
//! [`force`] token.
//!
//! From this table it is evident that `WEAVE` will parse a lot of non-Pascal programs. For example, the reserved words ‘`for`’ and ‘`array`’ are
//! treated in an identical way by `WEAVE` from a syntactic standpoint,
//! and semantically they are equivalent except that a forced line break occurs
//! just before ‘`for`’; Pascal programmers may well be surprised at this
//! similarity. The idea is to keep `WEAVE`’s rules as simple as possible,
//! consistent with doing a reasonable job on syntactically correct Pascal programs. The production rules below have been formulated in the same
//! spirit of “almost anything goes.”
//!
//! ## §143
//!
//! Here is a table of all the productions. The reader can best get a feel for
//! how they work by trying them out by hand on small examples; no amount of
//! explanation will be as effective as watching the rules in action.
//! Parsing can also be watched by debugging with ‘`@2`’.
//!
//! ~~~text
//! \def\[#1]{\quad$\dleft#1\dright$}
//! \def\sp{\.{\ }}
//! \yskip
//! \halign to\the\hsize{\hfil\it# &
//!   #\hfil\hskip-200pt\tabskip 0pt plus 100pt&
//!   #\hfil\tabskip0pt\cr
//! &Production categories\[\hbox{translations}]&Remarks\cr
//! \noalign{\yskip}
//! 1&|alphamathcolon| $\RA$ |alphamath|&e.g., |case v:boolean of|\cr
//! 2&|alphamathomega| $\RA$ |clause|\[C=A\,\sp\,\.\$\,M\,\.\$\,\sp\,|indent|\,
//! O]&e.g., |while x>0 do|\cr
//! 3&|alphaomega| $\RA$ |clause|\[C=A\,\sp\,|indent|\,O]&e.g., |file of|\cr
//! 4&|alphasimp| $\RA$ |alphamath|&convert to math mode\cr
//! 5&|beginningclose(terminatorstmt)| $\RA$ |stmt|&compound statement
//! ends\cr
//! 6&|beginningstmt| $\RA$ |beginning|\[B_2=B_1\,|break_space|\,S]&compound
//! statement grows\cr
//! 7&|case_headcaseyclause| $\RA$ |case_head|\[C_4=C_1\,|outdent|\,C_2\,C_3]&
//! variant records\cr
//! 8&|case_headcloseterminator| $\RA$ |stmt|\[S=C_1\,|cancel|\,|outdent|\,
//! C_2\,T]&end of case statement\cr
//! 9&|case_headstmt| $\RA$ |case_head|\[C_2=C_1\,|force|\,S]&case statement
//! grows\cr
//! 10&|caseyclause| $\RA$ |case_head|&beginning of case statement\cr
//! 11&|clausestmt| $\RA$ |stmt|\[S_2=C\,|break_space|\,S_1\,|cancel|\,|outdent|\,
//! |force|]&end of controlled statement\cr
//! 12&|condclausestmtelsie| $\RA$ |clause|\[C_3=C_1\,C_2\,|break_space|\,S\,
//! E\,\sp\,|cancel|]&complete conditional\cr
//! 13&|condclausestmt| $\RA$ |stmt|\cr
//! &\qquad\[S_2=C_1\,C_2\,|break_space|\,S_1\,
//! |cancel|\,|outdent|\,|force|]&incomplete conditional\cr
//! 14&|elsie| $\RA$ |intro|&unmatched else\cr
//! 15&|expmathsimp|* $\RA$ |math|\[M_2=E\,M_1\,S\,\.\}]&signed exponent\cr
//! 16&|expsimp|* $\RA$ |math|\[M=E\,S\,\.\}]&unsigned exponent\cr
//! 17&|introstmt| $\RA$ |stmt|\[S_2=I\,\sp\,|opt|\,\.7\,|cancel|\,S_1]&labeled
//! statement, etc.\cr
//! 18&|mathclose| $\RA$ |stmtclose|\[S=\.\$\,M\,\.\$]&end of field list\cr
//! 19&|mathcolon| $\RA$ |intro|\[I=|force|\,|backup|\,\.\$\,M\,\.\$\,C]&compound
//! label\cr
//! 20&|mathmath| $\RA$ |math|&simple concatenation\cr
//! 21&|mathsimp| $\RA$ |math|&simple concatenation\cr
//! 22&|mathstmt| $\RA$ |stmt|\cr
//! &\qquad\[S_2=\.\$\,M\,\.\$\,|indent|\,|break_space|\,
//! S_1\,|cancel|\,|outdent|\,|force|]&macro or type definition\cr
//! 23&|mathterminator| $\RA$ |stmt|\[S=\.\$\,M\,\.\$\,T]&statement involving
//! math\cr
//! 24&|mod_scrap(terminatorsemi)| $\RA$ |stmt|\[S=M\,T\,|force|]&module
//! like a statement\cr
//! 25&|mod_scrap| $\RA$ |simp|&module unlike a statement\cr
//! 26&|opencase_headclose| $\RA$ |math|\[M=O\,\.\$\,|cancel|\,C_1\,
//! |cancel|\,|outdent|\,\.\$\,C_2]&case in field list\cr
//! 27&|openclose| $\RA$ |math|\[M=O\,\.\\\,\.,\,C]&empty set |[]|\cr
//! 28&|openmathcase_headclose| $\RA$ |math|\cr
//! &\qquad\[M_2=O\,M_1\,\.\$\,|cancel|\,
//! C_1\,|cancel|\,|outdent|\,\.\$\,C_2]&case in field list\cr
//! 29&|openmathclose| $\RA$ |math|&parenthesized group\cr
//! 30&|openmathcolon| $\RA$ |openmath|&colon in parentheses\cr
//! 31&|openmathprocintro| $\RA$ |openmath|\[M_2=M_1\,|math_op|\,|cancel|\,
//! P\,\.\}]&|procedure| in parentheses\cr
//! 32&|openmathsemi| $\RA$ |openmath|\[M_2=M_1\,S\,\.\\\,\.,\,|opt|\,
//! \.5]&semicolon in parentheses\cr
//! 33&|openmathvar_headintro| $\RA$ |openmath|\[M_2=M_1\,|math_op|\,
//! |cancel|\,V\,\.\}]&|var| in parentheses\cr
//! 34&|openprocintro| $\RA$ |openmath|\[M=|math_op|\,|cancel|\,
//! P\,\.\}]&|procedure| in parentheses\cr
//! 35&|opensimp| $\RA$ |openmath|&convert to math mode\cr
//! 36&|openstmtclose| $\RA$ |math|\[M=O\,\.\$\,|cancel|\,S\,|cancel|\,
//! \.\$\,C]&field list\cr
//! 37&|openvar_headintro| $\RA$ |openmath|\[M=|math_op|\,|cancel|\,V\,
//! \.\}]&|var| in parentheses\cr
//! 38&|procbeginningcloseterminator| $\RA$ |stmt|\[S=P\,|cancel|\,
//! |outdent|\,B\,C\,T]&end of procedure declaration\cr
//! 39&|procstmt| $\RA$ |proc|\[P_2=P_1\,|break_space|\,S]&procedure declaration
//! grows\cr
//! 40&|record_headintrocasey| $\RA$ |casey|\[C_2=R\,I\,\sp\,|cancel|\,C_1]&
//! \&{record case} $\ldots$\cr
//! 41&|record_head| $\RA$ |case_head|\[C=|indent|\,R\,|cancel|]&other \&{record}
//! structures\cr
//! 42&|semi| $\RA$ |terminator|&semicolon after statement\cr
//! 43&|simpclose| $\RA$ |stmtclose|&end of field list\cr
//! 44&|simpcolon| $\RA$ |intro|\[I=|force|\,|backup|\,S\,C]&simple label\cr
//! 45&|simpmath| $\RA$ |math|&simple concatenation\cr
//! 46&|simpmod_scrap| $\RA$ |mod_scrap|&in emergencies\cr
//! 47&|simpsimp| $\RA$ |simp|&simple concatenation\cr
//! 48&|simpterminator| $\RA$ |stmt|&simple statement\cr
//! 49&|stmtstmt| $\RA$ |stmt|\[S_3=S_1\,|break_space|\,S_2]&adjacent
//! statements\cr
//! 50&|terminator| $\RA$ |stmt|&empty statement\cr
//! 51&|var_headbeginning| $\RA$ |stmtbeginning|&end of variable
//! declarations\cr
//! 52&|var_headmathcolon| $\RA$ |var_headintro|\[I=\.\$\,M\,\.\$\,C]&
//! variable declaration\cr
//! 53&|var_headsimpcolon| $\RA$ |var_headintro|&variable declaration\cr
//! 54&|var_headstmt| $\RA$ |var_head|\[V_2=V_1\,|break_space|\,S]&variable
//! declarations grow\cr}
//! \yskip\noindent
//! Translations are not specified here when they are simple concatenations
//! of the scraps that change. For example, the full translation of
//! `|openmathcolon| $\RA$ |openmath|' is $O_2=O_1$, $M_2=M_1C$.
//! ~~~
//!
//! The notation ‘[`simp`]\*’, in the [`exp`]-related productions above,
//! stands for a [`simp`] scrap that isn’t followed by another [`simp`].
//!
//! [`backup`]: crate::parser::BACKUP
//! [`big_force`]: crate::parser::BIG_FORCE
//! [`break_space`]: crate::parser::BREAK_SPACE
//! [`cancel`]: crate::parser::CANCEL
//! [`exp`]: crate::parser::EXP
//! [`force`]: crate::parser::FORCE
//! [`indent`]: crate::parser::INDENT
//! [`math`]: crate::parser::MATH
//! [`math_bin`]: crate::parser::MATH_BIN
//! [`math_op`]: crate::parser::MATH_OP
//! [`math_rel`]: crate::parser::MATH_REL
//! [`omega`]: crate::parser::OMEGA
//! [`open`]: crate::parser::OPEN
//! [`opt`]: crate::parser::OPT
//! [`outdent`]: crate::parser::OUTDENT
//! [`semi`]: crate::parser::SEMI
//! [`simp`]: crate::parser::SIMP
//! [`terminator`]: crate::parser::TERMINATOR

pub mod productions;
pub mod scraps;

/// Denotes the beginning of a clause.
///
/// §140
pub const ALPHA: i32 = 7;

/// Stick out one unit to the left (`\4`).
///
/// §141
pub const BACKUP: i32 = 139;

/// Denotes an incomplete compound statement to be used in horizontal mode.
///
/// §140
pub const BEGINNING: i32 = 5;

/// Like [`cancel`], also overrides spaces.
///
/// §141
///
/// [`cancel`]: crate::parser::CANCEL
pub const BIG_CANCEL: i32 = 134;

/// Forced break with additional space (`\7`).
///
/// §141
pub const BIG_FORCE: i32 = 142;

/// Optional break between statements (`\5`).
///
/// §141
pub const BREAK_SPACE: i32 = 140;

/// Overrides [`backup`], [`break_space`], [`force`], [`big_force`].
///
/// §141
///
/// [`backup`]: crate::parser::BACKUP
/// [`big_force`]: crate::parser::BIG_FORCE
/// [`break_space`]: crate::parser::BREAK_SPACE
/// [`force`]: crate::parser::FORCE
pub const CANCEL: i32 = 135;

/// `case`.
///
/// §140
pub const CASEY: i32 = 21;

/// Denotes a case statement or record heading.
///
/// §140
pub const CASE_HEAD: i32 = 17;

/// Precedes a statement after which indentation ends.
///
/// §140
pub const CLAUSE: i32 = 13;

/// Ends a parenthesis or compound statement.
///
/// §140
pub const CLOSE: i32 = 6;

/// Denotes a colon.
///
/// §140
pub const COLON: i32 = 14;

/// Precedes an `if` clause that might have a matching `else`.
///
/// §140
pub const COND: i32 = 12;

/// `else`.
///
/// §140
pub const ELSIE: i32 = 20;

/// Special sentinel token at end of list.
///
/// §141
pub const END_TRANSLATION: i32 = 143;

/// Stands for the E in a floating point constant.
///
/// §140
pub const EXP: i32 = 15;

/// Forced break between statements (`\6`).
///
/// §141
pub const FORCE: i32 = 141;

/// One more tab (`\1`).
///
/// §141
pub const INDENT: i32 = 136;

/// A statement is expected to follow this, after a space and an optional break.
///
/// §140
pub const INTRO: i32 = 3;

/// The translation should be used only in TeX math mode.
///
/// §140
pub const MATH: i32 = 2;

/// §141
pub const MATH_BIN: i32 = 131;

/// §141
pub const MATH_OP: i32 = 133;

/// §141
pub const MATH_REL: i32 = 132;

/// Denotes a module name.
///
/// §140
pub const MOD_SCRAP: i32 = 22;

/// Denotes the ending of a clause and possible comment following.
///
/// §140
pub const OMEGA: i32 = 8;

/// Denotes an incomplete parenthesized quantity to be used in math mode.
///
/// §140
pub const OPEN: i32 = 4;

/// Optional break in mid-statement (`\3`).
///
/// §141
pub const OPT: i32 = 138;

/// One less tab (`\2`).
///
/// §141
pub const OUTDENT: i32 = 137;

/// Denotes a procedure or program or function heading.
///
/// §140
pub const PROC: i32 = 16;

/// Denotes a record heading without indentation.
///
/// §140
pub const RECORD_HEAD: i32 = 18;

/// Denotes a semicolon and possible comment following it.
///
/// §140
pub const SEMI: i32 = 9;

/// The translation can be used both in horizontal mode and in math mode of TeX.
///
/// §140
pub const SIMP: i32 = 1;

/// Denotes a statement or declaration including its terminator.
///
/// §140
pub const STMT: i32 = 11;

/// Something that ends a statement or declaration.
///
/// §140
pub const TERMINATOR: i32 = 10;

/// Denotes a variable declaration heading.
///
/// §140
pub const VAR_HEAD: i32 = 19;
