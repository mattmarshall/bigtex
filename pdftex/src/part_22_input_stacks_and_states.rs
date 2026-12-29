//! Part 22: Input stacks and states
//!
//! # §328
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
//! are in the array `stack[0→(ptr-1)]`. For example, the `save_stack`
//! is treated this way, as we have seen.
//!
//! The state of TeX’s input mechanism appears in the input stack, whose
//! entries are records with six fields, called `state`, `index`, `start`, `loc`,
//! `limit`, and `name`. This stack is maintained with
//! convention (1), so it is declared in the following way:
//!
//! # §330
//!
//! We’ve already defined the special variable `loc==cur_input.loc_field`
//! in our discussion of basic input-output routines. The other components of
//! `cur_input` are defined in the same way:
//!
//! # §331
//!
//! Let’s look more closely now at the control variables
//! (`state`, `index`, `start`, `loc`, `limit`, `name`),
//! assuming that TeX is reading a line of characters that have been input
//! from some file or from the user’s terminal. There is an array called
//! `buffer` that acts as a stack of all lines of characters that are
//! currently being read from files, including all lines on subsidiary
//! levels of the input stack that are not yet completed. TeX will return to
//! the other lines when it is finished with the present input file.
//!
//! (Incidentally, on a machine with byte-oriented addressing, it might be
//! appropriate to combine `buffer` with the `str_pool` array,
//! letting the buffer entries grow downward from the top of the string pool
//! and checking that these two tables don’t bump into each other.)
//!
//! The line we are currently working on begins in position `start` of the
//! buffer; the next character we are about to read is `buffer[loc]`; and
//! `limit` is the location of the last character present.  If `loc>limit`,
//! the line has been completely read. Usually `buffer[limit]` is the
//! `end_line_char`, denoting the end of a line, but this is not
//! true if the current line is an insertion that was entered on the user’s
//! terminal in response to an error message.
//!
//! The `name` variable is a string number that designates the name of
//! the current file, if we are reading a text file. It is zero if we
//! are reading from the terminal; it is `n+1` if we are reading from
//! input stream `n`, where `0<=n<=16`. (Input stream 16 stands for
//! an invalid stream number; in such cases the input is actually from
//! the terminal, under control of the procedure `read_toks`.)
//! Finally `18<=name<=19` indicates that we are reading a pseudo file
//! created by the `\scantokens` command.
//!
//! The `state` variable has one of three values, when we are scanning such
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
//! ignored; after this case is processed, the next value of `state` will
//! be `skip_blanks`.
//!
//! # §332
//!
//! Additional information about the current line is available via the
//! `index` variable, which counts how many lines of characters are present
//! in the buffer below the current level. We have `index=0` when reading
//! from the terminal and prompting the user for each line; then if the user types,
//! e.g., ‘`\input paper`’, we will have `index=1` while reading
//! the file `paper.tex`. However, it does not follow that `index` is the
//! same as the input stack pointer, since many of the levels on the input
//! stack may come from token lists. For example, the instruction ‘`\input paper`’ might occur in a token list.
//!
//! The global variable `in_open` is equal to the `index`
//! value of the highest non-token-list level. Thus, the number of partially read
//! lines in the buffer is `in_open+1`, and we have `in_open=index`
//! when we are not reading a token list.
//!
//! If we are not currently reading from the terminal, or from an input
//! stream, we are reading from the file variable `input_file[index]`. We use
//! the notation `terminal_input` as a convenient abbreviation for `name=0`,
//! and `cur_file` as an abbreviation for `input_file[index]`.
//!
//! The global variable `line` contains the line number in the topmost
//! open file, for use in error messages. If we are not reading from
//! the terminal, `line_stack[index]` holds the line number for the
//! enclosing level, so that `line` can be restored when the current
//! file has been read. Line numbers should never be negative, since the
//! negative of the current line number is used to identify the user’s output
//! routine in the `mode_line` field of the semantic nest entries.
//!
//! If more information about the input state is needed, it can be
//! included in small arrays like those shown here. For example,
//! the current page or segment number in the input file might be
//! put into a variable `page`, maintained for enclosing levels in
//! ‘`page_stack:array[1..max_in_open] of integer`’
//! by analogy with `line_stack`.
//!
//! # §333
//!
//! Users of TeX sometimes forget to balance left and right braces properly,
//! and one of the ways TeX tries to spot such errors is by considering an
//! input file as broken into subfiles by control sequences that
//! are declared to be `\outer`.
//!
//! A variable called `scanner_status` tells TeX whether or not to complain
//! when a subfile ends. This variable has six possible values:
//!
//! - `normal`, means that a subfile can safely end here without incident.
//!
//! - `skipping`, means that a subfile can safely end here, but not a file,
//! because we’re reading past some conditional text that was not selected.
//!
//! - `defining`, means that a subfile shouldn’t end now because a
//! macro is being defined.
//!
//! - `matching`, means that a subfile shouldn’t end now because a
//! macro is being used and we are searching for the end of its arguments.
//!
//! - `aligning`, means that a subfile shouldn’t end now because we are
//! not finished with the preamble of an `\halign` or `\valign`.
//!
//! - `absorbing`, means that a subfile shouldn’t end now because we are
//! reading a balanced token list for `\message`, `\write`, etc.
//!
//! If the `scanner_status` is not `normal`, the variable `warning_index` points
//! to the `eqtb` location for the relevant control sequence name to print
//! in an error message.
//!
//! # §335
//!
//! However, all this discussion about input state really applies only to the
//! case that we are inputting from a file. There is another important case,
//! namely when we are currently getting input from a token list. In this case
//! `state=token_list`, and the conventions about the other state variables
//! are different:
//!
//! - `loc` is a pointer to the current node in the token list, i.e.,
//! the node that will be read next. If `loc=null`, the token list has been
//! fully read.
//!
//! - `start` points to the first node of the token list; this node
//! may or may not contain a reference count, depending on the type of token
//! list involved.
//!
//! - `token_type`, which takes the place of `index` in the
//! discussion above, is a code number that explains what kind of token list
//! is being scanned.
//!
//! - `name` points to the `eqtb` address of the control sequence
//! being expanded, if the current token list is a macro.
//!
//! - `param_start`, which takes the place of `limit`, tells where
//! the parameters of the current macro begin in the `param_stack`, if the
//! current token list is a macro.
//!
//! The `token_type` can take several values, depending on
//! where the current token list came from:
//!
//! - `parameter`, if a parameter is being scanned;
//!
//! - `u_template`, if the `⟨u_j⟩` part of an alignment
//! template is being scanned;
//!
//! - `v_template`, if the `⟨v_j⟩` part of an alignment
//! template is being scanned;
//!
//! - `backed_up`, if the token list being scanned has been inserted as
//! ‘to be read again’;
//!
//! - `inserted`, if the token list being scanned has been inserted as
//! the text expansion of a `\count` or similar variable;
//!
//! - `macro`, if a user-defined control sequence is being scanned;
//!
//! - `output_text`, if an `\output` routine is being scanned;
//!
//! - `every_par_text`, if the text of `\everypar` is being scanned;
//!
//! - `every_math_text`, if the text of `\everymath` is being scanned;
//!
//! - `every_display_text`, if the text of `\everydisplay` is being scanned;
//!
//! - `every_hbox_text`, if the text of `\everyhbox` is being scanned;
//!
//! - `every_vbox_text`, if the text of `\everyvbox` is being scanned;
//!
//! - `every_job_text`, if the text of `\everyjob` is being scanned;
//!
//! - `every_cr_text`, if the text of `\everycr` is being scanned;
//!
//! - `mark_text`, if the text of a `\mark` is being scanned;
//!
//! - `write_text`, if the text of a `\write` is being scanned.
//!
//! The codes for `output_text`, `every_par_text`, etc., are equal to a constant
//! plus the corresponding codes for token list parameters `output_routine_loc`,
//! `every_par_loc`, etc.  The token list begins with a reference count if and
//! only if `token_type>=macro`.
//!
//! Since e-TeX’s additional token list parameters precede `toks_base`, the
//! corresponding token types must precede `write_text`.
//!
//! # §336
//!
//! The `param_stack` is an auxiliary array used to hold pointers to the token
//! lists for parameters at the current level and subsidiary levels of input.
//! This stack is maintained with convention (2), and it grows at a different
//! rate from the others.
//!
//! # §337
//!
//! The input routines must also interact with the processing of
//! `\halign` and `\valign`, since the appearance of tab marks and
//! `\cr` in certain places is supposed to trigger the beginning of special
//! `⟨v_j⟩` template text in the scanner. This magic is accomplished by an
//! `align_state` variable that is increased by 1 when a ‘`{`’ is
//! scanned and decreased by 1 when a ‘`}`’ is scanned. The `align_state`
//! is nonzero during the `⟨u_j⟩` template, after which it is set to zero; the
//! `⟨v_j⟩` template begins when a tab mark or `\cr` occurs at a time that
//! `align_state=0`.
//!
//! # §338
//!
//! Thus, the “current input state” can be very complicated indeed; there
//! can be many levels and each level can arise in a variety of ways. The
//! `show_context` procedure, which is used by TeX’s error-reporting routine to
//! print out the current input state on all levels down to the most recent
//! line of characters from an input file, illustrates most of these conventions.
//! The global variable `base_ptr` contains the lowest level that was
//! displayed by this procedure.
//!
//! # §341
//!
//! This routine should be changed, if necessary, to give the best possible
//! indication of where the current line resides in the input file.
//! For example, on some systems it is best to print both a page and line number.
//!
//! # §343
//!
//! Here it is necessary to explain a little trick. We don’t want to store a long
//! string that corresponds to a token list, because that string might take up
//! lots of memory; and we are printing during a time when an error message is
//! being given, so we dare not do anything that might overflow one of TeX’s
//! tables. So ‘pseudoprinting’ is the answer: We enter a mode of printing
//! that stores characters into a buffer of length `error_line`, where character
//! `k+1` is placed into `trick_buf[k mod error_line]` if
//! `k<trick_count`, otherwise character `k` is dropped. Initially we set
//! `tally:=0` and `trick_count:=1000000`; then when we reach the
//! point where transition from line 1 to line 2 should occur, we
//! set `first_count:=tally` and `trick_count:=(error_line, tally+1+error_line-half_error_line)`. At the end of the
//! pseudoprinting, the values of `first_count`, `tally`, and
//! `trick_count` give us all the information we need to print the two lines,
//! and all of the necessary text is in `trick_buf`.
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
//! where subscripts of `trick_buf` are circular modulo `error_line`. The
//! second line consists of `n` spaces followed by `trick_buf[k..(k+m-1)]`,
//! unless `n+m>error_line`; in the latter case, further cropping is done.
//! This is easier to program than to explain.
//!
//! # §344
//!
//! The following code sets up the print routines so that they will gather
//! the desired information.
//!
//! # §345
//!
//! And the following code uses the information after it has been gathered.
//!
//! # §346
//!
//! But the trick is distracting us from our current goal, which is to
//! understand the input state. So let’s concentrate on the data structures that
//! are being pseudoprinted as we finish up the `show_context` procedure.
//!
//! # §348
//!
//! Here is the missing piece of `show_token_list` that is activated when the
//! token beginning line 2 is about to be shown:
use super::*;
/// `scanner_status` when reading a balanced text.
///
/// §333
pub const ABSORBING: i32 = 5;
/// `scanner_status` when reading an alignment preamble.
///
/// §333
pub const ALIGNING: i32 = 4;
/// `token_type` code for text to be reread.
///
/// §335
pub const BACKED_UP: i32 = 3;
/// `scanner_status` when reading a macro definition.
///
/// §333
pub const DEFINING: i32 = 2;
/// `token_type` code for `\everycr`.
///
/// §335
pub const EVERY_CR_TEXT: i32 = 13;
/// `token_type` code for `\everydisplay`.
///
/// §335
pub const EVERY_DISPLAY_TEXT: i32 = 9;
/// `token_type` code for `\everyeof`.
///
/// §335
pub const EVERY_EOF_TEXT: i32 = 19;
/// `token_type` code for `\everyhbox`.
///
/// §335
pub const EVERY_HBOX_TEXT: i32 = 10;
/// `token_type` code for `\everyjob`.
///
/// §335
pub const EVERY_JOB_TEXT: i32 = 12;
/// `token_type` code for `\everymath`.
///
/// §335
pub const EVERY_MATH_TEXT: i32 = 8;
/// `token_type` code for `\everypar`.
///
/// §335
pub const EVERY_PAR_TEXT: i32 = 7;
/// `token_type` code for `\everyvbox`.
///
/// §335
pub const EVERY_VBOX_TEXT: i32 = 11;
/// `token_type` code for inserted texts.
///
/// §335
pub const INSERTED: i32 = 4;
/// `token_type` code for defined control sequences.
///
/// §335
pub const MACRO: i32 = 5;
/// `token_type` code for `\topmark`, etc.
///
/// §335
pub const MARK_TEXT: i32 = 14;
/// `scanner_status` when reading macro arguments.
///
/// §333
pub const MATCHING: i32 = 3;
/// `state` code when scanning a line of characters.
///
/// §331
pub const MID_LINE: i32 = 1;
/// `state` code at start of line.
///
/// §331
pub const NEW_LINE: i32 = 33;
/// `token_type` code for output routines.
///
/// §335
pub const OUTPUT_TEXT: i32 = 6;
/// `token_type` code for parameter.
///
/// §335
pub const PARAMETER: i32 = 0;
/// `scanner_status` when passing conditional text.
///
/// §333
pub const SKIPPING: i32 = 1;
/// `state` code when ignoring blanks.
///
/// §331
pub const SKIP_BLANKS: i32 = 17;
/// `state` code when scanning a token list.
///
/// §335
pub const TOKEN_LIST: i32 = 0;
/// `token_type` code for `⟨u_j⟩` template.
///
/// §335
pub const U_TEMPLATE: i32 = 1;
/// `token_type` code for `⟨v_j⟩` template.
///
/// §335
pub const V_TEMPLATE: i32 = 2;
/// `token_type` code for `\write`.
///
/// §335
pub const WRITE_TEXT: i32 = 20;
impl Tex {
    /// Current scanner state.
    ///
    /// §330
    pub fn state(&self) -> i32 {
        self.cur_input.state_field
    }
    /// Current scanner state.
    ///
    /// §330
    pub fn set_state(&mut self, v: i32) {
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
    /// Starting position in `buffer`.
    ///
    /// §330
    pub fn start(&self) -> i32 {
        self.cur_input.start_field
    }
    /// Starting position in `buffer`.
    ///
    /// §330
    pub fn set_start(&mut self, v: i32) {
        self.cur_input.start_field = v;
    }
    /// End of current line in `buffer`.
    ///
    /// §330
    pub fn limit(&self) -> i32 {
        self.cur_input.limit_field
    }
    /// End of current line in `buffer`.
    ///
    /// §330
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
    pub fn token_type(&self) -> i32 {
        self.index()
    }
    /// Type of current token list.
    ///
    /// §335
    pub fn set_token_type(&mut self, v: i32) {
        self.set_index(v);
    }
    /// Base of macro parameters in `param_stack`.
    ///
    /// §335
    pub fn param_start(&self) -> i32 {
        self.limit()
    }
    /// Base of macro parameters in `param_stack`.
    ///
    /// §335
    pub fn set_param_start(&mut self, v: i32) {
        self.set_limit(v);
    }
    /// Here is a procedure that uses `scanner_status` to print a warning message
    /// when a subfile has ended, and at certain other crucial times:
    ///
    /// §334
    pub fn runaway(&mut self) {
        let mut p: i32 = 0;
        if self.scanner_status > SKIPPING {
            self.print_nl(644);
            match self.scanner_status {
                DEFINING => {
                    self.print(645);
                    p = self.def_ref;
                }
                MATCHING => {
                    self.print(646);
                    p = 4999996;
                }
                ALIGNING => {
                    self.print(647);
                    p = 4999995;
                }
                ABSORBING => {
                    self.print(648);
                    p = self.def_ref;
                }
                _ => {}
            };
            self.print_char(63);
            self.print_ln();
            self.show_token_list(self.link(p), 0, ERROR_LINE - 10);
        }
    }
    /// Prints where the scanner is.
    ///
    /// The status at each level is indicated by printing two lines, where the first
    /// line indicates what was read so far and the second line shows what remains
    /// to be read. The context is cropped, if necessary, so that the first line
    /// contains at most `half_error_line` characters, and the second contains
    /// at most `error_line`. Non-current input levels whose `token_type` is
    /// ‘`backed_up`’ are shown only if they have not been fully read.
    ///
    /// §339
    pub fn show_context(&mut self) {
        let mut old_setting: i32 = 0;
        let mut nn: i32 = 0;
        let mut bottom_line: bool = false;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut l: i32 = 0;
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        self.base_ptr = self.input_ptr;
        self.input_stack[self.base_ptr as usize] = self.cur_input;
        nn = -1;
        bottom_line = false;
        'l30: loop {
            self.cur_input = self.input_stack[self.base_ptr as usize];
            if self.state() != TOKEN_LIST {
                if self.name() > 19 || self.base_ptr == 0 {
                    bottom_line = true;
                }
            }
            if self.base_ptr == self.input_ptr || bottom_line
                || nn < self.error_context_lines()
            {
                if self.base_ptr == self.input_ptr || self.state() != TOKEN_LIST
                    || self.token_type() != BACKED_UP || self.loc() != 0
                {
                    self.tally = 0;
                    old_setting = self.selector;
                    if self.state() != TOKEN_LIST {
                        if self.name() <= 17 {
                            if self.terminal_input() {
                                if self.base_ptr == 0 {
                                    self.print_nl(649);
                                } else {
                                    self.print_nl(650);
                                };
                            } else {
                                self.print_nl(651);
                                if self.name() == 17 {
                                    self.print_char(42);
                                } else {
                                    self.print_int(self.name() - 1);
                                };
                                self.print_char(62);
                            };
                        } else {
                            self.print_nl(652);
                            if self.index() == self.in_open {
                                self.print_int(self.line);
                            } else {
                                self.print_int(
                                    self.line_stack[(self.index() + 1 - 1) as usize],
                                );
                            };
                        };
                        self.print_char(32);
                        l = self.tally;
                        self.tally = 0;
                        self.selector = PSEUDO;
                        self.trick_count = 1000000;
                        if self.buffer[self.limit() as usize] as i32
                            == self.end_line_char()
                        {
                            j = self.limit();
                        } else {
                            j = self.limit() + 1;
                        };
                        if j > 0 {
                            for i0 in self.start()..=j - 1 {
                                i = i0;
                                if i == self.loc() {
                                    self.first_count = self.tally;
                                    self.trick_count = self.tally + 1 + ERROR_LINE
                                        - HALF_ERROR_LINE;
                                    if self.trick_count < ERROR_LINE {
                                        self.trick_count = ERROR_LINE;
                                    }
                                }
                                self.print(self.buffer[i as usize] as i32);
                            }
                        }
                    } else {
                        match self.token_type() {
                            PARAMETER => {
                                self.print_nl(653);
                            }
                            U_TEMPLATE | V_TEMPLATE => {
                                self.print_nl(654);
                            }
                            BACKED_UP => {
                                if self.loc() == 0 {
                                    self.print_nl(655);
                                } else {
                                    self.print_nl(656);
                                };
                            }
                            INSERTED => {
                                self.print_nl(657);
                            }
                            MACRO => {
                                self.print_ln();
                                self.print_cs(self.name());
                            }
                            OUTPUT_TEXT => {
                                self.print_nl(658);
                            }
                            EVERY_PAR_TEXT => {
                                self.print_nl(659);
                            }
                            EVERY_MATH_TEXT => {
                                self.print_nl(660);
                            }
                            EVERY_DISPLAY_TEXT => {
                                self.print_nl(661);
                            }
                            EVERY_HBOX_TEXT => {
                                self.print_nl(662);
                            }
                            EVERY_VBOX_TEXT => {
                                self.print_nl(663);
                            }
                            EVERY_JOB_TEXT => {
                                self.print_nl(664);
                            }
                            EVERY_CR_TEXT => {
                                self.print_nl(665);
                            }
                            MARK_TEXT => {
                                self.print_nl(666);
                            }
                            EVERY_EOF_TEXT => {
                                self.print_nl(667);
                            }
                            WRITE_TEXT => {
                                self.print_nl(668);
                            }
                            _ => {
                                self.print_nl(63);
                            }
                        };
                        l = self.tally;
                        self.tally = 0;
                        self.selector = PSEUDO;
                        self.trick_count = 1000000;
                        if self.token_type() < MACRO {
                            self.show_token_list(self.start(), self.loc(), 100000);
                        } else {
                            self.show_token_list(
                                self.link(self.start()),
                                self.loc(),
                                100000,
                            );
                        };
                    };
                    self.selector = old_setting;
                    if self.trick_count == 1000000 {
                        self.first_count = self.tally;
                        self.trick_count = self.tally + 1 + ERROR_LINE
                            - HALF_ERROR_LINE;
                        if self.trick_count < ERROR_LINE {
                            self.trick_count = ERROR_LINE;
                        }
                    }
                    if self.tally < self.trick_count {
                        m = self.tally - self.first_count;
                    } else {
                        m = self.trick_count - self.first_count;
                    };
                    if l + self.first_count <= HALF_ERROR_LINE {
                        p = 0;
                        n = l + self.first_count;
                    } else {
                        self.print(279);
                        p = l + self.first_count - HALF_ERROR_LINE + 3;
                        n = HALF_ERROR_LINE;
                    };
                    for i1 in p..=self.first_count - 1 {
                        q = i1;
                        self.print_char(
                            self.trick_buf[(q % ERROR_LINE) as usize] as i32,
                        );
                    }
                    self.print_ln();
                    for i2 in 1..=n {
                        q = i2;
                        self.print_char(32);
                    }
                    if m + n <= ERROR_LINE {
                        p = self.first_count + m;
                    } else {
                        p = self.first_count + (ERROR_LINE - n - 3);
                    };
                    for i3 in self.first_count..=p - 1 {
                        q = i3;
                        self.print_char(
                            self.trick_buf[(q % ERROR_LINE) as usize] as i32,
                        );
                    }
                    if m + n > ERROR_LINE {
                        self.print(279);
                    }
                    nn += 1;
                }
            } else if nn == self.error_context_lines() {
                self.print_nl(279);
                nn += 1;
            }
            if bottom_line {
                break 'l30;
            }
            self.base_ptr -= 1;
        };
        self.cur_input = self.input_stack[self.input_ptr as usize];
    }
}
