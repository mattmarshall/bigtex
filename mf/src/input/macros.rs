//! Scanning macro definitions.
//!
//! Methods of [`Mf`]:
//!
//! - [`scan_toks`](crate::Mf::scan_toks): Different macro-absorbing operations have different syntaxes, but they also have a lot in common.
//! - [`get_symbol`](crate::Mf::get_symbol): Sets `cur_sym` to a safe symbol.
//! - [`get_clear_symbol`](crate::Mf::get_clear_symbol): Before we actually redefine a symbolic token, we need to clear away its former value, if it was a variable.
//! - [`check_equals`](crate::Mf::check_equals): Here’s another little subroutine; it checks that an equals sign or assignment sign comes along at the proper place in a macro definition.
//! - [`make_op_def`](crate::Mf::make_op_def): A `primarydef`, `secondarydef`, or `tertiarydef` is rather easily handled now that we have `scan_toks`.
//! - [`scan_def`](crate::Mf::scan_def): Let’s turn next to the more complex processing associated with `def` and `vardef`.
//!
//! # Scanning macro definitions
//!
//! Part 34 of the book, §683 to §705.
//!
//! ## §683
//!
//! METAFONT has a variety of ways to tuck tokens away into token lists for later
//! use: Macros can be defined with `def`, `vardef`, `primarydef`, etc.;
//! repeatable code can be defined with `for`, `forever`, `forsuffixes`.
//! All such operations are handled by the routines in this part of the program.
//!
//! The modifier part of each command code is zero for the “ending delimiters”
//! like `enddef` and `endfor`.
//!
//! ## §688
//!
//! Four commands are intended to be used only within macro texts: [`quote`],
//! `#@!`, `@!`, and `@!#`. They are variants of a single command
//! code called [`macro_special`].
//!
//! ## §695
//!
//! Parameters to macros are introduced by the keywords `expr`,
//! `suffix`, [`text`], `primary`, `secondary`, and `tertiary`.
//!
//! ## §698
//!
//! We don’t put ‘`frozen_end_group`’ into the replacement text of
//! a `vardef`, because the user may want to redefine ‘`endgroup`’.
//!
//! [`macro_special`]: crate::symbols::commands::MACRO_SPECIAL
//! [`quote`]: crate::input::macros::QUOTE
//! [`text`]: crate::symbols::Symbols::text

use crate::Mf;
use crate::config::{MEM_MIN, PARAM_SIZE};
use crate::strings::MAX_STR_REF;
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::Pointer;
use crate::memory::tokens::{
    EXPR_MACRO, GENERAL_MACRO, OF_MACRO, SUFFIX_MACRO, TEXT_MACRO, TOKEN_NODE_SIZE, Type,
};
use crate::symbols::commands::{
    ASSIGNMENT, COMMA, DEFINED_MACRO, EQUALS, LEFT_DELIMITER, MACRO_DEF, MACRO_SPECIAL, OF_TOKEN,
    PARAM_TYPE, RELAX, STRING_TOKEN,
};
use crate::input::lexer::{CurCmd, NORMAL, OP_DEFINING, VAR_DEFINING};

/// Command modifier for `enddef`.
///
/// §683
pub const END_DEF: i32 = 0;

/// Command modifier for `endfor`.
///
/// §683
pub const END_FOR: i32 = 0;

/// [`macro_special`] modifier for `@!`.
///
/// §688
///
/// [`macro_special`]: crate::symbols::commands::MACRO_SPECIAL
pub const MACRO_AT: i32 = 2;

/// [`macro_special`] modifier for `#@!`.
///
/// §688
///
/// [`macro_special`]: crate::symbols::commands::MACRO_SPECIAL
pub const MACRO_PREFIX: i32 = 1;

/// [`macro_special`] modifier for `@!#`.
///
/// §688
///
/// [`macro_special`]: crate::symbols::commands::MACRO_SPECIAL
pub const MACRO_SUFFIX: i32 = 3;

/// [`macro_special`] modifier for `quote`.
///
/// §688
///
/// [`macro_special`]: crate::symbols::commands::MACRO_SPECIAL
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

/// Scanning macro definitions.
pub struct MacroScanner {
    /// Hash addresses of ‘`begingroup`’ and ‘`endgroup`’.
    ///
    /// §699
    pub bg_loc: Pointer,
    /// Hash addresses of ‘`begingroup`’ and ‘`endgroup`’.
    ///
    /// §699
    pub eg_loc: Pointer,
}

impl Default for MacroScanner {
    fn default() -> Self {
        MacroScanner {
            bg_loc: Pointer(0),
            eg_loc: Pointer(0),
        }
    }
}

/// # Scanning macro definitions
///
/// See [`input::macros`](crate::input::macros).
impl Mf {
    /// Different macro-absorbing operations have different syntaxes, but they
    /// also have a lot in common. There is a list of special symbols that are to
    /// be replaced by parameter tokens; there is a special command code that
    /// ends the definition; the quotation conventions are identical.  Therefore
    /// it makes sense to have most of the work done by a single subroutine. That
    /// subroutine is called `scan_toks`.
    ///
    /// The first parameter to `scan_toks` is the command code that will
    /// terminate scanning (either [`macro_def`] or [`iteration`]).
    ///
    /// The second parameter, `subst_list`, points to a (possibly empty) list
    /// of two-word nodes whose [`info`] and [`value`] fields specify symbol tokens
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
    ///
    /// [`info`]: crate::memory::Memory::info
    /// [`iteration`]: crate::symbols::commands::ITERATION
    /// [`macro_def`]: crate::symbols::commands::MACRO_DEF
    /// [`value`]: crate::memory::Memory::value
    pub fn scan_toks(
        &mut self,
        mut terminator: CurCmd,
        mut subst_list: Pointer,
        mut tail_end: Pointer,
        mut suffix_count: i32,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut balance: i32 = 0;
        p = Pointer(29998);
        balance = 1;
        self.memory.set_link(Pointer(29998), Pointer(MEM_MIN));
        'l30: loop {
            self.get_next()?;
            if self.scanner.cur_sym > 0 {
                q = subst_list;
                'l40: while q != MEM_MIN {
                    if self.memory.info(q) == self.scanner.cur_sym {
                        self.scanner.cur_sym = Pointer(self.memory.value(q));
                        self.scanner.cur_cmd = RELAX;
                        break 'l40;
                    }
                    q = self.memory.link(q);
                }
                if self.scanner.cur_cmd == terminator {
                    if self.scanner.cur_mod > 0 {
                        balance += 1;
                    } else {
                        balance -= 1;
                        if balance == 0 {
                            break 'l30;
                        }
                    };
                } else if self.scanner.cur_cmd == MACRO_SPECIAL {
                    if self.scanner.cur_mod == QUOTE {
                        self.get_next()?;
                    } else if self.scanner.cur_mod <= suffix_count {
                        self.scanner.cur_sym = Pointer(2519 + self.scanner.cur_mod);
                    }
                }
            }
            let t0 = self.cur_tok()?;
            self.memory.set_link(p, t0);
            p = self.memory.link(p);
        };
        self.memory.set_link(p, tail_end);
        self.memory.flush_node_list(subst_list);
        ret = self.memory.link(Pointer(29998));
        Ok(ret)
    }

    /// Sets [`cur_sym`] to a safe symbol.
    ///
    /// Here is a routine that’s used whenever a token will be redefined. If
    /// the user’s token is unredefinable, the ‘`frozen_inaccessible`’ token is
    /// substituted; the latter is redefinable but essentially impossible to use,
    /// hence METAFONT’s tables won’t get fouled up.
    ///
    /// §691
    ///
    /// [`cur_sym`]: field@crate::input::lexer::Scanner::cur_sym
    pub fn get_symbol(&mut self) -> Result<(), Exit> {
        'l20_loop: loop {
            self.get_next()?;
            if self.scanner.cur_sym == 0 || self.scanner.cur_sym > 2357 {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(665);
                self.errors.help_ptr = 3;
                self.errors.help_line[2] = 666;
                self.errors.help_line[1] = 667;
                self.errors.help_line[0] = 668;
                if self.scanner.cur_sym > 0 {
                    self.errors.help_line[2] = 669;
                } else if self.scanner.cur_cmd == STRING_TOKEN {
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
                self.scanner.cur_sym = Pointer(2357);
                self.ins_error()?;
                continue 'l20_loop;
            }
            break 'l20_loop;
        };
        Ok(())
    }

    /// Before we actually redefine a symbolic token, we need to clear away its
    /// former value, if it was a variable. The following stronger version of
    /// [`get_symbol`] does that.
    ///
    /// §692
    ///
    /// [`get_symbol`]: crate::Mf::get_symbol
    pub fn get_clear_symbol(&mut self) -> Result<(), Exit> {
        self.get_symbol()?;
        self.clear_symbol(self.scanner.cur_sym, false)?;
        Ok(())
    }

    /// Here’s another little subroutine; it checks that an equals sign
    /// or assignment sign comes along at the proper place in a macro definition.
    ///
    /// §693
    pub fn check_equals(&mut self) -> Result<(), Exit> {
        if self.scanner.cur_cmd != EQUALS {
            if self.scanner.cur_cmd != ASSIGNMENT {
                self.missing_err(61);
                self.errors.help_ptr = 5;
                self.errors.help_line[4] = 670;
                self.errors.help_line[3] = 671;
                self.errors.help_line[2] = 672;
                self.errors.help_line[1] = 673;
                self.errors.help_line[0] = 674;
                self.back_error()?;
            }
        }
        Ok(())
    }

    /// A `primarydef`, `secondarydef`, or `tertiarydef` is rather easily
    /// handled now that we have [`scan_toks`].  In this case there are
    /// two parameters, which will be `EXPR0` and `EXPR1` (i.e.,
    /// `expr_base` and `expr_base+1`).
    ///
    /// §694
    ///
    /// [`scan_toks`]: crate::Mf::scan_toks
    pub fn make_op_def(&mut self) -> Result<(), Exit> {
        let mut m: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        m = self.scanner.cur_mod;
        self.get_symbol()?;
        q = self.get_node(TOKEN_NODE_SIZE)?;
        self.memory.set_info(q, self.scanner.cur_sym);
        self.memory.set_value(q, 2370);
        self.get_clear_symbol()?;
        self.scanner.warning_info = self.scanner.cur_sym.0;
        self.get_symbol()?;
        p = self.get_node(TOKEN_NODE_SIZE)?;
        self.memory.set_info(p, self.scanner.cur_sym);
        self.memory.set_value(p, 2371);
        self.memory.set_link(p, q);
        self.get_next()?;
        self.check_equals()?;
        self.scanner.scanner_status = OP_DEFINING;
        q = self.get_avail()?;
        self.memory.set_info(q, Pointer(MEM_MIN));
        r = self.get_avail()?;
        self.memory.set_link(q, r);
        self.memory.set_info(r, Pointer(GENERAL_MACRO));
        let t0 = self.scan_toks(MACRO_DEF, p, Pointer(MEM_MIN), 0)?;
        self.memory.set_link(r, t0);
        self.scanner.scanner_status = NORMAL;
        self.symbols.set_eq_type(Pointer(self.scanner.warning_info), CurCmd(m));
        self.symbols.set_equiv(Pointer(self.scanner.warning_info), q);
        self.get_x_next()?;
        Ok(())
    }

    /// Let’s turn next to the more complex processing associated with `def`
    /// and `vardef`. When the following procedure is called, [`cur_mod`]
    /// should be either [`start_def`] or [`var_def`].
    ///
    /// §697
    ///
    /// [`cur_mod`]: field@crate::input::lexer::Scanner::cur_mod
    /// [`start_def`]: crate::input::macros::START_DEF
    /// [`var_def`]: crate::input::macros::VAR_DEF
    pub fn scan_def(&mut self) -> Result<(), Exit> {
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        let mut k: i32 = 0;
        let mut c: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut base: i32 = 0;
        let mut l_delim: Pointer = Pointer(0);
        let mut r_delim: Pointer = Pointer(0);
        m = self.scanner.cur_mod;
        c = Pointer(GENERAL_MACRO);
        self.memory.set_link(Pointer(29998), Pointer(MEM_MIN));
        q = self.get_avail()?;
        self.memory.set_info(q, Pointer(MEM_MIN));
        r = Pointer(MEM_MIN);
        if m == START_DEF {
            self.get_clear_symbol()?;
            self.scanner.warning_info = self.scanner.cur_sym.0;
            self.get_next()?;
            self.scanner.scanner_status = OP_DEFINING;
            n = 0;
            self.symbols.set_eq_type(Pointer(self.scanner.warning_info), DEFINED_MACRO);
            self.symbols.set_equiv(Pointer(self.scanner.warning_info), q);
        } else {
            p = self.scan_declared_variable()?;
            self.flush_variable(
                self.symbols.equiv(self.memory.info(p)),
                self.memory.link(p),
                true,
            )?;
            self.scanner.warning_info = self.find_variable(p)?.0;
            self.memory.flush_list(p);
            if self.scanner.warning_info == MEM_MIN {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(681);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = 682;
                self.errors.help_line[0] = 683;
                self.error()?;
                self.scanner.warning_info = 21;
            }
            self.scanner.scanner_status = VAR_DEFINING;
            n = 2;
            if self.scanner.cur_cmd == MACRO_SPECIAL {
                if self.scanner.cur_mod == MACRO_SUFFIX {
                    n = 3;
                    self.get_next()?;
                }
            }
            self.memory.set_type(Pointer(self.scanner.warning_info), Type(20 + n));
            self.memory.set_value(Pointer(self.scanner.warning_info), q.0);
        };
        k = n;
        if self.scanner.cur_cmd == LEFT_DELIMITER {
            loop {
                l_delim = self.scanner.cur_sym;
                r_delim = Pointer(self.scanner.cur_mod);
                self.get_next()?;
                if self.scanner.cur_cmd == PARAM_TYPE && self.scanner.cur_mod >= 2370 {
                    base = self.scanner.cur_mod;
                } else {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.print_nl(261);
                    self.print(684);
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = 685;
                    self.back_error()?;
                    base = 2370;
                };
                loop {
                    let t0 = self.get_avail()?;
                    self.memory.set_link(q, t0);
                    q = self.memory.link(q);
                    self.memory.set_info(q, Pointer(base + k));
                    self.get_symbol()?;
                    p = self.get_node(TOKEN_NODE_SIZE)?;
                    self.memory.set_value(p, base + k);
                    self.memory.set_info(p, self.scanner.cur_sym);
                    if k == PARAM_SIZE {
                        return Err(Exit::Overflow(686, PARAM_SIZE));
                    }
                    k += 1;
                    self.memory.set_link(p, r);
                    r = p;
                    self.get_next()?;
                    if self.scanner.cur_cmd != COMMA {
                        break;
                    }
                };
                self.check_delimiter(l_delim, r_delim)?;
                self.get_next()?;
                if self.scanner.cur_cmd != LEFT_DELIMITER {
                    break;
                }
            };
        }
        if self.scanner.cur_cmd == PARAM_TYPE {
            p = self.get_node(TOKEN_NODE_SIZE)?;
            if self.scanner.cur_mod < 2370 {
                c = Pointer(self.scanner.cur_mod);
                self.memory.set_value(p, 2370 + k);
            } else {
                self.memory.set_value(p, self.scanner.cur_mod + k);
                if self.scanner.cur_mod == 2370 {
                    c = Pointer(EXPR_MACRO);
                } else if self.scanner.cur_mod == 2520 {
                    c = Pointer(SUFFIX_MACRO);
                } else {
                    c = Pointer(TEXT_MACRO);
                };
            };
            if k == PARAM_SIZE {
                return Err(Exit::Overflow(686, PARAM_SIZE));
            }
            k += 1;
            self.get_symbol()?;
            self.memory.set_info(p, self.scanner.cur_sym);
            self.memory.set_link(p, r);
            r = p;
            self.get_next()?;
            if c == EXPR_MACRO {
                if self.scanner.cur_cmd == OF_TOKEN {
                    c = Pointer(OF_MACRO);
                    p = self.get_node(TOKEN_NODE_SIZE)?;
                    if k == PARAM_SIZE {
                        return Err(Exit::Overflow(686, PARAM_SIZE));
                    }
                    self.memory.set_value(p, 2370 + k);
                    self.get_symbol()?;
                    self.memory.set_info(p, self.scanner.cur_sym);
                    self.memory.set_link(p, r);
                    r = p;
                    self.get_next()?;
                }
            }
        }
        self.check_equals()?;
        p = self.get_avail()?;
        self.memory.set_info(p, c);
        self.memory.set_link(q, p);
        if m == START_DEF {
            let t1 = self.scan_toks(MACRO_DEF, r, Pointer(MEM_MIN), n)?;
            self.memory.set_link(p, t1);
        } else {
            q = self.get_avail()?;
            self.memory.set_info(q, self.macros.bg_loc);
            self.memory.set_link(p, q);
            p = self.get_avail()?;
            self.memory.set_info(p, self.macros.eg_loc);
            let t2 = self.scan_toks(MACRO_DEF, r, p, n)?;
            self.memory.set_link(q, t2);
        };
        if self.scanner.warning_info == 21 {
            self.flush_token_list(Pointer(self.memory.value(Pointer(21))))?;
        }
        self.scanner.scanner_status = NORMAL;
        self.get_x_next()?;
        Ok(())
    }
}
