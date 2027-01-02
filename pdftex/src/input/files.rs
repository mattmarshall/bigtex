//! Opening, reading and closing files.
//!
//! Methods of [`Tex`]:
//!
//! - [`input_ln`](crate::Tex::input_ln): Inputs the next line or returns `false`.
//! - [`init_terminal`](crate::Tex::init_terminal): Gets the terminal input started.
//!
//! # Input and output
//!
//! Part 3 of the book, §31 to §43.
//!
//! ## §31
//!
//! The bane of portability is the fact that different operating systems treat
//! input and output quite differently, perhaps because computer scientists
//! have not given sufficient attention to this problem. People have felt somehow
//! that input and output are not part of “real” programming. Well, it is true
//! that some kinds of programming are more fun than others. With existing
//! input/output conventions being so diverse and so messy, the only sources of
//! joy in such parts of the code are the rare occasions when one can find a
//! way to make the program a little less bad than it might have been. We have
//! two choices, either to attack I/O now and get it over with, or to postpone
//! I/O until near the end. Neither prospect is very attractive, so let’s
//! get it over with.
//!
//! The basic operations we need to do are (1) inputting and outputting of
//! text, to or from a file or the user’s terminal; (2) inputting and
//! outputting of eight-bit bytes, to or from a file; (3) instructing the
//! operating system to initiate (“open”) or to terminate (“close”) input or
//! output from a specified file; (4) testing whether the end of an input
//! file has been reached.
//!
//! TeX needs to deal with two kinds of files.
//! We shall use the term `alpha_file` for a file that contains textual data,
//! and the term `byte_file` for a file that contains eight-bit binary information.
//! These two types turn out to be the same on many computers, but
//! sometimes there is a significant distinction, so we shall be careful to
//! distinguish between them. Standard protocols for transferring
//! such files from computer to computer, via high-speed networks, are
//! now becoming available to more and more communities of users.
//!
//! The program actually makes use also of a third kind of file, called a
//! `word_file`, when dumping and reloading base information for its own
//! initialization.  We shall define a word file later; but it will be possible
//! for us to specify simple operations on word files before they are defined.
//!
//! ## §32
//!
//! Most of what we need to do with respect to input and output can be handled
//! by the I/O facilities that are standard in Pascal, i.e., the routines
//! called `get`, `put`, `eof`, and so on. But
//! standard Pascal does not allow file variables to be associated with file
//! names that are determined at run time, so it cannot be used to implement
//! TeX; some sort of extension to Pascal’s ordinary `reset` and `rewrite`
//! is crucial for our purposes. We shall assume that [`name_of_file`] is a variable
//! of an appropriate type such that the Pascal run-time system being used to
//! implement TeX can open a file whose external name is specified by
//! [`name_of_file`].
//!
//! ## §35
//!
//! Binary input and output are done with Pascal’s ordinary `get` and `put`
//! procedures, so we don’t have to make any other special arrangements for
//! binary I/O. Text output is also easy to do with standard Pascal routines.
//! The treatment of text input is more difficult, however, because
//! of the necessary translation to `ASCII_code` values.
//! TeX’s conventions should be efficient, and they should
//! blend nicely with the user’s operating environment.
//!
//! ## §36
//!
//! Input from text files is read one line at a time, using a routine called
//! [`input_ln`]. This function is defined in terms of global variables called
//! [`buffer`], [`first`], and [`last`] that will be described in detail later; for
//! now, it suffices for us to know that [`buffer`] is an array of `ASCII_code`
//! values, and that [`first`] and [`last`] are indices into this array
//! representing the beginning and ending of a line of text.
//!
//! ## §38
//!
//! The user’s terminal acts essentially like other files of text, except
//! that it is used both for input and for output. When the terminal is
//! considered an input file, the file variable is called [`term_in`], and when it
//! is considered an output file the file variable is [`term_out`].
//!
//! ## §39
//!
//! Here is how to open the terminal files
//! in Pascal-H. The ‘`/I`’ switch suppresses the first `get`.
//!
//! ## §40
//!
//! Sometimes it is necessary to synchronize the input/output mixture that
//! happens on the user’s terminal, and three system-dependent
//! procedures are used for this
//! purpose. The first of these, `update_terminal`, is called when we want
//! to make sure that everything we have output to the terminal so far has
//! actually left the computer’s internal buffers and been sent.
//! The second, `clear_terminal`, is called when we wish to cancel any
//! input that the user may have typed ahead (since we are about to
//! issue an unexpected error message). The third, `wake_up_terminal`,
//! is supposed to revive the terminal if the user has disabled it by
//! some instruction to the operating system.  The following macros show how
//! these operations can be specified in Pascal-H:
//!
//! ## §41
//!
//! We need a special routine to read the first line of TeX input from
//! the user’s terminal. This line is different because it is read before we
//! have opened the transcript file; there is sort of a “chicken and
//! egg” problem here. If the user types ‘`\input paper`’ on the first
//! line, or if some macro invoked by that line does such an `\input`,
//! the transcript file will be named ‘`paper.log`’; but if no `\input`
//! commands are performed during the first line of terminal input, the transcript
//! file will acquire its default name ‘`texput.log`’. (The transcript file
//! will not contain error messages generated by the first line before the
//! first `\input` command.)
//!
//! The first line is even more special if we are lucky enough to have an operating
//! system that treats TeX differently from a run-of-the-mill Pascal object
//! program. It’s nice to let the user start running a TeX job by typing
//! a command line like ‘`tex paper`’; in such a case, TeX will operate
//! as if the first line of input were ‘`paper`’, i.e., the first line will
//! consist of the remainder of the command line, after the part that invoked
//! TeX.
//!
//! The first line is special also because it may be read before TeX has
//! input a format file. In such cases, normal error messages cannot yet
//! be given. The following code uses concepts that will be explained later.
//! (If the Pascal compiler does not support non-local `goto`, the
//! statement ‘`goto final_end`’ should be replaced by something that
//! quietly terminates the program.)
//!
//! ## §42
//!
//! Different systems have different ways to get started. But regardless of
//! what conventions are adopted, the routine that initializes the terminal
//! should satisfy the following specifications:
//!
//! - 1)It should open file [`term_in`] for input from the
//! terminal. (The file [`term_out`] will already be open for output to the
//! terminal.)
//!
//! - 2)If the user has given a command line, this line should be
//! considered the first line of terminal input. Otherwise the
//! user should be prompted with ‘`**`’, and the first line of input
//! should be whatever is typed in response.
//!
//! - 3)The first line of input, which might or might not be a
//! command line, should appear in locations [`first`] to `last-1` of the
//! [`buffer`] array.
//!
//! - 4)The global variable [`loc`] should be set so that the
//! character to be read next by TeX is in `buffer[loc]`. This
//! character should not be blank, and we should have `loc<last`.
//!
//! (It may be necessary to prompt the user several times
//! before a non-blank line comes in. The prompt is ‘`**`’ instead of the
//! later ‘`*`’ because the meaning is slightly different: ‘`\input`’ need
//! not be typed immediately after ‘`**`’.)
//!
//! [`buffer`]: field@crate::input::Input::buffer
//! [`first`]: field@crate::input::Input::first
//! [`input_ln`]: crate::Tex::input_ln
//! [`last`]: field@crate::input::Input::last
//! [`loc`]: crate::input::Input::loc
//! [`name_of_file`]: field@crate::input::names::FileNames::name_of_file
//! [`term_in`]: field@crate::input::Input::term_in
//! [`term_out`]: field@crate::print::Printer::term_out

use crate::Tex;
use crate::config::BUF_SIZE;
use crate::strings::StrNumber;
use crate::strings::chars::CARRIAGE_RETURN;
use crate::errors::Exit;
use crate::memory::word::MemoryWord;
use crate::input::Input;
use crate::input::names::FileNames;
use pascal_rt::{PascalFile, TextFile, take};

impl FileNames {
    /// Open a text file for input.
    ///
    /// The Pascal-H compiler with which the present version of TeX was prepared has
    /// extended the rules of Pascal in a very convenient way. To open file `f`,
    /// we can write
    ///
    /// ~~~text
    /// \vbox{\halign{#\hfil\qquad&#\hfil\cr
    /// |reset(f,,'/O')|&for input;\cr
    /// |rewrite(f,,'/O')|&for output.\cr}}
    /// ~~~
    ///
    /// The ‘[`name`]’ parameter, which is of type ‘**packed array
    /// `[⟨any⟩]` of `char`**’, stands for the name of
    /// the external file that is being opened for input or output.
    /// Blank spaces that might appear in [`name`] are ignored.
    ///
    /// The ‘`/O`’ parameter tells the operating system not to issue its own
    /// error messages if something goes wrong. If a file of the specified name
    /// cannot be found, or if such a file cannot be opened for some other reason
    /// (e.g., someone may already be trying to write the same file), we will have
    /// `erstat(f)<>0` after an unsuccessful `reset` or `rewrite`.  This allows
    /// TeX to undertake appropriate corrective action.
    ///
    /// TeX’s file-opening procedures return `false` if no file identified by
    /// [`name_of_file`] could be opened.
    ///
    /// §33
    ///
    /// [`name`]: crate::input::Input::name
    /// [`name_of_file`]: field@crate::input::names::FileNames::name_of_file
    pub fn a_open_in(&mut self, f: &mut TextFile) -> bool {
        let mut ret: bool = false;
        f.reset(&self.name_of_file, false);
        ret = f.erstat() == 0;
        ret
    }

    /// Open a text file for output.
    ///
    /// §33
    pub fn a_open_out(&mut self, f: &mut TextFile) -> bool {
        let mut ret: bool = false;
        f.rewrite(&self.name_of_file);
        ret = f.erstat() == 0;
        ret
    }

    /// Open a binary file for input.
    ///
    /// §33
    pub fn b_open_in(&mut self, f: &mut PascalFile<u8>) -> bool {
        let mut ret: bool = false;
        f.reset(&self.name_of_file, false);
        ret = f.erstat() == 0;
        ret
    }

    /// Open a binary file for output.
    ///
    /// §33
    pub fn b_open_out(&mut self, f: &mut PascalFile<u8>) -> bool {
        let mut ret: bool = false;
        f.rewrite(&self.name_of_file);
        ret = f.erstat() == 0;
        ret
    }

    /// Open a word file for input.
    ///
    /// §33
    pub fn w_open_in(&mut self, f: &mut PascalFile<MemoryWord>) -> bool {
        let mut ret: bool = false;
        f.reset(&self.name_of_file, false);
        ret = f.erstat() == 0;
        ret
    }

    /// Open a word file for output.
    ///
    /// §33
    pub fn w_open_out(&mut self, f: &mut PascalFile<MemoryWord>) -> bool {
        let mut ret: bool = false;
        f.rewrite(&self.name_of_file);
        ret = f.erstat() == 0;
        ret
    }
}

impl Input {
    /// Location of first unread character in [`buffer`].
    ///
    /// §42
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub fn loc(&self) -> i32 {
        self.cur_input.loc_field
    }

    /// Location of first unread character in [`buffer`].
    ///
    /// §42
    ///
    /// [`buffer`]: field@crate::input::Input::buffer
    pub fn set_loc(&mut self, v: i32) {
        self.cur_input.loc_field = v;
    }
}

/// Close a text file.
///
/// Files can be closed with the Pascal-H routine ‘`close(f)`’, which
/// should be used when all input or output with respect to `f` has been completed.
/// This makes `f` available to be opened again, if desired; and if `f` was used for
/// output, the `close` operation makes the corresponding external file appear
/// on the user’s area, ready to be read.
///
/// These procedures should not generate error messages if a file is
/// being closed before it has been successfully opened.
///
/// §34
pub fn a_close(f: &mut TextFile) {
    f.close();
}

/// Close a binary file.
///
/// §34
pub fn b_close(f: &mut PascalFile<u8>) {
    f.close();
}

/// Close a word file.
///
/// §34
pub fn w_close(f: &mut PascalFile<MemoryWord>) {
    f.close();
}

/// # Opening, reading and closing files
///
/// See [`input::files`](crate::input::files).
impl Tex {
    /// Inputs the next line or returns `false`.
    ///
    /// The `input_ln` function brings the next line of input from the specified
    /// file into available positions of the buffer array and returns the value
    /// `true`, unless the file has already been entirely read, in which case it
    /// returns `false` and sets `last:=first`.  In general, the `ASCII_code`
    /// numbers that represent the next line of the file are input into
    /// `buffer[first]`, `buffer[first+1]`, …, `buffer[last-1]`; and the
    /// global variable [`last`] is set equal to [`first`] plus the length of the
    /// line. Trailing blanks are removed from the line; thus, either `last=first`
    /// (in which case the line was entirely blank) or `buffer[last-1]<>" "`.
    ///
    /// An overflow error is given, however, if the normal actions of `input_ln`
    /// would make `last>=buf_size`; this is done so that other parts of TeX can safely look at the contents of `buffer[last+1]` without overstepping
    /// the bounds of the [`buffer`] array. Upon entry to `input_ln`, the condition
    /// `first<buf_size` will always hold, so that there is always room for an
    /// “empty” line.
    ///
    /// The variable [`max_buf_stack`], which is used to keep track of how large
    /// the [`buf_size`] parameter must be to accommodate the present job, is
    /// also kept up to date by `input_ln`.
    ///
    /// If the `bypass_eoln` parameter is `true`, `input_ln` will do a `get`
    /// before looking at the first character of the line; this skips over
    /// an `eoln` that was in `f^`. The procedure does not do a `get` when it
    /// reaches the end of the line; therefore it can be used to acquire input
    /// from the user’s terminal as well as from ordinary text files.
    ///
    /// Standard Pascal says that a file should have `eoln` immediately
    /// before `eof`, but TeX needs only a weaker restriction: If `eof`
    /// occurs in the middle of a line, the system function `eoln` should return
    /// a `true` result (even though `f^` will be undefined).
    ///
    /// Since the inner loop of `input_ln` is part of TeX’s “inner loop”—each
    /// character of input comes in at this place—it is wise to reduce system
    /// overhead by making use of special routines that read in an entire array
    /// of characters at once, if such routines are available. The following
    /// code uses standard Pascal to illustrate what needs to be done, but
    /// finer tuning is often possible at well-developed Pascal sites.
    ///
    /// §37
    ///
    /// [`buf_size`]: crate::config::BUF_SIZE
    /// [`buffer`]: field@crate::input::Input::buffer
    /// [`first`]: field@crate::input::Input::first
    /// [`last`]: field@crate::input::Input::last
    /// [`max_buf_stack`]: field@crate::input::Input::max_buf_stack
    pub fn input_ln(
        &mut self,
        f: &mut TextFile,
        mut bypass_eoln: bool,
    ) -> Result<bool, Exit> {
        let mut ret: bool = false;
        let mut last_nonblank: i32 = 0;
        if bypass_eoln {
            if !f.eof() {
                f.get();
            }
        }
        self.input.last = self.input.first;
        if f.eof() {
            ret = false;
        } else {
            last_nonblank = self.input.first;
            while !f.eoln() {
                if self.input.last >= self.input.max_buf_stack {
                    self.input.max_buf_stack = self.input.last + 1;
                    if self.input.max_buf_stack == BUF_SIZE {
                        if self.job.format_ident == 0 {
                            self.printer.term_out.write_text(b"Buffer size exceeded!");
                            self.printer.term_out.write_ln();
                            return Err(Exit::Label(9999));
                        } else {
                            self.input.cur_input.loc_field = self.input.first;
                            self.input.cur_input.limit_field = self.input.last - 1;
                            return Err(Exit::Overflow(StrNumber(258), BUF_SIZE));
                        };
                    }
                }
                self.input.buffer[self.input.last as usize] = self
                    .strings
                    .xord[f.cur as usize] as i32 as u8;
                f.get();
                self.input.last += 1;
                if self.input.buffer[(self.input.last - 1) as usize] as i32 != 32
                    && self.input.buffer[(self.input.last - 1) as usize] as i32
                        != CARRIAGE_RETURN
                {
                    last_nonblank = self.input.last;
                }
            }
            self.input.last = last_nonblank;
            ret = true;
        };
        Ok(ret)
    }

    /// Gets the terminal input started.
    ///
    /// The following program does the required initialization
    /// without retrieving a possible command line.
    /// It should be clear how to modify this routine to deal with command lines,
    /// if the system permits them.
    ///
    /// §43
    pub fn init_terminal(&mut self) -> Result<bool, Exit> {
        let mut ret: bool = false;
        self.input.term_in.reset(b"TTY:", true);
        loop {
            self.printer.term_out.write_text(b"**");
            self.printer.term_out.flush();
            if !{
                let mut t0 = take(&mut self.input.term_in);
                let r1 = self.input_ln(&mut t0, true);
                self.input.term_in = t0;
                r1?
            } {
                self.printer.term_out.write_ln();
                self.printer
                    .term_out
                    .write_text(b"! End of file on the terminal... why?");
                ret = false;
                return Ok(ret);
            }
            self.input.set_loc(self.input.first);
            while self.input.loc() < self.input.last
                && self.input.buffer[self.input.loc() as usize] as i32 == 32
            {
                self.input.set_loc(self.input.loc() + 1);
            }
            if self.input.loc() < self.input.last {
                ret = true;
                return Ok(ret);
            }
            self.printer
                .term_out
                .write_text(b"Please type the name of your input file.");
            self.printer.term_out.write_ln();
        };
        Ok(ret)
    }
}
