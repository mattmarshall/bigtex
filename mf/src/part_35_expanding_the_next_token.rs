//! Part 35: Expanding the next token
//!
//! # §706
//!
//! Only a few command codes `<min_command` can possibly be returned by
//! `get_next`; in increasing order, they are
//! `if_test`, `fi_or_else`, `input`, `iteration`, `repeat_loop`,
//! `exit_test`, `relax`, `scan_tokens`, `expand_after`, and `defined_macro`.
//!
//! METAFONT usually gets the next token of input by saying `get_x_next`. This is
//! like `get_next` except that it keeps getting more tokens until
//! finding `cur_cmd>=min_command`. In other words, `get_x_next` expands
//! macros and removes conditionals or iterations or input instructions that
//! might be present.
//!
//! It follows that `get_x_next` might invoke itself recursively. In fact,
//! there is massive recursion, since macro expansion can involve the
//! scanning of arbitrarily complex expressions, which in turn involve
//! macro expansion and conditionals, etc.
//!
//! Therefore it’s necessary to declare a whole bunch of `forward`
//! procedures at this point, and to insert some other procedures
//! that will be invoked by `get_x_next`.
//!
//! # §709
//!
//! The processing of `input` involves the `start_input` subroutine,
//! which will be declared later; the processing of `endinput` is trivial.
//!
//! # §712
//!
//! We’ll discuss the complicated parts of loop operations later. For now
//! it suffices to know that there’s a global variable called `loop_ptr`
//! that will be `null` if no loop is in progress.
//!
//! # §714
//!
//! Here we use the fact that `forever_text` is the only `token_type` that
//! is less than `loop_text`.
//!
//! # §719
//!
//! Now let’s consider the `macro_call` procedure, which is used to start up
//! all user-defined macros. Since the arguments to a macro might be expressions,
//! `macro_call` is recursive.
//!
//! The first parameter to `macro_call` points to the reference count of the
//! token list that defines the macro. The second parameter contains any
//! arguments that have already been parsed (see below).  The third parameter
//! points to the symbolic token that names the macro. If the third parameter
//! is `null`, the macro was defined by `vardef`, so its name can be
//! reconstructed from the prefix and “at” arguments found within the
//! second parameter.
//!
//! What is this second parameter? It’s simply a linked list of one-word items,
//! whose `info` fields point to the arguments. In other words, if `arg_list=null`,
//! no arguments have been scanned yet; otherwise `info(arg_list)` points to
//! the first scanned argument, and `link(arg_list)` points to the list of
//! further arguments (if any).
//!
//! Arguments of type `expr` are so-called capsules, which we will
//! discuss later when we concentrate on expressions; they can be
//! recognized easily because their `link` field is `void`. Arguments of type
//! `suffix` and `text` are token lists without reference counts.
//!
//! # §726
//!
//! At this point, the reader will find it advisable to review the explanation
//! of token list format that was presented earlier, paying special attention to
//! the conventions that apply only at the beginning of a macro’s token list.
//!
//! On the other hand, the reader will have to take the expression-parsing
//! aspects of the following program on faith; we will explain `cur_type`
//! and `cur_exp` later. (Several things in this program depend on each other,
//! and it’s necessary to jump into the circle somewhere.)
//!
//! # §728
//!
//! A `suffix` or `text` parameter will have been scanned as
//! a token list pointed to by `cur_exp`, in which case we will have
//! `cur_type=token_list`.
//!
//! # §736
//!
//! Before we put a new token list on the input stack, it is wise to clean off
//! all token lists that have recently been depleted. Then a user macro that ends
//! with a call to itself will not require unbounded stack space.
use super::*;
impl Mf {
    /// §722
    pub fn print_macro_name(&mut self, mut a: i32, mut n: i32) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        if n != MEM_MIN {
            self.slow_print(self.text(n));
        } else {
            p = self.info(a);
            if p == MEM_MIN {
                self.slow_print(self.text(self.info(self.info(self.link(a)))));
            } else {
                q = p;
                while self.link(q) != MEM_MIN {
                    q = self.link(q);
                }
                self.set_link(q, self.info(self.link(a)));
                self.show_token_list(p, MEM_MIN, 1000, 0);
                self.set_link(q, MEM_MIN);
            };
        };
    }
    /// §723
    pub fn print_arg(&mut self, mut q: i32, mut n: i32, mut b: i32) {
        if self.link(q) == 1 {
            self.print_nl(498);
        } else if b < 2670 && b != TEXT_MACRO {
            self.print_nl(499);
        } else {
            self.print_nl(500);
        };
        self.print_int(n);
        self.print(702);
        if self.link(q) == 1 {
            self.print_exp(q, 1);
        } else {
            self.show_token_list(q, MEM_MIN, 1000, 0);
        };
    }
    /// The parameters to `scan_text_arg` are either a pair of delimiters
    /// or zero; the latter case is for undelimited text arguments, which
    /// end with the first semicolon or `endgroup` or `end` that is not
    /// contained in a group.
    ///
    /// §730
    pub fn scan_text_arg(&mut self, mut l_delim: i32, mut r_delim: i32) {
        let mut balance: i32 = 0;
        let mut p: i32 = 0;
        self.warning_info = l_delim;
        self.scanner_status = ABSORBING;
        p = 29998;
        balance = 1;
        self.set_link(29998, MEM_MIN);
        'l30: loop {
            self.get_next();
            if l_delim == 0 {
                if self.cur_cmd > COMMA {
                    if balance == 1 {
                        break 'l30;
                    } else if self.cur_cmd == END_GROUP {
                        balance -= 1;
                    }
                } else if self.cur_cmd == BEGIN_GROUP {
                    balance += 1;
                }
            } else if self.cur_cmd == RIGHT_DELIMITER {
                if self.cur_mod == l_delim {
                    balance -= 1;
                    if balance == 0 {
                        break 'l30;
                    }
                }
            } else if self.cur_cmd == LEFT_DELIMITER {
                if self.cur_mod == r_delim {
                    balance += 1;
                }
            }
            let t0 = self.cur_tok();
            self.set_link(p, t0);
            p = self.link(p);
        };
        self.cur_exp = self.link(29998);
        self.cur_type = TOKEN_LIST;
        self.scanner_status = NORMAL;
    }
    /// Invokes a user-defined sequence of commands.
    ///
    /// After argument scanning is complete, the arguments are moved to the
    /// `param_stack`. (They can’t be put on that stack any sooner, because
    /// the stack is growing and shrinking in unpredictable ways as more arguments
    /// are being acquired.)  Then the macro body is fed to the scanner; i.e.,
    /// the replacement text of the macro is placed at the top of the METAFONT’s
    /// input stack, so that `get_next` will proceed to read it next.
    ///
    /// §720
    pub fn macro_call(
        &mut self,
        mut def_ref: i32,
        mut arg_list: i32,
        mut macro_name: i32,
    ) {
        let mut r: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut n: i32 = 0;
        let mut l_delim: i32 = 0;
        let mut r_delim: i32 = 0;
        let mut tail: i32 = 0;
        r = self.link(def_ref);
        self.set_info(def_ref, self.info(def_ref) + 1);
        if arg_list == MEM_MIN {
            n = 0;
        } else {
            n = 1;
            tail = arg_list;
            while self.link(tail) != MEM_MIN {
                n += 1;
                tail = self.link(tail);
            }
        };
        if self.internal[8] > 0 {
            self.begin_diagnostic();
            self.print_ln();
            self.print_macro_name(arg_list, macro_name);
            if n == 3 {
                self.print(664);
            }
            self.show_macro(def_ref, MEM_MIN, 100000);
            if arg_list != MEM_MIN {
                n = 0;
                p = arg_list;
                loop {
                    q = self.info(p);
                    self.print_arg(q, n, 0);
                    n += 1;
                    p = self.link(p);
                    if p == MEM_MIN {
                        break;
                    }
                };
            }
            self.end_diagnostic(false);
        }
        self.cur_cmd = 83;
        while self.info(r) >= 2370 {
            'l40: {
                if self.cur_cmd != COMMA {
                    self.get_x_next();
                    if self.cur_cmd != LEFT_DELIMITER {
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(261);
                        self.print(708);
                        self.print_macro_name(arg_list, macro_name);
                        self.help_ptr = 3;
                        self.help_line[2] = 709;
                        self.help_line[1] = 710;
                        self.help_line[0] = 711;
                        if self.info(r) >= 2520 {
                            self.cur_exp = MEM_MIN;
                            self.cur_type = TOKEN_LIST;
                        } else {
                            self.cur_exp = 0;
                            self.cur_type = KNOWN;
                        };
                        self.back_error();
                        self.cur_cmd = RIGHT_DELIMITER;
                        break 'l40;
                    }
                    l_delim = self.cur_sym;
                    r_delim = self.cur_mod;
                }
                if self.info(r) >= 2670 {
                    self.scan_text_arg(l_delim, r_delim);
                } else {
                    self.get_x_next();
                    if self.info(r) >= 2520 {
                        self.scan_suffix();
                    } else {
                        self.scan_expression();
                    };
                };
                if self.cur_cmd != COMMA {
                    if self.cur_cmd != RIGHT_DELIMITER || self.cur_mod != l_delim {
                        if self.info(self.link(r)) >= 2370 {
                            self.missing_err(44);
                            self.help_ptr = 3;
                            self.help_line[2] = 712;
                            self.help_line[1] = 713;
                            self.help_line[0] = 707;
                            self.back_error();
                            self.cur_cmd = COMMA;
                        } else {
                            self.missing_err(self.text(r_delim));
                            self.help_ptr = 2;
                            self.help_line[1] = 714;
                            self.help_line[0] = 707;
                            self.back_error();
                        };
                    }
                }
            };
            p = self.get_avail();
            if self.cur_type == TOKEN_LIST {
                self.set_info(p, self.cur_exp);
            } else {
                let t0 = self.stash_cur_exp();
                self.set_info(p, t0);
            };
            if self.internal[8] > 0 {
                self.begin_diagnostic();
                self.print_arg(self.info(p), n, self.info(r));
                self.end_diagnostic(false);
            }
            if arg_list == MEM_MIN {
                arg_list = p;
            } else {
                self.set_link(tail, p);
            };
            tail = p;
            n += 1;
            r = self.link(r);
        }
        if self.cur_cmd == COMMA {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(703);
            self.print_macro_name(arg_list, macro_name);
            self.print_char(59);
            self.print_nl(704);
            self.slow_print(self.text(r_delim));
            self.print(300);
            self.help_ptr = 3;
            self.help_line[2] = 705;
            self.help_line[1] = 706;
            self.help_line[0] = 707;
            self.error();
        }
        if self.info(r) != GENERAL_MACRO {
            if self.info(r) < TEXT_MACRO {
                self.get_x_next();
                if self.info(r) != SUFFIX_MACRO {
                    if self.cur_cmd == EQUALS || self.cur_cmd == ASSIGNMENT {
                        self.get_x_next();
                    }
                }
            }
            match self.info(r) {
                PRIMARY_MACRO => {
                    self.scan_primary();
                }
                SECONDARY_MACRO => {
                    self.scan_secondary();
                }
                TERTIARY_MACRO => {
                    self.scan_tertiary();
                }
                EXPR_MACRO => {
                    self.scan_expression();
                }
                OF_MACRO => {
                    self.scan_expression();
                    p = self.get_avail();
                    let t1 = self.stash_cur_exp();
                    self.set_info(p, t1);
                    if self.internal[8] > 0 {
                        self.begin_diagnostic();
                        self.print_arg(self.info(p), n, 0);
                        self.end_diagnostic(false);
                    }
                    if arg_list == MEM_MIN {
                        arg_list = p;
                    } else {
                        self.set_link(tail, p);
                    };
                    tail = p;
                    n += 1;
                    if self.cur_cmd != OF_TOKEN {
                        self.missing_err(479);
                        self.print(715);
                        self.print_macro_name(arg_list, macro_name);
                        self.help_ptr = 1;
                        self.help_line[0] = 716;
                        self.back_error();
                    }
                    self.get_x_next();
                    self.scan_primary();
                }
                SUFFIX_MACRO => {
                    if self.cur_cmd != LEFT_DELIMITER {
                        l_delim = MEM_MIN;
                    } else {
                        l_delim = self.cur_sym;
                        r_delim = self.cur_mod;
                        self.get_x_next();
                    };
                    self.scan_suffix();
                    if l_delim != MEM_MIN {
                        if self.cur_cmd != RIGHT_DELIMITER || self.cur_mod != l_delim
                        {
                            self.missing_err(self.text(r_delim));
                            self.help_ptr = 2;
                            self.help_line[1] = 714;
                            self.help_line[0] = 707;
                            self.back_error();
                        }
                        self.get_x_next();
                    }
                }
                TEXT_MACRO => {
                    self.scan_text_arg(0, 0);
                }
                _ => {}
            };
            self.back_input();
            p = self.get_avail();
            if self.cur_type == TOKEN_LIST {
                self.set_info(p, self.cur_exp);
            } else {
                let t2 = self.stash_cur_exp();
                self.set_info(p, t2);
            };
            if self.internal[8] > 0 {
                self.begin_diagnostic();
                self.print_arg(self.info(p), n, self.info(r));
                self.end_diagnostic(false);
            }
            if arg_list == MEM_MIN {
                arg_list = p;
            } else {
                self.set_link(tail, p);
            };
            tail = p;
            n += 1;
        }
        r = self.link(r);
        while self.token_state() && self.loc() == MEM_MIN {
            self.end_token_list();
        }
        if self.param_ptr + n > self.max_param_stack {
            self.max_param_stack = self.param_ptr + n;
            if self.max_param_stack > PARAM_SIZE {
                self.overflow(686, PARAM_SIZE);
            }
        }
        self.begin_token_list(def_ref, MACRO);
        self.set_name(macro_name);
        self.set_loc(r);
        if n > 0 {
            p = arg_list;
            loop {
                self.param_stack[self.param_ptr as usize] = self.info(p) as u16;
                self.param_ptr += 1;
                p = self.link(p);
                if p == MEM_MIN {
                    break;
                }
            };
            self.flush_list(arg_list);
        }
    }
    /// An auxiliary subroutine called `expand` is used by `get_x_next`
    /// when it has to do exotic expansion commands.
    ///
    /// §707
    pub fn expand(&mut self) {
        let mut p: i32 = 0;
        let mut k: i32 = 0;
        let mut j: i32 = 0;
        if self.internal[6] > 65536 {
            if self.cur_cmd != DEFINED_MACRO {
                self.show_cmd_mod(self.cur_cmd, self.cur_mod);
            }
        }
        match self.cur_cmd {
            IF_TEST => {
                self.conditional();
            }
            FI_OR_ELSE => {
                if self.cur_mod > self.if_limit {
                    if self.if_limit == IF_CODE {
                        self.missing_err(58);
                        self.back_input();
                        self.cur_sym = 2362;
                        self.ins_error();
                    } else {
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(261);
                        self.print(723);
                        self.print_cmd_mod(FI_OR_ELSE, self.cur_mod);
                        self.help_ptr = 1;
                        self.help_line[0] = 724;
                        self.error();
                    };
                } else {
                    while self.cur_mod != FI_CODE {
                        self.pass_text();
                    }
                    p = self.cond_ptr;
                    self.if_line = self.if_line_field(p);
                    self.cur_if = self.name_type(p);
                    self.if_limit = self.type_(p);
                    self.cond_ptr = self.link(p);
                    self.free_node(p, IF_NODE_SIZE);
                };
            }
            INPUT => {
                if self.cur_mod > 0 {
                    self.force_eof = true;
                } else {
                    self.start_input();
                };
            }
            ITERATION => {
                if self.cur_mod == END_FOR {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(261);
                    self.print(687);
                    self.help_ptr = 2;
                    self.help_line[1] = 688;
                    self.help_line[0] = 689;
                    self.error();
                } else {
                    self.begin_iteration();
                };
            }
            REPEAT_LOOP => {
                while self.token_state() && self.loc() == MEM_MIN {
                    self.end_token_list();
                }
                if self.loop_ptr == MEM_MIN {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(261);
                    self.print(691);
                    self.help_ptr = 2;
                    self.help_line[1] = 692;
                    self.help_line[0] = 693;
                    self.error();
                } else {
                    self.resume_iteration();
                };
            }
            EXIT_TEST => {
                self.get_boolean();
                if self.internal[6] > 65536 {
                    self.show_cmd_mod(NULLARY, self.cur_exp);
                }
                if self.cur_exp == TRUE_CODE {
                    if self.loop_ptr == MEM_MIN {
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(261);
                        self.print(694);
                        self.help_ptr = 1;
                        self.help_line[0] = 695;
                        if self.cur_cmd == SEMICOLON {
                            self.error();
                        } else {
                            self.back_error();
                        };
                    } else {
                        p = MEM_MIN;
                        loop {
                            if self.file_state() {
                                self.end_file_reading();
                            } else {
                                if self.token_type() <= LOOP_TEXT {
                                    p = self.start();
                                }
                                self.end_token_list();
                            };
                            if p != MEM_MIN {
                                break;
                            }
                        };
                        if p != self.info(self.loop_ptr) {
                            self.fatal_error(698);
                        }
                        self.stop_iteration();
                    };
                } else if self.cur_cmd != SEMICOLON {
                    self.missing_err(59);
                    self.help_ptr = 2;
                    self.help_line[1] = 696;
                    self.help_line[0] = 697;
                    self.back_error();
                }
            }
            RELAX => {}
            EXPAND_AFTER => {
                self.get_next();
                p = self.cur_tok();
                self.get_next();
                if self.cur_cmd < MIN_COMMAND {
                    self.expand();
                } else {
                    self.back_input();
                };
                self.begin_token_list(p, BACKED_UP);
            }
            SCAN_TOKENS => {
                self.get_x_next();
                self.scan_primary();
                if self.cur_type != STRING_TYPE {
                    self.disp_err(MEM_MIN, 699);
                    self.help_ptr = 2;
                    self.help_line[1] = 700;
                    self.help_line[0] = 701;
                    self.put_get_flush_error(0);
                } else {
                    self.back_input();
                    if self.length(self.cur_exp) > 0 {
                        self.begin_file_reading();
                        self.set_name(2);
                        k = self.first + self.length(self.cur_exp);
                        if k >= self.max_buf_stack {
                            if k >= BUF_SIZE {
                                self.max_buf_stack = BUF_SIZE;
                                self.overflow(256, BUF_SIZE);
                            }
                            self.max_buf_stack = k + 1;
                        }
                        j = self.str_start[self.cur_exp as usize] as i32;
                        self.set_limit(k);
                        while self.first < self.limit() {
                            self.buffer[self.first as usize] = self.str_pool[j as usize]
                                as i32 as u8;
                            j += 1;
                            self.first += 1;
                        }
                        self.buffer[self.limit() as usize] = 37;
                        self.first = self.limit() + 1;
                        self.set_loc(self.start());
                        self.flush_cur_exp(0);
                    }
                };
            }
            DEFINED_MACRO => {
                self.macro_call(self.cur_mod, MEM_MIN, self.cur_sym);
            }
            _ => {}
        };
    }
    /// Here finally is `get_x_next`.
    ///
    /// The expression scanning routines to be considered later
    /// communicate via the global quantities `cur_type` and `cur_exp`;
    /// we must be very careful to save and restore these quantities while
    /// macros are being expanded.
    ///
    /// §718
    pub fn get_x_next(&mut self) {
        let mut save_exp: i32 = 0;
        self.get_next();
        if self.cur_cmd < MIN_COMMAND {
            save_exp = self.stash_cur_exp();
            loop {
                if self.cur_cmd == DEFINED_MACRO {
                    self.macro_call(self.cur_mod, MEM_MIN, self.cur_sym);
                } else {
                    self.expand();
                };
                self.get_next();
                if self.cur_cmd >= MIN_COMMAND {
                    break;
                }
            };
            self.unstash_cur_exp(save_exp);
        }
    }
    /// It’s sometimes necessary to put a single argument onto `param_stack`.
    /// The `stack_argument` subroutine does this.
    ///
    /// §737
    pub fn stack_argument(&mut self, mut p: i32) {
        if self.param_ptr == self.max_param_stack {
            self.max_param_stack += 1;
            if self.max_param_stack > PARAM_SIZE {
                self.overflow(686, PARAM_SIZE);
            }
        }
        self.param_stack[self.param_ptr as usize] = p as u16;
        self.param_ptr += 1;
    }
}
