//! Part 34: Scanning macro definitions
//!
//! # §683
//!
//! METAFONT has a variety of ways to tuck tokens away into token lists for later
//! use: Macros can be defined with `def`, `vardef`, `primarydef`, etc.;
//! repeatable code can be defined with `for`, `forever`, `forsuffixes`.
//! All such operations are handled by the routines in this part of the program.
//!
//! The modifier part of each command code is zero for the “ending delimiters”
//! like `enddef` and `endfor`.
//!
//! # §688
//!
//! Four commands are intended to be used only within macro texts: `quote`,
//! `#@!`, `@!`, and `@!#`. They are variants of a single command
//! code called `macro_special`.
//!
//! # §695
//!
//! Parameters to macros are introduced by the keywords `expr`,
//! `suffix`, `text`, `primary`, `secondary`, and `tertiary`.
//!
//! # §698
//!
//! We don’t put ‘`frozen_end_group`’ into the replacement text of
//! a `vardef`, because the user may want to redefine ‘`endgroup`’.
use super::*;
/// Command modifier for `enddef`.
///
/// §683
pub const END_DEF: i32 = 0;
/// Command modifier for `endfor`.
///
/// §683
pub const END_FOR: i32 = 0;
/// `macro_special` modifier for `@!`.
///
/// §688
pub const MACRO_AT: i32 = 2;
/// `macro_special` modifier for `#@!`.
///
/// §688
pub const MACRO_PREFIX: i32 = 1;
/// `macro_special` modifier for `@!#`.
///
/// §688
pub const MACRO_SUFFIX: i32 = 3;
/// `macro_special` modifier for `quote`.
///
/// §688
pub const QUOTE: i32 = 0;
/// Command modifier for `def`.
///
/// §683
pub const START_DEF: i32 = 1;
/// Command modifier for `forever`.
///
/// §683
pub const START_FOREVER: i32 = 1;
/// Command modifier for `vardef`.
///
/// §683
pub const VAR_DEF: i32 = 2;
impl Mf {
    /// Different macro-absorbing operations have different syntaxes, but they
    /// also have a lot in common. There is a list of special symbols that are to
    /// be replaced by parameter tokens; there is a special command code that
    /// ends the definition; the quotation conventions are identical.  Therefore
    /// it makes sense to have most of the work done by a single subroutine. That
    /// subroutine is called `scan_toks`.
    ///
    /// The first parameter to `scan_toks` is the command code that will
    /// terminate scanning (either `macro_def` or `iteration`).
    ///
    /// The second parameter, `subst_list`, points to a (possibly empty) list
    /// of two-word nodes whose `info` and `value` fields specify symbol tokens
    /// before and after replacement. The list will be returned to free storage
    /// by `scan_toks`.
    ///
    /// The third parameter is simply appended to the token list that is built.
    /// And the final parameter tells how many of the special operations
    /// `#@!`, `@!`, and `@!#` are to be replaced by suffix parameters.
    /// When such parameters are present, they are called `(SUFFIX0)`,
    /// `(SUFFIX1)`, and `(SUFFIX2)`.
    ///
    /// §685
    pub fn scan_toks(
        &mut self,
        mut terminator: i32,
        mut subst_list: i32,
        mut tail_end: i32,
        mut suffix_count: i32,
    ) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut balance: i32 = 0;
        p = 29998;
        balance = 1;
        self.set_link(29998, MEM_MIN);
        'l30: loop {
            self.get_next();
            if self.cur_sym > 0 {
                q = subst_list;
                'l40: while q != MEM_MIN {
                    if self.info(q) == self.cur_sym {
                        self.cur_sym = self.value(q);
                        self.cur_cmd = RELAX;
                        break 'l40;
                    }
                    q = self.link(q);
                }
                if self.cur_cmd == terminator {
                    if self.cur_mod > 0 {
                        balance += 1;
                    } else {
                        balance -= 1;
                        if balance == 0 {
                            break 'l30;
                        }
                    };
                } else if self.cur_cmd == MACRO_SPECIAL {
                    if self.cur_mod == QUOTE {
                        self.get_next();
                    } else if self.cur_mod <= suffix_count {
                        self.cur_sym = 2519 + self.cur_mod;
                    }
                }
            }
            let t0 = self.cur_tok();
            self.set_link(p, t0);
            p = self.link(p);
        };
        self.set_link(p, tail_end);
        self.flush_node_list(subst_list);
        ret = self.link(29998);
        ret
    }
    /// Sets `cur_sym` to a safe symbol.
    ///
    /// Here is a routine that’s used whenever a token will be redefined. If
    /// the user’s token is unredefinable, the ‘`frozen_inaccessible`’ token is
    /// substituted; the latter is redefinable but essentially impossible to use,
    /// hence METAFONT’s tables won’t get fouled up.
    ///
    /// §691
    pub fn get_symbol(&mut self) {
        'l20_loop: loop {
            self.get_next();
            if self.cur_sym == 0 || self.cur_sym > 2357 {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(665);
                self.help_ptr = 3;
                self.help_line[2] = 666;
                self.help_line[1] = 667;
                self.help_line[0] = 668;
                if self.cur_sym > 0 {
                    self.help_line[2] = 669;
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
                self.cur_sym = 2357;
                self.ins_error();
                continue 'l20_loop;
            }
            break 'l20_loop;
        };
    }
    /// Before we actually redefine a symbolic token, we need to clear away its
    /// former value, if it was a variable. The following stronger version of
    /// `get_symbol` does that.
    ///
    /// §692
    pub fn get_clear_symbol(&mut self) {
        self.get_symbol();
        self.clear_symbol(self.cur_sym, false);
    }
    /// Here’s another little subroutine; it checks that an equals sign
    /// or assignment sign comes along at the proper place in a macro definition.
    ///
    /// §693
    pub fn check_equals(&mut self) {
        if self.cur_cmd != EQUALS {
            if self.cur_cmd != ASSIGNMENT {
                self.missing_err(61);
                self.help_ptr = 5;
                self.help_line[4] = 670;
                self.help_line[3] = 671;
                self.help_line[2] = 672;
                self.help_line[1] = 673;
                self.help_line[0] = 674;
                self.back_error();
            }
        }
    }
    /// A `primarydef`, `secondarydef`, or `tertiarydef` is rather easily
    /// handled now that we have `scan_toks`.  In this case there are
    /// two parameters, which will be `EXPR0` and `EXPR1` (i.e.,
    /// `expr_base` and `expr_base+1`).
    ///
    /// §694
    pub fn make_op_def(&mut self) {
        let mut m: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        m = self.cur_mod;
        self.get_symbol();
        q = self.get_node(TOKEN_NODE_SIZE);
        self.set_info(q, self.cur_sym);
        self.set_value(q, 2370);
        self.get_clear_symbol();
        self.warning_info = self.cur_sym;
        self.get_symbol();
        p = self.get_node(TOKEN_NODE_SIZE);
        self.set_info(p, self.cur_sym);
        self.set_value(p, 2371);
        self.set_link(p, q);
        self.get_next();
        self.check_equals();
        self.scanner_status = OP_DEFINING;
        q = self.get_avail();
        self.set_info(q, MEM_MIN);
        r = self.get_avail();
        self.set_link(q, r);
        self.set_info(r, GENERAL_MACRO);
        let t0 = self.scan_toks(MACRO_DEF, p, MEM_MIN, 0);
        self.set_link(r, t0);
        self.scanner_status = NORMAL;
        self.set_eq_type(self.warning_info, m);
        self.set_equiv(self.warning_info, q);
        self.get_x_next();
    }
    /// Let’s turn next to the more complex processing associated with `def`
    /// and `vardef`. When the following procedure is called, `cur_mod`
    /// should be either `start_def` or `var_def`.
    ///
    /// §697
    pub fn scan_def(&mut self) {
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        let mut k: i32 = 0;
        let mut c: i32 = 0;
        let mut r: i32 = 0;
        let mut q: i32 = 0;
        let mut p: i32 = 0;
        let mut base: i32 = 0;
        let mut l_delim: i32 = 0;
        let mut r_delim: i32 = 0;
        m = self.cur_mod;
        c = GENERAL_MACRO;
        self.set_link(29998, MEM_MIN);
        q = self.get_avail();
        self.set_info(q, MEM_MIN);
        r = MEM_MIN;
        if m == START_DEF {
            self.get_clear_symbol();
            self.warning_info = self.cur_sym;
            self.get_next();
            self.scanner_status = OP_DEFINING;
            n = 0;
            self.set_eq_type(self.warning_info, DEFINED_MACRO);
            self.set_equiv(self.warning_info, q);
        } else {
            p = self.scan_declared_variable();
            self.flush_variable(self.equiv(self.info(p)), self.link(p), true);
            self.warning_info = self.find_variable(p);
            self.flush_list(p);
            if self.warning_info == MEM_MIN {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(681);
                self.help_ptr = 2;
                self.help_line[1] = 682;
                self.help_line[0] = 683;
                self.error();
                self.warning_info = 21;
            }
            self.scanner_status = VAR_DEFINING;
            n = 2;
            if self.cur_cmd == MACRO_SPECIAL {
                if self.cur_mod == MACRO_SUFFIX {
                    n = 3;
                    self.get_next();
                }
            }
            self.set_type(self.warning_info, 20 + n);
            self.set_value(self.warning_info, q);
        };
        k = n;
        if self.cur_cmd == LEFT_DELIMITER {
            loop {
                l_delim = self.cur_sym;
                r_delim = self.cur_mod;
                self.get_next();
                if self.cur_cmd == PARAM_TYPE && self.cur_mod >= 2370 {
                    base = self.cur_mod;
                } else {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(261);
                    self.print(684);
                    self.help_ptr = 1;
                    self.help_line[0] = 685;
                    self.back_error();
                    base = 2370;
                };
                loop {
                    let t0 = self.get_avail();
                    self.set_link(q, t0);
                    q = self.link(q);
                    self.set_info(q, base + k);
                    self.get_symbol();
                    p = self.get_node(TOKEN_NODE_SIZE);
                    self.set_value(p, base + k);
                    self.set_info(p, self.cur_sym);
                    if k == PARAM_SIZE {
                        self.overflow(686, PARAM_SIZE);
                    }
                    k += 1;
                    self.set_link(p, r);
                    r = p;
                    self.get_next();
                    if self.cur_cmd != COMMA {
                        break;
                    }
                };
                self.check_delimiter(l_delim, r_delim);
                self.get_next();
                if self.cur_cmd != LEFT_DELIMITER {
                    break;
                }
            };
        }
        if self.cur_cmd == PARAM_TYPE {
            p = self.get_node(TOKEN_NODE_SIZE);
            if self.cur_mod < 2370 {
                c = self.cur_mod;
                self.set_value(p, 2370 + k);
            } else {
                self.set_value(p, self.cur_mod + k);
                if self.cur_mod == 2370 {
                    c = EXPR_MACRO;
                } else if self.cur_mod == 2520 {
                    c = SUFFIX_MACRO;
                } else {
                    c = TEXT_MACRO;
                };
            };
            if k == PARAM_SIZE {
                self.overflow(686, PARAM_SIZE);
            }
            k += 1;
            self.get_symbol();
            self.set_info(p, self.cur_sym);
            self.set_link(p, r);
            r = p;
            self.get_next();
            if c == EXPR_MACRO {
                if self.cur_cmd == OF_TOKEN {
                    c = OF_MACRO;
                    p = self.get_node(TOKEN_NODE_SIZE);
                    if k == PARAM_SIZE {
                        self.overflow(686, PARAM_SIZE);
                    }
                    self.set_value(p, 2370 + k);
                    self.get_symbol();
                    self.set_info(p, self.cur_sym);
                    self.set_link(p, r);
                    r = p;
                    self.get_next();
                }
            }
        }
        self.check_equals();
        p = self.get_avail();
        self.set_info(p, c);
        self.set_link(q, p);
        if m == START_DEF {
            let t1 = self.scan_toks(MACRO_DEF, r, MEM_MIN, n);
            self.set_link(p, t1);
        } else {
            q = self.get_avail();
            self.set_info(q, self.bg_loc);
            self.set_link(p, q);
            p = self.get_avail();
            self.set_info(p, self.eg_loc);
            let t2 = self.scan_toks(MACRO_DEF, r, p, n);
            self.set_link(q, t2);
        };
        if self.warning_info == 21 {
            self.flush_token_list(self.value(21));
        }
        self.scanner_status = NORMAL;
        self.get_x_next();
    }
}
