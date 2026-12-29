//! Part 21: The main program
//!
//! # §263
//!
//! Some implementations may wish to pass the `history` value to the
//! operating system so that it can be used to govern whether or not other
//! programs are started. Here we simply report the history to the user.
use super::*;
impl Weave {
    /// Let’s put it all together now: `WEAVE` starts and ends here.
    ///
    /// The main procedure has been split into three sub-procedures in order to
    /// keep certain Pascal compilers from overflowing their capacity.
    ///
    /// §261
    pub fn phase_i(&mut self) {
        self.phase_one = true;
        self.phase_three = false;
        self.reset_input();
        self.module_count = 0;
        self.changed_module[0] = false;
        self.skip_limbo();
        self.change_exists = false;
        while !self.input_has_ended {
            self.module_count += 1;
            if self.module_count == MAX_MODULES {
                self.term_out.write_ln();
                self.term_out.write_text(b"! Sorry, ");
                self.term_out.write_text(b"section number");
                self.term_out.write_text(b" capacity exceeded");
                self.error();
                self.history = FATAL_MESSAGE;
                self.jump_out();
            }
            self.changed_module[self.module_count as usize] = self.changing;
            if self.buffer[(self.loc - 1) as usize] as i32 == 42 {
                self.term_out.write_char(b'*');
                self.term_out.write_int(self.module_count, 1);
                self.term_out.flush();
            }
            loop {
                self.next_control = self.skip_tex();
                match self.next_control {
                    UNDERLINE => {
                        self.xref_switch = DEF_FLAG;
                    }
                    NO_UNDERLINE => {
                        self.xref_switch = 0;
                    }
                    124 => {
                        self.pascal_xref();
                    }
                    XREF_ROMAN | XREF_WILDCARD | XREF_TYPEWRITER | MODULE_NAME => {
                        self.loc -= 2;
                        self.next_control = self.get_next();
                        if self.next_control != MODULE_NAME {
                            let t0 = self.id_lookup(self.next_control - IDENTIFIER);
                            self.new_xref(t0);
                        }
                    }
                    _ => {}
                };
                if self.next_control >= FORMAT {
                    break;
                }
            };
            while self.next_control <= DEFINITION {
                self.xref_switch = DEF_FLAG;
                if self.next_control == DEFINITION {
                    self.next_control = self.get_next();
                } else {
                    self.next_control = self.get_next();
                    if self.next_control == IDENTIFIER {
                        self.lhs = self.id_lookup(NORMAL);
                        self.ilk[self.lhs as usize] = NORMAL as u16;
                        self.new_xref(self.lhs);
                        self.next_control = self.get_next();
                        if self.next_control == EQUIVALENCE_SIGN {
                            self.next_control = self.get_next();
                            if self.next_control == IDENTIFIER {
                                self.rhs = self.id_lookup(NORMAL);
                                self.ilk[self.lhs as usize] = self.ilk[self.rhs as usize]
                                    as i32 as u16;
                                self.ilk[self.rhs as usize] = NORMAL as u16;
                                self.new_xref(self.rhs);
                                self.ilk[self.rhs as usize] = self.ilk[self.lhs as usize]
                                    as i32 as u16;
                                self.next_control = self.get_next();
                            }
                        }
                    }
                };
                self.outer_xref();
            }
            if self.next_control <= MODULE_NAME {
                if self.next_control == BEGIN_PASCAL {
                    self.mod_xref_switch = 0;
                } else {
                    self.mod_xref_switch = DEF_FLAG;
                };
                loop {
                    if self.next_control == MODULE_NAME {
                        self.new_mod_xref(self.cur_module);
                    }
                    self.next_control = self.get_next();
                    self.outer_xref();
                    if self.next_control > MODULE_NAME {
                        break;
                    }
                };
            }
            if self.changed_module[self.module_count as usize] {
                self.change_exists = true;
            }
        }
        self.changed_module[self.module_count as usize] = self.change_exists;
        self.phase_one = false;
        self.mod_check(self.root());
    }
    /// §261
    pub fn phase_ii(&mut self) {
        self.reset_input();
        self.term_out.write_ln();
        self.term_out.write_text(b"Writing the output file...");
        self.module_count = 0;
        self.copy_limbo();
        self.finish_line();
        self.flush_buffer(0, false, false);
        while !self.input_has_ended {
            self.module_count += 1;
            if self.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.out_ptr += 1;
            self.out_buf[self.out_ptr as usize] = 92;
            if self.buffer[(self.loc - 1) as usize] as i32 != 42 {
                if self.out_ptr == LINE_LENGTH {
                    self.break_out();
                }
                self.out_ptr += 1;
                self.out_buf[self.out_ptr as usize] = 77;
            } else {
                if self.out_ptr == LINE_LENGTH {
                    self.break_out();
                }
                self.out_ptr += 1;
                self.out_buf[self.out_ptr as usize] = 78;
                self.term_out.write_char(b'*');
                self.term_out.write_int(self.module_count, 1);
                self.term_out.flush();
            };
            self.out_mod(self.module_count);
            if self.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.out_ptr += 1;
            self.out_buf[self.out_ptr as usize] = 46;
            if self.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.out_ptr += 1;
            self.out_buf[self.out_ptr as usize] = 32;
            self.save_line = self.out_line;
            self.save_place = self.out_ptr;
            loop {
                self.next_control = self.copy_tex();
                match self.next_control {
                    124 => {
                        self.stack_ptr = 0;
                        self.set_cur_mode(OUTER);
                        self.output_pascal();
                    }
                    64 => {
                        if self.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.out_ptr += 1;
                        self.out_buf[self.out_ptr as usize] = 64;
                    }
                    OCTAL => {
                        if self.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.out_ptr += 1;
                        self.out_buf[self.out_ptr as usize] = 92;
                        if self.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.out_ptr += 1;
                        self.out_buf[self.out_ptr as usize] = 79;
                        if self.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.out_ptr += 1;
                        self.out_buf[self.out_ptr as usize] = 123;
                        while self.buffer[self.loc as usize] as i32 >= 48
                            && self.buffer[self.loc as usize] as i32 <= 55
                        {
                            if self.out_ptr == LINE_LENGTH {
                                self.break_out();
                            }
                            self.out_ptr += 1;
                            self.out_buf[self.out_ptr as usize] = self
                                .buffer[self.loc as usize] as i32 as u8;
                            self.loc += 1;
                        }
                        if self.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.out_ptr += 1;
                        self.out_buf[self.out_ptr as usize] = 125;
                    }
                    HEX => {
                        if self.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.out_ptr += 1;
                        self.out_buf[self.out_ptr as usize] = 92;
                        if self.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.out_ptr += 1;
                        self.out_buf[self.out_ptr as usize] = 72;
                        if self.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.out_ptr += 1;
                        self.out_buf[self.out_ptr as usize] = 123;
                        while self.buffer[self.loc as usize] as i32 >= 48
                            && self.buffer[self.loc as usize] as i32 <= 57
                            || self.buffer[self.loc as usize] as i32 >= 65
                                && self.buffer[self.loc as usize] as i32 <= 70
                        {
                            if self.out_ptr == LINE_LENGTH {
                                self.break_out();
                            }
                            self.out_ptr += 1;
                            self.out_buf[self.out_ptr as usize] = self
                                .buffer[self.loc as usize] as i32 as u8;
                            self.loc += 1;
                        }
                        if self.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.out_ptr += 1;
                        self.out_buf[self.out_ptr as usize] = 125;
                    }
                    TEX_STRING
                    | XREF_ROMAN
                    | XREF_WILDCARD
                    | XREF_TYPEWRITER
                    | MODULE_NAME => {
                        self.loc -= 2;
                        self.next_control = self.get_next();
                        if self.next_control == TEX_STRING {
                            if !self.phase_one {
                                self.term_out.write_ln();
                                self.term_out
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
                        if !self.phase_one {
                            self.term_out.write_ln();
                            self.term_out
                                .write_text(b"! You can't do that in TeX text");
                            self.error();
                        }
                    }
                    _ => {}
                };
                if self.next_control >= FORMAT {
                    break;
                }
            };
            if self.next_control <= DEFINITION {
                if self.save_line != self.out_line || self.save_place != self.out_ptr
                {
                    if self.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.out_ptr += 1;
                    self.out_buf[self.out_ptr as usize] = 92;
                    if self.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.out_ptr += 1;
                    self.out_buf[self.out_ptr as usize] = 89;
                }
                self.save_line = self.out_line;
                self.save_place = self.out_ptr;
            }
            while self.next_control <= DEFINITION {
                self.stack_ptr = 0;
                self.set_cur_mode(OUTER);
                if self.next_control == DEFINITION {
                    self.tok_mem[self.tok_ptr as usize] = 92;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = 68;
                    self.tok_ptr += 1;
                    self.scrap_ptr += 1;
                    self.cat[self.scrap_ptr as usize] = INTRO as u8;
                    self.trans[self.scrap_ptr as usize] = self.text_ptr as u16;
                    self.text_ptr += 1;
                    self.tok_start[self.text_ptr as usize] = self.tok_ptr as u16;
                    self.next_control = self.get_next();
                    if self.next_control != IDENTIFIER {
                        if !self.phase_one {
                            self.term_out.write_ln();
                            self.term_out.write_text(b"! Improper macro definition");
                            self.error();
                        }
                    } else {
                        self.tok_mem[self.tok_ptr as usize] = (ID_FLAG
                            + self.id_lookup(NORMAL)) as u16;
                        self.tok_ptr += 1;
                        self.scrap_ptr += 1;
                        self.cat[self.scrap_ptr as usize] = MATH as u8;
                        self.trans[self.scrap_ptr as usize] = self.text_ptr as u16;
                        self.text_ptr += 1;
                        self.tok_start[self.text_ptr as usize] = self.tok_ptr as u16;
                    };
                    self.next_control = self.get_next();
                } else {
                    self.tok_mem[self.tok_ptr as usize] = 92;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = 70;
                    self.tok_ptr += 1;
                    self.scrap_ptr += 1;
                    self.cat[self.scrap_ptr as usize] = INTRO as u8;
                    self.trans[self.scrap_ptr as usize] = self.text_ptr as u16;
                    self.text_ptr += 1;
                    self.tok_start[self.text_ptr as usize] = self.tok_ptr as u16;
                    self.next_control = self.get_next();
                    if self.next_control == IDENTIFIER {
                        self.tok_mem[self.tok_ptr as usize] = (ID_FLAG
                            + self.id_lookup(NORMAL)) as u16;
                        self.tok_ptr += 1;
                        self.scrap_ptr += 1;
                        self.cat[self.scrap_ptr as usize] = MATH as u8;
                        self.trans[self.scrap_ptr as usize] = self.text_ptr as u16;
                        self.text_ptr += 1;
                        self.tok_start[self.text_ptr as usize] = self.tok_ptr as u16;
                        self.next_control = self.get_next();
                        if self.next_control == EQUIVALENCE_SIGN {
                            self.tok_mem[self.tok_ptr as usize] = 92;
                            self.tok_ptr += 1;
                            self.tok_mem[self.tok_ptr as usize] = 83;
                            self.tok_ptr += 1;
                            self.scrap_ptr += 1;
                            self.cat[self.scrap_ptr as usize] = MATH as u8;
                            self.trans[self.scrap_ptr as usize] = self.text_ptr as u16;
                            self.text_ptr += 1;
                            self.tok_start[self.text_ptr as usize] = self.tok_ptr
                                as u16;
                            self.next_control = self.get_next();
                            if self.next_control == IDENTIFIER {
                                self.tok_mem[self.tok_ptr as usize] = (ID_FLAG
                                    + self.id_lookup(NORMAL)) as u16;
                                self.tok_ptr += 1;
                                self.scrap_ptr += 1;
                                self.cat[self.scrap_ptr as usize] = MATH as u8;
                                self.trans[self.scrap_ptr as usize] = self.text_ptr as u16;
                                self.text_ptr += 1;
                                self.tok_start[self.text_ptr as usize] = self.tok_ptr
                                    as u16;
                                self.scrap_ptr += 1;
                                self.cat[self.scrap_ptr as usize] = SEMI as u8;
                                self.trans[self.scrap_ptr as usize] = 0;
                                self.next_control = self.get_next();
                            }
                        }
                    }
                    if self.scrap_ptr != 5 {
                        if !self.phase_one {
                            self.term_out.write_ln();
                            self.term_out.write_text(b"! Improper format definition");
                            self.error();
                        }
                    }
                };
                self.outer_parse();
                self.finish_pascal();
            }
            self.this_module = 0;
            if self.next_control <= MODULE_NAME {
                if self.save_line != self.out_line || self.save_place != self.out_ptr
                {
                    if self.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.out_ptr += 1;
                    self.out_buf[self.out_ptr as usize] = 92;
                    if self.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.out_ptr += 1;
                    self.out_buf[self.out_ptr as usize] = 89;
                }
                self.stack_ptr = 0;
                self.set_cur_mode(OUTER);
                if self.next_control == BEGIN_PASCAL {
                    self.next_control = self.get_next();
                } else {
                    self.this_module = self.cur_module;
                    loop {
                        self.next_control = self.get_next();
                        if self.next_control != 43 {
                            break;
                        }
                    };
                    if self.next_control != 61
                        && self.next_control != EQUIVALENCE_SIGN
                    {
                        if !self.phase_one {
                            self.term_out.write_ln();
                            self.term_out
                                .write_text(b"! You need an = sign after the section name");
                            self.error();
                        }
                    } else {
                        self.next_control = self.get_next();
                    };
                    if self.out_ptr > 1 {
                        if self.out_buf[self.out_ptr as usize] as i32 == 89
                            && self.out_buf[(self.out_ptr - 1) as usize] as i32 == 92
                        {
                            self.tok_mem[self.tok_ptr as usize] = BACKUP as u16;
                            self.tok_ptr += 1;
                        }
                    }
                    self.tok_mem[self.tok_ptr as usize] = (MOD_FLAG
                        + self.this_module) as u16;
                    self.tok_ptr += 1;
                    self.scrap_ptr += 1;
                    self.cat[self.scrap_ptr as usize] = MOD_SCRAP as u8;
                    self.trans[self.scrap_ptr as usize] = self.text_ptr as u16;
                    self.text_ptr += 1;
                    self.tok_start[self.text_ptr as usize] = self.tok_ptr as u16;
                    self.cur_xref = self.xref[self.this_module as usize] as i32;
                    if self.num(self.cur_xref) != self.module_count + DEF_FLAG {
                        self.tok_mem[self.tok_ptr as usize] = MATH_REL as u16;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = 43;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = 125;
                        self.tok_ptr += 1;
                        self.scrap_ptr += 1;
                        self.cat[self.scrap_ptr as usize] = MATH as u8;
                        self.trans[self.scrap_ptr as usize] = self.text_ptr as u16;
                        self.text_ptr += 1;
                        self.tok_start[self.text_ptr as usize] = self.tok_ptr as u16;
                        self.this_module = 0;
                    }
                    self.tok_mem[self.tok_ptr as usize] = 92;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = 83;
                    self.tok_ptr += 1;
                    self.scrap_ptr += 1;
                    self.cat[self.scrap_ptr as usize] = MATH as u8;
                    self.trans[self.scrap_ptr as usize] = self.text_ptr as u16;
                    self.text_ptr += 1;
                    self.tok_start[self.text_ptr as usize] = self.tok_ptr as u16;
                    self.tok_mem[self.tok_ptr as usize] = FORCE as u16;
                    self.tok_ptr += 1;
                    self.scrap_ptr += 1;
                    self.cat[self.scrap_ptr as usize] = SEMI as u8;
                    self.trans[self.scrap_ptr as usize] = self.text_ptr as u16;
                    self.text_ptr += 1;
                    self.tok_start[self.text_ptr as usize] = self.tok_ptr as u16;
                };
                while self.next_control <= MODULE_NAME {
                    self.outer_parse();
                    if self.next_control < MODULE_NAME {
                        if !self.phase_one {
                            self.term_out.write_ln();
                            self.term_out
                                .write_text(b"! You can't do that in Pascal text");
                            self.error();
                        }
                        self.next_control = self.get_next();
                    } else if self.next_control == MODULE_NAME {
                        self.tok_mem[self.tok_ptr as usize] = (MOD_FLAG
                            + self.cur_module) as u16;
                        self.tok_ptr += 1;
                        self.scrap_ptr += 1;
                        self.cat[self.scrap_ptr as usize] = MOD_SCRAP as u8;
                        self.trans[self.scrap_ptr as usize] = self.text_ptr as u16;
                        self.text_ptr += 1;
                        self.tok_start[self.text_ptr as usize] = self.tok_ptr as u16;
                        self.next_control = self.get_next();
                    }
                }
                self.finish_pascal();
            }
            if self.this_module > 0 {
                self.first_xref = self.xref[self.this_module as usize] as i32;
                self.this_xref = self.xlink(self.first_xref);
                if self.num(self.this_xref) > DEF_FLAG {
                    self.mid_xref = self.this_xref;
                    self.cur_xref = 0;
                    loop {
                        self.next_xref = self.xlink(self.this_xref);
                        self.set_xlink(self.this_xref, self.cur_xref);
                        self.cur_xref = self.this_xref;
                        self.this_xref = self.next_xref;
                        if self.num(self.this_xref) <= DEF_FLAG {
                            break;
                        }
                    };
                    self.set_xlink(self.first_xref, self.cur_xref);
                } else {
                    self.mid_xref = 0;
                };
                self.cur_xref = 0;
                while self.this_xref != 0 {
                    self.next_xref = self.xlink(self.this_xref);
                    self.set_xlink(self.this_xref, self.cur_xref);
                    self.cur_xref = self.this_xref;
                    self.this_xref = self.next_xref;
                }
                if self.mid_xref > 0 {
                    self.set_xlink(self.mid_xref, self.cur_xref);
                } else {
                    self.set_xlink(self.first_xref, self.cur_xref);
                };
                self.cur_xref = self.xlink(self.first_xref);
                self.footnote(DEF_FLAG);
                self.footnote(0);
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
            self.out_buf[self.out_ptr as usize] = 102;
            if self.out_ptr == LINE_LENGTH {
                self.break_out();
            }
            self.out_ptr += 1;
            self.out_buf[self.out_ptr as usize] = 105;
            self.finish_line();
            self.flush_buffer(0, false, false);
        }
    }
    /// §261
    pub fn main_program(&mut self, mut state: usize) {
        'machine0: loop {
            match state {
                0 => {
                    self.initialize();
                    self.term_out.write_text(b"This is WEAVE, Version 4.5");
                    self.term_out.write_ln();
                    self.id_loc = 10;
                    self.id_first = 7;
                    self.buffer[7] = 97;
                    self.buffer[8] = 110;
                    self.buffer[9] = 100;
                    self.cur_name = self.id_lookup(28);
                    self.id_first = 5;
                    self.buffer[5] = 97;
                    self.buffer[6] = 114;
                    self.buffer[7] = 114;
                    self.buffer[8] = 97;
                    self.buffer[9] = 121;
                    self.cur_name = self.id_lookup(ARRAY_LIKE);
                    self.id_first = 5;
                    self.buffer[5] = 98;
                    self.buffer[6] = 101;
                    self.buffer[7] = 103;
                    self.buffer[8] = 105;
                    self.buffer[9] = 110;
                    self.cur_name = self.id_lookup(BEGIN_LIKE);
                    self.id_first = 6;
                    self.buffer[6] = 99;
                    self.buffer[7] = 97;
                    self.buffer[8] = 115;
                    self.buffer[9] = 101;
                    self.cur_name = self.id_lookup(CASE_LIKE);
                    self.id_first = 5;
                    self.buffer[5] = 99;
                    self.buffer[6] = 111;
                    self.buffer[7] = 110;
                    self.buffer[8] = 115;
                    self.buffer[9] = 116;
                    self.cur_name = self.id_lookup(CONST_LIKE);
                    self.id_first = 7;
                    self.buffer[7] = 100;
                    self.buffer[8] = 105;
                    self.buffer[9] = 118;
                    self.cur_name = self.id_lookup(DIV_LIKE);
                    self.id_first = 8;
                    self.buffer[8] = 100;
                    self.buffer[9] = 111;
                    self.cur_name = self.id_lookup(DO_LIKE);
                    self.id_first = 4;
                    self.buffer[4] = 100;
                    self.buffer[5] = 111;
                    self.buffer[6] = 119;
                    self.buffer[7] = 110;
                    self.buffer[8] = 116;
                    self.buffer[9] = 111;
                    self.cur_name = self.id_lookup(TO_LIKE);
                    self.id_first = 6;
                    self.buffer[6] = 101;
                    self.buffer[7] = 108;
                    self.buffer[8] = 115;
                    self.buffer[9] = 101;
                    self.cur_name = self.id_lookup(ELSE_LIKE);
                    self.id_first = 7;
                    self.buffer[7] = 101;
                    self.buffer[8] = 110;
                    self.buffer[9] = 100;
                    self.cur_name = self.id_lookup(END_LIKE);
                    self.id_first = 6;
                    self.buffer[6] = 102;
                    self.buffer[7] = 105;
                    self.buffer[8] = 108;
                    self.buffer[9] = 101;
                    self.cur_name = self.id_lookup(ARRAY_LIKE);
                    self.id_first = 7;
                    self.buffer[7] = 102;
                    self.buffer[8] = 111;
                    self.buffer[9] = 114;
                    self.cur_name = self.id_lookup(FOR_LIKE);
                    self.id_first = 2;
                    self.buffer[2] = 102;
                    self.buffer[3] = 117;
                    self.buffer[4] = 110;
                    self.buffer[5] = 99;
                    self.buffer[6] = 116;
                    self.buffer[7] = 105;
                    self.buffer[8] = 111;
                    self.buffer[9] = 110;
                    self.cur_name = self.id_lookup(PROC_LIKE);
                    self.id_first = 6;
                    self.buffer[6] = 103;
                    self.buffer[7] = 111;
                    self.buffer[8] = 116;
                    self.buffer[9] = 111;
                    self.cur_name = self.id_lookup(GOTO_LIKE);
                    self.id_first = 8;
                    self.buffer[8] = 105;
                    self.buffer[9] = 102;
                    self.cur_name = self.id_lookup(IF_LIKE);
                    self.id_first = 8;
                    self.buffer[8] = 105;
                    self.buffer[9] = 110;
                    self.cur_name = self.id_lookup(30);
                    self.id_first = 5;
                    self.buffer[5] = 108;
                    self.buffer[6] = 97;
                    self.buffer[7] = 98;
                    self.buffer[8] = 101;
                    self.buffer[9] = 108;
                    self.cur_name = self.id_lookup(CONST_LIKE);
                    self.id_first = 7;
                    self.buffer[7] = 109;
                    self.buffer[8] = 111;
                    self.buffer[9] = 100;
                    self.cur_name = self.id_lookup(DIV_LIKE);
                    self.id_first = 7;
                    self.buffer[7] = 110;
                    self.buffer[8] = 105;
                    self.buffer[9] = 108;
                    self.cur_name = self.id_lookup(NIL_LIKE);
                    self.id_first = 7;
                    self.buffer[7] = 110;
                    self.buffer[8] = 111;
                    self.buffer[9] = 116;
                    self.cur_name = self.id_lookup(29);
                    self.id_first = 8;
                    self.buffer[8] = 111;
                    self.buffer[9] = 102;
                    self.cur_name = self.id_lookup(DO_LIKE);
                    self.id_first = 8;
                    self.buffer[8] = 111;
                    self.buffer[9] = 114;
                    self.cur_name = self.id_lookup(55);
                    self.id_first = 4;
                    self.buffer[4] = 112;
                    self.buffer[5] = 97;
                    self.buffer[6] = 99;
                    self.buffer[7] = 107;
                    self.buffer[8] = 101;
                    self.buffer[9] = 100;
                    self.cur_name = self.id_lookup(GOTO_LIKE);
                    self.id_first = 1;
                    self.buffer[1] = 112;
                    self.buffer[2] = 114;
                    self.buffer[3] = 111;
                    self.buffer[4] = 99;
                    self.buffer[5] = 101;
                    self.buffer[6] = 100;
                    self.buffer[7] = 117;
                    self.buffer[8] = 114;
                    self.buffer[9] = 101;
                    self.cur_name = self.id_lookup(PROC_LIKE);
                    self.id_first = 3;
                    self.buffer[3] = 112;
                    self.buffer[4] = 114;
                    self.buffer[5] = 111;
                    self.buffer[6] = 103;
                    self.buffer[7] = 114;
                    self.buffer[8] = 97;
                    self.buffer[9] = 109;
                    self.cur_name = self.id_lookup(PROC_LIKE);
                    self.id_first = 4;
                    self.buffer[4] = 114;
                    self.buffer[5] = 101;
                    self.buffer[6] = 99;
                    self.buffer[7] = 111;
                    self.buffer[8] = 114;
                    self.buffer[9] = 100;
                    self.cur_name = self.id_lookup(RECORD_LIKE);
                    self.id_first = 4;
                    self.buffer[4] = 114;
                    self.buffer[5] = 101;
                    self.buffer[6] = 112;
                    self.buffer[7] = 101;
                    self.buffer[8] = 97;
                    self.buffer[9] = 116;
                    self.cur_name = self.id_lookup(REPEAT_LIKE);
                    self.id_first = 7;
                    self.buffer[7] = 115;
                    self.buffer[8] = 101;
                    self.buffer[9] = 116;
                    self.cur_name = self.id_lookup(ARRAY_LIKE);
                    self.id_first = 6;
                    self.buffer[6] = 116;
                    self.buffer[7] = 104;
                    self.buffer[8] = 101;
                    self.buffer[9] = 110;
                    self.cur_name = self.id_lookup(DO_LIKE);
                    self.id_first = 8;
                    self.buffer[8] = 116;
                    self.buffer[9] = 111;
                    self.cur_name = self.id_lookup(TO_LIKE);
                    self.id_first = 6;
                    self.buffer[6] = 116;
                    self.buffer[7] = 121;
                    self.buffer[8] = 112;
                    self.buffer[9] = 101;
                    self.cur_name = self.id_lookup(CONST_LIKE);
                    self.id_first = 5;
                    self.buffer[5] = 117;
                    self.buffer[6] = 110;
                    self.buffer[7] = 116;
                    self.buffer[8] = 105;
                    self.buffer[9] = 108;
                    self.cur_name = self.id_lookup(UNTIL_LIKE);
                    self.id_first = 7;
                    self.buffer[7] = 118;
                    self.buffer[8] = 97;
                    self.buffer[9] = 114;
                    self.cur_name = self.id_lookup(VAR_LIKE);
                    self.id_first = 5;
                    self.buffer[5] = 119;
                    self.buffer[6] = 104;
                    self.buffer[7] = 105;
                    self.buffer[8] = 108;
                    self.buffer[9] = 101;
                    self.cur_name = self.id_lookup(FOR_LIKE);
                    self.id_first = 6;
                    self.buffer[6] = 119;
                    self.buffer[7] = 105;
                    self.buffer[8] = 116;
                    self.buffer[9] = 104;
                    self.cur_name = self.id_lookup(FOR_LIKE);
                    self.id_first = 3;
                    self.buffer[3] = 120;
                    self.buffer[4] = 99;
                    self.buffer[5] = 108;
                    self.buffer[6] = 97;
                    self.buffer[7] = 117;
                    self.buffer[8] = 115;
                    self.buffer[9] = 101;
                    self.cur_name = self.id_lookup(LOOP_LIKE);
                    self.phase_i();
                    self.phase_ii();
                    self.phase_three = true;
                    self.term_out.write_ln();
                    self.term_out.write_text(b"Writing the index...");
                    if self.change_exists {
                        self.finish_line();
                        self.k_module = 1;
                        if self.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.out_ptr += 1;
                        self.out_buf[self.out_ptr as usize] = 92;
                        if self.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.out_ptr += 1;
                        self.out_buf[self.out_ptr as usize] = 99;
                        if self.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.out_ptr += 1;
                        self.out_buf[self.out_ptr as usize] = 104;
                        if self.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.out_ptr += 1;
                        self.out_buf[self.out_ptr as usize] = 32;
                        while self.k_module < self.module_count {
                            if self.changed_module[self.k_module as usize] {
                                self.out_mod(self.k_module);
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
                            }
                            self.k_module += 1;
                        }
                        self.out_mod(self.k_module);
                        if self.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.out_ptr += 1;
                        self.out_buf[self.out_ptr as usize] = 46;
                    }
                    self.finish_line();
                    if self.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.out_ptr += 1;
                    self.out_buf[self.out_ptr as usize] = 92;
                    if self.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.out_ptr += 1;
                    self.out_buf[self.out_ptr as usize] = 105;
                    if self.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.out_ptr += 1;
                    self.out_buf[self.out_ptr as usize] = 110;
                    if self.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.out_ptr += 1;
                    self.out_buf[self.out_ptr as usize] = 120;
                    self.finish_line();
                    for i1 in 0..=255 {
                        self.c = i1;
                        self.bucket[self.c as usize] = 0;
                    }
                    for i2 in 0..=HASH_SIZE - 1 {
                        self.h = i2;
                        self.next_name = self.hash[self.h as usize] as i32;
                        while self.next_name != 0 {
                            self.cur_name = self.next_name;
                            self.next_name = self.link[self.cur_name as usize] as i32;
                            if self.xref[self.cur_name as usize] as i32 != 0 {
                                self.c = self
                                    .byte_mem[(self.cur_name % WW)
                                    as usize][self.byte_start[self.cur_name as usize] as i32
                                    as usize] as i32;
                                if self.c <= 90 && self.c >= 65 {
                                    self.c += 32;
                                }
                                self.blink[self.cur_name as usize] = self
                                    .bucket[self.c as usize] as i32 as u16;
                                self.bucket[self.c as usize] = self.cur_name as u16;
                            }
                        }
                    }
                    self.scrap_ptr = 0;
                    self.unbucket(1);
                    while self.scrap_ptr > 0 {
                        self.cur_depth = self.cat[self.scrap_ptr as usize] as i32;
                        if self
                            .blink[self.trans[self.scrap_ptr as usize] as i32 as usize]
                            as i32 == 0 || self.cur_depth == INFINITY
                        {
                            self.cur_name = self.trans[self.scrap_ptr as usize] as i32;
                            loop {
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
                                match self.ilk[self.cur_name as usize] as i32 {
                                    NORMAL => {
                                        if self.byte_start[(self.cur_name + WW) as usize] as i32
                                            - self.byte_start[self.cur_name as usize] as i32 == 1
                                        {
                                            if self.out_ptr == LINE_LENGTH {
                                                self.break_out();
                                            }
                                            self.out_ptr += 1;
                                            self.out_buf[self.out_ptr as usize] = 92;
                                            if self.out_ptr == LINE_LENGTH {
                                                self.break_out();
                                            }
                                            self.out_ptr += 1;
                                            self.out_buf[self.out_ptr as usize] = 124;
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
                                            self.out_buf[self.out_ptr as usize] = 92;
                                        };
                                    }
                                    ROMAN => {}
                                    WILDCARD => {
                                        if self.out_ptr == LINE_LENGTH {
                                            self.break_out();
                                        }
                                        self.out_ptr += 1;
                                        self.out_buf[self.out_ptr as usize] = 92;
                                        if self.out_ptr == LINE_LENGTH {
                                            self.break_out();
                                        }
                                        self.out_ptr += 1;
                                        self.out_buf[self.out_ptr as usize] = 57;
                                    }
                                    TYPEWRITER => {
                                        if self.out_ptr == LINE_LENGTH {
                                            self.break_out();
                                        }
                                        self.out_ptr += 1;
                                        self.out_buf[self.out_ptr as usize] = 92;
                                        if self.out_ptr == LINE_LENGTH {
                                            self.break_out();
                                        }
                                        self.out_ptr += 1;
                                        self.out_buf[self.out_ptr as usize] = 46;
                                    }
                                    _ => {
                                        if self.out_ptr == LINE_LENGTH {
                                            self.break_out();
                                        }
                                        self.out_ptr += 1;
                                        self.out_buf[self.out_ptr as usize] = 92;
                                        if self.out_ptr == LINE_LENGTH {
                                            self.break_out();
                                        }
                                        self.out_ptr += 1;
                                        self.out_buf[self.out_ptr as usize] = 38;
                                    }
                                };
                                self.out_name(self.cur_name);
                                self.this_xref = self.xref[self.cur_name as usize] as i32;
                                self.cur_xref = 0;
                                loop {
                                    self.next_xref = self.xlink(self.this_xref);
                                    self.set_xlink(self.this_xref, self.cur_xref);
                                    self.cur_xref = self.this_xref;
                                    self.this_xref = self.next_xref;
                                    if self.this_xref == 0 {
                                        break;
                                    }
                                };
                                loop {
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
                                    self.cur_val = self.num(self.cur_xref);
                                    if self.cur_val < DEF_FLAG {
                                        self.out_mod(self.cur_val);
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
                                        self.out_buf[self.out_ptr as usize] = 91;
                                        self.out_mod(self.cur_val - DEF_FLAG);
                                        if self.out_ptr == LINE_LENGTH {
                                            self.break_out();
                                        }
                                        self.out_ptr += 1;
                                        self.out_buf[self.out_ptr as usize] = 93;
                                    };
                                    self.cur_xref = self.xlink(self.cur_xref);
                                    if self.cur_xref == 0 {
                                        break;
                                    }
                                };
                                if self.out_ptr == LINE_LENGTH {
                                    self.break_out();
                                }
                                self.out_ptr += 1;
                                self.out_buf[self.out_ptr as usize] = 46;
                                self.finish_line();
                                self.cur_name = self.blink[self.cur_name as usize] as i32;
                                if self.cur_name == 0 {
                                    break;
                                }
                            };
                            self.scrap_ptr -= 1;
                        } else {
                            self.next_name = self.trans[self.scrap_ptr as usize] as i32;
                            loop {
                                self.cur_name = self.next_name;
                                self.next_name = self.blink[self.cur_name as usize] as i32;
                                self.cur_byte = self.byte_start[self.cur_name as usize]
                                    as i32 + self.cur_depth;
                                self.cur_bank = self.cur_name % WW;
                                if self.cur_byte
                                    == self.byte_start[(self.cur_name + WW) as usize] as i32
                                {
                                    self.c = 0;
                                } else {
                                    self.c = self
                                        .byte_mem[self.cur_bank as usize][self.cur_byte as usize]
                                        as i32;
                                    if self.c <= 90 && self.c >= 65 {
                                        self.c += 32;
                                    }
                                };
                                self.blink[self.cur_name as usize] = self
                                    .bucket[self.c as usize] as i32 as u16;
                                self.bucket[self.c as usize] = self.cur_name as u16;
                                if self.next_name == 0 {
                                    break;
                                }
                            };
                            self.scrap_ptr -= 1;
                            self.unbucket(self.cur_depth + 1);
                        };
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
                    self.out_buf[self.out_ptr as usize] = 102;
                    if self.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.out_ptr += 1;
                    self.out_buf[self.out_ptr as usize] = 105;
                    if self.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.out_ptr += 1;
                    self.out_buf[self.out_ptr as usize] = 110;
                    self.finish_line();
                    self.mod_print(self.root());
                    if self.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.out_ptr += 1;
                    self.out_buf[self.out_ptr as usize] = 92;
                    if self.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.out_ptr += 1;
                    self.out_buf[self.out_ptr as usize] = 99;
                    if self.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.out_ptr += 1;
                    self.out_buf[self.out_ptr as usize] = 111;
                    if self.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.out_ptr += 1;
                    self.out_buf[self.out_ptr as usize] = 110;
                    self.finish_line();
                    self.term_out.write_text(b"Done.");
                    if self.change_limit != 0 {
                        for i3 in 0..=self.change_limit - 1 {
                            self.ii = i3;
                            self.buffer[self.ii as usize] = self
                                .change_buffer[self.ii as usize] as i32 as u8;
                        }
                        self.limit = self.change_limit;
                        self.changing = true;
                        self.line = self.other_line;
                        self.loc = self.change_limit;
                        if !self.phase_one {
                            self.term_out.write_ln();
                            self.term_out
                                .write_text(b"! Change file entry did not match");
                            self.error();
                        }
                    }
                    state = 1;
                }
                _ => {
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
