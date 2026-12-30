//! The main program and its three phases.
//!
//! Methods of [`Weave`]:
//!
//! - [`phase_i`](crate::Weave::phase_i): Let’s put it all together now.
//! - [`phase_ii`](crate::Weave::phase_ii)
//! - [`main_program`](crate::Weave::main_program)
//!
//! # Debugging
//!
//! Part 20 of the book, §258 to §260.
//!
//! ## §258
//!
//! The Pascal debugger with which `WEAVE` was developed allows breakpoints
//! to be set, and variables can be read and changed, but procedures cannot be
//! executed. Therefore a ‘`debug_help`’ procedure has been inserted in the main
//! loops of each phase of the program; when `ddt` and `dd` are set to appropriate
//! values, symbolic printouts of various tables will appear.
//!
//! The idea is to set a breakpoint inside the `debug_help` routine, at the
//! place of ‘`breakpoint:`’ below.  Then when
//! `debug_help` is to be activated, set `trouble_shooting` equal to `true`.
//! The `debug_help` routine will prompt you for values of `ddt` and `dd`,
//! discontinuing this when `ddt<=0`; thus you type `2n+1` integers, ending
//! with zero or a negative number. Then control either passes to the
//! breakpoint, allowing you to look at and/or change variables (if you typed
//! zero), or to exit the routine (if you typed a negative value).
//!
//! Another global variable, `debug_cycle`, can be used to skip silently
//! past calls on `debug_help`. If you set `debug_cycle>1`, the program stops
//! only every `debug_cycle` times `debug_help` is called; however,
//! any error stop will set `debug_cycle` to zero.
//!
//! ## §259
//!
//! The debugging routine needs to read from the user’s terminal.
//!
//! # The main program
//!
//! Part 21 of the book, §261 to §263.
//!
//! ## §263
//!
//! Some implementations may wish to pass the [`history`] value to the
//! operating system so that it can be used to govern whether or not other
//! programs are started. Here we simply report the history to the user.
//!
//! # System-dependent changes
//!
//! Part 22 of the book, §264 to §264.
//!
//! ## §264
//!
//! This module should be replaced, if necessary, by changes to the program
//! that are necessary to make `WEAVE` work at a particular installation.
//! It is usually best to design your change file so that all changes to
//! previous modules preserve the module numbering; then everybody’s version
//! will be consistent with the printed program. More extensive changes,
//! which introduce new modules, can be inserted here; then only the index
//! itself will get a new module number.
//!
//! # Index
//!
//! Part 23 of the book, §265.
//!
//! ## §265
//!
//! If you have read and understood the code for Phase III above, you know what
//! is in this index and how it got here. All modules in which an identifier is
//! used are listed with that identifier, except that reserved words are
//! indexed only when they appear in format definitions, and the appearances
//! of identifiers in module names are not indexed. Underlined entries
//! correspond to where the identifier was declared. Error messages, control
//! sequences put into the output, and a few
//! other things like “recursion” are indexed here too.
//!
//! [`history`]: field@crate::errors::ErrorState::history

use crate::Weave;
use crate::config::{
    ERROR_MESSAGE, FATAL_MESSAGE, HARMLESS_MESSAGE, HASH_SIZE, LINE_LENGTH, MAX_MODULES, SPOTLESS,
};
use crate::chars::EQUIVALENCE_SIGN;
use crate::errors::jump_out;
use crate::names::*;
use crate::input::*;
use crate::input::lexer::IDENTIFIER;
use crate::phases::one::NextControl;
use crate::phases::three::INFINITY;
use crate::output::tokens::OUTER;
use crate::parser::{BACKUP, FORCE, INTRO, MATH, MATH_REL, MOD_SCRAP, SEMI};
use crate::parser::productions::{ID_FLAG, MOD_FLAG};
use crate::parser::scraps::Exit;

pub mod one;
pub mod two;
pub mod three;

/// # The main program and its three phases
///
/// See [`phases`](crate::phases).
impl Weave {
    /// Let’s put it all together now: `WEAVE` starts and ends here.
    ///
    /// The main procedure has been split into three sub-procedures in order to
    /// keep certain Pascal compilers from overflowing their capacity.
    ///
    /// §261
    pub fn phase_i(&mut self) -> Result<(), Exit> {
        self.errors.phase_one = true;
        self.errors.phase_three = false;
        self.reset_input();
        self.names.module_count = 0;
        self.names.changed_module[0] = false;
        self.skip_limbo();
        self.names.change_exists = false;
        while !self.input.input_has_ended {
            self.names.module_count += 1;
            if self.names.module_count == MAX_MODULES {
                self.files.term_out.write_ln();
                self.files.term_out.write_text(b"! Sorry, ");
                self.files.term_out.write_text(b"section number");
                self.files.term_out.write_text(b" capacity exceeded");
                self.error();
                self.errors.history = FATAL_MESSAGE;
                jump_out()?;
            }
            self.names.changed_module[self.names.module_count as usize] = self
                .input
                .changing;
            if self.files.buffer[(self.input.loc - 1) as usize] as i32 == 42 {
                self.files.term_out.write_char(b'*');
                self.files.term_out.write_int(self.names.module_count, 1);
                self.files.term_out.flush();
            }
            loop {
                self.phase_one.next_control = NextControl(self.skip_tex());
                match self.phase_one.next_control {
                    UNDERLINE => {
                        self.names.xref_switch = DEF_FLAG;
                    }
                    NO_UNDERLINE => {
                        self.names.xref_switch = 0;
                    }
                    NextControl(124) => {
                        self.pascal_xref()?;
                    }
                    XREF_ROMAN | XREF_WILDCARD | XREF_TYPEWRITER | MODULE_NAME => {
                        self.input.loc -= 2;
                        self.phase_one.next_control = self.get_next()?;
                        if self.phase_one.next_control != MODULE_NAME {
                            let t0 = self
                                .id_lookup(self.phase_one.next_control.0 - IDENTIFIER.0)?;
                            self.new_xref(t0)?;
                        }
                    }
                    _ => {}
                };
                if self.phase_one.next_control >= FORMAT {
                    break;
                }
            };
            while self.phase_one.next_control <= DEFINITION {
                self.names.xref_switch = DEF_FLAG;
                if self.phase_one.next_control == DEFINITION {
                    self.phase_one.next_control = self.get_next()?;
                } else {
                    self.phase_one.next_control = self.get_next()?;
                    if self.phase_one.next_control == IDENTIFIER {
                        self.phase_one.lhs = self.id_lookup(NORMAL)?;
                        self.names.ilk[self.phase_one.lhs.index()] = NORMAL as u16;
                        self.new_xref(self.phase_one.lhs)?;
                        self.phase_one.next_control = self.get_next()?;
                        if self.phase_one.next_control == EQUIVALENCE_SIGN {
                            self.phase_one.next_control = self.get_next()?;
                            if self.phase_one.next_control == IDENTIFIER {
                                self.phase_one.rhs = self.id_lookup(NORMAL)?;
                                self.names.ilk[self.phase_one.lhs.index()] = self
                                    .names
                                    .ilk[self.phase_one.rhs.index()] as i32 as u16;
                                self.names.ilk[self.phase_one.rhs.index()] = NORMAL as u16;
                                self.new_xref(self.phase_one.rhs)?;
                                self.names.ilk[self.phase_one.rhs.index()] = self
                                    .names
                                    .ilk[self.phase_one.lhs.index()] as i32 as u16;
                                self.phase_one.next_control = self.get_next()?;
                            }
                        }
                    }
                };
                self.outer_xref()?;
            }
            if self.phase_one.next_control <= MODULE_NAME {
                if self.phase_one.next_control == BEGIN_PASCAL {
                    self.names.mod_xref_switch = 0;
                } else {
                    self.names.mod_xref_switch = DEF_FLAG;
                };
                loop {
                    if self.phase_one.next_control == MODULE_NAME {
                        self.new_mod_xref(self.lexer.cur_module)?;
                    }
                    self.phase_one.next_control = self.get_next()?;
                    self.outer_xref()?;
                    if self.phase_one.next_control > MODULE_NAME {
                        break;
                    }
                };
            }
            if self.names.changed_module[self.names.module_count as usize] {
                self.names.change_exists = true;
            }
        }
        self.names.changed_module[self.names.module_count as usize] = self
            .names
            .change_exists;
        self.errors.phase_one = false;
        self.mod_check(self.names.root());
        Ok(())
    }

    /// §261
    pub fn phase_ii(&mut self) -> Result<(), Exit> {
        self.reset_input();
        self.files.term_out.write_ln();
        self.files.term_out.write_text(b"Writing the output file...");
        self.names.module_count = 0;
        self.copy_limbo();
        self.finish_line();
        self.output.flush_buffer(0, false, false, &mut self.chars, &mut self.files);
        while !self.input.input_has_ended {
            self.names.module_count += 1;
            if self.output.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.output.out_ptr += 1;
            self.output.out_buf[self.output.out_ptr as usize] = 92;
            if self.files.buffer[(self.input.loc - 1) as usize] as i32 != 42 {
                if self.output.out_ptr == LINE_LENGTH {
                    self.break_out();
                }
                self.output.out_ptr += 1;
                self.output.out_buf[self.output.out_ptr as usize] = 77;
            } else {
                if self.output.out_ptr == LINE_LENGTH {
                    self.break_out();
                }
                self.output.out_ptr += 1;
                self.output.out_buf[self.output.out_ptr as usize] = 78;
                self.files.term_out.write_char(b'*');
                self.files.term_out.write_int(self.names.module_count, 1);
                self.files.term_out.flush();
            };
            self.out_mod(self.names.module_count);
            if self.output.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.output.out_ptr += 1;
            self.output.out_buf[self.output.out_ptr as usize] = 46;
            if self.output.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.output.out_ptr += 1;
            self.output.out_buf[self.output.out_ptr as usize] = 32;
            self.phase_two.save_line = self.output.out_line;
            self.phase_two.save_place = self.output.out_ptr;
            loop {
                self.phase_one.next_control = NextControl(self.copy_tex());
                match self.phase_one.next_control {
                    NextControl(124) => {
                        self.stacks.stack_ptr = 0;
                        self.stacks.set_cur_mode(OUTER);
                        self.output_pascal()?;
                    }
                    NextControl(64) => {
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 64;
                    }
                    OCTAL => {
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 92;
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 79;
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 123;
                        while self.files.buffer[self.input.loc as usize] as i32 >= 48
                            && self.files.buffer[self.input.loc as usize] as i32 <= 55
                        {
                            if self.output.out_ptr == LINE_LENGTH {
                                self.break_out();
                            }
                            self.output.out_ptr += 1;
                            self.output.out_buf[self.output.out_ptr as usize] = self
                                .files
                                .buffer[self.input.loc as usize] as i32 as u8;
                            self.input.loc += 1;
                        }
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 125;
                    }
                    HEX => {
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 92;
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 72;
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 123;
                        while self.files.buffer[self.input.loc as usize] as i32 >= 48
                            && self.files.buffer[self.input.loc as usize] as i32 <= 57
                            || self.files.buffer[self.input.loc as usize] as i32 >= 65
                                && self.files.buffer[self.input.loc as usize] as i32 <= 70
                        {
                            if self.output.out_ptr == LINE_LENGTH {
                                self.break_out();
                            }
                            self.output.out_ptr += 1;
                            self.output.out_buf[self.output.out_ptr as usize] = self
                                .files
                                .buffer[self.input.loc as usize] as i32 as u8;
                            self.input.loc += 1;
                        }
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 125;
                    }
                    TEX_STRING
                    | XREF_ROMAN
                    | XREF_WILDCARD
                    | XREF_TYPEWRITER
                    | MODULE_NAME => {
                        self.input.loc -= 2;
                        self.phase_one.next_control = self.get_next()?;
                        if self.phase_one.next_control == TEX_STRING {
                            if !self.errors.phase_one {
                                self.files.term_out.write_ln();
                                self.files
                                    .term_out
                                    .write_text(b"! TeX string should be in Pascal text only");
                                self.error();
                            }
                        }
                    }
                    BEGIN_COMMENT
                    | END_COMMENT
                    | CHECK_SUM
                    | THIN_SPACE
                    | MATH_BREAK
                    | LINE_BREAK
                    | BIG_LINE_BREAK
                    | NO_LINE_BREAK
                    | JOIN
                    | PSEUDO_SEMI => {
                        if !self.errors.phase_one {
                            self.files.term_out.write_ln();
                            self.files
                                .term_out
                                .write_text(b"! You can't do that in TeX text");
                            self.error();
                        }
                    }
                    _ => {}
                };
                if self.phase_one.next_control >= FORMAT {
                    break;
                }
            };
            if self.phase_one.next_control <= DEFINITION {
                if self.phase_two.save_line != self.output.out_line
                    || self.phase_two.save_place != self.output.out_ptr
                {
                    if self.output.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.output.out_ptr += 1;
                    self.output.out_buf[self.output.out_ptr as usize] = 92;
                    if self.output.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.output.out_ptr += 1;
                    self.output.out_buf[self.output.out_ptr as usize] = 89;
                }
                self.phase_two.save_line = self.output.out_line;
                self.phase_two.save_place = self.output.out_ptr;
            }
            while self.phase_one.next_control <= DEFINITION {
                self.stacks.stack_ptr = 0;
                self.stacks.set_cur_mode(OUTER);
                if self.phase_one.next_control == DEFINITION {
                    self.names.tok_mem[self.names.tok_ptr as usize] = 92;
                    self.names.tok_ptr += 1;
                    self.names.tok_mem[self.names.tok_ptr as usize] = 68;
                    self.names.tok_ptr += 1;
                    self.scraps.scrap_ptr += 1;
                    self.scraps.cat[self.scraps.scrap_ptr as usize] = INTRO as u8;
                    self.scraps.trans[self.scraps.scrap_ptr as usize] = self
                        .names
                        .text_ptr
                        .0 as u16;
                    self.names.text_ptr += 1;
                    self.names.tok_start[self.names.text_ptr.index()] = self
                        .names
                        .tok_ptr as u16;
                    self.phase_one.next_control = self.get_next()?;
                    if self.phase_one.next_control != IDENTIFIER {
                        if !self.errors.phase_one {
                            self.files.term_out.write_ln();
                            self.files
                                .term_out
                                .write_text(b"! Improper macro definition");
                            self.error();
                        }
                    } else {
                        self.names.tok_mem[self.names.tok_ptr as usize] = (ID_FLAG
                            + self.id_lookup(NORMAL)?)
                            .0 as u16;
                        self.names.tok_ptr += 1;
                        self.scraps.scrap_ptr += 1;
                        self.scraps.cat[self.scraps.scrap_ptr as usize] = MATH as u8;
                        self.scraps.trans[self.scraps.scrap_ptr as usize] = self
                            .names
                            .text_ptr
                            .0 as u16;
                        self.names.text_ptr += 1;
                        self.names.tok_start[self.names.text_ptr.index()] = self
                            .names
                            .tok_ptr as u16;
                    };
                    self.phase_one.next_control = self.get_next()?;
                } else {
                    self.names.tok_mem[self.names.tok_ptr as usize] = 92;
                    self.names.tok_ptr += 1;
                    self.names.tok_mem[self.names.tok_ptr as usize] = 70;
                    self.names.tok_ptr += 1;
                    self.scraps.scrap_ptr += 1;
                    self.scraps.cat[self.scraps.scrap_ptr as usize] = INTRO as u8;
                    self.scraps.trans[self.scraps.scrap_ptr as usize] = self
                        .names
                        .text_ptr
                        .0 as u16;
                    self.names.text_ptr += 1;
                    self.names.tok_start[self.names.text_ptr.index()] = self
                        .names
                        .tok_ptr as u16;
                    self.phase_one.next_control = self.get_next()?;
                    if self.phase_one.next_control == IDENTIFIER {
                        self.names.tok_mem[self.names.tok_ptr as usize] = (ID_FLAG
                            + self.id_lookup(NORMAL)?)
                            .0 as u16;
                        self.names.tok_ptr += 1;
                        self.scraps.scrap_ptr += 1;
                        self.scraps.cat[self.scraps.scrap_ptr as usize] = MATH as u8;
                        self.scraps.trans[self.scraps.scrap_ptr as usize] = self
                            .names
                            .text_ptr
                            .0 as u16;
                        self.names.text_ptr += 1;
                        self.names.tok_start[self.names.text_ptr.index()] = self
                            .names
                            .tok_ptr as u16;
                        self.phase_one.next_control = self.get_next()?;
                        if self.phase_one.next_control == EQUIVALENCE_SIGN {
                            self.names.tok_mem[self.names.tok_ptr as usize] = 92;
                            self.names.tok_ptr += 1;
                            self.names.tok_mem[self.names.tok_ptr as usize] = 83;
                            self.names.tok_ptr += 1;
                            self.scraps.scrap_ptr += 1;
                            self.scraps.cat[self.scraps.scrap_ptr as usize] = MATH as u8;
                            self.scraps.trans[self.scraps.scrap_ptr as usize] = self
                                .names
                                .text_ptr
                                .0 as u16;
                            self.names.text_ptr += 1;
                            self.names.tok_start[self.names.text_ptr.index()] = self
                                .names
                                .tok_ptr as u16;
                            self.phase_one.next_control = self.get_next()?;
                            if self.phase_one.next_control == IDENTIFIER {
                                self.names.tok_mem[self.names.tok_ptr as usize] = (ID_FLAG
                                    + self.id_lookup(NORMAL)?)
                                    .0 as u16;
                                self.names.tok_ptr += 1;
                                self.scraps.scrap_ptr += 1;
                                self.scraps.cat[self.scraps.scrap_ptr as usize] = MATH
                                    as u8;
                                self.scraps.trans[self.scraps.scrap_ptr as usize] = self
                                    .names
                                    .text_ptr
                                    .0 as u16;
                                self.names.text_ptr += 1;
                                self.names.tok_start[self.names.text_ptr.index()] = self
                                    .names
                                    .tok_ptr as u16;
                                self.scraps.scrap_ptr += 1;
                                self.scraps.cat[self.scraps.scrap_ptr as usize] = SEMI
                                    as u8;
                                self.scraps.trans[self.scraps.scrap_ptr as usize] = 0;
                                self.phase_one.next_control = self.get_next()?;
                            }
                        }
                    }
                    if self.scraps.scrap_ptr != 5 {
                        if !self.errors.phase_one {
                            self.files.term_out.write_ln();
                            self.files
                                .term_out
                                .write_text(b"! Improper format definition");
                            self.error();
                        }
                    }
                };
                self.outer_parse()?;
                self.finish_pascal()?;
            }
            self.phase_two.this_module = NamePointer(0);
            if self.phase_one.next_control <= MODULE_NAME {
                if self.phase_two.save_line != self.output.out_line
                    || self.phase_two.save_place != self.output.out_ptr
                {
                    if self.output.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.output.out_ptr += 1;
                    self.output.out_buf[self.output.out_ptr as usize] = 92;
                    if self.output.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.output.out_ptr += 1;
                    self.output.out_buf[self.output.out_ptr as usize] = 89;
                }
                self.stacks.stack_ptr = 0;
                self.stacks.set_cur_mode(OUTER);
                if self.phase_one.next_control == BEGIN_PASCAL {
                    self.phase_one.next_control = self.get_next()?;
                } else {
                    self.phase_two.this_module = self.lexer.cur_module;
                    loop {
                        self.phase_one.next_control = self.get_next()?;
                        if self.phase_one.next_control != 43 {
                            break;
                        }
                    };
                    if self.phase_one.next_control != 61
                        && self.phase_one.next_control != EQUIVALENCE_SIGN
                    {
                        if !self.errors.phase_one {
                            self.files.term_out.write_ln();
                            self.files
                                .term_out
                                .write_text(b"! You need an = sign after the section name");
                            self.error();
                        }
                    } else {
                        self.phase_one.next_control = self.get_next()?;
                    };
                    if self.output.out_ptr > 1 {
                        if self.output.out_buf[self.output.out_ptr as usize] as i32 == 89
                            && self.output.out_buf[(self.output.out_ptr - 1) as usize]
                                as i32 == 92
                        {
                            self.names.tok_mem[self.names.tok_ptr as usize] = BACKUP
                                as u16;
                            self.names.tok_ptr += 1;
                        }
                    }
                    self.names.tok_mem[self.names.tok_ptr as usize] = (MOD_FLAG
                        + self.phase_two.this_module)
                        .0 as u16;
                    self.names.tok_ptr += 1;
                    self.scraps.scrap_ptr += 1;
                    self.scraps.cat[self.scraps.scrap_ptr as usize] = MOD_SCRAP as u8;
                    self.scraps.trans[self.scraps.scrap_ptr as usize] = self
                        .names
                        .text_ptr
                        .0 as u16;
                    self.names.text_ptr += 1;
                    self.names.tok_start[self.names.text_ptr.index()] = self
                        .names
                        .tok_ptr as u16;
                    self.phase_one.cur_xref = XrefNumber(
                        self.names.xref[self.phase_two.this_module.index()] as i32,
                    );
                    if self.names.num(self.phase_one.cur_xref)
                        != self.names.module_count + DEF_FLAG
                    {
                        self.names.tok_mem[self.names.tok_ptr as usize] = MATH_REL
                            as u16;
                        self.names.tok_ptr += 1;
                        self.names.tok_mem[self.names.tok_ptr as usize] = 43;
                        self.names.tok_ptr += 1;
                        self.names.tok_mem[self.names.tok_ptr as usize] = 125;
                        self.names.tok_ptr += 1;
                        self.scraps.scrap_ptr += 1;
                        self.scraps.cat[self.scraps.scrap_ptr as usize] = MATH as u8;
                        self.scraps.trans[self.scraps.scrap_ptr as usize] = self
                            .names
                            .text_ptr
                            .0 as u16;
                        self.names.text_ptr += 1;
                        self.names.tok_start[self.names.text_ptr.index()] = self
                            .names
                            .tok_ptr as u16;
                        self.phase_two.this_module = NamePointer(0);
                    }
                    self.names.tok_mem[self.names.tok_ptr as usize] = 92;
                    self.names.tok_ptr += 1;
                    self.names.tok_mem[self.names.tok_ptr as usize] = 83;
                    self.names.tok_ptr += 1;
                    self.scraps.scrap_ptr += 1;
                    self.scraps.cat[self.scraps.scrap_ptr as usize] = MATH as u8;
                    self.scraps.trans[self.scraps.scrap_ptr as usize] = self
                        .names
                        .text_ptr
                        .0 as u16;
                    self.names.text_ptr += 1;
                    self.names.tok_start[self.names.text_ptr.index()] = self
                        .names
                        .tok_ptr as u16;
                    self.names.tok_mem[self.names.tok_ptr as usize] = FORCE as u16;
                    self.names.tok_ptr += 1;
                    self.scraps.scrap_ptr += 1;
                    self.scraps.cat[self.scraps.scrap_ptr as usize] = SEMI as u8;
                    self.scraps.trans[self.scraps.scrap_ptr as usize] = self
                        .names
                        .text_ptr
                        .0 as u16;
                    self.names.text_ptr += 1;
                    self.names.tok_start[self.names.text_ptr.index()] = self
                        .names
                        .tok_ptr as u16;
                };
                while self.phase_one.next_control <= MODULE_NAME {
                    self.outer_parse()?;
                    if self.phase_one.next_control < MODULE_NAME {
                        if !self.errors.phase_one {
                            self.files.term_out.write_ln();
                            self.files
                                .term_out
                                .write_text(b"! You can't do that in Pascal text");
                            self.error();
                        }
                        self.phase_one.next_control = self.get_next()?;
                    } else if self.phase_one.next_control == MODULE_NAME {
                        self.names.tok_mem[self.names.tok_ptr as usize] = (MOD_FLAG
                            + self.lexer.cur_module)
                            .0 as u16;
                        self.names.tok_ptr += 1;
                        self.scraps.scrap_ptr += 1;
                        self.scraps.cat[self.scraps.scrap_ptr as usize] = MOD_SCRAP
                            as u8;
                        self.scraps.trans[self.scraps.scrap_ptr as usize] = self
                            .names
                            .text_ptr
                            .0 as u16;
                        self.names.text_ptr += 1;
                        self.names.tok_start[self.names.text_ptr.index()] = self
                            .names
                            .tok_ptr as u16;
                        self.phase_one.next_control = self.get_next()?;
                    }
                }
                self.finish_pascal()?;
            }
            if self.phase_two.this_module > 0 {
                self.phase_two.first_xref = XrefNumber(
                    self.names.xref[self.phase_two.this_module.index()] as i32,
                );
                self.phase_two.this_xref = self.names.xlink(self.phase_two.first_xref);
                if self.names.num(self.phase_two.this_xref) > DEF_FLAG {
                    self.phase_two.mid_xref = self.phase_two.this_xref;
                    self.phase_one.cur_xref = XrefNumber(0);
                    loop {
                        self.phase_two.next_xref = self
                            .names
                            .xlink(self.phase_two.this_xref);
                        self.names
                            .set_xlink(
                                self.phase_two.this_xref,
                                self.phase_one.cur_xref,
                            );
                        self.phase_one.cur_xref = self.phase_two.this_xref;
                        self.phase_two.this_xref = self.phase_two.next_xref;
                        if self.names.num(self.phase_two.this_xref) <= DEF_FLAG {
                            break;
                        }
                    };
                    self.names
                        .set_xlink(self.phase_two.first_xref, self.phase_one.cur_xref);
                } else {
                    self.phase_two.mid_xref = XrefNumber(0);
                };
                self.phase_one.cur_xref = XrefNumber(0);
                while self.phase_two.this_xref != 0 {
                    self.phase_two.next_xref = self
                        .names
                        .xlink(self.phase_two.this_xref);
                    self.names
                        .set_xlink(self.phase_two.this_xref, self.phase_one.cur_xref);
                    self.phase_one.cur_xref = self.phase_two.this_xref;
                    self.phase_two.this_xref = self.phase_two.next_xref;
                }
                if self.phase_two.mid_xref > 0 {
                    self.names
                        .set_xlink(self.phase_two.mid_xref, self.phase_one.cur_xref);
                } else {
                    self.names
                        .set_xlink(self.phase_two.first_xref, self.phase_one.cur_xref);
                };
                self.phase_one.cur_xref = self.names.xlink(self.phase_two.first_xref);
                self.footnote(DEF_FLAG);
                self.footnote(0);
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
            self.output.out_buf[self.output.out_ptr as usize] = 102;
            if self.output.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.output.out_ptr += 1;
            self.output.out_buf[self.output.out_ptr as usize] = 105;
            self.finish_line();
            self.output.flush_buffer(0, false, false, &mut self.chars, &mut self.files);
        }
        Ok(())
    }

    /// §261
    pub fn main_program(&mut self, mut state: usize) -> Result<(), Exit> {
        'machine0: loop {
            match state {
                0 => {
                    self.initialize();
                    self.files.term_out.write_text(b"This is WEAVE, Version 4.5");
                    self.files.term_out.write_ln();
                    self.identifiers.id_loc = 10;
                    self.identifiers.id_first = 7;
                    self.files.buffer[7] = 97;
                    self.files.buffer[8] = 110;
                    self.files.buffer[9] = 100;
                    self.reserved.cur_name = self.id_lookup(28)?;
                    self.identifiers.id_first = 5;
                    self.files.buffer[5] = 97;
                    self.files.buffer[6] = 114;
                    self.files.buffer[7] = 114;
                    self.files.buffer[8] = 97;
                    self.files.buffer[9] = 121;
                    self.reserved.cur_name = self.id_lookup(ARRAY_LIKE)?;
                    self.identifiers.id_first = 5;
                    self.files.buffer[5] = 98;
                    self.files.buffer[6] = 101;
                    self.files.buffer[7] = 103;
                    self.files.buffer[8] = 105;
                    self.files.buffer[9] = 110;
                    self.reserved.cur_name = self.id_lookup(BEGIN_LIKE)?;
                    self.identifiers.id_first = 6;
                    self.files.buffer[6] = 99;
                    self.files.buffer[7] = 97;
                    self.files.buffer[8] = 115;
                    self.files.buffer[9] = 101;
                    self.reserved.cur_name = self.id_lookup(CASE_LIKE)?;
                    self.identifiers.id_first = 5;
                    self.files.buffer[5] = 99;
                    self.files.buffer[6] = 111;
                    self.files.buffer[7] = 110;
                    self.files.buffer[8] = 115;
                    self.files.buffer[9] = 116;
                    self.reserved.cur_name = self.id_lookup(CONST_LIKE)?;
                    self.identifiers.id_first = 7;
                    self.files.buffer[7] = 100;
                    self.files.buffer[8] = 105;
                    self.files.buffer[9] = 118;
                    self.reserved.cur_name = self.id_lookup(DIV_LIKE)?;
                    self.identifiers.id_first = 8;
                    self.files.buffer[8] = 100;
                    self.files.buffer[9] = 111;
                    self.reserved.cur_name = self.id_lookup(DO_LIKE)?;
                    self.identifiers.id_first = 4;
                    self.files.buffer[4] = 100;
                    self.files.buffer[5] = 111;
                    self.files.buffer[6] = 119;
                    self.files.buffer[7] = 110;
                    self.files.buffer[8] = 116;
                    self.files.buffer[9] = 111;
                    self.reserved.cur_name = self.id_lookup(TO_LIKE)?;
                    self.identifiers.id_first = 6;
                    self.files.buffer[6] = 101;
                    self.files.buffer[7] = 108;
                    self.files.buffer[8] = 115;
                    self.files.buffer[9] = 101;
                    self.reserved.cur_name = self.id_lookup(ELSE_LIKE)?;
                    self.identifiers.id_first = 7;
                    self.files.buffer[7] = 101;
                    self.files.buffer[8] = 110;
                    self.files.buffer[9] = 100;
                    self.reserved.cur_name = self.id_lookup(END_LIKE)?;
                    self.identifiers.id_first = 6;
                    self.files.buffer[6] = 102;
                    self.files.buffer[7] = 105;
                    self.files.buffer[8] = 108;
                    self.files.buffer[9] = 101;
                    self.reserved.cur_name = self.id_lookup(ARRAY_LIKE)?;
                    self.identifiers.id_first = 7;
                    self.files.buffer[7] = 102;
                    self.files.buffer[8] = 111;
                    self.files.buffer[9] = 114;
                    self.reserved.cur_name = self.id_lookup(FOR_LIKE)?;
                    self.identifiers.id_first = 2;
                    self.files.buffer[2] = 102;
                    self.files.buffer[3] = 117;
                    self.files.buffer[4] = 110;
                    self.files.buffer[5] = 99;
                    self.files.buffer[6] = 116;
                    self.files.buffer[7] = 105;
                    self.files.buffer[8] = 111;
                    self.files.buffer[9] = 110;
                    self.reserved.cur_name = self.id_lookup(PROC_LIKE)?;
                    self.identifiers.id_first = 6;
                    self.files.buffer[6] = 103;
                    self.files.buffer[7] = 111;
                    self.files.buffer[8] = 116;
                    self.files.buffer[9] = 111;
                    self.reserved.cur_name = self.id_lookup(GOTO_LIKE)?;
                    self.identifiers.id_first = 8;
                    self.files.buffer[8] = 105;
                    self.files.buffer[9] = 102;
                    self.reserved.cur_name = self.id_lookup(IF_LIKE)?;
                    self.identifiers.id_first = 8;
                    self.files.buffer[8] = 105;
                    self.files.buffer[9] = 110;
                    self.reserved.cur_name = self.id_lookup(30)?;
                    self.identifiers.id_first = 5;
                    self.files.buffer[5] = 108;
                    self.files.buffer[6] = 97;
                    self.files.buffer[7] = 98;
                    self.files.buffer[8] = 101;
                    self.files.buffer[9] = 108;
                    self.reserved.cur_name = self.id_lookup(CONST_LIKE)?;
                    self.identifiers.id_first = 7;
                    self.files.buffer[7] = 109;
                    self.files.buffer[8] = 111;
                    self.files.buffer[9] = 100;
                    self.reserved.cur_name = self.id_lookup(DIV_LIKE)?;
                    self.identifiers.id_first = 7;
                    self.files.buffer[7] = 110;
                    self.files.buffer[8] = 105;
                    self.files.buffer[9] = 108;
                    self.reserved.cur_name = self.id_lookup(NIL_LIKE)?;
                    self.identifiers.id_first = 7;
                    self.files.buffer[7] = 110;
                    self.files.buffer[8] = 111;
                    self.files.buffer[9] = 116;
                    self.reserved.cur_name = self.id_lookup(29)?;
                    self.identifiers.id_first = 8;
                    self.files.buffer[8] = 111;
                    self.files.buffer[9] = 102;
                    self.reserved.cur_name = self.id_lookup(DO_LIKE)?;
                    self.identifiers.id_first = 8;
                    self.files.buffer[8] = 111;
                    self.files.buffer[9] = 114;
                    self.reserved.cur_name = self.id_lookup(55)?;
                    self.identifiers.id_first = 4;
                    self.files.buffer[4] = 112;
                    self.files.buffer[5] = 97;
                    self.files.buffer[6] = 99;
                    self.files.buffer[7] = 107;
                    self.files.buffer[8] = 101;
                    self.files.buffer[9] = 100;
                    self.reserved.cur_name = self.id_lookup(GOTO_LIKE)?;
                    self.identifiers.id_first = 1;
                    self.files.buffer[1] = 112;
                    self.files.buffer[2] = 114;
                    self.files.buffer[3] = 111;
                    self.files.buffer[4] = 99;
                    self.files.buffer[5] = 101;
                    self.files.buffer[6] = 100;
                    self.files.buffer[7] = 117;
                    self.files.buffer[8] = 114;
                    self.files.buffer[9] = 101;
                    self.reserved.cur_name = self.id_lookup(PROC_LIKE)?;
                    self.identifiers.id_first = 3;
                    self.files.buffer[3] = 112;
                    self.files.buffer[4] = 114;
                    self.files.buffer[5] = 111;
                    self.files.buffer[6] = 103;
                    self.files.buffer[7] = 114;
                    self.files.buffer[8] = 97;
                    self.files.buffer[9] = 109;
                    self.reserved.cur_name = self.id_lookup(PROC_LIKE)?;
                    self.identifiers.id_first = 4;
                    self.files.buffer[4] = 114;
                    self.files.buffer[5] = 101;
                    self.files.buffer[6] = 99;
                    self.files.buffer[7] = 111;
                    self.files.buffer[8] = 114;
                    self.files.buffer[9] = 100;
                    self.reserved.cur_name = self.id_lookup(RECORD_LIKE)?;
                    self.identifiers.id_first = 4;
                    self.files.buffer[4] = 114;
                    self.files.buffer[5] = 101;
                    self.files.buffer[6] = 112;
                    self.files.buffer[7] = 101;
                    self.files.buffer[8] = 97;
                    self.files.buffer[9] = 116;
                    self.reserved.cur_name = self.id_lookup(REPEAT_LIKE)?;
                    self.identifiers.id_first = 7;
                    self.files.buffer[7] = 115;
                    self.files.buffer[8] = 101;
                    self.files.buffer[9] = 116;
                    self.reserved.cur_name = self.id_lookup(ARRAY_LIKE)?;
                    self.identifiers.id_first = 6;
                    self.files.buffer[6] = 116;
                    self.files.buffer[7] = 104;
                    self.files.buffer[8] = 101;
                    self.files.buffer[9] = 110;
                    self.reserved.cur_name = self.id_lookup(DO_LIKE)?;
                    self.identifiers.id_first = 8;
                    self.files.buffer[8] = 116;
                    self.files.buffer[9] = 111;
                    self.reserved.cur_name = self.id_lookup(TO_LIKE)?;
                    self.identifiers.id_first = 6;
                    self.files.buffer[6] = 116;
                    self.files.buffer[7] = 121;
                    self.files.buffer[8] = 112;
                    self.files.buffer[9] = 101;
                    self.reserved.cur_name = self.id_lookup(CONST_LIKE)?;
                    self.identifiers.id_first = 5;
                    self.files.buffer[5] = 117;
                    self.files.buffer[6] = 110;
                    self.files.buffer[7] = 116;
                    self.files.buffer[8] = 105;
                    self.files.buffer[9] = 108;
                    self.reserved.cur_name = self.id_lookup(UNTIL_LIKE)?;
                    self.identifiers.id_first = 7;
                    self.files.buffer[7] = 118;
                    self.files.buffer[8] = 97;
                    self.files.buffer[9] = 114;
                    self.reserved.cur_name = self.id_lookup(VAR_LIKE)?;
                    self.identifiers.id_first = 5;
                    self.files.buffer[5] = 119;
                    self.files.buffer[6] = 104;
                    self.files.buffer[7] = 105;
                    self.files.buffer[8] = 108;
                    self.files.buffer[9] = 101;
                    self.reserved.cur_name = self.id_lookup(FOR_LIKE)?;
                    self.identifiers.id_first = 6;
                    self.files.buffer[6] = 119;
                    self.files.buffer[7] = 105;
                    self.files.buffer[8] = 116;
                    self.files.buffer[9] = 104;
                    self.reserved.cur_name = self.id_lookup(FOR_LIKE)?;
                    self.identifiers.id_first = 3;
                    self.files.buffer[3] = 120;
                    self.files.buffer[4] = 99;
                    self.files.buffer[5] = 108;
                    self.files.buffer[6] = 97;
                    self.files.buffer[7] = 117;
                    self.files.buffer[8] = 115;
                    self.files.buffer[9] = 101;
                    self.reserved.cur_name = self.id_lookup(LOOP_LIKE)?;
                    self.phase_i()?;
                    self.phase_ii()?;
                    self.errors.phase_three = true;
                    self.files.term_out.write_ln();
                    self.files.term_out.write_text(b"Writing the index...");
                    if self.names.change_exists {
                        self.finish_line();
                        self.phase_three.k_module = 1;
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 92;
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 99;
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 104;
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 32;
                        while self.phase_three.k_module < self.names.module_count {
                            if self
                                .names
                                .changed_module[self.phase_three.k_module as usize]
                            {
                                self.out_mod(self.phase_three.k_module);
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
                            }
                            self.phase_three.k_module += 1;
                        }
                        self.out_mod(self.phase_three.k_module);
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 46;
                    }
                    self.finish_line();
                    if self.output.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.output.out_ptr += 1;
                    self.output.out_buf[self.output.out_ptr as usize] = 92;
                    if self.output.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.output.out_ptr += 1;
                    self.output.out_buf[self.output.out_ptr as usize] = 105;
                    if self.output.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.output.out_ptr += 1;
                    self.output.out_buf[self.output.out_ptr as usize] = 110;
                    if self.output.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.output.out_ptr += 1;
                    self.output.out_buf[self.output.out_ptr as usize] = 120;
                    self.finish_line();
                    for i1 in 0..=255 {
                        self.phase_three.c = i1;
                        self.phase_three.bucket[self.phase_three.c as usize] = 0;
                    }
                    for i2 in 0..=HASH_SIZE - 1 {
                        self.phase_three.h = i2;
                        self.phase_three.next_name = NamePointer(
                            self.identifiers.hash[self.phase_three.h as usize] as i32,
                        );
                        while self.phase_three.next_name != 0 {
                            self.reserved.cur_name = self.phase_three.next_name;
                            self.phase_three.next_name = NamePointer(
                                self.names.link[self.reserved.cur_name.index()] as i32,
                            );
                            if XrefNumber(
                                self.names.xref[self.reserved.cur_name.index()] as i32,
                            ) != 0
                            {
                                self.phase_three.c = self
                                    .names
                                    .byte_mem[(self.reserved.cur_name.0 % WW)
                                    as usize][self
                                    .names
                                    .byte_start[self.reserved.cur_name.index()] as i32 as usize]
                                    as i32;
                                if self.phase_three.c <= 90 && self.phase_three.c >= 65 {
                                    self.phase_three.c += 32;
                                }
                                self.phase_three.blink[self.reserved.cur_name.index()] = NamePointer(
                                        self.phase_three.bucket[self.phase_three.c as usize] as i32,
                                    )
                                    .0 as u16;
                                self.phase_three.bucket[self.phase_three.c as usize] = self
                                    .reserved
                                    .cur_name
                                    .0 as u16;
                            }
                        }
                    }
                    self.scraps.scrap_ptr = 0;
                    self.unbucket(1)?;
                    while self.scraps.scrap_ptr > 0 {
                        self.phase_three.cur_depth = self
                            .scraps
                            .cat[self.scraps.scrap_ptr as usize] as i32;
                        if NamePointer(
                            self
                                .phase_three
                                .blink[self.scraps.trans[self.scraps.scrap_ptr as usize]
                                as i32 as usize] as i32,
                        ) == 0 || self.phase_three.cur_depth == INFINITY
                        {
                            self.reserved.cur_name = NamePointer(
                                self.scraps.trans[self.scraps.scrap_ptr as usize] as i32,
                            );
                            loop {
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
                                match self.names.ilk[self.reserved.cur_name.index()] as i32
                                {
                                    NORMAL => {
                                        if self
                                            .names
                                            .byte_start[(self.reserved.cur_name + WW).index()] as i32
                                            - self.names.byte_start[self.reserved.cur_name.index()]
                                                as i32 == 1
                                        {
                                            if self.output.out_ptr == LINE_LENGTH {
                                                self.break_out();
                                            }
                                            self.output.out_ptr += 1;
                                            self.output.out_buf[self.output.out_ptr as usize] = 92;
                                            if self.output.out_ptr == LINE_LENGTH {
                                                self.break_out();
                                            }
                                            self.output.out_ptr += 1;
                                            self.output.out_buf[self.output.out_ptr as usize] = 124;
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
                                            self.output.out_buf[self.output.out_ptr as usize] = 92;
                                        };
                                    }
                                    ROMAN => {}
                                    WILDCARD => {
                                        if self.output.out_ptr == LINE_LENGTH {
                                            self.break_out();
                                        }
                                        self.output.out_ptr += 1;
                                        self.output.out_buf[self.output.out_ptr as usize] = 92;
                                        if self.output.out_ptr == LINE_LENGTH {
                                            self.break_out();
                                        }
                                        self.output.out_ptr += 1;
                                        self.output.out_buf[self.output.out_ptr as usize] = 57;
                                    }
                                    TYPEWRITER => {
                                        if self.output.out_ptr == LINE_LENGTH {
                                            self.break_out();
                                        }
                                        self.output.out_ptr += 1;
                                        self.output.out_buf[self.output.out_ptr as usize] = 92;
                                        if self.output.out_ptr == LINE_LENGTH {
                                            self.break_out();
                                        }
                                        self.output.out_ptr += 1;
                                        self.output.out_buf[self.output.out_ptr as usize] = 46;
                                    }
                                    _ => {
                                        if self.output.out_ptr == LINE_LENGTH {
                                            self.break_out();
                                        }
                                        self.output.out_ptr += 1;
                                        self.output.out_buf[self.output.out_ptr as usize] = 92;
                                        if self.output.out_ptr == LINE_LENGTH {
                                            self.break_out();
                                        }
                                        self.output.out_ptr += 1;
                                        self.output.out_buf[self.output.out_ptr as usize] = 38;
                                    }
                                };
                                self.out_name(self.reserved.cur_name);
                                self.phase_two.this_xref = XrefNumber(
                                    self.names.xref[self.reserved.cur_name.index()] as i32,
                                );
                                self.phase_one.cur_xref = XrefNumber(0);
                                loop {
                                    self.phase_two.next_xref = self
                                        .names
                                        .xlink(self.phase_two.this_xref);
                                    self.names
                                        .set_xlink(
                                            self.phase_two.this_xref,
                                            self.phase_one.cur_xref,
                                        );
                                    self.phase_one.cur_xref = self.phase_two.this_xref;
                                    self.phase_two.this_xref = self.phase_two.next_xref;
                                    if self.phase_two.this_xref == 0 {
                                        break;
                                    }
                                };
                                loop {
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
                                    self.phase_three.cur_val = self
                                        .names
                                        .num(self.phase_one.cur_xref);
                                    if self.phase_three.cur_val < DEF_FLAG {
                                        self.out_mod(self.phase_three.cur_val);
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
                                        self.output.out_buf[self.output.out_ptr as usize] = 91;
                                        self.out_mod(self.phase_three.cur_val - DEF_FLAG);
                                        if self.output.out_ptr == LINE_LENGTH {
                                            self.break_out();
                                        }
                                        self.output.out_ptr += 1;
                                        self.output.out_buf[self.output.out_ptr as usize] = 93;
                                    };
                                    self.phase_one.cur_xref = self
                                        .names
                                        .xlink(self.phase_one.cur_xref);
                                    if self.phase_one.cur_xref == 0 {
                                        break;
                                    }
                                };
                                if self.output.out_ptr == LINE_LENGTH {
                                    self.break_out();
                                }
                                self.output.out_ptr += 1;
                                self.output.out_buf[self.output.out_ptr as usize] = 46;
                                self.finish_line();
                                self.reserved.cur_name = NamePointer(
                                    self.phase_three.blink[self.reserved.cur_name.index()]
                                        as i32,
                                );
                                if self.reserved.cur_name == 0 {
                                    break;
                                }
                            };
                            self.scraps.scrap_ptr -= 1;
                        } else {
                            self.phase_three.next_name = NamePointer(
                                self.scraps.trans[self.scraps.scrap_ptr as usize] as i32,
                            );
                            loop {
                                self.reserved.cur_name = self.phase_three.next_name;
                                self.phase_three.next_name = NamePointer(
                                    self.phase_three.blink[self.reserved.cur_name.index()]
                                        as i32,
                                );
                                self.phase_three.cur_byte = self
                                    .names
                                    .byte_start[self.reserved.cur_name.index()] as i32
                                    + self.phase_three.cur_depth;
                                self.phase_three.cur_bank = self.reserved.cur_name.0 % WW;
                                if self.phase_three.cur_byte
                                    == self
                                        .names
                                        .byte_start[(self.reserved.cur_name + WW).index()] as i32
                                {
                                    self.phase_three.c = 0;
                                } else {
                                    self.phase_three.c = self
                                        .names
                                        .byte_mem[self.phase_three.cur_bank
                                        as usize][self.phase_three.cur_byte as usize] as i32;
                                    if self.phase_three.c <= 90 && self.phase_three.c >= 65 {
                                        self.phase_three.c += 32;
                                    }
                                };
                                self.phase_three.blink[self.reserved.cur_name.index()] = NamePointer(
                                        self.phase_three.bucket[self.phase_three.c as usize] as i32,
                                    )
                                    .0 as u16;
                                self.phase_three.bucket[self.phase_three.c as usize] = self
                                    .reserved
                                    .cur_name
                                    .0 as u16;
                                if self.phase_three.next_name == 0 {
                                    break;
                                }
                            };
                            self.scraps.scrap_ptr -= 1;
                            self.unbucket(self.phase_three.cur_depth + 1)?;
                        };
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
                    self.output.out_buf[self.output.out_ptr as usize] = 102;
                    if self.output.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.output.out_ptr += 1;
                    self.output.out_buf[self.output.out_ptr as usize] = 105;
                    if self.output.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.output.out_ptr += 1;
                    self.output.out_buf[self.output.out_ptr as usize] = 110;
                    self.finish_line();
                    self.mod_print(self.names.root())?;
                    if self.output.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.output.out_ptr += 1;
                    self.output.out_buf[self.output.out_ptr as usize] = 92;
                    if self.output.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.output.out_ptr += 1;
                    self.output.out_buf[self.output.out_ptr as usize] = 99;
                    if self.output.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.output.out_ptr += 1;
                    self.output.out_buf[self.output.out_ptr as usize] = 111;
                    if self.output.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.output.out_ptr += 1;
                    self.output.out_buf[self.output.out_ptr as usize] = 110;
                    self.finish_line();
                    self.files.term_out.write_text(b"Done.");
                    if self.input.change_limit != 0 {
                        for i3 in 0..=self.input.change_limit - 1 {
                            self.input.ii = i3;
                            self.files.buffer[self.input.ii as usize] = self
                                .input
                                .change_buffer[self.input.ii as usize] as i32 as u8;
                        }
                        self.input.limit = self.input.change_limit;
                        self.input.changing = true;
                        self.input.line = self.input.other_line;
                        self.input.loc = self.input.change_limit;
                        if !self.errors.phase_one {
                            self.files.term_out.write_ln();
                            self.files
                                .term_out
                                .write_text(b"! Change file entry did not match");
                            self.error();
                        }
                    }
                    state = 1;
                }
                _ => {
                    match self.errors.history {
                        SPOTLESS => {
                            self.files.term_out.write_ln();
                            self.files.term_out.write_text(b"(No errors were found.)");
                        }
                        HARMLESS_MESSAGE => {
                            self.files.term_out.write_ln();
                            self.files
                                .term_out
                                .write_text(b"(Did you see the warning message above?)");
                        }
                        ERROR_MESSAGE => {
                            self.files.term_out.write_ln();
                            self.files
                                .term_out
                                .write_text(
                                    b"(Pardon me, but I think I spotted something wrong.)",
                                );
                        }
                        FATAL_MESSAGE => {
                            self.files.term_out.write_ln();
                            self.files
                                .term_out
                                .write_text(b"(That was a fatal error, my friend.)");
                        }
                        _ => {}
                    };
                    break 'machine0;
                }
            };
        };
        Ok(())
    }
}
