//! Part 28: Conditional processing
//!
//! # §490
//!
//! We consider now the way TeX handles various kinds of `\if` commands.
//!
//! # §492
//!
//! Conditions can be inside conditions, and this nesting has a stack
//! that is independent of the `save_stack`.
//!
//! Four global variables represent the top of the condition stack:
//! `cond_ptr` points to pushed-down entries, if any; `if_limit` specifies
//! the largest code of a `fi_or_else` command that is syntactically legal;
//! `cur_if` is the name of the current type of conditional; and `if_line`
//! is the line number at which it began.
//!
//! If no conditions are currently in progress, the condition stack has the
//! special state `cond_ptr=null`, `if_limit=normal`, `cur_if=0`, `if_line=0`.
//! Otherwise `cond_ptr` points to a two-word node; the `type`, `subtype`, and
//! `link` fields of the first word contain `if_limit`, `cur_if`, and
//! `cond_ptr` at the next level, and the second word contains the
//! corresponding `if_line`.
//!
//! # §496
//!
//! When we skip conditional text, we keep track of the line number
//! where skipping began, for use in error messages.
//!
//! # §498
//!
//! When we begin to process a new `\if`, we set `if_limit:=if_code`; then
//! if `\or` or `\else` or `\fi` occurs before the current `\if`
//! condition has been evaluated, `\relax` will be inserted.
//! For example, a sequence of commands like ‘`\ifvoid1\else...\fi`’
//! would otherwise require something after the ‘`1`’.
//!
//! # §502
//!
//! In a construction like ‘`\if\iftrue abc\else d\fi`’, the first
//! `\else` that we come to after learning that the `\if` is false is
//! not the `\else` we’re looking for. Hence the following curious
//! logic is needed.
//!
//! # §506
//!
//! Here we use the fact that `"<"`, `"="`, and `">"` are consecutive ASCII
//! codes.
//!
//! # §509
//!
//! An active character will be treated as category 13 following
//! `\if\noexpand` or following `\ifcat\noexpand`. We use the fact that
//! active characters have the smallest tokens, among all control sequences.
//!
//! # §510
//!
//! Note that ‘`\ifx`’ will declare two macros different if one is `long`
//! or `outer` and the other isn’t, even though the texts of the macros are
//! the same.
//!
//! We need to reset `scanner_status`, since `\outer` control sequences
//! are allowed, but we might be scanning a macro definition or preamble.
//!
//! # §511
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
//! # §513
//!
//! The processing of conditionals is complete except for the following
//! code, which is actually part of `expand`. It comes into play when
//! `\or`, `\else`, or `\fi` is scanned.
use super::*;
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
impl Tex {
    /// §492
    pub fn if_line_field(&self, p: i32) -> i32 {
        self.mem[(p + 1) as usize].int()
    }
    /// §492
    pub fn set_if_line_field(&mut self, p: i32, v: i32) {
        self.mem[(p + 1) as usize].set_int(v);
    }
    /// Here is a procedure that ignores text until coming to an `\or`,
    /// `\else`, or `\fi` at the current level of `\if…\fi`
    /// nesting. After it has acted, `cur_chr` will indicate the token that
    /// was found, but `cur_tok` will not be set (because this makes the
    /// procedure run faster).
    ///
    /// §497
    pub fn pass_text(&mut self) {
        let mut l: i32 = 0;
        let mut save_scanner_status: i32 = 0;
        save_scanner_status = self.scanner_status;
        self.scanner_status = SKIPPING;
        l = 0;
        self.skip_line = self.line;
        'l30: loop {
            self.get_next();
            if self.cur_cmd == FI_OR_ELSE {
                if l == 0 {
                    break 'l30;
                }
                if self.cur_chr == FI_CODE {
                    l -= 1;
                }
            } else if self.cur_cmd == IF_TEST {
                l += 1;
            }
        };
        self.scanner_status = save_scanner_status;
    }
    /// Here’s a procedure that changes the `if_limit` code corresponding to
    /// a given value of `cond_ptr`.
    ///
    /// §500
    pub fn change_if_limit(&mut self, mut l: i32, mut p: i32) {
        let mut q: i32 = 0;
        if p == self.cond_ptr {
            self.if_limit = l;
        } else {
            q = self.cond_ptr;
            loop {
                if q == 0 {
                    self.confusion(756);
                }
                if self.link(q) == p {
                    self.set_type(q, l);
                    return;
                }
                q = self.link(q);
            };
        };
    }
    /// A condition is started when the `expand` procedure encounters
    /// an `if_test` command; in that case `expand` reduces to `conditional`,
    /// which is a recursive procedure.
    ///
    /// §501
    pub fn conditional(&mut self) {
        let mut b: bool = false;
        let mut r: i32 = 0;
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut save_scanner_status: i32 = 0;
        let mut save_cond_ptr: i32 = 0;
        let mut this_if: i32 = 0;
        'l50: {
            p = self.get_node(IF_NODE_SIZE);
            self.set_link(p, self.cond_ptr);
            self.set_type(p, self.if_limit);
            self.set_subtype(p, self.cur_if);
            self.set_if_line_field(p, self.if_line);
            self.cond_ptr = p;
            self.cur_if = self.cur_chr;
            self.if_limit = IF_CODE;
            self.if_line = self.line;
            save_cond_ptr = self.cond_ptr;
            this_if = self.cur_chr;
            match this_if {
                IF_CHAR_CODE | IF_CAT_CODE => {
                    self.get_x_token();
                    if self.cur_cmd == RELAX {
                        if self.cur_chr == NO_EXPAND_FLAG {
                            self.cur_cmd = ACTIVE_CHAR;
                            self.cur_chr = self.cur_tok - 4096;
                        }
                    }
                    if self.cur_cmd > ACTIVE_CHAR || self.cur_chr > 255 {
                        m = RELAX;
                        n = 256;
                    } else {
                        m = self.cur_cmd;
                        n = self.cur_chr;
                    };
                    self.get_x_token();
                    if self.cur_cmd == RELAX {
                        if self.cur_chr == NO_EXPAND_FLAG {
                            self.cur_cmd = ACTIVE_CHAR;
                            self.cur_chr = self.cur_tok - 4096;
                        }
                    }
                    if self.cur_cmd > ACTIVE_CHAR || self.cur_chr > 255 {
                        self.cur_cmd = RELAX;
                        self.cur_chr = 256;
                    }
                    if this_if == IF_CHAR_CODE {
                        b = n == self.cur_chr;
                    } else {
                        b = m == self.cur_cmd;
                    };
                }
                IF_INT_CODE | IF_DIM_CODE => {
                    if this_if == IF_INT_CODE {
                        self.scan_int();
                    } else {
                        self.scan_dimen(false, false, false);
                    };
                    n = self.cur_val;
                    loop {
                        self.get_x_token();
                        if self.cur_cmd != SPACER {
                            break;
                        }
                    };
                    if self.cur_tok >= 3132 && self.cur_tok <= 3134 {
                        r = self.cur_tok - OTHER_TOKEN;
                    } else {
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(262);
                        self.print(780);
                        self.print_cmd_chr(IF_TEST, this_if);
                        self.help_ptr = 1;
                        self.help_line[0] = 781;
                        self.back_error();
                        r = 61;
                    };
                    if this_if == IF_INT_CODE {
                        self.scan_int();
                    } else {
                        self.scan_dimen(false, false, false);
                    };
                    match r {
                        60 => {
                            b = n < self.cur_val;
                        }
                        61 => {
                            b = n == self.cur_val;
                        }
                        62 => {
                            b = n > self.cur_val;
                        }
                        _ => {}
                    };
                }
                IF_ODD_CODE => {
                    self.scan_int();
                    b = odd(self.cur_val);
                }
                IF_VMODE_CODE => {
                    b = (self.mode()).abs() == VMODE;
                }
                IF_HMODE_CODE => {
                    b = (self.mode()).abs() == HMODE;
                }
                IF_MMODE_CODE => {
                    b = (self.mode()).abs() == MMODE;
                }
                IF_INNER_CODE => {
                    b = self.mode() < 0;
                }
                IF_VOID_CODE | IF_HBOX_CODE | IF_VBOX_CODE => {
                    self.scan_eight_bit_int();
                    p = self.box_(self.cur_val);
                    if this_if == IF_VOID_CODE {
                        b = p == 0;
                    } else if p == 0 {
                        b = false;
                    } else if this_if == IF_HBOX_CODE {
                        b = self.type_(p) == HLIST_NODE;
                    } else {
                        b = self.type_(p) == VLIST_NODE;
                    };
                }
                IFX_CODE => {
                    save_scanner_status = self.scanner_status;
                    self.scanner_status = NORMAL;
                    self.get_next();
                    n = self.cur_cs;
                    p = self.cur_cmd;
                    q = self.cur_chr;
                    self.get_next();
                    if self.cur_cmd != p {
                        b = false;
                    } else if self.cur_cmd < CALL {
                        b = self.cur_chr == q;
                    } else {
                        p = self.link(self.cur_chr);
                        q = self.link(self.equiv(n));
                        if p == q {
                            b = true;
                        } else {
                            while p != 0 && q != 0 {
                                if self.info(p) != self.info(q) {
                                    p = 0;
                                } else {
                                    p = self.link(p);
                                    q = self.link(q);
                                };
                            }
                            b = p == 0 && q == 0;
                        };
                    };
                    self.scanner_status = save_scanner_status;
                }
                IF_EOF_CODE => {
                    self.scan_four_bit_int();
                    b = self.read_open[self.cur_val as usize] as i32 == CLOSED;
                }
                IF_TRUE_CODE => {
                    b = true;
                }
                IF_FALSE_CODE => {
                    b = false;
                }
                IF_CASE_CODE => {
                    self.scan_int();
                    n = self.cur_val;
                    if self.tracing_commands() > 1 {
                        self.begin_diagnostic();
                        self.print(782);
                        self.print_int(n);
                        self.print_char(125);
                        self.end_diagnostic(false);
                    }
                    while n != 0 {
                        self.pass_text();
                        if self.cond_ptr == save_cond_ptr {
                            if self.cur_chr == OR_CODE {
                                n -= 1;
                            } else {
                                break 'l50;
                            };
                        } else if self.cur_chr == FI_CODE {
                            p = self.cond_ptr;
                            self.if_line = self.if_line_field(p);
                            self.cur_if = self.subtype(p);
                            self.if_limit = self.type_(p);
                            self.cond_ptr = self.link(p);
                            self.free_node(p, IF_NODE_SIZE);
                        }
                    }
                    self.change_if_limit(OR_CODE, save_cond_ptr);
                    return;
                }
                _ => {}
            };
            if self.tracing_commands() > 1 {
                self.begin_diagnostic();
                if b {
                    self.print(778);
                } else {
                    self.print(779);
                };
                self.end_diagnostic(false);
            }
            if b {
                self.change_if_limit(ELSE_CODE, save_cond_ptr);
                return;
            }
            loop {
                self.pass_text();
                if self.cond_ptr == save_cond_ptr {
                    if self.cur_chr != OR_CODE {
                        break 'l50;
                    }
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(262);
                    self.print(776);
                    self.print_esc(774);
                    self.help_ptr = 1;
                    self.help_line[0] = 777;
                    self.error();
                } else if self.cur_chr == FI_CODE {
                    p = self.cond_ptr;
                    self.if_line = self.if_line_field(p);
                    self.cur_if = self.subtype(p);
                    self.if_limit = self.type_(p);
                    self.cond_ptr = self.link(p);
                    self.free_node(p, IF_NODE_SIZE);
                }
            };
        };
        if self.cur_chr == FI_CODE {
            p = self.cond_ptr;
            self.if_line = self.if_line_field(p);
            self.cur_if = self.subtype(p);
            self.if_limit = self.type_(p);
            self.cond_ptr = self.link(p);
            self.free_node(p, IF_NODE_SIZE);
        } else {
            self.if_limit = FI_CODE;
        };
    }
}
