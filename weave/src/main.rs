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
pub use part_05_data_structures::*;
pub use part_08_searching_for_module_names::*;
pub use part_09_lexical_scanning::*;
pub use part_10_inputting_the_next_token::*;
pub use part_14_parsing::*;
pub use part_15_implementing_the_productions::*;
pub use part_17_output_of_tokens::*;
pub use part_19_phase_three_processing::*;
#[derive(Clone, Copy)]
pub struct OutputState {
    pub end_field: i32,
    pub tok_field: i32,
    pub mode_field: i32,
}
impl Zero for OutputState {
    fn zero() -> Self {
        OutputState {
            end_field: 0,
            tok_field: 0,
            mode_field: 0,
        }
    }
}
#[derive(Clone, Copy)]
pub struct Xmem {
    pub num_field: i32,
    pub xlink_field: i32,
}
impl Zero for Xmem {
    fn zero() -> Self {
        Xmem {
            num_field: 0,
            xlink_field: 0,
        }
    }
}
pub struct Weave {
    pub output: TextFile,
    /// How bad was this run?
    ///
    /// §9
    pub history: i32,
    /// Specifies conversion of input characters.
    ///
    /// §13
    pub xord: Box<[u8]>,
    /// Specifies conversion of output characters.
    ///
    /// §13
    pub xchr: Box<[u8]>,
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
    /// `true` in Phase I, `false` in Phases II and III.
    ///
    /// §29
    pub phase_one: bool,
    /// `true` in Phase III, `false` in Phases I and II.
    ///
    /// §29
    pub phase_three: bool,
    /// Characters of names.
    ///
    /// §37
    pub byte_mem: Box<[[u8; 65536]]>,
    /// Directory into `byte_mem`.
    ///
    /// §37
    pub byte_start: Box<[u16]>,
    /// Hash table or tree links.
    ///
    /// §37
    pub link: Box<[u16]>,
    /// Type codes or tree links.
    ///
    /// §37
    pub ilk: Box<[u16]>,
    /// Heads of cross-reference lists.
    ///
    /// §37
    pub xref: Box<[u16]>,
    /// First unused position in `byte_start`.
    ///
    /// §39
    pub name_ptr: i32,
    /// First unused position in `byte_mem`.
    ///
    /// §39
    pub byte_ptr: Box<[u16]>,
    /// The current module number.
    ///
    /// §45
    pub module_count: i32,
    /// Is it changed?
    ///
    /// §45
    pub changed_module: Box<[bool]>,
    /// Has any module changed?
    ///
    /// §45
    pub change_exists: bool,
    /// §48
    pub xmem: Box<[Xmem]>,
    /// The largest occupied position in `xmem`.
    ///
    /// §48
    pub xref_ptr: i32,
    /// Either zero or `def_flag`.
    ///
    /// §48
    pub xref_switch: i32,
    /// Either zero or `def_flag`.
    ///
    /// §48
    pub mod_xref_switch: i32,
    /// Tokens.
    ///
    /// §53
    pub tok_mem: Box<[u16]>,
    /// Directory into `tok_mem`.
    ///
    /// §53
    pub tok_start: Box<[u16]>,
    /// First unused position in `tok_start`.
    ///
    /// §53
    pub text_ptr: i32,
    /// First unused position in `tok_mem`.
    ///
    /// §53
    pub tok_ptr: i32,
    /// Where the current identifier begins in the buffer.
    ///
    /// §55
    pub id_first: i32,
    /// Just after the current identifier in the buffer.
    ///
    /// §55
    pub id_loc: i32,
    /// Heads of hash lists.
    ///
    /// §55
    pub hash: Box<[u16]>,
    /// Points to the identifier just inserted.
    ///
    /// §63
    pub cur_name: i32,
    /// Name being sought for.
    ///
    /// §65
    pub mod_text: Box<[u8]>,
    /// General purpose `for` loop variable in the outer block.
    ///
    /// §71
    pub ii: i32,
    /// The number of the current line in the current file.
    ///
    /// §71
    pub line: i32,
    /// The number of the current line in the input file that is not currently being read.
    ///
    /// §71
    pub other_line: i32,
    /// Used when interchanging `line` with `other_line`.
    ///
    /// §71
    pub temp_line: i32,
    /// The last character position occupied in the buffer.
    ///
    /// §71
    pub limit: i32,
    /// The next character position to be read from the buffer.
    ///
    /// §71
    pub loc: i32,
    /// If `true`, there is no more input.
    ///
    /// §71
    pub input_has_ended: bool,
    /// If `true`, the current line is from `change_file`.
    ///
    /// §71
    pub changing: bool,
    /// If `true`, the current change is not yet recorded in `changed_module[module_count]`.
    ///
    /// §71
    pub change_pending: bool,
    /// §73
    pub change_buffer: Box<[u8]>,
    /// The last position occupied in `change_buffer`.
    ///
    /// §73
    pub change_limit: i32,
    /// Name of module just scanned.
    ///
    /// §93
    pub cur_module: i32,
    /// Are we scanning a hexadecimal constant?
    ///
    /// §93
    pub scanning_hex: bool,
    /// Control code waiting to be acting upon.
    ///
    /// §108
    pub next_control: i32,
    /// Indices into `byte_start` for format identifiers.
    ///
    /// §114
    pub lhs: i32,
    /// Indices into `byte_start` for format identifiers.
    ///
    /// §114
    pub rhs: i32,
    /// Temporary cross reference pointer.
    ///
    /// §118
    pub cur_xref: i32,
    /// Assembled characters.
    ///
    /// §121
    pub out_buf: Box<[u8]>,
    /// Number of characters in `out_buf`.
    ///
    /// §121
    pub out_ptr: i32,
    /// Coordinates of next line to be output.
    ///
    /// §121
    pub out_line: i32,
    /// Digits to output.
    ///
    /// §129
    pub dig: Box<[u8]>,
    /// Category codes of scraps.
    ///
    /// §144
    pub cat: Box<[u8]>,
    /// Translation texts of scraps.
    ///
    /// §144
    pub trans: Box<[u16]>,
    /// Current position for reducing productions.
    ///
    /// §144
    pub pp: i32,
    /// Beginning of the current scrap sequence.
    ///
    /// §144
    pub scrap_base: i32,
    /// Ending of the current scrap sequence.
    ///
    /// §144
    pub scrap_ptr: i32,
    /// Last scrap that has been examined.
    ///
    /// §144
    pub lo_ptr: i32,
    /// First scrap that has not been examined.
    ///
    /// §144
    pub hi_ptr: i32,
    /// `cur_end`, `cur_tok`, `cur_mode`.
    ///
    /// §202
    pub cur_state: OutputState,
    /// Info for non-current levels.
    ///
    /// §202
    pub stack: Box<[OutputState]>,
    /// First unused location in the output state stack.
    ///
    /// §202
    pub stack_ptr: i32,
    /// Former value of `out_line`.
    ///
    /// §219
    pub save_line: i32,
    /// Former value of `out_ptr`.
    ///
    /// §219
    pub save_place: i32,
    /// The current module name, or zero.
    ///
    /// §229
    pub this_module: i32,
    /// Pointer variables for rearranging a list.
    ///
    /// §234
    pub next_xref: i32,
    /// Pointer variables for rearranging a list.
    ///
    /// §234
    pub this_xref: i32,
    /// Pointer variables for rearranging a list.
    ///
    /// §234
    pub first_xref: i32,
    /// Pointer variables for rearranging a list.
    ///
    /// §234
    pub mid_xref: i32,
    /// Runs through the modules.
    ///
    /// §240
    pub k_module: i32,
    /// §242
    pub bucket: Box<[u16]>,
    /// Successor of `cur_name` when sorting.
    ///
    /// §242
    pub next_name: i32,
    /// Index into `bucket`.
    ///
    /// §242
    pub c: i32,
    /// Index into `hash`.
    ///
    /// §242
    pub h: i32,
    /// Links in the buckets.
    ///
    /// §242
    pub blink: Box<[u16]>,
    /// Depth of current buckets.
    ///
    /// §244
    pub cur_depth: i32,
    /// Index into `byte_mem`.
    ///
    /// §244
    pub cur_byte: i32,
    /// Row of `byte_mem`.
    ///
    /// §244
    pub cur_bank: i32,
    /// Current cross reference number.
    ///
    /// §244
    pub cur_val: i32,
    /// Collation order.
    ///
    /// §246
    pub collate: Box<[u8]>,
}
impl Weave {
    pub fn new() -> Self {
        Weave {
            output: stdout(),
            history: 0,
            xord: boxed(256),
            xchr: boxed(256),
            term_out: zero(),
            web_file: zero(),
            change_file: zero(),
            tex_file: zero(),
            buffer: boxed(11001),
            phase_one: false,
            phase_three: false,
            byte_mem: boxed(2),
            byte_start: boxed(10240),
            link: boxed(10240),
            ilk: boxed(10240),
            xref: boxed(10240),
            name_ptr: 0,
            byte_ptr: boxed(2),
            module_count: 0,
            changed_module: boxed(4001),
            change_exists: false,
            xmem: boxed(65536),
            xref_ptr: 0,
            xref_switch: 0,
            mod_xref_switch: 0,
            tok_mem: boxed(65536),
            tok_start: boxed(10240),
            text_ptr: 0,
            tok_ptr: 0,
            id_first: 0,
            id_loc: 0,
            hash: boxed(8502),
            cur_name: 0,
            mod_text: boxed(10001),
            ii: 0,
            line: 0,
            other_line: 0,
            temp_line: 0,
            limit: 0,
            loc: 0,
            input_has_ended: false,
            changing: false,
            change_pending: false,
            change_buffer: boxed(1001),
            change_limit: 0,
            cur_module: 0,
            scanning_hex: false,
            next_control: 0,
            lhs: 0,
            rhs: 0,
            cur_xref: 0,
            out_buf: boxed(81),
            out_ptr: 0,
            out_line: 0,
            dig: boxed(5),
            cat: boxed(10001),
            trans: boxed(10001),
            pp: 0,
            scrap_base: 0,
            scrap_ptr: 0,
            lo_ptr: 0,
            hi_ptr: 0,
            cur_state: zero(),
            stack: boxed(2000),
            stack_ptr: 0,
            save_line: 0,
            save_place: 0,
            this_module: 0,
            next_xref: 0,
            this_xref: 0,
            first_xref: 0,
            mid_xref: 0,
            k_module: 0,
            bucket: boxed(256),
            next_name: 0,
            c: 0,
            h: 0,
            blink: boxed(10240),
            cur_depth: 0,
            cur_byte: 0,
            cur_bank: 0,
            cur_val: 0,
            collate: boxed(230),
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
pub mod part_03_input_and_output;
pub mod part_04_reporting_errors_to_the_user;
pub mod part_05_data_structures;
pub mod part_06_searching_for_identifiers;
pub mod part_07_initializing_the_table_of_reserved_words;
pub mod part_08_searching_for_module_names;
pub mod part_09_lexical_scanning;
pub mod part_10_inputting_the_next_token;
pub mod part_11_phase_one_processing;
pub mod part_12_low_level_output_routines;
pub mod part_13_routines_that_copy_tex_material;
pub mod part_14_parsing;
pub mod part_15_implementing_the_productions;
pub mod part_16_initializing_the_scraps;
pub mod part_17_output_of_tokens;
pub mod part_18_phase_two_processing;
pub mod part_19_phase_three_processing;
pub mod part_20_debugging;
pub mod part_21_the_main_program;
pub mod part_22_system_dependent_changes;
pub mod part_23_index;
include!("args.rs");

fn main() {
    let [web, change, tex] = arguments("weave FILE.web FILE.ch FILE.tex");
    let mut weave = Weave::new();
    weave.web_file.bind(web);
    weave.change_file.bind(change);
    weave.tex_file.bind(tex);
    run(&mut weave, Weave::main_program, Weave::entry);
    println!();
    // Leaving this way runs no destructors, and the files are closed by theirs.
    let failed = weave.history > HARMLESS_MESSAGE;
    drop(weave);
    std::process::exit(failed.into());
}
