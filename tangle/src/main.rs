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
pub use part_07_searching_for_module_names::*;
pub use part_08_tokens::*;
pub use part_09_stacks_for_output::*;
pub use part_10_producing_the_output::*;
pub use part_12_introduction_to_the_input_phase::*;
#[derive(Clone, Copy)]
pub struct OutputState {
    pub end_field: i32,
    pub byte_field: i32,
    pub name_field: i32,
    pub repl_field: i32,
    pub mod_field: i32,
}
impl Zero for OutputState {
    fn zero() -> Self {
        OutputState {
            end_field: 0,
            byte_field: 0,
            name_field: 0,
            repl_field: 0,
            mod_field: 0,
        }
    }
}
pub struct Tangle {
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
    pub pascal_file: TextFile,
    /// §25
    pub pool: TextFile,
    /// §27
    pub buffer: Box<[u8]>,
    /// `true` in Phase I, `false` in Phase II.
    ///
    /// §29
    pub phase_one: bool,
    /// Characters of names.
    ///
    /// §38
    pub byte_mem: Box<[[u8; 45001]]>,
    /// Tokens.
    ///
    /// §38
    pub tok_mem: Box<[[u8; 65001]]>,
    /// Directory into `byte_mem`.
    ///
    /// §38
    pub byte_start: Box<[u16]>,
    /// Directory into `tok_mem`.
    ///
    /// §38
    pub tok_start: Box<[u16]>,
    /// Hash table or tree links.
    ///
    /// §38
    pub link: Box<[u16]>,
    /// Type codes or tree links.
    ///
    /// §38
    pub ilk: Box<[u16]>,
    /// Info corresponding to names.
    ///
    /// §38
    pub equiv: Box<[u16]>,
    /// Relates replacement texts.
    ///
    /// §38
    pub text_link: Box<[u16]>,
    /// First unused position in `byte_start`.
    ///
    /// §40
    pub name_ptr: i32,
    /// Next number to be given to a string of length `<>1`.
    ///
    /// §40
    pub string_ptr: i32,
    /// First unused position in `byte_mem`.
    ///
    /// §40
    pub byte_ptr: Box<[u16]>,
    /// Sort of a hash for the whole string pool.
    ///
    /// §40
    pub pool_check_sum: i32,
    /// First unused position in `tok_start`.
    ///
    /// §44
    pub text_ptr: i32,
    /// First unused position in a given segment of `tok_mem`.
    ///
    /// §44
    pub tok_ptr: Box<[u16]>,
    /// Current segment of `tok_mem`.
    ///
    /// §44
    pub z: i32,
    /// Where the current identifier begins in the buffer.
    ///
    /// §50
    pub id_first: i32,
    /// Just after the current identifier in the buffer.
    ///
    /// §50
    pub id_loc: i32,
    /// Correction to length in case of strings.
    ///
    /// §50
    pub double_chars: i32,
    /// Heads of hash lists.
    ///
    /// §50
    pub hash: Box<[u16]>,
    /// Heads of hash lists.
    ///
    /// §50
    pub chop_hash: Box<[u16]>,
    /// Chopped identifier.
    ///
    /// §50
    pub chopped_id: Box<[u8]>,
    /// Name being sought for.
    ///
    /// §65
    pub mod_text: Box<[u8]>,
    /// Most recent replacement text of unnamed module.
    ///
    /// §70
    pub last_unnamed: i32,
    /// `cur_end`, `cur_byte`, `cur_name`, `cur_repl`, `cur_mod`.
    ///
    /// §79
    pub cur_state: OutputState,
    /// Info for non-current levels.
    ///
    /// §79
    pub stack: Box<[OutputState]>,
    /// First unused location in the output state stack.
    ///
    /// §79
    pub stack_ptr: i32,
    /// The segment of `tok_mem` from which output is coming.
    ///
    /// §80
    pub zo: i32,
    /// Current depth of `@{…@}` nesting.
    ///
    /// §82
    pub brace_level: i32,
    /// Additional information corresponding to output token.
    ///
    /// §86
    pub cur_val: i32,
    /// Assembled characters.
    ///
    /// §94
    pub out_buf: Box<[u8]>,
    /// First available place in `out_buf`.
    ///
    /// §94
    pub out_ptr: i32,
    /// Last breaking place in `out_buf`.
    ///
    /// §94
    pub break_ptr: i32,
    /// Last semicolon breaking place in `out_buf`.
    ///
    /// §94
    pub semi_ptr: i32,
    /// Current status of partial output.
    ///
    /// §95
    pub out_state: i32,
    /// Pending values.
    ///
    /// §95
    pub out_val: i32,
    /// Pending values.
    ///
    /// §95
    pub out_app: i32,
    /// Sign to use if appending `out_val>=0`.
    ///
    /// §95
    pub out_sign: i32,
    /// Sign to use if appending a zero.
    ///
    /// §95
    pub last_sign: i32,
    /// A contribution to `out_buf`.
    ///
    /// §100
    pub out_contrib: Box<[u8]>,
    /// General purpose `for` loop variable in the outer block.
    ///
    /// §124
    pub ii: i32,
    /// The number of the current line in the current file.
    ///
    /// §124
    pub line: i32,
    /// The number of the current line in the input file that is not currently being read.
    ///
    /// §124
    pub other_line: i32,
    /// Used when interchanging `line` with `other_line`.
    ///
    /// §124
    pub temp_line: i32,
    /// The last character position occupied in the buffer.
    ///
    /// §124
    pub limit: i32,
    /// The next character position to be read from the buffer.
    ///
    /// §124
    pub loc: i32,
    /// If `true`, there is no more input.
    ///
    /// §124
    pub input_has_ended: bool,
    /// If `true`, the current line is from `change_file`.
    ///
    /// §124
    pub changing: bool,
    /// §126
    pub change_buffer: Box<[u8]>,
    /// The last position occupied in `change_buffer`.
    ///
    /// §126
    pub change_limit: i32,
    /// Name of module just scanned.
    ///
    /// §143
    pub cur_module: i32,
    /// Are we scanning a hexadecimal constant?
    ///
    /// §143
    pub scanning_hex: bool,
    /// Control code waiting to be acted upon.
    ///
    /// §156
    pub next_control: i32,
    /// Replacement text formed by `scan_repl`.
    ///
    /// §164
    pub cur_repl_text: i32,
    /// The current module number.
    ///
    /// §171
    pub module_count: i32,
}
impl Tangle {
    pub fn new() -> Self {
        Tangle {
            output: stdout(),
            history: 0,
            xord: boxed(256),
            xchr: boxed(256),
            term_out: zero(),
            web_file: zero(),
            change_file: zero(),
            pascal_file: zero(),
            pool: zero(),
            buffer: boxed(101),
            phase_one: false,
            byte_mem: boxed(2),
            tok_mem: boxed(3),
            byte_start: boxed(4001),
            tok_start: boxed(2001),
            link: boxed(4001),
            ilk: boxed(4001),
            equiv: boxed(4001),
            text_link: boxed(2001),
            name_ptr: 0,
            string_ptr: 0,
            byte_ptr: boxed(2),
            pool_check_sum: 0,
            text_ptr: 0,
            tok_ptr: boxed(3),
            z: 0,
            id_first: 0,
            id_loc: 0,
            double_chars: 0,
            hash: boxed(354),
            chop_hash: boxed(354),
            chopped_id: boxed(8),
            mod_text: boxed(401),
            last_unnamed: 0,
            cur_state: zero(),
            stack: boxed(50),
            stack_ptr: 0,
            zo: 0,
            brace_level: 0,
            cur_val: 0,
            out_buf: boxed(145),
            out_ptr: 0,
            break_ptr: 0,
            semi_ptr: 0,
            out_state: 0,
            out_val: 0,
            out_app: 0,
            out_sign: 0,
            last_sign: 0,
            out_contrib: boxed(72),
            ii: 0,
            line: 0,
            other_line: 0,
            temp_line: 0,
            limit: 0,
            loc: 0,
            input_has_ended: false,
            changing: false,
            change_buffer: boxed(101),
            change_limit: 0,
            cur_module: 0,
            scanning_hex: false,
            next_control: 0,
            cur_repl_text: 0,
            module_count: 0,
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
pub mod part_07_searching_for_module_names;
pub mod part_08_tokens;
pub mod part_09_stacks_for_output;
pub mod part_10_producing_the_output;
pub mod part_11_the_big_output_switch;
pub mod part_12_introduction_to_the_input_phase;
pub mod part_13_inputting_the_next_token;
pub mod part_14_scanning_a_numeric_definition;
pub mod part_15_scanning_a_macro_definition;
pub mod part_16_scanning_a_module;
pub mod part_17_debugging;
pub mod part_18_the_main_program;
pub mod part_19_system_dependent_changes;
pub mod part_20_index;
include!("args.rs");

fn main() {
    let [web, change, pascal, pool] = arguments("tangle FILE.web FILE.ch FILE.p FILE.pool");
    let mut tangle = Tangle::new();
    tangle.web_file.bind(web);
    tangle.change_file.bind(change);
    tangle.pascal_file.bind(pascal);
    tangle.pool.bind(pool);
    run(&mut tangle, Tangle::main_program, Tangle::entry);
    println!();
    // Leaving this way runs no destructors, and the files are closed by theirs.
    let failed = tangle.history > HARMLESS_MESSAGE;
    drop(tangle);
    std::process::exit(failed.into());
}
