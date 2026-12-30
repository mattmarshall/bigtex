//! Input stacks and states.
//!
//! Methods of [`Mf`]:
//!
//! - [`show_context`](crate::Mf::show_context): Prints where the scanner is.
//! - [`begin_token_list`](crate::Mf::begin_token_list): Here is a procedure that starts a new level of token-list input, given a token list `p` and its type `t`.
//! - [`end_token_list`](crate::Mf::end_token_list): Leave a token-list input level.
//! - [`cur_tok`](crate::Mf::cur_tok): The contents of `cur_cmd,cur_mod,cur_sym` are placed into an equivalent token by the `cur_tok` routine.
//! - [`back_input`](crate::Mf::back_input): Undoes one token of input.
//! - [`back_error`](crate::Mf::back_error): Back up one token and call `error`.
//! - [`ins_error`](crate::Mf::ins_error): Back up one inserted token and call `error`.
//! - [`begin_file_reading`](crate::Mf::begin_file_reading): The `begin_file_reading` procedure starts a new level of input for lines of characters to be read from a file, or as an insertion from the terminal.
//! - [`end_file_reading`](crate::Mf::end_file_reading): Conversely, the variables must be downdated when such a level of input is finished:
//! - [`clear_for_error_prompt`](crate::Mf::clear_for_error_prompt): In order to keep the stack from overflowing during a long sequence of inserted ‘`show`’ commands, the following routine removes completed error-inserted lines from memory.
//!
//! # Input stacks and states
//!
//! Part 31 of the book, §627 to §646.
//!
//! ## §627
//!
//! The state of METAFONT’s input mechanism appears in the input stack, whose
//! entries are records with five fields, called [`index`], [`start`], [`loc`],
//! [`limit`], and [`name`]. The top element of this stack is maintained in a
//! global variable for which no subscripting needs to be done; the other
//! elements of the stack appear in an array. Hence the stack is declared thus:
//!
//! ## §629
//!
//! We’ve already defined the special variable `loc==cur_input.loc_field`
//! in our discussion of basic input-output routines. The other components of
//! [`cur_input`] are defined in the same way:
//!
//! ## §630
//!
//! Let’s look more closely now at the five control variables
//! ([`index`], [`start`], [`loc`], [`limit`], [`name`]),
//! assuming that METAFONT is reading a line of characters that have been input
//! from some file or from the user’s terminal. There is an array called
//! [`buffer`] that acts as a stack of all lines of characters that are
//! currently being read from files, including all lines on subsidiary
//! levels of the input stack that are not yet completed. METAFONT will return to
//! the other lines when it is finished with the present input file.
//!
//! (Incidentally, on a machine with byte-oriented addressing, it would be
//! appropriate to combine [`buffer`] with the [`str_pool`] array,
//! letting the buffer entries grow downward from the top of the string pool
//! and checking that these two tables don’t bump into each other.)
//!
//! The line we are currently working on begins in position [`start`] of the
//! buffer; the next character we are about to read is `buffer[loc]`; and
//! [`limit`] is the location of the last character present. We always have
//! `loc<=limit`. For convenience, `buffer[limit]` has been set to `"%"`, so
//! that the end of a line is easily sensed.
//!
//! The [`name`] variable is a string number that designates the name of
//! the current file, if we are reading a text file. It is 0 if we
//! are reading from the terminal for normal input, or 1 if we are executing a
//! `readstring` command, or 2 if we are reading a string that was
//! moved into the buffer by `scantokens`.
//!
//! ## §631
//!
//! Additional information about the current line is available via the
//! [`index`] variable, which counts how many lines of characters are present
//! in the buffer below the current level. We have `index=0` when reading
//! from the terminal and prompting the user for each line; then if the user types,
//! e.g., ‘`input font`’, we will have `index=1` while reading
//! the file `font.mf`. However, it does not follow that [`index`] is the
//! same as the input stack pointer, since many of the levels on the input
//! stack may come from token lists.
//!
//! The global variable [`in_open`] is equal to the [`index`]
//! value of the highest non-token-list level. Thus, the number of partially read
//! lines in the buffer is `in_open+1`, and we have `in_open=index`
//! when we are not reading a token list.
//!
//! If we are not currently reading from the terminal,
//! we are reading from the file variable `input_file[index]`. We use
//! the notation [`terminal_input`] as a convenient abbreviation for `name=0`,
//! and `cur_file` as an abbreviation for `input_file[index]`.
//!
//! The global variable [`line`] contains the line number in the topmost
//! open file, for use in error messages. If we are not reading from
//! the terminal, `line_stack[index]` holds the line number for the
//! enclosing level, so that [`line`] can be restored when the current
//! file has been read.
//!
//! If more information about the input state is needed, it can be
//! included in small arrays like those shown here. For example,
//! the current page or segment number in the input file might be
//! put into a variable `page`, maintained for enclosing levels in
//! ‘`page_stack:array[1..max_in_open] of integer`’
//! by analogy with [`line_stack`].
//!
//! ## §632
//!
//! However, all this discussion about input state really applies only to the
//! case that we are inputting from a file. There is another important case,
//! namely when we are currently getting input from a token list. In this case
//! `index>max_in_open`, and the conventions about the other state variables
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
//! - [`name`] points to the [`eqtb`] address of the macro
//! being expanded, if the current token list is a macro not defined by
//! `vardef`. Macros defined by `vardef` have `name=null`; their name
//! can be deduced by looking at their first two parameters.
//!
//! - [`param_start`], which takes the place of [`limit`], tells where
//! the parameters of the current macro or loop text begin in the [`param_stack`].
//!
//! The [`token_type`] can take several values, depending on
//! where the current token list came from:
//!
//! [`forever_text`], if the token list being scanned is the body of
//! a `forever` loop;
//!
//! [`loop_text`], if the token list being scanned is the body of
//! a `for` or `forsuffixes` loop;
//!
//! [`parameter`], if a [`text`] or `suffix` parameter is being scanned;
//!
//! [`backed_up`], if the token list being scanned has been inserted as
//! ‘to be read again’;
//!
//! [`inserted`], if the token list being scanned has been inserted as
//! part of error recovery;
//!
//! [`macro`], if the expansion of a user-defined symbolic token is being
//! scanned.
//!
//! The token list begins with a reference count if and only if `token_type= macro`.
//!
//! ## §633
//!
//! The [`param_stack`] is an auxiliary array used to hold pointers to the token
//! lists for parameters at the current level and subsidiary levels of input.
//! This stack grows at a different rate from the others.
//!
//! ## §634
//!
//! Thus, the “current input state” can be very complicated indeed; there
//! can be many levels and each level can arise in a variety of ways. The
//! [`show_context`] procedure, which is used by METAFONT’s error-reporting routine to
//! print out the current input state on all levels down to the most recent
//! line of characters from an input file, illustrates most of these conventions.
//! The global variable [`file_ptr`] contains the lowest level that was
//! displayed by this procedure.
//!
//! ## §637
//!
//! This routine should be changed, if necessary, to give the best possible
//! indication of where the current line resides in the input file.
//! For example, on some systems it is best to print both a page and line number.
//!
//! ## §639
//!
//! The parameter that corresponds to a loop text is either a token list
//! (in the case of `forsuffixes`) or a “capsule” (in the case of `for`).
//! We’ll discuss capsules later; for now, all we need to know is that
//! the [`link`] field in a capsule parameter is `void` and that
//! [`print_exp(p,0)`] displays the value of capsule `p` in abbreviated form.
//!
//! ## §640
//!
//! The first two parameters of a macro defined by `vardef` will be token
//! lists representing the macro’s prefix and “at point.” By putting these
//! together, we get the macro’s full name.
//!
//! ## §641
//!
//! Now it is necessary to explain a little trick. We don’t want to store a long
//! string that corresponds to a token list, because that string might take up
//! lots of memory; and we are printing during a time when an error message is
//! being given, so we dare not do anything that might overflow one of METAFONT’s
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
//! ## §642
//!
//! The following code tells the print routines to gather
//! the desired information.
//!
//! ## §643
//!
//! And the following code uses the information after it has been gathered.
//!
//! ## §644
//!
//! But the trick is distracting us from our current goal, which is to
//! understand the input state. So let’s concentrate on the data structures that
//! are being pseudoprinted as we finish up the [`show_context`] procedure.
//!
//! ## §646
//!
//! Here is the missing piece of [`show_token_list`] that is activated when the
//! token beginning line 2 is about to be shown:
//!
//! # Maintaining the input stacks
//!
//! Part 32 of the book, §647 to §657.
//!
//! ## §647
//!
//! The following subroutines change the input status in commonly needed ways.
//!
//! First comes `push_input`, which stores the current state and creates a
//! new level (having, initially, the same properties as the old).
//!
//! ## §648
//!
//! And of course what goes up must come down.
//!
//! ## §657
//!
//! To get METAFONT’s whole input mechanism going, we perform the following
//! actions.
//!
//! [`backed_up`]: crate::input::BACKED_UP
//! [`buffer`]: field@crate::input::Input::buffer
//! [`cur_input`]: field@crate::input::Input::cur_input
//! [`eqtb`]: field@crate::symbols::Symbols::eqtb
//! [`error_line`]: crate::config::ERROR_LINE
//! [`file_ptr`]: field@crate::input::Input::file_ptr
//! [`first_count`]: field@crate::print::Printer::first_count
//! [`forever_text`]: crate::input::FOREVER_TEXT
//! [`in_open`]: field@crate::input::Input::in_open
//! [`index`]: crate::input::Input::index
//! [`inserted`]: crate::input::INSERTED
//! [`limit`]: crate::input::Input::limit
//! [`line`]: field@crate::input::Input::line
//! [`line_stack`]: field@crate::input::Input::line_stack
//! [`link`]: crate::memory::Memory::link
//! [`loc`]: crate::input::Input::loc
//! [`loop_text`]: crate::input::LOOP_TEXT
//! [`macro`]: crate::input::MACRO
//! [`name`]: crate::input::Input::name
//! [`param_stack`]: field@crate::input::Input::param_stack
//! [`param_start`]: crate::input::Input::param_start
//! [`parameter`]: crate::input::PARAMETER
//! [`print_exp(p,0)`]: crate::Mf::print_exp
//! [`show_context`]: crate::Mf::show_context
//! [`show_token_list`]: crate::Mf::show_token_list
//! [`start`]: crate::input::Input::start
//! [`str_pool`]: field@crate::strings::StringPool::str_pool
//! [`tally`]: field@crate::print::Printer::tally
//! [`terminal_input`]: crate::input::Input::terminal_input
//! [`text`]: crate::symbols::Symbols::text
//! [`token_type`]: crate::input::Input::token_type
//! [`trick_buf`]: field@crate::print::Printer::trick_buf
//! [`trick_count`]: field@crate::print::Printer::trick_count

use crate::Mf;
use crate::config::{BUF_SIZE, ERROR_LINE, HALF_ERROR_LINE, MAX_IN_OPEN, MEM_MIN, STACK_SIZE};
use crate::print::{PSEUDO, Selector};
use crate::memory::Pointer;
use crate::memory::tokens::{TOKEN_NODE_SIZE, Type};
use crate::symbols::commands::{CAPSULE_TOKEN, KNOWN, NUMERIC_TOKEN, STRING_TYPE, TOKEN};
use crate::variables::VALUE_NODE_SIZE;
use crate::input::files::a_close;
use pascal_rt::{TextFile, Zero, boxed, code, take, zero};

pub mod files;
pub mod names;
pub mod lexer;
pub mod macros;
pub mod expand;
pub mod conditionals;
pub mod loops;

/// [`token_type`] code for texts to be reread.
///
/// §632
///
/// [`token_type`]: crate::input::Input::token_type
pub const BACKED_UP: TokenType = TokenType(10);

/// [`token_type`] code for loop texts.
///
/// §632
///
/// [`token_type`]: crate::input::Input::token_type
pub const FOREVER_TEXT: TokenType = TokenType(7);

/// [`token_type`] code for inserted texts.
///
/// §632
///
/// [`token_type`]: crate::input::Input::token_type
pub const INSERTED: TokenType = TokenType(11);

/// [`token_type`] code for loop texts.
///
/// §632
///
/// [`token_type`]: crate::input::Input::token_type
pub const LOOP_TEXT: TokenType = TokenType(8);

/// [`token_type`] code for macro replacement texts.
///
/// §632
///
/// [`token_type`]: crate::input::Input::token_type
pub const MACRO: TokenType = TokenType(12);

/// [`token_type`] code for parameter texts.
///
/// §632
///
/// [`token_type`]: crate::input::Input::token_type
pub const PARAMETER: TokenType = TokenType(9);

/// Type of current token list.
///
/// §632
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TokenType(pub i32);

code!(TokenType);

/// §627
#[derive(Clone, Copy)]
pub struct InStateRecord {
    pub index_field: i32,
    pub start_field: i32,
    pub loc_field: i32,
    pub limit_field: i32,
    pub name_field: i32,
}

impl Zero for InStateRecord {
    fn zero() -> Self {
        InStateRecord {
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
    /// Lines of characters being read.
    ///
    /// §29
    pub buffer: Box<[u8]>,
    /// The first unused position in [`buffer`].
    ///
    /// §29
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub first: i32,
    /// End of the line just input to [`buffer`].
    ///
    /// §29
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub last: i32,
    /// Largest index used in [`buffer`].
    ///
    /// §29
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub max_buf_stack: i32,
    /// The terminal as an input file.
    ///
    /// §31
    pub term_in: TextFile,
    /// The terminal as an output file.
    ///
    /// §31
    pub term_out: TextFile,
    /// §628
    pub input_stack: Box<[InStateRecord]>,
    /// First unused location of [`input_stack`].
    ///
    /// §628
    ///
    /// [`input_stack`]: field@crate::input::Input::input_stack
    pub input_ptr: i32,
    /// Largest value of [`input_ptr`] when pushing.
    ///
    /// §628
    ///
    /// [`input_ptr`]: field@crate::input::Input::input_ptr
    pub max_in_stack: i32,
    /// The “top” input state.
    ///
    /// §628
    pub cur_input: InStateRecord,
    /// The number of lines in the buffer, less one.
    ///
    /// §631
    pub in_open: i32,
    /// The number of open text files.
    ///
    /// §631
    pub open_parens: i32,
    /// §631
    pub input_file: Box<[TextFile]>,
    /// Current line number in the current source file.
    ///
    /// §631
    pub line: i32,
    /// §631
    pub line_stack: Box<[i32]>,
    /// Token list pointers for parameters.
    ///
    /// §633
    pub param_stack: Box<[u16]>,
    /// First unused entry in [`param_stack`].
    ///
    /// §633
    ///
    /// [`param_stack`]: field@crate::input::Input::param_stack
    pub param_ptr: i32,
    /// Largest value of [`param_ptr`].
    ///
    /// §633
    ///
    /// [`param_ptr`]: field@crate::input::Input::param_ptr
    pub max_param_stack: i32,
    /// Shallowest level shown by [`show_context`].
    ///
    /// §634
    ///
    /// [`show_context`]: crate::Mf::show_context
    pub file_ptr: i32,
}

impl Default for Input {
    fn default() -> Self {
        Input {
            buffer: boxed(501),
            first: 0,
            last: 0,
            max_buf_stack: 0,
            term_in: zero(),
            term_out: zero(),
            input_stack: boxed(31),
            input_ptr: 0,
            max_in_stack: 0,
            cur_input: zero(),
            in_open: 0,
            open_parens: 0,
            input_file: boxed(6),
            line: 0,
            line_stack: boxed(6),
            param_stack: boxed(151),
            param_ptr: 0,
            max_param_stack: 0,
            file_ptr: 0,
        }
    }
}

impl Input {
    /// Reference for buffer information.
    ///
    /// §629
    pub fn index(&self) -> i32 {
        self.cur_input.index_field
    }

    /// Reference for buffer information.
    ///
    /// §629
    pub fn set_index(&mut self, v: i32) {
        self.cur_input.index_field = v;
    }

    /// Starting position in [`buffer`].
    ///
    /// §629
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub fn start(&self) -> i32 {
        self.cur_input.start_field
    }

    /// Starting position in [`buffer`].
    ///
    /// §629
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub fn set_start(&mut self, v: i32) {
        self.cur_input.start_field = v;
    }

    /// End of current line in [`buffer`].
    ///
    /// §629
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub fn limit(&self) -> i32 {
        self.cur_input.limit_field
    }

    /// End of current line in [`buffer`].
    ///
    /// §629
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub fn set_limit(&mut self, v: i32) {
        self.cur_input.limit_field = v;
    }

    /// Name of the current file.
    ///
    /// §629
    pub fn name(&self) -> i32 {
        self.cur_input.name_field
    }

    /// Name of the current file.
    ///
    /// §629
    pub fn set_name(&mut self, v: i32) {
        self.cur_input.name_field = v;
    }

    /// Are we reading from the terminal?
    ///
    /// §631
    pub fn terminal_input(&self) -> bool {
        self.name() == 0
    }

    /// Type of current token list.
    ///
    /// §632
    pub fn token_type(&self) -> TokenType {
        TokenType(self.index())
    }

    /// Type of current token list.
    ///
    /// §632
    pub fn set_token_type(&mut self, v: TokenType) {
        self.set_index(v.0);
    }

    /// Are we scanning a token list?
    ///
    /// §632
    pub fn token_state(&self) -> bool {
        self.index() > MAX_IN_OPEN
    }

    /// Are we scanning a file line?
    ///
    /// §632
    pub fn file_state(&self) -> bool {
        self.index() <= MAX_IN_OPEN
    }

    /// Base of macro parameters in [`param_stack`].
    ///
    /// §632
    ///
    /// [`param_stack`]: field@crate::input::Input::param_stack
    pub fn param_start(&self) -> i32 {
        self.limit()
    }

    /// Base of macro parameters in [`param_stack`].
    ///
    /// §632
    ///
    /// [`param_stack`]: field@crate::input::Input::param_stack
    pub fn set_param_start(&mut self, v: i32) {
        self.set_limit(v);
    }
}

/// # Input stacks and states
///
/// See [`input`](crate::input).
impl Mf {
    /// Prints where the scanner is.
    ///
    /// The status at each level is indicated by printing two lines, where the first
    /// line indicates what was read so far and the second line shows what remains
    /// to be read. The context is cropped, if necessary, so that the first line
    /// contains at most [`half_error_line`] characters, and the second contains
    /// at most [`error_line`]. Non-current input levels whose [`token_type`] is
    /// ‘[`backed_up`]’ are shown only if they have not been fully read.
    ///
    /// §635
    ///
    /// [`backed_up`]: crate::input::BACKED_UP
    /// [`error_line`]: crate::config::ERROR_LINE
    /// [`half_error_line`]: crate::config::HALF_ERROR_LINE
    /// [`token_type`]: crate::input::Input::token_type
    pub fn show_context(&mut self) {
        let mut old_setting: Selector = Selector(0);
        let mut i: i32 = 0;
        let mut l: i32 = 0;
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        self.input.file_ptr = self.input.input_ptr;
        self.input.input_stack[self.input.file_ptr as usize] = self.input.cur_input;
        'l30: loop {
            self.input.cur_input = self.input.input_stack[self.input.file_ptr as usize];
            if self.input.file_ptr == self.input.input_ptr || self.input.file_state()
                || self.input.token_type() != BACKED_UP || self.input.loc() != MEM_MIN
            {
                self.printer.tally = 0;
                old_setting = self.printer.selector;
                if self.input.file_state() {
                    if self.input.name() <= 1 {
                        if self.input.terminal_input() && self.input.file_ptr == 0 {
                            self.print_nl(603);
                        } else {
                            self.print_nl(604);
                        };
                    } else if self.input.name() == 2 {
                        self.print_nl(605);
                    } else {
                        self.print_nl(606);
                        self.print_int(self.input.line);
                    };
                    self.print_char(32);
                    l = self.printer.tally;
                    self.printer.tally = 0;
                    self.printer.selector = PSEUDO;
                    self.printer.trick_count = 1000000;
                    if self.input.limit() > 0 {
                        for i0 in self.input.start()..=self.input.limit() - 1 {
                            i = i0;
                            if i == self.input.loc() {
                                self.printer.first_count = self.printer.tally;
                                self.printer.trick_count = self.printer.tally + 1
                                    + ERROR_LINE - HALF_ERROR_LINE;
                                if self.printer.trick_count < ERROR_LINE {
                                    self.printer.trick_count = ERROR_LINE;
                                }
                            }
                            self.print(self.input.buffer[i as usize] as i32);
                        }
                    }
                } else {
                    match self.input.token_type() {
                        FOREVER_TEXT => {
                            self.print_nl(607);
                        }
                        LOOP_TEXT => {
                            self.print_nl(612);
                            p = Pointer(
                                    self.input.param_stack[self.input.param_start() as usize]
                                        as i32,
                                )
                                .0;
                            if p != MEM_MIN {
                                if self.memory.link(Pointer(p)) == 1 {
                                    self.print_exp(Pointer(p), 0);
                                } else {
                                    self.show_token_list(p, MEM_MIN, 20, self.printer.tally);
                                };
                            }
                            self.print(613);
                        }
                        PARAMETER => {
                            self.print_nl(608);
                        }
                        BACKED_UP => {
                            if self.input.loc() == MEM_MIN {
                                self.print_nl(609);
                            } else {
                                self.print_nl(610);
                            };
                        }
                        INSERTED => {
                            self.print_nl(611);
                        }
                        MACRO => {
                            self.print_ln();
                            if self.input.name() != MEM_MIN {
                                self.slow_print(
                                    self.symbols.text(Pointer(self.input.name())),
                                );
                            } else {
                                p = Pointer(
                                        self.input.param_stack[self.input.param_start() as usize]
                                            as i32,
                                    )
                                    .0;
                                if p == MEM_MIN {
                                    self.show_token_list(
                                        Pointer(
                                                self
                                                    .input
                                                    .param_stack[(self.input.param_start() + 1) as usize] as i32,
                                            )
                                            .0,
                                        MEM_MIN,
                                        20,
                                        self.printer.tally,
                                    );
                                } else {
                                    q = p;
                                    while self.memory.link(Pointer(q)) != MEM_MIN {
                                        q = self.memory.link(Pointer(q)).0;
                                    }
                                    self.memory
                                        .set_link(
                                            Pointer(q),
                                            Pointer(
                                                self
                                                    .input
                                                    .param_stack[(self.input.param_start() + 1) as usize] as i32,
                                            ),
                                        );
                                    self.show_token_list(p, MEM_MIN, 20, self.printer.tally);
                                    self.memory.set_link(Pointer(q), Pointer(MEM_MIN));
                                };
                            };
                            self.print(501);
                        }
                        _ => {
                            self.print_nl(63);
                        }
                    };
                    l = self.printer.tally;
                    self.printer.tally = 0;
                    self.printer.selector = PSEUDO;
                    self.printer.trick_count = 1000000;
                    if self.input.token_type() != MACRO {
                        self.show_token_list(
                            self.input.start(),
                            self.input.loc(),
                            100000,
                            0,
                        );
                    } else {
                        self.show_macro(
                            Pointer(self.input.start()),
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
                    self.print(276);
                    p = l + self.printer.first_count - HALF_ERROR_LINE + 3;
                    n = HALF_ERROR_LINE;
                };
                for i1 in p..=self.printer.first_count - 1 {
                    q = i1;
                    self.print_char(
                        self.printer.trick_buf[(q % ERROR_LINE) as usize] as i32,
                    );
                }
                self.print_ln();
                for i2 in 1..=n {
                    q = i2;
                    self.print_char(32);
                }
                if m + n <= ERROR_LINE {
                    p = self.printer.first_count + m;
                } else {
                    p = self.printer.first_count + (ERROR_LINE - n - 3);
                };
                for i3 in self.printer.first_count..=p - 1 {
                    q = i3;
                    self.print_char(
                        self.printer.trick_buf[(q % ERROR_LINE) as usize] as i32,
                    );
                }
                if m + n > ERROR_LINE {
                    self.print(276);
                }
            }
            if self.input.file_state() {
                if self.input.name() > 2 || self.input.file_ptr == 0 {
                    break 'l30;
                }
            }
            self.input.file_ptr -= 1;
        };
        self.input.cur_input = self.input.input_stack[self.input.input_ptr as usize];
    }

    /// Here is a procedure that starts a new level of token-list input, given
    /// a token list `p` and its type `t`. If `t=macro`, the calling routine should
    /// set [`name`], reset [`loc`], and increase the macro’s reference count.
    ///
    /// §649
    ///
    /// [`loc`]: crate::input::Input::loc
    /// [`name`]: crate::input::Input::name
    pub fn begin_token_list(&mut self, mut p: Pointer, mut t: TokenType) {
        if self.input.input_ptr > self.input.max_in_stack {
            self.input.max_in_stack = self.input.input_ptr;
            if self.input.input_ptr == STACK_SIZE {
                self.overflow(614, STACK_SIZE);
            }
        }
        self.input.input_stack[self.input.input_ptr as usize] = self.input.cur_input;
        self.input.input_ptr += 1;
        self.input.set_start(p.0);
        self.input.set_token_type(t);
        self.input.set_param_start(self.input.param_ptr);
        self.input.set_loc(p.0);
    }

    /// Leave a token-list input level.
    ///
    /// When a token list has been fully scanned, the following computations
    /// should be done as we leave that level of input.
    ///
    /// §650
    pub fn end_token_list(&mut self) {
        let mut p: Pointer = Pointer(0);
        'l30: {
            if self.input.token_type() >= BACKED_UP {
                if self.input.token_type() <= INSERTED {
                    self.flush_token_list(Pointer(self.input.start()));
                    break 'l30;
                } else {
                    self.delete_mac_ref(Pointer(self.input.start()));
                };
            }
            while self.input.param_ptr > self.input.param_start() {
                self.input.param_ptr -= 1;
                p = Pointer(
                    self.input.param_stack[self.input.param_ptr as usize] as i32,
                );
                if p != MEM_MIN {
                    if self.memory.link(p) == 1 {
                        self.recycle_value(p);
                        self.memory.free_node(p, VALUE_NODE_SIZE);
                    } else {
                        self.flush_token_list(p);
                    };
                }
            }
        };
        self.input.input_ptr -= 1;
        self.input.cur_input = self.input.input_stack[self.input.input_ptr as usize];
        if self.errors.interrupt != 0 {
            self.pause_for_instructions();
        }
    }

    /// The contents of `cur_cmd,cur_mod,cur_sym` are placed into an equivalent
    /// token by the `cur_tok` routine.
    ///
    /// §651
    pub fn cur_tok(&mut self) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut save_type: Type = Type(0);
        let mut save_exp: i32 = 0;
        if self.scanner.cur_sym == 0 {
            if self.scanner.cur_cmd == CAPSULE_TOKEN {
                save_type = self.parser.cur_type;
                save_exp = self.parser.cur_exp;
                self.make_exp_copy(Pointer(self.scanner.cur_mod));
                p = self.stash_cur_exp();
                self.memory.set_link(p, Pointer(MEM_MIN));
                self.parser.cur_type = save_type;
                self.parser.cur_exp = save_exp;
            } else {
                p = self.get_node(TOKEN_NODE_SIZE);
                self.memory.set_value(p, self.scanner.cur_mod);
                self.memory.set_name_type(p, TOKEN);
                if self.scanner.cur_cmd == NUMERIC_TOKEN {
                    self.memory.set_type(p, KNOWN);
                } else {
                    self.memory.set_type(p, STRING_TYPE);
                };
            };
        } else {
            p = self.memory.avail;
            if p == MEM_MIN {
                p = self.get_avail();
            } else {
                self.memory.avail = self.memory.link(p);
                self.memory.set_link(p, Pointer(MEM_MIN));
            };
            self.memory.set_info(p, self.scanner.cur_sym);
        };
        ret = p;
        ret
    }

    /// Undoes one token of input.
    ///
    /// Sometimes METAFONT has read too far and wants to “unscan” what it has
    /// seen. The `back_input` procedure takes care of this by putting the token
    /// just scanned back into the input stream, ready to be read again.
    /// If `cur_sym<>0`, the values of [`cur_cmd`] and [`cur_mod`] are irrelevant.
    ///
    /// §652
    ///
    /// [`cur_cmd`]: field@crate::input::lexer::Scanner::cur_cmd
    /// [`cur_mod`]: field@crate::input::lexer::Scanner::cur_mod
    pub fn back_input(&mut self) {
        let mut p: Pointer = Pointer(0);
        p = self.cur_tok();
        while self.input.token_state() && self.input.loc() == MEM_MIN {
            self.end_token_list();
        }
        self.begin_token_list(p, BACKED_UP);
    }

    /// Back up one token and call [`error`].
    ///
    /// The `back_error` routine is used when we want to restore or replace an
    /// offending token just before issuing an error message.  We disable interrupts
    /// during the call of [`back_input`] so that the help message won’t be lost.
    ///
    /// §653
    ///
    /// [`back_input`]: crate::Mf::back_input
    /// [`error`]: crate::Mf::error
    pub fn back_error(&mut self) {
        self.errors.ok_to_interrupt = false;
        self.back_input();
        self.errors.ok_to_interrupt = true;
        self.error();
    }

    /// Back up one inserted token and call [`error`].
    ///
    /// §653
    ///
    /// [`error`]: crate::Mf::error
    pub fn ins_error(&mut self) {
        self.errors.ok_to_interrupt = false;
        self.back_input();
        self.input.set_token_type(INSERTED);
        self.errors.ok_to_interrupt = true;
        self.error();
    }

    /// The `begin_file_reading` procedure starts a new level of input for lines
    /// of characters to be read from a file, or as an insertion from the
    /// terminal. It does not take care of opening the file, nor does it set [`loc`]
    /// or [`limit`] or [`line`].
    ///
    /// §654
    ///
    /// [`limit`]: crate::input::Input::limit
    /// [`line`]: field@crate::input::Input::line
    /// [`loc`]: crate::input::Input::loc
    pub fn begin_file_reading(&mut self) {
        if self.input.in_open == MAX_IN_OPEN {
            self.overflow(615, MAX_IN_OPEN);
        }
        if self.input.first == BUF_SIZE {
            self.overflow(256, BUF_SIZE);
        }
        self.input.in_open += 1;
        if self.input.input_ptr > self.input.max_in_stack {
            self.input.max_in_stack = self.input.input_ptr;
            if self.input.input_ptr == STACK_SIZE {
                self.overflow(614, STACK_SIZE);
            }
        }
        self.input.input_stack[self.input.input_ptr as usize] = self.input.cur_input;
        self.input.input_ptr += 1;
        self.input.set_index(self.input.in_open);
        self.input.line_stack[(self.input.index() - 1) as usize] = self.input.line;
        self.input.set_start(self.input.first);
        self.input.set_name(0);
    }

    /// Conversely, the variables must be downdated when such a level of input
    /// is finished:
    ///
    /// §655
    pub fn end_file_reading(&mut self) {
        self.input.first = self.input.start();
        self.input.line = self.input.line_stack[(self.input.index() - 1) as usize];
        if self.input.index() != self.input.in_open {
            self.confusion(616);
        }
        if self.input.name() > 2 {
            let mut t0 = take(
                &mut self.input.input_file[(self.input.index() - 1) as usize],
            );
            let r1 = a_close(&mut t0);
            self.input.input_file[(self.input.index() - 1) as usize] = t0;
            r1;
        }
        self.input.input_ptr -= 1;
        self.input.cur_input = self.input.input_stack[self.input.input_ptr as usize];
        self.input.in_open -= 1;
    }

    /// In order to keep the stack from overflowing during a long sequence of
    /// inserted ‘`show`’ commands, the following routine removes completed
    /// error-inserted lines from memory.
    ///
    /// §656
    pub fn clear_for_error_prompt(&mut self) {
        while self.input.file_state() && self.input.terminal_input()
            && self.input.input_ptr > 0 && self.input.loc() == self.input.limit()
        {
            self.end_file_reading();
        }
        self.print_ln();
        self.input.term_in.discard_input();
    }
}
