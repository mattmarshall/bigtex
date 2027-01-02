//! Expanding the next token: macros, marks and `\csname`.
//!
//! Methods of [`Tex`]:
//!
//! - [`macro_call`](crate::Tex::macro_call): Invokes a user-defined control sequence.
//! - [`insert_relax`](crate::Tex::insert_relax): Sometimes the expansion looks too far ahead, so we want to insert a harmless `\relax` into the user’s input.
//! - [`expand`](crate::Tex::expand): ~~~text Only a dozen or so command codes |>max_command| can possibly be returned by |get_next|; in increasing order, they are |undefined_cs|, |expand_after|, |no_expand|, |input|, |if_test|, |fi_or_else|, |cs_name|, |convert|, |the|, |top_bot_mark|, |call|, |long_call|, |outer_call|, |long_outer_call|, and |end_template|.{\emergencystretch=40pt\par} ~~~
//! - [`get_x_token`](crate::Tex::get_x_token): Sets `cur_cmd`, `cur_chr`, `cur_tok`, and expands macros.
//! - [`x_token`](crate::Tex::x_token): `get_x_token` without the initial `get_next`.
//!
//! # Expanding the next token
//!
//! Part 25 of the book, §394 to §433.
//!
//! ## §398
//!
//! It takes only a little shuffling to do what TeX calls `\expandafter`.
//!
//! ## §399
//!
//! The implementation of `\noexpand` is a bit trickier, because it is
//! necessary to insert a special ‘[`dont_expand`]’ marker into TeX’s reading
//! mechanism.  This special marker is processed by [`get_next`], but it does
//! not slow down the inner loop.
//!
//! Since `\outer` macros might arise here, we must also
//! clear the [`scanner_status`] temporarily.
//!
//! ## §400
//!
//! The `\pdfprimitive` handling. If the primitive meaning of the next
//! token is an expandable command, it suffices to replace the current
//! token with the primitive one and restart [`expand`].
//!
//! Otherwise, the token we just read has to be pushed back, as well
//! as a token matching the internal form of `\pdfprimitive`, that is
//! sneaked in as an alternate form of [`ignore_spaces`].
//!
//! Simply pushing back a token that matches the correct internal command
//! does not work, because approach would not survive roundtripping to a
//! temporary file.
//!
//! ## §401
//!
//! This block deals with unexpandable `\primitive` appearing at a spot where
//! an integer or an internal values should have been found. It fetches the
//! next token then resets [`cur_cmd`], [`cur_cs`], and [`cur_tok`], based on the
//! primitive value of that token. No expansion takes place, because the
//! next token may be all sorts of things. This could trigger further
//! expansion creating new errors.
//!
//! ## §403
//!
//! The [`expand`] procedure and some other routines that construct token
//! lists find it convenient to use the following macros, which are valid only if
//! the variables `p` and `q` are reserved for token-list building.
//!
//! ## §407
//!
//! An [`end_template`] command is effectively changed to an [`endv`] command
//! by the following code. (The reason for this is discussed below; the
//! [`frozen_end_template`] at the end of the template has passed the
//! [`check_outer_validity`] test, so its mission of error detection has been
//! accomplished.)
//!
//! ## §408
//!
//! The processing of `\input` involves the [`start_input`] subroutine,
//! which will be declared later; the processing of `\endinput` is trivial.
//!
//! ## §414
//!
//! A control sequence that has been `\def`’ed by the user is expanded by
//! TeX’s [`macro_call`] procedure.
//!
//! Before we get into the details of [`macro_call`], however, let’s consider the
//! treatment of primitives like `\topmark`, since they are essentially
//! macros without parameters. The token lists for such marks are kept in a
//! global array of five pointers; we refer to the individual entries of this
//! array by symbolic names [`top_mark`], etc. The value of [`top_mark`] is either
//! `null` or a pointer to the reference count of a token list.
//!
//! ## §418
//!
//! The following code is activated when `cur_cmd=top_bot_mark` and
//! when [`cur_chr`] is a code like [`top_mark_code`].
//!
//! ## §419
//!
//! Now let’s consider [`macro_call`] itself, which is invoked when TeX is
//! scanning a control sequence whose [`cur_cmd`] is either [`call`], [`long_call`],
//! [`outer_call`], or [`long_outer_call`].  The control sequence definition
//! appears in the token list whose reference count is in location [`cur_chr`]
//! of [`mem`].
//!
//! The global variable [`long_state`] will be set to [`call`] or to [`long_call`],
//! depending on whether or not the control sequence disallows `\par`
//! in its parameters. The [`get_next`] routine will set [`long_state`] to
//! [`outer_call`] and emit `\par`, if a file ends or if an `\outer`
//! control sequence occurs in the midst of an argument.
//!
//! ## §420
//!
//! The parameters, if any, must be scanned before the macro is expanded.
//! Parameters are token lists without reference counts. They are placed on
//! an auxiliary stack called [`pstack`] while they are being scanned, since
//! the [`param_stack`] may be losing entries during the matching process.
//! (Note that [`param_stack`] can’t be gaining entries, since [`macro_call`] is
//! the only routine that puts anything onto [`param_stack`], and it
//! is not recursive.)
//!
//! ## §422
//!
//! Before we put a new token list on the input stack, it is wise to clean off
//! all token lists that have recently been depleted. Then a user macro that ends
//! with a call to itself will not require unbounded stack space.
//!
//! ## §423
//!
//! At this point, the reader will find it advisable to review the explanation
//! of token list format that was presented earlier, since many aspects of that
//! format are of importance chiefly in the [`macro_call`] routine.
//!
//! The token list might begin with a string of compulsory tokens before the
//! first [`match`] or [`end_match`]. In that case the macro name is supposed to be
//! followed by those tokens; the following program will set `s=null` to
//! represent this restriction. Otherwise `s` will be set to the first token of
//! a string that will delimit the next parameter.
//!
//! ## §424
//!
//! If [`info(r)`] is a [`match`] or [`end_match`] command, it cannot be equal to
//! any token found by [`get_token`]. Therefore an undelimited parameter—i.e.,
//! a [`match`] that is immediately followed by [`match`] or [`end_match`]—will
//! always fail the test ‘`cur_tok=info(r)`’ in the following algorithm.
//!
//! ## §426
//!
//! A slightly subtle point arises here: When the parameter delimiter ends
//! with ‘`#{`’, the token list will have a left brace both before and
//! after the [`end_match`]. Only one of these should affect the
//! [`align_state`], but both will be scanned, so we must make a correction.
//!
//! ## §428
//!
//! If `long_state=outer_call`, a runaway argument has already been reported.
//!
//! ## §429
//!
//! When the following code becomes active, we have matched tokens from `s` to
//! the predecessor of `r`, and we have found that `cur_tok<>info(r)`. An
//! interesting situation now presents itself: If the parameter is to be
//! delimited by a string such as ‘`ab`’, and if we have scanned ‘`aa`’,
//! we want to contribute one ‘`a`’ to the current parameter and resume
//! looking for a ‘`b`’. The program must account for such partial matches and
//! for others that can be quite complex.  But most of the time we have `s=r`
//! and nothing needs to be done.
//!
//! Incidentally, it is possible for `\par` tokens to sneak in to certain
//! parameters of non-`\long` macros. For example, consider a case like
//! ‘`\def\a#1\par!{...}`’ where the first `\par` is not followed
//! by an exclamation point. In such situations it does not seem appropriate
//! to prohibit the `\par`, so TeX keeps quiet about this bending of
//! the rules.
//!
//! ## §432
//!
//! If the parameter consists of a single group enclosed in braces, we must
//! strip off the enclosing braces. That’s why `rbrace_ptr` was introduced.
//!
//! [`align_state`]: field@crate::input::Input::align_state
//! [`call`]: crate::commands::CALL
//! [`check_outer_validity`]: crate::Tex::check_outer_validity
//! [`cur_chr`]: field@crate::input::Input::cur_chr
//! [`cur_cmd`]: field@crate::input::Input::cur_cmd
//! [`cur_cs`]: field@crate::input::Input::cur_cs
//! [`cur_tok`]: field@crate::input::Input::cur_tok
//! [`dont_expand`]: crate::commands::DONT_EXPAND
//! [`end_match`]: crate::commands::END_MATCH
//! [`end_template`]: crate::commands::END_TEMPLATE
//! [`endv`]: crate::commands::ENDV
//! [`expand`]: crate::Tex::expand
//! [`frozen_end_template`]: crate::equivalents::FROZEN_END_TEMPLATE
//! [`get_next`]: crate::Tex::get_next
//! [`get_token`]: crate::Tex::get_token
//! [`ignore_spaces`]: crate::commands::IGNORE_SPACES
//! [`info(r)`]: crate::memory::Memory::info
//! [`long_call`]: crate::commands::LONG_CALL
//! [`long_outer_call`]: crate::commands::LONG_OUTER_CALL
//! [`long_state`]: field@crate::input::expand::Expansion::long_state
//! [`macro_call`]: crate::Tex::macro_call
//! [`match`]: crate::commands::MATCH
//! [`mem`]: field@crate::memory::Memory::mem
//! [`outer_call`]: crate::commands::OUTER_CALL
//! [`param_stack`]: field@crate::input::Input::param_stack
//! [`pstack`]: field@crate::input::expand::Expansion::pstack
//! [`scanner_status`]: field@crate::input::Input::scanner_status
//! [`start_input`]: crate::Tex::start_input
//! [`top_mark`]: crate::input::expand::Expansion::top_mark
//! [`top_mark_code`]: crate::input::expand::TOP_MARK_CODE

use crate::Tex;
use crate::config::{BUF_SIZE, PARAM_SIZE};
use crate::strings::StrNumber;
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::Pointer;
use crate::memory::nodes::NORMAL;
use crate::memory::tokens::{
    END_MATCH_TOKEN, LEFT_BRACE_LIMIT, MATCH_TOKEN, PROTECTED_TOKEN, RIGHT_BRACE_LIMIT, SPACE_TOKEN,
};
use crate::commands::*;
use crate::equivalents::{FROZEN_ENDV, HASH_BASE, NULL_CS, SINGLE_BASE};
use crate::equivalents::hash::UNDEFINED_PRIMITIVE;
use crate::input::{INSERTED, MACRO, MARK_TEXT, MATCHING, ScannerStatus, TOKEN_LIST, V_TEMPLATE};
use crate::input::conditionals::{FI_CODE, IF_CASE_CODE, IF_CODE, IF_NODE_SIZE, UNLESS_CODE};
use crate::input::scan::CurValLevel;
use crate::etex::MARK_VAL;
use pascal_rt::{boxed, odd};

/// The mark in effect at the current page break.
///
/// §414
pub const BOT_MARK_CODE: i32 = 2;

/// The first mark between [`top_mark`] and [`bot_mark`].
///
/// §414
///
/// [`bot_mark`]: crate::input::expand::Expansion::bot_mark
/// [`top_mark`]: crate::input::expand::Expansion::top_mark
pub const FIRST_MARK_CODE: i32 = 1;

/// The last mark found by `\vsplit`.
///
/// §414
pub const SPLIT_BOT_MARK_CODE: i32 = 4;

/// The first mark found by `\vsplit`.
///
/// §414
pub const SPLIT_FIRST_MARK_CODE: i32 = 3;

/// The mark in effect at the previous page break.
///
/// §414
pub const TOP_MARK_CODE: i32 = 0;

/// Expanding the next token: macros, marks and `\csname`.
pub struct Expansion {
    /// §395
    pub is_in_csname: bool,
    /// Token lists for marks.
    ///
    /// §414
    pub cur_mark: Box<[Pointer]>,
    /// Governs the acceptance of `\par`.
    ///
    /// §419
    pub long_state: CurCmd,
    /// Arguments supplied to a macro.
    ///
    /// §420
    pub pstack: Box<[Pointer]>,
}

impl Default for Expansion {
    fn default() -> Self {
        Expansion {
            is_in_csname: false,
            cur_mark: boxed(5),
            long_state: CurCmd(0),
            pstack: boxed(9),
        }
    }
}

impl Expansion {
    /// §414
    pub fn top_mark(&self) -> i32 {
        self.cur_mark[0].0
    }

    /// §414
    pub fn set_top_mark(&mut self, v: i32) {
        self.cur_mark[0] = Pointer(v);
    }

    /// §414
    pub fn first_mark(&self) -> i32 {
        self.cur_mark[1].0
    }

    /// §414
    pub fn set_first_mark(&mut self, v: i32) {
        self.cur_mark[1] = Pointer(v);
    }

    /// §414
    pub fn bot_mark(&self) -> i32 {
        self.cur_mark[2].0
    }

    /// §414
    pub fn set_bot_mark(&mut self, v: i32) {
        self.cur_mark[2] = Pointer(v);
    }

    /// §414
    pub fn split_first_mark(&self) -> i32 {
        self.cur_mark[3].0
    }

    /// §414
    pub fn set_split_first_mark(&mut self, v: i32) {
        self.cur_mark[3] = Pointer(v);
    }

    /// §414
    pub fn split_bot_mark(&self) -> i32 {
        self.cur_mark[4].0
    }

    /// §414
    pub fn set_split_bot_mark(&mut self, v: i32) {
        self.cur_mark[4] = Pointer(v);
    }
}

/// # Expanding the next token: macros, marks and `\csname`
///
/// See [`input::expand`](crate::input::expand).
impl Tex {
    /// Invokes a user-defined control sequence.
    ///
    /// After parameter scanning is complete, the parameters are moved to the
    /// [`param_stack`]. Then the macro body is fed to the scanner; in other words,
    /// `macro_call` places the defined text of the control sequence at the
    /// top of TeX’s input stack, so that [`get_next`] will proceed to read it
    /// next.
    ///
    /// The global variable [`cur_cs`] contains the [`eqtb`] address of the control sequence
    /// being expanded, when `macro_call` begins. If this control sequence has not been
    /// declared `\long`, i.e., if its command code in the [`eq_type`] field is
    /// not [`long_call`] or [`long_outer_call`], its parameters are not allowed to contain
    /// the control sequence `\par`. If an illegal `\par` appears, the macro
    /// call is aborted, and the `\par` will be rescanned.
    ///
    /// §421
    ///
    /// [`cur_cs`]: field@crate::input::Input::cur_cs
    /// [`eq_type`]: crate::equivalents::Equivalents::eq_type
    /// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
    /// [`get_next`]: crate::Tex::get_next
    /// [`long_call`]: crate::commands::LONG_CALL
    /// [`long_outer_call`]: crate::commands::LONG_OUTER_CALL
    /// [`param_stack`]: field@crate::input::Input::param_stack
    pub fn macro_call(&mut self) -> Result<(), Exit> {
        let mut r: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut t: Pointer = Pointer(0);
        let mut u: Pointer = Pointer(0);
        let mut v: Pointer = Pointer(0);
        let mut rbrace_ptr: Pointer = Pointer(0);
        let mut n: i32 = 0;
        let mut unbalance: i32 = 0;
        let mut m: i32 = 0;
        let mut ref_count: Pointer = Pointer(0);
        let mut save_scanner_status: ScannerStatus = ScannerStatus(0);
        let mut save_warning_index: Pointer = Pointer(0);
        let mut match_chr: StrNumber = StrNumber(0);
        'l10: {
            save_scanner_status = self.input.scanner_status;
            save_warning_index = self.input.warning_index;
            self.input.warning_index = self.input.cur_cs;
            ref_count = Pointer(self.input.cur_chr);
            r = self.memory.link(ref_count);
            n = 0;
            if self.equivalents.tracing_macros() > 0 {
                self.equivalents.begin_diagnostic(&mut self.errors, &mut self.printer);
                self.printer.print_ln();
                self.strings
                    .print_cs(
                        self.input.warning_index.0,
                        &mut self.equivalents,
                        &mut self.printer,
                    );
                self.token_show(ref_count);
                self.equivalents
                    .end_diagnostic(false, &mut self.printer, &mut self.strings);
            }
            if self.memory.info(r) == PROTECTED_TOKEN {
                r = self.memory.link(r);
            }
            if self.memory.info(r) != END_MATCH_TOKEN {
                self.input.scanner_status = MATCHING;
                unbalance = 0;
                self.expansion.long_state = self
                    .equivalents
                    .eq_type(self.input.cur_cs.0);
                if self.expansion.long_state >= OUTER_CALL {
                    self.expansion.long_state = CurCmd(self.expansion.long_state.0 - 2);
                }
                loop {
                    'l40: {
                        self.memory.set_link(Pointer(4999996), Pointer(0));
                        if self.memory.info(r) > 3583
                            || self.memory.info(r) < MATCH_TOKEN
                        {
                            s = Pointer(0);
                        } else {
                            match_chr = StrNumber(self.memory.info(r) - MATCH_TOKEN);
                            s = self.memory.link(r);
                            r = s;
                            p = Pointer(4999996);
                            m = 0;
                        };
                        'l22_loop: loop {
                            self.get_token()?;
                            if self.input.cur_tok == self.memory.info(r) {
                                r = self.memory.link(r);
                                if self.memory.info(r) >= MATCH_TOKEN
                                    && self.memory.info(r) <= END_MATCH_TOKEN
                                {
                                    if self.input.cur_tok < LEFT_BRACE_LIMIT {
                                        self.input.align_state -= 1;
                                    }
                                    break 'l40;
                                } else {
                                    continue 'l22_loop;
                                };
                            }
                            if s != r {
                                if s == 0 {
                                    if self.errors.interaction == ERROR_STOP_MODE {}
                                    self.printer
                                        .print_nl(
                                            StrNumber(264),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                    self.printer
                                        .print(726, &mut self.equivalents, &mut self.strings);
                                    self.equivalents
                                        .sprint_cs(
                                            self.input.warning_index,
                                            &mut self.printer,
                                            &mut self.strings,
                                        );
                                    self.printer
                                        .print(727, &mut self.equivalents, &mut self.strings);
                                    self.errors.help_ptr = 4;
                                    self.errors.help_line[3] = StrNumber(728);
                                    self.errors.help_line[2] = StrNumber(729);
                                    self.errors.help_line[1] = StrNumber(730);
                                    self.errors.help_line[0] = StrNumber(731);
                                    self.error()?;
                                    break 'l10;
                                } else {
                                    t = s;
                                    loop {
                                        q = self.get_avail()?;
                                        self.memory.set_link(p, q);
                                        self.memory.set_info(q, self.memory.info(t));
                                        p = q;
                                        m += 1;
                                        u = self.memory.link(t);
                                        v = s;
                                        'l30: loop {
                                            if u == r {
                                                if self.input.cur_tok != self.memory.info(v) {
                                                    break 'l30;
                                                } else {
                                                    r = self.memory.link(v);
                                                    continue 'l22_loop;
                                                };
                                            }
                                            if self.memory.info(u) != self.memory.info(v) {
                                                break 'l30;
                                            }
                                            u = self.memory.link(u);
                                            v = self.memory.link(v);
                                        };
                                        t = self.memory.link(t);
                                        if t == r {
                                            break;
                                        }
                                    };
                                    r = s;
                                };
                            }
                            if self.input.cur_tok == self.input.par_token {
                                if self.expansion.long_state != LONG_CALL {
                                    if self.expansion.long_state == CALL {
                                        self.runaway();
                                        if self.errors.interaction == ERROR_STOP_MODE {}
                                        self.printer
                                            .print_nl(
                                                StrNumber(264),
                                                &mut self.equivalents,
                                                &mut self.strings,
                                            );
                                        self.printer
                                            .print(721, &mut self.equivalents, &mut self.strings);
                                        self.equivalents
                                            .sprint_cs(
                                                self.input.warning_index,
                                                &mut self.printer,
                                                &mut self.strings,
                                            );
                                        self.printer
                                            .print(722, &mut self.equivalents, &mut self.strings);
                                        self.errors.help_ptr = 3;
                                        self.errors.help_line[2] = StrNumber(723);
                                        self.errors.help_line[1] = StrNumber(724);
                                        self.errors.help_line[0] = StrNumber(725);
                                        self.back_error()?;
                                    }
                                    self.expansion.pstack[n as usize] = self
                                        .memory
                                        .link(Pointer(4999996));
                                    self.input.align_state -= unbalance;
                                    for i0 in 0..=n {
                                        m = i0;
                                        self.memory.flush_list(self.expansion.pstack[m as usize]);
                                    }
                                    break 'l10;
                                }
                            }
                            if self.input.cur_tok < RIGHT_BRACE_LIMIT {
                                if self.input.cur_tok < LEFT_BRACE_LIMIT {
                                    unbalance = 1;
                                    'l31: loop {
                                        q = self.memory.avail;
                                        if q == 0 {
                                            q = self.get_avail()?;
                                        } else {
                                            self.memory.avail = self.memory.link(q);
                                            self.memory.set_link(q, Pointer(0));
                                            self.memory.dyn_used += 1;
                                        };
                                        self.memory.set_link(p, q);
                                        self.memory.set_info(q, self.input.cur_tok);
                                        p = q;
                                        self.get_token()?;
                                        if self.input.cur_tok == self.input.par_token {
                                            if self.expansion.long_state != LONG_CALL {
                                                if self.expansion.long_state == CALL {
                                                    self.runaway();
                                                    if self.errors.interaction == ERROR_STOP_MODE {}
                                                    self.printer
                                                        .print_nl(
                                                            StrNumber(264),
                                                            &mut self.equivalents,
                                                            &mut self.strings,
                                                        );
                                                    self.printer
                                                        .print(721, &mut self.equivalents, &mut self.strings);
                                                    self.equivalents
                                                        .sprint_cs(
                                                            self.input.warning_index,
                                                            &mut self.printer,
                                                            &mut self.strings,
                                                        );
                                                    self.printer
                                                        .print(722, &mut self.equivalents, &mut self.strings);
                                                    self.errors.help_ptr = 3;
                                                    self.errors.help_line[2] = StrNumber(723);
                                                    self.errors.help_line[1] = StrNumber(724);
                                                    self.errors.help_line[0] = StrNumber(725);
                                                    self.back_error()?;
                                                }
                                                self.expansion.pstack[n as usize] = self
                                                    .memory
                                                    .link(Pointer(4999996));
                                                self.input.align_state -= unbalance;
                                                for i1 in 0..=n {
                                                    m = i1;
                                                    self.memory.flush_list(self.expansion.pstack[m as usize]);
                                                }
                                                break 'l10;
                                            }
                                        }
                                        if self.input.cur_tok < RIGHT_BRACE_LIMIT {
                                            if self.input.cur_tok < LEFT_BRACE_LIMIT {
                                                unbalance += 1;
                                            } else {
                                                unbalance -= 1;
                                                if unbalance == 0 {
                                                    break 'l31;
                                                }
                                            };
                                        }
                                    };
                                    rbrace_ptr = p;
                                    q = self.get_avail()?;
                                    self.memory.set_link(p, q);
                                    self.memory.set_info(q, self.input.cur_tok);
                                    p = q;
                                } else {
                                    self.back_input()?;
                                    if self.errors.interaction == ERROR_STOP_MODE {}
                                    self.printer
                                        .print_nl(
                                            StrNumber(264),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                    self.printer
                                        .print(713, &mut self.equivalents, &mut self.strings);
                                    self.equivalents
                                        .sprint_cs(
                                            self.input.warning_index,
                                            &mut self.printer,
                                            &mut self.strings,
                                        );
                                    self.printer
                                        .print(714, &mut self.equivalents, &mut self.strings);
                                    self.errors.help_ptr = 6;
                                    self.errors.help_line[5] = StrNumber(715);
                                    self.errors.help_line[4] = StrNumber(716);
                                    self.errors.help_line[3] = StrNumber(717);
                                    self.errors.help_line[2] = StrNumber(718);
                                    self.errors.help_line[1] = StrNumber(719);
                                    self.errors.help_line[0] = StrNumber(720);
                                    self.input.align_state += 1;
                                    self.expansion.long_state = CALL;
                                    self.input.cur_tok = self.input.par_token;
                                    self.ins_error()?;
                                    continue 'l22_loop;
                                };
                            } else {
                                if self.input.cur_tok == SPACE_TOKEN {
                                    if self.memory.info(r) <= END_MATCH_TOKEN {
                                        if self.memory.info(r) >= MATCH_TOKEN {
                                            continue 'l22_loop;
                                        }
                                    }
                                }
                                q = self.get_avail()?;
                                self.memory.set_link(p, q);
                                self.memory.set_info(q, self.input.cur_tok);
                                p = q;
                            };
                            m += 1;
                            if self.memory.info(r) > END_MATCH_TOKEN {
                                continue 'l22_loop;
                            }
                            if self.memory.info(r) < MATCH_TOKEN {
                                continue 'l22_loop;
                            }
                            break 'l22_loop;
                        };
                    };
                    if s != 0 {
                        if m == 1 && self.memory.info(p) < RIGHT_BRACE_LIMIT {
                            self.memory.set_link(rbrace_ptr, Pointer(0));
                            self.memory.set_link(p, self.memory.avail);
                            self.memory.avail = p;
                            self.memory.dyn_used -= 1;
                            p = self.memory.link(Pointer(4999996));
                            self.expansion.pstack[n as usize] = self.memory.link(p);
                            self.memory.set_link(p, self.memory.avail);
                            self.memory.avail = p;
                            self.memory.dyn_used -= 1;
                        } else {
                            self.expansion.pstack[n as usize] = self
                                .memory
                                .link(Pointer(4999996));
                        };
                        n += 1;
                        if self.equivalents.tracing_macros() > 0 {
                            self.equivalents
                                .begin_diagnostic(&mut self.errors, &mut self.printer);
                            self.printer
                                .print_nl(
                                    match_chr,
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.printer
                                .print_int(n, &mut self.equivalents, &mut self.strings);
                            self.printer
                                .print(732, &mut self.equivalents, &mut self.strings);
                            self.show_token_list(
                                self.expansion.pstack[(n - 1) as usize].0,
                                0,
                                1000,
                            );
                            self.equivalents
                                .end_diagnostic(
                                    false,
                                    &mut self.printer,
                                    &mut self.strings,
                                );
                        }
                    }
                    if self.memory.info(r) == END_MATCH_TOKEN {
                        break;
                    }
                };
            }
            while self.input.state() == TOKEN_LIST && self.input.loc() == 0
                && self.input.token_type() != V_TEMPLATE
            {
                self.end_token_list()?;
            }
            self.begin_token_list(ref_count, MACRO)?;
            self.input.set_name(self.input.warning_index.0);
            self.input.set_loc(self.memory.link(r).0);
            if n > 0 {
                if self.input.param_ptr + n > self.input.max_param_stack {
                    self.input.max_param_stack = self.input.param_ptr + n;
                    if self.input.max_param_stack > PARAM_SIZE {
                        return Err(Exit::Overflow(StrNumber(712), PARAM_SIZE));
                    }
                }
                for i2 in 0..=n - 1 {
                    m = i2;
                    self.input.param_stack[(self.input.param_ptr + m) as usize] = self
                        .expansion
                        .pstack[m as usize];
                }
                self.input.param_ptr += n;
            }
        };
        self.input.scanner_status = save_scanner_status;
        self.input.warning_index = save_warning_index;
        Ok(())
    }

    /// Sometimes the expansion looks too far ahead, so we want to insert
    /// a harmless `\relax` into the user’s input.
    ///
    /// §411
    pub fn insert_relax(&mut self) -> Result<(), Exit> {
        self.input.cur_tok = (4095 + self.input.cur_cs).0;
        self.back_input()?;
        self.input.cur_tok = 619616;
        self.back_input()?;
        self.input.set_token_type(INSERTED);
        Ok(())
    }

    /// ~~~text
    /// Only a dozen or so command codes |>max_command| can possibly be returned by
    /// |get_next|; in increasing order, they are |undefined_cs|, |expand_after|,
    /// |no_expand|, |input|, |if_test|, |fi_or_else|, |cs_name|, |convert|, |the|,
    /// |top_bot_mark|, |call|, |long_call|, |outer_call|, |long_outer_call|, and
    /// |end_template|.{\emergencystretch=40pt\par}
    /// ~~~
    ///
    /// The `expand` subroutine is used when `cur_cmd>max_command`. It removes a
    /// “call” or a conditional or one of the other special operations just
    /// listed.  It follows that `expand` might invoke itself recursively. In all
    /// cases, `expand` destroys the current token, but it sets things up so that
    /// the next [`get_next`] will deliver the appropriate next token. The value of
    /// [`cur_tok`] need not be known when `expand` is called.
    ///
    /// Since several of the basic scanning routines communicate via global variables,
    /// their values are saved as local variables of `expand` so that
    /// recursive calls don’t invalidate them.
    ///
    /// §394
    ///
    /// [`cur_tok`]: field@crate::input::Input::cur_tok
    /// [`get_next`]: crate::Tex::get_next
    pub fn expand(&mut self) -> Result<(), Exit> {
        let mut t: i32 = 0;
        let mut b: bool = false;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut j: i32 = 0;
        let mut cv_backup: i32 = 0;
        let mut cvl_backup: CurValLevel = CurValLevel(0);
        let mut radix_backup: i32 = 0;
        let mut co_backup: i32 = 0;
        let mut backup_backup: Pointer = Pointer(0);
        let mut save_scanner_status: ScannerStatus = ScannerStatus(0);
        cv_backup = self.scanner.cur_val;
        cvl_backup = self.scanner.cur_val_level;
        radix_backup = self.scanner.radix;
        co_backup = self.scanner.cur_order;
        backup_backup = self.memory.link(Pointer(4999986));
        'l21_loop: loop {
            if self.input.cur_cmd < CALL {
                if self.equivalents.tracing_commands() > 1 {
                    self.show_cur_cmd_chr();
                }
                match self.input.cur_cmd {
                    TOP_BOT_MARK => {
                        t = self.input.cur_chr % 5;
                        if self.input.cur_chr >= 5 {
                            self.scan_register_num()?;
                        } else {
                            self.scanner.cur_val = 0;
                        };
                        if self.scanner.cur_val == 0 {
                            self.etex.cur_ptr = self.expansion.cur_mark[t as usize];
                        } else {
                            self.find_sa_element(MARK_VAL, self.scanner.cur_val, false)?;
                            if self.etex.cur_ptr != 0 {
                                if odd(t) {
                                    self.etex.cur_ptr = self
                                        .memory
                                        .link(self.etex.cur_ptr + t / 2 + 1);
                                } else {
                                    self.etex.cur_ptr = Pointer(
                                        self.memory.info(self.etex.cur_ptr + t / 2 + 1),
                                    );
                                };
                            }
                        };
                        if self.etex.cur_ptr != 0 {
                            self.begin_token_list(self.etex.cur_ptr, MARK_TEXT)?;
                        }
                    }
                    EXPAND_AFTER => {
                        if self.input.cur_chr == 0 {
                            self.get_token()?;
                            t = self.input.cur_tok;
                            self.get_token()?;
                            if self.input.cur_cmd > MAX_COMMAND {
                                self.expand()?;
                            } else {
                                self.back_input()?;
                            };
                            self.input.cur_tok = t;
                            self.back_input()?;
                        } else {
                            self.get_token()?;
                            if self.input.cur_cmd == IF_TEST
                                && self.input.cur_chr != IF_CASE_CODE
                            {
                                self.input.cur_chr += UNLESS_CODE;
                                continue 'l21_loop;
                            }
                            if self.errors.interaction == ERROR_STOP_MODE {}
                            self.printer
                                .print_nl(
                                    StrNumber(264),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.printer
                                .print(775, &mut self.equivalents, &mut self.strings);
                            self.printer
                                .print_esc(
                                    StrNumber(918),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.printer
                                .print(2021, &mut self.equivalents, &mut self.strings);
                            self.print_cmd_chr(self.input.cur_cmd, self.input.cur_chr);
                            self.printer
                                .print_char(39, &mut self.equivalents, &mut self.strings);
                            self.errors.help_ptr = 1;
                            self.errors.help_line[0] = StrNumber(691);
                            self.back_error()?;
                        };
                    }
                    NO_EXPAND => {
                        if self.input.cur_chr == 0 {
                            save_scanner_status = self.input.scanner_status;
                            self.input.scanner_status = ScannerStatus(NORMAL);
                            self.get_token()?;
                            self.input.scanner_status = save_scanner_status;
                            t = self.input.cur_tok;
                            self.back_input()?;
                            if t >= 4095 {
                                p = self.get_avail()?;
                                self.memory.set_info(p, 619618);
                                self.memory.set_link(p, Pointer(self.input.loc()));
                                self.input.set_start(p.0);
                                self.input.set_loc(p.0);
                            }
                        } else {
                            save_scanner_status = self.input.scanner_status;
                            self.input.scanner_status = ScannerStatus(NORMAL);
                            self.get_token()?;
                            self.input.scanner_status = save_scanner_status;
                            if self.input.cur_cs < HASH_BASE {
                                self.input.cur_cs = self
                                    .strings
                                    .prim_lookup(
                                        StrNumber((self.input.cur_cs - SINGLE_BASE).0),
                                        &mut self.equivalents,
                                    )?;
                            } else {
                                self.input.cur_cs = self
                                    .strings
                                    .prim_lookup(
                                        self.equivalents.text(self.input.cur_cs),
                                        &mut self.equivalents,
                                    )?;
                            };
                            if self.input.cur_cs != UNDEFINED_PRIMITIVE {
                                t = self.equivalents.prim_eq_type(self.input.cur_cs).0;
                                if t > MAX_COMMAND.0 {
                                    self.input.cur_cmd = CurCmd(t);
                                    self.input.cur_chr = self
                                        .equivalents
                                        .prim_equiv(self.input.cur_cs);
                                    self.input.cur_tok = self.input.cur_cmd.0 * 256
                                        + self.input.cur_chr;
                                    self.input.cur_cs = Pointer(0);
                                    continue 'l21_loop;
                                } else {
                                    self.back_input()?;
                                    p = self.get_avail()?;
                                    self.memory.set_info(p, 619619);
                                    self.memory.set_link(p, Pointer(self.input.loc()));
                                    self.input.set_loc(p.0);
                                    self.input.set_start(p.0);
                                };
                            }
                        };
                    }
                    CS_NAME => {
                        r = self.get_avail()?;
                        p = r;
                        b = self.expansion.is_in_csname;
                        self.expansion.is_in_csname = true;
                        loop {
                            self.get_x_token()?;
                            if self.input.cur_cs == 0 {
                                q = self.get_avail()?;
                                self.memory.set_link(p, q);
                                self.memory.set_info(q, self.input.cur_tok);
                                p = q;
                            }
                            if self.input.cur_cs != 0 {
                                break;
                            }
                        };
                        if self.input.cur_cmd != END_CS_NAME {
                            if self.errors.interaction == ERROR_STOP_MODE {}
                            self.printer
                                .print_nl(
                                    StrNumber(264),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.printer
                                .print(701, &mut self.equivalents, &mut self.strings);
                            self.printer
                                .print_esc(
                                    StrNumber(573),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.printer
                                .print(702, &mut self.equivalents, &mut self.strings);
                            self.errors.help_ptr = 2;
                            self.errors.help_line[1] = StrNumber(703);
                            self.errors.help_line[0] = StrNumber(704);
                            self.back_error()?;
                        }
                        self.expansion.is_in_csname = b;
                        j = self.input.first;
                        p = self.memory.link(r);
                        while p != 0 {
                            if j >= self.input.max_buf_stack {
                                self.input.max_buf_stack = j + 1;
                                if self.input.max_buf_stack == BUF_SIZE {
                                    return Err(Exit::Overflow(StrNumber(258), BUF_SIZE));
                                }
                            }
                            self.input.buffer[j as usize] = (self.memory.info(p) % 256)
                                as u8;
                            j += 1;
                            p = self.memory.link(p);
                        }
                        if j > self.input.first + 1 {
                            self.equivalents.no_new_control_sequence = false;
                            self.input.cur_cs = self
                                .strings
                                .id_lookup(
                                    self.input.first,
                                    j - self.input.first,
                                    &mut self.equivalents,
                                    &mut self.input,
                                )?;
                            self.equivalents.no_new_control_sequence = true;
                        } else if j == self.input.first {
                            self.input.cur_cs = Pointer(NULL_CS);
                        } else {
                            self.input.cur_cs = Pointer(
                                SINGLE_BASE
                                    + self.input.buffer[self.input.first as usize] as i32,
                            );
                        };
                        self.memory.flush_list(r);
                        if self.equivalents.eq_type(self.input.cur_cs.0) == UNDEFINED_CS
                        {
                            self.eq_define(self.input.cur_cs, RELAX, 256)?;
                        }
                        self.input.cur_tok = (self.input.cur_cs + 4095).0;
                        self.back_input()?;
                    }
                    CONVERT => {
                        self.conv_toks()?;
                    }
                    THE => {
                        self.ins_the_toks()?;
                    }
                    IF_TEST => {
                        self.conditional()?;
                    }
                    FI_OR_ELSE => {
                        if self.equivalents.tracing_ifs() > 0 {
                            if self.equivalents.tracing_commands() <= 1 {
                                self.show_cur_cmd_chr();
                            }
                        }
                        if self.input.cur_chr > self.conditionals.if_limit {
                            if self.conditionals.if_limit == IF_CODE {
                                self.insert_relax()?;
                            } else {
                                if self.errors.interaction == ERROR_STOP_MODE {}
                                self.printer
                                    .print_nl(
                                        StrNumber(264),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(922, &mut self.equivalents, &mut self.strings);
                                self.print_cmd_chr(FI_OR_ELSE, self.input.cur_chr);
                                self.errors.help_ptr = 1;
                                self.errors.help_line[0] = StrNumber(923);
                                self.error()?;
                            };
                        } else {
                            while self.input.cur_chr != FI_CODE {
                                self.pass_text()?;
                            }
                            if self.etex.if_stack[self.input.in_open as usize]
                                == self.conditionals.cond_ptr
                            {
                                self.if_warning();
                            }
                            p = self.conditionals.cond_ptr;
                            self.conditionals.if_line = self.memory.if_line_field(p);
                            self.conditionals.cur_if = self.memory.subtype(p);
                            self.conditionals.if_limit = self.memory.type_(p).0;
                            self.conditionals.cond_ptr = self.memory.link(p);
                            self.memory.free_node(p, IF_NODE_SIZE);
                        };
                    }
                    INPUT => {
                        if self.input.cur_chr == 1 {
                            self.input.force_eof = true;
                        } else if self.input.cur_chr == 2 {
                            self.pseudo_start()?;
                        } else if self.files.name_in_progress {
                            self.insert_relax()?;
                        } else {
                            self.start_input()?;
                        };
                    }
                    _ => {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.printer
                            .print_nl(
                                StrNumber(264),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(695, &mut self.equivalents, &mut self.strings);
                        self.errors.help_ptr = 5;
                        self.errors.help_line[4] = StrNumber(696);
                        self.errors.help_line[3] = StrNumber(697);
                        self.errors.help_line[2] = StrNumber(698);
                        self.errors.help_line[1] = StrNumber(699);
                        self.errors.help_line[0] = StrNumber(700);
                        self.error()?;
                    }
                };
            } else if self.input.cur_cmd < END_TEMPLATE {
                self.macro_call()?;
            } else {
                self.input.cur_tok = 619615;
                self.back_input()?;
            };
            self.scanner.cur_val = cv_backup;
            self.scanner.cur_val_level = cvl_backup;
            self.scanner.radix = radix_backup;
            self.scanner.cur_order = co_backup;
            self.memory.set_link(Pointer(4999986), backup_backup);
            break 'l21_loop;
        };
        Ok(())
    }

    /// Sets [`cur_cmd`], [`cur_chr`], [`cur_tok`], and expands macros.
    ///
    /// Here is a recursive procedure that is TeX’s usual way to get the
    /// next token of input. It has been slightly optimized to take account of
    /// common cases.
    ///
    /// §412
    ///
    /// [`cur_chr`]: field@crate::input::Input::cur_chr
    /// [`cur_cmd`]: field@crate::input::Input::cur_cmd
    /// [`cur_tok`]: field@crate::input::Input::cur_tok
    pub fn get_x_token(&mut self) -> Result<(), Exit> {
        'l30: {
            'l20_loop: loop {
                self.get_next()?;
                if self.input.cur_cmd <= MAX_COMMAND {
                    break 'l30;
                }
                if self.input.cur_cmd >= CALL {
                    if self.input.cur_cmd < END_TEMPLATE {
                        self.macro_call()?;
                    } else {
                        self.input.cur_cs = Pointer(FROZEN_ENDV);
                        self.input.cur_cmd = ENDV;
                        break 'l30;
                    };
                } else {
                    self.expand()?;
                };
                continue 'l20_loop;
            };
        };
        if self.input.cur_cs == 0 {
            self.input.cur_tok = self.input.cur_cmd.0 * 256 + self.input.cur_chr;
        } else {
            self.input.cur_tok = (4095 + self.input.cur_cs).0;
        };
        Ok(())
    }

    /// [`get_x_token`] without the initial [`get_next`].
    ///
    /// The [`get_x_token`] procedure is essentially equivalent to two consecutive
    /// procedure calls: `get_next; x_token`.
    ///
    /// §413
    ///
    /// [`get_next`]: crate::Tex::get_next
    /// [`get_x_token`]: crate::Tex::get_x_token
    pub fn x_token(&mut self) -> Result<(), Exit> {
        while self.input.cur_cmd > MAX_COMMAND {
            self.expand()?;
            self.get_next()?;
        }
        if self.input.cur_cs == 0 {
            self.input.cur_tok = self.input.cur_cmd.0 * 256 + self.input.cur_chr;
        } else {
            self.input.cur_tok = (4095 + self.input.cur_cs).0;
        };
        Ok(())
    }
}
