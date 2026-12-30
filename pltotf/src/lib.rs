//! PLtoTF in Rust, translated from Knuth's `pltotf.web` and grouped by topic.
//!
//! [`Pltotf`] is the whole program. These are its modules:
//!
//! - [`args`](mod@args): The command line
//! - [`config`](mod@config): The sizes of PLtoTF's arrays
//! - [`format`](mod@format): Property lists, and the TFM file that they describe
//! - [`input`](mod@input): Reading the property list by lines
//!   - [`input::scan`](mod@input::scan): Basic scanning
//!   - [`input::names`](mod@input::names): Scanning property names
//!   - [`input::numbers`](mod@input::numbers): Scanning numeric data
//! - [`properties`](mod@properties): The values of the properties
//!   - [`properties::read`](mod@properties::read): Reading the property list
//! - [`check`](mod@check): Checking and massaging the values
//! - [`output`](mod@output): Writing the TFM file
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
pub mod format;
pub mod input;
pub mod properties;
pub mod check;
pub mod output;
pub mod job;

use format::Files;
use input::Input;
use input::scan::Scanner;
use input::names::Names;
use input::numbers::Numbers;
use properties::Properties;
use properties::read::Reader;
use check::Check;
use output::Output;

/// The whole program, with all of its variables, in one structure per topic.
pub struct Pltotf {
    /// Property lists, and the TFM file that they describe.
    pub files: Files,
    /// Reading the property list by lines.
    pub input: Input,
    /// Basic scanning.
    pub scanner: Scanner,
    /// Scanning property names.
    pub names: Names,
    /// Scanning numeric data.
    pub numbers: Numbers,
    /// The values of the properties.
    pub properties: Properties,
    /// Reading the property list.
    pub reader: Reader,
    /// Checking and massaging the values.
    pub check: Check,
    /// Writing the TFM file.
    pub output: Output,
}

impl Default for Pltotf {
    fn default() -> Self {
        Pltotf {
            files: Files::default(),
            input: Input::default(),
            scanner: Scanner::default(),
            names: Names::default(),
            numbers: Numbers::default(),
            properties: Properties::default(),
            reader: Reader::default(),
            check: Check::default(),
            output: Output::default(),
        }
    }
}

impl Pltotf {
    pub fn entry(label: i32) -> usize {
        match label {
            _ => 0,
        }
    }
}
