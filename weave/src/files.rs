//! The files, and reading them by lines.
//!
//! Methods of [`Weave`]:
//!
//! - [`input_ln`](crate::Weave::input_ln): Inputs a line or returns `false`.
//!
//! # Input and output
//!
//! Part 3 of the book, §19 to §28.
//!
//! ## §19
//!
//! The input conventions of this program are intended to be very much like those
//! of TeX (except, of course, that they are much simpler, because much less
//! needs to be done). Furthermore they are identical to those of `TANGLE`.
//! Therefore people who need to make modifications to all three systems
//! should be able to do so without too many headaches.
//!
//! We use the standard Pascal input/output procedures in several places that
//! TeX cannot, since `WEAVE` does not have to deal with files that are named
//! dynamically by the user, and since there is no input from the terminal.
//!
//! ## §20
//!
//! Terminal output is done by writing on file [`term_out`], which is assumed to
//! consist of characters of type `text_char`:
//!
//! ## §21
//!
//! Different systems have different ways of specifying that the output on a
//! certain file will appear on the user’s terminal. Here is one way to do this
//! on the Pascal system that was used in `TANGLE`’s initial development:
//!
//! ## §22
//!
//! The `update_terminal` procedure is called when we want
//! to make sure that everything we have output to the terminal so far has
//! actually left the computer’s internal buffers and been sent.
//!
//! ## §23
//!
//! The main input comes from [`web_file`]; this input may be overridden
//! by changes in [`change_file`]. (If [`change_file`] is empty, there are no changes.)
//!
//! ## §25
//!
//! The main output goes to [`tex_file`].
//!
//! ## §26
//!
//! The following code opens [`tex_file`].
//! Since this file was listed in the program header, we assume that the
//! Pascal runtime system has checked that a suitable external file name has
//! been given.
//!
//! ## §27
//!
//! Input goes into an array called [`buffer`].
//!
//! [`buffer`]: field@crate::files::Files::buffer
//! [`change_file`]: field@crate::files::Files::change_file
//! [`term_out`]: field@crate::files::Files::term_out
//! [`tex_file`]: field@crate::files::Files::tex_file
//! [`web_file`]: field@crate::files::Files::web_file

use crate::Weave;
use crate::config::BUF_SIZE;
use pascal_rt::{TextFile, boxed, stdout, zero};

/// The files, and reading them by lines.
pub struct Files {
    pub output: TextFile,
    /// The terminal as an output file.
    ///
    /// §20
    pub term_out: TextFile,
    /// Primary input.
    ///
    /// §23
    pub web_file: TextFile,
    /// Updates.
    ///
    /// §23
    pub change_file: TextFile,
    /// §25
    pub tex_file: TextFile,
    /// §27
    pub buffer: Box<[u8]>,
}

impl Default for Files {
    fn default() -> Self {
        Files {
            output: stdout(),
            term_out: zero(),
            web_file: zero(),
            change_file: zero(),
            tex_file: zero(),
            buffer: boxed(11001),
        }
    }
}

impl Files {
    /// Prepare to read [`web_file`] and [`change_file`].
    ///
    /// The following code opens the input files.  Since these files were listed
    /// in the program header, we assume that the Pascal runtime system has
    /// already checked that suitable file names have been given; therefore no
    /// additional error checking needs to be done. We will see below that
    /// `WEAVE` reads through the entire input twice.
    ///
    /// §24
    ///
    /// [`change_file`]: field@crate::files::Files::change_file
    /// [`web_file`]: field@crate::files::Files::web_file
    pub fn open_input(&mut self) {
        self.web_file.reset(b"web_file", false);
        self.change_file.reset(b"change_file", false);
    }
}

/// # The files, and reading them by lines
///
/// See [`files`](crate::files).
impl Weave {
    /// Inputs a line or returns `false`.
    ///
    /// The `input_ln` procedure brings the next line of input from the specified
    /// file into the [`buffer`] array and returns the value `true`, unless the file has
    /// already been entirely read, in which case it returns `false`. The conventions
    /// of TeX are followed; i.e., `ASCII_code` numbers representing the next line
    /// of the file are input into `buffer[0]`, `buffer[1]`, …,
    /// `buffer[limit-1]`; trailing blanks are ignored;
    /// and the global variable [`limit`] is set to the length of the
    /// line. The value of [`limit`] must be strictly less than [`buf_size`].
    ///
    /// We assume that none of the `ASCII_code` values
    /// of `buffer[j]` for `0<=j<limit` is equal to 0, 0o177, `line_feed`, `form_feed`,
    /// or `carriage_return`. Since [`buf_size`] is strictly less than [`long_buf_size`],
    /// some of `WEAVE`’s routines use the fact that it is safe to refer to
    /// `buffer[limit+2]` without overstepping the bounds of the array.
    ///
    /// §28
    ///
    /// [`buf_size`]: crate::config::BUF_SIZE
    /// [`buffer`]: field@crate::files::Files::buffer
    /// [`limit`]: field@crate::input::Input::limit
    /// [`long_buf_size`]: crate::config::LONG_BUF_SIZE
    pub fn input_ln(&mut self, f: &mut TextFile) -> bool {
        let mut ret: bool = false;
        let mut final_limit: i32 = 0;
        self.input.limit = 0;
        final_limit = 0;
        if f.eof() {
            ret = false;
        } else {
            while !f.eoln() {
                self.files.buffer[self.input.limit as usize] = self
                    .chars
                    .xord[f.cur as usize] as i32 as u8;
                f.get();
                self.input.limit += 1;
                if self.files.buffer[(self.input.limit - 1) as usize] as i32 != 32 {
                    final_limit = self.input.limit;
                }
                if self.input.limit == BUF_SIZE {
                    while !f.eoln() {
                        f.get();
                    }
                    self.input.limit -= 1;
                    if final_limit > self.input.limit {
                        final_limit = self.input.limit;
                    }
                    self.files.term_out.write_ln();
                    self.files.term_out.write_text(b"! Input line too long");
                    self.input.loc = 0;
                    self.error();
                }
            }
            f.read_ln();
            self.input.limit = final_limit;
            ret = true;
        };
        ret
    }
}
