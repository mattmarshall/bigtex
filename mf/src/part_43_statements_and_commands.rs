//! Part 43: Statements and commands
//!
//! # §990
//!
//! The only command codes `>max_primary_command` that can be present
//! at the beginning of a statement are `semicolon` and higher; these
//! occur when the statement is null.
//!
//! # §991
//!
//! The help message printed here says that everything is flushed up to
//! a semicolon, but actually the commands `end_group` and `stop` will
//! also terminate a statement.
//!
//! # §992
//!
//! If `do_statement` ends with `cur_cmd=end_group`, we should have
//! `cur_type=vacuous` unless the statement was simply an expression;
//! in the latter case, `cur_type` and `cur_exp` should represent that
//! expression.
//!
//! # §993
//!
//! The most important statements begin with expressions.
//!
//! # §1012
//!
//! If the subscript isn’t collective, we don’t accept it as part of the
//! declared variable.
//!
//! # §1013
//!
//! Type declarations are introduced by the following primitive operations.
use super::*;
impl Mf {
    /// Our next goal is to process type declarations. For this purpose it’s
    /// convenient to have a procedure that scans a `⟨`declared
    /// variable`⟩` and returns the corresponding token list. After the
    /// following procedure has acted, the token after the declared variable
    /// will have been scanned, so it will appear in `cur_cmd`, `cur_mod`,
    /// and `cur_sym`.
    ///
    /// §1011
    pub fn scan_declared_variable(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut x: i32 = 0;
        let mut h: i32 = 0;
        let mut t: i32 = 0;
        let mut l: i32 = 0;
        self.get_symbol();
        x = self.cur_sym;
        if self.cur_cmd != TAG_TOKEN {
            self.clear_symbol(x, false);
        }
        h = self.get_avail();
        self.set_info(h, x);
        t = h;
        'l30: loop {
            self.get_x_next();
            if self.cur_sym == 0 {
                break 'l30;
            }
            if self.cur_cmd != TAG_TOKEN {
                if self.cur_cmd != INTERNAL_QUANTITY {
                    if self.cur_cmd == LEFT_BRACKET {
                        l = self.cur_sym;
                        self.get_x_next();
                        if self.cur_cmd != RIGHT_BRACKET {
                            self.back_input();
                            self.cur_sym = l;
                            self.cur_cmd = LEFT_BRACKET;
                            break 'l30;
                        } else {
                            self.cur_sym = COLLECTIVE_SUBSCRIPT;
                        };
                    } else {
                        break 'l30;
                    };
                }
            }
            let t0 = self.get_avail();
            self.set_link(t, t0);
            t = self.link(t);
            self.set_info(t, self.cur_sym);
        };
        if self.eq_type(x) % OUTER_TAG != TAG_TOKEN {
            self.clear_symbol(x, false);
        }
        if self.equiv(x) == MEM_MIN {
            self.new_root(x);
        }
        ret = h;
        ret
    }
    /// The first argument to `try_eq` is the location of a value node
    /// in a capsule that will soon be recycled. The second argument is
    /// either a location within a pair or transform node pointed to by
    /// `cur_exp`, or it is `null` (which means that `cur_exp` itself
    /// serves as the second argument). The idea is to leave `cur_exp` unchanged,
    /// but to equate the two operands.
    ///
    /// §1006
    pub fn try_eq(&mut self, mut l: i32, mut r: i32) {
        let mut p: i32 = 0;
        let mut t: i32 = 0;
        let mut q: i32 = 0;
        let mut pp: i32 = 0;
        let mut tt: i32 = 0;
        let mut copied: bool = false;
        'l31: {
            t = self.type_(l);
            if t == KNOWN {
                t = DEPENDENT;
                p = self.const_dependency(-self.value(l));
                q = p;
            } else if t == INDEPENDENT {
                t = DEPENDENT;
                p = self.single_dependency(l);
                self.set_value(p, -self.value(p));
                q = self.dep_final;
            } else {
                p = self.dep_list(l);
                q = p;
                'l30: loop {
                    self.set_value(q, -self.value(q));
                    if self.info(q) == MEM_MIN {
                        break 'l30;
                    }
                    q = self.link(q);
                };
                self.set_link(self.prev_dep(l), self.link(q));
                self.set_prev_dep(self.link(q), self.prev_dep(l));
                self.set_type(l, KNOWN);
            };
            if r == MEM_MIN {
                if self.cur_type == KNOWN {
                    self.set_value(q, self.value(q) + self.cur_exp);
                    break 'l31;
                } else {
                    tt = self.cur_type;
                    if tt == INDEPENDENT {
                        pp = self.single_dependency(self.cur_exp);
                    } else {
                        pp = self.dep_list(self.cur_exp);
                    };
                };
            } else if self.type_(r) == KNOWN {
                self.set_value(q, self.value(q) + self.value(r));
                break 'l31;
            } else {
                tt = self.type_(r);
                if tt == INDEPENDENT {
                    pp = self.single_dependency(r);
                } else {
                    pp = self.dep_list(r);
                };
            };
            if tt != INDEPENDENT {
                copied = false;
            } else {
                copied = true;
                tt = DEPENDENT;
            };
            self.watch_coefs = false;
            if t == tt {
                p = self.p_plus_q(p, pp, t);
            } else if t == PROTO_DEPENDENT {
                p = self.p_plus_fq(p, 65536, pp, PROTO_DEPENDENT, DEPENDENT);
            } else {
                q = p;
                while self.info(q) != MEM_MIN {
                    let t0 = self.round_fraction(self.value(q));
                    self.set_value(q, t0);
                    q = self.link(q);
                }
                t = PROTO_DEPENDENT;
                p = self.p_plus_q(p, pp, t);
            };
            self.watch_coefs = true;
            if copied {
                self.flush_node_list(pp);
            }
        };
        if self.info(p) == MEM_MIN {
            if (self.value(p)).abs() > 64 {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(897);
                self.print(899);
                self.print_scaled(self.value(p));
                self.print_char(41);
                self.help_ptr = 2;
                self.help_line[1] = 898;
                self.help_line[0] = 896;
                self.put_get_error();
            } else if r == MEM_MIN {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(599);
                self.help_ptr = 2;
                self.help_line[1] = 600;
                self.help_line[0] = 601;
                self.put_get_error();
            }
            self.free_node(p, DEP_NODE_SIZE);
        } else {
            self.linear_eq(p, t);
            if r == MEM_MIN {
                if self.cur_type != KNOWN {
                    if self.type_(self.cur_exp) == KNOWN {
                        pp = self.cur_exp;
                        self.cur_exp = self.value(self.cur_exp);
                        self.cur_type = KNOWN;
                        self.free_node(pp, VALUE_NODE_SIZE);
                    }
                }
            }
        };
    }
    /// And now we get to the nitty-gritty. The `make_eq` procedure is given
    /// a pointer to a capsule that is to be equated to the current expression.
    ///
    /// §1001
    pub fn make_eq(&mut self, mut lhs: i32) {
        let mut t: i32 = 0;
        let mut v: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        'l30: {
            'l20_loop: loop {
                t = self.type_(lhs);
                if t <= PAIR_TYPE {
                    v = self.value(lhs);
                }
                match t {
                    BOOLEAN_TYPE
                    | STRING_TYPE
                    | PEN_TYPE
                    | PATH_TYPE
                    | PICTURE_TYPE => {
                        if self.cur_type == t + UNKNOWN_TAG {
                            self.nonlinear_eq(v, self.cur_exp, false);
                            self.unstash_cur_exp(self.cur_exp);
                            break 'l30;
                        } else if self.cur_type == t {
                            'l45: {
                                if self.cur_type <= STRING_TYPE {
                                    if self.cur_type == STRING_TYPE {
                                        if self.str_vs_str(v, self.cur_exp) != 0 {
                                            break 'l45;
                                        }
                                    } else if v != self.cur_exp {
                                        break 'l45;
                                    }
                                    if self.interaction == ERROR_STOP_MODE {}
                                    self.print_nl(261);
                                    self.print(599);
                                    self.help_ptr = 2;
                                    self.help_line[1] = 600;
                                    self.help_line[0] = 601;
                                    self.put_get_error();
                                    break 'l30;
                                }
                                if self.interaction == ERROR_STOP_MODE {}
                                self.print_nl(261);
                                self.print(894);
                                self.help_ptr = 2;
                                self.help_line[1] = 895;
                                self.help_line[0] = 896;
                                self.put_get_error();
                                break 'l30;
                            };
                            if self.interaction == ERROR_STOP_MODE {}
                            self.print_nl(261);
                            self.print(897);
                            self.help_ptr = 2;
                            self.help_line[1] = 898;
                            self.help_line[0] = 896;
                            self.put_get_error();
                            break 'l30;
                        }
                    }
                    UNKNOWN_BOOLEAN
                    | UNKNOWN_STRING
                    | UNKNOWN_PEN
                    | UNKNOWN_PICTURE
                    | UNKNOWN_PATH => {
                        if self.cur_type == t - UNKNOWN_TAG {
                            self.nonlinear_eq(self.cur_exp, lhs, true);
                            break 'l30;
                        } else if self.cur_type == t {
                            self.ring_merge(lhs, self.cur_exp);
                            break 'l30;
                        } else if self.cur_type == PAIR_TYPE {
                            if t == UNKNOWN_PATH {
                                self.pair_to_path();
                                continue 'l20_loop;
                            }
                        }
                    }
                    TRANSFORM_TYPE | PAIR_TYPE => {
                        if self.cur_type == t {
                            p = v + self.big_node_size[(t - 13) as usize] as i32;
                            q = self.value(self.cur_exp)
                                + self.big_node_size[(t - 13) as usize] as i32;
                            loop {
                                p -= 2;
                                q -= 2;
                                self.try_eq(p, q);
                                if p == v {
                                    break;
                                }
                            };
                            break 'l30;
                        }
                    }
                    KNOWN | DEPENDENT | PROTO_DEPENDENT | INDEPENDENT => {
                        if self.cur_type >= KNOWN {
                            self.try_eq(lhs, MEM_MIN);
                            break 'l30;
                        }
                    }
                    VACUOUS => {}
                    _ => {}
                };
                self.disp_err(lhs, 285);
                self.disp_err(MEM_MIN, 891);
                if self.type_(lhs) <= PAIR_TYPE {
                    self.print_type(self.type_(lhs));
                } else {
                    self.print(341);
                };
                self.print_char(61);
                if self.cur_type <= PAIR_TYPE {
                    self.print_type(self.cur_type);
                } else {
                    self.print(341);
                };
                self.print_char(41);
                self.help_ptr = 2;
                self.help_line[1] = 892;
                self.help_line[0] = 893;
                self.put_get_error();
                break 'l20_loop;
            };
        };
        if self.arith_error {
            self.clear_arith();
        }
        self.recycle_value(lhs);
        self.free_node(lhs, VALUE_NODE_SIZE);
    }
    /// Equations and assignments are performed by the pair of mutually recursive
    /// routines `do_equation` and `do_assignment`. These routines are called when
    /// `cur_cmd=equals` and when `cur_cmd=assignment`, respectively; the left-hand
    /// side is in `cur_type` and `cur_exp`, while the right-hand side is yet
    /// to be scanned. After the routines are finished, `cur_type` and `cur_exp`
    /// will be equal to the right-hand side (which will normally be equal
    /// to the left-hand side).
    ///
    /// §995
    pub fn do_equation(&mut self) {
        let mut lhs: i32 = 0;
        let mut p: i32 = 0;
        lhs = self.stash_cur_exp();
        self.get_x_next();
        self.var_flag = ASSIGNMENT;
        self.scan_expression();
        if self.cur_cmd == EQUALS {
            self.do_equation();
        } else if self.cur_cmd == ASSIGNMENT {
            self.do_assignment();
        }
        if self.internal[6] > 131072 {
            self.begin_diagnostic();
            self.print_nl(850);
            self.print_exp(lhs, 0);
            self.print(886);
            self.print_exp(MEM_MIN, 0);
            self.print(842);
            self.end_diagnostic(false);
        }
        if self.cur_type == UNKNOWN_PATH {
            if self.type_(lhs) == PAIR_TYPE {
                p = self.stash_cur_exp();
                self.unstash_cur_exp(lhs);
                lhs = p;
            }
        }
        self.make_eq(lhs);
    }
    /// And `do_assignment` is similar to `do_equation`:
    ///
    /// §996
    pub fn do_assignment(&mut self) {
        let mut lhs: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        if self.cur_type != TOKEN_LIST {
            self.disp_err(MEM_MIN, 883);
            self.help_ptr = 2;
            self.help_line[1] = 884;
            self.help_line[0] = 885;
            self.error();
            self.do_equation();
        } else {
            lhs = self.cur_exp;
            self.cur_type = VACUOUS;
            self.get_x_next();
            self.var_flag = ASSIGNMENT;
            self.scan_expression();
            if self.cur_cmd == EQUALS {
                self.do_equation();
            } else if self.cur_cmd == ASSIGNMENT {
                self.do_assignment();
            }
            if self.internal[6] > 131072 {
                self.begin_diagnostic();
                self.print_nl(123);
                if self.info(lhs) > 2369 {
                    self.slow_print(
                        self.int_name[(self.info(lhs) - 2369 - 1) as usize] as i32,
                    );
                } else {
                    self.show_token_list(lhs, MEM_MIN, 1000, 0);
                };
                self.print(461);
                self.print_exp(MEM_MIN, 0);
                self.print_char(125);
                self.end_diagnostic(false);
            }
            if self.info(lhs) > 2369 {
                if self.cur_type == KNOWN {
                    self.internal[(self.info(lhs) - 2369 - 1) as usize] = self
                        .cur_exp;
                } else {
                    self.disp_err(MEM_MIN, 887);
                    self.slow_print(
                        self.int_name[(self.info(lhs) - 2369 - 1) as usize] as i32,
                    );
                    self.print(888);
                    self.help_ptr = 2;
                    self.help_line[1] = 889;
                    self.help_line[0] = 890;
                    self.put_get_error();
                };
            } else {
                p = self.find_variable(lhs);
                if p != MEM_MIN {
                    q = self.stash_cur_exp();
                    self.cur_type = self.und_type(p);
                    self.recycle_value(p);
                    self.set_type(p, self.cur_type);
                    self.set_value(p, MEM_MIN);
                    self.make_exp_copy(p);
                    p = self.stash_cur_exp();
                    self.unstash_cur_exp(q);
                    self.make_eq(p);
                } else {
                    self.obliterated(lhs);
                    self.put_get_error();
                };
            };
            self.flush_node_list(lhs);
        };
    }
    /// Now we are ready to handle type declarations, assuming that a
    /// `type_name` has just been scanned.
    ///
    /// §1015
    pub fn do_type_declaration(&mut self) {
        let mut t: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        if self.cur_mod >= TRANSFORM_TYPE {
            t = self.cur_mod;
        } else {
            t = self.cur_mod + UNKNOWN_TAG;
        };
        loop {
            p = self.scan_declared_variable();
            self.flush_variable(self.equiv(self.info(p)), self.link(p), false);
            q = self.find_variable(p);
            if q != MEM_MIN {
                self.set_type(q, t);
                self.set_value(q, MEM_MIN);
            } else {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(900);
                self.help_ptr = 2;
                self.help_line[1] = 901;
                self.help_line[0] = 902;
                self.put_get_error();
            };
            self.flush_list(p);
            if self.cur_cmd < COMMA {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(903);
                self.help_ptr = 5;
                self.help_line[4] = 904;
                self.help_line[3] = 905;
                self.help_line[2] = 906;
                self.help_line[1] = 907;
                self.help_line[0] = 908;
                if self.cur_cmd == NUMERIC_TOKEN {
                    self.help_line[2] = 909;
                }
                self.put_get_error();
                self.scanner_status = FLUSHING;
                loop {
                    self.get_next();
                    if self.cur_cmd == STRING_TOKEN {
                        if (self.str_ref[self.cur_mod as usize] as i32) < MAX_STR_REF
                        {
                            if self.str_ref[self.cur_mod as usize] as i32 > 1 {
                                self.str_ref[self.cur_mod as usize] = (self
                                    .str_ref[self.cur_mod as usize] as i32 - 1) as u8;
                            } else {
                                self.flush_string(self.cur_mod);
                            };
                        }
                    }
                    if self.cur_cmd >= COMMA {
                        break;
                    }
                };
                self.scanner_status = NORMAL;
            }
            if self.cur_cmd > COMMA {
                break;
            }
        };
    }
    /// Governs METAFONT’s activities.
    ///
    /// The chief executive of METAFONT is the `do_statement` routine, which
    /// contains the master switch that causes all the various pieces of METAFONT to do their things, in the right order.
    ///
    /// In a sense, this is the grand climax of the program: It applies all the
    /// tools that we have worked so hard to construct. In another sense, this is
    /// the messiest part of the program: It necessarily refers to other pieces
    /// of code all over the place, so that a person can’t fully understand what is
    /// going on without paging back and forth to be reminded of conventions that
    /// are defined elsewhere. We are now at the hub of the web.
    ///
    /// The structure of `do_statement` itself is quite simple.  The first token
    /// of the statement is fetched using `get_x_next`.  If it can be the first
    /// token of an expression, we look for an equation, an assignment, or a
    /// title. Otherwise we use a `case` construction to branch at high speed to
    /// the appropriate routine for various and sundry other types of commands,
    /// each of which has an “action procedure” that does the necessary work.
    ///
    /// The program uses the fact that
    ///
    /// ~~~text
    /// min_primary_command=max_statement_command=type_name
    /// ~~~
    ///
    /// to interpret a statement that starts with, e.g., ‘`string`’,
    /// as a type declaration rather than a boolean expression.
    ///
    /// §989
    pub fn do_statement(&mut self) {
        self.cur_type = VACUOUS;
        self.get_x_next();
        if self.cur_cmd > MAX_PRIMARY_COMMAND {
            if self.cur_cmd < SEMICOLON {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(869);
                self.print_cmd_mod(self.cur_cmd, self.cur_mod);
                self.print_char(39);
                self.help_ptr = 5;
                self.help_line[4] = 870;
                self.help_line[3] = 871;
                self.help_line[2] = 872;
                self.help_line[1] = 873;
                self.help_line[0] = 874;
                self.back_error();
                self.get_x_next();
            }
        } else if self.cur_cmd > MAX_STATEMENT_COMMAND {
            self.var_flag = ASSIGNMENT;
            self.scan_expression();
            if self.cur_cmd < END_GROUP {
                if self.cur_cmd == EQUALS {
                    self.do_equation();
                } else if self.cur_cmd == ASSIGNMENT {
                    self.do_assignment();
                } else if self.cur_type == STRING_TYPE {
                    if self.internal[0] > 0 {
                        self.print_nl(285);
                        self.slow_print(self.cur_exp);
                        self.term_out.flush();
                    }
                    if self.internal[33] > 0 {
                        if self.output_file_name == 0 {
                            self.init_gf();
                        }
                        self.gf_string(1062, self.cur_exp);
                    }
                } else if self.cur_type != VACUOUS {
                    self.disp_err(MEM_MIN, 879);
                    self.help_ptr = 3;
                    self.help_line[2] = 880;
                    self.help_line[1] = 881;
                    self.help_line[0] = 882;
                    self.put_get_error();
                }
                self.flush_cur_exp(0);
                self.cur_type = VACUOUS;
            }
        } else {
            if self.internal[6] > 0 {
                self.show_cmd_mod(self.cur_cmd, self.cur_mod);
            }
            match self.cur_cmd {
                TYPE_NAME => {
                    self.do_type_declaration();
                }
                MACRO_DEF => {
                    if self.cur_mod > VAR_DEF {
                        self.make_op_def();
                    } else if self.cur_mod > END_DEF {
                        self.scan_def();
                    }
                }
                RANDOM_SEED => {
                    self.do_random_seed();
                }
                MODE_COMMAND => {
                    self.print_ln();
                    self.interaction = self.cur_mod;
                    if self.interaction == BATCH_MODE {
                        self.selector = NO_PRINT;
                    } else {
                        self.selector = TERM_ONLY;
                    };
                    if self.log_opened {
                        self.selector += 2;
                    }
                    self.get_x_next();
                }
                PROTECTION_COMMAND => {
                    self.do_protection();
                }
                DELIMITERS => {
                    self.def_delims();
                }
                SAVE_COMMAND => {
                    loop {
                        self.get_symbol();
                        self.save_variable(self.cur_sym);
                        self.get_x_next();
                        if self.cur_cmd != COMMA {
                            break;
                        }
                    };
                }
                INTERIM_COMMAND => {
                    self.do_interim();
                }
                LET_COMMAND => {
                    self.do_let();
                }
                NEW_INTERNAL => {
                    self.do_new_internal();
                }
                SHOW_COMMAND => {
                    self.do_show_whatever();
                }
                ADD_TO_COMMAND => {
                    self.do_add_to();
                }
                SHIP_OUT_COMMAND => {
                    self.do_ship_out();
                }
                DISPLAY_COMMAND => {
                    self.do_display();
                }
                OPEN_WINDOW => {
                    self.do_open_window();
                }
                CULL_COMMAND => {
                    self.do_cull();
                }
                EVERY_JOB_COMMAND => {
                    self.get_symbol();
                    self.start_sym = self.cur_sym;
                    self.get_x_next();
                }
                MESSAGE_COMMAND => {
                    self.do_message();
                }
                TFM_COMMAND => {
                    self.do_tfm_command();
                }
                SPECIAL_COMMAND => {
                    self.do_special();
                }
                _ => {}
            };
            self.cur_type = VACUOUS;
        };
        if self.cur_cmd < SEMICOLON {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(875);
            self.help_ptr = 6;
            self.help_line[5] = 876;
            self.help_line[4] = 877;
            self.help_line[3] = 878;
            self.help_line[2] = 872;
            self.help_line[1] = 873;
            self.help_line[0] = 874;
            self.back_error();
            self.scanner_status = FLUSHING;
            loop {
                self.get_next();
                if self.cur_cmd == STRING_TOKEN {
                    if (self.str_ref[self.cur_mod as usize] as i32) < MAX_STR_REF {
                        if self.str_ref[self.cur_mod as usize] as i32 > 1 {
                            self.str_ref[self.cur_mod as usize] = (self
                                .str_ref[self.cur_mod as usize] as i32 - 1) as u8;
                        } else {
                            self.flush_string(self.cur_mod);
                        };
                    }
                }
                if self.cur_cmd > COMMA {
                    break;
                }
            };
            self.scanner_status = NORMAL;
        }
        self.error_count = 0;
    }
    /// METAFONT’s `main_control` procedure just calls `do_statement` repeatedly
    /// until coming to the end of the user’s program.
    /// Each execution of `do_statement` concludes with
    /// `cur_cmd=semicolon`, `end_group`, or `stop`.
    ///
    /// §1017
    pub fn main_control(&mut self) {
        loop {
            self.do_statement();
            if self.cur_cmd == END_GROUP {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(910);
                self.help_ptr = 2;
                self.help_line[1] = 911;
                self.help_line[0] = 689;
                self.flush_error(0);
            }
            if self.cur_cmd == STOP {
                break;
            }
        };
    }
}
