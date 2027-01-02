//! WEAVE in Rust, translated from Knuth's `weave.web` and grouped by topic.
//!
//! [`Weave`] is the whole program. These are its modules:
//!
//! - [`args`](mod@args): The command line
//! - [`config`](mod@config): The sizes of WEAVE's arrays
//! - [`chars`](mod@chars): The character set, and its conversion to and from ASCII
//! - [`files`](mod@files): The files, and reading them by lines
//! - [`errors`](mod@errors): Error messages, and how the run went
//! - [`names`](mod@names): The tables of names, cross references and tokens
//!   - [`names::identifiers`](mod@names::identifiers): Searching for identifiers
//!   - [`names::reserved`](mod@names::reserved): The table of reserved words
//!   - [`names::modules`](mod@names::modules): Searching for module names
//! - [`input`](mod@input): Reading the WEB file and the change file
//!   - [`input::lexer`](mod@input::lexer): Getting the next token
//! - [`phases`](mod@phases): The main program and its three phases
//!   - [`phases::one`](mod@phases::one): Phase one: the cross references
//!   - [`phases::two`](mod@phases::two): Phase two: the text
//!   - [`phases::three`](mod@phases::three): Phase three: the index
//! - [`output`](mod@output): Writing the TeX file
//!   - [`output::copy`](mod@output::copy): Copying TeX material
//!   - [`output::tokens`](mod@output::tokens): Output of tokens
//! - [`parser`](mod@parser): Parsing Pascal
//!   - [`parser::productions`](mod@parser::productions): The productions
//!   - [`parser::scraps`](mod@parser::scraps): Making scraps of tokens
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
pub mod files;
pub mod errors;
pub mod names;
pub mod input;
pub mod phases;
pub mod output;
pub mod parser;

use chars::Chars;
use files::Files;
use errors::ErrorState;
use names::Names;
use names::identifiers::Identifiers;
use names::reserved::Reserved;
use names::modules::ModuleNames;
use input::Input;
use input::lexer::Lexer;
use phases::one::PhaseOne;
use phases::two::PhaseTwo;
use phases::three::PhaseThree;
use output::Output;
use output::tokens::Stacks;
use parser::productions::Scraps;
use parser::scraps::Exit;

/// The whole program, with all of its variables, in one structure per topic.
pub struct Weave {
    /// The character set, and its conversion to and from ASCII.
    pub chars: Chars,
    /// The files, and reading them by lines.
    pub files: Files,
    /// Error messages, and how the run went.
    pub errors: ErrorState,
    /// The tables of names, cross references and tokens.
    pub names: Names,
    /// Searching for identifiers.
    pub identifiers: Identifiers,
    /// The table of reserved words.
    pub reserved: Reserved,
    /// Searching for module names.
    pub module_names: ModuleNames,
    /// Reading the WEB file and the change file.
    pub input: Input,
    /// Getting the next token.
    pub lexer: Lexer,
    /// Phase one: the cross references.
    pub phase_one: PhaseOne,
    /// Phase two: the text.
    pub phase_two: PhaseTwo,
    /// Phase three: the index.
    pub phase_three: PhaseThree,
    /// Writing the TeX file.
    pub output: Output,
    /// Output of tokens.
    pub stacks: Stacks,
    /// The productions.
    pub scraps: Scraps,
}

impl Default for Weave {
    fn default() -> Self {
        Weave {
            chars: Chars::default(),
            files: Files::default(),
            errors: ErrorState::default(),
            names: Names::default(),
            identifiers: Identifiers::default(),
            reserved: Reserved::default(),
            module_names: ModuleNames::default(),
            input: Input::default(),
            lexer: Lexer::default(),
            phase_one: PhaseOne::default(),
            phase_two: PhaseTwo::default(),
            phase_three: PhaseThree::default(),
            output: Output::default(),
            stacks: Stacks::default(),
            scraps: Scraps::default(),
        }
    }
}

impl Weave {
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
