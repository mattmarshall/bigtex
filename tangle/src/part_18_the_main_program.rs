//! Part 18: The main program
//!
//! # §187
//!
//! Some implementations may wish to pass the `history` value to the
//! operating system so that it can be used to govern whether or not other
//! programs are started. Here we simply report the history to the user.
use super::*;
impl Tangle {
    /// We have defined plenty of procedures, and it is time to put the last
    /// pieces of the puzzle in place. Here is where `TANGLE` starts, and where
    /// it ends.
    ///
    /// §182
    pub fn main_program(&mut self, mut state: usize) {
        'machine0: loop {
            match state {
                0 => {
                    self.initialize();
                    self.open_input();
                    self.line = 0;
                    self.other_line = 0;
                    self.changing = true;
                    self.prime_the_change_buffer();
                    self.changing = !self.changing;
                    self.temp_line = self.other_line;
                    self.other_line = self.line;
                    self.line = self.temp_line;
                    self.limit = 0;
                    self.loc = 1;
                    self.buffer[0] = 32;
                    self.input_has_ended = false;
                    self.term_out.write_text(b"This is TANGLE, Version 4.6");
                    self.term_out.write_ln();
                    self.phase_one = true;
                    self.module_count = 0;
                    loop {
                        self.next_control = self.skip_ahead();
                        if self.next_control == NEW_MODULE {
                            break;
                        }
                    };
                    while !self.input_has_ended {
                        self.scan_module();
                    }
                    if self.change_limit != 0 {
                        for i1 in 0..=self.change_limit - 1 {
                            self.ii = i1;
                            self.buffer[self.ii as usize] = self
                                .change_buffer[self.ii as usize] as i32 as u8;
                        }
                        self.limit = self.change_limit;
                        self.changing = true;
                        self.line = self.other_line;
                        self.loc = self.change_limit;
                        self.term_out.write_ln();
                        self.term_out
                            .write_text(b"! Change file entry did not match");
                        self.error();
                    }
                    self.phase_one = false;
                    if self.text_link[0] as i32 == 0 {
                        self.term_out.write_ln();
                        self.term_out.write_text(b"! No output was specified.");
                        if self.history == SPOTLESS {
                            self.history = HARMLESS_MESSAGE;
                        }
                    } else {
                        self.term_out.write_ln();
                        self.term_out.write_text(b"Writing the output file");
                        self.term_out.flush();
                        self.stack_ptr = 1;
                        self.brace_level = 0;
                        self.set_cur_name(0);
                        self.set_cur_repl(self.text_link[0] as i32);
                        self.zo = self.cur_repl() % ZZ;
                        self.set_cur_byte(
                            self.tok_start[self.cur_repl() as usize] as i32,
                        );
                        self.set_cur_end(
                            self.tok_start[(self.cur_repl() + ZZ) as usize] as i32,
                        );
                        self.set_cur_mod(0);
                        self.out_state = MISC;
                        self.out_ptr = 0;
                        self.break_ptr = 0;
                        self.semi_ptr = 0;
                        self.out_buf[0] = 0;
                        self.line = 1;
                        self.send_the_output();
                        self.break_ptr = self.out_ptr;
                        self.semi_ptr = 0;
                        self.flush_buffer();
                        if self.brace_level != 0 {
                            self.term_out.write_ln();
                            self.term_out
                                .write_text(b"! Program ended at brace level ");
                            self.term_out.write_int(self.brace_level, 1);
                            self.error();
                        }
                        self.term_out.write_ln();
                        self.term_out.write_text(b"Done.");
                    };
                    state = 1;
                }
                _ => {
                    if self.string_ptr > 256 {
                        self.term_out.write_ln();
                        self.term_out.write_int(self.string_ptr - 256, 1);
                        self.term_out
                            .write_text(b" strings written to string pool file.");
                        self.pool.write_char(b'*');
                        for i2 in 1..=9 {
                            self.ii = i2;
                            self.out_buf[self.ii as usize] = (self.pool_check_sum % 10)
                                as u8;
                            self.pool_check_sum = self.pool_check_sum / 10;
                        }
                        for i3 in (1..=9).rev() {
                            self.ii = i3;
                            self.pool
                                .write_char(
                                    self
                                        .xchr[(48 + self.out_buf[self.ii as usize] as i32) as usize],
                                );
                        }
                        self.pool.write_ln();
                    }
                    match self.history {
                        SPOTLESS => {
                            self.term_out.write_ln();
                            self.term_out.write_text(b"(No errors were found.)");
                        }
                        HARMLESS_MESSAGE => {
                            self.term_out.write_ln();
                            self.term_out
                                .write_text(b"(Did you see the warning message above?)");
                        }
                        ERROR_MESSAGE => {
                            self.term_out.write_ln();
                            self.term_out
                                .write_text(
                                    b"(Pardon me, but I think I spotted something wrong.)",
                                );
                        }
                        FATAL_MESSAGE => {
                            self.term_out.write_ln();
                            self.term_out
                                .write_text(b"(That was a fatal error, my friend.)");
                        }
                        _ => {}
                    };
                    break 'machine0;
                }
            };
        };
    }
}
