//! Input stacks and states.
//!
//! Methods of [`Tex`]:
//!
//! - [`runaway`](crate::Tex::runaway): Here is a procedure that uses `scanner_status` to print a warning message when a subfile has ended, and at certain other crucial times:
//! - [`show_context`](crate::Tex::show_context): Prints where the scanner is.
//! - [`begin_token_list`](crate::Tex::begin_token_list): Here is a procedure that starts a new level of token-list input, given a token list `p` and its type `t`.
//! - [`end_token_list`](crate::Tex::end_token_list): Leave a token-list input level.
//! - [`back_input`](crate::Tex::back_input): Undoes one token of input.
//! - [`back_error`](crate::Tex::back_error): Back up one token and call `error`.
//! - [`ins_error`](crate::Tex::ins_error): Back up one inserted token and call `error`.
//! - [`begin_file_reading`](crate::Tex::begin_file_reading): The `begin_file_reading` procedure starts a new level of input for lines of characters to be read from a file, or as an insertion from the terminal.
//! - [`clear_for_error_prompt`](crate::Tex::clear_for_error_prompt): In order to keep the stack from overflowing during a long sequence of inserted ‘`\show`’ commands, the following routine removes completed error-inserted lines from memory.
//!
//! # Input stacks and states
//!
//! Part 22 of the book, §328 to §348.
//!
//! ## §328
//!
//! This implementation of
//! TeX uses two different conventions for representing sequential stacks.
//!
//! - 1\) If there is frequent access to the top entry, and if the
//! stack is essentially never empty, then the top entry is kept in a global
//! variable (even better would be a machine register), and the other entries
//! appear in the array `stack[0→(ptr-1)]`. For example, the
//! semantic stack described above is handled this way, and so is the input
//! stack that we are about to study.
//!
//! - 2\) If there is infrequent top access, the entire stack contents
//! are in the array `stack[0→(ptr-1)]`. For example, the [`save_stack`]
//! is treated this way, as we have seen.
//!
//! The state of TeX’s input mechanism appears in the input stack, whose
//! entries are records with six fields, called [`state`], [`index`], [`start`], [`loc`],
//! [`limit`], and [`name`]. This stack is maintained with
//! convention (1), so it is declared in the following way:
//!
//! ## §330
//!
//! We’ve already defined the special variable `loc==cur_input.loc_field`
//! in our discussion of basic input-output routines. The other components of
//! [`cur_input`] are defined in the same way:
//!
//! ## §331
//!
//! Let’s look more closely now at the control variables
//! ([`state`], [`index`], [`start`], [`loc`], [`limit`], [`name`]),
//! assuming that TeX is reading a line of characters that have been input
//! from some file or from the user’s terminal. There is an array called
//! [`buffer`] that acts as a stack of all lines of characters that are
//! currently being read from files, including all lines on subsidiary
//! levels of the input stack that are not yet completed. TeX will return to
//! the other lines when it is finished with the present input file.
//!
//! (Incidentally, on a machine with byte-oriented addressing, it might be
//! appropriate to combine [`buffer`] with the [`str_pool`] array,
//! letting the buffer entries grow downward from the top of the string pool
//! and checking that these two tables don’t bump into each other.)
//!
//! The line we are currently working on begins in position [`start`] of the
//! buffer; the next character we are about to read is `buffer[loc]`; and
//! [`limit`] is the location of the last character present.  If `loc>limit`,
//! the line has been completely read. Usually `buffer[limit]` is the
//! [`end_line_char`], denoting the end of a line, but this is not
//! true if the current line is an insertion that was entered on the user’s
//! terminal in response to an error message.
//!
//! The [`name`] variable is a string number that designates the name of
//! the current file, if we are reading a text file. It is zero if we
//! are reading from the terminal; it is `n+1` if we are reading from
//! input stream `n`, where `0<=n<=16`. (Input stream 16 stands for
//! an invalid stream number; in such cases the input is actually from
//! the terminal, under control of the procedure [`read_toks`].)
//! Finally `18<=name<=19` indicates that we are reading a pseudo file
//! created by the `\scantokens` command.
//!
//! The [`state`] variable has one of three values, when we are scanning such
//! files:
//!
//! ~~~text
//! \baselineskip 15pt\vbox{\halign{#\hfil\cr
//! 1) |state=mid_line| is the normal state.\cr
//! 2) |state=skip_blanks| is like |mid_line|, but blanks are ignored.\cr
//! 3) |state=new_line| is the state at the beginning of a line.\cr}}
//! ~~~
//!
//! These state values are assigned numeric codes so that if we add the state
//! code to the next character’s command code, we get distinct values. For
//! example, ‘`mid_line+spacer`’ stands for the case that a blank
//! space character occurs in the middle of a line when it is not being
//! ignored; after this case is processed, the next value of [`state`] will
//! be [`skip_blanks`].
//!
//! ## §332
//!
//! Additional information about the current line is available via the
//! [`index`] variable, which counts how many lines of characters are present
//! in the buffer below the current level. We have `index=0` when reading
//! from the terminal and prompting the user for each line; then if the user types,
//! e.g., ‘`\input paper`’, we will have `index=1` while reading
//! the file `paper.tex`. However, it does not follow that [`index`] is the
//! same as the input stack pointer, since many of the levels on the input
//! stack may come from token lists. For example, the instruction ‘`\input paper`’ might occur in a token list.
//!
//! The global variable [`in_open`] is equal to the [`index`]
//! value of the highest non-token-list level. Thus, the number of partially read
//! lines in the buffer is `in_open+1`, and we have `in_open=index`
//! when we are not reading a token list.
//!
//! If we are not currently reading from the terminal, or from an input
//! stream, we are reading from the file variable `input_file[index]`. We use
//! the notation [`terminal_input`] as a convenient abbreviation for `name=0`,
//! and `cur_file` as an abbreviation for `input_file[index]`.
//!
//! The global variable [`line`] contains the line number in the topmost
//! open file, for use in error messages. If we are not reading from
//! the terminal, `line_stack[index]` holds the line number for the
//! enclosing level, so that [`line`] can be restored when the current
//! file has been read. Line numbers should never be negative, since the
//! negative of the current line number is used to identify the user’s output
//! routine in the [`mode_line`] field of the semantic nest entries.
//!
//! If more information about the input state is needed, it can be
//! included in small arrays like those shown here. For example,
//! the current page or segment number in the input file might be
//! put into a variable `page`, maintained for enclosing levels in
//! ‘`page_stack:array[1..max_in_open] of integer`’
//! by analogy with [`line_stack`].
//!
//! ## §333
//!
//! Users of TeX sometimes forget to balance left and right braces properly,
//! and one of the ways TeX tries to spot such errors is by considering an
//! input file as broken into subfiles by control sequences that
//! are declared to be `\outer`.
//!
//! A variable called [`scanner_status`] tells TeX whether or not to complain
//! when a subfile ends. This variable has six possible values:
//!
//! - [`normal`], means that a subfile can safely end here without incident.
//!
//! - [`skipping`], means that a subfile can safely end here, but not a file,
//! because we’re reading past some conditional text that was not selected.
//!
//! - [`defining`], means that a subfile shouldn’t end now because a
//! macro is being defined.
//!
//! - [`matching`], means that a subfile shouldn’t end now because a
//! macro is being used and we are searching for the end of its arguments.
//!
//! - [`aligning`], means that a subfile shouldn’t end now because we are
//! not finished with the preamble of an `\halign` or `\valign`.
//!
//! - [`absorbing`], means that a subfile shouldn’t end now because we are
//! reading a balanced token list for `\message`, `\write`, etc.
//!
//! If the [`scanner_status`] is not [`normal`], the variable [`warning_index`] points
//! to the [`eqtb`] location for the relevant control sequence name to print
//! in an error message.
//!
//! ## §335
//!
//! However, all this discussion about input state really applies only to the
//! case that we are inputting from a file. There is another important case,
//! namely when we are currently getting input from a token list. In this case
//! `state=token_list`, and the conventions about the other state variables
//! are different:
//!
//! - [`loc`] is a pointer to the current node in the token list, i.e.,
//! the node that will be read next. If `loc=null`, the token list has been
//! fully read.
//!
//! - [`start`] points to the first node of the token list; this node
//! may or may not contain a reference count, depending on the type of token
//! list involved.
//!
//! - [`token_type`], which takes the place of [`index`] in the
//! discussion above, is a code number that explains what kind of token list
//! is being scanned.
//!
//! - [`name`] points to the [`eqtb`] address of the control sequence
//! being expanded, if the current token list is a macro.
//!
//! - [`param_start`], which takes the place of [`limit`], tells where
//! the parameters of the current macro begin in the [`param_stack`], if the
//! current token list is a macro.
//!
//! The [`token_type`] can take several values, depending on
//! where the current token list came from:
//!
//! - [`parameter`], if a parameter is being scanned;
//!
//! - [`u_template`], if the `⟨u_j⟩` part of an alignment
//! template is being scanned;
//!
//! - [`v_template`], if the `⟨v_j⟩` part of an alignment
//! template is being scanned;
//!
//! - [`backed_up`], if the token list being scanned has been inserted as
//! ‘to be read again’;
//!
//! - [`inserted`], if the token list being scanned has been inserted as
//! the text expansion of a `\count` or similar variable;
//!
//! - [`macro`], if a user-defined control sequence is being scanned;
//!
//! - [`output_text`], if an `\output` routine is being scanned;
//!
//! - [`every_par_text`], if the text of `\everypar` is being scanned;
//!
//! - [`every_math_text`], if the text of `\everymath` is being scanned;
//!
//! - [`every_display_text`], if the text of `\everydisplay` is being scanned;
//!
//! - [`every_hbox_text`], if the text of `\everyhbox` is being scanned;
//!
//! - [`every_vbox_text`], if the text of `\everyvbox` is being scanned;
//!
//! - [`every_job_text`], if the text of `\everyjob` is being scanned;
//!
//! - [`every_cr_text`], if the text of `\everycr` is being scanned;
//!
//! - [`mark_text`], if the text of a `\mark` is being scanned;
//!
//! - [`write_text`], if the text of a `\write` is being scanned.
//!
//! The codes for [`output_text`], [`every_par_text`], etc., are equal to a constant
//! plus the corresponding codes for token list parameters [`output_routine_loc`],
//! [`every_par_loc`], etc.  The token list begins with a reference count if and
//! only if `token_type>=macro`.
//!
//! Since e-TeX’s additional token list parameters precede [`toks_base`], the
//! corresponding token types must precede [`write_text`].
//!
//! ## §336
//!
//! The [`param_stack`] is an auxiliary array used to hold pointers to the token
//! lists for parameters at the current level and subsidiary levels of input.
//! This stack is maintained with convention (2), and it grows at a different
//! rate from the others.
//!
//! ## §337
//!
//! The input routines must also interact with the processing of
//! `\halign` and `\valign`, since the appearance of tab marks and
//! `\cr` in certain places is supposed to trigger the beginning of special
//! `⟨v_j⟩` template text in the scanner. This magic is accomplished by an
//! [`align_state`] variable that is increased by 1 when a ‘`{`’ is
//! scanned and decreased by 1 when a ‘`}`’ is scanned. The [`align_state`]
//! is nonzero during the `⟨u_j⟩` template, after which it is set to zero; the
//! `⟨v_j⟩` template begins when a tab mark or `\cr` occurs at a time that
//! `align_state=0`.
//!
//! ## §338
//!
//! Thus, the “current input state” can be very complicated indeed; there
//! can be many levels and each level can arise in a variety of ways. The
//! [`show_context`] procedure, which is used by TeX’s error-reporting routine to
//! print out the current input state on all levels down to the most recent
//! line of characters from an input file, illustrates most of these conventions.
//! The global variable [`base_ptr`] contains the lowest level that was
//! displayed by this procedure.
//!
//! ## §341
//!
//! This routine should be changed, if necessary, to give the best possible
//! indication of where the current line resides in the input file.
//! For example, on some systems it is best to print both a page and line number.
//!
//! ## §343
//!
//! Here it is necessary to explain a little trick. We don’t want to store a long
//! string that corresponds to a token list, because that string might take up
//! lots of memory; and we are printing during a time when an error message is
//! being given, so we dare not do anything that might overflow one of TeX’s
//! tables. So ‘pseudoprinting’ is the answer: We enter a mode of printing
//! that stores characters into a buffer of length [`error_line`], where character
//! `k+1` is placed into `trick_buf[k mod error_line]` if
//! `k<trick_count`, otherwise character `k` is dropped. Initially we set
//! `tally:=0` and `trick_count:=1000000`; then when we reach the
//! point where transition from line 1 to line 2 should occur, we
//! set `first_count:=tally` and `trick_count:=(error_line, tally+1+error_line-half_error_line)`. At the end of the
//! pseudoprinting, the values of [`first_count`], [`tally`], and
//! [`trick_count`] give us all the information we need to print the two lines,
//! and all of the necessary text is in [`trick_buf`].
//!
//! Namely, let `l` be the length of the descriptive information that appears
//! on the first line. The length of the context information gathered for that
//! line is `k=first_count`, and the length of the context information
//! gathered for line 2 is `m=min(tally, trick_count)-k`. If `l+k<=h`,
//! where `h=half_error_line`, we print `trick_buf[0..k-1]` after the
//! descriptive information on line 1, and set `n:=l+k`; here `n` is the
//! length of line 1. If `l+k>h`, some cropping is necessary, so we set `n:=h`
//! and print ‘`...`’ followed by
//!
//! ~~~text
//! trick_buf[(l+k-h+3)..k-1],
//! ~~~
//!
//! where subscripts of [`trick_buf`] are circular modulo [`error_line`]. The
//! second line consists of `n` spaces followed by `trick_buf[k..(k+m-1)]`,
//! unless `n+m>error_line`; in the latter case, further cropping is done.
//! This is easier to program than to explain.
//!
//! ## §344
//!
//! The following code sets up the print routines so that they will gather
//! the desired information.
//!
//! ## §345
//!
//! And the following code uses the information after it has been gathered.
//!
//! ## §346
//!
//! But the trick is distracting us from our current goal, which is to
//! understand the input state. So let’s concentrate on the data structures that
//! are being pseudoprinted as we finish up the [`show_context`] procedure.
//!
//! ## §348
//!
//! Here is the missing piece of [`show_token_list`] that is activated when the
//! token beginning line 2 is about to be shown:
//!
//! # Maintaining the input stacks
//!
//! Part 23 of the book, §349 to §359.
//!
//! ## §349
//!
//! The following subroutines change the input status in commonly needed ways.
//!
//! First comes `push_input`, which stores the current state and creates a
//! new level (having, initially, the same properties as the old).
//!
//! ## §350
//!
//! And of course what goes up must come down.
//!
//! ## §359
//!
//! To get TeX’s whole input mechanism going, we perform the following
//! actions.
//!
//! [`absorbing`]: crate::input::ABSORBING
//! [`align_state`]: field@crate::input::Input::align_state
//! [`aligning`]: crate::input::ALIGNING
//! [`backed_up`]: crate::input::BACKED_UP
//! [`base_ptr`]: field@crate::input::Input::base_ptr
//! [`buffer`]: field@crate::input::Input::buffer
//! [`cur_input`]: field@crate::input::Input::cur_input
//! [`defining`]: crate::input::DEFINING
//! [`end_line_char`]: crate::equivalents::Equivalents::end_line_char
//! [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
//! [`error_line`]: crate::config::ERROR_LINE
//! [`every_cr_text`]: crate::input::EVERY_CR_TEXT
//! [`every_display_text`]: crate::input::EVERY_DISPLAY_TEXT
//! [`every_hbox_text`]: crate::input::EVERY_HBOX_TEXT
//! [`every_job_text`]: crate::input::EVERY_JOB_TEXT
//! [`every_math_text`]: crate::input::EVERY_MATH_TEXT
//! [`every_par_loc`]: crate::equivalents::EVERY_PAR_LOC
//! [`every_par_text`]: crate::input::EVERY_PAR_TEXT
//! [`every_vbox_text`]: crate::input::EVERY_VBOX_TEXT
//! [`first_count`]: field@crate::print::Printer::first_count
//! [`in_open`]: field@crate::input::Input::in_open
//! [`index`]: crate::input::Input::index
//! [`inserted`]: crate::input::INSERTED
//! [`limit`]: crate::input::Input::limit
//! [`line`]: field@crate::input::Input::line
//! [`line_stack`]: field@crate::input::Input::line_stack
//! [`loc`]: crate::input::Input::loc
//! [`macro`]: crate::input::MACRO
//! [`mark_text`]: crate::input::MARK_TEXT
//! [`matching`]: crate::input::MATCHING
//! [`mode_line`]: crate::modes::SemanticNest::mode_line
//! [`name`]: crate::input::Input::name
//! [`normal`]: crate::memory::nodes::NORMAL
//! [`output_routine_loc`]: crate::equivalents::OUTPUT_ROUTINE_LOC
//! [`output_text`]: crate::input::OUTPUT_TEXT
//! [`param_stack`]: field@crate::input::Input::param_stack
//! [`param_start`]: crate::input::Input::param_start
//! [`parameter`]: crate::input::PARAMETER
//! [`read_toks`]: crate::Tex::read_toks
//! [`save_stack`]: field@crate::equivalents::groups::Groups::save_stack
//! [`scanner_status`]: field@crate::input::Input::scanner_status
//! [`show_context`]: crate::Tex::show_context
//! [`show_token_list`]: crate::Tex::show_token_list
//! [`skip_blanks`]: crate::input::SKIP_BLANKS
//! [`skipping`]: crate::input::SKIPPING
//! [`start`]: crate::input::Input::start
//! [`state`]: crate::input::Input::state
//! [`str_pool`]: field@crate::strings::StringPool::str_pool
//! [`tally`]: field@crate::print::Printer::tally
//! [`terminal_input`]: crate::input::Input::terminal_input
//! [`token_type`]: crate::input::Input::token_type
//! [`toks_base`]: crate::equivalents::TOKS_BASE
//! [`trick_buf`]: field@crate::print::Printer::trick_buf
//! [`trick_count`]: field@crate::print::Printer::trick_count
//! [`u_template`]: crate::input::U_TEMPLATE
//! [`v_template`]: crate::input::V_TEMPLATE
//! [`warning_index`]: field@crate::input::Input::warning_index
//! [`write_text`]: crate::input::WRITE_TEXT

use crate::Tex;
use crate::config::{BUF_SIZE, ERROR_LINE, HALF_ERROR_LINE, MAX_IN_OPEN, STACK_SIZE};
use crate::strings::StrNumber;
use crate::print::{PSEUDO, Selector};
use crate::errors::Exit;
use crate::memory::{Memory, Pointer};
use crate::memory::tokens::{LEFT_BRACE_LIMIT, RIGHT_BRACE_LIMIT};
use crate::commands::{ASSIGN_TOKS, CurCmd};
use crate::input::files::a_close;
use crate::etex::Etex;
use pascal_rt::{TextFile, Zero, boxed, code, take, zero};

pub mod files;
pub mod names;
pub mod lexer;
pub mod expand;
pub mod conditionals;
pub mod scan;
pub mod toks;

/// [`scanner_status`] when reading a balanced text.
///
/// §333
///
/// [`scanner_status`]: field@crate::input::Input::scanner_status
pub const ABSORBING: ScannerStatus = ScannerStatus(5);

/// [`scanner_status`] when reading an alignment preamble.
///
/// §333
///
/// [`scanner_status`]: field@crate::input::Input::scanner_status
pub const ALIGNING: ScannerStatus = ScannerStatus(4);

/// [`token_type`] code for text to be reread.
///
/// §335
///
/// [`token_type`]: crate::input::Input::token_type
pub const BACKED_UP: TokenType = TokenType(3);

/// [`scanner_status`] when reading a macro definition.
///
/// §333
///
/// [`scanner_status`]: field@crate::input::Input::scanner_status
pub const DEFINING: ScannerStatus = ScannerStatus(2);

/// [`token_type`] code for `\everycr`.
///
/// §335
///
/// [`token_type`]: crate::input::Input::token_type
pub const EVERY_CR_TEXT: TokenType = TokenType(13);

/// [`token_type`] code for `\everydisplay`.
///
/// §335
///
/// [`token_type`]: crate::input::Input::token_type
pub const EVERY_DISPLAY_TEXT: TokenType = TokenType(9);

/// [`token_type`] code for `\everyeof`.
///
/// §335
///
/// [`token_type`]: crate::input::Input::token_type
pub const EVERY_EOF_TEXT: TokenType = TokenType(19);

/// [`token_type`] code for `\everyhbox`.
///
/// §335
///
/// [`token_type`]: crate::input::Input::token_type
pub const EVERY_HBOX_TEXT: TokenType = TokenType(10);

/// [`token_type`] code for `\everyjob`.
///
/// §335
///
/// [`token_type`]: crate::input::Input::token_type
pub const EVERY_JOB_TEXT: TokenType = TokenType(12);

/// [`token_type`] code for `\everymath`.
///
/// §335
///
/// [`token_type`]: crate::input::Input::token_type
pub const EVERY_MATH_TEXT: TokenType = TokenType(8);

/// [`token_type`] code for `\everypar`.
///
/// §335
///
/// [`token_type`]: crate::input::Input::token_type
pub const EVERY_PAR_TEXT: TokenType = TokenType(7);

/// [`token_type`] code for `\everyvbox`.
///
/// §335
///
/// [`token_type`]: crate::input::Input::token_type
pub const EVERY_VBOX_TEXT: TokenType = TokenType(11);

/// [`token_type`] code for inserted texts.
///
/// §335
///
/// [`token_type`]: crate::input::Input::token_type
pub const INSERTED: TokenType = TokenType(4);

/// [`token_type`] code for defined control sequences.
///
/// §335
///
/// [`token_type`]: crate::input::Input::token_type
pub const MACRO: TokenType = TokenType(5);

/// [`token_type`] code for `\topmark`, etc.
///
/// §335
///
/// [`token_type`]: crate::input::Input::token_type
pub const MARK_TEXT: TokenType = TokenType(14);

/// [`scanner_status`] when reading macro arguments.
///
/// §333
///
/// [`scanner_status`]: field@crate::input::Input::scanner_status
pub const MATCHING: ScannerStatus = ScannerStatus(3);

/// [`state`] code when scanning a line of characters.
///
/// §331
///
/// [`state`]: crate::input::Input::state
pub const MID_LINE: State = State(1);

/// [`state`] code at start of line.
///
/// §331
///
/// [`state`]: crate::input::Input::state
pub const NEW_LINE: State = State(33);

/// [`token_type`] code for output routines.
///
/// §335
///
/// [`token_type`]: crate::input::Input::token_type
pub const OUTPUT_TEXT: TokenType = TokenType(6);

/// [`token_type`] code for parameter.
///
/// §335
///
/// [`token_type`]: crate::input::Input::token_type
pub const PARAMETER: TokenType = TokenType(0);

/// [`scanner_status`] when passing conditional text.
///
/// §333
///
/// [`scanner_status`]: field@crate::input::Input::scanner_status
pub const SKIPPING: ScannerStatus = ScannerStatus(1);

/// [`state`] code when ignoring blanks.
///
/// §331
///
/// [`state`]: crate::input::Input::state
pub const SKIP_BLANKS: State = State(17);

/// [`state`] code when scanning a token list.
///
/// §335
///
/// [`state`]: crate::input::Input::state
pub const TOKEN_LIST: State = State(0);

/// [`token_type`] code for `⟨u_j⟩` template.
///
/// §335
///
/// [`token_type`]: crate::input::Input::token_type
pub const U_TEMPLATE: TokenType = TokenType(1);

/// [`token_type`] code for `⟨v_j⟩` template.
///
/// §335
///
/// [`token_type`]: crate::input::Input::token_type
pub const V_TEMPLATE: TokenType = TokenType(2);

/// [`token_type`] code for `\write`.
///
/// §335
///
/// [`token_type`]: crate::input::Input::token_type
pub const WRITE_TEXT: TokenType = TokenType(20);

/// Can a subfile end now?
///
/// §333
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ScannerStatus(pub i32);

code!(ScannerStatus);

/// Current scanner state.
///
/// §330
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct State(pub i32);

code!(State);

/// Type of current token list.
///
/// §335
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TokenType(pub i32);

code!(TokenType);

/// §328
#[derive(Clone, Copy)]
pub struct InStateRecord {
    pub state_field: State,
    pub index_field: i32,
    pub start_field: i32,
    pub loc_field: i32,
    pub limit_field: i32,
    pub name_field: i32,
}

impl Zero for InStateRecord {
    fn zero() -> Self {
        InStateRecord {
            state_field: State(0),
            index_field: 0,
            start_field: 0,
            loc_field: 0,
            limit_field: 0,
            name_field: 0,
        }
    }
}

/// Input stacks and states.
pub struct Input {
    /// The terminal as an input file.
    ///
    /// §38
    pub term_in: TextFile,
    /// Lines of characters being read.
    ///
    /// §36
    pub buffer: Box<[u8]>,
    /// The first unused position in [`buffer`].
    ///
    /// §36
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub first: i32,
    /// End of the line just input to [`buffer`].
    ///
    /// §36
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub last: i32,
    /// Largest index used in [`buffer`].
    ///
    /// §36
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub max_buf_stack: i32,
    /// Current command set by [`get_next`].
    ///
    /// §325
    ///
    /// [`get_next`]: crate::Tex::get_next
    pub cur_cmd: CurCmd,
    /// Operand of current command.
    ///
    /// §325
    pub cur_chr: i32,
    /// Control sequence found here, zero if none found.
    ///
    /// §325
    pub cur_cs: Pointer,
    /// Packed representative of [`cur_cmd`] and [`cur_chr`].
    ///
    /// §325
    ///
    /// [`cur_chr`]: field@crate::input::Input::cur_chr
    /// [`cur_cmd`]: field@crate::input::Input::cur_cmd
    pub cur_tok: i32,
    /// Location of ‘`\par`’ in [`eqtb`].
    ///
    /// §361
    ///
    /// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
    pub par_loc: Pointer,
    /// Token representing ‘`\par`’.
    ///
    /// §361
    pub par_token: i32,
    /// Should the next `\input` be aborted early?
    ///
    /// §389
    pub force_eof: bool,
    /// Used for `\read`.
    ///
    /// §512
    pub read_file: Box<[TextFile]>,
    /// State of `read_file[n]`.
    ///
    /// §512
    pub read_open: Box<[u8]>,
    /// §329
    pub input_stack: Box<[InStateRecord]>,
    /// First unused location of [`input_stack`].
    ///
    /// §329
    ///
    /// [`input_stack`]: field@crate::input::Input::input_stack
    pub input_ptr: i32,
    /// Largest value of [`input_ptr`] when pushing.
    ///
    /// §329
    ///
    /// [`input_ptr`]: field@crate::input::Input::input_ptr
    pub max_in_stack: i32,
    /// The “top” input state, according to convention (1).
    ///
    /// §329
    pub cur_input: InStateRecord,
    /// The number of lines in the buffer, less one.
    ///
    /// §332
    pub in_open: i32,
    /// The number of open text files.
    ///
    /// §332
    pub open_parens: i32,
    /// §332
    pub input_file: Box<[TextFile]>,
    /// Current line number in the current source file.
    ///
    /// §332
    pub line: i32,
    /// §332
    pub line_stack: Box<[i32]>,
    /// Can a subfile end now?
    ///
    /// §333
    pub scanner_status: ScannerStatus,
    /// Identifier relevant to non-[`normal`] scanner status.
    ///
    /// §333
    ///
    /// [`normal`]: crate::memory::nodes::NORMAL
    pub warning_index: Pointer,
    /// Reference count of token list being defined.
    ///
    /// §333
    pub def_ref: Pointer,
    /// Token list pointers for parameters.
    ///
    /// §336
    pub param_stack: Box<[Pointer]>,
    /// First unused entry in [`param_stack`].
    ///
    /// §336
    ///
    /// [`param_stack`]: field@crate::input::Input::param_stack
    pub param_ptr: i32,
    /// Largest value of [`param_ptr`], will be `<=param_size+9`.
    ///
    /// §336
    ///
    /// [`param_ptr`]: field@crate::input::Input::param_ptr
    pub max_param_stack: i32,
    /// Group level with respect to current alignment.
    ///
    /// §337
    pub align_state: i32,
    /// Shallowest level shown by [`show_context`].
    ///
    /// §338
    ///
    /// [`show_context`]: crate::Tex::show_context
    pub base_ptr: i32,
}

impl Default for Input {
    fn default() -> Self {
        Input {
            term_in: zero(),
            buffer: boxed(200001),
            first: 0,
            last: 0,
            max_buf_stack: 0,
            cur_cmd: CurCmd(0),
            cur_chr: 0,
            cur_cs: Pointer(0),
            cur_tok: 0,
            par_loc: Pointer(0),
            par_token: 0,
            force_eof: false,
            read_file: boxed(16),
            read_open: boxed(17),
            input_stack: boxed(10001),
            input_ptr: 0,
            max_in_stack: 0,
            cur_input: zero(),
            in_open: 0,
            open_parens: 0,
            input_file: boxed(15),
            line: 0,
            line_stack: boxed(15),
            scanner_status: ScannerStatus(0),
            warning_index: Pointer(0),
            def_ref: Pointer(0),
            param_stack: boxed(20001),
            param_ptr: 0,
            max_param_stack: 0,
            align_state: 0,
            base_ptr: 0,
        }
    }
}

impl Input {
    /// Current scanner state.
    ///
    /// §330
    pub fn state(&self) -> State {
        self.cur_input.state_field
    }

    /// Current scanner state.
    ///
    /// §330
    pub fn set_state(&mut self, v: State) {
        self.cur_input.state_field = v;
    }

    /// Reference for buffer information.
    ///
    /// §330
    pub fn index(&self) -> i32 {
        self.cur_input.index_field
    }

    /// Reference for buffer information.
    ///
    /// §330
    pub fn set_index(&mut self, v: i32) {
        self.cur_input.index_field = v;
    }

    /// Starting position in [`buffer`].
    ///
    /// §330
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub fn start(&self) -> i32 {
        self.cur_input.start_field
    }

    /// Starting position in [`buffer`].
    ///
    /// §330
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub fn set_start(&mut self, v: i32) {
        self.cur_input.start_field = v;
    }

    /// End of current line in [`buffer`].
    ///
    /// §330
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub fn limit(&self) -> i32 {
        self.cur_input.limit_field
    }

    /// End of current line in [`buffer`].
    ///
    /// §330
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub fn set_limit(&mut self, v: i32) {
        self.cur_input.limit_field = v;
    }

    /// Name of the current file.
    ///
    /// §330
    pub fn name(&self) -> i32 {
        self.cur_input.name_field
    }

    /// Name of the current file.
    ///
    /// §330
    pub fn set_name(&mut self, v: i32) {
        self.cur_input.name_field = v;
    }

    /// Are we reading from the terminal?
    ///
    /// §332
    pub fn terminal_input(&self) -> bool {
        self.name() == 0
    }

    /// Type of current token list.
    ///
    /// §335
    pub fn token_type(&self) -> TokenType {
        TokenType(self.index())
    }

    /// Type of current token list.
    ///
    /// §335
    pub fn set_token_type(&mut self, v: TokenType) {
        self.set_index(v.0);
    }

    /// Base of macro parameters in [`param_stack`].
    ///
    /// §335
    ///
    /// [`param_stack`]: field@crate::input::Input::param_stack
    pub fn param_start(&self) -> i32 {
        self.limit()
    }

    /// Base of macro parameters in [`param_stack`].
    ///
    /// §335
    ///
    /// [`param_stack`]: field@crate::input::Input::param_stack
    pub fn set_param_start(&mut self, v: i32) {
        self.set_limit(v);
    }

    /// Conversely, the variables must be downdated when such a level of input
    /// is finished:
    ///
    /// §357
    pub fn end_file_reading(&mut self, etex: &mut Etex, memory: &mut Memory) {
        self.first = self.start();
        self.line = self.line_stack[(self.index() - 1) as usize];
        if self.name() == 18 || self.name() == 19 {
            etex.pseudo_close(memory);
        } else if self.name() > 17 {
            let mut t0 = take(&mut self.input_file[(self.index() - 1) as usize]);
            let r1 = a_close(&mut t0);
            self.input_file[(self.index() - 1) as usize] = t0;
            r1;
        }
        self.input_ptr -= 1;
        self.cur_input = self.input_stack[self.input_ptr as usize];
        self.in_open -= 1;
    }
}

/// # Input stacks and states
///
/// See [`input`](crate::input).
impl Tex {
    /// Here is a procedure that uses [`scanner_status`] to print a warning message
    /// when a subfile has ended, and at certain other crucial times:
    ///
    /// §334
    ///
    /// [`scanner_status`]: field@crate::input::Input::scanner_status
    pub fn runaway(&mut self) {
        let mut p: Pointer = Pointer(0);
        if self.input.scanner_status > SKIPPING {
            self.printer
                .print_nl(StrNumber(644), &mut self.equivalents, &mut self.strings);
            match self.input.scanner_status {
                DEFINING => {
                    self.printer.print(645, &mut self.equivalents, &mut self.strings);
                    p = self.input.def_ref;
                }
                MATCHING => {
                    self.printer.print(646, &mut self.equivalents, &mut self.strings);
                    p = Pointer(4999996);
                }
                ALIGNING => {
                    self.printer.print(647, &mut self.equivalents, &mut self.strings);
                    p = Pointer(4999995);
                }
                ABSORBING => {
                    self.printer.print(648, &mut self.equivalents, &mut self.strings);
                    p = self.input.def_ref;
                }
                _ => {}
            };
            self.printer.print_char(63, &mut self.equivalents, &mut self.strings);
            self.printer.print_ln();
            self.show_token_list(self.memory.link(p).0, 0, ERROR_LINE - 10);
        }
    }

    /// Prints where the scanner is.
    ///
    /// The status at each level is indicated by printing two lines, where the first
    /// line indicates what was read so far and the second line shows what remains
    /// to be read. The context is cropped, if necessary, so that the first line
    /// contains at most [`half_error_line`] characters, and the second contains
    /// at most [`error_line`]. Non-current input levels whose [`token_type`] is
    /// ‘[`backed_up`]’ are shown only if they have not been fully read.
    ///
    /// §339
    ///
    /// [`backed_up`]: crate::input::BACKED_UP
    /// [`error_line`]: crate::config::ERROR_LINE
    /// [`half_error_line`]: crate::config::HALF_ERROR_LINE
    /// [`token_type`]: crate::input::Input::token_type
    pub fn show_context(&mut self) {
        let mut old_setting: Selector = Selector(0);
        let mut nn: i32 = 0;
        let mut bottom_line: bool = false;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut l: i32 = 0;
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        self.input.base_ptr = self.input.input_ptr;
        self.input.input_stack[self.input.base_ptr as usize] = self.input.cur_input;
        nn = -1;
        bottom_line = false;
        'l30: loop {
            self.input.cur_input = self.input.input_stack[self.input.base_ptr as usize];
            if self.input.state() != TOKEN_LIST {
                if self.input.name() > 19 || self.input.base_ptr == 0 {
                    bottom_line = true;
                }
            }
            if self.input.base_ptr == self.input.input_ptr || bottom_line
                || nn < self.equivalents.error_context_lines()
            {
                if self.input.base_ptr == self.input.input_ptr
                    || self.input.state() != TOKEN_LIST
                    || self.input.token_type() != BACKED_UP || self.input.loc() != 0
                {
                    self.printer.tally = 0;
                    old_setting = self.printer.selector;
                    if self.input.state() != TOKEN_LIST {
                        if self.input.name() <= 17 {
                            if self.input.terminal_input() {
                                if self.input.base_ptr == 0 {
                                    self.printer
                                        .print_nl(
                                            StrNumber(649),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                } else {
                                    self.printer
                                        .print_nl(
                                            StrNumber(650),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                };
                            } else {
                                self.printer
                                    .print_nl(
                                        StrNumber(651),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                if self.input.name() == 17 {
                                    self.printer
                                        .print_char(42, &mut self.equivalents, &mut self.strings);
                                } else {
                                    self.printer
                                        .print_int(
                                            self.input.name() - 1,
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                };
                                self.printer
                                    .print_char(62, &mut self.equivalents, &mut self.strings);
                            };
                        } else {
                            self.printer
                                .print_nl(
                                    StrNumber(652),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            if self.input.index() == self.input.in_open {
                                self.printer
                                    .print_int(
                                        self.input.line,
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            } else {
                                self.printer
                                    .print_int(
                                        self
                                            .input
                                            .line_stack[(self.input.index() + 1 - 1) as usize],
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            };
                        };
                        self.printer
                            .print_char(32, &mut self.equivalents, &mut self.strings);
                        l = self.printer.tally;
                        self.printer.tally = 0;
                        self.printer.selector = PSEUDO;
                        self.printer.trick_count = 1000000;
                        if self.input.buffer[self.input.limit() as usize] as i32
                            == self.equivalents.end_line_char()
                        {
                            j = self.input.limit();
                        } else {
                            j = self.input.limit() + 1;
                        };
                        if j > 0 {
                            for i0 in self.input.start()..=j - 1 {
                                i = i0;
                                if i == self.input.loc() {
                                    self.printer.first_count = self.printer.tally;
                                    self.printer.trick_count = self.printer.tally + 1
                                        + ERROR_LINE - HALF_ERROR_LINE;
                                    if self.printer.trick_count < ERROR_LINE {
                                        self.printer.trick_count = ERROR_LINE;
                                    }
                                }
                                self.printer
                                    .print(
                                        self.input.buffer[i as usize] as i32,
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                        }
                    } else {
                        match self.input.token_type() {
                            PARAMETER => {
                                self.printer
                                    .print_nl(
                                        StrNumber(653),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            U_TEMPLATE | V_TEMPLATE => {
                                self.printer
                                    .print_nl(
                                        StrNumber(654),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            BACKED_UP => {
                                if self.input.loc() == 0 {
                                    self.printer
                                        .print_nl(
                                            StrNumber(655),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                } else {
                                    self.printer
                                        .print_nl(
                                            StrNumber(656),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                };
                            }
                            INSERTED => {
                                self.printer
                                    .print_nl(
                                        StrNumber(657),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            MACRO => {
                                self.printer.print_ln();
                                self.strings
                                    .print_cs(
                                        self.input.name(),
                                        &mut self.equivalents,
                                        &mut self.printer,
                                    );
                            }
                            OUTPUT_TEXT => {
                                self.printer
                                    .print_nl(
                                        StrNumber(658),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            EVERY_PAR_TEXT => {
                                self.printer
                                    .print_nl(
                                        StrNumber(659),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            EVERY_MATH_TEXT => {
                                self.printer
                                    .print_nl(
                                        StrNumber(660),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            EVERY_DISPLAY_TEXT => {
                                self.printer
                                    .print_nl(
                                        StrNumber(661),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            EVERY_HBOX_TEXT => {
                                self.printer
                                    .print_nl(
                                        StrNumber(662),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            EVERY_VBOX_TEXT => {
                                self.printer
                                    .print_nl(
                                        StrNumber(663),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            EVERY_JOB_TEXT => {
                                self.printer
                                    .print_nl(
                                        StrNumber(664),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            EVERY_CR_TEXT => {
                                self.printer
                                    .print_nl(
                                        StrNumber(665),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            MARK_TEXT => {
                                self.printer
                                    .print_nl(
                                        StrNumber(666),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            EVERY_EOF_TEXT => {
                                self.printer
                                    .print_nl(
                                        StrNumber(667),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            WRITE_TEXT => {
                                self.printer
                                    .print_nl(
                                        StrNumber(668),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            _ => {
                                self.printer
                                    .print_nl(
                                        StrNumber(63),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                        };
                        l = self.printer.tally;
                        self.printer.tally = 0;
                        self.printer.selector = PSEUDO;
                        self.printer.trick_count = 1000000;
                        if self.input.token_type() < MACRO {
                            self.show_token_list(
                                self.input.start(),
                                self.input.loc(),
                                100000,
                            );
                        } else {
                            self.show_token_list(
                                self.memory.link(Pointer(self.input.start())).0,
                                self.input.loc(),
                                100000,
                            );
                        };
                    };
                    self.printer.selector = old_setting;
                    if self.printer.trick_count == 1000000 {
                        self.printer.first_count = self.printer.tally;
                        self.printer.trick_count = self.printer.tally + 1 + ERROR_LINE
                            - HALF_ERROR_LINE;
                        if self.printer.trick_count < ERROR_LINE {
                            self.printer.trick_count = ERROR_LINE;
                        }
                    }
                    if self.printer.tally < self.printer.trick_count {
                        m = self.printer.tally - self.printer.first_count;
                    } else {
                        m = self.printer.trick_count - self.printer.first_count;
                    };
                    if l + self.printer.first_count <= HALF_ERROR_LINE {
                        p = 0;
                        n = l + self.printer.first_count;
                    } else {
                        self.printer
                            .print(279, &mut self.equivalents, &mut self.strings);
                        p = l + self.printer.first_count - HALF_ERROR_LINE + 3;
                        n = HALF_ERROR_LINE;
                    };
                    for i1 in p..=self.printer.first_count - 1 {
                        q = i1;
                        self.printer
                            .print_char(
                                self.printer.trick_buf[(q % ERROR_LINE) as usize] as i32,
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    self.printer.print_ln();
                    for i2 in 1..=n {
                        q = i2;
                        self.printer
                            .print_char(32, &mut self.equivalents, &mut self.strings);
                    }
                    if m + n <= ERROR_LINE {
                        p = self.printer.first_count + m;
                    } else {
                        p = self.printer.first_count + (ERROR_LINE - n - 3);
                    };
                    for i3 in self.printer.first_count..=p - 1 {
                        q = i3;
                        self.printer
                            .print_char(
                                self.printer.trick_buf[(q % ERROR_LINE) as usize] as i32,
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    if m + n > ERROR_LINE {
                        self.printer
                            .print(279, &mut self.equivalents, &mut self.strings);
                    }
                    nn += 1;
                }
            } else if nn == self.equivalents.error_context_lines() {
                self.printer
                    .print_nl(StrNumber(279), &mut self.equivalents, &mut self.strings);
                nn += 1;
            }
            if bottom_line {
                break 'l30;
            }
            self.input.base_ptr -= 1;
        };
        self.input.cur_input = self.input.input_stack[self.input.input_ptr as usize];
    }

    /// Here is a procedure that starts a new level of token-list input, given
    /// a token list `p` and its type `t`. If `t=macro`, the calling routine should
    /// set [`name`] and [`loc`].
    ///
    /// §351
    ///
    /// [`loc`]: crate::input::Input::loc
    /// [`name`]: crate::input::Input::name
    pub fn begin_token_list(
        &mut self,
        mut p: Pointer,
        mut t: TokenType,
    ) -> Result<(), Exit> {
        if self.input.input_ptr > self.input.max_in_stack {
            self.input.max_in_stack = self.input.input_ptr;
            if self.input.input_ptr == STACK_SIZE {
                return Err(Exit::Overflow(StrNumber(669), STACK_SIZE));
            }
        }
        self.input.input_stack[self.input.input_ptr as usize] = self.input.cur_input;
        self.input.input_ptr += 1;
        self.input.set_state(TOKEN_LIST);
        self.input.set_start(p.0);
        self.input.set_token_type(t);
        if t >= MACRO {
            self.memory.set_token_ref_count(p.0, self.memory.token_ref_count(p.0) + 1);
            if t == MACRO {
                self.input.set_param_start(self.input.param_ptr);
            } else {
                self.input.set_loc(self.memory.link(p).0);
                if self.equivalents.tracing_macros() > 1 {
                    self.equivalents
                        .begin_diagnostic(&mut self.errors, &mut self.printer);
                    self.printer
                        .print_nl(
                            StrNumber(347),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    match t {
                        MARK_TEXT => {
                            self.printer
                                .print_esc(
                                    StrNumber(362),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        }
                        WRITE_TEXT => {
                            self.printer
                                .print_esc(
                                    StrNumber(670),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        }
                        _ => {
                            self.print_cmd_chr(ASSIGN_TOKS, t.0 + 627153);
                        }
                    };
                    self.printer.print(630, &mut self.equivalents, &mut self.strings);
                    self.token_show(p);
                    self.equivalents
                        .end_diagnostic(false, &mut self.printer, &mut self.strings);
                }
            };
        } else {
            self.input.set_loc(p.0);
        };
        Ok(())
    }

    /// Leave a token-list input level.
    ///
    /// When a token list has been fully scanned, the following computations
    /// should be done as we leave that level of input. The [`token_type`] tends
    /// to be equal to either [`backed_up`] or [`inserted`] about 2/3 of the time.
    ///
    /// §352
    ///
    /// [`backed_up`]: crate::input::BACKED_UP
    /// [`inserted`]: crate::input::INSERTED
    /// [`token_type`]: crate::input::Input::token_type
    pub fn end_token_list(&mut self) -> Result<(), Exit> {
        if self.input.token_type() >= BACKED_UP {
            if self.input.token_type() <= INSERTED {
                self.memory.flush_list(Pointer(self.input.start()));
            } else {
                self.memory.delete_token_ref(Pointer(self.input.start()));
                if self.input.token_type() == MACRO {
                    while self.input.param_ptr > self.input.param_start() {
                        self.input.param_ptr -= 1;
                        self.memory
                            .flush_list(
                                self.input.param_stack[self.input.param_ptr as usize],
                            );
                    }
                }
            };
        } else if self.input.token_type() == U_TEMPLATE {
            if self.input.align_state > 500000 {
                self.input.align_state = 0;
            } else {
                return Err(Exit::FatalError(StrNumber(671)));
            };
        }
        self.input.input_ptr -= 1;
        self.input.cur_input = self.input.input_stack[self.input.input_ptr as usize];
        if self.errors.interrupt != 0 {
            self.pause_for_instructions()?;
        }
        Ok(())
    }

    /// Undoes one token of input.
    ///
    /// Sometimes TeX has read too far and wants to “unscan” what it has
    /// seen. The `back_input` procedure takes care of this by putting the token
    /// just scanned back into the input stream, ready to be read again. This
    /// procedure can be used only if [`cur_tok`] represents the token to be
    /// replaced. Some applications of TeX use this procedure a lot,
    /// so it has been slightly optimized for speed.
    ///
    /// §353
    ///
    /// [`cur_tok`]: field@crate::input::Input::cur_tok
    pub fn back_input(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        while self.input.state() == TOKEN_LIST && self.input.loc() == 0
            && self.input.token_type() != V_TEMPLATE
        {
            self.end_token_list()?;
        }
        p = self.get_avail()?;
        self.memory.set_info(p, self.input.cur_tok);
        if self.input.cur_tok < RIGHT_BRACE_LIMIT {
            if self.input.cur_tok < LEFT_BRACE_LIMIT {
                self.input.align_state -= 1;
            } else {
                self.input.align_state += 1;
            };
        }
        if self.input.input_ptr > self.input.max_in_stack {
            self.input.max_in_stack = self.input.input_ptr;
            if self.input.input_ptr == STACK_SIZE {
                return Err(Exit::Overflow(StrNumber(669), STACK_SIZE));
            }
        }
        self.input.input_stack[self.input.input_ptr as usize] = self.input.cur_input;
        self.input.input_ptr += 1;
        self.input.set_state(TOKEN_LIST);
        self.input.set_start(p.0);
        self.input.set_token_type(BACKED_UP);
        self.input.set_loc(p.0);
        Ok(())
    }

    /// Back up one token and call [`error`].
    ///
    /// The `back_error` routine is used when we want to replace an offending token
    /// just before issuing an error message. This routine, like [`back_input`],
    /// requires that [`cur_tok`] has been set. We disable interrupts during the
    /// call of [`back_input`] so that the help message won’t be lost.
    ///
    /// §355
    ///
    /// [`back_input`]: crate::Tex::back_input
    /// [`cur_tok`]: field@crate::input::Input::cur_tok
    /// [`error`]: crate::Tex::error
    pub fn back_error(&mut self) -> Result<(), Exit> {
        self.errors.ok_to_interrupt = false;
        self.back_input()?;
        self.errors.ok_to_interrupt = true;
        self.error()?;
        Ok(())
    }

    /// Back up one inserted token and call [`error`].
    ///
    /// §355
    ///
    /// [`error`]: crate::Tex::error
    pub fn ins_error(&mut self) -> Result<(), Exit> {
        self.errors.ok_to_interrupt = false;
        self.back_input()?;
        self.input.set_token_type(INSERTED);
        self.errors.ok_to_interrupt = true;
        self.error()?;
        Ok(())
    }

    /// The `begin_file_reading` procedure starts a new level of input for lines
    /// of characters to be read from a file, or as an insertion from the
    /// terminal. It does not take care of opening the file, nor does it set [`loc`]
    /// or [`limit`] or [`line`].
    ///
    /// §356
    ///
    /// [`limit`]: crate::input::Input::limit
    /// [`line`]: field@crate::input::Input::line
    /// [`loc`]: crate::input::Input::loc
    pub fn begin_file_reading(&mut self) -> Result<(), Exit> {
        if self.input.in_open == MAX_IN_OPEN {
            return Err(Exit::Overflow(StrNumber(672), MAX_IN_OPEN));
        }
        if self.input.first == BUF_SIZE {
            return Err(Exit::Overflow(StrNumber(258), BUF_SIZE));
        }
        self.input.in_open += 1;
        if self.input.input_ptr > self.input.max_in_stack {
            self.input.max_in_stack = self.input.input_ptr;
            if self.input.input_ptr == STACK_SIZE {
                return Err(Exit::Overflow(StrNumber(669), STACK_SIZE));
            }
        }
        self.input.input_stack[self.input.input_ptr as usize] = self.input.cur_input;
        self.input.input_ptr += 1;
        self.input.set_index(self.input.in_open);
        self.etex.eof_seen[(self.input.index() - 1) as usize] = false;
        self.etex.grp_stack[self.input.index() as usize] = self.groups.cur_boundary;
        self.etex.if_stack[self.input.index() as usize] = self.conditionals.cond_ptr;
        self.input.line_stack[(self.input.index() - 1) as usize] = self.input.line;
        self.input.set_start(self.input.first);
        self.input.set_state(MID_LINE);
        self.input.set_name(0);
        Ok(())
    }

    /// In order to keep the stack from overflowing during a long sequence of
    /// inserted ‘`\show`’ commands, the following routine removes completed
    /// error-inserted lines from memory.
    ///
    /// §358
    pub fn clear_for_error_prompt(&mut self) {
        while self.input.state() != TOKEN_LIST && self.input.terminal_input()
            && self.input.input_ptr > 0 && self.input.loc() > self.input.limit()
        {
            self.input.end_file_reading(&mut self.etex, &mut self.memory);
        }
        self.printer.print_ln();
        self.input.term_in.discard_input();
    }
}
