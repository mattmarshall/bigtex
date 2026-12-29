//! Part 19: Phase three processing
//!
//! # §239
//!
//! We are nearly finished! `WEAVE`’s only remaining task is to write out the
//! index, after sorting the identifiers and index entries.
//!
//! # §240
//!
//! Just before the index comes a list of all the changed modules, including
//! the index module itself.
//!
//! # §242
//!
//! A left-to-right radix sorting method is used, since this makes it easy to
//! adjust the collating sequence and since the running time will be at worst
//! proportional to the total length of all entries in the index. We put the
//! identifiers into 230 different lists based on their first characters.
//! (Uppercase letters are put into the same list as the corresponding lowercase
//! letters, since we want to have ‘`t<TeX<to`’.) The
//! list for character `c` begins at location `bucket[c]` and continues through
//! the `blink` array.
//!
//! # §243
//!
//! To begin the sorting, we go through all the hash lists and put each entry
//! having a nonempty cross-reference list into the proper bucket.
//!
//! # §244
//!
//! During the sorting phase we shall use the `cat` and `trans` arrays from
//! `WEAVE`’s parsing algorithm and rename them `depth` and `head`. They now
//! represent a stack of identifier lists for all the index entries that have
//! not yet been output. The variable `sort_ptr` tells how many such lists are
//! present; the lists are output in reverse order (first `sort_ptr`, then
//! `sort_ptr-1`, etc.). The `j`th list starts at `head[j]`, and if the first
//! `k` characters of all entries on this list are known to be equal we have
//! `depth[j]=k`.
//!
//! # §246
//!
//! The desired alphabetic order is specified by the `collate` array; namely,
//! `collate[0]<collate[1]<<collate[229]`.
//!
//! # §248
//!
//! We use the order `null< <other characters<_< A=a<⋯<Z=z<0<⋯<9.`
//!
//! # §254
//!
//! Section numbers that are to be underlined are enclosed in
//! ‘`\[``…``]`’.
//!
//! # §255
//!
//! List inversion is best thought of as popping elements off one stack and
//! pushing them onto another. In this case `cur_xref` will be the head of
//! the stack that we push things onto.
use super::*;
/// `∞` (approximately).
///
/// §249
pub const INFINITY: i32 = 255;
impl Weave {
    /// Empties buckets having depth `d`.
    ///
    /// Procedure `unbucket` goes through the buckets and adds nonempty lists
    /// to the stack, using the collating sequence specified in the `collate` array.
    /// The parameter to `unbucket` tells the current depth in the buckets.
    /// Any two sequences that agree in their first 255 character positions are
    /// regarded as identical.
    ///
    /// §249
    pub fn unbucket(&mut self, mut d: i32) {
        let mut c: i32 = 0;
        for i0 in (0..=229).rev() {
            c = i0;
            if self.bucket[self.collate[c as usize] as i32 as usize] as i32 > 0 {
                if self.scrap_ptr > MAX_SCRAPS {
                    self.term_out.write_ln();
                    self.term_out.write_text(b"! Sorry, ");
                    self.term_out.write_text(b"sorting");
                    self.term_out.write_text(b" capacity exceeded");
                    self.error();
                    self.history = FATAL_MESSAGE;
                    self.jump_out();
                }
                self.scrap_ptr += 1;
                if c == 0 {
                    self.cat[self.scrap_ptr as usize] = INFINITY as u8;
                } else {
                    self.cat[self.scrap_ptr as usize] = d as u8;
                };
                self.trans[self.scrap_ptr as usize] = self
                    .bucket[self.collate[c as usize] as i32 as usize] as i32 as u16;
                self.bucket[self.collate[c as usize] as i32 as usize] = 0;
            }
        }
    }
    /// Print all module names in subtree `p`.
    ///
    /// The following recursive procedure walks through the tree of module names and
    /// prints them.
    ///
    /// §256
    pub fn mod_print(&mut self, mut p: i32) {
        if p > 0 {
            self.mod_print(self.link[p as usize] as i32);
            if self.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.out_ptr += 1;
            self.out_buf[self.out_ptr as usize] = 92;
            if self.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.out_ptr += 1;
            self.out_buf[self.out_ptr as usize] = 58;
            self.tok_ptr = 1;
            self.text_ptr = 1;
            self.scrap_ptr = 0;
            self.stack_ptr = 0;
            self.set_cur_mode(OUTER);
            self.tok_mem[self.tok_ptr as usize] = (p + MOD_FLAG) as u16;
            self.tok_ptr += 1;
            self.make_output();
            self.footnote(0);
            self.finish_line();
            self.mod_print(self.ilk[p as usize] as i32);
        }
    }
}
