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
pub use part_03_basic_input_routines::*;
pub use part_05_scanning_property_names::*;
pub use part_07_storing_the_property_values::*;
pub use part_08_the_input_phase::*;
pub use part_09_the_checking_and_massaging_phase::*;
#[derive(Clone, Copy)]
pub struct FourBytes {
    pub b0: i32,
    pub b1: i32,
    pub b2: i32,
    pub b3: i32,
}
impl Zero for FourBytes {
    fn zero() -> Self {
        FourBytes {
            b0: 0,
            b1: 0,
            b2: 0,
            b3: 0,
        }
    }
}
#[derive(Clone, Copy)]
pub struct LabelTable {
    pub rr: i32,
    pub cc: i32,
}
impl Zero for LabelTable {
    fn zero() -> Self {
        LabelTable { rr: 0, cc: 0 }
    }
}
pub struct Pltotf {
    pub output: TextFile,
    /// §5
    pub pl_file: TextFile,
    /// §15
    pub tfm_file: PascalFile<u8>,
    /// Conversion table.
    ///
    /// §18
    pub xord: Box<[u8]>,
    /// The number of the current line.
    ///
    /// §21
    pub line: i32,
    /// The number of lines since the last bad indentation.
    ///
    /// §21
    pub good_indent: i32,
    /// The number of spaces per open parenthesis, zero if unknown.
    ///
    /// §21
    pub indent: i32,
    /// The current number of open parentheses.
    ///
    /// §21
    pub level: i32,
    /// Are the left and right ends of the buffer at end-of-line marks?
    ///
    /// §23
    pub left_ln: bool,
    /// Are the left and right ends of the buffer at end-of-line marks?
    ///
    /// §23
    pub right_ln: bool,
    /// Position of the last character present in the buffer.
    ///
    /// §23
    pub limit: i32,
    /// Position of the last character read in the buffer.
    ///
    /// §23
    pub loc: i32,
    /// §23
    pub buffer: Box<[u8]>,
    /// There is no more input to read.
    ///
    /// §23
    pub input_has_ended: bool,
    /// The number of characters printed on the current line.
    ///
    /// §25
    pub chars_on_line: i32,
    /// We have just read this.
    ///
    /// §30
    pub cur_char: i32,
    /// §36
    pub start: Box<[u16]>,
    /// §36
    pub dictionary: Box<[u8]>,
    /// The first available place in `start`.
    ///
    /// §36
    pub start_ptr: i32,
    /// The first available place in `dictionary`.
    ///
    /// §36
    pub dict_ptr: i32,
    /// A name to look up.
    ///
    /// §38
    pub cur_name: Box<[u8]>,
    /// Its length.
    ///
    /// §38
    pub name_length: i32,
    /// Its ordinal number in the dictionary.
    ///
    /// §38
    pub name_ptr: i32,
    /// §39
    pub nhash: Box<[u8]>,
    /// Current position in the hash table.
    ///
    /// §39
    pub cur_hash: i32,
    /// §44
    pub equiv: Box<[u8]>,
    /// Equivalent most recently found in `equiv`.
    ///
    /// §44
    pub cur_code: i32,
    /// A four-byte accumulator.
    ///
    /// §58
    pub cur_bytes: FourBytes,
    /// `2^21` times `d_j`.
    ///
    /// §65
    pub fraction_digits: Box<[i32]>,
    /// The header block.
    ///
    /// §67
    pub header_bytes: Box<[u8]>,
    /// The number of header bytes in use.
    ///
    /// §67
    pub header_ptr: i32,
    /// The design size.
    ///
    /// §67
    pub design_size: i32,
    /// Reciprocal of the scaling factor.
    ///
    /// §67
    pub design_units: i32,
    /// Does the file claim to be seven-bit-safe?
    ///
    /// §67
    pub seven_bit_safe_flag: bool,
    /// The ligature program.
    ///
    /// §67
    pub lig_kern: Box<[FourBytes]>,
    /// The number of ligature/kern instructions so far.
    ///
    /// §67
    pub nl: i32,
    /// The final value of `nl` must be at least this.
    ///
    /// §67
    pub min_nl: i32,
    /// The distinct kerning amounts.
    ///
    /// §67
    pub kern: Box<[i32]>,
    /// The number of entries of `kern`.
    ///
    /// §67
    pub nk: i32,
    /// Extensible character specs.
    ///
    /// §67
    pub exten: Box<[FourBytes]>,
    /// The number of extensible characters.
    ///
    /// §67
    pub ne: i32,
    /// `FONTDIMEN` parameters.
    ///
    /// §67
    pub param: Box<[i32]>,
    /// The largest parameter set nonzero.
    ///
    /// §67
    pub np: i32,
    /// Did the user name the check sum?
    ///
    /// §67
    pub check_sum_specified: bool,
    /// The right boundary character, or 256 if unspecified.
    ///
    /// §67
    pub bchar: i32,
    /// Character dimensions and kerns.
    ///
    /// §72
    pub memory: Box<[i32]>,
    /// Largest `memory` word in use.
    ///
    /// §72
    pub mem_ptr: i32,
    /// To make lists of `memory` items.
    ///
    /// §72
    pub link: Box<[u16]>,
    /// Pointers to the widths.
    ///
    /// §72
    pub char_wd: Box<[u16]>,
    /// Pointers to the heights.
    ///
    /// §72
    pub char_ht: Box<[u16]>,
    /// Pointers to the depths.
    ///
    /// §72
    pub char_dp: Box<[u16]>,
    /// Pointers to italic corrections.
    ///
    /// §72
    pub char_ic: Box<[u16]>,
    /// Character tags.
    ///
    /// §72
    pub char_tag: Box<[u8]>,
    /// Pointers to ligature labels, next larger characters, or extensible characters.
    ///
    /// §72
    pub char_remainder: Box<[u16]>,
    /// The next larger interval that is worth trying.
    ///
    /// §76
    pub next_d: i32,
    /// §79
    pub index: Box<[u8]>,
    /// Number of words to remove, if list is being shortened.
    ///
    /// §79
    pub excess: i32,
    /// The current character or byte being processed.
    ///
    /// §81
    pub c: i32,
    /// Was the last `LIGTABLE` property `LIG` or `KRN`?
    ///
    /// §98
    pub lk_step_ended: bool,
    /// An index into `kern`.
    ///
    /// §98
    pub krn_ptr: i32,
    /// Do seven-bit characters generate eight-bit ones?
    ///
    /// §109
    pub seven_unsafe: bool,
    /// Size of the intervals needed for rounding.
    ///
    /// §114
    pub delta: i32,
    /// An index into `lig_kern`.
    ///
    /// §118
    pub lig_ptr: i32,
    /// `256x+y+1` for `x≤257` and `y≤255`.
    ///
    /// §118
    pub hash: Box<[i32]>,
    /// §118
    pub class: Box<[u8]>,
    /// §118
    pub lig_z: Box<[u16]>,
    /// The number of nonzero entries in `hash`.
    ///
    /// §118
    pub hash_ptr: i32,
    /// List of those nonzero entries.
    ///
    /// §118
    pub hash_list: Box<[u16]>,
    /// Index into the hash table.
    ///
    /// §118
    pub h: i32,
    /// Temporary register.
    ///
    /// §118
    pub tt: i32,
    /// Problematic ligature pair.
    ///
    /// §118
    pub x_lig_cycle: i32,
    /// Problematic ligature pair.
    ///
    /// §118
    pub y_lig_cycle: i32,
    /// The smallest character code in the font.
    ///
    /// §129
    pub bc: i32,
    /// The largest character code in the font.
    ///
    /// §129
    pub ec: i32,
    /// The number of words in the header block.
    ///
    /// §129
    pub lh: i32,
    /// The number of words in the entire `TFM` file.
    ///
    /// §129
    pub lf: i32,
    /// Has a font character been found?
    ///
    /// §129
    pub not_found: bool,
    /// Width being used to compute a check sum.
    ///
    /// §129
    pub temp_width: i32,
    /// Index into `header_bytes`.
    ///
    /// §132
    pub j: i32,
    /// Index into `memory`.
    ///
    /// §132
    pub p: i32,
    /// Runs through the list heads for dimensions.
    ///
    /// §132
    pub q: i32,
    /// Runs through the parameters.
    ///
    /// §132
    pub par_ptr: i32,
    /// §138
    pub label_table: Box<[LabelTable]>,
    /// Index of highest entry in `label_table`.
    ///
    /// §138
    pub label_ptr: i32,
    /// Index into `label_table`.
    ///
    /// §138
    pub sort_ptr: i32,
    /// Smallest offset value that might work.
    ///
    /// §138
    pub lk_offset: i32,
    /// Label value that is being redirected.
    ///
    /// §138
    pub t: i32,
    /// Do we need a special word for `bchar`?
    ///
    /// §138
    pub extra_loc_needed: bool,
}
impl Pltotf {
    pub fn new() -> Self {
        Pltotf {
            output: stdout(),
            pl_file: zero(),
            tfm_file: zero(),
            xord: boxed(256),
            line: 0,
            good_indent: 0,
            indent: 0,
            level: 0,
            left_ln: false,
            right_ln: false,
            limit: 0,
            loc: 0,
            buffer: boxed(60),
            input_has_ended: false,
            chars_on_line: 0,
            cur_char: 0,
            start: boxed(88),
            dictionary: boxed(601),
            start_ptr: 0,
            dict_ptr: 0,
            cur_name: boxed(20),
            name_length: 0,
            name_ptr: 0,
            nhash: boxed(101),
            cur_hash: 0,
            equiv: boxed(89),
            cur_code: 0,
            cur_bytes: zero(),
            fraction_digits: boxed(7),
            header_bytes: boxed(101),
            header_ptr: 0,
            design_size: 0,
            design_units: 0,
            seven_bit_safe_flag: false,
            lig_kern: boxed(5001),
            nl: 0,
            min_nl: 0,
            kern: boxed(501),
            nk: 0,
            exten: boxed(256),
            ne: 0,
            param: boxed(30),
            np: 0,
            check_sum_specified: false,
            bchar: 0,
            memory: boxed(1033),
            mem_ptr: 0,
            link: boxed(1033),
            char_wd: boxed(256),
            char_ht: boxed(256),
            char_dp: boxed(256),
            char_ic: boxed(256),
            char_tag: boxed(256),
            char_remainder: boxed(257),
            next_d: 0,
            index: boxed(1033),
            excess: 0,
            c: 0,
            lk_step_ended: false,
            krn_ptr: 0,
            seven_unsafe: false,
            delta: 0,
            lig_ptr: 0,
            hash: boxed(5004),
            class: boxed(5004),
            lig_z: boxed(5004),
            hash_ptr: 0,
            hash_list: boxed(5004),
            h: 0,
            tt: 0,
            x_lig_cycle: 0,
            y_lig_cycle: 0,
            bc: 0,
            ec: 0,
            lh: 0,
            lf: 0,
            not_found: false,
            temp_width: 0,
            j: 0,
            p: 0,
            q: 0,
            par_ptr: 0,
            label_table: boxed(257),
            label_ptr: 0,
            sort_ptr: 0,
            lk_offset: 0,
            t: 0,
            extra_loc_needed: false,
        }
    }
    pub fn entry(label: i32) -> usize {
        match label {
            _ => 0,
        }
    }
}
pub mod part_01_introduction;
pub mod part_02_property_list_description_of_font_metric_data;
pub mod part_03_basic_input_routines;
pub mod part_04_basic_scanning_routines;
pub mod part_05_scanning_property_names;
pub mod part_06_scanning_numeric_data;
pub mod part_07_storing_the_property_values;
pub mod part_08_the_input_phase;
pub mod part_09_the_checking_and_massaging_phase;
pub mod part_10_the_output_phase;
pub mod part_11_the_main_program;
pub mod part_12_system_dependent_changes;
pub mod part_13_index;
include!("args.rs");

fn main() {
    let [pl, tfm] = arguments("pltotf FILE.pl FILE.tfm");
    let mut pltotf = Pltotf::new();
    pltotf.pl_file.bind(pl);
    pltotf.tfm_file.bind(tfm);
    run(&mut pltotf, Pltotf::main_program, Pltotf::entry);
}
