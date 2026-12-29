//! Part 25: Expanding the next token
//!
//! # §398
//!
//! It takes only a little shuffling to do what TeX calls `\expandafter`.
//!
//! # §399
//!
//! The implementation of `\noexpand` is a bit trickier, because it is
//! necessary to insert a special ‘`dont_expand`’ marker into TeX’s reading
//! mechanism.  This special marker is processed by `get_next`, but it does
//! not slow down the inner loop.
//!
//! Since `\outer` macros might arise here, we must also
//! clear the `scanner_status` temporarily.
//!
//! # §400
//!
//! The `\pdfprimitive` handling. If the primitive meaning of the next
//! token is an expandable command, it suffices to replace the current
//! token with the primitive one and restart `expand`.
//!
//! Otherwise, the token we just read has to be pushed back, as well
//! as a token matching the internal form of `\pdfprimitive`, that is
//! sneaked in as an alternate form of `ignore_spaces`.
//!
//! Simply pushing back a token that matches the correct internal command
//! does not work, because approach would not survive roundtripping to a
//! temporary file.
//!
//! # §401
//!
//! This block deals with unexpandable `\primitive` appearing at a spot where
//! an integer or an internal values should have been found. It fetches the
//! next token then resets `cur_cmd`, `cur_cs`, and `cur_tok`, based on the
//! primitive value of that token. No expansion takes place, because the
//! next token may be all sorts of things. This could trigger further
//! expansion creating new errors.
//!
//! # §403
//!
//! The `expand` procedure and some other routines that construct token
//! lists find it convenient to use the following macros, which are valid only if
//! the variables `p` and `q` are reserved for token-list building.
//!
//! # §407
//!
//! An `end_template` command is effectively changed to an `endv` command
//! by the following code. (The reason for this is discussed below; the
//! `frozen_end_template` at the end of the template has passed the
//! `check_outer_validity` test, so its mission of error detection has been
//! accomplished.)
//!
//! # §408
//!
//! The processing of `\input` involves the `start_input` subroutine,
//! which will be declared later; the processing of `\endinput` is trivial.
//!
//! # §414
//!
//! A control sequence that has been `\def`’ed by the user is expanded by
//! TeX’s `macro_call` procedure.
//!
//! Before we get into the details of `macro_call`, however, let’s consider the
//! treatment of primitives like `\topmark`, since they are essentially
//! macros without parameters. The token lists for such marks are kept in a
//! global array of five pointers; we refer to the individual entries of this
//! array by symbolic names `top_mark`, etc. The value of `top_mark` is either
//! `null` or a pointer to the reference count of a token list.
//!
//! # §418
//!
//! The following code is activated when `cur_cmd=top_bot_mark` and
//! when `cur_chr` is a code like `top_mark_code`.
//!
//! # §419
//!
//! Now let’s consider `macro_call` itself, which is invoked when TeX is
//! scanning a control sequence whose `cur_cmd` is either `call`, `long_call`,
//! `outer_call`, or `long_outer_call`.  The control sequence definition
//! appears in the token list whose reference count is in location `cur_chr`
//! of `mem`.
//!
//! The global variable `long_state` will be set to `call` or to `long_call`,
//! depending on whether or not the control sequence disallows `\par`
//! in its parameters. The `get_next` routine will set `long_state` to
//! `outer_call` and emit `\par`, if a file ends or if an `\outer`
//! control sequence occurs in the midst of an argument.
//!
//! # §420
//!
//! The parameters, if any, must be scanned before the macro is expanded.
//! Parameters are token lists without reference counts. They are placed on
//! an auxiliary stack called `pstack` while they are being scanned, since
//! the `param_stack` may be losing entries during the matching process.
//! (Note that `param_stack` can’t be gaining entries, since `macro_call` is
//! the only routine that puts anything onto `param_stack`, and it
//! is not recursive.)
//!
//! # §422
//!
//! Before we put a new token list on the input stack, it is wise to clean off
//! all token lists that have recently been depleted. Then a user macro that ends
//! with a call to itself will not require unbounded stack space.
//!
//! # §423
//!
//! At this point, the reader will find it advisable to review the explanation
//! of token list format that was presented earlier, since many aspects of that
//! format are of importance chiefly in the `macro_call` routine.
//!
//! The token list might begin with a string of compulsory tokens before the
//! first `match` or `end_match`. In that case the macro name is supposed to be
//! followed by those tokens; the following program will set `s=null` to
//! represent this restriction. Otherwise `s` will be set to the first token of
//! a string that will delimit the next parameter.
//!
//! # §424
//!
//! If `info(r)` is a `match` or `end_match` command, it cannot be equal to
//! any token found by `get_token`. Therefore an undelimited parameter—i.e.,
//! a `match` that is immediately followed by `match` or `end_match`—will
//! always fail the test ‘`cur_tok=info(r)`’ in the following algorithm.
//!
//! # §426
//!
//! A slightly subtle point arises here: When the parameter delimiter ends
//! with ‘`#{`’, the token list will have a left brace both before and
//! after the `end_match`. Only one of these should affect the
//! `align_state`, but both will be scanned, so we must make a correction.
//!
//! # §428
//!
//! If `long_state=outer_call`, a runaway argument has already been reported.
//!
//! # §429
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
//! # §432
//!
//! If the parameter consists of a single group enclosed in braces, we must
//! strip off the enclosing braces. That’s why `rbrace_ptr` was introduced.
use super::*;
/// The mark in effect at the current page break.
///
/// §414
pub const BOT_MARK_CODE: i32 = 2;
/// The first mark between `top_mark` and `bot_mark`.
///
/// §414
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
impl Tex {
    /// §414
    pub fn top_mark(&self) -> i32 {
        self.cur_mark[0]
    }
    /// §414
    pub fn set_top_mark(&mut self, v: i32) {
        self.cur_mark[0] = v;
    }
    /// §414
    pub fn first_mark(&self) -> i32 {
        self.cur_mark[1]
    }
    /// §414
    pub fn set_first_mark(&mut self, v: i32) {
        self.cur_mark[1] = v;
    }
    /// §414
    pub fn bot_mark(&self) -> i32 {
        self.cur_mark[2]
    }
    /// §414
    pub fn set_bot_mark(&mut self, v: i32) {
        self.cur_mark[2] = v;
    }
    /// §414
    pub fn split_first_mark(&self) -> i32 {
        self.cur_mark[3]
    }
    /// §414
    pub fn set_split_first_mark(&mut self, v: i32) {
        self.cur_mark[3] = v;
    }
    /// §414
    pub fn split_bot_mark(&self) -> i32 {
        self.cur_mark[4]
    }
    /// §414
    pub fn set_split_bot_mark(&mut self, v: i32) {
        self.cur_mark[4] = v;
    }
    /// Invokes a user-defined control sequence.
    ///
    /// After parameter scanning is complete, the parameters are moved to the
    /// `param_stack`. Then the macro body is fed to the scanner; in other words,
    /// `macro_call` places the defined text of the control sequence at the
    /// top of TeX’s input stack, so that `get_next` will proceed to read it
    /// next.
    ///
    /// The global variable `cur_cs` contains the `eqtb` address of the control sequence
    /// being expanded, when `macro_call` begins. If this control sequence has not been
    /// declared `\long`, i.e., if its command code in the `eq_type` field is
    /// not `long_call` or `long_outer_call`, its parameters are not allowed to contain
    /// the control sequence `\par`. If an illegal `\par` appears, the macro
    /// call is aborted, and the `\par` will be rescanned.
    ///
    /// §421
    pub fn macro_call(&mut self) {
        let mut r: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut s: i32 = 0;
        let mut t: i32 = 0;
        let mut u: i32 = 0;
        let mut v: i32 = 0;
        let mut rbrace_ptr: i32 = 0;
        let mut n: i32 = 0;
        let mut unbalance: i32 = 0;
        let mut m: i32 = 0;
        let mut ref_count: i32 = 0;
        let mut save_scanner_status: i32 = 0;
        let mut save_warning_index: i32 = 0;
        let mut match_chr: i32 = 0;
        'l10: {
            save_scanner_status = self.scanner_status;
            save_warning_index = self.warning_index;
            self.warning_index = self.cur_cs;
            ref_count = self.cur_chr;
            r = self.link(ref_count);
            n = 0;
            if self.tracing_macros() > 0 {
                self.begin_diagnostic();
                self.print_ln();
                self.print_cs(self.warning_index);
                self.token_show(ref_count);
                self.end_diagnostic(false);
            }
            if self.info(r) == PROTECTED_TOKEN {
                r = self.link(r);
            }
            if self.info(r) != END_MATCH_TOKEN {
                self.scanner_status = MATCHING;
                unbalance = 0;
                self.long_state = self.eq_type(self.cur_cs);
                if self.long_state >= OUTER_CALL {
                    self.long_state -= 2;
                }
                loop {
                    'l40: {
                        self.set_link(4999996, 0);
                        if self.info(r) > 3583 || self.info(r) < MATCH_TOKEN {
                            s = 0;
                        } else {
                            match_chr = self.info(r) - MATCH_TOKEN;
                            s = self.link(r);
                            r = s;
                            p = 4999996;
                            m = 0;
                        };
                        'l22_loop: loop {
                            self.get_token();
                            if self.cur_tok == self.info(r) {
                                r = self.link(r);
                                if self.info(r) >= MATCH_TOKEN
                                    && self.info(r) <= END_MATCH_TOKEN
                                {
                                    if self.cur_tok < LEFT_BRACE_LIMIT {
                                        self.align_state -= 1;
                                    }
                                    break 'l40;
                                } else {
                                    continue 'l22_loop;
                                };
                            }
                            if s != r {
                                if s == 0 {
                                    if self.interaction == ERROR_STOP_MODE {}
                                    self.print_nl(264);
                                    self.print(726);
                                    self.sprint_cs(self.warning_index);
                                    self.print(727);
                                    self.help_ptr = 4;
                                    self.help_line[3] = 728;
                                    self.help_line[2] = 729;
                                    self.help_line[1] = 730;
                                    self.help_line[0] = 731;
                                    self.error();
                                    break 'l10;
                                } else {
                                    t = s;
                                    loop {
                                        q = self.get_avail();
                                        self.set_link(p, q);
                                        self.set_info(q, self.info(t));
                                        p = q;
                                        m += 1;
                                        u = self.link(t);
                                        v = s;
                                        'l30: loop {
                                            if u == r {
                                                if self.cur_tok != self.info(v) {
                                                    break 'l30;
                                                } else {
                                                    r = self.link(v);
                                                    continue 'l22_loop;
                                                };
                                            }
                                            if self.info(u) != self.info(v) {
                                                break 'l30;
                                            }
                                            u = self.link(u);
                                            v = self.link(v);
                                        };
                                        t = self.link(t);
                                        if t == r {
                                            break;
                                        }
                                    };
                                    r = s;
                                };
                            }
                            if self.cur_tok == self.par_token {
                                if self.long_state != LONG_CALL {
                                    if self.long_state == CALL {
                                        self.runaway();
                                        if self.interaction == ERROR_STOP_MODE {}
                                        self.print_nl(264);
                                        self.print(721);
                                        self.sprint_cs(self.warning_index);
                                        self.print(722);
                                        self.help_ptr = 3;
                                        self.help_line[2] = 723;
                                        self.help_line[1] = 724;
                                        self.help_line[0] = 725;
                                        self.back_error();
                                    }
                                    self.pstack[n as usize] = self.link(4999996);
                                    self.align_state -= unbalance;
                                    for i0 in 0..=n {
                                        m = i0;
                                        self.flush_list(self.pstack[m as usize]);
                                    }
                                    break 'l10;
                                }
                            }
                            if self.cur_tok < RIGHT_BRACE_LIMIT {
                                if self.cur_tok < LEFT_BRACE_LIMIT {
                                    unbalance = 1;
                                    'l31: loop {
                                        q = self.avail;
                                        if q == 0 {
                                            q = self.get_avail();
                                        } else {
                                            self.avail = self.link(q);
                                            self.set_link(q, 0);
                                            self.dyn_used += 1;
                                        };
                                        self.set_link(p, q);
                                        self.set_info(q, self.cur_tok);
                                        p = q;
                                        self.get_token();
                                        if self.cur_tok == self.par_token {
                                            if self.long_state != LONG_CALL {
                                                if self.long_state == CALL {
                                                    self.runaway();
                                                    if self.interaction == ERROR_STOP_MODE {}
                                                    self.print_nl(264);
                                                    self.print(721);
                                                    self.sprint_cs(self.warning_index);
                                                    self.print(722);
                                                    self.help_ptr = 3;
                                                    self.help_line[2] = 723;
                                                    self.help_line[1] = 724;
                                                    self.help_line[0] = 725;
                                                    self.back_error();
                                                }
                                                self.pstack[n as usize] = self.link(4999996);
                                                self.align_state -= unbalance;
                                                for i1 in 0..=n {
                                                    m = i1;
                                                    self.flush_list(self.pstack[m as usize]);
                                                }
                                                break 'l10;
                                            }
                                        }
                                        if self.cur_tok < RIGHT_BRACE_LIMIT {
                                            if self.cur_tok < LEFT_BRACE_LIMIT {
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
                                    q = self.get_avail();
                                    self.set_link(p, q);
                                    self.set_info(q, self.cur_tok);
                                    p = q;
                                } else {
                                    self.back_input();
                                    if self.interaction == ERROR_STOP_MODE {}
                                    self.print_nl(264);
                                    self.print(713);
                                    self.sprint_cs(self.warning_index);
                                    self.print(714);
                                    self.help_ptr = 6;
                                    self.help_line[5] = 715;
                                    self.help_line[4] = 716;
                                    self.help_line[3] = 717;
                                    self.help_line[2] = 718;
                                    self.help_line[1] = 719;
                                    self.help_line[0] = 720;
                                    self.align_state += 1;
                                    self.long_state = CALL;
                                    self.cur_tok = self.par_token;
                                    self.ins_error();
                                    continue 'l22_loop;
                                };
                            } else {
                                if self.cur_tok == SPACE_TOKEN {
                                    if self.info(r) <= END_MATCH_TOKEN {
                                        if self.info(r) >= MATCH_TOKEN {
                                            continue 'l22_loop;
                                        }
                                    }
                                }
                                q = self.get_avail();
                                self.set_link(p, q);
                                self.set_info(q, self.cur_tok);
                                p = q;
                            };
                            m += 1;
                            if self.info(r) > END_MATCH_TOKEN {
                                continue 'l22_loop;
                            }
                            if self.info(r) < MATCH_TOKEN {
                                continue 'l22_loop;
                            }
                            break 'l22_loop;
                        };
                    };
                    if s != 0 {
                        if m == 1 && self.info(p) < RIGHT_BRACE_LIMIT {
                            self.set_link(rbrace_ptr, 0);
                            self.set_link(p, self.avail);
                            self.avail = p;
                            self.dyn_used -= 1;
                            p = self.link(4999996);
                            self.pstack[n as usize] = self.link(p);
                            self.set_link(p, self.avail);
                            self.avail = p;
                            self.dyn_used -= 1;
                        } else {
                            self.pstack[n as usize] = self.link(4999996);
                        };
                        n += 1;
                        if self.tracing_macros() > 0 {
                            self.begin_diagnostic();
                            self.print_nl(match_chr);
                            self.print_int(n);
                            self.print(732);
                            self.show_token_list(
                                self.pstack[(n - 1) as usize],
                                0,
                                1000,
                            );
                            self.end_diagnostic(false);
                        }
                    }
                    if self.info(r) == END_MATCH_TOKEN {
                        break;
                    }
                };
            }
            while self.state() == TOKEN_LIST && self.loc() == 0
                && self.token_type() != V_TEMPLATE
            {
                self.end_token_list();
            }
            self.begin_token_list(ref_count, MACRO);
            self.set_name(self.warning_index);
            self.set_loc(self.link(r));
            if n > 0 {
                if self.param_ptr + n > self.max_param_stack {
                    self.max_param_stack = self.param_ptr + n;
                    if self.max_param_stack > PARAM_SIZE {
                        self.overflow(712, PARAM_SIZE);
                    }
                }
                for i2 in 0..=n - 1 {
                    m = i2;
                    self.param_stack[(self.param_ptr + m) as usize] = self
                        .pstack[m as usize];
                }
                self.param_ptr += n;
            }
        };
        self.scanner_status = save_scanner_status;
        self.warning_index = save_warning_index;
    }
    /// Sometimes the expansion looks too far ahead, so we want to insert
    /// a harmless `\relax` into the user’s input.
    ///
    /// §411
    pub fn insert_relax(&mut self) {
        self.cur_tok = 4095 + self.cur_cs;
        self.back_input();
        self.cur_tok = 619616;
        self.back_input();
        self.set_token_type(INSERTED);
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
    /// the next `get_next` will deliver the appropriate next token. The value of
    /// `cur_tok` need not be known when `expand` is called.
    ///
    /// Since several of the basic scanning routines communicate via global variables,
    /// their values are saved as local variables of `expand` so that
    /// recursive calls don’t invalidate them.
    ///
    /// §394
    pub fn expand(&mut self) {
        let mut t: i32 = 0;
        let mut b: bool = false;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut j: i32 = 0;
        let mut cv_backup: i32 = 0;
        let mut cvl_backup: i32 = 0;
        let mut radix_backup: i32 = 0;
        let mut co_backup: i32 = 0;
        let mut backup_backup: i32 = 0;
        let mut save_scanner_status: i32 = 0;
        cv_backup = self.cur_val;
        cvl_backup = self.cur_val_level;
        radix_backup = self.radix;
        co_backup = self.cur_order;
        backup_backup = self.link(4999986);
        'l21_loop: loop {
            if self.cur_cmd < CALL {
                if self.tracing_commands() > 1 {
                    self.show_cur_cmd_chr();
                }
                match self.cur_cmd {
                    TOP_BOT_MARK => {
                        t = self.cur_chr % 5;
                        if self.cur_chr >= 5 {
                            self.scan_register_num();
                        } else {
                            self.cur_val = 0;
                        };
                        if self.cur_val == 0 {
                            self.cur_ptr = self.cur_mark[t as usize];
                        } else {
                            self.find_sa_element(MARK_VAL, self.cur_val, false);
                            if self.cur_ptr != 0 {
                                if odd(t) {
                                    self.cur_ptr = self.link(self.cur_ptr + t / 2 + 1);
                                } else {
                                    self.cur_ptr = self.info(self.cur_ptr + t / 2 + 1);
                                };
                            }
                        };
                        if self.cur_ptr != 0 {
                            self.begin_token_list(self.cur_ptr, MARK_TEXT);
                        }
                    }
                    EXPAND_AFTER => {
                        if self.cur_chr == 0 {
                            self.get_token();
                            t = self.cur_tok;
                            self.get_token();
                            if self.cur_cmd > MAX_COMMAND {
                                self.expand();
                            } else {
                                self.back_input();
                            };
                            self.cur_tok = t;
                            self.back_input();
                        } else {
                            self.get_token();
                            if self.cur_cmd == IF_TEST && self.cur_chr != IF_CASE_CODE {
                                self.cur_chr += UNLESS_CODE;
                                continue 'l21_loop;
                            }
                            if self.interaction == ERROR_STOP_MODE {}
                            self.print_nl(264);
                            self.print(775);
                            self.print_esc(918);
                            self.print(2021);
                            self.print_cmd_chr(self.cur_cmd, self.cur_chr);
                            self.print_char(39);
                            self.help_ptr = 1;
                            self.help_line[0] = 691;
                            self.back_error();
                        };
                    }
                    NO_EXPAND => {
                        if self.cur_chr == 0 {
                            save_scanner_status = self.scanner_status;
                            self.scanner_status = NORMAL;
                            self.get_token();
                            self.scanner_status = save_scanner_status;
                            t = self.cur_tok;
                            self.back_input();
                            if t >= 4095 {
                                p = self.get_avail();
                                self.set_info(p, 619618);
                                self.set_link(p, self.loc());
                                self.set_start(p);
                                self.set_loc(p);
                            }
                        } else {
                            save_scanner_status = self.scanner_status;
                            self.scanner_status = NORMAL;
                            self.get_token();
                            self.scanner_status = save_scanner_status;
                            if self.cur_cs < HASH_BASE {
                                self.cur_cs = self.prim_lookup(self.cur_cs - SINGLE_BASE);
                            } else {
                                self.cur_cs = self.prim_lookup(self.text(self.cur_cs));
                            };
                            if self.cur_cs != UNDEFINED_PRIMITIVE {
                                t = self.prim_eq_type(self.cur_cs);
                                if t > MAX_COMMAND {
                                    self.cur_cmd = t;
                                    self.cur_chr = self.prim_equiv(self.cur_cs);
                                    self.cur_tok = self.cur_cmd * 256 + self.cur_chr;
                                    self.cur_cs = 0;
                                    continue 'l21_loop;
                                } else {
                                    self.back_input();
                                    p = self.get_avail();
                                    self.set_info(p, 619619);
                                    self.set_link(p, self.loc());
                                    self.set_loc(p);
                                    self.set_start(p);
                                };
                            }
                        };
                    }
                    CS_NAME => {
                        r = self.get_avail();
                        p = r;
                        b = self.is_in_csname;
                        self.is_in_csname = true;
                        loop {
                            self.get_x_token();
                            if self.cur_cs == 0 {
                                q = self.get_avail();
                                self.set_link(p, q);
                                self.set_info(q, self.cur_tok);
                                p = q;
                            }
                            if self.cur_cs != 0 {
                                break;
                            }
                        };
                        if self.cur_cmd != END_CS_NAME {
                            if self.interaction == ERROR_STOP_MODE {}
                            self.print_nl(264);
                            self.print(701);
                            self.print_esc(573);
                            self.print(702);
                            self.help_ptr = 2;
                            self.help_line[1] = 703;
                            self.help_line[0] = 704;
                            self.back_error();
                        }
                        self.is_in_csname = b;
                        j = self.first;
                        p = self.link(r);
                        while p != 0 {
                            if j >= self.max_buf_stack {
                                self.max_buf_stack = j + 1;
                                if self.max_buf_stack == BUF_SIZE {
                                    self.overflow(258, BUF_SIZE);
                                }
                            }
                            self.buffer[j as usize] = (self.info(p) % 256) as u8;
                            j += 1;
                            p = self.link(p);
                        }
                        if j > self.first + 1 {
                            self.no_new_control_sequence = false;
                            self.cur_cs = self.id_lookup(self.first, j - self.first);
                            self.no_new_control_sequence = true;
                        } else if j == self.first {
                            self.cur_cs = NULL_CS;
                        } else {
                            self.cur_cs = SINGLE_BASE
                                + self.buffer[self.first as usize] as i32;
                        };
                        self.flush_list(r);
                        if self.eq_type(self.cur_cs) == UNDEFINED_CS {
                            self.eq_define(self.cur_cs, RELAX, 256);
                        }
                        self.cur_tok = self.cur_cs + 4095;
                        self.back_input();
                    }
                    CONVERT => {
                        self.conv_toks();
                    }
                    THE => {
                        self.ins_the_toks();
                    }
                    IF_TEST => {
                        self.conditional();
                    }
                    FI_OR_ELSE => {
                        if self.tracing_ifs() > 0 {
                            if self.tracing_commands() <= 1 {
                                self.show_cur_cmd_chr();
                            }
                        }
                        if self.cur_chr > self.if_limit {
                            if self.if_limit == IF_CODE {
                                self.insert_relax();
                            } else {
                                if self.interaction == ERROR_STOP_MODE {}
                                self.print_nl(264);
                                self.print(922);
                                self.print_cmd_chr(FI_OR_ELSE, self.cur_chr);
                                self.help_ptr = 1;
                                self.help_line[0] = 923;
                                self.error();
                            };
                        } else {
                            while self.cur_chr != FI_CODE {
                                self.pass_text();
                            }
                            if self.if_stack[self.in_open as usize] == self.cond_ptr {
                                self.if_warning();
                            }
                            p = self.cond_ptr;
                            self.if_line = self.if_line_field(p);
                            self.cur_if = self.subtype(p);
                            self.if_limit = self.type_(p);
                            self.cond_ptr = self.link(p);
                            self.free_node(p, IF_NODE_SIZE);
                        };
                    }
                    INPUT => {
                        if self.cur_chr == 1 {
                            self.force_eof = true;
                        } else if self.cur_chr == 2 {
                            self.pseudo_start();
                        } else if self.name_in_progress {
                            self.insert_relax();
                        } else {
                            self.start_input();
                        };
                    }
                    _ => {
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(264);
                        self.print(695);
                        self.help_ptr = 5;
                        self.help_line[4] = 696;
                        self.help_line[3] = 697;
                        self.help_line[2] = 698;
                        self.help_line[1] = 699;
                        self.help_line[0] = 700;
                        self.error();
                    }
                };
            } else if self.cur_cmd < END_TEMPLATE {
                self.macro_call();
            } else {
                self.cur_tok = 619615;
                self.back_input();
            };
            self.cur_val = cv_backup;
            self.cur_val_level = cvl_backup;
            self.radix = radix_backup;
            self.cur_order = co_backup;
            self.set_link(4999986, backup_backup);
            break 'l21_loop;
        };
    }
    /// Sets `cur_cmd`, `cur_chr`, `cur_tok`, and expands macros.
    ///
    /// Here is a recursive procedure that is TeX’s usual way to get the
    /// next token of input. It has been slightly optimized to take account of
    /// common cases.
    ///
    /// §412
    pub fn get_x_token(&mut self) {
        'l30: {
            'l20_loop: loop {
                self.get_next();
                if self.cur_cmd <= MAX_COMMAND {
                    break 'l30;
                }
                if self.cur_cmd >= CALL {
                    if self.cur_cmd < END_TEMPLATE {
                        self.macro_call();
                    } else {
                        self.cur_cs = FROZEN_ENDV;
                        self.cur_cmd = ENDV;
                        break 'l30;
                    };
                } else {
                    self.expand();
                };
                continue 'l20_loop;
            };
        };
        if self.cur_cs == 0 {
            self.cur_tok = self.cur_cmd * 256 + self.cur_chr;
        } else {
            self.cur_tok = 4095 + self.cur_cs;
        };
    }
    /// `get_x_token` without the initial `get_next`.
    ///
    /// The `get_x_token` procedure is essentially equivalent to two consecutive
    /// procedure calls: `get_next; x_token`.
    ///
    /// §413
    pub fn x_token(&mut self) {
        while self.cur_cmd > MAX_COMMAND {
            self.expand();
            self.get_next();
        }
        if self.cur_cs == 0 {
            self.cur_tok = self.cur_cmd * 256 + self.cur_chr;
        } else {
            self.cur_tok = 4095 + self.cur_cs;
        };
    }
}
