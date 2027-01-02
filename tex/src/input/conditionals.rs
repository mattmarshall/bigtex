//! Conditional processing.
//!
//! Methods of [`Tex`]:
//!
//! - [`pass_text`](crate::Tex::pass_text): Here is a procedure that ignores text until coming to an `\or`, `\else`, or `\fi` at the current level of `\if…\fi` nesting.
//! - [`conditional`](crate::Tex::conditional): A condition is started when the `expand` procedure encounters an `if_test` command; in that case `expand` reduces to `conditional`, which is a recursive procedure.
//!
//! # Conditional processing
//!
//! Part 28 of the book, §490 to §513.
//!
//! ## §490
//!
//! We consider now the way TeX handles various kinds of `\if` commands.
//!
//! ## §492
//!
//! Conditions can be inside conditions, and this nesting has a stack
//! that is independent of the [`save_stack`].
//!
//! Four global variables represent the top of the condition stack:
//! [`cond_ptr`] points to pushed-down entries, if any; [`if_limit`] specifies
//! the largest code of a [`fi_or_else`] command that is syntactically legal;
//! [`cur_if`] is the name of the current type of conditional; and [`if_line`]
//! is the line number at which it began.
//!
//! If no conditions are currently in progress, the condition stack has the
//! special state `cond_ptr=null`, `if_limit=normal`, `cur_if=0`, `if_line=0`.
//! Otherwise [`cond_ptr`] points to a two-word node; the [`type`], [`subtype`], and
//! [`link`] fields of the first word contain [`if_limit`], [`cur_if`], and
//! [`cond_ptr`] at the next level, and the second word contains the
//! corresponding [`if_line`].
//!
//! ## §496
//!
//! When we skip conditional text, we keep track of the line number
//! where skipping began, for use in error messages.
//!
//! ## §498
//!
//! When we begin to process a new `\if`, we set `if_limit:=if_code`; then
//! if `\or` or `\else` or `\fi` occurs before the current `\if`
//! condition has been evaluated, `\relax` will be inserted.
//! For example, a sequence of commands like ‘`\ifvoid1\else...\fi`’
//! would otherwise require something after the ‘`1`’.
//!
//! ## §502
//!
//! In a construction like ‘`\if\iftrue abc\else d\fi`’, the first
//! `\else` that we come to after learning that the `\if` is false is
//! not the `\else` we’re looking for. Hence the following curious
//! logic is needed.
//!
//! ## §506
//!
//! Here we use the fact that `"<"`, `"="`, and `">"` are consecutive ASCII
//! codes.
//!
//! ## §509
//!
//! An active character will be treated as category 13 following
//! `\if\noexpand` or following `\ifcat\noexpand`. We use the fact that
//! active characters have the smallest tokens, among all control sequences.
//!
//! ## §510
//!
//! Note that ‘`\ifx`’ will declare two macros different if one is `long`
//! or `outer` and the other isn’t, even though the texts of the macros are
//! the same.
//!
//! We need to reset [`scanner_status`], since `\outer` control sequences
//! are allowed, but we might be scanning a macro definition or preamble.
//!
//! ## §511
//!
//! Note also that ‘`\ifx`’ decides that macros `\a` and `\b` are
//! different in examples like this:
//!
//! ~~~text
//! \vbox{\halign{\.{#}\hfil&\qquad\.{#}\hfil\cr
//!   {}\\def\\a\{\\c\}&
//!   {}\\def\\c\{\}\cr
//!   {}\\def\\b\{\\d\}&
//!   {}\\def\\d\{\}\cr}}
//! ~~~
//!
//! ## §513
//!
//! The processing of conditionals is complete except for the following
//! code, which is actually part of [`expand`]. It comes into play when
//! `\or`, `\else`, or `\fi` is scanned.
//!
//! [`cond_ptr`]: field@crate::input::conditionals::Conditionals::cond_ptr
//! [`cur_if`]: field@crate::input::conditionals::Conditionals::cur_if
//! [`expand`]: crate::Tex::expand
//! [`fi_or_else`]: crate::commands::FI_OR_ELSE
//! [`if_limit`]: field@crate::input::conditionals::Conditionals::if_limit
//! [`if_line`]: field@crate::input::conditionals::Conditionals::if_line
//! [`link`]: crate::memory::Memory::link
//! [`save_stack`]: field@crate::equivalents::groups::Groups::save_stack
//! [`scanner_status`]: field@crate::input::Input::scanner_status
//! [`subtype`]: crate::memory::Memory::subtype
//! [`type`]: crate::memory::Memory::type_

use crate::Tex;
use crate::strings::StrNumber;
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::{Memory, Pointer};
use crate::memory::nodes::{HLIST_NODE, NORMAL, Type, VLIST_NODE};
use crate::memory::tokens::OTHER_TOKEN;
use crate::commands::{ACTIVE_CHAR, CALL, FI_OR_ELSE, IF_TEST, RELAX, SPACER};
use crate::modes::{HMODE, MMODE, VMODE};
use crate::input::{SKIPPING, ScannerStatus};
use crate::input::lexer::NO_EXPAND_FLAG;
use crate::input::toks::CLOSED;
use pascal_rt::odd;

/// Code for `\else`.
///
/// §492
pub const ELSE_CODE: i32 = 3;

/// Code for `\fi`.
///
/// §492
pub const FI_CODE: i32 = 2;

/// ‘`\ifx`’.
///
/// §490
pub const IFX_CODE: i32 = 12;

/// ‘`\ifcase`’.
///
/// §490
pub const IF_CASE_CODE: i32 = 16;

/// ‘`\ifcat`’.
///
/// §490
pub const IF_CAT_CODE: i32 = 1;

/// ‘`\if`’.
///
/// §490
pub const IF_CHAR_CODE: i32 = 0;

/// Code for `\if...` being evaluated.
///
/// §492
pub const IF_CODE: i32 = 1;

/// ‘`\ifdim`’.
///
/// §490
pub const IF_DIM_CODE: i32 = 3;

/// ‘`\ifeof`’.
///
/// §490
pub const IF_EOF_CODE: i32 = 13;

/// ‘`\iffalse`’.
///
/// §490
pub const IF_FALSE_CODE: i32 = 15;

/// ‘`\ifhbox`’.
///
/// §490
pub const IF_HBOX_CODE: i32 = 10;

/// ‘`\ifhmode`’.
///
/// §490
pub const IF_HMODE_CODE: i32 = 6;

/// ‘`\ifinner`’.
///
/// §490
pub const IF_INNER_CODE: i32 = 8;

/// ‘`\ifnum`’.
///
/// §490
pub const IF_INT_CODE: i32 = 2;

/// ‘`\ifmmode`’.
///
/// §490
pub const IF_MMODE_CODE: i32 = 7;

/// Number of words in stack entry for conditionals.
///
/// §492
pub const IF_NODE_SIZE: i32 = 2;

/// ‘`\ifodd`’.
///
/// §490
pub const IF_ODD_CODE: i32 = 4;

/// ‘`\iftrue`’.
///
/// §490
pub const IF_TRUE_CODE: i32 = 14;

/// ‘`\ifvbox`’.
///
/// §490
pub const IF_VBOX_CODE: i32 = 11;

/// ‘`\ifvmode`’.
///
/// §490
pub const IF_VMODE_CODE: i32 = 5;

/// ‘`\ifvoid`’.
///
/// §490
pub const IF_VOID_CODE: i32 = 9;

/// Code for `\or`.
///
/// §492
pub const OR_CODE: i32 = 4;

/// Conditional processing.
pub struct Conditionals {
    /// Top of the condition stack.
    ///
    /// §492
    pub cond_ptr: Pointer,
    /// Upper bound on [`fi_or_else`] codes.
    ///
    /// §492
    ///
    /// [`fi_or_else`]: crate::commands::FI_OR_ELSE
    pub if_limit: i32,
    /// Type of conditional being worked on.
    ///
    /// §492
    pub cur_if: i32,
    /// Line where that conditional began.
    ///
    /// §492
    pub if_line: i32,
    /// Skipping began here.
    ///
    /// §496
    pub skip_line: i32,
}

impl Default for Conditionals {
    fn default() -> Self {
        Conditionals {
            cond_ptr: Pointer(0),
            if_limit: 0,
            cur_if: 0,
            if_line: 0,
            skip_line: 0,
        }
    }
}

impl Conditionals {
    /// Here’s a procedure that changes the [`if_limit`] code corresponding to
    /// a given value of [`cond_ptr`].
    ///
    /// §500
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
                if q == 0 {
                    return Err(Exit::Confusion(StrNumber(756)));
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
    /// §492
    pub fn if_line_field(&self, p: Pointer) -> i32 {
        self.mem[(p + 1).index()].int()
    }

    /// §492
    pub fn set_if_line_field(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 1).index()].set_int(v);
    }
}

/// # Conditional processing
///
/// See [`input::conditionals`](crate::input::conditionals).
impl Tex {
    /// Here is a procedure that ignores text until coming to an `\or`,
    /// `\else`, or `\fi` at the current level of `\if…\fi`
    /// nesting. After it has acted, [`cur_chr`] will indicate the token that
    /// was found, but [`cur_tok`] will not be set (because this makes the
    /// procedure run faster).
    ///
    /// §497
    ///
    /// [`cur_chr`]: field@crate::input::Input::cur_chr
    /// [`cur_tok`]: field@crate::input::Input::cur_tok
    pub fn pass_text(&mut self) -> Result<(), Exit> {
        let mut l: i32 = 0;
        let mut save_scanner_status: ScannerStatus = ScannerStatus(0);
        save_scanner_status = self.input.scanner_status;
        self.input.scanner_status = SKIPPING;
        l = 0;
        self.conditionals.skip_line = self.input.line;
        'l30: loop {
            self.get_next()?;
            if self.input.cur_cmd == FI_OR_ELSE {
                if l == 0 {
                    break 'l30;
                }
                if self.input.cur_chr == FI_CODE {
                    l -= 1;
                }
            } else if self.input.cur_cmd == IF_TEST {
                l += 1;
            }
        };
        self.input.scanner_status = save_scanner_status;
        Ok(())
    }

    /// A condition is started when the [`expand`] procedure encounters
    /// an [`if_test`] command; in that case [`expand`] reduces to `conditional`,
    /// which is a recursive procedure.
    ///
    /// §501
    ///
    /// [`expand`]: crate::Tex::expand
    /// [`if_test`]: crate::commands::IF_TEST
    pub fn conditional(&mut self) -> Result<(), Exit> {
        let mut b: bool = false;
        let mut r: i32 = 0;
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut save_scanner_status: ScannerStatus = ScannerStatus(0);
        let mut save_cond_ptr: Pointer = Pointer(0);
        let mut this_if: i32 = 0;
        'l50: {
            p = self.get_node(IF_NODE_SIZE)?;
            self.memory.set_link(p, self.conditionals.cond_ptr);
            self.memory.set_type(p, Type(self.conditionals.if_limit));
            self.memory.set_subtype(p, self.conditionals.cur_if);
            self.memory.set_if_line_field(p, self.conditionals.if_line);
            self.conditionals.cond_ptr = p;
            self.conditionals.cur_if = self.input.cur_chr;
            self.conditionals.if_limit = IF_CODE;
            self.conditionals.if_line = self.input.line;
            save_cond_ptr = self.conditionals.cond_ptr;
            this_if = self.input.cur_chr;
            match this_if {
                IF_CHAR_CODE | IF_CAT_CODE => {
                    self.get_x_token()?;
                    if self.input.cur_cmd == RELAX {
                        if self.input.cur_chr == NO_EXPAND_FLAG {
                            self.input.cur_cmd = ACTIVE_CHAR;
                            self.input.cur_chr = self.input.cur_tok - 4096;
                        }
                    }
                    if self.input.cur_cmd > ACTIVE_CHAR || self.input.cur_chr > 255 {
                        m = RELAX.0;
                        n = 256;
                    } else {
                        m = self.input.cur_cmd.0;
                        n = self.input.cur_chr;
                    };
                    self.get_x_token()?;
                    if self.input.cur_cmd == RELAX {
                        if self.input.cur_chr == NO_EXPAND_FLAG {
                            self.input.cur_cmd = ACTIVE_CHAR;
                            self.input.cur_chr = self.input.cur_tok - 4096;
                        }
                    }
                    if self.input.cur_cmd > ACTIVE_CHAR || self.input.cur_chr > 255 {
                        self.input.cur_cmd = RELAX;
                        self.input.cur_chr = 256;
                    }
                    if this_if == IF_CHAR_CODE {
                        b = n == self.input.cur_chr;
                    } else {
                        b = m == self.input.cur_cmd.0;
                    };
                }
                IF_INT_CODE | IF_DIM_CODE => {
                    if this_if == IF_INT_CODE {
                        self.scan_int()?;
                    } else {
                        self.scan_dimen(false, false, false)?;
                    };
                    n = self.scanner.cur_val;
                    loop {
                        self.get_x_token()?;
                        if self.input.cur_cmd != SPACER {
                            break;
                        }
                    };
                    if self.input.cur_tok >= 3132 && self.input.cur_tok <= 3134 {
                        r = self.input.cur_tok - OTHER_TOKEN;
                    } else {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.printer
                            .print_nl(
                                StrNumber(262),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(780, &mut self.equivalents, &mut self.strings);
                        self.print_cmd_chr(IF_TEST, this_if);
                        self.errors.help_ptr = 1;
                        self.errors.help_line[0] = StrNumber(781);
                        self.back_error()?;
                        r = 61;
                    };
                    if this_if == IF_INT_CODE {
                        self.scan_int()?;
                    } else {
                        self.scan_dimen(false, false, false)?;
                    };
                    match r {
                        60 => {
                            b = n < self.scanner.cur_val;
                        }
                        61 => {
                            b = n == self.scanner.cur_val;
                        }
                        62 => {
                            b = n > self.scanner.cur_val;
                        }
                        _ => {}
                    };
                }
                IF_ODD_CODE => {
                    self.scan_int()?;
                    b = odd(self.scanner.cur_val);
                }
                IF_VMODE_CODE => {
                    b = (self.modes.mode()).abs() == VMODE;
                }
                IF_HMODE_CODE => {
                    b = (self.modes.mode()).abs() == HMODE;
                }
                IF_MMODE_CODE => {
                    b = (self.modes.mode()).abs() == MMODE;
                }
                IF_INNER_CODE => {
                    b = self.modes.mode() < 0;
                }
                IF_VOID_CODE | IF_HBOX_CODE | IF_VBOX_CODE => {
                    self.scan_eight_bit_int()?;
                    p = self.equivalents.box_(self.scanner.cur_val);
                    if this_if == IF_VOID_CODE {
                        b = p == 0;
                    } else if p == 0 {
                        b = false;
                    } else if this_if == IF_HBOX_CODE {
                        b = self.memory.type_(p) == HLIST_NODE;
                    } else {
                        b = self.memory.type_(p) == VLIST_NODE;
                    };
                }
                IFX_CODE => {
                    save_scanner_status = self.input.scanner_status;
                    self.input.scanner_status = ScannerStatus(NORMAL);
                    self.get_next()?;
                    n = self.input.cur_cs.0;
                    p = Pointer(self.input.cur_cmd.0);
                    q = Pointer(self.input.cur_chr);
                    self.get_next()?;
                    if self.input.cur_cmd.0 != p.0 {
                        b = false;
                    } else if self.input.cur_cmd < CALL {
                        b = self.input.cur_chr == q.0;
                    } else {
                        p = self.memory.link(Pointer(self.input.cur_chr));
                        q = self.memory.link(Pointer(self.equivalents.equiv(n)));
                        if p == q {
                            b = true;
                        } else {
                            while p != 0 && q != 0 {
                                if self.memory.info(p) != self.memory.info(q) {
                                    p = Pointer(0);
                                } else {
                                    p = self.memory.link(p);
                                    q = self.memory.link(q);
                                };
                            }
                            b = p == 0 && q == 0;
                        };
                    };
                    self.input.scanner_status = save_scanner_status;
                }
                IF_EOF_CODE => {
                    self.scan_four_bit_int()?;
                    b = self.input.read_open[self.scanner.cur_val as usize] as i32
                        == CLOSED;
                }
                IF_TRUE_CODE => {
                    b = true;
                }
                IF_FALSE_CODE => {
                    b = false;
                }
                IF_CASE_CODE => {
                    self.scan_int()?;
                    n = self.scanner.cur_val;
                    if self.equivalents.tracing_commands() > 1 {
                        self.equivalents
                            .begin_diagnostic(&mut self.errors, &mut self.printer);
                        self.printer
                            .print(782, &mut self.equivalents, &mut self.strings);
                        self.printer
                            .print_int(n, &mut self.equivalents, &mut self.strings);
                        self.printer
                            .print_char(125, &mut self.equivalents, &mut self.strings);
                        self.equivalents
                            .end_diagnostic(false, &mut self.printer, &mut self.strings);
                    }
                    while n != 0 {
                        self.pass_text()?;
                        if self.conditionals.cond_ptr == save_cond_ptr {
                            if self.input.cur_chr == OR_CODE {
                                n -= 1;
                            } else {
                                break 'l50;
                            };
                        } else if self.input.cur_chr == FI_CODE {
                            p = self.conditionals.cond_ptr;
                            self.conditionals.if_line = self.memory.if_line_field(p);
                            self.conditionals.cur_if = self.memory.subtype(p);
                            self.conditionals.if_limit = self.memory.type_(p).0;
                            self.conditionals.cond_ptr = self.memory.link(p);
                            self.memory.free_node(p, IF_NODE_SIZE);
                        }
                    }
                    self.conditionals
                        .change_if_limit(OR_CODE, save_cond_ptr, &mut self.memory)?;
                    return Ok(());
                }
                _ => {}
            };
            if self.equivalents.tracing_commands() > 1 {
                self.equivalents.begin_diagnostic(&mut self.errors, &mut self.printer);
                if b {
                    self.printer.print(778, &mut self.equivalents, &mut self.strings);
                } else {
                    self.printer.print(779, &mut self.equivalents, &mut self.strings);
                };
                self.equivalents
                    .end_diagnostic(false, &mut self.printer, &mut self.strings);
            }
            if b {
                self.conditionals
                    .change_if_limit(ELSE_CODE, save_cond_ptr, &mut self.memory)?;
                return Ok(());
            }
            loop {
                self.pass_text()?;
                if self.conditionals.cond_ptr == save_cond_ptr {
                    if self.input.cur_chr != OR_CODE {
                        break 'l50;
                    }
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(262),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(776, &mut self.equivalents, &mut self.strings);
                    self.printer
                        .print_esc(
                            StrNumber(774),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = StrNumber(777);
                    self.error()?;
                } else if self.input.cur_chr == FI_CODE {
                    p = self.conditionals.cond_ptr;
                    self.conditionals.if_line = self.memory.if_line_field(p);
                    self.conditionals.cur_if = self.memory.subtype(p);
                    self.conditionals.if_limit = self.memory.type_(p).0;
                    self.conditionals.cond_ptr = self.memory.link(p);
                    self.memory.free_node(p, IF_NODE_SIZE);
                }
            };
        };
        if self.input.cur_chr == FI_CODE {
            p = self.conditionals.cond_ptr;
            self.conditionals.if_line = self.memory.if_line_field(p);
            self.conditionals.cur_if = self.memory.subtype(p);
            self.conditionals.if_limit = self.memory.type_(p).0;
            self.conditionals.cond_ptr = self.memory.link(p);
            self.memory.free_node(p, IF_NODE_SIZE);
        } else {
            self.conditionals.if_limit = FI_CODE;
        };
        Ok(())
    }
}
