//! Error messages, and how the run went.
//!
//! Methods of [`Weave`]:
//!
//! - [`error`](crate::Weave::error): Prints ‘`.`’ and location of error message.
//!
//! # Reporting errors to the user
//!
//! Part 4 of the book, §29 to §35.
//!
//! ## §29
//!
//! The `WEAVE` processor operates in three phases: first it inputs the source
//! file and stores cross-reference data, then it inputs the source once again and
//! produces the TeX output file, and finally it sorts and outputs the index.
//!
//! The global variables [`phase_one`] and [`phase_three`] tell which Phase we are in.
//!
//! ## §30
//!
//! If an error is detected while we are debugging,
//! we usually want to look at the contents of memory.
//! A special procedure will be declared later for this purpose.
//!
//! ## §32
//!
//! The error locations can be indicated by using the global variables
//! [`loc`], [`line`], and [`changing`], which tell respectively the first
//! unlooked-at position in [`buffer`], the current line number, and whether or not
//! the current line is from [`change_file`] or [`web_file`].
//! This routine should be modified on systems whose standard text editor
//! has special line-numbering conventions.
//!
//! ## §34
//!
//! Sometimes the program’s behavior is far different from what it should be,
//! and `WEAVE` prints an error message that is really for the `WEAVE`
//! maintenance person, not the user. In such cases the program says
//! `confusion('indication of where we are')`.
//!
//! ## §35
//!
//! An overflow stop occurs if `WEAVE`’s tables aren’t large enough.
//!
//! [`buffer`]: field@crate::files::Files::buffer
//! [`change_file`]: field@crate::files::Files::change_file
//! [`changing`]: field@crate::input::Input::changing
//! [`line`]: field@crate::input::Input::line
//! [`loc`]: field@crate::input::Input::loc
//! [`phase_one`]: field@crate::errors::ErrorState::phase_one
//! [`phase_three`]: field@crate::errors::ErrorState::phase_three
//! [`web_file`]: field@crate::files::Files::web_file

use crate::Weave;
use crate::config::{ERROR_MESSAGE, History};
use crate::chars::TAB_MARK;
use crate::parser::scraps::Exit;

/// Error messages, and how the run went.
pub struct ErrorState {
    /// How bad was this run?
    ///
    /// §9
    pub history: History,
    /// `true` in Phase I, `false` in Phases II and III.
    ///
    /// §29
    pub phase_one: bool,
    /// `true` in Phase III, `false` in Phases I and II.
    ///
    /// §29
    pub phase_three: bool,
}

impl Default for ErrorState {
    fn default() -> Self {
        ErrorState {
            history: History(0),
            phase_one: false,
            phase_three: false,
        }
    }
}

/// The `jump_out` procedure just cuts across all active procedure levels
/// and jumps out of the program. This is the only non-local `goto` statement
/// in `WEAVE`. It is used when no recovery from a particular error has
/// been provided.
///
/// Some Pascal compilers do not implement non-local `goto` statements.
/// In such cases the code that appears at label `end_of_WEAVE` should be
/// copied into the `jump_out` procedure, followed by a call to a system procedure
/// that terminates the program.
///
/// §33
pub fn jump_out() -> Result<(), Exit> {
    Err(Exit::Label(9999))
}

/// # Error messages, and how the run went
///
/// See [`errors`](crate::errors).
impl Weave {
    /// Prints ‘`.`’ and location of error message.
    ///
    /// The command ‘`err_print('! Error message')`’ will report a syntax error to
    /// the user, by printing the error message at the beginning of a new line and
    /// then giving an indication of where the error was spotted in the source file.
    /// Note that no period follows the error message, since the error routine
    /// will automatically supply a period.
    ///
    /// The actual error indications are provided by a procedure called `error`.
    /// However, error messages are not actually reported during phase one,
    /// since errors detected on the first pass will be detected again
    /// during the second.
    ///
    /// §31
    pub fn error(&mut self) {
        let mut k: i32 = 0;
        let mut l: i32 = 0;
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
                    self.chars.xchr[self.files.buffer[(k - 1) as usize] as i32 as usize],
                );
        }
        if self.files.buffer[self.input.limit as usize] as i32 == 124 {
            self.files.term_out.write_char(self.chars.xchr[124]);
        }
        self.files.term_out.write_char(b' ');
        self.files.term_out.flush();
        self.errors.history = ERROR_MESSAGE;
    }
}
