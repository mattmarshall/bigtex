//! Part 42: Doing the operations
//!
//! # §893
//!
//! The purpose of parsing is primarily to permit people to avoid piles of
//! parentheses. But the real work is done after the structure of an expression
//! has been recognized; that’s when new expressions are generated. We
//! turn now to the guts of METAFONT, which handles individual operators that
//! have come through the parsing mechanism.
//!
//! We’ll start with the easy ones that take no operands, then work our way
//! up to operators with one and ultimately two arguments. In other words,
//! we will write the three procedures `do_nullary`, `do_unary`, and `do_binary`
//! that are invoked periodically by the expression scanners.
//!
//! First let’s make sure that all of the primitive operators are in the
//! hash table. Although `scan_primary` and its relatives made use of the
//! `cmd` code for these operators, the `do` routines base everything
//! on the `mod` code. For example, `do_binary` doesn’t care whether the
//! operation it performs is a `primary_binary` or `secondary_binary`, etc.
//!
//! # §903
//!
//! Negation is easy except when the current expression
//! is of type `independent`, or when it is a pair with one or more
//! `independent` components.
//!
//! It is tempting to argue that the negative of an independent variable
//! is an independent variable, hence we don’t have to do anything when
//! negating it. The fallacy is that other dependent variables pointing
//! to the current expression must change the sign of their
//! coefficients if we make no change to the current expression.
//!
//! Instead, we work around the problem by copying the current expression
//! and recycling it afterwards (cf. the `stash_in` routine).
//!
//! # §915
//!
//! The length operation is somewhat unusual in that it applies to a variety
//! of different types of operands.
//!
//! # §917
//!
//! The turning number is computed only with respect to null pens. A different
//! pen might affect the turning number, in degenerate cases, because autorounding
//! will produce a slightly different path, or because excessively large coordinates
//! might be truncated.
//!
//! # §925
//!
//! Several of the binary operations are potentially complicated by the
//! fact that `independent` values can sneak into capsules. For example,
//! we’ve seen an instance of this difficulty in the unary operation
//! of negation. In order to reduce the number of cases that need to be
//! handled, we first change the two operands (if necessary)
//! to rid them of `independent` components. The original operands are
//! put into capsules called `old_p` and `old_exp`, which will be
//! recycled after the binary operation has been safely carried out.
//!
//! # §926
//!
//! A big node is considered to be “tarnished” if it contains at least one
//! independent component. We will define a simple function called ‘`tarnished`’
//! that returns `null` if and only if its argument is not tarnished.
//!
//! # §932
//!
//! We prefer `dependent` lists to `proto_dependent` ones, because it is
//! nice to retain the extra accuracy of `fraction` coefficients.
//! But we have to handle both kinds, and mixtures too.
//!
//! # §936
//!
//! Let’s turn now to the six basic relations of comparison.
//!
//! # §938
//!
//! When two unknown strings are in the same ring, we know that they are
//! equal. Otherwise, we don’t know whether they are equal or not, so we
//! make no change.
//!
//! # §940
//!
//! Here we use the sneaky fact that `and_op-false_code=or_op-true_code`.
//!
//! # §952
//!
//! The next few sections of the program deal with affine transformations
//! of coordinate data.
use super::*;
impl Mf {
    /// OK, let’s look at the simplest `do` procedure first.
    ///
    /// §895
    pub fn do_nullary(&mut self, mut c: i32) {
        let mut k: i32 = 0;
        if self.arith_error {
            self.clear_arith();
        }
        if self.internal[6] > 131072 {
            self.show_cmd_mod(NULLARY, c);
        }
        match c {
            TRUE_CODE | FALSE_CODE => {
                self.cur_type = BOOLEAN_TYPE;
                self.cur_exp = c;
            }
            NULL_PICTURE_CODE => {
                self.cur_type = PICTURE_TYPE;
                self.cur_exp = self.get_node(EDGE_HEADER_SIZE);
                self.init_edges(self.cur_exp);
            }
            NULL_PEN_CODE => {
                self.cur_type = PEN_TYPE;
                self.cur_exp = 3;
            }
            NORMAL_DEVIATE => {
                self.cur_type = KNOWN;
                self.cur_exp = self.norm_rand();
            }
            PEN_CIRCLE => {
                self.cur_type = FUTURE_PEN;
                self.cur_exp = self.get_node(KNOT_NODE_SIZE);
                self.set_left_type(self.cur_exp, OPEN);
                self.set_right_type(self.cur_exp, OPEN);
                self.set_link(self.cur_exp, self.cur_exp);
                self.set_x_coord(self.cur_exp, 0);
                self.set_y_coord(self.cur_exp, 0);
                self.set_left_x(self.cur_exp, 65536);
                self.set_left_y(self.cur_exp, 0);
                self.set_right_x(self.cur_exp, 0);
                self.set_right_y(self.cur_exp, 65536);
            }
            JOB_NAME_OP => {
                if self.job_name == 0 {
                    self.open_log_file();
                }
                self.cur_type = STRING_TYPE;
                self.cur_exp = self.job_name;
            }
            READ_STRING_OP => {
                if self.interaction <= NONSTOP_MODE {
                    self.fatal_error(835);
                }
                self.begin_file_reading();
                self.set_name(1);
                self.print(285);
                self.term_input();
                if self.pool_ptr + self.last - self.start() > self.max_pool_ptr {
                    if self.pool_ptr + self.last - self.start() > POOL_SIZE {
                        self.overflow(257, POOL_SIZE - self.init_pool_ptr);
                    }
                    self.max_pool_ptr = self.pool_ptr + self.last - self.start();
                }
                for i0 in self.start()..=self.last - 1 {
                    k = i0;
                    self.str_pool[self.pool_ptr as usize] = self.buffer[k as usize]
                        as i32 as u8;
                    self.pool_ptr += 1;
                }
                self.end_file_reading();
                self.cur_type = STRING_TYPE;
                self.cur_exp = self.make_string();
            }
            _ => {}
        };
        if self.arith_error {
            self.clear_arith();
        }
    }
    /// The `nice_pair` function returns `true` if both components of a pair
    /// are known.
    ///
    /// §899
    pub fn nice_pair(&mut self, mut p: i32, mut t: i32) -> bool {
        let mut ret: bool = false;
        if t == PAIR_TYPE {
            p = self.value(p);
            if self.type_(p) == KNOWN {
                if self.type_(p + 2) == KNOWN {
                    ret = true;
                    return ret;
                }
            }
        }
        ret = false;
        ret
    }
    /// §900
    pub fn print_known_or_unknown_type(&mut self, mut t: i32, mut v: i32) {
        self.print_char(40);
        if t < DEPENDENT {
            if t != PAIR_TYPE {
                self.print_type(t);
            } else if self.nice_pair(v, PAIR_TYPE) {
                self.print(337);
            } else {
                self.print(836);
            };
        } else {
            self.print(837);
        };
        self.print_char(41);
    }
    /// §901
    pub fn bad_unary(&mut self, mut c: i32) {
        self.disp_err(MEM_MIN, 838);
        self.print_op(c);
        self.print_known_or_unknown_type(self.cur_type, self.cur_exp);
        self.help_ptr = 3;
        self.help_line[2] = 839;
        self.help_line[1] = 840;
        self.help_line[0] = 841;
        self.put_get_error();
    }
    /// §904
    pub fn negate_dep_list(&mut self, mut p: i32) {
        loop {
            self.set_value(p, -self.value(p));
            if self.info(p) == MEM_MIN {
                return;
            }
            p = self.link(p);
        };
    }
    /// If the current expression is a pair, but the context wants it to
    /// be a path, we call `pair_to_path`.
    ///
    /// §908
    pub fn pair_to_path(&mut self) {
        self.cur_exp = self.new_knot();
        self.cur_type = PATH_TYPE;
    }
    /// In the following procedure, `cur_exp` points to a capsule, which points to
    /// a big node. We want to delete all but one part of the big node.
    ///
    /// §910
    pub fn take_part(&mut self, mut c: i32) {
        let mut p: i32 = 0;
        p = self.value(self.cur_exp);
        self.set_value(17, p);
        self.set_type(17, self.cur_type);
        self.set_link(p, 17);
        self.free_node(self.cur_exp, VALUE_NODE_SIZE);
        self.make_exp_copy(p + 2 * (c - X_PART));
        self.recycle_value(17);
    }
    /// Converts a string to a number.
    ///
    /// §913
    pub fn str_to_num(&mut self, mut c: i32) {
        let mut n: i32 = 0;
        let mut m: i32 = 0;
        let mut k: i32 = 0;
        let mut b: i32 = 0;
        let mut bad_char: bool = false;
        if c == ASCII_OP {
            if self.length(self.cur_exp) == 0 {
                n = -1;
            } else {
                n = self
                    .str_pool[self.str_start[self.cur_exp as usize] as i32 as usize]
                    as i32;
            };
        } else {
            if c == OCT_OP {
                b = 8;
            } else {
                b = 16;
            };
            n = 0;
            bad_char = false;
            for i0 in self.str_start[self.cur_exp as usize]
                as i32..=self.str_start[(self.cur_exp + 1) as usize] as i32 - 1
            {
                k = i0;
                m = self.str_pool[k as usize] as i32;
                if m >= 48 && m <= 57 {
                    m -= 48;
                } else if m >= 65 && m <= 70 {
                    m -= 55;
                } else if m >= 97 && m <= 102 {
                    m -= 87;
                } else {
                    bad_char = true;
                    m = 0;
                };
                if m >= b {
                    bad_char = true;
                    m = 0;
                }
                if n < 32768 / b {
                    n = n * b + m;
                } else {
                    n = 32767;
                };
            }
            if bad_char {
                self.disp_err(MEM_MIN, 843);
                if c == OCT_OP {
                    self.help_ptr = 1;
                    self.help_line[0] = 844;
                } else {
                    self.help_ptr = 1;
                    self.help_line[0] = 845;
                };
                self.put_get_error();
            }
            if n > 4095 {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(846);
                self.print_int(n);
                self.print_char(41);
                self.help_ptr = 1;
                self.help_line[0] = 847;
                self.put_get_error();
            }
        };
        self.flush_cur_exp(n * 65536);
    }
    /// Computes the length of the current path.
    ///
    /// §916
    pub fn path_length(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut n: i32 = 0;
        let mut p: i32 = 0;
        p = self.cur_exp;
        if self.left_type(p) == ENDPOINT {
            n = -65536;
        } else {
            n = 0;
        };
        loop {
            p = self.link(p);
            n += 65536;
            if p == self.cur_exp {
                break;
            }
        };
        ret = n;
        ret
    }
    /// §919
    pub fn test_known(&mut self, mut c: i32) {
        let mut b: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        b = FALSE_CODE;
        match self.cur_type {
            VACUOUS
            | BOOLEAN_TYPE
            | STRING_TYPE
            | PEN_TYPE
            | FUTURE_PEN
            | PATH_TYPE
            | PICTURE_TYPE
            | KNOWN => {
                b = TRUE_CODE;
            }
            TRANSFORM_TYPE | PAIR_TYPE => {
                'l30: {
                    p = self.value(self.cur_exp);
                    q = p + self.big_node_size[(self.cur_type - 13) as usize] as i32;
                    loop {
                        q -= 2;
                        if self.type_(q) != KNOWN {
                            break 'l30;
                        }
                        if q == p {
                            break;
                        }
                    };
                    b = TRUE_CODE;
                };
            }
            _ => {}
        };
        if c == KNOWN_OP {
            self.flush_cur_exp(b);
        } else {
            self.flush_cur_exp(61 - b);
        };
        self.cur_type = BOOLEAN_TYPE;
    }
    /// Things get a bit more interesting when there’s an operand. The
    /// operand to `do_unary` appears in `cur_type` and `cur_exp`.
    ///
    /// §898
    pub fn do_unary(&mut self, mut c: i32) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut x: i32 = 0;
        if self.arith_error {
            self.clear_arith();
        }
        if self.internal[6] > 131072 {
            self.begin_diagnostic();
            self.print_nl(123);
            self.print_op(c);
            self.print_char(40);
            self.print_exp(MEM_MIN, 0);
            self.print(842);
            self.end_diagnostic(false);
        }
        match c {
            PLUS => {
                if self.cur_type < PAIR_TYPE {
                    if self.cur_type != PICTURE_TYPE {
                        self.bad_unary(PLUS);
                    }
                }
            }
            MINUS => {
                match self.cur_type {
                    PAIR_TYPE | INDEPENDENT => {
                        q = self.cur_exp;
                        self.make_exp_copy(q);
                        if self.cur_type == DEPENDENT {
                            self.negate_dep_list(self.dep_list(self.cur_exp));
                        } else if self.cur_type == PAIR_TYPE {
                            p = self.value(self.cur_exp);
                            if self.type_(p) == KNOWN {
                                self.set_value(p, -self.value(p));
                            } else {
                                self.negate_dep_list(self.dep_list(p));
                            };
                            if self.type_(p + 2) == KNOWN {
                                self.set_value(p + 2, -self.value(p + 2));
                            } else {
                                self.negate_dep_list(self.dep_list(p + 2));
                            };
                        }
                        self.recycle_value(q);
                        self.free_node(q, VALUE_NODE_SIZE);
                    }
                    DEPENDENT | PROTO_DEPENDENT => {
                        self.negate_dep_list(self.dep_list(self.cur_exp));
                    }
                    KNOWN => {
                        self.cur_exp = -self.cur_exp;
                    }
                    PICTURE_TYPE => {
                        self.negate_edges(self.cur_exp);
                    }
                    _ => {
                        self.bad_unary(MINUS);
                    }
                };
            }
            NOT_OP => {
                if self.cur_type != BOOLEAN_TYPE {
                    self.bad_unary(NOT_OP);
                } else {
                    self.cur_exp = 61 - self.cur_exp;
                };
            }
            SQRT_OP
            | M_EXP_OP
            | M_LOG_OP
            | SIN_D_OP
            | COS_D_OP
            | FLOOR_OP
            | UNIFORM_DEVIATE
            | ODD_OP
            | CHAR_EXISTS_OP => {
                if self.cur_type != KNOWN {
                    self.bad_unary(c);
                } else {
                    match c {
                        SQRT_OP => {
                            self.cur_exp = self.square_rt(self.cur_exp);
                        }
                        M_EXP_OP => {
                            self.cur_exp = self.m_exp(self.cur_exp);
                        }
                        M_LOG_OP => {
                            self.cur_exp = self.m_log(self.cur_exp);
                        }
                        SIN_D_OP | COS_D_OP => {
                            self.n_sin_cos(self.cur_exp % 23592960 * 16);
                            if c == SIN_D_OP {
                                self.cur_exp = self.round_fraction(self.n_sin);
                            } else {
                                self.cur_exp = self.round_fraction(self.n_cos);
                            };
                        }
                        FLOOR_OP => {
                            self.cur_exp = self.floor_scaled(self.cur_exp);
                        }
                        UNIFORM_DEVIATE => {
                            self.cur_exp = self.unif_rand(self.cur_exp);
                        }
                        ODD_OP => {
                            if odd(self.round_unscaled(self.cur_exp)) {
                                self.cur_exp = TRUE_CODE;
                            } else {
                                self.cur_exp = FALSE_CODE;
                            };
                            self.cur_type = BOOLEAN_TYPE;
                        }
                        CHAR_EXISTS_OP => {
                            self.cur_exp = self.round_unscaled(self.cur_exp) % 256;
                            if self.cur_exp < 0 {
                                self.cur_exp += 256;
                            }
                            if self.char_exists[self.cur_exp as usize] {
                                self.cur_exp = TRUE_CODE;
                            } else {
                                self.cur_exp = FALSE_CODE;
                            };
                            self.cur_type = BOOLEAN_TYPE;
                        }
                        _ => {}
                    };
                };
            }
            ANGLE_OP => {
                if self.nice_pair(self.cur_exp, self.cur_type) {
                    p = self.value(self.cur_exp);
                    x = self.n_arg(self.value(p), self.value(p + 2));
                    if x >= 0 {
                        self.flush_cur_exp((x + 8) / 16);
                    } else {
                        self.flush_cur_exp(-((-x + 8) / 16));
                    };
                } else {
                    self.bad_unary(ANGLE_OP);
                };
            }
            X_PART | Y_PART => {
                if self.cur_type <= PAIR_TYPE && self.cur_type >= TRANSFORM_TYPE {
                    self.take_part(c);
                } else {
                    self.bad_unary(c);
                };
            }
            XX_PART | XY_PART | YX_PART | YY_PART => {
                if self.cur_type == TRANSFORM_TYPE {
                    self.take_part(c);
                } else {
                    self.bad_unary(c);
                };
            }
            CHAR_OP => {
                if self.cur_type != KNOWN {
                    self.bad_unary(CHAR_OP);
                } else {
                    self.cur_exp = self.round_unscaled(self.cur_exp) % 256;
                    self.cur_type = STRING_TYPE;
                    if self.cur_exp < 0 {
                        self.cur_exp += 256;
                    }
                    if self.length(self.cur_exp) != 1 {
                        if self.pool_ptr + 1 > self.max_pool_ptr {
                            if self.pool_ptr + 1 > POOL_SIZE {
                                self.overflow(257, POOL_SIZE - self.init_pool_ptr);
                            }
                            self.max_pool_ptr = self.pool_ptr + 1;
                        }
                        self.str_pool[self.pool_ptr as usize] = self.cur_exp as u8;
                        self.pool_ptr += 1;
                        self.cur_exp = self.make_string();
                    }
                };
            }
            DECIMAL => {
                if self.cur_type != KNOWN {
                    self.bad_unary(DECIMAL);
                } else {
                    self.old_setting = self.selector;
                    self.selector = NEW_STRING;
                    self.print_scaled(self.cur_exp);
                    self.cur_exp = self.make_string();
                    self.selector = self.old_setting;
                    self.cur_type = STRING_TYPE;
                };
            }
            OCT_OP | HEX_OP | ASCII_OP => {
                if self.cur_type != STRING_TYPE {
                    self.bad_unary(c);
                } else {
                    self.str_to_num(c);
                };
            }
            LENGTH_OP => {
                if self.cur_type == STRING_TYPE {
                    self.flush_cur_exp(self.length(self.cur_exp) * 65536);
                } else if self.cur_type == PATH_TYPE {
                    let t0 = self.path_length();
                    self.flush_cur_exp(t0);
                } else if self.cur_type == KNOWN {
                    self.cur_exp = (self.cur_exp).abs();
                } else if self.nice_pair(self.cur_exp, self.cur_type) {
                    let t1 = self
                        .pyth_add(
                            self.value(self.value(self.cur_exp)),
                            self.value(self.value(self.cur_exp) + 2),
                        );
                    self.flush_cur_exp(t1);
                } else {
                    self.bad_unary(c);
                };
            }
            TURNING_OP => {
                if self.cur_type == PAIR_TYPE {
                    self.flush_cur_exp(0);
                } else if self.cur_type != PATH_TYPE {
                    self.bad_unary(TURNING_OP);
                } else if self.left_type(self.cur_exp) == ENDPOINT {
                    self.flush_cur_exp(0);
                } else {
                    self.cur_pen = 3;
                    self.cur_path_type = CONTOUR_CODE;
                    self.cur_exp = self.make_spec(self.cur_exp, -1879080960, 0);
                    self.flush_cur_exp(self.turning_number * 65536);
                };
            }
            BOOLEAN_TYPE => {
                if self.cur_type >= BOOLEAN_TYPE && self.cur_type <= UNKNOWN_BOOLEAN
                {
                    self.flush_cur_exp(TRUE_CODE);
                } else {
                    self.flush_cur_exp(FALSE_CODE);
                };
                self.cur_type = BOOLEAN_TYPE;
            }
            STRING_TYPE => {
                if self.cur_type >= STRING_TYPE && self.cur_type <= UNKNOWN_STRING {
                    self.flush_cur_exp(TRUE_CODE);
                } else {
                    self.flush_cur_exp(FALSE_CODE);
                };
                self.cur_type = BOOLEAN_TYPE;
            }
            PEN_TYPE => {
                if self.cur_type >= PEN_TYPE && self.cur_type <= FUTURE_PEN {
                    self.flush_cur_exp(TRUE_CODE);
                } else {
                    self.flush_cur_exp(FALSE_CODE);
                };
                self.cur_type = BOOLEAN_TYPE;
            }
            PATH_TYPE => {
                if self.cur_type >= PATH_TYPE && self.cur_type <= UNKNOWN_PATH {
                    self.flush_cur_exp(TRUE_CODE);
                } else {
                    self.flush_cur_exp(FALSE_CODE);
                };
                self.cur_type = BOOLEAN_TYPE;
            }
            PICTURE_TYPE => {
                if self.cur_type >= PICTURE_TYPE && self.cur_type <= UNKNOWN_PICTURE
                {
                    self.flush_cur_exp(TRUE_CODE);
                } else {
                    self.flush_cur_exp(FALSE_CODE);
                };
                self.cur_type = BOOLEAN_TYPE;
            }
            TRANSFORM_TYPE | PAIR_TYPE => {
                if self.cur_type == c {
                    self.flush_cur_exp(TRUE_CODE);
                } else {
                    self.flush_cur_exp(FALSE_CODE);
                };
                self.cur_type = BOOLEAN_TYPE;
            }
            NUMERIC_TYPE => {
                if self.cur_type >= KNOWN && self.cur_type <= INDEPENDENT {
                    self.flush_cur_exp(TRUE_CODE);
                } else {
                    self.flush_cur_exp(FALSE_CODE);
                };
                self.cur_type = BOOLEAN_TYPE;
            }
            KNOWN_OP | UNKNOWN_OP => {
                self.test_known(c);
            }
            CYCLE_OP => {
                if self.cur_type != PATH_TYPE {
                    self.flush_cur_exp(FALSE_CODE);
                } else if self.left_type(self.cur_exp) != ENDPOINT {
                    self.flush_cur_exp(TRUE_CODE);
                } else {
                    self.flush_cur_exp(FALSE_CODE);
                };
                self.cur_type = BOOLEAN_TYPE;
            }
            MAKE_PEN_OP => {
                if self.cur_type == PAIR_TYPE {
                    self.pair_to_path();
                }
                if self.cur_type == PATH_TYPE {
                    self.cur_type = FUTURE_PEN;
                } else {
                    self.bad_unary(MAKE_PEN_OP);
                };
            }
            MAKE_PATH_OP => {
                if self.cur_type == FUTURE_PEN {
                    self.materialize_pen();
                }
                if self.cur_type != PEN_TYPE {
                    self.bad_unary(MAKE_PATH_OP);
                } else {
                    let t2 = self.make_path(self.cur_exp);
                    self.flush_cur_exp(t2);
                    self.cur_type = PATH_TYPE;
                };
            }
            TOTAL_WEIGHT_OP => {
                if self.cur_type != PICTURE_TYPE {
                    self.bad_unary(TOTAL_WEIGHT_OP);
                } else {
                    let t3 = self.total_weight(self.cur_exp);
                    self.flush_cur_exp(t3);
                };
            }
            REVERSE => {
                if self.cur_type == PATH_TYPE {
                    p = self.htap_ypoc(self.cur_exp);
                    if self.right_type(p) == ENDPOINT {
                        p = self.link(p);
                    }
                    self.toss_knot_list(self.cur_exp);
                    self.cur_exp = p;
                } else if self.cur_type == PAIR_TYPE {
                    self.pair_to_path();
                } else {
                    self.bad_unary(REVERSE);
                };
            }
            _ => {}
        };
        if self.arith_error {
            self.clear_arith();
        }
    }
    /// §923
    pub fn bad_binary(&mut self, mut p: i32, mut c: i32) {
        self.disp_err(p, 285);
        self.disp_err(MEM_MIN, 838);
        if c >= MIN_OF {
            self.print_op(c);
        }
        self.print_known_or_unknown_type(self.type_(p), p);
        if c >= MIN_OF {
            self.print(479);
        } else {
            self.print_op(c);
        };
        self.print_known_or_unknown_type(self.cur_type, self.cur_exp);
        self.help_ptr = 3;
        self.help_line[2] = 839;
        self.help_line[1] = 848;
        self.help_line[0] = 849;
        self.put_get_error();
    }
    /// §928
    pub fn tarnished(&mut self, mut p: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        q = self.value(p);
        r = q + self.big_node_size[(self.type_(p) - 13) as usize] as i32;
        loop {
            r -= 2;
            if self.type_(r) == INDEPENDENT {
                ret = 1;
                return ret;
            }
            if r == q {
                break;
            }
        };
        ret = MEM_MIN;
        ret
    }
    /// Here’s the current situation: The dependency list `v` of type `t`
    /// should either be put into the current expression (if `q=null`) or
    /// into location `q` within a pair node (otherwise). The destination (`cur_exp`
    /// or `q`) formerly held a dependency list with the same
    /// final pointer as the list `v`.
    ///
    /// §935
    pub fn dep_finish(&mut self, mut v: i32, mut q: i32, mut t: i32) {
        let mut p: i32 = 0;
        let mut vv: i32 = 0;
        if q == MEM_MIN {
            p = self.cur_exp;
        } else {
            p = q;
        };
        self.set_dep_list(p, v);
        self.set_type(p, t);
        if self.info(v) == MEM_MIN {
            vv = self.value(v);
            if q == MEM_MIN {
                self.flush_cur_exp(vv);
            } else {
                self.recycle_value(p);
                self.set_type(q, KNOWN);
                self.set_value(q, vv);
            };
        } else if q == MEM_MIN {
            self.cur_type = t;
        }
        if self.fix_needed {
            self.fix_dependencies();
        }
    }
    /// The first argument to `add_or_subtract` is the location of a value node
    /// in a capsule or pair node that will soon be recycled. The second argument
    /// is either a location within a pair or transform node of `cur_exp`,
    /// or it is null (which means that `cur_exp` itself should be the second
    /// argument).  The third argument is either `plus` or `minus`.
    ///
    /// The sum or difference of the numeric quantities will replace the second
    /// operand.  Arithmetic overflow may go undetected; users aren’t supposed to
    /// be monkeying around with really big values.
    ///
    /// §930
    pub fn add_or_subtract(&mut self, mut p: i32, mut q: i32, mut c: i32) {
        let mut s: i32 = 0;
        let mut t: i32 = 0;
        let mut r: i32 = 0;
        let mut v: i32 = 0;
        if q == MEM_MIN {
            t = self.cur_type;
            if t < DEPENDENT {
                v = self.cur_exp;
            } else {
                v = self.dep_list(self.cur_exp);
            };
        } else {
            t = self.type_(q);
            if t < DEPENDENT {
                v = self.value(q);
            } else {
                v = self.dep_list(q);
            };
        };
        if t == KNOWN {
            if c == MINUS {
                v = -v;
            }
            if self.type_(p) == KNOWN {
                v = self.slow_add(self.value(p), v);
                if q == MEM_MIN {
                    self.cur_exp = v;
                } else {
                    self.set_value(q, v);
                };
                return;
            }
            r = self.dep_list(p);
            while self.info(r) != MEM_MIN {
                r = self.link(r);
            }
            let t0 = self.slow_add(self.value(r), v);
            self.set_value(r, t0);
            if q == MEM_MIN {
                q = self.get_node(VALUE_NODE_SIZE);
                self.cur_exp = q;
                self.cur_type = self.type_(p);
                self.set_name_type(q, CAPSULE);
            }
            self.set_dep_list(q, self.dep_list(p));
            self.set_type(q, self.type_(p));
            self.set_prev_dep(q, self.prev_dep(p));
            self.set_link(self.prev_dep(p), q);
            self.set_type(p, KNOWN);
        } else {
            if c == MINUS {
                self.negate_dep_list(v);
            }
            if self.type_(p) == KNOWN {
                while self.info(v) != MEM_MIN {
                    v = self.link(v);
                }
                let t1 = self.slow_add(self.value(p), self.value(v));
                self.set_value(v, t1);
            } else {
                'l30: {
                    s = self.type_(p);
                    r = self.dep_list(p);
                    if t == DEPENDENT {
                        if s == DEPENDENT {
                            if self.max_coef(r) + self.max_coef(v) < 626349397 {
                                v = self.p_plus_q(v, r, DEPENDENT);
                                break 'l30;
                            }
                        }
                        t = PROTO_DEPENDENT;
                        v = self.p_over_v(v, 65536, DEPENDENT, PROTO_DEPENDENT);
                    }
                    if s == PROTO_DEPENDENT {
                        v = self.p_plus_q(v, r, PROTO_DEPENDENT);
                    } else {
                        v = self.p_plus_fq(v, 65536, r, PROTO_DEPENDENT, DEPENDENT);
                    };
                };
                if q != MEM_MIN {
                    self.dep_finish(v, q, t);
                } else {
                    self.cur_type = t;
                    self.dep_finish(v, MEM_MIN, t);
                };
            };
        };
    }
    /// §943
    pub fn dep_mult(&mut self, mut p: i32, mut v: i32, mut v_is_scaled: bool) {
        let mut q: i32 = 0;
        let mut s: i32 = 0;
        let mut t: i32 = 0;
        if p == MEM_MIN {
            q = self.cur_exp;
        } else if self.type_(p) != KNOWN {
            q = p;
        } else {
            if v_is_scaled {
                let t0 = self.take_scaled(self.value(p), v);
                self.set_value(p, t0);
            } else {
                let t1 = self.take_fraction(self.value(p), v);
                self.set_value(p, t1);
            };
            return;
        };
        t = self.type_(q);
        q = self.dep_list(q);
        s = t;
        if t == DEPENDENT {
            if v_is_scaled {
                if {
                    let t2 = self.max_coef(q);
                    self.ab_vs_cd(t2, (v).abs(), 626349396, 65536)
                } >= 0
                {
                    t = PROTO_DEPENDENT;
                }
            }
        }
        q = self.p_times_v(q, v, s, t, v_is_scaled);
        self.dep_finish(q, p, t);
    }
    /// The `hard_times` routine multiplies a nice pair by a dependency list.
    ///
    /// §946
    pub fn hard_times(&mut self, mut p: i32) {
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut u: i32 = 0;
        let mut v: i32 = 0;
        if self.type_(p) == PAIR_TYPE {
            q = self.stash_cur_exp();
            self.unstash_cur_exp(p);
            p = q;
        }
        r = self.value(self.cur_exp);
        u = self.value(r);
        v = self.value(r + 2);
        self.set_type(r + 2, self.type_(p));
        let t0 = r + 2;
        let t1 = self.copy_dep_list(self.dep_list(p));
        self.new_dep(t0, t1);
        self.set_type(r, self.type_(p));
        self.mem[(r + 1) as usize] = self.mem[(p + 1) as usize];
        self.set_link(self.prev_dep(p), r);
        self.free_node(p, VALUE_NODE_SIZE);
        self.dep_mult(r, u, true);
        self.dep_mult(r + 2, v, true);
    }
    /// §949
    pub fn dep_div(&mut self, mut p: i32, mut v: i32) {
        let mut q: i32 = 0;
        let mut s: i32 = 0;
        let mut t: i32 = 0;
        if p == MEM_MIN {
            q = self.cur_exp;
        } else if self.type_(p) != KNOWN {
            q = p;
        } else {
            let t0 = self.make_scaled(self.value(p), v);
            self.set_value(p, t0);
            return;
        };
        t = self.type_(q);
        q = self.dep_list(q);
        s = t;
        if t == DEPENDENT {
            if {
                let t1 = self.max_coef(q);
                self.ab_vs_cd(t1, 65536, 626349396, (v).abs())
            } >= 0
            {
                t = PROTO_DEPENDENT;
            }
        }
        q = self.p_over_v(q, v, s, t);
        self.dep_finish(q, p, t);
    }
    /// Let `c` be one of the eight transform operators. The procedure call
    /// `set_up_trans(c)` first changes `cur_exp` to a transform that corresponds to
    /// `c` and the original value of `cur_exp`. (In particular, `cur_exp` doesn’t
    /// change at all if `c=transformed_by`.)
    ///
    /// Then, if all components of the resulting transform are `known`, they are
    /// moved to the global variables `txx`, `txy`, `tyx`, `tyy`, `tx`, `ty`;
    /// and `cur_exp` is changed to the known value zero.
    ///
    /// §953
    pub fn set_up_trans(&mut self, mut c: i32) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        if c != TRANSFORMED_BY || self.cur_type != TRANSFORM_TYPE {
            'l30: {
                p = self.stash_cur_exp();
                self.cur_exp = self.id_transform();
                self.cur_type = TRANSFORM_TYPE;
                q = self.value(self.cur_exp);
                match c {
                    ROTATED_BY => {
                        if self.type_(p) == KNOWN {
                            self.n_sin_cos(self.value(p) % 23592960 * 16);
                            let t0 = self.round_fraction(self.n_cos);
                            self.set_value(q + 4, t0);
                            let t1 = self.round_fraction(self.n_sin);
                            self.set_value(q + 8, t1);
                            self.set_value(q + 6, -self.value(q + 8));
                            self.set_value(q + 10, self.value(q + 4));
                            break 'l30;
                        }
                    }
                    SLANTED_BY => {
                        if self.type_(p) > PAIR_TYPE {
                            self.install(q + 6, p);
                            break 'l30;
                        }
                    }
                    SCALED_BY => {
                        if self.type_(p) > PAIR_TYPE {
                            self.install(q + 4, p);
                            self.install(q + 10, p);
                            break 'l30;
                        }
                    }
                    SHIFTED_BY => {
                        if self.type_(p) == PAIR_TYPE {
                            r = self.value(p);
                            self.install(q, r);
                            self.install(q + 2, r + 2);
                            break 'l30;
                        }
                    }
                    X_SCALED => {
                        if self.type_(p) > PAIR_TYPE {
                            self.install(q + 4, p);
                            break 'l30;
                        }
                    }
                    Y_SCALED => {
                        if self.type_(p) > PAIR_TYPE {
                            self.install(q + 10, p);
                            break 'l30;
                        }
                    }
                    Z_SCALED => {
                        if self.type_(p) == PAIR_TYPE {
                            r = self.value(p);
                            self.install(q + 4, r);
                            self.install(q + 10, r);
                            self.install(q + 8, r + 2);
                            if self.type_(r + 2) == KNOWN {
                                self.set_value(r + 2, -self.value(r + 2));
                            } else {
                                self.negate_dep_list(self.dep_list(r + 2));
                            };
                            self.install(q + 6, r + 2);
                            break 'l30;
                        }
                    }
                    TRANSFORMED_BY => {}
                    _ => {}
                };
                self.disp_err(p, 858);
                self.help_ptr = 3;
                self.help_line[2] = 859;
                self.help_line[1] = 860;
                self.help_line[0] = 538;
                self.put_get_error();
            };
            self.recycle_value(p);
            self.free_node(p, VALUE_NODE_SIZE);
        }
        q = self.value(self.cur_exp);
        r = q + TRANSFORM_NODE_SIZE;
        loop {
            r -= 2;
            if self.type_(r) != KNOWN {
                return;
            }
            if r == q {
                break;
            }
        };
        self.txx = self.value(q + 4);
        self.txy = self.value(q + 6);
        self.tyx = self.value(q + 8);
        self.tyy = self.value(q + 10);
        self.tx = self.value(q);
        self.ty = self.value(q + 2);
        self.flush_cur_exp(0);
    }
    /// Procedure `set_up_known_trans` is like `set_up_trans`, but it
    /// insists that the transformation be entirely known.
    ///
    /// §960
    pub fn set_up_known_trans(&mut self, mut c: i32) {
        self.set_up_trans(c);
        if self.cur_type != KNOWN {
            self.disp_err(MEM_MIN, 861);
            self.help_ptr = 3;
            self.help_line[2] = 862;
            self.help_line[1] = 863;
            self.help_line[0] = 538;
            self.put_get_flush_error(0);
            self.txx = 65536;
            self.txy = 0;
            self.tyx = 0;
            self.tyy = 65536;
            self.tx = 0;
            self.ty = 0;
        }
    }
    /// Here’s a procedure that applies the transform `txx..ty` to a pair of
    /// coordinates in locations `p` and `q`.
    ///
    /// §961
    pub fn trans(&mut self, mut p: i32, mut q: i32) {
        let mut v: i32 = 0;
        v = self.take_scaled(self.mem[p as usize].int(), self.txx)
            + self.take_scaled(self.mem[q as usize].int(), self.txy) + self.tx;
        let t0 = self.take_scaled(self.mem[p as usize].int(), self.tyx)
            + self.take_scaled(self.mem[q as usize].int(), self.tyy) + self.ty;
        self.mem[q as usize].set_int(t0);
        self.mem[p as usize].set_int(v);
    }
    /// The simplest transformation procedure applies a transform to all
    /// coordinates of a path. The `null_pen` remains unchanged if it isn’t
    /// being shifted.
    ///
    /// §962
    pub fn path_trans(&mut self, mut p: i32, mut c: i32) {
        let mut q: i32 = 0;
        self.set_up_known_trans(c);
        self.unstash_cur_exp(p);
        if self.cur_type == PEN_TYPE {
            if self.max_offset(self.cur_exp) == 0 {
                if self.tx == 0 {
                    if self.ty == 0 {
                        return;
                    }
                }
            }
            let t0 = self.make_path(self.cur_exp);
            self.flush_cur_exp(t0);
            self.cur_type = FUTURE_PEN;
        }
        q = self.cur_exp;
        loop {
            if self.left_type(q) != ENDPOINT {
                self.trans(q + 3, q + 4);
            }
            self.trans(q + 1, q + 2);
            if self.right_type(q) != ENDPOINT {
                self.trans(q + 5, q + 6);
            }
            q = self.link(q);
            if q == self.cur_exp {
                break;
            }
        };
    }
    /// The next simplest transformation procedure applies to edges.
    /// It is simple primarily because METAFONT doesn’t allow very general
    /// transformations to be made, and because the tricky subroutines
    /// for edge transformation have already been written.
    ///
    /// §963
    pub fn edges_trans(&mut self, mut p: i32, mut c: i32) {
        self.set_up_known_trans(c);
        self.unstash_cur_exp(p);
        self.cur_edges = self.cur_exp;
        if self.link(self.cur_edges) == self.cur_edges {
            return;
        }
        if self.txx == 0 {
            if self.tyy == 0 {
                if self.txy % 65536 == 0 {
                    if self.tyx % 65536 == 0 {
                        self.xy_swap_edges();
                        self.txx = self.txy;
                        self.tyy = self.tyx;
                        self.txy = 0;
                        self.tyx = 0;
                        if self.link(self.cur_edges) == self.cur_edges {
                            return;
                        }
                    }
                }
            }
        }
        if self.txy == 0 {
            if self.tyx == 0 {
                if self.txx % 65536 == 0 {
                    if self.tyy % 65536 == 0 {
                        if self.txx == 0 || self.tyy == 0 {
                            self.toss_edges(self.cur_edges);
                            self.cur_exp = self.get_node(EDGE_HEADER_SIZE);
                            self.init_edges(self.cur_exp);
                        } else {
                            if self.txx < 0 {
                                self.x_reflect_edges();
                                self.txx = -self.txx;
                            }
                            if self.tyy < 0 {
                                self.y_reflect_edges();
                                self.tyy = -self.tyy;
                            }
                            if self.txx != 65536 {
                                self.x_scale_edges(self.txx / 65536);
                            }
                            if self.tyy != 65536 {
                                self.y_scale_edges(self.tyy / 65536);
                            }
                            self.tx = self.round_unscaled(self.tx);
                            self.ty = self.round_unscaled(self.ty);
                            if self.m_min(self.cur_edges) + self.tx <= 0
                                || self.m_max(self.cur_edges) + self.tx >= 8192
                                || self.n_min(self.cur_edges) + self.ty <= 0
                                || self.n_max(self.cur_edges) + self.ty >= 8191
                                || (self.tx).abs() >= 4096 || (self.ty).abs() >= 4096
                            {
                                if self.interaction == ERROR_STOP_MODE {}
                                self.print_nl(261);
                                self.print(867);
                                self.help_ptr = 3;
                                self.help_line[2] = 868;
                                self.help_line[1] = 537;
                                self.help_line[0] = 538;
                                self.put_get_error();
                            } else {
                                if self.tx != 0 {
                                    if !((self.m_offset(self.cur_edges) - self.tx - 4096).abs()
                                        < 4096)
                                    {
                                        self.fix_offset();
                                    }
                                    self.set_m_min(
                                        self.cur_edges,
                                        self.m_min(self.cur_edges) + self.tx,
                                    );
                                    self.set_m_max(
                                        self.cur_edges,
                                        self.m_max(self.cur_edges) + self.tx,
                                    );
                                    self.set_m_offset(
                                        self.cur_edges,
                                        self.m_offset(self.cur_edges) - self.tx,
                                    );
                                    self.set_last_window_time(self.cur_edges, 0);
                                }
                                if self.ty != 0 {
                                    self.set_n_min(
                                        self.cur_edges,
                                        self.n_min(self.cur_edges) + self.ty,
                                    );
                                    self.set_n_max(
                                        self.cur_edges,
                                        self.n_max(self.cur_edges) + self.ty,
                                    );
                                    self.set_n_pos(
                                        self.cur_edges,
                                        self.n_pos(self.cur_edges) + self.ty,
                                    );
                                    self.set_last_window_time(self.cur_edges, 0);
                                }
                            };
                        };
                        return;
                    }
                }
            }
        }
        if self.interaction == ERROR_STOP_MODE {}
        self.print_nl(261);
        self.print(864);
        self.help_ptr = 3;
        self.help_line[2] = 865;
        self.help_line[1] = 866;
        self.help_line[0] = 538;
        self.put_get_error();
    }
    /// Let `p` point to a two-word value field inside a big node of `cur_exp`,
    /// and let `q` point to a another value field. The `bilin1` procedure
    /// replaces `p` by `p·t+q·u+δ`.
    ///
    /// §968
    pub fn bilin1(
        &mut self,
        mut p: i32,
        mut t: i32,
        mut q: i32,
        mut u: i32,
        mut delta: i32,
    ) {
        let mut r: i32 = 0;
        if t != 65536 {
            self.dep_mult(p, t, true);
        }
        if u != 0 {
            if self.type_(q) == KNOWN {
                delta = delta + self.take_scaled(self.value(q), u);
            } else {
                if self.type_(p) != PROTO_DEPENDENT {
                    if self.type_(p) == KNOWN {
                        let t0 = p;
                        let t1 = self.const_dependency(self.value(p));
                        self.new_dep(t0, t1);
                    } else {
                        let t2 = self
                            .p_times_v(
                                self.dep_list(p),
                                65536,
                                DEPENDENT,
                                PROTO_DEPENDENT,
                                true,
                            );
                        self.set_dep_list(p, t2);
                    };
                    self.set_type(p, PROTO_DEPENDENT);
                }
                let t3 = self
                    .p_plus_fq(
                        self.dep_list(p),
                        u,
                        self.dep_list(q),
                        PROTO_DEPENDENT,
                        self.type_(q),
                    );
                self.set_dep_list(p, t3);
            };
        }
        if self.type_(p) == KNOWN {
            self.set_value(p, self.value(p) + delta);
        } else {
            r = self.dep_list(p);
            while self.info(r) != MEM_MIN {
                r = self.link(r);
            }
            delta = self.value(r) + delta;
            if r != self.dep_list(p) {
                self.set_value(r, delta);
            } else {
                self.recycle_value(p);
                self.set_type(p, KNOWN);
                self.set_value(p, delta);
            };
        };
        if self.fix_needed {
            self.fix_dependencies();
        }
    }
    /// Let `p` be a `proto_dependent` value whose dependency list ends
    /// at `dep_final`. The following procedure adds `v` times another
    /// numeric quantity to `p`.
    ///
    /// §971
    pub fn add_mult_dep(&mut self, mut p: i32, mut v: i32, mut r: i32) {
        if self.type_(r) == KNOWN {
            let t0 = self.value(self.dep_final) + self.take_scaled(self.value(r), v);
            self.set_value(self.dep_final, t0);
        } else {
            let t1 = self
                .p_plus_fq(
                    self.dep_list(p),
                    v,
                    self.dep_list(r),
                    PROTO_DEPENDENT,
                    self.type_(r),
                );
            self.set_dep_list(p, t1);
            if self.fix_needed {
                self.fix_dependencies();
            }
        };
    }
    /// The `bilin2` procedure is something like `bilin1`, but with known
    /// and unknown quantities reversed. Parameter `p` points to a value field
    /// within the big node for `cur_exp`; and `type(p)=known`. Parameters
    /// `t` and `u` point to value fields elsewhere; so does parameter `q`,
    /// unless it is `null` (which stands for zero). Location `p` will be
    /// replaced by `p·t+v·u+q`.
    ///
    /// §972
    pub fn bilin2(
        &mut self,
        mut p: i32,
        mut t: i32,
        mut v: i32,
        mut u: i32,
        mut q: i32,
    ) {
        let mut vv: i32 = 0;
        vv = self.value(p);
        self.set_type(p, PROTO_DEPENDENT);
        let t0 = p;
        let t1 = self.const_dependency(0);
        self.new_dep(t0, t1);
        if vv != 0 {
            self.add_mult_dep(p, vv, t);
        }
        if v != 0 {
            self.add_mult_dep(p, v, u);
        }
        if q != MEM_MIN {
            self.add_mult_dep(p, 65536, q);
        }
        if self.dep_list(p) == self.dep_final {
            vv = self.value(self.dep_final);
            self.recycle_value(p);
            self.set_type(p, KNOWN);
            self.set_value(p, vv);
        }
    }
    /// Finally, in `bilin3` everything is `known`.
    ///
    /// §974
    pub fn bilin3(
        &mut self,
        mut p: i32,
        mut t: i32,
        mut v: i32,
        mut u: i32,
        mut delta: i32,
    ) {
        if t != 65536 {
            delta = delta + self.take_scaled(self.value(p), t);
        } else {
            delta += self.value(p);
        };
        if u != 0 {
            let t0 = delta + self.take_scaled(v, u);
            self.set_value(p, t0);
        } else {
            self.set_value(p, delta);
        };
    }
    /// The hard cases of transformation occur when big nodes are involved,
    /// and when some of their components are unknown.
    ///
    /// §966
    pub fn big_trans(&mut self, mut p: i32, mut c: i32) {
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut pp: i32 = 0;
        let mut qq: i32 = 0;
        let mut s: i32 = 0;
        s = self.big_node_size[(self.type_(p) - 13) as usize] as i32;
        q = self.value(p);
        r = q + s;
        loop {
            r -= 2;
            if self.type_(r) != KNOWN {
                self.set_up_known_trans(c);
                self.make_exp_copy(p);
                r = self.value(self.cur_exp);
                if self.cur_type == TRANSFORM_TYPE {
                    self.bilin1(r + 10, self.tyy, q + 6, self.tyx, 0);
                    self.bilin1(r + 8, self.tyy, q + 4, self.tyx, 0);
                    self.bilin1(r + 6, self.txx, q + 10, self.txy, 0);
                    self.bilin1(r + 4, self.txx, q + 8, self.txy, 0);
                }
                self.bilin1(r + 2, self.tyy, q, self.tyx, self.ty);
                self.bilin1(r, self.txx, q + 2, self.txy, self.tx);
                return;
            }
            if r == q {
                break;
            }
        };
        self.set_up_trans(c);
        if self.cur_type == KNOWN {
            self.make_exp_copy(p);
            r = self.value(self.cur_exp);
            if self.cur_type == TRANSFORM_TYPE {
                self.bilin3(r + 10, self.tyy, self.value(q + 6), self.tyx, 0);
                self.bilin3(r + 8, self.tyy, self.value(q + 4), self.tyx, 0);
                self.bilin3(r + 6, self.txx, self.value(q + 10), self.txy, 0);
                self.bilin3(r + 4, self.txx, self.value(q + 8), self.txy, 0);
            }
            self.bilin3(r + 2, self.tyy, self.value(q), self.tyx, self.ty);
            self.bilin3(r, self.txx, self.value(q + 2), self.txy, self.tx);
        } else {
            pp = self.stash_cur_exp();
            qq = self.value(pp);
            self.make_exp_copy(p);
            r = self.value(self.cur_exp);
            if self.cur_type == TRANSFORM_TYPE {
                self.bilin2(r + 10, qq + 10, self.value(q + 6), qq + 8, MEM_MIN);
                self.bilin2(r + 8, qq + 10, self.value(q + 4), qq + 8, MEM_MIN);
                self.bilin2(r + 6, qq + 4, self.value(q + 10), qq + 6, MEM_MIN);
                self.bilin2(r + 4, qq + 4, self.value(q + 8), qq + 6, MEM_MIN);
            }
            self.bilin2(r + 2, qq + 10, self.value(q), qq + 8, qq + 2);
            self.bilin2(r, qq + 4, self.value(q + 2), qq + 6, qq);
            self.recycle_value(pp);
            self.free_node(pp, VALUE_NODE_SIZE);
        };
    }
    /// §976
    pub fn cat(&mut self, mut p: i32) {
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut k: i32 = 0;
        a = self.value(p);
        b = self.cur_exp;
        if self.pool_ptr + self.length(a) + self.length(b) > self.max_pool_ptr {
            if self.pool_ptr + self.length(a) + self.length(b) > POOL_SIZE {
                self.overflow(257, POOL_SIZE - self.init_pool_ptr);
            }
            self.max_pool_ptr = self.pool_ptr + self.length(a) + self.length(b);
        }
        for i0 in self.str_start[a as usize]
            as i32..=self.str_start[(a + 1) as usize] as i32 - 1
        {
            k = i0;
            self.str_pool[self.pool_ptr as usize] = self.str_pool[k as usize] as i32
                as u8;
            self.pool_ptr += 1;
        }
        for i1 in self.str_start[b as usize]
            as i32..=self.str_start[(b + 1) as usize] as i32 - 1
        {
            k = i1;
            self.str_pool[self.pool_ptr as usize] = self.str_pool[k as usize] as i32
                as u8;
            self.pool_ptr += 1;
        }
        self.cur_exp = self.make_string();
        if (self.str_ref[b as usize] as i32) < MAX_STR_REF {
            if self.str_ref[b as usize] as i32 > 1 {
                self.str_ref[b as usize] = (self.str_ref[b as usize] as i32 - 1)
                    as u8;
            } else {
                self.flush_string(b);
            };
        }
    }
    /// §977
    pub fn chop_string(&mut self, mut p: i32) {
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut l: i32 = 0;
        let mut k: i32 = 0;
        let mut s: i32 = 0;
        let mut reversed: bool = false;
        a = self.round_unscaled(self.value(p));
        b = self.round_unscaled(self.value(p + 2));
        if a <= b {
            reversed = false;
        } else {
            reversed = true;
            k = a;
            a = b;
            b = k;
        };
        s = self.cur_exp;
        l = self.length(s);
        if a < 0 {
            a = 0;
            if b < 0 {
                b = 0;
            }
        }
        if b > l {
            b = l;
            if a > l {
                a = l;
            }
        }
        if self.pool_ptr + b - a > self.max_pool_ptr {
            if self.pool_ptr + b - a > POOL_SIZE {
                self.overflow(257, POOL_SIZE - self.init_pool_ptr);
            }
            self.max_pool_ptr = self.pool_ptr + b - a;
        }
        if reversed {
            for i0 in (self.str_start[s as usize] as i32
                + a..=self.str_start[s as usize] as i32 + b - 1)
                .rev()
            {
                k = i0;
                self.str_pool[self.pool_ptr as usize] = self.str_pool[k as usize]
                    as i32 as u8;
                self.pool_ptr += 1;
            }
        } else {
            for i1 in self.str_start[s as usize] as i32
                + a..=self.str_start[s as usize] as i32 + b - 1
            {
                k = i1;
                self.str_pool[self.pool_ptr as usize] = self.str_pool[k as usize]
                    as i32 as u8;
                self.pool_ptr += 1;
            }
        };
        self.cur_exp = self.make_string();
        if (self.str_ref[s as usize] as i32) < MAX_STR_REF {
            if self.str_ref[s as usize] as i32 > 1 {
                self.str_ref[s as usize] = (self.str_ref[s as usize] as i32 - 1)
                    as u8;
            } else {
                self.flush_string(s);
            };
        }
    }
    /// §978
    pub fn chop_path(&mut self, mut p: i32) {
        let mut q: i32 = 0;
        let mut pp: i32 = 0;
        let mut qq: i32 = 0;
        let mut rr: i32 = 0;
        let mut ss: i32 = 0;
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut k: i32 = 0;
        let mut l: i32 = 0;
        let mut reversed: bool = false;
        l = self.path_length();
        a = self.value(p);
        b = self.value(p + 2);
        if a <= b {
            reversed = false;
        } else {
            reversed = true;
            k = a;
            a = b;
            b = k;
        };
        if a < 0 {
            if self.left_type(self.cur_exp) == ENDPOINT {
                a = 0;
                if b < 0 {
                    b = 0;
                }
            } else {
                loop {
                    a += l;
                    b += l;
                    if a >= 0 {
                        break;
                    }
                };
            };
        }
        if b > l {
            if self.left_type(self.cur_exp) == ENDPOINT {
                b = l;
                if a > l {
                    a = l;
                }
            } else {
                while a >= l {
                    a -= l;
                    b -= l;
                }
            };
        }
        q = self.cur_exp;
        while a >= 65536 {
            q = self.link(q);
            a -= 65536;
            b -= 65536;
        }
        if b == a {
            if a > 0 {
                qq = self.link(q);
                self.split_cubic(q, a * 4096, self.x_coord(qq), self.y_coord(qq));
                q = self.link(q);
            }
            pp = self.copy_knot(q);
            qq = pp;
        } else {
            pp = self.copy_knot(q);
            qq = pp;
            loop {
                q = self.link(q);
                rr = qq;
                qq = self.copy_knot(q);
                self.set_link(rr, qq);
                b -= 65536;
                if b <= 0 {
                    break;
                }
            };
            if a > 0 {
                ss = pp;
                pp = self.link(pp);
                self.split_cubic(ss, a * 4096, self.x_coord(pp), self.y_coord(pp));
                pp = self.link(ss);
                self.free_node(ss, KNOT_NODE_SIZE);
                if rr == ss {
                    b = self.make_scaled(b, 65536 - a);
                    rr = pp;
                }
            }
            if b < 0 {
                self.split_cubic(
                    rr,
                    (b + 65536) * 4096,
                    self.x_coord(qq),
                    self.y_coord(qq),
                );
                self.free_node(qq, KNOT_NODE_SIZE);
                qq = self.link(rr);
            }
        };
        self.set_left_type(pp, ENDPOINT);
        self.set_right_type(qq, ENDPOINT);
        self.set_link(qq, pp);
        self.toss_knot_list(self.cur_exp);
        if reversed {
            self.cur_exp = {
                let t0 = self.htap_ypoc(pp);
                self.link(t0)
            };
            self.toss_knot_list(pp);
        } else {
            self.cur_exp = pp;
        };
    }
    /// The `pair_value` routine changes the current expression to a
    /// given ordered pair of values.
    ///
    /// §982
    pub fn pair_value(&mut self, mut x: i32, mut y: i32) {
        let mut p: i32 = 0;
        p = self.get_node(VALUE_NODE_SIZE);
        self.flush_cur_exp(p);
        self.cur_type = PAIR_TYPE;
        self.set_type(p, PAIR_TYPE);
        self.set_name_type(p, CAPSULE);
        self.init_big_node(p);
        p = self.value(p);
        self.set_type(p, KNOWN);
        self.set_value(p, x);
        self.set_type(p + 2, KNOWN);
        self.set_value(p + 2, y);
    }
    /// §984
    pub fn set_up_offset(&mut self, mut p: i32) {
        self.find_offset(self.value(p), self.value(p + 2), self.cur_exp);
        self.pair_value(self.cur_x, self.cur_y);
    }
    /// §984
    pub fn set_up_direction_time(&mut self, mut p: i32) {
        let t0 = self
            .find_direction_time(self.value(p), self.value(p + 2), self.cur_exp);
        self.flush_cur_exp(t0);
    }
    /// §985
    pub fn find_point(&mut self, mut v: i32, mut c: i32) {
        let mut p: i32 = 0;
        let mut n: i32 = 0;
        let mut q: i32 = 0;
        p = self.cur_exp;
        if self.left_type(p) == ENDPOINT {
            n = -65536;
        } else {
            n = 0;
        };
        loop {
            p = self.link(p);
            n += 65536;
            if p == self.cur_exp {
                break;
            }
        };
        if n == 0 {
            v = 0;
        } else if v < 0 {
            if self.left_type(p) == ENDPOINT {
                v = 0;
            } else {
                v = n - 1 - (-v - 1) % n;
            };
        } else if v > n {
            if self.left_type(p) == ENDPOINT {
                v = n;
            } else {
                v = v % n;
            };
        }
        p = self.cur_exp;
        while v >= 65536 {
            p = self.link(p);
            v -= 65536;
        }
        if v != 0 {
            q = self.link(p);
            self.split_cubic(p, v * 4096, self.x_coord(q), self.y_coord(q));
            p = self.link(p);
        }
        match c {
            POINT_OF => {
                self.pair_value(self.x_coord(p), self.y_coord(p));
            }
            PRECONTROL_OF => {
                if self.left_type(p) == ENDPOINT {
                    self.pair_value(self.x_coord(p), self.y_coord(p));
                } else {
                    self.pair_value(self.left_x(p), self.left_y(p));
                };
            }
            POSTCONTROL_OF => {
                if self.right_type(p) == ENDPOINT {
                    self.pair_value(self.x_coord(p), self.y_coord(p));
                } else {
                    self.pair_value(self.right_x(p), self.right_y(p));
                };
            }
            _ => {}
        };
    }
    /// Finally, we have the operations that combine a capsule `p`
    /// with the current expression.
    ///
    /// §922
    pub fn do_binary(&mut self, mut p: i32, mut c: i32) {
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut rr: i32 = 0;
        let mut old_p: i32 = 0;
        let mut old_exp: i32 = 0;
        let mut v: i32 = 0;
        'l10: {
            if self.arith_error {
                self.clear_arith();
            }
            if self.internal[6] > 131072 {
                self.begin_diagnostic();
                self.print_nl(850);
                self.print_exp(p, 0);
                self.print_char(41);
                self.print_op(c);
                self.print_char(40);
                self.print_exp(MEM_MIN, 0);
                self.print(842);
                self.end_diagnostic(false);
            }
            match self.type_(p) {
                TRANSFORM_TYPE | PAIR_TYPE => {
                    old_p = self.tarnished(p);
                }
                INDEPENDENT => {
                    old_p = 1;
                }
                _ => {
                    old_p = MEM_MIN;
                }
            };
            if old_p != MEM_MIN {
                q = self.stash_cur_exp();
                old_p = p;
                self.make_exp_copy(old_p);
                p = self.stash_cur_exp();
                self.unstash_cur_exp(q);
            }
            match self.cur_type {
                TRANSFORM_TYPE | PAIR_TYPE => {
                    old_exp = self.tarnished(self.cur_exp);
                }
                INDEPENDENT => {
                    old_exp = 1;
                }
                _ => {
                    old_exp = MEM_MIN;
                }
            };
            if old_exp != MEM_MIN {
                old_exp = self.cur_exp;
                self.make_exp_copy(old_exp);
            }
            match c {
                PLUS | MINUS => {
                    if self.cur_type < PAIR_TYPE || self.type_(p) < PAIR_TYPE {
                        if self.cur_type == PICTURE_TYPE
                            && self.type_(p) == PICTURE_TYPE
                        {
                            if c == MINUS {
                                self.negate_edges(self.cur_exp);
                            }
                            self.cur_edges = self.cur_exp;
                            self.merge_edges(self.value(p));
                        } else {
                            self.bad_binary(p, c);
                        };
                    } else if self.cur_type == PAIR_TYPE {
                        if self.type_(p) != PAIR_TYPE {
                            self.bad_binary(p, c);
                        } else {
                            q = self.value(p);
                            r = self.value(self.cur_exp);
                            self.add_or_subtract(q, r, c);
                            self.add_or_subtract(q + 2, r + 2, c);
                        };
                    } else if self.type_(p) == PAIR_TYPE {
                        self.bad_binary(p, c);
                    } else {
                        self.add_or_subtract(p, MEM_MIN, c);
                    };
                }
                LESS_THAN
                | LESS_OR_EQUAL
                | GREATER_THAN
                | GREATER_OR_EQUAL
                | EQUAL_TO
                | UNEQUAL_TO => {
                    'l30: {
                        if self.cur_type > PAIR_TYPE && self.type_(p) > PAIR_TYPE {
                            self.add_or_subtract(p, MEM_MIN, MINUS);
                        } else if self.cur_type != self.type_(p) {
                            self.bad_binary(p, c);
                            break 'l30;
                        } else if self.cur_type == STRING_TYPE {
                            let t0 = self.str_vs_str(self.value(p), self.cur_exp);
                            self.flush_cur_exp(t0);
                        } else if self.cur_type == UNKNOWN_STRING
                            || self.cur_type == UNKNOWN_BOOLEAN
                        {
                            q = self.value(self.cur_exp);
                            while q != self.cur_exp && q != p {
                                q = self.value(q);
                            }
                            if q == p {
                                self.flush_cur_exp(0);
                            }
                        } else if self.cur_type == PAIR_TYPE
                            || self.cur_type == TRANSFORM_TYPE
                        {
                            q = self.value(p);
                            r = self.value(self.cur_exp);
                            rr = r
                                + self.big_node_size[(self.cur_type - 13) as usize] as i32
                                - 2;
                            'l31: loop {
                                self.add_or_subtract(q, r, MINUS);
                                if self.type_(r) != KNOWN {
                                    break 'l31;
                                }
                                if self.value(r) != 0 {
                                    break 'l31;
                                }
                                if r == rr {
                                    break 'l31;
                                }
                                q += 2;
                                r += 2;
                            };
                            self.take_part(X_PART + (r - self.value(self.cur_exp)) / 2);
                        } else if self.cur_type == BOOLEAN_TYPE {
                            self.flush_cur_exp(self.cur_exp - self.value(p));
                        } else {
                            self.bad_binary(p, c);
                            break 'l30;
                        };
                        if self.cur_type != KNOWN {
                            if self.cur_type < KNOWN {
                                self.disp_err(p, 285);
                                self.help_ptr = 1;
                                self.help_line[0] = 851;
                            } else {
                                self.help_ptr = 2;
                                self.help_line[1] = 852;
                                self.help_line[0] = 853;
                            };
                            self.disp_err(MEM_MIN, 854);
                            self.put_get_flush_error(FALSE_CODE);
                        } else {
                            match c {
                                LESS_THAN => {
                                    if self.cur_exp < 0 {
                                        self.cur_exp = TRUE_CODE;
                                    } else {
                                        self.cur_exp = FALSE_CODE;
                                    };
                                }
                                LESS_OR_EQUAL => {
                                    if self.cur_exp <= 0 {
                                        self.cur_exp = TRUE_CODE;
                                    } else {
                                        self.cur_exp = FALSE_CODE;
                                    };
                                }
                                GREATER_THAN => {
                                    if self.cur_exp > 0 {
                                        self.cur_exp = TRUE_CODE;
                                    } else {
                                        self.cur_exp = FALSE_CODE;
                                    };
                                }
                                GREATER_OR_EQUAL => {
                                    if self.cur_exp >= 0 {
                                        self.cur_exp = TRUE_CODE;
                                    } else {
                                        self.cur_exp = FALSE_CODE;
                                    };
                                }
                                EQUAL_TO => {
                                    if self.cur_exp == 0 {
                                        self.cur_exp = TRUE_CODE;
                                    } else {
                                        self.cur_exp = FALSE_CODE;
                                    };
                                }
                                UNEQUAL_TO => {
                                    if self.cur_exp != 0 {
                                        self.cur_exp = TRUE_CODE;
                                    } else {
                                        self.cur_exp = FALSE_CODE;
                                    };
                                }
                                _ => {}
                            };
                        };
                        self.cur_type = BOOLEAN_TYPE;
                    };
                }
                AND_OP | OR_OP => {
                    if self.type_(p) != BOOLEAN_TYPE || self.cur_type != BOOLEAN_TYPE
                    {
                        self.bad_binary(p, c);
                    } else if self.value(p) == c - 45 {
                        self.cur_exp = self.value(p);
                    }
                }
                TIMES => {
                    if self.cur_type < PAIR_TYPE || self.type_(p) < PAIR_TYPE {
                        self.bad_binary(p, TIMES);
                    } else if self.cur_type == KNOWN || self.type_(p) == KNOWN {
                        if self.type_(p) == KNOWN {
                            v = self.value(p);
                            self.free_node(p, VALUE_NODE_SIZE);
                        } else {
                            v = self.cur_exp;
                            self.unstash_cur_exp(p);
                        };
                        if self.cur_type == KNOWN {
                            self.cur_exp = self.take_scaled(self.cur_exp, v);
                        } else if self.cur_type == PAIR_TYPE {
                            p = self.value(self.cur_exp);
                            self.dep_mult(p, v, true);
                            self.dep_mult(p + 2, v, true);
                        } else {
                            self.dep_mult(MEM_MIN, v, true);
                        };
                        break 'l10;
                    } else if self.nice_pair(p, self.type_(p))
                        && self.cur_type > PAIR_TYPE
                        || self.nice_pair(self.cur_exp, self.cur_type)
                            && self.type_(p) > PAIR_TYPE
                    {
                        self.hard_times(p);
                        break 'l10;
                    } else {
                        self.bad_binary(p, TIMES);
                    };
                }
                OVER => {
                    if self.cur_type != KNOWN || self.type_(p) < PAIR_TYPE {
                        self.bad_binary(p, OVER);
                    } else {
                        v = self.cur_exp;
                        self.unstash_cur_exp(p);
                        if v == 0 {
                            self.disp_err(MEM_MIN, 784);
                            self.help_ptr = 2;
                            self.help_line[1] = 856;
                            self.help_line[0] = 857;
                            self.put_get_error();
                        } else if self.cur_type == KNOWN {
                            self.cur_exp = self.make_scaled(self.cur_exp, v);
                        } else if self.cur_type == PAIR_TYPE {
                            p = self.value(self.cur_exp);
                            self.dep_div(p, v);
                            self.dep_div(p + 2, v);
                        } else {
                            self.dep_div(MEM_MIN, v);
                        };
                        break 'l10;
                    };
                }
                PYTHAG_ADD | PYTHAG_SUB => {
                    if self.cur_type == KNOWN && self.type_(p) == KNOWN {
                        if c == PYTHAG_ADD {
                            self.cur_exp = self.pyth_add(self.value(p), self.cur_exp);
                        } else {
                            self.cur_exp = self.pyth_sub(self.value(p), self.cur_exp);
                        };
                    } else {
                        self.bad_binary(p, c);
                    };
                }
                ROTATED_BY
                | SLANTED_BY
                | SCALED_BY
                | SHIFTED_BY
                | TRANSFORMED_BY
                | X_SCALED
                | Y_SCALED
                | Z_SCALED => {
                    if self.type_(p) == PATH_TYPE || self.type_(p) == FUTURE_PEN
                        || self.type_(p) == PEN_TYPE
                    {
                        self.path_trans(p, c);
                        break 'l10;
                    } else if self.type_(p) == PAIR_TYPE
                        || self.type_(p) == TRANSFORM_TYPE
                    {
                        self.big_trans(p, c);
                    } else if self.type_(p) == PICTURE_TYPE {
                        self.edges_trans(p, c);
                        break 'l10;
                    } else {
                        self.bad_binary(p, c);
                    };
                }
                CONCATENATE => {
                    if self.cur_type == STRING_TYPE && self.type_(p) == STRING_TYPE {
                        self.cat(p);
                    } else {
                        self.bad_binary(p, CONCATENATE);
                    };
                }
                SUBSTRING_OF => {
                    if self.nice_pair(p, self.type_(p))
                        && self.cur_type == STRING_TYPE
                    {
                        self.chop_string(self.value(p));
                    } else {
                        self.bad_binary(p, SUBSTRING_OF);
                    };
                }
                SUBPATH_OF => {
                    if self.cur_type == PAIR_TYPE {
                        self.pair_to_path();
                    }
                    if self.nice_pair(p, self.type_(p)) && self.cur_type == PATH_TYPE
                    {
                        self.chop_path(self.value(p));
                    } else {
                        self.bad_binary(p, SUBPATH_OF);
                    };
                }
                POINT_OF | PRECONTROL_OF | POSTCONTROL_OF => {
                    if self.cur_type == PAIR_TYPE {
                        self.pair_to_path();
                    }
                    if self.cur_type == PATH_TYPE && self.type_(p) == KNOWN {
                        self.find_point(self.value(p), c);
                    } else {
                        self.bad_binary(p, c);
                    };
                }
                PEN_OFFSET_OF => {
                    if self.cur_type == FUTURE_PEN {
                        self.materialize_pen();
                    }
                    if self.cur_type == PEN_TYPE && self.nice_pair(p, self.type_(p))
                    {
                        self.set_up_offset(self.value(p));
                    } else {
                        self.bad_binary(p, PEN_OFFSET_OF);
                    };
                }
                DIRECTION_TIME_OF => {
                    if self.cur_type == PAIR_TYPE {
                        self.pair_to_path();
                    }
                    if self.cur_type == PATH_TYPE && self.nice_pair(p, self.type_(p))
                    {
                        self.set_up_direction_time(self.value(p));
                    } else {
                        self.bad_binary(p, DIRECTION_TIME_OF);
                    };
                }
                INTERSECT => {
                    if self.type_(p) == PAIR_TYPE {
                        q = self.stash_cur_exp();
                        self.unstash_cur_exp(p);
                        self.pair_to_path();
                        p = self.stash_cur_exp();
                        self.unstash_cur_exp(q);
                    }
                    if self.cur_type == PAIR_TYPE {
                        self.pair_to_path();
                    }
                    if self.cur_type == PATH_TYPE && self.type_(p) == PATH_TYPE {
                        self.path_intersection(self.value(p), self.cur_exp);
                        self.pair_value(self.cur_t, self.cur_tt);
                    } else {
                        self.bad_binary(p, INTERSECT);
                    };
                }
                _ => {}
            };
            self.recycle_value(p);
            self.free_node(p, VALUE_NODE_SIZE);
        };
        if self.arith_error {
            self.clear_arith();
        }
        if old_p != MEM_MIN {
            self.recycle_value(old_p);
            self.free_node(old_p, VALUE_NODE_SIZE);
        }
        if old_exp != MEM_MIN {
            self.recycle_value(old_exp);
            self.free_node(old_exp, VALUE_NODE_SIZE);
        }
    }
    /// Multiplies `cur_exp` by `n/d`.
    ///
    /// Here is a routine that is similar to `times`; but it is invoked only
    /// internally, when `v` is a `fraction` whose magnitude is at most 1,
    /// and when `cur_type>=pair_type`.
    ///
    /// §944
    pub fn frac_mult(&mut self, mut n: i32, mut d: i32) {
        let mut p: i32 = 0;
        let mut old_exp: i32 = 0;
        let mut v: i32 = 0;
        if self.internal[6] > 131072 {
            self.begin_diagnostic();
            self.print_nl(850);
            self.print_scaled(n);
            self.print_char(47);
            self.print_scaled(d);
            self.print(855);
            self.print_exp(MEM_MIN, 0);
            self.print(842);
            self.end_diagnostic(false);
        }
        match self.cur_type {
            TRANSFORM_TYPE | PAIR_TYPE => {
                old_exp = self.tarnished(self.cur_exp);
            }
            INDEPENDENT => {
                old_exp = 1;
            }
            _ => {
                old_exp = MEM_MIN;
            }
        };
        if old_exp != MEM_MIN {
            old_exp = self.cur_exp;
            self.make_exp_copy(old_exp);
        }
        v = self.make_fraction(n, d);
        if self.cur_type == KNOWN {
            self.cur_exp = self.take_fraction(self.cur_exp, v);
        } else if self.cur_type == PAIR_TYPE {
            p = self.value(self.cur_exp);
            self.dep_mult(p, v, false);
            self.dep_mult(p + 2, v, false);
        } else {
            self.dep_mult(MEM_MIN, v, false);
        };
        if old_exp != MEM_MIN {
            self.recycle_value(old_exp);
            self.free_node(old_exp, VALUE_NODE_SIZE);
        }
    }
}
