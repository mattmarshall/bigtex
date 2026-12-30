//! Phase two: the text.
//!
//! Methods of [`Weave`]:
//!
//! - [`finish_pascal`](crate::Weave::finish_pascal): Finishes a definition or a Pascal part.
//! - [`footnote`](crate::Weave::footnote): Outputs module cross-references.
//!
//! # Phase two processing
//!
//! Part 18 of the book, §218 to §238.
//!
//! ## §218
//!
//! We have assembled enough pieces of the puzzle in order to be ready to specify
//! the processing in `WEAVE`’s main pass over the source file. Phase two
//! is analogous to phase one, except that more work is involved because we must
//! actually output the TeX material instead of merely looking at the
//! `WEB` specifications.
//!
//! ## §219
//!
//! The output file will contain the control sequence `\Y` between non-null
//! sections of a module, e.g., between the TeX and definition parts if both
//! are nonempty. This puts a little white space between the parts when they are
//! printed. However, we don’t want `\Y` to occur between two definitions
//! within a single module. The variables [`out_line`] or [`out_ptr`] will
//! change if a section is non-null, so the following macros ‘`save_position`’
//! and ‘`emit_space_if_needed`’ are able to handle the situation:
//!
//! ## §221
//!
//! Modules beginning with the `WEB` control sequence ‘`@`’ start in the
//! output with the TeX control sequence ‘`\M`’, followed by the module
//! number. Similarly, ‘`@*`’ modules lead to the control sequence ‘`\N`’.
//! If this is a changed module, we put `*` just before the module number.
//!
//! ## §222
//!
//! In the TeX part of a module, we simply copy the source text, except that
//! index entries are not copied and Pascal text within `|…|` is translated.
//!
//! ## §225
//!
//! When we get to the following code we have `next_control>=format`, and
//! the token memory is in its initial empty state.
//!
//! ## §229
//!
//! Finally, when the TeX and definition parts have been treated, we have
//! `next_control>=begin_Pascal`. We will make the global variable [`this_module`]
//! point to the current module name, if it has a name.
//!
//! ## §233
//!
//! Cross references relating to a named module are given after the module ends.
//!
//! ## §234
//!
//! To rearrange the order of the linked list of cross references, we need
//! four more variables that point to cross reference entries.  We’ll end up
//! with a list pointed to by [`cur_xref`].
//!
//! ## §235
//!
//! We want to rearrange the cross reference list so that all the entries with
//! [`def_flag`] come first, in ascending order; then come all the other
//! entries, in ascending order.  There may be no entries in either one or both
//! of these categories.
//!
//! ## §237
//!
//! The following code distinguishes three cases, according as the number
//! of cross references is one, two, or more than two. Variable `q` points
//! to the first cross reference, and the last link is a zero.
//!
//! [`cur_xref`]: field@crate::phases::one::PhaseOne::cur_xref
//! [`def_flag`]: crate::names::DEF_FLAG
//! [`out_line`]: field@crate::output::Output::out_line
//! [`out_ptr`]: field@crate::output::Output::out_ptr
//! [`this_module`]: field@crate::phases::two::PhaseTwo::this_module

use crate::Weave;
use crate::config::{FATAL_MESSAGE, LINE_LENGTH, MAX_TOKS};
use crate::errors::jump_out;
use crate::names::{NamePointer, TextPointer, XrefNumber};
use crate::parser::FORCE;
use crate::parser::scraps::Exit;

/// Phase two: the text.
pub struct PhaseTwo {
    /// Former value of [`out_line`].
    ///
    /// §219
    ///
    /// [`out_line`]: field@crate::output::Output::out_line
    pub save_line: i32,
    /// Former value of [`out_ptr`].
    ///
    /// §219
    ///
    /// [`out_ptr`]: field@crate::output::Output::out_ptr
    pub save_place: i32,
    /// The current module name, or zero.
    ///
    /// §229
    pub this_module: NamePointer,
    /// Pointer variables for rearranging a list.
    ///
    /// §234
    pub next_xref: XrefNumber,
    /// Pointer variables for rearranging a list.
    ///
    /// §234
    pub this_xref: XrefNumber,
    /// Pointer variables for rearranging a list.
    ///
    /// §234
    pub first_xref: XrefNumber,
    /// Pointer variables for rearranging a list.
    ///
    /// §234
    pub mid_xref: XrefNumber,
}

impl Default for PhaseTwo {
    fn default() -> Self {
        PhaseTwo {
            save_line: 0,
            save_place: 0,
            this_module: NamePointer(0),
            next_xref: XrefNumber(0),
            this_xref: XrefNumber(0),
            first_xref: XrefNumber(0),
            mid_xref: XrefNumber(0),
        }
    }
}

/// # Phase two: the text
///
/// See [`phases::two`](crate::phases::two).
impl Weave {
    /// Finishes a definition or a Pascal part.
    ///
    /// The `finish_Pascal` procedure outputs the translation of the current
    /// scraps, preceded by the control sequence ‘`\P`’ and followed by the
    /// control sequence ‘`\par`’. It also restores the token and scrap
    /// memories to their initial empty state.
    ///
    /// A [`force`] token is appended to the current scraps before translation
    /// takes place, so that the translation will normally end with `\6` or
    /// `\7` (the TeX macros for [`force`] and [`big_force`]). This `\6` or
    /// `\7` is replaced by the concluding `\par` or by `\Y\par`.
    ///
    /// §226
    ///
    /// [`big_force`]: crate::parser::BIG_FORCE
    /// [`force`]: crate::parser::FORCE
    pub fn finish_pascal(&mut self) -> Result<(), Exit> {
        let mut p: TextPointer = TextPointer(0);
        if self.output.out_ptr == LINE_LENGTH {
            self.break_out();
        }
        self.output.out_ptr += 1;
        self.output.out_buf[self.output.out_ptr as usize] = 92;
        if self.output.out_ptr == LINE_LENGTH {
            self.break_out();
        }
        self.output.out_ptr += 1;
        self.output.out_buf[self.output.out_ptr as usize] = 80;
        if self.names.tok_ptr + 2 > MAX_TOKS {
            self.files.term_out.write_ln();
            self.files.term_out.write_text(b"! Sorry, ");
            self.files.term_out.write_text(b"token");
            self.files.term_out.write_text(b" capacity exceeded");
            self.error();
            self.errors.history = FATAL_MESSAGE;
            jump_out()?;
        }
        self.names.tok_mem[self.names.tok_ptr as usize] = FORCE as u16;
        self.names.tok_ptr += 1;
        self.names.app_comment(&mut self.scraps);
        p = self.translate()?;
        self.names.tok_mem[self.names.tok_ptr as usize] = (p + 40960).0 as u16;
        self.names.tok_ptr += 1;
        self.make_output()?;
        if self.output.out_ptr > 1 {
            if self.output.out_buf[(self.output.out_ptr - 1) as usize] as i32 == 92 {
                if self.output.out_buf[self.output.out_ptr as usize] as i32 == 54 {
                    self.output.out_ptr -= 2;
                } else if self.output.out_buf[self.output.out_ptr as usize] as i32 == 55
                {
                    self.output.out_buf[self.output.out_ptr as usize] = 89;
                }
            }
        }
        if self.output.out_ptr == LINE_LENGTH {
            self.break_out();
        }
        self.output.out_ptr += 1;
        self.output.out_buf[self.output.out_ptr as usize] = 92;
        if self.output.out_ptr == LINE_LENGTH {
            self.break_out();
        }
        self.output.out_ptr += 1;
        self.output.out_buf[self.output.out_ptr as usize] = 112;
        if self.output.out_ptr == LINE_LENGTH {
            self.break_out();
        }
        self.output.out_ptr += 1;
        self.output.out_buf[self.output.out_ptr as usize] = 97;
        if self.output.out_ptr == LINE_LENGTH {
            self.break_out();
        }
        self.output.out_ptr += 1;
        self.output.out_buf[self.output.out_ptr as usize] = 114;
        self.finish_line();
        self.names.tok_ptr = 1;
        self.names.text_ptr = TextPointer(1);
        self.scraps.scrap_ptr = 0;
        Ok(())
    }

    /// Outputs module cross-references.
    ///
    /// The `footnote` procedure gives cross reference information about
    /// multiply defined module names (if the `flag` parameter is [`def_flag`]), or about
    /// the uses of a module name (if the `flag` parameter is zero). It assumes that
    /// [`cur_xref`] points to the first cross-reference entry of interest, and it
    /// leaves [`cur_xref`] pointing to the first element not printed.  Typical outputs:
    /// ‘`\A101.`’; ‘`\Us370\ET1009.`’; ‘`\As8, 27\*, 51\ETs64.`’.
    ///
    /// §236
    ///
    /// [`cur_xref`]: field@crate::phases::one::PhaseOne::cur_xref
    /// [`def_flag`]: crate::names::DEF_FLAG
    pub fn footnote(&mut self, mut flag: i32) {
        let mut q: XrefNumber = XrefNumber(0);
        if self.names.num(self.phase_one.cur_xref) <= flag {
            return;
        }
        self.finish_line();
        if self.output.out_ptr == LINE_LENGTH {
            self.break_out();
        }
        self.output.out_ptr += 1;
        self.output.out_buf[self.output.out_ptr as usize] = 92;
        if flag == 0 {
            if self.output.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.output.out_ptr += 1;
            self.output.out_buf[self.output.out_ptr as usize] = 85;
        } else {
            if self.output.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.output.out_ptr += 1;
            self.output.out_buf[self.output.out_ptr as usize] = 65;
        };
        q = self.phase_one.cur_xref;
        if self.names.num(self.names.xlink(q)) > flag {
            if self.output.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.output.out_ptr += 1;
            self.output.out_buf[self.output.out_ptr as usize] = 115;
        }
        'l30: loop {
            self.out_mod(self.names.num(self.phase_one.cur_xref) - flag);
            self.phase_one.cur_xref = self.names.xlink(self.phase_one.cur_xref);
            if self.names.num(self.phase_one.cur_xref) <= flag {
                break 'l30;
            }
            if self.names.num(self.names.xlink(self.phase_one.cur_xref)) > flag {
                if self.output.out_ptr == LINE_LENGTH {
                    self.break_out();
                }
                self.output.out_ptr += 1;
                self.output.out_buf[self.output.out_ptr as usize] = 44;
                if self.output.out_ptr == LINE_LENGTH {
                    self.break_out();
                }
                self.output.out_ptr += 1;
                self.output.out_buf[self.output.out_ptr as usize] = 32;
            } else {
                if self.output.out_ptr == LINE_LENGTH {
                    self.break_out();
                }
                self.output.out_ptr += 1;
                self.output.out_buf[self.output.out_ptr as usize] = 92;
                if self.output.out_ptr == LINE_LENGTH {
                    self.break_out();
                }
                self.output.out_ptr += 1;
                self.output.out_buf[self.output.out_ptr as usize] = 69;
                if self.output.out_ptr == LINE_LENGTH {
                    self.break_out();
                }
                self.output.out_ptr += 1;
                self.output.out_buf[self.output.out_ptr as usize] = 84;
                if self.phase_one.cur_xref != self.names.xlink(q) {
                    if self.output.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.output.out_ptr += 1;
                    self.output.out_buf[self.output.out_ptr as usize] = 115;
                }
            };
        };
        if self.output.out_ptr == LINE_LENGTH {
            self.break_out();
        }
        self.output.out_ptr += 1;
        self.output.out_buf[self.output.out_ptr as usize] = 46;
    }
}
