//! Output of tokens.
//!
//! Methods of [`Weave`]:
//!
//! - [`push_level`](crate::Weave::push_level): Suspends the current level.
//! - [`get_output`](crate::Weave::get_output): Returns the next token of output.
//! - [`output_pascal`](crate::Weave::output_pascal): Outputs the current token list.
//! - [`make_output`](crate::Weave::make_output): Outputs the equivalents of tokens.
//!
//! # Output of tokens
//!
//! Part 17 of the book, §200 to §217.
//!
//! ## §200
//!
//! So far our programs have only built up multi-layered token lists in
//! `WEAVE`’s internal memory; we have to figure out how to get them into
//! the desired final form. The job of converting token lists to characters in
//! the TeX output file is not difficult, although it is an implicitly
//! recursive process. Four main considerations had to be kept in mind when
//! this part of `WEAVE` was designed.  (a) There are two modes of output:
//! [`outer`] mode, which translates tokens like [`force`] into line-breaking
//! control sequences, and [`inner`] mode, which ignores them except that blank
//! spaces take the place of line breaks. (b) The [`cancel`] instruction applies
//! to adjacent token or tokens that are output, and this cuts across levels
//! of recursion since ‘[`cancel`]’ occurs at the beginning or end of a token
//! list on one level. (c) The TeX output file will be semi-readable if line
//! breaks are inserted after the result of tokens like [`break_space`] and
//! [`force`].  (d) The final line break should be suppressed, and there should
//! be no [`force`] token output immediately after ‘`\Y\P`’.
//!
//! ## §201
//!
//! The output process uses a stack to keep track of what is going on at
//! different “levels” as the token lists are being written out. Entries on
//! this stack have three parts:
//!
//! - `end_field` is the [`tok_mem`] location where the token list of a
//! particular level will end;
//!
//! - `tok_field` is the [`tok_mem`] location from which the next token
//! on a particular level will be read;
//!
//! - `mode_field` is the current mode, either [`inner`] or [`outer`].
//!
//! The current values of these quantities are referred to
//! quite frequently, so they are stored in a separate place instead of in the
//! [`stack`] array. We call the current values [`cur_end`], [`cur_tok`], and
//! [`cur_mode`].
//!
//! The global variable [`stack_ptr`] tells how many levels of output are
//! currently in progress. The end of output occurs when an [`end_translation`]
//! token is found, so the stack is never empty except when we first begin the
//! output process.
//!
//! ## §205
//!
//! Conversely, the `pop_level` routine restores the conditions that were in
//! force when the current level was begun. This subroutine will never be
//! called when `stack_ptr=1`. It is so simple, we declare it as a macro:
//!
//! ## §209
//!
//! An identifier of length one does not have to be enclosed in braces, and it
//! looks slightly better if set in a math-italic font instead of a (slightly
//! narrower) text-italic font. Thus we output ‘`\|a`’ but
//! ‘`\\{aa}`’.
//!
//! ## §211
//!
//! The current mode does not affect the behavior of `WEAVE`’s output routine
//! except when we are outputting control tokens.
//!
//! ## §212
//!
//! If several of the tokens [`break_space`], [`force`], [`big_force`] occur in a
//! row, possibly mixed with blank spaces (which are ignored),
//! the largest one is used. A line break also occurs in the output file,
//! except at the very end of the translation. The very first line break
//! is suppressed (i.e., a line break that follows ‘`\Y\P`’).
//!
//! ## §213
//!
//! The remaining part of [`make_output`] is somewhat more complicated. When we
//! output a module name, we may need to enter the parsing and translation
//! routines, since the name may contain Pascal code embedded in
//! `|…|` constructions. This Pascal code is placed at the end of the active
//! input buffer and the translation process uses the end of the active
//! [`tok_mem`] area.
//!
//! ## §216
//!
//! The Pascal text enclosed in `|…|` should not contain ‘`|`’ characters,
//! except within strings. We put a ‘`|`’ at the front of the buffer, so that an
//! error message that displays the whole buffer will look a little bit sensible.
//! The variable `string_delimiter` is zero outside of strings, otherwise it
//! equals the delimiter that began the string being copied.
//!
//! [`big_force`]: crate::parser::BIG_FORCE
//! [`break_space`]: crate::parser::BREAK_SPACE
//! [`cancel`]: crate::parser::CANCEL
//! [`cur_end`]: crate::output::tokens::Stacks::cur_end
//! [`cur_mode`]: crate::output::tokens::Stacks::cur_mode
//! [`cur_tok`]: crate::output::tokens::Stacks::cur_tok
//! [`end_translation`]: crate::parser::END_TRANSLATION
//! [`force`]: crate::parser::FORCE
//! [`inner`]: crate::output::tokens::INNER
//! [`make_output`]: crate::Weave::make_output
//! [`outer`]: crate::output::tokens::OUTER
//! [`stack`]: field@crate::output::tokens::Stacks::stack
//! [`stack_ptr`]: field@crate::output::tokens::Stacks::stack_ptr
//! [`tok_mem`]: field@crate::names::Names::tok_mem

use crate::Weave;
use crate::config::{ERROR_MESSAGE, FATAL_MESSAGE, LINE_LENGTH, LONG_BUF_SIZE, STACK_SIZE};
use crate::errors::jump_out;
use crate::names::{DEF_FLAG, NamePointer, TextPointer, WW, XrefNumber};
use crate::input::lexer::IDENTIFIER;
use crate::phases::one::NextControl;
use crate::parser::*;
use crate::parser::productions::ID_FLAG;
use crate::parser::scraps::Exit;
use pascal_rt::{Zero, boxed, zero};

/// Value of `mode` for Pascal texts within TeX texts.
///
/// §201
pub const INNER: i32 = 0;

/// Returned by [`get_output`] for module names.
///
/// §206
///
/// [`get_output`]: crate::Weave::get_output
pub const MOD_NAME: i32 = 128;

/// Value of `mode` for Pascal texts in modules.
///
/// §201
pub const OUTER: i32 = 1;

/// Returned by [`get_output`] for reserved words.
///
/// §206
///
/// [`get_output`]: crate::Weave::get_output
pub const RES_WORD: i32 = 129;

/// §201
#[derive(Clone, Copy)]
pub struct OutputState {
    pub end_field: i32,
    pub tok_field: i32,
    pub mode_field: i32,
}

impl Zero for OutputState {
    fn zero() -> Self {
        OutputState {
            end_field: 0,
            tok_field: 0,
            mode_field: 0,
        }
    }
}

/// Output of tokens.
pub struct Stacks {
    /// [`cur_end`], [`cur_tok`], [`cur_mode`].
    ///
    /// §202
    ///
    /// [`cur_end`]: crate::output::tokens::Stacks::cur_end
    /// [`cur_mode`]: crate::output::tokens::Stacks::cur_mode
    /// [`cur_tok`]: crate::output::tokens::Stacks::cur_tok
    pub cur_state: OutputState,
    /// Info for non-current levels.
    ///
    /// §202
    pub stack: Box<[OutputState]>,
    /// First unused location in the output state stack.
    ///
    /// §202
    pub stack_ptr: i32,
}

impl Default for Stacks {
    fn default() -> Self {
        Stacks {
            cur_state: zero(),
            stack: boxed(2000),
            stack_ptr: 0,
        }
    }
}

impl Stacks {
    /// Current ending location in [`tok_mem`].
    ///
    /// §202
    ///
    /// [`tok_mem`]: field@crate::names::Names::tok_mem
    pub fn cur_end(&self) -> i32 {
        self.cur_state.end_field
    }

    /// Current ending location in [`tok_mem`].
    ///
    /// §202
    ///
    /// [`tok_mem`]: field@crate::names::Names::tok_mem
    pub fn set_cur_end(&mut self, v: i32) {
        self.cur_state.end_field = v;
    }

    /// Location of next output token in [`tok_mem`].
    ///
    /// §202
    ///
    /// [`tok_mem`]: field@crate::names::Names::tok_mem
    pub fn cur_tok(&self) -> i32 {
        self.cur_state.tok_field
    }

    /// Location of next output token in [`tok_mem`].
    ///
    /// §202
    ///
    /// [`tok_mem`]: field@crate::names::Names::tok_mem
    pub fn set_cur_tok(&mut self, v: i32) {
        self.cur_state.tok_field = v;
    }

    /// Current mode of interpretation.
    ///
    /// §202
    pub fn cur_mode(&self) -> i32 {
        self.cur_state.mode_field
    }

    /// Current mode of interpretation.
    ///
    /// §202
    pub fn set_cur_mode(&mut self, v: i32) {
        self.cur_state.mode_field = v;
    }
}

/// # Output of tokens
///
/// See [`output::tokens`](crate::output::tokens).
impl Weave {
    /// Suspends the current level.
    ///
    /// To insert token-list `p` into the output, the `push_level` subroutine
    /// is called; it saves the old level of output and gets a new one going.
    /// The value of [`cur_mode`] is not changed.
    ///
    /// §204
    ///
    /// [`cur_mode`]: crate::output::tokens::Stacks::cur_mode
    pub fn push_level(&mut self, mut p: TextPointer) -> Result<(), Exit> {
        if self.stacks.stack_ptr == STACK_SIZE {
            self.files.term_out.write_ln();
            self.files.term_out.write_text(b"! Sorry, ");
            self.files.term_out.write_text(b"stack");
            self.files.term_out.write_text(b" capacity exceeded");
            self.error();
            self.errors.history = FATAL_MESSAGE;
            jump_out()?;
        } else {
            if self.stacks.stack_ptr > 0 {
                self.stacks.stack[(self.stacks.stack_ptr - 1) as usize] = self
                    .stacks
                    .cur_state;
            }
            self.stacks.stack_ptr += 1;
            self.stacks.set_cur_tok(self.names.tok_start[p.index()] as i32);
            self.stacks.set_cur_end(self.names.tok_start[(p + 1).index()] as i32);
        };
        Ok(())
    }

    /// Returns the next token of output.
    ///
    /// The `get_output` function returns the next byte of output that is not a
    /// reference to a token list. It returns the values [`identifier`] or [`res_word`]
    /// or [`mod_name`] if the next token is to be an identifier (typeset in
    /// italics), a reserved word (typeset in boldface) or a module name (typeset
    /// by a complex routine that might generate additional levels of output).
    /// In these cases [`cur_name`] points to the identifier or module name in
    /// question.
    ///
    /// §206
    ///
    /// [`cur_name`]: field@crate::names::reserved::Reserved::cur_name
    /// [`identifier`]: crate::input::lexer::IDENTIFIER
    /// [`mod_name`]: crate::output::tokens::MOD_NAME
    /// [`res_word`]: crate::output::tokens::RES_WORD
    pub fn get_output(&mut self) -> Result<i32, Exit> {
        let mut ret: i32 = 0;
        let mut a: i32 = 0;
        'l20_loop: loop {
            while self.stacks.cur_tok() == self.stacks.cur_end() {
                self.stacks.stack_ptr -= 1;
                self.stacks.cur_state = self
                    .stacks
                    .stack[(self.stacks.stack_ptr - 1) as usize];
            }
            a = self.names.tok_mem[self.stacks.cur_tok() as usize] as i32;
            self.stacks.set_cur_tok(self.stacks.cur_tok() + 1);
            if a >= 256 {
                self.reserved.cur_name = NamePointer(a % ID_FLAG);
                match a / ID_FLAG {
                    2 => {
                        a = RES_WORD;
                    }
                    3 => {
                        a = MOD_NAME;
                    }
                    4 => {
                        self.push_level(TextPointer(self.reserved.cur_name.0))?;
                        continue 'l20_loop;
                    }
                    5 => {
                        self.push_level(TextPointer(self.reserved.cur_name.0))?;
                        self.stacks.set_cur_mode(INNER);
                        continue 'l20_loop;
                    }
                    _ => {
                        a = IDENTIFIER.0;
                    }
                };
            }
            ret = a;
            break 'l20_loop;
        };
        Ok(ret)
    }

    /// Outputs the current token list.
    ///
    /// The real work associated with token output is done by [`make_output`].
    /// This procedure appends an [`end_translation`] token to the current token list,
    /// and then it repeatedly calls [`get_output`] and feeds characters to the output
    /// buffer until reaching the [`end_translation`] sentinel. It is possible for
    /// [`make_output`] to
    /// be called recursively, since a module name may include embedded Pascal text; however, the depth of recursion never exceeds one level, since
    /// module names cannot be inside of module names.
    ///
    /// A procedure called `output_Pascal` does the scanning, translation, and
    /// output of Pascal text within ‘`|…|`’ brackets, and this procedure uses
    /// [`make_output`] to output the current token list. Thus, the recursive call
    /// of [`make_output`] actually occurs when [`make_output`] calls `output_Pascal`
    /// while outputting the name of a module.
    ///
    /// §207
    ///
    /// [`end_translation`]: crate::parser::END_TRANSLATION
    /// [`get_output`]: crate::Weave::get_output
    /// [`make_output`]: crate::Weave::make_output
    pub fn output_pascal(&mut self) -> Result<(), Exit> {
        let mut save_tok_ptr: i32 = 0;
        let mut save_text_ptr: TextPointer = TextPointer(0);
        let mut save_next_control: NextControl = NextControl(0);
        let mut p: TextPointer = TextPointer(0);
        save_tok_ptr = self.names.tok_ptr;
        save_text_ptr = self.names.text_ptr;
        save_next_control = self.phase_one.next_control;
        self.phase_one.next_control = NextControl(124);
        p = self.pascal_translate()?;
        self.names.tok_mem[self.names.tok_ptr as usize] = (p + 51200).0 as u16;
        self.names.tok_ptr += 1;
        self.make_output()?;
        self.names.text_ptr = save_text_ptr;
        self.names.tok_ptr = save_tok_ptr;
        self.phase_one.next_control = save_next_control;
        Ok(())
    }

    /// Outputs the equivalents of tokens.
    ///
    /// Here is `WEAVE`’s major output handler.
    ///
    /// §208
    pub fn make_output(&mut self) -> Result<(), Exit> {
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut k: i32 = 0;
        let mut k_limit: i32 = 0;
        let mut w: i32 = 0;
        let mut j: i32 = 0;
        let mut string_delimiter: i32 = 0;
        let mut save_loc: i32 = 0;
        let mut save_limit: i32 = 0;
        let mut cur_mod_name: NamePointer = NamePointer(0);
        let mut save_mode: i32 = 0;
        self.names.tok_mem[self.names.tok_ptr as usize] = END_TRANSLATION as u16;
        self.names.tok_ptr += 1;
        self.names.text_ptr += 1;
        self.names.tok_start[self.names.text_ptr.index()] = self.names.tok_ptr as u16;
        self.push_level(self.names.text_ptr - 1)?;
        loop {
            a = self.get_output()?;
            'l21_loop: loop {
                match NextControl(a) {
                    NextControl(END_TRANSLATION) => {
                        return Ok(());
                    }
                    IDENTIFIER | NextControl(RES_WORD) => {
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 92;
                        if a == IDENTIFIER.0 {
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
                                self.output.out_buf[self.output.out_ptr as usize] = 124;
                            } else {
                                if self.output.out_ptr == LINE_LENGTH {
                                    self.break_out();
                                }
                                self.output.out_ptr += 1;
                                self.output.out_buf[self.output.out_ptr as usize] = 92;
                            };
                        } else {
                            if self.output.out_ptr == LINE_LENGTH {
                                self.break_out();
                            }
                            self.output.out_ptr += 1;
                            self.output.out_buf[self.output.out_ptr as usize] = 38;
                        };
                        if self.names.byte_start[(self.reserved.cur_name + WW).index()]
                            as i32
                            - self.names.byte_start[self.reserved.cur_name.index()]
                                as i32 == 1
                        {
                            if self.output.out_ptr == LINE_LENGTH {
                                self.break_out();
                            }
                            self.output.out_ptr += 1;
                            self.output.out_buf[self.output.out_ptr as usize] = self
                                .names
                                .byte_mem[(self.reserved.cur_name.0 % WW)
                                as usize][self
                                .names
                                .byte_start[self.reserved.cur_name.index()] as i32 as usize]
                                as i32 as u8;
                        } else {
                            self.out_name(self.reserved.cur_name);
                        };
                    }
                    NextControl(MOD_NAME) => {
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 92;
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 88;
                        self.phase_one.cur_xref = XrefNumber(
                            self.names.xref[self.reserved.cur_name.index()] as i32,
                        );
                        if self.names.num(self.phase_one.cur_xref) >= DEF_FLAG {
                            self.out_mod(
                                self.names.num(self.phase_one.cur_xref) - DEF_FLAG,
                            );
                            if self.errors.phase_three {
                                self.phase_one.cur_xref = self
                                    .names
                                    .xlink(self.phase_one.cur_xref);
                                while self.names.num(self.phase_one.cur_xref) >= DEF_FLAG {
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
                                    self.out_mod(
                                        self.names.num(self.phase_one.cur_xref) - DEF_FLAG,
                                    );
                                    self.phase_one.cur_xref = self
                                        .names
                                        .xlink(self.phase_one.cur_xref);
                                }
                            }
                        } else {
                            if self.output.out_ptr == LINE_LENGTH {
                                self.break_out();
                            }
                            self.output.out_ptr += 1;
                            self.output.out_buf[self.output.out_ptr as usize] = 48;
                        };
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 58;
                        k = self.names.byte_start[self.reserved.cur_name.index()] as i32;
                        w = self.reserved.cur_name.0 % WW;
                        k_limit = self
                            .names
                            .byte_start[(self.reserved.cur_name + WW).index()] as i32;
                        cur_mod_name = self.reserved.cur_name;
                        while k < k_limit {
                            b = self.names.byte_mem[w as usize][k as usize] as i32;
                            k += 1;
                            if b == 64 {
                                if self.names.byte_mem[w as usize][k as usize] as i32 != 64
                                {
                                    self.files.term_out.write_ln();
                                    self.files
                                        .term_out
                                        .write_text(b"! Illegal control code in section name:");
                                    self.files.term_out.write_ln();
                                    self.files.term_out.write_char(b'<');
                                    self.names
                                        .print_id(cur_mod_name, &mut self.chars, &mut self.files);
                                    self.files.term_out.write_text(b"> ");
                                    self.errors.history = ERROR_MESSAGE;
                                }
                                k += 1;
                            }
                            if b != 124 {
                                if self.output.out_ptr == LINE_LENGTH {
                                    self.break_out();
                                }
                                self.output.out_ptr += 1;
                                self.output.out_buf[self.output.out_ptr as usize] = b as u8;
                            } else {
                                j = self.input.limit + 1;
                                self.files.buffer[j as usize] = 124;
                                string_delimiter = 0;
                                'l31: loop {
                                    if k >= k_limit {
                                        self.files.term_out.write_ln();
                                        self.files
                                            .term_out
                                            .write_text(b"! Pascal text in section name didn't end:");
                                        self.files.term_out.write_ln();
                                        self.files.term_out.write_char(b'<');
                                        self.names
                                            .print_id(cur_mod_name, &mut self.chars, &mut self.files);
                                        self.files.term_out.write_text(b"> ");
                                        self.errors.history = ERROR_MESSAGE;
                                        break 'l31;
                                    }
                                    b = self.names.byte_mem[w as usize][k as usize] as i32;
                                    k += 1;
                                    if b == 64 {
                                        if j > LONG_BUF_SIZE - 4 {
                                            self.files.term_out.write_ln();
                                            self.files.term_out.write_text(b"! Sorry, ");
                                            self.files.term_out.write_text(b"buffer");
                                            self.files.term_out.write_text(b" capacity exceeded");
                                            self.error();
                                            self.errors.history = FATAL_MESSAGE;
                                            jump_out()?;
                                        }
                                        self.files.buffer[(j + 1) as usize] = 64;
                                        self.files.buffer[(j + 2) as usize] = self
                                            .names
                                            .byte_mem[w as usize][k as usize] as i32 as u8;
                                        j += 2;
                                        k += 1;
                                    } else {
                                        if b == 34 || b == 39 {
                                            if string_delimiter == 0 {
                                                string_delimiter = b;
                                            } else if string_delimiter == b {
                                                string_delimiter = 0;
                                            }
                                        }
                                        if b != 124 || string_delimiter != 0 {
                                            if j > LONG_BUF_SIZE - 3 {
                                                self.files.term_out.write_ln();
                                                self.files.term_out.write_text(b"! Sorry, ");
                                                self.files.term_out.write_text(b"buffer");
                                                self.files.term_out.write_text(b" capacity exceeded");
                                                self.error();
                                                self.errors.history = FATAL_MESSAGE;
                                                jump_out()?;
                                            }
                                            j += 1;
                                            self.files.buffer[j as usize] = b as u8;
                                        } else {
                                            break 'l31;
                                        };
                                    };
                                };
                                save_loc = self.input.loc;
                                save_limit = self.input.limit;
                                self.input.loc = self.input.limit + 2;
                                self.input.limit = j + 1;
                                self.files.buffer[self.input.limit as usize] = 124;
                                self.output_pascal()?;
                                self.input.loc = save_loc;
                                self.input.limit = save_limit;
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
                        self.output.out_buf[self.output.out_ptr as usize] = 88;
                    }
                    NextControl(MATH_BIN)
                    | NextControl(MATH_OP)
                    | NextControl(MATH_REL) => {
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 92;
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 109;
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 97;
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 116;
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 104;
                        if a == MATH_BIN {
                            if self.output.out_ptr == LINE_LENGTH {
                                self.break_out();
                            }
                            self.output.out_ptr += 1;
                            self.output.out_buf[self.output.out_ptr as usize] = 98;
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
                        } else if a == MATH_REL {
                            if self.output.out_ptr == LINE_LENGTH {
                                self.break_out();
                            }
                            self.output.out_ptr += 1;
                            self.output.out_buf[self.output.out_ptr as usize] = 114;
                            if self.output.out_ptr == LINE_LENGTH {
                                self.break_out();
                            }
                            self.output.out_ptr += 1;
                            self.output.out_buf[self.output.out_ptr as usize] = 101;
                            if self.output.out_ptr == LINE_LENGTH {
                                self.break_out();
                            }
                            self.output.out_ptr += 1;
                            self.output.out_buf[self.output.out_ptr as usize] = 108;
                        } else {
                            if self.output.out_ptr == LINE_LENGTH {
                                self.break_out();
                            }
                            self.output.out_ptr += 1;
                            self.output.out_buf[self.output.out_ptr as usize] = 111;
                            if self.output.out_ptr == LINE_LENGTH {
                                self.break_out();
                            }
                            self.output.out_ptr += 1;
                            self.output.out_buf[self.output.out_ptr as usize] = 112;
                        };
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = 123;
                    }
                    NextControl(CANCEL) => {
                        loop {
                            a = self.get_output()?;
                            if a < BACKUP || a > BIG_FORCE {
                                break;
                            }
                        };
                        continue 'l21_loop;
                    }
                    NextControl(BIG_CANCEL) => {
                        loop {
                            a = self.get_output()?;
                            if a < BACKUP && a != 32 || a > BIG_FORCE {
                                break;
                            }
                        };
                        continue 'l21_loop;
                    }
                    NextControl(INDENT)
                    | NextControl(OUTDENT)
                    | NextControl(OPT)
                    | NextControl(BACKUP)
                    | NextControl(BREAK_SPACE)
                    | NextControl(FORCE)
                    | NextControl(BIG_FORCE) => {
                        if a < BREAK_SPACE {
                            if self.stacks.cur_mode() == OUTER {
                                if self.output.out_ptr == LINE_LENGTH {
                                    self.break_out();
                                }
                                self.output.out_ptr += 1;
                                self.output.out_buf[self.output.out_ptr as usize] = 92;
                                if self.output.out_ptr == LINE_LENGTH {
                                    self.break_out();
                                }
                                self.output.out_ptr += 1;
                                self.output.out_buf[self.output.out_ptr as usize] = (a - 87)
                                    as u8;
                                if a == OPT {
                                    if self.output.out_ptr == LINE_LENGTH {
                                        self.break_out();
                                    }
                                    self.output.out_ptr += 1;
                                    self.output.out_buf[self.output.out_ptr as usize] = self
                                        .get_output()? as u8;
                                }
                            } else if a == OPT {
                                b = self.get_output()?;
                            }
                        } else {
                            b = a;
                            save_mode = self.stacks.cur_mode();
                            loop {
                                a = self.get_output()?;
                                if a == CANCEL || a == BIG_CANCEL {
                                    continue 'l21_loop;
                                }
                                if a != 32 && a < BREAK_SPACE || a > BIG_FORCE {
                                    if save_mode == OUTER {
                                        if self.output.out_ptr > 3 {
                                            if self.output.out_buf[self.output.out_ptr as usize] as i32
                                                == 80
                                                && self.output.out_buf[(self.output.out_ptr - 1) as usize]
                                                    as i32 == 92
                                                && self.output.out_buf[(self.output.out_ptr - 2) as usize]
                                                    as i32 == 89
                                                && self.output.out_buf[(self.output.out_ptr - 3) as usize]
                                                    as i32 == 92
                                            {
                                                continue 'l21_loop;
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
                                        self.output.out_buf[self.output.out_ptr as usize] = (b - 87)
                                            as u8;
                                        if a != END_TRANSLATION {
                                            self.finish_line();
                                        }
                                    } else if a != END_TRANSLATION
                                        && self.stacks.cur_mode() == INNER
                                    {
                                        if self.output.out_ptr == LINE_LENGTH {
                                            self.break_out();
                                        }
                                        self.output.out_ptr += 1;
                                        self.output.out_buf[self.output.out_ptr as usize] = 32;
                                    }
                                    continue 'l21_loop;
                                }
                                if a > b {
                                    b = a;
                                }
                            };
                        };
                    }
                    _ => {
                        if self.output.out_ptr == LINE_LENGTH {
                            self.break_out();
                        }
                        self.output.out_ptr += 1;
                        self.output.out_buf[self.output.out_ptr as usize] = a as u8;
                    }
                };
                break 'l21_loop;
            };
        };
    }
}
