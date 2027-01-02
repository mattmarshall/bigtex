//! The main program.
//!
//! Methods of [`Tangle`]:
//!
//! - [`main_program`](crate::Tangle::main_program): We have defined plenty of procedures, and it is time to put the last pieces of the puzzle in place.
//!
//! # Debugging
//!
//! Part 17 of the book, §179 to §181.
//!
//! ## §179
//!
//! The Pascal debugger with which `TANGLE` was developed allows breakpoints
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
//! ## §180
//!
//! The debugging routine needs to read from the user’s terminal.
//!
//! # The main program
//!
//! Part 18 of the book, §182 to §187.
//!
//! ## §187
//!
//! Some implementations may wish to pass the [`history`] value to the
//! operating system so that it can be used to govern whether or not other
//! programs are started. Here we simply report the history to the user.
//!
//! # System-dependent changes
//!
//! Part 19 of the book, §188 to §188.
//!
//! ## §188
//!
//! This module should be replaced, if necessary, by changes to the program
//! that are necessary to make `TANGLE` work at a particular installation.
//! It is usually best to design your change file so that all changes to
//! previous modules preserve the module numbering; then everybody’s version
//! will be consistent with the printed program. More extensive changes,
//! which introduce new modules, can be inserted here; then only the index
//! itself will get a new module number.
//!
//! # Index
//!
//! Part 20 of the book, §189.
//!
//! ## §189
//!
//! Here is a cross-reference table for the `TANGLE` processor.
//! All modules in which an identifier is
//! used are listed with that identifier, except that reserved words are
//! indexed only when they appear in format definitions, and the appearances
//! of identifiers in module names are not indexed. Underlined entries
//! correspond to where the identifier was declared. Error messages and
//! a few other things like “ASCII code” are indexed here too.
//!
//! [`history`]: field@crate::errors::ErrorState::history

use crate::Tangle;
use crate::config::{ERROR_MESSAGE, FATAL_MESSAGE, HARMLESS_MESSAGE, SPOTLESS};
use crate::errors::Exit;
use crate::names::{NamePointer, ZZ};
use crate::output::{MISC, OutState};
use crate::input::NEW_MODULE;

/// # The main program
///
/// See [`job`](crate::job).
impl Tangle {
    /// We have defined plenty of procedures, and it is time to put the last
    /// pieces of the puzzle in place. Here is where `TANGLE` starts, and where
    /// it ends.
    ///
    /// §182
    pub fn main_program(&mut self, mut state: usize) -> Result<(), Exit> {
        'machine0: loop {
            match state {
                0 => {
                    self.initialize();
                    self.files.open_input();
                    self.input.line = 0;
                    self.input.other_line = 0;
                    self.input.changing = true;
                    self.prime_the_change_buffer();
                    self.input.changing = !self.input.changing;
                    self.input.temp_line = self.input.other_line;
                    self.input.other_line = self.input.line;
                    self.input.line = self.input.temp_line;
                    self.input.limit = 0;
                    self.input.loc = 1;
                    self.files.buffer[0] = 32;
                    self.input.input_has_ended = false;
                    self.files.term_out.write_text(b"This is TANGLE, Version 4.6");
                    self.files.term_out.write_ln();
                    self.errors.phase_one = true;
                    self.modules.module_count = 0;
                    loop {
                        self.numeric.next_control = self.skip_ahead();
                        if self.numeric.next_control == NEW_MODULE {
                            break;
                        }
                    };
                    while !self.input.input_has_ended {
                        self.scan_module()?;
                    }
                    if self.input.change_limit != 0 {
                        for i1 in 0..=self.input.change_limit - 1 {
                            self.input.ii = i1;
                            self.files.buffer[self.input.ii as usize] = self
                                .input
                                .change_buffer[self.input.ii as usize] as i32 as u8;
                        }
                        self.input.limit = self.input.change_limit;
                        self.input.changing = true;
                        self.input.line = self.input.other_line;
                        self.input.loc = self.input.change_limit;
                        self.files.term_out.write_ln();
                        self.files
                            .term_out
                            .write_text(b"! Change file entry did not match");
                        self.error();
                    }
                    self.errors.phase_one = false;
                    if self.tokens.text_link[0] as i32 == 0 {
                        self.files.term_out.write_ln();
                        self.files.term_out.write_text(b"! No output was specified.");
                        if self.errors.history == SPOTLESS {
                            self.errors.history = HARMLESS_MESSAGE;
                        }
                    } else {
                        self.files.term_out.write_ln();
                        self.files.term_out.write_text(b"Writing the output file");
                        self.files.term_out.flush();
                        self.stacks.stack_ptr = 1;
                        self.stacks.brace_level = 0;
                        self.stacks.set_cur_name(NamePointer(0));
                        self.stacks.set_cur_repl(self.tokens.text_link[0] as i32);
                        self.stacks.zo = self.stacks.cur_repl() % ZZ;
                        self.stacks
                            .set_cur_byte(
                                self.tokens.tok_start[self.stacks.cur_repl() as usize]
                                    as i32,
                            );
                        self.stacks
                            .set_cur_end(
                                self
                                    .tokens
                                    .tok_start[(self.stacks.cur_repl() + ZZ) as usize] as i32,
                            );
                        self.stacks.set_cur_mod(0);
                        self.output.out_state = OutState(MISC);
                        self.output.out_ptr = 0;
                        self.output.break_ptr = 0;
                        self.output.semi_ptr = 0;
                        self.output.out_buf[0] = 0;
                        self.input.line = 1;
                        self.send_the_output()?;
                        self.output.break_ptr = self.output.out_ptr;
                        self.output.semi_ptr = 0;
                        self.flush_buffer();
                        if self.stacks.brace_level != 0 {
                            self.files.term_out.write_ln();
                            self.files
                                .term_out
                                .write_text(b"! Program ended at brace level ");
                            self.files.term_out.write_int(self.stacks.brace_level, 1);
                            self.error();
                        }
                        self.files.term_out.write_ln();
                        self.files.term_out.write_text(b"Done.");
                    };
                    state = 1;
                }
                _ => {
                    if self.names.string_ptr > 256 {
                        self.files.term_out.write_ln();
                        self.files
                            .term_out
                            .write_int((self.names.string_ptr - 256).0, 1);
                        self.files
                            .term_out
                            .write_text(b" strings written to string pool file.");
                        self.files.pool.write_char(b'*');
                        for i2 in 1..=9 {
                            self.input.ii = i2;
                            self.output.out_buf[self.input.ii as usize] = (self
                                .names
                                .pool_check_sum % 10) as u8;
                            self.names.pool_check_sum = self.names.pool_check_sum / 10;
                        }
                        for i3 in (1..=9).rev() {
                            self.input.ii = i3;
                            self.files
                                .pool
                                .write_char(
                                    self
                                        .chars
                                        .xchr[(48
                                        + self.output.out_buf[self.input.ii as usize] as i32)
                                        as usize],
                                );
                        }
                        self.files.pool.write_ln();
                    }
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
