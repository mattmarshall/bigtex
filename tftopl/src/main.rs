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
pub use part_02_font_metric_data::*;
pub use part_03_unpacked_representation::*;
pub use part_05_doing_it::*;
pub use part_06_checking_for_ligature_loops::*;
#[derive(Clone, Copy)]
pub struct LabelTable {
    pub cc: i32,
    pub rr: i32,
}
impl Zero for LabelTable {
    fn zero() -> Self {
        LabelTable { cc: 0, rr: 0 }
    }
}
pub struct Tftopl {
    pub output: TextFile,
    /// §6
    pub tfm_file: PascalFile<u8>,
    /// Subfile sizes.
    ///
    /// §8
    pub lf: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub lh: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub bc: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub ec: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub nw: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub nh: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub nd: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub ni: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub nl: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub nk: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub ne: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub np: i32,
    /// §16
    pub pl_file: TextFile,
    /// The input data all goes here.
    ///
    /// §19
    pub tfm: Box<[u8]>,
    /// Base addresses for the subfiles.
    ///
    /// §22
    pub char_base: i32,
    /// Base addresses for the subfiles.
    ///
    /// §22
    pub width_base: i32,
    /// Base addresses for the subfiles.
    ///
    /// §22
    pub height_base: i32,
    /// Base addresses for the subfiles.
    ///
    /// §22
    pub depth_base: i32,
    /// Base addresses for the subfiles.
    ///
    /// §22
    pub italic_base: i32,
    /// Base addresses for the subfiles.
    ///
    /// §22
    pub lig_kern_base: i32,
    /// Base addresses for the subfiles.
    ///
    /// §22
    pub kern_base: i32,
    /// Base addresses for the subfiles.
    ///
    /// §22
    pub exten_base: i32,
    /// Base addresses for the subfiles.
    ///
    /// §22
    pub param_base: i32,
    /// Is this font special?
    ///
    /// §25
    pub font_type: i32,
    /// Strings for output in the user’s external character set.
    ///
    /// §27
    pub ascii_04: Box<[u8]>,
    /// Strings for output in the user’s external character set.
    ///
    /// §27
    pub ascii_10: Box<[u8]>,
    /// Strings for output in the user’s external character set.
    ///
    /// §27
    pub ascii_14: Box<[u8]>,
    /// Handy string constants for `face` codes.
    ///
    /// §27
    pub mbl_string: Box<[u8]>,
    /// Handy string constants for `face` codes.
    ///
    /// §27
    pub ri_string: Box<[u8]>,
    /// Handy string constants for `face` codes.
    ///
    /// §27
    pub rce_string: Box<[u8]>,
    /// §29
    pub dig: Box<[u8]>,
    /// §32
    pub level: i32,
    /// The number of characters printed on the current line.
    ///
    /// §45
    pub chars_on_line: i32,
    /// Was the file free of errors?
    ///
    /// §45
    pub perfect: bool,
    /// An index to words of a subfile.
    ///
    /// §47
    pub i: i32,
    /// A random character.
    ///
    /// §47
    pub c: i32,
    /// Byte number in a word.
    ///
    /// §47
    pub d: i32,
    /// A random index.
    ///
    /// §47
    pub k: i32,
    /// A random two-byte value.
    ///
    /// §47
    pub r: i32,
    /// For when we need to enumerate a small set.
    ///
    /// §47
    pub count: i32,
    /// §63
    pub label_table: Box<[LabelTable]>,
    /// The largest entry in `label_table`.
    ///
    /// §63
    pub label_ptr: i32,
    /// Index into `label_table`.
    ///
    /// §63
    pub sort_ptr: i32,
    /// Boundary character, or 256 if none.
    ///
    /// §63
    pub boundary_char: i32,
    /// Beginning of boundary character program.
    ///
    /// §63
    pub bchar_label: i32,
    /// §65
    pub activity: Box<[u8]>,
    /// Indices into `activity`.
    ///
    /// §65
    pub ai: i32,
    /// Indices into `activity`.
    ///
    /// §65
    pub acti: i32,
    /// `256x+y+1` for `x≤257` and `y≤255`.
    ///
    /// §89
    pub hash: Box<[i32]>,
    /// §89
    pub class: Box<[u8]>,
    /// §89
    pub lig_z: Box<[u16]>,
    /// The number of nonzero entries in `hash`.
    ///
    /// §89
    pub hash_ptr: i32,
    /// List of those nonzero entries.
    ///
    /// §89
    pub hash_list: Box<[u16]>,
    /// Indices into the hash table.
    ///
    /// §89
    pub h: i32,
    /// Indices into the hash table.
    ///
    /// §89
    pub hh: i32,
    /// Problematic ligature pair.
    ///
    /// §89
    pub x_lig_cycle: i32,
    /// Problematic ligature pair.
    ///
    /// §89
    pub y_lig_cycle: i32,
}
impl Tftopl {
    pub fn new() -> Self {
        Tftopl {
            output: stdout(),
            tfm_file: zero(),
            lf: 0,
            lh: 0,
            bc: 0,
            ec: 0,
            nw: 0,
            nh: 0,
            nd: 0,
            ni: 0,
            nl: 0,
            nk: 0,
            ne: 0,
            np: 0,
            pl_file: zero(),
            tfm: boxed(31001),
            char_base: 0,
            width_base: 0,
            height_base: 0,
            depth_base: 0,
            italic_base: 0,
            lig_kern_base: 0,
            kern_base: 0,
            exten_base: 0,
            param_base: 0,
            font_type: 0,
            ascii_04: boxed(32),
            ascii_10: boxed(32),
            ascii_14: boxed(32),
            mbl_string: boxed(3),
            ri_string: boxed(3),
            rce_string: boxed(3),
            dig: boxed(12),
            level: 0,
            chars_on_line: 0,
            perfect: false,
            i: 0,
            c: 0,
            d: 0,
            k: 0,
            r: 0,
            count: 0,
            label_table: boxed(259),
            label_ptr: 0,
            sort_ptr: 0,
            boundary_char: 0,
            bchar_label: 0,
            activity: boxed(5001),
            ai: 0,
            acti: 0,
            hash: boxed(5004),
            class: boxed(5004),
            lig_z: boxed(5004),
            hash_ptr: 0,
            hash_list: boxed(5004),
            h: 0,
            hh: 0,
            x_lig_cycle: 0,
            y_lig_cycle: 0,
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
pub mod part_02_font_metric_data;
pub mod part_03_unpacked_representation;
pub mod part_04_basic_output_subroutines;
pub mod part_05_doing_it;
pub mod part_06_checking_for_ligature_loops;
pub mod part_07_the_main_program;
pub mod part_08_system_dependent_changes;
pub mod part_09_index;
include!("args.rs");

fn main() {
    let [tfm, pl] = arguments("tftopl FILE.tfm FILE.pl");
    let mut tftopl = Tftopl::new();
    tftopl.tfm_file.bind(tfm);
    tftopl.pl_file.bind(pl);
    run(&mut tftopl, Tftopl::main_program, Tftopl::entry);
}
