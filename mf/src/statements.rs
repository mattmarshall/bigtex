//! Statements and declarations.
//!
//! Methods of [`Mf`]:
//!
//! - [`scan_declared_variable`](crate::Mf::scan_declared_variable): Our next goal is to process type declarations.
//! - [`try_eq`](crate::Mf::try_eq): The first argument to `try_eq` is the location of a value node in a capsule that will soon be recycled.
//! - [`make_eq`](crate::Mf::make_eq): And now we get to the nitty-gritty.
//! - [`do_equation`](crate::Mf::do_equation): Equations and assignments are performed by the pair of mutually recursive routines `do_equation` and `do_assignment`.
//! - [`do_assignment`](crate::Mf::do_assignment): And `do_assignment` is similar to `do_equation`:
//! - [`do_type_declaration`](crate::Mf::do_type_declaration): Now we are ready to handle type declarations, assuming that a `type_name` has just been scanned.
//! - [`do_statement`](crate::Mf::do_statement): Governs METAFONT’s activities.
//! - [`main_control`](crate::Mf::main_control): METAFONT’s `main_control` procedure just calls `do_statement` repeatedly until coming to the end of the user’s program.
//!
//! # Statements and commands
//!
//! Part 43 of the book, §989 to §1019.
//!
//! ## §990
//!
//! The only command codes `>max_primary_command` that can be present
//! at the beginning of a statement are [`semicolon`] and higher; these
//! occur when the statement is null.
//!
//! ## §991
//!
//! The help message printed here says that everything is flushed up to
//! a semicolon, but actually the commands [`end_group`] and [`stop`] will
//! also terminate a statement.
//!
//! ## §992
//!
//! If [`do_statement`] ends with `cur_cmd=end_group`, we should have
//! `cur_type=vacuous` unless the statement was simply an expression;
//! in the latter case, [`cur_type`] and [`cur_exp`] should represent that
//! expression.
//!
//! ## §993
//!
//! The most important statements begin with expressions.
//!
//! ## §1012
//!
//! If the subscript isn’t collective, we don’t accept it as part of the
//! declared variable.
//!
//! ## §1013
//!
//! Type declarations are introduced by the following primitive operations.
//!
//! [`cur_exp`]: field@crate::parser::Parser::cur_exp
//! [`cur_type`]: field@crate::parser::Parser::cur_type
//! [`do_statement`]: crate::Mf::do_statement
//! [`end_group`]: crate::symbols::commands::END_GROUP
//! [`semicolon`]: crate::symbols::commands::SEMICOLON
//! [`stop`]: crate::symbols::commands::STOP

use crate::Mf;
use crate::config::MEM_MIN;
use crate::strings::MAX_STR_REF;
use crate::arith::{Fraction, Scaled, round_fraction};
use crate::print::{NO_PRINT, Selector, TERM_ONLY};
use crate::errors::{BATCH_MODE, ERROR_STOP_MODE, Exit, Interaction};
use crate::memory::Pointer;
use crate::memory::tokens::Type;
use crate::symbols::commands::*;
use crate::variables::{COLLECTIVE_SUBSCRIPT, VALUE_NODE_SIZE};
use crate::input::lexer::{FLUSHING, NORMAL};
use crate::input::macros::{END_DEF, VAR_DEF};
use crate::equations::DEP_NODE_SIZE;

pub mod commands;

/// # Statements and declarations
///
/// See [`statements`](crate::statements).
impl Mf {
    /// Our next goal is to process type declarations. For this purpose it’s
    /// convenient to have a procedure that scans a `⟨`declared
    /// variable`⟩` and returns the corresponding token list. After the
    /// following procedure has acted, the token after the declared variable
    /// will have been scanned, so it will appear in [`cur_cmd`], [`cur_mod`],
    /// and [`cur_sym`].
    ///
    /// §1011
    ///
    /// [`cur_cmd`]: field@crate::input::lexer::Scanner::cur_cmd
    /// [`cur_mod`]: field@crate::input::lexer::Scanner::cur_mod
    /// [`cur_sym`]: field@crate::input::lexer::Scanner::cur_sym
    pub fn scan_declared_variable(&mut self) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut x: Pointer = Pointer(0);
        let mut h: Pointer = Pointer(0);
        let mut t: Pointer = Pointer(0);
        let mut l: Pointer = Pointer(0);
        self.get_symbol()?;
        x = self.scanner.cur_sym;
        if self.scanner.cur_cmd != TAG_TOKEN {
            self.clear_symbol(x, false)?;
        }
        h = self.get_avail()?;
        self.memory.set_info(h, x);
        t = h;
        'l30: loop {
            self.get_x_next()?;
            if self.scanner.cur_sym == 0 {
                break 'l30;
            }
            if self.scanner.cur_cmd != TAG_TOKEN {
                if self.scanner.cur_cmd != INTERNAL_QUANTITY {
                    if self.scanner.cur_cmd == LEFT_BRACKET {
                        l = self.scanner.cur_sym;
                        self.get_x_next()?;
                        if self.scanner.cur_cmd != RIGHT_BRACKET {
                            self.back_input()?;
                            self.scanner.cur_sym = l;
                            self.scanner.cur_cmd = LEFT_BRACKET;
                            break 'l30;
                        } else {
                            self.scanner.cur_sym = Pointer(COLLECTIVE_SUBSCRIPT);
                        };
                    } else {
                        break 'l30;
                    };
                }
            }
            let t0 = self.get_avail()?;
            self.memory.set_link(t, t0);
            t = self.memory.link(t);
            self.memory.set_info(t, self.scanner.cur_sym);
        };
        if self.symbols.eq_type(x).0 % OUTER_TAG != TAG_TOKEN.0 {
            self.clear_symbol(x, false)?;
        }
        if self.symbols.equiv(x) == MEM_MIN {
            self.new_root(x)?;
        }
        ret = h;
        Ok(ret)
    }

    /// The first argument to `try_eq` is the location of a value node
    /// in a capsule that will soon be recycled. The second argument is
    /// either a location within a pair or transform node pointed to by
    /// [`cur_exp`], or it is `null` (which means that [`cur_exp`] itself
    /// serves as the second argument). The idea is to leave [`cur_exp`] unchanged,
    /// but to equate the two operands.
    ///
    /// §1006
    ///
    /// [`cur_exp`]: field@crate::parser::Parser::cur_exp
    pub fn try_eq(&mut self, mut l: Pointer, mut r: Pointer) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut t: Type = Type(0);
        let mut q: Pointer = Pointer(0);
        let mut pp: Pointer = Pointer(0);
        let mut tt: Type = Type(0);
        let mut copied: bool = false;
        'l31: {
            t = self.memory.type_(l);
            if t == KNOWN {
                t = Type(DEPENDENT);
                p = self.const_dependency(Scaled(-self.memory.value(l)))?;
                q = p;
            } else if t == INDEPENDENT {
                t = Type(DEPENDENT);
                p = self.single_dependency(l)?;
                self.memory.set_value(p, -self.memory.value(p));
                q = self.equations.dep_final;
            } else {
                p = self.memory.dep_list(l);
                q = p;
                'l30: loop {
                    self.memory.set_value(q, -self.memory.value(q));
                    if self.memory.info(q) == MEM_MIN {
                        break 'l30;
                    }
                    q = self.memory.link(q);
                };
                self.memory.set_link(self.memory.prev_dep(l), self.memory.link(q));
                self.memory.set_prev_dep(self.memory.link(q), self.memory.prev_dep(l));
                self.memory.set_type(l, KNOWN);
            };
            if r == MEM_MIN {
                if self.parser.cur_type == KNOWN {
                    self.memory.set_value(q, self.memory.value(q) + self.parser.cur_exp);
                    break 'l31;
                } else {
                    tt = self.parser.cur_type;
                    if tt == INDEPENDENT {
                        pp = self.single_dependency(Pointer(self.parser.cur_exp))?;
                    } else {
                        pp = self.memory.dep_list(Pointer(self.parser.cur_exp));
                    };
                };
            } else if self.memory.type_(r) == KNOWN {
                self.memory.set_value(q, self.memory.value(q) + self.memory.value(r));
                break 'l31;
            } else {
                tt = self.memory.type_(r);
                if tt == INDEPENDENT {
                    pp = self.single_dependency(r)?;
                } else {
                    pp = self.memory.dep_list(r);
                };
            };
            if tt != INDEPENDENT {
                copied = false;
            } else {
                copied = true;
                tt = Type(DEPENDENT);
            };
            self.equations.watch_coefs = false;
            if t == tt {
                p = self.p_plus_q(p, pp, t.0)?;
            } else if t == PROTO_DEPENDENT {
                p = self.p_plus_fq(p, 65536, pp, PROTO_DEPENDENT, DEPENDENT)?;
            } else {
                q = p;
                while self.memory.info(q) != MEM_MIN {
                    let t0 = round_fraction(Fraction(self.memory.value(q))).0;
                    self.memory.set_value(q, t0);
                    q = self.memory.link(q);
                }
                t = Type(PROTO_DEPENDENT);
                p = self.p_plus_q(p, pp, t.0)?;
            };
            self.equations.watch_coefs = true;
            if copied {
                self.memory.flush_node_list(pp);
            }
        };
        if self.memory.info(p) == MEM_MIN {
            if (self.memory.value(p)).abs() > 64 {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(897);
                self.print(899);
                self.print_scaled(Scaled(self.memory.value(p)));
                self.print_char(41);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = 898;
                self.errors.help_line[0] = 896;
                self.put_get_error()?;
            } else if r == MEM_MIN {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(599);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = 600;
                self.errors.help_line[0] = 601;
                self.put_get_error()?;
            }
            self.memory.free_node(p, DEP_NODE_SIZE);
        } else {
            self.linear_eq(p, t.0)?;
            if r == MEM_MIN {
                if self.parser.cur_type != KNOWN {
                    if self.memory.type_(Pointer(self.parser.cur_exp)) == KNOWN {
                        pp = Pointer(self.parser.cur_exp);
                        self.parser.cur_exp = self
                            .memory
                            .value(Pointer(self.parser.cur_exp));
                        self.parser.cur_type = KNOWN;
                        self.memory.free_node(pp, VALUE_NODE_SIZE);
                    }
                }
            }
        };
        Ok(())
    }

    /// And now we get to the nitty-gritty. The `make_eq` procedure is given
    /// a pointer to a capsule that is to be equated to the current expression.
    ///
    /// §1001
    pub fn make_eq(&mut self, mut lhs: Pointer) -> Result<(), Exit> {
        let mut t: Type = Type(0);
        let mut v: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        'l30: {
            'l20_loop: loop {
                t = self.memory.type_(lhs);
                if t <= PAIR_TYPE {
                    v = self.memory.value(lhs);
                }
                match t {
                    BOOLEAN_TYPE | STRING_TYPE | PEN_TYPE | PATH_TYPE | PICTURE_TYPE => {
                        if self.parser.cur_type.0 == t.0 + UNKNOWN_TAG {
                            self.nonlinear_eq(v, Pointer(self.parser.cur_exp), false)?;
                            self.parser
                                .unstash_cur_exp(
                                    Pointer(self.parser.cur_exp),
                                    &mut self.memory,
                                );
                            break 'l30;
                        } else if self.parser.cur_type == t {
                            'l45: {
                                if self.parser.cur_type <= STRING_TYPE {
                                    if self.parser.cur_type == STRING_TYPE {
                                        if self.strings.str_vs_str(v, self.parser.cur_exp) != 0 {
                                            break 'l45;
                                        }
                                    } else if v != self.parser.cur_exp {
                                        break 'l45;
                                    }
                                    if self.errors.interaction == ERROR_STOP_MODE {}
                                    self.print_nl(261);
                                    self.print(599);
                                    self.errors.help_ptr = 2;
                                    self.errors.help_line[1] = 600;
                                    self.errors.help_line[0] = 601;
                                    self.put_get_error()?;
                                    break 'l30;
                                }
                                if self.errors.interaction == ERROR_STOP_MODE {}
                                self.print_nl(261);
                                self.print(894);
                                self.errors.help_ptr = 2;
                                self.errors.help_line[1] = 895;
                                self.errors.help_line[0] = 896;
                                self.put_get_error()?;
                                break 'l30;
                            };
                            if self.errors.interaction == ERROR_STOP_MODE {}
                            self.print_nl(261);
                            self.print(897);
                            self.errors.help_ptr = 2;
                            self.errors.help_line[1] = 898;
                            self.errors.help_line[0] = 896;
                            self.put_get_error()?;
                            break 'l30;
                        }
                    }
                    UNKNOWN_BOOLEAN
                    | UNKNOWN_STRING
                    | UNKNOWN_PEN
                    | UNKNOWN_PICTURE
                    | UNKNOWN_PATH => {
                        if self.parser.cur_type.0 == t.0 - UNKNOWN_TAG {
                            self.nonlinear_eq(self.parser.cur_exp, lhs, true)?;
                            break 'l30;
                        } else if self.parser.cur_type == t {
                            self.ring_merge(lhs, Pointer(self.parser.cur_exp))?;
                            break 'l30;
                        } else if self.parser.cur_type == PAIR_TYPE {
                            if t == UNKNOWN_PATH {
                                self.pair_to_path()?;
                                continue 'l20_loop;
                            }
                        }
                    }
                    TRANSFORM_TYPE | PAIR_TYPE => {
                        if self.parser.cur_type == t {
                            p = Pointer(
                                v + self.variables.big_node_size[(t.0 - 13) as usize] as i32,
                            );
                            q = Pointer(
                                self.memory.value(Pointer(self.parser.cur_exp))
                                    + self.variables.big_node_size[(t.0 - 13) as usize] as i32,
                            );
                            loop {
                                p -= 2;
                                q -= 2;
                                self.try_eq(p, q)?;
                                if p.0 == v {
                                    break;
                                }
                            };
                            break 'l30;
                        }
                    }
                    KNOWN | Type(DEPENDENT) | Type(PROTO_DEPENDENT) | INDEPENDENT => {
                        if self.parser.cur_type >= KNOWN {
                            self.try_eq(lhs, Pointer(MEM_MIN))?;
                            break 'l30;
                        }
                    }
                    VACUOUS => {}
                    _ => {}
                };
                self.disp_err(lhs, 285)?;
                self.disp_err(Pointer(MEM_MIN), 891)?;
                if self.memory.type_(lhs) <= PAIR_TYPE {
                    self.print_type(self.memory.type_(lhs));
                } else {
                    self.print(341);
                };
                self.print_char(61);
                if self.parser.cur_type <= PAIR_TYPE {
                    self.print_type(self.parser.cur_type);
                } else {
                    self.print(341);
                };
                self.print_char(41);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = 892;
                self.errors.help_line[0] = 893;
                self.put_get_error()?;
                break 'l20_loop;
            };
        };
        if self.arith.arith_error {
            self.clear_arith()?;
        }
        self.recycle_value(lhs)?;
        self.memory.free_node(lhs, VALUE_NODE_SIZE);
        Ok(())
    }

    /// Equations and assignments are performed by the pair of mutually recursive
    /// routines `do_equation` and [`do_assignment`]. These routines are called when
    /// `cur_cmd=equals` and when `cur_cmd=assignment`, respectively; the left-hand
    /// side is in [`cur_type`] and [`cur_exp`], while the right-hand side is yet
    /// to be scanned. After the routines are finished, [`cur_type`] and [`cur_exp`]
    /// will be equal to the right-hand side (which will normally be equal
    /// to the left-hand side).
    ///
    /// §995
    ///
    /// [`cur_exp`]: field@crate::parser::Parser::cur_exp
    /// [`cur_type`]: field@crate::parser::Parser::cur_type
    /// [`do_assignment`]: crate::Mf::do_assignment
    pub fn do_equation(&mut self) -> Result<(), Exit> {
        let mut lhs: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        lhs = self.stash_cur_exp()?;
        self.get_x_next()?;
        self.parser.var_flag = ASSIGNMENT;
        self.scan_expression()?;
        if self.scanner.cur_cmd == EQUALS {
            self.do_equation()?;
        } else if self.scanner.cur_cmd == ASSIGNMENT {
            self.do_assignment()?;
        }
        if self.internals.internal[6] > 131072 {
            self.internals.begin_diagnostic(&mut self.errors, &mut self.printer);
            self.print_nl(850);
            self.print_exp(lhs, 0)?;
            self.print(886);
            self.print_exp(Pointer(MEM_MIN), 0)?;
            self.print(842);
            self.end_diagnostic(false);
        }
        if self.parser.cur_type == UNKNOWN_PATH {
            if self.memory.type_(lhs) == PAIR_TYPE {
                p = self.stash_cur_exp()?;
                self.parser.unstash_cur_exp(lhs, &mut self.memory);
                lhs = p;
            }
        }
        self.make_eq(lhs)?;
        Ok(())
    }

    /// And `do_assignment` is similar to [`do_equation`]:
    ///
    /// §996
    ///
    /// [`do_equation`]: crate::Mf::do_equation
    pub fn do_assignment(&mut self) -> Result<(), Exit> {
        let mut lhs: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        if self.parser.cur_type != TOKEN_LIST {
            self.disp_err(Pointer(MEM_MIN), 883)?;
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = 884;
            self.errors.help_line[0] = 885;
            self.error()?;
            self.do_equation()?;
        } else {
            lhs = Pointer(self.parser.cur_exp);
            self.parser.cur_type = VACUOUS;
            self.get_x_next()?;
            self.parser.var_flag = ASSIGNMENT;
            self.scan_expression()?;
            if self.scanner.cur_cmd == EQUALS {
                self.do_equation()?;
            } else if self.scanner.cur_cmd == ASSIGNMENT {
                self.do_assignment()?;
            }
            if self.internals.internal[6] > 131072 {
                self.internals.begin_diagnostic(&mut self.errors, &mut self.printer);
                self.print_nl(123);
                if self.memory.info(lhs) > 2369 {
                    self.slow_print(
                        self
                            .internals
                            .int_name[((self.memory.info(lhs) - 2369).0 - 1) as usize]
                            as i32,
                    );
                } else {
                    self.show_token_list(lhs.0, MEM_MIN, 1000, 0)?;
                };
                self.print(461);
                self.print_exp(Pointer(MEM_MIN), 0)?;
                self.print_char(125);
                self.end_diagnostic(false);
            }
            if self.memory.info(lhs) > 2369 {
                if self.parser.cur_type == KNOWN {
                    self
                        .internals
                        .internal[((self.memory.info(lhs) - 2369).0 - 1) as usize] = Scaled(
                        self.parser.cur_exp,
                    );
                } else {
                    self.disp_err(Pointer(MEM_MIN), 887)?;
                    self.slow_print(
                        self
                            .internals
                            .int_name[((self.memory.info(lhs) - 2369).0 - 1) as usize]
                            as i32,
                    );
                    self.print(888);
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = 889;
                    self.errors.help_line[0] = 890;
                    self.put_get_error()?;
                };
            } else {
                p = self.find_variable(lhs)?;
                if p != MEM_MIN {
                    q = self.stash_cur_exp()?;
                    self.parser.cur_type = self.memory.und_type(p);
                    self.recycle_value(p)?;
                    self.memory.set_type(p, self.parser.cur_type);
                    self.memory.set_value(p, MEM_MIN);
                    self.make_exp_copy(p)?;
                    p = self.stash_cur_exp()?;
                    self.parser.unstash_cur_exp(q, &mut self.memory);
                    self.make_eq(p)?;
                } else {
                    self.obliterated(lhs)?;
                    self.put_get_error()?;
                };
            };
            self.memory.flush_node_list(lhs);
        };
        Ok(())
    }

    /// Now we are ready to handle type declarations, assuming that a
    /// [`type_name`] has just been scanned.
    ///
    /// §1015
    ///
    /// [`type_name`]: crate::symbols::commands::TYPE_NAME
    pub fn do_type_declaration(&mut self) -> Result<(), Exit> {
        let mut t: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        if self.scanner.cur_mod >= TRANSFORM_TYPE.0 {
            t = self.scanner.cur_mod;
        } else {
            t = self.scanner.cur_mod + UNKNOWN_TAG;
        };
        loop {
            p = self.scan_declared_variable()?;
            self.flush_variable(
                self.symbols.equiv(self.memory.info(p)),
                self.memory.link(p),
                false,
            )?;
            q = self.find_variable(p)?;
            if q != MEM_MIN {
                self.memory.set_type(q, Type(t));
                self.memory.set_value(q, MEM_MIN);
            } else {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(900);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = 901;
                self.errors.help_line[0] = 902;
                self.put_get_error()?;
            };
            self.memory.flush_list(p);
            if self.scanner.cur_cmd < COMMA {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(903);
                self.errors.help_ptr = 5;
                self.errors.help_line[4] = 904;
                self.errors.help_line[3] = 905;
                self.errors.help_line[2] = 906;
                self.errors.help_line[1] = 907;
                self.errors.help_line[0] = 908;
                if self.scanner.cur_cmd == NUMERIC_TOKEN {
                    self.errors.help_line[2] = 909;
                }
                self.put_get_error()?;
                self.scanner.scanner_status = FLUSHING;
                loop {
                    self.get_next()?;
                    if self.scanner.cur_cmd == STRING_TOKEN {
                        if (self.strings.str_ref[self.scanner.cur_mod as usize] as i32)
                            < MAX_STR_REF
                        {
                            if self.strings.str_ref[self.scanner.cur_mod as usize] as i32
                                > 1
                            {
                                self.strings.str_ref[self.scanner.cur_mod as usize] = (self
                                    .strings
                                    .str_ref[self.scanner.cur_mod as usize] as i32 - 1) as u8;
                            } else {
                                self.strings.flush_string(self.scanner.cur_mod);
                            };
                        }
                    }
                    if self.scanner.cur_cmd >= COMMA {
                        break;
                    }
                };
                self.scanner.scanner_status = NORMAL;
            }
            if self.scanner.cur_cmd > COMMA {
                break;
            }
        };
        Ok(())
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
    /// of the statement is fetched using [`get_x_next`].  If it can be the first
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
    ///
    /// [`get_x_next`]: crate::Mf::get_x_next
    pub fn do_statement(&mut self) -> Result<(), Exit> {
        self.parser.cur_type = VACUOUS;
        self.get_x_next()?;
        if self.scanner.cur_cmd > MAX_PRIMARY_COMMAND {
            if self.scanner.cur_cmd < SEMICOLON {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(869);
                self.print_cmd_mod(self.scanner.cur_cmd.0, self.scanner.cur_mod)?;
                self.print_char(39);
                self.errors.help_ptr = 5;
                self.errors.help_line[4] = 870;
                self.errors.help_line[3] = 871;
                self.errors.help_line[2] = 872;
                self.errors.help_line[1] = 873;
                self.errors.help_line[0] = 874;
                self.back_error()?;
                self.get_x_next()?;
            }
        } else if self.scanner.cur_cmd > MAX_STATEMENT_COMMAND {
            self.parser.var_flag = ASSIGNMENT;
            self.scan_expression()?;
            if self.scanner.cur_cmd < END_GROUP {
                if self.scanner.cur_cmd == EQUALS {
                    self.do_equation()?;
                } else if self.scanner.cur_cmd == ASSIGNMENT {
                    self.do_assignment()?;
                } else if self.parser.cur_type == STRING_TYPE {
                    if self.internals.internal[0] > 0 {
                        self.print_nl(285);
                        self.slow_print(self.parser.cur_exp);
                        self.input.term_out.flush();
                    }
                    if self.internals.internal[33] > 0 {
                        if self.files.output_file_name == 0 {
                            self.init_gf()?;
                        }
                        self.gf
                            .gf_string(
                                1062,
                                self.parser.cur_exp,
                                &mut self.files,
                                &mut self.strings,
                            );
                    }
                } else if self.parser.cur_type != VACUOUS {
                    self.disp_err(Pointer(MEM_MIN), 879)?;
                    self.errors.help_ptr = 3;
                    self.errors.help_line[2] = 880;
                    self.errors.help_line[1] = 881;
                    self.errors.help_line[0] = 882;
                    self.put_get_error()?;
                }
                self.flush_cur_exp(Scaled(0))?;
                self.parser.cur_type = VACUOUS;
            }
        } else {
            if self.internals.internal[6] > 0 {
                self.show_cmd_mod(self.scanner.cur_cmd.0, self.scanner.cur_mod)?;
            }
            match self.scanner.cur_cmd {
                TYPE_NAME => {
                    self.do_type_declaration()?;
                }
                MACRO_DEF => {
                    if self.scanner.cur_mod > VAR_DEF {
                        self.make_op_def()?;
                    } else if self.scanner.cur_mod > END_DEF {
                        self.scan_def()?;
                    }
                }
                RANDOM_SEED => {
                    self.do_random_seed()?;
                }
                MODE_COMMAND => {
                    self.printer.print_ln(&mut self.input);
                    self.errors.interaction = Interaction(self.scanner.cur_mod);
                    if self.errors.interaction == BATCH_MODE {
                        self.printer.selector = NO_PRINT;
                    } else {
                        self.printer.selector = TERM_ONLY;
                    };
                    if self.files.log_opened {
                        self.printer.selector = Selector(self.printer.selector.0 + 2);
                    }
                    self.get_x_next()?;
                }
                PROTECTION_COMMAND => {
                    self.do_protection()?;
                }
                DELIMITERS => {
                    self.def_delims()?;
                }
                SAVE_COMMAND => {
                    loop {
                        self.get_symbol()?;
                        self.save_variable(self.scanner.cur_sym)?;
                        self.get_x_next()?;
                        if self.scanner.cur_cmd != COMMA {
                            break;
                        }
                    };
                }
                INTERIM_COMMAND => {
                    self.do_interim()?;
                }
                LET_COMMAND => {
                    self.do_let()?;
                }
                NEW_INTERNAL => {
                    self.do_new_internal()?;
                }
                SHOW_COMMAND => {
                    self.do_show_whatever()?;
                }
                ADD_TO_COMMAND => {
                    self.do_add_to()?;
                }
                SHIP_OUT_COMMAND => {
                    self.do_ship_out()?;
                }
                DISPLAY_COMMAND => {
                    self.do_display()?;
                }
                OPEN_WINDOW => {
                    self.do_open_window()?;
                }
                CULL_COMMAND => {
                    self.do_cull()?;
                }
                EVERY_JOB_COMMAND => {
                    self.get_symbol()?;
                    self.commands.start_sym = self.scanner.cur_sym;
                    self.get_x_next()?;
                }
                MESSAGE_COMMAND => {
                    self.do_message()?;
                }
                TFM_COMMAND => {
                    self.do_tfm_command()?;
                }
                SPECIAL_COMMAND => {
                    self.do_special()?;
                }
                _ => {}
            };
            self.parser.cur_type = VACUOUS;
        };
        if self.scanner.cur_cmd < SEMICOLON {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(875);
            self.errors.help_ptr = 6;
            self.errors.help_line[5] = 876;
            self.errors.help_line[4] = 877;
            self.errors.help_line[3] = 878;
            self.errors.help_line[2] = 872;
            self.errors.help_line[1] = 873;
            self.errors.help_line[0] = 874;
            self.back_error()?;
            self.scanner.scanner_status = FLUSHING;
            loop {
                self.get_next()?;
                if self.scanner.cur_cmd == STRING_TOKEN {
                    if (self.strings.str_ref[self.scanner.cur_mod as usize] as i32)
                        < MAX_STR_REF
                    {
                        if self.strings.str_ref[self.scanner.cur_mod as usize] as i32 > 1
                        {
                            self.strings.str_ref[self.scanner.cur_mod as usize] = (self
                                .strings
                                .str_ref[self.scanner.cur_mod as usize] as i32 - 1) as u8;
                        } else {
                            self.strings.flush_string(self.scanner.cur_mod);
                        };
                    }
                }
                if self.scanner.cur_cmd > COMMA {
                    break;
                }
            };
            self.scanner.scanner_status = NORMAL;
        }
        self.errors.error_count = 0;
        Ok(())
    }

    /// METAFONT’s `main_control` procedure just calls [`do_statement`] repeatedly
    /// until coming to the end of the user’s program.
    /// Each execution of [`do_statement`] concludes with
    /// `cur_cmd=semicolon`, [`end_group`], or [`stop`].
    ///
    /// §1017
    ///
    /// [`do_statement`]: crate::Mf::do_statement
    /// [`end_group`]: crate::symbols::commands::END_GROUP
    /// [`stop`]: crate::symbols::commands::STOP
    pub fn main_control(&mut self) -> Result<(), Exit> {
        loop {
            self.do_statement()?;
            if self.scanner.cur_cmd == END_GROUP {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(910);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = 911;
                self.errors.help_line[0] = 689;
                self.flush_error(Scaled(0))?;
            }
            if self.scanner.cur_cmd == STOP {
                break;
            }
        };
        Ok(())
    }
}
