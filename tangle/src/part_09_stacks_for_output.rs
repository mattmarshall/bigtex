//! Part 9: Stacks for output
//!
//! # §77
//!
//! Let’s make sure that our data structures contain enough information to
//! produce the entire Pascal program as desired, by working next on the
//! algorithms that actually do produce that program.
//!
//! # §78
//!
//! The output process uses a stack to keep track of what is going on at
//! different “levels” as the macros are being expanded.
//! Entries on this stack have five parts:
//!
//! - `end_field` is the `tok_mem` location where the replacement
//! text of a particular level will end;
//!
//! - `byte_field` is the `tok_mem` location from which the next token
//! on a particular level will be read;
//!
//! - `name_field` points to the name corresponding to a particular level;
//!
//! - `repl_field` points to the replacement text currently being read
//! at a particular level;
//!
//! - `mod_field` is the module number, or zero if this is a macro.
//!
//! The current values of these five quantities are referred to
//! quite frequently, so they are stored in a separate place instead of in
//! the `stack` array. We call the current values `cur_end`, `cur_byte`,
//! `cur_name`, `cur_repl`, and `cur_mod`.
//!
//! The global variable `stack_ptr` tells how many levels of output are
//! currently in progress. The end of all output occurs when the stack is
//! empty, i.e., when `stack_ptr=0`.
//!
//! # §80
//!
//! It is convenient to keep a global variable `zo` equal to `cur_repl mod zz`.
//!
//! # §81
//!
//! Parameters must also be stacked. They are placed in
//! `tok_mem` just above the other replacement texts, and dummy parameter
//! ‘names’ are placed in `byte_start` just after the other names.
//! The variables `text_ptr` and `tok_ptr[z]` essentially serve as parameter
//! stack pointers during the output phase, so there is no need for a separate
//! data structure to handle this problem.
//!
//! # §82
//!
//! There is an implicit stack corresponding to meta-comments that are output
//! via `@{` and `@}`. But this stack need not be represented in detail,
//! because we only need to know whether it is empty or not. A global variable
//! `brace_level` tells how many items would be on this stack if it were present.
//!
//! # §83
//!
//! To get the output process started, we will perform the following
//! initialization steps. We may assume that `text_link[0]` is nonzero, since it
//! points to the Pascal text in the first unnamed module that generates
//! code; if there are no such modules, there is nothing to output, and an
//! error message will have been generated before we do any of the initialization.
//!
//! # §86
//!
//! The heart of the output procedure is the `get_output` routine, which produces
//! the next token of output that is not a reference to a macro. This procedure
//! handles all the stacking and unstacking that is necessary. It returns the
//! value `number` if the next output has a numeric value (the value of a
//! numeric macro or string), in which case `cur_val` has been set to the
//! number in question. The procedure also returns the value `module_number`
//! if the next output begins or ends the replacement text of some module,
//! in which case `cur_val` is that module’s number (if beginning) or the
//! negative of that value (if ending). And it returns the value `identifier`
//! if the next output is an identifier of length two or more, in which case
//! `cur_val` points to that identifier name.
//!
//! # §88
//!
//! The user may have forgotten to give any Pascal text for a module name,
//! or the Pascal text may have been associated with a different name by mistake.
//!
//! # §90
//!
//! We come now to the interesting part, the job of putting a parameter on
//! the parameter stack. First we pop the stack if necessary until getting to
//! a level that hasn’t ended. Then the next character must be a ‘`(`’;
//! and since parentheses are balanced on each level, the entire parameter must
//! be present, so we can copy it without difficulty.
//!
//! # §91
//!
//! The `pop_level` routine undoes the effect of parameter-pushing when
//! a parameter macro is finished:
//!
//! # §92
//!
//! When a parameter occurs in a replacement text, we treat it as a simple
//! macro in position (`name_ptr-1`):
//!
//! # §93
//!
//! Similarly, a `param` token encountered as we copy a parameter is converted
//! into a simple macro call for `name_ptr-1`.
//! Some care is needed to handle cases like `macro``(#; print('#)'))`; the
//! `#` token will have been changed to `param` outside of strings, but we
//! still must distinguish ‘real’ parentheses from those in strings.
use super::*;
/// Code returned by `get_output` for identifiers.
///
/// §86
pub const IDENTIFIER: i32 = 130;
/// Code returned by `get_output` for module numbers.
///
/// §86
pub const MODULE_NUMBER: i32 = 129;
/// Code returned by `get_output` when next output is numeric.
///
/// §86
pub const NUMBER: i32 = 128;
impl Tangle {
    /// Current ending location in `tok_mem`.
    ///
    /// §79
    pub fn cur_end(&self) -> i32 {
        self.cur_state.end_field
    }
    /// Current ending location in `tok_mem`.
    ///
    /// §79
    pub fn set_cur_end(&mut self, v: i32) {
        self.cur_state.end_field = v;
    }
    /// Location of next output byte in `tok_mem`.
    ///
    /// §79
    pub fn cur_byte(&self) -> i32 {
        self.cur_state.byte_field
    }
    /// Location of next output byte in `tok_mem`.
    ///
    /// §79
    pub fn set_cur_byte(&mut self, v: i32) {
        self.cur_state.byte_field = v;
    }
    /// Pointer to current name being expanded.
    ///
    /// §79
    pub fn cur_name(&self) -> i32 {
        self.cur_state.name_field
    }
    /// Pointer to current name being expanded.
    ///
    /// §79
    pub fn set_cur_name(&mut self, v: i32) {
        self.cur_state.name_field = v;
    }
    /// Pointer to current replacement text.
    ///
    /// §79
    pub fn cur_repl(&self) -> i32 {
        self.cur_state.repl_field
    }
    /// Pointer to current replacement text.
    ///
    /// §79
    pub fn set_cur_repl(&mut self, v: i32) {
        self.cur_state.repl_field = v;
    }
    /// Current module number being expanded.
    ///
    /// §79
    pub fn cur_mod(&self) -> i32 {
        self.cur_state.mod_field
    }
    /// Current module number being expanded.
    ///
    /// §79
    pub fn set_cur_mod(&mut self, v: i32) {
        self.cur_state.mod_field = v;
    }
    /// Suspends the current level.
    ///
    /// When the replacement text for name `p` is to be inserted into the output,
    /// the following subroutine is called to save the old level of output and get
    /// the new one going.
    ///
    /// §84
    pub fn push_level(&mut self, mut p: i32) {
        if self.stack_ptr == STACK_SIZE {
            self.term_out.write_ln();
            self.term_out.write_text(b"! Sorry, ");
            self.term_out.write_text(b"stack");
            self.term_out.write_text(b" capacity exceeded");
            self.error();
            self.history = FATAL_MESSAGE;
            self.jump_out();
        } else {
            self.stack[(self.stack_ptr - 1) as usize] = self.cur_state;
            self.stack_ptr += 1;
            self.set_cur_name(p);
            self.set_cur_repl(self.equiv[p as usize] as i32);
            self.zo = self.cur_repl() % ZZ;
            self.set_cur_byte(self.tok_start[self.cur_repl() as usize] as i32);
            self.set_cur_end(self.tok_start[(self.cur_repl() + ZZ) as usize] as i32);
            self.set_cur_mod(0);
        };
    }
    /// Do this when `cur_byte` reaches `cur_end`.
    ///
    /// When we come to the end of a replacement text, the `pop_level` subroutine
    /// does the right thing: It either moves to the continuation of this replacement
    /// text or returns the state to the most recently stacked level. Part of this
    /// subroutine, which updates the parameter stack, will be given later when we
    /// study the parameter stack in more detail.
    ///
    /// §85
    pub fn pop_level(&mut self) {
        if self.text_link[self.cur_repl() as usize] as i32 == 0 {
            if self.ilk[self.cur_name() as usize] as i32 == PARAMETRIC {
                self.name_ptr -= 1;
                self.text_ptr -= 1;
                self.z = self.text_ptr % ZZ;
                self.tok_ptr[self.z as usize] = self
                    .tok_start[self.text_ptr as usize] as i32 as u16;
            }
        } else if (self.text_link[self.cur_repl() as usize] as i32) < MAX_TEXTS {
            self.set_cur_repl(self.text_link[self.cur_repl() as usize] as i32);
            self.zo = self.cur_repl() % ZZ;
            self.set_cur_byte(self.tok_start[self.cur_repl() as usize] as i32);
            self.set_cur_end(self.tok_start[(self.cur_repl() + ZZ) as usize] as i32);
            return;
        }
        self.stack_ptr -= 1;
        if self.stack_ptr > 0 {
            self.cur_state = self.stack[(self.stack_ptr - 1) as usize];
            self.zo = self.cur_repl() % ZZ;
        }
    }
    /// Returns next token after macro expansion.
    ///
    /// If `get_output` finds that no more output remains, it returns the value zero.
    ///
    /// §87
    pub fn get_output(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut bal: i32 = 0;
        let mut k: i32 = 0;
        let mut w: i32 = 0;
        'l31: {
            'l20_loop: loop {
                if self.stack_ptr == 0 {
                    a = 0;
                    break 'l31;
                }
                if self.cur_byte() == self.cur_end() {
                    self.cur_val = -self.cur_mod();
                    self.pop_level();
                    if self.cur_val == 0 {
                        continue 'l20_loop;
                    }
                    a = MODULE_NUMBER;
                    break 'l31;
                }
                a = self.tok_mem[self.zo as usize][self.cur_byte() as usize] as i32;
                self.set_cur_byte(self.cur_byte() + 1);
                if a < 128 {
                    if a == PARAM {
                        self.push_level(self.name_ptr - 1);
                        continue 'l20_loop;
                    } else {
                        break 'l31;
                    };
                }
                a = (a - 128) * 256
                    + self.tok_mem[self.zo as usize][self.cur_byte() as usize]
                        as i32;
                self.set_cur_byte(self.cur_byte() + 1);
                if a < 10240 {
                    match self.ilk[a as usize] as i32 {
                        NORMAL => {
                            self.cur_val = a;
                            a = IDENTIFIER;
                        }
                        NUMERIC => {
                            self.cur_val = self.equiv[a as usize] as i32 - 32768;
                            a = NUMBER;
                        }
                        SIMPLE => {
                            self.push_level(a);
                            continue 'l20_loop;
                        }
                        PARAMETRIC => {
                            while self.cur_byte() == self.cur_end()
                                && self.stack_ptr > 0
                            {
                                self.pop_level();
                            }
                            if self.stack_ptr == 0
                                || self.tok_mem[self.zo as usize][self.cur_byte() as usize]
                                    as i32 != 40
                            {
                                self.term_out.write_ln();
                                self.term_out.write_text(b"! No parameter given for ");
                                self.print_id(a);
                                self.error();
                                continue 'l20_loop;
                            }
                            bal = 1;
                            self.set_cur_byte(self.cur_byte() + 1);
                            'l30: loop {
                                b = self.tok_mem[self.zo as usize][self.cur_byte() as usize]
                                    as i32;
                                self.set_cur_byte(self.cur_byte() + 1);
                                if b == PARAM {
                                    self.store_two_bytes(self.name_ptr + 32767);
                                } else {
                                    if b >= 128 {
                                        if self.tok_ptr[self.z as usize] as i32 == MAX_TOKS {
                                            self.term_out.write_ln();
                                            self.term_out.write_text(b"! Sorry, ");
                                            self.term_out.write_text(b"token");
                                            self.term_out.write_text(b" capacity exceeded");
                                            self.error();
                                            self.history = FATAL_MESSAGE;
                                            self.jump_out();
                                        }
                                        self
                                            .tok_mem[self.z
                                            as usize][self.tok_ptr[self.z as usize] as i32 as usize] = b
                                            as u8;
                                        self.tok_ptr[self.z as usize] = (self
                                            .tok_ptr[self.z as usize] as i32 + 1) as u16;
                                        b = self.tok_mem[self.zo as usize][self.cur_byte() as usize]
                                            as i32;
                                        self.set_cur_byte(self.cur_byte() + 1);
                                    } else {
                                        match b {
                                            40 => {
                                                bal += 1;
                                            }
                                            41 => {
                                                bal -= 1;
                                                if bal == 0 {
                                                    break 'l30;
                                                }
                                            }
                                            39 => {
                                                loop {
                                                    if self.tok_ptr[self.z as usize] as i32 == MAX_TOKS {
                                                        self.term_out.write_ln();
                                                        self.term_out.write_text(b"! Sorry, ");
                                                        self.term_out.write_text(b"token");
                                                        self.term_out.write_text(b" capacity exceeded");
                                                        self.error();
                                                        self.history = FATAL_MESSAGE;
                                                        self.jump_out();
                                                    }
                                                    self
                                                        .tok_mem[self.z
                                                        as usize][self.tok_ptr[self.z as usize] as i32 as usize] = b
                                                        as u8;
                                                    self.tok_ptr[self.z as usize] = (self
                                                        .tok_ptr[self.z as usize] as i32 + 1) as u16;
                                                    b = self.tok_mem[self.zo as usize][self.cur_byte() as usize]
                                                        as i32;
                                                    self.set_cur_byte(self.cur_byte() + 1);
                                                    if b == 39 {
                                                        break;
                                                    }
                                                };
                                            }
                                            _ => {}
                                        };
                                    };
                                    if self.tok_ptr[self.z as usize] as i32 == MAX_TOKS {
                                        self.term_out.write_ln();
                                        self.term_out.write_text(b"! Sorry, ");
                                        self.term_out.write_text(b"token");
                                        self.term_out.write_text(b" capacity exceeded");
                                        self.error();
                                        self.history = FATAL_MESSAGE;
                                        self.jump_out();
                                    }
                                    self
                                        .tok_mem[self.z
                                        as usize][self.tok_ptr[self.z as usize] as i32 as usize] = b
                                        as u8;
                                    self.tok_ptr[self.z as usize] = (self
                                        .tok_ptr[self.z as usize] as i32 + 1) as u16;
                                };
                            };
                            self.equiv[self.name_ptr as usize] = self.text_ptr as u16;
                            self.ilk[self.name_ptr as usize] = SIMPLE as u16;
                            w = self.name_ptr % WW;
                            k = self.byte_ptr[w as usize] as i32;
                            if self.name_ptr > MAX_NAMES - WW {
                                self.term_out.write_ln();
                                self.term_out.write_text(b"! Sorry, ");
                                self.term_out.write_text(b"name");
                                self.term_out.write_text(b" capacity exceeded");
                                self.error();
                                self.history = FATAL_MESSAGE;
                                self.jump_out();
                            }
                            self.byte_start[(self.name_ptr + WW) as usize] = k as u16;
                            self.name_ptr += 1;
                            if self.text_ptr > MAX_TEXTS - ZZ {
                                self.term_out.write_ln();
                                self.term_out.write_text(b"! Sorry, ");
                                self.term_out.write_text(b"text");
                                self.term_out.write_text(b" capacity exceeded");
                                self.error();
                                self.history = FATAL_MESSAGE;
                                self.jump_out();
                            }
                            self.text_link[self.text_ptr as usize] = 0;
                            self.tok_start[(self.text_ptr + ZZ) as usize] = self
                                .tok_ptr[self.z as usize] as i32 as u16;
                            self.text_ptr += 1;
                            self.z = self.text_ptr % ZZ;
                            self.push_level(a);
                            continue 'l20_loop;
                        }
                        _ => {
                            self.term_out.write_ln();
                            self.term_out.write_text(b"! This can't happen (");
                            self.term_out.write_text(b"output");
                            self.term_out.write_char(b')');
                            self.error();
                            self.history = FATAL_MESSAGE;
                            self.jump_out();
                        }
                    };
                    break 'l31;
                }
                if a < 20480 {
                    a -= 10240;
                    if self.equiv[a as usize] as i32 != 0 {
                        self.push_level(a);
                    } else if a != 0 {
                        self.term_out.write_ln();
                        self.term_out.write_text(b"! Not present: <");
                        self.print_id(a);
                        self.term_out.write_char(b'>');
                        self.error();
                    }
                    continue 'l20_loop;
                }
                self.cur_val = a - 20480;
                a = MODULE_NUMBER;
                self.set_cur_mod(self.cur_val);
                break 'l20_loop;
            };
        };
        ret = a;
        ret
    }
}
