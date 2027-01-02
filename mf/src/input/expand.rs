//! Expanding the next token.
//!
//! Methods of [`Mf`]:
//!
//! - [`print_macro_name`](crate::Mf::print_macro_name)
//! - [`print_arg`](crate::Mf::print_arg)
//! - [`scan_text_arg`](crate::Mf::scan_text_arg): The parameters to `scan_text_arg` are either a pair of delimiters or zero; the latter case is for undelimited text arguments, which end with the first semicolon or `endgroup` or `end` that is not contained in a group.
//! - [`macro_call`](crate::Mf::macro_call): Invokes a user-defined sequence of commands.
//! - [`expand`](crate::Mf::expand): An auxiliary subroutine called `expand` is used by `get_x_next` when it has to do exotic expansion commands.
//! - [`get_x_next`](crate::Mf::get_x_next): Here finally is `get_x_next`.
//!
//! # Expanding the next token
//!
//! Part 35 of the book, §706 to §737.
//!
//! ## §706
//!
//! Only a few command codes `<min_command` can possibly be returned by
//! [`get_next`]; in increasing order, they are
//! [`if_test`], [`fi_or_else`], [`input`], [`iteration`], [`repeat_loop`],
//! [`exit_test`], [`relax`], [`scan_tokens`], [`expand_after`], and [`defined_macro`].
//!
//! METAFONT usually gets the next token of input by saying [`get_x_next`]. This is
//! like [`get_next`] except that it keeps getting more tokens until
//! finding `cur_cmd>=min_command`. In other words, [`get_x_next`] expands
//! macros and removes conditionals or iterations or input instructions that
//! might be present.
//!
//! It follows that [`get_x_next`] might invoke itself recursively. In fact,
//! there is massive recursion, since macro expansion can involve the
//! scanning of arbitrarily complex expressions, which in turn involve
//! macro expansion and conditionals, etc.
//!
//! Therefore it’s necessary to declare a whole bunch of `forward`
//! procedures at this point, and to insert some other procedures
//! that will be invoked by [`get_x_next`].
//!
//! ## §709
//!
//! The processing of [`input`] involves the [`start_input`] subroutine,
//! which will be declared later; the processing of `endinput` is trivial.
//!
//! ## §712
//!
//! We’ll discuss the complicated parts of loop operations later. For now
//! it suffices to know that there’s a global variable called [`loop_ptr`]
//! that will be `null` if no loop is in progress.
//!
//! ## §714
//!
//! Here we use the fact that [`forever_text`] is the only [`token_type`] that
//! is less than [`loop_text`].
//!
//! ## §719
//!
//! Now let’s consider the [`macro_call`] procedure, which is used to start up
//! all user-defined macros. Since the arguments to a macro might be expressions,
//! [`macro_call`] is recursive.
//!
//! The first parameter to [`macro_call`] points to the reference count of the
//! token list that defines the macro. The second parameter contains any
//! arguments that have already been parsed (see below).  The third parameter
//! points to the symbolic token that names the macro. If the third parameter
//! is `null`, the macro was defined by `vardef`, so its name can be
//! reconstructed from the prefix and “at” arguments found within the
//! second parameter.
//!
//! What is this second parameter? It’s simply a linked list of one-word items,
//! whose [`info`] fields point to the arguments. In other words, if `arg_list=null`,
//! no arguments have been scanned yet; otherwise [`info(arg_list)`] points to
//! the first scanned argument, and [`link(arg_list)`] points to the list of
//! further arguments (if any).
//!
//! Arguments of type `expr` are so-called capsules, which we will
//! discuss later when we concentrate on expressions; they can be
//! recognized easily because their [`link`] field is `void`. Arguments of type
//! `suffix` and [`text`] are token lists without reference counts.
//!
//! ## §726
//!
//! At this point, the reader will find it advisable to review the explanation
//! of token list format that was presented earlier, paying special attention to
//! the conventions that apply only at the beginning of a macro’s token list.
//!
//! On the other hand, the reader will have to take the expression-parsing
//! aspects of the following program on faith; we will explain [`cur_type`]
//! and [`cur_exp`] later. (Several things in this program depend on each other,
//! and it’s necessary to jump into the circle somewhere.)
//!
//! ## §728
//!
//! A `suffix` or [`text`] parameter will have been scanned as
//! a token list pointed to by [`cur_exp`], in which case we will have
//! `cur_type=token_list`.
//!
//! ## §736
//!
//! Before we put a new token list on the input stack, it is wise to clean off
//! all token lists that have recently been depleted. Then a user macro that ends
//! with a call to itself will not require unbounded stack space.
//!
//! [`cur_exp`]: field@crate::parser::Parser::cur_exp
//! [`cur_type`]: field@crate::parser::Parser::cur_type
//! [`defined_macro`]: crate::symbols::commands::DEFINED_MACRO
//! [`exit_test`]: crate::symbols::commands::EXIT_TEST
//! [`expand_after`]: crate::symbols::commands::EXPAND_AFTER
//! [`fi_or_else`]: crate::symbols::commands::FI_OR_ELSE
//! [`forever_text`]: crate::input::FOREVER_TEXT
//! [`get_next`]: crate::Mf::get_next
//! [`get_x_next`]: crate::Mf::get_x_next
//! [`if_test`]: crate::symbols::commands::IF_TEST
//! [`info`]: crate::memory::Memory::info
//! [`info(arg_list)`]: crate::memory::Memory::info
//! [`input`]: crate::input::Input
//! [`iteration`]: crate::symbols::commands::ITERATION
//! [`link`]: crate::memory::Memory::link
//! [`link(arg_list)`]: crate::memory::Memory::link
//! [`loop_ptr`]: field@crate::input::loops::Loops::loop_ptr
//! [`loop_text`]: crate::input::LOOP_TEXT
//! [`macro_call`]: crate::Mf::macro_call
//! [`relax`]: crate::symbols::commands::RELAX
//! [`repeat_loop`]: crate::symbols::commands::REPEAT_LOOP
//! [`scan_tokens`]: crate::symbols::commands::SCAN_TOKENS
//! [`start_input`]: crate::Mf::start_input
//! [`text`]: crate::symbols::Symbols::text
//! [`token_type`]: crate::input::Input::token_type

use crate::Mf;
use crate::config::{BUF_SIZE, MEM_MIN, PARAM_SIZE};
use crate::strings::PoolPointer;
use crate::arith::Scaled;
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::Pointer;
use crate::memory::tokens::{
    EXPR_MACRO, GENERAL_MACRO, OF_MACRO, PRIMARY_MACRO, SECONDARY_MACRO, SUFFIX_MACRO,
    TERTIARY_MACRO, TEXT_MACRO,
};
use crate::symbols::commands::*;
use crate::input::{BACKED_UP, Input, LOOP_TEXT, MACRO};
use crate::input::lexer::{ABSORBING, CurCmd, NORMAL};
use crate::input::macros::END_FOR;
use crate::input::conditionals::{FI_CODE, IF_CODE, IF_NODE_SIZE};

impl Input {
    /// It’s sometimes necessary to put a single argument onto [`param_stack`].
    /// The `stack_argument` subroutine does this.
    ///
    /// §737
    ///
    /// [`param_stack`]: field@crate::input::Input::param_stack
    pub fn stack_argument(&mut self, mut p: Pointer) -> Result<(), Exit> {
        if self.param_ptr == self.max_param_stack {
            self.max_param_stack += 1;
            if self.max_param_stack > PARAM_SIZE {
                return Err(Exit::Overflow(686, PARAM_SIZE));
            }
        }
        self.param_stack[self.param_ptr as usize] = p.0 as u16;
        self.param_ptr += 1;
        Ok(())
    }
}

/// # Expanding the next token
///
/// See [`input::expand`](crate::input::expand).
impl Mf {
    /// §722
    pub fn print_macro_name(
        &mut self,
        mut a: Pointer,
        mut n: Pointer,
    ) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        if n != MEM_MIN {
            self.slow_print(self.symbols.text(n));
        } else {
            p = self.memory.info(a);
            if p == MEM_MIN {
                self.slow_print(
                    self
                        .symbols
                        .text(self.memory.info(self.memory.info(self.memory.link(a)))),
                );
            } else {
                q = p;
                while self.memory.link(q) != MEM_MIN {
                    q = self.memory.link(q);
                }
                self.memory.set_link(q, self.memory.info(self.memory.link(a)));
                self.show_token_list(p.0, MEM_MIN, 1000, 0)?;
                self.memory.set_link(q, Pointer(MEM_MIN));
            };
        };
        Ok(())
    }

    /// §723
    pub fn print_arg(
        &mut self,
        mut q: Pointer,
        mut n: i32,
        mut b: Pointer,
    ) -> Result<(), Exit> {
        if self.memory.link(q) == 1 {
            self.print_nl(498);
        } else if b < 2670 && b != TEXT_MACRO {
            self.print_nl(499);
        } else {
            self.print_nl(500);
        };
        self.print_int(n);
        self.print(702);
        if self.memory.link(q) == 1 {
            self.print_exp(q, 1)?;
        } else {
            self.show_token_list(q.0, MEM_MIN, 1000, 0)?;
        };
        Ok(())
    }

    /// The parameters to `scan_text_arg` are either a pair of delimiters
    /// or zero; the latter case is for undelimited text arguments, which
    /// end with the first semicolon or `endgroup` or `end` that is not
    /// contained in a group.
    ///
    /// §730
    pub fn scan_text_arg(
        &mut self,
        mut l_delim: Pointer,
        mut r_delim: Pointer,
    ) -> Result<(), Exit> {
        let mut balance: i32 = 0;
        let mut p: Pointer = Pointer(0);
        self.scanner.warning_info = l_delim.0;
        self.scanner.scanner_status = ABSORBING;
        p = Pointer(29998);
        balance = 1;
        self.memory.set_link(Pointer(29998), Pointer(MEM_MIN));
        'l30: loop {
            self.get_next()?;
            if l_delim == 0 {
                if self.scanner.cur_cmd > COMMA {
                    if balance == 1 {
                        break 'l30;
                    } else if self.scanner.cur_cmd == END_GROUP {
                        balance -= 1;
                    }
                } else if self.scanner.cur_cmd == BEGIN_GROUP {
                    balance += 1;
                }
            } else if self.scanner.cur_cmd == RIGHT_DELIMITER {
                if self.scanner.cur_mod == l_delim.0 {
                    balance -= 1;
                    if balance == 0 {
                        break 'l30;
                    }
                }
            } else if self.scanner.cur_cmd == LEFT_DELIMITER {
                if self.scanner.cur_mod == r_delim.0 {
                    balance += 1;
                }
            }
            let t0 = self.cur_tok()?;
            self.memory.set_link(p, t0);
            p = self.memory.link(p);
        };
        self.parser.cur_exp = self.memory.link(Pointer(29998)).0;
        self.parser.cur_type = TOKEN_LIST;
        self.scanner.scanner_status = NORMAL;
        Ok(())
    }

    /// Invokes a user-defined sequence of commands.
    ///
    /// After argument scanning is complete, the arguments are moved to the
    /// [`param_stack`]. (They can’t be put on that stack any sooner, because
    /// the stack is growing and shrinking in unpredictable ways as more arguments
    /// are being acquired.)  Then the macro body is fed to the scanner; i.e.,
    /// the replacement text of the macro is placed at the top of the METAFONT’s
    /// input stack, so that [`get_next`] will proceed to read it next.
    ///
    /// §720
    ///
    /// [`get_next`]: crate::Mf::get_next
    /// [`param_stack`]: field@crate::input::Input::param_stack
    pub fn macro_call(
        &mut self,
        mut def_ref: Pointer,
        mut arg_list: Pointer,
        mut macro_name: Pointer,
    ) -> Result<(), Exit> {
        let mut r: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut n: i32 = 0;
        let mut l_delim: Pointer = Pointer(0);
        let mut r_delim: Pointer = Pointer(0);
        let mut tail: Pointer = Pointer(0);
        r = self.memory.link(def_ref);
        self.memory.set_info(def_ref, self.memory.info(def_ref) + 1);
        if arg_list == MEM_MIN {
            n = 0;
        } else {
            n = 1;
            tail = arg_list;
            while self.memory.link(tail) != MEM_MIN {
                n += 1;
                tail = self.memory.link(tail);
            }
        };
        if self.internals.internal[8] > 0 {
            self.internals.begin_diagnostic(&mut self.errors, &mut self.printer);
            self.printer.print_ln(&mut self.input);
            self.print_macro_name(arg_list, macro_name)?;
            if n == 3 {
                self.print(664);
            }
            self.show_macro(def_ref, MEM_MIN, 100000)?;
            if arg_list != MEM_MIN {
                n = 0;
                p = arg_list;
                loop {
                    q = self.memory.info(p);
                    self.print_arg(q, n, Pointer(0))?;
                    n += 1;
                    p = self.memory.link(p);
                    if p == MEM_MIN {
                        break;
                    }
                };
            }
            self.end_diagnostic(false);
        }
        self.scanner.cur_cmd = CurCmd(83);
        while self.memory.info(r) >= 2370 {
            'l40: {
                if self.scanner.cur_cmd != COMMA {
                    self.get_x_next()?;
                    if self.scanner.cur_cmd != LEFT_DELIMITER {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.print_nl(261);
                        self.print(708);
                        self.print_macro_name(arg_list, macro_name)?;
                        self.errors.help_ptr = 3;
                        self.errors.help_line[2] = 709;
                        self.errors.help_line[1] = 710;
                        self.errors.help_line[0] = 711;
                        if self.memory.info(r) >= 2520 {
                            self.parser.cur_exp = MEM_MIN;
                            self.parser.cur_type = TOKEN_LIST;
                        } else {
                            self.parser.cur_exp = 0;
                            self.parser.cur_type = KNOWN;
                        };
                        self.back_error()?;
                        self.scanner.cur_cmd = RIGHT_DELIMITER;
                        break 'l40;
                    }
                    l_delim = self.scanner.cur_sym;
                    r_delim = Pointer(self.scanner.cur_mod);
                }
                if self.memory.info(r) >= 2670 {
                    self.scan_text_arg(l_delim, r_delim)?;
                } else {
                    self.get_x_next()?;
                    if self.memory.info(r) >= 2520 {
                        self.scan_suffix()?;
                    } else {
                        self.scan_expression()?;
                    };
                };
                if self.scanner.cur_cmd != COMMA {
                    if self.scanner.cur_cmd != RIGHT_DELIMITER
                        || self.scanner.cur_mod != l_delim.0
                    {
                        if self.memory.info(self.memory.link(r)) >= 2370 {
                            self.missing_err(44);
                            self.errors.help_ptr = 3;
                            self.errors.help_line[2] = 712;
                            self.errors.help_line[1] = 713;
                            self.errors.help_line[0] = 707;
                            self.back_error()?;
                            self.scanner.cur_cmd = COMMA;
                        } else {
                            self.missing_err(self.symbols.text(r_delim));
                            self.errors.help_ptr = 2;
                            self.errors.help_line[1] = 714;
                            self.errors.help_line[0] = 707;
                            self.back_error()?;
                        };
                    }
                }
            };
            p = self.get_avail()?;
            if self.parser.cur_type == TOKEN_LIST {
                self.memory.set_info(p, Pointer(self.parser.cur_exp));
            } else {
                let t0 = self.stash_cur_exp()?;
                self.memory.set_info(p, t0);
            };
            if self.internals.internal[8] > 0 {
                self.internals.begin_diagnostic(&mut self.errors, &mut self.printer);
                self.print_arg(self.memory.info(p), n, self.memory.info(r))?;
                self.end_diagnostic(false);
            }
            if arg_list == MEM_MIN {
                arg_list = p;
            } else {
                self.memory.set_link(tail, p);
            };
            tail = p;
            n += 1;
            r = self.memory.link(r);
        }
        if self.scanner.cur_cmd == COMMA {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(703);
            self.print_macro_name(arg_list, macro_name)?;
            self.print_char(59);
            self.print_nl(704);
            self.slow_print(self.symbols.text(r_delim));
            self.print(300);
            self.errors.help_ptr = 3;
            self.errors.help_line[2] = 705;
            self.errors.help_line[1] = 706;
            self.errors.help_line[0] = 707;
            self.error()?;
        }
        if self.memory.info(r) != GENERAL_MACRO {
            if self.memory.info(r) < TEXT_MACRO {
                self.get_x_next()?;
                if self.memory.info(r) != SUFFIX_MACRO {
                    if self.scanner.cur_cmd == EQUALS
                        || self.scanner.cur_cmd == ASSIGNMENT
                    {
                        self.get_x_next()?;
                    }
                }
            }
            match self.memory.info(r) {
                Pointer(PRIMARY_MACRO) => {
                    self.scan_primary()?;
                }
                Pointer(SECONDARY_MACRO) => {
                    self.scan_secondary()?;
                }
                Pointer(TERTIARY_MACRO) => {
                    self.scan_tertiary()?;
                }
                Pointer(EXPR_MACRO) => {
                    self.scan_expression()?;
                }
                Pointer(OF_MACRO) => {
                    self.scan_expression()?;
                    p = self.get_avail()?;
                    let t1 = self.stash_cur_exp()?;
                    self.memory.set_info(p, t1);
                    if self.internals.internal[8] > 0 {
                        self.internals
                            .begin_diagnostic(&mut self.errors, &mut self.printer);
                        self.print_arg(self.memory.info(p), n, Pointer(0))?;
                        self.end_diagnostic(false);
                    }
                    if arg_list == MEM_MIN {
                        arg_list = p;
                    } else {
                        self.memory.set_link(tail, p);
                    };
                    tail = p;
                    n += 1;
                    if self.scanner.cur_cmd != OF_TOKEN {
                        self.missing_err(479);
                        self.print(715);
                        self.print_macro_name(arg_list, macro_name)?;
                        self.errors.help_ptr = 1;
                        self.errors.help_line[0] = 716;
                        self.back_error()?;
                    }
                    self.get_x_next()?;
                    self.scan_primary()?;
                }
                Pointer(SUFFIX_MACRO) => {
                    if self.scanner.cur_cmd != LEFT_DELIMITER {
                        l_delim = Pointer(MEM_MIN);
                    } else {
                        l_delim = self.scanner.cur_sym;
                        r_delim = Pointer(self.scanner.cur_mod);
                        self.get_x_next()?;
                    };
                    self.scan_suffix()?;
                    if l_delim != MEM_MIN {
                        if self.scanner.cur_cmd != RIGHT_DELIMITER
                            || self.scanner.cur_mod != l_delim.0
                        {
                            self.missing_err(self.symbols.text(r_delim));
                            self.errors.help_ptr = 2;
                            self.errors.help_line[1] = 714;
                            self.errors.help_line[0] = 707;
                            self.back_error()?;
                        }
                        self.get_x_next()?;
                    }
                }
                Pointer(TEXT_MACRO) => {
                    self.scan_text_arg(Pointer(0), Pointer(0))?;
                }
                _ => {}
            };
            self.back_input()?;
            p = self.get_avail()?;
            if self.parser.cur_type == TOKEN_LIST {
                self.memory.set_info(p, Pointer(self.parser.cur_exp));
            } else {
                let t2 = self.stash_cur_exp()?;
                self.memory.set_info(p, t2);
            };
            if self.internals.internal[8] > 0 {
                self.internals.begin_diagnostic(&mut self.errors, &mut self.printer);
                self.print_arg(self.memory.info(p), n, self.memory.info(r))?;
                self.end_diagnostic(false);
            }
            if arg_list == MEM_MIN {
                arg_list = p;
            } else {
                self.memory.set_link(tail, p);
            };
            tail = p;
            n += 1;
        }
        r = self.memory.link(r);
        while self.input.token_state() && self.input.loc() == MEM_MIN {
            self.end_token_list()?;
        }
        if self.input.param_ptr + n > self.input.max_param_stack {
            self.input.max_param_stack = self.input.param_ptr + n;
            if self.input.max_param_stack > PARAM_SIZE {
                return Err(Exit::Overflow(686, PARAM_SIZE));
            }
        }
        self.input.begin_token_list(def_ref, MACRO)?;
        self.input.set_name(macro_name.0);
        self.input.set_loc(r.0);
        if n > 0 {
            p = arg_list;
            loop {
                self.input.param_stack[self.input.param_ptr as usize] = self
                    .memory
                    .info(p)
                    .0 as u16;
                self.input.param_ptr += 1;
                p = self.memory.link(p);
                if p == MEM_MIN {
                    break;
                }
            };
            self.memory.flush_list(arg_list);
        }
        Ok(())
    }

    /// An auxiliary subroutine called `expand` is used by [`get_x_next`]
    /// when it has to do exotic expansion commands.
    ///
    /// §707
    ///
    /// [`get_x_next`]: crate::Mf::get_x_next
    pub fn expand(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut k: i32 = 0;
        let mut j: PoolPointer = PoolPointer(0);
        if self.internals.internal[6] > 65536 {
            if self.scanner.cur_cmd != DEFINED_MACRO {
                self.show_cmd_mod(self.scanner.cur_cmd.0, self.scanner.cur_mod)?;
            }
        }
        match self.scanner.cur_cmd {
            IF_TEST => {
                self.conditional()?;
            }
            FI_OR_ELSE => {
                if self.scanner.cur_mod > self.conditionals.if_limit {
                    if self.conditionals.if_limit == IF_CODE {
                        self.missing_err(58);
                        self.back_input()?;
                        self.scanner.cur_sym = Pointer(2362);
                        self.ins_error()?;
                    } else {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.print_nl(261);
                        self.print(723);
                        self.print_cmd_mod(FI_OR_ELSE.0, self.scanner.cur_mod)?;
                        self.errors.help_ptr = 1;
                        self.errors.help_line[0] = 724;
                        self.error()?;
                    };
                } else {
                    while self.scanner.cur_mod != FI_CODE {
                        self.pass_text()?;
                    }
                    p = self.conditionals.cond_ptr;
                    self.conditionals.if_line = self.memory.if_line_field(p);
                    self.conditionals.cur_if = self.memory.name_type(p);
                    self.conditionals.if_limit = self.memory.type_(p).0;
                    self.conditionals.cond_ptr = self.memory.link(p);
                    self.memory.free_node(p, IF_NODE_SIZE);
                };
            }
            INPUT => {
                if self.scanner.cur_mod > 0 {
                    self.scanner.force_eof = true;
                } else {
                    self.start_input()?;
                };
            }
            ITERATION => {
                if self.scanner.cur_mod == END_FOR {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.print_nl(261);
                    self.print(687);
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = 688;
                    self.errors.help_line[0] = 689;
                    self.error()?;
                } else {
                    self.begin_iteration()?;
                };
            }
            CurCmd(REPEAT_LOOP) => {
                while self.input.token_state() && self.input.loc() == MEM_MIN {
                    self.end_token_list()?;
                }
                if self.loops.loop_ptr == MEM_MIN {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.print_nl(261);
                    self.print(691);
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = 692;
                    self.errors.help_line[0] = 693;
                    self.error()?;
                } else {
                    self.resume_iteration()?;
                };
            }
            EXIT_TEST => {
                self.get_boolean()?;
                if self.internals.internal[6] > 65536 {
                    self.show_cmd_mod(NULLARY.0, self.parser.cur_exp)?;
                }
                if self.parser.cur_exp == TRUE_CODE {
                    if self.loops.loop_ptr == MEM_MIN {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.print_nl(261);
                        self.print(694);
                        self.errors.help_ptr = 1;
                        self.errors.help_line[0] = 695;
                        if self.scanner.cur_cmd == SEMICOLON {
                            self.error()?;
                        } else {
                            self.back_error()?;
                        };
                    } else {
                        p = Pointer(MEM_MIN);
                        loop {
                            if self.input.file_state() {
                                self.input.end_file_reading()?;
                            } else {
                                if self.input.token_type() <= LOOP_TEXT {
                                    p = Pointer(self.input.start());
                                }
                                self.end_token_list()?;
                            };
                            if p != MEM_MIN {
                                break;
                            }
                        };
                        if p != self.memory.info(self.loops.loop_ptr) {
                            return Err(Exit::FatalError(698));
                        }
                        self.stop_iteration()?;
                    };
                } else if self.scanner.cur_cmd != SEMICOLON {
                    self.missing_err(59);
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = 696;
                    self.errors.help_line[0] = 697;
                    self.back_error()?;
                }
            }
            RELAX => {}
            EXPAND_AFTER => {
                self.get_next()?;
                p = self.cur_tok()?;
                self.get_next()?;
                if self.scanner.cur_cmd < MIN_COMMAND {
                    self.expand()?;
                } else {
                    self.back_input()?;
                };
                self.input.begin_token_list(p, BACKED_UP)?;
            }
            SCAN_TOKENS => {
                self.get_x_next()?;
                self.scan_primary()?;
                if self.parser.cur_type != STRING_TYPE {
                    self.disp_err(Pointer(MEM_MIN), 699)?;
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = 700;
                    self.errors.help_line[0] = 701;
                    self.put_get_flush_error(Scaled(0))?;
                } else {
                    self.back_input()?;
                    if self.strings.length(self.parser.cur_exp) > 0 {
                        self.input.begin_file_reading()?;
                        self.input.set_name(2);
                        k = self.input.first + self.strings.length(self.parser.cur_exp);
                        if k >= self.input.max_buf_stack {
                            if k >= BUF_SIZE {
                                self.input.max_buf_stack = BUF_SIZE;
                                return Err(Exit::Overflow(256, BUF_SIZE));
                            }
                            self.input.max_buf_stack = k + 1;
                        }
                        j = PoolPointer(
                            self.strings.str_start[self.parser.cur_exp as usize] as i32,
                        );
                        self.input.set_limit(k);
                        while self.input.first < self.input.limit() {
                            self.input.buffer[self.input.first as usize] = self
                                .strings
                                .str_pool[j.index()] as i32 as u8;
                            j += 1;
                            self.input.first += 1;
                        }
                        self.input.buffer[self.input.limit() as usize] = 37;
                        self.input.first = self.input.limit() + 1;
                        self.input.set_loc(self.input.start());
                        self.flush_cur_exp(Scaled(0))?;
                    }
                };
            }
            DEFINED_MACRO => {
                self.macro_call(
                    Pointer(self.scanner.cur_mod),
                    Pointer(MEM_MIN),
                    self.scanner.cur_sym,
                )?;
            }
            _ => {}
        };
        Ok(())
    }

    /// Here finally is `get_x_next`.
    ///
    /// The expression scanning routines to be considered later
    /// communicate via the global quantities [`cur_type`] and [`cur_exp`];
    /// we must be very careful to save and restore these quantities while
    /// macros are being expanded.
    ///
    /// §718
    ///
    /// [`cur_exp`]: field@crate::parser::Parser::cur_exp
    /// [`cur_type`]: field@crate::parser::Parser::cur_type
    pub fn get_x_next(&mut self) -> Result<(), Exit> {
        let mut save_exp: Pointer = Pointer(0);
        self.get_next()?;
        if self.scanner.cur_cmd < MIN_COMMAND {
            save_exp = self.stash_cur_exp()?;
            loop {
                if self.scanner.cur_cmd == DEFINED_MACRO {
                    self.macro_call(
                        Pointer(self.scanner.cur_mod),
                        Pointer(MEM_MIN),
                        self.scanner.cur_sym,
                    )?;
                } else {
                    self.expand()?;
                };
                self.get_next()?;
                if self.scanner.cur_cmd >= MIN_COMMAND {
                    break;
                }
            };
            self.parser.unstash_cur_exp(save_exp, &mut self.memory);
        }
        Ok(())
    }
}
