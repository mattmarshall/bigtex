//! Error messages, and how the run went.
//!
//! Methods of [`Tangle`]:
//!
//! - [`error`](crate::Tangle::error): Prints ’`.`’ and location of error message.
//!
//! # Reporting errors to the user
//!
//! Part 4 of the book, §29 to §36.
//!
//! ## §29
//!
//! The `TANGLE` processor operates in two phases: first it inputs the source
//! file and stores a compressed representation of the program, then it produces
//! the Pascal output from the compressed representation.
//!
//! The global variable [`phase_one`] tells whether we are in Phase I or not.
//!
//! ## §30
//!
//! If an error is detected while we are debugging,
//! we usually want to look at the contents of memory.
//! A special procedure will be declared later for this purpose.
//!
//! ## §32
//!
//! The error locations during Phase I can be indicated by using the global
//! variables [`loc`], [`line`], and [`changing`], which tell respectively the first
//! unlooked-at position in [`buffer`], the current line number, and whether or not
//! the current line is from [`change_file`] or [`web_file`].
//! This routine should be modified on systems whose standard text editor
//! has special line-numbering conventions.
//!
//! ## §33
//!
//! The position of errors detected during the second phase can be indicated
//! by outputting the partially-filled output buffer, which contains [`out_ptr`]
//! entries.
//!
//! ## §35
//!
//! Sometimes the program’s behavior is far different from what it should be,
//! and `TANGLE` prints an error message that is really for the `TANGLE`
//! maintenance person, not the user. In such cases the program says
//! `confusion('indication of where we are')`.
//!
//! ## §36
//!
//! An overflow stop occurs if `TANGLE`’s tables aren’t large enough.
//!
//! [`buffer`]: field@crate::files::Files::buffer
//! [`change_file`]: field@crate::files::Files::change_file
//! [`changing`]: field@crate::input::Input::changing
//! [`line`]: field@crate::input::Input::line
//! [`loc`]: field@crate::input::Input::loc
//! [`out_ptr`]: field@crate::output::Output::out_ptr
//! [`phase_one`]: field@crate::errors::ErrorState::phase_one
//! [`web_file`]: field@crate::files::Files::web_file

use crate::Tangle;
use crate::config::{ERROR_MESSAGE, History};
use crate::chars::TAB_MARK;

/// Where the program goes on when a routine leaves all that called it.
pub enum Exit {
    /// At this label of the main program.
    Label(i32),
}

/// Error messages, and how the run went.
pub struct ErrorState {
    /// How bad was this run?
    ///
    /// §9
    pub history: History,
    /// `true` in Phase I, `false` in Phase II.
    ///
    /// §29
    pub phase_one: bool,
}

impl Default for ErrorState {
    fn default() -> Self {
        ErrorState {
            history: History(0),
            phase_one: false,
        }
    }
}

/// The `jump_out` procedure just cuts across all active procedure levels
/// and jumps out of the program. This is the only non-local `goto` statement
/// in `TANGLE`. It is used when no recovery from a particular error has
/// been provided.
///
/// Some Pascal compilers do not implement non-local `goto` statements.
/// In such cases the code that appears at label `end_of_TANGLE` should be
/// copied into the `jump_out` procedure, followed by a call to a system procedure
/// that terminates the program.
///
/// §34
pub fn jump_out() -> Result<(), Exit> {
    Err(Exit::Label(9999))
}

/// # Error messages, and how the run went
///
/// See [`errors`](crate::errors).
impl Tangle {
    /// Prints ’`.`’ and location of error message.
    ///
    /// During the first phase, syntax errors are reported to the user by saying
    ///
    /// ~~~text
    /// `err_print('! Error message')',
    /// ~~~
    ///
    /// followed by ‘[`jump_out`]’ if no recovery from the error is provided.
    /// This will print the error message followed by an indication of where the error
    /// was spotted in the source file. Note that no period follows the error message,
    /// since the error routine will automatically supply a period.
    ///
    /// Errors that are noticed during the second phase are reported to the user
    /// in the same fashion, but the error message will be
    /// followed by an indication of where the error was spotted in the output file.
    ///
    /// The actual error indications are provided by a procedure called `error`.
    ///
    /// §31
    ///
    /// [`jump_out`]: crate::errors::jump_out
    pub fn error(&mut self) {
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut l: i32 = 0;
        if self.errors.phase_one {
            if self.input.changing {
                self.files.term_out.write_text(b". (change file ");
            } else {
                self.files.term_out.write_text(b". (");
            };
            self.files.term_out.write_text(b"l.");
            self.files.term_out.write_int(self.input.line, 1);
            self.files.term_out.write_char(b')');
            self.files.term_out.write_ln();
            if self.input.loc >= self.input.limit {
                l = self.input.limit;
            } else {
                l = self.input.loc;
            };
            for i0 in 1..=l {
                k = i0;
                if self.files.buffer[(k - 1) as usize] as i32 == TAB_MARK {
                    self.files.term_out.write_char(b' ');
                } else {
                    self.files
                        .term_out
                        .write_char(
                            self
                                .chars
                                .xchr[self.files.buffer[(k - 1) as usize] as i32 as usize],
                        );
                };
            }
            self.files.term_out.write_ln();
            for i1 in 1..=l {
                k = i1;
                self.files.term_out.write_char(b' ');
            }
            for i2 in l + 1..=self.input.limit {
                k = i2;
                self.files
                    .term_out
                    .write_char(
                        self
                            .chars
                            .xchr[self.files.buffer[(k - 1) as usize] as i32 as usize],
                    );
            }
            self.files.term_out.write_char(b' ');
        } else {
            self.files.term_out.write_text(b". (l.");
            self.files.term_out.write_int(self.input.line, 1);
            self.files.term_out.write_char(b')');
            self.files.term_out.write_ln();
            for i3 in 1..=self.output.out_ptr {
                j = i3;
                self.files
                    .term_out
                    .write_char(
                        self
                            .chars
                            .xchr[self.output.out_buf[(j - 1) as usize] as i32 as usize],
                    );
            }
            self.files.term_out.write_text(b"... ");
        };
        self.files.term_out.flush();
        self.errors.history = ERROR_MESSAGE;
    }
}
