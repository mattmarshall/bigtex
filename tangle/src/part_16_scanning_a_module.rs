//! Part 16: Scanning a module
//!
//! # §171
//!
//! The `scan_module` procedure starts when ‘`@`’ or ‘`@*`’ has been
//! sensed in the input, and it proceeds until the end of that module.  It
//! uses `module_count` to keep track of the current module number; with luck,
//! `WEAVE` and `TANGLE` will both assign the same numbers to modules.
use super::*;
impl Tangle {
    /// The top level of `scan_module` is trivial.
    ///
    /// §172
    pub fn scan_module(&mut self) {
        let mut p: i32 = 0;
        self.module_count += 1;
        self.next_control = 0;
        'l30: loop {
            'l22_loop: loop {
                while self.next_control <= FORMAT {
                    self.next_control = self.skip_ahead();
                    if self.next_control == MODULE_NAME {
                        self.loc -= 2;
                        self.next_control = self.get_next();
                    }
                }
                if self.next_control != DEFINITION {
                    break 'l30;
                }
                self.next_control = self.get_next();
                if self.next_control != IDENTIFIER {
                    self.term_out.write_ln();
                    self.term_out
                        .write_text(b"! Definition flushed, must start with ");
                    self.term_out.write_text(b"identifier of length > 1");
                    self.error();
                    continue 'l22_loop;
                }
                self.next_control = self.get_next();
                if self.next_control == 61 {
                    let t0 = self.id_lookup(NUMERIC);
                    self.scan_numeric(t0);
                    continue 'l22_loop;
                } else if self.next_control == EQUIVALENCE_SIGN {
                    self.define_macro(SIMPLE);
                    continue 'l22_loop;
                } else if self.next_control == 40 {
                    self.next_control = self.get_next();
                    if self.next_control == 35 {
                        self.next_control = self.get_next();
                        if self.next_control == 41 {
                            self.next_control = self.get_next();
                            if self.next_control == 61 {
                                self.term_out.write_ln();
                                self.term_out.write_text(b"! Use == for macros");
                                self.error();
                                self.next_control = EQUIVALENCE_SIGN;
                            }
                            if self.next_control == EQUIVALENCE_SIGN {
                                self.define_macro(PARAMETRIC);
                                continue 'l22_loop;
                            }
                        }
                    }
                }
                self.term_out.write_ln();
                self.term_out
                    .write_text(b"! Definition flushed since it starts badly");
                self.error();
                break 'l22_loop;
            };
        };
        match self.next_control {
            BEGIN_PASCAL => {
                p = 0;
            }
            MODULE_NAME => {
                p = self.cur_module;
                loop {
                    self.next_control = self.get_next();
                    if self.next_control != 43 {
                        break;
                    }
                };
                if self.next_control != 61 && self.next_control != EQUIVALENCE_SIGN {
                    self.term_out.write_ln();
                    self.term_out
                        .write_text(b"! Pascal text flushed, = sign is missing");
                    self.error();
                    loop {
                        self.next_control = self.skip_ahead();
                        if self.next_control == NEW_MODULE {
                            break;
                        }
                    };
                    return;
                }
            }
            _ => {
                return;
            }
        };
        self.store_two_bytes(53248 + self.module_count);
        self.scan_repl(MODULE_NAME);
        if p == 0 {
            self.text_link[self.last_unnamed as usize] = self.cur_repl_text as u16;
            self.last_unnamed = self.cur_repl_text;
        } else if self.equiv[p as usize] as i32 == 0 {
            self.equiv[p as usize] = self.cur_repl_text as u16;
        } else {
            p = self.equiv[p as usize] as i32;
            while (self.text_link[p as usize] as i32) < MAX_TEXTS {
                p = self.text_link[p as usize] as i32;
            }
            self.text_link[p as usize] = self.cur_repl_text as u16;
        };
        self.text_link[self.cur_repl_text as usize] = MAX_TEXTS as u16;
    }
}
