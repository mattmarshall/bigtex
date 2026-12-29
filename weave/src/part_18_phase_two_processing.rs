//! Part 18: Phase two processing
//!
//! # §218
//!
//! We have assembled enough pieces of the puzzle in order to be ready to specify
//! the processing in `WEAVE`’s main pass over the source file. Phase two
//! is analogous to phase one, except that more work is involved because we must
//! actually output the TeX material instead of merely looking at the
//! `WEB` specifications.
//!
//! # §219
//!
//! The output file will contain the control sequence `\Y` between non-null
//! sections of a module, e.g., between the TeX and definition parts if both
//! are nonempty. This puts a little white space between the parts when they are
//! printed. However, we don’t want `\Y` to occur between two definitions
//! within a single module. The variables `out_line` or `out_ptr` will
//! change if a section is non-null, so the following macros ‘`save_position`’
//! and ‘`emit_space_if_needed`’ are able to handle the situation:
//!
//! # §221
//!
//! Modules beginning with the `WEB` control sequence ‘`@`’ start in the
//! output with the TeX control sequence ‘`\M`’, followed by the module
//! number. Similarly, ‘`@*`’ modules lead to the control sequence ‘`\N`’.
//! If this is a changed module, we put `*` just before the module number.
//!
//! # §222
//!
//! In the TeX part of a module, we simply copy the source text, except that
//! index entries are not copied and Pascal text within `|…|` is translated.
//!
//! # §225
//!
//! When we get to the following code we have `next_control>=format`, and
//! the token memory is in its initial empty state.
//!
//! # §229
//!
//! Finally, when the TeX and definition parts have been treated, we have
//! `next_control>=begin_Pascal`. We will make the global variable `this_module`
//! point to the current module name, if it has a name.
//!
//! # §233
//!
//! Cross references relating to a named module are given after the module ends.
//!
//! # §234
//!
//! To rearrange the order of the linked list of cross references, we need
//! four more variables that point to cross reference entries.  We’ll end up
//! with a list pointed to by `cur_xref`.
//!
//! # §235
//!
//! We want to rearrange the cross reference list so that all the entries with
//! `def_flag` come first, in ascending order; then come all the other
//! entries, in ascending order.  There may be no entries in either one or both
//! of these categories.
//!
//! # §237
//!
//! The following code distinguishes three cases, according as the number
//! of cross references is one, two, or more than two. Variable `q` points
//! to the first cross reference, and the last link is a zero.
use super::*;
impl Weave {
    /// Finishes a definition or a Pascal part.
    ///
    /// The `finish_Pascal` procedure outputs the translation of the current
    /// scraps, preceded by the control sequence ‘`\P`’ and followed by the
    /// control sequence ‘`\par`’. It also restores the token and scrap
    /// memories to their initial empty state.
    ///
    /// A `force` token is appended to the current scraps before translation
    /// takes place, so that the translation will normally end with `\6` or
    /// `\7` (the TeX macros for `force` and `big_force`). This `\6` or
    /// `\7` is replaced by the concluding `\par` or by `\Y\par`.
    ///
    /// §226
    pub fn finish_pascal(&mut self) {
        let mut p: i32 = 0;
        if self.out_ptr == LINE_LENGTH {
            self.break_out();
        }
        self.out_ptr += 1;
        self.out_buf[self.out_ptr as usize] = 92;
        if self.out_ptr == LINE_LENGTH {
            self.break_out();
        }
        self.out_ptr += 1;
        self.out_buf[self.out_ptr as usize] = 80;
        if self.tok_ptr + 2 > MAX_TOKS {
            self.term_out.write_ln();
            self.term_out.write_text(b"! Sorry, ");
            self.term_out.write_text(b"token");
            self.term_out.write_text(b" capacity exceeded");
            self.error();
            self.history = FATAL_MESSAGE;
            self.jump_out();
        }
        self.tok_mem[self.tok_ptr as usize] = FORCE as u16;
        self.tok_ptr += 1;
        self.app_comment();
        p = self.translate();
        self.tok_mem[self.tok_ptr as usize] = (p + 40960) as u16;
        self.tok_ptr += 1;
        self.make_output();
        if self.out_ptr > 1 {
            if self.out_buf[(self.out_ptr - 1) as usize] as i32 == 92 {
                if self.out_buf[self.out_ptr as usize] as i32 == 54 {
                    self.out_ptr -= 2;
                } else if self.out_buf[self.out_ptr as usize] as i32 == 55 {
                    self.out_buf[self.out_ptr as usize] = 89;
                }
            }
        }
        if self.out_ptr == LINE_LENGTH {
            self.break_out();
        }
        self.out_ptr += 1;
        self.out_buf[self.out_ptr as usize] = 92;
        if self.out_ptr == LINE_LENGTH {
            self.break_out();
        }
        self.out_ptr += 1;
        self.out_buf[self.out_ptr as usize] = 112;
        if self.out_ptr == LINE_LENGTH {
            self.break_out();
        }
        self.out_ptr += 1;
        self.out_buf[self.out_ptr as usize] = 97;
        if self.out_ptr == LINE_LENGTH {
            self.break_out();
        }
        self.out_ptr += 1;
        self.out_buf[self.out_ptr as usize] = 114;
        self.finish_line();
        self.tok_ptr = 1;
        self.text_ptr = 1;
        self.scrap_ptr = 0;
    }
    /// Outputs module cross-references.
    ///
    /// The `footnote` procedure gives cross reference information about
    /// multiply defined module names (if the `flag` parameter is `def_flag`), or about
    /// the uses of a module name (if the `flag` parameter is zero). It assumes that
    /// `cur_xref` points to the first cross-reference entry of interest, and it
    /// leaves `cur_xref` pointing to the first element not printed.  Typical outputs:
    /// ‘`\A101.`’; ‘`\Us370\ET1009.`’; ‘`\As8, 27\*, 51\ETs64.`’.
    ///
    /// §236
    pub fn footnote(&mut self, mut flag: i32) {
        let mut q: i32 = 0;
        if self.num(self.cur_xref) <= flag {
            return;
        }
        self.finish_line();
        if self.out_ptr == LINE_LENGTH {
            self.break_out();
        }
        self.out_ptr += 1;
        self.out_buf[self.out_ptr as usize] = 92;
        if flag == 0 {
            if self.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.out_ptr += 1;
            self.out_buf[self.out_ptr as usize] = 85;
        } else {
            if self.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.out_ptr += 1;
            self.out_buf[self.out_ptr as usize] = 65;
        };
        q = self.cur_xref;
        if self.num(self.xlink(q)) > flag {
            if self.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.out_ptr += 1;
            self.out_buf[self.out_ptr as usize] = 115;
        }
        'l30: loop {
            self.out_mod(self.num(self.cur_xref) - flag);
            self.cur_xref = self.xlink(self.cur_xref);
            if self.num(self.cur_xref) <= flag {
                break 'l30;
            }
            if self.num(self.xlink(self.cur_xref)) > flag {
                if self.out_ptr == LINE_LENGTH {
                    self.break_out();
                }
                self.out_ptr += 1;
                self.out_buf[self.out_ptr as usize] = 44;
                if self.out_ptr == LINE_LENGTH {
                    self.break_out();
                }
                self.out_ptr += 1;
                self.out_buf[self.out_ptr as usize] = 32;
            } else {
                if self.out_ptr == LINE_LENGTH {
                    self.break_out();
                }
                self.out_ptr += 1;
                self.out_buf[self.out_ptr as usize] = 92;
                if self.out_ptr == LINE_LENGTH {
                    self.break_out();
                }
                self.out_ptr += 1;
                self.out_buf[self.out_ptr as usize] = 69;
                if self.out_ptr == LINE_LENGTH {
                    self.break_out();
                }
                self.out_ptr += 1;
                self.out_buf[self.out_ptr as usize] = 84;
                if self.cur_xref != self.xlink(q) {
                    if self.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.out_ptr += 1;
                    self.out_buf[self.out_ptr as usize] = 115;
                }
            };
        };
        if self.out_ptr == LINE_LENGTH {
            self.break_out();
        }
        self.out_ptr += 1;
        self.out_buf[self.out_ptr as usize] = 46;
    }
}
