//! TANGLE in Rust, translated from Knuth's `tangle.web` and grouped by topic.
//!
//! [`Tangle`] is the whole program. These are its modules:
//!
//! - [`args`](mod@args): The command line
//! - [`config`](mod@config): The sizes of TANGLE's arrays
//! - [`chars`](mod@chars): The character set, and its conversion to and from ASCII
//! - [`files`](mod@files): The files, and reading them by lines
//! - [`errors`](mod@errors): Error messages, and how the run went
//! - [`names`](mod@names): The table of names
//!   - [`names::identifiers`](mod@names::identifiers): Searching for identifiers
//!   - [`names::modules`](mod@names::modules): Searching for module names
//! - [`tokens`](mod@tokens): Tokens and replacement texts
//! - [`output`](mod@output): Producing the Pascal program
//!   - [`output::stack`](mod@output::stack): The stacks for output
//! - [`input`](mod@input): Reading the WEB file and the change file
//!   - [`input::lexer`](mod@input::lexer): Getting the next token
//!   - [`input::numeric`](mod@input::numeric): Scanning a numeric definition
//!   - [`input::macros`](mod@input::macros): Scanning a macro definition
//!   - [`input::module`](mod@input::module): Scanning a module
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
pub mod files;
pub mod errors;
pub mod names;
pub mod tokens;
pub mod output;
pub mod input;
pub mod job;

use chars::Chars;
use files::Files;
use errors::ErrorState;
use names::Names;
use names::identifiers::Identifiers;
use names::modules::ModuleNames;
use tokens::Tokens;
use output::Output;
use output::stack::Stacks;
use input::Input;
use input::lexer::Lexer;
use input::numeric::Numeric;
use input::macros::Macros;
use input::module::Modules;
use errors::Exit;

/// The whole program, with all of its variables, in one structure per topic.
pub struct Tangle {
    /// The character set, and its conversion to and from ASCII.
    pub chars: Chars,
    /// The files, and reading them by lines.
    pub files: Files,
    /// Error messages, and how the run went.
    pub errors: ErrorState,
    /// The table of names.
    pub names: Names,
    /// Searching for identifiers.
    pub identifiers: Identifiers,
    /// Searching for module names.
    pub module_names: ModuleNames,
    /// Tokens and replacement texts.
    pub tokens: Tokens,
    /// Producing the Pascal program.
    pub output: Output,
    /// The stacks for output.
    pub stacks: Stacks,
    /// Reading the WEB file and the change file.
    pub input: Input,
    /// Getting the next token.
    pub lexer: Lexer,
    /// Scanning a numeric definition.
    pub numeric: Numeric,
    /// Scanning a macro definition.
    pub macros: Macros,
    /// Scanning a module.
    pub modules: Modules,
}

impl Default for Tangle {
    fn default() -> Self {
        Tangle {
            chars: Chars::default(),
            files: Files::default(),
            errors: ErrorState::default(),
            names: Names::default(),
            identifiers: Identifiers::default(),
            module_names: ModuleNames::default(),
            tokens: Tokens::default(),
            output: Output::default(),
            stacks: Stacks::default(),
            input: Input::default(),
            lexer: Lexer::default(),
            numeric: Numeric::default(),
            macros: Macros::default(),
            modules: Modules::default(),
        }
    }
}

impl Tangle {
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
