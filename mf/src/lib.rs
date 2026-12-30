//! METAFONT in Rust, translated from Knuth's `mf.web` and grouped by topic.
//!
//! [`Mf`] is the whole program. These are its modules:
//!
//! - [`config`](mod@config): The sizes of METAFONT's arrays, and the check that they agree
//! - [`strings`](mod@strings): The string pool
//!   - [`strings::chars`](mod@strings::chars): The character set, and its conversion to and from ASCII
//! - [`arith`](mod@arith): Arithmetic with scaled numbers
//!   - [`arith::functions`](mod@arith::functions): Square roots, logarithms, sines and random numbers
//! - [`print`](mod@print): Printing on the terminal and in the transcript
//! - [`errors`](mod@errors): Error messages and the dialogue with the user
//! - [`memory`](mod@memory): Dynamic memory: the array `mem` and its allocation
//!   - [`memory::word`](mod@memory::word): Memory words, and the ways of reading one
//!   - [`memory::tokens`](mod@memory::tokens): Token lists
//! - [`symbols`](mod@symbols): The hash table of symbolic tokens and their equivalents
//!   - [`symbols::commands`](mod@symbols::commands): The command codes and the internal quantities
//!   - [`symbols::groups`](mod@symbols::groups): Groups, and what is restored when one ends
//! - [`variables`](mod@variables): Data structures for variables
//! - [`input`](mod@input): Input stacks and states
//!   - [`input::files`](mod@input::files): Opening, reading and closing files
//!   - [`input::names`](mod@input::names): File names and the job name
//!   - [`input::lexer`](mod@input::lexer): Getting the next token
//!   - [`input::macros`](mod@input::macros): Scanning macro definitions
//!   - [`input::expand`](mod@input::expand): Expanding the next token
//!   - [`input::conditionals`](mod@input::conditionals): Conditional processing
//!   - [`input::loops`](mod@input::loops): Iterations
//! - [`paths`](mod@paths): Data structures for paths
//!   - [`paths::controls`](mod@paths::controls): Choosing control points
//!   - [`paths::moves`](mod@paths::moves): Generating discrete moves
//!   - [`paths::octants`](mod@paths::octants): Subdivision into octants
//!   - [`paths::intersections`](mod@paths::intersections): Direction and intersection times
//! - [`edges`](mod@edges): Edge structures: the pixels of a picture
//!   - [`edges::fill`](mod@edges::fill): Filling a contour
//!   - [`edges::display`](mod@edges::display): Online graphic output
//! - [`pens`](mod@pens): Polygonal pens
//!   - [`pens::envelope`](mod@pens::envelope): Filling an envelope
//!   - [`pens::ellipse`](mod@pens::ellipse): Elliptical pens
//! - [`equations`](mod@equations): Dynamic linear equations
//!   - [`equations::nonlinear`](mod@equations::nonlinear): Dynamic nonlinear equations
//! - [`parser`](mod@parser): Parsing expressions
//!   - [`parser::primary`](mod@parser::primary): Parsing primary expressions
//!   - [`parser::secondary`](mod@parser::secondary): Parsing secondary and higher expressions
//!   - [`parser::operations`](mod@parser::operations): Doing the operations
//! - [`statements`](mod@statements): Statements and declarations
//!   - [`statements::commands`](mod@statements::commands): Commands
//! - [`output`](mod@output): Shipping characters out
//!   - [`output::metrics`](mod@output::metrics): Font metric data: the TFM file
//!   - [`output::format`](mod@output::format): The generic font file format
//! - [`job`](mod@job): The main program
//!   - [`job::format`](mod@job::format): Dumping and undumping the tables
//!   - [`job::debug`](mod@job::debug): Debugging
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

pub mod config;
pub mod strings;
pub mod arith;
pub mod print;
pub mod errors;
pub mod memory;
pub mod symbols;
pub mod variables;
pub mod input;
pub mod paths;
pub mod edges;
pub mod pens;
pub mod equations;
pub mod parser;
pub mod statements;
pub mod output;
pub mod job;

use strings::StringPool;
use strings::chars::Chars;
use arith::Arithmetic;
use arith::functions::Functions;
use print::Printer;
use errors::ErrorState;
use memory::Memory;
use memory::tokens::TokenLists;
use symbols::Symbols;
use symbols::commands::Internals;
use symbols::groups::Groups;
use variables::Variables;
use input::Input;
use input::names::FileNames;
use input::lexer::Scanner;
use input::macros::MacroScanner;
use input::conditionals::Conditionals;
use input::loops::Loops;
use paths::Paths;
use paths::controls::ControlPoints;
use paths::moves::Moves;
use paths::octants::Octants;
use paths::intersections::Intersections;
use edges::Edges;
use edges::fill::Fill;
use edges::display::Display;
use pens::envelope::Envelope;
use equations::Equations;
use parser::Parser;
use parser::operations::Transform;
use statements::commands::Commands;
use output::GfWriter;
use output::metrics::Metrics;
use job::Job;
use job::format::BaseFile;
use errors::Exit;

/// The whole program, with all of its variables, in one structure per topic.
pub struct Mf {
    /// The string pool.
    pub strings: StringPool,
    /// The character set, and its conversion to and from ASCII.
    pub chars: Chars,
    /// Arithmetic with scaled numbers.
    pub arith: Arithmetic,
    /// Square roots, logarithms, sines and random numbers.
    pub functions: Functions,
    /// Printing on the terminal and in the transcript.
    pub printer: Printer,
    /// Error messages and the dialogue with the user.
    pub errors: ErrorState,
    /// Dynamic memory: the array `mem` and its allocation.
    pub memory: Memory,
    /// Token lists.
    pub token_lists: TokenLists,
    /// The hash table of symbolic tokens and their equivalents.
    pub symbols: Symbols,
    /// The command codes and the internal quantities.
    pub internals: Internals,
    /// Groups, and what is restored when one ends.
    pub groups: Groups,
    /// Data structures for variables.
    pub variables: Variables,
    /// Input stacks and states.
    pub input: Input,
    /// File names and the job name.
    pub files: FileNames,
    /// Getting the next token.
    pub scanner: Scanner,
    /// Scanning macro definitions.
    pub macros: MacroScanner,
    /// Conditional processing.
    pub conditionals: Conditionals,
    /// Iterations.
    pub loops: Loops,
    /// Data structures for paths.
    pub paths: Paths,
    /// Choosing control points.
    pub controls: ControlPoints,
    /// Generating discrete moves.
    pub moves: Moves,
    /// Subdivision into octants.
    pub octants: Octants,
    /// Direction and intersection times.
    pub intersections: Intersections,
    /// Edge structures: the pixels of a picture.
    pub edges: Edges,
    /// Filling a contour.
    pub fill: Fill,
    /// Online graphic output.
    pub display: Display,
    /// Filling an envelope.
    pub envelope: Envelope,
    /// Dynamic linear equations.
    pub equations: Equations,
    /// Parsing expressions.
    pub parser: Parser,
    /// Doing the operations.
    pub transform: Transform,
    /// Commands.
    pub commands: Commands,
    /// Shipping characters out.
    pub gf: GfWriter,
    /// Font metric data: the TFM file.
    pub metrics: Metrics,
    /// The main program.
    pub job: Job,
    /// Dumping and undumping the tables.
    pub base: BaseFile,
}

impl Default for Mf {
    fn default() -> Self {
        Mf {
            strings: StringPool::default(),
            chars: Chars::default(),
            arith: Arithmetic::default(),
            functions: Functions::default(),
            printer: Printer::default(),
            errors: ErrorState::default(),
            memory: Memory::default(),
            token_lists: TokenLists::default(),
            symbols: Symbols::default(),
            internals: Internals::default(),
            groups: Groups::default(),
            variables: Variables::default(),
            input: Input::default(),
            files: FileNames::default(),
            scanner: Scanner::default(),
            macros: MacroScanner::default(),
            conditionals: Conditionals::default(),
            loops: Loops::default(),
            paths: Paths::default(),
            controls: ControlPoints::default(),
            moves: Moves::default(),
            octants: Octants::default(),
            intersections: Intersections::default(),
            edges: Edges::default(),
            fill: Fill::default(),
            display: Display::default(),
            envelope: Envelope::default(),
            equations: Equations::default(),
            parser: Parser::default(),
            transform: Transform::default(),
            commands: Commands::default(),
            gf: GfWriter::default(),
            metrics: Metrics::default(),
            job: Job::default(),
            base: BaseFile::default(),
        }
    }
}

impl Mf {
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
                Exit::Confusion(s) => self.confusion(s),
                Exit::FatalError(s) => self.fatal_error(s),
                Exit::Overflow(s, n) => self.overflow(s, n),
            };
        }
    }

    pub fn entry(label: i32) -> usize {
        match label {
            1 => 1,
            9998 => 2,
            9999 => 3,
            _ => 0,
        }
    }
}
