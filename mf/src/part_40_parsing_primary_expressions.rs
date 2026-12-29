//! Part 40: Parsing primary expressions
//!
//! # §828
//!
//! In rare cases the current expression can become `independent`. There
//! may be many dependency lists pointing to such an independent capsule,
//! so we can’t simply move it into place within a big node. Instead,
//! we copy it, then recycle it.
//!
//! # §831
//!
//! The local variable `group_line` keeps track of the line
//! where a `begingroup` command occurred; this will be useful
//! in an error message if the group doesn’t actually end.
//!
//! # §834
//!
//! Later we’ll come to procedures that perform actual operations like
//! addition, square root, and so on; our purpose now is to do the parsing.
//! But we might as well mention those future procedures now, so that the
//! suspense won’t be too bad:
//!
//! `do_nullary(c)` does primitive operations that have no operands (e.g.,
//! ‘`true`’ or ‘`pencircle`’);
//!
//! `do_unary(c)` applies a primitive operation to the current expression;
//!
//! `do_binary(p,c)` applies a primitive operation to the capsule `p`
//! and the current expression.
//!
//! # §836
//!
//! A numeric token might be a primary by itself, or it might be the
//! numerator of a fraction composed solely of numeric tokens, or it might
//! multiply the primary that follows (provided that the primary doesn’t begin
//! with a plus sign or a minus sign). The code here uses the facts that
//! `max_primary_command=plus_or_minus` and
//! `max_primary_command-1=numeric_token`. If a fraction is found that is less
//! than unity, we try to retain higher precision when we use it in scalar
//! multiplication.
//!
//! # §841
//!
//! If an internal quantity appears all by itself on the left of an
//! assignment, we return a token list of length one, containing the address
//! of the internal quantity plus `hash_end`. (This accords with the conventions
//! of the save stack, as described earlier.)
//!
//! # §842
//!
//! The most difficult part of `scan_primary` has been saved for last, since
//! it was necessary to build up some confidence first. We can now face the task
//! of scanning a variable.
//!
//! As we scan a variable, we build a token list containing the relevant
//! names and subscript values, simultaneously following along in the
//! “collective” structure to see if we are actually dealing with a macro
//! instead of a value.
//!
//! The local variables `pre_head` and `post_head` will point to the beginning
//! of the prefix and suffix lists; `tail` will point to the end of the list
//! that is currently growing.
//!
//! Another local variable, `tt`, contains partial information about the
//! declared type of the variable-so-far. If `tt>=unsuffixed_macro`, the
//! relation `tt=type(q)` will always hold. If `tt=undefined`, the routine
//! doesn’t bother to update its information about type. And if
//! `undefined<tt<unsuffixed_macro`, the precise value of `tt` isn’t critical.
//!
//! # §847
//!
//! The left bracket that we thought was introducing a subscript might have
//! actually been the left bracket in a mediation construction like ‘`x[a,b]`’.
//! So we don’t issue an error message at this point; but we do want to back up
//! so as to avoid any embarrassment about our incorrect assumption.
//!
//! # §850
//!
//! Every time we call `get_x_next`, there’s a chance that the variable we’ve
//! been looking at will disappear. Thus, we cannot safely keep `q` pointing
//! into the variable structure; we need to start searching from the root each time.
//!
//! # §852
//!
//! If the variable does exist, we also need to check
//! for a few other special cases before deciding that a plain old ordinary
//! variable has, indeed, been scanned.
//!
//! # §853
//!
//! The only complication associated with macro calling is that the prefix
//! and “at” parameters must be packaged in an appropriate list of lists.
//!
//! # §854
//!
//! If the “variable” that turned out to be a suffixed macro no longer exists,
//! we don’t care, because we have reserved a pointer (`macro_ref`) to its
//! token list.
//!
//! # §857
//!
//! The most tedious case arises when the user refers to a
//! `pair` or `transform` variable; we must copy several fields,
//! each of which can be `independent`, `dependent`, `proto_dependent`,
//! or `known`.
//!
//! # §859
//!
//! Expressions of the form ‘`a[b,c]`’ are converted into
//! ‘`b+a*(c-b)`’, without checking the types of `b` or `c`,
//! provided that `a` is numeric.
use super::*;
impl Mf {
    /// The `encapsulate` subroutine assumes that `dep_final` is the
    /// tail of dependency list `p`.
    ///
    /// §856
    pub fn encapsulate(&mut self, mut p: i32) {
        self.cur_exp = self.get_node(VALUE_NODE_SIZE);
        self.set_type(self.cur_exp, self.cur_type);
        self.set_name_type(self.cur_exp, CAPSULE);
        self.new_dep(self.cur_exp, p);
    }
    /// The `install` procedure copies a numeric field `q` into field `r` of
    /// a big node that will be part of a capsule.
    ///
    /// §858
    pub fn install(&mut self, mut r: i32, mut q: i32) {
        let mut p: i32 = 0;
        if self.type_(q) == KNOWN {
            self.set_value(r, self.value(q));
            self.set_type(r, KNOWN);
        } else if self.type_(q) == INDEPENDENT {
            p = self.single_dependency(q);
            if p == self.dep_final {
                self.set_type(r, KNOWN);
                self.set_value(r, 0);
                self.free_node(p, DEP_NODE_SIZE);
            } else {
                self.set_type(r, DEPENDENT);
                self.new_dep(r, p);
            };
        } else {
            self.set_type(r, self.type_(q));
            let t0 = r;
            let t1 = self.copy_dep_list(self.dep_list(q));
            self.new_dep(t0, t1);
        };
    }
    /// Our remaining job is simply to make a copy of the value that has been
    /// found. Some cases are harder than others, but complexity arises solely
    /// because of the multiplicity of possible cases.
    ///
    /// §855
    pub fn make_exp_copy(&mut self, mut p: i32) {
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut t: i32 = 0;
        'l20_loop: loop {
            self.cur_type = self.type_(p);
            match self.cur_type {
                VACUOUS | BOOLEAN_TYPE | KNOWN => {
                    self.cur_exp = self.value(p);
                }
                UNKNOWN_BOOLEAN
                | UNKNOWN_STRING
                | UNKNOWN_PEN
                | UNKNOWN_PICTURE
                | UNKNOWN_PATH => {
                    self.cur_exp = self.new_ring_entry(p);
                }
                STRING_TYPE => {
                    self.cur_exp = self.value(p);
                    if (self.str_ref[self.cur_exp as usize] as i32) < MAX_STR_REF {
                        self.str_ref[self.cur_exp as usize] = (self
                            .str_ref[self.cur_exp as usize] as i32 + 1) as u8;
                    }
                }
                PEN_TYPE => {
                    self.cur_exp = self.value(p);
                    self.set_info(self.cur_exp, self.info(self.cur_exp) + 1);
                }
                PICTURE_TYPE => {
                    self.cur_exp = self.copy_edges(self.value(p));
                }
                PATH_TYPE | FUTURE_PEN => {
                    self.cur_exp = self.copy_path(self.value(p));
                }
                TRANSFORM_TYPE | PAIR_TYPE => {
                    if self.value(p) == MEM_MIN {
                        self.init_big_node(p);
                    }
                    t = self.get_node(VALUE_NODE_SIZE);
                    self.set_name_type(t, CAPSULE);
                    self.set_type(t, self.cur_type);
                    self.init_big_node(t);
                    q = self.value(p)
                        + self.big_node_size[(self.cur_type - 13) as usize] as i32;
                    r = self.value(t)
                        + self.big_node_size[(self.cur_type - 13) as usize] as i32;
                    loop {
                        q -= 2;
                        r -= 2;
                        self.install(r, q);
                        if q == self.value(p) {
                            break;
                        }
                    };
                    self.cur_exp = t;
                }
                DEPENDENT | PROTO_DEPENDENT => {
                    let t0 = self.copy_dep_list(self.dep_list(p));
                    self.encapsulate(t0);
                }
                NUMERIC_TYPE => {
                    if self.serial_no > 2147483583 {
                        self.overflow(587, self.serial_no / S_SCALE);
                    }
                    self.set_type(p, INDEPENDENT);
                    self.serial_no += S_SCALE;
                    self.set_value(p, self.serial_no);
                    continue 'l20_loop;
                }
                INDEPENDENT => {
                    q = self.single_dependency(p);
                    if q == self.dep_final {
                        self.cur_type = KNOWN;
                        self.cur_exp = 0;
                        self.free_node(q, DEP_NODE_SIZE);
                    } else {
                        self.cur_type = DEPENDENT;
                        self.encapsulate(q);
                    };
                }
                _ => {
                    self.confusion(800);
                }
            };
            break 'l20_loop;
        };
    }
    /// Errors at the beginning of expressions are flagged by `bad_exp`.
    ///
    /// §824
    pub fn bad_exp(&mut self, mut s: i32) {
        let mut save_flag: i32 = 0;
        if self.interaction == ERROR_STOP_MODE {}
        self.print_nl(261);
        self.print(s);
        self.print(770);
        self.print_cmd_mod(self.cur_cmd, self.cur_mod);
        self.print_char(39);
        self.help_ptr = 4;
        self.help_line[3] = 771;
        self.help_line[2] = 772;
        self.help_line[1] = 773;
        self.help_line[0] = 774;
        self.back_input();
        self.cur_sym = 0;
        self.cur_cmd = NUMERIC_TOKEN;
        self.cur_mod = 0;
        self.ins_error();
        save_flag = self.var_flag;
        self.var_flag = 0;
        self.get_x_next();
        self.var_flag = save_flag;
    }
    /// The `stash_in` subroutine puts the current (numeric) expression into a field
    /// within a “big node.”
    ///
    /// §827
    pub fn stash_in(&mut self, mut p: i32) {
        let mut q: i32 = 0;
        self.set_type(p, self.cur_type);
        if self.cur_type == KNOWN {
            self.set_value(p, self.cur_exp);
        } else {
            if self.cur_type == INDEPENDENT {
                q = self.single_dependency(self.cur_exp);
                if q == self.dep_final {
                    self.set_type(p, KNOWN);
                    self.set_value(p, 0);
                    self.free_node(q, DEP_NODE_SIZE);
                } else {
                    self.set_type(p, DEPENDENT);
                    self.new_dep(p, q);
                };
                self.recycle_value(self.cur_exp);
            } else {
                self.mem[(p + 1) as usize] = self.mem[(self.cur_exp + 1) as usize];
                self.set_link(self.prev_dep(p), p);
            };
            self.free_node(self.cur_exp, VALUE_NODE_SIZE);
        };
        self.cur_type = VACUOUS;
    }
    /// Here’s a routine that puts the current expression back to be read again.
    ///
    /// §848
    pub fn back_expr(&mut self) {
        let mut p: i32 = 0;
        p = self.stash_cur_exp();
        self.set_link(p, MEM_MIN);
        self.begin_token_list(p, BACKED_UP);
    }
    /// Unknown subscripts lead to the following error message.
    ///
    /// §849
    pub fn bad_subscript(&mut self) {
        self.disp_err(MEM_MIN, 786);
        self.help_ptr = 3;
        self.help_line[2] = 787;
        self.help_line[1] = 788;
        self.help_line[0] = 789;
        self.flush_error(0);
    }
    /// How do things stand now? Well, we have scanned an entire variable name,
    /// including possible subscripts and/or attributes; `cur_cmd`, `cur_mod`, and
    /// `cur_sym` represent the token that follows. If `post_head=null`, a
    /// token list for this variable name starts at `link(pre_head)`, with all
    /// subscripts evaluated. But if `post_head<>null`, the variable turned out
    /// to be a suffixed macro; `pre_head` is the head of the prefix list, while
    /// `post_head` is the head of a token list containing both ‘`@!`’ and
    /// the suffix.
    ///
    /// Our immediate problem is to see if this variable still exists. (Variable
    /// structures can change drastically whenever we call `get_x_next`; users
    /// aren’t supposed to do this, but the fact that it is possible means that
    /// we must be cautious.)
    ///
    /// The following procedure prints an error message when a variable
    /// unexpectedly disappears. Its help message isn’t quite right for
    /// our present purposes, but we’ll be able to fix that up.
    ///
    /// §851
    pub fn obliterated(&mut self, mut q: i32) {
        if self.interaction == ERROR_STOP_MODE {}
        self.print_nl(261);
        self.print(790);
        self.show_token_list(q, MEM_MIN, 1000, 0);
        self.print(791);
        self.help_ptr = 5;
        self.help_line[4] = 792;
        self.help_line[3] = 793;
        self.help_line[2] = 794;
        self.help_line[1] = 795;
        self.help_line[0] = 796;
    }
    /// The first parsing routine, `scan_primary`, is also the most complicated one,
    /// since it involves so many different cases. But each case—with one
    /// exception—is fairly simple by itself.
    ///
    /// When `scan_primary` begins, the first token of the primary to be scanned
    /// should already appear in `cur_cmd`, `cur_mod`, and `cur_sym`. The values
    /// of `cur_type` and `cur_exp` should be either dead or dormant, as explained
    /// earlier. If `cur_cmd` is not between `min_primary_command` and
    /// `max_primary_command`, inclusive, a syntax error will be signalled.
    ///
    /// §823
    pub fn scan_primary(&mut self) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut c: i32 = 0;
        let mut my_var_flag: i32 = 0;
        let mut l_delim: i32 = 0;
        let mut r_delim: i32 = 0;
        let mut group_line: i32 = 0;
        let mut num: i32 = 0;
        let mut denom: i32 = 0;
        let mut pre_head: i32 = 0;
        let mut post_head: i32 = 0;
        let mut tail: i32 = 0;
        let mut tt: i32 = 0;
        let mut t: i32 = 0;
        let mut macro_ref: i32 = 0;
        'l30: {
            my_var_flag = self.var_flag;
            self.var_flag = 0;
            'l20_loop: loop {
                if self.arith_error {
                    self.clear_arith();
                }
                if self.interrupt != 0 {
                    if self.ok_to_interrupt {
                        self.back_input();
                        if self.interrupt != 0 {
                            self.pause_for_instructions();
                        }
                        self.get_x_next();
                    }
                }
                match self.cur_cmd {
                    LEFT_DELIMITER => {
                        l_delim = self.cur_sym;
                        r_delim = self.cur_mod;
                        self.get_x_next();
                        self.scan_expression();
                        if self.cur_cmd == COMMA && self.cur_type >= KNOWN {
                            p = self.get_node(VALUE_NODE_SIZE);
                            self.set_type(p, PAIR_TYPE);
                            self.set_name_type(p, CAPSULE);
                            self.init_big_node(p);
                            q = self.value(p);
                            self.stash_in(q);
                            self.get_x_next();
                            self.scan_expression();
                            if self.cur_type < KNOWN {
                                self.disp_err(MEM_MIN, 775);
                                self.help_ptr = 4;
                                self.help_line[3] = 776;
                                self.help_line[2] = 777;
                                self.help_line[1] = 778;
                                self.help_line[0] = 779;
                                self.put_get_flush_error(0);
                            }
                            self.stash_in(q + 2);
                            self.check_delimiter(l_delim, r_delim);
                            self.cur_type = PAIR_TYPE;
                            self.cur_exp = p;
                        } else {
                            self.check_delimiter(l_delim, r_delim);
                        };
                    }
                    BEGIN_GROUP => {
                        group_line = self.line;
                        if self.internal[6] > 0 {
                            self.show_cmd_mod(self.cur_cmd, self.cur_mod);
                        }
                        p = self.get_avail();
                        self.set_info(p, 0);
                        self.set_link(p, self.save_ptr);
                        self.save_ptr = p;
                        loop {
                            self.do_statement();
                            if self.cur_cmd != SEMICOLON {
                                break;
                            }
                        };
                        if self.cur_cmd != END_GROUP {
                            if self.interaction == ERROR_STOP_MODE {}
                            self.print_nl(261);
                            self.print(780);
                            self.print_int(group_line);
                            self.print(781);
                            self.help_ptr = 2;
                            self.help_line[1] = 782;
                            self.help_line[0] = 783;
                            self.back_error();
                            self.cur_cmd = END_GROUP;
                        }
                        self.unsave();
                        if self.internal[6] > 0 {
                            self.show_cmd_mod(self.cur_cmd, self.cur_mod);
                        }
                    }
                    STRING_TOKEN => {
                        self.cur_type = STRING_TYPE;
                        self.cur_exp = self.cur_mod;
                    }
                    NUMERIC_TOKEN => {
                        self.cur_exp = self.cur_mod;
                        self.cur_type = KNOWN;
                        self.get_x_next();
                        if self.cur_cmd != SLASH {
                            num = 0;
                            denom = 0;
                        } else {
                            self.get_x_next();
                            if self.cur_cmd != NUMERIC_TOKEN {
                                self.back_input();
                                self.cur_cmd = SLASH;
                                self.cur_mod = OVER;
                                self.cur_sym = 2361;
                                break 'l30;
                            }
                            num = self.cur_exp;
                            denom = self.cur_mod;
                            if denom == 0 {
                                if self.interaction == ERROR_STOP_MODE {}
                                self.print_nl(261);
                                self.print(784);
                                self.help_ptr = 1;
                                self.help_line[0] = 785;
                                self.error();
                            } else {
                                self.cur_exp = self.make_scaled(num, denom);
                            };
                            if self.arith_error {
                                self.clear_arith();
                            }
                            self.get_x_next();
                        };
                        if self.cur_cmd >= MIN_PRIMARY_COMMAND {
                            if self.cur_cmd < NUMERIC_TOKEN {
                                p = self.stash_cur_exp();
                                self.scan_primary();
                                if (num).abs() >= (denom).abs() || self.cur_type < PAIR_TYPE
                                {
                                    self.do_binary(p, TIMES);
                                } else {
                                    self.frac_mult(num, denom);
                                    self.free_node(p, VALUE_NODE_SIZE);
                                };
                            }
                        }
                        break 'l30;
                    }
                    NULLARY => {
                        self.do_nullary(self.cur_mod);
                    }
                    UNARY | TYPE_NAME | CYCLE | PLUS_OR_MINUS => {
                        c = self.cur_mod;
                        self.get_x_next();
                        self.scan_primary();
                        self.do_unary(c);
                        break 'l30;
                    }
                    PRIMARY_BINARY => {
                        c = self.cur_mod;
                        self.get_x_next();
                        self.scan_expression();
                        if self.cur_cmd != OF_TOKEN {
                            self.missing_err(479);
                            self.print(715);
                            self.print_cmd_mod(PRIMARY_BINARY, c);
                            self.help_ptr = 1;
                            self.help_line[0] = 716;
                            self.back_error();
                        }
                        p = self.stash_cur_exp();
                        self.get_x_next();
                        self.scan_primary();
                        self.do_binary(p, c);
                        break 'l30;
                    }
                    STR_OP => {
                        self.get_x_next();
                        self.scan_suffix();
                        self.old_setting = self.selector;
                        self.selector = NEW_STRING;
                        self.show_token_list(self.cur_exp, MEM_MIN, 100000, 0);
                        self.flush_token_list(self.cur_exp);
                        self.cur_exp = self.make_string();
                        self.selector = self.old_setting;
                        self.cur_type = STRING_TYPE;
                        break 'l30;
                    }
                    INTERNAL_QUANTITY => {
                        q = self.cur_mod;
                        if my_var_flag == ASSIGNMENT {
                            self.get_x_next();
                            if self.cur_cmd == ASSIGNMENT {
                                self.cur_exp = self.get_avail();
                                self.set_info(self.cur_exp, q + 2369);
                                self.cur_type = TOKEN_LIST;
                                break 'l30;
                            }
                            self.back_input();
                        }
                        self.cur_type = KNOWN;
                        self.cur_exp = self.internal[(q - 1) as usize];
                    }
                    CAPSULE_TOKEN => {
                        self.make_exp_copy(self.cur_mod);
                    }
                    TAG_TOKEN => {
                        pre_head = self.avail;
                        if pre_head == MEM_MIN {
                            pre_head = self.get_avail();
                        } else {
                            self.avail = self.link(pre_head);
                            self.set_link(pre_head, MEM_MIN);
                        };
                        tail = pre_head;
                        post_head = MEM_MIN;
                        tt = VACUOUS;
                        'l31: loop {
                            t = self.cur_tok();
                            self.set_link(tail, t);
                            if tt != UNDEFINED {
                                'l32: {
                                    p = self.link(pre_head);
                                    q = self.info(p);
                                    tt = UNDEFINED;
                                    if self.eq_type(q) % OUTER_TAG == TAG_TOKEN {
                                        q = self.equiv(q);
                                        if q == MEM_MIN {
                                            break 'l32;
                                        }
                                        loop {
                                            p = self.link(p);
                                            if p == MEM_MIN {
                                                tt = self.type_(q);
                                                break 'l32;
                                            }
                                            if self.type_(q) != STRUCTURED {
                                                break 'l32;
                                            }
                                            q = self.link(self.attr_head(q));
                                            if p >= self.hi_mem_min {
                                                loop {
                                                    q = self.link(q);
                                                    if self.attr_loc(q) >= self.info(p) {
                                                        break;
                                                    }
                                                };
                                                if self.attr_loc(q) > self.info(p) {
                                                    break 'l32;
                                                }
                                            }
                                        };
                                    }
                                };
                                if tt >= UNSUFFIXED_MACRO {
                                    self.set_link(tail, MEM_MIN);
                                    if tt > UNSUFFIXED_MACRO {
                                        post_head = self.get_avail();
                                        tail = post_head;
                                        self.set_link(tail, t);
                                        tt = UNDEFINED;
                                        macro_ref = self.value(q);
                                        self.set_info(macro_ref, self.info(macro_ref) + 1);
                                    } else {
                                        p = self.get_avail();
                                        self.set_info(pre_head, self.link(pre_head));
                                        self.set_link(pre_head, p);
                                        self.set_info(p, t);
                                        self.macro_call(self.value(q), pre_head, MEM_MIN);
                                        self.get_x_next();
                                        continue 'l20_loop;
                                    };
                                }
                            }
                            self.get_x_next();
                            tail = t;
                            if self.cur_cmd == LEFT_BRACKET {
                                self.get_x_next();
                                self.scan_expression();
                                if self.cur_cmd != RIGHT_BRACKET {
                                    self.back_input();
                                    self.back_expr();
                                    self.cur_cmd = LEFT_BRACKET;
                                    self.cur_mod = 0;
                                    self.cur_sym = 2360;
                                } else {
                                    if self.cur_type != KNOWN {
                                        self.bad_subscript();
                                    }
                                    self.cur_cmd = NUMERIC_TOKEN;
                                    self.cur_mod = self.cur_exp;
                                    self.cur_sym = 0;
                                };
                            }
                            if self.cur_cmd > MAX_SUFFIX_TOKEN {
                                break 'l31;
                            }
                            if self.cur_cmd < MIN_SUFFIX_TOKEN {
                                break 'l31;
                            }
                        };
                        if post_head != MEM_MIN {
                            self.back_input();
                            p = self.get_avail();
                            q = self.link(post_head);
                            self.set_info(pre_head, self.link(pre_head));
                            self.set_link(pre_head, post_head);
                            self.set_info(post_head, q);
                            self.set_link(post_head, p);
                            self.set_info(p, self.link(q));
                            self.set_link(q, MEM_MIN);
                            self.macro_call(macro_ref, pre_head, MEM_MIN);
                            self.set_info(macro_ref, self.info(macro_ref) - 1);
                            self.get_x_next();
                            continue 'l20_loop;
                        }
                        q = self.link(pre_head);
                        self.set_link(pre_head, self.avail);
                        self.avail = pre_head;
                        if self.cur_cmd == my_var_flag {
                            self.cur_type = TOKEN_LIST;
                            self.cur_exp = q;
                            break 'l30;
                        }
                        p = self.find_variable(q);
                        if p != MEM_MIN {
                            self.make_exp_copy(p);
                        } else {
                            self.obliterated(q);
                            self.help_line[2] = 797;
                            self.help_line[1] = 798;
                            self.help_line[0] = 799;
                            self.put_get_flush_error(0);
                        };
                        self.flush_node_list(q);
                        break 'l30;
                    }
                    _ => {
                        self.bad_exp(769);
                        continue 'l20_loop;
                    }
                };
                self.get_x_next();
                break 'l20_loop;
            };
        };
        if self.cur_cmd == LEFT_BRACKET {
            if self.cur_type >= KNOWN {
                p = self.stash_cur_exp();
                self.get_x_next();
                self.scan_expression();
                if self.cur_cmd != COMMA {
                    self.back_input();
                    self.back_expr();
                    self.cur_cmd = LEFT_BRACKET;
                    self.cur_mod = 0;
                    self.cur_sym = 2360;
                    self.unstash_cur_exp(p);
                } else {
                    q = self.stash_cur_exp();
                    self.get_x_next();
                    self.scan_expression();
                    if self.cur_cmd != RIGHT_BRACKET {
                        self.missing_err(93);
                        self.help_ptr = 3;
                        self.help_line[2] = 801;
                        self.help_line[1] = 802;
                        self.help_line[0] = 697;
                        self.back_error();
                    }
                    r = self.stash_cur_exp();
                    self.make_exp_copy(q);
                    self.do_binary(r, MINUS);
                    self.do_binary(p, TIMES);
                    self.do_binary(q, PLUS);
                    self.get_x_next();
                };
            }
        }
    }
    /// Here is a comparatively simple routine that is used to scan the
    /// `suffix` parameters of a macro.
    ///
    /// §860
    pub fn scan_suffix(&mut self) {
        let mut h: i32 = 0;
        let mut t: i32 = 0;
        let mut p: i32 = 0;
        h = self.get_avail();
        t = h;
        'l30: loop {
            if self.cur_cmd == LEFT_BRACKET {
                self.get_x_next();
                self.scan_expression();
                if self.cur_type != KNOWN {
                    self.bad_subscript();
                }
                if self.cur_cmd != RIGHT_BRACKET {
                    self.missing_err(93);
                    self.help_ptr = 3;
                    self.help_line[2] = 803;
                    self.help_line[1] = 802;
                    self.help_line[0] = 697;
                    self.back_error();
                }
                self.cur_cmd = NUMERIC_TOKEN;
                self.cur_mod = self.cur_exp;
            }
            if self.cur_cmd == NUMERIC_TOKEN {
                p = self.new_num_tok(self.cur_mod);
            } else if self.cur_cmd == TAG_TOKEN || self.cur_cmd == INTERNAL_QUANTITY
            {
                p = self.get_avail();
                self.set_info(p, self.cur_sym);
            } else {
                break 'l30;
            };
            self.set_link(t, p);
            t = p;
            self.get_x_next();
        };
        self.cur_exp = self.link(h);
        self.set_link(h, self.avail);
        self.avail = h;
        self.cur_type = TOKEN_LIST;
    }
}
