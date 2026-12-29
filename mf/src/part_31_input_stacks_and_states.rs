//! Part 31: Input stacks and states
//!
//! # §627
//!
//! The state of METAFONT’s input mechanism appears in the input stack, whose
//! entries are records with five fields, called `index`, `start`, `loc`,
//! `limit`, and `name`. The top element of this stack is maintained in a
//! global variable for which no subscripting needs to be done; the other
//! elements of the stack appear in an array. Hence the stack is declared thus:
//!
//! # §629
//!
//! We’ve already defined the special variable `loc==cur_input.loc_field`
//! in our discussion of basic input-output routines. The other components of
//! `cur_input` are defined in the same way:
//!
//! # §630
//!
//! Let’s look more closely now at the five control variables
//! (`index`, `start`, `loc`, `limit`, `name`),
//! assuming that METAFONT is reading a line of characters that have been input
//! from some file or from the user’s terminal. There is an array called
//! `buffer` that acts as a stack of all lines of characters that are
//! currently being read from files, including all lines on subsidiary
//! levels of the input stack that are not yet completed. METAFONT will return to
//! the other lines when it is finished with the present input file.
//!
//! (Incidentally, on a machine with byte-oriented addressing, it would be
//! appropriate to combine `buffer` with the `str_pool` array,
//! letting the buffer entries grow downward from the top of the string pool
//! and checking that these two tables don’t bump into each other.)
//!
//! The line we are currently working on begins in position `start` of the
//! buffer; the next character we are about to read is `buffer[loc]`; and
//! `limit` is the location of the last character present. We always have
//! `loc<=limit`. For convenience, `buffer[limit]` has been set to `"%"`, so
//! that the end of a line is easily sensed.
//!
//! The `name` variable is a string number that designates the name of
//! the current file, if we are reading a text file. It is 0 if we
//! are reading from the terminal for normal input, or 1 if we are executing a
//! `readstring` command, or 2 if we are reading a string that was
//! moved into the buffer by `scantokens`.
//!
//! # §631
//!
//! Additional information about the current line is available via the
//! `index` variable, which counts how many lines of characters are present
//! in the buffer below the current level. We have `index=0` when reading
//! from the terminal and prompting the user for each line; then if the user types,
//! e.g., ‘`input font`’, we will have `index=1` while reading
//! the file `font.mf`. However, it does not follow that `index` is the
//! same as the input stack pointer, since many of the levels on the input
//! stack may come from token lists.
//!
//! The global variable `in_open` is equal to the `index`
//! value of the highest non-token-list level. Thus, the number of partially read
//! lines in the buffer is `in_open+1`, and we have `in_open=index`
//! when we are not reading a token list.
//!
//! If we are not currently reading from the terminal,
//! we are reading from the file variable `input_file[index]`. We use
//! the notation `terminal_input` as a convenient abbreviation for `name=0`,
//! and `cur_file` as an abbreviation for `input_file[index]`.
//!
//! The global variable `line` contains the line number in the topmost
//! open file, for use in error messages. If we are not reading from
//! the terminal, `line_stack[index]` holds the line number for the
//! enclosing level, so that `line` can be restored when the current
//! file has been read.
//!
//! If more information about the input state is needed, it can be
//! included in small arrays like those shown here. For example,
//! the current page or segment number in the input file might be
//! put into a variable `page`, maintained for enclosing levels in
//! ‘`page_stack:array[1..max_in_open] of integer`’
//! by analogy with `line_stack`.
//!
//! # §632
//!
//! However, all this discussion about input state really applies only to the
//! case that we are inputting from a file. There is another important case,
//! namely when we are currently getting input from a token list. In this case
//! `index>max_in_open`, and the conventions about the other state variables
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
//! - `name` points to the `eqtb` address of the macro
//! being expanded, if the current token list is a macro not defined by
//! `vardef`. Macros defined by `vardef` have `name=null`; their name
//! can be deduced by looking at their first two parameters.
//!
//! - `param_start`, which takes the place of `limit`, tells where
//! the parameters of the current macro or loop text begin in the `param_stack`.
//!
//! The `token_type` can take several values, depending on
//! where the current token list came from:
//!
//! `forever_text`, if the token list being scanned is the body of
//! a `forever` loop;
//!
//! `loop_text`, if the token list being scanned is the body of
//! a `for` or `forsuffixes` loop;
//!
//! `parameter`, if a `text` or `suffix` parameter is being scanned;
//!
//! `backed_up`, if the token list being scanned has been inserted as
//! ‘to be read again’;
//!
//! `inserted`, if the token list being scanned has been inserted as
//! part of error recovery;
//!
//! `macro`, if the expansion of a user-defined symbolic token is being
//! scanned.
//!
//! The token list begins with a reference count if and only if `token_type= macro`.
//!
//! # §633
//!
//! The `param_stack` is an auxiliary array used to hold pointers to the token
//! lists for parameters at the current level and subsidiary levels of input.
//! This stack grows at a different rate from the others.
//!
//! # §634
//!
//! Thus, the “current input state” can be very complicated indeed; there
//! can be many levels and each level can arise in a variety of ways. The
//! `show_context` procedure, which is used by METAFONT’s error-reporting routine to
//! print out the current input state on all levels down to the most recent
//! line of characters from an input file, illustrates most of these conventions.
//! The global variable `file_ptr` contains the lowest level that was
//! displayed by this procedure.
//!
//! # §637
//!
//! This routine should be changed, if necessary, to give the best possible
//! indication of where the current line resides in the input file.
//! For example, on some systems it is best to print both a page and line number.
//!
//! # §639
//!
//! The parameter that corresponds to a loop text is either a token list
//! (in the case of `forsuffixes`) or a “capsule” (in the case of `for`).
//! We’ll discuss capsules later; for now, all we need to know is that
//! the `link` field in a capsule parameter is `void` and that
//! `print_exp(p,0)` displays the value of capsule `p` in abbreviated form.
//!
//! # §640
//!
//! The first two parameters of a macro defined by `vardef` will be token
//! lists representing the macro’s prefix and “at point.” By putting these
//! together, we get the macro’s full name.
//!
//! # §641
//!
//! Now it is necessary to explain a little trick. We don’t want to store a long
//! string that corresponds to a token list, because that string might take up
//! lots of memory; and we are printing during a time when an error message is
//! being given, so we dare not do anything that might overflow one of METAFONT’s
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
//! # §642
//!
//! The following code tells the print routines to gather
//! the desired information.
//!
//! # §643
//!
//! And the following code uses the information after it has been gathered.
//!
//! # §644
//!
//! But the trick is distracting us from our current goal, which is to
//! understand the input state. So let’s concentrate on the data structures that
//! are being pseudoprinted as we finish up the `show_context` procedure.
//!
//! # §646
//!
//! Here is the missing piece of `show_token_list` that is activated when the
//! token beginning line 2 is about to be shown:
use super::*;
/// `token_type` code for texts to be reread.
///
/// §632
pub const BACKED_UP: i32 = 10;
/// `token_type` code for loop texts.
///
/// §632
pub const FOREVER_TEXT: i32 = 7;
/// `token_type` code for inserted texts.
///
/// §632
pub const INSERTED: i32 = 11;
/// `token_type` code for loop texts.
///
/// §632
pub const LOOP_TEXT: i32 = 8;
/// `token_type` code for macro replacement texts.
///
/// §632
pub const MACRO: i32 = 12;
/// `token_type` code for parameter texts.
///
/// §632
pub const PARAMETER: i32 = 9;
impl Mf {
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
    /// Starting position in `buffer`.
    ///
    /// §629
    pub fn start(&self) -> i32 {
        self.cur_input.start_field
    }
    /// Starting position in `buffer`.
    ///
    /// §629
    pub fn set_start(&mut self, v: i32) {
        self.cur_input.start_field = v;
    }
    /// End of current line in `buffer`.
    ///
    /// §629
    pub fn limit(&self) -> i32 {
        self.cur_input.limit_field
    }
    /// End of current line in `buffer`.
    ///
    /// §629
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
    pub fn token_type(&self) -> i32 {
        self.index()
    }
    /// Type of current token list.
    ///
    /// §632
    pub fn set_token_type(&mut self, v: i32) {
        self.set_index(v);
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
    /// Base of macro parameters in `param_stack`.
    ///
    /// §632
    pub fn param_start(&self) -> i32 {
        self.limit()
    }
    /// Base of macro parameters in `param_stack`.
    ///
    /// §632
    pub fn set_param_start(&mut self, v: i32) {
        self.set_limit(v);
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
    /// §635
    pub fn show_context(&mut self) {
        let mut old_setting: i32 = 0;
        let mut i: i32 = 0;
        let mut l: i32 = 0;
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        self.file_ptr = self.input_ptr;
        self.input_stack[self.file_ptr as usize] = self.cur_input;
        'l30: loop {
            self.cur_input = self.input_stack[self.file_ptr as usize];
            if self.file_ptr == self.input_ptr || self.file_state()
                || self.token_type() != BACKED_UP || self.loc() != MEM_MIN
            {
                self.tally = 0;
                old_setting = self.selector;
                if self.file_state() {
                    if self.name() <= 1 {
                        if self.terminal_input() && self.file_ptr == 0 {
                            self.print_nl(603);
                        } else {
                            self.print_nl(604);
                        };
                    } else if self.name() == 2 {
                        self.print_nl(605);
                    } else {
                        self.print_nl(606);
                        self.print_int(self.line);
                    };
                    self.print_char(32);
                    l = self.tally;
                    self.tally = 0;
                    self.selector = PSEUDO;
                    self.trick_count = 1000000;
                    if self.limit() > 0 {
                        for i0 in self.start()..=self.limit() - 1 {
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
                        FOREVER_TEXT => {
                            self.print_nl(607);
                        }
                        LOOP_TEXT => {
                            self.print_nl(612);
                            p = self.param_stack[self.param_start() as usize] as i32;
                            if p != MEM_MIN {
                                if self.link(p) == 1 {
                                    self.print_exp(p, 0);
                                } else {
                                    self.show_token_list(p, MEM_MIN, 20, self.tally);
                                };
                            }
                            self.print(613);
                        }
                        PARAMETER => {
                            self.print_nl(608);
                        }
                        BACKED_UP => {
                            if self.loc() == MEM_MIN {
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
                            if self.name() != MEM_MIN {
                                self.slow_print(self.text(self.name()));
                            } else {
                                p = self.param_stack[self.param_start() as usize] as i32;
                                if p == MEM_MIN {
                                    self.show_token_list(
                                        self.param_stack[(self.param_start() + 1) as usize] as i32,
                                        MEM_MIN,
                                        20,
                                        self.tally,
                                    );
                                } else {
                                    q = p;
                                    while self.link(q) != MEM_MIN {
                                        q = self.link(q);
                                    }
                                    self.set_link(
                                        q,
                                        self.param_stack[(self.param_start() + 1) as usize] as i32,
                                    );
                                    self.show_token_list(p, MEM_MIN, 20, self.tally);
                                    self.set_link(q, MEM_MIN);
                                };
                            };
                            self.print(501);
                        }
                        _ => {
                            self.print_nl(63);
                        }
                    };
                    l = self.tally;
                    self.tally = 0;
                    self.selector = PSEUDO;
                    self.trick_count = 1000000;
                    if self.token_type() != MACRO {
                        self.show_token_list(self.start(), self.loc(), 100000, 0);
                    } else {
                        self.show_macro(self.start(), self.loc(), 100000);
                    };
                };
                self.selector = old_setting;
                if self.trick_count == 1000000 {
                    self.first_count = self.tally;
                    self.trick_count = self.tally + 1 + ERROR_LINE - HALF_ERROR_LINE;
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
                    self.print(276);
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
                    self.print(276);
                }
            }
            if self.file_state() {
                if self.name() > 2 || self.file_ptr == 0 {
                    break 'l30;
                }
            }
            self.file_ptr -= 1;
        };
        self.cur_input = self.input_stack[self.input_ptr as usize];
    }
}
