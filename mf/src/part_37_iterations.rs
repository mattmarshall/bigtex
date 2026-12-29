//! Part 37: Iterations
//!
//! # §752
//!
//! To bring our treatment of `get_x_next` to a close, we need to consider what
//! METAFONT does when it sees `for`, `forsuffixes`, and `forever`.
//!
//! There’s a global variable `loop_ptr` that keeps track of the `for` loops
//! that are currently active. If `loop_ptr=null`, no loops are in progress;
//! otherwise `info(loop_ptr)` points to the iterative text of the current
//! (innermost) loop, and `link(loop_ptr)` points to the data for any other
//! loops that enclose the current one.
//!
//! A loop-control node also has two other fields, called `loop_type` and
//! `loop_list`, whose contents depend on the type of loop:
//!
//! `loop_type(loop_ptr)=null` means that `loop_list(loop_ptr)`
//! points to a list of one-word nodes whose `info` fields point to the
//! remaining argument values of a suffix list and expression list.
//!
//! `loop_type(loop_ptr)=void` means that the current loop is
//! ‘`forever`’.
//!
//! `loop_type(loop_ptr)=p>void` means that `value(p)`,
//! `step_size(p)`, and `final_value(p)` contain the data for an arithmetic
//! progression.
//!
//! In the latter case, `p` points to a “progression node”
//! whose first word is not used. (No value could be stored there because the
//! link field of words in the dynamic memory area cannot be arbitrary.)
//!
//! # §757
//!
//! We append a special `frozen_repeat_loop` token in place of the
//! ‘`endfor`’ at the end of the loop. This will come through METAFONT’s scanner
//! at the proper time to cause the loop to be repeated.
//!
//! (A user who tries some shenanigan like ‘`for` `…` `let` `endfor`’
//! will be foiled by the `get_symbol` routine, which keeps frozen
//! tokens unchanged. Furthermore the `frozen_repeat_loop` is an `outer`
//! token, so it won’t be lost accidentally.)
//!
//! # §764
//!
//! Now that we know all about loop control, we can finish up
//! the missing portion of `begin_iteration` and we’ll be done.
//!
//! The following code is performed after the ‘`=`’ has been scanned in
//! a `for` construction (if `m=expr_base`) or a `forsuffixes` construction
//! (if `m=suffix_base`).
use super::*;
/// The number of words in a loop control node.
///
/// §752
pub const LOOP_NODE_SIZE: i32 = 2;
/// The number of words in a progression node.
///
/// §752
pub const PROGRESSION_NODE_SIZE: i32 = 4;
impl Mf {
    /// The type of `for` loop.
    ///
    /// §752
    pub fn loop_type(&self, p: i32) -> i32 {
        self.info(p + 1)
    }
    /// The type of `for` loop.
    ///
    /// §752
    pub fn set_loop_type(&mut self, p: i32, v: i32) {
        self.set_info(p + 1, v);
    }
    /// The remaining list elements.
    ///
    /// §752
    pub fn loop_list(&self, p: i32) -> i32 {
        self.link(p + 1)
    }
    /// The remaining list elements.
    ///
    /// §752
    pub fn set_loop_list(&mut self, p: i32, v: i32) {
        self.set_link(p + 1, v);
    }
    /// The step size in an arithmetic progression.
    ///
    /// §752
    pub fn step_size(&self, p: i32) -> i32 {
        self.mem[(p + 2) as usize].int()
    }
    /// The step size in an arithmetic progression.
    ///
    /// §752
    pub fn set_step_size(&mut self, p: i32, v: i32) {
        self.mem[(p + 2) as usize].set_int(v);
    }
    /// The final value in an arithmetic progression.
    ///
    /// §752
    pub fn final_value(&self, p: i32) -> i32 {
        self.mem[(p + 3) as usize].int()
    }
    /// The final value in an arithmetic progression.
    ///
    /// §752
    pub fn set_final_value(&mut self, p: i32, v: i32) {
        self.mem[(p + 3) as usize].set_int(v);
    }
    /// If the expressions that define an arithmetic progression in
    /// a `for` loop don’t have known numeric values, the `bad_for`
    /// subroutine screams at the user.
    ///
    /// §754
    pub fn bad_for(&mut self, mut s: i32) {
        self.disp_err(MEM_MIN, 725);
        self.print(s);
        self.print(307);
        self.help_ptr = 4;
        self.help_line[3] = 726;
        self.help_line[2] = 727;
        self.help_line[1] = 728;
        self.help_line[0] = 309;
        self.put_get_flush_error(0);
    }
    /// Here’s what METAFONT does when `for`, `forsuffixes`, or `forever`
    /// has just been scanned. (This code requires slight familiarity with
    /// expression-parsing routines that we have not yet discussed; but it seems
    /// to belong in the present part of the program, even though the author
    /// didn’t write it until later. The reader may wish to come back to it.)
    ///
    /// §755
    pub fn begin_iteration(&mut self) {
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut s: i32 = 0;
        let mut pp: i32 = 0;
        'l40: {
            m = self.cur_mod;
            n = self.cur_sym;
            s = self.get_node(LOOP_NODE_SIZE);
            if m == START_FOREVER {
                self.set_loop_type(s, 1);
                p = MEM_MIN;
                self.get_x_next();
                break 'l40;
            }
            self.get_symbol();
            p = self.get_node(TOKEN_NODE_SIZE);
            self.set_info(p, self.cur_sym);
            self.set_value(p, m);
            self.get_x_next();
            if self.cur_cmd != EQUALS && self.cur_cmd != ASSIGNMENT {
                self.missing_err(61);
                self.help_ptr = 3;
                self.help_line[2] = 729;
                self.help_line[1] = 672;
                self.help_line[0] = 730;
                self.back_error();
            }
            self.set_loop_type(s, MEM_MIN);
            q = s + 1;
            self.set_link(q, MEM_MIN);
            'l30: loop {
                'l22: {
                    self.get_x_next();
                    if m != 2370 {
                        self.scan_suffix();
                    } else {
                        if self.cur_cmd >= COLON {
                            if self.cur_cmd <= COMMA {
                                break 'l22;
                            }
                        }
                        self.scan_expression();
                        if self.cur_cmd == STEP_TOKEN {
                            if q == s + 1 {
                                if self.cur_type != KNOWN {
                                    self.bad_for(736);
                                }
                                pp = self.get_node(PROGRESSION_NODE_SIZE);
                                self.set_value(pp, self.cur_exp);
                                self.get_x_next();
                                self.scan_expression();
                                if self.cur_type != KNOWN {
                                    self.bad_for(737);
                                }
                                self.set_step_size(pp, self.cur_exp);
                                if self.cur_cmd != UNTIL_TOKEN {
                                    self.missing_err(490);
                                    self.help_ptr = 2;
                                    self.help_line[1] = 738;
                                    self.help_line[0] = 739;
                                    self.back_error();
                                }
                                self.get_x_next();
                                self.scan_expression();
                                if self.cur_type != KNOWN {
                                    self.bad_for(740);
                                }
                                self.set_final_value(pp, self.cur_exp);
                                self.set_loop_type(s, pp);
                                break 'l30;
                            }
                        }
                        self.cur_exp = self.stash_cur_exp();
                    };
                    let t1 = self.get_avail();
                    self.set_link(q, t1);
                    q = self.link(q);
                    self.set_info(q, self.cur_exp);
                    self.cur_type = VACUOUS;
                };
                if self.cur_cmd != COMMA {
                    break;
                }
            };
        };
        if self.cur_cmd != COLON {
            self.missing_err(58);
            self.help_ptr = 3;
            self.help_line[2] = 731;
            self.help_line[1] = 732;
            self.help_line[0] = 733;
            self.back_error();
        }
        q = self.get_avail();
        self.set_info(q, 2358);
        self.scanner_status = LOOP_DEFINING;
        self.warning_info = n;
        let t0 = self.scan_toks(ITERATION, p, q, 0);
        self.set_info(s, t0);
        self.scanner_status = NORMAL;
        self.set_link(s, self.loop_ptr);
        self.loop_ptr = s;
        self.resume_iteration();
    }
    /// The loop text is inserted into METAFONT’s scanning apparatus by the
    /// `resume_iteration` routine.
    ///
    /// §760
    pub fn resume_iteration(&mut self) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        'l45: {
            p = self.loop_type(self.loop_ptr);
            if p > 1 {
                self.cur_exp = self.value(p);
                if self.step_size(p) > 0 && self.cur_exp > self.final_value(p)
                    || self.step_size(p) < 0 && self.cur_exp < self.final_value(p)
                {
                    break 'l45;
                }
                self.cur_type = KNOWN;
                q = self.stash_cur_exp();
                self.set_value(p, self.cur_exp + self.step_size(p));
            } else if p < 1 {
                p = self.loop_list(self.loop_ptr);
                if p == MEM_MIN {
                    break 'l45;
                }
                self.set_loop_list(self.loop_ptr, self.link(p));
                q = self.info(p);
                self.set_link(p, self.avail);
                self.avail = p;
            } else {
                self.begin_token_list(self.info(self.loop_ptr), FOREVER_TEXT);
                return;
            };
            self.begin_token_list(self.info(self.loop_ptr), LOOP_TEXT);
            self.stack_argument(q);
            if self.internal[6] > 65536 {
                self.begin_diagnostic();
                self.print_nl(735);
                if q != MEM_MIN && self.link(q) == 1 {
                    self.print_exp(q, 1);
                } else {
                    self.show_token_list(q, MEM_MIN, 50, 0);
                };
                self.print_char(125);
                self.end_diagnostic(false);
            }
            return;
        };
        self.stop_iteration();
    }
    /// A level of loop control disappears when `resume_iteration` has decided
    /// not to resume, or when an `exitif` construction has removed the loop text
    /// from the input stack.
    ///
    /// §763
    pub fn stop_iteration(&mut self) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        p = self.loop_type(self.loop_ptr);
        if p > 1 {
            self.free_node(p, PROGRESSION_NODE_SIZE);
        } else if p < 1 {
            q = self.loop_list(self.loop_ptr);
            while q != MEM_MIN {
                p = self.info(q);
                if p != MEM_MIN {
                    if self.link(p) == 1 {
                        self.recycle_value(p);
                        self.free_node(p, VALUE_NODE_SIZE);
                    } else {
                        self.flush_token_list(p);
                    };
                }
                p = q;
                q = self.link(q);
                self.set_link(p, self.avail);
                self.avail = p;
            }
        }
        p = self.loop_ptr;
        self.loop_ptr = self.link(p);
        self.flush_token_list(self.info(p));
        self.free_node(p, LOOP_NODE_SIZE);
    }
}
