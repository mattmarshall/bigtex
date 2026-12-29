// This crate is generated from a WEB program by //lean:web_to_rust, between
// prelude.rs and the program's own main function. Do not edit it.

#![forbid(unsafe_code)]
// The program keeps Pascal's shape: every variable is declared at the top of
// its routine and assigned before the compiler can see that it is used.
#![allow(unused_assignments, unused_mut, unused_variables, unused_labels, unused_parens)]
#![allow(dead_code, unreachable_code, path_statements, clippy::all)]
// What is translated from C keeps the names it has there, and its `while (1)`.
#![allow(non_snake_case, while_true)]
// e-TeX compares a 32-bit integer with the largest one, as its Pascal does.
#![allow(unused_comparisons)]

use pascal_rt::*;
pub use part_01_introduction::*;
pub use part_02_the_character_set::*;
pub use part_03_device_independent_file_format::*;
pub use part_06_optional_modes_of_output::*;
pub use part_07_defining_fonts::*;
pub use part_09_translation_to_symbolic_form::*;
pub struct Dvitype {
    pub output: TextFile,
    /// Specifies conversion of input characters.
    ///
    /// §10
    pub xord: Box<[u8]>,
    /// Specifies conversion of output characters.
    ///
    /// §10
    pub xchr: Box<[u8]>,
    /// The stuff we are `DVI`typing.
    ///
    /// §22
    pub dvi_file: PascalFile<u8>,
    /// A font metric file.
    ///
    /// §22
    pub tfm_file: PascalFile<u8>,
    /// Where we are about to look, in `dvi_file`.
    ///
    /// §24
    pub cur_loc: i32,
    /// External name, with no lower case letters.
    ///
    /// §24
    pub cur_name: Box<[u8]>,
    /// Four bytes input at once.
    ///
    /// §25
    pub b0: i32,
    /// Four bytes input at once.
    ///
    /// §25
    pub b1: i32,
    /// Four bytes input at once.
    ///
    /// §25
    pub b2: i32,
    /// Four bytes input at once.
    ///
    /// §25
    pub b3: i32,
    /// External font numbers.
    ///
    /// §30
    pub font_num: Box<[i32]>,
    /// Starting positions of external font names.
    ///
    /// §30
    pub font_name: Box<[u16]>,
    /// Characters of names.
    ///
    /// §30
    pub names: Box<[u8]>,
    /// Check sums.
    ///
    /// §30
    pub font_check_sum: Box<[i32]>,
    /// Scale factors.
    ///
    /// §30
    pub font_scaled_size: Box<[i32]>,
    /// Design sizes.
    ///
    /// §30
    pub font_design_size: Box<[i32]>,
    /// Boundary between “small” and “large” spaces.
    ///
    /// §30
    pub font_space: Box<[i32]>,
    /// Beginning characters in fonts.
    ///
    /// §30
    pub font_bc: Box<[i32]>,
    /// Ending characters in fonts.
    ///
    /// §30
    pub font_ec: Box<[i32]>,
    /// Index into `width` table.
    ///
    /// §30
    pub width_base: Box<[i32]>,
    /// Character widths, in `DVI` units.
    ///
    /// §30
    pub width: Box<[i32]>,
    /// The number of known fonts.
    ///
    /// §30
    pub nf: i32,
    /// The number of known character widths.
    ///
    /// §30
    pub width_ptr: i32,
    /// `TFM` width data in `DVI` units.
    ///
    /// §33
    pub in_width: Box<[i32]>,
    /// Check sum found in `tfm_file`.
    ///
    /// §33
    pub tfm_check_sum: i32,
    /// Design size found in `tfm_file`, in `DVI` units.
    ///
    /// §33
    pub tfm_design_size: i32,
    /// `DVI` units per absolute `TFM` unit.
    ///
    /// §33
    pub tfm_conv: f64,
    /// Actual character widths, in pixels.
    ///
    /// §39
    pub pixel_width: Box<[i32]>,
    /// Converts `DVI` units to pixels.
    ///
    /// §39
    pub conv: f64,
    /// Converts unmagnified `DVI` units to pixels.
    ///
    /// §39
    pub true_conv: f64,
    /// Stated conversion ratio.
    ///
    /// §39
    pub numerator: i32,
    /// Stated conversion ratio.
    ///
    /// §39
    pub denominator: i32,
    /// Magnification factor times 1000.
    ///
    /// §39
    pub mag: i32,
    /// Controls the amount of output.
    ///
    /// §41
    pub out_mode: i32,
    /// At most this many `bop..eop` pages will be printed.
    ///
    /// §41
    pub max_pages: i32,
    /// Pixels per inch.
    ///
    /// §41
    pub resolution: f64,
    /// If positive, overrides the postamble’s magnification.
    ///
    /// §41
    pub new_mag: i32,
    /// Count values to select starting page.
    ///
    /// §42
    pub start_count: Box<[i32]>,
    /// Is the `start_count` value relevant?
    ///
    /// §42
    pub start_there: Box<[bool]>,
    /// The last count considered significant.
    ///
    /// §42
    pub start_vals: i32,
    /// The count values on the current page.
    ///
    /// §42
    pub count: Box<[i32]>,
    /// §45
    pub buffer: Box<[u8]>,
    /// The terminal, considered as an input file.
    ///
    /// §45
    pub term_in: TextFile,
    /// The terminal, considered as an output file.
    ///
    /// §45
    pub term_out: TextFile,
    /// The number of characters read.
    ///
    /// §48
    pub buf_ptr: i32,
    /// Are we reading the postamble?
    ///
    /// §57
    pub in_postamble: bool,
    /// §64
    pub default_directory: Box<[u8]>,
    /// The number of characters in `text_buf`.
    ///
    /// §67
    pub text_ptr: i32,
    /// Saved characters.
    ///
    /// §67
    pub text_buf: Box<[u8]>,
    /// Current state values.
    ///
    /// §72
    pub h: i32,
    /// Current state values.
    ///
    /// §72
    pub v: i32,
    /// Current state values.
    ///
    /// §72
    pub w: i32,
    /// Current state values.
    ///
    /// §72
    pub x: i32,
    /// Current state values.
    ///
    /// §72
    pub y: i32,
    /// Current state values.
    ///
    /// §72
    pub z: i32,
    /// Current state values.
    ///
    /// §72
    pub hh: i32,
    /// Current state values.
    ///
    /// §72
    pub vv: i32,
    /// Pushed down values in `DVI` units.
    ///
    /// §72
    pub hstack: Box<[i32]>,
    /// Pushed down values in `DVI` units.
    ///
    /// §72
    pub vstack: Box<[i32]>,
    /// Pushed down values in `DVI` units.
    ///
    /// §72
    pub wstack: Box<[i32]>,
    /// Pushed down values in `DVI` units.
    ///
    /// §72
    pub xstack: Box<[i32]>,
    /// Pushed down values in `DVI` units.
    ///
    /// §72
    pub ystack: Box<[i32]>,
    /// Pushed down values in `DVI` units.
    ///
    /// §72
    pub zstack: Box<[i32]>,
    /// Pushed down values in pixels.
    ///
    /// §72
    pub hhstack: Box<[i32]>,
    /// Pushed down values in pixels.
    ///
    /// §72
    pub vvstack: Box<[i32]>,
    /// The value of `abs(v)` should probably not exceed this.
    ///
    /// §73
    pub max_v: i32,
    /// The value of `abs(h)` should probably not exceed this.
    ///
    /// §73
    pub max_h: i32,
    /// The stack depth should not exceed this.
    ///
    /// §73
    pub max_s: i32,
    /// The record high levels.
    ///
    /// §73
    pub max_v_so_far: i32,
    /// The record high levels.
    ///
    /// §73
    pub max_h_so_far: i32,
    /// The record high levels.
    ///
    /// §73
    pub max_s_so_far: i32,
    /// The stated total number of pages.
    ///
    /// §73
    pub total_pages: i32,
    /// The total number of pages seen so far.
    ///
    /// §73
    pub page_count: i32,
    /// Current stack size.
    ///
    /// §78
    pub s: i32,
    /// Stack size to print.
    ///
    /// §78
    pub ss: i32,
    /// Current internal font number.
    ///
    /// §78
    pub cur_font: i32,
    /// Is the current command being translated in full?
    ///
    /// §78
    pub showing: bool,
    /// The previous `bop` command location.
    ///
    /// §97
    pub old_backpointer: i32,
    /// The current `bop` command location.
    ///
    /// §97
    pub new_backpointer: i32,
    /// Has the starting page been found?
    ///
    /// §97
    pub started: bool,
    /// Byte location where the postamble begins.
    ///
    /// §101
    pub post_loc: i32,
    /// The pointer following `post`.
    ///
    /// §101
    pub first_backpointer: i32,
    /// Byte location of the first page to process.
    ///
    /// §101
    pub start_loc: i32,
    /// Byte location immediately following the preamble.
    ///
    /// §101
    pub after_pre: i32,
    /// General purpose registers.
    ///
    /// §108
    pub k: i32,
    /// General purpose registers.
    ///
    /// §108
    pub m: i32,
    /// General purpose registers.
    ///
    /// §108
    pub n: i32,
    /// General purpose registers.
    ///
    /// §108
    pub p: i32,
    /// General purpose registers.
    ///
    /// §108
    pub q: i32,
}
impl Dvitype {
    pub fn new() -> Self {
        Dvitype {
            output: stdout(),
            xord: boxed(256),
            xchr: boxed(256),
            dvi_file: zero(),
            tfm_file: zero(),
            cur_loc: 0,
            cur_name: boxed(50),
            b0: 0,
            b1: 0,
            b2: 0,
            b3: 0,
            font_num: boxed(101),
            font_name: boxed(101),
            names: boxed(1000),
            font_check_sum: boxed(101),
            font_scaled_size: boxed(101),
            font_design_size: boxed(101),
            font_space: boxed(101),
            font_bc: boxed(101),
            font_ec: boxed(101),
            width_base: boxed(101),
            width: boxed(10001),
            nf: 0,
            width_ptr: 0,
            in_width: boxed(256),
            tfm_check_sum: 0,
            tfm_design_size: 0,
            tfm_conv: 0.0,
            pixel_width: boxed(10001),
            conv: 0.0,
            true_conv: 0.0,
            numerator: 0,
            denominator: 0,
            mag: 0,
            out_mode: 0,
            max_pages: 0,
            resolution: 0.0,
            new_mag: 0,
            start_count: boxed(10),
            start_there: boxed(10),
            start_vals: 0,
            count: boxed(10),
            buffer: boxed(151),
            term_in: zero(),
            term_out: zero(),
            buf_ptr: 0,
            in_postamble: false,
            default_directory: boxed(9),
            text_ptr: 0,
            text_buf: boxed(79),
            h: 0,
            v: 0,
            w: 0,
            x: 0,
            y: 0,
            z: 0,
            hh: 0,
            vv: 0,
            hstack: boxed(101),
            vstack: boxed(101),
            wstack: boxed(101),
            xstack: boxed(101),
            ystack: boxed(101),
            zstack: boxed(101),
            hhstack: boxed(101),
            vvstack: boxed(101),
            max_v: 0,
            max_h: 0,
            max_s: 0,
            max_v_so_far: 0,
            max_h_so_far: 0,
            max_s_so_far: 0,
            total_pages: 0,
            page_count: 0,
            s: 0,
            ss: 0,
            cur_font: 0,
            showing: false,
            old_backpointer: 0,
            new_backpointer: 0,
            started: false,
            post_loc: 0,
            first_backpointer: 0,
            start_loc: 0,
            after_pre: 0,
            k: 0,
            m: 0,
            n: 0,
            p: 0,
            q: 0,
        }
    }
    pub fn entry(label: i32) -> usize {
        match label {
            9999 => 1,
            _ => 0,
        }
    }
}
pub mod part_01_introduction;
pub mod part_02_the_character_set;
pub mod part_03_device_independent_file_format;
pub mod part_04_input_from_binary_files;
pub mod part_05_reading_the_font_information;
pub mod part_06_optional_modes_of_output;
pub mod part_07_defining_fonts;
pub mod part_08_low_level_output_routines;
pub mod part_09_translation_to_symbolic_form;
pub mod part_10_skipping_pages;
pub mod part_11_using_the_backpointers;
pub mod part_12_reading_the_postamble;
pub mod part_13_the_main_program;
pub mod part_14_system_dependent_changes;
pub mod part_15_index;
include!("args.rs");

/// `dvitype FILE.dvi`
///
/// The description goes to standard output. DVItype asks its questions on
/// standard error and reads the answers from standard input.
fn main() {
    let [dvi] = arguments("dvitype FILE.dvi");
    let mut dvitype = Dvitype::new();
    dvitype.dvi_file.bind(dvi);
    dvitype.term_in.bind_terminal();
    dvitype.term_out.bind_errors();
    run(&mut dvitype, Dvitype::main_program, Dvitype::entry);
}
