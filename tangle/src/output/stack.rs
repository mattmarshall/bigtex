//! The stacks for output.
//!
//! Methods of [`Tangle`]:
//!
//! - [`push_level`](crate::Tangle::push_level): Suspends the current level.
//! - [`pop_level`](crate::Tangle::pop_level): Do this when `cur_byte` reaches `cur_end`.
//! - [`get_output`](crate::Tangle::get_output): Returns next token after macro expansion.
//!
//! # Stacks for output
//!
//! Part 9 of the book, §77 to §93.
//!
//! ## §77
//!
//! Let’s make sure that our data structures contain enough information to
//! produce the entire Pascal program as desired, by working next on the
//! algorithms that actually do produce that program.
//!
//! ## §78
//!
//! The output process uses a stack to keep track of what is going on at
//! different “levels” as the macros are being expanded.
//! Entries on this stack have five parts:
//!
//! - `end_field` is the [`tok_mem`] location where the replacement
//! text of a particular level will end;
//!
//! - `byte_field` is the [`tok_mem`] location from which the next token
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
//! the [`stack`] array. We call the current values [`cur_end`], [`cur_byte`],
//! [`cur_name`], [`cur_repl`], and [`cur_mod`].
//!
//! The global variable [`stack_ptr`] tells how many levels of output are
//! currently in progress. The end of all output occurs when the stack is
//! empty, i.e., when `stack_ptr=0`.
//!
//! ## §80
//!
//! It is convenient to keep a global variable `zo` equal to `cur_repl mod zz`.
//!
//! ## §81
//!
//! Parameters must also be stacked. They are placed in
//! [`tok_mem`] just above the other replacement texts, and dummy parameter
//! ‘names’ are placed in [`byte_start`] just after the other names.
//! The variables [`text_ptr`] and `tok_ptr[z]` essentially serve as parameter
//! stack pointers during the output phase, so there is no need for a separate
//! data structure to handle this problem.
//!
//! ## §82
//!
//! There is an implicit stack corresponding to meta-comments that are output
//! via `@{` and `@}`. But this stack need not be represented in detail,
//! because we only need to know whether it is empty or not. A global variable
//! [`brace_level`] tells how many items would be on this stack if it were present.
//!
//! ## §83
//!
//! To get the output process started, we will perform the following
//! initialization steps. We may assume that `text_link[0]` is nonzero, since it
//! points to the Pascal text in the first unnamed module that generates
//! code; if there are no such modules, there is nothing to output, and an
//! error message will have been generated before we do any of the initialization.
//!
//! ## §86
//!
//! The heart of the output procedure is the [`get_output`] routine, which produces
//! the next token of output that is not a reference to a macro. This procedure
//! handles all the stacking and unstacking that is necessary. It returns the
//! value [`number`] if the next output has a numeric value (the value of a
//! numeric macro or string), in which case [`cur_val`] has been set to the
//! number in question. The procedure also returns the value [`module_number`]
//! if the next output begins or ends the replacement text of some module,
//! in which case [`cur_val`] is that module’s number (if beginning) or the
//! negative of that value (if ending). And it returns the value [`identifier`]
//! if the next output is an identifier of length two or more, in which case
//! [`cur_val`] points to that identifier name.
//!
//! ## §88
//!
//! The user may have forgotten to give any Pascal text for a module name,
//! or the Pascal text may have been associated with a different name by mistake.
//!
//! ## §90
//!
//! We come now to the interesting part, the job of putting a parameter on
//! the parameter stack. First we pop the stack if necessary until getting to
//! a level that hasn’t ended. Then the next character must be a ‘`(`’;
//! and since parentheses are balanced on each level, the entire parameter must
//! be present, so we can copy it without difficulty.
//!
//! ## §91
//!
//! The [`pop_level`] routine undoes the effect of parameter-pushing when
//! a parameter macro is finished:
//!
//! ## §92
//!
//! When a parameter occurs in a replacement text, we treat it as a simple
//! macro in position (`name_ptr-1`):
//!
//! ## §93
//!
//! Similarly, a [`param`] token encountered as we copy a parameter is converted
//! into a simple macro call for `name_ptr-1`.
//! Some care is needed to handle cases like `macro``(#; print('#)'))`; the
//! `#` token will have been changed to [`param`] outside of strings, but we
//! still must distinguish ‘real’ parentheses from those in strings.
//!
//! [`brace_level`]: field@crate::output::stack::Stacks::brace_level
//! [`byte_start`]: field@crate::names::Names::byte_start
//! [`cur_byte`]: crate::output::stack::Stacks::cur_byte
//! [`cur_end`]: crate::output::stack::Stacks::cur_end
//! [`cur_mod`]: crate::output::stack::Stacks::cur_mod
//! [`cur_name`]: crate::output::stack::Stacks::cur_name
//! [`cur_repl`]: crate::output::stack::Stacks::cur_repl
//! [`cur_val`]: field@crate::output::stack::Stacks::cur_val
//! [`get_output`]: crate::Tangle::get_output
//! [`identifier`]: crate::output::stack::IDENTIFIER
//! [`module_number`]: crate::output::stack::MODULE_NUMBER
//! [`number`]: crate::output::stack::NUMBER
//! [`param`]: crate::tokens::PARAM
//! [`pop_level`]: crate::Tangle::pop_level
//! [`stack`]: field@crate::output::stack::Stacks::stack
//! [`stack_ptr`]: field@crate::output::stack::Stacks::stack_ptr
//! [`text_ptr`]: field@crate::tokens::Tokens::text_ptr
//! [`tok_mem`]: field@crate::tokens::Tokens::tok_mem

use crate::Tangle;
use crate::config::{FATAL_MESSAGE, MAX_NAMES, MAX_TEXTS, MAX_TOKS, STACK_SIZE};
use crate::errors::jump_out;
use crate::names::{NORMAL, NUMERIC, NamePointer, PARAMETRIC, SIMPLE, WW, ZZ};
use crate::tokens::PARAM;
use pascal_rt::{Zero, boxed, zero};

/// Code returned by [`get_output`] for identifiers.
///
/// §86
///
/// [`get_output`]: crate::Tangle::get_output
pub const IDENTIFIER: i32 = 130;

/// Code returned by [`get_output`] for module numbers.
///
/// §86
///
/// [`get_output`]: crate::Tangle::get_output
pub const MODULE_NUMBER: i32 = 129;

/// Code returned by [`get_output`] when next output is numeric.
///
/// §86
///
/// [`get_output`]: crate::Tangle::get_output
pub const NUMBER: i32 = 128;

/// §78
#[derive(Clone, Copy)]
pub struct OutputState {
    pub end_field: i32,
    pub byte_field: i32,
    pub name_field: NamePointer,
    pub repl_field: i32,
    pub mod_field: i32,
}

impl Zero for OutputState {
    fn zero() -> Self {
        OutputState {
            end_field: 0,
            byte_field: 0,
            name_field: NamePointer(0),
            repl_field: 0,
            mod_field: 0,
        }
    }
}

/// The stacks for output.
pub struct Stacks {
    /// [`cur_end`], [`cur_byte`], [`cur_name`], [`cur_repl`], [`cur_mod`].
    ///
    /// §79
    ///
    /// [`cur_byte`]: crate::output::stack::Stacks::cur_byte
    /// [`cur_end`]: crate::output::stack::Stacks::cur_end
    /// [`cur_mod`]: crate::output::stack::Stacks::cur_mod
    /// [`cur_name`]: crate::output::stack::Stacks::cur_name
    /// [`cur_repl`]: crate::output::stack::Stacks::cur_repl
    pub cur_state: OutputState,
    /// Info for non-current levels.
    ///
    /// §79
    pub stack: Box<[OutputState]>,
    /// First unused location in the output state stack.
    ///
    /// §79
    pub stack_ptr: i32,
    /// The segment of [`tok_mem`] from which output is coming.
    ///
    /// §80
    ///
    /// [`tok_mem`]: field@crate::tokens::Tokens::tok_mem
    pub zo: i32,
    /// Current depth of `@{…@}` nesting.
    ///
    /// §82
    pub brace_level: i32,
    /// Additional information corresponding to output token.
    ///
    /// §86
    pub cur_val: i32,
}

impl Default for Stacks {
    fn default() -> Self {
        Stacks {
            cur_state: zero(),
            stack: boxed(50),
            stack_ptr: 0,
            zo: 0,
            brace_level: 0,
            cur_val: 0,
        }
    }
}

impl Stacks {
    /// Current ending location in [`tok_mem`].
    ///
    /// §79
    ///
    /// [`tok_mem`]: field@crate::tokens::Tokens::tok_mem
    pub fn cur_end(&self) -> i32 {
        self.cur_state.end_field
    }

    /// Current ending location in [`tok_mem`].
    ///
    /// §79
    ///
    /// [`tok_mem`]: field@crate::tokens::Tokens::tok_mem
    pub fn set_cur_end(&mut self, v: i32) {
        self.cur_state.end_field = v;
    }

    /// Location of next output byte in [`tok_mem`].
    ///
    /// §79
    ///
    /// [`tok_mem`]: field@crate::tokens::Tokens::tok_mem
    pub fn cur_byte(&self) -> i32 {
        self.cur_state.byte_field
    }

    /// Location of next output byte in [`tok_mem`].
    ///
    /// §79
    ///
    /// [`tok_mem`]: field@crate::tokens::Tokens::tok_mem
    pub fn set_cur_byte(&mut self, v: i32) {
        self.cur_state.byte_field = v;
    }

    /// Pointer to current name being expanded.
    ///
    /// §79
    pub fn cur_name(&self) -> NamePointer {
        self.cur_state.name_field
    }

    /// Pointer to current name being expanded.
    ///
    /// §79
    pub fn set_cur_name(&mut self, v: NamePointer) {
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
}

/// # The stacks for output
///
/// See [`output::stack`](crate::output::stack).
impl Tangle {
    /// Suspends the current level.
    ///
    /// When the replacement text for name `p` is to be inserted into the output,
    /// the following subroutine is called to save the old level of output and get
    /// the new one going.
    ///
    /// §84
    pub fn push_level(&mut self, mut p: NamePointer) {
        if self.stacks.stack_ptr == STACK_SIZE {
            self.files.term_out.write_ln();
            self.files.term_out.write_text(b"! Sorry, ");
            self.files.term_out.write_text(b"stack");
            self.files.term_out.write_text(b" capacity exceeded");
            self.error();
            self.errors.history = FATAL_MESSAGE;
            jump_out();
        } else {
            self.stacks.stack[(self.stacks.stack_ptr - 1) as usize] = self
                .stacks
                .cur_state;
            self.stacks.stack_ptr += 1;
            self.stacks.set_cur_name(p);
            self.stacks.set_cur_repl(self.names.equiv[p.index()] as i32);
            self.stacks.zo = self.stacks.cur_repl() % ZZ;
            self.stacks
                .set_cur_byte(
                    self.tokens.tok_start[self.stacks.cur_repl() as usize] as i32,
                );
            self.stacks
                .set_cur_end(
                    self.tokens.tok_start[(self.stacks.cur_repl() + ZZ) as usize] as i32,
                );
            self.stacks.set_cur_mod(0);
        };
    }

    /// Do this when [`cur_byte`] reaches [`cur_end`].
    ///
    /// When we come to the end of a replacement text, the `pop_level` subroutine
    /// does the right thing: It either moves to the continuation of this replacement
    /// text or returns the state to the most recently stacked level. Part of this
    /// subroutine, which updates the parameter stack, will be given later when we
    /// study the parameter stack in more detail.
    ///
    /// §85
    ///
    /// [`cur_byte`]: crate::output::stack::Stacks::cur_byte
    /// [`cur_end`]: crate::output::stack::Stacks::cur_end
    pub fn pop_level(&mut self) {
        if self.tokens.text_link[self.stacks.cur_repl() as usize] as i32 == 0 {
            if self.names.ilk[self.stacks.cur_name().index()] as i32 == PARAMETRIC {
                self.names.name_ptr -= 1;
                self.tokens.text_ptr -= 1;
                self.tokens.z = self.tokens.text_ptr % ZZ;
                self.tokens.tok_ptr[self.tokens.z as usize] = self
                    .tokens
                    .tok_start[self.tokens.text_ptr as usize] as i32 as u16;
            }
        } else if (self.tokens.text_link[self.stacks.cur_repl() as usize] as i32)
            < MAX_TEXTS
        {
            self.stacks
                .set_cur_repl(
                    self.tokens.text_link[self.stacks.cur_repl() as usize] as i32,
                );
            self.stacks.zo = self.stacks.cur_repl() % ZZ;
            self.stacks
                .set_cur_byte(
                    self.tokens.tok_start[self.stacks.cur_repl() as usize] as i32,
                );
            self.stacks
                .set_cur_end(
                    self.tokens.tok_start[(self.stacks.cur_repl() + ZZ) as usize] as i32,
                );
            return;
        }
        self.stacks.stack_ptr -= 1;
        if self.stacks.stack_ptr > 0 {
            self.stacks.cur_state = self
                .stacks
                .stack[(self.stacks.stack_ptr - 1) as usize];
            self.stacks.zo = self.stacks.cur_repl() % ZZ;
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
                if self.stacks.stack_ptr == 0 {
                    a = 0;
                    break 'l31;
                }
                if self.stacks.cur_byte() == self.stacks.cur_end() {
                    self.stacks.cur_val = -self.stacks.cur_mod();
                    self.pop_level();
                    if self.stacks.cur_val == 0 {
                        continue 'l20_loop;
                    }
                    a = MODULE_NUMBER;
                    break 'l31;
                }
                a = self
                    .tokens
                    .tok_mem[self.stacks.zo as usize][self.stacks.cur_byte() as usize]
                    as i32;
                self.stacks.set_cur_byte(self.stacks.cur_byte() + 1);
                if a < 128 {
                    if a == PARAM {
                        self.push_level(self.names.name_ptr - 1);
                        continue 'l20_loop;
                    } else {
                        break 'l31;
                    };
                }
                a = (a - 128) * 256
                    + self
                        .tokens
                        .tok_mem[self.stacks.zo
                        as usize][self.stacks.cur_byte() as usize] as i32;
                self.stacks.set_cur_byte(self.stacks.cur_byte() + 1);
                if a < 10240 {
                    match self.names.ilk[a as usize] as i32 {
                        NORMAL => {
                            self.stacks.cur_val = a;
                            a = IDENTIFIER;
                        }
                        NUMERIC => {
                            self.stacks.cur_val = self.names.equiv[a as usize] as i32
                                - 32768;
                            a = NUMBER;
                        }
                        SIMPLE => {
                            self.push_level(NamePointer(a));
                            continue 'l20_loop;
                        }
                        PARAMETRIC => {
                            while self.stacks.cur_byte() == self.stacks.cur_end()
                                && self.stacks.stack_ptr > 0
                            {
                                self.pop_level();
                            }
                            if self.stacks.stack_ptr == 0
                                || self
                                    .tokens
                                    .tok_mem[self.stacks.zo
                                    as usize][self.stacks.cur_byte() as usize] as i32 != 40
                            {
                                self.files.term_out.write_ln();
                                self.files
                                    .term_out
                                    .write_text(b"! No parameter given for ");
                                self.print_id(NamePointer(a));
                                self.error();
                                continue 'l20_loop;
                            }
                            bal = 1;
                            self.stacks.set_cur_byte(self.stacks.cur_byte() + 1);
                            'l30: loop {
                                b = self
                                    .tokens
                                    .tok_mem[self.stacks.zo
                                    as usize][self.stacks.cur_byte() as usize] as i32;
                                self.stacks.set_cur_byte(self.stacks.cur_byte() + 1);
                                if b == PARAM {
                                    self.store_two_bytes((self.names.name_ptr + 32767).0);
                                } else {
                                    if b >= 128 {
                                        if self.tokens.tok_ptr[self.tokens.z as usize] as i32
                                            == MAX_TOKS
                                        {
                                            self.files.term_out.write_ln();
                                            self.files.term_out.write_text(b"! Sorry, ");
                                            self.files.term_out.write_text(b"token");
                                            self.files.term_out.write_text(b" capacity exceeded");
                                            self.error();
                                            self.errors.history = FATAL_MESSAGE;
                                            jump_out();
                                        }
                                        self
                                            .tokens
                                            .tok_mem[self.tokens.z
                                            as usize][self.tokens.tok_ptr[self.tokens.z as usize] as i32
                                            as usize] = b as u8;
                                        self.tokens.tok_ptr[self.tokens.z as usize] = (self
                                            .tokens
                                            .tok_ptr[self.tokens.z as usize] as i32 + 1) as u16;
                                        b = self
                                            .tokens
                                            .tok_mem[self.stacks.zo
                                            as usize][self.stacks.cur_byte() as usize] as i32;
                                        self.stacks.set_cur_byte(self.stacks.cur_byte() + 1);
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
                                                    if self.tokens.tok_ptr[self.tokens.z as usize] as i32
                                                        == MAX_TOKS
                                                    {
                                                        self.files.term_out.write_ln();
                                                        self.files.term_out.write_text(b"! Sorry, ");
                                                        self.files.term_out.write_text(b"token");
                                                        self.files.term_out.write_text(b" capacity exceeded");
                                                        self.error();
                                                        self.errors.history = FATAL_MESSAGE;
                                                        jump_out();
                                                    }
                                                    self
                                                        .tokens
                                                        .tok_mem[self.tokens.z
                                                        as usize][self.tokens.tok_ptr[self.tokens.z as usize] as i32
                                                        as usize] = b as u8;
                                                    self.tokens.tok_ptr[self.tokens.z as usize] = (self
                                                        .tokens
                                                        .tok_ptr[self.tokens.z as usize] as i32 + 1) as u16;
                                                    b = self
                                                        .tokens
                                                        .tok_mem[self.stacks.zo
                                                        as usize][self.stacks.cur_byte() as usize] as i32;
                                                    self.stacks.set_cur_byte(self.stacks.cur_byte() + 1);
                                                    if b == 39 {
                                                        break;
                                                    }
                                                };
                                            }
                                            _ => {}
                                        };
                                    };
                                    if self.tokens.tok_ptr[self.tokens.z as usize] as i32
                                        == MAX_TOKS
                                    {
                                        self.files.term_out.write_ln();
                                        self.files.term_out.write_text(b"! Sorry, ");
                                        self.files.term_out.write_text(b"token");
                                        self.files.term_out.write_text(b" capacity exceeded");
                                        self.error();
                                        self.errors.history = FATAL_MESSAGE;
                                        jump_out();
                                    }
                                    self
                                        .tokens
                                        .tok_mem[self.tokens.z
                                        as usize][self.tokens.tok_ptr[self.tokens.z as usize] as i32
                                        as usize] = b as u8;
                                    self.tokens.tok_ptr[self.tokens.z as usize] = (self
                                        .tokens
                                        .tok_ptr[self.tokens.z as usize] as i32 + 1) as u16;
                                };
                            };
                            self.names.equiv[self.names.name_ptr.index()] = self
                                .tokens
                                .text_ptr as u16;
                            self.names.ilk[self.names.name_ptr.index()] = SIMPLE as u16;
                            w = self.names.name_ptr.0 % WW;
                            k = self.names.byte_ptr[w as usize] as i32;
                            if self.names.name_ptr.0 > MAX_NAMES - WW {
                                self.files.term_out.write_ln();
                                self.files.term_out.write_text(b"! Sorry, ");
                                self.files.term_out.write_text(b"name");
                                self.files.term_out.write_text(b" capacity exceeded");
                                self.error();
                                self.errors.history = FATAL_MESSAGE;
                                jump_out();
                            }
                            self.names.byte_start[(self.names.name_ptr + WW).index()] = k
                                as u16;
                            self.names.name_ptr += 1;
                            if self.tokens.text_ptr > MAX_TEXTS - ZZ {
                                self.files.term_out.write_ln();
                                self.files.term_out.write_text(b"! Sorry, ");
                                self.files.term_out.write_text(b"text");
                                self.files.term_out.write_text(b" capacity exceeded");
                                self.error();
                                self.errors.history = FATAL_MESSAGE;
                                jump_out();
                            }
                            self.tokens.text_link[self.tokens.text_ptr as usize] = 0;
                            self
                                .tokens
                                .tok_start[(self.tokens.text_ptr + ZZ) as usize] = self
                                .tokens
                                .tok_ptr[self.tokens.z as usize] as i32 as u16;
                            self.tokens.text_ptr += 1;
                            self.tokens.z = self.tokens.text_ptr % ZZ;
                            self.push_level(NamePointer(a));
                            continue 'l20_loop;
                        }
                        _ => {
                            self.files.term_out.write_ln();
                            self.files.term_out.write_text(b"! This can't happen (");
                            self.files.term_out.write_text(b"output");
                            self.files.term_out.write_char(b')');
                            self.error();
                            self.errors.history = FATAL_MESSAGE;
                            jump_out();
                        }
                    };
                    break 'l31;
                }
                if a < 20480 {
                    a -= 10240;
                    if self.names.equiv[a as usize] as i32 != 0 {
                        self.push_level(NamePointer(a));
                    } else if a != 0 {
                        self.files.term_out.write_ln();
                        self.files.term_out.write_text(b"! Not present: <");
                        self.print_id(NamePointer(a));
                        self.files.term_out.write_char(b'>');
                        self.error();
                    }
                    continue 'l20_loop;
                }
                self.stacks.cur_val = a - 20480;
                a = MODULE_NUMBER;
                self.stacks.set_cur_mod(self.stacks.cur_val);
                break 'l20_loop;
            };
        };
        ret = a;
        ret
    }
}
