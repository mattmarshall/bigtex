//! TFtoPL in Rust, translated from Knuth's `tftopl.web` and grouped by topic.
//!
//! [`Tftopl`] is the whole program. These are its modules:
//!
//! - [`args`](mod@args): The command line
//! - [`config`](mod@config): The sizes of TFtoPL's arrays
//! - [`format`](mod@format): The TFM file, and the property list
//! - [`metrics`](mod@metrics): The font metric data in memory
//! - [`output`](mod@output): Writing the property list
//! - [`characters`](mod@characters): The characters and their ligatures and kerns
//!   - [`characters::loops`](mod@characters::loops): Checking for ligature loops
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
pub mod metrics;
pub mod output;
pub mod characters;
pub mod job;

use format::Files;
use metrics::Metrics;
use output::Writer;
use characters::Characters;
use characters::loops::LigatureLoops;

/// The whole program, with all of its variables, in one structure per topic.
pub struct Tftopl {
    /// The TFM file, and the property list.
    pub files: Files,
    /// The font metric data in memory.
    pub metrics: Metrics,
    /// Writing the property list.
    pub writer: Writer,
    /// The characters and their ligatures and kerns.
    pub characters: Characters,
    /// Checking for ligature loops.
    pub loops: LigatureLoops,
}

impl Default for Tftopl {
    fn default() -> Self {
        Tftopl {
            files: Files::default(),
            metrics: Metrics::default(),
            writer: Writer::default(),
            characters: Characters::default(),
            loops: LigatureLoops::default(),
        }
    }
}

impl Tftopl {
    pub fn entry(label: i32) -> usize {
        match label {
            9999 => 1,
            _ => 0,
        }
    }
}
