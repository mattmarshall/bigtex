//! pdfTeX, with e-TeX in it, in Rust, translated from `pdftex.web` and from the C and C++ of TeX Live, and grouped by topic.
//!
//! [`Tex`] is the whole program. These are its modules:
//!
//! - [`config`](mod@config): The sizes of TeX's arrays, and the check that they agree
//! - [`system`](mod@system): What TeX asks of the system: files, search paths and the clock
//!   - [`system::search`](mod@system::search): The search for files along `TEXINPUTS`, `TEXFONTS` and `TEXFORMATS`
//!   - [`system::regex`](mod@system::regex): Regular expressions, for `\pdfmatch`
//!   - [`system::clock`](mod@system::clock): The date and the time
//! - [`strings`](mod@strings): The string pool
//!   - [`strings::chars`](mod@strings::chars): The character set, and its conversion to and from ASCII
//! - [`arith`](mod@arith): Arithmetic with scaled dimensions
//!   - [`arith::random`](mod@arith::random): Random numbers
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
//! - [`pdf`](mod@pdf): The memory for PDF
//!   - [`pdf::output`](mod@pdf::output): Writing the PDF file
//!   - [`pdf::page`](mod@pdf::page): The description of a page
//!   - [`pdf::objects`](mod@pdf::objects): The cross-reference table and the objects
//!   - [`pdf::fonts`](mod@pdf::fonts): Fonts in PDF, and virtual fonts
//!   - [`pdf::ship`](mod@pdf::ship): Shipping pages and forms out as PDF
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
//! - [`extensions`](mod@extensions): `\write`, `\special` and the other extensions, with those of pdfTeX
//! - [`etex`](mod@etex): The extended features of e-TeX
//! - [`job`](mod@job): A run of TeX, from its start to its end
//!   - [`job::format`](mod@job::format): Format files
//!   - [`job::debug`](mod@job::debug): The debugging dialogue
//! - [`c`](mod@c): What is translated from the C and C++ of TeX Live, and what joins it to TeX
//!   - [`c::memory`](mod@c::memory): From `memory`
//!   - [`c::texts`](mod@c::texts): From `texts`
//!   - [`c::records`](mod@c::records): From `records`
//!   - [`c::state`](mod@c::state): From `state`
//!   - [`c::dispatch`](mod@c::dispatch): From `dispatch`
//!   - [`c::externals`](mod@c::externals): From `externals`
//!   - [`c::pdftex_externals`](mod@c::pdftex_externals): From `pdftex_externals`
//!   - [`c::pdftex`](mod@c::pdftex): pdfTeX's own C: fonts, images and the map file
//!     - [`c::pdftex::pdftoepdf`](mod@c::pdftex::pdftoepdf): From `pdftoepdf`
//!     - [`c::pdftex::avl`](mod@c::pdftex::avl): From `avl`
//!     - [`c::pdftex::avlstuff`](mod@c::pdftex::avlstuff): From `avlstuff`
//!     - [`c::pdftex::epdf`](mod@c::pdftex::epdf): From `epdf`
//!     - [`c::pdftex::mapfile`](mod@c::pdftex::mapfile): From `mapfile`
//!     - [`c::pdftex::pkin`](mod@c::pdftex::pkin): From `pkin`
//!     - [`c::pdftex::subfont`](mod@c::pdftex::subfont): From `subfont`
//!     - [`c::pdftex::tounicode`](mod@c::pdftex::tounicode): From `tounicode`
//!     - [`c::pdftex::utils`](mod@c::pdftex::utils): From `utils`
//!     - [`c::pdftex::vfpacket`](mod@c::pdftex::vfpacket): From `vfpacket`
//!     - [`c::pdftex::writeenc`](mod@c::pdftex::writeenc): From `writeenc`
//!     - [`c::pdftex::writefont`](mod@c::pdftex::writefont): From `writefont`
//!     - [`c::pdftex::writeimg`](mod@c::pdftex::writeimg): From `writeimg`
//!     - [`c::pdftex::writejbig2`](mod@c::pdftex::writejbig2): From `writejbig2`
//!     - [`c::pdftex::writejpg`](mod@c::pdftex::writejpg): From `writejpg`
//!     - [`c::pdftex::writepng`](mod@c::pdftex::writepng): From `writepng`
//!     - [`c::pdftex::writet1`](mod@c::pdftex::writet1): From `writet1`
//!     - [`c::pdftex::writet3`](mod@c::pdftex::writet3): From `writet3`
//!     - [`c::pdftex::writettf`](mod@c::pdftex::writettf): From `writettf`
//!     - [`c::pdftex::writezip`](mod@c::pdftex::writezip): From `writezip`
//!     - [`c::pdftex::md5`](mod@c::pdftex::md5): From `md5`
//!   - [`c::xpdf`](mod@c::xpdf): xpdf, which reads the PDF files that a document includes
//!     - [`c::xpdf::fofibase`](mod@c::xpdf::fofibase): From `FoFiBase`
//!     - [`c::xpdf::fofiidentifier`](mod@c::xpdf::fofiidentifier): From `FoFiIdentifier`
//!     - [`c::xpdf::fofitruetype`](mod@c::xpdf::fofitruetype): From `FoFiTrueType`
//!     - [`c::xpdf::fofitype1`](mod@c::xpdf::fofitype1): From `FoFiType1`
//!     - [`c::xpdf::fofitype1c`](mod@c::xpdf::fofitype1c): From `FoFiType1C`
//!     - [`c::xpdf::ghash`](mod@c::xpdf::ghash): From `GHash`
//!     - [`c::xpdf::glist`](mod@c::xpdf::glist): From `GList`
//!     - [`c::xpdf::gstring`](mod@c::xpdf::gstring): From `GString`
//!     - [`c::xpdf::gfile`](mod@c::xpdf::gfile): From `gfile`
//!     - [`c::xpdf::gmem`](mod@c::xpdf::gmem): From `gmem`
//!     - [`c::xpdf::acroform`](mod@c::xpdf::acroform): From `AcroForm`
//!     - [`c::xpdf::annot`](mod@c::xpdf::annot): From `Annot`
//!     - [`c::xpdf::array`](mod@c::xpdf::array): From `Array`
//!     - [`c::xpdf::builtinfont`](mod@c::xpdf::builtinfont): From `BuiltinFont`
//!     - [`c::xpdf::builtinfonttables`](mod@c::xpdf::builtinfonttables): From `BuiltinFontTables`
//!     - [`c::xpdf::cmap`](mod@c::xpdf::cmap): From `CMap`
//!     - [`c::xpdf::catalog`](mod@c::xpdf::catalog): From `Catalog`
//!     - [`c::xpdf::charcodetounicode`](mod@c::xpdf::charcodetounicode): From `CharCodeToUnicode`
//!     - [`c::xpdf::decrypt`](mod@c::xpdf::decrypt): From `Decrypt`
//!     - [`c::xpdf::dict`](mod@c::xpdf::dict): From `Dict`
//!     - [`c::xpdf::error`](mod@c::xpdf::error): From `Error`
//!     - [`c::xpdf::gfxfont`](mod@c::xpdf::gfxfont): From `GfxFont`
//!     - [`c::xpdf::globalparams`](mod@c::xpdf::globalparams): From `GlobalParams`
//!     - [`c::xpdf::jarithmeticdecoder`](mod@c::xpdf::jarithmeticdecoder): From `JArithmeticDecoder`
//!     - [`c::xpdf::jbig2stream`](mod@c::xpdf::jbig2stream): From `JBIG2Stream`
//!     - [`c::xpdf::jpxstream`](mod@c::xpdf::jpxstream): From `JPXStream`
//!     - [`c::xpdf::lexer`](mod@c::xpdf::lexer): From `Lexer`
//!     - [`c::xpdf::link`](mod@c::xpdf::link): From `Link`
//!     - [`c::xpdf::nametocharcode`](mod@c::xpdf::nametocharcode): From `NameToCharCode`
//!     - [`c::xpdf::object`](mod@c::xpdf::object): From `Object`
//!     - [`c::xpdf::optionalcontent`](mod@c::xpdf::optionalcontent): From `OptionalContent`
//!     - [`c::xpdf::outline`](mod@c::xpdf::outline): From `Outline`
//!     - [`c::xpdf::pdfdoc`](mod@c::xpdf::pdfdoc): From `PDFDoc`
//!     - [`c::xpdf::pstokenizer`](mod@c::xpdf::pstokenizer): From `PSTokenizer`
//!     - [`c::xpdf::page`](mod@c::xpdf::page): From `Page`
//!     - [`c::xpdf::parser`](mod@c::xpdf::parser): From `Parser`
//!     - [`c::xpdf::securityhandler`](mod@c::xpdf::securityhandler): From `SecurityHandler`
//!     - [`c::xpdf::stream`](mod@c::xpdf::stream): From `Stream`
//!     - [`c::xpdf::textstring`](mod@c::xpdf::textstring): From `TextString`
//!     - [`c::xpdf::utf8`](mod@c::xpdf::utf8): From `UTF8`
//!     - [`c::xpdf::unicodemap`](mod@c::xpdf::unicodemap): From `UnicodeMap`
//!     - [`c::xpdf::unicoderemapping`](mod@c::xpdf::unicoderemapping): From `UnicodeRemapping`
//!     - [`c::xpdf::xfascanner`](mod@c::xpdf::xfascanner): From `XFAScanner`
//!     - [`c::xpdf::xref`](mod@c::xpdf::xref): From `XRef`
//!     - [`c::xpdf::zoox`](mod@c::xpdf::zoox): From `Zoox`
//!   - [`c::png`](mod@c::png): libpng
//!     - [`c::png::png`](mod@c::png::png): From `png`
//!     - [`c::png::pngerror`](mod@c::png::pngerror): From `pngerror`
//!     - [`c::png::pngget`](mod@c::png::pngget): From `pngget`
//!     - [`c::png::pngmem`](mod@c::png::pngmem): From `pngmem`
//!     - [`c::png::pngread`](mod@c::png::pngread): From `pngread`
//!     - [`c::png::pngrio`](mod@c::png::pngrio): From `pngrio`
//!     - [`c::png::pngrtran`](mod@c::png::pngrtran): From `pngrtran`
//!     - [`c::png::pngrutil`](mod@c::png::pngrutil): From `pngrutil`
//!     - [`c::png::pngset`](mod@c::png::pngset): From `pngset`
//!     - [`c::png::pngtrans`](mod@c::png::pngtrans): From `pngtrans`
//!   - [`c::zlib`](mod@c::zlib): zlib
//!     - [`c::zlib::adler32`](mod@c::zlib::adler32): From `adler32`
//!     - [`c::zlib::crc32`](mod@c::zlib::crc32): From `crc32`
//!     - [`c::zlib::deflate`](mod@c::zlib::deflate): From `deflate`
//!     - [`c::zlib::inffast`](mod@c::zlib::inffast): From `inffast`
//!     - [`c::zlib::inflate`](mod@c::zlib::inflate): From `inflate`
//!     - [`c::zlib::inftrees`](mod@c::zlib::inftrees): From `inftrees`
//!     - [`c::zlib::trees`](mod@c::zlib::trees): From `trees`
//!     - [`c::zlib::zutil`](mod@c::zlib::zutil): From `zutil`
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
pub mod pdf;
pub mod build;
pub mod math;
pub mod paragraph;
pub mod page;
pub mod extensions;
pub mod etex;
pub mod job;
pub mod c;

use strings::StringPool;
use arith::Arithmetic;
use arith::random::Random;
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
use pdf::PdfMemory;
use pdf::output::PdfOutput;
use pdf::page::PdfPage;
use pdf::objects::PdfObjects;
use pdf::fonts::PdfFonts;
use pdf::ship::PdfShip;
use build::control::MainControl;
use build::pack::Packing;
use build::align::Alignment;
use math::typeset::MathStyle;
use paragraph::LineBreaker;
use paragraph::hyphenate::Hyphenator;
use paragraph::patterns::Patterns;
use page::PageBuilder;
use extensions::Extensions;
use etex::Etex;
use job::Job;
use errors::Exit;
use c::pdftex_externals::ExternalState;

/// The whole program, with all of its variables, in one structure per topic.
pub struct Tex {
    /// The string pool.
    pub strings: StringPool,
    /// Arithmetic with scaled dimensions.
    pub arith: Arithmetic,
    /// Random numbers.
    pub random: Random,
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
    /// The memory for PDF.
    pub pdf_memory: PdfMemory,
    /// Writing the PDF file.
    pub pdf_output: PdfOutput,
    /// The description of a page.
    pub pdf_page: PdfPage,
    /// The cross-reference table and the objects.
    pub pdf_objects: PdfObjects,
    /// Fonts in PDF, and virtual fonts.
    pub pdf_fonts: PdfFonts,
    /// Shipping pages and forms out as PDF.
    pub pdf_ship: PdfShip,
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
    /// `\write`, `\special` and the other extensions, with those of pdfTeX.
    pub extensions: Extensions,
    /// The extended features of e-TeX.
    pub etex: Etex,
    /// A run of TeX, from its start to its end.
    pub job: Job,
    pub external: ExternalState,
}

impl Default for Tex {
    fn default() -> Self {
        Tex {
            strings: StringPool::default(),
            arith: Arithmetic::default(),
            random: Random::default(),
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
            pdf_memory: PdfMemory::default(),
            pdf_output: PdfOutput::default(),
            pdf_page: PdfPage::default(),
            pdf_objects: PdfObjects::default(),
            pdf_fonts: PdfFonts::default(),
            pdf_ship: PdfShip::default(),
            control: MainControl::default(),
            packing: Packing::default(),
            alignment: Alignment::default(),
            math: MathStyle::default(),
            line_breaker: LineBreaker::default(),
            hyphenator: Hyphenator::default(),
            patterns: Patterns::default(),
            page: PageBuilder::default(),
            extensions: Extensions::default(),
            etex: Etex::default(),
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
                Exit::PdfError(t, p) => self.pdf_error(t, p),
                Exit::VfError(filename, msg) => {
                    self.strings
                        .vf_error(
                            filename,
                            msg,
                            &mut self.equivalents,
                            &mut self.printer,
                        )
                }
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
