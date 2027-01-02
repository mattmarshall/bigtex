//! Conditional processing.
//!
//! Methods of [`Mf`]:
//!
//! - [`pass_text`](crate::Mf::pass_text): Here is a procedure that ignores text until coming to an `elseif`, `else`, or `fi` at the current level of `if…fi` nesting.
//! - [`check_colon`](crate::Mf::check_colon): The user is supposed to put colons into the proper parts of conditional statements.
//! - [`conditional`](crate::Mf::conditional): A condition is started when the `get_x_next` procedure encounters an `if_test` command; in that case `get_x_next` calls `conditional`, which is a recursive procedure.
//!
//! # Conditional processing
//!
//! Part 36 of the book, §738 to §751.
//!
//! ## §738
//!
//! Let’s consider now the way `if` commands are handled.
//!
//! Conditions can be inside conditions, and this nesting has a stack
//! that is independent of other stacks.
//! Four global variables represent the top of the condition stack:
//! [`cond_ptr`] points to pushed-down entries, if any; [`cur_if`] tells whether
//! we are processing `if` or `elseif`; [`if_limit`] specifies
//! the largest code of a [`fi_or_else`] command that is syntactically legal;
//! and [`if_line`] is the line number at which the current conditional began.
//!
//! If no conditions are currently in progress, the condition stack has the
//! special state `cond_ptr=null`, `if_limit=normal`, `cur_if=0`, `if_line=0`.
//! Otherwise [`cond_ptr`] points to a two-word node; the [`type`], [`name_type`], and
//! [`link`] fields of the first word contain [`if_limit`], [`cur_if`], and
//! [`cond_ptr`] at the next level, and the second word contains the
//! corresponding [`if_line`].
//!
//! ## §744
//!
//! When we begin to process a new `if`, we set `if_limit:=if_code`; then
//! if `elseif` or `else` or `fi` occurs before the current `if`
//! condition has been evaluated, a colon will be inserted.
//! A construction like ‘`if fi`’ would otherwise get METAFONT confused.
//!
//! ## §749
//!
//! In a construction like ‘`if` `if` `true`: `0=1`: `foo`
//! `else`: `bar` `fi`’, the first `else`
//! that we come to after learning that the `if` is false is not the
//! `else` we’re looking for. Hence the following curious logic is needed.
//!
//! ## §751
//!
//! The processing of conditionals is complete except for the following
//! code, which is actually part of [`get_x_next`]. It comes into play when
//! `elseif`, `else`, or `fi` is scanned.
//!
//! [`cond_ptr`]: field@crate::input::conditionals::Conditionals::cond_ptr
//! [`cur_if`]: field@crate::input::conditionals::Conditionals::cur_if
//! [`fi_or_else`]: crate::symbols::commands::FI_OR_ELSE
//! [`get_x_next`]: crate::Mf::get_x_next
//! [`if_limit`]: field@crate::input::conditionals::Conditionals::if_limit
//! [`if_line`]: field@crate::input::conditionals::Conditionals::if_line
//! [`link`]: crate::memory::Memory::link
//! [`name_type`]: crate::memory::Memory::name_type
//! [`type`]: crate::memory::Memory::type_

use crate::Mf;
use crate::config::MEM_MIN;
use crate::strings::MAX_STR_REF;
use crate::errors::Exit;
use crate::memory::{Memory, Pointer};
use crate::memory::tokens::{NameType, Type};
use crate::symbols::commands::{COLON, FI_OR_ELSE, STRING_TOKEN, TRUE_CODE};
use crate::input::lexer::{NORMAL, SKIPPING};

/// Code for `else`.
///
/// §738
pub const ELSE_CODE: i32 = 3;

/// Code for `elseif`.
///
/// §738
pub const ELSE_IF_CODE: i32 = 4;

/// Code for `fi`.
///
/// §738
pub const FI_CODE: i32 = 2;

/// Code for `if` being evaluated.
///
/// §738
pub const IF_CODE: i32 = 1;

/// Number of words in stack entry for conditionals.
///
/// §738
pub const IF_NODE_SIZE: i32 = 2;

/// Conditional processing.
pub struct Conditionals {
    /// Top of the condition stack.
    ///
    /// §738
    pub cond_ptr: Pointer,
    /// Upper bound on [`fi_or_else`] codes.
    ///
    /// §738
    ///
    /// [`fi_or_else`]: crate::symbols::commands::FI_OR_ELSE
    pub if_limit: i32,
    /// Type of conditional being worked on.
    ///
    /// §738
    pub cur_if: NameType,
    /// Line where that conditional began.
    ///
    /// §738
    pub if_line: i32,
}

impl Default for Conditionals {
    fn default() -> Self {
        Conditionals {
            cond_ptr: Pointer(0),
            if_limit: 0,
            cur_if: NameType(0),
            if_line: 0,
        }
    }
}

impl Conditionals {
    /// Here’s a procedure that changes the [`if_limit`] code corresponding to
    /// a given value of [`cond_ptr`].
    ///
    /// §746
    ///
    /// [`cond_ptr`]: field@crate::input::conditionals::Conditionals::cond_ptr
    /// [`if_limit`]: field@crate::input::conditionals::Conditionals::if_limit
    pub fn change_if_limit(
        &mut self,
        mut l: i32,
        mut p: Pointer,
        memory: &mut Memory,
    ) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        if p == self.cond_ptr {
            self.if_limit = l;
        } else {
            q = self.cond_ptr;
            loop {
                if q == MEM_MIN {
                    return Err(Exit::Confusion(717));
                }
                if memory.link(q) == p {
                    memory.set_type(q, Type(l));
                    return Ok(());
                }
                q = memory.link(q);
            };
        };
        Ok(())
    }
}

impl Memory {
    /// §738
    pub fn if_line_field(&self, p: Pointer) -> i32 {
        self.mem[(p + 1).index()].int()
    }

    /// §738
    pub fn set_if_line_field(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 1).index()].set_int(v);
    }
}

/// # Conditional processing
///
/// See [`input::conditionals`](crate::input::conditionals).
impl Mf {
    /// Here is a procedure that ignores text until coming to an `elseif`,
    /// `else`, or `fi` at the current level of `if…fi`
    /// nesting. After it has acted, [`cur_mod`] will indicate the token that
    /// was found.
    ///
    /// METAFONT’s smallest two command codes are [`if_test`] and [`fi_or_else`]; this
    /// makes the skipping process a bit simpler.
    ///
    /// §742
    ///
    /// [`cur_mod`]: field@crate::input::lexer::Scanner::cur_mod
    /// [`fi_or_else`]: crate::symbols::commands::FI_OR_ELSE
    /// [`if_test`]: crate::symbols::commands::IF_TEST
    pub fn pass_text(&mut self) -> Result<(), Exit> {
        let mut l: i32 = 0;
        self.scanner.scanner_status = SKIPPING;
        l = 0;
        self.scanner.warning_info = self.input.line;
        'l30: loop {
            self.get_next()?;
            if self.scanner.cur_cmd <= FI_OR_ELSE {
                if self.scanner.cur_cmd < FI_OR_ELSE {
                    l += 1;
                } else {
                    if l == 0 {
                        break 'l30;
                    }
                    if self.scanner.cur_mod == FI_CODE {
                        l -= 1;
                    }
                };
            } else if self.scanner.cur_cmd == STRING_TOKEN {
                if (self.strings.str_ref[self.scanner.cur_mod as usize] as i32)
                    < MAX_STR_REF
                {
                    if self.strings.str_ref[self.scanner.cur_mod as usize] as i32 > 1 {
                        self.strings.str_ref[self.scanner.cur_mod as usize] = (self
                            .strings
                            .str_ref[self.scanner.cur_mod as usize] as i32 - 1) as u8;
                    } else {
                        self.strings.flush_string(self.scanner.cur_mod);
                    };
                }
            }
        };
        self.scanner.scanner_status = NORMAL;
        Ok(())
    }

    /// The user is supposed to put colons into the proper parts of conditional
    /// statements. Therefore, METAFONT has to check for their presence.
    ///
    /// §747
    pub fn check_colon(&mut self) -> Result<(), Exit> {
        if self.scanner.cur_cmd != COLON {
            self.missing_err(58);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = 720;
            self.errors.help_line[0] = 697;
            self.back_error()?;
        }
        Ok(())
    }

    /// A condition is started when the [`get_x_next`] procedure encounters
    /// an [`if_test`] command; in that case [`get_x_next`] calls `conditional`,
    /// which is a recursive procedure.
    ///
    /// §748
    ///
    /// [`get_x_next`]: crate::Mf::get_x_next
    /// [`if_test`]: crate::symbols::commands::IF_TEST
    pub fn conditional(&mut self) -> Result<(), Exit> {
        let mut save_cond_ptr: Pointer = Pointer(0);
        let mut new_if_limit: i32 = 0;
        let mut p: Pointer = Pointer(0);
        p = self.get_node(IF_NODE_SIZE)?;
        self.memory.set_link(p, self.conditionals.cond_ptr);
        self.memory.set_type(p, Type(self.conditionals.if_limit));
        self.memory.set_name_type(p, self.conditionals.cur_if);
        self.memory.set_if_line_field(p, self.conditionals.if_line);
        self.conditionals.cond_ptr = p;
        self.conditionals.if_limit = IF_CODE;
        self.conditionals.if_line = self.input.line;
        self.conditionals.cur_if = NameType(IF_CODE);
        save_cond_ptr = self.conditionals.cond_ptr;
        'l21_loop: loop {
            self.get_boolean()?;
            new_if_limit = ELSE_IF_CODE;
            if self.internals.internal[6] > 65536 {
                self.internals.begin_diagnostic(&mut self.errors, &mut self.printer);
                if self.parser.cur_exp == TRUE_CODE {
                    self.print(721);
                } else {
                    self.print(722);
                };
                self.end_diagnostic(false);
            }
            'l40_loop: loop {
                self.check_colon()?;
                if self.parser.cur_exp == TRUE_CODE {
                    self.conditionals
                        .change_if_limit(new_if_limit, save_cond_ptr, &mut self.memory)?;
                    return Ok(());
                }
                'l30: loop {
                    self.pass_text()?;
                    if self.conditionals.cond_ptr == save_cond_ptr {
                        break 'l30;
                    } else if self.scanner.cur_mod == FI_CODE {
                        p = self.conditionals.cond_ptr;
                        self.conditionals.if_line = self.memory.if_line_field(p);
                        self.conditionals.cur_if = self.memory.name_type(p);
                        self.conditionals.if_limit = self.memory.type_(p).0;
                        self.conditionals.cond_ptr = self.memory.link(p);
                        self.memory.free_node(p, IF_NODE_SIZE);
                    }
                };
                self.conditionals.cur_if = NameType(self.scanner.cur_mod);
                self.conditionals.if_line = self.input.line;
                if self.scanner.cur_mod == FI_CODE {
                    p = self.conditionals.cond_ptr;
                    self.conditionals.if_line = self.memory.if_line_field(p);
                    self.conditionals.cur_if = self.memory.name_type(p);
                    self.conditionals.if_limit = self.memory.type_(p).0;
                    self.conditionals.cond_ptr = self.memory.link(p);
                    self.memory.free_node(p, IF_NODE_SIZE);
                } else if self.scanner.cur_mod == ELSE_IF_CODE {
                    continue 'l21_loop;
                } else {
                    self.parser.cur_exp = TRUE_CODE;
                    new_if_limit = FI_CODE;
                    self.get_x_next()?;
                    continue 'l40_loop;
                };
                break 'l40_loop;
            };
            break 'l21_loop;
        };
        Ok(())
    }
}
