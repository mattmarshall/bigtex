//! TeX in Rust, translated from Knuth's `tex.web` and grouped by topic.
//!
//! [`Tex`] is the whole program. These are its modules:
//!
//! - [`config`](mod@config): The sizes of TeX's arrays, and the check that they agree
//! - [`system`](mod@system): What TeX asks of the system: files, search paths and the clock
//!   - [`system::search`](mod@system::search): The search for files along `TEXINPUTS`, `TEXFONTS` and `TEXFORMATS`
//!   - [`system::clock`](mod@system::clock): The date and the time
//! - [`strings`](mod@strings): The string pool
//!   - [`strings::chars`](mod@strings::chars): The character set, and its conversion to and from ASCII
//! - [`arith`](mod@arith): Arithmetic with scaled dimensions
//! - [`print`](mod@print): Printing on the terminal and in the transcript
//! - [`errors`](mod@errors): Error messages and the dialogue with the user
//! - [`memory`](mod@memory): Dynamic memory: the array `mem` and its allocation
//!   - [`memory::word`](mod@memory::word): Memory words, and the ways of reading one
//!   - [`memory::nodes`](mod@memory::nodes): The nodes of boxes, glue, kerns, penalties and their friends
//!   - [`memory::lists`](mod@memory::lists): Destroying and copying lists of nodes
//!   - [`memory::show`](mod@memory::show): Showing boxes in the transcript
//!   - [`memory::tokens`](mod@memory::tokens): Token lists
//! - [`commands`](mod@commands): The command codes, and how commands are shown
//! - [`modes`](mod@modes): The semantic nest: which list is being built, and in which mode
//! - [`equivalents`](mod@equivalents): The table of equivalents: every parameter, register and meaning
//!   - [`equivalents::hash`](mod@equivalents::hash): The hash table of control sequences
//!   - [`equivalents::groups`](mod@equivalents::groups): Groups, and what is restored when one ends
//!   - [`equivalents::assign`](mod@equivalents::assign): Assignments, definitions and the other commands of every mode
//! - [`input`](mod@input): Input stacks and states
//!   - [`input::files`](mod@input::files): Opening, reading and closing files
//!   - [`input::names`](mod@input::names): File names and the job name
//!   - [`input::lexer`](mod@input::lexer): Getting the next token
//!   - [`input::expand`](mod@input::expand): Expanding the next token: macros, marks and `\csname`
//!   - [`input::conditionals`](mod@input::conditionals): Conditional processing
//!   - [`input::scan`](mod@input::scan): Scanning numbers, dimensions, glue and keywords
//!   - [`input::toks`](mod@input::toks): Building token lists
//! - [`fonts`](mod@fonts): Font metric data
//! - [`dvi`](mod@dvi): The device-independent file format
//!   - [`dvi::ship`](mod@dvi::ship): Shipping pages out
//! - [`build`](mod@build): Building boxes and lists
//!   - [`build::control`](mod@build::control): The chief executive: what each command does in each mode
//!   - [`build::pack`](mod@build::pack): Packaging lists into boxes
//!   - [`build::align`](mod@build::align): Alignment
//! - [`math`](mod@math): The nodes of formulas
//!   - [`math::build`](mod@math::build): Building formulas
//!   - [`math::params`](mod@math::params): The dimensions of math fonts, and boxes of variable size
//!   - [`math::typeset`](mod@math::typeset): Typesetting formulas
//! - [`paragraph`](mod@paragraph): Breaking paragraphs into lines
//!   - [`paragraph::hyphenate`](mod@paragraph::hyphenate): Hyphenating a word
//!   - [`paragraph::patterns`](mod@paragraph::patterns): The hyphenation patterns
//! - [`page`](mod@page): The page builder
//!   - [`page::split`](mod@page::split): Breaking vertical lists into pages
//! - [`extensions`](mod@extensions): `\write`, `\special` and the other extensions
//! - [`job`](mod@job): A run of TeX, from its start to its end
//!   - [`job::format`](mod@job::format): Format files
//!   - [`job::debug`](mod@job::debug): The debugging dialogue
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
pub mod system;
pub mod strings;
pub mod arith;
pub mod print;
pub mod errors;
pub mod memory;
pub mod commands;
pub mod modes;
pub mod equivalents;
pub mod input;
pub mod fonts;
pub mod dvi;
pub mod build;
pub mod math;
pub mod paragraph;
pub mod page;
pub mod extensions;
pub mod job;

use strings::StringPool;
use arith::Arithmetic;
use print::Printer;
use errors::ErrorState;
use memory::Memory;
use memory::show::BoxDisplay;
use modes::SemanticNest;
use equivalents::Equivalents;
use equivalents::groups::Groups;
use input::Input;
use input::names::FileNames;
use input::expand::Expansion;
use input::conditionals::Conditionals;
use input::scan::Scanner;
use fonts::Fonts;
use dvi::ship::DviWriter;
use build::control::MainControl;
use build::pack::Packing;
use build::align::Alignment;
use math::typeset::MathStyle;
use paragraph::LineBreaker;
use paragraph::hyphenate::Hyphenator;
use paragraph::patterns::Patterns;
use page::PageBuilder;
use job::Job;
use errors::Exit;
use system::ExternalState;

/// The whole program, with all of its variables, in one structure per topic.
pub struct Tex {
    /// The string pool.
    pub strings: StringPool,
    /// Arithmetic with scaled dimensions.
    pub arith: Arithmetic,
    /// Printing on the terminal and in the transcript.
    pub printer: Printer,
    /// Error messages and the dialogue with the user.
    pub errors: ErrorState,
    /// Dynamic memory: the array `mem` and its allocation.
    pub memory: Memory,
    /// Showing boxes in the transcript.
    pub display: BoxDisplay,
    /// The semantic nest: which list is being built, and in which mode.
    pub modes: SemanticNest,
    /// The table of equivalents: every parameter, register and meaning.
    pub equivalents: Equivalents,
    /// Groups, and what is restored when one ends.
    pub groups: Groups,
    /// Input stacks and states.
    pub input: Input,
    /// File names and the job name.
    pub files: FileNames,
    /// Expanding the next token: macros, marks and `\csname`.
    pub expansion: Expansion,
    /// Conditional processing.
    pub conditionals: Conditionals,
    /// Scanning numbers, dimensions, glue and keywords.
    pub scanner: Scanner,
    /// Font metric data.
    pub fonts: Fonts,
    /// Shipping pages out.
    pub dvi: DviWriter,
    /// The chief executive: what each command does in each mode.
    pub control: MainControl,
    /// Packaging lists into boxes.
    pub packing: Packing,
    /// Alignment.
    pub alignment: Alignment,
    /// Typesetting formulas.
    pub math: MathStyle,
    /// Breaking paragraphs into lines.
    pub line_breaker: LineBreaker,
    /// Hyphenating a word.
    pub hyphenator: Hyphenator,
    /// The hyphenation patterns.
    pub patterns: Patterns,
    /// The page builder.
    pub page: PageBuilder,
    /// A run of TeX, from its start to its end.
    pub job: Job,
    pub external: ExternalState,
}

impl Default for Tex {
    fn default() -> Self {
        Tex {
            strings: StringPool::default(),
            arith: Arithmetic::default(),
            printer: Printer::default(),
            errors: ErrorState::default(),
            memory: Memory::default(),
            display: BoxDisplay::default(),
            modes: SemanticNest::default(),
            equivalents: Equivalents::default(),
            groups: Groups::default(),
            input: Input::default(),
            files: FileNames::default(),
            expansion: Expansion::default(),
            conditionals: Conditionals::default(),
            scanner: Scanner::default(),
            fonts: Fonts::default(),
            dvi: DviWriter::default(),
            control: MainControl::default(),
            packing: Packing::default(),
            alignment: Alignment::default(),
            math: MathStyle::default(),
            line_breaker: LineBreaker::default(),
            hyphenator: Hyphenator::default(),
            patterns: Patterns::default(),
            page: PageBuilder::default(),
            job: Job::default(),
            external: ExternalState::default(),
        }
    }
}

impl Tex {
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
