//! Part 4: Reporting errors to the user
//!
//! # §29
//!
//! The `WEAVE` processor operates in three phases: first it inputs the source
//! file and stores cross-reference data, then it inputs the source once again and
//! produces the TeX output file, and finally it sorts and outputs the index.
//!
//! The global variables `phase_one` and `phase_three` tell which Phase we are in.
//!
//! # §30
//!
//! If an error is detected while we are debugging,
//! we usually want to look at the contents of memory.
//! A special procedure will be declared later for this purpose.
//!
//! # §32
//!
//! The error locations can be indicated by using the global variables
//! `loc`, `line`, and `changing`, which tell respectively the first
//! unlooked-at position in `buffer`, the current line number, and whether or not
//! the current line is from `change_file` or `web_file`.
//! This routine should be modified on systems whose standard text editor
//! has special line-numbering conventions.
//!
//! # §34
//!
//! Sometimes the program’s behavior is far different from what it should be,
//! and `WEAVE` prints an error message that is really for the `WEAVE`
//! maintenance person, not the user. In such cases the program says
//! `confusion('indication of where we are')`.
//!
//! # §35
//!
//! An overflow stop occurs if `WEAVE`’s tables aren’t large enough.
use super::*;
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
        if self.changing {
            self.term_out.write_text(b". (change file ");
        } else {
            self.term_out.write_text(b". (");
        };
        self.term_out.write_text(b"l.");
        self.term_out.write_int(self.line, 1);
        self.term_out.write_char(b')');
        self.term_out.write_ln();
        if self.loc >= self.limit {
            l = self.limit;
        } else {
            l = self.loc;
        };
        for i0 in 1..=l {
            k = i0;
            if self.buffer[(k - 1) as usize] as i32 == TAB_MARK {
                self.term_out.write_char(b' ');
            } else {
                self.term_out
                    .write_char(
                        self.xchr[self.buffer[(k - 1) as usize] as i32 as usize],
                    );
            };
        }
        self.term_out.write_ln();
        for i1 in 1..=l {
            k = i1;
            self.term_out.write_char(b' ');
        }
        for i2 in l + 1..=self.limit {
            k = i2;
            self.term_out
                .write_char(
                    self.xchr[self.buffer[(k - 1) as usize] as i32 as usize],
                );
        }
        if self.buffer[self.limit as usize] as i32 == 124 {
            self.term_out.write_char(self.xchr[124]);
        }
        self.term_out.write_char(b' ');
        self.term_out.flush();
        self.history = ERROR_MESSAGE;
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
    pub fn jump_out(&mut self) {
        exit_to(9999);
    }
}
