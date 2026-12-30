//! DVItype in Rust, translated from Knuth's `dvitype.web` and grouped by topic.
//!
//! [`Dvitype`] is the whole program. These are its modules:
//!
//! - [`args`](mod@args): The command line
//! - [`config`](mod@config): The sizes of DVItype's arrays
//! - [`chars`](mod@chars): The character set, and its conversion to and from ASCII
//! - [`dvi`](mod@dvi): The device-independent file format
//!   - [`dvi::read`](mod@dvi::read): Reading bytes from the DVI and TFM files
//!   - [`dvi::pages`](mod@dvi::pages): Skipping pages
//!   - [`dvi::postamble`](mod@dvi::postamble): The postamble, and the backpointers
//! - [`fonts`](mod@fonts): The font information
//!   - [`fonts::define`](mod@fonts::define): Defining fonts
//! - [`options`](mod@options): The questions about the output
//! - [`output`](mod@output): Low-level output
//! - [`symbolic`](mod@symbolic): The translation of a DVI file to symbolic form
//! - [`job`](mod@job): The main program
//!
//! The commentary is Knuth's, and §123 is a section of the book.

#![forbid(unsafe_code)]
// The program keeps Pascal's shape: every variable is declared at the top of
// its routine and assigned before the compiler can see that it is used.
#![allow(unused_assignments, unused_mut, unused_variables, unused_labels, unused_parens)]
#![allow(dead_code, unreachable_code, path_statements, clippy::all)]
// What is translated from C keeps the names it has there, and its `while (1)`.
#![allow(non_snake_case, while_true)]
// e-TeX compares a 32-bit integer with the largest one, as its Pascal does.
#![allow(unused_comparisons)]

pub mod args;
pub mod config;
pub mod chars;
pub mod dvi;
pub mod fonts;
pub mod options;
pub mod output;
pub mod symbolic;
pub mod job;

use chars::Chars;
use dvi::read::Files;
use dvi::pages::Pages;
use dvi::postamble::Postamble;
use fonts::Fonts;
use fonts::define::FontDefinitions;
use options::Options;
use output::TextBuffer;
use symbolic::Symbolic;
use job::Job;
use config::Exit;

/// The whole program, with all of its variables, in one structure per topic.
pub struct Dvitype {
    /// The character set, and its conversion to and from ASCII.
    pub chars: Chars,
    /// Reading bytes from the DVI and TFM files.
    pub files: Files,
    /// Skipping pages.
    pub pages: Pages,
    /// The postamble, and the backpointers.
    pub postamble: Postamble,
    /// The font information.
    pub fonts: Fonts,
    /// Defining fonts.
    pub definitions: FontDefinitions,
    /// The questions about the output.
    pub options: Options,
    /// Low-level output.
    pub text: TextBuffer,
    /// The translation of a DVI file to symbolic form.
    pub symbolic: Symbolic,
    /// The main program.
    pub job: Job,
}

impl Default for Dvitype {
    fn default() -> Self {
        Dvitype {
            chars: Chars::default(),
            files: Files::default(),
            pages: Pages::default(),
            postamble: Postamble::default(),
            fonts: Fonts::default(),
            definitions: FontDefinitions::default(),
            options: Options::default(),
            text: TextBuffer::default(),
            symbolic: Symbolic::default(),
            job: Job::default(),
        }
    }
}

impl Dvitype {
    /// Runs the program.
    pub fn run(&mut self) {
        self.go_on(Exit::Label(0));
    }

    /// Goes on after an exit, to the end of the program. A label that the program
    /// does not have is its start.
    pub fn go_on(&mut self, from: Exit) {
        let mut end = Err(from);
        while let Err(exit) = end {
            end = match exit {
                Exit::Label(label) => self.main_program(Self::entry(label)),
            };
        }
    }

    pub fn entry(label: i32) -> usize {
        match label {
            9999 => 1,
            _ => 0,
        }
    }
}
