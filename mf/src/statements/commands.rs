//! Commands.
//!
//! Methods of [`Mf`]:
//!
//! - [`check_delimiter`](crate::Mf::check_delimiter): Here is a procedure that is called when METAFONT has reached a point where some right delimiter is mandatory.
//! - [`do_random_seed`](crate::Mf::do_random_seed)
//! - [`do_protection`](crate::Mf::do_protection)
//! - [`def_delims`](crate::Mf::def_delims)
//! - [`do_interim`](crate::Mf::do_interim)
//! - [`do_let`](crate::Mf::do_let): ~~~text The following procedure is careful not to undefine the left-hand symbol too soon, lest commands like `{\tt let x=x}' have a surprising effect. ~~~
//! - [`do_new_internal`](crate::Mf::do_new_internal)
//! - [`do_show`](crate::Mf::do_show): The value of `cur_mod` controls the `verbosity` in the `print_exp` routine.
//! - [`disp_token`](crate::Mf::disp_token)
//! - [`do_show_token`](crate::Mf::do_show_token)
//! - [`do_show_stats`](crate::Mf::do_show_stats)
//! - [`disp_var`](crate::Mf::disp_var): Here’s a recursive procedure that gives an abbreviated account of a variable, for use by `do_show_var`.
//! - [`do_show_var`](crate::Mf::do_show_var)
//! - [`do_show_dependencies`](crate::Mf::do_show_dependencies)
//! - [`do_show_whatever`](crate::Mf::do_show_whatever): Finally we are ready for the procedure that governs all of the show commands.
//! - [`scan_with`](crate::Mf::scan_with)
//! - [`find_edges_var`](crate::Mf::find_edges_var): One of the things we need to do when we’ve parsed an `addto` or similar command is set `cur_edges` to the header of a supposed `picture` variable, given a token list for that variable.
//! - [`do_add_to`](crate::Mf::do_add_to)
//! - [`do_ship_out`](crate::Mf::do_ship_out)
//! - [`do_display`](crate::Mf::do_display)
//! - [`get_pair`](crate::Mf::get_pair): The only thing difficult about ‘`openwindow`’ is that the syntax allows the user to go astray in many ways.
//! - [`do_open_window`](crate::Mf::do_open_window)
//! - [`do_cull`](crate::Mf::do_cull)
//! - [`do_message`](crate::Mf::do_message)
//!
//! # Commands
//!
//! Part 44 of the book, §1020 to §1086.
//!
//! ## §1020
//!
//! Let’s turn now to statements that are classified as “commands” because
//! of their imperative nature. We’ll begin with simple ones, so that it
//! will be clear how to hook command processing into the [`do_statement`] routine;
//! then we’ll tackle the tougher commands.
//!
//! Here’s one of the simplest:
//!
//! ## §1023
//!
//! And here’s another simple one (somewhat different in flavor):
//!
//! ## §1026
//!
//! The ‘`inner`’ and ‘`outer`’ commands are only slightly harder.
//!
//! ## §1030
//!
//! METAFONT never defines the tokens ‘`(`’ and ‘`)`’ to be primitives, but
//! plain METAFONT begins with the declaration ‘[`delimiters`] `()`’. Such a
//! declaration assigns the command code [`left_delimiter`] to ‘`(`’ and
//! [`right_delimiter`] to ‘`)`’; the [`equiv`] of each delimiter is the
//! hash address of its mate.
//!
//! ## §1033
//!
//! The next four commands save or change the values associated with tokens.
//!
//! ## §1037
//!
//! The various ‘`show`’ commands are distinguished by modifier fields
//! in the usual way.
//!
//! ## §1043
//!
//! The following cases of [`print_cmd_mod`] might arise in connection
//! with [`disp_token`], although they don’t necessarily correspond to
//! primitive tokens.
//!
//! ## §1052
//!
//! The ‘`addto`’ command needs the following additional primitives:
//!
//! ## §1063
//!
//! We could say ‘`add_pen_ref(cur_pen)`; [`flush_cur_exp(0)`]’ after changing
//! [`cur_pen`] here.  But that would have no effect, because the current expression
//! will not be flushed. Thus we save a bit of code (at the risk of being too
//! tricky).
//!
//! ## §1076
//!
//! The `everyjob` command simply assigns a nonzero value to the global variable
//! [`start_sym`].
//!
//! ## §1079
//!
//! Finally, we have only the “message” commands remaining.
//!
//! ## §1083
//!
//! The global variable [`err_help`] is zero when the user has most recently
//! given an empty help string, or if none has ever been given.
//!
//! ## §1084
//!
//! If `errmessage` occurs often in [`scroll_mode`], without user-defined
//! `errhelp`, we don’t want to give a long help message each time. So we
//! give a verbose explanation only once.
//!
//! [`cur_pen`]: field@crate::paths::octants::Octants::cur_pen
//! [`delimiters`]: crate::symbols::commands::DELIMITERS
//! [`disp_token`]: crate::Mf::disp_token
//! [`do_statement`]: crate::Mf::do_statement
//! [`equiv`]: crate::symbols::Symbols::equiv
//! [`err_help`]: field@crate::errors::ErrorState::err_help
//! [`flush_cur_exp(0)`]: crate::Mf::flush_cur_exp
//! [`left_delimiter`]: crate::symbols::commands::LEFT_DELIMITER
//! [`print_cmd_mod`]: crate::Mf::print_cmd_mod
//! [`right_delimiter`]: crate::symbols::commands::RIGHT_DELIMITER
//! [`scroll_mode`]: crate::errors::SCROLL_MODE
//! [`start_sym`]: field@crate::statements::commands::Commands::start_sym

use crate::Mf;
use crate::config::{MAX_INTERNAL, MAX_PRINT_LINE, MAX_STRINGS, MEM_MIN, POOL_SIZE};
use crate::strings::MAX_STR_REF;
use crate::arith::{Scaled, floor_unscaled, round_unscaled};
use crate::print::LOG_ONLY;
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::Pointer;
use crate::memory::tokens::Type;
use crate::symbols::commands::*;
use crate::input::lexer::CurCmd;
use crate::paths::{ENDPOINT, EXPLICIT, KNOT_NODE_SIZE};
use crate::paths::octants::{ALSO_CODE, DOUBLE_PATH_CODE};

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

/// Commands.
pub struct Commands {
    /// A symbolic token to insert at beginning of job.
    ///
    /// §1077
    pub start_sym: Pointer,
    /// Has the long `errmessage` help been used?
    ///
    /// §1084
    pub long_help_seen: bool,
}

impl Default for Commands {
    fn default() -> Self {
        Commands {
            start_sym: Pointer(0),
            long_help_seen: false,
        }
    }
}

/// # Commands
///
/// See [`statements::commands`](crate::statements::commands).
impl Mf {
    /// Here is a procedure that is called when METAFONT has reached a point
    /// where some right delimiter is mandatory.
    ///
    /// §1032
    pub fn check_delimiter(
        &mut self,
        mut l_delim: Pointer,
        mut r_delim: Pointer,
    ) -> Result<(), Exit> {
        if self.scanner.cur_cmd == RIGHT_DELIMITER {
            if self.scanner.cur_mod == l_delim.0 {
                return Ok(());
            }
        }
        if self.scanner.cur_sym != r_delim {
            self.missing_err(self.symbols.text(r_delim));
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = 922;
            self.errors.help_line[0] = 923;
            self.back_error()?;
        } else {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(924);
            self.slow_print(self.symbols.text(r_delim));
            self.print(925);
            self.errors.help_ptr = 3;
            self.errors.help_line[2] = 926;
            self.errors.help_line[1] = 927;
            self.errors.help_line[0] = 928;
            self.error()?;
        };
        Ok(())
    }

    /// §1021
    pub fn do_random_seed(&mut self) -> Result<(), Exit> {
        self.get_x_next()?;
        if self.scanner.cur_cmd != ASSIGNMENT {
            self.missing_err(461);
            self.errors.help_ptr = 1;
            self.errors.help_line[0] = 914;
            self.back_error()?;
        }
        self.get_x_next()?;
        self.scan_expression()?;
        if self.parser.cur_type != KNOWN {
            self.disp_err(Pointer(MEM_MIN), 915)?;
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = 916;
            self.errors.help_line[0] = 917;
            self.put_get_flush_error(Scaled(0))?;
        } else {
            self.functions.init_randoms(Scaled(self.parser.cur_exp));
            if self.printer.selector >= LOG_ONLY {
                self.internals.old_setting = self.printer.selector;
                self.printer.selector = LOG_ONLY;
                self.print_nl(918);
                self.print_scaled(Scaled(self.parser.cur_exp));
                self.print_char(125);
                self.print_nl(285);
                self.printer.selector = self.internals.old_setting;
            }
        };
        Ok(())
    }

    /// §1029
    pub fn do_protection(&mut self) -> Result<(), Exit> {
        let mut m: i32 = 0;
        let mut t: i32 = 0;
        m = self.scanner.cur_mod;
        loop {
            self.get_symbol()?;
            t = self.symbols.eq_type(self.scanner.cur_sym).0;
            if m == 0 {
                if t >= OUTER_TAG {
                    self.symbols
                        .set_eq_type(self.scanner.cur_sym, CurCmd(t - OUTER_TAG));
                }
            } else if t < OUTER_TAG {
                self.symbols.set_eq_type(self.scanner.cur_sym, CurCmd(t + OUTER_TAG));
            }
            self.get_x_next()?;
            if self.scanner.cur_cmd != COMMA {
                break;
            }
        };
        Ok(())
    }

    /// §1031
    pub fn def_delims(&mut self) -> Result<(), Exit> {
        let mut l_delim: Pointer = Pointer(0);
        let mut r_delim: Pointer = Pointer(0);
        self.get_clear_symbol()?;
        l_delim = self.scanner.cur_sym;
        self.get_clear_symbol()?;
        r_delim = self.scanner.cur_sym;
        self.symbols.set_eq_type(l_delim, LEFT_DELIMITER);
        self.symbols.set_equiv(l_delim, r_delim);
        self.symbols.set_eq_type(r_delim, RIGHT_DELIMITER);
        self.symbols.set_equiv(r_delim, l_delim);
        self.get_x_next()?;
        Ok(())
    }

    /// §1034
    pub fn do_interim(&mut self) -> Result<(), Exit> {
        self.get_x_next()?;
        if self.scanner.cur_cmd != INTERNAL_QUANTITY {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(924);
            if self.scanner.cur_sym == 0 {
                self.print(929);
            } else {
                self.slow_print(self.symbols.text(self.scanner.cur_sym));
            };
            self.print(930);
            self.errors.help_ptr = 1;
            self.errors.help_line[0] = 931;
            self.back_error()?;
        } else {
            self.save_internal(self.scanner.cur_mod)?;
            self.back_input()?;
        };
        self.do_statement()?;
        Ok(())
    }

    /// ~~~text
    /// The following procedure is careful not to undefine the left-hand symbol
    /// too soon, lest commands like `{\tt let x=x}' have a surprising effect.
    /// ~~~
    ///
    /// §1035
    pub fn do_let(&mut self) -> Result<(), Exit> {
        let mut l: Pointer = Pointer(0);
        self.get_symbol()?;
        l = self.scanner.cur_sym;
        self.get_x_next()?;
        if self.scanner.cur_cmd != EQUALS {
            if self.scanner.cur_cmd != ASSIGNMENT {
                self.missing_err(61);
                self.errors.help_ptr = 3;
                self.errors.help_line[2] = 932;
                self.errors.help_line[1] = 672;
                self.errors.help_line[0] = 933;
                self.back_error()?;
            }
        }
        self.get_symbol()?;
        match self.scanner.cur_cmd {
            DEFINED_MACRO
            | CurCmd(SECONDARY_PRIMARY_MACRO)
            | CurCmd(TERTIARY_SECONDARY_MACRO)
            | CurCmd(EXPRESSION_TERTIARY_MACRO) => {
                self.memory
                    .set_info(
                        Pointer(self.scanner.cur_mod),
                        self.memory.info(Pointer(self.scanner.cur_mod)) + 1,
                    );
            }
            _ => {}
        };
        self.clear_symbol(l, false)?;
        self.symbols.set_eq_type(l, self.scanner.cur_cmd);
        if self.scanner.cur_cmd == TAG_TOKEN {
            self.symbols.set_equiv(l, Pointer(MEM_MIN));
        } else {
            self.symbols.set_equiv(l, Pointer(self.scanner.cur_mod));
        };
        self.get_x_next()?;
        Ok(())
    }

    /// §1036
    pub fn do_new_internal(&mut self) -> Result<(), Exit> {
        loop {
            if self.internals.int_ptr == MAX_INTERNAL {
                return Err(Exit::Overflow(934, MAX_INTERNAL));
            }
            self.get_clear_symbol()?;
            self.internals.int_ptr += 1;
            self.symbols.set_eq_type(self.scanner.cur_sym, INTERNAL_QUANTITY);
            self.symbols
                .set_equiv(self.scanner.cur_sym, Pointer(self.internals.int_ptr));
            self.internals.int_name[(self.internals.int_ptr - 1) as usize] = self
                .symbols
                .text(self.scanner.cur_sym) as u16;
            self.internals.internal[(self.internals.int_ptr - 1) as usize] = Scaled(0);
            self.get_x_next()?;
            if self.scanner.cur_cmd != COMMA {
                break;
            }
        };
        Ok(())
    }

    /// The value of [`cur_mod`] controls the `verbosity` in the [`print_exp`] routine:
    /// If it’s [`show_code`], complicated structures are abbreviated, otherwise
    /// they aren’t.
    ///
    /// §1040
    ///
    /// [`cur_mod`]: field@crate::input::lexer::Scanner::cur_mod
    /// [`print_exp`]: crate::Mf::print_exp
    /// [`show_code`]: crate::statements::commands::SHOW_CODE
    pub fn do_show(&mut self) -> Result<(), Exit> {
        loop {
            self.get_x_next()?;
            self.scan_expression()?;
            self.print_nl(765);
            self.print_exp(Pointer(MEM_MIN), 2)?;
            self.flush_cur_exp(Scaled(0))?;
            if self.scanner.cur_cmd != COMMA {
                break;
            }
        };
        Ok(())
    }

    /// §1041
    pub fn disp_token(&mut self) -> Result<(), Exit> {
        self.print_nl(940);
        if self.scanner.cur_sym == 0 {
            if self.scanner.cur_cmd == NUMERIC_TOKEN {
                self.print_scaled(Scaled(self.scanner.cur_mod));
            } else if self.scanner.cur_cmd == CAPSULE_TOKEN {
                self.token_lists.g_pointer = Pointer(self.scanner.cur_mod);
                self.print_capsule()?;
            } else {
                self.print_char(34);
                self.slow_print(self.scanner.cur_mod);
                self.print_char(34);
                if (self.strings.str_ref[self.scanner.cur_mod as usize] as i32)
                    < MAX_STR_REF
                {
                    if self.strings.str_ref[self.scanner.cur_mod as usize] as i32 > 1 {
                        self.strings.str_ref[self.scanner.cur_mod as usize] = (self
                            .strings
                            .str_ref[self.scanner.cur_mod as usize] as i32 - 1) as u8;
                    } else {
                        self.strings.flush_string(self.scanner.cur_mod);
                    };
                }
            };
        } else {
            self.slow_print(self.symbols.text(self.scanner.cur_sym));
            self.print_char(61);
            if self.symbols.eq_type(self.scanner.cur_sym) >= OUTER_TAG {
                self.print(941);
            }
            self.print_cmd_mod(self.scanner.cur_cmd.0, self.scanner.cur_mod)?;
            if self.scanner.cur_cmd == DEFINED_MACRO {
                self.printer.print_ln(&mut self.input);
                self.show_macro(Pointer(self.scanner.cur_mod), MEM_MIN, 100000)?;
            }
        };
        Ok(())
    }

    /// §1044
    pub fn do_show_token(&mut self) -> Result<(), Exit> {
        loop {
            self.get_next()?;
            self.disp_token()?;
            self.get_x_next()?;
            if self.scanner.cur_cmd != COMMA {
                break;
            }
        };
        Ok(())
    }

    /// §1045
    pub fn do_show_stats(&mut self) -> Result<(), Exit> {
        self.print_nl(950);
        self.print(358);
        self.print(558);
        self.print_int(self.memory.hi_mem_min - self.memory.lo_mem_max - 1);
        self.print(951);
        self.printer.print_ln(&mut self.input);
        self.print_nl(952);
        self.print_int(self.strings.str_ptr - self.strings.init_str_ptr);
        self.print_char(38);
        self.print_int(self.strings.pool_ptr - self.strings.init_pool_ptr);
        self.print(558);
        self.print_int(MAX_STRINGS - self.strings.max_str_ptr);
        self.print_char(38);
        self.print_int(POOL_SIZE - self.strings.max_pool_ptr.0);
        self.print(951);
        self.printer.print_ln(&mut self.input);
        self.get_x_next()?;
        Ok(())
    }

    /// Here’s a recursive procedure that gives an abbreviated account
    /// of a variable, for use by [`do_show_var`].
    ///
    /// §1046
    ///
    /// [`do_show_var`]: crate::Mf::do_show_var
    pub fn disp_var(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut n: i32 = 0;
        if self.memory.type_(p) == STRUCTURED {
            q = self.memory.attr_head(p);
            loop {
                self.disp_var(q)?;
                q = self.memory.link(q);
                if q == 17 {
                    break;
                }
            };
            q = self.memory.subscr_head(p);
            while self.memory.name_type(q) == SUBSCR {
                self.disp_var(q)?;
                q = self.memory.link(q);
            }
        } else if self.memory.type_(p) >= UNSUFFIXED_MACRO {
            self.print_nl(285);
            self.print_variable_name(p)?;
            if self.memory.type_(p) > UNSUFFIXED_MACRO {
                self.print(664);
            }
            self.print(953);
            if self.printer.file_offset >= MAX_PRINT_LINE - 20 {
                n = 5;
            } else {
                n = MAX_PRINT_LINE - self.printer.file_offset - 15;
            };
            self.show_macro(Pointer(self.memory.value(p)), MEM_MIN, n)?;
        } else if self.memory.type_(p) != UNDEFINED {
            self.print_nl(285);
            self.print_variable_name(p)?;
            self.print_char(61);
            self.print_exp(p, 0)?;
        }
        Ok(())
    }

    /// §1049
    pub fn do_show_var(&mut self) -> Result<(), Exit> {
        loop {
            'l30: {
                self.get_next()?;
                if self.scanner.cur_sym > 0 {
                    if self.scanner.cur_sym <= 2369 {
                        if self.scanner.cur_cmd == TAG_TOKEN {
                            if self.scanner.cur_mod != MEM_MIN {
                                self.disp_var(Pointer(self.scanner.cur_mod))?;
                                break 'l30;
                            }
                        }
                    }
                }
                self.disp_token()?;
            };
            self.get_x_next()?;
            if self.scanner.cur_cmd != COMMA {
                break;
            }
        };
        Ok(())
    }

    /// §1050
    pub fn do_show_dependencies(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        p = self.memory.link(Pointer(13));
        while p != 13 {
            if self.internals.interesting(p, &mut self.memory) {
                self.print_nl(285);
                self.print_variable_name(p)?;
                if self.memory.type_(p) == DEPENDENT {
                    self.print_char(61);
                } else {
                    self.print(768);
                };
                self.print_dependency(self.memory.dep_list(p), self.memory.type_(p).0)?;
            }
            p = self.memory.dep_list(p);
            while self.memory.info(p) != MEM_MIN {
                p = self.memory.link(p);
            }
            p = self.memory.link(p);
        }
        self.get_x_next()?;
        Ok(())
    }

    /// Finally we are ready for the procedure that governs all of the
    /// show commands.
    ///
    /// §1051
    pub fn do_show_whatever(&mut self) -> Result<(), Exit> {
        if self.errors.interaction == ERROR_STOP_MODE {}
        match self.scanner.cur_mod {
            SHOW_TOKEN_CODE => {
                self.do_show_token()?;
            }
            SHOW_STATS_CODE => {
                self.do_show_stats()?;
            }
            SHOW_CODE => {
                self.do_show()?;
            }
            SHOW_VAR_CODE => {
                self.do_show_var()?;
            }
            SHOW_DEPENDENCIES_CODE => {
                self.do_show_dependencies()?;
            }
            _ => {}
        };
        if self.internals.internal[31] > 0 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(954);
            if self.errors.interaction < ERROR_STOP_MODE {
                self.errors.help_ptr = 0;
                self.errors.error_count -= 1;
            } else {
                self.errors.help_ptr = 1;
                self.errors.help_line[0] = 955;
            };
            if self.scanner.cur_cmd == SEMICOLON {
                self.error()?;
            } else {
                self.put_get_error()?;
            };
        }
        Ok(())
    }

    /// §1054
    pub fn scan_with(&mut self) -> Result<bool, Exit> {
        let mut ret: bool = false;
        let mut t: Type = Type(0);
        let mut result: bool = false;
        t = Type(self.scanner.cur_mod);
        self.parser.cur_type = VACUOUS;
        self.get_x_next()?;
        self.scan_expression()?;
        result = false;
        if self.parser.cur_type != t {
            self.disp_err(Pointer(MEM_MIN), 963)?;
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = 964;
            self.errors.help_line[0] = 965;
            if t == PEN_TYPE {
                self.errors.help_line[1] = 966;
            }
            self.put_get_flush_error(Scaled(0))?;
        } else if self.parser.cur_type == PEN_TYPE {
            result = true;
        } else {
            self.parser.cur_exp = round_unscaled(Scaled(self.parser.cur_exp));
            if (self.parser.cur_exp).abs() < 4 && self.parser.cur_exp != 0 {
                result = true;
            } else {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(967);
                self.errors.help_ptr = 1;
                self.errors.help_line[0] = 965;
                self.put_get_flush_error(Scaled(0))?;
            };
        };
        ret = result;
        Ok(ret)
    }

    /// One of the things we need to do when we’ve parsed an `addto` or
    /// similar command is set [`cur_edges`] to the header of a supposed `picture`
    /// variable, given a token list for that variable.
    ///
    /// §1057
    ///
    /// [`cur_edges`]: field@crate::edges::Edges::cur_edges
    pub fn find_edges_var(&mut self, mut t: Pointer) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        p = self.find_variable(t)?;
        self.edges.cur_edges = Pointer(MEM_MIN);
        if p == MEM_MIN {
            self.obliterated(t)?;
            self.put_get_error()?;
        } else if self.memory.type_(p) != PICTURE_TYPE {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(790);
            self.show_token_list(t.0, MEM_MIN, 1000, 0)?;
            self.print(968);
            self.print_type(self.memory.type_(p));
            self.print_char(41);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = 969;
            self.errors.help_line[0] = 970;
            self.put_get_error()?;
        } else {
            self.edges.cur_edges = Pointer(self.memory.value(p));
        };
        self.memory.flush_node_list(t);
        Ok(())
    }

    /// §1059
    pub fn do_add_to(&mut self) -> Result<(), Exit> {
        let mut lhs: Pointer = Pointer(0);
        let mut rhs: Pointer = Pointer(0);
        let mut w: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut add_to_type: i32 = 0;
        self.get_x_next()?;
        self.parser.var_flag = THING_TO_ADD;
        self.scan_primary()?;
        if self.parser.cur_type != TOKEN_LIST {
            self.disp_err(Pointer(MEM_MIN), 971)?;
            self.errors.help_ptr = 4;
            self.errors.help_line[3] = 972;
            self.errors.help_line[2] = 973;
            self.errors.help_line[1] = 974;
            self.errors.help_line[0] = 970;
            self.put_get_flush_error(Scaled(0))?;
        } else {
            lhs = Pointer(self.parser.cur_exp);
            add_to_type = self.scanner.cur_mod;
            self.parser.cur_type = VACUOUS;
            self.get_x_next()?;
            self.scan_expression()?;
            if add_to_type == ALSO_CODE {
                self.find_edges_var(lhs)?;
                if self.edges.cur_edges == MEM_MIN {
                    self.flush_cur_exp(Scaled(0))?;
                } else if self.parser.cur_type != PICTURE_TYPE {
                    self.disp_err(Pointer(MEM_MIN), 975)?;
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = 976;
                    self.errors.help_line[0] = 970;
                    self.put_get_flush_error(Scaled(0))?;
                } else {
                    self.merge_edges(Pointer(self.parser.cur_exp))?;
                    self.flush_cur_exp(Scaled(0))?;
                };
            } else {
                if self.parser.cur_type == PAIR_TYPE {
                    self.pair_to_path()?;
                }
                if self.parser.cur_type != PATH_TYPE {
                    self.disp_err(Pointer(MEM_MIN), 975)?;
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = 977;
                    self.errors.help_line[0] = 970;
                    self.put_get_flush_error(Scaled(0))?;
                    self.flush_token_list(lhs)?;
                } else {
                    rhs = Pointer(self.parser.cur_exp);
                    w = 1;
                    self.octants.cur_pen = Pointer(3);
                    while self.scanner.cur_cmd == WITH_OPTION {
                        if self.scan_with()? {
                            if self.parser.cur_type == KNOWN {
                                w = self.parser.cur_exp;
                            } else {
                                if self.memory.info(self.octants.cur_pen) == MEM_MIN {
                                    self.memory.toss_pen(self.octants.cur_pen);
                                } else {
                                    self.memory
                                        .set_info(
                                            self.octants.cur_pen,
                                            self.memory.info(self.octants.cur_pen) - 1,
                                        );
                                };
                                self.octants.cur_pen = Pointer(self.parser.cur_exp);
                            };
                        }
                    }
                    self.find_edges_var(lhs)?;
                    if self.edges.cur_edges == MEM_MIN {
                        self.memory.toss_knot_list(rhs);
                    } else {
                        'l45: {
                            'l30: {
                                lhs = Pointer(MEM_MIN);
                                self.octants.cur_path_type = add_to_type;
                                if self.memory.left_type(rhs) == ENDPOINT {
                                    if self.octants.cur_path_type == DOUBLE_PATH_CODE {
                                        if self.memory.link(rhs) == rhs {
                                            self.memory.set_right_x(rhs, self.memory.x_coord(rhs));
                                            self.memory.set_right_y(rhs, self.memory.y_coord(rhs));
                                            self.memory.set_left_x(rhs, self.memory.x_coord(rhs));
                                            self.memory.set_left_y(rhs, self.memory.y_coord(rhs));
                                            self.memory.set_left_type(rhs, EXPLICIT);
                                            self.memory.set_right_type(rhs, EXPLICIT);
                                        } else {
                                            p = self.htap_ypoc(rhs)?;
                                            q = self.memory.link(p);
                                            self.memory
                                                .set_right_x(self.paths.path_tail, self.memory.right_x(q));
                                            self.memory
                                                .set_right_y(self.paths.path_tail, self.memory.right_y(q));
                                            self.memory
                                                .set_right_type(
                                                    self.paths.path_tail,
                                                    self.memory.right_type(q),
                                                );
                                            self.memory
                                                .set_link(self.paths.path_tail, self.memory.link(q));
                                            self.memory.free_node(q, KNOT_NODE_SIZE);
                                            self.memory.set_right_x(p, self.memory.right_x(rhs));
                                            self.memory.set_right_y(p, self.memory.right_y(rhs));
                                            self.memory.set_right_type(p, self.memory.right_type(rhs));
                                            self.memory.set_link(p, self.memory.link(rhs));
                                            self.memory.free_node(rhs, KNOT_NODE_SIZE);
                                            rhs = p;
                                        };
                                    } else {
                                        if self.errors.interaction == ERROR_STOP_MODE {}
                                        self.print_nl(261);
                                        self.print(978);
                                        self.errors.help_ptr = 2;
                                        self.errors.help_line[1] = 979;
                                        self.errors.help_line[0] = 970;
                                        self.put_get_error()?;
                                        self.memory.toss_knot_list(rhs);
                                        break 'l45;
                                    };
                                } else if self.octants.cur_path_type == DOUBLE_PATH_CODE {
                                    lhs = self.htap_ypoc(rhs)?;
                                }
                                self.edges.cur_wt = w;
                                rhs = self
                                    .make_spec(
                                        rhs,
                                        self.memory.max_offset(self.octants.cur_pen),
                                        self.internals.internal[4].0,
                                    )?;
                                if self.octants.turning_number <= 0 {
                                    if self.octants.cur_path_type != DOUBLE_PATH_CODE {
                                        if self.internals.internal[38] > 0 {
                                            if self.octants.turning_number < 0
                                                && self.memory.link(self.octants.cur_pen) == MEM_MIN
                                            {
                                                self.edges.cur_wt = -self.edges.cur_wt;
                                            } else {
                                                if self.octants.turning_number == 0 {
                                                    if self.internals.internal[38] <= 65536
                                                        && self.memory.link(self.octants.cur_pen) == MEM_MIN
                                                    {
                                                        break 'l30;
                                                    } else {
                                                        self.print_strange(980);
                                                    };
                                                } else {
                                                    self.print_strange(981);
                                                };
                                                self.errors.help_ptr = 3;
                                                self.errors.help_line[2] = 982;
                                                self.errors.help_line[1] = 983;
                                                self.errors.help_line[0] = 984;
                                                self.put_get_error()?;
                                            };
                                        }
                                    }
                                }
                            };
                            if self.memory.max_offset(self.octants.cur_pen) == 0 {
                                self.fill_spec(rhs)?;
                            } else {
                                self.fill_envelope(rhs)?;
                            };
                            if lhs != MEM_MIN {
                                self.octants.rev_turns = true;
                                lhs = self
                                    .make_spec(
                                        lhs,
                                        self.memory.max_offset(self.octants.cur_pen),
                                        self.internals.internal[4].0,
                                    )?;
                                self.octants.rev_turns = false;
                                if self.memory.max_offset(self.octants.cur_pen) == 0 {
                                    self.fill_spec(lhs)?;
                                } else {
                                    self.fill_envelope(lhs)?;
                                };
                            }
                        };
                    };
                    if self.memory.info(self.octants.cur_pen) == MEM_MIN {
                        self.memory.toss_pen(self.octants.cur_pen);
                    } else {
                        self.memory
                            .set_info(
                                self.octants.cur_pen,
                                self.memory.info(self.octants.cur_pen) - 1,
                            );
                    };
                };
            };
        };
        Ok(())
    }

    /// §1070
    pub fn do_ship_out(&mut self) -> Result<(), Exit> {
        let mut c: i32 = 0;
        self.get_x_next()?;
        self.parser.var_flag = SEMICOLON;
        self.scan_expression()?;
        if self.parser.cur_type != TOKEN_LIST {
            if self.parser.cur_type == PICTURE_TYPE {
                self.edges.cur_edges = Pointer(self.parser.cur_exp);
            } else {
                self.disp_err(Pointer(MEM_MIN), 971)?;
                self.errors.help_ptr = 4;
                self.errors.help_line[3] = 972;
                self.errors.help_line[2] = 973;
                self.errors.help_line[1] = 974;
                self.errors.help_line[0] = 970;
                self.put_get_flush_error(Scaled(0))?;
                return Ok(());
            };
        } else {
            self.find_edges_var(Pointer(self.parser.cur_exp))?;
            self.parser.cur_type = VACUOUS;
        };
        if self.edges.cur_edges != MEM_MIN {
            c = round_unscaled(self.internals.internal[17]) % 256;
            if c < 0 {
                c += 256;
            }
            if c < self.metrics.bc {
                self.metrics.bc = c;
            }
            if c > self.metrics.ec {
                self.metrics.ec = c;
            }
            self.metrics.char_exists[c as usize] = true;
            self.gf.gf_dx[c as usize] = self.internals.internal[23].0;
            self.gf.gf_dy[c as usize] = self.internals.internal[24].0;
            self.metrics.tfm_width[c as usize] = self.tfm_check(CHAR_WD)?;
            self.metrics.tfm_height[c as usize] = self.tfm_check(CHAR_HT)?;
            self.metrics.tfm_depth[c as usize] = self.tfm_check(CHAR_DP)?;
            self.metrics.tfm_ital_corr[c as usize] = self.tfm_check(CHAR_IC)?;
            if self.internals.internal[33] >= 0 {
                self.ship_out(c)?;
            }
        }
        self.flush_cur_exp(Scaled(0))?;
        Ok(())
    }

    /// §1071
    pub fn do_display(&mut self) -> Result<(), Exit> {
        let mut e: Pointer = Pointer(0);
        self.get_x_next()?;
        self.parser.var_flag = IN_WINDOW;
        self.scan_primary()?;
        if self.parser.cur_type != TOKEN_LIST {
            self.disp_err(Pointer(MEM_MIN), 971)?;
            self.errors.help_ptr = 4;
            self.errors.help_line[3] = 972;
            self.errors.help_line[2] = 973;
            self.errors.help_line[1] = 974;
            self.errors.help_line[0] = 970;
            self.put_get_flush_error(Scaled(0))?;
        } else {
            'l50: {
                'l45: {
                    e = Pointer(self.parser.cur_exp);
                    self.parser.cur_type = VACUOUS;
                    self.get_x_next()?;
                    self.scan_expression()?;
                    if self.parser.cur_type != KNOWN {
                        break 'l50;
                    }
                    self.parser.cur_exp = round_unscaled(Scaled(self.parser.cur_exp));
                    if self.parser.cur_exp < 0 {
                        break 'l45;
                    }
                    if self.parser.cur_exp > 15 {
                        break 'l45;
                    }
                    if !self.display.window_open[self.parser.cur_exp as usize] {
                        break 'l45;
                    }
                    self.find_edges_var(e)?;
                    if self.edges.cur_edges != MEM_MIN {
                        self.disp_edges(self.parser.cur_exp);
                    }
                    return Ok(());
                };
                self.parser.cur_exp *= 65536;
            };
            self.disp_err(Pointer(MEM_MIN), 985)?;
            self.errors.help_ptr = 1;
            self.errors.help_line[0] = 986;
            self.put_get_flush_error(Scaled(0))?;
            self.flush_token_list(e)?;
        };
        Ok(())
    }

    /// The only thing difficult about ‘`openwindow`’ is that the syntax
    /// allows the user to go astray in many ways. The following subroutine
    /// helps keep the necessary program reasonably short and sweet.
    ///
    /// §1072
    pub fn get_pair(&mut self, mut c: i32) -> Result<bool, Exit> {
        let mut ret: bool = false;
        let mut p: Pointer = Pointer(0);
        let mut b: bool = false;
        if self.scanner.cur_cmd.0 != c {
            ret = false;
        } else {
            self.get_x_next()?;
            self.scan_expression()?;
            if self.memory.nice_pair(self.parser.cur_exp, self.parser.cur_type) {
                p = Pointer(self.memory.value(Pointer(self.parser.cur_exp)));
                self.octants.cur_x = Scaled(self.memory.value(p));
                self.octants.cur_y = Scaled(self.memory.value(p + 2));
                b = true;
            } else {
                b = false;
            };
            self.flush_cur_exp(Scaled(0))?;
            ret = b;
        };
        Ok(ret)
    }

    /// §1073
    pub fn do_open_window(&mut self) -> Result<(), Exit> {
        let mut k: i32 = 0;
        let mut r0: Scaled = Scaled(0);
        let mut c0: Scaled = Scaled(0);
        let mut r1: Scaled = Scaled(0);
        let mut c1: Scaled = Scaled(0);
        'l45: {
            self.get_x_next()?;
            self.scan_expression()?;
            if self.parser.cur_type != KNOWN {
                break 'l45;
            }
            k = round_unscaled(Scaled(self.parser.cur_exp));
            if k < 0 {
                break 'l45;
            }
            if k > 15 {
                break 'l45;
            }
            if !self.get_pair(FROM_TOKEN)? {
                break 'l45;
            }
            r0 = self.octants.cur_x;
            c0 = self.octants.cur_y;
            if !self.get_pair(TO_TOKEN)? {
                break 'l45;
            }
            r1 = self.octants.cur_x;
            c1 = self.octants.cur_y;
            if !self.get_pair(AT_TOKEN)? {
                break 'l45;
            }
            self.display
                .open_a_window(
                    k,
                    r0,
                    c0,
                    r1,
                    c1,
                    self.octants.cur_x,
                    self.octants.cur_y,
                    &mut self.printer,
                );
            return Ok(());
        };
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.print_nl(261);
        self.print(987);
        self.errors.help_ptr = 2;
        self.errors.help_line[1] = 988;
        self.errors.help_line[0] = 989;
        self.put_get_error()?;
        Ok(())
    }

    /// §1074
    pub fn do_cull(&mut self) -> Result<(), Exit> {
        let mut e: Pointer = Pointer(0);
        let mut keeping: i32 = 0;
        let mut w: i32 = 0;
        let mut w_in: i32 = 0;
        let mut w_out: i32 = 0;
        w = 1;
        self.get_x_next()?;
        self.parser.var_flag = CULL_OP;
        self.scan_primary()?;
        if self.parser.cur_type != TOKEN_LIST {
            self.disp_err(Pointer(MEM_MIN), 971)?;
            self.errors.help_ptr = 4;
            self.errors.help_line[3] = 972;
            self.errors.help_line[2] = 973;
            self.errors.help_line[1] = 974;
            self.errors.help_line[0] = 970;
            self.put_get_flush_error(Scaled(0))?;
        } else {
            'l45: {
                e = Pointer(self.parser.cur_exp);
                self.parser.cur_type = VACUOUS;
                keeping = self.scanner.cur_mod;
                if !self.get_pair(CULL_OP.0)? {
                    break 'l45;
                }
                while self.scanner.cur_cmd == WITH_OPTION
                    && self.scanner.cur_mod == KNOWN.0
                {
                    if self.scan_with()? {
                        w = self.parser.cur_exp;
                    }
                }
                if self.octants.cur_x > self.octants.cur_y {
                    break 'l45;
                }
                if keeping == DROP_CODE {
                    if self.octants.cur_x > 0 || self.octants.cur_y < 0 {
                        break 'l45;
                    }
                    w_out = w;
                    w_in = 0;
                } else {
                    if self.octants.cur_x <= 0 && self.octants.cur_y >= 0 {
                        break 'l45;
                    }
                    w_out = 0;
                    w_in = w;
                };
                self.find_edges_var(e)?;
                if self.edges.cur_edges != MEM_MIN {
                    let t0 = floor_unscaled(self.octants.cur_x + 65535);
                    let t1 = floor_unscaled(self.octants.cur_y);
                    self.cull_edges(t0, t1, w_out, w_in)?;
                }
                return Ok(());
            };
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(990);
            self.errors.help_ptr = 1;
            self.errors.help_line[0] = 991;
            self.put_get_error()?;
            self.flush_token_list(e)?;
        };
        Ok(())
    }

    /// §1082
    pub fn do_message(&mut self) -> Result<(), Exit> {
        let mut m: i32 = 0;
        m = self.scanner.cur_mod;
        self.get_x_next()?;
        self.scan_expression()?;
        if self.parser.cur_type != STRING_TYPE {
            self.disp_err(Pointer(MEM_MIN), 699)?;
            self.errors.help_ptr = 1;
            self.errors.help_line[0] = 995;
            self.put_get_error()?;
        } else {
            match m {
                MESSAGE_CODE => {
                    self.print_nl(285);
                    self.slow_print(self.parser.cur_exp);
                }
                ERR_MESSAGE_CODE => {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.print_nl(261);
                    self.print(285);
                    self.slow_print(self.parser.cur_exp);
                    if self.errors.err_help != 0 {
                        self.errors.use_err_help = true;
                    } else if self.commands.long_help_seen {
                        self.errors.help_ptr = 1;
                        self.errors.help_line[0] = 996;
                    } else {
                        if self.errors.interaction < ERROR_STOP_MODE {
                            self.commands.long_help_seen = true;
                        }
                        self.errors.help_ptr = 4;
                        self.errors.help_line[3] = 997;
                        self.errors.help_line[2] = 998;
                        self.errors.help_line[1] = 999;
                        self.errors.help_line[0] = 1000;
                    };
                    self.put_get_error()?;
                    self.errors.use_err_help = false;
                }
                ERR_HELP_CODE => {
                    if self.errors.err_help != 0 {
                        if (self.strings.str_ref[self.errors.err_help as usize] as i32)
                            < MAX_STR_REF
                        {
                            if self.strings.str_ref[self.errors.err_help as usize] as i32
                                > 1
                            {
                                self.strings.str_ref[self.errors.err_help as usize] = (self
                                    .strings
                                    .str_ref[self.errors.err_help as usize] as i32 - 1) as u8;
                            } else {
                                self.strings.flush_string(self.errors.err_help);
                            };
                        }
                    }
                    if self.strings.length(self.parser.cur_exp) == 0 {
                        self.errors.err_help = 0;
                    } else {
                        self.errors.err_help = self.parser.cur_exp;
                        if (self.strings.str_ref[self.errors.err_help as usize] as i32)
                            < MAX_STR_REF
                        {
                            self.strings.str_ref[self.errors.err_help as usize] = (self
                                .strings
                                .str_ref[self.errors.err_help as usize] as i32 + 1) as u8;
                        }
                    };
                }
                _ => {}
            };
        };
        self.flush_cur_exp(Scaled(0))?;
        Ok(())
    }
}
