//! Phase three: the index.
//!
//! Methods of [`Weave`]:
//!
//! - [`unbucket`](crate::Weave::unbucket): Empties buckets having depth `d`.
//! - [`mod_print`](crate::Weave::mod_print): Print all module names in subtree `p`.
//!
//! # Phase three processing
//!
//! Part 19 of the book, §239 to §257.
//!
//! ## §239
//!
//! We are nearly finished! `WEAVE`’s only remaining task is to write out the
//! index, after sorting the identifiers and index entries.
//!
//! ## §240
//!
//! Just before the index comes a list of all the changed modules, including
//! the index module itself.
//!
//! ## §242
//!
//! A left-to-right radix sorting method is used, since this makes it easy to
//! adjust the collating sequence and since the running time will be at worst
//! proportional to the total length of all entries in the index. We put the
//! identifiers into 230 different lists based on their first characters.
//! (Uppercase letters are put into the same list as the corresponding lowercase
//! letters, since we want to have ‘`t<TeX<to`’.) The
//! list for character `c` begins at location `bucket[c]` and continues through
//! the [`blink`] array.
//!
//! ## §243
//!
//! To begin the sorting, we go through all the hash lists and put each entry
//! having a nonempty cross-reference list into the proper bucket.
//!
//! ## §244
//!
//! During the sorting phase we shall use the [`cat`] and [`trans`] arrays from
//! `WEAVE`’s parsing algorithm and rename them `depth` and `head`. They now
//! represent a stack of identifier lists for all the index entries that have
//! not yet been output. The variable `sort_ptr` tells how many such lists are
//! present; the lists are output in reverse order (first `sort_ptr`, then
//! `sort_ptr-1`, etc.). The `j`th list starts at `head[j]`, and if the first
//! `k` characters of all entries on this list are known to be equal we have
//! `depth[j]=k`.
//!
//! ## §246
//!
//! The desired alphabetic order is specified by the [`collate`] array; namely,
//! `collate[0]<collate[1]<<collate[229]`.
//!
//! ## §248
//!
//! We use the order `null< <other characters<_< A=a<⋯<Z=z<0<⋯<9.`
//!
//! ## §254
//!
//! Section numbers that are to be underlined are enclosed in
//! ‘`\[``…``]`’.
//!
//! ## §255
//!
//! List inversion is best thought of as popping elements off one stack and
//! pushing them onto another. In this case [`cur_xref`] will be the head of
//! the stack that we push things onto.
//!
//! [`blink`]: field@crate::phases::three::PhaseThree::blink
//! [`cat`]: field@crate::parser::productions::Scraps::cat
//! [`collate`]: field@crate::phases::three::PhaseThree::collate
//! [`cur_xref`]: field@crate::phases::one::PhaseOne::cur_xref
//! [`trans`]: field@crate::parser::productions::Scraps::trans

use crate::Weave;
use crate::config::{FATAL_MESSAGE, LINE_LENGTH, MAX_SCRAPS};
use crate::errors::jump_out;
use crate::names::{NamePointer, TextPointer};
use crate::output::tokens::OUTER;
use crate::parser::productions::MOD_FLAG;
use crate::parser::scraps::Exit;
use pascal_rt::boxed;

/// `∞` (approximately).
///
/// §249
pub const INFINITY: i32 = 255;

/// Phase three: the index.
pub struct PhaseThree {
    /// Runs through the modules.
    ///
    /// §240
    pub k_module: i32,
    /// §242
    pub bucket: Box<[u16]>,
    /// Successor of [`cur_name`] when sorting.
    ///
    /// §242
    ///
    /// [`cur_name`]: field@crate::names::reserved::Reserved::cur_name
    pub next_name: NamePointer,
    /// Index into [`bucket`].
    ///
    /// §242
    ///
    /// [`bucket`]: field@crate::phases::three::PhaseThree::bucket
    pub c: i32,
    /// Index into [`hash`].
    ///
    /// §242
    ///
    /// [`hash`]: field@crate::names::identifiers::Identifiers::hash
    pub h: i32,
    /// Links in the buckets.
    ///
    /// §242
    pub blink: Box<[u16]>,
    /// Depth of current buckets.
    ///
    /// §244
    pub cur_depth: i32,
    /// Index into [`byte_mem`].
    ///
    /// §244
    ///
    /// [`byte_mem`]: field@crate::names::Names::byte_mem
    pub cur_byte: i32,
    /// Row of [`byte_mem`].
    ///
    /// §244
    ///
    /// [`byte_mem`]: field@crate::names::Names::byte_mem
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

impl Default for PhaseThree {
    fn default() -> Self {
        PhaseThree {
            k_module: 0,
            bucket: boxed(256),
            next_name: NamePointer(0),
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
}

/// # Phase three: the index
///
/// See [`phases::three`](crate::phases::three).
impl Weave {
    /// Empties buckets having depth `d`.
    ///
    /// Procedure `unbucket` goes through the buckets and adds nonempty lists
    /// to the stack, using the collating sequence specified in the [`collate`] array.
    /// The parameter to `unbucket` tells the current depth in the buckets.
    /// Any two sequences that agree in their first 255 character positions are
    /// regarded as identical.
    ///
    /// §249
    ///
    /// [`collate`]: field@crate::phases::three::PhaseThree::collate
    pub fn unbucket(&mut self, mut d: i32) -> Result<(), Exit> {
        let mut c: i32 = 0;
        for i0 in (0..=229).rev() {
            c = i0;
            if NamePointer(
                self
                    .phase_three
                    .bucket[self.phase_three.collate[c as usize] as i32 as usize] as i32,
            ) > 0
            {
                if self.scraps.scrap_ptr > MAX_SCRAPS {
                    self.files.term_out.write_ln();
                    self.files.term_out.write_text(b"! Sorry, ");
                    self.files.term_out.write_text(b"sorting");
                    self.files.term_out.write_text(b" capacity exceeded");
                    self.error();
                    self.errors.history = FATAL_MESSAGE;
                    jump_out()?;
                }
                self.scraps.scrap_ptr += 1;
                if c == 0 {
                    self.scraps.cat[self.scraps.scrap_ptr as usize] = INFINITY as u8;
                } else {
                    self.scraps.cat[self.scraps.scrap_ptr as usize] = d as u8;
                };
                self.scraps.trans[self.scraps.scrap_ptr as usize] = NamePointer(
                        self
                            .phase_three
                            .bucket[self.phase_three.collate[c as usize] as i32 as usize]
                            as i32,
                    )
                    .0 as u16;
                self
                    .phase_three
                    .bucket[self.phase_three.collate[c as usize] as i32 as usize] = 0;
            }
        }
        Ok(())
    }

    /// Print all module names in subtree `p`.
    ///
    /// The following recursive procedure walks through the tree of module names and
    /// prints them.
    ///
    /// §256
    pub fn mod_print(&mut self, mut p: NamePointer) -> Result<(), Exit> {
        if p > 0 {
            self.mod_print(NamePointer(self.names.link[p.index()] as i32))?;
            if self.output.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.output.out_ptr += 1;
            self.output.out_buf[self.output.out_ptr as usize] = 92;
            if self.output.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.output.out_ptr += 1;
            self.output.out_buf[self.output.out_ptr as usize] = 58;
            self.names.tok_ptr = 1;
            self.names.text_ptr = TextPointer(1);
            self.scraps.scrap_ptr = 0;
            self.stacks.stack_ptr = 0;
            self.stacks.set_cur_mode(OUTER);
            self.names.tok_mem[self.names.tok_ptr as usize] = (p + MOD_FLAG).0 as u16;
            self.names.tok_ptr += 1;
            self.make_output()?;
            self.footnote(0);
            self.finish_line();
            self.mod_print(NamePointer(self.names.ilk[p.index()] as i32))?;
        }
        Ok(())
    }
}
