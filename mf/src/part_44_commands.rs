//! Part 44: Commands
//!
//! # §1020
//!
//! Let’s turn now to statements that are classified as “commands” because
//! of their imperative nature. We’ll begin with simple ones, so that it
//! will be clear how to hook command processing into the `do_statement` routine;
//! then we’ll tackle the tougher commands.
//!
//! Here’s one of the simplest:
//!
//! # §1023
//!
//! And here’s another simple one (somewhat different in flavor):
//!
//! # §1026
//!
//! The ‘`inner`’ and ‘`outer`’ commands are only slightly harder.
//!
//! # §1030
//!
//! METAFONT never defines the tokens ‘`(`’ and ‘`)`’ to be primitives, but
//! plain METAFONT begins with the declaration ‘`delimiters` `()`’. Such a
//! declaration assigns the command code `left_delimiter` to ‘`(`’ and
//! `right_delimiter` to ‘`)`’; the `equiv` of each delimiter is the
//! hash address of its mate.
//!
//! # §1033
//!
//! The next four commands save or change the values associated with tokens.
//!
//! # §1037
//!
//! The various ‘`show`’ commands are distinguished by modifier fields
//! in the usual way.
//!
//! # §1043
//!
//! The following cases of `print_cmd_mod` might arise in connection
//! with `disp_token`, although they don’t necessarily correspond to
//! primitive tokens.
//!
//! # §1052
//!
//! The ‘`addto`’ command needs the following additional primitives:
//!
//! # §1063
//!
//! We could say ‘`add_pen_ref(cur_pen)`; `flush_cur_exp(0)`’ after changing
//! `cur_pen` here.  But that would have no effect, because the current expression
//! will not be flushed. Thus we save a bit of code (at the risk of being too
//! tricky).
//!
//! # §1076
//!
//! The `everyjob` command simply assigns a nonzero value to the global variable
//! `start_sym`.
//!
//! # §1079
//!
//! Finally, we have only the “message” commands remaining.
//!
//! # §1083
//!
//! The global variable `err_help` is zero when the user has most recently
//! given an empty help string, or if none has ever been given.
//!
//! # §1084
//!
//! If `errmessage` occurs often in `scroll_mode`, without user-defined
//! `errhelp`, we don’t want to give a long help message each time. So we
//! give a verbose explanation only once.
use super::*;
/// Command modifier for ‘`dropping`’.
///
/// §1052
pub const DROP_CODE: i32 = 0;
/// §1079
pub const ERR_HELP_CODE: i32 = 2;
/// §1079
pub const ERR_MESSAGE_CODE: i32 = 1;
/// Command modifier for ‘`keeping`’.
///
/// §1052
pub const KEEP_CODE: i32 = 1;
/// §1079
pub const MESSAGE_CODE: i32 = 0;
/// Show a list of expressions.
///
/// §1037
pub const SHOW_CODE: i32 = 2;
/// Show dependent variables in terms of independents.
///
/// §1037
pub const SHOW_DEPENDENCIES_CODE: i32 = 4;
/// Show current memory and string usage.
///
/// §1037
pub const SHOW_STATS_CODE: i32 = 1;
/// Show the meaning of a single token.
///
/// §1037
pub const SHOW_TOKEN_CODE: i32 = 0;
/// Show a variable and its descendents.
///
/// §1037
pub const SHOW_VAR_CODE: i32 = 3;
impl Mf {
    /// Here is a procedure that is called when METAFONT has reached a point
    /// where some right delimiter is mandatory.
    ///
    /// §1032
    pub fn check_delimiter(&mut self, mut l_delim: i32, mut r_delim: i32) {
        if self.cur_cmd == RIGHT_DELIMITER {
            if self.cur_mod == l_delim {
                return;
            }
        }
        if self.cur_sym != r_delim {
            self.missing_err(self.text(r_delim));
            self.help_ptr = 2;
            self.help_line[1] = 922;
            self.help_line[0] = 923;
            self.back_error();
        } else {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(924);
            self.slow_print(self.text(r_delim));
            self.print(925);
            self.help_ptr = 3;
            self.help_line[2] = 926;
            self.help_line[1] = 927;
            self.help_line[0] = 928;
            self.error();
        };
    }
    /// §1021
    pub fn do_random_seed(&mut self) {
        self.get_x_next();
        if self.cur_cmd != ASSIGNMENT {
            self.missing_err(461);
            self.help_ptr = 1;
            self.help_line[0] = 914;
            self.back_error();
        }
        self.get_x_next();
        self.scan_expression();
        if self.cur_type != KNOWN {
            self.disp_err(MEM_MIN, 915);
            self.help_ptr = 2;
            self.help_line[1] = 916;
            self.help_line[0] = 917;
            self.put_get_flush_error(0);
        } else {
            self.init_randoms(self.cur_exp);
            if self.selector >= LOG_ONLY {
                self.old_setting = self.selector;
                self.selector = LOG_ONLY;
                self.print_nl(918);
                self.print_scaled(self.cur_exp);
                self.print_char(125);
                self.print_nl(285);
                self.selector = self.old_setting;
            }
        };
    }
    /// §1029
    pub fn do_protection(&mut self) {
        let mut m: i32 = 0;
        let mut t: i32 = 0;
        m = self.cur_mod;
        loop {
            self.get_symbol();
            t = self.eq_type(self.cur_sym);
            if m == 0 {
                if t >= OUTER_TAG {
                    self.set_eq_type(self.cur_sym, t - OUTER_TAG);
                }
            } else if t < OUTER_TAG {
                self.set_eq_type(self.cur_sym, t + OUTER_TAG);
            }
            self.get_x_next();
            if self.cur_cmd != COMMA {
                break;
            }
        };
    }
    /// §1031
    pub fn def_delims(&mut self) {
        let mut l_delim: i32 = 0;
        let mut r_delim: i32 = 0;
        self.get_clear_symbol();
        l_delim = self.cur_sym;
        self.get_clear_symbol();
        r_delim = self.cur_sym;
        self.set_eq_type(l_delim, LEFT_DELIMITER);
        self.set_equiv(l_delim, r_delim);
        self.set_eq_type(r_delim, RIGHT_DELIMITER);
        self.set_equiv(r_delim, l_delim);
        self.get_x_next();
    }
    /// §1034
    pub fn do_interim(&mut self) {
        self.get_x_next();
        if self.cur_cmd != INTERNAL_QUANTITY {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(924);
            if self.cur_sym == 0 {
                self.print(929);
            } else {
                self.slow_print(self.text(self.cur_sym));
            };
            self.print(930);
            self.help_ptr = 1;
            self.help_line[0] = 931;
            self.back_error();
        } else {
            self.save_internal(self.cur_mod);
            self.back_input();
        };
        self.do_statement();
    }
    /// ~~~text
    /// The following procedure is careful not to undefine the left-hand symbol
    /// too soon, lest commands like `{\tt let x=x}' have a surprising effect.
    /// ~~~
    ///
    /// §1035
    pub fn do_let(&mut self) {
        let mut l: i32 = 0;
        self.get_symbol();
        l = self.cur_sym;
        self.get_x_next();
        if self.cur_cmd != EQUALS {
            if self.cur_cmd != ASSIGNMENT {
                self.missing_err(61);
                self.help_ptr = 3;
                self.help_line[2] = 932;
                self.help_line[1] = 672;
                self.help_line[0] = 933;
                self.back_error();
            }
        }
        self.get_symbol();
        match self.cur_cmd {
            DEFINED_MACRO
            | SECONDARY_PRIMARY_MACRO
            | TERTIARY_SECONDARY_MACRO
            | EXPRESSION_TERTIARY_MACRO => {
                self.set_info(self.cur_mod, self.info(self.cur_mod) + 1);
            }
            _ => {}
        };
        self.clear_symbol(l, false);
        self.set_eq_type(l, self.cur_cmd);
        if self.cur_cmd == TAG_TOKEN {
            self.set_equiv(l, MEM_MIN);
        } else {
            self.set_equiv(l, self.cur_mod);
        };
        self.get_x_next();
    }
    /// §1036
    pub fn do_new_internal(&mut self) {
        loop {
            if self.int_ptr == MAX_INTERNAL {
                self.overflow(934, MAX_INTERNAL);
            }
            self.get_clear_symbol();
            self.int_ptr += 1;
            self.set_eq_type(self.cur_sym, INTERNAL_QUANTITY);
            self.set_equiv(self.cur_sym, self.int_ptr);
            self.int_name[(self.int_ptr - 1) as usize] = self.text(self.cur_sym)
                as u16;
            self.internal[(self.int_ptr - 1) as usize] = 0;
            self.get_x_next();
            if self.cur_cmd != COMMA {
                break;
            }
        };
    }
    /// The value of `cur_mod` controls the `verbosity` in the `print_exp` routine:
    /// If it’s `show_code`, complicated structures are abbreviated, otherwise
    /// they aren’t.
    ///
    /// §1040
    pub fn do_show(&mut self) {
        loop {
            self.get_x_next();
            self.scan_expression();
            self.print_nl(765);
            self.print_exp(MEM_MIN, 2);
            self.flush_cur_exp(0);
            if self.cur_cmd != COMMA {
                break;
            }
        };
    }
    /// §1041
    pub fn disp_token(&mut self) {
        self.print_nl(940);
        if self.cur_sym == 0 {
            if self.cur_cmd == NUMERIC_TOKEN {
                self.print_scaled(self.cur_mod);
            } else if self.cur_cmd == CAPSULE_TOKEN {
                self.g_pointer = self.cur_mod;
                self.print_capsule();
            } else {
                self.print_char(34);
                self.slow_print(self.cur_mod);
                self.print_char(34);
                if (self.str_ref[self.cur_mod as usize] as i32) < MAX_STR_REF {
                    if self.str_ref[self.cur_mod as usize] as i32 > 1 {
                        self.str_ref[self.cur_mod as usize] = (self
                            .str_ref[self.cur_mod as usize] as i32 - 1) as u8;
                    } else {
                        self.flush_string(self.cur_mod);
                    };
                }
            };
        } else {
            self.slow_print(self.text(self.cur_sym));
            self.print_char(61);
            if self.eq_type(self.cur_sym) >= OUTER_TAG {
                self.print(941);
            }
            self.print_cmd_mod(self.cur_cmd, self.cur_mod);
            if self.cur_cmd == DEFINED_MACRO {
                self.print_ln();
                self.show_macro(self.cur_mod, MEM_MIN, 100000);
            }
        };
    }
    /// §1044
    pub fn do_show_token(&mut self) {
        loop {
            self.get_next();
            self.disp_token();
            self.get_x_next();
            if self.cur_cmd != COMMA {
                break;
            }
        };
    }
    /// §1045
    pub fn do_show_stats(&mut self) {
        self.print_nl(950);
        self.print(358);
        self.print(558);
        self.print_int(self.hi_mem_min - self.lo_mem_max - 1);
        self.print(951);
        self.print_ln();
        self.print_nl(952);
        self.print_int(self.str_ptr - self.init_str_ptr);
        self.print_char(38);
        self.print_int(self.pool_ptr - self.init_pool_ptr);
        self.print(558);
        self.print_int(MAX_STRINGS - self.max_str_ptr);
        self.print_char(38);
        self.print_int(POOL_SIZE - self.max_pool_ptr);
        self.print(951);
        self.print_ln();
        self.get_x_next();
    }
    /// Here’s a recursive procedure that gives an abbreviated account
    /// of a variable, for use by `do_show_var`.
    ///
    /// §1046
    pub fn disp_var(&mut self, mut p: i32) {
        let mut q: i32 = 0;
        let mut n: i32 = 0;
        if self.type_(p) == STRUCTURED {
            q = self.attr_head(p);
            loop {
                self.disp_var(q);
                q = self.link(q);
                if q == 17 {
                    break;
                }
            };
            q = self.subscr_head(p);
            while self.name_type(q) == SUBSCR {
                self.disp_var(q);
                q = self.link(q);
            }
        } else if self.type_(p) >= UNSUFFIXED_MACRO {
            self.print_nl(285);
            self.print_variable_name(p);
            if self.type_(p) > UNSUFFIXED_MACRO {
                self.print(664);
            }
            self.print(953);
            if self.file_offset >= MAX_PRINT_LINE - 20 {
                n = 5;
            } else {
                n = MAX_PRINT_LINE - self.file_offset - 15;
            };
            self.show_macro(self.value(p), MEM_MIN, n);
        } else if self.type_(p) != UNDEFINED {
            self.print_nl(285);
            self.print_variable_name(p);
            self.print_char(61);
            self.print_exp(p, 0);
        }
    }
    /// §1049
    pub fn do_show_var(&mut self) {
        loop {
            'l30: {
                self.get_next();
                if self.cur_sym > 0 {
                    if self.cur_sym <= 2369 {
                        if self.cur_cmd == TAG_TOKEN {
                            if self.cur_mod != MEM_MIN {
                                self.disp_var(self.cur_mod);
                                break 'l30;
                            }
                        }
                    }
                }
                self.disp_token();
            };
            self.get_x_next();
            if self.cur_cmd != COMMA {
                break;
            }
        };
    }
    /// §1050
    pub fn do_show_dependencies(&mut self) {
        let mut p: i32 = 0;
        p = self.link(13);
        while p != 13 {
            if self.interesting(p) {
                self.print_nl(285);
                self.print_variable_name(p);
                if self.type_(p) == DEPENDENT {
                    self.print_char(61);
                } else {
                    self.print(768);
                };
                self.print_dependency(self.dep_list(p), self.type_(p));
            }
            p = self.dep_list(p);
            while self.info(p) != MEM_MIN {
                p = self.link(p);
            }
            p = self.link(p);
        }
        self.get_x_next();
    }
    /// Finally we are ready for the procedure that governs all of the
    /// show commands.
    ///
    /// §1051
    pub fn do_show_whatever(&mut self) {
        if self.interaction == ERROR_STOP_MODE {}
        match self.cur_mod {
            SHOW_TOKEN_CODE => {
                self.do_show_token();
            }
            SHOW_STATS_CODE => {
                self.do_show_stats();
            }
            SHOW_CODE => {
                self.do_show();
            }
            SHOW_VAR_CODE => {
                self.do_show_var();
            }
            SHOW_DEPENDENCIES_CODE => {
                self.do_show_dependencies();
            }
            _ => {}
        };
        if self.internal[31] > 0 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(954);
            if self.interaction < ERROR_STOP_MODE {
                self.help_ptr = 0;
                self.error_count -= 1;
            } else {
                self.help_ptr = 1;
                self.help_line[0] = 955;
            };
            if self.cur_cmd == SEMICOLON {
                self.error();
            } else {
                self.put_get_error();
            };
        }
    }
    /// §1054
    pub fn scan_with(&mut self) -> bool {
        let mut ret: bool = false;
        let mut t: i32 = 0;
        let mut result: bool = false;
        t = self.cur_mod;
        self.cur_type = VACUOUS;
        self.get_x_next();
        self.scan_expression();
        result = false;
        if self.cur_type != t {
            self.disp_err(MEM_MIN, 963);
            self.help_ptr = 2;
            self.help_line[1] = 964;
            self.help_line[0] = 965;
            if t == PEN_TYPE {
                self.help_line[1] = 966;
            }
            self.put_get_flush_error(0);
        } else if self.cur_type == PEN_TYPE {
            result = true;
        } else {
            self.cur_exp = self.round_unscaled(self.cur_exp);
            if (self.cur_exp).abs() < 4 && self.cur_exp != 0 {
                result = true;
            } else {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(967);
                self.help_ptr = 1;
                self.help_line[0] = 965;
                self.put_get_flush_error(0);
            };
        };
        ret = result;
        ret
    }
    /// One of the things we need to do when we’ve parsed an `addto` or
    /// similar command is set `cur_edges` to the header of a supposed `picture`
    /// variable, given a token list for that variable.
    ///
    /// §1057
    pub fn find_edges_var(&mut self, mut t: i32) {
        let mut p: i32 = 0;
        p = self.find_variable(t);
        self.cur_edges = MEM_MIN;
        if p == MEM_MIN {
            self.obliterated(t);
            self.put_get_error();
        } else if self.type_(p) != PICTURE_TYPE {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(790);
            self.show_token_list(t, MEM_MIN, 1000, 0);
            self.print(968);
            self.print_type(self.type_(p));
            self.print_char(41);
            self.help_ptr = 2;
            self.help_line[1] = 969;
            self.help_line[0] = 970;
            self.put_get_error();
        } else {
            self.cur_edges = self.value(p);
        };
        self.flush_node_list(t);
    }
    /// §1059
    pub fn do_add_to(&mut self) {
        let mut lhs: i32 = 0;
        let mut rhs: i32 = 0;
        let mut w: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut add_to_type: i32 = 0;
        self.get_x_next();
        self.var_flag = THING_TO_ADD;
        self.scan_primary();
        if self.cur_type != TOKEN_LIST {
            self.disp_err(MEM_MIN, 971);
            self.help_ptr = 4;
            self.help_line[3] = 972;
            self.help_line[2] = 973;
            self.help_line[1] = 974;
            self.help_line[0] = 970;
            self.put_get_flush_error(0);
        } else {
            lhs = self.cur_exp;
            add_to_type = self.cur_mod;
            self.cur_type = VACUOUS;
            self.get_x_next();
            self.scan_expression();
            if add_to_type == ALSO_CODE {
                self.find_edges_var(lhs);
                if self.cur_edges == MEM_MIN {
                    self.flush_cur_exp(0);
                } else if self.cur_type != PICTURE_TYPE {
                    self.disp_err(MEM_MIN, 975);
                    self.help_ptr = 2;
                    self.help_line[1] = 976;
                    self.help_line[0] = 970;
                    self.put_get_flush_error(0);
                } else {
                    self.merge_edges(self.cur_exp);
                    self.flush_cur_exp(0);
                };
            } else {
                if self.cur_type == PAIR_TYPE {
                    self.pair_to_path();
                }
                if self.cur_type != PATH_TYPE {
                    self.disp_err(MEM_MIN, 975);
                    self.help_ptr = 2;
                    self.help_line[1] = 977;
                    self.help_line[0] = 970;
                    self.put_get_flush_error(0);
                    self.flush_token_list(lhs);
                } else {
                    rhs = self.cur_exp;
                    w = 1;
                    self.cur_pen = 3;
                    while self.cur_cmd == WITH_OPTION {
                        if self.scan_with() {
                            if self.cur_type == KNOWN {
                                w = self.cur_exp;
                            } else {
                                if self.info(self.cur_pen) == MEM_MIN {
                                    self.toss_pen(self.cur_pen);
                                } else {
                                    self.set_info(self.cur_pen, self.info(self.cur_pen) - 1);
                                };
                                self.cur_pen = self.cur_exp;
                            };
                        }
                    }
                    self.find_edges_var(lhs);
                    if self.cur_edges == MEM_MIN {
                        self.toss_knot_list(rhs);
                    } else {
                        'l45: {
                            'l30: {
                                lhs = MEM_MIN;
                                self.cur_path_type = add_to_type;
                                if self.left_type(rhs) == ENDPOINT {
                                    if self.cur_path_type == DOUBLE_PATH_CODE {
                                        if self.link(rhs) == rhs {
                                            self.set_right_x(rhs, self.x_coord(rhs));
                                            self.set_right_y(rhs, self.y_coord(rhs));
                                            self.set_left_x(rhs, self.x_coord(rhs));
                                            self.set_left_y(rhs, self.y_coord(rhs));
                                            self.set_left_type(rhs, EXPLICIT);
                                            self.set_right_type(rhs, EXPLICIT);
                                        } else {
                                            p = self.htap_ypoc(rhs);
                                            q = self.link(p);
                                            self.set_right_x(self.path_tail, self.right_x(q));
                                            self.set_right_y(self.path_tail, self.right_y(q));
                                            self.set_right_type(self.path_tail, self.right_type(q));
                                            self.set_link(self.path_tail, self.link(q));
                                            self.free_node(q, KNOT_NODE_SIZE);
                                            self.set_right_x(p, self.right_x(rhs));
                                            self.set_right_y(p, self.right_y(rhs));
                                            self.set_right_type(p, self.right_type(rhs));
                                            self.set_link(p, self.link(rhs));
                                            self.free_node(rhs, KNOT_NODE_SIZE);
                                            rhs = p;
                                        };
                                    } else {
                                        if self.interaction == ERROR_STOP_MODE {}
                                        self.print_nl(261);
                                        self.print(978);
                                        self.help_ptr = 2;
                                        self.help_line[1] = 979;
                                        self.help_line[0] = 970;
                                        self.put_get_error();
                                        self.toss_knot_list(rhs);
                                        break 'l45;
                                    };
                                } else if self.cur_path_type == DOUBLE_PATH_CODE {
                                    lhs = self.htap_ypoc(rhs);
                                }
                                self.cur_wt = w;
                                rhs = self
                                    .make_spec(
                                        rhs,
                                        self.max_offset(self.cur_pen),
                                        self.internal[4],
                                    );
                                if self.turning_number <= 0 {
                                    if self.cur_path_type != DOUBLE_PATH_CODE {
                                        if self.internal[38] > 0 {
                                            if self.turning_number < 0
                                                && self.link(self.cur_pen) == MEM_MIN
                                            {
                                                self.cur_wt = -self.cur_wt;
                                            } else {
                                                if self.turning_number == 0 {
                                                    if self.internal[38] <= 65536
                                                        && self.link(self.cur_pen) == MEM_MIN
                                                    {
                                                        break 'l30;
                                                    } else {
                                                        self.print_strange(980);
                                                    };
                                                } else {
                                                    self.print_strange(981);
                                                };
                                                self.help_ptr = 3;
                                                self.help_line[2] = 982;
                                                self.help_line[1] = 983;
                                                self.help_line[0] = 984;
                                                self.put_get_error();
                                            };
                                        }
                                    }
                                }
                            };
                            if self.max_offset(self.cur_pen) == 0 {
                                self.fill_spec(rhs);
                            } else {
                                self.fill_envelope(rhs);
                            };
                            if lhs != MEM_MIN {
                                self.rev_turns = true;
                                lhs = self
                                    .make_spec(
                                        lhs,
                                        self.max_offset(self.cur_pen),
                                        self.internal[4],
                                    );
                                self.rev_turns = false;
                                if self.max_offset(self.cur_pen) == 0 {
                                    self.fill_spec(lhs);
                                } else {
                                    self.fill_envelope(lhs);
                                };
                            }
                        };
                    };
                    if self.info(self.cur_pen) == MEM_MIN {
                        self.toss_pen(self.cur_pen);
                    } else {
                        self.set_info(self.cur_pen, self.info(self.cur_pen) - 1);
                    };
                };
            };
        };
    }
    /// §1070
    pub fn do_ship_out(&mut self) {
        let mut c: i32 = 0;
        self.get_x_next();
        self.var_flag = SEMICOLON;
        self.scan_expression();
        if self.cur_type != TOKEN_LIST {
            if self.cur_type == PICTURE_TYPE {
                self.cur_edges = self.cur_exp;
            } else {
                self.disp_err(MEM_MIN, 971);
                self.help_ptr = 4;
                self.help_line[3] = 972;
                self.help_line[2] = 973;
                self.help_line[1] = 974;
                self.help_line[0] = 970;
                self.put_get_flush_error(0);
                return;
            };
        } else {
            self.find_edges_var(self.cur_exp);
            self.cur_type = VACUOUS;
        };
        if self.cur_edges != MEM_MIN {
            c = self.round_unscaled(self.internal[17]) % 256;
            if c < 0 {
                c += 256;
            }
            if c < self.bc {
                self.bc = c;
            }
            if c > self.ec {
                self.ec = c;
            }
            self.char_exists[c as usize] = true;
            self.gf_dx[c as usize] = self.internal[23];
            self.gf_dy[c as usize] = self.internal[24];
            self.tfm_width[c as usize] = self.tfm_check(CHAR_WD);
            self.tfm_height[c as usize] = self.tfm_check(CHAR_HT);
            self.tfm_depth[c as usize] = self.tfm_check(CHAR_DP);
            self.tfm_ital_corr[c as usize] = self.tfm_check(CHAR_IC);
            if self.internal[33] >= 0 {
                self.ship_out(c);
            }
        }
        self.flush_cur_exp(0);
    }
    /// §1071
    pub fn do_display(&mut self) {
        let mut e: i32 = 0;
        self.get_x_next();
        self.var_flag = IN_WINDOW;
        self.scan_primary();
        if self.cur_type != TOKEN_LIST {
            self.disp_err(MEM_MIN, 971);
            self.help_ptr = 4;
            self.help_line[3] = 972;
            self.help_line[2] = 973;
            self.help_line[1] = 974;
            self.help_line[0] = 970;
            self.put_get_flush_error(0);
        } else {
            'l50: {
                'l45: {
                    e = self.cur_exp;
                    self.cur_type = VACUOUS;
                    self.get_x_next();
                    self.scan_expression();
                    if self.cur_type != KNOWN {
                        break 'l50;
                    }
                    self.cur_exp = self.round_unscaled(self.cur_exp);
                    if self.cur_exp < 0 {
                        break 'l45;
                    }
                    if self.cur_exp > 15 {
                        break 'l45;
                    }
                    if !self.window_open[self.cur_exp as usize] {
                        break 'l45;
                    }
                    self.find_edges_var(e);
                    if self.cur_edges != MEM_MIN {
                        self.disp_edges(self.cur_exp);
                    }
                    return;
                };
                self.cur_exp *= 65536;
            };
            self.disp_err(MEM_MIN, 985);
            self.help_ptr = 1;
            self.help_line[0] = 986;
            self.put_get_flush_error(0);
            self.flush_token_list(e);
        };
    }
    /// The only thing difficult about ‘`openwindow`’ is that the syntax
    /// allows the user to go astray in many ways. The following subroutine
    /// helps keep the necessary program reasonably short and sweet.
    ///
    /// §1072
    pub fn get_pair(&mut self, mut c: i32) -> bool {
        let mut ret: bool = false;
        let mut p: i32 = 0;
        let mut b: bool = false;
        if self.cur_cmd != c {
            ret = false;
        } else {
            self.get_x_next();
            self.scan_expression();
            if self.nice_pair(self.cur_exp, self.cur_type) {
                p = self.value(self.cur_exp);
                self.cur_x = self.value(p);
                self.cur_y = self.value(p + 2);
                b = true;
            } else {
                b = false;
            };
            self.flush_cur_exp(0);
            ret = b;
        };
        ret
    }
    /// §1073
    pub fn do_open_window(&mut self) {
        let mut k: i32 = 0;
        let mut r0: i32 = 0;
        let mut c0: i32 = 0;
        let mut r1: i32 = 0;
        let mut c1: i32 = 0;
        'l45: {
            self.get_x_next();
            self.scan_expression();
            if self.cur_type != KNOWN {
                break 'l45;
            }
            k = self.round_unscaled(self.cur_exp);
            if k < 0 {
                break 'l45;
            }
            if k > 15 {
                break 'l45;
            }
            if !self.get_pair(FROM_TOKEN) {
                break 'l45;
            }
            r0 = self.cur_x;
            c0 = self.cur_y;
            if !self.get_pair(TO_TOKEN) {
                break 'l45;
            }
            r1 = self.cur_x;
            c1 = self.cur_y;
            if !self.get_pair(AT_TOKEN) {
                break 'l45;
            }
            self.open_a_window(k, r0, c0, r1, c1, self.cur_x, self.cur_y);
            return;
        };
        if self.interaction == ERROR_STOP_MODE {}
        self.print_nl(261);
        self.print(987);
        self.help_ptr = 2;
        self.help_line[1] = 988;
        self.help_line[0] = 989;
        self.put_get_error();
    }
    /// §1074
    pub fn do_cull(&mut self) {
        let mut e: i32 = 0;
        let mut keeping: i32 = 0;
        let mut w: i32 = 0;
        let mut w_in: i32 = 0;
        let mut w_out: i32 = 0;
        w = 1;
        self.get_x_next();
        self.var_flag = CULL_OP;
        self.scan_primary();
        if self.cur_type != TOKEN_LIST {
            self.disp_err(MEM_MIN, 971);
            self.help_ptr = 4;
            self.help_line[3] = 972;
            self.help_line[2] = 973;
            self.help_line[1] = 974;
            self.help_line[0] = 970;
            self.put_get_flush_error(0);
        } else {
            'l45: {
                e = self.cur_exp;
                self.cur_type = VACUOUS;
                keeping = self.cur_mod;
                if !self.get_pair(CULL_OP) {
                    break 'l45;
                }
                while self.cur_cmd == WITH_OPTION && self.cur_mod == KNOWN {
                    if self.scan_with() {
                        w = self.cur_exp;
                    }
                }
                if self.cur_x > self.cur_y {
                    break 'l45;
                }
                if keeping == DROP_CODE {
                    if self.cur_x > 0 || self.cur_y < 0 {
                        break 'l45;
                    }
                    w_out = w;
                    w_in = 0;
                } else {
                    if self.cur_x <= 0 && self.cur_y >= 0 {
                        break 'l45;
                    }
                    w_out = 0;
                    w_in = w;
                };
                self.find_edges_var(e);
                if self.cur_edges != MEM_MIN {
                    let t0 = self.floor_unscaled(self.cur_x + 65535);
                    let t1 = self.floor_unscaled(self.cur_y);
                    self.cull_edges(t0, t1, w_out, w_in);
                }
                return;
            };
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(990);
            self.help_ptr = 1;
            self.help_line[0] = 991;
            self.put_get_error();
            self.flush_token_list(e);
        };
    }
    /// §1082
    pub fn do_message(&mut self) {
        let mut m: i32 = 0;
        m = self.cur_mod;
        self.get_x_next();
        self.scan_expression();
        if self.cur_type != STRING_TYPE {
            self.disp_err(MEM_MIN, 699);
            self.help_ptr = 1;
            self.help_line[0] = 995;
            self.put_get_error();
        } else {
            match m {
                MESSAGE_CODE => {
                    self.print_nl(285);
                    self.slow_print(self.cur_exp);
                }
                ERR_MESSAGE_CODE => {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(261);
                    self.print(285);
                    self.slow_print(self.cur_exp);
                    if self.err_help != 0 {
                        self.use_err_help = true;
                    } else if self.long_help_seen {
                        self.help_ptr = 1;
                        self.help_line[0] = 996;
                    } else {
                        if self.interaction < ERROR_STOP_MODE {
                            self.long_help_seen = true;
                        }
                        self.help_ptr = 4;
                        self.help_line[3] = 997;
                        self.help_line[2] = 998;
                        self.help_line[1] = 999;
                        self.help_line[0] = 1000;
                    };
                    self.put_get_error();
                    self.use_err_help = false;
                }
                ERR_HELP_CODE => {
                    if self.err_help != 0 {
                        if (self.str_ref[self.err_help as usize] as i32)
                            < MAX_STR_REF
                        {
                            if self.str_ref[self.err_help as usize] as i32 > 1 {
                                self.str_ref[self.err_help as usize] = (self
                                    .str_ref[self.err_help as usize] as i32 - 1) as u8;
                            } else {
                                self.flush_string(self.err_help);
                            };
                        }
                    }
                    if self.length(self.cur_exp) == 0 {
                        self.err_help = 0;
                    } else {
                        self.err_help = self.cur_exp;
                        if (self.str_ref[self.err_help as usize] as i32)
                            < MAX_STR_REF
                        {
                            self.str_ref[self.err_help as usize] = (self
                                .str_ref[self.err_help as usize] as i32 + 1) as u8;
                        }
                    };
                }
                _ => {}
            };
        };
        self.flush_cur_exp(0);
    }
}
