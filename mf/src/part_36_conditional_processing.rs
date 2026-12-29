//! Part 36: Conditional processing
//!
//! # §738
//!
//! Let’s consider now the way `if` commands are handled.
//!
//! Conditions can be inside conditions, and this nesting has a stack
//! that is independent of other stacks.
//! Four global variables represent the top of the condition stack:
//! `cond_ptr` points to pushed-down entries, if any; `cur_if` tells whether
//! we are processing `if` or `elseif`; `if_limit` specifies
//! the largest code of a `fi_or_else` command that is syntactically legal;
//! and `if_line` is the line number at which the current conditional began.
//!
//! If no conditions are currently in progress, the condition stack has the
//! special state `cond_ptr=null`, `if_limit=normal`, `cur_if=0`, `if_line=0`.
//! Otherwise `cond_ptr` points to a two-word node; the `type`, `name_type`, and
//! `link` fields of the first word contain `if_limit`, `cur_if`, and
//! `cond_ptr` at the next level, and the second word contains the
//! corresponding `if_line`.
//!
//! # §744
//!
//! When we begin to process a new `if`, we set `if_limit:=if_code`; then
//! if `elseif` or `else` or `fi` occurs before the current `if`
//! condition has been evaluated, a colon will be inserted.
//! A construction like ‘`if fi`’ would otherwise get METAFONT confused.
//!
//! # §749
//!
//! In a construction like ‘`if` `if` `true`: `0=1`: `foo`
//! `else`: `bar` `fi`’, the first `else`
//! that we come to after learning that the `if` is false is not the
//! `else` we’re looking for. Hence the following curious logic is needed.
//!
//! # §751
//!
//! The processing of conditionals is complete except for the following
//! code, which is actually part of `get_x_next`. It comes into play when
//! `elseif`, `else`, or `fi` is scanned.
use super::*;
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
impl Mf {
    /// §738
    pub fn if_line_field(&self, p: i32) -> i32 {
        self.mem[(p + 1) as usize].int()
    }
    /// §738
    pub fn set_if_line_field(&mut self, p: i32, v: i32) {
        self.mem[(p + 1) as usize].set_int(v);
    }
    /// Here is a procedure that ignores text until coming to an `elseif`,
    /// `else`, or `fi` at the current level of `if…fi`
    /// nesting. After it has acted, `cur_mod` will indicate the token that
    /// was found.
    ///
    /// METAFONT’s smallest two command codes are `if_test` and `fi_or_else`; this
    /// makes the skipping process a bit simpler.
    ///
    /// §742
    pub fn pass_text(&mut self) {
        let mut l: i32 = 0;
        self.scanner_status = SKIPPING;
        l = 0;
        self.warning_info = self.line;
        'l30: loop {
            self.get_next();
            if self.cur_cmd <= FI_OR_ELSE {
                if self.cur_cmd < FI_OR_ELSE {
                    l += 1;
                } else {
                    if l == 0 {
                        break 'l30;
                    }
                    if self.cur_mod == FI_CODE {
                        l -= 1;
                    }
                };
            } else if self.cur_cmd == STRING_TOKEN {
                if (self.str_ref[self.cur_mod as usize] as i32) < MAX_STR_REF {
                    if self.str_ref[self.cur_mod as usize] as i32 > 1 {
                        self.str_ref[self.cur_mod as usize] = (self
                            .str_ref[self.cur_mod as usize] as i32 - 1) as u8;
                    } else {
                        self.flush_string(self.cur_mod);
                    };
                }
            }
        };
        self.scanner_status = NORMAL;
    }
    /// Here’s a procedure that changes the `if_limit` code corresponding to
    /// a given value of `cond_ptr`.
    ///
    /// §746
    pub fn change_if_limit(&mut self, mut l: i32, mut p: i32) {
        let mut q: i32 = 0;
        if p == self.cond_ptr {
            self.if_limit = l;
        } else {
            q = self.cond_ptr;
            loop {
                if q == MEM_MIN {
                    self.confusion(717);
                }
                if self.link(q) == p {
                    self.set_type(q, l);
                    return;
                }
                q = self.link(q);
            };
        };
    }
    /// The user is supposed to put colons into the proper parts of conditional
    /// statements. Therefore, METAFONT has to check for their presence.
    ///
    /// §747
    pub fn check_colon(&mut self) {
        if self.cur_cmd != COLON {
            self.missing_err(58);
            self.help_ptr = 2;
            self.help_line[1] = 720;
            self.help_line[0] = 697;
            self.back_error();
        }
    }
    /// A condition is started when the `get_x_next` procedure encounters
    /// an `if_test` command; in that case `get_x_next` calls `conditional`,
    /// which is a recursive procedure.
    ///
    /// §748
    pub fn conditional(&mut self) {
        let mut save_cond_ptr: i32 = 0;
        let mut new_if_limit: i32 = 0;
        let mut p: i32 = 0;
        p = self.get_node(IF_NODE_SIZE);
        self.set_link(p, self.cond_ptr);
        self.set_type(p, self.if_limit);
        self.set_name_type(p, self.cur_if);
        self.set_if_line_field(p, self.if_line);
        self.cond_ptr = p;
        self.if_limit = IF_CODE;
        self.if_line = self.line;
        self.cur_if = IF_CODE;
        save_cond_ptr = self.cond_ptr;
        'l21_loop: loop {
            self.get_boolean();
            new_if_limit = ELSE_IF_CODE;
            if self.internal[6] > 65536 {
                self.begin_diagnostic();
                if self.cur_exp == TRUE_CODE {
                    self.print(721);
                } else {
                    self.print(722);
                };
                self.end_diagnostic(false);
            }
            'l40_loop: loop {
                self.check_colon();
                if self.cur_exp == TRUE_CODE {
                    self.change_if_limit(new_if_limit, save_cond_ptr);
                    return;
                }
                'l30: loop {
                    self.pass_text();
                    if self.cond_ptr == save_cond_ptr {
                        break 'l30;
                    } else if self.cur_mod == FI_CODE {
                        p = self.cond_ptr;
                        self.if_line = self.if_line_field(p);
                        self.cur_if = self.name_type(p);
                        self.if_limit = self.type_(p);
                        self.cond_ptr = self.link(p);
                        self.free_node(p, IF_NODE_SIZE);
                    }
                };
                self.cur_if = self.cur_mod;
                self.if_line = self.line;
                if self.cur_mod == FI_CODE {
                    p = self.cond_ptr;
                    self.if_line = self.if_line_field(p);
                    self.cur_if = self.name_type(p);
                    self.if_limit = self.type_(p);
                    self.cond_ptr = self.link(p);
                    self.free_node(p, IF_NODE_SIZE);
                } else if self.cur_mod == ELSE_IF_CODE {
                    continue 'l21_loop;
                } else {
                    self.cur_exp = TRUE_CODE;
                    new_if_limit = FI_CODE;
                    self.get_x_next();
                    continue 'l40_loop;
                };
                break 'l40_loop;
            };
            break 'l21_loop;
        };
    }
}
